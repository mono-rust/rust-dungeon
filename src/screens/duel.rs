//! Fights you win with code: guards, treasure keepers, bosses, and the forge.
//!
//! You write, the judge compiles, and then the result plays out as a fight, one call at a time.
//! A mistake the compiler finds costs nothing. A wrong answer costs a little health.

use super::{Go, Screen, ctrl, go_on, lesson::{fit, found_line, problem_line}, treasure::Treasure};
use crate::content::{Fight, Role};
use crate::editor::Editor;
use crate::game::{FIRST_BLADE, Game, Stars};
use crate::judge::{End, Event, Problem, Run, Verdict};
use crate::lint;
use crate::paint::{self, bold, fg};
use crate::pixels::{self, Effect};
use crate::scrap;
use crate::spell::{self, Prepared};
use crate::tokens;
use ratatui::{
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
    layout::Rect,
    text::{Line, Span},
};
use std::collections::VecDeque;
use std::sync::mpsc::Receiver;

/// The keys of the code editor, shared by every screen that has one.
pub(super) fn editor_key(editor: &mut Editor, key: &KeyEvent) {
    let with_ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    let with_alt = key.modifiers.contains(KeyModifiers::ALT);
    match key.code {
        KeyCode::Char('z') if with_ctrl => editor.undo(),
        KeyCode::Char('y') if with_ctrl => editor.redo(),
        KeyCode::Char('k') if with_ctrl => editor.delete_line(),
        KeyCode::Char('w' | 'h') if with_ctrl => editor.delete_word(),
        KeyCode::Char('a') if with_ctrl => editor.home(),
        KeyCode::Char('e') if with_ctrl => editor.end(),
        KeyCode::Char(_) if with_ctrl && !with_alt => {}
        KeyCode::Char(c) => editor.type_letter(c),
        KeyCode::Enter => editor.enter(),
        KeyCode::Tab => editor.tab(),
        KeyCode::BackTab => editor.back_tab(),
        KeyCode::Backspace if with_ctrl || with_alt => editor.delete_word(),
        KeyCode::Backspace => editor.backspace(),
        KeyCode::Delete => editor.delete(),
        KeyCode::Left if with_ctrl || with_alt => editor.word_left(),
        KeyCode::Right if with_ctrl || with_alt => editor.word_right(),
        KeyCode::Left => editor.left(),
        KeyCode::Right => editor.right(),
        KeyCode::Up => editor.up(1),
        KeyCode::Down => editor.down(1),
        KeyCode::PageUp => editor.up(10),
        KeyCode::PageDown => editor.down(10),
        KeyCode::Home => editor.home(),
        KeyCode::End => editor.end(),
        _ => {}
    }
}

enum Phase {
    Write,
    Judging(Receiver<Verdict>),
    Playing { events: VecDeque<Event>, run: Run, wait: f32 },
    /// Won. `own` shows Lint's version of the answer instead of the stars.
    Won { stars: Stars, length: usize, theirs: bool },
}

#[derive(Clone, PartialEq, Eq)]
enum Turn {
    Waiting,
    Hit(String),
    Missed { got: String, wanted: String },
}

/// What the panel at the bottom says. Built once, wrapped when drawn.
enum Message {
    Task,
    Hint,
    Lines { title: &'static str, lines: Vec<Line<'static>>, text: Vec<String> },
}

pub struct Duel {
    stages: Vec<Fight>,
    stage: usize,
    prepared: Prepared,
    is_forge: bool,
    editor: Editor,
    phase: Phase,
    message: Message,
    /// How many hints are open.
    hints: usize,
    turns: Vec<Turn>,
    /// The story of a boss battle, line by line.
    log: Vec<Line<'static>>,
    /// The golem's room as it looks right now.
    room: String,
    /// The compiler's complete message, when you ask for it.
    full: Option<(String, usize)>,
    last_problems: Vec<Problem>,
    // Health of the monster (0.0 to 1.0): where it is, and where the bar on the screen is.
    foe: f32,
    foe_shown: f32,
    /// In an arena: (your health, its health, both at the start).
    arena: Option<(i32, i32, i32, i32)>,
    flash: f32,
    shake: f32,
    ouch: f32,
    crumble: f32,
    fast: bool,
}

const FORGE: &str = "forge";

impl Duel {
    pub fn new(fight: Fight, game: &mut Game) -> Self {
        Self::with_stages(vec![fight], 0, false, game)
    }

    /// The boss: its stages one after the other. Stages you've already won stay won.
    pub fn boss(stages: Vec<Fight>, game: &mut Game) -> Self {
        let first = stages.iter().position(|f| !game.save.beaten.contains_key(&f.id)).unwrap_or(0);
        Self::with_stages(stages, first, false, game)
    }

    pub fn forge(game: &mut Game) -> Self {
        Self::with_stages(vec![forge_fight(game)], 0, true, game)
    }

