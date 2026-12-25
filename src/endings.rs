//! How a monster gives up. Nobody dies down here: a slime melts, a phone falls over, a ghost whizzes away like a balloon
//! that somebody let go of, and Nope waves a white flag and leaves.
//!
//! An ending is only a way to move for a second. `going` says where the picture is at each moment, just like `waiting` and
//! `attacking` in `moves.rs`, and `stage.rs` draws it.

use crate::moves::{Pose, number, smooth};
use crate::sound::{Noise, Play};
use std::f32::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    /// Falls to pieces.
    Crumbles,
    /// Gets rounder and rounder, and then: pop.
    Pops,
    /// Ends as a puddle.
    Melts,
    /// Falls over backwards, stiff as a board.
    Topples,
    /// Lets out all of its air, and that's quite a lot.
    Flies,
    /// Turns like a coin on a table, faster and faster.
    Spins,
    /// Folds itself, once and once more, and sails away.
    Folds,
    /// Has had enough. White flag, a small bow, and off it goes.
    Flag,
    /// Only for those with wheels: a whistle, a lot of steam, and it leaves. Not on time, of course.
    Departs,
    /// It has been late for so long that it's tired. It sinks into a heap of pillows, and there it stays.
    Rests,
}

pub const ALL: [Ending; 8] =
    [Ending::Crumbles, Ending::Pops, Ending::Melts, Ending::Topples, Ending::Flies, Ending::Spins, Ending::Folds, Ending::Flag];

/// The fight after which the train that's always late has had enough. In the one before, it still leaves.
pub const TIRED: &str = "delay";

/// Who ends how. If somebody isn't here, their name decides, and it's always the same.
fn own_ending(name: &str) -> Option<Ending> {
    Some(match name {
        "anvil" | "piggy-bank" | "egg" | "mole" | "structopus" | "semicolossus" | "drawers" => Ending::Crumbles,
        "popcorn" | "puffer" | "hiccup" | "gulp" | "blob" | "corker" | "overspill" | "dough" | "soap" | "crumb" | "dumplings" | "peas" | "popper" | "last-light" | "pincushion" | "vending-machine" | "loudspeaker" => Ending::Pops,
        "ink" | "slime" | "soup" | "leech" | "mould" | "fuzz" | "toad" | "upside-cake" | "onion" | "worm" | "melting-cone" | "dye-vat" => Ending::Melts,
        "knight" | "sergeant" | "straw-knight" | "telephone" | "fridge" | "suitcase" | "padlock" | "alarm-clock" | "minibar" | "lift" | "toaster" | "kettle" | "maybe"
        | "gatekeeper" | "walkie" | "bucket" | "timer" | "room-service" | "horse" | "coat" | "spotlight" | "trapdoor" | "sieve" | "stamp" | "ham" | "drumroll" | "beetle" | "jukebox" | "moving-box" | "echo-shell" | "loom" | "speaking-tube" | "thimble" | "scissors" | "ticket-machine" | "sleepyhead" | "signal" | "signal-green" | "dozer" => {
            Ending::Topples
        }
        "boo" | "shade" | "bat" | "hush" | "bathrobe" | "moody" | "accent" | "pillow" | "early-bird" | "swan" | "goose" | "mitt" | "odd-sock" | "umbrella-crowd" | "left-glove" | "mitten" | "sleepy-owl" | "cap" | "three-pigeons" => Ending::Flies,
        "star" | "mirror" | "other-one" | "same-same" | "faces" | "susan" | "wobble" | "juggler" | "nil" | "almost" | "revolving-door" | "teacup" | "empty-bowl" | "yo-yo" | "dolly" | "snow-globe" | "bobbin" | "button" | "yarn-ball" | "tangle" | "doorbell" | "carousel" | "hourglass" | "spools" => Ending::Spins,
        "parcel" | "junk-mail" | "flipbook" | "guest-book" | "cookbook" | "towel" | "doormat" | "do-not-disturb" | "scribe" | "carbon" | "quickchange" | "zipper" | "departure-board" | "paper-ticket" => Ending::Folds,
        "delay" | "night-bus" => Ending::Departs,
        _ if name.starts_with("nope") => Ending::Flag,
        "concierge" | "mineotaur" | "hound" | "imp" | "rat" | "bellhop" | "critic" | "regular" | "extra" | "hoarder" | "heckler" | "ram" | "dragon" | "clerk" | "caterpillar" | "roller-skate" | "sheep" | "errand-mouse" | "deadlock" | "twin-porters" => Ending::Flag,
        _ => return None,
    })
}

