//! Restyle Grok for the day.
//!
//! Grok runs in its own terminal theme, which draws in the 16 basic colours on a clear
//! background. Those become the holiday's palette here. Text keeps the terminal's own
//! colour, and anything Grok paints in an exact colour stays as it is.

use super::{Scene, mascot, mix};
use crate::{config::Config, holiday::Holiday, screen::*};
use alacritty_terminal::vte::ansi::NamedColor;

const TEXT: u32 = 0xf5f7fc;
const DARK: u32 = 0x0c0f18;
const NAME: &str = "Grok Build";

fn basic(c: Color) -> Option<u8> {
    match c {
        Color::Named(n) if (n as usize) < 16 => Some(n as u8),
        Color::Indexed(n @ 0..16) => Some(n),
        _ => None,
    }
}

fn dot(c: &Cell) -> bool {
    ('⠁'..='⣿').contains(&c.c)
}

/// An empty cell, or one of the blank dots that pad Grok's logo.
fn empty(c: &Cell) -> bool {
    blank(c) || c.c == '\u{2800}'
}

/// Dark calendar colours still have to read as text.
fn readable(color: u32) -> u32 {
    let light = [(16, 0.3), (8, 0.59), (0, 0.11)].into_iter().map(|(s, k)| f64::from(color >> s & 255) * k).sum::<f64>();
    if light < 140. { mix(color, TEXT, (140. - light) / 200.) } else { color }
}

struct Palette {
    lead: u32,
    accent: u32,
    wire: u32,
    basic: [u32; 8],
}

impl Palette {
    fn new(h: &Holiday) -> Self {
        let [lead, shimmer, edge, accent] = h.colors.map(readable);
        let quiet = mix(0x8a90a0, accent, 0.15);
        // Red, green and yellow mean something in diffs and warnings, so they keep their hue.
        let basic = [quiet, 0xff7a85, 0x7bd88f, 0xf2cb6c, mix(edge, TEXT, 0.2), accent, shimmer, TEXT];
        Self { lead, accent, wire: mix(h.wire(), accent, 0.3), basic }
    }

    fn paint(&self, c: &mut Cell) {
        let ink = basic(c.fg);
        let plain = c.fg == Color::Named(NamedColor::Foreground);
        // A selected row is a hard white bar in the basic colours. Use a soft one in the holiday's.
        if c.flags.contains(Flags::INVERSE) && (plain || ink.is_some()) && !matches!(c.bg, Color::Spec(_)) {
            let (base, depth) = ink.map_or((self.lead, 0.3), |n| (self.basic[usize::from(n % 8)], 0.42));
            c.flags.remove(Flags::INVERSE);
            c.bg = rgb(mix(DARK, base, depth));
            c.fg = rgb(TEXT);
            return;
        }
        if let Some(n) = basic(c.bg) {
            c.bg = rgb(mix(DARK, self.basic[usize::from(n % 8)], 0.42));
            c.fg = rgb(TEXT);
            return;
        }
        let frame = ('\u{2500}'..='\u{257f}').contains(&c.c);
        if frame && (plain || matches!(ink, Some(0 | 8 | 7 | 15))) {
            c.fg = rgb(self.wire);
        } else if let Some(n) = ink {
            c.fg = rgb(self.basic[usize::from(n % 8)]);
        } else if plain {
            match c.c {
                '❯' => c.fg = rgb(self.lead),
                '◆' | '◈' | '◇' => c.fg = rgb(self.accent),
                _ => (),
            }
        }
    }
}

/// The lowest rounded box near the foot of the screen: top, bottom, left and right.
fn composer(g: &Grid) -> Option<(usize, usize, usize, usize)> {
    let h = g.len();
    let bottom = (h.saturating_sub(8)..h).rev().find(|&y| g[y].iter().any(|c| c.c == '╰'))?;
    let left = g[bottom].iter().position(|c| c.c == '╰')?;
    let right = g[bottom].iter().rposition(|c| c.c == '╯').filter(|&x| x >= left + 20)?;
    let top = (0..bottom).rev().find(|&y| g[y][left].c != '│')?;
    (g[top][left].c == '╭' && top + 1 < bottom).then_some((top, bottom, left, right))
}

