use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};
fn cmd(dir: &Path) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_revl"));
    // An empty PATH keeps agents installed on this machine out of the tests.
    c.current_dir(dir)
        .env("PATH", "")
        .env("REVL_HOME", dir)
        .env("CLAUDE_CONFIG_DIR", dir)
        .env("CODEX_HOME", dir)
        .env("GROK_HOME", dir)
        .env("REVL_NO_UPDATE_CHECK", "1");
    c
}
#[test]
fn defaults() {
    let tmp = tempfile::tempdir().unwrap();
    let d = tmp.path();
    let path = d.join("config.json");
    fs::write(&path, "{").unwrap();
    assert!(!cmd(d).args(["--revl-default", "safe"]).output().unwrap().status.success());
    assert_eq!(fs::read_to_string(&path).unwrap(), "{");
    fs::write(&path, r#"{"snow":{"wind":2},"extra":42}"#).unwrap();
    assert!(cmd(d).args(["--revl-default", "codex", "safe"]).output().unwrap().status.success());
    let saved: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(saved, json!({"snow":{"wind":2},"extra":42,"agent":"codex","yolo":false}));
    assert_eq!(cmd(d).args(["--revl-default", "bad"]).output().unwrap().status.code(), Some(2));
}
#[test]
fn sessions() {
    let tmp = tempfile::tempdir().unwrap();
    let d = tmp.path();
    let current = d.display().to_string();
    let name: String = current.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let dir = d.join("projects").join(name);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("one.jsonl"),
        format!(
            "garbage\n{}\n{}",
            json!({"cwd":current,"type":"user","message":{"content":[{"type":"text","text":"First question"}]}}),
            json!({"customTitle":"Saved title"})
        ),
    )
    .unwrap();
    fs::write(dir.join("two.jsonl"), r#"{"cwd":"elsewhere","title":"Other folder"}"#).unwrap();
    fs::write(dir.join("side.jsonl"), json!({"cwd":current,"isSidechain":true,"title":"Sidechain"}).to_string()).unwrap();
    let id = "a1234567-1234-abcd-1234-123456789012";
    let child = "b1234567-1234-abcd-1234-123456789012";
    let fork = "c1234567-1234-abcd-1234-123456789012";
    fs::create_dir(d.join("sessions")).unwrap();
    fs::write(
        d.join("sessions").join(format!("rollout-date-{id}.jsonl")),
        format!("{}{}", json!({"payload":{"cwd":current}}), "x".repeat(100000)),
    )
    .unwrap();
    for (name, payload) in [
        (fork, json!({"id":fork,"cwd":current,"forked_from_id":id,"source":"cli"})),
        (
            child,
            json!({
                "id":child,"cwd":current,"base_instructions":{"text":"a".repeat(24000)},
                "source":{"subagent":{"thread_spawn":{"parent_thread_id":id}}}
            }),
        ),
    ] {
        fs::write(
            d.join("sessions").join(format!("rollout-date-{name}.jsonl")),
            json!({"type":"session_meta","payload":payload}).to_string(),
        )
        .unwrap();
    }
    fs::write(d.join("session_index.jsonl"), json!({"id":id,"thread_name":"Thread title"}).to_string()).unwrap();
    let output = |args: &[&str]| String::from_utf8(cmd(d).args(args).output().unwrap().stdout).unwrap();
    let here = output(&["sessions"]);
    assert!(here.contains("Saved title") && here.contains("Thread title") && !here.contains("Other folder"), "{here}");
    assert!(here.contains(fork) && !here.contains(child) && !here.contains("Sidechain"), "{here}");
    let all = output(&["--claude", "sessions", "--all"]);
    assert!(all.contains("Other folder") && !all.contains(id) && !all.contains("Sidechain"));
    let both = output(&["sessions", "--all", "--limit", "2"]);
    assert!(both.contains(fork) && both.contains(id) && !both.contains(child), "{both}");
}
#[test]
fn pipes() {
    let d = tempfile::tempdir().unwrap();
    let r = cmd(d.path()).env("REVL_CLAUDE_BIN", env!("CARGO_BIN_EXE_revl")).args(["--claude", "--", "--revl-version"]).output().unwrap();
    assert!(r.status.success());
    assert_eq!(String::from_utf8(r.stdout).unwrap().trim(), concat!("revl ", env!("CARGO_PKG_VERSION")));
}

#[test]
fn inspect_dates_offline_without_persisting_or_starting_an_agent() {
    let tmp = tempfile::tempdir().unwrap();
    let d = tmp.path();
    let text = |args: &[&str]| {
        let output = cmd(d).args(args).output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        String::from_utf8(output.stdout).unwrap()
    };
    assert!(text(&["--preview=2027-01-01"]).contains("Happy New Year"));
    let ordinary = text(&["--preview=2027-01-02"]);
    assert!(ordinary.contains("Saturday · 2 January") && !ordinary.contains("days to"));
    assert!(text(&["--preview=2027-01-02", "--holiday", "next"]).contains("35 days to Lunar New Year"));
    assert!(text(&["--preview=2027-03-28"]).contains("Happy Easter"));
    let claude = text(&["--claude", "--preview=2027-03-28"]);
    assert!(claude.contains("Claude Code") && claude.contains("▌   ▌"));
    assert!(!text(&["--claude", "--no-logo", "--preview=2027-03-28"]).contains("▌   ▌"));
    let overlapping = text(&["--today=2027-12-25"]);
    assert!(overlapping.contains("Christmas") && overlapping.contains("Hanukkah"));
    assert!(text(&["--today=2027-01-02"]).contains("No holiday today"));
    assert!(!cmd(d).arg("--preview=2027-02-29").output().unwrap().status.success());
    assert_eq!(fs::read_dir(d).unwrap().count(), 0);
}

#[test]
fn holiday_preview_is_local_and_respects_cli_overrides() {
    let tmp = tempfile::tempdir().unwrap();
    let d = tmp.path();
    let path = d.join("config.json");
    let preview = |args: &[&str]| {
        let result = cmd(d).arg("--preview").args(args).output().unwrap();
        assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
        let frame = String::from_utf8(result.stdout).unwrap();
        assert!(!frame.contains('\x1b'));
        frame
    };
    assert!(preview(&["--holiday=diwali"]).contains("Happy Diwali"));
    assert!(preview(&["--holiday", "Launch Day", "--holiday-date", "09-03"]).contains("Happy Launch Day"));
    assert!(preview(&["--sleigh"]).contains("Merry Christmas"));
    assert_eq!(fs::read_dir(d).unwrap().count(), 0);
    let custom = json!({
        "holiday":"party",
        "holidays":{"party":{"name":"Garden Party","motif":"blossom","greeting":"春の庭へようこそ","date":"08-10"}}
    });
    fs::write(&path, custom.to_string()).unwrap();
    let frame = preview(&[]);
    assert!(frame.contains("春の庭へようこそ") && !frame.contains("Christmas"));
    assert!(preview(&["--holiday", "halloween", "--greeting=Trick or treat"]).contains("Trick or treat"));
    let list = cmd(d).arg("--holidays").output().unwrap();
    let list = String::from_utf8(list.stdout).unwrap();
    assert!(list.contains("party") && list.contains("halloween") && list.contains("christmas"));
    for args in [&["--holiday", "misspelled"][..], &["--holiday-date", "13-40"], &["--holiday"], &["--greeting"]] {
        assert!(!cmd(d).arg("--preview").args(args).output().unwrap().status.success());
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), custom.to_string());
    assert!(!cmd(d).args(["--revl-default", "holiday", "unknown"]).output().unwrap().status.success());
    assert_eq!(fs::read_to_string(&path).unwrap(), custom.to_string());
    assert!(cmd(d).args(["--revl-default", "holiday", "halloween"]).output().unwrap().status.success());
    assert!(preview(&[]).contains("Happy Halloween"));
    assert!(preview(&["--holiday", "party"]).contains("春の庭へようこそ"));
}

#[test]
fn installed_xmas_copies_accept_this_build() {
    // Repeat the check that xmas 0.4.4 runs on a download before installing it.
    let tmp = tempfile::tempdir().unwrap();
    let old = tmp.path().join(format!("xmas{}", std::env::consts::EXE_SUFFIX));
    fs::copy(env!("CARGO_BIN_EXE_revl"), &old).unwrap();
    let r = Command::new(&old).arg("--xmas-version").env("XMAS_NO_UPDATE_CHECK", "1").env("XMAS_HOME", tmp.path()).output().unwrap();
    assert!(r.status.success());
    assert_eq!(String::from_utf8_lossy(&r.stdout).trim(), concat!("xmas ", env!("CARGO_PKG_VERSION")));
    assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 1);
}
