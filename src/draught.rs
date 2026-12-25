//! What's in the air of a place. A cellar drips. In an archive a sheet of paper comes down now and then, and a kitchen
//! steams. It's never in front of anybody, and it never means anything.
//!
//! Nothing is remembered here: from the time alone follows where every speck is, so the same second always looks the same.

use crate::pixels::{Canvas, Rgb};
use crate::scenery::Wall;
use std::f32::consts::{PI, TAU};

/// One dot in the air, counted in the dots of the monsters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Speck {
    pub x: f32,
    pub y: f32,
    pub color: Rgb,
    pub there: f32,
}

/// Everything that floats, falls or rises. `wide` and `high` are the wall, in the dots of the monsters.
pub fn specks(wall: Wall, wide: f32, high: f32, clock: f32) -> Vec<Speck> {
    let mut all = Vec::new();
    let mut dot = |x: f32, y: f32, color: Rgb, there: f32| {
        if y >= 0.0 && y <= high + 0.5 && there > 0.02 {
            all.push(Speck { x: x.floor(), y: y.floor(), color, there: there.min(1.0) });
        }
    };
    match wall {
        // A drop hangs there, lets go, and splashes.
        Wall::Stones => {
            for i in 0..(wide / 26.0) as i32 + 1 {
                let (t, n) = turn(clock, i, 5.2);
                let x = wide * own(n, i, 1);
                let (hangs, falls) = (1.6, (2.0 * high / 70.0).sqrt());
                let blue = (126, 164, 190);
                match t {
                    t if t < hangs => dot(x, 0.0, blue, t / hangs * 0.8),
                    t if t < hangs + falls => (0..2).for_each(|tail| dot(x, 35.0 * (t - hangs).powi(2) - tail as f32, blue, 0.8 - tail as f32 * 0.35)),
                    t => {
                        let p = (t - hangs - falls) / 0.3;
                        for side in [-1.0, 1.0] {
                            dot(x + side * (0.6 + p * 2.4), high - (p * PI).sin() * 2.2, blue, (1.0 - p) * 0.8);
                        }
                    }
                }
            }
        }
        // One sheet at a time, from side to side, and never in a hurry.
        Wall::Shelves => {
            for i in 0..(wide / 60.0) as i32 + 1 {
                let (t, n) = turn(clock, i, 11.0);
                let falls = t / 6.5;
                let sway = (t * 1.9).sin();
                let (x, y) = (wide * own(n, i, 1) + sway * 5.0, falls * high + sway.abs() * -1.6);
                let (paper, dark) = ((206, 198, 178), (150, 142, 128));
                let lies = ((8.0 - t) / 1.5).clamp(0.0, 1.0) * 0.6;
                if falls < 1.0 {
                    // It's flat when it glides, and you see all of it when it turns.
                    for dx in 0..3 {
                        dot(x + dx as f32, y + if dx == 1 { 0.0 } else { sway * (dx - 1) as f32 * 0.8 }, paper, 0.62);
                    }
                    if sway.abs() < 0.5 {
                        (0..3).for_each(|dx| dot(x + dx as f32, y + 1.0, if dx == 1 { dark } else { paper }, 0.55));
                    }
                } else {
                    (0..3).for_each(|dx| dot(x + dx as f32, high, paper, lies));
                }
            }
        }
        // Somebody lost a balloon. It has been looking for the way out ever since.
        Wall::Hooks => {
            motes(&mut dot, wide, high, clock, (206, 178, 138), 0.3);
            let (t, n) = turn(clock, 0, 26.0);
            let x = -4.0 + t / 24.0 * (wide + 8.0);
            let y = high * (0.2 + 0.16 * own(n, 0, 2)) + (t * 0.9).sin() * 1.6;
            let color = [(176, 72, 74), (72, 116, 176), (190, 150, 66)][n as usize % 3];
            for (row, half) in [(0, 1), (1, 2), (2, 2), (3, 1), (4, 0)] {
                for dx in -half..=half {
                    let shine = row == 1 && dx == -1;
                    dot(x + dx as f32, y + row as f32, if shine { (236, 214, 204) } else { color }, 0.72);
                }
            }
            for i in 1..6 {
                dot(x + ((t * 2.0 + i as f32 * 0.9).sin() * 0.8).round(), y + 4.0 + i as f32, (150, 138, 130), 0.5);
            }
        }
        // Steam, from whatever is on the belt.
        Wall::Tiles => {
            for i in 0..(wide / 9.0) as i32 + 2 {
                let (t, n) = turn(clock, i, 3.4);
                let p = t / 3.4;
                let x = wide * own(n, i, 1) + (t * 1.7 + i as f32).sin() * 1.4 - p * 3.0;
                let y = high * 0.34 - p * high * 0.34;
                for (dx, dy) in [(0.0, 0.0), (1.0, -1.0), (0.0, -1.0)] {
                    dot(x + dx, y + dy, (196, 196, 206), (p * PI).sin() * 0.26);
                }
            }
        }
        // Gold paper from last night's show. Nobody ever finds all of it.
        Wall::Curtains => {
            for i in 0..(wide / 11.0) as i32 + 1 {
                let (t, n) = turn(clock, i, 9.0);
                let x = wide * own(n, i, 1) + (t * 1.3 + i as f32).sin() * 2.0;
                let color = [(226, 178, 84), (196, 96, 120), (112, 168, 196)][(n + i as u32) as usize % 3];
                let turns = (t * 5.0 + i as f32).sin().abs();
                dot(x, t / 7.5 * high, color, if t < 7.5 { 0.18 + 0.5 * turns } else { 0.0 });
            }
        }
        // They sleep behind these doors, and it comes out through the keyholes.
        Wall::Wallpaper => {
            for i in 0..(wide / 30.0) as i32 + 1 {
                let (t, n) = turn(clock, i, 7.0);
                if own(n, i, 3) < 0.45 {
                    continue;
                }
                let p = t / 4.5;
                let door = ((i as f32 + 0.5) * crate::scenery::DOOR_EVERY) + 4.0;
                let (x, y) = (door + (t * 1.4).sin() * 1.5 + p * 3.0, high * (0.66 - p * 0.6));
                for (dx, dy) in [(0, 0), (1, 0), (2, 0), (1, 1), (0, 2), (1, 2), (2, 2)] {
                    dot(x + dx as f32, y + dy as f32, (168, 172, 214), if p < 1.0 { (p * PI).sin() * 0.5 } else { 0.0 });
                }
            }
        }
        // Whatever was in the box with the feathers, it's in the air now.
        Wall::Boxes => {
            motes(&mut dot, wide, high, clock, (214, 190, 150), 0.32);
            for i in 0..(wide / 50.0) as i32 + 1 {
                let (t, n) = turn(clock, i, 13.0);
                let sway = (t * 1.1 + i as f32).sin();
                let (x, y) = (wide * own(n, i, 1) + sway * 4.5, t / 10.0 * high);
                if t < 10.0 {
                    let lean = if sway > 0.0 { 1.0 } else { -1.0 };
                    for dx in 0..4 {
                        dot(x + dx as f32 * lean, y - (dx as f32 * 0.6).floor(), if dx == 0 { (170, 160, 170) } else { (226, 220, 226) }, 0.6);
                    }
                }
            }
        }
        // Fluff, and a bit of yarn that nobody holds on to any more.
        Wall::Spools => {
            motes(&mut dot, wide, high, clock, (224, 196, 206), 0.34);
            for i in 0..(wide / 46.0) as i32 + 1 {
                let (t, n) = turn(clock, i, 12.0);
                let (x, y) = (wide * own(n, i, 1) + (t * 0.8).sin() * 4.0, t / 9.0 * high);
                let color = [(214, 92, 110), (92, 158, 206), (224, 178, 84), (126, 186, 110)][(n + i as u32) as usize % 4];
                for d in 0..11 {
                    let bend = ((d as f32 * 0.7 + t * 2.2).sin() * 1.7).round();
                    dot(x + d as f32, y + bend, color, if t < 9.0 { 0.6 } else { (10.5 - t) / 1.5 * 0.6 });
                }
            }
        }
        // It's a mild night, and the moths have found the lamps.
        Wall::Platform => {
            motes(&mut dot, wide, high, clock, (170, 180, 214), 0.26);
            for i in 0..(wide / 34.0) as i32 + 1 {
                let (t, n) = turn(clock, i, 15.0);
                let around = t * (1.6 + own(n, i, 2)) + i as f32;
                let (x, y) = (wide * own(n, i, 1) + around.cos() * 5.0 + (t * 0.7).sin() * 3.0, high * 0.3 + (around * 1.7).sin() * high * 0.16);
                let there = (t.min(15.0 - t) / 1.5).clamp(0.0, 1.0) * 0.6;
                let open = if (clock * 9.0 + i as f32).sin() > 0.0 { 1.0 } else { 0.0 };
                dot(x, y, (150, 142, 158), there);
                for side in [-1.0, 1.0] {
                    dot(x + side, y - open, (214, 206, 216), there);
                }
            }
        }
        // Everywhere else there's at least dust in the light.
        _ => motes(&mut dot, wide, high, clock, (236, 206, 140), 0.42),
    }
    all
}