    fn with_stages(stages: Vec<Fight>, stage: usize, is_forge: bool, game: &mut Game) -> Self {
        let prepared = Prepared::new(&stages[stage], &mut game.rng);
        let code = game.save.spells.get(&stages[stage].id).cloned().unwrap_or_else(|| stages[stage].start.clone());
        let turns = vec![Turn::Waiting; prepared.turns.len()];
        let room = stages[stage].map.clone();
        Self {
            room,
            stages,
            stage,
            prepared,
            is_forge,
            editor: Editor::new(&code),
            phase: Phase::Write,
            message: Message::Task,
            hints: 0,
            turns,
            log: Vec::new(),
            full: None,
            last_problems: Vec::new(),
            foe: 1.0,
            foe_shown: 1.0,
            arena: None,
            flash: 0.0,
            shake: 0.0,
            ouch: 0.0,
            crumble: 0.0,
            fast: false,
        }
    }

    fn fight(&self) -> &Fight {
        &self.stages[self.stage]
    }

    fn say(&mut self, title: &'static str, text: Vec<String>) {
        self.message = Message::Lines { title, lines: Vec::new(), text };
    }

    fn keep_code(&self, game: &mut Game) {
        game.save.spells.insert(self.fight().id.clone(), self.editor.text());
    }

    fn cast(&mut self, game: &mut Game) {
        let code = self.editor.text();
        self.keep_code(game);
        if let Err(e) = &game.compiler {
            let e = e.clone();
            return self.say("Lint", vec![format!("⟦{e}⟧")]);
        }
        if let Some(rule) = self.prepared.broken_rule(&code) {
            return self.say("Lint", vec![format!("⟦{rule}⟧")]);
        }
        self.editor.problems.clear();
        self.last_problems.clear();
        self.log.clear();
        self.room = self.fight().map.clone();
        self.arena = None;
        self.foe = 1.0;
        self.fast = false;
        self.turns.fill(Turn::Waiting);
        self.phase = Phase::Judging(game.shop.start(self.prepared.job(&code)));
    }

    fn hear(&mut self, verdict: Verdict, game: &mut Game) {
        self.phase = Phase::Write;
        match verdict {
            Verdict::Broken(why) => self.say("Lint", vec![format!("⟦{why}⟧")]),
            Verdict::Refused(problems) => {
                let new = game.meet_errors(&problems);
                let first = &problems[0];
                let mut lines = vec![problem_line(first)];
                lines.extend(new.iter().map(|code| found_line(code)));
                let mut text = vec![lint::explain(first)];
                if let Some(help) = first.help.first().filter(|_| first.yours) {
                    text.push(format!("‹The compiler suggests:› {help}"));
                }
                if problems.len() > 1 {
                    text.push(format!("‹There are {} errors. Start with this one, the others often go with it.›", problems.len()));
                }
                if first.yours && first.line > 0 {
                    self.editor.go_to(first.line, first.column);
                }
                self.editor.problems = problems.clone();
                self.last_problems = problems;
                self.shake = 0.25;
                self.message = Message::Lines { title: "The spell fizzles. It costs you nothing", lines, text };
            }
            Verdict::Ran(run) => {
                self.phase = Phase::Playing { events: run.events.clone().into(), run, wait: 0.15 };
                self.message = Message::Task;
            }
        }
    }

    /// Plays the next thing that happened. Gives back how long to wait after it.
    fn play(&mut self, event: Event, game: &mut Game) -> f32 {
        let count = self.turns.len().max(1) as f32;
        let now = self.turns.iter().position(|t| *t == Turn::Waiting);
        match event {
            Event::Turn(_) => 0.12,
            Event::Printed(text) => {
                self.log.push(Line::from(vec![Span::styled("you print: ", fg(paint::FAINT)), Span::styled(text, fg(paint::GREEN))]));
                0.02
            }
            Event::Answer { got, wanted } => {
                let hit = got == wanted;
                if let Some(i) = now {
                    self.turns[i] = if hit { Turn::Hit(got) } else { Turn::Missed { got, wanted } };
                }
                if hit {
                    self.foe -= 1.0 / count;
                    self.flash = 1.0;
                } else {
                    self.ouch = 1.0;
                }
                0.32
            }
            Event::Panic { text, line, wanted } => {
                if let Some(i) = now {
                    self.turns[i] = Turn::Missed { got: "panic!".into(), wanted };
                }
                let place = if line > 0 { format!(" on line {line}") } else { String::new() };
                self.log.push(Line::from(vec![Span::styled(format!("panic{place}: "), bold(paint::RED)), Span::styled(text, fg(paint::TEXT))]));
                self.ouch = 1.0;
                0.4
            }
            Event::Begin { hero, foe } => {
                self.arena = Some((hero, foe, hero, foe));
                0.2
            }
            Event::Round(text) => {
                self.log.push(Line::styled(text, bold(paint::GOLD)));
                0.22
            }
            Event::Called { call, gave } => {
                self.log.push(Line::from(vec![
                    Span::styled(format!("  {call}"), fg(paint::CYAN)),
                    Span::styled(" gives ", fg(paint::SOFT)),
                    Span::styled(gave, bold(paint::TEXT)),
                ]));
                0.2
            }
            Event::Picture(room) => {
                self.room = room;
                0.09
            }
            Event::Say(text) => {
                self.log.push(Line::styled(format!("  {text}"), fg(paint::SOFT)));
                0.18
            }
            Event::HurtFoe { damage, left, text } => {
                if let Some(a) = &mut self.arena {
                    a.1 = left;
                    self.foe = left as f32 / a.3.max(1) as f32;
                }
                self.flash = 1.0;
                self.log.push(Line::from(vec![
                    Span::styled(format!("  {text} "), fg(paint::TEXT)),
                    Span::styled(format!("-{damage}"), bold(paint::GREEN)),
                ]));
                0.28
            }
            Event::HurtHero { damage, left, text } => {
                if let Some(a) = &mut self.arena {
                    a.0 = left;
                }
                self.ouch = 1.0;
                self.log.push(Line::from(vec![
                    Span::styled(format!("  {text} "), fg(paint::TEXT)),
                    Span::styled(format!("-{damage}"), bold(paint::RED)),
                ]));
                0.28
            }
            Event::Win(text) => {
                self.log.push(Line::styled(text, bold(paint::GREEN)));
                0.5
            }
            Event::Lose(text) => {
                self.log.push(Line::styled(text, bold(paint::RED)));
                self.ouch = 1.0;
                let _ = game;
                0.3
            }
        }
    }

