//! A robot plays the whole game, through the same keys and screens as you.
//!
//! It walks, reads every lesson, types every answer into the editor and fights everything in its
//! way. If a door doesn't open, a screen gets stuck or something crashes, this test finds it.

use ratatui::{
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
    layout::Rect,
};
use rust_dungeon::{
    content::{Beat, Fight},
    dungeon::What,
    game::Game,
    rng::Rng,
    screens::{Pile, Title},
};
use std::time::{Duration, Instant};

struct Robot {
    game: Game,
    pile: Pile,
    buf: Buffer,
    rng: Rng,
}

impl Robot {
    fn new(seed: u64, width: u16, height: u16) -> Self {
        let game = Game::new(None, Rng::new(seed)).unwrap();
        let mut robot = Self {
            game,
            pile: Pile::new(Box::new(Title::default())),
            buf: Buffer::empty(Rect::new(0, 0, width, height)),
            rng: Rng::new(seed + 1),
        };
        robot.tick(0.1);
        robot
    }

    fn tick(&mut self, dt: f32) {
        self.pile.tick(&mut self.game, dt);
        self.pile.draw(&self.game, &mut self.buf);
        assert!(!self.footer().contains('…'), "keys cut off: {}", self.footer());
        // The same mark at the right edge means that something said in a fight didn't fit.
        let edge = self.buf.area.right() - 1;
        for y in self.buf.area.top()..self.buf.area.bottom() {
            assert!(self.buf[(edge, y)].symbol() != "…", "cut off: {}", self.rows()[y as usize]);
        }
    }

    fn press(&mut self, code: KeyCode) {
        self.pile.key(KeyEvent::new(code, KeyModifiers::NONE), &mut self.game);
        self.tick(0.05);
    }

    fn ctrl(&mut self, letter: char) {
        self.pile.key(KeyEvent::new(KeyCode::Char(letter), KeyModifiers::CONTROL), &mut self.game);
        self.tick(0.05);
    }

    fn rows(&self) -> Vec<String> {
        let area = self.buf.area;
        (0..area.height).map(|y| (0..area.width).map(|x| self.buf[(x, y)].symbol()).collect()).collect()
    }

    /// The row of keys at the bottom says which screen this is.
    fn footer(&self) -> String {
        self.rows().pop().unwrap()
    }

