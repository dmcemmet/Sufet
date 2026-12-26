//! Granaries and storehouses: what they hold, what still fits, and who takes from them.
use crate::*;

/// Units in one storehouse bay.
pub const BAY: i32 = 400;
/// A granary heaps everything together. A storehouse has bays of four loads,
/// and a bay holds a single good, so many small lots fill it early.
pub fn store_room(b: &Building, food: bool, capacity: i32, g: Good) -> i32 {
    let due = |i: usize| b.stock[i] + b.incoming[i];
    if food {
        return capacity - (0..Good::N).map(due).sum::<i32>();
    }
    let bays = |n: i32| (n + BAY - 1) / BAY;
    let used: i32 = (0..Good::N).map(|i| bays(due(i))).sum();
    (capacity / BAY - used).max(0) * BAY + bays(due(g.i())) * BAY - due(g.i())
}

/// Units of a good a building can still hold, whatever its orders say.
pub(crate) fn space(defs: &Defs, b: &Building, g: Good) -> i32 {
    match defs.b(b.def).kind {
        Kind::Store { food, capacity } => store_room(b, food, capacity, g).max(0),
        _ => i32::MAX,
    }
}

/// What is taken in a store and what there is: loads in a granary, bays in a
/// storehouse. Goods still on their way are not counted.
pub fn shelves(b: &Building, food: bool, capacity: i32) -> (i32, i32) {
    let up = |n: i32, by: i32| (n + by - 1) / by;
    if food {
        (up(b.stock.iter().sum(), LOAD), capacity / LOAD)
    } else {
        (b.stock.iter().map(|n| up(*n, BAY)).sum(), capacity / BAY)
    }
}

impl Building {
    /// Units that nobody has been promised.
    pub fn free(&self, g: Good) -> i32 {
        self.stock[g.i()] - self.promised[g.i()]
    }
}

