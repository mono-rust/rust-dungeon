//! A lesson at a glowing stone, told in beats.
//!
//! First something you can picture, then a guess, then the code playing out line by line, then
//! the same idea somewhere else. The guesses are checked by the real compiler while you think.

use super::{Go, Screen, Voice, ctrl, duel::editor_key, go_on, reader::Reader};
use crate::content::{self, Beat, Step};
use crate::editor::Editor;
use crate::game::Game;
use crate::judge::{Event, Job, Verdict};
use crate::lint;
use crate::paint::{self, bold, fg};
use crate::sound::{Mood, Noise, Throat};
use crate::stoneside::{self, Act};
use crate::pixels::Effect;
use ratatui::{
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent},
    layout::Rect,
    style::Style,
    text::{Line, Span},
};
use std::sync::mpsc::Receiver;

pub struct Lesson {
    lesson: content::Lesson,
    beat: usize,
    voice: Voice,
    /// What the player did in this beat.
    state: State,
    /// The real compiler's answer to the code of this beat.
    running: Option<Receiver<Verdict>>,
    truth: Option<Verdict>,
    /// Practice: a lesson you read before, or opened from the notebook.
    again: bool,
    /// Seconds since something happened: a guess, the next line, a new page.
    since: f32,
    /// How many rows are left for the stone, and for which page that was worked out.
    strip: Option<(Page, u16)>,
}

/// Everything that decides how much there is to read: the beat, the size of the window, and what you've done so far.
#[derive(PartialEq)]
struct Page(usize, Rect, usize);

enum State {
    /// Nothing to do but read.
    Reading,
    /// Options in shuffled order: (text, is it the right one).
    Guessing { options: Vec<(String, bool)>, at: usize, picked: Option<usize> },
    Pointing { at: usize, picked: bool },
    Watching { step: usize },
    Trying { editor: Box<Editor>, note: Note, solved: bool },
    /// The page at the end with the one line to remember.
    End,
}

enum Note {
    None,
    Lines(Vec<Line<'static>>),
}

fn whole(code: &str) -> &str {
    code.trim_matches('\n')
}

impl Lesson {
    pub fn new(lesson: content::Lesson, game: &mut Game) -> Self {
        let again = game.save.read.contains(&lesson.id);
        let mut screen =
            Self { lesson, beat: 0, voice: Voice::default(), state: State::Reading, running: None, truth: None, again, since: 0.0, strip: None };
        screen.start_beat(game);
        screen
    }

    fn start_beat(&mut self, game: &mut Game) {
        self.voice = Voice::default();
        self.since = 0.0;
        self.truth = None;
        self.running = None;
        let Some(beat) = self.lesson.beats.get(self.beat) else {
            self.state = State::End;
            return;
        };
        let mut check = None;
        self.state = match beat {
            Beat::Scene { .. } => State::Reading,
            Beat::Guess { options, code, .. } => {
                check = Some(code.clone());
                let mut options: Vec<(String, bool)> =
                    options.iter().enumerate().map(|(i, o)| (o.clone(), i == 0)).collect();
                game.rng.shuffle(&mut options);
                State::Guessing { options, at: 0, picked: None }
            }
            Beat::Point { code, .. } => {
                check = Some(code.clone());
                State::Pointing { at: 1, picked: false }
            }
            Beat::Watch { code, .. } => {
                check = Some(code.clone());
                State::Watching { step: 0 }
            }
            Beat::Try { code, .. } => {
                State::Trying { editor: Box::new(Editor::new(code)), note: Note::None, solved: false }
            }
        };
        if let Some(code) = check.filter(|_| game.compiler.is_ok()) {
            self.running = Some(game.shop.start(Job::Program(code)));
        }
    }

    fn next(&mut self, game: &mut Game) -> Go {
        if self.beat >= self.lesson.beats.len() {
            return self.finish(game);
        }
        self.beat += 1;
        game.sound.play(Noise::Page);
        self.start_beat(game);
        if matches!(self.state, State::End) && !game.save.read.contains(&self.lesson.id) {
            game.save.read.push(self.lesson.id.clone());
            game.store();
        }
        Go::Stay
    }

    fn finish(&mut self, game: &mut Game) -> Go {
        if !self.again {
            let guard = game.floor().guard_of(&self.lesson.id).map(|g| g.name.clone());
            if let Some(name) = guard {
                game.tell(format!("The stone goes quiet. In the doorway, {name} looks up."));
            }
        }
        Go::Close
    }

    fn back(&mut self, game: &mut Game) {
        if let State::Watching { step } = &mut self.state
            && *step > 0
        {
            *step -= 1;
            self.voice.hurry();
            return;
        }
        if self.beat > 0 {
            self.beat -= 1;
            self.start_beat(game);
            self.voice.hurry();
        }
    }

