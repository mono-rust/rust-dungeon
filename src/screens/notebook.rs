//! Your notebook: the ideas you've read about, the errors you've met, and the spells you wrote.

use super::{Go, Screen, duel::Duel, go_on, lesson, open_page, promotion::what_is_next, reader::Reader};
use crate::bugs;
use crate::charm;
use crate::content::{DOCS_HOME, Role};
use crate::friends;
use crate::game::Game;
use crate::lint;
use crate::sound::{Mood, Noise, Throat, things};
use crate::paint::{self, bold, fg};
use crate::rank;
use crate::rewards;
use crate::sketch;
use ratatui::{
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent},
    layout::Rect,
    text::{Line, Span},
};

const TABS: [&str; 5] = ["Ideas", "Errors", "Fights", "Diary", "You"];

pub struct Notebook {
    tab: usize,
    at: usize,
    scroll: usize,
    /// How long you've been looking at this line, and whether it has said hello.
    since: f32,
    greeted: bool,
    /// The line you were on before this one.
    before: usize,
}

impl Notebook {
    pub fn new() -> Self {
        Self { tab: 0, at: 0, scroll: 0, since: 0.0, greeted: false, before: 0 }
    }

    /// The names on the left side of the open tab: (id, what to show).
    fn rows(&self, game: &Game) -> Vec<(String, String)> {
        match self.tab {
            0 => game
                .floors
                .iter()
                .flat_map(|f| &f.lessons)
                .filter(|l| game.save.read.contains(&l.id))
                .map(|l| (l.id.clone(), l.title.clone()))
                .collect(),
            1 => game
                .save
                .errors
                .keys()
                .map(|code| (code.clone(), format!("{code}  {}", lint::meaning(code).map_or("?", |(n, _)| n))))
                .collect(),
            3 => {
                let mut pages = game.save.pages.clone();
                pages.sort();
                pages.iter().map(|(f, p)| (format!("{f}/{p}"), format!("Floor {f}, page {}", p + 1))).collect()
            }
            4 => {
                let now = ("now".to_string(), "Your adventure".to_string());
                let first = ("0".to_string(), format!("★ {}", rank::FIRST));
                let ranks = game.ranks();
                let mine = ranks.iter().take(game.rank()).enumerate().map(|(i, (_, r))| ((i + 1).to_string(), format!("★ {}", r.name)));
                let next = game.to_next_rank().map(|_| ("next".to_string(), "☆ ?".to_string()));
                [now, first].into_iter().chain(mine).chain(next).collect()
            }
            _ => game
                .floors
                .iter()
                .flat_map(|f| &f.fights)
                .filter_map(|f| {
                    let stars = game.save.beaten.get(&f.id)?;
                    let count = 1 + stars.alone as usize + stars.sharp as usize;
                    let part = if f.role == Role::Boss && f.id.contains('-') { " (cry)" } else { "" };
                    Some((f.id.clone(), format!("{}{} {}{part}", "★".repeat(count), "☆".repeat(3 - count), f.name)))
                })
                .collect(),
        }
    }

    /// Whoever it's about, under the words, if there's room for them.
    fn picture(&self, game: &Game, buf: &mut Buffer, page: Rect, words: u16, id: &str) {
        let free = page.height.saturating_sub(words + 1);
        let area = |high: u16| Rect::new(page.x, page.bottom() - high, page.width, high);
        match self.tab {
            1 if free >= 13 => {
                let codes: Vec<String> = game.save.errors.keys().cloned().collect();
                bugs::shelf(game, buf, area(free.min(40)), &codes, bugs::slide(self.before as f32, self.at as f32, self.since));
            }
            3 if free >= 12 => {
                if let Some((floor, page)) = place_of(id) {
                    sketch::draw(game, buf, area(free.min(34)), floor, page);
                }
            }
            0 if free >= 7 => charm::portrait(game, buf, area(free.min(16)), id),
            2 => {
                let Some((floor, fight)) = game.floors.iter().find_map(|f| f.fights.iter().find(|x| x.id == id).map(|x| (f, x))) else { return };
                let least = game.sprites.get(&fight.sprite).map_or(11, |s| s.rows() + 3);
                if free >= least {
                    friends::portrait(game, buf, area(free.min(least * 2).min(24)), &fight.sprite, floor.scenery, self.since);
                }
            }
            4 if id == "now" && free >= 14 => friends::photo(game, buf, area(free.min(28))),
            // The first name you had down here was free, so there's no medal for it.
            4 if free >= 12 => match id.parse() {
                Ok(rank) if rank > 0 => rewards::draw_medal(game, buf, area(free.min(24)), rank),
                _ => {}
            },
            _ => {}
        }
    }

