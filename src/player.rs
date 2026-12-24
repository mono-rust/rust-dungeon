//! The player folder: everything you have, in one folder that's easy to find.
//!
//! ```text
//! Rust Dungeon/          in your home folder, on every system
//!   READ ME.txt          what this is, and how to make a backup
//!   save.json            your adventure
//!   sound.json           how loud you like it
//!   backups/automatic/   the game makes these by itself, and throws the oldest ones away
//!   backups/yours/       the ones that you asked for. They stay
//! ```
//!
//! An adventure is hours of somebody's life, so three rules hold everywhere in this file. Nothing
//! is ever written over a file that couldn't be read. Before something big changes, there's a copy.
//! And when something goes wrong, the game says so.

use crate::game::{Game, Save};
use crate::rank;
use serde_json::Value;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The shape of the save file. It only goes up when an older game couldn't make sense of it.
pub const FORMAT: u32 = 1;

/// How many of its own backups the game keeps.
const KEEP: usize = 12;

const READ_ME: &str = "\
RUST DUNGEON: YOUR PLAYER FOLDER

Everything you have in the game is in here: your floors, moves, gear, stars,
rank, code, and the time you've played.

  save.json    your adventure
  sound.json   how loud you like it
  backups      older copies of save.json. The game makes some by itself,
               and you can make your own on the first screen

TO MAKE A BACKUP
  1. Quit the game.
  2. Copy this whole folder to a safe place: a USB stick, a cloud, another computer.

TO PUT IT BACK, OR TO MOVE TO ANOTHER COMPUTER
  1. Quit the game.
  2. If there's a \"Rust Dungeon\" in your home folder already, give that one another
     name, such as \"Rust Dungeon old\".
  3. Put your copy there, and call it \"Rust Dungeon\".
     On Windows, that's C:\\Users\\<your name>\\Rust Dungeon
     On Linux and macOS, it's ~/Rust Dungeon
  4. Start the game. You're where you were.

You can also put a single save.json into \"backups\". Then the game shows it on the
first screen, under \"Your player folder\", and you can go on from there.
";

fn var(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from)
}

/// Where the player folder is: `Rust Dungeon` in your home folder, or whatever `RUST_DUNGEON_HOME` says.
pub fn folder() -> Option<PathBuf> {
    let home = || var(if cfg!(windows) { "USERPROFILE" } else { "HOME" });
    var("RUST_DUNGEON_HOME").or_else(|| Some(home()?.join("Rust Dungeon")))
}

/// Where the save was before there was a player folder. Rather hidden, on all three systems.
fn old_folder() -> Option<PathBuf> {
    if var("RUST_DUNGEON_HOME").is_some() {
        return None;
    }
    let base = if cfg!(windows) {
        var("APPDATA")
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|h| h.join("Library/Application Support"))
    } else {
        var("XDG_DATA_HOME").or_else(|| var("HOME").map(|h| h.join(".local/share")))
    };
    Some(base?.join("rust-dungeon"))
}

/// Gets the player folder ready and gives back where the save file is in there.
pub fn prepare() -> Option<PathBuf> {
    let folder = folder()?;
    if let Some(old) = old_folder() {
        move_in(&old, &folder);
    }
    welcome(&folder);
    Some(folder.join("save.json"))
}

/// Brings an adventure from the old place over. It's copied, so the old one stays as it is.
fn move_in(old: &Path, new: &Path) {
    if new.join("save.json").exists() || !old.join("save.json").exists() || std::fs::create_dir_all(new).is_err() {
        return;
    }
    // The save goes last: once it's there, everything is.
    for name in ["sound.json", "save.json"] {
        let part = new.join(format!("{name}.part"));
        if std::fs::copy(old.join(name), &part).is_ok() {
            let _ = std::fs::rename(&part, new.join(name));
        }
    }
}

/// Puts the note into the folder that says what it is.
fn welcome(folder: &Path) {
    let note = folder.join("READ ME.txt");
    // Old editors on Windows want their own kind of line ends.
    let text = if cfg!(windows) { READ_ME.replace('\n', "\r\n") } else { READ_ME.into() };
    let is_ours = |there: &str| there.starts_with("RUST DUNGEON: YOUR PLAYER FOLDER") && there != text;
    // Not there yet, or from an older version of the game.
    if std::fs::read_to_string(&note).map_or(!note.exists(), |there| is_ours(&there)) && std::fs::create_dir_all(folder).is_ok() {
        let _ = std::fs::write(note, text);
    }
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_secs())
}

