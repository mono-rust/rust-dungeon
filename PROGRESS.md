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

### Fights (24 December 2026)

- Monsters aren't flat any more: light from above, a dark line around them, and eyes that blink and look at you.
  All of it is worked out from the picture, so nobody has to draw it for a new one.
- Five ways to attack instead of one: leap, charge, roll, stomp and spit. Four habits while they wait.
- Two torches with real flames, a flash that lights the room when something hits, smoke when somebody falls, and
  shards that fly to you after a scrap.
- You turn red when you're hit and monsters turn white, so it's clear who it was.
- **Decided:** a monster still needs only one picture.

### The map (24 December 2026)

- You walk through a picture now, not through letters: slabs, boards and tiles, walls with fronts, pillars,
  torches, and light from your lantern that fades in and out. It fits every window from 80 by 24, and in a big
  one you see the monsters as they are in a fight.
- Each kind of floor has its own ground and walls: columns with banners, shelves full of books, coats on hooks,
  kitchen tiles. A new kind of wall needs a few lines in `ground` and `wall`, and the compiler asks for them.
- Go close to something and it shows its name.
- Lint flies along behind you, on the map too.
- `z` shows the whole floor with the signs from before, and there's a small overview at the side.
- **Decided:** the rules of the map haven't changed at all. `src/dungeon.rs` is the same as before.

### The first screen, and the way from one to the next (24 December 2026)

- On the first screen monsters chase you through the hall of your floor, and then you chase them back. It's always
  others, but only ones from floors you've been to.
- A circle closes around you when a fight starts. The old floor flies up past you when you go down.
- Every floor shows its own wall when you arrive.
- **Decided:** none of this ever makes you wait. The keys go to the new screen from the first moment.

### Golem rooms and the fire (24 December 2026)

- The golem's room is a picture now. The lamp in its chest shines where it looks, so "left" and "right" are easy to
  follow, it leaves footprints, and you hear it walk. While it runs, the room gets the whole width of the window.
- At the fire you sit there yourself. You fall asleep when you rest, and hold your blade into it when you hone a move.
- **Decided:** in the smallest window a big golem room keeps its signs while you write, because two dots per tile
  are too few for a picture.

### Music and evenings at the fire (24 December 2026)

The aim: quiet background music, relaxing music where you rest, and more animations and resting.

- The game writes its own music while you play: a scale, a chord for each bar, and a melody that comes back to
  its idea. Harp, guitar, flute, music box, marimba, bass and drums are sums too. Each floor has its own
  melody, and a new floor gets one by itself.
- In a fight the drums wait until your code runs.
- `F5` turns off the music alone. It has its own volume in the menu on the map.
- Six ways to spend an evening at the fire: soup, a nap, the flute, a mushroom on your sword, a drink with
  somebody you've beaten, and shadows on the wall. Each comes once before any comes back.
- **Decided:** an evening is only to look at. It gives your health back as resting always did, and nothing more. If
  you aren't tired, it's free, and `Enter` ends it at any moment.
- **Decided:** the melodies for the first screen and the fire are written by hand, because you hear them most.
- Measured, and compared with the notes it should be. Not heard on a real speaker.

### Floor six is a theatre (24 December 2026)

- In a fight a big light follows whoever does something. When you win, they clap and throw flowers.
- On the map there are little lamps along the edge of the stage, and every big monster has a spot of its own.
- Its music is the kind that every old theatre has played: four chords, round and round.
- **Decided:** all of it hangs on one question, `scenery.is_stage()`. Another floor with curtains gets it for nothing.

### Lessons at the stone (24 December 2026)

- Lessons were the plainest screens. Now you stand in front of the glowing stone while it explains.
- It flares up when you guess right, and you jump. When you're wrong, you scratch your head and it flickers. It costs
  nothing, so nobody is scolded.
