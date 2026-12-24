//! Reads the floors.
//!
//! Every lesson, monster and boss lives in a text file under `content/`, one file per floor.
//! They are written in TOML, a simple "name = value" format. `serde` turns that text into the
//! structs below, so if a file has a typo the game refuses to start instead of showing nonsense.
//!
//! To add a monster you only touch those files. `tests/content.rs` then checks your work with the
//! real compiler: does the answer win, does the starting code fail, is every quoted output true.

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Floor {
    pub number: usize,
    pub name: String,
    pub tagline: String,
    /// What Lint says when you arrive.
    pub arrive: Vec<String>,
    /// Pages from the diary of somebody who was here before you.
    #[serde(default)]
    pub pages: Vec<String>,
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
    /// One stage of the fight at the end of the floor.
    Boss,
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
    /// The monster's moves. Each one calls your function.
    #[serde(default)]
    pub turns: Vec<Turn>,
    /// A whole little battle written in Rust, used by bosses instead of `turns`.
    #[serde(default)]
    pub arena: String,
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

/// The floor files, baked into the program when it is built.
const FILES: &[&str] = &[include_str!("../content/floor_1.toml"), include_str!("../content/floor_2.toml")];

pub fn load() -> Result<Vec<Floor>, String> {
    FILES
        .iter()
        .enumerate()
        .map(|(i, text)| toml::from_str(text).map_err(|e| format!("content/floor_{}.toml: {e}", i + 1)))
        .collect()
}
