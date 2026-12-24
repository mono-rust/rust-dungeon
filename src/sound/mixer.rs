//! Puts all sounds that play at the same moment into one stream of numbers.
//!
//! That's easier than it sounds. Two sounds at once are the two numbers added up. The rest of this
//! file is: how loud, how far to the left or right, and the echo of a dungeon.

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
    /// Seconds since something played.
    quiet: f32,
}

/// More than this at once is only noise.
const MOST: usize = 24;

impl Mixer {
    pub fn new(inbox: Receiver<Order>, rate: f32) -> Self {
        Self { inbox, tracks: Vec::new(), volume: 0.0, wanted: 0.0, rate, cave: Cave::new(rate), quiet: 0.0 }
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
            *frame = [soft(left + echo.0), soft(right + echo.1)].map(|v| v * self.volume);
        }
        self.tracks.retain(|t| (t.at as usize) < t.samples.len());
        if self.tracks.is_empty() {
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
        let mut mixer = Mixer::new(inbox, RATE);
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

    #[test]
    fn it_notices_when_the_game_has_gone() {
        let (send, inbox) = channel();
        let mut mixer = Mixer::new(inbox, 48_000.0);
        drop(send);
        assert!(!mixer.fill(&mut [[0.0; 2]; 8]));
    }
}
