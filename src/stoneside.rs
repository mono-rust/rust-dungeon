//! What you see under a lesson: you, in front of the stone that tells you all this.
//!
//! It listens to what happens above it. The stone flares up when you guess right, you scratch your head
//! when you don't, and at the end the light goes over into your blade. Nothing of this is needed to
//! understand the lesson, so in a small window it stays away.

use crate::game::Game;
use crate::moves::smooth;
use crate::parade::hall;
use crate::pixels::{Rgb, mix};
use crate::scene::{NIGHT, SKIN, Scene};
use crate::shade::Gaze;
use ratatui::{buffer::Buffer, layout::Rect};

/// Rows of the window that it needs, and what it takes if there's plenty.
pub const LEAST: u16 = 9;
pub const MOST: u16 = 11;

const LIGHT: Rgb = (124, 228, 228);
const EMBER: Rgb = (238, 120, 92);

/// What you're doing. The number is how many seconds ago it began.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Act {
    Reading,
    /// It's your turn to guess.
    Wondering,
    Right(f32),
    Wrong(f32),
    /// The code plays out, line by line.
    Watching(f32),
    /// You write. True while the compiler has a look at it.
    Writing(bool),
    /// The last page: the idea is yours now.
    Taking(f32),
}

const QUESTION: &[(i32, i32)] = &[(0, 0), (1, 0), (2, 1), (1, 2), (1, 4)];
/// `{`, `}`, `;`, `&` and `=`, as small as they get.
const SIGNS: [&[(i32, i32)]; 5] = [
    &[(1, 0), (0, 1), (1, 2)],
    &[(0, 0), (1, 1), (0, 2)],
    &[(1, 0), (1, 2), (0, 3)],
    &[(1, 0), (0, 1), (1, 2), (2, 1), (2, 3)],
    &[(0, 0), (1, 0), (2, 0), (0, 2), (1, 2), (2, 2)],
];

/// `guard` is who waits in the doorway, if the lesson has one.
pub fn draw(game: &Game, buf: &mut Buffer, area: Rect, act: Act, guard: Option<&str>) {
    let mut scene = Scene::new(game, area, LEAST as i32 * 2);
    let (scale, ground, clock) = (scene.scale, scene.ground, scene.clock);
    let middle = (scene.canvas.w as f32 / scale / 2.0).floor();
    let (you, stone) = (middle - 10.0, middle + 6.0);
    // How bright the stone is right now, from 0.0 to 1.0.
    let breath = (clock * 1.8).sin() * 0.08;
    let glow = match act {
        Act::Reading => 0.55 + breath,
        Act::Wondering => 0.35 + breath,
        Act::Right(t) => 0.6 + (1.0 - t / 1.4).max(0.0) * 0.4 + breath,
        Act::Wrong(t) if t < 0.9 => if (t * 23.0).sin() > 0.0 { 0.45 } else { 0.1 },
        Act::Wrong(_) => 0.4 + breath,
        Act::Watching(t) => 0.5 + (1.0 - t / 0.6).max(0.0) * 0.4 + breath,
        Act::Writing(true) => 0.6 + (clock * 9.0).sin() * 0.3,
        Act::Writing(false) => 0.45 + breath,
        Act::Taking(t) => 0.75 - smooth((t / 2.6).min(1.0)) * 0.65,
    };
    let (scenery, wide) = (scene.look.scenery, scene.canvas.w as f32 / scale);
    hall(&mut scene.canvas, scenery, &[(stone * scale, (ground - 8.0) * scale)], (30.0 + glow * 16.0) / wide, scale, clock);
    shine(&mut scene, (stone, ground - 8.0), glow);

    if let (Act::Taking(t), Some(name)) = (act, guard) {
        look_up(&mut scene, name, (middle + 30.0).min(wide - 9.0), t);
    }

    scene.shadow(stone, 9.0);
    let mut place = scene.place(stone, ground + 1.0);
    let wrong = matches!(act, Act::Wrong(t) if t < 0.9);
    place.tint = match glow {
        g if g > 0.6 => ((232, 255, 250), (g - 0.6) * 1.1),
        g => (if wrong { mix(NIGHT, EMBER, 0.5) } else { NIGHT }, (0.6 - g) * 1.2),
    };
    scene.put("stone", place);

    // What it says goes up in small signs. A wrong guess lets a few of them fall.
    for (i, sign) in SIGNS.iter().enumerate() {
        let side = stone - 6.0 + (i * 3 % 5) as f32 * 2.6;
        match act {
            Act::Wrong(t) => {
                let own = t * 1.3 - i as f32 * 0.12;
                if (0.0..1.0).contains(&own) {
                    for (dx, dy) in *sign {
                        scene.dot(side + *dx as f32, (ground - 17.0 + own * own * 16.0 + *dy as f32).min(ground), EMBER, 1.0 - own * 0.6);
                    }
                }
            }
            Act::Taking(_) | Act::Wondering => {}
            _ => {
                let quick = if matches!(act, Act::Right(_) | Act::Writing(true)) { 0.7 } else { 0.28 };
                let own = (clock * quick + i as f32 * 0.2).fract();
                scene.rises(sign, (side - 1.0, ground - 11.0), own, LIGHT);
            }
        }
    }

    hero(&mut scene, act, you, stone);
    let (x, y) = match act {
        // Close to the one who has to think.
        Act::Wondering => (you + 3.0 + (clock * 1.3).cos() * 7.0, ground - 15.0 + (clock * 2.6).sin()),
        Act::Taking(_) => (you - 5.0 + (clock * 1.1).cos() * 6.0, ground - 14.0 + (clock * 2.2).sin() * 2.0),
        Act::Wrong(t) if t < 1.2 => (you - 9.0 + (t * 30.0).sin() * 1.5, ground - 12.0),
        _ => (stone + (clock * 1.1).cos() * 11.0, ground - 13.0 + (clock * 2.2).sin() * 2.0),
    };
    scene.moth(x, y, true);
    scene.canvas.show(buf, area);
}

