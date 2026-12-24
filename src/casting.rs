//! While the compiler reads your code, you see where it goes: letter by letter it flies out of the
//! editor, once around your blade, and in. If it compiles, the blade keeps glowing for the whole
//! fight. If it doesn't, it all falls out again.
//!
//! Nobody knows how long the compiler takes. So everything here only asks "how long has it been?",
//! and when the code is over, it starts again from the front.

use crate::moves::smooth;
use crate::paint;
use crate::pixels::{Rgb, mix};
use crate::sound::{Noise, Play};
use ratatui::style::Color;
use std::f32::consts::TAU;

/// Seconds between two letters, and how long each of them flies.
const GAP: f32 = 0.026;
const FLIES: f32 = 0.75;
/// The last ones hurry up when the compiler is done, and for a moment some more still come. A fast computer is done
/// before you've seen anything.
const HURRY: f32 = 3.4;
const MORE: f32 = 0.24;
/// How long the whole thing goes on after the answer.
const GOOD: f32 = 0.55;
const BAD: f32 = 2.1;
/// As many letters fall out of the blade when it goes wrong.
const FALL: usize = 26;

/// One letter in the air. `x` and `y` are in dots.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Letter {
    pub char: char,
    pub color: Rgb,
    pub x: f32,
    pub y: f32,
    /// 1.0 is there, 0.0 is gone.
    pub there: f32,
}

/// Where things are in the picture, in dots.
#[derive(Debug, Clone, Copy)]
pub struct Spots {
    /// The edge where the letters come in, and how high up they do.
    pub door: (f32, f32),
    pub blade: (f32, f32),
    pub ground: f32,
    /// How many dots a dot of the sprites has.
    pub scale: f32,
}

pub struct Casting {
    letters: Vec<(char, Rgb)>,
    t: f32,
    /// When the answer came, and whether it was a good one.
    end: Option<(f32, bool)>,
}

impl Casting {
    pub fn new(code: &str) -> Self {
        let lines = paint::code(code);
        let letters = lines
            .iter()
            .flat_map(|line| &line.spans)
            .flat_map(|span| {
                let color = if let Some(Color::Rgb(r, g, b)) = span.style.fg { (r, g, b) } else { (220, 214, 226) };
                span.content.chars().filter(|c| !c.is_whitespace()).map(move |c| (c, color)).collect::<Vec<_>>()
            })
            .collect();
        Self { letters, t: 0.0, end: None }
    }

    /// Moves on, and gives back what's heard: a small tone for every fifth letter that goes in, higher and higher.
    pub fn tick(&mut self, dt: f32) -> Option<Play> {
        let before = self.arrived();
        self.t += dt;
        let now = self.arrived();
        let tone = (now / 5) as f32;
        (now / 5 > before / 5 && self.end.is_none()).then(|| Noise::Tick.loud(0.22).pitch(1.2 + (tone * 0.045).min(0.9)))
    }

    /// The compiler has an answer.
    pub fn ends(&mut self, good: bool) {
        self.end.get_or_insert((self.t, good));
    }

    pub fn is_over(&self) -> bool {
        self.end.is_some_and(|(at, good)| self.t - at > if good { GOOD } else { BAD })
    }

    /// Is the blade still up?
    pub fn holds(&self) -> bool {
        self.end.is_none_or(|(at, good)| self.t - at < if good { 0.4 } else { 0.18 })
    }

    fn arrived(&self) -> usize {
        ((self.t - FLIES).max(0.0) / GAP) as usize
    }

    /// How much light is in the blade, from 0.0 to 1.0.
    pub fn charge(&self) -> f32 {
        let filled = 1.0 - (-(self.arrived() as f32) / 30.0).exp();
        match self.end {
            None => filled * 0.75,
            Some((at, true)) => filled * 0.75 + (1.0 - filled * 0.75) * smooth(((self.t - at) / 0.3).min(1.0)),
            Some((at, false)) => filled * 0.75 * (1.0 - ((self.t - at) / 0.2).min(1.0)),
        }
    }

    /// The ring of light when it's all in: how big it is, and how bright.
    pub fn ring(&self) -> Option<(f32, f32)> {
        let (at, _) = self.end.filter(|(_, good)| *good)?;
        let p = (self.t - at - 0.18) / (GOOD - 0.18);
        (0.0..1.0).contains(&p).then(|| (3.0 + smooth(p) * 13.0, (1.0 - p) * 0.8))
    }

