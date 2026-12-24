//! The musicians. Each one turns a note into numbers.
//!
//! They're made of the same few things as all the other sounds: waves, hiss, and something that
//! dies away. What makes a flute a flute is mostly how it starts, and what makes a harp a harp is
//! that it's a string: a short noise that runs in a circle, and loses a little each time around.

use super::synth::{Filter, RATE};
use std::f32::consts::{PI, TAU};

/// Who plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Player {
    /// A plucked string, warm.
    Harp,
    /// The same with a rounder body, for the fire.
    Guitar,
    /// Blown, with a little breath in it.
    Flute,
    /// Four strings and a bow. It sounds like somebody big who has thought about it for a long time.
    Cello,
    /// A small box with a handle, that somebody has left behind.
    MusicBox,
    /// Bars of metal with a fan under them, so that every note trembles. Hotels have one, next to the lifts.
    Vibes,
    /// Wooden bars.
    Marimba,
    /// Several people who hum the same note for a long time.
    Pad,
    Bass,
    Drum,
    Snare,
    Shaker,
    Wood,
}

/// One note.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Note {
    pub player: Player,
    /// Counted in keys of a piano, 69 is the A that orchestras tune to.
    pub key: f32,
    /// When, and for how long, in seconds.
    pub at: f32,
    pub long: f32,
    pub loud: f32,
    /// -1.0 is left, 1.0 is right.
    pub side: f32,
}

/// Twelve keys further up, everything swings twice as fast.
pub fn pitch(key: f32) -> f32 {
    440.0 * 2.0_f32.powf((key - 69.0) / 12.0)
}

/// How long it takes until the last note of a bar has gone, room included.
pub const TAIL: f32 = 4.5;

/// A piece of music in the making, for two ears.
pub struct Sheet2 {
    pub frames: Vec<[f32; 2]>,
    dice: u32,
}

impl Sheet2 {
    pub fn new(seconds: f32, seed: u32) -> Self {
        Self { frames: vec![[0.0; 2]; ((seconds + TAIL) * RATE) as usize], dice: seed | 1 }
    }

    fn noise(&mut self) -> f32 {
        self.dice ^= self.dice << 13;
        self.dice ^= self.dice >> 17;
        self.dice ^= self.dice << 5;
        self.dice as f32 / u32::MAX as f32 * 2.0 - 1.0
    }

    pub fn play(&mut self, note: Note) {
        let freq = pitch(note.key);
        let side = note.side.clamp(-1.0, 1.0);
        // The further to one side, the quieter in the other ear, and as loud as before in both together.
        let turn = (side + 1.0) * PI / 4.0;
        let ears = (turn.cos() * note.loud, turn.sin() * note.loud);
        match note.player {
            Player::Harp => self.string(note, freq, ears, 0.42, 2.6),
            Player::Guitar => self.string(note, freq, ears, 0.24, 3.2),
            Player::Flute => self.flute(note, freq, ears),
            // An octave below everybody else, where it's warm.
            Player::Cello => self.cello(note, freq / 2.0, ears),
            Player::MusicBox => self.bars(note, freq, ears, &[(1.0, 1.0, 1.1), (2.0, 0.16, 0.8), (3.01, 0.22, 0.5), (5.42, 0.06, 0.16)], 0.0),
            Player::Vibes => self.bars(note, freq, ears, &[(1.0, 1.0, 1.5), (4.0, 0.13, 0.5), (10.1, 0.03, 0.09)], 0.3),
            Player::Marimba => self.bars(note, freq, ears, &[(1.0, 1.0, 0.55), (3.93, 0.26, 0.13), (9.2, 0.08, 0.04)], 0.0),
            Player::Bass => self.bars(note, freq, ears, &[(1.0, 1.0, 0.95), (2.0, 0.34, 0.6), (3.0, 0.1, 0.3)], 0.0),
            Player::Pad => self.pad(note, freq),
            Player::Drum => self.drum(note, freq, ears),
            Player::Snare => self.hiss(note, ears, 1900.0, 0.16, 0.002),
            Player::Shaker => self.hiss(note, ears, 6200.0, 0.07, 0.018),
            Player::Wood => self.bars(note, freq, ears, &[(1.0, 1.0, 0.05), (1.51, 0.5, 0.035)], 0.0),
        }
    }

    fn add(&mut self, i: usize, value: f32, ears: (f32, f32)) {
        if let Some(frame) = self.frames.get_mut(i) {
            frame[0] += value * ears.0;
            frame[1] += value * ears.1;
        }
    }

