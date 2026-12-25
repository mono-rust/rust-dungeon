// This file is not part of the game program. The game pastes it into the little program it builds
// around your code, so that it can call your function, survive a panic, and stop a memory leak.
// Lines that start with the invisible character \u{1} are messages to the game. Everything else
// that gets printed came from you.

#[allow(warnings)]
mod dungeon {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

    /// Counts every byte your code asks for. Past the limit, the program stops itself.
    struct Purse;
    static USED: AtomicUsize = AtomicUsize::new(0);
    const LIMIT: usize = 256 * 1024 * 1024;

    unsafe impl GlobalAlloc for Purse {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            if USED.fetch_add(layout.size(), Relaxed) + layout.size() > LIMIT {
                std::process::exit(77);
            }
            unsafe { System.alloc(layout) }
        }
        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            USED.fetch_sub(layout.size(), Relaxed);
            unsafe { System.dealloc(ptr, layout) }
        }
    }

    #[global_allocator]
    static PURSE: Purse = Purse;

    static LAST_PANIC: Mutex<(String, u32)> = Mutex::new((String::new(), 0));

    pub fn send(kind: &str, fields: &[&str]) {
        let mut line = format!("\u{1}{kind}");
        for field in fields {
            line.push('\u{2}');
            line.push_str(&field.replace('\n', "\u{3}"));
        }
        println!("{line}");
    }

    /// The lines that ran since the last message. `trace.rs` puts a call to `here` in front of
    /// every statement. After 60 lines only the last one is kept, or a long loop would drown us.
    static PATH: [AtomicUsize; 60] = [const { AtomicUsize::new(0) }; 60];
    static PATH_LENGTH: AtomicUsize = AtomicUsize::new(0);

    #[inline(never)]
    pub fn here(line: usize) {
        let n = PATH_LENGTH.load(Relaxed).min(PATH.len() - 1);
        PATH[n].store(line, Relaxed);
        PATH_LENGTH.store(n + 1, Relaxed);
    }

    pub fn send_path() {
        let n = PATH_LENGTH.swap(0, Relaxed);
        if n > 0 {
            let lines: Vec<String> = PATH[..n].iter().map(|l| l.load(Relaxed).to_string()).collect();
            send("path", &[&lines.join(",")]);
        }
    }

    fn catch_panics() {
        std::panic::set_hook(Box::new(|info| {
            let text = match info.payload().downcast_ref::<&str>() {
                Some(s) => s.to_string(),
                None => info.payload().downcast_ref::<String>().cloned().unwrap_or_default(),
            };
            let line = info.location().filter(|l| l.file().ends_with("spell.rs")).map_or(0, |l| l.line());
            if let Ok(mut last) = LAST_PANIC.lock() {
                // Behind the `join` of a thread that fell over, an `unwrap` only says "Any { .. }".
                // What the thread itself said is worth more.
                if text.contains("on an `Err` value: Any {") && !last.0.is_empty() {
                    return;
                }
                *last = (text, line);
            }
        }));
    }

    /// Runs every turn twice, once with your code and once with an answer that is known to win.
    pub fn duel(turns: &[(&str, fn() -> String, fn() -> String)]) {
        catch_panics();
        for (show, yours, wanted) in turns {
            send("turn", &[show]);
            let wanted = wanted();
            LAST_PANIC.lock().unwrap().0.clear();
            let got = std::panic::catch_unwind(yours);
            send_path();
            match got {
                Ok(got) => send("answer", &[&got, &wanted]),
                Err(_) => {
                    let (text, line) = LAST_PANIC.lock().unwrap().clone();
                    send("panic", &[&text, &line.to_string(), &wanted]);
                }
            }
        }
        send("done", &[]);
    }

    pub fn battle(fight: fn()) {
        catch_panics();
        if std::panic::catch_unwind(fight).is_err() {
            send_path();
            let (text, line) = LAST_PANIC.lock().unwrap().clone();
            send("panic", &[&text, &line.to_string(), ""]);
        }
        send("done", &[]);
    }
}

