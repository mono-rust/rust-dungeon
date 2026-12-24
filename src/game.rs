//! Everything the screens share: the floors, the pictures, and your saved adventure.

use crate::again::Meeting;
use crate::content::{self, Fight, Floor, Lesson, Slot, Wardrobe};
use crate::dungeon::{Dungeon, Thing, What};
use crate::judge::{self, Problem, Workshop};
use crate::pixels::{self, Rgb, Sprite};
use crate::rng::Rng;
use crate::scrap;
use crate::sound::Speaker;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::path::{Path, PathBuf};

/// What a won code fight is worth.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Stars {
    /// Won without asking for a hint.
    pub alone: bool,
    /// Won with an answer as short as the best one known.
    pub sharp: bool,
}

/// Your adventure. This is what goes into the save file.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Save {
    /// Who fell in: `her` or `him`. Empty until you've picked.
    pub hero: String,
    pub hp: i32,
    pub max_hp: i32,
    pub shards: usize,
    /// (lesson id, honed). Each one is a move in a scrap.
    pub runes: Vec<(String, bool)>,
    /// The runes you carry into a scrap, at most `BAG` of them.
    pub bag: Vec<String>,
    /// Gear you've won, and what you wear of it.
    pub gear: Vec<String>,
    pub worn: BTreeMap<Slot, String>,
    /// Damage of each swing, and the code that made it.
    pub blade: Vec<i32>,
    pub blade_code: String,
    pub read: Vec<String>,
    pub beaten: BTreeMap<String, Stars>,
    /// Your code for each fight, also when you walked away halfway.
    pub spells: BTreeMap<String, String>,
    /// Which of its problems each monster gives you right now. See `again.rs`.
    pub meetings: BTreeMap<String, Meeting>,
    /// Compiler errors you have met, and how often.
    pub errors: BTreeMap<String, usize>,
    /// Quick calls you got right and wrong, by lesson. Weak spots come back more often.
    pub calls: BTreeMap<String, (usize, usize)>,
    /// What's on the scratch pad.
    pub pad: String,
    /// Where the file or folder was that you handed in last.
    pub file: String,
    /// Diary pages you've found: (floor, page).
    pub pages: Vec<(usize, usize)>,
    pub scraps_won: usize,
    pub scraps_seen: usize,
    /// Lint has said what a stray is.
    pub stray_seen: bool,
    pub faints: usize,
    /// How many evenings you've spent at a fire. See `campfire.rs`.
    pub evenings: usize,
    /// Floors whose boss has made its entrance.
    pub entrances: Vec<usize>,
    /// Floors where everybody has said goodbye.
    pub farewells: Vec<usize>,
    /// Seconds you've played, over all evenings.
    pub played: f64,
    /// How many ranks you've been told about. See `rank.rs`.
    pub rank_seen: usize,
    /// Floors whose boss is beaten.
    pub cleared: Vec<usize>,
    pub dungeon: Option<Dungeon>,
}

/// How many moves fit into your bag, next to the blade and the guard.
pub const BAG: usize = 6;

pub const FIRST_BLADE: [i32; 8] = [4; 8];
/// How much damage a blade can do in its eight swings. Always the same: your code decides where
/// it goes, and nothing makes it more.
pub const IRON: i32 = 32;

impl Default for Save {
    fn default() -> Self {
        Self {
            hero: String::new(),
            hp: 30,
            max_hp: 30,
            shards: 0,
            runes: Vec::new(),
            bag: Vec::new(),
            gear: Vec::new(),
            worn: BTreeMap::new(),
            blade: FIRST_BLADE.to_vec(),
            blade_code: String::new(),
            read: Vec::new(),
            beaten: BTreeMap::new(),
            spells: BTreeMap::new(),
            meetings: BTreeMap::new(),
            errors: BTreeMap::new(),
            calls: BTreeMap::new(),
            pad: String::new(),
            file: String::new(),
            pages: Vec::new(),
            scraps_won: 0,
            scraps_seen: 0,
            stray_seen: false,
            faints: 0,
            evenings: 0,
            entrances: Vec::new(),
            farewells: Vec::new(),
            played: 0.0,
            rank_seen: 0,
            cleared: Vec::new(),
            dungeon: None,
        }
    }
}