/// Writes a file so that there's always a whole one: first next to it, then into its place.
pub fn write_whole(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let fresh = path.with_extension("new");
    let mut file = std::fs::File::create(&fresh)?;
    file.write_all(text.as_bytes())?;
    // Until here it may only be in memory. If the power goes, that's not enough.
    file.sync_all()?;
    drop(file);
    // On Windows, somebody may have the file open for a moment: a virus scanner, or a cloud.
    let mut tries = 0;
    loop {
        match std::fs::rename(&fresh, path) {
            Err(_) if tries < 5 => {
                tries += 1;
                std::thread::sleep(Duration::from_millis(30 * tries));
            }
            done => return done,
        }
    }
}

/// An adventure as it came out of a file.
#[derive(Debug, Default)]
pub struct Opened {
    pub save: Save,
    /// What went wrong on the way, in a sentence for the first screen.
    pub notice: Option<String>,
}

enum Read {
    Whole(Save),
    /// Some parts made no sense, and these are their names.
    Partly(Save, Vec<String>),
    Garbage,
}

/// Reads a save. If a part of it makes no sense, only that part is lost, and not the whole adventure.
fn read(text: &str) -> Read {
    // Some editors put a mark in front of a file.
    let text = text.trim_start_matches('\u{feff}');
    let Ok(Value::Object(all)) = serde_json::from_str::<Value>(text) else { return Read::Garbage };
    // Any file with curly brackets would do, but a save has some of these in it.
    if !["hp", "read", "runes", "dungeon"].iter().any(|key| all.contains_key(*key)) {
        return Read::Garbage;
    }
    if let Ok(save) = serde_json::from_str(text) {
        return Read::Whole(save);
    }
    let one = |key: &String, value: &Value| Value::Object([(key.clone(), value.clone())].into_iter().collect());
    let (good, bad): (Vec<_>, Vec<_>) = all.into_iter().partition(|(key, value)| serde_json::from_value::<Save>(one(key, value)).is_ok());
    match serde_json::from_value(Value::Object(good.into_iter().collect())) {
        Ok(save) => Read::Partly(save, bad.into_iter().map(|(key, _)| key).collect()),
        Err(_) => Read::Garbage,
    }
}

/// Your adventure, or a new one. `Err` means that the file is there and nobody lets us read it: then
/// the game must not start, or it would write a new adventure over the old one.
pub fn open(path: &Path) -> Result<Opened, String> {
    let read_file = |path: &Path| -> std::io::Result<String> { Ok(String::from_utf8_lossy(&std::fs::read(path)?).into_owned()) };
    let text = match read_file(path) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => {
            let place = path.display();
            return Err(format!("Your adventure is at {place}, but I'm not allowed to read it: {e}. I haven't changed anything. Perhaps another program has it open. Close that one and start me again."));
        }
    };
    // The game was stopped after it wrote the new file, and before that one was in its place.
    let fresh = path.with_extension("new");
    let newer = read_file(&fresh).ok().and_then(|text| match read(&text) {
        Read::Whole(save) => Some(save),
        _ => None,
    });
    match text.as_deref().map(read) {
        Some(Read::Whole(save)) => match newer {
            Some(newer) if newer.saved_at > save.saved_at => Ok(Opened { save: newer, notice: None }),
            _ => Ok(Opened { save, notice: None }),
        },
        Some(Read::Partly(save, lost)) => {
            let name = put_aside(path);
            let lost: Vec<&str> = lost.iter().map(|key| in_words(key)).collect();
            let lost = lost.join(", ");
            let notice = format!("One part of your saved game made no sense to me: {lost}. So I made that part new, and everything else is here. I've kept the file as it was: it's called {name}.");
            Ok(Opened { save, notice: Some(notice) })
        }
        found => {
            let gone = found.is_none();
            let name = if gone { String::new() } else { put_aside(path) };
            if let Some(save) = newer {
                return Ok(Opened { save, notice: None });
            }
            let Some((save, copy)) = path.parent().and_then(|folder| backups(folder).into_iter().next()).and_then(|copy| Some((load(&copy.path)?, copy))) else {
                let notice = (!gone).then(|| format!("I couldn't read your saved game, and there's no backup. I've kept the file: it's called {name} now."));
                return Ok(Opened { save: Save::default(), notice });
            };
            let what = copy.what();
            let notice = if gone { format!("Your save file was gone, so I took the newest backup: {what}.") } else { format!("Your saved game was damaged, so I took the newest backup: {what}. The damaged one is called {name}.") };
            Ok(Opened { save, notice: Some(notice) })
        }
    }
}

