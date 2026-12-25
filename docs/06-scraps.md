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
| `struct` | Bundle | a hit and a guard, in one |
| `impl` | Teach | your blade learns something: every swing guards too |
| `enum` | Pick | one of three things, never two: damage, then guard, then energy |
| `match` | Answer | has an answer for whatever it plans |
| `Hit(n)` | Unpack | takes the number out of its plan and uses it against it |
| `if let` | Only if | one hard hit, but only if it rests or winds up |
| `Some` | Maybe | a free hit, if there's something in the box this turn |
| `unwrap_or` | Plan B | waits until a hit gets through, and then takes the worst out of it |
| `let else` | Leave | ends your turn at once, and your energy waits for the next one |
| `Ok(n)` | Attempt | a hard hit, or an `Err`: its guard was in the way, but now it's gone |
| `?` | Pass on | what it does to you now lands a turn later |
| `Err(e)` | Learn | hits harder for every hit that got through to you |
| `push` | Pile | one more plate each time, and then the whole pile flies |
| `entry` | Tally | counts how many different moves you've made, and hits that hard |
| closure | Note | changes whatever you do next: every number of it gets bigger |
| `map` | Belt | does the same to everybody |
| `take(3)` | Drip | nothing happens now, but at the end of the next three turns |
| `sum()` | Sum | adds up your damage of this turn, and does it once more |
| `trait` | Promise | does nothing now, but your next turn begins with a guard |
| `{}` default | Stand-in | if you end your turn without any guard, somebody else holds one up for you |
| `<T>` | Any size | fits everybody: takes a part of the health it started with |
| `T: Hit` | Audition | a hard hit, but only for those who are about to hit you |
| `dyn` | Cast | whatever you've done this turn, each move counts |
| `next()` | Count | counts 3, 2, 1, and on the last one it goes off |
| `'a` | Tag | as long as the tag is on it, it loses a bit of health every turn |
| `{ }'a` | Deadline | nothing happens now, but by the end of your next turn it has to be gone |
| `'b` | Untied | has nothing to do with its guard, so it goes right past it |
| `&self` | Unsaid | some things you don't have to say: your next move costs less |
| `<'a>` | Pocket | what your guard stops goes into your pocket, and from there into your next move |
| `'static` | Forever | every turn from now on begins with some guard |
| `Box` | Boxed | damage goes into a box and grows there until you open it |
| nested | Nested | a hit with a smaller one in it, and a smaller one in that |
| `Drop` | Farewell | when your turn ends, everybody gets something to remember you by |
| `Rc` | Share | you get as much guard again as you have, and nobody has less |
| `Cell` | Tinker | reaches into its plan from the outside and turns the number down |
| `Rc<RefCell>` | Jar | the same jar hurts them and heals you |
| `spawn` | Helper | somebody else hits the weakest one, a little later |
| `join` | All done | you wait for everything that's on its way, and all of it arrives now |
| `move \|\|` | Errand | somebody goes and fetches its guard for you |
| `send` | Pipeline | the longer the pipe is in use, the more comes out |
| `Mutex` | Locked | the first one who wants something from you stands outside |
| `Arc` | Together | your hit and your guard, both at once, and you keep the guard |
| `async` | Ticket | nothing happens now, but the next turn has more energy |
| `.await` | Nap | you sit down with all the energy you've got left, and get guard and health for it |
| `both` | Two pots | two hits at the same time, for two monsters or for one |
| `within` | Too late | a hit, and whoever hasn't got much health left after it is out of time |
| `poll` | Ready? | costs nothing, and the more often you ask, the more comes out |
| `loop` | Rerun | what works only once a turn works once more |

Six moves fit into your bag, next to the blade and the guard. A new one goes in by itself, so that you get
to try it, and the one you've had the longest steps out. Moves that you've made stronger stay.

## Every word has a picture

`let` is a nail, because what you've named stays as it is. `mut` is a pencil with an eraser. `clone` puts a second you next to
you, and `Some` is a box with something in it. When you make a move, its picture flies along, and the word stands next to it.

![In your bag, you try each move on a straw knight](images/bag.png)

The pictures are in `content/charms.txt`, nine letters wide and up to nine lines high. You can change them with any editor. Which
way they fly is a `match` in `src/charm.rs`:

```rust
match id {
    "let" | "stay" | "bound" => Way::Falls,
    "move" | "inside" | "borrow" => Way::Takes,
    // ...
    _ => Way::Rises,
}
```

The last arm is for all moves that nobody has thought about yet. It's the same with the pictures:

```rust
sprites.get(&charm.picture()).or_else(|| sprites.get("charm-star"))
```

`get` gives back an `Option`. `or_else` only runs its closure if that was `None`, and then there's a star. So a new move works
from its first day, and gets its picture whenever somebody has time to draw one.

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
