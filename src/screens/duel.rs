//! Fights you win with code: guards, treasure keepers, bosses, and the forge.
//!
//! You write, the judge compiles, and then the result plays out as a fight, one call at a time.
//! A mistake the compiler finds costs nothing. A wrong answer costs a little health.

use super::{Go, Screen, ctrl, go_on, lesson::{fit, found_line, problem_line}, pad::Pad, treasure};
use crate::content::{Fight, Role};
use crate::editor::Editor;
use crate::endings;
use crate::game::{FIRST_BLADE, Game, Stars};
use crate::golem::Walk;
use crate::judge::{End, Event, Problem, Run, Verdict};
use crate::lint;
use crate::paint::{self, bold, fg};
use crate::pixels::{self, Canvas, Place};
use crate::rewards;
use crate::scrap;
use crate::sound::{Air, Noise, Tune};
use crate::spell::{self, Prepared};
use crate::stage::{Blow, How, Stage};
use crate::submit;
use crate::tokens;
use crate::veil::Veil;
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

/// The three places for code.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Answer,
    Pad,
    File,
}

const TABS: [(Tab, &str); 3] = [(Tab::Answer, "Your answer"), (Tab::Pad, "Scratch pad"), (Tab::File, "Your file")];

/// What the panel at the bottom says. Built once, wrapped when drawn.
enum Message {
    Task,
    /// The code that the monster brought along, when there's no room for all of it next to yours.
    Given,
    Hint,
    Lines { title: &'static str, lines: Vec<Line<'static>>, text: Vec<String> },
}

pub struct Duel {
    stages: Vec<Fight>,
    /// Which of them it is now.
    part: usize,
    prepared: Prepared,
    is_forge: bool,
    /// You've beaten this one before and only want to play. There's no prize for it.
    rematch: bool,
    /// How many lines of the code that's already there didn't fit.
    hidden_lines: usize,
    /// Seconds since you last typed something that isn't saved yet.
    unsaved: Option<f32>,
    tab: Tab,
    editor: Editor,
    pad: Pad,
    /// Where your file or folder is.
    path: String,
    /// The code you handed in, to show it while it fights.
    handed: Option<Editor>,
    /// What the judge got, without a `main` if there was one.
    judged: String,
    /// What the monster says if your answer wins without the word that it wants to see.
    without: Option<String>,
    phase: Phase,
    message: Message,
    /// How many hints are open.
    hints: usize,
    turns: Vec<Turn>,
    /// The story of a boss battle, line by line.
    log: Vec<Line<'static>>,
    /// The golem's room as it looks right now.
    room: Walk,
    /// The compiler's complete message, when you ask for it.
    full: Option<(String, usize)>,
    last_problems: Vec<Problem>,
    /// You and the monster, moving.
    stage: Stage,
    /// In an arena: (your health, its health, both at the start).
    arena: Option<(i32, i32, i32, i32)>,
    /// The small line under a battle: what's going on, and what your code was asked and said.
    now: (String, Option<(String, String)>),
    /// The lines of your code that just ran, and for how long they've been lighting up.
    lit: (Vec<usize>, f32),
    /// Seconds since you won.
    won_for: f32,
    /// How often you've asked for it to go faster.
    speed: usize,
}

const FORGE: &str = "forge";
/// How long you may be proud before the next window opens.
const CHEER: f32 = 1.1;

/// The colour of something that flies through the air.
fn thrown(what: &str) -> pixels::Rgb {
    match what {
        "torch" => (242, 145, 61),
        "bucket" => (85, 150, 238),
        "teapot" => (224, 82, 77),
        "soup" => (143, 176, 74),
        "hammer" => (184, 178, 196),
        "pie" => (232, 150, 170),
        _ => (248, 218, 90),
    }
}

impl Duel {
    pub fn new(fight: Fight, game: &mut Game) -> Self {
        Self::with_stages(vec![fight], 0, false, game)
    }

    /// The boss: its stages one after the other. Stages you've already won stay won.
    pub fn boss(stages: Vec<Fight>, game: &mut Game) -> Self {
        let first = stages.iter().position(|f| !game.save.beaten.contains_key(&f.id)).unwrap_or(0);
        Self::with_stages(stages, first, false, game)
    }

    /// Once more, from the notebook, with the problem that it has thought of since.
    pub fn rematch(fight: Fight, game: &mut Game) -> Self {
        Self { rematch: true, ..Self::new(fight, game) }
    }

    pub fn forge(game: &mut Game) -> Self {
        Self::with_stages(vec![forge_fight(game)], 0, true, game)
    }

    fn with_stages(stages: Vec<Fight>, stage: usize, is_forge: bool, game: &mut Game) -> Self {
        let stages: Vec<Fight> = stages.into_iter().map(|f| game.with_skills(f)).collect();
        let prepared = Prepared::new(&stages[stage], &mut game.rng);
        let code = game.code_for(&stages[stage]).cloned().unwrap_or_else(|| stages[stage].start.clone());
        let turns = vec![Turn::Waiting; prepared.turns.len()];
        let open_hints = game.hints_for(&stages[stage]);
        let room = Walk::new(&stages[stage].map);
        let mut scene = Stage::new(game.look(), &[&stages[stage].sprite]);
        scene.foe_says_hello();
        Self {
            room,
            stages,
            part: stage,
            prepared,
            is_forge,
            rematch: false,
            unsaved: None,
            tab: Tab::Answer,
            editor: Editor::new(&code),
            pad: Pad::new(game),
            path: game.save.file.clone(),
            handed: None,
            judged: String::new(),
            without: None,
            phase: Phase::Write,
            message: Message::Task,
            hidden_lines: 0,
            hints: open_hints,
            turns,
            log: Vec::new(),
            full: None,
            last_problems: Vec::new(),
            stage: scene,
            arena: None,
            now: Default::default(),
            lit: Default::default(),
            won_for: 0.0,
            speed: 0,
        }
    }

    /// The code that fights: what you handed in, or what's in the editor.
    fn code(&mut self) -> &mut Editor {
        self.handed.as_mut().unwrap_or(&mut self.editor)
    }

    fn fight(&self) -> &Fight {
        &self.stages[self.part]
    }

    fn say(&mut self, title: &'static str, text: Vec<String>) {
        self.message = Message::Lines { title, lines: Vec::new(), text };
    }

    fn keep_code(&self, game: &mut Game) {
        let code = self.editor.text();
        game.keep_code(self.fight(), code);
    }

