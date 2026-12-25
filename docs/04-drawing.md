# 4. Drawing

A terminal is a sheet of squared paper. Every square, called a **cell**, holds one letter, a colour for the
letter and a colour behind it. Nothing else. All you see in this game is made of that.

## The buffer

The library Ratatui gives us a sheet in memory, the `Buffer`. We draw on it, and Ratatui compares it with
the last one and sends only the cells that changed to the terminal. That's why nothing flickers.

```rust
buf[(10, 3)].set_symbol("@").set_fg(paint::GOLD);
```

Column 10, row 3, and both start at 0 in the top left corner.

## Pixel monsters

A cell is about twice as high as it is wide. And there's a letter that fills exactly the upper half of a
cell: `▀`. Give it one colour in front and another one behind, and one cell shows two square pixels.

```
front colour: the upper pixel    ▀
back colour:  the lower pixel
```

That's all of `src/pixels.rs`. The pictures themselves are in `content/sprites.txt`, one letter per
pixel, and you can change them with any text editor:

```
blob half
....eeee
...eeeee
..eeewwe
```

`e` is green and `w` is white. `half` means that the game mirrors the picture, so you only draw the left
side.

## Alive with very little

- **Breathing:** every sprite moves up and down by one pixel, on a sine wave.
- **Being hit:** all pixels are mixed with white, and the white fades away again.
- **Falling apart:** each pixel gets a number that looks random but is always the same for that pixel.
  Pixels with a low number go first.
- **Blinking:** the game looks for a dark spot with white around it, and that's an eye (`src/shade.rs`). For a moment
  it gets the colour of the skin above it. Eyes that can't be found like that are listed in `content/eyes.txt`.

None of it needs a second picture.

## From one screen to the next

When you walk into a monster, a circle closes around you, and it opens again on the fight. When you go down the
stairs, the old floor flies up past you. That's `src/veil.rs`, and no screen knows about it.

A screen only draws itself, always complete. In `main.rs` that happens first, and then the veil lies on top:

```rust
pile.draw(game, buf);
pile.cover(buf);
```

`cover` remembers the last picture. While one screen turns into another, it has both, the old one and the new
one, and decides for each cell how bright it is. For the circle that's one line: how far is this cell from the place
where you're looking?

There are two good things about doing it apart. A new screen gets it without a single line. And the tests draw
without the veil, so they always see the real screen.

You never have to wait for it. Your keys already go to the new screen while the circle is still closing.

## The chase on the first screen

`src/parade.rs` has no list of who is where. It asks the clock. Everybody runs at the same speed, so the place is the
time times the speed, minus how far back in the line somebody is:

```rust
let along = gone - place * GAP - 12.0;
```

Nothing to remember means that nothing can go wrong. You can also ask for any moment, for example what it
looks like after 100 seconds, without playing the 100 seconds before it. The tests do that.

Look closely at who runs along: only monsters from floors that you've been to. The others are a surprise.

## A film in a function

When you rest at a fire, you cook, or sleep, or somebody sits down with you. `src/campfire.rs` has six of these
evenings. Each one is a function that gets the seconds since it began, and draws that one moment:

![Soup, a flute, shadows on the wall, and a nap](images/fire.png)

```rust
fn soup(scene: &mut Scene, t: f32)
```

A cartoon needs many drawings between "the pot is up here" and "the pot hangs down there". Here it's one line. You say where it
starts, where it ends, and how long that takes:

```rust
let hangs = ground - 7.0 - (1.0 - smooth((t / 0.5).min(1.0))) * 10.0;
```

Read it from the inside. `t / 0.5` goes from 0 to 1 in half a second, and `min` stops it there. `smooth` lets it
start and stop softly. At the beginning ten dots are missing, and at the end none. Nearly everything that moves in
this game is made of that one trick.

Things that go on and on, like stirring, take a wave instead: `(t * speed).sin()` goes up and down for ever.

You, Lint, an arm, a blade, a shadow: `src/scene.rs` knows how to draw those. So a new film only says where they
are.

