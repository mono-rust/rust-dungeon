//! The dungeon from close by, drawn in pixels: the ground you walk on, the walls, what stands
//! around, and the light that falls on all of it.
//!
//! It goes in three steps. First every dot asks which tile it belongs to and gets that tile's
//! colour. Then it asks how much light there is: your lantern, a fire, a torch on the wall. And
//! then everybody who stands around is drawn on top, from the back to the front.

use crate::content::Role;
use crate::critters::{Critter, Critters};
use crate::dungeon::{Dungeon, HEIGHT, LIGHT, Pos, Thing, Tile, WIDTH, What, distance};
use crate::game::Game;
use crate::lamps;
use crate::moves::{Habit, habit};
use crate::paint;
use crate::pixels::{Canvas, Place, Rgb, Sprite, mix};
use crate::scenery::{Scenery, Wall};
use crate::scrap;
use crate::shade::Gaze;
use crate::sound::Play;
use ratatui::{buffer::Buffer, layout::Rect, text::Line};

/// The darkness, and how a place looks that you only remember.
const NIGHT: Rgb = (16, 12, 22);
const MEMORY: Rgb = (46, 42, 66);

/// Where everything is on the screen right now. That's not always where it is in the dungeon: if you
/// take a step, you're there at once, but the picture glides after you.
#[derive(Default)]
pub struct Closeup {
    hero: (f32, f32),
    camera: (f32, f32),
    things: Vec<(f32, f32)>,
    floor: usize,
    /// How far you've walked, to know which foot is in front.
    walked: f32,
    walks: bool,
    left: bool,
    /// Lint flutters along behind you, and is never quite where you are.
    lint: (f32, f32),
    /// How bright each tile is, 0 to 1. A room you enter lights up quickly, and one you leave fades.
    light: Vec<f32>,
    /// Mice and the like, and the floor they live on.
    critters: Option<Critters>,
}

/// Somebody who stands around, for sorting them from the back to the front.
enum Who {
    You,
    Thing(usize),
    Small(usize),
}

/// How many dots wide a tile is: as big as possible, as long as you still see far enough.
fn tile_size(area: Rect) -> i32 {
    let fits = |size: &i32| area.width as i32 / size >= 16 && area.height as i32 * 2 / size >= 9;
    (4..=12).rev().find(fits).unwrap_or(4)
}

fn middle(at: Pos) -> (f32, f32) {
    (at.0 as f32 + 0.5, at.1 as f32 + 0.5)
}

/// Goes from here to there, at this many tiles per second or quicker if it's far behind.
fn glide(from: (f32, f32), to: (f32, f32), speed: f32, dt: f32) -> (f32, f32) {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let far = (dx * dx + dy * dy).sqrt();
    // Too far for a step: a new floor, or somebody else in its place.
    if far > 5.0 {
        return to;
    }
    let step = speed.max(far * speed) * dt;
    if step >= far { to } else { (from.0 + dx / far * step, from.1 + dy / far * step) }
}

/// The same number for the same place, every time.
fn dice(x: i32, y: i32, salt: u32) -> u32 {
    let n = (x as u32).wrapping_mul(374761393).wrapping_add((y as u32).wrapping_mul(668265263)).wrapping_add(salt.wrapping_mul(2246822519));
    let n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    n ^ (n >> 16)
}

/// Light flickers ten times a second, not thirty. You don't see the difference, but every time it does, half the window
/// has to go to the terminal again.
pub fn flicker(clock: f32) -> f32 {
    (clock * 10.0).floor() / 10.0
}

fn glow(part: u8, times: f32) -> u8 {
    (part as f32 * times).min(255.0) as u8
}

/// Something that shines: where, how far, how strong, and in which colour.
struct Lamp {
    at: (f32, f32),
    far: f32,
    amount: f32,
    color: Rgb,
}

impl Closeup {
    pub fn tick(&mut self, dungeon: &Dungeon, dt: f32) {
        let hero = middle(dungeon.hero);
        if self.floor != dungeon.floor {
            *self = Self { hero, camera: hero, lint: hero, floor: dungeon.floor, ..Self::default() };
        }
        let first = self.light.is_empty();
        self.light.resize((WIDTH * HEIGHT) as usize, 0.0);
        for (i, light) in self.light.iter_mut().enumerate() {
            let wanted = dungeon.lit((i as i32 % WIDTH, i as i32 / WIDTH)) as i32 as f32;
            *light = if first { wanted } else { *light + (wanted - *light) * (dt * if wanted > *light { 9.0 } else { 4.0 }).min(1.0) };
        }
        let before = self.hero;
        self.hero = glide(self.hero, hero, 11.0, dt);
        self.camera = glide(self.camera, self.hero, 9.0, dt);
        let (dx, dy) = (self.hero.0 - before.0, self.hero.1 - before.1);
        self.walks = dx != 0.0 || dy != 0.0;
        self.walked += dx.abs() + dy.abs();
        if dx != 0.0 {
            self.left = dx < 0.0;
        }
        let behind = if self.left { 0.9 } else { -0.9 };
        self.lint = glide(self.lint, (self.hero.0 + behind, self.hero.1 - 1.1), 3.0, dt);
        if self.things.len() != dungeon.things.len() {
            self.things = dungeon.things.iter().map(|t| middle(t.at)).collect();
        }
        for (shown, thing) in self.things.iter_mut().zip(&dungeon.things) {
            *shown = glide(*shown, middle(thing.at), 7.0, dt);
        }
    }

    /// Lets the mice run. Gives back what there is to hear.
    pub fn stir(&mut self, dungeon: &Dungeon, wall: Wall, dt: f32) -> Vec<Play> {
        self.critters.get_or_insert_with(|| Critters::new(dungeon, wall)).tick(dungeon, wall, self.hero, dt)
    }

    pub fn draw(&self, game: &Game, dungeon: &Dungeon, buf: &mut Buffer, area: Rect, fade: f32) {
        let size = tile_size(area);
        let mut canvas = Canvas::new(area);
        let view = View {
            game,
            dungeon,
            scenery: game.floor().scenery,
            size,
            corner: (
                (self.camera.0 * size as f32).round() as i32 - canvas.w / 2,
                (self.camera.1 * size as f32).round() as i32 - canvas.h / 2,
            ),
            hero: self.hero,
            light: &self.light,
            fade,
        };
        let lamps = view.lamps(&canvas);
        view.draw_ground(&mut canvas, &lamps);
        self.draw_everybody(&view, &mut canvas);
        view.draw_motes(&mut canvas);
        self.draw_lint(&view, &mut canvas);
        canvas.show(buf, area);
        self.draw_name(&view, buf, area);
    }

