# 16. Sound

Files: `src/sound/`, and `examples/sounds.rs`.

There isn't a single sound file in this game. Every sound is made while you play, out of arithmetic. That
sounds harder than it is.

## A sound is a list of numbers

A speaker is a piece of paper that moves back and forth. A sound is a list that says where the paper should
be, 44,100 times per second. That's all.

```rust
(time * 440.0 * TAU).sin()    // a soft whistle: back and forth 440 times per second
```

How often it goes back and forth in one second is the **pitch**. More is higher. The shape of the movement
is what makes a flute different from a trumpet:

| Shape | Sounds like |
| --- | --- |
| sine, a round wave | a whistle |
| square, up and down with nothing between | an old game console |
| saw, slowly up and then a jump | a trumpet, or a voice |
| random numbers | wind, sand, a spray |

## A sword in two lines

Look into `src/sound/noises.rs`. This is a swing through the air:

```rust
Layer { rise: 0.07, fall: 1.6, ..l(Hiss, 0.0, 0.2, 700.0, 3300.0, 1.0) },
Layer { rise: 0.08, fall: 2.0, ..l(Sine, 0.0, 0.18, 260.0, 520.0, 0.12) },
```

The first line is a hiss. It starts at once, takes 0.2 seconds, and climbs from low to high. The second is a
very soft whistle under it. A hit is the other way round: something low that falls fast. Metal is a few
whistles whose pitches don't fit together.

## Everybody has a voice

Say "aaah", and then "oooh", and feel what your mouth does. Your throat makes the same buzz both times. The
mouth only lets other parts of it through. `speak` in `src/sound/synth.rs` does exactly that: a buzz, and two
filters that move like a mouth.

Which buzz, how high, how hoarse: all of that comes from the monster's name, turned into a number. So the
same monster always sounds the same, and a new one has a voice before anybody has thought about it.

## The kettle whistles first

Many monsters are things, so before they speak you hear what they are: the alarm clock rings, the toaster goes ding, and
the toad croaks. `src/sound/things.rs` is nothing but a list of who sounds like what:

```rust
const THINGS: &[(&str, Noise, f32)] = &[
    ("alarm-clock", Noise::Ring, 1.0),
    ("telephone", Noise::Ring, 0.8),
```

The number is how high it is. That's why a lift, a toaster and a hotel porter can share a single bell: play the same numbers
faster, and everything gets higher and shorter. It's also how the rat, the teddy and the rubber duck share a squeak.

`of(name)` gives back an `Option`. Most monsters aren't in the list, and `None` says so without an empty sound that nobody
would hear.

## Many at once

Two sounds at the same moment are the two numbers added up. `mixer.rs` does that, and more:

- You stand on the left, so your sounds come a bit more from the left.
- It keeps what was played a moment ago and adds a little of it again. That's the echo.
- If everything together gets too loud, it's pressed down softly. Cutting it off would crackle.

## To the speaker

The sound card needs new numbers all the time, and it can't wait for the game to finish drawing. So sound
runs in **threads** of its own, which means at the same time as the rest. The game only drops a note into a
**channel**, a kind of letter box: "play this one, a bit to the left". Then it goes on at once.

On Windows and macOS the library `cpal` talks to the sound card. On Linux it would need a package that most
people don't have, and then the game wouldn't even build. So there the game starts a small program that's on
nearly every desktop (`pacat` or `aplay`) and pours the numbers into it.

The music has a chapter of its own: [Music](17-music.md).

If any of that doesn't work, it's quiet, and the game goes on. `Esc` on the map says what's wrong.

## The stage tells the time

A hit should be heard when it lands, not when the swing starts. Only the stage knows when that is
([chapter 11](11-stage.md)), so it writes down its own sounds, each with the seconds it still has to wait.
The screen hands on the ones that are due:

```rust
self.stage.sing(&mut game.sound);
```

## Try it

- `cargo run --example sounds /tmp/sounds` writes every sound and all music to files you can play.
- In `noises.rs`, make `Hit` twice as long, or let its pitch go up instead of down.
- Right answers in a row climb a ladder of notes, called `LADDER`. Any order of these notes sounds fine.
  Can you find a set where that's not true?

**Check yourself:** why does the game send a note to another thread, and not simply play the sound itself?
(Because the sound card can't wait. If the game is busy for a moment, you'd hear a gap.)
