//! Walking around with a lantern.

use super::{Go, Screen, bag::Bag, camp::Camp, duel::Duel, ending::Ending, entrance, farewell, forge::Forge, guide::Guide, lesson::Lesson, notebook::Notebook, pad::PadScreen, promotion, scrap::Scrap, wardrobe::Wardrobe};
use crate::closeup::{Closeup, flicker, overview};
use crate::content::Role;
use crate::dungeon::{Dungeon, HEIGHT, LIGHT, Pos, Thing, Tile, What, distance};
use crate::game::Game;
use crate::paint::{self, bold, fg};
use crate::pixels::{color, mix};
use crate::rank::time;
use crate::scenery::Wall;
use crate::scrap;
use crate::sound::{Air, Noise, Tune};
use ratatui::{
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent},
    layout::Rect,
    text::{Line, Span},
};
use std::collections::VecDeque;

const SIDE: u16 = 27;

/// What the keys do. The guide explains each of them.
pub(super) const KEYS: &[(&str, &str)] =
    &[("arrows", "walk"), ("Tab", "next thing"), ("n", "notes"), ("b", "bag"), ("i", "gear"), ("p", "pad"), ("?", "guide")];

/// Lines left behind by others. Some of them are even true.
const SCRIBBLES: &[&str] = &[
    "Scratched in the floor: \"The compiler is not angry. It's worried about you.\"",
    "A note: \"Dear diary. Fought the borrow checker again today. It was right again today.\"",
    "Somebody has written `unwrap()` on the wall, and under it, in another hand: \"famous last words\".",
    "A sign: MIND THE GAP BETWEEN 1..4 AND 1..=4.",
    "Chalk marks, in groups of five. The last group has six. \"off by one\", says a small voice.",
    "\"If you can read this, your lantern implements Read.\"",
    "A wanted poster for a semicolon. Last seen at the end of a function.",
    "\"I came down here with a null pointer. They wouldn't let me in with it.\"",
    "A child's drawing of a crab. It's quite good.",
    "\"Rule 1 of the dungeon: one owner. Rule 2: see rule 1.\"",
    "Neatly carved: \"It compiles on my floor.\"",
    "\"Wanted: brave hero, 10 years of experience with this dungeon. (The dungeon is 2 years old.)\"",
    "A half-eaten sandwich. The other half has been moved.",
    "\"println! was here\"",
    "Someone counted the rats here: 255. Then, crossed out, 0.",
    "\"To whoever finds my sword: it's yours now. That's how it works.\"",
    "A mousetrap with a `todo!()` in it.",
    "\"Rustaceans do it with explicit lifetimes.\" Under it: \"please keep the walls tidy\".",
];

pub struct Map {
    /// Steps still to take when walking by itself.
    way: VecDeque<Pos>,
    pause: f32,
    /// A doorway whose stone you skipped. Bump again and the fight starts anyway.
    warned: Option<String>,
    menu: bool,
    /// A diary page you've just picked up.
    page: Option<String>,
    /// The mob you're fighting, to take it off the map if you win.
    mob: Option<Pos>,
    scraps_before: usize,
    /// When you last walked into a wall.
    bumped: f32,
    steps: u8,
    /// How many monsters lay beaten when you walked into this one.
    beaten: usize,
    /// The picture from close by, and whether you look at the whole map instead.
    near: Closeup,
    far: bool,
    /// Fades the lantern in when you arrive.
    light: f32,
}

impl Map {
    pub fn new() -> Self {
        Self {
            way: VecDeque::new(),
            pause: 0.0,
            warned: None,
            menu: false,
            page: None,
            mob: None,
            scraps_before: 0,
            bumped: 0.0,
            steps: 0,
            beaten: 0,
            near: Closeup::default(),
            far: false,
            light: 0.0,
        }
    }