    /// The fight has played out. Who won?
    fn conclude(&mut self, run: Run, game: &mut Game) {
        let score = spell::score(&self.prepared, &run);
        self.phase = Phase::Write;
        if score.won {
            return self.won(run, game);
        }
        let mut text = Vec::new();
        match &run.end {
            End::Finished => {}
            End::TooSlow => {
                let place = run.events.iter().rev().find_map(|e| match e {
                    Event::Turn(show) => Some(format!("`{show}` never came back. ")),
                    _ => None,
                });
                text.push(format!(
                    "⟦{}The dungeon waited three seconds and then stopped it.⟧ Look for a loop that never ends.",
                    place.unwrap_or_default()
                ));
            }
            End::TooMuchMemory => text.push("⟦Your code asked for more than 256 megabytes, so the dungeon stopped it.⟧ Is something growing in a loop without end?".into()),
            End::StackOverflow => text.push("⟦Your function calls itself, and then again, and never stops.⟧".into()),
            End::Quit(why) => text.push(format!("⟦{why}⟧")),
        }
        let panic = run.events.iter().find_map(|e| match e {
            Event::Panic { text, line, .. } => Some((text.clone(), *line)),
            _ => None,
        });
        if let Some((what, line)) = panic {
            let place = if line > 0 { format!(" on line {line}") } else { String::new() };
            text.push(format!("⟦Your code stopped itself{place}: {what}.⟧ {}", lint::explain_panic(&what)));
            if line > 0 {
                self.editor.go_to(line, 1);
            }
        }
        let missed = self.turns.iter().zip(&self.prepared.turns).find_map(|(t, (show, _))| match t {
            Turn::Missed { got, wanted } if got != "panic!" => Some(format!("`{show}` gave ⟦{got}⟧, and it takes ⟨{wanted}⟩.")),
            _ => None,
        });
        text.extend(missed);
        if let Some(Event::Lose(why)) = run.events.iter().rev().find(|e| matches!(e, Event::Lose(_))) {
            text.push(format!("⟦{why}⟧"));
        }
        if self.is_forge {
            return self.say("The iron cracks", text);
        }
        // Never more than three, and never the last one. This is a place to try things.
        let cost = (score.turns - score.hits).clamp(1, 3) as i32;
        let cost = cost.min(game.save.hp - 1).max(0);
        game.save.hp -= cost;
        if cost > 0 {
            text.push(format!("‹It hits back: {cost} health.›"));
        }
        self.foe = 1.0;
        self.arena = None;
        self.say("It's still standing", text);
    }

    fn won(&mut self, run: Run, game: &mut Game) {
        self.foe = if self.is_forge { 1.0 } else { 0.0 };
        let length = tokens::length(&self.editor.text());
        if self.is_forge {
            game.save.blade = run
                .events
                .iter()
                .filter_map(|e| match e {
                    Event::Called { gave, .. } => gave.parse().ok(),
                    _ => None,
                })
                .collect();
            if game.save.blade.is_empty() {
                game.save.blade = FIRST_BLADE.to_vec();
            }
            game.save.blade_code = self.editor.text();
            game.store();
        } else {
            let stars = Stars { alone: self.hints == 0, sharp: length <= self.fight().par };
            let fight = self.fight().clone();
            game.win_fight(&fight, stars);
        }
        let stars = Stars { alone: self.hints == 0, sharp: length <= self.fight().par };
        self.phase = Phase::Won { stars, length, theirs: false };
    }

