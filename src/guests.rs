//! Hotels have thin walls. When a fight gets loud, a door opens, and somebody who wanted to sleep looks out.
//!
//! They only live on a floor with doors in its walls (`Wall::Wallpaper`), and they can't do anything to you. They'd just
//! like you to know what time it is.

use crate::pixels::{Canvas, Rgb, Sprite, mix};
use crate::scenery::{DOOR_EVERY, DOOR_HIGH};
use crate::shade::Gaze;
use std::collections::HashMap;

/// Who's staying tonight. You've met all of them further up, and none of them is taller than a door.
const WHO: [&str; 8] = ["mole", "toad", "rubber-duck", "slime", "nope-baby", "star", "blob", "me-first"];
const SAYS: [&str; 6] = ["Shh!", "It's late!", "Quiet!", "Again?", "Some of us sleep!", "What now?"];

/// Seconds: until the door is open, when they say it, and when the door is shut again.
const OPEN: f32 = 0.18;
const SPEAKS: f32 = 0.4;
const SHUTS: f32 = 2.5;
/// Half of what's between the posts of a door, in dots.
const HALF: i32 = 5;

/// What you wear in bed. `b` is blue, and `w` is white.
const NIGHTCAP: [&str; 5] = ["......ww", "...bbbww", "..bbbbb.", ".bbbbbbb", "wwwwwwww"];

struct Door {
    number: i32,
    /// Below zero, it's still thinking about it.
    t: f32,
    who: usize,
}

#[derive(Default)]
pub struct Guests {
    doors: Vec<Door>,
    woken: usize,
}

impl Guests {
    /// Something was loud. If nobody's up yet, a door opens, and it's one that you can see: `hidden` says where somebody
    /// stands in front of the wall, in dots from the left.
    pub fn wake(&mut self, wide: f32, hidden: &[f32]) {
        if !self.doors.is_empty() {
            return;
        }
        let free = |number: &i32| hidden.iter().map(|x| (x - (*number as f32 + 0.5) * DOOR_EVERY).abs()).fold(f32::MAX, f32::min) as i32;
        let doors = (0..(wide / DOOR_EVERY + 0.5) as i32).filter(|n| free(n) >= 12);
        // Not the same one twice in a row, if there's more than one.
        let doors: Vec<i32> = doors.collect();
        if let Some(number) = doors.get(self.woken % doors.len().max(1)) {
            self.open(*number, 0.12);
        }
    }

    /// Now they're all awake, one after the other.
    pub fn wake_all(&mut self, wide: f32) {
        let doors = (wide / DOOR_EVERY).ceil() as i32;
        for number in (0..doors).filter(|n| *n as f32 * DOOR_EVERY + DOOR_EVERY / 2.0 < wide) {
            if !self.doors.iter().any(|d| d.number == number) {
                self.open(number, 0.35 + (number * 5 % 7) as f32 * 0.11);
            }
        }
    }

    fn open(&mut self, number: i32, wait: f32) {
        self.doors.push(Door { number, t: -wait, who: self.woken });
        self.woken += 1;
    }

    /// Gives back how many doors open right now, and how many people speak.
    pub fn tick(&mut self, dt: f32) -> (usize, usize) {
        let mut heard = (0, 0);
        for door in &mut self.doors {
            let before = door.t;
            door.t += dt;
            heard.0 += usize::from(before < 0.0 && door.t >= 0.0);
            heard.1 += usize::from(before < SPEAKS && door.t >= SPEAKS);
        }
        self.doors.retain(|d| d.t < SHUTS);
        heard
    }

    /// What they say: the middle of the door in dots from the left, and the words.
    pub fn says(&self) -> impl Iterator<Item = (f32, &'static str)> {
        let speaks = self.doors.iter().filter(|d| (SPEAKS..SHUTS - 0.5).contains(&d.t));
        speaks.map(|d| ((d.number as f32 + 0.5) * DOOR_EVERY, SAYS[d.who * 5 % SAYS.len()]))
    }

