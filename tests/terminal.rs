#[path = "../scripts/support/mod.rs"]
mod support;
use alacritty_terminal::term::{TermMode, test::TermSize};
use anyhow::{Result, ensure};
use std::{
    env, fs,
    io::{self, Read, Write},
    time::{Duration, Instant},
};
use support::{Session, size, wrapper};

const EXIT_ID: &str = "11111111-2222-4333-8444-999999999999";

#[test]
#[ignore]
fn resume_fixture() {
    let args: Vec<_> = env::args().collect();
    assert_eq!(&args[1..3], ["resume", EXIT_ID]);
    std::process::exit(0);
}

#[test]
fn old_child_id_launches_the_main_codex_session() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let folder = tmp.path().join("sessions");
    fs::create_dir(&folder)?;
    let child = "88888888-9999-4aaa-8bbb-cccccccccccc";
    let header = serde_json::json!({
        "type":"session_meta",
        "payload":{"id":child,"cwd":tmp.path(),"session_id":EXIT_ID,"thread_source":"subagent"}
    });
    fs::write(folder.join(format!("rollout-date-{child}.jsonl")), header.to_string())?;
    let mut cmd = wrapper()?;
    cmd.env("REVL_HOME", tmp.path());
    cmd.env("CODEX_HOME", tmp.path());
    cmd.env("REVL_CODEX_BIN", env::current_exe()?);
    cmd.args(["--codex", "--resume", child, "--", "--exact", "resume_fixture", "--ignored", "--nocapture"]);
    let mut s = Session::new(cmd, 100, 20)?;
    let start = Instant::now();
    loop {
        s.pump(40)?;
        if let Some(status) = s.child.try_wait()? {
            assert!(status.success(), "{}", s.text());
            break;
        }
        ensure!(start.elapsed() < Duration::from_secs(15), "resume timeout");
    }
    s.pump(250)?;
    assert!(s.text().contains(&format!("revl --codex --resume {EXIT_ID}")), "{}", s.text());
    Ok(())
}

#[test]
#[ignore]
fn exit_fixture() {
    let agent = env::var("FIXTURE_AGENT").unwrap();
    if agent == "codex" {
        for key in ["CODEX_THREAD_ID", "CODEX_SESSION_ID"] {
            assert!(env::var_os(key).is_none());
        }
    }
    if agent == "grok" {
        assert_eq!(env::var("GROK_THEME").as_deref(), Ok(if env::var_os("FIXTURE_OWN").is_some() { "tokyonight" } else { "terminal" }));
    } else {
        assert!(env::var_os("GROK_THEME").is_none());
    }
    print!("\x1b[?1049hStarting {agent}\x1b[?1049l\r\n");
    if agent == "codex" {
        print!("To continue this session, run \x1b[32mcodex resume ");
    } else {
        print!("Resume this session with:\r\n  \x1b[32m{agent} --resume ");
    }
    io::stdout().flush().unwrap();
    print!("{EXIT_ID}\x1b[0m\r\n");
    io::stdout().flush().unwrap();
    std::process::exit(0);
}

#[test]
fn resume_uses_the_agent_footer_even_with_a_newer_unrelated_transcript() -> Result<()> {
    for (agent, own) in [("codex", false), ("claude", false), ("grok", false), ("grok", true)] {
        let tmp = tempfile::tempdir()?;
        let mut cmd = wrapper()?;
        cmd.cwd(tmp.path());
        for var in ["REVL_HOME", "CODEX_HOME", "CLAUDE_CONFIG_DIR", "GROK_HOME"] {
            cmd.env(var, tmp.path());
        }
        for var in ["GROK_THEME", "LC_GROK_THEME"] {
            cmd.env_remove(var);
        }
        if own {
            cmd.env("FIXTURE_OWN", "1");
            cmd.env("GROK_THEME", "tokyonight");
        }
        let other = "88888888-9999-4aaa-8bbb-cccccccccccc";
        let folder = tmp.path().join("sessions");
        fs::create_dir(&folder)?;
        let file = fs::File::create(folder.join(format!("rollout-date-{other}.jsonl")))?;
        serde_json::to_writer(&file, &serde_json::json!({"type":"session_meta","payload":{"id":other,"cwd":tmp.path()}}))?;
        file.set_modified(std::time::SystemTime::now() + Duration::from_secs(30))?;
        cmd.env("FIXTURE_AGENT", agent);
        cmd.env("CODEX_THREAD_ID", other);
        cmd.env("CODEX_SESSION_ID", other);
        cmd.env(format!("REVL_{}_BIN", agent.to_uppercase()), env::current_exe()?);
        cmd.arg(format!("--{agent}"));
        if agent == "claude" {
            cmd.arg("--revl-no-settings");
        }
        cmd.args(["--", "--exact", "exit_fixture", "--ignored", "--nocapture"]);
        let mut s = Session::new(cmd, 82, 20)?;
        let start = Instant::now();
        while s.child.try_wait()?.is_none() {
            s.pump(40)?;
            ensure!(start.elapsed() < Duration::from_secs(15), "timeout waiting for {agent}");
        }
        s.pump(250)?;
        let screen = s.text();
        assert!(screen.contains(&format!("revl --{agent} --resume {EXIT_ID}")), "{agent}: {screen}");
        assert!(!screen.contains(other));
    }
    Ok(())
}

