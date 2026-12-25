//! A boss comes in. Only the first time you meet it, and any key gets you past it.
//!
//! Like the evenings at the fire it's a film made of a function: tell it which second it is, and it knows where
//! everybody stands. There are seven ways to come in. The big ones have picked theirs, and a boss that nobody has thought
//! about yet gets one from its name.

use crate::game::Game;
use crate::moves::{self, smooth};
use crate::lamps;
use crate::parade::hall;
use crate::pixels::{Rgb, Sprite, mix};
use crate::scene::{NIGHT, Scene};
use crate::shade::Gaze;
use crate::sound::{Mood, Noise, Play, Throat};
use ratatui::{buffer::Buffer, layout::Rect};
use std::f32::consts::PI;

/// When it stands where it wants to stand, when its name comes down, and when you can read in peace.
const THERE: f32 = 2.0;
pub const NAMED: f32 = 2.3;
pub const OVER: f32 = 3.6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Come {
    /// Step by step, and every step is an earthquake.
    Stomps,
    /// First only the eyes. Then all of it, very quickly.
    Charges,
    /// Up through the floor.
    Rises,
    /// From above. Nobody knows what it did there.
    Drops,
    /// It has been there all along, behind a curtain.
    Waits,
    /// There's a desk with a bell on it. You know what to do.
    Rings,
    /// On rails. First you wait, because it's late.
    Arrives,
}

/// When somebody lands on the bell, and when somebody comes up from behind the desk.
const DINGS: [f32; 3] = [0.4, 0.78, 0.93];
const COMES_UP: (f32, f32) = (1.2, 1.85);
/// How long you have to wait for whoever comes on rails.
const LATE: f32 = 0.5;
/// In the picture of whoever comes like that: where the desk begins.
const DESK: usize = 20;

impl Come {
    pub fn of(sprite: &str) -> Self {
        match sprite {
            "semicolossus" => Self::Stomps,
            // Very, very slowly. With pillows.
            "mineotaur" => Self::Charges,
            "structopus" | "soup" | "dragon" => Self::Rises,
            "maybe" | "deadlock" => Self::Drops,
            "coat" => Self::Waits,
            "concierge" => Self::Rings,
            "delay" => Self::Arrives,
            other => [Self::Stomps, Self::Charges, Self::Rises, Self::Drops][other.bytes().map(usize::from).sum::<usize>() % 4],
        }
    }

