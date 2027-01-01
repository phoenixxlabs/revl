//! Dress Claude's header mascot in a costume for the day.
//!
//! The mascot is nine columns of block glyphs. Splitting each cell into quarters
//! gives an 18-pixel-wide canvas. The head keeps Claude's own colour and shape.
//! Clothes only recolour pixels Claude already fills, so its outline never changes.
//! Hats use the empty row above it.

use super::Holiday;
use crate::screen::{Cell, Grid, blank, put, rgb};

const CLAUDE: u32 = 0xd77757;
const HEAD: &str = "▐▛███▛█";
const BODY: &str = "▝▜██████▀";
const FEET: &str = " ▝▝   ▝▝ ";

/// Quarter-block glyphs by mask: 1 upper left, 2 upper right, 4 lower left, 8 lower right.
const BLOCKS: [char; 16] = [' ', '▘', '▝', '▀', '▖', '▌', '▞', '▛', '▗', '▚', '▐', '▜', '▄', '▙', '▟', '█'];

fn matches(row: &[Cell], pattern: &str) -> bool {
    row.iter().map(|cell| cell.c).eq(pattern.chars())
}

/// x is the body's left edge. Require a full pair of matching rows, not
/// individual block characters in a chart or a user's code.
pub fn dress(g: &mut Grid, x: usize, y: usize, holiday: &Holiday) -> bool {
    if y == 0 || x + 9 > g[y].len() {
        return false;
    }
    let head = &g[y - 1][x + 1..x + 8];
    let body = &g[y][x..x + 9];
    if !(matches(head, HEAD) && matches(body, BODY) || matches(head, "▐▛███▜▌") && matches(body, "▝▜█████▛▘"))
    {
        return false;
    }
    let [_, _, top, hem, boots] = costume(holiday);
    for cell in &mut g[y - 1][x + 1..x + 8] {
        cell.fg = rgb(CLAUDE);
    }
    for (cell, pixels) in g[y][x..x + 9].iter_mut().zip(quarters(top, hem)) {
        clothe(cell, pixels, holiday);
    }
    if let Some(row) = g.get_mut(y + 1) {
        let feet = &mut row[x..x + 9];
        if matches(feet, FEET) || matches(feet, "  ▘▘ ▝▝  ") {
            for cell in feet.iter_mut().filter(|cell| cell.c != ' ') {
                cell.fg = rgb(ink(boots.as_bytes()[0], holiday));
            }
        }
    }
    if y >= 2 && g[y - 2][x..x + 9].iter().all(blank) {
        hat(&mut g[y - 2][x..x + 9], holiday, 0);
        return true;
    }
    false
}

