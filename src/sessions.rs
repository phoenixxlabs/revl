//! Read session metadata from bounded file prefixes and stream the Codex title index.

use crate::{
    cli,
    config::{Config, home},
    style,
};
use serde::Deserialize;
use serde_json::Value;
use std::{
    borrow::Cow,
    cmp::Reverse,
    collections::BinaryHeap,
    env,
    fs::File,
    io::{BufRead, BufReader, Read},
    path::{Path, PathBuf},
    time::SystemTime,
};
use walkdir::WalkDir;

const PREFIX: u64 = 96 * 1024;
const BATCH: usize = 256;

fn clip(s: &str) -> String {
    let mut s: String = s.split_whitespace().flat_map(|w| w.chars().chain([' '])).filter(|c| !c.is_control()).take(72).collect();
    s.truncate(s.trim_end().len());
    if s.chars().count() > 70 {
        s = s.chars().take(69).chain(['…']).collect()
    }
    s
}

// These are the only fields needed on ordinary transcript lines. Deserializing an
// entire tool result or assistant response into a JSON tree can dwarf the input.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Record {
    cwd: Option<String>,
    custom_title: Option<String>,
    ai_title: Option<String>,
    title: Option<String>,
    r#type: Option<String>,
    is_meta: Option<bool>,
    #[serde(alias = "isSideChain")]
    is_sidechain: Option<bool>,
}

#[derive(Debug, PartialEq)]
enum Metadata {
    Main { cwd: String, title: String },
    Child(Option<String>),
    // Older rollouts may only identify an immediate parent.
    Parent(String),
}

// Only examine the rollout header. Later messages can contain unrelated paths,
// nested session metadata, and descriptions of agents spawned by this thread.
fn rollout(bytes: &[u8], stem: &str) -> Option<Metadata> {
    #[derive(Deserialize)]
    struct Header {
        r#type: Option<String>,
        payload: Payload,
    }
    #[derive(Deserialize)]
    struct Payload {
        id: Option<String>,
        #[serde(alias = "sessionId")]
        session_id: Option<String>,
        cwd: Option<String>,
        #[serde(default)]
        source: Value,
        #[serde(default, alias = "threadSource")]
        thread_source: Value,
        #[serde(alias = "parentThreadId")]
        parent_thread_id: Option<String>,
        #[serde(alias = "parentSessionId")]
        parent_session_id: Option<String>,
        #[serde(alias = "parentId")]
        parent_id: Option<String>,
    }
    let header = Header::deserialize(&mut serde_json::Deserializer::from_slice(bytes)).ok()?;
    if header.r#type.as_deref().is_some_and(|kind| kind != "session_meta") {
        return None;
    }
    let p = header.payload;
    let child =
        |s: &Value| matches!(s.as_str(), Some("subagent" | "thread_spawn")) || !s["subagent"].is_null() || !s["thread_spawn"].is_null();
    // forked_from_id alone describes an independently resumable fork.
    if p.parent_thread_id.is_some() || p.parent_session_id.is_some() || p.parent_id.is_some() || child(&p.source) || child(&p.thread_source)
    {
        // A parent may itself be a child. Only the top-level session_id is
        // suitable for repairing an earlier resume command.
        let child_id = stem.get(stem.len().saturating_sub(36)..).unwrap_or_default();
        let valid_link = |id: &String| {
            valid_id(id) && !child_id.eq_ignore_ascii_case(id) && p.id.as_deref().is_none_or(|child| child_id.eq_ignore_ascii_case(child))
        };
        if let Some(root) = p.session_id.filter(valid_link) {
            return Some(Metadata::Child(Some(root)));
        }
        let parent = p
            .parent_thread_id
            .or(p.parent_session_id)
            .or(p.parent_id)
            .or_else(|| p.source["subagent"]["thread_spawn"]["parent_thread_id"].as_str().map(String::from));
        return Some(parent.filter(valid_link).map_or(Metadata::Child(None), Metadata::Parent));
    }
    Some(Metadata::Main { cwd: p.cwd?, title: String::new() })
}

