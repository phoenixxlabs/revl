//! Find stable screen landmarks once per child update, then compose animation frames.

use crate::{
    cli::Options,
    config::{Band, Config, log},
    holiday::{Holiday, Motif},
    screen::*,
    snow::Snow,
    sprites::Sprites,
};

use regex::Regex;
use std::sync::LazyLock;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

#[path = "grok.rs"]
pub mod grok;
#[path = "mascot.rs"]
mod mascot;

pub fn mix(a: u32, b: u32, v: f64) -> u32 {
    [0, 8, 16]
        .into_iter()
        .map(|s| {
            let x = ((a >> s) & 255u32) as f64;
            let y = ((b >> s) & 255u32) as f64;
            ((x + (y - x) * v).round() as u32) << s
        })
        .sum()
}

#[derive(Default)]
pub struct Scene {
    pub rules: Vec<(usize, usize, usize)>,
    pub floor: usize,
    /// Panels that stay free of particles: top, bottom, left and right, all inclusive.
    panels: Vec<(usize, usize, usize, usize)>,
    working: bool,
    band_accessory: Option<usize>,
}

impl Scene {
    pub fn ledge(&self, x: usize, y: usize) -> bool {
        self.rules.iter().any(|&(r, a, b)| r == y && x >= a && x < b)
    }

    pub fn panel(&self, x: usize, y: usize) -> bool {
        self.panels.iter().any(|&(top, bottom, left, right)| (top..=bottom).contains(&y) && (left..=right).contains(&x))
    }

    fn scan(&mut self, g: &mut Grid, c: &Config, text: &mut String, claude: bool) {
        let h = g.len();
        let w = g[0].len();
        let scene = self;
        scene.rules.clear();
        scene.working = false;
        let mut wide = None;
        let mut prompt = None;
        let mut composer = None;

        scene.band_accessory = None;
        for y in 0..h {
            text.clear();
            text.extend(g[y].iter().map(|c| c.c));
            if text.trim_start().starts_with('›') && y + 12 >= h {
                composer = Some(y.max(1))
            }
            // Classify the entire row before registering a wire or snow ledge.
            // Column gaps, box joints and inline text belong to the output.
            let s = text.trim_start_matches(' ');
            if s.starts_with('─') {
                let start = text.len() - s.len();
                let rule = s.trim_end_matches(' ');
                let width = rule.chars().count();
                if width >= 20 && width * 10 >= w * 9 && rule.chars().all(|ch| ch == '─') {
                    scene.rules.push((y, start, start + width));
                    prompt = Some(match wide {
                        Some(prev) if y - prev <= 14 => prev,
                        None if h - y <= 4 && y >= 2 => y - 2,
                        _ => y,
                    });
                    wide = Some(y)
                }
            }
            let s = text.trim_start();
            scene.working |= s.contains("esc to interrupt")
                || (s.starts_with(['✻', '✽', '✶', '✳', '✢', '✺', '·', '*']) && s.contains("…") && s.chars().nth(1) == Some(' '));
            if c.words.enabled && s.contains(" for ") {
                words(&mut g[y], text, &c.holiday)
            }
            if claude
                && c.logo.enabled
                && let Some(pos) = text.find("▝▜")
            {
                let x = text[..pos].chars().count();
                if mascot::dress(g, x, y, &c.holiday) && y == 2 {
                    scene.band_accessory = Some(x);
                }
            }
        }
        scene.floor = prompt.map(|y| y + 1).or(composer).unwrap_or(h);
    }
}

fn words(row: &mut [Cell], s: &str, holiday: &Holiday) {
    static DONE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^ *[✻✽✶✳✢✺·*] +([A-Z][A-Za-z]{2,})( for [0-9]+(?:h [0-9]+m|m [0-9]+s|s)\b)").unwrap());
    let Some(m) = DONE.captures(s) else { return };
    let verb = m.get(1).unwrap();
    let x = s[..verb.start()].chars().count();
    let n = verb.len();
    let hash = s[verb.end()..].encode_utf16().fold(0u32, |v, ch| v.wrapping_mul(31).wrapping_add(ch as u32));
    let verbs = holiday.verbs();
    let word = verbs[hash as usize % verbs.len()];
    let end = row.iter().rposition(|c| !blank(c)).unwrap_or(0) + 1;
    if end + word.len() > row.len() + n {
        return;
    }
    let style = row[x].clone();
    if word.len() > n {
        row[x..].rotate_right(word.len() - n)
    } else {
        row[x..].rotate_left(n - word.len());
        let len = row.len();
        row[len - (n - word.len())..].fill(Cell::default())
    }
    for (c, ch) in row[x..].iter_mut().zip(word.chars()) {
        c.clone_from(&style);
        c.c = ch
    }
}

