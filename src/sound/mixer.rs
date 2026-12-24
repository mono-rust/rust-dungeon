//! Puts all sounds that play at the same moment into one stream of numbers.
//!
//! That's easier than it sounds. Two sounds at once are the two numbers added up. The rest of this
//! file is: how loud, how far to the left or right, and the echo of a dungeon.

use super::music::Clock;
use super::synth::RATE;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError};

/// What the game tells the mixer.
pub enum Order {
    Play {
        samples: Arc<[f32]>,
        loud: f32,
        /// 1.0 as it is, 1.1 a bit higher and quicker.
        pitch: f32,
        /// -1.0 is all the way to the left, 1.0 to the right.
        side: f32,
    },
    /// How loud everything is, from 0.0 to 1.0.
    Volume(f32),
    /// The same for the music alone.
    Music(f32),
    /// This piece of music should be heard from now on, and all others should fade. `heat` is how loud its
    /// lively part is, and `far` how much it sounds as if it came through a door.
    Deck { deck: u32, heat: f32, far: f32 },
    /// One bar of a piece, and when it starts, counted from the beginning of its deck.
    Bar { deck: u32, lively: bool, at: u64, frames: Arc<[[f32; 2]]> },
}

/// A piece of music that's on. While one fades into another, there are two.
struct Deck {
    number: u32,
    /// How far it is.
    at: f64,
    bars: Vec<Bar>,
    /// How loud the piece is, and its lively part. Both glide to where they should be.
    loud: f32,
    heat: f32,
    hot: f32,
    /// How far away it is, and should be.
    far: f32,
    farther: f32,
    /// The same music without its high notes. That's all a door does.
    low: [f32; 2],
}

struct Bar {
    lively: bool,
    at: u64,
    frames: Arc<[[f32; 2]]>,
}

impl Deck {
    /// The next two numbers. `glide` is how quickly it gets louder and softer, and `door` how much of a quick
    /// change gets through a door.
    fn next(&mut self, wanted: bool, step: f64, glide: (f32, f32), door: f32) -> [f32; 2] {
        self.loud += (wanted as i32 as f32 - self.loud) * glide.0;
        self.heat += (self.hot - self.heat) * if self.hot > self.heat { glide.1 } else { glide.0 };
        let mut sum = [0.0; 2];
        for bar in &self.bars {
            let place = self.at - bar.at as f64;
            if place < 0.0 {
                continue;
            }
            let (i, part) = (place as usize, place.fract() as f32);
            let (Some(a), Some(b)) = (bar.frames.get(i), bar.frames.get(i + 1)) else { continue };
            let loud = self.loud * if bar.lively { self.heat } else { 1.0 };
            for ear in 0..2 {
                sum[ear] += (a[ear] + (b[ear] - a[ear]) * part) * loud;
            }
        }
        self.at += step;
        self.far += (self.farther - self.far) * glide.0;
        for (all, low) in sum.iter_mut().zip(&mut self.low) {
            *low += (*all - *low) * door;
            *all += (*low * 1.25 - *all) * self.far;
        }
        sum
    }
}

/// One sound that's playing.
struct Track {
    samples: Arc<[f32]>,
    /// The next number to play. Not a whole one, because some sounds play a little faster.
    at: f32,
    step: f32,
    loud: (f32, f32),
}

pub struct Mixer {
    inbox: Receiver<Order>,
    tracks: Vec<Track>,
    volume: f32,
    /// Where the volume is going. It glides there, because a jump makes a click.
    wanted: f32,
    /// Numbers per second that the speaker wants.
    rate: f32,
    cave: Cave,
    decks: Vec<Deck>,
    /// The number of the deck that should be heard.
    on: u32,
    music: f32,
    music_wanted: f32,
    clock: Clock,
    /// Seconds since something played.
    quiet: f32,
}

/// More than this at once is only noise.
const MOST: usize = 24;

impl Mixer {
    pub fn new(inbox: Receiver<Order>, rate: f32, clock: Clock) -> Self {
        Self {
            inbox,
            tracks: Vec::new(),
            volume: 0.0,
            wanted: 0.0,
            rate,
            cave: Cave::new(rate),
            decks: Vec::new(),
            on: 0,
            music: 0.0,
            music_wanted: 0.0,
            clock,
            quiet: 0.0,
        }
    }

    fn follow(&mut self, order: Order) {
        match order {
            Order::Play { samples, loud, pitch, side } => {
                if self.tracks.len() >= MOST {
                    self.tracks.remove(0);
                }
                // Both ears hear everything, one of them a bit more.
                let side = side.clamp(-1.0, 1.0) * 0.5;
                let step = RATE / self.rate * pitch.clamp(0.25, 4.0);
                self.tracks.push(Track { samples, at: 0.0, step, loud: (loud * (1.0 - side), loud * (1.0 + side)) });
                self.quiet = 0.0;
            }
            Order::Volume(v) => self.wanted = v.clamp(0.0, 1.0),
            Order::Music(v) => self.music_wanted = v.clamp(0.0, 1.0),
            Order::Deck { deck, heat, far } => {
                self.on = deck;
                if let Some(deck) = self.decks.iter_mut().find(|d| d.number == deck) {
                    (deck.hot, deck.farther) = (heat, far);
                } else {
                    self.decks.push(Deck { number: deck, at: 0.0, bars: Vec::new(), loud: 0.0, heat, hot: heat, far, farther: far, low: [0.0; 2] });
                }
                self.quiet = 0.0;
            }
            Order::Bar { deck, lively, at, frames } => {
                if let Some(deck) = self.decks.iter_mut().find(|d| d.number == deck) {
                    deck.bars.push(Bar { lively, at, frames });
                }
            }
        }
    }