- On the last page the light goes over into your blade, and the monster that guards the next door looks up.
- **Decided:** the words come first. Where fewer than nine rows are free, the stone isn't drawn. A test reads every
  page of every lesson in three windows, and no word may be missing.

### Golem rooms with room, and clearer words (24 December 2026)

- While you write, a golem room gets as much of the window as your code can do without. You have to count its tiles.
- Notes on the floor are written in real letters, so nobody has to guess what a few dots mean.
- Buttons say what they do: New game, Continue, Quit. Starting again says that everything goes.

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

## Round 8: floor five, the Long Kitchen (24 December 2026)

- Six lessons: `Vec`, `HashMap`, closures, `iter` with `map`, `filter` and `collect`, why a belt that nobody asks
  doesn't move, and what can stand at its end. Fourteen monsters, a golem that wants the whole plan in writing, and a
  soup that has been on the stove for too long.
- The Soup sends bubbles, and you see them drift: green while there's time, red when they're about to burst.
- Six new moves in a scrap, an onion with layers, dough that rises when you leave it alone, and a kettle.
- Eleven more things to wear, a sixth move for your code (`foresee()`), and an egg timer in the ring.
- **What was dull:** every floor looked the same. Now each has its own colours on the map and its own wall behind the
  fights: stones, columns, shelves full of files, hooks with lost coats, and tiles with a belt that never stops.
- **What was dull, too:** pictures in lessons stood still, even if they told of something that moves. Now they can be
  little films. Floor five has them, and the sword on floor two flies from hand to hand.
- Found by playing it:
  - A question with a long example crashed the smallest window. It's shorter now, and such a thing can't crash any more.
  - Long results in the list of calls were cut off without a sign. Now you see that there's more.
  - Six moves didn't fit next to your code, so the newest one was hidden, and that's the one you need.
  - In the wardrobe the names of moves were cut off.
- **Decided:** dumplings aren't brown.
- 106 tests.

## Round 9: a rank, and the time you've played (24 December 2026)

Both were asked for.

- After every third idea they call you something new, from "Somebody Who Fell In" to "Chef of the Long Belt". Lint
  tells you, and paper falls from the ceiling.
- **Decided:** no character levels. More health and more damage for free would win fights in place of the Rust you
  know. A rank is a title and nothing else.
- **Decided:** reading a stone isn't enough for a rank. You have to beat the monster that stands for the idea.
- The time you've played is on the title, behind `Esc` on the map, and in the notebook. It stops when nobody has
  pressed a key for ten minutes.
- The notebook has a new part, "You", with your ranks and everything else that can be counted.
- Found by playing it: the falling paper crashed the game, and one line in the notebook was cut off.
- Older adventures go on. Their clock starts at zero.
- 111 tests.

## Round 10: another problem each time, and a guide in the game (24 December 2026)

All of this was asked for.

- Every monster on floor one knows three problems now, 32 new ones in all. It gives you the next one when you've beaten
  it, or when you faint after you've tried it.
- **Decided:** walking away doesn't change the problem, and neither does quitting. Somebody who wants to read the stone
  once more, or go to bed, shouldn't lose what they've written.
- What you type is saved a moment after you stop, so closing the window costs nothing either.
- You can fight everybody again from the notebook, not only the guards. There's no second treasure for it. The window
  after a win says so.
- A guide inside the game with 21 short pages: `?` on the map, or "How it works" on the first screen. It has the signs
  of the map in it too, which used to be a window of their own.
- The boss of floor one has three ways to drop its guard now, so an old answer doesn't beat it.
- The tests check every problem of every monster, and they aren't slower for it: the moves of four runs go into one
  program.
- 120 tests.
- Floors two to five followed the same day, with 32 new ones each. The golem has new rooms: holes to jump over, carpets,
  and notes with numbers on them. The Soup gets things to fish out, and a second spoon.

## Round 11: what a careful check turned up (24 December 2026)

Somebody else solved every puzzle and read every lesson, and wrote down 24 things. All of them were real, and all of
them are mended:

- **Two bosses and one in the ring lost to lazy answers.** The Maybe fell to "hit it when it yawns, or else duck", and
  the Semicolossus to the number 4. They hit harder now, and there's a test that tries lazy answers on everybody.
- **A save file that can't be read was lost.** Now it's put aside, and the first screen says where it is.
- **A right answer from your own file was refused** by monsters that only allow a few changed lines, because the `main`
  in it counted too. And in a folder with many answers, the rules looked at all the files. Now only at those that belong
  to the answer.
- Hints stay open when you walk away. Before, you could read all of them, come back, and still get the star for none.
- The scratch pad shows a mistake in your answer on the right line.
- The Hound never had to walk up, the Appraiser counted wrong, and in one exercise you could press Ctrl+R without having
  done anything. The rest is words: things that were used before they were explained, or numbers that weren't quite right.
- 128 tests.

## Round 12: the same careful eyes, twice more (24 December 2026)

- **In a window 116 to 149 letters wide, the end of long tasks was cut off**, and 120 by 30 is what Windows opens. Tests
  only looked at 80 by 24. The panels grow now with what they have to say, and a test reads every task and every hint in
  eight sizes.
- **Bosses are tried with every fixed number now**, and with answers that are right except for one thing. That found four
  more that could be fooled. Their patterns come from small simulations: only the real answer is left standing.
- A monster doesn't bring code along any more that belongs to another one of its problems.
- **Decided:** what you can't guess, such as `rev()` or `insert`, is named in the task and not only in a hint.
- Lazy answers are tried on golems too, where a room could be too kind: the one who can read has notes to run past now.

## Round 13: floor six, the Old Theatre, and plainer words (24 December 2026)

- Six lessons: traits, what a trait does for you by itself, code for any type (generics), what that type has to know,
  a list of different things (`Box<dyn ...>`), and an iterator of your own. A trait is a part in a play here: whoever
  has learned it can go on stage. Sixteen new fights with thirteen new monsters, and three small ones for scraps.
- **The boss is played with a trait:** you write `impl Fighter for Me`, and what comes out of the coat is a `&dyn Foe`.
- A sixth kind of wall, with curtains and a light that wanders about. Six new moves, four things to forge, a move for
  your code called `shout()`, and somebody in the ring who copies you.
- **Every text was read by somebody who only looked at the words**, and 159 lines were hard to understand, or said
  something else than what happens. They're plainer now. The rules for new ones are in `docs/CHECKLIST.md`.
- Found by playing it:
  - When a monster brings a lot of code along, a small window only showed the start of it. `Ctrl+G` shows all of it now.
  - In one guess the wrong answer was marked as the right one. A test looks at all of them now.
  - A file to start with had calls in it that aren't Rust, only words that describe them.
  - The list at the fire didn't show that it goes on, and long names ran into the text.
- **Decided:** a task says what to do, and only the story around it may be a riddle.
- Two more problems for each of them followed the same evening. The boss sings one time, and you answer with an
  `Iterator` of your own. The other time its relatives look out of the coat, and you have to pick the right head.
- The music and the evenings at the fire came in from the other branch. An older save still loads: it starts at the first
  evening.
- **The Soup refused a right answer** when two bubbles burst in the same round and you took the other one first. Every
  right order wins now, and a test tries four of them. A lucky order of blows let two in the ring be beaten without
  looking, so those are other ones now, and a `shout()` surprises everybody only once.
- A file to start with has the game's own code at its end if you need it, so your editor doesn't show false errors.
- From the other branch: somebody stands at the glowing stone during a lesson, the theatre has a spotlight, applause and
  a tune, and the golem rooms are bigger.
- **A file that your editor had tidied up was refused**, in 84 problems, although the answer was right. The game looked
  for its own code letter by letter. Now it compares what the code means. See chapter 13 of the notes.
- The sergeant, Hush and the Egg Timer could be beaten by doing one thing in odd rounds and another in even ones. They
  have three different orders of blows now, and a test tries 64 such rhythms on everybody in the ring.
