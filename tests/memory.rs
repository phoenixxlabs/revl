//! Run with cargo test --release --locked --test memory -- --ignored --exact wrapper_memory --nocapture
//! Samples the Windows wrapper process alone, excluding the fixture, ConPTY and the test harness.

#![cfg(windows)]

#[path = "../scripts/support/mod.rs"]
mod support;
use anyhow::{Context, Result, ensure};
use std::{
    env,
    io::{self, Read, Write},
    process::Command,
    thread,
    time::Duration,
};
use support::{Session, wrapper};

const STAGES: [usize; 3] = [0, 80, 3000];

#[test]
#[ignore]
fn output_fixture() -> Result<()> {
    if env::var_os("REVL_MEMORY_FIXTURE").is_none() {
        return Ok(());
    }
    crossterm::terminal::enable_raw_mode()?;
    let mut out = io::stdout().lock();
    // Avoid automatic wrapping in the last column. Pace batches so ConPTY can
    // forward the rows instead of coalescing successive screen updates.
    write!(out, "\x1b[?7l")?;
    let mut rows = 0;
    for target in STAGES {
        while rows < target {
            rows += 1;
            write!(out, "{rows:0>160}\r\n")?;
            if rows % 20 == 0 {
                out.flush()?;
                thread::sleep(Duration::from_millis(20));
            }
        }
        write!(out, "ready-{target}\r")?;
        out.flush()?;
        io::stdin().read_exact(&mut [0])?;
    }
    Ok(())
}

#[test]
#[ignore]
fn wrapper_memory() -> Result<()> {
    println!("run rows private_bytes working_set_bytes");
    for run in 1..=3 {
        let tmp = tempfile::tempdir()?;
        let mut cmd = wrapper()?;
        cmd.env("REVL_HOME", tmp.path());
        cmd.env("CLAUDE_CONFIG_DIR", tmp.path());
        cmd.env("REVL_CLAUDE_BIN", env::current_exe()?);
        cmd.env("REVL_MEMORY_FIXTURE", "1");
        cmd.args(["--claude", "--revl-no-settings", "--", "--exact", "output_fixture", "--ignored", "--nocapture"]);
        let mut session = Session::new(cmd, 160, 45)?;
        let pid = session.child.process_id().context("missing wrapper PID")?;
        for target in STAGES {
            let ready = format!("ready-{target}");
            session.until(|text| text.contains(&ready))?;
            session.pump(400)?;
            let probe = Command::new("powershell.exe")
                .args(["-NoProfile", "-NonInteractive", "-Command"])
                .arg(format!("$p = Get-Process -Id {pid} -ErrorAction Stop; '{{0}} {{1}}' -f $p.PrivateMemorySize64, $p.WorkingSet64"))
                .output()?;
            ensure!(probe.status.success(), "{}", String::from_utf8_lossy(&probe.stderr));
            println!("{run} {target} {}", String::from_utf8_lossy(&probe.stdout).trim());
            session.writer.write_all(b" ")?;
        }
    }
    Ok(())
}
