//! The golem's room, seen from above.
//!
//! A puzzle sends the room as text, one letter per tile, again and again: a new text for each step. `Walk`
//! compares it with the one before. Has the golem moved? Then it glides there, leaves a footprint, and
//! you hear it.

use crate::paint;
use crate::pixels::{Canvas, Place, Rgb, Sprite, mix};
use crate::scenery::Scenery;
use crate::sound::{Noise, Play, Speaker};
use ratatui::{buffer::Buffer, layout::Rect};
use std::collections::HashMap;

type Pos = (i32, i32);

/// The golem's own yellow.
const EYES: Rgb = (248, 214, 90);
const LAMP: Rgb = (255, 214, 130);

/// What lies around, 5 dots wide and high. `.` is the ground. The colours are in `ink`. Notes aren't in here,
/// they're `written`.
const THINGS: [(char, [&str; 5]); 4] = [
    ('*', ["..y..", ".yyy.", "yyyyy", ".yyy.", ".y.y."]),
    ('a', [".bb..", "b..b.", ".bb..", "..b..", "..bb."]),
    ('b', [".rr..", "r..r.", ".rr..", "..r..", "..rr."]),
    ('o', [".ddd.", "ddddd", "ddddd", "ddddd", ".ddd."]),
];

/// The same for a small window, 3 dots wide.
const SMALL: [(char, [&str; 3]); 4] = [
    ('*', [".y.", "yyy", ".y."]),
    ('a', ["bb.", "bbb", "..b"]),
    ('b', ["rr.", "rrr", "..r"]),
    ('o', ["ddd", "ddd", "ddd"]),
];

/// What's written on a note, 3 dots wide and 5 high.
const NUMBERS: [[&str; 5]; 10] = [
    ["kkk", "k.k", "k.k", "k.k", "kkk"],
    [".k.", "kk.", ".k.", ".k.", "kkk"],
    ["kkk", "..k", "kkk", "k..", "kkk"],
    ["kkk", "..k", ".kk", "..k", "kkk"],
    ["k.k", "k.k", "kkk", "..k", "..k"],
    ["kkk", "k..", "kkk", "..k", "kkk"],
    ["kkk", "k..", "kkk", "k.k", "kkk"],
    ["kkk", "..k", "..k", ".k.", ".k."],
    ["kkk", "k.k", "kkk", "k.k", "kkk"],
    ["kkk", "k.k", "kkk", "..k", "kkk"],
];
/// The same as letters, where there's no room for dots.
const NUMBER_SIGNS: [&str; 10] = ["0 ", "1 ", "2 ", "3 ", "4 ", "5 ", "6 ", "7 ", "8 ", "9 "];
const PAPER: Rgb = (226, 218, 200);

fn ink(letter: char) -> Option<Rgb> {
    Some(match letter {
        'y' => (255, 218, 104),
        'b' => (116, 170, 250),
        'r' => (238, 98, 92),
        'w' => PAPER,
        'k' => (60, 44, 54),
        'd' => (10, 7, 14),
        _ => return None,
    })
}

/// What a note says, in as many letters as fit on a tile of `size` dots.
fn written(tile: char, size: i32) -> Option<&'static str> {
    Some(match tile {
        'l' => if size < 5 { "le" } else { "left" },
        'r' => if size < 5 { "ri" } else { "right" },
        'x' => if size < 5 { "~~" } else { "~~~" },
        // A number is easier to see made of dots, but it takes six of them.
        '0'..='9' if size < 6 => NUMBER_SIGNS[tile as usize - '0' as usize].trim_end(),
        _ => return None,
    })
}

/// Where the golem is and where it looks.
fn golem(room: &[Vec<char>]) -> Option<(Pos, Pos)> {
    for (y, row) in room.iter().enumerate() {
        for (x, tile) in row.iter().enumerate() {
            let looks = match tile {
                '>' => (1, 0),
                '<' => (-1, 0),
                '^' => (0, -1),
                'v' => (0, 1),
                _ => continue,
            };
            return Some(((x as i32, y as i32), looks));
        }
    }
    None
}