    fn run_try(&mut self, game: &mut Game) {
        if let State::Trying { editor, .. } = &mut self.state
            && self.running.is_none()
        {
            editor.problems.clear();
            self.running = Some(game.shop.start(Job::Program(editor.text())));
        }
    }

    /// The verdict on code you typed yourself in a "try" beat.
    fn tried(&mut self, verdict: Verdict, game: &mut Game) {
        let Some(Beat::Try { prints, done, ban, .. }) = self.lesson.beats.get(self.beat) else { return };
        let State::Trying { editor, note, solved } = &mut self.state else { return };
        let mut lines = Vec::new();
        match verdict {
            Verdict::Refused(problems) => {
                let new = game.meet_errors(&problems);
                let first = &problems[0];
                lines.push(problem_line(first));
                lines.extend(paint::wrap(&format!("Lint: {}", lint::explain(first)), 74, fg(paint::TEXT)));
                if let Some(code) = new.first() {
                    lines.push(found_line(code));
                }
                editor.problems = problems;
                game.sound.play(Noise::Fizzle);
            }
            Verdict::Ran(run) => {
                let got = printed(&run.events);
                let still = ban.iter().find(|w| crate::tokens::uses(&editor.text(), w)).filter(|_| got == *prints);
                game.sound.play(if got == *prints && still.is_none() { Noise::Win } else { Noise::Wrong });
                if let Some(word) = still {
                    let text = format!("It prints the right thing, but there's still a `{word}` in it. Can you do it without?");
                    lines.extend(paint::wrap(&text, 74, fg(paint::TEXT)));
                } else if got == *prints {
                    *solved = true;
                    self.since = 0.0;
                    lines.extend(paint::wrap(&format!("⟨It prints: {}⟩", got.replace('\n', ", ")), 74, fg(paint::TEXT)));
                    lines.extend(paint::wrap(done, 74, fg(paint::TEXT)));
                } else {
                    let got = if got.is_empty() { "nothing".into() } else { got.replace('\n', ", ") };
                    lines.extend(paint::wrap(
                        &format!("It prints ⟦{got}⟧, and it should print «{}».", prints.replace('\n', ", ")),
                        74,
                        fg(paint::TEXT),
                    ));
                }
            }
            Verdict::Broken(why) => lines.extend(paint::wrap(&why, 74, fg(paint::RED))),
        }
        *note = Note::Lines(lines);
    }
}

pub(super) fn problem_line(p: &crate::judge::Problem) -> Line<'static> {
    let code = p.code.as_ref().map(|c| format!("[{c}]")).unwrap_or_default();
    let place = match (p.yours, p.file.as_str()) {
        (false, _) => String::new(),
        (true, "") => format!(" on line {}", p.line),
        (true, file) => format!(" in {file} on line {}", p.line),
    };
    Line::from(vec![Span::styled(format!("error{code}{place}: "), bold(paint::RED)), Span::styled(p.text.clone(), fg(paint::TEXT))])
}

pub(super) fn found_line(code: &str) -> Line<'static> {
    let name = lint::meaning(code).map_or("a new one", |(name, _)| name);
    Line::styled(format!("◆ New in your book of errors: {code}, \"{name}\". It's worth a shard."), bold(paint::CYAN))
}

/// Everything a program printed, and the panic that stopped it if there was one.
fn printed(events: &[Event]) -> String {
    let lines: Vec<String> = events
        .iter()
        .filter_map(|e| match e {
            Event::Printed(s) => Some(s.trim_end().to_string()),
            Event::Panic { text, .. } => Some(format!("panic: {text}")),
            _ => None,
        })
        .collect();
    lines.join("\n")
}

impl Screen for Lesson {
    fn has_a_mark(&self) -> bool {
        matches!(self.state, State::Guessing { picked: None, .. } | State::Pointing { picked: false, .. })
    }

