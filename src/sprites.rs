//! Holiday flybys and visitors, drawn as two vertical pixels per terminal cell.

use crate::{
    cli::Options,
    config::Config,
    effects::mix,
    holiday::{Holiday, Motif},
    screen::*,
};
fn pixel(ch: u8) -> u32 {
    match ch {
        b'R' => 0xe8404f,
        b'r' => 0xa52a3a,
        b'W' => 0xf6f9ff,
        b'S' => 0xf3c9a5,
        b'K' => 0x23232e,
        b'Y' => 0xf2c14e,
        b'T' => 0xd9b98a,
        b'B' => 0xb07a4c,
        b'b' => 0x6e4a2e,
        b'N' => 0xff3b4d,
        b'O' => 0xff9f43,
        b'G' => 0x5fcf80,
        b'g' => 0x8fb8d8,
        b'U' => 0x4fa8e8,
        b'E' => 0x3fbf78,
        b'P' => 0xb46be0,
        _ => 0,
    }
}
fn paint(g: &mut [Vec<Cell>], x: i32, y: usize, art: &[&str], flip: bool) {
    stamp(g, x, y, art, flip, pixel)
}

// Each pair of pixel rows shares one terminal row. A dot is transparent,
// leaving black available as a custom palette colour.
fn stamp(g: &mut [Vec<Cell>], x: i32, y: usize, art: &[&str], flip: bool, color: impl Fn(u8) -> u32) {
    for (r, pair) in art.as_chunks::<2>().0.iter().enumerate() {
        let Some(row) = g.get_mut(y + r) else { break };
        for (i, (a, b)) in pair[0].bytes().zip(pair[1].bytes()).enumerate() {
            let dx = if flip { pair[0].len() - 1 - i } else { i };
            let Some(c) = row.get_mut((x + dx as i32) as usize) else {
                continue;
            };
            if !blank(c) {
                continue;
            }
            match (a, b) {
                (b'.', b'.') => (),
                (a, b'.') => put(c, '▀', color(a)),
                (b'.', b) => put(c, '▄', color(b)),
                (a, b) if a == b => put(c, '█', color(a)),
                (a, b) => {
                    put(c, '▀', color(a));
                    c.bg = rgb(color(b))
                }
            }
        }
    }
}

const SLEIGH: [&str; 14] = [
    "............RRRR..........",
    "..........WRRRRRR.........",
    "...........RRRRRRR........",
    "....Y.Y....WWWWWWW........",
    "...EEYEE...WSSSKSS........",
    ".Y.EEYEE.Y.WSSSSSR........",
    "RRREEYEEUYUWWWWWWW...YYY..",
    "rYREEYEEUYURRWWWWRR..YRRY.",
    ".rYRRRRRRRRRRWWRRRRRRYRYYY",
    "..rYYYYYYYYYYYYYYYYYYR....",
    "...rRRRRRRYRYRRRRRRRr...YY",
    "....rrrrrrrrrrrrrrrr.....Y",
    "......Y..........Y......Y.",
    "..YYYYYYYYYYYYYYYYYYYYYY..",
];
const DEER: [&str; 14] = [
    "..........b..b.b...",
    "..........bb.bbb...",
    "...........bbb.....",
    ".........TT.BBB....",
    "...........BBKB....",
    "...........BBTTTBN.",
    "..T........RRYT....",
    "...BBBBBBBBYB......",
    "YYYBTBBTBBBY.......",
    "...bBBBBBbT........",
    "..bb.b..B.BB.......",
    ".bb.b....B..BB.....",
    "b..b......BB..b....",
    "..b.........b......",
];

#[test]
fn full_team_fits_the_sprite_bounds() {
    let width = SLEIGH[0].len() + 3 * DEER[0].len();
    for art in [&SLEIGH, &DEER] {
        assert!(art.iter().all(|row| row.len() == art[0].len()));
    }
    for t in [0., 0.2] {
        let mut frame = vec![vec![Cell::default(); width]; 7];
        team(&mut frame, 0, 0, 3, t);
        assert_eq!(frame[6][2].fg, rgb(pixel(b'Y')));
        assert_eq!(frame[2][width - 2].fg, rgb(pixel(b'N')));
    }
}

fn team(g: &mut [Vec<Cell>], x: i32, y: usize, n: usize, t: f64) {
    paint(g, x, y, &SLEIGH, false);
    for k in 0..n {
        let mut deer = DEER;
        if k + 1 != n {
            deer[5] = "...........BBTTTBb.";
            deer[8] = "YYYBTBBTBBBYYYYYYYY";
        }
        if ((t * 5.5) as usize + k) % 2 == 1 {
            deer[10..].copy_from_slice(&["....bb..BB.........", "...b.b...BB........", "..b...b..b.B.......", ".b.....bb...b......"]);
        }
        paint(g, x + (SLEIGH[0].len() + k * DEER[0].len()) as i32, y, &deer, false);
    }
    trail(g, x, y, t);
}

fn trail(g: &mut [Vec<Cell>], x: i32, y: usize, t: f64) {
    for d in 1..=16 {
        for (r, row) in g[y..y + 7].iter_mut().enumerate() {
            let h = (((x - d) as f64 * 12.9898 + (y + r) as f64 * 78.233 + (t * 9.).floor() * 3.7).sin() * 43758.5453).rem_euclid(1.);
            if h < 0.2 * (1. - d as f64 / 17.)
                && let Some(c) = row.get_mut((x - d) as usize)
                && blank(c)
            {
                put(c, ['·', '.', '*'][(h * 100.) as usize % 3], mix(0xbfe3ff, 0x2c4058, d as f64 / 17.))
            }
        }
    }
}

// A–D use the four holiday colours. Lowercase marks shaded edges.
fn ink(colors: [u32; 4], key: u8) -> u32 {
    match key {
        b'A'..=b'D' => colors[(key - b'A') as usize],
        b'a'..=b'd' => mix(colors[(key - b'a') as usize], 0x101624, 0.48),
        _ => pixel(key),
    }
}