#[derive(Default)]
pub struct Walk {
    room: Vec<Vec<char>>,
    /// Where it's shown, on its way to where it is.
    shown: (f32, f32),
    /// Where it has been, in order.
    prints: Vec<Pos>,
    /// Seconds since the star was reached.
    done: Option<f32>,
    noises: Vec<Play>,
}

impl Walk {
    pub fn new(text: &str) -> Self {
        let room = Self::read(text);
        let shown = golem(&room).map_or((0.0, 0.0), |(at, _)| (at.0 as f32, at.1 as f32));
        Self { room, shown, ..Self::default() }
    }

    fn read(text: &str) -> Vec<Vec<char>> {
        let mut room: Vec<Vec<char>> = text.trim_matches('\n').lines().map(|l| l.chars().collect()).collect();
        // Some maps end where the last tile ends. A room looks better with a wall on that side too.
        let open = |tile: Option<&char>| tile.is_some_and(|c| !matches!(c, '#' | ' '));
        let wide = room.iter().map(Vec::len).max().unwrap_or(0);
        if room.iter().any(|row| row.len() == wide && open(row.last())) {
            for row in &mut room {
                row.resize(wide, ' ');
                row.push('#');
            }
        }
        room
    }

    /// How many letters of a line it can use, if it may have `most`, in a panel this `high`.
    pub fn width(&self, most: u16, high: u16) -> u16 {
        let wide = self.room.iter().map(Vec::len).max().unwrap_or(1).max(1) as u16;
        wide * (most / wide).min(high * 2 / self.room.len().max(1) as u16).min(12)
    }

    /// Most fights have no room.
    pub fn is_empty(&self) -> bool {
        self.room.is_empty()
    }

    /// The next picture.
    pub fn step(&mut self, text: &str) {
        let next = Self::read(text);
        // Another room: some puzzles have the same walk on three staircases.
        let walls = |room: &[Vec<char>]| room.iter().map(|row| row.iter().map(|c| *c == '#').collect()).collect::<Vec<Vec<bool>>>();
        if walls(&self.room) != walls(&next) {
            *self = Self { noises: std::mem::take(&mut self.noises), ..Self::new(text) };
            return;
        }
        let star = |room: &[Vec<char>]| room.iter().flatten().any(|c| *c == '*');
        if let (Some((from, looked)), Some((to, looks))) = (golem(&self.room), golem(&next)) {
            if from != to {
                self.prints.push(from);
                let foot = (self.prints.len() % 2) as f32;
                self.noises.push(Noise::Step(0).loud(0.9).pitch(0.55 + foot * 0.06));
            } else if looked != looks {
                self.noises.push(Noise::Tick.loud(0.7).pitch(0.6));
            }
        }
        if star(&self.room) && !star(&next) && self.done.is_none() {
            self.done = Some(0.0);
            self.noises.push(Noise::Treasure.loud(0.7));
        }
        self.room = next;
    }

    pub fn tick(&mut self, dt: f32) {
        if let Some((at, _)) = golem(&self.room) {
            let (dx, dy) = (at.0 as f32 - self.shown.0, at.1 as f32 - self.shown.1);
            let far = dx.hypot(dy);
            let step = (9.0 + far * 6.0) * dt;
            self.shown = if step >= far || far > 3.0 { (at.0 as f32, at.1 as f32) } else { (self.shown.0 + dx / far * step, self.shown.1 + dy / far * step) };
        }
        if let Some(t) = &mut self.done {
            *t += dt;
        }
    }

    pub fn sing(&mut self, speaker: &mut Speaker) {
        for noise in self.noises.drain(..) {
            speaker.play(noise);
        }
    }

    fn tile(&self, x: i32, y: i32) -> char {
        let row = usize::try_from(y).ok().and_then(|y| self.room.get(y));
        row.and_then(|r| usize::try_from(x).ok().and_then(|x| r.get(x))).copied().unwrap_or(' ')
    }

