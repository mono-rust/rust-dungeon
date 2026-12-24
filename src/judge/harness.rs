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
        send("block", &[text.as_ref()]);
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
    /// Show a room with a golem in it, one letter per tile.
    pub fn picture(rows: &str) {
        send_path();
        send("picture", &[rows]);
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
