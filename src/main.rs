//! Command dispatch and lifecycle for the revl terminal wrapper.

mod cli;
mod config;
mod effects;
mod holiday;
mod host;
mod input;
mod links;
mod platform;
mod release;
mod screen;
mod self_update;
mod sessions;
mod setup;
mod snow;
mod sprites;
mod style;
mod update;

use anyhow::Result;
use config::{Config, log};
use serde_json::json;
use std::{
    env,
    io::{self, IsTerminal},
    time::SystemTime,
};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn tty() -> bool {
    io::stdin().is_terminal() && io::stdout().is_terminal()
}

fn defaults(words: &[String]) -> Result<i32> {
    let mut v = config::read()?;
    let mut args = words.iter();
    while let Some(s) = args.next() {
        match s.as_str() {
            agent if cli::known(agent) => v["agent"] = json!(agent),
            "safe" | "yolo" => v["yolo"] = json!(s == "yolo"),
            "holiday" => {
                let Some(id) = args.next() else {
                    eprintln!("revl: expected a name after holiday, see --holidays");
                    return Ok(2);
                };
                v["holiday"] = json!(id);
            }
            _ => {
                eprintln!("revl: unknown default '{s}', use claude, codex, grok, safe, yolo or holiday NAME");
                return Ok(2);
            }
        }
    }
    let c = cli::Options::default().config(&v, None)?;
    if !words.is_empty() {
        config::save(&config::path(), &format!("{v:#}\n"))?
    }
    println!(
        "agent         {}\npermissions   {}\nholiday       {} ({})\nchange with revl --revl-default [claude|codex|grok] [safe|yolo] [holiday NAME]",
        style::ice(if setup::saved_agent(&v).is_some() { &c.agent } else { "auto (choose on first launch)" }),
        style::ice(if c.yolo { "skipped (yolo)" } else { "asked (safe)" }),
        v["holiday"].as_str().unwrap_or("auto"),
        style::ice(&c.holiday.name)
    );
    Ok(0)
}

fn doctor(c: &Config) -> i32 {
    let mut bad = false;
    let mut check = |label: &str, good: bool, info: String| {
        bad |= !good;
        println!("{:4} {label}  {info}", if good { "ok" } else { "FAIL" })
    };
    check("platform", true, format!("{} {}", env::consts::OS, env::consts::ARCH));
    check("defaults", true, format!("{}, permissions {}", c.agent, if c.yolo { "skipped" } else { "asked" }));
    let pty = portable_pty::native_pty_system().openpty(screen::Size::new((80, 24), false).pty());
    check("PTY", pty.is_ok(), pty.err().map(|e| e.to_string()).unwrap_or_default());
    for (agent, _) in cli::AGENTS {
        if let Some(bin) = cli::binary(agent, c) {
            let output = cli::command(&bin).arg("--version").output();
            check(
                agent,
                output.as_ref().is_ok_and(|o| o.status.success()),
                format!(
                    "{}  {}",
                    bin.display(),
                    output.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned()).unwrap_or_else(|e| e.to_string())
                ),
            )
        } else if agent != "grok" || c.agent == agent {
            check(agent, false, format!("not found, set REVL_{}_BIN", agent.to_uppercase()))
        }
    }
    check("terminal", true, if tty() { format!("{:?}", crossterm::terminal::size()) } else { "not a TTY".into() });
    match config::claude_settings(c) {
        Ok(p) => check("holiday settings and theme", true, p.display().to_string()),
        Err(e) => check("holiday settings and theme", false, e.to_string()),
    }
    let mixed = config::mixed_settings();
    if !mixed.is_empty() {
        let path = config::home("claude").join("settings.json");
        println!("note {} in {} will mix with each holiday's own lines", mixed.join(" and "), path.display());
    }
    check("config", config::read().is_ok(), config::path().display().to_string());
    i32::from(bad)
}

