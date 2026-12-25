//! What you hear now and then while you walk around: a drop of water, a cough from the seats, somebody's snoring.
//!
//! It's quiet, it comes from the left or the right, and it's different on every floor. And if the boss is still there, you
//! may hear it sleep. The closer you are, the louder that gets.

use super::{Noise, Play};
use crate::dungeon::{Dungeon, What, distance};
use crate::rng::Rng;
use crate::scenery::Wall;

/// From how many tiles away you hear a boss sleep.
const FAR: f32 = 26.0;

/// What there is to hear, how high, and how loud.
fn heard(wall: Wall) -> &'static [(Noise, f32, f32)] {
    match wall {
        Wall::Stones => &[(Noise::Drip, 1.0, 0.6), (Noise::Drip, 0.8, 0.5), (Noise::Drip, 1.2, 0.4), (Noise::Crumble, 0.6, 0.14)],
        Wall::Columns => &[(Noise::Ding, 0.5, 0.35), (Noise::Flutter, 0.7, 0.5), (Noise::Creak, 0.6, 0.3), (Noise::Door, 0.8, 0.14)],
        Wall::Shelves => &[(Noise::Page, 0.9, 0.45), (Noise::Paper, 0.9, 0.4), (Noise::Creak, 0.8, 0.3), (Noise::Cough, 1.1, 0.4)],
        Wall::Hooks => &[(Noise::Rattle, 0.8, 0.3), (Noise::Squeak, 0.8, 0.25), (Noise::Ring, 0.7, 0.2), (Noise::Clink, 0.7, 0.3)],
        Wall::Tiles => &[(Noise::Bubbles, 0.7, 0.4), (Noise::Sizzle, 1.0, 0.6), (Noise::Clink, 1.0, 0.3), (Noise::Ding, 1.4, 0.3)],
        Wall::Curtains => &[(Noise::Cough, 1.0, 0.45), (Noise::Cough, 0.8, 0.4), (Noise::Creak, 1.1, 0.3), (Noise::Hush, 1.0, 0.35)],
        Wall::Boxes => &[(Noise::Rattle, 0.6, 0.3), (Noise::Creak, 0.6, 0.35), (Noise::Bump, 0.7, 0.5), (Noise::Flutter, 1.0, 0.4), (Noise::Paper, 0.8, 0.35)],
        Wall::Platform => &[(Noise::Whistle, 0.35, 0.18), (Noise::Tick, 0.7, 0.4), (Noise::Tick, 0.75, 0.35), (Noise::Snore, 1.1, 0.4), (Noise::Flutter, 0.9, 0.4), (Noise::Announce, 0.97, 0.3), (Noise::Rush, 0.8, 0.16)],
        Wall::Spools => &[(Noise::Rattle, 0.5, 0.35), (Noise::Rattle, 0.55, 0.3), (Noise::Squeak, 0.7, 0.2), (Noise::Tick, 0.6, 0.4), (Noise::Creak, 0.9, 0.25)],
        Wall::Wallpaper => &[(Noise::Snore, 1.0, 0.7), (Noise::Snore, 0.75, 0.6), (Noise::Creak, 1.0, 0.3), (Noise::Ding, 0.75, 0.3)],
    }
}

pub fn murmur(dungeon: &Dungeon, wall: Wall, rng: &mut Rng) -> Play {
    if let Some(boss) = dungeon.find(&What::Boss) {
        let away = distance(dungeon.hero, boss.at);
        if away < FAR && rng.chance(50) {
            let side = ((boss.at.0 - dungeon.hero.0) as f32 / 14.0).clamp(-0.8, 0.8);
            return Noise::Snore.loud(0.25 + (1.0 - away / FAR)).pitch(0.55).side(side);
        }
    }
    let (noise, pitch, loud) = *rng.pick(heard(wall));
    let side = rng.range(-8, 8) as f32 / 10.0;
    noise.loud(loud).pitch(pitch).side(side)
}
