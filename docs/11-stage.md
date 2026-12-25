# 11. Fights you watch

Files: `src/stage.rs`, `src/moves.rs`, `src/endings.rs`, `src/casting.rs`, `src/draught.rs`, `src/shade.rs`, `src/dust.rs`,
`src/trace.rs`, the lower half of `src/pixels.rs`.

A fight used to be a list of sentences: "Your punch lands. -30". That's boring to read, so now you see it.
You stand on the left, the monster on the right, and both of you move.

## First the result, then the show

Your code has already run before anybody moves. The judge gives back a list of events, such as "asked
`turn(3, 9)`, got 0", "the monster loses 30", "you lose 9". The screen takes them off the list one by one
and tells the stage what to play:

```rust
self.stage.attack(0, How::Spin, blow)   // gives back 0.5: wait half a second
```

So the stage can't change who wins. If you press a key, time just runs faster.

## How a swing is made

There is no picture of a swing. There are four pictures of a body (standing, stepping, low, on the ground),
two heads, and a sword that lies on its side. Everything else is arithmetic, done again for every frame:

- `t` counts the seconds since the swing started.
- Until 0.2 seconds you run, so your place is somewhere between home and the monster.
- Between 0.2 and 0.32 seconds the sword turns from an angle behind your head to one in front of you.
  `Canvas::turned` draws a picture at any angle.
- At 0.3 seconds it lands: the monster flashes white, sparks fly, and time stands still for a blink. You
  don't notice that blink, but without it a hit feels like nothing.
- After that you run home.

Because the sword is a picture of its own, you can hold something else and every swing still works.

## One picture, many moves

A monster has one picture, and no more. All it does is that picture, stretched, leaned over, turned and
carried through the air. `src/moves.rs` says how, as a **pose** for every moment:

```rust
Pose { way: going * going, lift: (going * PI).sin() * 5.0, tall: 1.12, wide: 0.94, lean: -0.25, ..still }
```

`way` goes from 0 (home) to 1 (in front of you). `going * going` starts slowly and ends fast, and that's what
makes a jump look like a jump. There are five ways to attack: leap, charge, roll, stomp and spit. Which two a
monster has, and whether it hops or sways while it waits, follows from its name.

The dragon on floor eight has a sixth one, and it needs no picture at all:

![The dragon breathes fire, and you duck](images/dragon.png)

There are 150 flames, and nobody remembers where they are. Each one has a number, and `draw_breath` in `src/stage.rs` works out
from it when it was born, how long it lives and how far to the side it goes. From that and the time follows where it is right
now, and which colour it has: white at first, then yellow, orange, red, and in the end it's smoke.

## Nobody dies down here

![Some of the ways to give up](images/endings.png)

A slime melts, a fridge falls over, a star spins until it bursts, and Nope waves a white flag and leaves. `src/endings.rs` has
eight such endings, and a ninth for those on rails. Each is a `match` arm that turns a moment, from 0 to 1, into a `Pose`, just like the attacks above. This is
all there is to a balloon that somebody let go of:

```rust
Ending::Flies => {
    let up = t * t;
    let round = t * PI * 5.0;
    ..
}
```

`t * t` starts slowly and gets faster, and `round` lets it go left and right on the way. `ending(name)` says who does
what. If a new monster isn't in the list, its name decides, so it has an ending before anybody has thought about one.

## Light and eyes

The pictures in `content/sprites.txt` have flat colours. When the game starts, `src/shade.rs` looks at the
shape of each one. A pixel with nothing above it is the top of something, so it gets lighter. One with
nothing below it gets darker. A line of dark around the whole thing keeps it apart from the wall.

