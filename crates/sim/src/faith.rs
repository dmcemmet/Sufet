//! The gods. They reward attention and, as in the later of the old games, a
//! god without a temple simply takes no interest.
use crate::*;
use serde::{Deserialize, Serialize};

/// People one temple can serve.
const FLOCK: i32 = 400;
/// Devotion at which a god blesses the city.
pub const BLESSING: i32 = 60;
/// Days that a procession stays in the square.
const REVEL: u64 = 6;

simple_enum!(
    /// The scale of a festival.
    Scale { Common = "Common feast", Great = "Great festival", Grand = "Grand festival" }
);
impl Scale {
    /// Months of preparation.
    pub fn months(self) -> u64 {
        [0, 2, 3][self.i()]
    }
    /// What it adds to the god's devotion, to the mood, and to the city's name.
    pub fn gain(self) -> (i32, i32, i32) {
        [(30, 10, 0), (40, 14, 2), (60, 18, 6)][self.i()]
    }
}

/// A festival that is being prepared, or going on.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Festival {
    pub god: God,
    pub scale: Scale,
    /// The tick on which it begins.
    pub due: u64,
}

impl World {
    pub fn blessed(&self, g: God) -> bool {
        self.city.blessed_by[g.i()]
    }
    /// Where a god's regard for the city is heading, 0 to 100.
    pub fn devotion_goal(&self, defs: &Defs, g: God) -> i32 {
        let temples: i32 = self
            .buildings
            .iter()
            .map(|(_, b)| match defs.b(b.def).kind {
                Kind::Temple { god, .. } if god == g && self.staffed(defs, b) => 1,
                Kind::Monument { boon: Boon::Worship(god), .. } if god == g && self.finished(defs, b) => 4,
                _ => 0,
            })
            .sum();
        (temples * FLOCK * 90 / self.city.people.max(100)).min(90)
    }
    pub(crate) fn please_gods(&mut self, defs: &Defs) {
        for g in God::ALL {
            let goal = self.devotion_goal(defs, *g);
            let d = &mut self.city.devotion[g.i()];
            *d += (goal - *d).clamp(-6, 6);
            let now = *d >= BLESSING;
            if now && !self.city.blessed_by[g.i()] {
                self.event(None, EventKind::Blessed { god: *g });
            }
            self.city.blessed_by[g.i()] = now;
        }
    }
    /// The festival square, if there is one with a road to it.
    pub fn square(&self, defs: &Defs) -> Option<Id> {
        self.buildings.iter().find(|(_, b)| defs.b(b.def).kind == Kind::Square && b.door.is_some()).map(|b| b.0)
    }
    pub fn feast_cost(&self, scale: Scale) -> i32 {
        (50 + self.city.people / 3) * [1, 2, 3][scale.i()]
    }
    /// Loads that a festival eats, drinks and burns in its lamps.
    pub fn feast_goods(&self, scale: Scale) -> Vec<(Good, i32)> {
        let loads = 1 + self.city.people / 400;
        if scale == Scale::Grand { vec![(Good::Barley, 2 * loads), (Good::Oil, loads)] } else { vec![] }
    }
    /// A feast pleases its god and the people. The larger ones take months to
    /// prepare and need a square to be held in.
    pub(crate) fn feast(&mut self, defs: &Defs, god: God, scale: Scale) -> Result<(), Rejected> {
        // Half a year apart: never more than two in twelve months.
        if self.tick < self.city.feast_after || self.city.festival.is_some() {
            return Err(Rejected::TooSoon);
        }
        if self.devotion_goal(defs, god) == 0 {
            return Err(Rejected::NoTemple);
        }
        if scale != Scale::Common && self.square(defs).is_none() {
            return Err(Rejected::NoSquare);
        }
        let cost = self.feast_cost(scale);
        if self.city.money < cost {
            return Err(Rejected::NotEnoughMoney);
        }
        let goods = self.feast_goods(scale);
        if goods.iter().any(|(g, n)| self.unpromised(defs, *g) < n * LOAD) {
            return Err(Rejected::NotEnoughGoods);
        }
        for (g, n) in goods {
            self.take_from_stores(defs, g, n * LOAD)?;
        }
        self.spend(cost);
        self.city.feast_after = self.tick + TICKS_PER_YEAR / 2;
        let due = self.tick + scale.months() * DAYS_PER_MONTH * TICKS_PER_DAY;
        self.city.festival = Some(Festival { god, scale, due });
        if scale == Scale::Common {
            self.revel(defs);
        }
        Ok(())
    }
    /// Begin a festival whose day has come.
    pub(crate) fn revel(&mut self, defs: &Defs) {
        let Some(f) = self.city.festival.filter(|f| f.due <= self.tick) else { return };
        self.city.festival = None;
        let (devotion, cheer, renown) = f.scale.gain();
        let d = &mut self.city.devotion[f.god.i()];
        *d = (*d + devotion).min(100);
        self.city.cheer = cheer;
        self.city.feast_until = self.tick + TICKS_PER_YEAR / 4;
        self.city.renown += renown;
        self.event(None, EventKind::Feast { god: f.god });
        self.procession(defs, f);
    }
    /// Priestesses from the god's temple lead musicians, athletes and
    /// neighbours to the square.
    fn procession(&mut self, defs: &Defs, f: Festival) {
        let Some(square) = self.square(defs) else { return };
        let b = self.buildings.get(square).unwrap();
        let (at, size, middle) = (b.at, b.size, b.size / 2);
        let mut places: Vec<Pos> =
            footprint(at, size).filter(|p| (p.x - at.x, p.y - at.y) != (middle, middle)).collect();
        // The leaders stand nearest to the altar.
        places.sort_by_key(|p| (p.dist(pos(at.x + middle, at.y + middle)), *p));
        let n = [8, 14, places.len()][f.scale.i()];
        let mut groups: Vec<(WalkerKind, Vec<Pos>)> = vec![];
        let doors = |want: &dyn Fn(&BuildingDef) -> bool| -> Vec<Pos> {
            self.buildings.iter().filter(|(_, b)| want(defs.b(b.def))).filter_map(|(_, b)| b.door).collect()
        };
        let sends =
            |k: WalkerKind| move |d: &BuildingDef| matches!(d.kind, Kind::Service { walker, .. } if walker == k);
        groups.push((WalkerKind::Priest, doors(&|d| matches!(d.kind, Kind::Temple { god, .. } if god == f.god))));
        groups.push((WalkerKind::Musician, doors(&sends(WalkerKind::Musician))));
        groups.push((WalkerKind::Priest, doors(&|d| matches!(d.kind, Kind::Temple { god, .. } if god == f.god))));
        groups.push((WalkerKind::Athlete, doors(&sends(WalkerKind::Athlete))));
        groups.push((WalkerKind::Host, doors(&sends(WalkerKind::Host))));
        groups.retain(|g| !g.1.is_empty());
        // Behind the leaders come the neighbours, from the nearest doors.
        let mut homes = doors(&|d| d.kind == Kind::House && !d.elite);
        homes.sort_by_key(|p| (p.dist(at), *p));
        let leaders = if homes.is_empty() { n } else { n * 2 / 5 };
        if groups.is_empty() {
            return;
        }
        for (i, stand) in places.into_iter().take(n).enumerate() {
            let (kind, from, round) = if i < leaders {
                let (kind, from) = &groups[i % groups.len()];
                (*kind, from, i / groups.len())
            } else {
                (WalkerKind::Citizen, &homes, i - leaders)
            };
            let w = self.spawn(kind, None, from[round % from.len()], Job::Revel { square, stand, arrived: false });
            // They leave their doors one after another, and so walk in file.
            self.walkers.get_mut(w).unwrap().wait = (round % 9) as u16 * 12;
        }
    }
    /// A celebrant has reached the square, or has had enough of it.
    pub(crate) fn revelled(&mut self, w: &mut Walker, arrived: bool) -> bool {
        if arrived {
            return false;
        }
        if let Job::Revel { arrived, .. } = &mut w.job {
            *arrived = true;
        }
        w.wait = (REVEL * TICKS_PER_DAY) as u16 + w.name % 60;
        true
    }
}
