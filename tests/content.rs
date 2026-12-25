//! Checks every floor with the real compiler.
//!
//! A game that teaches must not teach something false. So nothing in `content/` is taken on
//! trust: every example is compiled and run, every "Rust refuses it" must be refused with the
//! error the file names, every monster must lose to its own answer and win against its own start.

use rust_dungeon::content::{self, Beat, Fight, Floor, Role};
use rust_dungeon::game::Game;
use rust_dungeon::judge::{End, Event, Job, Verdict, Workshop};
use rust_dungeon::rng::Rng;
use rust_dungeon::spell::{self, Prepared};
use rust_dungeon::tokens;
use std::sync::Mutex;

/// On a screen that is 80 wide, code in a fight sits next to the monster, code in a lesson has
/// the whole width, and code in a quick call sits in a small box.
const WIDEST_FIGHT: usize = 43;
const WIDEST_LESSON: usize = 60;
const WIDEST_CALL: usize = 54;
/// What a monster asks your code, in the list under its picture.
const WIDEST_TURN: usize = 27;

/// All floors. While you're working on one, `FLOOR=6 cargo test --test content` looks only at that.
fn floors() -> Vec<Floor> {
    let all = content::load().unwrap_or_else(|e| panic!("{e}"));
    all.into_iter().filter(|f| only(f.number)).collect()
}

fn only(floor: usize) -> bool {
    std::env::var("FLOOR").ok().and_then(|n| n.parse().ok()).is_none_or(|n: usize| n == floor)
}

/// Runs many checks side by side and reports all the failures at once.
fn check_all<T: Send>(items: Vec<T>, check: impl Fn(&Workshop, &T) -> Result<(), String> + Sync) {
    let queue = Mutex::new(items);
    let failures = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) {
            scope.spawn(|| {
                let shop = Workshop::open().unwrap();
                loop {
                    let item = queue.lock().unwrap().pop();
                    let Some(item) = item else { break };
                    if let Err(e) = check(&shop, &item) {
                        failures.lock().unwrap().push(e);
                    }
                }
            });
        }
    });
    let failures = failures.into_inner().unwrap();
    assert!(failures.is_empty(), "\n{}", failures.join("\n\n"));
}

struct Claim {
    place: String,
    code: String,
    prints: Option<String>,
    error: Option<String>,
}

/// Every piece of code that comes with a claim about what it does.
fn claims() -> Vec<Claim> {
    let mut out = Vec::new();
    for floor in floors() {
        for lesson in &floor.lessons {
            let mut add = |what: &str, code: &str, prints: &Option<String>, error: &Option<String>| {
                out.push(Claim {
                    place: format!("floor {} lesson {} {what}", floor.number, lesson.id),
                    code: code.into(),
                    prints: prints.clone(),
                    error: error.clone(),
                });
            };
            for (i, beat) in lesson.beats.iter().enumerate() {
                let n = i + 1;
                match beat {
                    Beat::Scene { .. } => {}
                    Beat::Guess { code, prints, error, .. } => add(&format!("beat {n} (guess)"), code, prints, error),
                    Beat::Watch { code, prints, error, .. } => add(&format!("beat {n} (watch)"), code, prints, error),
                    Beat::Point { code, prints, error, .. } => add(&format!("beat {n} (point)"), code, prints, error),
                    Beat::Try { answer, prints, ban, .. } => {
                        for word in ban {
                            assert!(!tokens::uses(answer, word), "{}: `{word}`", lesson.id);
                        }
                        add(&format!("beat {n} (try, answer)"), answer, &Some(prints.clone()), &None)
                    }
                }
            }
            for block in &lesson.more {
                if let Some(code) = &block.code {
                    add("read more", code, &block.prints, &block.error);
                }
            }
        }
        for (i, call) in floor.calls.iter().enumerate() {
            out.push(Claim {
                place: format!("floor {} call {} ({})", floor.number, i + 1, call.lesson),
                code: rust_dungeon::spell::whole_program(&call.code),
                prints: call.prints.clone(),
                error: call.error.clone(),
            });
        }
    }
    out
}

/// What a program printed, as one text. A panic shows up as "panic: ...".
fn output(events: &[Event]) -> String {
    let lines: Vec<String> = events
        .iter()
        .map(|e| match e {
            Event::Printed(s) => s.clone(),
            Event::Panic { text, .. } => format!("panic: {text}"),
            other => format!("{other:?}"),
        })
        .collect();
    lines.join("\n")
}

#[test]
fn every_example_does_what_the_text_says() {
    check_all(claims(), |shop, claim| {
        let verdict = shop.judge(&Job::Program(claim.code.clone()));
        let fail = |e: String| Err(format!("{}: {e}\n{}", claim.place, claim.code));
        match (&claim.prints, &claim.error, verdict) {
            (Some(_), Some(_), _) | (None, None, _) => fail("needs either `prints` or `error`".into()),
            (Some(want), None, Verdict::Ran(run)) => {
                let got = output(&run.events);
                if got == *want && run.end == End::Finished {
                    Ok(())
                } else {
                    fail(format!("prints {got:?} ({:?}), the file says {want:?}", run.end))
                }
            }
            (None, Some(want), Verdict::Refused(errors)) => {
                if errors.iter().any(|e| e.code.as_ref() == Some(want)) {
                    Ok(())
                } else {
                    fail(format!("refused with {errors:?}, the file says {want}"))
                }
            }
            (_, _, other) => fail(format!("unexpected: {other:?}")),
        }
    });
}

/// Every fight there is, as somebody who owns everything would meet it.
fn fights() -> Vec<Fight> {
    let mut game = Game::new(None, Rng::new(1)).unwrap();
    game.save.gear = game.wardrobe.gear.iter().map(|g| g.id.clone()).collect();
    let all = floors().into_iter().flat_map(|f| f.fights).flat_map(|f| (0..f.problems()).map(|n| f.problem(n)).collect::<Vec<_>>()).chain(game.wardrobe.fights().filter(|f| only(f.floor)).cloned()).collect::<Vec<_>>();
    all.into_iter().map(|f| game.with_skills(f)).collect()
}

/// Which problem of which monster, for whoever has to mend it.
fn place(fight: &Fight) -> String {
    format!("{}, problem {}", fight.id, fight.number + 1)
}

fn judge(shop: &Workshop, fight: &Fight, code: &str, seed: u64) -> (Verdict, Prepared) {
    let prepared = Prepared::new(fight, &mut Rng::new(seed));
    (shop.judge(&prepared.job(code, &[])), prepared)
}

