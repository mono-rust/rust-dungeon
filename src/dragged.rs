//! You've fainted, and somebody very small brings you back to where the floor starts. It takes all night.

use crate::game::Game;
use crate::moves::smooth;
use crate::parade::{hall, torch};
use crate::pixels::{Canvas, mix};
use crate::scene::{NIGHT, Scene};
use crate::scrap;
use crate::shade::Gaze;
use crate::sound::{Noise, Play};
use ratatui::{buffer::Buffer, layout::Rect};
use std::f32::consts::PI;

/// When the pulling starts, how long each pull takes, and how many there are.
const FROM: f32 = 1.1;
const PULL: f32 = 0.55;
const PULLS: usize = 8;
/// When you open your eyes, and when it's over.
const WAKES: f32 = FROM + PULL * PULLS as f32 + 0.7;
pub const OVER: f32 = WAKES + 2.6;
/// The pull that goes over a stone.
const STONE: usize = 4;

/// What's going on, in words.
pub fn words(t: f32) -> (&'static str, f32) {
    if t < FROM {
        ("Everything goes dark.", t)
    } else if t < WAKES {
        ("Lint takes you by the collar. For a moth, that's a very long way.", t - FROM)
    } else {
        ("You wake up where the floor starts, with all your health back. It took Lint all night.", t - WAKES)
    }
}

pub fn noises() -> Vec<(f32, Play)> {
    let mut all: Vec<(f32, Play)> = vec![(0.1, Noise::Land.loud(0.7).pitch(0.6))];
    for i in 0..PULLS {
        let at = FROM + i as f32 * PULL;
        all.push((at, Noise::Paper.loud(0.5).pitch(0.5 + (i % 3) as f32 * 0.05)));
        if i % 2 == 0 {
            all.push((at + 0.05, Noise::Lint((i / 2 % 3) as u8).loud(0.6)));
        }
    }
    all.extend([(FROM + STONE as f32 * PULL + 0.2, Noise::Bump.loud(0.8).pitch(1.3)), (0.7, Noise::Snore.loud(0.5)), (2.9, Noise::Snore.loud(0.7)), (WAKES + 1.5, Noise::Lint(2).loud(0.7).pitch(0.8))]);
    all
}

pub fn draw(game: &Game, buf: &mut Buffer, area: Rect, t: f32) {
    let mut scene = Scene::new(game, area, 26);
    let (ground, clock) = (scene.ground, scene.clock);
    let wide = scene.canvas.w as f32 / scene.scale;
    let middle = wide / 2.0;
    // From one end of the picture to the other, but no further than anybody would believe.
    let (start, end) = (middle + (middle - 9.0).min(38.0), middle - (middle - 17.0).min(32.0));

    // The torches burn down, and at the end it's morning. Down here that's when somebody lights new ones.
    let night = smooth(((t - 0.5) / 2.5).clamp(0.0, 1.0));
    let morning = smooth(((t - WAKES + 0.4) / 0.9).clamp(0.0, 1.0));
    let light = 0.34 - night * 0.13 + morning * 0.2;
    let lamps = [(middle * 0.4, ground * 0.4), (middle * 1.4, ground * 0.4)];
    let scenery = scene.look.scenery;
    let at = lamps.map(|(x, y)| (x * scene.scale, y * scene.scale));
    hall(&mut scene.canvas, scenery, &at, light, scene.scale, clock);
    for lamp in at {
        torch(&mut scene.canvas, lamp, scene.scale, clock);
    }
    stairs(&mut scene, end - 14.0);

    // Somebody sleeps here, and nobody wants that to change.
    let done = (t - FROM) / PULL;
    // It has to be one that can close its eyes.
    let sleeps = |id: &&&str| game.sprites.get(scrap::sprite_and_name(id).0).is_some_and(|s| !s.eyes.is_empty());
    let mobs: Vec<&&str> = scrap::mobs(game.floor().number).iter().filter(sleeps).collect();
    let near = (3.4..5.2).contains(&done);
    if let Some(name) = mobs.get(game.save.faints % mobs.len().max(1)) {
        sleeper(&mut scene, scrap::sprite_and_name(name).0, middle + 2.0, near, t);
    }
    let bump = start + (end - start) * (STONE as f32 + 0.7) / PULLS as f32;
    for (dx, dy) in [(-1.0, 0.0), (0.0, 0.0), (1.0, 0.0), (0.0, 1.0)] {
        scene.dot(bump + dx, ground - dy, (120, 110, 130), 1.0);
    }

    // Each pull is quick at first, and then there's a little rest.
    let pulls = done.clamp(0.0, PULLS as f32);
    let own = (pulls.fract() * 1.6).min(1.0);
    let x = start + (end - start) * (pulls.floor() + smooth(own)) / PULLS as f32;
    let works = done > 0.0 && done < PULLS as f32;
    let over_the_stone = if (STONE as f32..STONE as f32 + 1.0).contains(&done) { (own * PI).sin() * 3.0 } else { 0.0 };
    if t < WAKES {
        lying(&mut scene, x, over_the_stone.round());
        let tugs = if works { (own * PI).sin() } else { 0.0 };
        let arrives = smooth((t / FROM).min(1.0));
        let lint = (x - 13.0 - tugs * 2.5 - (1.0 - arrives) * 8.0, ground - 6.0 - tugs * 2.0 - (1.0 - arrives) * 9.0);
        if arrives > 0.9 {
            scene.line((x - 7.5, ground - 3.5), (lint.0 + 1.5, lint.1 + 0.5), 0.7, (150, 140, 160));
        }
        let flaps = if works { 26.0 } else { 14.0 };
        scene.sprite(if (clock * flaps).sin() > 0.0 { "moth-up" } else { "moth-down" }, lint.0, lint.1);
        if works {
            // Hard work.
            for i in 0..3 {
                let falls = (t * 2.2 + i as f32 / 3.0).fract();
                scene.dot(lint.0 - 2.0 + i as f32 * 2.0 + falls * 2.0, lint.1 - 3.0 - (falls * PI).sin() * 2.0, (150, 205, 240), 1.0 - falls);
            }
        }
    } else {
        let sits = t - WAKES;
        let looks = if sits < 0.5 { Gaze::Shut } else if sits % 2.4 < 1.2 { Gaze::Ahead } else { Gaze::Left };
        scene.you(end, looks, if sits < 0.5 { 1.0 } else { 0.0 });
        // And now it's somebody else's turn to sleep.
        let falls = ((sits - 0.3) / 0.8).clamp(0.0, 1.0);
        let at = (end + 13.0, ground + 1.0 - (1.0 - falls * falls) * 9.0);
        scene.moth(at.0 + (1.0 - falls) * (clock * 5.0).sin(), at.1, falls < 1.0);
        if falls >= 1.0 {
            for i in 0..2 {
                scene.rises(ZED, (at.0, ground - 4.0), (sits * 0.6 + i as f32 * 0.5).fract(), (200, 210, 240));
            }
        }
    }
    // Your eyes close at the beginning, and open again at the end.
    let dark = (1.0 - smooth((t / 1.0).min(1.0))).max(1.0 - ((t - WAKES).abs() / 0.35).min(1.0));
    shade(&mut scene.canvas, dark);
    scene.canvas.show(buf, area);
}

