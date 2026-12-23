//! Scraps: the short fights with the small monsters that walk around.
//!
//! No typing here, only choices. What you learned from a lesson becomes a move, and each move
//! works the way the idea works in Rust: `let` pins a plan so it can't change, `mut` changes a
//! number, `fn` packs moves you've made into one, `for` hits harder each time around.
//!
//! This file holds only the rules and no drawing. Every move gives back a list of what happened,
//! and the screen plays that list. That is also why the tests can play thousands of fights.

use crate::rng::Rng;
use serde::{Deserialize, Serialize};

/// What a monster will do at the end of your turn. You can see it coming.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plan {
    Hit(i32),
    Guard(i32),
    /// Winds up. The next plan is a very hard hit.
    WindUp,
    Rest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Traits {
    /// You can't see what it plans.
    pub hidden: bool,
    /// Hits harder every turn.
    pub grows: i32,
    /// Falls apart into two when it's half dead.
    pub splits: bool,
}

#[derive(Debug, Clone)]
pub struct Foe {
    pub name: &'static str,
    pub sprite: &'static str,
    pub hp: i32,
    pub max: i32,
    pub guard: i32,
    pub plan: Plan,
    pub traits: Traits,
    /// Turns that `let` still pins the plan.
    pub pinned: u8,
    plans: &'static [Plan],
    step: usize,
    grown: i32,
}

/// The kinds of small monsters, and how many of them come at once.
struct Kind {
    id: &'static str,
    name: &'static str,
    count: usize,
    hp: i32,
    plans: &'static [Plan],
    traits: Traits,
    shards: usize,
    hello: &'static str,
}

const PLAIN: Traits = Traits { hidden: false, grows: 0, splits: false };

const KINDS: &[Kind] = &[
    Kind {
        id: "rat",
        name: "Cellar Rat",
        count: 1,
        hp: 22,
        plans: &[Plan::Hit(8), Plan::Hit(6), Plan::Rest],
        traits: PLAIN,
        shards: 1,
        hello: "It has eaten better adventurers than you. Well, their sandwiches.",
    },
    Kind {
        id: "bat",
        name: "Bat",
        count: 2,
        hp: 12,
        plans: &[Plan::Hit(5), Plan::Rest, Plan::Hit(6)],
        traits: PLAIN,
        shards: 1,
        hello: "They finish each other's",
    },
    Kind {
        id: "beetle",
        name: "Shut Beetle",
        count: 1,
        hp: 24,
        plans: &[Plan::Guard(12), Plan::Hit(12), Plan::Rest],
        traits: PLAIN,
        shards: 1,
        hello: "Opens at ten. Closes at ten.",
    },
    Kind {
        id: "shade",
        name: "Shade",
        count: 1,
        hp: 25,
        plans: &[Plan::Hit(12), Plan::Rest, Plan::Hit(9), Plan::Rest, Plan::Rest],
        traits: Traits { hidden: true, ..PLAIN },
        shards: 2,
        hello: "You can't tell what it's up to. Neither can it.",
    },
    Kind {
        id: "leech",
        name: "Leech",
        count: 1,
        hp: 28,
        plans: &[Plan::Hit(4)],
        traits: Traits { grows: 3, ..PLAIN },
        shards: 2,
        hello: "It starts small. It has read a book about habits.",
    },
    Kind {
        id: "slime",
        name: "Slime",
        count: 1,
        hp: 26,
        plans: &[Plan::Hit(5), Plan::Hit(6), Plan::Guard(8)],
        traits: Traits { splits: true, ..PLAIN },
        shards: 2,
        hello: "It's of two minds about you.",
    },
];

/// Which small monsters live on a floor.
pub fn mobs(floor: usize) -> &'static [&'static str] {
    match floor {
        1 => &["rat", "bat", "beetle", "shade", "leech"],
        _ => &["bat", "beetle", "shade", "leech", "slime"],
    }
}

fn kind(id: &str) -> &'static Kind {
    KINDS.iter().find(|k| k.id == id).unwrap_or(&KINDS[0])
}

pub fn hello(id: &str) -> &'static str {
    kind(id).hello
}

pub fn sprite_and_name(id: &str) -> (&'static str, &'static str) {
    (kind(id).id, kind(id).name)
}

