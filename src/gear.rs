//! What you own, what you wear, and the moves that came with it.
//!
//! Gear is for the looks. It never does extra damage and never gives you health, because then you
//! could skip the learning by dressing up. All of it is won by solving a Rust problem. A few
//! pieces come with a skill, a new function that your code may call. Once a piece is yours, you
//! know its skill, whatever you happen to wear.

use crate::content::{Fight, Gear, Role, Slot};
use crate::game::Game;
use crate::pixels::Rgb;
use crate::stage::Look;

/// A skill: its name, and what the game says about it next to your code.
pub const SKILLS: &[(&str, &str)] = &[
    ("parry", "// parry()   all 10 up, sends it back"),
    ("peek", "// peek()    how hard it really hits"),
    ("dig_in", "// dig_in()  wait now, 20 next round"),
    ("look", "// look()    real? Blow::Real(n) or Feint"),
    ("snatch", "// snatch()  Some(n) if it throws, or None"),
    ("foresee", "// foresee() a Vec of all blows to come"),
    ("shout", "// shout()   once. Then no blow, punch x2"),
    ("snooze", "// snooze()  this blow comes 1 round later"),
];

/// What the file to start with has in place of the skills. In your own editor they only have to be
/// there, they don't have to do anything.
pub const STAND_INS: &[(&str, &str)] = &[
    ("parry", "fn parry() -> i32 { 10 }"),
    ("peek", "fn peek() -> i32 { 0 }"),
    ("dig_in", "fn dig_in() -> i32 { 0 }"),
    ("look", "#[derive(Debug, Clone, Copy, PartialEq)]\nenum Blow { Real(i32), Feint }\nfn look() -> Blow { Blow::Real(0) }"),
    ("snatch", "fn snatch() -> Option<i32> { None }"),
    ("foresee", "fn foresee() -> Vec<i32> { vec![0] }"),
    ("shout", "fn shout() -> i32 { 0 }"),
    ("snooze", "fn snooze() -> i32 { 0 }"),
];

/// How a skill gets into a fight. Through a module of its own, so that a `fn parry` that you write
/// yourself wins over it.
pub fn door(id: &str) -> String {
    let names = if id == "look" { "{look, Blow}" } else { id };
    format!("\nmod my_{id} {{ pub use crate::skill::{names}; }}\nuse my_{id}::*;")
}

/// How many skills are explained next to your code. All of them don't fit in a small window.
const EXPLAINED: usize = 4;

/// What a skill does, in a few words.
pub fn what(skill: &str) -> &'static str {
    SKILLS.iter().find(|(id, _)| *id == skill).and_then(|(_, text)| text.split_once("()")).map_or("", |(_, what)| what.trim())
}

/// How to get a piece, in words.
pub fn how(gear: &Gear, game: &Game) -> String {
    match gear.from.split_once(':') {
        Some((_, id)) => match game.fight(id) {
            Some(f) if f.role == Role::Ring => format!("Beat {} in the ring, at the forge.", f.name),
            Some(f) => format!("Beat {} on floor {}.", f.name, gear.floor),
            None => String::new(),
        },
        None if gear.from == "forge" => format!("Solve its puzzle at the forge, from floor {} on.", gear.floor),
        None if gear.from == "strays" => format!("Beat every stray that walks around on floor {}.", gear.floor),
        None => format!("Get all three stars from every guard on floor {}.", gear.floor),
    }
}

impl Game {
    pub fn owns(&self, id: &str) -> bool {
        self.save.gear.iter().any(|g| g == id)
    }

    /// Hands out what winning this fight brings. Only what you don't have yet.
    pub fn earn(&mut self, fight: &Fight) -> Vec<Gear> {
        let mut new: Vec<Gear> = Vec::new();
        for gear in &self.wardrobe.gear {
            let mine = match gear.from.split_once(':') {
                Some((_, id)) => id == fight.id,
                None if gear.from == "forge" => gear.puzzle.as_ref().is_some_and(|p| p.id == fight.id),
                None if gear.from == "strays" => self.all_strays(gear.floor),
                None => self.all_stars(gear.floor),
            };
            if mine && !self.owns(&gear.id) {
                new.push(gear.clone());
            }
        }
        self.save.gear.extend(new.iter().map(|g| g.id.clone()));
        if !new.is_empty() {
            self.store();
        }
        new
    }

    /// Both extra stars from every guard on a floor.
    fn all_stars(&self, floor: usize) -> bool {
        self.floors.iter().filter(|f| f.number == floor).flat_map(|f| f.with_role(Role::Guard)).all(|g| {
            self.save.beaten.get(&g.id).is_some_and(|s| s.alone && s.sharp)
        })
    }

    fn all_strays(&self, floor: usize) -> bool {
        let strays = |f: &crate::content::Floor| f.with_role(Role::Stray).all(|s| self.save.beaten.contains_key(&s.id));
        self.floors.iter().filter(|f| f.number == floor).all(strays)
    }