#[test]
fn every_answer_wins_and_keeps_the_rules() {
    // Four times with other numbers each. The moves of all four fit into one program, and only a
    // battle needs a program for each.
    let times = |f: &Fight| if f.arena.is_empty() { 1 } else { 4 };
    let jobs = fights().into_iter().flat_map(|f| (0..times(&f)).map(move |seed| (f.clone(), seed))).collect();
    check_all(jobs, |shop, (fight, seed)| {
        let mut prepared = Prepared::new(fight, &mut Rng::new(*seed));
        if fight.arena.is_empty() {
            prepared.turns.extend((1..4).flat_map(|seed| Prepared::new(fight, &mut Rng::new(seed)).turns));
        }
        let verdict = shop.judge(&prepared.job(&fight.answer, &[]));
        if let Some(rule) = prepared.broken_rule(&fight.answer).or_else(|| prepared.won_without(&fight.answer)) {
            return Err(format!("{} {}: the answer breaks a rule: {rule}", fight.id, fight.number));
        }
        match &verdict {
            Verdict::Refused(errors) if spell::refused_as_wanted(fight, errors).is_some() => Ok(()),
            Verdict::Ran(run) if spell::score(&prepared, run).won => {
                let noise: Vec<_> = run
                    .warnings
                    .iter()
                    // Not every fight in the ring needs both things that `turn` gets.
                    .filter(|w| w.yours && !(fight.skills && w.text.starts_with("unused variable")))
                    .map(|w| &w.text)
                    .collect();
                if noise.is_empty() { Ok(()) } else { Err(format!("{}: the answer gets warnings: {noise:?}", place(fight))) }
            }
            other => Err(format!("{} (seed {seed}): the answer does not win: {other:#?}", place(fight))),
        }
    });
}

#[test]
fn no_monster_loses_to_its_starting_code() {
    check_all(fights(), |shop, fight| {
        let (verdict, prepared) = judge(shop, fight, &fight.start, 1);
        match (&fight.error, verdict) {
            (Some(code), Verdict::Refused(errors)) => {
                if errors.iter().any(|e| e.code.as_ref() == Some(code)) {
                    Ok(())
                } else {
                    Err(format!("{}: starts with {errors:?}, the file says {code}", place(fight)))
                }
            }
            (Some(code), other) => Err(format!("{}: should start with {code}, but: {other:?}", place(fight))),
            (None, Verdict::Refused(errors)) if spell::refused_as_wanted(fight, &errors).is_some() => {
                Err(format!("{}: it's refused from the start", place(fight)))
            }
            (None, Verdict::Ran(run)) if spell::score(&prepared, &run).won => {
                Err(format!("{}: you win without doing anything", place(fight)))
            }
            _ => Ok(()),
        }
    });
}

/// `docs/14-in-the-wild.md` shows lines from the game's own code. They must really be there.
#[test]
fn the_code_shown_in_the_guide_is_in_the_game() {
    let page = include_str!("../docs/14-in-the-wild.md");
    let mut shown = 0;
    let mut file = "";
    let mut inside = false;
    for line in page.lines() {
        if let Some(name) = line.strip_prefix("`src/").and_then(|l| l.strip_suffix('`')) {
            file = name;
        } else if line.starts_with("```") {
            inside = line == "```rust";
        } else if inside && !line.trim().is_empty() {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(file);
            let code = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            assert!(code.lines().any(|l| l.trim() == line.trim()), "{file} doesn't have this line any more: {line}");
            shown += 1;
        }
    }
    assert!(shown >= 8, "only {shown} lines were found");
}

/// Rust likes to help: "consider importing this: `use crate::skill::parry`". That would be a move
/// you haven't earned, so the game keeps such advice to itself.
#[test]
fn the_compiler_does_not_give_moves_away() {
    let ring = floors()[0].fights.iter().find(|f| f.skills).cloned().expect("a fight with a turn");
    let jobs = ["parry()", "peek()", "dig_in()", "match look() { Blow::Real(n) => n, Blow::Feint => 0 }", "snatch().unwrap_or(0)", "foresee()[0]"];
    check_all(jobs.to_vec(), |shop, call| {
        let code = format!("fn turn(round: i32, incoming: i32) -> i32 {{ {call} }}");
        let (Verdict::Refused(problems), _) = judge(shop, &ring, &code, 1) else {
            return Err(format!("{call} isn't refused"));
        };
        match problems.iter().flat_map(|p| p.help.iter().chain([&p.full])).find(|text| text.contains("crate::")) {
            Some(text) => Err(format!("{call}: {text}")),
            None => Ok(()),
        }
    });
}

/// A skill is one more thing to use well. None of them wins a fight on its own.
#[test]
fn no_skill_wins_by_itself() {
    let game = Game::new(None, Rng::new(1)).unwrap();
    let mut jobs = Vec::new();
    for fight in fights().into_iter().filter(|f| f.skills) {
        for (skill, _) in rust_dungeon::gear::SKILLS.iter().filter(|(id, _)| game.wardrobe.gear.iter().any(|g| g.skill == *id)) {
            jobs.push((fight.clone(), format!("fn turn(round: i32, incoming: i32) -> i32 {{ {skill}() }}")));
        }
    }
    check_all(jobs, |shop, (fight, code)| {
        for seed in 0..3 {
            let (verdict, prepared) = judge(shop, fight, code, seed);
            if matches!(&verdict, Verdict::Ran(run) if spell::score(&prepared, run).won) && fight.id != "ring-straw" {
                return Err(format!("{}: {code} wins", fight.id));
            }
        }
        Ok(())
    });
}

#[test]
fn par_can_be_reached() {
    for fight in fights() {
        let length = tokens::length(&fight.answer);
        assert!(length <= fight.par, "{}: the answer is {length} long, par is {}", fight.id, fight.par);
        assert!(fight.par <= length + 12, "{}: par {} is far too easy ({length})", fight.id, fight.par);
    }
}

#[test]
fn everything_fits_and_nothing_is_missing() {
    let mut ids = Vec::new();
    for fight in fights() {
        assert!(!ids.contains(&(fight.id.clone(), fight.number)), "two fights are called {}", fight.id);
        assert!(fight.hints.len() >= 2, "{} needs hints", fight.id);
        let ways = [!fight.turns.is_empty(), !fight.arena.is_empty(), fight.wants.is_some()];
        assert_eq!(ways.iter().filter(|w| **w).count(), 1, "{}: turns, arena or wants", fight.id);
        for line in [&fight.start, &fight.answer, &fight.given].into_iter().flat_map(|c| c.lines()) {
            assert!(line.chars().count() <= WIDEST_FIGHT, "{}: too wide ({}): {line}", fight.id, line.chars().count());
        }
        for seed in 0..20 {
            for (show, _) in &Prepared::new(&fight, &mut Rng::new(seed)).turns {
                assert!(show.chars().count() <= WIDEST_TURN, "{}: the list cuts this off: {show}", fight.id);
            }
        }
        ids.push((fight.id, fight.number));
    }
    for floor in floors() {
        let mut code: Vec<(&str, &str, usize)> = Vec::new();
        for lesson in &floor.lessons {
            assert!(floor.guard_of(&lesson.id).is_some(), "lesson {} has no guard", lesson.id);
            assert!(!lesson.docs.is_empty(), "lesson {} has no reference", lesson.id);
            assert!(!lesson.more.is_empty(), "lesson {} has no read more", lesson.id);
            assert!(lesson.beats.len() >= 3, "lesson {} is one explanation and one example", lesson.id);
            assert!(
                floor.calls.iter().filter(|c| c.lesson == lesson.id).count() >= 4,
                "lesson {} needs at least 4 calls",
                lesson.id
            );
            for beat in &lesson.beats {
                match beat {
                    Beat::Scene { .. } => {}
                    Beat::Guess { code: c, options, .. } => {
                        assert!((2..=4).contains(&options.len()), "{}: options", lesson.id);
                        code.push((&lesson.id, c, WIDEST_LESSON));
                    }
                    Beat::Watch { code: c, steps, .. } => {
                        let lines = c.trim_matches('\n').lines().count();
                        assert!(steps.iter().flat_map(|s| &s.lines).all(|l| (1..=lines).contains(l)), "{}: step lines", lesson.id);
                        code.push((&lesson.id, c, WIDEST_LESSON));
                    }
                    Beat::Point { code: c, line, .. } => {
                        assert!((1..=c.trim_matches('\n').lines().count()).contains(line), "{}: line", lesson.id);
                        code.push((&lesson.id, c, WIDEST_LESSON));
                    }
                    Beat::Try { code: c, answer, .. } => {
                        code.push((&lesson.id, c, WIDEST_LESSON));
                        code.push((&lesson.id, answer, WIDEST_LESSON));
                    }
                }
            }
            code.extend(lesson.more.iter().filter_map(|b| Some((lesson.id.as_str(), b.code.as_deref()?, WIDEST_LESSON))));
        }
        for call in &floor.calls {
            assert!(floor.lesson(&call.lesson).is_some(), "a call belongs to no lesson: {}", call.lesson);
            assert!(call.prints.is_none() || !call.decoys.is_empty(), "a call has no wrong answers:\n{}", call.code);
            assert!(!call.decoys.iter().any(|d| Some(d) == call.prints.as_ref()), "a decoy is right:\n{}", call.code);
            code.push((&call.lesson, &call.code, WIDEST_CALL));
        }
        for (place, text, widest) in code {
            for line in text.lines() {
                assert!(line.chars().count() <= widest, "{place}: too wide ({}): {line}", line.chars().count());
            }
        }
        assert!(floor.with_role(Role::Boss).count() >= 1, "floor {} has no boss", floor.number);
    }
}