/// Dust that you only see where the light is. It drifts about, and shines when it turns.
fn motes(dot: &mut impl FnMut(f32, f32, Rgb, f32), wide: f32, high: f32, clock: f32, color: Rgb, most: f32) {
    for i in 0..(wide / 5.0) as i32 {
        let (speed, start) = (0.5 + own(0, i, 1) * 1.1, own(0, i, 2) * TAU);
        let x = (wide * own(0, i, 3) + clock * speed + (clock * 0.4 + start).sin() * 3.0).rem_euclid(wide);
        let y = (high * own(0, i, 4) - clock * speed * 0.35 + (clock * 0.7 + start).cos() * 1.5).rem_euclid(high);
        let shines = ((clock * (0.8 + speed * 0.5) + start).sin() * 0.5 + 0.5).powi(3);
        dot(x, y, color, shines * most);
    }
}

/// How far number `i` is in its own turn, which takes `long` seconds, and how many turns it has had. They all start at
/// different times.
fn turn(clock: f32, i: i32, long: f32) -> (f32, u32) {
    let t = clock + own(9, i, 9) * long;
    (t.rem_euclid(long), (t / long).floor().max(0.0) as u32)
}

/// A number from 0.0 to 1.0 that belongs to this turn of this speck.
fn own(turn: u32, i: i32, salt: u32) -> f32 {
    let n = turn.wrapping_mul(374_761_393).wrapping_add((i as u32).wrapping_mul(668_265_263)).wrapping_add(salt.wrapping_mul(2_246_822_519));
    let n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) % 1000) as f32 / 1000.0
}

