//! What you get for it: a medal when they call you something new, and stars after a fight.
//!
//! Both are only there to look at. But a reward that you see arrive is a better reward than one that's written down.

use crate::friends::{beaten, stands};
use crate::game::Game;
use crate::lamps;
use crate::moves::smooth;
use crate::parade::hall;
use crate::pixels::{Canvas, Rgb, mix};
use crate::scene::Scene;
use crate::shade::Gaze;
use crate::sound::{Mood, Noise, Play, Throat};
use ratatui::{buffer::Buffer, layout::Rect};
use std::f32::consts::PI;

/// When the medal is around your neck, in seconds. After that everybody goes wild.
pub const LANDS: f32 = 2.4;

/// The colour of a box on the screen.
pub const BOX: Rgb = (24, 19, 32);

/// One metal for each floor. After the last one it starts again with copper.
const METALS: [Rgb; 10] = [
    (206, 124, 76),
    (198, 206, 222),
    (246, 200, 84),
    (98, 200, 134),
    (232, 88, 98),
    (182, 124, 236),
    (100, 154, 244),
    (246, 238, 230),
    (244, 150, 196),
    (112, 226, 232),
];

pub struct Medal {
    pub metal: Rgb,
    ribbon: Rgb,
    /// As many dots as there are ranks on this floor up to this one.
    marks: usize,
}

/// The medal for a rank, counted from 1. The ribbon is as red, blue or green as the floor's walls.
pub fn medal(game: &Game, rank: usize) -> Medal {
    let mut left = rank.max(1);
    let last = game.floors.len() - 1;
    let (at, floor) = game
        .floors
        .iter()
        .enumerate()
        .find(|(_, floor)| {
            let here = left <= floor.ranks.len();
            left -= if here { 0 } else { floor.ranks.len() };
            here
        })
        .unwrap_or((last, &game.floors[last]));
    Medal { metal: METALS[at % METALS.len()], ribbon: mix(floor.scenery.stone, (255, 255, 255), 0.1), marks: left }
}

/// One dot of the round part, `far` from its middle at most `half`.
fn disc(medal: &Medal, dx: i32, dy: i32, half: f32, shine: f32) -> Option<Rgb> {
    let away = ((dx * dx + dy * dy) as f32).sqrt();
    if away > half + 0.35 {
        return None;
    }
    let marked = half > 3.0
        // Like on dice, because two dots side by side look at you.
        && match medal.marks {
            1 => (dx, dy) == (0, 0),
            2 => dx == -dy && dx.abs() == 1,
            3 => dx == -dy && dx % 2 == 0,
            _ => dx.abs() == 1 && dy.abs() == 1,
        };
    let slope = (dx + dy) as f32 / (half * 2.0);
    let color = match () {
        _ if marked => mix(medal.metal, (40, 20, 30), 0.62),
        _ if away > half - 0.7 => mix(medal.metal, (40, 20, 30), 0.3 + slope * 0.2),
        _ => mix(medal.metal, if slope < 0.0 { (255, 255, 255) } else { (40, 20, 30) }, slope.abs() * 0.55),
    };
    // A bit of light that wanders over it.
    let gleam = (1.0 - ((dx - dy) as f32 - shine).abs()).max(0.0);
    Some(mix(color, (255, 255, 255), gleam * 0.75))
}

/// On its ribbon, with the middle of the disc at `at`. `swing` moves the disc and leaves the hand that holds it.
fn hanging(scene: &mut Scene, medal: &Medal, at: (f32, f32), swing: f32) {
    let (x, y) = ((at.0 + swing).round(), at.1.round());
    let dark = mix(medal.ribbon, (20, 10, 26), 0.35);
    scene.line((at.0 - 0.5, y - 11.0), (x - 1.5, y - 4.0), 1.6, medal.ribbon);
    scene.line((at.0 + 0.5, y - 11.0), (x + 1.5, y - 4.0), 1.6, dark);
    let shine = (scene.clock * 1.6).fract() * 30.0 - 10.0;
    for (dy, dx) in (-4..=4).flat_map(|dy| (-4..=4).map(move |dx| (dy, dx))) {
        if let Some(color) = disc(medal, dx, dy, 4.0, shine) {
            scene.dot(x + dx as f32, y + dy as f32, color, 1.0);
        }
    }
}

