# Your rank and your time

Files: `src/rank.rs`, `src/rewards.rs`, `src/screens/promotion.rs`

Two things in the game are only there to look at. Neither of them makes you stronger, and no fight ever asks for them.

## A title that grows

You start as "Somebody Who Fell In". After every third idea they call you something new. The monsters you've beaten come to
watch, and Lint brings you a medal that's heavier than Lint.

![A new title, a medal, and everybody who came to watch](images/rank.png)

What counts is an idea you've **proven**: you beat the monster that stood for it. Reading the stone alone isn't enough.
Otherwise you could collect titles by pressing Enter.

The rank isn't in your save file, and that's on purpose. The file already says which ideas you've proven, so the rank
can be worked out from that:

```rust
let (known, _) = self.ideas();
self.ranks().iter().filter(|(needed, _)| *needed <= known).count()
```

If the file held both, they could disagree one day, for example when a new version of the game has more floors. One
truth and a bit of arithmetic is safer than two truths. (You know this from databases: don't store what you can
compute, unless computing it is slow.)

One small number is saved, `rank_seen`. It says which ranks you've been told about, so that Lint doesn't tell you
twice.

## Medals that nobody has drawn

There's no picture of a medal in the game. `medal` in `src/rewards.rs` makes each one from the rank's number: the floor
gives the metal and the colour of the ribbon, and there's one dot on it for the floor's first rank, two for the second, and so
on. `disc` then says what colour each dot of the round part has. If somebody builds floor eight tomorrow, its medals are
already there. A test makes sure that no two look the same.

The stars after a fight are in the same file. They could simply be there. Instead they land one after the other, and each one
sounds a bit higher than the one before. It costs one second, and it feels like getting something. A star you didn't get stays
dark, so you see that there's more to have.

## A clock that knows when you've left

The main loop already measures how much time has passed since the last picture. `Pile::count_time` hands that on, and
it's added to `played`. Three rules make it honest:

- On the title it doesn't count. You haven't started yet.
- If no key is pressed for ten minutes, it stops. Ten is long on purpose: you may be writing your answer in your own
  editor, and that's playing too. It's still short enough for a game that stays open overnight.
- A gap of more than five seconds between two pictures means that the laptop was asleep, so it doesn't count.

The time is saved whenever the game saves anything, and once a minute on top of that. So if somebody closes the window
the hard way, a minute is lost at most.

You see it on the title, when you press `Esc` on the map, and in the notebook under "You", next to everything else
that can be counted.

## Old adventures still work

Your save file from last week has neither `played` nor `rank_seen` in it. That's fine, because of one line above the
struct `Save` in `src/game.rs`:

```rust
#[serde(default)]
```

It means: if something is missing in the file, take what `Save::default()` has there. So the clock of an old adventure
starts at zero, and the first thing that happens on the map is that Lint tells you your rank. There's a test that takes
both fields out of a file and loads it.

## Try it

Give floor 1 a third title in `content/floor_1.toml`. You don't have to change any code. When do you get it now?
