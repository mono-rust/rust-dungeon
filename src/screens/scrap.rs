//! A scrap on the screen: foes, moves, and now and then a quick call.
//!
//! The rules are in `src/scrap.rs`. This file shows what they say, one happening at a time.
//! After every two runes the next one sparks: then you get a small piece of Rust, and if you
//! know what it does, the rune works twice as hard. Ideas from earlier floors come back here.

use super::{Go, Screen, duel::backdrop, go_on};
use crate::content::Call;
use crate::game::Game;
use crate::paint::{self, bold, fg};
use crate::pixels::Effect;
use crate::scrap::{self, Foe, Happening, Move, Plan};
use ratatui::{
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent},
    layout::Rect,
    text::{Line, Span},
};
use std::collections::VecDeque;

/// How many runes before one sparks.
const SPARKS: usize = 2;
const REFUSED: &str = "Rust refuses it";

struct Question {
    call: Call,
    /// (text, is it right)
    options: Vec<(String, bool)>,
    at: usize,
    picked: Option<usize>,
    cast: Move,
}

/// A number that floats up from whoever got hurt.
struct Float {
    foe: Option<usize>,
    text: String,
    color: ratatui::style::Color,
    age: f32,
}

enum Phase {
    /// The very first scrap: a few words before it starts.
    Hello,
    /// Your turn.
    Choose,
    Asking(Box<Question>),
    /// Happenings are being shown. After the last one it's either your turn or the end.
    Showing,
    Won,
    Lost,
}

pub struct Scrap {
    rules: scrap::Scrap,
    phase: Phase,
    queue: VecDeque<Happening>,
    wait: f32,
    at: usize,
    foe: usize,
    sparks: usize,
    line: String,
    floats: Vec<Float>,
    /// Health as the screen shows it, which runs a little behind the rules.
    shown: Vec<f32>,
    shown_hp: i32,
    flash: Vec<f32>,
    crumble: Vec<f32>,
    lunge: Vec<f32>,
    ouch: f32,
    prize: String,
}

impl Scrap {
    pub fn new(kind: &str, game: &mut Game) -> Self {
        let runes = game.carried();
        let first = game.save.scraps_seen == 0;
        game.save.scraps_seen += 1;
        let save = &game.save;
        let floor = save.dungeon.as_ref().map_or(1, |d| d.floor);
        let rules = scrap::Scrap::new(kind, floor, &mut game.rng).with_hero(
            save.hp,
            save.max_hp,
            &save.blade,
            &runes,
            &save.relics,
        );
        let count = rules.foes.len();
        Self {
            shown: rules.foes.iter().map(|f| f.hp as f32).collect(),
            shown_hp: rules.hp,
            rules,
            phase: if first { Phase::Hello } else { Phase::Choose },
            queue: VecDeque::new(),
            wait: 0.0,
            at: 0,
            foe: 0,
            sparks: 0,
            line: scrap::hello(kind).to_string(),
            floats: Vec::new(),
            flash: vec![0.0; count],
            crumble: vec![0.0; count],
            lunge: vec![0.0; count],
            ouch: 0.0,
            prize: String::new(),
        }
    }

    fn aim(&mut self) {
        if self.rules.foes[self.foe].hp <= 0 {
            self.foe = self.rules.foes.iter().position(|f| f.hp > 0).unwrap_or(0);
        }
    }

    fn choose(&mut self, i: usize, game: &mut Game) {
        let moves = self.rules.moves();
        let Some(m) = moves.get(i).cloned() else { return };
        self.at = i;
        self.aim();
        if let Some(problem) = self.rules.problem_with(&m, self.foe) {
            self.line = problem.to_string();
            return;
        }
        if let Move::Rune(rune) = &m {
            if self.sparks >= SPARKS
                && let Some(question) = self.ask(rune, m.clone(), game)
            {
                self.phase = Phase::Asking(Box::new(question));
                return;
            }
            self.sparks = (self.sparks + 1).min(SPARKS);
        }
        self.play(&m, false);
    }

