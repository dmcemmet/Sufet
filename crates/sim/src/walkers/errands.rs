//! Who is sent out, for what, and where to.
use super::*;

impl World {
    pub(crate) fn staffed(&self, defs: &Defs, b: &Building) -> bool {
        let need = self.posts(defs, b);
        !b.closed && b.burning == 0 && b.door.is_some() && b.workers * 4 >= need && (need == 0 || b.workers > 0)
    }

    /// Send out new patrols, couriers, boats and firefighters.
    pub(crate) fn dispatch(&mut self, defs: &Defs) {
        if self.tick.is_multiple_of(8) {
            self.call_watchmen(defs);
        }
        for id in self.buildings.ids() {
            let b = self.buildings.get_mut(id).unwrap();
            b.rest = b.rest.saturating_sub(1);
            let (rest, roaming) = (b.rest, b.roamer.is_some());
            let b = self.buildings.get(id).unwrap();
            if !self.staffed(defs, b) {
                continue;
            }
            let d = defs.b(b.def);
            let idle = matches!(d.kind, Kind::Service { trained: true, .. }) && b.troupe == 0;
            // With all its workers, a building keeps two on the road, half a round apart.
            let relief = roaming && b.relief.is_none() && b.workers >= d.workers;
            if let (0, true, Some((kind, range)), Some(door)) =
                (rest, !idle && (!roaming || relief), roamer_of(d), b.door)
            {
                let w = self.spawn(kind, Some(id), door, Job::Roam { left: range });
                let b = self.buildings.get_mut(id).unwrap();
                *(if relief { &mut b.relief } else { &mut b.roamer }) = Some(w);
                b.rest = range * TICKS_PER_TILE as u16;
                b.patrols += 1;
                // Serve the doorstep too.
                let mut walker = self.walkers.take(w).unwrap();
                self.serve(defs, &mut walker);
                self.walkers.put(w, walker);
            }
            let b = self.buildings.get(id).unwrap();
            let busy = match d.kind {
                Kind::Dock { .. } => self.porters(id).count() >= PORTERS,
                Kind::Bazaar { .. } => b.courier.is_some() && b.shopper.is_some(),
                _ => b.courier.is_some(),
            };
            if !busy && (self.tick + id.idx as u64 * 5).is_multiple_of(20) {
                self.send_courier(defs, id);
            }
        }
    }

    pub(crate) fn porters(&self, dock: Id) -> impl Iterator<Item = &Walker> {
        let carries = |w: &Walker| matches!(w.kind, WalkerKind::Porter | WalkerKind::Cart);
        self.walkers.iter().map(|w| w.1).filter(move |w| w.home == Some(dock) && carries(w))
    }

    pub(super) fn call_watchmen(&mut self, defs: &Defs) {
        let fires: Vec<(Id, Pos)> =
            self.buildings.iter().filter(|(_, b)| b.burning > 0).map(|(i, b)| (i, b.at)).collect();
        for (fire, at) in fires {
            let going = |w: &Walker| matches!(w.job, Job::FightFire { at } if at == fire);
            if self.walkers.iter().any(|(_, w)| going(w)) {
                continue;
            }
            // The nearest staffed watch-post whose watchman is not already at a fire.
            let post = self
                .buildings
                .iter()
                .filter(|(_, b)| matches!(defs.b(b.def).kind, Kind::Watch { .. }) && self.staffed(defs, b))
                .filter(|(_, b)| b.at.dist(at) <= 40)
                .filter(|(_, b)| {
                    b.roamer.and_then(|w| self.walkers.get(w)).is_none_or(|w| !matches!(w.job, Job::FightFire { .. }))
                })
                .min_by_key(|(i, b)| {
                    let from = b.roamer.and_then(|w| self.walkers.get(w)).map_or(b.at, |w| w.tile);
                    (from.dist(at), *i)
                })
                .map(|(i, b)| (i, b.roamer, b.door));
            let Some((post, roamer, Some(door))) = post else { continue };
            let id = roamer.unwrap_or_else(|| {
                let w = self.spawn(WalkerKind::Watchman, Some(post), door, Job::Home);
                self.buildings.get_mut(post).unwrap().roamer = Some(w);
                w
            });
            let mut w = self.walkers.take(id).unwrap();
            w.served = 0;
            // Finish the current step first, so that nobody jumps.
            let here = w.tile;
            w.tile = w.next;
            if !self.go(&mut w, Job::FightFire { at: fire }) {
                self.go(&mut w, Job::Home);
            }
            w.tile = here;
            self.walkers.put(id, w);
        }
    }

