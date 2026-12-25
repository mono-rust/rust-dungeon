//! Every sound of the game, and what it's made of.
//!
//! Want to change one? The numbers are: when it starts, how long it takes, the pitch at the start
//! and at the end, and how loud. `cargo run --example sounds` writes them all to files, so you can
//! listen without playing.

use super::synth::{Layer, Mood, Sheet, Throat, Wave, speak};
use Wave::{Hiss, Saw, Sine, Square, Triangle};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Noise {
    // Menus and pages.
    /// The mark moves to the next line.
    Tick,
    Pick,
    Back,
    /// The next page of a lesson.
    Page,
    /// That doesn't work now.
    Nope,
    /// Lint says a few letters. The number is which of its little tones.
    Lint(u8),

    // On the map.
    Step(u8),
    Bump,
    Stone,
    /// A guard is gone, and its door stands open.
    Door,
    Stairs,
    Fall,
    Fire,
    Sleep,
    Snore,
    Munch,
    /// Two mugs meet.
    Clink,
    /// Something damp gets close to a fire.
    Sizzle,
    Hone,
    Paper,
    Shard,

    // Code.
    /// Your spell goes to the judge.
    Cast,
    /// The compiler said no.
    Fizzle,
    /// A right answer. Each one in a row is a note higher.
    Right(u8),
    Wrong,
    /// Your code stopped itself.
    Panic,

    // On the stage.
    Swing,
    Stab,
    Spin,
    Throw,
    Grab,
    Hit,
    HeavyHit,
    /// A shield is in the way.
    Clang,
    Land,
    Hurt,
    Guard,
    WindUp,
    Crumble,
    Split,
    Pop,
    Boost,
    Spark,
    Anvil,

    // What some monsters are made of, see `things.rs`.
    /// Two small bells and a hammer between them.
    Ring,
    /// One bell, once.
    Ding,
    /// Water that's ready.
    Whistle,
    /// Everybody waits for the end of it.
    DrumRoll,
    /// Rubber.
    Squeak,
    Bubbles,
    /// Somebody presses the button, and lets go.
    Static,
    Bark,
    /// Hinges.
    Creak,
    /// Things in a box that wasn't meant to be shaken.
    Rattle,
    Honk,
    Croak,
    Baa,
    Chirp,
    /// Somebody wants to sleep.
    Hush,
    /// Two wings.
    Flutter,
    /// One drop, in a big empty room.
    Drip,
    /// Somebody in the back row.
    Cough,
    /// A cat has decided that you're all right.
    Purr,
    /// A steam engine, four strokes of it. Slower and lower is heavier.
    Chug,
    /// Everything that was under pressure gets out.
    Steam,
    /// Iron on iron, and it takes a while.
    Brakes,
    /// Two pipes and a lot of steam. Here it comes, or there it goes.
    Toot,
    /// A train that doesn't stop here.
    Rush,
    /// Ding, dong, dung, and then a voice that nobody has ever understood.
    Announce,
    /// Your own heart. You only hear it when you should look after yourself.
    Heart,

    // How things end.
    Win,
    /// A theatre full of people. A small theatre.
    Applause,
    Down,
    Treasure,
    FloorDone,

    /// Somebody says something.
    Voice(Throat, Mood),
}

impl Noise {
    /// All of them, with one voice as an example. For the tests, and for listening.
    pub fn all() -> Vec<Noise> {
        use Noise::*;
        let mut all = vec![
            Tick, Pick, Back, Page, Nope, Bump, Stone, Door, Stairs, Fall, Fire, Sleep, Snore, Munch, Clink, Sizzle, Hone, Paper, Shard, Cast, Fizzle, Wrong, Panic, Swing, Stab,
            Spin, Throw, Grab, Hit, HeavyHit, Clang, Land, Hurt, Guard, WindUp, Crumble, Split, Pop, Boost, Spark, Anvil, Win, Applause, Down, Treasure, FloorDone,
            Ring, Ding, Whistle, DrumRoll, Squeak, Bubbles, Static, Bark, Creak, Rattle, Honk, Croak, Baa, Chirp, Hush, Flutter, Drip, Cough, Purr, Heart, Chug, Steam, Brakes, Toot, Rush, Announce,
        ];
        all.extend((0..3).map(Lint));
        all.extend((0..3).map(Step));
        all.extend((0..8).map(Right));
        all
    }

    /// How loud it is next to the others, from 0.0 to 1.0. What happens often is soft.
    fn peak(self) -> f32 {
        use Noise::*;
        match self {
            Lint(_) => 0.07,
            Tick => 0.1,
            Step(_) => 0.13,
            Page | Paper | Back => 0.2,
            Snore | Sizzle => 0.14,
            Static | Whistle | Chirp | Hush | Flutter | Drip | Cough | Purr => 0.2,
            Ring | Ding | Squeak | Bubbles | Creak | Rattle => 0.26,
            Bark | Honk | Croak | Baa | DrumRoll => 0.32,
            Pick | Bump | Nope | Munch | Clink => 0.26,
            Heart => 0.42,
            Brakes => 0.16,
            Steam => 0.26,
            Chug | Toot | Rush => 0.34,
            Announce => 0.3,
            Swing | Stab | Throw | Grab => 0.3,
            Fire | Land | Guard | Pop => 0.32,
            Spin | Cast | Fizzle | Sleep => 0.36,
            Voice(_, Mood::Rest) => 0.26,
            Voice(..) => 0.4,
            Right(_) | Shard | Spark | Stone | Boost => 0.36,
            Down | Wrong | Applause => 0.33,
            WindUp | Stairs | Fall | Split | Hone => 0.42,
            Clang | Hit | Anvil | Door | Crumble => 0.5,
            Win | Treasure | FloorDone => 0.5,
            HeavyHit | Hurt => 0.62,
            Panic => 0.5,
        }
    }

    /// Makes the sound: numbers from -1.0 to 1.0.
    pub fn make(self) -> Vec<f32> {
        if let Noise::Voice(throat, mood) = self {
            return speak(throat, mood).into_iter().map(|s| s * self.peak()).collect();
        }
        self.sheet().finish(self.peak())
    }

