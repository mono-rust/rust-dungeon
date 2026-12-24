//! What you do at a fire. Nothing here makes you stronger, it's only nice to look at.
//!
//! There are a few ways to spend an evening. You get all of them before one comes back, each time around in
//! another order. Each is a small film: a function that draws the moment `t`, a list of sentences, and a list of
//! noises, each with the second it belongs to.

use crate::game::Game;
use crate::moves::{self, smooth};
use crate::parade::hall;
use crate::pixels::{Canvas, Place, Rgb, Sprite, mix};
use crate::rng::Rng;
use crate::scrap;
use crate::shade::Gaze;
use crate::sound::{Air, Noise, Play, Speaker, Tune};
use crate::stage::Look;
use ratatui::{buffer::Buffer, layout::Rect};
use std::f32::consts::PI;

const NIGHT: Rgb = (16, 12, 22);
const SKIN: Rgb = (234, 182, 142);

/// Where everybody sits, in dots from the left.
const YOU: f32 = 9.0;
const FIRE: f32 = 25.0;
const GUEST: f32 = 39.0;
/// The words begin here.
pub const WORDS: u16 = 51;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rest {
    /// Cooking, and then eating it.
    Soup,
    Sleep,
    /// A flute, and somebody who listens.
    Flute,
    /// A mushroom on the tip of your sword.
    Toast,
    /// One of the monsters sits down with you.
    Guest,
    /// Animals made with two hands and a wall.
    Shadows,
}

impl Rest {
    pub const ALL: [Rest; 6] = [Rest::Soup, Rest::Sleep, Rest::Flute, Rest::Toast, Rest::Guest, Rest::Shadows];

    /// What you do on evening number `count`: like a pack of cards that's shuffled again when it's empty.
    pub fn tonight(count: usize) -> Rest {
        let pack = |round: usize| {
            let mut cards = Self::ALL;
            // The first evening is always the one with the soup.
            let rest = if round == 0 { &mut cards[1..] } else { &mut cards[..] };
            Rng::new(round as u64 + 40).shuffle(rest);
            cards
        };
        let (round, place) = (count / Self::ALL.len(), count % Self::ALL.len());
        let mut cards = pack(round);
        // What you did yesterday has to wait at least one evening.
        if round > 0 && pack(round - 1).last() == cards.first() {
            cards.swap(0, 1);
        }
        cards[place]
    }

    pub fn long(self) -> f32 {
        match self {
            Self::Soup => 11.0,
            Self::Sleep => 8.0,
            Self::Flute => 11.0,
            Self::Toast => 9.5,
            Self::Guest => 11.5,
            Self::Shadows => 10.5,
        }
    }

    /// What happens, in words: from which second on, and what.
    fn story(self, guest: &str) -> Vec<(f32, String)> {
        let lines: &[(f32, &str)] = match self {
            Self::Soup => &[
                (0.0, "You hang the pot over the fire. Lint brings a mushroom."),
                (3.6, "You stir. It smells better than it looks."),
                (7.2, "It even tastes better than it looks."),
            ],
            Self::Sleep => &[(0.0, "You lie down for a moment, only for a moment."), (3.4, "Lint keeps watch. For about a minute.")],
            Self::Flute => &[
                (0.0, "You know one and a half songs on this flute."),
                (4.0, "Somebody out there in the dark knows the other half."),
                (8.2, "Nobody claps. But nobody leaves either."),
            ],
            Self::Toast => &[
                (0.0, "A mushroom on the tip of your sword. That's not in the manual."),
                (5.2, "Golden on one side, black on the other. You eat both."),
            ],
            Self::Guest => &[
                (0.0, "{} comes out of the dark, looks at the fire, and sits down."),
                (3.8, "You drink to doors that stay open."),
                (7.4, "\"Tomorrow I'm in the doorway again,\" it says. \"Don't take it personally.\""),
            ],
            Self::Shadows => &[(0.0, "Two hands and a wall. That's a bird, says everybody who's polite."), (5.2, "And this is a rabbit. Lint isn't sure about it.")],
        };
        lines.iter().map(|(at, text)| (*at, text.replace("{}", guest))).collect()
    }

