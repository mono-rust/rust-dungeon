//! The small ones on the map: a mouse in the cellar, pigeons in the palace, a rabbit that got out of a hat.
//!
//! None of them is a monster. They give you nothing, they're never in your way, and nobody saves where they are. They're
//! there so that a room does something when you walk into it.
//!
//! Each kind has a way of getting about (`Gait`), and that's all the difference there is between a tomato and a button.

use crate::dungeon::{Dungeon, Pos, Tile, distance};
use crate::pixels::Rgb;
use crate::rng::Rng;
use crate::scenery::Wall;
use crate::sound::{Noise, Play, murmur};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Mouse,
    Pigeon,
    /// A sheet of paper that nobody has filed.
    Sheet,
    /// It has eaten itself through half of the files.
    Worm,
    /// A tin mouse with a key in its back.
    Toy,
    Button,
    Tomato,
    /// It was on the menu.
    Snail,
    Rabbit,
    Dove,
    /// They walk about at night and look for their feet.
    Slippers,
    Cat,
    /// The left one. It walks on its fingers and looks for the right one.
    Glove,
    /// A box, until you come too close. Then it has feet.
    Crate,
    /// Somebody has dropped a ball of yarn, and now it's off.
    Yarn,
}

/// How somebody gets from here to there.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Gait {
    /// Sits, runs a bit, sits again. And runs for real when you come close.
    Runs,
    /// The same, but through the air.
    Flies,
    /// Lies there until you push it.
    Rolls,
    /// Goes on and on, and turns around at a wall. This many tiles a second.
    Strolls(f32),
    /// Doesn't get up for anybody. It looks at you, and that's a lot already.
    Stays,
}

impl Kind {
    /// Who lives where.
    fn at_home(wall: Wall) -> &'static [Kind] {
        match wall {
            Wall::Stones => &[Kind::Mouse],
            Wall::Columns => &[Kind::Pigeon],
            Wall::Shelves => &[Kind::Sheet, Kind::Sheet, Kind::Worm],
            Wall::Hooks => &[Kind::Toy, Kind::Button],
            Wall::Tiles => &[Kind::Tomato, Kind::Snail],
            Wall::Curtains => &[Kind::Rabbit, Kind::Dove],
            Wall::Wallpaper => &[Kind::Slippers, Kind::Cat],
            Wall::Boxes => &[Kind::Glove, Kind::Crate, Kind::Pigeon],
            Wall::Platform => &[Kind::Pigeon, Kind::Pigeon, Kind::Cat, Kind::Mouse],
            Wall::Spools => &[Kind::Yarn, Kind::Mouse, Kind::Yarn, Kind::Button],
        }
    }

    fn gait(self) -> Gait {
        match self {
            Kind::Mouse | Kind::Rabbit | Kind::Crate => Gait::Runs,
            Kind::Pigeon | Kind::Dove => Gait::Flies,
            Kind::Sheet | Kind::Button | Kind::Tomato | Kind::Yarn => Gait::Rolls,
            Kind::Worm => Gait::Strolls(0.5),
            Kind::Snail => Gait::Strolls(0.16),
            Kind::Toy => Gait::Strolls(1.7),
            Kind::Slippers => Gait::Strolls(0.8),
            Kind::Glove => Gait::Strolls(1.1),
            Kind::Cat => Gait::Stays,
        }
    }

    /// The name of its picture in `content/map.txt`. A dove is a pigeon in white.
    pub fn picture(self) -> &'static str {
        match self {
            Kind::Mouse => "mouse",
            Kind::Pigeon | Kind::Dove => "pigeon",
            Kind::Sheet => "sheet",
            Kind::Worm => "worm",
            Kind::Toy => "toy",
            Kind::Button => "button",
            Kind::Tomato => "tomato",
            Kind::Snail => "snail",
            Kind::Rabbit => "rabbit",
            Kind::Slippers => "slippers",
            Kind::Cat => "cat",
            Kind::Glove => "glove",
            Kind::Yarn => "yarn",
            Kind::Crate => "crate",
        }
    }

    pub fn repaint(self, color: Rgb) -> Rgb {
        match (self, color) {
            (Kind::Dove, (154, 164, 189)) => (244, 239, 226),
            (Kind::Dove, (93, 102, 132)) => (186, 175, 201),
            _ => color,
        }
    }

    /// What you hear when you startle it.
    fn startled(self) -> Option<Play> {
        match self {
            Kind::Mouse => Some(Noise::Squeak.loud(0.4).pitch(1.9)),
            Kind::Rabbit => Some(Noise::Step(1).loud(0.9).pitch(1.4)),
            Kind::Pigeon | Kind::Dove => Some(Noise::Flutter.loud(0.9)),
            Kind::Sheet => Some(Noise::Paper.loud(0.5)),
            Kind::Button => Some(Noise::Clink.loud(0.5).pitch(1.5)),
            Kind::Tomato => Some(Noise::Land.loud(0.3).pitch(1.8)),
            Kind::Cat => Some(Noise::Purr.loud(0.8)),
            Kind::Crate => Some(Noise::Rattle.loud(0.6).pitch(1.2)),
            Kind::Worm | Kind::Snail | Kind::Toy | Kind::Slippers | Kind::Glove | Kind::Yarn => None,
        }
    }
}

