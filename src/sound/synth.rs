//! Makes sounds out of nothing but arithmetic. There isn't a single sound file in this game.
//!
//! A sound is a long list of numbers that says where the speaker should be, 44,100 times per
//! second. A sine wave in that list is a soft whistle. Random numbers are a hiss. Put a few of
//! those on top of each other, let each one get quieter at its own speed, and you have a sword.

use std::f32::consts::{PI, TAU};

/// How many numbers make one second.
pub const RATE: f32 = 44_100.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Wave {
    /// A whistle.
    Sine,
    /// Nearly as soft, a bit like a flute.
    Triangle,
    /// Hollow, like an old game console.
    Square,
    /// Full and buzzing, like a trumpet or a voice.
    Saw,
    /// Random numbers. The pitch says which part of the hiss gets through: low is a rumble, high a
    /// spray.
    Hiss,
}

/// One layer of a sound. A whole sound is a few of these.
#[derive(Debug, Clone, Copy)]
pub struct Layer {
    pub wave: Wave,
    /// When it starts and how long it takes, in seconds.
    pub at: f32,
    pub long: f32,
    /// The pitch at the start and at the end, in waves per second. It glides from one to the other.
    pub from: f32,
    pub to: f32,
    pub loud: f32,
    /// Seconds until it's at its loudest.
    pub rise: f32,
    /// How it dies away: 1.0 in a straight line, 3.0 like something that was struck.
    pub fall: f32,
    /// Makes the pitch wobble: how often per second, and how far (0.05 is a little).
    pub wobble: (f32, f32),
    /// Takes the sharp edge off: nothing above this pitch gets through. Zero leaves it as it is.
    pub dull: f32,
}

impl Layer {
    pub fn new(wave: Wave, at: f32, long: f32, from: f32, to: f32, loud: f32) -> Self {
        Self { wave, at, long, from, to, loud, rise: 0.003, fall: 2.0, wobble: (0.0, 0.0), dull: 0.0 }
    }
}

/// A sound in the making.
pub struct Sheet {
    pub samples: Vec<f32>,
    dice: u32,
}

impl Default for Sheet {
    fn default() -> Self {
        Self { samples: Vec::new(), dice: 0x2F6E_2B17 }
    }
}

impl Sheet {
    pub fn new(layers: &[Layer]) -> Self {
        let mut sheet = Self::default();
        for layer in layers {
            sheet.add(*layer);
        }
        sheet
    }

    /// Makes room for something that lasts until `end`, and gives back its first and last place.
    fn room(&mut self, at: f32, long: f32) -> (usize, usize) {
        let (first, last) = ((at * RATE) as usize, ((at + long) * RATE) as usize);
        if self.samples.len() < last {
            self.samples.resize(last, 0.0);
        }
        (first, last)
    }

    /// A random number from -1.0 to 1.0.
    pub fn noise(&mut self) -> f32 {
        self.dice ^= self.dice << 13;
        self.dice ^= self.dice >> 17;
        self.dice ^= self.dice << 5;
        self.dice as f32 / u32::MAX as f32 * 2.0 - 1.0
    }

    pub fn add(&mut self, l: Layer) {
        let (first, last) = self.room(l.at, l.long);
        let mut turn = 0.0_f32;
        let mut hiss = Filter::default();
        let mut soft = Filter::default();
        for i in first..last {
            let t = (i - first) as f32 / RATE;
            let part = t / l.long;
            let pitch = l.from * (l.to / l.from).powf(part) * (1.0 + (t * l.wobble.0 * TAU).sin() * l.wobble.1);
            let step = pitch / RATE;
            turn = (turn + step).fract();
            let mut value = match l.wave {
                Wave::Sine => (turn * TAU).sin(),
                Wave::Triangle => 1.0 - 4.0 * (turn - 0.5).abs(),
                Wave::Square => {
                    let half = (turn + 0.5).fract();
                    let edge = if turn < 0.5 { 1.0 } else { -1.0 };
                    edge + smooth_edge(turn, step) - smooth_edge(half, step)
                }
                Wave::Saw => saw(turn, step),
                Wave::Hiss => {
                    let raw = self.noise();
                    hiss.band(raw, pitch, 0.7) * 2.2
                }
            };
            if l.dull > 0.0 {
                value = soft.low(value, l.dull);
            }
            self.samples[i] += value * l.loud * shape(t, l.long, l.rise, l.fall);
        }
    }

    /// Puts another sheet on top of this one.
    pub fn mix(&mut self, other: Sheet, loud: f32) {
        if self.samples.len() < other.samples.len() {
            self.samples.resize(other.samples.len(), 0.0);
        }
        for (mine, theirs) in self.samples.iter_mut().zip(&other.samples) {
            *mine += theirs * loud;
        }
    }

