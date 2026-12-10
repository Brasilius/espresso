//! Retro pixel-art sprites for the coffee mug, animated steam, and "ESPRESSO" splashscreen.

use super::canvas::PixelGrid;
use super::palette::{
    COFFEE_CREMA, COFFEE_DARK, LATTE_SHADOW, MUG_BASE, MUG_DARK, MUG_LIGHT, MUG_OUTLINE,
    MUG_SPECULAR, Rgb, SPLASH_FILL, SPLASH_HI, SPLASH_SHADOW, STEAM_BRIGHT, STEAM_FAINT, STEAM_MID,
};

/// Map a single ASCII art legend character into a palette color.
fn mug_palette(ch: char) -> Option<Rgb> {
    match ch {
        '.' | ' ' => None,
        'O' => Some(MUG_OUTLINE),
        'D' => Some(MUG_DARK),
        'B' => Some(MUG_BASE),
        'L' => Some(MUG_LIGHT),
        'S' => Some(MUG_SPECULAR),
        'C' => Some(COFFEE_DARK),
        'R' => Some(COFFEE_CREMA),
        'G' => Some(LATTE_SHADOW),
        '1' => Some(STEAM_BRIGHT),
        '2' => Some(STEAM_MID),
        '3' => Some(STEAM_FAINT),
        _ => None,
    }
}

fn parse_sprite(rows: &[&str]) -> PixelGrid {
    let h = rows.len();
    let w = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    let mut grid = PixelGrid::new(w, h);
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            if let Some(color) = mug_palette(ch) {
                grid.set(x, y, color);
            }
        }
    }
    grid
}

/// 28x22 pixel-art brown coffee mug body (rows 10..32 of the 28x32 full sprite).
/// Inspired by retro 8-bit game mug icons: chunky dark outline, sunlit left highlight,
/// shaded right curve, dark espresso with crema rim, D-handle with cutout, and soft shadow.
const FULL_MUG_BODY: [&str; 22] = [
    ".....OOOOOOOOOOOOOO.........",
    "...OOLLLLBBBBBBBBBBOO.......",
    "..OLLCCCCCCCCCCCCCCBBO......",
    "..OLCCCRRRRCCCCCCCCBBO......",
    "..OCCCCCRRRRRRCCCCCBBO......",
    "..OOLLCCCCCCCCCCCCBBOO......",
    "..O.OOLLLLBBBBBBBBOO........",
    "..OLLSLLBBBBBBBBBBDDDOOOOO..",
    "..OLLSLLBBBBBBBBBBDDDOBBBOO.",
    "..OLLSLLBBBBBBBBBBDDDOOBBBO.",
    "..OLLSLLBBBBBBBBBBDDDO.OBBO.",
    "..OLLSLLBBBBBBBBBBDDDO.OBBO.",
    "..OLLSLLBBBBBBBBBBDDDO.OBBO.",
    "..OLLSLLBBBBBBBBBBDDDOOBBBO.",
    "..OLLSLLBBBBBBBBBBDDDOBBBOO.",
    "..OLLSLLBBBBBBBBBBDDDOOOOO..",
    "..OLLLLLBBBBBBBBBBDDDO......",
    "...OLLLLBBBBBBBBBDDDO.......",
    "...OOLLLBBBBBBBBDDDOO.......",
    "....OOLLLLBBBBDDDDOO........",
    ".....OOOOOOOOOOOOOO.........",
    "...GGGGGGGGGGGGGGGGGG.......",
];

/// 4 animated steam frames (28x10 pixels each) that sit directly above `FULL_MUG_BODY`.
const FULL_STEAM_FRAMES: [[&str; 10]; 4] = [
    [
        ".........3..........3.......",
        "........32.........32.......",
        "........21....3....2........",
        ".........12..32....21.......",
        "..........2..21.....12......",
        ".........21...12.....2......",
        "........21.....2....21......",
        "........12....21...21.......",
        ".........1....1....1........",
        "............................",
    ],
    [
        "........3..........3........",
        "........23...3....32........",
        ".........21.32....21........",
        ".........12.21.....12.......",
        "........21...12....2........",
        "........12....2...21........",
        ".........2...21...12........",
        ".........12..12....1........",
        "..........1...1.............",
        "............................",
    ],
    [
        "........3....3.....3........",
        ".........3..32.....23.......",
        "........32..21......21......",
        "........21...12.....12......",
        ".........12..2.....21.......",
        ".........2..21.....12.......",
        "........21..12......2.......",
        "........1....1.....21.......",
        ".............1.....1........",
        "............................",
    ],
    [
        ".........3..3.......3.......",
        "........32..23.....32.......",
        "........21...21....21.......",
        ".........12..12....12.......",
        ".........2..21......2.......",
        "........21..12.....21.......",
        "........12...2.....12.......",
        ".........1..21......1.......",
        ".........1..1...............",
        "............................",
    ],
];