    fn step(&mut self, game: &mut Game, dx: i32, dy: i32) -> Go {
        let Some(dungeon) = &game.save.dungeon else { return Go::Close };
        let to = (dungeon.hero.0 + dx, dungeon.hero.1 + dy);
        if dungeon.tile(to) != Tile::Floor {
            // Leaning on an arrow key shouldn't sound like a drum.
            if game.clock - self.bumped > 0.35 {
                game.sound.play(Noise::Bump);
            }
            self.bumped = game.clock;
            return Go::Stay;
        }
        if let Some(i) = dungeon.thing_at(to) {
            let thing = dungeon.things[i].clone();
            return self.touch(game, thing);
        }
        self.warned = None;
        self.move_to(game, to)
    }

    fn move_to(&mut self, game: &mut Game, to: Pos) -> Go {
        let Some(dungeon) = &mut game.save.dungeon else { return Go::Close };
        dungeon.hero = to;
        dungeon.look();
        self.steps = self.steps.wrapping_add(1);
        // Walking by yourself goes fast, so there you hear every third step.
        if self.way.is_empty() || self.steps.is_multiple_of(3) {
            game.sound.play(Noise::Step(self.steps % 3));
        }
        let stray = dungeon.things.iter().any(|t| matches!(t.what, What::Stray(_)) && dungeon.lit(t.at));
        if stray && !game.save.stray_seen {
            game.save.stray_seen = true;
            self.way.clear();
            game.news.push("\"That one's a stray,\" Lint whispers. \"It wanders about with a problem that no stone will tell you about. But you know enough to work it out.\"".into());
        }
        if let Some(i) = dungeon.move_mobs(&mut game.rng) {
            let mob = dungeon.things[i].clone();
            return self.touch(game, mob);
        }
        Go::Stay
    }

    /// You walked into something, or it walked into you.
    fn touch(&mut self, game: &mut Game, thing: Thing) -> Go {
        self.way.clear();
        self.beaten = game.save.beaten.len();
        match &thing.what {
            What::Stone(_) => game.sound.play(Noise::Stone),
            What::Forge => game.sound.play(Noise::Anvil.loud(0.5)),
            What::Scribble(_) | What::Page(_) => game.sound.play(Noise::Paper),
            _ => {}
        }
        match &thing.what {
            What::Stone(id) => match game.lesson(id) {
                Some(lesson) => Go::Open(Box::new(Lesson::new(lesson.clone(), game))),
                None => Go::Stay,
            },
            What::Fight(id) => {
                let Some(fight) = game.meet(id) else { return Go::Stay };
                let skipped = fight.role == Role::Guard && !game.save.read.contains(&fight.lesson);
                if skipped && self.warned.as_ref() != Some(id) {
                    self.warned = Some(id.clone());
                    game.tell("Lint tugs at your sleeve. \"The glowing stone in this room shows you how to beat this guard. Walk into the guard again if you'd rather fight right away.\"");
                    return Go::Stay;
                }
                Go::Open(Box::new(Duel::new(fight, game)))
            }
            What::Stray(id) => {
                let Some(fight) = game.meet(id) else { return Go::Stay };
                if !game.save.read.contains(&fight.after) && self.warned.as_ref() != Some(id) {
                    self.warned = Some(id.clone());
                    game.tell("\"Not yet,\" says Lint. \"The stone that helps with this one is further on. Walk into the monster again to try it anyway.\"");
                    return Go::Stay;
                }
                Go::Open(Box::new(Duel::new(fight, game)))
            }
            What::Boss => {
                let stages: Vec<_> = game.floor().with_role(Role::Boss).filter_map(|f| game.meet(&f.id)).collect();
                Go::Open(entrance::meet(stages, game))
            }
            What::Mob(kind) => {
                self.mob = Some(thing.at);
                self.scraps_before = game.save.scraps_won;
                Go::Open(Box::new(Scrap::new(kind, game)))
            }
            What::Camp => Go::Open(Box::new(Camp::new())),
            What::Forge => Go::Open(Box::new(Forge::new(game))),
            What::Scribble(n) => {
                let text = SCRIBBLES[n % SCRIBBLES.len()];
                if let Some(d) = &mut game.save.dungeon {
                    d.things.retain(|t| t.at != thing.at);
                }
                game.tell(text);
                self.move_to(game, thing.at)
            }
            What::Page(n) => {
                let floor = game.floor();
                let text = floor.pages.get(*n).cloned().unwrap_or_default();
                let page = (floor.number, *n);
                if let Some(d) = &mut game.save.dungeon {
                    d.remove(&thing.what);
                }
                if !game.save.pages.contains(&page) {
                    game.save.pages.push(page);
                }
                game.store();
                self.page = Some(text);
                self.move_to(game, thing.at)
            }
            What::Hole => {
                if self.warned.as_deref() != Some("hole") {
                    self.warned = Some("hole".into());
                    let boss = game.floor().with_role(Role::Boss).next().map(|f| f.name.clone()).unwrap_or_default();
                    game.tell(format!("A hole in the floor. Far below, {boss} is snoring. \"If you know all of this already, that's the quick way,\" says Lint. Step on it again to jump."));
                    return Go::Stay;
                }
                self.warned = None;
                game.sound.play(Noise::Fall);
                let stages: Vec<_> = game.floor().with_role(Role::Boss).filter_map(|f| game.meet(&f.id)).collect();
                Go::Open(entrance::meet(stages, game))
            }
            What::Stairs => {
                let next = game.save.dungeon.as_ref().map_or(1, |d| d.floor) + 1;
                if next <= game.floors.len() {
                    return Go::Swap(farewell::down(next, game));
                }
                // There's no floor below this one. There's a train.
                Go::Swap(Box::new(Ending::new(game)))
            }
        }
    }

