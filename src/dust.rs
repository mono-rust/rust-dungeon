//! Small things that fly about in a fight: smoke, stars, light, and shards on their way to you.
//!
//! None of it means anything. It's what makes a hit feel like a hit. Each thing is a place, a speed
//! and an age, and when it's too old, it's gone.

use crate::pixels::{Canvas, Rgb, mix};
use std::f32::consts::PI;

/// A little cloud. It swells up quickly, and then shrinks away to nothing.
struct Puff {
    at: (f32, f32),
    speed: (f32, f32),
    age: f32,
    life: f32,
    size: f32,
    color: Rgb,
}

/// A shard that jumps out of a monster and then finds its way to you.
struct Gem {
    from: (f32, f32),
    top: (f32, f32),
    /// Below zero: it hasn't started yet.
    age: f32,
}

/// Seconds a shard is on its way.
const FLIGHT: f32 = 0.55;

/// Where something hit: a star with sharp points that's gone in a blink.
struct Star {
    at: (f32, f32),
    age: f32,
    size: f32,
    color: Rgb,
}

/// How long the star of a hit is there.
const BLINK: f32 = 0.11;

#[derive(Default)]
pub struct Dust {
    puffs: Vec<Puff>,
    gems: Vec<Gem>,
    stars: Vec<Star>,
    /// Glowing specks that rise from the torches: place, sideways drift, age.
    embers: Vec<((f32, f32), f32, f32)>,
    /// The light of a hit, that falls on the whole room: how much, where, and its colour.
    flare: (f32, f32, Rgb),
    dice: u32,
}

impl Dust {
    fn part(&mut self) -> f32 {
        self.dice = self.dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.dice >> 12) as f32 / (1 << 20) as f32
    }

    #[cfg(test)]
    pub fn clouds(&self) -> usize {
        self.puffs.len()
    }

    /// Smoke, `count` clouds of it, that goes to both sides. `scale` is the size of one pixel.
    pub fn puff(&mut self, at: (f32, f32), count: usize, color: Rgb, scale: f32) {
        for i in 0..count {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let speed = (side * (5.0 + self.part() * 12.0) * scale, -(2.0 + self.part() * 7.0) * scale);
            let at = (at.0 + side * self.part() * 3.0 * scale, at.1 - self.part() * scale);
            let (life, size) = (0.22 + self.part() * 0.26, (0.8 + self.part() * 1.3) * scale);
            self.puffs.push(Puff { at, speed, age: 0.0, life, size, color });
        }
    }

    /// One big cloud, in all directions. Somebody was there a moment ago.
    pub fn poof(&mut self, at: (f32, f32), wide: f32, color: Rgb, scale: f32) {
        for i in 0..14 {
            let angle = i as f32 / 14.0 * 2.0 * PI + self.part() * 0.4;
            let far = 0.5 + self.part() * 0.5;
            let speed = (angle.cos() * wide * 1.5 * far, angle.sin() * wide * 1.1 * far - 6.0 * scale);
            let at = (at.0 + angle.cos() * wide * 0.2, at.1 + angle.sin() * wide * 0.2);
            let (life, size) = (0.28 + self.part() * 0.34, (2.0 + self.part() * 2.6) * scale);
            let color = if i % 3 == 0 { mix(color, (255, 255, 255), 0.75) } else { (222, 212, 226) };
            self.puffs.push(Puff { at, speed, age: 0.0, life, size, color });
        }
    }

    pub fn star(&mut self, at: (f32, f32), size: f32, color: Rgb) {
        self.stars.push(Star { at, age: 0.0, size, color });
    }

    /// Lights up the room around `x`.
    pub fn flare(&mut self, amount: f32, x: f32, color: Rgb) {
        if amount > self.flare.0 {
            self.flare = (amount, x, color);
        }
    }

    pub fn gems(&mut self, count: usize, from: (f32, f32), scale: f32) {
        for i in 0..count.min(8) {
            let top = (from.0 + (self.part() - 0.6) * 16.0 * scale, from.1 - (4.0 + self.part() * 6.0) * scale);
            self.gems.push(Gem { from, top, age: i as f32 * -0.07 });
        }
    }

    pub fn ember(&mut self, at: (f32, f32)) {
        let drift = self.part() * 2.0 - 1.0;
        self.embers.push((at, drift, 0.0));
    }

    /// The light of the last hit on a pixel at `x`: how much, and in which colour.
    pub fn light(&self, x: f32, wide: f32) -> (f32, Rgb) {
        let (amount, at, color) = self.flare;
        (amount * (1.0 - (x - at).abs() / wide).max(0.0), color)
    }

    /// Moves everything on. Gives back how many shards have reached you.
    pub fn tick(&mut self, dt: f32, scale: f32) -> usize {
        for p in &mut self.puffs {
            p.age += dt;
            let slow = 1.0 - (dt * 5.0).min(1.0);
            p.at = (p.at.0 + p.speed.0 * dt, p.at.1 + p.speed.1 * dt);
            p.speed = (p.speed.0 * slow, p.speed.1 * slow);
        }
        self.puffs.retain(|p| p.age < p.life);
        for (at, drift, age) in &mut self.embers {
            *age += dt;
            at.1 -= dt * 7.0 * scale;
            at.0 += (*age * 5.0 + *drift * 3.0).sin() * dt * 4.0 * scale;
        }
        self.embers.retain(|(_, _, age)| *age < 0.9);
        self.flare.0 = (self.flare.0 - dt * 4.0).max(0.0);
        for s in &mut self.stars {
            s.age += dt;
        }
        self.stars.retain(|s| s.age < BLINK);
        for g in &mut self.gems {
            g.age += dt;
        }
        let before = self.gems.len();
        self.gems.retain(|g| g.age < FLIGHT);
        before - self.gems.len()
    }

    /// What's behind the fighters.
    pub fn draw_behind(&self, canvas: &mut Canvas, scale: f32) {
        for (at, _, age) in &self.embers {
            let left = 1.0 - age / 0.9;
            canvas.dot(at.0, at.1, (scale * 0.5).max(1.0), mix((230, 70, 40), (255, 214, 110), left), left);
        }
    }

    /// What's in front of them. `you` is where shards go.
    pub fn draw(&self, canvas: &mut Canvas, you: (f32, f32), scale: f32) {
        for p in &self.puffs {
            let old = p.age / p.life;
            let size = if old < 0.25 { 0.6 + old * 1.6 } else { (1.0 - (old - 0.25) / 0.75).powf(0.7) };
            cloud(canvas, p.at, p.size * size, p.color, 0.88, scale);
        }
        for s in &self.stars {
            let grow = 0.55 + 0.45 * (s.age / 0.05).min(1.0);
            for i in 0..8 {
                let angle = i as f32 * PI / 4.0 + 0.2;
                let long = s.size * grow * if i % 2 == 0 { 1.0 } else { 0.6 };
                let (sin, cos) = angle.sin_cos();
                let steps = long.ceil() as i32;
                for step in 0..=steps {
                    let part = step as f32 / steps.max(1) as f32;
                    // Thick in the middle, and sharp at the points.
                    let size = (scale * 1.9 * (1.0 - part)).max(1.0);
                    canvas.dot(s.at.0 + cos * long * part, s.at.1 + sin * long * part, size, mix((255, 255, 255), s.color, part), 1.0);
                }
            }
        }
        for g in self.gems.iter().filter(|g| g.age > 0.0) {
            let t = g.age / FLIGHT;
            // A curve through three points: out of the monster, up, and to you.
            let t = t * t * (3.0 - 2.0 * t);
            let curve = |a: f32, b: f32, c: f32| a * (1.0 - t).powi(2) + 2.0 * b * t * (1.0 - t) + c * t * t;
            let (x, y) = (curve(g.from.0, g.top.0, you.0), curve(g.from.1, g.top.1, you.1));
            for (dx, dy, color) in [(0.0, -1.0, (196, 250, 248)), (-1.0, 0.0, (124, 222, 220)), (0.0, 0.0, (232, 255, 255)), (1.0, 0.0, (70, 170, 180)), (0.0, 1.0, (52, 132, 150))] {
                canvas.dot(x + dx * scale, y + dy * scale, scale, color, 1.0);
            }
        }
    }
}

