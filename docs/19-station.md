# The station: a runtime for async

Floor ten is about `async`. Rust has the words for it, `async` and `.await`, but nobody who does the work: no loop that
asks futures whether they're ready. In a real program you'd take a library for that, mostly Tokio. This game brings along
nothing that you'd have to download, and Tokio is far too big to read on an evening. So there's a small one, `content/station.rs`,
in about a hundred lines. It's worth reading, because after that no other runtime is magic any more.

## What it can do

| Function | What it does | In Tokio |
| --- | --- | --- |
| `run(job)` | asks a future until it's done, and gives you what came out | `#[tokio::main]`, `block_on` |
| `wait(minutes)` | is done after this many minutes | `sleep` |
| `both(a, b)` | waits for two at the same time | `join!` |
| `all(list)` | waits for all of them at the same time | `join_all` |
| `within(minutes, job)` | `Some` if it's done in time, otherwise `None` | `timeout` |
| `clock()` | how many minutes have gone by | |
| `asked()` | how often `run` had to ask | |

## How one person looks after forty trains

A future has one method, `poll`: "are you ready yet?" It answers `Ready(value)` or `Pending`. Whoever says `Pending` has to see to it
that a bell rings later. This is the heart of `run`:

```rust
loop {
    while bell.0.swap(false, SeqCst) {
        if let Poll::Ready(done) = job.as_mut().poll(&mut cx) {
            return done;
        }
    }
    // Everybody waits. So the clock jumps to the next alarm, and that one rings the bell.
}
```

Step by step, for `wait(5)`:

1. `run` asks. `wait` looks at the clock, sees that it's too early, and writes down an alarm: "minute 5, and here's my bell".
2. It says `Pending`. Nobody asks again, because the bell hasn't rung.
3. There's nothing left to do. So `run` looks for the earliest alarm, sets the clock to 5, and rings its bell.
4. `run` asks once more. Now it's late enough, so the answer is `Ready`.

So `wait(5)` is asked twice, and not a billion times. The whole trick of `async` is in there: asking costs something, waiting doesn't.

## Why the clock jumps

Nobody wants to sit in front of a game for ten real minutes. And with real seconds, a slow computer would get another answer than a fast
one. In the station, time is only a number. When everybody waits, it jumps to the next moment at which something happens. So
"minute 80" is always minute 80, and a puzzle that checks the clock is fair. Tokio can do the same for tests: there it's called
`pause`.

If everybody waits and there's no alarm, nobody would ever ring. In a real program, that's a hang without any message. Here you get a panic: "everybody's
waiting, and nobody will ever ring the bell". One of the lessons is about exactly that mistake.

## How it gets into your program

`wrap` in `src/judge/mod.rs` looks whether your code, or the monster's, says `station::` somewhere. If so, the file goes along as `mod station`. A
file that you start for your own editor gets it at the end, too, so that nothing in it is red. When you hand the file in, the game takes its own copy out again.

## Things to try

- Print something in `run` before each `poll`, and look at how `both` and `all` ask their futures.
- `both` asks both of them, even if only one bell has rung. A big runtime asks only the one that rang. How would you do that?
- Write `first(a, b)`: whoever is done first wins. In Tokio it's called `select!`. You'll need `poll_fn`, and it's shorter than you think.