    /// Enter after a win.
    fn move_on(&mut self, game: &mut Game) -> Go {
        if self.is_forge {
            game.tell("The new blade is still warm.");
            return Go::Close;
        }
        if self.stage + 1 < self.stages.len() {
            let stages = std::mem::take(&mut self.stages);
            *self = Self::with_stages(stages, self.stage + 1, false, game);
            return Go::Stay;
        }
        let fight = self.fight().clone();
        game.tell(fight.win.clone());
        match fight.role {
            Role::Guard => Go::Close,
            Role::Elite => Go::Swap(Box::new(Treasure::new("The treasure is yours", game))),
            Role::Golem => {
                game.save.shards += 3;
                game.tell("The golem digs in its chest and holds out three shards.");
                game.store();
                Go::Close
            }
            Role::Boss => {
                game.clear_floor();
                Go::Swap(Box::new(Treasure::new("You feel stronger: 5 more health, and all of it back", game)))
            }
        }
    }
}

impl Screen for Duel {
    fn key(&mut self, key: KeyEvent, game: &mut Game) -> Go {
        if let Some((_, scroll)) = &mut self.full {
            match key.code {
                KeyCode::Up | KeyCode::Char('k') => *scroll = scroll.saturating_sub(1),
                KeyCode::Down | KeyCode::Char('j') => *scroll += 1,
                _ => self.full = None,
            }
            return Go::Stay;
        }
        match &mut self.phase {
            Phase::Won { theirs, .. } => {
                if self.crumble < 0.8 {
                    self.crumble = 0.8;
                    return Go::Stay;
                }
                if go_on(&key) || key.code == KeyCode::Esc {
                    return self.move_on(game);
                }
                if key.code == KeyCode::Char('a') && !self.is_forge {
                    *theirs = !*theirs;
                }
                return Go::Stay;
            }
            Phase::Playing { .. } => {
                self.fast = true;
                return Go::Stay;
            }
            Phase::Judging(_) => return Go::Stay,
            Phase::Write => {}
        }
        if ctrl(&key, 'r') || key.code == KeyCode::F(5) {
            self.cast(game);
        } else if ctrl(&key, 't') || key.code == KeyCode::F(1) {
            if matches!(self.message, Message::Hint) || self.hints == 0 {
                self.hints = (self.hints + 1).min(self.fight().hints.len());
            }
            self.message = Message::Hint;
        } else if ctrl(&key, 'g') || key.code == KeyCode::F(2) {
            self.message = Message::Task;
        } else if ctrl(&key, 'o') || key.code == KeyCode::F(3) {
            if !self.last_problems.is_empty() {
                let text: Vec<&str> = self.last_problems.iter().map(|p| p.full.as_str()).collect();
                self.full = Some((text.join("\n"), 0));
            } else if !self.log.is_empty() {
                // After a lost battle: what happened, round by round.
                let text: Vec<String> =
                    self.log.iter().map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect()).collect();
                self.full = Some((text.join("\n"), 0));
            }
        } else if ctrl(&key, 'l') {
            let start = self.fight().start.clone();
            self.editor.set_text(&start);
            self.message = Message::Task;
        } else if key.code == KeyCode::Esc {
            self.keep_code(game);
            game.store();
            return Go::Close;
        } else {
            editor_key(&mut self.editor, &key);
        }
        Go::Stay
    }

    fn paste(&mut self, text: &str) {
        if matches!(self.phase, Phase::Write) {
            self.editor.paste(text);
        }
    }

    fn tick(&mut self, game: &mut Game, dt: f32) -> Go {
        self.flash = (self.flash - dt * 5.0).max(0.0);
        self.shake = (self.shake - dt).max(0.0);
        self.ouch = (self.ouch - dt * 3.0).max(0.0);
        self.foe_shown += (self.foe - self.foe_shown) * (dt * 9.0).min(1.0);
        if matches!(self.phase, Phase::Won { .. }) {
            self.crumble = (self.crumble + dt * 1.4).min(1.0);
        }
        if let Phase::Judging(answer) = &self.phase
            && let Ok(verdict) = answer.try_recv()
        {
            self.hear(verdict, game);
            return Go::Stay;
        }
        let Phase::Playing { events, wait, .. } = &mut self.phase else { return Go::Stay };
        *wait -= if self.fast { dt * 8.0 } else { dt };
        if *wait > 0.0 {
            return Go::Stay;
        }
        match events.pop_front() {
            Some(event) => {
                let pause = self.play(event, game);
                if let Phase::Playing { wait, .. } = &mut self.phase {
                    *wait = pause;
                }
            }
            None => {
                if let Phase::Playing { run, .. } = std::mem::replace(&mut self.phase, Phase::Write) {
                    self.conclude(run, game);
                }
            }
        }
        Go::Stay
    }

    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        self.draw_header(game, buf, Rect::new(area.x, area.y, area.width, 1));
        let footer = Rect::new(area.x, area.bottom() - 1, area.width, 1);
        // The panels at the bottom: the task, and what Lint has to say. A wide or a high window
        // shows both, a small one takes turns.
        let two = area.width >= 116 || area.height >= 36;
        let side_by_side = area.width >= 116;
        let one = 8u16;
        let bottom = if two && !side_by_side { one * 2 - 1 } else { one };
        let body = Rect::new(area.x, area.y + 1, area.width, area.height - 2 - bottom);
        let below = Rect::new(area.x, body.bottom(), area.width, bottom);
        if two {
            let (task, lint) = if side_by_side {
                let half = below.width / 2;
                (Rect { width: half, ..below }, Rect { x: below.x + half, width: below.width - half, ..below })
            } else {
                (Rect { height: one, ..below }, Rect { y: below.y + one, height: bottom - one, ..below })
            };
            self.draw_task(buf, task);
            self.draw_message(buf, lint, false);
        } else {
            self.draw_message(buf, below, true);
        }
        let left = Rect { width: 31, ..body };
        let right = Rect { x: body.x + 31, width: body.width - 31, ..body };
        self.draw_foe(game, buf, left);
        self.draw_code(game, buf, right);
        match &self.phase {
            Phase::Write => {
                let mut keys = vec![("Ctrl+R", if self.is_forge { "forge" } else { "cast" }), ("Ctrl+T", "hint")];
                if !two && !matches!(self.message, Message::Task) {
                    keys.push(("Ctrl+G", "task"));
                }
                keys.push(if !self.last_problems.is_empty() {
                    ("Ctrl+O", "full error")
                } else if !self.log.is_empty() {
                    ("Ctrl+O", "the fight again")
                } else {
                    ("Ctrl+L", "start over")
                });
                keys.push(("Esc", "leave"));
                paint::keys(buf, footer, &keys);
            }
            Phase::Playing { .. } => paint::keys(buf, footer, &[("any key", "faster")]),
            Phase::Judging(_) => paint::keys(buf, footer, &[]),
            // Let it fall apart first. That's the best part.
            Phase::Won { .. } if self.crumble < 0.8 => paint::keys(buf, footer, &[]),
            Phase::Won { stars, length, theirs } => {
                let (stars, length, theirs) = (*stars, *length, *theirs);
                self.draw_win(buf, area, stars, length, theirs);
                if self.is_forge {
                    paint::keys(buf, footer, &[("Enter", "take it")]);
                } else {
                    paint::keys(buf, footer, &[("Enter", "go on"), ("a", "how Lint would write it")]);
                }
            }
        }
        if let Some((text, scroll)) = &mut self.full {
            let inner = paint::popup(
                buf,
                area,
                100,
                area.height - 2,
                if self.last_problems.is_empty() { "What happened" } else { "The compiler's own words" },
                paint::RED,
            );
            let lines: Vec<&str> = text.lines().collect();
            *scroll = (*scroll).min(lines.len().saturating_sub(inner.height as usize));
            for (i, line) in lines.iter().skip(*scroll).take(inner.height as usize).enumerate() {
                let style = if line.starts_with("error") || line.starts_with("Round") {
                    bold(paint::RED)
                } else if line.trim_start().starts_with(['-', '=', '|']) || line.contains(" | ") {
                    fg(paint::TEXT)
                } else {
                    fg(paint::CYAN)
                };
                buf.set_stringn(inner.x + 1, inner.y + i as u16, line, inner.width as usize - 2, style);
            }
            paint::keys(buf, footer, &[("↑ ↓", "scroll"), ("Esc", "back")]);
        }
    }
}