    fn sheet(self) -> Sheet {
        let l = Layer::new;
        match self {
            Noise::Tick => Sheet::new(&[Layer { fall: 4.0, ..l(Triangle, 0.0, 0.05, 880.0, 820.0, 1.0) }]),
            Noise::Pick => tune(&[(0.0, 0.09, 587.3), (0.06, 0.2, 880.0)], pluck),
            Noise::Back => tune(&[(0.0, 0.08, 659.3), (0.055, 0.14, 440.0)], pluck),
            Noise::Page => Sheet::new(&[
                Layer { rise: 0.04, fall: 1.5, ..l(Hiss, 0.0, 0.13, 2400.0, 5200.0, 0.8) },
                Layer { rise: 0.01, fall: 3.0, ..l(Hiss, 0.09, 0.12, 5200.0, 2600.0, 0.6) },
            ]),
            Noise::Nope => Sheet::new(&[
                Layer { fall: 1.2, dull: 900.0, ..l(Square, 0.0, 0.07, 196.0, 185.0, 0.8) },
                Layer { fall: 1.5, dull: 800.0, ..l(Square, 0.1, 0.12, 156.0, 139.0, 0.8) },
            ]),
            Noise::Lint(n) => {
                let pitch = [1174.7, 1318.5, 1046.5][n as usize % 3];
                Sheet::new(&[Layer { rise: 0.006, fall: 2.0, wobble: (38.0, 0.05), ..l(Triangle, 0.0, 0.055, pitch, pitch * 1.12, 1.0) }])
            }
            Noise::Step(n) => {
                let pitch = [1.0, 0.86, 1.12][n as usize % 3];
                Sheet::new(&[
                    Layer { fall: 4.0, ..l(Sine, 0.0, 0.06, 150.0 * pitch, 70.0, 0.9) },
                    Layer { rise: 0.004, fall: 3.0, ..l(Hiss, 0.004, 0.07, 1500.0 * pitch, 800.0, 0.7) },
                    Layer { fall: 4.0, ..l(Hiss, 0.05, 0.04, 2600.0 * pitch, 1900.0, 0.3) },
                ])
            }
            Noise::Bump => Sheet::new(&[
                Layer { fall: 3.0, ..l(Sine, 0.0, 0.13, 170.0, 60.0, 1.0) },
                Layer { fall: 5.0, ..l(Hiss, 0.0, 0.06, 700.0, 300.0, 0.6) },
            ]),
            // A chord that comes out of nowhere.
            Noise::Stone => {
                let mut sheet = Sheet::default();
                for (i, pitch) in [293.7, 440.0, 587.3, 740.0, 1174.7].into_iter().enumerate() {
                    let at = i as f32 * 0.055;
                    sheet.add(Layer { rise: 0.12, fall: 1.6, wobble: (5.0, 0.004), ..l(Sine, at, 1.1, pitch, pitch, 0.5 / (1.0 + i as f32 * 0.35)) });
                    sheet.add(Layer { fall: 4.0, ..l(Sine, at, 0.5, pitch * 4.0, pitch * 4.0, 0.08) });
                }
                sheet
            }
            // Stone on stone, and then a thud.
            Noise::Door => {
                let mut sheet = Sheet::new(&[
                    Layer { rise: 0.12, fall: 0.5, wobble: (17.0, 0.35), ..l(Hiss, 0.0, 0.62, 240.0, 330.0, 1.0) },
                    Layer { rise: 0.1, fall: 0.6, wobble: (21.0, 0.12), dull: 260.0, ..l(Saw, 0.0, 0.6, 46.0, 58.0, 0.8) },
                    Layer { fall: 3.0, ..l(Sine, 0.62, 0.35, 105.0, 42.0, 1.3) },
                    Layer { fall: 5.0, ..l(Hiss, 0.62, 0.14, 900.0, 300.0, 0.8) },
                ]);
                sheet.echo(0.16, 0.28, 3);
                sheet
            }
            // Down, one step after the other.
            Noise::Stairs => {
                let mut sheet = Sheet::default();
                for i in 0..6 {
                    let (at, less) = (i as f32 * 0.15, 0.88_f32.powi(i));
                    sheet.add(Layer { fall: 3.5, ..l(Sine, at, 0.12, 210.0 * less, 80.0 * less, less) });
                    sheet.add(Layer { fall: 3.0, ..l(Hiss, at, 0.09, 1300.0 * less, 700.0 * less, 0.7 * less) });
                }
                sheet.echo(0.21, 0.4, 4);
                sheet
            }
            Noise::Fall => {
                let mut sheet = Sheet::new(&[
                    Layer { rise: 0.05, fall: 0.5, wobble: (7.0, 0.02), ..l(Sine, 0.0, 1.25, 1250.0, 170.0, 0.6) },
                    Layer { rise: 0.6, fall: 0.8, ..l(Hiss, 0.0, 1.25, 700.0, 1900.0, 0.35) },
                    Layer { fall: 3.0, ..l(Sine, 1.32, 0.3, 130.0, 45.0, 1.2) },
                    Layer { fall: 4.0, ..l(Hiss, 1.32, 0.2, 700.0, 250.0, 0.9) },
                ]);
                sheet.echo(0.17, 0.3, 3);
                sheet
            }
            // A soft roar, and wood that cracks now and then.
            Noise::Fire => {
                let mut sheet = Sheet::new(&[
                    Layer { rise: 0.35, fall: 0.8, wobble: (3.1, 0.25), ..l(Hiss, 0.0, 1.9, 380.0, 300.0, 0.7) },
                    Layer { rise: 0.35, fall: 0.8, wobble: (7.7, 0.2), ..l(Hiss, 0.0, 1.9, 1100.0, 800.0, 0.25) },
                ]);
                for (at, pitch, loud) in [(0.12, 2900.0, 0.9), (0.31, 1900.0, 0.5), (0.38, 3600.0, 0.7), (0.72, 2300.0, 1.0), (0.95, 3100.0, 0.5), (1.02, 2700.0, 0.6), (1.4, 2100.0, 0.7)] {
                    sheet.add(Layer { rise: 0.0005, fall: 6.0, ..l(Hiss, at, 0.035, pitch, pitch * 0.7, loud * 1.6) });
                }
                sheet
            }
            // A lullaby, four notes long.
            Noise::Sleep => tune(&[(0.0, 0.5, 659.3), (0.26, 0.5, 523.3), (0.52, 0.5, 440.0), (0.78, 1.0, 392.0)], bell),
            // In through the nose, and out as a whistle.
            Noise::Snore => Sheet::new(&[
                Layer { rise: 0.3, fall: 1.2, wobble: (23.0, 0.35), ..l(Hiss, 0.0, 0.75, 260.0, 420.0, 1.0) },
                Layer { rise: 0.25, fall: 1.2, wobble: (23.0, 0.06), dull: 500.0, ..l(Saw, 0.0, 0.7, 62.0, 84.0, 0.5) },
                Layer { rise: 0.2, fall: 1.4, ..l(Hiss, 1.0, 0.7, 1500.0, 700.0, 0.35) },
                Layer { rise: 0.15, fall: 1.6, wobble: (6.0, 0.02), ..l(Sine, 1.0, 0.65, 990.0, 520.0, 0.16) },
            ]),
            // Three bites. The first one is the crunchiest.
            Noise::Munch => {
                let mut sheet = Sheet::new(&[]);
                for (at, pitch, loud) in [(0.0, 2300.0, 1.0), (0.2, 1500.0, 0.7), (0.39, 1700.0, 0.55)] {
                    sheet.add(Layer { rise: 0.004, fall: 3.0, wobble: (47.0, 0.4), ..l(Hiss, at, 0.1, pitch, pitch * 0.5, loud) });
                    sheet.add(Layer { rise: 0.004, fall: 4.0, ..l(Sine, at, 0.08, 190.0, 110.0, loud * 0.5) });
                }
                sheet
            }
            // Clay, not glass, so it's short.
            Noise::Clink => {
                let mut sheet = Sheet::new(&[Layer { fall: 6.0, ..l(Hiss, 0.0, 0.02, 3000.0, 2000.0, 0.4) }]);
                for (pitch, loud) in [(1318.5, 0.8), (2217.0, 0.45), (3490.0, 0.2)] {
                    sheet.add(Layer { rise: 0.001, fall: 5.0, ..l(Sine, 0.0, 0.3, pitch, pitch, loud) });
                }
                sheet
            }
            Noise::Sizzle => {
                let mut sheet = Sheet::new(&[Layer { rise: 0.1, fall: 1.0, wobble: (39.0, 0.25), ..l(Hiss, 0.0, 1.3, 5200.0, 4200.0, 0.7) }]);
                for (at, pitch) in [(0.16, 3100.0), (0.37, 2500.0), (0.52, 3600.0), (0.83, 2800.0), (1.02, 3300.0)] {
                    sheet.add(Layer { rise: 0.001, fall: 5.0, ..l(Hiss, at, 0.03, pitch, pitch * 0.7, 1.2) });
                }
                sheet
            }
            Noise::Hone => {
                let mut sheet = Sheet::new(&[
                    Layer { rise: 0.06, fall: 1.0, ..l(Hiss, 0.0, 0.26, 3200.0, 6500.0, 0.8) },
                    Layer { rise: 0.06, fall: 1.0, ..l(Hiss, 0.24, 0.3, 3600.0, 8200.0, 0.8) },
                ]);
                for (pitch, loud) in [(1568.0, 0.6), (2349.3, 0.4), (3951.0, 0.2)] {
                    sheet.add(Layer { fall: 2.5, ..l(Sine, 0.5, 0.9, pitch, pitch, loud) });
                }
                sheet
            }
            Noise::Paper => Sheet::new(&[
                Layer { rise: 0.02, fall: 1.4, wobble: (31.0, 0.3), ..l(Hiss, 0.0, 0.16, 3000.0, 4600.0, 0.8) },
                Layer { rise: 0.02, fall: 2.0, wobble: (27.0, 0.3), ..l(Hiss, 0.18, 0.2, 4200.0, 2500.0, 0.9) },
            ]),
            Noise::Shard => tune(&[(0.0, 0.3, 1760.0), (0.07, 0.5, 2637.0)], glass),
            Noise::Cast => {
                let mut sheet = Sheet::new(&[
                    Layer { rise: 0.18, fall: 1.2, ..l(Hiss, 0.0, 0.42, 500.0, 4200.0, 0.8) },
                    Layer { rise: 0.16, fall: 1.2, wobble: (11.0, 0.03), dull: 2600.0, ..l(Saw, 0.0, 0.4, 146.8, 587.3, 0.45) },
                ]);
                for (i, pitch) in [1174.7, 1480.0, 1760.0, 2349.3].into_iter().enumerate() {
                    sheet.add(Layer { fall: 3.0, ..l(Sine, 0.16 + i as f32 * 0.055, 0.35, pitch, pitch, 0.28) });
                }
                sheet
            }
            // A match that goes out in the rain. Not a punishment: it costs nothing.
            Noise::Fizzle => Sheet::new(&[
                Layer { rise: 0.01, fall: 1.6, ..l(Hiss, 0.0, 0.5, 5200.0, 1300.0, 0.9) },
                Layer { fall: 1.3, wobble: (13.0, 0.05), ..l(Triangle, 0.0, 0.34, 622.3, 277.2, 0.7) },
                Layer { fall: 4.0, ..l(Sine, 0.42, 0.1, 300.0, 620.0, 0.7) },
            ]),
            // Five notes that always sound good together, one step up for every right answer.
            Noise::Right(n) => {
                const LADDER: [f32; 8] = [523.3, 587.3, 659.3, 784.0, 880.0, 1046.5, 1174.7, 1318.5];
                let pitch = LADDER[(n as usize).min(7)];
                tune(&[(0.0, 0.4, pitch), (0.05, 0.45, pitch * 1.5)], wood)
            }
            Noise::Wrong => tune(&[(0.0, 0.3, 233.1), (0.11, 0.42, 174.6)], reed),
            // Everything falls off the table.
            Noise::Panic => {
                let mut sheet = Sheet::new(&[
                    Layer { fall: 1.0, wobble: (19.0, 0.12), dull: 1800.0, ..l(Square, 0.0, 0.42, 880.0, 110.0, 0.7) },
                    Layer { fall: 2.0, ..l(Hiss, 0.05, 0.5, 2200.0, 300.0, 0.9) },
                ]);
                for (at, pitch) in [(0.34, 1900.0), (0.45, 1400.0), (0.53, 2300.0), (0.66, 1650.0)] {
                    sheet.add(Layer { fall: 4.0, ..l(Triangle, at, 0.12, pitch, pitch * 0.94, 0.35) });
                }
                sheet
            }
            Noise::Swing => Sheet::new(&[
                Layer { rise: 0.07, fall: 1.6, ..l(Hiss, 0.0, 0.2, 700.0, 3300.0, 1.0) },
                Layer { rise: 0.08, fall: 2.0, ..l(Sine, 0.0, 0.18, 260.0, 520.0, 0.12) },
            ]),
            Noise::Stab => Sheet::new(&[Layer { rise: 0.03, fall: 2.4, ..l(Hiss, 0.0, 0.14, 1800.0, 5200.0, 1.0) }]),
            Noise::Spin => Sheet::new(&[
                Layer { rise: 0.08, fall: 1.0, ..l(Hiss, 0.0, 0.2, 600.0, 2800.0, 0.8) },
                Layer { rise: 0.06, fall: 1.4, ..l(Hiss, 0.14, 0.26, 900.0, 4600.0, 1.0) },
            ]),
            Noise::Throw => Sheet::new(&[
                Layer { rise: 0.03, fall: 1.4, wobble: (26.0, 0.12), ..l(Triangle, 0.0, 0.26, 420.0, 980.0, 0.6) },
                Layer { rise: 0.05, fall: 1.6, ..l(Hiss, 0.0, 0.24, 1200.0, 3600.0, 0.5) },
            ]),
            // The same, backwards.
            Noise::Grab => Sheet::new(&[
                Layer { rise: 0.18, fall: 1.0, wobble: (26.0, 0.12), ..l(Triangle, 0.0, 0.26, 980.0, 420.0, 0.6) },
                Layer { fall: 4.0, ..l(Sine, 0.25, 0.09, 330.0, 700.0, 0.8) },
            ]),
            Noise::Hit => Sheet::new(&[
                Layer { fall: 3.0, ..l(Sine, 0.0, 0.16, 260.0, 75.0, 1.0) },
                Layer { fall: 5.0, ..l(Hiss, 0.0, 0.1, 2300.0, 900.0, 1.0) },
                Layer { fall: 4.0, dull: 1500.0, ..l(Square, 0.0, 0.07, 330.0, 120.0, 0.35) },
            ]),
            Noise::HeavyHit => {
                let mut sheet = Sheet::new(&[
                    Layer { fall: 2.2, ..l(Sine, 0.0, 0.42, 190.0, 38.0, 1.2) },
                    Layer { fall: 4.0, ..l(Hiss, 0.0, 0.2, 2600.0, 500.0, 1.0) },
                    Layer { fall: 2.0, ..l(Hiss, 0.02, 0.4, 300.0, 140.0, 0.8) },
                    Layer { fall: 4.0, dull: 1200.0, ..l(Square, 0.0, 0.1, 220.0, 60.0, 0.5) },
                ]);
                sheet.echo(0.13, 0.22, 3);
                sheet
            }
            // Metal rings on pitches that don't fit together. That's what makes it metal.
            Noise::Clang => {
                let mut sheet = Sheet::new(&[Layer { fall: 6.0, ..l(Hiss, 0.0, 0.05, 4200.0, 2500.0, 0.8) }]);
                for (pitch, loud) in [(712.0, 0.7), (1163.0, 0.6), (1877.0, 0.5), (2543.0, 0.35), (3719.0, 0.2)] {
                    sheet.add(Layer { rise: 0.001, fall: 3.2, ..l(Sine, 0.0, 0.62, pitch, pitch * 0.995, loud) });
                }
                sheet
            }
            Noise::Chug => {
                let mut sheet = Sheet::default();
                for (i, loud) in [1.0, 0.6, 0.8, 0.55].into_iter().enumerate() {
                    let at = i as f32 * 0.17;
                    sheet.add(Layer { rise: 0.02, fall: 1.8, ..l(Hiss, at, 0.13, 900.0, 420.0, loud) });
                    sheet.add(Layer { rise: 0.004, fall: 3.0, ..l(Sine, at, 0.11, 118.0, 58.0, loud * 0.9) });
                    sheet.add(Layer { fall: 5.0, ..l(Triangle, at + 0.05, 0.04, 1350.0, 1200.0, loud * 0.12) });
                }
                sheet
            }
            Noise::Steam => Sheet::new(&[
                Layer { rise: 0.03, fall: 1.3, ..l(Hiss, 0.0, 1.2, 4600.0, 2300.0, 0.8) },
                Layer { rise: 0.05, fall: 1.1, wobble: (13.0, 0.1), ..l(Hiss, 0.0, 1.0, 1300.0, 700.0, 0.45) },
            ]),
            Noise::Brakes => Sheet::new(&[
                Layer { rise: 0.2, fall: 0.7, wobble: (7.0, 0.012), ..l(Sine, 0.0, 0.95, 1480.0, 1180.0, 0.7) },
                Layer { rise: 0.25, fall: 0.7, wobble: (11.0, 0.01), ..l(Sine, 0.0, 0.95, 1880.0, 1490.0, 0.4) },
                Layer { rise: 0.1, fall: 0.9, ..l(Hiss, 0.0, 0.95, 2600.0, 1500.0, 0.35) },
            ]),
            // Wind, and wheels that find every gap between the rails: ta-tam, ta-tam.
            Noise::Rush => {
                let mut sheet = Sheet::new(&[
                    Layer { rise: 0.35, fall: 1.2, wobble: (9.0, 0.06), ..l(Hiss, 0.0, 2.6, 900.0, 520.0, 0.55) },
                    Layer { rise: 0.4, fall: 1.1, ..l(Hiss, 0.0, 2.5, 3200.0, 1700.0, 0.22) },
                    Layer { rise: 0.3, fall: 1.0, wobble: (13.0, 0.03), ..l(Triangle, 0.0, 2.4, 74.0, 58.0, 0.55) },
                ]);
                for i in 0..7 {
                    let loud = 1.0 - (i as f32 - 2.6).abs() * 0.19;
                    for (late, more) in [(0.0, 1.0), (0.1, 0.75)] {
                        let at = 0.16 + i as f32 * 0.31 + late;
                        sheet.add(Layer { rise: 0.002, fall: 3.6, ..l(Sine, at, 0.11, 190.0, 84.0, loud * more * 1.1) });
                        sheet.add(Layer { rise: 0.001, fall: 5.0, ..l(Hiss, at, 0.05, 2600.0, 1500.0, loud * more * 0.7) });
                    }
                }
                sheet
            }
            Noise::Announce => {
                let mut sheet = Sheet::default();
                for (i, pitch) in [783.99, 659.26, 523.25].into_iter().enumerate() {
                    sheet.add(Layer { rise: 0.004, fall: 2.6, ..l(Sine, i as f32 * 0.24, 0.7, pitch, pitch, 0.8) });
                    sheet.add(Layer { rise: 0.004, fall: 4.0, ..l(Sine, i as f32 * 0.24, 0.4, pitch * 2.0, pitch * 2.0, 0.2) });
                }
                // Syllables, through a small speaker, with a hand in front of it.
                let words = [(0.14, 196.0), (0.09, 220.0), (0.18, 208.0), (0.0, 0.0), (0.1, 233.0), (0.1, 208.0), (0.2, 185.0), (0.0, 0.0), (0.12, 220.0), (0.24, 165.0)];
                let mut at = 1.05;
                for (long, pitch) in words {
                    if long > 0.0 {
                        sheet.add(Layer { rise: 0.02, fall: 0.8, wobble: (21.0, 0.03), dull: 1150.0, ..l(Triangle, at, long, pitch * 1.06, pitch * 0.94, 0.8) });
                        sheet.add(Layer { rise: 0.02, fall: 0.9, ..l(Hiss, at, long, 1500.0, 1150.0, 0.16) });
                    }
                    at += long + 0.045;
                }
                sheet.echo(0.12, 0.3, 2);
                sheet
            }
            // Two notes that don't quite fit, and that's why everybody knows what it is.
            Noise::Toot => {
                let mut sheet = Sheet::default();
                for (at, long) in [(0.0, 0.2), (0.27, 0.62)] {
                    for (pitch, loud) in [(554.4, 0.7), (659.3, 0.6), (831.0, 0.35)] {
                        sheet.add(Layer { rise: 0.05, fall: 0.7, wobble: (5.0, 0.006), dull: 2400.0, ..l(Triangle, at, long, pitch * 0.97, pitch, loud) });
                    }
                    sheet.add(Layer { rise: 0.04, fall: 0.8, ..l(Hiss, at, long, 2100.0, 1700.0, 0.3) });
                }
                sheet.echo(0.21, 0.25, 3);
                sheet
            }
            // Two soft thumps, and the second one is a bit higher.
            Noise::Heart => {
                let mut sheet = Sheet::default();
                for (at, pitch, loud) in [(0.0, 104.0, 1.0), (0.19, 124.0, 0.7)] {
                    sheet.add(Layer { rise: 0.012, fall: 2.6, ..l(Sine, at, 0.17, pitch, pitch * 0.46, loud) });
                    sheet.add(Layer { rise: 0.008, fall: 4.0, ..l(Hiss, at, 0.07, 260.0, 140.0, loud * 0.5) });
                }
                sheet
            }
            Noise::Land => Sheet::new(&[
                Layer { fall: 3.0, ..l(Sine, 0.0, 0.12, 130.0, 55.0, 1.0) },
                Layer { rise: 0.01, fall: 2.5, ..l(Hiss, 0.0, 0.16, 800.0, 400.0, 0.6) },
            ]),
            Noise::Hurt => Sheet::new(&[
                Layer { fall: 2.6, ..l(Sine, 0.0, 0.26, 210.0, 52.0, 1.1) },
                Layer { fall: 4.0, ..l(Hiss, 0.0, 0.13, 1600.0, 600.0, 1.0) },
                Layer { fall: 2.0, dull: 1100.0, ..l(Saw, 0.0, 0.18, 240.0, 105.0, 0.45) },
            ]),
            Noise::Guard => {
                let mut sheet = Sheet::default();
                for (i, pitch) in [523.3, 784.0, 1174.7].into_iter().enumerate() {
                    sheet.add(Layer { rise: 0.05, fall: 1.7, wobble: (9.0, 0.01), ..l(Triangle, i as f32 * 0.035, 0.42, pitch * 0.97, pitch, 0.5) });
                }
                sheet
            }
            // Something winds itself up, and you'd better do something about it.
            Noise::WindUp => Sheet::new(&[
                Layer { rise: 0.45, fall: 0.6, wobble: (15.0, 0.06), dull: 900.0, ..l(Saw, 0.0, 0.62, 58.0, 150.0, 1.0) },
                Layer { rise: 0.5, fall: 0.6, ..l(Hiss, 0.0, 0.62, 250.0, 1300.0, 0.5) },
            ]),
            // Bricks, sand, and one little pop.
            Noise::Crumble => {
                let mut sheet = Sheet::new(&[
                    Layer { fall: 4.0, ..l(Sine, 0.0, 0.1, 420.0, 900.0, 0.8) },
                    Layer { rise: 0.02, fall: 1.4, ..l(Hiss, 0.03, 0.75, 1700.0, 420.0, 0.6) },
                ]);
                for (i, pitch) in [300.0, 230.0, 270.0, 180.0, 210.0, 150.0, 120.0].into_iter().enumerate() {
                    let at = 0.06 + i as f32 * 0.085 + (i % 3) as f32 * 0.013;
                    let loud = 0.9 - i as f32 * 0.09;
                    sheet.add(Layer { fall: 4.0, ..l(Sine, at, 0.09, pitch, pitch * 0.5, loud) });
                    sheet.add(Layer { fall: 5.0, ..l(Hiss, at, 0.05, pitch * 7.0, pitch * 4.0, loud * 0.7) });
                }
                sheet
            }
            Noise::Split => Sheet::new(&[
                Layer { rise: 0.02, fall: 1.0, wobble: (24.0, 0.2), ..l(Sine, 0.0, 0.2, 260.0, 720.0, 0.8) },
                Layer { fall: 4.0, ..l(Sine, 0.2, 0.09, 900.0, 420.0, 1.0) },
                Layer { fall: 4.0, ..l(Sine, 0.27, 0.11, 1150.0, 520.0, 1.0) },
            ]),
            Noise::Pop => Sheet::new(&[
                Layer { rise: 0.002, fall: 2.5, ..l(Sine, 0.0, 0.07, 380.0, 1250.0, 1.0) },
                Layer { fall: 5.0, ..l(Hiss, 0.05, 0.05, 3400.0, 2200.0, 0.6) },
            ]),
            Noise::Boost => tune(&[(0.0, 0.16, 587.3), (0.06, 0.16, 740.0), (0.12, 0.4, 987.8)], pluck),
            Noise::Spark => tune(&[(0.0, 0.2, 1318.5), (0.045, 0.2, 1760.0), (0.09, 0.24, 2093.0), (0.135, 0.5, 2637.0)], glass),
            Noise::Anvil => {
                let mut sheet = Sheet::new(&[
                    Layer { fall: 6.0, ..l(Hiss, 0.0, 0.04, 3200.0, 1800.0, 0.9) },
                    Layer { fall: 4.0, ..l(Sine, 0.0, 0.08, 240.0, 110.0, 0.9) },
                ]);
                for (pitch, loud) in [(1480.0, 0.7), (2217.0, 0.4), (4030.0, 0.35), (5610.0, 0.15)] {
                    sheet.add(Layer { rise: 0.001, fall: 2.8, ..l(Sine, 0.0, 0.95, pitch, pitch, loud) });
                }
                sheet
            }
            Noise::Win => {
                let mut sheet = tune(&[(0.0, 0.18, 523.3), (0.1, 0.18, 659.3), (0.2, 0.18, 784.0), (0.3, 0.9, 1046.5)], horn);
                sheet.mix(tune(&[(0.3, 0.9, 659.3), (0.3, 0.9, 784.0)], horn), 0.6);
                sheet.mix(tune(&[(0.42, 0.5, 2093.0), (0.5, 0.5, 2637.0), (0.58, 0.8, 3136.0)], glass), 0.3);
                sheet
            }
            Noise::Applause => {
                let mut sheet = Sheet::new(&[]);
                let mut n = 7_u32;
                for i in 0..130 {
                    n = n.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                    let (a, b) = ((n >> 16) % 1000, (n >> 8) % 997);
                    // Everybody starts at once, and the last one stops a little later than all others.
                    let at = (a as f32 / 1000.0).powf(1.5) * 2.2;
                    let loud = (0.5 + b as f32 / 1000.0) * (1.0 - at / 2.5) * (at * 6.0 + 0.4).min(1.0);
                    let pitch = 900.0 + (b * 7 % 1300) as f32 + (i % 5) as f32 * 90.0;
                    sheet.add(Layer { rise: 0.001, fall: 5.0, ..l(Hiss, at, 0.05, pitch, pitch * 0.8, loud) });
                }
                sheet
            }
            Noise::Ring => {
                let mut sheet = Sheet::new(&[]);
                for i in 0..13 {
                    let pitch = if i % 2 == 0 { 1975.5 } else { 2349.3 };
                    let at = i as f32 * 0.045;
                    sheet.add(Layer { rise: 0.001, fall: 3.0, ..l(Sine, at, 0.16, pitch, pitch, 0.6) });
                    sheet.add(Layer { rise: 0.001, fall: 4.0, ..l(Sine, at, 0.09, pitch * 2.71, pitch * 2.71, 0.25) });
                    sheet.add(Layer { rise: 0.0005, fall: 5.0, ..l(Hiss, at, 0.012, 5200.0, 3200.0, 0.4) });
                }
                sheet
            }
            Noise::Ding => {
                let mut sheet = tune(&[(0.0, 0.8, 1568.0)], bell);
                sheet.add(Layer { rise: 0.001, fall: 4.0, ..l(Sine, 0.0, 0.35, 1568.0 * 2.76, 1568.0 * 2.76, 0.22) });
                sheet.add(Layer { rise: 0.0005, fall: 6.0, ..l(Hiss, 0.0, 0.02, 4800.0, 2600.0, 0.5) });
                sheet
            }
            // It needs a moment until it's sure.
            Noise::Whistle => Sheet::new(&[
                Layer { rise: 0.3, fall: 0.7, wobble: (24.0, 0.012), ..l(Sine, 0.0, 0.85, 1500.0, 2350.0, 0.5) },
                Layer { rise: 0.35, fall: 0.7, wobble: (24.0, 0.012), ..l(Sine, 0.0, 0.85, 1890.0, 2960.0, 0.22) },
                Layer { rise: 0.2, fall: 0.8, ..l(Hiss, 0.0, 0.85, 3200.0, 5200.0, 0.4) },
            ]),
            Noise::DrumRoll => {
                let mut sheet = Sheet::new(&[]);
                for i in 0..15 {
                    let (at, loud) = (i as f32 * 0.047, 0.35 + i as f32 * 0.035);
                    sheet.add(Layer { rise: 0.001, fall: 4.0, ..l(Hiss, at, 0.06, 2300.0, 1500.0, loud) });
                    sheet.add(Layer { rise: 0.001, fall: 4.0, ..l(Sine, at, 0.05, 230.0, 170.0, loud * 0.7) });
                }
                sheet.add(Layer { fall: 3.0, ..l(Sine, 0.72, 0.3, 120.0, 46.0, 1.2) });
                sheet.add(Layer { rise: 0.002, fall: 2.4, ..l(Hiss, 0.72, 0.6, 6400.0, 4200.0, 0.7) });
                sheet
            }
            Noise::Squeak => Sheet::new(&[
                Layer { rise: 0.01, fall: 0.8, wobble: (33.0, 0.03), ..l(Triangle, 0.0, 0.1, 720.0, 1650.0, 0.8) },
                Layer { rise: 0.01, fall: 1.2, wobble: (29.0, 0.04), ..l(Triangle, 0.13, 0.15, 1500.0, 640.0, 0.9) },
                Layer { rise: 0.01, fall: 1.5, ..l(Hiss, 0.0, 0.26, 2600.0, 1400.0, 0.18) },
            ]),
            Noise::Bubbles => {
                let mut sheet = Sheet::new(&[]);
                for (at, pitch, loud) in [(0.0, 210.0, 1.0), (0.1, 330.0, 0.6), (0.17, 250.0, 0.9), (0.3, 420.0, 0.5), (0.36, 290.0, 0.8), (0.5, 510.0, 0.4)] {
                    sheet.add(Layer { rise: 0.006, fall: 2.2, ..l(Sine, at, 0.09, pitch, pitch * 2.3, loud) });
                }
                sheet
            }
            Noise::Static => Sheet::new(&[
                Layer { rise: 0.004, fall: 0.5, wobble: (61.0, 0.35), ..l(Hiss, 0.0, 0.16, 2300.0, 2700.0, 1.0) },
                Layer { rise: 0.004, fall: 0.6, dull: 2600.0, ..l(Square, 0.19, 0.09, 1108.7, 1108.7, 0.3) },
                Layer { rise: 0.004, fall: 1.0, wobble: (47.0, 0.4), ..l(Hiss, 0.3, 0.13, 2900.0, 1700.0, 0.9) },
            ]),
            Noise::Bark => {
                let mut sheet = Sheet::new(&[]);
                for (at, more) in [(0.0, 1.0), (0.19, 1.12)] {
                    sheet.add(Layer { rise: 0.012, fall: 1.6, dull: 1500.0, ..l(Saw, at, 0.12, 330.0 * more, 170.0 * more, 1.0) });
                    sheet.add(Layer { rise: 0.01, fall: 2.0, ..l(Hiss, at, 0.09, 1100.0 * more, 600.0, 0.6) });
                }
                sheet
            }
            // Slowly, because nobody should hear it.
            Noise::Creak => Sheet::new(&[
                Layer { rise: 0.05, fall: 0.7, wobble: (27.0, 0.24), dull: 1300.0, ..l(Saw, 0.0, 0.42, 96.0, 168.0, 0.9) },
                Layer { rise: 0.05, fall: 0.8, wobble: (31.0, 0.1), ..l(Sine, 0.0, 0.42, 620.0, 910.0, 0.22) },
            ]),
            Noise::Rattle => {
                let mut sheet = Sheet::new(&[]);
                for (at, pitch) in [(0.0, 760.0), (0.05, 1180.0), (0.09, 540.0), (0.15, 980.0), (0.19, 1420.0), (0.26, 690.0), (0.31, 1060.0), (0.39, 600.0)] {
                    sheet.add(Layer { rise: 0.001, fall: 4.0, ..l(Triangle, at, 0.06, pitch, pitch * 0.8, 0.6) });
                    sheet.add(Layer { rise: 0.001, fall: 5.0, ..l(Hiss, at, 0.03, pitch * 3.0, pitch * 2.0, 0.7) });
                }
                sheet
            }
            Noise::Flutter => {
                let mut sheet = Sheet::new(&[]);
                for i in 0..7 {
                    let (at, loud) = (i as f32 * 0.068, 1.0 - i as f32 * 0.12);
                    sheet.add(Layer { rise: 0.012, fall: 2.4, dull: 2300.0, ..l(Hiss, at, 0.06, 900.0, 1900.0, loud) });
                }
                sheet
            }
            Noise::Drip => Sheet::new(&[
                Layer { rise: 0.002, fall: 3.0, ..l(Sine, 0.0, 0.1, 620.0, 1480.0, 1.0) },
                Layer { rise: 0.004, fall: 3.0, ..l(Sine, 0.13, 0.12, 940.0, 1720.0, 0.35) },
                Layer { rise: 0.004, fall: 3.0, ..l(Sine, 0.29, 0.12, 940.0, 1720.0, 0.12) },
            ]),
            Noise::Cough => Sheet::new(&[
                Layer { rise: 0.01, fall: 2.0, dull: 1500.0, ..l(Hiss, 0.0, 0.13, 900.0, 500.0, 1.0) },
                Layer { rise: 0.01, fall: 2.0, dull: 700.0, ..l(Saw, 0.0, 0.12, 190.0, 120.0, 0.5) },
                Layer { rise: 0.01, fall: 1.8, dull: 1300.0, ..l(Hiss, 0.24, 0.17, 800.0, 420.0, 0.8) },
                Layer { rise: 0.01, fall: 1.8, dull: 600.0, ..l(Saw, 0.24, 0.15, 170.0, 100.0, 0.4) },
            ]),
            Noise::Purr => {
                let mut sheet = Sheet::new(&[]);
                for (at, long, pitch) in [(0.0, 0.62, 27.0), (0.7, 0.75, 24.0)] {
                    sheet.add(Layer { rise: 0.18, fall: 0.6, wobble: (pitch, 0.5), dull: 420.0, ..l(Saw, at, long, 58.0, 54.0, 1.0) });
                    sheet.add(Layer { rise: 0.18, fall: 0.6, wobble: (pitch, 0.5), dull: 900.0, ..l(Hiss, at, long, 400.0, 500.0, 0.3) });
                }
                sheet
            }
            Noise::Honk => Sheet::new(&[
                Layer { rise: 0.015, fall: 0.7, wobble: (31.0, 0.03), dull: 1900.0, ..l(Saw, 0.0, 0.13, 392.0, 330.0, 1.0) },
                Layer { rise: 0.015, fall: 0.8, wobble: (31.0, 0.03), dull: 1900.0, ..l(Saw, 0.17, 0.2, 440.0, 311.0, 1.0) },
            ]),
            Noise::Croak => Sheet::new(&[
                Layer { rise: 0.02, fall: 0.6, wobble: (38.0, 0.45), dull: 1100.0, ..l(Saw, 0.0, 0.2, 104.0, 128.0, 1.0) },
                Layer { rise: 0.02, fall: 0.9, wobble: (34.0, 0.45), dull: 1300.0, ..l(Saw, 0.24, 0.24, 118.0, 176.0, 1.0) },
            ]),
            Noise::Baa => Sheet::new(&[
                Layer { rise: 0.03, fall: 0.6, wobble: (9.5, 0.05), dull: 2100.0, ..l(Saw, 0.0, 0.48, 415.3, 349.2, 0.9) },
                Layer { rise: 0.03, fall: 0.8, wobble: (9.5, 0.12), ..l(Hiss, 0.0, 0.48, 1300.0, 1000.0, 0.2) },
            ]),
            Noise::Chirp => Sheet::new(&[
                Layer { rise: 0.004, fall: 1.2, ..l(Sine, 0.0, 0.06, 2700.0, 3900.0, 0.8) },
                Layer { rise: 0.004, fall: 1.2, ..l(Sine, 0.1, 0.06, 2900.0, 4100.0, 0.8) },
                Layer { rise: 0.004, fall: 1.4, wobble: (30.0, 0.05), ..l(Sine, 0.2, 0.14, 3900.0, 2600.0, 0.9) },
            ]),
            Noise::Hush => Sheet::new(&[
                Layer { rise: 0.05, fall: 0.9, ..l(Hiss, 0.0, 0.55, 3000.0, 2500.0, 0.9) },
                Layer { rise: 0.05, fall: 0.9, ..l(Hiss, 0.0, 0.5, 5600.0, 4700.0, 0.4) },
            ]),
            Noise::Down => tune(&[(0.0, 0.32, 392.0), (0.26, 0.32, 349.2), (0.52, 0.32, 311.1), (0.78, 1.1, 261.6)], reed),
            Noise::Treasure => {
                let mut sheet = tune(&[(0.0, 0.16, 587.3), (0.12, 0.16, 740.0), (0.24, 0.3, 659.3), (0.42, 0.16, 880.0), (0.54, 1.0, 1174.7)], horn);
                sheet.mix(tune(&[(0.24, 0.3, 493.9), (0.54, 1.0, 740.0), (0.54, 1.0, 880.0)], horn), 0.55);
                sheet.mix(tune(&[(0.66, 0.6, 2349.3), (0.74, 0.6, 2960.0), (0.82, 0.9, 3520.0)], glass), 0.3);
                sheet
            }
            Noise::FloorDone => {
                let mut sheet = tune(
                    &[(0.0, 0.2, 523.3), (0.15, 0.2, 587.3), (0.3, 0.2, 698.5), (0.45, 0.45, 880.0), (0.8, 0.2, 932.3), (0.95, 1.5, 1046.5)],
                    horn,
                );
                sheet.mix(tune(&[(0.45, 0.45, 698.5), (0.95, 1.5, 523.3), (0.95, 1.5, 659.3), (0.95, 1.5, 784.0)], horn), 0.5);
                sheet.mix(tune(&[(0.0, 0.5, 130.8), (0.45, 0.5, 174.6), (0.95, 1.6, 130.8)], reed), 0.5);
                for at in [0.0, 0.45, 0.95] {
                    sheet.add(Layer { fall: 2.5, ..l(Sine, at, 0.3, 120.0, 44.0, 0.9) });
                }
                sheet
            }
            Noise::Voice(..) => Sheet::default(),
        }
    }
}

