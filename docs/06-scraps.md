# 6. Scraps

A scrap is a quick fight with choices and no typing. There are two files with that name, and that's on
purpose:

- `src/scrap.rs` holds the **rules**. It has never heard of a screen.
- `src/screens/scrap.rs` holds the **show**: numbers that float up, monsters that lunge.

When you make a move, the rules answer with a list of what happened:

```rust
vec![
    Happening::HitFoe { foe: 0, damage: 9, blocked: 0 },
    Happening::FoeDied { foe: 0 },
    Happening::Won,
]
```

The show then plays that list, one after the other. If you've worked with events on a server, it's the same
idea: one side decides what is true, and the other side tells the story.

## Moves that work like Rust

Each lesson becomes a move, and the move does in the fight what the idea does in code.

| Rust | Move | In the fight |
| --- | --- | --- |
| `let` | Pin | its plan is in ink: next turn it does the same again |
| `mut` | Rewrite | halves its number |
| `as` | Pour | your guard becomes damage: same number, other type |
| `fn` | Pack | two moves become one call |
| `if` | Fork | guards if it hits, and hits if it doesn't |
| `for` | Whirl | hits again and again, harder each time |
| move | Take | its plan is yours, and it has none any more |
| `&` | Borrow | you use its plan too, and it keeps it |
| `&mut` | Claim | only one may act, the others wait |
| `clone` | Copy | your last move once more, but copies cost |
| `{ }` | Drop | when the turn ends, your guard falls on them |
| `[..]` | Cut | takes a part of the health it has |

## Is it fair?

Rules without a screen have a big advantage: a program can play them. The tests hold two players.

One picks **random** moves. If that player always won without a scratch, your choices wouldn't matter, and
the fight would be dull. The other one **thinks**: it tries every order of moves for this turn and takes the
best. That one should nearly always win and lose only a little health.

```
cargo test --lib scrap -- --nocapture
```

prints how both of them did against each monster. When you change a number in `KINDS`, run it again.

**Check yourself:** what does it mean if both players do equally well? (Thinking doesn't help. The fight
is only luck.)