    /// Everything on the screen as one line, with single spaces.
    fn words(&self) -> String {
        let text: String = self.rows().join(" ").replace(['│', '╭', '╮', '╰', '╯', '─'], " ");
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// Lets time pass until the footer says this. The compiler needs real time, so we really wait.
    fn wait_for(&mut self, what: &str) {
        let started = Instant::now();
        while !self.footer().contains(what) {
            assert!(started.elapsed() < Duration::from_secs(40), "waited for {what:?} in vain:\n{}", self.rows().join("\n"));
            self.tick(0.1);
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    fn write_code(&mut self, code: &str) {
        for _ in 0..60 {
            self.ctrl('k');
        }
        self.pile.paste(code.trim());
        self.tick(0.05);
    }

    /// The words to the right of the box with the code, as one line.
    /// The left half of the window first, then the right one: that's how you read two panels side by side.
    fn words_in_halves(&self) -> String {
        let half = self.buf.area.width as usize / 2;
        let rows = self.rows();
        let left = rows.iter().map(|r| r.chars().take(half).collect::<String>());
        let right = rows.iter().map(|r| r.chars().skip(half).collect::<String>());
        let text: String = left.chain(right).collect::<Vec<_>>().join(" ").replace(['│', '╭', '╮', '╰', '╯', '─'], " ");
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    }
    fn words_beside(&self) -> String {
        let beside = |r: String| r.rfind(['│', '╮', '╯']).map(|at| r[at + 3..].to_string()).unwrap_or(r);
        let text: String = self.rows().into_iter().map(beside).collect::<Vec<_>>().join(" ");
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// The code fight on the screen, found by its name and by what is still unbeaten.
    fn fight_on_screen(&self) -> Fight {
        let title = self.rows()[0].clone();
        let all: Vec<&Fight> = self.game.floors.iter().flat_map(|f| &f.fights).chain(self.game.wardrobe.fights()).filter(|f| title.contains(&f.name)).collect();
        // "Nope's Sister" is not "Nope".
        let longest = all.iter().map(|f| f.name.len()).max().unwrap_or(0);
        let all: Vec<&Fight> = all.into_iter().filter(|f| f.name.len() == longest).collect();
        let part = title.split("part ").nth(1).and_then(|p| p[..1].parse::<usize>().ok()).unwrap_or(1);
        let fight = *all.get(part - 1).unwrap_or_else(|| panic!("no fight for {title}"));
        self.game.meet(&fight.id).unwrap()
    }

    /// Looks at the screen and does the next sensible thing.
    fn act(&mut self) {
        let footer = self.footer();
        let has = |s: &str| footer.contains(s);
        if has("next thing") {
            let before = self.game.save.dungeon.as_ref().unwrap().hero;
            self.press(KeyCode::Tab);
            for _ in 0..60 {
                self.tick(0.1);
                if !self.footer().contains("next thing") {
                    return;
                }
            }
            if self.game.save.dungeon.as_ref().unwrap().hero == before {
                // Something is in the way. Shuffle about.
                let way = *self.rng.pick(&[KeyCode::Left, KeyCode::Right, KeyCode::Up, KeyCode::Down]);
                self.press(way);
            }
        } else if has("fight") {
            let fight = self.fight_on_screen();
            self.write_code(&fight.answer);
            self.ctrl('r');
            self.wait_for("go on");
            self.press(KeyCode::Enter);
        } else if has("show me") {
            self.ctrl('t');
            self.ctrl('r');
            self.wait_for("go on");
            self.press(KeyCode::Enter);
        } else if has("run away") {
            let moves = 2 + self.game.save.runes.len();
            let pick = (b'1' + self.rng.below(moves.min(9)) as u8) as char;
            let pass = self.rng.chance(15);
            self.press(KeyCode::Char(if pass { ' ' } else { pick }));
            self.settle();
        } else if has("guess") || has("answer") {
            let pick = (b'1' + self.rng.below(2) as u8) as char;
            self.press(KeyCode::Char(pick));
        } else if has("read more") {
            self.press(KeyCode::Char('m'));
            self.press(KeyCode::Char('r'));
            assert!(self.words().contains("https://doc.rust-lang.org/stable/"));
            self.press(KeyCode::Esc);
            self.press(KeyCode::Enter);
        } else {
            self.press(KeyCode::Enter);
            self.settle();
        }
    }

    /// Waits while a scrap shows what happened.
    fn settle(&mut self) {
        for _ in 0..200 {
            if !self.footer().trim().is_empty() {
                return;
            }
            self.tick(0.2);
        }
        panic!("the screen never settles:\n{}", self.rows().join("\n"));
    }
}

fn play_through(seed: u64, width: u16, height: u16) {
    let mut robot = Robot::new(seed, width, height);
    robot.press(KeyCode::Enter);
    assert!(robot.words().contains("Choose who you are"));
    robot.press(KeyCode::Right);
    robot.press(KeyCode::Enter);
    assert_eq!(robot.game.save.hero, "him");
    let floors = robot.game.floors.len();
    for number in 1..=floors {
        for step in 0.. {
            assert!(step < 1500, "floor {number} takes forever:\n{}", robot.rows().join("\n"));
            let d = robot.game.save.dungeon.as_ref().unwrap();
            if d.floor == number && d.find(&What::Stairs).is_some() {
                break;
            }
            robot.act();
        }
        let floor = &robot.game.floors[number - 1];
        let known: Vec<&str> = robot.game.save.runes.iter().map(|(r, _)| r.as_str()).collect();
        assert!(floor.lessons.iter().all(|l| known.contains(&l.id.as_str())), "missing runes: {known:?}");
        // Down the stairs, if there is a next floor.
        for _ in 0..200 {
            if number == floors || robot.game.save.dungeon.as_ref().unwrap().floor > number {
                break;
            }
            robot.act();
        }
    }
    // The last thing they call you comes after the last boss, back on the map.
    for _ in 0..20 {
        if robot.footer().contains("next thing") {
            break;
        }
        robot.act();
    }
    let ranks = robot.game.ranks().len();
    assert_eq!((robot.game.rank(), robot.game.save.rank_seen), (ranks, ranks), "every rank was handed out");
}

impl Drop for Robot {
    fn drop(&mut self) {
        let s = &self.game.save;
        println!(
            "beaten {}, scraps {}, faints {}, gear {:?}, errors {:?}, sparks {:?}",
            s.beaten.len(), s.scraps_won, s.faints, s.gear, s.errors, s.calls
        );
    }
}

#[test]
fn a_robot_finishes_the_game_in_a_small_window() {
    play_through(1, 80, 24);
}

#[test]
fn a_robot_finishes_the_game_in_a_big_window() {
    play_through(2, 140, 45);
}

/// Somebody who knows Rust jumps down the hole and fights the boss at once.
#[test]
fn the_hole_leads_to_the_boss_and_out_again() {
    let mut robot = Robot::new(4, 100, 30);
    robot.press(KeyCode::Enter);
    while !robot.footer().contains("next thing") {
        robot.act();
    }
    let d = robot.game.save.dungeon.as_mut().unwrap();
    let hole = d.find(&What::Hole).unwrap().at;
    let way = d.way_to(hole, false).unwrap();
    d.hero = if way.len() > 1 { way[way.len() - 2] } else { d.hero };
    let key = match (hole.0 - d.hero.0, hole.1 - d.hero.1) {
        (1, _) => KeyCode::Right,
        (-1, _) => KeyCode::Left,
        (_, 1) => KeyCode::Down,
        _ => KeyCode::Up,
    };
    robot.press(key);
    assert!(robot.footer().contains("next thing"), "the first step only warns");
    robot.press(key);
    for _ in 0..40 {
        if robot.game.save.cleared.contains(&1) {
            break;
        }
        robot.act();
    }
    let floor = robot.game.floors[0].clone();
    assert!(floor.lessons.iter().all(|l| robot.game.knows(&l.id)), "you know the whole floor");
    let d = robot.game.save.dungeon.as_ref().unwrap();
    let stairs = d.find(&What::Stairs).expect("there are stairs").at;
    assert!(d.way_to(stairs, false).is_some(), "and you can get to them");
}

fn without_marks(text: &str) -> String {
    let plain: String = text.chars().filter(|c| !"`«»‹›⟦⟧⟨⟩".contains(*c)).collect();
    plain.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Every word of every lesson and task must fit on the smallest screen.
#[test]
fn nothing_is_cut_off_for_whoever_picks_the_first_answer() {
    nothing_is_cut_off(1);
}

#[test]
fn nothing_is_cut_off_for_whoever_picks_the_second_answer() {
    nothing_is_cut_off(2);
}

#[test]
fn nothing_is_cut_off_for_whoever_picks_the_third_answer() {
    nothing_is_cut_off(3);
}

/// The task and every hint, in a small window, in the ones that open by themselves on Windows and
/// on a Mac, and in bigger ones.
#[test]
fn every_task_and_every_hint_can_be_read_to_the_end() {
    let mut missing = Vec::new();
    for (width, height) in [(80, 24), (100, 30), (115, 30), (116, 24), (120, 30), (149, 40), (200, 60), (90, 50)] {
        let mut robot = Robot::new(3, width, height);
        let wardrobe = robot.game.wardrobe.clone();
        robot.game.save.gear = wardrobe.gear.iter().map(|g| g.id.clone()).collect();
        let floors = robot.game.floors.clone();
        let problems = floors.iter().flat_map(|f| &f.fights).flat_map(|f| (0..f.problems()).map(|n| f.problem(n)));
        for fight in problems.chain(wardrobe.fights().cloned()) {
            let screen = rust_dungeon::screens::fight(fight.clone(), &mut robot.game);
            robot.pile = Pile::new(screen);
            robot.tick(0.1);
            // The code that's already there: next to yours, or below it after a Ctrl+G.
            if robot.words().contains("more: Ctrl+G") {
                robot.ctrl('g');
                for line in fight.given.lines().filter(|l| !l.trim().is_empty()) {
                    if !robot.rows().iter().any(|r| r.contains(line.trim())) {
                        missing.push(format!("{} {} at {width}x{height}: {line:?}\n{}", fight.id, fight.number + 1, robot.rows().join("\n")));
                    }
                }
                robot.ctrl('g');
            }
            let mut expect = |robot: &Robot, text: &str| {
                let text = &without_marks(text);
                if !robot.words().contains(text) && !robot.words_in_halves().contains(text) {
                    missing.push(format!("{} {} at {width}x{height}: {text:?}\n{}", fight.id, fight.number + 1, robot.rows().join("\n")));
                }
            };
            expect(&robot, &fight.goal);
            for hint in &fight.hints {
                robot.ctrl('t');
                expect(&robot, hint);
            }
        }
    }
    assert!(missing.is_empty(), "{} texts don't fit:\n{}", missing.len(), missing.iter().take(5).cloned().collect::<Vec<_>>().join("\n\n"));
}

fn nothing_is_cut_off(pick: usize) {
    let mut robot = Robot::new(3, 80, 24);
    let mut missing = Vec::new();
    let floors = robot.game.floors.clone();
    for floor in &floors {
        for lesson in &floor.lessons {
            robot.game.save.read = vec![lesson.id.clone()];
            robot.game.enter_floor(floor.number);
            robot.pile = Pile::new(robot_notebook(&mut robot.game));
            robot.press(KeyCode::Enter);
            for (i, beat) in lesson.beats.iter().enumerate() {
                robot.tick(30.0);
                let mut expect = |robot: &Robot, text: &str| {
                    let text = &without_marks(text);
                    if !robot.words().contains(text) && !robot.words_beside().contains(text) {
                        missing.push(format!("floor {} {} beat {}: {text:?}\n{}", floor.number, lesson.id, i + 1, robot.rows().join("\n")));
                    }
                };
                match beat {
                    Beat::Scene { say, .. } => expect(&robot, say),
                    Beat::Watch { steps, prints, .. } => {
                        for (n, step) in steps.iter().enumerate() {
                            robot.tick(30.0);
                            expect(&robot, &step.say);
                            if n + 1 < steps.len() {
                                robot.press(KeyCode::Enter);
                            } else if let Some(last) = prints.as_ref().and_then(|p| p.trim_end().lines().last()) {
                                expect(&robot, "It prints:");
                                expect(&robot, last);
                            }
                        }
                    }
                    Beat::Guess { say, right, wrong, options, .. } => {
                        expect(&robot, say);
                        for option in options {
                            expect(&robot, option);
                        }
                        robot.press(KeyCode::Char(char::from(b'0' + pick.min(options.len()) as u8)));
                        wait_for_truth(&mut robot);
                        if !robot.words().contains(&without_marks(right)) {
                            expect(&robot, wrong);
                        }
                    }
                    Beat::Point { say, right, wrong, line, .. } => {
                        expect(&robot, say);
                        // Whoever picks the first one walks down to the right line here.
                        for _ in 1..if pick == 1 { *line } else { pick } {
                            robot.press(KeyCode::Down);
                        }
                        robot.press(KeyCode::Enter);
                        wait_for_truth(&mut robot);
                        if !robot.words().contains(&without_marks(right)) {
                            expect(&robot, wrong);
                        }
                    }
                    Beat::Try { say, done, .. } => {
                        expect(&robot, say);
                        robot.ctrl('t');
                        robot.ctrl('r');
                        robot.wait_for("go on");
                        expect(&robot, done);
                    }
                }
                robot.press(KeyCode::Enter);
            }
            assert!(robot.footer().contains("read more"), "{}", robot.rows().join("\n"));
            let words = robot.words();
            assert!(words.contains(&without_marks(&lesson.remember)), "{}: remember\n{}", lesson.id, robot.rows().join("\n"));
        }
    }
    assert!(missing.is_empty(), "{} texts don't fit:\n{}\n\n{}", missing.len(), missing.iter().filter_map(|m| m.lines().next()).collect::<Vec<_>>().join("\n"), missing.join("\n\n"));
}

/// The compiler's own answer appears a moment after the guess, and pushes the text down.
fn wait_for_truth(robot: &mut Robot) {
    for _ in 0..4000 {
        let words = robot.words();
        if words.contains("It prints:") || words.contains("error[") || words.contains("error on line") {
            break;
        }
        robot.tick(0.1);
        std::thread::sleep(Duration::from_millis(2));
    }
    robot.tick(30.0);
}

fn robot_notebook(_game: &mut Game) -> Box<dyn rust_dungeon::screens::Screen> {
    rust_dungeon::screens::notebook()
}

/// Makes everything there is to make at the forge, and beats everybody in the ring with it.
#[test]
fn everything_at_the_forge_can_be_won() {
    let mut robot = Robot::new(8, 80, 24);
    robot.game.enter_floor(robot.game.floors.len());
    for _ in 0..80 {
        robot.pile = Pile::new(rust_dungeon::screens::forge(&robot.game));
        robot.tick(0.1);
        let all: Vec<String> = robot.game.wardrobe.fights().map(|f| f.id.clone()).collect();
        let Some(next) = all.iter().find(|id| !robot.game.save.beaten.contains_key(*id)) else { break };
        let name = robot.game.fight(next).unwrap().name.clone();
        for _ in 0..all.len() + 2 {
            if robot.rows().iter().any(|r| r.contains('▶') && r.contains(&name)) {
                break;
            }
            robot.press(KeyCode::Down);
        }
        robot.press(KeyCode::Enter);
        robot.act();
        assert!(robot.footer().contains("skip"), "you see how it's made: {next}");
        robot.press(KeyCode::Enter);
        assert!(robot.footer().contains("put it on"), "{next}:\n{}", robot.rows().join("\n"));
        robot.press(KeyCode::Enter);
    }
    let own = &robot.game.save.gear;
    let missing: Vec<_> = robot.game.wardrobe.gear.iter().filter(|g| g.puzzle.is_some() && !own.contains(&g.id)).map(|g| &g.id).collect();
    assert!(missing.is_empty(), "{missing:?}");
    assert_eq!(robot.game.skills().len(), 8);
    assert_eq!(robot.game.save.hp, 30, "nothing of it makes you stronger");
}

/// Strays: every one of them can be met and beaten, and all of a floor bring something for Lint.
#[test]
fn every_stray_can_be_beaten() {
    let mut robot = Robot::new(9, 80, 24);
    for (number, prize) in [(1, "blue-lint"), (2, "ember-lint"), (3, "stamped-lint"), (4, "returned-lint"), (5, "floury-lint"), (6, "stage-lint")] {
        robot.game.enter_floor(number);
        let floor = robot.game.floors[number - 1].clone();
        for stray in floor.fights.iter().filter(|f| f.role == rust_dungeon::content::Role::Stray) {
            assert!(!robot.game.owns(prize));
            let d = robot.game.save.dungeon.as_ref().unwrap();
            assert!(d.find(&What::Stray(stray.id.clone())).is_some(), "{} walks around", stray.id);
            robot.pile = Pile::new(rust_dungeon::screens::fight(stray.clone(), &mut robot.game));
            robot.tick(0.1);
            robot.act();
            let d = robot.game.save.dungeon.as_ref().unwrap();
            assert!(d.find(&What::Stray(stray.id.clone())).is_none(), "{} is gone", stray.id);
        }
        assert!(robot.game.owns(prize));
    }
}

/// Somebody who wants an error isn't impressed by code that works, or by another error.
#[test]
fn nope_wants_its_own_error() {
    let mut robot = Robot::new(9, 80, 24);
    let nope = robot.game.fight("nope").unwrap().clone();
    robot.pile = Pile::new(rust_dungeon::screens::fight(nope.clone(), &mut robot.game));
    for (code, says) in [(nope.start.as_str(), "delighted"), ("fn nope() { let a: i32 = true; }", "You need E0384")] {
        robot.write_code(code);
        robot.ctrl('r');
        let started = Instant::now();
        while !robot.words().contains(says) || !robot.footer().contains("fight") {
            assert!(started.elapsed() < Duration::from_secs(20), "{says}\n{}", robot.rows().join("\n"));
            robot.tick(0.1);
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    assert!(robot.game.save.beaten.is_empty());
}

/// The three places for code, one after the other, in one fight.
/// "That's what Rust complains about", says its task. So you see the complaint before you hear what's missing.
#[test]
fn the_compiler_comes_before_the_word_that_a_monster_wants_to_see() {
    let mut robot = Robot::new(7, 100, 30);
    let another_way = "fn miles(hours: u32) -> u32 {\n    let ticket = std::future::ready(hours * 60);\n    run(ticket)\n}";
    let nobody_travels = "async fn trip(a: u32, b: u32) -> u32 {\n    a + b\n}";
    for (id, code, says) in [("ticket-machine", "", "E0277"), ("paper-ticket", another_way, "That would work"), ("sleepyhead", nobody_travels, "That would work")] {
        let fight = robot.game.fight(id).unwrap().clone();
        robot.pile = Pile::new(rust_dungeon::screens::fight(fight, &mut robot.game));
        if !code.is_empty() {
            robot.write_code(code);
        }
        robot.ctrl('r');
        let started = Instant::now();
        while !robot.words().contains(says) {
            assert!(started.elapsed() < Duration::from_secs(20), "{says}\n{}", robot.rows().join("\n"));
            assert!(says != "E0277" || !robot.words().contains("beaten with"), "{}", robot.words());
            robot.tick(0.1);
            std::thread::sleep(Duration::from_millis(2));
        }
    }
}

#[test]
fn a_fight_can_be_won_with_a_file() {
    let mut robot = Robot::new(6, 80, 24);
    let fight = robot.game.fight("flincher").unwrap().clone();
    let screen = rust_dungeon::screens::fight(fight.clone(), &mut robot.game);
    robot.pile = Pile::new(screen);
    robot.write_code(&fight.answer);
    // The scratch pad knows the answer.
    robot.ctrl('n');
    robot.write_code("println!(\"it says {}\", strike(3) * 100);");
    robot.ctrl('r');
    let started = Instant::now();
    while !robot.words().contains("it says 600") {
        assert!(started.elapsed() < Duration::from_secs(20), "{}", robot.rows().join("\n"));
        robot.tick(0.1);
        std::thread::sleep(Duration::from_millis(2));
    }
    // A new file: first the game makes one, then it's handed in as it is, and then with an answer.
    robot.ctrl('n');
    let path = std::env::temp_dir().join(format!("flincher-{}.rs", std::process::id()));
    let _ = std::fs::remove_file(&path);
    robot.pile.paste(&format!("'{}'\n", path.display()));
    robot.tick(0.1);
    robot.ctrl('s');
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("fn strike"), "{text}");
    robot.ctrl('r');
    for _ in 0..2000 {
        robot.tick(0.1);
        std::thread::sleep(Duration::from_millis(2));
        if robot.words().contains("error[") {
            break;
        }
    }
    assert!(robot.words().contains("error[E0308]"), "{}", robot.rows().join("\n"));
    std::fs::write(&path, text.replace(fight.start.trim_matches('\n'), fight.answer.trim_matches('\n'))).unwrap();
    robot.ctrl('r');
    robot.wait_for("go on");
    std::fs::remove_file(&path).unwrap();
    assert!(robot.game.save.beaten.contains_key("flincher"));
}

/// Fight somebody again from the notebook: another problem, and no second prize.
#[test]
fn a_monster_you_have_beaten_gives_you_another_problem() {
    let mut robot = Robot::new(6, 80, 24);
    robot.press(KeyCode::Enter);
    while !robot.footer().contains("next thing") {
        robot.act();
    }
    let first = robot.game.meet("nameless-blob").unwrap();
    robot.game.win_fight(&first, Default::default());
    let shards = robot.game.save.shards;
    robot.press(KeyCode::Char('n'));
    robot.press(KeyCode::Tab);
    robot.press(KeyCode::Tab);
    assert!(robot.footer().contains("new problem"), "{}", robot.footer());
    robot.press(KeyCode::Enter);
    let second = robot.game.meet("nameless-blob").unwrap();
    assert_ne!(second.goal, first.goal);
    assert!(robot.words().contains(&without_marks(&second.goal)));
    robot.write_code(&second.answer);
    robot.ctrl('r');
    robot.wait_for("go on");
    assert!(robot.words().contains("Fight it again"));
    robot.press(KeyCode::Enter);
    assert!(robot.footer().contains("new problem"), "back in the notebook: {}", robot.footer());
    assert_eq!(robot.game.save.shards, shards);
    assert_eq!(robot.game.meet("nameless-blob").unwrap().number, 2);
}

/// Somebody closes the window in the middle of a line. The next day it's all still there.
#[test]
fn closing_the_window_halfway_loses_nothing() {
    let folder = std::env::temp_dir().join(format!("rust-dungeon-halfway-{}", std::process::id()));
    let path = folder.join("save.json");
    let mut robot = Robot::new(7, 80, 24);
    robot.game.path = Some(path.clone());
    robot.game.save.hero = "her".into();
    robot.game.enter_floor(1);
    // The second problem is the open one.
    let first = robot.game.meet("nameless-blob").unwrap();
    robot.game.solved(&first);
    let open = robot.game.meet("nameless-blob").unwrap();
    robot.pile = Pile::new(rust_dungeon::screens::fight(open.clone(), &mut robot.game));
    robot.write_code("fn strike(arms: i32, legs: i32) -> i32 {\n    let li");
    robot.tick(2.0);
    drop(robot);
    let mut game = Game::new(Some(path), Rng::new(8)).unwrap();
    let again = game.meet("nameless-blob").unwrap();
    assert_eq!((again.number, &again.goal), (1, &open.goal));
    let mut robot = Robot::new(9, 80, 24);
    robot.pile = Pile::new(rust_dungeon::screens::fight(again, &mut game));
    robot.game = game;
    robot.tick(0.1);
    assert!(robot.words().contains("let li"), "{}", robot.rows().join("\n"));
    std::fs::remove_dir_all(folder).unwrap();
}
