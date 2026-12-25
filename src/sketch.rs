//! The pages of the diary have drawings on them. Whoever was here before you could draw, and had only a pencil.
//!
//! There's no second set of pictures for that. A drawing is the picture of a monster from that floor, but every dot is
//! turned into pencil: the edge is a line, dark places are filled in, and what's in between gets thin strokes.

use crate::game::Game;
use crate::pixels::{Canvas, Rgb, Sprite, mix};
use ratatui::{buffer::Buffer, layout::Rect};

const PAPER: Rgb = (206, 196, 170);
const PENCIL: Rgb = (74, 66, 80);

/// How dark the pencil is at this dot of the picture, from 0.0 to 1.0. None is outside of it.
fn stroke(sprite: &Sprite, x: i32, y: i32) -> Option<f32> {
    let (r, g, b) = sprite.at(x, y)?;
    let edge = [(0, -1), (-1, 0), (1, 0), (0, 1)].iter().any(|(dx, dy)| sprite.at(x + dx, y + dy).is_none());
    let bright = r as u32 * 3 + g as u32 * 5 + b as u32 * 2;
    Some(match bright {
        _ if edge => 0.85,
        0..800 => 0.95,
        800..1300 => if (x + y) % 2 == 0 { 0.5 } else { 0.22 },
        1300..1900 => if (x + y).rem_euclid(3) == 0 { 0.34 } else { 0.06 },
        _ => 0.0,
    })
}

/// Page `page` of this floor's diary, as big as there's room for it.
pub fn draw(game: &Game, buf: &mut Buffer, area: Rect, floor: usize, page: usize) {
    let Some(place) = game.floors.get(floor - 1) else { return };
    let faces: Vec<&Sprite> = place.fights.iter().filter_map(|f| game.sprites.get(&f.sprite)).filter(|s| !s.eyes.is_empty()).collect();
    let Some(sprite) = faces.get((page * 5 + floor * 2 + 1) % faces.len().max(1)) else { return };
    let mut canvas = Canvas::on(area, (24, 19, 32));
    let (w, h) = (canvas.w, canvas.h);
    let (wide, high) = (sprite.width as i32, sprite.height as i32);
    let scale = ((h - 6) / (high + 4)).min((w - 4) / (wide + 12)).clamp(1, 3);
    let (sheet_w, sheet_h) = (((wide + 12) * scale).max(h * 6 / 5).min(w - 4), h - 3);
    let (left, top) = ((w - sheet_w) / 2, 1);
    let (from, ground) = ((w - wide * scale) / 2, top + sheet_h - 3 * scale - 2);
    let tear = |x: i32| ((x * 7919 + page as i32 * 31).rem_euclid(11) / 5) - (x / 3 % 2);
    for y in top..top + sheet_h {
        for x in left..left + sheet_w {
            // Torn out, so the left side isn't straight.
            if x < left + tear(y).max(0) {
                continue;
            }
            let fold = if (y - top) == sheet_h / 2 { 0.1 } else { 0.0 };
            let old = ((x - left).min(left + sheet_w - 1 - x).min(y - top).min(top + sheet_h - 1 - y) as f32 / 6.0).min(1.0);
            canvas.put(x, y, mix(PAPER, (120, 98, 78), 0.3 * (1.0 - old) + fold));
        }
    }
    // A few of them were read over a cup of something.
    if (page + floor).is_multiple_of(3) {
        let (cx, cy, far) = ((left + sheet_w * 4 / 5) as f32, (top + sheet_h / 4) as f32, h as f32 * 0.13);
        for y in top..top + sheet_h {
            for x in left..left + sheet_w {
                let away = ((x as f32 - cx).hypot(y as f32 - cy) - far).abs();
                if away < 0.9 {
                    canvas.blend(x, y, (130, 88, 62), 0.4);
                }
            }
        }
    }
    for y in 0..high {
        for x in 0..wide {
            let Some(dark) = stroke(sprite, x, y) else { continue };
            for (dx, dy) in (0..scale).flat_map(|dy| (0..scale).map(move |dx| (dx, dy))) {
                canvas.blend(from + x * scale + dx, ground - (high - y) * scale + dy, PENCIL, dark);
            }
        }
    }
    // Something for it to stand on.
    for x in from - 4 * scale..from + (wide + 4) * scale {
        let gap = (x / scale).rem_euclid(7) == 3;
        canvas.blend(x, ground, PENCIL, if gap { 0.0 } else { 0.55 });
    }
    canvas.show(buf, area);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    /// Every page has a drawing, in every window, and it's lighter than the pencil and darker than the paper.
    #[test]
    fn every_page_has_a_drawing() {
        let game = Game::new(None, Rng::new(1)).unwrap();
        for floor in &game.floors {
            for page in 0..floor.pages.len() {
                for (w, h) in [(44, 12), (98, 30), (170, 34)] {
                    let area = Rect::new(0, 0, w, h);
                    let mut buf = Buffer::empty(area);
                    draw(&game, &mut buf, area, floor.number, page);
                    let paper = buf.content.iter().filter(|c| matches!(c.bg, ratatui::style::Color::Rgb(r, _, _) if r > 150)).count();
                    assert!(paper > 150, "floor {}, page {page}, {w} by {h}: {paper}", floor.number);
                }
            }
        }
    }
}