/// Did a drop fall on the ground between these two moments? Then where, as a part of the width.
pub fn drips(wall: Wall, wide: f32, high: f32, before: f32, now: f32) -> Option<f32> {
    if wall != Wall::Stones {
        return None;
    }
    let lands = 1.6 + (2.0 * high / 70.0).sqrt();
    (0..(wide / 26.0) as i32 + 1).find_map(|i| {
        let ((a, _), (b, n)) = (turn(before, i, 5.2), turn(now, i, 5.2));
        (a < lands && b >= lands).then(|| own(n, i, 1))
    })
}

pub fn draw(canvas: &mut Canvas, wall: Wall, size: (f32, f32), scale: f32, clock: f32) {
    for s in specks(wall, size.0 / scale, size.1 / scale, clock) {
        canvas.dot(s.x * scale + scale / 2.0, s.y * scale + scale / 2.0, scale, s.color, s.there);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Wall; 10] = [Wall::Stones, Wall::Columns, Wall::Shelves, Wall::Hooks, Wall::Tiles, Wall::Curtains, Wall::Wallpaper, Wall::Boxes, Wall::Spools, Wall::Platform];

    #[test]
    fn there_is_something_in_the_air_everywhere_but_not_much() {
        for wall in ALL {
            let mut seen = 0;
            for i in 0..400 {
                let all = specks(wall, 90.0, 24.0, i as f32 * 0.13);
                seen += usize::from(!all.is_empty());
                let covered: f32 = all.iter().map(|s| s.there).sum();
                assert!(covered < 40.0, "{wall:?} is full of it: {covered}");
                assert!(all.iter().all(|s| s.y >= 0.0 && s.y <= 24.5));
            }
            assert!(seen > 200, "{wall:?} is empty most of the time: {seen}");
        }
    }

    #[test]
    fn only_a_cellar_drips() {
        let count = |wall| (0..600).filter(|i| drips(wall, 60.0, 24.0, *i as f32 * 0.05, (*i + 1) as f32 * 0.05).is_some()).count();
        assert!((12..30).contains(&count(Wall::Stones)), "{}", count(Wall::Stones));
        assert_eq!(count(Wall::Tiles), 0);
    }
}