    /// Your answer, the scratch pad and the path, into the save file.
    fn keep_all(&self, game: &mut Game) {
        self.keep_code(game);
        game.save.pad = self.pad.editor.text();
        game.save.file = self.path.clone();
        game.store();
    }

    /// Ctrl+R: your answer fights, or your file does, or the scratch pad runs.
    fn cast(&mut self, game: &mut Game) {
        self.keep_code(game);
        if self.tab == Tab::Pad {
            let (answer, given) = (self.editor.text(), self.fight().given.clone());
            return self.pad.run(&answer, &given, game);
        }
        if let Err(e) = &game.compiler {
            let e = e.clone();
            return self.say("Lint", vec![format!("⟦{e}⟧")]);
        }
        let mut files = Vec::new();
        let mut code = self.editor.text();
        self.handed = None;
        if self.tab == Tab::File {
            game.save.file = self.path.clone();
            match submit::read(&self.path, self.fight()) {
                Ok(handed) => {
                    self.handed = Some(Editor::new(&handed.yours));
                    code = handed.code;
                    files = handed.files;
                }
                Err(why) => return self.say("Lint", vec![format!("⟦{why}⟧")]),
            }
        }
        self.judged = submit::answer_only(&code);
        let all: String = files.iter().map(|(_, t)| t.as_str()).chain([code.as_str()]).collect::<Vec<_>>().join("\n");
        if let Some(rule) = self.prepared.broken_rule(&all) {
            return self.say("Lint", vec![format!("⟦{rule}⟧")]);
        }
        self.without = self.prepared.won_without(&all);
        self.editor.problems.clear();
        self.last_problems.clear();
        self.log.clear();
        self.room = Walk::new(&self.fight().map);
        self.arena = None;
        self.stage = Stage::new(game.look(), &[&self.fight().sprite]);
        self.now = Default::default();
        self.lit = Default::default();
        self.speed = 0;
        self.turns.fill(Turn::Waiting);
        game.sound.play(Noise::Cast);
        self.stage.cast(&self.judged);
        self.phase = Phase::Judging(game.shop.start(self.prepared.job(&code, &files)));
    }

    fn hear(&mut self, verdict: Verdict, game: &mut Game) {
        self.phase = Phase::Write;
        match verdict {
            Verdict::Broken(why) => self.say("Lint", vec![format!("⟦{why}⟧")]),
            Verdict::Refused(problems) => {
                let new = game.meet_errors(&problems);
                let as_wanted = spell::refused_as_wanted(self.fight(), &problems).is_some();
                if !as_wanted {
                    game.sound.play(Noise::Fizzle);
                    self.stage.code_refused();
                    if let Some(code) = &problems[0].code {
                        self.stage.bug(code, new.contains(code));
                    }
                }
                if !new.is_empty() {
                    game.sound.play(Noise::Shard);
                }
                if let Some(run) = spell::refused_as_wanted(self.fight(), &problems) {
                    self.stage.code_accepted();
                    self.phase = Phase::Playing { events: run.events.clone().into(), run, wait: 0.15 };
                    self.message = Message::Task;
                    return;
                }
                let first = &problems[0];
                let mut lines = vec![problem_line(first)];
                lines.extend(new.iter().map(|code| found_line(code)));
                let mut text = vec![match lint::missing_move(first) {
                    Some(skill) if game.skills().iter().any(|(s, _)| *s == skill) => format!("You know `{skill}()`, but it only works where you write `turn`: in the ring, and against the first boss."),
                    _ => lint::explain(first),
                }];
                if let Some(wants) = &self.fight().wants {
                    text.insert(0, format!("«This is a different error. You need `{wants}`.»"));
                }
                if let Some(help) = first.help.first().filter(|_| first.yours) {
                    text.push(format!("‹The compiler suggests:› {help}"));
                }
                if problems.len() > 1 {
                    text.push(format!("‹There are {} errors. Start with this one, the others often go with it.›", problems.len()));
                }
                let outside = matches!(first.code.as_deref(), Some("E0432" | "E0433")) && first.text.contains("crate");
                if self.handed.is_some() && outside {
                    text.push("‹Down here there's only the standard library, so other crates don't work.›".into());
                }
                let place = (first.yours && first.file.is_empty() && first.line > 0).then_some((first.line, first.column));
                let editor = self.code();
                if let Some((line, column)) = place {
                    editor.go_to(line, column);
                }
                editor.problems = problems.clone();
                self.last_problems = problems;
                self.message = Message::Lines { title: "It doesn't compile yet. That costs you nothing", lines, text };
            }
            Verdict::Ran(run) => {
                let won = spell::score(&self.prepared, &run).won;
                if let Some(rule) = self.without.take().filter(|_| won) {
                    game.sound.play(Noise::Fizzle);
                    self.stage.code_refused();
                    return self.say("Lint", vec![format!("⟦{rule}⟧")]);
                }
                self.stage.code_accepted();
                self.phase = Phase::Playing { events: run.events.clone().into(), run, wait: 0.15 };
                self.message = Message::Task;
            }
        }
    }