    fn play(&mut self, m: &Move, strong: bool) {
        self.line = match m {
            Move::Rune(id) => {
                let text = scrap::rune_text(id);
                format!("{}{}", text.title, if strong { ", twice as strong!" } else { "." })
            }
            other => format!("{}.", scrap::name(other)),
        };
        let happenings = self.rules.play(m, self.foe, strong);
        self.queue.extend(happenings);
        self.phase = Phase::Showing;
        self.wait = 0.0;
    }

    fn end_turn(&mut self) {
        let happenings = self.rules.end_turn();
        self.queue.extend(happenings);
        self.phase = Phase::Showing;
        self.wait = 0.1;
    }

    /// Picks a question: most often about the rune in your hand, and about what went wrong before.
    fn ask(&self, rune: &str, cast: Move, game: &mut Game) -> Option<Question> {
        let mut bag: Vec<&Call> = Vec::new();
        for call in game.floors.iter().flat_map(|f| &f.calls) {
            if !game.knows(&call.lesson) || game.recent_calls.contains(&call.code) {
                continue;
            }
            let (right, wrong) = game.save.calls.get(&call.lesson).copied().unwrap_or_default();
            let weight = 1 + 3 * (call.lesson == rune) as usize + (wrong * 2).saturating_sub(right).min(4);
            bag.extend(std::iter::repeat_n(call, weight));
        }
        if bag.is_empty() {
            return None;
        }
        let call = (*game.rng.pick(&bag)).clone();
        game.recent_calls.push_back(call.code.clone());
        if game.recent_calls.len() > 12 {
            game.recent_calls.pop_front();
        }
        let mut options = match &call.prints {
            Some(prints) => {
                let mut options = vec![(prints.trim_end().to_string(), true)];
                options.extend(call.decoys.iter().map(|d| (d.clone(), false)));
                options.push((REFUSED.to_string(), false));
                options
            }
            None => {
                let mut options = vec![(REFUSED.to_string(), true)];
                options.extend(call.decoys.iter().map(|d| (d.clone(), false)));
                if call.decoys.is_empty() {
                    options.push(("It runs fine".to_string(), false));
                }
                options
            }
        };
        if self.rules.has("duck") && options.len() > 2 {
            options.remove(1);
        }
        game.rng.shuffle(&mut options);
        Some(Question { call, options, at: 0, picked: None, cast })
    }

    fn answer(&mut self, i: usize, game: &mut Game) {
        let Phase::Asking(q) = &mut self.phase else { return };
        if i >= q.options.len() {
            return;
        }
        q.at = i;
        q.picked = Some(i);
        let right = q.options[i].1;
        let count = game.save.calls.entry(q.call.lesson.clone()).or_default();
        if right { count.0 += 1 } else { count.1 += 1 }
    }

