//! A scrap on the screen: foes, moves, and now and then a quick call.
//!
//! The rules are in `src/scrap.rs`. This file shows what they say, one happening at a time.
//! After every two runes the next one sparks: then you get a small piece of Rust, and if you
//! know what it does, the rune works twice as hard. Ideas from earlier floors come back here.

use super::{Go, Screen, go_on, night::Night};
use crate::content::Call;
use crate::game::Game;
use crate::paint::{self, bold, fg};
use crate::scrap::{self, Foe, Happening, Move, Plan};
use crate::sound::{Air, Noise, Tune};
use crate::stage::{Blow, How, Stage};
use crate::veil::Veil;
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
    /// You and them, moving.
    stage: Stage,
    /// How the rune in your hand hits: with a swing, a throw, or all the way round.
    how: Option<How>,
    /// Health as the screen shows it, which runs a little behind the rules.
    shown: Vec<i32>,
    shown_hp: i32,
    /// Rows for the list of moves.
    low: u16,
    prize: String,
    /// How it ended, once it did: did you win?
    over: Option<bool>,
}

/// How you swing, throw or grab when you use a move. The picture that flies along is in `charm.rs`.
pub(super) fn how(id: &str) -> How {
    match id {
        "for" => How::Spin,
        "as" | "borrow" => How::Throw((123, 228, 228)),
        "let" => How::Throw((167, 107, 219)),
        "mut" => How::Throw((244, 239, 226)),
        "move" => How::Grab((248, 218, 90)),
        "scope" => How::Over,
        "slice" | "iflet" | "result" | "bound" | "nest" => How::Stab,
        "box" => How::Throw((206, 160, 104)),
        "carry" => How::Grab((104, 152, 112)),
        "send" => How::Throw((92, 128, 186)),
        "both" => How::Over,
        "within" => How::Stab,
        "poll" => How::Throw((248, 218, 90)),
        "arc" => How::Throw((104, 152, 112)),
        "shared" => How::Throw((238, 120, 150)),
        "drop" => How::Throw((248, 200, 96)),
        "option" => How::Throw((116, 207, 82)),
        "next" => How::Throw((248, 218, 90)),
        "dyn" => How::Spin,
        "oops" => How::Over,
        "struct" => How::Over,
        "inside" => How::Grab((123, 228, 228)),
        _ => How::Under,
    }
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
        );
        let kinds: Vec<&str> = rules.foes.iter().map(|f| f.sprite).collect();
        let mut stage = Stage::new(game.look(), &kinds);
        stage.set_hero_health(rules.hp as f32 / rules.max_hp as f32);
        stage.foe_says_hello();
        // Two moves you always have, your runes, and `combo()` if you know `fn`.
        let moves = 2 + rules.runes.len() + rules.runes.iter().any(|(r, _)| r == "fn") as usize;
        Self {
            stage,
            how: None,
            low: (moves as u16 + 2).max(8),
            shown: rules.foes.iter().map(|f| f.hp).collect(),
            shown_hp: rules.hp,
            rules,
            phase: if first { Phase::Hello } else { Phase::Choose },
            queue: VecDeque::new(),
            wait: 0.0,
            at: 0,
            foe: 0,
            sparks: 0,
            line: scrap::hello(kind).to_string(),
            prize: String::new(),
            over: None,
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
            game.sound.play(Noise::Nope);
            return;
        }
        if let Move::Rune(rune) = &m {
            if self.sparks >= SPARKS
                && let Some(question) = self.ask(rune, m.clone(), game)
            {
                self.phase = Phase::Asking(Box::new(question));
                game.sound.play(Noise::Spark);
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
        self.how = match m {
            Move::Rune(id) => Some(how(id)),
            _ => None,
        };
        match m {
            Move::Rune(id) => self.stage.charm(id, scrap::rune_text(id).key, self.foe, strong),
            Move::Combo => self.stage.charm("fn", "combo()", self.foe, strong),
            _ => {}
        }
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
                let mut options = vec![(crash_in_words(prints.trim_end()), true)];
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
        game.sound.play(if right { Noise::Right(4) } else { Noise::Wrong });
    }

    fn show(&mut self, happening: Happening, game: &mut Game) -> f32 {
        // What the stage doesn't make a sound for itself.
        match &happening {
            Happening::Flipped { .. } => game.sound.play(Noise::Paper),
            Happening::Taught(_) | Happening::Breath(_) | Happening::Packed(_) | Happening::PlanB(_) | Happening::Saved(_) | Happening::Noted(_) | Happening::Promised(_) | Happening::StandsBy(_) | Happening::Unsaid(_) | Happening::Pocket(_) | Happening::Always(_) | Happening::LastWord(_) | Happening::Heals(_) | Happening::Helper(_) => game.sound.play(Noise::Boost),
            Happening::Tagged { .. } | Happening::Due { .. } => game.sound.play(Noise::Paper),
            Happening::Dripping(_) => game.sound.play(Noise::Pop.loud(0.8).pitch(0.7)),
            Happening::Rises { .. } => game.sound.play(Noise::Split.loud(0.7).pitch(0.8)),
            Happening::Counts(n) => game.sound.play(Noise::Pop.loud(0.8).pitch(1.3 - 0.2 * *n as f32)),
            Happening::Trips { .. } => game.sound.play(Noise::Bump),
            Happening::Boxed(_) | Happening::Fetched { .. } => game.sound.play(Noise::Paper),
            Happening::Locked | Happening::LockedOut { .. } => game.sound.play(Noise::Clang.loud(0.7)),
            Happening::Pops { .. } => game.sound.play(Noise::Pop),
            Happening::Unwinds { .. } => game.sound.play(Noise::Pop.loud(0.6).pitch(0.8)),
            Happening::Ticket(_) => game.sound.play(Noise::Paper),
            Happening::Red { .. } | Happening::Wakes { .. } | Happening::Rerun => game.sound.play(Noise::Ding.loud(0.7)),
            Happening::TurnsOver { .. } => game.sound.play(Noise::Rattle.loud(0.7)),
            Happening::TooLate { .. } => game.sound.play(Noise::Whistle.loud(0.7)),
            Happening::Won => game.sound.play(Noise::Win),
            _ => {}
        }
        let name = |s: &Self, foe: usize| s.rules.foes[foe].name.to_string();
        let left = |s: &Self, foe: usize| s.shown[foe] as f32 / s.rules.foes[foe].max.max(1) as f32;
        match happening {
            Happening::HitFoe { foe, damage, blocked } => {
                self.shown[foe] = (self.shown[foe] - damage).max(0);
                let (text, color) = if damage == 0 { ("blocked".to_string(), paint::SOFT) } else { (format!("-{damage}"), paint::GOLD) };
                if blocked > 0 && damage > 0 {
                    self.line = match self.rules.foes[foe].traits.layers {
                        0 => format!("Its guard takes {blocked}, the rest goes through."),
                        1 => "Snip. One thread less.".into(),
                        _ => format!("Only the top layer comes off: {damage}."),
                    };
                }
                let how = self.how.unwrap_or_else(|| self.stage.next_swing());
                let weight = (damage as f32 / 14.0).min(1.0);
                let left = left(self, foe);
                self.stage.attack(foe, how, Blow { text, color, left, weight, stopped: damage == 0 })
            }
            Happening::FoeDied { foe } => {
                self.line = format!("{} falls apart.", name(self, foe));
                self.stage.foe_dies(foe, &game.sprites)
            }
            Happening::Split { foe } => {
                self.shown.push(self.shown[foe]);
                self.line = format!("{} splits in two!", name(self, foe));
                self.stage.foe_splits(foe)
            }
            Happening::HitHero { foe, damage, blocked } => {
                self.shown_hp = (self.shown_hp - damage).max(0);
                self.line = match (damage, blocked) {
                    (0, _) => format!("{} hits your guard.", name(self, foe)),
                    (d, 0) => format!("{} hits you for {d}.", name(self, foe)),
                    (d, b) => format!("{} hits you for {d}. Your guard took {b}.", name(self, foe)),
                };
                let (text, color) = if damage > 0 { (format!("-{damage}"), paint::RED) } else { ("blocked".into(), paint::CYAN) };
                let left = self.shown_hp as f32 / self.rules.max_hp as f32;
                let weight = (damage as f32 / 10.0).clamp(0.2, 1.0);
                self.stage.foe_attacks(foe, Blow { text, color, left, weight, stopped: damage == 0 })
            }
            Happening::HeroGuards(n) => {
                self.stage.guard(self.rules.guard.max(n) as f32 / 14.0);
                self.stage.over_hero(format!("+{n} guard"), paint::CYAN);
                0.3
            }
            Happening::FoeGuards { foe, amount } => {
                self.line = format!("{} hides behind {amount} guard.", name(self, foe));
                self.stage.over_foe(foe, format!("+{amount} guard"), paint::BLUE);
                self.stage.foe_guards(foe, amount as f32 / 12.0)
            }
            Happening::FoeRests { foe } => {
                self.line = format!("{} catches its breath.", name(self, foe));
                self.stage.over_foe(foe, "z z", paint::SOFT);
                self.stage.foe_rests(foe)
            }
            Happening::FoeWindsUp { foe } => {
                self.line = format!("{} winds up. That will hurt.", name(self, foe));
                self.stage.foe_winds_up(foe)
            }
            Happening::Pinned { foe } | Happening::Rewritten { foe } => {
                let text = if matches!(happening, Happening::Pinned { .. }) { "pinned" } else { "rewritten" };
                let how = self.how.unwrap_or(How::Throw((167, 107, 219)));
                let left = left(self, foe);
                self.stage.attack(foe, how, Blow { text: text.into(), color: paint::PURPLE, left, weight: 0.1, stopped: false })
            }
            Happening::Flipped { foe } => {
                self.line = format!("{} turns a page. It wants something else now.", name(self, foe));
                self.stage.over_foe(foe, "flip", paint::CYAN);
                0.25
            }
            Happening::Taught(amount) => {
                self.line = format!("Your blade has learned something: every swing guards {amount}.");
                self.stage.over_hero("learned", paint::GOLD);
                0.3
            }
            Happening::Breath(amount) => {
                self.line = format!("{amount} more energy.");
                self.stage.over_hero(format!("+{amount}"), paint::GOLD);
                0.25
            }
            Happening::Waits { foe } => {
                self.stage.over_foe(foe, "waits", paint::PURPLE);
                0.12
            }
            Happening::Packed(what) => {
                self.line = format!("`combo()` is now {what}.");
                self.stage.over_hero("packed", paint::PURPLE);
                0.3
            }
            Happening::PlanB(n) => {
                self.line = format!("If a hit gets through, it does {n} less. Now you have a plan B.");
                self.stage.over_hero("plan B", paint::CYAN);
                0.3
            }
            Happening::Saved(n) => {
                self.line = format!("You step back. {n} energy waits for your next turn.");
                self.stage.over_hero(format!("+{n} next turn"), paint::GOLD);
                0.4
            }
            Happening::TornDown { foe } => {
                self.line = format!("Err: {} had its guard up. It hasn't any more.", name(self, foe));
                let left = left(self, foe);
                self.stage.attack(foe, self.how.unwrap_or(How::Under), Blow { text: "guard gone".into(), color: paint::BLUE, left, weight: 0.2, stopped: true })
            }
            Happening::Passed { foe, damage } => {
                self.line = format!("Not now. {damage} damage will land at the end of your next turn.");
                self.stage.over_hero("later", paint::PURPLE);
                self.stage.over_foe(foe, "?", paint::PURPLE);
                0.5
            }
            Happening::Late { foe, damage, blocked } => {
                self.shown_hp = (self.shown_hp - damage).max(0);
                self.line = match blocked {
                    0 => format!("The hit from last turn lands now: {damage}."),
                    b => format!("The hit from last turn lands now: {damage}. {b} of it was stopped."),
                };
                let (text, color) = if damage > 0 { (format!("-{damage}"), paint::RED) } else { ("blocked".into(), paint::CYAN) };
                let left = self.shown_hp as f32 / self.rules.max_hp as f32;
                self.stage.foe_attacks(foe, Blow { text, color, left, weight: 0.5, stopped: damage == 0 })
            }
            Happening::Nothing { foe } => {
                self.line = format!("{} opens up, and there's nothing in it.", name(self, foe));
                self.stage.over_foe(foe, "None", paint::SOFT);
                0.6
            }
            Happening::Panics { foe } => {
                self.line = format!("{} panics! Finish it now, or it goes off.", name(self, foe));
                self.stage.over_foe(foe, "!!!", paint::RED);
                self.stage.foe_winds_up(foe)
            }
            Happening::Noted(n) => {
                self.line = format!("The note says: your next move does {n} more, each time.");
                self.stage.over_hero(format!("|n| n + {n}"), paint::PURPLE);
                0.3
            }
            Happening::Dripping(n) => {
                self.line = format!("Nothing happens. But when this turn ends, and twice more, it drips: {n}.");
                self.stage.over_hero("later", paint::PURPLE);
                0.4
            }
            Happening::Rises { foe, amount } => {
                self.shown[foe] += amount;
                self.line = format!("Nobody has hit {}, so it rises. {amount} health back.", name(self, foe));
                self.stage.over_foe(foe, format!("+{amount}"), paint::GREEN);
                self.stage.foes[foe].health = left(self, foe);
                0.5
            }
            Happening::Promised(n) => {
                self.line = format!("You promise it. Your next turn begins with {n} guard.");
                self.stage.over_hero("promised", paint::CYAN);
                0.35
            }
            Happening::StandsBy(n) => {
                self.line = format!("Somebody waits behind the curtain. If you have no guard when your turn ends, you get {n}.");
                self.stage.over_hero("just in case", paint::CYAN);
                0.35
            }
            Happening::StandsIn(n) => {
                self.line = format!("You had no guard, so somebody stands in for you: {n}.");
                self.stage.guard(n as f32 / 14.0);
                self.stage.over_hero(format!("+{n} guard"), paint::CYAN);
                0.45
            }
            Happening::Counts(n) => {
                self.line = if n == 1 { "One more, and it goes off.".into() } else { format!("It counts: {n} more.") };
                self.stage.over_hero(format!("{n}..."), paint::GOLD);
                0.35
            }
            Happening::Bows { foe } => {
                self.line = format!("{} takes a bow, and your hit goes over its head.", name(self, foe));
                let how = self.how.unwrap_or_else(|| self.stage.next_swing());
                let left = left(self, foe);
                self.stage.attack(foe, how, Blow { text: "missed".into(), color: paint::SOFT, left, weight: 0.0, stopped: true })
            }
            Happening::Boos { foe } => {
                self.line = format!("\"BOO! We've seen that one!\" {} hits harder now.", name(self, foe));
                self.stage.over_foe(foe, "BOO!", paint::RED);
                0.45
            }
            Happening::Trips { foe, amount } => {
                self.line = format!("{} opens under you. {amount} energy less next turn.", name(self, foe));
                self.stage.over_hero(format!("-{amount} energy"), paint::RED);
                0.45
            }
            Happening::Tagged { foe, amount } => {
                self.line = format!("{} has a tag now. As long as it's there, it loses {amount} every turn.", name(self, foe));
                let how = self.how.unwrap_or(How::Throw((226, 196, 122)));
                let left = left(self, foe);
                self.stage.attack(foe, how, Blow { text: "tagged".into(), color: paint::GOLD, left, weight: 0.1, stopped: false })
            }
            Happening::Due { foe, damage } => {
                self.line = format!("{} has until the end of your next turn. Then it's {damage} damage.", name(self, foe));
                self.stage.over_foe(foe, "deadline", paint::PURPLE);
                0.45
            }
            Happening::Unsaid(n) => {
                self.line = if n == 1 { "No need to say everything. Your next move this turn costs 1 less.".into() } else { format!("No need to say everything. Your next {n} moves this turn cost 1 less each.") };
                self.stage.over_hero("...", paint::GOLD);
                0.3
            }
            Happening::Pocket(0) => {
                self.line = "Whatever your guard stops this turn goes into your pocket.".into();
                self.stage.over_hero("pocket open", paint::PURPLE);
                0.3
            }
            Happening::Pocket(n) => {
                self.line = format!("Look what's in your pocket: your next move does {n} more.");
                self.stage.over_hero(format!("next +{n}"), paint::PURPLE);
                0.4
            }
            Happening::Always(n) => {
                self.line = format!("From now on, every turn of yours begins with {n} guard.");
                self.stage.over_hero("forever", paint::CYAN);
                0.35
            }
            Happening::Slips { foe } => {
                self.line = format!("Your hit slides off {}. The next one won't.", name(self, foe));
                let how = self.how.unwrap_or_else(|| self.stage.next_swing());
                let left = left(self, foe);
                self.stage.attack(foe, how, Blow { text: "slips off".into(), color: paint::SOFT, left, weight: 0.0, stopped: true })
            }
            Happening::Leaves { foe } => {
                self.line = format!("\"My train!\" {} is off, and takes its shards along.", name(self, foe));
                self.stage.over_foe(foe, "bye!", paint::GOLD);
                self.stage.foe_leaves(foe)
            }
            Happening::Boxed(n) => {
                self.line = format!("{n} damage, all packed up. The longer you leave it shut, the heavier it gets.");
                self.stage.over_hero("boxed", paint::GOLD);
                0.35
            }
            Happening::LastWord(n) => {
                self.line = format!("{n} damage for every monster, as soon as they've had their turn.");
                self.stage.over_hero("farewell", paint::PURPLE);
                0.35
            }
            Happening::Heals(n) => {
                self.shown_hp = (self.shown_hp + n).min(self.rules.max_hp);
                self.stage.over_hero(format!("+{n} health"), paint::GREEN);
                0.35
            }
            Happening::Helper(n) => {
                self.line = format!("Somebody's on the way: {n} damage for the weakest monster, once they've had their turn.");
                self.stage.over_hero("helper", paint::GREEN);
                0.35
            }
            Happening::Locked => {
                self.line = "Click. The first hit this turn stays outside.".into();
                self.stage.over_hero("locked", paint::GOLD);
                0.4
            }
            Happening::LockedOut { foe } => {
                self.line = format!("{} rattles at the door. It's locked. Nothing happens to you.", name(self, foe));
                let left = self.shown_hp as f32 / self.rules.max_hp as f32;
                self.stage.foe_attacks(foe, Blow { text: "locked".into(), color: paint::GOLD, left, weight: 0.4, stopped: true })
            }
            Happening::Fetched { foe } => {
                self.line = format!("{} looks around. Where's its guard?", name(self, foe));
                self.stage.over_foe(foe, "no guard", paint::CYAN);
                0.35
            }
            Happening::Pricks { foe, damage, blocked } => {
                self.shown_hp = (self.shown_hp - damage).max(1);
                self.line = match (damage, blocked) {
                    (0, _) => "Pins! Your guard took them.".into(),
                    (d, 0) => format!("Ouch! {d} damage for you. It's full of pins."),
                    (d, b) => format!("Ouch! {d} damage for you, and your guard took {b}."),
                };
                self.stage.over_hero(if damage > 0 { format!("-{damage}") } else { "blocked".into() }, if damage > 0 { paint::RED } else { paint::CYAN });
                self.stage.over_foe(foe, "ouch!", paint::EMBER);
                0.3
            }
            Happening::Unwinds { foe, damage } => {
                self.shown[foe] = (self.shown[foe] - damage).max(0);
                self.stage.foes[foe].shown = left(self, foe);
                self.line = format!("{} unwinds a little: {damage} health less.", name(self, foe));
                self.stage.over_foe(foe, format!("-{damage}"), paint::EMBER);
                0.35
            }
            Happening::Pops { foe, damage, blocked } => {
                self.shown_hp = (self.shown_hp - damage).max(1);
                self.line = match (damage, blocked) {
                    (0, _) => "BANG! Paper snow everywhere. Your guard took it.".into(),
                    (d, 0) => format!("BANG! That was the third hit. {d} damage for you, and a lot of paper snow."),
                    (d, b) => format!("BANG! {d} damage for you, and your guard took {b}."),
                };
                let (text, color) = if damage > 0 { (format!("-{damage}"), paint::RED) } else { ("blocked".into(), paint::CYAN) };
                let left = self.shown_hp as f32 / self.rules.max_hp as f32;
                self.stage.foe_attacks(foe, Blow { text, color, left, weight: 0.6, stopped: damage == 0 })
            }
            Happening::Feels { foe, damage } => {
                self.shown[foe] = (self.shown[foe] - damage).max(0);
                self.stage.foes[foe].shown = left(self, foe);
                self.line = "They hang on one string: the other one felt that too.".into();
                self.stage.over_foe(foe, format!("-{damage}"), paint::EMBER);
                0.3
            }
            Happening::Ticket(n) => {
                self.line = format!("You buy a ticket. Nothing happens yet, but your next turn has {n} more energy.");
                self.stage.over_hero(format!("+{n} next turn"), paint::GOLD);
                0.4
            }
            Happening::Rerun => {
                self.line = "Once more, please. What works once a turn works once more now.".into();
                self.stage.over_hero("rerun", paint::GOLD);
                0.35
            }
            Happening::Red { foe } => {
                self.line = format!("Red! Nothing gets through to {}. In the next turn it's green.", name(self, foe));
                let how = self.how.unwrap_or_else(|| self.stage.next_swing());
                let left = left(self, foe);
                self.stage.attack(foe, how, Blow { text: "red!".into(), color: paint::RED, left, weight: 0.0, stopped: true })
            }
            Happening::Wakes { foe } => {
                self.line = format!("{} opens one eye. Now it's awake.", name(self, foe));
                self.stage.over_foe(foe, "huh?", paint::GOLD);
                0.4
            }
            Happening::TooLate { foe } => {
                self.line = format!("Too late for {}. It gives up.", name(self, foe));
                self.stage.over_foe(foe, "too late", paint::GOLD);
                self.shown[foe] = 0;
                0.3
            }
            Happening::TurnsOver { foe, now } => {
                self.shown[foe] = now;
                self.line = format!("{} flips, and has {now} health now.", name(self, foe));
                self.stage.over_foe(foe, format!("{now}"), paint::GOLD);
                self.stage.foes[foe].health = left(self, foe);
                0.6
            }
            Happening::NewTurn => {
                for (i, foe) in self.rules.foes.iter().enumerate().filter(|(_, f)| f.traits.signals) {
                    self.stage.foes[i].sprite = if self.rules.is_red(i) { foe.sprite.into() } else { format!("{}-green", foe.sprite) };
                }
                0.0
            }
            Happening::Won => {
                self.stage.shards(self.rules.shards);
                self.stage.cheer();
                0.7
            }
            Happening::Lost => {
                self.stage.go_down();
                1.0
            }
        }
    }

    /// Between turns, the shimmer of every guard is as strong as the rules say.
    fn show_guards(&mut self) {
        self.stage.guard(self.rules.guard as f32 / 14.0);
        for (i, foe) in self.rules.foes.iter().enumerate().take(self.stage.foes.len()) {
            self.stage.foe_guards(i, foe.guard as f32 / 12.0);
        }
    }

    fn collect(&mut self, game: &mut Game) {
        game.save.hp = self.rules.hp;
        game.save.shards += self.rules.shards;
        game.save.scraps_won += 1;
        let mut prize = vec![format!("◆ {} shard{}", self.rules.shards, if self.rules.shards == 1 { "" } else { "s" })];
        let mut healed = 0;
        if game.rng.chance(30) {
            healed += 5;
            prize.push("something that was probably a sausage".into());
        }
        if healed > 0 {
            game.heal(healed);
            prize.push(format!("{healed} health back"));
        }
        if self.rules.shards == 0 {
            prize[0] = "a feather and no shards".into();
        }
        self.prize = prize.join(", ");
        game.sound.play(Noise::Shard);
        game.store();
    }
}

