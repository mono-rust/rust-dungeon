//! What hangs on the walls and gives light. Every place has its own: a cellar has torches, an office has the green
//! lamps that all offices have, and in a hotel somebody has put a shade on them.
//!
//! Each lamp is a list of dots around the point where the light is. Whoever builds a new kind of wall gets torches until
//! somebody thinks of something better.

use crate::pixels::{Canvas, Rgb};
use crate::scenery::Wall;

const BRASS: Rgb = (188, 142, 62);
const IRON: Rgb = (98, 91, 120);
const WARM: Rgb = (255, 236, 150);

/// Does something burn in there? Then it throws sparks now and then.
pub fn burns(wall: Wall) -> bool {
    matches!(wall, Wall::Stones | Wall::Columns)
}

/// A lamp with its light at `at`. `clock` should be a bit different for each one, so that they don't flicker in step.
pub fn draw(canvas: &mut Canvas, wall: Wall, at: (f32, f32), scale: f32, clock: f32) {
    let snap = |v: f32| (v / scale).round() * scale;
    let (x, y) = (snap(at.0), snap(at.1));
    let mut dot = |dx: i32, dy: i32, color: Rgb| canvas.dot(x + dx as f32 * scale, y + dy as f32 * scale, scale, color, 1.0);
    let mut row = |dy: i32, from: i32, to: i32, color: Rgb| (from..=to).for_each(|dx| dot(dx, dy, color));
    // Once in a while the light goes out for a blink. Whoever's in charge of the wires isn't very good.
    let out = (clock * 0.37).fract() < 0.03 || (0.05..0.065).contains(&(clock * 0.37).fract());
    match wall {
        // Three candles on an arm of brass. The middle one is the tallest, because it's the newest.
        Wall::Columns => {
            row(3, -2, 2, BRASS);
            row(4, 0, 0, (140, 104, 48));
            for (i, dx) in [-2, 0, 2].into_iter().enumerate() {
                let top = if dx == 0 { 0 } else { 1 };
                for dy in top..3 {
                    row(dy, dx, dx, if dy == 2 { (196, 184, 160) } else { (238, 228, 204) });
                }
                let tall = (clock * (7.0 + i as f32) + i as f32 * 1.9).sin() > -0.5;
                row(top - 1, dx, dx, if tall { WARM } else { (242, 145, 61) });
                if tall {
                    row(top - 2, dx, dx, (242, 145, 61));
                }
            }
        }
        // A green shade on a bent arm.
        Wall::Shelves => {
            row(-3, -1, 1, (54, 128, 84));
            row(-2, -2, 2, (72, 158, 100));
            row(-1, -3, 3, (46, 112, 76));
            row(0, -2, 2, if out { (120, 104, 62) } else { WARM });
            row(1, -1, 1, if out { (92, 80, 56) } else { (232, 196, 110) });
            for (dx, dy) in [(3, 0), (4, 1), (4, 2), (3, 3), (2, 3)] {
                row(dy, dx, dx, BRASS);
            }
        }
        // A round glass on an iron arm, as there's one on every small station.
        Wall::Platform => {
            row(-4, 0, 0, IRON);
            row(-3, -1, 1, IRON);
            for (dy, half) in [(-2, 1), (-1, 2), (0, 2), (1, 2), (2, 1)] {
                let light = if out { (168, 144, 112) } else if half == 2 && dy == 0 { (255, 250, 226) } else { (250, 232, 178) };
                row(dy, -half, half, light);
            }
            row(3, 0, 0, IRON);
        }
        // Somebody has put a bulb where a spool should be, and the wire is wound around it.
        Wall::Spools => {
            row(-4, -2, 2, (160, 116, 78));
            row(-3, -1, 1, (110, 80, 58));
            for dy in -2..2 {
                row(dy, -1, 1, if out { (108, 92, 70) } else if dy % 2 == 0 { WARM } else { (240, 196, 110) });
            }
            row(2, -1, 1, (110, 80, 58));
            row(3, -2, 2, (160, 116, 78));
            // A bit of thread hangs out, and it moves in the warm air.
            let sway = ((clock * 1.7).sin() * 0.9).round() as i32;
            row(4, 1, 1, (186, 80, 88));
            row(5, 1 + sway, 1 + sway, (186, 80, 88));
        }
        // A storm lantern on a hook. It swings, although there's no wind.
        Wall::Hooks => {
            let swing = ((clock * 1.1).sin() * 1.3).round() as i32;
            row(-5, 0, 1, IRON);
            row(-4, 0, 0, IRON);
            row(-3, swing - 1, swing + 1, (128, 120, 146));
            for dy in -2..1 {
                row(dy, swing - 1, swing + 1, (206, 128, 58));
            }
            let up = (clock * 6.0).sin() > 0.3;
            row(-1, swing, swing, WARM);
            row(if up { -2 } else { 0 }, swing, swing, (255, 206, 104));
            row(1, swing - 1, swing + 1, (128, 120, 146));
        }
        // Enamel, on a long wire.
        Wall::Tiles => {
            for dy in -9..-3 {
                row(dy, 0, 0, (44, 36, 50));
            }
            row(-3, 0, 0, (150, 160, 160));
            row(-2, -1, 1, (226, 232, 226));
            row(-1, -3, 3, (196, 208, 204));
            row(0, -1, 1, if out { (120, 112, 90) } else { (255, 250, 214) });
            row(1, 0, 0, if out { (96, 88, 76) } else { WARM });
        }
        // A light for the stage: a black box with doors, and glass at the lower end.
        Wall::Curtains => {
            for dy in -9..-2 {
                row(dy, 0, 0, (52, 44, 62));
            }
            for dy in -2..1 {
                row(dy, -1, 1, if dy == -2 { (92, 84, 110) } else { (58, 50, 74) });
            }
            row(1, -2, 2, (92, 84, 110));
            row(2, -1, 1, (255, 244, 208));
            row(2, -2, -2, (58, 50, 74));
            row(2, 2, 2, (58, 50, 74));
        }
        // Only a bulb on a wire. It's been burning since the shop opened, and it swings when somebody walks past.
        Wall::Boxes => {
            let swing = ((clock * 0.9).sin() * 1.4).round() as i32;
            for dy in -9..-2 {
                row(dy, swing * (dy + 9) / 7, swing * (dy + 9) / 7, (52, 44, 62));
            }
            row(-2, swing, swing, BRASS);
            let (glass, wire) = if out { ((126, 108, 74), (196, 120, 60)) } else { ((255, 240, 176), (255, 255, 240)) };
            row(-1, swing - 1, swing + 1, glass);
            row(0, swing - 1, swing + 1, glass);
            row(0, swing, swing, wire);
            row(1, swing, swing, glass);
        }
        // A shade of cloth, a bit crooked, with a fringe.
        Wall::Wallpaper => {
            let (cloth, bright) = if out { ((150, 104, 82), (176, 128, 92)) } else { ((240, 178, 104), (255, 224, 158)) };
            row(-3, -1, 1, cloth);
            row(-2, -2, 2, cloth);
            row(-1, -2, 2, cloth);
            row(-2, 0, 0, bright);
            row(-1, -1, 1, bright);
            for dx in [-3, -1, 1, 3] {
                row(0, dx, dx, (196, 120, 84));
            }
            row(0, 0, 0, bright);
            row(1, 0, 0, BRASS);
            row(2, 0, 0, BRASS);
            row(3, -1, 1, (140, 104, 48));
        }
        // A stick in an iron ring, and a flame that never looks the same twice: four rows, each a bit narrower, and each
        // one sways a bit more than the one below it.
        _ => {
            for dy in 1..5 {
                row(dy, 0, 0, if dy % 2 == 0 { (92, 58, 40) } else { (110, 70, 46) });
            }
            row(1, -1, 1, IRON);
            let t = clock * 9.0;
            let tip = ((t * 0.8).sin() * 0.9).round();
            let (yellow, orange) = ((248, 200, 90), (242, 145, 61));
            let rows = [(0.0, 1, yellow, (226, 92, 48)), (0.0, 1, WARM, orange), (tip * 0.5, 0, yellow, orange), (tip, 0, orange, orange)];
            let tall = (t * 1.7).sin() > -0.2;
            for (up, (shift, half, middle, edge)) in rows.into_iter().enumerate().take(if tall { 4 } else { 3 }) {
                let (dy, shift) = (-(up as i32), f32::round(shift) as i32);
                row(dy, shift - half, shift + half, edge);
                row(dy, shift, shift, middle);
            }
        }
    }
}

