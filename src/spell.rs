//! Between a monster in a file and the judge.
//!
//! A monster's moves have holes in them, such as `strike({4..9})`. When a fight starts, each hole
//! gets a random number, so you can't win by writing down the answers. This module fills the
//! holes, checks the monster's rules (words you may not or must use), and scores the outcome.

use crate::content::{Fight, Turn};
use crate::judge::{End, Event, Job, Problem, Run};
use crate::rng::Rng;
use crate::tokens;

/// Puts a random number into every `{low..high}`. Both ends count.
/// The same hole gets the same number again when it's already in `known`.
fn fill(text: &str, rng: &mut Rng, known: &mut Vec<(String, i32)>) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        out += &rest[..open];
        rest = &rest[open..];
        let hole = rest.find('}').and_then(|close| {
            let (low, high) = rest[1..close].split_once("..")?;
            Some((&rest[..=close], low.trim().parse::<i32>().ok()?, high.trim().parse::<i32>().ok()?))
        });
        match hole {
            Some((hole, low, high)) => {
                let number = match known.iter().find(|(h, _)| h == hole) {
                    Some((_, n)) => *n,
                    None => rng.range(low, high),
                };
                known.push((hole.to_string(), number));
                out += &number.to_string();
                rest = &rest[hole.len()..];
            }
            None => {
                out.push('{');
                rest = &rest[1..];
            }
        }
    }
    out + rest
}

const HAPPY: &str = "pub fn fight() { begin(1, 1); lose(\"It works. That's the last thing it wanted, so it's delighted.\"); }";

/// A fight with its numbers filled in.
#[derive(Debug, Clone)]
pub struct Prepared {
    pub fight: Fight,
    /// (what the screen shows, what really runs)
    pub turns: Vec<(String, String)>,
    pub arena: String,
}

impl Prepared {
    pub fn new(fight: &Fight, rng: &mut Rng) -> Self {
        let turns = fight
            .turns
            .iter()
            .map(|turn| match turn {
                Turn::Plain(code) => {
                    // Every hole its own number: forget the known ones after each hole.
                    let code = fill_each(code, rng);
                    (code.clone(), code)
                }
                Turn::Shown { show, run } => {
                    // The number you see must be the number that runs.
                    let mut known = Vec::new();
                    (fill(show, rng, &mut known), fill(run, rng, &mut known))
                }
            })
            .collect();
        // Whoever wants an error is happy when there is none.
        let arena = if fight.wants.is_some() { HAPPY } else { &fight.arena };
        Self { fight: fight.clone(), turns, arena: fill_each(arena, rng) }
    }

    /// `files` are the ones that belong to an answer from outside, see `submit.rs`.
    pub fn job(&self, code: &str, files: &[(String, String)]) -> Job {
        let given = format!("{}\n{}", self.fight.given, self.fight.hidden);
        let (code, files) = (code.to_string(), files.to_vec());
        if self.arena.is_empty() {
            Job::Duel { given, code, files, answer: self.fight.answer.clone(), turns: self.turns.clone() }
        } else {
            Job::Arena { given, code, files, arena: self.arena.clone() }
        }
    }

    /// Does the code keep to the monster's rules? If not, says which one it breaks.
    pub fn broken_rule(&self, code: &str) -> Option<String> {
        if let Some(word) = self.fight.ban.iter().find(|w| tokens::uses(code, w)) {
            return Some(format!("{} doesn't allow `{word}` here.", self.fight.name));
        }
        if let Some(most) = self.fight.edits {
            let changed = changed_lines(&self.fight.start, &crate::submit::answer_only(code));
            if changed > most {
                let lines = if most == 1 { "one line".to_string() } else { format!("{most} lines") };
                return Some(format!("{} only allows you to change {lines}, and you've changed {changed}.", self.fight.name));
            }
        }
        let missing = self.fight.need.iter().find(|w| !tokens::uses(code, w))?;
        Some(format!("{} can only be beaten with `{missing}`.", self.fight.name))
    }
}

