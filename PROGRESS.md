# Progress

## What was decided, and why

- **The real compiler judges, not a list of answers.** Any code that works, wins. Every error message is a
  real one. It costs about 0.1 seconds per try, measured with Rust 1.97 on a four-core machine.
- **Mistakes the compiler finds cost nothing.** Wrong results cost a little health, never the last bit.
  This is a place to try things. New errors are even worth a shard, because meeting them is learning.
- **Three kinds of fights.** Guards want code about one idea. Scraps are quick, without typing, so that the
  fingers get a rest. Bosses are fought by a program you write. One kind alone gets dull.
- **Each idea is also a move**, and works in a scrap the way it works in Rust.
- **Questions come back.** In a scrap, every third rune sparks: a small piece of code from any floor you've
  done. What you got wrong comes back more often.
- **Results aren't written down in the floor files.** Each monster has an answer that wins, and the game
  compares with that. The numbers are random.
- **No phone version.** The game is about typing real code.
- **Made to be learned from**, so the guide in `docs/`
  explains it from the beginning.

## Round 1: the first playable version (24 December 2026)

- Two floors: variables and functions (6 lessons, 8 monsters, a boss in 2 parts), and ownership (the same).
- Map with fog and light, code fights, scraps with 12 moves, forge, fire, bag, relics, notebook, book of
  errors, saving.
- 60 tests, among them a robot that plays both floors to the end.
- Tried in a real terminal on Linux. Not tried on Windows or macOS, and not by a person who is new to Rust.

## Ideas for later

- Floors: structs and enums, `Option` and `Result`, lists and iterators, traits, lifetimes, smart pointers,
  threads.
- Rooms that are neither lesson nor fight: a stone golem you program to walk to a chest.
- Open your own editor (`$EDITOR`) from a fight.