    fn key(&mut self, key: KeyEvent, game: &mut Game) -> Go {
        if let State::Trying { editor, solved, .. } = &mut self.state {
            // Here the keys belong to the editor, so everything else needs Ctrl.
            if ctrl(&key, 'r') || key.code == KeyCode::F(5) {
                if game.compiler.is_err() {
                    return Go::Stay;
                }
                self.run_try(game);
            } else if ctrl(&key, 't') || key.code == KeyCode::F(1) {
                if let Some(Beat::Try { answer, .. }) = self.lesson.beats.get(self.beat) {
                    editor.set_text(answer);
                }
            } else if *solved && key.code == KeyCode::Enter || ctrl(&key, 'n') {
                return self.next(game);
            } else if key.code == KeyCode::Esc {
                return Go::Close;
            } else {
                editor_key(editor, &key);
            }
            return Go::Stay;
        }
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => return Go::Close,
            KeyCode::Left | KeyCode::Backspace | KeyCode::Char('h') => {
                self.back(game);
                return Go::Stay;
            }
            _ => {}
        }
        let steps = match self.lesson.beats.get(self.beat) {
            Some(Beat::Watch { steps, .. }) => steps.len(),
            _ => 0,
        };
        let forward = go_on(&key) || matches!(key.code, KeyCode::Right | KeyCode::Char('l'));
        match &mut self.state {
            State::Guessing { options, at, picked: picked @ None } => {
                match key.code {
                    KeyCode::Up | KeyCode::Char('k') => *at = (*at + options.len() - 1) % options.len(),
                    KeyCode::Down | KeyCode::Char('j') => *at = (*at + 1) % options.len(),
                    KeyCode::Char(c @ '1'..='4') if (c as usize - '1' as usize) < options.len() => {
                        *at = c as usize - '1' as usize;
                        *picked = Some(*at);
                        game.sound.play(if options[*at].1 { Noise::Right(4) } else { Noise::Wrong });
                        (self.voice, self.since) = (Voice::default(), 0.0);
                    }
                    _ if go_on(&key) => {
                        *picked = Some(*at);
                        game.sound.play(if options[*at].1 { Noise::Right(4) } else { Noise::Wrong });
                        (self.voice, self.since) = (Voice::default(), 0.0);
                    }
                    _ => {}
                }
                Go::Stay
            }
            State::Pointing { at, picked: picked @ false } => {
                let count = match self.lesson.beats.get(self.beat) {
                    Some(Beat::Point { code, .. }) => whole(code).lines().count(),
                    _ => 1,
                };
                match key.code {
                    KeyCode::Up | KeyCode::Char('k') => *at = at.saturating_sub(1).max(1),
                    KeyCode::Down | KeyCode::Char('j') => *at = (*at + 1).min(count),
                    _ if go_on(&key) => {
                        *picked = true;
                        let right = matches!(self.lesson.beats.get(self.beat), Some(Beat::Point { line, .. }) if line == at);
                        game.sound.play(if right { Noise::Right(4) } else { Noise::Wrong });
                        (self.voice, self.since) = (Voice::default(), 0.0);
                    }
                    _ => {}
                }
                Go::Stay
            }
            State::Watching { step } if forward && *step + 1 < steps => {
                *step += 1;
                game.sound.play(Noise::Tick);
                (self.voice, self.since) = (Voice::default(), 0.0);
                Go::Stay
            }
            State::End => match key.code {
                KeyCode::Char('m') => Go::Open(Box::new(Reader::more(&self.lesson))),
                KeyCode::Char('r') => Go::Open(Box::new(Reader::reference(&self.lesson))),
                _ if forward => self.finish(game),
                _ => Go::Stay,
            },
            _ if forward => self.next(game),
            _ => Go::Stay,
        }
    }

    fn paste(&mut self, text: &str) {
        if let State::Trying { editor, .. } = &mut self.state {
            editor.paste(text);
        }
    }

    fn tick(&mut self, game: &mut Game, dt: f32) -> Go {
        self.voice.tick(dt, game);
        let before = self.since;
        self.since += dt;
        if matches!((&self.state, &self.strip), (State::End, Some((_, 1..)))) {
            let now = |at: f32| (before..self.since).contains(&at);
            if now(1.4) {
                game.sound.play(Noise::Shard.loud(0.7));
            }
            if let Some(guard) = game.floor().guard_of(&self.lesson.id).filter(|_| now(3.4) && !self.again) {
                let throat = Throat::of(&guard.sprite, false);
                game.sound.play(Noise::Voice(throat, Mood::Rest).loud(0.6));
            }
        }
        if let Some(verdict) = self.running.as_ref().and_then(|r| r.try_recv().ok()) {
            self.running = None;
            if matches!(self.state, State::Trying { .. }) {
                self.tried(verdict, game);
            } else {
                self.truth = Some(verdict);
            }
        }
        Go::Stay
    }

    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        self.draw_header(buf, area);
        let body = Rect::new(area.x + 2, area.y + 2, area.width - 4, area.height - 3);
        let footer = Rect::new(area.x, area.bottom() - 1, area.width, 1);
        let strip = self.strip(game, body, footer);
        if strip > 0 {
            // It stands on the last row above the keys, and the page gets what's left.
            let stone = Rect::new(area.x, footer.y - strip, area.width, strip);
            let guard = game.floor().guard_of(&self.lesson.id).filter(|_| !self.again).map(|g| g.sprite.as_str());
            stoneside::draw(game, buf, stone, self.act(), guard);
        }
        let high = body.height;
        let body = Rect { height: high - strip, ..body };
        self.draw_page(game, buf, body, footer, high);
        if let (Some(Beat::Watch { steps, .. }), State::Watching { step }) = (self.lesson.beats.get(self.beat), &self.state) {
            draw_marks(buf, body, steps.len(), *step, game.clock);
        }
    }
}