pub struct Game {
    pub floors: Vec<Floor>,
    pub wardrobe: Wardrobe,
    pub sprites: HashMap<String, Sprite>,
    pub palette: HashMap<char, Rgb>,
    pub shop: Workshop,
    /// The compiler's version, or what is wrong with it.
    pub compiler: Result<String, String>,
    pub rng: Rng,
    pub save: Save,
    /// Where the save file is. `None` in tests, so they leave your adventure alone.
    pub path: Option<PathBuf>,
    /// Seconds since the game started. Drives everything that flickers or breathes.
    pub clock: f32,
    /// Seconds since you last pressed a key.
    pub still: f32,
    /// Your save file couldn't be read. This says where it is now.
    pub lost_save: Option<String>,
    /// Lines at the bottom of the map, newest last.
    pub news: Vec<String>,
    /// The last questions in scraps, so the same one doesn't come back at once.
    pub recent_calls: VecDeque<String>,
    pub sound: Speaker,
}

/// Your adventure, or a new one. A file that's there but can't be read is put aside, never written
/// over: perhaps a newer version of the game wrote it, or somebody can still mend it.
fn read_save(path: &Path) -> (Save, Option<String>) {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Default::default(),
        Err(_) => String::new(),
    };
    if let Ok(save) = serde_json::from_str(&text) {
        return (save, None);
    }
    let aside = (1..)
        .map(|n| path.with_extension(format!("broken-{n}.json")))
        .find(|p| !p.exists())
        .expect("there's always a next number");
    let name = aside.file_name().unwrap_or_default().to_string_lossy().to_string();
    match std::fs::rename(path, &aside) {
        Ok(()) => (Save::default(), Some(format!("I couldn't read your saved game. I've kept it: it's called {name} now."))),
        Err(_) => (Save::default(), Some("I couldn't read your saved game.".into())),
    }
}

impl Game {
    pub fn new(path: Option<PathBuf>, rng: Rng) -> Result<Self, String> {
        let (mut save, lost_save) = path.as_deref().map_or_else(Default::default, read_save);
        // There's iron for 32 damage, and older adventures may have had more.
        if save.blade.iter().sum::<i32>() > IRON {
            save.blade = FIRST_BLADE.to_vec();
        }
        let floors = content::load()?;
        let mut rng = rng;
        // A floor from an older version of the game may be missing its strays.
        if let Some(dungeon) = &mut save.dungeon
            && let Some(floor) = floors.get(dungeon.floor.wrapping_sub(1))
        {
            dungeon.bring_strays(floor, |id| save.beaten.contains_key(id), &mut rng);
        }
        Ok(Self {
            sound: Speaker::new(path.as_ref().map(|p| p.with_file_name("sound.json"))),
            floors,
            wardrobe: content::wardrobe()?,
            sprites: pixels::load(),
            palette: pixels::palette(),
            shop: Workshop::open().map_err(|e| format!("Can't make a folder for your code: {e}"))?,
            compiler: judge::find_compiler(),
            rng,
            save,
            path,
            clock: 0.0,
            still: 0.0,
            lost_save,
            news: Vec::new(),
            recent_calls: VecDeque::new(),
        })
    }

    /// Writes the save file: first to a new file, then into place, so that a crash halfway can't
    /// leave you with half an adventure.
    pub fn store(&self) {
        let Some(path) = &self.path else { return };
        let Ok(text) = serde_json::to_string(&self.save) else { return };
        if let Some(folder) = path.parent() {
            let _ = std::fs::create_dir_all(folder);
        }
        let fresh = path.with_extension("new");
        if std::fs::write(&fresh, text).is_ok() {
            let _ = std::fs::rename(&fresh, path);
        }
    }

    pub fn tell(&mut self, line: impl Into<String>) {
        self.news.push(line.into());
        if self.news.len() > 50 {
            self.news.remove(0);
        }
    }

    pub fn floor(&self) -> &Floor {
        let number = self.save.dungeon.as_ref().map_or(1, |d| d.floor);
        &self.floors[number.clamp(1, self.floors.len()) - 1]
    }

    pub fn lesson(&self, id: &str) -> Option<&Lesson> {
        self.floors.iter().find_map(|f| f.lesson(id))
    }

    pub fn fight(&self, id: &str) -> Option<&Fight> {
        self.floors.iter().find_map(|f| f.fight(id)).or_else(|| self.wardrobe.fights().find(|f| f.id == id))
    }