// Specific observances use single silhouettes. Related holidays and custom
// designs can still share the animated motifs below. Each pair of lines
// describes five pixel rows apiece, in the same palette as the greeting.
#[rustfmt::skip]
fn emblem(design: &str) -> Option<&'static [&'static str; 10]> {
    Some(match design {
        "new-years-eve" => &[
            "....AAAA....", "..AACWCCAA..", ".ACC.W..CCA.", ".AC..W...CA.", "AC...W....CA",
            "AC...A....CA", ".AC......CA.", ".ACC....CCA.", "..AACCCCAA..", "....AAAA....",
        ],
        "boxing-day" => &[
            "..BB.....BB..", ".B..B...B..B.", "..BBBBBBBBB..", "AAAAABBBaaaaa", "AAAAABBBaaaaa",
            ".bbbbBBBbbbb.", ".AAAABBBaaaa.", ".AAAABBBaaaa.", ".AAAABBBaaaa.", ".AAAABBBaaaa.",
        ],
        "holi" => &[
            "......DD.......", ".....DDDD......", "....DDDDDD.....", "...WWWWWWWW....", "....WWWWWW.....",
            "..AA.......BB..", ".AAAA.....BBBB.", "AAAAAA...BBBBBB", "WWWWWW...WWWWWW", ".WWWW.....WWWW.",
        ],
        "st-patricks" => &[
            ".....AA.AA.....", "....ABBAAAA....", "....ABAAAAa....", ".AA..AAAAa..AA.", "ABBAA.AAa.AABBA",
            ".AAAAAAAAAAAAA.", "ABBAAAAAAAAAAAa", ".AAAaa.A.aaaaa.", ".......AA......", "........AA.....",
        ],
        "easter" => &[
            "....WW..WW.....", "....WBW.WBW....", ".....WBWWBW....", "......WWWWWW...", "....WWWWWWKW...",
            "..WWWWWWWWWWB..", ".WWWWAWWWWWW...", "WWWWWAWWWWW....", ".WWWWWW..WWW...", "..AAAAA....AA..",
        ],
        "earth-day" => &[
            "....BBBBB....", "..BAAAABABB..", ".BAAAABBAAAB.", ".BAAABBBAAAB.", "BBBABBBBBAAAB",
            "BBBAAABBBAABB", ".BBAAAABBAAB.", ".bBBAABBBBBb.", "..bbABBBbbb..", "....bbbbb....",
        ],
        "ramadan" => &[
            ".....CCCC....", "...CCC.......", "..CCC.....B..", ".CCC.....BBB.", ".CCC....BBWBB",
            ".CCC.....BBB.", ".CCC......B..", "..CCC........", "...CCCC....C.", ".....CCCCCC..",
        ],
        "eid" => &[
            ".....BBBBB.....", "...BBB....B....", "..BBB.....B....", ".BBB.....CCC...", ".BB.....AABAA..",
            ".BB.....AABAA..", ".BBB.....CCC...", "..BBB.....B....", "...BBB.......B.", ".....BBBBBBBB..",
        ],
        "eid-al-adha" => &[
            "....WWW........", "..WWWWWWW......", ".WWWWWWWWWAAB..", ".WWWWWWWWABBAA.", "WWWWWWWWWAABKW.",
            "WWWWWWWWWBBWWWK", ".WWWWWWWWWW....", "..WWWWWWWW.....", "..a.a...a.a....", "..K.K...K.K....",
        ],
        "pride" => &[
            ".....RRRRRRR.....", "...RROOOOOOORR...", "..ROOYYYYYYYOOR..", ".ROYYGGGGGGGYYOR.", ".ROYGGUUUUUGGYOR.",
            "ROYGUUPPPPPUUGYOR", "ROYGUPP...PPUGYOR", "ROYGUP.....PUGYOR", ".WWWW.......WWWW.", "WWWWWW.....WWWWWW",
        ],
        "mid-autumn" => &[
            "....BBBBB....", "..BBBBBBBBB..", ".BBBBBBBWWBB.", ".BBBBBBWBBBb.", "BBBBBBBBBBBbb",
            "BBBWBBWBBBBbb", ".BBWWWWBBBBb.", ".BBWWWKWWBbb.", "..WWWWWWWbb..", "....bbbbb....",
        ],
        "diwali" => &[
            ".......A.......", "......AA.......", ".....ACAA......", ".....ACWA......", "......CC.......",
            "DDDDDDDDDDDDDDD", ".BBBBBBCBBBBBB.", "..BBBBCBCBBBB..", "....bbbbbbb....", ".....DDDDD.....",
        ],
        "thanksgiving" => &[
            ".......CC......", "......CC.......", "....AAcAAAA....", "..BBaABBBAaBB..", ".BBAaABBBAaABB.",
            "ABBAaABBBAaABBA", "ABBAaABBBAaABBA", ".BAAaABBBAaAAB.", "..aaaAABAaaaa..", "....aa.aaa.....",
        ],
        "hanukkah" => &[
            ".........C.........", ".C.C.C.C.B.C.C.C.C.", ".B.B.B.B.B.B.B.B.B.", ".A.A.A.A.A.A.A.A.A.", ".AAA.A.A.A.A.A.AAA.",
            "...AAA.A.A.A.AAA...", ".....AAA.A.AAA.....", ".......AAAAA.......", ".........A.........", "......BBBBBBB......",
        ],
        "good-friday" => &[
            "..WW.....W.....", "...WWW..WW.....", "...WWWWWWW.....", "....WWWWWW..WW.", ".....WWWWWWWWWD",
            "WWWWWWWWWWWW...", "..WWWWWWWWW....", "...WW.WWWW.....", ".......WW......", "........W......",
        ],
        "easter-monday" => &[
            ".....AA.....", "....AAAA....", "...AADDAA...", "..DDDDDDDD..", ".BAABBAABBA.",
            ".ABBAABBAAB.", ".CCCCCCCCCC.", ".BWWBBBBWWB.", "..BBBBBBBB..", "....bbbb....",
        ],
        "early-may" => &[
            "......C......", ".....CCC.....", "....ABWDA....", "...A.BWD.A...", "..A.B.W.D.A..",
            ".A.B..W..D.A.", "A.B...W...D.A", ".B....W....D.", "B.....W.....D", "....AAAAA....",
        ],
        "summer-bank" => &[
            "......AA......", "..A...AA...A..", "...A.AAAA.A...", "....AAAAAA....", "AA.AAAAAAAA.AA",
            "AA.AAAAAAAA.AA", "....AAAAAA....", "...A.AAAA.A...", "..A...AA...A..", "......AA......",
        ],
        "bonfire-night" => &[
            ".......B.......", "......BB.......", ".....BBA...A...", "...A.ABA..AA...", "...AAABBABBA...",
            "..AABBCCCBBAA..", "..ABBCWCCCBAA..", "...AABCBCBAA...", ".aaaaaAaaaaaaa.", "aaaaa.....aaaaa",
        ],
        "canada-day" => &[
            ".......A.......", "......AAA......", "....A.AAA.A....", ".A..AAAAAAA..A.", "AAA.AAAAAAA.AAA",
            ".AAAAAAAAAAAAA.", "...AAAAAAAAA...", "..AAAAAAAAAAA..", ".......A.......", ".......A.......",
        ],
        "independence-day" => &[
            "T..............", "TBCBCAAAAAAAAA.", "TCBCBCCCCCCCCC.", "TBCBCAAAAAAAAA.", "TCBCBCCCCCCCCC.",
            "TAAAAAAAAAAAAA.", "TCCCCCCCCCCCCC.", "TAAAAAAAAAAAAA.", "T..............", "T..............",
        ],
        "kwanzaa" => &[
            ".C.C.C.C.C.C.C.", ".A.A.A.K.B.B.B.", ".A.A.A.K.B.B.B.", ".A.A.A.K.B.B.B.", ".A.A.A.K.B.B.B.",
            ".A.A.A.K.B.B.B.", "TTTTTTTTTTTTTTT", ".....TTTTT.....", "......TTT......", "...TTTTTTTTT...",
        ],
        "birthday" => &[
            "...D..D..D...", "...B..C..A...", "...B..C..A...", "..WWWWWWWWW..", ".WWWWWWWWWWW.",
            ".WAAWWAAWAAW.", ".AAAAAAAAAAA.", ".WWWWWWWWWWW.", ".aaaaaaaaaaa.", "BBBBBBBBBBBBB",
        ],
        "anniversary" => &[
            "..AAA..AAA..........", ".AAWAAAAAAA.........", "AAWAAAAAAAAA.BB..BB.", "AAAAAAAAAAAABBBBBBBB", ".AAAAAAAAAABBBBBBBBB",
            "..AAAAAAAA..BBBBBBB.", "...AAAAAA....BBBBB..", "....AAAA......BBB...", ".....AA........B....", "....................",
        ],
        "thanksgiving-ca" => &[
            ".......C.......", "......CCC......", "....C.CCC.C....", ".B..BBBBBBB..B.", "BBB.BBBBBBB.BBB",
            ".BBBBBBBBBBBBB.", "...AAAAAAAAA...", "..AAAAAAAAAAA..", ".......A.......", ".......A.......",
        ],
        _ => return None,
    })
}

