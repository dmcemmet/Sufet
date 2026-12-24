//! Great works: monuments raised in stages, and ships on the slip.
use crate::*;

/// Days without a watchman in which a tomb is robbed.
const TOMB_DAYS: i32 = 144;
const RENOWN: i32 = 10;

impl World {
    /// Posts a building offers now. A finished monument needs no builders, and
    /// a closed workplace nobody.
    pub fn posts(&self, defs: &Defs, b: &Building) -> i32 {
        let d = defs.b(b.def);
        if b.closed || self.finished(defs, b) { 0 } else { d.workers }
    }
    pub fn finished(&self, defs: &Defs, b: &Building) -> bool {
        matches!(&defs.b(b.def).kind, Kind::Monument { stages, .. } if b.stage as usize >= stages.len())
    }
    /// What finished monuments bring.
    pub fn boons<'a>(&'a self, defs: &'a Defs) -> impl Iterator<Item = Boon> + 'a {
        self.buildings.iter().filter_map(|(_, b)| match defs.b(b.def).kind {
            Kind::Monument { boon, .. } if self.finished(defs, b) => Some(boon),
            _ => None,
        })
    }
    /// Materials that the present stage of work needs in all.
    pub fn materials<'a>(&self, defs: &'a Defs, b: &Building) -> &'a [(Good, i32)] {
        match &defs.b(b.def).kind {
            Kind::Monument { stages, .. } => stages.get(b.stage as usize).map_or(&[], |s| &s.needs),
            Kind::Shipyard { needs, .. } => needs,
            _ => &[],
        }
    }

    fn is_tomb(&self, defs: &Defs, b: &Building) -> bool {
        matches!(defs.b(b.def).kind, Kind::Monument { boon: Boon::Ancestors, .. }) && self.finished(defs, b)
    }
    /// Percent of the time that thieves need to dig into a finished tomb.
    /// Every watchman who passes sends them away.
    pub fn digging(&self, defs: &Defs, b: &Building) -> Option<i32> {
        self.is_tomb(defs, b).then(|| b.progress * 100 / TOMB_DAYS)
    }
    pub(crate) fn rob_tombs(&mut self, defs: &Defs) {
        for id in self.buildings.ids() {
            let b = self.buildings.get(id).unwrap();
            if !self.is_tomb(defs, b) {
                continue;
            }
            let (at, size) = (b.at, b.size);
            let b = self.buildings.get_mut(id).unwrap();
            b.progress += 1;
            if b.progress < TOMB_DAYS {
                continue;
            }
            // The chamber must be furnished again.
            (b.progress, b.stage) = (0, b.stage - 1);
            self.city.renown -= RENOWN;
            self.event(Some(at), EventKind::TombRobbed);
            if let Some(p) = ring(at, size, 1).into_iter().find(|p| self.map.is_open(*p)) {
                self.spawn(WalkerKind::Thief, None, p, Job::Leave);
            }
        }
    }

    pub(crate) fn build_works(&mut self, defs: &Defs) {
        for id in self.buildings.ids() {
            let b = self.buildings.get(id).unwrap();
            let d = defs.b(b.def);
            let days = match &d.kind {
                Kind::Monument { stages, .. } => match stages.get(b.stage as usize) {
                    Some(s) => s.days,
                    None => continue,
                },
                Kind::Shipyard { days, .. } => *days,
                _ => continue,
            };
            let needs = self.materials(defs, b);
            if needs.iter().any(|(g, n)| b.stock[g.i()] < *n) {
                continue;
            }
            let b = self.buildings.get_mut(id).unwrap();
            b.progress += b.workers;
            if b.progress < days * d.workers {
                continue;
            }
            b.progress = 0;
            let at = b.at;
            for (g, n) in needs {
                b.stock[g.i()] -= n;
                self.city.used[g.i()] += n;
            }
            if let Kind::Monument { stages, .. } = &d.kind {
                b.stage += 1;
                let done = b.stage as usize == stages.len();
                let kind = d.id.clone();
                if done {
                    self.city.renown += RENOWN;
                    // Kings like to be seen as friends of a splendid city.
                    self.city.favour = (self.city.favour + 10).min(100);
                }
                self.event(
                    Some(at),
                    if done { EventKind::MonumentDone { kind } } else { EventKind::StageDone { kind } },
                );
            } else if matches!(d.kind, Kind::Shipyard { war: true, .. }) {
                self.city.galleys += 1;
                self.event(Some(at), EventKind::GalleyBuilt);
            } else {
                self.city.ships += 1;
                self.event(Some(at), EventKind::ShipBuilt);
            }
        }
    }
}