/// Compact 18x14 mug body for smaller split terminals.
const COMPACT_MUG_BODY: [&str; 14] = [
    "...OOOOOOOOOO.....",
    "..OLLCCCCCCBBO....",
    "..OLCCRRRRCCBO....",
    "..OOLLCCCCBBOO....",
    "..OLSBBBBBDDOOOO..",
    "..OLSBBBBBDDOOBBO.",
    "..OLSBBBBBDDO.OBO.",
    "..OLSBBBBBDDO.OBO.",
    "..OLSBBBBBDDOOBBO.",
    "..OLSBBBBBDDOOOO..",
    "..OLLBBBBBDDO.....",
    "...OOLLBBDDOO.....",
    "....OOOOOOOO......",
    "..GGGGGGGGGGGG....",
];

/// Compact 18x6 animated steam frames.
const COMPACT_STEAM_FRAMES: [[&str; 6]; 4] = [
    [
        ".....3.....3......",
        "....32....32......",
        ".....21....21.....",
        "......12...1......",
        ".....21...21......",
        ".....1....1.......",
    ],
    [
        "....3.....3.......",
        "....21...32.......",
        ".....12..21.......",
        "....21....12......",
        "....12....1.......",
        ".....1............",
    ],
    [
        ".....3....3.......",
        "......3..21.......",
        ".....21..12.......",
        ".....12...2.......",
        "......1..21.......",
        ".........1........",
    ],
    [
        "......3....3......",
        ".....32...32......",
        ".....21...21......",
        "......12..12......",
        ".....21....1......",
        ".....1............",
    ],
];

/// Build the full 28x32 pixel-art coffee mug with animated steam.
pub fn build_full_mug(frame: usize, active: bool) -> PixelGrid {
    let steam = &FULL_STEAM_FRAMES[frame % FULL_STEAM_FRAMES.len()];
    let mut rows: Vec<&str> = Vec::with_capacity(steam.len() + FULL_MUG_BODY.len());
    rows.extend_from_slice(steam);
    rows.extend_from_slice(&FULL_MUG_BODY);

    let mut grid = parse_sprite(&rows);
    if active {
        // When actively keeping awake, brighten the faint steam wisps so the cup looks freshly brewed.
        for y in 0..steam.len() {
            for x in 0..grid.width() {
                if grid.get(x, y) == Some(STEAM_FAINT) {
                    grid.set(x, y, STEAM_MID);
                } else if grid.get(x, y) == Some(STEAM_MID) {
                    grid.set(x, y, STEAM_BRIGHT);
                }
            }
        }
    }
    grid
}

/// Build the compact 18x20 pixel-art coffee mug with animated steam.
pub fn build_compact_mug(frame: usize, active: bool) -> PixelGrid {
    let steam = &COMPACT_STEAM_FRAMES[frame % COMPACT_STEAM_FRAMES.len()];
    let mut rows: Vec<&str> = Vec::with_capacity(steam.len() + COMPACT_MUG_BODY.len());
    rows.extend_from_slice(steam);
    rows.extend_from_slice(&COMPACT_MUG_BODY);

    let mut grid = parse_sprite(&rows);
    if active {
        for y in 0..steam.len() {
            for x in 0..grid.width() {
                if grid.get(x, y) == Some(STEAM_FAINT) {
                    grid.set(x, y, STEAM_MID);
                } else if grid.get(x, y) == Some(STEAM_MID) {
                    grid.set(x, y, STEAM_BRIGHT);
                }
            }
        }
    }
    grid
}

// 5x7 retro pixel font glyphs for E, S, P, R, O.
fn glyph_5x7(ch: char) -> &'static [&'static str; 7] {
    match ch {
        'E' => &[
            "#####", //
            "#....", //
            "#....", //
            "####.", //
            "#....", //
            "#....", //
            "#####", //
        ],
        'S' => &[
            ".####", //
            "#....", //
            "#....", //
            ".###.", //
            "....#", //
            "....#", //
            "####.", //
        ],
        'P' => &[
            "####.", //
            "#...#", //
            "#...#", //
            "####.", //
            "#....", //
            "#....", //
            "#....", //
        ],
        'R' => &[
            "####.", //
            "#...#", //
            "#...#", //
            "####.", //
            "#.#..", //
            "#..#.", //
            "#...#", //
        ],
        'O' => &[
            ".###.", //
            "#...#", //
            "#...#", //
            "#...#", //
            "#...#", //
            "#...#", //
            ".###.", //
        ],
        _ => &[
            ".....", //
            ".....", //
            ".....", //
            ".....", //
            ".....", //
            ".....", //
            ".....", //
        ],
    }
}

// 3x5 compact pixel font glyphs for narrower terminals.
fn glyph_3x5(ch: char) -> &'static [&'static str; 5] {
    match ch {
        'E' => &["###", "#..", "##.", "#..", "###"],
        'S' => &[".##", "#..", ".#.", "..#", "##."],
        'P' => &["###", "#.#", "###", "#..", "#.."],
        'R' => &["##.", "#.#", "##.", "#.#", "#.#"],
        'O' => &[".#.", "#.#", "#.#", "#.#", ".#."],
        _ => &["...", "...", "...", "...", "..."],
    }
}