/// A melody: (when, how long, which pitch), played on one instrument.
fn tune(notes: &[(f32, f32, f32)], instrument: fn(f32, f32, f32) -> Vec<Layer>) -> Sheet {
    let mut sheet = Sheet::default();
    for (at, long, pitch) in notes {
        for layer in instrument(*at, *long, *pitch) {
            sheet.add(layer);
        }
    }
    sheet
}

// The instruments. Each one is a pitch and a few higher ones on top, which die away at their own
// speed.

fn pluck(at: f32, long: f32, pitch: f32) -> Vec<Layer> {
    let l = Layer::new;
    vec![Layer { fall: 3.0, ..l(Triangle, at, long, pitch, pitch, 0.8) }, Layer { fall: 5.0, ..l(Sine, at, long * 0.6, pitch * 2.0, pitch * 2.0, 0.3) }]
}

/// Like a xylophone made of wood.
fn wood(at: f32, long: f32, pitch: f32) -> Vec<Layer> {
    let l = Layer::new;
    vec![
        Layer { rise: 0.001, fall: 3.5, ..l(Sine, at, long, pitch, pitch, 0.8) },
        Layer { rise: 0.001, fall: 6.0, ..l(Sine, at, long * 0.5, pitch * 3.9, pitch * 3.9, 0.35) },
        Layer { rise: 0.0005, fall: 5.0, ..l(Hiss, at, 0.02, 2500.0, 1500.0, 0.3) },
    ]
}