    /// A crew sets out to gather something, or waits a few days if there is nothing.
    fn crew_leaves(&mut self, id: Id, kind: WalkerKind, from: Pos, to: Option<Pos>) {
        let Some(to) = to else {
            self.buildings.get_mut(id).unwrap().rest = LOOK_AGAIN;
            return;
        };
        let w = self.spawn(kind, Some(id), from, Job::GoGather { to });
        let b = self.buildings.get_mut(id).unwrap();
        b.roamer = Some(w);
        b.patrols += 1;
    }
    /// Boats go to the nearest shoals in turn.
    pub(super) fn go_fishing(&mut self, id: Id) {
        // Boats use the roamer slot, so the quay's cart can go out too.
        let (Some(berth), n) = (self.berth(id), self.buildings.get(id).unwrap().patrols) else { return };
        let mut seen = 0;
        let flood = self.map.flood_until(
            berth,
            true,
            |p| self.map.is_sailable(p),
            |p, _| {
                seen += self.map.shoals.iter().filter(|s| **s == p).count();
                seen >= GROUNDS
            },
        );
        let mut grounds: Vec<(u16, Pos)> =
            self.map.shoals.iter().filter_map(|s| Some((flood.dist(&self.map, *s)?, *s))).collect();
        grounds.sort();
        grounds.truncate(GROUNDS);
        self.crew_leaves(
            id,
            WalkerKind::FishingBoat,
            berth,
            grounds.get(n as usize % grounds.len().max(1)).map(|g| g.1),
        );
    }

    /// A water boat goes to the spring.
    pub(super) fn go_to_spring(&mut self, id: Id) {
        // The spring rises in the sea, a short pull from the shore.
        let Some(berth) = self.berth(id) else { return };
        let flood = self.map.flood_until(berth, true, |p| self.map.is_sailable(p), |_, d| d >= SPRING);
        let spring = area(&self.map, berth, 1, SPRING as i32)
            .filter_map(|p| Some((flood.dist(&self.map, p).filter(|d| *d <= SPRING)?, p)))
            .max_by_key(|s| (s.0, std::cmp::Reverse(s.1)));
        self.crew_leaves(id, WalkerKind::WaterBoat, berth, spring.map(|s| s.1));
    }

    /// A woodcutter goes to the next tree.
    pub(super) fn go_to_woods(&mut self, id: Id, door: Pos) {
        let b = self.buildings.get(id).unwrap();
        // Woodcutters take the trees in turn, nearest first. Woods grow back.
        let mut seen = 0;
        let flood = self.map.flood_until(
            door,
            true,
            |p| self.map.is_open(p),
            |p, _| {
                seen += (self.map.tree[self.map.i(p)] && dist_to_rect(p, b.at, b.size) <= WOODS) as usize;
                seen >= TREES
            },
        );
        let mut trees: Vec<(u16, Pos)> = area(&self.map, b.at, b.size, WOODS)
            .filter(|p| self.map.tree[self.map.i(*p)])
            .filter_map(|p| Some((flood.dist(&self.map, p)?, p)))
            .collect();
        trees.sort();
        trees.truncate(TREES);
        let next = trees.get(b.patrols as usize % trees.len().max(1)).map(|t| t.1);
        self.crew_leaves(id, WalkerKind::Woodcutter, door, next);
    }