impl Lesson {
    fn act(&self) -> Act {
        let guessed = |right: bool| if right { Act::Right(self.since) } else { Act::Wrong(self.since) };
        match (&self.state, self.lesson.beats.get(self.beat)) {
            (State::Guessing { options, picked: Some(p), .. }, _) => guessed(options[*p].1),
            (State::Pointing { at, picked: true }, Some(Beat::Point { line, .. })) => guessed(at == line),
            (State::Guessing { .. } | State::Pointing { .. }, _) => Act::Wondering,
            (State::Watching { .. }, _) => Act::Watching(self.since),
            (State::Trying { solved: true, .. }, _) => Act::Right(self.since),
            (State::Trying { .. }, _) => Act::Writing(self.running.is_some()),
            (State::End, _) => Act::Taking(self.since),
            (State::Reading, _) => Act::Reading,
        }
    }

    /// How many rows nobody needs. The page is drawn on a sheet that you never see, with every word on it,
    /// and then we look how far down it went.
    fn strip(&mut self, game: &Game, body: Rect, footer: Rect) -> u16 {
        let done = match &self.state {
            State::Guessing { picked, .. } => picked.map_or(0, |p| p + 1 + self.truth.is_some() as usize * 10),
            State::Pointing { picked, .. } => *picked as usize + self.truth.is_some() as usize * 10,
            State::Trying { editor, note, .. } => editor.line_count() * 100 + if let Note::Lines(lines) = note { lines.len() } else { 0 },
            _ => 0,
        };
        let page = Page(self.beat, body, done);
        if let Some((known, strip)) = &self.strip
            && *known == page
        {
            return *strip;
        }
        let mut said = Voice::default();
        said.hurry();
        let voice = std::mem::replace(&mut self.voice, said);
        self.strip = None;
        let measure = |lesson: &mut Self| {
            let mut sheet = Buffer::empty(Rect { x: 0, y: 0, width: footer.right(), height: footer.bottom() });
            lesson.draw_page(game, &mut sheet, body, footer, body.height);
            let used = |y: &u16| (body.left()..body.right()).any(|x| sheet[(x, *y)].symbol() != " ");
            let last = (body.top()..body.bottom()).rev().find(used).map_or(body.top(), |y| y + 1);
            let first = if matches!(lesson.state, State::Reading) { (body.top()..body.bottom()).find(used).unwrap_or(body.top()) } else { body.top() };
            last - first
        };
        // Everything this page may still turn into: the other lines, or the answer to each guess. The stone
        // should be as big then as it is now, so that nothing jumps.
        let now = measure(self);
        let mut later = now;
        // The compiler's own answer takes two rows, and it isn't always there yet.
        let truth = if self.truth.is_none() && self.running.is_some() { 2 } else { 0 };
        match (&self.state, self.lesson.beats.get(self.beat)) {
            (State::Watching { step }, Some(Beat::Watch { steps, .. })) => {
                let (step, count) = (*step, steps.len());
                for step in 0..count {
                    self.state = State::Watching { step };
                    later = later.max(measure(self) + 1);
                }
                self.state = State::Watching { step };
            }
            (State::Guessing { picked, options, .. }, _) => {
                let (before, count) = (*picked, options.len());
                for guess in 0..count {
                    if let State::Guessing { picked, .. } = &mut self.state {
                        *picked = Some(guess);
                    }
                    later = later.max(measure(self) + truth);
                }
                if let State::Guessing { picked, .. } = &mut self.state {
                    *picked = before;
                }
            }
            (State::Pointing { picked: false, .. }, _) => {
                if let State::Pointing { picked, .. } = &mut self.state {
                    *picked = true;
                }
                later = later.max(measure(self) + truth);
                if let State::Pointing { picked, .. } = &mut self.state {
                    *picked = false;
                }
            }
            (State::Trying { note: Note::None, .. }, _) => later += 2,
            _ => {}
        }
        self.voice = voice;
        let fits = |used: u16| match body.height.saturating_sub(used + 1) {
            free if free < stoneside::LEAST => 0,
            free if free >= stoneside::LEAST * 2 && body.width >= 130 => free.min(stoneside::MOST * 2),
            free => free.min(stoneside::MOST),
        };
        // If there's no room for it later on, then it's there for now.
        let strip = if fits(later) > 0 || matches!(self.state, State::Watching { .. }) { fits(later) } else { fits(now) };
        self.strip = Some((page, strip));
        strip
    }

