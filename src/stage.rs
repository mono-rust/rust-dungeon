//! The stage: your fighter on the left, the monsters on the right, and everything that happens
//! between them.
//!
//! The screens don't draw a fight themselves. They say what happens ("swing at the first one, for
//! 7"), and this file makes it a movement that takes a moment: run up, swing, hit, run back. Each
//! call answers how long to wait before the next thing should start.
//!
//! Nothing here decides who wins. The rules (`scrap.rs`) and your code (`judge`) do that first,
//! and then the stage plays it back.

use crate::bugs::Crawler;
use crate::casting::{Casting, Spots};
use crate::charm::{self, Charm};
use crate::company::{Company, Heard};
use crate::draught;
use crate::dust::Dust;
use crate::endings::{self, Ending};
use crate::guests::Guests;
use crate::lamps;
use crate::moves::{self, LANDS as LEAP_LANDS, Pose, Style, smooth};
use crate::paint;
use crate::pixels::{Canvas, Place, Rgb, Sprite, mix};
use crate::scene::ZED;
use crate::scenery::{DOOR_HIGH, Scenery};
use crate::shade::{self, Gaze};
use crate::shelves::Shelves;
use crate::station::Station;
use crate::sound::{Mood, Noise, Play, Speaker, Throat, things};
use ratatui::{buffer::Buffer, layout::Rect, style::Color, text::Line};
use std::collections::HashMap;
use std::f32::consts::PI;

/// What your fighter looks like.
#[derive(Debug, Clone)]
pub struct Look {
    pub head: String,
    pub weapon: String,
    pub shield: String,
    /// Something on the head, drawn over it.
    pub hat: Option<String>,
    /// Colours to swap: from the sprite's own to the ones you wear.
    pub colors: Vec<(Rgb, Rgb)>,
    /// Where you are.
    pub scenery: Scenery,
}

impl Look {
    pub fn plain(head: &str) -> Self {
        Self { head: head.into(), weapon: "sword".into(), shield: "shield".into(), hat: None, colors: Vec::new(), scenery: Scenery::default() }
    }

    pub fn repaint(&self, color: Rgb) -> Rgb {
        self.colors.iter().find(|(from, _)| *from == color).map_or(color, |(_, to)| *to)
    }
}

/// How you attack.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum How {
    /// From above, from below, straight ahead, or all the way round.
    Over,
    Under,
    Stab,
    Spin,
    /// Something in this colour flies over there.
    Throw(Rgb),
    /// The same, but it comes from them to you.
    Grab(Rgb),
}

/// What an attack does when it lands.
#[derive(Debug, Clone)]
pub struct Blow {
    pub text: String,
    pub color: Color,
    /// The health that's left, from 0.0 to 1.0.
    pub left: f32,
    /// 0.0 is a tap, 1.0 shakes the walls.
    pub weight: f32,
    /// A shield or a guard stopped it.
    pub stopped: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Act {
    Idle,
    Attack(How, usize),
    /// Holding the shield up, waiting for it.
    Brace,
    Hurt,
    Cheer,
    Down,
}

/// Seconds: when an attack lands, and when it's over.
const LANDS: f32 = 0.30;
const OVER: f32 = 0.62;
/// What feet kick up.
const DUST: Rgb = (176, 158, 156);
/// The light of code that compiles.
const CODE_LIGHT: Rgb = (142, 236, 244);
/// Your hand when you hold the blade up, seen from the shoulder.
const HIGH: (f32, f32) = (1.5, -3.5);
/// From your feet to your neck.
const HERO_NECK: f32 = 8.0;

struct Hero {
    act: Act,
    t: f32,
    /// Where it ran from, as a part of the way to the foe.
    from: f32,
    way: f32,
    blow: Option<Blow>,
    flash: f32,
    push: f32,
    health: f32,
    shown: f32,
    /// How much guard is up, from 0.0 to 1.0. Shows as a shimmer.
    guard: f32,
}

pub struct FoeActor {
    pub sprite: String,
    leap: Option<(f32, Option<Blow>)>,
    flash: f32,
    push: f32,
    crumble: f32,
    /// It walks off to the right, and this is how far it is.
    walk: f32,
    windup: f32,
    calm: f32,
    guard: f32,
    /// How it comes at you this time, and how often it has.
    style: Style,
    /// You've ducked, so it goes over your head.
    above: bool,
    attacks: usize,
    /// The name its voice comes from. That stays, even if its picture changes.
    voice: String,
    pub health: f32,
    pub shown: f32,
    /// Width and height of its picture, in pixels before it's made bigger.
    wide: f32,
    tall: f32,
    /// Where smoke comes out of it, from its middle. Only few need that.
    chimney: f32,
    /// If it doesn't give up like it usually does.
    own_ending: Option<Ending>,
}

struct Spark {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
    life: f32,
    color: Rgb,
    heavy: bool,
}

/// Something round that drifts from the monster towards you, with a number in it.
struct Bubble {
    id: i32,
    size: i32,
    /// How many rounds until it bursts. The fewer, the closer it is.
    wait: i32,
    /// Where it is: 0 is right in front of you, 1 is at the monster. And how high.
    way: f32,
    high: f32,
}

/// A number or a word that floats up. `foe` says over whose head.
struct Float {
    foe: Option<usize>,
    text: String,
    color: Color,
    age: f32,
}

pub struct Stage {
    pub look: Look,
    /// Holds the shield in front instead of on the back, for when you want to see it.
    pub shows_shield: bool,
    hero: Hero,
    pub foes: Vec<FoeActor>,
    sparks: Vec<Spark>,
    floats: Vec<Float>,
    bubbles: Vec<Bubble>,
    dust: Dust,
    /// The Rust word that you're using right now, as a picture.
    charm: Option<Charm>,
    /// Your code on its way into your blade, while the compiler reads it.
    casting: Option<Casting>,
    /// What crawled out of code that didn't compile.
    bug: Option<Crawler>,
    /// How much of your code's light is in the blade, from 0.0 to 1.0.
    charge: f32,
    /// In a theatre: where the big light points, as a part of the width.
    spot: f32,
    /// In a hotel: whoever can't sleep because of you.
    guests: Guests,
    shelves: Shelves,
    /// In a station: trains that don't stop, and pigeons.
    station: Station,
    /// How far you are between two beats of your heart, from 0.0 to 1.0, and in your breath.
    beat: f32,
    breath: f32,
    shake: f32,
    /// A hit stops time for a blink. You don't see it, but you feel it.
    freeze: f32,
    clock: f32,
    swings: usize,
    dice: u32,
    /// While you write: what the monster does in the meantime.
    company: Option<Company>,
    /// Sounds that are on their way: in how many seconds, and which.
    noises: Vec<(f32, Play)>,
    /// The size of the picture when it was last drawn, to know where things are.
    size: (f32, f32, f32),
}

impl Stage {
    pub fn new(look: Look, foes: &[&str]) -> Self {
        Self {
            look,
            shows_shield: false,
            hero: Hero { act: Act::Idle, t: 0.0, from: 0.0, way: 0.0, blow: None, flash: 0.0, push: 0.0, health: 1.0, shown: 1.0, guard: 0.0 },
            foes: foes.iter().map(|s| FoeActor::new(s)).collect(),
            sparks: Vec::new(),
            floats: Vec::new(),
            bubbles: Vec::new(),
            dust: Dust::default(),
            charm: None,
            casting: None,
            bug: None,
            charge: 0.0,
            spot: 0.5,
            guests: Guests::default(),
            shelves: Shelves::default(),
            station: Station::default(),
            beat: 0.0,
            breath: 0.0,
            shake: 0.0,
            freeze: 0.0,
            clock: 0.0,
            swings: 0,
            dice: 7,
            company: None,
            noises: Vec::new(),
            size: (80.0, 24.0, 1.0),
        }
    }

    // Sounds. The stage only writes down what should be heard. The screen passes it on.

    /// Gives every sound that's due to the speaker.
    pub fn sing(&mut self, speaker: &mut Speaker) {
        self.noises.retain(|(wait, play)| {
            if *wait <= 0.0 {
                speaker.play(*play);
            }
            *wait > 0.0
        });
    }

    /// Forgets all sounds that are still on their way.
    pub fn hush(&mut self) {
        self.noises.clear();
    }

    /// You're on the left and they're on the right, and that's where the sounds come from too.
    fn noise(&mut self, wait: f32, play: impl Into<Play>, side: f32) {
        self.noises.push((wait, Play { side, ..play.into() }));
    }

    /// Everybody has their own voice. A thing on the anvil has none.
    fn foe_says(&mut self, wait: f32, foe: usize, mood: Mood) {
        let foe = &self.foes[foe];
        if foe.voice != "anvil" {
            let throat = Throat::of(&foe.voice, foe.wide > 18.0);
            // A kettle whistles first, and speaks then.
            let thing = things::of(&foe.voice).filter(|_| matches!(mood, Mood::Hello | Mood::Attack));
            let late = if thing.is_some() { 0.14 } else { 0.0 };
            if let Some(thing) = thing {
                self.noise(wait, thing, 0.45);
            }
            self.noise(wait + late, Noise::Voice(throat, mood), 0.45);
        }
    }

    /// That was loud. In a hotel somebody minds, and in a storeroom something falls down.
    fn wakes(&mut self, weight: f32) {
        let (hotel, store) = (self.look.scenery.is_hotel(), self.look.scenery.is_storeroom());
        let mill = self.look.scenery.is_mill();
        if weight >= 0.4
            && self.look.scenery.is_station()
            && let Some(play) = self.station.scare()
        {
            self.noise(0.05, play, 0.0);
        }
        if weight < 0.4 || !(hotel || store || mill) {
            return;
        }
        let (wide, scale) = (self.size.0, self.size.2);
        let mut hidden = vec![self.hero_home() / scale];
        hidden.extend((0..self.foes.len()).filter(|i| !self.is_dead(*i)).map(|i| self.foe_home(i) / scale));
        if hotel {
            self.guests.wake(wide / scale, &hidden);
        } else {
            self.shelves.shake(wide / scale, self.ground() / scale * 0.8, &hidden, mill);
        }
    }

    pub fn foe_says_hello(&mut self) {
        if !self.foes.is_empty() {
            self.foe_says(0.25, 0, Mood::Hello);
        }
    }

    // While you write.

    /// You've pressed a key.
    pub fn you_type(&mut self) {
        if self.company.get_or_insert_default().key() && self.foe_is_somebody() {
            self.over_foe(0, "!", paint::GOLD);
        }
        if let Some(bug) = &mut self.bug {
            bug.hurry();
        }
        // You write in the air with your blade, and it leaves a bit of light there.
        let (angle, reach) = self.scribble();
        let (scale, side) = (self.size.2, self.part() - 0.5);
        let x = self.hero_home() + (5.0 + reach + angle.cos() * 11.0) * scale;
        let y = self.ground() + (-4.0 + angle.sin() * 11.0) * scale;
        self.sparks.push(Spark { x, y, vx: side * 14.0 * scale, vy: -6.0 * scale, age: 0.0, life: 0.55, color: (150, 226, 236), heavy: false });
    }

    /// The compiler starts to read, and your code comes flying.
    pub fn cast(&mut self, code: &str) {
        self.casting = Some(Casting::new(code));
    }

    /// It compiles. All of it is in your blade now, and there it stays until you've won.
    pub fn code_accepted(&mut self) {
        if let Some(casting) = &mut self.casting {
            casting.ends(true);
            self.noise(0.18, Noise::Spark.loud(0.7).pitch(1.3), -0.4);
        }
    }

    /// Your code doesn't compile.
    pub fn code_refused(&mut self) {
        self.company.get_or_insert_default().refused();
        if let Some(casting) = &mut self.casting {
            casting.ends(false);
            self.noise(0.42, Noise::Rattle.loud(0.4).pitch(1.4), -0.4);
        }
    }

    /// The bug of this error gets out, and up the wall. If it's a new one, it goes into a jar.
    pub fn bug(&mut self, code: &str, new: bool) {
        self.bug = Some(Crawler::new(code, new, self.size.1 / self.size.2));
    }

    /// Nothing happens for `dt` seconds. That's hard for a monster.
    pub fn wait_for_you(&mut self, dt: f32) {
        let heard = self.company.get_or_insert_default().tick(dt);
        if !self.foe_is_somebody() {
            return;
        }
        match heard {
            Some(Heard::Says(mood, loud)) => {
                let throat = Throat::of(&self.foes[0].voice, self.foes[0].wide > 18.0);
                self.noise(0.0, Noise::Voice(throat, mood).loud(loud), 0.45);
            }
            Some(Heard::Snores) => self.noise(0.0, Noise::Snore.loud(0.3), 0.45),
            None => {}
        }
    }

