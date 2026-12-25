//! Wild animals, and the hunters who go after them. Herds graze far from the
//! houses, bolt when one of them is shot, and come back from the edge of the
//! map in the end. They live by a dice of their own, so nothing else in a city
//! depends on where they stand.
use crate::*;
use serde::{Deserialize, Serialize};

/// How far from their lodge hunters go, and how far they shoot.
const RANGE: i32 = 45;
const SHOT: i32 = 4;
/// Of so many shots, one misses.
const MISSES: u64 = 6;
/// Ticks for drawing the bow, and for taking up what it has brought down.
pub const AIMING: u16 = 28;
const TAKING_UP: u16 = 45;
/// A hunt that has lasted this long is given up.
const LONG_ENOUGH: u64 = 80 * TICKS_PER_DAY;
/// Until another animal wanders in for one that was killed.
pub const RETURNS: u64 = 5 * DAYS_PER_MONTH;
const HEADS: usize = 6;
/// Pasture: how far the herd strays from its middle, how far away houses must
/// be, and how far other herds.
const STRAY: i32 = 5;
const SHY: i32 = 9;
const APART: i32 = 16;

simple_enum!(Species { Gazelle = "Gazelle", Deer = "Deer", Boar = "Boar" });

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Mood {
    Grazing,
    /// Running, with this many tiles left, from somebody at a place.
    Bolting(u8, Pos),
    /// Walking to its herd.
    Coming,
    /// Shot, and lying where it fell.
    Fallen,
    /// Not on the map before this tick.
    Gone(u64),
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Head {
    pub tile: Pos,
    pub next: Pos,
    pub prog: u8,
    pub facing: u8,
    pub wait: u16,
    pub mood: Mood,
    pub path: Vec<Pos>,
}
impl Head {
    pub fn is_here(&self) -> bool {
        !matches!(self.mood, Mood::Gone(_))
    }
    fn alive(&self) -> bool {
        self.is_here() && self.mood != Mood::Fallen
    }
    pub fn ticks_per_tile(&self) -> u8 {
        if matches!(self.mood, Mood::Bolting(..)) { 4 } else { 14 }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Herd {
    pub kind: Species,
    pub home: Pos,
    pub heads: Vec<Head>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Wild {
    pub herds: Vec<Herd>,
    /// Whether the herds have been looked for on this map.
    settled: bool,
}

fn dice(a: u64, b: u64, c: u64) -> u64 {
    let mut h = a.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ b.wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ c.rotate_left(32);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^ (h >> 31)
}

impl World {
    fn wild_ground(&self, p: Pos) -> bool {
        self.map.is_open(p) && !self.map.is_road(p)
    }
    /// Places where a herd would feel safe: open, quiet, and reached on foot.
    fn pastures(&self) -> Vec<Pos> {
        let land = self.map.flood(self.map.land_entry, true, |p| self.map.is_open(p));
        let quiet = |p: Pos| self.buildings.iter().all(|(_, b)| dist_to_rect(p, b.at, b.size) >= SHY);
        let room = |p: Pos| {
            let open = area(&self.map, p, 1, 3).filter(|q| self.wild_ground(*q)).count();
            (4..self.map.w - 4).contains(&p.x) && (4..self.map.h - 4).contains(&p.y) && open >= 38
        };
        let tiles = (0..self.map.terrain.len()).map(|i| self.map.at(i));
        tiles.filter(|p| self.wild_ground(*p) && land.dist(&self.map, *p).is_some() && room(*p) && quiet(*p)).collect()
    }
    fn settle_herds(&mut self) {
        self.wild.settled = true;
        let mut places = self.pastures();
        places.sort_by_key(|p| (dice(p.x as u64, p.y as u64, 7), *p));
        let most = (self.map.terrain.len() / 900).clamp(2, 8);
        let mut homes: Vec<Pos> = vec![];
        for p in places {
            if homes.len() < most && homes.iter().all(|h| h.dist(p) >= APART) {
                homes.push(p);
            }
        }
        for home in homes {
            let count = |f: &dyn Fn(usize) -> bool| area(&self.map, home, 1, 5).filter(|p| f(self.map.i(*p))).count();
            let wet = count(&|i| self.map.groundwater[i] || self.map.terrain[i].is_water());
            let kind = match () {
                _ if count(&|i| self.map.tree[i]) >= 12 => Species::Deer,
                _ if wet >= 40 => Species::Boar,
                _ => Species::Gazelle,
            };
            let mut spots: Vec<Pos> = area(&self.map, home, 1, 3).filter(|p| self.wild_ground(*p)).collect();
            spots.sort_by_key(|p| (dice(p.x as u64, p.y as u64, 11), *p));
            let head = |(i, tile): (usize, Pos)| Head {
                tile,
                next: tile,
                prog: 0,
                facing: (dice(i as u64, tile.x as u64, 3) % 8) as u8,
                wait: (i * 37) as u16,
                mood: Mood::Grazing,
                path: vec![],
            };
            let heads = spots.into_iter().take(HEADS).enumerate().map(head).collect();
            self.wild.herds.push(Herd { kind, home, heads });
        }
    }

    /// Every tick: the animals graze, run and wander.
    pub(crate) fn graze(&mut self) {
        if !self.wild.settled {
            self.settle_herds();
        }
        let mut herds = std::mem::take(&mut self.wild.herds);
        for (n, herd) in herds.iter_mut().enumerate() {
            // Where people have built, a herd does not stay.
            if self.tick % (DAYS_PER_MONTH * TICKS_PER_DAY) == 40 * n as u64 {
                self.find_pasture(herd);
            }
            for i in 0..herd.heads.len() {
                let mut h = herd.heads[i].clone();
                self.wander(&mut h, herd.home, (n * 64 + i) as u64);
                herd.heads[i] = h;
            }
        }
        self.wild.herds = herds;
    }
    fn find_pasture(&self, herd: &mut Herd) {
        let open = area(&self.map, herd.home, 1, 3).filter(|p| self.wild_ground(*p)).count();
        let near = self.buildings.iter().any(|(_, b)| dist_to_rect(herd.home, b.at, b.size) < 4);
        if open >= 30 && !near {
            return;
        }
        let Some(home) = self.pastures().into_iter().min_by_key(|p| (p.dist(herd.home), *p)) else { return };
        herd.home = home;
        for h in herd.heads.iter_mut().filter(|h| h.alive()) {
            self.send_home(h, home);
        }
    }
    fn send_home(&self, h: &mut Head, home: Pos) {
        match self.map.route(h.tile, home, true, |p| self.map.is_open(p)) {
            Some(path) => {
                h.path = path;
                h.mood = Mood::Coming;
            }
            None => h.mood = Mood::Gone(self.tick + RETURNS * TICKS_PER_DAY),
        }
    }
    fn wander(&self, h: &mut Head, home: Pos, who: u64) {
        match h.mood {
            Mood::Fallen => return,
            Mood::Gone(until) => {
                if self.tick >= until {
                    self.come_in(h, home, who);
                }
                return;
            }
            _ => {}
        }
        if h.next != h.tile {
            h.prog += 1;
            if h.prog < h.ticks_per_tile() {
                return;
            }
            (h.tile, h.prog) = (h.next, 0);
        }
        if h.wait > 0 {
            h.wait -= 1;
            return;
        }
        let luck = dice(self.tick, who, 1);
        let step = |h: &mut Head, p: Pos| {
            h.next = p;
            let d = (p.x - h.tile.x, p.y - h.tile.y);
            h.facing = DIRS8.iter().position(|e| *e == d).unwrap_or(0) as u8;
        };
        let around: Vec<Pos> = DIRS8.iter().map(|d| h.tile.step(*d)).filter(|p| self.wild_ground(*p)).collect();
        match h.mood {
            Mood::Bolting(0, _) => {
                h.mood = Mood::Grazing;
                h.wait = 60 + (luck % 80) as u16;
            }
            Mood::Bolting(left, from) => {
                let away = |p: &Pos| {
                    let (dx, dy) = ((p.x - from.x) as i32, (p.y - from.y) as i32);
                    (dx * dx + dy * dy + (dice(p.x as u64, p.y as u64, who) % 7) as i32, *p)
                };
                match around.iter().copied().max_by_key(away) {
                    Some(p) => {
                        h.mood = Mood::Bolting(left - 1, from);
                        step(h, p);
                    }
                    None => h.mood = Mood::Bolting(0, from),
                }
            }
            Mood::Coming => match h.path.pop() {
                Some(p) if h.tile.dist(home) > 2 && self.map.is_open(p) => step(h, p),
                _ => {
                    h.path.clear();
                    h.mood = Mood::Grazing;
                }
            },
            _ if around.is_empty() || !self.map.is_open(h.tile) => {
                h.mood = Mood::Gone(self.tick + RETURNS * TICKS_PER_DAY);
            }
            // Far from the others after a fright: it looks for the way back.
            _ if h.tile.dist(home) > 3 * STRAY => self.send_home(h, home),
            _ if luck % 100 < 45 => h.wait = 60 + (luck / 100 % 200) as u16,
            _ => {
                let near: Vec<Pos> =
                    around.into_iter().filter(|p| p.dist(home) <= STRAY.max(h.tile.dist(home) - 1)).collect();
                if near.is_empty() {
                    h.wait = 50;
                } else {
                    step(h, near[(luck / 100) as usize % near.len()]);
                }
            }
        }
    }
    /// A young animal walks in from the edge of the map.
    fn come_in(&self, h: &mut Head, home: Pos, who: u64) {
        let land = self.map.flood(home, true, |p| self.map.is_open(p));
        let (w, height) = (self.map.w, self.map.h);
        let edge = (0..w).flat_map(|x| [pos(x, 0), pos(x, height - 1)]);
        let edge = edge.chain((0..height).flat_map(|y| [pos(0, y), pos(w - 1, y)]));
        let mut ways: Vec<(u16, Pos)> = edge.filter_map(|p| Some((land.dist(&self.map, p)?, p))).collect();
        ways.sort();
        let near = &ways[..ways.len().min(12)];
        let from = if near.is_empty() { home } else { near[dice(self.tick, who, 5) as usize % near.len()].1 };
        *h = Head { tile: from, next: from, prog: 0, facing: 0, wait: 0, mood: Mood::Coming, path: vec![] };
        self.send_home(h, home);
    }

    /// Every animal that can be seen.
    pub fn animals(&self) -> impl Iterator<Item = (Species, &Head)> {
        let all = self.wild.herds.iter().flat_map(|h| h.heads.iter().map(|a| (h.kind, a)));
        all.filter(|(_, a)| a.is_here())
    }

    /// The nearest animal that no other hunter is after.
    fn game_near(&self, from: Pos, within: i32) -> Option<Job> {
        let hunted = |job: &Job| self.walkers.iter().any(|(_, w)| w.job == *job);
        let mut all: Vec<(i32, usize, usize)> = vec![];
        for (n, herd) in self.wild.herds.iter().enumerate() {
            for (i, h) in herd.heads.iter().enumerate().filter(|(_, h)| h.alive()) {
                all.push((h.tile.dist(from), n, i));
            }
        }
        all.sort();
        let near = all.into_iter().take_while(|a| a.0 <= within);
        near.map(|(_, n, i)| Job::Stalk { herd: n as u8, head: i as u8 }).find(|job| !hunted(job))
    }
    /// Whether there is anything to hunt from here.
    pub fn has_game(&self, from: Pos) -> bool {
        self.wild.herds.iter().any(|h| h.home.dist(from) <= RANGE)
    }
    pub(crate) fn go_hunting(&mut self, id: Id, door: Pos) {
        let sent = self.game_near(door, RANGE).and_then(|job| {
            let Job::Stalk { herd, head } = job else { return None };
            let to = self.wild.herds[herd as usize].heads[head as usize].tile;
            self.map.route(door, to, true, |p| self.map.is_open(p) || self.map.is_crossing(p))?;
            Some(self.spawn(WalkerKind::Hunter, Some(id), door, job))
        });
        let b = self.buildings.get_mut(id).expect("it sent for this");
        match sent {
            Some(w) => b.roamer = Some(w),
            None => b.rest = 4 * TICKS_PER_DAY as u16,
        }
    }

    /// What a hunter does on a tile. `None` leaves them to go on along their path.
    pub(crate) fn act_hunter(&mut self, defs: &Defs, w: &mut Walker) -> Option<bool> {
        let Job::Stalk { herd, head } = w.job else { return None };
        let (n, i) = (herd as usize, head as usize);
        let animal = self.wild.herds.get(n).and_then(|h| h.heads.get(i));
        // `served` counts how far the hunt has come: aiming, shot, taken up.
        let lost = animal.is_none_or(|h| if w.served < 2 { !h.alive() } else { h.mood != Mood::Fallen });
        if lost || self.tick > w.born + LONG_ENOUGH {
            w.served = 0;
            return Some(match self.game_near(w.tile, RANGE / 2).filter(|_| self.tick <= w.born + LONG_ENOUGH) {
                Some(job) => self.go(w, job) || self.go(w, Job::BringHome),
                None => self.go(w, Job::BringHome),
            });
        }
        let animal = animal.expect("asked above");
        let (there, runs) = (animal.tile, matches!(animal.mood, Mood::Bolting(..)));
        let near = there.dist(w.tile);
        match w.served {
            0 if near <= SHOT && !runs => {
                self.look_at(w, there);
                (w.aim, w.wait, w.served) = (Some(there), AIMING, 1);
                w.path.clear();
                // It has heard something, and stands still for a moment.
                self.wild.herds[n].heads[i].wait = AIMING + 20;
                Some(true)
            }
            1 => {
                let hit = near <= SHOT + 2 && !dice(self.tick, w.name as u64, 9).is_multiple_of(MISSES);
                for (k, h) in self.wild.herds[n].heads.iter_mut().enumerate().filter(|(_, h)| h.alive()) {
                    if k == i && hit {
                        (h.mood, h.next, h.prog) = (Mood::Fallen, h.tile, 0);
                    } else if h.tile.dist(there) <= 9 {
                        let run = 5 + (dice(self.tick, k as u64, 2) % 5) as u8;
                        (h.mood, h.wait, h.prog) =
                            (Mood::Bolting(run, w.tile), (k % 4) as u16, h.prog * 4 / h.ticks_per_tile());
                        h.path.clear();
                    }
                }
                w.served = if hit { 2 } else { 0 };
                Some(true)
            }
            2 if near <= 1 => {
                self.look_at(w, there);
                (w.wait, w.served) = (TAKING_UP, 3);
                Some(true)
            }
            3 => {
                self.wild.herds[n].heads[i].mood = Mood::Gone(self.tick + RETURNS * TICKS_PER_DAY);
                w.served = 0;
                if let Some(b) = w.home.and_then(|h| self.buildings.get_mut(h))
                    && let Kind::Producer { output: (g, _), .. } = defs.b(b.def).kind
                {
                    let unit = walkers::work_per_unit(defs.b(b.def));
                    let units = (b.progress / unit).min(LOAD);
                    b.progress -= units * unit;
                    w.cargo = Some((g, units));
                    self.city.made[g.i()] += units;
                }
                Some(self.go(w, Job::BringHome))
            }
            // Keep to the way while it still leads to the animal.
            _ if w.path.first().is_some_and(|p| p.dist(there) <= 2) => None,
            _ => {
                let job = w.job.clone();
                if self.go(w, job) { None } else { Some(self.go(w, Job::BringHome)) }
            }
        }
    }
    fn look_at(&self, w: &mut Walker, to: Pos) {
        let d = ((to.x - w.tile.x).signum(), (to.y - w.tile.y).signum());
        if let Some(f) = DIRS8.iter().position(|e| *e == d) {
            w.facing = f as u8;
        }
    }
}
