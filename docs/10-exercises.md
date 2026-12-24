# 10. Try it yourself

From easy to hard. After each one, run `cargo test`.

1. **Change a monster's face.** Open `content/sprites.txt`, give the blob a hat, start the game.
2. **Leave a scribble.** Add a line to `SCRIBBLES` in `src/screens/map.rs`. You'll find it on the floor
   sooner or later.
3. **Add a quick question.** Copy a `[[call]]` block in a floor file. The test tells you whether your
   answer is true.
4. **Invent a hat.** Draw it in `content/sprites.txt`, next to the other hats, and describe it in
   `content/gear.toml`. It needs a puzzle too, because nothing here is for free.
5. **Invent a small monster.** Add one to `KINDS` in `src/scrap.rs`, draw it, and let the two test players
   fight it. Is it fair? Is it different from the others?
6. **Write your own guard.** See [chapter 3](03-floors.md). The hard part isn't the code. It's finding a
   task that makes somebody think for one minute and not for twenty.
7. **Make a picture move.** Take a lesson with a picture that stands still, write three pictures of it into
   `content/films.txt`, and ask for them with `art = "@name"`.
8. **Give the bat wings.** At the moment every sprite only moves up and down. How would you let a sprite
   switch between two pictures?
9. **A two-player scrap.** The rules know nothing about the screen. What would have to change so that two
   people fight side by side? Start with what the `Scrap` struct would need.
