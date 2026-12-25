//! Answers you wrote somewhere else: in your own editor, in a file or a whole project.
//!
//! You tell the game where it is and hand it in. Only then does the game read it, once. It never
//! watches your files and never changes one. The only thing it writes is a new file with the
//! starting code, when you ask for it and nothing is there yet.

use crate::content::{Fight, Turn};
use crate::gear;
use crate::judge;
use crate::tokens::{self, Kind, tokenize};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Something you handed in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Submission {
    /// The file the monster looks at, exactly as you wrote it.
    pub yours: String,
    /// The same, made ready for the judge. Its lines are your lines.
    pub code: String,
    /// The files that belong to it: (path next to the first one, text).
    pub files: Vec<(String, String)>,
    /// What the first one is called, for the screen.
    pub name: String,
}

const MOST_FILES: usize = 200;
const MOST_BYTES: u64 = 1_000_000;

/// What you typed, dropped or pasted, as a path. Terminals put quotes or backslashes around
/// names with spaces, and `~` is your home.
pub fn path(text: &str) -> PathBuf {
    let text = text.trim();
    let quoted = ['"', '\''].iter().find_map(|q| text.strip_prefix(*q)?.strip_suffix(*q));
    let text = match quoted {
        Some(inside) => inside.to_string(),
        None if cfg!(windows) => text.to_string(),
        None => text.replace("\\ ", " "),
    };
    let text = text.strip_prefix("file://").unwrap_or(&text).to_string();
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from);
    match (text.strip_prefix('~'), home) {
        (Some(""), Some(home)) => home,
        (Some(rest), Some(home)) if rest.starts_with(['/', '\\']) => home.join(&rest[1..]),
        _ => PathBuf::from(text),
    }
}

/// Completes the last part of a path, as far as there's only one way to go on.
pub fn complete(text: &str) -> String {
    let full = path(text);
    let (folder, start) = if text.ends_with(['/', '\\']) || text.is_empty() {
        (full.clone(), String::new())
    } else {
        let name = full.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        (full.parent().map(Path::to_path_buf).unwrap_or_default(), name)
    };
    let folder = if folder.as_os_str().is_empty() { PathBuf::from(".") } else { folder };
    let Ok(entries) = std::fs::read_dir(folder) else { return text.to_string() };
    let mut names: Vec<String> = entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            let is_folder = e.path().is_dir();
            let fits = name.starts_with(&start) && (start.starts_with('.') || !name.starts_with('.'));
            (fits && (is_folder || name.ends_with(".rs"))).then(|| if is_folder { name + "/" } else { name })
        })
        .collect();
    names.sort();
    let Some(first) = names.first() else { return text.to_string() };
    let same = names.iter().fold(first.chars().count(), |n, name| {
        first.chars().zip(name.chars()).take_while(|(a, b)| a == b).count().min(n)
    });
    let kept = &text[..text.len() - start.len().min(text.len())];
    let more: String = first.chars().take(same).collect();
    if more.chars().count() < start.chars().count() { text.to_string() } else { format!("{kept}{more}") }
}

/// The functions a monster expects from you.
pub fn wanted(fight: &Fight) -> Vec<String> {
    functions(&fight.start)
}

/// The names of all functions in a piece of code.
pub fn functions(src: &str) -> Vec<String> {
    let tokens: Vec<_> = tokenize(src).into_iter().filter(|t| t.kind != Kind::Space && t.kind != Kind::Comment).collect();
    tokens
        .windows(2)
        .filter(|pair| &src[pair[0].start..pair[0].end] == "fn" && pair[1].kind != Kind::Sign)
        .map(|pair| src[pair[1].start..pair[1].end].to_string())
        .collect()
}