// Ten pixel rows leave two terminal rows for motion in a seven-row flight path.
fn art(motif: Motif, open: bool) -> &'static [&'static str] {
    match motif {
        Motif::Christmas => &SLEIGH,
        Motif::Fireworks => &[
            "......AA.........",
            "......AAAA.......",
            "..C...aAAAWWW....",
            ".CCC..aDDDDWBAA..",
            "CCWWB.aDDDDWBAAA.",
            ".CWWB.aDDDDWBAAAA",
            "..CC..aDDDDWBAA..",
            "......aAAAWWW....",
            "......AAAA.......",
            "......AA.........",
        ],
        Motif::Hearts if open => &[
            "WWWW...............WWWW",
            ".WWWWW...........WWWWW.",
            "..WWWWWWWWWWWWWWWWWWW..",
            "...W.WBBBBBBBBBBBW.W...",
            ".....BWBBBBBBBBBWB.....",
            ".....BBWBAABAABWBB.....",
            ".....BBBWAAAAAWBBB.....",
            ".....BBWBAAAaABWBB.....",
            ".....BWBBBAaaBBBWB.....",
            ".....WBBBBBaBBBBBW.....",
        ],
        Motif::Hearts => &[
            ".......................",
            ".......................",
            ".....WWWWWWWWWWWWW.....",
            "....WWBBBBBBBBBBBWW....",
            "..WWWBWBBBBBBBBBWBWWW..",
            ".WWWWBBWBAABAABWBBWWWW.",
            "WWWW.BBBWAAAAAWBBB.WWWW",
            "WW...BBWBAAAaABWBB...WW",
            ".....BWBBBAaaBBBWB.....",
            ".....WBBBBBaBBBBBW.....",
        ],
        Motif::Blossom if open => &[
            ".AA...........AA.",
            "ABBAA.A...A.AABBA",
            "ADDBBA.A.A.ABBDDA",
            "ABDDDDA.C.ADDDDBA",
            ".AABBBBBCBBBBBAA.",
            "...AABBaCaBBAA...",
            "..ADBBA.C.ABBDA..",
            "..ABWBA.C.ABWBA..",
            "...AAA..c..AAA...",
            "....a.......a....",
        ],
        Motif::Blossom => &[
            "....A.......A....",
            "...ABA.A.A.ABA...",
            "...ADBA.C.ABDA...",
            "....ABBBCBBBA....",
            "....ABAACAABA....",
            ".....ABaCaBA.....",
            "....ADB.C.BDA....",
            "....AWB.C.BWA....",
            ".....AA.c.AA.....",
            "......a...a......",
        ],
        Motif::Harvest => &[
            "........C.....",
            ".......CC.....",
            "......CCC.B...",
            "......BCCBB...",
            ".C..BBBBBBC.C.",
            ".CCCBBBBBBCC..",
            "..CCBBAAAC....",
            "....AAAcc.....",
            ".....c........",
            "....c.........",
        ],
        Motif::Spooky if open => &[
            "...aa...........aa...",
            "..aaa...........aaa..",
            ".aaBA..A.....A..ABaa.",
            ".aBBA..AA...AA..ABBa.",
            "aaBBBA.AAAAAAA.ABBBaa",
            "aBBBBBAACAAACAABBBBBa",
            "a..aBBBAAAAAAABBBa..a",
            "....aa..ABWBA..aa....",
            ".........AAA.........",
            "..........A..........",
        ],
        Motif::Spooky => &[
            ".....................",
            ".....................",
            ".......A.....A.......",
            ".......AA...AA.......",
            "....aa.AAAAAAA.aa....",
            "..aBBBAACAAACAABBBa..",
            ".aBBBBBAAAAAAABBBBBa.",
            ".aBaBB..ABWBA..BBaBa.",
            "aa..Ba...AAA...aB..aa",
            "a....a....A....a....a",
        ],
        Motif::Lanterns => &[
            "...CCC...",
            "..AAAAA..",
            ".ACAWACA.",
            ".ACABACA.",
            ".ACABACA.",
            ".ACABACA.",
            "..AAAAA..",
            "...CCC...",
            "....B....",
            "...BAB...",
        ],
        Motif::Stars => &[
            "......C......",
            ".....CCC.....",
            ".....CWC.....",
            "CCCCCWWCCCCCC",
            ".CCCWCCCCCCc.",
            "..CCCCCCCCc..",
            "...CCCCCCc...",
            "...CCcccCc...",
            "..CCc...CCc..",
            "..Cc.....Cc..",
        ],
    }
}