/// How many lines are different, whichever is more: lines that are new or lines that are gone.
/// Empty lines, remarks and spaces at the edges don't count.
pub fn changed_lines(before: &str, after: &str) -> usize {
    fn lines(code: &str) -> Vec<&str> {
        code.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("//")).collect()
    }
    let (old, new) = (lines(before), lines(after));
    let extra = |of: &[&str], than: &[&str]| {
        let mut than = than.to_vec();
        of.iter().filter(|l| than.iter().position(|t| t == *l).map(|i| than.remove(i)).is_none()).count()
    };
    extra(&new, &old).max(extra(&old, &new))
}

/// This monster wants to be refused, and that's what the compiler did: a fight as if it had run.
pub fn refused_as_wanted(fight: &Fight, problems: &[Problem]) -> Option<Run> {
    let wants = fight.wants.as_ref()?;
    problems.iter().find(|p| p.yours && p.code.as_ref() == Some(wants))?;
    let events = vec![
        Event::Called { call: "rustc".into(), gave: format!("error[{wants}]") },
        Event::HurtFoe { damage: 1, left: 0, text: "Rust refuses it, and that's what hurts.".into(), what: String::new() },
        Event::Win("It has never lost an argument before".into()),
    ];
    Some(Run { events, end: End::Finished, warnings: Vec::new() })
}

fn fill_each(text: &str, rng: &mut Rng) -> String {
    let mut out = String::new();
    // Cutting after every `}` gives pieces with at most one hole that belongs to them.
    for piece in text.split_inclusive('}') {
        out += &fill(piece, rng, &mut Vec::new());
    }
    out
}

/// Is this a whole program already?
pub fn has_main(code: &str) -> bool {
    crate::submit::functions(code).iter().any(|f| f == "main")
}

/// Quick calls leave out `fn main`. This puts it back.
pub fn whole_program(lines: &str) -> String {
    format!("fn main() {{\n{}\n}}\n", lines.trim_matches('\n'))
}

/// How a run went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Score {
    pub won: bool,
    /// Turns that hit, and turns that should have.
    pub hits: usize,
    pub turns: usize,
}

pub fn score(prepared: &Prepared, run: &Run) -> Score {
    if !prepared.arena.is_empty() {
        let won = run.end == End::Finished && run.events.iter().any(|e| matches!(e, Event::Win(_)));
        return Score { won, hits: won as usize, turns: 1 };
    }
    let hits = run.events.iter().filter(|e| matches!(e, Event::Answer { got, wanted } if got == wanted)).count();
    let turns = prepared.turns.len();
    Score { won: hits == turns && run.end == End::Finished, hits, turns }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holes_get_numbers_inside_their_range() {
        let mut rng = Rng::new(3);
        for _ in 0..100 {
            let text = fill_each("hit({4..6}, {10..12})", &mut rng);
            let numbers: Vec<i32> =
                text[4..text.len() - 1].split(", ").map(|n| n.parse().unwrap()).collect();
            assert!((4..=6).contains(&numbers[0]) && (10..=12).contains(&numbers[1]), "{text}");
        }
    }

    #[test]
    fn counts_changed_lines() {
        let before = "fn a() {\n    b();\n    c();\n}";
        assert_eq!(changed_lines(before, before), 0);
        assert_eq!(changed_lines(before, "// hi\nfn a() {\n\n  b();\n    d();\n}"), 1);
        assert_eq!(changed_lines(before, "fn a() {\n    b();\n}"), 1, "taking one out is a change");
        assert_eq!(changed_lines(before, "fn a() {\n    b();\n    b();\n    c();\n}"), 1, "so is writing one twice");
        assert_eq!(changed_lines(before, "fn a() {\n    x();\n    y();\n    c();\n}"), 2);
    }

    #[test]
    fn code_that_looks_like_a_hole_is_left_alone() {
        let mut rng = Rng::new(3);
        assert_eq!(fill_each("if x { y } else { a..b }", &mut rng), "if x { y } else { a..b }");
        assert_eq!(fill_each("format!(\"{n}\")", &mut rng), "format!(\"{n}\")");
    }

    #[test]
    fn shown_and_run_agree() {
        let mut rng = Rng::new(3);
        let mut known = Vec::new();
        let show = fill("hit {1..900}", &mut rng, &mut known);
        assert_eq!(show, fill("hit {1..900}", &mut rng, &mut known));
    }
}
