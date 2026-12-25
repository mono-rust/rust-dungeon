//! Scraps: the short fights with the small monsters that walk around.
//!
//! No typing here, only choices. What you learned from a lesson becomes a move, and each move
//! works the way the idea works in Rust: `let` pins a plan so it can't change, `mut` changes a
//! number, `fn` packs moves you've made into one, `for` hits harder each time around.
//!
//! This file holds only the rules and no drawing. Every move gives back a list of what happened,
//! and the screen plays that list. That is also why the tests can play thousands of fights.

use crate::rng::Rng;
use serde::{Deserialize, Serialize};

/// What a monster will do at the end of your turn. You can see it coming.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plan {
    Hit(i32),
    Guard(i32),
    /// Winds up. The next plan is a very hard hit.
    WindUp,
    Rest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Traits {
    /// You can't see what it plans.
    pub hidden: bool,
    /// Hits harder every turn.
    pub grows: i32,
    /// Falls apart into two when it's half dead.
    pub splits: bool,
    /// Every hit it takes turns a page: on to its next plan.
    pub flips: bool,
    /// When it gets through your guard, it hits this much harder from then on.
    pub stamps: i32,
    /// Half of the time there's nothing behind its hits.
    pub maybe: bool,
    /// When it's nearly beaten it panics: unless you finish it, it blows up and hits this hard.
    pub panics: i32,
    /// No single hit takes more than this off it: one layer at a time.
    pub layers: i32,
    /// Each turn in which nothing gets through to it, it gets this much health back.
    pub rises: i32,
    /// The first hit of every turn misses it.
    pub bows: bool,
    /// Whenever you make the same move twice in a turn, it hits this much harder from then on.
    pub boos: i32,
    /// When it gets through your guard, you have this much less energy next turn.
    pub trips: i32,
    /// Every second hit slides off it.
    pub slips: bool,
    /// Every hit loses this much on its way in.
    pub fluffy: i32,
    /// At the end of this turn it goes, with its shards. 0 means that it stays.
    pub leaves: usize,
    /// Every third hit pops it out of its paper, and it hits you back this hard.
    pub pops: i32,
    /// What gets through to it, its other half feels as well.
    pub pair: bool,
    /// Its hit is as hard as the hardest one it got from you this turn, up to this much.
    pub echoes: i32,
    /// Whoever hits it gets this much back at once, into the guard or past it.
    pub pricks: i32,
    /// It loses this much health at the end of every turn, all by itself.
    pub unwinds: i32,
    /// Red, green, red, green. On red nothing gets through, and on green everything hits twice as hard.
    pub signals: bool,
    /// It sleeps this many turns, unless somebody hits it.
    pub dozes: u8,
    /// Every third turn it's turned over: what it has lost and what it still has change places.
    pub turns_over: bool,
}

#[derive(Debug, Clone)]
pub struct Foe {
    pub name: &'static str,
    pub sprite: &'static str,
    pub hp: i32,
    pub max: i32,
    pub guard: i32,
    pub plan: Plan,
    pub traits: Traits,
    /// Turns that `let` still pins the plan.
    pub pinned: u8,
    /// `move` took its plan once. It only had the one.
    pub robbed: bool,
    /// It panics, and goes off at the end of your turn.
    pub bursting: bool,
    /// Something got through to it this turn.
    poked: bool,
    /// It has taken its bow this turn. The next hit doesn't miss.
    bowed: bool,
    /// `tag`: it loses this much at the end of every turn.
    pub tagged: i32,
    /// `stay`: in how many turns it's due, and how hard.
    pub due: Option<(u8, i32)>,
    /// The next hit slides off.
    slick: bool,
    /// How many hits until it pops out.
    pub wrapped: u8,
    /// How many turns it still sleeps.
    pub asleep: u8,
    plans: &'static [Plan],
    step: usize,
    grown: i32,
}

/// The kinds of small monsters, and how many of them come at once.
struct Kind {
    id: &'static str,
    name: &'static str,
    count: usize,
    hp: i32,
    plans: &'static [Plan],
    traits: Traits,
    shards: usize,
    hello: &'static str,
}

const PLAIN: Traits = Traits { hidden: false, grows: 0, splits: false, flips: false, stamps: 0, maybe: false, panics: 0, layers: 0, rises: 0, bows: false, boos: 0, trips: 0, slips: false, fluffy: 0, leaves: 0, pops: 0, pair: false, echoes: 0, pricks: 0, unwinds: 0, signals: false, dozes: 0, turns_over: false };

const KINDS: &[Kind] = &[
    Kind {
        id: "rat",
        name: "Cellar Rat",
        count: 1,
        hp: 22,
        plans: &[Plan::Hit(8), Plan::Hit(6), Plan::Rest],
        traits: PLAIN,
        shards: 1,
        hello: "It has eaten better adventurers than you. Well, their sandwiches.",
    },
    Kind {
        id: "bat",
        name: "Bat",
        count: 2,
        hp: 12,
        plans: &[Plan::Hit(5), Plan::Rest, Plan::Hit(6)],
        traits: PLAIN,
        shards: 1,
        hello: "They finish each other's",
    },
    Kind {
        id: "beetle",
        name: "Shut Beetle",
        count: 1,
        hp: 24,
        plans: &[Plan::Guard(12), Plan::Hit(12), Plan::Rest],
        traits: PLAIN,
        shards: 1,
        hello: "Opens at ten. Closes at ten.",
    },
    Kind {
        id: "shade",
        name: "Shade",
        count: 1,
        hp: 25,
        plans: &[Plan::Hit(12), Plan::Rest, Plan::Hit(9), Plan::Rest, Plan::Rest],
        traits: Traits { hidden: true, ..PLAIN },
        shards: 2,
        hello: "You can't tell what it's up to. Neither can it.",
    },
    Kind {
        id: "leech",
        name: "Leech",
        count: 1,
        hp: 28,
        plans: &[Plan::Hit(4)],
        traits: Traits { grows: 3, ..PLAIN },
        shards: 2,
        hello: "It starts small. It has read a book about habits.",
    },
    Kind {
        id: "slime",
        name: "Slime",
        count: 1,
        hp: 26,
        plans: &[Plan::Hit(5), Plan::Hit(6), Plan::Guard(8)],
        traits: Traits { splits: true, ..PLAIN },
        shards: 2,
        hello: "It's of two minds about you.",
    },
    Kind {
        id: "imp",
        name: "Imp",
        count: 3,
        hp: 8,
        plans: &[Plan::Hit(3), Plan::Hit(4), Plan::Rest],
        traits: PLAIN,
        shards: 1,
        hello: "Three of them. They all talk at once.",
    },
    Kind {
        id: "ram",
        name: "Ram",
        count: 1,
        hp: 28,
        plans: &[Plan::WindUp, Plan::Hit(17), Plan::Rest],
        traits: PLAIN,
        shards: 2,
        hello: "It has one idea. It's a big one, and it needs a run-up.",
    },
    Kind {
        id: "flipbook",
        name: "Flipbook",
        count: 1,
        hp: 28,
        plans: &[Plan::Hit(11), Plan::Rest, Plan::Guard(9), Plan::Hit(5)],
        traits: Traits { flips: true, ..PLAIN },
        shards: 2,
        hello: "Each time you hit it, it turns a page and forgets what it was about to do.",
    },
    Kind {
        id: "stamp",
        name: "Rubber Stamp",
        count: 1,
        hp: 30,
        plans: &[Plan::Hit(6), Plan::Hit(8), Plan::Rest],
        traits: Traits { stamps: 3, ..PLAIN },
        shards: 2,
        hello: "Once it gets through your guard, that's approved, and it presses harder.",
    },
    Kind {
        id: "egg",
        name: "Surprise Egg",
        count: 1,
        hp: 34,
        plans: &[Plan::Hit(12), Plan::Hit(9), Plan::Rest, Plan::Guard(8)],
        traits: Traits { maybe: true, ..PLAIN },
        shards: 2,
        hello: "Half of the time there's nothing behind it. It doesn't know either.",
    },
    Kind {
        id: "puffer",
        name: "Puffer",
        count: 1,
        hp: 34,
        plans: &[Plan::Hit(5), Plan::Guard(6), Plan::Hit(7)],
        traits: Traits { panics: 10, ..PLAIN },
        shards: 2,
        hello: "Nearly beaten, it panics and goes off. So finish it in one turn.",
    },
    Kind {
        id: "onion",
        name: "Onion",
        count: 1,
        hp: 26,
        plans: &[Plan::Hit(7), Plan::Rest, Plan::Hit(9), Plan::Guard(6)],
        traits: Traits { layers: 9, ..PLAIN },
        shards: 2,
        hello: "One layer at a time: no hit takes more than 9 off it, however hard.",
    },
    Kind {
        id: "dough",
        name: "Dough",
        count: 1,
        hp: 28,
        plans: &[Plan::Hit(6), Plan::Rest, Plan::Hit(8)],
        traits: Traits { rises: 7, ..PLAIN },
        shards: 2,
        hello: "It rises. Unless something gets through to it, every single turn.",
    },
    Kind {
        id: "kettle",
        name: "Kettle",
        count: 1,
        hp: 32,
        plans: &[Plan::WindUp, Plan::WindUp, Plan::Hit(20), Plan::Rest],
        traits: PLAIN,
        shards: 2,
        hello: "First it hums. Then it hums louder. You can guess the rest.",
    },
    Kind {
        id: "star",
        name: "Little Star",
        count: 1,
        hp: 26,
        plans: &[Plan::Hit(8), Plan::Rest, Plan::Hit(10), Plan::Guard(6)],
        traits: Traits { bows: true, ..PLAIN },
        shards: 2,
        hello: "It takes a bow all the time, so the first hit of every turn misses it.",
    },
    Kind {
        id: "heckler",
        name: "Heckler",
        count: 1,
        hp: 36,
        plans: &[Plan::Hit(6), Plan::Hit(9), Plan::Rest],
        traits: Traits { boos: 3, ..PLAIN },
        shards: 2,
        hello: "A move twice in a turn? \"BOO!\" Each time, it hits 3 harder from then on.",
    },
    Kind {
        id: "trapdoor",
        name: "Trapdoor",
        count: 1,
        hp: 34,
        plans: &[Plan::Rest, Plan::Hit(9), Plan::Guard(8), Plan::Hit(7)],
        traits: Traits { trips: 1, ..PLAIN },
        shards: 2,
        hello: "Whenever it gets through your guard, you've got 1 energy less next turn.",
    },
    Kind {
        id: "soap",
        name: "Bar of Soap",
        count: 1,
        hp: 26,
        plans: &[Plan::Hit(8), Plan::Hit(10), Plan::Rest, Plan::Guard(7)],
        traits: Traits { slips: true, ..PLAIN },
        shards: 2,
        hello: "It's slippery: every second hit of yours slides off.",
    },
    Kind {
        id: "towel",
        name: "Folded Towel",
        count: 1,
        hp: 28,
        plans: &[Plan::Guard(6), Plan::Hit(9), Plan::Rest, Plan::Hit(11)],
        traits: Traits { fluffy: 2, ..PLAIN },
        shards: 2,
        hello: "It's very soft: each hit does 2 less. So hit it hard, and not often.",
    },
    Kind {
        id: "early-bird",
        name: "Early Bird",
        count: 1,
        hp: 40,
        plans: &[Plan::Hit(9), Plan::Rest, Plan::Hit(11), Plan::Guard(8)],
        traits: Traits { leaves: 5, ..PLAIN },
        shards: 3,
        hello: "It has to catch a train. After turn 5 it's gone, and so are its shards.",
    },
    Kind {
        id: "popper",
        name: "Party Popper",
        count: 1,
        hp: 34,
        plans: &[Plan::Hit(6), Plan::Rest, Plan::Hit(8), Plan::Guard(7)],
        traits: Traits { pops: 7, ..PLAIN },
        shards: 3,
        hello: "Every third hit goes BANG: 7 damage for you. Better a few hard ones.",
    },
    Kind {
        id: "mitten",
        name: "Mitten",
        count: 2,
        hp: 24,
        plans: &[Plan::Hit(5), Plan::Guard(4), Plan::Hit(6), Plan::Rest],
        traits: Traits { pair: true, ..PLAIN },
        shards: 2,
        hello: "Two mittens on one string. What one of them feels, the other feels too.",
    },
    Kind {
        id: "echo-shell",
        name: "Echo Shell",
        count: 1,
        hp: 36,
        plans: &[Plan::Hit(3), Plan::Hit(3), Plan::Guard(6), Plan::Hit(3)],
        traits: Traits { echoes: 25, ..PLAIN },
        shards: 3,
        hello: "It only hits for 3. But it copies your hardest hit this turn, up to 25.",
    },
    Kind {
        id: "pincushion",
        name: "Pincushion",
        count: 1,
        hp: 18,
        plans: &[Plan::Hit(3), Plan::Rest, Plan::Hit(5), Plan::Hit(2)],
        traits: Traits { pricks: 2, ..PLAIN },
        shards: 3,
        hello: "Every hit of yours pricks you for 2. Guard helps, if it comes first.",
    },
    Kind {
        id: "yarn-ball",
        name: "Ball of Yarn",
        count: 1,
        hp: 44,
        plans: &[Plan::Hit(1), Plan::Guard(5), Plan::Hit(2), Plan::Rest],
        traits: Traits { unwinds: 8, grows: 2, ..PLAIN },
        shards: 3,
        hello: "It unwinds: 8 health less each turn. But it hits 2 harder each time.",
    },
    Kind {
        id: "button",
        name: "Loose Button",
        count: 1,
        hp: 8,
        plans: &[Plan::Hit(7), Plan::Rest, Plan::Hit(9), Plan::Guard(3)],
        traits: Traits { layers: 1, ..PLAIN },
        shards: 3,
        hello: "It hangs by 8 threads. Each hit cuts one, however hard it is.",
    },
    Kind {
        id: "signal",
        name: "Signal",
        count: 1,
        hp: 40,
        plans: &[Plan::Hit(4), Plan::Hit(7), Plan::Guard(4), Plan::Hit(5)],
        traits: Traits { signals: true, ..PLAIN },
        shards: 3,
        hello: "Red: none of your hits get through. Green: they count double.",
    },
    Kind {
        id: "dozer",
        name: "Dozer",
        count: 1,
        hp: 34,
        plans: &[Plan::Hit(9), Plan::Hit(6), Plan::Guard(8)],
        traits: Traits { dozes: 3, ..PLAIN },
        shards: 3,
        hello: "It sleeps for 3 turns, or until you hit it. Use the time well.",
    },
    Kind {
        id: "hourglass",
        name: "Hourglass",
        count: 1,
        hp: 12,
        plans: &[Plan::Hit(2), Plan::Rest, Plan::Hit(0), Plan::Guard(6)],
        traits: Traits { turns_over: true, ..PLAIN },
        shards: 3,
        hello: "After every third turn it turns over: its lost health and the rest swap.",
    },
];

/// Which small monsters live on a floor.
pub fn mobs(floor: usize) -> &'static [&'static str] {
    match floor {
        1 => &["rat", "bat", "beetle", "shade", "leech"],
        2 => &["beetle", "shade", "leech", "slime", "imp", "ram"],
        3 => &["flipbook", "stamp", "slime", "imp", "ram", "shade"],
        4 => &["egg", "puffer", "flipbook", "stamp", "imp", "ram"],
        5 => &["onion", "dough", "kettle", "egg", "puffer", "imp"],
        6 => &["star", "heckler", "trapdoor", "onion", "kettle", "stamp"],
        7 => &["soap", "towel", "early-bird", "star", "trapdoor", "heckler"],
        8 => &["popper", "mitten", "echo-shell", "soap", "towel", "early-bird"],
        9 => &["pincushion", "yarn-ball", "button", "popper", "mitten", "echo-shell"],
        _ => &["signal", "dozer", "hourglass", "yarn-ball", "button", "echo-shell"],
    }
}

