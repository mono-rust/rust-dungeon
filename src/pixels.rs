//! Pixel pictures in a terminal.
//!
//! A terminal can only show letters, but one letter is special: `▀`, a block that fills the top
//! half of its cell. Give it one colour for the front and another for the back, and one cell
//! shows two square pixels, one above the other. That is all the magic there is.

use crate::shade::{Eye, Gaze, Pixels};
use ratatui::{buffer::Buffer, layout::Rect, style::Color};
use std::collections::HashMap;

pub type Rgb = (u8, u8, u8);

#[derive(Debug, Clone)]
pub struct Sprite {
    pub width: usize,
    pub height: usize,
    /// Row by row. `None` is see-through.
    pixels: Vec<Option<Rgb>>,
    /// How much light falls on each pixel, see `shade.rs`.
    light: Vec<i8>,
    pub eyes: Vec<Eye>,
    /// The colour there's most of.
    pub main: Rgb,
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
    /// A picture that nobody has drawn: dot by dot, row after row.
    pub fn from_dots(width: usize, height: usize, dots: Vec<Option<Rgb>>) -> Self {
        Self::new(width, height, dots)
    }

    fn new(width: usize, height: usize, pixels: Vec<Option<Rgb>>) -> Self {
        let shape = Pixels { width: width as i32, height: height as i32, all: &pixels };
        let (light, eyes) = (shape.light(), shape.eyes());
        let mut count: HashMap<Rgb, usize> = HashMap::new();
        // Outlines and very dark places aren't what you'd call its colour.
        for color in pixels.iter().flatten().filter(|c| c.0 as u32 + c.1 as u32 + c.2 as u32 > 200) {
            *count.entry(*color).or_default() += 1;
        }
        let main = count.into_iter().max_by_key(|(color, n)| (*n, *color)).map_or((200, 190, 200), |(color, _)| color);
        Self { width, height, pixels, light, eyes, main }
    }

    /// The same picture, with its eyes somewhere else.
    pub fn looking(&self, gaze: Gaze) -> Self {
        let mut new = self.clone();
        for ((x, y), color) in self.eyes.iter().flat_map(|e| e.look(gaze)) {
            let at = y as usize * self.width + x as usize;
            (new.pixels[at], new.light[at]) = (Some(color), 0);
        }
        new
    }

    /// The same picture, with some of its rows moved to the right. What goes out there comes in again on the left.
    pub fn scrolled(&self, rows: std::ops::Range<usize>, by: usize) -> Self {
        let mut new = self.clone();
        for y in rows {
            for x in 0..self.width {
                let (from, to) = (y * self.width + x, y * self.width + (x + by) % self.width);
                (new.pixels[to], new.light[to]) = (self.pixels[from], self.light[from]);
            }
        }
        new
    }

    /// A board with letters that turn over: in one row, each pair of dots is `on` or `off`. Another `n`, other letters.
    pub fn lettered(&self, row: usize, (on, off): (Rgb, Rgb), n: u32) -> Self {
        let mut new = self.clone();
        for x in 0..self.width {
            let at = row * self.width + x;
            if self.pixels[at] == Some(on) || self.pixels[at] == Some(off) {
                // A letter is one or two dots wide, and then there's a gap. Some places stay empty.
                let (letter, part) = ((x as u32 + n) / 3, (x as u32 + n) % 3);
                let dice = (letter.wrapping_mul(0x9E37_79B1) ^ n.wrapping_mul(0x85EB_CA6B)) >> 13;
                let there = part < 1 + dice % 2 && !dice.is_multiple_of(5);
                new.pixels[at] = Some(if there && x > 1 && x + 2 < self.width { on } else { off });
            }
        }
        new
    }

    /// The same picture, with this much of it gone, from 0.0 to 1.0.
    pub fn crumbled(&self, amount: f32) -> Self {
        let mut new = self.clone();
        for (i, pixel) in new.pixels.iter_mut().enumerate() {
            if crumbled((i % self.width) as i32, (i / self.width) as i32, self.height as i32, amount) {
                *pixel = None;
            }
        }
        new
    }