    fn show(&mut self, happening: Happening) -> f32 {
        let name = |s: &Self, foe: usize| s.rules.foes[foe].name.to_string();
        match happening {
            Happening::HitFoe { foe, damage, blocked } => {
                self.shown[foe] = (self.shown[foe] - damage as f32).max(0.0);
                self.flash[foe] = 1.0;
                let text = if damage == 0 { "blocked".to_string() } else { format!("-{damage}") };
                let color = if damage == 0 { paint::SOFT } else { paint::GOLD };
                self.floats.push(Float { foe: Some(foe), text, color, age: 0.0 });
                if blocked > 0 && damage > 0 {
                    self.line = format!("Its guard takes {blocked}, the rest goes through.");
                }
                0.22
            }
            Happening::FoeDied { foe } => {
                self.crumble[foe] = 0.01;
                self.line = format!("{} falls apart.", name(self, foe));
                0.35
            }
            Happening::Split { foe } => {
                let half = self.shown[foe];
                self.shown.push(half);
                self.flash.push(1.0);
                self.crumble.push(0.0);
                self.lunge.push(0.0);
                self.line = format!("{} splits in two!", name(self, foe));
                0.5
            }
            Happening::HitHero { foe, damage, blocked } => {
                self.lunge[foe] = 1.0;
                self.shown_hp = (self.shown_hp - damage).max(0);
                if damage > 0 {
                    self.ouch = 1.0;
                }
                let text = if damage > 0 { format!("-{damage}") } else { "blocked".into() };
                self.floats.push(Float { foe: None, text, color: if damage > 0 { paint::RED } else { paint::CYAN }, age: 0.0 });
                self.line = match (damage, blocked) {
                    (0, _) => format!("{} hits your guard.", name(self, foe)),
                    (d, 0) => format!("{} hits you for {d}.", name(self, foe)),
                    (d, b) => format!("{} hits you for {d}. Your guard took {b}.", name(self, foe)),
                };
                0.55
            }
            Happening::HeroGuards(n) => {
                self.floats.push(Float { foe: None, text: format!("+{n} guard"), color: paint::CYAN, age: 0.0 });
                0.2
            }
            Happening::FoeGuards { foe, amount } => {
                self.line = format!("{} hides behind {amount} guard.", name(self, foe));
                0.45
            }
            Happening::FoeRests { foe } => {
                self.line = format!("{} catches its breath.", name(self, foe));
                0.4
            }
            Happening::FoeWindsUp { foe } => {
                self.line = format!("{} winds up. That will hurt.", name(self, foe));
                0.5
            }
            Happening::Pinned { foe } => {
                self.floats.push(Float { foe: Some(foe), text: "pinned".into(), color: paint::PURPLE, age: 0.0 });
                0.3
            }
            Happening::Rewritten { foe } => {
                self.floats.push(Float { foe: Some(foe), text: "rewritten".into(), color: paint::PURPLE, age: 0.0 });
                0.3
            }
            Happening::Waits { foe } => {
                self.floats.push(Float { foe: Some(foe), text: "waits".into(), color: paint::PURPLE, age: 0.0 });
                0.12
            }
            Happening::Packed(what) => {
                self.line = format!("`combo()` is now {what}.");
                0.3
            }
            Happening::NewTurn => 0.0,
            Happening::Won => 0.5,
            Happening::Lost => 0.6,
        }
    }

    fn collect(&mut self, game: &mut Game) {
        game.save.hp = self.rules.hp;
        game.save.shards += self.rules.shards;
        game.save.scraps_won += 1;
        let mut prize = vec![format!("◆ {} shard{}", self.rules.shards, if self.rules.shards == 1 { "" } else { "s" })];
        let mut healed = if self.rules.has("bread") { 4 } else { 0 };
        if game.rng.chance(30) {
            healed += 5;
            prize.push("something that was probably a sausage".into());
        }
        if healed > 0 {
            game.heal(healed);
            prize.push(format!("{healed} health back"));
        }
        self.prize = prize.join(", ");
        game.store();
    }
}