/// A move you can make.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Move {
    Blade,
    Guard,
    /// A move from a lesson. The text is the lesson's id.
    Rune(String),
    /// Two moves packed into one by `fn`.
    Combo,
}

/// How a rune looks and reads on the screen.
pub struct RuneText {
    pub key: &'static str,
    pub title: &'static str,
    pub what: &'static str,
    pub honed: &'static str,
}

pub fn rune_text(id: &str) -> RuneText {
    let (key, title, what, honed) = match id {
        "let" => ("let", "Pin", "Its plan is in ink: next turn it does exactly the same again.", "Pins for two turns instead of one."),
        "mut" => ("mut", "Rewrite", "Rub out its number and write half of it.", "Writes a quarter instead of half."),
        "as" => ("as", "Pour", "Pour your guard over it: all your guard becomes damage.", "Adds 5 damage."),
        "fn" => ("fn", "Pack", "Pack the last two moves you made into `combo()`. It costs 1 and works once a turn.", "`combo()` costs nothing."),
        "if" => ("if", "Fork", "If it hits this turn, guard 9. If not, hit it for 9. Works in the dark. Once a turn.", "13 instead of 9."),
        "for" => ("for", "Whirl", "Uses all your energy. Hits once for each, 3 harder every time: 3, 6, 9...", "4 harder every time."),
        _ => ("?", "Unknown", "", ""),
    };
    RuneText { key, title, what, honed }
}

/// Things that help you for good. You find them on treasures.
pub struct Relic {
    pub id: &'static str,
    pub name: &'static str,
    pub what: &'static str,
}

pub const RELICS: &[Relic] = &[
    Relic { id: "lamp", name: "Second Lamp", what: "You see hidden plans." },
    Relic { id: "duck", name: "Rubber Duck", what: "In a quick call, one wrong answer goes away. You explained it to the duck." },
    Relic { id: "bracket", name: "Iron Bracket", what: "You start every scrap with 6 guard." },
    Relic { id: "cache", name: "Warm Cache", what: "Your first rune in every scrap is free." },
    Relic { id: "stone", name: "Whetstone", what: "Your blade does 1 more damage." },
    Relic { id: "bread", name: "Stale Bread", what: "You get 4 health back after every scrap." },
    Relic { id: "fuse", name: "Long Fuse", what: "You have 1 more energy in the first turn." },
    Relic { id: "thorns", name: "Thorn Collar", what: "Whoever hits you takes 2 damage." },
];

pub fn relic(id: &str) -> &'static Relic {
    RELICS.iter().find(|r| r.id == id).unwrap_or(&RELICS[0])
}

/// What happened. The screen turns these into movement and numbers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Happening {
    HitFoe { foe: usize, damage: i32, blocked: i32 },
    FoeDied { foe: usize },
    Split { foe: usize },
    HitHero { foe: usize, damage: i32, blocked: i32 },
    HeroGuards(i32),
    FoeGuards { foe: usize, amount: i32 },
    FoeRests { foe: usize },
    FoeWindsUp { foe: usize },
    Pinned { foe: usize },
    Rewritten { foe: usize },
    Packed(String),
    NewTurn,
    Won,
    Lost,
}

#[derive(Debug, Clone)]
pub struct Scrap {
    pub foes: Vec<Foe>,
    pub hp: i32,
    pub max_hp: i32,
    pub guard: i32,
    pub energy: i32,
    pub turn: usize,
    /// Damage of each swing, made in the forge. Starts over when it runs out.
    pub blade: Vec<i32>,
    pub swings: usize,
    /// (lesson id, honed)
    pub runes: Vec<(String, bool)>,
    pub relics: Vec<String>,
    /// The two moves inside `combo()`.
    pub combo: Option<[Move; 2]>,
    history: Vec<Move>,
    used_this_turn: Vec<Move>,
    free_rune_used: bool,
    /// What the move being made right now has cost. `for` goes around once for each.
    paid: i32,
    pub shards: usize,
}

pub const ENERGY: i32 = 3;

