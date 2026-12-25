//! The composer. It writes the music while you play, bar by bar.
//!
//! No tune in here has been taken from anywhere. Two are written down by hand, the one for the
//! first screen and the one for the fire. All others are made by a few rules that people have used for
//! hundreds of years:
//!
//! 1. **A scale.** Seven notes out of twelve that get along with each other. Which seven decides whether it
//!    sounds bright or worried.
//! 2. **Chords.** Every other note of the scale, three at a time. Each bar has one, and the strong notes of a melody
//!    belong to the chord of their bar.
//! 3. **Say it again.** A melody is a small idea of two bars. Then it comes again, then a bit differently, and
//!    then it comes to rest. Without that, it's only notes.
//!
//! Nothing is remembered: `bar(17)` always writes the same bar 17. So the music can stop in the middle for a fight,
//! and go on afterwards.

use super::band::{Note, Player, Sheet2};

/// Which music, and for which place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tune {
    Title,
    /// Walking about. Each floor has its own.
    Floor(u32),
    /// Resting.
    Fire,
    /// Thinking about code, with drums as soon as the code runs.
    Fight(u32),
    Boss(u32),
    /// When it's all over.
    End,
}

/// The seven notes of a scale, in keys from the first one.
type Scale = [i32; 7];
const MAJOR: Scale = [0, 2, 4, 5, 7, 9, 11];
const MINOR: Scale = [0, 2, 3, 5, 7, 8, 10];
/// Minor, but with a bit of hope.
const DORIAN: Scale = [0, 2, 3, 5, 7, 9, 10];
/// Major, but it never quite arrives.
const MIXOLYDIAN: Scale = [0, 2, 4, 5, 7, 9, 10];
/// Major, looking up.
const LYDIAN: Scale = [0, 2, 4, 6, 7, 9, 11];
/// Something's behind you.
const PHRYGIAN: Scale = [0, 1, 3, 5, 7, 8, 10];

/// Eight bars, one chord each, named by the first note: 0 is the home of the scale.
type Chords = [i32; 8];

/// How the harp, or whoever it is, plays a chord: (beat, which note of the chord).
type Figure = &'static [(f32, i32)];

/// Everything that makes one piece sound different from another.
#[derive(Clone)]
struct Style {
    /// Seconds from one beat to the next, and beats in a bar.
    beat: f32,
    beats: usize,
    /// The key of the first note of the scale.
    home: i32,
    scale: Scale,
    chords: [Chords; 2],
    figure: Figure,
    picks: Player,
    sings: Player,
    seed: u32,
}

pub struct Song {
    tune: Tune,
    style: Style,
}

/// A row of numbers that looks random and is always the same.
struct Dice(u32);

impl Dice {
    fn new(seed: u32, what: u32) -> Self {
        let mut n = seed ^ what.wrapping_mul(0x9E37_79B1);
        n = (n ^ (n >> 15)).wrapping_mul(0x85EB_CA6B);
        Self((n ^ (n >> 13)) | 1)
    }

    fn below(&mut self, count: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as usize % count.max(1)
    }

    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.below(from.len())]
    }

    fn part(&mut self) -> f32 {
        self.below(1000) as f32 / 999.0
    }
}

/// A note of a melody: the beat it starts on, how many beats it lasts, and which note of the scale. 7 is
/// home again, one octave up.
type Step = (f32, f32, i32);

/// The rhythms a bar can have, in beats. A minus is a rest.
const FOUR: [&[f32]; 9] = [
    &[1.0, 1.0, 2.0],
    &[1.5, 0.5, 2.0],
    &[2.0, 1.0, 1.0],
    &[3.0, 1.0],
    &[1.0, 0.5, 0.5, 2.0],
    &[-1.0, 1.0, 1.0, 1.0],
    &[2.0, 2.0],
    &[-0.5, 0.5, 1.0, 2.0],
    &[1.5, 1.5, 1.0],
];
const THREE: [&[f32]; 6] = [&[2.0, 1.0], &[1.0, 1.0, 1.0], &[1.5, 0.5, 1.0], &[1.0, 2.0], &[-1.0, 1.0, 1.0], &[3.0]];