    /// Puts it on, or takes it off if you're wearing it.
    pub fn wear(&mut self, id: &str) {
        let Some(slot) = self.wardrobe.piece(id).map(|g| g.slot).filter(|_| self.owns(id)) else { return };
        if self.save.worn.get(&slot).is_some_and(|w| w == id) {
            self.save.worn.remove(&slot);
        } else {
            self.save.worn.insert(slot, id.to_string());
        }
        self.store();
    }

    pub fn wears(&self, id: &str) -> bool {
        self.save.worn.values().any(|w| w == id)
    }

    /// What you look like right now.
    pub fn look(&self) -> Look {
        let worn: Vec<&Gear> = self.save.worn.values().filter_map(|id| self.wardrobe.piece(id)).collect();
        self.look_in(&worn)
    }

    /// What you'd look like with this on top of what you wear.
    pub fn look_with(&self, gear: &Gear) -> Look {
        let mut worn: Vec<&Gear> =
            self.save.worn.iter().filter(|(slot, _)| **slot != gear.slot).filter_map(|(_, id)| self.wardrobe.piece(id)).collect();
        worn.push(gear);
        self.look_in(&worn)
    }

    fn look_in(&self, worn: &[&Gear]) -> Look {
        let mut look = Look::plain(if self.save.hero == "him" { "head-him" } else { "head-her" });
        look.scenery = self.floor().scenery;
        // A scarf's cape goes over the one that came with the coat.
        let mut worn = worn.to_vec();
        worn.sort_by_key(|g| g.slot);
        for gear in worn {
            match gear.slot {
                Slot::Weapon => look.weapon = gear.sprite.clone(),
                Slot::Shield => look.shield = gear.sprite.clone(),
                Slot::Head => look.hat = Some(gear.sprite.clone()),
                Slot::Coat | Slot::Scarf | Slot::Hair | Slot::Lint => {
                    for (letter, new) in &gear.colors {
                        if let (Some(old), Some(new)) = (self.palette.get(letter), hex(new)) {
                            look.colors.retain(|(from, _)| from != old);
                            look.colors.push((*old, new));
                        }
                    }
                }
            }
        }
        look
    }

    /// The skills your code may call.
    pub fn skills(&self) -> Vec<&'static (&'static str, &'static str)> {
        SKILLS.iter().filter(|(id, _)| self.wardrobe.gear.iter().any(|g| g.skill == *id && self.owns(&g.id))).collect()
    }

    /// A fight as you'll meet it: with your skills in it, if it allows them.
    pub fn with_skills(&self, mut fight: Fight) -> Fight {
        let skills = self.skills();
        if !fight.skills || skills.is_empty() {
            return fight;
        }
        // There's room for a few of them with their explanation: those that the task speaks of,
        // and the newest. The others are only named, and the wardrobe knows the rest.
        let spoken: Vec<bool> = skills.iter().map(|(id, _)| fight.goal.contains(&format!("`{id}()`"))).collect();
        let mut room = EXPLAINED.saturating_sub(spoken.iter().filter(|s| **s).count());
        let mut only_named = Vec::new();
        let mut lines = Vec::new();
        for ((id, text), spoken) in skills.iter().zip(spoken).rev() {
            if spoken || room > 0 {
                room -= !spoken as usize;
                lines.push(text.to_string());
            } else {
                only_named.push(format!("{id}()"));
            }
        }
        if !only_named.is_empty() {
            only_named.reverse();
            lines.push(format!("// {}", only_named.join(" ")));
        }
        lines.reverse();
        fight.given += &format!("\n{}", lines.join("\n"));
        for (id, _) in skills {
            fight.hidden += &door(id);
        }
        fight
    }

    /// Who's next in the ring, and all who've been there before.
    pub fn ring(&self) -> Vec<&Fight> {
        let floor = self.floor().number.max(self.save.cleared.len() + 1);
        let open: Vec<&Fight> = self.wardrobe.ring.iter().filter(|f| f.floor <= floor).collect();
        let beaten = open.iter().take_while(|f| self.save.beaten.contains_key(&f.id)).count();
        open.into_iter().take(beaten + 1).collect()
    }
}