fn kind(id: &str) -> &'static Kind {
    KINDS.iter().find(|k| k.id == id).unwrap_or(&KINDS[0])
}

pub fn hello(id: &str) -> &'static str {
    kind(id).hello
}

pub fn sprite_and_name(id: &str) -> (&'static str, &'static str) {
    (kind(id).id, kind(id).name)
}

/// A move you can make.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Move {
    Blade,
    Guard,
    /// A move from a lesson. The text is the lesson's id.
    Rune(String),
    /// Two moves packed into one by `fn`.
    Combo,
}

/// How a rune looks and reads on the screen.
pub struct RuneText {
    pub key: &'static str,
    pub title: &'static str,
    pub what: &'static str,
    pub honed: &'static str,
}

pub fn rune_text(id: &str) -> RuneText {
    let (key, title, what, honed) = match id {
        "let" => ("let", "Pin", "Its plan is in ink: next turn it does exactly the same again.", "Pins for two turns instead of one."),
        "mut" => ("mut", "Rewrite", "Rub out its number and write half of it.", "Writes a quarter instead of half."),
        "as" => ("as", "Pour", "Pour your guard over it: all your guard becomes damage.", "Adds 5 damage."),
        "fn" => ("fn", "Pack", "Pack the last two moves you made into `combo()`. It costs 1 and works once a turn.", "`combo()` costs nothing."),
        "if" => ("if", "Fork", "If it hits this turn, guard 9. If not, hit it for 9. Works even when you can't see its plan. Once a turn.", "13 instead of 9."),
        "for" => ("for", "Whirl", "Uses all your energy. Hits once for each, 3 harder every time: 3, 6, 9...", "4 harder every time."),
        "move" => ("move", "Take", "You take its plan: you do it, and it does nothing this turn. Once for each foe.", "Costs 1 instead of 2."),
        "borrow" => ("&", "Borrow", "Do what it plans to do, without taking it away. Once a turn.", "3 more on top."),
        "lend" => ("&mut", "Claim", "Only this one may act this turn, and it does 3 less. The others have to wait. Once a turn.", "7 less instead of 3."),
        "clone" => ("clone", "Copy", "Your last move in this turn happens once more. Copies aren't cheap.", "Costs 1 instead of 2."),
        "scope" => ("{ }", "Drop", "When the turn ends, what's left of your guard drops on all of them.", "4 more damage."),
        "slice" => ("[..]", "Cut", "Cuts a third off the health it has left, right past its guard.", "Cuts off half."),
        "struct" => ("struct", "Bundle", "Two boxes on one form: hits for 5 and guards 5. Once a turn.", "7 and 7."),
        "impl" => ("impl", "Teach", "Your blade learns something: from now on, every swing also guards 2.", "Guards 3 with every swing."),
        "enum" => ("enum", "Pick", "Exactly one of three, and it changes every turn: hit for 10, guard 10, or 2 more energy. Once a turn.", "13, 13, or 3 energy."),
        "match" => ("match", "Answer", "An arm for everything. It hits: guard 8. It wants to guard: stop it. It winds up: stop it. It rests: 10 damage. Once a turn.", "Guard 11, and 4 more damage."),
        "inside" => ("Hit(n)", "Unpack", "Takes the number out of its plan. If it hits for n, you guard n. If it guards n, you hit for n.", "Costs 1 instead of 2."),
        "iflet" => ("if let", "Only if", "Only when it rests or winds up: 15 damage. Once a turn.", "20 damage."),
        "option" => ("Some", "Maybe", "A box that costs nothing. Every other turn there's something in it: 6 damage.", "9 damage."),
        "planb" => ("or", "Plan B", "Stays until you need it: the next hit that gets through your guard does 9 less.", "14 less."),
        "letelse" => ("else", "Leave", "Your turn ends right here, and the energy you have left waits for your next one.", "One more energy on top."),
        "result" => ("Ok(n)", "Attempt", "If it has no guard: Ok, 16 damage. If it has: Err, but then its guard is gone.", "20 damage, and 5 even if it has a guard."),
        "question" => ("?", "Pass on", "What it does to you this turn doesn't land now, but at the end of your next turn. Once a turn.", "Only half of it lands."),
        "oops" => ("Err(e)", "Learn", "6 damage, and 3 more for every hit that got through to you in this scrap. Once a turn.", "4 more for every hit."),
        "vec" => ("push", "Pile", "One more plate on your pile, and then it hits for 4 with each plate. The pile stays until the scrap is over. Once a turn.", "5 for each plate."),
        "hashmap" => ("entry", "Tally", "2 damage for each different move you've made in this scrap. Once a turn.", "3 for each."),
        "closure" => ("|n|", "Note", "A note for your next move: everything it hits or guards is 4 more, each time. Once a turn.", "6 more."),
        "belt" => ("map", "Belt", "Goes along all of them and does the same to each: 7 damage. Once a turn.", "10 damage."),
        "lazy" => ("take(3)", "Drip", "Nothing now. But at the end of this turn and the next two: 5 damage. One at a time.", "7 damage."),
        "ends" => ("sum()", "Sum", "Adds up the damage you did this turn, and does it once more, up to 15. Once a turn.", "Up to 22."),
        "trait" => ("trait", "Promise", "Only a promise now. But your next turn begins with 9 guard. Once a turn.", "13 guard."),
        "default" => ("{}", "Stand-in", "Costs nothing. If you end your turn without any guard, you still get 7. Once a turn.", "11 guard."),
        "generic" => ("<T>", "Any size", "Fits everybody: takes off a sixth of the health it had at the start. Once a turn.", "A quarter."),
        "bound" => ("T: Hit", "Audition", "Only for those who are about to hit you: 13 damage. Once a turn.", "17 damage."),
        "dyn" => ("dyn", "Cast", "Whatever moves you've made this turn, each of them counts: 4 damage for each, this one too. Once a turn.", "5 for each move."),
        "tag" => ("'a", "Tag", "It gets a tag, and for as long as it's there, it loses 5 health at the end of every turn, whatever its guard. One tag for each foe.", "7 health."),
        "stay" => ("{ }'a", "Deadline", "At the end of your next turn, it takes 18 damage. One at a time for each foe.", "24 damage."),
        "only" => ("'b", "Untied", "Its guard has nothing to do with this one: 9 damage, straight to its health. Once a turn.", "13 damage."),
        "silent" => ("&self", "Unsaid", "Costs nothing, and your next move this turn costs 1 less. Once a turn.", "The next two moves."),
        "holds" => ("<'a>", "Pocket", "Guard 7. What your guard stops this turn goes into your pocket, and your next move does that much more, up to 12. Once a turn.", "Guard 10."),
        "forever" => ("'static", "Forever", "From now on, every turn of yours begins with 3 guard more, until the scrap is over. Once a turn.", "4 guard."),
        "box" => ("Box", "Boxed", "Puts 9 damage into a box. At the end of every turn, 6 more go in, up to 27. Open it in any later turn: that costs nothing, and all of it hits.", "Begins with 14, and goes up to 32."),
        "nest" => ("inside", "Nested", "A hit with a smaller hit in it, and a smaller one in that: four hits, 8, 4, 2 and 1. Costs 2.", "10, 5, 2 and 1."),
        "drop" => ("Drop", "Farewell", "7 damage for every monster, but only after they've had their turn. Once a turn.", "10 damage."),
        "rc" => ("Rc", "Share", "You get as much guard again as you have already, up to 10 more. Once a turn.", "Up to 15."),
        "cell" => ("Cell", "Tinker", "Costs nothing. You reach into its plan and turn the number down by 4. Once a turn.", "By 6."),
        "shared" => ("Rc<..>", "Jar", "7 damage for it, and 3 health for you, out of the same jar. Once a turn.", "9 damage, and 5 health."),
        "spawn" => ("spawn", "Helper", "Somebody helps you: 12 damage for the monster with the least health, but only after they've all had their turn.", "16 damage."),
        "join" => ("join()", "All done", "6 damage. And whatever you're waiting for happens now: helpers, farewells, deadlines, and your box opens. Once a turn.", "10 damage."),
        "carry" => ("move ||", "Errand", "Somebody fetches its guard for you, up to 12. If it has none, you get 7 guard anyway. Once a turn.", "Up to 18, or 10."),
        "send" => ("send", "Pipeline", "4 damage. Each time you use it again in the same turn, it's 4 more: 4, 8, 12...", "Begins with 6: 6, 10, 14..."),
        "lock" => ("Mutex", "Locked", "You're locked in: the first hit that comes your way this turn does nothing at all. Costs 2. Once a turn.", "Costs 1."),
        "arc" => ("Arc", "Together", "5 damage, and as much more as you have guard, up to 12. You keep your guard. Once a turn.", "9 damage, and up to 16 more."),
        "async" => ("async", "Ticket", "Nothing happens yet. In your next turn you have 2 more energy. Once a turn.", "3 more energy."),
        "await" => (".await", "Nap", "You sit down and use up all of your energy: 5 guard and 2 health for each energy.", "6 guard and 3 health for each."),
        "both" => ("both", "Two pots", "Two hits with 6 damage each, for two monsters. If there's only one, it gets both. Once a turn.", "9 damage each."),
        "within" => ("within", "Too late", "5 damage. If it has 10 health or less after that, it's too late, and it falls over. Once a turn.", "8 damage, and 14 health or less."),
        "poll" => ("poll", "Ready?", "Costs nothing. 2 damage, and 2 more each time you ask, up to 10, until the scrap is over. Once a turn.", "Begins with 4, and goes up to 14."),
        "runner" => ("loop", "Rerun", "Costs nothing. Whatever works only once a turn works once more now, apart from this one.", "And you get 1 energy."),
        "next" => ("next()", "Count", "Costs nothing. It counts 3, 2, 1, once a turn, and on the 1 it goes off: 18 damage. Then it starts again.", "24 damage."),
        _ => ("?", "Unknown", "", ""),
    };
    RuneText { key, title, what, honed }
}

/// What happened. The screen turns these into movement and numbers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Happening {
    HitFoe { foe: usize, damage: i32, blocked: i32 },
    FoeDied { foe: usize },
    Split { foe: usize },
    HitHero { foe: usize, damage: i32, blocked: i32 },
    HeroGuards(i32),
    FoeGuards { foe: usize, amount: i32 },
    FoeRests { foe: usize },
    FoeWindsUp { foe: usize },
    Pinned { foe: usize },
    Rewritten { foe: usize },
    /// It isn't allowed to act this turn.
    Waits { foe: usize },
    /// It turned a page and has another plan now.
    Flipped { foe: usize },
    /// `impl`: your blade can do something new.
    Taught(i32),
    /// Some energy came back.
    Breath(i32),
    Packed(String),
    /// Plan B is ready, and takes this much off the next hit that gets through.
    PlanB(i32),
    /// This much energy waits for your next turn.
    Saved(i32),
    /// Its guard is gone.
    TornDown { foe: usize },
    /// `?`: this hit lands at the end of your next turn.
    Passed { foe: usize, damage: i32 },
    /// And now it does.
    Late { foe: usize, damage: i32, blocked: i32 },
    /// It hit you, or so it seemed. There was nothing behind it.
    Nothing { foe: usize },
    /// It's nearly beaten and about to go off.
    Panics { foe: usize },
    /// Your next move does this much more.
    Noted(i32),
    /// Something will drip on it at the end of this turn, and of the next ones.
    Dripping(i32),
    /// Nothing got through to it, so it got some health back.
    Rises { foe: usize, amount: i32 },
    /// Your next turn begins with this much guard.
    Promised(i32),
    /// If you end your turn without guard, somebody holds this much up for you.
    StandsBy(i32),
    /// And now they do.
    StandsIn(i32),
    /// `next`: so many more, and it goes off.
    Counts(i32),
    /// It took a bow, and your hit went over its head.
    Bows { foe: usize },
    /// You did the same thing twice, and it lets you know.
    Boos { foe: usize },
    /// You stumble: less energy next turn.
    Trips { foe: usize, amount: i32 },
    /// It has a tag now, and loses this much every turn.
    Tagged { foe: usize, amount: i32 },
    /// At the end of your next turn, this is coming.
    Due { foe: usize, damage: i32 },
    /// So many of your next moves cost 1 less.
    Unsaid(i32),
    /// Whatever your guard stops now is yours. With 0 the pocket is new, otherwise this is what was in it.
    Pocket(i32),
    /// Every turn begins with this much guard from now on.
    Always(i32),
    /// Your hit slid off.
    Slips { foe: usize },
    /// It has a train to catch.
    Leaves { foe: usize },
    /// `box`: this much is in there now.
    Boxed(i32),
    /// `drop`: when the turn ends, this falls on all of them.
    LastWord(i32),
    /// `shared`: some health for you.
    Heals(i32),
    /// It has had enough hits, and goes off.
    Pops { foe: usize, damage: i32, blocked: i32 },
    /// The other half of the pair feels it too.
    Feels { foe: usize, damage: i32 },
    /// `spawn`: this much is on its way.
    Helper(i32),
    /// `lock`: nobody gets in.
    Locked,
    /// And this one tried.
    LockedOut { foe: usize },
    /// `carry`: its guard is gone.
    Fetched { foe: usize },
    /// You've pricked yourself.
    Pricks { foe: usize, damage: i32, blocked: i32 },
    /// It gets smaller all by itself.
    Unwinds { foe: usize, damage: i32 },
    /// The light is red. Nothing gets through.
    Red { foe: usize },
    /// Now it's awake.
    Wakes { foe: usize },
    /// It has turned over, and this is how much health it has now.
    TurnsOver { foe: usize, now: i32 },
    /// `async`: this much more energy in the next turn.
    Ticket(i32),
    /// `within`: that's it.
    TooLate { foe: usize },
    /// `runner`: once more, please.
    Rerun,
    NewTurn,
    Won,
    Lost,
}