impl Scrap {
    pub fn new(id: &str, floor: usize, rng: &mut Rng) -> Self {
        let kind = kind(id);
        let foes = (0..kind.count)
            .map(|_| {
                let hp = kind.hp + rng.range(-1, 2) + (floor as i32 - 1) * 4;
                let step = rng.below(kind.plans.len());
                Foe {
                    name: kind.name,
                    sprite: kind.id,
                    hp,
                    max: hp,
                    guard: 0,
                    plan: kind.plans[step],
                    traits: kind.traits,
                    pinned: 0,
                    plans: kind.plans,
                    step,
                    grown: 0,
                }
            })
            .collect();
        Self {
            foes,
            hp: 30,
            max_hp: 30,
            guard: 0,
            energy: ENERGY,
            turn: 1,
            blade: vec![4],
            swings: 0,
            runes: Vec::new(),
            relics: Vec::new(),
            combo: None,
            history: Vec::new(),
            used_this_turn: Vec::new(),
            free_rune_used: false,
            paid: 0,
            shards: kind.shards,
        }
    }

    /// Puts in who you are: health, blade, runes and relics.
    pub fn with_hero(mut self, hp: i32, max_hp: i32, blade: &[i32], runes: &[(String, bool)], relics: &[String]) -> Self {
        self.hp = hp;
        self.max_hp = max_hp;
        self.blade = blade.to_vec();
        self.runes = runes.to_vec();
        self.relics = relics.to_vec();
        if self.has("bracket") {
            self.guard = 6;
        }
        if self.has("fuse") {
            self.energy += 1;
        }
        self
    }

    pub fn has(&self, relic: &str) -> bool {
        self.relics.iter().any(|r| r == relic)
    }

    fn honed(&self, rune: &str) -> bool {
        self.runes.iter().any(|(id, honed)| id == rune && *honed)
    }

    /// All moves you know, in the order of their keys.
    pub fn moves(&self) -> Vec<Move> {
        let mut out = vec![Move::Blade, Move::Guard];
        out.extend(self.runes.iter().map(|(id, _)| Move::Rune(id.clone())));
        if self.combo.is_some() {
            out.push(Move::Combo);
        }
        out
    }

    pub fn cost(&self, m: &Move) -> i32 {
        let cost = match m {
            Move::Blade | Move::Guard => 1,
            Move::Combo => !self.honed("fn") as i32,
            Move::Rune(id) if id == "for" => self.energy.max(1),
            Move::Rune(_) => 1,
        };
        if matches!(m, Move::Rune(_)) && self.has("cache") && !self.free_rune_used { 0 } else { cost }
    }

