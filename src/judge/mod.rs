//! The judge: hands your code to the real Rust compiler, then runs what comes out.
//!
//! The steps, in order:
//! 1. Write your code to a file called `spell.rs`, and a small program around it next to it.
//! 2. Run `rustc` on it. If it finds errors, read them (they come as JSON) and stop here.
//! 3. Run the finished program, with a time limit, and read the messages it prints.
//!
//! All of this happens on a second thread, so the screen keeps moving while the compiler works.
//!
//! What stops a runaway program: a time limit of a few seconds (the program is killed), a memory
//! limit (inside `harness.rs`), and a limit on how much it may print. What does *not* stop it is
//! a wall around your files. Your code runs as a normal program on your computer, exactly as with
//! `cargo run`. The game only ever runs code that you typed or handed in, or that ships with the game.

mod diagnostics;

use crate::trace;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

pub use diagnostics::Problem;

const HARNESS: &str = include_str!("harness.rs");
/// The name of the program around your code. Yours may be called `main.rs`, this one isn't.
const WRAPPER: &str = "around_your_code.rs";
const COMPILE_LIMIT: Duration = Duration::from_secs(30);
const RUN_LIMIT: Duration = Duration::from_secs(3);
const PRINT_LIMIT: usize = 200_000;

/// More files that belong to your code: (path next to it, text).
pub type Files = Vec<(String, String)>;

/// Something to compile and run.
#[derive(Debug, Clone)]
pub enum Job {
    /// A complete program with its own `main`, such as an example from a lesson.
    Program(String),
    /// Your function against a monster's moves. Each turn is (text to show, code to run).
    Duel { given: String, code: String, files: Files, answer: String, turns: Vec<(String, String)> },
    /// Your function in a boss's arena, which is a little battle written in Rust.
    Arena { given: String, code: String, files: Files, arena: String },
}

/// What came out.
#[derive(Debug, Clone)]
pub enum Verdict {
    /// The compiler refused. The errors are in the order it gave them.
    Refused(Vec<Problem>),
    Ran(Run),
    /// The game itself could not do its part, for example because rustc is missing.
    Broken(String),
}

#[derive(Debug, Clone)]
pub struct Run {
    pub events: Vec<Event>,
    pub end: End,
    /// Remarks from the compiler that did not stop it, such as an unused variable.
    pub warnings: Vec<Problem>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum End {
    Finished,
    /// Killed after the time limit. Usually a loop that never ends.
    TooSlow,
    TooMuchMemory,
    /// A function that calls itself forever.
    StackOverflow,
    /// Anything else, such as calling `std::process::exit`.
    Quit(String),
}

/// One thing that happened while your code ran.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// Your own `println!`.
    Printed(String),
    Turn(String),
    /// The lines of your code that ran since the last message, in order.
    Path(Vec<usize>),
    Answer { got: String, wanted: String },
    Panic { text: String, line: usize, wanted: String },
    Begin { hero: i32, foe: i32 },
    Round(String),
    Called { call: String, gave: String },
    Say(String),
    /// Its attack did nothing, thanks to your shield.
    Block { text: String, word: String },
    /// You do nothing but hold on. `word` floats over your head.
    Dig { text: String, word: String },
    /// Your attack did nothing. `what` is the thing you threw, if any.
    Miss { text: String, what: String },
    /// A room with a golem in it, see `mod golem` in `harness.rs`.
    Picture(String),
    /// The monster has another picture from now on.
    Looks(String),
    /// `what` is the thing you threw, or nothing for your weapon.
    HurtFoe { damage: i32, left: i32, text: String, what: String },
    /// `splash`: nobody jumped at you, it just hit you.
    HurtHero { damage: i32, left: i32, text: String, splash: bool },
    /// What floats between you and the monster: a number, how big it is, and how long it lasts.
    Bubbles(Vec<(i32, i32, i32)>),
    Win(String),
    Lose(String),
}

/// Which rustc to use. Set the `RUSTC` environment variable to pick another one.
fn rustc() -> Command {
    Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
}