    /// All letters that are in the air now.
    pub fn letters(&self, spots: Spots) -> Vec<Letter> {
        if self.letters.is_empty() {
            return Vec::new();
        }
        let stop = self.end.map_or(self.t, |(at, _)| at);
        let first = ((stop - FLIES).max(0.0) / GAP) as usize;
        let more = match self.end {
            Some((at, true)) => (self.t - at).min(MORE) * HURRY,
            _ => 0.0,
        };
        let last = ((stop + more) / GAP) as usize;
        let mut all: Vec<Letter> = Vec::new();
        for n in first..=last {
            let (char, color) = self.letters[n % self.letters.len()];
            let part = (stop - n as f32 * GAP) / FLIES;
            match self.end {
                None if part < 1.0 => all.push(flying(n, char, color, part, spots)),
                Some((at, true)) => {
                    let part = part + (self.t - at) * HURRY / FLIES;
                    if part < 1.0 {
                        all.push(flying(n, char, color, part, spots));
                    }
                }
                Some((at, false)) if part < 1.0 => {
                    let from = flying(n, char, color, part, spots);
                    all.push(falling(from, (own(n, 5) - 0.5) * 8.0, 0.0, self.t - at, n, spots));
                }
                _ => {}
            }
        }
        if let Some((at, false)) = self.end {
            // What was in there already comes out again, in all directions.
            for n in 0..FALL.min(first) {
                let (char, color) = self.letters[(n * 7) % self.letters.len()];
                let from = Letter { char, color, x: spots.blade.0, y: spots.blade.1, there: 1.0 };
                let (side, up) = ((own(n, 6) - 0.45) * 44.0, 8.0 + own(n, 7) * 16.0);
                all.push(falling(from, side, up, self.t - at, n + 100, spots));
            }
        }
        all
    }
}

/// From the editor to the blade, and around it, closer and closer.
fn flying(n: usize, char: char, color: Rgb, part: f32, spots: Spots) -> Letter {
    let from = (spots.door.0, spots.door.1 + (own(n, 1) - 0.5) * 7.0 * spots.scale);
    let way = smooth((part / 0.62).clamp(0.0, 1.0));
    // A bow, so that they go over the head of whoever stands there.
    let bow = (way * std::f32::consts::PI).sin() * (1.0 + own(n, 2) * 3.0) * spots.scale;
    let round = smooth((part / 0.5).min(1.0)) * (1.0 - smooth(((part - 0.6) / 0.4).clamp(0.0, 1.0)));
    let angle = part * 9.0 + own(n, 3) * TAU;
    let far = (6.0 + own(n, 4) * 3.0) * spots.scale * round;
    Letter {
        char,
        color: mix(color, (214, 252, 255), smooth(((part - 0.7) / 0.3).clamp(0.0, 1.0)) * 0.8),
        x: from.0 + (spots.blade.0 - from.0) * way + angle.cos() * far,
        y: from.1 + (spots.blade.1 - from.1) * way - bow + angle.sin() * far * 0.8,
        there: (part * 8.0).min(1.0),
    }
}

/// Down it goes, one small hop on the floor, and there it lies until it fades.
fn falling(from: Letter, side: f32, up: f32, t: f32, n: usize, spots: Spots) -> Letter {
    let (scale, pull) = (spots.scale, 95.0);
    let deep = ((spots.ground - from.y) / scale).max(0.0);
    let lands = (up + (up * up + 2.0 * pull * deep).sqrt()) / pull;
    let hops = 0.16 + own(n, 8) * 0.1;
    let y = match t {
        t if t < lands => from.y - (up * t - pull * t * t / 2.0) * scale,
        t if t < lands + hops => spots.ground - pull / 2.0 * (t - lands) * (lands + hops - t) * scale,
        _ => spots.ground,
    };
    let x = from.x + side * t.min(lands + hops) * scale;
    let red = smooth((t / 0.25).min(1.0));
    Letter { color: mix(from.color, (232, 92, 86), red * 0.85), x, y, there: from.there * (1.0 - ((t - BAD + 0.7) / 0.6).clamp(0.0, 1.0)), ..from }
}

/// A number from 0.0 to 1.0 that belongs to this letter: the same in every picture.
fn own(n: usize, salt: u32) -> f32 {
    let n = (n as u32 + 1).wrapping_mul(374_761_393).wrapping_add(salt.wrapping_mul(2_246_822_519));
    let n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) % 1000) as f32 / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPOTS: Spots = Spots { door: (100.0, 12.0), blade: (30.0, 10.0), ground: 40.0, scale: 2.0 };

    #[test]
    fn it_reads_as_long_as_the_compiler_does() {
        let mut casting = Casting::new("fn a() { 1 }");
        let mut noises = 0;
        for _ in 0..400 {
            noises += usize::from(casting.tick(0.02).is_some());
            assert!(!casting.letters(SPOTS).is_empty());
            assert!(casting.charge() < 0.76 && casting.holds() && !casting.is_over());
        }
        assert!(noises > 20, "{noises}");
        casting.ends(true);
        for _ in 0..40 {
            casting.tick(0.02);
        }
        assert!(casting.letters(SPOTS).is_empty() && casting.charge() == 1.0 && casting.is_over());
    }

    #[test]
    fn what_does_not_compile_ends_up_on_the_floor() {
        let mut casting = Casting::new("fn a() -> i32 { let x = 1; x + 2 }");
        for _ in 0..100 {
            casting.tick(0.02);
        }
        casting.ends(false);
        for _ in 0..64 {
            casting.tick(0.02);
        }
        let all = casting.letters(SPOTS);
        assert!(all.len() > 30, "{}", all.len());
        assert!(all.iter().all(|l| l.y == SPOTS.ground), "{all:?}");
        for _ in 0..50 {
            casting.tick(0.02);
        }
        assert!(casting.is_over() && casting.charge() == 0.0);
    }

    #[test]
    fn no_code_no_letters() {
        let mut casting = Casting::new(" \n ");
        casting.tick(1.0);
        assert!(casting.letters(SPOTS).is_empty());
    }
}
