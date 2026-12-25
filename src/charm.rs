//! What a move looks like while you make it: `let` is a nail, `mut` a pencil, and `Some` a box with something in it.
//!
//! The pictures are in `content/charms.txt`, one for each lesson. This file only knows where they fly, and when. A move
//! that's done after `GONE` seconds has to be quick, because the next one may already be waiting.

use crate::game::Game;
use crate::moves::smooth;
use crate::pixels::{Canvas, Place};
use crate::rewards::BOX;
use ratatui::{buffer::Buffer, layout::Rect};
use std::f32::consts::PI;

/// Seconds: when it hits, together with your blade, and when it's gone.
pub const HITS: f32 = 0.30;
pub const GONE: f32 = 0.95;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// It's about you: it shows up in front of you, and floats away.
    Rises,
    /// You throw it at them.
    Throws,
    /// It comes down on them.
    Falls,
    /// You take it away from them.
    Takes,
}

/// Which way it goes. If nobody has thought about it, it rises.
pub fn way(id: &str) -> Way {
    match id {
        "let" | "stay" | "bound" | "join" => Way::Falls,
        "mut" | "as" | "lend" | "slice" | "struct" | "iflet" | "option" | "result" | "oops" | "vec" | "hashmap" | "belt" | "ends" | "generic" | "dyn" | "tag" | "only" | "next" | "box" | "nest" | "shared" | "send" | "arc" | "both" | "within" | "poll" => Way::Throws,
        "move" | "inside" | "borrow" | "cell" | "carry" => Way::Takes,
        _ => Way::Rises,
    }
}

pub struct Charm {
    pub id: String,
    /// The Rust word itself. It's written below the picture.
    pub word: String,
    pub foe: usize,
    /// It sparks, so it's twice as big.
    pub strong: bool,
    pub t: f32,
}

/// Where the picture is right now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    /// 0.0 is right in front of you, 1.0 is where they stand.
    pub way: f32,
    /// The middle of the picture, in dots above the ground. If it falls on somebody: above their head.
    pub high: f32,
    pub size: f32,
    /// Wider and flatter for a moment, when it lands.
    pub squash: f32,
}

impl Charm {
    pub fn new(id: &str, word: &str, foe: usize, strong: bool) -> Self {
        Self { id: id.into(), word: word.into(), foe, strong, t: 0.0 }
    }

    /// The name of its picture.
    pub fn picture(&self) -> String {
        format!("charm-{}", self.id)
    }

    pub fn spot(&self) -> Spot {
        let part = |from: f32, to: f32| ((self.t - from) / (to - from)).clamp(0.0, 1.0);
        // It jumps up a bit too big, and goes away quickly.
        let pops = part(0.0, 0.12);
        let grown = pops + (pops * PI).sin() * 0.35;
        let size = grown * (1.0 - part(GONE - 0.15, GONE));
        let landed = ((part(HITS, HITS + 0.18) * PI).sin() * 0.3).max(0.0);
        match way(&self.id) {
            Way::Rises => Spot { way: 0.0, high: 13.5 + smooth(part(0.1, GONE)) * 2.5, size, squash: 0.0 },
            Way::Throws => {
                let flies = part(0.1, HITS);
                Spot { way: 0.2 + 0.72 * flies, high: 9.0 + (flies * PI).sin() * 5.0 + part(HITS, GONE) * 1.5, size, squash: landed }
            }
            Way::Falls => {
                let falls = part(0.06, HITS);
                Spot { way: 1.0, high: 20.0 * (1.0 - falls * falls), size, squash: landed }
            }
            Way::Takes => {
                let flies = smooth(part(0.1, HITS + 0.05));
                Spot { way: 0.95 - 0.6 * flies, high: 12.0 + (flies * PI).sin() * 5.0 + part(HITS, GONE) * 2.0, size, squash: 0.0 }
            }
        }
    }
}

/// The picture of an idea in your notebook, as big as there's room for it.
pub fn portrait(game: &Game, buf: &mut Buffer, area: Rect, id: &str) {
    let Some(sprite) = game.sprites.get(&format!("charm-{id}")).or_else(|| game.sprites.get("charm-star")) else { return };
    let mut canvas = Canvas::on(area, BOX);
    let (w, h) = (canvas.w as f32, canvas.h as f32);
    let scale = ((h - 3.0) / sprite.height as f32).min(w / sprite.width as f32).min(3.0).floor().max(1.0);
    let middle = ((w / 2.0).floor(), (h / 2.0).floor());
    // It floats, and there's a light behind it that breathes.
    let breath = (game.clock * 1.5).sin();
    let far = sprite.width.max(sprite.height) as f32 * scale * 0.95;
    let (wide, high) = (canvas.w, canvas.h);
    for (y, x) in (0..high).flat_map(|y| (0..wide).map(move |x| (y, x))) {
        let away = ((x as f32 - middle.0).powi(2) + (y as f32 - middle.1).powi(2)).sqrt() / far;
        canvas.blend(x, y, sprite.main, (1.0 - away).max(0.0).powi(2) * (0.26 + breath * 0.06));
    }
    let left = (middle.0 - sprite.width as f32 * scale / 2.0).round() + sprite.width as f32 * scale / 2.0;
    let ground = (middle.1 + sprite.height as f32 * scale / 2.0 + breath * 0.9).round();
    let place = Place::new(left, ground, scale);
    canvas.outline(sprite, place, 0.4);
    canvas.sprite(sprite, place, &|c| c);
    canvas.show(buf, area);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scrap;

    #[test]
    fn every_picture_belongs_to_a_move_and_is_small() {
        let sprites = crate::pixels::load();
        let pictures: Vec<_> = sprites.iter().filter_map(|(name, sprite)| Some((name.strip_prefix("charm-")?, sprite))).collect();
        assert!(pictures.len() > 40);
        for (id, sprite) in pictures {
            assert!(id == "star" || scrap::rune_text(id).title != "Unknown", "there's no move for the picture of {id}");
            assert!(sprite.width <= 15 && sprite.height <= 9, "{id} is {}x{}", sprite.width, sprite.height);
        }
    }

    #[test]
    fn whatever_you_throw_is_there_when_the_blade_is() {
        for (id, there) in [("mut", 0.92), ("let", 1.0)] {
            let mut charm = Charm::new(id, id, 0, false);
            charm.t = HITS;
            assert!((charm.spot().way - there).abs() < 0.01, "{id} is late");
            charm.t = GONE;
            assert!(charm.spot().size < 0.01);
        }
    }
}