    /// From the back to the front, so that whoever stands further down covers the others.
    fn draw_everybody(&self, view: &View, canvas: &mut Canvas) {
        let mut all: Vec<(f32, Who)> = vec![(self.hero.1, Who::You)];
        let critters = self.critters.as_ref().map_or(&[][..], |c| &c.all);
        for (i, one) in critters.iter().enumerate() {
            // Whoever's in the air is in front of everybody.
            all.push((one.at.1 + if one.up > 0.0 { 50.0 } else { 0.0 }, Who::Small(i)));
        }
        for (i, at) in self.things.iter().enumerate().take(view.dungeon.things.len()) {
            // What lies flat on the ground is never in front of anybody.
            let flat = matches!(view.dungeon.things[i].what, What::Scribble(_) | What::Page(_) | What::Hole | What::Stairs);
            all.push((if flat { at.1 - 100.0 } else { at.1 }, Who::Thing(i)));
        }
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, who) in all {
            match who {
                Who::You => self.draw_hero(view, canvas),
                Who::Thing(i) => view.draw_thing(canvas, &view.dungeon.things[i], self.things[i]),
                Who::Small(i) => view.draw_critter(canvas, &critters[i]),
            }
        }
    }

    fn draw_hero(&self, view: &View, canvas: &mut Canvas) {
        let look = view.game.look();
        let who = if look.head.ends_with("him") { "him" } else { "her" };
        let step = self.walks && (self.walked * 2.2) as i32 % 2 == 0;
        let name = format!("{}-{who}{}", view.set(), if step { "-step" } else { "" });
        let Some(sprite) = view.game.sprites.get(&name) else { return };
        let sprite = if self.left { sprite.flipped() } else { sprite.clone() };
        let (x, y) = view.place(self.hero);
        // A small hop with every step.
        let hop = if step { 1.0 } else { 0.0 };
        view.shadow(canvas, (x, y), sprite.width as f32 * 0.6, 0.5);
        let place = Place::new(x, y - hop, 1.0);
        canvas.outline(&sprite, place, 0.45);
        canvas.sprite(&sprite, place, &|c| look.repaint(c));
        // Your weapon, over your shoulder.
        let side = if self.left { -1.0 } else { 1.0 };
        let (reach, long) = (sprite.width as f32 * 0.5, if view.size > 5 { 4 } else { 2 });
        for i in 0..long {
            let c = if i == 0 { (184, 134, 44) } else { (244, 239, 226) };
            canvas.dot(x + side * (reach + i as f32 * 0.5).floor(), y - hop - sprite.height as f32 * 0.3 - i as f32, 1.0, c, 1.0);
        }
    }

    /// A body, two wings, and a light of its own.
    fn draw_lint(&self, view: &View, canvas: &mut Canvas) {
        let clock = view.game.clock;
        let (x, y) = view.place(self.lint);
        let (x, y) = ((x + (clock * 1.9).sin() * 1.4).round(), (y + (clock * 3.1).sin() * 1.2).round());
        let far = if view.size > 5 { 5 } else { 3 };
        for (dx, dy) in (-far..=far).flat_map(|dy| (-far..=far).map(move |dx| (dx, dy))) {
            let away = ((dx * dx + dy * dy) as f32).sqrt() / (far as f32 + 0.5);
            canvas.blend(x as i32 + dx, y as i32 + dy, (255, 220, 120), (1.0 - away).max(0.0) * 0.3 * view.fade);
        }
        let wings = if (clock * 9.0) as i32 % 2 == 0 { -1.0 } else { 0.0 };
        for side in [-1.0, 1.0] {
            canvas.dot(x + side, y + wings, 1.0, (244, 239, 226), 1.0);
            if view.size > 5 {
                canvas.dot(x + side * 2.0, y + wings * 2.0, 1.0, (214, 206, 196), 1.0);
            }
        }
        canvas.dot(x, y, 1.0, (248, 200, 90), 1.0);
        canvas.dot(x, y + 1.0, 1.0, (150, 104, 62), 1.0);
    }

    /// The name of what's closest to you. So nobody has to learn what looks like what.
    fn draw_name(&self, view: &View, buf: &mut Buffer, area: Rect) {
        let hero = view.dungeon.hero;
        let near = (0..view.dungeon.things.len().min(self.things.len()))
            .filter(|i| view.dungeon.lit(view.dungeon.things[*i].at))
            .map(|i| (distance(hero, view.dungeon.things[i].at), i))
            .filter(|(far, _)| *far < 3.3)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, i)) = near else { return };
        let (text, color) = view.name(&view.dungeon.things[i]);
        let line = Line::styled(format!(" {text} "), paint::bold(color).bg(paint::NIGHT));
        let (x, y) = view.place(self.things[i]);
        if x < 0.0 || y < 0.0 || x > area.width as f32 || y > area.height as f32 * 2.0 {
            return;
        }
        let wide = line.width() as i32;
        let left = (x as i32 - wide / 2).clamp(0, (area.width as i32 - wide).max(0));
        // Above its head. Something big has its head higher up.
        let up = view.height(&view.dungeon.things[i].what) + 3.0;
        let row = ((y - up) / 2.0).floor() as i32;
        // Not across your own face, if you stand right behind it. Then it goes below, and also if there's no room.
        let you = view.place(self.hero);
        let across = (you.0 as i32 - left) >= -3 && (you.0 as i32 - left) <= wide + 3;
        let on_you = across && row as f32 * 2.0 <= you.1 && row as f32 * 2.0 + 2.0 >= you.1 - view.height(&What::Boss).min(12.0);
        let row = if row < 0 || on_you { (y / 2.0).ceil() as i32 + 1 } else { row };
        if row < area.height as i32 {
            buf.set_line(area.x + left as u16, area.y + row as u16, &line, (wide as u16).min(area.width));
        }
    }
}

struct View<'a> {
    game: &'a Game,
    dungeon: &'a Dungeon,
    scenery: Scenery,
    /// Dots per tile.
    size: i32,
    /// Which dot of the whole dungeon is in the upper left corner.
    corner: (i32, i32),
    hero: (f32, f32),
    light: &'a [f32],
    fade: f32,
}