/// Places where particles would get between the words: the welcome card, an open
/// menu on top of the prompt box, and a question that takes the box's place.
fn panels(g: &Grid, find: Option<(usize, usize, usize, usize)>, out: &mut Vec<(usize, usize, usize, usize)>) {
    let top = find.map_or(g.len(), |(top, ..)| top);
    for y in 0..top {
        let Some(a) = g[y].iter().position(|c| c.c == '╭') else { continue };
        let Some(b) = g[y].iter().rposition(|c| c.c == '╮').filter(|&b| b > a + 20) else { continue };
        let end = (y + 1..top).find(|&y| g[y][a].c != '│').unwrap_or(y);
        if g[end][a].c == '╰' {
            out.push((y, end, a, b));
        }
    }
    let Some((top, _, left, right)) = find else {
        let last = g.len() - 1;
        let bar = |row: &Vec<Cell>| row.iter().position(|c| c.c == '┃');
        if let Some((end, x)) = (g.len().saturating_sub(5)..=last).rev().find_map(|y| Some((y, bar(&g[y])?))) {
            let start = (0..end).rev().find(|&y| g[y][x].c != '┃').map_or(0, |y| y + 1);
            out.push((start, last, x, g[0].len() - 1));
        }
        return;
    };
    let rule = |y: usize| g[y][left..=right].iter().take_while(|c| c.c == '─').count() >= 20;
    if top > 1
        && rule(top - 1)
        && let Some(start) = (top.saturating_sub(24)..top - 1).rev().find(|&y| rule(y))
    {
        out.push((start, top, left, right));
    }
}

/// Swap words in place, without moving anything else on the row.
fn swap(row: &mut [Cell], start: usize, old: usize, new: &str) -> bool {
    let end = start + old;
    let tail = row[end..].windows(2).position(|pair| pair.iter().all(blank)).map_or(row.len(), |n| end + n);
    let width = new.chars().count();
    let last = tail + width.saturating_sub(old);
    if last > row.len() || !row[tail..last].iter().all(blank) || row.get(last).is_some_and(|c| !blank(c)) {
        return false;
    }
    let style = row[start].clone();
    let rest = row[end..tail].to_vec();
    row[start..tail].fill(Cell::default());
    for (cell, ch) in row[start..].iter_mut().zip(new.chars()) {
        cell.clone_from(&style);
        cell.c = ch;
    }
    row[start + width..start + width + rest.len()].clone_from_slice(&rest);
    true
}

fn hash(s: &str) -> usize {
    s.bytes().fold(0usize, |n, b| n.wrapping_mul(31).wrapping_add(b.into()))
}

/// A whole finished-turn line: "Worked for 3.6s", with nothing but a clock time after it.
fn finished(s: &str) -> bool {
    let Some(rest) = s.strip_prefix("Worked for ") else { return false };
    let time = rest.split("  ").next().unwrap();
    time.starts_with(|c: char| c.is_ascii_digit())
        && time.ends_with(['s', 'm', 'h'])
        && time.chars().all(|c| c.is_ascii_digit() || " .hms".contains(c))
}

fn words(row: &mut [Cell], text: &str, turn: usize, h: &Holiday) {
    let Some(start) = row.iter().position(|c| !empty(c)) else { return };
    let s = text.trim_start_matches([' ', '\u{2800}']);
    if finished(s) {
        let verbs = h.verbs();
        swap(row, start, "Worked".len(), verbs[hash(s) % verbs.len()]);
    } else if s.trim_end().ends_with("[stop]") && s.chars().skip(2).take(9).eq("Thinking…".chars()) {
        let lines = h.spinners();
        if !lines.is_empty() {
            swap(row, start + 2, "Thinking".len(), lines[turn % lines.len()]);
        }
    }
}

