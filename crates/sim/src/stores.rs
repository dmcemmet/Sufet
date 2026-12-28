//! Granaries and storehouses: what they hold, what still fits, and who takes from them.
use crate::*;

/// Units in one storehouse bay.
pub const BAY: i32 = 400;
/// A granary heaps everything together. A storehouse has bays of four loads,
/// and a bay holds a single good, so many small lots fill it early.
pub fn store_room(b: &Building, food: bool, capacity: i32, g: Good) -> i32 {
    let due: Goods = std::array::from_fn(|i| b.stock[i] + b.incoming[i]);
    if food { capacity - due.iter().sum::<i32>() } else { bay_room(&due, capacity, g) }
}
/// Units of a good that still fit into bays that hold this much.
fn bay_room(held: &Goods, capacity: i32, g: Good) -> i32 {
    let bays = |n: i32| (n + BAY - 1) / BAY;
    let used: i32 = held.iter().map(|n| bays(*n)).sum();
    (capacity / BAY - used).max(0) * BAY + bays(held[g.i()]) * BAY - held[g.i()]
}

/// Units of a good a building can still hold, whatever its orders say.
pub(crate) fn space(defs: &Defs, b: &Building, g: Good) -> i32 {
    match defs.b(b.def).kind {
        Kind::Store { food, capacity } => store_room(b, food, capacity, g).max(0),
        _ => i32::MAX,
    }
}

/// What is taken in a store and what there is: food in a granary, bays in a
/// storehouse or on a quay. Goods still on their way are not counted.
pub fn shelves(b: &Building, food: bool, capacity: i32) -> (i32, i32) {
    let up = |n: i32, by: i32| (n + by - 1) / by;
    if food { (b.stock.iter().sum(), capacity) } else { (b.stock.iter().map(|n| up(*n, BAY)).sum(), capacity / BAY) }
}

impl Building {
    /// Units that nobody has been promised.
    pub fn free(&self, g: Good) -> i32 {
        self.stock[g.i()] - self.promised[g.i()]
    }
}

/// Units of one good after which a bazaar fetches no more of it.
pub(crate) const STALL: i32 = 400;
/// How a good fares at a bazaar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Supply {
    /// The buyer is out for it, or on the way back with so many units.
    Coming(i32),
    OnSale,
    /// Little is left, and the stores have no more.
    RunsOut,
    /// Gone from the stall, and the buyer has yet to go for what the stores have.
    Waits,
    /// Gone from the stall and from the stores.
    Missing,
    /// No house here would buy it.
    Unwanted,
}
/// A line of what a bazaar sells: units on its stall, units in all stores.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ware {
    pub good: Good,
    pub here: i32,
    pub stored: i32,
    pub supply: Supply,
}

