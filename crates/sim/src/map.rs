//! The tile map and path searches.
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
            terrain: Vec::with_capacity(n),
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
            land_entry: pos(0, 0),
            sea_entry: pos(0, 0),
        };
        for (y, row) in rows.iter().enumerate() {
            if row.chars().count() != w {
                return Err(format!("row {y} has a different width"));
            }
            for (x, c) in row.chars().enumerate() {
                let i = y * w + x;
                let p = pos(x as i16, y as i16);
                m.terrain.push(match c {
                    '~' => Terrain::Deep,
                    '-' => Terrain::Shallow,
                    '*' => {
                        m.shoals.push(p);
                        Terrain::Shallow
                    }
                    'S' => {
                        m.sea_entry = p;
                        Terrain::Deep
                    }
                    '.' => Terrain::Sand,
                    ',' => Terrain::Grass,
                    ':' => {
                        m.groundwater[i] = true;
                        Terrain::Grass
                    }
                    ';' => Terrain::Fertile,
                    'k' => {
                        (m.ore[i], m.has_clay) = (Some(Good::Clay), true);
                        Terrain::Grass
                    }
                    '^' => Terrain::Rock,
                    'c' | 'i' | 's' => {
                        m.ore[i] = Some(match c {
                            'c' => Good::Copper,
                            'i' => Good::IronOre,
                            _ => Good::SilverOre,
                        });
                        Terrain::Rock
                    }
                    'T' => {
                        m.tree[i] = true;
                        Terrain::Grass
                    }
                    '=' | 'E' => {
                        m.road[i] = true;
                        if c == 'E' {
                            m.land_entry = p;
                        }
                        Terrain::Grass
                    }
                    _ => return Err(format!("unknown map letter '{c}' at {x},{y}")),
                });
            }
        }
        Ok(m)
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
    /// Open ground that a traveller may cross.
    pub fn is_open(&self, p: Pos) -> bool {
        self.inside(p) && {
            let i = self.i(p);
            self.building[i].is_none() && !matches!(self.terrain[i], Terrain::Rock) && !self.terrain[i].is_water()
        }
    }
    /// Open ground, and no gate in the way.
    pub fn is_undefended(&self, p: Pos) -> bool {
        self.is_open(p) && !self.gate[self.i(p)]
    }
    /// Water that a vessel may cross.
    pub fn is_sailable(&self, p: Pos) -> bool {
        self.is_water(p) && self.building[self.i(p)].is_none()
    }
    /// Water that leads to the open sea, whatever stands on it now.
    pub fn sea(&self) -> Flood {
        self.flood(self.sea_entry, true, |p| self.is_water(p))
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