/// Writes eight bars: idea, answer, idea, another answer, idea again, higher, and home.
fn melody(style: &Style, chords: &Chords, what: u32) -> Vec<Vec<Step>> {
    let mut dice = Dice::new(style.seed, what);
    let rhythms: &[&[f32]] = if style.beats == 3 { &THREE } else { &FOUR };
    let idea = [dice.pick(rhythms), dice.pick(rhythms)];
    let answer = dice.pick(rhythms);
    // How the idea moves: mostly to the next note, now and then a jump.
    let moves: Vec<i32> = (0..5).map(|_| dice.pick(&[1, 1, -1, -1, 2, -2, 1, -1, 3])).collect();
    let start = dice.pick(&[2, 4, 4, 7]);
    let mut at = start;
    (0..8)
        .map(|bar| {
            let chord = chords[bar];
            let last = bar == 7;
            let rhythm: &[f32] = match bar {
                0 | 2 | 4 => idea[0],
                1 | 5 => idea[1],
                3 | 6 => answer,
                _ => &[],
            };
            if last {
                // Home, or on the way there, and then a breath.
                let end = if chord == 0 { if at > 3 { 7 } else { 0 } } else { to_chord(at, chord) };
                return vec![(0.0, style.beats as f32 - 1.0, end)];
            }
            // The idea starts where it started the first time. That's how you recognise it.
            if matches!(bar, 0 | 2 | 4) {
                at = start + if bar == 4 { 2 } else { 0 };
            }
            let mut beat = 0.0;
            let mut steps = Vec::new();
            for (i, long) in rhythm.iter().enumerate() {
                if *long > 0.0 {
                    let before = at;
                    let mut by = if i > 0 { moves[(i + if bar % 2 == 1 { 2 } else { 0 }) % moves.len()] } else { 0 };
                    // Never too high to sing, never too low to hear.
                    if !(0..=11).contains(&(at + by)) {
                        by = if at + by > 11 { -by.abs() } else { by.abs() };
                    }
                    at += by;
                    // What you hear most belongs to the chord. A note between two others may pass by.
                    if beat == 0.0 || beat == 2.0 || *long >= 1.5 || by.abs() > 1 {
                        at = to_chord(at, chord);
                        // It wanted to go somewhere, and landed where it was? Then on to the next one.
                        if at == before && by != 0 {
                            at = (1..4).map(|n| before + by.signum() * n).find(|n| to_chord(*n, chord) == *n).unwrap_or(at);
                        }
                    }
                    steps.push((beat, *long, at));
                }
                beat += long.abs();
            }
            steps
        })
        .collect()
}

/// The nearest note that belongs to a chord.
fn to_chord(at: i32, chord: i32) -> i32 {
    let fits = |n: i32| matches!((n - chord).rem_euclid(7), 0 | 2 | 4);
    [0, -1, 1, -2, 2].into_iter().map(|d| at + d).find(|n| fits(*n)).unwrap_or(at)
}

const HARP: Figure = &[(0.0, 0), (0.5, 2), (1.0, 4), (1.5, 7), (2.0, 9), (2.5, 7), (3.0, 4), (3.5, 2)];
const SLOW_HARP: Figure = &[(0.0, 0), (1.0, 4), (2.0, 7), (3.0, 9)];
const DROPS: Figure = &[(0.0, 0), (1.5, 7), (3.0, 4)];
const WALTZ: Figure = &[(0.0, 0), (1.0, 4), (1.0, 7), (2.0, 4), (2.0, 9)];
const CLOCK: Figure = &[(0.0, 0), (1.0, 7), (1.5, 4), (2.5, 9), (3.0, 7)];
/// Low, high, low, high: the left hand of somebody who plays the piano in a bar.
const STRIDE: Figure = &[(0.0, 0), (1.0, 4), (1.0, 7), (2.0, 2), (3.0, 4), (3.0, 9)];
/// Low on the beat, and the rest of the chord just after it, as if somebody had all night.
const BOSSA: Figure = &[(0.0, 0), (1.5, 6), (1.5, 9), (2.0, 4), (3.5, 6), (3.5, 9)];
/// Up a long ladder, one rung after the other, and a look around at the top.
const LADDER: Figure = &[(0.0, 0), (0.5, 4), (1.0, 7), (1.5, 9), (2.0, 11), (2.5, 9)];
/// Four hands that never touch the same key.
const THREADS: Figure = &[(0.0, 0), (0.5, 7), (0.75, 4), (1.5, 9), (2.0, 4), (2.25, 7), (3.0, 11), (3.5, 7)];
/// Somebody waits, and now and then something arrives.
const LATER: Figure = &[(0.0, 0), (1.0, 7), (2.75, 11)];
const SWAY: Figure = &[(0.0, 0), (0.67, 4), (1.5, 7), (2.0, 4), (2.67, 9), (3.5, 7)];