    /// The moments when something heavy meets the ground.
    fn bangs(self) -> &'static [f32] {
        match self {
            Self::Stomps => &[0.45, 0.95, 1.45, 1.95],
            Self::Charges => &[1.45],
            Self::Rises => &[0.5, 1.0, 1.5],
            Self::Drops => &[0.9, 1.35],
            Self::Waits | Self::Rings | Self::Arrives => &[],
        }
    }

    /// Where it is: to the side of its place, above it (or below), and how much of it is still in the dark.
    fn place(self, t: f32, high: f32) -> (f32, f32, f32) {
        let part = |from: f32, to: f32| ((t - from) / (to - from)).clamp(0.0, 1.0);
        match self {
            Self::Stomps => {
                let step = (t / 0.5 + 0.1).floor().min(4.0);
                let own = ((t / 0.5 + 0.1).fract() / 0.9).min(1.0);
                let done = if step >= 4.0 { 4.0 } else { step + smooth(own) };
                let hop = if step >= 4.0 { 0.0 } else { (own * PI).sin() * 3.0 };
                ((4.0 - done) * 10.0, hop, 0.9 - done / 4.0 * 0.9)
            }
            Self::Charges => {
                let runs = part(1.05, 1.45);
                let back = smooth(part(1.55, THERE));
                (20.0 - 26.0 * runs * runs + 6.0 * back, (part(1.55, THERE) * PI).sin() * 1.5, 0.95 * (1.0 - runs))
            }
            Self::Rises => {
                // In three heaves.
                let heave = part(0.2, 0.7).min(1.0) + part(0.8, 1.2) + part(1.3, 1.8);
                ((t * 40.0).sin() * 0.4 * (1.0 - part(1.6, 1.9)), -high * (1.0 - smooth(heave / 3.0)), 0.5 * (1.0 - heave / 3.0))
            }
            Self::Drops => {
                let falls = part(0.4, 0.9);
                let hop = (part(0.9, 1.35) * PI).sin() * 5.0;
                (0.0, (1.0 - falls * falls) * 60.0 + hop, 0.0)
            }
            Self::Waits => (0.0, 0.0, 0.75 * (1.0 - part(1.0, 1.9))),
            Self::Rings => (0.0, 0.0, 0.0),
            // It gets slower and slower, and when it stands, it rolls back a bit.
            Self::Arrives => {
                let brakes = 1.0 - part(LATE, 1.85);
                (brakes * brakes * 76.0 - (part(1.82, THERE) * PI).sin() * 1.4, 0.0, 0.0)
            }
        }
    }

    /// What's heard, and in which second.
    pub fn noises(self, sprite: &str) -> Vec<(f32, Play)> {
        let mut all: Vec<(f32, Play)> = self.bangs().iter().map(|t| (*t, Noise::HeavyHit.loud(0.55).pitch(0.7))).collect();
        match self {
            Self::Stomps => all.push((0.0, Noise::WindUp.loud(0.5).pitch(0.6))),
            Self::Charges => all.extend([(0.2, Noise::WindUp.loud(0.7).pitch(0.7)), (1.05, Noise::Spin.loud(1.0).pitch(0.6)), (1.5, Noise::Clang.loud(0.5).pitch(0.6))]),
            Self::Rises => all.extend([(0.1, Noise::Stone.loud(1.0).pitch(0.6)), (0.8, Noise::Stone.loud(1.0).pitch(0.7)), (1.3, Noise::Crumble.loud(0.7))]),
            Self::Drops => all.extend([(0.3, Noise::Fall.loud(0.7)), (1.7, Noise::Door.loud(0.7))]),
            Self::Waits => all.extend([(0.0, Noise::Lint(1).loud(0.8)), (0.5, Noise::Paper.loud(1.0).pitch(0.6)), (0.9, Noise::Paper.loud(1.0).pitch(0.5)), (1.5, Noise::Applause.loud(0.5))]),
            Self::Rings => {
                all.extend(DINGS.map(|at| (at, Noise::Ding.loud(1.0))));
                all.push((COMES_UP.0, Noise::Creak.loud(1.0).pitch(0.7)));
            }
            // You hear it long before you see it.
            Self::Arrives => all.extend([
                (0.0, Noise::Toot.loud(0.45)),
                (0.35, Noise::Chug.loud(0.7).pitch(1.2)),
                (0.9, Noise::Chug.loud(1.1).pitch(0.9)),
                (0.8, Noise::Flutter.loud(0.7)),
                (1.0, Noise::Brakes.loud(1.0)),
                (1.85, Noise::Steam.loud(1.2)),
            ]),
        }
        all.push((THERE + 0.05, Noise::Voice(Throat::of(sprite, true), Mood::Hello).loud(1.1)));
        all.push((NAMED + 0.12, Noise::Anvil.loud(0.9).pitch(0.55)));
        all
    }
}

