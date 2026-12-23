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
            match std::panic::catch_unwind(yours) {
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
            let (text, line) = LAST_PANIC.lock().unwrap().clone();
            send("panic", &[&text, &line.to_string(), ""]);
        }
        send("done", &[]);
    }
}

/// What a boss arena can say to the game.
#[allow(warnings)]
mod stage {
    use super::dungeon::send;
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
        send("called", &[call.as_ref(), gave.as_ref()]);
    }
    pub fn say(text: impl AsRef<str>) {
        send("say", &[text.as_ref()]);
    }
    /// Someone got hurt. `left` is the health that remains.
    pub fn hurt_foe(damage: i32, left: i32, text: impl AsRef<str>) {
        send("foe", &[&damage.to_string(), &left.to_string(), text.as_ref()]);
    }
    pub fn hurt_hero(damage: i32, left: i32, text: impl AsRef<str>) {
        send("hero", &[&damage.to_string(), &left.to_string(), text.as_ref()]);
    }
    pub fn win(text: impl AsRef<str>) {
        send("win", &[text.as_ref()]);
    }
    pub fn lose(text: impl AsRef<str>) {
        send("lose", &[text.as_ref()]);
    }
}