/// The melody of the first screen, eight bars and eight more. Written by hand.
const TITLE: [&[Step]; 16] = [
    &[(0.0, 1.5, 4), (1.5, 0.5, 5), (2.0, 2.0, 7)],
    &[(0.0, 1.0, 8), (1.0, 1.0, 7), (2.0, 2.0, 5)],
    &[(0.0, 1.5, 4), (1.5, 0.5, 5), (2.0, 1.0, 7), (3.0, 1.0, 9)],
    &[(0.0, 3.0, 8)],
    &[(0.0, 1.5, 9), (1.5, 0.5, 8), (2.0, 2.0, 7)],
    &[(0.0, 1.0, 5), (1.0, 1.0, 7), (2.0, 2.0, 4)],
    &[(0.0, 1.0, 3), (1.0, 1.0, 5), (2.0, 1.0, 4), (3.0, 1.0, 2)],
    &[(0.0, 3.0, 0)],
    &[(0.0, 2.0, 9), (2.0, 1.0, 11), (3.0, 1.0, 9)],
    &[(0.0, 1.5, 8), (1.5, 0.5, 7), (2.0, 2.0, 5)],
    &[(0.0, 2.0, 7), (2.0, 1.0, 9), (3.0, 1.0, 7)],
    &[(0.0, 3.0, 4)],
    &[(0.0, 1.0, 5), (1.0, 1.0, 7), (2.0, 1.0, 9), (3.0, 1.0, 10)],
    &[(0.0, 2.0, 11), (2.0, 2.0, 9)],
    &[(0.0, 1.0, 8), (1.0, 1.0, 5), (2.0, 1.0, 6), (3.0, 1.0, 8)],
    &[(0.0, 3.0, 7)],
];
const TITLE_CHORDS: [Chords; 2] = [[0, 3, 0, 4, 2, 5, 3, 0], [2, 6, 0, 4, 3, 5, 4, 0]];

/// The melody at the fire. It has nowhere to be.
const FIRE: [&[Step]; 16] = [
    &[(1.0, 1.0, 4), (2.0, 2.0, 7)],
    &[(0.0, 1.5, 6), (1.5, 0.5, 5), (2.0, 2.0, 2)],
    &[(1.0, 1.0, 3), (2.0, 1.0, 5), (3.0, 1.0, 7)],
    &[(0.0, 3.0, 4)],
    &[(1.0, 1.0, 4), (2.0, 1.0, 7), (3.0, 1.0, 9)],
    &[(0.0, 2.0, 8), (2.0, 1.0, 6), (3.0, 1.0, 4)],
    &[(0.0, 1.5, 5), (1.5, 0.5, 4), (2.0, 1.0, 3), (3.0, 1.0, 2)],
    &[(0.0, 3.0, 1)],
    &[(0.0, 2.0, 9), (2.0, 1.0, 8), (3.0, 1.0, 7)],
    &[(0.0, 1.5, 5), (1.5, 0.5, 7), (2.0, 2.0, 5)],
    &[(1.0, 1.0, 2), (2.0, 1.0, 4), (3.0, 1.0, 5)],
    &[(0.0, 3.0, 4)],
    &[(0.0, 1.0, 9), (1.0, 1.0, 11), (2.0, 2.0, 9)],
    &[(0.0, 1.5, 7), (1.5, 0.5, 5), (2.0, 2.0, 7)],
    &[(0.0, 1.0, 5), (1.0, 1.0, 3), (2.0, 1.0, 1), (3.0, 1.0, 3)],
    &[(0.0, 3.0, 4)],
];
const FIRE_CHORDS: [Chords; 2] = [[0, 5, 3, 4, 0, 2, 3, 4], [5, 3, 0, 4, 5, 3, 1, 4]];