/// What a boss arena can say to the game.
#[allow(warnings)]
mod stage {
    use super::dungeon::{send, send_path};
    /// How much health both sides start with, for the bars.
    pub fn begin(hero: i32, foe: i32) {
        send("begin", &[&hero.to_string(), &foe.to_string()]);
    }
    /// A new round starts.
    pub fn round(text: impl AsRef<str>) {
        send("round", &[text.as_ref()]);
    }
    /// Show a call to your code and what it gave back.
    pub fn called(call: impl AsRef<str>, gave: impl AsRef<str>) {
        send_path();
        send("called", &[call.as_ref(), gave.as_ref()]);
    }
    pub fn say(text: impl AsRef<str>) {
        send("say", &[text.as_ref()]);
    }
    /// It strikes, and your shield stops all of it.
    pub fn block(text: impl AsRef<str>) {
        dodge("", text);
    }
    /// It strikes, and you aren't there any more. `word` says where it went.
    pub fn dodge(word: &str, text: impl AsRef<str>) {
        send("block", &[text.as_ref(), word]);
    }
    /// You do nothing for a moment, on purpose.
    pub fn dig(text: impl AsRef<str>) {
        brace("saving up", text);
    }
    /// The same, with another word over your head.
    pub fn brace(word: &str, text: impl AsRef<str>) {
        send("dig", &[text.as_ref(), word]);
    }
    /// You try something, and it does nothing.
    pub fn miss(what: &str, text: impl AsRef<str>) {
        send("miss", &[text.as_ref(), what]);
    }
    /// Someone got hurt. `left` is the health that remains.
    pub fn hurt_foe(damage: i32, left: i32, text: impl AsRef<str>) {
        send("foe", &[&damage.to_string(), &left.to_string(), text.as_ref(), ""]);
    }
    /// The same, but you throw something instead of swinging your weapon.
    pub fn throw_at_foe(what: &str, damage: i32, left: i32, text: impl AsRef<str>) {
        send("foe", &[&damage.to_string(), &left.to_string(), text.as_ref(), what]);
    }
    pub fn hurt_hero(damage: i32, left: i32, text: impl AsRef<str>) {
        send("hero", &[&damage.to_string(), &left.to_string(), text.as_ref()]);
    }
    /// The same, but it doesn't jump at you: it just hits you where you stand.
    pub fn splash(damage: i32, left: i32, text: impl AsRef<str>) {
        send("hero", &[&damage.to_string(), &left.to_string(), text.as_ref(), "splash"]);
    }
    /// What floats in the air right now: (its number, how big it is, how many rounds it lasts).
    /// What isn't in the list any more has burst.
    pub fn bubbles(all: impl IntoIterator<Item = (i32, i32, i32)>) {
        let all: Vec<String> = all.into_iter().map(|(id, size, wait)| format!("{id}:{size}:{wait}")).collect();
        send("bubbles", &[&all.join(",")]);
    }
    /// Show a room with a golem in it, one letter per tile.
    pub fn picture(rows: &str) {
        send_path();
        send("picture", &[rows]);
    }
    /// The monster looks different from now on: another picture from `sprites.txt`.
    pub fn looks(sprite: &str) {
        send("looks", &[sprite]);
    }
    /// Stop here, whatever your code still wants to do.
    pub fn stop() -> ! {
        send("done", &[]);
        std::process::exit(0)
    }
    pub fn win(text: impl AsRef<str>) {
        send("win", &[text.as_ref()]);
    }
    pub fn lose(text: impl AsRef<str>) {
        send("lose", &[text.as_ref()]);
    }
}

/// Moves that come with gear. They don't do anything by themselves: they leave a note, and the
/// fight reads it after your `turn`.
#[allow(warnings)]
mod skill {
    use std::cell::{Cell, RefCell};

    thread_local! {
        static COMING: RefCell<Vec<i32>> = const { RefCell::new(Vec::new()) };
        static USED: Cell<&'static str> = const { Cell::new("") };
        static REAL: Cell<i32> = const { Cell::new(0) };
        static SEEN: Cell<i32> = const { Cell::new(0) };
        static FLYING: Cell<Option<i32>> = const { Cell::new(None) };
        static CAUGHT: Cell<bool> = const { Cell::new(false) };
    }