#[test]
fn update_prints_status_and_exits_from_an_interactive_prompt() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let mut cmd = portable_pty::CommandBuilder::new(env!("CARGO_BIN_EXE_revl"));
    cmd.env("REVL_HOME", tmp.path());
    cmd.env("REVL_CLAUDE_BIN", env::current_exe()?);
    cmd.env("REVL_CODEX_BIN", env::current_exe()?);
    cmd.arg("--update");
    let mut s = Session::new(cmd, 120, 24)?;
    let start = Instant::now();
    let status = loop {
        s.pump(50)?;
        if let Some(status) = s.child.try_wait()? {
            break status;
        }
        ensure!(start.elapsed() < Duration::from_secs(15), "--update did not exit\n{}", s.text());
    };
    s.pump(100)?;
    let screen = s.text();
    assert!(screen.contains(concat!("Installed    revl ", env!("CARGO_PKG_VERSION"))), "{screen}");
    // The check must also return to the shell when both feeds are offline.
    match status.exit_code() {
        0 => {
            assert!(screen.contains("Latest       revl "), "{screen}");
            assert!(!screen.contains("https://") && !screen.contains("Downloading"), "{screen}");
        }
        1 => assert!(screen.contains("could not verify the latest release"), "{screen}"),
        code => panic!("unexpected --update exit code {code}\n{screen}"),
    }
    assert!(!screen.contains("Default agent") && !screen.contains("Merry Christmas"));
    assert!(!tmp.path().join("config.json").exists());
    assert!(!s.screen.mode().contains(TermMode::ALT_SCREEN));
    Ok(())
}

#[test]
fn first_launch_selects_once_and_setup_can_change_defaults() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let path = tmp.path().join("config.json");
    let start = |setup: bool| -> Result<Session> {
        let mut cmd = portable_pty::CommandBuilder::new(env!("CARGO_BIN_EXE_revl"));
        for agent in ["REVL_CLAUDE_BIN", "REVL_CODEX_BIN", "REVL_GROK_BIN"] {
            cmd.env(agent, env::current_exe()?);
        }
        cmd.env("REVL_HOME", tmp.path());
        cmd.env("REVL_NO_UPDATE_CHECK", "1");
        if setup {
            cmd.arg("--setup");
        } else {
            cmd.args(["--revl-no-settings", "--", "--exact", "fixture", "--ignored", "--nocapture"]);
        }
        Session::new(cmd, 100, 30)
    };
    for first in [true, false] {
        let mut s = start(false)?;
        if first {
            s.until(|t| t.contains("3  Grok Build") && t.contains("Default agent [1/2/3]"))?;
            s.writer.write_all(b"2\r")?;
            s.until(|t| t.contains("[y/N]"))?;
            s.writer.write_all(b"\r")?;
        }
        s.until(|t| t.contains("❯ prompt"))?;
        s.writer.write_all(b"!")?;
        let saved: serde_json::Value = serde_json::from_slice(&fs::read(&path)?)?;
        assert_eq!(saved, serde_json::json!({"agent":"codex","yolo":false}));
    }
    let mut s = start(true)?;
    s.until(|t| t.contains("Default agent [1/2/3]"))?;
    s.writer.write_all(b"1\r")?;
    s.until(|t| t.contains("[y/N]"))?;
    s.writer.write_all(b"y\r")?;
    s.until(|t| t.contains("skipped (yolo)"))?;
    let saved: serde_json::Value = serde_json::from_slice(&fs::read(path)?)?;
    assert_eq!(saved, serde_json::json!({"agent":"claude","yolo":true}));
    Ok(())
}