/// Letters made of dots, five high. Only what a name needs.
const LETTERS: [(char, [&str; 5]); 28] = [
    ('A', [" ## ", "#  #", "####", "#  #", "#  #"]),
    ('B', ["### ", "#  #", "### ", "#  #", "### "]),
    ('C', [" ###", "#   ", "#   ", "#   ", " ###"]),
    ('D', ["### ", "#  #", "#  #", "#  #", "### "]),
    ('E', ["###", "#  ", "## ", "#  ", "###"]),
    ('F', ["###", "#  ", "## ", "#  ", "#  "]),
    ('G', [" ###", "#   ", "# ##", "#  #", " ###"]),
    ('H', ["#  #", "#  #", "####", "#  #", "#  #"]),
    ('I', ["#", "#", "#", "#", "#"]),
    ('J', ["  #", "  #", "  #", "# #", " # "]),
    ('K', ["#  #", "# # ", "##  ", "# # ", "#  #"]),
    ('L', ["#  ", "#  ", "#  ", "#  ", "###"]),
    ('M', ["#   #", "## ##", "# # #", "#   #", "#   #"]),
    ('N', ["#  #", "## #", "# ##", "#  #", "#  #"]),
    ('O', [" ## ", "#  #", "#  #", "#  #", " ## "]),
    ('P', ["### ", "#  #", "### ", "#   ", "#   "]),
    ('Q', [" ## ", "#  #", "#  #", "# # ", " # #"]),
    ('R', ["### ", "#  #", "### ", "# # ", "#  #"]),
    ('S', [" ###", "#   ", " ## ", "   #", "### "]),
    ('T', ["###", " # ", " # ", " # ", " # "]),
    ('U', ["#  #", "#  #", "#  #", "#  #", " ## "]),
    ('V', ["# #", "# #", "# #", "# #", " # "]),
    ('W', ["#   #", "#   #", "# # #", "## ##", "#   #"]),
    ('X', ["# #", "# #", " # ", "# #", "# #"]),
    ('Y', ["# #", "# #", " # ", " # ", " # "]),
    ('Z', ["###", "  #", " # ", "#  ", "###"]),
    ('\'', ["#", "#", " ", " ", " "]),
    ('-', ["  ", "  ", "##", "  ", "  "]),
];

fn letter(c: char) -> Option<&'static [&'static str; 5]> {
    LETTERS.iter().find(|(l, _)| *l == c.to_ascii_uppercase()).map(|(_, rows)| rows)
}

/// How many dots a name needs from left to right.
fn long(name: &str) -> i32 {
    name.chars().map(|c| letter(c).map_or(2, |rows| rows[0].len() as i32) + 1).sum::<i32>() - 1
}

