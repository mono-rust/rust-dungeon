//! The end of the adventure: a bench on platform 9, somebody with a hat over their face, and a train that's very late.
//!
//! The words are in `content/floor_10.toml`, one entry of `ending` for each picture here.

use crate::friends::{self, stands};
use crate::game::Game;
use crate::lamps;
use crate::moves::smooth;
use crate::parade::hall;
use crate::pixels::{Rgb, mix};
use crate::scene::{NIGHT, Scene, ZED};
use crate::shade::Gaze;
use crate::sound::{Mood, Noise, Play, Throat};
use crate::stage::Look;
use crate::steam;
use ratatui::{buffer::Buffer, layout::Rect};

/// The pictures, in the order in which they come. The last one stays for as long as you like.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// Somebody's asleep on the bench, and wakes up.
    Bench,
    /// You sit next to each other, and Lint flies round the lamp.
    Talk,
    /// The train comes in. Everybody has come to the platform.
    Train,
    /// It leaves, with you in it.
    Leaves,
    /// It's quiet again.
    Quiet,
}

impl Part {
    pub const ALL: [Self; 5] = [Self::Bench, Self::Talk, Self::Train, Self::Leaves, Self::Quiet];

    pub fn of(page: usize) -> Self {
        Self::ALL[page.min(Self::ALL.len() - 1)]
    }
}

/// When Wren wakes up, when the train stands still, and when it's gone.
const WAKES: f32 = 2.4;
const STOPS: f32 = 3.6;
const GOES: f32 = 1.2;
const GONE: f32 = 8.0;

/// What's heard, and in which second.
pub fn noises(part: Part) -> Vec<(f32, Play)> {
    match part {
        Part::Bench => vec![(0.7, Noise::Snore.loud(0.7)), (WAKES, Noise::Voice(Throat::of("cap", false), Mood::Rest).loud(0.7)), (WAKES + 0.8, Noise::Lint(1).into())],
        Part::Talk => vec![(0.5, Noise::Page.into()), (1.3, Noise::Lint(2).into())],
        Part::Train => vec![(0.1, Noise::Toot.loud(0.9).pitch(0.8)), (0.7, Noise::Chug.loud(0.9)), (1.4, Noise::Chug.loud(1.0).pitch(0.85)), (2.2, Noise::Chug.loud(0.9).pitch(0.7)), (STOPS - 1.1, Noise::Brakes.loud(1.0).pitch(0.8)), (STOPS - 0.1, Noise::Steam.loud(1.2).pitch(0.8)), (STOPS + 0.6, Noise::Ding.into()), (STOPS + 1.4, Noise::Applause.loud(0.4))],
        Part::Leaves => vec![(0.2, Noise::Toot.loud(1.1).pitch(0.8)), (GOES - 0.1, Noise::Steam.loud(1.0).pitch(0.8)), (GOES + 0.3, Noise::Chug.loud(1.0).pitch(0.65)), (GOES + 1.5, Noise::Chug.loud(1.0).pitch(0.8)), (GOES + 2.4, Noise::Chug.loud(0.9).pitch(0.95)), (GOES + 3.1, Noise::Chug.loud(0.75).pitch(1.1)), (GOES + 3.7, Noise::Chug.loud(0.55).pitch(1.2)), (GOES + 4.3, Noise::Chug.loud(0.35).pitch(1.3))],
        Part::Quiet => vec![(0.8, Noise::Win.loud(0.8)), (4.0, Noise::Toot.loud(0.2).pitch(0.8))],
    }
}

/// Somebody who has been down here for a hundred and four days.
fn wren(scenery: crate::scenery::Scenery) -> Look {
    // From the colours in the pictures to Wren's: grey hair, and a coat that was green once.
    let colors = [((122, 74, 44), (206, 200, 206)), ((83, 48, 31), (150, 142, 158)), ((79, 143, 139), (126, 138, 92)), ((44, 90, 94), (84, 96, 62)), ((168, 72, 63), (222, 178, 92)), ((110, 43, 52), (160, 120, 60)), ((240, 180, 74), (214, 96, 96))];
    Look { hat: None, colors: colors.into(), scenery, ..Look::plain("head-her") }
}

/// Draws somebody who isn't you, in their own clothes.
fn as_wren<T>(scene: &mut Scene, draw: impl FnOnce(&mut Scene) -> T) -> T {
    let theirs = wren(scene.look.scenery);
    let mine = std::mem::replace(&mut scene.look, theirs);
    let done = draw(scene);
    scene.look = mine;
    done
}