/// The light of the stone, on everything around it.
fn shine(scene: &mut Scene, at: (f32, f32), glow: f32) {
    let wide = 15.0 + glow * 10.0;
    for y in 0..=scene.ground as i32 {
        for x in (at.0 - wide) as i32..=(at.0 + wide) as i32 {
            let far = ((x as f32 - at.0) / wide).hypot((y as f32 - at.1) / (wide * 0.7));
            scene.dot(x as f32 + 0.5, y as f32 + 0.5, LIGHT, (1.0 - far).max(0.0).powi(2) * glow * 0.5);
        }
    }
}

fn hero(scene: &mut Scene, act: Act, x: f32, stone: f32) {
    let (ground, clock) = (scene.ground, scene.clock);
    let nod = if (clock * 1.7).sin() > 0.5 { 1.0 } else { 0.0 };
    match act {
        Act::Reading => {
            let neck = scene.hero("body-stand", x, 0.0, Gaze::Ahead, nod);
            scene.arm(neck, x, (stone - 8.0, neck + 1.0));
        }
        Act::Watching(t) => {
            // A finger goes along with the line.
            let neck = scene.hero("body-stand", x, 0.0, Gaze::Ahead, nod);
            let down = smooth((t / 0.35).min(1.0));
            scene.arm(neck, x, (stone - 8.0, neck - 2.0 + down * 4.0));
        }
        Act::Wondering => {
            let neck = scene.hero("body-stand", x, 0.0, if clock % 4.0 < 2.4 { Gaze::Up } else { Gaze::Ahead }, 0.0);
            scene.arm(neck, x, (x + 4.5, neck + 0.5));
            let up = (clock * 2.0).sin().round();
            for (dx, dy) in QUESTION {
                scene.dot(x + 8.0 + *dx as f32, ground - 18.0 + up + *dy as f32, (248, 214, 90), 1.0);
            }
        }
        Act::Right(t) => {
            let hop = if t < 0.9 { ((t / 0.45 * std::f32::consts::PI).sin().abs() * 3.0).round() } else { 0.0 };
            let neck = scene.hero("body-stand", x, hop, if t < 0.9 { Gaze::Shut } else { Gaze::Ahead }, 0.0);
            if t < 1.6 {
                scene.arm(neck, x, (x + 6.0, neck - 5.0));
                for i in 0..10 {
                    let (turn, far) = (i as f32 * 0.628, 4.0 + t * 12.0);
                    scene.dot(stone + turn.cos() * far * 1.3, ground - 9.0 - turn.sin() * far * 0.8, (236, 255, 250), 1.0 - t / 1.2);
                }
            } else {
                scene.arm(neck, x, (stone - 8.0, neck + 1.0));
            }
        }
        Act::Wrong(t) => {
            // A hand on the back of your head. It happens.
            let neck = scene.hero("body-stand", x, 0.0, if t < 1.6 { Gaze::Shut } else { Gaze::Up }, 0.0);
            let rub = (t * 14.0).sin() * if t < 1.6 { 0.7 } else { 0.0 };
            let sleeve = scene.look.repaint((44, 90, 94));
            scene.line((x - 2.0, neck + 2.0), (x - 6.0, neck - 1.0), 1.8, sleeve);
            scene.line((x - 6.0, neck - 1.0), (x - 5.0 + rub, neck - 5.0), 1.8, sleeve);
            for (dx, dy) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                scene.dot(x - 5.0 + rub + dx, neck - 6.0 + dy, SKIN, 1.0);
            }
        }
        Act::Writing(busy) => {
            // The tip of your blade scratches it into the stone.
            let neck = scene.hero("body-stand", x, 0.0, Gaze::Ahead, 0.0);
            let moves = if busy { 0.0 } else { (clock * 5.0).sin() };
            let hand = (x + 3.0, neck + 4.0);
            scene.blade(hand, -0.35 + moves * 0.1);
            scene.arm(neck, x, hand);
            if !busy && moves > 0.4 {
                scene.dot(stone - 7.0, ground - 9.0 - moves * 2.0, (255, 246, 200), 1.0);
                scene.dot(stone - 9.0, ground - 11.0 - moves, (255, 220, 130), 0.8);
            }
        }
        Act::Taking(t) => {
            let lifts = smooth(((t - 0.3) / 0.6).clamp(0.0, 1.0));
            let neck = scene.hero("body-stand", x, 0.0, if t < 3.0 { Gaze::Up } else { Gaze::Ahead }, 0.0);
            let hand = (x + 4.0, neck + 2.0 - lifts * 3.0);
            let angle = -0.3 - lifts * 1.1;
            scene.blade(hand, angle);
            scene.arm(neck, x, hand);
            // The light comes over in a bow, and stays in the blade.
            let tip = |along: f32| (hand.0 + angle.cos() * along, hand.1 + angle.sin() * along);
            for i in 0..26 {
                let own = (t - 0.7 - i as f32 * 0.065) / 0.8;
                if (0.0..1.0).contains(&own) {
                    let end = tip(5.0 + (i % 5) as f32);
                    let from = (stone - 2.0 + (i * 7 % 5) as f32, ground - 14.0 + (i * 3 % 7) as f32);
                    let bow = (own * std::f32::consts::PI).sin() * (4.0 + (i % 3) as f32);
                    let (px, py) = (from.0 + (end.0 - from.0) * smooth(own), from.1 + (end.1 - from.1) * smooth(own) - bow);
                    scene.dot(px, py, if i % 3 == 0 { (236, 255, 250) } else { LIGHT }, 1.0);
                }
            }
            let shines = ((t - 1.3) / 1.2).clamp(0.0, 1.0) * (0.55 + (clock * 3.0).sin() * 0.15);
            for along in 3..10 {
                let (px, py) = tip(along as f32);
                scene.dot(px, py, LIGHT, shines);
            }
        }
    }
}