/// What the parts of a save are called in the game.
fn in_words(key: &str) -> &str {
    match key {
        "dungeon" => "the map of your floor",
        "runes" => "your moves",
        "bag" => "what's in your bag",
        "blade" => "your blade",
        "blade_code" => "the code of your blade",
        "spells" => "your code",
        "read" => "your lessons",
        "beaten" => "who you've beaten",
        "meetings" => "which problem each monster has for you",
        "gear" | "worn" => "your gear",
        "pages" => "the diary",
        "played" => "your playtime",
        "hp" | "max_hp" => "your health",
        "cleared" => "which floors you've finished",
        other => other,
    }
}

/// Gives a file that can't be read another name, and says which one. It's never written over.
fn put_aside(path: &Path) -> String {
    let aside = (1..).map(|n| path.with_extension(format!("broken-{n}.json"))).find(|p| !p.exists()).expect("there's always a next number");
    if std::fs::rename(path, &aside).is_err() {
        let _ = std::fs::copy(path, &aside);
    }
    aside.file_name().unwrap_or_default().to_string_lossy().to_string()
}

fn load(path: &Path) -> Option<Save> {
    match read(&String::from_utf8_lossy(&std::fs::read(path).ok()?)) {
        Read::Whole(save) | Read::Partly(save, _) => Some(save),
        Read::Garbage => None,
    }
}

/// One of the copies in `backups`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Backup {
    pub path: PathBuf,
    pub floor: usize,
    /// Seconds played, without the bit after the dot.
    pub played: u64,
    pub gear: usize,
    /// When it was written, in seconds since 1970.
    pub at: u64,
    /// The game made it by itself, and will throw it away one day.
    pub automatic: bool,
}

impl Backup {
    pub fn what(&self) -> String {
        format!("floor {}, {} played", self.floor, rank::time(self.played as f64))
    }

    pub fn age(&self) -> String {
        let ago = |n: u64, unit: &str| format!("{n} {unit}{} ago", if n == 1 { "" } else { "s" });
        match now().saturating_sub(self.at) {
            0..90 => "just now".into(),
            s @ 90..5400 => ago(s.div_ceil(60), "minute"),
            s @ 5400..129_600 => ago((s + 1800) / 3600, "hour"),
            s => ago((s + 43_200) / 86_400, "day"),
        }
    }
}

/// All copies in `backups`, newest first. Whatever you put in there counts too, also a whole folder.
pub fn backups(folder: &Path) -> Vec<Backup> {
    fn collect(folder: &Path, deep: usize, all: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(folder) else { return };
        for path in entries.flatten().map(|e| e.path()) {
            if path.is_dir() && deep > 0 {
                collect(&path, deep - 1, all);
            } else if path.extension().is_some_and(|e| e == "json") && all.len() < 300 {
                all.push(path);
            }
        }
    }
    let mut paths = Vec::new();
    collect(&folder.join("backups"), 3, &mut paths);
    let automatic = folder.join("backups").join("automatic");
    let mut copies: Vec<Backup> = paths
        .into_iter()
        .filter_map(|path| {
            let save = load(&path)?;
            let written = || std::fs::metadata(&path).ok()?.modified().ok()?.duration_since(UNIX_EPOCH).ok().map(|t| t.as_secs());
            let at = if save.saved_at > 0 { save.saved_at } else { written().unwrap_or(0) };
            let floor = save.dungeon.as_ref()?.floor;
            Some(Backup { floor, played: save.played as u64, gear: save.gear.len(), at, automatic: path.starts_with(&automatic), path })
        })
        .collect();
    copies.sort_by(|a, b| (b.at, b.played, &b.path).cmp(&(a.at, a.played, &a.path)));
    copies
}

/// Whose backup it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum By {
    Game,
    You,
}

/// Whether nothing has happened between these two saves.
fn is_the_same(a: &str, b: &str) -> bool {
    let [a, b] = [a, b].map(|text| {
        let mut all: Value = serde_json::from_str(text).unwrap_or_default();
        all.as_object_mut().map(|all| ["saved_at", "played"].map(|key| all.remove(key)));
        all
    });
    a == b
}

/// The names that a copy of this adventure could have: `floor 5, 3h 10m.json`, then `floor 5, 3h 10m (2).json`...
fn names(folder: &Path, save: &Save, by: By) -> Option<impl Iterator<Item = PathBuf> + use<>> {
    let dungeon = save.dungeon.as_ref()?;
    let kind = folder.join("backups").join(if by == By::You { "yours" } else { "automatic" });
    let (hours, minutes) = (save.played as u64 / 3600, save.played as u64 / 60 % 60);
    let name = format!("floor {}, {hours}h {minutes:02}m", dungeon.floor);
    Some((1..).map(move |n| kind.join(if n == 1 { format!("{name}.json") } else { format!("{name} ({n}).json") })))
}