    /// Now it's serious. Everybody pays attention.
    pub fn to_arms(&mut self) {
        self.company = None;
    }

    fn foe_is_somebody(&self) -> bool {
        self.foes.first().is_some_and(|f| f.voice != "anvil")
    }

    /// How you hold your blade while you write with it: its angle, and how far your hand has moved.
    fn scribble(&self) -> (f32, f32) {
        let Some(company) = &self.company else { return (-1.05, 0.0) };
        let fades = 1.0 - (company.still() / 0.7).min(1.0);
        let turn = [0.0, -0.3, 0.22, -0.16, 0.34, 0.1, -0.24][company.keys % 7];
        (-1.05 + turn * fades, [0.0, 0.8, -0.5, 1.0, -0.8, 0.4][company.keys % 6] * fades)
    }

    fn hero_says(&mut self, wait: f32, mood: Mood) {
        let throat = Throat { who: if self.look.head.ends_with("him") { 10 } else { 24 }, deep: false };
        self.noise(wait, Noise::Voice(throat, mood).loud(0.6), -0.45);
    }

    // What can happen.

    /// The next ordinary swing: from above, from below, from above...
    pub fn next_swing(&mut self) -> How {
        self.swings += 1;
        [How::Over, How::Under, How::Stab][self.swings % 3]
    }

    /// You make a move that Rust has a word for.
    pub fn charm(&mut self, id: &str, word: &str, foe: usize, strong: bool) {
        self.charm = Some(Charm::new(id, word, foe, strong));
    }

    pub fn attack(&mut self, foe: usize, how: How, blow: Blow) -> f32 {
        // Whatever the last blow was still going to do, it does now.
        self.land_hero_blow();
        let act = &mut self.hero;
        act.from = act.way;
        (act.act, act.t, act.blow) = (Act::Attack(how, foe), 0.0, Some(blow));
        // Already standing there? Then the next one comes quicker.
        if act.from > 0.5 && !matches!(how, How::Throw(_) | How::Grab(_)) {
            act.t = 0.12;
        }
        let start = act.t;
        let noise = match how {
            How::Over | How::Under => Noise::Swing,
            How::Stab => Noise::Stab,
            How::Spin => Noise::Spin,
            How::Throw(_) => Noise::Throw,
            How::Grab(_) => Noise::Grab,
        };
        if !matches!(how, How::Throw(_) | How::Grab(_)) && start == 0.0 {
            self.noise(0.0, Noise::Step(0), -0.4);
            self.noise(0.09, Noise::Step(1), -0.1);
        }
        self.noise(if matches!(how, How::Throw(_) | How::Grab(_)) { 0.08 } else { 0.15 - start }, noise, 0.0);
        OVER - 0.12 - start
    }

    pub fn foe_attacks(&mut self, foe: usize, blow: Blow) -> f32 {
        self.land_hero_blow();
        let stopped = blow.stopped;
        if stopped {
            (self.hero.act, self.hero.t) = (Act::Brace, 0.0);
        }
        self.foes[foe].windup = 0.0;
        self.foes[foe].leap = Some((0.0, Some(blow)));
        let it = &mut self.foes[foe];
        it.style = match it.sprite.as_str() {
            // With its mouth open there's only one thing it can do.
            "dragon-fire" => Style::Breathe,
            "dragon" if stopped => Style::Puff,
            _ => moves::style(&it.voice, it.wide, it.attacks),
        };
        it.above = stopped;
        it.attacks += 1;
        let (style, over) = (it.style, moves::over(it.style));
        self.foe_says(0.12, foe, Mood::Attack);
        match style {
            Style::Spit => self.noise(0.2, Noise::Throw.loud(0.9).pitch(0.7), 0.4),
            Style::Breathe => {
                self.noise(0.2, Noise::Fire.loud(1.6).pitch(0.7), 0.3);
                self.noise(0.42, Noise::Fire.loud(1.4).pitch(0.55), 0.0);
                return over - 0.08;
            }
            Style::Puff => {
                self.noise(0.25, Noise::Fizzle.loud(0.6).pitch(1.2), 0.3);
                return over - 0.08;
            }
            _ => {}
        }
        self.noise(over - 0.05, Noise::Land.loud(0.6), 0.4);
        over - 0.08
    }

    pub fn guard(&mut self, amount: f32) {
        if amount > self.hero.guard {
            self.noise(0.0, Noise::Guard, -0.4);
        }
        if amount > self.hero.guard && matches!(self.hero.act, Act::Idle) {
            (self.hero.act, self.hero.t) = (Act::Brace, 0.0);
        }
        self.hero.guard = amount.clamp(0.0, 1.0);
    }

    pub fn foe_guards(&mut self, foe: usize, amount: f32) -> f32 {
        let amount = amount.clamp(0.0, 1.0);
        if amount > self.foes[foe].guard {
            self.noise(0.0, Noise::Guard.loud(0.9).pitch(0.75), 0.4);
        }
        self.foes[foe].guard = amount;
        0.35
    }

    pub fn foe_winds_up(&mut self, foe: usize) -> f32 {
        self.foes[foe].windup = 0.01;
        self.noise(0.0, Noise::WindUp, 0.4);
        0.5
    }

    pub fn foe_rests(&mut self, foe: usize) -> f32 {
        self.foes[foe].calm = 1.0;
        self.foe_says(0.0, foe, Mood::Rest);
        0.4
    }

    /// When it gives up, it won't leave this time. It's tired, and there are pillows.
    pub fn will_stay(&mut self, foe: usize) {
        self.foes[foe].own_ending = Some(Ending::Rests);
    }

    /// How many seconds it needs for that.
    pub fn leaving(&self, foe: usize) -> f32 {
        endings::seconds(self.foes[foe].ending())
    }

    /// It gives up, in its own way. See `endings.rs`.
    pub fn foe_dies(&mut self, foe: usize, sprites: &HashMap<String, Sprite>) -> f32 {
        self.land_hero_blow();
        self.foes[foe].crumble = 0.01;
        self.foes[foe].health = 0.0;
        self.foe_says(0.08, foe, Mood::Bye);
        let ending = self.foes[foe].ending();
        for (at, play) in endings::noises(ending) {
            self.noise(at, play, 0.4);
        }
        // Whatever bursts ends as pieces in its own colours. If that's later, they wait for it.
        let (x, scale) = (self.foe_home(foe), self.size.2);
        if let Some(sprite) = sprites.get(&self.foes[foe].sprite) {
            self.dust.flare(0.8, x, sprite.main);
            let wait = endings::bang(ending).map(|part| part * endings::seconds(ending));
            if wait == Some(0.0) {
                let middle = (x, self.ground() - sprite.height as f32 * 0.45 * scale);
                self.dust.poof(middle, sprite.width as f32 * scale, sprite.main, scale);
            }
            let pieces = match ending {
                Ending::Crumbles | Ending::Pops | Ending::Spins => 70,
                _ => 0,
            };
            for _ in 0..pieces {
                let (px, py) = (self.roll(sprite.width as u32) as i32, self.roll(sprite.height as u32) as i32);
                if let Some(color) = sprite.at(px, py) {
                    let (across, up) = ((px as f32 - sprite.width as f32 / 2.0) * scale, (sprite.height as i32 - py) as f32 * scale);
                    let (vx, vy) = match ending {
                        // From the middle, in all directions.
                        Ending::Pops | Ending::Spins => (across * 4.0, -(up - sprite.height as f32 * 0.4 * scale) * 3.0 - 10.0 * scale),
                        _ => ((self.part() - 0.4) * 34.0 * scale, -(self.part() * 26.0 + 4.0) * scale),
                    };
                    let life = 0.7 + self.part() * 0.6;
                    self.sparks.push(Spark { x: x + across, y: self.ground() - up, vx, vy, age: -wait.unwrap_or(0.0), life, color, heavy: true });
                }
            }
        }
        // Nobody has to wait until the last one is out of sight.
        endings::seconds(ending).min(0.7)
    }

    /// It has somewhere else to be.
    pub fn foe_leaves(&mut self, foe: usize) -> f32 {
        self.foes[foe].walk = 0.01;
        self.foe_says(0.0, foe, Mood::Bye);
        1.1
    }

    pub fn foe_splits(&mut self, foe: usize) -> f32 {
        let mut half = FoeActor::new(&self.foes[foe].sprite);
        (half.health, half.shown, half.flash) = (self.foes[foe].health, self.foes[foe].health, 1.0);
        self.foes[foe].flash = 1.0;
        self.foes.push(half);
        self.noise(0.0, Noise::Split, 0.4);
        0.5
    }

    /// Something hits you, without anybody jumping at you.
    pub fn splash(&mut self, blow: Blow) -> f32 {
        self.land_hero_blow();
        self.hero_is_hit(blow);
        0.5
    }

    /// The bubbles that are in the air now: (its number, how big, how many rounds it lasts).
    /// New ones come out of the monster, and those that aren't in the list any more burst.
    pub fn set_bubbles(&mut self, all: &[(i32, i32, i32)]) {
        let gone: Vec<(f32, f32)> =
            self.bubbles.iter().filter(|b| !all.iter().any(|(id, ..)| *id == b.id)).map(|b| self.bubble_place(b)).collect();
        if !gone.is_empty() {
            self.noise(0.0, Noise::Pop, 0.0);
        }
        if all.iter().any(|(id, ..)| !self.bubbles.iter().any(|b| b.id == *id)) {
            self.noise(0.1, Noise::Pop.loud(0.5).pitch(0.6), 0.3);
        }
        for (x, y) in gone {
            self.burst(x, y, 14, &[(143, 176, 74), (244, 239, 226), (248, 218, 90)]);
        }
        let old = std::mem::take(&mut self.bubbles);
        self.bubbles = all
            .iter()
            .map(|&(id, size, wait)| match old.iter().find(|b| b.id == id) {
                Some(b) => Bubble { id, size, wait, way: b.way, high: b.high },
                None => Bubble { id, size, wait, way: 1.0, high: 12.0 },
            })
            .collect();
    }

    fn bubble_place(&self, bubble: &Bubble) -> (f32, f32) {
        let scale = self.size.2;
        let near = self.hero_home() + 9.0 * scale;
        let far = self.foes.first().map_or(self.size.0, |f| self.foe_home(0) - (f.wide / 2.0 + 1.0) * scale);
        let wave = (self.clock * 2.0 + bubble.id as f32 * 1.9).sin() * 0.7;
        (near + (far - near).max(0.0) * bubble.way, self.ground() - (bubble.high + wave) * scale)
    }

    /// Shards jump out of whoever fell last, and come to you.
    pub fn shards(&mut self, count: usize) {
        let last = self.foes.iter().position(|f| f.crumble > 0.0 && f.crumble < 1.0).unwrap_or(0);
        if last < self.foes.len() {
            let from = (self.foe_home(last), self.ground() - 6.0 * self.size.2);
            self.dust.gems(count, from, self.size.2);
        }
    }

    pub fn cheer(&mut self) {
        self.land_hero_blow();
        self.hero_says(0.1, Mood::Hello);
        (self.hero.act, self.hero.t) = (Act::Cheer, 0.0);
        if self.look.scenery.is_stage() {
            self.applaud();
        }
        if self.look.scenery.is_hotel() {
            self.guests.wake_all(self.size.0 / self.size.2);
        }
    }

    /// They clap, and somebody throws flowers.
    fn applaud(&mut self) {
        self.noise(0.25, Noise::Applause, 0.0);
        let (x, h, scale) = (self.hero_home(), self.size.1, self.size.2);
        for i in 0..34 {
            let color = [(226, 74, 82), (246, 236, 226), (244, 150, 170), (116, 176, 92)][i % 4];
            let (side, up, more) = ((self.part() - 0.4) * 34.0 * scale, self.part() * h * 1.6, self.part());
            self.sparks.push(Spark { x: x + side, y: -up, vx: -side * 0.12, vy: 18.0 * scale, age: 0.0, life: 2.6 + more, color, heavy: true });
        }
    }