    pub fn sprite(&self, name: &str) -> &Sprite {
        self.sprites.get(name).unwrap_or(&self.sprites["blob"])
    }

    pub fn enter_floor(&mut self, number: usize) {
        let floor = &self.floors[number - 1];
        let dungeon = Dungeon::new(floor, scrap::mobs(number), &mut self.rng);
        self.save.dungeon = Some(dungeon);
        self.news.clear();
        self.store();
    }

    pub fn knows(&self, rune: &str) -> bool {
        self.save.runes.iter().any(|(id, _)| id == rune)
    }

    /// The runes in your bag, with whether they are honed.
    pub fn carried(&self) -> Vec<(String, bool)> {
        let honed = |id: &String| self.save.runes.iter().any(|(r, h)| r == id && *h);
        self.save.bag.iter().map(|id| (id.clone(), honed(id))).collect()
    }

    /// Counts the errors in your code. Gives back the codes you've never met before: each of
    /// those is a find, and worth a shard.
    pub fn meet_errors(&mut self, problems: &[Problem]) -> Vec<String> {
        let mut new = Vec::new();
        let mut codes: Vec<&String> = problems.iter().filter_map(|p| p.code.as_ref()).collect();
        codes.sort();
        codes.dedup();
        for code in codes {
            let count = self.save.errors.entry(code.clone()).or_insert(0);
            *count += 1;
            if *count == 1 {
                new.push(code.clone());
            }
        }
        self.save.shards += new.len();
        if !new.is_empty() {
            self.store();
        }
        new
    }

    /// A code fight is won: note the stars, hand out the rune, clear the doorway.
    pub fn win_fight(&mut self, fight: &Fight, stars: Stars) {
        let before = self.save.beaten.get(&fight.id).copied();
        let best = before.unwrap_or_default();
        let stars = Stars { alone: stars.alone || best.alone, sharp: stars.sharp || best.sharp };
        self.save.beaten.insert(fight.id.clone(), stars);
        self.solved(fight);
        if !fight.lesson.is_empty() {
            self.learn(&fight.lesson);
        }
        if let Some(d) = &mut self.save.dungeon {
            d.remove(&What::Fight(fight.id.clone()));
            d.remove(&What::Stray(fight.id.clone()));
        }
        self.store();
    }

    /// A new rune. It goes into the bag too, so that you get to try it. If the bag is full, the
    /// move you've had the longest steps out, unless you honed it: those are your favourites.
    pub fn learn(&mut self, rune: &str) {
        if self.knows(rune) {
            return;
        }
        self.save.runes.push((rune.to_string(), false));
        if self.save.bag.len() >= BAG {
            let honed = |id: &String| self.save.runes.iter().any(|(rune, honed)| rune == id && *honed);
            let Some(oldest) = self.save.bag.iter().position(|id| !honed(id)) else {
                self.tell("Your bag only holds six moves, and you've made them all stronger. Press `b` to swap.");
                return;
            };
            let out = self.save.bag.remove(oldest);
            let title = |id: &str| crate::scrap::rune_text(id).title;
            self.tell(format!("«{}» is in your bag now, and {} stepped out. Press `b` to swap.", title(rune), title(&out)));
        }
        self.save.bag.push(rune.to_string());
    }

    /// The boss is beaten: you know everything on this floor, and the stairs appear.
    pub fn clear_floor(&mut self) {
        let floor = self.floor().clone();
        for lesson in &floor.lessons {
            self.learn(&lesson.id);
        }
        if let Some(d) = &mut self.save.dungeon
            && let Some(boss) = d.find(&What::Boss).map(|t| t.at)
        {
            let hole = d.find(&What::Hole).map(|t| t.at);
            // If the doors are still shut you came through the hole, so the stairs must be there.
            let at = if d.way_to(boss, false).is_some() { boss } else { hole.unwrap_or(boss) };
            d.remove(&What::Boss);
            d.remove(&What::Hole);
            d.things.push(Thing { what: What::Stairs, at });
        }
        if !self.save.cleared.contains(&floor.number) {
            self.save.cleared.push(floor.number);
            self.save.max_hp += 5;
        }
        self.save.hp = self.save.max_hp;
        self.store();
    }

