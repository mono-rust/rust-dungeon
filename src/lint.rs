//! Lint the moth explains compiler errors in plain words.
//!
//! The compiler's own message is always on the screen too. Lint only adds what the message means
//! for somebody who sees it for the first time.

use crate::gear::SKILLS;
use crate::judge::Problem;

/// (code, short name, what it means and what usually helps)
pub const ERRORS: &[(&str, &str, &str)] = &[
    ("E0004", "A door left open", "Your `match` doesn't cover every case. Add an arm for the ones it names, or `_` for \"anything else\"."),
    ("E0005", "What if it's another?", "`let` with a pattern only works if the pattern always fits. This one may not. Add `else { ... }` for when it doesn't, or use `if let` or `match`."),
    ("E0015", "Too early", "A `const` is worked out while compiling, and this call only works while the program runs."),
    ("E0023", "Wrong number of values", "The pattern takes out more or fewer values than the variant holds."),
    ("E0026", "No such field", "The struct has no field with that name."),
    ("E0027", "A field forgotten", "The pattern doesn't mention every field. Name them all, or end with `..`."),
    ("E0034", "Which one of them?", "Two traits both give this type a function with that name. Say which one you mean: `Trait::name(&value)`."),
    ("E0040", "Hands off drop", "You can't call `.drop()` yourself. Use `drop(value)`."),
    ("E0046", "Promise half kept", "The trait asks for more functions than you wrote in this `impl`."),
    ("E0053", "Not what was promised", "The function looks different from the one the trait describes. Compare the two lines."),
    ("E0061", "Wrong number of things", "You gave this function too many values, or too few."),
    ("E0063", "Empty field", "Every field of a struct needs a value when you make one."),
    ("E0069", "Nothing in return", "A bare `return;` in a function that promised a value."),
    ("E0072", "Endless box", "A type that contains itself would be endlessly big. Put a `Box` in between."),
    ("E0106", "Borrowed from whom?", "You hand back something borrowed, and Rust can't tell from which of the inputs. It wants a lifetime name such as `'a`."),
    ("E0107", "Wrong number of types", "Too many or too few types between the `< >`."),
    ("E0117", "Not yours", "Neither the trait nor the type is yours, so you can't bring the two together. One of them has to come from your own code."),
    ("E0119", "Said twice", "Two `impl` blocks both give this trait to the same type."),
    ("E0133", "Unsafe", "This is only allowed inside `unsafe`. You shouldn't need it down here."),
    ("E0170", "A catch-all by mistake", "This arm looks like one of the cases, but it's a new name, and a new name catches everything. Write the enum's name in front: `State::Asleep`."),
    ("E0200", "Unsafe promise", "This trait needs an `unsafe impl`."),
    ("E0252", "Same name twice", "Two `use` lines bring in the same name."),
    ("E0255", "Same name twice", "You define a name that a `use` line already brought in."),
    ("E0261", "Unknown lifetime", "You use a lifetime name such as `'a` without announcing it. Write it after the function's name: `fn pick<'a>(...)`."),
    ("E0263", "Same lifetime twice", "The lifetime name is announced twice."),
    ("E0267", "Break from where?", "`break` and `continue` only work inside a loop."),
    ("E0268", "Break from where?", "`break` and `continue` only work inside a loop."),
    ("E0276", "Too picky", "Your function asks for more than the trait does."),
    ("E0277", "These don't fit together", "You use a type in a place where it can't do that job, such as whole number times number with a point, or a loop over something that isn't a list. Turn one into the other, or pick another type."),
    ("E0282", "What kind?", "Rust can't work out the type. Say it yourself: `let x: Vec<i32> = ...`."),
    ("E0283", "What kind?", "More than one type would fit here. Say which one you mean."),
    ("E0308", "Expected one thing, got another", "Rust needs one type here and found a different one. If it found `()`, look for a `;` that stops the value from coming out."),
    ("E0310", "Might not live long enough", "The type could hold something borrowed. Add a lifetime bound such as `T: 'static`."),
    ("E0317", "Half an if", "An `if` that hands back a value needs an `else` too."),
    ("E0368", "Can't do that sum", "You want to change something with `+=` or `-=`, and this type can't. If it's a borrow, you mean what it leads to: put a `*` in front."),
    ("E0369", "Can't do that sum", "The type doesn't know this sign, such as `+` or `==`. For your own types, `#[derive(PartialEq)]` gives you `==`."),
    ("E0373", "It might outlive you", "A thread or closure borrows something that may be gone before it's done. Write `move` in front, so it takes the value along."),
    ("E0381", "Empty label", "The label exists, but nothing was put on it before you used it."),
    ("E0382", "Already given away", "You use a value after you gave it to somebody else. Borrow it with `&` instead, or give away a `.clone()`."),
    ("E0383", "Taken apart", "You can't take pieces out of a type that cleans up after itself."),
    ("E0384", "Written in ink", "You change something that was made with a plain `let`. Make it `let mut` if it should change."),
    ("E0403", "Same name twice", "Two generic parameters have the same name."),
    ("E0404", "Not a trait", "What you wrote after `impl` isn't a trait."),
    ("E0405", "Unknown trait", "Nobody has heard of this trait. A typing mistake, or a `use` line is missing."),
    ("E0407", "Not in the contract", "The trait doesn't have a function with this name."),
    ("E0412", "Unknown type", "Nobody has heard of this type. A typing mistake, or a `use` line is missing."),
    ("E0415", "Same name twice", "Two parameters have the same name."),
    ("E0416", "Same name twice", "A pattern uses one name for two things."),
    ("E0422", "Unknown struct", "There's no struct with this name."),
    ("E0423", "Not a function", "You use a type or a name as if it were a function or a value."),
    ("E0424", "Self?", "`self` only works in a function that has `self` among its parameters."),
    ("E0425", "Unknown name", "You use a name that nobody made here. Look for a typing mistake, a missing `let`, or a label that ended with its `}`."),
    ("E0426", "Unknown loop", "There's no loop with this name."),
    ("E0428", "Same name twice", "Two things in the same place have the same name."),
    ("E0432", "Lost on the way", "The path after `use` doesn't lead anywhere."),
    ("E0433", "Lost on the way", "Part of the path before `::` is unknown. Perhaps a `use` line is missing."),
    ("E0434", "Can't look outside", "A `fn` inside another function can't see its labels. A closure, `|x| ...`, can."),
    ("E0435", "Must be fixed", "The size of an array must be known before the program runs. Use a `Vec` for sizes that aren't."),
    ("E0449", "No need for pub", "`pub` doesn't go here."),
    ("E0499", "Two writers", "Two `&mut` borrows of the same thing at the same time. Only one may write. Finish with the first before you start the second."),
    ("E0500", "Two writers", "A closure wants to change something that is already borrowed."),
    ("E0502", "Reading and writing", "Somebody is still reading it with `&` while you want to change it. Finish reading first, or change it earlier."),
    ("E0503", "Still lent out", "You use something while it's lent out with `&mut`."),
    ("E0505", "Given away while lent out", "You give the value away while somebody still borrows it. Let the borrow end first."),
    ("E0506", "Changed while lent out", "You put a new value in something that is still borrowed."),
    ("E0507", "Not yours to take", "You only borrowed it, so you can't take it out and keep it. Borrow what's inside, or `.clone()` it."),
    ("E0508", "Not yours to take", "You can't pull one value out of an array like that. Borrow it with `&`, or `.clone()` it."),
    ("E0509", "Not yours to take", "You can't pull a field out of a type that cleans up after itself."),
    ("E0515", "Lending out something that's gone", "You hand back a borrow of something that was made in this function, and it disappears when the function ends. Hand back the thing itself."),
    ("E0520", "Same promise twice", "Two `impl` blocks clash."),
    ("E0521", "Escaped", "Something borrowed gets out of the function that borrowed it."),
    ("E0533", "Not a pattern", "This can't be used in a pattern."),
    ("E0559", "No such field", "The variant has no field with that name."),
    ("E0560", "No such field", "The struct has no field with that name."),
    ("E0562", "Not here", "`impl Trait` can't be used in this place."),
    ("E0565", "Bad attribute", "Something in a `#[...]` line isn't right."),
    ("E0571", "Break with a gift", "Only `loop` can hand something back with `break`. `for` and `while` can't."),
    ("E0572", "Return from where?", "`return` outside of a function."),
    ("E0581", "Loose lifetime", "The lifetime in the return type doesn't appear in any input."),
    ("E0583", "Missing file", "`mod name;` looks for a file, and it isn't there."),
    ("E0594", "Written in ink", "You change something behind a plain `&` or without `mut`."),
    ("E0596", "Not lent for writing", "You want to change something that isn't allowed to change. It needs `mut`, or you need `&mut` instead of `&`."),
    ("E0597", "Gone too soon", "The thing you borrowed disappears while somebody still uses the borrow. Make it live longer, or let go earlier."),
    ("E0599", "It can't do that", "This type has no function with that name. Look for a typing mistake, or it's a job for another type."),
    ("E0600", "Can't do that sum", "You can't put `!` or `-` in front of this type."),
    ("E0601", "No main", "A program needs `fn main()`."),
    ("E0603", "Private", "It exists, but it isn't `pub`, so you can't reach it from here."),
    ("E0604", "Can't pour that", "Only a `u8` can be poured into a `char` with `as`."),
    ("E0605", "Can't pour that", "`as` only works between plain types such as numbers. For others, look for `.into()`, `.parse()` or `.to_string()`."),
    ("E0606", "Can't pour that", "`as` can't go straight from the one to the other."),
    ("E0607", "Can't pour that", "`as` can't turn one kind of pointer into the other here."),
    ("E0608", "No numbers on the drawers", "You can only write `x[0]` on something with numbered places."),
    ("E0609", "No such field", "This value has no field with that name."),
    ("E0610", "No fields at all", "This is a plain value, such as a number. It has no fields."),
    ("E0614", "Nothing to follow", "`*` follows a borrow to the value behind it. This isn't a borrow."),
    ("E0615", "You forgot the brackets", "It's a function, so call it with `()`."),
    ("E0616", "Private", "The field exists, but it isn't `pub`."),
    ("E0618", "Not a function", "You put `()` behind something that can't be called."),
    ("E0620", "Can't pour that", "You can't pour into something without a fixed size. Try `&[..]`."),
    ("E0621", "Whose lifetime?", "What you hand back is tied to one input, and the function's first line doesn't say so."),
    ("E0689", "What kind of number?", "Rust doesn't know yet which number type this is. Say it: `2.0_f64`."),
    ("E0700", "Hidden borrow", "The hidden return type holds on to something borrowed."),
    ("E0716", "Gone too soon", "You borrowed something that only existed for one line. Give it a label with `let` first."),
    ("E0726", "Hidden lifetime", "This type keeps a borrow, so a lifetime belongs to its name. Announce it and use it: `impl<'a> Name<'a>`."),
    ("E0728", "Await where?", "`.await` only works inside `async`."),
    ("E0746", "Size unknown", "You can't hand back a bare trait. Use `impl Trait` or `Box<dyn Trait>`."),
    ("E0765", "Missing quote", "A text starts with `\"` and never ends."),
    ("E0766", "Missing quote", "A text starts with `\"` and never ends."),
    ("E0782", "Missing dyn", "To use a trait as a type, write `dyn` in front, or `impl`."),
    ("let_underscore_lock", "Let go at once", "`let _ = ...` keeps nothing, so the lock is given back in the same line. Give the guard a name, such as `_mine`, and it stays until the `}`."),
];