impl Song {
    pub fn new(tune: Tune) -> Self {
        let style = match tune {
            Tune::Title => Style {
                beat: 0.68,
                beats: 4,
                home: 50,
                scale: DORIAN,
                chords: TITLE_CHORDS,
                figure: HARP,
                picks: Player::Harp,
                sings: Player::MusicBox,
                seed: 7,
            },
            Tune::Fire => Style {
                beat: 0.88,
                beats: 4,
                home: 55,
                scale: MAJOR,
                chords: FIRE_CHORDS,
                figure: HARP,
                picks: Player::Guitar,
                sings: Player::Flute,
                seed: 3,
            },
            // The melody of the first screen comes back, slower, and in major. That's how you know it's over, and that all's well.
            Tune::End => Style {
                beat: 0.9,
                beats: 4,
                home: 53,
                scale: MAJOR,
                chords: TITLE_CHORDS,
                figure: SLOW_HARP,
                picks: Player::Harp,
                sings: Player::Flute,
                seed: 12,
            },
            Tune::Floor(who) => Self::walk(who),
            // Fights stay in the key of their floor, so that one leads into the other.
            Tune::Fight(who) => {
                let floor = Self::walk(who);
                let scale = if floor.scale[2] == 4 { DORIAN } else { floor.scale };
                Style { beat: 0.52, beats: 4, scale, chords: [[0, 0, 5, 5, 3, 3, 4, 4], [0, 0, 2, 2, 5, 5, 4, 4]], figure: DROPS, picks: Player::Marimba, sings: Player::MusicBox, ..floor }
            }
            Tune::Boss(who) => {
                let floor = Self::walk(who);
                Style {
                    beat: 0.46,
                    beats: 4,
                    home: floor.home - 3,
                    scale: PHRYGIAN,
                    chords: [[0, 0, 1, 1, 0, 0, 6, 1], [3, 3, 1, 1, 0, 0, 1, 0]],
                    figure: DROPS,
                    picks: Player::Marimba,
                    sings: Player::Flute,
                    ..floor
                }
            }
        };
        Self { tune, style }
    }

    /// The first floors have a style that fits them. A floor that nobody has thought about yet still gets
    /// its own: `who` picks one, and the melody is new anyway.
    fn walk(who: u32) -> Style {
        const SAD: [Chords; 2] = [[0, 5, 2, 6, 0, 3, 5, 4], [5, 2, 6, 0, 5, 3, 4, 0]];
        const STATELY: [Chords; 2] = [[0, 3, 0, 4, 2, 3, 4, 0], [2, 6, 3, 0, 2, 5, 4, 0]];
        const CURIOUS: [Chords; 2] = [[0, 1, 0, 4, 5, 1, 4, 0], [3, 0, 1, 4, 5, 2, 1, 0]];
        const JOLLY: [Chords; 2] = [[0, 6, 3, 0, 0, 6, 4, 0], [3, 3, 0, 0, 1, 6, 4, 0]];
        // Round and round, always the same four. Every theatre in the world has played it.
        const VAUDEVILLE: [Chords; 2] = [[0, 5, 1, 4, 0, 5, 4, 0], [3, 3, 0, 5, 1, 1, 4, 0]];
        // One chord always leads to the next, and in the end you're back at the desk.
        const LOBBY: [Chords; 2] = [[1, 4, 0, 5, 1, 4, 2, 5], [3, 6, 2, 5, 1, 4, 0, 0]];
        // It looks for something on every shelf, and finds it on the last one.
        const STORE: [Chords; 2] = [[0, 2, 5, 3, 0, 2, 6, 0], [3, 6, 2, 5, 3, 1, 4, 0]];
        const BUSY: [Chords; 2] = [[0, 0, 3, 3, 5, 5, 4, 4], [2, 6, 3, 0, 2, 6, 4, 0]];
        const PATIENT: [Chords; 2] = [[0, 0, 1, 1, 4, 4, 0, 0], [5, 5, 1, 1, 2, 2, 4, 0]];
        let style = |beat, beats, home, scale, chords, figure, picks, sings| Style { beat, beats, home, scale, chords, figure, picks, sings, seed: who };
        let styles = [
            style(0.95, 4, 57, MINOR, SAD, SLOW_HARP, Player::Harp, Player::Flute),
            style(0.86, 4, 50, DORIAN, STATELY, HARP, Player::Harp, Player::MusicBox),
            style(0.74, 4, 53, LYDIAN, CURIOUS, CLOCK, Player::Marimba, Player::MusicBox),
            style(0.66, 3, 52, MINOR, SAD, WALTZ, Player::MusicBox, Player::Flute),
            style(0.7, 4, 53, MIXOLYDIAN, JOLLY, SWAY, Player::Marimba, Player::Guitar),
            style(0.6, 4, 55, MAJOR, VAUDEVILLE, STRIDE, Player::Guitar, Player::Flute),
            style(0.72, 4, 51, MAJOR, LOBBY, BOSSA, Player::Guitar, Player::Vibes),
            style(0.62, 3, 50, DORIAN, STORE, LADDER, Player::Harp, Player::Cello),
            style(0.56, 4, 52, DORIAN, BUSY, THREADS, Player::Marimba, Player::Vibes),
            style(1.0, 4, 53, LYDIAN, PATIENT, LATER, Player::Vibes, Player::Flute),
            style(0.9, 4, 55, DORIAN, SAD, DROPS, Player::Guitar, Player::Flute),
        ];
        styles[(who as usize).wrapping_sub(1) % styles.len()].clone()
    }

