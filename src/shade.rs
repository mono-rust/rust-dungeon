//! Makes flat pictures look round, and gives them eyes that move.
//!
//! The pictures in `content/sprites.txt` have one flat colour for each part. Nobody has to draw the
//! light: this file works it out from the shape, once, when the game starts. The same goes for the
//! eyes. So a new monster is lit, blinks and looks at you, and whoever drew it did nothing for it.

use crate::pixels::{Rgb, mix};

/// White as the pictures use it. What's around a pupil is always this.
const WHITE: Rgb = (244, 239, 226);
/// The darkest colour there is. A closed eye is a line of it.
pub const DARK: Rgb = (28, 21, 38);

/// One eye: its pixels, which of them are the pupil, and the colour of the skin above it.
#[derive(Debug, Clone, PartialEq)]
pub struct Eye {
    pub white: Vec<(i32, i32)>,
    pub pupil: Vec<(i32, i32)>,
    color: Rgb,
    lid: Rgb,
}

/// People have dark eyes and no white around them, because their faces are small.
const SKIN: Rgb = (234, 182, 142);

/// What eyes can do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Gaze {
    /// As they were drawn.
    #[default]
    Ahead,
    Left,
    Right,
    Up,
    Shut,
}

/// A picture, row by row. `None` is see-through.
pub struct Pixels<'a> {
    pub width: i32,
    pub height: i32,
    pub all: &'a [Option<Rgb>],
}

const AROUND: [(i32, i32); 4] = [(0, -1), (-1, 0), (1, 0), (0, 1)];

impl Pixels<'_> {
    fn at(&self, x: i32, y: i32) -> Option<Rgb> {
        let inside = (0..self.width).contains(&x) && (0..self.height).contains(&y);
        if inside { self.all[(y * self.width + x) as usize] } else { None }
    }

    /// How much light falls on each pixel: above zero is brighter, below is darker, in percent.
    ///
    /// The light comes from above and a little from the left. A pixel with nothing above it is the
    /// top of something, so it's bright. One with nothing below it is dark. In between it gets darker
    /// slowly, in a few steps and not smoothly, because this is pixel art.
    pub fn light(&self) -> Vec<i8> {
        let mut out = Vec::with_capacity(self.all.len());
        for y in 0..self.height {
            for x in 0..self.width {
                let Some(color) = self.at(x, y) else {
                    out.push(0);
                    continue;
                };
                // Eyes, teeth and mouths are read from far away. They stay as they were drawn.
                if color == WHITE || color == DARK {
                    out.push(0);
                    continue;
                }
                let open = |dx: i32, dy: i32| self.at(x + dx, y + dy).is_none();
                let edge = match () {
                    _ if open(0, -1) && !open(0, 1) => 24,
                    _ if open(-1, 0) && !open(1, 0) => 13,
                    _ if open(0, -2) && !open(0, 2) => 9,
                    _ if open(0, 1) && y > self.height / 3 => -26,
                    _ if open(1, 0) && !open(-1, 0) => -20,
                    _ if open(0, 2) && y > self.height / 2 => -13,
                    _ => 0,
                };
                // The lower half turns away from the light, the right side a bit too.
                let low = (y * 10 / self.height.max(1) - 5).max(0) * 2;
                let right = (x * 8 / self.width.max(1) - 5).max(0) * 2;
                out.push((edge - low - right).clamp(-34, 26) as i8);
            }
        }
        out
    }

    /// Finds the eyes: a small spot with white around it, not too far down. Down there it's teeth.
    pub fn eyes(&self) -> Vec<Eye> {
        let mut eyes: Vec<Eye> = Vec::new();
        let mut done = vec![false; self.all.len()];
        for y in 0..self.height {
            for x in 0..self.width {
                let Some(color) = self.at(x, y).filter(|c| *c != WHITE) else { continue };
                if done[(y * self.width + x) as usize] {
                    continue;
                }
                let pupil = self.spread((x, y), 5, |c| c == color);
                for (px, py) in &pupil {
                    done[(py * self.width + px) as usize] = true;
                }
                // Pupils are dark. Anything else with white around it is a horn, or popcorn.
                if pupil.len() > 4 || color != DARK {
                    continue;
                }
                let beside: Vec<(i32, i32)> = pupil.iter().flat_map(|(px, py)| AROUND.map(|(dx, dy)| (px + dx, py + dy))).filter(|p| !pupil.contains(p)).collect();
                let whites: Vec<&(i32, i32)> = beside.iter().filter(|(px, py)| self.at(*px, *py) == Some(WHITE)).collect();
                let skin = beside.iter().filter(|(px, py)| self.at(*px, *py) == Some(SKIN)).count();
                if pupil.len() <= 2 && skin * 3 >= beside.len() * 2 {
                    eyes.push(Eye { white: Vec::new(), pupil, color, lid: SKIN });
                    continue;
                }
                if y as f32 > self.height as f32 * 0.6 {
                    continue;
                }
                let Some(first) = whites.first().filter(|_| whites.len() * 2 >= beside.len()) else { continue };
                // A lot of white is no eye. It's a beard, or a sheep.
                let white = self.spread(**first, 14, |c| c == WHITE);
                if white.len() > 14 {
                    continue;
                }
                let top = white.iter().map(|p| p.1).min().unwrap_or(y).min(y);
                // The skin is what's above the eye, or below it if there's nothing or something odd.
                let skin = |dy: i32| self.at(x, dy).filter(|c| *c != DARK && *c != WHITE);
                let bottom = white.iter().map(|p| p.1).max().unwrap_or(y).max(y);
                let lid = skin(top - 1).or(skin(bottom + 1)).or(skin(top - 2)).unwrap_or((67, 56, 79));
                eyes.push(Eye { white, pupil, color, lid });
            }
        }
        // A dark spot right in the middle, between two eyes, is a nose.
        if eyes.len() > 2 {
            eyes.retain(|e| e.pupil.iter().any(|(x, y)| !e.pupil.contains(&(self.width - 1 - x, *y))));
        }
        eyes
    }

    /// The eye in this corner of the picture. Whatever has the colour of the lid isn't a part of it.
    pub fn eye_in(&self, (x, y, w, h): (i32, i32, i32, i32), lid: Rgb) -> Eye {
        let all = (y..y + h).flat_map(|y| (x..x + w).map(move |x| (x, y))).filter(|(x, y)| self.at(*x, *y).is_some_and(|c| c != lid));
        let (mut white, mut pupil): (Vec<_>, Vec<_>) = all.partition(|(x, y)| self.at(*x, *y) == Some(WHITE));
        if pupil.is_empty() {
            std::mem::swap(&mut white, &mut pupil);
        }
        let color = pupil.first().and_then(|(x, y)| self.at(*x, *y)).unwrap_or(DARK);
        Eye { white, pupil, color, lid }
    }

    /// All pixels that hang together with this one, as long as they fit. Stops after `most`.
    fn spread(&self, from: (i32, i32), most: usize, fits: impl Fn(Rgb) -> bool) -> Vec<(i32, i32)> {
        let mut found = vec![from];
        let mut next = 0;
        while next < found.len() && found.len() <= most {
            let (x, y) = found[next];
            next += 1;
            for (dx, dy) in AROUND {
                let at = (x + dx, y + dy);
                if !found.contains(&at) && self.at(at.0, at.1).is_some_and(&fits) {
                    found.push(at);
                }
            }
        }
        found
    }
}