pub fn draw(game: &Game, buf: &mut Buffer, area: Rect, sprite: &str, name: &str, t: f32) {
    let Some(boss) = game.sprites.get(sprite) else { return };
    let come = Come::of(sprite);
    let mut scene = Scene::new(game, area, boss.height as i32 + 8);
    let (scale, ground, clock) = (scene.scale, scene.ground, scene.clock);
    let wide = scene.canvas.w as f32 / scale;
    // Every bang shakes the whole hall for a moment.
    let shake = come.bangs().iter().map(|b| if t >= *b { (1.0 - (t - b) / 0.3).max(0.0) } else { 0.0 }).fold(0.0, f32::max);
    let sway = (t * 80.0).sin() * shake * 1.2;
    let (you, home) = ((wide * 0.24).floor(), (wide * 0.66).floor());
    let scenery = scene.look.scenery;
    let lamps = [0.42, 0.92].map(|part| (scenery.lamp_near(wide * part), ground * 0.45));
    // The torches don't like it either.
    let calm = 0.24 + 0.2 * smooth((t / THERE).min(1.0)) - shake * 0.1;
    hall(&mut scene.canvas, scenery, &lamps.map(|(x, y)| (x * scale, y * scale)), calm, scale, clock);
    for (x, y) in lamps {
        lamps::draw(&mut scene.canvas, scenery.wall, (x * scale, y * scale), scale, clock);
    }

    let (side, up, dark) = come.place(t, boss.height as f32 + 2.0);
    if come == Come::Arrives {
        rails(&mut scene, home + side, boss.width as f32, t);
    }
    if come == Come::Rings {
        // Too fast at first, and then a bit slower. He isn't the youngest any more.
        let own = ((t - COMES_UP.0) / (COMES_UP.1 - COMES_UP.0)).clamp(0.0, 1.0);
        let down = ((1.0 - smooth(own)) * DESK as f32).round() as usize;
        let low = boss.ducked(DESK, down);
        draw_boss(&mut scene, if down > 0 { &low } else { boss }, sprite, (home, 0.0), 0.0, t);
        bell(&mut scene, home - 9.0, ground - 6.0, t);
    } else {
        draw_boss(&mut scene, boss, sprite, (home + side + sway, up), dark, t);
    }
    if come == Come::Arrives {
        steam(&mut scene, home, boss, t);
    }
    for bang in come.bangs() {
        dust(&mut scene, home + come.place(*bang, 0.0).0, boss.width as f32 * 0.5, t - bang);
    }
    if come == Come::Waits {
        curtain(&mut scene, home, boss.width as f32 * 0.5 + 9.0, smooth(((t - 0.5) / 1.3).clamp(0.0, 1.0)));
    }

    // You, and somebody who hides behind you.
    let hop = (shake * 2.0).round();
    let neck = scene.hero("body-stand", you, hop, Gaze::Ahead, if t > THERE && (clock * 1.7).sin() > 0.5 { 1.0 } else { 0.0 });
    let hand = (you + 5.0, neck + 3.0);
    let ready = smooth(((t - THERE) / 0.4).clamp(0.0, 1.0));
    scene.blade(hand, 0.5 - ready * 1.1);
    scene.arm(neck, you, hand);
    let moth = (you - 8.0 + (t * 25.0).sin() * 0.4, neck - 1.0 + (clock * 2.4).sin());
    let moth = if come == Come::Rings { rings(t, moth, (home - 9.0, ground - 8.0)) } else { moth };
    scene.moth(moth.0, moth.1, true);

    if t >= NAMED {
        // It gets darker up there, so that the name stands out.
        let high = scene.canvas.h / 4 + 2;
        for y in 0..high {
            let much = 0.6 * (1.0 - y as f32 / high as f32) * smooth(((t - NAMED) / 0.2).min(1.0));
            for x in 0..scene.canvas.w {
                scene.canvas.dot(x as f32, y as f32, 1.0, NIGHT, much);
            }
        }
        draw_name(&mut scene, name, t - NAMED);
    }
    scene.canvas.show(buf, area);
}

fn draw_boss(scene: &mut Scene, boss: &Sprite, name: &str, (x, up): (f32, f32), dark: f32, t: f32) {
    // A chest comes with its lid shut, looks around, and then opens it.
    let shut = scene.game.sprites.get(&format!("{name}-shut")).filter(|_| t < 1.7);
    let blinks = t > THERE && scene.clock % 3.3 < 0.13;
    let looks = shut.unwrap_or(boss).looking(if blinks { Gaze::Shut } else { Gaze::Left });
    let mut place = scene.place(x, scene.ground + 1.0 - up);
    if up >= 0.0 {
        scene.shadow(x, (boss.width as f32 * 0.5 - up * 0.2).max(3.0));
    }
    if t > THERE {
        let pose = moves::waiting(moves::habit(name), scene.clock);
        (place.tall, place.wide, place.lean) = (pose.tall, pose.wide, pose.lean);
        // It says hello, with its whole body.
        let hello = (1.0 - (t - THERE) / 0.5).max(0.0);
        place.tall += (hello * PI).sin() * 0.12;
    }
    place.tint = (NIGHT, dark);
    scene.canvas.outline(&looks, place, 0.5 * (1.0 - dark));
    scene.canvas.sprite(&looks, place, &|c| c);
    if dark > 0.3 {
        scene.eyes(&looks, x, scene.ground + 1.0 - up, dark);
    }
}

