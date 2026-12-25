# 17. Music

Files: `src/sound/song.rs` (the composer), `src/sound/band.rs` (the instruments), `src/sound/music.rs` (the one
who keeps it going).

There's no recording in this game, and no tune by anybody else. The program writes the music while you play. You
don't have to be musical to follow how, because each step is a small rule.

## A note is a number

Give every key of a piano a number. One key further is one more. The program calls that number a **key**, and one
line turns it into a pitch:

```rust
440.0 * 2_f32.powf((key - 69) as f32 / 12.0)
```

Key 69 gives 440, the note that orchestras tune to. Key 81, twelve further, gives 880, exactly twice as much.
Two notes like that sound so alike that they carry the same name. Twelve keys are an **octave**.

## Which notes get along

Press any keys you like, and it sounds like an accident. So people leave some out. A **scale** is a list of seven
keys out of twelve that get along:

```rust
const MAJOR: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
const MINOR: [i32; 7] = [0, 2, 3, 5, 7, 8, 10];
```

The first one sounds bright, the second one a bit sad. Look closely: only three numbers are different. Each floor
picks a scale, and that's most of its mood.

Take every other note of a scale, three of them, and play them together. That's a **chord**. The harp plays the
notes of one chord per bar, one after the other.

## Say it again

Now the melody. Notes from the right scale, picked by dice, still don't make a tune. Nobody can hum them. What's
missing is that a tune **repeats itself**. So the composer rolls the dice for two bars only, and then does this:

| Bars | What comes |
| --- | --- |
| 1 and 2 | the idea |
| 3 and 4 | the first half again, and an answer |
| 5 and 6 | the idea again, a bit higher |
| 7 and 8 | the answer, and home: the first note of the scale |

That's in `melody` in `song.rs`. Hum anything that you know by heart, and you'll probably find the same plan.

Two tunes weren't left to dice. The one on the first screen and the one at the fire are written down by hand, as
lists of (when, how long, which note). The first one comes back at the very end of the game, slower and in major. Same
notes on paper, and yet it's a different evening.

## A string is a queue

How do you make a harp? With a trick from 1983 that hardly anybody believes at first. Fill a short list with
random numbers. That's the pluck. Then go through it round and round, and send every number that you pass to the
speaker. On the way, replace it by the average of itself and its neighbour:

```rust
string[at] = (string[at] + string[next]) / 2.0 * 0.996;
```

Averages make everything rounder and a little softer, just as a real string loses its bite and then fades. How
long the list is decides how high it sounds: 100 numbers are passed 441 times per second, which is nearly the note
from above. The method is called **Karplus-Strong**, after the two people who found it. The real line in `band.rs`
is a bit longer, because a harp also has to be in tune.

The flute, the music box and the marimba are waves added up, like the sounds in [chapter 16](16-sound.md).

## The drums wait for your code

While you think, a fight has only a harp and a bass. When your code runs, the drums come in, on the beat, as if
they had been there all along. And they had been. Each bar is written twice: the calm part, and the **lively**
part. Both always play, and only the volume of the second one changes. That number is called `heat`:

```rust
let heat = match self.phase {
    Phase::Playing { .. } => 1.0,
    _ => 0.0,
};
```

At the fire the lively part is somebody who plays the spoons, for the evenings when you cook.

## Music behind a door

When you can hardly stand, the music sounds far away. A door doesn't make music softer, it takes the high notes out of it. And
that's one line per number:

```rust
low += (all - low) * door;
```

`low` follows the music, but it's always a bit late. A slow wave, that's a low note, takes its time, so `low` can keep up. A
fast one is already on its way back before `low` has got anywhere, so what's left of it is almost nothing. `door` says how late
it is. It's called a low-pass filter, and every synthesizer has one.

## Always one bar ahead

Writing a bar takes a few hundredths of a second. The sound card can't wait that long. So a thread of its own
writes the next bar while you still hear the one before, and hands it to the mixer in time.

The composer remembers nothing. `song.bar(17)` always writes the same bar 17. So the music of the map can stop in
the middle when a fight begins, and go on from there afterwards.

Walking from one place to another, the old music gets softer while the new one gets louder. The mixer has two
**decks** for that, like somebody at a party with two record players.

## Who decides what plays

Every screen can say what should be in the air, in one line:

```rust
fn air(&self, _game: &Game) -> Option<Air> {
    Some(Tune::Title.calm())
}
```

Most screens don't say anything. Then the music of the screen below goes on, which is right for a menu or your
bag.

`F5` turns the music off and leaves the swords. `F4` turns everything off.

## Try it

- `cargo run --release --example sounds /tmp/sounds` writes a minute and a half of every piece to a file.
- In `song.rs`, find the style of floor one and swap `MINOR` for `MAJOR`. It's the same tune, on a much better
  day.
- Change `FIRE`, the melody at the fire. The numbers are steps of the scale, so nothing you write can be
  quite wrong.

**Check yourself:** why does a melody roll dice for two bars and not for eight? (Because we like what we
recognise. A tune that never comes back to anything can't be remembered.)