pub fn draw(game: &Game, buf: &mut Buffer, area: Rect, part: Part, t: f32) {
    let mut scene = Scene::new(game, area, 32);
    let (wide, ground, clock) = (scene.canvas.w as f32 / scene.scale, scene.ground, scene.clock);
    let scenery = scene.look.scenery;
    let bench = (wide * 0.42).floor();
    let lamps = [0.16, 0.72].map(|p| (scenery.lamp_near(wide * p) * scene.scale, ground * 0.32 * scene.scale));
    hall(&mut scene.canvas, scenery, &lamps, 0.42, scene.scale, clock);
    for lamp in lamps {
        lamps::draw(&mut scene.canvas, scenery.wall, lamp, scene.scale, clock);
    }
    match part {
        Part::Bench | Part::Talk => {
            let awake = part == Part::Talk || t > WAKES;
            draw_bench(&mut scene, bench);
            // You come over, and sit down once you've been asked.
            let walks = (t / 1.8).min(1.0);
            let sits = part == Part::Talk;
            let x = if sits { bench - 6.0 } else { -8.0 + (bench - 9.0) * walks };
            as_wren(&mut scene, |scene| {
                let gaze = if !awake { Gaze::Shut } else { Gaze::Left };
                let nod = if awake { 0.0 } else { (clock * 1.6).sin().max(0.0) };
                let neck = scene.hero("body-low", bench + 7.0, 2.0, gaze, nod);
                if !awake {
                    // The hat is where the face is.
                    scene.sprite("hat-tophat", bench + 7.0, neck + 4.0);
                    scene.rises(ZED, (bench + 12.0, neck - 8.0), (clock * 0.5).fract(), (190, 196, 226));
                } else if part == Part::Talk {
                    // The diary, open.
                    let at = (bench + 1.0, neck + 5.0);
                    for dx in 0..7 {
                        for dy in 0..4 {
                            let color = if dx == 3 { (150, 130, 110) } else if dy == 1 && dx % 3 != 0 { (170, 158, 148) } else { (240, 230, 208) };
                            scene.dot(at.0 + dx as f32, at.1 + dy as f32, color, 1.0);
                        }
                    }
                } else {
                    let hand = (bench + 12.0, neck + 5.0);
                    scene.sprite("hat-tophat", hand.0 + 2.0, hand.1 + 10.0);
                }
            });
            if sits {
                scene.hero("body-low", x, 2.0, if t % 5.0 < 3.4 { Gaze::Ahead } else { Gaze::Up }, 0.0);
            } else {
                let feet = if walks < 1.0 && (t * 7.0) as i32 % 2 == 0 { "body-step" } else { "body-stand" };
                scene.hero(feet, x, 0.0, Gaze::Ahead, 0.0);
            }
            let round = clock * if sits { 2.6 } else { 1.3 };
            let lamp = (lamps[1].0 / scene.scale, lamps[1].1 / scene.scale);
            let at = if sits { (lamp.0 + round.cos() * 9.0, lamp.1 + round.sin() * 4.0) } else { (x + 9.0 + round.sin() * 1.5, ground - 17.0 + (clock * 2.4).sin()) };
            scene.moth(at.0, at.1, true);
        }
        Part::Train => {
            let comes = 1.0 - (1.0 - (t / STOPS).min(1.0)).powi(2);
            let nose = -8.0 + (1.0 - comes) * (wide + 30.0);
            // Its lamp is there long before the rest.
            let shines = smooth((t / 0.8).min(1.0)) * 0.4 * (1.0 - smooth(((t - STOPS + 0.6) / 0.6).clamp(0.0, 1.0)));
            for x in 0..nose.clamp(0.0, wide) as i32 {
                let near = 1.0 - (nose - x as f32).min(90.0) / 90.0;
                for y in 0..14 {
                    scene.dot(x as f32, scene.ground - 1.0 - y as f32, (255, 226, 160), shines * near * (1.0 - y as f32 / 14.0));
                }
            }
            train(&mut scene, nose, wide, false);
            crowd(&mut scene, (wide, 20.0), t, t > STOPS);
            let off = smooth(((t - STOPS) / 1.0).clamp(0.0, 1.0));
            as_wren(&mut scene, |scene| scene.hero("body-stand", (wide * 0.5).floor() + 8.0, (off * std::f32::consts::PI).sin() * 3.0, Gaze::Up, 0.0));
            scene.hero("body-stand", (wide * 0.5).floor() - 7.0, 0.0, Gaze::Up, 0.0);
            scene.moth((wide * 0.5).floor(), ground - 21.0 + (clock * 4.0).sin() * 2.0, true);
            for wave in 0..(wide / 60.0) as i32 + 1 {
                steam::tickets(&mut |x, y, c, a| scene.dot(x, y, c, a), ground, wide + 6.0 - wave as f32 * 44.0, 8, t - 0.9 - wave as f32 * 0.4);
            }
            steam::crawls(&mut scene, (0.0, wide), t - STOPS + 0.1);
        }
        Part::Leaves => {
            let goes = ((t - GOES) / (GONE - GOES)).clamp(0.0, 1.0);
            train(&mut scene, -8.0 - goes * goes * (wide + 150.0), wide, true);
            crowd(&mut scene, (wide, 20.0), t, true);
            steam::crawls(&mut scene, (0.0, wide), t - GOES + 0.1);
            for wave in 0..(wide / 60.0) as i32 + 1 {
                steam::tickets(&mut |x, y, c, a| scene.dot(x, y, c, a), ground, wide + 6.0 - wave as f32 * 44.0, 8, t - GONE + 2.6 - wave as f32 * 0.3);
            }
        }
        Part::Quiet => {
            crowd(&mut scene, (wide, 1.0), t, false);
            steam::settles(&mut |x, y, c, a| scene.dot(x, y, c, a), ground, wide, t);
        }
    }
    scene.canvas.show(buf, area);
}