    /// How long a bar is, in seconds.
    pub fn long(&self) -> f32 {
        self.style.beat * self.style.beats as f32
    }

    /// Everybody has their notes for this bar. First those who always play, then those who only come in when it
    /// gets lively: the drums of a fight, or the spoons at the fire.
    pub fn bar(&self, n: usize) -> [Vec<Note>; 2] {
        match self.tune {
            Tune::Title => self.written(n, &TITLE, 0.9),
            Tune::End => self.written(n, &TITLE, 0.85),
            Tune::Fire => self.written(n, &FIRE, 0.8),
            Tune::Floor(_) => [self.walking(n), Vec::new()],
            Tune::Fight(_) | Tune::Boss(_) => [self.thinking(n), self.fighting(n)],
        }
    }

    fn key(&self, step: i32) -> f32 {
        (self.style.home + step.div_euclid(7) * 12 + self.style.scale[step.rem_euclid(7) as usize]) as f32
    }

    /// Nobody plays exactly on the beat, or equally loud. Not even a good band.
    fn note(&self, dice: &mut Dice, player: Player, step: i32, (beat, beats): (f32, f32), loud: f32, side: f32) -> Note {
        let late = dice.part() * 0.014;
        let loud = loud * (0.86 + dice.part() * 0.28);
        Note { player, key: self.key(step), at: beat * self.style.beat + late, long: beats * self.style.beat * 0.96, loud, side }
    }

    /// The chord of a bar, held for its whole length.
    fn hold(&self, dice: &mut Dice, chord: i32, loud: f32) -> Vec<Note> {
        let low = if self.style.home > 53 { -7 } else { 0 };
        // Close to where it was before, so that nobody has to jump: the highest one stays below home.
        [0, 2, 4].map(|n| self.note(dice, Player::Pad, (chord + n).rem_euclid(7) + low, (0.0, self.style.beats as f32), loud, 0.0)).to_vec()
    }

    fn picks(&self, dice: &mut Dice, chord: i32, skip: f32, loud: f32) -> Vec<Note> {
        let mut notes = Vec::new();
        for (i, &(beat, step)) in self.style.figure.iter().enumerate() {
            if i > 0 && dice.part() < skip {
                continue;
            }
            // `step` counts up through the scale from the chord. A chord high in the scale starts one octave lower.
            let from = if chord > 4 { chord - 7 } else { chord };
            // A sixth or a second on top of a chord sounds sour, so 9 is the third, one octave up.
            let side = -0.35 + 0.1 * (step as f32 / 2.0);
            notes.push(self.note(dice, self.style.picks, from + step, (beat, 1.0), loud * if beat == 0.0 { 1.1 } else { 0.85 }, side));
        }
        notes
    }