fn metadata(p: &Path, claude: bool, line: &mut Vec<u8>) -> Option<Metadata> {
    let mut cwd = String::new();
    let mut title = String::new();
    let mut first = String::new();
    let f = File::open(p).ok()?;
    let mut input = BufReader::new(f.take(PREFIX));
    if !claude {
        let stem = p.file_stem()?.to_str()?;
        let head = input.fill_buf().ok()?;
        if let Some(end) = head.iter().position(|&ch| ch == b'\n') {
            return rollout(&head[..end], stem);
        }
        line.clear();
        input.read_until(b'\n', line).ok()?;
        return rollout(line, stem);
    }
    loop {
        line.clear();
        if !matches!(input.read_until(b'\n', line), Ok(1..)) {
            break;
        }
        let Ok(v) = serde_json::from_slice::<Record>(line) else { continue };
        if v.is_sidechain == Some(true) {
            return Some(Metadata::Child(None));
        }
        if cwd.is_empty() {
            cwd = v.cwd.unwrap_or_default()
        }
        if title.is_empty()
            && let Some(s) = v.custom_title.or(v.ai_title).or(v.title)
        {
            title = clip(&s)
        }
        if title.is_empty()
            && first.is_empty()
            && v.r#type.as_deref() == Some("user")
            && v.is_meta != Some(true)
            && let Ok(v) = serde_json::from_slice::<Value>(line)
        {
            let msg = &v["message"]["content"];
            if let Some(s) = msg.as_str().or_else(|| msg.as_array()?.iter().find(|x| x["type"] == "text")?["text"].as_str())
                && !s.starts_with('<')
            {
                first = clip(s)
            }
        }
        if !title.is_empty() && !cwd.is_empty() {
            break;
        }
    }
    (!cwd.is_empty() || !title.is_empty()).then_some(Metadata::Main { cwd, title: if title.is_empty() { first } else { title } })
}

fn norm(s: &str) -> String {
    if cfg!(windows) {
        return s.replace('\\', "/").trim_end_matches('/').to_lowercase();
    }
    // macOS getcwd resolves /var and /tmp through /private, while the
    // agent may record the shorter spelling supplied by the shell.
    let path = s.trim_end_matches('/');
    if cfg!(target_os = "macos")
        && let Some(short) = path.strip_prefix("/private")
        && ["/var", "/tmp", "/etc"].iter().any(|root| Path::new(short).starts_with(root))
    {
        return short.into();
    }
    path.into()
}

struct Session {
    id: String,
    cwd: String,
    title: String,
    updated: SystemTime,
}

// Walking in modified-time order would require retaining every path. Sort small
// batches newest first and skip opening older files once enough matches exist.
fn newest<T: Ord>(
    mut files: impl Iterator<Item = (SystemTime, PathBuf)>,
    limit: usize,
    mut inspect: impl FnMut(PathBuf) -> Option<T>,
) -> impl Iterator<Item = (SystemTime, T)> {
    let mut kept = BinaryHeap::<Reverse<(SystemTime, T)>>::new();
    let mut batch = Vec::new();
    loop {
        batch.extend(files.by_ref().take(BATCH));
        if batch.is_empty() {
            break;
        }
        batch.sort_unstable();
        for (time, path) in batch.drain(..).rev() {
            if kept.len() >= limit && kept.peek().is_some_and(|Reverse((oldest, _))| time <= *oldest) {
                break;
            }
            if let Some(item) = inspect(path) {
                if kept.len() == limit {
                    kept.pop();
                }
                kept.push(Reverse((time, item)));
            }
        }
    }
    kept.into_sorted_vec().into_iter().map(|Reverse(row)| row)
}