    /// The words, the code and the pictures of one page. `high` is how much room there would be without the stone:
    /// where things go doesn't depend on whether it's there.
    fn draw_page(&mut self, game: &Game, buf: &mut Buffer, body: Rect, footer: Rect, high: u16) {
        let clock = game.clock;
        let truth = self.truth_lines();
        let Some(beat) = self.lesson.beats.get(self.beat) else {
            self.draw_end(game, buf, body);
            paint::keys(buf, footer, &[("Enter", "done"), ("m", "read more"), ("r", "reference"), ("←", "back")]);
            return;
        };
        match (beat, &mut self.state) {
            (Beat::Scene { say, art }, _) => {
                let (art_wide, art_high) = paint::film_size(art);
                let art = paint::film(art, self.voice.age());
                let words = self.voice.cut(paint::wrap(say, body.width.min(70), fg(paint::TEXT)));
                let high = art_high + 2 + words.len() as u16;
                let mut y = body.y + body.height.saturating_sub(high) / 2;
                let left = body.x + body.width.saturating_sub(art_wide) / 2;
                paint::write(buf, Rect::new(left, y, body.right() - left, art_high), art);
                y += art_high + 2;
                let left = body.x + (body.width - body.width.min(70)) / 2;
                paint::write(buf, Rect::new(left, y, body.width.min(70), body.bottom().saturating_sub(y)), words);
                paint::keys(buf, footer, &[("Enter", "go on"), ("←", "back"), ("Esc", "leave")]);
            }
            (Beat::Watch { code, steps, prints, .. }, State::Watching { step }) => {
                draw_watch(buf, body, high, code, steps, *step, prints.as_deref(), &self.voice);
                paint::keys(buf, footer, &[("Enter", "next line"), ("←", "back"), ("Esc", "leave")]);
            }
            (Beat::Guess { say, code, right, wrong, .. }, State::Guessing { options, at, picked }) => {
                let answer = picked.map(|p| if options[p].1 { right } else { wrong });
                let mut below = if picked.is_some() { fit(truth, body.width) } else { Vec::new() };
                if let Some(answer) = answer {
                    below.extend(self.voice.cut(paint::wrap(answer, body.width, fg(paint::TEXT))));
                }
                let question = paint::wrap(say, body.width, fg(paint::TEXT));
                // On a small screen the answer needs the room, so the question makes way for it.
                let box_height = whole(code).lines().count() + 2;
                let full = question.len() + 1 + box_height + 1 + options.len() + 1 + below.len();
                let tight = picked.is_some() && full > high as usize;
                let mut y = body.y;
                if !tight {
                    y += paint::write(buf, body, question) + 1;
                }
                y = draw_code(buf, Rect::new(body.x, y, code_width(code), 0), code, &[], None) + !tight as u16;
                for (i, (text, good)) in options.iter().enumerate() {
                    if y >= body.bottom() {
                        break;
                    }
                    let (mark, style) = match picked {
                        None if i == *at => ("▶", bold(paint::GOLD)),
                        None => (" ", fg(paint::TEXT)),
                        Some(_) if *good => ("✓", bold(paint::GREEN)),
                        Some(p) if *p == i => ("✗", bold(paint::RED)),
                        Some(_) if tight => continue,
                        Some(_) => (" ", fg(paint::FAINT)),
                    };
                    buf.set_string(body.x + 1, y, format!("{mark} {}  {text}", i + 1), style);
                    y += 1;
                }
                if picked.is_none() {
                    paint::keys(buf, footer, &[(&paint::numbers(options.len()), "guess"), ("Esc", "leave")]);
                    return;
                }
                y += 1;
                paint::write(buf, Rect::new(body.x, y, body.width, body.bottom().saturating_sub(y)), below);
                paint::keys(buf, footer, &[("Enter", "go on"), ("←", "back"), ("Esc", "leave")]);
            }
            (Beat::Point { say, code, line, right, wrong, .. }, State::Pointing { at, picked }) => {
                let mut y = body.y;
                y += paint::write(buf, body, paint::wrap(say, body.width, fg(paint::TEXT))) + 1;
                let lit = if *picked { vec![*line] } else { vec![*at] };
                let bad = picked.then_some(*line);
                y = draw_code(buf, Rect::new(body.x, y, code_width(code), 0), code, &lit, bad) + 1;
                if *picked {
                    let mut lines = fit(truth, body.width);
                    let answer = if at == line { right } else { wrong };
                    lines.extend(self.voice.cut(paint::wrap(answer, body.width, fg(paint::TEXT))));
                    paint::write(buf, Rect::new(body.x, y, body.width, body.bottom().saturating_sub(y)), lines);
                    paint::keys(buf, footer, &[("Enter", "go on"), ("←", "back"), ("Esc", "leave")]);
                } else {
                    paint::keys(buf, footer, &[("↑ ↓", "point"), ("Enter", "choose this line"), ("Esc", "leave")]);
                }
            }
            (Beat::Try { say, .. }, State::Trying { editor, note, solved }) => {
                let said = paint::write(buf, body, paint::wrap(say, body.width, fg(paint::TEXT)));
                // The editor gets all the room that the words below it don't need.
                let below = if let Note::Lines(lines) = note { (lines.len() as u16).clamp(1, 7) } else { 1 };
                let high = (body.height - said - below - 1).min(editor.line_count() as u16 + 4);
                let inner = paint::panel(
                    buf,
                    Rect::new(body.x, body.y + said + 1, body.width, high),
                    "yours to change",
                    if *solved { paint::GREEN } else { paint::GOLD },
                );
                editor.draw(buf, inner, true);
                let y = body.y + said + 1 + high;
                let place = Rect::new(body.x + 1, y, body.width - 2, body.bottom().saturating_sub(y));
                if self.running.is_some() {
                    let dots = ".".repeat((clock * 6.0) as usize % 4);
                    paint::write(buf, place, vec![Line::styled(format!("The compiler reads your code{dots}"), fg(paint::SOFT))]);
                } else if let Note::Lines(lines) = note {
                    paint::write(buf, place, lines.clone());
                }
                if *solved {
                    paint::keys(buf, footer, &[("Enter", "go on"), ("Ctrl+R", "run again"), ("Esc", "leave")]);
                } else {
                    paint::keys(
                        buf,
                        footer,
                        &[("Ctrl+R", "run"), ("Ctrl+T", "show me"), ("Ctrl+N", "skip"), ("Esc", "leave")],
                    );
                }
            }
            _ => {}
        }
    }
}

