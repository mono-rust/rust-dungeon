//! How one screen turns into the next one.
//!
//! The screens know nothing about it. `main.rs` draws the new one as always, and then the veil
//! lies over it: it still has the old picture, and mixes the two. While that happens your keys already
//! go to the new screen, so it never makes you wait.

use crate::pixels::mix;
use ratatui::{buffer::Buffer, style::Color};

const NIGHT: (u8, u8, u8) = (16, 12, 22);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Veil {
    /// The new one comes up out of the dark. For everything you open and close all the time.
    Fade,
    /// A circle closes around you, and opens again somewhere else. For fights.
    Circle,
    /// The old one flies up past you, because you're falling.
    Fall,
}

impl Veil {
    /// In seconds.
    pub fn lasts(self) -> f32 {
        match self {
            Self::Fade => 0.18,
            Self::Circle => 0.44,
            Self::Fall => 0.7,
        }
    }

    /// `t` goes from 0 to 1. `before` is the old picture, and `buf` has the new one. `from` and `to` are the places
    /// where you were looking, and where you should look now.
    pub fn draw(self, t: f32, before: &Buffer, buf: &mut Buffer, from: (u16, u16), to: (u16, u16)) {
        // Somebody has changed the size of the window in the middle of it.
        if before.area != buf.area {
            return;
        }
        let area = buf.area;
        match self {
            Self::Fade => each(buf, |_, _| 0.4 + 0.6 * t),
            Self::Circle => {
                let closes = t < 0.45;
                let part = if closes { 1.0 - t / 0.45 } else { (t - 0.45) / 0.55 };
                let heart = if closes { from } else { to };
                let corners = [(0, 0), (area.width, 0), (0, area.height), (area.width, area.height)];
                let far = corners.into_iter().map(|(x, y)| away(heart, x, y)).fold(0.0, f32::max) + EDGE;
                if closes {
                    buf.clone_from(before);
                }
                // Quick at the edge of the window, slow around the middle, where you look.
                each(buf, |x, y| ((part.powf(1.4) * far - away(heart, x, y)) / EDGE).clamp(0.0, 1.0));
            }
            Self::Fall => {
                let falls = t < 0.6;
                if falls {
                    let up = ((t / 0.6).powi(2) * area.height as f32) as u16;
                    slide(before, buf, up);
                    each(buf, |_, _| 1.0 - (t / 0.6) * 0.6);
                } else {
                    each(buf, |_, _| (t - 0.6) / 0.4);
                }
            }
        }
    }
}

/// How wide the edge of the circle is, in columns.
const EDGE: f32 = 9.0;

/// How far away a cell is, in columns. A row counts double, because it's twice as high as a column is wide.
fn away(from: (u16, u16), x: u16, y: u16) -> f32 {
    (x as f32 - from.0 as f32).hypot((y as f32 - from.1 as f32) * 2.0)
}

/// Turns the light of each cell down to what `light` says: 0 is dark, 1 is as it was.
fn each(buf: &mut Buffer, light: impl Fn(u16, u16) -> f32) {
    let area = buf.area;
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            let light = light(x - area.x, y - area.y);
            if light < 1.0 {
                let cell = &mut buf[(x, y)];
                (cell.fg, cell.bg) = (dim(cell.fg, light, (226, 219, 210)), dim(cell.bg, light, NIGHT));
            }
        }
    }
}

/// `usual` is for a cell that nobody has given a colour.
fn dim(color: Color, light: f32, usual: (u8, u8, u8)) -> Color {
    let color = if let Color::Rgb(r, g, b) = color { (r, g, b) } else { usual };
    crate::pixels::color(mix(NIGHT, color, light))
}

/// Moves the old picture up by so many rows. Below it there's nothing but the wind.
fn slide(before: &Buffer, buf: &mut Buffer, up: u16) {
    let area = buf.area;
    for y in 0..area.height {
        for x in 0..area.width {
            let to = (area.x + x, area.y + y);
            if y + up < area.height {
                buf[to] = before[(area.x + x, area.y + y + up)].clone();
                continue;
            }
            let cell = &mut buf[to];
            cell.reset();
            cell.set_bg(crate::pixels::color(NIGHT));
            // Some columns have a streak that flies past, each a different piece of the way.
            let own = (x as u32).wrapping_mul(2654435761) >> 16;
            if own.is_multiple_of(7) && (y as u32 + up as u32 * 2 + own).is_multiple_of(9) {
                cell.set_char('│').set_fg(Color::Rgb(96, 85, 110));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::layout::Rect;

    fn page(letter: &str) -> Buffer {
        let mut buf = Buffer::empty(Rect::new(0, 0, 40, 12));
        for cell in &mut buf.content {
            cell.set_symbol(letter).set_fg(Color::Rgb(200, 100, 50)).set_bg(Color::Rgb(40, 30, 60));
        }
        buf
    }

    /// Whatever happens in between, it begins close to the old picture and ends with the new one.
    #[test]
    fn it_ends_with_the_new_picture() {
        for veil in [Veil::Fade, Veil::Circle, Veil::Fall] {
            let (old, new) = (page("a"), page("b"));
            let mut buf = new.clone();
            veil.draw(1.0, &old, &mut buf, (13, 5), (20, 6));
            assert_eq!(buf, new, "{veil:?}");
        }
    }

    #[test]
    fn a_circle_begins_with_the_old_picture_and_is_dark_in_the_middle_of_it() {
        let (old, new) = (page("a"), page("b"));
        let mut buf = new.clone();
        Veil::Circle.draw(0.0, &old, &mut buf, (13, 5), (20, 6));
        assert_eq!(buf, old);
        let mut buf = new.clone();
        Veil::Circle.draw(0.45, &old, &mut buf, (13, 5), (20, 6));
        assert!(buf.content.iter().all(|c| c.bg == Color::Rgb(16, 12, 22)));
    }

    #[test]
    fn a_window_that_changes_its_size_is_no_problem() {
        let old = Buffer::empty(Rect::new(0, 0, 10, 5));
        for veil in [Veil::Fade, Veil::Circle, Veil::Fall] {
            let mut buf = page("b");
            veil.draw(0.3, &old, &mut buf, (13, 5), (20, 6));
            assert_eq!(buf, page("b"));
        }
    }
}
