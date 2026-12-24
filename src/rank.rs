//! Your rank and your time: two things that are only there to look at.
//!
//! A rank is a title. It grows with the ideas you've proven, which means that you beat the monster
//! that stood for them. Nothing in a fight ever asks for it.

use crate::game::Game;
use serde::Deserialize;

/// What you're called before you know anything.
pub const FIRST: &str = "Somebody Who Fell In";

/// If no key is pressed for this long, nobody is playing any more. It's long enough to write an
/// answer in your own editor, and short enough for a game that was left open overnight.
pub const AWAY: f32 = 600.0;

/// A title. Every floor brings its own, in `content/floor_N.toml`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rank {
    pub name: String,
    /// What Lint says when you get it.
    pub says: String,
}

impl Game {
    /// How many ideas you've proven, and how many there are.
    pub fn ideas(&self) -> (usize, usize) {
        let all = self.floors.iter().flat_map(|f| &f.lessons);
        (all.clone().filter(|l| self.knows(&l.id)).count(), all.count())
    }

    /// Every rank there is, with the number of ideas it takes. A floor hands out its ranks evenly:
    /// with six ideas and two ranks, that's one after the third idea and one after the sixth.
    pub fn ranks(&self) -> Vec<(usize, &Rank)> {
        let mut before = 0;
        let mut all = Vec::new();
        for floor in &self.floors {
            for (i, rank) in floor.ranks.iter().enumerate() {
                all.push((before + floor.lessons.len() * (i + 1) / floor.ranks.len(), rank));
            }
            before += floor.lessons.len();
        }
        all
    }

    /// How many ranks you have.
    pub fn rank(&self) -> usize {
        let (known, _) = self.ideas();
        self.ranks().iter().filter(|(needed, _)| *needed <= known).count()
    }

    /// What they call you.
    pub fn title(&self) -> String {
        match self.rank() {
            0 => FIRST.to_string(),
            n => self.ranks()[n - 1].1.name.clone(),
        }
    }

    /// How many more ideas until the next rank, if there is one.
    pub fn to_next_rank(&self) -> Option<usize> {
        let (known, _) = self.ideas();
        self.ranks().iter().map(|(needed, _)| *needed).find(|needed| *needed > known).map(|needed| needed - known)
    }

    /// Adds to the time you've played, unless you went away. Saved once a minute, so that not much
    /// is lost if somebody closes the window.
    pub fn count_time(&mut self, seconds: f32) {
        self.still += seconds;
        // A long gap means that the laptop was asleep.
        if self.still > AWAY || seconds > 5.0 {
            return;
        }
        let minute = |played: f64| (played / 60.0) as u64;
        let before = minute(self.save.played);
        self.save.played += seconds as f64;
        if minute(self.save.played) > before {
            self.store();
        }
    }
}

/// `3 h 12 min`
pub fn time(seconds: f64) -> String {
    let minutes = (seconds / 60.0) as u64;
    match (minutes / 60, minutes % 60) {
        (0, 0) => "less than a minute".into(),
        (0, 1) => "1 minute".into(),
        (0, m) => format!("{m} minutes"),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m} min"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    #[test]
    fn a_rank_grows_with_the_ideas_you_have_proven() {
        let mut game = Game::new(None, Rng::new(1)).unwrap();
        assert_eq!((game.rank(), game.title().as_str()), (0, FIRST));
        let (_, all) = game.ideas();
        let mut names = vec![game.title()];
        for lesson in game.floors.clone().iter().flat_map(|f| &f.lessons) {
            // Reading alone isn't enough.
            game.save.read.push(lesson.id.clone());
            assert_eq!(&game.title(), names.last().unwrap());
            let left = game.to_next_rank().unwrap();
            game.learn(&lesson.id);
            if left == 1 {
                assert_ne!(&game.title(), names.last().unwrap(), "{}", lesson.id);
                names.push(game.title());
            }
        }
        assert_eq!(game.ideas(), (all, all));
        assert_eq!(game.to_next_rank(), None);
        assert_eq!(names.len(), 1 + game.ranks().len());
        for floor in &game.floors {
            assert!(!floor.ranks.is_empty(), "floor {} has no rank", floor.number);
        }
        let count = names.len();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), count, "two ranks have the same name");
        // The side of the map is 23 letters wide.
        assert!(names.iter().all(|n| n.chars().count() <= 23), "{names:?}");
    }

    #[test]
    fn time_adds_up_from_one_evening_to_the_next() {
        let folder = std::env::temp_dir().join(format!("rust-dungeon-time-{}", std::process::id()));
        let path = folder.join("save.json");
        for evening in 1..=2 {
            let mut game = Game::new(Some(path.clone()), Rng::new(1)).unwrap();
            for _ in 0..61 * 30 {
                game.count_time(1.0 / 30.0);
            }
            // Nobody has saved, and still not more than a minute is lost.
            let saved = Game::new(Some(path.clone()), Rng::new(1)).unwrap().save.played;
            assert!((saved - 60.0 * evening as f64).abs() < 1.5, "{saved}");
        }
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn time_stands_still_when_you_are_away() {
        let mut game = Game::new(None, Rng::new(1)).unwrap();
        for _ in 0..3000 {
            game.count_time(1.0);
        }
        assert_eq!(game.save.played, AWAY as f64, "after ten minutes without a key it stops");
        game.still = 0.0;
        game.count_time(7200.0);
        assert_eq!(game.save.played, AWAY as f64, "the laptop was asleep for two hours");
    }

    #[test]
    fn an_adventure_from_before_there_were_ranks_goes_on() {
        let mut game = Game::new(None, Rng::new(1)).unwrap();
        game.learn("let");
        let mut old = serde_json::to_value(&game.save).unwrap();
        old.as_object_mut().unwrap().retain(|name, _| name != "played" && name != "rank_seen");
        let save: crate::game::Save = serde_json::from_value(old).unwrap();
        assert_eq!((save.played, save.rank_seen, save.runes.len()), (0.0, 0, 1));
    }

    #[test]
    fn time_in_words() {
        let said = [59.0, 60.0, 150.0, 3600.0, 3600.0 * 26.0 + 125.0].map(time);
        assert_eq!(said, ["less than a minute", "1 minute", "2 minutes", "1 h", "26 h 2 min"]);
    }
}
