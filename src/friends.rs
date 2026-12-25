//! The monsters when nobody's fighting: a picture of each in your notebook, a photo of all of you, and how they say
//! goodbye when you take the stairs.

use crate::content::Role;
use crate::game::Game;
use crate::moves::{self, smooth};
use crate::lamps;
use crate::parade::hall;
use crate::pixels::mix;
use crate::scene::{NIGHT, Scene};
use crate::scenery::Scenery;
use crate::shade::Gaze;
use crate::sound::{Mood, Noise, Play, Throat};
use ratatui::{buffer::Buffer, layout::Rect};
use std::f32::consts::PI;

/// A monster that stands somewhere: `hop` lifts it up, and `dim` puts it further back into the dark.
pub(crate) fn stands(scene: &mut Scene, name: &str, (x, floor): (f32, f32), hop: f32, dim: f32, gaze: Gaze) {
    let Some(sprite) = scene.game.sprites.get(name) else { return };
    // Everybody has a rhythm of their own, or it looks like a dance.
    let clock = scene.clock + x * 0.37;
    let pose = moves::waiting(moves::habit(name), clock);
    let mut place = scene.place(x, floor + 1.0 - pose.lift - hop);
    (place.tall, place.wide, place.lean) = (pose.tall, pose.wide, pose.lean);
    place.tint = (NIGHT, dim);
    let looks = sprite.looking(if clock % 3.7 < 0.13 { Gaze::Shut } else { gaze });
    for dx in -(sprite.width as i32 / 3)..=sprite.width as i32 / 3 {
        scene.dot(x + dx as f32, floor, (6, 4, 10), 0.45);
    }
    scene.canvas.outline(&looks, place, 0.5 * (1.0 - dim));
    scene.canvas.sprite(&looks, place, &|c| c);
}

/// One of them at home. `since` is how long you've been looking at it.
pub fn portrait(game: &Game, buf: &mut Buffer, area: Rect, name: &str, scenery: Scenery, since: f32) {
    let Some(sprite) = game.sprites.get(name) else { return };
    let mut scene = Scene::new(game, area, sprite.height as i32 + 5);
    scene.look.scenery = scenery;
    let wide = scene.canvas.w as f32 / scene.scale;
    let lamps = [0.2, 0.8].map(|part| (scenery.lamp_near(wide * part) * scene.scale, scene.ground * 0.4 * scene.scale));
    hall(&mut scene.canvas, scenery, &lamps, 0.4, scene.scale, scene.clock);
    for lamp in lamps {
        lamps::draw(&mut scene.canvas, scenery.wall, lamp, scene.scale, scene.clock);
    }
    let hello = ((since / 0.45).min(1.0) * PI).sin() * 3.0;
    let looks = [Gaze::Ahead, Gaze::Ahead, Gaze::Left, Gaze::Ahead, Gaze::Up][(since / 1.3) as usize % 5];
    let floor = scene.ground;
    stands(&mut scene, name, ((wide / 2.0).floor(), floor), hello, 0.0, looks);
    scene.canvas.show(buf, area);
}

/// Who you've beaten: the last ones first, each of them once.
pub(crate) fn beaten(game: &Game) -> Vec<&str> {
    let mut all: Vec<&str> = Vec::new();
    for fight in game.floors.iter().rev().flat_map(|f| f.fights.iter().rev()) {
        if game.save.beaten.contains_key(&fight.id) && !all.contains(&fight.sprite.as_str()) {
            all.push(&fight.sprite);
        }
    }
    all
}