    /// Where to go next, and how to say it.
    fn goal(game: &Game) -> Option<(Pos, String)> {
        let dungeon = game.save.dungeon.as_ref()?;
        if let Some(stairs) = dungeon.find(&What::Stairs) {
            let last = game.floor().number == game.floors.len();
            return Some((stairs.at, if last { "Go to platform 9. Wren is waiting." } else { "Take the stairs down." }.into()));
        }
        let floor = game.floor();
        for lesson in &floor.lessons {
            let Some(guard) = floor.guard_of(&lesson.id) else { continue };
            let Some(door) = dungeon.find(&What::Fight(guard.id.clone())) else { continue };
            if !game.save.read.contains(&lesson.id) {
                let stone = dungeon.find(&What::Stone(lesson.id.clone()))?;
                return Some((stone.at, "Find the glowing stone and see what it says.".into()));
            }
            return Some((door.at, format!("{} is in the doorway. You know what it fears.", guard.name)));
        }
        let boss = floor.with_role(Role::Boss).next()?;
        Some((dungeon.find(&What::Boss)?.at, format!("{} waits behind the last door.", boss.name)))
    }

    /// Tab: walk there by yourself, no arrow keys needed.
    fn walk_to_goal(&mut self, game: &mut Game) {
        let Some((goal, _)) = Self::goal(game) else { return };
        let Some(dungeon) = &game.save.dungeon else { return };
        match dungeon.way_to(goal, false) {
            Some(way) => self.way = way.into(),
            None => game.tell("Something small is standing in the way."),
        }
    }

    fn mobs_in_sight(dungeon: &Dungeon) -> usize {
        dungeon.things.iter().filter(|t| matches!(t.what, What::Mob(_)) && dungeon.lit(t.at)).count()
    }
}

impl Screen for Map {
    fn air(&self, game: &Game) -> Option<Air> {
        Some(Tune::Floor(game.floor().number as u32).calm())
    }

