# 4. Drawing

A terminal is a sheet of squared paper. Every square, called a **cell**, holds one letter, a colour for the
letter and a colour behind it. Nothing else. All you see in this game is made of that.

## The buffer

The library Ratatui gives us a sheet in memory, the `Buffer`. We draw on it, and Ratatui compares it with
the last one and sends only the cells that changed to the terminal. That's why nothing flickers.

```rust
buf[(10, 3)].set_symbol("@").set_fg(paint::GOLD);
```

Column 10, row 3, and both start at 0 in the top left corner.

## Pixel monsters

A cell is about twice as high as it is wide. And there's a letter that fills exactly the upper half of a
cell: `▀`. Give it one colour in front and another one behind, and one cell shows two square pixels.

```
front colour: the upper pixel    ▀
back colour:  the lower pixel
```

That's all of `src/pixels.rs`. The pictures themselves are in `content/sprites.txt`, one letter per
pixel, and you can change them with any text editor:

```
blob half
....eeee
...eeeee
..eeewwe
```

`e` is green and `w` is white. `half` means that the game mirrors the picture, so you only draw the left
side.

## Alive with very little

- **Breathing:** every sprite moves up and down by one pixel, on a sine wave.
- **Being hit:** all pixels are mixed with white, and the white fades away again.
- **Falling apart:** each pixel gets a number that looks random but is always the same for that pixel.
  Pixels with a low number go first.

None of it needs a second picture.

## From one screen to the next

When you walk into a monster, a circle closes around you, and it opens again on the fight. When you go down the
stairs, the old floor flies up past you. That's `src/veil.rs`, and no screen knows about it.

A screen only draws itself, always complete. In `main.rs` that happens first, and then the veil lies on top:

```rust
pile.draw(game, buf);
pile.cover(buf);
```

`cover` remembers the last picture. While one screen turns into another, it has both, the old one and the new
one, and decides for each cell how bright it is. For the circle that's one line: how far is this cell from the place
where you're looking?

There are two good things about doing it apart. A new screen gets it without a single line. And the tests draw
without the veil, so they always see the real screen.

You never have to wait for it. Your keys already go to the new screen while the circle is still closing.

## The chase on the first screen

`src/parade.rs` has no list of who is where. It asks the clock. Everybody runs at the same speed, so the place is the
time times the speed, minus how far back in the line somebody is:

```rust
let along = gone - place * GAP - 12.0;
```

Nothing to remember means that nothing can go wrong. You can also ask for any moment, for example what it
looks like after 100 seconds, without playing the 100 seconds before it. The tests do that.

Look closely at who runs along: only monsters from floors that you've been to. The others are a surprise.

## Text with colours

Texts in the floor files carry small marks: `` `code` ``, «gold», ‹faded›, ⟦red⟧ and ⟨green⟩.
`src/paint.rs` turns them into coloured pieces, and `wrap` breaks long lines between words.

Not every terminal knows all 16 million colours. If yours doesn't say that it does, `fewer_colors` picks
the nearest one of 256.

**Check yourself:** why can a cell show two pixels, but not three? (It only has two colours: one in front
and one behind.)
