# Rust Dungeon

A dungeon in your terminal where you beat monsters by writing real Rust.

## Why I made this

I wanted to learn Rust in a way that's actually fun, and not just by reading docs. So I made a
dungeon where the monsters are real Rust problems, and you win your gear by solving more of them.
Built with Claude.

## What it is

You walk through dark rooms with a lantern. At a glowing stone, a moth called Lint shows you one idea
of Rust: first something you can picture, then a guess, then code that plays out line by line. In the
doorway stands a monster that only gives way to that idea, written by you. The real Rust compiler
judges your code, and then your code does the fighting.

![A fight with the first boss](docs/images/fight.png)

![Walking up to it, on the map](docs/images/map.png)

## Play

You need [Rust](https://rustup.rs), version 1.88 or newer, and a terminal window of at least 80 by 24.

```
git clone https://github.com/mono-rust/rust-dungeon
cd rust-dungeon
cargo run --release
```

The game calls `rustc` each time you try your code, so Rust has to stay installed. That takes about a
tenth of a second on a normal PC. It works without internet.

| Where | Keys |
| --- | --- |
| On the map | arrows (or WASD, or HJKL) walk, `Tab` walks to the next thing, `n` notebook, `b` bag, `i` gear, `p` scratch pad, `z` the whole map, `?` how it all works |
| Writing code | `Ctrl+R` fight, `Ctrl+N` the next tab, `Ctrl+T` hint, `Ctrl+O` the compiler's full message, `Ctrl+Z` undo, `Esc` leave (your code is kept) |
| In a scrap | `1` to `9` moves, `Space` ends your turn |
| Everywhere | `F4` turns all sound off and on, `F5` only the music. On the map, `Esc` has how loud both are |

## Three places for your code

Every fight has three tabs. `Ctrl+N` goes from one to the next.

1. **Your answer:** type it right there.
2. **Scratch pad:** try things that cost nothing. It knows your answer, so
   `println!("{}", strike(3));` shows what your own function says. On the map, `p` opens it too.
3. **Your file:** write in your own editor, and hand in a `.rs` file or a whole folder, such as a Cargo
   project. Type the path or drop the file on the window, then press `Ctrl+R`. The game reads it at that
   moment and never watches it. If there's no file yet, `Ctrl+S` makes one with the starting code in it.
   Other crates don't work down here, only the standard library.

## Your player folder

Everything you have (floors, moves, gear, stars, rank, code and playtime) is in one folder in your home folder. It's called
`Rust Dungeon`, so on Windows it's `C:\Users\<your name>\Rust Dungeon`.

- **Make a backup:** quit the game and copy that folder to a safe place.
- **Put it back,** also on another computer: quit the game. If there's a `Rust Dungeon` already, give it another name. Then put
  your copy there.

The game makes backups by itself too. "Your player folder" on the first screen shows them, and you can go back to an
earlier one. [How it's kept safe](docs/18-player-folder.md) is in the guide.

## Sound

Steps, swords, and a voice for every monster. All of it is made by the game itself, out of numbers. On
Windows and macOS there's nothing to install. On Linux the game uses `pacat` or `aplay`, which nearly every
desktop has (if not, they're in the packages `pulseaudio-utils` and `alsa-utils`). No speaker? Then it's
quiet, and everything else works the same.

## What's in it

- **Glowing stones** explain one idea at a time. Behind each one is a "read more" with a deeper
  explanation, and a "reference" that opens the page of the official Rust documentation.
- **Guards** stand in the doorways. You write a function, and it's called once for every move they make.
- **Scraps** are quick fights with small monsters, no typing. Every idea you've learned is a move that
  works the way it works in Rust: `let` pins a plan so it can't change, `move` takes something away for
  good, `&mut` makes everybody else wait.
- **Strays** wander about with code that looks right and isn't. Find the mistake, and change one line, or
  two. A few of them want the opposite: break code that works, with exactly the error they ask for.
- **Bosses** are too quick to fight by hand. You write how you fight, and then you watch: both of you are
  on the screen, and the line of your code that runs is lit.
- **Golems** do exactly what your code tells them. That's harder than it sounds.
- **Gear:** hats, coats, blades, shields. All of it is won by solving Rust problems, and none of it makes a
  fight easier. A few pieces teach your code a new move, such as `parry()`.
- **The forge** has the puzzles for that gear, a function that becomes your blade, and the ring, where you
  try your moves on somebody who can take it.
- **The book of errors** collects every compiler error you meet. New ones are worth something, so
  breaking things pays.

![Things to wear, all won with Rust](docs/images/gear.png)

There are ten floors: variables and functions, then ownership, then structs, enums and `match`, then
things that may be missing or go wrong (`Option`, `Result` and `?`), then many things at once (lists, closures and
iterators), then abilities that different things can share (traits and generics), then how long a borrow may last
(lifetimes), then boxes and things with several owners (`Box`, `Drop`, `Rc` and `RefCell`), then doing several things
at the same time (threads, channels, `Mutex` and `Arc`), and then waiting well (`async` and `.await`). At the end there's a night train.

## Learn from the code

- [How the game works](docs/README.md): a guide for beginners, step by step.
- [The rules for lessons](docs/CHECKLIST.md) that every new lesson is checked against.
- [PROGRESS.md](PROGRESS.md): what was decided and why, and what changed in each round.

## Is it safe to run?

Your answers are normal programs that run on your PC with your rights, exactly like `cargo run`. The game
only runs what you typed or handed in yourself, and the examples that ship with it. One that never ends
is stopped after three seconds, and one that eats memory at 256 megabytes.

## License

[MIT](LICENSE): use it, change it and share it, as long as the license text stays with it.