/// The first of them that's free.
fn place_for(folder: &Path, save: &Save, by: By) -> Option<PathBuf> {
    names(folder, save, by)?.find(|path| !path.exists())
}

/// Puts a copy of this adventure into `backups`. There's none for one that hasn't begun.
pub fn back_up(folder: &Path, save: &Save, by: By) -> Result<Option<PathBuf>, String> {
    let Some(mut names) = names(folder, save, by) else { return Ok(None) };
    let text = serde_json::to_string(save).map_err(|e| e.to_string())?;
    let path = loop {
        let path = names.next().expect("there's always a next number");
        match std::fs::read_to_string(&path) {
            Ok(there) if is_the_same(&there, &text) => return Ok(Some(path)),
            Ok(_) => {}
            Err(_) => break path,
        }
    };
    write_whole(&path, &text).map_err(|e| e.to_string())?;
    if by == By::Game {
        tidy(folder);
    }
    Ok(Some(path))
}

/// Throws away the oldest of the game's own backups, and never the one in which you had played the longest.
fn tidy(folder: &Path) {
    let own: Vec<Backup> = backups(folder).into_iter().filter(|c| c.automatic).collect();
    let longest = own.iter().map(|c| c.played).max().unwrap_or(0);
    for copy in own.iter().skip(KEEP).filter(|c| c.played < longest) {
        let _ = std::fs::remove_file(&copy.path);
    }
}

/// How a file looked when we last had it in our hands. If it looks different, somebody else was there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seen {
    size: u64,
    at: Option<SystemTime>,
}

pub fn look(path: &Path) -> Option<Seen> {
    let about = std::fs::metadata(path).ok()?;
    Some(Seen { size: about.len(), at: about.modified().ok() })
}

impl Game {
    /// The player folder of this game. `None` in tests.
    pub fn folder(&self) -> Option<&Path> {
        self.path.as_deref()?.parent()
    }

    /// Has somebody put another adventure where ours was? It counts only when all of it is there, and when it isn't
    /// what we last wrote: a cloud, for example, likes to touch files without changing them.
    pub fn another_save(&mut self) -> Option<Save> {
        let path = self.path.clone()?;
        let now = look(&path);
        if now == self.seen {
            return None;
        }
        let text = std::fs::read_to_string(&path).ok()?;
        if text == self.known {
            self.seen = now;
            return None;
        }
        load(&path)
    }

    /// Has anything happened that isn't in a file yet?
    fn has_news(&self) -> bool {
        serde_json::to_string(&self.save).is_ok_and(|text| !is_the_same(&text, &self.stored))
    }

    /// Writes the save file. If that doesn't work, `trouble` says why.
    pub fn store(&mut self) {
        let Some(path) = self.path.clone() else { return };
        if self.aside.is_none() && self.another_save().is_some() {
            // Whoever puts a file there wants to go on with that one. So it stays, and this adventure moves over
            // to the backups. If nothing has happened in it, there's nothing to move.
            if !self.has_news() {
                return;
            }
            let Some(own) = path.parent().and_then(|folder| place_for(folder, &self.save, By::You)) else { return };
            self.aside = Some(own);
            self.tell("Somebody put another save into your player folder. I leave it alone, and it opens when you start the game the next time. This adventure goes into your backups from now on.");
        }
        self.save.format = FORMAT.max(self.save.format);
        self.save.saved_at = now();
        let place = self.aside.clone().unwrap_or(path.clone());
        if self.aside.is_none() && look(&path).is_some_and(|there| Some(there) != self.seen) && std::fs::read_to_string(&path).is_ok_and(|text| text != self.known) {
            // There's something that isn't a save. We need the place, but it isn't ours to throw away.
            put_aside(&path);
        }
        let text = serde_json::to_string(&self.save).map_err(|e| e.to_string());
        let done = text.and_then(|text| write_whole(&place, &text).map(|()| text).map_err(|e| e.to_string()));
        match done {
            Ok(text) => {
                self.trouble = None;
                if self.aside.is_none() {
                    self.seen = look(&path);
                    self.known.clone_from(&text);
                }
                self.stored = text;
            }
            Err(e) => {
                if self.trouble.is_none() {
                    self.tell(format!("I can't save your adventure: {e}"));
                }
                self.trouble = Some(e);
            }
        }
    }

