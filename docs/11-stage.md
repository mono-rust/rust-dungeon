# 11. Fights you watch

Files: `src/stage.rs`, `src/trace.rs`, the lower half of `src/pixels.rs`.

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

## Pixels on a canvas

A letter on the screen can show two pixels, see chapter 4. With things flying over other things it gets
messy to do that letter by letter. So a fight is first painted on a `Canvas`, a plain list of colours, from
the back to the front: wall, monster, you, sparks. Then the finished picture goes to the screen at once.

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

## Try it

- In `stage.rs`, make `freeze` zero in `land_hero_blow`, and watch how soft the hits get.
- Give the hero a slower swing: change `LANDS` and `OVER`.
- Draw another sword in `content/sprites.txt`. The grip is on the left.
