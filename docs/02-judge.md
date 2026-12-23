# 2. The judge

The code is in `src/judge/`. This is the heart of the game: your text goes in, and what really happens
comes out.

## Why the real compiler?

The game could compare your answer with a list of right answers. But there are a hundred ways to add up
some numbers, and a list would call ninety-nine of them wrong. So the game does what you'd do: it compiles
your code, runs it, and looks at what comes out.

It also means that every error message you see is real. What you learn to read here, you can read at work.

## Three steps

**Step 1: write two files.** Yours goes into `spell.rs`, untouched. Around it goes a `main.rs` that the
game writes. For a monster with the moves `strike(4)` and `strike(9)` it looks roughly like this:

```rust
include!("spell.rs");                 // your code, as if it stood here

mod wanted {                          // an answer that is known to win
    fn strike(shell: i32) -> i32 { shell + 1 }
    pub fn turn_0() -> i32 { strike(4) }
}
mod yours {                           // the same call, but with your function
    use super::*;
    pub fn turn_0() -> i32 { strike(4) }
}
```

Why two files and not one long one? Because of line numbers. Your code keeps its own file, so "error on
line 3" is line 3 in the editor.

**Step 2: run `rustc`.** With `--error-format=json` it doesn't print its messages as text but as JSON,
which a program can read. `diagnostics.rs` keeps the parts we need: the error code, the line, the message
and the suggestion.

**Step 3: run the program.** It calls both versions for each move and prints the results. Lines that are
meant for the game start with the invisible character `\u{1}`. Everything else was printed by you.

## What stops an endless loop?

Sooner or later you'll write a loop that never ends. Three things keep that from hurting:

- **Time.** After three seconds the game kills the program. (`wait` in `mod.rs`)
- **Memory.** `harness.rs` counts every byte your code asks for. Past 256 megabytes the program stops
  itself. In Rust you may replace the part that hands out memory, the *allocator*, and that's how it counts.
- **Printing.** After 200,000 letters the game stops reading.

What there isn't: a wall around your files. A spell can do whatever any program on your PC can do. That's
fine here, because the only one who types spells is you.

## Why doesn't the screen freeze?

Compiling takes a tenth of a second, and that would be three missing pictures. So it happens on a second
**thread**: a second worker, who walks beside the first one.

```rust
let (sender, receiver) = channel();
std::thread::spawn(move || {
    let _ = sender.send(judge(&dir, &job));
});
receiver
```

The channel is a pipe between the two. The second thread puts the verdict in at one end. The game looks
into the other end with every tick, `try_recv()`: "is there something yet?" If not, it draws the next
picture and looks again.

**Check yourself:** what would you see if the game used `recv()`, which waits, in place of `try_recv()`?
(Everything stands still until the verdict arrives.)