    fn key(&mut self, key: KeyEvent, game: &mut Game) -> Go {
        if self.page.take().is_some() {
            return Go::Stay;
        }
        if self.menu {
            self.menu = false;
            return match key.code {
                KeyCode::Char('m' | '+' | '=' | '-') | KeyCode::Left | KeyCode::Right => {
                    self.menu = true;
                    match key.code {
                        KeyCode::Char('m') => game.sound.toggle(),
                        KeyCode::Char('-') => game.sound.turn(-1),
                        KeyCode::Left => game.sound.turn_music(-1),
                        KeyCode::Right => game.sound.turn_music(1),
                        _ => game.sound.turn(1),
                    }
                    Go::Stay
                }
                KeyCode::Char('q') => {
                    game.store();
                    Go::Quit
                }
                KeyCode::Char('t') => {
                    game.store();
                    Go::Close
                }
                _ => Go::Stay,
            };
        }
        let walking = !self.way.is_empty();
        self.way.clear();
        match key.code {
            KeyCode::Left | KeyCode::Char('a' | 'h') => self.step(game, -1, 0),
            KeyCode::Right | KeyCode::Char('d' | 'l') => self.step(game, 1, 0),
            KeyCode::Up | KeyCode::Char('w' | 'k') => self.step(game, 0, -1),
            KeyCode::Down | KeyCode::Char('s' | 'j') => self.step(game, 0, 1),
            KeyCode::Tab => {
                if !walking {
                    self.walk_to_goal(game);
                }
                Go::Stay
            }
            KeyCode::Char('n') => Go::Open(Box::new(Notebook::new())),
            KeyCode::Char('b') => Go::Open(Box::new(Bag::new())),
            KeyCode::Char('i') => Go::Open(Box::new(Wardrobe::new(game))),
            KeyCode::Char('p') => Go::Open(Box::new(PadScreen::new(game))),
            KeyCode::Char('m') => {
                game.sound.toggle();
                Go::Stay
            }
            KeyCode::Char('z') => {
                self.far = !self.far;
                game.sound.play(Noise::Paper);
                Go::Stay
            }
            KeyCode::Char('?') => Go::Open(Box::new(Guide::signs())),
            KeyCode::Esc => {
                self.menu = true;
                Go::Stay
            }
            _ => Go::Stay,
        }
    }

    fn tick(&mut self, game: &mut Game, dt: f32) -> Go {
        self.light = (self.light + dt * 1.6).min(1.0);
        if let Some(dungeon) = &game.save.dungeon {
            self.near.tick(dungeon, dt);
            for play in self.near.stir(dungeon, game.floor().scenery.wall, dt) {
                game.sound.play(play);
            }
        }
        self.pause -= dt;
        if self.pause > 0.0 || self.way.is_empty() {
            return Go::Stay;
        }
        self.pause = 0.06;
        let Some(dungeon) = &game.save.dungeon else { return Go::Close };
        let before = Self::mobs_in_sight(dungeon);
        let hero = dungeon.hero;
        let Some(to) = self.way.pop_front() else { return Go::Stay };
        let go = self.step(game, to.0 - hero.0, to.1 - hero.1);
        // Stop walking when a monster comes into the light. You may want to go around it.
        if game.save.dungeon.as_ref().is_some_and(|d| Self::mobs_in_sight(d) > before) {
            self.way.clear();
        }
        go
    }

    fn resume(&mut self, game: &mut Game) -> Go {
        if let Some(at) = self.mob.take()
            && game.save.scraps_won > self.scraps_before
            && let Some(d) = &mut game.save.dungeon
        {
            d.things.retain(|t| t.at != at || !matches!(t.what, What::Mob(_)));
        }
        if game.save.beaten.len() > self.beaten {
            game.sound.play(Noise::Door);
        }
        self.beaten = game.save.beaten.len();
        game.store();
        promotion::due(game)
    }

    /// You, in the middle of the world, which has the panel to its right and the news below it.
    fn heart(&self, area: Rect) -> (u16, u16) {
        (area.width.saturating_sub(SIDE) / 2, area.height.saturating_sub(5) / 2)
    }