impl Duel {
    fn draw_header(&self, game: &Game, buf: &mut Buffer, area: Rect) {
        for x in area.left()..area.right() {
            buf[(x, area.y)].set_bg(paint::PANEL);
        }
        let stage = if self.stages.len() > 1 { format!("  part {} of {}", self.stage + 1, self.stages.len()) } else { String::new() };
        let title = Line::from(vec![
            Span::styled(format!("  {}", self.fight().name), bold(paint::EMBER)),
            Span::styled(stage, fg(paint::SOFT)),
        ]);
        buf.set_line(area.x, area.y, &title, area.width);
        let health = Line::from(vec![
            Span::styled("♥ ", bold(paint::RED)),
            Span::styled(format!("{} ", game.save.hp), bold(if self.ouch > 0.0 { paint::RED } else { paint::TEXT })),
            Span::styled(format!("of {}   ", game.save.max_hp), fg(paint::SOFT)),
            Span::styled(format!("◆ {} ", game.save.shards), bold(paint::CYAN)),
        ]);
        buf.set_line(area.right().saturating_sub(health.width() as u16 + 1), area.y, &health, area.width);
    }

    fn draw_foe(&self, game: &Game, buf: &mut Buffer, area: Rect) {
        if !self.room.is_empty() {
            return draw_room(&self.room, buf, area, game.clock);
        }
        let sprite = game.sprite(&self.fight().sprite);
        let high = (sprite.rows() + 1).min(area.height.saturating_sub(4));
        let stage = Rect::new(area.x, area.y, area.width, high);
        backdrop(buf, stage, self.ouch);
        let breath = ((game.clock * 2.2).sin() * 0.8).round() as i32;
        let shift = if self.shake > 0.0 { ((game.clock * 60.0).sin() * 1.5) as i32 } else { 0 };
        sprite.draw(buf, stage, Effect { flash: self.flash * 0.8, crumble: if self.is_forge { 0.0 } else { self.crumble }, drop: if self.is_forge { 0 } else { breath }, shift, dim: 0.0, largest: 1 });
        let mut y = stage.bottom();
        let bar = Rect::new(area.x + 2, y, area.width - 4, 1);
        paint::bar(buf, bar, self.foe_shown, paint::EMBER);
        if let Some((me, foe, me_max, foe_max)) = self.arena {
            y += 1;
            let line = Line::from(vec![
                Span::styled(format!(" it {foe}/{foe_max}"), fg(paint::EMBER)),
                Span::styled(format!("   you {me}/{me_max}"), bold(if me * 3 < me_max { paint::RED } else { paint::GREEN })),
            ]);
            buf.set_line(area.x + 1, y, &line, area.width - 2);
        }
        y += 1;
        if self.is_forge {
            // Your blade as a row of bars: how hard each of the eight swings hits.
            const EIGHTHS: [&str; 9] = [" ", "▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];
            let high = area.bottom().saturating_sub(y + 1).min(4);
            for (i, damage) in game.save.blade.iter().enumerate() {
                let x = area.x + 3 + i as u16 * 3;
                let filled = *damage as usize * high as usize * 8 / 9;
                for row in 0..high {
                    let here = filled.saturating_sub((high - 1 - row) as usize * 8).min(8);
                    buf.set_string(x, y + row, EIGHTHS[here].repeat(2), fg(paint::GOLD));
                }
                buf.set_string(x, y + high, damage.to_string(), bold(paint::TEXT));
            }
            return;
        }
        for ((show, _), turn) in self.prepared.turns.iter().zip(&self.turns) {
            if y >= area.bottom() {
                break;
            }
            let (mark, style, end) = match turn {
                Turn::Waiting => ("·", fg(paint::SOFT), String::new()),
                Turn::Hit(got) => ("✓", bold(paint::GREEN), format!(" {got}")),
                Turn::Missed { got, .. } => ("✗", bold(paint::RED), format!(" {got}")),
            };
            let line = Line::from(vec![
                Span::styled(format!(" {mark} "), style),
                Span::styled(show.clone(), fg(paint::TEXT)),
                Span::styled(end, style),
            ]);
            buf.set_line(area.x, y, &line, area.width - 1);
            y += 1;
        }
    }

    fn draw_code(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        let mut area = area;
        let given = self.fight().given.trim_matches('\n').to_string();
        if !given.is_empty() {
            let lines = paint::code(&given);
            let high = (lines.len() as u16 + 2).min(area.height / 2);
            let inner = paint::panel(buf, Rect { height: high, ..area }, "already there", paint::EDGE);
            paint::write(buf, Rect::new(inner.x + 4, inner.y, inner.width - 4, inner.height), lines);
            area = Rect { y: area.y + high, height: area.height - high, ..area };
        }
        // During a boss battle its story takes the place of the code.
        let playing = matches!(self.phase, Phase::Playing { .. });
        if playing && !self.prepared.arena.is_empty() || playing && !self.log.is_empty() {
            // With enough room, your code stays on the screen next to what it does.
            if area.width >= 100 && self.room.is_empty() {
                let half = area.width / 2;
                let inner = paint::panel(buf, Rect { width: half, ..area }, "your code", paint::EDGE);
                self.editor.draw(buf, inner, false);
                area = Rect { x: area.x + half, width: area.width - half, ..area };
            }
            let inner = paint::panel(buf, area, if self.is_forge { "the anvil" } else { "the fight" }, paint::EMBER);
            let skip = self.log.len().saturating_sub(inner.height as usize);
            paint::write(buf, inner, self.log.iter().skip(skip).cloned().collect());
            return;
        }
        let writing = matches!(self.phase, Phase::Write);
        let edge = if !self.editor.problems.is_empty() { paint::RED } else if writing { paint::GOLD } else { paint::EDGE };
        let title = match &self.phase {
            Phase::Judging(_) => format!("the judge reads it{}", ".".repeat((game.clock * 8.0) as usize % 4)),
            _ => "your code".to_string(),
        };
        let inner = paint::panel(buf, area, &title, edge);
        self.editor.draw(buf, inner, writing);
    }

    fn draw_task(&self, buf: &mut Buffer, area: Rect) {
        let fight = self.fight();
        let inner = paint::panel(buf, area, "Your task", paint::GOLD);
        let inner = Rect::new(inner.x + 1, inner.y, inner.width - 2, inner.height);
        let mut lines = Vec::new();
        if self.hints == 0 && self.last_problems.is_empty() && matches!(self.message, Message::Task) {
            lines.extend(paint::wrap(&fight.enter, inner.width, fg(paint::SOFT)));
        }
        let mut goal = paint::wrap(&fight.goal, inner.width, fg(paint::TEXT));
        // The story goes first when there's room. The task always does.
        if lines.len() + goal.len() > inner.height as usize {
            lines.clear();
        }
        if goal.len() > inner.height as usize {
            goal.retain(|l| !l.spans.is_empty());
        }
        lines.append(&mut goal);
        paint::write(buf, inner, lines);
    }

    fn draw_message(&self, buf: &mut Buffer, area: Rect, only_one: bool) {
        let hints;
        let (title, edge, lines): (&str, _, Vec<Line>) = match &self.message {
            Message::Task if only_one => return self.draw_task(buf, area),
            Message::Task => {
                let text = if self.is_forge { "Take your time. Iron is patient." } else { "Write your answer above, then press `Ctrl+R`. A mistake the compiler finds costs you nothing, so try things." };
                ("Lint", paint::EDGE, paint::wrap(text, area.width - 4, fg(paint::SOFT)))
            }
            Message::Hint => {
                let all = &self.fight().hints;
                hints = format!("Hint {} of {}", self.hints, all.len());
                let mut lines = Vec::new();
                for hint in all.iter().take(self.hints).skip(self.hints.saturating_sub(2)) {
                    lines.extend(paint::wrap(hint, area.width - 4, fg(paint::TEXT)));
                }
                (&hints, paint::CYAN, lines)
            }
            Message::Lines { title, lines, text } => {
                let mut all = lines.clone();
                for part in text {
                    all.extend(paint::wrap(part, area.width - 4, fg(paint::TEXT)));
                }
                (title, paint::RED, all)
            }
        };
        let inner = paint::panel(buf, area, title, edge);
        let wrapped = fit(lines, inner.width - 2);
        paint::write(buf, Rect::new(inner.x + 1, inner.y, inner.width - 2, inner.height), wrapped);
    }

    fn draw_win(&self, buf: &mut Buffer, area: Rect, stars: Stars, length: usize, theirs: bool) {
        let fight = self.fight();
        if theirs {
            let code = paint::code(fight.answer.trim_matches('\n'));
            let inner = paint::popup(buf, area, 62, code.len() as u16 + 5, "How Lint would write it", paint::CYAN);
            paint::write(buf, Rect::new(inner.x + 2, inner.y + 1, inner.width - 4, inner.height), code);
            let note = "One way of many. Yours works too.";
            buf.set_string(inner.x + 2, inner.bottom() - 1, note, fg(paint::SOFT));
            return;
        }
        if self.is_forge {
            let inner = paint::popup(buf, area, 60, 6, "A new blade", paint::GOLD);
            let text = "From now on, your blade hits exactly as you wrote it. Come back when you've thought of something better.";
            paint::write(buf, Rect::new(inner.x + 1, inner.y + 1, inner.width - 2, 4), paint::wrap(text, inner.width - 2, fg(paint::TEXT)));
            return;
        }
        let mut lines = paint::wrap(&fight.win, 58, fg(paint::TEXT));
        lines.push(Line::default());
        let star = |on: bool, text: String| {
            let style = if on { bold(paint::GOLD) } else { fg(paint::FAINT) };
            Line::from(vec![Span::styled(if on { "★ " } else { "☆ " }, style), Span::styled(text, if on { fg(paint::TEXT) } else { fg(paint::FAINT) })])
        };
        lines.push(star(true, "It works".into()));
        lines.push(star(stars.alone, "No hints".into()));
        let short = if stars.sharp {
            format!("As short as it gets: {length} pieces")
        } else {
            format!("Yours is {length} pieces long. Lint's is {}", fight.par)
        };
        lines.push(star(stars.sharp, short));
        if !fight.lesson.is_empty() {
            let rune = scrap::rune_text(&fight.lesson);
            lines.push(Line::default());
            lines.push(Line::from(vec![
                Span::styled("New move for scraps: ", fg(paint::SOFT)),
                Span::styled(format!(" {} ", rune.key), bold(paint::NIGHT).bg(paint::PURPLE)),
                Span::styled(format!(" {}", rune.title), bold(paint::TEXT)),
            ]));
            lines.extend(paint::wrap(rune.what, 58, fg(paint::TEXT)));
        }
        let title = if self.stage + 1 < self.stages.len() { "That worked" } else { "You win" };
        let inner = paint::popup(buf, area, 64, lines.len() as u16 + 4, title, paint::GOLD);
        paint::write(buf, Rect::new(inner.x + 2, inner.y + 1, inner.width - 4, inner.height - 1), lines);
    }
}

/// The golem's room, seen from above. Each letter of the map is one tile, two cells wide.
fn draw_room(room: &str, buf: &mut Buffer, area: Rect, clock: f32) {
    backdrop(buf, area, 0.0);
    let rows: Vec<&str> = room.trim_matches('\n').lines().collect();
    let wide = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0) as u16 * 2;
    let left = area.x + area.width.saturating_sub(wide) / 2;
    let top = area.y + area.height.saturating_sub(rows.len() as u16) / 2;
    for (y, row) in rows.iter().enumerate() {
        for (x, tile) in row.chars().enumerate() {
            let at = (left + x as u16 * 2, top + y as u16);
            if at.0 + 1 >= area.right() || at.1 >= area.bottom() {
                continue;
            }
            let floor = if (x + y) % 2 == 0 { (58, 44, 52) } else { (64, 49, 56) };
            let glow = pixels::color(pixels::mix((200, 150, 60), (255, 230, 140), (clock * 4.0).sin() * 0.5 + 0.5));
            let (text, front, back) = match tile {
                '#' => ("  ", paint::NIGHT, (116, 86, 78)),
                '>' => ("▐▶", paint::NIGHT, (248, 200, 96)),
                '<' => ("◀▌", paint::NIGHT, (248, 200, 96)),
                '^' => ("▲▲", paint::NIGHT, (248, 200, 96)),
                'v' => ("▼▼", paint::NIGHT, (248, 200, 96)),
                '*' => ("★ ", glow, floor),
                'a' => ("o╼", paint::BLUE, floor),
                'b' => ("o╼", paint::RED, floor),
                'A' => ("▒▒", paint::BLUE, (40, 60, 110)),
                'B' => ("▒▒", paint::RED, (110, 40, 40)),
                ' ' => continue,
                _ => ("  ", paint::NIGHT, floor),
            };
            for (i, letter) in text.chars().enumerate() {
                buf[(at.0 + i as u16, at.1)].set_char(letter).set_style(bold(front)).set_bg(pixels::color(back));
            }
        }
    }
}

