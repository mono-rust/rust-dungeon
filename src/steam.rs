//! Whatever a train brings along: clouds from its chimney, steam at its wheels, sparks from its brakes, and the wind that lifts
//! old tickets off the ground. For the boss of floor ten when it comes in, and for the night train at the very end.
//!
//! Like everything in a film, it's worked out from the time alone. Each cloud knows when it was made.

use crate::pixels::Rgb;
use crate::scene::Scene;
use std::f32::consts::PI;

/// A number from 0 to 1 that looks random, and is always the same for number `n`.
fn own(n: i32, salt: i32) -> f32 {
    ((n * 379 + salt * 151) * 613).rem_euclid(1009) as f32 / 1009.0
}

/// One round cloud, lighter on top.
fn cloud(scene: &mut Scene, (x, y): (f32, f32), size: f32, there: f32) {
    let r = size as i32;
    for (dx, dy) in (-r..=r)
        .flat_map(|dx| (-r..=r).map(move |dy| (dx, dy)))
        .filter(|(dx, dy)| dx * dx + dy * dy <= r * r + 1)
    {
        scene.dot(
            x + dx as f32,
            y + dy as f32,
            if dy < 0 {
                (236, 236, 244)
            } else {
                (176, 178, 200)
            },
            there,
        );
    }
}

/// Clouds from a chimney, one after the other. `chimney` says where it is at a moment.
pub fn smokes(
    scene: &mut Scene,
    chimney: impl Fn(f32) -> (f32, f32),
    (from, until, every): (f32, f32, f32),
    t: f32,
) {
    for n in 0..((until - from) / every) as i32 {
        let born = from + n as f32 * every;
        let age = (t - born) / 1.3;
        if (0.0..1.0).contains(&age) {
            let (x, y) = chimney(born);
            let at = (
                x + age * (4.0 + own(n, 1) * 5.0),
                y - age.sqrt() * (6.0 + own(n, 2) * 5.0),
            );
            cloud(scene, at, 0.8 + age * 2.2, (1.0 - age) * 0.55);
        }
    }
}

/// Everything that was under pressure gets out at once, at both sides of a train that is `long` and stands at `x`.
/// `since` is how long ago that was.
pub fn gush(scene: &mut Scene, x: f32, long: f32, since: f32) {
    for n in 0..64 {
        let age = (since - own(n, 5) * 0.25) / 0.9;
        if (0.0..1.0).contains(&age) {
            let way = if n % 2 == 0 { 1.0 } else { -1.0 };
            let x = x + way * (long * 0.42 + age.sqrt() * (5.0 + own(n, 6) * 12.0));
            let y = scene.ground - own(n, 7) * 5.0 * age - age * age * 3.0;
            for (dx, dy) in [(0.0, 0.0), (1.0, 0.0), (0.0, -1.0), (1.0, -1.0)] {
                scene.dot(x + dx, y + dy, (226, 228, 238), (1.0 - age) * 0.7);
            }
        }
    }
}

/// Steam that crawls out from under a long train and rises in front of it, between `from` and `to`.
pub fn crawls(scene: &mut Scene, (from, to): (f32, f32), since: f32) {
    for n in 0..((to - from) / 5.0) as i32 {
        let age = (since - own(n, 1) * 0.5) / (1.6 + own(n, 2));
        if (0.0..1.0).contains(&age) {
            let x = from + n as f32 * 5.0 + own(n, 3) * 5.0 + (age * 5.0 + n as f32).sin() * 1.5;
            cloud(
                scene,
                (x, scene.ground - age * (4.0 + own(n, 4) * 9.0)),
                1.0 + age * 2.6,
                (1.0 - age) * 0.42,
            );
        }
    }
}

/// Sparks at the wheels of a train that brakes.
pub fn sparks(scene: &mut Scene, x: f32, long: f32, since: f32) {
    for n in 0..26 {
        let age = (since - n as f32 * 0.03) / 0.3;
        if (0.0..1.0).contains(&age) {
            let x = x + (own(n, 3) - 0.5) * long * 0.7 - age * 7.0;
            let color: Rgb = if n % 2 == 0 {
                (255, 236, 150)
            } else {
                (246, 140, 54)
            };
            scene.dot(
                x,
                scene.ground - age * (1.0 - age) * 12.0 * own(n, 4),
                color,
                1.0 - age,
            );
        }
    }
}

/// The wind that a train pushes along: old tickets, and they turn over in the air. They start at `from` and fly to the left.
pub fn tickets(scene: &mut Scene, from: f32, count: i32, since: f32) {
    for n in 0..count {
        let age = (since - n as f32 * 0.11) / 1.15;
        if (0.0..1.0).contains(&age) {
            let x = from - age * (62.0 + own(n, 8) * 30.0);
            let y = scene.ground - 3.0 - own(n, 9) * 17.0 - (age * PI).sin() * 5.0
                + (age * 14.0 + n as f32).sin() * 1.4;
            ticket(scene, (x, y), n, age * 17.0);
        }
    }
}

/// And later, when it's quiet, they come down again, one by one.
pub fn settles(scene: &mut Scene, wide: f32, t: f32) {
    for n in 0..(wide / 9.0) as i32 {
        let (starts, falls) = (own(n, 1) * 5.0, 4.5 + own(n, 2) * 2.5);
        let age = ((t - starts) / falls).clamp(0.0, 1.0);
        let sway = (age * 11.0 + n as f32).sin() * (1.0 - age);
        let (x, y) = (
            wide * own(n, 3) + sway * 5.0,
            -2.0 + (scene.ground + 2.0) * age,
        );
        if t > starts {
            ticket(
                scene,
                (x, y),
                n,
                if age < 1.0 { t * 3.0 + n as f32 } else { 0.0 },
            );
        }
    }
}

fn ticket(scene: &mut Scene, (x, y): (f32, f32), n: i32, angle: f32) {
    let turned = (angle + n as f32).sin() * if angle == 0.0 { 0.0 } else { 1.0 };
    let color: Rgb = [(238, 226, 196), (232, 168, 150), (176, 206, 226)][n as usize % 3];
    for d in -1..=1 {
        scene.dot(x + d as f32, y + d as f32 * turned, color, 0.9);
        scene.dot(
            x + d as f32,
            y + d as f32 * turned + 1.0,
            color,
            turned.abs() * 0.8,
        );
    }
}
