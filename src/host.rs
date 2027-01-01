//! Drive the child PTY and the outer console on a single rendering thread.

use crate::{
    cli::{self, Options},
    config::{self, Config, log},
    effects::Effects,
    input::Router,
    links,
    screen::{MODES, Renderer, Rgb, ScanEdits, Size, blank},
};
use alacritty_terminal::{
    Term,
    event::{Event, EventListener, WindowSize},
    grid::Dimensions,
    term::{Config as TermConfig, TermMode},
    vte::{
        self,
        ansi::{NamedColor, Processor},
    },
};
use anyhow::{Result, ensure};
use portable_pty::{CommandBuilder, native_pty_system};
use std::{
    env,
    io::{self, Read, Write},
    path::Path,
    sync::mpsc::{self, SyncSender},
    thread,
    time::{Duration, Instant},
};

struct Console {
    #[cfg(windows)]
    modes: Vec<(u32, u32)>,
}

impl Console {
    fn enter() -> Result<Self> {
        let guard = Self {
            #[cfg(windows)]
            modes: console_modes()?,
        };
        #[cfg(not(windows))]
        crossterm::terminal::enable_raw_mode()?;
        print!("\x1b[?1049h\x1b[?25l\x1b[?7l\x1b[?1004h\x1b[0m\x1b[2J\x1b[H");
        io::stdout().flush()?;
        Ok(guard)
    }
}

#[cfg(windows)]
fn console_modes() -> Result<Vec<(u32, u32)>> {
    use windows_sys::Win32::System::Console::*;
    let mut saved = vec![];
    for id in [STD_OUTPUT_HANDLE, STD_INPUT_HANDLE] {
        let mut mode = 0;
        // The standard handles are borrowed for the lifetime of the process.
        unsafe {
            let h = GetStdHandle(id);
            ensure!(GetConsoleMode(h, &mut mode) != 0, "{}", io::Error::last_os_error());
            saved.push((id, mode));
        }
    }
    for &(id, mode) in &saved {
        let new = if id == STD_INPUT_HANDLE {
            (mode | ENABLE_VIRTUAL_TERMINAL_INPUT | ENABLE_EXTENDED_FLAGS)
                & !(ENABLE_ECHO_INPUT
                    | ENABLE_LINE_INPUT
                    | ENABLE_PROCESSED_INPUT
                    | ENABLE_QUICK_EDIT_MODE
                    | ENABLE_MOUSE_INPUT
                    | ENABLE_WINDOW_INPUT)
        } else {
            mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING | ENABLE_PROCESSED_OUTPUT
        };
        if unsafe { SetConsoleMode(GetStdHandle(id), new) } == 0 {
            let err = io::Error::last_os_error();
            restore(&saved);
            return Err(err.into());
        }
    }
    Ok(saved)
}

#[cfg(windows)]
fn restore(saved: &[(u32, u32)]) {
    use windows_sys::Win32::System::Console::*;
    for &(id, m) in saved {
        unsafe {
            SetConsoleMode(GetStdHandle(id), m);
        }
    }
}

impl Drop for Console {
    fn drop(&mut self) {
        let mut out = io::stdout().lock();
        for (_, n) in MODES {
            let _ = write!(out, "\x1b[?{n}l");
        }
        let _ = out.write_all(b"\x1b[?1004l\x1b[?7h\x1b[0m\x1b[0 q\x1b[?25h\x1b[?1049l");
        let _ = out.flush();
        #[cfg(windows)]
        restore(&self.modes);
        #[cfg(not(windows))]
        let _ = crossterm::terminal::disable_raw_mode();
    }
}

struct Events(mpsc::Sender<Event>);
impl EventListener for Events {
    fn send_event(&self, e: Event) {
        let _ = self.0.send(e);
    }
}

struct Passthrough(Vec<u8>);
impl vte::Perform for Passthrough {
    fn osc_dispatch(&mut self, p: &[&[u8]], _: bool) {
        if matches!(p.first(), Some(&b"7" | &b"9" | &b"99" | &b"777" | &b"52" | &b"1")) {
            self.0.extend(b"\x1b]");
            for (i, part) in p.iter().enumerate() {
                if i > 0 {
                    self.0.push(b';')
                }
                self.0.extend_from_slice(part);
            }
            self.0.extend(b"\x1b\\");
        }
    }
}

enum Message {
    Input(Vec<u8>),
    Output(Vec<u8>),
    Eof,
    Stop,
}