Which evening you get works like a pack of cards. The six are shuffled, you take the top one, and only when
the pack is empty is it shuffled again. With a dice, you'd get the same one twice in a row all the time, and it
would feel broken, although it's perfectly random.

## The stone listens

Under a lesson you stand in front of the glowing stone (`src/stoneside.rs`). When you guess, it reacts. For that, the
lesson tells it what's going on, and nothing else:

```rust
pub enum Act {
    Reading,
    Wondering,
    Right(f32),    // the number: how many seconds ago
    Wrong(f32),
    // ...and four more
}
```

An `enum` is a list of everything that can be the case, so nothing gets forgotten. If somebody adds a new act, the
compiler points at every place that has to draw it.

How does it know whether there's room? The lesson draws the page twice. The first time on a sheet that nobody ever
sees, with every word already on it. Then it looks which row was the last one with something in it. If nine or
more rows are left, the stone gets them. In a small window it stays away, because the words matter more.

## A boss comes in

The first time you walk up to a boss, it gets an entrance (`src/entrance.rs`): one stomps in, one charges out of the
dark, one comes up through the floor. It's a film like the ones at the fire, so nothing new is needed for the
picture. What's new is the sound.

A film that's a function has no "now", only a time you ask it about. A noise has to start once, though, and not sixty times a
second. So the entrance has a list of what is heard and when, and the screen compares two times:

```rust
let before = self.t;
self.t += dt;
for (at, play) in noises {
    if (before..self.t).contains(&at) {
        game.sound.play(play);
    }
}
```

`before..self.t` is the short piece of time since the last picture. Each moment lies in exactly one such
piece, so each noise starts exactly once, however fast or slow your computer draws.

The name is made of big dots. Each letter is five short lines of text in the code, like the monsters are:

```rust
('A', [" ## ", "#  #", "####", "#  #", "#  #"]),
```

A new boss needs no work: which of the entrances it gets is worked out from its name.

## Hot iron, chests, and a long night

Three more films work the same way. What you make in the forge comes from the anvil, what you win comes out of a chest
(both in `src/finds.rs`), and when you faint, Lint drags you back to where the floor starts (`src/dragged.rs`).

![A straw hat on the anvil, in the air, in the barrel, and finished](images/anvil.png)

The forge is a good example of doing much with one drawing. There's only one picture of each hat. While it's hot,
two numbers change it:

```rust
let blows = BLOWS.iter().filter(|b| t >= **b).count() as f32;
let (flat, hot) = (0.3 + blows * 0.233, 1.0 - blows * 0.3);
```

`filter` keeps the blows that have already happened, and `count` counts them. So there's no variable that has to be
kept up to date: the time alone says how often you've hit it. `flat` squeezes the picture, and `hot` mixes the
colour of glowing iron into it. After three blows, the hat has its full height.

A coat has no picture of its own, because it only changes the colours of what you wear. So there's one coat, one cape
and one wig in `content/finds.txt`, and they get painted in the new colours.

## A photo with everybody on it

`src/friends.rs` draws the monsters when nobody's fighting: each of them in your notebook, all of them around you on the
page about you, and in a row at the stairs when you leave a floor for the first time.

![Everybody of floor four says goodbye](images/goodbye.png)

How do you put a group in front of a camera, if you don't know who comes? The way a photographer does it:

```rust
let (big, small): (Vec<&str>, Vec<&str>) = all.iter().partition(|n| size(n).0 > 17 || size(n).1 > 17);
```

`partition` makes two lists out of one: everybody for whom the question is true, and the rest. The big ones go to the
back. Then `zip` puts places and monsters together in pairs, like a zipper, and stops when one of the two lists is
empty. So there's no need to count: in a small window there are fewer places, and then fewer monsters are in the picture.

```rust
for (x, name) in spots(9.0, 16.0).zip(back.drain(..)) {
```

The back row is drawn first, a bit higher up and a bit darker. That's all it takes to look further away.

## Pictures that nobody drew