/// The rails, and the light in front of a train whose middle is at `x`. Behind everybody.
fn rails(scene: &mut Scene, x: f32, long: f32, t: f32) {
    let wide = (scene.canvas.w as f32 / scene.scale) as i32;
    let front = x - long * 0.5;
    for dx in 0..=wide {
        scene.dot(dx as f32, scene.ground + 0.5, if dx % 5 == 0 { (92, 74, 72) } else { (146, 152, 176) }, 0.9);
    }
    // The lamp gets here before the train does.
    let there = smooth((t / 0.5).min(1.0)) * 0.34;
    let high = scene.ground - 6.0;
    for dx in 0..46 {
        let half = 1.5 + dx as f32 * 0.2;
        for dy in -(half as i32)..=half as i32 {
            let much = there * (1.0 - dx as f32 / 46.0) * (1.0 - (dy as f32 / (half + 1.0)).abs() * 0.6);
            scene.dot(front - dx as f32, high + dy as f32, (255, 232, 168), much);
        }
    }
}

/// Clouds from the chimney, sparks from the brakes, and a lot of steam at both sides as soon as it stands. Each cloud
/// knows when it was made, and where the train was at that moment.
fn steam(scene: &mut Scene, home: f32, boss: &Sprite, t: f32) {
    let own = |n: i32, salt: i32| ((n * 379 + salt * 151) * 613 % 1009) as f32 / 1009.0;
    let (long, high, chimney) = (boss.width as f32, boss.height as f32, boss.chimney());
    for n in 0..34 {
        let born = LATE + n as f32 * 0.1;
        let age = (t - born) / 1.3;
        if !(0.0..1.0).contains(&age) || (born > THERE && n % 3 > 0) {
            continue;
        }
        let x = home + Come::Arrives.place(born, 0.0).0 + chimney + age * (4.0 + own(n, 1) * 5.0);
        let y = scene.ground - high - age.sqrt() * (6.0 + own(n, 2) * 5.0);
        let size = (0.8 + age * 2.2) as i32;
        for (dx, dy) in (-size..=size).flat_map(|dx| (-size..=size).map(move |dy| (dx, dy))).filter(|(dx, dy)| dx * dx + dy * dy <= size * size + 1) {
            scene.dot(x + dx as f32, y + dy as f32, if dy < 0 { (236, 236, 244) } else { (176, 178, 200) }, (1.0 - age) * 0.55);
        }
    }
    // The wind that it pushes along: old tickets, and they turn over in the air.
    for n in 0..9 {
        let age = (t - 0.7 - n as f32 * 0.11) / 1.15;
        if (0.0..1.0).contains(&age) {
            let x = home + 34.0 - age * (62.0 + own(n, 8) * 30.0);
            let y = scene.ground - 3.0 - own(n, 9) * 17.0 - (age * PI).sin() * 5.0 + (age * 14.0 + n as f32).sin() * 1.4;
            let turned = (age * 17.0 + n as f32).sin();
            let color = [(238, 226, 196), (232, 168, 150), (176, 206, 226)][n as usize % 3];
            for d in -1..=1 {
                scene.dot(x + d as f32, y + d as f32 * turned, color, 0.9);
                scene.dot(x + d as f32, y + d as f32 * turned + 1.0, color, turned.abs() * 0.8);
            }
        }
    }
    for n in 0..26 {
        let age = (t - 1.0 - n as f32 * 0.03) / 0.3;
        if (0.0..1.0).contains(&age) {
            let x = home + Come::Arrives.place(t, 0.0).0 + (own(n, 3) - 0.5) * long * 0.7 - age * 7.0;
            scene.dot(x, scene.ground - age * (1.0 - age) * 12.0 * own(n, 4), if n % 2 == 0 { (255, 236, 150) } else { (246, 140, 54) }, 1.0 - age);
        }
    }
    for n in 0..64 {
        let age = (t - 1.84 - own(n, 5) * 0.25) / 0.9;
        if (0.0..1.0).contains(&age) {
            let way = if n % 2 == 0 { 1.0 } else { -1.0 };
            let x = home + way * (long * 0.42 + age.sqrt() * (5.0 + own(n, 6) * 12.0));
            let y = scene.ground - own(n, 7) * 5.0 * age - age * age * 3.0;
            for (dx, dy) in [(0.0, 0.0), (1.0, 0.0), (0.0, -1.0), (1.0, -1.0)] {
                scene.dot(x + dx, y + dy, (226, 228, 238), (1.0 - age) * 0.7);
            }
        }
    }
}