/// Somebody has heard that the stone went quiet. First only the eyes.
fn look_up(scene: &mut Scene, name: &str, x: f32, t: f32) {
    let Some(sprite) = scene.game.sprites.get(name) else { return };
    let comes = smooth(((t - 2.6) / 1.4).clamp(0.0, 1.0));
    if comes <= 0.0 {
        return;
    }
    let sprite = sprite.looking(Gaze::Left);
    let mut place = scene.place(x, scene.ground);
    place.tint = (NIGHT, 0.93 - comes * 0.33);
    scene.canvas.sprite(&sprite, place, &|c| c);
    let (left, top) = (x - sprite.width as f32 / 2.0, scene.ground - sprite.height as f32);
    for (ex, ey) in sprite.eyes.iter().flat_map(|e| e.white.iter().chain(&e.pupil)) {
        if let Some(color) = sprite.at(*ex, *ey) {
            scene.dot(left + *ex as f32 + 0.5, top + *ey as f32 + 0.5, color, comes);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    #[test]
    fn it_fits_every_window_and_every_floor() {
        let mut game = Game::new(None, Rng::new(1)).unwrap();
        for floor in 1..=game.floors.len() {
            game.enter_floor(floor);
            let guards: Vec<String> = game.floor().fights.iter().map(|f| f.sprite.clone()).collect();
            for (width, height) in [(80, LEAST), (110, MOST), (200, 18)] {
                let area = Rect::new(0, 0, width, height);
                for moment in 0..24 {
                    let t = moment as f32 * 0.21;
                    game.clock = t;
                    let mut seen: Vec<Buffer> = Vec::new();
                    for act in [Act::Reading, Act::Wondering, Act::Right(t), Act::Wrong(t), Act::Watching(t), Act::Writing(false), Act::Writing(true), Act::Taking(t)] {
                        let mut buf = Buffer::empty(area);
                        draw(&game, &mut buf, area, act, guards.get(moment % guards.len()).map(String::as_str));
                        assert!(!seen.contains(&buf) || moment == 0, "{act:?} looks like something else");
                        seen.push(buf);
                    }
                }
            }
        }
    }
}