/// The short name of an error, and what it means.
pub fn meaning(code: &str) -> Option<(&'static str, &'static str)> {
    ERRORS.iter().find(|(c, _, _)| *c == code).map(|(_, name, what)| (*name, *what))
}

/// The move from your gear that this problem is about, if the compiler didn't find one.
pub fn missing_move(problem: &Problem) -> Option<&'static str> {
    SKILLS.iter().map(|(skill, _)| *skill).find(|s| problem.text.contains(&format!("cannot find function `{s}`")))
}

/// What Lint says about a message from the compiler.
pub fn explain(problem: &Problem) -> String {
    // A move that comes with gear you don't have yet.
    if let Some(skill) = missing_move(problem) {
        return format!("Your code doesn't know `{skill}()` yet. It's a move that comes with something you make at the forge.");
    }
    if !problem.yours {
        return match problem.code.as_deref() {
            Some("E0425") => "The monster calls your function and can't find it. Look at the name you gave it.".into(),
            Some("E0061") => "The monster puts a different number of things in than your function takes. Look at the round brackets after its name.".into(),
            _ => "The monster can't use your function the way you wrote it. Compare what goes in and what comes out with the task.".into(),
        };
    }
    if let Some((_, what)) = problem.code.as_deref().and_then(meaning) {
        // The most common mix-up of all deserves its own words.
        if problem.code.as_deref() == Some("E0308") && problem.label.contains("found `()`") {
            return "The function should give back a value, but it gives back nothing. Is there a `;` at the end of the last line? Take it away. Or is a line missing?".into();
        }
        // Newer compilers use the same number for an unknown label and an unknown type.
        if problem.code.as_deref() == Some("E0425") && problem.text.contains("cannot find type") {
            return "Nobody has heard of this type. Look for a typing mistake. Types start with a capital letter, except for the small ones such as `i32`, `bool` and `char`.".into();
        }
        return what.into();
    }
    let text = &problem.text;
    if text.contains("unclosed delimiter") {
        "A bracket opens and never closes. Count the `{` and the `}`.".into()
    } else if text.contains("unexpected closing delimiter") || text.contains("mismatched closing") {
        "There's one closing bracket too many, or it's the wrong kind.".into()
    } else if text.contains("expected `;`") {
        "Two lines run into each other. The first one wants a `;` at its end.".into()
    } else if text.starts_with("expected") {
        "The sentence isn't finished, or a sign is in the wrong place. Look just before the spot it points at.".into()
    } else if text.contains("overflow") {
        "The answer doesn't fit in the box for this kind of number.".into()
    } else {
        "This one isn't in my book. Read the compiler's own words, they're usually honest.".into()
    }
}

