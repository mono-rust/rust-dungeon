//! How something new gets into your hands. What you make in the forge comes from the anvil, and everything else comes
//! out of a chest. Two films made of a function, like the ones at the fire.

use crate::content::{Gear, Slot};
use crate::game::Game;
use crate::moves::smooth;
use crate::lamps;
use crate::parade::hall;
use crate::pixels::{Rgb, Sprite, mix};
use crate::scene::Scene;
use crate::shade::Gaze;
use crate::sound::{Noise, Play};
use crate::stage::Look;
use ratatui::{buffer::Buffer, layout::Rect};
use std::f32::consts::PI;

/// When a film is over.
pub const OVER: f32 = 4.2;
/// When the hammer comes down.
const BLOWS: [f32; 3] = [0.6, 1.15, 1.7];
/// Into the water, and out again.
const DIPS: f32 = 2.45;
const COMES: f32 = 2.95;
/// When the lid flies open.
const OPENS: f32 = 1.5;
const HOT: Rgb = (255, 226, 140);
const RED: Rgb = (232, 96, 44);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Find {
    /// By you, with a hammer. Paper hats too.
    Made,
    /// In a chest.
    Found,
}

impl Find {
    pub fn of(piece: &Gear) -> Self {
        if piece.from == "forge" { Self::Made } else { Self::Found }
    }

    pub fn noises(self) -> Vec<(f32, Play)> {
        match self {
            Self::Made => {
                let mut all: Vec<(f32, Play)> = BLOWS.iter().enumerate().map(|(i, t)| (*t, Noise::Anvil.loud(0.9).pitch(0.9 + i as f32 * 0.1))).collect();
                all.extend([(0.05, Noise::Fire.loud(0.5)), (1.95, Noise::Swing.loud(0.5).pitch(1.3)), (DIPS, Noise::Sizzle.loud(1.2)), (DIPS + 0.02, Noise::Pop.loud(0.7).pitch(0.5)), (COMES, Noise::Treasure.into())]);
                all
            }
            Self::Found => vec![
                (0.15, Noise::Step(0).into()),
                (0.45, Noise::Step(1).into()),
                (0.75, Noise::Step(2).into()),
                (1.0, Noise::Bump.loud(0.6).pitch(1.4)),
                (1.2, Noise::Bump.loud(0.7).pitch(1.5)),
                (OPENS - 0.05, Noise::Door.loud(0.8).pitch(1.3)),
                (OPENS, Noise::Treasure.into()),
            ],
        }
    }
}

/// The part of a picture that has something in it. Hats bring a lot of air along, because they fit over a head.
fn filled(sprite: &Sprite) -> (f32, f32) {
    let (w, h) = (sprite.width as i32, sprite.height as i32);
    let column = |x: &i32| (0..h).any(|y| sprite.at(*x, y).is_some());
    let row = |y: &i32| (0..w).any(|x| sprite.at(x, *y).is_some());
    let (left, right) = ((0..w).find(column).unwrap_or(0), (0..w).rev().find(column).unwrap_or(w - 1));
    let low = (0..h).rev().find(row).unwrap_or(h - 1);
    ((left + right + 1 - w) as f32 / 2.0, (h - 1 - low) as f32)
}

/// The new piece. `hot` goes from 0 to 1, and `flat` is how tall it is: 1 when it's finished.
fn draw_piece(scene: &mut Scene, piece: &Gear, look: &Look, (x, y): (f32, f32), flat: f32, hot: f32) {
    let flutters = (scene.clock * 14.0).sin() > 0.0;
    let name = match piece.slot {
        Slot::Coat => "find-coat",
        Slot::Scarf => "find-cape",
        Slot::Hair => "find-wig",
        Slot::Lint => if flutters { "moth-up" } else { "moth-down" },
        Slot::Weapon | Slot::Shield | Slot::Head => piece.sprite.as_str(),
    };
    let Some(sprite) = scene.game.sprites.get(name) else { return };
    let (off, air) = filled(sprite);
    let mut place = scene.place(x - off, y + air * flat);
    place.tall = flat;
    place.wide = 1.0 + (1.0 - flat) * 0.25;
    place.tint = (mix(RED, HOT, hot), if hot > 0.0 { 0.55 + hot * 0.4 } else { 0.0 });
    scene.canvas.outline(sprite, place, 0.6);
    scene.canvas.sprite(sprite, place, &|c| look.repaint(c));
}