fn spark(g: &mut [Vec<Cell>], x: i32, y: usize, ch: char, color: u32) {
    if let Some(cell) = g.get_mut(y).and_then(|row| row.get_mut(x as usize))
        && blank(cell)
    {
        put(cell, ch, color)
    }
}

struct Flight {
    shape: &'static [&'static str],
    motion: Option<Motif>,
    width: usize,
    extra: usize,
}

impl Flight {
    fn new(holiday: &Holiday, columns: usize, t: f64) -> Self {
        if let Some(shape) = emblem(holiday.design) {
            return Self { shape, motion: None, width: shape[0].len(), extra: 0 };
        }
        let shape = art(holiday.motif, ((t * 5.) as usize).is_multiple_of(2));
        let width = shape[0].len();
        let (stride, max) = match holiday.motif {
            Motif::Christmas => (DEER[0].len(), 3),
            Motif::Lanterns => (12, 2),
            _ => (1, 0),
        };
        let extra = (columns.saturating_sub(width) / stride).min(max);
        Self { shape, motion: Some(holiday.motif), width: width + extra * stride, extra }
    }

    fn has_trail(&self) -> bool {
        matches!(self.motion, Some(Motif::Stars | Motif::Fireworks))
    }
}

/// Place one emblem above the logo, without the flyby's motion or trail.
/// The wing tips on the widest motifs tuck into a 19-column footprint.
pub fn badge(g: &mut [Vec<Cell>], center: usize, y: usize, holiday: &Holiday) {
    if holiday.motif == Motif::Christmas || g.len().saturating_sub(y) < 5 {
        return;
    }
    // The rocket needs its moving trail. Use the same gold crown as
    // Claude's header for the stationary New Year mark.
    #[rustfmt::skip]
    const CROWN: [&str; 10] = [
        ".........W.........",
        ".........A.........",
        ".W......AAA......W.",
        ".AA....AAAAA....AA.",
        "..AA..AAAWAAA..AA..",
        "..AAAAAABWBAAAAAA..",
        "..AAAACABBBACAAAA..",
        "...AAAAAABAAAAAA...",
        "...aaaaaaaaaaaaa...",
        "...AAAAAAAAAAAAA...",
    ];
    let shape = if holiday.design == "new-year" { &CROWN } else { Flight::new(holiday, 19, 0.).shape };
    let width = shape[0].len().min(19);
    let Some(left) = center.checked_sub(width / 2) else { return };
    if g[y..y + 5].iter().any(|row| row.len() < left + width) {
        return;
    }
    let inset = (shape[0].len() - width) / 2;
    let art: [&str; 10] = std::array::from_fn(|i| &shape[i][inset..inset + width]);
    stamp(g, left as i32, y, &art, false, |key| ink(holiday.colors, key));
}

pub fn preview(g: &mut [Vec<Cell>], holiday: &Holiday, t: f64) {
    if g.len() < 8 {
        return;
    }
    let flight = Flight::new(holiday, g[0].len(), t);
    let space = g[0].len().saturating_sub(flight.width);
    let tail = if flight.has_trail() { 16.min(space) } else { 0 };
    flyby(g, ((space + tail) / 2) as i32, 1, holiday, flight, t);
}

fn flyby(g: &mut [Vec<Cell>], x: i32, y: usize, holiday: &Holiday, flight: Flight, t: f64) {
    if flight.motion == Some(Motif::Christmas) {
        return team(g, x, y, flight.extra, t);
    }
    let mut colors = holiday.colors;
    let bob = |x: i32| y + (1. + (x as f64 / 6.).sin()).round() as usize;
    for n in 0..=flight.extra {
        let col = x + n as i32 * 12;
        let flip = flight.motion == Some(Motif::Harvest) && ((t * 2.) as usize).is_multiple_of(2);
        stamp(g, col, bob(col), flight.shape, flip, |p| ink(colors, p));
        colors.rotate_left(1);
    }
    match flight.motion {
        Some(Motif::Fireworks) => {
            // Anchor each burst to the column the rocket has just passed.
            let phase = x.rem_euclid(20) as f64 / 20.;
            let center = x.div_euclid(20) * 20 - 4;
            let radius = 6. * (1. - (1. - phase).powi(2));
            for i in 0..12 {
                let angle = i as f64 * std::f64::consts::TAU / 12.;
                let dx = (radius * angle.cos()).round() as i32;
                let dy = (3. + radius * 0.5 * angle.sin()).round() as usize;
                let color = mix(colors[i % 4], 0x101624, phase * phase);
                spark(g, center + dx, y + dy, holiday.glyphs[2 - (phase * 3.) as usize], color);
            }
        }
        Some(Motif::Stars) => {
            for d in 0..20 {
                let col = x + 3 - d;
                let row = bob(col);
                for (i, color) in colors[..3].iter().enumerate() {
                    spark(g, col, row + i + 1, ['━', '─', '·', '.'][d as usize / 5], mix(*color, 0x101624, d as f64 / 22.));
                }
            }
        }
        _ => (),
    }
}