    fn draw(&mut self, game: &Game, buf: &mut Buffer, area: Rect) {
        let Some(dungeon) = &game.save.dungeon else { return };
        let news = 4;
        let world = Rect::new(area.x, area.y, area.width - SIDE, area.height - news - 1);
        if self.far {
            draw_world(game, dungeon, buf, world, self.light);
        } else {
            self.near.draw(game, dungeon, buf, world, self.light);
        }
        draw_side(game, buf, Rect::new(world.right(), area.y, SIDE, area.height - 1), self.far);
        let below = Rect::new(area.x + 1, world.bottom(), world.width - 2, news);
        let mut lines = Vec::new();
        for (i, text) in game.news.iter().enumerate().rev() {
            let newest = i + 1 == game.news.len();
            let mut wrapped = paint::wrap(text, below.width, fg(if newest { paint::TEXT } else { paint::FAINT }));
            if lines.len() + wrapped.len() > news as usize && !lines.is_empty() {
                break;
            }
            wrapped.append(&mut lines);
            lines = wrapped;
        }
        paint::write(buf, below, lines);
        paint::keys(
            buf,
            Rect::new(area.x, area.bottom() - 1, area.width, 1),
            KEYS,
        );
        if self.menu {
            let inner = paint::popup(buf, area, 52, 18, "Paused", paint::GOLD);
            let played = time(game.save.played);
            let text = format!(
                "{}\n\nYou've been down here for «{played}».\n\n`q`  leave the game\n\n`t`  back to the first screen\n\n`m`  sound: {}\n\n`-` `+`  softer, louder\n\n`F5`  music: {}\n\n`←` `→`  softer, louder",
                if game.trouble.is_none() { "Your adventure is saved." } else { "«Your adventure can't be saved right now.»" },
                game.sound.status(),
                game.sound.music_status()
            );
            paint::write(buf, inner, paint::wrap(&text, inner.width, fg(paint::TEXT)));
        }
        if let Some(text) = &self.page {
            let lines = paint::wrap(text, 48, fg(paint::TEXT));
            let inner = paint::popup(buf, area, 54, lines.len() as u16 + 4, "A page from a diary", paint::EMBER);
            paint::write(buf, Rect::new(inner.x + 2, inner.y + 1, inner.width - 4, inner.height - 1), lines);
            paint::keys(buf, Rect::new(area.x, area.bottom() - 1, area.width, 1), &[("Enter", "put it in the notebook")]);
        }
    }
}

/// The sign for a thing, two letters wide, and its colour.
fn sign(game: &Game, thing: &Thing) -> (&'static str, (u8, u8, u8)) {
    match &thing.what {
        What::Stone(id) if game.save.read.contains(id) => ("▟▙", (86, 104, 120)),
        What::Stone(_) => {
            let glow = (game.clock * 3.0).sin() * 0.5 + 0.5;
            ("▟▙", mix((70, 170, 180), (170, 250, 246), glow))
        }
        What::Fight(id) => match game.fight(id).map(|f| f.role) {
            Some(Role::Elite) => (blink(game, thing, "ÒÓ", "──"), (188, 138, 236)),
            Some(Role::Golem) => ("▣▣", (150, 190, 220)),
            _ => (blink(game, thing, "òó", "──"), (242, 158, 80)),
        },
        What::Stray(_) => (blink(game, thing, "°°", "──"), (124, 222, 180)),
        What::Boss => (blink(game, thing, "◣◢", "▂▂"), (250, 80, 70)),
        What::Mob(_) => (blink(game, thing, "••", "··"), (238, 98, 92)),
        What::Camp => {
            let flame = (game.clock * 7.0).sin() * 0.5 + 0.5;
            ("◢◣", mix((226, 96, 40), (255, 214, 110), flame))
        }
        What::Forge => ("▀┳", (170, 176, 196)),
        What::Scribble(_) => ("~~", (120, 106, 120)),
        What::Page(_) => ("▤ ", (244, 226, 180)),
        What::Hole => ("()", (110, 90, 130)),
        What::Stairs => ("▚▚", (130, 214, 112)),
    }
}

/// Eyes blink now and then, and not all at the same time.
fn blink(game: &Game, thing: &Thing, open: &'static str, shut: &'static str) -> &'static str {
    let own = (thing.at.0 * 7 + thing.at.1 * 13) as f32;
    if (game.clock + own) % 4.3 < 0.14 { shut } else { open }
}