fn render_word_5x7(word: &str) -> PixelGrid {
    let chars: Vec<char> = word.chars().collect();
    let base_w = chars.len() * 5 + chars.len().saturating_sub(1);
    let base_h = 7;
    // +1 px on right and bottom for crisp retro pixel drop shadow.
    let mut grid = PixelGrid::new(base_w + 1, base_h + 1);

    // Shadow pass first.
    for (i, &ch) in chars.iter().enumerate() {
        let ox = i * 6;
        let glyph = glyph_5x7(ch);
        for (y, row) in glyph.iter().enumerate() {
            for (x, px) in row.chars().enumerate() {
                if px == '#' {
                    grid.set(ox + x + 1, y + 1, SPLASH_SHADOW);
                }
            }
        }
    }

    // Main fill pass with top highlight bevel.
    for (i, &ch) in chars.iter().enumerate() {
        let ox = i * 6;
        let glyph = glyph_5x7(ch);
        for (y, row) in glyph.iter().enumerate() {
            for (x, px) in row.chars().enumerate() {
                if px == '#' {
                    let color = if y == 0 { SPLASH_HI } else { SPLASH_FILL };
                    grid.set(ox + x, y, color);
                }
            }
        }
    }

    grid
}

fn render_word_3x5(word: &str) -> PixelGrid {
    let chars: Vec<char> = word.chars().collect();
    let base_w = chars.len() * 3 + chars.len().saturating_sub(1);
    let base_h = 5;
    let mut grid = PixelGrid::new(base_w + 1, base_h + 1);

    for (i, &ch) in chars.iter().enumerate() {
        let ox = i * 4;
        let glyph = glyph_3x5(ch);
        for (y, row) in glyph.iter().enumerate() {
            for (x, px) in row.chars().enumerate() {
                if px == '#' {
                    grid.set(ox + x + 1, y + 1, SPLASH_SHADOW);
                }
            }
        }
    }

    for (i, &ch) in chars.iter().enumerate() {
        let ox = i * 4;
        let glyph = glyph_3x5(ch);
        for (y, row) in glyph.iter().enumerate() {
            for (x, px) in row.chars().enumerate() {
                if px == '#' {
                    let color = if y == 0 { SPLASH_HI } else { SPLASH_FILL };
                    grid.set(ox + x, y, color);
                }
            }
        }
    }

    grid
}

/// Build the largest pixel-art "ESPRESSO" banner that fits inside `(max_px_w, max_px_h)`.
///
/// Returns `None` when the terminal is too narrow or too short for pixel-art lettering,
/// signaling the caller to fall back to compact text rendering.
pub fn build_splash_banner(max_px_w: usize, max_px_h: usize) -> Option<PixelGrid> {
    let full = render_word_5x7("ESPRESSO");
    if max_px_w >= full.width() && max_px_h >= full.height() {
        let scale_w = max_px_w / full.width();
        let scale_h = max_px_h / full.height();
        let scale = scale_w.min(scale_h).clamp(1, 6);
        return Some(full.scale(scale));
    }

    let compact = render_word_3x5("ESPRESSO");
    if max_px_w >= compact.width() && max_px_h >= compact.height() {
        let scale_w = max_px_w / compact.width();
        let scale_h = max_px_h / compact.height();
        let scale = scale_w.min(scale_h).clamp(1, 4);
        return Some(compact.scale(scale));
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_mug_has_expected_dimensions() {
        for frame in 0..4 {
            let mug = build_full_mug(frame, false);
            assert_eq!(mug.width(), 28);
            assert_eq!(mug.height(), 32);
        }
    }

    #[test]
    fn compact_mug_has_expected_dimensions() {
        for frame in 0..4 {
            let mug = build_compact_mug(frame, true);
            assert_eq!(mug.width(), 18);
            assert_eq!(mug.height(), 20);
        }
    }

    #[test]
    fn splash_banner_scales_and_falls_back_gracefully() {
        // Wide & tall terminal -> scales up!
        let large = build_splash_banner(160, 60).unwrap();
        assert!(large.width() >= 96);
        assert!(large.width() <= 160);
        assert!(large.height() <= 60);

        // Medium terminal -> 5x7 at 1x
        let med = build_splash_banner(60, 20).unwrap();
        assert_eq!(med.width(), 48);
        assert_eq!(med.height(), 8);

        // Narrow terminal -> compact 3x5
        let narrow = build_splash_banner(36, 10).unwrap();
        assert_eq!(narrow.width(), 32);
        assert_eq!(narrow.height(), 6);

        // Too narrow or too short -> None (text fallback)
        assert!(build_splash_banner(20, 10).is_none());
        assert!(build_splash_banner(80, 4).is_none());
    }
}