fn draw_bench(scene: &mut Scene, x: f32) {
    let ground = scene.ground;
    let (wood, dark, iron) = ((150, 98, 62), (104, 64, 44), (46, 42, 60));
    for dx in -16..=17 {
        let across = x + dx as f32;
        for (dy, color) in [(10.0, wood), (9.0, dark), (7.0, wood), (6.0, dark), (2.0, wood), (1.0, dark)] {
            scene.dot(across, ground - dy, color, 1.0);
        }
        if [-13, 14].contains(&dx) {
            (0..11).for_each(|dy| scene.dot(across, ground - dy as f32, iron, 1.0));
        }
    }
}

/// Everybody you've beaten on the way, left and right of the middle. When they're glad, they hop. `free` is how much room they
/// leave on both sides of the middle, for the two of you.
fn crowd(scene: &mut Scene, (wide, free): (f32, f32), t: f32, glad: bool) {
    let half = |name: &str| scene.game.sprites.get(name).map(|s| s.width as f32 / 2.0).filter(|h| *h <= 11.0);
    let mut all = friends::beaten(scene.game).into_iter().filter_map(|name| Some((name.to_string(), half(name)?))).peekable();
    let (middle, ground) = ((wide / 2.0).floor(), scene.ground);
    // Two rows. Whoever is in the second one looks over somebody's shoulder.
    let rows = [(free, 0.12, 0.0), (free + 6.0, 0.45, 6.0)].map(|(gap, dim, up)| {
        let (mut left, mut right): (f32, f32) = (gap, gap + 1.0);
        let mut row = Vec::new();
        while let Some((name, half)) = all.next_if(|(_, half)| left.min(right) + half * 1.2 < middle) {
            let on_left = left <= right;
            let side = if on_left { &mut left } else { &mut right };
            let x = middle + if on_left { -1.0 } else { 1.0 } * (*side + half);
            *side += half * 2.0 - 2.0;
            row.push((name, x.floor(), on_left));
        }
        (row, dim, up)
    });
    for (row, dim, up) in rows.into_iter().rev() {
        for (name, x, on_left) in row {
            let hop = if glad { ((t * 8.0 + x * 0.7).sin().max(0.0) * 3.0).round() } else { 0.0 };
            stands(scene, &name, (x, ground - up), hop, dim, if on_left { Gaze::Ahead } else { Gaze::Left });
            if glad && up == 0.0 && x as i32 % 3 == 0 {
                scene.rises(&[(0, 0), (2, 0), (0, 1), (1, 1), (2, 1), (1, 2)], (x, ground - 16.0), (t * 0.6 + x * 0.13).fract(), (236, 96, 110));
            }
        }
    }
}

