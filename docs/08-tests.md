# 8. Tests

```
cargo test
```

There are three groups.

**Small tests** sit at the bottom of each file in `src/`. They check one thing each: does undo bring the
letter back, can every dungeon be finished, does an endless loop get stopped.

**`tests/content.rs` checks what the game teaches.** A lesson with a mistake is worse than no lesson. So
nothing in the floor files is taken on trust. Every example is compiled and run, and must print what the
text says. Every "Rust refuses it" must be refused, with the error the file names. Every monster must lose
to its own answer and win against its own starting code.

For the reference pages there's a trick. `rustup component add rust-docs` puts the official documentation
on your disk, and then the test looks up every page and every heading that a lesson points to.

**`tests/play.rs` plays the game.** A robot starts the game, presses keys, reads the bottom line of the
screen to see where it is, reads all lessons, types the answers into the editor, and goes all the way down.
No window opens: the game draws into a `Buffer` in memory, and the robot reads the letters from there. It
plays once in the smallest window and once in a big one. A second robot checks in the smallest window that
no text is cut off. It plays every lesson three times, because the words after a guess depend on what you
guessed.

**Check yourself:** the robot finishes the game. Does that mean it's fun? (No. It means that it can be
finished. For the rest, a person has to play.)
