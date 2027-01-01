//! Local civil dates, with no calendar service or cache needed at launch.
//! Sources and regional conventions are listed in docs/GUIDE.md.

use chrono::{Datelike, Duration, NaiveDate, Weekday};

// One MMDD per Gregorian year, starting in 2025. Keep the non-Gregorian
// dates explicit rather than silently repeating a previous year's date.
const LUNAR_NEW_YEAR: [u16; 26] =
    [129, 217, 206, 126, 213, 203, 123, 211, 131, 219, 208, 128, 215, 204, 124, 212, 201, 122, 210, 130, 217, 206, 126, 214, 202, 123];
const MID_AUTUMN: [u16; 26] = [
    1006, 925, 915, 1003, 922, 912, 1001, 919, 908, 927, 916, 1004, 924, 913, 1002, 920, 910, 928, 917, 1005, 925, 915, 1004, 922, 911, 930,
];
const HOLI: [u16; 16] = [314, 304, 322, 311, 301, 320, 309, 327, 316, 305, 324, 312, 302, 321, 311, 329];
const DIWALI: [u16; 16] = [1020, 1108, 1029, 1017, 1105, 1026, 1114, 1102, 1022, 1110, 1030, 1018, 1107, 1027, 1115, 1104];
// 25 Kislev, the first daytime date, followed by seven more civil days.
const HANUKKAH: [u16; 16] = [1215, 1205, 1225, 1213, 1202, 1221, 1210, 1128, 1217, 1207, 1226, 1214, 1203, 1222, 1212, 1130];

// UK published dates. Future sightings can differ. Each row is a Hijri
// year, so two starts in one Gregorian year are represented independently.
const ISLAMIC: [[i32; 3]; 17] = [
    // First fast, Eid al-Fitr, Eid al-Adha
    [20250301, 20250330, 20250606],
    [20260218, 20260320, 20260527],
    [20270208, 20270310, 20270517],
    [20280128, 20280227, 20280505],
    [20290116, 20290215, 20290424],
    [20300106, 20300205, 20300414],
    [20301226, 20310125, 20310403],
    [20311215, 20320114, 20320322],
    [20321204, 20330103, 20330312],
    [20331123, 20331223, 20340301],
    [20341112, 20341212, 20350218],
    [20351102, 20351202, 20360208],
    [20361021, 20361120, 20370127],
    [20371011, 20371110, 20380117],
    [20380930, 20381030, 20390106],
    [20390919, 20391019, 20391226],
    [20400908, 20401008, 20401215],
];

fn unpack(year: i32, mmdd: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, mmdd / 100, mmdd % 100).expect("valid built-in date")
}

fn civil(date: i32) -> NaiveDate {
    unpack(date / 10000, (date % 10000) as u32)
}

// Gregorian computus (Meeus/Jones/Butcher). The correction handles the two
// exceptional full-moon cases where Easter is a week earlier.
fn easter(year: i32) -> NaiveDate {
    let cycle = year % 19;
    let century = year / 100;
    let within = year % 100;
    let lunar = (century - (century + 8) / 25 + 1) / 3;
    let epact = (19 * cycle + century - century / 4 - lunar + 15) % 30;
    let weekday = (32 + 2 * (century % 4) + 2 * (within / 4) - epact - within % 4) % 7;
    let correction = (cycle + 11 * epact + 22 * weekday) / 451;
    let offset = epact + weekday - 7 * correction;
    unpack(year, 322) + Duration::days(offset.into())
}

pub fn duration(id: &str) -> u32 {
    match id {
        "hanukkah" => 8,
        "kwanzaa" => 7,
        "ramadan" => 30,
        _ => 1,
    }
}

fn annual(id: &str, year: i32) -> Option<NaiveDate> {
    let nth = |month, weekday, n| NaiveDate::from_weekday_of_month_opt(year, month, weekday, n);
    let last_monday = |month| nth(month, Weekday::Mon, 5).or_else(|| nth(month, Weekday::Mon, 4));
    match id {
        "good-friday" => Some(easter(year) - Duration::days(2)),
        "easter" => Some(easter(year)),
        "easter-monday" => Some(easter(year) + Duration::days(1)),
        "thanksgiving" => nth(11, Weekday::Thu, 4),
        "thanksgiving-ca" => nth(10, Weekday::Mon, 2),
        "early-may" => nth(5, Weekday::Mon, 1),
        "spring-bank" => last_monday(5),
        "summer-bank" => last_monday(8),
        _ => None,
    }
}

