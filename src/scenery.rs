//! What a floor looks like: the colours of its map, and the wall behind a fight.
//!
//! A floor file says which wall it wants and in which two colours. Everything else follows from
//! that, so a new floor looks like a place of its own with four lines of text.

use crate::pixels::{Rgb, mix};
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Wall {
    /// Big rough stones.
    #[default]
    Stones,
    /// Columns, and a banner between them.
    Columns,
    /// Shelves full of files.
    Shelves,
    /// A rail with hooks, and what people left on them.
    Hooks,
    /// Tiles, and a belt with plates on it that never stops.
    Tiles,
    /// Heavy curtains, and a light that wanders about on them.
    Curtains,
    /// Striped wallpaper, and doors with numbers. Behind some of them, somebody is still awake.
    Wallpaper,
    /// Racks up to the ceiling, and a box on every inch of them. Now and then somebody looks out of one.
    Boxes,
    /// Spools of thread on their rails, row above row, and some of them are always turning.
    Spools,
    /// A platform at night. Behind the arches there are stars, and now and then a train goes by.
    Platform,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenery {
    pub wall: Wall,
    /// The walls in full light.
    #[serde(deserialize_with = "color")]
    pub stone: Rgb,
    /// The ground in full light.
    #[serde(deserialize_with = "color")]
    pub ground: Rgb,
}

/// The first floor's, and what you see where there's no floor at all.
impl Default for Scenery {
    fn default() -> Self {
        Self { wall: Wall::Stones, stone: (146, 108, 90), ground: (71, 48, 43) }
    }
}

/// Reads a colour such as `"926c5a"`.
fn color<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Rgb, D::Error> {
    let text = String::deserialize(from)?;
    crate::gear::hex(&text).ok_or_else(|| serde::de::Error::custom(format!("{text} isn't a colour like 926c5a")))
}

/// The same number for the same place, every time: which file stands here, and how tall is it?
fn dice(x: i32, y: i32) -> u32 {
    let n = (x as u32).wrapping_mul(374761393).wrapping_add((y as u32).wrapping_mul(668265263));
    let n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    n ^ (n >> 16)
}

const NIGHT: Rgb = (20, 15, 28);

/// In a hotel: how many dots there are from one door to the next, and how high a door is as a part of the wall.
pub const DOOR_EVERY: f32 = 30.0;
pub const DOOR_HIGH: f32 = 0.7;

impl Scenery {
    /// A stage has a light that follows whoever matters right now. And people who clap.
    pub fn is_stage(&self) -> bool {
        self.wall == Wall::Curtains
    }

    /// Somebody sleeps behind these walls, or tries to.
    pub fn is_hotel(&self) -> bool {
        self.wall == Wall::Wallpaper
    }

    /// Everything in here stands on a shelf, and not very safely.
    pub fn is_storeroom(&self) -> bool {
        self.wall == Wall::Boxes
    }

    /// Spools up to the ceiling, and none of them is tied to anything.
    pub fn is_station(&self) -> bool {
        self.wall == Wall::Platform
    }

    pub fn is_mill(&self) -> bool {
        self.wall == Wall::Spools
    }

    /// Where a lamp can hang that should be about `x` dots from the left. Nobody screws one onto a door or a flag.
    pub fn lamp_near(&self, x: f32) -> f32 {
        match self.wall {
            Wall::Wallpaper => ((x / DOOR_EVERY).round() * DOOR_EVERY).max(4.0),
            Wall::Columns => ((x - 3.0) / 26.0).round().max(0.0) * 26.0 + 3.0,
            _ => x,
        }
    }

    /// One dot of the wall behind a fight. `x` and `y` are counted in the dots of the monsters,
    /// `high` is where the wall ends and the ground begins, and `glow` is how much light there is.
    pub fn dot(&self, x: f32, y: f32, high: f32, glow: f32, clock: f32) -> Rgb {
        let wall = mix(self.stone, (16, 10, 22), 0.52);
        if y >= high {
            let ground = mix(self.ground, (255, 236, 200), 0.12);
            let odd = match self.wall {
                Wall::Tiles => (x / 6.0) as i32 % 2 == 0,
                // The boards of a stage, with a gap between them.
                Wall::Curtains => x % 7.0 < 0.5,
                // A long carpet, with a border.
                Wall::Wallpaper => (y - high) as i32 == 1 || (x + (y - high) * 1.6).rem_euclid(9.0) < 1.0,
                // Long boards, and yellow lines that show you where to queue.
                Wall::Boxes => ((y - high) * 0.5).rem_euclid(3.0) < 0.5,
                // A white line. Please stay behind it.
                Wall::Platform => (y - high) as i32 == 1 || x.rem_euclid(9.0) < 0.5,
                // Boards the other way round, and a bit of thread here and there.
                Wall::Spools => (x + (y - high) * 0.6).rem_euclid(8.0) < 0.5 || dice(x as i32 / 3, (y - high) as i32).is_multiple_of(23),
                _ => false,
            };
            return mix((36, 27, 37), if odd { mix(ground, (20, 12, 18), 0.35) } else { ground }, glow);
        }
        let color = match self.wall {
            Wall::Stones => {
                let row = (y / 6.0) as i32;
                let along = x + if row % 2 == 0 { 0.0 } else { 6.0 };
                if y % 6.0 < 0.5 || along % 12.0 < 0.5 { mix(wall, (12, 9, 17), 0.35) } else { wall }
            }
            Wall::Columns => columns(x, y, high, wall),
            Wall::Shelves => shelves(x, y, wall),
            Wall::Hooks => hooks(x, y, high, wall),
            Wall::Tiles => tiles(x, y, high, wall, clock),
            Wall::Curtains => curtains(x, y, high, wall, clock),
            Wall::Wallpaper => wallpaper(x, y, high, wall, clock),
            Wall::Boxes => boxes(x, y, high, wall, clock),
            Wall::Spools => spools(x, y, high, wall, clock),
            Wall::Platform => platform(x, y, high, wall, clock),
        };
        mix(mix(NIGHT, color, 0.16), color, glow)
    }
}

fn columns(x: f32, y: f32, high: f32, wall: Rgb) -> Rgb {
    let along = x.rem_euclid(26.0);
    let from_ground = high - y;
    if along < 6.0 {
        // Round: bright in the middle, dark at the edges. And a foot to stand on.
        let round = 1.0 - ((along - 2.4) / 3.6).abs();
        return if from_ground < 1.5 { mix(wall, (255, 255, 255), 0.12) } else { mix(mix(wall, (8, 6, 14), 0.45), mix(wall, (255, 255, 255), 0.16), round) };
    }
    let banner = (along - 16.0).abs();
    let end = high * 0.62 - banner * 0.7;
    if banner < 3.6 && y < end {
        return if banner > 2.8 || y > end - 1.2 { mix(wall, (150, 116, 60), 0.6) } else { mix(wall, (112, 38, 58), 0.62) };
    }
    if from_ground < 4.0 { mix(wall, (8, 6, 14), 0.28) } else { mix(wall, (8, 6, 14), 0.42) }
}

fn shelves(x: f32, y: f32, wall: Rgb) -> Rgb {
    let (row, inside) = ((y / 8.0) as i32, y % 8.0);
    if inside >= 7.0 {
        return mix(wall, (255, 220, 170), 0.12);
    }
    if x.rem_euclid(30.0) < 1.0 {
        return mix(wall, (255, 220, 170), 0.05);
    }
    let back = mix(wall, (8, 6, 12), 0.62);
    let (file, across) = ((x / 2.0) as i32, x % 2.0);
    let roll = dice(file, row);
    let tall = 3.0 + (roll % 4) as f32;
    if roll % 9 < 2 || 7.0 - inside > tall {
        return back;
    }
    let color = [(120, 104, 82), (72, 96, 100), (118, 62, 56), (96, 84, 116), (130, 112, 64)][roll as usize / 16 % 5];
    let color = mix(mix(color, wall, 0.35), (8, 6, 12), if across < 0.5 { 0.45 } else { 0.18 });
    // A small label on the back of some of them.
    if roll.is_multiple_of(5) && (3.0..4.0).contains(&(7.0 - inside)) { mix(color, (230, 220, 200), 0.4) } else { color }
}

fn hooks(x: f32, y: f32, high: f32, wall: Rgb) -> Rgb {
    let back = if x.rem_euclid(5.0) < 0.5 { mix(wall, (8, 6, 14), 0.5) } else { mix(wall, (8, 6, 14), 0.34) };
    let rail = high * 0.22;
    if (rail..rail + 1.0).contains(&y) {
        return mix(wall, (200, 160, 110), 0.3);
    }
    // Boxes on the ground, some of them on top of each other.
    let (stack, across) = ((x / 9.0) as i32, x % 9.0);
    let boxes = (dice(stack, 3) % 3) as f32 * 4.0;
    let up = high - y;
    if up <= boxes && across < 8.0 {
        let edge = !(0.5..=7.4).contains(&across) || up % 4.0 < 0.5;
        return mix(mix((112, 84, 54), wall, 0.3), (10, 7, 14), if edge { 0.6 } else { 0.32 });
    }
    // One hook every seven dots, and usually something on it.
    let (hook, off) = ((x / 7.0) as i32, x % 7.0 - 3.5);
    let (roll, down) = (dice(hook, 1), y - rail - 1.0);
    if down < 0.0 {
        return back;
    }
    let color = [(120, 60, 60), (64, 90, 128), (124, 104, 58), (86, 64, 110), (66, 104, 84)][roll as usize / 8 % 5];
    let color = mix(mix(color, wall, 0.25), (10, 7, 14), 0.12);
    let on = match roll % 5 {
        // A coat, an umbrella, a hat, a scarf, and nothing.
        0 => (0.0..high * 0.36).contains(&down) && off.abs() < 1.2 + (down * 0.32).min(1.8),
        1 => down < high * 0.34 && off.abs() < 1.3 - (down / (high * 0.34)) * 1.0,
        2 => (0.5..2.5).contains(&down) && off.abs() < if down > 1.4 { 2.8 } else { 1.6 },
        3 => down < high * 0.3 && (off + (down * 0.9).sin() * 0.5).abs() < 0.9,
        _ => down < 1.0 && off.abs() < 0.5,
    };
    if on { color } else { back }
}

fn tiles(x: f32, y: f32, high: f32, wall: Rgb, clock: f32) -> Rgb {
    // The belt, and the plates that ride on it, from right to left.
    let belt = high * 0.4;
    if (belt..belt + 1.5).contains(&y) {
        let link = (x + clock * 5.0).rem_euclid(4.0) < 0.7;
        return if link { mix(wall, (8, 6, 12), 0.65) } else { mix((74, 70, 86), (8, 6, 12), 0.35) };
    }
    let (plate, across) = (((x + clock * 5.0) / 13.0).floor() as i32, (x + clock * 5.0).rem_euclid(13.0) - 6.0);
    let (roll, up) = (dice(plate, 7), belt - y);
    if (0.0..1.0).contains(&up) && across.abs() < 3.2 {
        return mix((196, 190, 200), (16, 10, 20), 0.42);
    }
    let food = [(170, 96, 60), (110, 140, 70), (176, 140, 72), (160, 70, 74)][roll as usize / 8 % 4];
    let round = (across / 2.3).powi(2) + ((up - 1.0) / 2.4).powi(2);
    if roll % 5 > 0 && up >= 1.0 && round < 1.0 {
        return mix(food, (16, 10, 20), if across < -0.6 { 0.3 } else { 0.45 });
    }
    let under = y > belt;
    let base = if under { mix(wall, (8, 6, 14), 0.3) } else { mix(wall, (8, 6, 14), 0.46) };
    if y % 4.0 < 0.5 || x % 4.0 < 0.5 {
        return mix(base, (8, 6, 14), 0.22);
    }
    // One row in another colour, as every old kitchen has.
    if ((belt + 5.0) / 4.0) as i32 == (y / 4.0) as i32 { mix(base, (50, 110, 116), 0.4) } else { base }
}

fn curtains(x: f32, y: f32, high: f32, wall: Rgb, clock: f32) -> Rgb {
    let gold = mix((214, 164, 74), (16, 10, 20), 0.42);
    // At the top hangs a short one, in bows, with a gold edge.
    let bow = (x * std::f32::consts::PI / 15.0).sin().abs();
    let edge = high * 0.12 + 2.6 * bow;
    if y < edge {
        let round = 0.5 + 0.5 * ((y + bow * 3.0) * 1.9).sin();
        return if y > edge - 0.8 { gold } else { mix(mix(wall, (8, 4, 12), 0.35), mix(wall, (255, 180, 160), 0.1), round) };
    }
    let up = high - y;
    // Folds: some wide, some narrow, and they move a little, because somebody's behind there.
    let sway = (clock * 0.7 + x * 0.13).sin() * 0.35 * (y / high);
    let fold = (((x + sway) * 1.05).sin() * 0.6 + ((x + sway) * 0.41 + 1.3).sin() * 0.4) * 0.5 + 0.5;
    let cloth = mix(mix(wall, (8, 4, 12), 0.62), mix(wall, (255, 180, 160), 0.06), fold);
    if (1.0..2.2).contains(&up) {
        return mix(cloth, gold, 0.35 + 0.5 * fold);
    }
    let cloth = if up < 1.0 { mix(cloth, (8, 4, 12), 0.5) } else { cloth };
    // Somebody up there is trying out the light.
    let (dx, dy) = (x - 26.0 - 20.0 * (clock * 0.31).sin(), y - high * (0.5 + 0.12 * (clock * 0.53).cos()));
    let far = (dx * dx + dy * dy * 1.3).sqrt() / 7.0;
    mix(cloth, (255, 214, 160), 0.2 * (1.0 - far).clamp(0.0, 0.35) / 0.35)
}

/// Racks full of boxes. Every one has another size, another colour, and a ticket on it.
fn boxes(x: f32, y: f32, high: f32, wall: Rgb, clock: f32) -> Rgb {
    const COLORS: [Rgb; 6] = [(196, 152, 96), (178, 132, 84), (96, 122, 168), (150, 92, 98), (112, 142, 104), (208, 172, 118)];
    let dark = mix(mix(wall, (8, 4, 12), 0.7), (20, 12, 30), 0.3);
    let up = high - y;
    // A rack is 34 dots wide, with a post on each side.
    let (rack, across) = ((x / 34.0).floor() as i32, x.rem_euclid(34.0));
    let level = high / 4.0;
    let (row, in_row) = ((up / level).floor() as i32, up.rem_euclid(level));
    if across < 1.6 {
        return mix(wall, (8, 4, 12), 0.25);
    }
    if in_row < 1.0 {
        return mix(wall, (255, 230, 200), 0.06);
    }
    // Two or three boxes on each board.
    let mut left = 2.5;
    for n in 0.. {
        let seed = rack * 13 + row * 5 + n * 3;
        let wide = 7.0 + dice(seed, 1) as f32 % 6.0;
        let tall = level * (0.5 + (dice(seed, 2) % 4) as f32 * 0.11);
        if left + wide > 33.0 {
            break;
        }
        if (left..left + wide).contains(&across) && in_row < 1.0 + tall {
            let (dx, dy) = (across - left, in_row - 1.0);
            let own = mix(COLORS[dice(seed, 3) as usize % COLORS.len()], (18, 10, 30), 0.52);
            // Behind the slot of a few of them it's dark, and sometimes there's a pair of eyes.
            let peeks = dice(seed, 4).is_multiple_of(5) && (clock * 0.35 + seed as f32 * 0.7).sin() > 0.2 && (clock * 1.9 + seed as f32).sin() > -0.93;
            let slot = (dy - tall * 0.62).abs() < 0.8 && (dx - wide / 2.0).abs() < 2.6;
            return match () {
                _ if slot && peeks && ((dx - wide / 2.0).abs() - 1.4).abs() < 0.6 => (150, 142, 96),
                _ if slot => mix(own, (8, 4, 12), 0.6),
                _ if dx < 0.8 || dy > tall - 0.9 => mix(own, (255, 232, 200), 0.14),
                _ if dx > wide - 0.9 => mix(own, (8, 4, 12), 0.35),
                // The ticket.
                _ if (1.2..3.4).contains(&dy) && (wide - 4.0..wide - 1.4).contains(&dx) => mix(own, (240, 230, 205), 0.3),
                _ => own,
            };
        }
        left += wide + 0.8 + (dice(seed, 5) % 3) as f32;
    }
    dark
}

/// Iron arches, and behind them the night: stars, hills, and every so often a train with light in its windows.
fn platform(x: f32, y: f32, high: f32, wall: Rgb, clock: f32) -> Rgb {
    let up = high - y;
    let iron = mix(wall, (8, 6, 16), 0.42);
    if up < 2.0 {
        // The edge of the platform on the other side.
        return if up < 1.0 { mix(wall, (8, 6, 16), 0.5) } else { mix(wall, (230, 214, 170), 0.12) };
    }
    const EVERY: f32 = 32.0;
    let across = x.rem_euclid(EVERY) - EVERY / 2.0;
    let off = across.abs();
    let top = high * 0.12;
    // An arch from pillar to pillar, with a thinner one in it.
    let arch = top + (off / (EVERY / 2.0)).powi(4) * high * 0.42;
    if off > EVERY / 2.0 - 1.2 || y < arch {
        return if y > arch - 1.0 || off > EVERY / 2.0 - 0.6 { mix(iron, (255, 230, 200), 0.08) } else { iron };
    }
    let number = (x / EVERY).floor() as i32;
    // In some of the others you see the moon, and in some a signal that can't make up its mind.
    if number % 4 == 1 {
        let (dx, dy) = ((across + 4.0).floor(), (y - high * 0.42).floor());
        let far = (dx * dx + dy * dy).sqrt();
        if far < 3.7 {
            let spot = [(-1.0, -1.0), (1.0, 1.0), (2.0, -1.0), (-1.0, 2.0)].contains(&(dx, dy));
            return if spot { (206, 198, 188) } else { (250, 242, 214) };
        }
        if far < 6.5 && up > high * 0.3 {
            return mix((72, 74, 112), (22, 26, 58), ((far - 3.7) / 2.8).min(1.0));
        }
    }
    if number % 4 == 3 && up < high * 0.44 {
        let (dx, from_top) = ((across - 5.0).floor(), high * 0.44 - up);
        if (0.0..1.0).contains(&dx) && from_top > 5.0 {
            return (34, 32, 48);
        }
        if (-1.0..2.0).contains(&dx) && from_top <= 6.0 {
            let red = clock.rem_euclid(17.0) < 11.0;
            return match from_top.floor() as i32 {
                1 if dx == 0.0 => if red { (226, 82, 72) } else { (74, 36, 42) },
                4 if dx == 0.0 => if red { (32, 60, 46) } else { (104, 206, 122) },
                _ => (34, 32, 48),
            };
        }
    }
    // The clock hangs in every second arch, and it's always a bit before four.
    if number % 2 == 0 {
        let (dx, dy) = (across, y - arch.max(top) - 4.6);
        let far = (dx * dx + dy * dy).sqrt();
        if far < 3.6 {
            let hand = (dx.abs() < 0.5 && (-2.2..0.6).contains(&dy)) || (dy.abs() < 0.5 && (-0.6..1.9).contains(&dx) && dy >= -0.5);
            return match () {
                _ if far > 2.9 => mix(iron, (0, 0, 0), 0.3),
                _ if hand => (24, 20, 34),
                _ => mix((214, 206, 180), (30, 26, 50), 0.46),
            };
        }
        if dx.abs() < 0.5 && dy < 0.0 {
            return iron;
        }
    }
    // The train needs half a minute from one end to the other, and then for a while there's none.
    let nose = (clock * 9.0).rem_euclid(420.0) - 60.0;
    let on = nose - x;
    let body = high * 0.2;
    if (0.0..110.0).contains(&on) && (2.0..2.0 + body).contains(&up) {
        let (car, part) = ((on / 22.0) as i32, on.rem_euclid(22.0));
        if part < 1.0 {
            return (12, 9, 20);
        }
        let window = part.rem_euclid(5.0) > 1.6 && (2.0 + body * 0.42..2.0 + body * 0.82).contains(&up);
        let paint = [(96, 44, 58), (44, 66, 92), (60, 82, 62)][car as usize % 3];
        // Somebody's asleep behind one of them.
        return if window && !dice(car * 5 + (part / 5.0) as i32, 9).is_multiple_of(5) { (182, 142, 76) } else { paint };
    }
    // Hills, and above them the sky.
    let hill = high * (0.2 + 0.05 * (x * 0.07).sin() + 0.03 * (x * 0.19 + 1.0).sin());
    if up < hill {
        return if dice(x as i32, y as i32).is_multiple_of(97) { (150, 124, 70) } else { (17, 18, 34) };
    }
    let sky = mix((22, 26, 58), (12, 12, 30), (up / high).clamp(0.0, 1.0));
    let star = dice(x as i32 * 3 + 1, y as i32 * 7 + 2);
    if star.is_multiple_of(41) {
        let blink = 0.5 + 0.5 * (clock * 1.3 + star as f32).sin();
        return mix(sky, (226, 226, 240), 0.2 + 0.3 * blink);
    }
    sky
}

/// Spools on their rails. From each of them a thread runs down behind the next rail, and those that
/// are at work have a light patch that goes round and round.
fn spools(x: f32, y: f32, high: f32, wall: Rgb, clock: f32) -> Rgb {
    const COLORS: [Rgb; 6] = [(196, 84, 92), (92, 128, 186), (206, 160, 84), (104, 152, 112), (150, 104, 168), (190, 186, 178)];
    let back = mix(mix(wall, (8, 4, 12), 0.68), (24, 14, 30), 0.25);
    let up = high - y;
    if up < 2.0 {
        return mix(wall, (8, 4, 12), 0.35);
    }
    let level = high / 3.0;
    let (row, down) = ((y / level).floor() as i32, y.rem_euclid(level));
    // The rail that they all hang on.
    if (level * 0.14..level * 0.14 + 0.9).contains(&down) {
        return mix(wall, (255, 226, 190), 0.1);
    }
    let shift = if row % 2 == 0 { 0.0 } else { 5.5 };
    let (n, across) = (((x + shift) / 11.0).floor() as i32, (x + shift).rem_euclid(11.0) - 5.5);
    let seed = n * 7 + row * 31;
    let own = mix(COLORS[dice(seed, 3) as usize % COLORS.len()], (18, 10, 30), 0.55);
    let (top, end) = (level * 0.24, level * (0.62 + (dice(seed, 5) % 3) as f32 * 0.07));
    // One in nine is empty: only the wood is left.
    let empty = dice(seed, 6).is_multiple_of(9);
    if (top..end).contains(&down) {
        let edge = down < top + 1.2 || down > end - 1.2;
        if edge && across.abs() < 3.9 {
            return mix(mix((150, 108, 72), wall, 0.2), (12, 8, 16), if across > 2.4 { 0.56 } else { 0.42 });
        }
        let thick = if empty { 1.1 } else { 3.0 };
        if across.abs() < thick {
            let body = if empty { mix((120, 86, 58), (12, 8, 16), 0.5) } else { own };
            // At work: the light patch goes round.
            let turns = !empty && dice(seed, 7) % 3 < 2;
            let light = if turns { (clock * (2.0 + (dice(seed, 8) % 4) as f32) + seed as f32).sin() * thick } else { -1.6 };
            let shade = if (across - light).abs() < 0.8 { mix(body, (255, 240, 220), 0.16) } else { body };
            return if (down * 1.0) as i32 % 2 == 0 { shade } else { mix(shade, (10, 6, 16), 0.2) };
        }
        return back;
    }
    // Its thread, straight down, with a little wobble in it.
    let wobble = (clock * 6.0 + seed as f32 + down).sin() * 0.25;
    if down >= end && !empty && (across - 2.0 + wobble).abs() < 0.45 {
        return mix(own, (255, 240, 220), 0.08);
    }
    back
}

/// A corridor in a hotel, door after door. Who looks out of them is in `guests.rs`.
fn wallpaper(x: f32, y: f32, high: f32, wall: Rgb, clock: f32) -> Rgb {
    let gold = (150, 118, 58);
    let up = high - y;
    let (number, across) = ((x / DOOR_EVERY).floor() as i32, x.rem_euclid(DOOR_EVERY) - DOOR_EVERY / 2.0);
    let top = high * DOOR_HIGH;
    if across.abs() < 6.0 && up < top {
        let wood = (78, 48, 40);
        let awake = !dice(number, 5).is_multiple_of(3);
        // Whoever's still awake walks up and down behind the door, so the light goes on and off a little.
        let steps = (clock * 0.9 + number as f32 * 2.1).sin() * 6.0;
        return match () {
            _ if across.abs() > 5.0 || up > top - 1.0 => mix(wood, (255, 220, 180), 0.16),
            _ if up < 1.0 && awake && (across - steps).abs() > 1.5 => (182, 134, 66),
            _ if up < 1.0 => mix(wood, (8, 4, 12), 0.6),
            // The number, and the knob.
            _ if (across.abs() < 1.6) && (top - 4.2..top - 2.6).contains(&up) => gold,
            _ if (3.2..4.4).contains(&across) && (up - top * 0.42).abs() < 0.8 => gold,
            _ if across.abs() < 3.6 && ((up - top * 0.24).abs() < 0.5 || (up - top * 0.58).abs() < 0.5) => mix(wood, (8, 4, 12), 0.35),
            _ => wood,
        };
    }
    // Wood up to the hip, and a rail on top of it.
    if up < high * 0.26 {
        let wood = mix(mix(wall, (70, 44, 38), 0.75), (8, 4, 12), 0.2);
        return match () {
            _ if up > high * 0.26 - 1.0 => mix(wood, (255, 220, 180), 0.22),
            _ if up < 1.0 || x % 6.0 < 0.5 => mix(wood, (8, 4, 12), 0.35),
            _ => wood,
        };
    }
    // Stripes, and a small flower in every other one.
    let stripe = (x / 4.0).floor() as i32;
    let paper = if stripe % 2 == 0 { wall } else { mix(wall, (8, 4, 12), 0.22) };
    let (fx, fy) = (x.rem_euclid(8.0) - 2.0, (y + (stripe / 2 % 2) as f32 * 3.5).rem_euclid(7.0) - 3.5);
    if fx.abs() + fy.abs() < 1.1 { mix(paper, (230, 170, 150), 0.32) } else { paper }
}

#[cfg(test)]
mod tests {
    use crate::content;

    #[test]
    fn every_floor_looks_like_a_place_of_its_own() {
        let floors = content::load().unwrap();
        for (i, a) in floors.iter().enumerate() {
            for b in &floors[i + 1..] {
                assert!(a.scenery != b.scenery, "floors {} and {} look the same", a.number, b.number);
            }
        }
    }

    /// The wall may be pretty, but the monster stands in front of it. So it stays dark.
    #[test]
    fn no_wall_outshines_a_monster() {
        for floor in content::load().unwrap() {
            for (x, y) in (0..160).flat_map(|x| (0..40).map(move |y| (x as f32 / 2.0, y as f32 / 2.0))) {
                let (r, g, b) = floor.scenery.dot(x, y, 18.0, 1.0, 1.3);
                assert!(r as u32 + g as u32 + b as u32 <= 400, "floor {}: ({r}, {g}, {b}) at {x}, {y}", floor.number);
            }
        }
    }
}