/// Around your neck, which is at `neck`.
fn worn(scene: &mut Scene, medal: &Medal, x: f32, neck: f32) {
    for (dx, dy) in [(-3, 1), (-2, 2), (-1, 3), (4, 1), (3, 2), (2, 3)] {
        scene.dot(x + dx as f32, neck + dy as f32, medal.ribbon, 1.0);
    }
    let shine = (scene.clock * 0.7).fract() * 16.0 - 5.0;
    for (dy, dx) in (-2..=2).flat_map(|dy| (-2..=2).map(move |dx| (dy, dx))) {
        if let Some(color) = disc(medal, dx, dy, 2.0, shine) {
            scene.dot(x + 0.5 + dx as f32, neck + 5.0 + dy as f32, color, 1.0);
        }
    }
}

/// Only the medal, as big as there's room for it. For the notebook.
pub fn draw_medal(game: &Game, buf: &mut Buffer, area: Rect, rank: usize) {
    let mut scene = Scene::new(game, area, 24);
    scene.canvas = Canvas::on(area, BOX);
    let middle = (scene.canvas.w as f32 / scene.scale / 2.0).floor();
    let medal = medal(game, rank);
    let swing = (scene.clock * 1.3).sin() * 1.6;
    hanging(&mut scene, &medal, (middle, 14.0), swing);
    scene.canvas.show(buf, area);
}

/// Who's watching: first those from this floor, one to the left, one to the right.
fn watch(game: &Game, wide: f32) -> Vec<(f32, &str)> {
    let middle = (wide / 2.0).floor();
    let (mut left, mut right) = (middle - 16.0, middle + 17.0);
    let mut all = Vec::new();
    for name in beaten(game) {
        let half = game.sprites.get(name).map_or(8.0, |s| s.width as f32 / 2.0);
        let to_left = middle - left <= right - middle;
        let x = if to_left { left - half } else { right + half };
        if x < -2.0 || x > wide + 2.0 || all.len() == 12 {
            break;
        }
        if to_left { left -= half * 2.0 + 1.0 } else { right += half * 2.0 + 1.0 }
        all.push((x.floor(), name));
    }
    all
}

/// How wide the picture is, in dots.
pub fn wide(area: Rect) -> f32 {
    let scale = (area.height as i32 * 2 / 30).max(1);
    area.width as f32 / scale as f32
}

/// They gather around you, and Lint flies in with something that's heavier than Lint.
pub fn ceremony(game: &Game, buf: &mut Buffer, area: Rect, t: f32) {
    let mut scene = Scene::new(game, area, 30);
    let (wide, clock, ground) = (scene.canvas.w as f32 / scene.scale, scene.clock, scene.ground);
    let middle = (wide / 2.0).floor();
    let wild = ((t - LANDS) / 0.3).clamp(0.0, 1.0);
    let scenery = scene.look.scenery;
    let lamps = [0.2, 0.8].map(|part| (scenery.lamp_near(wide * part), ground * 0.35));
    let light = [lamps[0], lamps[1], (middle, ground * 0.5)].map(|(x, y)| (x * scene.scale, y * scene.scale));
    hall(&mut scene.canvas, scenery, &light, 0.34 + wild * 0.16, scene.scale, clock);
    for lamp in &light[..2] {
        lamps::draw(&mut scene.canvas, scenery.wall, *lamp, scene.scale, clock);
    }
    rays(&mut scene, (middle, ground - 12.0), wild);

    for (i, (x, name)) in watch(game, wide).into_iter().enumerate() {
        // First they can hardly wait, and then they don't have to.
        let own = i as f32 * 1.7;
        let waits = ((t * 5.0 + own).sin() - 0.8).max(0.0) * 5.0;
        let cheers = (t * 8.0 + own).sin().max(0.0) * 4.0 * wild * (0.6 + 0.4 * (t * 0.7 + own).sin().abs());
        let gaze = if wild == 0.0 && t > 0.9 { Gaze::Up } else if x > middle { Gaze::Left } else { Gaze::Ahead };
        stands(&mut scene, name, (x, ground), waits.max(cheers).round(), 0.12 * (1.0 - wild), gaze);
    }

    let medal = medal(game, game.rank());
    let hop = if t > LANDS + 0.25 { ((t - LANDS) * 7.0).sin().max(0.0) * 3.0 * (1.0 - ((t - LANDS - 2.4) / 2.0).clamp(0.0, 0.7)) } else { 0.0 };
    let gaze = if (0.8..LANDS).contains(&t) { Gaze::Up } else { Gaze::Ahead };
    // You bend your head for it, a little.
    let nod = if (LANDS - 0.35..LANDS + 0.1).contains(&t) { 1.0 } else { 0.0 };
    let neck = scene.hero("body-stand", middle, hop.round(), gaze, nod);
    if wild > 0.0 {
        worn(&mut scene, &medal, middle, neck);
        let hand = (middle + 5.0, neck - 3.0 + 6.0 * (1.0 - wild));
        scene.blade(hand, -1.45);
        scene.arm(neck, middle, hand);
    } else {
        scene.arm(neck, middle, (middle + 4.0, neck + 7.0));
    }

    // It's heavy, so Lint goes up and down on the way.
    let part = smooth((t / (LANDS - 0.1)).min(1.0));
    let (from, to) = ((wide * 0.5 + 34.0, -4.0), (middle + 0.5, neck - 10.0));
    let sags = ((t * 5.0).sin() * 1.8 + 1.0) * (1.0 - part);
    let at = (from.0 + (to.0 - from.0) * part, from.1 + (to.1 - from.1) * part + sags);
    if wild == 0.0 {
        hanging(&mut scene, &medal, (at.0, at.1 + 12.0), (t * 6.0).sin() * 2.2 * (1.0 - part));
        scene.moth(at.0, at.1, true);
    } else {
        let free = t - LANDS;
        // Free again! That needs a loop or two.
        let around = (free * 2.2).min(PI * 4.0);
        let wide = 12.0 * (free * 2.0).min(1.0);
        scene.moth(middle + around.sin() * wide, neck - 9.0 - around.sin().abs() * 2.0 + (clock * 2.3).sin(), true);
    }
    let flash = (1.0 - (t - LANDS).abs() * 5.0).max(0.0);
    for (dy, dx) in (-7..=7).flat_map(|dy| (-7..=7).map(move |dx| (dy, dx))) {
        let away = ((dx * dx + dy * dy) as f32).sqrt() / 7.0;
        scene.dot(middle + dx as f32, neck + 5.0 + dy as f32, (255, 250, 220), (1.0 - away).max(0.0) * flash);
    }
    scene.canvas.show(buf, area);
}

