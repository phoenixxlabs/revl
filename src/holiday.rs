//! Resolve the calendar once per configuration or local date change.
//! Use civil dates from the local clock. Explicit dates override built-in rules.

mod dates;
mod lights;
mod voice;

use anyhow::{Context, Result, bail, ensure};
use chrono::{Datelike, NaiveDate};
use serde::Deserialize;
use serde_json::Value;
use unicode_width::UnicodeWidthChar;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Motif {
    Christmas,
    Fireworks,
    Hearts,
    Blossom,
    Harvest,
    Spooky,
    Lanterns,
    Stars,
}

use Motif::*;

impl Motif {
    pub fn glyphs(self) -> [char; 3] {
        match self {
            Christmas => ['·', '*', '✶'],
            Fireworks => ['·', '+', '✹'],
            Hearts => ['·', '♡', '♥'],
            Blossom => ['˙', '✿', '❀'],
            Harvest => ['·', '❧', '◆'],
            Spooky => ['˙', '✧', '☾'],
            Lanterns => ['·', '◇', '◈'],
            Stars => ['·', '✧', '★'],
        }
    }

    pub fn verbs(self) -> &'static [&'static str] {
        match self {
            Christmas => {
                &["Sleighed", "Caroled", "Wrapped", "Frosted", "Tinseled", "Mulled", "Trimmed", "Toasted", "Gingerbreaded", "Snowed"]
            }
            Fireworks => &["Sparkled", "Dazzled", "Flared", "Celebrated"],
            Hearts => &["Charmed", "Adored", "Cherished", "Swooned"],
            Blossom => &["Bloomed", "Sprouted", "Blossomed", "Flourished"],
            Harvest => &["Gathered", "Harvested", "Ripened", "Bundled"],
            Spooky => &["Haunted", "Conjured", "Bewitched", "Spooked"],
            Lanterns => &["Kindled", "Glimmered", "Glowed", "Illuminated"],
            Stars => &["Sparkled", "Shimmered", "Twinkled", "Shone"],
        }
    }

    pub fn spinners(self) -> &'static [&'static str] {
        match self {
            Christmas => &[], // The original settings include a longer set.
            Fireworks => &["Counting down", "Lighting the fuse", "Launching fireworks", "Scattering sparks"],
            Hearts => &["Folding a letter", "Picking roses", "Sealing the envelope", "Writing a card"],
            Blossom => &["Planting seeds", "Opening petals", "Gathering flowers", "Following butterflies"],
            Harvest => &["Gathering leaves", "Picking apples", "Filling baskets", "Setting the table"],
            Spooky => &["Brewing potions", "Carving pumpkins", "Waking bats", "Spinning cobwebs"],
            Lanterns => &["Lighting lanterns", "Folding paper", "Tracing patterns", "Tending the flame"],
            Stars => &["Charting stars", "Catching starlight", "Tracing constellations", "Watching the sky"],
        }
    }
}

struct Theme {
    id: &'static str,
    name: &'static str,
    greeting: &'static str,
    date: &'static str,
    motif: Motif,
    colors: [u32; 4],
}

const fn theme(id: &'static str, name: &'static str, greeting: &'static str, date: &'static str, motif: Motif, colors: [u32; 4]) -> Theme {
    Theme { id, name, greeting, date, motif, colors }
}

