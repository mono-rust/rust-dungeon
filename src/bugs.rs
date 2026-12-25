//! Compiler errors are bugs, and this is what they look like.
//!
//! Every error code has a bug of its own: `E0382` is always the same one, with the same legs and the same spots. Nobody
//! has drawn them. The number of the code picks a body, a pattern and two colours, and that makes a few hundred
//! different bugs, enough for all errors that Rust has.
//!
//! They crawl out of code that doesn't compile, and the ones you've met live in jars in your notebook. The lids have
//! holes, and somebody feeds them.

use crate::game::Game;
use crate::moves::smooth;
use crate::paint::{self, bold, fg};
use crate::pixels::{Canvas, Place, Rgb, Sprite, mix};
use crate::shade::Gaze;
use crate::sound::{Noise, Play};
use ratatui::{buffer::Buffer, layout::Rect};
use std::f32::consts::PI;

const WIDE: i32 = 17;
const HIGH: i32 = 15;
const WHITE: Rgb = (244, 239, 226);
const DARK: Rgb = (28, 21, 38);
const COLORS: [Rgb; 8] =
    [(224, 82, 77), (242, 145, 61), (248, 214, 90), (116, 207, 82), (72, 194, 172), (85, 150, 238), (167, 107, 219), (238, 124, 172)];
/// Half the width of a body, row by row. One dot more in the middle, so it's always the same on both sides.
const BODIES: [[i32; 8]; 4] = [[3, 4, 5, 5, 5, 4, 3, 1], [2, 3, 3, 3, 3, 3, 2, 1], [4, 5, 6, 6, 6, 5, 3, 0], [3, 2, 3, 4, 5, 4, 3, 1]];

/// What makes this bug this bug: body, pattern, two colours, and how long its feelers are.
fn traits(code: &str) -> [usize; 5] {
    let number: u32 = code.bytes().fold(7, |n, b| n.wrapping_mul(31).wrapping_add(b as u32));
    let own = |salt: u32| {
        let n = number.wrapping_add(salt).wrapping_mul(374_761_393);
        ((n ^ (n >> 13)).wrapping_mul(1_274_126_177) >> 12) as usize
    };
    let main = own(3) % COLORS.len();
    // Never the same colour twice, and never the one next to it either.
    [own(1) % BODIES.len(), own(2) % 6, main, (main + 2 + own(4) % 5) % COLORS.len(), own(5) % 3]
}

/// The bug of this error, seen from above. With `step`, it has the other three feet in front.
pub fn sprite(code: &str, step: bool) -> Sprite {
    let [body, pattern, main, second, feelers] = traits(code);
    let (main, second) = (COLORS[main], if feelers == 1 { (250, 234, 200) } else { COLORS[second] });
    let mut all = vec![None; (WIDE * HIGH) as usize];
    let middle = WIDE / 2;
    let mut put = |x: i32, y: i32, color: Rgb| {
        if (0..WIDE).contains(&(middle + x)) && (0..HIGH).contains(&y) {
            all[(y * WIDE + middle + x) as usize] = Some(color);
        }
    };
    let leg = mix(main, DARK, 0.55);
    for side in [-1, 1] {
        // Feelers, and three legs on each side. Those that are in front now are the others in a moment.
        let long = [3, 2, 4][feelers];
        put(side, 2, leg);
        put(side * (long - 1), 1, leg);
        put(side * long, 0, second);
        for (i, y) in [7, 9, 11].into_iter().enumerate() {
            let front = (i % 2 == 0) == (step == (side > 0));
            let edge = BODIES[body][y as usize - 6];
            put(side * (edge + 1), y, leg);
            put(side * (edge + 2), if front { y - 1 } else { y + 1 }, leg);
        }
    }
    for (y, half) in [(3, 4), (4, 4), (5, 3)] {
        (-half..=half).for_each(|x| put(x, y, mix(main, WHITE, 0.18)));
    }
    for (row, half) in BODIES[body].into_iter().enumerate() {
        let r = row as i32;
        for x in -half..=half {
            let far = x.abs();
            let marked = match pattern {
                0 => r % 3 == 1 && (far == 2 || far == 5),
                1 => r % 3 == 2,
                2 => far >= half - 1 && half > 2,
                3 => (r + far) % 4 == 0,
                4 => far <= 1,
                _ => (r / 2 + far / 2) % 2 == 0,
            };
            // The line between its two wings.
            let line = x == 0 && r > 0 && pattern != 4;
            put(x, r + 6, if line { mix(main, DARK, 0.4) } else if marked { second } else { main });
        }
    }
    for side in [-1, 1] {
        // Big ones, that stick out a bit. Most of what a bug does is look.
        for (x, y) in (2..5).flat_map(|x| (2..5).map(move |y| (x, y))) {
            put(side * x, y, WHITE);
        }
        put(side * 3, 3, DARK);
    }
    (-1..=1).for_each(|x| put(x, 5, DARK));
    Sprite::from_dots(WIDE as usize, HIGH as usize, all)
}

