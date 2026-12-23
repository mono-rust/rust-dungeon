//! Pixel pictures in a terminal.
//!
//! A terminal can only show letters, but one letter is special: `▀`, a block that fills the top
//! half of its cell. Give it one colour for the front and another for the back, and one cell
//! shows two square pixels, one above the other. That is all the magic there is.

use ratatui::{buffer::Buffer, layout::Rect, style::Color};
use std::collections::HashMap;

type Rgb = (u8, u8, u8);

#[derive(Debug, Clone)]
pub struct Sprite {
    pub width: usize,
    pub height: usize,
    /// Row by row. `None` is see-through.
    pixels: Vec<Option<Rgb>>,
}

/// What to do to a sprite while drawing it. All zero means: draw it as it is.
#[derive(Debug, Clone, Copy, Default)]
pub struct Effect {
    /// Mix every pixel with white, from 0.0 to 1.0. Used when something gets hit.
    pub flash: f32,
    /// How much of it has crumbled away, from 0.0 to 1.0. Used when something dies.
    pub crumble: f32,
    /// Moves the picture down by this many pixels.
    pub drop: i32,
    /// Moves it sideways by this many cells.
    pub shift: i32,
    /// Mix every pixel with black. Used for things that are asleep or hidden.
    pub dim: f32,
    /// Draw every pixel up to this many times as big, as far as there's room.
    pub largest: i32,
}

impl Sprite {
    fn at(&self, x: i32, y: i32) -> Option<Rgb> {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return None;
        }
        self.pixels[y as usize * self.width + x as usize]
    }

    /// How many rows of letters the sprite needs.
    pub fn rows(&self) -> u16 {
        self.height.div_ceil(2) as u16
    }

    /// Draws the sprite in the middle of `area`, standing on its bottom edge.
    pub fn draw(&self, buf: &mut Buffer, area: Rect, effect: Effect) {
        // On a big screen a sprite grows: one pixel becomes a block of 2 by 2, or 3 by 3.
        let fits = |s: i32| self.width as i32 * s <= area.width as i32 && (self.height as i32 * s + 1) / 2 <= area.height as i32;
        let scale = (1..=effect.largest.max(1)).rev().find(|s| fits(*s)).unwrap_or(1);
        let (width, rows) = (self.width as i32 * scale, (self.height as i32 * scale + 1) / 2);
        let left = area.x as i32 + (area.width as i32 - width) / 2 + effect.shift;
        let top = area.bottom() as i32 - rows;
        let area = area.intersection(buf.area);
        for row in -1..=rows {
            for x in 0..width {
                let (cell_x, cell_y) = (left + x, top + row);
                if cell_x < area.left() as i32
                    || cell_x >= area.right() as i32
                    || cell_y < area.top() as i32
                    || cell_y >= area.bottom() as i32
                {
                    continue;
                }
                let paint = |y: i32| {
                    let (x, y) = (x / scale, (y - effect.drop).div_euclid(scale));
                    let pixel = self.at(x, y)?;
                    if crumbled(x, y, self.height as i32, effect.crumble) {
                        return None;
                    }
                    Some(mix(mix(pixel, (255, 255, 255), effect.flash), (12, 9, 18), effect.dim))
                };
                let (upper, lower) = (paint(row * 2), paint(row * 2 + 1));
                let cell = &mut buf[(cell_x as u16, cell_y as u16)];
                match (upper, lower) {
                    (None, None) => {}
                    (Some(up), None) => {
                        cell.set_symbol("▀").set_fg(color(up));
                    }
                    (None, Some(low)) => {
                        cell.set_symbol("▄").set_fg(color(low));
                    }
                    (Some(up), Some(low)) => {
                        cell.set_symbol("▀").set_fg(color(up)).set_bg(color(low));
                    }
                }
            }
        }
    }
}