const NEUTRAL: Theme = theme("celebrate", "Celebration", "Let’s celebrate", "", Stars, [0x82dfff, 0xb89aff, 0xffce78, 0x79efc1]);
const THEMES: &[Theme] = &[
    NEUTRAL,
    theme("new-year", "New Year", "Happy New Year", "01-01", Fireworks, [0xffcc55, 0x5ce1eb, 0xa18aff, 0xff829d]),
    theme("new-years-eve", "New Year’s Eve", "Happy New Year’s Eve", "12-31", Fireworks, [0xf9c854, 0xbf95ff, 0x88caff, 0xf684a9]),
    theme("christmas", "Christmas", "Merry Christmas", "12-25", Christmas, [0xff4d5e, 0x46d68c, 0xffd166, 0x6cc4ff]),
    theme("christmas-eve", "Christmas Eve", "Happy Christmas Eve", "12-24", Christmas, [0xff6a77, 0x46d68c, 0xffd166, 0x6cc4ff]),
    theme("boxing-day", "Boxing Day", "Happy Boxing Day", "12-26", Stars, [0x85bfff, 0xff8b99, 0xffeab5, 0x8fdecf]),
    theme("lunar-new-year", "Lunar New Year", "Happy Lunar New Year", "", Lanterns, [0xff5344, 0xffca4b, 0xff9c68, 0xf5e8ae]),
    theme("valentines", "Valentine’s Day", "Happy Valentine’s Day", "02-14", Hearts, [0xff6898, 0xffb4d1, 0xdf8dff, 0xff7772]),
    theme("holi", "Holi", "Happy Holi", "", Blossom, [0xff5994, 0x4aded1, 0xffc040, 0xbc83ff]),
    theme("st-patricks", "St Patrick’s Day", "Happy St Patrick’s Day", "03-17", Blossom, [0x63d391, 0xb4ec6e, 0xffcf50, 0x56cead]),
    theme("easter", "Easter", "Happy Easter", "", Blossom, [0xc79aff, 0xff9ecb, 0x85e3b6, 0xffdc74]),
    theme("earth-day", "Earth Day", "Happy Earth Day", "04-22", Blossom, [0x69d999, 0x54bbfc, 0xc1df71, 0x6ee9e0]),
    theme("ramadan", "Ramadan", "Ramadan Mubarak", "", Lanterns, [0x5cd3c4, 0xa89bff, 0xffd274, 0x8ac8f8]),
    theme("eid", "Eid al-Fitr", "Eid Mubarak", "", Stars, [0x47d9a6, 0xffd168, 0x74d7e8, 0xb7a2ff]),
    theme("eid-al-adha", "Eid al-Adha", "Eid Mubarak", "", Stars, [0x6adcb9, 0xffd168, 0x84a3ff, 0xb7a2ff]),
    theme("pride", "Pride", "Happy Pride", "06-01", Fireworks, [0xff6594, 0xffc43d, 0x63e5b9, 0x9d8bff]),
    theme("mid-autumn", "Mid-Autumn Festival", "Happy Mid-Autumn Festival", "", Lanterns, [0xffaa54, 0xffda7c, 0x82c4ff, 0xff818a]),
    theme("halloween", "Halloween", "Happy Halloween", "10-31", Spooky, [0xff913d, 0xb38aff, 0xabe868, 0xffc459]),
    theme("diwali", "Diwali", "Happy Diwali", "", Lanterns, [0xffa431, 0xff68ac, 0xffdc78, 0xaf90ff]),
    theme("thanksgiving", "Thanksgiving", "Happy Thanksgiving", "", Harvest, [0xef9253, 0xffc85e, 0xbcd67a, 0xe36b63]),
    theme("hanukkah", "Hanukkah", "Happy Hanukkah", "", Stars, [0x6aaaff, 0xe1eeff, 0xffde88, 0x75d7ff]),
    theme("good-friday", "Good Friday", "Good Friday", "", Blossom, [0xc7b1ff, 0x7fc9ed, 0x9de7cc, 0xdec69e]),
    theme("easter-monday", "Easter Monday", "Happy Easter Monday", "", Blossom, [0xc79aff, 0xff9ecb, 0x85e3b6, 0xffdc74]),
    theme("early-may", "Early May bank holiday", "May Day", "", Blossom, [0x80dfac, 0xe9aaff, 0xffdf76, 0xfca7bf]),
    theme("spring-bank", "Spring bank holiday", "Spring bank holiday", "", Blossom, [0x9ae6b2, 0x7acdee, 0xffd769, 0xff99ba]),
    theme("summer-bank", "Summer bank holiday", "Summer bank holiday", "", Blossom, [0xffcd52, 0x66e3b3, 0x5fbcff, 0xff966b]),
    theme("bonfire-night", "Bonfire Night", "Bonfire Night", "11-05", Fireworks, [0xff723b, 0xffb853, 0xffda73, 0xff778e]),
    theme("thanksgiving-ca", "Canadian Thanksgiving", "Happy Thanksgiving", "", Harvest, [0xff754f, 0xe79e43, 0xffcb74, 0xb9dd8f]),
    theme("canada-day", "Canada Day", "Happy Canada Day", "07-01", Harvest, [0xff5c6c, 0xf8efff, 0xff9b69, 0xffd896]),
    theme("independence-day", "Independence Day", "Happy Fourth of July", "07-04", Fireworks, [0xff5f73, 0x76acff, 0xedf2ff, 0xffba63]),
    theme("kwanzaa", "Kwanzaa", "Happy Kwanzaa", "12-26", Harvest, [0xe85c5c, 0x5bcd85, 0xffc566, 0xc6e794]),
    theme("birthday", "Birthday", "Happy Birthday", "", Fireworks, [0xff78ac, 0x65e2ce, 0x97aaff, 0xffce74]),
    theme("anniversary", "Anniversary", "Happy Anniversary", "", Hearts, [0xff9f8f, 0xffd87b, 0xd6b4ff, 0xf37994]),
];

