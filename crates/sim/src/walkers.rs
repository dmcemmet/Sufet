//! Walkers. Roamers follow the rule in the design document: at a junction,
//! take the exit this building used least recently. Everyone else follows a
//! planned path to a target.
use crate::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
mod arrivals;
mod errands;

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
    /// A hero out for a walk, or after a beast or a raider.
    Stroll {
        to: Pos,
    },
    Hunt {
        prey: Id,
    },
    /// A beast on its way to its lair, or asleep there until a tick.
    Lie {
        at: Pos,
        until: u64,
    },
    /// A beast on its way to a building.
    Prowl {
        target: Id,
        eaten: u8,
    },
    /// A hunter after one animal of a herd.
    Stalk {
        herd: u8,
        head: u8,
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
    pub(crate) fn look_at(&mut self, to: Pos) {
        self.facing = self.tile.facing(to).unwrap_or(self.facing);
    }
    pub fn full_name(&self) -> &'static str {
        // From inscriptions and ancient authors.
        const M: [&str; 60] = [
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
            "Abdeshmun",
            "Abdashtart",
            "Abibaal",
            "Abdtanit",
            "Abdosir",
            "Abdsaphon",
            "Abdshamash",
            "Abdsasom",
            "Hannibaal",
            "Himilco",
            "Maharbaal",
            "Mago",
            "Bodmelqart",
            "Bodeshmun",
            "Eshmunyaton",
            "Eshmunadon",
            "Eshmunhilles",
            "Eshmunshillek",
            "Tabnit",
            "Ittobaal",
            "Elibaal",
            "Shipitbaal",
            "Urimilk",
            "Ozbaal",
            "Ozmilk",
            "Paltibaal",
            "Germelqart",
            "Gerashtart",
            "Gersakun",
            "Pumayyaton",
            "Baalazor",
            "Baalshillek",
            "Baalhanno",
            "Yatonbaal",
            "Yadamilk",
            "Sakunyaton",
            "Reshephyaton",
            "Benhodesh",
            "Menahem",
            "Adherbaal",
            "Carthalo",
            "Barekbaal",
            "Akbor",
            "Arish",
        ];
        const F: [&str; 22] = [
            "Arishat",
            "Batbaal",
            "Elishat",
            "Amotmilk",
            "Muttunbaal",
            "Yzebel",
            "Amotbaal",
            "Amotashtart",
            "Amotmelqart",
            "Arishatbaal",
            "Batnaam",
            "Saphonbaal",
            "Hotmilkat",
            "Hotallat",
            "Gadnaam",
            "Immiashtart",
            "Akborat",
            "Shibbolet",
            "Barkat",
            "Zaybaqat",
            "Kabdat",
            "Naamat",
        ];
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

    /// Open ground beside a building, or a little way off.
    pub(crate) fn outside(&self, at: Pos, size: i16) -> Option<Pos> {
        (1..4).flat_map(|r| ring(at, size, r)).find(|p| self.map.is_open(*p))
    }
    pub(crate) fn spawn_emigrants(&mut self, at: Pos, size: i16) {
        if let Some(p) = self.outside(at, size) {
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
            if b.shopper == Some(id) {
                b.shopper = None;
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
            && defs.b(b.def).is_store()
        {
            b.incoming[g.i()] -= n;
        }
    }

    fn passable(&self, w: &Walker, p: Pos) -> bool {
        let across = self.map.is_open(p) || self.map.is_crossing(p);
        match w.job {
            _ if w.kind.is_vessel() => self.map.is_sailable(p),
            Job::Revel { square, .. } => self.map.is_way(p) || self.map.building_at(p) == Some(square),
            Job::Raid { .. } => self.map.is_undefended(p),
            Job::CaravanIn => self.map.is_road(p) || self.map.is_crossing(p),
            Job::Settle { .. }
            | Job::Leave
            | Job::FightFire { .. }
            | Job::Stand { .. }
            | Job::Hunt { .. }
            | Job::Lie { .. }
            | Job::Prowl { .. } => across,
            // A watchman coming back from a fire may start off the road.
            Job::Home if w.kind.is_soldier() || matches!(w.kind, WalkerKind::Hero | WalkerKind::Watchman) => across,
            Job::Stalk { .. } | Job::BringHome if w.kind == WalkerKind::Hunter => across,
            Job::GoGather { .. } | Job::BringHome => self.map.is_open(p),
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
            Job::Stroll { to } | Job::Lie { at: to, .. } => Some(to),
            Job::Hunt { prey } => self.walkers.get(prey).map(|p| p.tile),
            Job::Stalk { herd, head } => {
                self.wild.herds.get(herd as usize).and_then(|h| h.heads.get(head as usize)).map(|h| h.tile)
            }
            Job::Barter { .. } | Job::Raid { .. } | Job::Prowl { .. } => None,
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
            || matches!(w.kind, WalkerKind::Hero | WalkerKind::Beast)
            || matches!(
                w.job,
                Job::Settle { .. }
                    | Job::Leave
                    | Job::FightFire { .. }
                    | Job::Raid { .. }
                    | Job::GoGather { .. }
                    | Job::BringHome
                    | Job::Stalk { .. }
            );
        // A caravan goes home by the road, unless the road has been broken up.
        let laden = w.kind == WalkerKind::Caravan && w.job == Job::Leave;
        let road = |p| self.map.is_road(p) || self.map.is_crossing(p);
        let home = laden.then(|| self.map.route(w.tile, goal, false, road)).flatten();
        match home.or_else(|| self.map.route(w.tile, goal, diagonal, |p| self.passable(w, p))) {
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
        if let Some(keep) = self.act_story(defs, w) {
            return keep;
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
        w.look_at(n);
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
            Job::FightFire { .. } | Job::Hunt { .. } | Job::Stroll { .. } => self.go(w, Job::Home),
            Job::Stalk { .. } => self.go(w, Job::BringHome),
            _ if w.kind == WalkerKind::Beast => self.crawl_back(w),
            _ => false,
        }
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
        Kind::Bazaar { range, fine: true } => (WalkerKind::Merchant, range),
        Kind::Bazaar { range, .. } => (WalkerKind::Seller, range),
        _ => return None,
    })
}
/// Worker-days, scaled by yearly output, that make one unit.
pub(crate) fn work_per_unit(d: &BuildingDef) -> i32 {
    DAYS_PER_YEAR as i32 * d.workers.max(1)
}