/// The reference links. With `rustup component add rust-docs` the official documentation is on
/// your disk, and this test opens every page (and the heading in it) that a lesson points to.
#[test]
fn every_reference_opens_a_real_page() {
    let root = std::process::Command::new("rustc").args(["--print", "sysroot"]).output().unwrap();
    let root = std::path::PathBuf::from(String::from_utf8(root.stdout).unwrap().trim()).join("share/doc/rust/html");
    if !root.exists() {
        eprintln!("skipped: the official docs are not installed (rustup component add rust-docs)");
        return;
    }
    for floor in floors() {
        for lesson in &floor.lessons {
            for docs in &lesson.docs {
                let (page, heading) = docs.page.split_once('#').unwrap_or((&docs.page, ""));
                let text = std::fs::read_to_string(root.join(page))
                    .unwrap_or_else(|_| panic!("lesson {}: there is no page {page}", lesson.id));
                assert!(
                    heading.is_empty() || text.contains(&format!("id=\"{heading}\"")),
                    "lesson {}: {page} has no heading {heading}",
                    lesson.id
                );
            }
        }
    }
}

/// Answers that don't look at what's happening, or only at half of it. Nobody should get past a
/// fight with one of these. Each is the body of the last function in the code you start with.
fn lazy_answers(fight: &Fight) -> Vec<String> {
    let all: Vec<String> = match fight.id.as_str() {
        // The first one in the ring is made of straw.
        "ring-straw" => return Vec::new(),
        "ring-mime" => (0..=10)
            .map(|n| n.to_string())
            .chain((0..=10).map(|n| format!("if round % 2 == 1 {{ shout() }} else {{ {n} }}")))
            .chain((0..=10).map(|n| format!("if round % 2 == 1 {{ {n} }} else {{ {} }}", 10 - n)))
            .chain((1..=10).map(|n| format!("match round % 3 {{ 1 => shout(), 2 => {n}, _ => 10 }}")))
            .chain((0..=8).map(|n| format!("match round % 3 {{ 1 => shout(), 2 => 0, _ => {n} }}")))
            .chain(["if round % 2 == 1 { 0 } else { parry() }", "if round % 2 == 0 { 0 } else { parry() }", "parry()", "match round % 3 { 1 => 0, 2 => parry(), _ => 10 }", "if round == 1 { shout() } else { 5 }", "if round % 4 == 1 { shout() } else { 5 }", "match round % 4 { 1 => shout(), 2 => 0, 3 => 10, _ => 5 }"].map(String::from))
            .collect(),
        "concierge" if fight.number == 0 => [
            "self.night",
            "\"duck\"",
            "\"hop\"",
            "\"ring\"",
            "self.night.split(' ').next().unwrap()",
            "self.night.rsplit(' ').next().unwrap()",
            "let word = self.night.get(..KK).unwrap_or(\"\"); self.night = self.night.get(KK + 1..).unwrap_or(\"\"); word",
            "match self.night.split_once(' ') { Some((word, rest)) => { self.night = rest; word } None => \"\" }",
            "match self.night.split_once(' ') { Some((word, rest)) => { self.night = rest; word } None => \"duck\" }",
            "match self.night.split_once(' ') { Some((_, rest)) => { self.night = rest; rest } None => self.night }",
        ]
        .map(String::from)
        .into(),
        "semicolossus" if fight.number == 1 => ["KK", "blows", "2 * blows", "(3 * blows).min(10)", "(blows * blows).min(10)", "3 * blows - 2", "if blows > KK { 10 } else { 0 }", "if blows > KK { 10 } else { blows }", "let mut shield = 0; for hard in 1..blows { shield += hard; } shield"]
            .map(String::from)
            .into(),
        "semicolossus" if fight.number == 2 => ["KK", "incoming as i32", "if round % 3 == 0 { 0 } else { incoming as i32 }", "if round > KK { 0 } else { 10 }", "if round > 6 { 0 } else { 7 }", "if incoming > 7.0 { 10 } else { 0 }", "if round >= 7 { 0 } else { incoming as i32 - 2 }"]
            .map(String::from)
            .into(),
        "delay" if fight.number == 0 => [
            "l.await + r.await",
            "let _ = (l, r); 0",
            "let _ = (l, r); KK",
            "let (a, b) = both(l, r).await; a + b",
            "within(10, l).await.unwrap_or(0) + within(10, r).await.unwrap_or(0)",
            "within(5, l).await.unwrap_or(0) + within(5, r).await.unwrap_or(0)",
            "within(10, l).await.unwrap_or(0)",
            "within(10, r).await.unwrap_or(0)",
            "within(10, both(l, r)).await.map_or(0, |(a, b)| a + b)",
            "let (a, b) = both(within(9, l), within(9, r)).await; a.unwrap_or(0) + b.unwrap_or(0)",
            "let (a, b) = both(within(8, l), within(8, r)).await; a.unwrap_or(0) + b.unwrap_or(0)",
            "let (a, b) = both(within(11, l), within(11, r)).await; a.unwrap_or(0) + b.unwrap_or(0)",
            "let (a, b) = both(within(10, l), within(10, r)).await; a.unwrap_or(1) + b.unwrap_or(1)",
        ]
        .map(String::from)
        .into(),
        "delay" if fight.number == 1 => [
            "let _ = trains; 0",
            "let _ = trains; KK",
            "let mut sum = 0; for t in trains { sum += t.await; } sum",
            "all(trains).await.iter().sum()",
            "within(10, all(trains)).await.map_or(0, |v| v.iter().sum())",
            "let mut sum = 0; for t in trains { sum += within(10, t).await.unwrap_or(0); } sum",
            "let mut sum = 0; for t in trains.into_iter().take(1) { sum += within(10, t).await.unwrap_or(0); } sum",
            "let mut jobs = Vec::new(); for t in trains { jobs.push(within(9, t)); } all(jobs).await.iter().flatten().sum()",
            "let mut jobs = Vec::new(); for t in trains { jobs.push(within(11, t)); } all(jobs).await.iter().flatten().sum()",
            "let mut jobs = Vec::new(); for t in trains { jobs.push(within(10, t)); } all(jobs).await.iter().flatten().max().copied().unwrap_or(0)",
            "let mut jobs = Vec::new(); for t in trains { jobs.push(within(10, t)); } all(jobs).await.len() as i32",
        ]
        .map(String::from)
        .into(),
        "delay" if fight.number == 2 => [
            "let _ = (sign, l, r); 0",
            "let _ = (sign, l, r); KK",
            "let _ = sign.await; let (a, b) = both(l, r).await; a + b",
            "let _ = sign.await; let (a, b) = both(within(10, l), within(10, r)).await; a.unwrap_or(0) + b.unwrap_or(0)",
            "let _ = sign.await; let (a, b) = both(within(5, l), within(5, r)).await; a.unwrap_or(0) + b.unwrap_or(0)",
            "let _ = sign; let (a, b) = both(within(8, l), within(8, r)).await; a.unwrap_or(0) + b.unwrap_or(0)",
            "let n = sign.await; within(n, l).await.unwrap_or(0) + within(n, r).await.unwrap_or(0)",
            "let n = sign.await; within(n, l).await.unwrap_or(0)",
            "let n = sign.await; within(n, r).await.unwrap_or(0)",
            "let n = sign.await; within(n, both(l, r)).await.map_or(0, |(a, b)| a + b)",
            "let n = sign.await; let (a, b) = both(within(n - 1, l), within(n - 1, r)).await; a.unwrap_or(0) + b.unwrap_or(0)",
            "let n = sign.await; let (a, b) = both(within(n + 1, l), within(n + 1, r)).await; a.unwrap_or(0) + b.unwrap_or(0)",
        ]
        .map(String::from)
        .into(),
        "deadlock" if fight.number == 0 => [
            "",
            "let mut blue = self.blue.lock().unwrap(); let mut red = self.red.lock().unwrap(); let way = if to_blue { 1 } else { -1 }; *red -= n * way; *blue += n * way;",
            "let mut red = self.red.lock().unwrap(); let mut blue = self.blue.lock().unwrap(); *red -= n; *blue += n;",
            "let mut red = self.red.lock().unwrap(); let mut blue = self.blue.lock().unwrap(); *red += n; *blue -= n;",
            "if to_blue { let mut red = self.red.lock().unwrap(); let mut blue = self.blue.lock().unwrap(); *red -= n; *blue += n; }",
            "let _red = self.red.lock().unwrap(); let _blue = self.blue.lock().unwrap();",
        ]
        .map(String::from)
        .into(),
        "deadlock" if fight.number == 1 => [
            "",
            "let mut b = self.all[to].lock().unwrap(); let mut a = self.all[from].lock().unwrap(); *a -= n; *b += n;",
            "let mut a = self.all[from.min(to)].lock().unwrap(); let mut b = self.all[from.max(to)].lock().unwrap(); *a -= n; *b += n;",
            "let mut a = self.all[from.min(to)].lock().unwrap(); let mut b = self.all[from.max(to)].lock().unwrap(); *a += n; *b -= n;",
            "let mut a = self.all[from.max(to)].lock().unwrap(); let mut b = self.all[from.min(to)].lock().unwrap(); *a += n; *b -= n;",
            "if from < to { let mut a = self.all[from].lock().unwrap(); let mut b = self.all[to].lock().unwrap(); *a -= n; *b += n; }",
        ]
        .map(String::from)
        .into(),
        "deadlock" if fight.number == 2 => [
            "",
            "let _ = ask(&self.red);",
            "let left = ask(&self.red).join().unwrap(); *self.blue.lock().unwrap() = left;",
            "*self.red.lock().unwrap() -= n; let left = ask(&self.red).join().unwrap(); *self.blue.lock().unwrap() = left;",
            "let mut red = self.red.lock().unwrap(); *red -= n.min(*red); let left = ask(&self.red).join().unwrap(); *self.blue.lock().unwrap() = left;",
            "let mut red = self.red.lock().unwrap(); *red -= n.min(*red); *self.blue.lock().unwrap() = *red;",
            "let left = ask(&self.red).join().unwrap(); *self.red.lock().unwrap() -= n.min(left); *self.blue.lock().unwrap() = left;",
            "*self.red.lock().unwrap() = 0; let left = ask(&self.red).join().unwrap(); *self.blue.lock().unwrap() = left;",
        ]
        .map(String::from)
        .into(),
        "dragon" if fight.number == 0 => [
            // Turning it down at any other heat than 10 is wrong too.
            "let mut stove = self.stove.borrow_mut(); if stove.heat < 9 { return Act::Throw; } stove.heat = 0; Act::Duck",
            "let mut stove = self.stove.borrow_mut(); if stove.heat < 11 { return Act::Throw; } stove.heat = 0; Act::Duck",
            "Act::Throw",
            "Act::Duck",
            "self.stove.borrow_mut().heat = 0; Act::Throw",
            "self.stove.borrow_mut().heat = 0; Act::Duck",
            "if self.stove.borrow().heat < KK { Act::Throw } else { Act::Duck }",
            "let mut stove = self.stove.borrow_mut(); if stove.heat >= 10 { stove.heat = 0; } Act::Throw",
            "let mut stove = self.stove.borrow_mut(); stove.heat -= KK; Act::Throw",
            "let mut stove = self.stove.borrow_mut(); if stove.heat < 10 { return Act::Throw; } stove.heat = KK; Act::Duck",
        ]
        .map(String::from)
        .into(),
        "dragon" if fight.number == 1 => [
            "None",
            "Some(KK)",
            "self.pile.borrow_mut().pop()",
            "self.pile.borrow().iter().max().copied()",
            "let mut pile = self.pile.borrow_mut(); if pile.is_empty() { None } else { Some(pile.remove(0)) }",
            "let mut pile = self.pile.borrow_mut(); pile.sort(); if pile.is_empty() { None } else { Some(pile.remove(0)) }",
            "let mut pile = self.pile.borrow_mut(); pile.sort(); let best = pile.pop(); pile.clear(); best",
            "let mut pile = self.pile.borrow_mut(); pile.sort(); Some(pile.pop().unwrap_or(0))",
        ]
        .map(String::from)
        .into(),
        "dragon" if fight.number == 2 => [
            "Act::Throw",
            "Act::Duck",
            "self.stove.borrow_mut().rounds += 1; Act::Throw",
            "self.stove.borrow_mut().rounds = 0; Act::Duck",
            "let mut stove = self.stove.borrow_mut(); stove.rounds += 1; if stove.rounds < KK { return Act::Throw; } stove.rounds = 0; Act::Duck",
            "let mut stove = self.stove.borrow_mut(); stove.rounds += 1; if stove.rounds <= stove.every { return Act::Throw; } stove.rounds = 0; Act::Duck",
            "let mut stove = self.stove.borrow_mut(); stove.rounds += 1; if stove.rounds < stove.every { Act::Throw } else { Act::Duck }",
            "let mut stove = self.stove.borrow_mut(); stove.rounds += 1; if stove.rounds != stove.every { return Act::Throw; } stove.rounds = 0; Act::Duck",
            "let stove = self.stove.borrow(); if stove.rounds + 1 < stove.every { Act::Throw } else { Act::Duck }",
        ]
        .map(String::from)
        .into(),
        "concierge" if fight.number == 1 => [
            "self.night",
            "\"duck\"",
            "\"hop\"",
            "\"ring\"",
            "self.night.split(' ').next().unwrap()",
            "self.night.rsplit(' ').next().unwrap()",
            "let cut = self.night.len().saturating_sub(KK); let word = self.night.get(cut..).unwrap_or(\"\"); self.night = self.night.get(..cut.saturating_sub(1)).unwrap_or(\"\"); word",
            "match self.night.split_once(' ') { Some((word, rest)) => { self.night = rest; word } None => self.night }",
            "match self.night.rsplit_once(' ') { Some((rest, word)) => { self.night = rest; word } None => \"\" }",
            "match self.night.rsplit_once(' ') { Some((rest, _)) => { self.night = rest; rest } None => self.night }",
        ]
        .map(String::from)
        .into(),
        "concierge" if fight.number == 2 => [
            "\"duck\"",
            "\"hop\"",
            "\"ring\"",
            "&self.book[0]",
            "self.book[0].split_once(' ').unwrap().1",
            "self.book[(KK * room.len()) % 14].split_once(' ').unwrap().1",
            "self.book[room.parse::<usize>().unwrap() % 14].split_once(' ').unwrap().1",
            "for line in self.book { if line.starts_with(room) { return line; } } \"\"",
            "for line in self.book { if line.starts_with(room) { return line.split_once(' ').unwrap().1; } } \"\"",
            "for line in self.book { if line.contains(room) { return line.split_once(' ').unwrap().1; } } \"\"",
            "if room.len() == 1 { \"ring\" } else { \"duck\" }",
            "if room.ends_with('1') { \"duck\" } else { \"ring\" }",
        ]
        .map(String::from)
        .into(),
        "ring-door" => [
            "parry()",
            "snooze()",
            "incoming.min(10)",
            "0",
            "10",
            "if round % 2 == 1 { snooze() } else { parry() }",
            "if round % 2 == 0 { snooze() } else { parry() }",
            "if incoming > 10 { parry() } else { snooze() }",
            "if incoming > 10 { parry() } else if incoming > 5 { snooze() } else { incoming }",
            "if incoming > 10 { parry() } else if incoming > 8 { snooze() } else { incoming }",
            "if incoming > 5 { parry() } else { 0 }",
            "match round % 3 { 1 => snooze(), 2 => parry(), _ => incoming.min(10) }",
            "match round % 3 { 1 => incoming.min(10), 2 => snooze(), _ => parry() }",
        ]
        .map(String::from)
        .into(),
        "golem-notes" if fight.number == 1 => ["match note { Some(0) | None => Act::Go, Some(_) => Act::Right(1) }", "match note { Some(0) | None => Act::Go, Some(_) => Act::Right(KK) }"].map(String::from).into(),
        "mineotaur" if fight.number == 1 => ["flying", "let i = bag.iter().position(|t| t.len() > KK).unwrap_or(0); bag.push(flying); bag.remove(i)", "bag.push(flying); let i = bag.iter().position(|t| t.len() > KK).unwrap_or(0); bag.remove(i)", "let i = (0..bag.len()).max_by_key(|&i| bag[i].len()).unwrap(); let t = bag.remove(i); bag.push(flying); t", "bag.push(flying); bag.remove(0)", "bag.push(flying); bag.remove(1)", "std::mem::replace(&mut bag[0], flying)", "bag.push(flying); bag.sort(); bag.remove(0)"].map(String::from).into(),
        "mineotaur" if fight.number == 2 => [
            "",
            "bag.reverse();",
            "let thing = bag.remove(0); bag.push(thing);",
            "let thing = bag.pop().unwrap(); bag.insert(0, thing);",
            "if bag[bag.len() - 1] == wants { let thing = bag.remove(bag.len() - 1); bag.insert(0, thing); }",
            "bag.clear(); bag.push(String::from(\"fist\"));",
        ]
        .map(String::from)
        .into(),
        "mineotaur" => ["bag.remove(0)", "bag.pop().unwrap_or_default()", "String::from(\"fist\")", "bag.clear(); String::from(\"torch\")"].map(String::from).into(),
        "structopus" if fight.number == 1 => [
            "Act::Block",
            "Act::Duck",
            "match arm { Arm::Slap(_) => Act::Block, Arm::Nap => Act::Hit }",
            "match arm { Arm::Slap(n) if n > KK => Act::Duck, Arm::Slap(_) => Act::Block, Arm::Nap => Act::Hit }",
            "match arm { Arm::Slap(n) if n > KK => Act::Duck, Arm::Slap(_) => Act::Block, Arm::Nap => Act::Mend }",
            "match arm { Arm::Slap(n) if n > self.shield => Act::Duck, Arm::Slap(_) => Act::Block, Arm::Nap => Act::Hit }",
            "match arm { Arm::Slap(n) if n > self.shield => Act::Duck, Arm::Slap(n) => { self.shield -= n; Act::Block } Arm::Nap => Act::Hit }",
            "match arm { Arm::Slap(n) if n > self.shield => Act::Duck, Arm::Slap(n) => { self.shield -= n; Act::Block } Arm::Nap => { self.shield += 12; Act::Mend } }",
        ]
        .map(String::from)
        .into(),
        "structopus" if fight.number == 2 => [
            "match arm { Arm::Slap(n) => Act::Block(n), Arm::Nap => Act::Hit, _ => Act::Duck }",
            "match arm { Arm::Slap(n) => Act::Block(n), Arm::Ink => Act::Duck, _ => Act::Hit }",
            "match arm { Arm::Slap(n) => Act::Block(n), Arm::Ink => Act::Duck, Arm::Nap => Act::Hit, _ => Act::Block(KK) }",
            "let now = if matches!(arm, Arm::Again) { self.last } else { arm }; self.last = arm; match now { Arm::Slap(n) => Act::Block(n), Arm::Nap => Act::Hit, _ => Act::Duck }",
        ]
        .map(String::from)
        .into(),
        "structopus" => [
            "Act::Duck",
            "Act::Hit",
            "Act::Block(KK)",
            "match std::mem::replace(&mut self.now, next) { Arm::Slap(_) => Act::Block(KK), Arm::Ink => Act::Duck, Arm::Nap => Act::Hit }",
            "match next { Arm::Slap(n) => Act::Block(n), Arm::Ink => Act::Duck, Arm::Nap => Act::Hit }",
            "match self.now { Arm::Slap(n) => Act::Block(n), Arm::Ink => Act::Duck, Arm::Nap => Act::Hit }",
            "if matches!(std::mem::replace(&mut self.now, next), Arm::Nap) { Act::Hit } else { Act::Duck }",
        ]
        .map(String::from)
        .into(),
        "maybe" if fight.number == 1 => [
            "Act::Wait",
            "Act::Shrug",
            "Act::Say(KK)",
            "if asks.is_none() { Act::Wait } else if asks.is_some_and(|t| t.contains('?')) { Act::Shrug } else { Act::Say(KK) }",
            "if asks.is_none() { Act::Wait } else { Act::Shrug }",
            "match asks.map(|t| t.parse()) { None => Act::Wait, Some(Ok(n)) => Act::Say(n), _ => Act::Shrug }",
            "match asks { None => Act::Wait, Some(t) => Act::Say(t.split('+').map(|p| p.parse().unwrap_or(0)).sum()) }",
        ]
        .map(String::from)
        .into(),
        "maybe" if fight.number == 2 => [
            "Act::Hit",
            "Act::Light",
            "Act::Block(KK)",
            "match seen.parse() { Ok(0) => Act::Hit, Ok(_) => Act::Block(KK), _ if seen.is_empty() => Act::Light, _ => Act::Blow(seen.len()) }",
            "if seen == \"0\" { Act::Hit } else { Act::Light }",
            "match seen.parse() { Ok(0) => Act::Hit, Ok(n) => Act::Block(n), _ => Act::Light }",
            "match seen.parse() { Ok(0) => Act::Hit, Ok(n) => Act::Block(n), _ if seen.is_empty() => Act::Light, _ => Act::Blow(KK) }",
            "match seen.parse() { Ok(n) => Act::Block(n), _ if seen.is_empty() => Act::Light, _ => Act::Blow(seen.len()) }",
        ]
        .map(String::from)
        .into(),
        "maybe" => [
            "Act::Hit",
            "Act::Duck",
            "Act::Block(KK)",
            "Act::Block(9999)",
            "if lid.is_none() { Act::Knock } else if lid == Some(\"yawn\") { Act::Hit } else if lid.is_some_and(|t| t.contains('x')) { Act::Block(KK) } else { Act::Duck }",
            "if lid == Some(\"yawn\") { Act::Hit } else { Act::Duck }",
            "if lid == Some(\"yawn\") { Act::Hit } else { Act::Block(9999) }",
            "if lid == Some(\"yawn\") { Act::Hit } else { Act::Block(8) }",
            "if lid == Some(\"yawn\") { Act::Hit } else if lid.is_none() { Act::Knock } else { Act::Duck }",
        ]
        .map(String::from)
        .into(),
        "coat" if fight.number == 0 => [
            ("Act::Duck", "Act::Jump"),
            ("Act::Jump", "Act::Duck"),
            ("Act::Grab", "Act::Grab"),
            ("Act::Throw", "Act::Throw"),
        ]
        .into_iter()
        .flat_map(|(a, b)| {
            [
                a.to_string(),
                format!("if f.hit() > 0 {{ {a} }} else {{ self.pie = !self.pie; if self.pie {{ Act::Grab }} else {{ Act::Throw }} }}"),
                format!("if f.high() {{ {a} }} else {{ self.pie = !self.pie; if self.pie {{ Act::Grab }} else {{ Act::Throw }} }}"),
                format!("if f.hit() > 0 {{ if f.high() {{ Act::Duck }} else {{ Act::Jump }} }} else {{ {a} }}"),
                format!("if f.hit() > 4 {{ {a} }} else if f.hit() > 0 {{ {b} }} else {{ self.pie = !self.pie; if self.pie {{ Act::Grab }} else {{ Act::Throw }} }}"),
            ]
        })
        .chain(
            [
                "self.pie = !self.pie; if f.hit() == 0 { if self.pie { Act::Grab } else { Act::Throw } } else if f.high() { Act::Duck } else { Act::Jump }",
                "if f.hit() == 0 { self.pie = !self.pie; if self.pie { Act::Throw } else { Act::Grab } } else if f.high() { Act::Duck } else { Act::Jump }",
                "self.pie = !self.pie; if self.pie { Act::Grab } else { Act::Throw }",
            ]
            .map(String::from),
        )
        .collect(),
        "coat" if fight.number == 1 => [
            "Some(Act::Duck)",
            "Some(Act::Jump)",
            "Some(Act::Throw)",
            "None",
            "self.done += 1; if self.done % 2 == 1 { Some(Act::Duck) } else { Some(Act::Jump) }",
            "self.done += 1; if self.done % KK == 0 { Some(Act::Throw) } else if self.done % 2 == 1 { Some(Act::Duck) } else { Some(Act::Jump) }",
            // The verse never gets longer.
            "if self.done == self.verse { self.done = 0; return Some(Act::Throw); } self.done += 1; if self.done % 2 == 1 { Some(Act::Duck) } else { Some(Act::Jump) }",
            // It forgets to start from above.
            "if self.done == self.verse { self.verse += 1; self.done = 0; return Some(Act::Throw); } self.done += 1; if self.done % 2 == 0 { Some(Act::Duck) } else { Some(Act::Jump) }",
            "if self.done == self.verse { self.verse += 1; self.done = 0; return Some(Act::Throw); } self.done += 1; Some(Act::Duck)",
            "if self.done == self.verse { self.verse += 1; self.done = 0; return Some(Act::Throw); } self.done += 1; Some(Act::Jump)",
            "if self.done == self.verse { self.verse += 1; return Some(Act::Throw); } self.done += 1; if self.done % 2 == 1 { Some(Act::Duck) } else { Some(Act::Jump) }",
        ]
        .map(String::from)
        .into(),
        "coat" => [
            "None",
            "Some(0)",
            "Some(1)",
            "Some(2)",
            "Some(row.len() - 1)",
            "(0..row.len()).max_by_key(|i| row[*i].hit())",
            "(0..row.len()).filter(|i| row[*i].awake()).min_by_key(|i| row[*i].hit())",
            "(0..row.len()).find(|i| row[*i].awake())",
            "(0..row.len()).rev().find(|i| row[*i].awake())",
            "(0..row.len()).max_by_key(|i| row[*i].hit()).filter(|i| row[*i].awake())",
            "Some((0..row.len()).filter(|i| row[*i].awake()).max_by_key(|i| row[*i].hit()).unwrap_or(0))",
        ]
        .map(String::from)
        .into(),
        "soup" if fight.number == 1 => ["Act::Lid", "Act::Fish(KK)", "Act::Fish(0)", "Act::Fish(pot.len() - 1)", "Act::Fish(pot.len() / 2)", "if pot.len() % 2 == 0 { Act::Lid } else { Act::Fish(pot.len() / 2) }"].map(String::from).into(),
        "soup" if fight.number == 2 => [
            "vec![]",
            "vec![0]",
            "vec![0, 1]",
            "if air.len() > 1 { vec![air.len() - 1, air.len() - 2] } else { vec![0] }",
            "let mut all: Vec<usize> = (0..air.len()).collect(); all.sort_by_key(|i| -air[*i].size); all.truncate(2); all",
            "let mut all: Vec<usize> = (0..air.len()).collect(); all.sort_by_key(|i| -air[*i].wait); all.truncate(2); all",
            "let mut all: Vec<usize> = (0..air.len()).collect(); all.sort_by_key(|i| air[*i].wait); all.truncate(1); all",
            "(0..air.len()).filter(|i| air[*i].wait == 1).take(2).collect()",
            // The first to burst is easy, but the second one matters just as much.
            "let a = (0..air.len()).min_by_key(|i| air[*i].wait).unwrap(); vec![a, air.len() - 1]",
            "let a = (0..air.len()).min_by_key(|i| air[*i].wait).unwrap(); let b = (0..air.len()).filter(|i| *i != a).max_by_key(|i| air[*i].size); [Some(a), b].into_iter().flatten().collect()",
            "let mut all: Vec<usize> = (0..air.len()).collect(); all.sort_by_key(|i| air[*i].wait - air[*i].size); all.truncate(2); all",
        ]
        .map(String::from)
        .into(),
        "soup" => [
            "Act::Lid",
            "Act::Poke(0)",
            "Act::Poke(air.len().saturating_sub(1))",
            "if air.len() > 1 { Act::Lid } else { Act::Poke(0) }",
            // The lid at the right time, but then just any bubble.
            "if air.iter().filter(|b| b.wait == 1).count() > 1 { Act::Lid } else { Act::Poke(0) }",
            "if air.iter().filter(|b| b.wait == 1).count() > 1 { Act::Lid } else { Act::Poke(air.len().saturating_sub(1)) }",
            "if air.iter().filter(|b| b.wait == 1).count() > 1 { Act::Lid } else { Act::Poke((0..air.len()).max_by_key(|i| air[*i].wait).unwrap_or(0)) }",
            "if air.iter().filter(|b| b.wait == 1).count() > 1 { Act::Lid } else { Act::Poke(air.iter().position(|b| b.wait == 1).unwrap_or(0)) }",
            // The right bubble, but never the lid.
            "Act::Poke((0..air.len()).min_by_key(|i| air[*i].wait).unwrap_or(0))",
            "Act::Poke((0..air.len()).max_by_key(|i| air[*i].size).unwrap_or(0))",
        ]
        .map(String::from)
        .into(),
        _ if fight.start.contains("fn turn(round: i32, incoming: i32) -> i32") => {
            // A move from the forge every other round, and no look at what's coming.
            let every_other = ["parry()", "shout()", "dig_in()", "snooze()"].into_iter().filter(|s| fight.role == Role::Ring && !fight.answer.contains(s));
            let with_moves = every_other.flat_map(|s| [format!("if round % 2 == 1 {{ {s} }} else {{ 0 }}"), format!("if round % 2 == 0 {{ {s} }} else {{ 0 }}"), format!("if round % 2 == 1 {{ {s} }} else {{ incoming.min(10) }}"), format!("if round % 2 == 0 {{ {s} }} else {{ incoming.min(10) }}")]);
            let with_moves: Vec<String> = with_moves.collect();
            (0..=10).map(|n| n.to_string()).chain(with_moves).chain(["incoming.min(10)", "(10 - incoming).max(0)", "if round % 2 == 0 { 0 } else { 10 }", "if round % 2 == 0 { 10 } else { 0 }"].map(String::from)).collect()
        }
        // Only a look to the right, or the arms in the wrong order.
        "golem-maze" if fight.number == 0 => [
            "match right { Tile::Free => Act::Right, Tile::Wall => Act::Left }",
            "match (right, ahead) { (_, Tile::Free) => Act::Go, (Tile::Free, _) => Act::Right, _ => Act::Left }",
        ]
        .map(String::from)
        .into(),
        // The other golems walk, and only one way leads to the star.
        _ => return Vec::new(),
    };
    // Where it says `KK`, any fixed number may be the lucky one.
    all.into_iter().flat_map(|a| if a.contains("KK") { (1..=12).map(|n| a.replace("KK", &n.to_string())).collect() } else { vec![a] }).collect()
}

