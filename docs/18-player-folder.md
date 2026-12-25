# The player folder

An adventure is hours of somebody's life: gear, moves, stars, code, a rank. So all of it is in one folder that's easy
to find, easy to copy, and hard to break. The code is in `src/player.rs`, and the screen in `src/screens/player.rs`.

## Where it is

`Rust Dungeon`, in your home folder. It's the same on all three systems, so there's one sentence to remember.

| System | Folder |
| --- | --- |
| Windows | `C:\Users\<your name>\Rust Dungeon` |
| Linux | `/home/<your name>/Rust Dungeon` |
| macOS | `/Users/<your name>/Rust Dungeon` |

```text
Rust Dungeon/
  READ ME.txt          what this is, and how to make a backup
  save.json            your adventure
  sound.json           how loud you like it
  backups/automatic/   the game makes these by itself
  backups/yours/       the ones you asked for, and what you had before you went back to an earlier one
```

Programs usually put such things into a hidden place: `%APPDATA%` on Windows, `~/.local/share` on Linux. This game did
too, at first. That's tidy, and it's also why nobody ever makes a backup of a game. If there's an adventure in the
old place and none in the new one, `move_in` copies it over when the game starts. The old file stays where it is.

`cargo run -- --where` prints the folder, and `RUST_DUNGEON_HOME` picks another one.

## A backup, by hand

Quit the game, copy the folder, done. To put it back, quit the game, give the folder that's there another name, and
put your copy in its place. Nothing in
there knows which computer it's on, so that also works on another one.

What if somebody puts a copy back while the game is still running? Or opens the game in two windows? The game notices,
because it remembers how big the file was, when it was written (`Seen`), and what was in it. From then on that file
isn't ours any more:

- **On the first screen**, nobody's in the middle of anything. So the game opens the new file at once, and says so.
- **In the middle of the game**, it leaves the new file alone. The adventure that's running moves over to
  `backups/yours`, into one file that's written again and again. You hear about it when it happens, and once more in the
  terminal after you quit. The next time, the game starts with the file that you put there.
- **If nothing has happened since the last save**, there's nothing to keep, so it does nothing.

## Saving so that nothing breaks

Three things can go wrong while a file is being written: the power goes, the disk is full, or another program has it
open. `write_whole` is ready for them.

1. The text goes into a new file next to the old one, `save.new`. If the power goes now, the old one is still whole.
2. `sync_all` waits until it's really on the disk. Without that, it may only be in memory, even though `write` said
   that all is well.
3. `rename` puts it in the old one's place. That happens in one go: there's never half a file.

If the game is stopped between step 2 and 3, both files are there, and the newer one counts. If saving doesn't work at
all, `trouble` has the reason, and you see it on the map, behind `Esc`, and in the terminal after you quit.

## Opening whatever is there

`open` never writes over a file that it couldn't read. It tries these, one after the other:

- **All of it is fine.** An older file may not have every field yet. One line above the struct takes care of that:
  `#[serde(default)]` fills in what's missing. The files in `tests/saves` were written by four older versions of the
  game, and a test opens them all.
- **A newer version wrote it.** Then there are fields that this version doesn't know. `#[serde(flatten)]` collects them
  in a map called `more`, and they go back into the file as they were.
- **One part makes no sense.** `read` tries each part by itself and only leaves out the broken one. If it's the map,
  you get a new map of the same floor, and everybody you've beaten there stays beaten.
- **None of it makes sense.** The file gets another name (`save.broken-1.json`), and you go on from the newest backup.
- **The game isn't allowed to read it.** Then it doesn't start, and says why. If it started with an empty adventure, it
  would soon write that over the real one.

## The game's own backups

There's one each time the game starts, if you've played since the last one. Twelve of them stay, and also the one with
the longest playtime, whatever its age: if something went wrong a while ago, the newest twelve may all have it.

"Your player folder" on the first screen lists them. Going back to one makes a backup of what you have now, so you can
change your mind. Even "Start again from nothing" keeps one.

## Try it

1. Start the game and quit. Look into the folder, and open `save.json` in your editor.
2. Delete half of the text, save, and start the game. What does it say?
3. Look at `one_broken_part_costs_only_that_part` in `src/player.rs`. How does it break the file, and what does it expect?