#[test]
#[ignore]
fn history_fixture() {
    crossterm::terminal::enable_raw_mode().unwrap();
    for i in 1..=80 {
        print!("history-{i:03}\r\n");
    }
    io::stdout().flush().unwrap();
    let mut buf = [0; 1];
    io::stdin().read_exact(&mut buf).unwrap();
}

#[test]
fn wheel_history() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let mut cmd = wrapper()?;
    cmd.env("REVL_CLAUDE_BIN", env::current_exe()?);
    cmd.env("REVL_HOME", tmp.path());
    cmd.env("CLAUDE_CONFIG_DIR", tmp.path());
    cmd.args([
        "--claude",
        "--revl-no-settings",
        "--band",
        "--holiday",
        "christmas",
        "--",
        "--exact",
        "history_fixture",
        "--ignored",
        "--nocapture",
    ]);
    let mut s = Session::new(cmd, 30, 15)?;
    s.until(|t| t.contains("history-080") && t.contains("Merry Christmas"))?;
    assert!(s.screen.mode().contains(TermMode::MOUSE_REPORT_CLICK | TermMode::SGR_MOUSE));
    s.writer.write_all(b"\x1b[<64;4;7M")?;
    s.until(|t| t.contains("history-077") && !t.contains("history-080") && t.contains("Merry Christmas"))?;
    s.writer.write_all(b"\x1b[<65;4;7M")?;
    s.until(|t| t.contains("history-080") && t.contains("Merry Christmas"))?;
    s.writer.write_all(b"!")?;
    Ok(())
}

#[test]
#[ignore]
fn no_mouse_fixture() {
    crossterm::terminal::enable_raw_mode().unwrap();
    if env::var_os("FIXTURE_ALT").is_some() {
        print!("\x1b[?1049h");
    }
    print!("❯ prompt");
    io::stdout().flush().unwrap();
    let mut buf = [0; 1];
    io::stdin().read_exact(&mut buf).unwrap();
}

/// The wheel is never left to the terminal, which would turn it into Up and Down, except for Codex on its own screen.
#[test]
fn wheel_is_not_arrow_keys() -> Result<()> {
    for (agent, alt, mouse) in [("claude", false, true), ("claude", true, true), ("codex", false, true), ("codex", true, false)] {
        let tmp = tempfile::tempdir()?;
        let mut cmd = wrapper()?;
        cmd.env(if agent == "claude" { "REVL_CLAUDE_BIN" } else { "REVL_CODEX_BIN" }, env::current_exe()?);
        cmd.env("REVL_HOME", tmp.path());
        cmd.env("CLAUDE_CONFIG_DIR", tmp.path());
        if alt {
            cmd.env("FIXTURE_ALT", "1");
        }
        cmd.args([&format!("--{agent}"), "--revl-no-settings", "--", "--exact", "no_mouse_fixture", "--ignored", "--nocapture"]);
        let mut s = Session::new(cmd, 60, 15)?;
        s.until(|t| t.contains("❯ prompt"))?;
        s.pump(300)?;
        assert_eq!(s.screen.mode().contains(TermMode::MOUSE_REPORT_CLICK | TermMode::SGR_MOUSE), mouse, "{agent}, alternate screen: {alt}");
        s.writer.write_all(b"!")?;
    }
    Ok(())
}