fn titles(mut input: impl BufRead, rows: &mut [Session], line: &mut Vec<u8>) {
    #[derive(Deserialize)]
    struct Title<'a> {
        #[serde(borrow)]
        id: Cow<'a, str>,
        #[serde(borrow)]
        thread_name: Cow<'a, str>,
    }

    loop {
        line.clear();
        // Skip a damaged record without allocating for an unbounded line or
        // interpreting any fragment of it as a separate title.
        match (&mut input).take(PREFIX + 1).read_until(b'\n', line) {
            Ok(0) | Err(_) => break,
            Ok(n) if n as u64 > PREFIX => {
                if line.last() != Some(&b'\n') && input.skip_until(b'\n').is_err() {
                    break;
                }
                continue;
            }
            _ => (),
        }
        if let Ok(v) = serde_json::from_slice::<Title>(line)
            && let Some(row) = rows.iter_mut().find(|s| v.id == s.id)
        {
            row.title = clip(&v.thread_name)
        }
    }
}

pub fn valid_id(id: &str) -> bool {
    id.len() == 36 && id.bytes().enumerate().all(|(i, b)| if matches!(i, 8 | 13 | 18 | 23) { b == b'-' } else { b.is_ascii_hexdigit() })
}

struct History {
    dir: PathBuf,
    claude: bool,
}

impl History {
    fn new(agent: &str) -> Self {
        Self { dir: home(agent), claude: agent == "claude" }
    }

    fn files(&self, want: Option<&str>) -> impl Iterator<Item = walkdir::DirEntry> {
        let encoded: String = want.unwrap_or_default().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
        let matches_project = move |dir: &std::ffi::OsStr| {
            let name = dir.to_string_lossy();
            name.starts_with(&encoded)
                || (cfg!(windows) && name.to_lowercase().starts_with(&encoded))
                || (cfg!(target_os = "macos") && name.strip_prefix("-private").is_some_and(|s| s.starts_with(&encoded)))
        };
        let walk = if self.claude { WalkDir::new(self.dir.join("projects")).max_depth(2) } else { WalkDir::new(self.dir.join("sessions")) };
        walk.into_iter()
            .filter_entry(move |f| !self.claude || want.is_none() || f.depth() != 1 || matches_project(f.file_name()))
            .flatten()
            .filter(|f| (!self.claude || f.depth() == 2) && f.file_type().is_file() && f.path().extension().is_some_and(|s| s == "jsonl"))
    }

    fn id<'a>(&self, path: &'a Path) -> Option<&'a str> {
        let stem = path.file_stem()?.to_str()?;
        if self.claude {
            return (!stem.starts_with("agent-")).then_some(stem);
        }
        let name = stem.strip_prefix("rollout-")?;
        let id = name.get(name.len().checked_sub(36)?..)?;
        valid_id(id).then_some(id)
    }

    fn load_titles(&self, rows: &mut [Session], line: &mut Vec<u8>) {
        if !self.claude
            && !rows.is_empty()
            && let Ok(f) = File::open(self.dir.join("session_index.jsonl"))
        {
            titles(BufReader::new(f), rows, line);
        }
    }

    fn list(&self, here: Option<&str>, limit: usize, since: SystemTime) -> Vec<Session> {
        let want = here.map(norm);
        let files = self.files(want.as_deref()).filter_map(|f| {
            let time = f.metadata().ok()?.modified().ok()?;
            (time >= since).then(|| (time, f.into_path()))
        });
        let mut line = Vec::new();
        let mut rows: Vec<Session> = newest(files, limit, |p| {
            let id = self.id(&p)?;
            let Metadata::Main { cwd, title } = metadata(&p, self.claude, &mut line)? else { return None };
            if let Some(want) = &want
                && *want != norm(&cwd)
            {
                return None;
            }
            Some((id.to_owned(), cwd, title))
        })
        .map(|(updated, (id, cwd, title))| Session { id, cwd, title, updated })
        .collect();
        self.load_titles(&mut rows, &mut line);
        rows
    }

    fn record(&self, id: &str, line: &mut Vec<u8>) -> Option<Metadata> {
        if !valid_id(id) {
            return None;
        }
        self.files(None)
            .filter(|f| self.id(f.path()).is_some_and(|found| found.eq_ignore_ascii_case(id)))
            .find_map(|f| metadata(f.path(), self.claude, line))
    }

    // Never offer a direct parent as a session until its own header identifies
    // it as independent. Bound traversal even for cyclic or damaged rollouts.
    fn root(&self, mut parent: String, line: &mut Vec<u8>) -> Option<String> {
        for _ in 0..8 {
            match self.record(&parent, line)? {
                Metadata::Main { .. } => return Some(parent),
                Metadata::Child(root) => return root,
                Metadata::Parent(next) => parent = next,
            }
        }
        None
    }

    fn select(&self, here: &str, start: SystemTime, reported: Option<&str>, requested: Option<&str>) -> Option<Session> {
        let exact = reported.filter(|id| valid_id(id)).or_else(|| requested.filter(|id| valid_id(id)));
        let Some(id) = exact else {
            // A newer transcript can belong to another terminal in this directory.
            let mut rows = self.list(Some(here), 2, start);
            return if rows.len() == 1 { rows.pop().filter(|s| valid_id(&s.id)) } else { None };
        };
        // The agent can legitimately resume a session from a different directory,
        // or close before writing a local transcript. Reject known child threads.
        let mut row = Session { id: id.into(), cwd: String::new(), title: String::new(), updated: start };
        let mut line = Vec::new();
        match self.record(id, &mut line) {
            Some(Metadata::Child(root)) => row.id = root?,
            Some(Metadata::Parent(parent)) => row.id = self.root(parent, &mut line)?,
            Some(Metadata::Main { title, .. }) => row.title = title,
            None => (),
        }
        self.load_titles(std::slice::from_mut(&mut row), &mut line);
        Some(row)
    }
}

