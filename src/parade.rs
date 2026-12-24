//! Pictures without any rules: the hall that a floor begins with, and the chase on the first screen.
//!
//! Nobody can lose here, and nothing is remembered. Everything you see follows from the clock
//! alone: tell it what time it is, and it knows where everybody stands. That makes it very short,
//! and you can jump to any moment of it.

use crate::content::Role;
use crate::game::Game;
use crate::moves;
use crate::pixels::{Canvas, Place, Rgb, Sprite, mix};
use crate::scenery::Scenery;
use crate::scrap;
use crate::shade::Gaze;
use crate::stage::Look;
use ratatui::{buffer::Buffer, layout::Rect};
use std::f32::consts::PI;

const NIGHT: Rgb = (16, 12, 22);

/// How many dots per second everybody runs.
const SPEED: f32 = 26.0;
/// From one monster to the next one.
const GAP: f32 = 19.0;
/// How long the hall stays empty before somebody comes.
const PAUSE: f32 = 1.2;

/// A wall and a piece of ground, lit by a few lamps, with darkness above. `scale` is how big a dot is, and
/// `reach` how far a lamp shines, as a part of the whole width.
pub fn hall(canvas: &mut Canvas, scenery: Scenery, lamps: &[(f32, f32)], reach: f32, scale: f32, clock: f32) {
    let (w, h) = (canvas.w as f32, canvas.h as f32);
    let ground = h - scale * 2.0;
    let clock = crate::closeup::flicker(clock);
    let flicker = 1.0 + (clock * 5.0).sin() * 0.03 + (clock * 11.3).sin() * 0.02;
    for y in 0..canvas.h {
        for x in 0..canvas.w {
            let (fx, fy) = (x as f32, y as f32);
            let glow = lamps
                .iter()
                .map(|(lx, ly)| {
                    let (dx, dy) = ((fx - lx) / (w * reach), (fy - ly) / (h * 1.1));
                    (1.0 - (dx * dx + dy * dy).sqrt()).max(0.0) * flicker
                })
                .fold(0.0, f32::max);
            let color = scenery.dot(fx / scale, fy / scale, ground / scale, glow, clock);
            // It comes out of the darkness, so that there's no hard edge under the text.
            let up = (fy / (h * 0.45)).min(1.0) * (fx.min(w - fx) / (w * 0.12)).clamp(0.0, 1.0);
            canvas.put(x, y, mix(NIGHT, color, up * up));
        }
    }
}

/// The wall of the floor you're about to walk into, in the light of the one who shows you around.
pub fn draw_arrival(game: &Game, buf: &mut Buffer, area: Rect) {
    let mut canvas = Canvas::new(area);
    let clock = game.clock;
    let middle = (canvas.w as f32 / 2.0, canvas.h as f32 * 0.55 + (clock * 2.4).sin() * 1.4);
    hall(&mut canvas, game.floor().scenery, &[middle], 0.34, 1.0, clock);
    if let Some(lint) = game.sprites.get("lint") {
        let place = Place::new(middle.0, (middle.1 + lint.height as f32 / 2.0).round(), 1.0);
        canvas.outline(lint, place, 0.5);
        canvas.sprite(lint, place, &|c| game.look().repaint(c));
    }
    canvas.show(buf, area);
}

/// Who runs across the first screen this time: only monsters from floors you've been to.
fn runners(game: &Game, round: u32, high: usize) -> Vec<&Sprite> {
    let reached = game.save.dungeon.as_ref().map_or(1, |d| d.floor);
    let floor = 1 + round as usize % reached;
    let mut names: Vec<&str> = scrap::mobs(floor).to_vec();
    if let Some(floor) = game.floors.get(floor - 1) {
        names.extend(floor.fights.iter().filter(|f| f.role != Role::Boss).map(|f| f.sprite.as_str()));
    }
    let mut all: Vec<&Sprite> = names.iter().filter_map(|n| game.sprites.get(*n)).filter(|s| s.height <= high && s.width <= 20).collect();
    let mut roll = round.wrapping_mul(2654435761) ^ 0x5bd1e995;
    let mut chosen = Vec::new();
    while chosen.len() < 4 && !all.is_empty() {
        roll = roll.wrapping_mul(1103515245).wrapping_add(12345);
        chosen.push(all.swap_remove((roll >> 16) as usize % all.len()));
    }
    chosen
}