- 201 tests.

## Polish: every boss makes an entrance (24 December 2026)

- The first time you meet a boss, it comes in: Semicolossus stomps, the Mineotaur charges out of the dark, the Structopus
  and the Soup come up through the floor, the Maybe falls from above, and somebody pulls a curtain for Three in a Coat.
  Then its name comes down in big letters. Any key skips it, and next time you go straight to the fight.
- **Horns aren't eyes any more.** The game finds the eyes in a drawing by itself, and it took the white horns of the
  Mineotaur for two of them, so they blinked. So did a nose and some popcorn. Pupils have to be dark now, and what's
  right in the middle is a nose.

## Round 14: floor seven, The Last Night Hotel (24 December 2026)

- Six lessons on lifetimes: whose key is this (`'a`), the shorter one decides, not everybody needs the same tag, when
  you can leave the tags out, a borrow in a struct, and `'static`. A borrow is a key here, and no key may last longer
  than its room. The word "lifetime" and the word "tag" are both there from the first lesson on.
- Thirteen new monsters, and three small ones for scraps: a bar of soap that every second hit slides off, a towel that
  makes every hit softer, and a bird that has a train to catch.
- **The boss reads out the whole night before it starts,** as one long text, and your code cuts one word after the other
  from the front of it without copying anything. That's what lifetimes are good for, and you can see it.
- Six new moves, four things to forge, `snooze()` for your code, and a revolving door in the ring.
- Found by playing it:
  - Three hats covered the eyes of whoever wore them, two of them since floor six. A test looks at every hat now.
  - The last line of a lesson, with what the program prints, was missing in a small window. A test looks for it.
- **Decided:** silver tray and feather duster only work if the borrow comes from the right one of two. Whoever puts the
  same tag everywhere gets stopped by the monster's code, and the task says why.
- Two more problems for each of them followed: a letter for the golem with `g`, `r` and `l` in it, a paper that the boss
  holds upside down, and a thick book in which you have to find the right room.
- Found by the checker (rows 59 to 68 of its list):
  - Sergeant Clamp and Hush had 4 health too many. With the lowest throws of the dice, the right answer didn't win. A test
    tries every right answer with the lowest and the highest numbers now.
  - In your own file you may put `#[derive(Debug)]` in front of the game's struct, and your `main` may be full of mistakes.
  - A mistake inside `format!` or `vec!` points at your line, and not at the inside of Rust.
  - Semicolossus, the first boss, was a riddle about tactics: the Rust in it was the same `if` three times (row 69). The task
    says the plan now, and each of its problems needs something else from floor one: `%` with an `if` that gives back a value,
    a loop that adds up, and a decimal number that becomes a whole one. In one of the Hound's problems you write a method (71).
- 214 tests, with what came in from the other branch.

## Polish: made, found, and dragged home (24 December 2026)

- **You see where new things come from.** In the forge you hit the glowing piece three times, it goes into the barrel, and it
  comes out in its own colours. Paper hats too. What you win is in a chest that can't wait to be opened.
- **When you faint, you see the night.** Lint drags you by the collar, over a stone and past somebody who sleeps, and then
  falls asleep itself. Any key skips all of these.
- **Everybody can blink now.** The game finds eyes by itself, but 42 of 111 monsters glow under a hood, or have no white
  in their eyes, and just stared. `content/eyes.txt` says where to look for these.

## Polish: friends (24 December 2026)

- **When you leave a floor for the first time, everybody has come to the stairs.** They hop when you walk past, each says
  goodbye in its own voice, and Lint looks back once. Under it stands what you've done on this floor, and the boss has the
  last word.
- **The notebook has pictures.** Under "Fights" you see who it was, and it says hello when you stop at it. Under "You"
  there's a photo of you with the monsters you've beaten, and it gets fuller all the time. It needs a window of about 30 rows.