    /// Plays the next thing that happened. Gives back how long to wait after it.
    fn play(&mut self, event: Event, game: &mut Game) -> f32 {
        let count = self.turns.len().max(1) as f32;
        let now = self.turns.iter().position(|t| *t == Turn::Waiting);
        let part = |left: i32, max: i32| (left as f32 / max.max(1) as f32).clamp(0.0, 1.0);
        match event {
            Event::Turn(show) => {
                self.now = (show, None);
                0.1
            }
            Event::Path(lines) => {
                // One line after the other, but a long loop shouldn't take all day.
                let wait = (lines.len() as f32 * 0.09).clamp(0.12, 0.5);
                self.lit = (lines, 0.0);
                wait
            }
            Event::Printed(text) => {
                self.log.push(Line::from(vec![Span::styled("you print: ", fg(paint::FAINT)), Span::styled(text, fg(paint::GREEN))]));
                0.02
            }
            Event::Answer { got, wanted } => {
                let hit = got == wanted;
                let done = self.turns.iter().filter(|t| **t != Turn::Waiting).count() + 1;
                self.now.1 = Some((self.now.0.clone(), got.clone()));
                let text = shorten(&got, 18);
                if let Some(i) = now {
                    self.turns[i] = if hit { Turn::Hit(got) } else { Turn::Missed { got, wanted } };
                }
                let row = self.turns.iter().filter(|t| matches!(t, Turn::Hit(_))).count();
                game.sound.play(if hit { Noise::Right((row.max(1) - 1) as u8) } else { Noise::Wrong });
                if hit {
                    let hits = self.turns.iter().filter(|t| matches!(t, Turn::Hit(_))).count() as f32;
                    let last = hits == count;
                    let how = if last { How::Spin } else { self.stage.next_swing() };
                    let weight = if last { 1.0 } else { 0.25 + 0.4 * done as f32 / count };
                    self.stage.attack(0, how, Blow { text, color: paint::GREEN, left: 1.0 - hits / count, weight, stopped: false })
                } else {
                    let left = self.stage.hero_health();
                    self.stage.foe_attacks(0, Blow { text, color: paint::RED, left, weight: 0.5, stopped: false })
                }
            }
            Event::Panic { text, line, wanted } => {
                if let Some(i) = now {
                    self.turns[i] = Turn::Missed { got: "panic!".into(), wanted };
                }
                let place = if line > 0 { format!(" on line {line}") } else { String::new() };
                self.log.push(Line::from(vec![Span::styled(format!("panic{place}: "), bold(paint::RED)), Span::styled(text, fg(paint::TEXT))]));
                self.now.1 = Some((self.now.0.clone(), "panic!".into()));
                game.sound.play(Noise::Panic);
                let left = self.stage.hero_health();
                self.stage.foe_attacks(0, Blow { text: "panic!".into(), color: paint::RED, left, weight: 0.8, stopped: false })
            }
            Event::Begin { hero, foe } => {
                self.arena = Some((hero, foe, hero, foe));
                0.4
            }
            Event::Round(text) => {
                self.log.push(Line::styled(text.clone(), bold(paint::GOLD)));
                self.now = (text, None);
                self.stage.guard(0.0);
                self.stage.foe_winds_up(0) - 0.1
            }
            Event::Called { call, gave } => {
                self.log.push(Line::from(vec![
                    Span::styled(format!("  {call}"), fg(paint::CYAN)),
                    Span::styled(" gives ", fg(paint::SOFT)),
                    Span::styled(gave.clone(), bold(paint::TEXT)),
                ]));
                self.now.1 = Some((call, gave.clone()));
                if self.is_forge {
                    // Try the blade on the anvil, exactly as hard as your code says.
                    let weight = gave.parse::<f32>().unwrap_or(0.0).clamp(0.0, 9.0) / 9.0;
                    let how = self.stage.next_swing();
                    return self.stage.attack(0, how, Blow { text: gave, color: paint::GOLD, left: 1.0, weight, stopped: weight == 0.0 });
                }
                0.25
            }
            Event::Looks(sprite) => {
                self.stage.foes[0].sprite = sprite;
                0.0
            }
            Event::Picture(room) => {
                self.room.step(&room);
                0.09
            }
            Event::Say(text) => {
                self.log.push(Line::styled(format!("  {text}"), fg(paint::SOFT)));
                self.now.0 = text;
                0.35
            }
            Event::Block { text, word } => {
                self.log.push(Line::styled(format!("  {text}"), fg(paint::CYAN)));
                self.now.0 = text;
                let left = self.arena.map_or(1.0, |a| part(a.0, a.2));
                self.stage.foe_attacks(0, Blow { text: if word.is_empty() { "blocked".into() } else { word }, color: paint::CYAN, left, weight: 0.3, stopped: true })
            }
            Event::Bubbles(all) => {
                self.stage.set_bubbles(&all);
                0.3
            }
            Event::Dig { text, word } => {
                self.log.push(Line::styled(format!("  {text}"), fg(paint::CYAN)));
                self.now.0 = text;
                self.stage.guard(0.3);
                self.stage.over_hero(word, paint::CYAN);
                game.sound.play(Noise::Boost);
                0.6
            }
            Event::Miss { text, what } => {
                self.log.push(Line::styled(format!("  {text}"), fg(paint::SOFT)));
                self.now.0 = text;
                let left = self.arena.map_or(1.0, |a| part(a.1, a.3));
                let how = if what.is_empty() { self.stage.next_swing() } else { How::Throw(thrown(&what)) };
                self.stage.attack(0, how, Blow { text: "nothing".into(), color: paint::SOFT, left, weight: 0.0, stopped: true })
            }
            Event::HurtFoe { damage, left, text, what } => {
                self.log.push(Line::from(vec![
                    Span::styled(format!("  {text} "), fg(paint::TEXT)),
                    Span::styled(format!("-{damage}"), bold(paint::GREEN)),
                ]));
                self.now.0 = text;
                let mut weight = 0.5;
                if let Some(a) = &mut self.arena {
                    a.1 = left;
                    weight = (part(damage, a.3) * 4.0).clamp(0.15, 1.0);
                }
                let left = self.arena.map_or(1.0, |a| part(a.1, a.3));
                let how = match what.as_str() {
                    "" if weight >= 1.0 => How::Spin,
                    "" => self.stage.next_swing(),
                    what => How::Throw(thrown(what)),
                };
                self.stage.attack(0, how, Blow { text: format!("-{damage}"), color: paint::GOLD, left, weight, stopped: false })
            }
            Event::HurtHero { damage, left, text, splash } => {
                self.log.push(Line::from(vec![
                    Span::styled(format!("  {text} "), fg(paint::TEXT)),
                    Span::styled(format!("-{damage}"), bold(paint::RED)),
                ]));
                self.now.0 = text;
                let mut weight = 0.5;
                if let Some(a) = &mut self.arena {
                    a.0 = left;
                    weight = (part(damage, a.2) * 3.0).clamp(0.2, 1.0);
                }
                let left = self.arena.map_or(1.0, |a| part(a.0, a.2));
                let blow = Blow { text: format!("-{damage}"), color: paint::RED, left, weight, stopped: false };
                if splash { self.stage.splash(blow) } else { self.stage.foe_attacks(0, blow) }
            }
            Event::Win(text) => {
                self.log.push(Line::styled(text.clone(), bold(paint::GREEN)));
                self.now = (text, None);
                0.25
            }
            Event::Lose(text) => {
                self.log.push(Line::styled(text.clone(), bold(paint::RED)));
                self.now = (text, None);
                self.stage.go_down();
                1.6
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
                    "⟦{}The dungeon waited three seconds and then stopped it.⟧ Look for a loop that never ends, or for somebody who waits for something that never comes: a pipe that's still open, or a lock that nobody gives back.",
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
                self.code().go_to(line, 1);
            }
        }
        let missed = self.turns.iter().zip(&self.prepared.turns).find_map(|(t, (show, _))| match t {
            Turn::Missed { got, wanted } if got != "panic!" => Some(format!("`{show}` gave ⟦{got}⟧, but it should give ⟨{wanted}⟩.")),
            _ => None,
        });
        text.extend(missed);
        if let Some(Event::Lose(why)) = run.events.iter().rev().find(|e| matches!(e, Event::Lose(_))) {
            text.push(format!("⟦{why}⟧"));
        }
        if self.is_forge {
            game.sound.play(Noise::Fizzle);
            return self.say("The iron cracks", text);
        }
        game.failed(self.fight());
        // Never more than three, and never the last one. This is a place to try things.
        let cost = (score.turns - score.hits).clamp(1, 3) as i32;
        let cost = cost.min(game.save.hp - 1).max(0);
        game.save.hp -= cost;
        if cost > 0 {
            text.push(format!("‹It hits back: {cost} health.›"));
        }
        self.stage = Stage::new(game.look(), &[&self.fight().sprite]);
        self.arena = None;
        self.say("It's still standing", text);
    }

