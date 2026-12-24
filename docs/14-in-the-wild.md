# 14. In the wild

A lesson shows an idea with rats and coats. Here you see the same ideas at work, in the code of this game. After
each floor, have a look at its part. Open the file next to it, because what's around the lines matters too.

A test checks that the lines on this page are really in the files. So they can't be out of date.

## Floor 1: names and functions

**`as`.** The dice machine counts with `usize`, because that's what places in a list are counted with. The game
wants an `i32`. One line, and both ways: there and back.

`src/rng.rs`

```rust
low + self.below((high - low + 1).max(1) as usize) as i32
```

**`mut`, on purpose.** The dice have a state that changes with every throw. Look at how few things in this program are
`mut`, and that each of them has a reason.

`src/rng.rs`

```rust
self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
```

`wrapping_add` is the answer to Overspill: here a sum that's too big should start again at the front.

## Floor 2: who owns it

**Lending.** The editor gets to change itself, and only gets to look at the text.

`src/editor.rs`

```rust
pub fn set_text(&mut self, text: &str) {
```

**Taking something out of a place that must not stay empty.** The move Take steals a monster's plan. But the plan is a
part of the monster, and you can't pull a part out and leave a hole. So something else goes in at the same moment.

`src/scrap.rs`

```rust
let plan = std::mem::replace(&mut self.foes[foe].plan, Plan::Rest);
```

You'll see `std::mem::replace` and its little sister `std::mem::take` in every bigger Rust program.

## Floor 3: shapes

**An enum for everything that can come out.** Your code went to the compiler. What came back? One of these three, and
nothing else.

`src/judge/mod.rs`

```rust
pub enum Verdict {
```

Follow it to `src/screens/duel.rs`, where a `match` has an arm for each of them. When a new kind of happening
came into the scraps, Rust refused to build the game until the screen knew what to do with it.

**`if let`, when only one kind matters.** You take a step on the map. Is there something? If not, there's nothing to do.

`src/screens/map.rs`

```rust
if let Some(i) = dungeon.thing_at(to) {
```

## Floor 4: maybe

**The way out first.** Without a place for the save file, saving is over before it starts.

`src/game.rs`

```rust
let Some(path) = &self.path else { return };
```

**A plan B.** If a monster has no picture, the game doesn't fall over. It shows a blob.

`src/game.rs`

```rust
self.sprites.get(name).unwrap_or(&self.sprites["blob"])
```

**Bad news with your own words, passed on.** You hand in a file that isn't there. The computer says "No such file or
directory (os error 2)". `map_err` swaps that note for a better one, and `?` sends it up to the screen, which shows it.

`src/submit.rs`

```rust
let info = std::fs::metadata(&start).map_err(|_| format!("There's nothing at `{}`.", start.display()))?;
```

**`while let`.** The part that colours your code goes through it letter by letter, for as long as there are any.

`src/tokens.rs`

```rust
while let Some(c) = at(i) {
```

**Check yourself:** search the whole of `src/` for `unwrap()`. For each one, ask how sure it is. Do you find one you'd
rather replace?