It also looks for eyes: a small dark spot with white around it, not too far down (down there it's teeth). Then
the pupil can move one pixel to the side, and a blink is painting the white over in the colour of the skin
above it. So a new monster blinks and looks at you, and whoever drew it did nothing for it.

Smoke, stars and flying shards are in `src/dust.rs`. Each is a place, a speed and an age.

## Pixels on a canvas

A letter on the screen can show two pixels, see chapter 4. With things flying over other things it gets
messy to do that letter by letter. So a fight is first painted on a `Canvas`, a plain list of colours, from
the back to the front: wall, monster, you, sparks. Then the finished picture goes to the screen at once.

## As big as your window allows

While you write, the fighters stand next to your code. In a big window they're two or three times as big, but never at the
cost of your code. `stage_width` in `src/screens/duel.rs` tries the sizes one after the other, the biggest first:

```rust
[4, 3, 2].iter().map(|size| Stage::needs(sprite, *size)).find(|(w, h)| *w <= most && *h <= high)
```

`most` is what's left when the longest line of code has its place. If nothing fits, `find` gives back `None`, and they stay
small.

## Your code flies into your blade

![Letters on their way into a sword](images/casting.png)

Compiling takes a second or so, and nobody can say how long exactly. A bar that fills up would have to guess, so there is none.
Instead you see your own code leave the editor, letter by letter, in its own colours. `src/casting.rs` never asks how much is
left. It only asks how long it has been, and from that follows which letters are in the air:

```rust
let first = ((stop - FLIES).max(0.0) / GAP) as usize;   // the oldest one that's still flying
let last = (stop / GAP) as usize;                       // the newest one
let (char, color) = self.letters[n % self.letters.len()];
```

Every `GAP` seconds one letter starts, and it flies for `FLIES` seconds. The `%` is what makes it endless: after the last letter
comes the first one again, however slow your computer is.

If your code compiles, the blade keeps its light until you've won. If it doesn't, all of it falls out and lies on the floor,
and the bug of that error crawls out and up the wall. If you've never met it, Lint puts it in a jar. How the bugs are made is in
chapter 4.

## Air

`src/draught.rs` puts something in the air of every place: a drop that falls from the ceiling, a sheet of paper, steam, a
feather, a lost balloon. Nothing is remembered there either. `specks(wall, wide, high, clock)` gives back all dots for one
moment, and the same moment always looks the same. That makes it easy to test, and it can't slow down over time.

When you have less than a third of your health, `danger()` goes up from 0 to 1. Everything else hangs on that one number: the
red edges, your heartbeat, how fast you breathe, and the music, which sounds as if it came from behind a door.

## Trains that don't stop here

![A train rushes past, and later somebody sinks into pillows](images/station.png)

On floor ten a train rushes past behind you, the pigeons fly up, and old tickets turn over in the wind. All of it is in
`src/station.rs`, and all of it hangs on one number: `t`, the seconds since the nose of the train came into the picture. Below
zero it's still on its way.

```rust
let passes = |at: f32| (before..now).contains(&at);
if passes(-HEARD) { /* first you hear it */ }
if passes(0.0) { /* and now it's there */ }
```

Nobody keeps a train in memory. Instead, each column of the picture asks how far behind the nose it is:

```rust
let on = self.on(x as f32, wide);                       // below zero: it isn't here yet
let (car, part) = ((on / CAR) as i32, on % CAR);        // which car, and which part of it
```

From `part` follows whether that column is a window, a gap or red paint, and `car` decides who's asleep behind the glass. The
train is 236 dots long, and one that's ten times as long would cost nothing.

You may be sitting there for a while, thinking about your code. So each train waits longer than the one before, and only the first
one is announced.

## Your code lights up

While you fight, the line of your code that runs is lit. How does the game know?

It makes a copy of your code and puts a tiny call in front of every statement:

```rust
if round % 3 == 0 {
    crate::dungeon::here(3); 0
} else {
    crate::dungeon::here(5); incoming
}
```

`here` writes the number of the line into a list, and the list comes back with the events. The calls go on
the same line as your code, so line numbers stay right.

`trace.rs` finds the statements by looking at brackets and a few words such as `if` and `match`. It doesn't
understand all of Rust, and it doesn't have to: if the copy doesn't compile, the game quietly uses your own
code, and the fight goes on without the lights. The errors you see are always about your own code.

## A monster with two faces

A battle can say that the monster looks different from now on:

```rust
looks(if lid.is_none() { "maybe-shut" } else { "maybe" });
```

That's only another name from `content/sprites.txt`. The treasure chest shuts its lid that way, and the
Structopus closes its eyes when it takes a nap.

## Bubbles

The Soup doesn't jump at you. It sends bubbles, and you should see at a glance which of them is about to burst. So a
battle can say what's in the air:

```rust
bubbles(air.iter().copied());   // (its number, how big it is, how many rounds it lasts)
```

The stage compares that list with the one before. A new number is a new bubble, and it comes out of the pot. A
number that's gone has burst, so there's a splash where it was. All the others drift to their new place. The battle
never says "move" or "pop". It only says how things are, and the stage works out what must have happened. If you
know React: it's the same idea, and the number is the `key`.

## The golem's room

![The golem finds its way](images/golem.png)

A golem doesn't fight, it walks. So there's no stage, but a room from above, in `src/golem.rs`. The puzzle sends the
whole room as text after every step, exactly as it's written in the floor file:

```
#####
#.>*#
#####
```

It works like the bubbles: `step` compares the new text with the last one and works out what has happened. Is the
golem on another tile? Then it glides there, leaves a footprint, and you hear a step. Does it look somewhere else?
Then you hear it turn. Is the star gone? Then it has found it.

To follow "left" and "right" you have to see where it looks. That's what the lamp in its chest is for. A dot is in the
light if the way to it goes almost the same way as the golem looks. In numbers that's one multiplication for each
direction, and it's called the *dot product*:

```rust
let ahead = (dx * looks.0 as f32 + dy * looks.1 as f32) / far.max(0.01);
```

1 is straight ahead, 0 is to the side, and less than 0 is behind it.

## Try it

- In `stage.rs`, make `freeze` zero in `land_hero_blow`, and watch how soft the hits get.
- Give the hero a slower swing: change `LANDS` and `OVER`.
- In `moves.rs`, let a stomp go three times as high, or let the soup roll.
- Draw another sword in `content/sprites.txt`. The grip is on the left.