    /// A string. The noise of the pluck goes round and round in a list that's exactly one wave long. Each
    /// time it comes by, two neighbours are averaged. That takes the sharp parts out first, as in a real string.
    fn string(&mut self, note: Note, freq: f32, ears: (f32, f32), bright: f32, rings: f32) {
        let wave = RATE / freq;
        // High strings would be gone too soon if they lost as much each time as low ones.
        let blend = (0.5 * (330.0 / freq).sqrt()).clamp(0.12, 0.5);
        let round = wave - blend;
        let count = round.ceil() as usize + 2;
        let mut string = vec![0.0_f32; count];
        let mut soft = 0.0;
        for place in &mut string[..wave as usize] {
            soft += (self.noise() - soft) * bright;
            *place = soft;
        }
        // Plucked a fifth of the way along, not in the middle.
        let fifth = (wave * 0.2) as usize;
        for i in (fifth..wave as usize).rev() {
            string[i] -= string[i - fifth] * 0.8;
        }
        let size = (string.iter().map(|v| v * v).sum::<f32>() / wave).sqrt().max(1e-4);
        let gain = 0.34 / size;
        let ring = rings * (220.0 / freq).powf(0.35).clamp(0.45, 1.5);
        let keeps = 10.0_f32.powf(-3.0 * wave / (ring * RATE));
        let first = (note.at * RATE) as usize;
        let last = ((note.long + 0.12) * RATE) as usize;
        let total = ((ring * RATE) as usize).min(last.max((ring * 0.75 * RATE) as usize));
        let mut before = 0.0;
        // `string` is used as a ring: what we write now is read again one wave later.
        for n in 0..total {
            let read = n as f32 + count as f32 - round;
            let (whole, part) = (read as usize, read.fract());
            let at = |i: usize| string[i % count];
            let old = if n < wave as usize { string[n % count] } else { at(whole) * (1.0 - part) + at(whole + 1) * part };
            let value = if n < wave as usize { old } else { keeps * (old * (1.0 - blend) + before * blend) };
            before = old;
            string[n % count] = value;
            let fade = ((total - n) as f32 / (0.05 * RATE)).min(1.0);
            let start = (n as f32 / 40.0).min(1.0);
            self.add(first + n, value * gain * fade * start, ears);
        }
    }

    fn flute(&mut self, note: Note, freq: f32, ears: (f32, f32)) {
        let first = (note.at * RATE) as usize;
        let total = ((note.long + 0.14) * RATE) as usize;
        let (mut turn, mut air) = (0.0_f32, Filter::default());
        for n in 0..total {
            let t = n as f32 / RATE;
            // It starts a little too low and finds its note, and only then it begins to sing.
            let sings = ((t - 0.28) / 0.5).clamp(0.0, 1.0) * 0.0055 * (t * 5.1 * TAU).sin();
            let finds = -0.012 * (-t * 38.0).exp();
            turn = (turn + freq * (1.0 + sings + finds) / RATE).fract();
            let w = turn * TAU;
            let rise = (t / 0.075).min(1.0);
            let end = ((note.long + 0.14 - t) / 0.16).clamp(0.0, 1.0);
            let breath = air.band(self.noise(), (freq * 2.0).min(5000.0), 1.6) * (0.10 + 0.25 * (-t * 22.0).exp());
            let tone = w.sin() + 0.21 * (2.0 * w).sin() * rise + 0.07 * (3.0 * w).sin();
            let value = (tone + breath) * smooth(rise) * smooth(end) * (0.9 + 0.1 * (t * 5.1 * TAU + 1.0).sin());
            self.add(first + n, value * 0.5, ears);
        }
    }

    /// The bow sticks to the string and slips off it, again and again. That's a wave with all of its overtones, and the
    /// wooden body lets some of them through and keeps others.
    fn cello(&mut self, note: Note, freq: f32, ears: (f32, f32)) {
        let first = (note.at * RATE) as usize;
        let total = ((note.long + 0.2) * RATE) as usize;
        // How loud each overtone is: less and less, but the wood likes it around 250 and 800.
        let tones: Vec<f32> = (1..=12)
            .map(|i| {
                let high = freq * i as f32;
                let wood = |at: f32, wide: f32| (-((high / at).ln() / wide).powi(2)).exp();
                let gone = (1.0 - high / 5200.0).max(0.0);
                gone * (0.45 + 1.1 * wood(250.0, 0.5) + 0.7 * wood(800.0, 0.45)) / (i as f32).powf(1.15)
            })
            .collect();
        let gain = 0.42 / tones.iter().map(|t| t * t).sum::<f32>().sqrt().max(0.01);
        let (mut turn, mut bow) = (0.0_f32, Filter::default());
        for n in 0..total {
            let t = n as f32 / RATE;
            let sings = ((t - 0.35) / 0.5).clamp(0.0, 1.0) * 0.006 * (t * 5.4 * TAU).sin();
            turn = (turn + freq * (1.0 + sings) / RATE).fract();
            let w = turn * TAU;
            let rise = smooth((t / 0.16).min(1.0));
            let end = smooth(((note.long + 0.2 - t) / 0.2).clamp(0.0, 1.0));
            let tone: f32 = tones.iter().enumerate().map(|(i, loud)| loud * (w * (i + 1) as f32).sin()).sum();
            let hair = bow.band(self.noise(), 1900.0, 1.2) * 0.05;
            self.add(first + n, (tone * gain + hair) * rise * end * (0.92 + 0.08 * (t * 5.4 * TAU).sin()), ears);
        }
    }