/// Somebody runs through the hall with monsters behind them. A moment later they all come back, and
/// now it's the other way round.
pub fn draw_chase(game: &Game, buf: &mut Buffer, area: Rect) {
    let mut canvas = Canvas::new(area);
    let scale = if canvas.h >= 42 { 2.0 } else { 1.0 };
    let clock = game.clock;
    // How wide the hall is and how long everybody needs, counted in dots.
    let wide = canvas.w as f32 / scale;
    let once = (wide + GAP * 5.0 + 24.0) / SPEED + PAUSE;
    let round = (clock / (once * 2.0)) as u32;
    let t = clock % (once * 2.0);
    let back = t >= once;
    let gone = (if back { t - once } else { t } - PAUSE).max(0.0) * SPEED;
    // The first one comes in from the left, or from the right on the way back.
    let at = |place: f32| {
        let along = gone - place * GAP - 12.0;
        if back { wide - along } else { along }
    };
    let monsters = runners(game, round, (canvas.h as f32 / scale) as usize - 3);
    // On the way back the monsters are in front, and they have reason to be.
    let hero = if back { monsters.len() as f32 + 0.3 } else { 0.0 };
    let torches = [canvas.w as f32 * 0.22, canvas.w as f32 * 0.78];
    let high = canvas.h as f32 * 0.4;
    let mut look = game.look();
    if game.save.hero.is_empty() {
        // Nobody has fallen in yet, so it could be either of them.
        look.head = if round.is_multiple_of(2) { "head-her" } else { "head-him" }.into();
    }
    let lamps = [(torches[0], high), (torches[1], high), ((at(hero) / 3.0).round() * 3.0 * scale, canvas.h as f32 * 0.7)];
    hall(&mut canvas, look.scenery, &lamps, 0.34, scale, clock);
    for (i, x) in torches.into_iter().enumerate() {
        torch(&mut canvas, (x, high), scale, clock + i as f32 * 2.3);
    }
    for (i, sprite) in monsters.iter().enumerate() {
        let place = if back { i as f32 } else { i as f32 + 1.3 };
        // Everybody hops along at their own pace.
        let own = clock * (8.5 + i as f32 * 0.7) + i as f32 * 1.9;
        let hop = own.sin().abs();
        let x = at(place) * scale;
        let ground = canvas.h as f32 - scale;
        let mut stands = Place::new(x, ground - (hop * 3.0 * scale).round(), scale);
        stands.lean = if back { -0.12 } else { 0.12 };
        stands.tall = 1.0 - moves::smooth((0.25 - hop) / 0.25) * 0.12;
        shadow(&mut canvas, x, ground, sprite.width as f32 * 0.4 * scale);
        // They look where they run, and when they run away they look back.
        let looking = sprite.looking(if back { Gaze::Ahead } else { Gaze::Left });
        let looking = if back { looking } else { looking.flipped() };
        canvas.outline(&looking, stands, 0.45);
        canvas.sprite(&looking, stands, &|c| c);
    }
    draw_runner(game, &look, &mut canvas, at(hero) * scale, scale, back);
    canvas.show(buf, area);
}

fn draw_runner(game: &Game, look: &Look, canvas: &mut Canvas, x: f32, scale: f32, back: bool) {
    let clock = game.clock;
    let stride = clock * 7.0;
    let step = stride as i32 % 2 == 0;
    let (Some(body), Some(head)) = (game.sprites.get(if step { "body-step" } else { "body-stand" }), game.sprites.get(&look.head)) else { return };
    let side = if back { -1.0 } else { 1.0 };
    let turn = |s: &Sprite| if back { s.flipped() } else { s.clone() };
    let repaint = |c: Rgb| look.repaint(c);
    let hop = if step { scale } else { 0.0 };
    let ground = canvas.h as f32 - scale - hop;
    shadow(canvas, x, canvas.h as f32 - scale, 5.0 * scale);
    let neck = ground - body.height as f32 * scale;
    for i in 0..7 {
        let wave = (clock * 13.0 + i as f32 * 0.9).sin() * (0.3 + i as f32 * 0.2);
        canvas.dot(x - side * (3.0 + i as f32) * scale, neck + (0.6 + wave) * scale, scale, repaint(if i < 6 { (240, 180, 74) } else { (189, 127, 98) }), 1.0);
    }
    let (body, head) = (turn(body), turn(head));
    let hat = look.hat.as_ref().and_then(|h| game.sprites.get(h)).map(turn);
    let (stands, top) = (Place::new(x, ground, scale), Place::new(x, neck, scale));
    canvas.outline(&body, stands, 0.5);
    canvas.outline(&head, top, 0.5);
    canvas.sprite(&body, stands, &repaint);
    canvas.sprite(&head, top, &repaint);
    if let Some(hat) = &hat {
        canvas.sprite(hat, top, &repaint);
    }
    // On the way back the sword is up. Before that it only gets in the way.
    let shoulder = (x + side * 1.5 * scale, neck + 2.5 * scale);
    let (hand, angle) = if back { ((2.5, -2.5), -1.25 + (clock * 11.0).sin() * 0.25) } else { ((-3.5, 2.0), 2.7 + (clock * 14.0).sin() * 0.15) };
    let palm = (shoulder.0 + side * hand.0 * scale, shoulder.1 + hand.1 * scale);
    if let Some(weapon) = game.sprites.get(&look.weapon) {
        let angle = if back { PI - angle } else { angle };
        canvas.turned(weapon, (1.5, weapon.height as f32 / 2.0), palm, angle, scale, &repaint);
    }
    canvas.line(shoulder, palm, 1.8 * scale, repaint((44, 90, 94)));
    canvas.dot(palm.0, palm.1, 1.8 * scale, (234, 182, 142), 1.0);
    if let Some(moth) = game.sprites.get(if (clock * 14.0).sin() > 0.0 { "moth-up" } else { "moth-down" }) {
        let up = (15.0 + (clock * 2.1).sin() * 1.5) * scale;
        canvas.sprite(moth, Place::new(x + side * (9.0 + (clock * 1.3).sin() * 2.0) * scale, (ground - up).max(4.0 * scale), scale), &repaint);
    }
}