    fn page(&self, game: &Game, id: &str, width: u16) -> Vec<Line<'static>> {
        match self.tab {
            0 => {
                let Some(lesson) = game.lesson(id) else { return Vec::new() };
                let mut lines = paint::wrap(&lesson.remember, width, bold(paint::TEXT));
                lines.push(Line::default());
                for [word, meaning] in &lesson.words {
                    lines.extend(paint::wrap(&format!("«{word}»  {meaning}"), width, fg(paint::SOFT)));
                }
                let (right, wrong) = game.save.calls.get(id).copied().unwrap_or_default();
                if right + wrong > 0 {
                    lines.push(Line::default());
                    lines.push(Line::styled(format!("In scraps you got {right} of {} sparks about this right.", right + wrong), fg(paint::SOFT)));
                }
                lines
            }
            1 => {
                let count = game.save.errors.get(id).copied().unwrap_or(0);
                let what = lint::meaning(id).map_or("Lint has no words for this one yet.", |(_, w)| w);
                let mut lines = paint::wrap(what, width, fg(paint::TEXT));
                lines.push(Line::default());
                let times = if count == 1 { "once".to_string() } else { format!("{count} times") };
                lines.push(Line::styled(format!("You've met it {times}."), fg(paint::SOFT)));
                lines
            }
            3 => {
                let text = place_of(id).and_then(|(f, p)| game.floors.get(f - 1)?.pages.get(p).cloned()).unwrap_or_default();
                paint::wrap(&text, width, fg(paint::TEXT))
            }
            4 => match id {
                "now" => numbers(game),
                "next" => paint::wrap(&format!("{} A rank doesn't make you stronger. It just sounds good.", what_is_next(game)), width, fg(paint::SOFT)),
                _ => {
                    let rank = id.parse::<usize>().ok().and_then(|n| n.checked_sub(1)).and_then(|n| game.ranks().get(n).map(|(_, r)| r.says.clone()));
                    let says = rank.unwrap_or("\"That's what it says on the sign next to the hole,\" says Lint. \"They put it up after the first hundred.\"".into());
                    paint::wrap(&says, width, fg(paint::TEXT))
                }
            },
            _ => {
                let Some((fight, code)) = game.last_solved(id) else { return Vec::new() };
                let mut lines = paint::wrap(&fight.goal, width, fg(paint::SOFT));
                lines.push(Line::default());
                lines.extend(paint::code(code.trim_end()));
                lines
            }
        }
    }
}

/// The floor and the number of a page of the diary.
fn place_of(id: &str) -> Option<(usize, usize)> {
    let (floor, page) = id.split_once('/')?;
    Some((floor.parse().ok()?, page.parse().ok()?))
}