/// One thing in the odd rounds and another one in the even ones: that's no plan, so it shouldn't win.
/// The Gate and the Mime are about finding such a rhythm, so there it's fine.
#[test]
fn nobody_in_the_ring_falls_for_a_blind_rhythm() {
    const SEEDS: u64 = 24;
    const MOVES: &[&str] = &["0", "5", "10", "parry()", "dig_in()", "shout()", "snooze()", "incoming", "incoming.min(10)"];
    let mut jobs = Vec::new();
    for fight in fights().into_iter().filter(|f| f.role == Role::Ring && !["ring-straw", "ring-gate", "ring-mime"].contains(&f.id.as_str())) {
        let pairs: Vec<String> = MOVES.iter().flat_map(|a| MOVES.iter().map(move |b| format!("if round % 2 == 1 {{ {a} }} else {{ {b} }}"))).collect();
        jobs.extend(pairs.chunks(4).map(|some| (fight.clone(), some.to_vec())));
    }
    check_all(jobs, |shop, (fight, answers)| {
        let bad = who_wins(shop, fight, answers, SEEDS)?;
        if bad.is_empty() { Ok(()) } else { Err(format!("{}:\n{}", place(fight), bad.join("\n"))) }
    });
}

/// The numbers in a fight are thrown with dice. The right answer wins with the lowest ones, and with the highest.
#[test]
fn the_right_answer_wins_with_every_throw() {
    let thrown = |arena: &str, pattern: i32, high: bool| {
        let mut out = String::new();
        let mut rest = arena;
        while let Some(open) = rest.find('{') {
            out += &rest[..open];
            let hole = rest[open..].split_once('}').and_then(|(hole, after)| {
                let (a, b) = hole[1..].split_once("..")?;
                Some((a.parse::<i32>().ok()?, b.parse::<i32>().ok()?, after))
            });
            match hole {
                // One of a few orders of blows.
                Some((a, b, after)) if out.ends_with("match ") => (out, rest) = (format!("{out}{}", (a + pattern).min(b)), after),
                Some((a, b, after)) => (out, rest) = (format!("{out}{}", if high { b } else { a }), after),
                None => (out, rest) = (out + "{", &rest[open + 1..]),
            }
        }
        out + rest
    };
    let jobs: Vec<Fight> = fights().into_iter().filter(|f| !f.arena.is_empty() && f.wants.is_none()).collect();
    check_all(jobs, |shop, fight| {
        let throws: Vec<(i32, bool)> = (0..4).flat_map(|p| [(p, false), (p, true)]).collect();
        let mods: String = throws.iter().enumerate().map(|(i, (p, high))| format!("mod t{i} {{ use super::*;\n{}\n}}\n", thrown(&fight.arena, *p, *high))).collect();
        let calls: String = (0..throws.len()).map(|i| format!("t{i}::fight();")).collect();
        let given = format!("{}\n{}", fight.given, fight.hidden);
        match shop.judge(&Job::Arena { given, code: fight.answer.clone(), files: Vec::new(), arena: format!("{mods}pub fn fight() {{ {calls} }}") }) {
            Verdict::Ran(run) => {
                let wins = run.events.iter().filter(|e| matches!(e, Event::Win(_))).count();
                if wins == throws.len() { Ok(()) } else { Err(format!("{}: the answer only wins {wins} of {}: {:?}", place(fight), throws.len(), run.end)) }
            }
            other => Err(format!("{}: {other:?}", place(fight))),
        }
    });
}

