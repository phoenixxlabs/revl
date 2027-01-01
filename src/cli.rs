//! Separate wrapper flags from arguments owned by the agent.

use crate::config::{self, Config};
use crate::holiday::Selection;
use std::{
    env,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Default)]
pub struct Options {
    holiday: Selection,
    inspect_date: Option<String>,
    pub agent: Option<String>,
    pub preset: Option<String>,
    pub yolo: Option<bool>,
    resume: Option<String>,
    last: bool,
    pub santa: bool,
    pub sleigh: bool,
    pub plain: bool,
    pub no_settings: bool,
    pub defaults: Option<Vec<String>>,
    pub action: String,
    pub rest: Vec<String>,
    pub log: Option<PathBuf>,
    effects: Vec<String>,
}

/// Every agent Revl can run, by command and by name.
pub const AGENTS: [(&str, &str); 3] = [("claude", "Claude Code"), ("codex", "Codex"), ("grok", "Grok Build")];

pub fn known(agent: &str) -> bool {
    AGENTS.iter().any(|(id, _)| *id == agent)
}

/// Accept the flags from before the rename, and a prefix on any wrapper option.
fn canonical(arg: &str) -> String {
    let Some(rest) = arg.strip_prefix("--revl-").or_else(|| arg.strip_prefix("--xmas-")) else { return arg.into() };
    match rest.split('=').next() {
        Some("preview" | "today" | "holidays" | "setup") => format!("--{rest}"),
        _ => format!("--revl-{rest}"),
    }
}

impl Options {
    pub fn parse(args: impl Iterator<Item = String>) -> Self {
        let mut a = args.peekable();
        let mut p = Self::default();
        let mut christmas = false;
        while let Some(raw) = a.next() {
            let s = canonical(&raw);
            match s.as_str() {
                "--" => {
                    p.rest.extend(a);
                    break;
                }
                "--claude" | "--codex" | "--grok" => p.agent = Some(s[2..].into()),
                "--calm" | "--festive" | "--max" => p.preset = Some(s[2..].into()),
                "--update" => p.action = "check-update".into(),
                "--safe" => p.yolo = Some(false),
                "--yolo" | "-b" | "-y" => p.yolo = Some(true),
                "--setup" => p.action = "setup".into(),
                "--continue" | "--last" => p.last = true,
                "--resume" | "-r" => p.resume = Some(a.next_if(|v| !v.starts_with('-')).unwrap_or_default()),
                _ if s.starts_with("--resume=") => p.resume = Some(s[9..].into()),
                "--revl-default" => {
                    let mut words = vec![];
                    while let Some(w) = a.next_if(|w| !w.starts_with('-')) {
                        words.push(w)
                    }
                    p.defaults = Some(words)
                }
                "--revl-plain" => p.plain = true,
                "--revl-no-settings" => p.no_settings = true,
                "--santa" | "--sleigh" => {
                    christmas = true;
                    p.santa |= s == "--santa";
                    p.sleigh |= s == "--sleigh";
                }
                "--visit" => p.santa = true,
                "--flyby" => p.sleigh = true,
                "--holidays" => p.action = "holidays".into(),
                "--preview" | "--today" => p.action = s[2..].into(),
                _ if s.starts_with("--preview=") || s.starts_with("--today=") => {
                    let (action, date) = s[2..].split_once('=').unwrap();
                    p.action = action.to_owned();
                    p.inspect_date = Some(date.into());
                }
                _ if matches!(s.split('=').next(), Some("--holiday" | "--holiday-date" | "--greeting")) => {
                    let (key, value) = match s.split_once('=') {
                        Some((key, v)) => (key, v.to_owned()),
                        None => (s.as_str(), a.next_if(|v| !v.starts_with('-')).unwrap_or_default()),
                    };
                    match key {
                        "--holiday" => p.holiday.id = Some(value),
                        "--holiday-date" => p.holiday.date = Some(value),
                        _ => p.holiday.greeting = Some(value),
                    }
                }
                "--no-snow" | "--no-particles" | "--no-lights" | "--no-logo" | "--band" => p.effects.push(s),
                "--revl-config" | "--revl-update-agents" | "--revl-update" | "--revl-help" | "--revl-version" | "--revl-doctor" => {
                    p.action = s[7..].into()
                }
                "--revl-log" => p.log = Some(config::home("revl").join("revl.log")),
                _ if s.starts_with("--revl-log=") => p.log = Some(s[11..].into()),
                _ => p.rest.push(raw),
            }
        }
        if christmas && p.holiday.id.is_none() {
            p.holiday.id = Some("christmas".into());
        }
        if p.agent.is_none() && matches!(&p.rest[..], [v] if matches!(v.as_str(), "help" | "-h" | "--help")) {
            p.action = "help".into()
        }
        p
    }

