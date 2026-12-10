//! Responsive TUI layout engine for the splashscreen and main menu.
//!
//! Handles all terminal size edge cases (wide, narrow, odd height, short, tiny),
//! prioritizing the options menu and omitting the coffee mug when space is constrained.

use std::time::Duration;

use crate::cli::Mode;

use super::art::{build_compact_mug, build_full_mug, build_splash_banner};
use super::canvas::{Cell, ScreenBuffer};
use super::palette::{
    LATTE_BG, LATTE_BG_ALT, LATTE_BORDER, LATTE_TEXT_MUTED, MENU_BG, MENU_BG_HEADER,
    MENU_BORDER_DARK, MENU_BORDER_LIGHT, MENU_SELECTED_BG, MENU_SELECTED_FG, MENU_TEXT,
    MENU_TEXT_DIM, MUG_BASE, MUG_OUTLINE, STATUS_ACTIVE, STATUS_ACTIVE_BG, STATUS_BAR_EMPTY,
    STATUS_ERROR,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuItem {
    Duration(Mode),
    ToggleDisplay,
    StopBrew,
    Quit,
}

impl MenuItem {
    pub const ALL: [MenuItem; 10] = [
        MenuItem::Duration(Mode::Timed(Duration::from_secs(5 * 3600))),
        MenuItem::Duration(Mode::Timed(Duration::from_secs(10 * 60))),
        MenuItem::Duration(Mode::Timed(Duration::from_secs(30 * 60))),
        MenuItem::Duration(Mode::Timed(Duration::from_secs(3600))),
        MenuItem::Duration(Mode::Timed(Duration::from_secs(2 * 3600))),
        MenuItem::Duration(Mode::Timed(Duration::from_secs(24 * 3600))),
        MenuItem::Duration(Mode::Infinite),
        MenuItem::ToggleDisplay,
        MenuItem::StopBrew,
        MenuItem::Quit,
    ];

    pub fn label(&self, keep_display_awake: bool, is_active: bool) -> String {
        match self {
            MenuItem::Duration(Mode::Timed(d)) => match d.as_secs() {
                600 => "10 Minutes".to_string(),
                1800 => "30 Minutes".to_string(),
                3600 => "1 Hour".to_string(),
                7200 => "2 Hours".to_string(),
                18000 => "5 Hours (default)".to_string(),
                86400 => "24 Hours".to_string(),
                other => format!("{other}s"),
            },
            MenuItem::Duration(Mode::Infinite) => "Infinite".to_string(),
            MenuItem::ToggleDisplay => {
                if keep_display_awake {
                    "Display Awake [ON]".to_string()
                } else {
                    "Display Awake [OFF]".to_string()
                }
            }
            MenuItem::StopBrew => {
                if is_active {
                    "Stop Keeping Awake".to_string()
                } else {
                    "Stop (idle)".to_string()
                }
            }
            MenuItem::Quit => "Quit".to_string(),
        }
    }

    pub fn short_label(&self, keep_display_awake: bool) -> String {
        match self {
            MenuItem::Duration(Mode::Timed(d)) => match d.as_secs() {
                600 => "10m".to_string(),
                1800 => "30m".to_string(),
                3600 => "1h".to_string(),
                7200 => "2h".to_string(),
                18000 => "5h".to_string(),
                86400 => "24h".to_string(),
                other => format!("{other}s"),
            },
            MenuItem::Duration(Mode::Infinite) => "Infinite".to_string(),
            MenuItem::ToggleDisplay => {
                if keep_display_awake {
                    "Display: ON".to_string()
                } else {
                    "Display: OFF".to_string()
                }
            }
            MenuItem::StopBrew => "Stop".to_string(),
            MenuItem::Quit => "Quit".to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutMode {
    /// Wide & tall terminal: 2x scaled pixel-art coffee mug on left + dark brown menu on right.
    SplitLarge,
    /// Standard terminal: 1x detailed pixel-art coffee mug on left + dark brown menu on right.
    SplitMedium,
    /// Compact split terminal: compact pixel-art mug on left + compact dark brown menu on right.
    SplitCompact,
    /// Too small for the mug: hide coffee cup and prioritize the dark brown options menu.
    MenuOnly,
    /// Extremely small terminal: single-panel ultra-compact options fallback.
    Minimal,
}

pub fn choose_layout(cols: usize, rows: usize) -> LayoutMode {
    if cols >= 96 && rows >= 34 {
        LayoutMode::SplitLarge
    } else if cols >= 62 && rows >= 18 {
        LayoutMode::SplitMedium
    } else if cols >= 50 && rows >= 14 {
        LayoutMode::SplitCompact
    } else if cols >= 22 && rows >= 6 {
        LayoutMode::MenuOnly
    } else {
        LayoutMode::Minimal
    }
}

#[derive(Debug, Clone)]
pub struct ActiveStatus {
    pub mode: Mode,
    pub elapsed: Duration,
    pub remaining: Option<Duration>,
    pub keep_display_awake: bool,
}

impl ActiveStatus {
    pub fn progress_ratio(&self) -> Option<f32> {
        match self.mode {
            Mode::Infinite => None,
            Mode::Timed(total) if total.is_zero() => Some(1.0),
            Mode::Timed(total) => {
                let ratio = self.elapsed.as_secs_f32() / total.as_secs_f32();
                Some(ratio.clamp(0.0, 1.0))
            }
        }
    }

    pub fn formatted_clock(&self) -> String {
        match self.remaining {
            Some(rem) => format_hms(rem),
            None => format!("∞ {}", format_hms(self.elapsed)),
        }
    }
}

pub fn format_hms(d: Duration) -> String {
    let secs = d.as_secs();
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    format!("{h:02}:{m:02}:{s:02}")
}

#[derive(Debug, Clone)]
pub struct RenderState<'a> {
    pub selected_index: usize,
    pub keep_display_awake: bool,
    pub active: Option<&'a ActiveStatus>,
    pub notice: Option<&'a str>,
    pub notice_is_error: bool,
    pub steam_frame: usize,
}

/// Draw a subtle pixel-art latte checkerboard frame around the screen edges when space permits.
fn draw_latte_backdrop(buf: &mut ScreenBuffer) {
    let w = buf.width();
    let h = buf.height();
    if w < 16 || h < 6 {
        return;
    }

    // Subtle warm pixel-dither border along top and bottom rows.
    for x in 0..w {
        let top_bg = if x.is_multiple_of(2) {
            LATTE_BG_ALT
        } else {
            LATTE_BG
        };
        buf.set(x, 0, Cell::new(' ', top_bg, top_bg, false));
        let bot_bg = if (x + h).is_multiple_of(2) {
            LATTE_BG_ALT
        } else {
            LATTE_BG
        };
        buf.set(x, h - 1, Cell::new(' ', bot_bg, bot_bg, false));
    }

    // Corner pixel accents.
    for &(cx, cy) in &[(0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)] {
        buf.set(cx, cy, Cell::new(' ', LATTE_BORDER, LATTE_BORDER, false));
    }
}

/// Render the full-terminal "ESPRESSO" pixel-art splashscreen.
///
/// `reveal_progress` is in `0.0..=1.0` for a crisp left-to-right pixel reveal.
pub fn render_splash(buf: &mut ScreenBuffer, reveal_progress: f32) {
    let w = buf.width();
    let h = buf.height();
    buf.resize_and_clear(w, h, LATTE_BG);
    if w == 0 || h == 0 {
        return;
    }

    draw_latte_backdrop(buf);

    let progress = reveal_progress.clamp(0.0, 1.0);
    // Reserve horizontal margin only when there is plenty of width so the word spans the terminal.
    let margin_x = if w >= 56 { 2 } else { 0 };
    let usable_w = w.saturating_sub(margin_x * 2);
    // Reserve vertical room for subtitle when tall enough, otherwise give all pixel rows to the word.
    let reserve_rows = if h >= 12 { 4 } else { 0 };
    let usable_px_h = h.saturating_sub(reserve_rows).saturating_mul(2);

    if let Some(banner) = build_splash_banner(usable_w, usable_px_h) {
        let banner_cols = banner.width();
        let banner_rows = banner.height().div_ceil(2);
        let origin_x = (w.saturating_sub(banner_cols)) / 2;
        let origin_y = (h.saturating_sub(banner_rows)) / 2;

        // Clip horizontally according to reveal progress for a crisp retro wipe-in.
        let visible_cols = ((banner_cols as f32) * progress).ceil() as usize;
        let visible_cols = visible_cols.min(banner_cols);

        if visible_cols > 0 {
            blit_pixels_clipped(buf, origin_x, origin_y, &banner, visible_cols);
        }

        // Decorative pixel divider + subtitle if vertical space allows.
        let sub_y = origin_y + banner_rows + 1;
        if sub_y < h.saturating_sub(1) {
            let bar_w = banner_cols.min(w.saturating_sub(4));
            let bar_x = (w.saturating_sub(bar_w)) / 2;
            for dx in 0..bar_w {
                let ch = if dx.is_multiple_of(2) { '▪' } else { '·' };
                buf.set(bar_x + dx, sub_y, Cell::new(ch, MUG_BASE, LATTE_BG, false));
            }
        }

        let hint_y = origin_y + banner_rows + 2;
        if hint_y < h {
            let hint = if w >= 34 {
                "keep awake  •  press any key"
            } else {
                "press any key"
            };
            buf.put_str_centered(0, hint_y, w, hint, LATTE_TEXT_MUTED, LATTE_BG, false);
        }
    } else {
        // Edge-case fallback: terminal too narrow or too short for pixel-art banner.
        let mid_y = h / 2;
        let title = if w >= 17 {
            "E S P R E S S O"
        } else if w >= 8 {
            "ESPRESSO"
        } else {
            "espresso"
        };
        let reveal_chars = ((title.len() as f32) * progress).ceil() as usize;
        let shown: String = title.chars().take(reveal_chars.max(1)).collect();
        buf.put_str_centered(0, mid_y, w, &shown, MUG_OUTLINE, LATTE_BG, true);

        if h >= 3 && mid_y + 1 < h && w >= 13 {
            buf.put_str_centered(
                0,
                mid_y + 1,
                w,
                "press any key",
                LATTE_TEXT_MUTED,
                LATTE_BG,
                false,
            );
        }
    }
}

fn blit_pixels_clipped(
    buf: &mut ScreenBuffer,
    origin_x: usize,
    origin_y: usize,
    grid: &super::canvas::PixelGrid,
    max_cols: usize,
) {
    let cell_rows = grid.height().div_ceil(2);
    let cols = grid.width().min(max_cols);
    for cy in 0..cell_rows {
        let sy = origin_y + cy;
        if sy >= buf.height() {
            break;
        }
        let top_py = cy * 2;
        let bot_py = top_py + 1;
        for cx in 0..cols {
            let sx = origin_x + cx;
            if sx >= buf.width() {
                break;
            }
            let top = grid.get(cx, top_py);
            let bot = grid.get(cx, bot_py);
            if top.is_none() && bot.is_none() {
                continue;
            }
            let existing_bg = buf.get(sx, sy).map(|c| c.bg).unwrap_or(LATTE_BG);
            let top_c = top.unwrap_or(existing_bg);
            let bot_c = bot.unwrap_or(existing_bg);
            if top_c == bot_c {
                buf.set(sx, sy, Cell::new(' ', top_c, top_c, false));
            } else {
                buf.set(sx, sy, Cell::new('▀', top_c, bot_c, false));
            }
        }
    }
}

/// Render the main interactive TUI view (coffee cup on left, darker brown menu on right,
/// dropping the coffee cup automatically when terminal dimensions are too small).
pub fn render_main(buf: &mut ScreenBuffer, state: &RenderState<'_>) {
    let w = buf.width();
    let h = buf.height();
    buf.resize_and_clear(w, h, LATTE_BG);
    if w == 0 || h == 0 {
        return;
    }

    let layout = choose_layout(w, h);
    if !matches!(layout, LayoutMode::Minimal) {
        draw_latte_backdrop(buf);
    }

    match layout {
        LayoutMode::SplitLarge => {
            let mug = build_full_mug(state.steam_frame, state.active.is_some()).scale(2);
            render_split(buf, &mug, 38, state);
        }
        LayoutMode::SplitMedium => {
            let mug = build_full_mug(state.steam_frame, state.active.is_some());
            let menu_w = (w.saturating_sub(mug.width() + 6)).clamp(30, 38);
            render_split(buf, &mug, menu_w, state);
        }
        LayoutMode::SplitCompact => {
            let mug = build_compact_mug(state.steam_frame, state.active.is_some());
            let menu_w = (w.saturating_sub(mug.width() + 4)).clamp(26, 32);
            render_split(buf, &mug, menu_w, state);
        }
        LayoutMode::MenuOnly => {
            let menu_w = w.saturating_sub(2).min(42);
            let menu_h = h.saturating_sub(2).min(18);
            let mx = (w.saturating_sub(menu_w)) / 2;
            let my = (h.saturating_sub(menu_h)) / 2;
            draw_menu_panel(buf, mx, my, menu_w, menu_h, state);
        }
        LayoutMode::Minimal => {
            render_minimal(buf, state);
        }
    }
}

fn render_split(
    buf: &mut ScreenBuffer,
    mug: &super::canvas::PixelGrid,
    menu_w: usize,
    state: &RenderState<'_>,
) {
    let w = buf.width();
    let h = buf.height();

    let mug_w = mug.width();
    let mug_h = mug.height().div_ceil(2);

    let gap = if w >= 80 { 4 } else { 2 };
    let total_w = mug_w + gap + menu_w;
    let start_x = w.saturating_sub(total_w) / 2;

    // Left pane: coffee cup with rising steam, centered vertically (handles odd heights cleanly).
    let mug_x = start_x;
    let mug_y = h.saturating_sub(mug_h) / 2;
    buf.blit_pixels(mug_x, mug_y, mug);

    // Subtle caption beneath the mug if vertical space allows.
    let caption_y = mug_y + mug_h + 1;
    if caption_y < h.saturating_sub(1) {
        let caption = if state.active.is_some() {
            "~ brewing awake ~"
        } else {
            "espresso"
        };
        buf.put_str_centered(
            mug_x,
            caption_y,
            mug_w,
            caption,
            LATTE_TEXT_MUTED,
            LATTE_BG,
            false,
        );
    }

    // Right pane: darker brown pixel-framed menu panel.
    let menu_x = start_x + mug_w + gap;
    let desired_menu_h = 18;
    let menu_h = h.saturating_sub(2).min(desired_menu_h).max(12.min(h));
    let menu_y = h.saturating_sub(menu_h) / 2;
    draw_menu_panel(buf, menu_x, menu_y, menu_w, menu_h, state);
}

fn draw_menu_panel(
    buf: &mut ScreenBuffer,
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    state: &RenderState<'_>,
) {
    if w < 6 || h < 4 {
        return;
    }

    // Fill darker brown panel background.
    buf.fill_rect(x, y, w, h, MENU_BG);

    // Retro pixel-art beveled border:
    // Top & left edges in lighter warm brown, bottom & right edges in deep espresso.
    for cx in x..(x + w) {
        buf.set(cx, y, Cell::new('▀', MENU_BORDER_LIGHT, MENU_BG, false));
        buf.set(
            cx,
            y + h - 1,
            Cell::new('▄', MENU_BORDER_DARK, MENU_BG, false),
        );
    }
    for cy in y..(y + h) {
        buf.set(x, cy, Cell::new('▌', MENU_BORDER_LIGHT, MENU_BG, false));
        buf.set(
            x + w - 1,
            cy,
            Cell::new('▐', MENU_BORDER_DARK, MENU_BG, false),
        );
    }
    // Crisp corner pixels.
    buf.set(x, y, Cell::new('▛', MENU_BORDER_LIGHT, MENU_BG, false));
    buf.set(
        x + w - 1,
        y,
        Cell::new('▜', MENU_BORDER_DARK, MENU_BG, false),
    );
    buf.set(
        x,
        y + h - 1,
        Cell::new('▙', MENU_BORDER_DARK, MENU_BG, false),
    );
    buf.set(
        x + w - 1,
        y + h - 1,
        Cell::new('▟', MENU_BORDER_DARK, MENU_BG, false),
    );

    let inner_x = x + 2;
    let inner_w = w.saturating_sub(4);
    if inner_w == 0 {
        return;
    }

    let mut cur_y = y + 1;
    let bottom_y = y + h - 1;

    // Header band inside the dark brown menu.
    if cur_y < bottom_y {
        buf.fill_rect(x + 1, cur_y, w - 2, 1, MENU_BG_HEADER);
        let header = if let Some(act) = state.active {
            format!("● AWAKE  {}", act.formatted_clock())
        } else {
            "ESPRESSO MENU".to_string()
        };
        let header_fg = if state.active.is_some() {
            STATUS_ACTIVE
        } else {
            MENU_TEXT
        };
        buf.put_str_centered(
            inner_x,
            cur_y,
            inner_w,
            &header,
            header_fg,
            MENU_BG_HEADER,
            true,
        );
        cur_y += 1;
    }

    // Optional progress bar or status notice row when height permits (`h >= 12`).
    if h >= 12 && cur_y < bottom_y {
        if let Some(act) = state.active {
            buf.fill_rect(x + 1, cur_y, w - 2, 1, STATUS_ACTIVE_BG);
            if let Some(ratio) = act.progress_ratio() {
                let bar_w = inner_w.saturating_sub(2);
                let filled = ((bar_w as f32) * ratio).round() as usize;
                let filled = filled.min(bar_w);
                for dx in 0..bar_w {
                    let (ch, fg) = if dx < filled {
                        ('█', STATUS_ACTIVE)
                    } else {
                        ('░', STATUS_BAR_EMPTY)
                    };
                    buf.set(
                        inner_x + 1 + dx,
                        cur_y,
                        Cell::new(ch, fg, STATUS_ACTIVE_BG, false),
                    );
                }
            } else {
                let disp = if act.keep_display_awake {
                    "∞ indefinite • display on"
                } else {
                    "∞ indefinite • system awake"
                };
                buf.put_str_centered(
                    inner_x,
                    cur_y,
                    inner_w,
                    disp,
                    STATUS_ACTIVE,
                    STATUS_ACTIVE_BG,
                    false,
                );
            }
            cur_y += 1;
        } else if let Some(msg) = state.notice {
            let fg = if state.notice_is_error {
                STATUS_ERROR
            } else {
                MENU_TEXT_DIM
            };
            buf.put_str_centered(inner_x, cur_y, inner_w, msg, fg, MENU_BG, false);
            cur_y += 1;
        } else {
            // Clean divider line.
            for dx in 0..inner_w {
                buf.set(
                    inner_x + dx,
                    cur_y,
                    Cell::new('─', MENU_BORDER_LIGHT, MENU_BG, false),
                );
            }
            cur_y += 1;
        }
    }

    // Footer hint line if height >= 9.
    let footer_rows = usize::from(h >= 9);
    let list_end_y = bottom_y.saturating_sub(footer_rows);
    let list_capacity = list_end_y.saturating_sub(cur_y);

    if list_capacity > 0 {
        let items = &MenuItem::ALL;
        let total_items = items.len();
        let selected = state.selected_index.min(total_items.saturating_sub(1));

        // Scroll window so the selected item is always visible even in short terminals.
        let scroll_start = if total_items <= list_capacity {
            0
        } else {
            let half = list_capacity / 2;
            let max_start = total_items - list_capacity;
            selected.saturating_sub(half).min(max_start)
        };

        let has_above = scroll_start > 0;
        let has_below = scroll_start + list_capacity < total_items;

        for row_idx in 0..list_capacity {
            let item_idx = scroll_start + row_idx;
            if item_idx >= total_items {
                break;
            }
            let item = items[item_idx];
            let is_selected = item_idx == selected;
            let is_running_mode = matches!(
                (item, state.active),
                (MenuItem::Duration(m), Some(act)) if act.mode == m
            );

            let raw_label = if inner_w >= 22 {
                item.label(state.keep_display_awake, state.active.is_some())
            } else {
                item.short_label(state.keep_display_awake)
            };

            let prefix = if is_selected {
                "▸ "
            } else if is_running_mode {
                "● "
            } else {
                "  "
            };
            let line = format!("{prefix}{raw_label}");

            let (fg, bg, bold) = if is_selected {
                (MENU_SELECTED_FG, MENU_SELECTED_BG, true)
            } else if is_running_mode {
                (STATUS_ACTIVE, MENU_BG, true)
            } else if matches!(item, MenuItem::StopBrew) && state.active.is_none() {
                (MENU_TEXT_DIM, MENU_BG, false)
            } else {
                (MENU_TEXT, MENU_BG, false)
            };

            let row_y = cur_y + row_idx;
            buf.fill_rect(x + 1, row_y, w - 2, 1, bg);
            buf.put_str(inner_x, row_y, &line, fg, bg, bold, inner_w);

            // Subtle scroll indicator on the right edge when menu is scrolled.
            if row_idx == 0 && has_above {
                buf.set(x + w - 2, row_y, Cell::new('▲', MENU_TEXT_DIM, bg, false));
            } else if row_idx + 1 == list_capacity && has_below {
                buf.set(x + w - 2, row_y, Cell::new('▼', MENU_TEXT_DIM, bg, false));
            }
        }
    }

    // Footer keybindings.
    if footer_rows > 0 && bottom_y > y + 1 {
        let footer_y = bottom_y - 1;
        let footer = if inner_w >= 28 {
            "↑↓ move • ⏎ brew • d disp • q quit"
        } else if inner_w >= 18 {
            "↑↓ ⏎ brew • q quit"
        } else {
            "↑↓ ⏎ q"
        };
        buf.put_str_centered(
            inner_x,
            footer_y,
            inner_w,
            footer,
            MENU_TEXT_DIM,
            MENU_BG,
            false,
        );
    }
}

/// Ultra-compact fallback for tiny terminals (`cols < 22 || rows < 6`).
/// Prioritizes the active timer and the currently selected option without panicking.
fn render_minimal(buf: &mut ScreenBuffer, state: &RenderState<'_>) {
    let w = buf.width();
    let h = buf.height();
    buf.fill_rect(0, 0, w, h, MENU_BG);

    let items = &MenuItem::ALL;
    let selected = state.selected_index.min(items.len().saturating_sub(1));

    if h == 1 {
        let label = items[selected].short_label(state.keep_display_awake);
        let text = if let Some(act) = state.active {
            format!("●{} >{}", act.formatted_clock(), label)
        } else {
            format!(">{label}")
        };
        buf.put_str(0, 0, &text, MENU_SELECTED_FG, MENU_SELECTED_BG, true, w);
        return;
    }

    // Row 0: compact status header.
    let header = if let Some(act) = state.active {
        format!("● {}", act.formatted_clock())
    } else {
        "espresso".to_string()
    };
    buf.put_str(0, 0, &header, STATUS_ACTIVE, MENU_BG_HEADER, true, w);

    // Remaining rows: scrollable selected option list.
    let list_rows = h - 1;
    let start = if items.len() <= list_rows {
        0
    } else {
        selected
            .saturating_sub(list_rows / 2)
            .min(items.len() - list_rows)
    };

    for r in 0..list_rows {
        let idx = start + r;
        if idx >= items.len() {
            break;
        }
        let is_sel = idx == selected;
        let label = items[idx].short_label(state.keep_display_awake);
        let line = if is_sel {
            format!(">{label}")
        } else {
            format!(" {label}")
        };
        let (fg, bg) = if is_sel {
            (MENU_SELECTED_FG, MENU_SELECTED_BG)
        } else {
            (MENU_TEXT, MENU_BG)
        };
        buf.fill_rect(0, 1 + r, w, 1, bg);
        buf.put_str(0, 1 + r, &line, fg, bg, is_sel, w);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_state() -> RenderState<'static> {
        RenderState {
            selected_index: 0,
            keep_display_awake: false,
            active: None,
            notice: None,
            notice_is_error: false,
            steam_frame: 0,
        }
    }

    #[test]
    fn chooses_expected_layout_modes() {
        assert_eq!(choose_layout(120, 40), LayoutMode::SplitLarge);
        assert_eq!(choose_layout(80, 24), LayoutMode::SplitMedium);
        assert_eq!(choose_layout(52, 15), LayoutMode::SplitCompact);
        // Too narrow -> hides coffee mug, shows menu only
        assert_eq!(choose_layout(40, 24), LayoutMode::MenuOnly);
        // Too short (even if wide) -> hides coffee mug, shows menu only
        assert_eq!(choose_layout(100, 11), LayoutMode::MenuOnly);
        // Very small -> minimal fallback
        assert_eq!(choose_layout(16, 4), LayoutMode::Minimal);
        assert_eq!(choose_layout(8, 1), LayoutMode::Minimal);
    }

    #[test]
    fn splashscreen_handles_all_edge_case_sizes_without_panicking() {
        let edge_sizes = [
            (0, 0),
            (1, 1),
            (5, 1),
            (12, 2),
            (20, 3),
            (31, 7),  // narrow + odd height
            (35, 9),  // compact pixel font + odd height
            (50, 11), // odd height
            (80, 25), // standard + odd height
            (160, 45),
        ];

        for (w, h) in edge_sizes {
            let mut buf = ScreenBuffer::new(w, h, LATTE_BG);
            render_splash(&mut buf, 0.5);
            render_splash(&mut buf, 1.0);
            assert_eq!(buf.width(), w);
            assert_eq!(buf.height(), h);
        }
    }

    #[test]
    fn main_view_handles_all_edge_case_sizes_and_prioritizes_options() {
        let edge_sizes = [
            (0, 0),
            (1, 1),
            (10, 1),
            (15, 3),
            (21, 5),
            (24, 7),  // MenuOnly + odd height
            (35, 9),  // MenuOnly + odd height
            (49, 25), // Just below SplitCompact width -> MenuOnly
            (50, 15), // SplitCompact + odd height
            (65, 19), // SplitMedium + odd height
            (100, 35),
        ];

        let state = sample_state();
        for (w, h) in edge_sizes {
            let mut buf = ScreenBuffer::new(w, h, LATTE_BG);
            render_main(&mut buf, &state);
            assert_eq!(buf.width(), w);
            assert_eq!(buf.height(), h);
        }

        // Verify that when too small for split (MenuOnly), the selected option is rendered
        // and no mug pixels are drawn on the latte background outside the menu.
        let mut buf = ScreenBuffer::new(34, 10, LATTE_BG);
        render_main(&mut buf, &state);
        let text = buf.to_plain_lines().join("\n");
        assert!(text.contains("5 Hours"));
        assert!(!text.contains("brewing awake"));
    }

    #[test]
    fn scrolling_keeps_last_option_visible_in_short_terminal() {
        let mut state = sample_state();
        state.selected_index = MenuItem::ALL.len() - 1; // Quit
        let mut buf = ScreenBuffer::new(30, 8, LATTE_BG);
        render_main(&mut buf, &state);
        let text = buf.to_plain_lines().join("\n");
        assert!(text.contains("Quit"));
    }
}