fn run() -> Result<i32> {
    let p = cli::Options::parse(env::args().skip(1));
    if let Some(path) = p.log.clone().or_else(|| config::var("LOG").map(Into::into)) {
        let _ = config::LOG.set(path);
    }
    if let Err(e) = config::migrate() {
        eprintln!("revl: could not copy your xmas settings: {e}");
    }
    match p.action.as_str() {
        "help" => {
            style::help();
            return Ok(0);
        }
        "check-update" => return update::check(false),
        "update" => return update::check(true),
        "config" => {
            println!("{}", config::path().display());
            return Ok(0);
        }
        _ => (),
    }
    if let Some(words) = &p.defaults {
        return defaults(words);
    }
    let mut file = config::read()?;
    if p.action == "today" {
        holiday::show_day(&file, p.date()?)?;
        return Ok(0);
    }
    if p.action == "holidays" {
        holiday::list(&file, chrono::Local::now().date_naive())?;
        return Ok(0);
    }
    let mut c = p.config(&file, None)?;
    match p.action.as_str() {
        "preview" => {
            effects::preview(&c, &p)?;
            return Ok(0);
        }
        "version" | "doctor" => {
            // Older updaters check the name as well as the version.
            println!("{} {VERSION}", if self_update::legacy() { "xmas" } else { "revl" });
            if let Some(s) = update::known(update::allowed(&c)) {
                println!("{s} is out, run revl --revl-update")
            }
            return Ok(if p.action == "doctor" { doctor(&c) } else { 0 });
        }
        "update-agents" => return update::agents(&c),
        _ => (),
    }
    if p.rest.first().is_some_and(|a| a == "sessions") {
        return sessions::show(p.agent.as_deref(), &p.rest, &c);
    }
    let setup = p.action == "setup";
    if setup && !tty() {
        anyhow::bail!("setup needs an interactive terminal. Use revl --revl-default claude|codex|grok safe|yolo in scripts.");
    }
    if setup || p.agent.is_none() {
        let missing = cli::binary(&c.agent, &c).is_none();
        let unconfigured = setup::saved_agent(&file).is_none();
        if missing
            && unconfigured
            && let Some((agent, _)) = cli::AGENTS.into_iter().find(|(agent, _)| cli::binary(agent, &c).is_some())
        {
            c.agent = agent.into();
        }
        let needs_setup = unconfigured || missing || (!file["yolo"].is_boolean() && p.yolo.is_none());
        if setup || (needs_setup && tty() && p.interactive(&c.agent)) {
            if !setup::configure(&mut file, &c, setup, p.yolo.is_none())? {
                return Ok(127);
            }
            if setup {
                return defaults(&[]);
            }
            c = p.config(&file, None)?;
        }
    }
    let agent = p.agent.as_ref().unwrap_or(&c.agent).clone();
    let Some(bin) = cli::binary(&agent, &c) else {
        eprintln!("revl: could not find {agent}. Set REVL_{}_BIN.", agent.to_uppercase());
        return Ok(127);
    };
    if !tty() || !p.interactive(&agent) {
        return match cli::command(&bin).args(&p.rest).status() {
            Ok(s) => Ok(s.code().unwrap_or(1)),
            Err(e) => {
                eprintln!("revl: cannot run {}: {e}", bin.display());
                Ok(127)
            }
        };
    }
    let update = if !p.plain && update::allowed(&c) { update::background(&agent, &bin) } else { None };
    let settings = if agent == "claude" && c.claude.inject_settings && !p.no_settings {
        config::claude_settings(&c).inspect_err(|e| log(e)).ok()
    } else {
        None
    };
    let mut args = p.args(&agent, &c, settings);
    let requested = cli::requested_id(&agent, &args);
    if agent == "codex"
        && let Some(index) = requested
        && let Some(root) = sessions::codex_root(&args[index])
    {
        eprintln!("revl · resuming the main Codex session {root} for this subagent");
        args[index] = root;
    }
    if self_update::legacy() {
        let _ = self_update::adopt().inspect_err(|e| log(format!("could not add revl: {e:#}")));
    }
    let start = SystemTime::now();
    let exit = host::run(&bin, &args, &p, c, &agent, update.as_deref(), file)?;
    if !p.plain {
        let selected = requested.filter(|_| exit.code == 0).map(|i| args[i].as_str());
        sessions::hint(&agent, start, exit.reported.as_deref(), selected)
    }
    if self_update::legacy() && !p.plain {
        println!("✦ xmas is now Revl. Run revl next time. The xmas command still works.")
    }
    if let Some(s) = update {
        println!("✦ revl · {s} is out, update with revl --revl-update")
    }
    Ok(exit.code)
}

fn main() {
    std::process::exit(run().unwrap_or_else(|e| {
        eprintln!("revl: {e:#}");
        1
    }))
}