/// Two bubbles that burst in the same round: it doesn't matter which one you take first.
#[test]
fn the_soup_takes_every_right_answer() {
    if !only(5) {
        return;
    }
    let fight = fights().into_iter().find(|f| f.id == "soup" && f.number == 2).unwrap();
    let sorted = |key: &str| format!("fn poke(air: &[Bubble]) -> Vec<usize> {{\n    let mut all: Vec<usize> = (0..air.len()).collect();\n    all.sort_by_key(|i| ({key}));\n    all.into_iter().take(2).collect()\n}}\n");
    let ways = ["(air[*i].wait, air[*i].size)", "(air[*i].wait, -air[*i].size)", "(air[*i].wait, -(*i as i32))", "(air[*i].wait, (*i as i32 - 2).abs())"];
    let jobs: Vec<(String, u64)> = ways.iter().flat_map(|w| (0..8).map(|seed| (sorted(w), seed))).collect();
    check_all(jobs, |shop, (code, seed)| {
        let prepared = Prepared::new(&fight, &mut Rng::new(*seed));
        match shop.judge(&prepared.job(code, &[])) {
            Verdict::Ran(run) if spell::score(&prepared, &run).won => Ok(()),
            other => Err(format!("{code} with numbers {seed}: {other:?}")),
        }
    });
}

