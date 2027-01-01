//! Layer preset values, user settings and command-line overrides over the embedded defaults.

use crate::holiday::{self, Holiday, Motif, Selection};
use anyhow::{Context, Result, ensure};
use chrono::NaiveDate;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    env,
    ffi::OsString,
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::OnceLock,
};
use unicode_width::UnicodeWidthChar;

pub static LOG: OnceLock<PathBuf> = OnceLock::new();
pub fn log(msg: impl std::fmt::Display) {
    if let Some(p) = LOG.get() {
        if let Some(d) = p.parent() {
            let _ = fs::create_dir_all(d);
        }
        if let Ok(mut f) = fs::OpenOptions::new().append(true).create(true).open(p) {
            let _ = writeln!(f, "{} {msg}", chrono::Local::now().to_rfc3339());
        }
    }
}

/// Variables from before the rename still work when the new one is unset.
pub fn var(key: &str) -> Option<OsString> {
    env::var_os(format!("REVL_{key}")).or_else(|| env::var_os(format!("XMAS_{key}")))
}

/// Bring settings across from xmas once. Leave the originals for older installs.
pub fn migrate() -> Result<()> {
    if var("HOME").is_none_or(|s| s.is_empty())
        && let (new, Some(user)) = (home("revl"), env::home_dir())
    {
        carry_over(&user.join(".xmas"), &new)?;
    }
    Ok(())
}

fn carry_over(old: &Path, new: &Path) -> Result<()> {
    let source = old.join("config.json");
    if !new.exists() && source.is_file() {
        fs::create_dir_all(new)?;
        fs::copy(source, new.join("config.json"))?;
    }
    Ok(())
}