/// Reads what you hand in. The error says what's wrong with it, in plain words.
pub fn read(text: &str, fight: &Fight) -> Result<Submission, String> {
    if text.trim().is_empty() {
        return Err("Type where your file or folder is first.".into());
    }
    let start = path(text);
    let info = std::fs::metadata(&start).map_err(|_| format!("There's nothing at `{}`.", start.display()))?;
    let wanted = wanted(fight);
    let submission = if info.is_dir() {
        read_folder(&start, &wanted, fight)?
    } else {
        if start.extension().is_none_or(|e| e != "rs") {
            return Err(format!("`{}` isn't a Rust file. Its name should end with `.rs`.", start.display()));
        }
        let name = start.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        {
            let yours = read_file(&start)?;
            Submission { code: ready(&yours, fight), yours, files: Vec::new(), name }
        }
    };
    let everything = submission.files.iter().map(|(_, t)| t.as_str()).chain([submission.code.as_str()]);
    let known: Vec<String> = everything.flat_map(functions).collect();
    if let Some(missing) = wanted.iter().find(|w| !known.contains(w)) {
        return Err(format!("I can't find `fn {missing}` in {}. That's the one {} calls.", submission.name, fight.name));
    }
    Ok(submission)
}

fn read_file(path: &Path) -> Result<String, String> {
    let info = std::fs::metadata(path).map_err(|e| format!("I can't open {}: {e}", path.display()))?;
    if info.len() > MOST_BYTES {
        return Err(format!("{} is bigger than a megabyte. That's no answer, that's a novel.", path.display()));
    }
    let text = std::fs::read(path).map_err(|e| format!("I can't open {}: {e}", path.display()))?;
    String::from_utf8(text).map_err(|_| format!("{} isn't text.", path.display())).map(|t| t.replace("\r\n", "\n"))
}

/// A Cargo project, or any folder with Rust files in it.
fn read_folder(folder: &Path, wanted: &[String], fight: &Fight) -> Result<Submission, String> {
    let base = if folder.join("src").is_dir() { folder.join("src") } else { folder.to_path_buf() };
    let mut found = Vec::new();
    collect(&base, &base, 0, &mut found);
    if found.is_empty() {
        return Err(format!("There are no Rust files in `{}`.", folder.display()));
    }
    if found.len() > MOST_FILES {
        return Err(format!("There are more than {MOST_FILES} Rust files in `{}`. Point me to a smaller folder.", folder.display()));
    }
    let mut files = Vec::new();
    let mut size = 0;
    for name in found {
        let text = read_file(&base.join(&name))?;
        size += text.len() as u64;
        if size > MOST_BYTES {
            return Err("All files together are bigger than a megabyte. Point me to a smaller folder.".into());
        }
        files.push((name, text));
    }
    // Which one does the monster look at? `main.rs` or `lib.rs`, or else the one with the function.
    let has_it = |text: &str| wanted.iter().all(|w| functions(text).contains(w));
    let first = ["main.rs", "lib.rs"]
        .iter()
        .find_map(|n| files.iter().position(|(name, text)| name == n && has_it(text)))
        .or_else(|| ["main.rs", "lib.rs"].iter().find_map(|n| files.iter().position(|(name, _)| name == n)))
        .or_else(|| files.iter().position(|(_, text)| has_it(text)))
        .unwrap_or(0);
    let (name, code) = files.remove(first);
    // The others are found from where the first one is, so they have to stay where they were.
    let beside = Path::new(&name).parent().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
    let files = files
        .into_iter()
        .filter_map(|(n, t)| {
            let near = if beside.is_empty() { n } else { n.strip_prefix(&beside)?.trim_start_matches('/').to_string() };
            Some((near, t))
        })
        .collect();
    let files = asked_for(&code, files);
    Ok(Submission { code: ready(&code, fight), yours: code, files, name })
}

/// Only the files that belong to the first one, because it says `mod name;`, or because one of those
/// does. A folder may be full of answers for other monsters, and their rules have nothing to do with
/// this one.
fn asked_for(first: &str, mut rest: Vec<(String, String)>) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = Vec::new();
    // Text, and the folder in which its modules are.
    let mut open = vec![(first.to_string(), String::new())];
    while let Some((text, folder)) = open.pop() {
        let words: Vec<_> = tokenize(&text).into_iter().filter(|t| !matches!(t.kind, Kind::Space | Kind::Comment)).collect();
        let word = |i: usize| words.get(i).map_or("", |t: &crate::tokens::Token| &text[t.start..t.end]);
        for i in (0..words.len()).filter(|&i| word(i) == "mod" && word(i + 2) == ";") {
            let name = word(i + 1);
            let names = [format!("{folder}{name}.rs"), format!("{folder}{name}/mod.rs")];
            if let Some(at) = rest.iter().position(|(n, _)| names.contains(n)) {
                let file = rest.remove(at);
                open.push((file.1.clone(), format!("{folder}{name}/")));
                found.push(file);
            }
        }
    }
    found.sort();
    found
}