impl World {
    /// What such a bazaar sells, and whether anybody would have it: nobody walks for wool
    /// while there is no house that would wear it.
    pub(crate) fn sold_at(&self, defs: &Defs, fine: bool) -> Vec<(Good, bool)> {
        let luxuries = !self.has_fine_markets(defs);
        let mut asked = vec![false; defs.tiers.len()];
        for h in self.buildings.iter().filter_map(|(_, b)| b.house.as_ref()) {
            asked[defs.next_tier(h.tier).unwrap_or(h.tier) as usize] = true;
        }
        let asked = |g: Good| defs.tiers.iter().zip(&asked).any(|(t, a)| *a && t.goods.contains(&g));
        let sells = |g: &Good| match fine {
            true => defs.is_fine(*g),
            false => defs.is_household(*g) && (luxuries || !defs.is_luxury(*g)),
        };
        Good::ALL.iter().copied().filter(sells).map(|g| (g, g.is_food() || asked(g))).collect()
    }
    /// How every good fares that a bazaar sells and this city can have. Empty for other
    /// buildings.
    pub fn wares(&self, defs: &Defs, id: Id) -> Vec<Ware> {
        let Some(b) = self.buildings.get(id) else { return vec![] };
        let Kind::Bazaar { fine, .. } = defs.b(b.def).kind else { return vec![] };
        let load = |w: &Walker| match w.job {
            Job::Fetch { good, units, .. } => Some((good, units)).filter(|x| x.1 > 0),
            _ => w.cargo,
        };
        let out = [b.courier, b.shopper].map(|w| w.and_then(|w| self.walkers.get(w)).and_then(load));
        let coming = |good: Good| out.iter().flatten().find(|x| x.0 == good).map(|x| x.1);
        let line = |(good, asked): (Good, bool)| {
            let (here, stored) = (b.stock[good.i()], self.stored(defs, good));
            let supply = match coming(good) {
                Some(n) => Supply::Coming(n),
                _ if here >= LOAD || here > 0 && self.unpromised(defs, good) > 0 => Supply::OnSale,
                _ if here > 0 => Supply::RunsOut,
                _ if !asked => Supply::Unwanted,
                _ if self.unpromised(defs, good) > 0 => Supply::Waits,
                _ => Supply::Missing,
            };
            Ware { good, here, stored, supply }
        };
        let all = self.sold_at(defs, fine).into_iter().map(line);
        all.filter(|w| w.here > 0 || w.stored > 0 || self.can_have(defs, w.good)).collect()
    }
    /// Every granary and storehouse.
    pub(crate) fn stores<'a>(&'a self, defs: &'a Defs) -> impl Iterator<Item = (Id, &'a Building)> {
        self.buildings.iter().filter(|(_, b)| defs.b(b.def).is_store())
    }
    /// Whether the city has all of these loads at hand.
    pub(crate) fn has_loads(&self, defs: &Defs, goods: &[(Good, i32)]) -> Result<(), Rejected> {
        let short = goods.iter().any(|(g, n)| self.at_hand(defs, *g) < n * LOAD);
        if short { Err(Rejected::NotEnoughGoods) } else { Ok(()) }
    }
    /// Take all of these loads, or none.
    pub(crate) fn take_loads(&mut self, defs: &Defs, goods: &[(Good, i32)]) -> Result<(), Rejected> {
        self.has_loads(defs, goods)?;
        goods.iter().try_for_each(|(g, n)| self.take_from_stores(defs, *g, n * LOAD))
    }
    /// Units in the stores that nobody has been promised.
    fn unpromised(&self, defs: &Defs, g: Good) -> i32 {
        self.stores(defs).map(|(_, b)| b.free(g)).sum()
    }
    /// Units that the governor can send away: all that lies in the stores and on the quays,
    /// even if somebody is on the way for it.
    pub fn at_hand(&self, defs: &Defs, g: Good) -> i32 {
        self.stored(defs, g) + self.on_quays(defs, g)
    }
    /// Units of a good on all quays.
    pub fn on_quays(&self, defs: &Defs, g: Good) -> i32 {
        self.buildings.iter().filter(|(_, b)| defs.b(b.def).is_dock()).map(|(_, b)| b.stock[g.i()]).sum()
    }

    /// Send units out of the city: first what nobody is waiting for, from the stores and then
    /// from the quays, and last what buyers and carts are on their way for.
    pub(crate) fn take_from_stores(&mut self, defs: &Defs, g: Good, units: i32) -> Result<(), Rejected> {
        if self.at_hand(defs, g) < units {
            return Err(Rejected::NotEnoughGoods);
        }
        let mut places: Vec<Id> = self.stores(defs).map(|b| b.0).collect();
        places.extend(self.buildings.iter().filter(|(_, b)| defs.b(b.def).is_dock()).map(|b| b.0));
        let mut left = units;
        for promised in [false, true] {
            for id in &places {
                let b = self.buildings.get_mut(*id).unwrap();
                let n = if promised { b.stock[g.i()] } else { b.free(g) }.clamp(0, left);
                b.stock[g.i()] -= n;
                left -= n;
                self.break_promises(defs, *id, g);
            }
        }
        self.city.exported[g.i()] += units;
        Ok(())
    }
    /// Those on their way for more than a place still has will find less, or nothing.
    fn break_promises(&mut self, defs: &Defs, from: Id, g: Good) {
        let mut short = -self.buildings.get(from).unwrap().free(g);
        for (_, w) in self.walkers.iter_mut() {
            let Job::Fetch { from: f, good, units } = &mut w.job else { continue };
            if short <= 0 || *f != from || *good != g {
                continue;
            }
            let cut = short.min(*units);
            *units -= cut;
            short -= cut;
            self.buildings.get_mut(from).unwrap().promised[g.i()] -= cut;
            // A store has kept a shelf free for it.
            let home = w.home.filter(|_| w.kind == WalkerKind::Buyer).and_then(|h| self.buildings.get_mut(h));
            if let Some(h) = home.filter(|h| defs.b(h.def).is_store()) {
                h.incoming[g.i()] -= cut;
            }
        }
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
                    let i = g.i();
                    let allowed = b.most.get(&g).map_or(i32::MAX, |n| n - b.stock[i] - b.incoming[i]);
                    store_room(b, *food, *capacity, g).min(allowed)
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

    /// What lies on a quay and what its porters are bringing.
    pub(super) fn on_quay(&self, dock: Id) -> Goods {
        let mut held = self.buildings.get(dock).map_or([0; Good::N], |b| b.stock);
        for w in self.porters(dock) {
            let coming = match w.job {
                Job::Fetch { good, units, .. } => Some((good, units)),
                _ => w.cargo.filter(|_| w.kind == WalkerKind::Porter),
            };
            if let Some((g, n)) = coming {
                held[g.i()] += n;
            }
        }
        held
    }
    /// Units of a good that still fit on a quay.
    pub(super) fn quay_room(&self, defs: &Defs, dock: Id, g: Good) -> i32 {
        let Some(Kind::Dock { capacity }) = self.buildings.get(dock).map(|b| &defs.b(b.def).kind) else { return 0 };
        bay_room(&self.on_quay(dock), *capacity, g)
    }
    /// The most of one good that is brought to a quay. All that is traded by sea
    /// has to fit there side by side.
    pub(super) fn quay_share(&self, defs: &Defs, capacity: i32) -> i32 {
        let traded = |g: &&Good| {
            let t = self.city.trade[g.i()];
            t != Trade::None && !self.offers(defs, **g, t == Trade::Export, Some(true)).is_empty()
        };
        let kinds = Good::ALL.iter().filter(traded).count() as i32;
        ((capacity / BAY / kinds.max(1)).max(1) * BAY).min(defs.rules.ship_loads * LOAD)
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