impl Lesson {
    /// What really came out of the compiler, once the guess is made.
    fn truth_lines(&self) -> Vec<Line<'static>> {
        match &self.truth {
            Some(Verdict::Refused(problems)) => {
                let p = &problems[0];
                vec![problem_line(p), Line::default()]
            }
            Some(Verdict::Ran(run)) => {
                // A program that crashes may have printed something before that.
                let text = printed(&run.events);
                let (fine, crash) = match text.split_once("panic: ") {
                    Some((before, why)) => (before.trim_end(), Some(why)),
                    None => (text.as_str(), None),
                };
                let mut lines = Vec::new();
                if !fine.is_empty() || crash.is_none() {
                    lines.push(Line::from(vec![Span::styled("It prints: ", fg(paint::SOFT)), Span::styled(fine.replace('\n', "  "), bold(paint::GREEN))]));
                }
                if let Some(why) = crash {
                    lines.push(Line::from(vec![Span::styled("It panics: ", fg(paint::SOFT)), Span::styled(why.to_string(), bold(paint::RED))]));
                }
                lines.push(Line::default());
                lines
            }
            _ => Vec::new(),
        }
    }

    fn draw_header(&self, buf: &mut Buffer, area: Rect) {
        for x in area.left()..area.right() {
            buf[(x, area.y)].set_bg(paint::PANEL);
        }
        let title = Line::from(vec![
            Span::styled(" ▟▙ ", bold(paint::CYAN)),
            Span::styled(self.lesson.title.clone(), bold(paint::TEXT)),
        ]);
        buf.set_line(area.x, area.y, &title, area.width);
        let dots: Vec<Span> = (0..=self.lesson.beats.len())
            .map(|i| {
                let style = if i == self.beat { bold(paint::GOLD) } else { fg(if i < self.beat { paint::SOFT } else { paint::EDGE }) };
                Span::styled("● ", style)
            })
            .collect();
        let dots = Line::from(dots);
        buf.set_line(area.right().saturating_sub(dots.width() as u16 + 1), area.y, &dots, area.width);
    }

    fn draw_end(&self, game: &Game, buf: &mut Buffer, body: Rect) {
        let width = body.width.min(64);
        let left = body.x + (body.width - width) / 2;
        // With the stone below, Lint is down there. Without it, there's room up here.
        let mut top = body.y + 1;
        if matches!(self.strip, Some((_, 0))) {
            let bob = ((game.clock * 2.4).sin() * 1.4) as i32;
            game.sprite("lint").draw(buf, Rect::new(left, body.y, width, 6), Effect { drop: bob, ..Effect::default() });
            top = body.y + 7;
        }
        let mut lines = vec![Line::styled("Remember this", fg(paint::SOFT)), Line::default()];
        lines.extend(paint::wrap(&self.lesson.remember, width - 4, bold(paint::TEXT)));
        let high = lines.len() as u16 + 2;
        let inner = paint::panel(buf, Rect::new(left, top, width, high), "", paint::GOLD);
        paint::write(buf, Rect::new(inner.x + 1, inner.y, inner.width - 2, inner.height), lines);
        let mut y = top + high + 1;
        for [word, meaning] in &self.lesson.words {
            let text = format!("«{word}»  {meaning}");
            let lines = paint::wrap(&text, width - 2, fg(paint::SOFT));
            y += paint::write(buf, Rect::new(left + 1, y, width - 2, body.bottom().saturating_sub(y)), lines);
        }
    }
}

