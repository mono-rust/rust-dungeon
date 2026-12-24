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
   - Your `main`, because the judge has one too. Yours is called `ma1n` in there. It's as long as before, so
     no error message points to the wrong place.
   - Lines such as `#![allow(dead_code)]`, which may only stand at the very top of a program. They turn into
     spaces.
   - Code that the monster brings along, if your file has it too. It turns into empty lines.
5. **Judge it,** exactly like code you typed. Errors come with your own line numbers, and with the name of the
   file if it's another one.

## The starting file

If there's nothing at your path yet, `Ctrl+S` puts a file there with the task, the starting code, and a
`main` to play with. It opens the file with `create_new`, which fails if somebody else made a file there in
the meantime. So it can't ever write over something of yours.
