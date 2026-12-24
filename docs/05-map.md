# 5. The map

The code is in `src/dungeon.rs`, and `src/closeup.rs` draws it. Every dungeon is different, and yet you can always finish it, and always
in the right order. How?

## First the road, then the rooms

The map is a grid of 5 by 3 cells, with at most one room in each.

1. **The road.** From a random cell, take random steps to a neighbour, and never enter a cell twice. If
   you get stuck, go one step back and try another way. That's called *backtracking*: `find_road` calls
   itself, and gives up a step when it leads nowhere.
2. **The rooms.** Each cell on the road gets a room: one for each lesson, and the last one for the boss.
3. **The doors.** In the doorway to the next room stands the guard of this one. So you can't skip a
   lesson, whatever the map looks like.
4. **Side rooms.** Fire, forge, golem and treasures go into cells next to the road. A treasure that needs `for`
   may only be joined to a room that you reach after the lesson about `for`.

Sometimes the side rooms don't fit. Then the whole map is thrown away and the next one is tried. That
sounds wasteful, but it takes less than a thousandth of a second, and it keeps the code simple.

## Light

Which tiles do you see? For each tile near you, `sees` walks along a straight line from you to it. If
there's a wall in between, the tile stays dark. If not, it's lit, and brighter the closer it is.

What you've seen once stays on the map, only darker. Small monsters don't: you see them only where your
light is right now.

## Walking by yourself

`Tab` walks to the next important thing. For that, `way_to` spreads out from you like water: first all
tiles one step away, then two steps, and so on, and each tile remembers where the water came from. When the
water reaches the goal, follow the notes back, and you have the shortest way. It's called *breadth-first
search*.

## Drawing it from close by

![Floor one, close to the first boss](images/map.png)

`src/closeup.rs` makes the picture you walk through. It's one big canvas of dots, two in each cell, as
[chapter 4](04-drawing.md) explains. A tile is a square of dots: 4 in the smallest window, up to 12 in a
big one. `tile_size` takes the biggest that still shows you enough of the room.

For every dot there are three questions, always in this order:

1. **Which tile is it on?** Divide by the tile size, and the remainder says where in the tile the dot is. That's
   enough to paint a seam between two slabs, or the back of a book on a shelf. No pictures needed.
2. **How much light is there?** Your lantern, and all the lamps around: stones, fires, torches. Each one gives
   less light the further away it is.
3. **Who stands there?** Everybody gets drawn over the ground, from the back to the front. So if you walk past
   a stone, you're behind it when you're above it, and in front of it when you're below.

Nobody wrote down which wall has a torch, or which slab is cracked. `dice` makes a number from the place and
from nothing else. It looks random, but it's the same every time you ask. That way a wall doesn't
change while you look at it, and nothing about it has to be saved.

```rust
fn has_torch(&self, at: Pos) -> bool {
    self.has_front(at) && dice(at.0, at.1, 5).is_multiple_of(9)
}
```

### Two places at once

In the game you jump from tile to tile. If you're on tile 4 and press right, you're on tile 5, at once, and all
the rules can rely on that. But on the screen that looks like a chess piece.

So the picture has a place of its own, with parts of tiles: 4.0, 4.3, 4.7, 5.0. In every picture `glide` moves it a
bit closer to where you really are. The camera does the same, a little slower. So does Lint, who is a little
slower still. And the light in a room does it too: it fades in and out instead of switching.

This is worth remembering, because all games do it: the rules have simple numbers, the picture has soft ones, and the
rules never look at the picture.

### Not too often

The light of a lantern flickers. If it did that in every one of the 30 pictures per second, half the window would
have to go to the terminal 30 times a second. `flicker` makes the clock jump in steps of a tenth of a second, and
only the light uses it. Nobody sees the difference, and the terminal gets a third of the work.

### The small ones

![A cat in the hotel, and walking slippers](images/critters.png)

In the cellar there are mice, a rabbit has escaped onto the stage, and in the hotel a pair of slippers walks about and
looks for its feet. They're in `src/critters.rs`. They do nothing for you, and that's on purpose: they make a room feel
like a place.

There are fourteen kinds, but only five ways of getting about, and those are an `enum`:

```rust
enum Gait {
    Runs,
    Flies,
    Rolls,
    Strolls(f32),
    Stays,
}
```

A button and a tomato both roll, so they share all of the code for it, bouncing off walls included. A snail, a worm and
the slippers all stroll, and the number in `Strolls` says how fast. To add an animal, you write down where it lives, which of
the five it is, and draw two small pictures of it in `content/map.txt`.

How does a mouse know where to run? It thinks of 24 places at random, drops the ones behind a wall, and takes the one
that's furthest away from you. It doesn't plan anything, and still looks clever. If no place is better than the one it's in, it
stays there and hopes.

They have dice of their own (`Rng`). If they used the game's dice, a mouse that turns left would change what the next
monster does, and the tests that play whole fights couldn't rely on anything any more.

Now and then you also hear something from far away: a drop of water, a cough from the seats, or the boss, who
is asleep. That's in `src/sound/places.rs`, and the closer you are to the boss, the louder it snores.

### The big picture

Press `z` and you see the old drawing, two letters for every tile. It shows more of the floor, and it's still
useful for that. The small one next to the map has a dot for every four tiles.

**Try it:** in `ground`, change the colours of a button and a coin that somebody has lost on floor four. Or
make the 9 in `has_torch` a 3, and see how many torches there are.

**Check yourself:** why does the water find the *shortest* way, and not just any? (It reaches everything
that's 5 steps away before anything that's 6 steps away.)