#[test]
fn themed_flights_respect_text_and_seven_row_path() {
    use Motif::*;
    let mut frame = vec![vec![Cell::default(); 65]; 9];
    for motif in [Fireworks, Hearts, Blossom, Harvest, Spooky, Lanterns, Stars] {
        let holiday = Holiday { motif, glyphs: motif.glyphs(), ..Holiday::default() };
        for open in [true, false] {
            let shape = art(motif, open);
            assert_eq!(shape.len(), 10);
            assert!(shape.iter().all(|r| r.len() == shape[0].len() && r.bytes().all(|b| b".ABCDabcdW".contains(&b))));
        }
        for x in -34..85 {
            for row in &mut frame {
                row.fill(Cell::default());
                row[30].c = 'x';
            }
            let t = (x + 34) as f64 / 13.;
            let flight = Flight::new(&holiday, frame[0].len(), t);
            flyby(&mut frame, x, 1, &holiday, flight, t);
            assert!(frame.iter().all(|row| row[30].c == 'x'));
            for row in [&frame[0], &frame[8]] {
                assert!(row.iter().all(|c| blank(c) || c.c == 'x'));
            }
            if x == 23 {
                assert!(frame.iter().flatten().any(|cell| "▄▀█".contains(cell.c)), "{motif:?}");
            }
        }
    }
}

#[test]
fn holiday_emblems_and_visitors_fit_their_routes() {
    let mut seen = std::collections::HashSet::new();
    for design in [
        "new-years-eve",
        "boxing-day",
        "holi",
        "st-patricks",
        "easter",
        "earth-day",
        "ramadan",
        "eid",
        "eid-al-adha",
        "pride",
        "mid-autumn",
        "diwali",
        "thanksgiving",
        "hanukkah",
        "good-friday",
        "easter-monday",
        "early-may",
        "summer-bank",
        "bonfire-night",
        "canada-day",
        "independence-day",
        "kwanzaa",
        "birthday",
        "anniversary",
        "thanksgiving-ca",
    ] {
        let holiday = Holiday { design, ..Holiday::default() };
        let shape = emblem(design).unwrap();
        assert!(seen.insert(shape), "duplicate artwork for {design}");
        assert!(shape.iter().all(|r| r.len() == shape[0].len() && r.is_ascii()), "{design}");
        for x in [-5, 2, 21] {
            let mut frame = vec![vec![Cell::default(); 24]; 9];
            frame[4][10].c = 'x';
            let flight = Flight::new(&holiday, 24, 0.);
            assert_eq!(flight.width, shape[0].len());
            assert!(!flight.has_trail());
            flyby(&mut frame, x, 1, &holiday, flight, 0.);
            assert!(frame[0].iter().chain(&frame[8]).all(blank), "{design}");
            assert_eq!(frame[4][10].c, 'x');
        }
    }
    for design in [
        "easter",
        "easter-monday",
        "mid-autumn",
        "valentines",
        "anniversary",
        "good-friday",
        "early-may",
        "spring-bank",
        "summer-bank",
        "earth-day",
        "st-patricks",
        "holi",
        "ramadan",
        "eid",
        "eid-al-adha",
        "diwali",
        "bonfire-night",
        "hanukkah",
        "lunar-new-year",
        "thanksgiving",
        "thanksgiving-ca",
        "canada-day",
        "birthday",
        "new-year",
        "new-years-eve",
        "independence-day",
        "halloween",
        "kwanzaa",
        "pride",
        "boxing-day",
    ] {
        for step in [true, false] {
            let art = visitor(design, step, false);
            assert!(art.iter().all(|row| row.is_ascii() && row.len() == 11), "{design}");
            assert_ne!(art, visitor("custom", step, false), "{design}");
        }
    }
    // Santa is the only visitor and the sleigh the only flyby with two dates.
    let mut guests = std::collections::HashSet::new();
    let mut flights = std::collections::HashSet::new();
    for h in crate::holiday::designs().filter(|h| h.motif != Motif::Christmas) {
        assert!(guests.insert(visitor(h.design, true, false)), "shared visitor for {}", h.design);
        assert!(flights.insert(Flight::new(&h, 80, 0.).shape), "shared flyby for {}", h.design);
    }
}

#[test]
fn badges_have_a_fixed_footprint_and_require_headroom() {
    for holiday in crate::holiday::designs().filter(|h| h.motif != Motif::Christmas) {
        let design = holiday.design;
        let mut frame = vec![vec![Cell::default(); 21]; 7];
        badge(&mut frame, 10, 3, &holiday);
        badge(&mut frame, 1, 1, &holiday);
        assert!(frame.iter().flatten().all(blank));
        badge(&mut frame, 10, 1, &holiday);
        assert!(frame.iter().flatten().any(|cell| !blank(cell)), "{design}");
        assert!(frame.iter().all(|row| blank(&row[0]) && blank(&row[20])));
        assert!(frame[0].iter().chain(&frame[6]).all(blank));
    }
}

