//! What a monster does while you write. It waits for you, and waiting is hard: it peeks at your code, it gets bored,
//! and at some point it falls asleep. Then you press a key.

use crate::moves::smooth;
use crate::shade::Gaze;
use crate::sound::Mood;
use std::f32::consts::PI;

/// Seconds without a key: when it yawns, and when it sleeps.
const YAWNS: f32 = 22.0;
const SLEEPS: f32 = 30.0;
/// It only snores a few times. Somebody is trying to think here.
const SNORES: usize = 3;

#[derive(Debug, Clone, Default)]
pub struct Company {
    /// How long you've been writing here, and how long since the last key.
    age: f32,
    still: f32,
    /// How many keys you've pressed.
    pub keys: usize,
    /// Seconds since you woke it up, and since your code was refused.
    woken: Option<f32>,
    giggles: Option<f32>,
}

/// How it stands there. Added to what it does anyway.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Posture {
    pub gaze: Option<Gaze>,
    pub tall: f32,
    pub wide: f32,
    pub lean: f32,
    /// Pixels above the ground.
    pub hop: f32,
    pub sleeps: bool,
}

const USUAL: Posture = Posture { gaze: None, tall: 1.0, wide: 1.0, lean: 0.0, hop: 0.0, sleeps: false };

/// What should be heard now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Heard {
    Says(Mood, f32),
    Snores,
}

impl Company {
    /// You've pressed a key. True if that woke it up.
    pub fn key(&mut self) -> bool {
        let wakes = self.still > SLEEPS + 2.0;
        if wakes {
            self.woken = Some(0.0);
        }
        self.still = 0.0;
        self.keys += 1;
        wakes
    }

    /// Your code doesn't compile. It finds that funny, but not in a mean way.
    pub fn refused(&mut self) {
        self.giggles = Some(0.0);
        self.still = 0.0;
    }

    pub fn tick(&mut self, dt: f32) -> Option<Heard> {
        let passes = |before: f32, at: f32| (before..before + dt).contains(&at);
        let heard = match () {
            _ if self.giggles.is_some_and(|t| passes(t, 0.35)) => Some(Heard::Says(Mood::Hello, 0.5)),
            _ if self.woken.is_some_and(|t| passes(t, 0.0)) => Some(Heard::Says(Mood::Ouch, 0.6)),
            _ if passes(self.still, YAWNS + 0.3) => Some(Heard::Says(Mood::Rest, 0.45)),
            _ if (0..SNORES).any(|i| passes(self.still, SLEEPS + 1.0 + i as f32 * 5.0)) => Some(Heard::Snores),
            _ => None,
        };
        self.age += dt;
        self.still += dt;
        self.woken = self.woken.map(|t| t + dt).filter(|t| *t < 1.0);
        self.giggles = self.giggles.map(|t| t + dt).filter(|t| *t < 1.7);
        heard
    }

    /// Since when it's been asleep, to know which `z` goes up.
    pub fn asleep(&self) -> Option<f32> {
        (self.still > SLEEPS).then_some(self.still - SLEEPS)
    }

    /// How long ago the last key was.
    pub fn still(&self) -> f32 {
        self.still
    }

    pub fn posture(&self) -> Posture {
        if let Some(t) = self.woken {
            // Up in the air, and then as if nothing had happened.
            let jumps = (t / 0.4).min(1.0);
            return Posture { gaze: Some(if t < 0.75 { Gaze::Ahead } else { Gaze::Up }), tall: 1.0 + (jumps * PI).sin() * 0.12, hop: (jumps * PI).sin() * 5.0, ..USUAL };
        }
        if let Some(t) = self.giggles.filter(|t| *t > 0.3) {
            let shakes = ((t - 0.3) * 17.0).sin();
            return Posture { gaze: Some(Gaze::Shut), hop: shakes.max(0.0) * 1.6, lean: shakes * 0.03, tall: 1.0 - shakes.min(0.0).abs() * 0.05, ..USUAL };
        }
        if let Some(t) = self.asleep() {
            let sinks = smooth((t / 1.5).min(1.0));
            let breath = (t * 1.5).sin() * 0.035;
            return Posture { gaze: Some(Gaze::Shut), tall: 1.0 - sinks * 0.12 + breath, wide: 1.0 + sinks * 0.06 - breath * 0.6, lean: sinks * 0.06, sleeps: t > 1.0, ..USUAL };
        }
        if (YAWNS..YAWNS + 1.8).contains(&self.still) {
            let big = ((self.still - YAWNS) / 1.8 * PI).sin();
            return Posture { gaze: Some(Gaze::Shut), tall: 1.0 + big * 0.12, wide: 1.0 - big * 0.05, ..USUAL };
        }
        if self.still > YAWNS - 9.0 {
            // It has seen everything here by now: the ceiling, you, the ceiling.
            return Posture { gaze: Some([Gaze::Up, Gaze::Left, Gaze::Right, Gaze::Up][(self.still * 0.7) as usize % 4]), ..USUAL };
        }
        // Your code is over there, on the right. It's not peeking. It just happens to look that way.
        let round = self.age % 9.0;
        if self.keys > 3 && self.still < 6.0 && (3.0..5.2).contains(&round) {
            let peeks = (((round - 3.0) / 2.2) * PI).sin();
            return Posture { gaze: Some(Gaze::Right), lean: peeks.powf(0.5) * 0.09, ..USUAL };
        }
        USUAL
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn waits(company: &mut Company, seconds: f32) -> Vec<Heard> {
        (0..(seconds / 0.05) as usize).filter_map(|_| company.tick(0.05)).collect()
    }

    #[test]
    fn it_falls_asleep_and_you_wake_it_up() {
        let mut company = Company::default();
        assert!(!company.key(), "it's awake");
        assert_eq!(waits(&mut company, 20.0), []);
        assert!(company.asleep().is_none());
        let heard = waits(&mut company, 60.0);
        assert_eq!(heard.len(), 1 + SNORES, "one yawn, a few snores, and then it's quiet: {heard:?}");
        assert!(company.asleep().is_some() && company.posture().sleeps);
        assert!(company.key(), "now it wakes up");
        assert!(company.asleep().is_none());
        assert_eq!(waits(&mut company, 5.0).len(), 1);
        assert!(!company.posture().sleeps);
    }

    #[test]
    fn it_peeks_only_while_you_write() {
        let mut company = Company::default();
        let mut peeks = 0;
        for i in 0..400 {
            if i % 10 == 0 {
                company.key();
            }
            company.tick(0.05);
            peeks += (company.posture().gaze == Some(Gaze::Right)) as usize;
        }
        assert!((40..200).contains(&peeks), "{peeks}");
    }
}