fn lights(g: &mut Grid, scene: &Scene, t: f64, spacing: usize, holiday: &Holiday) {
    let garland = holiday.garland();
    let winter = holiday.motif == Motif::Christmas && holiday.design != "christmas-eve";
    for &(y, a, b) in &scene.rules {
        garland.hang(&mut g[y][a..b], spacing, holiday.wire(), holiday.colors, |n, i| {
            if !winter {
                // Offset the second rule so the pair doesn't move in lockstep.
                garland.level(n + y % 2, t, scene.working)
            } else if scene.working {
                ((a + i) as f64 * 0.42 - (t * 12.).floor() / 12. * 7.).sin().max(0.).powi(2)
            } else {
                0.5 + 0.5 * ((t * 4.).floor() * 0.375 + n as f64 * 2.3 + y as f64 * 0.7).sin()
            }
        });
    }
}

fn label(row: &mut [Cell], mut x: usize, s: &str, toast: bool) {
    for ch in s.chars() {
        let Some(w) = ch.width() else { continue };
        if x + w > row.len() {
            break;
        }
        if w == 0 {
            if x > 0 {
                row[x - 1].push_zerowidth(ch)
            }
            continue;
        }
        put(&mut row[x], ch, 0xeaf6ff);
        if toast {
            row[x].bg = rgb(0x16364f)
        }
        if w == 2 {
            row[x].flags.insert(Flags::WIDE_CHAR);
            row[x + 1] = Cell::default();
            row[x + 1].flags.insert(Flags::WIDE_CHAR_SPACER)
        }
        x += w
    }
}

fn band(row: &mut [Cell], t: f64, band: &Band, holiday: &Holiday, lights: bool, accessory: Option<usize>) {
    let wire = holiday.wire();
    let text = if !band.compact.is_empty() && band.text.width() > row.len() { &band.compact } else { &band.text };
    let start = row.len().saturating_sub(text.width()) / 2;
    for c in row.iter_mut() {
        put(c, '─', wire)
    }
    if lights {
        let garland = holiday.garland();
        garland.hang(row, 6, wire, holiday.colors, |n, _| garland.level(n, t, false));
    }
    label(row, start, text, false);
    if let Some(x) = accessory
        && x + 9 <= row.len()
        && (x + 9 <= start || x >= start + text.width())
    {
        row[x..x + 9].fill(Cell::default());
        mascot::hat(&mut row[x..x + 9], holiday, 0);
    }
}

// Terminal dimensions are u16. All Braille cells share the U+28 prefix,
// so a cached pixel (including its tint) fits in six bytes.
struct Dot {
    x: u16,
    row: u16,
    dots: u8,
    tint: u8,
}

impl Dot {
    fn glyph(&self) -> char {
        char::from_u32(0x2800 + u32::from(self.dots)).unwrap()
    }
}

#[derive(Default)]
struct Mark {
    art: Vec<Dot>,
    text_spans: Vec<std::ops::Range<usize>>,
    live: bool,
    bounds: (usize, usize, usize, usize),
    size: (usize, usize),
}

