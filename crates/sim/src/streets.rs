//! Neighbours in the streets. People of a house go out for water, to the
//! bazaar, to the temple and to work, and come home by the same way. They
//! change nothing in the city: what they carry only shows what is there. So
//! errands take no numbers from the city's own dice.
use crate::*;

/// Ticks between two errands of one house.
const PAUSE: u64 = 9 * TICKS_PER_DAY;
/// The farthest that anybody walks for a jar of water, in steps.
const FAR: u16 = 45;
/// As many as this may be out at once.
const CROWD: usize = 180;
/// How many of the nearest workplaces a house supplies with workers.
const TRADES: usize = 6;
/// Basket boys behind a buyer with a full load.
const BOYS: i32 = 3;

impl World {
    /// Send somebody out of every house whose turn it is.
    pub(crate) fn send_neighbours(&mut self, defs: &Defs) {
        let tick = self.tick;
        let turn = |id: &Id| (tick + id.idx as u64 * 53).is_multiple_of(PAUSE);
        let due: Vec<Id> = self.buildings.ids().into_iter().filter(turn).collect();
        for id in due {
            let b = self.buildings.get(id).unwrap();
            if b.burning > 0 || b.house.as_ref().is_none_or(|h| h.people == 0) {
                continue;
            }
            let Some(door) = b.door else { continue };
            let n = tick / PAUSE + id.idx as u64;
            if self.walkers.iter().filter(|(_, w)| w.kind == WalkerKind::Citizen).count() >= CROWD {
                return;
            }
            if let Some(to) = self.errand(defs, b.at, door, n) {
                self.walk_out(WalkerKind::Citizen, id, door, Job::Errand { to, back: false, laden: false }, n);
            }
        }
    }

    /// Where somebody from this house goes next.
    fn errand(&self, defs: &Defs, at: Pos, door: Pos, n: u64) -> Option<Id> {
        let water = |k: &Kind| matches!(k, Kind::Fountain { .. } | Kind::Well { .. });
        let market = |k: &Kind| matches!(k, Kind::Bazaar { fine: false, .. });
        let gods = |k: &Kind| matches!(k, Kind::Temple { .. } | Kind::Shrine { .. });
        let shows = |k: &Kind| matches!(k, Kind::Service { .. } | Kind::Square);
        let work = |k: &Kind| !matches!(k, Kind::House | Kind::Decor);
        let wants: [&dyn Fn(&Kind) -> bool; 8] = [&water, &work, &market, &gods, &work, &water, &market, &shows];
        let want = wants[(n % 8) as usize];
        let nearest = |want: &dyn Fn(&Kind) -> bool, staff: bool| {
            let mut all: Vec<(i32, Id)> = self
                .buildings
                .iter()
                .filter(|(_, b)| want(&defs.b(b.def).kind) && b.burning == 0 && b.door.is_some_and(|d| d != door))
                .filter(|(_, b)| !staff || b.workers > 0)
                .map(|(i, b)| (b.at.dist(at), i))
                .collect();
            all.sort();
            all
        };
        let mut all = nearest(want, false);
        if all.is_empty() || n % 8 == 1 || n % 8 == 4 {
            all = nearest(&work, true);
            all.truncate(TRADES);
            let first = (n / 8) as usize % all.len().max(1);
            all.rotate_left(first);
        }
        let to = all.first()?.1;
        let goal = self.buildings.get(to)?.door?;
        let flood = self.map.flood_until(door, false, |p| self.map.is_way(p), |p, d| p == goal || d >= FAR);
        flood.dist(&self.map, goal).filter(|d| *d <= FAR)?;
        Some(to)
    }

    /// At the well, the stall or the altar: stay a little, then home again.
    pub(crate) fn ran_errand(&mut self, defs: &Defs, w: &mut Walker, to: Id, back: bool) -> bool {
        let Some(b) = self.buildings.get(to) else { return self.go(w, Job::Errand { to, back: true, laden: false }) };
        if back {
            return false;
        }
        let laden = match defs.b(b.def).kind {
            Kind::Well { .. } => true,
            Kind::Fountain { reach, .. } => self
                .cistern_for(defs, b.at, b.size, reach)
                .and_then(|c| self.buildings.get(c))
                .is_some_and(|c| c.water > 0),
            Kind::Bazaar { .. } => b.stock.iter().any(|n| *n > 0),
            _ => false,
        };
        w.wait = 30 + w.name % 50;
        self.go(w, Job::Errand { to, back: true, laden })
    }

    /// Boys with baskets follow the buyer home from the store.
    pub(crate) fn call_boys(&mut self, buyer: &Walker, units: i32) {
        let Some(home) = buyer.home else { return };
        for i in 0..(units / 100).clamp(1, BOYS) {
            let id = self.walk_out(WalkerKind::BasketBoy, home, buyer.tile, Job::Home, self.tick + i as u64);
            let boy = self.walkers.get_mut(id).unwrap();
            // The donkey first, then the boys in file.
            boy.wait = 9 * (i as u16 + 1);
            boy.came_from = buyer.came_from;
        }
    }

    fn walk_out(&mut self, kind: WalkerKind, home: Id, at: Pos, job: Job, n: u64) -> Id {
        let name = (n.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 54) as u16;
        self.enter(kind, Some(home), at, job, name)
    }
}