/// Looks for the compiler. Gives back its version, or what to tell the player.
pub fn find_compiler() -> Result<String, String> {
    let missing = "The game needs the Rust compiler, rustc, and could not find it.";
    let out = rustc().arg("--version").output().map_err(|_| missing.to_string())?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let minor = text.split('.').nth(1).and_then(|m| m.parse::<u32>().ok());
    match minor {
        _ if !out.status.success() => Err(missing.into()),
        Some(m) if m < 88 => Err(format!("{text} is too old. The game needs 1.88 or newer. Run: rustup update")),
        _ => Ok(text.split(' ').take(2).collect::<Vec<_>>().join(" ")),
    }
}

/// A folder for the small programs. It is deleted when the game closes.
pub struct Workshop {
    dir: PathBuf,
}

impl Workshop {
    pub fn open() -> std::io::Result<Self> {
        use std::sync::atomic::{AtomicU32, Ordering};
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let n = COUNT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("rust-dungeon-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir)?;
        Ok(Self { dir })
    }

    /// Starts the job on a second thread. The verdict arrives through the channel.
    pub fn start(&self, job: Job) -> Receiver<Verdict> {
        let (sender, receiver) = channel();
        let dir = self.dir.clone();
        std::thread::spawn(move || {
            // If the game has moved on, nobody listens any more, and that is fine.
            let _ = sender.send(judge(&dir, &job));
        });
        receiver
    }

    /// The same, but waits for the answer. Used by the tests.
    pub fn judge(&self, job: &Job) -> Verdict {
        judge(&self.dir, job)
    }
}

impl Drop for Workshop {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn judge(base: &Path, job: &Job) -> Verdict {
    match compile_and_run(base, job) {
        Ok(verdict) => verdict,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            Verdict::Broken("The Rust compiler, rustc, could not be started. Is Rust installed?".into())
        }
        Err(e) => Verdict::Broken(format!("The game could not run the compiler: {e}")),
    }
}

/// A small runtime for `async`. Rust itself brings none along.
const STATION: &str = include_str!("../../content/station.rs");

/// The same as a module, to put next to a program.
pub fn station() -> String {
    // The first lines are about the file itself, and they may only stand at the very top of one.
    let inside: String = STATION.lines().filter(|l| !l.starts_with("//!")).map(|l| format!("{l}\n")).collect();
    format!("#[allow(warnings)]\nmod station {{\n{inside}}}\n")
}

/// The program that goes around your code, and the station, if somebody wants to go there.
fn wrap(job: &Job) -> (String, String) {
    let (spell, mut main) = go_around(job);
    let says = |what: &str| spell.contains(what) || main.contains(what);
    if says("station::") && !says("mod station") {
        main += &station();
    }
    (spell, main)
}

/// Your code stays in its own file, so that the line
/// numbers in the compiler's messages are the line numbers you see in the editor.
fn go_around(job: &Job) -> (String, String) {
    let top = "#![allow(dead_code, unused_imports, unused_macros)]\n";
    match job {
        Job::Program(code) => (code.clone(), format!("{top}include!(\"spell.rs\");\n{HARNESS}")),
        Job::Arena { given, code, arena, .. } => {
            let main = format!(
                "{top}{given}\ninclude!(\"spell.rs\");\n{HARNESS}\n\
                 #[allow(warnings)] mod arena {{ use super::*; use super::stage::*;\n{arena}\n}}\n\
                 fn main() {{ dungeon::battle(arena::fight) }}\n"
            );
            (code.clone(), main)
        }
        Job::Duel { given, code, answer, turns, .. } => {
            let mut calls = String::new();
            let mut list = String::new();
            for (i, (show, run)) in turns.iter().enumerate() {
                calls += &format!("pub fn turn_{i}() -> String {{ format!(\"{{:?}}\", {{ {run} }}) }}\n");
                list += &format!("({show:?}, yours::turn_{i}, wanted::turn_{i}),\n");
            }
            // The known answer gets what the monster brought along a second time, for itself. If your
            // code teaches a duck to quack, the answer does too, and nobody may learn a part twice.
            let main = format!(
                "{top}{given}\ninclude!(\"spell.rs\");\n{HARNESS}\n\
                 #[allow(warnings)] mod wanted {{ use super::*;\n{given}\n{answer}\n{calls} }}\n\
                 #[allow(warnings)] mod yours {{ use super::*;\n{calls} }}\n\
                 fn main() {{ dungeon::duel(&[{list}]) }}\n"
            );
            (code.clone(), main)
        }
    }
}

enum Compiled {
    /// With the compiler's warnings.
    Fine(Vec<Problem>),
    Refused(Verdict),
}

fn compile(dir: &Path, spell: &str, program: &Path) -> std::io::Result<Compiled> {
    std::fs::write(dir.join("spell.rs"), spell)?;
    let mut compiler = rustc()
        .current_dir(dir)
        .args([WRAPPER, "--edition=2024", "--crate-name=spell", "--error-format=json"])
        // No debug information and no optimising: the build is what the player waits for.
        .args(["-C", "debuginfo=0", "-C", "opt-level=0", "-o"])
        .arg(program)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()?;
    let stderr = compiler.stderr.take().expect("stderr was piped");
    let reader = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = BufReader::new(stderr).read_to_string(&mut text);
        text
    });
    let status = wait(&mut compiler, COMPILE_LIMIT)?;
    let problems = diagnostics::read(&reader.join().unwrap_or_default());
    let (errors, warnings): (Vec<_>, Vec<_>) = problems.into_iter().partition(|p| p.is_error);
    Ok(match status {
        None => Compiled::Refused(Verdict::Broken("The compiler took more than 30 seconds, so the game stopped it.".into())),
        Some(s) if s.success() => Compiled::Fine(warnings),
        Some(_) if errors.is_empty() => Compiled::Refused(Verdict::Broken("The compiler stopped without saying why.".into())),
        Some(_) => Compiled::Refused(Verdict::Refused(errors)),
    })
}