## Polish: company (24 December 2026)

- **The monster has something to do while you write.** It peeks at your code, looks at the ceiling, yawns after 22 seconds
  and falls asleep after 30. The next key wakes it up. When your code doesn't compile, it giggles. You write in the air
  with your blade, and each key leaves a bit of light there.
- **You see how you come to a new floor.** On the first one you fall, and land on something soft that says sorry. After that you walk
  in, and Lint's light shows what's there. At the last sentence, a pair of eyes looks at you out of the dark.
- Seven monsters blinked with the wrong part of their face, such as their teeth.

## Polish: the hotel at night (25 December 2026)

- **Loud fights wake people up.** On floor seven, doors open behind you, and somebody in a nightcap asks for quiet. When you win, it's the whole corridor.
- **The Concierge makes an entrance:** Lint lands on his bell, three times, and he comes up from behind his desk.
- **The hotel has a tune of its own,** for a guitar and a vibraphone. That's a new instrument.
- **Every floor has its own lamps:** torches, candles, green office lamps, a storm lantern, lamps with white shades, a stage light, and cloth shades in the hotel.
- **Over 60 monsters sound like what they are,** before they say a word: ringing, squeaking, barking, bubbling.

## Polish: every Rust word has a picture (25 December 2026)

- **In a scrap, you see what a word means:** `let` nails it down, `mut` comes with an eraser, `clone` puts a second you next to you. All 42
  moves have a picture of their own, and the word stands next to it. When a move sparks, it's twice as big.
- **In your bag you can watch each move** before you take it along. You try it on a knight made of straw.

## Polish: small life on the map (25 December 2026)

- **Somebody lives there:** mice in the cellar, pigeons in the palace, loose sheets and a bookworm in the archive, a wind-up
  mouse among the lost things, tomatoes and a snail in the kitchen, a rabbit and a dove on the stage, and slippers and a cat
  in the hotel. They run, fly, roll or walk, and the cat only looks at you.
- **The walls move a little:** plates ride along in the kitchen, banners sway, drops run down in the cellar, and the hotel has
  doors with a light below them and shoes in front.
- **You hear the place:** a drop, a cough, a creak, from the left or the right. And the boss, who snores louder the closer you get.

## Polish: rewards that feel like rewards (25 December 2026)

- **Stars land one by one** after a fight with code, each with a higher note, and your new move for scraps shows its picture.
- **A new rank is a small ceremony:** the monsters you've beaten come to watch, Lint carries in a medal, and everybody jumps.
- **Every rank has a medal of its own,** made by code, and it hangs in your notebook under "You".
- **Every idea in the notebook has its picture,** the same one that flies through the scraps.

## Polish: everybody gives up in their own way (25 December 2026)

- **Eight endings instead of one:** a slime melts, a fridge falls over backwards, popcorn pops, the bathrobe whizzes away like a
  balloon, a star spins until it bursts, letters fold themselves and sail off, and Nope waves a white flag and leaves.
- Each has its own sounds, and a monster that nobody has thought about yet gets one from its name.

## Round 15: floor eight, The Big Storeroom, and a folder for everything you have (25 December 2026)

- Six lessons on smart pointers: `Box` (a ticket for something in the store room), types in types and functions that call
  themselves, `Drop` (the last one turns off the light), `Rc` (one umbrella, three owners), `RefCell` (the rule is checked at
  the counter, and only when you stand there), and both of them together (one jar, many hands).
- Fourteen new monsters. The boss is a dragon that nobody has picked up in forty years. The stove in its belly has two owners,
  the dragon and you: an `Rc<RefCell<Stove>>` that both of you turn while the fight goes on.
- Six new moves, three small monsters (a party popper that goes off at every third hit, two mittens on one string, and a shell
  that hits back as hard as you hit it), three things to forge and six to win.
