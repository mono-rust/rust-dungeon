//! Every monster knows more than one problem about its idea.
//!
//! Which one it gives you stays the same for as long as you're busy with it, also if you walk
//! away, or quit in the middle and come back next week. It thinks of another one when you've
//! beaten it, and when you faint after you've tried it. So you can't get past it with an answer
//! that you've learned by heart.

use crate::content::Fight;
use crate::game::Game;
use serde::{Deserialize, Serialize};

/// Where you are with one monster.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Meeting {
    /// The number of the problem it gives you, counted from 0.
    pub open: usize,
    /// You've let your code loose on it, and it's still standing.
    pub tried: bool,
    /// How many hints you've opened for it. They stay open, also if you walk away.
    pub hints: usize,
    /// The problem you solved last.
    pub solved: Option<usize>,
}

/// Under which name your code for this problem is kept. The first problem has the plain name, so
/// code from before there were others is still found.
fn key(id: &str, problem: usize) -> String {
    if problem == 0 { id.to_string() } else { format!("{id}#{}", problem + 1) }
}

impl Game {
    /// This monster, with the problem that's open right now.
    pub fn meet(&self, id: &str) -> Option<Fight> {
        let open = self.save.meetings.get(id).map_or(0, |m| m.open);
        self.fight(id).map(|f| f.problem(open))
    }

    /// Your code for the problem that this monster gives you, if you've written any.
    pub fn code_for(&self, fight: &Fight) -> Option<&String> {
        self.save.spells.get(&key(&fight.id, fight.number))
    }

    pub fn keep_code(&mut self, fight: &Fight, code: String) {
        self.save.spells.insert(key(&fight.id, fight.number), code);
    }

    /// How many hints are open already for the problem in this fight.
    pub fn hints_for(&self, fight: &Fight) -> usize {
        self.save.meetings.get(&fight.id).filter(|m| m.open == fight.number).map_or(0, |m| m.hints)
    }

    pub fn keep_hints(&mut self, fight: &Fight, hints: usize) {
        self.save.meetings.entry(fight.id.clone()).or_default().hints = hints;
    }

    /// Your code didn't bring it down. You can go on trying, it's still the same problem.
    pub fn failed(&mut self, fight: &Fight) {
        self.save.meetings.entry(fight.id.clone()).or_default().tried = true;
    }

    /// You solved it. If you ever meet this one again, it has thought of something else.
    pub fn solved(&mut self, fight: &Fight) {
        let meeting = self.save.meetings.entry(fight.id.clone()).or_default();
        meeting.solved = Some(fight.number);
        self.think_again(&fight.id);
    }

    /// The problem that you solved last, and your answer.
    pub fn last_solved(&self, id: &str) -> Option<(Fight, &str)> {
        let number = self.save.meetings.get(id).and_then(|m| m.solved).unwrap_or(0);
        let fight = self.fight(id)?.problem(number);
        Some((fight, self.save.spells.get(&key(id, number)).map_or("", String::as_str)))
    }

    /// You fainted, and it took all night. Whoever you were busy with had time to think.
    pub fn everybody_thinks_again(&mut self) {
        let tried: Vec<String> = self.save.meetings.iter().filter(|(_, m)| m.tried).map(|(id, _)| id.clone()).collect();
        for id in tried {
            self.think_again(&id);
        }
    }