/// Everything about you that can be counted.
fn numbers(game: &Game) -> Vec<Line<'static>> {
    let save = &game.save;
    // A boss has two fights, but it's one monster.
    let monsters = || game.floors.iter().flat_map(|f| &f.fights).filter(|f| !matches!(f.role, Role::Golem | Role::Boss));
    let beaten = monsters().filter(|f| save.beaten.contains_key(&f.id)).count() + save.cleared.len();
    let (right, asked) = save.calls.values().fold((0, 0), |(r, all), (right, wrong)| (r + right, all + right + wrong));
    let (known, ideas) = game.ideas();
    let floor = game.floor();
    let rows = [
        ("They call you", game.title()),
        ("Time played", rank::time(save.played)),
        ("Where", format!("floor {}, {}", floor.number, floor.name)),
        ("Ideas proven", format!("{known} of {ideas}")),
        ("Monsters", format!("{beaten} of {}", monsters().count() + game.floors.len())),
        ("Scraps won", save.scraps_won.to_string()),
        ("Sparks", if asked == 0 { "none yet".into() } else { format!("{right} of {asked} right") }),
        ("Errors met", format!("{} kinds, {} in all", save.errors.len(), save.errors.values().sum::<usize>())),
        ("Things to wear", format!("{} of {}", save.gear.len(), game.wardrobe.gear.len())),
        ("Diary pages", format!("{} of {}", save.pages.len(), game.floors.iter().map(|f| f.pages.len()).sum::<usize>())),
        ("Fainted", match save.faints {
            0 => "never".into(),
            1 => "once. It happens".into(),
            n => format!("{n} times. Poor Lint"),
        }),
    ];
    let mut lines = Vec::new();
    for (i, (name, value)) in rows.into_iter().enumerate() {
        let style = if i < 2 { bold(paint::GOLD) } else { fg(paint::TEXT) };
        lines.push(Line::from(vec![Span::styled(format!("{name:<16}"), fg(paint::SOFT)), Span::styled(value, style)]));
        if i == 1 {
            lines.push(Line::default());
        }
    }
    lines
}

impl Screen for Notebook {
    fn has_a_mark(&self) -> bool {
        true
    }

    fn key(&mut self, key: KeyEvent, game: &mut Game) -> Go {
        let rows = self.rows(game);
        (self.since, self.greeted, self.before) = (0.0, false, self.at);
        match key.code {
            KeyCode::Esc | KeyCode::Char('q' | 'n') => return Go::Close,
            KeyCode::Tab | KeyCode::Right | KeyCode::Char('l') => {
                game.sound.play(Noise::Page);
                self.tab = (self.tab + 1) % TABS.len();
                (self.at, self.scroll, self.before) = (0, 0, 0);
            }
            KeyCode::BackTab | KeyCode::Left | KeyCode::Char('h') => {
                game.sound.play(Noise::Page);
                self.tab = (self.tab + TABS.len() - 1) % TABS.len();
                (self.at, self.scroll, self.before) = (0, 0, 0);
            }
            KeyCode::Up | KeyCode::Char('k') if !rows.is_empty() => self.at = (self.at + rows.len() - 1) % rows.len(),
            KeyCode::Down | KeyCode::Char('j') if !rows.is_empty() => self.at = (self.at + 1) % rows.len(),
            _ => {}
        }
        let Some((id, _)) = rows.get(self.at) else { return Go::Stay };
        match self.tab {
            0 => {
                let Some(idea) = game.lesson(id).cloned() else { return Go::Stay };
                match key.code {
                    KeyCode::Char('m') => return Go::Open(Box::new(Reader::more(&idea))),
                    KeyCode::Char('r') => return Go::Open(Box::new(Reader::reference(&idea))),
                    _ if go_on(&key) => return Go::Open(Box::new(lesson::Lesson::new(idea, game))),
                    _ => {}
                }
            }
            1 if key.code == KeyCode::Char('r') || key.code == KeyCode::Enter => {
                open_page(&format!("{DOCS_HOME}error_codes/{id}.html"));
            }
            2 if go_on(&key) => {
                let Some(fight) = game.meet(id) else { return Go::Stay };
                return Go::Open(Box::new(Duel::rematch(fight, game)));
            }
            _ => {}
        }
        Go::Stay
    }