/// What a monster brings along is there because you need it. Left over from another problem, it only confuses.
#[test]
fn nobody_brings_code_that_nobody_needs() {
    for fight in fights() {
        let words: Vec<&str> = fight.given.lines().filter(|l| !l.starts_with("//")).filter_map(|l| l.trim_start_matches("pub ").strip_prefix("fn ").or(l.strip_prefix("enum ")).or(l.strip_prefix("struct ")).or(l.strip_prefix("type "))).filter_map(|l| l.split(|c: char| !c.is_alphanumeric() && c != '_').next()).collect();
        let all = format!("{} {} {} {}", fight.answer, fight.hidden, fight.arena, Prepared::new(&fight, &mut Rng::new(1)).turns.iter().map(|(_, run)| run.as_str()).collect::<Vec<_>>().join(" "));
        for word in words {
            assert!(tokens::uses(&all, word), "{}: brings `{word}`, and doesn't need it", place(&fight));
        }
    }
}

/// In the file, the first option is the right one. So if Rust refuses the code, that's the one that has to say so.
#[test]
fn the_first_option_is_the_right_one() {
    for lesson in floors().into_iter().flat_map(|f| f.lessons) {
        for beat in &lesson.beats {
            if let Beat::Guess { options, error, .. } = beat {
                assert_eq!(options[0].contains("refuse"), error.is_some(), "{}: {options:?}", lesson.id);
            }
        }
    }
}

