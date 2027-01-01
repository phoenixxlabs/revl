//! One light string per holiday: bulb shapes, how they move, and their colours.
//! The shapes replace cells of a horizontal rule, so each must be one column wide.

use super::{Holiday, Motif};
use crate::{effects::mix, screen::*};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Motion {
    /// Bulbs fade independently. A bright patch runs along while the agent works.
    Twinkle,
    /// A few bulbs flash at a time.
    Sparkle,
    /// Every bulb beats together, twice in quick succession.
    Pulse,
    /// The whole string brightens and dims slowly.
    Breathe,
    /// Uneven candlelight.
    Flicker,
    /// Brightness rolls along the string.
    Wave,
    /// One bulb in four is lit, moving along.
    Chase,
    /// Constant and dim.
    Still,
}

#[derive(Debug, PartialEq, Eq, Hash)]
pub struct Garland {
    /// Repeated in order, one per spacing. At most three columns each.
    pub bulbs: &'static [&'static str],
    pub motion: Motion,
    /// Fixed colours, for strings whose order matters. Otherwise the holiday palette.
    inks: &'static [u32],
}

const fn string(bulbs: &'static [&'static str], motion: Motion) -> Garland {
    Garland { bulbs, motion, inks: &[] }
}

const RAINBOW: &[u32] = &[0xff576b, 0xff993e, 0xffdc57, 0x5ce08a, 0x4ed6ed, 0x798afa, 0xcd86fa];
const KINARA: &[u32] = &[0xe85c5c, 0xe85c5c, 0xe85c5c, 0x8b8798, 0x5bcd85, 0x5bcd85, 0x5bcd85];

fn noise(n: usize, step: f64) -> f64 {
    ((n as f64 * 12.9898 + step * 78.233).sin() * 43758.5453).rem_euclid(1.)
}

impl Garland {
    /// Brightness from 0 to 1. Time advances in steps so idle frames can be skipped.
    pub fn level(&self, n: usize, t: f64, working: bool) -> f64 {
        let step = |rate: f64| (t * rate).floor() / rate;
        let pick = |idle: f64, busy: f64| if working { busy } else { idle };
        match self.motion {
            Motion::Twinkle => 0.5 + 0.5 * ((t * 4.).floor() * 0.375 + n as f64 * 2.3).sin(),
            Motion::Sparkle => {
                if noise(n, (t * pick(2., 4.)).floor()) < 0.3 {
                    1.
                } else {
                    0.25
                }
            }
            Motion::Pulse => {
                let phase = (step(12.) * pick(0.7, 1.3)).fract();
                let beat = |at: f64| (-((phase - at) / 0.09).powi(2)).exp();
                0.2 + 0.8 * beat(0.15).max(0.7 * beat(0.42))
            }
            Motion::Breathe => 0.5 + 0.5 * (step(6.) * pick(0.9, 2.4) + n as f64 * 0.25).sin(),
            Motion::Flicker => 0.45 + 0.55 * noise(n, (t * pick(4., 7.)).floor()),
            Motion::Wave => 0.5 + 0.5 * (step(8.) * pick(1.8, 5.) - n as f64 * 0.9).sin(),
            Motion::Chase => [1., 0.15, 0.15, 0.55][(n + 4 - (t * pick(2., 5.)) as usize % 4) % 4],
            Motion::Still => 0.4,
        }
    }

    pub fn ink(&self, n: usize, colors: [u32; 4]) -> u32 {
        if self.inks.is_empty() { colors[n % 4] } else { self.inks[n % self.inks.len()] }
    }

    pub fn hang(&self, row: &mut [Cell], spacing: usize, wire: u32, colors: [u32; 4], level: impl Fn(usize, usize) -> f64) {
        for (n, span) in row.chunks_mut(spacing).enumerate() {
            let bulb = self.bulbs[n % self.bulbs.len()];
            let width = bulb.chars().count();
            let start = ((spacing + 2 - width) / 2).min(spacing - width);
            for cell in span.iter_mut() {
                cell.fg = rgb(wire);
            }
            for (i, (cell, ch)) in span.iter_mut().skip(start).zip(bulb.chars()).enumerate() {
                let level = level(n, n * spacing + start + i);
                cell.fg = rgb(mix(wire, self.ink(n, colors), 0.45 + 0.55 * (level * 4.).round() / 4.));
                cell.flags.insert(Flags::BOLD);
                if cell.c == '─' {
                    cell.c = ch
                }
            }
        }
    }
}