    pub fn go_down(&mut self) {
        self.land_hero_blow();
        // Whoever presses a key to go faster gets here before the last blow does. It still counts, or it would
        // land later and put you back on your feet.
        let late: Vec<Blow> = self.foes.iter_mut().filter_map(|f| f.leap.as_mut()?.1.take()).collect();
        for blow in late {
            self.hero_is_hit(blow);
        }
        self.noise(0.0, Noise::Land, -0.4);
        self.noise(0.25, Noise::Down, 0.0);
        (self.hero.act, self.hero.t) = (Act::Down, 0.0);
    }

    pub fn stand_up(&mut self) {
        (self.hero.act, self.hero.t) = (Act::Idle, 0.0);
    }

    pub fn is_dead(&self, foe: usize) -> bool {
        self.foes[foe].crumble > 0.0 || self.foes[foe].walk > 0.0
    }

    pub fn set_hero_health(&mut self, part: f32) {
        self.hero.health = part;
    }

    /// How close you are to falling over, from 0.0 to 1.0. As long as you have a third of your health, it's nothing.
    fn danger(&self) -> f32 {
        let over = matches!(self.hero.act, Act::Cheer | Act::Down) || self.hero.health <= 0.0 || (0..self.foes.len()).all(|i| self.is_dead(i));
        if over { 0.0 } else { smooth(((0.36 - self.hero.shown) / 0.2).clamp(0.0, 1.0)) }
    }

    /// The same for the music, in three steps.
    pub fn dread(&self) -> f32 {
        (self.danger() * 2.0).round() / 2.0 * 0.85
    }

    pub fn hero_health(&self) -> f32 {
        self.hero.shown
    }

    pub fn over_hero(&mut self, text: impl Into<String>, color: Color) {
        self.floats.push(Float { foe: None, text: text.into(), color, age: 0.0 });
    }

    pub fn over_foe(&mut self, foe: usize, text: impl Into<String>, color: Color) {
        self.floats.push(Float { foe: Some(foe), text: text.into(), color, age: 0.0 });
    }

    // Time.

    pub fn tick(&mut self, dt: f32) {
        self.clock += dt;
        for (wait, _) in &mut self.noises {
            *wait -= dt;
        }
        self.tick_heart(dt);
        let scenery = self.look.scenery;
        let (wide, high) = (self.size.0 / self.size.2, self.size.1 / self.size.2 - 2.0);
        if let Some(part) = draught::drips(scenery.wall, wide, high, self.clock - dt, self.clock) {
            self.noise(0.0, Noise::Drip.loud(0.35), part - 0.5);
        }
        let ease = (dt * 9.0).min(1.0);
        self.hero.shown += (self.hero.health - self.hero.shown) * ease;
        for foe in &mut self.foes {
            foe.shown += (foe.health - foe.shown) * ease;
        }
        self.shake = (self.shake - dt * 3.5).max(0.0);
        for hard in self.shelves.tick(dt) {
            self.noise(0.0, Noise::Land.loud(0.25 + hard * 0.45).pitch(1.7 - hard * 0.5), 0.2);
        }
        let (doors, voices) = self.guests.tick(dt);
        if doors > 0 {
            self.noise(0.0, Noise::Creak.loud(0.5), 0.0);
        }
        for i in 0..voices.min(3) {
            self.noise(0.0, Noise::Hush.loud(0.8).pitch(1.0 - i as f32 * 0.12), i as f32 * 0.4 - 0.4);
        }
        if self.look.scenery.is_station() {
            for play in self.station.tick(dt, wide) {
                self.noises.push((0.0, play));
            }
        }
        for f in &mut self.floats {
            f.age += dt;
        }
        if let Some(charm) = &mut self.charm {
            charm.t += dt;
        }
        self.charm.take_if(|c| c.t >= charm::GONE);
        self.tick_casting(dt);
        if let Some(play) = self.bug.as_mut().and_then(|b| b.tick(dt)) {
            self.noise(0.0, play, 0.1);
        }
        let above = self.size.1 / self.size.2;
        self.bug.take_if(|b| b.is_gone(above));
        self.floats.retain(|f| f.age < 1.0);
        if self.freeze > 0.0 {
            self.freeze -= dt;
            return;
        }
        let scale = self.size.2;
        self.follow(dt);
        if self.dust.tick(dt, scale) > 0 {
            self.noise(0.0, Noise::Shard.loud(0.7), -0.3);
            self.hero.flash = self.hero.flash.max(0.25);
        }
        // Now and then something glowing rises from a torch.
        for torch in self.torches() {
            if lamps::burns(self.look.scenery.wall) && self.part() < dt * 3.0 {
                self.dust.ember((torch.0, torch.1 - 2.0 * scale));
            }
        }
        for s in &mut self.sparks {
            s.age += dt;
            // Below zero it's still part of whoever is about to burst.
            if s.age < 0.0 {
                continue;
            }
            s.x += s.vx * dt;
            s.y += s.vy * dt;
            s.vy += if s.heavy { 90.0 } else { 40.0 } * dt * self.size.2;
            if s.heavy && s.y > self.size.1 - 1.0 {
                (s.y, s.vy, s.vx) = (self.size.1 - 1.0, 0.0, s.vx * 0.5);
            }
        }
        self.sparks.retain(|s| s.age < s.life);
        for i in 0..self.bubbles.len() {
            let wait = self.bubbles[i].wait;
            let below = self.bubbles[..i].iter().filter(|b| b.wait == wait).count();
            let (way, high) = (((wait - 1) as f32 / 3.0).clamp(0.0, 1.0), 5.0 + below as f32 * 8.0);
            let ease = (dt * 5.0).min(1.0);
            let b = &mut self.bubbles[i];
            b.way += (way - b.way) * ease;
            b.high += (high - b.high) * ease;
        }
        self.tick_hero(dt);
        for i in 0..self.foes.len() {
            self.tick_foe(i, dt);
        }
    }

    /// When it gets serious, you breathe faster, and you hear your own heart.
    fn tick_heart(&mut self, dt: f32) {
        let danger = self.danger();
        self.breath += dt * (2.2 + 2.6 * danger);
        if danger == 0.0 {
            self.beat = 0.0;
            return;
        }
        if self.beat == 0.0 {
            self.noise(0.0, Noise::Heart.loud(0.5 + 0.5 * danger), -0.2);
        }
        self.beat += dt / (1.15 - 0.35 * danger);
        if self.beat >= 1.0 {
            self.beat = 0.0;
        }
    }

    fn tick_casting(&mut self, dt: f32) {
        // After the last hit there's nobody left who needs it.
        if self.foes.iter().all(|f| f.crumble > 0.0 || f.walk > 0.0) {
            self.charge = (self.charge - dt * 1.2).max(0.0);
        }
        let Some(casting) = &mut self.casting else { return };
        let play = casting.tick(dt);
        self.charge = casting.charge();
        if casting.is_over() {
            self.casting = None;
        }
        if let Some(play) = play {
            self.noise(0.0, play, -0.3);
        }
    }

    /// The big light goes to whoever does something, and rests on the monster in between.
    fn follow(&mut self, dt: f32) {
        let mine = matches!(self.hero.act, Act::Attack(..) | Act::Cheer | Act::Hurt);
        let its = self.foes.iter().position(|f| f.leap.is_some() || f.windup > 0.0).or(self.foes.iter().position(|f| f.crumble == 0.0 && f.walk == 0.0));
        let to = match its {
            Some(i) if !mine => self.foe_home(i),
            Some(i) if matches!(self.hero.act, Act::Attack(..)) => (self.hero_home() + self.foe_home(i)) / 2.0,
            _ => self.hero_home(),
        };
        self.spot += (to / self.size.0.max(1.0) - self.spot) * (dt * 5.0).min(1.0);
    }

    fn tick_hero(&mut self, dt: f32) {
        self.hero.flash = (self.hero.flash - dt * 4.5).max(0.0);
        self.hero.push *= 1.0 - (dt * 8.0).min(1.0);
        let before = self.hero.t;
        self.hero.t += dt;
        let t = self.hero.t;
        match self.hero.act {
            Act::Attack(how, _) => {
                let runs = !matches!(how, How::Throw(_) | How::Grab(_));
                let from = self.hero.from;
                self.hero.way = match t {
                    _ if !runs => from * (1.0 - smooth(t / 0.2)),
                    t if t < 0.2 => from + (1.0 - from) * smooth(t / 0.2),
                    t if t < LANDS + 0.06 => 1.0,
                    t => 1.0 - smooth((t - LANDS - 0.06) / (OVER - LANDS - 0.06)),
                };
                if runs && before < 0.05 && t >= 0.05 {
                    let heel = (self.hero_home() - 3.0 * self.size.2, self.ground());
                    self.dust.puff(heel, 5, DUST, self.size.2);
                }
                if before < LANDS && t >= LANDS {
                    self.land_hero_blow();
                }
                if t >= OVER {
                    (self.hero.act, self.hero.t, self.hero.way) = (Act::Idle, 0.0, 0.0);
                }
            }
            Act::Brace if t > 0.75 => (self.hero.act, self.hero.t) = (Act::Idle, 0.0),
            Act::Hurt if t > 0.4 => (self.hero.act, self.hero.t) = (Act::Idle, 0.0),
            _ => self.hero.way *= 1.0 - (dt * 10.0).min(1.0),
        }
    }

    /// Further on its way out, if it's on its way out.
    fn tick_ending(&mut self, i: usize, dt: f32) {
        let foe = &mut self.foes[i];
        if foe.crumble == 0.0 || foe.crumble >= 1.0 {
            return;
        }
        let ending = foe.ending();
        let before = foe.crumble;
        foe.crumble = (foe.crumble + dt / endings::seconds(ending)).min(1.0);
        let (now, wide) = (foe.crumble, foe.wide);
        if ending == Ending::Departs && (before * 14.0) as i32 != (now * 14.0) as i32 {
            // One cloud for every stroke, from wherever it is by now.
            let (scale, home) = (self.size.2, self.foe_home(i));
            let near = self.hero_home() + (5.0 + wide * 0.4) * scale;
            let x = home + (near - home) * endings::going(ending, now).0.way;
            let top = self.ground() - self.foes[i].tall * scale;
            if self.foes[i].voice == "delay" {
                self.dust.puff((x + self.foes[i].chimney * scale, top), 3, (226, 226, 236), scale);
            }
            self.dust.puff((x + wide * 0.3 * scale, self.ground()), 2, (200, 204, 218), scale);
        }
        if ending == Ending::Topples && endings::bang(ending).is_some_and(|at| before < at && now >= at) {
            // Something this stiff makes the ground shake.
            let (x, scale) = (self.foe_home(i), self.size.2);
            self.shake = self.shake.max(0.5);
            for side in [2.0, 9.0, 16.0] {
                self.dust.puff((x + side * scale, self.ground()), 5, DUST, scale);
            }
        }
    }

    /// Some of them run on steam. It gets less with every blow, until there's hardly any left.
    fn tick_steam(&mut self, i: usize, dt: f32) {
        let foe = &self.foes[i];
        if foe.voice != "delay" || foe.crumble > 0.0 || foe.leap.is_some() {
            return;
        }
        let wait = 0.5 + (1.0 - foe.shown) * 1.1;
        if (self.clock / wait) as i32 != ((self.clock - dt) / wait) as i32 {
            let scale = self.size.2;
            let at = (self.foe_home(i) + foe.chimney * scale, self.ground() - foe.tall * scale);
            self.dust.puff(at, 2, (214, 216, 230), scale);
        }
    }

    fn tick_foe(&mut self, i: usize, dt: f32) {
        self.tick_ending(i, dt);
        self.tick_steam(i, dt);
        let foe = &mut self.foes[i];
        foe.flash = (foe.flash - dt * 4.5).max(0.0);
        foe.push *= 1.0 - (dt * 8.0).min(1.0);
        foe.calm = (foe.calm - dt).max(0.0);
        if foe.windup > 0.0 {
            foe.windup += dt;
        }
        if foe.walk > 0.0 {
            foe.walk = (foe.walk + dt * 0.9).min(1.0);
        }
        let Some((t, blow)) = &mut foe.leap else { return };
        let before = *t;
        *t += dt;
        let lands = moves::lands(foe.style);
        let (now, blow) = (*t, if before < lands && *t >= lands { blow.take() } else { None });
        if now >= moves::over(foe.style) {
            foe.leap = None;
        }
        let (style, scale) = (foe.style, self.size.2);
        let there = (self.hero_home() + 7.0 * scale, self.ground());
        match style {
            Style::Stomp if blow.is_some() => {
                self.dust.puff(there, 8, DUST, scale);
                self.shake = self.shake.max(0.45);
                self.wakes(1.0);
            }
            Style::Breathe if (0.24..0.9).contains(&now) => {
                // The whole room is orange for a moment.
                self.dust.flare(0.5, there.0, (255, 150, 60));
                self.shake = self.shake.max(0.12);
                if blow.is_some() {
                    self.dust.puff((there.0 - 7.0 * scale, there.1 - 14.0 * scale), 7, (70, 60, 70), scale);
                    self.wakes(1.0);
                }
            }
            Style::Charge | Style::Roll if before < 0.22 && now >= 0.22 => self.dust.puff((self.foe_home(i), self.ground()), 4, DUST, scale),
            _ => {}
        }
        if let Some(blow) = blow {
            self.hero_is_hit(blow);
        }
    }

