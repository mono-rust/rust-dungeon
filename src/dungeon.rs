//! The map: rooms, tunnels, what stands where, and what you can see.
//!
//! The building plan is a grid of 5 by 3 cells with at most one room in each. A path through some
//! of the cells becomes the main road, one room per lesson and the boss at the end. Whoever
//! guards a lesson stands in the doorway to the next room, so the order is always kept, although
//! no two dungeons look the same. The cells next to the road get the extra rooms.

use crate::content::{Floor, Role};
use crate::rng::Rng;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

const COLUMNS: usize = 5;
const ROWS: usize = 3;
const CELL_W: i32 = 16;
const CELL_H: i32 = 10;
pub const WIDTH: i32 = COLUMNS as i32 * CELL_W;
pub const HEIGHT: i32 = ROWS as i32 * CELL_H;
/// How far the lantern reaches.
pub const LIGHT: i32 = 8;

pub type Pos = (i32, i32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tile {
    Rock,
    Wall,
    Floor,
    Pillar,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum What {
    /// A glowing stone with a lesson.
    Stone(String),
    /// A monster you beat with code. It stands in a doorway or on a treasure.
    Fight(String),
    /// A monster with a problem of its own. It wanders about, but it never comes after you.
    Stray(String),
    /// The boss, with all its stages.
    Boss,
    /// A small monster that walks around. The text is its kind.
    Mob(String),
    /// A fire to rest at.
    Camp,
    /// Where you make your own blade.
    Forge,
    /// A line somebody left on the floor. The number picks which.
    Scribble(usize),
    /// A page from an old diary.
    Page(usize),
    /// A hole in the floor of the first room: straight to the boss, for those who know it all.
    Hole,
    /// The way down. Appears when the boss is beaten.
    Stairs,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Thing {
    pub what: What,
    pub at: Pos,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Room {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

impl Room {
    fn center(&self) -> Pos {
        (self.x + self.w / 2, self.y + self.h / 2)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dungeon {
    pub floor: usize,
    tiles: Vec<Tile>,
    seen: Vec<bool>,
    pub things: Vec<Thing>,
    pub hero: Pos,
    pub start: Pos,
    /// You've slept at this floor's fire. After that it wants a shard.
    pub rested: bool,
}

fn index((x, y): Pos) -> usize {
    (y * WIDTH + x) as usize
}

fn inside((x, y): Pos) -> bool {
    (0..WIDTH).contains(&x) && (0..HEIGHT).contains(&y)
}

type Cell = (usize, usize);

fn neighbours((c, r): Cell) -> Vec<Cell> {
    let mut out = Vec::new();
    if c > 0 {
        out.push((c - 1, r));
    }
    if c + 1 < COLUMNS {
        out.push((c + 1, r));
    }
    if r > 0 {
        out.push((c, r - 1));
    }
    if r + 1 < ROWS {
        out.push((c, r + 1));
    }
    out
}

/// Walks through the grid without visiting a cell twice.
fn find_road(length: usize, road: &mut Vec<Cell>, rng: &mut Rng) -> bool {
    if road.len() == length {
        return true;
    }
    let mut next = neighbours(*road.last().expect("the road has a start"));
    rng.shuffle(&mut next);
    for cell in next {
        if !road.contains(&cell) {
            road.push(cell);
            if find_road(length, road, rng) {
                return true;
            }
            road.pop();
        }
    }
    false
}

/// An extra room: what is in it, and the first room of the road it may be joined to.
struct Extra {
    what: What,
    from: usize,
}

impl Dungeon {
    pub fn new(floor: &Floor, mobs: &[&str], rng: &mut Rng) -> Self {
        let lessons: Vec<&str> = floor.lessons.iter().map(|l| l.id.as_str()).collect();
        let place = |id: &str| lessons.iter().position(|l| *l == id).unwrap_or(0);
        let mut extras: Vec<Extra> = floor
            .fights
            .iter()
            .filter(|f| matches!(f.role, Role::Elite | Role::Golem))
            .map(|f| Extra { what: What::Fight(f.id.clone()), from: place(&f.after) })
            .collect();
        extras.push(Extra { what: What::Camp, from: lessons.len() / 2 });
        // The forge needs functions, so on the first floor it comes after that lesson.
        extras.push(Extra { what: What::Forge, from: place("fn") + (floor.number == 1) as usize });
        // The rooms that open last are the hardest to place, so they go first.
        extras.sort_by_key(|e| std::cmp::Reverse(e.from));
        loop {
            if let Some(d) = Self::try_build(floor, &lessons, &extras, mobs, rng) {
                return d;
            }
        }
    }

    fn try_build(floor: &Floor, lessons: &[&str], extras: &[Extra], mobs: &[&str], rng: &mut Rng) -> Option<Self> {
        // 1. The road: one cell per lesson, and one for the boss.
        let mut road = vec![(rng.below(COLUMNS), rng.below(ROWS))];
        if !find_road(lessons.len() + 1, &mut road, rng) {
            return None;
        }
        // 2. Extra rooms, each next to a room of the road that opens late enough.
        let mut used = road.clone();
        let mut side: Vec<(usize, Cell, What)> = Vec::new();
        for extra in extras {
            let mut spots: Vec<(usize, Cell)> = (extra.from..lessons.len())
                .flat_map(|i| neighbours(road[i]).into_iter().map(move |c| (i, c)))
                .filter(|(_, c)| !used.contains(c))
                .collect();
            rng.shuffle(&mut spots);
            let (from, cell) = spots.pop()?;
            used.push(cell);
            side.push((from, cell, extra.what.clone()));
        }

        let mut d = Self {
            floor: floor.number,
            tiles: vec![Tile::Rock; (WIDTH * HEIGHT) as usize],
            seen: vec![false; (WIDTH * HEIGHT) as usize],
            things: Vec::new(),
            hero: (0, 0),
            start: (0, 0),
            rested: false,
        };

        // 3. Dig the rooms.
        let mut dig = |cell: Cell, rng: &mut Rng| {
            let (w, h) = (rng.range(4, 6) * 2 + 1, rng.range(2, 3) * 2 + 1);
            // Column 0 of a cell is for tunnels and column 1 for the room's own wall.
            let x = cell.0 as i32 * CELL_W + rng.range(2, CELL_W - 1 - w);
            let y = cell.1 as i32 * CELL_H + rng.range(2, CELL_H - 1 - h);
            let room = Room { x, y, w, h };
            for y in room.y..room.y + room.h {
                for x in room.x..room.x + room.w {
                    d.tiles[index((x, y))] = Tile::Floor;
                }
            }
            if room.w >= 11 && room.h >= 5 && rng.chance(45) {
                for (x, y) in [(2, 1), (room.w - 3, 1), (2, room.h - 2), (room.w - 3, room.h - 2)] {
                    d.tiles[index((room.x + x, room.y + y))] = Tile::Pillar;
                }
            }
            room
        };
        let main_rooms: Vec<Room> = road.iter().map(|c| dig(*c, rng)).collect();
        let side_rooms: Vec<Room> = side.iter().map(|(_, c, _)| dig(*c, rng)).collect();

        // 4. Tunnels. Each one gives back its doorway in the wall of the first room.
        let doors: Vec<Pos> = main_rooms.windows(2).map(|pair| d.tunnel(pair[0], pair[1])).collect();
        for ((from, _, _), room) in side.iter().zip(&side_rooms) {
            d.tunnel(main_rooms[*from], *room);
        }
        d.raise_walls();

        // 5. Put everything in its place.
        for (i, lesson) in lessons.iter().enumerate() {
            let (cx, cy) = main_rooms[i].center();
            d.things.push(Thing { what: What::Stone(lesson.to_string()), at: (cx, cy) });
            if let Some(guard) = floor.guard_of(lesson) {
                d.things.push(Thing { what: What::Fight(guard.id.clone()), at: doors[i] });
            }
        }
        d.things.push(Thing { what: What::Boss, at: main_rooms[lessons.len()].center() });
        for ((_, _, what), room) in side.iter().zip(&side_rooms) {
            d.things.push(Thing { what: what.clone(), at: room.center() });
        }
        d.hero = d.free_spot(main_rooms[0], rng)?;
        d.start = d.hero;
        // The diary: one page in the first room, so that you know there are more.
        for page in 0..floor.pages.len() {
            let rooms = if page == 0 { vec![main_rooms[0]] } else { [&side_rooms[..], &main_rooms[1..lessons.len()]].concat() };
            let at = d.free_spot(*rng.pick(&rooms), rng)?;
            d.things.push(Thing { what: What::Page(page), at });
        }
        let hole = d.free_spot(main_rooms[0], rng)?;
        d.things.push(Thing { what: What::Hole, at: hole });
        // Strays live behind the lesson they need, in the road or next to it.
        for stray in floor.with_role(Role::Stray) {
            let after = lessons.iter().position(|l| *l == stray.after).unwrap_or(0);
            let homes: Vec<Room> = main_rooms[after + 1..lessons.len()]
                .iter()
                .chain(side.iter().zip(&side_rooms).filter(|((from, _, _), _)| *from > after).map(|(_, room)| room))
                .copied()
                .collect();
            // The last lesson has no room behind it but the boss's.
            let home = if homes.is_empty() { main_rooms[lessons.len()] } else { *rng.pick(&homes) };
            let at = d.free_spot(home, rng)?;
            d.things.push(Thing { what: What::Stray(stray.id.clone()), at });
        }
        // Small monsters live anywhere but in the first room and with the boss.
        if !mobs.is_empty() {
            for i in 0..4 {
                let homes = main_rooms[1..lessons.len()].iter().chain(&side_rooms).collect::<Vec<_>>();
                let at = d.free_spot(*homes[(i * 2 + rng.below(2)) % homes.len()], rng)?;
                d.things.push(Thing { what: What::Mob(rng.pick(mobs).to_string()), at });
            }
        }
        for i in 0..3 {
            let rooms = [&main_rooms[..lessons.len()], &side_rooms[..]].concat();
            let at = d.free_spot(*rng.pick(&rooms), rng)?;
            d.things.push(Thing { what: What::Scribble(rng.below(1000) * 3 + i), at });
        }
        d.look();
        Some(d)
    }

    /// Whether a floor from a file can be walked on. Somebody may have written in it, or half of it is missing.
    pub fn is_sound(&self) -> bool {
        let size = (WIDTH * HEIGHT) as usize;
        self.tiles.len() == size
            && self.seen.len() == size
            && [self.hero, self.start].iter().all(|&at| inside(at) && self.tile(at) != Tile::Rock)
            && self.things.iter().all(|t| inside(t.at))
    }

    /// Puts every stray that is neither here nor beaten next to the stone of its lesson.
    /// One that this version of the game doesn't know any more goes away.
    pub fn bring_strays(&mut self, floor: &Floor, beaten: impl Fn(&str) -> bool, rng: &mut Rng) {
        self.things.retain(|t| !matches!(&t.what, What::Stray(id) if floor.fight(id).is_none()));
        for stray in floor.with_role(Role::Stray) {
            let what = What::Stray(stray.id.clone());
            if beaten(&stray.id) || self.find(&what).is_some() {
                continue;
            }
            let Some(stone) = self.find(&What::Stone(stray.after.clone())).map(|t| t.at) else { continue };
            let free: Vec<Pos> = (-3..=3)
                .flat_map(|dx| (-2..=2).map(move |dy| (stone.0 + dx, stone.1 + dy)))
                .filter(|&at| self.tile(at) == Tile::Floor && at != self.hero && self.thing_at(at).is_none())
                .collect();
            if !free.is_empty() {
                let at = *rng.pick(&free);
                self.things.push(Thing { what, at });
            }
        }
    }

    /// A floor tile in the room with nothing on it and nothing right next to it. The middle row
    /// and column stay free, because that's where the tunnels come in.
    fn free_spot(&self, room: Room, rng: &mut Rng) -> Option<Pos> {
        let (cx, cy) = room.center();
        (0..60)
            .map(|_| (room.x + rng.below(room.w as usize) as i32, room.y + rng.below(room.h as usize) as i32))
            .find(|&(x, y)| {
                self.tile((x, y)) == Tile::Floor
                    && x != cx
                    && y != cy
                    && (x, y) != self.hero
                    && self.things.iter().all(|t| (t.at.0 - x).abs() > 1 || (t.at.1 - y).abs() > 1)
            })
    }

    /// Digs from the middle of one room to the middle of a neighbour: straight out, a bend on the
    /// border between the two cells, straight in.
    fn tunnel(&mut self, a: Room, b: Room) -> Pos {
        let ((ax, ay), (bx, by)) = (a.center(), b.center());
        let sideways = (ax / CELL_W) != (bx / CELL_W);
        let mut path = Vec::new();
        if sideways {
            let bend = ax.max(bx) / CELL_W * CELL_W;
            path.extend(steps(ax, bend).map(|x| (x, ay)));
            path.extend(steps(ay, by).map(|y| (bend, y)));
            path.extend(steps(bend, bx).map(|x| (x, by)));
        } else {
            let bend = ay.max(by) / CELL_H * CELL_H;
            path.extend(steps(ay, bend).map(|y| (ax, y)));
            path.extend(steps(ax, bx).map(|x| (x, bend)));
            path.extend(steps(bend, by).map(|y| (bx, y)));
        }
        let in_room = |(x, y): Pos| x >= a.x && x < a.x + a.w && y >= a.y && y < a.y + a.h;
        let door = path.iter().copied().find(|p| !in_room(*p)).unwrap_or((ax, ay));
        for p in path {
            self.tiles[index(p)] = Tile::Floor;
        }
        door
    }

    fn raise_walls(&mut self) {
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let near_floor = (-1..=1).any(|dy| {
                    (-1..=1).any(|dx| matches!(self.tile((x + dx, y + dy)), Tile::Floor | Tile::Pillar))
                });
                if self.tile((x, y)) == Tile::Rock && near_floor {
                    self.tiles[index((x, y))] = Tile::Wall;
                }
            }
        }
    }

    pub fn tile(&self, at: Pos) -> Tile {
        if inside(at) { self.tiles[index(at)] } else { Tile::Rock }
    }

    pub fn seen(&self, at: Pos) -> bool {
        inside(at) && self.seen[index(at)]
    }

    pub fn thing_at(&self, at: Pos) -> Option<usize> {
        self.things.iter().position(|t| t.at == at)
    }

    pub fn find(&self, what: &What) -> Option<&Thing> {
        self.things.iter().find(|t| t.what == *what)
    }

    pub fn remove(&mut self, what: &What) {
        if let Some(i) = self.things.iter().position(|t| t.what == *what) {
            self.things.remove(i);
        }
    }

    /// Can you see from one place to the other, with no wall between them?
    pub fn sees(&self, from: Pos, to: Pos) -> bool {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let steps = dx.abs().max(dy.abs());
        (1..steps).all(|i| {
            let part = i as f32 / steps as f32;
            let at = (from.0 + (dx as f32 * part).round() as i32, from.1 + (dy as f32 * part).round() as i32);
            self.tile(at) == Tile::Floor
        })
    }

    pub fn lit(&self, at: Pos) -> bool {
        if distance(self.hero, at) > LIGHT as f32 {
            return false;
        }
        if self.tile(at) == Tile::Floor {
            return self.sees(self.hero, at);
        }
        // A wall is lit when the light falls on any floor next to it. Without this, corners
        // would stay dark although you're standing right in front of them.
        self.sees(self.hero, at)
            || (-1..=1).any(|dy| {
                (-1..=1).any(|dx| {
                    let next = (at.0 + dx, at.1 + dy);
                    self.tile(next) == Tile::Floor && self.sees(self.hero, next)
                })
            })
    }

    /// Remembers everything the lantern shows from here.
    pub fn look(&mut self) {
        for y in self.hero.1 - LIGHT..=self.hero.1 + LIGHT {
            for x in self.hero.0 - LIGHT..=self.hero.0 + LIGHT {
                if inside((x, y)) && self.lit((x, y)) {
                    self.seen[index((x, y))] = true;
                }
            }
        }
    }

    /// Small monsters take a step. Gives back the kind of one that walked into you.
    pub fn move_mobs(&mut self, rng: &mut Rng) -> Option<usize> {
        for i in 0..self.things.len() {
            let is_mob = matches!(self.things[i].what, What::Mob(_));
            if !is_mob && !matches!(self.things[i].what, What::Stray(_)) {
                continue;
            }
            let at = self.things[i].at;
            let hunting = is_mob && distance(at, self.hero) <= 6.0 && self.sees(at, self.hero);
            let to = if hunting && rng.chance(60) {
                let (dx, dy) = (self.hero.0 - at.0, self.hero.1 - at.1);
                if dx.abs() > dy.abs() { (at.0 + dx.signum(), at.1) } else { (at.0, at.1 + dy.signum()) }
            } else if rng.chance(25) {
                let (dx, dy) = *rng.pick(&[(1, 0), (-1, 0), (0, 1), (0, -1)]);
                (at.0 + dx, at.1 + dy)
            } else {
                continue;
            };
            if to == self.hero {
                if is_mob {
                    return Some(i);
                }
                continue;
            }
            if self.tile(to) == Tile::Floor && self.thing_at(to).is_none() {
                self.things[i].at = to;
            }
        }
        None
    }

    /// The shortest way from the hero to a place, without walking through anything.
    /// The place itself may be taken. `known` keeps to what you've already seen.
    pub fn way_to(&self, goal: Pos, known: bool) -> Option<Vec<Pos>> {
        let mut came_from: Vec<Option<Pos>> = vec![None; self.tiles.len()];
        let mut queue = VecDeque::from([self.hero]);
        while let Some(at) = queue.pop_front() {
            if at == goal {
                let mut way = vec![goal];
                while let Some(before) = came_from[index(*way.last().expect("not empty"))] {
                    if before == self.hero {
                        break;
                    }
                    way.push(before);
                }
                way.reverse();
                return Some(way);
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let to = (at.0 + dx, at.1 + dy);
                let open = to == goal || (self.tile(to) == Tile::Floor && self.thing_at(to).is_none());
                if inside(to) && open && to != self.hero && came_from[index(to)].is_none() && (!known || self.seen(to)) {
                    came_from[index(to)] = Some(at);
                    queue.push_back(to);
                }
            }
        }
        None
    }
}

fn steps(from: i32, to: i32) -> Box<dyn Iterator<Item = i32>> {
    if from <= to { Box::new(from..=to) } else { Box::new((to..=from).rev()) }
}

pub fn distance(a: Pos, b: Pos) -> f32 {
    (((a.0 - b.0).pow(2) + (a.1 - b.1).pow(2)) as f32).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content;

    #[test]
    fn strays_come_to_older_floors_once() {
        for floor in &content::load().unwrap() {
            let mut rng = Rng::new(5);
            let mut d = Dungeon::new(floor, &["rat"], &mut rng);
            let strays = |d: &Dungeon| d.things.iter().filter(|t| matches!(t.what, What::Stray(_))).count();
            let all = floor.with_role(Role::Stray).count();
            assert_eq!(strays(&d), all);
            d.things.retain(|t| !matches!(t.what, What::Stray(_)));
            d.bring_strays(floor, |id| id == "nope", &mut rng);
            assert_eq!(strays(&d), all - usize::from(floor.number == 1), "all but the beaten one");
            d.bring_strays(floor, |id| id == "nope", &mut rng);
            assert_eq!(strays(&d), all - usize::from(floor.number == 1), "and nobody twice");
            d.things.push(Thing { what: What::Stray("nobody".into()), at: d.hero });
            d.bring_strays(floor, |id| id == "nope", &mut rng);
            assert!(d.find(&What::Stray("nobody".into())).is_none(), "whoever left the game leaves the floor");
        }
    }

    fn build(seed: u64) -> (Floor, Dungeon) {
        let floor = content::load().unwrap().remove(0);
        let d = Dungeon::new(&floor, &["rat"], &mut Rng::new(seed));
        (floor, d)
    }

    #[test]
    fn every_dungeon_can_be_finished_in_order() {
        for seed in 0..60 {
            let (floor, mut d) = build(seed);
            d.things.retain(|t| !matches!(t.what, What::Mob(_) | What::Scribble(_) | What::Stray(_)));
            for (i, lesson) in floor.lessons.iter().enumerate() {
                let stone = d.find(&What::Stone(lesson.id.clone())).unwrap().at;
                assert!(d.way_to(stone, false).is_some(), "seed {seed}: no way to {}", lesson.id);
                if let Some(next) = floor.lessons.get(i + 1) {
                    let next = d.find(&What::Stone(next.id.clone())).unwrap().at;
                    assert!(d.way_to(next, false).is_none(), "seed {seed}: {} can be skipped", lesson.id);
                }
                for elite in floor.fights.iter().filter(|f| matches!(f.role, Role::Elite | Role::Golem)) {
                    let known = floor.lessons[..=i].iter().any(|l| l.id == elite.after);
                    let at = d.find(&What::Fight(elite.id.clone())).unwrap().at;
                    assert!(known || d.way_to(at, false).is_none(), "seed {seed}: {} comes too early", elite.id);
                }
                let guard = What::Fight(floor.guard_of(&lesson.id).unwrap().id.clone());
                assert!(d.way_to(d.find(&guard).unwrap().at, false).is_some());
                d.remove(&guard);
            }
            for t in &d.things {
                assert!(d.way_to(t.at, false).is_some(), "seed {seed}: {:?} is out of reach", t.what);
            }
        }
    }

    #[test]
    fn you_only_see_what_is_lit() {
        let (_, d) = build(5);
        assert!(d.seen(d.hero));
        let boss = d.find(&What::Boss).unwrap().at;
        assert!(!d.seen(boss));
    }

    #[test]
    fn a_dungeon_survives_being_saved() {
        let (_, d) = build(5);
        let text = serde_json::to_string(&d).unwrap();
        let back: Dungeon = serde_json::from_str(&text).unwrap();
        assert_eq!(back.things, d.things);
        assert!(text.len() < 120_000, "{}", text.len());
    }
}