    fn won(&mut self, run: Run, game: &mut Game) {
        let last = self.part + 1 == self.stages.len();
        if !self.is_forge {
            // The train that's always late: first it leaves, and in the end it stays.
            if self.fight().id == endings::TIRED {
                self.stage.will_stay(0);
            }
            self.stage.foe_dies(0, &game.sprites);
        }
        self.stage.cheer();
        // Some take a while to leave. The stars wait until the stage is empty, or nobody would see it.
        self.won_for = if self.is_forge { 0.0 } else { (0.9 - self.stage.leaving(0)).min(0.0) };
        game.sound.play(if self.fight().role == Role::Boss && last { Noise::FloorDone } else { Noise::Win });
        let text = self.judged.clone();
        let length = tokens::length(&text);
        if self.handed.is_some() {
            game.keep_code(self.fight(), text.clone());
        }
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
            game.save.blade_code = text;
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
        if self.part + 1 < self.stages.len() {
            let next = self.part + 1;
            let stages = self.stages.iter().filter_map(|f| game.meet(&f.id)).collect();
            *self = Self::with_stages(stages, next, false, game);
            return Go::Stay;
        }
        let fight = self.fight().clone();
        if self.rematch {
            // Unless this was the star that was still missing.
            return treasure::after(&fight, game);
        }
        game.tell(fight.win.clone());
        match fight.role {
            Role::Golem => {
                game.save.shards += 3;
                game.tell("The golem digs in its chest and holds out three shards.");
                game.store();
            }
            Role::Stray => {
                game.save.shards += 2;
                game.tell("It leaves two shards behind.");
                game.store();
            }
            Role::Boss => {
                game.clear_floor();
                game.tell("You feel stronger: 5 more health, and all of it back.");
            }
            _ => {}
        }
        treasure::after(&fight, game)
    }
}

impl Screen for Duel {
    /// Something to think by. As soon as your code runs, the drums come in.
    fn air(&self, game: &Game) -> Option<Air> {
        let floor = game.floor().number as u32;
        let tune = if self.fight().role == Role::Boss { Tune::Boss(floor) } else { Tune::Fight(floor) };
        let heat = match self.phase {
            // A golem walks. It doesn't fight.
            Phase::Playing { .. } => if self.room.is_empty() { 1.0 } else { 0.55 },
            _ => 0.0,
        };
        Some(Air { tune, heat, far: self.stage.dread() })
    }

