# Rust Dungeon

A dungeon in your terminal where you beat monsters by writing real Rust.

You walk through dark rooms with a lantern. At a glowing stone, a moth called Lint shows you one idea
of Rust: first something you can picture, then a guess, then code that plays out line by line. In the
doorway stands a monster that only gives way to that idea, written by you. The real Rust compiler
judges your code, and then your code does the fighting.

![A fight with the first boss](docs/images/fight.png)

## Play

You need [Rust](https://rustup.rs), version 1.88 or newer, and a terminal window of at least 80 by 24.

```
git clone https://github.com/mono-rust/rust-dungeon
cd rust-dungeon
cargo run --release
```

The game calls `rustc` each time you cast a spell, so Rust has to stay installed. That takes about a
tenth of a second on a normal PC. It works without internet.

| Where | Keys |
| --- | --- |
| On the map | arrows (or WASD, or HJKL) walk, `Tab` walks to the next thing, `n` notebook, `b` bag, `?` help |
| Writing code | `Ctrl+R` cast, `Ctrl+T` hint, `Ctrl+O` the compiler's full message, `Ctrl+Z` undo, `Esc` leave (your code is kept) |
| In a scrap | `1` to `9` moves, `Space` ends your turn |

## What's in it

- **Glowing stones** explain one idea at a time. Behind each one is a "read more" with a deeper
  explanation, and a "reference" that opens the page of the official Rust documentation.
- **Guards** stand in the doorways. You write a function, and it's called once for every move they make.
- **Scraps** are quick fights with small monsters, no typing. Every idea you've learned is a move that
  works the way it works in Rust: `let` pins a plan so it can't change, `move` takes something away for
  good, `&mut` makes everybody else wait.
- **The forge** turns a function you write into your blade.
- **Bosses** are too quick to fight by hand. You write how you fight, and then you watch.
- **The book of errors** collects every compiler error you meet. New ones are worth something, so
  breaking things pays.

So far there are two floors: variables and functions, and ownership. More are being dug.

## Learn from the code

- [How the game works](docs/README.md): a guide for beginners, step by step.
- [The rules for lessons](docs/CHECKLIST.md) that every new lesson is checked against.
- [PROGRESS.md](PROGRESS.md): what was decided and why, and what changed in each round.

## Is it safe to run?

Your spells are normal programs that run on your PC with your rights, exactly like `cargo run`. The game
only runs what you typed yourself and the examples that ship with it. A spell that never ends is stopped
after three seconds, and one that eats memory at 256 megabytes.