    fn hero_is_hit(&mut self, blow: Blow) {
        self.shake = self.shake.max(blow.weight * 0.6);
        self.freeze = 0.03 + blow.weight * 0.05;
        self.hero.health = blow.left;
        let (x, y) = (self.hero_home() + 5.0 * self.size.2, self.ground() - 8.0 * self.size.2);
        self.wakes(blow.weight);
        let color = if blow.stopped { (123, 228, 228) } else { (240, 96, 76) };
        self.dust.star((x, y), (6.0 + blow.weight * 5.0) * self.size.2, color);
        self.dust.flare(0.35 + blow.weight * 0.4, x, color);
        if blow.stopped {
            self.hero.push = -1.5;
            self.noise(0.0, Noise::Clang, -0.3);
            self.burst(x, y, 12, &[(123, 228, 228), (244, 239, 226)]);
        } else {
            self.hero.flash = 1.0;
            self.hero.push = -3.0 - blow.weight * 3.0;
            (self.hero.act, self.hero.t) = (Act::Hurt, 0.0);
            self.noise(0.0, Noise::Hurt.loud(0.6 + blow.weight * 0.4), -0.3);
            self.hero_says(0.05, Mood::Ouch);
            self.burst(x, y, 10, &[(224, 82, 77), (242, 145, 61)]);
        }
        self.over_hero(blow.text, blow.color);
    }

    fn land_hero_blow(&mut self) {
        let Act::Attack(how, i) = self.hero.act else { return };
        let Some(blow) = self.hero.blow.take() else { return };
        let (x, y) = (self.foe_home(i) - 5.0 * self.size.2, self.ground() - 8.0 * self.size.2);
        if how == How::Grab((0, 0, 0)) || matches!(how, How::Grab(_)) {
            self.hero.flash = 0.4;
        } else {
            self.foes[i].flash = if blow.stopped { 0.2 } else { 1.0 };
            self.foes[i].push = if blow.stopped { 1.0 } else { 2.0 + blow.weight * 4.0 };
            self.shake = self.shake.max(blow.weight * 0.5);
            self.wakes(blow.weight);
            self.freeze = 0.03 + blow.weight * 0.06;
            let colors: &[Rgb] = match how {
                _ if blow.stopped => &[(154, 164, 189), (244, 239, 226)],
                How::Throw(c) => &[c, (244, 239, 226)],
                _ => &[(248, 218, 90), (244, 239, 226), (242, 145, 61)],
            };
            let noise = match blow.weight {
                _ if self.foes[i].voice == "anvil" => Noise::Anvil.loud(0.3 + blow.weight * 0.7).pitch(1.15 - blow.weight * 0.3),
                _ if blow.stopped => Noise::Clang.loud(0.8),
                w if w >= 0.62 => Noise::HeavyHit.loud(0.5 + w * 0.5),
                w => Noise::Hit.loud(0.55 + w * 0.6),
            };
            self.noise(0.0, noise, 0.3);
            if !blow.stopped && blow.left > 0.0 {
                self.foe_says(0.07, i, Mood::Ouch);
            }
            let size = if blow.stopped { 4.0 } else { 6.0 + blow.weight * 6.0 };
            self.dust.star((x, y), size * self.size.2, colors[0]);
            self.dust.flare(if blow.stopped { 0.15 } else { 0.3 + blow.weight * 0.5 }, x, colors[0]);
            self.burst(x, y, 8 + (blow.weight * 14.0) as usize, colors);
        }
        self.foes[i].health = blow.left;
        self.over_foe(i, blow.text, blow.color);
    }

    // Little helpers.

    /// Random enough for sparks. The game's own dice stay out of this, so that watching a fight
    /// can't change it.
    fn roll(&mut self, below: u32) -> u32 {
        self.dice = self.dice.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.dice >> 12) % below.max(1)
    }

    fn part(&mut self) -> f32 {
        self.roll(1000) as f32 / 1000.0
    }

    fn burst(&mut self, x: f32, y: f32, count: usize, colors: &[Rgb]) {
        for _ in 0..count {
            let (angle, speed) = (self.part() * 2.0 * PI, (12.0 + self.part() * 34.0) * self.size.2);
            let life = 0.18 + self.part() * 0.3;
            let color = colors[self.roll(colors.len() as u32) as usize];
            self.sparks.push(Spark { x, y, vx: angle.cos() * speed, vy: angle.sin() * speed - 8.0, age: 0.0, life, color, heavy: false });
        }
    }

    fn ground(&self) -> f32 {
        self.size.1 - self.size.2
    }

    fn hero_home(&self) -> f32 {
        if self.foes.is_empty() {
            return self.size.0 / 2.0;
        }
        (self.size.0 * 0.2).clamp(8.0 * self.size.2, 30.0 * self.size.2)
    }

    fn foe_home(&self, i: usize) -> f32 {
        let left = self.hero_home() + 11.0 * self.size.2;
        let slot = (self.size.0 - left) / self.foes.len().max(1) as f32;
        // In a narrow picture it stands as far to the right as it can.
        (left + slot * (i as f32 + 0.5)).min(self.size.0 - self.foes[i].wide * self.size.2 / 2.0)
    }

    /// How many cells a fight against one of them needs, if everybody should be `size` times as big.
    pub fn needs(sprite: &Sprite, size: u16) -> (u16, u16) {
        ((sprite.width as u16 + 24) * size, ((sprite.height.max(16) as u16 + 1) * size).div_ceil(2) + 1)
    }

    /// The cells above foe number `i`, for its name and its health.
    pub fn foe_slot(&self, i: usize, area: Rect) -> Rect {
        let left = self.hero_home() + 11.0 * self.size.2;
        let slot = (area.width as f32 - left) / self.foes.len().max(1) as f32;
        Rect::new(area.x + (left + slot * i as f32) as u16, area.y, slot as u16, area.height)
    }

    /// And the cells above your own head.
    pub fn hero_slot(&self, area: Rect) -> Rect {
        Rect { width: ((self.hero_home() + 11.0 * self.size.2) as u16).min(area.width), ..area }
    }

    // The picture.

    /// Draws everything. `top` rows of letters stay free of sprites, for names and health.
    pub fn draw(&mut self, sprites: &HashMap<String, Sprite>, buf: &mut Buffer, area: Rect, top: u16) {
        let mut canvas = Canvas::new(area);
        for foe in &mut self.foes {
            (foe.wide, foe.tall, foe.chimney) = sprites.get(&foe.sprite).map_or((16.0, 16.0, 0.0), |s| (s.width as f32, s.height as f32, s.chimney()));
        }
        let tallest = self.foes.iter().filter_map(|f| sprites.get(&f.sprite)).map(|s| s.height).max().unwrap_or(16).max(16) as f32;
        let widest = self.foes.iter().filter_map(|f| sprites.get(&f.sprite)).map(|s| s.width).max().unwrap_or(16) as f32;
        let high = (area.height.saturating_sub(top) * 2) as f32;
        let across = if self.foes.is_empty() { 20.0 } else { self.foes.len() as f32 * (widest + 2.0) + 22.0 };
        let scale = [4.0, 3.0, 2.0]
            .into_iter()
            .find(|s| (tallest + 1.0) * s <= high && across * s <= canvas.w as f32)
            .unwrap_or(1.0);
        self.size = (canvas.w as f32, canvas.h as f32, scale);
        self.draw_hall(&mut canvas);
        draught::draw(&mut canvas, self.look.scenery.wall, (self.size.0, self.size.1 - scale * 2.0), scale, self.clock);
        self.guests.draw(&mut canvas, sprites, self.size.1 - scale * 2.0, scale);
        self.shelves.draw(&mut canvas, sprites, self.ground() + 1.0, scale);
        if self.look.scenery.is_station() {
            self.station.draw(&mut canvas, sprites, self.size.1 - scale * 2.0, scale);
        }
        self.dust.draw_behind(&mut canvas, scale);
        if let Some(bug) = &self.bug {
            let (from, to) = (self.hero_home(), if self.foes.is_empty() { self.size.0 } else { self.foe_home(0) });
            bug.draw(&mut canvas, sprites, ((from + to) / 2.0).round(), self.ground() + 1.0, scale);
        }
        let sway = if self.shake > 0.0 { (self.clock * 75.0).sin() * self.shake * 3.0 * scale } else { 0.0 };
        self.draw_doubles(&mut canvas, sprites);
        for i in 0..self.foes.len() {
            self.draw_foe(&mut canvas, sprites, i, sway);
        }
        // Next to something really big in a small picture, there's no room for you.
        let crowded = self.foes.len() == 1 && self.foe_home(0) - self.foes[0].wide * scale / 2.0 < self.hero_home() + 6.0 * scale;
        if !crowded {
            self.draw_hero(&mut canvas, sprites, sway);
        }
        for s in self.sparks.iter().filter(|s| s.age >= 0.0) {
            let fade = 1.0 - s.age / s.life;
            canvas.dot(s.x, s.y, if s.heavy { scale } else { (scale * 0.7).max(1.0) }, s.color, fade.sqrt());
        }
        self.dust.draw(&mut canvas, (self.hero_home(), self.ground() - 7.0 * scale), scale);
        self.draw_bubbles(&mut canvas);
        self.draw_shot(&mut canvas);
        self.draw_spit(&mut canvas, sprites);
        self.draw_breath(&mut canvas, sprites);
        let word = self.draw_charm(&mut canvas, sprites);
        self.draw_danger(&mut canvas);
        if let Some((far, light)) = self.casting.as_ref().and_then(Casting::ring) {
            let (blade, far) = (self.blade(), far * scale);
            for i in 0..(far * 7.0) as i32 {
                let angle = i as f32 / (far * 7.0) * 2.0 * PI;
                canvas.dot(blade.0 + angle.cos() * far, blade.1 + angle.sin() * far, scale, CODE_LIGHT, light);
            }
        }
        canvas.show(buf, area);
        self.draw_letters(buf, area, top);
        if let Some((x, y)) = word
            && let Some(charm) = &self.charm
        {
            let wide = charm.word.chars().count() as u16 + 2;
            let left = (area.x + x.max(0.0) as u16).min(area.right().saturating_sub(wide)).max(area.x);
            let row = (y.max(0.0) / 2.0) as u16;
            if row < area.height {
                buf.set_line(left, area.y + row, &Line::styled(format!(" {} ", charm.word), paint::bold(paint::PURPLE).bg(paint::NIGHT)), wide.min(area.width));
            }
        }
        for b in &self.bubbles {
            let (x, y) = self.bubble_place(b);
            let number = b.size.to_string();
            let left = area.x + (x as u16).saturating_sub(number.len() as u16 / 2);
            let row = area.y + (y / 2.0).max(top as f32) as u16;
            if left + (number.len() as u16) < area.right() && row < area.bottom() {
                let (r, g, blue) = bubble_color(b.wait);
                buf.set_string(left, row, &number, paint::bold(paint::NIGHT).bg(Color::Rgb(r, g, blue)));
            }
        }
        let above = ((self.size.1 / scale - 2.0) * (1.0 - DOOR_HIGH) * scale / 2.0) as u16;
        for (x, words) in self.guests.says() {
            let wide = words.chars().count() as u16 + 2;
            let left = area.x + ((x * scale) as u16).saturating_sub(wide / 2);
            if left + wide <= area.right() && above > top && above < area.height + 1 {
                buf.set_string(left, area.y + above - 1, format!(" {words} "), paint::bold(paint::SOFT).bg(paint::NIGHT));
            }
        }
        for f in &self.floats {
            let x = match f.foe {
                Some(i) if i < self.foes.len() => self.foe_home(i),
                _ => self.hero_home(),
            };
            let row = (area.height as f32 * 0.42 - f.age * 4.0).max(top as f32) as u16;
            let wide = f.text.chars().count() as u16 + 2;
            let left = (area.x + x as u16).saturating_sub(wide / 2).clamp(area.x, area.right().saturating_sub(wide).max(area.x));
            let line = Line::styled(format!(" {} ", f.text), paint::bold(f.color).bg(paint::NIGHT));
            buf.set_line(left, area.y + row.min(area.height - 1), &line, wide.min(area.width));
        }
    }

