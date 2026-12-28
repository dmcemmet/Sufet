//! The tile map and path searches.
// words: none
use crate::types::*;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Terrain {
    Deep,
    Shallow,
    Sand,
    Grass,
    Fertile,
    Rock,
}
impl Terrain {
    pub fn is_water(self) -> bool {
        matches!(self, Terrain::Deep | Terrain::Shallow)
    }
}

/// A way in that a map does not have.
pub const NOWHERE: Pos = pos(-1, -1);

/// Everything that a tile of an untouched map can be, each with a letter of its
/// own in the text form (docs/HARNESS.md).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ground {
    Deep,
    Shallow,
    Shoal,
    Sand,
    Grass,
    /// Grass over sweet water.
    Damp,
    Fertile,
    Trees,
    Clay,
    Rock,
    Copper,
    Iron,
    Silver,
    Road,
    /// Where settlers and caravans come in.
    LandEntry,
    /// Where ships come in.
    SeaEntry,
    /// A road on piles, over shallow water.
    Bridge,
}
impl Ground {
    pub const ALL: [Ground; 17] = [
        Ground::Deep,
        Ground::Shallow,
        Ground::Shoal,
        Ground::Sand,
        Ground::Grass,
        Ground::Damp,
        Ground::Fertile,
        Ground::Trees,
        Ground::Clay,
        Ground::Rock,
        Ground::Copper,
        Ground::Iron,
        Ground::Silver,
        Ground::Road,
        Ground::LandEntry,
        Ground::SeaEntry,
        Ground::Bridge,
    ];
    pub fn letter(self) -> char {
        b"~-*.,:;Tk^cis=ESH"[self as usize] as char
    }
    pub fn from_letter(c: char) -> Option<Ground> {
        Ground::ALL.into_iter().find(|g| g.letter() == c)
    }
    pub fn is_water(self) -> bool {
        matches!(self, Ground::Deep | Ground::Shallow | Ground::Shoal | Ground::SeaEntry | Ground::Bridge)
    }
    /// One tile only, and not a brush of any width.
    pub fn is_entry(self) -> bool {
        matches!(self, Ground::LandEntry | Ground::SeaEntry)
    }
}

/// Whether a ferry crosses a tile. Travellers row themselves over when no
/// ferryman is there; carts must wait for one.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Lane {
    #[default]
    None,
    Idle,
    Working,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TileMap {
    pub w: i16,
    pub h: i16,
    pub terrain: Vec<Terrain>,
    pub tree: Vec<bool>,
    /// Ore in the rock: copper, iron or silver. On open land: clay.
    pub ore: Vec<Option<Good>>,
    /// Whether there is clay anywhere. A cache.
    #[serde(skip)]
    pub has_clay: bool,
    pub groundwater: Vec<bool>,
    pub rubble: Vec<bool>,
    /// A road on water is a bridge.
    pub road: Vec<bool>,
    /// Gateposts: roamers do not pass. Only meaningful on a road.
    pub gate: Vec<bool>,
    /// Road lined with trees and statues.
    pub avenue: Vec<bool>,
    /// Crossings between two ferry landings. A cache.
    #[serde(skip)]
    pub lane: Vec<Lane>,
    pub building: Vec<Option<Id>>,
    pub shoals: Vec<Pos>,
    pub land_entry: Pos,
    pub sea_entry: Pos,
}