impl View<'_> {
    /// Which set of small pictures fits.
    fn set(&self) -> &'static str {
        if self.size > 5 { "map" } else { "mini" }
    }

    /// Where the feet of somebody are on the canvas.
    fn place(&self, at: (f32, f32)) -> (f32, f32) {
        let size = self.size as f32;
        ((at.0 * size).round() - self.corner.0 as f32, ((at.1 + 0.42) * size).round() - self.corner.1 as f32)
    }

    fn tile_at(&self, x: i32, y: i32) -> Pos {
        ((x + self.corner.0).div_euclid(self.size), (y + self.corner.1).div_euclid(self.size))
    }

    /// The front of a wall is what you see when there's ground below it.
    fn has_front(&self, at: Pos) -> bool {
        self.dungeon.tile(at) == Tile::Wall && matches!(self.dungeon.tile((at.0, at.1 + 1)), Tile::Floor | Tile::Pillar)
    }

    fn has_torch(&self, at: Pos) -> bool {
        self.has_front(at) && dice(at.0, at.1, 5).is_multiple_of(9)
    }

    fn lamps(&self, canvas: &Canvas) -> Vec<Lamp> {
        let clock = flicker(self.game.clock);
        let mut lamps = Vec::new();
        for thing in self.dungeon.things.iter().filter(|t| self.dungeon.seen(t.at)) {
            let glow = |far: f32, amount: f32, color: Rgb| Some(Lamp { at: middle(thing.at), far, amount, color });
            let flame = 0.9 + 0.1 * (clock * 9.0).sin() * (clock * 5.3).cos();
            lamps.extend(match &thing.what {
                What::Stone(id) if !self.game.save.read.contains(id) => glow(3.0, 0.42 + 0.14 * (clock * 2.4).sin(), (90, 226, 226)),
                What::Camp => glow(3.8, 0.75 * flame, (255, 158, 74)),
                What::Forge => glow(2.6, 0.45 * flame, (255, 128, 60)),
                What::Stairs => glow(2.6, 0.4, (130, 214, 112)),
                // In a theatre everybody gets a spot of their own.
                What::Boss | What::Fight(_) if self.scenery.is_stage() => glow(2.7, 0.62, (255, 238, 200)),
                What::Boss => glow(3.0, 0.3 + 0.1 * (clock * 1.7).sin(), (232, 70, 66)),
                _ => None,
            });
        }
        let ((left, top), (right, bottom)) = (self.tile_at(-self.size * 2, -self.size * 2), self.tile_at(canvas.w + self.size * 2, canvas.h + self.size * 2));
        for at in (top..=bottom).flat_map(|y| (left..=right).map(move |x| (x, y))) {
            if self.has_torch(at) && self.dungeon.seen(at) {
                let own = dice(at.0, at.1, 9) as f32;
                let flame = 0.88 + 0.12 * (clock * 8.0 + own % 6.0).sin();
                lamps.push(Lamp { at: (at.0 as f32 + 0.5, at.1 as f32 + 0.8), far: 2.7, amount: 0.5 * flame, color: (255, 170, 88) });
            }
        }
        lamps
    }

    fn draw_ground(&self, canvas: &mut Canvas, lamps: &[Lamp]) {
        let size = self.size;
        let clock = flicker(self.game.clock);
        let is_lit = |at: Pos| {
            let inside = at.0 >= 0 && at.1 >= 0 && at.0 < WIDTH && at.1 < HEIGHT;
            if inside { self.light.get((at.1 * WIDTH + at.0) as usize).copied().unwrap_or(0.0) } else { 0.0 }
        };
        let restless = (clock * 6.1).sin() * 0.025 + (clock * 13.7).sin() * 0.015;
        for y in 0..canvas.h {
            for x in 0..canvas.w {
                let at = self.tile_at(x, y);
                if !self.dungeon.seen(at) {
                    canvas.put(x, y, NIGHT);
                    continue;
                }
                let tile = self.dungeon.tile(at);
                let (px, py) = ((x + self.corner.0).rem_euclid(size), (y + self.corner.1).rem_euclid(size));
                let color = match tile {
                    Tile::Rock => NIGHT,
                    Tile::Wall => self.wall(at, px, py),
                    Tile::Floor => self.ground(at, px, py),
                    Tile::Pillar => self.pillar(at, px, py),
                };
                // Where this dot is in the dungeon, in tiles.
                let (wx, wy) = ((x + self.corner.0) as f32 / size as f32 + 0.5 / size as f32, (y + self.corner.1) as f32 / size as f32 + 0.5 / size as f32);
                let away = ((wx - self.hero.0).powi(2) + (wy - self.hero.1).powi(2)).sqrt();
                let reach = (1.0 - away / (LIGHT as f32 + 0.8) + restless).clamp(0.0, 1.0);
                let here = if tile == Tile::Floor {
                    // Between a lit tile and a dark one the light fades, instead of stopping at a line.
                    let (fx, fy) = (wx - 0.5, wy - 0.5);
                    let (tx, ty) = (fx.floor(), fy.floor());
                    let value = |dx: i32, dy: i32| is_lit((tx as i32 + dx, ty as i32 + dy));
                    let (ax, ay) = (fx - tx, fy - ty);
                    let above = value(0, 0) + (value(1, 0) - value(0, 0)) * ax;
                    let below = value(0, 1) + (value(1, 1) - value(0, 1)) * ax;
                    above + (below - above) * ay
                } else {
                    is_lit(at)
                };
                let light = here * reach.powf(0.8) * self.fade;
                let memory = mix(NIGHT, mix(color, MEMORY, 0.55), 0.34);
                // The lantern is warm, and close to you everything has more colour.
                let warm = 0.92 + 0.5 * reach * reach;
                let bright = (glow(color.0, warm * 1.06), glow(color.1, warm), glow(color.2, warm * 0.92));
                let mut seen = mix(memory, bright, light);
                for lamp in lamps {
                    let far = ((wx - lamp.at.0).powi(2) + ((wy - lamp.at.1) * 1.15).powi(2)).sqrt() / lamp.far;
                    if far < 1.0 {
                        let amount = lamp.amount * (1.0 - far).powi(2) * if light > 0.05 { 1.0 } else { 0.55 };
                        // Light shows a thing's own colour, and gives it some of the light's.
                        seen = mix(seen, mix(mix(color, (255, 255, 255), 0.1), lamp.color, 0.5), amount);
                    }
                }
                canvas.put(x, y, seen);
            }
        }
        let ((left, top), (right, bottom)) = (self.tile_at(0, 0), self.tile_at(canvas.w, canvas.h));
        for at in (top..=bottom).flat_map(|y| (left..=right).map(move |x| (x, y))) {
            if self.has_torch(at) && self.dungeon.seen(at) {
                let x = at.0 * size + size / 2 - self.corner.0;
                let y = at.1 * size + size * 6 / 10 - self.corner.1;
                let clock = clock + (dice(at.0, at.1, 3) % 7) as f32;
                if !lamps::small(canvas, self.scenery.wall, (x as f32, y as f32), size > 5, clock) {
                    flame(canvas, (x as f32, y as f32), size > 5, clock);
                    canvas.put(x, y + 1, (92, 58, 40));
                }
            }
        }
    }

    /// The ground: slabs, boards or tiles, with a seam between them, and never two quite the same.
    fn ground(&self, at: Pos, px: i32, py: i32) -> Rgb {
        let (size, ground) = (self.size, self.scenery.ground);
        let odd = |salt: u32, n: u32| dice(at.0, at.1, salt) % n;
        let speck = |n: u32| dice(at.0 * size + px, at.1 * size + py, 1) % n;
        let dark = |c: Rgb, amount: f32| mix(c, (12, 6, 14), amount);
        let bright = |c: Rgb, amount: f32| mix(c, (255, 232, 200), amount);
        let uneven = |c: Rgb| bright(c, odd(2, 5) as f32 * 0.018 + speck(4) as f32 * 0.008);
        let color = match self.scenery.wall {
            Wall::Columns => {
                // Big polished slabs, two tiles wide, with a shine across.
                let (sx, sy) = (at.0.rem_euclid(2) * size + px, at.1.rem_euclid(2) * size + py);
                let shine = (sx - sy).rem_euclid(size * 2) < size / 3;
                match () {
                    _ if sx == 0 || sy == 0 => dark(ground, 0.4),
                    _ if shine => bright(ground, 0.09),
                    _ => bright(ground, 0.03),
                }
            }
            Wall::Shelves => {
                // Boards, half a tile high each, with joints here and there.
                let board = at.1 * 2 + (py >= size / 2) as i32;
                let edge = py == 0 || py == size / 2;
                let joint = px == 0 && dice(at.0, board, 7).is_multiple_of(3);
                let own = bright(ground, (dice(at.0.div_euclid(3), board, 8) % 5) as f32 * 0.03);
                if edge || joint { dark(own, 0.3) } else if speck(9) == 0 { dark(own, 0.1) } else { own }
            }
            Wall::Hooks => {
                let edge = px == 0 || px == size / 2;
                let own = uneven(ground);
                // Somebody has lost a button. And a coin.
                match () {
                    _ if odd(4, 13) == 0 && (px, py) == (size / 3, size / 2) => (196, 160, 90),
                    _ if odd(4, 17) == 1 && (px, py) == (size / 2 + 1, size / 3) => (150, 190, 220),
                    _ if edge => dark(own, 0.2),
                    _ => own,
                }
            }
            Wall::Tiles => {
                let checked = (at.0 + at.1).rem_euclid(2) == 0;
                let own = if checked { dark(ground, 0.34) } else { bright(ground, 0.05) };
                if px == 0 && py == 0 { bright(own, 0.18) } else if px == size - 1 || py == size - 1 { dark(own, 0.16) } else { own }
            }
            Wall::Curtains => {
                // The boards of a stage. Here and there a cross of tape: that's where you have to stand.
                let board = at.0 * 2 + (px >= size / 2) as i32;
                let edge = px == 0 || px == size / 2;
                let joint = py == 0 && dice(board, at.1, 7).is_multiple_of(4);
                let own = bright(ground, (dice(board, at.1.div_euclid(3), 8) % 5) as f32 * 0.03);
                let (cx, cy) = (px - size / 2, py - size / 2);
                match () {
                    _ if odd(4, 23) == 0 && cx.abs() == cy.abs() && cx.abs() <= size / 5 => (206, 196, 176),
                    _ if edge || joint => dark(own, 0.28),
                    _ => own,
                }
            }
            Wall::Platform => {
                // Slabs, and every fourth row has the white line that you should stay behind.
                let own = bright(ground, speck(5) as f32 * 0.018);
                match () {
                    _ if at.1.rem_euclid(5) == 2 && py == size / 2 && px % 4 != 3 => mix(own, (226, 214, 170), 0.42),
                    _ if px == 0 || py == 0 => dark(own, 0.2),
                    _ => own,
                }
            }
            Wall::Spools => {
                // Boards, and bits of thread that nobody sweeps up.
                let own = bright(ground, speck(5) as f32 * 0.02);
                let thread = [(196, 84, 92), (92, 128, 186), (206, 160, 84), (104, 152, 112)][(at.0 * 3 + at.1 * 5).rem_euclid(4) as usize];
                let lies = (at.0 * 5 + at.1 * 7).rem_euclid(6) == 0;
                match () {
                    _ if lies && (py - size / 2 - (px as f32 * 0.9).sin().round() as i32) == 0 && px > size / 4 && px < size * 3 / 4 => mix(own, thread, 0.5),
                    _ if (px + at.0 * size) % (size / 2).max(2) == 0 => dark(own, 0.22),
                    _ => own,
                }
            }
            Wall::Boxes => {
                // Boards, and a line of yellow dots that shows you where to queue.
                let own = bright(ground, speck(5) as f32 * 0.02);
                match () {
                    _ if py % (size / 2).max(2) == 0 => dark(own, 0.22),
                    _ if at.1.rem_euclid(4) == 1 && py == size / 2 + 1 && px % 3 != 0 => mix(own, (232, 190, 90), 0.35),
                    _ => own,
                }
            }
            Wall::Wallpaper => {
                // A carpet without an end: a diamond on every other tile, and a dot between them.
                let (cx, cy) = (px - size / 2, py - size / 2);
                let far = cx.abs() + cy.abs();
                let own = bright(ground, speck(5) as f32 * 0.012);
                match () {
                    _ if py == 1 && (px == size / 2 - 1 || px == size / 2 + 1) && self.has_shoes(at) => {
                        [(226, 214, 196), (70, 52, 60), (176, 92, 70)][dice(at.0, at.1, 17) as usize % 3]
                    }
                    _ if (at.0 + at.1).rem_euclid(2) == 0 && far == size / 2 - 1 => mix(own, (214, 164, 96), 0.42),
                    _ if (at.0 + at.1).rem_euclid(2) == 0 && far < size / 2 - 1 => dark(own, 0.2),
                    _ if (at.0 + at.1).rem_euclid(2) == 1 && far == 0 => mix(own, (214, 164, 96), 0.3),
                    _ => own,
                }
            }
            Wall::Stones => {
                // Flagstones: every second row is moved by half a stone.
                let row = at.1.rem_euclid(2) * (size / 2);
                let own = uneven(ground);
                let seam = py == 0 || (px + row).rem_euclid(size) == 0;
                let crack = odd(6, 7) == 0 && px == py && px > 0 && px < size - 1;
                match () {
                    _ if seam => dark(own, 0.32),
                    _ if crack => dark(own, 0.24),
                    _ if speck(23) == 0 => bright(own, 0.12),
                    _ => own,
                }
            }
        };
        // It's darker right under a wall, and a bit next to one.
        let shade = |dx: i32, dy: i32| self.dungeon.tile((at.0 + dx, at.1 + dy)) != Tile::Floor;
        let mut under = 0.0;
        if shade(0, -1) {
            under += (1.0 - py as f32 / (size as f32 * 0.55)).max(0.0) * 0.5;
        }
        if shade(-1, 0) && px == 0 || shade(1, 0) && px == size - 1 {
            under += 0.2;
        }
        dark(color, under.min(0.6))
    }

    /// A wall from above, and its front if there's ground below it.
    fn wall(&self, at: Pos, px: i32, py: i32) -> Rgb {
        let (size, stone) = (self.size, self.scenery.stone);
        let dark = |c: Rgb, amount: f32| mix(c, (14, 8, 20), amount);
        let bright = |c: Rgb, amount: f32| mix(c, (255, 240, 220), amount);
        let top_ends = (size as f32 * 0.32).round() as i32;
        if !self.has_front(at) || py < top_ends {
            let own = dark(stone, 0.5 + (dice(at.0 * size + px, at.1 * size + py, 2) % 3) as f32 * 0.02);
            // The edge catches the light where there's something open next to it.
            let open = |dx: i32, dy: i32| matches!(self.dungeon.tile((at.0 + dx, at.1 + dy)), Tile::Floor | Tile::Pillar);
            let edge = open(0, -1) && py == 0 || open(-1, 0) && px == 0 || open(1, 0) && px == size - 1 || (self.has_front(at) && py == top_ends - 1);
            if self.scenery.is_stage() && open(0, -1) && py == 0 && (at.0 * size + px).rem_euclid(3) == 1 {
                // Little lamps along the edge of the stage. Every third one is brighter, and that moves along.
                let turn = (flicker(self.game.clock) * 3.0) as i32;
                let on = ((at.0 * size + px).div_euclid(3) - turn).rem_euclid(3) == 0;
                return if on { (255, 236, 170) } else { (206, 140, 74) };
            }
            return if edge { bright(stone, 0.04) } else { own };
        }
        let (down, high) = (py - top_ends, size - top_ends);
        let front = dark(stone, 0.2 + 0.25 * down as f32 / high as f32);
        let foot = py == size - 1;
        let odd = |salt: u32, n: u32| dice(at.0, at.1, salt) % n;
        let clock = flicker(self.game.clock);
        match self.scenery.wall {
            Wall::Columns => {
                // Every third one is a column, and between them it's plain and dark.
                let column = at.0.rem_euclid(3) == 0;
                let banner = at.0.rem_euclid(6) == 1 && !column && px > 0 && px < size - 1 && down < high - 1;
                match () {
                    // There's a draught down here, and the banners feel it.
                    _ if banner => {
                        let wave = (px as f32 * 1.3 - clock * 1.6 + at.0 as f32).sin() * 0.09 * down as f32 / high as f32;
                        mix((132, 44, 66), (14, 8, 20), 0.2 + 0.2 * down as f32 / high as f32 + wave)
                    }
                    _ if column && px == size / 3 => bright(front, 0.25),
                    _ if column && (px == 0 || px == size - 1) => dark(front, 0.45),
                    _ if column => bright(front, 0.08),
                    _ if foot => bright(front, 0.06),
                    _ => dark(front, 0.3),
                }
            }
            Wall::Shelves => {
                if down == 0 || foot {
                    return dark((132, 96, 64), 0.25);
                }
                // The backs of books, one dot wide each.
                let roll = dice(at.0 * size + px, at.1, 4);
                if roll.is_multiple_of(7) || (roll.is_multiple_of(3) && down == 1) {
                    return dark(stone, 0.7);
                }
                let color = [(168, 78, 70), (92, 128, 130), (176, 148, 84), (118, 96, 146), (150, 126, 100)][roll as usize / 8 % 5];
                dark(color, 0.32)
            }
            Wall::Hooks => {
                if down == 0 {
                    return bright(front, 0.16);
                }
                let color = [(150, 74, 74), (78, 110, 158), (156, 130, 72), (108, 80, 138), (82, 132, 106)][odd(3, 5) as usize];
                // The lower half swings a bit, as if somebody had just walked past.
                let swing = if down > high / 3 { ((clock * 1.3 + odd(8, 7) as f32).sin() * 0.7).round() as i32 } else { 0 };
                let hangs = odd(2, 5) < 2 && (px - size / 2 - swing).abs() <= (size / 8).max(1) + (down > high / 3) as i32 && !foot;
                if hangs { dark(color, 0.3) } else if px == 0 { dark(front, 0.35) } else { front }
            }
            Wall::Tiles => {
                let seam = px % (size / 2).max(2) == 0 || down % 3 == 2;
                let stripe = down == high / 2;
                let own = if stripe { mix(front, (50, 130, 136), 0.5) } else { bright(front, 0.05) };
                // The belt from the fights runs along here too, with a plate on it now and then.
                let along = (at.0 * size + px) as f32 + (clock * 3.0).floor();
                let (plate, across) = ((along / 13.0).floor() as i32, along.rem_euclid(13.0) as i32);
                if stripe && across < 4 {
                    return dark((226, 220, 214), 0.25);
                }
                if down == high / 2 - 1 && (1..3).contains(&across) && !dice(plate, 0, 7).is_multiple_of(5) {
                    return dark([(222, 120, 70), (130, 176, 84), (236, 186, 90), (210, 84, 88)][dice(plate, 1, 7) as usize % 4], 0.2);
                }
                if seam && !stripe { dark(own, 0.22) } else { own }
            }
            Wall::Curtains => {
                // Folds that go on from one tile to the next, and a gold hem.
                let along = (at.0 * size + px) as f32 * std::f32::consts::TAU / (size as f32 * 0.62).max(3.0);
                let fold = along.sin() * 0.5 + 0.5;
                let cloth = mix(dark(front, 0.42), bright(front, 0.1), fold);
                match () {
                    _ if foot => dark(cloth, 0.45),
                    _ if py == size - 2 => mix(cloth, (214, 164, 74), 0.35 + 0.3 * fold),
                    _ => cloth,
                }
            }
            Wall::Platform => {
                // Tiles up to your shoulder, here and there a poster for the sea, and openings where you see the rails. The flicker
                // of all the others is too slow for a train.
                let poster = (at.0 * 5 + at.1 * 3).rem_euclid(7) == 0;
                let open = !poster && at.0.rem_euclid(4) < 2;
                let on = self.game.clock * size as f32 * 5.0 - (at.0 * size + px) as f32;
                let on = on.rem_euclid(size as f32 * 190.0) as i32;
                match () {
                    _ if foot => dark(front, 0.45),
                    _ if open && down > 0 => {
                        let (train, part) = (on < size * 26, on % (size * 4).max(8));
                        match () {
                            // One car after the other, and in every window there's light.
                            _ if train && part == 0 => (14, 10, 22),
                            _ if train && (2..=high / 2).contains(&down) && part % 3 != 0 => (238, 192, 112),
                            _ if train => (112, 44, 58),
                            _ if dice(at.0 * size + px, down + at.1 * 9, 5).is_multiple_of(17) => (122, 124, 156),
                            _ => mix((24, 27, 58), (14, 14, 32), down as f32 / high as f32),
                        }
                    }
                    _ if poster && px > 0 && px < size - 1 && down > 0 && down < high - 2 => {
                        if down > high / 2 { (54, 104, 150) } else if px == size - 3 && down == 1 { (232, 190, 96) } else { (156, 176, 190) }
                    }
                    _ if down == 0 => bright(front, 0.12),
                    _ if (px + (down % 4 / 2) * 2) % 4 == 0 || down % 2 == 0 => dark(front, 0.16),
                    _ => front,
                }
            }
            Wall::Spools => {
                // A spool stands in front of every piece of wall: wood, thread, wood.
                let color = [(186, 80, 88), (88, 122, 178), (196, 152, 80), (100, 146, 108)][(at.0 * 3 + at.1 * 5).rem_euclid(4) as usize];
                let own = dark(color, 0.18);
                let side = (px - size / 2).abs();
                match () {
                    _ if foot => dark(front, 0.45),
                    _ if down == 0 || down >= high - 2 => if side < size / 2 { dark((160, 116, 78), 0.2) } else { dark(front, 0.35) },
                    _ if side > size / 2 - 2 => dark(front, 0.42),
                    _ if down % 2 == 0 => dark(own, 0.16),
                    _ if px == size / 3 => bright(own, 0.18),
                    _ => own,
                }
            }
            Wall::Boxes => {
                // A board with boxes on it, and each of them has its own colour.
                let color = [(176, 134, 84), (92, 116, 160), (144, 90, 96), (106, 134, 100)][(at.0 * 7 + at.1 * 3).rem_euclid(4) as usize];
                let own = dark(color, 0.16);
                match () {
                    _ if foot => dark(front, 0.45),
                    _ if down == high / 2 => bright(front, 0.1),
                    _ if px == 0 || down == 0 => dark(front, 0.35),
                    _ if px == size - 2 && down % (high / 2).max(1) == 2 => bright(own, 0.35),
                    _ if down > high / 2 => dark(own, 0.15),
                    _ => own,
                }
            }
            Wall::Wallpaper => {
                if self.is_door(at) && (px > 0 || size < 7) && px < size - 1 {
                    return self.door(at, px, down, high);
                }
                // Stripes on top, wood below, and a rail between the two.
                let stripe = (at.0 * size + px).div_euclid((size / 4).max(1)) % 2 == 0;
                match () {
                    _ if foot => dark((96, 62, 50), 0.35),
                    _ if down == high / 2 => bright((112, 74, 58), 0.12),
                    _ if down > high / 2 => dark((112, 74, 58), if px == 0 { 0.4 } else { 0.18 }),
                    _ if stripe => bright(front, 0.05),
                    _ => dark(front, 0.2),
                }
            }
            Wall::Stones => {
                // Bricks, two dots high.
                let row = down / 2;
                let seam = down % 2 == 1 && size > 5 || (px + row * size / 2) % size == size / 4;
                // Here and there it's damp, and a drop runs down.
                let drop = odd(11, 8) == 0 && px == 1 + odd(12, size as u32 - 2) as i32 && down == ((clock * 0.4 + odd(13, 5) as f32 * 0.7) % 3.0 * high as f32) as i32;
                if drop {
                    return bright((120, 156, 190), 0.1);
                }
                let moss = odd(5, 6) == 0 && down < 2 && px % 3 == odd(7, 3) as i32;
                match () {
                    _ if moss => mix(front, (96, 130, 70), 0.55),
                    _ if seam => dark(front, 0.35),
                    _ => bright(front, (dice(at.0 * 5 + px * 3 / size, at.1 * 7 + row, 6) % 4) as f32 * 0.03),
                }
            }
        }
    }

    /// In the hotel, every fourth piece of wall is a door, if there's nothing else on it.
    fn is_door(&self, at: Pos) -> bool {
        self.scenery.is_hotel() && (at.0 + at.1 * 2).rem_euclid(4) == 1 && self.has_front(at) && !self.has_torch(at) && self.dungeon.tile((at.0, at.1 + 1)) == Tile::Floor
    }

    /// Doors with a line of light below, where somebody's still awake.
    fn door(&self, at: Pos, px: i32, down: i32, high: i32) -> Rgb {
        let size = self.size;
        let wood = (104, 64, 50);
        let awake = !dice(at.0, at.1, 14).is_multiple_of(3);
        let steps = ((flicker(self.game.clock) * 0.7 + (dice(at.0, at.1, 15) % 9) as f32).sin() * size as f32 * 0.6) as i32;
        match () {
            // In a small window there's no room for a frame around it.
            _ if down == 0 || size > 6 && (px == 1 || px == size - 2) => mix(wood, (255, 220, 180), 0.2),
            _ if down == high - 1 && awake && px - size / 2 != steps => (214, 160, 82),
            _ if down == high - 1 => mix(wood, (8, 4, 12), 0.6),
            _ if px == size - if size > 6 { 3 } else { 2 } && down == high * 6 / 10 => (226, 180, 90),
            _ if size > 8 && down == 2 && (px - size / 2).abs() < 1 => (226, 180, 90),
            _ if size < 7 => mix(wood, (8, 4, 12), 0.35),
            _ => wood,
        }
    }

    /// Shoes in front of a door, to be polished by the morning.
    fn has_shoes(&self, at: Pos) -> bool {
        self.is_door((at.0, at.1 - 1)) && dice(at.0, at.1, 16).is_multiple_of(2)
    }

    fn pillar(&self, at: Pos, px: i32, py: i32) -> Rgb {
        let size = self.size as f32;
        let (x, y) = ((px as f32 + 0.5) / size - 0.5, (py as f32 + 0.5) / size);
        if x.abs() > 0.4 {
            return self.ground(at, px, py);
        }
        let stone = mix(self.scenery.stone, (255, 240, 220), 0.12);
        // Round: bright on the left, dark on the right. The top and the foot stick out a bit.
        let round = mix(stone, (14, 8, 20), (0.25 + x * 0.9).clamp(0.0, 0.6));
        if !(0.24..=0.88).contains(&y) { mix(round, (255, 240, 220), 0.14) } else if x.abs() > 0.32 { self.ground(at, px, py) } else { round }
    }

    /// What hangs in the air: dust in the light of the lantern, and in the kitchen it's steam.
    fn draw_motes(&self, canvas: &mut Canvas) {
        let clock = self.game.clock;
        let (color, up) = match self.scenery.wall {
            Wall::Tiles => ((226, 226, 232), 0.55),
            Wall::Hooks => ((206, 196, 150), 0.05),
            // Glitter, from the show before.
            Wall::Curtains => ((255, 214, 120), -0.06),
            _ => ((255, 226, 176), 0.12),
        };
        let reach = LIGHT as f32 * 2.0;
        for i in 0..26 {
            let own = |salt: u32| (dice(i, 7, salt) % 1000) as f32 / 1000.0;
            // Each one goes its own way, and comes back in on the other side.
            let x = own(1) * reach + (clock * 0.3 + own(3) * 6.0).sin() * 0.8;
            let y = own(2) * reach - clock * up * (0.5 + own(4));
            let at = (self.hero.0 + (x - self.hero.0).rem_euclid(reach) - reach / 2.0, self.hero.1 + (y - self.hero.1).rem_euclid(reach) - reach / 2.0);
            let tile = (at.0.floor() as i32, at.1.floor() as i32);
            let away = ((at.0 - self.hero.0).powi(2) + (at.1 - self.hero.1).powi(2)).sqrt() / (reach / 2.0);
            if away < 1.0 && self.dungeon.lit(tile) && self.dungeon.tile(tile) == Tile::Floor {
                let twinkle = 0.5 + 0.5 * (clock * 1.3 + own(5) * 9.0).sin();
                let (sx, sy) = ((at.0 * self.size as f32) as i32 - self.corner.0, (at.1 * self.size as f32) as i32 - self.corner.1);
                canvas.blend(sx, sy, color, (1.0 - away) * 0.32 * twinkle * self.fade);
            }
        }
    }

    fn shadow(&self, canvas: &mut Canvas, at: (f32, f32), half: f32, amount: f32) {
        for dx in -(half as i32)..=half as i32 {
            canvas.blend(at.0 as i32 + dx, at.1 as i32, (6, 4, 10), amount);
            if (dx as f32).abs() < half - 1.0 {
                canvas.blend(at.0 as i32 + dx, at.1 as i32 - 1, (6, 4, 10), amount * 0.6);
            }
        }
    }

    /// How tall a thing is, in dots.
    fn height(&self, what: &What) -> f32 {
        let small = |name: &str| self.game.sprites.get(&format!("{}-{name}", self.set())).map_or(5.0, |s| s.height as f32);
        match what {
            What::Stone(_) => small("stone"),
            What::Camp => small("logs") + 4.0,
            What::Forge => small("forge"),
            What::Scribble(_) => small("scribble"),
            What::Page(_) => small("page"),
            What::Hole => small("hole"),
            What::Stairs => small("stairs"),
            What::Fight(id) if self.game.fight(id).is_some_and(|f| f.role == Role::Golem) => small("golem"),
            What::Boss => self.size as f32 * 2.2,
            _ if self.size > 6 => self.size as f32 * 1.4,
            _ => small("body"),
        }
    }

    /// Everybody has a name.
    fn name(&self, thing: &Thing) -> (String, ratatui::style::Color) {
        let fight = |id: &str| self.game.fight(id).map_or("somebody".to_string(), |f| f.name.clone());
        match &thing.what {
            What::Stone(id) => (self.game.lesson(id).map_or("a glowing stone".into(), |l| l.title.clone()), paint::CYAN),
            What::Fight(id) => (fight(id), if self.game.fight(id).is_some_and(|f| f.role == Role::Elite) { paint::PURPLE } else { paint::EMBER }),
            What::Stray(id) => (fight(id), paint::CYAN),
            What::Boss => (self.game.floor().with_role(Role::Boss).next().map(|f| f.name.clone()).unwrap_or_default(), paint::RED),
            What::Mob(kind) => (scrap::sprite_and_name(kind).1.to_string(), paint::RED),
            What::Camp => ("a fire to rest at".into(), paint::EMBER),
            What::Forge => ("the forge".into(), paint::SOFT),
            What::Scribble(_) => ("something scratched".into(), paint::SOFT),
            What::Page(_) => ("a page".into(), paint::GOLD),
            What::Hole => ("a hole, very deep".into(), paint::SOFT),
            What::Stairs if self.game.floor().number == self.game.floors.len() => ("platform 9".into(), paint::GREEN),
            What::Stairs => ("the stairs down".into(), paint::GREEN),
        }
    }

    fn draw_thing(&self, canvas: &mut Canvas, thing: &Thing, at: (f32, f32)) {
        let lit = self.dungeon.lit(thing.at);
        let moves = matches!(thing.what, What::Mob(_) | What::Stray(_));
        // Things that walk are only shown where you can see them right now.
        if !self.dungeon.seen(thing.at) || (moves && !lit) {
            return;
        }
        let clock = self.game.clock + (thing.at.0 * 7 + thing.at.1 * 13) as f32 * 0.37;
        let (x, y) = self.place(at);
        if x < -20.0 || y < -20.0 || x > canvas.w as f32 + 20.0 || y > canvas.h as f32 + 24.0 {
            return;
        }
        // In the dark you still know that it's there.
        let away = distance((self.hero.0 as i32, self.hero.1 as i32), thing.at);
        let dim = if lit { (away / LIGHT as f32 * 0.4).min(0.4) } else { 0.62 };
        let tint = (MEMORY, dim * self.fade.max(0.4));
        let small = |canvas: &mut Canvas, name: &str, lift: f32, repaint: &dyn Fn(Rgb) -> Rgb| {
            if let Some(sprite) = self.game.sprites.get(&format!("{}-{name}", self.set())) {
                let mut place = Place::new(x, y - lift, 1.0);
                place.tint = tint;
                canvas.outline(sprite, place, 0.4);
                canvas.sprite(sprite, place, repaint);
            }
        };
        let same = |c: Rgb| c;
        match &thing.what {
            What::Stone(id) => {
                let read = self.game.save.read.contains(id);
                self.shadow(canvas, (x, y), self.size as f32 * 0.5, 0.4);
                let glow = (clock * 2.4).sin() * 0.5 + 0.5;
                small(canvas, "stone", 0.0, &|c| match c {
                    // It has told you all it knows, and went grey.
                    (123, 228, 228) if read => (92, 110, 126),
                    (85, 150, 238) if read => (66, 78, 98),
                    (244, 239, 226) if read => (130, 146, 160),
                    (123, 228, 228) => mix(c, (226, 255, 255), glow * 0.45),
                    _ => c,
                });
                if !read {
                    // Specks of light that rise from it.
                    for i in 0..3 {
                        let t = (clock * 0.5 + i as f32 / 3.0).fract();
                        let side = ((i * 5 % 7) as f32 - 3.0) * self.size as f32 / 9.0;
                        canvas.dot(x + side, y - self.size as f32 * (0.5 + t * 1.3), 1.0, (170, 250, 246), (1.0 - t) * 0.8 * (1.0 - dim));
                    }
                }
            }
            What::Camp => {
                small(canvas, "logs", 0.0, &same);
                flame(canvas, (x, y - 2.0), self.size > 5, clock);
                let t = (clock * 0.8).fract();
                canvas.dot(x + (clock * 3.0).sin() * 1.5, y - 5.0 - t * self.size as f32, 1.0, (255, 190, 90), (1.0 - t) * 0.9);
            }
            What::Forge => {
                self.shadow(canvas, (x, y), self.size as f32 * 0.5, 0.4);
                small(canvas, "forge", 0.0, &same);
                // The iron on it is still warm.
                let warm = mix((224, 82, 50), (255, 206, 100), (clock * 2.0).sin() * 0.5 + 0.5);
                let top = self.height(&thing.what) - if self.size > 5 { 2.0 } else { 1.0 };
                for dx in [-1.0, 0.0, 1.0] {
                    canvas.dot(x + dx, y - top - 0.5, 1.0, mix(warm, tint.0, tint.1), 1.0);
                }
            }
            What::Scribble(_) => small(canvas, "scribble", 0.0, &|c| mix(c, self.scenery.ground, 0.35)),
            What::Page(_) => small(canvas, "page", ((clock * 2.0).sin() * 0.8 + 0.8).round(), &same),
            What::Hole => small(canvas, "hole", 0.0, &same),
            What::Stairs => small(canvas, "stairs", 0.0, &same),
            What::Fight(id) => match self.game.fight(id) {
                Some(f) if f.role == Role::Golem => {
                    self.shadow(canvas, (x, y), self.size as f32 * 0.6, 0.4);
                    small(canvas, "golem", ((clock * 1.4).sin() * 0.5 + 0.5).round(), &same);
                }
                Some(f) => {
                    if f.role == Role::Elite {
                        // What it's sitting on.
                        if let Some(chest) = self.game.sprites.get(&format!("{}-chest", self.set())) {
                            let mut place = Place::new(x + self.size as f32 * 0.62, y, 1.0);
                            place.tint = tint;
                            canvas.sprite(chest, place, &same);
                        }
                    }
                    self.creature(canvas, &f.sprite, (x, y), clock, tint, 1.4);
                }
                None => {}
            },
            What::Stray(id) => {
                if let Some(f) = self.game.fight(id) {
                    self.creature(canvas, &f.sprite, (x, y), clock, tint, 1.3);
                    // It has a problem, and you can tell.
                    let bob = ((clock * 2.0).sin() * 0.6).round();
                    let top = y - self.height(&thing.what) - 3.0 + bob;
                    for (dx, dy) in [(-1.0, -4.0), (0.0, -4.0), (1.0, -3.0), (0.0, -2.0), (0.0, 0.0)] {
                        canvas.dot(x + dx, top + dy, 1.0, mix((124, 222, 220), tint.0, tint.1), 1.0);
                    }
                }
            }
            What::Boss => {
                if let Some(f) = self.game.floor().with_role(Role::Boss).next() {
                    self.creature(canvas, &f.sprite, (x, y), clock * 0.6, tint, 2.2);
                }
            }
            What::Mob(kind) => self.creature(canvas, scrap::sprite_and_name(kind).0, (x, y), clock * 1.5, tint, 1.2),
        }
    }

    /// Somebody small. You only see it in your own light, like everything that moves.
    fn draw_critter(&self, canvas: &mut Canvas, one: &Critter) {
        let tile = (one.at.0.floor() as i32, one.at.1.floor() as i32);
        let (x, y) = self.place(one.at);
        if x < -8.0 || y < -8.0 || x > canvas.w as f32 + 8.0 || y > canvas.h as f32 + 16.0 || !self.dungeon.lit(tile) {
            return;
        }
        let clock = self.game.clock;
        let which = match () {
            _ if one.third_picture(clock) => "-down",
            _ if one.second_picture(clock) => "-step",
            _ => "",
        };
        let Some(sprite) = self.game.sprites.get(&format!("{}-{}{which}", self.set(), one.kind.picture())) else { return };
        let sprite = if one.left { sprite.flipped() } else { sprite.clone() };
        let away = distance((self.hero.0 as i32, self.hero.1 as i32), tile);
        self.shadow(canvas, (x, y), sprite.width as f32 * 0.4, 0.35);
        let mut place = Place::new(x, y - (one.up * self.size as f32).round(), 1.0);
        place.tint = (MEMORY, (away / LIGHT as f32 * 0.5).min(0.5) * self.fade.max(0.4));
        canvas.sprite(&sprite, place, &|c| one.kind.repaint(c));
    }

    /// A monster. With room enough it's the picture from the fight, made smaller. Without, it's a
    /// little somebody in the same colour.
    fn creature(&self, canvas: &mut Canvas, name: &str, at: (f32, f32), clock: f32, tint: (Rgb, f32), tiles: f32) {
        let Some(sprite) = self.game.sprites.get(name) else { return };
        let hop = (clock * 2.6).sin().max(0.0);
        let shut = clock % 4.3 < 0.14;
        self.shadow(canvas, at, self.size as f32 * tiles * 0.42, 0.45);
        let wanted = self.size as f32 * tiles;
        if self.size > 5 || wanted >= 10.0 {
            // Under ten dots nobody has a face any more.
            let wanted = wanted.max(10.0);
            let mut place = Place::new(at.0, at.1 - (hop * 1.2).round(), wanted / sprite.width.max(sprite.height) as f32);
            place.tint = tint;
            place.scale = place.scale.min(1.0);
            let sprite: Sprite = if shut { sprite.looking(Gaze::Shut) } else { sprite.clone() };
            canvas.outline(&sprite, place, 0.4);
            canvas.sprite(&sprite, place, &|c| c);
            return;
        }
        // Who floats in a fight floats here too. The others have ears, or a hat, or nothing.
        let shape = match habit(name) {
            Habit::Float => "mini-body-float",
            _ if sprite.height > sprite.width + 2 => "mini-body-tall",
            _ if name.len().is_multiple_of(2) => "mini-body-ears",
            _ => "mini-body",
        };
        let Some(body) = self.game.sprites.get(shape) else { return };
        let mut place = Place::new(at.0, at.1 - hop.round(), 1.0);
        place.tint = tint;
        let main = sprite.main;
        canvas.outline(body, place, 0.45);
        canvas.sprite(body, place, &|c| match c {
            (116, 207, 82) => main,
            (244, 239, 226) if shut => mix(main, (20, 10, 30), 0.5),
            other => other,
        });
    }
}