pub fn codex_root(id: &str) -> Option<String> {
    let history = History::new("codex");
    let mut line = Vec::new();
    match history.record(id, &mut line)? {
        Metadata::Child(root) => root,
        Metadata::Parent(parent) => history.root(parent, &mut line),
        Metadata::Main { .. } => None,
    }
}

fn ago(t: SystemTime) -> String {
    let s = t.elapsed().unwrap_or_default().as_secs();
    match s {
        0..90 => "just now".into(),
        90..5400 => format!("{}m ago", (s + 30) / 60),
        5400..129600 => format!("{}h ago", (s + 1800) / 3600),
        _ => format!("{}d ago", (s + 43200) / 86400),
    }
}

/// Grok keeps its sessions in its own database, so its command lists them.
fn show_grok(chosen: bool, args: &[String], c: &Config) -> anyhow::Result<i32> {
    let Some(bin) = cli::binary("grok", c) else {
        if chosen {
            eprintln!("revl: could not find grok. Set REVL_GROK_BIN.");
        }
        return Ok(if chosen { 127 } else { 0 });
    };
    println!("{} · {} {}", style::brand(), style::agent("grok"), style::frost("sessions"));
    let mut cmd = cli::command(&bin);
    cmd.arg("sessions");
    if !args.get(1).is_some_and(|s| matches!(s.as_str(), "list" | "search" | "delete" | "help")) {
        cmd.arg("list");
    }
    let code = cmd.args(&args[1..]).status()?.code().unwrap_or(1);
    println!("resume with  revl --grok --resume <id>\n");
    Ok(code)
}

