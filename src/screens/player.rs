//! Your player folder: where it is, how to make a backup, and going back to an earlier one.

use super::{Go, Screen, go_on, open_folder};
use crate::game::Game;
use crate::paint::{self, bold, fg};
use crate::player::{self, Backup, By};
use crate::rank;
use crate::sound::Noise;
use ratatui::{
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent},
    layout::Rect,
    text::{Line, Span},
};

pub struct Player {
    backups: Vec<Backup>,
    at: usize,
    /// Asking whether to really go back to the one you've picked.
    sure: bool,
    /// What just happened, and whether it's good news.
    said: Option<(String, bool)>,
}

impl Player {
    pub fn new(game: &Game) -> Self {
        let backups = game.folder().map(player::backups).unwrap_or_default();
        Self { backups, at: 0, sure: false, said: None }
    }

    fn look_again(&mut self, game: &Game) {
        self.backups = game.folder().map(player::backups).unwrap_or_default();
        self.at = self.at.min(self.backups.len().saturating_sub(1));
    }

    fn go_back(&mut self, game: &mut Game) {
        let Some(backup) = self.backups.get(self.at).cloned() else { return };
        self.said = Some(match game.go_back_to(&backup) {
            Ok(()) => (format!("You're back at {}. What you had until now is at the top of the list.", backup.what()), true),
            Err(e) => (format!("That didn't work, and nothing has changed: {e}"), false),
        });
        self.at = 0;
        self.look_again(game);
    }
}

impl Screen for Player {
    fn key(&mut self, key: KeyEvent, game: &mut Game) -> Go {
        if self.sure {
            self.sure = false;
            if key.code == KeyCode::Char('y') {
                self.go_back(game);
                game.sound.play(Noise::Boost);
            }
            return Go::Stay;
        }
        let count = self.backups.len();
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => return Go::Close,
            KeyCode::Up | KeyCode::Char('k') if count > 0 => self.at = (self.at + count - 1) % count,
            KeyCode::Down | KeyCode::Char('j') if count > 0 => self.at = (self.at + 1) % count,
            KeyCode::Char('o') => {
                let opened = game.folder().is_some_and(open_folder);
                self.said = (!opened).then(|| ("I can't open it for you. But that's where it is, up there.".into(), false));
            }
            KeyCode::Char('b') => {
                self.said = Some(match game.back_up(By::You) {
                    Ok(Some(_)) => ("Done. It's in \"backups\", and it stays there until you delete it.".into(), true),
                    Ok(None) => ("There's nothing to keep yet. Your adventure hasn't begun.".into(), false),
                    Err(e) => (format!("That didn't work: {e}"), false),
                });
                game.sound.play(Noise::Pick);
                self.at = 0;
                self.look_again(game);
            }
            _ if go_on(&key) && count > 0 => self.sure = true,
            _ => {}
        }
        Go::Stay
    }

    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        let body = Rect { height: area.height - 1, ..area };
        let inner = paint::panel(buf, body, "Your player folder", paint::GOLD);
        let inner = Rect::new(inner.x + 2, inner.y, inner.width - 4, inner.height);
        let folder = game.folder().map_or("nowhere: no home folder found".into(), |f| f.display().to_string());
        let mut lines = paint::wrap("Everything you have is in one folder: your floors, moves, gear, stars, rank, code and playtime.", inner.width, fg(paint::TEXT));
        lines.push(Line::default());
        lines.extend(paint::wrap_spans(vec![Span::styled(folder, bold(paint::CYAN))], inner.width as usize));
        lines.push(Line::default());
        let how = "«To be safe», quit the game and copy that folder to another place, such as a USB stick. «To put it back», here or on another computer, quit the game, give the folder that's there another name, and put your copy in its place.";
        lines.extend(paint::wrap(how, inner.width, fg(paint::TEXT)));
        lines.push(Line::default());
        if let Some((said, good)) = &self.said {
            lines.extend(paint::wrap(said, inner.width, bold(if *good { paint::GREEN } else { paint::EMBER })));
        }
        lines.push(match &game.save.dungeon {
            _ if self.backups.is_empty() => Line::styled("There are no backups yet. The game makes one each time you start it.", fg(paint::SOFT)),
            Some(d) => Line::styled(format!("Now: floor {}, {} played. Your backups:", d.floor, rank::time(game.save.played)), fg(paint::SOFT)),
            None => Line::styled("Your backups:", fg(paint::SOFT)),
        });
        let used = paint::write(buf, inner, lines);
        let list = Rect { y: inner.y + used, height: inner.height.saturating_sub(used), ..inner };
        let high = list.height as usize;
        let skip = (self.at + 1).saturating_sub(high);
        for (i, backup) in self.backups.iter().enumerate().skip(skip).take(high) {
            let on = i == self.at;
            let pieces = format!("{} piece{} of gear", backup.gear, if backup.gear == 1 { "" } else { "s" });
            let (mark, floor) = (if on { "▶" } else { " " }, format!("floor {}", backup.floor));
            let whose = if backup.automatic { "" } else { "yours" };
            let text = format!("{mark} {floor:<10}{:<20}{pieces:<20}{:<16}{whose}", rank::time(backup.played as f64), backup.age());
            let style = if on { bold(paint::GOLD) } else { fg(paint::TEXT) };
            buf.set_stringn(list.x, list.y + (i - skip) as u16, text, list.width as usize, style);
        }
        let footer = Rect::new(area.x, area.bottom() - 1, area.width, 1);
        let mut keys = vec![("o", "open the folder"), ("b", "back up now")];
        if !self.backups.is_empty() {
            keys.extend([("↑ ↓", "choose"), ("Enter", "go back to it")]);
        }
        keys.push(("Esc", "close"));
        paint::keys(buf, footer, &keys);
        if self.sure
            && let Some(backup) = self.backups.get(self.at)
        {
            let inner = paint::popup(buf, area, 56, 6, "Go back?", paint::GOLD);
            let text = format!("You go on from {}. What you have now gets a backup first. Press `y` to do it, or any other key to stay.", backup.what());
            paint::write(buf, inner, paint::wrap(&text, inner.width, fg(paint::TEXT)));
        }
    }
}
