//! What goes on in a station while you're busy: trains that don't stop here, and pigeons that think the platform is theirs.
//!
//! You only meet them where the wall is `Wall::Platform`, and they can't do anything to you. A train announces itself, so
//! nobody gets a fright, and each one lets you wait longer than the one before. Somebody is trying to think here.

use crate::moves::smooth;
use crate::pixels::{Canvas, Place, Rgb, Sprite, mix};
use crate::sound::{Noise, Play};
use crate::steam;
use std::collections::HashMap;

/// How long a train is, and how many dots it goes in a second. That's fast: the ones that stop here are never on time.
const LONG: f32 = 236.0;
const FAST: f32 = 150.0;
const CAR: f32 = 46.0;
/// Seconds before it comes: when somebody says so, and when you hear it.
const SAID: f32 = 4.6;
const HEARD: f32 = 1.0;
/// Where the pigeons are at home, as a part of the width. There, nobody stands in front of them.
const HOMES: [f32; 4] = [0.46, 0.53, 0.96, 0.05];
/// Seconds: how long a pigeon needs to get away, and until it has forgotten why.
const UP: f32 = 1.5;
const FORGETS: f32 = 8.0;

/// A number from 0 to 1 that looks random, and is always the same for the same `n`.
fn own(n: i32, salt: i32) -> f32 {
    ((n * 379 + salt * 151) * 613).rem_euclid(1009) as f32 / 1009.0
}

#[derive(Debug, Clone)]
pub struct Station {
    /// Seconds since the nose of the train came into the picture. Below zero it's still on its way.
    t: f32,
    passed: i32,
    clock: f32,
    /// How long ago each pigeon was frightened.
    scared: [Option<f32>; HOMES.len()],
}

impl Default for Station {
    fn default() -> Self {
        Self { t: -9.0, passed: 0, clock: 0.0, scared: [None; HOMES.len()] }
    }
}

impl Station {
    /// `wide` is the picture, in dots. Gives back what's heard now.
    pub fn tick(&mut self, dt: f32, wide: f32) -> Vec<Play> {
        self.clock += dt;
        let (before, now) = (self.t, self.t + dt);
        self.t = now;
        let passes = |at: f32| (before..now).contains(&at);
        let from = if self.goes_right() { -0.8 } else { 0.8 };
        let mut heard = Vec::new();
        // Only the first one is announced. After that, everybody knows.
        if self.passed == 0 && passes(-SAID) {
            heard.push(Noise::Announce.loud(0.55).side(0.3));
        }
        if passes(-HEARD) {
            heard.push(Noise::Toot.loud(0.4).pitch(1.12).side(from));
        }
        if passes(0.0) {
            heard.push(Noise::Rush.loud(0.75).side(from * 0.5));
        }
        if passes(0.12) {
            heard.extend(self.scare());
        }
        if now > (wide + LONG) / FAST + 0.6 {
            self.passed += 1;
            self.t = -[45.0, 90.0, 180.0, 300.0][self.passed.min(3) as usize];
        }
        for one in &mut self.scared {
            if let Some(t) = one {
                let before = *t;
                *t += dt;
                if (before..*t).contains(&FORGETS) {
                    heard.push(Noise::Flutter.loud(0.3).pitch(1.2));
                }
            }
            one.take_if(|t| *t > FORGETS + UP);
        }
        heard
    }

    /// Something was loud. They all fly up, one after the other.
    pub fn scare(&mut self) -> Option<Play> {
        let calm = self.scared.iter().all(Option::is_none);
        for (i, one) in self.scared.iter_mut().enumerate().filter(|(_, one)| one.is_none()) {
            *one = Some(-0.09 * i as f32);
        }
        calm.then(|| Noise::Flutter.loud(0.8))
    }

    fn goes_right(&self) -> bool {
        self.passed % 2 == 1
    }

    /// How far behind the nose of the train a place is. Below zero, the train isn't there yet.
    fn on(&self, x: f32, wide: f32) -> f32 {
        let nose = self.t * FAST;
        if self.goes_right() { nose - x } else { nose - (wide - x) }
    }

