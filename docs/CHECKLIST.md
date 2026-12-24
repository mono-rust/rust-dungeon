# The rules for lessons

Every new lesson, and every round of improvements, is checked against this list. The first part is the main
design rules.

## The main rules

- [ ] **The idea comes before the monster.** First show it, with an example, then throw a monster at it.
- [ ] **Nothing reads like documentation.** Show an example, the way you'd explain it to somebody who has
      never seen it.
- [ ] **One explanation and one example isn't enough.** Run into the problem, guess, watch it play out, see
      it again somewhere else.
- [ ] **Not every lesson has the same shape.** The same five beats each time get dull too.
- [ ] **Three layers.** The short lesson, then "Read more" with a deeper explanation in plain words, then
      "Reference" with the page of the official documentation. You can go on after the first.
- [ ] **Everything can be traced back** to the official documentation. Every idea has its reference.
- [ ] **Not boring.** What you learn becomes a new way to fight, not only another puzzle.
- [ ] **Ideas come back** on later floors, so they stick.
- [ ] **Fights are watched, not read.** You and the monster are both on the screen, and you see every swing,
      block and hit. Words are one small line, which says what your code was asked and what it gave.
- [ ] **A new monster means a new problem.** Not just new looks: it brings its own piece of Rust, and that's how
      you beat it.
- [ ] **Three problems for each monster**, all of them about the same idea, and each of them really something else to
      do. A new one comes when you've beaten it or fainted, and never while you're still busy with one. Quitting
      halfway loses nothing.
- [ ] **No lazy answer beats a boss** or anybody in the ring: not the same number every time, and not one that only
      looks at half of what's going on. The list of lazy answers is in `tests/content.rs`.
- [ ] **Every task and every hint can be read to the end** in every window size, also at 120 by 30. There's a test.
- [ ] **The words are easy, and say exactly what a thing does.** The seven rules for that are below.
- [ ] **A function that you can't guess is named in the task**, not only in a hint.
- [ ] **You can fight everybody again**, and the game says so.
- [ ] **What isn't self-explanatory is explained in the game**, in `content/guide.toml`: easy to find, short, and with
      an example where it helps. A new feature brings its own entry.
- [ ] **Monsters look friendly.** Round, with a goofy face, and in the same style as the others. Nothing that
      looks like a pole or a post, and nothing that's disturbing to look at.
- [ ] **Gear is for the looks, and it's earned.** No extra damage, no extra health. All of it comes from
      solving a Rust problem. Some of it teaches your code a new move, and that takes a puzzle too.
- [ ] **A rank, but no levels.** A title grows with the ideas you've proven. It's only for show: it changes nothing in
      a fight, because what wins fights is the Rust you know.
- [ ] **The time you've played** adds up from one evening to the next, and it's easy to find.
- [ ] **The place for code is easy to find:** type it, try it on a scratch pad, or hand in a file or a folder.
      The game never watches files.
- [ ] **For a PC with a keyboard.** No phone version, and no tapping in place of typing.

## Seven rules for words

They come from somebody who read every line of the first five floors and found 159 that were hard to understand.

1. A task says plainly what goes in, what to give back, and what's wrong with the code that's there.
2. A picture word (a pen, a window, a note, a machine) comes with its Rust word at least once: "on loan, but you may
   change it (`&mut`)".
3. Riddles and jokes belong in the first and the last words of a fight. Never in a task, a hint, a button or an error.
4. One thing has one name everywhere: the compiler, your code, a move, stronger, a borrow, to fix, energy.
5. A button says what it does: "Quit", "Continue", "close".
6. Numbers and rules in a text match the code: who acts, how much, when, and what it costs.
7. The words stand in their usual order: "there's a stone in every room".

## How we check it

- [ ] It starts with something you can picture: a sword, a jug, a dark room.
- [ ] One idea at a time. If "and" joins two ideas, it's two lessons.
- [ ] Every new word is explained in the same breath, in plain words.
- [ ] There's a guess that most people get wrong. That's the one they'll remember.
- [ ] At least one example comes from a game server or something else that's real.
- [ ] If something moves in the story, it moves in the picture too.
- [ ] Every floor hands out its own titles.
- [ ] A floor looks like a place of its own, on the map and behind the fights.
- [ ] The wrong answer is never made fun of.
- [ ] The guard needs this idea, and nothing that hasn't been shown yet.
- [ ] A person who already knows the idea is through it in two minutes.
- [ ] Read aloud, it sounds like a person talking.
- [ ] `cargo test` agrees with every claim.