    /// Why a move can't be made right now, or `None` if it can.
    pub fn problem_with(&self, m: &Move, foe: usize) -> Option<&'static str> {
        if self.cost(m) > self.energy {
            return Some("You're out of breath for that. Space ends your turn.");
        }
        let once = matches!(m, Move::Combo) || *m == Move::Rune("if".into());
        if once && self.used_this_turn.contains(m) {
            return Some("That one works once a turn.");
        }
        match m {
            Move::Rune(id) if id == "as" && self.guard == 0 => Some("You have no guard to pour out."),
            Move::Rune(id) if id == "fn" && self.packable().is_none() => Some("Make two moves first. Then you can pack them."),
            Move::Rune(id) if id == "let" && self.foes[foe].pinned > 0 => Some("Its plan is already in ink."),
            Move::Rune(id) if id == "for" && self.energy == 0 => Some("You need some energy to whirl."),
            _ => None,
        }
    }

    fn packable(&self) -> Option<[Move; 2]> {
        match self.history.as_slice() {
            [.., a, b] => Some([a.clone(), b.clone()]),
            _ => None,
        }
    }

    pub fn next_swing(&self) -> i32 {
        self.blade[self.swings % self.blade.len()] + self.has("stone") as i32
    }

    /// What a move would do right now, with the numbers filled in.
    pub fn describe(&self, m: &Move, foe: usize) -> String {
        let foe = &self.foes[foe];
        let in_the_dark = foe.traits.hidden && !self.has("lamp") && foe.pinned == 0;
        match m {
            Move::Blade => format!("Hits for {}.", self.next_swing()),
            Move::Guard => "Stops 5 damage this turn.".into(),
            Move::Combo => match &self.combo {
                Some([a, b]) => format!("{} and {}, in one go.", name(a), name(b)),
                None => String::new(),
            },
            Move::Rune(id) => match id.as_str() {
                "let" if self.honed("let") => "In ink: for two more turns it does exactly the same.".into(),
                "let" => "In ink: next turn it does exactly the same again.".into(),
                "mut" => {
                    let part = if self.honed("mut") { 4 } else { 2 };
                    match foe.plan {
                        Plan::Hit(n) | Plan::Guard(n) if !in_the_dark => format!("Rewrites its number: {n} becomes {}.", n / part),
                        Plan::Rest if !in_the_dark => "Rewrites its number. Resting has no number.".into(),
                        _ => format!("Rewrites its number: only 1/{part} of it is left."),
                    }
                }
                "as" if self.guard == 0 => "Turns your guard into damage. You have none yet.".into(),
                "as" => format!("Turns your {} guard into {} damage.", self.guard, self.guard + self.honed("as") as i32 * 5),
                "fn" => match self.packable() {
                    Some([a, b]) => format!("Packs {} and {} into `combo()`.", name(&a), name(&b)),
                    None => "Packs your last two moves into one. Make two first.".into(),
                },
                "if" => {
                    let n = if self.honed("if") { 13 } else { 9 };
                    match foe.plan {
                        _ if in_the_dark => format!("If it hits, guard {n}. If not, {n} damage."),
                        Plan::Hit(_) => format!("It hits this turn, so: guard {n}."),
                        _ => format!("It doesn't hit this turn, so: {n} damage."),
                    }
                }
                "for" => {
                    let step = if self.honed("for") { 4 } else { 3 };
                    let hits: Vec<String> = (1..=self.energy.max(1)).map(|n| (n * step).to_string()).collect();
                    let times = if hits.len() == 1 { "once" } else { "for each energy" };
                    format!("Uses all energy, hits {times}: {}.", hits.join(", "))
                }
                _ => String::new(),
            },
        }
    }

    /// Makes a move. `strong` doubles what a rune does: you get that for a right answer in a call.
    pub fn play(&mut self, m: &Move, foe: usize, strong: bool) -> Vec<Happening> {
        let mut out = Vec::new();
        self.paid = if *m == Move::Rune("for".into()) { self.energy } else { self.cost(m) };
        self.energy -= self.cost(m);
        if matches!(m, Move::Rune(_)) {
            self.free_rune_used = true;
        }
        self.used_this_turn.push(m.clone());
        if let (Move::Combo, Some(pair)) = (m, self.combo.clone()) {
            for part in &pair {
                self.act(part, foe, strong, &mut out);
            }
        } else {
            self.act(m, foe, strong, &mut out);
            if *m != Move::Rune("fn".into()) {
                self.history.push(m.clone());
            }
        }
        if self.foes.iter().all(|f| f.hp <= 0) {
            out.push(Happening::Won);
        }
        out
    }

    fn act(&mut self, m: &Move, foe: usize, strong: bool, out: &mut Vec<Happening>) {
        let times = if strong { 2 } else { 1 };
        // The one you aimed at may be gone by now (inside a combo). Then take the next one.
        let foe = if self.foes[foe].hp > 0 { foe } else { self.foes.iter().position(|f| f.hp > 0).unwrap_or(foe) };
        match m {
            Move::Blade => {
                let damage = self.next_swing();
                self.swings += 1;
                self.hit(foe, damage, out);
            }
            Move::Guard => self.raise_guard(5, out),
            Move::Combo => {}
            Move::Rune(id) => match id.as_str() {
                "let" => {
                    self.foes[foe].pinned = (1 + self.honed("let") as u8) * times as u8;
                    out.push(Happening::Pinned { foe });
                }
                "mut" => {
                    let part = if self.honed("mut") { 4 } else { 2 } * if strong { 100 } else { 1 };
                    if let Plan::Hit(n) | Plan::Guard(n) = &mut self.foes[foe].plan {
                        *n /= part;
                    } else if self.foes[foe].plan == Plan::WindUp {
                        self.foes[foe].plan = Plan::Rest;
                    }
                    out.push(Happening::Rewritten { foe });
                }
                "as" => {
                    let damage = (self.guard + self.honed("as") as i32 * 5) * times;
                    self.guard = 0;
                    self.hit(foe, damage, out);
                }
                "fn" => {
                    if let Some(pair) = self.packable() {
                        out.push(Happening::Packed(format!("{} + {}", name(&pair[0]), name(&pair[1]))));
                        self.combo = Some(pair);
                    }
                    if strong {
                        self.energy += 1;
                    }
                }
                "if" => {
                    let amount = if self.honed("if") { 13 } else { 9 } * times;
                    if matches!(self.foes[foe].plan, Plan::Hit(_)) {
                        self.raise_guard(amount, out);
                    } else {
                        self.hit(foe, amount, out);
                    }
                }
                "for" => {
                    let around = self.paid;
                    let step = if self.honed("for") { 4 } else { 3 } * times;
                    let mut at = foe;
                    for n in 1..=around {
                        if self.foes[at].hp <= 0 {
                            match self.foes.iter().position(|f| f.hp > 0) {
                                Some(next) => at = next,
                                None => break,
                            }
                        }
                        self.hit(at, n * step, out);
                    }
                }
                _ => {}
            },
        }
    }

    fn raise_guard(&mut self, amount: i32, out: &mut Vec<Happening>) {
        self.guard += amount;
        out.push(Happening::HeroGuards(amount));
    }

    fn hit(&mut self, foe: usize, damage: i32, out: &mut Vec<Happening>) {
        let f = &mut self.foes[foe];
        if f.hp <= 0 {
            return;
        }
        let blocked = f.guard.min(damage);
        f.guard -= blocked;
        f.hp -= damage - blocked;
        out.push(Happening::HitFoe { foe, damage: damage - blocked, blocked });
        if f.hp <= 0 {
            out.push(Happening::FoeDied { foe });
        } else if f.traits.splits && f.hp * 2 <= f.max && self.foes.len() < 3 {
            let f = &mut self.foes[foe];
            f.traits.splits = false;
            f.max = f.hp;
            let twin = f.clone();
            self.foes.push(twin);
            out.push(Happening::Split { foe });
        }
    }

    /// Your turn is over: the monsters do what they planned, and make new plans.
    pub fn end_turn(&mut self) -> Vec<Happening> {
        let mut out = Vec::new();
        for i in 0..self.foes.len() {
            if self.foes[i].hp <= 0 {
                continue;
            }
            // Guard lasts until its own next turn.
            self.foes[i].guard = 0;
            match self.foes[i].plan {
                Plan::Hit(damage) => {
                    let blocked = self.guard.min(damage);
                    self.guard -= blocked;
                    self.hp -= damage - blocked;
                    out.push(Happening::HitHero { foe: i, damage: damage - blocked, blocked });
                    if self.has("thorns") && damage > blocked {
                        self.hit(i, 2, &mut out);
                    }
                }
                Plan::Guard(amount) => {
                    self.foes[i].guard = amount;
                    out.push(Happening::FoeGuards { foe: i, amount });
                }
                Plan::WindUp => out.push(Happening::FoeWindsUp { foe: i }),
                Plan::Rest => out.push(Happening::FoeRests { foe: i }),
            }
            if self.hp <= 0 {
                self.hp = 0;
                out.push(Happening::Lost);
                return out;
            }
        }
        if self.foes.iter().all(|f| f.hp <= 0) {
            out.push(Happening::Won);
            return out;
        }
        for foe in &mut self.foes {
            foe.next_plan();
        }
        self.turn += 1;
        self.guard = 0;
        self.energy = ENERGY;
        self.used_this_turn.clear();
        out.push(Happening::NewTurn);
        out
    }
}

