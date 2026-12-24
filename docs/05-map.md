# 5. The map

The code is in `src/dungeon.rs`. Every dungeon is different, and yet you can always finish it, and always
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

**Check yourself:** why does the water find the *shortest* way, and not just any? (It reaches everything
that's 5 steps away before anything that's 6 steps away.)
