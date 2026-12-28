//! Buildings appear and go.
use super::*;

impl World {
    pub(crate) fn place(&mut self, defs: &Defs, def: u16, at: Pos) -> Id {
        let d = defs.b(def);
        // Stagger neighbours so that a street does not burn or patrol in step.
        let jitter = self.rng.below(200) as i32;
        let id = self.buildings.insert(Building {
            def,
            at,
            size: d.size,
            built: self.tick,
            workers: 0,
            burning: 0,
            fire: jitter,
            damage: 200 - jitter,
            stock: [0; Good::N],
            incoming: [0; Good::N],
            promised: [0; Good::N],
            orders: [Order::Accept; Good::N],
            most: Default::default(),
            progress: 0,
            water: if let Kind::Cistern { capacity, .. } = d.kind { capacity / 4 } else { 0 },
            stage: 0,
            troupe: 0,
            aim: None,
            rest: 20 + jitter as u16 / 4,
            roamer: None,
            relief: None,
            closed: false,
            courier: None,
            shopper: None,
            patrols: 0,
            memory: Default::default(),
            memory_clock: 0,
            house: (d.kind == Kind::House).then(|| House { tier: defs.first_tier(d), ..Default::default() }),
            door: None,
            linked: false,
        });
        for p in footprint(at, d.size) {
            let i = self.map.i(p);
            self.map.building[i] = Some(id);
            self.map.tree[i] = false;
            self.map.rubble[i] = false;
        }
        id
    }

    pub(super) fn clear(&mut self, defs: &Defs, p: Pos) {
        if let Some(id) = self.map.building_at(p) {
            self.demolish(defs, id, false);
        }
        let i = self.map.i(p);
        // A gatepost goes first, and leaves the road it stood on.
        if self.map.gate[i] {
            self.map.gate[i] = false;
            return;
        }
        // A bridge comes down in one piece.
        if self.map.is_bridge(p) {
            for d in DIRS4 {
                let mut q = p.step(d);
                while self.map.is_bridge(q) {
                    let i = self.map.i(q);
                    self.map.road[i] = false;
                    q = q.step(d);
                }
            }
        }
        self.map.road[i] = false;
        self.map.avenue[i] = false;
        self.map.tree[i] = false;
        self.map.rubble[i] = false;
    }

    /// Remove a building, keeping the books: residents leave, goods are lost,
    /// its walkers vanish and promises made to it are cancelled.
    pub(crate) fn demolish(&mut self, defs: &Defs, id: Id, rubble: bool) {
        let Some(b) = self.buildings.remove(id) else { return };
        for g in 0..Good::N {
            self.city.lost[g] += b.stock[g];
        }
        if let Some(h) = &b.house {
            for g in 0..Good::N {
                self.city.lost[g] += h.stock[g];
            }
            self.city.people -= h.people;
            self.city.left += h.people;
            if h.people > 0 {
                self.spawn_emigrants(b.at, b.size);
            }
        }
        for p in footprint(b.at, b.size) {
            let i = self.map.i(p);
            self.map.building[i] = None;
            self.map.rubble[i] = rubble && !self.map.terrain[i].is_water();
        }
        self.city.companies.retain(|c| c.home != id);
        for w in self.walkers.ids() {
            if self.walkers.get(w).is_some_and(|w| w.home == Some(id)) {
                self.dismiss(defs, w);
            }
        }
    }
}