#[derive(Debug, Clone)]
pub struct Scrap {
    pub foes: Vec<Foe>,
    pub hp: i32,
    pub max_hp: i32,
    pub guard: i32,
    pub energy: i32,
    pub turn: usize,
    /// Damage of each swing, made in the forge. Starts over when it runs out.
    pub blade: Vec<i32>,
    pub swings: usize,
    /// (lesson id, honed)
    pub runes: Vec<(String, bool)>,
    /// The two moves inside `combo()`.
    pub combo: Option<[Move; 2]>,
    history: Vec<Move>,
    used_this_turn: Vec<Move>,
    /// What the move being made right now has cost. `for` goes around once for each.
    paid: i32,
    /// `scope` was played: this much extra falls on the foes along with your guard.
    pub falling: Option<i32>,
    /// `impl` was played: every swing of the blade also guards this much.
    pub taught: i32,
    /// `planb` was played: the next hit that gets through does this much less.
    pub plan_b: i32,
    /// `question` was played: hits of this turn come later, divided by this.
    passing: Option<i32>,
    /// What lands at the end of this turn, from the turn before.
    pub owed: i32,
    /// `letelse` was played: energy that waits for the next turn.
    saved: i32,
    /// How many hits got through to you so far.
    pub wounds: i32,
    /// `vec`: how many plates are on the pile.
    plates: i32,
    /// `closure` was played: every number of your next move is this much higher.
    pub note: i32,
    /// `lazy` was played: how often it still drips, and how hard.
    pub drip: (i32, i32),
    /// The damage you did this turn, for `ends`.
    done: i32,
    /// `trait` was played: guard that waits for the next turn.
    pub promised: i32,
    /// `default` was played: guard for the end of this turn, if you have none by then.
    pub stand_in: i32,
    /// `next`: how far it is from going off.
    pub count: i32,
    /// `silent` was played: so many of your next moves cost 1 less.
    pub unsaid: i32,
    /// `holds` was played: what your guard has stopped since then.
    pub pocket: Option<i32>,
    /// `forever` was played: every turn begins with this much guard.
    pub always: i32,
    /// `box`: the damage in the box, if there is one.
    pub parcel: Option<i32>,
    /// `drop` was played: this falls on everybody at the end of the turn.
    pub last_word: i32,
    /// `spawn` was played: one hit for each helper at the end of the turn.
    pub helpers: Vec<i32>,
    /// `lock` was played: the first hit against you does nothing.
    pub locked: bool,
    /// How often you've asked with `poll`.
    asked: i32,
    /// `runner` was played: what you did before that doesn't count any more for "once a turn".
    fresh: usize,
    /// Energy you've lost for the next turn.
    tripped: i32,
    rng: Rng,
    pub shards: usize,
}

pub const ENERGY: i32 = 3;

/// Moves that work once a turn.
fn only_once(m: &Move) -> bool {
    matches!(m, Move::Combo) || matches!(m, Move::Rune(id) if ["if", "borrow", "lend", "scope", "struct", "enum", "match", "iflet", "option", "planb", "question", "oops", "vec", "hashmap", "closure", "belt", "ends", "trait", "default", "generic", "bound", "dyn", "next", "only", "silent", "holds", "forever", "box", "drop", "rc", "cell", "shared", "join", "carry", "lock", "arc", "async", "both", "within", "poll", "runner"].contains(&id.as_str()))
}

/// These two take all the energy there is, so nothing makes them cheaper.
fn takes_all(m: &Move) -> bool {
    matches!(m, Move::Rune(id) if id == "for" || id == "await")
}

impl Scrap {
    pub fn new(id: &str, floor: usize, rng: &mut Rng) -> Self {
        let kind = kind(id);
        let foes = (0..kind.count)
            .map(|_| {
                let deeper = floor as i32 - 1;
                // A button has as many threads as it has, on every floor.
                let hp = if kind.traits.layers == 1 { kind.hp } else { kind.hp + rng.range(-1, 2) + deeper * 7 / kind.count as i32 };
                let step = rng.below(kind.plans.len());
                let mut foe = Foe {
                    name: kind.name,
                    sprite: kind.id,
                    hp,
                    max: hp,
                    guard: 0,
                    plan: kind.plans[step],
                    traits: kind.traits,
                    pinned: 0,
                    robbed: false,
                    bursting: false,
                    poked: false,
                    bowed: false,
                    tagged: 0,
                    due: None,
                    slick: false,
                    wrapped: 3,
                    asleep: kind.traits.dozes,
                    plans: kind.plans,
                    step,
                    // Deeper down, everything hits a bit harder. An echo is only as strong as whoever calls.
                    grown: if kind.traits.echoes > 0 { 0 } else if kind.count == 1 { deeper * 2 } else { deeper },
                };
                foe.plan = foe.planned();
                foe
            })
            .collect();
        Self {
            foes,
            hp: 30,
            max_hp: 30,
            guard: 0,
            energy: ENERGY,
            turn: 1,
            blade: vec![4],
            swings: 0,
            runes: Vec::new(),
            combo: None,
            history: Vec::new(),
            used_this_turn: Vec::new(),
            paid: 0,
            falling: None,
            taught: 0,
            plan_b: 0,
            passing: None,
            owed: 0,
            saved: 0,
            wounds: 0,
            plates: 0,
            note: 0,
            drip: (0, 0),
            done: 0,
            promised: 0,
            stand_in: 0,
            count: 3,
            unsaid: 0,
            pocket: None,
            always: 0,
            parcel: None,
            last_word: 0,
            helpers: Vec::new(),
            locked: false,
            asked: 0,
            fresh: 0,
            tripped: 0,
            rng: Rng::new(rng.roll()),
            shards: kind.shards,
        }
    }

    /// Puts in who you are: health, blade and runes.
    pub fn with_hero(mut self, hp: i32, max_hp: i32, blade: &[i32], runes: &[(String, bool)]) -> Self {
        self.hp = hp;
        self.max_hp = max_hp;
        self.blade = blade.to_vec();
        self.runes = runes.to_vec();
        self
    }

    fn honed(&self, rune: &str) -> bool {
        self.runes.iter().any(|(id, honed)| id == rune && *honed)
    }

    /// All moves you know, in the order of their keys.
    pub fn moves(&self) -> Vec<Move> {
        let mut out = vec![Move::Blade, Move::Guard];
        out.extend(self.runes.iter().map(|(id, _)| Move::Rune(id.clone())));
        if self.combo.is_some() {
            out.push(Move::Combo);
        }
        out
    }

    pub fn cost(&self, m: &Move) -> i32 {
        let full = self.full_cost(m);
        // `for` and `await` take whatever there is, so there's nothing to save.
        if self.unsaid > 0 && !takes_all(m) { (full - 1).max(0) } else { full }
    }

    /// Without anything that makes it cheaper.
    fn full_cost(&self, m: &Move) -> i32 {
        match m {
            Move::Blade | Move::Guard => 1,
            Move::Combo => !self.honed("fn") as i32,
            Move::Rune(id) if id == "for" || id == "await" => self.energy.max(1),
            Move::Rune(id) if ["move", "clone", "inside"].contains(&id.as_str()) => 2 - self.honed(id) as i32,
            Move::Rune(id) if id == "lock" => 2 - self.honed("lock") as i32,
            Move::Rune(id) if ["slice", "result", "nest"].contains(&id.as_str()) => 2,
            Move::Rune(id) if id == "box" => self.parcel.is_none() as i32,
            Move::Rune(id) if ["option", "letelse", "default", "next", "silent", "cell", "poll", "runner"].contains(&id.as_str()) => 0,
            Move::Rune(_) => 1,
        }
    }