/// You, Lint, and as many of them as fit into the picture.
pub fn photo(game: &Game, buf: &mut Buffer, area: Rect) {
    let mut scene = Scene::new(game, area, 28);
    let (wide, floor, clock) = (scene.canvas.w as f32 / scene.scale, scene.ground, scene.clock);
    let middle = (wide / 2.0).floor();
    let lamps = [(wide * 0.25 * scene.scale, 0.0), (wide * 0.75 * scene.scale, 0.0)];
    let scenery = scene.look.scenery;
    hall(&mut scene.canvas, scenery, &lamps, 0.7, scene.scale, clock);
    let all = beaten(game);
    let size = |name: &&str| game.sprites.get(*name).map_or((99, 99), |s| (s.width, s.height));
    // Big ones to the back, please.
    let (big, small): (Vec<&str>, Vec<&str>) = all.iter().partition(|n| size(n).0 > 17 || size(n).1 > 17);
    let mut front: Vec<&str> = small.iter().copied().step_by(2).collect();
    let mut back: Vec<&str> = big;
    back.extend(small.iter().copied().skip(1).step_by(2));
    let spots = |first: f32, step: f32| (0..20).map(move |i| if i % 2 == 0 { first + (i / 2) as f32 * step } else { -first - (i / 2) as f32 * step }).filter(move |x| x.abs() < wide / 2.0 - 4.0);
    // From time to time somebody can't stand still any more, and then the next one can't either.
    let hop = |x: f32| ((clock * 1.4 - x * 0.09).sin() - 0.75).max(0.0) * 9.0;
    for (x, name) in spots(9.0, 16.0).zip(back.drain(..)) {
        stands(&mut scene, name, (middle + x, floor - 6.0), hop(x), 0.42, if x > 0.0 { Gaze::Left } else { Gaze::Ahead });
    }
    for (x, name) in spots(17.0, 15.0).zip(front.drain(..)) {
        stands(&mut scene, name, (middle + x, floor), hop(x + 9.0), 0.0, if x > 0.0 { Gaze::Left } else { Gaze::Ahead });
    }
    let neck = scene.hero("body-stand", middle, hop(0.0).round(), Gaze::Ahead, 0.0);
    let hand = (middle + 5.0, neck + 3.0);
    scene.blade(hand, -0.6);
    scene.arm(neck, middle, hand);
    scene.moth(middle - 7.0 + (clock * 1.1).sin(), neck - 9.0 + (clock * 2.2).sin(), true);
    scene.canvas.show(buf, area);
}

/// When you've reached the stairs, when you're gone, and when it's over.
const REACHES: f32 = 3.8;
const GONE: f32 = 5.0;
pub const OVER: f32 = 6.8;
/// How far the floor is above the edge of the picture, so that you see the stairs from the side.
const DEEP: f32 = 8.0;

/// Somebody who has come to the stairs.
struct Guest {
    name: String,
    x: f32,
    boss: bool,
    /// In the second row, because the first one was full.
    behind: bool,
}

/// Everybody of this floor who fits next to the stairs. The boss is the last one.
fn crowd(game: &Game, stairs: f32) -> Vec<Guest> {
    let floor = game.floor();
    let here = |f: &&crate::content::Fight| game.save.beaten.contains_key(&f.id);
    let boss = floor.with_role(Role::Boss).find(here).map(|f| f.sprite.clone());
    let mut names: Vec<String> = Vec::new();
    for fight in floor.fights.iter().filter(|f| f.role != Role::Boss).filter(here) {
        if !names.contains(&fight.sprite) && game.sprites.get(&fight.sprite).is_some_and(|s| s.width <= 20) {
            names.push(fight.sprite.clone());
        }
    }
    let mut all = Vec::new();
    let (mut x, mut behind) = (stairs - 2.0, false);
    for (name, boss) in boss.into_iter().map(|n| (n, true)).chain(names.into_iter().rev().map(|n| (n, false))) {
        let half = game.sprites.get(&name).map_or(8.0, |s| s.width as f32 / 2.0);
        if x - half * 2.0 < 0.0 && !behind {
            // Everybody else looks over somebody's shoulder.
            (x, behind) = (stairs - 24.0, true);
        }
        x -= half;
        if x - half < 0.0 {
            break;
        }
        all.push(Guest { name, x: x.floor(), boss, behind });
        // They stand close together. It's a small floor.
        x -= half - 1.0;
    }
    all.reverse();
    all
}

fn stairs_at(wide: f32) -> f32 {
    (wide - 19.0).floor()
}

/// Where you are on your way: from the left edge to the stairs.
fn walks(stairs: f32, t: f32) -> f32 {
    -8.0 + (stairs + 8.0) * (t / REACHES).min(1.0)
}

pub fn noises(game: &Game, wide: f32) -> Vec<(f32, Play)> {
    let stairs = stairs_at(wide);
    let mut all: Vec<(f32, Play)> = (0..12).map(|i| (0.15 + i as f32 * 0.31, Noise::Step(i % 3).loud(0.8))).collect();
    for guest in crowd(game, stairs).iter().filter(|g| !g.behind) {
        // Each one says goodbye when you walk past.
        let at = (guest.x + 8.0) / (stairs + 8.0) * REACHES;
        all.push((at, Noise::Voice(Throat::of(&guest.name, guest.boss), Mood::Bye).loud(if guest.boss { 0.9 } else { 0.55 })));
    }
    all.extend([(REACHES + 0.1, Noise::Stairs.into()), (GONE + 0.2, Noise::Lint(1).into()), (GONE + 0.9, Noise::Lint(2).into())]);
    all
}

/// How wide the picture is, in dots. The noises depend on it, because more monsters fit into a bigger window.
pub fn wide(area: Rect) -> f32 {
    let scale = (area.height as i32 * 2 / 36).max(1);
    area.width as f32 / scale as f32
}

