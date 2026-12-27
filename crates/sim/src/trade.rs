//! Trade abroad: routes, ships, caravans and the city's own fleet.
use crate::*;
use serde::{Deserialize, Serialize};

/// Dealings with one partner. The order is that of `Defs::partners`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Route {
    pub open: bool,
    /// Units traded this year, in either direction.
    #[serde(with = "crate::saves::list")]
    pub traded: Goods,
    /// The city's own ships that sail this route.
    pub ships: i32,
    /// The day the last merchant set out.
    pub last: Option<u64>,
}

/// Days between two calls by the merchants of one partner.
const SHIP_DAYS: u64 = 24;
const CARAVAN_DAYS: u64 = 32;
/// Percent of the usual price that the city's own ships get and give.
const OWN_SELLS: i32 = 130;
const OWN_BUYS: i32 = 80;
/// More than any city can store: what is bought is limited by the year alone.
const PLENTY: i32 = 1_000_000;

impl World {
    /// The year BCE now.
    pub fn year(&self) -> u32 {
        self.scenario.year.saturating_sub(self.date().year)
    }
    /// Whether a partner can be reached from this city in this age.
    pub fn knows(&self, defs: &Defs, partner: usize) -> bool {
        let p = &defs.partners[partner];
        let s = &self.scenario.partners;
        // Colonies are known to whoever founded them, or if the scenario says so.
        if p.colony {
            return self.is_colony(partner) || s.contains(&p.id);
        }
        (p.until..=p.since).contains(&self.year()) && (s.is_empty() || s.contains(&p.id))
    }
    /// Offers for a good over open routes, best price first: partner, price, loads left.
    pub fn offers(&self, defs: &Defs, g: Good, selling: bool, sea: Option<bool>) -> Vec<(usize, i32, i32)> {
        let mut v: Vec<(usize, i32, i32)> = defs
            .partners
            .iter()
            .enumerate()
            .filter(|(i, p)| {
                self.city.routes[*i].open
                    && self.knows(defs, *i)
                    && self.trades(*i)
                    && sea.is_none_or(|s| s == self.by_sea(p))
            })
            .filter_map(|(i, p)| {
                let list = if selling { &p.buys } else { &p.sells };
                let o = list.iter().find(|o| o.good == g)?;
                let left = self.quota(defs, i, o) - self.city.routes[i].traded[g.i()] / LOAD;
                Some((i, self.price(defs, i, o, selling, false), left))
            })
            .collect();
        v.sort_by_key(|(i, price, _)| (if selling { -price } else { *price }, *i));
        v
    }
    /// Loads a year of one offer, with whatever harbour works add, as the markets are now
    /// and as they think of us.
    pub fn quota(&self, defs: &Defs, partner: usize, o: &Offer) -> i32 {
        let more: i32 = self.boons(defs).map(|b| if let Boon::Harbour(n) = b { n } else { 0 }).sum();
        o.loads * (100 + more) / 100 * self.market(&defs.partners[partner].id, o.good).1 / 100 * self.terms(partner).1
            / 100
    }
    /// What a merchant pays or asks today. The city's `own` ships do better.
    pub fn price(&self, defs: &Defs, partner: usize, o: &Offer, selling: bool, own: bool) -> i32 {
        let p = self.offered(defs, partner, o, selling, own);
        // Whoever trades a good both ways asks no less than he pays, or a ship could
        // sell him his own wares for ever.
        let same = defs.partners[partner].buys.iter().find(|b| !selling && b.good == o.good);
        same.map_or(p, |b| p.max(self.offered(defs, partner, b, true, own)))
    }
    fn offered(&self, defs: &Defs, partner: usize, o: &Offer, selling: bool, own: bool) -> i32 {
        let mut p = o.price * self.market(&defs.partners[partner].id, o.good).0 / 100;
        let better = self.terms(partner).0;
        p = p * if selling { 100 + better } else { 100 - better } / 100;
        if selling && self.blessed(God::Melqart) {
            p = p * 110 / 100;
        }
        if selling {
            p = p * self.city.level_now.price() / 100;
        }
        match (own, selling) {
            (true, true) => p * OWN_SELLS / 100,
            (true, false) => p * OWN_BUYS / 100,
            _ => p,
        }
    }

    /// Units of a good that went over all routes this year.
    pub fn traded(&self, g: Good) -> i32 {
        self.city.routes.iter().map(|r| r.traded[g.i()]).sum()
    }
    /// Whether another load may be traded this year.
    pub(crate) fn may_trade(&self, g: Good) -> bool {
        self.city.yearly.get(&g).is_none_or(|n| self.traded(g) + LOAD <= *n)
    }
    pub(crate) fn deal(&mut self, g: Good, mode: Trade, yearly: Option<i32>) {
        let c = &mut self.city;
        (c.trade[g.i()], c.level[g.i()]) = (mode, if mode == Trade::Import { PLENTY } else { 0 });
        match yearly.filter(|_| mode != Trade::None) {
            Some(n) => c.yearly.insert(g, n),
            None => c.yearly.remove(&g),
        };
    }
    /// Older cities bought until so much was in store, and sold what was above it.
    /// Now a person sets an amount for the year.
    pub fn deal_by_year(&mut self) {
        for g in Good::ALL.iter().copied() {
            if self.city.level[g.i()] == PLENTY {
                continue;
            }
            match self.city.trade[g.i()] {
                Trade::Import => {
                    let n = self.city.level[g.i()].max(self.traded(g)).max(5 * LOAD);
                    self.deal(g, Trade::Import, Some(n));
                }
                mode => self.deal(g, mode, self.city.yearly.get(&g).copied()),
            }
        }
    }