    /// `floor` is the row where the wall ends, counted in pixels of the canvas.
    pub fn draw(&self, canvas: &mut Canvas, sprites: &HashMap<String, Sprite>, floor: f32, scale: f32) {
        let high = floor / scale;
        let top = (high * DOOR_HIGH - 1.0).floor() as i32;
        for door in self.doors.iter().filter(|d| d.t > 0.0) {
            let Some(who) = sprites.get(WHO[door.who % WHO.len()]) else { continue };
            // First they can't see a thing in the light. Then they look to both sides.
            let gaze = match door.t {
                t if t < SPEAKS => Gaze::Shut,
                t if t < 1.1 => Gaze::Ahead,
                t if t < 1.5 => Gaze::Left,
                t if t < 1.9 => Gaze::Right,
                t if t < 2.05 => Gaze::Shut,
                _ => Gaze::Ahead,
            };
            let who = who.looking(gaze);
            let open = (door.t / OPEN).min(1.0) * ((SHUTS - door.t) / 0.2).clamp(0.0, 1.0);
            let leaf = -HALF + ((1.0 - open * 0.8) * (HALF * 2 + 1) as f32).round() as i32;
            // They lean in from the side. Somebody tall has to bend down a little.
            let leans = ((1.0 - ((door.t - 0.1) / 0.25).clamp(0.0, 1.0)) * 8.0).round() as i32 + 1;
            let sinks = (who.height as i32 + 3 - top).max(0);
            let left = ((door.number as f32 + 0.5) * DOOR_EVERY).floor() as i32;
            for up in 1..=top {
                for across in -HALF..=HALF {
                    let color = if across < leaf {
                        // The door itself, seen from the side.
                        if across == leaf - 1 { (122, 84, 66) } else { (58, 36, 32) }
                    } else {
                        let room = mix((214, 158, 92), (120, 74, 52), up as f32 / top as f32);
                        let (x, y) = (across - leans + who.width as i32 / 2, who.height as i32 - up - sinks);
                        cap(&who, x, y).or_else(|| who.shaded(x, y)).unwrap_or(mix((30, 18, 26), room, open))
                    };
                    let (x, y) = ((left + across) as f32 + 0.5, high - up as f32 + 0.5);
                    canvas.dot(x * scale, y * scale, scale, color, 1.0);
                }
            }
        }
    }
}

/// The nightcap sits on top of whatever is up there.
fn cap(who: &Sprite, x: i32, y: i32) -> Option<Rgb> {
    let wide = |y: i32| (0..who.width as i32).filter(|x| who.at(*x, y).is_some()).count();
    let head = (0..who.height as i32).find(|y| wide(*y) >= 5)?;
    let row = NIGHTCAP.get(usize::try_from(y - head + NIGHTCAP.len() as i32 - 1).ok()?)?;
    match row.as_bytes().get(usize::try_from(x - who.width as i32 / 2 + 4).ok()?)? {
        b'b' => Some((92, 118, 196)),
        b'w' => Some((236, 230, 220)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_noise_wakes_one_guest_and_a_party_wakes_them_all() {
        let mut guests = Guests::default();
        guests.wake(110.0, &[20.0, 70.0]);
        guests.wake(110.0, &[20.0, 70.0]);
        assert_eq!(guests.doors.len(), 1, "they're polite enough to take turns");
        assert_eq!(guests.doors[0].number, 1, "the others are behind somebody");
        let (mut opened, mut said) = (0, 0);
        for _ in 0..60 {
            let heard = guests.tick(0.05);
            (opened, said) = (opened + heard.0, said + heard.1);
        }
        assert_eq!((opened, said), (1, 1));
        assert!(guests.doors.is_empty(), "they go back to bed");
        guests.wake_all(110.0);
        assert_eq!(guests.doors.len(), 4);
    }

    #[test]
    fn everybody_exists() {
        let sprites = crate::pixels::load();
        assert!(WHO.iter().all(|w| sprites[*w].height <= 16), "somebody doesn't fit through the door");
    }
}