fn compile_and_run(base: &Path, job: &Job) -> std::io::Result<Verdict> {
    use std::sync::atomic::{AtomicU32, Ordering};
    static COUNT: AtomicU32 = AtomicU32::new(0);
    // Every run gets its own folder, so an old run that is still being killed can't get in the way.
    let dir = base.join(format!("run-{}", COUNT.fetch_add(1, Ordering::Relaxed)));
    std::fs::create_dir_all(&dir)?;
    let (spell, main) = wrap(job);
    std::fs::write(dir.join(WRAPPER), main)?;
    if let Job::Duel { files, .. } | Job::Arena { files, .. } = job {
        for (name, text) in files {
            let to = dir.join(name);
            if let Some(folder) = to.parent() {
                std::fs::create_dir_all(folder)?;
            }
            std::fs::write(to, text)?;
        }
    }
    let program = dir.join(if cfg!(windows) { "spell.exe" } else { "spell" });

    // First a copy of your code that says which line it's on, see `trace.rs`. If the compiler
    // doesn't like that one, only your own code counts, and so do only its errors.
    let traced = if matches!(job, Job::Program(_)) { spell.clone() } else { trace::traced(&spell) };
    let mut outcome = compile(&dir, &traced, &program)?;
    if traced != spell && !matches!(outcome, Compiled::Fine(_)) {
        outcome = compile(&dir, &spell, &program)?;
    }
    let warnings = match outcome {
        Compiled::Fine(warnings) => warnings,
        Compiled::Refused(verdict) => {
            let _ = std::fs::remove_dir_all(&dir);
            return Ok(verdict);
        }
    };
    let (events, end) = run(&program)?;
    let _ = std::fs::remove_dir_all(&dir);
    Ok(Verdict::Ran(Run { events, end, warnings }))
}

/// Waits for a program to end. After `limit` it is killed, and the answer is `None`.
fn wait(child: &mut Child, limit: Duration) -> std::io::Result<Option<std::process::ExitStatus>> {
    let started = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Some(status));
        }
        if started.elapsed() > limit {
            child.kill()?;
            child.wait()?;
            return Ok(None);
        }
        std::thread::sleep(Duration::from_millis(4));
    }
}

