//! Colours for the wrapper's own output. Redirected output stays plain.

use std::{
    env,
    io::{self, IsTerminal},
};

fn paint(text: &str, sgr: &str) -> String {
    if io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none() && env::var("TERM").as_deref() != Ok("dumb") {
        format!("\x1b[{sgr}m{text}\x1b[0m")
    } else {
        text.into()
    }
}

pub fn ice(s: &str) -> String {
    paint(s, "38;2;150;205;255")
}
pub fn frost(s: &str) -> String {
    paint(s, "38;2;112;140;170")
}
pub fn snow(s: &str) -> String {
    paint(s, "1;38;2;238;245;252")
}
pub fn agent(s: &str) -> String {
    let sgr = match s {
        "claude" => "1;38;2;232;90;104",
        "grok" => "38;2;190;170;245",
        _ => "38;2;126;200;150",
    };
    paint(s, sgr)
}

pub fn brand() -> String {
    format!("{} {}", ice("✦"), snow("revl"))
}

pub fn help() {
    let mut lines = include_str!("../assets/help.txt").lines();
    let title = lines.next().unwrap().trim_start_matches("✦ revl");
    println!("{}{}", brand(), frost(title));
    for line in lines {
        if line.starts_with("  ")
            && let Some((cmd, desc)) = line.split_at_checked(29)
        {
            println!("{}{}", ice(cmd), frost(desc));
        } else {
            println!("{}", frost(line))
        }
    }
    println!("{}  {}", frost("Config"), crate::config::path().display());
}
