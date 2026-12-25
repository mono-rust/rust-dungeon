# How the game works

This guide explains the program behind the game, one idea at a time. You don't need to know any game
programming. Each chapter names the file it talks about, so you can read along.

1. [The big picture](01-big-picture.md): what happens between two pictures on the screen
2. [The judge](02-judge.md): how your code reaches the real compiler, and what stops an endless loop
3. [Floors are text files](03-floors.md): how lessons and monsters are written, and how to add your own
4. [Drawing](04-drawing.md): cells, colours, and pixel monsters in a terminal
5. [The map](05-map.md): random dungeons that can always be finished, and light that stops at walls
6. [Scraps](06-scraps.md): rules without a screen, and robots that check whether a fight is fair
7. [The editor](07-editor.md): a text editor is a list of lines and a cursor
8. [Tests](08-tests.md): the robot that plays the whole game
9. [The libraries](09-libraries.md): what each one does, and why it's here
10. [Try it yourself](10-exercises.md): small changes to start with
11. [Fights you watch](11-stage.md): how a swing is made, and how your code lights up while it runs
12. [Gear and skills](12-gear.md): things to win and wear, and new moves for your code
13. [Files you hand in](13-files.md): how an answer from your own editor gets into the game
14. [In the wild](14-in-the-wild.md): where the game's own code uses what the floors teach
15. [Your rank and your time](15-rank-and-time.md): a title that grows, and a clock that knows when you've left
16. [Sound](16-sound.md): swords, footsteps and voices made of nothing but numbers
17. [Music](17-music.md): a composer and a small band, in a few hundred lines
18. [The player folder](18-player-folder.md): where your adventure is, and how it survives a power cut
19. [The station](19-station.md): what runs the `async` code of floor ten, in about a hundred lines

The game has a guide of its own as well, for people who play it: `?` on the map, or "How it works" on the first
screen. It's in `content/guide.toml`, one entry for each thing that you wouldn't guess.

Words that are new are explained where they first appear.
