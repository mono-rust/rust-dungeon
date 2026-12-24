//! Reads the floors.
//!
//! Every lesson, monster and boss lives in a text file under `content/`, one file per floor.
//! They are written in TOML, a simple "name = value" format. `serde` turns that text into the
//! structs below, so if a file has a typo the game refuses to start instead of showing nonsense.
//!
//! To add a monster you only touch those files. `tests/content.rs` then checks your work with the
//! real compiler: does the answer win, does the starting code fail, is every quoted output true.

use crate::rank::Rank;
use crate::scenery::Scenery;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Floor {
    pub number: usize,
    pub name: String,
    pub tagline: String,
    /// How it looks here.
    pub scenery: Scenery,
    /// What Lint says when you arrive.
    pub arrive: Vec<String>,
    /// Pages from the diary of somebody who was here before you.
    #[serde(default)]
    pub pages: Vec<String>,
    /// What they call you after some of the lessons here, and after all of them.
    pub ranks: Vec<Rank>,
    #[serde(rename = "lesson")]
    pub lessons: Vec<Lesson>,
    #[serde(rename = "fight")]
    pub fights: Vec<Fight>,
    #[serde(rename = "call", default)]
    pub calls: Vec<Call>,
}

/// One idea. It is told in beats: a scene, a guess, something to watch, something to try.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lesson {
    pub id: String,
    pub title: String,
    /// The one line worth keeping. It goes into your notebook.
    pub remember: String,
    /// New words, each with a plain meaning.
    #[serde(default)]
    pub words: Vec<[String; 2]>,
    #[serde(rename = "beat")]
    pub beats: Vec<Beat>,
    /// "Read more": the same idea in more depth, in plain words. Nobody has to open it.
    #[serde(default)]
    pub more: Vec<Block>,
    /// "Reference": where the official Rust documentation explains the idea.
    pub docs: Vec<Docs>,
}

/// A paragraph, with or without code under it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Block {
    pub say: String,
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub prints: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Docs {
    pub title: String,
    /// The path on doc.rust-lang.org, such as `book/ch04-01-what-is-ownership.html`.
    pub page: String,
}

/// The home of the official Rust documentation.
pub const DOCS_HOME: &str = "https://doc.rust-lang.org/stable/";

impl Docs {
    pub fn url(&self) -> String {
        format!("{DOCS_HOME}{}", self.page)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum Beat {
    /// A little story with a picture.
    Scene {
        say: String,
        #[serde(default)]
        art: String,
    },
    /// "What do you think happens?" before anything is explained.
    Guess {
        say: String,
        code: String,
        /// The first option is the right one. The game shuffles them.
        options: Vec<String>,
        right: String,
        wrong: String,
        #[serde(default)]
        prints: Option<String>,
        #[serde(default)]
        error: Option<String>,
    },
    /// Code played line by line, with a picture that changes.
    Watch {
        code: String,
        #[serde(default)]
        prints: Option<String>,
        #[serde(default)]
        error: Option<String>,
        #[serde(rename = "step")]
        steps: Vec<Step>,
    },
    /// "Which line is the trouble?" You point at it.
    Point {
        say: String,
        code: String,
        line: usize,
        right: String,
        wrong: String,
        #[serde(default)]
        prints: Option<String>,
        #[serde(default)]
        error: Option<String>,
    },
    /// A few lines to change and run for real, with no monster around.
    Try {
        say: String,
        code: String,
        /// The run must print this.
        prints: String,
        /// One way to do it, shown if you ask.
        answer: String,
        done: String,
    },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub say: String,
    /// Which lines light up, counted from 1. Empty means none.
    #[serde(default)]
    pub lines: Vec<usize>,
    #[serde(default)]
    pub art: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// Stands in the doorway after a lesson.
    Guard,
    /// Sits on a treasure in a side room. Harder, and you may skip it.
    Elite,
    /// A stone golem in a side room. It does exactly what your code tells it to do.
    Golem,
    /// Walks around with a problem of its own. A new monster always means a new problem.
    Stray,
    /// One stage of the fight at the end of the floor.
    Boss,
    /// A puzzle at the forge. Solve it, and what you made is yours.
    Forge,
    /// A fight in the ring, for the moves you've learned.
    Ring,
}

/// A fight you win with code.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fight {
    pub id: String,
    pub role: Role,
    /// The lesson this fight belongs to. Empty for elites and bosses, which mix ideas.
    #[serde(default)]
    pub lesson: String,
    /// For elites: the lesson you must have had before you can reach the room.
    #[serde(default)]
    pub after: String,
    pub name: String,
    pub sprite: String,
    /// What the monster does or says when you meet it.
    pub enter: String,
    /// What your code has to do.
    pub goal: String,
    /// Code the dungeon gives you and you can't change, such as a struct.
    #[serde(default)]
    pub given: String,
    /// More code around yours that isn't worth showing.
    #[serde(default)]
    pub hidden: String,
    /// For golems: the room as you see it before the golem starts.
    #[serde(default)]
    pub map: String,
    /// What is in the editor when the fight starts.
    pub start: String,
    /// One answer that wins. Its results are what the monster compares yours with.
    pub answer: String,
    /// The error the starting code gives, if it is meant to be broken.
    #[serde(default)]
    pub error: Option<String>,
    /// Upside down: this one only falls for code that the compiler refuses with this error.
    #[serde(default)]
    pub wants: Option<String>,
    /// How many lines of the starting code you may change.
    #[serde(default)]
    pub edits: Option<usize>,
    /// The monster's moves. Each one calls your function.
    #[serde(default)]
    pub turns: Vec<Turn>,
    /// A whole little battle written in Rust, used by bosses instead of `turns`.
    #[serde(default)]
    pub arena: String,
    /// May your code use the skills that came with your gear?
    #[serde(default)]
    pub skills: bool,
    /// For the ring: from which floor on.
    #[serde(default)]
    pub floor: usize,
    /// Words you may not use, and words you must use.
    #[serde(default)]
    pub ban: Vec<String>,
    #[serde(default)]
    pub need: Vec<String>,
    pub hints: Vec<String>,
    /// Answers this short (in tokens) earn the "sharp" star.
    pub par: usize,
    pub win: String,
}

/// One move. Either plain code such as `strike(3)`, or code to run plus a nicer text to show.
/// `{2..9}` in either text becomes a random number when the fight starts.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Turn {
    Plain(String),
    Shown { show: String, run: String },
}