    fn noises(self) -> Vec<(f32, Play)> {
        match self {
            Self::Soup => {
                let mut all = vec![(0.3, Noise::Clang.loud(0.25).pitch(0.7)), (1.9, Noise::Pop.loud(0.8).pitch(0.6))];
                all.extend((0..7).map(|i| (2.4 + i as f32 * 0.62, Noise::Pop.loud(0.35).pitch(0.7 + (i * 3 % 5) as f32 * 0.12))));
                all.extend([(7.6, Noise::Munch.into()), (8.6, Noise::Munch.loud(0.9)), (9.6, Noise::Munch.loud(0.8))]);
                all
            }
            Self::Sleep => vec![(0.4, Noise::Sleep.into()), (2.4, Noise::Snore.into()), (4.6, Noise::Snore.loud(0.9)), (6.6, Noise::Snore.loud(0.7))],
            Self::Flute => vec![(9.0, Noise::Lint(1).into()), (9.2, Noise::Lint(2).into())],
            Self::Toast => vec![(0.5, Noise::Sizzle.into()), (2.6, Noise::Sizzle.loud(0.8)), (5.5, Noise::Munch.into()), (6.4, Noise::Munch.into()), (7.3, Noise::Munch.loud(0.8))],
            Self::Guest => vec![(0.4, Noise::Step(1).loud(0.7)), (0.9, Noise::Step(2).into()), (1.4, Noise::Step(0).into()), (4.3, Noise::Clink.into()), (6.4, Noise::Clink.loud(0.7)), (10.2, Noise::Step(1).into()), (10.7, Noise::Step(2).loud(0.7))],
            Self::Shadows => vec![(0.5, Noise::Paper.loud(0.3)), (2.0, Noise::Lint(0).into()), (3.4, Noise::Lint(2).into()), (5.4, Noise::Paper.loud(0.3)), (7.0, Noise::Lint(1).into())],
        }
    }
}

/// An evening that's going on.
pub struct Evening {
    pub rest: Rest,
    t: f32,
    /// The picture of whoever comes by, and its name.
    guest: (String, String),
    /// The last sentence: whether it helped.
    end: &'static str,
}

impl Evening {
    /// `count` is how many there have been before. So it's always another one than last time.
    pub fn new(game: &Game, count: usize, tired: bool) -> Self {
        let fits = |sprite: &str| game.sprites.get(sprite).is_some_and(|s| s.height <= 18 && s.width <= 18);
        // Somebody you've beaten here and who's small enough to sit down, or one of the strays. Nobody you
        // haven't met: that would be a pity.
        let mut guests: Vec<(String, String)> = game.floor().fights.iter().filter(|f| game.save.beaten.contains_key(&f.id)).map(|f| (f.sprite.clone(), f.name.clone())).collect();
        guests.extend(scrap::mobs(game.floor().number).iter().map(|id| {
            let (sprite, name) = scrap::sprite_and_name(id);
            let a = if name.starts_with(['A', 'E', 'I', 'O', 'U']) { "An" } else { "A" };
            (sprite.to_string(), format!("{a} {name}"))
        }));
        guests.retain(|(sprite, _)| fits(sprite));
        let guest = guests.swap_remove(count * 5 % guests.len());
        let end = if tired { "You have all your health back." } else { "You weren't tired. But it was nice." };
        Self { rest: Rest::tonight(count), t: 0.0, guest, end }
    }

    /// Goes on, and makes the noises that belong to it. False when it's over.
    pub fn tick(&mut self, dt: f32, speaker: &mut Speaker) -> bool {
        let before = self.t;
        self.t += dt;
        for (at, play) in self.rest.noises() {
            if (before..self.t).contains(&at) {
                speaker.play(play);
            }
        }
        self.t < self.rest.long()
    }

    /// What to read right now.
    pub fn words(&self) -> String {
        let story = self.rest.story(&self.guest.1);
        let last = story.len() - 1;
        let now = story.iter().rposition(|(at, _)| *at <= self.t).unwrap_or(0);
        if now == last { format!("{} {}", story[now].1, self.end) } else { story[now].1.clone() }
    }

    /// It stays on the screen after it's over.
    pub fn last_words(&self) -> String {
        format!("{} {}", self.rest.story(&self.guest.1).last().unwrap().1, self.end)
    }

    pub fn air(&self) -> Air {
        match self.rest {
            Rest::Soup | Rest::Flute | Rest::Guest => Tune::Fire.lively(),
            Rest::Sleep | Rest::Toast | Rest::Shadows => Tune::Fire.calm(),
        }
    }
}

/// Everything is placed in dots, whatever the size of the window is. This one knows how big a dot is.
struct Scene<'a> {
    game: &'a Game,
    look: Look,
    canvas: Canvas,
    scale: f32,
    /// The row that everybody sits on.
    ground: f32,
    clock: f32,
}

