//! Writes every sound of the game to a folder as `.wav` files, so you can listen without playing.
//!
//! ```text
//! cargo run --example sounds /tmp/sounds
//! ```

use rust_dungeon::content;
use rust_dungeon::sound::{Mood, Noise, RATE, Throat};
use std::path::{Path, PathBuf};

/// A `.wav` file is 44 bytes that say what's in it, and then the numbers.
fn write_wav(path: &Path, samples: &[f32]) -> std::io::Result<()> {
    let (rate, size) = (RATE as u32, samples.len() as u32 * 2);
    let mut out = Vec::new();
    out.extend(b"RIFF");
    out.extend((36 + size).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16_u32.to_le_bytes());
    out.extend(1_u16.to_le_bytes()); // plain numbers
    out.extend(1_u16.to_le_bytes()); // one channel
    out.extend(rate.to_le_bytes());
    out.extend((rate * 2).to_le_bytes());
    out.extend(2_u16.to_le_bytes());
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
        write_wav(&folder.join(format!("{name}.wav")), &noise.make())?;
        count += 1;
    }
    // And everybody who has something to say.
    for fight in content::load()?.iter().flat_map(|f| &f.fights) {
        let throat = Throat::of(&fight.sprite, fight.role == content::Role::Boss);
        for mood in [Mood::Hello, Mood::Attack, Mood::Ouch, Mood::Rest, Mood::Bye] {
            let name = format!("voice-{}-{mood:?}.wav", fight.sprite).to_lowercase();
            write_wav(&folder.join(name), &Noise::Voice(throat, mood).make())?;
            count += 1;
        }
    }
    println!("{count} sounds are in {}", folder.display());
    Ok(())
}