/// It gets out of your code, and up the wall.
pub struct Crawler {
    feet: [Sprite; 2],
    t: f32,
    /// You've never seen this one before, so Lint wants to keep it.
    new: bool,
    /// Once you go on writing, it's in a hurry.
    fast: bool,
    /// How far up it is, in dots, and where it stops to look at you.
    up: f32,
    stop: f32,
    /// Seconds since it stopped.
    rest: f32,
}

/// Seconds until it's out of the heap. All others count from when it stops: when it goes on, when the jar is over a new
/// one, and when that's carried away.
const COMES: f32 = 0.7;
const GOES: f32 = 1.1;
const JAR: f32 = 0.95;
const AWAY: f32 = 1.9;
const SPEED: f32 = 24.0;

impl Crawler {
    /// `high` is how much wall there is, in dots. It stops above everybody's heads, if it can.
    pub fn new(code: &str, new: bool, high: f32) -> Self {
        let stop = HIGH as f32 + (high - HIGH as f32 - 9.0).clamp(0.0, 19.0);
        Self { feet: [sprite(code, false), sprite(code, true)], t: 0.0, new, fast: false, up: 0.0, stop, rest: 0.0 }
    }

    pub fn hurry(&mut self) {
        self.fast = true;
    }

    /// Lint can't be in two places, and right now it's here.
    pub fn has_lint(&self) -> bool {
        self.new && self.rest > AWAY - 0.6
    }

    fn walks(&self) -> bool {
        self.t > COMES && (self.up < self.stop || (!self.new && (self.rest > GOES || self.fast)))
    }

    /// Moves on. Gives back what's heard.
    pub fn tick(&mut self, dt: f32) -> Option<Play> {
        let (before, rested) = (self.t, self.rest);
        self.t += dt;
        if self.walks() {
            self.up += dt * SPEED * if self.fast { 2.5 } else { 1.0 };
        } else if self.up >= self.stop {
            self.rest += dt;
            if self.new && self.rest > AWAY {
                self.up += dt * (self.rest - AWAY) * 130.0;
            }
        }
        let past = |at: f32| rested < at && self.rest >= at;
        match () {
            _ if (before < COMES && self.t >= COMES) || (!self.new && past(GOES)) => Some(Noise::Rattle.loud(0.35).pitch(1.9)),
            _ if past(0.12) => Some(Noise::Chirp.loud(0.9)),
            _ if self.new && past(JAR) => Some(Noise::Clink.loud(1.0)),
            _ if self.new && past(AWAY) => Some(Noise::Flutter.loud(0.9)),
            _ => None,
        }
    }

    /// `high` is how many dots there are above the ground.
    pub fn is_gone(&self, high: f32) -> bool {
        self.up > high + HIGH as f32 + 9.0
    }