/// The same lamp on the map, where it's three dots wide. Gives back `false` if it's a torch, because the map has a flame
/// of its own for those.
pub fn small(canvas: &mut Canvas, wall: Wall, at: (f32, f32), wide: bool, clock: f32) -> bool {
    let up = (clock * 6.0).sin() > 0.0;
    // Three rows. In each: the dot in the middle, and what's left and right of it.
    let rows: [(Rgb, Option<Rgb>); 3] = match wall {
        Wall::Columns => [((255, 236, 150), None), ((238, 228, 204), Some(if up { WARM } else { (242, 145, 61) })), (BRASS, Some((214, 202, 178)))],
        Wall::Shelves => [((72, 158, 100), None), ((72, 158, 100), Some((54, 128, 84))), (WARM, Some((232, 196, 110)))],
        Wall::Hooks => [((128, 120, 146), None), (if up { WARM } else { (255, 206, 104) }, Some((206, 128, 58))), ((128, 120, 146), Some((98, 91, 120)))],
        Wall::Tiles => [((150, 160, 160), None), ((226, 232, 226), Some((196, 208, 204))), ((255, 250, 214), None)],
        Wall::Curtains => [((92, 84, 110), None), ((58, 50, 74), Some((58, 50, 74))), ((255, 244, 208), Some((92, 84, 110)))],
        Wall::Boxes => [((92, 84, 110), None), ((255, 240, 176), Some((236, 196, 110))), ((255, 224, 140), None)],
        Wall::Platform => [(IRON, None), ((255, 246, 210), Some((246, 224, 168))), ((250, 232, 178), None)],
        Wall::Spools => [((160, 116, 78), Some((160, 116, 78))), ((255, 236, 150), None), ((160, 116, 78), Some((160, 116, 78)))],
        Wall::Wallpaper => [((255, 224, 158), None), ((255, 224, 158), Some((240, 178, 104))), (BRASS, None)],
        _ => return false,
    };
    for (i, (middle, side)) in rows.into_iter().enumerate() {
        let y = at.1 - 1.0 + i as f32;
        canvas.dot(at.0, y, 1.0, middle, 1.0);
        if let Some(side) = side.filter(|_| wide) {
            canvas.dot(at.0 - 1.0, y, 1.0, side, 1.0);
            canvas.dot(at.0 + 1.0, y, 1.0, side, 1.0);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Game;
    use crate::rng::Rng;
    use ratatui::{buffer::Buffer, layout::Rect};

    /// Nobody has to find their way by a lamp that can't be seen.
    #[test]
    fn every_floor_has_light() {
        let game = Game::new(None, Rng::new(1)).unwrap();
        let area = Rect::new(0, 0, 24, 14);
        for floor in &game.floors {
            for moment in 0..40 {
                let mut canvas = Canvas::new(area);
                draw(&mut canvas, floor.scenery.wall, (12.0, 14.0), 1.0, moment as f32 * 0.31);
                let mut buf = Buffer::empty(area);
                canvas.show(&mut buf, area);
                let bright = buf.content.iter().filter(|c| matches!(c.fg, ratatui::style::Color::Rgb(r, g, _) if r > 140 && g > 90)).count();
                assert!(bright >= 2, "it's dark on floor {} at {moment}", floor.number);
            }
        }
    }
}