    /// Why a move can't be made right now, or `None` if it can.
    pub fn problem_with(&self, m: &Move, foe: usize) -> Option<&'static str> {
        if self.cost(m) > self.energy {
            return Some("You don't have the energy for that. Space ends your turn.");
        }
        let once = only_once(m);
        let since = if *m == Move::Rune("runner".into()) { 0 } else { self.fresh };
        if once && self.used_this_turn[since..].contains(m) {
            return Some("That one works once a turn.");
        }
        match m {
            Move::Rune(id) if id == "rc" && self.guard == 0 => Some("You have no guard to share yet."),
            Move::Rune(id) if id == "cell" && matches!(self.foes[foe].plan, Plan::Rest | Plan::WindUp) && !self.in_the_dark(foe) => {
                Some("There's no number in that plan.")
            }
            Move::Rune(id) if id == "as" && self.guard == 0 => Some("You have no guard to pour out."),
            Move::Rune(id) if id == "fn" && self.packable().is_none() => Some("Make two moves first. Then you can pack them."),
            Move::Rune(id) if id == "let" && self.foes[foe].pinned > 0 => Some("Its plan is already in ink."),
            Move::Rune(id) if id == "move" && self.foes[foe].robbed => Some("You took what it had. There's nothing more to take."),
            Move::Rune(id) if ["move", "borrow"].contains(&id.as_str()) && self.foes[foe].plan == Plan::Rest && !self.in_the_dark(foe) => {
                Some("It's resting. There's no plan to use.")
            }
            Move::Rune(id) if id == "inside" && matches!(self.foes[foe].plan, Plan::Rest | Plan::WindUp) && !self.in_the_dark(foe) => {
                Some("There's no number in that plan.")
            }
            Move::Rune(id) if id == "iflet" && matches!(self.foes[foe].plan, Plan::Hit(_) | Plan::Guard(_)) && !self.in_the_dark(foe) => {
                Some("It isn't resting, so nothing would happen.")
            }
            Move::Rune(id) if id == "bound" && !matches!(self.foes[foe].plan, Plan::Hit(_)) && !self.in_the_dark(foe) => {
                Some("Only for those who are about to hit you.")
            }
            Move::Rune(id) if id == "clone" && self.copyable().is_none() => Some("Make a move first. Then you can copy it."),
            Move::Rune(id) if id == "option" && !self.boxed() => Some("It's empty this turn. Look again in the next one."),
            Move::Rune(id) if id == "planb" && self.plan_b > 0 => Some("You already have a plan B."),
            Move::Rune(id) if id == "letelse" && self.energy == 0 => Some("There's no energy left to take along."),
            Move::Rune(id) if id == "lazy" && self.drip.0 > 0 => Some("One is dripping already."),
            Move::Rune(id) if id == "ends" && self.done == 0 => Some("Do some damage first. Then there's something to add up."),
            Move::Rune(id) if id == "tag" && self.foes[foe].tagged > 0 => Some("This one has a tag already."),
            Move::Rune(id) if id == "stay" && self.foes[foe].due.is_some() => Some("This one has a deadline already."),
            Move::Rune(id) if id == "silent" && self.unsaid > 0 => Some("Your next move is cheaper already."),
            Move::Rune(id) if id == "for" && self.energy == 0 => Some("You need some energy to whirl."),
            Move::Rune(id) if id == "runner" && !self.used_this_turn[self.fresh..].iter().any(only_once) => Some("Use something first that works only once a turn."),
            _ => None,
        }
    }

    /// The last move of this turn, if it's one that can be made again.
    fn copyable(&self) -> Option<Move> {
        let last = self.used_this_turn.last()?;
        let fits = !matches!(last, Move::Rune(id) if ["fn", "for", "clone", "let", "scope", "impl", "planb", "letelse", "question", "closure", "lazy", "trait", "default", "next", "tag", "stay", "silent", "holds", "forever", "box", "drop", "rc", "cell", "spawn", "join", "lock", "async", "await", "poll", "runner"].contains(&id.as_str()));
        fits.then(|| last.clone())
    }

    /// You can't see what this one plans.
    fn in_the_dark(&self, foe: usize) -> bool {
        self.foes[foe].traits.hidden && self.foes[foe].pinned == 0
    }

    fn packable(&self) -> Option<[Move; 2]> {
        match self.history.as_slice() {
            [.., a, b] => Some([a.clone(), b.clone()]),
            _ => None,
        }
    }

    pub fn next_swing(&self) -> i32 {
        self.blade[self.swings % self.blade.len()]
    }

    /// Which one of the three `enum` is this turn: hit, guard or energy.
    fn picked(&self) -> usize {
        (self.turn - 1) % 3
    }

    /// Is there something in the box of `option` this turn?
    fn boxed(&self) -> bool {
        self.turn % 2 == 1
    }

    /// What `oops` does: more for every hit that got through.
    fn lesson_learned(&self) -> i32 {
        6 + self.wounds * if self.honed("oops") { 4 } else { 3 }
    }

    /// How many different moves you've made in this scrap, with one that you're about to make.
    fn tally(&self) -> i32 {
        let mut seen: Vec<&Move> = Vec::new();
        for m in &self.history {
            if !seen.contains(&m) {
                seen.push(m);
            }
        }
        let new = !seen.iter().any(|m| **m == Move::Rune("hashmap".into()));
        seen.len() as i32 + new as i32
    }

    /// What `ends` does: the damage of this turn once more, up to a point.
    fn total(&self) -> i32 {
        self.done.min(if self.honed("ends") { 22 } else { 15 })
    }

    /// What a move would do right now, with the numbers filled in.
    pub fn describe(&self, m: &Move, foe: usize) -> String {
        let in_the_dark = self.in_the_dark(foe);
        let foe = &self.foes[foe];
        match m {
            Move::Blade if self.taught > 0 => format!("Hits for {}, and guards {}.", self.next_swing(), self.taught),
            Move::Blade => format!("Hits for {}.", self.next_swing()),
            Move::Guard => "Stops 5 damage this turn.".into(),
            Move::Combo => match &self.combo {
                Some([a, b]) => format!("{} and {}, in one go.", name(a), name(b)),
                None => String::new(),
            },
            Move::Rune(id) => match id.as_str() {
                "let" if self.honed("let") => "In ink: for two more turns it does exactly the same.".into(),
                "let" => "In ink: next turn it does exactly the same again.".into(),
                "mut" => {
                    let part = if self.honed("mut") { 4 } else { 2 };
                    match foe.plan {
                        Plan::Hit(n) | Plan::Guard(n) if !in_the_dark => format!("Rewrites its number: {n} becomes {}.", n / part),
                        Plan::Rest if !in_the_dark => "Rewrites its number. Resting has no number.".into(),
                        Plan::WindUp if !in_the_dark => "Rewrites its run-up: nothing of it is left.".into(),
                        _ => format!("Rewrites its number: only 1/{part} of it is left."),
                    }
                }
                "as" if self.guard == 0 => "Turns your guard into damage. You have none yet.".into(),
                "as" => format!("Turns your {} guard into {} damage.", self.guard, self.guard + self.honed("as") as i32 * 5),
                "fn" => match self.packable() {
                    Some([a, b]) => format!("Packs {} and {} into `combo()`.", name(&a), name(&b)),
                    None => "Packs your last two moves into one. Make two first.".into(),
                },
                "if" => {
                    let n = if self.honed("if") { 13 } else { 9 };
                    match foe.plan {
                        _ if in_the_dark => format!("If it hits, guard {n}. If not, {n} damage."),
                        Plan::Hit(_) => format!("It hits this turn, so: guard {n}."),
                        _ => format!("It doesn't hit this turn, so: {n} damage."),
                    }
                }
                "for" => {
                    let step = if self.honed("for") { 4 } else { 3 };
                    let hits: Vec<String> = (1..=self.energy.max(1)).map(|n| (n * step).to_string()).collect();
                    match hits.len() {
                        0..7 => format!("Uses all energy. Hits for {}.", hits.join(", ")),
                        _ => format!("Uses all energy. Hits for {} and on, up to {}.", hits[..3].join(", "), hits[hits.len() - 1]),
                    }
                }
                "move" => match foe.plan {
                    _ if in_the_dark => "Whatever it plans: you do it, and it can't.".into(),
                    Plan::Hit(n) => format!("Its plan is yours: {n} damage to it, none to you."),
                    Plan::Guard(n) => format!("Its plan is yours: you guard {n}, and it doesn't."),
                    Plan::WindUp => "Its run-up is yours: 1 more energy. It stands still.".into(),
                    Plan::Rest => "Takes its plan. Right now it has none.".into(),
                },
                "borrow" => {
                    let more = self.honed("borrow") as i32 * 3;
                    match foe.plan {
                        _ if in_the_dark => "Do what it does, whatever that is.".into(),
                        Plan::Hit(n) => format!("Do what it does: hit it for {}.", n + more),
                        Plan::Guard(n) => format!("Do what it does: guard {}.", n + more),
                        Plan::WindUp => "Do what it does: you get 1 energy back, now.".into(),
                        Plan::Rest => "Do what it does. Right now it does nothing.".into(),
                    }
                }
                "lend" => format!("Only this one may act, for {} less.", if self.honed("lend") { 7 } else { 3 }),
                "clone" => match self.copyable() {
                    Some(last) => format!("Does {} once more.", name(&last)),
                    None => "Repeats your last move of this turn.".into(),
                },
                "scope" => {
                    let more = self.honed("scope") as i32 * 4;
                    if more > 0 { format!("At the end, your guard + {more} drops on them.") } else { "At the end, the guard you have left drops on them.".into() }
                }
                "slice" => format!("Cuts {} off, right past its guard.", self.slice_of(foe.hp)),
                "struct" if self.honed("struct") => "Hits for 7 and guards 7, in one.".into(),
                "struct" => "Hits for 5 and guards 5, in one.".into(),
                "impl" => format!("From now on, every swing of your blade also guards {}.", self.taught + if self.honed("impl") { 3 } else { 2 }),
                "enum" => {
                    let (n, energy) = if self.honed("enum") { (13, 3) } else { (10, 2) };
                    match self.picked() {
                        0 => format!("This turn: {n} damage. Next turn: guard."),
                        1 => format!("This turn: guard {n}. Next turn: energy."),
                        _ => format!("This turn: {energy} more energy. Next turn: damage."),
                    }
                }
                "match" => {
                    let more = self.honed("match") as i32;
                    match foe.plan {
                        _ if in_the_dark => "Whatever it plans, there's an arm for it.".into(),
                        Plan::Hit(_) => format!("It hits, so: guard {}.", 8 + more * 3),
                        Plan::Guard(_) if more > 0 => "It guards, so: tear that down, 4 damage.".into(),
                        Plan::Guard(_) => "It wants to guard, so: stop it.".into(),
                        Plan::WindUp if more > 0 => "It winds up, so: stop it, 4 damage.".into(),
                        Plan::WindUp => "It winds up, so: stop it.".into(),
                        Plan::Rest => format!("It rests, so: {} damage.", 10 + more * 4),
                    }
                }
                "inside" => match foe.plan {
                    _ if in_the_dark => "Takes out the number, whatever it is.".into(),
                    Plan::Hit(n) => format!("There's a {n} in it: you guard {n}."),
                    Plan::Guard(n) => format!("There's a {n} in it: you hit for {n}."),
                    _ => "Takes the number out of its plan. There's none now.".into(),
                },
                "iflet" => {
                    let n = if self.honed("iflet") { 20 } else { 15 };
                    match foe.plan {
                        _ if in_the_dark => format!("If it rests or winds up: {n} damage. If not, nothing."),
                        Plan::Rest => format!("It rests, so: {n} damage."),
                        Plan::WindUp => format!("It winds up, so: {n} damage."),
                        _ => format!("Only when it rests or winds up: {n} damage."),
                    }
                }
                "option" if self.boxed() => format!("There's something in it this turn: {} damage, free.", if self.honed("option") { 9 } else { 6 }),
                "option" => "Empty this turn. There's something in it next turn.".into(),
                "planb" => format!("The next hit that gets through does {} less. Stays.", if self.honed("planb") { 14 } else { 9 }),
                "letelse" => format!("Ends your turn. {} energy waits for your next one.", self.energy + self.honed("letelse") as i32),
                "result" if foe.guard > 0 => "Err: its guard is in the way. But then that's gone.".into(),
                "result" => format!("No guard in the way, so: Ok, {} damage.", if self.honed("result") { 20 } else { 16 }),
                "question" if self.honed("question") => "Half of this turn's hit lands next turn instead.".into(),
                "question" => "What it does to you this turn lands next turn instead.".into(),
                "vec" => {
                    let each = if self.honed("vec") { 5 } else { 4 };
                    let plates = self.plates + 1;
                    format!("Plate number {plates} on the pile, and then: {} damage.", plates * each)
                }
                "hashmap" => {
                    let each = if self.honed("hashmap") { 3 } else { 2 };
                    format!("{} different moves so far, this one too: {} damage.", self.tally(), self.tally() * each)
                }
                "closure" => format!("Your next move hits and guards {} more, each time.", if self.honed("closure") { 6 } else { 4 }),
                "belt" => format!("{} damage, and the same for everybody else here.", if self.honed("belt") { 10 } else { 7 }),
                "lazy" => format!("Drips at the end of three turns: {} damage each.", if self.honed("lazy") { 7 } else { 5 }),
                "trait" => format!("Your next turn begins with {} guard.", if self.honed("trait") { 13 } else { 9 }),
                "default" if self.guard > 0 => "You've got guard already, so nobody has to stand in.".into(),
                "default" => format!("No guard when your turn ends? Then it's {}.", if self.honed("default") { 11 } else { 7 }),
                "generic" => format!("It started with {}, so: {} damage.", foe.max, self.fitted(foe)),
                "bound" => {
                    let n = if self.honed("bound") { 17 } else { 13 };
                    match foe.plan {
                        _ if in_the_dark => format!("If it's about to hit you: {n} damage. If not, nothing."),
                        Plan::Hit(_) => format!("It's about to hit you, so: {n} damage."),
                        _ => format!("Only for those who are about to hit you: {n} damage."),
                    }
                }
                "dyn" => {
                    let (each, moves) = (if self.honed("dyn") { 5 } else { 4 }, self.used_this_turn.len() as i32 + 1);
                    format!("Your move number {moves} this turn, so: {} damage.", each * moves)
                }
                "next" if self.count == 1 => format!("It's at 1, so now: {} damage.", if self.honed("next") { 24 } else { 18 }),
                "next" => format!("It's at {}. On the 1: {} damage.", self.count, if self.honed("next") { 24 } else { 18 }),
                "tag" => format!("{} damage at the end of every turn, past its guard.", if self.honed("tag") { 7 } else { 5 }),
                "stay" => format!("At the end of your next turn: {} damage.", if self.honed("stay") { 24 } else { 18 }),
                "only" => format!("{} damage, and its guard doesn't count.", if self.honed("only") { 13 } else { 9 }),
                "silent" if self.honed("silent") => "Your next two moves this turn cost 1 less each.".into(),
                "silent" => "Your next move this turn costs 1 less.".into(),
                "holds" => format!("Guard {}. What it stops, your next move does more.", if self.honed("holds") { 10 } else { 7 }),
                "forever" => format!("From now on, each turn begins with {} guard.", self.always + if self.honed("forever") { 4 } else { 3 }),
                "box" => match self.parcel {
                    None => format!("Puts {} damage in a box. It grows until you open it.", self.packed()),
                    Some(n) => format!("Opens the box, for nothing: {n} damage."),
                },
                "nest" => format!("Four hits, each inside the last: {}.", self.nested().map(|n| n.to_string()).join(", ")),
                "drop" => format!("After they've had their turn: {} damage for each.", if self.honed("drop") { 10 } else { 7 }),
                "rc" if self.guard == 0 => "As much guard again as you have. You have none yet.".into(),
                "rc" => format!("You have {} guard. {} more, shared.", self.guard, self.share()),
                "cell" => match foe.plan {
                    Plan::Hit(n) | Plan::Guard(n) if !in_the_dark => format!("Turns its number down: {n} becomes {}.", (n - self.turn_down()).max(0)),
                    _ => format!("Turns its number down by {}.", self.turn_down()),
                },
                "shared" => {
                    let (damage, health) = self.out_of_the_jar();
                    format!("{damage} damage, and {health} health for you.")
                }
                "spawn" => format!("After they've had their turn: {} for the weakest.", if self.honed("spawn") { 16 } else { 12 }),
                "join" => {
                    let waiting = self.helpers.iter().sum::<i32>() + self.last_word + self.parcel.unwrap_or(0) + foe.due.map_or(0, |(_, n)| n);
                    let first = if self.honed("join") { 10 } else { 6 };
                    if waiting > 0 { format!("{first} damage, and the {waiting} that you're waiting for.") } else { format!("{first} damage. You aren't waiting for anything right now.") }
                }
                "carry" if foe.guard > 0 => format!("It has {} guard. {} of that is yours.", foe.guard, self.fetched(foe.guard)),
                "carry" => format!("It has no guard. So you get {}.", self.fetched(0)),
                "send" => format!("Hits for {}. The next one does 4 more.", self.piped()),
                "lock" => "The first hit against you this turn does nothing.".into(),
                "arc" => format!("Hits for {}. You keep your guard.", self.both()),
                "async" => format!("Next turn, you have {} more energy.", if self.honed("async") { 3 } else { 2 }),
                "await" => {
                    let (guard, health) = self.nap(self.energy);
                    format!("Takes all your energy: {guard} guard, {health} health.")
                }
                "both" => format!("{0} and {0} damage, for two monsters or for one.", if self.honed("both") { 9 } else { 6 }),
                "within" => {
                    let (damage, late) = self.deadline();
                    format!("{damage} damage. With {late} health or less, it's over.")
                }
                "poll" => format!("{} damage, for nothing. More each time you ask.", self.answer()),
                "runner" => "What works only once a turn works once more.".into(),
                "ends" if self.done == 0 => "Adds up your damage of this turn. None so far.".into(),
                "ends" => format!("You did {} this turn. {} more.", self.done, self.total()),
                "oops" => format!("{} damage: 6, and {} for each hit you took.", self.lesson_learned(), if self.honed("oops") { 4 } else { 3 }),
                _ => String::new(),
            },
        }
    }

    /// How much guard `carry` brings back from somebody who has this much.
    fn fetched(&self, guard: i32) -> i32 {
        let (most, else_) = if self.honed("carry") { (18, 10) } else { (12, 7) };
        if guard > 0 { guard.min(most) } else { else_ }
    }

    /// What `send` does now. The longer the pipe, the more comes out.
    fn piped(&self) -> i32 {
        let sent = self.used_this_turn.iter().filter(|m| matches!(m, Move::Rune(id) if id == "send")).count() as i32;
        4 * sent + if self.honed("send") { 6 } else { 4 }
    }

    /// `arc`: your hit and your guard, together.
    fn both(&self) -> i32 {
        if self.honed("arc") { 9 + self.guard.min(16) } else { 5 + self.guard.min(12) }
    }

    /// `await`: guard and health for this much energy.
    fn nap(&self, energy: i32) -> (i32, i32) {
        if self.honed("await") { (6 * energy, 3 * energy) } else { (5 * energy, 2 * energy) }
    }

    /// `within`: the damage, and how much health is too little after that.
    fn deadline(&self) -> (i32, i32) {
        if self.honed("within") { (8, 14) } else { (5, 10) }
    }

    /// `poll`: the more often you've asked, the more comes out.
    fn answer(&self) -> i32 {
        if self.honed("poll") { (4 + 2 * self.asked).min(14) } else { (2 + 2 * self.asked).min(10) }
    }

    /// Everybody who's helping you does it now.
    fn helpers_hit(&mut self, out: &mut Vec<Happening>) {
        for damage in std::mem::take(&mut self.helpers) {
            let weakest = (0..self.foes.len()).filter(|i| self.foes[*i].hp > 0).min_by_key(|i| self.foes[*i].hp);
            if let Some(foe) = weakest {
                self.hit(foe, damage, out);
            }
        }
    }

    /// What `box` puts into a new box.
    fn packed(&self) -> i32 {
        if self.honed("box") { 14 } else { 9 }
    }

    /// The four hits of `nest`, one in the other.
    fn nested(&self) -> [i32; 4] {
        if self.honed("nest") { [10, 5, 2, 1] } else { [8, 4, 2, 1] }
    }

    /// What `rc` adds to your guard.
    fn share(&self) -> i32 {
        self.guard.min(if self.honed("rc") { 15 } else { 10 })
    }

    fn turn_down(&self) -> i32 {
        if self.honed("cell") { 6 } else { 4 }
    }

    /// `shared`: damage for it, and health for you.
    fn out_of_the_jar(&self) -> (i32, i32) {
        if self.honed("shared") { (9, 5) } else { (7, 3) }
    }

    /// What `generic` does: a part of what it had at the start, whoever it is.
    fn fitted(&self, foe: &Foe) -> i32 {
        (foe.max / if self.honed("generic") { 4 } else { 6 }).max(4)
    }

    fn slice_of(&self, hp: i32) -> i32 {
        (hp / if self.honed("slice") { 2 } else { 3 }).max(3)
    }

    /// Makes a move. `strong` doubles what a rune does: you get that for a right answer in a call.
    pub fn play(&mut self, m: &Move, foe: usize, strong: bool) -> Vec<Happening> {
        let mut out = Vec::new();
        // The note was for this move, so after it, it's gone. (Unless this is the note itself.)
        let note = self.note;
        let cheaper = self.unsaid > 0 && self.full_cost(m) > 0 && !takes_all(m);
        self.paid = if takes_all(m) { self.energy } else { self.cost(m) };
        self.energy -= self.cost(m);
        self.unsaid -= cheaper as i32;
        let copied = self.copyable();
        if self.used_this_turn.contains(m) {
            for (i, foe) in self.foes.iter_mut().enumerate().filter(|(_, f)| f.hp > 0 && f.traits.boos > 0) {
                foe.grown += foe.traits.boos;
                if let Plan::Hit(n) = &mut foe.plan {
                    *n += foe.traits.boos;
                }
                out.push(Happening::Boos { foe: i });
            }
        }
        self.used_this_turn.push(m.clone());
        if let (Move::Rune(id), Some(last)) = (m, copied)
            && id == "clone"
        {
            for _ in 0..if strong { 2 } else { 1 } {
                self.act(&last, foe, false, &mut out);
            }
            self.history.push(last);
        } else if let (Move::Combo, Some(pair)) = (m, self.combo.clone()) {
            for part in &pair {
                self.act(part, foe, strong, &mut out);
            }
        } else {
            self.act(m, foe, strong, &mut out);
            if *m != Move::Rune("fn".into()) {
                self.history.push(m.clone());
            }
        }
        if note > 0 {
            self.note = 0;
        }
        if self.foes.iter().all(|f| f.hp <= 0) {
            out.push(Happening::Won);
        }
        out
    }

    fn act(&mut self, m: &Move, foe: usize, strong: bool, out: &mut Vec<Happening>) {
        let times = if strong { 2 } else { 1 };
        // The one you aimed at may be gone by now (inside a combo). Then take the next one.
        let foe = if self.foes[foe].hp > 0 { foe } else { self.foes.iter().position(|f| f.hp > 0).unwrap_or(foe) };
        match m {
            Move::Blade => {
                let damage = self.next_swing();
                self.swings += 1;
                self.hit(foe, damage, out);
                if self.taught > 0 {
                    self.raise_guard(self.taught, out);
                }
            }
            Move::Guard => self.raise_guard(5, out),
            Move::Combo => {}
            Move::Rune(id) => match id.as_str() {
                "let" => {
                    self.foes[foe].pinned = (1 + self.honed("let") as u8) * times as u8;
                    out.push(Happening::Pinned { foe });
                }
                "mut" => {
                    let part = if self.honed("mut") { 4 } else { 2 } * if strong { 100 } else { 1 };
                    if let Plan::Hit(n) | Plan::Guard(n) = &mut self.foes[foe].plan {
                        *n /= part;
                    } else if self.foes[foe].plan == Plan::WindUp {
                        self.foes[foe].plan = Plan::Rest;
                    }
                    out.push(Happening::Rewritten { foe });
                }
                "as" => {
                    let damage = (self.guard + self.honed("as") as i32 * 5) * times;
                    self.guard = 0;
                    self.hit(foe, damage, out);
                }
                "fn" => {
                    if let Some(pair) = self.packable() {
                        out.push(Happening::Packed(format!("{} + {}", name(&pair[0]), name(&pair[1]))));
                        self.combo = Some(pair);
                    }
                    if strong {
                        self.energy += 1;
                    }
                }
                "if" => {
                    let amount = if self.honed("if") { 13 } else { 9 } * times;
                    if matches!(self.foes[foe].plan, Plan::Hit(_)) {
                        self.raise_guard(amount, out);
                    } else {
                        self.hit(foe, amount, out);
                    }
                }
                "for" => {
                    let around = self.paid;
                    let step = if self.honed("for") { 4 } else { 3 } * times;
                    let mut at = foe;
                    for n in 1..=around {
                        if self.foes[at].hp <= 0 {
                            match self.foes.iter().position(|f| f.hp > 0) {
                                Some(next) => at = next,
                                None => break,
                            }
                        }
                        self.hit(at, n * step, out);
                    }
                }
                "move" => {
                    let plan = std::mem::replace(&mut self.foes[foe].plan, Plan::Rest);
                    self.foes[foe].robbed = true;
                    self.foes[foe].pinned = 0;
                    self.use_plan(plan, foe, 0, times, out);
                }
                "borrow" => {
                    let more = self.honed("borrow") as i32 * 3;
                    self.use_plan(self.foes[foe].plan, foe, more, times, out);
                }
                "lend" => {
                    let less = if self.honed("lend") { 7 } else { 3 } * times;
                    for i in 0..self.foes.len() {
                        if i != foe && self.foes[i].hp > 0 {
                            self.foes[i].plan = Plan::Rest;
                            out.push(Happening::Waits { foe: i });
                        }
                    }
                    if let Plan::Hit(n) | Plan::Guard(n) = &mut self.foes[foe].plan {
                        *n = (*n - less).max(0);
                    }
                    out.push(Happening::Rewritten { foe });
                }
                "scope" => self.falling = Some(self.honed("scope") as i32 * 4 + (times - 1) * 6),
                "slice" => {
                    let cut = self.slice_of(self.foes[foe].hp) * times;
                    let guard = std::mem::take(&mut self.foes[foe].guard);
                    self.hit(foe, cut, out);
                    self.foes[foe].guard = guard;
                }
                "struct" => {
                    let n = if self.honed("struct") { 7 } else { 5 } * times;
                    self.hit(foe, n, out);
                    self.raise_guard(n, out);
                }
                "impl" => {
                    self.taught += if self.honed("impl") { 3 } else { 2 } * times;
                    out.push(Happening::Taught(self.taught));
                }
                "enum" => {
                    let (n, energy) = if self.honed("enum") { (13, 3) } else { (10, 2) };
                    match self.picked() {
                        0 => self.hit(foe, n * times, out),
                        1 => self.raise_guard(n * times, out),
                        _ => {
                            self.energy += energy * times;
                            out.push(Happening::Breath(energy * times));
                        }
                    }
                }
                "match" => {
                    let more = self.honed("match") as i32;
                    match self.foes[foe].plan {
                        Plan::Hit(_) => self.raise_guard((8 + more * 3) * times, out),
                        Plan::Rest => self.hit(foe, (10 + more * 4) * times, out),
                        Plan::Guard(_) | Plan::WindUp => {
                            self.foes[foe].plan = Plan::Rest;
                            out.push(Happening::Waits { foe });
                            if more > 0 || strong {
                                self.hit(foe, 4 * times, out);
                            }
                        }
                    }
                }
                "inside" => match self.foes[foe].plan {
                    Plan::Hit(n) => self.raise_guard(n * times, out),
                    Plan::Guard(n) => self.hit(foe, n * times, out),
                    _ => {}
                },
                "iflet" => {
                    if matches!(self.foes[foe].plan, Plan::Rest | Plan::WindUp) {
                        self.hit(foe, if self.honed("iflet") { 20 } else { 15 } * times, out);
                    }
                }
                "option" => self.hit(foe, if self.honed("option") { 9 } else { 6 } * times, out),
                "planb" => {
                    self.plan_b = if self.honed("planb") { 14 } else { 9 } * times;
                    out.push(Happening::PlanB(self.plan_b));
                }
                "letelse" => {
                    self.saved = self.energy + self.honed("letelse") as i32 + times - 1;
                    self.energy = 0;
                    out.push(Happening::Saved(self.saved));
                }
                "result" => {
                    if self.foes[foe].guard > 0 {
                        self.foes[foe].guard = 0;
                        out.push(Happening::TornDown { foe });
                        let more = self.honed("result") as i32 * 5 + (times - 1) * 8;
                        if more > 0 {
                            self.hit(foe, more, out);
                        }
                    } else {
                        self.hit(foe, if self.honed("result") { 20 } else { 16 } * times, out);
                    }
                }
                "question" => self.passing = Some(if self.honed("question") { 2 } else { 1 } * times),
                "oops" => self.hit(foe, self.lesson_learned() * times, out),
                "vec" => {
                    self.plates += times;
                    self.hit(foe, self.plates * if self.honed("vec") { 5 } else { 4 }, out);
                }
                "hashmap" => self.hit(foe, self.tally() * if self.honed("hashmap") { 3 } else { 2 } * times, out),
                "closure" => {
                    self.note = if self.honed("closure") { 6 } else { 4 } * times;
                    out.push(Happening::Noted(self.note));
                }
                "belt" => {
                    for i in 0..self.foes.len() {
                        self.hit(i, if self.honed("belt") { 10 } else { 7 } * times, out);
                    }
                }
                "lazy" => {
                    self.drip = (3, if self.honed("lazy") { 7 } else { 5 } * times);
                    out.push(Happening::Dripping(self.drip.1));
                }
                "ends" => self.hit(foe, self.total() * times, out),
                "trait" => {
                    self.promised += if self.honed("trait") { 13 } else { 9 } * times;
                    out.push(Happening::Promised(self.promised));
                }
                "default" => {
                    self.stand_in = if self.honed("default") { 11 } else { 7 } * times;
                    out.push(Happening::StandsBy(self.stand_in));
                }
                "generic" => self.hit(foe, self.fitted(&self.foes[foe]) * times, out),
                "bound" => {
                    if matches!(self.foes[foe].plan, Plan::Hit(_)) {
                        self.hit(foe, if self.honed("bound") { 17 } else { 13 } * times, out);
                    }
                }
                "tag" => {
                    let amount = if self.honed("tag") { 7 } else { 5 } * times;
                    self.foes[foe].tagged = amount;
                    out.push(Happening::Tagged { foe, amount });
                }
                "stay" => {
                    let damage = if self.honed("stay") { 24 } else { 18 } * times;
                    self.foes[foe].due = Some((2, damage));
                    out.push(Happening::Due { foe, damage });
                }
                "only" => {
                    let guard = std::mem::take(&mut self.foes[foe].guard);
                    self.hit(foe, if self.honed("only") { 13 } else { 9 } * times, out);
                    self.foes[foe].guard = guard;
                }
                "silent" => {
                    self.unsaid = if self.honed("silent") { 2 } else { 1 } + (times - 1);
                    out.push(Happening::Unsaid(self.unsaid));
                }
                "holds" => {
                    self.raise_guard(if self.honed("holds") { 10 } else { 7 } * times, out);
                    self.pocket = Some(0);
                    out.push(Happening::Pocket(0));
                }
                "forever" => {
                    self.always += if self.honed("forever") { 4 } else { 3 } * times;
                    out.push(Happening::Always(self.always));
                }
                "box" => match self.parcel.take() {
                    Some(n) => self.hit(foe, n * times, out),
                    None => {
                        let n = self.packed() * times;
                        self.parcel = Some(n);
                        out.push(Happening::Boxed(n));
                    }
                },
                "nest" => {
                    for n in self.nested() {
                        self.hit(foe, n * times, out);
                    }
                }
                "drop" => {
                    self.last_word += if self.honed("drop") { 10 } else { 7 } * times;
                    out.push(Happening::LastWord(self.last_word));
                }
                "rc" => self.raise_guard(self.share() * times, out),
                "cell" => {
                    let less = self.turn_down() * times;
                    if let Plan::Hit(n) | Plan::Guard(n) = &mut self.foes[foe].plan {
                        *n = (*n - less).max(0);
                    }
                    out.push(Happening::Rewritten { foe });
                }
                "shared" => {
                    let (damage, health) = self.out_of_the_jar();
                    self.hit(foe, damage * times, out);
                    let health = (health * times).min(self.max_hp - self.hp);
                    if health > 0 {
                        self.hp += health;
                        out.push(Happening::Heals(health));
                    }
                }
                "spawn" => {
                    let n = if self.honed("spawn") { 16 } else { 12 } * times;
                    self.helpers.push(n);
                    out.push(Happening::Helper(n));
                }
                "join" => {
                    self.hit(foe, if self.honed("join") { 10 } else { 6 } * times, out);
                    self.helpers_hit(out);
                    for i in 0..self.foes.len() {
                        if self.last_word > 0 {
                            self.hit(i, self.last_word, out);
                        }
                        if let Some((_, damage)) = self.foes[i].due.take() {
                            self.hit(i, damage, out);
                        }
                    }
                    self.last_word = 0;
                    if let Some(n) = self.parcel.take() {
                        self.hit(foe, n, out);
                    }
                }
                "carry" => {
                    let amount = self.fetched(self.foes[foe].guard) * times;
                    if self.foes[foe].guard > 0 {
                        self.foes[foe].guard = 0;
                        out.push(Happening::Fetched { foe });
                    }
                    self.raise_guard(amount, out);
                }
                // This one is in the list already.
                "send" => self.hit(foe, (self.piped() - 4).max(4) * times, out),
                "lock" => {
                    self.locked = true;
                    out.push(Happening::Locked);
                }
                "arc" => self.hit(foe, self.both() * times, out),
                "async" => {
                    let n = if self.honed("async") { 3 } else { 2 } * times;
                    self.saved += n;
                    out.push(Happening::Ticket(n));
                }
                "await" => {
                    let (guard, health) = self.nap(self.paid);
                    self.raise_guard(guard * times, out);
                    let health = (health * times).min(self.max_hp - self.hp);
                    if health > 0 {
                        self.hp += health;
                        out.push(Happening::Heals(health));
                    }
                }
                "both" => {
                    let damage = if self.honed("both") { 9 } else { 6 } * times;
                    let other = (0..self.foes.len()).find(|i| *i != foe && self.foes[*i].hp > 0).unwrap_or(foe);
                    self.hit(foe, damage, out);
                    self.hit(other, damage, out);
                }
                "within" => {
                    let (damage, late) = self.deadline();
                    self.hit(foe, damage * times, out);
                    // A red light stops everything, a deadline too.
                    if (1..=late).contains(&self.foes[foe].hp) && !self.is_red(foe) {
                        self.foes[foe].hp = 0;
                        out.push(Happening::TooLate { foe });
                        out.push(Happening::FoeDied { foe });
                    }
                }
                "poll" => {
                    let damage = self.answer() * times;
                    self.asked += 1;
                    self.hit(foe, damage, out);
                }
                "runner" => {
                    self.fresh = self.used_this_turn.len();
                    self.energy += self.honed("runner") as i32 + times - 1;
                    out.push(Happening::Rerun);
                }
                "dyn" => self.hit(foe, self.used_this_turn.len() as i32 * if self.honed("dyn") { 5 } else { 4 } * times, out),
                "next" => {
                    self.count -= 1;
                    if self.count <= 0 {
                        self.count = 3;
                        self.hit(foe, if self.honed("next") { 24 } else { 18 } * times, out);
                    } else {
                        out.push(Happening::Counts(self.count));
                    }
                }
                _ => {}
            },
        }
    }

    /// You do what a foe had in mind.
    fn use_plan(&mut self, plan: Plan, foe: usize, more: i32, times: i32, out: &mut Vec<Happening>) {
        match plan {
            Plan::Hit(n) => self.hit(foe, (n + more) * times, out),
            Plan::Guard(n) => self.raise_guard((n + more) * times, out),
            Plan::WindUp => self.energy += times,
            Plan::Rest => {}
        }
    }

    fn raise_guard(&mut self, amount: i32, out: &mut Vec<Happening>) {
        let amount = amount + self.note;
        self.guard += amount;
        out.push(Happening::HeroGuards(amount));
    }

    /// The light is red in every first of two turns.
    pub fn is_red(&self, foe: usize) -> bool {
        self.foes[foe].traits.signals && self.turn % 2 == 1
    }

    fn hit(&mut self, foe: usize, damage: i32, out: &mut Vec<Happening>) {
        let damage = damage + self.note;
        let f = &mut self.foes[foe];
        if f.hp <= 0 {
            return;
        }
        if f.traits.bows && !f.bowed {
            f.bowed = true;
            out.push(Happening::Bows { foe });
            return;
        }
        if f.traits.slips {
            f.slick = !f.slick;
            if !f.slick {
                out.push(Happening::Slips { foe });
                return;
            }
        }
        if self.is_red(foe) {
            out.push(Happening::Red { foe });
            return;
        }
        let f = &mut self.foes[foe];
        let damage = (damage - f.traits.fluffy).max(0) * if f.traits.signals { 2 } else { 1 };
        let guarded = f.guard.min(damage);
        f.guard -= guarded;
        let mut through = damage - guarded;
        if f.traits.layers > 0 {
            through = through.min(f.traits.layers);
        }
        if f.traits.echoes > 0
            && let Plan::Hit(n) = &mut f.plan
        {
            *n = (*n).max(damage.min(f.traits.echoes));
        }
        self.wound(foe, through, damage - through, out);
        let f = &mut self.foes[foe];
        if f.asleep > 0 && f.hp > 0 {
            f.asleep = 0;
            out.push(Happening::Wakes { foe });
        }
        if f.traits.pops > 0 && f.hp > 0 {
            f.wrapped -= 1;
            if f.wrapped == 0 {
                f.wrapped = 3;
                let (damage, blocked) = self.take(self.foes[foe].traits.pops);
                // It's only a popper. The last bit of health it leaves to you.
                self.hp = self.hp.max(1);
                out.push(Happening::Pops { foe, damage, blocked });
            }
        }
        if self.foes[foe].traits.pricks > 0 {
            let (damage, blocked) = self.take(self.foes[foe].traits.pricks);
            self.hp = self.hp.max(1);
            out.push(Happening::Pricks { foe, damage, blocked });
        }
        if self.foes[foe].traits.pair && through > 0 {
            for other in 0..self.foes.len() {
                let f = &mut self.foes[other];
                if other != foe && f.traits.pair && f.hp > 0 {
                    f.hp -= through;
                    out.push(Happening::Feels { foe: other, damage: through });
                    if f.hp <= 0 {
                        out.push(Happening::FoeDied { foe: other });
                    }
                }
            }
        }
    }

    /// This much of its health is gone, whatever it hides behind.
    fn wound(&mut self, foe: usize, through: i32, blocked: i32, out: &mut Vec<Happening>) {
        let f = &mut self.foes[foe];
        f.hp -= through;
        f.poked |= through > 0;
        self.done += through;
        out.push(Happening::HitFoe { foe, damage: through, blocked });
        if f.hp <= 0 {
            out.push(Happening::FoeDied { foe });
        } else if f.traits.splits && f.hp * 2 <= f.max && self.foes.len() < 3 {
            let f = &mut self.foes[foe];
            f.traits.splits = false;
            f.max = f.hp;
            let twin = f.clone();
            self.foes.push(twin);
            out.push(Happening::Split { foe });
        } else {
            let f = &mut self.foes[foe];
            if f.traits.flips && through > 0 && f.pinned == 0 {
                f.step += 1;
                f.plan = f.planned();
                out.push(Happening::Flipped { foe });
            }
            if f.traits.panics > 0 && !f.bursting && f.hp * 3 <= f.max {
                f.bursting = true;
                if f.pinned == 0 {
                    f.plan = f.planned();
                }
                out.push(Happening::Panics { foe });
            }
        }
    }

    /// A hit arrives: your guard takes what it can, then plan B, and the rest is yours. Gives
    /// back what got through and what was stopped.
    fn take(&mut self, damage: i32) -> (i32, i32) {
        let guarded = self.guard.min(damage);
        self.guard -= guarded;
        if let Some(kept) = &mut self.pocket {
            *kept += guarded;
        }
        let mut through = damage - guarded;
        if through > 0 {
            let saved = self.plan_b.min(through);
            self.plan_b = 0;
            through -= saved;
        }
        self.hp -= through;
        self.wounds += (through > 0) as i32;
        (through, damage - through)
    }

    /// Your turn is over: the monsters do what they planned, and make new plans.
    pub fn end_turn(&mut self) -> Vec<Happening> {
        let mut out = Vec::new();
        let passing = self.passing.take();
        self.note = 0;
        let stand_in = std::mem::take(&mut self.stand_in);
        if stand_in > 0 && self.guard == 0 {
            self.guard = stand_in;
            out.push(Happening::StandsIn(stand_in));
        }
        let late = std::mem::take(&mut self.owed);
        if let Some(foe) = self.foes.iter().position(|f| f.hp > 0).filter(|_| late > 0) {
            let (damage, blocked) = self.take(late);
            out.push(Happening::Late { foe, damage, blocked });
            if self.hp <= 0 {
                self.hp = 0;
                out.push(Happening::Lost);
                return out;
            }
        }
        for i in 0..self.foes.len() {
            if self.foes[i].hp <= 0 {
                continue;
            }
            // Guard lasts until its own next turn.
            self.foes[i].guard = 0;
            match self.foes[i].plan {
                Plan::Hit(_) if self.foes[i].traits.maybe && self.rng.chance(50) => out.push(Happening::Nothing { foe: i }),
                Plan::Hit(_) if self.locked => {
                    self.locked = false;
                    out.push(Happening::LockedOut { foe: i });
                }
                Plan::Hit(damage) => {
                    if let Some(part) = passing {
                        self.owed += damage / part;
                        out.push(Happening::Passed { foe: i, damage: damage / part });
                    } else {
                        let (through, blocked) = self.take(damage);
                        out.push(Happening::HitHero { foe: i, damage: through, blocked });
                        if through > 0 {
                            self.foes[i].grown += self.foes[i].traits.stamps;
                            let amount = self.foes[i].traits.trips;
                            if amount > 0 {
                                self.tripped = amount;
                                out.push(Happening::Trips { foe: i, amount });
                            }
                        }
                    }
                    if self.foes[i].bursting {
                        self.foes[i].hp = 0;
                        out.push(Happening::FoeDied { foe: i });
                    }
                }
                Plan::Guard(amount) => {
                    self.foes[i].guard = amount;
                    out.push(Happening::FoeGuards { foe: i, amount });
                }
                Plan::WindUp => out.push(Happening::FoeWindsUp { foe: i }),
                Plan::Rest => out.push(Happening::FoeRests { foe: i }),
            }
            if self.hp <= 0 {
                self.hp = 0;
                out.push(Happening::Lost);
                return out;
            }
        }
        // Your guard goes out of scope here, and with `scope` it doesn't go quietly.
        if let Some(more) = self.falling.take() {
            let damage = self.guard + more;
            for i in 0..self.foes.len() {
                if damage > 0 {
                    self.hit(i, damage, &mut out);
                }
            }
        }
        self.locked = false;
        self.helpers_hit(&mut out);
        let last_word = std::mem::take(&mut self.last_word);
        if last_word > 0 {
            for i in 0..self.foes.len() {
                self.hit(i, last_word, &mut out);
            }
        }
        if let Some(n) = &mut self.parcel {
            *n = (*n + 6).min(if self.runes.iter().any(|(id, honed)| id == "box" && *honed) { 32 } else { 27 }).max(*n);
        }
        if let (1.., hard) = self.drip {
            self.drip.0 -= 1;
            if let Some(foe) = self.foes.iter().position(|f| f.hp > 0) {
                self.hit(foe, hard, &mut out);
            }
        }
        for i in 0..self.foes.len() {
            if self.foes[i].tagged > 0 && self.foes[i].hp > 0 {
                self.wound(i, self.foes[i].tagged, 0, &mut out);
            }
            match self.foes[i].due.take() {
                Some((1, damage)) => self.hit(i, damage, &mut out),
                Some((turns, damage)) => self.foes[i].due = Some((turns - 1, damage)),
                None => {}
            }
        }
        for foe in 0..self.foes.len() {
            let damage = self.foes[foe].traits.unwinds;
            if damage > 0 && self.foes[foe].hp > 0 {
                self.foes[foe].hp -= damage;
                out.push(Happening::Unwinds { foe, damage });
                if self.foes[foe].hp <= 0 {
                    out.push(Happening::FoeDied { foe });
                }
            }
        }
        for (foe, f) in self.foes.iter_mut().enumerate().filter(|(_, f)| f.hp > 0 && f.traits.turns_over && self.turn.is_multiple_of(3)) {
            // The narrow part is slow. A little sand is always left at the top.
            f.hp = (f.max - f.hp).max(f.max / 4);
            out.push(Happening::TurnsOver { foe, now: f.hp });
        }
        for (foe, f) in self.foes.iter_mut().enumerate().filter(|(_, f)| f.hp > 0 && f.traits.leaves == self.turn) {
            f.hp = 0;
            self.shards = 0;
            out.push(Happening::Leaves { foe });
        }
        if self.foes.iter().all(|f| f.hp <= 0) {
            out.push(Happening::Won);
            return out;
        }
        for (i, foe) in self.foes.iter_mut().enumerate() {
            if foe.traits.rises > 0 && !foe.poked && foe.hp > 0 && foe.hp < foe.max {
                let amount = foe.traits.rises.min(foe.max - foe.hp);
                foe.hp += amount;
                out.push(Happening::Rises { foe: i, amount });
            }
            foe.poked = false;
            foe.bowed = false;
            foe.asleep = foe.asleep.saturating_sub(1);
            foe.next_plan();
        }
        self.done = 0;
        self.turn += 1;
        self.guard = std::mem::take(&mut self.promised) + self.always;
        self.unsaid = 0;
        self.energy = (ENERGY + std::mem::take(&mut self.saved) - std::mem::take(&mut self.tripped)).max(1);
        self.used_this_turn.clear();
        self.fresh = 0;
        out.push(Happening::NewTurn);
        // What was in your pocket goes into your next move, like the note of `closure`.
        if let Some(kept @ 1..) = self.pocket.take() {
            self.note = kept.min(12);
            out.push(Happening::Pocket(self.note));
        }
        out
    }
}