    fn tick(&mut self, game: &mut Game, dt: f32) -> Go {
        self.since += dt;
        // It says hello when you stop at it, and not to somebody who only leafs through.
        if self.tab == 2 && !self.greeted && self.since > 0.35 {
            self.greeted = true;
            let rows = self.rows(game);
            if let Some(fight) = rows.get(self.at).and_then(|(id, _)| game.fight(id)) {
                let voice = Throat::of(&fight.sprite, fight.role == Role::Boss);
                if let Some(thing) = things::of(&fight.sprite) {
                    game.sound.play(thing);
                }
                game.sound.play(Noise::Voice(voice, Mood::Hello).loud(0.6));
            }
        }
        Go::Stay
    }

    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        let mut spans = vec![Span::styled("  Notebook   ", bold(paint::GOLD))];
        for (i, tab) in TABS.iter().enumerate() {
            let style = if i == self.tab { bold(paint::NIGHT).bg(paint::GOLD) } else { fg(paint::SOFT) };
            spans.push(Span::styled(format!(" {tab} "), style));
            spans.push(Span::raw(" "));
        }
        buf.set_line(area.x, area.y, &Line::from(spans), area.width);
        let rows = self.rows(game);
        let body = Rect::new(area.x, area.y + 1, area.width, area.height - 2);
        let list = paint::panel(buf, Rect { width: 32, ..body }, "", paint::EDGE);
        let page = paint::panel(buf, Rect { x: body.x + 32, width: body.width - 32, ..body }, "", paint::EDGE);
        let page = Rect::new(page.x + 1, page.y + 1, page.width - 2, page.height - 1);
        let high = list.height as usize;
        self.scroll = self.scroll.clamp((self.at + 1).saturating_sub(high), self.at);
        for (i, (_, text)) in rows.iter().enumerate().skip(self.scroll).take(high) {
            let on = i == self.at;
            let style = if on { bold(paint::GOLD) } else { fg(paint::TEXT) };
            let y = list.y + (i - self.scroll) as u16;
            buf.set_stringn(list.x, y, format!("{} {text}", if on { "▶" } else { " " }), list.width as usize, style);
        }
        match rows.get(self.at) {
            Some((id, _)) => {
                let lines = self.page(game, id, page.width);
                self.picture(game, buf, page, lines.len() as u16, id);
                paint::write(buf, page, lines);
            }
            None => {
                let text = [
                    "Nothing here yet. Glowing stones fill this page.",
                    "No errors yet! Don't worry, they're coming. Each new one is worth a shard, so go and break something.",
                    "No fights won yet. The first monster is waiting.",
                    "Somebody was here before you, and kept a diary. The pages are all over the place.",
                    "",
                ][self.tab];
                let lines = paint::wrap(text, page.width, fg(paint::SOFT));
                let free = page.height.saturating_sub(lines.len() as u16 + 1);
                if self.tab == 1 && free >= 13 {
                    let high = free.min(40);
                    bugs::shelf(game, buf, Rect::new(page.x, page.bottom() - high, page.width, high), &[], 0.0);
                }
                paint::write(buf, page, lines);
            }
        }
        let footer = Rect::new(area.x, area.bottom() - 1, area.width, 1);
        let mut keys = vec![("Tab", "page"), ("↑ ↓", "choose")];
        match self.tab {
            0 => keys.extend([("Enter", "again"), ("m", "read more"), ("r", "reference")]),
            1 => keys.push(("r", "official page")),
            2 => {
                let more = rows.get(self.at).and_then(|(id, _)| game.fight(id)).is_some_and(|f| f.problems() > 1);
                keys.push(("Enter", if more { "fight it again, with a new problem" } else { "fight it again" }));
            }
            _ => {}
        }
        keys.push(("Esc", "close"));
        paint::keys(buf, footer, &keys);
    }
}