    /// Your health is gone. Lint drags you back to where the floor starts.
    pub fn faint(&mut self) {
        self.save.faints += 1;
        self.everybody_thinks_again();
        self.save.hp = self.save.max_hp;
        if let Some(d) = &mut self.save.dungeon {
            d.hero = d.start;
            d.look();
        }
        self.tell("Everything goes dark. You wake up where the floor starts. Lint has dragged you there by the collar, and it took all night.");
        self.store();
    }

    pub fn heal(&mut self, amount: i32) {
        self.save.hp = (self.save.hp + amount).min(self.save.max_hp);
    }
}

/// Where the save file goes: the usual place for each system, or `RUST_DUNGEON_HOME`.
pub fn save_path() -> Option<PathBuf> {
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let folder = var("RUST_DUNGEON_HOME").or_else(|| {
        let base = if cfg!(windows) {
            var("APPDATA")
        } else if cfg!(target_os = "macos") {
            var("HOME").map(|h| h.join("Library/Application Support"))
        } else {
            var("XDG_DATA_HOME").or_else(|| var("HOME").map(|h| h.join(".local/share")))
        };
        base.map(|b| b.join("rust-dungeon"))
    })?;
    Some(folder.join("save.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_move_goes_into_the_bag_and_honed_ones_stay() {
        let mut game = Game::new(None, Rng::new(1)).unwrap();
        for rune in ["let", "mut", "as", "fn", "if", "for"] {
            game.learn(rune);
        }
        game.save.runes[0].1 = true;
        game.learn("move");
        assert_eq!(game.save.bag, ["let", "as", "fn", "if", "for", "move"], "the oldest one that isn't honed steps out");
        assert!(game.knows("mut"), "it's out of the bag, not forgotten");
        for rune in &mut game.save.runes {
            rune.1 = true;
        }
        game.learn("struct");
        assert!(!game.save.bag.contains(&"struct".to_string()));
        assert!(game.knows("struct"));
    }

    #[test]
    fn an_adventure_survives_a_restart() {
        let folder = std::env::temp_dir().join(format!("rust-dungeon-save-{}", std::process::id()));
        let path = folder.join("save.json");
        let mut game = Game::new(Some(path.clone()), Rng::new(1)).unwrap();
        game.enter_floor(1);
        let fight = game.floors[0].fights[0].clone();
        game.win_fight(&fight, Stars { alone: true, sharp: false });
        let again = Game::new(Some(path), Rng::new(2)).unwrap();
        assert!(again.knows("let"));
        assert!(again.save.beaten["nameless-blob"].alone);
        assert_eq!(again.save.dungeon.unwrap().things, game.save.dungeon.as_ref().unwrap().things);
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// Perhaps a newer version of the game wrote it. It's never thrown away.
    #[test]
    fn a_save_that_cannot_be_read_is_kept() {
        let folder = std::env::temp_dir().join(format!("rust-dungeon-broken-{}", std::process::id()));
        let path = folder.join("save.json");
        std::fs::create_dir_all(&folder).unwrap();
        for (n, text) in ["{\"hero\": \"her\", \"shards\": ", "not even close"].iter().enumerate() {
            std::fs::write(&path, text).unwrap();
            let mut game = Game::new(Some(path.clone()), Rng::new(1)).unwrap();
            assert!(game.lost_save.as_ref().unwrap().contains(&format!("save.broken-{}.json", n + 1)), "{:?}", game.lost_save);
            game.enter_floor(1);
            game.store();
            assert_eq!(std::fs::read_to_string(folder.join(format!("save.broken-{}.json", n + 1))).unwrap(), *text);
            assert!(Game::new(Some(path.clone()), Rng::new(1)).unwrap().lost_save.is_none(), "the new one is fine");
        }
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_new_error_is_worth_a_shard_once() {
        let mut game = Game::new(None, Rng::new(1)).unwrap();
        let problem = Problem {
            is_error: true,
            code: Some("E0384".into()),
            text: String::new(),
            label: String::new(),
            yours: true,
            file: String::new(),
            line: 1,
            column: 1,
            end_column: 2,
            help: vec![],
            full: String::new(),
        };
        assert_eq!(game.meet_errors(&[problem.clone(), problem.clone()]), ["E0384"]);
        assert!(game.meet_errors(&[problem]).is_empty());
        assert_eq!((game.save.shards, game.save.errors["E0384"]), (1, 2));
    }
}
