//! How monsters move: while they wait, and when they come at you.
//!
//! No monster has more than one picture. Everything they do is that one picture, stretched, leaned
//! over, turned and carried through the air. Which monster moves in which way follows from its name,
//! so a new one has its own habits from the start.

use std::f32::consts::PI;

/// Seconds from the first twitch until it hits you, and until it's back home.
pub const LANDS: f32 = 0.40;
pub const OVER: f32 = 0.78;

/// Where a monster is and what shape it's in. All zero, with `wide` and `tall` at 1.0, is standing
/// still at home.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    /// 0.0 is home, 1.0 is right in front of you.
    pub way: f32,
    /// Pixels above the ground.
    pub lift: f32,
    pub wide: f32,
    pub tall: f32,
    /// Leaning over: below zero is towards you.
    pub lean: f32,
    /// Turned all the way round, in radians. Zero is upright.
    pub turn: f32,
}

impl Pose {
    pub const STILL: Pose = Pose { way: 0.0, lift: 0.0, wide: 1.0, tall: 1.0, lean: 0.0, turn: 0.0 };
}

/// What it does while it waits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Habit {
    Breathe,
    /// Small hops, with a rest in between.
    Hop,
    /// From one side to the other, as if there were music.
    Sway,
    /// Hangs in the air.
    Float,
}

/// How it attacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// Crouches, and jumps at you.
    Leap,
    /// Runs into you, head first.
    Charge,
    /// Comes rolling, like a ball.
    Roll,
    /// Jumps high up and lands on you.
    Stomp,
    /// Stays where it is and spits.
    Spit,
    /// Fire, and a lot of it.
    Breathe,
    /// It wanted to breathe fire. Only a little cloud comes out.
    Puff,
}

/// When it reaches you, in seconds.
pub fn lands(style: Style) -> f32 {
    if style == Style::Breathe { 0.52 } else { LANDS }
}

/// When it's over.
pub fn over(style: Style) -> f32 {
    match style {
        Style::Breathe => 1.15,
        Style::Puff => 0.9,
        _ => OVER,
    }
}

/// Those that would look wrong with their feet on the ground.
const FLYING: [&str; 6] = ["bat", "boo", "shade", "moody", "hush", "bathrobe"];
/// Those that are too heavy, or too full, to go head over heels.
const NEVER_ROLL: [&str; 36] =
    ["ticket-machine", "vending-machine", "departure-board", "carousel", "twin-porters", "cap", "dragon", "jukebox", "umbrella-crowd", "caterpillar", "melting-cone", "clerk", "last-light", "concierge", "lift", "minibar", "room-service", "bathrobe", "slippers", "regular", "coat", "choir", "extra", "psst", "soup", "teacup", "susan", "maybe", "maybe-shut", "dumplings", "peas", "kettle", "dangler", "upside-cake", "empty-bowl", "suitcase"];

/// For some there's only one right way to stand about.
const OWN_WAY: [(&str, Habit); 50] = [
    ("dolly", Habit::Sway),
    ("yo-yo", Habit::Hop),
    ("left-glove", Habit::Sway),
    ("umbrella-crowd", Habit::Sway),
    ("caterpillar", Habit::Hop),
    ("jukebox", Habit::Sway),
    ("snow-globe", Habit::Breathe),
    ("dragon", Habit::Breathe),
    ("popcorn", Habit::Hop),
    ("horse", Habit::Hop),
    ("drumroll", Habit::Hop),
    ("psst", Habit::Hop),
    ("swan", Habit::Sway),
    ("choir", Habit::Sway),
    ("faces", Habit::Sway),
    ("extra", Habit::Sway),
    // Three of them, one on top of the other. It's a miracle that they stand at all.
    ("coat", Habit::Sway),
    // He'd be proud if they stood still, the suitcases on his head.
    ("bellhop", Habit::Sway),
    ("alarm-clock", Habit::Hop),
    ("slippers", Habit::Hop),
    ("nope-dog", Habit::Hop),
    ("early-bird", Habit::Hop),
    // And nobody else in the hotel is in a hurry.
    ("do-not-disturb", Habit::Breathe),
    ("regular", Habit::Breathe),
    ("pillow", Habit::Breathe),
    ("lift", Habit::Breathe),
    ("concierge", Habit::Breathe),
    ("loom", Habit::Sway),
    ("spools", Habit::Hop),
    ("errand-mouse", Habit::Hop),
    ("speaking-tube", Habit::Breathe),
    ("sheep", Habit::Breathe),
    ("dye-vat", Habit::Breathe),
    ("sleepy-owl", Habit::Breathe),
    // One of them wants to go left, and the other one right.
    ("deadlock", Habit::Sway),
    // On a station at night, nobody hops about. Apart from those who are always late.
    ("ticket-machine", Habit::Breathe),
    ("sleepyhead", Habit::Breathe),
    ("twin-porters", Habit::Sway),
    ("night-bus", Habit::Hop),
    ("doorbell", Habit::Hop),
    ("cap", Habit::Hop),
    ("carousel", Habit::Breathe),
    ("departure-board", Habit::Breathe),
    ("three-pigeons", Habit::Hop),
    ("vending-machine", Habit::Sway),
    ("signal", Habit::Breathe),
    ("signal-green", Habit::Breathe),
    ("dozer", Habit::Breathe),
    ("hourglass", Habit::Sway),
    ("delay", Habit::Breathe),
];