    /// The same picture, but everything above `row` has gone down by `down` dots, and what's in front of it hides it.
    /// That's how somebody ducks behind a desk.
    pub fn ducked(&self, row: usize, down: usize) -> Self {
        let mut new = self.clone();
        for at in 0..row.min(self.height) * self.width {
            let from = at.checked_sub(down * self.width);
            (new.pixels[at], new.light[at]) = from.map_or((None, 0), |i| (self.pixels[i], self.light[i]));
        }
        new.eyes.clear();
        new
    }

    /// The same picture in a mirror.
    pub fn flipped(&self) -> Self {
        let turn = |row: &[Option<Rgb>]| row.iter().rev().copied().collect::<Vec<_>>();
        let mut new = Self::new(self.width, self.height, self.pixels.chunks(self.width).flat_map(turn).collect());
        new.eyes = self.eyes.iter().map(|e| e.mirrored(self.width as i32)).collect();
        new
    }

    /// The same picture on its back: what was up is now on the left.
    pub fn lying(&self) -> Self {
        let (w, h) = (self.width, self.height);
        Self::new(h, w, (0..w * h).map(|i| self.pixels[i % h * w + (w - 1 - i / h)]).collect())
    }

    /// One pixel of it, with light and shadow, for those who draw it dot by dot.
    pub fn shaded(&self, x: i32, y: i32) -> Option<Rgb> {
        self.at(x, y).map(|color| self.lit(x, y, color))
    }

    /// The colour of a pixel in the light: `color` is what it has without any.
    fn lit(&self, x: i32, y: i32, color: Rgb) -> Rgb {
        match self.light[y as usize * self.width + x as usize] {
            0 => color,
            l if l > 0 => mix(color, (255, 246, 214), l as f32 / 100.0),
            l => mix(color, (24, 12, 40), -l as f32 / 100.0),
        }
    }

    pub fn at(&self, x: i32, y: i32) -> Option<Rgb> {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return None;
        }
        self.pixels[y as usize * self.width + x as usize]
    }

    /// Where the smoke comes out: the middle of its highest row of dots, counted from the middle of the picture.
    pub fn chimney(&self) -> f32 {
        let row = |y: i32| (0..self.width as i32).filter(|x| self.at(*x, y).is_some()).collect::<Vec<_>>();
        let top = (0..self.height as i32).map(row).find(|dots| !dots.is_empty()).unwrap_or_default();
        let sum: i32 = top.iter().sum();
        if top.is_empty() { 0.0 } else { sum as f32 / top.len() as f32 + 0.5 - self.width as f32 * 0.5 }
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
                    let pixel = self.at(x, y).map(|c| self.lit(x, y, c))?;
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

/// A picture in the making, one colour per pixel. Everything that moves is painted on one of
/// these first, back to front, and then the whole thing goes to the screen at once.
pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pixels: Vec<Rgb>,
}

/// How to put a sprite on a canvas. `x` is its middle and `ground` the row under its feet.
#[derive(Debug, Clone, Copy)]
pub struct Place {
    pub x: f32,
    pub ground: f32,
    pub scale: f32,
    /// Wider or taller than it really is: 1.0 is as it is.
    pub wide: f32,
    pub tall: f32,
    /// How far each row leans to the side for every row above the ground.
    pub lean: f32,
    /// Mix with this colour, this much.
    pub tint: (Rgb, f32),
    pub crumble: f32,
}

impl Place {
    pub fn new(x: f32, ground: f32, scale: f32) -> Self {
        Self { x, ground, scale, wide: 1.0, tall: 1.0, lean: 0.0, tint: ((255, 255, 255), 0.0), crumble: 0.0 }
    }
}

impl Canvas {
    /// As many pixels as fit on `area`: one letter is one pixel wide and two high.
    pub fn new(area: Rect) -> Self {
        Self::on(area, (18, 13, 24))
    }

    /// The same, on another colour. For a picture inside a box.
    pub fn on(area: Rect, color: Rgb) -> Self {
        let (w, h) = (area.width as i32, area.height as i32 * 2);
        Self { w, h, pixels: vec![color; (w * h) as usize] }
    }

