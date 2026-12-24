//! Writes every sound and all music of the game to a folder as `.wav` files, so you can listen without playing.
//!
//! ```text
//! cargo run --example sounds /tmp/sounds
//! ```

use rust_dungeon::content;
use rust_dungeon::sound::{Mood, Noise, RATE, Throat, Tune, record};
use std::path::{Path, PathBuf};

/// A `.wav` file is 44 bytes that say what's in it, and then the numbers. With two channels the left and the right
/// ear take turns.
fn write_wav(path: &Path, samples: &[f32], channels: u16) -> std::io::Result<()> {
    let (rate, size) = (RATE as u32, samples.len() as u32 * 2);
    let mut out = Vec::new();
    out.extend(b"RIFF");
    out.extend((36 + size).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16_u32.to_le_bytes());
    out.extend(1_u16.to_le_bytes()); // plain numbers
    out.extend(channels.to_le_bytes());
    out.extend(rate.to_le_bytes());
    out.extend((rate * 2 * channels as u32).to_le_bytes());
    out.extend((2 * channels).to_le_bytes());
    out.extend(16_u16.to_le_bytes());
    out.extend(b"data");
    out.extend(size.to_le_bytes());
    for s in samples {
        out.extend(((s.clamp(-1.0, 1.0) * 32_000.0) as i16).to_le_bytes());
    }
    std::fs::write(path, out)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = PathBuf::from(std::env::args().nth(1).ok_or("Which folder should the sounds go to?")?);
    std::fs::create_dir_all(&folder)?;
    let mut count = 0;
    for noise in Noise::all() {
        let name = format!("{noise:?}").to_lowercase().replace('(', "-").replace(')', "");
        write_wav(&folder.join(format!("{name}.wav")), &noise.make(), 1)?;
        count += 1;
    }
    // And everybody who has something to say.
    for fight in content::load()?.iter().flat_map(|f| &f.fights) {
        let throat = Throat::of(&fight.sprite, fight.role == content::Role::Boss);
        for mood in [Mood::Hello, Mood::Attack, Mood::Ouch, Mood::Rest, Mood::Bye] {
            let name = format!("voice-{}-{mood:?}.wav", fight.sprite).to_lowercase();
            write_wav(&folder.join(name), &Noise::Voice(throat, mood).make(), 1)?;
            count += 1;
        }
    }
    // A minute and a half of each piece.
    let floors = content::load()?.len() as u32;
    let mut tunes = vec![("title".to_string(), Tune::Title.calm()), ("fire".to_string(), Tune::Fire.calm())];
    for n in 1..=floors {
        tunes.push((format!("floor-{n}"), Tune::Floor(n).calm()));
        tunes.push((format!("fight-{n}"), Tune::Fight(n).lively()));
        tunes.push((format!("boss-{n}"), Tune::Boss(n).lively()));
    }
    for (name, air) in tunes {
        write_wav(&folder.join(format!("music-{name}.wav")), record(&[], &[(0.0, Some(air))], 90.0).as_flattened(), 2)?;
        count += 1;
    }
    println!("{count} sounds are in {}", folder.display());
    Ok(())
}