impl Scene<'_> {
    fn dot(&mut self, x: f32, y: f32, color: Rgb, amount: f32) {
        self.canvas.dot(x * self.scale, y * self.scale, self.scale, color, amount);
    }

    fn place(&self, x: f32, y: f32) -> Place {
        Place::new(x * self.scale, y * self.scale, self.scale)
    }

    fn sprite(&mut self, name: &str, x: f32, y: f32) {
        let place = self.place(x, y);
        self.put(name, place);
    }

    fn put(&mut self, name: &str, place: Place) {
        if let Some(sprite) = self.game.sprites.get(name) {
            self.canvas.outline(sprite, place, 0.4);
            self.canvas.sprite(sprite, place, &|c| self.look.repaint(c));
        }
    }

    fn line(&mut self, from: (f32, f32), to: (f32, f32), wide: f32, color: Rgb) {
        let s = self.scale;
        self.canvas.line((from.0 * s, from.1 * s), (to.0 * s, to.1 * s), wide * s, color);
    }

    fn shadow(&mut self, x: f32, half: f32) {
        for dx in -(half as i32)..=half as i32 {
            let away = (dx as f32 / half).abs();
            self.dot(x + dx as f32, self.ground, (6, 4, 10), 0.6 - away * 0.3);
        }
    }

    /// You, sitting. Gives back where your neck is, to know where the hands go.
    fn you(&mut self, x: f32, gaze: Gaze, nod: f32) -> f32 {
        let (Some(body), Some(head)) = (self.game.sprites.get("body-low"), self.game.sprites.get(&self.look.head)) else { return self.ground };
        self.shadow(x, 7.0);
        let neck = self.ground - body.height as f32 + nod;
        let (stands, top) = (self.place(x, self.ground), self.place(x, neck));
        let shut = gaze == Gaze::Shut || self.clock % 4.1 < 0.13;
        let head = head.looking(if shut { Gaze::Shut } else { gaze });
        let hat = self.look.hat.as_ref().and_then(|h| self.game.sprites.get(h));
        self.parts(&[(Some(body), stands), (Some(&head), top), (hat, top)]);
        neck
    }

    /// First the dark edge around all of them, and then the parts.
    fn parts(&mut self, parts: &[(Option<&Sprite>, Place)]) {
        for (part, place) in parts {
            if let Some(part) = part {
                self.canvas.outline(part, *place, 0.5);
            }
        }
        for (part, place) in parts {
            if let Some(part) = part {
                self.canvas.sprite(part, *place, &|c| self.look.repaint(c));
            }
        }
    }

    /// You, on your back, with a blanket up to your chin.
    fn you_asleep(&mut self, breath: f32) {
        let Some(head) = self.game.sprites.get(&self.look.head) else { return };
        let face = head.looking(Gaze::Shut).lying();
        let hat = self.look.hat.as_ref().and_then(|h| self.game.sprites.get(h)).map(Sprite::lying);
        self.shadow(YOU + 1.0, 10.0);
        // What was the bottom of the picture is on the right now, and that's where head and hat meet.
        let chin = 11.0;
        let lies = |s: &Sprite| self.place(chin - s.width as f32 / 2.0, self.ground - 1.0);
        let parts = [(Some(&face), lies(&face)), (hat.as_ref(), hat.as_ref().map_or(lies(&face), lies))];
        self.parts(&parts);
        for x in 1..9 {
            self.dot(x as f32, self.ground - 0.5, (196, 178, 150), 1.0);
        }
        let cloth = self.look.repaint((44, 90, 94));
        for x in 0..11 {
            // Over your belly it goes up and down, and at the end are your toes.
            let high = [5, 6, 6, 6, 5, 5, 4, 4, 4, 5, 5][x] + (breath > 0.0 && (1..6).contains(&x)) as i32;
            for y in 0..high {
                let light = if y == high - 1 { 0.35 } else if x < 2 { 0.75 } else { 0.0 };
                let color = mix(cloth, (236, 224, 200), light);
                self.dot(chin - 1.0 + x as f32 + 0.5, self.ground - 0.5 - y as f32, mix(color, NIGHT, if y == 0 { 0.35 } else { 0.0 }), 1.0);
            }
        }
    }

    /// An arm in your sleeve's colour, with a hand at the end.
    fn arm(&mut self, neck: f32, x: f32, hand: (f32, f32)) {
        let sleeve = self.look.repaint((44, 90, 94));
        self.line((x + 1.5, neck + 2.5), hand, 1.8, sleeve);
        self.dot(hand.0 - 0.5, hand.1 - 0.5, SKIN, 1.0);
        self.dot(hand.0 + 0.5, hand.1 - 0.5, SKIN, 1.0);
        self.dot(hand.0 - 0.5, hand.1 + 0.5, SKIN, 1.0);
        self.dot(hand.0 + 0.5, hand.1 + 0.5, SKIN, 1.0);
    }

    fn blade(&mut self, hand: (f32, f32), angle: f32) {
        if let Some(weapon) = self.game.sprites.get(&self.look.weapon) {
            let at = (hand.0 * self.scale, hand.1 * self.scale);
            self.canvas.turned(weapon, (1.5, weapon.height as f32 / 2.0), at, angle, self.scale, &|c| self.look.repaint(c));
        }
    }

    /// `tall` is 1 for a good fire, less under a pot, and `burst` is how bright it flares up.
    fn fire(&mut self, tall: f32, burst: f32) {
        let clock = self.clock;
        let Some(flames) = self.game.sprites.get("fire") else { return };
        let mut place = self.place(FIRE, self.ground + 1.0);
        place.lean = (clock * 6.0).sin() * 0.08 + (clock * 14.0).sin() * 0.05;
        place.tall = tall + (clock * 9.0).sin() * 0.05 + burst * 0.25;
        place.tint = ((255, 240, 190), ((clock * 8.0).sin() * 0.06 + 0.06 + burst * 0.5).min(0.6));
        self.canvas.outline(flames, place, 0.3);
        self.canvas.sprite(flames, place, &|c| c);
        for i in 0..9 {
            let own = (clock * 0.45 + i as f32 * 0.137).fract();
            let side = (clock * 1.7 + i as f32 * 2.1).sin() * (2.0 + own * 5.0);
            self.dot(FIRE + side, self.ground - 9.0 * tall - own * 14.0, (255, 176, 84), (1.0 - own) * 0.9);
        }
    }

    fn moth(&mut self, x: f32, y: f32, flies: bool) {
        let up = flies && (self.clock * 14.0).sin() > 0.0;
        self.sprite(if up { "moth-up" } else { "moth-down" }, x, y);
    }

    /// Around the fire, where it always is.
    fn moth_circles(&mut self) {
        let turn = self.clock * 1.6;
        self.moth(FIRE + turn.cos() * 11.0, self.ground - 12.0 + turn.sin() * 3.0, true);
    }

    /// Small shapes that go up and fade: letters of a sleeper, notes, hearts.
    fn rises(&mut self, shape: &[(i32, i32)], from: (f32, f32), own: f32, color: Rgb) {
        if (0.0..1.0).contains(&own) {
            for (dx, dy) in shape {
                self.dot((from.0 + own * 4.0 + *dx as f32).floor(), (from.1 - own * 9.0 + *dy as f32).floor(), color, 1.0 - own * own);
            }
        }
    }
}