#[test]
fn cat_uses_the_selected_spark_and_leaves_when_text_arrives() {
    let mut frame = vec![vec![Cell::default(); 80]; 20];
    let holiday = Holiday { glyphs: ['.', '*', '~'], ..Holiday::default() };
    let mut visit = Visit::start(&frame, 0).unwrap();
    visit.age = visit.table as f64 / 16. + 0.5;
    assert!(visit.guest(&mut frame, &holiday));
    assert!(frame.iter().flatten().any(|c| c.c == '~'));
    for row in &mut frame {
        row.fill(Cell::default());
        row[1].c = 'x';
    }
    assert!(!visit.guest(&mut frame, &holiday));
    assert!(Visit::start(&frame, 0).is_none());
    assert!(frame.iter().flatten().all(|c| blank(c) || c.c == 'x'));
}

// A visitor always occupies the same eleven-column path. Its two poses
// share a baseline so the turn and return journey use the same clearance.
fn visitor(design: &str, step: bool, swat: bool) -> [&'static str; 6] {
    match design {
        // Rooster
        "new-year" => {
            [".......R...", "A......RR..", "AA...WWWKO.", "AAWWWWWWR..", ".WWWWWWW...", if step { "...O.O....." } else { "..O...O...." }]
        }
        // Night owl
        "new-years-eve" => {
            ["..A...A....", "..AAAAA....", "..WKAKW....", "..AAOAA....", ".BAAAAAB...", if step { "...O.O....." } else { "..O...O...." }]
        }
        // Robin
        "boxing-day" => {
            ["...TTT.....", "..TTTKTO...", ".TTRRRR....", "TTTRRRR....", "T..RRR.....", if step { "...O.O....." } else { "..O...O...." }]
        }
        // Teddy bear with a heart
        "valentines" => {
            ["..T...T....", "..TTTTT....", "..TKTKT.A.A", "..TTWTT.AAA", ".TTTTTTT.A.", if step { "..TT.TT...." } else { ".TT...TT..." }]
        }
        // Pair of lovebirds
        "anniversary" => {
            ["...........", "..AA...BB..", ".AAKA.BKBB.", "AAAAA.BBBBB", ".AAA...BBB.", if step { "..Y.....Y.." } else { ".Y.......Y." }]
        }
        // Elephant
        "holi" => {
            ["...AAAA....", "..AAAAABBB.", ".AAAAABBBKB", ".AAAAAABB.B", ".AAAAAA...B", if step { ".AA..AA..B." } else { "..AA.AA..B." }]
        }
        // Leprechaun
        "st-patricks" => {
            ["...AAAA....", "...BCCB....", "..AAAAAA...", "...SKSK....", "...OOOO....", if step { "...A..A...." } else { "..A....A..." }]
        }
        // Chick
        "easter-monday" => {
            ["...YYY.....", "..YYYYY....", "..YYYKYO...", ".YYYYYY....", "..YYYY.....", if step { "...O.O....." } else { "..O..O....." }]
        }
        // Turtle
        "earth-day" => {
            ["...........", "...AAAA....", "..AbAAbA.G.", ".AAAbbAAGKG", ".GGGGGGGGG.", if step { "..G....G..." } else { "...G..G...." }]
        }
        // Camel
        "ramadan" => {
            ["....TT...TT", "...TTTT.TKT", "..TTTTTTT..", ".TTTTTTTT..", ".TT...TT...", if step { ".T.....T..." } else { "..T...T...." }]
        }
        // Teapot
        "eid" => {
            ["....C......", "...BBB....B", ".BBBBBBB.B.", "B.BBBBBBBB.", "B.BBBBBBB..", if step { ".B.C...C..." } else { ".B..C.C...." }]
        }
        // Sheep
        "eid-al-adha" => {
            ["...WWWW....", ".WWWWWWWTT.", "WWWWWWWTTKT", "WWWWWWWWTT.", ".WWWWWWW...", if step { "..T...T...." } else { "...T.T....." }]
        }
        // Rabbit pounding rice
        "mid-autumn" => {
            ["..W.W......", "..W.W...C..", "..WWWW..C..", "..WWKW.BBB.", "..WWWWWBBB.", if step { "..WW.W.BBB." } else { "..W.WW.BBB." }]
        }
        // Snail
        "early-may" => {
            [".......Y.Y.", "..AAAA.S.S.", ".ABBBBASKS.", ".ABAABASSS.", ".ABBBBASSS.", if step { "SSSSSSSSSS." } else { ".SSSSSSSSSS" }]
        }
        // Crab
        "summer-bank" => {
            ["R.R.....R.R", "RR.......RR", ".R.KRRRK.R.", "..RRRRRRR..", "..RRRRRRR..", if step { ".R.R...R.R." } else { "..R.R.R.R.." }]
        }
        // Hedgehog
        "bonfire-night" => {
            ["...........", "..BbBbB....", ".BbBbBbT...", "BbBbBbTKT..", ".BbBbBTTTb.", if step { "..T...T...." } else { "...T.T....." }]
        }
        // Goose
        "thanksgiving-ca" => {
            [".......gg..", ".......gWgO", ".......g...", ".BBBBBgg...", "BBBBBBB....", if step { "...O.O....." } else { "..O...O...." }]
        }
        // Eagle
        "independence-day" => {
            [".......WWW.", "......WWKWO", "TTT..TWWW..", ".TTTTTTT...", "..TTTTT....", if step { "....O.O...." } else { "...O...O..." }]
        }
        "easter" => {
            [".....W..W..", ".....WB.WB.", "....WWWWWW.", "..WWWWWKWWB", "WWWWAWWWW..", if step { "..AAA...WW." } else { "..AAAAWWW.." }]
        }
        "good-friday" => [
            if step { "..WW......." } else { "..........." },
            if step { "...WWW.WWW." } else { ".......WWW." },
            "....WWWWKWO",
            "WWWWWWWWW..",
            "..WWWWWW...",
            "....Y.Y....",
        ],
        "spring-bank" => {
            [if step { "..WW.WW...." } else { "..........." }, "..WWWWW....", ".YYKYYKKK..", "KYYKYYKYKY.", ".YYKYYKKK..", "..K..K....."]
        }
        "diwali" => [
            if step { "..CC.WW...." } else { "..........." },
            if step { "...CC.WW..." } else { "..CC.WW...." },
            "..CCCCCBAA.",
            ".CWWCCCBAKA",
            ".CWWCCCBBA.",
            if step { "..CC..B...." } else { "..CC...B..." },
        ],
        "hanukkah" => [
            ".....B.....",
            if step { "..AAAAAAA.." } else { "...AAAAA..." },
            if step { "..ABABABA.." } else { "...ABABA..." },
            if step { "..ABBBBBA.." } else { "...ABBBA..." },
            "...AAAAA...",
            ".....A.....",
        ],
        "lunar-new-year" => [
            if step { "A....BBB..." } else { ".....BBB..." },
            "AA.AAAAAAA.",
            ".AAABAAKAAA",
            ".AAABAAAAAB",
            "AA.AAAAAAA.",
            if step { "A....BBB..." } else { ".....BBB..." },
        ],
        "thanksgiving" => {
            ["CACAC....A.", ".ACAC...AKB", "CAAAATTTAR.", ".ATTTTTTT..", "..TTTTTT...", if step { "...Y.Y....." } else { "....Y.Y...." }]
        }
        "canada-day" => {
            [".....TT....", "...TTTTTT..", "..TTTTTTKT.", "..TTTTTTTWW", "bbTTTTTTT..", if step { "...b..b...." } else { "..b....b..." }]
        }
        "birthday" => {
            ["......D....", ".....AAA...", "..AABBBBW..", "..ABWWWWKW.", "W.WWWWWWWWB", if step { ".W..A..A..." } else { "W..A....A.." }]
        }
        "halloween" => {
            ["...A....A..", "...AAAAAA..", "...KCKKCK..", "..BKKKKKKB.", "..BKKAAKKB.", if step { "...A.A....." } else { "....A.A...." }]
        }
        "kwanzaa" => {
            [".....C.....", "....CCC....", "....CCC.B..", "..B.CCCBB..", "..BBCCBB...", if step { "...BBBB...." } else { "....BBB...." }]
        }
        "pride" => [
            if step { "RR....R...R" } else { "......R...R" },
            if step { ".O....OOOOO" } else { "OO....OOOOO" },
            ".YYYYYYKYKY",
            "..GGGGGGWG.",
            "..UUUUUUU..",
            if step { "...P..P...." } else { "..P....P..." },
        ],
        _ => [
            if step { "AA....A...A" } else { "......A...A" },
            if step { ".A....AAAAA" } else { "AA....AAAAA" },
            ".AAAAAAKAKA",
            "..AABAAAWA.",
            if swat { "..AAAAAA.AA" } else { "..AAAAAAA.." },
            if step { "...a..a...." } else { "..a....a..." },
        ],
    }
}