impl Eye {
    /// The same eye in a mirror. `width` is how wide the whole picture is.
    pub fn mirrored(&self, width: i32) -> Self {
        let turn = |all: &[(i32, i32)]| all.iter().map(|(x, y)| (width - 1 - x, *y)).collect();
        Self { white: turn(&self.white), pupil: turn(&self.pupil), ..*self }
    }

    /// The pixels of this eye with their new colours. Empty if it stays as it is.
    pub fn look(&self, gaze: Gaze) -> Vec<((i32, i32), Rgb)> {
        let all = || self.white.iter().chain(&self.pupil).copied();
        let (dx, dy) = match gaze {
            Gaze::Ahead => return Vec::new(),
            Gaze::Shut => {
                // The lid comes down, and the lowest row is where it ends.
                let bottom = all().map(|p| p.1).max().unwrap_or(0);
                // Eyes without white are dark already, so what's left of them has to be paler, or nobody sees it.
                let line = if self.white.is_empty() { mix(self.lid, DARK, 0.4) } else { DARK };
                return all().map(|p| (p, if p.1 == bottom { line } else { self.lid })).collect();
            }
            Gaze::Left => (-1, 0),
            Gaze::Right => (1, 0),
            Gaze::Up => (0, -1),
        };
        let moved: Vec<(i32, i32)> = self.pupil.iter().map(|(x, y)| (x + dx, y + dy)).collect();
        // It's already looking that way as far as it can.
        if !moved.iter().all(|p| self.white.contains(p) || self.pupil.contains(p)) {
            return Vec::new();
        }
        all().map(|p| (p, if moved.contains(&p) { self.color } else { WHITE })).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixels;

    #[test]
    fn most_monsters_have_two_eyes() {
        let sprites = pixels::load();
        for name in ["blob", "odd-sock", "piggy-bank", "moody", "maybe", "mineotaur", "soup", "slime", "coat", "juggler", "head-her", "head-him"] {
            assert_eq!(sprites[name].eyes.len(), 2, "{name}");
        }
        for name in ["anvil", "sword", "net"] {
            assert!(sprites[name].eyes.is_empty(), "{name}");
        }
    }

    #[test]
    fn a_pupil_never_leaves_its_eye() {
        for (name, sprite) in pixels::load() {
            for eye in &sprite.eyes {
                for gaze in [Gaze::Left, Gaze::Right, Gaze::Up] {
                    let new = eye.look(gaze);
                    let dark = new.iter().filter(|(_, c)| *c == eye.color).count();
                    assert!(new.is_empty() || dark == eye.pupil.len(), "{name}: {gaze:?}");
                }
            }
        }
    }

    /// Every line in `eyes.txt` points at something, and it's gone when the eye is shut.
    #[test]
    fn everybody_in_the_list_can_blink() {
        let sprites = pixels::load();
        for line in include_str!("../content/eyes.txt").lines().filter(|l| !l.starts_with('#') && !l.is_empty()) {
            let sprite = &sprites[line.split(' ').next().unwrap()];
            let shut = sprite.looking(Gaze::Shut);
            for eye in &sprite.eyes {
                assert!(eye.white.iter().chain(&eye.pupil).any(|(x, y)| shut.at(*x, *y) != sprite.at(*x, *y)), "{line}");
            }
        }
    }

    #[test]
    fn light_comes_from_above() {
        let all = vec![Some((100, 100, 100)); 25];
        let light = Pixels { width: 5, height: 5, all: &all }.light();
        assert!(light[2] > 0 && light[22] < 0, "{light:?}");
    }
}