    /// On the first screen nobody's in the middle of anything, so another save is simply opened.
    pub fn open_another_save(&mut self) {
        let Some(save) = self.another_save() else { return };
        if self.has_news() && self.back_up(By::You).is_err() {
            return;
        }
        let Some(path) = self.path.clone() else { return };
        self.save = save;
        self.known = std::fs::read_to_string(&path).unwrap_or_default();
        self.seen = look(&path);
        self.aside = None;
        self.make_it_fit();
        self.stored = serde_json::to_string(&self.save).unwrap_or_default();
        self.news.clear();
        let what = self.save.dungeon.as_ref().map_or("a new adventure".into(), |d| format!("floor {}, {} played", d.floor, rank::time(self.save.played)));
        self.notice = Some(format!("There's another save in your player folder now, so I've opened that one: {what}."));
    }

    /// What to say in the terminal when the game is over and another save has taken this one's place.
    pub fn where_it_went(&self) -> Option<String> {
        let own = self.aside.as_ref()?;
        Some(format!("Somebody put another save into your player folder while you were playing. It's still there, and the game opens it the next time.\nWhat you've just played is in your backups: {}", own.display()))
    }

    /// A copy of how things are right now.
    pub fn back_up(&self, by: By) -> Result<Option<PathBuf>, String> {
        self.folder().map_or(Ok(None), |folder| back_up(folder, &self.save, by))
    }

    /// When the game starts: a copy, if you've played since the last one.
    pub(crate) fn back_up_at_the_start(&self) {
        let Some(folder) = self.folder() else { return };
        let newest = backups(folder).iter().filter(|c| c.automatic).map(|c| (c.played, c.floor)).next();
        let this = self.save.dungeon.as_ref().map(|d| (self.save.played as u64, d.floor));
        if this.is_some() && this != newest {
            let _ = self.back_up(By::Game);
        }
    }