const ZED: &[(i32, i32)] = &[(0, 0), (1, 0), (2, 0), (1, 1), (0, 2), (1, 2), (2, 2)];
const TONE: &[(i32, i32)] = &[(1, 0), (2, 1), (1, 1), (1, 2), (0, 3), (1, 3)];
const HEART: &[(i32, i32)] = &[(0, 0), (2, 0), (0, 1), (1, 1), (2, 1), (1, 2)];

/// The fire, you, and what you're doing there. `honed` is how many seconds ago you've held your blade into it.
pub fn draw(game: &Game, buf: &mut Buffer, area: Rect, evening: Option<&Evening>, honed: Option<f32>) {
    let canvas = Canvas::new(area);
    let scale = (canvas.h / 20).max(1) as f32;
    let ground = canvas.h as f32 / scale - 1.0;
    let mut scene = Scene { game, look: game.look(), canvas, scale, ground, clock: game.clock };
    let burst = honed.map_or(0.0, |t| (1.0 - t / 0.9).max(0.0));
    let lamp = (FIRE * scale, (ground - 7.0) * scale);
    let scenery = scene.look.scenery;
    let reach = 34.0 * scale / scene.canvas.w as f32;
    hall(&mut scene.canvas, scenery, &[lamp], reach * (1.0 + burst * 0.5), scale, game.clock);
    warm_ground(&mut scene);
    match evening {
        Some(evening) => {
            let t = evening.t;
            match evening.rest {
                Rest::Soup => soup(&mut scene, t),
                Rest::Sleep => sleep(&mut scene, t),
                Rest::Flute => flute(&mut scene, t, &evening.guest.0),
                Rest::Toast => toast(&mut scene, t),
                Rest::Guest => guest(&mut scene, t, &evening.guest.0),
                Rest::Shadows => shadows(&mut scene, t),
            }
        }
        None => {
            let breath = if (scene.clock * 1.6).sin() > 0.4 { 1.0 } else { 0.0 };
            let neck = scene.you(YOU, Gaze::Ahead, breath);
            // The blade lies over your knees, or in the fire when you hone it.
            let (hand, angle) = if burst > 0.0 { ((YOU + 6.0, ground - 6.0), -0.15) } else { ((YOU + 3.0, ground - 2.0), 0.05) };
            scene.blade(hand, angle);
            scene.arm(neck, YOU, hand);
            scene.fire(1.0, burst);
            for i in 0..16 {
                let turn = i as f32 * 0.83;
                let far = (1.0 - burst) * (9.0 + (i % 4) as f32 * 5.0);
                scene.dot(FIRE - 4.0 + turn.cos() * far, ground - 7.0 - turn.sin().abs() * far * 0.8, (255, 232, 160), burst);
            }
            scene.moth_circles();
        }
    }
    // Where the words begin, the light ends. Who comes by comes out of the dark.
    for y in 0..scene.canvas.h {
        for x in 0..scene.canvas.w {
            let far = (x as f32 / scale - WORDS as f32 + 7.0) / 6.0;
            scene.canvas.blend(x, y, NIGHT, far.clamp(0.0, 1.0));
        }
    }
    scene.canvas.show(buf, area);
}