pub fn show(which: Option<&str>, args: &[String], c: &Config) -> anyhow::Result<i32> {
    let all = args.iter().any(|s| s == "--all");
    let limit =
        args.windows(2).find(|a| matches!(a[0].as_str(), "-n" | "--limit")).and_then(|a| a[1].parse::<usize>().ok()).unwrap_or(20).max(1);
    for agent in ["claude", "codex"] {
        if which.is_some_and(|s| s != agent) {
            continue;
        }
        let location = if all { "all folders".into() } else { env::current_dir().unwrap_or_default().display().to_string() };
        println!(
            "{} · {} {}\n{}",
            style::brand(),
            style::agent(agent),
            style::frost(&format!("sessions in {location}")),
            style::frost(&"─".repeat(60))
        );
        let rows = History::new(agent).list((!all).then_some(location.as_str()), limit, SystemTime::UNIX_EPOCH);
        if rows.is_empty() {
            println!("  (no sessions)")
        }
        for s in rows {
            println!(
                "  {}  {}  {}  {}",
                style::ice(&s.id),
                style::frost(&format!("{:8}", ago(s.updated))),
                if s.title.is_empty() { style::frost("(untitled)") } else { style::snow(&s.title) },
                if all { style::frost(&s.cwd) } else { String::new() }
            )
        }
        println!("resume with  revl --{agent} --resume <id>\n");
    }
    let code = if which.is_none_or(|s| s == "grok") { show_grok(which.is_some(), args, c)? } else { 0 };
    if !all {
        println!("--all for every folder, -n <count> for more")
    }
    Ok(code)
}