    pub fn put(&mut self, x: i32, y: i32, color: Rgb) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.pixels[(y * self.w + x) as usize] = color;
        }
    }

    /// Mixes a colour with what's already there.
    pub fn blend(&mut self, x: i32, y: i32, color: Rgb, amount: f32) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h && amount > 0.0 {
            let at = (y * self.w + x) as usize;
            self.pixels[at] = mix(self.pixels[at], color, amount);
        }
    }

    /// A square of `size` pixels around a point.
    pub fn dot(&mut self, x: f32, y: f32, size: f32, color: Rgb, amount: f32) {
        let n = size.round().max(1.0) as i32;
        let (left, top) = ((x - size / 2.0).round() as i32, (y - size / 2.0).round() as i32);
        for dy in 0..n {
            for dx in 0..n {
                self.blend(left + dx, top + dy, color, amount);
            }
        }
    }

    pub fn line(&mut self, from: (f32, f32), to: (f32, f32), size: f32, color: Rgb) {
        let steps = ((to.0 - from.0).abs().max((to.1 - from.1).abs()) * 2.0).ceil().max(1.0) as i32;
        for i in 0..=steps {
            let part = i as f32 / steps as f32;
            self.dot(from.0 + (to.0 - from.0) * part, from.1 + (to.1 - from.1) * part, size, color, 1.0);
        }
    }

    /// Draws a sprite. For every pixel of the canvas it could cover, look up which pixel of the
    /// sprite belongs there. That way it can be any size without getting holes.
    pub fn sprite(&mut self, sprite: &Sprite, place: Place, repaint: &dyn Fn(Rgb) -> Rgb) {
        let (w, h) = (sprite.width as f32 * place.scale * place.wide, sprite.height as f32 * place.scale * place.tall);
        let room = w / 2.0 + (place.lean * h).abs() + 1.0;
        for y in (place.ground - h).floor() as i32..=place.ground.ceil() as i32 {
            let above = place.ground - y as f32 - 0.5;
            let row = sprite.height as f32 - above / (place.scale * place.tall);
            for x in (place.x - room).floor() as i32..=(place.x + room).ceil() as i32 {
                let across = x as f32 + 0.5 - place.x - place.lean * above;
                let column = sprite.width as f32 / 2.0 + across / (place.scale * place.wide);
                let (column, row) = (column.floor() as i32, row.floor() as i32);
                if let Some(color) = sprite.at(column, row)
                    && !crumbled(column, row, sprite.height as i32, place.crumble)
                {
                    self.put(x, y, mix(sprite.lit(column, row, repaint(color)), place.tint.0, place.tint.1));
                }
            }
        }
    }

    /// Darkens everything right next to a sprite, so that it stands out from the wall behind it. For
    /// something made of many parts, do this for all of them first, and then draw them.
    pub fn outline(&mut self, sprite: &Sprite, place: Place, amount: f32) {
        let (w, h) = (sprite.width as f32 * place.scale * place.wide, sprite.height as f32 * place.scale * place.tall);
        let room = w / 2.0 + (place.lean * h).abs() + place.scale + 1.0;
        let (sx, sy) = (place.scale * place.wide, place.scale * place.tall);
        for y in (place.ground - h - sy).floor() as i32..=(place.ground + sy).ceil() as i32 {
            let above = place.ground - y as f32 - 0.5;
            let row = (sprite.height as f32 - above / sy).floor() as i32;
            for x in (place.x - room).floor() as i32..=(place.x + room).ceil() as i32 {
                let across = x as f32 + 0.5 - place.x - place.lean * above;
                let column = (sprite.width as f32 / 2.0 + across / sx).floor() as i32;
                let near = [(0, -1), (0, 1), (-1, 0), (1, 0)].iter().any(|(dx, dy)| sprite.at(column + dx, row + dy).is_some());
                if near && sprite.at(column, row).is_none() {
                    self.blend(x, y, (10, 6, 16), amount);
                }
            }
        }
    }

    /// Draws a sprite turned by `angle` around the point `grip` of the sprite, which ends up at `at`.
    /// An angle of zero points to the right, and more than zero points down.
    pub fn turned(&mut self, sprite: &Sprite, grip: (f32, f32), at: (f32, f32), angle: f32, scale: f32, repaint: &dyn Fn(Rgb) -> Rgb) {
        let far = (sprite.width + sprite.height) as f32 * scale;
        let (sin, cos) = angle.sin_cos();
        for y in (at.1 - far) as i32..=(at.1 + far) as i32 {
            for x in (at.0 - far) as i32..=(at.0 + far) as i32 {
                let (dx, dy) = (x as f32 + 0.5 - at.0, y as f32 + 0.5 - at.1);
                let column = grip.0 + (dx * cos + dy * sin) / scale;
                let row = grip.1 + (dy * cos - dx * sin) / scale;
                let (column, row) = (column.floor() as i32, row.floor() as i32);
                if let Some(color) = sprite.at(column, row) {
                    self.put(x, y, sprite.lit(column, row, repaint(color)));
                }
            }
        }
    }

    /// Two pixels per letter, see the top of this file.
    pub fn show(&self, buf: &mut Buffer, area: Rect) {
        for row in 0..area.height as i32 {
            for x in 0..self.w {
                let (up, low) = (self.pixels[(row * 2 * self.w + x) as usize], self.pixels[((row * 2 + 1) * self.w + x) as usize]);
                let cell = &mut buf[(area.x + x as u16, area.y + row as u16)];
                if up == low {
                    cell.set_char(' ').set_bg(color(low));
                } else {
                    cell.set_char('▀').set_fg(color(up)).set_bg(color(low));
                }
            }
        }
    }
}