/// A small bell on a desk. It jumps a little when it's hit.
fn bell(scene: &mut Scene, x: f32, y: f32, t: f32) {
    let brass = (232, 188, 92);
    let hit = DINGS.iter().any(|at| (0.0..0.07).contains(&(t - at)));
    for dx in -1..=1 {
        scene.dot(x + dx as f32, y - 0.5, (112, 76, 40), 1.0);
        scene.dot(x + dx as f32, y - 1.5, if dx == -1 { (255, 236, 170) } else { brass }, 1.0);
    }
    scene.dot(x, y - if hit { 1.5 } else { 2.5 }, brass, 1.0);
    for at in DINGS {
        let own = (t - at) / 0.3;
        for (dx, dy) in [(-3.0, -2.0), (0.0, -4.0), (3.0, -2.0)] {
            if (0.0..1.0).contains(&own) {
                scene.dot(x + dx * (1.0 + own), y - 1.0 + dy * (0.6 + own), (255, 236, 170), 1.0 - own);
            }
        }
    }
}

/// Lint has always wanted to do this. Where it is when it isn't at `home`: on the bell, three times, and then very
/// quickly back behind you.
fn rings(t: f32, home: (f32, f32), bell: (f32, f32)) -> (f32, f32) {
    let there = smooth((t / DINGS[0]).min(1.0)) * (1.0 - smooth(((t - DINGS[2] - 0.2) / 0.45).clamp(0.0, 1.0)));
    // Between two landings it's in the air.
    let hop = DINGS.windows(2).map(|w| ((t - w[0]) / (w[1] - w[0]), w[1] - w[0])).find(|(own, _)| (0.0..1.0).contains(own));
    let up = hop.map_or(0.0, |(own, long)| (own * PI).sin() * long * 14.0) + (there * PI).sin() * 6.0;
    (home.0 + (bell.0 - home.0) * there, home.1 + (bell.1 - home.1) * there - up)
}

/// What a heavy foot kicks up.
fn dust(scene: &mut Scene, x: f32, half: f32, since: f32) {
    let own = since / 0.7;
    if !(0.0..1.0).contains(&own) {
        return;
    }
    for i in 0..14 {
        let way = if i % 2 == 0 { 1.0 } else { -1.0 };
        let far = half * 0.7 + own.sqrt() * (4.0 + (i * 5 % 9) as f32);
        let up = (own * PI).sin() * (1.0 + (i * 3 % 5) as f32 * 0.8);
        scene.dot(x + way * far, scene.ground - up, (176, 158, 156), (1.0 - own) * 0.8);
    }
}

/// Two halves of a curtain. `open` goes from 0 to 1.
fn curtain(scene: &mut Scene, x: f32, half: f32, open: f32) {
    let red = (150, 46, 60);
    for y in 0..scene.ground as i32 {
        for dx in 0..=half as i32 {
            // Each half gets narrower, and its folds get closer.
            let still = half * (1.0 - open * 0.8);
            if dx as f32 > still {
                continue;
            }
            let fold = (dx as f32 * (1.1 + open * 1.4) + (y as f32 * 0.12).sin() * 0.6).sin() * 0.5 + 0.5;
            let color = mix(mix(red, NIGHT, 0.55), red, fold);
            let hem = y >= scene.ground as i32 - 2;
            for x in [x - half + dx as f32, x + half - dx as f32] {
                scene.dot(x, y as f32, if hem { mix(color, (214, 164, 74), 0.5) } else { color }, 1.0);
            }
        }
    }
}

