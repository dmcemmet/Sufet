//! The state of a city, and the caches derived from it.
use crate::*;
use serde::{Deserialize, Serialize};
mod caches;
mod city;
mod events;
mod ground;
mod scenario;
pub use city::*;
pub use events::*;
pub use ground::*;
pub use scenario::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Date {
    pub year: u32,
    /// 0 = January.
    pub month: u8,
    pub day: u8,
}
pub const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
impl Date {
    pub fn is_rainy(self) -> bool {
        self.month < 3 || self.month >= 10
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct World {
    pub tick: u64,
    pub rng: Rng,
    pub scenario: Scenario,
    pub map: TileMap,
    pub buildings: Arena<Building>,
    pub walkers: Arena<Walker>,
    pub city: City,
    pub(crate) undo: Vec<Undo>,
    /// No gift to the king before this tick. The oldest saves end just before it.
    pub homage_after: u64,
    /// Last, since saves of the first public version end before it.
    #[serde(default)]
    pub fortunes: Fortunes,
    #[serde(default)]
    pub legends: Legends,
    #[serde(default)]
    pub wild: Wild,
    #[serde(default)]
    pub story: Story,
    #[serde(default)]
    pub loan: Loan,
    #[serde(skip)]
    pub events: Vec<Event>,
    /// Desirability per tile. A cache.
    #[serde(skip)]
    pub desire: Vec<i16>,
    /// How bad the air is, per tile. A cache.
    #[serde(skip)]
    pub stench: Vec<i16>,
    /// Tiles with basic water, and with a shrine in reach. Caches.
    #[serde(skip)]
    pub wells: Vec<bool>,
    #[serde(skip)]
    pub shrines: Vec<bool>,
    /// The network of roads and ferries that each tile belongs to; 0 is none. A cache.
    #[serde(skip)]
    pub net: Vec<u32>,
}

impl World {
    pub fn new(defs: &Defs, mut scenario: Scenario, map: TileMap, seed: u64) -> World {
        let fortunes = Fortunes {
            peace: std::mem::take(&mut scenario.peace),
            markets: std::mem::take(&mut scenario.markets),
            ..Fortunes::default()
        };
        let legends = Legends::of(&defs.lore, &mut scenario);
        let story = Story { stages: std::mem::take(&mut scenario.stages), ..Story::default() };
        let loan = Loan { lender: std::mem::take(&mut scenario.lender), ..Loan::default() };
        let foods = std::mem::take(&mut scenario.foods);
        if fortunes.peace || !foods.is_empty() {
            // The list then names whatever is left.
            let all = scenario.buildings.is_empty();
            let grows = |b: &&BuildingDef| match &b.kind {
                Kind::Producer { output: (g, _), .. } if g.is_food() => foods.is_empty() || foods.contains(g),
                _ => true,
            };
            let left = defs.buildings.iter().filter(|b| !fortunes.peace || b.category != Category::Army).filter(grows);
            let left = left.filter(|b| all || scenario.buildings.contains(&b.id)).map(|b| b.id.clone());
            scenario.buildings = left.collect();
        }
        let mut w = World {
            tick: 0,
            rng: Rng::new(seed),
            city: City::found(defs, &scenario),
            scenario,
            map,
            buildings: Arena::default(),
            walkers: Arena::default(),
            undo: vec![],
            homage_after: 0,
            fortunes,
            legends,
            wild: Wild::default(),
            story,
            loan,
            events: vec![],
            desire: vec![],
            stench: vec![],
            wells: vec![],
            net: vec![],
            shrines: vec![],
        };
        for i in 0..defs.partners.len() {
            w.city.routes[i].open &= w.knows(defs, i);
        }
        w.rebuild(defs);
        w
    }

    pub fn date(&self) -> Date {
        let d = self.tick / TICKS_PER_DAY;
        Date {
            year: (d / DAYS_PER_YEAR) as u32,
            month: (d / DAYS_PER_MONTH % 12) as u8,
            day: (d % DAYS_PER_MONTH) as u8,
        }
    }
    /// The tick that is so many months from now.
    pub(crate) fn in_months(&self, n: u32) -> u64 {
        self.tick + n as u64 * TICKS_PER_MONTH
    }
    /// Months until a tick, the one that has begun included.
    pub fn months_until(&self, due: u64) -> u64 {
        due.saturating_sub(self.tick).div_ceil(TICKS_PER_MONTH)
    }
    pub fn day(&self) -> u64 {
        self.tick / TICKS_PER_DAY
    }

    pub(crate) fn event(&mut self, at: Option<Pos>, kind: EventKind) {
        self.events.push(Event { tick: self.tick, at, kind });
    }

    /// One tick: people move, then the day, month and year turn if it is time.
    pub fn step(&mut self, defs: &Defs) {
        if self.city.over {
            return;
        }
        self.tick += 1;
        // A placement can be undone for five seconds at normal speed.
        let tick = self.tick;
        self.undo.retain(|u| tick - u.tick < 100);
        self.graze();
        self.move_walkers(defs);
        self.dispatch(defs);
        self.send_neighbours(defs);
        self.defend(defs);
        if self.tick.is_multiple_of(TICKS_PER_DAY) {
            self.new_day(defs);
        }
    }

    /// The network of roads that a building stands on; 0 is none.
    pub fn network(&self, b: &Building) -> u32 {
        b.door.map_or(0, |d| self.net[self.map.i(d)])
    }
    /// Whether the roads of a building lead to the one that caravans come by.
    pub fn on_main_road(&self, b: &Building) -> bool {
        let main = self.map.land_entry;
        self.map.inside(main) && self.network(b) != 0 && self.network(b) == self.net[self.map.i(main)]
    }

    /// The tiles of the crossing that a landing belongs to.
    pub fn crossing(&self, id: Id) -> Vec<Pos> {
        let Some(b) = self.buildings.get(id) else { return vec![] };
        let Some(start) = footprint(b.at, b.size).find(|p| self.map.is_crossing(*p)) else { return vec![] };
        let flood = self.map.flood(start, false, |p| self.map.is_crossing(p));
        (0..self.map.terrain.len()).map(|i| self.map.at(i)).filter(|p| flood.dist(&self.map, *p).is_some()).collect()
    }

    pub fn house_desire(&self, b: &Building) -> i32 {
        footprint(b.at, b.size).map(|p| self.desire[self.map.i(p)] as i32).max().unwrap_or(0)
    }
    pub fn house_stench(&self, b: &Building) -> i32 {
        footprint(b.at, b.size).map(|p| self.stench[self.map.i(p)] as i32).max().unwrap_or(0)
    }
    /// The cistern that feeds a fountain house: the fullest within reach.
    pub fn cistern_for(&self, defs: &Defs, at: Pos, size: i16, reach: i32) -> Option<Id> {
        fullest(self.cisterns_near(defs, at, size, reach))
    }
    pub(crate) fn cisterns_near(
        &self,
        defs: &Defs,
        at: Pos,
        size: i16,
        reach: i32,
    ) -> impl Iterator<Item = (Id, &Building)> {
        let near = move |c: &Building| {
            let gap = |a: i16, b: i16| (a - (b + c.size - 1)).max(b - (a + size - 1)).max(0) as i32;
            gap(at.x, c.at.x).max(gap(at.y, c.at.y)) <= reach
        };
        self.buildings.iter().filter(move |(_, c)| matches!(defs.b(c.def).kind, Kind::Cistern { .. }) && near(c))
    }
    /// Roofed, paved or road tiles nearest to this cistern.
    pub fn catchment(&self, defs: &Defs, id: Id) -> Vec<Pos> {
        let Some(c) = self.buildings.get(id) else { return vec![] };
        let Kind::Cistern { area: reach, .. } = defs.b(c.def).kind else { return vec![] };
        let others: Vec<(Id, Pos, i16)> = self
            .buildings
            .iter()
            .filter(|(i, b)| *i != id && matches!(defs.b(b.def).kind, Kind::Cistern { .. }))
            .map(|(i, b)| (i, b.at, b.size))
            .collect();
        area(&self.map, c.at, c.size, reach)
            .filter(|p| {
                let i = self.map.i(*p);
                let roofed = self.map.road[i]
                    || self.map.building[i].and_then(|b| self.buildings.get(b)).is_some_and(|b| {
                        let d = defs.b(b.def);
                        d.kind != Kind::Decor || d.id == "paving"
                    });
                roofed && {
                    let mine = (dist_to_rect(*p, c.at, c.size), id);
                    others.iter().all(|(o, at, s)| mine <= (dist_to_rect(*p, *at, *s), *o))
                }
            })
            .collect()
    }
    /// Whether the player has a building now: the mission allows it, and has come to
    /// the part that brings it.
    pub fn may_build(&self, id: &str) -> bool {
        self.allows(id) && self.is_open(id)
    }
    /// Whether the player may bridge the water: wherever there could be a ferry.
    pub fn may_bridge(&self) -> bool {
        self.may_build("ferry") && self.map.terrain.iter().any(|t| t.is_water())
    }
    /// Whether there is anything on this map that the building could be put on.
    pub fn usable(&self, d: &BuildingDef) -> bool {
        self.may_build(&d.id) && self.has_ground_for(d)
    }
    /// Whether the map has the rock, ore or clay that a building needs.
    fn has_ground_for(&self, d: &BuildingDef) -> bool {
        let ore = |g| self.map.ore.contains(&Some(g));
        match d.site {
            Site::Rock => self.map.terrain.contains(&Terrain::Rock),
            Site::Copper => ore(Good::Copper),
            Site::Iron => ore(Good::IronOre),
            Site::Silver => ore(Good::SilverOre),
            _ => true,
        }
    }
    /// Whether the mission has a building at all, now or later.
    pub fn allows(&self, id: &str) -> bool {
        let list = &self.scenario.buildings;
        if id == HALL && self.legends.known.is_empty() {
            return false;
        }
        list.is_empty() || list.iter().any(|b| b == id)
    }
    /// Whether a good can be had here at all: grown or made, or bought from abroad.
    pub fn can_have(&self, defs: &Defs, g: Good) -> bool {
        // What a workshop works with must be had as well.
        let makes = |d: &BuildingDef| match &d.kind {
            Kind::Producer { output, inputs, .. } => {
                output.0 == g
                    && self.allows(&d.id)
                    && self.has_ground_for(d)
                    && inputs.iter().all(|i| self.can_have(defs, i.0))
            }
            _ => false,
        };
        defs.buildings.iter().any(makes)
            || (0..defs.partners.len())
                .any(|i| self.knows(defs, i) && defs.partners[i].sells.iter().any(|o| o.good == g))
    }
    /// Whether great houses have a market of their own here.
    pub fn has_fine_markets(&self, defs: &Defs) -> bool {
        defs.buildings.iter().any(|d| matches!(d.kind, Kind::Bazaar { fine: true, .. }) && self.allows(&d.id))
    }
}

/// Tiles that an avenue makes pleasanter, and the longest ferry crossing.
const AVENUE_REACH: i32 = 2;
const CROSSING: u16 = 40;