pub fn draw_farewell(game: &Game, buf: &mut Buffer, area: Rect, t: f32) {
    let mut scene = Scene::new(game, area, 36);
    let (wide, clock) = (scene.canvas.w as f32 / scene.scale, scene.clock);
    let floor = scene.ground - DEEP;
    let stairs = stairs_at(wide);
    let scenery = scene.look.scenery;
    let lamps = [0.22, 0.62].map(|part| (scenery.lamp_near(wide * part) * scene.scale, floor * 0.35 * scene.scale));
    hall(&mut scene.canvas, scenery, &lamps, 0.32, scene.scale, clock);
    for lamp in lamps {
        lamps::draw(&mut scene.canvas, scenery.wall, lamp, scene.scale, clock);
    }
    cut_floor(&mut scene, floor, stairs, wide);

    let x = walks(stairs, t);
    let down = smooth(((t - REACHES) / (GONE - REACHES)).clamp(0.0, 1.0));
    let guests = crowd(game, stairs);
    // Those in the second row come first, because they're drawn behind the others.
    for (i, Guest { name, x: at, boss, behind }) in guests.iter().enumerate() {
        let near = (1.0 - (x - at).abs() / 11.0).max(0.0);
        // Now you're gone, and they all jump to see you once more.
        let after = if t > REACHES { ((t * 9.0 + i as f32 * 1.9).sin().max(0.0)) * 3.5 } else { 0.0 };
        let hop = (near.min(1.0) * (t * 11.0).sin().abs() * 4.0).max(after * if *boss { 0.6 } else { 1.0 });
        let (up, dim) = if *behind { (6.0, 0.5) } else { (0.0, 0.2) };
        stands(&mut scene, name, (*at, floor - up), hop.round(), dim * (1.0 - near * 0.8), if x < at - 6.0 { Gaze::Left } else { Gaze::Ahead });
        if t > REACHES && i % 3 == 1 && !behind {
            let own = ((t - REACHES) * 0.7 + i as f32 * 0.23).fract();
            scene.rises(HEART, (*at, floor - 15.0), own, (236, 96, 110));
        }
    }

    // You walk past them, and down you go.
    if t < GONE {
        let step = (down * 16.0 / 3.0).floor();
        let (at, sinks) = (x + down * 16.0, step * 2.0);
        let feet = if t < GONE - 0.1 && (t * 6.5) as i32 % 2 == 0 { "body-step" } else { "body-stand" };
        hero(&mut scene, feet, at, floor + sinks);
        cut_stairs(&mut scene, floor, stairs, wide, true);
    }
    // Lint is the last one, and looks back once.
    let late = ((t - GONE) / (OVER - GONE - 0.5)).clamp(0.0, 1.0);
    let follows = (x - 10.0 + down * 9.0, floor - 17.0 + (clock * 2.4).sin());
    let turn = late * PI * 2.0;
    let at = (follows.0 + late * 8.0 + turn.sin() * 5.0, follows.1 + (1.0 - turn.cos()) * -3.0 + (late * late) * 26.0);
    scene.moth(at.0, at.1, true);
    if late > 0.0 {
        cut_stairs(&mut scene, floor, stairs, wide, true);
    }
    scene.canvas.show(buf, area);
}

const HEART: &[(i32, i32)] = &[(0, 0), (2, 0), (0, 1), (1, 1), (2, 1), (1, 2)];

/// You, but on a floor that isn't the edge of the picture.
fn hero(scene: &mut Scene, feet: &str, x: f32, floor: f32) {
    let real = scene.ground;
    scene.ground = floor + 1.0;
    let neck = scene.hero(feet, x, 0.0, Gaze::Ahead, 0.0);
    let hand = (x + 3.5, neck + 5.0);
    scene.blade(hand, 0.5);
    scene.arm(neck, x, hand);
    scene.ground = real;
}

/// The floor from the side: stones, and on the right the stairs.
fn cut_floor(scene: &mut Scene, floor: f32, stairs: f32, wide: f32) {
    for y in floor as i32 + 1..=scene.ground as i32 {
        for x in 0..wide.ceil() as i32 {
            let row = y - floor as i32 - 1;
            let brick = row % 4 == 3 || (x + row / 4 * 5) % 10 == 0;
            let color = if row == 0 { (128, 112, 126) } else if brick { (46, 36, 52) } else { (74, 60, 78) };
            let edge = (x as f32 / 10.0).min(1.0);
            scene.dot(x as f32, y as f32, mix(NIGHT, color, edge * (1.0 - row as f32 * 0.07)), 1.0);
        }
    }
    cut_stairs(scene, floor, stairs, wide, false);
}