/// Light behind you that turns slowly.
fn rays(scene: &mut Scene, at: (f32, f32), amount: f32) {
    if amount == 0.0 {
        return;
    }
    for (dy, dx) in (-22..=14).flat_map(|dy| (-26..=26).map(move |dx| (dy, dx))) {
        let away = ((dx * dx + dy * dy) as f32).sqrt() / 26.0;
        let ray = ((dy as f32).atan2(dx as f32) * 8.0 + scene.clock * 0.9).sin() * 0.5 + 0.5;
        scene.dot(at.0 + dx as f32, at.1 + dy as f32, (255, 222, 130), (1.0 - away).max(0.0) * (0.06 + ray * 0.24) * amount);
    }
}

/// What there is to hear, and when.
pub fn noises(game: &Game, wide: f32) -> Vec<(f32, Play)> {
    let mut all: Vec<(f32, Play)> = vec![
        (0.2, Noise::Lint(0).into()),
        (LANDS - 1.3, Noise::DrumRoll.loud(0.6)),
        (LANDS, Noise::Treasure.loud(1.0).pitch(1.122)),
        (LANDS + 0.1, Noise::Shard.loud(0.6)),
        (LANDS + 0.4, Noise::Applause.loud(0.7)),
        (LANDS + 0.9, Noise::Lint(2).into()),
    ];
    let middle = wide / 2.0;
    for (i, (x, name)) in watch(game, wide).into_iter().take(5).enumerate() {
        let side = ((x - middle) / middle).clamp(-0.8, 0.8);
        all.push((LANDS + 0.35 + i as f32 * 0.31, Noise::Voice(Throat::of(name, false), Mood::Hello).loud(0.5).side(side)));
    }
    all
}

/// A star of the big kind, in a square of 9.
const STAR: [&str; 9] = ["....#....", "....#....", "...###...", "#########", ".#######.", "..#####..", "..#####..", ".###.###.", ".#.....#."];
/// Seconds from one star to the next.
const NEXT: f32 = 0.38;
/// How much room three of them need, in cells.
pub const STARS_WIDE: u16 = 33;
pub const STARS_HIGH: u16 = 5;