pub fn name(m: &Move) -> String {
    match m {
        Move::Blade => "Blade".into(),
        Move::Guard => "Guard".into(),
        Move::Rune(id) => rune_text(id).title.into(),
        Move::Combo => "combo()".into(),
    }
}

impl Foe {
    fn next_plan(&mut self) {
        if self.pinned > 0 {
            // In ink: the same plan with the same number.
            self.pinned -= 1;
            return;
        }
        self.step += 1;
        self.grown += self.traits.grows;
        self.plan = self.planned();
    }

    fn planned(&self) -> Plan {
        if self.bursting {
            return Plan::Hit(self.traits.panics + self.grown);
        }
        if self.asleep > 0 {
            return Plan::Rest;
        }
        match self.plans[self.step % self.plans.len()] {
            Plan::Hit(n) => Plan::Hit(n + self.grown),
            other => other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fight(id: &str) -> Scrap {
        let runes: Vec<(String, bool)> =
            ["let", "mut", "as", "fn", "if", "for"].iter().map(|r| (r.to_string(), false)).collect();
        Scrap::new(id, 1, &mut Rng::new(4)).with_hero(30, 30, &[4], &runes)
    }

    fn rune(id: &str) -> Move {
        Move::Rune(id.into())
    }

    #[test]
    fn what_a_monster_does_fits_above_the_moves() {
        for kind in KINDS {
            assert!(kind.hello.chars().count() <= 74, "{}: {}", kind.id, kind.hello.chars().count());
        }
    }

    /// The window can be 80 wide, and then there are 54 letters for what a move does.
    #[test]
    fn what_a_move_does_fits_next_to_its_name() {
        let all = [
            "let", "mut", "as", "fn", "if", "for", "move", "borrow", "lend", "clone", "scope", "slice", "struct", "impl", "enum", "match", "inside", "iflet",
            "option", "planb", "letelse", "result", "question", "oops", "vec", "hashmap", "closure", "belt", "lazy", "ends", "trait", "default", "generic", "bound", "dyn", "next",
            "tag", "stay", "only", "silent", "holds", "forever", "box", "nest", "drop", "rc", "cell", "shared", "spawn", "join", "carry", "send", "lock", "arc", "async", "await", "both", "within", "poll", "runner",
        ];
        for (honed, kind) in [false, true].into_iter().flat_map(|h| KINDS.iter().map(move |k| (h, k))) {
            let runes: Vec<(String, bool)> = all.iter().map(|r| (r.to_string(), honed)).collect();
            for seed in 0..20 {
                let mut rng = Rng::new(seed);
                let mut s = Scrap::new(kind.id, 3, &mut rng).with_hero(500, 500, &[4], &runes);
                for _ in 0..30 {
                    for m in s.moves() {
                        let what: String = s.describe(&m, 0).chars().filter(|c| *c != '`').collect();
                        assert!(what.chars().count() <= 54, "{}: {}: {what}", name(&m), what.chars().count());
                        assert!(name(&m).chars().count() + honed as usize <= 9, "{} touches what it does", name(&m));
                    }
                    let ready: Vec<Move> = s.moves().into_iter().filter(|m| s.problem_with(m, 0).is_none()).collect();
                    let over = if ready.is_empty() { s.end_turn() } else { s.play(&rng.pick(&ready).clone(), 0, false) };
                    if over.iter().any(|h| matches!(h, Happening::Won | Happening::Lost)) {
                        break;
                    }
                }
            }
        }
    }

    #[test]
    fn a_pinned_plan_stays() {
        let mut s = fight("leech");
        let plan = s.foes[0].plan;
        s.play(&rune("let"), 0, false);
        s.end_turn();
        assert_eq!(s.foes[0].plan, plan);
        s.end_turn();
        assert_ne!(s.foes[0].plan, plan);
    }

    #[test]
    fn rewriting_halves_the_hit() {
        let mut s = fight("rat");
        s.foes[0].plan = Plan::Hit(6);
        s.play(&rune("mut"), 0, false);
        s.end_turn();
        assert_eq!(s.hp, 27);
    }

    #[test]
    fn guard_can_be_poured_out() {
        let mut s = fight("rat");
        let before = s.foes[0].hp;
        s.play(&Move::Guard, 0, false);
        s.play(&rune("as"), 0, false);
        assert_eq!((s.guard, before - s.foes[0].hp), (0, 5));
    }

    #[test]
    fn a_function_packs_two_moves() {
        let mut s = fight("rat");
        assert!(s.problem_with(&rune("fn"), 0).is_some());
        s.play(&Move::Blade, 0, false);
        s.play(&Move::Guard, 0, false);
        s.play(&rune("fn"), 0, false);
        assert_eq!(s.energy, 0);
        s.end_turn();
        let before = s.foes[0].hp;
        s.play(&Move::Combo, 0, false);
        assert_eq!((s.energy, s.guard, before - s.foes[0].hp), (2, 5, 4));
        assert!(s.problem_with(&Move::Combo, 0).is_some());
    }

    #[test]
    fn a_whirl_uses_everything() {
        let mut s = fight("leech");
        let before = s.foes[0].hp;
        s.play(&rune("for"), 0, false);
        assert_eq!((s.energy, before - s.foes[0].hp), (0, 3 + 6 + 9));
    }

    #[test]
    fn a_slime_splits_once() {
        let mut s = fight("slime");
        s.hit(0, 14, &mut Vec::new());
        assert_eq!(s.foes.len(), 2);
        s.hit(0, 3, &mut Vec::new());
        assert_eq!(s.foes.len(), 2);
    }

    #[test]
    fn a_flipbook_turns_a_page() {
        let mut s = fight("flipbook");
        s.foes[0].step = 0;
        s.foes[0].plan = Plan::Hit(11);
        let out = s.play(&Move::Blade, 0, false);
        assert!(out.contains(&Happening::Flipped { foe: 0 }));
        assert_eq!(s.foes[0].plan, Plan::Rest);
        s.play(&rune("let"), 0, false);
        s.play(&Move::Blade, 0, false);
        assert_eq!(s.foes[0].plan, Plan::Rest, "a page in ink doesn't turn");
    }

    #[test]
    fn a_stamp_presses_harder_once_it_got_through() {
        let mut s = fight("stamp");
        (s.foes[0].step, s.foes[0].plan) = (0, Plan::Hit(6));
        s.play(&Move::Guard, 0, false);
        s.play(&Move::Guard, 0, false);
        s.end_turn();
        assert_eq!(s.foes[0].plan, Plan::Hit(8), "stopped, so nothing is approved");
        s.end_turn();
        s.end_turn();
        assert_eq!(s.foes[0].plan, Plan::Hit(9));
    }

    #[test]
    fn moves_of_the_third_floor() {
        let third: Vec<(String, bool)> = ["struct", "impl", "enum", "match", "inside", "iflet"].iter().map(|r| (r.to_string(), false)).collect();
        let mut s = Scrap::new("rat", 3, &mut Rng::new(4)).with_hero(30, 30, &[4], &third);
        s.foes[0].hp = 100;
        s.foes[0].plan = Plan::Hit(11);
        assert!(s.problem_with(&rune("iflet"), 0).is_some(), "it isn't resting");
        s.play(&rune("inside"), 0, false);
        assert_eq!((s.guard, s.energy), (11, 1));
        s.end_turn();
        assert_eq!(s.hp, 30);
        s.play(&rune("impl"), 0, false);
        s.play(&Move::Blade, 0, false);
        assert_eq!((s.guard, s.foes[0].hp), (2, 96));
        s.play(&rune("enum"), 0, false);
        assert_eq!(s.guard, 12, "the second turn is guard");
        s.end_turn();
        s.foes[0].plan = Plan::Rest;
        s.play(&rune("match"), 0, false);
        s.play(&rune("iflet"), 0, false);
        s.play(&rune("struct"), 0, false);
        assert_eq!((s.guard, s.foes[0].hp), (5, 96 - 10 - 15 - 5));
        assert!(s.problem_with(&rune("inside"), 0).is_some(), "there's no number in resting");
    }

    #[test]
    fn moves_of_the_fourth_floor() {
        let fourth: Vec<(String, bool)> = ["option", "planb", "letelse", "result", "question", "oops"].iter().map(|r| (r.to_string(), false)).collect();
        let mut s = Scrap::new("rat", 4, &mut Rng::new(4)).with_hero(40, 40, &[4], &fourth);
        (s.foes[0].hp, s.foes[0].max, s.foes[0].plan) = (100, 100, Plan::Hit(12));
        s.play(&rune("option"), 0, false);
        assert_eq!((s.energy, s.foes[0].hp), (ENERGY, 94), "the box is free");
        s.play(&rune("planb"), 0, false);
        s.play(&rune("letelse"), 0, false);
        assert_eq!(s.energy, 0, "that's the end of the turn");
        s.end_turn();
        assert_eq!((s.hp, s.plan_b, s.energy), (40 - 3, 0, ENERGY + 2), "plan B took 9, and 2 energy came along");
        assert!(s.problem_with(&rune("option"), 0).is_some(), "it's empty every other turn");

        s.foes[0].plan = Plan::Hit(10);
        s.play(&rune("question"), 0, false);
        s.play(&rune("oops"), 0, false);
        assert_eq!(s.foes[0].hp, 94 - 9, "one hit got through so far");
        s.end_turn();
        assert_eq!((s.hp, s.owed), (37, 10), "it doesn't land now");
        s.foes[0].plan = Plan::Rest;
        s.play(&Move::Guard, 0, false);
        s.end_turn();
        assert_eq!((s.hp, s.owed), (32, 0), "but later it does, and a guard helps");

        s.foes[0].guard = 7;
        s.play(&rune("result"), 0, false);
        assert_eq!((s.foes[0].guard, s.foes[0].hp), (0, 85));
        s.end_turn();
        s.foes[0].guard = 0;
        s.play(&rune("result"), 0, false);
        assert_eq!(s.foes[0].hp, 85 - 16);
    }

    #[test]
    fn moves_of_the_fifth_floor() {
        let fifth: Vec<(String, bool)> = ["vec", "hashmap", "closure", "belt", "lazy", "ends"].iter().map(|r| (r.to_string(), false)).collect();
        let mut s = Scrap::new("bat", 5, &mut Rng::new(4)).with_hero(90, 90, &[4], &fifth);
        for f in &mut s.foes {
            (f.hp, f.max, f.plan) = (100, 100, Plan::Rest);
        }
        s.play(&rune("vec"), 0, false);
        assert_eq!(s.foes[0].hp, 96);
        s.play(&rune("belt"), 0, false);
        assert_eq!((s.foes[0].hp, s.foes[1].hp), (89, 93), "everybody on the belt");
        s.play(&rune("ends"), 0, false);
        assert_eq!(s.foes[0].hp, 89 - 15, "4 and 7 and 7, but never more than 15");
        s.end_turn();

        s.play(&rune("closure"), 0, false);
        s.play(&Move::Guard, 0, false);
        assert_eq!((s.guard, s.note), (9, 0), "the note is for one move");
        s.play(&rune("vec"), 0, false);
        assert_eq!(s.foes[0].hp, 74 - 8, "two plates by now");
        s.end_turn();

        s.play(&rune("lazy"), 0, false);
        assert_eq!(s.foes[0].hp, 66, "nothing yet");
        assert!(s.problem_with(&rune("lazy"), 0).is_some(), "one at a time");
        s.play(&rune("hashmap"), 0, false);
        assert_eq!(s.foes[0].hp, 66 - 14, "seven different moves");
        for _ in 0..4 {
            s.end_turn();
        }
        assert_eq!(s.foes[0].hp, 52 - 15, "three drips and no more");
    }

    #[test]
    fn moves_of_the_sixth_floor() {
        let sixth: Vec<(String, bool)> = ["trait", "default", "generic", "bound", "dyn", "next"].iter().map(|r| (r.to_string(), false)).collect();
        let mut s = Scrap::new("rat", 6, &mut Rng::new(4)).with_hero(90, 90, &[4], &sixth);
        (s.foes[0].hp, s.foes[0].max, s.foes[0].plan) = (120, 120, Plan::Hit(10));
        s.play(&rune("default"), 0, false);
        s.play(&rune("next"), 0, false);
        assert_eq!((s.energy, s.count), (ENERGY, 2), "both of them are free");
        s.play(&rune("trait"), 0, false);
        s.play(&rune("bound"), 0, false);
        assert_eq!(s.foes[0].hp, 120 - 13);
        s.play(&rune("dyn"), 0, false);
        assert_eq!(s.foes[0].hp, 107 - 20, "the fifth move this turn");
        s.end_turn();
        assert_eq!((s.hp, s.guard), (90 - 3, 9), "somebody held up 7, and the promise is kept");

        s.foes[0].plan = Plan::Rest;
        assert!(s.problem_with(&rune("bound"), 0).is_some(), "it isn't about to hit");
        s.play(&rune("generic"), 0, false);
        assert_eq!(s.foes[0].hp, 87 - 20, "a sixth of 120");
        s.play(&rune("default"), 0, false);
        s.play(&rune("next"), 0, false);
        assert!(!s.end_turn().contains(&Happening::StandsIn(7)), "you had guard of your own");
        assert_eq!(s.guard, 0);
        s.play(&rune("next"), 0, false);
        assert_eq!((s.foes[0].hp, s.count), (67 - 18, 3), "three, two, one");
    }

    #[test]
    fn moves_of_the_seventh_floor() {
        let seventh: Vec<(String, bool)> = ["tag", "stay", "only", "silent", "holds", "forever"].iter().map(|r| (r.to_string(), false)).collect();
        let mut s = Scrap::new("rat", 7, &mut Rng::new(4)).with_hero(90, 90, &[4], &seventh);
        (s.foes[0].hp, s.foes[0].max, s.foes[0].plan) = (120, 120, Plan::Hit(3));
        s.play(&rune("silent"), 0, false);
        assert_eq!((s.energy, s.unsaid), (ENERGY, 1));
        s.play(&rune("tag"), 0, false);
        assert_eq!((s.energy, s.unsaid), (ENERGY, 0), "for free, but only this one");
        assert!(s.problem_with(&rune("tag"), 0).is_some(), "one tag each");
        s.play(&rune("stay"), 0, false);
        s.play(&rune("holds"), 0, false);
        s.play(&rune("forever"), 0, false);
        assert_eq!((s.energy, s.guard, s.always), (0, 7, 3));
        s.end_turn();
        assert_eq!(s.foes[0].hp, 120 - 5, "the tag, but it's not check-out time yet");
        assert_eq!((s.hp, s.guard, s.note), (90, 3, 3), "what the guard stopped is in the pocket");

        s.foes[0].plan = Plan::Rest;
        s.foes[0].guard = 9;
        s.play(&rune("only"), 0, false);
        assert_eq!((s.foes[0].hp, s.foes[0].guard), (115 - 12, 9), "past its guard, with the 3 from the pocket");
        s.foes[0].guard = 0;
        s.end_turn();
        assert_eq!(s.foes[0].hp, 103 - 5 - 18);
        assert_eq!((s.guard, s.foes[0].due), (3, None), "every turn begins with a bit of guard");
        s.end_turn();
        assert_eq!(s.foes[0].hp, 80 - 5, "the tag stays");
    }

    #[test]
    fn moves_of_the_eighth_floor() {
        let eighth: Vec<(String, bool)> = ["box", "nest", "drop", "rc", "cell", "shared"].iter().map(|r| (r.to_string(), false)).collect();
        let mut s = Scrap::new("rat", 8, &mut Rng::new(4)).with_hero(90, 90, &[4], &eighth);
        (s.foes[0].hp, s.foes[0].max, s.foes[0].plan) = (120, 120, Plan::Hit(7));
        s.play(&rune("cell"), 0, false);
        assert_eq!((s.energy, s.foes[0].plan), (ENERGY, Plan::Hit(3)), "it costs nothing");
        s.play(&rune("box"), 0, false);
        assert_eq!((s.energy, s.parcel), (ENERGY - 1, Some(9)));
        s.play(&rune("drop"), 0, false);
        assert!(s.problem_with(&rune("rc"), 0).is_some(), "nothing to share yet");
        s.play(&Move::Guard, 0, false);
        s.energy = 1;
        s.play(&rune("rc"), 0, false);
        assert_eq!(s.guard, 10);
        s.end_turn();
        assert_eq!((s.hp, s.foes[0].hp, s.parcel), (90, 120 - 7, Some(15)), "the last word, and the box got heavier");

        s.foes[0].plan = Plan::Rest;
        s.foes[0].guard = 0;
        s.hp = 60;
        assert_eq!(s.play(&rune("box"), 0, false), [Happening::HitFoe { foe: 0, damage: 15, blocked: 0 }]);
        assert_eq!((s.energy, s.parcel), (ENERGY, None), "opening it is free");
        s.play(&rune("nest"), 0, false);
        assert_eq!((s.energy, s.foes[0].hp), (1, 98 - 15));
        s.play(&rune("shared"), 0, false);
        assert_eq!((s.hp, s.foes[0].hp), (63, 83 - 7));
    }

    #[test]
    fn moves_of_the_ninth_floor() {
        let ninth: Vec<(String, bool)> = ["spawn", "join", "carry", "send", "lock", "arc", "drop"].iter().map(|r| (r.to_string(), false)).collect();
        let mut s = Scrap::new("rat", 9, &mut Rng::new(4)).with_hero(90, 90, &[4], &ninth);
        (s.foes[0].hp, s.foes[0].max, s.foes[0].plan) = (200, 200, Plan::Hit(30));
        s.energy = 9;
        s.play(&rune("send"), 0, false);
        s.play(&rune("send"), 0, false);
        s.play(&rune("send"), 0, false);
        assert_eq!(s.foes[0].hp, 200 - 4 - 8 - 12);
        s.play(&rune("lock"), 0, false);
        assert_eq!(s.energy, 4, "a lock costs 2");
        s.play(&rune("spawn"), 0, false);
        s.play(&Move::Guard, 0, false);
        let guard = s.guard;
        s.play(&rune("arc"), 0, false);
        assert_eq!((s.foes[0].hp, s.guard), (176 - 5 - guard, guard), "the guard stays");
        let before = s.foes[0].hp;
        s.end_turn();
        assert_eq!((s.hp, s.foes[0].hp), (90, before - 12), "locked out, and the helper has been");

        (s.foes[0].guard, s.foes[0].plan) = (9, Plan::Hit(5));
        s.energy = 9;
        s.play(&rune("carry"), 0, false);
        assert_eq!((s.foes[0].guard, s.guard), (0, 9));
        s.play(&rune("spawn"), 0, false);
        s.play(&rune("spawn"), 0, false);
        s.play(&rune("drop"), 0, false);
        let before = s.foes[0].hp;
        s.play(&rune("join"), 0, false);
        assert_eq!(s.foes[0].hp, before - 6 - 12 - 12 - 7, "everything at once");
        s.end_turn();
        assert_eq!((s.hp, s.foes[0].hp), (90, before - 37), "and nothing twice");
    }

    #[test]
    fn moves_of_the_tenth_floor() {
        let tenth: Vec<(String, bool)> = ["async", "await", "both", "within", "poll", "runner"].iter().map(|r| (r.to_string(), false)).collect();
        let mut s = Scrap::new("rat", 10, &mut Rng::new(4)).with_hero(60, 90, &[4], &tenth);
        (s.foes[0].hp, s.foes[0].max, s.foes[0].plan) = (100, 100, Plan::Rest);
        assert!(s.problem_with(&rune("runner"), 0).is_some(), "nothing to run again yet");
        s.play(&rune("poll"), 0, false);
        assert!(s.problem_with(&rune("poll"), 0).is_some());
        s.play(&rune("runner"), 0, false);
        assert_eq!(s.problem_with(&rune("poll"), 0), None);
        s.play(&rune("poll"), 0, false);
        assert!(s.problem_with(&rune("poll"), 0).is_some() && s.problem_with(&rune("runner"), 0).is_some());
        assert_eq!((s.foes[0].hp, s.energy), (100 - 2 - 4, ENERGY));
        s.play(&rune("async"), 0, false);
        s.play(&rune("both"), 0, false);
        assert_eq!(s.foes[0].hp, 94 - 6 - 6, "there's only one, so it gets both");
        let left = s.energy;
        s.play(&rune("await"), 0, false);
        assert_eq!((s.energy, s.guard, s.hp), (0, 5 * left, 60 + 2 * left));
        s.end_turn();
        assert_eq!(s.energy, ENERGY + 2);
        s.foes[0].guard = 0;
        s.foes[0].hp = 16;
        assert!(!s.play(&rune("within"), 0, false).contains(&Happening::Won));
        s.end_turn();
        (s.foes[0].hp, s.foes[0].guard) = (15, 0);
        assert!(s.play(&rune("within"), 0, false).contains(&Happening::Won), "10 left: too late");
    }

    #[test]
    fn a_signal_somebody_asleep_and_an_hourglass() {
        let mut s = Scrap::new("signal", 10, &mut Rng::new(4)).with_hero(90, 90, &[4], &[]);
        let before = s.foes[0].hp;
        assert_eq!(s.play(&Move::Blade, 0, false), [Happening::Red { foe: 0 }]);
        assert_eq!(s.foes[0].hp, before);
        s.end_turn();
        s.foes[0].guard = 0;
        s.play(&Move::Blade, 0, false);
        assert_eq!(s.foes[0].hp, before - 8, "green counts double");

        let mut s = Scrap::new("dozer", 10, &mut Rng::new(4)).with_hero(90, 90, &[4], &[]);
        s.end_turn();
        s.end_turn();
        assert_eq!((s.foes[0].plan, s.hp), (Plan::Rest, 90));
        assert!(s.play(&Move::Blade, 0, false).contains(&Happening::Wakes { foe: 0 }));
        let mut s = Scrap::new("dozer", 10, &mut Rng::new(4)).with_hero(90, 90, &[4], &[]);
        (0..3).for_each(|_| drop(s.end_turn()));
        assert_eq!((s.foes[0].asleep, s.foes[0].plan == Plan::Rest), (0, false), "it wakes up by itself");

        let mut s = Scrap::new("hourglass", 10, &mut Rng::new(4)).with_hero(90, 90, &[4], &[]);
        let max = s.foes[0].max;
        s.foes[0].hp = max - 12;
        (0..2).for_each(|_| drop(s.end_turn()));
        assert_eq!(s.foes[0].hp, max - 12);
        assert!(s.end_turn().contains(&Happening::TurnsOver { foe: 0, now: (max / 4).max(12) }));
    }

    #[test]
    fn a_pincushion_some_yarn_and_a_button() {
        let mut s = Scrap::new("pincushion", 9, &mut Rng::new(4)).with_hero(90, 90, &[7], &[]);
        s.play(&Move::Blade, 0, false);
        assert_eq!(s.hp, 88);
        s.play(&Move::Guard, 0, false);
        s.play(&Move::Blade, 0, false);
        assert_eq!(s.hp, 88, "the guard took it");

        let mut s = Scrap::new("yarn-ball", 9, &mut Rng::new(4)).with_hero(90, 90, &[7], &[]);
        let before = s.foes[0].hp;
        s.end_turn();
        assert_eq!(s.foes[0].hp, before - 8);

        let mut s = Scrap::new("button", 9, &mut Rng::new(4)).with_hero(90, 90, &[30], &[]);
        assert_eq!(s.foes[0].hp, 8);
        s.foes[0].guard = 0;
        s.play(&Move::Blade, 0, false);
        assert_eq!(s.foes[0].hp, 7, "one thread, however hard");
    }

    #[test]
    fn a_popper_a_pair_and_an_echo() {
        let mut s = Scrap::new("popper", 8, &mut Rng::new(4)).with_hero(90, 90, &[2], &[]);
        s.energy = 9;
        s.play(&Move::Blade, 0, false);
        s.play(&Move::Blade, 0, false);
        assert_eq!(s.hp, 90);
        s.play(&Move::Blade, 0, false);
        assert_eq!((s.hp, s.foes[0].wrapped), (83, 3), "every third hit");
        s.hp = 3;
        (0..3).for_each(|_| drop(s.play(&Move::Blade, 0, false)));
        assert_eq!(s.hp, 1, "a popper never takes the last bit");

        let mut s = Scrap::new("mitten", 8, &mut Rng::new(4)).with_hero(90, 90, &[7], &[]);
        let before = [s.foes[0].hp, s.foes[1].hp];
        s.foes[1].guard = 5;
        s.play(&Move::Blade, 0, false);
        assert_eq!([s.foes[0].hp, s.foes[1].hp], before.map(|hp| hp - 7), "guard doesn't help against a feeling");

        let mut s = Scrap::new("echo-shell", 8, &mut Rng::new(4)).with_hero(90, 90, &[4, 9, 30], &[]);
        assert!(s.foes[0].plan == Plan::Hit(3) || s.foes[0].plan == Plan::Guard(6), "no stronger on a deep floor");
        (s.foes[0].hp, s.foes[0].plan) = (99, Plan::Hit(3));
        s.play(&Move::Blade, 0, false);
        assert_eq!(s.foes[0].plan, Plan::Hit(4));
        s.play(&Move::Blade, 0, false);
        assert_eq!(s.foes[0].plan, Plan::Hit(9));
        s.play(&Move::Blade, 0, false);
        assert_eq!(s.foes[0].plan, Plan::Hit(25), "not louder than this");
    }

    #[test]
    fn the_hotel_has_soap_and_towels_and_an_early_bird() {
        let mut s = Scrap::new("soap", 7, &mut Rng::new(4)).with_hero(90, 90, &[10], &[]);
        let before = s.foes[0].hp;
        s.play(&Move::Blade, 0, false);
        assert_eq!(s.play(&Move::Blade, 0, false), [Happening::Slips { foe: 0 }]);
        s.play(&Move::Blade, 0, false);
        assert_eq!(s.foes[0].hp, before - 20, "every second one");

        let mut s = Scrap::new("towel", 7, &mut Rng::new(4)).with_hero(90, 90, &[10], &[]);
        let before = s.foes[0].hp;
        s.play(&Move::Blade, 0, false);
        assert_eq!(s.foes[0].hp, before - 8);

        let mut s = Scrap::new("early-bird", 7, &mut Rng::new(4)).with_hero(90, 90, &[1], &[]);
        for _ in 0..4 {
            assert!(!s.end_turn().contains(&Happening::Leaves { foe: 0 }));
        }
        let last = s.end_turn();
        assert!(last.contains(&Happening::Leaves { foe: 0 }) && last.contains(&Happening::Won));
        assert_eq!(s.shards, 0);
    }

    #[test]
    fn the_theatre_has_its_own_manners() {
        let mut s = Scrap::new("star", 6, &mut Rng::new(4)).with_hero(90, 90, &[10], &[]);
        let before = s.foes[0].hp;
        assert_eq!(s.play(&Move::Blade, 0, false), [Happening::Bows { foe: 0 }]);
        s.play(&Move::Blade, 0, false);
        assert_eq!(s.foes[0].hp, before - 10, "it only bows once a turn");
        s.end_turn();
        s.play(&Move::Blade, 0, false);
        assert_eq!(s.foes[0].hp, before - 10, "but every turn again");

        let mut s = Scrap::new("heckler", 1, &mut Rng::new(4)).with_hero(90, 90, &[4], &[]);
        s.foes[0].plan = Plan::Hit(6);
        s.play(&Move::Blade, 0, false);
        s.play(&Move::Guard, 0, false);
        assert_eq!(s.foes[0].plan, Plan::Hit(6), "two different moves");
        assert!(s.play(&Move::Blade, 0, false).contains(&Happening::Boos { foe: 0 }));
        assert_eq!(s.foes[0].plan, Plan::Hit(9));

        let mut s = Scrap::new("trapdoor", 1, &mut Rng::new(4)).with_hero(90, 90, &[4], &[]);
        s.foes[0].plan = Plan::Hit(5);
        s.play(&Move::Guard, 0, false);
        s.end_turn();
        assert_eq!(s.energy, ENERGY, "your guard held");
        s.foes[0].plan = Plan::Hit(6);
        s.end_turn();
        assert_eq!(s.energy, ENERGY - 1);
        s.foes[0].plan = Plan::Rest;
        s.end_turn();
        assert_eq!(s.energy, ENERGY);
    }

    #[test]
    fn an_onion_has_layers_and_dough_rises() {
        let mut s = Scrap::new("onion", 5, &mut Rng::new(4)).with_hero(90, 90, &[30], &[]);
        let before = s.foes[0].hp;
        s.play(&Move::Blade, 0, false);
        assert_eq!(s.foes[0].hp, before - 9);

        let mut s = Scrap::new("dough", 5, &mut Rng::new(4)).with_hero(90, 90, &[10], &[]);
        let before = s.foes[0].hp;
        s.play(&Move::Blade, 0, false);
        s.end_turn();
        assert_eq!(s.foes[0].hp, before - 10, "you hit it, so it stays flat");
        s.end_turn();
        assert_eq!(s.foes[0].hp, before - 3);
        s.end_turn();
        assert_eq!(s.foes[0].hp, before, "never more than it had");
    }

    #[test]
    fn an_egg_is_sometimes_empty_and_a_puffer_goes_off() {
        let mut empty = 0;
        for seed in 0..40 {
            let mut s = Scrap::new("egg", 4, &mut Rng::new(seed));
            s.foes[0].plan = Plan::Hit(5);
            empty += s.end_turn().contains(&Happening::Nothing { foe: 0 }) as i32;
        }
        assert!((8..32).contains(&empty), "{empty} of 40 were empty");

        let mut s = Scrap::new("puffer", 1, &mut Rng::new(4)).with_hero(30, 30, &[20], &[]);
        (s.foes[0].hp, s.foes[0].max) = (24, 24);
        assert!(s.play(&Move::Blade, 0, false).contains(&Happening::Panics { foe: 0 }));
        assert_eq!(s.foes[0].plan, Plan::Hit(10));
        assert_eq!(s.end_turn().last(), Some(&Happening::Won), "it's gone after that, and so is some of your health");
        assert_eq!(s.hp, 20);
    }

    /// A player who picks any move that works, at random. If that player always wins or never
    /// wins, the choices don't matter and the scrap is dull.
    fn random_player(id: &str, runes: &[&str], seed: u64) -> Option<i32> {
        let mut rng = Rng::new(seed);
        let runes: Vec<(String, bool)> = runes.iter().map(|r| (r.to_string(), false)).collect();
        let mut s = Scrap::new(id, 1, &mut rng).with_hero(30, 30, &[4], &runes);
        for _ in 0..40 {
            loop {
                let foe = s.foes.iter().position(|f| f.hp > 0)?;
                let options: Vec<Move> = s.moves().into_iter().filter(|m| s.problem_with(m, foe).is_none()).collect();
                if options.is_empty() || (s.energy == 0) {
                    break;
                }
                let m = rng.pick(&options).clone();
                if s.play(&m, foe, false).contains(&Happening::Won) {
                    return Some(s.hp);
                }
            }
            match s.end_turn().last() {
                Some(Happening::Won) => return Some(s.hp),
                Some(Happening::Lost) => return None,
                _ => {}
            }
        }
        None
    }

    /// How good a position is, for a player who thinks one turn ahead.
    fn worth(s: &Scrap) -> i32 {
        // Something that will split still has its twin's health to come.
        let foes: i32 =
            s.foes.iter().filter(|f| f.hp > 0).map(|f| f.hp + 6 + f.traits.splits as i32 * (f.max / 2 + 6)).sum();
        s.hp * 2 - foes * 2 - s.owed * 2 + s.parcel.unwrap_or(0) + s.helpers.iter().sum::<i32>() + s.locked as i32 * 6 + s.asked * 3 + s.saved * 5 + s.plan_b.min(9) + s.guard + (3 - s.count) * 6 + (s.energy - ENERGY) * 5 + s.combo.is_some() as i32 * 6 + s.foes.iter().map(|f| (f.pinned > 0 && f.plan == Plan::Rest) as i32 * 4).sum::<i32>()
    }

    /// Tries every order of moves this turn, and gives back the best one with its worth.
    fn best_turn(s: &Scrap, depth: usize) -> (i32, Vec<(Move, usize)>) {
        let mut after = s.clone();
        after.end_turn();
        let mut best = (if after.hp <= 0 { -1000 } else { worth(&after) }, Vec::new());
        if depth == 0 {
            return best;
        }
        for m in s.moves() {
            for foe in 0..s.foes.len() {
                if s.foes[foe].hp <= 0 || s.problem_with(&m, foe).is_some() {
                    continue;
                }
                let mut next = s.clone();
                if next.play(&m, foe, false).contains(&Happening::Won) {
                    return (1000 + next.hp, vec![(m, foe)]);
                }
                let (value, mut moves) = best_turn(&next, depth - 1);
                if value > best.0 {
                    moves.insert(0, (m.clone(), foe));
                    best = (value, moves);
                }
            }
        }
        best
    }

    /// (health left, turns), or `None` for a loss.
    fn careful_player(id: &str, floor: usize, runes: &[&str], seed: u64) -> Option<(i32, usize)> {
        let runes: Vec<(String, bool)> = runes.iter().map(|r| (r.to_string(), false)).collect();
        let mut s = Scrap::new(id, floor, &mut Rng::new(seed)).with_hero(25 + 5 * floor as i32, 25 + 5 * floor as i32, &[4], &runes);
        for _ in 0..30 {
            for (m, foe) in best_turn(&s, 4).1 {
                if s.play(&m, foe, false).contains(&Happening::Won) {
                    return Some((s.hp, s.turn));
                }
            }
            match s.end_turn().last() {
                Some(Happening::Won) => return Some((s.hp, s.turn)),
                Some(Happening::Lost) => return None,
                _ => {}
            }
        }
        None
    }

    /// Thinking must pay. A careful player should win nearly always and lose only a little.
    #[test]
    fn thinking_pays() {
        const EARLY: &[&str] = &["let", "mut"];
        const LATE: &[&str] = &["let", "mut", "as", "fn", "if", "for"];
        const SECOND: &[&str] = &["move", "borrow", "lend", "clone", "scope", "slice"];
        const MIXED: &[&str] = &["mut", "as", "if", "move", "scope", "slice"];
        let mut cases = Vec::new();
        for id in mobs(1) {
            cases.extend([(1, *id, EARLY), (1, *id, LATE)]);
        }
        for id in mobs(2) {
            cases.extend([(2, *id, LATE), (2, *id, SECOND), (2, *id, MIXED)]);
        }
        const THIRD: &[&str] = &["struct", "impl", "enum", "match", "inside", "iflet"];
        const BLEND: &[&str] = &["mut", "for", "borrow", "slice", "match", "inside"];
        for id in mobs(3) {
            cases.extend([(3, *id, SECOND), (3, *id, THIRD), (3, *id, BLEND)]);
        }
        const FOURTH: &[&str] = &["option", "planb", "letelse", "result", "question", "oops"];
        const MIXTURE: &[&str] = &["for", "move", "match", "iflet", "planb", "letelse"];
        for id in mobs(4) {
            cases.extend([(4, *id, THIRD), (4, *id, FOURTH), (4, *id, MIXTURE)]);
        }
        const FIFTH: &[&str] = &["vec", "hashmap", "closure", "belt", "lazy", "ends"];
        const STEW: &[&str] = &["for", "iflet", "match", "closure", "lazy", "vec"];
        for id in mobs(5) {
            cases.extend([(5, *id, FOURTH), (5, *id, FIFTH), (5, *id, STEW)]);
        }
        const SIXTH: &[&str] = &["trait", "default", "generic", "bound", "dyn", "next"];
        const COSTUME: &[&str] = &["struct", "match", "option", "dyn", "bound", "next"];
        for id in mobs(6) {
            cases.extend([(6, *id, FIFTH), (6, *id, SIXTH), (6, *id, COSTUME)]);
        }
        const SEVENTH: &[&str] = &["tag", "stay", "only", "silent", "holds", "forever"];
        const LUGGAGE: &[&str] = &["for", "match", "closure", "bound", "silent", "tag"];
        for id in mobs(7) {
            cases.extend([(7, *id, SIXTH), (7, *id, SEVENTH), (7, *id, LUGGAGE)]);
        }
        const EIGHTH: &[&str] = &["box", "nest", "drop", "rc", "cell", "shared"];
        const JUMBLE: &[&str] = &["for", "match", "vec", "only", "box", "shared"];
        for id in mobs(8) {
            cases.extend([(8, *id, SEVENTH), (8, *id, EIGHTH), (8, *id, JUMBLE)]);
        }
        const NINTH: &[&str] = &["spawn", "join", "carry", "send", "lock", "arc"];
        const BUSY: &[&str] = &["vec", "drop", "stay", "join", "spawn", "lock"];
        for id in mobs(9) {
            cases.extend([(9, *id, EIGHTH), (9, *id, NINTH), (9, *id, BUSY)]);
        }
        const TENTH: &[&str] = &["async", "await", "both", "within", "poll", "runner"];
        const ASLEEP: &[&str] = &["box", "spawn", "join", "async", "within", "runner"];
        for id in mobs(10) {
            cases.extend([(10, *id, NINTH), (10, *id, TENTH), (10, *id, ASLEEP)]);
        }
        // Thinking takes a while, so several of them think at the same time.
        let results = std::sync::Mutex::new(Vec::new());
        crate::side_by_side(cases, |case| {
            let wins: Vec<_> = (0..8).filter_map(|seed| careful_player(case.1, case.0, case.2, seed)).collect();
            results.lock().unwrap().push((case, wins));
        });
        let mut bad = Vec::new();
        for ((floor, id, runes), wins) in results.into_inner().unwrap() {
            {
                let lost = (25 + 5 * floor) as f32 - wins.iter().map(|w| w.0 as f32).sum::<f32>() / wins.len().max(1) as f32;
                let turns = wins.iter().map(|w| w.1 as f32).sum::<f32>() / wins.len().max(1) as f32;
                println!("floor {floor} {id:7} {} runes from {}: wins {:2} of 8, loses {lost:4.1} health, {turns:.1} turns", runes.len(), runes[0], wins.len());
                if wins.len() < 7 || lost > 14.0 + 2.0 * floor as f32 {
                    bad.push(format!("{id} on floor {floor}, runes from {}: wins {} of 8, and it costs {lost} health", runes[0], wins.len()));
                }
            }
        }
        assert!(bad.is_empty(), "too hard for a careful player:\n{}", bad.join("\n"));
    }

    #[test]
    fn scraps_are_winnable_but_not_free() {
        for id in ["rat", "bat", "beetle", "shade", "leech", "slime", "imp", "ram", "flipbook", "stamp", "egg", "puffer", "onion", "dough", "kettle", "star", "heckler", "trapdoor", "soap", "towel", "early-bird", "popper", "mitten", "echo-shell", "pincushion", "yarn-ball", "button", "signal", "dozer", "hourglass"] {
            for runes in [&["let"][..], &["let", "mut", "as", "fn", "if", "for"]] {
                let results: Vec<Option<i32>> = (0..300).map(|seed| random_player(id, runes, seed)).collect();
                let wins = results.iter().flatten().count();
                let left: i32 = results.iter().flatten().sum::<i32>() / wins.max(1) as i32;
                println!("{id:7} {:2} runes: {:3}% won, {left} health left", runes.len(), wins / 3);
                assert!(wins > 60, "{id} with {runes:?}: a random player only wins {wins} of 300");
                assert!(left < 30, "{id} never hurts");
            }
        }
    }
}