    pub fn date(&self) -> anyhow::Result<chrono::NaiveDate> {
        if matches!(self.action.as_str(), "preview" | "today")
            && let Some(date) = &self.inspect_date
        {
            let parsed = date.parse::<chrono::NaiveDate>().ok().filter(|d| d.to_string() == *date);
            return parsed.ok_or_else(|| anyhow::anyhow!("expected a valid YYYY-MM-DD date"));
        }
        Ok(chrono::Local::now().date_naive())
    }

    pub fn config(&self, file: &serde_json::Value, preset: Option<&str>) -> anyhow::Result<Config> {
        let mut c = config::resolve(file, preset.or(self.preset.as_deref()), &self.holiday, self.date()?)?;
        c.band.enabled |= self.holiday.greeting.is_some() || self.holiday.date.is_some();
        for f in &self.effects {
            match f.as_str() {
                "--no-snow" | "--no-particles" => c.snow.enabled = false,
                "--no-lights" => c.lights.enabled = false,
                "--no-logo" => {
                    c.logo.enabled = false;
                    c.codex.logo = false;
                    c.grok.logo = false;
                }
                "--band" => c.band.enabled = true,
                _ => (),
            }
        }
        c.flyby.enabled |= self.sleigh;
        c.visit.enabled |= self.santa;
        Ok(c)
    }

    pub fn interactive(&self, agent: &str) -> bool {
        let commands = match agent {
            "claude" => {
                "agents attach auth auto-mode doctor gateway import install logs mcp plugin plugins purge respawn rm setup-token stop kill ultrareview update upgrade"
            }
            "grok" => {
                "about agent agent-host ah automations bedrock clone cloud completions disk-usage doctor du env export generate-rule help inspect leader login logout mcp memory models persist plugin rule sessions setup team trace update usage v version whoami worker worktree wrap"
            }
            _ => {
                "agents exec e review login logout mcp plugin app-server remote-control app completion update doctor sandbox debug apply a queue archive delete migrate-rollouts migrate-nfs-db unarchive cloud exec-server features help"
            }
        };
        let headless = match agent {
            "claude" => &["-p"][..],
            "grok" => &["-p", "--single", "--prompt-file", "--prompt-json"],
            _ => &[],
        };
        !self.rest.iter().any(|s| {
            matches!(s.as_str(), "--print" | "-v" | "-V" | "--version" | "-h" | "--help")
                || headless.contains(&s.split('=').next().unwrap())
        }) && !self.rest.first().is_some_and(|a| commands.split_whitespace().any(|s| s == a))
    }

    pub fn args(&self, agent: &str, c: &Config, settings: Option<PathBuf>) -> Vec<String> {
        let mut out = vec![];
        let has = |keys: &[&str]| self.rest.iter().any(|s| keys.contains(&s.split('=').next().unwrap()));
        let yolo = self.yolo.unwrap_or(c.yolo);
        if agent == "claude" {
            if let Some(p) = settings.filter(|_| !has(&["--settings"])) {
                out.extend(["--settings".into(), p.to_string_lossy().into_owned()]);
            }
            if yolo && !has(&["--dangerously-skip-permissions", "--permission-mode"]) {
                out.push("--dangerously-skip-permissions".into())
            }
            if self.last {
                out.push("--continue".into())
            } else if let Some(id) = &self.resume {
                out.push("--resume".into());
                if !id.is_empty() {
                    out.push(id.clone())
                }
            }
        } else if agent == "grok" {
            if yolo && !has(&["--always-approve", "--yolo", "--permission-mode"]) {
                out.push("--always-approve".into())
            }
            if self.last {
                out.push("--continue".into())
            } else if let Some(id) = &self.resume {
                out.push("--resume".into());
                if !id.is_empty() {
                    out.push(id.clone())
                }
            }
        } else {
            if yolo && !has(&["--dangerously-bypass-approvals-and-sandbox", "--yolo", "-a", "--ask-for-approval", "-s", "--sandbox"]) {
                out.push("--dangerously-bypass-approvals-and-sandbox".into())
            }
            if env::var_os("ZELLIJ").is_some()
                && !has(&["--no-alt-screen"])
                && !self.rest.iter().any(|s| s.starts_with("tui.alternate_screen"))
            {
                out.extend(["-c".into(), "tui.alternate_screen=\"always\"".into()])
            }
            let sub = self.rest.iter().find(|s| !s.starts_with('-')).map(String::as_str);
            if !matches!(sub, Some("resume" | "fork")) && (self.last || self.resume.is_some()) {
                out.push("resume".into());
                if self.last {
                    out.push("--last".into())
                } else if let Some(id) = &self.resume
                    && !id.is_empty()
                {
                    out.push(id.clone())
                }
            } else if self.last && matches!(sub, Some("resume" | "fork")) {
                out.extend(self.rest.clone());
                out.push("--last".into());
                return out;
            }
        }
        out.extend(self.rest.clone());
        out
    }
}

