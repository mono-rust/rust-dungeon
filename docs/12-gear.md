# 12. Gear and skills

Files: `content/gear.toml`, `src/gear.rs`, `src/screens/wardrobe.rs`, `src/screens/forge.rs`.

## Two rules

1. **Gear never makes a fight easier.** No extra damage, no extra health. Otherwise you could skip the
   learning by dressing up.
2. **Everything is won by solving a Rust problem,** and the nicer it is, the harder the problem.

There used to be treasures that broke the first rule, such as a stone that made your blade stronger. They're
gone. The forge followed the same way: there's iron for 32 damage, always, and your code only decides which
swing gets how much.

## A piece of gear is a few lines of text

```toml
[[gear]]
id = "straw-hat"
floor = 1
slot = "head"
name = "Straw hat"
sprite = "hat-straw"
stars = 1
from = "forge"
what = "Keeps the sun off. There's no sun down here, so it's doing very well."
```

`from` says how you get it: `forge` means it has a puzzle of its own, `fight:ID` that you beat somebody, and
`stars` that you got all three stars from every guard of the floor.

Hats, blades and shields are pictures. Coats, scarves and hair only change colours: the clothes in
`sprites.txt` are drawn with the numbers 1 to 9 as colours, and `colors = { 3 = "b8433f" }` says that a 3 is
now red. That's why everything fits everybody, in every pose.

## Skills: new moves for your code

Eight pieces teach your code a function it can call: `parry()`, `peek()`, `dig_in()`, `look()`, `snatch()`,
`foresee()`, `shout()` and `snooze()`.
It's not a gift either. `parry()` sends a blow back, but for that round you don't punch. Whether that's a good idea depends
on the blow, and deciding that is your code's job.

How does it get into your code? Look at `with_skills` in `gear.rs`. It adds a line such as

```rust
mod my_parry { pub use crate::skill::parry; }
use my_parry::*;
```

to the hidden part of the program around your code. If you don't own the blade, the line isn't there, and the
compiler says that it can't find `parry`. The rule of the game is enforced by the compiler itself.

The compiler is almost too helpful there. It sees the rest of the program and suggests
"`use crate::skill::parry;`", which would give you the move for nothing. So `diagnostics.rs` leaves out advice
that points behind the scenes.

`look()` is the first one that gives back a type of its own, an enum called `Blow`: either `Real(n)`, or
`Feint`. So you need what floor 3 teaches to use it at all. `snatch()` gives back an
`Option`, and there you need floor 4. And `foresee()` gives back a `Vec` with all the blows that are still to come,
for somebody who has been to floor 5.

And `shout()` makes your enemy cover its ears: nobody hits anybody for a round, and your next punch
counts double. But only the first time. After that it has bread in its ears, or everybody could be beaten by
shouting every other round. Only the Mime falls for it every time.

`snooze()` puts a blow off by one round, and then it comes together with the next one. That sounds like a bad idea,
and mostly it is. But the Revolving Door only gets hurt by blows that are bigger than any of its own.

By now there are more moves than fit next to your code in a small window. So only four are explained there: those
that the task speaks of, and the newest. The rest is only named, and the wardrobe knows what each of them does.

Why the little module with the star? If you write a function called `parry` yourself, both would have the same
name, and Rust would complain. Things that came in through a star step aside for your own.

The function itself only leaves a note: "used: parry". The fight, `ring::bout` in `harness.rs`, reads that note
after your `turn` and does the rest.

Tests make sure that none of the skills wins a fight by itself, and that no rhythm does either, such as one thing in
every odd round and another one in every even one.
