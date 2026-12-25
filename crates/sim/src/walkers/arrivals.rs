//! What walkers do when they get there, and what they do in passing.
use super::*;

impl World {
    pub(super) fn reached(&mut self, defs: &Defs, w: &mut Walker) -> bool {
        match w.job.clone() {
            Job::Home => {
                if w.kind == WalkerKind::BasketBoy {
                    return false;
                }
                // Others may have filled the shelf meanwhile. The cart looks for
                // another store, or waits at the door.
                if w.kind == WalkerKind::Cart
                    && let Some((g, n)) = w.cargo
                    && w.home.and_then(|h| self.buildings.get(h)).is_some_and(|b| space(defs, b, g) < n)
                {
                    if let Some(to) = self.destination_for(defs, w.tile, g, n, w.home) {
                        self.buildings.get_mut(to).unwrap().incoming[g.i()] += n;
                        return self.go(w, Job::Deliver { to });
                    }
                    w.wait = TICKS_PER_DAY as u16;
                    return true;
                }
                if let Some(b) = w.home.and_then(|h| self.buildings.get_mut(h)) {
                    let need = defs.b(b.def).workers.max(1);
                    b.rest = (REST * need / b.workers.max(1)).min(REST * 4) as u16;
                }
                false
            }
            Job::Stroll { .. } | Job::Hunt { .. } => self.go(w, Job::Home),
            Job::Lie { .. } | Job::Prowl { .. } | Job::Stalk { .. } => true,
            Job::Deliver { to } => {
                let Some((g, n)) = w.cargo else { return self.go(w, Job::Home) };
                let Some(b) = self.buildings.get_mut(to) else { return self.give_up(defs, w) };
                b.incoming[g.i()] -= n;
                b.stock[g.i()] += n;
                w.cargo = None;
                self.go(w, Job::Home)
            }
            Job::Fetch { from, good, units } => {
                if self.buildings.get(from).is_none() {
                    self.release_shelf(defs, w);
                    return self.go(w, Job::Home);
                }
                let b = self.buildings.get_mut(from).unwrap();
                b.promised[good.i()] -= units;
                b.stock[good.i()] -= units;
                w.cargo = Some((good, units));
                if w.kind == WalkerKind::Buyer {
                    self.call_boys(w, units);
                }
                self.go(w, Job::Home)
            }
            Job::Perform { at } => {
                if let Some(b) = self.buildings.get_mut(at) {
                    b.troupe = (b.troupe + TROUPE_DAYS).min(2 * TROUPE_DAYS);
                }
                false
            }
            Job::Revel { arrived, .. } => self.revelled(w, arrived),
            Job::Errand { to, back, .. } => self.ran_errand(defs, w, to, back),
            Job::Settle { house, people } => self.move_in(defs, w, house, people),
            Job::ShipOut => {
                self.ship_away(w);
                false
            }
            Job::Leave => false,
            Job::Moor { .. } => self.moored(defs, w),
            Job::Stand { .. } | Job::Raid { .. } => {
                w.wait = 8;
                true
            }
            Job::FightFire { at } => self.douse(w, at),
            Job::GoGather { .. } => {
                w.wait = 160;
                self.go(w, Job::BringHome)
            }
            Job::BringHome => self.bring_home(defs, w),
            Job::ShipIn => {
                self.event(Some(w.tile), EventKind::ShipArrived);
                w.job = Job::Barter { ticks: 0, loads: 0, money: 0 };
                w.path.clear();
                true
            }
            Job::CaravanIn => {
                self.event(Some(w.tile), EventKind::CaravanArrived);
                w.job = Job::Barter { ticks: 0, loads: 0, money: 0 };
                true
            }
            Job::Barter { ticks, loads, money } => self.barter(defs, w, ticks, loads, money),
            Job::Roam { .. } => true,
        }
    }