/// "Your turn" in a lesson: it isn't done before you've done something.
#[test]
fn no_exercise_is_done_from_the_start() {
    let mut jobs = Vec::new();
    for lesson in floors().into_iter().flat_map(|f| f.lessons) {
        for beat in &lesson.beats {
            if let Beat::Try { code, prints, ban, .. } = beat
                && !ban.iter().any(|w| tokens::uses(code, w))
            {
                jobs.push((lesson.id.clone(), code.clone(), prints.clone()));
            }
        }
    }
    check_all(jobs, |shop, (id, code, prints)| match shop.judge(&Job::Program(code.clone())) {
        Verdict::Ran(run) if output(&run.events) == *prints => Err(format!("{id}: the exercise is solved as it stands")),
        _ => Ok(()),
    });
}

#[test]
fn a_lazy_answer_beats_nobody() {
    const SEEDS: u64 = 12;
    let mut jobs = Vec::new();
    for fight in fights().into_iter().filter(|f| !f.arena.is_empty() && (f.role != Role::Golem || !lazy_answers(f).is_empty())) {
        let answers = lazy_answers(&fight);
        assert!(!answers.is_empty() || fight.id == "ring-straw", "{}: think of some lazy answers for it", place(&fight));
        // Not too many at once: a program may only tell so much.
        // And a golem that walks into a wall ends its whole program, so it goes alone.
        let many = match fight.role {
            Role::Golem => 1,
            // These really wait for each other, and that takes a while.
            _ if fight.id == "deadlock" => 1,
            _ => 4,
        };
        jobs.extend(answers.chunks(many).map(|some| (fight.clone(), some.to_vec())));
    }
    check_all(jobs, |shop, (fight, answers)| {
        let bad = who_wins(shop, fight, answers, if fight.id == "deadlock" { 4 } else { SEEDS })?;
        if bad.is_empty() { Ok(()) } else { Err(format!("{}:\n{}", place(fight), bad.join("\n"))) }
    });
}

