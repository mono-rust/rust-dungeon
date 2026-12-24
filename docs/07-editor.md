# 7. The editor

An editor sounds like a big thing. The one in `src/editor.rs` has two parts:

```rust
lines: Vec<String>,     // the text
row: usize, col: usize, // where the cursor is
```

Every key changes one of those. A letter goes into `lines[row]` at `col`, and `col` moves one to the
right. Enter cuts the line in two. Backspace at the start of a line glues it to the one above.

## Letters aren't bytes

Rust stores text as UTF-8. An `a` takes one byte, an `é` takes two, and `→` takes three. If you count
bytes and cut in the middle of an `é`, the program panics. So the cursor counts letters, and just before
touching the text, `byte_at` works out where that letter starts.

## Undo

Before each change the editor puts a copy of itself on a pile. Undo takes the top one back. That's all.
Clever editors store only what changed, but your answers are ten lines long, and copying ten lines costs
nothing. Letters that you type in a row are undone together, up to the last space.

## The small things

What makes an editor pleasant are the details, and each is only a few lines:

- `(` also writes `)`, and typing the `)` yourself steps over it.
- Enter between `{` and `}` makes room for a line, one step further in.
- If the compiler points at a place, the cursor jumps there.
- When a fight starts, the cursor is already in the first empty line.

## Colours

`src/tokens.rs` cuts code into **tokens**: words, numbers, text in quotes, signs. Each kind has its colour.
The same tokens tell the game how long your answer is, so that long names and nice spacing never cost you
the third star.