- **A player folder.** One folder in your home folder that you copy as a backup and put back
  later. Before, the save was in a hidden place, and if the file broke, you started from zero. Now the game takes the newest
  backup by itself, a broken part costs only that part, and what a newer version wrote is kept. Chapter 18 tells it all.
- **Decided:** the folder is called `Rust Dungeon` and it's the same on all systems. Programs normally hide such things. But
  nobody makes a backup of something they can't find.
- **Decided:** "Start again from nothing" doesn't delete anything any more. It puts what you had into the backups.
- Saves from the days with two, four, six and seven floors are in `tests/saves`, written by the game as it was back then. A test opens
  all four and compares every field.
- Found by the checkers: rows 72 to 74 (three problems that a wrong or lazy answer could win) and 209 to 218 (words).

## Polish: the storeroom (25 December 2026)

- **The dragon breathes fire.** Duck, and it goes over your head. Turn the stove down first, and only a little cloud comes out.
- **Things fall off the shelves** when a fight gets loud: boots, hats, a ball that bounces, a rubber duck. They stay there.
- **Its own light and music:** bare bulbs on wires, and a slow waltz for a harp and a cello, which is a new instrument.
- On the map, left gloves walk about on their fingers, and some boxes get up and leave when you come too close.
- Floors nine and ten already have a tune each, waiting for them.

## Round 16: floor nine, The Thread Mill (25 December 2026)

- Six lessons on threads: `spawn` and `join` (somebody looks after the tea while you mend the socks), many threads and one sum,
  `move` and `scope` (the errand mouse takes the list along), channels (a pipe through the wall), `Mutex` (one pair of
  scissors on one hook), and `Arc<Mutex<..>>` (a basket for the night shift).
- Fourteen new monsters, all made of wool, buttons and brass. The boss is two padlocks with one body, and each of them has the key to the
  other one. In that fight, two real threads want the same two locks. Whoever takes them in the wrong order really stands there and waits.
- **How do you test threads without luck?** The threads in the puzzles wait until all of them are there, or until 60 milliseconds have
  passed. So "all at the same time" is something that the game can see, and not something that it guesses from a clock.
- A thread that falls over now says why. Before, you only heard `Any { .. }` from the `unwrap` behind its `join`. And what a program
  says with `eprintln!` shows up on your scratch pad.
- Six new moves, three small monsters (a pincushion, a ball of yarn that unwinds, and a button that hangs by eight threads), three things to
  forge and six to win.
- **A copy that you put back while the game is open** stays where it is (row 75 of the checks). On the first screen, the game opens it at once.
  In the middle of a game, the running adventure moves over to the backups.
- Found by the checkers, on floor eight: the Echo Shell never echoed (76), two windows made hundreds of backups (77), two problems that a wrong
  answer could win (78, 79), two problems that were one and the same (80), and two moves that didn't say when they work (81).

## Polish: the moments between (25 December 2026)

- **Your code flies into your blade.** While the compiler reads it, its letters leave the editor one by one, in their own
  colours. The blade glows for the whole fight. If there's a mistake, all of it falls on the floor and lies there.
- **It gets serious.** With less than a third of your health you hear your heart, the edges go red, and the music sounds as if it
  came from behind a door. Whoever is almost beaten sweats, you and them.
- **Every place has its own air:** drops in the cellar, dust in the light, paper in the archive, a lost balloon, steam, gold
  paper on the stage, sleep in the hotel, and feathers in the storeroom.

## Polish: bugs in jars (25 December 2026)

- **The fighters are bigger while you write**, as far as the window allows: twice as big from about 160 columns on. The place under
  them that used to be black shows more of the room.
- **Every compiler error has a bug of its own.** It crawls out of code that doesn't compile. Lint puts a new one in a jar, and they
  all live on a shelf in your notebook, under Errors.
- **The diary has drawings:** a monster from that floor, in pencil, on a page that was torn out.
- One line about the bugs in the in-game guide.
- **The mill:** loud fights shake spools off their rails, and they roll away with a thread behind them. There's fluff in the air, and
  its monsters shut their eyes when they blink and give up in their own ways.