    /// What `look()` sees: a real blow with its strength, or one that's only for show.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Blow {
        Real(i32),
        Feint,
    }

    /// A new round: nothing used yet, and this is how hard the blow will be (0 is a feint), and
    /// how hard it looks, and what comes flying, if anything does. `coming` is how hard all the
    /// blows look from this one on.
    pub fn get_ready(blow: i32, seen: i32, flying: Option<i32>, coming: Vec<i32>) {
        COMING.set(coming);
        FLYING.set(flying);
        CAUGHT.set(false);
        USED.set("");
        REAL.set(blow);
        SEEN.set(seen);
    }

    pub fn used() -> &'static str {
        USED.get()
    }

    pub fn parry() -> i32 {
        USED.set("parry");
        10
    }

    pub fn peek() -> i32 {
        SEEN.get()
    }

    pub fn dig_in() -> i32 {
        USED.set("dig_in");
        0
    }

    pub fn shout() -> i32 {
        USED.set("shout");
        0
    }

    pub fn snooze() -> i32 {
        USED.set("snooze");
        0
    }

    /// Swings the net. It costs no strength, and it only catches what's in the air.
    pub fn snatch() -> Option<i32> {
        CAUGHT.set(true);
        FLYING.get()
    }

    /// All the blows that are still to come, this one first.
    pub fn foresee() -> Vec<i32> {
        COMING.with_borrow(|c| c.clone())
    }

    pub fn swung_the_net() -> bool {
        CAUGHT.get()
    }

    pub fn look() -> Blow {
        match REAL.get() {
            0 => Blow::Feint,
            n => Blow::Real(n),
        }
    }
}

/// Fights in rounds: your `turn` splits your strength between shield and punch.
#[allow(warnings)]
mod ring {
    use super::{skill, stage::*};

    #[derive(Clone, Copy)]
    pub struct Rules {
        pub me: i32,
        pub foe: i32,
        /// Every third round it swings wild and drops its guard: punches count three times.
        pub wild: bool,
        /// In which rounds its guard is down for another reason: (round, blow). Counts three times too.
        pub gap: fn(i32, i32) -> bool,
        /// Your `turn` always gets 0 as `incoming`.
        pub hidden: bool,
        /// This much of every punch does nothing.
        pub armour: i32,
        /// Every blow looks like a 10. A 0 is a feint, and during that one punches count double.
        pub fibs: bool,
        /// Negative blows are thrown. No shield stops those, but a net does.
        pub throws: bool,
        /// A blow that's harder than your strength can't be parried.
        pub heavy: bool,
        /// Its blow is always as hard as your last punch. If you parry, so does it, and nobody gets hurt.
        pub mimes: bool,
        /// Punches do nothing, they only turn it. Of what you send back, whatever's above 10 counts.
        pub spins: bool,
        /// How a blow is written, if it isn't just a number: (round, blow).
        pub says: fn(i32, i32) -> String,
        /// How the call to your function is written: (round, incoming).
        pub asks: fn(i32, i32) -> String,
    }

    pub const PLAIN: Rules = Rules { me: 20, foe: 40, wild: false, gap: |_, _| false, hidden: false, armour: 0, fibs: false, throws: false, heavy: false, mimes: false, spins: false, says: |_, blow| blow.to_string(), asks: |round, incoming| format!("turn({round}, {incoming})") };

