//! Great works: monuments raised in stages, and ships on the slip.
use crate::*;

impl World {
    /// Posts a building offers now. A finished monument needs no builders.
    pub fn posts(&self, defs: &Defs, b: &Building) -> i32 {
        let d = defs.b(b.def);
        if self.finished(defs, b) { 0 } else { d.workers }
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
