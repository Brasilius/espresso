//! Warm, very-light-latte and roasted-coffee 24-bit RGB color palette.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self(r, g, b)
    }
}

// Very light latte background shades (creamy, warm, almost pale yellow-brown).
pub const LATTE_BG: Rgb = Rgb::new(246, 236, 214); // #F6ECD6
pub const LATTE_BG_ALT: Rgb = Rgb::new(239, 225, 196); // #EFE1C4
pub const LATTE_BORDER: Rgb = Rgb::new(222, 200, 162); // #DEC8A2
pub const LATTE_SHADOW: Rgb = Rgb::new(208, 184, 146); // #D0B892
pub const LATTE_TEXT_MUTED: Rgb = Rgb::new(142, 108, 72); // #8E6C48

// Pixel-art coffee mug shades (classic retro brown ceramic mug).
pub const MUG_OUTLINE: Rgb = Rgb::new(56, 32, 18); // #382012
pub const MUG_DARK: Rgb = Rgb::new(98, 58, 34); // #623A22
pub const MUG_BASE: Rgb = Rgb::new(138, 86, 50); // #8A5632
pub const MUG_LIGHT: Rgb = Rgb::new(178, 122, 78); // #B27A4E
pub const MUG_SPECULAR: Rgb = Rgb::new(218, 174, 126); // #DAAE7E
pub const COFFEE_DARK: Rgb = Rgb::new(46, 24, 12); // #2E180C
pub const COFFEE_CREMA: Rgb = Rgb::new(186, 132, 74); // #BA844A

// Animated steam wisps (warm frothy milk vapor).
pub const STEAM_BRIGHT: Rgb = Rgb::new(255, 252, 244); // #FFFCF4
pub const STEAM_MID: Rgb = Rgb::new(236, 222, 196); // #ECDEC4
pub const STEAM_FAINT: Rgb = Rgb::new(220, 200, 168); // #DCC8A8

// Darker brown menu panel (contrasted against the light latte backdrop).
pub const MENU_BG: Rgb = Rgb::new(64, 38, 22); // #402616
pub const MENU_BG_HEADER: Rgb = Rgb::new(82, 50, 30); // #52321E
pub const MENU_BORDER_DARK: Rgb = Rgb::new(40, 22, 12); // #28160C
pub const MENU_BORDER_LIGHT: Rgb = Rgb::new(124, 82, 50); // #7C5232
pub const MENU_TEXT: Rgb = Rgb::new(248, 238, 214); // #F8EED6
pub const MENU_TEXT_DIM: Rgb = Rgb::new(188, 158, 122); // #BC9E7A
pub const MENU_SELECTED_BG: Rgb = Rgb::new(240, 216, 168); // #F0D8A8
pub const MENU_SELECTED_FG: Rgb = Rgb::new(42, 24, 14); // #2A180E

// Status & accent colors.
pub const STATUS_ACTIVE: Rgb = Rgb::new(242, 198, 104); // #F2C668
pub const STATUS_ACTIVE_BG: Rgb = Rgb::new(96, 60, 34); // #603C22
pub const STATUS_BAR_EMPTY: Rgb = Rgb::new(92, 58, 36); // #5C3A24
pub const STATUS_ERROR: Rgb = Rgb::new(224, 112, 86); // #E07056

// Splashscreen typography shades.
pub const SPLASH_FILL: Rgb = Rgb::new(112, 68, 38); // #704426
pub const SPLASH_HI: Rgb = Rgb::new(164, 108, 66); // #A46C42
pub const SPLASH_SHADOW: Rgb = Rgb::new(56, 32, 18); // #382012
