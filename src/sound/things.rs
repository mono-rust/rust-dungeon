//! Many monsters are things: a clock, a kettle, a rubber duck. Before they say anything, you hear what they are.
//!
//! Their voices are made from their names (`Throat::of`), so everybody has one. This list only has those where you
//! would miss it if the kettle didn't whistle.

use super::{Noise, Play};

/// Who, what, and how high. 1.0 is as the noise was made.
const THINGS: &[(&str, Noise, f32)] = &[
    ("alarm-clock", Noise::Ring, 1.0),
    ("telephone", Noise::Ring, 0.8),
    ("timer", Noise::Ring, 1.25),
    ("concierge", Noise::Ding, 1.0),
    ("lift", Noise::Ding, 0.75),
    ("room-service", Noise::Ding, 1.33),
    ("toaster", Noise::Ding, 1.5),
    ("kettle", Noise::Whistle, 1.0),
    ("drumroll", Noise::DrumRoll, 1.0),
    ("rubber-duck", Noise::Squeak, 1.0),
    ("teddy", Noise::Squeak, 0.6),
    ("rat", Noise::Squeak, 1.6),
    ("mole", Noise::Squeak, 1.3),
    ("slime", Noise::Bubbles, 1.0),
    ("soap", Noise::Bubbles, 1.5),
    ("soup", Noise::Bubbles, 0.55),
    ("gulp", Noise::Bubbles, 0.8),
    ("puffer", Noise::Bubbles, 1.2),
    ("leech", Noise::Bubbles, 0.7),
    ("walkie", Noise::Static, 1.0),
    ("nope-dog", Noise::Bark, 0.8),
    ("bellhop", Noise::Bark, 1.3),
    ("hound", Noise::Bark, 0.65),
    ("trapdoor", Noise::Creak, 1.0),
    ("gatekeeper", Noise::Creak, 0.7),
    ("maybe", Noise::Creak, 0.55),
    ("fridge", Noise::Creak, 0.85),
    ("revolving-door", Noise::Creak, 1.25),
    ("suitcase", Noise::Rattle, 0.8),
    ("drawers", Noise::Rattle, 0.65),
    ("bucket", Noise::Rattle, 0.9),
    ("minibar", Noise::Clink, 1.0),
    ("teacup", Noise::Clink, 1.2),
    ("wobble", Noise::Clink, 0.8),
    ("goose", Noise::Honk, 1.0),
    ("toad", Noise::Croak, 1.0),
    ("ram", Noise::Baa, 1.0),
    ("early-bird", Noise::Chirp, 0.9),
    ("me-first", Noise::Chirp, 1.15),
    ("bat", Noise::Chirp, 1.3),
    ("popcorn", Noise::Pop, 1.0),
    ("hiccup", Noise::Pop, 0.7),
    ("star", Noise::Spark, 0.8),
    ("spotlight", Noise::Pick, 0.6),
    ("piggy-bank", Noise::Shard, 0.8),
    ("hoarder", Noise::Shard, 0.65),
    ("mirror", Noise::Shard, 1.3),
    ("knight", Noise::Clang, 1.0),
    ("padlock", Noise::Clang, 1.4),
    ("sergeant", Noise::Clang, 0.8),
    ("flipbook", Noise::Paper, 1.0),
    ("cookbook", Noise::Paper, 0.8),
    ("guest-book", Noise::Paper, 0.7),
    ("junk-mail", Noise::Paper, 1.2),
    ("parcel", Noise::Paper, 0.9),
    ("carbon", Noise::Paper, 1.1),
    ("stamp", Noise::Land, 1.2),
    ("semicolossus", Noise::Land, 0.7),
    ("doormat", Noise::Land, 1.0),
    ("pillow", Noise::Land, 1.5),
    ("choir", Noise::Stone, 0.6),
    ("do-not-disturb", Noise::Hush, 0.9),
    ("mime", Noise::Hush, 1.2),
    ("moving-box", Noise::Rattle, 0.7),
    ("dolly", Noise::Rattle, 1.4),
    ("last-light", Noise::Static, 1.4),
    ("umbrella-crowd", Noise::Flutter, 0.8),
    ("clerk", Noise::Land, 1.3),
    ("jukebox", Noise::Pick, 0.8),
    ("caterpillar", Noise::Paper, 0.8),
    ("snow-globe", Noise::Shard, 1.5),
    ("left-glove", Noise::Flutter, 1.4),
    ("melting-cone", Noise::Drip, 0.8),
    ("roller-skate", Noise::Rattle, 1.2),
    ("yo-yo", Noise::Spin, 1.2),
    ("dragon", Noise::Fire, 0.8),
    ("popper", Noise::Pop, 1.2),
    ("mitten", Noise::Land, 1.6),
    ("echo-shell", Noise::Hush, 0.7),
    ("hush", Noise::Hush, 1.0),
    // The mill.
    ("loom", Noise::Rattle, 0.7),
    ("spools", Noise::Squeak, 1.1),
    ("errand-mouse", Noise::Squeak, 1.5),
    ("speaking-tube", Noise::Honk, 0.7),
    ("scissors", Noise::Clink, 1.4),
    ("sheep", Noise::Baa, 0.8),
    ("dye-vat", Noise::Bubbles, 0.8),
    ("sleepy-owl", Noise::Snore, 1.2),
    ("nope-parrot", Noise::Chirp, 0.7),
    ("zipper", Noise::Paper, 1.4),
    ("thimble", Noise::Clang, 1.7),
    ("bobbin", Noise::Squeak, 0.8),
    ("deadlock", Noise::Clang, 0.6),
    ("button", Noise::Land, 1.4),
    // The Night Station.
    ("ticket-machine", Noise::Clink, 0.85),
    ("sleepyhead", Noise::Snore, 1.0),
    ("twin-porters", Noise::Land, 0.95),
    ("night-bus", Noise::Toot, 0.7),
    ("doorbell", Noise::Ring, 1.6),
    ("cap", Noise::Whistle, 1.6),
    ("carousel", Noise::Creak, 0.6),
    ("departure-board", Noise::Rattle, 1.7),
    ("paper-ticket", Noise::Paper, 1.4),
    ("nope-conductor", Noise::Whistle, 1.3),
    ("three-pigeons", Noise::Flutter, 1.1),
    ("vending-machine", Noise::Clink, 0.65),
    ("loudspeaker", Noise::Static, 0.8),
    ("signal", Noise::Ding, 0.9),
    ("dozer", Noise::Snore, 0.8),
    ("hourglass", Noise::Drip, 1.3),
    ("delay", Noise::Toot, 1.0),
];

/// What you hear before it speaks, if it's something that makes a sound.
pub fn of(name: &str) -> Option<Play> {
    THINGS.iter().find(|(who, ..)| *who == name).map(|(_, noise, pitch)| noise.loud(0.75).pitch(*pitch))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_all_exist() {
        let sprites = crate::pixels::load();
        for (who, ..) in THINGS {
            assert!(sprites.contains_key(*who), "nobody is called {who}");
            assert_eq!(THINGS.iter().filter(|(other, ..)| other == who).count(), 1, "{who} is in the list twice");
        }
    }
}