    /// On the wall, `x` dots from the left. All of it in dots of the canvas.
    pub fn draw(&self, canvas: &mut Canvas, sprites: &std::collections::HashMap<String, Sprite>, x: f32, ground: f32, scale: f32) {
        if self.t < COMES {
            return;
        }
        let walks = self.walks();
        let foot = &self.feet[usize::from(walks && (self.t * if self.fast { 26.0 } else { 15.0 }) as i32 % 2 == 0)];
        let looks = match self.rest {
            0.0 => Gaze::Ahead,
            r if r < 0.35 => Gaze::Left,
            r if r < 0.7 => Gaze::Right,
            r if (0.8..0.9).contains(&r) => Gaze::Shut,
            r if self.new && (JAR..JAR + 0.4).contains(&r) => Gaze::Up,
            _ => Gaze::Ahead,
        };
        let sway = if walks { (self.t * 9.0).sin() * 0.8 } else { 0.0 };
        // It comes out of the ground, so what's still below isn't there yet.
        let rise = (self.up / HIGH as f32).min(1.0);
        let mut place = Place::new(x + sway * scale, ground - (self.up - HIGH as f32).max(0.0) * scale, scale);
        place.tall = rise.max(0.1);
        canvas.outline(&foot.looking(looks), place, 0.4);
        canvas.sprite(&foot.looking(looks), place, &|c| c);
        if self.new && self.rest > JAR - 0.35 {
            let falls = ((JAR - self.rest) / 0.35).max(0.0);
            let bottom = place.ground + 2.0 * scale - falls * falls * ground;
            jar(canvas, (place.x, bottom), scale, 1.0);
            if self.has_lint()
                && let Some(moth) = sprites.get(if (self.t * 14.0).sin() > 0.0 { "moth-up" } else { "moth-down" })
            {
                let near = 1.0 - smooth(((self.rest - AWAY + 0.6) / 0.5).min(1.0));
                canvas.sprite(moth, Place::new(place.x, bottom - (JAR_HIGH + 1.0 + near * 30.0) * scale, scale), &|c| c);
            }
        }
    }
}

const JAR_WIDE: f32 = 21.0;
const JAR_HIGH: f32 = 22.0;

/// A jar with its bottom in the middle at `at`. What's in it has to be drawn first.
fn jar(canvas: &mut Canvas, at: (f32, f32), scale: f32, there: f32) {
    let half = (JAR_WIDE / 2.0) as i32;
    let glass = (170, 214, 226);
    let mut dot = |dx: i32, up: i32, color: Rgb, amount: f32| canvas.dot(at.0 + dx as f32 * scale, at.1 - (up as f32 + 0.5) * scale, scale, color, amount * there);
    for up in 0..JAR_HIGH as i32 - 3 {
        // Round at the bottom, and narrower at the top.
        let in_by = match up {
            0 => 1,
            u if u == JAR_HIGH as i32 - 4 => 2,
            u if u == JAR_HIGH as i32 - 5 => 1,
            _ => 0,
        };
        for dx in -(half - in_by)..=half - in_by {
            let edge = dx.abs() == half - in_by || up == 0;
            let shine = (dx == 3 - half && (4..13).contains(&up)) || (dx == 4 - half && (9..13).contains(&up));
            dot(dx, up, if shine { WHITE } else { glass }, if edge { 0.55 } else if shine { 0.6 } else { 0.07 });
        }
    }
    for (up, brass) in [(JAR_HIGH as i32 - 3, (150, 108, 48)), (JAR_HIGH as i32 - 2, (206, 160, 74)), (JAR_HIGH as i32 - 1, (232, 190, 104))] {
        for dx in -(half - 2)..=half - 2 {
            let hole = up == JAR_HIGH as i32 - 1 && dx.rem_euclid(4) == 2;
            dot(dx, up, if hole { DARK } else { brass }, 1.0);
        }
    }
}

