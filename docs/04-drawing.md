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

## Text with colours

Texts in the floor files carry small marks: `` `code` ``, «gold», ‹faded›, ⟦red⟧ and ⟨green⟩.
`src/paint.rs` turns them into coloured pieces, and `wrap` breaks long lines between words.

Not every terminal knows all 16 million colours. If yours doesn't say that it does, `fewer_colors` picks
the nearest one of 256.

**Check yourself:** why can a cell show two pixels, but not three? (It only has two colours: one in front
and one behind.)