fn collect(base: &Path, folder: &Path, depth: usize, found: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    let mut entries: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    entries.sort();
    for path in entries {
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        if name.starts_with('.') || found.len() > MOST_FILES {
            continue;
        }
        if path.is_dir() {
            if name != "target" && depth < 8 {
                collect(base, &path, depth + 1, found);
            }
        } else if name.ends_with(".rs")
            && let Ok(near) = path.strip_prefix(base)
        {
            found.push(near.to_string_lossy().replace('\\', "/"));
        }
    }
}

/// Makes a file fit into the judge's program without moving any line.
///
/// The judge has a `main` of its own, so yours goes. Lines such as `#![allow(...)]` are only allowed
/// at the very top of a program, so they go too. And code that the monster brings along itself would be
/// there twice.
fn ready(code: &str, fight: &Fight) -> String {
    let code = answer_only(&without_the_games_own(code, fight));
    let mut out = String::with_capacity(code.len());
    let mut depth = 0i32;
    let mut skipping = false;
    let tokens = tokenize(&code);
    for (i, token) in tokens.iter().enumerate() {
        let text = &code[token.start..token.end];
        if matches!(token.kind, Kind::Space | Kind::Comment) {
            out += text;
            continue;
        }
        let next = |n: usize| tokens.get(i + n).map_or("", |t| &code[t.start..t.end]);
        if depth == 0 && text == "#" && next(1) == "!" && next(2) == "[" {
            skipping = true;
        }
        match text {
            "{" | "(" | "[" => depth += 1,
            "}" | ")" | "]" => depth -= 1,
            _ => {}
        }
        if skipping {
            out += &" ".repeat(text.chars().count());
            skipping = !(text == "]" && depth == 0);
        } else {
            out += text;
        }
    }
    out
}

/// Your editor may have tidied up the file, and then nothing looks as it did. So this compares the
/// pieces of the code, and not the letters. And perhaps you've put a `#[derive(Debug)]` in front of the
/// game's struct, to print it in your `main`. So whatever has the same name as something of the game's goes too.
fn without_the_games_own(code: &str, fight: &Fight) -> String {
    fn meaning(item: &str) -> Vec<&str> {
        let mut all = tokens::bare(item);
        // The lines with `use` get sorted when somebody tidies up, also inside the brackets.
        if all.first().is_some_and(|w| *w == "use" || *w == "pub") {
            all.sort_unstable();
        }
        all
    }
    let stand_ins: String = gear::STAND_INS.iter().map(|(_, code)| format!("{code}\n")).collect();
    // In files from an older version there may be this in place of a stand-in.
    let doors: String = gear::SKILLS.iter().map(|(id, _)| gear::door(id)).collect();
    let own = [fight.given.as_str(), &fight.hidden, &stand_ins, &doors];
    let own: Vec<Vec<&str>> = own.iter().flat_map(|text| tokens::items(text).into_iter().map(|r| meaning(&text[r]))).collect();
    let names: Vec<String> = [&fight.given, &fight.hidden].iter().flat_map(|text| tokens::items(text).into_iter().filter_map(|r| tokens::name(&text[r]))).chain(["mod station".to_string()]).collect();
    without(code, |item| own.contains(&meaning(item)) || tokens::name(item).is_some_and(|n| names.contains(&n)))
}

/// Turns some of the things at the top of a file into spaces. All other lines stay where they are.
fn without(code: &str, goes: impl Fn(&str) -> bool) -> String {
    let mut out = code.to_string();
    for item in tokens::items(code).into_iter().rev().filter(|r| goes(&code[r.clone()])) {
        let empty: String = code[item.clone()].chars().map(|c| if c == '\n' { '\n' } else { ' ' }).collect();
        out.replace_range(item, &empty);
    }
    out
}

/// Only what counts as the answer: a `main` for your own tries doesn't make it longer, and no mistake in
/// there stops you.
pub fn answer_only(code: &str) -> String {
    without(code, |item| tokens::name(item).is_some_and(|n| n == "fn main"))
}