/// Three stars that land one after the other. The ones you haven't got stay dark.
pub fn stars(buf: &mut Buffer, area: Rect, got: [bool; 3], since: f32, clock: f32) {
    let mut canvas = Canvas::on(area, BOX);
    for (i, got) in got.into_iter().enumerate() {
        let middle = (5.5 + i as f32 * 11.0, 5.0);
        let age = since - 0.15 - i as f32 * NEXT;
        // It comes from above, big, and settles.
        let big = if age < 0.0 { 0.0 } else { 1.0 + (1.0 - age / 0.16).max(0.0) * 0.9 };
        let grey = !got || age < 0.0;
        let size = if grey { 1.0 } else { big };
        for y in 0..canvas.h {
            for x in 0..canvas.w {
                let (dx, dy) = ((x as f32 + 0.5 - middle.0) / size + 4.5, (y as f32 + 0.5 - middle.1) / size + 4.5);
                let on = |dx: i32, dy: i32| usize::try_from(dy).ok().and_then(|y| STAR.get(y)).and_then(|row| row.as_bytes().get(usize::try_from(dx).ok()?)).is_some_and(|c| *c == b'#');
                let (cx, cy) = (dx.floor() as i32, dy.floor() as i32);
                if !on(cx, cy) {
                    continue;
                }
                let color = if grey {
                    (52, 44, 64)
                } else {
                    let slope = (dx + dy) / 9.0 - 1.0;
                    let gold = mix((248, 206, 92), if slope < 0.0 { (255, 250, 214) } else { (196, 112, 44) }, slope.abs() * 0.8);
                    let gleam = (1.0 - (dx - dy - ((clock * 0.45 + i as f32 * 0.1).fract() * 60.0 - 12.0)).abs() / 1.5).max(0.0);
                    mix(gold, (255, 255, 255), gleam.max((1.0 - age * 4.0).max(0.0)) * 0.85)
                };
                canvas.put(x, y, color);
            }
        }
    }
    canvas.show(buf, area);
}

/// What you hear between two pictures while the stars land.
pub fn chimes(got: [bool; 3], from: f32, to: f32) -> Option<Play> {
    (0..3).find(|i| (from..to).contains(&(0.15 + *i as f32 * NEXT + 0.05))).map(|i| {
        let first = got[..i].iter().filter(|g| **g).count() as u8;
        if got[i] { Noise::Right(first * 2 + 2).loud(0.9) } else { Noise::Tick.loud(1.0).pitch(0.6) }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    #[test]
    fn every_rank_has_a_medal_of_its_own() {
        let game = Game::new(None, Rng::new(1)).unwrap();
        let all: Vec<_> = (1..=game.ranks().len()).map(|n| medal(&game, n)).map(|m| (m.metal, m.marks)).collect();
        for (i, one) in all.iter().enumerate() {
            assert!(!all[..i].contains(one), "rank {} looks like one before it", i + 1);
        }
        assert_eq!(all[0].1, 1);
    }

    #[test]
    fn the_ceremony_fits_into_every_window() {
        let mut game = Game::new(None, Rng::new(1)).unwrap();
        for floor in 1..=game.floors.len() {
            game.enter_floor(floor);
            for fight in game.floor().fights.clone() {
                game.save.beaten.insert(fight.id, Default::default());
            }
            for (w, h) in [(80, 15), (110, 23), (240, 60)] {
                let area = Rect::new(0, 0, w, h);
                let mut before = None;
                for moment in 0..24 {
                    let mut buf = Buffer::empty(area);
                    ceremony(&game, &mut buf, area, moment as f32 * 0.25);
                    assert_ne!(before.as_ref(), Some(&buf), "nothing happens at {moment}");
                    before = Some(buf);
                }
            }
        }
    }

    #[test]
    fn stars_land_one_after_the_other_and_each_is_heard_once() {
        let heard: Vec<Play> = (0..60).filter_map(|i| chimes([true, false, true], i as f32 * 0.033, (i + 1) as f32 * 0.033)).collect();
        assert_eq!(heard.len(), 3);
        assert!(matches!((heard[0].noise, heard[1].noise, heard[2].noise), (Noise::Right(2), Noise::Tick, Noise::Right(4))));
        let area = Rect::new(0, 0, STARS_WIDE, STARS_HIGH);
        let count = |since: f32| {
            let mut buf = Buffer::empty(area);
            stars(&mut buf, area, [true; 3], since, 0.0);
            let bright = |c: ratatui::style::Color| matches!(c, ratatui::style::Color::Rgb(r, ..) if r > 150);
            buf.content().iter().filter(|c| bright(c.fg) || bright(c.bg)).count()
        };
        assert_eq!(count(0.0), 0);
        assert!(count(0.4) > 10 && count(0.8) > count(0.4) && count(2.0) > count(0.8));
    }
}