/// Claude Code joins lists from every settings file, so personal spinner
/// lines show up beside the holiday's. Name any that would.
pub fn mixed_settings() -> Vec<&'static str> {
    let user: Value = fs::read(home("claude").join("settings.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    [("spinnerVerbs", "verbs"), ("spinnerTipsOverride", "tips")]
        .into_iter()
        .filter(|(key, list)| user[key][list].as_array().is_some_and(|a| !a.is_empty()))
        .map(|(key, _)| key)
        .collect()
}

pub fn home(name: &str) -> PathBuf {
    let value = match name {
        "claude" => env::var_os("CLAUDE_CONFIG_DIR"),
        "codex" => env::var_os("CODEX_HOME"),
        "grok" => env::var_os("GROK_HOME"),
        _ => var("HOME"),
    };
    value.filter(|s| !s.is_empty()).map(PathBuf::from).unwrap_or_else(|| env::home_dir().expect("home directory").join(format!(".{name}")))
}

pub fn path() -> PathBuf {
    home("revl").join("config.json")
}

pub fn read() -> Result<Value> {
    let p = path();
    match fs::read(&p) {
        Ok(b) => {
            let v: Value = serde_json::from_slice(&b).with_context(|| format!("invalid JSON in {}", p.display()))?;
            ensure!(v.is_object(), "expected a JSON object in {}", p.display());
            Ok(v)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(json!({})),
        Err(e) => Err(e.into()),
    }
}

pub fn save(p: &Path, data: &str) -> Result<()> {
    if fs::read(p).is_ok_and(|b| b == data.as_bytes()) {
        return Ok(());
    }
    let parent = p.parent().context("missing parent")?;
    fs::create_dir_all(parent)?;
    let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
    tmp.write_all(data.as_bytes())?;
    tmp.persist(p)?;
    Ok(())
}

#[derive(Deserialize)]
pub struct Toggle {
    pub enabled: bool,
}

#[derive(Deserialize)]
pub struct Snow {
    pub enabled: bool,
    pub density: f64,
    pub wind: f64,
    pub clearance: usize,
    pub drift: bool,
    #[serde(skip)]
    pub glyphs: [char; 3],
    #[serde(skip)]
    pub colors: [u32; 3],
    #[serde(skip)]
    pub rise: bool,
}

#[derive(Deserialize)]
pub struct Lights {
    pub enabled: bool,
    pub spacing: usize,
}

#[derive(Deserialize)]
pub struct Band {
    pub enabled: bool,
    pub text: String,
    #[serde(skip)]
    pub compact: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Schedule {
    pub enabled: bool,
    pub min_gap: f64,
    pub max_gap: f64,
    #[serde(default)]
    pub items: bool,
}

impl Schedule {
    pub fn gap(&self) -> f64 {
        self.min_gap + fastrand::f64() * (self.max_gap - self.min_gap)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Claude {
    pub bin: Option<PathBuf>,
    pub inject_settings: bool,
    pub settings: Value,
}

#[derive(Deserialize)]
pub struct Codex {
    pub bin: Option<PathBuf>,
    pub logo: bool,
}

#[derive(Deserialize)]
pub struct Grok {
    pub bin: Option<PathBuf>,
    pub logo: bool,
    pub theme: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    #[serde(skip)]
    pub holiday: Holiday,
    #[serde(skip)]
    pub today: NaiveDate,
    pub scrollback: usize,
    pub preset: String,
    pub fps: u64,
    pub snow: Snow,
    pub lights: Lights,
    pub band: Band,
    pub logo: Toggle,
    pub words: Toggle,
    pub flyby: Schedule,
    pub visit: Schedule,
    pub burst: bool,
    pub toast: bool,
    pub update_check: bool,
    pub title_prefix: String,
    pub agent: String,
    pub yolo: bool,
    pub claude: Claude,
    pub codex: Codex,
    pub grok: Grok,
    pub hotkeys: HashMap<String, String>,
}

fn overlay(base: &mut Value, src: &Value, prefix: &str) {
    let Some(map) = src.as_object() else { return };
    for (k, v) in map {
        if prefix.is_empty() && matches!(k.as_str(), "holiday" | "calendar" | "holidays" | "region") {
            continue;
        }
        let Some(old) = base.get_mut(k) else {
            log(format!("unknown option {prefix}{k}"));
            continue;
        };
        if old.is_object() && v.is_object() && k != "settings" {
            overlay(old, v, &format!("{prefix}{k}."))
        } else if (old.is_null() && v.is_string())
            || (old.is_number() && v.is_number())
            || std::mem::discriminant(old) == std::mem::discriminant(v)
        {
            *old = v.clone()
        } else {
            log(format!("wrong type for {prefix}{k}"))
        }
    }
}

pub fn resolve(file: &Value, preset: Option<&str>, selection: &Selection, today: NaiveDate) -> Result<Config> {
    let holiday = holiday::resolve(file, selection, today)?;
    let mut base: Value = serde_json::from_str(include_str!("../assets/defaults.json")).unwrap();
    let presets: Value = serde_json::from_str(include_str!("../assets/presets.json")).unwrap();
    let name = preset.or(file["preset"].as_str()).unwrap_or("max");
    let name = if presets.get(name).is_some() { name } else { "festive" };
    overlay(&mut base, &presets[name], "");
    if holiday.motif != Motif::Christmas {
        base["titlePrefix"] = json!(format!("{} ", holiday.glyphs[2]));
        base["snow"]["drift"] = json!(false);
    }
    overlay(&mut base, file, "");
    base["preset"] = json!(name);
    if !base["agent"].as_str().is_some_and(crate::cli::known) {
        base["agent"] = json!("claude")
    }
    for (key, min, max) in [("/fps", 1., 60.), ("/scrollback", 0., 10000.), ("/snow/clearance", 0., 6.), ("/lights/spacing", 3., 30.)] {
        let v = base.pointer_mut(key).unwrap();
        *v = json!(v.as_f64().unwrap().round().clamp(min, max) as usize);
    }
    let mut c: Config = serde_json::from_value(base)?;
    let [a, b, _, d] = holiday.colors;
    c.snow.colors =
        if holiday.motif == Motif::Christmas { [0x6b8aab, 0xb9d4ef, 0xffffff] } else { [crate::effects::mix(0x0b1420, d, 0.52), b, a] };
    c.snow.rise = !c.snow.drift && matches!(holiday.motif, Motif::Lanterns | Motif::Fireworks | Motif::Hearts);
    c.snow.glyphs = holiday.glyphs;
    for (key, glyph) in ["far", "mid", "near"].into_iter().zip(&mut c.snow.glyphs) {
        if let Some(s) = file["snow"]["glyphs"][key].as_str()
            && let Ok(ch) = s.parse::<char>()
            && ch.width() == Some(1)
        {
            *glyph = ch;
        }
    }
    c.today = today;
    c.holiday = holiday;
    c.band.prepare(&c.holiday, today);
    c.snow.density = c.snow.density.clamp(0., 0.1);
    for a in [&mut c.visit, &mut c.flyby] {
        a.min_gap = a.min_gap.max(10.);
        a.max_gap = a.max_gap.max(a.min_gap)
    }
    Ok(c)
}

impl Band {
    fn prepare(&mut self, h: &Holiday, today: NaiveDate) {
        let countdown = h.countdown(today);
        let date = h.start.map(|d| d.to_string()).unwrap_or_default();
        let expand = |template: &str| {
            let mut text = String::from(" ");
            for piece in template.split_inclusive('}') {
                if let Some((prefix, key)) = piece.rsplit_once('{') {
                    text.push_str(prefix);
                    match key {
                        "greeting}" => text.push_str(&h.greeting),
                        "holiday}" => text.push_str(&h.name),
                        "countdown}" => text.push_str(&countdown),
                        "date}" => text.push_str(&date),
                        _ => {
                            text.push('{');
                            text.push_str(key);
                        }
                    }
                } else {
                    text.push_str(piece);
                }
            }
            text.push(' ');
            text
        };
        if let Some(short) = self.text.strip_suffix(" · {countdown}") {
            self.compact = expand(short);
            if self.compact.trim() == countdown {
                self.text.clone_from(&self.compact);
                return;
            }
        }
        self.text = expand(&self.text);
    }
}

fn spinner_tips(c: &Config) -> Vec<String> {
    let mut tips = Vec::with_capacity(4);
    for (key, action) in
        [("flyby", c.holiday.flyby_tip()), ("visit", "invite a visitor"), ("preset", "switch between calm, festive and max")]
    {
        if let Some(shortcut) = c.hotkeys.get(key).filter(|s| !s.trim().is_empty()) {
            let shortcut = shortcut.to_ascii_uppercase().replace("CTRL+", "Ctrl+").replace("ALT+", "Alt+");
            tips.push(format!("Press {shortcut} to {action}."));
        }
    }
    tips.extend(c.holiday.quips().iter().map(|s| s.to_string()));
    tips.push("Run revl --holidays to see the calendar.".into());
    tips
}

fn tint_theme(theme: &mut Value, h: &Holiday) {
    use crate::effects::mix;
    let [lead, shimmer, edge, accent] = h.colors;
    let dark = 0x0c0f18;
    // Carry the palette through the conversation. Keep status, permission
    // and diff colours stable, even on holidays with red or green accents.
    theme["name"] = json!(format!("revl · {}", h.name));
    for (key, color) in [
        ("claude", lead),
        ("claudeShimmer", shimmer),
        ("promptBorder", edge),
        ("promptBorderShimmer", accent),
        ("text", mix(0xf5f7fc, shimmer, 0.08)),
        ("inverseText", dark),
        ("inactive", mix(0x9da1ae, shimmer, 0.2)),
        ("subtle", mix(0x747986, accent, 0.15)),
        ("suggestion", mix(0xf5f7fc, shimmer, 0.55)),
        ("planMode", edge),
        ("bashBorder", accent),
        ("ide", shimmer),
        ("userMessageBackground", mix(dark, lead, 0.14)),
        ("userMessageBackgroundHover", mix(dark, lead, 0.22)),
        ("selectionBg", mix(dark, shimmer, 0.32)),
        ("bashMessageBackgroundColor", mix(dark, accent, 0.11)),
        ("memoryBackgroundColor", mix(dark, edge, 0.11)),
    ] {
        theme["overrides"][key] = json!(format!("#{color:06x}"));
    }
}

fn settings(c: &Config) -> Result<(Value, Value, &'static str)> {
    let h = &c.holiday;
    let mut theme: Value = serde_json::from_str(include_str!("../assets/revl-christmas.json"))?;
    let id = if h.motif == Motif::Christmas {
        "revl-christmas"
    } else {
        tint_theme(&mut theme, h);
        "revl-holiday"
    };
    let spinners = h.spinners();
    let mut v = if spinners.is_empty() {
        // The original Christmas theme includes its own longer spinner list.
        serde_json::from_str::<Value>(include_str!("../assets/christmas.json"))?
    } else {
        json!({
            "theme": format!("custom:{id}"),
            "tui": "fullscreen",
            "spinnerVerbs": { "mode": "replace", "verbs": spinners },
            "spinnerTipsOverride": {
                "excludeDefault": true, "label": h.greeting, "tips": spinner_tips(c),
            }
        })
    };
    v.as_object_mut().unwrap().extend(c.claude.settings.as_object().unwrap().clone());
    Ok((v, theme, id))
}

pub fn claude_settings(c: &Config) -> Result<PathBuf> {
    let (v, theme, id) = settings(c)?;
    let p = home("revl").join("claude-settings.json");
    save(&home("claude").join(format!("themes/{id}.json")), &serde_json::to_string_pretty(&theme)?)?;
    save(&p, &serde_json::to_string_pretty(&v)?)?;
    Ok(p)
}

#[test]
fn old_settings_carry_over_once() {
    let tmp = tempfile::tempdir().unwrap();
    let (old, new) = (tmp.path().join("old"), tmp.path().join("new"));
    carry_over(&old, &new).unwrap();
    assert!(!new.exists());
    fs::create_dir(&old).unwrap();
    fs::write(old.join("config.json"), "{}").unwrap();
    carry_over(&old, &new).unwrap();
    assert_eq!(fs::read_to_string(new.join("config.json")).unwrap(), "{}");
    fs::write(old.join("config.json"), "changed").unwrap();
    carry_over(&old, &new).unwrap();
    assert_eq!(fs::read_to_string(new.join("config.json")).unwrap(), "{}");
}

#[test]
fn validation() {
    let c = resolve(
        &json!({"fps":-5,"agent":"bad","snow":{"density":2,"glyphs":{"far":"界"}},"lights":{"spacing":false},"visit":{"maxGap":0},"claude":{"settings":{"extra":5}}}),
        Some("calm"), &Selection { id: Some("christmas".into()), ..Default::default() }, NaiveDate::default(),
    ).unwrap();
    assert_eq!((c.fps, c.agent.as_str(), c.lights.spacing), (1, "claude", 9));
    assert_eq!(c.snow.density, 0.1);
    assert_eq!(c.snow.glyphs[0], '·');
    assert_eq!(c.visit.max_gap, c.visit.min_gap);
    assert_eq!(c.claude.settings["extra"], 5);
}

#[test]
fn holiday_settings_layer_file_and_cli_overrides() {
    let file = json!({
        "holiday":"home","holidays":{"home":{
            "name":"Homecoming","motif":"lanterns","colors":["#abcdEF","#123456","#bbaaff","#8899ff"],"glyphs":[".","+","%"]
        }},
        "scrollback":0,"snow":{"glyphs":{"mid":"*"}},
        "band":{"text":"{greeting} • {holiday} • {date}"},
        "claude":{"settings":{"editorMode":"vim"}}
    });
    let pick = Selection { date: Some("2099-03-02".into()), greeting: Some("Hello {date}".into()), ..Default::default() };
    let c = resolve(&file, Some("calm"), &pick, NaiveDate::default()).unwrap();
    assert_eq!(c.scrollback, 0);
    assert_eq!(c.band.text, " Hello {date} • Homecoming • 2099-03-02 ");
    assert_eq!(c.snow.glyphs, ['.', '*', '%']);
    assert_eq!(c.title_prefix, "% ");
    assert!(c.snow.rise && !c.snow.drift);
    let (v, theme, _) = settings(&c).unwrap();
    assert_eq!(theme["overrides"]["claude"], "#abcdef");
    assert_eq!(v["editorMode"], "vim");
    assert_eq!(v["spinnerVerbs"]["verbs"][0], "Lighting lanterns");
    assert!(!v.to_string().contains("Santa"));
    let c = resolve(&json!({"holiday":"christmas"}), None, &Default::default(), NaiveDate::default()).unwrap();
    assert_eq!(settings(&c).unwrap().0, serde_json::from_str::<Value>(include_str!("../assets/christmas.json")).unwrap());
}

#[test]
fn claude_tips_and_surfaces_follow_the_design_and_shortcuts() {
    let today = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
    let file = json!({"holiday":"diwali", "hotkeys":{"flyby":"ctrl+alt+d","visit":""}});
    let pick = Selection { greeting: Some("Lights on".into()), ..Default::default() };
    let c = resolve(&file, None, &pick, today).unwrap();
    let (v, theme, id) = settings(&c).unwrap();
    assert_eq!(id, "revl-holiday");
    assert_eq!(v["spinnerTipsOverride"]["label"], "Lights on");
    assert_eq!(v["spinnerTipsOverride"]["tips"][0], "Press Ctrl+Alt+D to light a diya.");
    assert!(!v.to_string().contains("Ctrl+Alt+V"));
    assert_eq!(v["spinnerVerbs"]["verbs"][0], "Lighting diyas");

    let c = resolve(&json!({"holiday":"ramadan"}), None, &pick, today).unwrap();
    let (other, night, _) = settings(&c).unwrap();
    assert_ne!(v["spinnerVerbs"], other["spinnerVerbs"]);
    assert_ne!(theme["overrides"]["userMessageBackground"], night["overrides"]["userMessageBackground"]);
    for key in ["permission", "error", "success", "diffAdded", "diffRemoved"] {
        assert_eq!(theme["overrides"][key], night["overrides"][key]);
    }
}

#[test]
fn claude_spinner_settings_respect_user_overrides_and_design_changes() {
    let today = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
    let file = json!({
        "holiday":"birthday", "holidays":{"birthday":{"motif":"lanterns"}},
        "claude":{"settings":{"spinnerTipsOverride":{"tips":["My tip"]}}}
    });
    let c = resolve(&file, None, &Selection::default(), today).unwrap();
    let (v, _, _) = settings(&c).unwrap();
    assert_eq!(v["spinnerVerbs"]["verbs"][0], "Lighting lanterns");
    assert_eq!(v["spinnerTipsOverride"], file["claude"]["settings"]["spinnerTipsOverride"]);
    assert_eq!(c.holiday.verbs(), Motif::Lanterns.verbs());
}