/// What lies around on the ground, a little of it here and there.
fn litter(wall: Wall) -> (&'static str, &'static str) {
    match wall {
        Wall::Stones => ("· ", " ,"),
        Wall::Columns => ("  ", " ·"),
        Wall::Shelves => ("= ", " -"),
        Wall::Hooks => ("  ", " ?"),
        Wall::Tiles => ("° ", " ,"),
        Wall::Curtains => ("× ", " '"),
        Wall::Wallpaper => ("◇ ", " ·"),
        Wall::Boxes => ("▫ ", " ▪"),
        Wall::Spools => ("~ ", " ·"),
        Wall::Platform => ("· ", " ."),
    }
}

/// The whole floor from far above: every tile is two letters.
fn draw_world(game: &Game, dungeon: &Dungeon, buf: &mut Buffer, area: Rect, fade: f32) {
    let (cols, rows) = (area.width as i32 / 2, area.height as i32);
    let hero = dungeon.hero;
    let scenery = game.floor().scenery;
    let (stone, ground) = (scenery.stone, scenery.ground);
    let clock = flicker(game.clock);
    let restless = (clock * 6.1).sin() * 0.03 + (clock * 13.7).sin() * 0.02;
    for row in 0..rows {
        for col in 0..cols {
            let at = (hero.0 - cols / 2 + col, hero.1 - rows / 2 + row);
            if !dungeon.seen(at) {
                continue;
            }
            let tile = dungeon.tile(at);
            let near = 1.0 - distance(hero, at) / (LIGHT as f32 + 1.5) + restless;
            let light = if dungeon.lit(at) { near.clamp(0.12, 1.0) * fade } else { 0.0 };
            let (sx, sy) = (area.x + col as u16 * 2, area.y + row as u16);
            // A little unevenness, so that a floor isn't one flat colour.
            let grain = ((at.0 * 31 + at.1 * 17) & 7) as f32 / 7.0;
            let (text, front, back) = match tile {
                Tile::Rock => continue,
                Tile::Wall => {
                    let top = mix(mix((30, 25, 40), (44, 36, 54), grain), stone, light * 0.8);
                    let face = mix(mix((22, 18, 30), (28, 23, 36), grain), mix(stone, (24, 8, 16), 0.32), light * 0.9);
                    // A wall with floor below it shows its front.
                    if dungeon.tile((at.0, at.1 + 1)) == Tile::Floor { ("▀▀", top, face) } else { ("  ", top, top) }
                }
                Tile::Pillar => {
                    let round = mix((38, 33, 50), mix(stone, (255, 240, 220), 0.3), light);
                    ("▐▌", round, mix((18, 14, 24), ground, light))
                }
                Tile::Floor => {
                    let checked = scenery.wall == Wall::Tiles && (at.0 + at.1) % 2 == 0;
                    let own = if checked { mix(ground, (18, 10, 16), 0.3) } else { mix(ground, (255, 230, 200), grain * 0.05) };
                    let dot = mix((34, 29, 42), mix(own, (255, 230, 190), 0.25), light);
                    let own = mix(mix((19, 15, 25), (23, 18, 29), grain), own, light);
                    let (left, right) = litter(scenery.wall);
                    (if grain > 0.8 { left } else if grain < 0.15 { right } else { "  " }, dot, own)
                }
            };
            for (i, letter) in text.chars().enumerate() {
                buf[(sx + i as u16, sy)].set_char(letter).set_fg(color(front)).set_bg(color(back));
            }
            if at == hero {
                buf.set_string(sx, sy, "@", bold(paint::GOLD));
                buf.set_string(sx + 1, sy, "†", bold(paint::TEXT));
                continue;
            }
            if let Some(i) = dungeon.thing_at(at) {
                let thing = &dungeon.things[i];
                let moves = matches!(thing.what, What::Mob(_) | What::Stray(_));
                // Things that walk are only shown where you can see them right now.
                if light > 0.0 || !moves {
                    let (text, own) = sign(game, thing);
                    let shade = if light > 0.0 { own } else { mix(own, (30, 25, 40), 0.55) };
                    for (i, letter) in text.chars().enumerate() {
                        buf[(sx + i as u16, sy)].set_char(letter).set_style(bold(color(shade)));
                    }
                }
            }
        }
    }
}