    fn sings(&self, dice: &mut Dice, steps: &[Step], up: i32, loud: f32) -> Vec<Note> {
        steps.iter().map(|&(beat, long, step)| self.note(dice, self.style.sings, step + up, (beat, long), loud, 0.25)).collect()
    }

    /// The two pieces that are written down. Eight bars to come in, then twice the melody with a pause.
    fn written(&self, n: usize, tune: &[&[Step]; 16], loud: f32) -> [Vec<Note>; 2] {
        let mut dice = Dice::new(self.style.seed, n as u32 + 100);
        // Four bars of introduction, and after that a round of 24: both halves, and eight without the melody.
        let (place, round) = if n < 4 { (16 + n, 0) } else { ((n - 4) % 24, (n - 4) / 24) };
        let half = if place < 16 { place / 8 } else { 0 };
        let chord = self.style.chords[half][place % 8];
        let mut notes = self.hold(&mut dice, chord, 0.30 * loud);
        notes.extend(self.picks(&mut dice, chord, if place < 16 { 0.12 } else { 0.0 }, 0.46 * loud));
        notes.push(self.note(&mut dice, Player::Bass, if chord > 2 { chord - 14 } else { chord - 7 }, (0.0, 2.0), 0.34 * loud, 0.0));
        if place < 16 {
            // The second time somebody else sings it, and the third time both.
            let mut me = Song { tune: self.tune, style: self.style.clone() };
            if round % 3 == 1 {
                me.style.sings = if self.style.sings == Player::Flute { Player::MusicBox } else { Player::Flute };
            }
            notes.extend(me.sings(&mut dice, tune[place], 7, 0.40 * loud));
            if round % 3 == 2 {
                me.style.sings = Player::MusicBox;
                notes.extend(me.sings(&mut dice, tune[place], 14, 0.12 * loud));
            }
        }
        // Somebody drums on a pot with two spoons.
        let mut spoons = Vec::new();
        for i in 0..self.style.beats * 2 {
            let beat = i as f32 * 0.5;
            spoons.push(self.note(&mut dice, Player::Shaker, 0, (beat, 0.2), if i % 2 == 1 { 0.20 } else { 0.10 }, 0.4));
        }
        for (beat, step) in [(0.0, 7), (1.5, 11), (2.5, 9), (3.0, 11)] {
            if beat < self.style.beats as f32 {
                spoons.push(self.note(&mut dice, Player::Wood, step + 14, (beat, 0.2), 0.22, -0.3));
                spoons.push(self.note(&mut dice, Player::Marimba, chord + step - 7, (beat, 0.5), 0.26, 0.3));
            }
        }
        [notes, spoons]
    }

    /// Quiet, with a lot of room. You may be here for an hour.
    fn walking(&self, n: usize) -> Vec<Note> {
        let mut dice = Dice::new(self.style.seed, n as u32 + 300);
        // Eight bars each: nothing much, the melody, a pause, the other melody, a pause, the first one with a new end.
        // At the very beginning it's only four, so that you don't have to wait long for the melody.
        let n = n + 4;
        let (part, bar, round) = (n / 8 % 6, n % 8, (n / 48) as u32);
        let half = usize::from(part == 3);
        let chord = self.style.chords[half][bar];
        let mut notes = self.hold(&mut dice, chord, 0.30);
        let calm = matches!(part, 0 | 2 | 4);
        notes.extend(self.picks(&mut dice, chord, if calm { 0.45 } else { 0.25 }, 0.34));
        if bar % 2 == 0 {
            notes.push(self.note(&mut dice, Player::Bass, if chord > 2 { chord - 14 } else { chord - 7 }, (0.0, 3.0), 0.24, 0.0));
        }
        if !calm {
            // Every round has its own melodies, and part five sings the one from part one again.
            let what = 1000 + round * 10 + half as u32;
            let steps = &melody(&self.style, &self.style.chords[half], what)[bar];
            notes.extend(self.sings(&mut dice, steps, 7, 0.30));
        }
        notes
    }

