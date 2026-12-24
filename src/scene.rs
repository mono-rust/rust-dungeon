//! A small stage for films made of a function: you, Lint, and what lies around.
//!
//! The evenings at a fire (`campfire.rs`) and the lessons at a stone (`stoneside.rs`) both use it. Everything is
//! placed in dots from the top left, whatever the size of the window is.

use crate::game::Game;
use crate::pixels::{Canvas, Place, Rgb, Sprite};
use crate::shade::Gaze;
use crate::stage::Look;
use ratatui::layout::Rect;

pub const NIGHT: Rgb = (16, 12, 22);
pub const SKIN: Rgb = (234, 182, 142);

/// It knows how big a dot is, so nobody else has to.
pub struct Scene<'a> {
    pub game: &'a Game,
    pub look: Look,
    pub canvas: Canvas,
    pub scale: f32,
    /// The row that everybody sits on.
    pub ground: f32,
    pub clock: f32,
}

impl<'a> Scene<'a> {
    /// `least` is how many dots there must be from top to bottom. With room for twice as many, a dot is twice as big.
    pub fn new(game: &'a Game, area: Rect, least: i32) -> Self {
        let canvas = Canvas::new(area);
        let scale = (canvas.h / least).max(1) as f32;
        let ground = canvas.h as f32 / scale - 1.0;
        Self { game, look: game.look(), canvas, scale, ground, clock: game.clock }
    }

    pub fn dot(&mut self, x: f32, y: f32, color: Rgb, amount: f32) {
        self.canvas.dot(x * self.scale, y * self.scale, self.scale, color, amount);
    }

    pub fn place(&self, x: f32, y: f32) -> Place {
        Place::new(x * self.scale, y * self.scale, self.scale)
    }

    pub fn sprite(&mut self, name: &str, x: f32, y: f32) {
        let place = self.place(x, y);
        self.put(name, place);
    }

    pub fn put(&mut self, name: &str, place: Place) {
        if let Some(sprite) = self.game.sprites.get(name) {
            self.canvas.outline(sprite, place, 0.4);
            self.canvas.sprite(sprite, place, &|c| self.look.repaint(c));
        }
    }

    pub fn line(&mut self, from: (f32, f32), to: (f32, f32), wide: f32, color: Rgb) {
        let s = self.scale;
        self.canvas.line((from.0 * s, from.1 * s), (to.0 * s, to.1 * s), wide * s, color);
    }

    pub fn shadow(&mut self, x: f32, half: f32) {
        for dx in -(half as i32)..=half as i32 {
            let away = (dx as f32 / half).abs();
            self.dot(x + dx as f32, self.ground, (6, 4, 10), 0.6 - away * 0.3);
        }
    }

    /// You, sitting. Gives back where your neck is, to know where the hands go.
    pub fn you(&mut self, x: f32, gaze: Gaze, nod: f32) -> f32 {
        self.hero("body-low", x, 0.0, gaze, nod)
    }

    /// The same, but you can choose how you stand, and how high you jump.
    pub fn hero(&mut self, pose: &str, x: f32, hop: f32, gaze: Gaze, nod: f32) -> f32 {
        let (Some(body), Some(head)) = (self.game.sprites.get(pose), self.game.sprites.get(&self.look.head)) else { return self.ground };
        self.shadow(x, 7.0);
        let neck = self.ground - hop - body.height as f32 + nod;
        let (stands, top) = (self.place(x, self.ground - hop), self.place(x, neck));
        let shut = gaze == Gaze::Shut || self.clock % 4.1 < 0.13;
        let head = head.looking(if shut { Gaze::Shut } else { gaze });
        let hat = self.look.hat.as_ref().and_then(|h| self.game.sprites.get(h));
        self.parts(&[(Some(body), stands), (Some(&head), top), (hat, top)]);
        neck
    }

    /// First the dark edge around all of them, and then the parts.
    pub fn parts(&mut self, parts: &[(Option<&Sprite>, Place)]) {
        for (part, place) in parts {
            if let Some(part) = part {
                self.canvas.outline(part, *place, 0.5);
            }
        }
        for (part, place) in parts {
            if let Some(part) = part {
                self.canvas.sprite(part, *place, &|c| self.look.repaint(c));
            }
        }
    }

    /// An arm in your sleeve's colour, with a hand at the end.
    pub fn arm(&mut self, neck: f32, x: f32, hand: (f32, f32)) {
        let sleeve = self.look.repaint((44, 90, 94));
        self.line((x + 1.5, neck + 2.5), hand, 1.8, sleeve);
        self.dot(hand.0 - 0.5, hand.1 - 0.5, SKIN, 1.0);
        self.dot(hand.0 + 0.5, hand.1 - 0.5, SKIN, 1.0);
        self.dot(hand.0 - 0.5, hand.1 + 0.5, SKIN, 1.0);
        self.dot(hand.0 + 0.5, hand.1 + 0.5, SKIN, 1.0);
    }

    pub fn blade(&mut self, hand: (f32, f32), angle: f32) {
        if let Some(weapon) = self.game.sprites.get(&self.look.weapon) {
            let at = (hand.0 * self.scale, hand.1 * self.scale);
            self.canvas.turned(weapon, (1.5, weapon.height as f32 / 2.0), at, angle, self.scale, &|c| self.look.repaint(c));
        }
    }

    /// Only the eyes, for somebody who stands in the dark.
    pub fn eyes(&mut self, sprite: &Sprite, x: f32, ground: f32, amount: f32) {
        let (left, top) = (x - sprite.width as f32 / 2.0, ground - sprite.height as f32);
        let mut spots: Vec<(i32, i32)> = sprite.eyes.iter().flat_map(|e| e.white.iter().chain(&e.pupil)).copied().collect();
        if spots.is_empty() {
            // Some have small yellow eyes. They glow all the better.
            let glows = |(x, y): &(i32, i32)| sprite.at(*x, *y).is_some_and(|(r, g, b)| r > 220 && g > 180 && b < 150);
            spots = (0..sprite.height as i32 / 2).flat_map(|y| (0..sprite.width as i32).map(move |x| (x, y))).filter(glows).collect();
        }
        for (ex, ey) in spots {
            if let Some(color) = sprite.at(ex, ey) {
                self.dot(left + ex as f32 + 0.5, top + ey as f32 + 0.5, color, amount);
            }
        }
    }

    pub fn moth(&mut self, x: f32, y: f32, flies: bool) {
        let up = flies && (self.clock * 14.0).sin() > 0.0;
        self.sprite(if up { "moth-up" } else { "moth-down" }, x, y);
    }

    /// Small shapes that go up and fade: letters of a sleeper, notes, hearts.
    pub fn rises(&mut self, shape: &[(i32, i32)], from: (f32, f32), own: f32, color: Rgb) {
        if (0.0..1.0).contains(&own) {
            for (dx, dy) in shape {
                self.dot((from.0 + own * 4.0 + *dx as f32).floor(), (from.1 - own * 9.0 + *dy as f32).floor(), color, 1.0 - own * own);
            }
        }
    }
}