#[derive(Debug, PartialEq, Eq)]
pub struct Holiday {
    /// Built-in artwork and language. Personal motifs use their own defaults.
    pub design: &'static str,
    pub name: String,
    pub greeting: String,
    pub motif: Motif,
    pub colors: [u32; 4],
    pub glyphs: [char; 3],
    pub start: Option<NaiveDate>,
}

impl Default for Holiday {
    fn default() -> Self {
        Self {
            design: NEUTRAL.id,
            name: String::new(),
            greeting: String::new(),
            motif: NEUTRAL.motif,
            colors: NEUTRAL.colors,
            glyphs: NEUTRAL.motif.glyphs(),
            start: None,
        }
    }
}

#[derive(Default)]
pub struct Selection {
    pub id: Option<String>,
    pub date: Option<String>,
    pub greeting: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Custom<'a> {
    name: Option<&'a str>,
    greeting: Option<&'a str>,
    motif: Option<Motif>,
    colors: Option<[&'a str; 4]>,
    glyphs: Option<[char; 3]>,
    date: Option<Dates<'a>>,
    days: Option<u32>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Dates<'a> {
    Single(&'a str),
    List(#[serde(borrow)] Vec<&'a str>),
}

fn validate(text: &str) -> Result<()> {
    ensure!(!text.trim().is_empty() && !text.chars().any(char::is_control), "holiday names and greetings must be nonempty single lines");
    Ok(())
}

fn occurrence(date: &str, today: NaiveDate, days: u32) -> Result<Option<NaiveDate>> {
    let relevant = |d: &NaiveDate| (today - *d).num_days() < i64::from(days);
    let matches = |pattern: &str| {
        date.len() == pattern.len() && date.bytes().zip(pattern.bytes()).all(|(b, p)| if p == b'-' { b == p } else { b.is_ascii_digit() })
    };
    if matches("MM-DD") {
        // Start in the previous year for multi-day events spanning New Year.
        // Eight years covers leap day across a non-leap century.
        if let Ok(day) = format!("2000-{date}").parse::<NaiveDate>() {
            return Ok((today.year() - 1..=today.year() + 8).filter_map(|y| day.with_year(y)).find(relevant));
        }
    } else if matches("YYYY-MM-DD")
        && let Ok(day) = date.parse::<NaiveDate>()
    {
        return Ok(Some(day).filter(relevant));
    }
    bail!("invalid holiday date {date:?}, use MM-DD or YYYY-MM-DD")
}

fn configured(file: &Value, id: &str, today: NaiveDate, date: Option<&str>) -> Result<Holiday> {
    ensure!(!matches!(id, "auto" | "next"), "{id} is reserved for calendar selection");
    validate(id)?;
    let base = THEMES.iter().find(|theme| theme.id == id);
    let custom: Custom = match file["holidays"].get(id) {
        Some(value) => Custom::deserialize(value).with_context(|| format!("invalid holidays.{id}"))?,
        None if base.is_some() || date.is_some() => Custom::default(),
        None => bail!("unknown holiday {id:?}, use --holidays or supply --holiday-date"),
    };
    let motif = custom.motif.or(base.map(|b| b.motif)).unwrap_or(Stars);
    let name = custom.name.or(base.map(|b| b.name)).unwrap_or(id);
    validate(name)?;
    let greeting = match (custom.greeting, custom.name, base) {
        (Some(s), _, _) => s.to_owned(),
        (None, None, Some(b)) => b.greeting.to_owned(),
        _ => format!("Happy {name}"),
    };
    validate(&greeting)?;
    let mut colors = base.unwrap_or(&NEUTRAL).colors;
    if let Some(palette) = custom.colors {
        for (dest, hex) in colors.iter_mut().zip(palette) {
            ensure!(hex.len() == 7 && hex.starts_with('#') && hex[1..].bytes().all(|c| c.is_ascii_hexdigit()), "expected #RRGGBB");
            *dest = u32::from_str_radix(&hex[1..], 16)?;
        }
    }
    let design = base.filter(|theme| theme.motif == motif).map_or("custom", |theme| theme.id);
    let glyphs = custom.glyphs.unwrap_or_else(|| match design {
        "new-years-eve" => ['·', '✧', '✹'],
        "christmas-eve" => ['·', '*', '✧'],
        "boxing-day" => ['·', '▪', '❖'],
        "lunar-new-year" => ['·', '◆', '❖'],
        "holi" => ['˙', '•', '●'],
        "st-patricks" => ['·', '❧', '♣'],
        "earth-day" => ['·', '❧', '❀'],
        "easter" => ['˙', '✿', '●'],
        "easter-monday" => ['˙', '●', '✿'],
        "spring-bank" => ['·', '❀', '✿'],
        "ramadan" => ['·', '✧', '☾'],
        "eid" => ['·', '✦', '☾'],
        "eid-al-adha" => ['·', '★', '☾'],
        "mid-autumn" => ['·', '✧', '●'],
        "diwali" => ['·', '✧', '♦'],
        "hanukkah" => ['·', '✧', '✡'],
        "good-friday" => ['·', '˙', '✧'],
        "summer-bank" => ['·', '✧', '☀'],
        "kwanzaa" => ['·', '◆', '✦'],
        "birthday" => ['·', '▪', '✦'],
        "pride" => ['·', '▪', '●'],
        "anniversary" => ['·', '✧', '♥'],
        "bonfire-night" => ['·', '+', '♦'],
        "thanksgiving-ca" => ['·', '◆', '❧'],
        "canada-day" => ['˙', '◆', '❧'],
        "independence-day" => ['·', '✦', '★'],
        _ => motif.glyphs(),
    });
    ensure!(glyphs.iter().all(|c| c.width() == Some(1) && !c.is_whitespace()), "use three single-column particle glyphs");
    let days = custom.days.unwrap_or_else(|| dates::duration(id));
    ensure!((1..=366).contains(&days), "holiday days must be 1 to 366");
    let start = if let Some(s) = date {
        occurrence(s, today, days)?
    } else if let Some(val) = custom.date {
        let dates = match &val {
            Dates::Single(s) => std::slice::from_ref(s),
            Dates::List(dates) => dates.as_slice(),
        };
        ensure!(!dates.is_empty(), "empty holiday date list");
        let mut next = None;
        for item in dates {
            if let Some(d) = occurrence(item, today, days)? {
                next = Some(next.map_or(d, |prev: NaiveDate| prev.min(d)));
            }
        }
        next
    } else if let Some(b) = base.filter(|b| !b.date.is_empty()) {
        occurrence(b.date, today, days)?
    } else {
        dates::moving(id, today, custom.days)
    };
    Ok(Holiday { design, name: name.into(), greeting, motif, colors, glyphs, start })
}

/// In the default calendar, personal events come first and a new event
/// starts ahead of an ongoing one. Explicit calendars always use file order.
fn calendar(file: &Value, today: NaiveDate, include_future: bool, mut active: impl FnMut(&str, &Holiday)) -> Result<Option<Holiday>> {
    let mut best = None;
    let mut rank = None;
    let mut consider = |id: &str, builtin: bool| -> Result<()> {
        let h = configured(file, id, today, None)?;
        if let Some(start) = h.start {
            if start <= today {
                active(id, &h);
            } else if !include_future {
                return Ok(());
            }
            let key = (start.max(today), builtin, builtin && start < today);
            if rank.is_none_or(|prev| key < prev) {
                best = Some(h);
                rank = Some(key);
            }
        }
        Ok(())
    };
    if let Some(calendar) = file.get("calendar") {
        for item in calendar.as_array().context("calendar must be a list of holiday names")? {
            consider(item.as_str().context("expected a holiday name in calendar")?, false)?;
        }
    } else {
        let region = match file.get("region") {
            Some(v) => v.as_str().context("region must be a country code")?.to_ascii_uppercase(),
            None => dates::region(),
        };
        let custom = file["holidays"].as_object();
        if let Some(entries) = custom {
            for id in entries.keys() {
                if id != "celebrate" {
                    consider(id, false)?;
                }
            }
        }
        for theme in THEMES {
            if dates::automatic(theme.id, &region) && !custom.is_some_and(|entries| entries.contains_key(theme.id)) {
                consider(theme.id, true)?;
            }
        }
    }
    Ok(best)
}

pub fn show_day(file: &Value, today: NaiveDate) -> Result<()> {
    println!("{today}  ·  {}", today.format("%A"));
    let selected = calendar(file, today, false, |id, h| {
        println!("  {id:18}  {}", h.name);
    })?;
    if let Some(h) = selected {
        println!("Auto theme    {}", h.greeting);
    } else {
        println!("No holiday today. Using the neutral theme.");
    }
    Ok(())
}

pub fn resolve(file: &Value, selection: &Selection, today: NaiveDate) -> Result<Holiday> {
    if let Some(v) = file.get("holidays") {
        ensure!(v.is_object(), "holidays must be an object");
    }
    let id = match &selection.id {
        Some(id) => id,
        None => file.get("holiday").map_or(Ok("auto"), |v| v.as_str().context("holiday must be a name"))?,
    };
    let mut h = if matches!(id, "auto" | "next") {
        ensure!(selection.date.is_none(), "choose a holiday with --holiday NAME before setting --holiday-date");
        match calendar(file, today, id == "next", |_, _| {})? {
            Some(h) => h,
            None => {
                let mut neutral = configured(file, "celebrate", today, None)?;
                if file["holidays"]["celebrate"]["greeting"].is_null() {
                    neutral.greeting = today.format("%A · %-d %B").to_string();
                }
                neutral
            }
        }
    } else {
        configured(file, id, today, selection.date.as_deref())?
    };
    if let Some(text) = &selection.greeting {
        validate(text)?;
        h.greeting.clone_from(text);
    }
    Ok(h)
}

impl Holiday {
    pub fn countdown(&self, today: NaiveDate) -> String {
        match self.start.map(|d| (d - today).num_days()) {
            Some(1) => format!("{} is tomorrow", self.name),
            Some(d) if d > 1 => format!("{d} days to {}", self.name),
            _ => self.greeting.clone(),
        }
    }
}

pub fn list(file: &Value, today: NaiveDate) -> Result<()> {
    println!("revl --holiday NAME    ·    dates in local time\n");
    println!("  {:18}  {:12}  Greeting", "Name", "Next start");
    let extra = file["holidays"].as_object().into_iter().flat_map(|m| m.keys().map(String::as_str));
    for id in THEMES.iter().map(|t| t.id).chain(extra.filter(|id| !THEMES.iter().any(|t| t.id == *id))) {
        let h = configured(file, id, today, None)?;
        let date = h.start.map_or_else(|| "—".into(), |d| d.to_string());
        println!("  {id:18}  {date:12}  {}  {}", h.glyphs[2], h.greeting);
    }
    println!("\nUse auto for today's events or next for a countdown. Moon-sighting dates are provisional.");
    println!("Supply --holiday-date MM-DD or YYYY-MM-DD with a holiday to override its date.");
    Ok(())
}

#[cfg(test)]
pub fn designs() -> impl Iterator<Item = Holiday> {
    THEMES.iter().map(|t| configured(&Value::Null, t.id, NaiveDate::default(), None).unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn on(file: &Value, date: &str) -> Holiday {
        resolve(file, &Selection::default(), date.parse().unwrap()).unwrap()
    }

    #[test]
    fn builtins_have_valid_glyphs_and_labels() {
        for theme in THEMES {
            let h = on(&json!({"holiday":theme.id}), "2027-01-01");
            assert_eq!(h.name, theme.name);
            assert_eq!(h.design, theme.id);
            assert_eq!(h.motif, theme.motif);
            assert_eq!(h.start.is_none(), matches!(theme.id, "celebrate" | "birthday" | "anniversary"));
            assert!(h.verbs().iter().all(|v| v.is_ascii()));
        }
        let changed = on(&json!({"holiday":"easter", "holidays":{"easter":{"motif":"stars"}}}), "2027-01-01");
        assert_eq!(changed.design, "custom");
        assert_eq!(changed.motif, Motif::Stars);
    }

    #[test]
    fn builtin_particles_are_not_shared() {
        let mut seen = std::collections::HashMap::new();
        for h in designs() {
            assert_eq!(seen.insert(h.glyphs, h.design), None, "{}", h.design);
        }
    }

    #[test]
    fn calendar_keeps_active_days_and_breaks_ties_by_order() {
        let file = json!({
            "calendar":["festival","new-year","birthday","eid"],
            "holidays":{
                "festival":{"name":"Festival","date":"12-30","days":4},
                "birthday":{"date":"01-03"},
                "eid":{"date":["2028-02-09","2026-10-05","2027-04-11"]}
            }
        });
        assert_eq!(on(&file, "2026-12-29").name, "Celebration");
        assert_eq!(on(&file, "2027-01-01").name, "Festival");
        assert_eq!(on(&file, "2027-01-02").name, "Festival");
        assert_eq!(on(&file, "2027-01-03").name, "Birthday");
        assert_eq!(on(&file, "2027-01-04").start, None);
        assert_eq!(on(&file, "2027-04-11").name, "Eid al-Fitr");
        let mut upcoming = file.clone();
        upcoming["holiday"] = json!("next");
        assert_eq!(on(&upcoming, "2027-01-04").start.unwrap().to_string(), "2027-04-11");
        assert_eq!(on(&file, "2027-04-12").name, "Celebration");
        assert_eq!(on(&json!({}), "2026-12-31").name, "New Year’s Eve");
    }

    #[test]
    fn leap_day_and_expired_or_undated_events() {
        let file = json!({"holiday":"birthday","holidays":{"birthday":{"date":"02-29"}}});
        assert_eq!(on(&file, "2096-03-01").start.unwrap().to_string(), "2104-02-29");
        let file = json!({"calendar":["birthday","launch"],"holidays":{"launch":{"date":"2027-02-02"}}});
        assert_eq!(on(&file, "2027-02-02").name, "launch");
        assert_eq!(on(&file, "2027-02-03").name, "Celebration");
        let h = on(&json!({"holiday":"birthday"}), "2027-02-03");
        assert_eq!(h.countdown("2027-02-03".parse().unwrap()), "Happy Birthday");
    }

    #[test]
    fn exact_matches_only_and_personal_calendar_overrides() {
        let gb = json!({"region":"GB"});
        for (date, name) in [
            ("2027-01-01", "New Year"),
            ("2027-01-02", "Celebration"),
            ("2027-02-06", "Lunar New Year"),
            ("2027-02-14", "Valentine’s Day"),
            ("2027-03-09", "Ramadan"),
            ("2027-03-10", "Eid al-Fitr"),
            ("2027-03-22", "Holi"),
            ("2027-03-26", "Good Friday"),
            ("2027-03-28", "Easter"),
            ("2027-05-17", "Eid al-Adha"),
            ("2027-09-15", "Mid-Autumn Festival"),
            ("2027-10-29", "Diwali"),
            ("2027-10-30", "Celebration"),
            ("2027-10-31", "Halloween"),
            ("2027-11-05", "Bonfire Night"),
            ("2027-11-25", "Celebration"),
            ("2027-12-24", "Christmas Eve"),
            ("2027-12-25", "Christmas"),
            ("2027-12-26", "Boxing Day"),
            ("2027-12-27", "Hanukkah"),
            ("2027-12-31", "New Year’s Eve"),
            ("2028-01-01", "New Year"),
            ("2028-01-02", "Celebration"),
        ] {
            assert_eq!(on(&gb, date).name, name, "{date}");
        }
        assert_eq!(on(&json!({"region":"US"}), "2027-11-25").name, "Thanksgiving");
        assert_eq!(on(&json!({"region":"CA"}), "2027-10-11").name, "Canadian Thanksgiving");
        let personal = json!({"holidays":{"birthday":{"date":"10-31"},"diwali":{"date":"2027-10-28"}}});
        assert_eq!(on(&personal, "2027-10-31").name, "Birthday");
        assert_eq!(on(&personal, "2027-10-28").name, "Diwali");
        assert_eq!(on(&personal, "2027-10-29").name, "Celebration");
        assert_eq!(on(&json!({"calendar":["hanukkah","christmas"]}), "2027-12-25").name, "Hanukkah");
    }

    #[test]
    fn invalid_custom_definitions_are_rejected() {
        for bad in [
            json!({"date":"02-30"}),
            json!({"date":"2027-02-29"}),
            json!({"date":[]}),
            json!({"colors":["#fff","#ffffff","#ff8888","#778899"]}),
            json!({"days":0}),
            json!({"glyphs":["x","界","a"]}),
            json!({"motif":"missing"}),
            json!({"greeting":"a\nb"}),
        ] {
            let file = json!({"holiday":"custom","holidays":{"custom":bad}});
            assert!(resolve(&file, &Default::default(), NaiveDate::default()).is_err(), "{file}");
        }
    }
}