impl TileMap {
    /// Read the text map format described in docs/HARNESS.md.
    pub fn parse(text: &str) -> Result<TileMap, String> {
        let rows: Vec<&str> = text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).collect();
        let h = rows.len();
        let w = rows.first().ok_or("empty map")?.chars().count();
        let n = w * h;
        let mut m = TileMap {
            w: w as i16,
            h: h as i16,
            terrain: vec![Terrain::Grass; n],
            tree: vec![false; n],
            ore: vec![None; n],
            has_clay: false,
            groundwater: vec![false; n],
            rubble: vec![false; n],
            road: vec![false; n],
            gate: vec![false; n],
            avenue: vec![false; n],
            lane: vec![Lane::None; n],
            building: vec![None; n],
            shoals: vec![],
            land_entry: NOWHERE,
            sea_entry: NOWHERE,
        };
        for (y, row) in rows.iter().enumerate() {
            if row.chars().count() != w {
                return Err(format!("row {y} has a different width"));
            }
            for (x, c) in row.chars().enumerate() {
                let ground = Ground::from_letter(c).ok_or(format!("unknown map letter '{c}' at {x},{y}"))?;
                m.put(pos(x as i16, y as i16), ground);
            }
        }
        Ok(m)
    }
    /// The same map as text again.
    pub fn text(&self) -> String {
        let row = |y: i16| (0..self.w).map(|x| self.ground(pos(x, y)).letter()).chain(['\n']).collect::<String>();
        (0..self.h).map(row).collect()
    }
    /// What a tile is made of.
    pub fn ground(&self, p: Pos) -> Ground {
        let i = self.i(p);
        match self.terrain[i] {
            Terrain::Deep | Terrain::Shallow if self.road[i] => Ground::Bridge,
            Terrain::Deep if p == self.sea_entry => Ground::SeaEntry,
            Terrain::Deep => Ground::Deep,
            Terrain::Shallow if self.shoals.contains(&p) => Ground::Shoal,
            Terrain::Shallow => Ground::Shallow,
            Terrain::Sand => Ground::Sand,
            Terrain::Rock => match self.ore[i] {
                Some(Good::Copper) => Ground::Copper,
                Some(Good::IronOre) => Ground::Iron,
                Some(_) => Ground::Silver,
                None => Ground::Rock,
            },
            _ if self.road[i] && p == self.land_entry => Ground::LandEntry,
            _ if self.road[i] => Ground::Road,
            _ if self.tree[i] => Ground::Trees,
            _ if self.is_clay(i) => Ground::Clay,
            Terrain::Fertile => Ground::Fertile,
            Terrain::Grass if self.groundwater[i] => Ground::Damp,
            Terrain::Grass => Ground::Grass,
        }
    }
    /// Make a tile of something else. A way in moves here from where it was, and
    /// leaves open sea or a road behind.
    pub fn put(&mut self, p: Pos, g: Ground) {
        let i = self.i(p);
        self.terrain[i] = match g {
            Ground::Deep | Ground::SeaEntry => Terrain::Deep,
            Ground::Shallow | Ground::Shoal | Ground::Bridge => Terrain::Shallow,
            Ground::Sand => Terrain::Sand,
            Ground::Fertile => Terrain::Fertile,
            Ground::Rock | Ground::Copper | Ground::Iron | Ground::Silver => Terrain::Rock,
            _ => Terrain::Grass,
        };
        self.ore[i] = match g {
            Ground::Clay => Some(Good::Clay),
            Ground::Copper => Some(Good::Copper),
            Ground::Iron => Some(Good::IronOre),
            Ground::Silver => Some(Good::SilverOre),
            _ => None,
        };
        self.has_clay |= g == Ground::Clay;
        self.groundwater[i] = g == Ground::Damp;
        self.tree[i] = g == Ground::Trees;
        self.road[i] = matches!(g, Ground::Road | Ground::LandEntry | Ground::Bridge);
        // In the order of the text, whatever is painted first.
        let place = self.shoals.binary_search_by_key(&(p.y, p.x), |s| (s.y, s.x));
        match (place, g == Ground::Shoal) {
            (Err(at), true) => self.shoals.insert(at, p),
            (Ok(at), false) => {
                self.shoals.remove(at);
            }
            _ => {}
        }
        for (entry, is) in [(&mut self.land_entry, Ground::LandEntry), (&mut self.sea_entry, Ground::SeaEntry)] {
            if g == is {
                *entry = p;
            } else if *entry == p {
                *entry = NOWHERE;
            }
        }
    }
    pub fn inside(&self, p: Pos) -> bool {
        p.x >= 0 && p.y >= 0 && p.x < self.w && p.y < self.h
    }
    pub fn i(&self, p: Pos) -> usize {
        p.y as usize * self.w as usize + p.x as usize
    }
    pub fn at(&self, i: usize) -> Pos {
        pos((i % self.w as usize) as i16, (i / self.w as usize) as i16)
    }
    pub fn is_road(&self, p: Pos) -> bool {
        self.inside(p) && self.road[self.i(p)]
    }
    pub fn is_bridge(&self, p: Pos) -> bool {
        self.is_road(p) && self.is_water(p)
    }
    fn lane(&self, p: Pos) -> Lane {
        if self.inside(p) { self.lane.get(self.i(p)).copied().unwrap_or_default() } else { Lane::None }
    }
    /// A road, or a ferry with its men aboard: a way for carts.
    pub fn is_way(&self, p: Pos) -> bool {
        self.is_road(p) || self.lane(p) == Lane::Working
    }
    /// Whether a ferry could carry somebody over this tile.
    pub fn is_crossing(&self, p: Pos) -> bool {
        self.lane(p) != Lane::None
    }
    pub fn is_clay(&self, i: usize) -> bool {
        self.ore[i] == Some(Good::Clay)
    }
    pub fn is_water(&self, p: Pos) -> bool {
        self.inside(p) && self.terrain[self.i(p)].is_water()
    }
    pub fn building_at(&self, p: Pos) -> Option<Id> {
        if self.inside(p) { self.building[self.i(p)] } else { None }
    }
    /// Open ground, or a bridge, that a traveller may cross.
    pub fn is_open(&self, p: Pos) -> bool {
        self.inside(p) && {
            let i = self.i(p);
            self.building[i].is_none()
                && self.terrain[i] != Terrain::Rock
                && (self.road[i] || !self.terrain[i].is_water())
        }
    }
    /// Open ground, and no gate in the way.
    pub fn is_undefended(&self, p: Pos) -> bool {
        self.is_open(p) && !self.gate[self.i(p)]
    }
    /// Water that a vessel may cross. No mast goes under a bridge.
    pub fn is_sailable(&self, p: Pos) -> bool {
        self.is_water(p) && !self.is_road(p) && self.building[self.i(p)].is_none()
    }
    /// Water that leads to the open sea, whatever is built on it now. Bridges bar it.
    pub fn sea(&self) -> Flood {
        self.flood(self.sea_entry, true, |p| self.is_water(p) && !self.is_road(p))
    }
    /// Whether ships can come up to a plot.
    pub fn by_the_sea(&self, at: Pos, size: i16) -> bool {
        let sea = self.sea();
        crate::ring(at, size, 1).into_iter().any(|p| sea.dist(self, p).is_some())
    }
    /// Breadth-first distances from `start`. Neighbour order is fixed, so paths are too.
    pub fn flood(&self, start: Pos, diagonal: bool, pass: impl Fn(Pos) -> bool) -> Flood {
        self.flood_until(start, diagonal, pass, |_, _| false)
    }
    /// The way to one goal, last step first. The same way that `flood` finds, but
    /// it stops as soon as it is there.
    pub fn route(&self, start: Pos, goal: Pos, diagonal: bool, pass: impl Fn(Pos) -> bool) -> Option<Vec<Pos>> {
        self.flood_until(start, diagonal, pass, |p, _| p == goal).path(self, goal)
    }
    /// A flood that goes no farther than the first tile that is `enough`, given
    /// with its distance. All tiles as near as that one are still found, so the
    /// nearest of several can be told by any rule.
    pub fn flood_until(
        &self,
        start: Pos,
        diagonal: bool,
        pass: impl Fn(Pos) -> bool,
        mut enough: impl FnMut(Pos, u16) -> bool,
    ) -> Flood {
        let mut f = Flood::new(self.terrain.len());
        let mark = f.mark;
        let Scratch { cells, queue, .. } = &mut f.scratch;
        let mut last = u16::MAX;
        if self.inside(start) {
            cells[self.i(start)] = Cell { mark, dist: 0, back: 0 };
            queue.push(start);
            if enough(start, 0) {
                last = 0;
            }
        }
        let mut next = 0;
        while let Some(&p) = queue.get(next) {
            next += 1;
            let d = cells[self.i(p)].dist;
            if d >= last {
                break;
            }
            let mut visit = |k: usize| {
                let n = p.step(DIRS8[k]);
                if self.inside(n) && cells[self.i(n)].mark != mark && pass(n) {
                    cells[self.i(n)] = Cell { mark, dist: d + 1, back: (k as u8 + 4) % 8 };
                    queue.push(n);
                    if enough(n, d + 1) {
                        last = d + 1;
                    }
                }
            };
            // North, east, south and west, as in `DIRS4`.
            [6, 0, 2, 4].into_iter().for_each(&mut visit);
            if diagonal {
                for k in [1, 3, 5, 7] {
                    let (dx, dy) = DIRS8[k];
                    // No squeezing between two blocked corners.
                    if self.inside(p.step((dx, 0))) && pass(p.step((dx, 0))) && pass(p.step((0, dy))) {
                        visit(k);
                    }
                }
            }
        }
        f
    }
    pub fn road_flood(&self, start: Pos) -> Flood {
        self.flood(start, false, |p| self.is_way(p))
    }
}

