//! Double-buffered terminal cell grid and half-block (`▀`) pixel-art canvas.

use std::fmt::Write as _;

use super::palette::{LATTE_BG, Rgb};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub ch: char,
    pub fg: Rgb,
    pub bg: Rgb,
    pub bold: bool,
}

impl Cell {
    pub const fn new(ch: char, fg: Rgb, bg: Rgb, bold: bool) -> Self {
        Self { ch, fg, bg, bold }
    }
}

/// Terminal character-cell framebuffer.
#[derive(Debug, Clone)]
pub struct ScreenBuffer {
    width: usize,
    height: usize,
    cells: Vec<Cell>,
}

impl ScreenBuffer {
    pub fn new(width: usize, height: usize, bg: Rgb) -> Self {
        let cell = Cell::new(' ', bg, bg, false);
        Self {
            width,
            height,
            cells: vec![cell; width.saturating_mul(height)],
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn resize_and_clear(&mut self, width: usize, height: usize, bg: Rgb) {
        self.width = width;
        self.height = height;
        let cell = Cell::new(' ', bg, bg, false);
        self.cells.clear();
        self.cells.resize(width.saturating_mul(height), cell);
    }

    pub fn get(&self, x: usize, y: usize) -> Option<Cell> {
        if x < self.width && y < self.height {
            Some(self.cells[y * self.width + x])
        } else {
            None
        }
    }

    pub fn set(&mut self, x: usize, y: usize, cell: Cell) {
        if x < self.width && y < self.height {
            self.cells[y * self.width + x] = cell;
        }
    }

    pub fn fill_rect(&mut self, x: usize, y: usize, w: usize, h: usize, bg: Rgb) {
        let x_end = x.saturating_add(w).min(self.width);
        let y_end = y.saturating_add(h).min(self.height);
        for row in y..y_end {
            for col in x..x_end {
                self.set(col, row, Cell::new(' ', bg, bg, false));
            }
        }
    }

    /// Write a string clipped cleanly to `max_width` and screen bounds.
    #[allow(clippy::too_many_arguments)]
    pub fn put_str(
        &mut self,
        x: usize,
        y: usize,
        text: &str,
        fg: Rgb,
        bg: Rgb,
        bold: bool,
        max_width: usize,
    ) {
        if y >= self.height || x >= self.width || max_width == 0 {
            return;
        }
        let limit = x.saturating_add(max_width).min(self.width);
        for (i, ch) in text.chars().enumerate() {
            let cx = x + i;
            if cx >= limit {
                break;
            }
            self.set(cx, y, Cell::new(ch, fg, bg, bold));
        }
    }

    /// Center a string horizontally within `[x, x + area_w)`.
    #[allow(clippy::too_many_arguments)]
    pub fn put_str_centered(
        &mut self,
        x: usize,
        y: usize,
        area_w: usize,
        text: &str,
        fg: Rgb,
        bg: Rgb,
        bold: bool,
    ) {
        if area_w == 0 || y >= self.height {
            return;
        }
        let char_count = text.chars().count();
        if char_count >= area_w {
            self.put_str(x, y, text, fg, bg, bold, area_w);
        } else {
            let offset = (area_w - char_count) / 2;
            self.put_str(x + offset, y, text, fg, bg, bold, area_w - offset);
        }
    }

    /// Render a `PixelGrid` onto this screen buffer using Unicode upper-half blocks (`▀`).
    ///
    /// Each terminal cell represents 1 horizontal pixel and 2 vertical pixels:
    /// foreground = top pixel `(px, py)`, background = bottom pixel `(px, py + 1)`.
    /// Transparent pixels (`None`) leave the underlying background color intact.
    pub fn blit_pixels(&mut self, origin_x: usize, origin_y: usize, grid: &PixelGrid) {
        let cell_rows = grid.height().div_ceil(2);
        for cy in 0..cell_rows {
            let sy = origin_y + cy;
            if sy >= self.height {
                break;
            }
            let top_py = cy * 2;
            let bot_py = top_py + 1;
            for cx in 0..grid.width() {
                let sx = origin_x + cx;
                if sx >= self.width {
                    break;
                }
                let top = grid.get(cx, top_py);
                let bot = grid.get(cx, bot_py);
                if top.is_none() && bot.is_none() {
                    continue;
                }
                let existing_bg = self.get(sx, sy).map(|c| c.bg).unwrap_or(LATTE_BG);
                let top_c = top.unwrap_or(existing_bg);
                let bot_c = bot.unwrap_or(existing_bg);
                if top_c == bot_c {
                    self.set(sx, sy, Cell::new(' ', top_c, top_c, false));
                } else {
                    self.set(sx, sy, Cell::new('▀', top_c, bot_c, false));
                }
            }
        }
    }

    /// Emit ANSI escape sequences to update the terminal from `prev` (or full redraw if `None`
    /// or dimensions changed).
    pub fn render_ansi(&self, prev: Option<&ScreenBuffer>) -> String {
        let full_redraw = match prev {
            Some(p) => p.width != self.width || p.height != self.height,
            None => true,
        };

        let mut out = String::with_capacity(self.width * self.height * 4);
        let mut cur_fg: Option<Rgb> = None;
        let mut cur_bg: Option<Rgb> = None;
        let mut cur_bold: Option<bool> = None;
        let mut cursor_pos: Option<(usize, usize)> = None;

        for y in 0..self.height {
            for x in 0..self.width {
                let idx = y * self.width + x;
                let cell = self.cells[idx];
                if !full_redraw
                    && let Some(p) = prev
                    && p.cells[idx] == cell
                {
                    continue;
                }

                if cursor_pos != Some((x, y)) {
                    let _ = write!(out, "\x1b[{};{}H", y + 1, x + 1);
                }

                if cur_bold != Some(cell.bold) {
                    if cell.bold {
                        out.push_str("\x1b[1m");
                    } else {
                        out.push_str("\x1b[22m");
                    }
                    cur_bold = Some(cell.bold);
                }

                if cur_fg != Some(cell.fg) {
                    let Rgb(r, g, b) = cell.fg;
                    let _ = write!(out, "\x1b[38;2;{r};{g};{b}m");
                    cur_fg = Some(cell.fg);
                }

                if cur_bg != Some(cell.bg) {
                    let Rgb(r, g, b) = cell.bg;
                    let _ = write!(out, "\x1b[48;2;{r};{g};{b}m");
                    cur_bg = Some(cell.bg);
                }

                out.push(cell.ch);
                cursor_pos = Some((x + 1, y));
            }
        }

        out
    }

    /// Extract plain text lines (useful for unit testing layout & truncation).
    #[cfg(test)]
    pub fn to_plain_lines(&self) -> Vec<String> {
        let mut lines = Vec::with_capacity(self.height);
        for y in 0..self.height {
            let mut line = String::with_capacity(self.width);
            for x in 0..self.width {
                line.push(self.cells[y * self.width + x].ch);
            }
            lines.push(line);
        }
        lines
    }
}

/// 2D pixel grid where each pixel is `Option<Rgb>` (`None` = transparent).
#[derive(Debug, Clone)]
pub struct PixelGrid {
    width: usize,
    height: usize,
    pixels: Vec<Option<Rgb>>,
}

impl PixelGrid {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![None; width.saturating_mul(height)],
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn get(&self, x: usize, y: usize) -> Option<Rgb> {
        if x < self.width && y < self.height {
            self.pixels[y * self.width + x]
        } else {
            None
        }
    }

    pub fn set(&mut self, x: usize, y: usize, color: Rgb) {
        if x < self.width && y < self.height {
            self.pixels[y * self.width + x] = Some(color);
        }
    }

    pub fn fill_rect(&mut self, x: usize, y: usize, w: usize, h: usize, color: Rgb) {
        let x_end = x.saturating_add(w).min(self.width);
        let y_end = y.saturating_add(h).min(self.height);
        for py in y..y_end {
            for px in x..x_end {
                self.set(px, py, color);
            }
        }
    }

    /// Integer nearest-neighbor scale up for crisp retro pixel art.
    pub fn scale(&self, factor: usize) -> Self {
        let f = factor.max(1);
        let mut out = PixelGrid::new(self.width * f, self.height * f);
        for y in 0..self.height {
            for x in 0..self.width {
                if let Some(c) = self.get(x, y) {
                    out.fill_rect(x * f, y * f, f, f, c);
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::palette::{MUG_BASE, MUG_OUTLINE};

    #[test]
    fn half_block_blit_handles_odd_pixel_height() {
        let mut grid = PixelGrid::new(2, 3);
        grid.set(0, 0, MUG_OUTLINE);
        grid.set(0, 1, MUG_BASE);
        grid.set(0, 2, MUG_OUTLINE);

        let mut buf = ScreenBuffer::new(4, 3, LATTE_BG);
        buf.blit_pixels(1, 0, &grid);

        let top_cell = buf.get(1, 0).unwrap();
        assert_eq!(top_cell.ch, '▀');
        assert_eq!(top_cell.fg, MUG_OUTLINE);
        assert_eq!(top_cell.bg, MUG_BASE);

        // Third pixel row pairs with LATTE_BG below it.
        let bot_cell = buf.get(1, 1).unwrap();
        assert_eq!(bot_cell.ch, '▀');
        assert_eq!(bot_cell.fg, MUG_OUTLINE);
        assert_eq!(bot_cell.bg, LATTE_BG);
    }

    #[test]
    fn put_str_clips_safely_at_bounds() {
        let mut buf = ScreenBuffer::new(5, 1, LATTE_BG);
        buf.put_str(2, 0, "espresso", MUG_OUTLINE, LATTE_BG, false, 10);
        assert_eq!(buf.to_plain_lines(), vec!["  esp"]);
    }
}