/// A number that belongs to a name.
pub(crate) fn number(name: &str) -> u32 {
    let n = name.bytes().fold(17_u32, |n, b| n.wrapping_mul(31).wrapping_add(b as u32));
    n ^ (n >> 9)
}

pub fn habit(name: &str) -> Habit {
    if FLYING.contains(&name) {
        return Habit::Float;
    }
    if let Some((_, own)) = OWN_WAY.iter().find(|(who, _)| *who == name) {
        return *own;
    }
    [Habit::Breathe, Habit::Hop, Habit::Sway][number(name) as usize % 3]
}

/// Its next attack. Everybody has two, and takes turns.
pub fn style(name: &str, wide: f32, count: usize) -> Style {
    let n = number(name) as usize;
    // Big ones don't roll about, they come down on you.
    let first = if wide > 18.0 { [Style::Stomp, Style::Leap, Style::Charge][n % 3] } else { [Style::Leap, Style::Charge, Style::Stomp][n % 3] };
    let second = match [Style::Roll, Style::Spit][n / 3 % 2] {
        Style::Roll if wide > 18.0 || NEVER_ROLL.contains(&name) => Style::Spit,
        other => other,
    };
    if count.is_multiple_of(2) { first } else { second }
}

/// How it waits. `clock` is the time, a bit different for each one, so they don't move in step.
pub fn waiting(habit: Habit, clock: f32) -> Pose {
    let still = Pose::STILL;
    match habit {
        Habit::Breathe => {
            let breath = (clock * 2.6).sin();
            Pose { tall: 1.0 + breath * 0.035, wide: 1.0 - breath * 0.02, ..still }
        }
        Habit::Hop => {
            // One hop takes a third of the time. Then it squats, and thinks about the next one.
            let t = (clock * 0.62).fract();
            if t < 0.3 {
                let up = (t / 0.3 * PI).sin();
                let still_low = (1.0 - t / 0.06).max(0.0);
                Pose { lift: up * 1.6, tall: 1.0 + up * 0.06 - still_low * 0.09, wide: 1.0 - up * 0.04 + still_low * 0.07, ..still }
            } else {
                let since = (t - 0.3) / 0.17;
                let landed = if since < 0.25 { since * 4.0 } else { (1.0 - (since - 0.25) / 0.75).max(0.0) };
                let squat = landed + ((t - 0.88) / 0.12).max(0.0);
                Pose { tall: 1.0 - squat * 0.09, wide: 1.0 + squat * 0.07, ..still }
            }
        }
        Habit::Sway => {
            let side = (clock * 2.1).sin();
            Pose { lean: side * 0.07, tall: 1.0 - side.abs() * 0.025, ..still }
        }
        Habit::Float => Pose { lift: 2.0 + (clock * 2.0).sin() * 1.1, lean: (clock * 1.3).sin() * 0.05, ..still },
    }
}