    pub(super) fn send_courier(&mut self, defs: &Defs, id: Id) {
        let b = self.buildings.get(id).unwrap();
        let door = b.door.unwrap();
        let d = defs.b(b.def);
        let (food_waits, wares_wait) = (b.courier.is_none(), b.shopper.is_none());
        match &d.kind {
            // Nobody puts out in a storm, or under the eyes of an enemy.
            Kind::Producer { boat: true, .. } | Kind::Cistern { boats: 1.., .. } if self.port_closed() => {}
            Kind::Producer { boat, .. } if *boat && b.rest == 0 && b.roamer.is_none() => self.go_fishing(id),
            Kind::Cistern { boats: 1.., .. } if b.rest == 0 && b.roamer.is_none() => self.go_to_spring(id),
            // Nobody goes after a gazelle that there is no time to skin.
            Kind::Producer { hunt: true, .. } => {
                if b.rest == 0 && b.roamer.is_none() && b.progress >= LOAD * work_per_unit(d) {
                    self.go_hunting(id, door);
                }
            }
            Kind::Producer { .. } if d.gathers() && b.rest == 0 && b.roamer.is_none() => self.go_to_woods(id, door),
            _ => {}
        }
        // A copy of the stock, since sending someone changes the building.
        let b = {
            let b = self.buildings.get(id).unwrap();
            Yard { stock: b.stock, promised: b.promised, orders: b.orders }
        };
        match &d.kind {
            Kind::Producer { output: (g, _), .. } => {
                let have = b.stock[g.i()];
                // A harvest, and a landed catch, go by donkey; the rest by handcart.
                let n = if g.is_food() { have.min(DONKEY) } else { FULL_CART };
                if have >= FULL_CART.min(n) && n > 0 && (have >= FULL_CART || g.is_food()) {
                    self.send_cart(defs, id, door, *g, n);
                }
            }
            Kind::Store { .. } => {
                for g in Good::ALL {
                    let free = b.stock[g.i()] - b.promised[g.i()];
                    if free <= 0 {
                        continue;
                    }
                    // Heavy materials for the great works go four loads at a time.
                    let works = self.buildings.iter().filter(|(_, s)| {
                        matches!(defs.b(s.def).kind, Kind::Monument { .. } | Kind::Shipyard { .. })
                            && self.staffed(defs, s)
                    });
                    let bulk = works.map(|(_, s)| self.room(defs, s, *g)).max().unwrap_or(0);
                    let n = free.min(FULL_CART.max(bulk.min(DONKEY)));
                    let clearing = b.orders[g.i()] == Order::Empty;
                    let shop_waits = !g.is_food()
                        && self.buildings.iter().any(|(_, s)| {
                            self.room(defs, s, *g) >= n && self.runs_low(defs, s, *g) && self.staffed(defs, s)
                        });
                    if (clearing || shop_waits) && self.send_cart(defs, id, door, *g, n) {
                        return;
                    }
                }
                for g in Good::ALL {
                    let mine = self.buildings.get(id).unwrap();
                    // A whole load, or half of what may lie here when that is little.
                    let least = mine.most.get(g).map_or(DONKEY, |n| DONKEY.min(n / 2));
                    if b.orders[g.i()] == Order::Fetch
                        && self.room(defs, mine, *g) >= least
                        && b.stock[g.i()] <= BAY
                        && self.send_buyer(defs, id, door, *g, 0)
                    {
                        return;
                    }
                }
            }
            Kind::Bazaar { fine, .. } => {
                // One buyer goes for food and one for wares, each for what is shortest.
                let mut wanted: Vec<(i32, Good)> = self
                    .sold_at(defs, *fine)
                    .into_iter()
                    .filter(|(_, asked)| *asked)
                    .map(|(g, _)| (b.stock[g.i()], g))
                    .filter(|(n, _)| *n < STALL)
                    .collect();
                wanted.sort();
                // Nobody walks for a handful while there is a proper load of something else.
                for food in [food_waits.then_some(true), wares_wait.then_some(false)].into_iter().flatten() {
                    let list = || [LOAD / 2, 1].into_iter().flat_map(|n| wanted.iter().map(move |(_, g)| (n, *g)));
                    for (least, g) in list().filter(|(_, g)| g.is_food() == food) {
                        if self.stored(defs, g) >= least && self.send_buyer(defs, id, door, g, 0) {
                            break;
                        }
                    }
                }
            }
            Kind::Dock { capacity } => {
                // Landed cargo, or goods no longer for sale, go to a store.
                let held = self.on_quay(id);
                let mut wanted: Vec<(i32, Good)> = vec![];
                for g in Good::ALL.iter().copied() {
                    let have = b.stock[g.i()];
                    let offers = self.offers(defs, g, true, Some(true));
                    if self.city.trade[g.i()] == Trade::Export && !offers.is_empty() {
                        if offers.iter().any(|o| o.2 > 0) && self.may_trade(g) {
                            wanted.push((held[g.i()], g));
                        }
                    } else if have > 0 && self.send_cart(defs, id, door, g, have.min(DONKEY)) {
                        return;
                    }
                }
                // Then whatever there is least of on the quay, with what is on its way.
                wanted.sort();
                let most = self.quay_share(defs, *capacity);
                for (have, g) in wanted {
                    let room = self.quay_room(defs, id, g).min(most - have);
                    if room >= LOAD && self.send_buyer(defs, id, door, g, self.city.level[g.i()]) {
                        return;
                    }
                }
            }
            _ => {}
        }
    }