    /// Bars of metal or wood: a few pure tones, each with its own time to fade: (pitch, loud, seconds).
    /// `trembles` is how much louder and softer it gets, five times a second.
    fn bars(&mut self, note: Note, freq: f32, ears: (f32, f32), tones: &[(f32, f32, f32)], trembles: f32) {
        let first = (note.at * RATE) as usize;
        for &(times, loud, seconds) in tones {
            let high = freq * times;
            if high > 14_000.0 {
                continue;
            }
            // Low bars ring longer than high ones.
            let seconds = seconds * (330.0 / freq).powf(0.3).clamp(0.6, 1.3);
            let total = (seconds * 4.5 * RATE) as usize;
            let step = high * TAU / RATE;
            for n in 0..total {
                let t = n as f32 / RATE;
                let start = (t / 0.004).min(1.0);
                let end = ((total - n) as f32 / 400.0).min(1.0);
                let fan = 1.0 - trembles * (0.5 - 0.5 * (t * 5.3 * TAU).cos());
                self.add(first + n, (n as f32 * step).sin() * loud * (-t / seconds).exp() * start * end * fan * 0.6, ears);
            }
        }
    }

    /// Each ear hears its own voices, a hair out of tune with each other. That's what makes it wide.
    fn pad(&mut self, note: Note, freq: f32) {
        let first = (note.at * RATE) as usize;
        let total = ((note.long + 1.6) * RATE) as usize;
        for (ear, tunes) in [(0, [0.9972, 1.0016]), (1, [0.9985, 1.0031])] {
            let (mut turns, mut soft) = ([0.13_f32, 0.61], Filter::default());
            for n in 0..total {
                let t = n as f32 / RATE;
                let mut value = 0.0;
                for (turn, tune) in turns.iter_mut().zip(tunes) {
                    *turn = (*turn + freq * tune / RATE).fract();
                    value += 1.0 - 4.0 * (*turn - 0.5).abs() + 0.35 * (2.0 * *turn - 1.0);
                }
                let opens = 520.0 + 260.0 * (t * 0.7 + ear as f32).sin();
                let value = soft.low(value, opens + freq * 0.6);
                let rise = smooth((t / 1.1).min(1.0));
                let end = smooth(((note.long + 1.6 - t) / 1.9).clamp(0.0, 1.0));
                if let Some(frame) = self.frames.get_mut(first + n) {
                    frame[ear] += value * rise * end * note.loud * 0.22;
                }
            }
        }
    }

    fn drum(&mut self, note: Note, freq: f32, ears: (f32, f32)) {
        let first = (note.at * RATE) as usize;
        let mut turn = 0.0_f32;
        for n in 0..(0.42 * RATE) as usize {
            let t = n as f32 / RATE;
            turn = (turn + freq * (1.0 + 1.3 * (-t * 34.0).exp()) / RATE).fract();
            let skin = self.noise() * (-t * 160.0).exp() * 0.25;
            let value = ((turn * TAU).sin() + skin) * (-t * 11.0).exp() * (t / 0.002).min(1.0);
            self.add(first + n, value * 0.9, ears);
        }
    }

    fn hiss(&mut self, note: Note, ears: (f32, f32), high: f32, seconds: f32, rise: f32) {
        let first = (note.at * RATE) as usize;
        let mut part = Filter::default();
        for n in 0..(seconds * 3.0 * RATE) as usize {
            let t = n as f32 / RATE;
            let raw = self.noise();
            let value = part.band(raw, high, 0.9) * (t / rise).min(1.0) * (-(t - rise).max(0.0) / seconds * 3.2).exp();
            self.add(first + n, value * 0.9, ears);
        }
    }