impl Screen for Scrap {
    fn key(&mut self, key: KeyEvent, game: &mut Game) -> Go {
        match &mut self.phase {
            Phase::Hello => {
                if go_on(&key) || key.code == KeyCode::Esc {
                    self.phase = Phase::Choose;
                }
            }
            Phase::Won => {
                if go_on(&key) || key.code == KeyCode::Esc {
                    return Go::Close;
                }
            }
            Phase::Lost => {
                if go_on(&key) || key.code == KeyCode::Esc {
                    game.faint();
                    return Go::Close;
                }
            }
            Phase::Showing => self.wait = self.wait.min(0.05),
            Phase::Asking(q) => {
                if let Some(picked) = q.picked {
                    if go_on(&key) {
                        let (right, cast) = (q.options[picked].1, q.cast.clone());
                        self.sparks = 0;
                        self.play(&cast, right);
                    }
                    return Go::Stay;
                }
                let count = q.options.len();
                match key.code {
                    KeyCode::Up | KeyCode::Char('k') => q.at = (q.at + count - 1) % count,
                    KeyCode::Down | KeyCode::Char('j') => q.at = (q.at + 1) % count,
                    KeyCode::Char(c @ '1'..='9') => self.answer(c as usize - '1' as usize, game),
                    _ if go_on(&key) => {
                        let at = q.at;
                        self.answer(at, game);
                    }
                    _ => {}
                }
            }
            Phase::Choose => {
                let moves = self.rules.moves().len();
                match key.code {
                    KeyCode::Char(c @ '1'..='9') => self.choose(c as usize - '1' as usize, game),
                    KeyCode::Up | KeyCode::Char('k') => self.at = (self.at + moves - 1) % moves,
                    KeyCode::Down | KeyCode::Char('j') => self.at = (self.at + 1) % moves,
                    KeyCode::Enter => self.choose(self.at, game),
                    KeyCode::Left | KeyCode::Right | KeyCode::Tab => {
                        let count = self.rules.foes.len();
                        let step = if key.code == KeyCode::Left { count - 1 } else { 1 };
                        for i in 1..=count {
                            let next = (self.foe + i * step) % count;
                            if self.rules.foes[next].hp > 0 {
                                self.foe = next;
                                break;
                            }
                        }
                    }
                    KeyCode::Char(' ' | 'e') => self.end_turn(),
                    KeyCode::Esc => {
                        // You can run, but they get one last go at you.
                        self.rules.end_turn();
                        if self.rules.hp <= 0 {
                            game.faint();
                        } else {
                            game.save.hp = self.rules.hp;
                            game.tell("You run. Something bites you on the way out.");
                        }
                        return Go::Close;
                    }
                    _ => {}
                }
            }
        }
        Go::Stay
    }