/// What a golem can do, for your own editor. In its room, the real ones take over.
const GOLEM: &[(&str, &str)] = &[
    ("struct Key", "struct Key(char);"),
    ("fn grab()", "fn grab() -> Key { Key('a') }"),
    ("fn open(key: Key) -> Key", "fn open(key: Key) -> Key { key }"),
    ("fn open(key: Key) {", "fn open(_key: Key) {}"),
    ("fn go(", "fn go(_steps: i32) {}"),
    ("fn left(", "fn left() {}"),
    ("fn right(", "fn right() {}"),
    ("fn step()", "fn step() {}"),
    ("fn turn()", "fn turn() {}"),
    ("async fn step()", "async fn step() {}"),
    ("async fn turn()", "async fn turn() {}"),
    ("async fn barrier()", "async fn barrier() {}"),
    ("async fn press()", "async fn press() {}"),
];

/// A file to start with: the task, what the monster brings along, and the starting code.
pub fn starter(fight: &Fight, turns: &[(String, String)]) -> String {
    let mut out = format!("// {}, from the Rust Dungeon.\n//\n", fight.name);
    let plain: String = fight.goal.chars().filter(|c| !"«»‹›⟦⟧⟨⟩".contains(*c)).collect();
    for part in plain.trim().split('\n') {
        let mut line = String::from("//");
        for word in part.split_whitespace() {
            if line.chars().count() + word.chars().count() > 96 {
                out += &format!("{line}\n");
                line = "//".into();
            }
            line += &format!(" {word}");
        }
        out += &format!("{}\n", line.trim_end());
    }
    out += "//\n// Done? Hand this file in under \"Your file\" in the game, with Ctrl+R.\n\n#![allow(dead_code)]\n\n";
    if !fight.given.trim().is_empty() {
        out += &format!("{}\n\n", fight.given.trim());
    }
    out += &format!("{}\n\nfn main() {{\n", fight.start.trim_matches('\n'));
    out += "    // Yours to play with. The game doesn't look at it.\n";
    // Some calls are only described in words, because the real one is long. Those would be no Rust.
    let plain = fight.turns.iter().zip(turns).filter(|(turn, _)| matches!(turn, Turn::Plain(_)));
    for (_, (show, _)) in plain.take(3) {
        out += &format!("    println!(\"{{:?}}\", {show});\n");
    }
    out += "}\n";
    // Without that, the file would be full of errors in your own editor.
    let mut hidden = fight.hidden.clone();
    let mut stand_ins = String::new();
    for (id, code) in gear::STAND_INS {
        if hidden.contains(&gear::door(id)) {
            hidden = hidden.replace(&gear::door(id), "");
            stand_ins += &format!("{code}\n");
        }
    }
    let hidden = hidden.trim();
    if hidden.contains("golem::") {
        let all: String = GOLEM.iter().filter(|(real, _)| hidden.lines().any(|l| l.trim_start().starts_with(real))).map(|(_, code)| format!("{code}\n")).collect();
        out += &format!("\n// So that your editor knows them. In its room, the golem really walks.\n{all}");
    } else if !hidden.is_empty() {
        out += &format!("\n// The game's own code, so that this file works by itself.\n{hidden}\n");
    }
    if !stand_ins.is_empty() {
        out += &format!("\n// Stand-ins for your skills, so that your editor knows them. In a fight, the real ones take over.\n{stand_ins}");
    }
    if out.contains("station::") {
        out += &format!("\n// The station of floor ten, so that this file works by itself. It's a small runtime, and you may read it.\n{}", judge::station());
    }
    out
}