/// The name comes down letter by letter, and stays there with a shine on it.
fn draw_name(scene: &mut Scene, name: &str, since: f32) {
    let (w, scale) = (scene.canvas.w, scene.scale as i32);
    let dots = long(name);
    // As big as the picture's own dots if that fits, and smaller if it doesn't.
    let size = (1..=scale + 1).rev().find(|s| dots * s + 4 <= w && 5 * s + 4 <= scene.canvas.h / 4).unwrap_or(1);
    let (mut x, top) = ((w - dots * size) / 2, 2 * size);
    for (i, c) in name.chars().enumerate() {
        let Some(rows) = letter(c) else {
            x += 3 * size;
            continue;
        };
        let falls = ((since - i as f32 * 0.03) / 0.16).clamp(0.0, 1.0);
        let up = ((1.0 - falls * falls) * 14.0) as i32 * size;
        for (row, line) in rows.iter().enumerate() {
            for (column, _) in line.chars().enumerate().filter(|(_, c)| *c == '#') {
                let (px, py) = (x + column as i32 * size, top - up + row as i32 * size);
                // A shine walks across it now and then.
                let shine = 1.0 - ((px + py) as f32 / w as f32 * 6.0 - (since * 2.2) % 9.0).abs().min(1.0);
                let color: Rgb = mix(mix((255, 214, 104), (224, 84, 58), row as f32 / 4.0), (255, 255, 240), shine * 0.8);
                let size = size as f32;
                scene.canvas.dot((px + 1) as f32, (py + 1) as f32, size, (10, 6, 14), 0.7 * falls);
                scene.canvas.dot(px as f32, py as f32, size, color, falls);
            }
        }
        x += (rows[0].len() as i32 + 1) * size;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::Role;
    use crate::rng::Rng;

    /// Every boss, on every floor, at any moment, in small and big windows.
    #[test]
    fn every_boss_can_come_in() {
        let mut game = Game::new(None, Rng::new(1)).unwrap();
        for floor in 1..=game.floors.len() {
            game.enter_floor(floor);
            let boss = game.floor().with_role(Role::Boss).next().unwrap().clone();
            for (width, height) in [(80, 17), (120, 26), (200, 40)] {
                let area = Rect::new(0, 0, width, height);
                assert!(long(&boss.name) + 4 <= width as i32, "{} is too long for the smallest window", boss.name);
                let picture = |t: f32| {
                    let mut buf = Buffer::empty(area);
                    draw(&game, &mut buf, area, &boss.sprite, &boss.name, t);
                    buf
                };
                assert_ne!(picture(0.0), picture(THERE), "{} doesn't come in", boss.name);
                for moment in 0..50 {
                    picture(moment as f32 * 0.09);
                }
            }
        }
    }

    #[test]
    fn it_ends_where_it_belongs() {
        for come in [Come::Stomps, Come::Charges, Come::Rises, Come::Drops, Come::Waits, Come::Rings, Come::Arrives] {
            let (side, up, dark) = come.place(THERE + 0.01, 22.0);
            assert!(side.abs() < 0.5 && up.abs() < 0.1 && dark < 0.05, "{come:?}: {side}, {up}, {dark}");
        }
    }

    #[test]
    fn every_name_can_be_written() {
        let game = Game::new(None, Rng::new(1)).unwrap();
        for boss in game.floors.iter().flat_map(|f| f.with_role(Role::Boss)) {
            for c in boss.name.chars().filter(|c| *c != ' ') {
                assert!(letter(c).is_some(), "there's no {c} for {}", boss.name);
            }
        }
        for (c, rows) in LETTERS {
            assert!(rows.iter().all(|r| r.len() == rows[0].len()), "{c} is crooked");
        }
    }
}