/// Two pixel rows of hat, two of clothes, then the boots. Claude's head spans
/// pixels 3 to 15 and its arms 1 to 17. A cell can show two colours, or one
/// colour over the terminal background.
fn costume(h: &Holiday) -> [&'static str; 5] {
    match h.design {
        "new-year" => ["......vvvvvv......", "....yyyyyyyyyy....", ".KKKKKKKrrKKKKKKKK", "...KKKKKwwKKKKKK..", "K"],
        "new-years-eve" => ["........cc........", "......PPPPPP......", ".vvvvvvvvvvvvvvvvv", "...vyyyyyyyyyyyv..", "y"],
        "christmas" => ["......rrrrrrrrww..", "...wwwwwwwwwwwww..", ".rrrrrrrrrrrrrrrrr", "...rKKKKyyKKKKKr..", "K"],
        "christmas-eve" => ["....yybbbbbb......", "...wwwwwwwwwwwww..", ".bbbbbbbwwbbbbbbbb", "...bbbbbwwbbbbbb..", "w"],
        "boxing-day" => ["......rr..rr......", "........rr........", ".bbbbbbbrrbbbbbbbb", "...brrrrrrrrrrrb..", "o"],
        "lunar-new-year" => ["......rrrrrr......", "....yyyyyyyyyy....", ".rrrrrrryyrrrrrrrr", "...ryyyyyyyyyyyr..", "K"],
        "valentines" => [".......PP.PP......", "........PPP.......", ".ppppppppppppppppp", "...pppppPPpppppp..", "P"],
        "holi" => ["......cc....vv....", "....PPccyyyyvvPP..", ".wwwPPwwccwwyywwvv", "...wwwvvwwPPwwcc..", "o"],
        "st-patricks" => ["......gggggg......", "....GGGGyyGGGG....", ".ggggggggggggggggg", "...gGGGGyyGGGGGg..", "K"],
        "easter" => ["....wp......pw....", "....wp......pw....", ".vvvvvvvwwvvvvvvvv", "...vvvvvwwvvvvvv..", "w"],
        "easter-monday" => ["......yyyyyy......", "...ppppppppppppp..", ".ccccccccccccccccc", "...cyyyyyyyyyyyc..", "p"],
        "earth-day" => ["....gggg..gggg....", "........gg........", ".bbbggbbbbggggbbbb", "...bbbggggbbbbgg..", "g"],
        "ramadan" => ["......tttttt......", "....tttttttttt....", ".tttttttyytttttttt", "...tttttyytttttt..", "N"],
        "eid" => ["......wwwwww......", "....yyyyyyyyyy....", ".wwwwwwwyywwwwwwww", "...wwwwwyywwwwww..", "n"],
        "eid-al-adha" => ["......gggggg......", "....wwwwwwwwww....", ".ggggwwwwwwwwwwggg", "...ggwwwwwwwwwwg..", "n"],
        "pride" => ["....rraayyggbbvv..", "....rraayyggbbvv..", ".wwwrraayyggbbvvww", "...wrraayyggbbvv..", "w"],
        "mid-autumn" => ["......rrrrrr......", "......yyyyyy......", ".BBBBBBByyBBBBBBBB", "...ByyyyyyyyyyyB..", "y"],
        "halloween" => ["........VVVV......", "..VVVVVVaaVVVVVV..", ".VVVVVVVVVVVVVVVVV", "...VllllaalllllV..", "l"],
        "diwali" => ["......PPPPPP......", "....PPPPyyPPPP....", ".PPPPPPPyyPPPPPPPP", "...PyyyyyyyyyyyP..", "y"],
        "thanksgiving" => ["......nnnnnn......", "..nnnnnnyynnnnnn..", ".nnnnnwwwwwwnnnnnn", "...nnnnnnnnnnnnn..", "K"],
        "thanksgiving-ca" => ["....rr..yy..aa....", "....nnnnnnnnnn....", ".rrrRRrrRRrrRRrrrr", "...rrrRRrrRRrrRR..", "n"],
        "hanukkah" => ["..................", "......bbbbbb......", ".bwwwwwwwwwwwwwwbb", "...wbbbbbbbbbbbw..", "b"],
        "good-friday" => ["..................", "..................", ".VVVVVVVwwVVVVVVVV", "...VVVVVwwVVVVVV..", "o"],
        "early-may" => ["......yy..yy......", "....ggPPggPPgg....", ".wwwwwwwwwwwwwwwww", "...wgggggggggggw..", "o"],
        "spring-bank" => ["......llllll......", "...lllllllllllll..", ".wwwbbwwwwwwbbwwww", "...wbbbbbbbbbbbb..", "n"],
        "summer-bank" => ["......NNNNNN......", "..NNNNrrrrrrNNNN..", ".cccPPccyyccPPcccc", "...cccyyccPPccyy..", "o"],
        "bonfire-night" => ["........ww........", "....bbbbbbbbbb....", ".BBBrrrrrrrrrrBBBB", "...BBBrrBBBBBBBB..", "K"],
        "canada-day" => ["........rr........", "....wwrrrrrrww....", ".rrrrrwwwwwwrrrrrr", "...rrwwwwwwwwrrr..", "r"],
        "independence-day" => ["......rrwwrr......", "....BBBBBBBBBB....", ".BBBBBBBwwBBBBBBBB", "...BBBBBrrBBBBBB..", "r"],
        "kwanzaa" => ["......rrKKgg......", "....yyyyyyyyyy....", ".rrryyggKKggyyrrrr", "...rrryyggyyrrrr..", "K"],
        "birthday" => ["........yy........", "......PPccPP......", ".ppppppppppppppppp", "...pwwwwwwwwwwwp..", "c"],
        "anniversary" => ["....yy..yy..yy....", "....yyyyyyyyyy....", ".RRRRRRRwwRRRRRRRR", "...RRRRRwwRRRRRR..", "y"],
        "celebrate" => ["......bbbbbb......", "......bbbbbbbbbb..", ".ooooooooooooooooo", "...ooooooooooooo..", "o"],
        // Personal events wear a party hat and jumper in their own colours.
        _ => ["........22........", "......000000......", ".00000001100000000", "...0111111111110..", "1"],
    }
}

fn ink(key: u8, h: &Holiday) -> u32 {
    match key {
        b'0'..=b'3' => h.colors[usize::from(key - b'0')],
        b'o' => CLAUDE,
        b'r' => 0xd7263d,
        b'R' => 0x96203a,
        b'w' => 0xf5f9ff,
        b'K' => 0x4a4f66,
        b'g' => 0x3cb56c,
        b'G' => 0x1f7a48,
        b'l' => 0xa4dd5b,
        b't' => 0x2aa99b,
        b'c' => 0x5fd3e6,
        b'b' => 0x4a8cf0,
        b'B' => 0x31509c,
        b'v' => 0xa184ff,
        b'V' => 0x7a4fcf,
        b'p' => 0xffa3c7,
        b'P' => 0xf0468c,
        b'y' => 0xffcc55,
        b'a' => 0xff9a2e,
        b'n' => 0x8a5a3a,
        b'N' => 0xe3bf86,
        _ => unreachable!("costume colour {}", char::from(key)),
    }
}