    /// Draws it as big as it fits. Where a tile would get smaller than three dots, there's nothing to see any
    /// more, and it draws signs instead.
    pub fn draw(&self, sprites: &HashMap<String, Sprite>, scenery: Scenery, buf: &mut Buffer, area: Rect, clock: f32) {
        paint::fill(buf, area, paint::PANEL);
        let wide = self.room.iter().map(Vec::len).max().unwrap_or(0) as i32;
        let high = self.room.len() as i32;
        if wide == 0 {
            return;
        }
        let size = (area.width as i32 / wide).min(area.height as i32 * 2 / high).min(12);
        if size < 3 {
            return self.draw_signs(scenery, buf, area, clock);
        }
        let mut canvas = Canvas::new(area);
        let (left, top) = ((canvas.w - wide * size) / 2, (canvas.h - high * size) / 2);
        let looks = golem(&self.room).map_or((1, 0), |(_, l)| l);
        let flicker = 1.0 + ((clock * 10.0).floor() * 0.61).sin() * 0.04;
        for y in 0..canvas.h {
            for x in 0..canvas.w {
                let (tx, ty) = ((x - left).div_euclid(size), (y - top).div_euclid(size));
                let (px, py) = ((x - left).rem_euclid(size), (y - top).rem_euclid(size));
                let Some(color) = self.dot(scenery, (tx, ty), (px, py), size) else {
                    canvas.put(x, y, (24, 19, 32));
                    continue;
                };
                // The lamp in its chest shines ahead, so you always see where it looks.
                let (wx, wy) = ((x - left) as f32 / size as f32 - 0.5, (y - top) as f32 / size as f32 - 0.5);
                let (dx, dy) = (wx - self.shown.0, wy - self.shown.1);
                let far = dx.hypot(dy);
                let ahead = (dx * looks.0 as f32 + dy * looks.1 as f32) / far.max(0.01);
                let around = (1.0 - far / 3.5).max(0.0) * 0.22;
                let cone = if ahead > 0.72 { (1.0 - far / 2.9).max(0.0) * ((ahead - 0.72) / 0.28).min(1.0).powf(0.5) * 0.75 } else { 0.0 };
                canvas.put(x, y, mix(color, LAMP, ((around + cone) * flicker).min(0.7)));
            }
        }
        let middle = |x: f32, y: f32| (left as f32 + (x + 0.5) * size as f32, top as f32 + (y + 0.5) * size as f32);
        self.draw_star_light(&mut canvas, middle, size, clock);
        let (x, y) = middle(self.shown.0, self.shown.1);
        draw_golem(&mut canvas, sprites, (x, y), looks, size, clock);
        if let Some(t) = self.done {
            // Everything it has found, for a moment.
            for i in 0..14 {
                let turn = i as f32 * 0.449 * std::f32::consts::PI;
                let far = (t * 14.0).min(6.0 + i as f32 % 3.0 * 2.0);
                let left = (1.0 - t / 1.6).max(0.0);
                canvas.dot(x + turn.cos() * far, y + turn.sin() * far * 0.8 + t * t * 4.0, 1.0, (255, 226, 130), left);
            }
        }
        canvas.show(buf, area);
        // Notes are written on top, in real letters. Nobody can read so few dots.
        for (y, row) in self.room.iter().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                let Some(text) = written(*tile, size) else { continue };
                let (cx, cy) = middle(x as f32, y as f32);
                let from = area.x + (cx - text.len() as f32 / 2.0).round() as u16;
                for (i, letter) in text.chars().enumerate() {
                    let cell = &mut buf[(from + i as u16, area.y + cy as u16 / 2)];
                    cell.set_char(letter).set_style(paint::bold(paint::NIGHT)).set_bg(crate::pixels::color(PAPER));
                }
            }
        }
    }

    /// One dot of the ground, the walls, or what lies on the ground. Nothing outside of the room.
    fn dot(&self, scenery: Scenery, tile: Pos, dot: Pos, size: i32) -> Option<Rgb> {
        let (x, y) = tile;
        let (px, py) = dot;
        let dark = |c: Rgb, amount: f32| mix(c, (14, 8, 20), amount);
        let is_wall = |x: i32, y: i32| self.tile(x, y) == '#';
        let here = self.tile(x, y);
        if here == ' ' {
            return None;
        }
        if here == '#' {
            let open = |x: i32, y: i32| !matches!(self.tile(x, y), '#' | ' ');
            let face = open(x, y + 1) && py >= size - (size * 2 / 5).max(1);
            let edge = (open(x, y - 1) && py == 0) || (open(x - 1, y) && px == 0) || (open(x + 1, y) && px == size - 1);
            let stone = scenery.stone;
            return Some(match () {
                _ if face && size > 4 && (px + py) % 3 == 0 => dark(stone, 0.42),
                _ if face => dark(stone, 0.3),
                _ if edge => mix(stone, (255, 240, 220), 0.08),
                _ => dark(stone, 0.52),
            });
        }
        let ground = mix(scenery.ground, (255, 232, 200), if (x + y) % 2 == 0 { 0.06 } else { 0.0 });
        let seam = size > 3 && (px == 0 || py == 0);
        let mut color = if seam { dark(ground, 0.24) } else { ground };
        if is_wall(x, y - 1) && py < size / 3 {
            color = dark(color, 0.35);
        }
        // Where it has walked. Two small feet, or one in a small window.
        if self.prints.contains(&tile) && py == size / 2 && (px == size / 2 - 1 + (x + y) % 2 || (size > 5 && px == size / 2 + 1)) {
            color = dark(color, 0.45);
        }
        let middle = size / 2;
        match here {
            'c' => {
                let fringe = px == 0 || px == size - 1;
                let pattern = (px - middle).abs() + (py - middle).abs() == size / 3;
                return Some(if fringe { (196, 150, 90) } else if pattern { (214, 110, 104) } else { (142, 50, 64) });
            }
            'A' | 'B' => {
                let own = if here == 'A' { (72, 108, 190) } else { (186, 70, 66) };
                let frame = px == 0 || py == 0 || px == size - 1 || py == size - 1;
                let lock = px == middle && (py == middle || (size > 4 && py == middle + 1));
                return Some(if lock { (20, 14, 26) } else if frame { dark(own, 0.4) } else { own });
            }
            '0'..='9' => {
                let rows = NUMBERS[here as usize - '0' as usize];
                let scale = (size / 6).max(1);
                let (sx, sy) = (px - (size - 3 * scale) / 2, py - (size - 5 * scale) / 2);
                let dot = (size >= 6 && sx >= 0 && sy >= 0).then(|| rows.get((sy / scale) as usize)?.chars().nth((sx / scale) as usize)).flatten();
                return Some(dot.and_then(ink).unwrap_or(PAPER));
            }
            _ => {}
        }
        let shape = |rows: &[&str], wide: i32| {
            // In the middle of the tile, and in a big one twice as big.
            let scale = (size / wide).max(1);
            let (sx, sy) = (px - (size - wide * scale) / 2, py - (size - wide * scale) / 2);
            if sx < 0 || sy < 0 {
                return None;
            }
            rows.get((sy / scale) as usize).and_then(|r| r.chars().nth((sx / scale) as usize)).and_then(ink)
        };
        if written(here, size).is_some() {
            return Some(PAPER);
        }
        let thing = if size >= 5 {
            THINGS.iter().find(|(c, _)| *c == here).and_then(|(_, rows)| shape(rows, 5))
        } else {
            SMALL.iter().find(|(c, _)| *c == here).and_then(|(_, rows)| shape(rows, 3))
        };
        Some(thing.unwrap_or(color))
    }

    /// The star glows, so that you find it at a glance.
    fn draw_star_light(&self, canvas: &mut Canvas, middle: impl Fn(f32, f32) -> (f32, f32), size: i32, clock: f32) {
        for (y, row) in self.room.iter().enumerate() {
            for x in row.iter().enumerate().filter(|(_, c)| **c == '*').map(|(x, _)| x) {
                let (cx, cy) = middle(x as f32, y as f32);
                let far = size as f32 * (1.3 + (clock * 3.0).sin() * 0.15);
                for dy in -(far as i32)..=far as i32 {
                    for dx in -(far as i32)..=far as i32 {
                        let away = (dx as f32).hypot(dy as f32) / far;
                        canvas.blend(cx as i32 + dx, cy as i32 + dy, (255, 210, 100), (1.0 - away).max(0.0).powi(2) * 0.5);
                    }
                }
            }
        }
    }

    /// Two letters for each tile, for a window where nothing else fits.
    fn draw_signs(&self, scenery: Scenery, buf: &mut Buffer, area: Rect, clock: f32) {
        use crate::pixels::color;
        let wide = self.room.iter().map(Vec::len).max().unwrap_or(0) as u16 * 2;
        let left = area.x + area.width.saturating_sub(wide) / 2;
        let top = area.y + area.height.saturating_sub(self.room.len() as u16) / 2;
        let glow = color(mix((200, 150, 60), (255, 230, 140), (clock * 4.0).sin() * 0.5 + 0.5));
        for (y, row) in self.room.iter().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                let at = (left + x as u16 * 2, top + y as u16);
                if at.0 + 1 >= area.right() || at.1 >= area.bottom() {
                    continue;
                }
                let floor = if (x + y) % 2 == 0 { mix(scenery.ground, (14, 8, 20), 0.12) } else { scenery.ground };
                let (text, front, back) = match tile {
                    '#' => ("  ", paint::NIGHT, mix(scenery.stone, (14, 8, 20), 0.25)),
                    '>' => ("▐▶", paint::NIGHT, EYES),
                    '<' => ("◀▌", paint::NIGHT, EYES),
                    '^' => ("▲▲", paint::NIGHT, EYES),
                    'v' => ("▼▼", paint::NIGHT, EYES),
                    '*' => ("★ ", glow, floor),
                    'a' => ("o╼", paint::BLUE, floor),
                    'b' => ("o╼", paint::RED, floor),
                    // Notes on the floor: left, right, and one that nobody can read.
                    'l' => ("le", paint::NIGHT, (226, 218, 200)),
                    'r' => ("ri", paint::NIGHT, (226, 218, 200)),
                    'x' => ("~~", paint::NIGHT, (196, 186, 170)),
                    '0'..='9' => (NUMBER_SIGNS[*tile as usize - '0' as usize], paint::NIGHT, PAPER),
                    // A hole in the floor, and a carpet.
                    'o' => ("◖◗", paint::EDGE, (14, 10, 18)),
                    'c' => ("░░", paint::RED, (128, 44, 58)),
                    'A' => ("▒▒", paint::BLUE, (40, 60, 110)),
                    'B' => ("▒▒", paint::RED, (110, 40, 40)),
                    ' ' => continue,
                    _ => ("  ", paint::NIGHT, floor),
                };
                for (i, letter) in text.chars().enumerate() {
                    buf[(at.0 + i as u16, at.1)].set_char(letter).set_style(paint::bold(front)).set_bg(color(back));
                }
            }
        }
    }
}