fn draw_side(game: &Game, buf: &mut Buffer, area: Rect, far: bool) {
    let floor = game.floor();
    let inner = paint::panel(buf, area, &format!("Floor {}", floor.number), paint::EDGE);
    let (x, w) = (inner.x + 1, inner.width - 2);
    let mut y = inner.y;
    let bottom = inner.bottom();
    let mut put = |buf: &mut Buffer, lines: Vec<Line>, gap: u16| {
        let room = bottom.saturating_sub(y);
        y += paint::write(buf, Rect::new(x, y, w, room), lines) + gap;
        y
    };
    put(buf, paint::wrap(&floor.name, w, bold(paint::GOLD)), 1);
    let save = &game.save;
    let health = Line::from(vec![
        Span::styled("♥ ", bold(paint::RED)),
        Span::styled(format!("{}", save.hp), bold(paint::TEXT)),
        Span::styled(format!(" of {}", save.max_hp), fg(paint::SOFT)),
        Span::styled(format!("   ◆ {}", save.shards), bold(paint::CYAN)),
    ]);
    let at = put(buf, vec![health], 0);
    paint::bar(buf, Rect::new(x, at, w, 1), save.hp as f32 / save.max_hp as f32, paint::RED);
    put(buf, vec![Line::default()], 1);
    if let Some((_, text)) = Map::goal(game) {
        put(buf, paint::wrap(&text, w, fg(paint::TEXT)), 1);
    }
    let strays: Vec<&str> = floor.with_role(Role::Stray).map(|s| s.id.as_str()).collect();
    if !strays.is_empty() {
        let beaten = strays.iter().filter(|id| save.beaten.contains_key(**id)).count();
        let line = vec![
            Span::styled("°° ", bold(paint::CYAN)),
            Span::styled(format!("strays: {beaten} of {}", strays.len()), fg(paint::SOFT)),
        ];
        put(buf, vec![Line::from(line)], 1);
    }
    let carried = game.carried();
    if !carried.is_empty() {
        put(buf, vec![Line::styled("In your bag", fg(paint::SOFT))], 0);
        let mut spans = Vec::new();
        let mut lines = Vec::new();
        let mut used = 0;
        for (id, honed) in &carried {
            let text = format!(" {}{} ", scrap::rune_text(id).key, if *honed { "+" } else { "" });
            if used + text.len() + 1 > w as usize {
                lines.push(Line::from(std::mem::take(&mut spans)));
                used = 0;
            }
            used += text.len() + 1;
            spans.push(Span::styled(text, bold(paint::NIGHT).bg(if *honed { paint::GOLD } else { paint::PURPLE })));
            spans.push(Span::raw(" "));
        }
        lines.push(Line::from(spans));
        put(buf, lines, 1);
    }
    let worn: Vec<Line> = save
        .worn
        .values()
        .filter_map(|id| game.wardrobe.piece(id))
        .map(|g| Line::styled(format!("· {}", g.name), fg(paint::SOFT)))
        .collect();
    put(buf, vec![Line::styled(game.title(), fg(paint::GOLD))], 0);
    let used = put(buf, worn, 1);
    // What's left of the panel shows the whole floor, if it's enough to see something.
    let high = (bottom.saturating_sub(used + 1)).min(HEIGHT as u16 / 4 + 1);
    if let Some(dungeon) = &save.dungeon
        && high >= 6
    {
        let at = bottom - high;
        let head = Line::from(vec![Span::styled(" z ", bold(paint::NIGHT).bg(paint::SOFT)), Span::styled(if far { " zoom in" } else { " the whole map" }, fg(paint::SOFT))]);
        buf.set_line(x, at - 1, &head, w);
        overview(game, dungeon, buf, Rect::new(x, at, w, high));
    }
}