/// Where it is `t` seconds into its attack. It hits at `LANDS`, whatever it does.
pub fn attacking(style: Style, t: f32) -> Pose {
    let still = Pose::STILL;
    let ready = smooth(t / 0.2);
    let going = ((t - 0.2) / (LANDS - 0.2)).clamp(0.0, 1.0);
    // It stays with you for a moment, so that you can see who it was.
    let back = smooth((t - LANDS - 0.08) / (OVER - LANDS - 0.08));
    let hop_home = Pose { way: 1.0 - back, lift: (back * PI).sin() * 2.0, ..still };
    match style {
        Style::Leap => match t {
            t if t < 0.2 => Pose { tall: 1.0 - 0.18 * ready, wide: 1.0 + 0.12 * ready, lean: 0.12 * ready, ..still },
            t if t < LANDS => Pose { way: going * going, lift: (going * PI).sin() * 5.0, tall: 1.12, wide: 0.94, lean: -0.25, ..still },
            _ => hop_home,
        },
        Style::Charge => match t {
            // Two steps back, and then all of it at once.
            t if t < 0.2 => Pose { way: -0.14 * ready, lean: 0.2 * ready, ..still },
            t if t < LANDS => Pose { way: -0.14 + 1.14 * going * going, lift: (going * 3.0 * PI).sin().abs() * 0.8, tall: 0.94, wide: 1.1, lean: -0.32, ..still },
            _ => Pose { lean: 0.12 * (1.0 - back), ..hop_home },
        },
        Style::Roll => match t {
            t if t < 0.2 => Pose { tall: 1.0 - 0.12 * ready, wide: 1.0 - 0.06 * ready, lean: 0.1 * ready, ..still },
            t if t < LANDS => Pose { way: going, lift: 0.6, turn: -going * 2.0 * PI, ..still },
            _ => hop_home,
        },
        Style::Stomp => match t {
            t if t < 0.14 => Pose { tall: 1.0 - 0.22 * smooth(t / 0.14), wide: 1.0 + 0.16 * smooth(t / 0.14), ..still },
            t if t < LANDS => {
                // Up quickly, a moment at the top, and down like a stone.
                let p = (t - 0.14) / (LANDS - 0.14);
                let high = 1.0 - (2.0 * p.powf(0.75) - 1.0).powi(2);
                Pose { way: smooth(p), lift: high * 9.0, tall: 1.08, wide: 0.96, ..still }
            }
            t => {
                let flat = (1.0 - (t - LANDS) / 0.16).max(0.0);
                Pose { tall: 1.0 - 0.26 * flat, wide: 1.0 + 0.2 * flat, ..hop_home }
            }
        },
        Style::Breathe | Style::Puff => {
            // It leans back as far as it can, and then it leans on you.
            let end = over(style);
            let ready = smooth(t / 0.24);
            let out = smooth((t - 0.24) / 0.12);
            let rest = smooth((t - end + 0.3) / 0.3);
            let shakes = if style == Style::Breathe { (t * 60.0).sin() * 0.012 * out * (1.0 - rest) } else { 0.0 };
            Pose { tall: 1.0 + (0.07 * ready - 0.11 * out) * (1.0 - rest), wide: 1.0 + 0.05 * ready * (1.0 - rest), lean: (0.13 * ready - 0.27 * out) * (1.0 - rest) + shakes, ..still }
        }
        Style::Spit => match t {
            // Takes a deep breath, and out it comes.
            t if t < 0.2 => Pose { tall: 1.0 + 0.08 * ready, wide: 1.0 + 0.14 * ready, lean: 0.14 * ready, ..still },
            t => {
                let push = (1.0 - (t - 0.2) / 0.3).max(0.0);
                Pose { way: 0.08 * push, tall: 1.0 - 0.1 * push, wide: 1.0 + 0.04 * push, lean: -0.24 * push, ..still }
            }
        },
    }
}

/// From 0 to 1, slow at both ends.
pub fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Style; 7] = [Style::Leap, Style::Charge, Style::Roll, Style::Stomp, Style::Spit, Style::Breathe, Style::Puff];

    #[test]
    fn whoever_attacks_is_there_when_it_lands_and_home_when_its_over() {
        for style in ALL {
            let there = attacking(style, LANDS - 0.001);
            assert!(matches!(style, Style::Spit | Style::Breathe | Style::Puff) || (there.way > 0.95 && there.lift < 1.0), "{style:?}: {there:?}");
            let home = attacking(style, over(style));
            assert!(home.lean.abs() < 0.03, "{style:?}: {home:?}");
            assert!(home.way.abs() < 0.01 && home.lift.abs() < 0.01 && home.turn == 0.0, "{style:?}: {home:?}");
        }
    }

    /// Nothing may jump from one place to another between two pictures.
    #[test]
    fn every_movement_is_one_movement() {
        for style in ALL {
            for i in 0..(over(style) * 200.0) as usize {
                let (a, b) = (attacking(style, i as f32 / 200.0), attacking(style, (i + 1) as f32 / 200.0));
                assert!((a.way - b.way).abs() < 0.2 && (a.lift - b.lift).abs() < 2.0, "{style:?} at {}: {a:?} {b:?}", i as f32 / 200.0);
            }
        }
        for habit in [Habit::Breathe, Habit::Hop, Habit::Sway, Habit::Float] {
            for i in 0..1000 {
                let (a, b) = (waiting(habit, i as f32 / 60.0), waiting(habit, (i + 1) as f32 / 60.0));
                assert!((a.lift - b.lift).abs() < 0.4 && (a.tall - b.tall).abs() < 0.05, "{habit:?} at {i}");
            }
        }
    }

    #[test]
    fn a_pot_of_soup_never_rolls() {
        for count in 0..4 {
            assert_ne!(style("soup", 28.0, count), Style::Roll);
            assert_ne!(style("teacup", 16.0, count), Style::Roll);
        }
    }
}