    /// Takes everything that's in the inbox. False as soon as the game has gone.
    fn read_orders(&mut self) -> bool {
        loop {
            match self.inbox.try_recv() {
                Ok(order) => self.follow(order),
                Err(TryRecvError::Empty) => return true,
                Err(TryRecvError::Disconnected) => return false,
            }
        }
    }

    /// Sleeps until there's something to play. False when the game has gone.
    #[cfg(not(any(windows, target_os = "macos")))]
    pub fn wait(&mut self) -> bool {
        while self.quiet > 0.0 {
            match self.inbox.recv() {
                Ok(order) => self.follow(order),
                Err(_) => return false,
            }
        }
        true
    }

    /// Nothing plays, and the last echo is gone too.
    #[cfg(not(any(windows, target_os = "macos")))]
    pub fn is_quiet(&self) -> bool {
        self.quiet > 1.2
    }

    /// The next numbers, for the left and the right ear. False when the game has ended.
    pub fn fill(&mut self, out: &mut [[f32; 2]]) -> bool {
        let there = self.read_orders();
        let glide = 1.0 - (-1.0 / (0.02 * self.rate)).exp();
        let slow = (1.0 - (-1.0 / (0.45 * self.rate)).exp(), 1.0 - (-1.0 / (0.05 * self.rate)).exp());
        let step = (RATE / self.rate) as f64;
        let door = 1.0 - (-2.0 * std::f32::consts::PI * 380.0 / self.rate).exp();
        for frame in out.iter_mut() {
            let (mut left, mut right) = (0.0, 0.0);
            for track in &mut self.tracks {
                let i = track.at as usize;
                let part = track.at.fract();
                let a = track.samples.get(i).copied().unwrap_or(0.0);
                let b = track.samples.get(i + 1).copied().unwrap_or(0.0);
                let value = a + (b - a) * part;
                left += value * track.loud.0;
                right += value * track.loud.1;
                track.at += track.step;
            }
            let echo = self.cave.answer((left + right) * 0.5);
            self.volume += (self.wanted - self.volume) * glide;
            // The music brings its own room, so it doesn't go through the cave.
            self.music += (self.music_wanted - self.music) * glide;
            for deck in &mut self.decks {
                let [l, r] = deck.next(deck.number == self.on, step, slow, door);
                left += l * self.music;
                right += r * self.music;
            }
            *frame = [soft(left + echo.0), soft(right + echo.1)].map(|v| v * self.volume);
        }
        self.tracks.retain(|t| (t.at as usize) < t.samples.len());
        for deck in &mut self.decks {
            let now = deck.at;
            deck.bars.retain(|b| now < (b.at + b.frames.len() as u64) as f64);
        }
        let on = self.on;
        self.decks.retain(|d| if d.number == on { !d.bars.is_empty() || d.at < 1.0 } else { d.loud > 0.0005 });
        if let Some(deck) = self.decks.iter().find(|d| d.number == on) {
            self.clock.set(deck.number, deck.at as u64);
        }
        if self.tracks.is_empty() && self.decks.is_empty() {
            self.quiet += out.len() as f32 / self.rate;
        } else {
            self.quiet = 0.0;
        }
        there
    }
}

/// Keeps everything between -1.0 and 1.0 without cutting it off. Soft sounds stay as they are.
fn soft(value: f32) -> f32 {
    let size = value.abs();
    if size < 0.6 { value } else { value.signum() * (0.6 + 0.4 * ((size - 0.6) / 0.4).tanh()) }
}

/// The echo of a room made of stone. Four walls, each at another distance. What comes back goes
/// around again, a little softer and duller each time.
struct Cave {
    walls: [Wall; 4],
}

struct Wall {
    heard: Vec<f32>,
    at: usize,
    dull: f32,
}

impl Cave {
    const WET: f32 = 0.11;

    fn new(rate: f32) -> Self {
        // The distances share no common factor, or the room would hum one note.
        let walls = [0.0437, 0.0531, 0.0613, 0.0719].map(|seconds: f32| Wall { heard: vec![0.0; (seconds * rate) as usize], at: 0, dull: 0.0 });
        Self { walls }
    }