pub fn name(m: &Move) -> String {
    match m {
        Move::Blade => "Blade".into(),
        Move::Guard => "Guard".into(),
        Move::Rune(id) => rune_text(id).title.into(),
        Move::Combo => "combo()".into(),
    }
}

impl Foe {
    fn next_plan(&mut self) {
        if self.pinned > 0 {
            // In ink: the same plan with the same number.
            self.pinned -= 1;
            return;
        }
        self.step += 1;
        self.grown += self.traits.grows;
        self.plan = match self.plans[self.step % self.plans.len()] {
            Plan::Hit(n) => Plan::Hit(n + self.grown),
            other => other,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fight(id: &str) -> Scrap {
        let runes: Vec<(String, bool)> =
            ["let", "mut", "as", "fn", "if", "for"].iter().map(|r| (r.to_string(), false)).collect();
        Scrap::new(id, 1, &mut Rng::new(4)).with_hero(30, 30, &[4], &runes, &[])
    }

    fn rune(id: &str) -> Move {
        Move::Rune(id.into())
    }

    #[test]
    fn a_pinned_plan_stays() {
        let mut s = fight("leech");
        let plan = s.foes[0].plan;
        s.play(&rune("let"), 0, false);
        s.end_turn();
        assert_eq!(s.foes[0].plan, plan);
        s.end_turn();
        assert_ne!(s.foes[0].plan, plan);
    }

    #[test]
    fn rewriting_halves_the_hit() {
        let mut s = fight("rat");
        s.foes[0].plan = Plan::Hit(6);
        s.play(&rune("mut"), 0, false);
        s.end_turn();
        assert_eq!(s.hp, 27);
    }

    #[test]
    fn guard_can_be_poured_out() {
        let mut s = fight("rat");
        let before = s.foes[0].hp;
        s.play(&Move::Guard, 0, false);
        s.play(&rune("as"), 0, false);
        assert_eq!((s.guard, before - s.foes[0].hp), (0, 5));
    }

    #[test]
    fn a_function_packs_two_moves() {
        let mut s = fight("rat");
        assert!(s.problem_with(&rune("fn"), 0).is_some());
        s.play(&Move::Blade, 0, false);
        s.play(&Move::Guard, 0, false);
        s.play(&rune("fn"), 0, false);
        assert_eq!(s.energy, 0);
        s.end_turn();
        let before = s.foes[0].hp;
        s.play(&Move::Combo, 0, false);
        assert_eq!((s.energy, s.guard, before - s.foes[0].hp), (2, 5, 4));
        assert!(s.problem_with(&Move::Combo, 0).is_some());
    }

    #[test]
    fn a_whirl_uses_everything() {
        let mut s = fight("leech");
        let before = s.foes[0].hp;
        s.play(&rune("for"), 0, false);
        assert_eq!((s.energy, before - s.foes[0].hp), (0, 3 + 6 + 9));
    }

    #[test]
    fn a_slime_splits_once() {
        let mut s = fight("slime");
        s.hit(0, 14, &mut Vec::new());
        assert_eq!(s.foes.len(), 2);
        s.hit(0, 3, &mut Vec::new());
        assert_eq!(s.foes.len(), 2);
    }

    /// A player who picks any move that works, at random. If that player always wins or never
    /// wins, the choices don't matter and the scrap is dull.
    fn random_player(id: &str, runes: &[&str], seed: u64) -> Option<i32> {
        let mut rng = Rng::new(seed);
        let runes: Vec<(String, bool)> = runes.iter().map(|r| (r.to_string(), false)).collect();
        let mut s = Scrap::new(id, 1, &mut rng).with_hero(30, 30, &[4], &runes, &[]);
        for _ in 0..40 {
            loop {
                let foe = s.foes.iter().position(|f| f.hp > 0)?;
                let options: Vec<Move> = s.moves().into_iter().filter(|m| s.problem_with(m, foe).is_none()).collect();
                if options.is_empty() || (s.energy == 0) {
                    break;
                }
                let m = rng.pick(&options).clone();
                if s.play(&m, foe, false).contains(&Happening::Won) {
                    return Some(s.hp);
                }
            }
            match s.end_turn().last() {
                Some(Happening::Won) => return Some(s.hp),
                Some(Happening::Lost) => return None,
                _ => {}
            }
        }
        None
    }

    #[test]
    fn scraps_are_winnable_but_not_free() {
        for id in ["rat", "bat", "beetle", "shade", "leech", "slime"] {
            for runes in [&["let"][..], &["let", "mut", "as", "fn", "if", "for"]] {
                let results: Vec<Option<i32>> = (0..300).map(|seed| random_player(id, runes, seed)).collect();
                let wins = results.iter().flatten().count();
                let left: i32 = results.iter().flatten().sum::<i32>() / wins.max(1) as i32;
                println!("{id:7} {:2} runes: {:3}% won, {left} health left", runes.len(), wins / 3);
                assert!(wins > 60, "{id} with {runes:?}: a random player only wins {wins} of 300");
                assert!(left < 30, "{id} never hurts");
            }
        }
    }
}