    /// Whether a route by land is open, but no storehouse stands on the main road.
    pub fn cut_off(&self, defs: &Defs) -> bool {
        let open = defs.partners.iter().zip(&self.city.routes).any(|(p, r)| r.open && !self.by_sea(p));
        let depot = |b: &Building| matches!(defs.b(b.def).kind, Kind::Store { food: false, .. });
        open && !self.buildings.iter().any(|(_, b)| depot(b) && self.on_main_road(b))
    }

    /// Merchants set out on every open route whose turn has come.
    pub(crate) fn call_merchants(&mut self, defs: &Defs) {
        let today = self.day();
        // Who has waited longest comes first, or one partner would keep the berth.
        let mut turn: Vec<usize> = (0..defs.partners.len()).collect();
        turn.sort_by_key(|i| (self.city.routes[*i].last, *i));
        for i in turn {
            let (p, r) = (&defs.partners[i], &self.city.routes[i]);
            let gap = if self.by_sea(p) { SHIP_DAYS } else { CARAVAN_DAYS };
            if !r.open
                || !self.knows(defs, i)
                || !self.trades(i)
                || r.last.is_some_and(|d| today < d + gap)
                || !today.is_multiple_of(8)
            {
                continue;
            }
            // Ships sail from April to October. Caravans travel all year.
            if self.by_sea(p) && (self.date().is_rainy() || self.port_closed()) {
                continue;
            }
            let post = self.buildings.iter().find(|(id, b)| {
                let fits = match defs.b(b.def).kind {
                    Kind::Dock { .. } => self.by_sea(p) && self.berth(*id).is_some(),
                    Kind::Store { food, .. } => !self.by_sea(p) && !food && self.on_main_road(b),
                    _ => false,
                };
                fits && b.roamer.is_none() && self.staffed(defs, b)
            });
            let Some((id, _)) = post else { continue };
            let own = r.ships > 0;
            let (kind, from, job) = if self.by_sea(p) {
                (if own { WalkerKind::OwnShip } else { WalkerKind::Merchantman }, self.map.sea_entry, Job::ShipIn)
            } else {
                (WalkerKind::Caravan, self.map.land_entry, Job::CaravanIn)
            };
            let w = self.spawn(kind, Some(id), from, job);
            self.walkers.get_mut(w).unwrap().partner = Some(i as u8);
            self.buildings.get_mut(id).unwrap().roamer = Some(w);
            self.city.routes[i].last = Some(today);
        }
    }

    /// One tick beside the dock or the storehouse: a load changes hands each day.
    pub(crate) fn barter(&mut self, defs: &Defs, w: &mut Walker, ticks: u16, mut loads: i32, mut money: i32) -> bool {
        let sea = w.kind.is_vessel();
        let max = if sea { defs.rules.ship_loads } else { defs.rules.caravan_loads };
        let day = TICKS_PER_DAY as u16;
        // Caravans are loaded on the spot; ships wait for the porters.
        let pace = if sea { day } else { day / 2 };
        let mut idle = false;
        if ticks > 0 && ticks.is_multiple_of(pace) && loads < max {
            match self.exchange(defs, w) {
                Some(m) => {
                    loads += 1;
                    money += m;
                }
                None => idle = !sea,
            }
        }
        // Leave when full, when there is nothing to do, or after twelve days in port.
        if loads >= max || idle || ticks >= 12 * day {
            let out = if sea {
                self.event(Some(w.tile), EventKind::ShipLeft { money });
                Job::ShipOut
            } else {
                self.event(Some(w.tile), EventKind::CaravanLeft { money });
                Job::Leave
            };
            return self.go(w, out);
        }
        w.job = Job::Barter { ticks: ticks + 1, loads, money };
        true
    }