/// The whole floor, very small, as far as you've seen it. Every dot is two tiles wide and two high.
pub fn overview(game: &Game, dungeon: &Dungeon, buf: &mut Buffer, area: Rect) {
    let mut canvas = Canvas::new(area);
    let scenery = game.floor().scenery;
    let ground = mix(mix(scenery.ground, (255, 236, 210), 0.22), MEMORY, 0.3);
    let wall = mix(scenery.stone, NIGHT, 0.62);
    let start = |hero: i32, all: i32, room: i32| ((hero / 2 - room / 2).min((all + 1) / 2 - room)).max(0);
    let (left, top) = (start(dungeon.hero.0, WIDTH, canvas.w), start(dungeon.hero.1, HEIGHT, canvas.h));
    let dot = |at: Pos| (at.0 / 2 - left, at.1 / 2 - top);
    let (wide, high) = (canvas.w, canvas.h);
    for (y, x) in (0..high).flat_map(|y| (0..wide).map(move |x| (y, x))) {
        let (tx, ty) = ((x + left) * 2, (y + top) * 2);
        let four = [(tx, ty), (tx + 1, ty), (tx, ty + 1), (tx + 1, ty + 1)];
        let seen = |tile: Tile| four.iter().any(|at| dungeon.seen(*at) && dungeon.tile(*at) == tile);
        if seen(Tile::Floor) {
            canvas.put(x, y, ground);
        } else if seen(Tile::Wall) {
            canvas.put(x, y, wall);
        }
    }
    let blink = (game.clock * 4.0).sin() * 0.5 + 0.5;
    for thing in dungeon.things.iter().filter(|t| dungeon.seen(t.at)) {
        let color = match &thing.what {
            What::Stone(id) if game.save.read.contains(id) => (92, 110, 126),
            What::Stone(_) => mix((70, 170, 180), (190, 255, 250), blink),
            What::Fight(_) => (242, 158, 80),
            What::Boss => (250, 80, 70),
            What::Camp => (255, 200, 90),
            What::Forge => (170, 176, 196),
            What::Stairs => mix((90, 170, 80), (190, 255, 160), blink),
            What::Page(_) => (244, 226, 180),
            // What wanders about isn't on any map.
            What::Mob(_) | What::Stray(_) | What::Scribble(_) | What::Hole => continue,
        };
        let (x, y) = dot(thing.at);
        canvas.put(x, y, color);
    }
    let (x, y) = dot(dungeon.hero);
    canvas.put(x, y, mix((248, 200, 90), (255, 255, 255), blink));
    canvas.show(buf, area);
}

