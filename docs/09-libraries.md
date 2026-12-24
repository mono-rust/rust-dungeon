# 9. The libraries

In Rust, a library is called a **crate**. The list is in `Cargo.toml`, and it's short on purpose: what
fits into fifty lines is written here, where you can read it.

| Crate | What it does here | Why not by hand? |
| --- | --- | --- |
| `ratatui` | The sheet of cells, and boxes with borders. Sends only what changed to the terminal. | Every terminal has its own habits, and Ratatui knows them. |
| `crossterm` (comes with `ratatui`) | Reads keys, switches the terminal into game mode and back. Works on Windows, macOS and Linux. | Each system does it differently. |
| `serde` | Turns text into structs and structs into text. | By hand it's long, dull code with a mistake in it. |
| `toml` | Reads the floor files, through `serde`. | A format that people can write needs a proper reader. |
| `cpal` (only on Windows and macOS) | Hands the sound to the sound card. | It's different on every system, and it needs the unsafe kind of Rust. |
| `serde_json` | Reads the compiler's messages, and writes your save file. | The compiler speaks JSON. |

And what we wrote ourselves, although there are crates for it:

- **Random numbers** (`src/rng.rs`): one short sum. With our own, a test can start with seed 7 and always
  get the same dungeon.
- **The code editor** (`src/editor.rs`): the ready-made ones can't mark compiler errors the way we want.
- **Colouring code** (`src/tokens.rs`): the well-known crates are bigger than the whole game.
- **Sounds** (`src/sound/`): the usual crates play files, and we have none. Ours are sums.
- **Pixel pictures** (`src/pixels.rs`): two pixels in one cell, and that's it.

## Their licenses

The game is under the MIT license, and every crate it's built from (these five, and the ones they bring
along) goes with that. Nearly all of them are MIT, or MIT and Apache 2.0, and you may pick. Four are a bit
different, and just as easy: `cpal` (Apache 2.0), `foldhash` (Zlib), `ryu` (Apache 2.0 or Boost) and `unicode-ident` (MIT plus
the Unicode license, for its tables of letters).

This repo holds only our own code, and Cargo fetches the crates from their own pages. So nothing extra is
needed here. If you ever hand out a finished program, the license texts of the crates inside it belong next
to it. `cargo tree -e normal -f "{p} {l}"` lists them all.