/// The night train. `nose` is where it begins, on the left. It's longer than the window is wide.
fn train(scene: &mut Scene, nose: f32, wide: f32, you_are_in_it: bool) {
    let (top, bottom) = (scene.ground - 27.0, scene.ground - 3.0);
    const CAR: f32 = 62.0;
    let long = (wide / CAR).ceil() * CAR + CAR;
    let light: Rgb = (250, 214, 138);
    let inside = |on: f32| {
        // Which part of its car this is, and whether there's a window here.
        let part = on.rem_euclid(CAR);
        (part, (6.0..56.0).contains(&part) && (part - 6.0).rem_euclid(17.0) < 13.0)
    };
    let body = |scene: &mut Scene, over: bool| {
        for x in nose.floor().max(0.0) as i32..(nose + long).min(wide) as i32 + 1 {
            let on = x as f32 - nose.floor();
            let (part, window) = inside(on);
            for y in top as i32..=bottom as i32 {
                let row = y - top as i32;
                let color = match row {
                    _ if part < 1.0 => Some((20, 16, 28)),
                    0 if !(3.0..=CAR - 3.0).contains(&part) => None,
                    0 | 1 => Some((74, 70, 92)),
                    4..=14 if window => (!over).then_some(mix(light, (190, 130, 90), (row - 4) as f32 / 14.0)),
                    3 | 15 if window => Some((168, 118, 70)),
                    17 | 18 => Some((232, 196, 120)),
                    24.. => ((part as i32 / 4) % 2 == 0).then_some((22, 18, 32)),
                    _ if row > 18 => Some((104, 40, 58)),
                    _ => Some((142, 54, 70)),
                };
                if let Some(color) = color {
                    scene.dot(x as f32, y as f32, color, 1.0);
                }
            }
        }
    };
    body(scene, false);
    if you_are_in_it {
        // The two of you at the windows in the middle of the picture, and Lint between you.
        let first = (((wide / 2.0 + 8.0) / 17.0).floor() * 17.0).max(17.0);
        let seat = |n: f32| {
            let on = first + n * 17.0;
            let (part, _) = inside(on);
            on - part + 6.0 + ((part - 6.0) / 17.0).floor().clamp(0.0, 2.0) * 17.0 + 6.5
        };
        let (a, b) = (seat(0.0), seat(1.0));
        let b = if b == a { a + 17.0 } else { b };
        let real = std::mem::replace(&mut scene.ground, top + 21.0);
        let nod = (scene.clock * 3.0).sin().max(0.0);
        scene.hero("body-stand", nose.floor() + a, 0.0, Gaze::Ahead, nod);
        as_wren(scene, |scene| scene.hero("body-stand", nose.floor() + b, 0.0, Gaze::Left, 1.0 - nod));
        scene.ground = real;
        body(scene, true);
        // Lint would rather fly next to it, and look in.
        let sways = (scene.clock * 1.7).sin();
        scene.moth(nose.floor() + b + 14.0 + sways * 2.0, top + 9.0 + (scene.clock * 3.1).sin(), true);
    }
    // Its light on the platform.
    for x in nose.max(0.0) as i32..(nose + long).min(wide) as i32 {
        if inside(x as f32 - nose.floor()).1 {
            scene.dot(x as f32, bottom + 2.0, mix(light, NIGHT, 0.5), 0.4);
        }
    }
}

/// "10 floors, 60 ideas, 151 monsters, and 12 hours 30 minutes".
pub fn numbers(game: &Game) -> String {
    let ideas = game.floors.iter().flat_map(|f| &f.lessons).filter(|l| game.save.read.contains(&l.id)).count();
    let beaten = game.floors.iter().flat_map(|f| &f.fights).filter(|f| game.save.beaten.contains_key(&f.id)).count();
    format!("{} floors, {ideas} ideas and {beaten} monsters, in {}", game.floors.len(), crate::rank::time(game.save.played))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Stars;
    use crate::rng::Rng;

    #[test]
    fn it_can_be_drawn_in_every_size_and_at_every_moment() {
        let mut game = Game::new(None, Rng::new(1)).unwrap();
        game.enter_floor(game.floors.len());
        let ids: Vec<String> = game.floors.iter().flat_map(|f| &f.fights).map(|f| f.id.clone()).collect();
        for beaten in [false, true] {
            if beaten {
                ids.iter().for_each(|id| {
                    game.save.beaten.insert(id.clone(), Stars::default());
                });
            }
            for (w, h) in [(80, 18), (116, 24), (200, 50)] {
                let area = Rect::new(0, 0, w, h);
                for part in Part::ALL {
                    let mut pictures = Vec::new();
                    for i in 0..12 {
                        game.clock = i as f32 * 0.8;
                        let mut buf = Buffer::empty(area);
                        draw(&game, &mut buf, area, part, i as f32 * 0.8);
                        pictures.push(buf);
                    }
                    assert!(pictures.windows(2).all(|p| p[0] != p[1]), "{part:?} stands still");
                }
            }
        }
        let numbers = numbers(&game);
        assert!(numbers.starts_with("10 floors") && numbers.contains(&format!("{} monsters", ids.len())), "{numbers}");
    }

    #[test]
    fn there_is_a_picture_for_each_page() {
        let game = Game::new(None, Rng::new(1)).unwrap();
        assert_eq!(game.floors.last().unwrap().ending.len(), Part::ALL.len());
        assert!(game.floors.iter().rev().skip(1).all(|f| f.ending.is_empty()), "only the last floor has an end");
    }
}