impl Screen for Scrap {
    fn air(&self, game: &Game) -> Option<Air> {
        let heat = match self.phase {
            Phase::Hello | Phase::Won | Phase::Lost => 0.0,
            // Your turn: take all the time you want.
            Phase::Choose | Phase::Asking(_) => 0.45,
            Phase::Showing => 0.8,
        };
        Some(Air { tune: Tune::Fight(game.floor().number as u32), heat, far: self.stage.dread() })
    }

    fn veil(&self) -> Veil {
        Veil::Circle
    }

    fn has_a_mark(&self) -> bool {
        matches!(self.phase, Phase::Choose | Phase::Asking(_))
    }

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
                    return Go::Swap(Box::new(Night::default()));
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
                            return Go::Swap(Box::new(Night::default()));
                        } else {
                            game.save.hp = self.rules.hp;
                            game.tell("You run, and they get one last move.");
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
        self.stage.tick(dt);
        self.stage.sing(&mut game.sound);
        if !matches!(self.phase, Phase::Showing) {
            return Go::Stay;
        }
        self.wait -= dt;
        if self.wait > 0.0 {
            return Go::Stay;
        }
        match self.queue.pop_front() {
            Some(happening) => {
                self.over = match happening {
                    Happening::Won => Some(true),
                    Happening::Lost => Some(false),
                    _ => None,
                };
                self.wait = self.show(happening, game);
            }
            None if self.over == Some(true) => {
                self.collect(game);
                self.phase = Phase::Won;
            }
            None if self.over == Some(false) => self.phase = Phase::Lost,
            None => {
                self.aim();
                self.show_guards();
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
        let stage = Rect::new(area.x, area.y, area.width, area.height - self.low - 1);
        self.stage.draw(&game.sprites, buf, stage, 3);
        for (i, foe) in self.rules.foes.iter().enumerate().take(self.stage.foes.len()) {
            self.draw_foe(buf, self.stage.foe_slot(i, stage), i, foe);
        }
        self.draw_hero(buf, self.stage.hero_slot(stage));
        let panel = Rect::new(area.x, stage.bottom(), area.width, self.low);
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
                let numbers = paint::numbers(q.options.len());
                paint::keys(buf, footer, &[if q.picked.is_some() { ("Enter", "go on") } else { (&numbers, "answer") }]);
            }
            Phase::Showing => paint::keys(buf, footer, &[]),
            Phase::Hello => {
                let inner = paint::popup(buf, area, 62, 14, "Your first scrap", paint::GOLD);
                let text = "No code this time. This is a quick fight, with the moves you've learned.\n\nAbove its head you see what it will do «next». You go first, and you have «3 energy». Each move says what it does right now, with the numbers filled in.\n\nWhen your energy is gone, or you press `Space`, it does what it said. Then it's your turn again.\n\nEvery idea you learn down here becomes one more move.";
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
                paint::keys(buf, footer, &[("Enter", "go on")]);
            }
        }
    }
}