pub fn hint(agent: &str, start: SystemTime, reported: Option<&str>, requested: Option<&str>) {
    let here = env::current_dir().unwrap_or_default();
    if agent == "grok" && reported.or(requested).is_none() {
        // Leaving from the welcome screen starts no session.
        return;
    }
    if let Some(s) = History::new(agent).select(&here.to_string_lossy(), start, reported, requested) {
        println!(
            "\n{} · {agent} session  {}\n  {}\n\n  resume revl --{agent} --resume {}\n  list   revl --{agent} sessions\n",
            style::brand(),
            style::snow(&s.title),
            style::ice(&s.id),
            s.id
        )
    } else {
        println!("\n{} · To find a session, run revl --{agent} sessions\n", style::brand())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::{fs, io::Write, time::Duration};

    #[test]
    fn newest_limits_candidates_across_batches_after_filtering() {
        let files = (0..BATCH * 100).map(|n| (SystemTime::UNIX_EPOCH + Duration::from_secs(n as u64), PathBuf::from(n.to_string())));
        let mut opened = 0;
        let found: Vec<_> = newest(files, 2, |p| {
            opened += 1;
            let n: usize = p.to_str()?.parse().ok()?;
            n.is_multiple_of(2).then_some(n)
        })
        .map(|(_, n)| n)
        .collect();
        assert_eq!(found, [BATCH * 100 - 2, BATCH * 100 - 4]);
        assert_eq!(opened, 4 * 100);
        // A large --limit must not cause a proportional up-front allocation.
        assert_eq!(newest(std::iter::empty(), usize::MAX, Some).count(), 0);
    }

    #[test]
    fn title_index_recovers_after_oversized_and_invalid_records() {
        let mut rows = [Session { updated: SystemTime::UNIX_EPOCH, id: "1".into(), title: String::new(), cwd: String::new() }];
        let mut line = Vec::new();
        let giant = std::io::repeat(b'x').take(32 * PREFIX);
        let other = b"\n\xff\n{\"id\":\"1\",\"thread_name\":\"old\"}\n{\"id\":\"1\",\"thread_name\":\"new\\nname\"}";
        titles(BufReader::new(giant.chain(&other[..])), &mut rows, &mut line);
        assert_eq!(rows[0].title, "new name");
        assert!(line.capacity() <= 2 * PREFIX as usize);
    }

    #[test]
    fn metadata_stops_at_cwd_or_prefix() {
        let mut transcript = tempfile::NamedTempFile::new().unwrap();
        writeln!(transcript, r#"{{"type":"session_meta","payload":{{"cwd":"here","source":"cli"}}}}"#).unwrap();
        writeln!(transcript, r#"{{"cwd":"here","type":"user","message":{{"content":"First question"}}}}"#).unwrap();
        writeln!(transcript, "{}", "x".repeat(PREFIX as usize)).unwrap();
        writeln!(transcript, r#"{{"title":"out of bounds"}}"#).unwrap();
        let mut line = Vec::new();
        assert_eq!(metadata(transcript.path(), false, &mut line), Some(Metadata::Main { cwd: "here".into(), title: String::new() }));
        assert_eq!(line.capacity(), 0);
        assert_eq!(
            metadata(transcript.path(), true, &mut line),
            Some(Metadata::Main { cwd: "here".into(), title: "First question".into() })
        );
        assert!(line.capacity() <= 2 * PREFIX as usize);
    }

    const ROOT: &str = "00000000-0000-0000-0000-000000000001";
    const FORK: &str = "00000000-0000-0000-0000-000000000002";
    const CHILD: &str = "00000000-0000-0000-0000-000000000003";
    const MISSING: &str = "00000000-0000-0000-0000-000000000004";

    #[test]
    fn metadata_requires_explicit_child_markers_and_a_valid_root() {
        let parse = |payload: Value| rollout(json!({"type":"session_meta","payload":payload}).to_string().as_bytes(), CHILD);
        for key in ["parent_thread_id", "parent_session_id", "parent_id"] {
            assert_eq!(parse(json!({"cwd":"here",key:ROOT})), Some(Metadata::Parent(ROOT.into())));
        }
        for source in [json!({"subagent":{"thread_spawn":{}}}), json!("subagent")] {
            assert_eq!(parse(json!({"cwd":"here","source":source,"session_id":ROOT})), Some(Metadata::Child(Some(ROOT.into()))));
        }
        for invalid in [CHILD, "invalid", "--last"] {
            assert_eq!(parse(json!({"cwd":"here","thread_source":"subagent","session_id":invalid})), Some(Metadata::Child(None)));
        }
        assert_eq!(
            parse(
                json!({"cwd":"here","forked_from_id":ROOT,"source":"cli","parent_thread_id":null,"base_instructions":{"text":"subagent"}})
            ),
            Some(Metadata::Main { cwd: "here".into(), title: String::new() })
        );
    }

    #[test]
    fn exit_uses_footer_or_explicit_resume_before_unique_recent_roots() {
        let tmp = tempfile::tempdir().unwrap();
        let history = History { dir: tmp.path().into(), claude: false };
        let dir = history.dir.join("sessions");
        fs::create_dir_all(&dir).unwrap();
        let write = |id: &str, payload: Value| {
            let file = dir.join(format!("rollout-date-{id}.jsonl"));
            fs::write(&file, json!({"type":"session_meta","payload":payload}).to_string()).unwrap();
            file
        };
        let select = |reported, requested| history.select("here", SystemTime::UNIX_EPOCH, reported, requested).map(|s| s.id);
        write(CHILD, json!({"id":CHILD,"cwd":"here","parent_thread_id":FORK,"session_id":ROOT,"thread_source":"subagent"}));
        assert_eq!(select(None, None), None);
        assert_eq!(select(Some(CHILD), None), Some(ROOT.into()));
        assert_eq!(select(None, Some(CHILD)), Some(ROOT.into()));
        let root = write(ROOT, json!({"cwd":"here","source":"cli"}));
        let after = fs::metadata(root).unwrap().modified().unwrap() + Duration::from_millis(1);
        assert!(history.select("here", after, None, None).is_none());
        assert_eq!(select(None, None), Some(ROOT.into()));
        write(FORK, json!({"cwd":"here","forked_from_id":ROOT,"source":"cli"}));
        assert_eq!(select(None, None), None);
        assert_eq!(select(None, Some(FORK)), Some(FORK.into()));
        assert_eq!(select(Some(ROOT), Some(FORK)), Some(ROOT.into()));
        assert_eq!(select(Some(MISSING), Some(FORK)), Some(MISSING.into()));
        assert_eq!(select(Some("bad"), Some("--last")), None);
        write(CHILD, json!({"id":CHILD,"source":{"subagent":{"thread_spawn":{"parent_thread_id":FORK}}}}));
        write(FORK, json!({"id":FORK,"parent_thread_id":ROOT}));
        assert_eq!(select(Some(CHILD), None), Some(ROOT.into()));
        write(FORK, json!({"id":FORK,"parent_thread_id":CHILD}));
        assert_eq!(select(Some(CHILD), None), None);
    }
}