const ZED: &[(i32, i32)] = &[(0, 0), (1, 0), (2, 0), (1, 1), (0, 2), (1, 2), (2, 2)];

fn shade(canvas: &mut Canvas, dark: f32) {
    if dark > 0.0 {
        for y in 0..canvas.h {
            for x in 0..canvas.w {
                canvas.blend(x, y, NIGHT, dark);
            }
        }
    }
}

/// You, on your back, with your head on the left. `x` is where your neck is.
fn lying(scene: &mut Scene, x: f32, up: f32) {
    let game = scene.game;
    let (Some(head), Some(body)) = (game.sprites.get(&scene.look.head), game.sprites.get("body-stand")) else { return };
    let (head, body) = (head.looking(Gaze::Shut).lying(), body.lying());
    let hat = scene.look.hat.as_ref().and_then(|h| game.sprites.get(h)).map(|h| h.lying());
    scene.shadow(x, 12.0);
    let floor = scene.ground + 2.0;
    // Your head goes over the stone first, and your feet follow.
    let left = scene.place(x - head.width as f32 / 2.0, floor - up);
    let right = scene.place(x + body.width as f32 / 2.0, floor + 1.0 - (up * 0.5).round());
    let hat_at = hat.as_ref().map_or(left, |h| scene.place(x - h.width as f32 / 2.0, floor - up));
    scene.parts(&[(Some(&body), right), (Some(&head), left), (hat.as_ref(), hat_at)]);
}

fn sleeper(scene: &mut Scene, name: &str, x: f32, wakes: bool, t: f32) {
    let Some(sprite) = scene.game.sprites.get(name) else { return };
    let breath = (scene.clock * 1.7).sin() * 0.03;
    let ground = scene.ground;
    scene.shadow(x, sprite.width as f32 * 0.4);
    let mut place = scene.place(x, ground);
    (place.tall, place.wide) = (0.94 + breath, 1.04 - breath);
    place.tint = (NIGHT, 0.45);
    let sprite = sprite.looking(if wakes { Gaze::Ahead } else { Gaze::Shut });
    scene.canvas.sprite(&sprite, place, &|c| c);
    if !wakes {
        for i in 0..3 {
            scene.rises(ZED, (x + 3.0, ground - sprite.height as f32), (t * 0.45 + i as f32 / 3.0).fract(), mix((200, 210, 240), NIGHT, 0.3));
        }
    }
}

/// The way down from the floor above. You know this place.
fn stairs(scene: &mut Scene, x: f32) {
    let ground = scene.ground;
    for step in 0..6 {
        for dx in 0..4 {
            let left = x - 6.0 + step as f32 * 2.0 + dx as f32 * 0.5;
            let high = 12 - step * 2;
            for dy in 0..high {
                let color = if dy == high - 1 { (122, 112, 132) } else { (66, 58, 78) };
                scene.dot(left.floor(), ground - dy as f32, color, 0.9);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    #[test]
    fn everybody_gets_back_on_every_floor() {
        let mut game = Game::new(None, Rng::new(1)).unwrap();
        for floor in 1..=game.floors.len() {
            game.enter_floor(floor);
            for (w, h) in [(80, 14), (140, 34)] {
                let area = Rect::new(0, 0, w, h);
                for moment in 0..30 {
                    let mut buf = Buffer::empty(area);
                    draw(&game, &mut buf, area, moment as f32 * OVER / 29.0);
                }
            }
        }
        assert!(noises().iter().all(|(at, _)| *at < OVER));
    }
}