/// A tall foe in a small window reaches up to here, and nobody can read letters on a face.
fn on_a_plate(buf: &mut Buffer, area: Rect, line: Line<'static>) {
    paint::center(buf, area, line.style(ratatui::style::Style::new().bg(paint::NIGHT)));
}

impl Scrap {
    /// What's above the head of a foe: its name, its health, and what it's up to.
    fn draw_foe(&self, buf: &mut Buffer, area: Rect, i: usize, foe: &Foe) {
        if self.stage.is_dead(i) {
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
        paint::bar(buf, bar, self.stage.foes[i].shown, paint::EMBER);
        buf.set_string(bar.right() + 1, bar.y, format!("{}", self.shown[i]), bold(paint::TEXT));
        let mut plan = self.plan_text(foe, area.width < 24);
        plan.spans.insert(0, " ".into());
        plan.spans.push(" ".into());
        on_a_plate(buf, Rect::new(area.x, area.y + 2, area.width, 1), plan);
        let mut notes = Vec::new();
        if foe.tagged > 0 {
            notes.push(Span::styled(format!(" tag {} ", foe.tagged), bold(paint::GOLD)));
        }
        if let Some((turns, damage)) = foe.due {
            notes.push(Span::styled(format!(" out {damage} {} ", if turns == 1 { "now" } else { "soon" }), bold(paint::PURPLE)));
        }
        if foe.traits.leaves > 0 {
            let more = (foe.traits.leaves + 1).saturating_sub(self.rules.turn);
            notes.push(Span::styled(format!(" stays {more} turn{} ", if more == 1 { "" } else { "s" }), bold(paint::EMBER)));
        }
        if foe.traits.pops > 0 {
            let text = if foe.wrapped == 1 { " next hit: BANG ".into() } else { format!(" BANG in {} hits ", foe.wrapped) };
            notes.push(Span::styled(text, bold(paint::EMBER)));
        }
        if foe.traits.pricks > 0 {
            notes.push(Span::styled(format!(" pricks {} ", foe.traits.pricks), bold(paint::EMBER)));
        }
        if foe.traits.unwinds > 0 {
            notes.push(Span::styled(format!(" unwinds {} ", foe.traits.unwinds), bold(paint::EMBER)));
        }
        if foe.traits.signals {
            let red = self.rules.is_red(i);
            notes.push(Span::styled(if red { " red: nothing gets through " } else { " green: twice as hard " }, bold(if red { paint::RED } else { paint::GREEN })));
        }
        if foe.asleep > 0 {
            notes.push(Span::styled(format!(" asleep for {} more turn{} ", foe.asleep, if foe.asleep == 1 { "" } else { "s" }), bold(paint::SOFT)));
        }
        if foe.traits.turns_over {
            let more = 3 - (self.rules.turn - 1) % 3;
            notes.push(Span::styled(if more == 1 { " flips after this turn ".into() } else { format!(" flips in {more} turns ") }, bold(paint::EMBER)));
        }
        if !notes.is_empty() {
            on_a_plate(buf, Rect::new(area.x, area.y + 3, area.width, 1), Line::from(notes));
        }
    }

    fn plan_text(&self, foe: &Foe, short: bool) -> Line<'static> {
        let hidden = foe.traits.hidden && foe.pinned == 0;
        let mut spans = if short { Vec::new() } else { vec![Span::styled("next: ", fg(paint::FAINT))] };
        spans.push(if hidden {
            Span::styled("? ? ?", bold(paint::PURPLE))
        } else {
            match foe.plan {
                Plan::Hit(n) if foe.bursting => Span::styled(format!("goes off for {n}!"), bold(paint::RED)),
                Plan::Hit(n) if foe.traits.maybe => Span::styled(format!("maybe hits for {n}"), bold(paint::RED)),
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

    /// The same for you: health, energy, guard, and whether the next rune sparks.
    fn draw_hero(&self, buf: &mut Buffer, area: Rect) {
        let left = area.x + 1;
        let hp = self.shown_hp;
        let line = Line::from(vec![
            Span::styled("♥ ", bold(paint::RED)),
            Span::styled(format!("{hp}"), bold(paint::TEXT)),
            Span::styled(format!(" of {}", self.rules.max_hp), fg(paint::SOFT)),
        ]);
        buf.set_line(left, area.y, &line, area.width - 1);
        paint::bar(buf, Rect::new(left + 11, area.y, area.width.saturating_sub(13).min(16), 1), self.stage.hero_health(), paint::RED);
        let energy = "●".repeat(self.rules.energy.max(0) as usize) + &"○".repeat((scrap::ENERGY - self.rules.energy).max(0) as usize);
        let guard = if self.rules.guard > 0 { bold(paint::CYAN) } else { fg(paint::FAINT) };
        let line = Line::from(vec![
            Span::styled("energy ", fg(paint::SOFT)),
            Span::styled(energy, bold(paint::GOLD)),
            Span::styled(format!("  guard {}", self.rules.guard), guard),
        ]);
        buf.set_line(left, area.y + 1, &line, area.width - 1);
        let ready = self.sparks >= SPARKS;
        let more = self.rules.plan_b > 0 || self.rules.owed > 0 || self.rules.note > 0 || self.rules.drip.0 > 0 || self.rules.promised > 0 || self.rules.stand_in > 0 || self.rules.unsaid > 0 || self.rules.pocket.is_some() || self.rules.always > 0 || self.rules.parcel.is_some() || self.rules.last_word > 0 || !self.rules.helpers.is_empty() || self.rules.locked;
        let mut spans = if more {
            // There's little room, so the sparks have to do without words.
            let sparks = "✦".repeat(self.sparks.min(SPARKS)) + &"✧".repeat(SPARKS.saturating_sub(self.sparks));
            vec![Span::styled(sparks, bold(if ready { paint::CYAN } else { paint::FAINT }))]
        } else if ready {
            vec![Span::styled("✦✦ Your next move sparks!", bold(paint::CYAN))]
        } else {
            let sparks = "✦".repeat(self.sparks) + &"✧".repeat(SPARKS - self.sparks);
            vec![Span::styled("spark  ", fg(paint::SOFT)), Span::styled(sparks, bold(paint::FAINT))]
        };
        if self.rules.plan_b > 0 {
            spans.push(Span::styled(format!("  plan B {}", self.rules.plan_b), bold(paint::CYAN)));
        }
        if self.rules.note > 0 {
            spans.push(Span::styled(format!("  next +{}", self.rules.note), bold(paint::PURPLE)));
        }
        if self.rules.unsaid > 0 {
            spans.push(Span::styled("  1 cheaper", bold(paint::GOLD)));
        }
        if self.rules.pocket.is_some() {
            spans.push(Span::styled("  pocket", bold(paint::PURPLE)));
        }
        if self.rules.always > 0 {
            spans.push(Span::styled(format!("  forever {}", self.rules.always), bold(paint::CYAN)));
        }
        if let Some(n) = self.rules.parcel {
            spans.push(Span::styled(format!("  box {n}"), bold(paint::GOLD)));
        }
        if !self.rules.helpers.is_empty() {
            spans.push(Span::styled(format!("  helpers {}", self.rules.helpers.iter().sum::<i32>()), bold(paint::GREEN)));
        }
        if self.rules.locked {
            spans.push(Span::styled("  locked", bold(paint::GOLD)));
        }
        if self.rules.last_word > 0 {
            spans.push(Span::styled(format!("  farewell {}", self.rules.last_word), bold(paint::PURPLE)));
        }
        if self.rules.stand_in > 0 {
            spans.push(Span::styled(format!("  stand-in {}", self.rules.stand_in), bold(paint::CYAN)));
        }
        if self.rules.promised > 0 {
            spans.push(Span::styled(format!("  promised {}", self.rules.promised), bold(paint::CYAN)));
        }
        if self.rules.drip.0 > 0 {
            spans.push(Span::styled(format!("  drips {}x{}", self.rules.drip.0, self.rules.drip.1), bold(paint::PURPLE)));
        }
        if self.rules.owed > 0 {
            spans.push(Span::styled(format!("  later {}", self.rules.owed), bold(paint::RED)));
        }
        buf.set_line(left, area.y + 2, &Line::from(spans), area.width - 1);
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
            // A long word starts a bit earlier, so that the names stay under each other.
            let early = key.chars().count().saturating_sub(6);
            spans.push(Span::raw(" ".repeat(7usize.saturating_sub(used + early))));
            spans.push(Span::styled(format!("{key:6} "), tone(paint::PURPLE)));
            spans.push(Span::styled(format!("{title:10}"), tone(paint::TEXT)));
            buf.set_line(area.x, y, &Line::from(spans), area.width);
            let words = Line::from(paint::marked(&what, fg(if ready { paint::SOFT } else { paint::FAINT })));
            buf.set_line(area.x + 24, y, &words, area.width - 24);
        }
    }
}

/// "panic: called `Option::unwrap()` on..." is what the program says. Here it's an answer to pick.
fn crash_in_words(prints: &str) -> String {
    let lines: Vec<&str> = prints.lines().map(|l| if l.starts_with("panic: ") { "it panics" } else { l }).collect();
    lines.join("  ")
}

fn draw_question(buf: &mut Buffer, area: Rect, q: &Question) {
    let code = paint::code(q.call.code.trim_matches('\n'));
    let why = q.picked.map(|p| {
        let right = q.options[p].1;
        let start = if right { "⟨Yes! Your move is twice as strong.⟩" } else { "⟦Not quite. Your move still works, just not stronger.⟧" };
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