/// Only use explicit IDs. A picker, name, or fork may open a different thread.
pub fn requested_id(agent: &str, args: &[String]) -> Option<usize> {
    let opt = |flag: &str| args.iter().position(|s| s == flag).map(|i| i + 1);
    let index = if agent == "codex" {
        opt("resume")?
    } else {
        if args.iter().any(|s| matches!(s.as_str(), "--fork-session" | "--continue")) {
            return None;
        }
        opt("--resume").or_else(|| opt("-r")).or_else(|| opt("--session-id"))?
    };
    crate::sessions::valid_id(args.get(index)?).then_some(index)
}

fn executable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        path.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    }
    #[cfg(not(unix))]
    path.is_file()
}

pub fn binary(agent: &str, c: &Config) -> Option<PathBuf> {
    let configured = match agent {
        "claude" => &c.claude.bin,
        "grok" => &c.grok.bin,
        _ => &c.codex.bin,
    };
    for p in [config::var(&format!("{}_BIN", agent.to_uppercase())).map(PathBuf::from), configured.clone()].into_iter().flatten() {
        if p.is_file() {
            return Some(p);
        }
    }
    let mut dirs: Vec<_> = env::split_paths(&env::var_os("PATH").unwrap_or_default()).collect();
    if cfg!(windows) {
        if let Some(dir) = env::var_os("APPDATA") {
            dirs.push(PathBuf::from(dir).join("npm"))
        }
        if let Some(dir) = env::var_os("LOCALAPPDATA") {
            dirs.push(PathBuf::from(dir).join("Programs/OpenAI/Codex/bin"))
        }
    }
    if agent == "grok" {
        dirs.push(config::home(agent).join("bin"))
    }
    let mut fallback = None;
    for dir in dirs {
        if !cfg!(windows) {
            let p = dir.join(agent);
            if executable(&p) {
                return Some(p);
            }
            continue;
        }
        let p = dir.join(format!("{agent}.exe"));
        if p.is_file() {
            return Some(p);
        }
        let native = match agent {
            "claude" => Some("node_modules/@anthropic-ai/claude-code/bin/claude.exe"),
            "codex" => Some("node_modules/@openai/codex/bin/codex.js"),
            _ => None,
        };
        if let Some(native) = native.map(|path| dir.join(path)).filter(|path| path.is_file()) {
            if agent == "claude" {
                return Some(native);
            }
            fallback.get_or_insert(native);
        }
        let cmd = dir.join(format!("{agent}.cmd"));
        if cmd.is_file() {
            fallback.get_or_insert(cmd);
        }
    }
    fallback
}