impl Holiday {
    pub fn wire(&self) -> u32 {
        if self.motif == Motif::Christmas { 0x3b5875 } else { mix(0x2c3342, self.colors[3], 0.28) }
    }

    pub fn garland(&self) -> Garland {
        use Motion::*;
        match self.design {
            "celebrate" => string(&["✧", "━"], Breathe),
            "new-year" => string(&["✦", "━", "✧", "━"], Sparkle),
            "new-years-eve" => string(&["✧", "•", "✦", "•"], Chase),
            "christmas-eve" => string(&["━━", "━━", "━━", "★"], Breathe),
            "boxing-day" => string(&["━◆━", "▪"], Wave),
            "lunar-new-year" => string(&["❖", "◆"], Breathe),
            "valentines" => string(&["♥", "♡"], Pulse),
            "holi" => string(&["•●•"], Wave),
            "st-patricks" => string(&["♣", "━"], Wave),
            "easter" => string(&["●", "✿"], Breathe),
            "earth-day" => string(&["❧", "❀", "●"], Wave),
            "ramadan" => string(&["☾", "✧", "✧"], Breathe),
            "eid" => string(&["✦", "☾"], Twinkle),
            "eid-al-adha" => string(&["☾", "★", "•"], Breathe),
            "pride" => Garland { bulbs: &["━━━"], motion: Wave, inks: RAINBOW },
            "mid-autumn" => string(&["○", "◐", "●", "◑"], Breathe),
            "halloween" => string(&["●", "^v^"], Flicker),
            "diwali" => string(&["♦", "✧"], Flicker),
            "thanksgiving" => string(&["❧", "●", "◆"], Breathe),
            "hanukkah" => string(&["┻", "┻", "✡", "┻", "┻"], Flicker),
            "good-friday" => string(&["•"], Still),
            "easter-monday" => string(&["✿", "●", "•"], Wave),
            "early-may" => string(&["❀", "━━", "✿", "━━"], Chase),
            "spring-bank" => string(&["✿", "❧"], Breathe),
            "summer-bank" => string(&["☀", "≈≈", "≈≈"], Wave),
            "bonfire-night" => string(&["♦", "•", "✹"], Flicker),
            "thanksgiving-ca" => string(&["◆", "❧"], Wave),
            "canada-day" => string(&["◆", "━━━"], Chase),
            "independence-day" => string(&["★", "━━━"], Sparkle),
            "kwanzaa" => Garland { bulbs: &["┻"], motion: Flicker, inks: KINARA },
            "birthday" => string(&["┻", "●", "✦"], Flicker),
            "anniversary" => string(&["♥♥", "✧"], Pulse),
            _ => match self.motif {
                Motif::Christmas => string(&["━━"], Twinkle),
                Motif::Fireworks => string(&["✹", "•"], Sparkle),
                Motif::Hearts => string(&["♥", "━", "♡", "━"], Pulse),
                Motif::Blossom => string(&["❀", "•"], Wave),
                Motif::Harvest => string(&["❧", "━"], Wave),
                Motif::Spooky => string(&["☾", "•"], Flicker),
                Motif::Lanterns => string(&["◈", "◇"], Breathe),
                Motif::Stars => string(&["★", "•"], Sparkle),
            },
        }
    }
}

#[test]
fn every_holiday_has_its_own_light_string_that_fits_any_spacing() {
    use unicode_width::UnicodeWidthChar;
    let mut seen = std::collections::HashSet::new();
    for h in super::designs() {
        let garland = h.garland();
        for bulb in garland.bulbs {
            assert!((1..=3).contains(&bulb.chars().count()) && bulb.chars().all(|c| c.width() == Some(1)), "{}", h.design);
        }
        for t in 0..200 {
            for working in [false, true] {
                let level = garland.level(t % 9, t as f64 / 7., working);
                assert!((0. ..=1.).contains(&level), "{} {level}", h.design);
            }
        }
        for spacing in 3..=30 {
            for width in [1, 20, 91] {
                let mut row = vec![Cell::default(); width];
                row.iter_mut().for_each(|c| c.c = '─');
                garland.hang(&mut row, spacing, h.wire(), h.colors, |n, _| garland.level(n, 1., false));
                assert!(row.iter().all(|c| c.c != ' '));
            }
        }
        assert!(seen.insert(garland), "shared lights for {}", h.design);
    }
}