    pub(super) fn send_cart(&mut self, defs: &Defs, id: Id, door: Pos, g: Good, n: i32) -> bool {
        // All of it, or as many whole loads as somebody has room for.
        let fits = |n: i32| Some((n, self.destination_for(defs, door, g, n, Some(id))?));
        let part = (1..=(n - 1) / LOAD).rev().map(|loads| loads * LOAD);
        let Some((n, to)) = std::iter::once(n).chain(part).find_map(fits) else { return false };
        let w = self.spawn(WalkerKind::Cart, Some(id), door, Job::Deliver { to });
        self.walkers.get_mut(w).unwrap().cargo = Some((g, n));
        self.buildings.get_mut(to).unwrap().incoming[g.i()] += n;
        let b = self.buildings.get_mut(id).unwrap();
        b.stock[g.i()] -= n;
        b.courier = Some(w);
        true
    }

    pub(super) fn send_buyer(&mut self, defs: &Defs, id: Id, door: Pos, good: Good, keep: i32) -> bool {
        let Some((from, free)) = self.source_of(defs, door, good, id) else { return false };
        let promised: i32 = self.buildings.iter().map(|(_, b)| b.promised[good.i()]).sum();
        // A bazaar sells many goods and has two buyers, so a donkey of theirs is loaded twice as high as a cart.
        let bazaar = matches!(defs.b(self.buildings.get(id).unwrap().def).kind, Kind::Bazaar { .. });
        let load = if bazaar { 2 * DONKEY } else { DONKEY };
        let units = free.min(load).min(self.stored(defs, good) - promised - keep);
        // The dock works in whole loads.
        let dock = defs.b(self.buildings.get(id).unwrap().def).is_dock();
        // A store fetches no more than it is allowed to hold.
        let b = self.buildings.get(id).unwrap();
        let units = if defs.b(b.def).is_store() { units.min(self.room(defs, b, good)) } else { units };
        let units = if dock { units.min(self.quay_room(defs, id, good)) / LOAD * LOAD } else { units };
        if units <= 0 {
            return false;
        }
        let kind = if dock { WalkerKind::Porter } else { WalkerKind::Buyer };
        if defs.b(self.buildings.get(id).unwrap().def).is_store() {
            // Reserve the space so that nobody else fills it meanwhile.
            self.buildings.get_mut(id).unwrap().incoming[good.i()] += units;
        }
        let w = self.spawn(kind, Some(id), door, Job::Fetch { from, good, units });
        self.buildings.get_mut(from).unwrap().promised[good.i()] += units;
        let b = self.buildings.get_mut(id).unwrap();
        *(if bazaar && !good.is_food() { &mut b.shopper } else { &mut b.courier }) = Some(w);
        true
    }
}