pub fn ending(name: &str) -> Ending {
    own_ending(name).unwrap_or([Ending::Flag, Ending::Topples, Ending::Pops, Ending::Spins][number(name) as usize / 5 % 4])
}

/// How many seconds it takes.
pub fn seconds(ending: Ending) -> f32 {
    match ending {
        Ending::Crumbles => 0.53,
        Ending::Pops => 0.6,
        Ending::Topples | Ending::Melts | Ending::Spins => 0.85,
        Ending::Flies | Ending::Folds => 0.95,
        Ending::Flag => 1.3,
        Ending::Departs => 2.1,
        Ending::Rests => 2.2,
    }
}

/// The part of the way at which something hits the ground, or bursts.
pub fn bang(ending: Ending) -> Option<f32> {
    match ending {
        Ending::Crumbles => Some(0.0),
        Ending::Pops => Some(0.62),
        Ending::Topples => Some(0.42),
        Ending::Spins => Some(0.86),
        Ending::Melts | Ending::Flies | Ending::Folds | Ending::Flag | Ending::Departs | Ending::Rests => None,
    }
}

/// Where it is, and how much of it has crumbled away. `t` goes from 0.0 to 1.0.
pub fn going(ending: Ending, t: f32) -> (Pose, f32) {
    let still = Pose::STILL;
    let part = |from: f32, to: f32| ((t - from) / (to - from)).clamp(0.0, 1.0);
    match ending {
        Ending::Crumbles => (still, t),
        Ending::Pops => {
            // In three breaths. The last one is too much.
            let breaths = (part(0.0, 0.6) * 3.0).floor() / 3.0 + (part(0.0, 0.6) * 3.0).fract().powf(0.4) / 3.0;
            let size = 1.0 + breaths * 0.34;
            (Pose { wide: size * (1.0 + breaths * 0.12), tall: size, lift: breaths * 1.5, ..still }, if t >= 0.62 { 1.0 } else { 0.0 })
        }
        Ending::Melts => {
            let down = smooth(part(0.0, 0.7));
            (Pose { tall: 1.0 - down * 0.88, wide: 1.0 + down * 0.65, ..still }, part(0.72, 1.0) * 0.9)
        }
        Ending::Topples => {
            // It waits for a moment, as if it could still be saved.
            let falls = part(0.08, 0.42).powi(2);
            let bounce = (part(0.42, 0.62) * PI).sin() * 0.12;
            (Pose { turn: (falls - bounce) * PI / 2.0, lift: bounce * 6.0, ..still }, part(0.66, 1.0))
        }
        Ending::Flies => {
            let up = t * t;
            let round = t * PI * 5.0;
            (Pose { lift: up * 46.0, way: -round.sin() * 0.16 * part(0.0, 0.3), lean: round.cos() * 0.35 * part(0.0, 0.2), wide: 1.0 - t * 0.45, tall: 1.0 - t * 0.35, ..still }, 0.0)
        }
        Ending::Spins => {
            let round = (t * t * 5.0 + t * 1.5) * PI;
            (Pose { wide: round.cos().abs().max(0.1), lift: part(0.0, 0.8) * 5.0, ..still }, if t >= 0.86 { 1.0 } else { 0.0 })
        }
        Ending::Folds => {
            let (once, twice) = (smooth(part(0.02, 0.24)), smooth(part(0.28, 0.48)));
            let sails = part(0.52, 1.0);
            let pose = Pose { tall: 1.0 - once * 0.5, wide: 1.0 - twice * 0.5, lift: (sails * PI * 0.62).sin() * 15.0, way: -sails * sails * 1.4, lean: sails * 0.5, ..still };
            (pose, 0.0)
        }
        Ending::Departs => {
            // First it trembles, then it nods with every stroke, and each stroke is a bit quicker than the last.
            let rolls = part(0.26, 1.0);
            let stroke = (rolls.powf(1.4) * PI * 9.0).sin();
            let shiver = (t * 190.0).sin() * 0.02 * part(0.0, 0.05) * (1.0 - part(0.2, 0.3));
            (Pose { tall: 1.0 + stroke * 0.035 + shiver, wide: 1.0 - stroke * 0.03, way: -rolls * rolls * 2.6, lean: -0.08 * (rolls * PI).sin(), ..still }, 0.0)
        }
        Ending::Rests => {
            // The pillows come first. Then it leans back, sinks in, and rises again a little.
            let (sinks, again) = (smooth(part(0.3, 0.62)), (part(0.62, 0.82) * PI).sin() * 0.05);
            (Pose { turn: 0.36 * sinks - again, lift: 2.0 * sinks, ..still }, 0.0)
        }
        Ending::Flag => {
            let bow = (part(0.3, 0.5) * PI).sin();
            let runs = part(0.52, 1.0);
            let step = (runs * PI * 5.0).sin().abs() * if runs > 0.0 { 1.8 } else { 0.0 };
            (Pose { tall: 1.0 - bow * 0.2, lean: -bow * 0.12 + runs.min(0.2), way: -runs * runs * 2.2, lift: step, ..still }, 0.0)
        }
    }
}