/// The hole with the steps in it. In front of you there are only the steps, so your feet go behind them.
fn cut_stairs(scene: &mut Scene, floor: f32, stairs: f32, wide: f32, front: bool) {
    for x in stairs as i32..wide.ceil() as i32 {
        let step = (x - stairs as i32) / 3;
        let top = floor as i32 + 1 + step * 2;
        for y in floor as i32 + 1..=scene.ground as i32 {
            if y < top {
                if !front {
                    // A little light comes up from the next floor.
                    let deep = (y as f32 - floor) / DEEP;
                    scene.dot(x as f32, y as f32, mix((10, 8, 16), (92, 74, 110), deep * 0.6), 1.0);
                }
            } else if front || y >= top {
                let color = if y == top { (150, 134, 150) } else { (70, 58, 76) };
                scene.dot(x as f32, y as f32, color, 1.0);
            }
        }
    }
}

/// What the boss has to say about it.
pub fn last_words(game: &Game) -> String {
    let boss = game.floor().with_role(Role::Boss).next();
    match boss.map_or("", |b| b.sprite.as_str()) {
        "semicolossus" => "Semicolossus says goodbye; and then it says it once more;".into(),
        "mineotaur" => "\"MINE,\" says the Mineotaur, and means the stairs. You may use them.".into(),
        "structopus" => "The Structopus stamps a form that says you were never here. In eight copies.".into(),
        "maybe" => "The Maybe waves. Or it yawns. It isn't sure either.".into(),
        "soup" => "The Soup gives you a little soup for the way. It says it doesn't mind.".into(),
        "coat" => "Three in a Coat waves, with more hands than one person should have.".into(),
        "concierge" => "The Concierge puts your key back on its hook. \"You'll always have been here,\" he says.".into(),
        "dragon" => "The dragon waves with its ticket. \"You picked me up,\" it says. \"I'll wait here until you're back.\"".into(),
        "deadlock" => "\"After you,\" says the red one. \"No, after you,\" says the blue one. They mean you, both of them.".into(),
        "delay" => "\"I'll come after you,\" says the Delay. \"I'll be there very soon.\" It means it. It always does.".into(),
        _ => format!("{} has come to say goodbye, and so has everybody else.", boss.map_or("The boss", |b| b.name.as_str())),
    }
}

/// "6 ideas learned, 14 of 17 monsters beaten".
pub fn count(game: &Game) -> String {
    let floor = game.floor();
    let monsters = || floor.fights.iter().filter(|f| !matches!(f.role, Role::Golem | Role::Boss));
    let (won, all) = (monsters().filter(|f| game.save.beaten.contains_key(&f.id)).count() + 1, monsters().count() + 1);
    let ideas = floor.lessons.len();
    if won == all { format!("{ideas} ideas learned, and all {all} monsters beaten") } else { format!("{ideas} ideas learned, {won} of {all} monsters beaten") }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Stars;
    use crate::rng::Rng;

    fn won(floor: usize) -> Game {
        let mut game = Game::new(None, Rng::new(1)).unwrap();
        game.enter_floor(floor);
        for fight in game.floor().fights.clone() {
            game.save.beaten.insert(fight.id, Stars { alone: true, sharp: true });
        }
        game
    }

    #[test]
    fn the_boss_and_some_others_come_to_the_stairs() {
        for floor in 1..=won(1).floors.len() {
            let game = won(floor);
            for (w, h) in [(80, 18), (134, 32), (200, 45)] {
                let area = Rect::new(0, 0, w, h);
                let all = crowd(&game, stairs_at(wide(area)));
                assert!(all.len() >= 2, "floor {floor}, {w}x{h}: only {}", all.len());
                assert!(all.last().unwrap().boss, "the boss stands next to the stairs");
                assert!(all.iter().all(|g| game.sprites.contains_key(&g.name) && g.x > 0.0));
                for moment in 0..24 {
                    draw_farewell(&game, &mut Buffer::empty(area), area, moment as f32 * OVER / 23.0);
                }
                photo(&game, &mut Buffer::empty(area), area);
            }
            assert!(!last_words(&game).is_empty() && count(&game).contains("all"));
        }
    }

    #[test]
    fn the_picture_is_as_wide_as_the_noises_think() {
        let game = won(1);
        for (w, h) in [(80, 14), (80, 18), (110, 27), (134, 36), (200, 60)] {
            let area = Rect::new(0, 0, w, h);
            let scene = Scene::new(&game, area, 36);
            assert_eq!(wide(area), scene.canvas.w as f32 / scene.scale);
        }
    }
}
