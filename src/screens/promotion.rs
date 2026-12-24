//! They call you something new. Lint has come to tell you.

use super::{Go, Screen, go_on, wardrobe::draw_figure};
use crate::game::Game;
use crate::paint::{self, bold, fg};
use crate::pixels;
use crate::sound::Noise;
use crate::stage::Stage;
use ratatui::{
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent},
    layout::Rect,
    text::Line,
};

pub struct Promotion {
    stage: Stage,
    age: f32,
}

/// Opens if there's a rank you haven't been told about.
pub fn due(game: &mut Game) -> Go {
    let rank = game.rank();
    if rank <= game.save.rank_seen {
        return Go::Stay;
    }
    game.save.rank_seen = rank;
    game.store();
    let mut stage = Stage::new(game.look(), &[]);
    stage.cheer();
    game.sound.play(Noise::Treasure.loud(1.0).pitch(1.122));
    Go::Open(Box::new(Promotion { stage, age: 0.0 }))
}

/// "3 more ideas until the next one."
pub(super) fn what_is_next(game: &Game) -> String {
    match game.to_next_rank() {
        Some(1) => "One more idea, and they'll have to think of something new.".into(),
        Some(n) => format!("{n} more ideas until the next one."),
        None => "There's nothing above this yet. They're still digging.".into(),
    }
}

impl Screen for Promotion {
    fn key(&mut self, key: KeyEvent, _game: &mut Game) -> Go {
        if go_on(&key) || key.code == KeyCode::Esc { Go::Close } else { Go::Stay }
    }

    fn tick(&mut self, game: &mut Game, dt: f32) -> Go {
        // One cheer isn't enough for this.
        let round = |age: f32| (age / 2.4) as u32;
        if round(self.age + dt) > round(self.age) {
            self.stage.cheer();
        }
        self.age += dt;
        self.stage.tick(dt);
        self.stage.sing(&mut game.sound);
        Go::Stay
    }

    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        let wide = 66.min(area.width);
        let left = area.x + (area.width - wide) / 2;
        let high = (area.height - 10).min(20);
        let top = area.y + (area.height - 1).saturating_sub(high + 9) / 2;
        let frame = Rect::new(left, top, wide, high);
        draw_figure(&mut self.stage, game.look(), game, buf, frame, "They call you something new");
        confetti(buf, Rect::new(left + 1, top + 1, wide - 2, high - 2), self.age);
        let title = format!("★  {}  ★", game.title());
        // The title opens from the middle, like a curtain.
        let (long, half) = (title.chars().count(), (self.age * 40.0) as usize);
        let hidden = (long / 2).saturating_sub(half);
        let seen: String = title.chars().enumerate().map(|(i, c)| if i < hidden || i + hidden >= long { ' ' } else { c }).collect();
        paint::center(buf, Rect::new(left, top + high, wide, 1), Line::styled(seen, bold(paint::GOLD)));
        let says = game.rank().checked_sub(1).map(|n| game.ranks()[n].1.says.clone()).unwrap_or_default();
        let mut lines = paint::wrap(&says, wide - 4, fg(paint::TEXT));
        lines.push(Line::default());
        lines.extend(paint::wrap(&what_is_next(game), wide - 4, fg(paint::SOFT)));
        paint::write(buf, Rect::new(left + 2, top + high + 2, wide - 4, 6), lines);
        paint::keys(buf, Rect::new(area.x, area.bottom() - 1, area.width, 1), &[("Enter", "go on")]);
    }
}

/// Small bits of paper, falling and swaying. Each one works out where it is from its own number and
/// the time, so nothing has to be remembered.
fn confetti(buf: &mut Buffer, area: Rect, age: f32) {
    const PAPER: [(u8, u8, u8); 5] = [(242, 200, 90), (120, 200, 230), (240, 120, 130), (130, 210, 120), (180, 130, 230)];
    // Two pixels stand on top of each other in every cell.
    let high = area.height as f32 * 2.0;
    for i in 0..40u32 {
        let own = |salt: u32| ((i.wrapping_mul(2654435761).rotate_left(salt) >> 8) & 1023) as f32 / 1023.0;
        let fall = age * (7.0 + own(3) * 7.0) - own(7) * high;
        if fall < 0.0 {
            continue;
        }
        let x = own(11) * area.width as f32 + (age * 1.7 + own(17) * 6.0).sin() * 2.0;
        let y = (fall % high) as u16;
        if x < 0.0 || x as u16 >= area.width {
            continue;
        }
        // It turns while it falls, and from the side you can't see it.
        if (age * 6.0 + own(23) * 6.0).sin() < -0.6 {
            continue;
        }
        let cell = &mut buf[(area.x + x as u16, area.y + y / 2)];
        let (top, bottom) = match cell.symbol() {
            "▀" => (cell.fg, cell.bg),
            "▄" => (cell.bg, cell.fg),
            "█" => (cell.fg, cell.fg),
            _ => (cell.bg, cell.bg),
        };
        let paper = pixels::color(PAPER[i as usize % PAPER.len()]);
        let (top, bottom) = if y.is_multiple_of(2) { (paper, bottom) } else { (top, paper) };
        cell.set_symbol("▀").set_fg(top).set_bg(bottom);
    }
}