impl Mark {
    fn capture(&mut self, g: &Grid) {
        // Measure before snow or sprites are drawn so they can't move the logo.
        self.text_spans.clear();
        let dot = |c: &Cell| ('⠁'..='⣿').contains(&c.c);
        let text = |c: &Cell| !blank(c) && !dot(c);
        self.text_spans.extend(g.iter().map(|row| {
            let Some(first) = row.iter().position(text) else { return 0..0 };
            first..row.iter().rposition(text).unwrap() + 1
        }));
        self.live = false;
        let w = g[0].len();
        let h = g.len();
        let mut start = 0;
        let mut count = 0;
        for y in 0..=h {
            let n = g.get(y).map_or(0, |r| r.iter().filter(|c| dot(c)).count());
            if n >= 10 {
                count += n;
                continue;
            }
            if y >= start + 6 && (!self.live || count > self.art.len()) {
                self.live = true;
                // Include sparse tips of the knot, which have fewer than ten cells.
                let tip = if start > 0 { g[start - 1].iter().filter(|c| dot(c)).count() } else { 0 };
                let start = start - usize::from(tip > 0);
                let y = y + usize::from(n > 0);
                // Text can erase part of the live knot. Retain its full silhouette
                // if all remaining dots still match the cached positions.
                if self.size == (w, h) && self.bounds.1 <= start && y <= self.bounds.3 {
                    let matching = self
                        .art
                        .iter()
                        .filter(|dot| {
                            let row = self.bounds.1 + usize::from(dot.row);
                            (start..y).contains(&row) && g[row][usize::from(dot.x)].c == dot.glyph()
                        })
                        .count();
                    if matching == tip + count + n {
                        return;
                    }
                }
                self.art.clear();
                self.art.reserve_exact(tip + count + n);
                let mut left = w;
                let mut right = 0;
                for (r, row) in g[start..y].iter().enumerate() {
                    for (x, c) in row.iter().enumerate() {
                        if dot(c) {
                            left = left.min(x);
                            right = right.max(x + 1);
                            // Cache the pine shading and light positions once per capture.
                            let seed = (x + 5 * r) % 13;
                            let tint = if seed == 0 && (c.c as u8).count_ones() >= 5 {
                                3 + ((x / 3 + r) % 4) as u8
                            } else if r == 0 || (r > 0 && !dot(&g[start + r - 1][x])) {
                                2
                            } else {
                                (seed % 2) as u8
                            };
                            self.art.push(Dot { x: x as u16, row: r as u16, dots: c.c as u8, tint })
                        }
                    }
                }
                self.bounds = (left, start, right, y);
                self.size = (w, h)
            }
            count = 0;
            start = y + 1
        }
        // A few visible rows may remain after output crosses the logo.
        if !self.live && self.size == (w, h) {
            self.live = self.art.iter().any(|dot| g[self.bounds.1 + usize::from(dot.row)][usize::from(dot.x)].c == dot.glyph());
        }
    }

    fn position(&self, g: &Grid) -> Option<(usize, usize)> {
        if self.art.is_empty() {
            return None;
        }
        let (a, b, x, y) = self.bounds;
        let offset = |lo: usize, hi: usize, old: usize, len: usize| {
            let free = len.checked_sub(hi - lo)?;
            Some(if len != old && lo.abs_diff(old - hi) <= 2 { free / 2 } else { lo.min(free) })
        };
        Some((offset(a, x, self.size.0, g[0].len())?, offset(b, y, self.size.1, g.len())?))
    }

    fn paint(&self, cell: &mut Cell, x: usize, y: usize, ch: char, color: u32, logo_pixel: bool) {
        // One terminal cell can carry only one glyph. Keep output (including
        // spaces between words) and show the artwork as a muted background.
        if logo_pixel || (blank(cell) && !self.text_spans.get(y).is_some_and(|span| span.contains(&x))) {
            put(cell, ch, color);
        } else if cell.bg == Cell::default().bg && !cell.flags.intersects(Flags::INVERSE | Flags::HIDDEN) {
            cell.bg = rgb(mix(0x080b10, color, 0.32));
        }
    }

    fn draw_hat(&self, g: &mut Grid, floor: usize) {
        let Some((left, top)) = self.position(g) else { return };
        let width = self.bounds.2 - self.bounds.0;
        // Seat the cuff over the second row of the knot.
        if width >= 24 && top >= 5 && top + 1 < floor {
            let start = (left + width / 2 - 9).min(g[0].len() - 24);
            self.hat(&mut g[top - 4..top + 2], start, top - 4);
        }
    }

    fn decorate(&self, g: &mut Grid, floor: usize, holiday: &Holiday) {
        if holiday.motif == Motif::Christmas {
            return self.draw_hat(g, floor);
        }
        let Some((left, top)) = self.position(g) else { return };
        let width = self.bounds.2 - self.bounds.0;
        if width < 19 || top < 2 || top >= floor {
            return;
        }
        let center = left + width / 2;
        // Keep whole silhouettes, including the space between words. Fall
        // back to the compact ornament when the terminal is short.
        let clear = |height: usize, radius: usize| {
            let range = center - radius..center + radius + 1;
            (top - height..top).all(|y| {
                !self.text_spans.get(y).is_some_and(|s| s.start < range.end && s.end > range.start) && g[y][range.clone()].iter().all(blank)
            })
        };
        if top >= 6 && clear(5, 9) {
            crate::sprites::badge(g, center, top - 5, holiday);
        } else if clear(1, 4) {
            mascot::hat(&mut g[top - 1][center - 4..center + 5], holiday, 0);
        }
    }