fn glass(at: f32, long: f32, pitch: f32) -> Vec<Layer> {
    let l = Layer::new;
    vec![Layer { rise: 0.001, fall: 3.0, ..l(Sine, at, long, pitch, pitch, 0.7) }, Layer { rise: 0.001, fall: 5.0, ..l(Sine, at, long * 0.6, pitch * 2.76, pitch * 2.76, 0.25) }]
}

fn bell(at: f32, long: f32, pitch: f32) -> Vec<Layer> {
    let l = Layer::new;
    vec![
        Layer { rise: 0.004, fall: 2.2, ..l(Sine, at, long * 1.4, pitch, pitch, 0.7) },
        Layer { rise: 0.004, fall: 3.5, ..l(Sine, at, long, pitch * 2.0, pitch * 2.0, 0.25) },
        Layer { rise: 0.004, fall: 5.0, ..l(Sine, at, long * 0.6, pitch * 4.1, pitch * 4.1, 0.08) },
    ]
}

/// A small, proud brass band.
fn horn(at: f32, long: f32, pitch: f32) -> Vec<Layer> {
    let l = Layer::new;
    vec![
        Layer { rise: 0.02, fall: 1.1, wobble: (5.5, 0.004), dull: pitch * 4.5, ..l(Saw, at, long, pitch * 0.997, pitch, 0.5) },
        Layer { rise: 0.02, fall: 1.1, wobble: (4.7, 0.004), dull: pitch * 3.5, ..l(Square, at, long, pitch * 1.003, pitch * 1.003, 0.3) },
    ]
}