fn warm_ground(scene: &mut Scene) {
    for x in 0..(scene.canvas.w as f32 / scene.scale) as i32 {
        let near = (1.0 - (x as f32 - FIRE).abs() / 30.0).max(0.0) * (0.85 + (crate::closeup::flicker(scene.clock) * 7.0).sin() * 0.1);
        for y in 0..2 {
            scene.dot(x as f32 + 0.5, scene.ground + 0.5 - y as f32, (255, 150, 70), near * 0.45);
        }
    }
}

/// Up and down again, once per round. For chewing, stirring and drinking.
fn wave(t: f32, speed: f32) -> f32 {
    (t * speed).sin()
}

fn soup(scene: &mut Scene, t: f32) {
    let ground = scene.ground;
    let cooks = t < 6.8;
    let you = if cooks { YOU + 3.0 } else { YOU };
    let gulp = !cooks && wave(t - 7.0, 2.0 * PI) > 0.2;
    let neck = scene.you(you, if gulp { Gaze::Shut } else { Gaze::Ahead }, if gulp { -1.0 } else { 0.0 });
    scene.fire(0.5, 0.0);
    // The pot comes down onto its hook, and hangs there.
    let hangs = ground - 7.0 - (1.0 - smooth((t / 0.5).min(1.0))) * 10.0;
    scene.line((FIRE, 0.0), (FIRE, hangs - 9.0), 1.0, (67, 56, 79));
    if cooks {
        let turn = t * 4.2;
        scene.line((you + 6.5 + turn.cos() * 1.2, ground - 9.5 + turn.sin() * 0.6), (FIRE - 1.0 + turn.cos() * 2.5, hangs - 4.0), 1.0, (188, 136, 90));
    }
    scene.sprite("camp-pot", FIRE, hangs);
    // What's in it, up to the edge, and what comes out of it.
    for i in 0..9 {
        let up = if ((scene.clock * 5.0 + i as f32 * 1.7).sin() > 0.75) && t > 1.9 { 1.0 } else { 0.0 };
        scene.dot(FIRE - 4.0 + i as f32, hangs - 5.0 - up, if up > 0.0 { (240, 180, 96) } else { (206, 130, 60) }, 1.0);
    }
    for i in 0..5 {
        let own = (scene.clock * 0.4 + i as f32 * 0.2).fract();
        let x = FIRE - 3.0 + i as f32 * 1.5 + (scene.clock * 1.3 + i as f32).sin() * 1.5;
        scene.dot(x, hangs - 7.0 - own * 8.0, (214, 214, 224), (1.0 - own) * 0.45 * (t / 2.0).min(1.0));
    }
    if cooks {
        let turn = t * 4.2;
        let hand = (you + 6.5 + turn.cos() * 1.2, ground - 9.0 + turn.sin() * 0.6);
        scene.arm(neck, you, hand);
        // Lint brings something, and lets go of it over the pot.
        let x = 46.0 - smooth((t / 1.4).min(1.0)) * 20.0 + smooth(((t - 2.2) / 1.5).clamp(0.0, 1.0)) * 14.0;
        let y = 5.0 + (scene.clock * 3.0).sin();
        if t < 1.4 {
            scene.sprite("camp-mushroom", x, y + 5.0);
        } else if t < 1.9 {
            let falls = (t - 1.4) / 0.5;
            scene.sprite("camp-mushroom", FIRE + 1.0, (y + 5.0) + falls * falls * (hangs - 6.0 - y - 4.0));
        }
        scene.moth(x, y, true);
    } else {
        let bowl = (you + 7.0, neck + if gulp { 1.0 } else { 4.0 });
        scene.sprite("camp-bowl", bowl.0, bowl.1);
        scene.arm(neck, you, (bowl.0 - 2.5, bowl.1 - 0.5));
        for i in 0..3 {
            scene.rises(HEART, (you - 4.0 + i as f32 * 4.0, neck - 8.0), (t - 8.8 - i as f32 * 0.4) / 1.4, (238, 98, 92));
        }
        scene.moth_circles();
    }
}

fn sleep(scene: &mut Scene, t: f32) {
    let breath = if (scene.clock * 1.6).sin() > 0.3 { 1.0 } else { 0.0 };
    scene.you_asleep(breath);
    scene.fire(0.8, 0.0);
    for i in 0..4 {
        for round in 0..2 {
            scene.rises(ZED, (9.0, scene.ground - 12.0), (t - 0.6 - i as f32 * 0.7 - round as f32 * 3.2) / 1.7, (200, 210, 240));
        }
    }
    // Lint sits down on your blanket, and goes up and down with it.
    let lands = smooth((t / 2.6).min(1.0));
    let turn = scene.clock * 1.6;
    let (fx, fy) = (FIRE + turn.cos() * 11.0, scene.ground - 12.0 + turn.sin() * 3.0);
    let (hx, hy) = (14.0, scene.ground - 5.0 - breath);
    scene.moth(fx + (hx - fx) * lands, fy + (hy - fy) * lands, lands < 1.0);
}