Every compiler error has a bug of its own. `E0382` always looks the same, and there's no picture of it anywhere:

![Thirty bugs](images/bugs.png)

`src/bugs.rs` makes them. First it turns the code into a number, and the number into five choices:

```rust
[own(1) % BODIES.len(), own(2) % 6, main, (main + 2 + own(4) % 5) % COLORS.len(), own(5) % 3]
```

That's a body, a pattern, two colours and the length of the feelers. The body is a list of eight numbers, how wide it is in
each row. Because the same row is drawn to the left and to the right, it's always the same on both sides, and that's most
of what makes something look alive. The `%` keeps each choice inside its list, however big the number is.

The drawings in the diary are the opposite: there is a picture, but not that one.

![Two pages of the diary](images/diary.png)

`src/sketch.rs` takes the picture of a monster and asks for every dot how a pencil would do it. The edge becomes a line, dark
places are filled in, and in between there are thin strokes, which are nothing more than this:

```rust
if (x + y).rem_euclid(3) == 0 { 0.34 } else { 0.06 }
```

## Somebody who waits for you

You spend most of your time in this game writing code, and the monster stands next to it. `src/company.rs` is about what
it does in the meantime. It peeks at your code, yawns after a while, falls asleep, and jumps up when you press a key.

![It waits, it yawns, it sleeps, and then you press a key](images/waiting.png)

All of that comes from very little: how long ago your last key was. That's one number, `still`. It grows a bit with every
picture, and each key sets it back to 0.

```rust
pub fn asleep(&self) -> Option<f32> {
    (self.still > SLEEPS).then_some(self.still - SLEEPS)
}
```

`then_some` makes a `Some` if the condition is true, and a `None` if it isn't. So this one line answers two questions: does it
sleep, and for how long? Whoever draws the letters over its head needs both.

There's no `is_asleep = true` anywhere. A variable like that can be forgotten, and then a monster sleeps for ever. A
number that's always up to date can't.

## Eyes in the dark

When you come to a new floor (`src/arrival.rs`), somebody looks at you out of the dark at the end. It's the boss, painted
in one single colour, which is nearly the colour of the wall. Only the eyes keep their own:

```rust
let shadow = |_: Rgb| (24, 18, 32);
scene.canvas.sprite(sprite, dark, &shadow);
```

`sprite` asks this closure for the colour of each pixel. This one doesn't care which colour comes in, that's what the `_`
says, and always gives back the same.

## Somebody behind every door

On floor seven you fight in a hotel, at night. If it gets loud, a door opens, and somebody in a nightcap would like you
to be quiet (`src/guests.rs`).

![A win wakes the whole corridor](images/guests.png)

Behind it there's a list. Each entry is a door that's open right now, and `t` says for how many seconds.

```rust
struct Door { number: i32, t: f32, who: usize }
```

Whoever wakes up is pushed onto the list with a `t` below zero. That's somebody who still has to find their slippers. Each
picture adds a bit to every `t`, and then this line takes out all those who have gone back to bed:

```rust
self.doors.retain(|d| d.t < SHUTS);
```

`retain` walks through a `Vec`, asks your closure about each entry, and only keeps those where the answer is `true`.
You never have to say "delete number 3", and that's good, because numbers change as soon as something in front of them is
gone. The sparks, the dust and the words over people's heads all end that way.

The lamps are different on every floor, too. `src/lamps.rs` has one `match` over the kinds of walls, with an arm for
each lamp, and `_ =>` for torches. So whoever builds a new kind of wall doesn't have to think about lamps at all.

## Text with colours

Texts in the floor files carry small marks: `` `code` ``, «gold», ‹faded›, ⟦red⟧ and ⟨green⟩.
`src/paint.rs` turns them into coloured pieces, and `wrap` breaks long lines between words.

Not every terminal knows all 16 million colours. If yours doesn't say that it does, `fewer_colors` picks
the nearest one of 256.

**Check yourself:** why can a cell show two pixels, but not three? (It only has two colours: one in front
and one behind.)