fn run(program: &Path) -> std::io::Result<(Vec<Event>, End)> {
    let mut child = Command::new(program)
        .current_dir(program.parent().unwrap_or(Path::new(".")))
        .env("RUST_BACKTRACE", "0")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let stdout = child.stdout.take().expect("stdout was piped");
    let stderr = child.stderr.take().expect("stderr was piped");
    let out = std::thread::spawn(move || {
        let mut events = Vec::new();
        let mut finished = false;
        // `take` is what stops a program that prints forever: past the limit we stop reading.
        for line in BufReader::new(stdout.take(PRINT_LIMIT as u64)).split(b'\n').map_while(Result::ok) {
            match read_line(&String::from_utf8_lossy(&line)) {
                Some(event) => events.push(event),
                None => finished = true,
            }
        }
        (events, finished)
    });
    let err = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = BufReader::new(stderr.take(PRINT_LIMIT as u64)).read_to_string(&mut text);
        text
    });
    let status = wait(&mut child, RUN_LIMIT)?;
    let (mut events, finished) = out.join().unwrap_or_default();
    let complaint = err.join().unwrap_or_default();
    let end = match status {
        None => End::TooSlow,
        Some(s) if s.code() == Some(77) => End::TooMuchMemory,
        Some(_) if complaint.contains("overflowed its stack") => End::StackOverflow,
        Some(s) if s.success() => {
            if !finished && let Some((text, line)) = read_panic(&complaint) {
                // Only a thread fell over, and `main` went on. In a terminal you'd see the message
                // of the thread before whatever `main` says about it.
                events.insert(0, Event::Panic { text, line, wanted: String::new() });
            } else if !finished {
                // What a plain program says with `eprintln!`.
                events.extend(complaint.lines().map(|line| Event::Printed(line.to_string())));
            }
            End::Finished
        }
        Some(s) => {
            // A plain program (a lesson example) that panicked: turn it into a panic event.
            if let Some((text, line)) = read_panic(&complaint) {
                events.push(Event::Panic { text, line, wanted: String::new() });
                End::Finished
            } else {
                End::Quit(format!("The program ended early ({s})."))
            }
        }
    };
    Ok((events, end))
}

/// Reads one printed line. `None` means the program says it is done.
fn read_line(line: &str) -> Option<Event> {
    let line = line.trim_end_matches('\r');
    let Some(message) = line.strip_prefix('\u{1}') else {
        return Some(Event::Printed(line.to_string()));
    };
    let parts: Vec<String> = message.split('\u{2}').map(|p| p.replace('\u{3}', "\n")).collect();
    let text = |i: usize| parts.get(i).cloned().unwrap_or_default();
    let number = |i: usize| text(i).parse().unwrap_or(0);
    Some(match parts[0].as_str() {
        "done" => return None,
        "turn" => Event::Turn(text(1)),
        "path" => Event::Path(text(1).split(',').filter_map(|n| n.parse().ok()).collect()),
        "answer" => Event::Answer { got: text(1), wanted: text(2) },
        "panic" => Event::Panic { text: text(1), line: number(2) as usize, wanted: text(3) },
        "begin" => Event::Begin { hero: number(1), foe: number(2) },
        "round" => Event::Round(text(1)),
        "called" => Event::Called { call: text(1), gave: text(2) },
        "picture" => Event::Picture(text(1)),
        "looks" => Event::Looks(text(1)),
        "say" => Event::Say(text(1)),
        "block" => Event::Block { text: text(1), word: text(2) },
        "dig" => Event::Dig { text: text(1), word: text(2) },
        "bubbles" => Event::Bubbles(read_bubbles(&text(1))),
        "miss" => Event::Miss { text: text(1), what: text(2) },
        "foe" => Event::HurtFoe { damage: number(1), left: number(2), text: text(3), what: text(4) },
        "hero" => Event::HurtHero { damage: number(1), left: number(2), text: text(3), splash: text(4) == "splash" },
        "win" => Event::Win(text(1)),
        "lose" => Event::Lose(text(1)),
        _ => Event::Printed(line.to_string()),
    })
}