pub fn draw(game: &Game, buf: &mut Buffer, area: Rect, piece: &Gear, t: f32) {
    let mut scene = Scene::new(game, area, 27);
    let look = game.look_with(piece);
    match Find::of(piece) {
        Find::Made => made(&mut scene, piece, &look, t),
        Find::Found => found(&mut scene, piece, &look, t),
    }
    scene.canvas.show(buf, area);
}

fn middle(scene: &Scene) -> f32 {
    (scene.canvas.w as f32 / scene.scale / 2.0).floor()
}

fn made(scene: &mut Scene, piece: &Gear, look: &Look, t: f32) {
    let (mid, ground, clock) = (middle(scene), scene.ground, scene.clock);
    let (you, anvil, barrel) = (mid - 13.0, mid + 2.0, mid + 21.0);
    let flares = BLOWS.iter().map(|b| if t >= *b { (1.0 - (t - b) / 0.35).max(0.0) } else { 0.0 }).fold(0.0, f32::max);
    let oven = (mid - 31.0).max(3.0);
    let lamps = [((oven + 7.0) * scene.scale, (ground - 5.0) * scene.scale), (anvil * scene.scale, (ground - 9.0) * scene.scale)];
    let scenery = scene.look.scenery;
    hall(&mut scene.canvas, scenery, &lamps, 0.34 + flares * 0.12, scene.scale, clock);
    draw_oven(scene, oven);

    let top = ground - 7.0;
    scene.shadow(anvil, 7.0);
    scene.sprite("find-anvil", anvil, ground + 1.0);
    scene.shadow(barrel, 6.0);
    let wet = (ground - 8.0, ground + 1.0);

    // Every blow makes it a bit more what it's going to be, and a bit less hot.
    let blows = BLOWS.iter().filter(|b| t >= **b).count() as f32;
    let (flat, hot) = (0.3 + blows * 0.233, 1.0 - blows * 0.3);
    if t < DIPS {
        let hops = ((t - 1.95) / (DIPS - 1.95)).clamp(0.0, 1.0);
        let at = (anvil + (barrel - anvil) * hops, top + (wet.0 - top) * hops - (hops * PI).sin() * 11.0 + if hops > 0.9 { 3.0 } else { 0.0 });
        draw_piece(scene, piece, look, at, flat, hot);
    } else if t >= COMES {
        let up = smooth(((t - COMES) / 0.6).min(1.0));
        let at = (barrel, wet.0 + 6.0 - up * 11.0 + (clock * 3.0).sin() * 0.5 * up);
        glow(scene, (at.0, at.1 - 5.0), up);
        draw_piece(scene, piece, look, at, 1.0, 0.0);
        glints(scene, (at.0, at.1 - 5.0), t - COMES);
    }
    scene.sprite("find-barrel", barrel, wet.1);
    if t >= DIPS {
        steam(scene, (barrel, wet.0), t - DIPS);
    }

    // You, with whatever you make things with.
    let cheers = t > COMES + 0.3;
    let hop = if cheers { ((t - COMES) * 7.0).sin().max(0.0) * 3.0 } else { 0.0 };
    let neck = scene.hero("body-stand", you, hop.round(), Gaze::Ahead, if flares > 0.6 { 1.0 } else { 0.0 });
    let (down, angle) = swing(t);
    let hand = if cheers { (you + 5.0, neck - 4.0) } else { (you + 3.5 + down * 2.5, neck - 3.5 + down * 2.0) };
    if let Some(hammer) = scene.game.sprites.get("hammer") {
        let at = (hand.0 * scene.scale, hand.1 * scene.scale);
        scene.canvas.turned(hammer, (1.5, 2.5), at, if cheers { -1.3 } else { angle }, scene.scale, &|c| c);
    }
    scene.arm(neck, you, hand);
    scene.moth(you - 9.0 + (clock * 1.3).sin(), neck - 3.0 + (clock * 2.4).sin() - flares * 2.0, true);
    for b in BLOWS {
        sparks(scene, (anvil, top - 1.0), t - b);
    }
}

/// Where the hammer is: how far down your hand has come, and the angle.
fn swing(t: f32) -> (f32, f32) {
    let next = BLOWS.iter().find(|b| **b >= t);
    let last = BLOWS.iter().rev().find(|b| **b < t);
    // It goes up slowly and comes down quickly.
    let falls = next.map_or(0.0, |b| 1.0 - ((b - t) / 0.12).min(1.0));
    let lifts = last.map_or(0.0, |b| 1.0 - smooth(((t - b) / 0.28).min(1.0)));
    let down = if next.is_none() && t > 1.95 { 0.55 } else { falls.max(lifts) };
    (down, -1.9 + down * 1.85)
}

