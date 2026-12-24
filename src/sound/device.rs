//! Brings the numbers from the mixer to a real speaker.
//!
//! On Windows and macOS the library `cpal` does that. On Linux it would need a package that most
//! people don't have, and then the game wouldn't even build. So there we do it the old Unix way:
//! start a small program that's on nearly every desktop already, and pour the numbers into it.

use super::mixer::{Mixer, Order};
use super::music::Clock;
use std::sync::mpsc::Receiver;

/// Starts to play. Gives back what's wrong if there's no speaker, and something to hold on to if
/// there is: when that's dropped, the sound stops.
pub fn open(inbox: Receiver<Order>, clock: Clock) -> Result<Device, String> {
    system::open(inbox, clock)
}

pub use system::Device;

#[cfg(any(windows, target_os = "macos"))]
mod system {
    use super::*;
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use cpal::{FromSample, SampleFormat, SizedSample};

    pub struct Device {
        _stream: cpal::Stream,
    }

    pub fn open(inbox: Receiver<Order>, clock: Clock) -> Result<Device, String> {
        let device = cpal::default_host().default_output_device().ok_or("no speaker found")?;
        let config = device.default_output_config().map_err(|e| e.to_string())?;
        let format = config.sample_format();
        let config = config.config();
        // Every sound card has its favourite kind of number.
        let stream = match format {
            SampleFormat::F32 => build::<f32>(&device, config, inbox, clock),
            SampleFormat::I16 => build::<i16>(&device, config, inbox, clock),
            SampleFormat::I32 => build::<i32>(&device, config, inbox, clock),
            SampleFormat::U16 => build::<u16>(&device, config, inbox, clock),
            other => Err(format!("the speaker wants {other}, and I don't speak that")),
        }?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(Device { _stream: stream })
    }

    fn build<T: SizedSample + FromSample<f32>>(device: &cpal::Device, config: cpal::StreamConfig, inbox: Receiver<Order>, clock: Clock) -> Result<cpal::Stream, String> {
        let ears = config.channels as usize;
        let mut mixer = Mixer::new(inbox, config.sample_rate as f32, clock);
        let mut frames = Vec::new();
        // The sound card calls this whenever it's running out of numbers.
        let more = move |out: &mut [T], _: &cpal::OutputCallbackInfo| {
            frames.resize(out.len() / ears, [0.0; 2]);
            mixer.fill(&mut frames);
            for (speakers, [left, right]) in out.chunks_mut(ears).zip(&frames) {
                for (i, speaker) in speakers.iter_mut().enumerate() {
                    let value = match (ears, i) {
                        (1, _) => (left + right) * 0.5,
                        (_, 0) => *left,
                        (_, 1) => *right,
                        // The other speakers of a big set stay quiet.
                        _ => 0.0,
                    };
                    *speaker = T::from_sample(value);
                }
            }
        };
        device.build_output_stream(config, more, |_| {}, None).map_err(|e| e.to_string())
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
mod system {
    use super::*;
    use crate::sound::synth::RATE;
    use std::io::Write;
    use std::process::{Child, Command, Stdio};
    use std::time::{Duration, Instant};

    /// Programs that play what you pour into them, the most common one first. The first is for
    /// PulseAudio and PipeWire, which is what a desktop has today.
    const PLAYERS: [(&str, &[&str]); 3] = [
        ("pacat", &["--playback", "--raw", "--format=s16le", "--rate=44100", "--channels=2", "--latency-msec=30", "--client-name=Rust Dungeon"]),
        ("aplay", &["-q", "-t", "raw", "-f", "S16_LE", "-r", "44100", "-c", "2", "--buffer-time=60000"]),
        ("pw-cat", &["--playback", "--raw", "--format=s16", "--rate=44100", "--channels=2", "--latency=30ms", "-"]),
    ];

    /// How far ahead of time we write. Less is quicker, but then a busy PC makes gaps.
    const AHEAD: f32 = 0.03;

    pub struct Device;

    pub fn open(inbox: Receiver<Order>, clock: Clock) -> Result<Device, String> {
        let player = PLAYERS.iter().find_map(|(name, how)| start(name, how)).ok_or("no speaker found (pacat or aplay is missing)")?;
        std::thread::Builder::new()
            .name("sound".into())
            .spawn(move || pour(player, Mixer::new(inbox, RATE, clock)))
            .map_err(|e| e.to_string())?;
        Ok(Device)
    }

    fn start(name: &str, how: &[&str]) -> Option<Child> {
        let mut child = Command::new(name).args(how).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok()?;
        // Without a sound system it gives up at once. Then the next one may try.
        for _ in 0..15 {
            std::thread::sleep(Duration::from_millis(10));
            if !matches!(child.try_wait(), Ok(None)) {
                return None;
            }
        }
        Some(child)
    }

    /// Writes small pieces, just a little ahead of the clock. If we wrote as much as fits, the pipe
    /// would hold a third of a second, and you'd hear every hit too late.
    fn pour(mut player: Child, mut mixer: Mixer) {
        let Some(mut pipe) = player.stdin.take() else { return };
        let (mut started, mut written) = (Instant::now(), 0.0_f32);
        let mut frames = [[0.0_f32; 2]; 256];
        let mut bytes = Vec::new();
        loop {
            // Nothing to hear? Then sleep until there is. This also keeps us in step: the clock of the
            // PC and the clock of the speaker never agree completely, and here they start afresh.
            if mixer.is_quiet() {
                if !mixer.wait() {
                    break;
                }
                (started, written) = (Instant::now(), 0.0);
            }
            let now = started.elapsed().as_secs_f32();
            if written > now + AHEAD {
                std::thread::sleep(Duration::from_millis(3));
                continue;
            }
            // The PC was busy or asleep. What we missed is over, so go on from here.
            if now > written + 0.2 {
                (started, written) = (Instant::now(), 0.0);
            }
            let there = mixer.fill(&mut frames);
            written += frames.len() as f32 / RATE;
            bytes.clear();
            for value in frames.iter().flatten() {
                bytes.extend(((value * 32_000.0) as i16).to_le_bytes());
            }
            if !there || pipe.write_all(&bytes).is_err() {
                break;
            }
        }
        // An empty pipe tells the player that it's over. Then wait for it, so that nothing is left behind.
        drop(pipe);
        let _ = player.kill();
        let _ = player.wait();
    }
}
