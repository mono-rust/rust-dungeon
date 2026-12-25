//! You come to a new floor. While the words tell what it's like down here, the picture shows it: how you get here, Lint
//! who talks to you, and at the end somebody in the dark who has seen you.

use crate::content::Role;
use crate::game::Game;
use crate::moves::smooth;
use crate::parade::hall;
use crate::pixels::Rgb;
use crate::scene::{NIGHT, Scene};
use crate::shade::Gaze;
use crate::sound::{Mood, Noise, Play, Throat};
use ratatui::{buffer::Buffer, layout::Rect};
use std::f32::consts::PI;

/// How many rows it needs. With less, there's only Lint.
pub const LEAST: u16 = 10;
/// The old screen has to go first.
const FROM: f32 = 0.45;
const LANDS: f32 = FROM + 0.55;
const WALKS: f32 = 1.9;

/// Where the film is. The words decide how it goes on, so there are three clocks.
#[derive(Debug, Clone, Copy, Default)]
pub struct Moment {
    /// Seconds since you came in.
    pub t: f32,
    /// Seconds since the sentence that you're reading began.
    pub since: f32,
    /// Is Lint talking to you?
    pub talks: bool,
    /// The last sentence: now somebody looks at you.
    pub last: bool,
}

/// What's heard when you come in, and in which second.
pub fn noises(game: &Game) -> Vec<(f32, Play)> {
    if game.floor().number == 1 {
        return vec![(LANDS, Noise::Land.into()), (LANDS + 0.03, Noise::Pop.loud(0.9).pitch(0.6)), (LANDS + 0.55, Noise::Land.loud(0.5).pitch(1.3)), (LANDS + 1.1, Noise::Voice(Throat::of("blob", false), Mood::Ouch).loud(0.6))];
    }
    (0..5).map(|i| (FROM + 0.1 + i as f32 * 0.32, Noise::Step(i % 3).into())).collect()
}

/// Whoever waits at the end of the floor makes one small noise, a moment after the last sentence has begun.
pub fn somebody(game: &Game) -> Option<(f32, Play)> {
    let boss = game.floor().with_role(Role::Boss).next()?;
    if boss.sprite == "delay" {
        // It's still quite far away. It has been for a while.
        return Some((0.5, Noise::Toot.loud(0.3).pitch(0.86).side(0.6)));
    }
    Some((1.5, Noise::Voice(Throat::of(&boss.sprite, true), Mood::Rest).loud(0.4)))
}

pub fn draw(game: &Game, buf: &mut Buffer, area: Rect, moment: Moment) {
    let mut scene = Scene::new(game, area, 20);
    let (wide, ground, clock) = (scene.canvas.w as f32 / scene.scale, scene.ground, scene.clock);
    let home = (wide * 0.36).floor();
    let first = game.floor().number == 1;
    let t = (moment.t - FROM).max(0.0);
    let (x, hop, walking) = if first { falls(home, ground, moment.t) } else { (-8.0 + (home + 8.0) * (t / WALKS).min(1.0), 0.0, t < WALKS) };

    // Lint has the light, so what Lint flies past is what you see.
    let ahead = if walking { 9.0 } else { 11.0 };
    let excited = if moment.talks { (moment.since * 9.0).sin().abs() * 2.0 } else { 0.0 };
    let comes = if first { smooth(((moment.t - LANDS - 0.6) / 0.8).clamp(0.0, 1.0)) } else { 1.0 };
    let lint = (x + ahead + (clock * 1.3).sin() * 1.5, ground - 11.0 + (clock * 2.4).sin() * 1.4 - excited + (1.0 - comes) * 8.0);
    let scenery = scene.look.scenery;
    let light = 0.16 + 0.34 * smooth((t / 2.5).min(1.0));
    hall(&mut scene.canvas, scenery, &[(lint.0 * scene.scale, lint.1 * scene.scale)], light, scene.scale, clock);

    if moment.last {
        watcher(&mut scene, (wide * 0.8).floor(), moment.since);
    }
    if first {
        soft_landing(&mut scene, home, moment.t);
    }
    let looks = if moment.talks { Gaze::Up } else { Gaze::Ahead };
    let feet = if walking && (moment.t * 7.0) as i32 % 2 == 0 { "body-step" } else { "body-stand" };
    let neck = scene.hero(feet, x, hop, looks, 0.0);
    let hand = (x + 3.5, neck + 5.0);
    scene.arm(neck, x, hand);
    if comes > 0.0 {
        glow(&mut scene, lint);
        scene.moth(lint.0, lint.1, true);
    }
    scene.canvas.show(buf, area);
}