    /// Settlers reach their plot.
    pub(super) fn move_in(&mut self, defs: &Defs, w: &mut Walker, house: Id, people: i32) -> bool {
        if let Some(h) = self.buildings.get_mut(house).and_then(|b| b.house.as_mut()) {
            let was_empty = h.people == 0;
            // Newcomers temper a household's mood with their own hopes.
            h.mood = (h.mood * h.people + 40 * people) / (h.people + people);
            h.incoming -= people;
            h.people += people;
            self.city.people += people;
            self.city.arrived += people;
            self.event(Some(w.tile), EventKind::Settled { people });
            if was_empty {
                // Its road now leads to workers.
                self.rebuild(defs);
            }
        }
        w.job = Job::Leave; // settled: nothing left to release
        false
    }

    /// Work at a fire for a while, then put it out.
    pub(super) fn douse(&mut self, w: &mut Walker, at: Id) -> bool {
        if let Some(b) = self.buildings.get_mut(at)
            && b.burning > 0
        {
            if w.prog == 0 && w.served == 0 {
                w.served = 1;
                w.wait = 40;
                return true;
            }
            b.burning = 0;
            b.fire = 0;
            self.event(Some(w.tile), EventKind::FireOut);
        }
        w.served = 0;
        self.go(w, Job::Home)
    }

    /// Boats and woodcutters come back with what they went for.
    pub(super) fn bring_home(&mut self, defs: &Defs, w: &mut Walker) -> bool {
        let Some(id) = w.home else { return false };
        if w.kind == WalkerKind::Hunter {
            let caught = w.cargo.take();
            if let (Some(b), Some((g, n))) = (self.buildings.get_mut(id), caught) {
                b.stock[g.i()] += n;
                b.rest = 20;
            }
            return false;
        }
        if let Some(b) = self.buildings.get_mut(id)
            && let Kind::Cistern { capacity, boats, .. } = defs.b(b.def).kind
        {
            b.water = (b.water + boats * b.workers / defs.b(b.def).workers.max(1)).min(capacity);
            b.rest = 20;
            return false;
        }
        if let Some(b) = self.buildings.get_mut(id)
            && let Kind::Producer { output: (g, _), .. } = defs.b(b.def).kind
        {
            let n = b.progress / work_per_unit(defs.b(b.def));
            b.progress -= n * work_per_unit(defs.b(b.def));
            b.stock[g.i()] += n;
            self.city.made[g.i()] += n;
            b.rest = 20;
        }
        false
    }

