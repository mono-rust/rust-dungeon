# 3. Floors are text files

Lessons and monsters aren't in the program code. They're in `content/floor_1.toml` and so on, and you can
change them without knowing how the rest works. TOML is a simple format: `name = value`, and `[[thing]]`
starts the next thing in a list.

## A monster

```toml
[[fight]]
id = "nameless-blob"
role = "guard"             # "guard", "elite" (on a treasure), "golem", "stray" or "boss"
lesson = "let"             # the lesson it belongs to
name = "Nameless Blob"
sprite = "blob"            # a picture from content/sprites.txt
enter = "It wobbles in the doorway, a little ashamed."
goal = "Make a label `power` that is one more than `shell`."
start = '''
fn strike(shell: i32) -> i32 {

    power
}
'''
answer = '''
fn strike(shell: i32) -> i32 {
    let power = shell + 1;
    power
}
'''
error = "E0425"            # the starting code is broken on purpose, in this way
turns = ["strike(4)", "strike({6..12})"]
hints = ["Which word makes a label?", "`let power = shell + 1;`"]
par = 19                   # this short earns the third star, counted in tokens
win = "It has a name now. It's Gary."
```

`{6..12}` becomes a random number from 6 to 12 when the fight starts, so you can't win by writing down the
answers.

Notice what's missing: the results. Nobody writes that `strike(4)` should be 5. The game runs `answer` and
compares.

## A lesson

A lesson is a list of **beats**. There are five kinds, and a good lesson mixes them:

| Kind | What it does |
| --- | --- |
| `scene` | a little story with a picture |
| `guess` | code, and "what do you think happens?" |
| `watch` | code that plays line by line, with a picture that changes |
| `point` | "which line is the trouble?" |
| `try` | a few lines to change and run, with no monster around |

A picture is made of letters. It can also move: `art = "@belt1"` asks for a little film from
`content/films.txt`, where the pictures stand one below the other with a `%` in between. If something moves in
the story, such as potatoes on a belt or a sword from one hand to another, show it moving.

In a `guess`, the right option is always written first, and the game shuffles them. A test makes sure that you
haven't mixed it up.

Behind the beats come `more` (the deeper explanation) and `docs` (where the official documentation
explains it). [CHECKLIST.md](CHECKLIST.md) says what makes a lesson good.

## More than one problem

If a monster always asked the same, you'd get past it with an answer that you know by heart. So each of them has three
problems about its idea. The first one is in the floor file, and the other two are in `content/again_N.toml`:

```toml
[[again]]
of = "flincher"
goal = "You have two fists, `left` and `right`, and it's only afraid of the stronger one. ..."
start = "..."
answer = "..."
turns = ["strike(5, 2)", "strike(2, 5)"]
```

They have to be about the same idea, and still be something else to do. Other names and other numbers aren't enough.
What a problem doesn't say, such as `given`, stays as it was in the first one.

Which one you get is up to `src/again.rs`, and it's a short file. It remembers three things about every monster: which
problem is open, whether you've tried it, and which one you solved last. The open one only changes in two places: in
`solved`, when you've beaten it, and in `everybody_thinks_again`, when you faint. Walking away doesn't call either of
them, and neither does quitting. That's all it takes to make sure that you find your half-written answer again.

Your code is kept under the name of the monster, and for the second and third problem there's a number behind it:
`flincher`, `flincher#2`, `flincher#3`. The first one has no number, because that's what older save files have in them.

## A place of its own

One line in a floor file says how it looks there:

```toml
scenery = { wall = "tiles", stone = "a4b0a8", ground = "5e3a32" }
```

`stone` and `ground` colour the map. `wall` is what you see behind a fight, and there are seven to choose from:
`stones`, `columns`, `shelves`, `hooks`, `tiles`, `curtains` and `wallpaper`. They're painted by `src/scenery.rs`, dot by dot, with a bit
of arithmetic and no pictures. The kitchen has a belt with food on it that never stops, because a floor about
iterators should have one.

A test makes sure that no two floors look the same, and that no wall outshines the monster in front of it.

## What they call you afterwards

Every floor hands out its own titles, evenly spread over its lessons. With six lessons and two titles you get one
after the third idea and one after the sixth.

```toml
ranks = [
  { name = "Stacker of Plates", says = "\"As many as you like, and not one of them on the floor,\" says Lint. \"I counted.\"" },
  { name = "Chef of the Long Belt", says = "..." },
]
```

A name has 23 letters at most, because that's how wide the side of the map is. [Chapter 15](15-rank-and-time.md) says
what happens with it.

## How text becomes structs

`src/content.rs` describes with structs what may be in such a file. One line above each struct does the
work:

```rust
#[derive(Deserialize)]
pub struct Docs {
    pub title: String,
    pub page: String,
}
```