/// Grok's mark is a small planet of dots beside or above its name. Colour it
/// from top to bottom and seat the holiday's hat over its first row.
fn logo(g: &mut Grid, h: &Holiday) {
    let count = |row: &[Cell]| row.iter().filter(|c| dot(c)).count();
    let Some(top) = (1..g.len().saturating_sub(4)).find(|&y| g[y..y + 5].iter().all(|row| count(row) >= 4)) else { return };
    let rows = g[top..].iter().take_while(|row| count(row) >= 4).count();
    let edge = |row: &Vec<Cell>| Some((row.iter().position(dot)?, row.iter().rposition(dot)? + 1));
    let Some((left, right)) =
        g[top..top + rows].iter().filter_map(edge).reduce(|(a, b), (x, y)| (a.min(x), b.max(y))).filter(|(a, b)| rows < 10 && b - a < 20)
    else {
        return;
    };
    let [from, to, ..] = h.colors.map(readable);
    for (n, row) in g[top..top + rows].iter_mut().enumerate() {
        for cell in row[left..right].iter_mut().filter(|c| dot(c)) {
            cell.fg = rgb(mix(from, to, n as f64 / (rows - 1) as f64));
        }
    }
    // Hats are 18 half cells wide, so an odd gap is centred on half a cell.
    let Some(start) = (left + right).checked_sub(9) else { return };
    let (x, shift) = (start / 2, start % 2);
    let Some(row) = g[top].get_mut(x..x + 9 + shift) else { return };
    if row.iter().all(|c| empty(c) || dot(c)) {
        mascot::hat(row, h, shift);
    }
}

pub fn scan(scene: &mut Scene, g: &mut Grid, c: &Config, text: &mut String, turn: &mut usize) {
    let was = scene.working;
    scene.rules.clear();
    scene.panels.clear();
    scene.band_accessory = None;
    scene.working = false;
    scene.floor = g.len();
    let h = &c.holiday;
    let mut title = None;
    let find = composer(g);
    panels(g, find, &mut scene.panels);
    let (top, left, right) = find.map_or((g.len(), 0, g[0].len() - 1), |(top, _, left, right)| (top, left, right));
    for (y, row) in g.iter_mut().enumerate().take(top) {
        // A sidebar can share the row. Only read the conversation's own columns.
        let row = &mut row[left..=right];
        text.clear();
        text.extend(row.iter().map(|c| c.c));
        if title.is_none()
            && let Some(at) = text.find(NAME)
            && text[at + NAME.len()..].trim_start().starts_with(|c: char| c.is_ascii_digit())
        {
            title = Some((y, left + text[..at].chars().count()));
        }
        scene.working |= y + 12 >= top && text.trim_end().ends_with("[stop]");
        if c.words.enabled {
            let tip = text.trim_start();
            if y + 5 >= top && tip.starts_with("Tip: ") && find.is_some() {
                let start = text.chars().count() - tip.chars().count();
                let old = tip.trim_end().chars().count();
                let quips = h.quips();
                let first = hash(tip);
                // Take the first one that fits.
                let _ = (0..quips.len()).any(|n| swap(row, start + 5, old - 5, quips[(first + n) % quips.len()]));
            } else {
                words(row, text, *turn, h);
            }
        }
    }
    if scene.working && !was {
        *turn = turn.wrapping_add(1);
    }
    if c.grok.theme
        && let Some((y, x)) = title
    {
        for cell in &mut g[y][x..x + NAME.len()] {
            cell.fg = rgb(readable(h.colors[0]));
            cell.flags.insert(Flags::BOLD);
        }
    }
    if title.is_some() && c.grok.logo {
        logo(g, h);
    }
    if c.grok.theme {
        let palette = Palette::new(h);
        for cell in g.iter_mut().flatten() {
            palette.paint(cell);
        }
    }
    if let Some((top, bottom, left, _)) = find {
        for y in [top, bottom] {
            let start = left + 1;
            let end = start + g[y][start..].iter().take_while(|c| c.c == '─').count();
            if end >= start + 10 {
                scene.rules.push((y, start, end));
            }
        }
        scene.floor = top + 1;
    }
}