/// What you hear, and how many seconds after it was hit.
pub fn noises(ending: Ending) -> Vec<(f32, Play)> {
    let at = |part: f32| part * seconds(ending);
    match ending {
        Ending::Crumbles => vec![(0.0, Noise::Crumble.into())],
        Ending::Pops => vec![(0.0, Noise::Squeak.loud(0.6).pitch(0.7)), (at(0.62), Noise::Pop.loud(1.3))],
        Ending::Melts => vec![(0.0, Noise::Bubbles.loud(1.0).pitch(0.7)), (at(0.6), Noise::Bubbles.loud(0.5).pitch(0.5))],
        Ending::Topples => vec![(0.02, Noise::Creak.loud(0.7).pitch(1.3)), (at(0.42), Noise::Land.loud(1.3).pitch(0.7)), (at(0.42), Noise::Clang.loud(0.35).pitch(0.6))],
        Ending::Flies => vec![(0.0, Noise::Whistle.loud(1.0).pitch(1.5)), (at(0.3), Noise::Flutter.loud(0.8))],
        Ending::Spins => vec![(0.0, Noise::Spin.loud(0.8).pitch(1.3)), (at(0.45), Noise::Spin.loud(0.7).pitch(1.8)), (at(0.86), Noise::Shard.loud(0.7))],
        Ending::Folds => vec![(0.02, Noise::Paper.loud(1.2)), (at(0.3), Noise::Page.loud(1.2)), (at(0.55), Noise::Flutter.loud(0.6))],
        Ending::Departs => vec![(0.0, Noise::Toot.loud(1.1)), (at(0.24), Noise::Steam.loud(0.9)), (at(0.3), Noise::Chug.loud(1.1).pitch(0.8)), (at(0.62), Noise::Chug.loud(0.8).pitch(1.15)), (at(0.86), Noise::Chug.loud(0.4).pitch(1.4))],
        Ending::Rests => vec![(0.0, Noise::Chug.loud(0.9).pitch(0.6)), (0.1, Noise::Flutter.loud(0.6)), (0.3, Noise::Land.loud(0.5).pitch(1.4)), (0.45, Noise::Land.loud(0.5).pitch(1.2)), (0.6, Noise::Land.loud(0.5).pitch(1.5)), (at(0.6), Noise::Land.loud(1.0).pitch(0.6)), (at(0.64), Noise::Steam.loud(0.8).pitch(0.8)), (at(0.97), Noise::Snore.loud(0.8).pitch(0.6))],
        Ending::Flag => vec![(0.0, Noise::Flutter.loud(0.8)), (at(0.55), Noise::Step(0).into()), (at(0.68), Noise::Step(1).into()), (at(0.8), Noise::Step(2).loud(0.7)), (at(0.92), Noise::Step(0).loud(0.4))],
    }
}

