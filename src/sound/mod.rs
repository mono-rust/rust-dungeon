//! Sound. The game says what happened, and this makes it heard.
//!
//! - `synth`   makes sounds and voices out of numbers
//! - `noises`  the list of all sounds, and what each one is made of
//! - `things`  which monsters are things that make a sound of their own
//! - `places`  what you hear from far away while you walk around
//! - `band`    the musicians: harp, flute, drums
//! - `song`    the composer: which notes they play
//! - `music`   keeps the music going, and fades from one piece into the next
//! - `mixer`   plays many at once, with an echo
//! - `device`  brings them to the speaker
//!
//! Nothing here may ever stop the game. No speaker, no sound program, a cable that's pulled out:
//! then it's just quiet.

mod band;
mod device;
mod mixer;
mod music;
mod noises;
mod places;
mod song;
mod synth;
pub mod things;

pub use music::Air;
pub use noises::Noise;
pub use places::murmur;
pub use song::Tune;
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

    pub fn side(self, side: f32) -> Self {
        Self { side, ..self }
    }
}

/// What you've set. Kept in its own file, so that a new adventure doesn't get loud again.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub on: bool,
    /// From 1 to 10.
    pub volume: u8,
    /// The same for the music alone.
    pub music_on: bool,
    pub music: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Self { on: true, volume: 7, music_on: true, music: 5 }
    }
}

/// Plays into a list and not into a speaker: each sound and each change of the music, with the second it starts
/// at. That's how to check, or to film, what a whole fight sounds like.
pub fn record(plays: &[(f32, Play)], airs: &[(f32, Option<Air>)], seconds: f32) -> Vec<[f32; 2]> {
    let (send, inbox) = channel();
    let clock = music::Clock::default();
    let mut mixer = mixer::Mixer::new(inbox, RATE, clock.clone());
    let mut composer = music::Composer::new(clock);
    let _ = send.send(Order::Volume(1.0));
    let _ = send.send(Order::Music(part(Settings::default().music)));
    let mut airs = airs.iter().peekable();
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
        let mut orders = Vec::new();
        while let Some((_, air)) = airs.next_if(|(at, _)| *at <= now) {
            orders.extend(composer.change(*air));
        }
        orders.extend(composer.go_on());
        for order in orders {
            let _ = send.send(order);
        }
        let mut piece = [[0.0; 2]; 256];
        mixer.fill(&mut piece);
        out.extend(piece);
    }
    out
}

enum State {
    /// Nobody has asked for a speaker yet. Tests stay like this.
    Closed,
    Open { orders: Sender<Order>, wishes: Sender<Play>, airs: Sender<Option<Air>>, _device: device::Device },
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
    /// How long the note about the volume still stays on the screen, and whether it's about the music.
    note: f32,
    about_music: bool,
    /// What should be in the air, as the screens want it.
    air: Option<Air>,
}

/// Half as loud to the ear is much less than half to the speaker.
fn part(volume: u8) -> f32 {
    (volume as f32 / 10.0).powf(1.5)
}

/// The same sound again within this time is left out. When a fight runs twelve times as fast, that's
/// the difference between a fight and a drill.
const TOO_SOON: Duration = Duration::from_millis(45);

impl Speaker {
    /// `file` is where the settings are kept.
    pub fn new(file: Option<PathBuf>) -> Self {
        let settings = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        Self { settings, file, state: State::Closed, heard: None, dice: 1, recent: Vec::new(), note: 0.0, about_music: false, air: None }
    }

    /// Looks for a speaker. Without one the game goes on in silence.
    pub fn open(&mut self) {
        let (orders, inbox) = channel();
        let clock = music::Clock::default();
        self.state = match device::open(inbox, clock.clone()) {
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
                let (airs, list) = channel();
                let mixer = orders.clone();
                std::thread::spawn(move || music::compose(list, mixer, clock));
                State::Open { orders, wishes, airs, _device: device }
            }
        };
        self.tell_volume();
        self.tell_air();
    }

    /// What should be in the air from now on. Ask as often as you like, it only does something if that's new.
    pub fn air(&mut self, air: Option<Air>) {
        if self.air != air {
            self.air = air;
            self.tell_air();
        }
    }

    pub fn in_the_air(&self) -> Option<Air> {
        self.air
    }

    fn tell_air(&self) {
        if let State::Open { airs, .. } = &self.state {
            // Nobody writes music that nobody hears.
            let _ = airs.send(self.air.filter(|_| self.settings.on && self.settings.music_on));
        }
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
            let _ = orders.send(Order::Volume(if self.settings.on { part(self.settings.volume) } else { 0.0 }));
            let _ = orders.send(Order::Music(if self.settings.music_on { part(self.settings.music) } else { 0.0 }));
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
        self.changed(false);
    }

    /// The music alone, on or off. If everything is off, somebody who asks for music wants to hear it.
    pub fn toggle_music(&mut self) {
        self.settings.music_on = !(self.settings.music_on && self.settings.on);
        self.settings.on |= self.settings.music_on;
        self.changed(true);
    }

    pub fn turn_music(&mut self, by: i8) {
        self.settings.music = (self.settings.music as i8 + by).clamp(1, 10) as u8;
        (self.settings.music_on, self.settings.on) = (true, true);
        self.changed(true);
    }

    pub fn turn(&mut self, by: i8) {
        self.settings.volume = (self.settings.volume as i8 + by).clamp(1, 10) as u8;
        self.settings.on = true;
        self.changed(false);
    }

    fn changed(&mut self, about_music: bool) {
        self.note = 1.4;
        self.about_music = about_music;
        self.tell_volume();
        self.tell_air();
        self.store();
        self.play(Noise::Pick);
    }

    pub fn tick(&mut self, dt: f32) {
        self.note = (self.note - dt).max(0.0);
    }

    /// What to show on the screen for a moment, right after you changed something.
    pub fn note(&self) -> Option<String> {
        (self.note > 0.0).then(|| if self.about_music { format!("music {}", self.music_status()) } else { format!("sound {}", self.status()) })
    }

    /// One short line about it, for the menu.
    pub fn status(&self) -> String {
        match &self.state {
            State::Broken(why) => why.clone(),
            _ if !self.settings.on => "off".into(),
            _ => format!("on, volume {} of 10", self.settings.volume),
        }
    }

    /// The same for the music.
    pub fn music_status(&self) -> String {
        match &self.state {
            State::Broken(why) => why.clone(),
            _ if !self.settings.music_on || !self.settings.on => "off".into(),
            _ => format!("on, volume {} of 10", self.settings.music),
        }
    }
}
