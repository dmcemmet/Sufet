//! The tile map and path searches.
use crate::types::*;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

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
    /// Ore in the rock: copper, iron or silver.
    pub ore: Vec<Option<Good>>,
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
        self.spread(start, None, diagonal, pass)
    }
    /// The way to one goal, last step first. The same way that `flood` finds, but
    /// it stops as soon as it is there.
    pub fn route(&self, start: Pos, goal: Pos, diagonal: bool, pass: impl Fn(Pos) -> bool) -> Option<Vec<Pos>> {
        self.spread(start, Some(goal), diagonal, pass).path(self, goal)
    }
    fn spread(&self, start: Pos, goal: Option<Pos>, diagonal: bool, pass: impl Fn(Pos) -> bool) -> Flood {
        let goal = goal.filter(|g| self.inside(*g)).map(|g| self.i(g));
        let mut from = vec![u32::MAX; self.terrain.len()];
        let mut dist = vec![u16::MAX; self.terrain.len()];
        let mut q = VecDeque::new();
        if self.inside(start) {
            dist[self.i(start)] = 0;
            q.push_back(start);
        }
        while let Some(p) = q.pop_front() {
            if goal.is_some_and(|g| dist[g] != u16::MAX) {
                break;
            }
            let d = dist[self.i(p)];
            let mut visit = |n: Pos, me: &Self| {
                if me.inside(n) && dist[me.i(n)] == u16::MAX && pass(n) {
                    dist[me.i(n)] = d + 1;
                    from[me.i(n)] = me.i(p) as u32;
                    q.push_back(n);
                }
            };
            for d4 in DIRS4 {
                visit(p.step(d4), self);
            }
            if diagonal {
                for k in [1, 3, 5, 7] {
                    let (dx, dy) = DIRS8[k];
                    // No squeezing between two blocked corners.
                    if self.inside(p.step((dx, 0))) && pass(p.step((dx, 0))) && pass(p.step((0, dy))) {
                        visit(p.step((dx, dy)), self);
                    }
                }
            }
        }
        Flood { from, dist }
    }
    pub fn road_flood(&self, start: Pos) -> Flood {
        self.flood(start, false, |p| self.is_way(p))
    }
}

pub struct Flood {
    from: Vec<u32>,
    dist: Vec<u16>,
}
impl Flood {
    pub fn dist(&self, m: &TileMap, p: Pos) -> Option<u16> {
        if !m.inside(p) {
            return None;
        }
        Some(self.dist[m.i(p)]).filter(|d| *d != u16::MAX)
    }
    /// Steps from the start to `goal`, last step first, so the walker can `pop`.
    pub fn path(&self, m: &TileMap, goal: Pos) -> Option<Vec<Pos>> {
        self.dist(m, goal)?;
        let mut out = vec![];
        let mut i = m.i(goal);
        while self.dist[i] != 0 {
            out.push(m.at(i));
            i = self.from[i] as usize;
        }
        Some(out)
    }
}