fn shadow(canvas: &mut Canvas, x: f32, y: f32, half: f32) {
    for px in (x - half) as i32..=(x + half) as i32 {
        let away = ((px as f32 - x) / half).abs();
        canvas.blend(px, y as i32, (6, 4, 10), 0.6 - away * 0.3);
        canvas.blend(px, y as i32 - 1, (6, 4, 10), 0.35 - away * 0.2);
    }
}

pub fn torch(canvas: &mut Canvas, at: (f32, f32), scale: f32, clock: f32) {
    let snap = |v: f32| (v / scale).round() * scale;
    let (x, y) = (snap(at.0), snap(at.1));
    let mut dot = |dx: f32, dy: f32, color: Rgb| canvas.dot(x + dx * scale, y + dy * scale, scale, color, 1.0);
    for dy in 1..4 {
        dot(0.0, dy as f32, (104, 66, 44));
    }
    let t = clock * 9.0;
    let tip = ((t * 0.8).sin() * 0.9).round();
    for (dx, dy, color) in [
        (-1.0, 0.0, (226, 92, 48)),
        (1.0, 0.0, (226, 92, 48)),
        (0.0, 0.0, (248, 200, 90)),
        (-1.0, -1.0, (242, 145, 61)),
        (1.0, -1.0, (242, 145, 61)),
        (0.0, -1.0, (255, 236, 150)),
        (tip * 0.5, -2.0, (248, 200, 90)),
    ] {
        dot(dx, dy, color);
    }
    if (t * 1.7).sin() > -0.2 {
        dot(tip, -3.0, (242, 145, 61));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    #[test]
    fn it_can_be_drawn_at_any_moment_and_in_any_window() {
        let mut game = Game::new(None, Rng::new(1)).unwrap();
        for floor in 1..=game.floors.len() {
            game.enter_floor(floor);
            for (width, height) in [(80, 10), (110, 11), (200, 22), (300, 22)] {
                let area = Rect::new(0, 0, width, height);
                for moment in 0..60 {
                    game.clock = moment as f32 * 0.71;
                    let mut buf = Buffer::empty(area);
                    draw_chase(&game, &mut buf, area);
                    draw_arrival(&game, &mut buf, area);
                }
            }
        }
    }

    /// The first screen doesn't tell you what waits further down.
    #[test]
    fn only_monsters_from_floors_you_know_run_along() {
        let mut game = Game::new(None, Rng::new(1)).unwrap();
        let of = |game: &Game, floor: usize| {
            let own = game.floors[floor - 1].fights.iter().map(|f| f.sprite.clone());
            own.chain(scrap::mobs(floor).iter().map(|m| m.to_string())).collect::<Vec<_>>()
        };
        for reached in 1..=game.floors.len() {
            game.enter_floor(reached);
            let known: Vec<String> = (1..=reached).flat_map(|floor| of(&game, floor)).collect();
            for round in 0..40 {
                let all = runners(&game, round, 19);
                assert_eq!(all.len(), 4, "a chase needs a crowd");
                for sprite in all {
                    let is_known = known.iter().any(|name| game.sprites.get(name).is_some_and(|s| std::ptr::eq(s, sprite)));
                    assert!(is_known, "somebody from further down runs along on floor {reached}");
                }
            }
        }
    }
}