    /// While you think. It should be there, and you should forget that it is.
    fn thinking(&self, n: usize) -> Vec<Note> {
        let mut dice = Dice::new(self.style.seed, n as u32 + 500);
        let chord = self.style.chords[n / 16 % 2][n % 8];
        let mut notes = Vec::new();
        // One long breath for two bars.
        if n.is_multiple_of(2) {
            let mut held = self.hold(&mut dice, chord, 0.30);
            for note in &mut held {
                note.long *= 2.0;
            }
            notes.extend(held);
            notes.push(self.note(&mut dice, Player::Bass, if chord > 2 { chord - 14 } else { chord - 7 }, (0.0, 3.0), 0.20, 0.0));
        }
        notes.extend(self.picks(&mut dice, chord, 0.4, 0.24));
        // Now and then a few high notes, like an idea.
        if matches!(n % 16, 6 | 7 | 13) {
            let step = to_chord(4 + dice.below(5) as i32, chord);
            notes.push(self.note(&mut dice, self.style.sings, step + 7, (2.0, 1.5), 0.16, 0.3));
        }
        notes
    }

    /// Your code runs.
    fn fighting(&self, n: usize) -> Vec<Note> {
        let mut dice = Dice::new(self.style.seed, n as u32 + 700);
        let boss = matches!(self.tune, Tune::Boss(_));
        let chord = self.style.chords[n / 16 % 2][n % 8];
        let low = if chord > 2 { chord - 14 } else { chord - 7 };
        let drum = |dice: &mut Dice, player, key: f32, beat, loud, side| Note { key, ..self.note(dice, player, 0, (beat, 0.3), loud, side) };
        let mut notes = Vec::new();
        for (beat, loud) in if boss { &[(0.0, 0.9), (0.75, 0.5), (1.5, 0.8), (2.0, 0.9), (2.75, 0.6), (3.5, 0.7)][..] } else { &[(0.0, 0.9), (1.5, 0.6), (2.0, 0.8), (3.5, 0.45)][..] } {
            notes.push(drum(&mut dice, Player::Drum, if boss { 28.0 } else { 31.0 }, *beat, *loud, 0.0));
        }
        for beat in [1.0, 3.0] {
            notes.push(drum(&mut dice, Player::Snare, 60.0, beat, 0.34, 0.1));
        }
        for i in 0..8 {
            notes.push(drum(&mut dice, Player::Shaker, 60.0, i as f32 * 0.5, if i % 2 == 0 { 0.2 } else { 0.12 }, 0.4));
        }
        // The bass runs along with your blade.
        for (beat, up) in [(0.0, 0), (0.5, 0), (1.0, 7), (1.5, 0), (2.0, 4), (2.5, 0), (3.0, 7), (3.5, 4)] {
            notes.push(self.note(&mut dice, Player::Bass, low + up, (beat, 0.4), 0.34, 0.0));
        }
        for (beat, up) in [(0.0, 7), (0.75, 9), (1.5, 11), (2.5, 9), (3.0, 11)] {
            notes.push(self.note(&mut dice, Player::Marimba, chord + up - if chord > 4 { 7 } else { 0 }, (beat, 0.5), 0.30, -0.25));
        }
        // The last bar of eight rolls into the next one.
        if n % 8 == 7 {
            for i in 0..4 {
                notes.push(drum(&mut dice, Player::Drum, 40.0 - i as f32 * 3.0, 3.0 + i as f32 * 0.25, 0.55, 0.3 - i as f32 * 0.2));
            }
        }
        notes
    }