    /// Trade one load. Merchants spread their holds: whatever has had least of its
    /// year's quantity goes next. Returns the silver gained.
    fn exchange(&mut self, defs: &Defs, w: &Walker) -> Option<i32> {
        let partner = w.partner? as usize;
        let p = &defs.partners[partner];
        let done = |o: &Offer| {
            let (had, most) = (self.city.routes[partner].traded[o.good.i()], self.quota(defs, partner, o) * LOAD);
            (had < most).then(|| had * 1000 / most)
        };
        let mut deals: Vec<(i32, bool, usize)> = vec![];
        for (sells, list) in [(false, &p.buys), (true, &p.sells)] {
            deals.extend(list.iter().enumerate().filter_map(|(k, o)| Some((done(o)?, sells, k))));
        }
        deals.sort();
        deals.into_iter().find_map(|(_, sells, k)| {
            if sells {
                self.sell_us(defs, w, partner, &p.sells[k])
            } else {
                self.buy_from_us(defs, w, partner, &p.buys[k])
            }
        })
    }
    fn buy_from_us(&mut self, defs: &Defs, w: &Walker, partner: usize, o: &Offer) -> Option<i32> {
        let i = o.good.i();
        if self.city.trade[i] != Trade::Export || !self.may_trade(o.good) {
            return None;
        }
        let from = if self.by_sea(&defs.partners[partner]) { w.home } else { self.surplus(defs, o.good) };
        let b = self.buildings.get_mut(from?)?;
        if b.free(o.good) < LOAD {
            return None;
        }
        b.stock[i] -= LOAD;
        let price = self.price(defs, partner, o, true, w.kind == WalkerKind::OwnShip);
        self.city.exported[i] += LOAD;
        self.city.routes[partner].traded[i] += LOAD;
        self.gain(price, |l| l.exports += price);
        self.event(Some(w.tile), EventKind::Exported { good: o.good, units: LOAD, money: price });
        Some(price)
    }
    fn sell_us(&mut self, defs: &Defs, w: &Walker, partner: usize, o: &Offer) -> Option<i32> {
        let i = o.good.i();
        let price = self.price(defs, partner, o, false, w.kind == WalkerKind::OwnShip);
        // Merchants give no credit.
        if self.city.trade[i] != Trade::Import || self.city.money < price || !self.may_trade(o.good) {
            return None;
        }
        let docks = self.buildings.iter().filter(|(_, b)| defs.b(b.def).is_dock());
        let landed: i32 = docks.map(|(_, b)| b.stock[i]).sum();
        if self.stored(defs, o.good) + landed >= self.city.level[i] {
            return None;
        }
        let to = if self.by_sea(&defs.partners[partner]) {
            {
                let fits = |h: &Id| self.quay_room(defs, *h, o.good) >= LOAD;
                w.home.filter(|h| fits(h) && self.buildings.get(*h).is_some_and(|b| b.stock[i] < 2 * BAY))
            }
        } else {
            let fits = |b: &Building| self.staffed(defs, b) && self.room(defs, b, o.good) >= LOAD;
            self.stores(defs).find(|(_, b)| fits(b)).map(|b| b.0)
        };
        self.buildings.get_mut(to?)?.stock[i] += LOAD;
        self.city.imported[i] += LOAD;
        self.city.routes[partner].traded[i] += LOAD;
        self.lose(price, |l| l.imports += price);
        self.event(Some(w.tile), EventKind::Imported { good: o.good, units: LOAD, money: price });
        Some(-price)
    }
    /// The store with most of a good, if the city holds a load more than it keeps back.
    fn surplus(&self, defs: &Defs, g: Good) -> Option<Id> {
        if self.stored(defs, g) - LOAD < self.city.level[g.i()] {
            return None;
        }
        self.stores(defs).max_by_key(|(id, b)| (b.free(g), std::cmp::Reverse(*id))).map(|b| b.0)
    }

    /// A ship of the city has left the bay. Some never return.
    pub(crate) fn ship_away(&mut self, w: &Walker) {
        let Some(i) = w.partner.filter(|_| w.kind == WalkerKind::OwnShip) else { return };
        let r = &mut self.city.routes[i as usize];
        if r.ships > 0 && !self.city.blessed_by[God::Melqart.i()] && self.rng.below(100) < 3 {
            r.ships -= 1;
            self.event(None, EventKind::ShipLost);
        }
    }

    pub(crate) fn open_route(&mut self, defs: &Defs, id: &str) -> Result<(), Rejected> {
        let i = defs.partner(id).ok_or(Rejected::NothingThere)?;
        if !self.knows(defs, i) || !self.trades(i) || self.city.routes[i].open {
            return Err(Rejected::NotAvailable);
        }
        let cost = defs.partners[i].cost;
        self.pay(cost, |l| l.imports += cost)?;
        self.city.routes[i].open = true;
        self.event(None, EventKind::RouteOpened { partner: defs.partners[i].name.clone() });
        Ok(())
    }
    /// Move one of the city's ships on or off a route.
    pub(crate) fn assign_ship(&mut self, defs: &Defs, id: &str, add: bool) -> Result<(), Rejected> {
        let i = defs.partner(id).ok_or(Rejected::NothingThere)?;
        let ships = self.by_sea(&defs.partners[i]);
        let r = &mut self.city.routes[i];
        if !r.open || !ships {
            return Err(Rejected::NotAvailable);
        }
        let (from, to) = if add { (&mut self.city.ships, &mut r.ships) } else { (&mut r.ships, &mut self.city.ships) };
        if *from == 0 {
            return Err(Rejected::NoShip);
        }
        *from -= 1;
        *to += 1;
        Ok(())
    }
}