    fn tick(&mut self, game: &mut Game, dt: f32) -> Go {
        for v in self.flash.iter_mut().chain([&mut self.ouch]) {
            *v = (*v - dt * 4.5).max(0.0);
        }
        for v in &mut self.lunge {
            *v = (*v - dt * 3.0).max(0.0);
        }
        for v in self.crumble.iter_mut().filter(|v| **v > 0.0) {
            *v = (*v + dt * 2.0).min(1.0);
        }
        for f in &mut self.floats {
            f.age += dt;
        }
        self.floats.retain(|f| f.age < 0.9);
        if !matches!(self.phase, Phase::Showing) {
            return Go::Stay;
        }
        self.wait -= dt;
        if self.wait > 0.0 {
            return Go::Stay;
        }
        match self.queue.pop_front() {
            Some(Happening::Won) => {
                self.collect(game);
                self.phase = Phase::Won;
            }
            Some(Happening::Lost) => self.phase = Phase::Lost,
            Some(happening) => self.wait = self.show(happening),
            None => {
                self.aim();
                self.phase = Phase::Choose;
                // Nothing left to do this turn? Then it's over by itself.
                let can_act = self.rules.moves().iter().any(|m| self.rules.problem_with(m, self.foe).is_none());
                if !can_act {
                    self.end_turn();
                }
            }
        }
        Go::Stay
    }

    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        let moves = self.rules.moves();
        let low = 12;
        let stage = Rect::new(area.x, area.y, area.width, area.height - low - 1);
        backdrop(buf, stage, self.ouch);
        let count = self.shown.len() as u16;
        let slot = (area.width - 26) / count;
        // A slime that just split is two in the rules before the screen has shown it.
        for (i, foe) in self.rules.foes.iter().enumerate().take(self.shown.len()) {
            let place = Rect::new(area.x + 24 + slot * i as u16, stage.y, slot, stage.height);
            self.draw_foe(game, buf, place, i, foe);
        }
        self.draw_hero(buf, Rect::new(area.x + 2, stage.y + 1, 22, stage.height - 1));
        let panel = Rect::new(area.x, stage.bottom(), area.width, low);
        let inner = paint::panel(buf, panel, "", paint::EDGE);
        let line = paint::marked(&self.line, bold(paint::TEXT));
        buf.set_line(panel.x + 2, panel.y, &Line::from([vec![Span::raw(" ")], line, vec![Span::raw(" ")]].concat()), panel.width - 4);
        self.draw_moves(buf, inner, &moves);
        let footer = Rect::new(area.x, area.bottom() - 1, area.width, 1);
        match &self.phase {
            Phase::Choose if self.rules.foes.iter().filter(|f| f.hp > 0).count() > 1 => paint::keys(
                buf,
                footer,
                &[("1-9", "move"), ("Tab", "aim"), ("Space", "end turn"), ("Esc", "run away")],
            ),
            Phase::Choose => paint::keys(buf, footer, &[("1-9", "move"), ("Space", "end turn"), ("Esc", "run away")]),
            Phase::Asking(q) => {
                draw_question(buf, area, q);
                let keys: &[_] = if q.picked.is_some() { &[("Enter", "go on")] } else { &[("1 2 3", "answer")] };
                paint::keys(buf, footer, keys);
            }
            Phase::Showing => paint::keys(buf, footer, &[]),
            Phase::Hello => {
                let inner = paint::popup(buf, area, 62, 14, "Your first scrap", paint::GOLD);
                let text = "No code this time. This one is quick and dirty.\n\nAbove its head you see what it will do «next». You go first, and you have «3 energy». Each move says what it does right now, with the numbers filled in.\n\nWhen your energy is gone, or you press `Space`, it does what it said. Then it's your turn again.\n\nEvery idea you learn down here becomes one more move.";
                paint::write(buf, Rect::new(inner.x + 1, inner.y, inner.width - 2, inner.height), paint::wrap(text, inner.width - 2, fg(paint::TEXT)));
                paint::keys(buf, footer, &[("Enter", "let's go")]);
            }
            Phase::Won => {
                let inner = paint::popup(buf, area, 56, 6, "It's over", paint::GOLD);
                let lines = paint::wrap(&format!("On the floor: «{}».", self.prize), inner.width - 2, fg(paint::TEXT));
                paint::write(buf, Rect::new(inner.x + 1, inner.y + 1, inner.width - 2, 3), lines);
                paint::keys(buf, footer, &[("Enter", "go on")]);
            }
            Phase::Lost => {
                let inner = paint::popup(buf, area, 56, 6, "Your legs give way", paint::RED);
                let lines = paint::wrap("Nothing you've learned is lost. You just need a lie-down.", inner.width - 2, fg(paint::TEXT));
                paint::write(buf, Rect::new(inner.x + 1, inner.y + 1, inner.width - 2, 3), lines);
                paint::keys(buf, footer, &[("Enter", "close your eyes")]);
            }
        }
    }
}