impl World {
    /// Every granary and storehouse.
    pub(crate) fn stores<'a>(&'a self, defs: &'a Defs) -> impl Iterator<Item = (Id, &'a Building)> {
        self.buildings.iter().filter(|(_, b)| defs.b(b.def).is_store())
    }
    /// Whether the stores can spare all of these loads.
    pub(crate) fn has_loads(&self, defs: &Defs, goods: &[(Good, i32)]) -> Result<(), Rejected> {
        let short = goods.iter().any(|(g, n)| self.unpromised(defs, *g) < n * LOAD);
        if short { Err(Rejected::NotEnoughGoods) } else { Ok(()) }
    }
    /// Take all of these loads out of the stores, or none.
    pub(crate) fn take_loads(&mut self, defs: &Defs, goods: &[(Good, i32)]) -> Result<(), Rejected> {
        self.has_loads(defs, goods)?;
        goods.iter().try_for_each(|(g, n)| self.take_from_stores(defs, *g, n * LOAD))
    }
    /// Units in the stores that nobody has been promised.
    pub fn unpromised(&self, defs: &Defs, g: Good) -> i32 {
        self.stores(defs).map(|(_, b)| b.free(g)).sum()
    }

    /// Send units out of the city, from whichever stores hold them.
    pub(crate) fn take_from_stores(&mut self, defs: &Defs, g: Good, units: i32) -> Result<(), Rejected> {
        if self.unpromised(defs, g) < units {
            return Err(Rejected::NotEnoughGoods);
        }
        let mut left = units;
        for (_, b) in self.buildings.iter_mut().filter(|(_, b)| defs.b(b.def).is_store()) {
            let n = b.free(g).min(left);
            b.stock[g.i()] -= n;
            left -= n;
        }
        self.city.exported[g.i()] += units;
        Ok(())
    }

    /// Units of a good held in all stores.
    pub fn stored(&self, defs: &Defs, g: Good) -> i32 {
        self.stores(defs).map(|(_, b)| b.stock[g.i()]).sum()
    }

    /// Put loads from abroad into the stores. Returns how many found room.
    pub(crate) fn unload(&mut self, defs: &Defs, good: Good, loads: i32) -> i32 {
        let mut n = 0;
        while n < loads {
            let Some(id) = self.stores(defs).find(|(_, b)| self.room(defs, b, good) >= LOAD).map(|b| b.0) else {
                break;
            };
            self.buildings.get_mut(id).unwrap().stock[good.i()] += LOAD;
            self.city.imported[good.i()] += LOAD;
            n += 1;
        }
        n
    }

    /// Units of a good that could still be sent to a building.
    pub(crate) fn room(&self, defs: &Defs, b: &Building, g: Good) -> i32 {
        match &defs.b(b.def).kind {
            Kind::Store { food, capacity } => {
                if *food != g.is_food() || !matches!(b.orders[g.i()], Order::Accept | Order::Fetch) {
                    0
                } else {
                    store_room(b, *food, *capacity, g)
                }
            }
            Kind::Producer { inputs, .. } => match inputs.iter().find(|i| i.0 == g) {
                // Do not hoard what is used by the pinch.
                Some((_, yearly)) => (if *yearly <= 200 { 200 } else { 400 }) - b.stock[g.i()] - b.incoming[g.i()],
                None => 0,
            },
            Kind::Mint { input, .. } if input.0 == g => 400 - b.stock[g.i()] - b.incoming[g.i()],
            Kind::Barracks if g == Good::Weapons => match self.map.building_at(b.at) {
                Some(id) => self.arms_wanted(id) - b.stock[g.i()] - b.incoming[g.i()],
                None => 0,
            },
            Kind::Monument { .. } | Kind::Shipyard { .. } => {
                let need = self.materials(defs, b).iter().find(|n| n.0 == g).map_or(0, |n| n.1);
                need - b.stock[g.i()] - b.incoming[g.i()]
            }
            _ => 0,
        }
    }

    /// Whether a place that uses goods, not a store, should be sent some now.
    pub(super) fn runs_low(&self, defs: &Defs, b: &Building, g: Good) -> bool {
        match defs.b(b.def).kind {
            Kind::Producer { .. } | Kind::Mint { .. } => b.stock[g.i()] + b.incoming[g.i()] < 200,
            Kind::Store { .. } => false,
            _ => true,
        }
    }

    /// Where a cart should take goods: a workshop running low, else the nearest store.
    pub(super) fn destination_for(&self, defs: &Defs, from: Pos, g: Good, units: i32, not: Option<Id>) -> Option<Id> {
        let takers: Vec<(bool, Pos, Id)> = self
            .buildings
            .iter()
            .filter(|(id, b)| Some(*id) != not && self.room(defs, b, g) >= units && self.staffed(defs, b))
            .filter_map(|(id, b)| Some((!self.runs_low(defs, b, g), b.door?, id)))
            .collect();
        // The nearest that runs low will do; the nearest other only when none does.
        let best = takers.iter().map(|t| t.0).min()?;
        let flood = self.map.flood_until(
            from,
            false,
            |p| self.map.is_way(p),
            |p, _| takers.iter().any(|t| t.1 == p && t.0 == best),
        );
        takers
            .iter()
            .filter_map(|(high, door, id)| Some((*high, flood.dist(&self.map, *door)?, *id)))
            .min()
            .map(|t| t.2)
    }

    /// The nearest store with goods nobody else has been promised.
    pub(super) fn source_of(&self, defs: &Defs, from: Pos, g: Good, not: Id) -> Option<(Id, i32)> {
        let store = self.buildings.get(not).is_some_and(|b| defs.b(b.def).is_store());
        let stores: Vec<(Pos, Id, i32)> = self
            .stores(defs)
            .filter(|(i, b)| *i != not && self.staffed(defs, b))
            // Never tug goods to and fro between two stores that both fetch.
            .filter(|(_, b)| !store || b.orders[g.i()] != Order::Fetch)
            .filter_map(|(id, b)| {
                let free = b.free(g);
                (free > 0).then_some((b.door?, id, free))
            })
            .collect();
        if stores.is_empty() {
            return None;
        }
        let there = |p: Pos, _| stores.iter().any(|s| s.0 == p);
        let flood = self.map.flood_until(from, false, |p| self.map.is_way(p), there);
        let near = stores.iter().filter_map(|(door, id, free)| Some((flood.dist(&self.map, *door)?, *id, *free)));
        near.min().map(|(_, id, free)| (id, free))
    }
}