## Round 17: floor ten, The Night Station, and the end (25 December 2026)

- Six lessons on async: a ticket isn't a journey (`async`), sit down and let the others work (`.await`), two pots and one cook (`both`), ten minutes and
  then I walk (`within`, and what happens to a future that's dropped), are you ready yet (`poll`, `Pending`, the bell), and one person at a
  desk (you write the loop that runs a future).
- **Decided:** the game brings its own small runtime, `content/station.rs`, with a clock that jumps. So nobody waits, and the answer is the same on
  every computer. [The guide](docs/19-station.md) goes through it step by step.
- Fourteen new monsters. The boss is The Delay, a snail that thinks it's a train. You wait for two trains full of pillows at the same time, but for neither of
  them longer than ten minutes.
- Six new moves, and three small monsters that all have to do with time: a signal (red, green), somebody asleep, and an hourglass that turns over.
- **There's an end now.** Below floor ten there are no stairs, but platform 9. Wren, who wrote the diary, wakes up on a bench, the
  night train comes in, and everybody you've beaten stands there and waves. After that, the dungeon stays open.
- A file for your own editor brings the station along if it needs it. The test that compiles all of them found that.
- Found by the checkers, on floor nine: an exercise that led you into the very mistake it warns of (83, 238), puzzles that could be won
  without a thread (86), checks that let a mistake through (85, 87), and what Lint says when two threads wait for each other (84).

## Polish: the night train (25 December 2026)

- **The boss of floor ten arrives on rails:** you hear it before you see it, its lamp comes first, then sparks, brakes and steam.
  It puffs while you fight, a bit less after every blow. When it's beaten it whistles and leaves. Late, of course.
- **The end has a tune of its own:** the melody of the first screen, slower, and in major.
- **When the Delay is beaten for good, it stays:** pillows rain down, it sinks into them, and it snores.
- **Trains rush past behind your fights,** with people asleep behind the windows. The first one is announced, in a voice that nobody
  understands. The wind lifts old tickets, and the pigeons on the platform fly up and come back later. They do that when you hit
  hard, too. On the map you see the lit windows go by behind the wall.
- **The night train at the end** comes with light, steam and brakes, and everybody you've beaten fits on the platform in a small
  window too.
- Behind the arches there's a moon, and a signal. The letters on the Departure Board turn over, the bags on the Carousel go
  round, and whoever is asleep snores.
- Everybody at the station sounds like what they are, blinks, and gives up in their own way.
- Fixed: the picture of a new move in the window after a win was cut into pieces, and the stars now wait until whoever lost has
  left.

## Round 18: floor ten once more, with no hurry (25 December 2026)

- Every fight of floor ten was played again in the smallest window. Names of calls and results are shorter, so none of them is cut off there.
- **What a tall monster is up to stands on a dark plate now** (`on_a_plate` in `src/screens/scrap.rs`). The hourglass reached up into its own
  words, and nobody could read them.
- **The compiler speaks first.** A monster that wants to see a certain word (`need`) only says so when your answer would win without
  it. Before, it gave the word away before you had seen the error (92).
- Lint knows what it means when everybody waits and nobody rings (94). The Cold Bell counts how often it was asked (93), and nobody
  beats the Sleepyhead without waiting (97).
- On floor nine, threads get half a second to meet each other instead of 60 ms. On a very busy computer, a right answer had lost once.
  A wrong one isn't much slower: after the first thread has waited in vain, the others don't wait any more.

## Round 19: three problems for everybody (25 December 2026)

The ones that were still missing are in now.

- **Every monster in the dungeon knows three problems now.** Floors eight, nine and ten got 32 new ones each (`content/again_8.toml` to
  `again_10.toml`), always about the same idea as the first one. There are 526 problems in all, with the forge and the ring.
- Many of the new ones are mistakes that people really make: a lock that's held while you wait for somebody who needs it, a future
  that nobody waits for, a `tx` left over so that the pipe never closes, a line behind an `.await` that never happens.
- Whoever knows JavaScript meets the biggest difference with the Twin Porters: a future does nothing until somebody asks it.
- `cargo run --example turns 9` lists what the second and third problems of a floor print, and how long that is. If a call and its result
  are longer than about 27 letters together, the smallest window cuts them off in the list.
- `cargo run --example cross 8 9 10` tries the answer to each problem on the other two of the same monster. On these floors, none of them wins.
  On older floors, an answer to a later problem of the Flincher, the Golden Goose and the Golem Who Can Read also wins the first one.
- Shortcuts that won at first don't any more. The game notes itself what the Thimble's hook looked like when your code asked, the Zipper
  wants to see the pipe closed, and the Unused Ticket shows how long you've really slept (102, 103, 107).
- The station master stops when the bell rings all the time, because then the clock never moves on, and Lint explains it (104).
- The three bosses have new fights for it, and `tests/content.rs` has lazy answers for each of them. None of those wins.

## Round 20: is every puzzle really about Rust? (25 December 2026)

One more look at floors one to six: a puzzle there should be hard because of Rust, not because of how a game works.
Of the 312 problems, 307 were fine. Five weren't, and they've changed.

- **The Short-Sighted Hound, first problem:** it was about finding your way on a map. Now it's about what `self` is: `run` has `&self`, wants to
  change the hound, and needs `&mut self` (108).
- **Its third problem** is about the third kind of `self`, the one without `&`. `knot` makes one leash out of two, and both old ones are used
  up. The fight wants a `fn(Leash, Leash) -> Leash`, so borrowing one and copying its colour doesn't win (109).
- **The Golem in the Maze** says its plan in the task now, and the work is to write it as a `match` with `_`, with the arms in the right order.
  The maze has a dead end where the wrong order loses (110), and the golem gives up after 40 moves, so an answer that never looks ahead
  doesn't make it (114).
- **The Obedient Golem around the block** calls a function that nobody has written yet, and you write it (111).
- **The Soup, second half,** says what to do in the task, so what's left is `filter`, `min` and `position` (112).
  The bubbles come in another order, so whoever doesn't look for the smallest `wait` loses (113).

## The plan

| Floor | About | Where it stands |
| --- | --- | --- |
| 8 | Smart pointers: `Box`, `Drop`, `Rc`, `RefCell` | done, round 15 |
| 9 | Threads: `spawn`, `move`, channels, `Mutex`, `Arc` | done, round 16 |
| 10 | Async: `async fn`, `.await`, futures, and what runs them | done, round 17 |

Async starts from zero, like every floor. The game has only the standard library, so it brings a small runtime of its own, and
"Read more" says what a big one such as Tokio does on top of that.

## Paused on 25 December 2026, not finished

The game can be played from the first floor to its end. It's a pause, and there's more to come. Whoever goes on finds it like this:

- **All ten floors are in**, with their graphics, sounds and an ending. Every monster has three problems. Nothing is half done, and
  everything from `polish` is in `build`.
- **Nobody has tried yet:** the game on Windows and on macOS, the sounds on real speakers, and a whole evening with somebody who's new to Rust.

What the Rust Book has that the game doesn't (chapter numbers of the 2024 edition):

| Chapters | About | A thought for the dungeon |
| --- | --- | --- |
| 18 | Trait objects, and object orientation in Rust | floor six has `dyn` already, but not what you can build with it |
| 19 | All the places for patterns: guards, `@`, `..`, nested ones | floor three has the easy half |
| 20 | Advanced: `unsafe`, more about traits and types, macros | an attic with signs that say "do not touch" |
| 21 | A small web server | a last project, one room for each part of it |
| 7, 11, 14 | Modules, tests, Cargo | the game has said little about these so far. They fit into "Your file" better than into a fight |

## Ideas for later

- More little films for the lessons on the first four floors.
