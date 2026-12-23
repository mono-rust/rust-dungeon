# 1. The big picture

A film is a row of still pictures. So is a game, except that it draws each picture just before you see
it, and in between it looks at what you pressed. That goes round and round, about 30 times a second. It's
called the **game loop**.

You find it in `src/main.rs`, in the function `play`. Without the details it looks like this:

```rust
while pile.is_running() {
    // 1. Which keys were pressed since the last picture?
    pile.key(key, game);
    // 2. Let time pass: 0.033 seconds.
    pile.tick(game, dt);
    // 3. Draw what it looks like now.
    pile.draw(game, buf);
}
```

If you know web servers, the difference is this: a server sleeps until a request comes in. A game never
waits for you. The torch flickers and the monster breathes while you think.

## What is `dt`?

`dt` is short for "delta time": how many seconds have passed since the last picture. Everything that moves
is multiplied by it.

```rust
self.flash -= dt * 5.0;
```

A white flash fades by 5 per second. On a slow PC there are fewer pictures and each `dt` is bigger, so
the flash still takes just as long. Without `dt`, the whole game would run faster on a faster PC.

**Check yourself:** a door opens with `self.open += 0.1` in every tick. What goes wrong on a PC that
draws twice as many pictures? (It opens twice as fast.)

## A pile of screens

The map, a lesson and a fight have nothing in common, except that each of them takes keys, lets time pass
and draws itself. In Rust you write down such a promise as a **trait** (`src/screens/mod.rs`):

```rust
pub trait Screen {
    fn key(&mut self, key: KeyEvent, game: &mut Game) -> Go;
    fn tick(&mut self, game: &mut Game, dt: f32) -> Go;
    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect);
}
```

The game keeps a pile of screens, like a pile of paper. Only the top one gets your keys. When you walk
into a monster, the map answers with `Go::Open(fight)`, and the fight lands on top. When you win, the
fight answers `Go::Close`, and there is the map again, exactly as you left it.

## One place for everything that's shared

What all screens need (the floors, your health, the random numbers) lives in one struct, `Game`, in
`src/game.rs`. It isn't a global variable. Each screen gets it handed in as `&mut Game`: "here's the pen,
and you're the only one who has it right now". The second floor of the dungeon is about exactly that.

The part of `Game` that must survive when you close the window is a struct of its own, `Save`. It's
written to a file as JSON after everything that matters. First to a new file, and then that one is renamed
over the old one. If the power goes out halfway, you still have the old file and not half a new one.