    pub fn bout(rules: Rules, blows: &[i32], turn: fn(i32, i32) -> i32) {
        let (mut me, mut foe) = (rules.me, rules.foe);
        let mut strength = 10;
        // How hard you punched last, and whether it's holding its ears.
        let (mut copied, mut deaf) = (0, false);
        // A shout surprises it only once. The mime can't help it: it does what you do, every time.
        let mut plugged = false;
        // A blow that you've put off with `snooze()`.
        let mut waiting = 0;
        begin(me, foe);
        for (i, &blow) in blows.iter().enumerate() {
            let n = i as i32 + 1;
            let ears = std::mem::take(&mut deaf);
            let blow = if ears { 0 } else if rules.mimes { copied } else { blow };
            let flying = rules.throws && blow < 0;
            let extra = std::mem::take(&mut waiting);
            let blow = blow.abs() + extra;
            let wild = rules.wild && n % 3 == 0;
            let open = wild || (rules.gap)(n, blow);
            let hard = (rules.says)(n, blow);
            round(if ears {
                format!("Round {n}. It holds its ears.")
            } else if extra > 0 && (rules.hidden || rules.fibs) {
                format!("Round {n}. Something has been waiting for you.")
            } else if extra > 0 {
                format!("Round {n}. The blow that had to wait is back: {blow}, together with the next one.")
            } else if rules.spins && blow == 0 {
                format!("Round {n}. It stands still.")
            } else if rules.mimes {
                format!("Round {n}. It does what you did.")
            } else if flying {
                format!("Round {n}. Something comes flying, {blow} hard.")
            } else if wild {
                format!("Round {n}. A wild swing for {hard}, and its guard is down.")
            } else if open {
                format!("Round {n}. It swings for {hard}, and its guard is down.")
            } else if rules.heavy && blow > 10 {
                format!("Round {n}. It rings, from top to bottom: {blow}.")
            } else if rules.fibs {
                format!("Round {n}. It swings with all its strength. Or does it?")
            } else if rules.hidden {
                format!("Round {n}. You can't see what it's doing.")
            } else {
                format!("Round {n}. It swings for {hard}.")
            });
            // While it holds its ears, it doesn't even pretend.
            let fibs = rules.fibs && !ears;
            let feint = fibs && blow == 0;
            let incoming = if rules.hidden { 0 } else if fibs { 10 } else { blow };
            let mut coming: Vec<i32> = blows[i..].iter().map(|b| if rules.fibs { 10 } else { b.abs() }).collect();
            if ears || rules.mimes || (extra > 0 && !rules.fibs) {
                coming[0] = blow;
            }
            skill::get_ready(blow, if fibs { 10 } else { blow }, flying.then_some(blow), coming);
            let given = turn(n, incoming);
            let used = skill::used();
            let net = skill::swung_the_net();
            let show = match (used, net) {
                ("", false) => given.to_string(),
                ("", true) => format!("{given}, with snatch()"),
                _ => format!("{given}, with {used}()"),
            };
            called((rules.asks)(n, incoming), show);
            let shield = match used {
                "parry" if rules.heavy => strength,
                "parry" => strength.max(blow),
                "dig_in" | "shout" | "snooze" => 0,
                _ => given,
            };
            if used.is_empty() && !(0..=strength).contains(&shield) {
                lose(format!("You have {strength} strength this round, and {shield} isn't between 0 and {strength}. Your arms get tangled."));
                return;
            }
            let punch = if used.is_empty() { (strength - shield) * if open { 3 } else if feint || ears { 2 } else { 1 } } else { 0 };
            copied = if used.is_empty() { strength - shield } else { 0 };
            strength = if used == "dig_in" { 20 } else { 10 };
            if used == "shout" {
                deaf = !plugged;
                plugged = !rules.mimes;
                brace("LAAAAA!", if deaf { "You take a deep breath, and then you shout." } else { "It has bread in its ears now. It doesn't hear a thing." });
            } else if used == "dig_in" {
                dig("You dig in and save your strength.");
            } else if used == "snooze" {
                if extra > 0 {
                    miss("", "No blow waits twice.");
                } else if flying {
                    miss("", "It's in the air already. It can't wait.");
                } else if blow == 0 {
                    miss("", "You ask for five more minutes, but nothing was coming.");
                } else {
                    brace("zzz", "\"Five more minutes,\" you say. The blow waits for the next round.");
                    waiting = blow;
                    continue;
                }
            } else if punch > 0 && rules.spins {
                miss("", "It only turns. Your punch goes round once and comes out again.");
            } else if punch > 0 && punch <= rules.armour {
                miss("", format!("{punch} damage, and the oak takes it all."));
            } else if punch > 0 {
                let punch = punch - rules.armour;
                foe -= punch;
                hurt_foe(punch, foe.max(0), if open || feint || ears { "Right in the open guard." } else { "Your punch lands." });
            }
            if foe <= 0 {
                win("It has had enough");
                return;
            }
            if flying && net {
                foe -= blow;
                throw_at_foe("teapot", blow, foe.max(0), "You catch it, and it gets it back.");
                if foe <= 0 {
                    win("It has had enough");
                    return;
                }
                continue;
            }
            let hurt = if flying { blow } else { blow - shield };
            if hurt > 0 {
                me -= hurt;
                hurt_hero(hurt, me.max(0), if flying { "It comes in over your shield." } else if used == "parry" { "Too heavy to turn. It goes right through." } else { "Your shield didn't cover that." });
            } else if used == "parry" && rules.mimes {
                block("You parry, and it parries too. Nobody gets hurt.");
            } else if used == "parry" && rules.spins {
                block("You push back.");
                let over = (blow - 10).max(0);
                foe -= over;
                if over > 0 {
                    hurt_foe(over, foe.max(0), "It spins so fast that something falls off.");
                } else {
                    say("It turns back a bit. For more, you'd have to push with more than 10.");
                }
                if foe <= 0 {
                    win("It stands still, and it looks a little dizzy");
                    return;
                }
            } else if used == "parry" {
                block("You turn the blade.");
                foe -= blow;
                hurt_foe(blow, foe.max(0), "It gets its own blow back.");
                if foe <= 0 {
                    win("It has had enough");
                    return;
                }
            } else if ears {
                say("It doesn't hit back. It's still waiting for the noise to stop.");
            } else if feint {
                block("It stops halfway. Only a feint.");
            } else if blow == 0 && rules.mimes {
                say("It does nothing. That's what you did.");
            } else {
                block("Your shield holds.");
            }
            if me <= 0 {
                lose(format!("You go down in round {n}. It still had {foe} health."));
                return;
            }
        }
        lose(format!("Time's up. It still had {foe} health."));
    }
}