pub fn moving(id: &str, today: NaiveDate, days: Option<u32>) -> Option<NaiveDate> {
    let relevant = |d: &NaiveDate| (today - *d).num_days() < i64::from(days.unwrap_or_else(|| duration(id)));
    let table: &[u16] = match id {
        "lunar-new-year" => &LUNAR_NEW_YEAR,
        "mid-autumn" => &MID_AUTUMN,
        "holi" => &HOLI,
        "diwali" => &DIWALI,
        "hanukkah" => &HANUKKAH,
        "ramadan" | "eid" | "eid-al-adha" => {
            let i = match id {
                "ramadan" => 0,
                "eid" => 1,
                _ => 2,
            };
            return ISLAMIC.iter().find_map(|row| {
                let start = civil(row[i]);
                let valid = if i == 0 && days.is_none() { today < civil(row[1]) } else { relevant(&start) };
                valid.then_some(start)
            });
        }
        _ => return (today.year() - 1..=today.year() + 1).filter_map(|y| annual(id, y)).find(relevant),
    };
    table.iter().enumerate().map(|(i, &mmdd)| unpack(2025 + i as i32, mmdd.into())).find(relevant)
}

pub fn region() -> String {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Globalization::GetUserDefaultGeoName;
        let mut buffer = [0u16; 16];
        // The Windows home region is independent of the display language.
        let n = unsafe { GetUserDefaultGeoName(buffer.as_mut_ptr(), buffer.len() as i32) };
        if n > 1 {
            return String::from_utf16_lossy(&buffer[..n as usize - 1]);
        }
    }
    for key in ["LC_ALL", "LC_TIME", "LANG"] {
        if let Ok(s) = std::env::var(key)
            && !s.is_empty()
        {
            if let Some(region) = s.split(['.', '@']).next().unwrap_or_default().rsplit_once(['_', '-']) {
                return region.1.to_ascii_uppercase();
            }
            break;
        }
    }
    String::new()
}

pub fn automatic(id: &str, region: &str) -> bool {
    match id {
        "thanksgiving" | "independence-day" => region == "US",
        "thanksgiving-ca" | "canada-day" => region == "CA",
        "boxing-day" => matches!(region, "GB" | "CA" | "AU" | "NZ" | "IE"),
        "good-friday" | "easter-monday" | "early-may" | "spring-bank" | "summer-bank" | "bonfire-night" => region == "GB",
        "celebrate" => false,
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variable_dates_and_lunar_year_boundaries() {
        let get = |id, date: &str| moving(id, date.parse().unwrap(), None).unwrap().to_string();
        assert_eq!(get("easter", "2027-01-01"), "2027-03-28");
        assert_eq!(get("good-friday", "2027-01-01"), "2027-03-26");
        assert_eq!(get("easter-monday", "2027-01-01"), "2027-03-29");
        assert_eq!(get("easter", "2038-01-01"), "2038-04-25");
        assert_eq!(get("thanksgiving", "2027-01-01"), "2027-11-25");
        assert_eq!(get("thanksgiving-ca", "2027-01-01"), "2027-10-11");
        assert_eq!(get("summer-bank", "2027-01-01"), "2027-08-30");
        assert_eq!(get("ramadan", "2030-02-06"), "2030-12-26");
        assert_eq!(get("ramadan", "2031-01-24"), "2030-12-26");
        assert_eq!(get("ramadan", "2031-01-25"), "2031-12-15");
        assert_eq!(get("eid", "2033-01-04"), "2033-12-23");
        assert_eq!(get("eid-al-adha", "2039-01-07"), "2039-12-26");
        assert_eq!(get("hanukkah", "2028-01-01"), "2027-12-25");
        assert_eq!(get("hanukkah", "2028-01-02"), "2028-12-13");
        assert!(moving("diwali", unpack(2041, 101), None).is_none());
        for [first, eid, adha] in ISLAMIC {
            assert!(matches!((civil(eid) - civil(first)).num_days(), 29 | 30));
            assert!(civil(adha) > civil(eid));
        }
    }
}