    /// Lets the band play it: one piece of sound for each of the two parts.
    pub fn play(&self, n: usize) -> [Option<Vec<[f32; 2]>>; 2] {
        let mut part = 0;
        self.bar(n).map(|notes| {
            part += 1;
            if notes.is_empty() {
                return None;
            }
            let mut sheet = Sheet2::new(self.long(), self.style.seed ^ (n as u32 * 2 + part));
            for note in notes {
                sheet.play(note);
            }
            sheet.room(if part == 2 { 0.12 } else { 0.30 });
            Some(sheet.frames)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> Vec<Tune> {
        let mut all = vec![Tune::Title, Tune::Fire, Tune::End];
        all.extend((1..=11).flat_map(|n| [Tune::Floor(n), Tune::Fight(n), Tune::Boss(n)]));
        all
    }

    #[test]
    fn a_bar_is_the_same_every_time() {
        for tune in all() {
            assert_eq!(Song::new(tune).bar(17), Song::new(tune).bar(17));
        }
    }

    /// The first note of a bar and all long ones belong to the chord. That's most of what makes a melody
    /// sound like it fits.
    #[test]
    fn long_notes_belong_to_their_chord() {
        for who in 1..=40 {
            let style = Song::walk(who);
            for (half, chords) in style.chords.iter().enumerate() {
                for (bar, steps) in melody(&style, chords, 1000 + half as u32).iter().enumerate() {
                    for (beat, long, step) in steps {
                        assert!(beat + long <= style.beats as f32 + 0.01, "a note of floor {who} runs into the next bar");
                        assert!((-3..=13).contains(step), "floor {who} sings {step}, and nobody can");
                        if *beat == 0.0 || *long >= 1.5 {
                            assert_eq!(to_chord(*step, chords[bar]), *step, "floor {who}, bar {bar}: {step} doesn't fit");
                        }
                    }
                }
            }
        }
    }

    /// The two that are written by hand may lean on a note next to the chord, but not at the end of a line.
    #[test]
    fn the_written_ones_come_to_rest() {
        for (tune, chords) in [(&TITLE, TITLE_CHORDS), (&FIRE, FIRE_CHORDS)] {
            for bar in [3, 7, 11, 15] {
                let (_, long, step) = tune[bar][0];
                assert_eq!(to_chord(step, chords[bar / 8][bar % 8]), step, "bar {bar}");
                assert!(long >= 3.0);
            }
            for (bar, steps) in tune.iter().enumerate() {
                assert!(steps.windows(2).all(|w| (w[0].2 - w[1].2).abs() <= 4), "a jump in bar {bar}");
            }
        }
    }

    #[test]
    fn everybody_plays_where_they_can_be_heard() {
        for tune in all() {
            let song = Song::new(tune);
            for n in 0..60 {
                for note in song.bar(n).iter().flatten() {
                    assert!((24.0..=100.0).contains(&note.key), "{tune:?}, bar {n}: {note:?}");
                    assert!(note.at >= 0.0 && note.at < song.long() + 0.02, "{tune:?}, bar {n}: {note:?}");
                }
            }
        }
    }

    /// The same note again and again is what a machine would sing.
    #[test]
    fn melodies_move() {
        for who in 1..=40 {
            let style = Song::walk(who);
            for (half, chords) in style.chords.iter().enumerate() {
                let all: Vec<i32> = melody(&style, chords, 1000 + half as u32).concat().iter().map(|s| s.2).collect();
                let still = all.windows(2).filter(|w| w[0] == w[1]).count();
                assert!(still * 4 <= all.len() + 4, "floor {who} stands still {still} times in {} notes", all.len());
                assert!(all.windows(3).filter(|w| w[0] == w[1] && w[1] == w[2]).count() <= 1, "floor {who} is stuck on a note");
                assert!(all.windows(2).all(|w| (w[0] - w[1]).abs() <= 9), "floor {who} jumps too far");
            }
        }
    }

    /// Floor by floor it should sound like another place.
    #[test]
    fn no_two_floors_have_the_same_melody() {
        let melodies: Vec<_> = (1..=12).map(|who| melody(&Song::walk(who), &Song::walk(who).chords[0], 1000)).collect();
        for (i, one) in melodies.iter().enumerate() {
            assert!(!melodies[..i].contains(one));
        }
    }

    /// It's music for thinking, so most of the time there's no melody.
    #[test]
    fn it_leaves_room() {
        for who in 1..=14 {
            let song = Song::new(Tune::Floor(who));
            let sings = (0..48).filter(|n| song.bar(*n)[0].iter().any(|note| note.player == song.style.sings && note.side > 0.2)).count();
            assert!((16..=24).contains(&sings), "floor {who} sings in {sings} of 48 bars");
        }
    }

    #[test]
    #[ignore = "prints the melodies, for whoever wants to read them"]
    fn show_the_melodies() {
        for who in 1..=14 {
            let style = Song::walk(who);
            for half in 0..2 {
                println!("floor {who}, melody {half}");
                for (steps, chord) in melody(&style, &style.chords[half], 1000 + half as u32).iter().zip(style.chords[half]) {
                    println!("  chord {chord}: {steps:?}");
                }
            }
        }
    }
}
