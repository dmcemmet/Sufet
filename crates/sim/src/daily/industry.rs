//! What workshops, farms, schools and cisterns make in a day.
use super::*;
use crate::walkers::{TROUPE_DAYS, work_per_unit};

pub(super) fn gcd(a: i32, b: i32) -> i32 {
    if b == 0 { a } else { gcd(b, a % b) }
}
/// Days a school with every post filled takes to train one performer.
pub(super) const SCHOOLING: i32 = 40;
impl World {
    pub(super) fn produce(&mut self, defs: &Defs) {
        let month_start = self.day().is_multiple_of(DAYS_PER_MONTH);
        let month = self.date().month;
        let fertile = 100 + self.gifts(defs).map(|g| if let Gift::Harvest(n) = g { n } else { 0 }).sum::<i32>();
        for id in self.buildings.ids() {
            let b = self.buildings.get_mut(id).unwrap();
            let d = defs.b(b.def);
            if let Kind::Mint { input: (g, yearly), pays } = d.kind {
                let mut minted = vec![];
                b.progress = (b.progress + yearly * b.workers).min(4 * LOAD * work_per_unit(d));
                let lot = LOAD / 4;
                while b.progress >= lot * work_per_unit(d) && b.stock[g.i()] >= lot {
                    b.progress -= lot * work_per_unit(d);
                    b.stock[g.i()] -= lot;
                    let at = b.at;
                    self.city.used[g.i()] += lot;
                    minted.push(at);
                }
                for at in minted {
                    self.gain(pays / 4, |l| l.mint += pays / 4);
                    self.event(Some(at), EventKind::Minted { money: pays / 4 });
                }
                continue;
            }
            let Kind::Producer { inputs, output: (g, yearly), harvest, .. } = &d.kind else { continue };
            let unit = work_per_unit(d);
            if !inputs.is_empty() {
                // No raw material, or a full yard: the workshop waits.
                if inputs.iter().any(|(i, _)| b.stock[i.i()] <= 0) || b.stock[g.i()] >= 300 {
                    continue;
                }
                b.progress += yearly * b.workers;
                // Work in the smallest lot that uses whole units of everything.
                let lot = yearly / inputs.iter().fold(*yearly, |a, (_, n)| gcd(a, *n));
                let most = inputs.iter().map(|(i, used)| b.stock[i.i()] * yearly / used).min().unwrap_or(0);
                let n = (b.progress / unit).min(most) / lot * lot;
                b.progress = (b.progress - n * unit).min(unit * lot);
                for (i, yearly_use) in inputs {
                    let used = n * yearly_use / yearly;
                    b.stock[i.i()] -= used;
                    self.city.used[i.i()] += used;
                }
                b.stock[g.i()] += n;
                self.city.made[g.i()] += n;
                continue;
            }
            if b.workers * 4 < d.workers || (harvest.is_none() && b.stock[g.i()] >= 400) {
                continue;
            }
            // A boat brings home at most what its hold can carry, and a woodcutter a trunk.
            let cap = match (d.gathers(), d.site) {
                (true, Site::Trees) => LOAD * unit,
                (true, _) => 3 * LOAD * unit,
                _ => yearly * unit,
            };
            b.progress = (b.progress + yearly * b.workers).min(cap);
            let ripe = harvest.is_some_and(|m| month_start && m == month);
            if ripe || (harvest.is_none() && !d.gathers()) {
                let n = b.progress / unit;
                b.progress -= n * unit;
                let n = if ripe { n * fertile / 100 } else { n };
                b.stock[g.i()] += n;
                self.city.made[g.i()] += n;
                if ripe && n > 0 {
                    let at = b.at;
                    self.event(Some(at), EventKind::Harvest { good: *g, units: n });
                }
            }
        }
    }

    /// Schools send performers to the place that needs them most.
    pub(super) fn teach(&mut self, defs: &Defs) {
        self.city.peak = self.city.peak.max(self.city.people);
        for (_, b) in self.buildings.iter_mut() {
            b.troupe = b.troupe.saturating_sub(1);
        }
        for id in self.buildings.ids() {
            let b = self.buildings.get_mut(id).unwrap();
            let d = defs.b(b.def);
            let Kind::School { service: taught, walker } = d.kind else { continue };
            let (full, Some(door)) = (SCHOOLING * d.workers, b.door) else { continue };
            b.progress = (b.progress + b.workers).min(full);
            if b.progress < full {
                continue;
            }
            let way = self.map.road_flood(door);
            let coming = |at: Id| self.walkers.iter().any(|(_, w)| w.job == Job::Perform { at });
            let venue = self
                .buildings
                .iter()
                .filter(|(_, v)| {
                    let k = &defs.b(v.def).kind;
                    matches!(k, Kind::Service { service, trained: true, .. } if *service == taught)
                })
                .filter(|(i, v)| v.troupe < TROUPE_DAYS && !coming(*i))
                .filter(|(_, v)| v.door.is_some_and(|p| way.dist(&self.map, p).is_some()))
                .min_by_key(|(i, v)| (v.troupe, *i))
                .map(|v| v.0);
            if let Some(at) = venue {
                self.buildings.get_mut(id).unwrap().progress = 0;
                self.spawn(walker, Some(id), door, Job::Perform { at });
            }
        }
    }

    pub(super) fn rain(&mut self, defs: &Defs) {
        for id in self.buildings.ids() {
            let b = self.buildings.get(id).unwrap();
            let Kind::Cistern { capacity, .. } = defs.b(b.def).kind else { continue };
            if self.date().is_rainy() && b.workers > 0 {
                // A year's rain falls in 80 days. Rounding is spread by the day number.
                let yearly = self.catchment(defs, id).len() as i32 * defs.rules.rain_yield * self.rainfall() / 100;
                let day = (self.day() % 80) as i32;
                let today = yearly * (day + 1) / 80 - yearly * day / 80;
                let b = self.buildings.get_mut(id).unwrap();
                b.water = (b.water + today).min(capacity);
            }
        }
    }
}