/// Breaks lines that are wider than the screen, such as a long message from the compiler.
pub(super) fn fit(lines: Vec<Line<'static>>, width: u16) -> Vec<Line<'static>> {
    lines
        .into_iter()
        .flat_map(|line| if line.width() > width as usize { paint::wrap_spans(line.spans, width as usize) } else { vec![line] })
        .collect()
}

fn code_width(code: &str) -> u16 {
    whole(code).lines().map(|l| l.chars().count()).max().unwrap_or(0) as u16 + 8
}

/// Draws a box with code in it. Returns the row below the box.
fn draw_code(buf: &mut Buffer, at: Rect, code: &str, lit: &[usize], bad: Option<usize>) -> u16 {
    let lines = paint::code(whole(code));
    let area = Rect::new(at.x, at.y, at.width, lines.len() as u16 + 2).intersection(buf.area);
    let inner = paint::panel(buf, area, "", paint::EDGE);
    for (i, line) in lines.iter().enumerate() {
        let y = inner.y + i as u16;
        if y >= inner.bottom() {
            break;
        }
        let on = lit.contains(&(i + 1));
        let is_bad = bad == Some(i + 1);
        if on {
            for x in inner.left()..inner.right() {
                buf[(x, y)].set_bg(paint::RAISED);
            }
        }
        let (mark, style) = if is_bad { ("✗", bold(paint::RED)) } else if on { ("▶", bold(paint::GOLD)) } else { (" ", Style::new()) };
        buf.set_string(inner.x, y, mark, style);
        buf.set_string(inner.x + 1, y, format!("{:>2} ", i + 1), fg(if on { paint::SOFT } else { paint::FAINT }));
        buf.set_line(inner.x + 5, y, line, inner.width - 5);
    }
    area.bottom()
}

/// Draws a picture in the middle, keeping its lines under each other.
/// Where the code, the picture and the words go in a "watch" beat.
/// Next to each other if the picture fits there, otherwise the picture goes under the code.
struct WatchPlan {
    beside: bool,
    art_width: u16,
    art_height: u16,
}

fn plan_watch(body: Rect, code: &str, steps: &[Step]) -> WatchPlan {
    let sizes: Vec<(u16, u16)> = steps.iter().map(|s| paint::film_size(&s.art)).collect();
    let art_width = sizes.iter().map(|s| s.0).max().unwrap_or(0);
    let art_height = sizes.iter().map(|s| s.1).max().unwrap_or(0);
    WatchPlan { beside: code_width(code) + 2 + art_width <= body.width, art_width, art_height }
}

/// The narrowest column that's still nice to read.
const NARROWEST: u16 = 24;

/// Code, picture and words don't fit under each other.
fn is_tall(body: Rect, code: &str, steps: &[Step], plan: &WatchPlan) -> bool {
    let rows = code.trim_matches('\n').lines().count() as u16 + 2;
    let words = steps.iter().map(|s| paint::wrap(&s.say, body.width, fg(paint::TEXT)).len()).max().unwrap_or(0) as u16;
    let under = if plan.beside { rows.max(plan.art_height + 1) } else { rows + plan.art_height };
    // A column that is too narrow is worse than a line too few.
    under + 1 + words + 2 > body.height && code_width(code) + 2 + NARROWEST <= body.width
}

#[allow(clippy::too_many_arguments)]
fn draw_watch(
    buf: &mut Buffer,
    body: Rect,
    high: u16,
    code: &str,
    steps: &[Step],
    step: usize,
    prints: Option<&str>,
    voice: &Voice,
) {
    let plan = plan_watch(body, code, steps);
    let now = &steps[step];
    let wide = code_width(code);
    if is_tall(Rect { height: high, ..body }, code, steps, &plan) {
        // No room under the code, so the picture and the words go next to it.
        draw_code(buf, Rect::new(body.x, body.y, wide, body.height), code, &now.lines, None);
        let side = Rect::new(body.x + wide + 2, body.y + 1, body.width - wide - 2, body.height - 2);
        let used = if now.art.is_empty() { 0 } else { paint::write(buf, side, paint::film(&now.art, voice.age())) + 1 };
        let words = voice.cut(paint::wrap(&now.say, side.width, fg(paint::TEXT)));
        let rest = Rect { y: side.y + used, height: side.height.saturating_sub(used), ..side };
        let used = paint::write(buf, rest, words) + 1;
        let rest = Rect { y: rest.y + used, height: rest.height.saturating_sub(used), ..rest };
        if let Some(prints) = prints.filter(|_| step + 1 == steps.len()) {
            let mut lines = vec![Line::styled("It prints:", fg(paint::SOFT))];
            lines.extend(prints.trim_end().lines().map(|l| Line::styled(l.to_string(), bold(paint::GREEN))));
            paint::write(buf, rest, lines);
        }
        return;
    }
    let below = draw_code(buf, Rect::new(body.x, body.y, wide, 0), code, &now.lines, None);
    let art = paint::film(&now.art, voice.age());
    let mut y = if plan.beside {
        let room = Rect::new(body.x + wide + 2, body.y + 1, body.width - wide - 2, plan.art_height);
        let left = room.x + (room.width.saturating_sub(plan.art_width)) / 2;
        paint::write(buf, Rect::new(left, room.y, room.width, room.height), art);
        below.max(room.bottom()) + 1
    } else {
        paint::write(buf, Rect::new(body.x + 4, below, body.width - 4, plan.art_height), art);
        below + plan.art_height + 1
    };
    let words = voice.cut(paint::wrap(&now.say, body.width, fg(paint::TEXT)));
    y += paint::write(buf, Rect::new(body.x, y, body.width, body.bottom().saturating_sub(y)), words) + 1;
    if let Some(prints) = prints.filter(|_| step + 1 == steps.len()) {
        let line = Line::from(vec![
            Span::styled("It prints: ", fg(paint::SOFT)),
            Span::styled(prints.trim_end().replace('\n', "  "), bold(paint::GREEN)),
        ]);
        paint::write(buf, Rect::new(body.x, y, body.width, body.bottom().saturating_sub(y)), vec![line]);
    }
}

/// Small steps at the bottom: where you are in this piece of code.
fn draw_marks(buf: &mut Buffer, body: Rect, steps: usize, step: usize, clock: f32) {
    let marks: String = (0..steps).map(|i| if i == step { "◆ " } else { "◇ " }).collect();
    let glow = if (clock * 2.0).sin() > 0.0 { paint::SOFT } else { paint::FAINT };
    buf.set_string(body.right().saturating_sub(marks.chars().count() as u16), body.bottom() - 1, marks, fg(glow));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    /// Every page of every lesson, in three windows: with the stone below, all words are still there.
    #[test]
    fn the_stone_never_covers_a_word() {
        let mut game = Game::new(None, Rng::new(1)).unwrap();
        // The compiler isn't needed for this.
        game.compiler = Err("not now".into());
        let lessons: Vec<_> = game.floors.iter().flat_map(|f| f.lessons.clone()).collect();
        let mut stones = 0;
        for one in lessons {
            for (width, height) in [(80, 24), (120, 32), (160, 48)] {
                let area = Rect::new(0, 0, width, height);
                let (body, footer) = (Rect::new(2, 2, width - 4, height - 3), Rect::new(0, height - 1, width, 1));
                let mut screen = Lesson::new(one.clone(), &mut game);
                for beat in 0..=one.beats.len() {
                    screen.beat = beat;
                    screen.start_beat(&mut game);
                    for guess in 0..4 {
                        match &mut screen.state {
                            State::Guessing { options, picked, .. } if guess <= options.len() => *picked = guess.checked_sub(1),
                            State::Pointing { picked, .. } if guess < 2 => *picked = guess == 1,
                            State::Watching { step } if guess > 0 => *step = (*step + 1).min(1),
                            _ if guess > 0 => continue,
                            _ => {}
                        }
                        screen.voice.hurry();
                        let words = |buf: &Buffer| {
                            let line = |y: u16| (0..width).map(|x| buf[(x, y)].symbol()).collect::<String>();
                            (2..height - 1).flat_map(|y| line(y).split_whitespace().map(str::to_string).collect::<Vec<_>>()).collect::<Vec<_>>()
                        };
                        let mut sheet = Buffer::empty(area);
                        screen.strip = Some((Page(usize::MAX, body, 0), 1));
                        screen.draw_page(&game, &mut sheet, body, footer, body.height);
                        let mut real = Buffer::empty(area);
                        screen.draw(&game, &mut real, area);
                        let strip = screen.strip.as_ref().unwrap().1;
                        assert!(strip == 0 || strip >= stoneside::LEAST);
                        stones += (strip > 0) as usize;
                        let (all, shown) = (words(&sheet), words(&real));
                        // Pixels are words too, for this count, so there may be more of them than on the sheet.
                        let mut left = shown.iter();
                        for word in all.iter().filter(|w| !w.contains(['▀', '▄', '█'])) {
                            assert!(left.any(|w| w == word), "{} at {width}x{height}: {word} is gone from page {beat}, guess {guess}, {strip} rows\n{}\n{}", one.id, all.join(" "), shown.join(" "));
                        }
                    }
                }
            }
        }
        assert!(stones > 300, "{stones}");
    }
}