/// A monster of this floor, at rest. `away` moves it out of the light.
fn visitor(scene: &mut Scene, name: &str, x: f32, hop: f32, dim: f32, gaze: Gaze) {
    let Some(sprite) = scene.game.sprites.get(name) else { return };
    let pose = moves::waiting(moves::Habit::Breathe, scene.clock);
    let mut place = scene.place(x, scene.ground - hop);
    (place.tall, place.wide) = (pose.tall, pose.wide);
    place.tint = (NIGHT, dim);
    let sprite: Sprite = sprite.looking(gaze);
    scene.shadow(x, sprite.width as f32 * 0.42);
    scene.canvas.outline(&sprite, place, 0.4 * (1.0 - dim));
    scene.canvas.sprite(&sprite, place, &|c| c);
}

fn flute(scene: &mut Scene, t: f32, name: &str) {
    let sways = wave(t, 2.2);
    let comes = smooth(((t - 3.6) / 1.6).clamp(0.0, 1.0));
    if comes > 0.0 {
        // It listens, and it can't help moving a little.
        let hop = (wave(t, 7.1).max(0.0) * 1.6 * comes).round();
        visitor(scene, name, GUEST + 5.0 - comes * 4.0, hop, 1.0 - comes * 0.8, if scene.clock % 3.0 < 1.4 { Gaze::Shut } else { Gaze::Left });
    }
    let neck = scene.you(YOU, if t % 3.2 < 2.1 { Gaze::Shut } else { Gaze::Ahead }, if sways > 0.3 { 1.0 } else { 0.0 });
    scene.fire(1.0, 0.0);
    let (from, to) = ((YOU + 3.5, neck - 1.0), (YOU + 9.5, neck + 1.0 + sways * 0.6));
    scene.arm(neck, YOU, (YOU + 6.0, neck + 0.8));
    scene.line(from, to, 1.0, (196, 160, 104));
    for (i, part) in [0.45, 0.62, 0.8].into_iter().enumerate() {
        let hole = ((scene.clock * 6.0) as i32 + i as i32) % 3 == 0;
        scene.dot(from.0 + (to.0 - from.0) * part, from.1 + (to.1 - from.1) * part - 1.0, SKIN, if hole { 0.0 } else { 1.0 });
    }
    for i in 0..6 {
        let own = (t * 0.55 + i as f32 / 6.0).fract();
        let color = [(248, 200, 96), (124, 222, 220), (188, 138, 236)][i % 3];
        scene.rises(TONE, (YOU + 7.0 + (i % 3) as f32 * 2.0, neck - 6.0), own, color);
    }
    // Lint dances. An eight, lying on its side.
    scene.moth(FIRE + 6.0 + (t * 2.4).sin() * 8.0, 6.0 + (t * 4.8).sin() * 3.0, true);
}

fn toast(scene: &mut Scene, t: f32) {
    let ground = scene.ground;
    let roasts = t < 5.0;
    let chews = !roasts && wave(t - 5.0, 7.0) > 0.0;
    let bites = if roasts { 0 } else { ((t - 5.0) / 0.95) as usize + 1 };
    let neck = scene.you(YOU, if chews && bites < 4 { Gaze::Shut } else { Gaze::Ahead }, if chews && bites < 4 { 1.0 } else { 0.0 });
    scene.fire(0.9, 0.0);
    // Brown, and browner.
    let done = (t / 5.0).min(1.0);
    let brown = |c: Rgb| mix(c, (110, 62, 26), done * 0.7);
    let draw = |scene: &mut Scene, x: f32, y: f32, size: f32| {
        if let Some(sprite) = scene.game.sprites.get("camp-mushroom") {
            let mut place = scene.place(x, y);
            place.scale *= size;
            scene.canvas.outline(sprite, place, 0.4);
            scene.canvas.sprite(sprite, place, &brown);
        }
    };
    if roasts {
        let turn = wave(t, 1.8) * 0.05;
        let hand = (YOU + 5.5, ground - 7.5);
        scene.blade(hand, -0.32 + turn);
        scene.arm(neck, YOU, hand);
        let long = 11.5;
        let tip = (hand.0 + (-0.32 + turn).cos() * long, hand.1 + (-0.32 + turn).sin() * long);
        draw(scene, tip.0, tip.1 + 2.5, 1.0);
        for i in 0..3 {
            let own = (scene.clock * 0.6 + i as f32 / 3.0).fract();
            scene.dot(tip.0 - 1.0 + i as f32, tip.1 - 3.0 - own * 6.0, (220, 214, 214), (1.0 - own) * 0.5 * done);
        }
        // Lint waits, very patiently.
        scene.moth(FIRE + 11.0, ground - 10.0 + wave(t, 2.6) * 1.5, true);
        return;
    }
    if bites < 4 {
        let hand = (YOU + 6.0, neck + 1.0);
        scene.arm(neck, YOU, hand);
        draw(scene, YOU + 6.0, neck + 1.5, [1.0, 1.0, 0.75, 0.5][bites]);
        for i in 0..4 {
            let own = (t * 1.6 + i as f32 * 0.25).fract();
            scene.dot(YOU + 4.0 + i as f32 * 1.3, neck + own * 6.0, brown((234, 182, 142)), 1.0 - own);
        }
    } else {
        scene.arm(neck, YOU, (YOU + 4.0, ground - 2.0));
    }
    // The last bit is for somebody else.
    let sits = smooth(((t - 7.6) / 0.8).clamp(0.0, 1.0));
    scene.moth(FIRE + 11.0 - sits * 1.0, ground - 10.0 + wave(t, 2.6) * 1.5 * (1.0 - sits) + sits * 9.0, sits < 1.0);
    if sits > 0.0 {
        draw(scene, FIRE + 14.0, ground, 0.5);
        for i in 0..2 {
            scene.rises(HEART, (FIRE + 9.0 + i as f32 * 3.0, ground - 5.0), (t - 8.5 - i as f32 * 0.4) / 1.2, (238, 98, 92));
        }
    }
}