/// One of them, and where it is. Everything is counted in tiles.
#[derive(Debug, Clone)]
pub struct Critter {
    pub kind: Kind,
    pub at: (f32, f32),
    from: (f32, f32),
    to: (f32, f32),
    /// How fast it rolls, and where to.
    push: (f32, f32),
    /// Seconds until it feels like doing something.
    wait: f32,
    /// How far it has gone, to know which foot is in front.
    gone: f32,
    pub left: bool,
    /// How high it is in the air.
    pub up: f32,
    scared: bool,
}

impl Critter {
    fn moves(&self) -> bool {
        self.at != self.to || self.push != (0.0, 0.0)
    }

    /// Which of its two pictures to show.
    pub fn second_picture(&self, clock: f32) -> bool {
        match self.kind.gait() {
            _ if self.kind == Kind::Cat => self.scared,
            Gait::Flies => self.up > 0.0,
            _ => self.moves() && (self.gone * 3.0) as i32 % 2 == 1 || self.kind == Kind::Toy && self.moves() && (clock * 6.0) as i32 % 2 == 1,
        }
    }

    /// Whether its wings are down right now.
    pub fn third_picture(&self, clock: f32) -> bool {
        self.up > 0.0 && (clock * 14.0) as i32 % 2 == 1
    }
}

fn tile(at: (f32, f32)) -> Pos {
    (at.0.floor() as i32, at.1.floor() as i32)
}

fn middle(at: Pos) -> (f32, f32) {
    (at.0 as f32 + 0.5, at.1 as f32 + 0.5)
}