    fn think_again(&mut self, id: &str) {
        let count = self.fight(id).map_or(1, Fight::problems);
        let meeting = self.save.meetings.entry(id.to_string()).or_default();
        meeting.open = (meeting.open + 1) % count;
        meeting.tried = false;
        meeting.hints = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Stars;
    use crate::rng::Rng;

    fn game() -> Game {
        Game::new(None, Rng::new(1)).unwrap()
    }

    #[test]
    fn every_monster_knows_three_problems() {
        for floor in game().floors.iter().filter(|f| f.number <= crate::content::AGAIN.len()) {
            for fight in &floor.fights {
                assert!(fight.problems() >= 3, "{} on floor {} only knows {}", fight.id, floor.number, fight.problems());
                let all: Vec<Fight> = (0..fight.problems()).map(|n| fight.problem(n)).collect();
                for (i, a) in all.iter().enumerate() {
                    for b in &all[i + 1..] {
                        assert!(a.goal != b.goal && a.answer != b.answer, "{} has the same problem twice", fight.id);
                    }
                    assert_eq!((&a.id, &a.name, a.role), (&fight.id, &fight.name, fight.role));
                }
            }
        }
    }

    #[test]
    fn the_problem_stays_while_you_are_busy_with_it() {
        let mut game = game();
        let fight = game.meet("nameless-blob").unwrap();
        game.keep_code(&fight, "half an answer".into());
        game.failed(&fight);
        let again = game.meet("nameless-blob").unwrap();
        assert_eq!((again.number, &again.goal), (0, &fight.goal));
        assert_eq!(game.code_for(&again).unwrap(), "half an answer");
    }

    #[test]
    fn hints_stay_open_until_the_next_problem() {
        let mut game = game();
        let fight = game.meet("nameless-blob").unwrap();
        game.keep_hints(&fight, 2);
        assert_eq!(game.hints_for(&game.meet("nameless-blob").unwrap()), 2, "walking away doesn't close them");
        game.win_fight(&fight, Stars::default());
        assert_eq!(game.hints_for(&game.meet("nameless-blob").unwrap()), 0);
        assert_eq!(game.hints_for(&fight), 0);
    }

    /// Quit in the middle, start the game again next week, and nothing has changed.
    #[test]
    fn quitting_halfway_changes_nothing() {
        let folder = std::env::temp_dir().join(format!("rust-dungeon-again-{}", std::process::id()));
        let path = folder.join("save.json");
        let mut before = Game::new(Some(path.clone()), Rng::new(1)).unwrap();
        before.enter_floor(1);
        // Its second problem, tried once, and half a new answer in the editor.
        let first = before.meet("ink").or_else(|| before.meet("inkfiend")).unwrap();
        before.win_fight(&first, Stars::default());
        let second = before.meet(&first.id).unwrap();
        assert_eq!(second.number, 1);
        before.failed(&second);
        before.keep_code(&second, "fn turn(".into());
        before.store();
        let after = Game::new(Some(path), Rng::new(9)).unwrap();
        let same = after.meet(&first.id).unwrap();
        assert_eq!((same.number, &same.goal), (1, &second.goal));
        assert_eq!(after.code_for(&same).unwrap(), "fn turn(");
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn it_thinks_of_another_one_when_you_beat_it_or_faint() {
        let mut game = game();
        game.enter_floor(1);
        let (tried, untouched) = ("nameless-blob", "corker");
        let first = game.meet(tried).unwrap();
        game.failed(&first);
        game.faint();
        let second = game.meet(tried).unwrap();
        assert_ne!(second.goal, first.goal);
        assert_eq!(game.meet(untouched).unwrap().number, 0, "you never tried that one");
        game.faint();
        assert_eq!(game.meet(tried).unwrap().number, second.number, "not tried since");

        game.keep_code(&second, "my answer".into());
        game.win_fight(&second, Stars::default());
        assert_ne!(game.meet(tried).unwrap().goal, second.goal);
        let (solved, code) = game.last_solved(tried).unwrap();
        assert_eq!((solved.goal, code), (second.goal, "my answer"));
    }

    #[test]
    fn code_from_before_there_were_more_problems_is_still_there() {
        let mut game = game();
        game.save.spells.insert("nameless-blob".into(), "old code".into());
        game.save.beaten.insert("nameless-blob".into(), Stars::default());
        let fight = game.meet("nameless-blob").unwrap();
        assert_eq!(game.code_for(&fight).unwrap(), "old code");
        assert_eq!(game.last_solved("nameless-blob").unwrap().1, "old code");
    }
}