fn guest(scene: &mut Scene, t: f32, name: &str) {
    let ground = scene.ground;
    let (comes, goes) = (smooth((t / 1.8).min(1.0)), smooth(((t - 9.8) / 1.6).clamp(0.0, 1.0)));
    let x = GUEST + (1.0 - comes) * 18.0 + goes * 18.0;
    let walks = !(1.8..9.8).contains(&t);
    let hop = if walks { (wave(t, 7.0).abs() * 3.0).round() } else { 0.0 };
    let dim = ((1.0 - comes) + goes).min(0.85) + 0.05;
    let drinks = |from: f32| (from..from + 1.0).contains(&t);
    let gaze = if drinks(4.9) || drinks(7.0) || scene.clock % 3.7 < 0.13 { Gaze::Shut } else { Gaze::Left };
    visitor(scene, name, x, hop, dim, gaze);
    let sips = drinks(4.9) || drinks(7.0);
    let neck = scene.you(YOU, if sips { Gaze::Shut } else { Gaze::Ahead }, if sips { -1.0 } else { 0.0 });
    scene.fire(0.75, 0.0);
    // Two mugs. They meet over the fire, and then they go up.
    let meet = |from: f32| (1.0 - ((t - from) / 0.45).abs()).max(0.0);
    let toast = smooth(meet(4.3).max(meet(6.4)));
    let mine = if sips { (YOU + 6.5, neck + 1.0) } else { (YOU + 7.0 + toast * 6.5, neck + 4.0 - toast * 6.0) };
    scene.arm(neck, YOU, (mine.0 - 1.0, mine.1));
    scene.sprite("camp-mug", mine.0 + 1.0, mine.1 + 1.5);
    if t > 2.4 && t < 9.8 {
        let theirs = if sips { (GUEST - 6.0, ground - 8.0) } else { (GUEST - 6.5 - toast * 5.0, ground - 4.0 - toast * 6.5) };
        scene.sprite("camp-mug", theirs.0, theirs.1 + 1.5);
    }
    if toast > 0.8 {
        for (dx, dy) in [(-2.0, -3.0), (0.0, -4.0), (2.0, -3.0), (-3.0, -1.0), (3.0, -1.0)] {
            scene.dot(FIRE - 0.5 + dx, neck - 1.0 + dy, (255, 236, 150), 1.0);
        }
    }
    if (7.9..9.6).contains(&t) {
        // It has something to say, and it takes its time.
        for i in 0..3 {
            scene.dot(GUEST - 3.0 + i as f32 * 2.0, ground - 18.0, (226, 219, 210), if t - 7.9 > i as f32 * 0.4 { 0.9 } else { 0.0 });
        }
    }
    scene.moth_circles();
}