    /// The edges get dark and red, in the rhythm of your heart.
    fn draw_danger(&self, canvas: &mut Canvas) {
        let danger = self.danger();
        if danger < 0.02 {
            return;
        }
        let (w, h, scale) = self.size;
        let thump = |at: f32| if self.beat < at { 0.0 } else { (-(self.beat - at) * 6.0).exp() };
        let strength = danger * (0.34 + 0.3 * (thump(0.0) + 0.7 * thump(0.2)));
        for y in 0..canvas.h {
            for x in 0..canvas.w {
                // In the same big dots as everything else.
                let part = |v: i32, all: f32| (((v as f32 / scale).floor() + 0.5) * scale / all * 2.0 - 1.0).abs();
                let edge = (part(x, w).powi(4) + part(y, h).powi(4)).powf(0.25);
                let amount = ((edge - 0.62) / 0.42).clamp(0.0, 1.0);
                if amount > 0.0 {
                    canvas.blend(x, y, mix((150, 26, 40), (44, 6, 20), amount), amount * strength);
                }
            }
        }
    }

    /// The wall behind you, the ground, and the light of two torches.
    fn draw_hall(&self, canvas: &mut Canvas) {
        let (w, h, scale) = self.size;
        let floor = h - scale * 2.0;
        let torches = self.torches();
        let flame = 1.0 + (self.clock * 5.0).sin().round() * 0.04;
        for y in 0..canvas.h {
            for x in 0..canvas.w {
                let (fx, fy) = (x as f32, y as f32);
                let glow: f32 = torches
                    .iter()
                    .map(|(tx, ty)| {
                        let (dx, dy) = ((fx - tx) / (w * 0.4), (fy - ty) / (h * 0.9));
                        (1.0 - (dx * dx + dy * dy).sqrt()).max(0.0) * flame
                    })
                    .fold(0.0, f32::max);
                let color = self.look.scenery.dot(fx / scale, fy / scale, floor / scale, glow, self.clock);
                // A hit lights up the room for a moment.
                let (flare, tone) = self.dust.light(fx, w * 0.45);
                canvas.put(x, y, if flare > 0.0 { mix(color, mix(color, tone, 0.55), flare * 0.6) } else { color });
            }
        }
        if self.look.scenery.is_stage() {
            self.draw_spot(canvas, floor);
        }
        // What's higher up than the names of the fighters isn't worth drawing.
        if h > 14.0 * scale {
            for (i, (x, y)) in torches.into_iter().enumerate() {
                lamps::draw(canvas, self.look.scenery.wall, (x, y), scale, self.clock + i as f32 * 2.3);
            }
        }
    }

    /// A cone of light from somewhere up there, and a bright spot on the boards.
    fn draw_spot(&self, canvas: &mut Canvas, floor: f32) {
        let (w, _, scale) = self.size;
        let (from, to) = (w * 0.62, self.spot * w);
        for y in 0..canvas.h {
            let down = ((y as f32 / scale).floor() * scale / floor).min(1.0);
            let (middle, half) = (from + (to - from) * down, (3.0 + 9.0 * down) * scale);
            for x in (middle - half) as i32..=(middle + half) as i32 {
                let side = ((x as f32 / scale).floor() * scale + scale / 2.0 - middle).abs() / half;
                // On the boards it's a circle that we see from the side, so it's narrower at the front.
                let ground = y as f32 >= floor;
                let edge = if ground { 0.96 } else { 1.0 };
                if side < edge {
                    canvas.blend(x, y, (255, 236, 196), if ground { 0.34 } else { 0.05 + 0.09 * down + if side > 0.86 { 0.03 } else { 0.0 } });
                }
            }
        }
    }

    /// Where the light comes from.
    fn torches(&self) -> [(f32, f32); 2] {
        let (w, h, scale) = self.size;
        let snap = |v: f32| (v / scale).round() * scale;
        // When you're alone you stand in the middle, and they hang to your left and right.
        let parts = if self.foes.is_empty() { [0.14, 0.86] } else { [0.4, 0.94] };
        parts.map(|part| (snap(self.look.scenery.lamp_near(w * part / scale) * scale), snap(h * 0.34)))
    }

    /// Something dark under somebody's feet. The higher up they are, the smaller and paler it is.
    fn draw_shadow(&self, canvas: &mut Canvas, x: f32, wide: f32, lift: f32) {
        let scale = self.size.2;
        let away = (1.0 - lift / (14.0 * scale)).clamp(0.3, 1.0);
        let (half, high, middle) = (wide / 2.0 * away, scale * 1.1, self.size.1 - scale * 0.9);
        for y in (middle - high) as i32..=(middle + high) as i32 {
            for px in (x - half) as i32..=(x + half) as i32 {
                let (dx, dy) = ((px as f32 + 0.5 - x) / half, (y as f32 + 0.5 - middle) / high);
                let far = dx * dx + dy * dy;
                if far < 1.0 {
                    canvas.blend(px, y, (6, 4, 10), (0.75 - far * 0.4) * away);
                }
            }
        }
    }

    fn draw_foe(&self, canvas: &mut Canvas, sprites: &HashMap<String, Sprite>, i: usize, sway: f32) {
        let foe = &self.foes[i];
        let (Some(sprite), scale) = (sprites.get(&foe.sprite), self.size.2) else { return };
        let stays = foe.crumble > 0.0 && foe.ending() == Ending::Rests;
        if (foe.crumble >= 1.0 && !stays) || foe.walk >= 1.0 {
            return;
        }
        let home = self.foe_home(i);
        let own_clock = self.clock + i as f32 * 1.37 + foe.voice.len() as f32 * 0.31;
        // The anvil in the forge has no habits.
        let busy = foe.leap.is_some() || foe.windup > 0.0 || foe.calm > 0.0 || foe.flash > 0.0 || foe.crumble > 0.0;
        let company = self.company.as_ref().filter(|_| !busy && i == 0 && foe.voice != "anvil");
        let sleeps = company.is_some_and(|c| c.asleep().is_some());
        let habit = if foe.voice == "anvil" || sleeps { Pose::STILL } else { moves::waiting(moves::habit(&foe.voice), own_clock) };
        let mut pose = foe.leap.as_ref().map_or(habit, |(t, _)| moves::attacking(foe.style, *t));
        let mut crumbled = 0.0;
        if foe.crumble > 0.0 {
            (pose, crumbled) = endings::going(foe.ending(), foe.crumble);
            if crumbled >= 1.0 {
                return;
            }
        }
        let near = self.hero_home() + (5.0 + sprite.width as f32 * 0.4) * scale;
        // Nobody jumps higher than the picture, unless they're leaving for good.
        let room = if foe.crumble > 0.0 { f32::MAX } else { (self.ground() - sprite.height as f32 * scale).max(0.0) };
        let lift = (pose.lift * scale).min(room);
        let mut place = Place::new(home + (near - home) * pose.way + foe.push * scale + sway, self.ground() + 1.0 - lift, scale);
        if foe.walk > 0.0 {
            // Small quick steps, and out of the picture.
            place.x += foe.walk * foe.walk * (self.size.0 - home + sprite.width as f32 * scale);
            place.ground -= ((foe.walk * 34.0).sin().max(0.0) * 1.6 * scale).round();
        }
        (place.tall, place.wide, place.lean) = (pose.tall, pose.wide, pose.lean);
        let posture = company.map(Company::posture);
        if let Some(p) = posture {
            place.tall *= p.tall;
            place.wide *= p.wide;
            place.lean += p.lean;
            place.ground -= p.hop * scale;
        }
        if foe.leap.is_some() {
        } else if foe.windup > 0.0 {
            place.tall = 1.0 - 0.1 * (foe.windup * 4.0).min(1.0);
            place.wide = 1.0 + 0.08 * (foe.windup * 4.0).min(1.0);
            place.x += (self.clock * 40.0).sin() * 0.5 * scale;
            place.tint = ((242, 145, 61), 0.18 + 0.12 * (self.clock * 9.0).sin());
        } else if foe.calm > 0.0 {
            place.tall = 0.88;
        } else if self.casts() && foe.voice != "anvil" {
            // It has seen this before, and gets smaller the longer it takes.
            place.tall *= 1.0 - 0.13 * self.charge;
            place.wide *= 1.0 + 0.05 * self.charge;
            place.x += (self.clock * 34.0).sin() * 0.45 * scale * self.charge;
        }
        if foe.flash > 0.0 {
            // Squashed for a moment, and white all over.
            place.tint = ((255, 255, 255), foe.flash * 0.85);
            place.lean = 0.15 * foe.flash;
            place.tall *= 1.0 - 0.12 * foe.flash;
            place.wide *= 1.0 + 0.1 * foe.flash;
        }
        place.crumble = crumbled;
        let gaze = match () {
            _ if foe.flash > 0.15 || foe.calm > 0.0 || foe.crumble > 0.0 => Gaze::Shut,
            _ if foe.leap.is_some() || foe.windup > 0.0 || self.casts() => Gaze::Left,
            _ => posture.and_then(|p| p.gaze).unwrap_or(gaze(own_clock)),
        };
        let looking = sprite.looking(gaze);
        // Three of them have something on their face that moves.
        let looking = match foe.voice.as_str() {
            "departure-board" => looking.lettered(4, ((248, 218, 90), shade::DARK), letters(own_clock, foe.flash)),
            "carousel" => looking.scrolled(0..4, (own_clock * 5.0) as usize),
            _ => looking,
        };
        self.draw_shadow(canvas, place.x, sprite.width as f32 * scale * 0.8, self.ground() + 1.0 - place.ground);
        if stays {
            let wide = sprite.width as f32;
            pillows(canvas, (place.x, self.ground() + 1.0), wide, foe.crumble, scale, false);
            let heel = (wide * 0.72, sprite.height as f32 - 1.0);
            canvas.turned(&looking, heel, (place.x + (heel.0 - wide / 2.0) * scale, place.ground), pose.turn, scale, &|c| c);
            pillows(canvas, (place.x, self.ground() + 1.0), wide, foe.crumble, scale, true);
            if foe.crumble >= 1.0 {
                snores(canvas, (place.x - wide * 0.2 * scale, place.ground - sprite.height as f32 * 0.9 * scale), own_clock * 0.35, scale);
            }
            return;
        }
        if pose.turn != 0.0 && foe.crumble > 0.0 {
            // It falls over its own heel, and lies there until it isn't there any more.
            let heel = (sprite.width as f32 * 0.8, sprite.height as f32);
            let at = (place.x + (heel.0 - sprite.width as f32 / 2.0) * scale, place.ground);
            canvas.turned(&looking.crumbled(crumbled), heel, at, pose.turn, scale, &|c| c);
            return;
        }
        if pose.turn != 0.0 {
            let middle = (sprite.width as f32 / 2.0, sprite.height as f32 / 2.0);
            canvas.turned(&looking, middle, (place.x, place.ground - middle.1 * scale), pose.turn, scale, &|c| c);
            return;
        }
        if foe.crumble == 0.0 {
            canvas.outline(&looking, place, 0.55);
        }
        canvas.sprite(&looking, place, &|c| c);
        if foe.crumble > 0.0 && foe.ending() == Ending::Flag {
            let up = (foe.crumble * 8.0).min(1.0) * 4.0 - 4.0;
            let (x, y) = (place.x - (sprite.width as f32 * 0.5 + 1.0) * scale, place.ground - (sprite.height as f32 * 0.45 + up) * scale);
            for (dx, dy, cloth) in endings::flag(self.clock) {
                let color = if !cloth { (150, 104, 62) } else if dx % 4 == 3 { (206, 204, 220) } else { (246, 244, 238) };
                canvas.dot(x + dx as f32 * scale, y + dy as f32 * scale, scale, color, 1.0);
            }
        }
        // Whoever has been asleep all along doesn't need to be bored first.
        let dreams = (matches!(foe.voice.as_str(), "sleepyhead" | "dozer") && !busy).then_some(own_clock + 4.0);
        if let Some(t) = company.and_then(Company::asleep).or(dreams).filter(|t| *t > 1.0) {
            snores(canvas, (place.x + sprite.width as f32 * 0.25 * scale, place.ground - sprite.height as f32 * 0.95 * scale), (t - 1.0) * 0.4, scale);
        }
        if foe.crumble == 0.0 && foe.voice != "anvil" && foe.shown < 0.3 {
            self.draw_sweat(canvas, (place.x, place.ground - sprite.height as f32 * place.tall * scale), sprite.width as f32 * 0.42, own_clock);
        }
        if foe.guard > 0.0 && foe.crumble == 0.0 {
            self.arc(canvas, (place.x, self.ground() - 8.0 * scale), PI, (sprite.width as f32 * 0.5 + 3.0) * scale, (85, 150, 238), 0.3 + foe.guard * 0.5);
        }
    }