fn draw_oven(scene: &mut Scene, x: f32) {
    let ground = scene.ground;
    for dy in 0..18 {
        // Straight at the bottom, and a chimney at the top.
        let half = if dy < 11 { 8 } else { 4 };
        for dx in -half..half {
            let brick = dy % 3 == 0 || (dx + dy / 3 * 3) % 5 == 0;
            let edge = dx == -half || dx == half - 1;
            let color = if edge { (52, 40, 58) } else if brick { (66, 50, 66) } else { (96, 72, 84) };
            scene.dot(x + dx as f32 + 0.5, ground - dy as f32, color, 1.0);
        }
    }
    for dy in 1..8 {
        for dx in -5..5 {
            let side = (dx as f32 + 0.5).abs();
            if dy == 7 && side > 3.0 {
                continue;
            }
            let burns = ((scene.clock * 7.0 + dx as f32 * 1.7).sin() + (scene.clock * 11.0 - dx as f32).sin()) * 0.9 + 5.0 - side * 0.5;
            let color = if dy as f32 > burns { (40, 18, 26) } else { mix((255, 224, 120), (214, 62, 34), dy as f32 / 6.0) };
            scene.dot(x + dx as f32 + 0.5, ground - dy as f32, color, 1.0);
        }
    }
}

fn sparks(scene: &mut Scene, from: (f32, f32), since: f32) {
    let own = since / 0.6;
    if !(0.0..1.0).contains(&own) {
        return;
    }
    for i in 0..18 {
        let angle = PI * (0.08 + 0.84 * (i as f32 * 0.618).fract());
        let far = 5.0 + (i * 7 % 5) as f32 * 3.0;
        let (dx, up) = (angle.cos() * far * own.sqrt(), angle.sin() * far * own.sqrt() - own * own * 11.0);
        scene.dot(from.0 + dx, (from.1 - up).min(scene.ground), mix((255, 250, 210), (242, 122, 40), own), 1.0 - own * own);
    }
}

fn steam(scene: &mut Scene, from: (f32, f32), since: f32) {
    for i in 0..16 {
        let own = (since - i as f32 * 0.035) / 0.9;
        if (0.0..1.0).contains(&own) {
            let x = from.0 + ((i * 5 % 13) as f32 - 6.0) * (0.7 + own) + (own * 6.0 + i as f32).sin();
            let y = from.1 - own * (9.0 + (i * 3 % 7) as f32);
            for (dx, dy) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                scene.dot(x + dx, y + dy, (206, 214, 232), (1.0 - own) * 0.55);
            }
        }
    }
}

/// Soft light behind something new.
fn glow(scene: &mut Scene, at: (f32, f32), amount: f32) {
    for dy in -11..=11 {
        for dx in -13..=13 {
            let away = ((dx * dx) as f32 / 169.0 + (dy * dy) as f32 / 121.0).sqrt();
            // Rays that turn slowly.
            let ray = ((dy as f32).atan2(dx as f32) * 6.0 + scene.clock * 1.4).sin() * 0.5 + 0.5;
            scene.dot(at.0 + dx as f32, at.1 + dy as f32, (255, 222, 130), (1.0 - away).max(0.0) * (0.12 + ray * 0.3) * amount);
        }
    }
}

/// Small stars that come and go around it.
fn glints(scene: &mut Scene, at: (f32, f32), since: f32) {
    for i in 0..5 {
        let own = (since * 1.4 + i as f32 * 0.37).fract();
        let round = (since * 1.4 + i as f32 * 0.37) as i32;
        let angle = (i * 5 + round * 3) as f32 * 1.1;
        let (x, y) = ((at.0 + angle.cos() * 9.0).round(), (at.1 + angle.sin() * 6.0).round());
        let shines = (own * PI).sin() * since.min(1.0);
        scene.dot(x, y, (255, 255, 240), shines);
        for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            scene.dot(x + dx, y + dy, (255, 236, 160), (shines - 0.45).max(0.0));
        }
    }
}