    fn veil(&self) -> Veil {
        Veil::Circle
    }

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
                if self.won_for < CHEER {
                    self.won_for = CHEER;
                    return Go::Stay;
                }
                if go_on(&key) || key.code == KeyCode::Esc {
                    return self.move_on(game);
                }
                if key.code == KeyCode::Char('a') && !self.is_forge {
                    *theirs = !*theirs;
                    game.sound.play(Noise::Paper);
                }
                return Go::Stay;
            }
            Phase::Playing { .. } => {
                self.speed += 1;
                return Go::Stay;
            }
            Phase::Judging(_) => return Go::Stay,
            Phase::Write => self.stage.you_type(),
        }
        if ctrl(&key, 'r') || key.code == KeyCode::F(5) {
            self.cast(game);
        } else if ctrl(&key, 'n') {
            let at = TABS.iter().position(|(t, _)| *t == self.tab).unwrap_or(0);
            self.tab = TABS[(at + 1) % TABS.len()].0;
            game.sound.play(Noise::Tick);
        } else if ctrl(&key, 's') && self.tab == Tab::File {
            let text = submit::starter(self.fight(), &self.prepared.turns);
            match submit::write_starter(&self.path, &text) {
                Ok(to) => self.say("Lint", vec![format!("⟨Done.⟩ The starting code is in `{}`. Open it in your own editor, and hand it in when you like it.", to.display())]),
                Err(why) => self.say("Lint", vec![format!("⟦{why}⟧")]),
            }
        } else if ctrl(&key, 't') || key.code == KeyCode::F(1) {
            if matches!(self.message, Message::Hint) || self.hints == 0 {
                self.hints = (self.hints + 1).min(self.fight().hints.len());
                game.keep_hints(self.fight(), self.hints);
            }
            self.message = Message::Hint;
            game.sound.play(Noise::Page);
        } else if ctrl(&key, 'g') || key.code == KeyCode::F(2) {
            let on_task = matches!(self.message, Message::Task);
            self.message = if on_task && self.hidden_lines > 0 { Message::Given } else { Message::Task };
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
            match self.tab {
                Tab::Answer => {
                    let start = self.fight().start.clone();
                    self.editor.set_text(&start);
                    self.message = Message::Task;
                }
                Tab::Pad => self.pad.editor.set_text(super::pad::FIRST),
                Tab::File => self.path.clear(),
            }
        } else if key.code == KeyCode::Esc {
            self.keep_all(game);
            return Go::Close;
        } else {
            self.unsaved = Some(0.0);
            match self.tab {
                Tab::Answer => editor_key(&mut self.editor, &key),
                Tab::Pad => editor_key(&mut self.pad.editor, &key),
                Tab::File => match key.code {
                    KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => self.path.push(c),
                    KeyCode::Char('w' | 'h') => {
                        // The last part of the path.
                        let end = self.path.trim_end_matches(['/', '\\']).rfind(['/', '\\']).map_or(0, |i| i + 1);
                        self.path.truncate(end);
                    }
                    KeyCode::Backspace => {
                        self.path.pop();
                    }
                    KeyCode::Tab => self.path = submit::complete(&self.path),
                    KeyCode::Enter => self.cast(game),
                    _ => {}
                },
            }
        }
        Go::Stay
    }

    fn paste(&mut self, text: &str) {
        if matches!(self.phase, Phase::Write) {
            self.stage.you_type();
            self.unsaved = Some(0.0);
            match self.tab {
                Tab::Answer => self.editor.paste(text),
                Tab::Pad => self.pad.editor.paste(text),
                // Drop a file on the window, and most terminals paste its path.
                Tab::File => self.path = text.trim().to_string(),
            }
        }
    }

    fn tick(&mut self, game: &mut Game, dt: f32) -> Go {
        // Every key press during a fight makes it go faster.
        let playing = matches!(self.phase, Phase::Playing { .. });
        let dt = if playing { dt * [1.0, 3.0, 12.0][self.speed.min(2)] } else { dt };
        // In small steps, or a fast fight would jump over its own hits.
        for _ in 0..(dt / 0.05).ceil() as usize {
            self.stage.tick((dt / (dt / 0.05).ceil()).min(0.05));
        }
        if matches!(self.phase, Phase::Write) && self.fight().role != Role::Golem {
            self.stage.wait_for_you(dt);
        } else if playing {
            self.stage.to_arms();
        }
        self.stage.sing(&mut game.sound);
        self.room.tick(dt);
        self.room.sing(&mut game.sound);
        self.lit.1 += dt;
        if let Phase::Won { stars, theirs, .. } = self.phase {
            if !theirs && !self.is_forge && let Some(play) = rewards::chimes([true, stars.alone, stars.sharp], self.won_for - CHEER, self.won_for - CHEER + dt) {
                game.sound.play(play);
            }
            self.won_for += dt;
        }
        self.pad.tick(game);
        // A moment after you stop typing, your code is safe, whatever happens to the window.
        if let Some(quiet) = &mut self.unsaved {
            *quiet += dt;
            if *quiet > 1.5 && matches!(self.phase, Phase::Write) {
                self.unsaved = None;
                self.keep_all(game);
            }
        }
        if let Phase::Judging(answer) = &self.phase
            && let Ok(verdict) = answer.try_recv()
        {
            self.hear(verdict, game);
            return Go::Stay;
        }
        let Phase::Playing { events, wait, .. } = &mut self.phase else { return Go::Stay };
        *wait -= dt;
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
        let middle = Rect::new(area.x, area.y + 1, area.width, area.height - 2);
        if matches!(self.phase, Phase::Playing { .. } | Phase::Won { .. }) {
            self.draw_battle(game, buf, middle);
        } else {
            self.draw_desk(game, buf, middle, two);
        }
        match &self.phase {
            Phase::Write => {
                let run = match self.tab {
                    Tab::Pad => "run it",
                    Tab::File => "hand it in",
                    Tab::Answer if self.is_forge => "forge",
                    Tab::Answer => "fight",
                };
                let mut keys = vec![("Ctrl+R", run), ("Ctrl+T", "hint")];
                if !two && !matches!(self.message, Message::Task) {
                    keys.push(("Ctrl+G", "task"));
                } else if self.hidden_lines > 0 {
                    keys.push(("Ctrl+G", "code"));
                }
                let new_file = self.tab == Tab::File && !self.path.trim().is_empty() && !submit::path(&self.path).exists();
                keys.push(match self.tab {
                    Tab::File if new_file => ("Ctrl+S", "new file"),
                    Tab::Pad => ("Ctrl+L", "empty the pad"),
                    _ if !self.last_problems.is_empty() => ("Ctrl+O", "full error"),
                    _ if !self.log.is_empty() => ("Ctrl+O", "watch again"),
                    Tab::File => ("Tab", "complete"),
                    Tab::Answer => ("Ctrl+L", "start over"),
                });
                keys.push(("Esc", "leave"));
                paint::keys(buf, footer, &keys);
            }
            Phase::Playing { .. } => paint::keys(buf, footer, &[("any key", "faster")]),
            Phase::Judging(_) => paint::keys(buf, footer, &[]),
            // Let it fall apart first. That's the best part.
            Phase::Won { .. } if self.won_for < CHEER => paint::keys(buf, footer, &[]),
            Phase::Won { stars, length, theirs } => {
                let (stars, length, theirs) = (*stars, *length, *theirs);
                self.draw_win(game, buf, area, stars, length, theirs);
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
        let stage = if self.stages.len() > 1 { format!("  part {} of {}", self.part + 1, self.stages.len()) } else { String::new() };
        let title = Line::from(vec![
            Span::styled(format!("  {}", self.fight().name), bold(paint::EMBER)),
            Span::styled(stage, fg(paint::SOFT)),
        ]);
        buf.set_line(area.x, area.y, &title, area.width);
        let health = Line::from(vec![
            Span::styled("♥ ", bold(paint::RED)),
            Span::styled(format!("{} ", game.save.hp), bold(paint::TEXT)),
            Span::styled(format!("of {}   ", game.save.max_hp), fg(paint::SOFT)),
            Span::styled(format!("◆ {} ", game.save.shards), bold(paint::CYAN)),
        ]);
        buf.set_line(area.right().saturating_sub(health.width() as u16 + 1), area.y, &health, area.width);
    }

    /// Rows that the list below the fighters needs, with one free one.
    fn list_rows(&self) -> u16 {
        if self.is_forge { 6 } else { self.turns.len() as u16 + u16::from(!self.turns.is_empty()) }
    }

    /// How wide the fighters may be while you write. In a big window they're bigger, as long as the code keeps what it
    /// needs, and never more than about half of it all.
    fn stage_width(&self, game: &Game, area: Rect) -> u16 {
        let fight = self.fight();
        let longest = [&fight.start, &fight.given, &fight.answer].iter().flat_map(|t| t.lines()).map(|l| l.chars().count()).max().unwrap_or(0);
        let code = (longest as u16 + 10).clamp(72, 110);
        let most = area.width.saturating_sub(code).min(area.width * 11 / 20);
        let sprite = game.sprite(&fight.sprite);
        let high = area.height.saturating_sub(self.list_rows());
        [4, 3, 2].iter().map(|size| Stage::needs(sprite, *size)).find(|(w, h)| *w <= most && *h <= high).map_or(most.min(48), |(w, _)| w)
    }

    /// Where you write: the monster on the left, your code on the right, the task below.
    fn draw_desk(&mut self, game: &Game, buf: &mut Buffer, area: Rect, two: bool) {
        let side_by_side = area.width >= 116;
        // Usually eight lines are enough for a panel. It grows when there's more to say, but the
        // code above keeps some room too.
        let wide = if side_by_side { area.width / 2 } else { area.width };
        let task = (paint::wrap(&self.fight().goal, wide - 4, fg(paint::TEXT)).len() as u16 + 2).max(8);
        let says = self.message_lines(wide - 4).2.len() as u16 + 2;
        // Code is no good if half of it is missing, so that may take more.
        let most = area.height.saturating_sub(if matches!(self.message, Message::Given) { 8 } else { 12 }).max(8);
        let (one, bottom) = match (two, side_by_side) {
            (true, false) => (task, (task + says.max(7)).min(most.max(task + 7))),
            (true, true) => (task, task.max(says).min(most)),
            (false, _) if matches!(self.message, Message::Task) => (task, task.min(most)),
            (false, _) => (8, says.clamp(8, most)),
        };
        let body = Rect { height: area.height - bottom, ..area };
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
        let mut wide = if area.width >= 104 { 38 } else { 31 };
        if !self.room.is_empty() {
            // You have to count its tiles, so it gets as much as your code can do without.
            let most = area.width.saturating_sub(64).min(area.width * 9 / 20).max(wide);
            wide = self.room.width(most, body.height).max(wide);
        } else {
            wide = self.stage_width(game, body).max(wide);
        }
        let left = Rect { width: wide, ..body };
        let right = Rect { x: body.x + wide, width: body.width - wide, ..body };
        self.draw_foe(game, buf, left);
        self.draw_code(game, buf, right);
    }

    /// The fight itself: both of you across the whole screen, and your code below, with the
    /// lines lighting up as they run.
    fn draw_battle(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        // Half for the fight, or as much as the biggest boss needs, and the rest for the code.
        let need = game.sprite(&self.fight().sprite).rows() + 2;
        let high = (area.height * 3 / 5).max(need).min(area.height - 7);
        let scene = Rect { height: high, ..area };
        if self.room.is_empty() {
            self.stage.draw(&game.sprites, buf, scene, 1);
            self.draw_bars(buf, scene);
        } else {
            self.room.draw(&game.sprites, game.floor().scenery, buf, scene, game.clock);
        }
        // One small line: what's going on, and what your code said to it.
        let strip = Rect::new(area.x, scene.bottom(), area.width, 1);
        let mut spans = Vec::new();
        if let Some((call, gave)) = &self.now.1 {
            spans.push(Span::styled(call.clone(), fg(paint::CYAN)));
            spans.push(Span::styled(" gives ", fg(paint::SOFT)));
            spans.push(Span::styled(gave.clone(), bold(paint::TEXT)));
            spans.push(Span::raw("  "));
        }
        if self.now.1.as_ref().is_none_or(|(call, _)| *call != self.now.0) {
            spans.push(Span::styled(self.now.0.clone(), fg(paint::SOFT)));
        }
        let mut below = Rect { y: strip.bottom(), height: area.bottom() - strip.bottom(), ..area };
        if !self.turns.is_empty() {
            self.draw_turns(buf, Rect { width: 31, y: below.y + 1, height: below.height - 1, ..below });
            below = Rect { x: below.x + 31, width: below.width - 31, ..below };
        }
        let inner = paint::panel(buf, below, "your code", paint::EDGE);
        // The lines that ran, one after the other. The newest one is the brightest.
        let (lines, t) = &self.lit;
        let shown = ((t / 0.09) as usize + 1).min(lines.len());
        let lines = lines[..shown].to_vec();
        self.code().follow(buf, inner, &lines);
        // Drawn last: when it has a lot to say, its second line covers the edge of the panel below,
        // so that nothing on the screen has to jump.
        let spoken = paint::wrap_spans(spans, strip.width as usize - 2);
        let strip = Rect { height: spoken.len().min(2) as u16, ..strip };
        for y in strip.top()..strip.bottom() {
            for x in strip.left()..strip.right() {
                buf[(x, y)].reset();
                buf[(x, y)].set_bg(paint::PANEL);
            }
        }
        let cut = spoken.len() > 2;
        paint::write(buf, Rect { x: strip.x + 1, width: strip.width - 1, ..strip }, spoken);
        if cut {
            // Only when a player's own code has a very long answer. The test robot looks out for it.
            buf.set_string(strip.right() - 1, strip.bottom() - 1, "…", fg(paint::SOFT));
        }
    }

    /// Names and health at the top of a fight.
    fn draw_bars(&self, buf: &mut Buffer, area: Rect) {
        let row = Rect { height: 1, ..area };
        let foe = &self.stage.foes[0];
        let (mine, its) = match self.arena {
            Some((me, it, _, _)) => (Some(me), format!(" {it} ")),
            None => (None, String::new()),
        };
        if let Some(me) = mine {
            buf.set_string(row.x, row.y, " you ", bold(paint::TEXT).bg(paint::PANEL));
            paint::bar(buf, Rect::new(row.x + 5, row.y, 16, 1), self.stage.hero_health(), paint::GREEN);
            buf.set_string(row.x + 21, row.y, format!(" {me} "), bold(paint::TEXT).bg(paint::PANEL));
        }
        if self.is_forge {
            return;
        }
        let bar = Rect::new(row.right() - 22, row.y, 16, 1);
        let name = &self.fight().name;
        // On a dark strip, because a big monster that jumps gets as high as its own name.
        let left = bar.x.saturating_sub(name.chars().count() as u16 + 2);
        buf.set_string(left, row.y, format!(" {name} "), bold(paint::EMBER).bg(paint::PANEL));
        paint::bar(buf, bar, foe.shown, paint::EMBER);
        buf.set_string(bar.right(), row.y, its, bold(paint::TEXT).bg(paint::PANEL));
    }

    fn draw_foe(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        if !self.room.is_empty() {
            return self.room.draw(&game.sprites, game.floor().scenery, buf, area, game.clock);
        }
        // Everything that the list below doesn't need. If there isn't enough for both, the list gets four rows.
        let high = (game.sprite(&self.fight().sprite).rows() + 2).min(area.height.saturating_sub(4)).max(area.height.saturating_sub(self.list_rows()));
        let scene = Rect::new(area.x, area.y, area.width, high);
        self.stage.draw(&game.sprites, buf, scene, 0);
        let y = scene.bottom();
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
        self.draw_turns(buf, Rect { y, height: area.bottom() - y, ..area });
    }

    /// What the monster will ask your code, and how that went.
    fn draw_turns(&self, buf: &mut Buffer, area: Rect) {
        for (y, ((show, _), turn)) in (area.y..area.bottom()).zip(self.prepared.turns.iter().zip(&self.turns)) {
            let (mark, style, end) = match turn {
                Turn::Waiting => ("·", fg(paint::SOFT), String::new()),
                Turn::Hit(got) => ("✓", bold(paint::GREEN), format!(" {got}")),
                Turn::Missed { got, .. } => ("✗", bold(paint::RED), format!(" {got}")),
            };
            // Both of them may be long. The question gets at least half of the room.
            let room = (area.width as usize).saturating_sub(4);
            let show = shorten(show, (room / 2).max(room.saturating_sub(end.chars().count())));
            let end = shorten(&end, room.saturating_sub(show.chars().count()));
            let line = Line::from(vec![Span::styled(format!(" {mark} "), style), Span::styled(show, fg(paint::TEXT)), Span::styled(end, style)]);
            buf.set_line(area.x, y, &line, area.width - 1);
        }
    }

    /// What this monster is particular about, on the lower edge of the code.
    fn draw_rules(&self, buf: &mut Buffer, area: Rect) {
        let rule = if let Some(wants) = &self.fight().wants {
            Some((format!(" it wants error[{wants}] "), true))
        } else {
            self.fight().edits.map(|most| {
                let changed = spell::changed_lines(&self.fight().start, &self.editor.text());
                if most == 0 {
                    return (" move whole lines, change none ".to_string(), changed == 0);
                }
                (format!(" {changed} of {most} {} changed ", if most == 1 { "line" } else { "lines" }), changed <= most)
            })
        };
        if let Some((rule, fine)) = rule {
            let x = area.right().saturating_sub(rule.chars().count() as u16 + 2);
            buf.set_string(x, area.bottom() - 1, rule, if fine { fg(paint::GOLD) } else { bold(paint::RED) });
        }
    }

    fn draw_code(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        let mut area = area;
        let given = self.fight().given.trim_matches('\n').to_string();
        let below = matches!(self.message, Message::Given);
        if !below {
            self.hidden_lines = 0;
        }
        if !given.is_empty() && !below {
            let lines = paint::code(&given);
            let high = (lines.len() as u16 + 2).min(area.height / 2);
            let frame = Rect { height: high, ..area };
            let inner = paint::panel(buf, frame, "already there", paint::EDGE);
            self.hidden_lines = lines.len().saturating_sub(inner.height as usize);
            if self.hidden_lines > 0 {
                let more = format!(" {} more: Ctrl+G ", self.hidden_lines);
                buf.set_string(frame.right().saturating_sub(more.chars().count() as u16 + 2), frame.bottom() - 1, more, fg(paint::GOLD));
            }
            paint::write(buf, Rect::new(inner.x + 4, inner.y, inner.width - 4, inner.height), lines);
            area = Rect { y: area.y + high, height: area.height - high, ..area };
        }
        let writing = matches!(self.phase, Phase::Write);
        let judging = matches!(self.phase, Phase::Judging(_));
        let edge = match self.tab {
            Tab::Answer if !self.editor.problems.is_empty() => paint::RED,
            Tab::File if self.handed.as_ref().is_some_and(|h| !h.problems.is_empty()) => paint::RED,
            Tab::Pad => paint::CYAN,
            _ if writing => paint::GOLD,
            _ => paint::EDGE,
        };
        let inner = paint::panel(buf, area, "", edge);
        self.draw_rules(buf, area);
        // The tabs, on the upper edge.
        let mut spans = vec![Span::raw(" ")];
        for (i, (tab, name)) in TABS.iter().enumerate() {
            if i > 0 {
                spans.push(Span::styled("│", fg(paint::EDGE)));
            }
            let on = *tab == self.tab;
            spans.push(Span::styled(format!(" {name} "), if on { bold(paint::NIGHT).bg(edge) } else { fg(paint::SOFT) }));
        }
        spans.push(Span::styled(if judging { " compiling" } else { " Ctrl+N" }, fg(if judging { paint::CYAN } else { paint::FAINT })));
        buf.set_line(area.x + 1, area.y, &Line::from(spans), area.width.saturating_sub(2));
        match self.tab {
            Tab::Answer => self.editor.draw(buf, inner, writing),
            Tab::Pad => self.pad.draw(buf, inner, game.clock),
            Tab::File => self.draw_file(buf, inner),
        }
    }

    /// "Your file": where it is, and what was in it when you handed it in.
    fn draw_file(&mut self, buf: &mut Buffer, area: Rect) {
        let area = Rect::new(area.x + 1, area.y, area.width - 2, area.height);
        let mut y = area.y;
        let mut say = |buf: &mut Buffer, text: &str| {
            y += paint::write(buf, Rect::new(area.x, y, area.width, area.bottom().saturating_sub(y)), paint::wrap(text, area.width, fg(paint::SOFT)));
            y
        };
        let row = say(buf, "Write it in your own editor, then hand it in. A `.rs` file, or a whole folder:");
        for x in area.left()..area.right() {
            buf[(x, row)].set_bg(paint::RAISED);
        }
        // The end of a long path is the part you want to see.
        let room = area.width as usize - 3;
        let skip = self.path.chars().count().saturating_sub(room);
        let shown: String = self.path.chars().skip(skip).collect();
        let line = Line::from(vec![Span::styled("> ", bold(paint::GOLD)), Span::styled(shown, bold(paint::TEXT)), Span::styled("█", fg(paint::GOLD))]);
        buf.set_line(area.x, row, &line, area.width);
        let mut y = row + 1;
        let below = |y: u16| Rect::new(area.x, y, area.width, area.bottom().saturating_sub(y));
        if let Some(handed) = &mut self.handed {
            handed.draw(buf, below(y), false);
            return;
        }
        let there = submit::path(&self.path).exists() && !self.path.trim().is_empty();
        let text = if self.path.trim().is_empty() {
            "`Tab` completes a path. You can also drop a file on this window."
        } else if there {
            "⟨It's there.⟩ `Ctrl+R` hands it in. I read it then, and only then."
        } else {
            "Nothing there yet. `Ctrl+S` makes a new file with the starting code."
        };
        y += 1;
        paint::write(buf, below(y), paint::wrap(text, area.width, fg(paint::SOFT)));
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
        if only_one && matches!(self.message, Message::Task) {
            return self.draw_task(buf, area);
        }
        let (title, edge, lines) = self.message_lines(area.width - 4);
        let title = title.as_str();
        let inner = paint::panel(buf, area, title, edge);
        paint::write(buf, Rect::new(inner.x + 1, inner.y, inner.width - 2, inner.height), lines);
    }

    /// What Lint has to say, for a panel with room for `width` letters: title, colour, lines.
    fn message_lines(&self, width: u16) -> (String, ratatui::style::Color, Vec<Line<'static>>) {
        match &self.message {
            Message::Task => {
                let text = if self.is_forge { "Take your time. Iron is patient." } else { "Write your answer above, then press `Ctrl+R`. A mistake the compiler finds costs you nothing, so try things. `Ctrl+N` brings you to a scratch pad, and to a place where you hand in a file from your own editor." };
                ("Lint".into(), paint::EDGE, paint::wrap(text, width, fg(paint::SOFT)))
            }
            Message::Given => ("already there".into(), paint::EDGE, paint::code(self.fight().given.trim_matches('\n'))),
            Message::Hint => {
                let all = &self.fight().hints;
                let mut lines = Vec::new();
                for hint in all.iter().take(self.hints).skip(self.hints.saturating_sub(2)) {
                    lines.extend(paint::wrap(hint, width, fg(paint::TEXT)));
                }
                (format!("Hint {} of {}", self.hints, all.len()), paint::CYAN, lines)
            }
            Message::Lines { title, lines, text } => {
                let mut all = lines.clone();
                for part in text {
                    all.extend(paint::wrap(part, width, fg(paint::TEXT)));
                }
                (title.to_string(), if *title == "Lint" { paint::CYAN } else { paint::RED }, fit(all, width))
            }
        }
    }

    fn draw_win(&self, game: &Game, buf: &mut Buffer, area: Rect, stars: Stars, length: usize, theirs: bool) {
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
            format!("No longer than Lint's: {length} pieces")
        } else {
            format!("Yours is {length} pieces long. Lint's is {}", fight.par)
        };
        lines.push(star(stars.sharp, short));
        // The new move, with its picture next to it if there's room.
        let charm = game.sprites.get(&format!("charm-{}", fight.lesson)).filter(|_| area.height > 27);
        let mut picture = None;
        if !fight.lesson.is_empty() && !self.rematch {
            let rune = scrap::rune_text(&fight.lesson);
            lines.push(Line::default());
            lines.push(Line::from(vec![
                Span::styled("New move for scraps: ", fg(paint::SOFT)),
                Span::styled(format!(" {} ", rune.key), bold(paint::NIGHT).bg(paint::PURPLE)),
                Span::styled(format!(" {}", rune.title), bold(paint::TEXT)),
            ]));
            let beside = if charm.is_some() { 19 } else { 0 };
            let mut says = paint::wrap(rune.what, 58 - beside, fg(paint::TEXT));
            if let Some(charm) = charm {
                picture = Some((charm, lines.len() as u16));
                says.resize(says.len().max(5), Line::default());
                says.iter_mut().for_each(|line| line.spans.insert(0, Span::raw(" ".repeat(beside as usize))));
            }
            lines.extend(says);
        }
        let last = self.part + 1 == self.stages.len();
        if last && fight.problems() > 1 {
            lines.push(Line::default());
            let text = "Fight it again and it has a new problem for you: in your notebook (`n`), under Fights.";
            lines.extend(paint::wrap(text, 58, fg(paint::SOFT)));
        }
        let title = if last { "You win" } else { "That worked" };
        // Three big stars on top, if the window is high enough for them.
        let since = self.won_for - CHEER;
        let above = if area.height > lines.len() as u16 + 4 + rewards::STARS_HIGH { rewards::STARS_HIGH + 1 } else { 0 };
        let inner = paint::popup(buf, area, 64, lines.len() as u16 + 4 + above, title, paint::GOLD);
        if above > 0 {
            let place = Rect::new(inner.x + (inner.width - rewards::STARS_WIDE) / 2, inner.y + 1, rewards::STARS_WIDE, rewards::STARS_HIGH);
            rewards::stars(buf, place, [true, stars.alone, stars.sharp], since, game.clock);
        }
        let text = Rect::new(inner.x + 2, inner.y + 1 + above, inner.width - 4, inner.height - 1 - above);
        paint::write(buf, text, lines);
        // The picture comes last, because the lines next to it begin with spaces.
        if let Some((charm, row)) = picture {
            let place = Rect::new(text.x, text.y + row, 17, 5);
            let mut canvas = Canvas::on(place, rewards::BOX);
            let at = Place::new(if charm.width % 2 == 0 { 8.0 } else { 8.5 }, (5.0 + charm.height as f32 / 2.0).floor(), 1.0);
            canvas.sprite(charm, at, &|c| c);
            canvas.show(buf, place);
        }
    }
}