    /// Goes on from a backup. What you have now gets a copy first, and without that nothing happens.
    pub fn go_back_to(&mut self, copy: &Backup) -> Result<(), String> {
        let save = load(&copy.path).ok_or("I can't read that one any more.")?;
        self.back_up(By::You)?;
        let before = std::mem::replace(&mut self.save, save);
        self.make_it_fit();
        self.news.clear();
        // You've decided what to go on with, so this one is the save now, whoever put another one there.
        if self.another_save().is_some_and(|other| self.folder().is_some_and(|folder| back_up(folder, &other, By::You).is_err())) {
            self.save = before;
            return Err("There's another save in your player folder, and I can't make a backup of it.".into());
        }
        self.aside = None;
        if let Some(path) = &self.path {
            (self.seen, self.known) = (look(path), std::fs::read_to_string(path).unwrap_or_default());
        }
        self.store();
        if let Some(e) = self.trouble.clone() {
            self.save = before;
            return Err(e);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Stars;
    use crate::rng::Rng;

    /// A folder of its own for each test, gone at the end.
    struct Temporary(PathBuf);

    impl Temporary {
        fn new(name: &str) -> Self {
            let folder = std::env::temp_dir().join(format!("rust-dungeon-player-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&folder);
            std::fs::create_dir_all(&folder).unwrap();
            Self(folder)
        }

        fn save(&self) -> PathBuf {
            self.0.join("save.json")
        }

        fn game(&self) -> Game {
            Game::new(Some(self.save()), Rng::new(1)).unwrap()
        }

        /// Somebody who has beaten the first monster on this floor, and has a hat.
        fn begun(&self, floor: usize) -> Game {
            let mut game = self.game();
            game.save.hero = "her".into();
            game.save.gear.push("straw-hat".into());
            game.enter_floor(floor);
            let fight = game.floors[floor - 1].fights[0].clone();
            game.win_fight(&fight, Stars { alone: true, sharp: false });
            game
        }
    }

    impl Drop for Temporary {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn copy_folder(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for entry in std::fs::read_dir(from).unwrap().flatten() {
            let to = to.join(entry.file_name());
            if entry.path().is_dir() {
                copy_folder(&entry.path(), &to);
            } else {
                std::fs::copy(entry.path(), to).unwrap();
            }
        }
    }

    /// These four files were written by the game as it was back then: the day it had two floors, four, six, and seven.
    /// Whatever changes, they have to open, with everything that's in them.
    #[test]
    fn saves_from_older_versions_open() {
        let saves = [
            (2, include_str!("../tests/saves/floor-2.json")),
            (4, include_str!("../tests/saves/floor-4.json")),
            (6, include_str!("../tests/saves/floor-6.json")),
            (7, include_str!("../tests/saves/floor-7.json")),
        ];
        for (floor, text) in saves {
            let here = Temporary::new(&format!("since-{floor}"));
            std::fs::write(here.save(), text).unwrap();
            let there: Value = serde_json::from_str(text).unwrap();
            let mut game = here.game();
            assert!(game.notice.is_none(), "floor {floor}: {:?}", game.notice);
            game.store();
            let now: Value = serde_json::from_str(&std::fs::read_to_string(here.save()).unwrap()).unwrap();
            for (key, value) in there.as_object().unwrap() {
                match key.as_str() {
                    // Strays may have moved in, and the rest of the map is as it was.
                    "dungeon" => {
                        assert_eq!(now[key]["floor"], floor);
                        assert_eq!(now[key]["tiles"], value["tiles"]);
                        assert_eq!(now[key]["hero"], value["hero"]);
                        assert!(value["things"].as_array().unwrap().iter().all(|thing| now[key]["things"].as_array().unwrap().contains(thing)));
                    }
                    "saved_at" | "format" => {}
                    _ => assert_eq!(&now[key], value, "floor {floor}: {key}"),
                }
            }
            assert_eq!(game.save.shards, 7);
            assert_eq!(backups(&here.0).len(), 1, "and there's a backup at once");
        }
    }

    /// What you do with a backup: copy the folder, lose everything, put the copy back.
    #[test]
    fn a_copy_of_the_folder_brings_everything_back() {
        let (here, stick) = (Temporary::new("here"), Temporary::new("stick"));
        let mut game = here.begun(2);
        game.save.pad = "let x = 1;".into();
        game.store();
        let before = serde_json::to_value(&game.save).unwrap();
        copy_folder(&here.0, &stick.0);
        drop(game);
        std::fs::remove_dir_all(&here.0).unwrap();
        assert!(here.game().save.dungeon.is_none(), "all gone");
        copy_folder(&stick.0, &here.0);
        let game = here.game();
        assert_eq!(serde_json::to_value(&game.save).unwrap(), before);
        assert!(game.notice.is_none());
    }

    #[test]
    fn an_adventure_from_the_old_place_moves_in() {
        let (old, new) = (Temporary::new("old"), Temporary::new("new"));
        old.begun(3);
        std::fs::write(old.0.join("sound.json"), "{}").unwrap();
        let there = std::fs::read(old.save()).unwrap();
        move_in(&old.0, &new.0);
        assert_eq!(std::fs::read(old.save()).unwrap(), there, "the old one stays as it is");
        assert!(new.0.join("sound.json").exists());
        let mut game = new.game();
        assert_eq!(game.save.dungeon.as_ref().unwrap().floor, 3);
        assert_eq!(game.save.gear, ["straw-hat"]);
        // And it only happens once: what you've done since isn't written over.
        game.save.shards = 99;
        game.store();
        move_in(&old.0, &new.0);
        assert_eq!(new.game().save.shards, 99);
        welcome(&new.0);
        assert!(std::fs::read_to_string(new.0.join("READ ME.txt")).unwrap().contains("TO MAKE A BACKUP"));
    }

    /// The power went, a disk is dying, somebody typed into it: whatever it is, you go on from the newest backup.
    #[test]
    fn a_damaged_save_gives_way_to_the_newest_backup() {
        for (n, damage) in ["", "{\"hp\": 30, \"runes\": [[\"le", "\0\0\0\0", "[1, 2]", "{\"name\": \"rust-dungeon\"}"].iter().enumerate() {
            let here = Temporary::new(&format!("damaged-{n}"));
            here.begun(2);
            // The next start makes a backup.
            here.game();
            std::fs::write(here.save(), damage).unwrap();
            let game = here.game();
            let notice = game.notice.as_ref().unwrap();
            assert!(notice.contains("floor 2") && notice.contains("save.broken-1.json"), "{notice}");
            assert_eq!((game.save.dungeon.as_ref().unwrap().floor, game.save.gear.len()), (2, 1));
            assert_eq!(std::fs::read_to_string(here.0.join("save.broken-1.json")).unwrap(), *damage, "it's kept");
            let mut game = game;
            game.store();
            assert!(here.game().notice.is_none(), "and after that, all is well");
        }
    }

    #[test]
    fn a_save_that_is_gone_comes_back_from_the_backup() {
        let here = Temporary::new("gone");
        here.begun(1);
        here.game();
        std::fs::remove_file(here.save()).unwrap();
        let game = here.game();
        assert!(game.notice.as_ref().unwrap().contains("was gone"));
        assert!(game.knows("let"));
    }

    #[test]
    fn one_broken_part_costs_only_that_part() {
        let here = Temporary::new("part");
        here.begun(4);
        let mut save: Value = serde_json::from_str(&std::fs::read_to_string(here.save()).unwrap()).unwrap();
        save["shards"] = "many".into();
        save["dungeon"]["things"] = serde_json::json!([{ "what": { "Teapot": 3 }, "at": [1, 1] }]);
        save["cleared"] = serde_json::json!([1, 2, 3]);
        std::fs::write(here.save(), save.to_string()).unwrap();
        let game = here.game();
        assert!(game.notice.as_ref().unwrap().contains("the map of your floor, shards"), "{:?}", game.notice);
        assert_eq!(game.save.gear, ["straw-hat"]);
        assert_eq!(game.save.shards, 0);
        let dungeon = game.save.dungeon.as_ref().unwrap();
        assert_eq!(dungeon.floor, 4, "a new map of the same floor");
        let beaten = game.floors[3].fights[0].id.clone();
        assert!(dungeon.find(&crate::dungeon::What::Fight(beaten)).is_none(), "whoever was beaten stays beaten");
    }

    #[test]
    fn half_a_map_is_drawn_again() {
        let here = Temporary::new("map");
        here.begun(2);
        let mut save: Value = serde_json::from_str(&std::fs::read_to_string(here.save()).unwrap()).unwrap();
        save["dungeon"]["tiles"] = serde_json::json!(["Rock", "Floor"]);
        std::fs::write(here.save(), save.to_string()).unwrap();
        assert!(here.game().save.dungeon.as_ref().unwrap().is_sound());
        save["dungeon"]["floor"] = 99.into();
        std::fs::write(here.save(), save.to_string()).unwrap();
        let game = here.game();
        assert_eq!(game.save.dungeon.as_ref().unwrap().floor, game.floors.len());
    }

    /// Two computers, and only one of them has the newest version.
    #[test]
    fn what_a_newer_version_wrote_is_kept() {
        let here = Temporary::new("newer");
        here.begun(1);
        let mut save: Value = serde_json::from_str(&std::fs::read_to_string(here.save()).unwrap()).unwrap();
        save["pets"] = serde_json::json!({ "goose": 2 });
        save["format"] = 7.into();
        std::fs::write(here.save(), save.to_string()).unwrap();
        let mut game = here.game();
        game.store();
        let after: Value = serde_json::from_str(&std::fs::read_to_string(here.save()).unwrap()).unwrap();
        assert_eq!((&after["pets"]["goose"], &after["format"]), (&2.into(), &7.into()));
    }

    #[test]
    fn a_file_put_there_while_you_play_is_not_lost() {
        let (here, other) = (Temporary::new("busy"), Temporary::new("other"));
        let mut game = here.begun(1);
        other.begun(5);
        std::fs::copy(other.save(), here.save()).unwrap();
        game.save.shards = 9;
        game.store();
        assert!(game.news.iter().any(|line| line.contains("I leave it alone")), "{:?}", game.news);
        assert_eq!(load(&here.save()).unwrap().dungeon.unwrap().floor, 5, "it's still there");
        for n in 10..20 {
            game.save.shards = n;
            game.save.played += 100.0;
            game.store();
        }
        let kept: Vec<Backup> = backups(&here.0).into_iter().filter(|c| !c.automatic).collect();
        assert_eq!(kept.len(), 1, "one file, however often it's saved: {kept:?}");
        assert_eq!(load(&kept[0].path).unwrap().shards, 19);
        assert!(game.where_it_went().is_some());
        assert_eq!(here.game().save.dungeon.unwrap().floor, 5, "and the next time, it's the one you put there");
    }

    /// Two windows, or a copy put back while the game sits on its first screen.
    #[test]
    fn whoever_has_done_nothing_overwrites_nothing() {
        let here = Temporary::new("idle");
        here.begun(1);
        let mut idle = here.game();
        let mut busy = here.game();
        busy.save.shards = 77;
        busy.store();
        idle.save.played += 5.0;
        idle.store();
        assert_eq!(load(&here.save()).unwrap().shards, 77);
        assert!(idle.where_it_went().is_none() && idle.news.is_empty(), "there's nothing to say");
        idle.open_another_save();
        assert_eq!(idle.save.shards, 77, "the first screen opens it at once");
        assert!(idle.notice.is_some());
        assert_eq!(backups(&here.0).iter().filter(|c| !c.automatic).count(), 0);

        // Somebody only touched the file. That's no news.
        idle.notice = None;
        std::fs::write(here.save(), std::fs::read(here.save()).unwrap()).unwrap();
        idle.open_another_save();
        assert!(idle.notice.is_none());

        // And half a file isn't a save. It may still be on its way.
        std::fs::write(here.save(), "{\"hp\": 3").unwrap();
        idle.open_another_save();
        assert_eq!(idle.save.shards, 77);
        idle.store();
        assert_eq!(load(&here.save()).unwrap().shards, 77);
        assert_eq!(std::fs::read_to_string(here.0.join("save.broken-1.json")).unwrap(), "{\"hp\": 3", "nothing is thrown away");
    }

    #[test]
    fn going_back_keeps_what_you_have_now() {
        let here = Temporary::new("back");
        let mut game = here.begun(1);
        let first = game.back_up(By::You).unwrap().unwrap();
        assert_eq!(game.back_up(By::You).unwrap().unwrap(), first, "the same thing twice is one backup");
        game.save.played = 7300.0;
        game.enter_floor(3);
        let all = backups(&here.0);
        assert_eq!(all.len(), 1);
        game.go_back_to(&all[0]).unwrap();
        assert_eq!(game.save.dungeon.as_ref().unwrap().floor, 1);
        assert_eq!(here.game().save.dungeon.as_ref().unwrap().floor, 1, "in the file too");
        let now = backups(&here.0).into_iter().find(|c| c.floor == 3).unwrap();
        assert_eq!(now.what(), "floor 3, 2 h 1 min played");
        game.go_back_to(&now).unwrap();
        assert_eq!(game.save.dungeon.as_ref().unwrap().floor, 3);
    }

    #[test]
    fn the_games_own_backups_do_not_pile_up() {
        let here = Temporary::new("pile");
        let mut game = here.begun(1);
        let yours = game.back_up(By::You).unwrap().unwrap();
        for n in 0..30 {
            // The third one was a long evening. After that, somebody went back to an earlier one.
            game.save.played = if n == 3 { 90_000.0 } else { n as f64 * 60.0 };
            game.save.saved_at = 1000 + n;
            game.back_up(By::Game).unwrap();
        }
        let own: Vec<Backup> = backups(&here.0).into_iter().filter(|c| c.automatic).collect();
        assert_eq!(own.len(), KEEP + 1);
        assert_eq!(own[0].played, 29 * 60, "the newest");
        assert_eq!(own[KEEP].played, 90_000, "and the longest");
        assert!(yours.exists(), "yours are never touched");
    }

    /// The new file was written, and then the power went.
    #[test]
    fn a_new_file_that_never_got_into_place_counts() {
        let here = Temporary::new("halfway");
        let mut game = here.begun(1);
        let before = std::fs::read(here.save()).unwrap();
        game.save.shards = 41;
        game.store();
        let newer = std::fs::read_to_string(here.save()).unwrap().replace(&format!("\"saved_at\":{}", game.save.saved_at), &format!("\"saved_at\":{}", game.save.saved_at + 5));
        std::fs::write(here.save().with_extension("new"), &newer).unwrap();
        std::fs::write(here.save(), before).unwrap();
        assert_eq!(here.game().save.shards, 41);
        std::fs::write(here.save().with_extension("new"), &newer[..200]).unwrap();
        assert_eq!(here.game().save.shards, 0, "but not half of one");
    }

    #[test]
    fn when_saving_fails_you_hear_about_it() {
        let here = Temporary::new("full");
        let mut game = here.begun(1);
        let blocked = here.0.join("a file and not a folder");
        std::fs::write(&blocked, "").unwrap();
        let path = game.path.replace(blocked.join("save.json"));
        game.store();
        game.store();
        assert!(game.trouble.is_some());
        assert_eq!(game.news.iter().filter(|line| line.contains("can't save")).count(), 1, "once is enough");
        game.path = path;
        game.store();
        assert!(game.trouble.is_none());
    }

    #[test]
    fn a_file_we_may_not_read_is_left_alone() {
        let here = Temporary::new("locked");
        // A folder with the name of the file: nobody can read that as a text.
        std::fs::create_dir(here.save()).unwrap();
        let e = Game::new(Some(here.save()), Rng::new(1)).err().unwrap();
        assert!(e.contains("I haven't changed anything"), "{e}");
        assert!(here.save().is_dir());
    }
}