    /// This is getting hard. Drops jump off a forehead, left and right.
    fn draw_sweat(&self, canvas: &mut Canvas, top: (f32, f32), wide: f32, clock: f32) {
        let scale = self.size.2;
        for (side, late) in [(-1.0, 0.0), (1.0, 0.55), (-1.0, 0.8)] {
            let t = (clock * 0.8 + late).fract() / 0.45;
            if t < 1.0 {
                let (x, y) = (side * (wide * 0.75 + t * 3.5), 2.5 - (t * PI * 0.8).sin() * 3.2 + t * 3.0);
                for (dy, color) in [(0.0, (206, 238, 250)), (1.0, (120, 190, 226))] {
                    canvas.dot(top.0 + x * scale, top.1 + (y + dy) * scale, scale, color, (1.0 - t * t) * 0.95);
                }
            }
        }
    }

    /// What a monster spits at you: a glob in its own colour.
    fn draw_spit(&self, canvas: &mut Canvas, sprites: &HashMap<String, Sprite>) {
        let scale = self.size.2;
        for (i, foe) in self.foes.iter().enumerate() {
            let Some((t, _)) = foe.leap.as_ref().filter(|(t, _)| foe.style == Style::Spit && (0.2..LEAP_LANDS).contains(t)) else { continue };
            let color = sprites.get(&foe.sprite).map_or((200, 190, 200), |s| s.main);
            let part = (t - 0.2) / (LEAP_LANDS - 0.2);
            let (from, to) = (self.foe_home(i) - foe.wide * 0.4 * scale, self.hero_home() + 4.0 * scale);
            for tail in 0..5 {
                let p = (part - tail as f32 * 0.07).max(0.0);
                let (x, y) = (from + (to - from) * p, self.ground() - (7.0 + (p * PI).sin() * 4.0) * scale);
                let size = (4.0 - tail as f32 * 0.7) * scale;
                canvas.dot(x, y, size, mix(color, (20, 10, 30), tail as f32 * 0.08), 1.0 - tail as f32 * 0.17);
                if tail == 0 {
                    canvas.dot(x - scale, y - scale, scale, mix(color, (255, 255, 255), 0.7), 1.0);
                }
            }
        }
    }

    /// Fire, or the little cloud that comes out when there's no fire left. Every flame knows when it was born and how fast
    /// it is, and all the rest follows from that.
    fn draw_breath(&self, canvas: &mut Canvas, sprites: &HashMap<String, Sprite>) {
        let scale = self.size.2;
        for (i, foe) in self.foes.iter().enumerate() {
            let Some((t, _)) = foe.leap.as_ref().filter(|_| matches!(foe.style, Style::Breathe | Style::Puff)) else { continue };
            let Some(sprite) = sprites.get(&foe.sprite) else { continue };
            let (wide, high) = (sprite.width as f32, sprite.height as f32);
            let from = (self.foe_home(i) - wide * 0.42 * scale, self.ground() - high * 0.42 * scale);
            // Numbers that have nothing to do with each other, but are the same in every picture.
            let own = |i: i32, salt: u32| {
                let n = (i as u32 + 1).wrapping_mul(374_761_393).wrapping_add(salt.wrapping_mul(2_246_822_519));
                let n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
                ((n ^ (n >> 16)) % 1000) as f32 / 1000.0
            };
            if foe.style == Style::Puff {
                for n in 0..12 {
                    let p = (t - 0.26 - own(n, 1) * 0.12) / 0.62;
                    if (0.0..1.0).contains(&p) {
                        let x = from.0 - (p.sqrt() * (6.0 + own(n, 2) * 7.0)) * scale;
                        let y = from.1 - (p * p * 9.0 + (own(n, 3) - 0.5) * 6.0 * p) * scale;
                        canvas.dot(x, y, (1.6 + p * 2.2) * scale, mix((226, 222, 232), (120, 112, 130), own(n, 4)), (1.0 - p) * 0.75);
                    }
                }
                continue;
            }
            // Over your head if you duck, and right at you if you don't.
            let over = foe.above;
            let to = (self.hero_home() - if over { 16.0 } else { 1.0 } * scale, self.ground() - if over { 19.0 } else { 10.0 } * scale);
            for n in 0..150 {
                let life = 0.30 + own(n, 1) * 0.12;
                let p = (t - 0.24 - own(n, 2) * 0.48) / life;
                if !(0.0..1.0).contains(&p) {
                    continue;
                }
                let spread = (own(n, 3) - 0.5) * (2.0 + p * 13.0) - p * p * 2.5;
                let (x, y) = (from.0 + (to.0 - from.0) * p, from.1 + (to.1 - from.1) * p + spread * scale);
                let color = match p + own(n, 4) * 0.25 {
                    c if c < 0.35 => (255, 250, 206),
                    c if c < 0.62 => (255, 214, 96),
                    c if c < 0.88 => (246, 140, 54),
                    c if c < 1.06 => (214, 72, 44),
                    _ => (96, 62, 70),
                };
                canvas.dot(x, y, (1.5 + p * 2.6) * scale, color, 1.0 - p * p * 0.5);
            }
        }
    }

    /// A shimmering bow of light in front of somebody who guards.
    fn arc(&self, canvas: &mut Canvas, middle: (f32, f32), facing: f32, far: f32, color: Rgb, strength: f32) {
        let steps = (far * 3.0) as i32;
        for i in 0..=steps {
            let part = i as f32 / steps as f32 * 2.0 - 1.0;
            let angle = facing + part * 0.9;
            let shine = strength * (1.0 - part.abs() * 0.8) * (0.8 + 0.2 * (self.clock * 6.0 + part * 4.0).sin());
            canvas.dot(middle.0 + angle.cos() * far, middle.1 + angle.sin() * far, self.size.2, color, shine);
        }
    }

    fn draw_hero(&self, canvas: &mut Canvas, sprites: &HashMap<String, Sprite>, sway: f32) {
        let hero = &self.hero;
        let scale = self.size.2;
        let look = &self.look;
        let repaint = |c: Rgb| look.repaint(c);
        let home = self.hero_home();
        let mut x = home + hero.push * scale + sway;
        let ground = self.ground() + 1.0;
        let t = hero.t;

        // Which body, where the hand is (seen from the shoulder), and how the weapon lies in it.
        let breath = self.breath.sin();
        let casts = self.casts();
        let act = if self.shows_shield && !casts && matches!(hero.act, Act::Idle) { Act::Brace } else { hero.act };
        let (mut body, mut hand, mut angle) = ("body-stand", (3.5, 1.5 + breath * 0.3), -1.05 + breath * 0.06);
        // From where to where the blade has just been, for the streak of light behind it.
        let mut streak: Option<(f32, f32, f32)> = None;
        let mut lift = 0.0;
        match act {
            Act::Idle if casts => {
                (hand, angle) = (HIGH, -PI / 2.0 + (self.clock * 31.0).sin() * 0.05 * self.charge);
            }
            Act::Idle => {
                let (turned, reach) = self.scribble();
                angle += turned + 1.05;
                hand.0 += reach;
            }
            Act::Attack(how, foe) => {
                let there = self.foe_home(foe) - 15.0 * scale;
                x += (there - home).max(0.0) * hero.way;
                let runs = !matches!(how, How::Throw(_) | How::Grab(_));
                if runs && !(0.2..LANDS + 0.1).contains(&t) {
                    body = if (t * 16.0) as i32 % 2 == 0 { "body-step" } else { "body-stand" };
                } else {
                    body = "body-step";
                }
                let (back, front) = match how {
                    How::Over => (-2.7, 0.7),
                    How::Under => (2.3, -1.0),
                    How::Stab => (0.0, 0.0),
                    How::Spin => (-2.4, -2.4 + 2.0 * PI),
                    How::Throw(_) | How::Grab(_) => (-2.2, 0.0),
                };
                let strike = ((t - 0.2) / 0.12).clamp(0.0, 1.0);
                let after = smooth((t - LANDS - 0.12) / 0.2);
                angle = if t < 0.2 { -1.05 + (back + 1.05) * smooth(t / 0.14) } else { back + (front - back) * strike };
                angle += (-1.05 - angle.min(front)) * after;
                let reach = if how == How::Stab { -2.0 + 8.0 * strike - 4.0 * after } else { 4.0 };
                hand = if how == How::Stab { (reach, 1.0) } else { (angle.cos() * 1.5 + 2.8, angle.sin() * 3.0 + 1.0) };
                if strike > 0.0 && how != How::Stab && runs && after < 1.0 {
                    let tail = back + (front - back) * (strike - 0.75).max(0.0).max(after);
                    streak = Some((tail, back + (front - back) * strike, 0.75 * (1.0 - after)));
                }
            }
            Act::Brace => {
                body = "body-low";
                (hand, angle) = ((-2.5, 2.5), 2.75);
            }
            Act::Hurt => {
                body = "body-low";
                (hand, angle) = ((2.0, 3.0), 0.9);
            }
            Act::Cheer => {
                let hop = (t * 7.0).sin().max(0.0) * (1.0 - (t / 1.4).min(1.0));
                lift = hop * 3.0 * scale;
                (hand, angle) = ((2.0, -4.5), -PI / 2.0 + (t * 6.0).sin() * 0.12);
            }
            Act::Down => {
                body = "body-down";
                (hand, angle) = ((4.0, 2.0), 0.25);
            }
        }
        // However hard you're hit, you stay in the picture.
        x = x.max(6.5 * scale);
        let (dx, dy) = match body {
            "body-down" => (1.0, 0.0),
            _ => (0.0, 0.0),
        };
        let ground = ground - lift;
        let (Some(body), Some(head)) = (sprites.get(body), sprites.get(&look.head)) else { return };
        // Monsters turn white when they're hit. You turn red, so that nobody mixes that up.
        let hurt = ((255, 120, 104), hero.flash * 0.7);
        let bob = if matches!(act, Act::Idle) && breath > 0.3 { scale } else { 0.0 };
        self.draw_shadow(canvas, x, 11.0 * scale, lift);

        // Back to front: scarf end, shield on the back, body, head, weapon, arm, shield in front.
        let neck = ground - body.height as f32 * scale + bob;
        let speed = if matches!(hero.act, Act::Attack(..)) { 2.0 } else { 1.0 };
        for i in 0..6 {
            let wave = (self.clock * 5.0 * speed + i as f32 * 0.9).sin() * (0.4 + i as f32 * 0.22);
            let (sx, sy) = (x - (3.0 + i as f32) * scale, neck + (0.6 + wave) * scale);
            canvas.dot(sx, sy, scale, repaint(if i < 5 { (240, 180, 74) } else { (189, 127, 98) }), 1.0);
        }
        let braced = matches!(act, Act::Brace);
        let shield = sprites.get(&look.shield);
        if let Some(shield) = shield.filter(|_| !braced) {
            let mut place = Place::new(x - 5.0 * scale, neck + 7.5 * scale, scale);
            place.wide = 0.6;
            place.tint = ((12, 9, 18), 0.35);
            canvas.sprite(shield, place, &repaint);
        }
        let mut stands = Place::new(x + dx * scale, ground, scale);
        stands.tint = hurt;
        let mut place = Place::new(x + dx * scale, neck + dy * scale, scale);
        place.tint = hurt;
        let hat = look.hat.as_ref().and_then(|h| sprites.get(h));
        // First what's dark around you, for all parts of you. Then the parts, so that there's no line
        // between them.
        for (part, place) in [(Some(body), stands), (Some(head), place), (hat, place)] {
            if let Some(part) = part {
                canvas.outline(part, place, 0.5);
            }
        }
        canvas.sprite(body, stands, &repaint);
        let shut = matches!(act, Act::Hurt | Act::Down) || self.clock % 4.1 < 0.13;
        canvas.sprite(&head.looking(if shut { Gaze::Shut } else { Gaze::Ahead }), place, &repaint);
        if let Some(hat) = hat {
            canvas.sprite(hat, place, &repaint);
        }
        let shoulder = (x + (dx + 1.5) * scale, neck + 2.5 * scale);
        let palm = (shoulder.0 + hand.0 * scale, shoulder.1 + hand.1 * scale);
        if let Some((from, to, strength)) = streak {
            self.draw_streak(canvas, palm, from, to, strength);
        }
        if let Some(weapon) = sprites.get(&look.weapon) {
            let light = self.charge * (0.42 + 0.14 * (self.clock * 7.0).sin());
            self.draw_glow(canvas, palm, angle, light);
            canvas.turned(weapon, (1.5, weapon.height as f32 / 2.0), palm, angle, scale, &|c| mix(repaint(c), CODE_LIGHT, light));
        }
        canvas.line(shoulder, palm, 2.0 * scale * 0.9, mix(repaint((44, 90, 94)), hurt.0, hurt.1));
        canvas.dot(palm.0, palm.1, 2.0 * scale * 0.9, mix((234, 182, 142), hurt.0, hurt.1), 1.0);
        if let Some(shield) = shield.filter(|_| braced) {
            canvas.sprite(shield, Place::new(x + 6.0 * scale, neck + 6.5 * scale, scale), &repaint);
        }
        if hero.guard > 0.0 {
            self.arc(canvas, (x, ground - 8.0 * scale), 0.0, 11.0 * scale, (123, 228, 228), 0.25 + hero.guard * 0.6);
        }
        if self.danger() > 0.3 && matches!(act, Act::Idle) {
            self.draw_sweat(canvas, (x, neck - 9.0 * scale), 6.0, self.clock);
        }
        self.draw_moth(canvas, sprites, x, ground);
    }