/// A white flag, and how it flies. Dots from the point where the stick is held.
pub fn flag(clock: f32) -> impl Iterator<Item = (i32, i32, bool)> {
    let stick = (0..11).map(|y| (0, -y, false));
    let cloth = (0..5).flat_map(move |y| {
        (1..8).map(move |x| {
            let wave = ((clock * 9.0 - x as f32 * 0.8).sin() * 0.9).round() as i32;
            (x, y - 10 + if x > 2 { wave } else { 0 }, true)
        })
    });
    stick.chain(cloth)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Game;
    use crate::rng::Rng;

    #[test]
    fn every_ending_is_used_and_most_monsters_have_one_that_suits_them() {
        let game = Game::new(None, Rng::new(1)).unwrap();
        let names: Vec<&str> = game.floors.iter().flat_map(|f| &f.fights).map(|f| f.sprite.as_str()).collect();
        for one in ALL {
            let count = names.iter().filter(|n| ending(n) == one).count();
            assert!(count >= 4, "{one:?} is only for {count}");
        }
        let chosen = names.iter().filter(|n| own_ending(n).is_some()).count();
        assert!(chosen * 4 > names.len() * 3, "only {chosen} of {}", names.len());
    }

    /// Nobody may still stand there when it's over, and nobody jumps at the start.
    #[test]
    fn everybody_starts_where_they_are_and_is_gone_at_the_end() {
        for one in ALL {
            let (first, crumbled) = going(one, 0.0);
            assert!(first.way.abs() < 0.01 && first.lift.abs() < 0.01 && first.turn.abs() < 0.01 && crumbled == 0.0, "{one:?} jumps: {first:?}");
            assert!((first.tall - 1.0).abs() < 0.02 && (first.wide - 1.0).abs() < 0.02, "{one:?} jumps: {first:?}");
            let (last, crumbled) = going(one, 0.999);
            assert!(crumbled > 0.85 || last.lift > 40.0 || last.way < -1.3, "{one:?} is still there: {last:?}");
            assert!((0.5..1.4).contains(&seconds(one)));
            assert!(noises(one).iter().all(|(at, _)| *at < seconds(one)));
        }
    }

    #[test]
    fn in_the_end_it_stays() {
        let game = Game::new(None, Rng::new(1)).unwrap();
        let fight = game.floors.last().unwrap().fights.iter().find(|f| f.id == TIRED).expect("the last boss has another name now");
        assert_eq!(ending(&fight.sprite), Ending::Departs);
        let (last, crumbled) = going(Ending::Rests, 1.0);
        assert!(crumbled == 0.0 && last.way == 0.0 && last.turn > 0.2, "{last:?}");
    }

    #[test]
    fn a_train_leaves_and_does_not_come_back() {
        let way = |t| going(Ending::Departs, t).0.way;
        assert_eq!(way(0.2), 0.0, "it whistles before it goes");
        assert!((3..=10).all(|t| way(t as f32 / 10.0) < way(t as f32 / 10.0 - 0.05)));
        assert!(way(1.0) < -2.0);
    }
}