/// The dark hall behind a monster: a soft light in the middle and a floor.
pub(super) fn backdrop(buf: &mut Buffer, area: Rect, hurt: f32) {
    let (w, h) = (area.width as f32, area.height as f32);
    for y in 0..area.height {
        for x in 0..area.width {
            let (dx, dy) = ((x as f32 - w / 2.0) / (w / 2.0), (y as f32 - h * 0.55) / (h * 0.75));
            let glow = (1.0 - (dx * dx + dy * dy).sqrt()).clamp(0.0, 1.0);
            let wall = pixels::mix((18, 13, 24), (66, 42, 50), glow);
            let color = if y + 1 == area.height { pixels::mix(wall, (92, 66, 58), 0.45) } else { wall };
            let color = pixels::mix(color, (150, 30, 40), hurt * 0.45);
            let cell = &mut buf[(area.x + x, area.y + y)];
            cell.set_char(' ').set_bg(pixels::color(color));
        }
    }
}

/// The forge is a fight too: against a piece of iron that only holds so much.
fn forge_fight(game: &Game) -> Fight {
    let budget = 36 + 6 * game.save.cleared.len();
    let start = if game.save.blade_code.is_empty() {
        "fn blade(swing: i32) -> i32 {\n    4\n}\n".to_string()
    } else {
        game.save.blade_code.clone()
    };
    Fight {
        id: FORGE.into(),
        role: Role::Elite,
        lesson: String::new(),
        after: String::new(),
        name: "The Forge".into(),
        sprite: "anvil".into(),
        enter: "Nobody is here, but the fire is lit and the hammer is warm.".into(),
        goal: format!(
            "Your code becomes your blade. `blade` says how hard swing 1, 2, 3 and so on hits, from 0 to 9. There is iron for {budget} damage over 8 swings, and then it starts over. Hard at the start for short fights? One huge swing every third time? It's your blade, and it will hit exactly like this in every scrap."
        ),
        given: String::new(),
        hidden: String::new(),
        map: String::new(),
        start,
        answer: String::new(),
        error: None,
        turns: Vec::new(),
        arena: format!(
            r#"pub fn fight() {{
                let mut total = 0;
                for swing in 1..=8 {{
                    let damage = blade(swing);
                    called(format!("blade({{swing}})"), damage.to_string());
                    if !(0..=9).contains(&damage) {{
                        lose(format!("Swing {{swing}} wants to hit for {{damage}}. The iron only takes 0 to 9."));
                        return;
                    }}
                    total += damage;
                    if total > {budget} {{
                        lose(format!("That's {{total}} damage after {{swing}} swings, and there's iron for {budget}."));
                        return;
                    }}
                }}
                win(format!("{{total}} of {budget}. It holds."));
            }}"#
        ),
        ban: Vec::new(),
        need: Vec::new(),
        hints: vec![
            "Any machine that takes a whole number and gives one back will do. Try `if swing < 5 { 9 } else { 0 }`.".into(),
            "`swing % 3 == 0` is true for swing 3 and 6. `9 - swing` starts strong and gets weaker.".into(),
        ],
        par: 0,
        win: String::new(),
    }
}