    /// `floor` is the row where the wall ends, in pixels of the canvas.
    pub fn draw(&self, canvas: &mut Canvas, sprites: &HashMap<String, Sprite>, floor: f32, scale: f32) {
        let wide = canvas.w as f32 / scale;
        if self.t > -0.4 {
            self.draw_train(canvas, wide, floor, scale);
        }
        for (i, home) in HOMES.iter().enumerate() {
            self.draw_pigeon(canvas, sprites, i as i32, (home * wide).floor(), floor, scale);
        }
        if self.t > 0.0 {
            // The wind comes along with it.
            let since = self.t - 0.1;
            let mirrored = self.goes_right();
            let mut dot = |x: f32, y: f32, color: Rgb, there: f32| {
                let x = if mirrored { wide - x } else { x };
                canvas.dot(x * scale, y * scale, scale, color, there * 0.9);
            };
            for wave in 0..(wide / 60.0) as i32 + 1 {
                steam::tickets(&mut dot, floor / scale, wide + 5.0 - wave as f32 * 44.0, 6, since - wave as f32 * 0.35);
            }
        }
    }

    fn draw_train(&self, canvas: &mut Canvas, wide: f32, floor: f32, scale: f32) {
        let high = floor / scale;
        let tall = (high * 0.56).floor().clamp(12.0, 26.0);
        let paint: Rgb = [(118, 42, 58), (44, 72, 112), (52, 90, 70)][self.passed as usize % 3];
        let night: Rgb = (14, 12, 26);
        for x in 0..=wide as i32 {
            let on = self.on(x as f32, wide).floor();
            if (-34.0..0.0).contains(&on) {
                // Its lamp comes first.
                for up in 1..12 {
                    let half = 1.5 - on * 0.16;
                    let off = (up as f32 - 5.0).abs() / half;
                    if off < 1.0 {
                        canvas.dot((x as f32 + 0.5) * scale, (high - up as f32 + 0.5) * scale, scale, (255, 232, 170), (1.0 + on / 34.0) * (1.0 - off * 0.5) * 0.4);
                    }
                }
            }
            if !(0.0..LONG).contains(&on) {
                continue;
            }
            let (car, part) = ((on / CAR) as i32, on.rem_euclid(CAR));
            // The first car has a nose, and every car ends before the next one begins.
            let top = if on < 9.0 { tall - ((9.0 - on) * (9.0 - on) * 0.09).floor() } else { tall };
            let gap = part > CAR - 2.0;
            for up in 1..=top as i32 {
                let row = up as f32;
                let (from, to) = ((tall * 0.48).floor(), (tall * 0.84).floor());
                let window = (from..=to).contains(&row) && part > 3.0 && part < CAR - 5.0 && (part - 4.0).rem_euclid(10.0) < 7.0 && on > 9.0;
                let color = match () {
                    _ if gap && !(3.0..tall * 0.7).contains(&row) => continue,
                    _ if gap => (10, 8, 18),
                    _ if (0.0..2.0).contains(&on) && (4.0..7.0).contains(&row) => (255, 244, 206),
                    _ if up <= 2 => if ((part + 1.0) as i32 / 3) % 3 == 0 { (74, 72, 90) } else { (16, 13, 24) },
                    _ if row >= top - 1.0 => (76, 74, 96),
                    _ if window => {
                        // Most of them are asleep, with their heads against the glass.
                        let seat = car * 5 + ((part - 4.0) / 10.0) as i32;
                        let (dx, dy) = ((part - 4.0).rem_euclid(10.0) - 3.0 - own(seat, 2) * 2.0, row - from);
                        let head = own(seat, 1) < 0.62 && (dx * dx + (dy - 2.0) * (dy - 2.0) < 4.5 || (dy < 1.0 && dx.abs() < 3.0));
                        if head { (112, 74, 66) } else { mix((250, 212, 138), (206, 142, 84), (to - row) / (to - from)) }
                    }
                    _ if row == (tall * 0.34).floor() => (206, 178, 116),
                    _ if row < tall * 0.34 => mix(paint, night, 0.35),
                    _ => paint,
                };
                canvas.dot((x as f32 + 0.5) * scale, (high - row + 0.5) * scale, scale, mix(color, night, 0.16), 1.0);
                if window && row == from {
                    for y in 0..2 {
                        canvas.dot((x as f32 + 0.5) * scale, floor + (y as f32 + 0.5) * scale, scale, (255, 206, 130), 0.3 - y as f32 * 0.1);
                    }
                }
            }
        }
    }