/// Decides which pixels are gone when a monster falls apart, from the top down, a bit at random.
fn crumbled(x: i32, y: i32, height: i32, amount: f32) -> bool {
    if amount <= 0.0 {
        return false;
    }
    let noise = ((x.wrapping_mul(73) ^ y.wrapping_mul(151)).wrapping_mul(2654435) >> 4 & 255) as f32 / 255.0;
    let depth = y as f32 / height as f32;
    amount * 1.6 > depth * 0.8 + noise * 0.8
}

pub fn mix(a: Rgb, b: Rgb, amount: f32) -> Rgb {
    let amount = amount.clamp(0.0, 1.0);
    let one = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * amount).round() as u8;
    (one(a.0, b.0), one(a.1, b.1), one(a.2, b.2))
}

pub fn color(c: Rgb) -> Color {
    Color::Rgb(c.0, c.1, c.2)
}

/// Reads `content/sprites.txt`.
pub fn load() -> HashMap<String, Sprite> {
    read(include_str!("../content/sprites.txt")).unwrap_or_else(|e| panic!("content/sprites.txt: {e}"))
}

fn read(text: &str) -> Result<HashMap<String, Sprite>, String> {
    let mut palette: HashMap<char, Rgb> = HashMap::new();
    let mut sprites = HashMap::new();
    // Blocks are separated by empty lines. Lines that start with `#` are remarks.
    for block in text.split("\n\n") {
        let mut lines = block.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty());
        let Some(title) = lines.next() else { continue };
        if title == "palette" {
            for line in lines {
                let (letter, hex) = line.split_once(' ').ok_or(format!("bad colour: {line}"))?;
                let n = u32::from_str_radix(hex, 16).map_err(|e| format!("{line}: {e}"))?;
                let letter = letter.chars().next().ok_or("empty letter")?;
                palette.insert(letter, ((n >> 16) as u8, (n >> 8) as u8, n as u8));
            }
            continue;
        }
        let (name, shape) = title.split_once(' ').ok_or(format!("{title}: say `half` or `full`"))?;
        let rows: Vec<Vec<char>> = lines
            .map(|l| {
                let mut row: Vec<char> = l.chars().collect();
                if shape == "half" {
                    row.extend(l.chars().rev());
                }
                row
            })
            .collect();
        let width = rows.first().map_or(0, Vec::len);
        let mut pixels = Vec::new();
        for (y, row) in rows.iter().enumerate() {
            if row.len() != width {
                return Err(format!("{name}: line {} is {} wide, not {width}", y + 1, row.len()));
            }
            for letter in row {
                pixels.push(match letter {
                    '.' => None,
                    l => Some(*palette.get(l).ok_or(format!("{name}: no colour for `{l}`"))?),
                });
            }
        }
        sprites.insert(name.to_string(), Sprite { width, height: rows.len(), pixels });
    }
    Ok(sprites)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_can_be_read() {
        let sprites = load();
        assert_eq!((sprites["blob"].width, sprites["blob"].height), (16, 16));
    }

    #[test]
    fn two_pixels_share_one_cell() {
        let sprites = read("palette\na ff0000\nb 0000ff\n\ntiny full\na.\nb.").unwrap();
        let mut buf = Buffer::empty(Rect::new(0, 0, 2, 1));
        sprites["tiny"].draw(&mut buf, Rect::new(0, 0, 2, 1), Effect::default());
        assert_eq!(buf[(0, 0)].symbol(), "▀");
        assert_eq!((buf[(0, 0)].fg, buf[(0, 0)].bg), (Color::Rgb(255, 0, 0), Color::Rgb(0, 0, 255)));
        assert_eq!(buf[(1, 0)].symbol(), " ");
    }

    #[test]
    fn a_crumbled_sprite_is_gone() {
        let sprites = load();
        let mut buf = Buffer::empty(Rect::new(0, 0, 20, 10));
        let empty = buf.clone();
        sprites["blob"].draw(&mut buf, Rect::new(0, 0, 20, 10), Effect { crumble: 1.0, ..Effect::default() });
        assert_eq!(buf, empty);
    }
}