// Re-enter this test executable as the child so the suite needs no installed agent.
#[test]
#[ignore]
fn fixture() {
    assert_eq!(env::var("REVL").unwrap(), "1");
    crossterm::terminal::enable_raw_mode().unwrap();
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::System::Console::*;
        let h = GetStdHandle(STD_INPUT_HANDLE);
        assert_ne!(SetConsoleMode(h, ENABLE_VIRTUAL_TERMINAL_INPUT), 0);
    }
    let mut input = io::stdin();
    let mut buf = [0; 512];
    let mut value = String::new();
    print!("\x1b[?1049h\x1b[?1003h\x1b[?1006h\x1b[?2004h\x1b[?1004h\x1b]0;fixture\x07");
    loop {
        let (w, h) = crossterm::terminal::size().unwrap();
        print!(
            "\x1b[?2026h\x1b[H\x1b[2JHello 世界\r\nsize {w}x{h}\r\n{value}\x1b[{};1H{}\r\n❯ prompt\x1b[?2026l",
            h - 3,
            "─".repeat(w as usize)
        );
        io::stdout().flush().unwrap();
        let n = input.read(&mut buf).unwrap();
        if n == 0 || buf[..n].contains(&b'!') {
            std::process::exit(7)
        }
        value.push_str(&String::from_utf8_lossy(&buf[..n]).escape_debug().to_string());
    }
}
fn launch(extra: &[&str]) -> Result<(Session, tempfile::TempDir)> {
    let tmp = tempfile::tempdir()?;
    let mut cmd = wrapper()?;
    cmd.env("REVL_CLAUDE_BIN", env::current_exe()?);
    cmd.env("REVL_HOME", tmp.path());
    cmd.env("CLAUDE_CONFIG_DIR", tmp.path());
    cmd.args(["--claude", "--revl-no-settings"]);
    cmd.args(extra);
    cmd.args(["--", "--exact", "fixture", "--ignored", "--nocapture"]);
    let mut s = Session::new(cmd, 100, 30)?;
    s.until(|text| text.contains("❯ prompt"))?;
    Ok((s, tmp))
}
#[test]
fn interactive() -> Result<()> {
    let (mut s, tmp) = launch(&["--max", "--holiday", "christmas"])?;
    let text = s.text();
    assert!(text.contains("Hello 世界") && text.contains("size 100x29") && text.contains("Christmas") && text.contains('━'));
    assert!(s.screen.mode().contains(TermMode::ALT_SCREEN | TermMode::SGR_MOUSE | TermMode::BRACKETED_PASTE));
    s.writer.write_all(b"typing")?;
    s.until(|text| text.contains("typing"))?;
    s.writer.write_all(b"\x1b\x13")?;
    s.until(|text| text.contains("snow off"))?;
    fs::write(tmp.path().join("config.json"), r#"{"band":{"enabled":false},"lights":{"enabled":false}}"#)?;
    s.until(|text| !text.contains('━') && !text.contains("Christmas"))?;
    s.master.resize(size(120, 38))?;
    s.screen.resize(TermSize::new(120, 38));
    s.pump(300)?;
    s.writer.write_all(b"a")?;
    s.until(|text| text.contains("size 120x38"))?;
    s.writer.write_all(b"!")?;
    let start = Instant::now();
    loop {
        s.pump(50)?;
        if let Some(status) = s.child.try_wait()? {
            assert_eq!(status.exit_code(), 7);
            break;
        }
        ensure!(start.elapsed() < Duration::from_secs(5), "timeout")
    }
    s.pump(100)?;
    assert!(!s.screen.mode().intersects(TermMode::ALT_SCREEN | TermMode::SGR_MOUSE));
    Ok(())
}
#[test]
fn plain() -> Result<()> {
    let (mut s, _tmp) = launch(&["--revl-plain"])?;
    assert!(!s.text().contains('━'));
    assert!(s.text().contains("size 100x30"));
    s.writer.write_all(b"!")?;
    Ok(())
}

#[test]
fn live_calendar_edits_and_preset_changes_preserve_the_prompt() -> Result<()> {
    let (mut s, tmp) = launch(&["--band", "--no-particles"])?;
    let path = tmp.path().join("config.json");
    fs::write(&path, r#"{"holiday":"eid"}"#)?;
    s.until(|t| t.contains("Eid Mubarak") && t.contains("❯ prompt"))?;
    fs::write(&path, r#"{"holiday":"unknown"}"#)?;
    s.pump(450)?;
    s.writer.write_all(b"\x1b\x10")?;
    s.until(|t| t.contains("Eid Mubarak") && t.contains("calm"))?;
    fs::write(&path, r#"{"holiday":"lantern","holidays":{"lantern":{"greeting":"春節快樂","motif":"lanterns"}}}"#)?;
    s.until(|t| t.contains("春節快樂") && !t.contains("Eid Mubarak") && t.contains("❯ prompt"))?;
    s.writer.write_all(b"!")?;
    Ok(())
}
