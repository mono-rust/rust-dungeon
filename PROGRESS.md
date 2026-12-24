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

## Looks and sound

Done next to the work on new floors: better graphics, and sound effects.

### Sound (24 December 2026)

- About fifty sounds, and a voice for each monster made from its name. A new monster has one by itself.
- Right answers in a row climb a ladder of notes. A compiler error is a match that goes out, not a buzzer,
  because it costs nothing.
- `F4` mutes everywhere, also while you write code. The volume is kept in its own file, so a new adventure
  doesn't get loud again.
- **Decided:** no sound files. Everything is made from sums in `src/sound/`, so there's nothing to download
  and nobody else's work in it.
- **Decided:** on Linux the sound goes to a program that's there already, because the library would need a
  package before the game could even be built.
- Recorded and measured on Linux with a sound card that isn't real. Not heard on a real speaker, and not
  tried on Windows or macOS, where it only has been compiled.

## Round 1: the first playable version (24 December 2026)

- Two floors: variables and functions (6 lessons, 8 monsters, a boss in 2 parts), and ownership (the same).
- Map with fog and light, code fights, scraps with 12 moves, forge, fire, bag, relics, notebook, book of
  errors, saving.
- 60 tests, among them a robot that plays both floors to the end.
- Tried in a real terminal on Linux. Not tried on Windows or macOS, and not by a person who is new to Rust.

## Round 2: more than fights (24 December 2026)

- Golem rooms: you write the steps, the golem walks them. One per floor.
- A diary, page by page, from somebody who was here before you.
- A hole in the first room, straight to the boss, for people who know the floor already. Winning there gives
  everything the floor has to give, so nobody has to sit through what they know.
- The first scrap explains itself.

## Round 3: fights you watch (24 December 2026)

The aim: a fight should be more than a line of text that says "swings for 5 damage".

- You and the monster stand on a stage and move: run, swing, stab, throw, block, get hit, fall, cheer.
- The words of a fight are down to one line. After a lost fight, `Ctrl+O` still shows all of them.
- Your code stays on the screen while it fights, and the line that runs is lit.
- You pick who falls in, her or him.

## Round 4: your own files, gear and skills (24 December 2026)

- Three tabs in every fight: your answer, a scratch pad that knows your answer, and your own file or folder.
- 22 pieces of gear that show on you, and a wardrobe (`i`). Eight have a puzzle at the forge, the others come
  from treasure keepers, golems, bosses, the ring, or from getting every star on a floor.
- Three skills your code can call once you've made the piece they come with: `parry()`, `peek()`, `dig_in()`.
- The ring: four opponents that ask for those skills.
- **Decided:** gear never makes a fight easier. So the old treasures with extra damage, guard and health are
  gone, and the blade always has iron for 32 damage, no matter how far you've come.

## Round 5: strays (24 December 2026)

The aim: new monsters also mean new problems to solve.

- Ten monsters that walk around, five on each floor. Each has a problem that no lesson has shown: adding too
  late, dividing too early, a label that hides another one, use after move, and so on.
- Two new kinds of fight for them: "change only one line", and "make the compiler refuse this, with exactly
  this error".
- Every stray of a floor beaten: something new for Lint to wear.
- Played by hand: Carbon forbade the very code it started with, so you couldn't try it and see what's wrong.
  Now you can. In the smallest window the last keys at the bottom were cut off. Now they fit, and the test
  robot looks at that line all the time.
- A save from an older version gets the strays too.
- One of them, a fence post, looked like a pole and not like a monster. So it was swapped, and now a
  goofy snail called Almost has that problem.
- 89 tests.

## Round 6: floor three, the Office of Shapes (24 December 2026)

- Six lessons: `struct`, `impl`, `enum`, `match`, taking things out of an enum, and `if let`. Fourteen monsters, a
  golem in a maze that asks you before every step, and an eight-armed boss who tells you its next move, so that
  your code has to remember something.
- Six new moves in a scrap, and two monsters that make them useful. Four more pieces at the forge, one of them
  with a new move for your code, `look()`, and somebody in the ring who bluffs.
- Found by playing it:
  - New moves never got used, because the bag was full and only a small line said so. Now a new one goes in by
    itself.
  - The compiler gave moves away for free, by suggesting where to import them from. That advice is left out now.
  - Long lines in a fight, some calls and some moves were cut off at the edge. Now they fit, and tests look at
    all three.
  - "0 of 0 lines changed" says "move whole lines, change none" now.
  - You couldn't see a shield before you made it, because it was on your back.
  - The hound's face was hard to read, so it's drawn from the front now.
- **Decided:** monsters are round and friendly, and nothing looks like a pole. It's on the checklist.
- 98 tests. Not tried yet: Windows, macOS, and a person who hasn't seen the code.

## Round 7: floor four, the Lost and Found (24 December 2026)

- Six lessons: `Option`, `unwrap` and `unwrap_or`, `let else`, `Result`, `?`, and an enum of your own for errors.
  Fourteen monsters, all of them things that somebody lost, a golem that follows notes, and a treasure chest that
  isn't sure what's in it.
- Six new moves in a scrap. Two of them reach into the next turn: Leave takes your energy along, and Pass on lets a
  hit land later. The Surprise Egg is empty half of the time, and the Puffer panics when it's nearly beaten.
- Eleven more things to wear, a fifth move for your code (`snatch()`), and a seal in the ring that throws teapots.
- Monsters can change their picture during a fight: the chest shuts its lid, the Structopus closes its eyes.
- A crash in a lesson is shown as what it is, in red, and not as something that got printed.
- New in the guide: "In the wild", where the game's own code uses what the floors teach. A test checks that the
  lines on that page are still in the files.
- 101 tests.

## Ideas for later

- Floors: lists, iterators and closures, traits, lifetimes, smart pointers,
  threads.