/// `b8433f` as a colour.
pub fn hex(text: &str) -> Option<Rgb> {
    let n = u32::from_str_radix(text, 16).ok().filter(|_| text.len() == 6)?;
    Some(((n >> 16) as u8, (n >> 8) as u8, n as u8))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Stars;
    use crate::rng::Rng;

    fn game() -> Game {
        let mut game = Game::new(None, Rng::new(1)).unwrap();
        game.enter_floor(1);
        game
    }

    #[test]
    fn everything_can_be_drawn_and_everything_can_be_won() {
        let game = game();
        let mut ids = Vec::new();
        for g in &game.wardrobe.gear {
            assert!(!ids.contains(&&g.id), "{} is there twice", g.id);
            ids.push(&g.id);
            let look = game.look_with(g);
            for sprite in [Some(&look.weapon), Some(&look.shield), look.hat.as_ref()].into_iter().flatten() {
                assert!(game.sprites.contains_key(sprite), "{}: no picture called {sprite}", g.id);
            }
            assert!(g.colors.iter().all(|(l, c)| game.palette.contains_key(l) && hex(c).is_some()), "{}", g.id);
            // Colours are swapped by what they are, so nothing else may have the same one.
            for old in g.colors.keys().map(|l| game.palette[l]) {
                assert_eq!(game.palette.values().filter(|c| **c == old).count(), 1, "{}: not only here", g.id);
            }
            assert_eq!(g.colors.is_empty(), !g.sprite.is_empty(), "{}: a picture or colours", g.id);
            assert!((1..=3).contains(&g.stars) && (1..=game.floors.len()).contains(&g.floor));
            assert_eq!(g.from == "forge", g.puzzle.is_some(), "{}", g.id);
            assert!(!how(g, &game).is_empty(), "{}: nobody can get it", g.id);
            assert!(g.skill.is_empty() || g.puzzle.is_some(), "{}: a skill needs a puzzle", g.id);
            assert!(g.skill.is_empty() || SKILLS.iter().any(|(id, _)| *id == g.skill));
        }
        // And every opponent in the ring has something to give.
        assert!(game.wardrobe.ring.iter().all(|f| game.wardrobe.gear.iter().any(|g| g.from == format!("fight:{}", f.id))));
    }

    /// A hat is laid over the head with its lower edge at the chin, so what's down there hides the face.
    #[test]
    fn you_can_see_out_from_under_every_hat() {
        let game = game();
        for hat in game.wardrobe.gear.iter().filter(|g| g.slot == Slot::Head && g.sprite != "hat-goggles" && !g.sprite.is_empty()) {
            let sprite = &game.sprites[&hat.sprite];
            let eyes = sprite.height as i32 - 3;
            assert!((6..=9).all(|x| sprite.at(x, eyes).is_none()), "{} covers the eyes", hat.name);
        }
    }

    #[test]
    fn winning_brings_a_piece_once() {
        let mut game = game();
        let boss = game.fight("semicolossus").unwrap().clone();
        assert_eq!(game.earn(&boss)[0].id, "semicolon-blade");
        assert!(game.earn(&boss).is_empty());
        game.wear("semicolon-blade");
        assert_eq!(game.look().weapon, "blade-semicolon");
        game.wear("semicolon-blade");
        assert_eq!(game.look().weapon, "sword");
        game.wear("crown");
        assert!(!game.wears("crown"), "not yours");
    }

    #[test]
    fn three_stars_everywhere_bring_the_scarf() {
        let mut game = game();
        let guards: Vec<Fight> = game.floors[0].with_role(Role::Guard).cloned().collect();
        for (i, g) in guards.iter().enumerate() {
            game.win_fight(g, Stars { alone: true, sharp: true });
            let new = game.earn(g);
            assert_eq!(new.iter().any(|n| n.id == "star-scarf"), i + 1 == guards.len());
        }
    }

    #[test]
    fn many_skills_still_fit_next_to_your_code() {
        let mut game = Game::new(None, Rng::new(1)).unwrap();
        game.save.gear = game.wardrobe.gear.iter().map(|g| g.id.clone()).collect();
        for fight in game.wardrobe.ring.clone() {
            let given = game.with_skills(fight.clone()).given;
            assert!(given.trim().lines().count() <= EXPLAINED + 1, "{}:\n{given}", fight.id);
            for (id, text) in SKILLS {
                assert!(given.contains(&format!("{id}()")), "{} hides {id}", fight.id);
                assert!(!fight.goal.contains(&format!("`{id}()`")) || given.contains(text), "{} doesn't explain {id}", fight.id);
            }
        }
        assert_eq!(what("peek"), "how hard it really hits");
    }

    #[test]
    fn a_skill_comes_with_its_piece_and_not_before() {
        let mut game = game();
        let sergeant = game.fight("ring-sergeant").unwrap().clone();
        assert!(!game.with_skills(sergeant.clone()).given.contains("parry"));
        let puzzle = game.fight("forge-crossguard").unwrap().clone();
        game.earn(&puzzle);
        let fight = game.with_skills(sergeant);
        assert!(fight.given.contains("parry") && !fight.given.contains("peek"));
        assert!(!game.with_skills(game.floors[0].fights[0].clone()).given.contains("parry"));
    }

    #[test]
    fn the_ring_opens_one_by_one() {
        let mut game = game();
        assert_eq!(game.ring().len(), 1);
        game.save.beaten.insert("ring-straw".into(), Stars::default());
        assert_eq!(game.ring().last().unwrap().id, "ring-sergeant");
        for id in ["ring-sergeant", "ring-hush"] {
            game.save.beaten.insert(id.into(), Stars::default());
        }
        assert_eq!(game.ring().len(), 3, "the gate waits on floor two");
    }
}