/// Decides which pixels are gone when a monster falls apart, from the top down, a bit at random.
pub fn crumbled(x: i32, y: i32, height: i32, amount: f32) -> bool {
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

/// Reads `content/sprites.txt`, and the small pictures for the map, which use the same colours.
pub fn load() -> HashMap<String, Sprite> {
    let text = concat!(include_str!("../content/sprites.txt"), "\n\n", include_str!("../content/map.txt"), "\n\n", include_str!("../content/camp.txt"), "\n\n", include_str!("../content/finds.txt"), "\n\n", include_str!("../content/charms.txt"));
    let mut sprites = read(text).unwrap_or_else(|e| panic!("sprites.txt, map.txt, camp.txt, finds.txt or charms.txt in content: {e}"));
    for (name, eyes) in marked_eyes(&sprites) {
        if let Some(sprite) = sprites.get_mut(&name) {
            sprite.eyes = eyes;
        }
    }
    sprites
}

/// The eyes that somebody had to point at, from `content/eyes.txt`.
fn marked_eyes(sprites: &HashMap<String, Sprite>) -> HashMap<String, Vec<Eye>> {
    let colors = palette();
    let mut all: HashMap<String, Vec<Eye>> = HashMap::new();
    for line in include_str!("../content/eyes.txt").lines().filter(|l| !l.starts_with('#') && !l.is_empty()) {
        let mut words = line.split(' ');
        let (Some(name), Some(letter)) = (words.next(), words.next()) else { continue };
        let lid = letter.chars().next().and_then(|c| colors.get(&c)).copied();
        let (Some(sprite), Some(lid)) = (sprites.get(name), lid) else { panic!("eyes.txt: there's no {name} or no colour {letter}") };
        let shape = Pixels { width: sprite.width as i32, height: sprite.height as i32, all: &sprite.pixels };
        for place in words {
            let numbers: Vec<i32> = place.split(',').filter_map(|n| n.parse().ok()).collect();
            let [x, y, w, h] = numbers[..] else { panic!("eyes.txt: {name} has a strange {place}") };
            all.entry(name.to_string()).or_default().push(shape.eye_in((x, y, w, h), lid));
        }
    }
    all
}

/// The colours at the top of that file, by letter.
pub fn palette() -> HashMap<char, Rgb> {
    let block = include_str!("../content/sprites.txt").split("\n\n").find(|b| b.starts_with("palette")).unwrap_or_default();
    let line = |l: &str| Some((l.chars().next()?, crate::gear::hex(l.get(2..)?)?));
    block.lines().skip(1).filter_map(line).collect()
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
        sprites.insert(name.to_string(), Sprite::new(width, rows.len(), pixels));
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
        // Red above blue, and a bit lighter at the top than it was drawn.
        let Color::Rgb(r, g, _) = buf[(0, 0)].fg else { panic!("no colour") };
        assert!(r == 255 && g > 0, "{:?}", buf[(0, 0)].fg);
        assert!(matches!(buf[(0, 0)].bg, Color::Rgb(0..40, 0..20, 180..)), "{:?}", buf[(0, 0)].bg);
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