/// Low and a little sad, like a bassoon.
fn reed(at: f32, long: f32, pitch: f32) -> Vec<Layer> {
    let l = Layer::new;
    vec![
        Layer { rise: 0.03, fall: 1.2, wobble: (5.0, 0.008), dull: pitch * 5.0, ..l(Square, at, long, pitch, pitch * 0.985, 0.6) },
        Layer { rise: 0.03, fall: 1.4, ..l(Sine, at, long, pitch, pitch * 0.985, 0.4) },
    ]
}

impl Noise {
    /// Sounds of things vary a little each time. Notes and voices don't.
    pub(super) fn varies(self) -> bool {
        use Noise::*;
        matches!(self, Tick | Step(_) | Bump | Page | Paper | Swing | Stab | Spin | Throw | Grab | Hit | HeavyHit | Clang | Land | Hurt | Crumble | Pop | Anvil | Snore | Munch | Clink | Sizzle | Rattle | Creak | Squeak | Bubbles | Flutter | Drip | Cough | Purr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Loud enough to hear, never too loud, no longer than it should be, and it ends in silence.
    #[test]
    fn every_sound_is_fit_to_be_played() {
        let mut all = Noise::all();
        for name in ["blob", "rat", "structopus", "the odd sock", "piggy-bank"] {
            for mood in [Mood::Hello, Mood::Attack, Mood::Ouch, Mood::Rest, Mood::Bye] {
                all.extend([true, false].map(|deep| Noise::Voice(Throat::of(name, deep), mood)));
            }
        }
        for noise in all {
            let sound = noise.make();
            let seconds = sound.len() as f32 / super::super::RATE;
            let peak = sound.iter().fold(0.0_f32, |most, s| most.max(s.abs()));
            assert!(sound.iter().all(|s| s.is_finite()), "{noise:?}");
            assert!((0.03..3.2).contains(&seconds), "{noise:?} takes {seconds} seconds");
            assert!((0.05..=0.7).contains(&peak), "{noise:?} is {peak} loud");
            assert!(sound.last().unwrap().abs() < 0.01, "{noise:?} ends with a click");
        }
    }

    #[test]
    fn everybody_sounds_like_themselves() {
        let say = |name: &str| Noise::Voice(Throat::of(name, false), Mood::Hello).make();
        assert_eq!(say("blob"), say("blob"));
        assert_ne!(say("blob"), say("rat"));
        assert!(Throat::of("blob", true).pitch() < Throat::of("blob", false).pitch());
    }
}