/// A block of stone with a face. From behind you only see the block.
fn draw_golem(canvas: &mut Canvas, sprites: &HashMap<String, Sprite>, at: (f32, f32), looks: Pos, size: i32, clock: f32) {
    let blink = clock % 3.7 < 0.12;
    let (x, y) = (at.0.floor(), at.1.floor());
    let (steel, shade) = ((154, 164, 189), (93, 102, 132));
    if size < 5 {
        for (dx, dy) in (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy))) {
            canvas.put(x as i32 + dx, y as i32 + dy, if dy == 1 { shade } else { steel });
        }
        let eyes: &[(i32, i32)] = match looks {
            (1, 0) => &[(1, 0)],
            (-1, 0) => &[(-1, 0)],
            (0, 1) => &[(-1, 0), (1, 0)],
            _ => &[],
        };
        for (dx, dy) in eyes {
            canvas.put(x as i32 + dx, y as i32 + dy, if blink { shade } else { EYES });
        }
        return;
    }
    let Some(sprite) = sprites.get(if size >= 8 { "map-golem" } else { "mini-golem" }) else { return };
    let ground = y + (sprite.height as f32 / 2.0).ceil();
    let place = Place::new(x + 0.5, ground, 1.0);
    canvas.outline(sprite, place, 0.5);
    // The picture has its eyes in front. They go, and come back where it looks.
    canvas.sprite(sprite, place, &|c| if c == EYES { steel } else { c });
    let (row, half) = if size >= 8 { (ground - sprite.height as f32 + 2.0, 2.0) } else { (ground - sprite.height as f32 + 1.0, 1.0) };
    let eyes: &[f32] = match looks {
        (1, 0) => &[0.0, 1.0],
        (-1, 0) => &[-1.0, 0.0],
        (0, 1) => &[-1.0, 1.0],
        _ => &[],
    };
    for side in eyes {
        canvas.put((x + side * half) as i32, row as i32, if blink { shade } else { EYES });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: &str = "#####\n#>.*#\n#####\n";

    #[test]
    fn it_walks_leaves_prints_and_finds_the_star() {
        let mut walk = Walk::new(ROOM);
        walk.step("#####\n#.>*#\n#####\n");
        assert_eq!(walk.prints, [(1, 1)]);
        assert_eq!(walk.noises.len(), 1, "you hear a step");
        walk.step("#####\n#.v*#\n#####\n");
        assert_eq!(walk.prints.len(), 1, "a turn isn't a step");
        walk.step("#####\n#..>#\n#####\n");
        assert!(walk.done.is_some());
        for _ in 0..40 {
            walk.tick(0.02);
        }
        assert_eq!(walk.shown, (3.0, 1.0));
        walk.step("######\n#>..*#\n######\n");
        assert!(walk.prints.is_empty() && walk.done.is_none(), "nobody has been in the next room yet");
    }

    /// Whatever a puzzle puts into a room, you can see it, in any window.
    #[test]
    fn everything_in_every_room_can_be_seen() {
        let sprites = crate::pixels::load();
        for tile in ['*', 'a', 'b', 'l', 'r', 'x', 'o', 'c', 'A', 'B', '0', '5', '9'] {
            for (width, height) in [(10, 3), (15, 5), (31, 12), (38, 21), (110, 18), (200, 40)] {
                let area = Rect::new(0, 0, width, height);
                let picture = |text: &str| {
                    let mut buf = Buffer::empty(area);
                    Walk::new(text).draw(&sprites, Scenery::default(), &mut buf, area, 1.0);
                    buf
                };
                let with = picture(&format!("#####\n#>.{tile}#\n#####\n"));
                assert_ne!(with, picture("#####\n#>..#\n#####\n"), "{tile} looks like nothing at {width} by {height}");
            }
        }
    }

    /// A new kind of tile in a puzzle needs a picture here too, or it would look like bare ground.
    #[test]
    fn every_tile_in_the_floor_files_has_a_picture() {
        let known = |c: char| "#.> <^v*ablrxocAB".contains(c) || c.is_ascii_digit();
        let game = crate::game::Game::new(None, crate::rng::Rng::new(1)).unwrap();
        for fight in game.floors.iter().flat_map(|f| &f.fights) {
            let maps = std::iter::once(&fight.map).chain(fight.again.iter().filter_map(|a| a.map.as_ref()));
            for tile in maps.flat_map(|m| m.chars()).filter(|c| !c.is_whitespace()) {
                assert!(known(tile), "{}: nobody has drawn a {tile}", fight.name);
            }
        }
    }

    /// One of the maps on floor one ends with its star, and it stood in a hole in the wall.
    #[test]
    fn a_room_has_a_wall_all_around() {
        let game = crate::game::Game::new(None, crate::rng::Rng::new(1)).unwrap();
        for fight in game.floors.iter().flat_map(|f| &f.fights) {
            for map in std::iter::once(&fight.map).chain(fight.again.iter().filter_map(|a| a.map.as_ref())) {
                let walk = Walk::new(map);
                for (y, row) in walk.room.iter().enumerate() {
                    for x in (0..row.len()).filter(|x| !matches!(row[*x], '#' | ' ')) {
                        let (x, y) = (x as i32, y as i32);
                        let around = [(0, 1), (0, -1), (1, 0), (-1, 0)].map(|(dx, dy)| walk.tile(x + dx, y + dy));
                        assert!(!around.contains(&' '), "{}: a hole in the wall at {x}, {y}", fight.name);
                    }
                }
            }
        }
    }

    #[test]
    fn you_see_where_it_looks() {
        let sprites = crate::pixels::load();
        for (width, height) in [(15, 5), (38, 21), (110, 18)] {
            let area = Rect::new(0, 0, width, height);
            let mut all: Vec<Buffer> = Vec::new();
            for golem in ['>', '<', '^', 'v'] {
                let mut buf = Buffer::empty(area);
                Walk::new(&format!("#####\n#...#\n#.{golem}.#\n#...#\n#####\n")).draw(&sprites, Scenery::default(), &mut buf, area, 1.0);
                assert!(!all.contains(&buf), "{golem} looks the same as another one");
                all.push(buf);
            }
        }
    }
}