    /// Something bouncing back from the walls, a few times, softer and softer.
    pub fn echo(&mut self, after: f32, keeps: f32, times: usize) {
        let step = (after * RATE) as usize;
        let end = self.samples.len();
        self.samples.resize(end + step * times, 0.0);
        for i in step..self.samples.len() {
            self.samples[i] += self.samples[i - step] * keeps;
        }
    }

    /// Brings the loudest moment to `peak`, and makes sure the end doesn't click.
    pub fn finish(mut self, peak: f32) -> Vec<f32> {
        // A speaker that rests off its middle clicks when the sound ends, so take the average out.
        let mean = self.samples.iter().sum::<f32>() / self.samples.len().max(1) as f32;
        let loudest = self.samples.iter().fold(1e-6_f32, |most, s| most.max((s - mean).abs()));
        let fade = (0.004 * RATE) as usize;
        let count = self.samples.len();
        for (i, s) in self.samples.iter_mut().enumerate() {
            let edge = (i.min(count - 1 - i) as f32 / fade as f32).min(1.0);
            // The start may be sharp, that's what makes a hit a hit. Only the end is faded.
            let edge = if i < count / 2 { 1.0 } else { edge };
            *s = (*s - mean * edge) / loudest * peak * edge;
        }
        self.samples
    }
}

/// Loudness over time: up in `rise` seconds, then down, faster at first when `fall` is high.
fn shape(t: f32, long: f32, rise: f32, fall: f32) -> f32 {
    if t < rise {
        return t / rise;
    }
    (1.0 - (t - rise) / (long - rise).max(1e-4)).max(0.0).powf(fall)
}

/// A saw jumps back once per wave. Jumping in no time at all makes ugly extra tones, so the jump is
/// rounded off a little.
fn saw(turn: f32, step: f32) -> f32 {
    2.0 * turn - 1.0 - smooth_edge(turn, step)
}

fn smooth_edge(turn: f32, step: f32) -> f32 {
    if turn < step {
        let t = turn / step;
        t + t - t * t - 1.0
    } else if turn > 1.0 - step {
        let t = (turn - 1.0) / step;
        t * t + t + t + 1.0
    } else {
        0.0
    }
}

/// Lets a part of a sound through. It remembers two numbers, and that's enough to tell high from
/// low.
#[derive(Debug, Clone, Copy, Default)]
pub struct Filter {
    a: f32,
    b: f32,
}

impl Filter {
    /// Gives back (what's below `pitch`, what's around it). `ring` is how picky it is.
    fn step(&mut self, value: f32, pitch: f32, ring: f32) -> (f32, f32) {
        let g = (PI * (pitch / RATE).clamp(0.0005, 0.45)).tan();
        let k = 1.0 / ring;
        let high = (value - (g + k) * self.a - self.b) / (1.0 + g * (g + k));
        let band = g * high + self.a;
        let low = g * band + self.b;
        self.a = g * high + band;
        self.b = g * band + low;
        (low, band)
    }

    pub fn low(&mut self, value: f32, pitch: f32) -> f32 {
        self.step(value, pitch, 0.7).0
    }

    pub fn band(&mut self, value: f32, pitch: f32, ring: f32) -> f32 {
        self.step(value, pitch, ring).1 / ring
    }
}

// Voices.

/// The shape of a mouth. These two pitches are what makes an "ah" an "ah".
type Mouth = (f32, f32);
const AH: Mouth = (800.0, 1250.0);
const EH: Mouth = (520.0, 1850.0);
const EE: Mouth = (300.0, 2300.0);
const OH: Mouth = (460.0, 850.0);
const OO: Mouth = (330.0, 720.0);
const SHUT: Mouth = (220.0, 500.0);

/// What a monster wants to say.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mood {
    Hello,
    Attack,
    Ouch,
    Rest,
    Bye,
}

/// A throat. The number decides who it belongs to, so everybody always sounds like themselves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Throat {
    pub who: u32,
    /// Bosses are bigger, and it shows.
    pub deep: bool,
}

impl Throat {
    /// Makes a throat from a name, so that a new monster has a voice before anybody thinks about it.
    pub fn of(name: &str, deep: bool) -> Self {
        let who = name.bytes().fold(0x811C_9DC5_u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193));
        Self { who: who ^ (who >> 15), deep }
    }

    /// Picks something about this throat: a number below `count`. `what` tells the picks apart.
    fn pick(self, what: u32, count: u32) -> u32 {
        (self.who.wrapping_mul(0x9E37_79B1).rotate_left(what * 5 + 3) >> 7) % count
    }

    fn part(self, what: u32) -> f32 {
        self.pick(what, 1000) as f32 / 999.0
    }

    /// The pitch it speaks at.
    pub fn pitch(self) -> f32 {
        let pitch = 135.0 * 3.3_f32.powf(self.part(0));
        if self.deep { 62.0 + pitch * 0.12 } else { pitch }
    }
}

/// One syllable: from when to when, the pitch at its start, middle and end (1.0 is the usual one),
/// and how the mouth moves.
struct Syllable {
    at: f32,
    long: f32,
    tune: [f32; 3],
    mouth: [Mouth; 2],
    loud: f32,
}