/// "7:5:2,8:3:1" is a bubble with number 7, 5 big, that lasts 2 rounds, and another one.
fn read_bubbles(text: &str) -> Vec<(i32, i32, i32)> {
    text.split(',')
        .filter_map(|one| {
            let mut numbers = one.split(':').map(|n| n.parse().ok());
            Some((numbers.next()??, numbers.next()??, numbers.next()??))
        })
        .collect()
}

/// Finds the message and the line in the text Rust prints when a program panics.
fn read_panic(text: &str) -> Option<(String, usize)> {
    let mut lines = text.lines().skip_while(|l| !l.contains("panicked at"));
    let place = lines.next()?;
    let line = place
        .split("spell.rs:")
        .nth(1)
        .and_then(|rest| rest.split(':').next())
        .and_then(|n| n.parse().ok())
        .unwrap_or(0);
    let message: Vec<&str> = lines.take_while(|l| !l.starts_with("note:")).collect();
    Some((message.join("\n").trim().to_string(), line))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn duel(code: &str, turns: &[&str]) -> Verdict {
        let job = Job::Duel {
            given: String::new(),
            code: code.into(),
            files: Vec::new(),
            answer: "fn strike(n: i32) -> i32 { n * 2 }".into(),
            turns: turns.iter().map(|t| (t.to_string(), t.to_string())).collect(),
        };
        Workshop::open().unwrap().judge(&job)
    }

    fn ran(verdict: Verdict) -> Run {
        match verdict {
            Verdict::Ran(mut run) => {
                run.events.retain(|e| !matches!(e, Event::Path(_)));
                run
            }
            other => panic!("expected a run, got {other:?}"),
        }
    }

    #[test]
    fn right_and_wrong_answers() {
        let run = ran(duel("fn strike(n: i32) -> i32 { println!(\"hey\"); 4 }", &["strike(2)", "strike(3)"]));
        assert_eq!(run.end, End::Finished);
        assert_eq!(
            run.events,
            [
                Event::Turn("strike(2)".into()),
                Event::Printed("hey".into()),
                Event::Answer { got: "4".into(), wanted: "4".into() },
                Event::Turn("strike(3)".into()),
                Event::Printed("hey".into()),
                Event::Answer { got: "4".into(), wanted: "6".into() },
            ]
        );
    }

    #[test]
    fn a_panic_costs_one_turn_not_the_fight() {
        let code = "fn strike(n: i32) -> i32 {\n    if n == 2 { panic!(\"ow\") }\n    n * 2\n}";
        let run = ran(duel(code, &["strike(2)", "strike(3)"]));
        assert_eq!(run.events[1], Event::Panic { text: "ow".into(), line: 2, wanted: "4".into() });
        assert_eq!(run.events[3], Event::Answer { got: "6".into(), wanted: "6".into() });
    }

    #[test]
    fn errors_point_at_the_line_in_the_editor() {
        let Verdict::Refused(errors) = duel("fn strike(n: i32) -> i32 {\n    let x = 1;\n    x += n;\n    x\n}", &["strike(1)"])
        else {
            panic!("should not compile")
        };
        assert_eq!(errors[0].code.as_deref(), Some("E0384"));
        assert_eq!(errors[0].line, 3);
        assert!(errors[0].yours);
    }

    /// Rust finds this one deep inside of `format!`, in a file of its own.
    #[test]
    fn a_mistake_inside_a_macro_points_at_your_line() {
        for code in ["fn strike(n: i32) -> i32 {\n    let x = n;\n    let s =\n        format!(\"{x}\").as_str();\n    s.len() as i32\n}", "fn strike(n: i32) -> i32 {\n    let x = n;\n    let s =\n        vec![x, 2].iter();\n    s.count() as i32\n}"] {
            let Verdict::Refused(errors) = duel(code, &["strike(1)"]) else { panic!("should not compile") };
            assert_eq!((errors[0].code.as_deref(), errors[0].yours), (Some("E0716"), true), "{errors:?}");
            assert!([3, 4].contains(&errors[0].line), "{errors:?}");
        }
    }

    #[test]
    fn an_open_bracket_is_reported_in_your_file() {
        let Verdict::Refused(errors) = duel("fn strike(n: i32) -> i32 {\n    (n * 2\n", &["strike(1)"]) else {
            panic!("should not compile")
        };
        assert!(errors[0].yours, "{errors:?}");
    }

    #[test]
    fn a_wrong_signature_is_not_blamed_on_hidden_code() {
        let Verdict::Refused(errors) = duel("fn strike() -> i32 { 2 }", &["strike(1)"]) else {
            panic!("should not compile")
        };
        assert!(!errors[0].yours);
        assert_eq!(errors[0].code.as_deref(), Some("E0061"));
    }

    #[test]
    fn endless_loops_are_stopped() {
        let run = ran(duel("fn strike(n: i32) -> i32 { loop {} }", &["strike(1)"]));
        assert_eq!(run.end, End::TooSlow);
        assert_eq!(run.events, [Event::Turn("strike(1)".into())]);
    }

    #[test]
    fn hungry_programs_are_stopped() {
        let code = "fn strike(n: i32) -> i32 { let mut v = Vec::new(); loop { v.push([0u64; 512]); } }";
        assert_eq!(ran(duel(code, &["strike(1)"])).end, End::TooMuchMemory);
    }

    #[test]
    fn endless_recursion_is_named() {
        let code = "fn strike(n: i32) -> i32 { strike(n + 1) + 1 }";
        let end = ran(duel(code, &["strike(1)"])).end;
        assert!(matches!(end, End::StackOverflow), "{end:?}");
    }

    #[test]
    fn chatty_programs_are_stopped() {
        let run = ran(duel("fn strike(n: i32) -> i32 { loop { println!(\"spam\"); } }", &["strike(1)"]));
        assert_ne!(run.end, End::Finished);
        assert!(run.events.len() < 60_000);
    }

    #[test]
    fn whole_programs_run_too() {
        let shop = Workshop::open().unwrap();
        let run = ran(shop.judge(&Job::Program("fn main() { println!(\"{}\", 2 + 2); }".into())));
        assert_eq!(run.events, [Event::Printed("4".into())]);
        let run = ran(shop.judge(&Job::Program("fn main() {\n    let v = vec![1];\n    println!(\"{}\", v[v.len()]);\n}".into())));
        assert!(matches!(&run.events[0], Event::Panic { line: 3, text, .. } if text.contains("index out of bounds")));
        let run = ran(shop.judge(&Job::Program("fn main() { println!(\"a\"); eprintln!(\"b\"); }".into())));
        assert_eq!((run.events, run.end), (vec![Event::Printed("a".into()), Event::Printed("b".into())], End::Finished));
    }

    #[test]
    fn a_thread_that_falls_over_says_why() {
        let shop = Workshop::open().unwrap();
        let run = ran(shop.judge(&Job::Program("fn main() {\n    let t = std::thread::spawn(|| panic!(\"ow\"));\n    println!(\"{}\", t.join().is_err());\n}".into())));
        assert_eq!((run.events, run.end), (vec![Event::Panic { text: "ow".into(), line: 2, wanted: String::new() }, Event::Printed("true".into())], End::Finished));
        // In a fight, the message of the thread says more than that of the `unwrap` behind its `join`.
        let code = "fn strike(n: i32) -> i32 {\n    std::thread::spawn(move || {\n        if n == 2 { panic!(\"ow\") }\n        n * 2\n    }).join().unwrap()\n}";
        let run = ran(duel(code, &["strike(2)", "strike(3)"]));
        assert_eq!(run.events[1], Event::Panic { text: "ow".into(), line: 3, wanted: "4".into() });
    }

    #[test]
    fn arenas_talk_to_the_game() {
        let job = Job::Arena {
            given: String::new(),
            code: "fn turn() -> i32 { 5 }".into(),
            files: Vec::new(),
            arena: "pub fn fight() { begin(10, 5); let d = turn(); hurt_foe(d, 5 - d, \"slash\"); win(\"dead\"); }".into(),
        };
        let run = ran(Workshop::open().unwrap().judge(&job));
        assert_eq!(run.events[1], Event::HurtFoe { damage: 5, left: 0, text: "slash".into(), what: String::new() });
        assert_eq!(run.events[2], Event::Win("dead".into()));
    }
}