    /// A roamer passes: everything within two tiles benefits.
    pub(super) fn serve(&mut self, defs: &Defs, w: &mut Walker) {
        let mut near: Vec<Id> =
            area(&self.map, w.tile, 1, SERVICE_RADIUS).filter_map(|p| self.map.building_at(p)).collect();
        near.sort();
        near.dedup();
        let memory = defs.rules.service_days;
        // The cisterns that a water carrier's fountain house draws on.
        let mut cisterns: Option<Vec<Id>> = None;
        for id in near {
            let tomb = self.buildings.get(id).is_some_and(|b| self.digging(defs, b).is_some());
            let Some(b) = self.buildings.get_mut(id) else { continue };
            if b.burning > 0 {
                if w.kind == WalkerKind::Watchman {
                    b.burning = 0;
                    b.fire = 0;
                    self.event(Some(w.tile), EventKind::FireOut);
                }
                continue;
            }
            match w.kind {
                WalkerKind::Watchman => {
                    b.fire = 0;
                    if tomb {
                        b.progress = 0;
                    }
                    if let Some(h) = &mut b.house {
                        h.crime = 0;
                    }
                    w.served += 1;
                    continue;
                }
                WalkerKind::Mason => {
                    b.damage = 0;
                    w.served += 1;
                    continue;
                }
                _ => {}
            }
            if b.house.as_ref().is_none_or(|h| h.people == 0) {
                continue;
            }
            let h = b.house.as_mut().unwrap();
            w.served += 1;
            match w.kind {
                WalkerKind::Priest => h.services[Service::Faith.i()] = memory,
                WalkerKind::Musician => h.services[Service::Music.i()] = memory,
                WalkerKind::Scribe => h.services[Service::Letters.i()] = memory,
                WalkerKind::Athlete => h.services[Service::Games.i()] = memory,
                WalkerKind::Host => h.services[Service::Feast.i()] = memory,
                WalkerKind::Healer => {
                    h.services[Service::Healer.i()] = memory;
                    h.sickness = 0;
                }
                WalkerKind::TaxClerk => {
                    // A well-ruled city pays more readily.
                    let m = h.tax_due / 100;
                    if m > 0 {
                        h.tax_due -= m * 100;
                        self.city.money += m;
                        self.city.this_year.taxes += m;
                        self.city.all_time.taxes += m;
                        self.event(Some(w.tile), EventKind::TaxPaid { money: m });
                    }
                }
                WalkerKind::WaterCarrier => {
                    // Refill the jars used since the last visit.
                    let days = (memory - h.services[Service::Sweet.i()]) as i32;
                    let jars = (h.people * defs.rules.water_use * days + 191) / 192;
                    let from = cisterns.get_or_insert_with(|| {
                        let Some(f) = w.home.and_then(|f| self.buildings.get(f)) else { return vec![] };
                        let Kind::Fountain { reach, .. } = defs.b(f.def).kind else { return vec![] };
                        self.cisterns_near(defs, f.at, f.size, reach).map(|c| c.0).collect()
                    });
                    let source = fullest(from.iter().filter_map(|c| Some((*c, self.buildings.get(*c)?))));
                    if let Some(c) = source.and_then(|c| self.buildings.get_mut(c))
                        && c.water >= jars
                    {
                        c.water -= jars;
                        let h = self.buildings.get_mut(id).unwrap().house.as_mut().unwrap();
                        h.services[Service::Sweet.i()] = memory;
                    } else {
                        w.served -= 1;
                    }
                }
                WalkerKind::Seller | WalkerKind::Merchant => self.sell(defs, w, id),
                _ => {}
            }
        }
    }

    /// The seller tops up a house: half a year of food, and the wares it wants.
    pub(super) fn sell(&mut self, defs: &Defs, w: &Walker, house: Id) {
        let great = |h: &House| defs.tiers[h.tier as usize].elite;
        // The merchant calls at the great houses alone.
        let served = self.buildings.get(house).and_then(|b| b.house.as_ref()).is_some_and(great);
        if w.kind == WalkerKind::Merchant && !served {
            return;
        }
        let Some(mut shop) = w.home.and_then(|h| self.buildings.take(h)) else { return };
        let b = self.buildings.get_mut(house).unwrap();
        let h = b.house.as_mut().unwrap();
        let foods = Good::ALL.iter().filter(|g| g.is_food() && shop.stock[g.i()] > 0).count().max(1) as i32;
        let want = &defs.tiers[defs.next_tier(h.tier).unwrap_or(h.tier) as usize].goods;
        for g in Good::ALL {
            let target = if g.is_food() {
                (h.people * defs.rules.food_use / 2 / foods).max(4)
            } else if want.contains(g) {
                h.people * defs.rules.goods_use / 2 + 2
            } else {
                continue;
            };
            let n = (target - h.stock[g.i()]).clamp(0, shop.stock[g.i()]);
            h.stock[g.i()] += n;
            shop.stock[g.i()] -= n;
        }
        // Where there is little of one kind, more of another fills the larder.
        let foods = || Good::ALL.iter().filter(|g| g.is_food()).map(|g| g.i());
        let mut room = h.people * defs.rules.food_use / 2 - foods().map(|g| h.stock[g]).sum::<i32>();
        for g in foods() {
            let n = room.clamp(0, shop.stock[g]);
            h.stock[g] += n;
            shop.stock[g] -= n;
            room -= n;
        }
        self.buildings.put(w.home.unwrap(), shop);
    }
}