/// Ask Grok for its terminal theme, for this session only. A theme already chosen in the environment wins.
pub fn theme() -> impl Iterator<Item = (&'static str, &'static str)> {
    let chosen = ["GROK_THEME", "LC_GROK_THEME"].iter().any(|key| std::env::var_os(key).is_some_and(|v| !v.is_empty()));
    [("GROK_THEME", "terminal"), ("GROK_TERMINAL_THEME", "1")].into_iter().filter(move |_| !chosen)
}

/// Terminal details that don't always reach WSL. Without them Grok can't tell where it's running,
/// so it distrusts the clipboard and notifications.
pub fn wsl(get: impl Fn(&str) -> Option<String>, wl_copy: bool) -> Vec<(&'static str, &'static str)> {
    let has = |key: &str| get(key).is_some_and(|v| !v.is_empty());
    let mut vars = vec![];
    if !has("WSL_DISTRO_NAME") || ["SSH_CONNECTION", "SSH_TTY", "TMUX", "STY", "ZELLIJ"].into_iter().any(has) {
        return vars;
    }
    // Windows Terminal's own marker. Linux terminals opened from WSL name themselves.
    let known = [
        "WT_SESSION",
        "TERM_PROGRAM",
        "LC_TERMINAL",
        "TERMINAL_EMULATOR",
        "VTE_VERSION",
        "KITTY_WINDOW_ID",
        "WEZTERM_VERSION",
        "ALACRITTY_WINDOW_ID",
        "GHOSTTY_RESOURCES_DIR",
        "KONSOLE_VERSION",
        "TERMINATOR_UUID",
        "ITERM_PROFILE",
    ];
    if get("TERM").as_deref() == Some("xterm-256color") && !known.into_iter().any(has) {
        vars.push(("WT_SESSION", "00000000-0000-0000-0000-000000000000"));
    }
    // WSL's Wayland only accepts a copy from a focused window. Its X11 side has no such limit.
    if has("WAYLAND_DISPLAY") && has("DISPLAY") && !wl_copy {
        vars.push(("WAYLAND_DISPLAY", ""));
    }
    vars
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Options;

    const HOME: [&str; 16] = [
        "  ~/dev",
        "   ╭──────────────────────────────────────────────────────╮",
        "   │                                                      │",
        "   │  ⠀⠀⠀⠀⢀⣠⣴⣦⣄⡀⠀⠀⠀⠀   Grok Build  2.0.31                 │",
        "   │  ⠀⣀⣤⣶⣿⣿⣿⣿⣿⣿⣶⣤⣀⠀                                      │",
        "   │  ⠀⣿⣶⣤⣀⠀⠀⠀⠀⠀⠀⢠⣿⠀   Resume session           ctrl+r   │",
        "   │  ⠀⣿⣿⣿⣿⣷⣦⠀⠀⠀⣰⣿⣿⠀   Changelog                         │",
        "   │  ⠀⣿⣿⣿⣿⣿⣿⠀⠀⣰⣿⣿⣿⠀   Quit                     ctrl+q   │",
        "   │  ⠀⠉⠛⠿⣿⣿⣿⠀⣼⣿⠿⠛⠉⠀                                      │",
        "   ╰──────────────────────────────────────────────────────╯",
        "   Tip: Use Shift+Tab to cycle between modes like Plan mode.",
        "",
        "  ╭────────────────────────────────────────────────────────╮",
        "  │ ❯                                                      │",
        "  ╰──────────────────────────── Grok 4.7 · auto-review ────╯",
        "  dev ▾  Local ▾                                  [unified]",
    ];
    const TALK: [&str; 14] = [
        "  Today          │  ~/dev                                       21k / 256k",
        "  ◇ Worked for 9s│     ❯ Explain this",
        "                 │     Worked for 3 days on it, then stopped.",
        "                 │     Worked for 12s",
        "                 │     ┌──────┬──────┐",
        "                 │     │ Worked for 1m 3s                      2:33 PM",
        "                 │     └──────┴──────┘",
        "                 │     ◆ Thinking…",
        "                 │   ⠦ Thinking… 7.6s                       10s [stop]",
        "                 │",
        "                 │  ╭────────────────────────────────────────────────╮",
        "                 │  │ ❯ Worked for 5s                                │",
        "                 │  ╰─────────────────────────────── Grok 4.7 ───────╯",
        "                 │  Shift+Tab:mode                         [unified]",
    ];

    fn grid(rows: &[&str]) -> Grid {
        let line = |s: &&str| s.chars().chain(std::iter::repeat(' ')).take(76).map(|c| Cell { c, ..Cell::default() }).collect();
        rows.iter().map(line).collect()
    }

    fn text(row: &[Cell]) -> String {
        row.iter().map(|c| c.c).collect::<String>().trim_end().into()
    }

    fn config(args: &str) -> Config {
        Options::parse(args.split_whitespace().map(String::from)).config(&serde_json::json!({}), None).unwrap()
    }

    fn run(g: &mut Grid, c: &Config) -> Scene {
        let mut scene = Scene::default();
        scan(&mut scene, g, c, &mut String::new(), &mut 0);
        scene
    }

    #[test]
    fn welcome_wears_the_holiday_and_keeps_its_words() {
        for holiday in crate::holiday::designs() {
            let mut c = config("");
            c.holiday = holiday;
            let base = grid(&HOME);
            let mut g = base.clone();
            let scene = run(&mut g, &c);
            assert_eq!((scene.floor, scene.rules.as_slice()), (13, &[(12, 3, 59), (14, 3, 31)][..]), "{}", c.holiday.design);
            assert!(scene.panel(40, 4) && !scene.panel(40, 10) && !scene.panel(70, 4));
            assert!(g[3][9..19].iter().any(|cell| !dot(cell) && !blank(cell)), "{} has no hat", c.holiday.design);
            for (y, (row, old)) in g.iter().zip(&base).enumerate() {
                // The hat covers the top of the planet, and the tip line has the holiday's words.
                if y != 3 && y != 10 {
                    assert_eq!(text(row), text(old));
                }
            }
            assert_eq!(text(&g[3][23..]), text(&base[3][23..]));
            assert!(text(&g[10]).starts_with("   Tip: "));
            let fits = c.holiday.quips().iter().any(|s| s.chars().count() < 50);
            assert_eq!(text(&g[10]) != text(&base[10]), fits, "{}", text(&g[10]));
        }
    }

    #[test]
    fn phrases_replace_status_lines_only() {
        let c = config("--holiday halloween");
        let base = grid(&TALK);
        let mut g = base.clone();
        let scene = run(&mut g, &c);
        assert!(scene.working);
        assert_eq!(scene.floor, 11);
        let changed: Vec<_> = (0..g.len()).filter(|&y| text(&g[y]) != text(&base[y])).collect();
        assert_eq!(changed, [3, 8], "{}", text(&g[5]));
        assert!(text(&g[3]).ends_with(" for 12s") && !text(&g[3]).contains("Worked"));
        assert!(text(&g[8]).contains("Carving pumpkins… 7.6s") && text(&g[8]).ends_with("10s [stop]"));
        assert_eq!(g[8].iter().position(|cell| cell.c == '['), base[8].iter().position(|cell| cell.c == '['));
        let plain = Options::parse(["--holiday", "halloween"].map(String::from).into_iter());
        let c = plain.config(&serde_json::json!({"words":{"enabled":false},"grok":{"theme":false,"logo":false}}), None).unwrap();
        let mut g = base.clone();
        run(&mut g, &c);
        assert!(g == base);
    }

    #[test]
    fn questions_and_menus_stay_clear_of_particles() {
        let c = config("--holiday eid");
        let mut rows =
            vec!["  ◆ Init… 1.0s                            14s [stop]", "", "  ┃", "  ┃  git init", "  ┃  2 (●) Yes, proceed", "  ┃", ""];
        rows.push("  2/4:select");
        let scene = run(&mut grid(&rows), &c);
        assert!(scene.rules.is_empty() && scene.panel(30, 3) && !scene.panel(30, 1));
        let line = format!("  {}", "─".repeat(58));
        let mut rows = HOME.to_vec();
        rows.splice(10..12, [line.as_str(), "    /quit     Quit", line.as_str()]);
        let scene = run(&mut grid(&rows), &c);
        assert!(scene.panel(30, 11) && scene.floor == 14);
    }

    #[test]
    fn colours_follow_the_palette_but_exact_ones_stay() {
        let h = config("--holiday easter").holiday;
        let p = Palette::new(&h);
        let paint = |c: char, fg: Color, bg: Color, flags: Flags| {
            let mut cell = Cell { c, fg, bg, flags, ..Cell::default() };
            p.paint(&mut cell);
            cell
        };
        let (plain, clear) = (Cell::default().fg, Cell::default().bg);
        assert_eq!(paint('a', plain, clear, Flags::BOLD).fg, plain);
        assert_eq!(paint('a', rgb(0x123456), clear, Flags::empty()).fg, rgb(0x123456));
        assert_eq!(paint('a', rgb(1), rgb(2), Flags::INVERSE).flags, Flags::INVERSE);
        assert_eq!(
            paint('a', Color::Indexed(4), clear, Flags::empty()).fg,
            paint('a', Color::Named(NamedColor::BrightBlue), clear, Flags::empty()).fg
        );
        assert_eq!(paint('│', plain, clear, Flags::empty()).fg, rgb(p.wire));
        let selected = paint(' ', plain, clear, Flags::INVERSE | Flags::BOLD);
        assert_eq!((selected.flags, selected.fg), (Flags::BOLD, rgb(TEXT)));
        assert_ne!(selected.bg, clear);
        let light = |color: u32| [(16, 0.3), (8, 0.59), (0, 0.11)].into_iter().map(|(s, k)| f64::from(color >> s & 255) * k).sum::<f64>();
        for h in crate::holiday::designs() {
            for color in Palette::new(&h).basic {
                assert!(light(color) > 100., "{} {color:06x}", h.design);
            }
        }
        assert!(light(readable(0)) > 100.);
    }

    #[test]
    fn wsl_fills_in_only_what_is_missing() {
        let run = |extra: &[(&str, &str)], wl_copy| {
            let base = [("WSL_DISTRO_NAME", "Ubuntu"), ("TERM", "xterm-256color"), ("DISPLAY", ":0"), ("WAYLAND_DISPLAY", "wayland-0")];
            let vars: std::collections::HashMap<_, _> = base.iter().chain(extra).copied().collect();
            wsl(|key| vars.get(key).map(|v| v.to_string()), wl_copy).into_iter().map(|(key, _)| key).collect::<Vec<_>>()
        };
        assert_eq!(run(&[], false), ["WT_SESSION", "WAYLAND_DISPLAY"]);
        assert_eq!(run(&[], true), ["WT_SESSION"]);
        assert_eq!(run(&[("WT_SESSION", "x")], false), ["WAYLAND_DISPLAY"]);
        assert_eq!(run(&[("DISPLAY", "")], false), ["WT_SESSION"]);
        for own in [("TERM_PROGRAM", "vscode"), ("VTE_VERSION", "7600"), ("TERM", "xterm-kitty")] {
            assert!(run(&[own], true).is_empty(), "{own:?}");
        }
        for outside in [("WSL_DISTRO_NAME", ""), ("TMUX", "x"), ("SSH_TTY", "x")] {
            assert!(run(&[outside], false).is_empty(), "{outside:?}");
        }
    }

    #[test]
    fn swapped_words_need_room() {
        let mut g = grid(&["Worked for 1s  x"]);
        assert!(swap(&mut g[0], 0, 6, "Hid"));
        assert_eq!(text(&g[0]), "Hid for 1s     x");
        assert!(!swap(&mut g[0], 0, 3, "Illuminated"));
        assert_eq!(text(&g[0]), "Hid for 1s     x");
        let mut row = grid(&["Worked for 1s"])[0][..13].to_vec();
        assert!(!swap(&mut row, 0, 6, "Sparkled"));
    }
}