/// What Lint says when a program stops itself halfway.
pub fn explain_panic(text: &str) -> &'static str {
    if text.contains("index out of bounds") {
        "You asked for a place in a list that isn't there. The first place is 0."
    } else if text.contains("attempt to divide by zero") || text.contains("remainder with a divisor of zero") {
        "Somebody divided by zero, and even Rust can't do that."
    } else if text.contains("overflow") {
        "The number got too big, or too small, for its box."
    } else if text.contains("called `Option::unwrap()` on a `None`") {
        "`unwrap` opened a box that turned out to be empty."
    } else if text.contains("called `Result::unwrap()` on an `Err`") {
        "`unwrap` opened a box with an error in it."
    } else if text.contains("already borrowed") || text.contains("already mutably borrowed") {
        "Two borrows at the same time. `RefCell` only checks that while the program runs."
    } else if text.contains("nobody will ever ring the bell") {
        "Somebody said `Pending` and forgot to ring the bell first. That's `cx.waker().wake_by_ref()`."
    } else if text.contains("the clock never moves on") {
        "Somebody rings the bell each time they say `Pending`, so they're asked again at once, forever. If it's something that takes minutes, whoever finishes it has to ring."
    } else {
        "When a Rust program gets into a state it can't trust, it stops on the spot. That's called a panic."
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_is_in_order() {
        assert!(ERRORS.windows(2).all(|w| w[0].0 < w[1].0));
    }

    /// Whatever a monster or a lesson starts with, Lint has something to say about it.
    #[test]
    fn every_error_in_the_dungeon_is_in_the_book() {
        let game = crate::game::Game::new(None, crate::rng::Rng::new(1)).unwrap();
        let fights = game.floors.iter().flat_map(|f| &f.fights).chain(game.wardrobe.fights());
        for fight in fights.flat_map(|f| (0..f.problems()).map(|n| f.problem(n))) {
            for code in fight.error.iter().chain(&fight.wants) {
                assert!(meaning(code).is_some(), "{} starts with {code}", fight.id);
            }
        }
    }
}