/// Something round and soft, made of squares as big as the pixels of the monsters.
fn cloud(canvas: &mut Canvas, at: (f32, f32), far: f32, color: Rgb, amount: f32, scale: f32) {
    let n = (far / scale).ceil() as i32;
    for dy in -n..=n {
        for dx in -n..=n {
            let (x, y) = (dx as f32 * scale, dy as f32 * scale);
            if x * x + y * y <= far * far {
                // Lit from above, like everything else.
                let color = if dy > 0 { mix(color, (120, 100, 140), 0.3) } else { color };
                canvas.dot(at.0 + x, at.1 + y, scale, color, amount);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::layout::Rect;

    #[test]
    fn everything_settles_and_every_shard_arrives() {
        let mut dust = Dust::default();
        dust.puff((10.0, 10.0), 6, (200, 200, 200), 2.0);
        dust.poof((10.0, 10.0), 16.0, (200, 100, 100), 2.0);
        dust.star((5.0, 5.0), 9.0, (255, 200, 100));
        dust.gems(3, (30.0, 10.0), 2.0);
        dust.ember((4.0, 4.0));
        let mut canvas = Canvas::new(Rect::new(0, 0, 40, 10));
        let mut arrived = 0;
        for _ in 0..90 {
            arrived += dust.tick(1.0 / 60.0, 2.0);
            dust.draw_behind(&mut canvas, 2.0);
            dust.draw(&mut canvas, (8.0, 12.0), 2.0);
        }
        assert_eq!(arrived, 3);
        assert!(dust.puffs.is_empty() && dust.stars.is_empty() && dust.embers.is_empty());
    }
}