impl Scrap {
    fn draw_foe(&self, game: &Game, buf: &mut Buffer, area: Rect, i: usize, foe: &Foe) {
        let sprite = game.sprite(foe.sprite);
        let breath = ((game.clock * 2.6 + i as f32 * 1.7).sin() * 0.9).round() as i32;
        let effect = Effect {
            flash: self.flash[i] * 0.85,
            crumble: self.crumble[i],
            drop: breath,
            shift: -(self.lunge[i] * 7.0) as i32,
            dim: 0.0,
            largest: 3,
        };
        // Leave room for the name, the bar and the plan above its head.
        let floor = Rect { height: area.height - 3, y: area.y + 3, ..area };
        sprite.draw(buf, floor, effect);
        if self.crumble[i] >= 1.0 || foe.hp <= 0 && self.crumble[i] > 0.0 {
            return;
        }
        let aimed = i == self.foe && self.rules.foes.len() > 1 && matches!(self.phase, Phase::Choose);
        let name = Line::from(vec![
            Span::styled(if aimed { "▶ " } else { "" }, bold(paint::GOLD)),
            Span::styled(foe.name, if aimed { bold(paint::GOLD) } else { fg(paint::SOFT) }),
        ]);
        paint::center(buf, Rect { height: 1, ..area }, name);
        let wide = area.width.min(20) - 4;
        let bar = Rect::new(area.x + (area.width - wide) / 2, area.y + 1, wide, 1);
        paint::bar(buf, bar, self.shown[i] / foe.max as f32, paint::EMBER);
        buf.set_string(bar.right() + 1, bar.y, format!("{}", self.shown[i] as i32), bold(paint::TEXT));
        let plan = self.plan_text(foe, area.width < 24);
        paint::center(buf, Rect::new(area.x, area.y + 2, area.width, 1), plan);
        for f in self.floats.iter().filter(|f| f.foe == Some(i)) {
            let y = (area.y + 6).saturating_sub((f.age * 5.0) as u16);
            paint::center(buf, Rect::new(area.x, y, area.width, 1), Line::styled(f.text.clone(), bold(f.color)));
        }
    }

    fn plan_text(&self, foe: &Foe, short: bool) -> Line<'static> {
        let hidden = foe.traits.hidden && !self.rules.has("lamp") && foe.pinned == 0;
        let mut spans = if short { Vec::new() } else { vec![Span::styled("next: ", fg(paint::FAINT))] };
        spans.push(if hidden {
            Span::styled("? ? ?", bold(paint::PURPLE))
        } else {
            match foe.plan {
                Plan::Hit(n) => Span::styled(format!("hits you for {n}"), bold(paint::RED)),
                Plan::Guard(n) => Span::styled(format!("guards {n}"), bold(paint::BLUE)),
                Plan::WindUp => Span::styled("winds up", bold(paint::EMBER)),
                Plan::Rest => Span::styled("rests", bold(paint::GREEN)),
            }
        });
        if foe.pinned > 0 {
            spans.push(Span::styled(if short { " (ink)" } else { " (pinned)" }, fg(paint::PURPLE)));
        }
        if foe.guard > 0 {
            spans.push(Span::styled(format!("  guard {}", foe.guard), fg(paint::BLUE)));
        }
        Line::from(spans)
    }

    fn draw_hero(&self, buf: &mut Buffer, area: Rect) {
        let hp = self.shown_hp;
        let mut y = area.y;
        let mut put = |line: Line| {
            buf.set_line(area.x, y, &line, area.width);
            y += 1;
        };
        put(Line::from(vec![
            Span::styled("♥ ", bold(paint::RED)),
            Span::styled(format!("{hp}"), bold(paint::TEXT)),
            Span::styled(format!(" of {}", self.rules.max_hp), fg(paint::SOFT)),
        ]));
        put(Line::default());
        let guard = if self.rules.guard > 0 { bold(paint::CYAN) } else { fg(paint::FAINT) };
        put(Line::styled(format!("guard {}", self.rules.guard), guard));
        let energy = "●".repeat(self.rules.energy.max(0) as usize) + &"○".repeat((scrap::ENERGY - self.rules.energy).max(0) as usize);
        put(Line::from(vec![Span::styled("energy ", fg(paint::SOFT)), Span::styled(energy, bold(paint::GOLD))]));
        let sparks = "✦".repeat(self.sparks) + &"✧".repeat(SPARKS - self.sparks);
        let ready = self.sparks >= SPARKS;
        put(Line::from(vec![
            Span::styled("spark  ", fg(paint::SOFT)),
            Span::styled(sparks, bold(if ready { paint::CYAN } else { paint::FAINT })),
        ]));
        if ready {
            put(Line::styled("The next rune sparks!", bold(paint::CYAN)));
        }
        paint::bar(buf, Rect::new(area.x, area.y + 1, 18, 1), hp as f32 / self.rules.max_hp as f32, paint::RED);
        for f in self.floats.iter().filter(|f| f.foe.is_none()) {
            let y = (area.y + 9).saturating_sub((f.age * 3.0) as u16).min(area.bottom() - 1);
            buf.set_string(area.x + 2, y, &f.text, bold(f.color));
        }
    }

    fn draw_moves(&self, buf: &mut Buffer, area: Rect, moves: &[Move]) {
        for (i, m) in moves.iter().enumerate() {
            let y = area.y + i as u16;
            if y >= area.bottom() {
                break;
            }
            let ready = self.rules.problem_with(m, self.foe).is_none();
            let on = i == self.at && matches!(self.phase, Phase::Choose);
            if on {
                for x in area.left()..area.right() {
                    buf[(x, y)].set_bg(paint::RAISED);
                }
            }
            let (key, title) = match m {
                Move::Rune(id) => {
                    let honed = self.rules.runes.iter().any(|(r, h)| r == id && *h);
                    (scrap::rune_text(id).key, format!("{}{}", scrap::name(m), if honed { "+" } else { "" }))
                }
                other => ("", scrap::name(other)),
            };
            let what = self.rules.describe(m, self.foe);
            let tone = |c| if ready { bold(c) } else { fg(paint::FAINT) };
            let mut spans = vec![
                Span::styled(format!(" {} ", i + 1), tone(paint::GOLD)),
                Span::styled(format!("{} ", "●".repeat(self.rules.cost(m).max(0) as usize)), tone(paint::GOLD)),
            ];
            let used: usize = spans.iter().map(Span::width).sum();
            spans.push(Span::raw(" ".repeat(8usize.saturating_sub(used))));
            spans.push(Span::styled(format!("{key:6}"), tone(paint::PURPLE)));
            spans.push(Span::styled(format!("{title:10}"), tone(paint::TEXT)));
            buf.set_line(area.x, y, &Line::from(spans), area.width);
            let words = Line::from(paint::marked(&what, fg(if ready { paint::SOFT } else { paint::FAINT })));
            buf.set_line(area.x + 24, y, &words, area.width - 24);
        }
    }
}