pub fn command(bin: &Path) -> Command {
    if matches!(bin.extension().and_then(|s| s.to_str()), Some("js" | "mjs" | "cjs")) {
        let mut cmd = Command::new("node");
        cmd.arg(bin);
        cmd
    } else {
        Command::new(bin)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn parse(s: &str) -> Options {
        Options::parse(s.split_whitespace().map(String::from))
    }

    #[test]
    fn routing() {
        assert_eq!(parse("--holiday eid -- --holiday auto --flyby").rest, ["--holiday", "auto", "--flyby"]);
        for s in ["auth", "mcp list", "-p hi", "--version"] {
            assert!(!parse(s).interactive("claude"))
        }
        for s in ["-p profile", "resume", "fork"] {
            assert!(parse(s).interactive("codex"))
        }
        assert!(!parse("exec hi").interactive("codex"));
        for s in ["-p hi", "--single=hi", "--prompt-file x", "update --check", "login", "--version"] {
            assert!(!parse(s).interactive("grok"), "{s}")
        }
        for s in ["", "dashboard", "fix the tests", "--minimal", "-w"] {
            assert!(parse(s).interactive("grok"), "{s}")
        }
        assert_eq!(parse("--grok").agent.as_deref(), Some("grok"));
        assert_eq!(parse("--update").action, "check-update");
        assert_eq!(parse("--revl-update").action, "update");
        assert_eq!(parse("--revl-update-agents").action, "update-agents");
        for name in ["default", "update", "preview=2027-01-01", "today", "log=x"] {
            let (old, new) = (parse(&format!("--xmas-{name}")), parse(&format!("--revl-{name}")));
            assert!(old.rest.is_empty());
            assert_eq!((old.action, old.inspect_date, old.log, old.defaults), (new.action, new.inspect_date, new.log, new.defaults));
        }
        assert_eq!(parse("--xmas-unknown").rest, ["--xmas-unknown"]);
        assert_eq!(parse("-- --update").rest, ["--update"]);
        assert_eq!(parse("-- --safe --max").rest, ["--safe", "--max"]);
    }

    #[test]
    fn launch() {
        let c = parse("").config(&serde_json::json!({}), None).unwrap();
        assert!(!parse("").args("codex", &c, None).iter().any(|s| s.starts_with("--dangerously")));
        assert!(!parse("--safe").args("codex", &c, None).iter().any(|s| s.starts_with("--dangerously")));
        assert_eq!(parse("--safe --resume abc").args("claude", &c, None), ["--resume", "abc"]);
        assert_eq!(
            parse("--yolo --last --settings foo").args("claude", &c, Some("x".into())),
            ["--dangerously-skip-permissions", "--continue", "--settings", "foo"]
        );
        assert_eq!(parse("--yolo --last").args("grok", &c, None), ["--always-approve", "--continue"]);
        assert_eq!(parse("-b --permission-mode plan").args("grok", &c, None), ["--permission-mode", "plan"]);
        assert_eq!(parse("--resume").args("grok", &c, None), ["--resume"]);
        assert!(parse("--last").args("codex", &c, None).ends_with(&["resume".into(), "--last".into()]));
        assert!(!parse("-b --sandbox read-only").args("codex", &c, None).iter().any(|s| s.starts_with("--dangerously")));
    }

    #[test]
    fn resume_id_tracks_the_actual_command_and_ignores_forks() {
        let id = "00000000-0000-4000-8000-000000000001";
        let c = parse("").config(&serde_json::json!({}), None).unwrap();
        for (agent, _) in AGENTS {
            for args in [format!("--resume={id}"), format!("--resume {id}"), format!("-r {id}")] {
                let launched = parse(&args).args(agent, &c, None);
                assert_eq!(launched[requested_id(agent, &launched).unwrap()], id);
            }
        }
        let last = parse("resume --last").args("codex", &c, None);
        assert!(last.ends_with(&["resume".into(), "--last".into()]));
        for (agent, args) in [
            ("codex", format!("fork {id}")),
            ("claude", format!("--fork-session --resume {id}")),
            ("grok", format!("--fork-session --resume {id}")),
            ("codex", "--resume project".to_owned()),
        ] {
            assert_eq!(requested_id(agent, &parse(&args).args(agent, &c, None)), None);
        }
    }

    #[test]
    fn one_run_permissions() {
        for (agent, bypass) in [
            ("claude", "--dangerously-skip-permissions"),
            ("codex", "--dangerously-bypass-approvals-and-sandbox"),
            ("grok", "--always-approve"),
        ] {
            for saved in [true, false] {
                let c = parse("").config(&serde_json::json!({"yolo":saved}), None).unwrap();
                let uses = |args: &str| parse(args).args(agent, &c, None).iter().any(|a| a == bypass);
                assert_eq!(uses(""), saved);
                assert!(!uses("-b --safe"));
                for flag in ["-b", "-y", "--yolo"] {
                    let opts = parse(&format!("--{agent} {flag}"));
                    assert_eq!(opts.agent.as_deref(), Some(agent));
                    assert!(opts.rest.is_empty());
                    assert!(opts.args(agent, &c, None).iter().any(|a| a == bypass));
                }
            }
        }
        assert_eq!(parse("-- -b -y").rest, ["-b", "-y"]);
    }
}