    /// Puts the musicians into a room. What they play comes back from its walls, for a second or two.
    pub fn room(&mut self, wet: f32) {
        // First everything that comes back, and only then it's added. Otherwise one ear would hear the
        // echo of the other one's echo.
        let mut back = vec![[0.0_f32; 2]; self.frames.len()];
        for ear in 0..2 {
            // No two walls at the same distance, and none at the same distance for both ears.
            let far = [[1557, 1617, 1491, 1422], [1580, 1640, 1514, 1445]][ear];
            let mut walls = far.map(|n| (vec![0.0_f32; n], 0_usize, 0.0_f32));
            let mut spread = [556 + ear * 23, 341 + ear * 23].map(|n| (vec![0.0_f32; n], 0_usize));
            for (frame, back) in self.frames.iter().zip(&mut back) {
                let into = (frame[0] + frame[1]) * 0.12;
                let mut value = 0.0;
                for (heard, at, dull) in &mut walls {
                    let old = heard[*at];
                    *dull += (old - *dull) * 0.62;
                    let next = into + *dull * 0.83;
                    heard[*at] = if next.abs() < 1e-7 { 0.0 } else { next };
                    *at = (*at + 1) % heard.len();
                    value += old;
                }
                for (heard, at) in &mut spread {
                    let old = heard[*at];
                    let next = value + old * 0.5;
                    heard[*at] = if next.abs() < 1e-7 { 0.0 } else { next };
                    *at = (*at + 1) % heard.len();
                    value = old - next * 0.5;
                }
                back[ear] = value * wet;
            }
        }
        let count = self.frames.len();
        for (i, (frame, back)) in self.frames.iter_mut().zip(back).enumerate() {
            // The very end fades, in case somebody still rings.
            let fade = ((count - i) as f32 / (0.4 * RATE)).min(1.0);
            *frame = [(frame[0] + back[0]) * fade, (frame[1] + back[1]) * fade];
        }
    }
}

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Player; 13] = {
        use Player::*;
        [Harp, Guitar, Flute, Cello, MusicBox, Vibes, Marimba, Pad, Bass, Drum, Snare, Shaker, Wood]
    };

    fn play(player: Player, key: f32) -> Vec<f32> {
        let mut sheet = Sheet2::new(0.0, 5);
        sheet.play(Note { player, key, at: 0.0, long: 1.0, loud: 1.0, side: 0.0 });
        sheet.frames.iter().map(|f| f[0]).collect()
    }

    /// How many waves per second there really are: shifts the sound until it fits onto itself.
    fn measure(sound: &[f32], about: f32) -> f32 {
        let part = &sound[8_000..30_000];
        let fits = |shift: f32| {
            let (whole, rest) = (shift as usize, shift.fract());
            part.iter().zip(part[whole..].iter().zip(&part[whole + 1..])).map(|(a, (b, c))| a * (b + (c - b) * rest)).sum::<f32>()
        };
        // Ten waves at once, so that a small mistake gets a big one.
        let wave = RATE / about * 10.0;
        let shifts = (-400..=400).map(|i| wave * (1.0 + i as f32 / 20_000.0));
        let best = shifts.max_by(|a, b| fits(*a).total_cmp(&fits(*b))).unwrap();
        RATE / best * 10.0
    }

    /// Five hundredths of a key is what a good ear hears.
    #[test]
    fn everybody_is_in_tune() {
        use Player::*;
        for player in [Harp, Guitar, Flute, Cello, MusicBox, Vibes, Marimba, Pad, Bass] {
            for key in [48.0, 57.0, 64.0, 69.0, 76.0, 81.0] {
                let real = measure(&play(player, key), pitch(key));
                let off = 12.0 * (real / pitch(key)).log2();
                println!("{player:?} {key}: {:+.3} keys", off);
                assert!(off.abs() < 0.06, "{player:?} plays {key} {off:+.3} keys off");
            }
        }
    }

    #[test]
    fn everybody_can_be_heard_and_stops_in_the_end() {
        for player in ALL {
            for key in [36.0, 60.0, 84.0] {
                let mut sheet = Sheet2::new(0.0, 5);
                sheet.play(Note { player, key, at: 0.0, long: 1.0, loud: 1.0, side: 0.0 });
                sheet.room(0.3);
                let sound: Vec<f32> = sheet.frames.iter().map(|f| f[0]).collect();
                let loud = sound.iter().fold(0.0_f32, |m, v| m.max(v.abs()));
                assert!((0.05..1.5).contains(&loud), "{player:?} at {key} is {loud} loud");
                assert!(sound[sound.len() - 100..].iter().all(|v| v.abs() < 0.01), "{player:?} never stops");
            }
        }
    }

    #[test]
    fn a_note_starts_softly_enough_not_to_click() {
        for player in ALL {
            assert!(play(player, 64.0)[0].abs() < 0.02, "{player:?} clicks");
        }
    }
}