/// Puts the starting code where you want it. Never over something that's already there.
pub fn write_starter(text: &str, code: &str) -> Result<PathBuf, String> {
    let to = path(text);
    if to.extension().is_none_or(|e| e != "rs") {
        return Err("Give the new file a name that ends with `.rs`.".into());
    }
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&to)
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::AlreadyExists => format!("`{}` is already there, so I leave it alone.", to.display()),
            std::io::ErrorKind::NotFound => "That folder doesn't exist.".into(),
            _ => format!("I can't write there: {e}"),
        })?;
    file.write_all(code.as_bytes()).map_err(|e| format!("I can't write there: {e}"))?;
    Ok(to)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content;
    use crate::judge::{Verdict, Workshop};
    use crate::rng::Rng;
    use crate::spell::{Prepared, refused_as_wanted, score};

    /// A new empty folder that goes away at the end of the test.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("rust-dungeon-test-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn put(&self, name: &str, text: &str) -> String {
            let to = self.0.join(name);
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            std::fs::write(&to, text).unwrap();
            to.display().to_string()
        }

        fn path(&self) -> String {
            self.0.display().to_string()
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn fight(id: &str) -> Fight {
        content::load().unwrap().iter().find_map(|f| f.fight(id).cloned()).unwrap()
    }

    /// Every problem in the game, the ones at the forge and in the ring too, for somebody who has all the skills.
    fn everything() -> Vec<Fight> {
        let mut game = crate::game::Game::new(None, Rng::new(1)).unwrap();
        game.save.gear = game.wardrobe.gear.iter().map(|g| g.id.clone()).collect();
        let fights = game.floors.iter().flat_map(|f| f.fights.clone()).chain(game.wardrobe.fights().cloned());
        fights.flat_map(|f| (0..f.problems()).map(move |n| f.problem(n))).map(|f| game.with_skills(f)).collect()
    }

    /// You start a file, get a new skill at the forge, and then you hand the file in.
    #[test]
    fn a_new_skill_does_not_spoil_a_file_from_before() {
        let folder = Folder::new("skills");
        let mut game = crate::game::Game::new(None, Rng::new(1)).unwrap();
        let sergeant = game.wardrobe.fights().find(|f| f.id == "ring-sergeant").unwrap().clone();
        let all: Vec<String> = game.wardrobe.gear.iter().filter(|g| !g.skill.is_empty()).map(|g| g.id.clone()).collect();
        for some in [0, 1, all.len()] {
            game.save.gear = all[..some].to_vec();
            let early = game.with_skills(sergeant.clone());
            let text = starter(&early, &[]).replace(early.start.trim_matches('\n'), early.answer.trim_matches('\n'));
            // And one from before there were stand-ins.
            let old = format!("{}{}", text, "\nmod my_parry { pub use crate::skill::parry; }\nuse my_parry::*;\n");
            game.save.gear = all.clone();
            let now = game.with_skills(sergeant.clone());
            for (i, text) in [text, old].iter().enumerate() {
                let handed = read(&folder.put(&format!("s{some}{i}.rs"), text), &now).unwrap();
                assert!(wins(&now, &handed), "{}", handed.code);
            }
        }
    }

    fn wins(fight: &Fight, handed: &Submission) -> bool {
        let prepared = Prepared::new(fight, &mut Rng::new(5));
        match Workshop::open().unwrap().judge(&prepared.job(&handed.code, &handed.files)) {
            Verdict::Ran(run) => score(&prepared, &run).won,
            Verdict::Refused(errors) if refused_as_wanted(fight, &errors).is_some() => true,
            other => panic!("{other:?}\n{}", handed.code),
        }
    }

    #[test]
    fn every_starting_file_with_the_answer_in_it_wins() {
        let folder = Folder::new("starters");
        let floors = content::load().unwrap();
        crate::side_by_side(floors.iter().flat_map(|f| &f.fights).collect(), |f| {
            let prepared = Prepared::new(f, &mut Rng::new(1));
            let text = starter(f, &prepared.turns).replace(f.start.trim_matches('\n'), f.answer.trim_matches('\n'));
            let at = folder.put(&format!("{}.rs", f.id), &text);
            assert!(wins(f, &read(&at, f).unwrap()), "{}", f.id);
        });
    }

    /// In your own editor too: no red lines about things that only the game has.
    #[test]
    fn a_starting_file_with_the_answer_in_it_compiles_by_itself() {
        let folder = Folder::new("alone");
        let all = everything();
        let brings: Vec<&Fight> = all.iter().filter(|f| (!f.hidden.trim().is_empty() || f.given.contains("station::")) && f.wants.is_none()).collect();
        assert!(brings.len() > 10);
        crate::side_by_side(brings, |f| {
            let prepared = Prepared::new(f, &mut Rng::new(1));
            let text = starter(f, &prepared.turns).replace(f.start.trim_matches('\n'), f.answer.trim_matches('\n'));
            let name = format!("alone-{}-{}", f.id, f.number);
            let at = folder.put(&format!("{name}.rs"), &text);
            let out = std::process::Command::new("rustc").args(["--edition", "2024", "--emit", "metadata", "-A", "warnings", "--out-dir", &folder.path(), &at]).output().unwrap();
            assert!(out.status.success(), "{name}\n{text}\n{}", String::from_utf8_lossy(&out.stderr));
            assert!(wins(f, &read(&at, f).unwrap()), "{name}");
        });
    }

    /// Many editors tidy up a file whenever it's saved. The answer in it is still right after that.
    #[test]
    fn a_right_answer_stays_right_when_the_editor_tidies_it_up() {
        let all = everything();
        assert!(all.len() > 300);
        let folder = Folder::new("tidy");
        crate::side_by_side(all.into_iter().enumerate().collect(), |(i, f)| {
            let prepared = Prepared::new(&f, &mut Rng::new(1));
            let text = starter(&f, &prepared.turns).replace(f.start.trim_matches('\n'), f.answer.trim_matches('\n'));
            let at = folder.put(&format!("{i}-{}.rs", f.id), &text);
            // Not everybody likes the same width.
            let taste = ["max_width=100", "max_width=60", "max_width=100,hard_tabs=true"][i % 3];
            // Without the program, somebody who tidies up by hand has to do.
            let Ok(done) = std::process::Command::new("rustfmt").args(["--edition", "2024", "--config", taste, &at]).status() else { return };
            assert!(done.success(), "{text}");
            let handed = read(&at, &f).unwrap();
            assert_eq!(prepared.broken_rule(&handed.code), None, "{} {}\n{}", f.id, f.number, handed.yours);
            let length = tokens::length(&answer_only(&handed.code));
            assert!(length <= f.par + 6, "{} {}: {length} is much longer than {}", f.id, f.number, f.par);
            assert!(wins(&f, &handed), "{} {}\n{}", f.id, f.number, handed.code);
        });
    }

    /// The file has a `main` in it to play with. That's not one of the lines you changed.
    #[test]
    fn no_starting_file_breaks_a_rule_with_the_answer_in_it() {
        let folder = Folder::new("rules");
        for f in content::load().unwrap().iter().flat_map(|f| &f.fights).flat_map(|f| (0..f.problems()).map(|n| f.problem(n))) {
            let prepared = Prepared::new(&f, &mut Rng::new(1));
            let text = starter(&f, &prepared.turns).replace(f.start.trim_matches('\n'), f.answer.trim_matches('\n'));
            let handed = read(&folder.put(&format!("{}-{}.rs", f.id, f.number), &text), &f).unwrap();
            assert_eq!(prepared.broken_rule(&handed.code), None, "{} {}", f.id, f.number);
        }
    }

    #[test]
    fn files_that_nothing_asks_for_stay_outside() {
        let folder = Folder::new("many");
        folder.put("main.rs", "mod plan;\nfn turn(round: i32, incoming: i32) -> i32 { plan::shield(incoming) }\n");
        folder.put("plan.rs", "mod deep;\npub fn shield(incoming: i32) -> i32 { incoming }\n");
        folder.put("plan/deep.rs", "");
        folder.put("boo.rs", "fn shout(name: String) { name.clone(); }\n");
        let handed = read(&folder.path(), &fight("semicolossus")).unwrap();
        let names: Vec<&str> = handed.files.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["plan.rs", "plan/deep.rs"]);
    }

    #[test]
    fn a_whole_project_can_be_handed_in() {
        let folder = Folder::new("project");
        let f = fight("semicolossus");
        folder.put("Cargo.toml", "[package]\nname = \"boss\"\n");
        folder.put("src/main.rs", "#![allow(unused)]\nmod plan;\nuse plan::shield;\nfn turn(round: i32, incoming: i32) -> i32 { shield(round, incoming) }\nfn main() { println!(\"{}\", turn(1, 4)); }\n");
        folder.put("src/plan/mod.rs", "mod wild;\npub fn shield(round: i32, incoming: i32) -> i32 { if wild::open(round) { 0 } else { incoming } }\n");
        folder.put("src/plan/wild.rs", "pub fn open(round: i32) -> bool { round % 3 == 0 }\n");
        folder.put("target/debug/junk.rs", "nonsense");
        let handed = read(&folder.path(), &f).unwrap();
        assert_eq!((handed.name.as_str(), handed.files.len()), ("main.rs", 2));
        assert!(wins(&f, &handed));
    }

    #[test]
    fn errors_in_another_file_say_which_one() {
        let folder = Folder::new("errors");
        let f = fight("semicolossus");
        folder.put("main.rs", "mod plan;\nfn turn(round: i32, incoming: i32) -> i32 { plan::shield(incoming) }\n");
        folder.put("plan.rs", "pub fn shield(incoming: i32) -> i32 {\n    let x: i32 = \"five\";\n    x\n}\n");
        let handed = read(&folder.path(), &f).unwrap();
        let prepared = Prepared::new(&f, &mut Rng::new(5));
        let Verdict::Refused(errors) = Workshop::open().unwrap().judge(&prepared.job(&handed.code, &handed.files)) else {
            panic!("should not compile")
        };
        assert_eq!((errors[0].file.as_str(), errors[0].line, errors[0].yours), ("plan.rs", 2, true));
    }

    #[test]
    fn says_what_is_wrong_in_plain_words() {
        let folder = Folder::new("wrong");
        let f = fight("semicolossus");
        let no = |text: &str| read(text, &f).unwrap_err();
        assert!(no("").contains("Type where"));
        assert!(no(&format!("{}/nowhere.rs", folder.path())).contains("nothing at"));
        assert!(no(&folder.path()).contains("no Rust files"));
        assert!(no(&folder.put("notes.txt", "hi")).contains("isn't a Rust file"));
        assert!(no(&folder.put("other.rs", "fn strike() {}")).contains("`fn turn`"));
    }

    #[test]
    fn a_file_that_is_there_is_never_written_over() {
        let folder = Folder::new("starter");
        let at = folder.put("mine.rs", "precious");
        assert!(write_starter(&at, "new").is_err());
        assert_eq!(std::fs::read_to_string(&at).unwrap(), "precious");
        let fresh = format!("{}/fresh.rs", folder.path());
        write_starter(&fresh, "new").unwrap();
        assert_eq!(std::fs::read_to_string(&fresh).unwrap(), "new");
    }

    #[test]
    fn paths_come_in_many_shapes() {
        assert_eq!(path("  \"/a b/c.rs\" "), PathBuf::from("/a b/c.rs"));
        #[cfg(unix)]
        assert_eq!(path("/a\\ b/c.rs"), PathBuf::from("/a b/c.rs"));
        assert!(!path("~/x.rs").starts_with("~"));
        let folder = Folder::new("complete");
        folder.put("boss_one.rs", "");
        folder.put("boss_two.rs", "");
        folder.put("deep/a.rs", "");
        assert_eq!(complete(&format!("{}/bo", folder.path())), format!("{}/boss_", folder.path()));
        assert_eq!(complete(&format!("{}/d", folder.path())), format!("{}/deep/", folder.path()));
        assert_eq!(complete("/no/such/pla"), "/no/such/pla");
    }

    #[test]
    fn lines_stay_where_they_are() {
        let code = "#![allow(x)]\n#![feature(\n y)]\nstruct A;\nfn main() { fn main() {} }\nfn b() {}\n";
        let mut fight = fight("semicolossus");
        fight.given = "struct A;".into();
        fight.hidden = String::new();
        let out = ready(code, &fight);
        assert_eq!(out, "            \n           \n    \n         \n                          \nfn b() {}\n");
        assert_eq!(out.lines().count(), code.lines().count());
    }

    /// To print it in your own `main`, you may need a `#[derive(Debug)]` on something of the game's.
    #[test]
    fn you_may_put_something_in_front_of_the_games_own_code() {
        let folder = Folder::new("marks");
        let f = fight("bellhop");
        let answer = f.answer.trim_matches('\n');
        for mark in ["#[derive(Debug)]\n", "pub ", "#[derive(Debug, Clone)]\n#[allow(unused)]\npub(crate) "] {
            let text = format!("{mark}{}\n{answer}\n\nconst fn twice(n: i32) -> i32 {{ 2 * n }}\nconst fn main() {{\n    this is no Rust\n}}\n", f.given.trim());
            let handed = read(&folder.put("ham.rs", &text), &f).unwrap();
            assert!(!handed.code.contains("struct Case") && !handed.code.contains("no Rust") && handed.code.contains("twice"), "{}", handed.code);
            assert!(wins(&f, &handed), "{}", handed.code);
        }
    }
}