/// What a search knows of a tile. It counts only when `mark` is that of the search.
#[derive(Clone, Copy, Default)]
struct Cell {
    mark: u32,
    dist: u16,
    /// Where the search came from, in `DIRS8`.
    back: u8,
}
/// The working memory of a search. A town makes hundreds of short searches a
/// second on a large map, so memory is used again and need not be cleared.
#[derive(Default)]
struct Scratch {
    cells: Vec<Cell>,
    queue: Vec<Pos>,
    mark: u32,
}
thread_local! {
    static SPARE: RefCell<Vec<Scratch>> = const { RefCell::new(vec![]) };
}

pub struct Flood {
    scratch: Scratch,
    mark: u32,
}
impl Drop for Flood {
    fn drop(&mut self) {
        // While a thread ends there may be nowhere to put it, which is no harm.
        let _ = SPARE.try_with(|s| s.borrow_mut().push(std::mem::take(&mut self.scratch)));
    }
}
impl Flood {
    fn new(tiles: usize) -> Flood {
        let mut scratch = SPARE.with(|s| s.borrow_mut().pop()).unwrap_or_default();
        scratch.queue.clear();
        if scratch.cells.len() < tiles {
            scratch.cells.resize(tiles, Cell::default());
        }
        if scratch.mark == u32::MAX {
            scratch.cells.fill(Cell::default());
            scratch.mark = 0;
        }
        scratch.mark += 1;
        Flood { mark: scratch.mark, scratch }
    }
    pub fn dist(&self, m: &TileMap, p: Pos) -> Option<u16> {
        if !m.inside(p) {
            return None;
        }
        let c = self.scratch.cells[m.i(p)];
        (c.mark == self.mark).then_some(c.dist)
    }
    /// Steps from the start to `goal`, last step first, so the walker can `pop`.
    pub fn path(&self, m: &TileMap, goal: Pos) -> Option<Vec<Pos>> {
        self.dist(m, goal)?;
        let mut out = vec![];
        let mut p = goal;
        loop {
            let c = self.scratch.cells[m.i(p)];
            if c.dist == 0 {
                break;
            }
            out.push(p);
            p = p.step(DIRS8[c.back as usize]);
        }
        Some(out)
    }
}