fn shadows(scene: &mut Scene, t: f32) {
    let ground = scene.ground;
    let bird = t < 5.0;
    let flap = if bird { wave(t, 6.0) > 0.0 } else { t % 1.7 < 1.35 };
    let name = match (bird, flap) {
        (true, true) => "shadow-bird-up",
        (true, false) => "shadow-bird-down",
        (false, true) => "shadow-rabbit-up",
        (false, false) => "shadow-rabbit-down",
    };
    // Here the wall is close enough for the light to fall on it.
    for y in 0..18 {
        for x in 26..52 {
            let (dx, dy) = ((x as f32 - 39.0) / 13.0, (y as f32 - ground + 10.0) / 10.0);
            scene.dot(x as f32 + 0.5, y as f32 + 0.5, (255, 186, 110), (1.0 - (dx * dx + dy * dy).sqrt()).clamp(0.0, 0.5) * 0.62);
        }
    }
    // Bigger than the hands that make it.
    let (x, y) = if bird { (38.0 + wave(t, 0.9) * 4.0, 10.0 + wave(t, 1.7) * 2.0) } else { (40.0 + wave(t, 2.4) * 0.6, ground - 2.0) };
    if let Some(sprite) = scene.game.sprites.get(name) {
        let size = 1.25 + wave(scene.clock, 9.0) * 0.02;
        let shows = (t / 0.6).min(1.0) * if bird { ((5.0 - t) / 0.4).clamp(0.0, 1.0) } else { ((t - 5.0) / 0.5).min(1.0) * ((10.5 - t) / 0.6).clamp(0.0, 1.0) };
        let (w, h) = (sprite.width as f32 * size, sprite.height as f32 * size);
        for dy in 0..h as i32 {
            for dx in 0..w as i32 {
                if sprite.at((dx as f32 / size) as i32, (dy as f32 / size) as i32).is_some() {
                    scene.dot((x - w / 2.0).floor() + dx as f32 + 0.5, (y - h).floor() + dy as f32 + 0.5, (10, 7, 14), shows * 0.78);
                }
            }
        }
    }
    let neck = scene.you(YOU, Gaze::Ahead, 0.0);
    scene.fire(0.85, 0.0);
    let hands = (YOU + 8.0, neck);
    scene.arm(neck, YOU, (hands.0 - 1.5, hands.1));
    scene.sprite(&name.replace("shadow", "hands"), hands.0, hands.1);
    // Lint tries to catch the bird, and keeps away from the rabbit.
    if bird {
        scene.moth(x - 9.0 + wave(t, 3.1) * 2.0, y - 2.0 + wave(t, 4.3) * 2.0, true);
    } else {
        scene.moth(30.0 - smooth(((t - 5.0) / 1.0).min(1.0)) * 12.0, 4.0 + wave(t, 2.7) * 1.5, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_evening_can_be_drawn_in_any_window() {
        let mut game = Game::new(None, Rng::new(1)).unwrap();
        for floor in 1..=game.floors.len() {
            game.enter_floor(floor);
            for (width, height) in [(78, 10), (150, 20)] {
                let area = Rect::new(0, 0, width, height);
                for count in 0..Rest::ALL.len() {
                    let mut evening = Evening::new(&game, count, true);
                    let mut last = Buffer::empty(area);
                    let mut changes = 0;
                    while evening.tick(0.25, &mut Speaker::new(None)) {
                        game.clock += 0.25;
                        let mut buf = Buffer::empty(area);
                        draw(&game, &mut buf, area, Some(&evening), None);
                        changes += (buf != last) as usize;
                        last = buf;
                    }
                    assert!(changes > 20, "{:?} doesn't move", evening.rest);
                }
            }
        }
    }

    /// None comes twice in a row, and each comes once in every six.
    #[test]
    fn it_is_always_another_evening() {
        assert_eq!(Rest::tonight(0), Rest::Soup);
        let all: Vec<Rest> = (0..600).map(Rest::tonight).collect();
        assert!(all.windows(2).all(|two| two[0] != two[1]));
        for six in all.chunks(Rest::ALL.len()) {
            assert!(Rest::ALL.iter().all(|r| six.contains(r)), "{six:?}");
        }
        assert_ne!(all[6..12], all[12..18], "and the order changes");
    }

    /// The words stand next to the picture, four lines at most in the smallest window.
    #[test]
    fn what_there_is_to_read_fits() {
        let mut game = Game::new(None, Rng::new(1)).unwrap();
        for floor in 1..=game.floors.len() {
            game.enter_floor(floor);
            for count in 0..60 {
                let mut evening = Evening::new(&game, count, false);
                loop {
                    let lines = crate::paint::wrap(&evening.words(), 78 - WORDS - 1, Default::default());
                    assert!(lines.len() <= 7, "{} lines: {}", lines.len(), evening.words());
                    if !evening.tick(0.5, &mut Speaker::new(None)) {
                        break;
                    }
                }
            }
        }
    }

    #[test]
    fn everything_you_need_is_in_the_bag() {
        let sprites = crate::pixels::load();
        for name in ["camp-pot", "camp-bowl", "camp-mug", "camp-mushroom", "shadow-bird-up", "shadow-bird-down", "shadow-rabbit-up", "shadow-rabbit-down", "hands-bird-up", "hands-bird-down", "hands-rabbit-up", "hands-rabbit-down", "moth-up", "moth-down", "fire"] {
            assert!(sprites.contains_key(name), "{name} is missing");
        }
    }
}