`derive` means: "compiler, please write this code for me". Here it writes the code that turns TOML into a
`Docs`. If the file has a word that no struct knows, the game refuses to start and says which line.

The files are baked into the program with `include_str!`, while it's compiled. So the finished game is one
file, and it can't lose its floors.

## Add your own monster

1. Copy a `[[fight]]` block, give it a new `id`, and make it an `"elite"` with `after = "let"` (the
   lesson you need for it).
2. Run `cargo test --test content`. It compiles your answer and your starting code and tells you what's
   wrong with them.
   With `FLOOR=1` in front it only looks at floor one, which is a lot faster while you're trying things out.
3. Run the game. Elites sit in the side rooms.

## Strays

A stray is a monster that walks around instead of standing in a door. The rule for them: **a new monster
means a new problem.** No lesson has told you about it. Mostly it's code that looks right and isn't, the way
you'd find it at work.

![Ten of them](images/strays.png)

Two extra words in the file make such problems possible:

- `edits = 1` means that you may only change one line. So you have to find the mistake, and can't just write
  it all again. `changed_lines` in `src/spell.rs` counts: lines that are new, or lines that are gone,
  whichever is more.
- `edits = 0` means that not a single line may change, only the order. In a `match` that can be the whole
  mistake.
- `wants = "E0384"` turns the fight upside down. This one only gives up when the compiler refuses your code,
  with exactly that error. To break code on purpose you have to know why it worked.

![Everybody on floor three](images/floor-three.png)

![Everybody on floor four](images/floor-four.png)

![Everybody on floor five](images/floor-five.png)

![Everybody on floor six](images/floor-six.png)

![Everybody on floor seven](images/floor-seven.png)

![Everybody on floor eight](images/floor-eight.png)

![Everybody on floor nine](images/floor-nine.png)

![Everybody on floor ten](images/floor-ten.png)

| Stray | What's wrong with the code |
| --- | --- |
| Nope | Nothing. Break it with `E0384`: change something that isn't `mut`. |
| Overspill | Adds two `u8` before making them bigger, so it's too late. |
| Zero Percent | Divides before it multiplies, and whole numbers drop the rest. |
| The Other One | A second `let` inside the brackets makes a new label, and the old one never changes. |
| Almost | A snail that always stops one short: `1..n` leaves out the last one. |
| Boo | Uses a name after giving it away. |
| Nope's Sister | Nothing. Break it with `E0499`: two pens for one page. |
| Weeder | Takes things out of a list while walking through it from the front. |
| Carbon | Heals a copy and throws it away. |
| Accent | Cuts a text after one byte, in the middle of an É. |
| Same Same | Compares two structs with `==`, and nobody has told Rust how. |
| Teacup | Pours into a copy: `mut self` where it should say `&mut self`. |
| The Golden Goose | `Gold =>` in a `match` without `Coin::` in front is a new label, and a label fits everything. |
| Nope's Baby Brother | Nothing. Break it with `E0004`: leave a gap in a `match`. |
| Me First | The widest arm of the `match` stands first, so the others never get a turn. |
| Shrug | Counts a missing answer as a zero. |
| Eager Beaver | What's in the brackets of `unwrap_or` runs even when nobody needs it. |
| Crumb | Reads a number from a line that still has its line end. |
| Gulp | `if let Ok(n)` without an `else` swallows every error. |
| Nope's Grandpa | Nothing. Break it with `E0277`: a `?` that has nowhere to go. |
| Fuzz | Takes things out of a list while the loop still counts to the old end. |
| The Sieve | A `map` that nobody asks for anything, so it never runs. |
| Upside-Down Cake | `map` before `filter`, so the filter sees the wrong numbers. |
| The Empty Bowl | `max().unwrap()` works until the evening when the list is empty. |
| Nope's Aunt | Nothing. Break it with `E0502`: change a list while somebody looks at it. |
| Psst | The function is there, but the trait that it comes from hasn't been brought in with `use`. |
| Popcorn | Takes something out of a borrowed bag, and nobody has said that it can be copied. |
| The Spotlight | Wants a `dyn Actor` itself, and Rust can't know how big that is. |
| The Extra | Fills in one field of a struct and forgets the others. |
| Nope's Uncle | Nothing. Break it with `E0117`: neither the trait nor the type is yours. |
| The Doormat | Uses the tag `'a` three times, and nobody has announced it. |
| The Pillow | Keeps a borrow of a text that's made new in every round of the loop. |
| The Minibar | Borrows a text in the same line that makes it, so it's gone at the `;`. |
| The Guest Book | Wants to write on a page while a pen still has it as a `&mut`. |
| Nope's Dog | Nothing. Break it with `E0597`: the owner goes before the borrow does. |

## Look at a floor without playing there

```
cargo run --example jump 3 /tmp/try
```

makes a save that stands at the start of floor 3 and says how to open it. Your own game isn't touched.