    fn draw(&self, g: &mut Grid, lights: bool, t: f64, floor: usize, holiday: &Holiday) {
        let Some((left, top)) = self.position(g) else { return };
        let winter = holiday.motif == Motif::Christmas;
        let shading = std::array::from_fn::<_, 8, _>(|i| {
            if winter {
                [0x185144, 0x21614e, 0x49746b]
            } else {
                let ink = mix(holiday.colors[0], holiday.colors[1], i as f64 / 7.);
                [0.32, 0.36, 0.54].map(|v| mix(0x080b10, ink, v))
            }
        });
        let sparkle = if winter { '●' } else { holiday.glyphs[2] };
        let garland = holiday.garland();
        let bulbs = std::array::from_fn::<_, 4, _>(|i| {
            if !winter {
                return mix(0x0b1420, holiday.colors[i], 0.37 + 0.44 * garland.level(i, t, false));
            }
            let phase = (t * 4.).floor() * 0.45 + i as f64 * 1.57;
            mix(0x173b38, holiday.colors[i], 0.59 + 0.22 * phase.sin())
        });
        for dot in &self.art {
            let (x, r, ch, tint) = (usize::from(dot.x), usize::from(dot.row), dot.glyph(), dot.tint);
            if top + r >= floor {
                break;
            }
            let col = left + (x - self.bounds.0);
            let c = &mut g[top + r][col];
            // The cuff and pom-pom already occupy these cells.
            if r < 2 && "▄█▟▙▐▌▀".contains(c.c) {
                continue;
            }
            let pixel = self.live && c.c == ch;
            let shade = r * 8 / (self.bounds.3 - self.bounds.1);
            let (glyph, color) =
                if lights && tint >= 3 { (sparkle, bulbs[tint as usize - 3]) } else { (ch, shading[shade][tint as usize % 3]) };
            self.paint(c, col, top + r, glyph, color, pixel);
        }
    }

    fn hat(&self, rows: &mut [Vec<Cell>], start: usize, first: usize) {
        // Use half blocks for a curved crown and a hanging pom-pom.
        const HAT: [&str; 6] = [
            "          ▄█████▄▄",
            "       ▄███████████▄",
            "     ▄██████████▀ ▀██▄",
            "   ▄████████████▄   ▐█",
            "  ▄██████████████▄ ▟██▙",
            " ▐████████████████▌ ▀▀",
        ];
        for (y, (row, pattern)) in rows.iter_mut().zip(HAT).enumerate() {
            for (x, ch) in pattern.chars().enumerate() {
                let cell = &mut row[start + x];
                let crown = self.live && y >= 4 && ('⠁'..='⣿').contains(&cell.c);
                if ch == ' ' {
                    continue;
                }
                let color = match (y, x) {
                    (5, _) | (4, 19..) => 0x97afbb,
                    (0, _) | (1, 0..=11) | (2, 0..=9) | (3, 0..=7) | (4, 0..=5) => 0xbd404d,
                    (_, 13..=17) => 0x6c213a,
                    _ => 0x932b40,
                };
                self.paint(cell, start + x, first + y, ch, color, crown)
            }
        }
    }
}

pub struct Effects {
    scene: Scene,
    line: String,
    mark: Mark,
    codex: bool,
    grok: bool,
    turn: usize,
    snow: Snow,
    sprites: Sprites,
    last: f64,
    working: Option<f64>,
    message: (String, f64, f64),
}

impl Effects {
    pub fn new(c: &Config, p: &Options, agent: &str, update: Option<&str>) -> Self {
        Self {
            scene: Scene::default(),
            line: String::new(),
            mark: Mark::default(),
            codex: agent == "codex",
            grok: agent == "grok",
            turn: fastrand::usize(..64),
            snow: Snow::default(),
            sprites: Sprites::new(c, p),
            last: 0.,
            working: None,
            message: (update.map(|s| format!(" revl {s} is out, run revl --revl-update ")).unwrap_or_default(), 2., 10.),
        }
    }

    pub fn resize(&mut self) {
        self.snow = Snow::default();
        self.sprites.resize()
    }

    pub fn toast(&mut self, msg: &str, t: f64) {
        self.message = (format!(" {msg} "), t, t + 1.6)
    }

    pub fn hotkey(&mut self, key: &str, c: &mut Config, t: f64) {
        match key {
            "snow" | "lights" => {
                let on = if key == "snow" { &mut c.snow.enabled } else { &mut c.lights.enabled };
                *on = !*on;
                if key == "snow" && !*on {
                    self.snow = Snow::default();
                }
                let key = if key == "snow" && c.holiday.motif != Motif::Christmas { "particles" } else { key };
                self.toast(&format!("{key} {}", if *on { "on" } else { "off" }), t)
            }
            "flyby" => {
                c.flyby.enabled = true;
                self.sprites.flight = t;
                self.toast("here they come", t)
            }
            "visit" => {
                c.visit.enabled = true;
                self.sprites.visit = t;
                self.toast("someone is at the door", t)
            }
            _ => (),
        }
    }