    /// You hold your blade up, and your code flies into it.
    fn casts(&self) -> bool {
        matches!(self.hero.act, Act::Idle) && self.casting.as_ref().is_some_and(Casting::holds)
    }

    /// The light around a blade that's full of code.
    fn draw_glow(&self, canvas: &mut Canvas, palm: (f32, f32), angle: f32, light: f32) {
        if light < 0.02 {
            return;
        }
        let (scale, along) = (self.size.2, (angle.cos(), angle.sin()));
        let far = 13.0 * scale;
        for y in (palm.1 - far) as i32..=(palm.1 + far) as i32 {
            for x in (palm.0 - far) as i32..=(palm.0 + far) as i32 {
                let (dx, dy) = (x as f32 + 0.5 - palm.0, y as f32 + 0.5 - palm.1);
                // How far it is to the nearest spot of the blade.
                let on = (dx * along.0 + dy * along.1).clamp(3.0 * scale, 10.0 * scale);
                let away = (dx - on * along.0).hypot(dy - on * along.1) / scale;
                if away < 4.0 {
                    canvas.blend(x, y, CODE_LIGHT, light * 0.7 * (1.0 - away / 4.0).powi(2));
                }
            }
        }
    }

    /// Your code in the air. Letters are letters: they go on top of the picture, and keep its colours behind them.
    fn draw_letters(&self, buf: &mut Buffer, area: Rect, top: u16) {
        let Some(casting) = &self.casting else { return };
        let (w, h, scale) = self.size;
        let spots = Spots { door: (w + 1.0, h * 0.24), blade: self.blade(), ground: h - scale * 1.2, scale };
        for letter in casting.letters(spots) {
            let (x, row) = (letter.x.round(), (letter.y / 2.0).floor());
            if x < 0.0 || x >= area.width as f32 || row < top as f32 || row >= area.height as f32 {
                continue;
            }
            let cell = &mut buf[(area.x + x as u16, area.y + row as u16)];
            if let (Color::Rgb(r, g, b), Color::Rgb(r2, g2, b2)) = (if cell.symbol() == "▀" { cell.fg } else { cell.bg }, cell.bg) {
                // A bit darker, so that you can read it in front of anybody.
                let behind = mix(mix((r, g, b), (r2, g2, b2), 0.5), (16, 12, 24), 0.55 * letter.there);
                let color = mix(behind, letter.color, letter.there);
                cell.set_char(letter.char).set_fg(Color::Rgb(color.0, color.1, color.2)).set_bg(Color::Rgb(behind.0, behind.1, behind.2));
            }
        }
    }

    /// The middle of your blade when you hold it up.
    fn blade(&self) -> (f32, f32) {
        let scale = self.size.2;
        (self.hero_home() + (1.5 + HIGH.0) * scale, self.ground() + 1.0 - (HERO_NECK - 2.5 - HIGH.1 + 6.5) * scale)
    }

    /// Lint, who won't fight, but won't leave either.
    fn draw_moth(&self, canvas: &mut Canvas, sprites: &HashMap<String, Sprite>, x: f32, ground: f32) {
        if self.bug.as_ref().is_some_and(Crawler::has_lint) {
            return;
        }
        let scale = self.size.2;
        let up = (self.clock * 14.0).sin() > 0.0;
        let Some(moth) = sprites.get(if up { "moth-up" } else { "moth-down" }) else { return };
        let (dx, dy) = ((self.clock * 1.3).sin() * 2.5 - 9.5, (self.clock * 2.1).sin() * 1.5 - 14.0);
        let at = Place::new((x + dx * scale).max(3.0 * scale), (ground + dy * scale).max(3.0 * scale), scale);
        canvas.sprite(moth, at, &|c| self.look.repaint(c));
    }

    fn draw_streak(&self, canvas: &mut Canvas, palm: (f32, f32), from: f32, to: f32, strength: f32) {
        let scale = self.size.2;
        let (near, far) = (3.0 * scale, 11.5 * scale);
        let span = to - from;
        if span.abs() < 0.05 {
            return;
        }
        for y in (palm.1 - far) as i32..=(palm.1 + far) as i32 {
            for x in (palm.0 - far) as i32..=(palm.0 + far) as i32 {
                let (dx, dy) = (x as f32 + 0.5 - palm.0, y as f32 + 0.5 - palm.1);
                let away = (dx * dx + dy * dy).sqrt();
                if away < near || away > far {
                    continue;
                }
                // How far along the swing this pixel is: 0.0 at its start, 1.0 where the blade is now.
                let turns = [0.0, 2.0 * PI, -2.0 * PI];
                let angle = dy.atan2(dx);
                let along = turns.iter().map(|t| (angle + t - from) / span).filter(|p| (0.0..=1.0).contains(p)).fold(-1.0, f32::max);
                if along >= 0.0 {
                    // A sickle: thin at its end, broad where the blade is, and brightest at the edge.
                    let out = (away - near) / (far - near);
                    let inner = 0.9 - 0.75 * along;
                    if out > inner {
                        let bright = (out - inner) / (1.0 - inner);
                        let warm = mix((244, 178, 92), (255, 252, 236), bright);
                        let color = mix(warm, mix((66, 178, 206), (236, 254, 255), bright), self.charge);
                        canvas.blend(x, y, color, strength * (0.35 + 0.65 * bright) * (0.3 + 0.7 * along) * 1.25);
                    }
                }
            }
        }
    }

    fn draw_bubbles(&self, canvas: &mut Canvas) {
        let scale = self.size.2;
        for b in &self.bubbles {
            let (x, y) = self.bubble_place(b);
            // Just over a whole number of dots, because only then it looks round.
            let far = ((2.4 + b.size as f32 * 0.28) * scale).floor() + 0.35;
            // About to burst: it trembles.
            let x = if b.wait <= 1 { x + (self.clock * 30.0).sin() * 0.3 * scale } else { x };
            let color = bubble_color(b.wait);
            for dy in -(far as i32) - 1..=far as i32 + 1 {
                for dx in -(far as i32) - 1..=far as i32 + 1 {
                    let away = ((dx * dx + dy * dy) as f32).sqrt() / far;
                    if away > 1.0 {
                        continue;
                    }
                    let shine = (dx as f32 + far * 0.4).hypot(dy as f32 + far * 0.45) < far * 0.28;
                    let (color, strength) = match away {
                        _ if shine => ((255, 255, 255), 0.85),
                        a if a > 0.78 => (mix(color, (255, 255, 255), 0.45), 0.95),
                        _ => (color, 0.72),
                    };
                    canvas.blend(x as i32 + dx, y as i32 + dy, color, strength);
                }
            }
        }
    }

    /// The picture of a Rust word. Gives back where the word itself goes: to the right of it, at half its height.
    fn draw_charm(&self, canvas: &mut Canvas, sprites: &HashMap<String, Sprite>) -> Option<(f32, f32)> {
        let charm = self.charm.as_ref()?;
        let sprite = sprites.get(&charm.picture()).or_else(|| sprites.get("charm-star"))?;
        let (spot, scale) = (charm.spot(), self.size.2);
        // Half as big as everybody else, or it would be in front of their faces.
        let size = if charm.strong { scale } else { (scale / 2.0).round().max(1.0) };
        let foe = self.foes.get(charm.foe);
        let there = if foe.is_some() { self.foe_home(charm.foe) } else { self.size.0 * 0.8 };
        // You run about, and it stays with you.
        let here = self.hero_home() + (there - self.hero_home() - 14.0 * scale).max(0.0) * self.hero.way + 8.0 * scale;
        let from = if spot.way == 0.0 { here } else { self.hero_home() + 6.0 * scale };
        let x = from + (there - from) * spot.way;
        let (wide, high) = (sprite.width as f32 * size, sprite.height as f32 * size);
        let head = foe.and_then(|f| sprites.get(&f.sprite)).map_or(16.0, |s| s.height as f32);
        let bottom = match charm::way(&charm.id) {
            charm::Way::Falls => self.ground() - (spot.high + head) * scale + size * 3.0,
            _ => self.ground() - spot.high * scale + high / 2.0,
        };
        // Nothing gets out at the top.
        let bottom = if charm.t > charm::HITS { bottom.max(high) } else { bottom };
        if charm.id == "slice" {
            self.draw_cut(canvas, there, charm.t);
        }
        if spot.size > 0.05 {
            let mut place = Place::new(x, bottom - (1.0 - spot.size) * high / 2.0, size * spot.size);
            (place.wide, place.tall) = (1.0 + spot.squash, 1.0 - spot.squash);
            canvas.outline(sprite, place, 0.85);
            canvas.sprite(sprite, place, &|c| c);
        }
        if charm.strong {
            for i in 0..8 {
                let (angle, far) = (i as f32 * PI / 4.0 + charm.t * 5.0, high / 2.0 + (2.0 + (charm.t * 14.0 + i as f32).sin()) * scale);
                canvas.dot(x + angle.cos() * far * 1.2, bottom - high / 2.0 + angle.sin() * far, scale * 0.8, (248, 218, 90), spot.size.min(1.0));
            }
        }
        (charm.t > 0.1 && charm.t < charm::GONE - 0.12 && bottom > high).then_some((x + wide / 2.0 + 1.0, bottom - high / 2.0))
    }

    /// `[..]`: a bright line, right through it.
    fn draw_cut(&self, canvas: &mut Canvas, x: f32, t: f32) {
        let scale = self.size.2;
        let (goes, fades) = (((t - charm::HITS + 0.08) / 0.1).clamp(0.0, 1.0), 1.0 - ((t - charm::HITS - 0.1) / 0.3).clamp(0.0, 1.0));
        for i in 0..(goes * 40.0) as i32 {
            let part = i as f32 / 40.0;
            let (px, py) = (x + (11.0 - 22.0 * part) * scale, self.ground() - (17.0 - 13.0 * part) * scale);
            canvas.dot(px, py, scale, (255, 252, 236), fades);
        }
    }

