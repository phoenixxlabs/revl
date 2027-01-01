//! First interactive launch and explicit reconfiguration.

use crate::{
    cli,
    config::{self, Config},
    style,
};
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use std::io::{self, BufRead, Write};

pub fn saved_agent(file: &Value) -> Option<&str> {
    file["agent"].as_str().filter(|name| cli::known(name))
}

fn answer(input: &mut impl BufRead, prompt: &str) -> Result<String> {
    print!("{prompt} ");
    io::stdout().flush()?;
    let mut line = String::new();
    ensure!(input.read_line(&mut line)? > 0, "setup cancelled, no changes saved");
    Ok(line.trim().to_ascii_lowercase())
}

fn ask(input: &mut impl BufRead, prompt: &str, yes: &[&str], no: &[&str]) -> Result<bool> {
    loop {
        let answer = answer(input, prompt)?;
        if yes.contains(&answer.as_str()) {
            return Ok(true);
        }
        if no.contains(&answer.as_str()) {
            return Ok(false);
        }
        println!("Choose one of the listed options.");
    }
}

fn choose<'a>(installed: &[(&'a str, &str)], input: &mut impl BufRead) -> Result<&'a str> {
    println!("{}  Choose your default agent", style::brand());
    for (n, (_, name)) in installed.iter().enumerate() {
        println!("  {}  {name}", n + 1);
    }
    let numbers: Vec<_> = (1..=installed.len()).map(|n| n.to_string()).collect();
    loop {
        let answer = answer(input, &format!("Default agent [{}]", numbers.join("/")))?;
        if let Some((_, (id, _))) = numbers.iter().zip(installed).find(|(n, (id, _))| **n == answer || *id == answer) {
            return Ok(id);
        }
        println!("Choose one of the listed options.");
    }
}

fn select(file: &mut Value, installed: &[(&str, &str)], reset: bool, permissions: bool, input: &mut impl BufRead) -> Result<bool> {
    let agent = match installed {
        [] => {
            eprintln!("revl: install Claude Code, Codex or Grok Build, or set REVL_CLAUDE_BIN, REVL_CODEX_BIN or REVL_GROK_BIN.");
            return Ok(false);
        }
        [(only, _)] => only,
        _ => match saved_agent(file) {
            Some(saved) if !reset && installed.iter().any(|(id, _)| *id == saved) => saved,
            _ => choose(installed, input)?,
        },
    };
    println!("{}  Default agent  {}", style::brand(), style::agent(agent));
    let agent = json!(agent);
    if reset || (permissions && !file["yolo"].is_boolean()) {
        println!("YOLO skips permission prompts for every agent and bypasses the Codex sandbox.");
        let yolo = ask(input, "Enable YOLO by default? [y/N]", &["y", "yes", "yolo"], &["", "n", "no", "safe"])?;
        file["yolo"] = json!(yolo);
    }
    file["agent"] = agent;
    Ok(true)
}

pub fn configure(file: &mut Value, c: &Config, reset: bool, permissions: bool) -> Result<bool> {
    let installed: Vec<_> = cli::AGENTS.into_iter().filter(|(agent, _)| cli::binary(agent, c).is_some()).collect();
    if !select(file, &installed, reset, permissions, &mut io::stdin().lock())? {
        return Ok(false);
    }
    config::save(&config::path(), &format!("{file:#}\n"))?;
    if !reset {
        println!("Change these settings with revl --setup.");
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detection_and_choices() {
        for only in cli::AGENTS {
            let agent = only.0;
            let mut file = json!({"extra":42});
            assert!(select(&mut file, &[only], false, true, &mut &b"\n"[..]).unwrap());
            assert_eq!(file, json!({"agent":agent,"yolo":false,"extra":42}));
        }
        let mut file = json!({});
        assert!(!select(&mut file, &[], false, true, &mut &b""[..]).unwrap());
        assert!(select(&mut file, &cli::AGENTS, false, true, &mut &b"bad\n2\nmaybe\ny\n"[..]).unwrap());
        assert_eq!(file, json!({"agent":"codex","yolo":true}));
        assert!(select(&mut file, &cli::AGENTS, true, true, &mut &b"1\nno\n"[..]).unwrap());
        assert_eq!(file, json!({"agent":"claude","yolo":false}));
        // Only installed agents are numbered, and a saved one that is gone is asked about again.
        assert!(select(&mut file, &cli::AGENTS[1..], false, false, &mut &b"3\n2\n"[..]).unwrap());
        assert_eq!(file, json!({"agent":"grok","yolo":false}));
    }

    #[test]
    fn preserve_preferences_and_cancel_cleanly() {
        let mut file = json!({"agent":"codex","extra":42});
        let original = file.clone();
        assert!(select(&mut file, &cli::AGENTS, false, false, &mut &b""[..]).unwrap());
        assert_eq!(file, original);
        assert!(select(&mut file, &cli::AGENTS, true, true, &mut &b"1\n"[..]).is_err());
        assert_eq!(file, original);
        assert!(select(&mut file, &cli::AGENTS, false, true, &mut &b"y\n"[..]).unwrap());
        assert_eq!(file, json!({"agent":"codex","yolo":true,"extra":42}));
    }
}