fn draw_question(buf: &mut Buffer, area: Rect, q: &Question) {
    let code = paint::code(q.call.code.trim_matches('\n'));
    let why = q.picked.map(|p| {
        let right = q.options[p].1;
        let start = if right { "⟨Yes! The rune works twice as hard.⟩" } else { "⟦Not quite. The rune still works, just not harder.⟧" };
        paint::wrap(&format!("{start} {}", q.call.why), 56, fg(paint::TEXT))
    });
    let high = code.len() + q.options.len() + 4 + why.as_ref().map_or(3, Vec::len);
    let inner = paint::popup(buf, area, 62, high as u16 + 1, "Spark! What does this do?", paint::CYAN);
    let inner = Rect::new(inner.x + 2, inner.y, inner.width - 4, inner.height);
    let mut y = inner.y + 1;
    y += paint::write(buf, Rect { y, height: inner.bottom() - y, ..inner }, code) + 1;
    for (i, (text, good)) in q.options.iter().enumerate() {
        let (mark, style) = match q.picked {
            None if i == q.at => ("▶", bold(paint::GOLD)),
            None => (" ", fg(paint::TEXT)),
            Some(_) if *good => ("✓", bold(paint::GREEN)),
            Some(p) if p == i => ("✗", bold(paint::RED)),
            Some(_) => (" ", fg(paint::FAINT)),
        };
        buf.set_stringn(inner.x, y, format!("{mark} {}  {text}", i + 1), inner.width as usize, style);
        y += 1;
    }
    y += 1;
    if let Some(lines) = why {
        paint::write(buf, Rect { y, height: inner.bottom().saturating_sub(y), ..inner }, lines);
    }
}