struct Visit {
    table: usize,
    y: usize,
    age: f64,
    gift: usize,
    kind: usize,
}

impl Visit {
    fn clear(g: &[Vec<Cell>], x: usize, y: usize) -> bool {
        y + 3 <= g.len() && g[y..y + 3].iter().all(|r| r.get(..x + 18).is_some_and(|path| path.iter().all(blank)))
    }

    fn start(g: &[Vec<Cell>], kind: usize) -> Option<Self> {
        let w = g[0].len();
        if w < 60 {
            return None;
        }
        // Every route starts at the left edge. Measure its usable width once
        // instead of allocating and shuffling every possible stopping point.
        for y in (g.len().saturating_sub(13).max(1)..=g.len().saturating_sub(6)).rev() {
            let free = g[y..y + 3].iter().fold(w, |n, row| row[..n].iter().take_while(|cell| blank(cell)).count());
            if free >= 32 {
                let table = fastrand::usize(14..=free - 18);
                return Some(Self { table, y, age: 0., kind, gift: fastrand::usize(..4) });
            }
        }
        None
    }

    fn guest(&self, g: &mut [Vec<Cell>], holiday: &Holiday) -> bool {
        let t = self.age;
        let arrive = self.table as f64 / 16.;
        let leave = arrive + 2.4;
        if t > leave + arrive || !Self::clear(g, self.table, self.y) {
            return false;
        }
        let walk = t.min(arrive).min(leave + arrive - t);
        let x = (walk * 16.).round() as i32 - 11;
        let pause = (arrive..leave).contains(&t);
        let step = ((t * 6.) as usize).is_multiple_of(2);
        let art = visitor(holiday.design, step, pause && t < arrive + 0.7);
        stamp(g, x, self.y, &art, t >= leave, |key| ink(holiday.colors, key));
        if pause {
            let rise = ((t - arrive) * 2.) as usize;
            spark(g, x + 12 + rise as i32, self.y + 2 - rise.min(3), holiday.glyphs[2], holiday.colors[self.gift]);
        }
        true
    }