fn pump(mut r: impl Read + Send + 'static, tx: SyncSender<Message>, input: bool) {
    thread::spawn(move || {
        let mut buf = [0; 16384];
        loop {
            match r.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    let b = buf[..n].to_vec();
                    if tx.send(if input { Message::Input(b) } else { Message::Output(b) }).is_err() {
                        return;
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => break,
            }
        }
        let _ = tx.send(if input { Message::Stop } else { Message::Eof });
    });
}

fn layout(c: &Config, plain: bool) -> Size {
    Size::new(crossterm::terminal::size().unwrap_or((80, 24)), !plain && c.band.enabled)
}

fn launch(bin: &Path, args: &[String], agent: &str, themed: bool) -> Result<CommandBuilder> {
    let mut cmd = cli::command(bin);
    if cfg!(windows) && matches!(bin.extension().and_then(|s| s.to_str()), Some("bat" | "cmd")) {
        ensure!(
            !args.iter().any(|s| s.contains(['&', '|', '<', '>', '^', '%', '!', '"', '\r', '\n'])),
            "use a native executable or JS entry point for arguments with shell metacharacters"
        );
        cmd = std::process::Command::new("cmd.exe");
        cmd.args(["/d", "/c"]).arg(bin);
    }
    let mut b = CommandBuilder::new(cmd.get_program());
    b.args(cmd.get_args());
    b.args(args);
    b.cwd(env::current_dir()?);
    b.env("TERM", "xterm-256color");
    b.env("COLORTERM", "truecolor");
    b.env("REVL", "1");
    b.env("XMAS", "1");
    if agent == "codex" {
        // A new interactive TUI owns its identity, even when launched from
        // an agent's shell. Leave its home, credentials and settings alone.
        for key in ["CODEX_THREAD_ID", "CODEX_SESSION_ID"] {
            b.env_remove(key);
        }
    }
    if agent == "grok" && cfg!(target_os = "linux") {
        let wl_copy = env::var_os("PATH").is_some_and(|path| env::split_paths(&path).any(|dir| dir.join("wl-copy").is_file()));
        for (key, value) in crate::effects::grok::wsl(|key| env::var(key).ok(), wl_copy) {
            b.env(key, value);
        }
    }
    if agent == "grok" && themed {
        for (key, value) in crate::effects::grok::theme() {
            b.env(key, value);
        }
    }
    Ok(b)
}

pub struct Exit {
    pub code: i32,
    pub reported: Option<String>,
}

// Read the actual final command, before restoring the outer terminal. The
// terminal parser already handled colours, split writes and soft wrapping.
fn resume_footer<T>(term: &Term<T>, agent: &str) -> Option<String> {
    use alacritty_terminal::{index::Line, term::cell::Flags};
    if term.mode().contains(TermMode::ALT_SCREEN) {
        return None;
    }
    let grid = term.grid();
    let end = grid.cursor.point.line.0;
    let mut tail = String::new();
    for y in (end - 10).max(-(term.history_size() as i32))..=end {
        let row = &grid[Line(y)];
        let cells = &row[..];
        tail.extend(cells.iter().take(256).map(|cell| cell.c));
        if !cells.last()?.flags.contains(Flags::WRAPLINE) {
            tail.truncate(tail.trim_end_matches(' ').len());
            tail.push('\n');
        }
    }
    let mut lines = tail.lines().rev().map(str::trim).filter(|s| !s.is_empty());
    let last = lines.next()?;
    let command = match agent {
        "codex" => "codex resume ",
        "grok" => "grok --resume ",
        _ => "claude --resume ",
    };
    let id = if let Some(s) = last.strip_prefix(command) {
        // Some versions print only the command, others put it below a heading.
        s
    } else {
        ["To continue this session, run ", "To resume this session, run ", "Resume this session with: "]
            .into_iter()
            .find_map(|prefix| last.strip_prefix(prefix)?.strip_prefix(command))?
    };
    crate::sessions::valid_id(id).then(|| id.to_owned())
}