/// Lets somebody say something. No words, but you know what they mean.
pub fn speak(throat: Throat, mood: Mood) -> Vec<f32> {
    let slow = if throat.deep { 1.7 } else { 0.85 + throat.part(1) * 0.4 };
    let open = [AH, OH, EH, AH][throat.pick(2, 4) as usize];
    let other = [OO, EE, OH, EH][throat.pick(3, 4) as usize];
    let s = |at: f32, long: f32, tune: [f32; 3], mouth: [Mouth; 2], loud: f32| Syllable { at: at * slow, long: long * slow, tune, mouth, loud };
    let words = match mood {
        // "Mwah-oh?" Up at the end, because it's a question.
        Mood::Hello => match throat.pick(4, 3) {
            0 => vec![s(0.0, 0.16, [0.95, 1.05, 1.0], [other, open], 0.8), s(0.19, 0.24, [1.0, 1.1, 1.5], [open, other], 1.0)],
            1 => vec![s(0.0, 0.34, [0.9, 1.3, 1.1], [other, open], 1.0)],
            _ => vec![
                s(0.0, 0.1, [1.0, 1.1, 1.1], [open, other], 0.8),
                s(0.13, 0.1, [1.1, 1.2, 1.2], [open, other], 0.9),
                s(0.26, 0.2, [1.2, 1.3, 1.0], [open, open], 1.0),
            ],
        },
        Mood::Attack => vec![s(0.0, 0.26, [0.8, 1.45, 1.0], [other, AH], 1.0)],
        Mood::Ouch => match throat.pick(5, 2) {
            0 => vec![s(0.0, 0.17, [1.9, 1.7, 1.0], [AH, OO], 1.0)],
            _ => vec![s(0.0, 0.2, [1.4, 2.1, 1.5], [EH, EE], 1.0)],
        },
        Mood::Rest => vec![s(0.0, 0.42, [1.1, 0.9, 0.62], [AH, OO], 0.7)],
        // Falling over, and making the most of it.
        Mood::Bye => vec![s(0.0, 0.2, [1.7, 1.8, 1.4], [EH, AH], 1.0), s(0.2, 0.6, [1.4, 1.0, 0.45], [AH, OO], 0.9)],
    };
    let mut sheet = Sheet::new(&[]);
    // Some buzz, some sound hollow, some purr, and some can only whistle.
    let kind = throat.pick(8, 5);
    // A little hoarse, a little shaky, or neither.
    let hoarse = 0.04 + 0.14 * throat.part(6).powi(2);
    let shaky = 0.01 + 0.045 * throat.part(7);
    let small = 1.0 + 0.35 * throat.part(0) - if throat.deep { 0.28 } else { 0.0 };
    let base = throat.pitch() * if mood == Mood::Attack { 0.9 } else { 1.0 };
    for word in words {
        let (first, last) = sheet.room(word.at, word.long);
        let (mut turn, mut lower, mut upper, mut chest) = (0.0_f32, Filter::default(), Filter::default(), Filter::default());
        for i in first..last {
            let t = (i - first) as f32 / RATE;
            let part = t / word.long;
            let [a, b, c] = word.tune;
            let tune = if part < 0.5 { a + (b - a) * part * 2.0 } else { b + (c - b) * (part * 2.0 - 1.0) };
            let pitch = base * tune * (1.0 + (t * 23.0).sin() * shaky);
            let step = pitch / RATE;
            turn = (turn + step).fract();
            let breath = sheet.noise() * hoarse;
            let throat_sound = breath
                + match kind {
                    0 => saw(turn, step) - saw((turn + 0.5).fract(), step),
                    1 => saw(turn, step) * (1.0 - 0.7 * (0.5 + 0.5 * (t * 27.0 * TAU).sin())),
                    2 => (turn * TAU).sin() * 1.3 + (turn * TAU * 2.0).sin() * 0.3,
                    _ => saw(turn, step),
                };
            // The lips open first. That's what makes it start with a "b" or an "m".
            let lips = (t / 0.035).min(1.0);
            let glide = part * part * (3.0 - 2.0 * part);
            let mouth = |one: f32, two: f32, shut: f32| {
                let open = one + (two - one) * glide;
                (shut + (open - shut) * lips) * small
            };
            let low = mouth(word.mouth[0].0, word.mouth[1].0, SHUT.0);
            let high = mouth(word.mouth[0].1, word.mouth[1].1, SHUT.1);
            let value = lower.band(throat_sound, low, 5.0) + upper.band(throat_sound, high, 8.0) * 0.6 + chest.low(throat_sound, pitch * 1.6) * 0.28;
            sheet.samples[i] += value * word.loud * shape(t, word.long, 0.018, 0.7) * (0.55 + 0.45 * lips);
        }
    }
    sheet.finish(1.0)
}
