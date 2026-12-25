//! In the storeroom, everything stands on shelves up to the ceiling, and in the mill there's spool above spool. If a fight
//! gets loud, something falls down.
//!
//! What falls lies there until the fight is over. Nobody picks it up, because everybody is busy.

use crate::pixels::{Canvas, Place, Sprite};
use std::collections::HashMap;
use std::f32::consts::PI;

/// What stands up there, and how well it bounces. The last few hang in the mill, and they all roll away.
const THINGS: [(&str, f32); 12] = [("fall-boot", 0.25), ("fall-ball", 0.75), ("fall-hat", 0.12), ("map-crate", 0.2), ("fall-duck", 0.5), ("map-glove", 0.1), ("fall-book", 0.15), ("fall-spool", 0.35), ("map-button", 0.6),
    ("fall-spool-blue", 0.35), ("map-yarn", 0.5), ("fall-spool-gold", 0.35)];
/// Where the mill begins in that list.
const MILL: usize = 7;
/// When there's no more room on the ground.
const MOST: usize = 7;
/// Dots a second, more every second.
const PULL: f32 = 150.0;

#[derive(Debug, Clone)]
struct Fallen {
    what: usize,
    x: f32,
    /// How high it is, and how fast it goes up. Below zero is down.
    high: f32,
    up: f32,
    along: f32,
    t: f32,
    /// Where it came down first. From there, a thread runs after it.
    from: Option<f32>,
}

#[derive(Debug, Default)]
pub struct Shelves {
    fallen: Vec<Fallen>,
    count: usize,
}

impl Shelves {
    /// Something falls from `high` dots above the ground. `wide` is the picture, and nothing falls onto `hidden`, because
    /// nobody would see it there.
    pub fn shake(&mut self, wide: f32, high: f32, hidden: &[f32], mill: bool) {
        if self.fallen.len() >= MOST {
            return;
        }
        // Not the same place twice in a row, and still no dice.
        for _ in 0..12 {
            self.count += 1;
            let x = ((self.count * 37 + self.count * self.count * 11) % (wide.max(20.0) as usize - 8)) as f32 + 4.0;
            let near = |other: f32, far: f32| (x - other).abs() < far;
            if hidden.iter().any(|h| near(*h, 9.0)) || self.fallen.iter().any(|f| near(f.x, 7.0)) {
                continue;
            }
            let (first, all) = if mill { (MILL, THINGS.len() - MILL) } else { (0, MILL) };
            let what = first + (self.count * 5 + self.fallen.len()) % all;
            self.fallen.push(Fallen { what, x, high, up: 0.0, along: if self.count.is_multiple_of(2) { 3.0 } else { -3.0 } * if mill { 4.0 } else { 1.0 }, t: 0.0, from: None });
            return;
        }
    }

    /// Gives back how hard each thing hits the ground that does so now, from 0.0 to 1.0.
    pub fn tick(&mut self, dt: f32) -> Vec<f32> {
        let mut heard = Vec::new();
        for one in &mut self.fallen {
            one.t += dt;
            if one.high == 0.0 && one.up == 0.0 {
                // Whatever is round rolls on for a while.
                if one.what >= MILL {
                    one.along *= 1.0 - (dt * 1.1).min(1.0);
                    one.x += one.along * dt;
                }
                continue;
            }
            one.up -= PULL * dt;
            one.high += one.up * dt;
            if one.high <= 0.0 {
                let hard = -one.up;
                one.from.get_or_insert(one.x);
                heard.push((hard / 90.0).min(1.0));
                (one.high, one.up) = (0.0, if hard > 14.0 { hard * THINGS[one.what].1 } else { 0.0 });
            }
            one.x += one.along * dt;
        }
        heard
    }

    pub fn draw(&self, canvas: &mut Canvas, sprites: &HashMap<String, Sprite>, ground: f32, scale: f32) {
        for one in &self.fallen {
            let Some(sprite) = sprites.get(THINGS[one.what].0) else { continue };
            for dx in -(sprite.width as i32 / 2)..=sprite.width as i32 / 2 {
                canvas.dot((one.x + dx as f32) * scale, ground - scale * 0.5, scale, (6, 4, 10), 0.4 / (1.0 + one.high * 0.1));
            }
            let at = (one.x * scale, ground - one.high * scale);
            let rolls = one.what >= MILL;
            if let Some(from) = one.from.filter(|_| rolls) {
                let (a, b) = (from.min(one.x) as i32, from.max(one.x) as i32);
                for x in a..=b {
                    let bend = if (x / 2) % 3 == 0 { 1.0 } else { 0.0 };
                    canvas.dot(x as f32 * scale, ground - (0.5 + bend) * scale, scale, sprite.main, 0.75);
                }
            }
            if one.high > 0.5 || (rolls && one.along.abs() > 1.0) {
                let middle = (sprite.width as f32 / 2.0, sprite.height as f32 / 2.0);
                canvas.turned(sprite, middle, (at.0, at.1 - middle.1 * scale), if rolls { one.x * 0.4 } else { (one.t * 1.6).min(PI) }, scale, &|c| c);
            } else {
                let mut place = Place::new(at.0, at.1, scale);
                place.tint = ((18, 10, 26), 0.28);
                canvas.sprite(sprite, place, &|c| c);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_falls_stays_down_and_there_is_never_too_much_of_it() {
        let mut shelves = Shelves::default();
        for _ in 0..30 {
            shelves.shake(110.0, 30.0, &[20.0, 80.0], false);
            for _ in 0..60 {
                shelves.tick(0.033);
            }
        }
        assert!((4..=MOST).contains(&shelves.fallen.len()));
        assert!(shelves.fallen.iter().all(|f| f.high == 0.0 && f.up == 0.0), "it bounces for ever");
        assert!(shelves.fallen.iter().all(|f| (0.0..110.0).contains(&f.x)));
        assert!(shelves.tick(0.033).is_empty(), "a boot that lies there makes no noise");
    }

    #[test]
    fn everything_that_falls_has_a_picture() {
        let sprites = crate::pixels::load();
        for (name, _) in THINGS {
            assert!(sprites.contains_key(name), "{name} is missing");
        }
    }
}