    /// Two moves need somebody else for a moment. With `clone`, a second you steps out from behind you. With `&` you see
    /// for a moment what you'd look like as one of them.
    fn draw_doubles(&self, canvas: &mut Canvas, sprites: &HashMap<String, Sprite>) {
        let Some(charm) = &self.charm else { return };
        let scale = self.size.2;
        let there = smooth((charm.t / 0.18).min(1.0)) * (1.0 - smooth(((charm.t - 0.6) / 0.3).clamp(0.0, 1.0)));
        let blue = ((110, 214, 236), 0.62);
        match charm.id.as_str() {
            "clone" if there > 0.02 => {
                let foe = if charm.foe < self.foes.len() { self.foe_home(charm.foe) } else { self.size.0 };
                let run = (foe - self.hero_home() - 14.0 * scale).max(0.0) * self.hero.way * 0.7;
                let x = self.hero_home() + run - 8.0 * there * scale;
                let Some(body) = sprites.get("body-stand") else { return };
                let neck = self.ground() - body.height as f32 * scale;
                let hat = self.look.hat.as_ref().and_then(|h| sprites.get(h));
                for (part, y) in [(Some(body), self.ground()), (sprites.get(&self.look.head), neck), (hat, neck)] {
                    if let Some(part) = part {
                        let mut place = Place::new(x, y, scale);
                        place.tint = blue;
                        canvas.sprite(part, place, &|c| self.look.repaint(c));
                    }
                }
            }
            "borrow" if there > 0.02 && charm.foe < self.foes.len() => {
                let Some(sprite) = sprites.get(&self.foes[charm.foe].sprite) else { return };
                let mut place = Place::new(self.hero_home(), self.ground(), scale * (0.7 + 0.4 * there));
                place.tint = blue;
                canvas.sprite(&sprite.flipped(), place, &|c| c);
            }
            _ => {}
        }
    }

    /// Things in the air.
    fn draw_shot(&self, canvas: &mut Canvas) {
        // If there's a picture of it, that's what flies.
        let Act::Attack(how, foe) = self.hero.act else { return };
        if self.charm.is_some() {
            return;
        }
        let (color, back) = match how {
            How::Throw(c) => (c, false),
            How::Grab(c) => (c, true),
            _ => return,
        };
        let scale = self.size.2;
        let part = (self.hero.t - 0.1) / (LANDS - 0.1);
        if !(0.0..=1.0).contains(&part) {
            return;
        }
        let (from, to) = (self.hero_home() + 6.0 * scale, self.foe_home(foe));
        for i in 0..7 {
            let p = (part - i as f32 * 0.05).max(0.0);
            let p = if back { 1.0 - p } else { p };
            let (x, y) = (from + (to - from) * p, self.ground() - (8.0 + (p * PI).sin() * 5.0) * scale);
            let size = (3.5 - i as f32 * 0.4) * scale;
            canvas.dot(x, y, size, if i == 0 { mix(color, (255, 255, 255), 0.6) } else { color }, 1.0 - i as f32 * 0.13);
        }
    }
}

impl FoeActor {
    /// How it gives up.
    fn ending(&self) -> Ending {
        self.own_ending.unwrap_or_else(|| endings::ending(&self.voice))
    }

    fn new(sprite: &str) -> Self {
        Self { sprite: sprite.into(), voice: sprite.into(), style: Style::Leap, above: false, attacks: 0, leap: None, flash: 0.0, push: 0.0, crumble: 0.0, walk: 0.0, windup: 0.0, calm: 0.0, guard: 0.0, health: 1.0, shown: 1.0, wide: 16.0, tall: 16.0, chimney: 0.0, own_ending: None }
    }
}

/// Three times "z", one after the other, and they get lost on the way up. `t` is how many have gone by.
fn snores(canvas: &mut Canvas, (x, y): (f32, f32), t: f32, scale: f32) {
    for z in 0..3 {
        let own = (t - z as f32 / 3.0).max(0.0).fract();
        for (dx, dy) in ZED {
            let (x, y) = (x + (own * 5.0 + *dx as f32) * scale, y + (*dy as f32 - own * 8.0) * scale);
            canvas.dot(x, y, scale, (205, 214, 240), (own * 8.0).min(1.0) * (1.0 - own * own));
        }
    }
}

/// The letters on a board: they stay for a while, and then they all turn over, a few times in a row. If you hit it, too.
fn letters(clock: f32, flash: f32) -> u32 {
    const STAY: f32 = 4.0;
    let turns = ((clock % STAY) / 0.08).min(9.0) as u32;
    (clock / STAY) as u32 * 10 + if flash > 0.0 { (flash * 9.0) as u32 + 100 } else { turns }
}

/// A heap of pillows under somebody who's `wide`. They come down one after the other, while `t` goes from 0.0 to 1.0.
/// Some of them lie in `front`.
fn pillows(canvas: &mut Canvas, (x, ground): (f32, f32), wide: f32, t: f32, scale: f32, front: bool) {
    const COLORS: [Rgb; 3] = [(240, 236, 246), (166, 194, 236), (242, 188, 202)];
    for i in (0..14).filter(|i| (i % 3 == 0) == front) {
        let falls = ((t - i as f32 * 0.022) / 0.16).clamp(0.0, 1.0);
        if falls == 0.0 {
            continue;
        }
        // From the front to the back, and higher at the front, because that's where the head is.
        let part = if front { (i / 3) as f32 / 4.0 } else { (i * 5 % 14) as f32 / 13.0 };
        let level = if front { 0.0 } else { ((1.0 - part) * 2.4).floor() * 3.5 };
        // Nobody has made this bed.
        let (aside, over) = [(0.0, 0.0), (1.0, 1.0), (-1.0, 0.0), (2.0, 2.0), (0.0, 0.0)][i as usize / 3];
        let level = level + if front { over } else { 0.0 };
        let (left, up) = (x + ((part - 0.56) * wide * 1.12 - 4.5 + aside).round() * scale, level + (1.0 - falls * falls) * 34.0);
        let color = COLORS[(i + i / 3) as usize % 3];
        for dy in 0..5 {
            for dx in 0..10 {
                if (dy == 0 || dy == 4) && !(1..9).contains(&dx) {
                    continue;
                }
                let shade = match (dx, dy) {
                    (_, 4) | (9, _) => mix(color, (70, 60, 110), 0.45),
                    (4 | 5, 1 | 2) => mix(color, (70, 60, 110), 0.16),
                    (_, 0) => mix(color, (255, 255, 255), 0.5),
                    _ => color,
                };
                canvas.dot(left + dx as f32 * scale, ground - (up + 4.5 - dy as f32) * scale, scale, shade, 1.0);
            }
        }
    }
}

/// Green while there's time, yellow when it gets close, and red in the last round.
fn bubble_color(wait: i32) -> Rgb {
    match wait {
        ..=1 => (238, 104, 74),
        2 => (248, 218, 90),
        _ => (143, 196, 94),
    }
}

/// Where somebody looks who has nothing to do. Mostly at you, and now and then they blink.
fn gaze(clock: f32) -> Gaze {
    if clock % 3.7 < 0.13 {
        return Gaze::Shut;
    }
    [Gaze::Ahead, Gaze::Left, Gaze::Left, Gaze::Ahead, Gaze::Up, Gaze::Left, Gaze::Ahead][(clock * 0.8) as usize % 7]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixels;

    fn blow(left: f32, stopped: bool) -> Blow {
        Blow { text: "5".into(), color: Color::Red, left, weight: 0.5, stopped }
    }

    fn wait(stage: &mut Stage, seconds: f32) {
        for _ in 0..(seconds * 60.0) as usize {
            stage.tick(1.0 / 60.0);
        }
    }

    #[test]
    fn a_blow_lands_in_the_middle_of_the_swing() {
        let mut stage = Stage::new(Look::plain("head-her"), &["blob"]);
        let pause = stage.attack(0, How::Over, blow(0.4, false));
        wait(&mut stage, 0.2);
        assert_eq!(stage.foes[0].health, 1.0, "still running");
        wait(&mut stage, pause - 0.2);
        assert_eq!(stage.foes[0].health, 0.4);
    }

    #[test]
    fn quick_blows_are_never_lost() {
        let mut stage = Stage::new(Look::plain("head-her"), &["blob"]);
        for left in [0.8, 0.6, 0.4] {
            stage.attack(0, How::Spin, blow(left, false));
        }
        stage.foe_attacks(0, blow(0.5, false));
        assert_eq!(stage.foes[0].health, 0.4);
        wait(&mut stage, 1.0);
        assert_eq!(stage.hero.health, 0.5);
    }

    #[test]
    fn a_train_runs_out_of_steam() {
        let clouds = |left: f32| {
            let mut stage = Stage::new(Look::plain("head-her"), &["delay"]);
            (stage.foes[0].health, stage.foes[0].shown) = (left, left);
            let mut count = 0;
            for _ in 0..200 {
                let before = stage.dust.clouds();
                stage.tick(0.03);
                count += usize::from(stage.dust.clouds() > before);
            }
            count
        };
        let (fresh, tired) = (clouds(1.0), clouds(0.1));
        assert!(fresh > tired && tired > 0, "{fresh} and {tired}");
    }

    #[test]
    fn who_falls_down_stays_down() {
        let mut stage = Stage::new(Look::plain("head-her"), &["blob"]);
        stage.foe_attacks(0, blow(0.0, false));
        stage.go_down();
        wait(&mut stage, 2.0);
        assert_eq!((stage.hero.act, stage.hero.health), (Act::Down, 0.0));
    }

    #[test]
    fn you_hear_your_heart_only_when_it_matters() {
        let mut stage = Stage::new(Look::plain("head-her"), &["blob"]);
        let beats = |stage: &Stage| stage.noises.iter().filter(|(_, p)| p.noise == Noise::Heart).count();
        wait(&mut stage, 3.0);
        assert_eq!((beats(&stage), stage.dread()), (0, 0.0));
        stage.set_hero_health(0.1);
        wait(&mut stage, 3.0);
        assert!((2..=5).contains(&beats(&stage)), "{}", beats(&stage));
        assert!(stage.dread() > 0.8);
        // As soon as nobody's there any more, you can breathe.
        stage.foe_dies(0, &pixels::load());
        stage.hush();
        wait(&mut stage, 2.0);
        assert_eq!((beats(&stage), stage.dread()), (0, 0.0));
    }

    #[test]
    fn your_own_letters_fly_and_the_blade_keeps_the_light() {
        let sprites = pixels::load();
        let area = Rect::new(0, 0, 38, 12);
        let letters = |stage: &mut Stage| {
            let mut buf = Buffer::empty(area);
            stage.draw(&sprites, &mut buf, area, 0);
            buf.content.iter().filter(|c| "fnstrike(){}72".contains(c.symbol())).count()
        };
        let mut stage = Stage::new(Look::plain("head-her"), &["blob"]);
        assert_eq!(letters(&mut stage), 0);
        stage.cast("fn strike() { 72 }");
        wait(&mut stage, 1.5);
        assert!(letters(&mut stage) > 5);
        stage.code_accepted();
        wait(&mut stage, 1.0);
        assert_eq!((letters(&mut stage), stage.charge), (0, 1.0));
        stage.foe_dies(0, &sprites);
        wait(&mut stage, 1.5);
        assert_eq!(stage.charge, 0.0);
    }

    /// Every pose, every way to hit, every monster, in windows of every size.
    #[test]
    fn it_can_always_be_drawn() {
        let sprites = pixels::load();
        let sizes = [(80, 11), (31, 8), (200, 60), (20, 3), (5, 1)];
        crate::side_by_side(sprites.keys().collect(), |name| {
            for (w, h) in sizes {
                let area = Rect::new(0, 0, w, h);
                let mut buf = Buffer::empty(area);
                let mut stage = Stage::new(Look::plain("head-him"), &[name, "rat"]);
                stage.draw(&sprites, &mut buf, area, 1);
                for how in [How::Over, How::Under, How::Stab, How::Spin, How::Throw((1, 2, 3)), How::Grab((1, 2, 3))] {
                    stage.attack(1, how, blow(0.5, how == How::Stab));
                    for _ in 0..6 {
                        wait(&mut stage, 0.1);
                        stage.draw(&sprites, &mut buf, area, 1);
                    }
                }
                stage.cast("fn a() { 1 }");
                wait(&mut stage, 1.2);
                stage.draw(&sprites, &mut buf, area, 1);
                stage.code_refused();
                wait(&mut stage, 0.3);
                stage.draw(&sprites, &mut buf, area, 1);
                stage.set_hero_health(0.1);
                stage.foe_splits(0);
                stage.foe_dies(1, &sprites);
                stage.foe_winds_up(0);
                stage.guard(1.0);
                stage.foe_attacks(0, blow(0.1, true));
                stage.go_down();
                for _ in 0..8 {
                    wait(&mut stage, 0.1);
                    stage.draw(&sprites, &mut buf, area, 1);
                }
            }
        });
    }
}
