# 13. Files you hand in

File: `src/submit.rs`.

The game has an editor, but you already have one you like. So you can hand in a file, or a folder with a
whole project.

## What happens when you hand something in

1. **Find it.** What you typed becomes a path. Terminals put quotes around a file you drop on them, so those
   go, and `~` becomes your home.
2. **Read it, once.** The game never watches a file and never changes one.
3. **Pick the main file.** For a folder that's `src/main.rs` or `src/lib.rs`, or else the file with the
   function the monster calls. All other `.rs` files come along, so `mod plan;` keeps working.
4. **Make it fit.** The judge builds one program from your code and its own. Three things would clash:
   - Your `main`, because the judge has one too. It turns into empty lines, so no error message points to the
     wrong place, and no mistake in there stops you.
   - Lines such as `#![allow(dead_code)]`, which may only stand at the very top of a program. They turn into
     spaces.
   - Code that the game brings along, if your file has it too. It turns into empty lines.
5. **Judge it,** exactly like code you typed. Errors come with your own line numbers, and with the name of the
   file if it's another one.

## When your editor tidies up

Many editors run `rustfmt` whenever you save, a program that lays out code the way most people like it. One line
turns into three, and a comma appears at the end of a list. So the game must not go by how something looks.

`tokens::bare` takes a piece of code and leaves only the parts that mean something: names, numbers, words such as
`fn`. Spaces, brackets and commas are gone. `struct Hen { eggs: i32 }` and the same thing on three lines give the
same list. With that, two questions have an answer that doesn't depend on the layout:

- **Which code is the game's own?** `tokens::items` cuts your file into the things at its top, one `struct`, `fn` or
  `impl` each. If the list of one of them is the same as for something the game brings, it goes. So does one with the
  same name, because you may have put a `#[derive(Debug)]` in front of the game's struct to print it (`tokens::name`).
- **How many lines did you change?** Some monsters allow only one. For each line that you got, the game looks for its
  list somewhere in yours. What it can't find was changed.

A test puts the right answer into every starting file, runs `rustfmt` on it and hands it in.

## The starting file

If there's nothing at your path yet, `Ctrl+S` puts a file there with the task, the starting code, and a
`main` to play with. It opens the file with `create_new`, which fails if somebody else made a file there in
the meantime. So it can't ever write over something of yours.

If the monster needs code that you don't see in the game, that's at the end of the file, so your editor doesn't
complain. Your skills from the forge are in there as small stand-ins: `fn parry() -> i32 { 10 }`. In a fight the
real ones take over.