/// Alacritty grows the backing buffer in batches of 1,000 lines. Once a
/// short history is actually used, keep only its configured capacity.
fn trim_history<T>(term: &mut Term<T>, limit: usize) -> bool {
    if term.mode().contains(TermMode::ALT_SCREEN) {
        return false;
    }
    let used = term.history_size();
    let grid = term.grid_mut();
    if used == limit {
        grid.truncate();
    } else if used > 0 && limit < 1000 {
        // Materialise the desired spare rows, release the excess, then
        // restore the real history length before the next scroll or draw.
        grid.initialize_all();
        grid.truncate();
        grid.update_history(used);
        grid.update_history(limit);
    } else {
        return false;
    }
    true
}

pub fn run(
    bin: &Path,
    args: &[String],
    p: &Options,
    mut c: Config,
    agent: &str,
    update: Option<&str>,
    mut file: serde_json::Value,
) -> Result<Exit> {
    let mut plain = p.plain || config::var("FAULT_INJECT").is_some();
    let mut size = layout(&c, plain);
    let pair = native_pty_system().openpty(size.pty())?;
    let mut writer = pair.master.take_writer()?;
    let (tx, rx) = mpsc::sync_channel(8);
    pump(pair.master.try_clone_reader()?, tx.clone(), false);
    let _console = Console::enter()?;
    let mut child = pair.slave.spawn_command(launch(bin, args, agent, c.grok.theme && !p.no_settings && !plain)?)?;
    drop(pair.slave);
    log(format!("spawned {:?} {}", child.process_id(), bin.display()));
    let signal = tx.clone();
    ctrlc::set_handler(move || {
        let _ = signal.send(Message::Stop);
    })?;
    pump(io::stdin(), tx, true);
    let (send, events) = mpsc::channel();
    let mut history = size.history(c.scrollback);
    let mut term = Term::new(TermConfig { scrolling_history: history, ..Default::default() }, &size, Events(send));
    let mut trimmed = false;
    let mut parser: Processor = Processor::new();
    let mut osc = vte::Parser::new();
    let mut pass = Passthrough(vec![]);
    let mut router = Router::default();
    let mut renderer = Renderer::new(agent == "claude");
    let mut fx = Effects::new(&c, p, agent, update);
    let start = Instant::now();
    let mut next = start;
    let mut poll = start;
    let mut check = start;
    let mut preset = None;
    let path = config::path();
    let stamp = || std::fs::metadata(&path).and_then(|m| m.modified()).ok();
    let mut modified = stamp();
    let mut grid = vec![];
    let mut edits = ScanEdits::default();
    let mut dirty = true;
    let mut output = io::stdout().lock();
    let mut frames = 0;
    let mut bytes = 0;
    let mut perf = start;
    let mut eof = false;
    loop {
        let now = Instant::now();
        let t = start.elapsed().as_secs_f64();
        if now >= poll {
            if let Some(status) = child.try_wait()? {
                log(format!("exit {}", status.exit_code()));
                // Child exit can win the race with the last PTY write. ConPTY
                // can keep the pipe open until the master itself is dropped.
                let until = Instant::now() + Duration::from_millis(150);
                while !eof && !p.plain && Instant::now() < until {
                    match rx.recv_timeout(until.saturating_duration_since(Instant::now())) {
                        Ok(Message::Output(data)) => parser.advance(&mut term, &data),
                        Ok(Message::Input(_)) => (),
                        _ => break,
                    }
                }
                parser.stop_sync(&mut term);
                return Ok(Exit { code: status.exit_code() as i32, reported: resume_footer(&term, agent) });
            }
            poll = now + Duration::from_millis(30);
            if now >= check {
                check = now + Duration::from_millis(200);
                let new = stamp();
                let rollover = chrono::Local::now().date_naive() != c.today;
                if new != modified || rollover {
                    let changed = new != modified;
                    modified = new;
                    // The last valid file remains authoritative through broken
                    // edits, including preset changes and local midnight.
                    let reload = if changed {
                        config::read().and_then(|candidate| {
                            let next = p.config(&candidate, preset)?;
                            file = candidate;
                            Ok(next)
                        })
                    } else {
                        p.config(&file, preset)
                    };
                    match reload {
                        Ok(next) => {
                            if c.holiday != next.holiday {
                                fx.resize();
                                // Refresh the theme file, and the phrases for the next launch.
                                if agent == "claude" && next.claude.inject_settings && !p.no_settings {
                                    let _ = config::claude_settings(&next).inspect_err(|e| log(e));
                                }
                            }
                            c = next;
                            log("config reloaded");
                            dirty = true;
                        }
                        Err(e) => log(format!("config unchanged: {e}")),
                    }
                }
            }
            let new = layout(&c, plain);
            let limit = new.history(c.scrollback);
            if limit != history {
                history = limit;
                term.set_options(TermConfig { scrolling_history: history, ..Default::default() });
                trimmed = false;
            }
            if new != size {
                size = new;
                term.resize(size);
                if term.history_size() == 0 {
                    term.grid_mut().truncate();
                }
                trimmed = false;
                pair.master.resize(size.pty())?;
                renderer.previous.clear();
                grid.clear();
                edits = ScanEdits::default();
                fx.resize();
                dirty = true;
            }
            if !trimmed {
                trimmed = trim_history(&mut term, history);
            }
        }
        if parser.sync_timeout().sync_timeout().is_some_and(|deadline| now >= deadline) {
            parser.stop_sync(&mut term);
            dirty = true;
        }
        let pending = router.timeout();
        if !pending.is_empty() {
            let _ = writer.write_all(&pending);
        }
        if now >= next {
            next = now + Duration::from_secs_f64(1. / c.fps as f64);
            if dirty || !plain {
                size.snapshot(&term, &mut grid);
                if dirty || !edits.apply(&mut grid) {
                    links::scan(&mut grid);
                    if !plain {
                        fx.scan(&mut grid, &c);
                        if dirty {
                            edits.capture(&term, &grid, size);
                        }
                    }
                    dirty = false;
                }
                let point = term.grid().cursor.point;
                let cursor = (term.mode().contains(TermMode::SHOW_CURSOR) && term.grid().display_offset() == 0)
                    .then_some((point.column.0, point.line.0 as usize + size.top));
                let restore = cursor.and_then(|(x, y)| {
                    let cell = grid.get(y)?.get(x)?;
                    blank(cell).then(|| (x, y, cell.clone()))
                });
                if !plain && std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| fx.draw(&mut grid, &c, t, size.top, cursor))).is_err()
                {
                    log("effects failed, using plain mirror");
                    plain = true;
                    dirty = true;
                    poll = now;
                    continue;
                }
                if let Some((x, y, cell)) = restore {
                    grid[y][x] = cell;
                }
                let frame = renderer.frame(&mut grid, &term, size.top);
                if !frame.is_empty() {
                    output.write_all(frame.as_bytes())?;
                    output.flush()?;
                }
                frames += 1;
                bytes += frame.len();
                if perf.elapsed().as_secs() >= 10 {
                    log(format!("perf: {frames} frames, {bytes} bytes"));
                    frames = 0;
                    bytes = 0;
                    perf = now
                }
            }
        }
        match rx.recv_timeout(next.min(poll).saturating_duration_since(Instant::now()).min(Duration::from_millis(15))) {
            Ok(Message::Stop) => {
                let _ = child.kill();
                return Ok(Exit { code: 143, reported: None });
            }
            Ok(Message::Eof) => eof = true,
            Ok(Message::Input(data)) => {
                let (b, actions) = router.feed(
                    &data,
                    &c,
                    &renderer.previous,
                    size.top,
                    term.mode().contains(TermMode::FOCUS_IN_OUT),
                    crate::screen::local_scroll(&term),
                );
                use alacritty_terminal::grid::Scroll;
                if router.scroll_delta != 0 {
                    term.scroll_display(Scroll::Delta(router.scroll_delta));
                    dirty = true;
                    next = now;
                } else if term.grid().display_offset() > 0 && !matches!(b.as_slice(), b"" | b"\x1b[I" | b"\x1b[O") {
                    term.scroll_display(Scroll::Bottom);
                    dirty = true;
                    next = now;
                }
                let _ = writer.write_all(&b);
                for action in actions {
                    if action == "preset" {
                        let name = match c.preset.as_str() {
                            "calm" => "festive",
                            "festive" => "max",
                            _ => "calm",
                        };
                        if let Ok(next) = p.config(&file, Some(name)) {
                            dirty = true;
                            preset = Some(name);
                            c = next;
                            poll = now;
                            fx.toast(name, t)
                        }
                    } else {
                        fx.hotkey(&action, &mut c, t)
                    }
                }
            }
            Ok(Message::Output(data)) => {
                // Interactive output should remain responsive at low animation rates.
                next = next.min(now + Duration::from_millis(8));
                parser.advance(&mut term, &data);
                if term.grid().display_offset() > 0 && term.mode().intersects(TermMode::MOUSE_MODE | TermMode::ALT_SCREEN) {
                    term.scroll_display(alacritty_terminal::grid::Scroll::Bottom);
                }
                dirty = true;
                osc.advance(&mut pass, &data);
                for e in events.try_iter() {
                    match e {
                        Event::PtyWrite(s) => {
                            let _ = writer.write_all(s.as_bytes());
                        }
                        Event::ColorRequest(n, f) => {
                            let rgb = if n == NamedColor::Background as usize {
                                Rgb { r: 11, g: 20, b: 32 }
                            } else {
                                Rgb { r: 234, g: 246, b: 255 }
                            };
                            let _ = writer.write_all(f(rgb).as_bytes());
                        }
                        Event::TextAreaSizeRequest(f) => {
                            let _ = writer.write_all(
                                f(WindowSize { num_cols: size.w as u16, num_lines: size.pty().rows, cell_width: 8, cell_height: 16 })
                                    .as_bytes(),
                            );
                        }
                        Event::Title(s) => write!(pass.0, "\x1b]0;{}{}\x07", c.title_prefix, s)?,
                        Event::Bell => pass.0.push(7),
                        _ => (),
                    }
                }
                if !pass.0.is_empty() {
                    output.write_all(&pass.0)?;
                    output.flush()?;
                    pass.0.clear();
                    if pass.0.capacity() > 65536 {
                        pass.0.shrink_to(8192);
                    }
                }
            }
            Err(_) => (),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alacritty_terminal::{event::VoidListener, grid::Scroll};

    #[test]
    fn resume_command_must_be_final_and_belong_to_the_active_agent() {
        let id = "11111111-abcd-4123-8abc-123456789abc";
        let size = Size::new((23, 6), false);
        let mut term = Term::new(Default::default(), &size, VoidListener);
        let mut parser: Processor = Processor::new();
        let out = format!("To continue this session, run \x1b[32mcodex resume {id}\x1b[0m\r\n");
        for chunk in out.as_bytes().chunks(7) {
            parser.advance(&mut term, chunk);
        }
        assert_eq!(resume_footer(&term, "codex").as_deref(), Some(id));
        assert!(resume_footer(&term, "claude").is_none());
        parser.advance(&mut term, b"more output\r\n");
        assert!(resume_footer(&term, "codex").is_none());
        parser.advance(&mut term, format!("Resume this session with:\r\n  claude --resume {id}\r\n").as_bytes());
        assert_eq!(resume_footer(&term, "claude").as_deref(), Some(id));
        parser.advance(&mut term, format!("claude --resume {id} --extra\r\n").as_bytes());
        assert!(resume_footer(&term, "claude").is_none());
    }

    #[test]
    fn trimming_history_preserves_content_and_scrolled_position() {
        let size = Size::new((80, 12), true);
        let mut term = Term::new(TermConfig { scrolling_history: 200, ..Default::default() }, &size, VoidListener);
        let mut parser: Processor = Processor::new();
        assert!(!trim_history(&mut term, 200));
        assert_eq!(term.history_size(), 0);
        for i in 0..40 {
            parser.advance(&mut term, format!("line {i}\r\n").as_bytes());
        }
        term.scroll_display(Scroll::Top);
        let offset = term.grid().display_offset();
        let (mut before, mut after) = (Vec::new(), Vec::new());
        size.snapshot(&term, &mut before);
        assert!(trim_history(&mut term, 200));
        assert_eq!(term.history_size(), offset);
        assert_eq!(term.grid().display_offset(), offset);
        size.snapshot(&term, &mut after);
        assert_eq!(before, after);
        term.scroll_display(Scroll::Bottom);
        for i in 40..500 {
            parser.advance(&mut term, format!("line {i}\r\n").as_bytes());
        }
        assert_eq!(term.history_size(), 200);
        assert!(trim_history(&mut term, 200));
        term.scroll_display(Scroll::Top);
        size.snapshot(&term, &mut after);
        let first: String = after[size.top].iter().map(|c| c.c).collect();
        assert_eq!(first.trim(), "line 290");
        parser.advance(&mut term, b"\x1b[?1049h");
        assert!(!trim_history(&mut term, 200));
        assert_eq!(term.history_size(), 0);
        term.set_options(TermConfig { scrolling_history: 0, ..Default::default() });
        parser.advance(&mut term, b"\x1b[?1049l");
        assert!(trim_history(&mut term, 0));
        assert_eq!(term.history_size(), 0);
    }
}