/// On floor one you fall out of the ceiling, bounce, and come to a stop a bit further on.
fn falls(home: f32, ground: f32, t: f32) -> (f32, f32, bool) {
    if t < LANDS {
        let own = ((t - FROM) / (LANDS - FROM)).max(0.0);
        return (home - 14.0, (1.0 - own * own) * (ground + 20.0) + 9.0, false);
    }
    let own = ((t - LANDS) / 0.55).min(1.0);
    let hop = 9.0 * (1.0 - own) + (own * PI).sin() * 7.0;
    (home - 14.0 + own * 14.0, hop.round(), false)
}

/// What you've landed on. It says sorry.
fn soft_landing(scene: &mut Scene, home: f32, t: f32) {
    let Some(blob) = scene.game.sprites.get("blob") else { return };
    let since = t - LANDS;
    let leaves = smooth(((since - 1.3) / 1.4).clamp(0.0, 1.0));
    let x = home - 14.0 - leaves * 30.0;
    let mut place = scene.place(x, scene.ground + 1.0 - if leaves > 0.0 && leaves < 1.0 { (since * 9.0).sin().abs() * 2.0 } else { 0.0 });
    if since > 0.0 {
        // It gives way like a cushion, and shakes for a while.
        let shakes = (-since * 3.5).exp() * (since * 17.0).cos();
        place.tall = 1.0 - shakes * 0.5;
        place.wide = 1.0 + shakes * 0.35;
    }
    place.tint = (NIGHT, 0.12);
    let looks = blob.looking(if (0.0..0.5).contains(&since) { Gaze::Shut } else if leaves > 0.0 { Gaze::Left } else { Gaze::Up });
    scene.canvas.outline(&looks, place, 0.5);
    scene.canvas.sprite(&looks, place, &|c| c);
}

/// The boss, but only its eyes. It looks at you, blinks twice, and then it's gone.
fn watcher(scene: &mut Scene, x: f32, since: f32) {
    let Some(name) = scene.game.floor().with_role(Role::Boss).next().map(|b| b.sprite.clone()) else { return };
    let Some(sprite) = scene.game.sprites.get(&name) else { return };
    let round = (since - 0.9) % 7.0;
    if since < 0.9 || round > 4.2 {
        return;
    }
    let there = (round / 0.5).min(1.0) * ((4.2 - round) / 0.5).min(1.0);
    let blinks = (1.5..1.65).contains(&round) || (1.9..2.05).contains(&round);
    let place = scene.place(x, scene.ground + 1.0);
    let shadow = |_: Rgb| (24, 18, 32);
    // Big ones reach out of the picture. All the better.
    scene.canvas.outline(sprite, place, 0.5 * there);
    let mut dark = place;
    dark.tint = (NIGHT, 1.0 - there * 0.6);
    if there > 0.4 {
        scene.canvas.sprite(sprite, dark, &shadow);
    }
    if !blinks {
        scene.eyes(&sprite.looking(Gaze::Left), x, scene.ground + 1.0, there);
    }
}

fn glow(scene: &mut Scene, at: (f32, f32)) {
    for dy in -5..=5 {
        for dx in -6..=6 {
            let away = ((dx * dx) as f32 / 36.0 + (dy * dy) as f32 / 25.0).sqrt();
            scene.dot(at.0 + dx as f32, at.1 - 1.0 + dy as f32, (255, 226, 150), (1.0 - away).max(0.0) * 0.35);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    #[test]
    fn you_arrive_on_every_floor() {
        let mut game = Game::new(None, Rng::new(1)).unwrap();
        for floor in 1..=game.floors.len() {
            game.enter_floor(floor);
            for (w, h) in [(80, LEAST), (134, 20), (200, 30)] {
                let area = Rect::new(0, 0, w, h);
                for i in 0..30 {
                    let t = i as f32 * 0.25;
                    for (talks, last) in [(false, false), (true, false), (true, true)] {
                        draw(&game, &mut Buffer::empty(area), area, Moment { t, since: t, talks, last });
                    }
                }
            }
            assert!(!noises(&game).is_empty() && somebody(&game).is_some());
        }
    }
}