/// The shelf in your notebook. `at` is which jar is in the middle: between two of them while you're on your way.
pub fn shelf(game: &Game, buf: &mut Buffer, area: Rect, codes: &[String], at: f32) {
    let mut canvas = Canvas::on(area, (24, 19, 32));
    let (w, h) = (canvas.w as f32, canvas.h as f32);
    let scale = ((h - 5.0) / (JAR_HIGH + 4.0)).floor().clamp(1.0, 3.0);
    let board = h - 2.0 - 2.0 * scale;
    let middle = (w / 2.0).floor();
    // A lamp somewhere above the middle.
    for y in 0..canvas.h {
        for x in 0..canvas.w {
            let (dx, dy) = ((x as f32 - middle) / (w * 0.42), (y as f32 - board * 0.6) / (h * 0.75));
            let light = (1.0 - (dx * dx + dy * dy).sqrt()).max(0.0);
            canvas.blend(x, y, (255, 214, 150), light * light * 0.17);
        }
    }
    let step = (JAR_WIDE + 6.0) * scale;
    let mut names = Vec::new();
    for (i, code) in codes.iter().enumerate() {
        let x = middle + ((i as f32 - at) * step).round();
        if x < -step || x > w + step {
            continue;
        }
        let near = (1.0 - (i as f32 - at).abs()).clamp(0.0, 1.0);
        let own = i as f32 * 2.3 + code.bytes().last().unwrap_or(0) as f32;
        // Up the glass, a rest, and down again.
        let t = game.clock * 0.35 + own;
        let climbs = (t.sin() * 1.6).clamp(-1.0, 1.0) * 0.5 + 0.5;
        let moves = (t.sin() * 1.6).abs() < 1.0;
        let gaze = match (game.clock * 0.6 + own).rem_euclid(7.0) {
            t if t < 0.09 => Gaze::Shut,
            t if t < 1.3 => Gaze::Left,
            t if (3.0..4.3).contains(&t) => Gaze::Right,
            _ => Gaze::Ahead,
        };
        let bug = sprite(code, moves && (game.clock * 7.0) as i32 % 2 == 0).looking(gaze);
        let mut place = Place::new(x + ((t * 0.7).sin() * 1.4).round() * scale, board - (1.0 + (climbs * 4.0).round()) * scale, scale);
        place.tint = (DARK, 0.45 * (1.0 - near));
        canvas.sprite(&bug, place, &|c| c);
        jar(&mut canvas, (x, board), scale, 0.5 + 0.5 * near);
        names.push((x, code, near));
    }
    if codes.is_empty() {
        // The jar is ready. Now it only needs somebody to move in.
        jar(&mut canvas, (middle, board), scale, 0.8);
        let up = (game.clock * 14.0).sin() > 0.0;
        if let Some(moth) = game.sprites.get(if up { "moth-up" } else { "moth-down" }) {
            let (dx, dy) = ((game.clock * 1.1).sin() * 3.0, (game.clock * 1.9).sin() * 1.5);
            canvas.sprite(moth, Place::new(middle + (15.0 + dx) * scale, board - (17.0 + dy) * scale, scale), &|c| c);
        }
    }
    for y in 0..(2.0 * scale) as i32 {
        for x in 0..canvas.w {
            let away = ((x as f32 - middle) / (w * 0.5)).abs();
            canvas.blend(x, board as i32 + y, if y < scale as i32 { (128, 92, 116) } else { (82, 58, 84) }, 1.0 - 0.6 * away * away);
        }
    }
    canvas.show(buf, area);
    let row = area.bottom() - 1;
    for (x, code, near) in names {
        let left = x - code.len() as f32 / 2.0;
        if left >= 0.0 && left + (code.len() as f32) < w {
            buf.set_string(area.x + left as u16, row, code, if near > 0.5 { bold(paint::GOLD) } else { fg(paint::FAINT) });
        }
    }
}

/// How far the shelf has moved after `t` seconds, from one jar to the next: a push, and it runs out.
pub fn slide(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * ((t / 0.35).min(1.0) * PI / 2.0).sin()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lint;

    #[test]
    fn every_error_has_a_bug_that_looks_at_you() {
        let mut seen = std::collections::HashMap::new();
        for (code, _, _) in lint::ERRORS {
            for step in [false, true] {
                let bug = sprite(code, step);
                assert_eq!(bug.eyes.len(), 2, "{code} has {} eyes", bug.eyes.len());
            }
            seen.entry(traits(code)).or_insert_with(Vec::new).push(code);
        }
        let twins: Vec<_> = seen.values().filter(|all| all.len() > 1).collect();
        assert!(twins.len() <= 2, "{twins:?}");
    }

    #[test]
    fn an_old_one_climbs_out_and_a_new_one_is_carried_out() {
        for new in [false, true] {
            let mut bug = Crawler::new("E0382", new, 30.0);
            let (mut noises, mut t) = (Vec::new(), 0.0);
            while !bug.is_gone(30.0) {
                noises.extend(bug.tick(0.02).map(|p| p.noise));
                t += 0.02;
                assert!(t < 8.0, "it's still here");
            }
            assert_eq!(noises.contains(&Noise::Clink), new);
        }
        // Somebody who writes on doesn't want to wait for a bug.
        let mut bug = Crawler::new("E0382", false, 30.0);
        bug.hurry();
        let ticks = (0..400).take_while(|_| {
            bug.tick(0.02);
            !bug.is_gone(30.0)
        });
        assert!(ticks.count() < 110);
    }
}