fn far(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

fn free(dungeon: &Dungeon, at: Pos) -> bool {
    dungeon.tile(at) == Tile::Floor && dungeon.thing_at(at).is_none()
}

/// Whether you can go there in a straight line. It looks every tenth of a tile, or somebody would cut a corner and the
/// corner is made of stone.
fn open_way(dungeon: &Dungeon, from: (f32, f32), to: (f32, f32)) -> bool {
    let steps = (far(from, to) * 10.0).ceil() as i32;
    (1..=steps).all(|i| {
        let part = i as f32 / steps as f32;
        dungeon.tile(tile((from.0 + (to.0 - from.0) * part, from.1 + (to.1 - from.1) * part))) == Tile::Floor
    })
}

/// Everybody small on one floor. They have dice of their own, so that a mouse never changes what a monster does.
pub struct Critters {
    pub all: Vec<Critter>,
    rng: Rng,
    /// Seconds until you hear something from far away.
    quiet: f32,
}

impl Default for Critters {
    fn default() -> Self {
        Self { all: Vec::new(), rng: Rng::new(0), quiet: 6.0 }
    }
}

impl Critters {
    /// One for about every room: somewhere in the open, and never two in the same place.
    pub fn new(dungeon: &Dungeon, wall: Wall) -> Self {
        let mut rng = Rng::new((dungeon.start.0 * 131 + dungeon.start.1 * 17) as u64 + dungeon.floor as u64 * 7919);
        let around = |at: Pos| (-1..=1).flat_map(move |dy| (-1..=1).map(move |dx| (at.0 + dx, at.1 + dy)));
        let mut spots: Vec<Pos> = (0..crate::dungeon::HEIGHT)
            .flat_map(|y| (0..crate::dungeon::WIDTH).map(move |x| (x, y)))
            .filter(|at| around(*at).all(|next| free(dungeon, next)) && distance(*at, dungeon.start) > 2.5)
            .collect();
        rng.shuffle(&mut spots);
        let kinds = Kind::at_home(wall);
        let mut all: Vec<Critter> = Vec::new();
        for at in spots {
            if all.iter().all(|other| distance(tile(other.at), at) > 6.5) {
                let kind = kinds[all.len() % kinds.len()];
                let here = middle(at);
                let left = rng.chance(50);
                all.push(Critter { kind, at: here, from: here, to: here, push: (0.0, 0.0), wait: rng.range(5, 40) as f32 / 10.0, gone: 0.0, left, up: 0.0, scared: false });
            }
        }
        Self { all, rng, quiet: 6.0 }
    }

    /// `hero` is where you are in the picture, so that a mouse runs from what you see. Gives back what there is to hear.
    pub fn tick(&mut self, dungeon: &Dungeon, wall: Wall, hero: (f32, f32), dt: f32) -> Vec<Play> {
        let mut heard = Vec::new();
        let rng = &mut self.rng;
        for one in &mut self.all {
            let near = far(one.at, hero);
            // Whoever is far away does nothing at all. Nobody would see it.
            if near > 14.0 {
                continue;
            }
            let side = ((one.at.0 - hero.0) / 9.0).clamp(-0.8, 0.8);
            let before = one.at;
            let startled = match one.kind.gait() {
                Gait::Runs | Gait::Flies => one.run(dungeon, hero, near, rng, dt),
                Gait::Rolls => one.roll(dungeon, hero, near, rng, dt),
                Gait::Strolls(speed) => {
                    one.stroll(dungeon, speed, rng, dt);
                    false
                }
                Gait::Stays => {
                    // It wakes up when you're close, and doesn't mind at all.
                    let awake = near < if one.scared { 4.0 } else { 2.2 };
                    one.left = if awake { hero.0 < one.at.0 } else { one.left };
                    let news = awake && !one.scared;
                    one.scared = awake;
                    news
                }
            };
            one.gone += far(before, one.at);
            if one.at.0 != before.0 {
                one.left = one.at.0 < before.0;
            }
            if startled && dungeon.lit(tile(before)) {
                heard.extend(one.kind.startled().map(|play| play.side(side)));
            }
        }
        self.quiet -= dt;
        if self.quiet <= 0.0 {
            self.quiet = self.rng.range(80, 190) as f32 / 10.0;
            heard.push(murmur(dungeon, wall, &mut self.rng));
        }
        heard
    }
}

impl Critter {
    /// Somewhere to go, in a straight line and with nothing in between.
    fn somewhere(&self, dungeon: &Dungeon, reach: i32, rng: &mut Rng) -> Option<(f32, f32)> {
        let here = tile(self.at);
        let to = (here.0 + rng.range(-reach, reach), here.1 + rng.range(-reach, reach));
        (to != here && free(dungeon, to) && open_way(dungeon, self.at, middle(to))).then(|| middle(to))
    }

    fn run(&mut self, dungeon: &Dungeon, hero: (f32, f32), near: f32, rng: &mut Rng, dt: f32) -> bool {
        let flies = self.kind.gait() == Gait::Flies;
        let mut startled = false;
        if near < 2.4 && !(self.scared && self.moves()) {
            // The best of a few places. If none is further from you than this one, it stays and hopes.
            let reach = if flies { 7 } else { 4 };
            let best = (0..24).filter_map(|_| self.somewhere(dungeon, reach, rng)).max_by(|a, b| far(*a, hero).total_cmp(&far(*b, hero)));
            if let Some(to) = best.filter(|to| far(*to, hero) > near + 0.8) {
                (self.from, self.to, self.scared, startled) = (self.at, to, true, true);
            }
        }
        if self.at != self.to {
            let speed = match (flies, self.scared) {
                (true, _) => 5.0,
                (false, true) => 7.5,
                (false, false) => 3.0,
            };
            let left = far(self.at, self.to);
            let step = speed * dt;
            if step >= left {
                (self.at, self.up, self.scared) = (self.to, 0.0, false);
                self.wait = rng.range(10, 50) as f32 / 10.0;
            } else {
                self.at = (self.at.0 + (self.to.0 - self.at.0) / left * step, self.at.1 + (self.to.1 - self.at.1) / left * step);
                let part = far(self.from, self.at) / far(self.from, self.to).max(0.01);
                self.up = if flies { (part * std::f32::consts::PI).sin().max(0.05) * 1.3 } else { 0.0 };
            }
            return startled;
        }
        self.wait -= dt;
        // A box that nobody looks at is just a box.
        if self.wait <= 0.0 && self.kind != Kind::Crate {
            self.wait = rng.range(10, 45) as f32 / 10.0;
            // A pigeon only flies when it has to. Otherwise it walks two steps and picks at something.
            if flies {
                self.left = !self.left;
            } else if let Some(to) = self.somewhere(dungeon, 2, rng) {
                (self.from, self.to) = (self.at, to);
            }
        }
        startled
    }

    fn roll(&mut self, dungeon: &Dungeon, hero: (f32, f32), near: f32, rng: &mut Rng, dt: f32) -> bool {
        let paper = self.kind == Kind::Sheet;
        let mut startled = false;
        if near < if paper { 1.5 } else { 0.9 } && self.push == (0.0, 0.0) {
            let away = ((self.at.0 - hero.0) / near.max(0.1), (self.at.1 - hero.1) / near.max(0.1));
            // Right under your feet there's no "away", so it takes any direction.
            let away = if near < 0.2 { (1.0, 0.2) } else { away };
            let askew = rng.range(-6, 6) as f32 / 10.0;
            let fast = if paper { 3.6 } else { 5.0 };
            self.push = ((away.0 - away.1 * askew) * fast, (away.1 + away.0 * askew) * fast);
            startled = true;
        }
        let speed = (self.push.0.powi(2) + self.push.1.powi(2)).sqrt();
        if speed == 0.0 {
            return startled;
        }
        for (dx, dy) in [(self.push.0 * dt, 0.0), (0.0, self.push.1 * dt)] {
            let next = (self.at.0 + dx, self.at.1 + dy);
            if free(dungeon, tile(next)) {
                self.at = next;
            } else {
                // It bounces off, and loses some speed.
                self.push = if dx != 0.0 { (-self.push.0 * 0.6, self.push.1) } else { (self.push.0, -self.push.1 * 0.6) };
            }
        }
        let slower = (-dt * if paper { 1.6 } else { 1.9 }).exp();
        self.push = if speed < 0.35 { (0.0, 0.0) } else { (self.push.0 * slower, self.push.1 * slower) };
        self.up = if paper && self.push != (0.0, 0.0) { speed / 3.6 * 0.6 } else { 0.0 };
        self.to = self.at;
        startled
    }

    fn stroll(&mut self, dungeon: &Dungeon, speed: f32, rng: &mut Rng, dt: f32) {
        if self.wait > 0.0 {
            self.wait -= dt;
            return;
        }
        let left = far(self.at, self.to);
        if left > speed * dt {
            self.at = (self.at.0 + (self.to.0 - self.at.0) / left * speed * dt, self.at.1 + (self.to.1 - self.at.1) / left * speed * dt);
            return;
        }
        // Here. Straight on if there's room, and now and then a rest or a turn.
        let here = tile(self.to);
        let ahead = (here.0 - tile(self.from).0, here.1 - tile(self.from).1);
        (self.at, self.from) = (self.to, self.to);
        if rng.chance(14) {
            self.wait = rng.range(8, 30) as f32 / 10.0;
        }
        let mut ways = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        rng.shuffle(&mut ways);
        let straight = (ahead != (0, 0) && !rng.chance(16)).then_some(ahead);
        let next = straight.into_iter().chain(ways).map(|(dx, dy)| (here.0 + dx, here.1 + dy)).find(|at| free(dungeon, *at));
        self.to = next.map_or(self.at, middle);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Game;

    fn floors() -> Vec<Game> {
        let count = Game::new(None, Rng::new(1)).unwrap().floors.len();
        (1..=count)
            .map(|number| {
                let mut game = Game::new(None, Rng::new(number as u64 + 5)).unwrap();
                game.enter_floor(number);
                game
            })
            .collect()
    }

    #[test]
    fn every_floor_has_some_and_they_have_pictures() {
        let sprites = crate::pixels::load();
        for game in floors() {
            let (dungeon, wall) = (game.save.dungeon.as_ref().unwrap(), game.floor().scenery.wall);
            let critters = Critters::new(dungeon, wall);
            assert!((4..40).contains(&critters.all.len()), "floor {}: {}", dungeon.floor, critters.all.len());
            for kind in Kind::at_home(wall) {
                for set in ["map", "mini"] {
                    let name = format!("{set}-{}", kind.picture());
                    assert!(sprites.contains_key(&name) && sprites.contains_key(&format!("{name}-step")), "{name} is missing");
                    assert!(kind.gait() != Gait::Flies || sprites.contains_key(&format!("{name}-down")), "{name}-down is missing");
                }
            }
        }
    }

    /// Whatever you do to them, they stay out of the walls and off the stones, and don't change the dungeon.
    #[test]
    fn nobody_ends_up_in_a_wall() {
        for game in floors() {
            let (dungeon, wall) = (game.save.dungeon.as_ref().unwrap(), game.floor().scenery.wall);
            let mut critters = Critters::new(dungeon, wall);
            for i in 0..critters.all.len() {
                let mut startled = 0;
                for step in 0..400 {
                    // You run after it.
                    let at = critters.all[i].at;
                    let hero = (at.0 + 0.7 * (step as f32 * 0.05).cos(), at.1 + 0.7 * (step as f32 * 0.05).sin());
                    startled += critters.tick(dungeon, wall, hero, 0.033).len();
                    for one in &critters.all {
                        assert!(dungeon.tile(tile(one.at)) == Tile::Floor, "floor {}: {:?} is in a wall", dungeon.floor, one.kind);
                        assert!((0.0..2.0).contains(&one.up));
                    }
                }
                assert!(startled < 60, "that's a lot of noise for a {:?}", critters.all[i].kind);
            }
        }
    }

    #[test]
    fn a_mouse_runs_away_and_a_cat_does_not() {
        let games = floors();
        let run = |floor: usize, kind: Kind| {
            let game = &games[floor - 1];
            let (dungeon, wall) = (game.save.dungeon.as_ref().unwrap(), game.floor().scenery.wall);
            let mut critters = Critters::new(dungeon, wall);
            let i = critters.all.iter().position(|c| c.kind == kind).unwrap();
            let start = critters.all[i].at;
            let hero = (start.0 + 1.0, start.1);
            for _ in 0..60 {
                critters.tick(dungeon, wall, hero, 0.033);
            }
            far(critters.all[i].at, hero)
        };
        assert!(run(1, Kind::Mouse) > 2.0);
        assert_eq!(run(7, Kind::Cat), 1.0, "a cat stays where it is");
    }
}