    fn draw_pigeon(&self, canvas: &mut Canvas, sprites: &HashMap<String, Sprite>, i: i32, home: f32, floor: f32, scale: f32) {
        // A few steps to one side, then it looks for crumbs, and then it thinks of something else.
        let time = self.clock / (3.1 + own(i, 1)) + own(i, 2) * 5.0;
        let (n, part) = (time.floor() as i32, time.fract());
        let spot = |n: i32| home + ((own(n * 7 + i, 3) - 0.5) * 9.0).round();
        let walks = ((part - 0.62) / 0.38).clamp(0.0, 1.0);
        let mut x = spot(n) + ((spot(n + 1) - spot(n)) * walks).round();
        let mut left = spot(n + 1) < spot(n);
        let mut name = "map-pigeon";
        // It hops when it walks, and it bends down to whatever that is on the ground.
        let mut up = if walks > 0.0 && walks < 1.0 && (self.clock * 9.0) as i32 % 2 == 0 { 1.0 } else { 0.0 };
        let picks = (0.14..0.5).contains(&part) && (part * 21.0) as i32 % 3 > 0;
        if let Some(t) = self.scared[i as usize].filter(|t| *t > 0.0) {
            // Up and away to one side, and later down again from the other.
            let (away, back) = (t / UP, (t - FORGETS) / UP);
            if away >= 1.0 && back < 0.0 {
                return;
            }
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let far = if back < 0.0 { away.powf(1.3) } else { 1.0 - smooth(back.min(1.0)) };
            x += far * if back < 0.0 { side } else { -side } * 26.0;
            up = far * (floor / scale + 6.0) * (0.86 + own(i, 4) * 0.3);
            left = side < 0.0;
            name = if (self.clock * 14.0) as i32 % 2 == 0 { "map-pigeon-step" } else { "map-pigeon-down" };
        }
        let Some(sprite) = sprites.get(name) else { return };
        let mut place = Place::new(x * scale, floor + scale - up.round() * scale, scale);
        place.tint = ((20, 22, 46), 0.22);
        if picks && name == "map-pigeon" {
            (place.tall, place.lean) = (0.8, if left { -0.25 } else { 0.25 });
        }
        if left {
            canvas.sprite(&sprite.flipped(), place, &|c| c);
        } else {
            canvas.sprite(sprite, place, &|c| c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::layout::Rect;

    fn run(station: &mut Station, seconds: f32) -> Vec<Noise> {
        (0..(seconds / 0.05) as i32).flat_map(|_| station.tick(0.05, 90.0)).map(|p| p.noise).collect()
    }

    #[test]
    fn trains_are_announced_once_and_each_one_waits_longer() {
        let mut station = Station::default();
        let first = run(&mut station, 20.0);
        assert_eq!(first.iter().filter(|n| **n == Noise::Announce).count(), 1);
        assert_eq!(first.iter().filter(|n| **n == Noise::Rush).count(), 1);
        assert!(!run(&mut station, 60.0).contains(&Noise::Rush), "somebody is trying to think here");
        let later = run(&mut station, 60.0);
        assert!(later.contains(&Noise::Rush) && !later.contains(&Noise::Announce));
    }

    #[test]
    fn a_train_is_only_there_when_it_passes() {
        let sprites = crate::pixels::load();
        let area = Rect::new(0, 0, 90, 20);
        let lit = |station: &Station| {
            let mut canvas = Canvas::new(area);
            station.draw(&mut canvas, &sprites, 38.0, 1.0);
            let mut buf = ratatui::buffer::Buffer::empty(area);
            canvas.show(&mut buf, area);
            buf.content.iter().filter(|c| matches!(c.fg, ratatui::style::Color::Rgb(r, g, b) if r > 190 && g > 130 && b < 150)).count()
        };
        let mut station = Station::default();
        assert!(lit(&station) < 10, "only the beaks of the pigeons");
        run(&mut station, 10.2);
        assert!(lit(&station) > 60, "where is it? {}", lit(&station));
        run(&mut station, 12.0);
        assert!(lit(&station) < 10, "it's still there");
    }

    #[test]
    fn pigeons_come_back() {
        let mut station = Station::default();
        assert!(station.scare().is_some());
        assert!(station.scare().is_none(), "they can't be more frightened than that");
        run(&mut station, FORGETS + UP + 0.6);
        assert!(station.scared.iter().all(Option::is_none));
        let sprites = crate::pixels::load();
        for name in ["map-pigeon", "map-pigeon-step", "map-pigeon-down"] {
            assert!(sprites.contains_key(name), "{name}");
        }
    }
}