    fn draw(&self, g: &mut [Vec<Cell>]) -> bool {
        let t = self.age;
        let x = self.table as i32;
        let y = self.y;
        let arrive = (x - 1) as f64 / 12. + 0.8;
        let steps: usize = if self.kind == 2 { 2 } else { 3 };
        let done = arrive + steps as f64 * 1.2;
        let leave = done + 2.8;
        if t > leave + arrive + 2. || !Self::clear(g, self.table, y) {
            return false;
        }
        let left = steps.saturating_sub(((t - arrive) / 1.2) as usize);
        if t > 0.4 {
            let art = match self.kind {
                0 => [
                    [".........", "TK.......", "TK.TK....", "TK.TK.TK."][left],
                    [".........", "TT.......", "TT.TT....", "TT.TT.TT."][left],
                    "WWWWWWWWW",
                    ".WWWWWWW.",
                ],
                1 => [
                    "g...g",
                    if left >= 3 { "gWWWg" } else { "g...g" },
                    if left >= 2 { "gWWWg" } else { "g...g" },
                    if left >= 1 { ".WWW." } else { ".ggg." },
                ],
                2 => [".......", ".......", [".......", "GOOO...", "GOOOOOO"][left], [".......", ".O.....", ".OOOO.."][left]],
                _ => [
                    if left > 0 { ".W..W." } else { "......" },
                    if left >= 2 { "WbbbWW" } else { "W...WW" },
                    if left >= 1 { "WbbbW." } else { "W...W." },
                    ".WWW..",
                ],
            };
            paint(g, x, y, &art, false);
            if t >= done + 0.4 {
                let ribbon = ["RRYRR", "UUYUU", "EEYEE", "PPYPP"][self.gift];
                paint(g, x + art[0].len() as i32 + 1, y, &[".Y.Y.", ribbon, ribbon, ribbon], false);
                if t < leave {
                    let msg = ["Mmm, cookies!", "Ahh, milk!", "For Rudolph!", "Ahh, cocoa!"][self.kind];
                    for (c, ch) in g[y - 1][self.table - 8..].iter_mut().zip(msg.chars()) {
                        if blank(c) {
                            put(c, ch, 0xf6f9ff);
                            c.flags.insert(Flags::BOLD)
                        }
                    }
                }
            }
        }
        let eating = t >= arrive && t < done;
        let dx = if t >= leave { x - 7 - ((t - leave) * 12.).round() as i32 } else { (x - 7).min(-6 + ((t - 0.4) * 12.).round() as i32) };
        let legs = if (t < arrive || t >= leave) && (t * 6.) as usize % 2 == 1 { "..KK.." } else { ".K..K." };
        let face = if eating && (t * 5.) as usize % 2 == 1 { ".WSKW." } else { ".WSSW." };
        paint(g, dx, y, &["..RRW.", ".RRRR.", face, ".WWWW.", if eating { "RRRRRR" } else { ".RRRR." }, legs], t >= leave);
        true
    }
}

struct Gift {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    color: u32,
}

pub struct Sprites {
    pub flight: f64,
    pub visit: f64,
    fly: Option<(f64, usize)>,
    guest: Option<Visit>,
    last: usize,
    gifts: Vec<Gift>,
    drop: f64,
    ended: f64,
}

impl Sprites {
    pub fn new(c: &Config, p: &Options) -> Self {
        Self {
            flight: if p.sleigh { 1.5 } else { c.flyby.gap() },
            visit: if p.santa { 1.5 } else { c.visit.gap() },
            fly: None,
            guest: None,
            last: 4,
            gifts: vec![],
            drop: 0.,
            ended: 0.,
        }
    }

    pub fn resize(&mut self) {
        self.fly = None;
        self.guest = None;
        self.gifts.clear()
    }

    pub fn celebrate(&mut self, t: f64) {
        if t > self.ended + 60. && fastrand::f64() < 0.3 {
            self.flight = t
        }
    }

    pub fn draw(&mut self, g: &mut Grid, floor: usize, c: &Config, t: f64, dt: f64) {
        let g = &mut g[..floor];
        let Some(first) = g.first() else { return };
        let w = first.len();
        let motif = c.holiday.motif;
        if !c.flyby.enabled {
            self.fly = None;
            self.gifts.clear()
        } else if t >= self.flight || self.fly.is_some() {
            let free =
                |y: usize| y + 7 <= floor && g[y..y + 7].iter().flatten().filter(|c| !blank(c)).take(w * 7 / 25 + 1).count() <= w * 7 / 25;
            let y = self
                .fly
                .map(|f| f.1)
                .filter(|&y| free(y))
                .or_else(|| {
                    // Prefer clear sky with a row of breathing room above and below.
                    g.windows(9).position(|rows| rows.iter().flatten().all(blank)).map(|i| i + 1)
                })
                .or_else(|| (1..floor).find(|&y| free(y)));
            if let Some(y) = y.filter(|_| w >= 42) {
                let flight = Flight::new(&c.holiday, w, t);
                let x = self.fly.map_or_else(
                    || {
                        self.drop = t + 1.;
                        -(flight.width as f64)
                    },
                    |f| f.0 + dt * 13.,
                );
                let tail = if flight.has_trail() { 20. } else { 2. };
                if x > w as f64 + tail {
                    self.fly = None;
                    self.ended = t;
                    self.flight = t + c.flyby.gap()
                } else {
                    self.fly = Some((x, y));
                    flyby(g, x.round() as i32, y, &c.holiday, flight, t);
                    if c.flyby.items && t >= self.drop && x < w as f64 && self.gifts.len() < 8 {
                        self.drop = t + 0.9 + fastrand::f64() * 1.2;
                        self.gifts.push(Gift {
                            x: x + 6. + fastrand::f64() * 8.,
                            y: (y + 7) as f64,
                            vx: -2.5 - fastrand::f64() * 2.,
                            vy: 3. + fastrand::f64() * 1.5,
                            color: c.holiday.colors[fastrand::usize(..4)],
                        })
                    }
                }
            } else {
                self.fly = None;
                self.flight = t + 20.
            }
        }
        self.gifts.retain_mut(|item| {
            item.x += item.vx * dt;
            item.y += item.vy * dt;
            let x = item.x.round() as usize;
            let y = item.y as usize;
            if item.x < 0. || x >= w || y >= floor || !blank(&g[y][x]) {
                return false;
            }
            let ch = if motif == Motif::Christmas { '▣' } else { c.holiday.glyphs[2] };
            put(&mut g[y][x], ch, item.color);
            true
        });
        if !c.visit.enabled {
            self.guest = None;
            return;
        }
        if self.guest.is_none() && t >= self.visit {
            let kind = if self.last == 4 { fastrand::usize(..4) } else { (self.last + fastrand::usize(1..4)) % 4 };
            self.guest = Visit::start(g, kind);
            if self.guest.is_some() { self.last = kind } else { self.visit = t + 25. }
        }
        if let Some(v) = &mut self.guest {
            v.age += dt;
            let visible = if motif == Motif::Christmas { v.draw(g) } else { v.guest(g, &c.holiday) };
            if !visible {
                self.guest = None;
                self.visit = t + c.visit.gap()
            }
        }
    }
}