/// A stone golem in a room. `#` is a wall, `*` is where it should go, `a` and `b` are keys, and
/// `A` and `B` the doors they fit. Your code calls `go`, `left` and `right`, and each step is
/// shown on the screen.
#[allow(warnings)]
mod golem {
    use super::stage;
    use std::cell::RefCell;

    struct World {
        tiles: Vec<Vec<char>>,
        x: usize,
        y: usize,
        dir: usize,
        steps: usize,
    }

    thread_local! {
        static WORLD: RefCell<World> = const { RefCell::new(World { tiles: Vec::new(), x: 0, y: 0, dir: 0, steps: 0 }) };
    }

    const ARROWS: [char; 4] = ['>', 'v', '<', '^'];

    /// Puts the golem into a room. One of `>`, `v`, `<` and `^` in the map is the golem.
    pub fn enter(map: &str) {
        WORLD.with_borrow_mut(|w| {
            w.tiles = map.trim_matches('\n').lines().map(|l| l.chars().collect()).collect();
            w.steps = 0;
            for y in 0..w.tiles.len() {
                for x in 0..w.tiles[y].len() {
                    if let Some(dir) = ARROWS.iter().position(|a| *a == w.tiles[y][x]) {
                        (w.x, w.y, w.dir) = (x, y, dir);
                        w.tiles[y][x] = '.';
                    }
                }
            }
        });
        show();
    }

    fn show() {
        let text = WORLD.with_borrow(|w| {
            let mut rows = w.tiles.clone();
            rows[w.y][w.x] = ARROWS[w.dir];
            rows.into_iter().map(|r| r.into_iter().collect::<String>()).collect::<Vec<_>>().join("\n")
        });
        stage::picture(&text);
    }

    fn fail(text: &str) -> ! {
        stage::lose(text);
        stage::stop()
    }

    /// The tile right in front of the golem.
    pub fn ahead() -> char {
        WORLD.with_borrow(|w| {
            let (x, y) = next(w);
            w.tiles.get(y).and_then(|r| r.get(x)).copied().unwrap_or('#')
        })
    }

    /// The tile on its right-hand side.
    pub fn beside() -> char {
        WORLD.with_borrow(|w| {
            let looking = World { tiles: Vec::new(), x: w.x, y: w.y, dir: (w.dir + 1) % 4, steps: 0 };
            let (x, y) = next(&looking);
            w.tiles.get(y).and_then(|r| r.get(x)).copied().unwrap_or('#')
        })
    }

    fn next(w: &World) -> (usize, usize) {
        match w.dir {
            0 => (w.x + 1, w.y),
            1 => (w.x, w.y + 1),
            2 => (w.x.wrapping_sub(1), w.y),
            _ => (w.x, w.y.wrapping_sub(1)),
        }
    }

    pub fn here() -> char {
        WORLD.with_borrow(|w| w.tiles[w.y][w.x])
    }

    pub fn put(tile: char) {
        WORLD.with_borrow_mut(|w| {
            let (x, y) = (w.x, w.y);
            w.tiles[y][x] = tile;
        });
        show();
    }

    /// Changes the tile in front, for example when a door opens.
    pub fn put_ahead(tile: char) {
        WORLD.with_borrow_mut(|w| {
            let (x, y) = next(w);
            w.tiles[y][x] = tile;
        });
        show();
    }

    pub fn step() {
        match ahead() {
            '#' => fail("The golem walks into a wall. It apologises to the wall."),
            'A' | 'B' => fail("The golem walks into a closed door. Clonk."),
            _ => {}
        }
        WORLD.with_borrow_mut(|w| {
            (w.x, w.y) = next(w);
            w.steps += 1;
        });
        if WORLD.with_borrow(|w| w.steps) > 400 {
            fail("The golem has walked 400 steps and sits down. It isn't getting anywhere.");
        }
        show();
    }

    pub fn turn(by: usize) {
        WORLD.with_borrow_mut(|w| w.dir = (w.dir + by) % 4);
        show();
    }

    /// Call this when your code is done: is the golem where it should be?
    pub fn check() {
        if here() != '*' {
            fail("The golem stops here. It looks at the star, and then at you.");
        }
    }
}