fn found(scene: &mut Scene, piece: &Gear, look: &Look, t: f32) {
    let (mid, ground, clock) = (middle(scene), scene.ground, scene.clock);
    let chest = mid + 6.0;
    let open = ((t - OPENS) / 0.25).clamp(0.0, 1.0);
    let lamps = [((mid - 26.0) * scene.scale, ground * 0.45 * scene.scale), (chest * scene.scale, (ground - 8.0) * scene.scale)];
    let scenery = scene.look.scenery;
    hall(&mut scene.canvas, scenery, if open > 0.0 { &lamps } else { &lamps[..1] }, 0.3 + open * 0.1, scene.scale, clock);
    lamps::draw(&mut scene.canvas, scenery.wall, lamps[0], scene.scale, clock);

    // Somebody in there can't wait.
    let rattles = if (0.95..OPENS).contains(&t) { (t * 55.0).sin() * ((t - 0.95) * 2.0).min(1.0) } else { 0.0 };
    scene.shadow(chest, 8.0);
    let up = smooth(((t - OPENS - 0.1) / 0.9).clamp(0.0, 1.0));
    if open > 0.0 {
        beam(scene, chest, ground - 7.0, open * (1.0 - up * 0.45));
        // The lid is behind it, and the front of the chest is before it.
        scene.sprite("find-chest-open", chest, ground + 1.0);
        let at = (chest, ground - 3.0 - up * 11.0 + (clock * 3.0).sin() * 0.5 * up);
        glow(scene, (at.0, at.1 - 5.0), up);
        draw_piece(scene, piece, look, at, 0.4 + up * 0.6, 0.0);
        front_of_the_chest(scene, chest);
        glints(scene, (at.0, at.1 - 5.0), t - OPENS);
        sparks(scene, (chest, ground - 8.0), t - OPENS);
    } else {
        let hop = (rattles * 1.4).max(0.0).round();
        scene.sprite("find-chest", chest + rattles.round() * 0.5, ground + 1.0 - hop);
    }

    // You walk up to it, and then you jump.
    let walks = (t / 0.9).min(1.0);
    let you = mid - 44.0 + smooth(walks) * 30.0;
    let steps = walks < 1.0 && (t * 7.0) as i32 % 2 == 0;
    let hop = if up > 0.4 { ((t - OPENS) * 7.0).sin().max(0.0) * 3.0 } else if t < 0.9 { ((t * 10.0).sin() * 1.2).max(0.0) } else { 0.0 };
    let neck = scene.hero(if steps { "body-step" } else { "body-stand" }, you, hop.round(), if up > 0.2 { Gaze::Up } else { Gaze::Ahead }, 0.0);
    let arms = if up > 0.4 { -4.0 } else { 3.5 };
    scene.arm(neck, you, (you + 5.0, neck + arms));
    let near = smooth(((t - 0.6) / 0.8).clamp(0.0, 1.0));
    let flees = open * 4.0;
    scene.moth(you - 8.0 + near * 14.0 - flees * 2.0, neck - 4.0 + (clock * 2.6).sin() - flees, true);
}

/// The front of the chest once more, so that what comes out of it comes from inside.
fn front_of_the_chest(scene: &mut Scene, x: f32) {
    let Some(chest) = scene.game.sprites.get("find-chest-open") else { return };
    let (w, h) = (chest.width as i32, chest.height as i32);
    for y in 7..h {
        for dx in 0..w {
            if let Some(color) = chest.at(dx, y) {
                scene.dot(x - w as f32 / 2.0 + dx as f32 + 0.5, scene.ground + 1.0 - (h - y) as f32 + 0.5, color, 1.0);
            }
        }
    }
}

/// Light that comes out of the chest and gets wider on its way up.
fn beam(scene: &mut Scene, x: f32, from: f32, amount: f32) {
    for dy in 0..from as i32 {
        let half = 6.0 + dy as f32 * 0.35;
        for dx in -(half as i32)..=half as i32 {
            let edge = 1.0 - (dx as f32 / half).abs();
            let fades = 1.0 - dy as f32 / from;
            scene.dot(x + dx as f32, from - dy as f32, (255, 226, 140), edge * fades * 0.6 * amount);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    /// Everything you can own gets its film, in small and big windows, and there's always something to see.
    #[test]
    fn every_piece_can_be_made_or_found() {
        let game = Game::new(None, Rng::new(1)).unwrap();
        for piece in &game.wardrobe.gear {
            for (w, h) in [(80, 14), (140, 34)] {
                let area = Rect::new(0, 0, w, h);
                let picture = |t: f32, piece: &Gear| {
                    let mut buf = Buffer::empty(area);
                    draw(&game, &mut buf, area, piece, t);
                    buf
                };
                for moment in 0..20 {
                    picture(moment as f32 * OVER / 20.0, piece);
                }
                let other = game.wardrobe.gear.iter().find(|g| g.from == piece.from || (g.from != "forge" && piece.from != "forge" && g.id != piece.id)).unwrap();
                if other.id != piece.id {
                    assert_ne!(picture(OVER, piece), picture(OVER, other), "you can't see {}", piece.id);
                }
            }
        }
    }
}