/// The question makes way for what your code said to it, which is the part you want to see.
fn shorten(text: &str, room: usize) -> String {
    if text.chars().count() <= room { text.to_string() } else { text.chars().take(room.saturating_sub(1)).chain(['…']).collect() }
}

/// The forge is a fight too: against a piece of iron that only holds so much.
fn forge_fight(game: &Game) -> Fight {
    let budget = crate::game::IRON;
    let start = if game.save.blade_code.is_empty() {
        "fn blade(swing: i32) -> i32 {\n    4\n}\n".to_string()
    } else {
        game.save.blade_code.clone()
    };
    Fight {
        again: Vec::new(),
        number: 0,
        id: FORGE.into(),
        role: Role::Forge,
        lesson: String::new(),
        after: String::new(),
        name: "The Forge".into(),
        sprite: "anvil".into(),
        enter: "Nobody is here, but the fire is lit and the hammer is warm.".into(),
        goal: format!(
            "Your code becomes your blade. `blade` says how hard swing 1, 2, 3 and so on hits, from 0 to 9. All 8 swings together may do {budget} damage at most. Then it starts again with swing 1. Hard at the start for short fights? One huge swing every third time? It's your blade, and it will hit exactly like this in every scrap."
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
                        lose(format!("Swing {{swing}} hits for {{damage}}, but a swing can only be 0 to 9."));
                        return;
                    }}
                    total += damage;
                    if total > {budget} {{
                        lose(format!("That's {{total}} damage after {{swing}} swings, and all 8 together may only do {budget}."));
                        return;
                    }}
                }}
                win(format!("{{total}} of {budget}. It holds."));
            }}"#
        ),
        skills: false,
        floor: 0,
        wants: None,
        edits: None,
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