    fn answer(&mut self, value: f32) -> (f32, f32) {
        let mut back = [0.0; 4];
        for (wall, back) in self.walls.iter_mut().zip(&mut back) {
            let old = wall.heard[wall.at];
            wall.dull += (old - wall.dull) * 0.35;
            // Tiny leftovers would go round for ever, and very small numbers are slow to work with.
            let next = value + wall.dull * 0.68;
            wall.heard[wall.at] = if next.abs() < 1e-6 { 0.0 } else { next };
            wall.at = (wall.at + 1) % wall.heard.len();
            *back = old;
        }
        ((back[0] + back[2]) * Self::WET, (back[1] + back[3]) * Self::WET)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;

    fn play(orders: Vec<Order>, frames: usize) -> Vec<[f32; 2]> {
        let (send, inbox) = channel();
        let mut mixer = Mixer::new(inbox, RATE, Clock::default());
        send.send(Order::Volume(1.0)).unwrap();
        // Let the volume come up first.
        mixer.fill(&mut vec![[0.0; 2]; 20_000]);
        for order in orders {
            send.send(order).unwrap();
        }
        let mut out = vec![[0.0; 2]; frames];
        assert!(mixer.fill(&mut out));
        out
    }

    fn sound(value: f32, count: usize) -> Arc<[f32]> {
        vec![value; count].into()
    }

    #[test]
    fn two_sounds_are_added_up() {
        let one = |v| Order::Play { samples: sound(v, 50), loud: 1.0, pitch: 1.0, side: 0.0 };
        let out = play(vec![one(0.2), one(0.1)], 100);
        assert!((out[10][0] - 0.3).abs() < 0.001, "{:?}", out[10]);
        assert!(out[80][0].abs() < 0.001, "and then it's over");
    }

    #[test]
    fn a_crowd_stays_below_the_limit() {
        let all = (0..40).map(|_| Order::Play { samples: sound(0.9, 400), loud: 1.0, pitch: 1.0, side: 0.0 }).collect();
        assert!(play(all, 500).iter().flatten().all(|v| v.abs() <= 1.0));
    }

    #[test]
    fn a_higher_sound_is_shorter_and_sides_differ() {
        let out = play(vec![Order::Play { samples: sound(0.4, 1000), loud: 1.0, pitch: 2.0, side: 1.0 }], 1000);
        assert!(out[400][1] > out[400][0] * 2.0);
        assert!(out[600][1].abs() < 0.001);
    }

    /// The old piece goes, the new one comes, and nothing jumps.
    #[test]
    fn one_piece_of_music_fades_into_the_next() {
        let (send, inbox) = channel();
        let mut mixer = Mixer::new(inbox, RATE, Clock::default());
        let bar = |deck, value| Order::Bar { deck, lively: false, at: 0, frames: vec![[value; 2]; 400_000].into() };
        for order in [Order::Volume(1.0), Order::Music(1.0), Order::Deck { deck: 1, heat: 0.0, far: 0.0 }, bar(1, 0.3)] {
            send.send(order).unwrap();
        }
        let mut out = vec![[0.0; 2]; 200_000];
        mixer.fill(&mut out);
        assert!((out[199_999][0] - 0.3).abs() < 0.01, "{:?}", out[199_999]);
        send.send(Order::Deck { deck: 2, heat: 0.0, far: 0.0 }).unwrap();
        send.send(bar(2, -0.2)).unwrap();
        let mut next = vec![[0.0; 2]; 200_000];
        mixer.fill(&mut next);
        assert!((next[199_999][0] + 0.2).abs() < 0.01, "{:?}", next[199_999]);
        assert_eq!(mixer.decks.len(), 1, "the old one is gone");
        out.extend(next);
        assert!(out.windows(2).all(|w| (w[0][0] - w[1][0]).abs() < 0.002), "somewhere it clicks");
    }

    #[test]
    fn a_door_keeps_the_high_notes_out() {
        // As loud as each other, but one is eleven times as high.
        let loudest = |pitch: f32, far: f32| {
            let (send, inbox) = channel();
            let mut mixer = Mixer::new(inbox, RATE, Clock::default());
            let frames: Vec<_> = (0..40_000).map(|i| [(i as f32 / RATE * pitch * 2.0 * std::f32::consts::PI).sin() * 0.3; 2]).collect();
            for order in [Order::Volume(1.0), Order::Music(1.0), Order::Deck { deck: 1, heat: 0.0, far }, Order::Bar { deck: 1, lively: false, at: 0, frames: frames.into() }] {
                send.send(order).unwrap();
            }
            let mut out = vec![[0.0; 2]; 40_000];
            mixer.fill(&mut out);
            out[36_000..39_000].iter().map(|v| v[0].abs()).fold(0.0, f32::max)
        };
        assert!(loudest(220.0, 1.0) > loudest(220.0, 0.0) * 0.9);
        assert!(loudest(2420.0, 1.0) < loudest(2420.0, 0.0) * 0.3);
    }

    #[test]
    fn it_notices_when_the_game_has_gone() {
        let (send, inbox) = channel();
        let mut mixer = Mixer::new(inbox, 48_000.0, Clock::default());
        drop(send);
        assert!(!mixer.fill(&mut [[0.0; 2]; 8]));
    }
}