fn quarters(upper: &'static str, lower: &'static str) -> impl Iterator<Item = [u8; 4]> {
    let pairs = |s: &'static str| s.as_bytes().as_chunks::<2>().0.iter();
    pairs(upper).zip(pairs(lower)).map(|(a, b)| [a[0], a[1], b[0], b[1]])
}

fn mask(pixels: [u8; 4], test: impl Fn(u8) -> bool) -> usize {
    pixels.into_iter().enumerate().filter(|&(_, key)| test(key)).map(|(i, _)| 1 << i).sum()
}

fn clothe(cell: &mut Cell, pixels: [u8; 4], h: &Holiday) {
    let Some(shape) = BLOCKS.iter().position(|&ch| ch == cell.c) else { return };
    let Some(first) = (0..4).find(|i| shape & 1 << i != 0).map(|i| pixels[i]).filter(|&key| key != b'.') else { return };
    cell.fg = rgb(ink(first, h));
    // Only a solid cell has room for a second colour without moving the outline.
    if shape == 15
        && let Some(&second) = pixels.iter().find(|&&key| key != first)
    {
        cell.c = BLOCKS[mask(pixels, |key| key == first)];
        cell.bg = rgb(ink(second, h));
    }
}

/// The hat alone, for the marks of other agents. A shift of one moves it right by half a cell.
pub fn hat(row: &mut [Cell], h: &Holiday, shift: usize) {
    let [upper, lower, ..] = costume(h);
    let pixel = |s: &str, x: usize| x.checked_sub(shift).and_then(|x| s.as_bytes().get(x)).copied().unwrap_or(b'.');
    for (n, cell) in row.iter_mut().enumerate() {
        let x = n * 2;
        let pixels = [pixel(upper, x), pixel(upper, x + 1), pixel(lower, x), pixel(lower, x + 1)];
        let Some(&first) = pixels.iter().find(|&&key| key != b'.') else { continue };
        put(cell, BLOCKS[mask(pixels, |key| key == first)], ink(first, h));
        if let Some(&second) = pixels.iter().find(|&&key| key != first && key != b'.') {
            cell.bg = rgb(ink(second, h));
        }
    }
}

/// Use the same header in a local preview, without starting Claude or
/// reading personal account, model, or project information.
pub fn sample(g: &mut Grid) {
    for (row, pattern) in g[2..5].iter_mut().zip([HEAD, BODY, FEET]) {
        let start = 2 + usize::from(pattern == HEAD);
        for (cell, ch) in row[start..].iter_mut().zip(pattern.chars()) {
            if ch != ' ' {
                put(cell, ch, CLAUDE);
            }
        }
    }
}

#[cfg(test)]
fn shape(cell: &Cell) -> usize {
    // A coloured background fills the rest of the cell.
    if cell.bg == Cell::default().bg { BLOCKS.iter().position(|&ch| ch == cell.c).unwrap() } else { 15 }
}

#[test]
fn every_costume_is_unique_and_keeps_claudes_outline() {
    let mut seen = std::collections::HashSet::new();
    for h in crate::holiday::designs() {
        let suit = costume(&h);
        assert!(seen.insert(suit), "shared costume for {}", h.design);
        assert_eq!(suit.map(str::len), [18, 18, 18, 18, 1], "{}", h.design);
        // More than two values in one cell cannot be drawn.
        for pixels in quarters(suit[0], suit[1]).chain(quarters(suit[2], suit[3]).skip(2).take(6)) {
            let kinds: std::collections::HashSet<_> = pixels.into_iter().collect();
            assert!(kinds.len() <= 2, "{}: {}", h.design, String::from_utf8_lossy(&pixels));
        }
        for (head, body, feet) in [(HEAD, BODY, FEET), ("▐▛███▜▌", "▝▜█████▛▘", "  ▘▘ ▝▝  ")] {
            let mut g = vec![vec![Cell::default(); 9]; 4];
            for (y, line, at) in [(1, head, 1), (2, body, 0), (3, feet, 0)] {
                for (cell, ch) in g[y][at..].iter_mut().zip(line.chars()) {
                    cell.c = ch;
                }
            }
            let plain = g.clone();
            assert!(dress(&mut g, 0, 2, &h));
            for y in 1..4 {
                assert!(g[y].iter().map(shape).eq(plain[y].iter().map(shape)), "{} row {y}", h.design);
            }
            for (cell, old) in g[1].iter().zip(&plain[1]).filter(|(_, old)| old.c != ' ') {
                assert_eq!((cell.c, cell.fg), (old.c, rgb(CLAUDE)), "{}", h.design);
            }
        }
    }
}
