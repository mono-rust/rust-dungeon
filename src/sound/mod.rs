//! Sound. The game says what happened, and this makes it heard.
//!
//! - `synth`   makes sounds and voices out of numbers
//! - `noises`  the list of all sounds, and what each one is made of
//! - `mixer`   plays many at once, with an echo
//! - `device`  brings them to the speaker
//!
//! Nothing here may ever stop the game. No speaker, no sound program, a cable that's pulled out:
//! then it's just quiet.

mod device;
mod mixer;
mod noises;
mod synth;

pub use noises::Noise;
pub use synth::{Mood, RATE, Throat};

use mixer::Order;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};

/// A sound, and how it should be played this time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Play {
    pub noise: Noise,
    pub loud: f32,
    pub pitch: f32,
    pub side: f32,
}

impl From<Noise> for Play {
    fn from(noise: Noise) -> Self {
        Self { noise, loud: 1.0, pitch: 1.0, side: 0.0 }
    }
}

impl Noise {
    pub fn loud(self, loud: f32) -> Play {
        Play { loud, ..self.into() }
    }

    pub fn at(self, side: f32) -> Play {
        Play { side, ..self.into() }
    }
}

impl Play {
    pub fn pitch(self, pitch: f32) -> Self {
        Self { pitch, ..self }
    }
}

/// What you've set. Kept in its own file, so that a new adventure doesn't get loud again.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub on: bool,
    /// From 1 to 10.
    pub volume: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Self { on: true, volume: 7 }
    }
}

/// Plays into a list and not into a speaker: each sound with the second it starts at. That's how to
/// check, or to film, what a whole fight sounds like.
pub fn record(plays: &[(f32, Play)], seconds: f32) -> Vec<[f32; 2]> {
    let (send, inbox) = channel();
    let mut mixer = mixer::Mixer::new(inbox, RATE);
    let _ = send.send(Order::Volume(1.0));
    let mut out = Vec::new();
    let mut left: Vec<&(f32, Play)> = plays.iter().collect();
    while (out.len() as f32) < seconds * RATE {
        let now = out.len() as f32 / RATE;
        left.retain(|(at, play)| {
            if *at <= now {
                let _ = send.send(Order::Play { samples: play.noise.make().into(), loud: play.loud, pitch: play.pitch, side: play.side });
            }
            *at > now
        });
        let mut piece = [[0.0; 2]; 256];
        mixer.fill(&mut piece);
        out.extend(piece);
    }
    out
}

enum State {
    /// Nobody has asked for a speaker yet. Tests stay like this.
    Closed,
    Open { orders: Sender<Order>, wishes: Sender<Play>, _device: device::Device },
    Broken(String),
}

pub struct Speaker {
    pub settings: Settings,
    file: Option<PathBuf>,
    state: State,
    /// What has been played, when somebody wants to know. The tests do.
    heard: Option<Vec<Play>>,
    dice: u32,
    /// The last few sounds, and when they were played.
    recent: Vec<(Noise, Instant)>,
    /// How long the note about the volume still stays on the screen.
    note: f32,
}

/// The same sound again within this time is left out. When a fight runs twelve times as fast, that's
/// the difference between a fight and a drill.
const TOO_SOON: Duration = Duration::from_millis(45);

impl Speaker {
    /// `file` is where the settings are kept.
    pub fn new(file: Option<PathBuf>) -> Self {
        let settings = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        Self { settings, file, state: State::Closed, heard: None, dice: 1, recent: Vec::new(), note: 0.0 }
    }

    /// Looks for a speaker. Without one the game goes on in silence.
    pub fn open(&mut self) {
        let (orders, inbox) = channel();
        self.state = match device::open(inbox) {
            Err(why) => State::Broken(why),
            Ok(device) => {
                let (wishes, list) = channel::<Play>();
                let mixer = orders.clone();
                // Making a sound takes a few milliseconds, so another thread does it. It keeps what
                // it has made, and the second time is free.
                std::thread::spawn(move || {
                    let mut shelf: HashMap<Noise, Arc<[f32]>> = HashMap::new();
                    for play in list {
                        let samples = shelf.entry(play.noise).or_insert_with(|| play.noise.make().into()).clone();
                        if mixer.send(Order::Play { samples, loud: play.loud, pitch: play.pitch, side: play.side }).is_err() {
                            break;
                        }
                    }
                });
                State::Open { orders, wishes, _device: device }
            }
        };
        self.tell_volume();
    }

    /// Writes down what's played from now on.
    pub fn listen(&mut self) {
        self.heard = Some(Vec::new());
    }

    pub fn heard(&self) -> &[Play] {
        self.heard.as_deref().unwrap_or_default()
    }

    pub fn play(&mut self, play: impl Into<Play>) {
        let mut play = play.into();
        if let Some(heard) = &mut self.heard {
            heard.push(play);
        }
        if !self.settings.on {
            return;
        }
        let State::Open { wishes, .. } = &self.state else { return };
        self.recent.retain(|(_, when)| when.elapsed() < TOO_SOON);
        if self.recent.iter().any(|(noise, _)| *noise == play.noise) {
            return;
        }
        self.recent.push((play.noise, Instant::now()));
        // The same sound twice is a machine. A tiny bit higher or lower each time is a world.
        // Melodies are left alone, or they'd be out of tune.
        if play.noise.varies() {
            self.dice = self.dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            play.pitch *= 0.94 + (self.dice >> 16) as f32 / 65_535.0 * 0.12;
        }
        let _ = wishes.send(play);
    }

    fn tell_volume(&self) {
        if let State::Open { orders, .. } = &self.state {
            // Half as loud to the ear is much less than half to the speaker.
            let part = self.settings.volume as f32 / 10.0;
            let _ = orders.send(Order::Volume(if self.settings.on { part.powf(1.5) } else { 0.0 }));
        }
    }

    fn store(&self) {
        let Some(file) = &self.file else { return };
        if let Some(folder) = file.parent() {
            let _ = std::fs::create_dir_all(folder);
        }
        if let Ok(text) = serde_json::to_string(&self.settings) {
            let _ = std::fs::write(file, text);
        }
    }

    /// On or off.
    pub fn toggle(&mut self) {
        self.settings.on = !self.settings.on;
        self.changed();
    }

    pub fn turn(&mut self, by: i8) {
        self.settings.volume = (self.settings.volume as i8 + by).clamp(1, 10) as u8;
        self.settings.on = true;
        self.changed();
    }

    fn changed(&mut self) {
        self.note = 1.4;
        self.tell_volume();
        self.store();
        self.play(Noise::Pick);
    }

    pub fn tick(&mut self, dt: f32) {
        self.note = (self.note - dt).max(0.0);
    }

    /// What to show on the screen for a moment, right after you changed something.
    pub fn note(&self) -> Option<String> {
        (self.note > 0.0).then(|| format!("sound {}", self.status()))
    }

    /// One short line about it, for the menu.
    pub fn status(&self) -> String {
        match &self.state {
            State::Broken(why) => why.clone(),
            _ if !self.settings.on => "off".into(),
            _ => format!("on, volume {} of 10", self.settings.volume),
        }
    }
}