impl Turn {
    pub fn show(&self) -> &str {
        match self {
            Turn::Plain(s) => s,
            Turn::Shown { show, .. } => show,
        }
    }
    pub fn run(&self) -> &str {
        match self {
            Turn::Plain(s) => s,
            Turn::Shown { run, .. } => run,
        }
    }
}

/// A quick question that comes up in the middle of a scrap.
/// Ideas you met floors ago come back this way.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Call {
    pub lesson: String,
    pub code: String,
    /// What it prints. Leave it out if the code does not compile.
    #[serde(default)]
    pub prints: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
    /// Wrong answers to mix in with the right one.
    #[serde(default)]
    pub decoys: Vec<String>,
    pub why: String,
}

impl Floor {
    pub fn lesson(&self, id: &str) -> Option<&Lesson> {
        self.lessons.iter().find(|l| l.id == id)
    }
    pub fn fight(&self, id: &str) -> Option<&Fight> {
        self.fights.iter().find(|f| f.id == id)
    }
    pub fn guard_of(&self, lesson: &str) -> Option<&Fight> {
        self.fights.iter().find(|f| f.role == Role::Guard && f.lesson == lesson)
    }
    pub fn with_role(&self, role: Role) -> impl Iterator<Item = &Fight> {
        self.fights.iter().filter(move |f| f.role == role)
    }
}

/// Where a piece of gear goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Slot {
    Weapon,
    Shield,
    Head,
    Coat,
    Scarf,
    Hair,
    /// Lint has a wardrobe too.
    Lint,
}

impl Slot {
    pub const ALL: [Slot; 7] = [Slot::Weapon, Slot::Shield, Slot::Head, Slot::Coat, Slot::Scarf, Slot::Hair, Slot::Lint];

    pub fn name(self) -> &'static str {
        match self {
            Slot::Weapon => "In your hand",
            Slot::Shield => "On your arm",
            Slot::Head => "On your head",
            Slot::Coat => "Coats",
            Slot::Scarf => "Scarves and capes",
            Slot::Hair => "Hair",
            Slot::Lint => "For Lint",
        }
    }
}

/// Something to wear or hold. It never makes a fight easier by itself, see `content/gear.toml`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gear {
    pub id: String,
    pub floor: usize,
    pub slot: Slot,
    pub name: String,
    #[serde(default)]
    pub sprite: String,
    /// Which colours of your clothes it changes: the letter in `sprites.txt`, and the new colour.
    #[serde(default)]
    pub colors: BTreeMap<char, String>,
    /// How hard it is to get, from 1 to 3.
    pub stars: usize,
    /// `forge`, `fight:ID`, `stars` or `strays`.
    pub from: String,
    /// A function that your code may call once this is yours.
    #[serde(default)]
    pub skill: String,
    pub what: String,
    #[serde(default)]
    pub puzzle: Option<Fight>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wardrobe {
    pub gear: Vec<Gear>,
    pub ring: Vec<Fight>,
}

impl Wardrobe {
    pub fn fights(&self) -> impl Iterator<Item = &Fight> {
        self.gear.iter().filter_map(|g| g.puzzle.as_ref()).chain(&self.ring)
    }

    pub fn piece(&self, id: &str) -> Option<&Gear> {
        self.gear.iter().find(|g| g.id == id)
    }
}

pub fn wardrobe() -> Result<Wardrobe, String> {
    toml::from_str(include_str!("../content/gear.toml")).map_err(|e| format!("content/gear.toml: {e}"))
}

/// The floor files, baked into the program when it is built.
const FILES: &[&str] = &[
    include_str!("../content/floor_1.toml"),
    include_str!("../content/floor_2.toml"),
    include_str!("../content/floor_3.toml"),
    include_str!("../content/floor_4.toml"),
    include_str!("../content/floor_5.toml"),
];

/// The little films of `films.txt`, by name.
fn films() -> BTreeMap<&'static str, &'static str> {
    include_str!("../content/films.txt").split("\nfilm ").skip(1).filter_map(|one| one.split_once('\n')).collect()
}

pub fn load() -> Result<Vec<Floor>, String> {
    let films = films();
    let mut floors = Vec::new();
    for (i, text) in FILES.iter().enumerate() {
        let mut floor: Floor = toml::from_str(text).map_err(|e| format!("content/floor_{}.toml: {e}", i + 1))?;
        for beat in floor.lessons.iter_mut().flat_map(|l| &mut l.beats) {
            let arts: Vec<&mut String> = match beat {
                Beat::Scene { art, .. } => vec![art],
                Beat::Watch { steps, .. } => steps.iter_mut().map(|s| &mut s.art).collect(),
                _ => Vec::new(),
            };
            for art in arts {
                if let Some(name) = art.strip_prefix('@') {
                    *art = films.get(name).ok_or(format!("There's no film called {name} in films.txt"))?.to_string();
                }
            }
        }
        floors.push(floor);
    }
    Ok(floors)
}