    pub fn scan(&mut self, g: &mut Grid, c: &Config) {
        if self.grok {
            return grok::scan(&mut self.scene, g, c, &mut self.line, &mut self.turn);
        }
        self.scene.scan(g, c, &mut self.line, !self.codex);
        if self.codex && c.codex.logo {
            self.mark.capture(g)
        }
    }

    pub fn draw(&mut self, g: &mut Grid, c: &Config, t: f64, top: usize, cursor: Option<(usize, usize)>) {
        let dt = (t - self.last).min(0.1);
        self.last = t;
        let scene = &self.scene;
        if scene.working {
            if self.working.is_none() {
                log("turn started")
            }
            self.working = Some(t)
        } else if self.working.is_some_and(|end| t - end > 0.4) {
            self.working = None;
            log("turn finished");
            if c.burst {
                self.snow.gust = 1.2
            }
            self.sprites.celebrate(t)
        }
        // Test the child cells before particles arrive. Even text that looks
        // like our own particle glyphs must be left alone.
        let (msg, start, end) = &self.message;
        let toast = (c.toast && !msg.is_empty() && t >= *start && t < *end)
            .then(|| g[0].len().saturating_sub(msg.width() + 1))
            .filter(|&x| top == 1 || g[0][x..].iter().all(blank));
        // Snow, drifts and sprites only paint blank cells. Give the hat
        // priority over all three while keeping it behind terminal output.
        if self.codex && c.codex.logo {
            self.mark.decorate(g, scene.floor, &c.holiday);
            self.mark.draw(g, c.lights.enabled, t, scene.floor, &c.holiday);
        }
        if c.lights.enabled {
            lights(g, scene, t, c.lights.spacing, &c.holiday)
        }
        self.sprites.draw(g, scene.floor, c, t, dt);
        if c.snow.enabled {
            self.snow.draw(g, scene, &c.snow, t, dt, cursor)
        }
        if top == 1 {
            band(&mut g[0], t, &c.band, &c.holiday, c.lights.enabled, scene.band_accessory)
        }
        if let Some(x) = toast {
            label(&mut g[0], x, msg, true)
        }
    }
}

/// A single, scroll-friendly frame. No PTY, agent, settings writes or update check.
pub fn preview(c: &Config, p: &Options) -> std::io::Result<()> {
    use std::io::{self, IsTerminal, Write};
    let tty = io::stdout().is_terminal();
    let width = if tty { usize::from(crossterm::terminal::size().unwrap_or((80, 24)).0).clamp(2, 100) } else { 80 };
    let agent = p.agent.as_deref();
    let header = agent == Some("claude") && width >= 33;
    let offset = if header { 4 } else { 0 };
    let mut g = vec![vec![Cell::default(); width]; 10 + offset];
    if header {
        mascot::sample(&mut g);
        label(&mut g[2], 13, "Claude Code", false);
        let turn = "✻ Worked for 8s";
        label(&mut g[3], 13, turn, false);
        // Completed-turn lines are matched at the start of a real row.
        if c.words.enabled {
            words(&mut g[3][13..], turn, &c.holiday);
        }
    }
    for cell in &mut g[9 + offset] {
        cell.c = '─';
    }
    fastrand::seed(42);
    let mut fx = Effects::new(c, p, agent.unwrap_or("claude"), None);
    fx.scan(&mut g, c);
    if c.flyby.enabled {
        crate::sprites::preview(&mut g[offset..], &c.holiday, 0.8);
    }
    fx.draw(&mut g, c, 0.8, 1, None);
    let color = tty && std::env::var_os("NO_COLOR").is_none() && std::env::var("TERM").as_deref() != Ok("dumb");
    let mut line = String::new();
    let mut out = io::stdout().lock();
    for row in g {
        line.clear();
        let mut last = None;
        for cell in row {
            if cell.flags.contains(Flags::WIDE_CHAR_SPACER) {
                continue;
            }
            let attrs = (cell.fg, cell.bg, cell.flags);
            if color && last != Some(attrs) {
                style(&mut line, &cell);
                last = Some(attrs);
            }
            line.push(cell.c);
            line.extend(cell.zerowidth().unwrap_or_default());
        }
        if color {
            line.push_str("\x1b[0m");
        }
        writeln!(out, "{}", line.trim_end())?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "visual_tests.rs"]
mod visual_tests;