/// A small flame, that never looks the same twice. `at` is where it burns.
fn flame(canvas: &mut Canvas, at: (f32, f32), big: bool, clock: f32) {
    let t = clock * 9.0;
    let sway = ((t * 0.8).sin() * 0.9).round();
    let tall = (t * 1.7).sin() > -0.2;
    let mut dot = |dx: f32, dy: f32, color: Rgb| canvas.dot(at.0 + dx, at.1 + dy, 1.0, color, 1.0);
    if big {
        for dx in [-1.0, 1.0] {
            dot(dx, 0.0, (226, 92, 48));
            dot(dx, -1.0, (242, 145, 61));
        }
        dot(0.0, 0.0, (248, 200, 90));
        dot(0.0, -1.0, (255, 236, 150));
        dot(sway.min(0.0), -2.0, (248, 200, 90));
        dot(sway.max(0.0), -2.0, (242, 145, 61));
        if tall {
            dot(sway, -3.0, (242, 145, 61));
        }
    } else {
        dot(0.0, 0.0, (242, 145, 61));
        dot(0.0, -1.0, (255, 226, 130));
        if tall {
            dot(sway * 0.5, -2.0, (242, 145, 61));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    /// Every floor there is, with somebody standing in the first room.
    fn floors() -> Vec<Game> {
        let count = Game::new(None, Rng::new(1)).unwrap().floors.len();
        (1..=count)
            .map(|number| {
                let mut game = Game::new(None, Rng::new(number as u64)).unwrap();
                game.enter_floor(number);
                game.save.dungeon.as_mut().unwrap().look();
                game
            })
            .collect()
    }

    fn picture(game: &Game, near: &Closeup, width: u16, height: u16) -> Buffer {
        let area = Rect::new(0, 0, width, height);
        let mut buf = Buffer::empty(area);
        near.draw(game, game.save.dungeon.as_ref().unwrap(), &mut buf, area, 1.0);
        buf
    }

    #[test]
    fn a_tile_gets_as_big_as_the_window_allows() {
        let size = |w, h| tile_size(Rect::new(0, 0, w, h));
        assert_eq!(size(53, 19), 4, "the smallest window: 80 by 24");
        assert!(size(83, 27) > size(53, 19));
        assert_eq!(size(400, 120), 12, "and no bigger, or you'd stand in front of a wall of dots");
    }

    #[test]
    fn gliding_arrives_and_never_goes_too_far() {
        let mut at = (3.5, 3.5);
        let mut steps = 0;
        while at != (4.5, 3.5) {
            let before = at;
            at = glide(at, (4.5, 3.5), 11.0, 0.016);
            assert!(at.0 > before.0 && at.0 <= 4.5);
            steps += 1;
        }
        assert!((3..20).contains(&steps), "one step took {steps} pictures");
        assert_eq!(glide((3.5, 3.5), (40.5, 3.5), 11.0, 0.016), (40.5, 3.5), "a new floor isn't glided to");
    }

    /// The names are put together from two parts, so the compiler can't tell when one is missing.
    #[test]
    fn every_small_picture_is_there_in_both_sizes() {
        let sprites = crate::pixels::load();
        for name in ["her", "her-step", "him", "him-step", "stone", "forge", "golem", "page", "scribble", "hole", "stairs", "logs", "chest"] {
            for set in ["map", "mini"] {
                assert!(sprites.contains_key(&format!("{set}-{name}")), "{set}-{name} is missing");
            }
        }
        for name in ["mini-body", "mini-body-ears", "mini-body-tall", "mini-body-float"] {
            assert!(sprites.contains_key(name), "{name} is missing");
        }
    }

    #[test]
    fn every_floor_can_be_drawn_in_every_window() {
        for game in floors() {
            let dungeon = game.save.dungeon.as_ref().unwrap();
            let mut near = Closeup::default();
            near.tick(dungeon, 0.0);
            for (width, height) in [(53, 19), (60, 19), (83, 27), (173, 47), (300, 90)] {
                let buf = picture(&game, &near, width, height);
                // Not only one spot: a dark label may be there, with the name of what's beside you.
                let around = (0..45).map(|i| buf[(width / 2 + i % 9 - 4, height / 2 + i / 9 - 2)].bg);
                let light = around.filter(|c| *c != crate::pixels::color(NIGHT)).count();
                assert!(light > 22, "floor {}: it's dark where you stand, at {width}x{height}", dungeon.floor);
            }
        }
    }

    /// The map is worth walking for: what you haven't seen stays black.
    #[test]
    fn what_you_have_not_seen_is_not_shown() {
        for mut game in floors() {
            let far = game.save.dungeon.as_ref().unwrap().find(&What::Boss).unwrap().at;
            let mut near = Closeup::default();
            near.tick(game.save.dungeon.as_ref().unwrap(), 0.0);
            // The picture shows the boss's room, but nobody has been there.
            near.camera = middle(far);
            game.clock = 1.0;
            let buf = picture(&game, &near, 53, 9);
            let night = crate::pixels::color(NIGHT);
            for y in 0..9 {
                for x in 0..53 {
                    let cell = &buf[(x, y)];
                    // A cell with one colour is a space, and then its front colour doesn't matter.
                    let dark = cell.bg == night && (cell.symbol() == " " || cell.fg == night);
                    assert!(dark, "floor {}: something shines through at {x}, {y}", game.floor().number);
                }
            }
        }
    }

    /// Everybody on the map says who they are when you stand next to them.
    #[test]
    fn whoever_is_close_has_a_name() {
        for mut game in floors() {
            let things = game.save.dungeon.as_ref().unwrap().things.clone();
            for thing in things {
                let dungeon = game.save.dungeon.as_mut().unwrap();
                let next_to = [(1, 0), (-1, 0), (0, 1), (0, -1)].map(|(dx, dy)| (thing.at.0 + dx, thing.at.1 + dy));
                let free = next_to.into_iter().find(|at| dungeon.tile(*at) == Tile::Floor && dungeon.thing_at(*at).is_none());
                let Some(free) = free else { continue };
                dungeon.hero = free;
                dungeon.look();
                let mut near = Closeup::default();
                near.tick(game.save.dungeon.as_ref().unwrap(), 0.0);
                let buf = picture(&game, &near, 83, 27);
                let text: String = buf.content().iter().map(|c| c.symbol()).filter(|s| *s != "▀").collect();
                assert!(text.trim().len() > 2, "nobody says what this is: {:?}", thing.what);
            }
        }
    }
}