/// Which of these answers win against it, and how often. Each of them is only the inside of the function.
fn who_wins(shop: &Workshop, fight: &Fight, answers: &[String], seeds: u64) -> Result<Vec<String>, String> {
    // All of them in one program: many battles with other numbers each, one after the other.
    // Everything up to where the function begins. Some want you to write its first line yourself.
    // And some have no tags yet, so not even the first line compiles.
    let untagged = matches!(fight.error.as_deref(), Some("E0106" | "E0726"));
    let code = if fight.start.contains("fn ") && !untagged { &fight.start } else { &fight.answer };
    let open = code.rfind("fn ").and_then(|at| Some(at + code[at..].find("{\n")?)).unwrap();
    let inner = code[..open].lines().rfind(|l| l.contains("fn ")).unwrap().starts_with(' ');
    let arms: String = answers.iter().enumerate().map(|(i, a)| format!("{i} => {{ {a} }}\n")).collect();
    let lazy = format!(
        "{}{{ match LAZY.load(std::sync::atomic::Ordering::Relaxed) {{ {arms} _ => unreachable!() }} }}{}\nstatic LAZY: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);",
        &code[..open],
        if inner { "}" } else { "" },
    );
    let mut arena = String::new();
    let mut calls = String::new();
    for seed in 0..seeds {
        arena += &format!("mod s{seed} {{ use super::*;\n{}\n}}\n", Prepared::new(fight, &mut Rng::new(seed)).arena);
        calls += &format!("s{seed}::fight();");
    }
    arena += &format!("pub fn fight() {{ for n in 0..{} {{ LAZY.store(n, std::sync::atomic::Ordering::Relaxed); say(format!(\"lazy {{n}}\")); {calls} }} }}", answers.len());
    let given = format!("{}\n{}", fight.given, fight.hidden);
    match shop.judge(&Job::Arena { given, code: lazy, files: Vec::new(), arena }) {
        Verdict::Ran(run) => {
            let (mut now, mut wins) = (0, vec![0; answers.len()]);
            for event in &run.events {
                match event {
                    Event::Say(text) if text.starts_with("lazy ") => now = text[5..].parse().unwrap(),
                    Event::Win(_) => wins[now] += 1,
                    _ => {}
                }
            }
            if run.end != End::Finished || now + 1 != answers.len() {
                return Err(format!("{}: only came to {now} of {answers:#?}: {:?}", place(fight), run.end));
            }
            let bad: Vec<String> = wins.iter().zip(answers).filter(|(w, _)| **w > 0).map(|(w, a)| format!("  `{a}` wins {w} of {seeds}")).collect();
            Ok(bad)
        }
        other => Err(format!("{}: {other:?}", place(fight))),
    }
}

/// Whoever says `Pending` and rings at once is asked forever, and the clock stands still. The game says so, and doesn't
/// only say that it takes too long.
#[test]
fn a_bell_that_never_stops_ringing_is_explained() {
    let floors = content::load().unwrap();
    let bell = floors.iter().flat_map(|f| &f.fights).find(|f| f.id == "doorbell").unwrap().problem(2);
    let hasty = bell.answer.replace("let b = cx.waker().clone();", "cx.waker().wake_by_ref();").replace("door.bell.set(Some(b));", "");
    assert_ne!(hasty, bell.answer);
    let prepared = Prepared::new(&bell, &mut Rng::new(1));
    let Verdict::Ran(run) = Workshop::open().unwrap().judge(&prepared.job(&hasty, &[])) else { panic!("it doesn't even run") };
    let text = run.events.iter().find_map(|e| if let Event::Panic { text, .. } = e { Some(text.clone()) } else { None }).unwrap();
    assert!(rust_dungeon::lint::explain_panic(&text).contains("rings the bell each time"), "{text}");
}
