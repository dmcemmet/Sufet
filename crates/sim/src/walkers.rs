//! Walkers. Roamers follow the rule in the design document: at a junction,
//! take the exit this building used least recently. Everyone else follows a
//! planned path to a target.
use crate::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const TICKS_PER_TILE: u8 = 10;
const VESSEL_TICKS: u8 = 7;
/// Houses this close to a passing walker are served.
pub const SERVICE_RADIUS: i32 = 2;
/// Ticks a building rests between patrols when fully staffed.
const REST: i32 = 80;
const FULL_CART: i32 = 100;
const DONKEY: i32 = 400;
/// Porters that one dock keeps on the road.
const PORTERS: usize = 3;
/// How long trained performers appear at one place.
pub const TROUPE_DAYS: u16 = 96;
/// How far woodcutters go for a tree.
const WOODS: i32 = 9;
/// Boats go to the nearest shoals and woodcutters to the nearest trees, as many as these, in turn.
const GROUNDS: usize = 3;
const TREES: usize = 12;
/// Ticks before a crew that found nothing within reach looks again: four days.
const LOOK_AGAIN: u16 = 160;
/// How far out the water boats row.
const SPRING: u16 = 6;
/// Units in one storehouse bay.
pub const BAY: i32 = 400;

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Job {
    /// Patrolling, with this many tiles left before turning home.
    Roam {
        left: u16,
    },
    Home,
    Deliver {
        to: Id,
    },
    Fetch {
        from: Id,
        good: Good,
        units: i32,
    },
    Settle {
        house: Id,
        people: i32,
    },
    Leave,
    FightFire {
        at: Id,
    },
    GoGather {
        to: Pos,
    },
    BringHome,
    /// A trained performer on the way to a place of performance.
    Perform {
        at: Id,
    },
    /// Walking in a procession to a place in the square, and standing there.
    Revel {
        square: Id,
        stand: Pos,
        arrived: bool,
    },
    /// Somebody from a house on the way to a well, a stall or an altar.
    Errand {
        to: Id,
        back: bool,
        laden: bool,
    },
    ShipIn,
    CaravanIn,
    /// Trading at the dock or a storehouse.
    Barter {
        ticks: u16,
        loads: i32,
        money: i32,
    },
    ShipOut,
    /// A warship at anchor, or on the way there.
    Moor {
        at: Pos,
    },
    /// A soldier's place in the line.
    Stand {
        at: Pos,
    },
    Raid {
        target: Option<Id>,
        sacked: u8,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Walker {
    pub kind: WalkerKind,
    pub home: Option<Id>,
    pub tile: Pos,
    pub next: Pos,
    /// Ticks spent between `tile` and `next`.
    pub prog: u8,
    pub came_from: Pos,
    /// Remaining steps, last first.
    pub path: Vec<Pos>,
    pub job: Job,
    pub cargo: Option<(Good, i32)>,
    pub wait: u16,
    pub name: u16,
    pub born: u64,
    /// Houses served on this trip.
    pub served: u16,
    pub facing: u8,
    /// Whose goods a merchant carries: an index into the partners.
    pub partner: Option<u8>,
    pub company: Option<u16>,
    pub health: i16,
    /// Where a fighter is striking or shooting.
    pub aim: Option<Pos>,
}
impl Walker {
    pub fn ticks_per_tile(&self) -> u8 {
        if self.kind.is_vessel() { VESSEL_TICKS } else { TICKS_PER_TILE }
    }
    pub fn full_name(&self) -> &'static str {
        const M: [&str; 16] = [
            "Hanno",
            "Abdmelqart",
            "Bodashtart",
            "Eshmunazar",
            "Ahiram",
            "Gisco",
            "Mattan",
            "Baalyaton",
            "Hamilcar",
            "Adonibaal",
            "Yehimilk",
            "Zakarbaal",
            "Milkyaton",
            "Shafat",
            "Azrubaal",
            "Bomilcar",
        ];
        const F: [&str; 8] =
            ["Arishat", "Batbaal", "Elishat", "Amotmilk", "Hannibaal's daughter", "Muttunbaal", "Shiptan", "Yzebel"];
        let n = self.name as usize;
        if self.is_woman() { F[n % F.len()] } else { M[n % M.len()] }
    }
    pub fn is_woman(&self) -> bool {
        match self.kind {
            WalkerKind::Priest | WalkerKind::Seller | WalkerKind::WaterCarrier => true,
            // Women fetch the water.
            WalkerKind::Citizen => self.name % 3 != 1 || matches!(self.job, Job::Errand { laden: true, .. }),
            _ => false,
        }
    }
}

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
fn space(defs: &Defs, b: &Building, g: Good) -> i32 {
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

struct Yard {
    stock: Goods,
    promised: Goods,
    orders: [Order; Good::N],
}

/// Pick a roamer's next tile and remember the choice.
fn choose_exit(
    map: &TileMap,
    memory: &mut BTreeMap<Pos, [u32; 4]>,
    clock: &mut u32,
    at: Pos,
    came_from: Pos,
) -> Option<Pos> {
    let open = |d: usize| {
        let p = at.step(DIRS4[d]);
        map.is_road(p) && !map.gate[map.i(p)]
    };
    let back = DIRS4.iter().position(|d| at.step(*d) == came_from);
    let exits: Vec<usize> = (0..4).filter(|d| open(*d) && Some(*d) != back).collect();
    let pick = match exits[..] {
        // Dead end: turn round.
        [] => back.filter(|d| map.is_road(at.step(DIRS4[*d])))?,
        [only] => only,
        _ => {
            let used = memory.entry(at).or_default();
            let d = *exits.iter().min_by_key(|d| used[**d])?;
            *clock += 1;
            used[d] = *clock;
            d
        }
    };
    Some(at.step(DIRS4[pick]))
}

impl World {
    /// The next `count` patrols of a service building, as the player preview.
    pub fn preview_patrols(&self, defs: &Defs, id: Id, count: usize) -> Vec<Vec<Pos>> {
        let Some(b) = self.buildings.get(id) else { return vec![] };
        let (Some((_, range)), Some(door)) = (roamer_of(defs.b(b.def)), b.door) else { return vec![] };
        let (mut memory, mut clock) = (b.memory.clone(), b.memory_clock);
        (0..count)
            .map(|_| {
                let (mut at, mut from) = (door, door);
                let mut v = vec![at];
                for _ in 0..range {
                    let Some(n) = choose_exit(&self.map, &mut memory, &mut clock, at, from) else { break };
                    from = at;
                    at = n;
                    v.push(at);
                }
                v
            })
            .collect()
    }

    pub(crate) fn spawn(&mut self, kind: WalkerKind, home: Option<Id>, at: Pos, job: Job) -> Id {
        let name = self.rng.below(1024) as u16;
        self.enter(kind, home, at, job, name)
    }
    pub(crate) fn enter(&mut self, kind: WalkerKind, home: Option<Id>, at: Pos, job: Job, name: u16) -> Id {
        self.walkers.insert(Walker {
            kind,
            home,
            tile: at,
            next: at,
            prog: 0,
            came_from: at,
            path: vec![],
            job,
            cargo: None,
            wait: 0,
            name,
            born: self.tick,
            served: 0,
            facing: 0,
            partner: None,
            company: None,
            health: 0,
            aim: None,
        })
    }

    pub(crate) fn spawn_emigrants(&mut self, at: Pos, size: i16) {
        if let Some(p) = (1..4).flat_map(|r| ring(at, size, r)).find(|p| self.map.is_open(*p)) {
            self.spawn(WalkerKind::Emigrant, None, p, Job::Leave);
        }
    }

    pub(crate) fn move_walkers(&mut self, defs: &Defs) {
        let mut party = Party::default();
        for id in self.walkers.ids() {
            let Some(mut w) = self.walkers.take(id) else { continue };
            let keep = match self.sets_out(&w) {
                Some(goal) => {
                    let way = party.way(self, &w, goal);
                    let known = way.is_some();
                    w.path = way.unwrap_or_default();
                    known
                }
                None => self.act(defs, &mut w),
            };
            self.walkers.put(id, w);
            if !keep {
                self.dismiss(defs, id);
            }
        }
    }

    /// Where newcomers are bound who have yet to look for the way to their plot.
    fn sets_out(&self, w: &Walker) -> Option<Pos> {
        let still = w.path.is_empty() && w.wait == 0 && w.next == w.tile;
        if still && matches!(w.job, Job::Settle { .. }) { self.goal(w).filter(|g| *g != w.tile) } else { None }
    }

    /// Remove a walker and settle whatever it had promised or carried.
    pub(crate) fn dismiss(&mut self, defs: &Defs, id: Id) {
        let Some(w) = self.walkers.remove(id) else { return };
        let units = w.cargo.map_or(0, |c| c.1);
        match (&w.job, w.cargo) {
            (Job::Deliver { to }, Some((g, _))) => {
                if let Some(b) = self.buildings.get_mut(*to) {
                    b.incoming[g.i()] -= units;
                }
            }
            (Job::Fetch { from, good, units }, _) => {
                if let Some(b) = self.buildings.get_mut(*from) {
                    b.promised[good.i()] -= units;
                }
            }
            (Job::Settle { house, people }, _) => {
                if let Some(h) = self.buildings.get_mut(*house).and_then(|b| b.house.as_mut()) {
                    h.incoming -= people;
                }
            }
            _ => {}
        }
        self.release_shelf(defs, &w);
        let home = w.home.and_then(|h| self.buildings.get_mut(h));
        if let Some((g, n)) = w.cargo {
            // Goods go back where they came from. What finds no place is booked as lost.
            let back = home.as_ref().map_or(0, |b| n.min(space(defs, b, g)));
            if let Some(b) = home {
                b.stock[g.i()] += back;
            }
            self.city.lost[g.i()] += n - back;
        }
        if let Some(b) = w.home.and_then(|h| self.buildings.get_mut(h)) {
            if b.roamer == Some(id) {
                b.roamer = None;
            }
            if b.relief == Some(id) {
                b.relief = None;
            }
            if b.courier == Some(id) {
                b.courier = None;
            }
        }
    }

    /// A store's own donkey has shelf space reserved at home from the start.
    fn release_shelf(&mut self, defs: &Defs, w: &Walker) {
        if w.kind != WalkerKind::Buyer {
            return;
        }
        let promise = match w.job {
            Job::Fetch { good, units, .. } => Some((good, units)),
            _ => w.cargo,
        };
        if let (Some((g, n)), Some(b)) = (promise, w.home.and_then(|h| self.buildings.get_mut(h)))
            && let Kind::Store { .. } = defs.b(b.def).kind
        {
            b.incoming[g.i()] -= n;
        }
    }

    fn passable(&self, w: &Walker, p: Pos) -> bool {
        match w.job {
            _ if w.kind.is_vessel() => self.map.is_sailable(p),
            Job::Revel { square, .. } => self.map.is_way(p) || self.map.building_at(p) == Some(square),
            Job::Raid { .. } => self.map.is_undefended(p),
            Job::Settle { .. } | Job::Leave | Job::FightFire { .. } | Job::CaravanIn | Job::Stand { .. } => {
                self.map.is_open(p) || self.map.is_crossing(p)
            }
            Job::Home if w.kind.is_soldier() => self.map.is_open(p) || self.map.is_crossing(p),
            Job::GoGather { .. } | Job::BringHome => self.map.is_open(p),
            // A watchman coming back from a fire may start off the road.
            Job::Home if w.kind == WalkerKind::Watchman => self.map.is_open(p) || self.map.is_crossing(p),
            _ => self.map.is_way(p),
        }
    }

    fn goal(&self, w: &Walker) -> Option<Pos> {
        let door = |id: Id| self.buildings.get(id).and_then(|b| b.door);
        match w.job {
            Job::Roam { .. } => None,
            Job::Deliver { to } | Job::Errand { to, back: false, .. } => door(to),
            Job::Home | Job::Errand { .. } => door(w.home?),
            Job::Fetch { from, .. } => door(from),
            Job::Settle { house, .. } => self.buildings.get(house).and_then(|b| self.doorstep(b)),
            Job::Leave => Some(self.waiting_ship(w).unwrap_or(self.map.land_entry)),
            Job::FightFire { at } => {
                let b = self.buildings.get(at)?;
                ring(b.at, b.size, 1).into_iter().filter(|p| self.map.is_open(*p)).min_by_key(|p| p.dist(w.tile))
            }
            Job::GoGather { to } => Some(to),
            Job::BringHome if !w.kind.is_vessel() => door(w.home?),
            Job::BringHome | Job::ShipIn => self.berth(w.home?),
            Job::Perform { at } => door(at),
            Job::CaravanIn => door(w.home?),
            Job::Revel { stand, .. } => Some(stand),
            Job::Stand { at } | Job::Moor { at } => Some(at),
            Job::Barter { .. } | Job::Raid { .. } => None,
            Job::ShipOut => Some(self.map.sea_entry),
        }
    }
    /// The water tile where a boat ties up beside a shore building.
    pub fn berth(&self, id: Id) -> Option<Pos> {
        let b = self.buildings.get(id)?;
        ring(b.at, b.size, 1).into_iter().find(|p| self.map.is_sailable(*p))
    }

    fn plan_path(&self, w: &mut Walker) -> bool {
        let Some(goal) = self.goal(w) else { return false };
        let diagonal = w.kind.is_vessel()
            || w.kind.is_soldier()
            || matches!(
                w.job,
                Job::Settle { .. }
                    | Job::Leave
                    | Job::FightFire { .. }
                    | Job::CaravanIn
                    | Job::Raid { .. }
                    | Job::GoGather { .. }
                    | Job::BringHome
            );
        match self.map.route(w.tile, goal, diagonal, |p| self.passable(w, p)) {
            Some(p) => {
                w.path = p;
                true
            }
            None => false,
        }
    }

    /// Where newcomers go in: beside the wall that faces the door on the street,
    /// or in the street itself when something stands between.
    fn doorstep(&self, b: &Building) -> Option<Pos> {
        let door = b.door?;
        let beside = |p: &Pos| self.map.is_open(*p) && (p.x - door.x).abs() + (p.y - door.y).abs() <= 1;
        Some(ring(b.at, b.size, 1).into_iter().filter(beside).min_by_key(|p| p.dist(door)).unwrap_or(door))
    }

    pub(crate) fn go(&self, w: &mut Walker, job: Job) -> bool {
        w.job = job;
        w.path.clear();
        self.plan_path(w)
    }

    /// Returns false when the walker is finished.
    fn act(&mut self, defs: &Defs, w: &mut Walker) -> bool {
        if w.wait > 0 {
            w.wait -= 1;
            return true;
        }
        if w.next != w.tile {
            w.prog += 1;
            if w.prog < w.ticks_per_tile() {
                return true;
            }
            w.came_from = w.tile;
            w.tile = w.next;
            w.prog = 0;
            if w.kind.is_roamer() && !matches!(w.job, Job::FightFire { .. }) {
                self.serve(defs, w);
            }
        }
        if let Some(keep) = self.fight(defs, w) {
            return keep;
        }
        if let Job::Roam { left } = w.job {
            let next = if left == 0 {
                None
            } else {
                w.home
                    .and_then(|h| self.buildings.get_mut(h))
                    .and_then(|b| choose_exit(&self.map, &mut b.memory, &mut b.memory_clock, w.tile, w.came_from))
            };
            return match next {
                Some(n) => {
                    w.job = Job::Roam { left: left - 1 };
                    self.face(w, n);
                    true
                }
                None => self.go(w, Job::Home),
            };
        }
        if let Some(n) = w.path.pop() {
            if self.passable(w, n) {
                self.face(w, n);
                return true;
            }
            // The way is gone: look for another, else give up and go home.
            if self.plan_path(w) {
                return true;
            }
            return self.give_up(defs, w);
        }
        if self.goal(w).is_some_and(|g| g != w.tile) {
            return self.plan_path(w) || self.give_up(defs, w);
        }
        self.reached(defs, w)
    }

    pub(crate) fn face(&self, w: &mut Walker, n: Pos) {
        w.next = n;
        let d = ((n.x - w.tile.x).signum(), (n.y - w.tile.y).signum());
        if let Some(f) = DIRS8.iter().position(|e| *e == d) {
            w.facing = f as u8;
        }
    }

    /// The target is unreachable. Release promises, then return home or vanish.
    fn give_up(&mut self, defs: &Defs, w: &mut Walker) -> bool {
        match w.job.clone() {
            Job::Deliver { to } => {
                if let Some((g, n)) = w.cargo {
                    if let Some(b) = self.buildings.get_mut(to) {
                        b.incoming[g.i()] -= n;
                    }
                    w.job = Job::Home;
                    if let Some(to) = self.destination_for(defs, w.tile, g, n, w.home) {
                        self.buildings.get_mut(to).unwrap().incoming[g.i()] += n;
                        return self.go(w, Job::Deliver { to });
                    }
                }
                self.go(w, Job::Home)
            }
            Job::Fetch { from, good, units } => {
                self.release_shelf(defs, w);
                if let Some(b) = self.buildings.get_mut(from) {
                    b.promised[good.i()] -= units;
                }
                self.go(w, Job::Home)
            }
            Job::FightFire { .. } => self.go(w, Job::Home),
            _ => false,
        }
    }

    fn reached(&mut self, defs: &Defs, w: &mut Walker) -> bool {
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
    fn move_in(&mut self, defs: &Defs, w: &mut Walker, house: Id, people: i32) -> bool {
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
    fn douse(&mut self, w: &mut Walker, at: Id) -> bool {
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
    fn bring_home(&mut self, defs: &Defs, w: &mut Walker) -> bool {
        let Some(id) = w.home else { return false };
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
    fn serve(&mut self, defs: &Defs, w: &mut Walker) {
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
                WalkerKind::Seller => self.sell(defs, w, id),
                _ => {}
            }
        }
    }

    /// The seller tops up a house: half a year of food, and the wares it wants.
    fn sell(&mut self, defs: &Defs, w: &Walker, house: Id) {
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
        self.buildings.put(w.home.unwrap(), shop);
    }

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
            let (rest, roaming, carrying) = (b.rest, b.roamer.is_some(), b.courier.is_some());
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
            let busy = if d.kind == Kind::Dock { self.porters(id).count() >= PORTERS } else { carrying };
            if !busy && (self.tick + id.idx as u64 * 5).is_multiple_of(20) {
                self.send_courier(defs, id);
            }
        }
    }

    fn porters(&self, dock: Id) -> impl Iterator<Item = &Walker> {
        let carries = |w: &Walker| matches!(w.kind, WalkerKind::Porter | WalkerKind::Cart);
        self.walkers.iter().map(|w| w.1).filter(move |w| w.home == Some(dock) && carries(w))
    }

    fn call_watchmen(&mut self, defs: &Defs) {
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
    fn runs_low(&self, defs: &Defs, b: &Building, g: Good) -> bool {
        match defs.b(b.def).kind {
            Kind::Producer { .. } | Kind::Mint { .. } => b.stock[g.i()] + b.incoming[g.i()] < 200,
            Kind::Store { .. } => false,
            _ => true,
        }
    }

    /// Where a cart should take goods: a workshop running low, else the nearest store.
    fn destination_for(&self, defs: &Defs, from: Pos, g: Good, units: i32, not: Option<Id>) -> Option<Id> {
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
    fn source_of(&self, defs: &Defs, from: Pos, g: Good, not: Id) -> Option<(Id, i32)> {
        let store = self.buildings.get(not).is_some_and(|b| matches!(defs.b(b.def).kind, Kind::Store { .. }));
        let stores: Vec<(Pos, Id, i32)> = self
            .buildings
            .iter()
            .filter(|(i, b)| *i != not && matches!(defs.b(b.def).kind, Kind::Store { .. }) && self.staffed(defs, b))
            // Never tug goods to and fro between two stores that both fetch.
            .filter(|(_, b)| !store || b.orders[g.i()] != Order::Fetch)
            .filter_map(|(id, b)| {
                let free = b.stock[g.i()] - b.promised[g.i()];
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
    /// Boats go to the nearest shoals in turn.
    fn go_fishing(&mut self, id: Id) {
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
        if !grounds.is_empty() {
            let to = grounds[n as usize % grounds.len()].1;
            let w = self.spawn(WalkerKind::FishingBoat, Some(id), berth, Job::GoGather { to });
            let b = self.buildings.get_mut(id).unwrap();
            b.roamer = Some(w);
            b.patrols += 1;
        } else {
            self.buildings.get_mut(id).unwrap().rest = LOOK_AGAIN;
        }
    }
    /// A water boat goes to the spring.
    fn go_to_spring(&mut self, id: Id) {
        // The spring rises in the sea, a short pull from the shore.
        let Some(berth) = self.berth(id) else { return };
        let flood = self.map.flood_until(berth, true, |p| self.map.is_sailable(p), |_, d| d >= SPRING);
        let spring = area(&self.map, berth, 1, SPRING as i32)
            .filter_map(|p| Some((flood.dist(&self.map, p).filter(|d| *d <= SPRING)?, p)))
            .max_by_key(|s| (s.0, std::cmp::Reverse(s.1)));
        if let Some((_, to)) = spring {
            let w = self.spawn(WalkerKind::WaterBoat, Some(id), berth, Job::GoGather { to });
            self.buildings.get_mut(id).unwrap().roamer = Some(w);
        } else {
            self.buildings.get_mut(id).unwrap().rest = LOOK_AGAIN;
        }
    }
    /// A woodcutter goes to the next tree.
    fn go_to_woods(&mut self, id: Id, door: Pos) {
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
        if !trees.is_empty() {
            let to = trees[b.patrols as usize % trees.len()].1;
            let w = self.spawn(WalkerKind::Woodcutter, Some(id), door, Job::GoGather { to });
            let b = self.buildings.get_mut(id).unwrap();
            b.roamer = Some(w);
            b.patrols += 1;
        } else {
            self.buildings.get_mut(id).unwrap().rest = LOOK_AGAIN;
        }
    }

    fn send_courier(&mut self, defs: &Defs, id: Id) {
        let b = self.buildings.get(id).unwrap();
        let door = b.door.unwrap();
        let d = defs.b(b.def);
        match &d.kind {
            // Nobody puts out in a storm, or under the eyes of an enemy.
            Kind::Producer { boat: true, .. } | Kind::Cistern { boats: 1.., .. } if self.port_closed() => {}
            Kind::Producer { boat, .. } if *boat && b.rest == 0 && b.roamer.is_none() => self.go_fishing(id),
            Kind::Cistern { boats: 1.., .. } if b.rest == 0 && b.roamer.is_none() => self.go_to_spring(id),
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
                    if b.orders[g.i()] == Order::Fetch
                        && self.room(defs, self.buildings.get(id).unwrap(), *g) >= DONKEY
                        && b.stock[g.i()] <= BAY
                        && self.send_buyer(defs, id, door, *g, 0)
                    {
                        return;
                    }
                }
            }
            Kind::Bazaar { .. } => {
                // Fetch whatever is shortest, food first when equal.
                let mut wanted: Vec<(i32, Good)> = Good::ALL
                    .iter()
                    .filter(|g| defs.is_household(**g))
                    .map(|g| (b.stock[g.i()], *g))
                    .filter(|(n, _)| *n < 400)
                    .collect();
                wanted.sort();
                for (_, g) in wanted {
                    if self.send_buyer(defs, id, door, g, 0) {
                        return;
                    }
                }
            }
            Kind::Dock => {
                // Landed cargo, or goods no longer for sale, go to a store.
                let mut wanted: Vec<(i32, Good)> = vec![];
                for g in Good::ALL.iter().copied() {
                    let have = b.stock[g.i()];
                    let offers = self.offers(defs, g, true, Some(true));
                    if self.city.trade[g.i()] == Trade::Export && !offers.is_empty() {
                        if offers.iter().any(|o| o.2 > 0) {
                            wanted.push((have, g));
                        }
                    } else if have > 0 && self.send_cart(defs, id, door, g, have.min(DONKEY)) {
                        return;
                    }
                }
                // Then whatever there is least of on the quay, with what is on its way.
                for w in self.porters(id) {
                    if let Job::Fetch { good, units, .. } = w.job {
                        wanted.iter_mut().filter(|x| x.1 == good).for_each(|x| x.0 += units);
                    } else if let Some((good, units)) = w.cargo.filter(|_| w.kind == WalkerKind::Porter) {
                        wanted.iter_mut().filter(|x| x.1 == good).for_each(|x| x.0 += units);
                    }
                }
                wanted.sort();
                for (have, g) in wanted {
                    let most = defs.rules.ship_loads * LOAD;
                    if have < most && self.send_buyer(defs, id, door, g, self.city.level[g.i()]) {
                        return;
                    }
                }
            }
            _ => {}
        }
    }

    fn send_cart(&mut self, defs: &Defs, id: Id, door: Pos, g: Good, n: i32) -> bool {
        let Some(to) = self.destination_for(defs, door, g, n, Some(id)) else { return false };
        let w = self.spawn(WalkerKind::Cart, Some(id), door, Job::Deliver { to });
        self.walkers.get_mut(w).unwrap().cargo = Some((g, n));
        self.buildings.get_mut(to).unwrap().incoming[g.i()] += n;
        let b = self.buildings.get_mut(id).unwrap();
        b.stock[g.i()] -= n;
        b.courier = Some(w);
        true
    }
    fn send_buyer(&mut self, defs: &Defs, id: Id, door: Pos, good: Good, keep: i32) -> bool {
        let Some((from, free)) = self.source_of(defs, door, good, id) else { return false };
        let promised: i32 = self.buildings.iter().map(|(_, b)| b.promised[good.i()]).sum();
        let units = free.min(DONKEY).min(self.stored(defs, good) - promised - keep);
        // The dock works in whole loads.
        let dock = matches!(defs.b(self.buildings.get(id).unwrap().def).kind, Kind::Dock);
        let units = if dock { units / LOAD * LOAD } else { units };
        if units <= 0 {
            return false;
        }
        let kind = if dock { WalkerKind::Porter } else { WalkerKind::Buyer };
        if let Kind::Store { .. } = defs.b(self.buildings.get(id).unwrap().def).kind {
            // Reserve the space so that nobody else fills it meanwhile.
            self.buildings.get_mut(id).unwrap().incoming[good.i()] += units;
        }
        let w = self.spawn(kind, Some(id), door, Job::Fetch { from, good, units });
        self.buildings.get_mut(from).unwrap().promised[good.i()] += units;
        self.buildings.get_mut(id).unwrap().courier = Some(w);
        true
    }
}

/// Newcomers arrive many at a time in one place, so from the second on they
/// share one search of the land.
#[derive(Default)]
struct Party {
    from: Option<Pos>,
    land: Option<Flood>,
}
impl Party {
    fn way(&mut self, world: &World, w: &Walker, goal: Pos) -> Option<Vec<Pos>> {
        let pass = |p| world.passable(w, p);
        if self.from != Some(w.tile) {
            *self = Party { from: Some(w.tile), land: None };
            return world.map.route(w.tile, goal, true, pass);
        }
        self.land.get_or_insert_with(|| world.map.flood(w.tile, true, pass)).path(&world.map, goal)
    }
}

/// The patrolling walker a building sends out, and how far it goes.
pub fn roamer_of(d: &BuildingDef) -> Option<(WalkerKind, u16)> {
    Some(match d.kind {
        Kind::Fountain { range, .. } => (WalkerKind::WaterCarrier, range),
        Kind::Service { walker, range, .. } => (walker, range),
        Kind::Temple { range, .. } => (WalkerKind::Priest, range),
        Kind::Watch { range } => (WalkerKind::Watchman, range),
        Kind::Mason { range } => (WalkerKind::Mason, range),
        Kind::Tax { range } => (WalkerKind::TaxClerk, range),
        Kind::Bazaar { range } => (WalkerKind::Seller, range),
        _ => return None,
    })
}
/// Worker-days, scaled by yearly output, that make one unit.
pub(crate) fn work_per_unit(d: &BuildingDef) -> i32 {
    DAYS_PER_YEAR as i32 * d.workers.max(1)
}
