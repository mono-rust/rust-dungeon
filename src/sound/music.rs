//! Keeps the music going: asks the composer for the next bar in time, and lets one piece fade into
//! another when you walk on.
//!
//! Writing and playing one bar takes a few hundredths of a second. That's far too long for the thread that
//! feeds the speaker, so another one does it, about a bar ahead of time.

use super::mixer::Order;
use super::song::{Song, Tune};
use super::synth::RATE;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

/// What should be in the air right now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Air {
    pub tune: Tune,
    /// How lively it is, from 0.0 to 1.0: the drums of a fight, the spoons of a cook.
    pub heat: f32,
    /// How far away it sounds, from 0.0 to 1.0. When you can hardly stand, everything is behind a door.
    pub far: f32,
}

impl Tune {
    pub fn calm(self) -> Air {
        Air { tune: self, heat: 0.0, far: 0.0 }
    }

    pub fn lively(self) -> Air {
        Air { tune: self, heat: 1.0, far: 0.0 }
    }
}

/// How far the music has got, told by the mixer: which deck, and how many numbers of it have been
/// played. Two threads look at it, so it has to be a number that nobody can see half written.
#[derive(Clone, Default)]
pub struct Clock(Arc<AtomicU64>);

const FRAMES: u32 = 40;

impl Clock {
    pub fn set(&self, deck: u32, frames: u64) {
        self.0.store((deck as u64) << FRAMES | frames & ((1 << FRAMES) - 1), Ordering::Relaxed);
    }

    /// Seconds of this deck that have been played. None if another one is on.
    fn seconds(&self, deck: u32) -> Option<f32> {
        let both = self.0.load(Ordering::Relaxed);
        ((both >> FRAMES) as u32 == deck).then_some((both & ((1 << FRAMES) - 1)) as f32 / RATE)
    }
}

/// How much is ready before it's needed, in seconds.
const AHEAD: f32 = 1.5;

/// One piece that's being played.
struct Deck {
    number: u32,
    song: Song,
    tune: Tune,
    heat: f32,
    far: f32,
    /// The bar that comes next, and where this deck started.
    next: usize,
    first: usize,
}

pub struct Composer {
    deck: Option<Deck>,
    count: u32,
    clock: Clock,
    /// Where each piece was when it stopped, so that it goes on there.
    pages: HashMap<Tune, usize>,
}

impl Composer {
    pub fn new(clock: Clock) -> Self {
        Self { deck: None, count: 0, clock, pages: HashMap::new() }
    }

    /// Something else should be in the air. Gives back what to tell the mixer.
    pub fn change(&mut self, air: Option<Air>) -> Vec<Order> {
        if let (Some(deck), Some(air)) = (&mut self.deck, air)
            && deck.tune == air.tune
        {
            if (deck.heat, deck.far) == (air.heat, air.far) {
                return Vec::new();
            }
            (deck.heat, deck.far) = (air.heat, air.far);
            return vec![Order::Deck { deck: deck.number, heat: air.heat, far: air.far }];
        }
        if let Some(old) = self.deck.take() {
            // It goes on at the start of the phrase, four bars at a time.
            let played = self.clock.seconds(old.number).unwrap_or(0.0) / old.song.long();
            self.pages.insert(old.tune, (old.first + played as usize) / 4 * 4);
        }
        // The number goes up even if it's quiet from now on, so that the old deck fades.
        self.count += 1;
        let Some(air) = air else { return vec![Order::Deck { deck: self.count, heat: 0.0, far: 0.0 }] };
        let first = self.pages.get(&air.tune).copied().unwrap_or(0);
        self.deck = Some(Deck { number: self.count, song: Song::new(air.tune), tune: air.tune, heat: air.heat, far: air.far, next: first, first });
        let mut orders = vec![Order::Deck { deck: self.count, heat: air.heat, far: air.far }];
        orders.extend(self.bar());
        orders
    }

    /// The next bar, if it's needed soon.
    pub fn go_on(&mut self) -> Vec<Order> {
        let Some(deck) = &self.deck else { return Vec::new() };
        let Some(now) = self.clock.seconds(deck.number) else { return Vec::new() };
        let starts = (deck.next - deck.first) as f32 * deck.song.long();
        if starts - now > AHEAD { Vec::new() } else { self.bar() }
    }

    fn bar(&mut self) -> Vec<Order> {
        let Some(deck) = &mut self.deck else { return Vec::new() };
        let at = ((deck.next - deck.first) as f64 * deck.song.long() as f64 * RATE as f64) as u64;
        let parts = deck.song.play(deck.next);
        deck.next += 1;
        let number = deck.number;
        parts.into_iter().enumerate().filter_map(|(i, frames)| Some(Order::Bar { deck: number, lively: i == 1, at, frames: frames?.into() })).collect()
    }
}

/// The thread of the composer. It ends when the game does.
pub fn compose(wishes: Receiver<Option<Air>>, orders: Sender<Order>, clock: Clock) {
    let mut composer = Composer::new(clock);
    loop {
        // Without music there's nothing to do until somebody wants some.
        let wish = if composer.deck.is_some() { wishes.recv_timeout(Duration::from_millis(80)) } else { wishes.recv().map_err(|_| RecvTimeoutError::Disconnected) };
        let mut out = Vec::new();
        match wish {
            // If you've run through three rooms, only the last one counts.
            Ok(air) => out = composer.change(wishes.try_iter().last().unwrap_or(air)),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        out.extend(composer.go_on());
        for order in out {
            if orders.send(order).is_err() {
                return;
            }
        }
    }
}
