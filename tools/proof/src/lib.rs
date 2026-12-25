//! What the tests and the tools share, and players never need: the statements
//! that must always hold, a hand that presses controls by name, and a disk that
//! is only memory.
use sim::*;
use std::collections::BTreeMap;
use ui::{Game, Host};

/// Statements that must always hold. Returns the first few that do not.
pub fn broken_invariants(w: &World, defs: &Defs) -> Vec<String> {
    let mut out = vec![];
    for g in Good::ALL {
        let i = g.i();
        let held: i32 =
            w.buildings.iter().map(|(_, b)| b.stock[i] + b.house.as_ref().map_or(0, |h| h.stock[i])).sum::<i32>()
                + w.walkers.iter().filter_map(|(_, k)| k.cargo).filter(|c| c.0 == *g).map(|c| c.1).sum::<i32>();
        let c = &w.city;
        if c.made[i] + c.imported[i] != c.used[i] + c.exported[i] + c.lost[i] + held {
            out.push(format!(
                "{g:?}: made {} but used {} + exported {} + lost {} + held {held}",
                c.made[i], c.used[i], c.exported[i], c.lost[i]
            ));
        }
    }
    if w.city.money - w.loan.lent != w.city.start_money + w.city.all_time.net() {
        out.push(format!("treasury {} differs from the ledger", w.city.money));
    }
    let people: i32 = w.buildings.iter().filter_map(|(_, b)| b.house.as_ref()).map(|h| h.people).sum();
    if people != w.city.people || people != w.city.arrived - w.city.left {
        out.push(format!("people {} but houses hold {people}", w.city.people));
    }
    for (id, b) in w.buildings.iter() {
        for g in Good::ALL {
            let i = g.i();
            if b.stock[i] < 0 || b.promised[i] < 0 || b.incoming[i] < 0 || b.promised[i] > b.stock[i] {
                out.push(format!(
                    "{} {id:?} {g:?}: stock {} promised {} incoming {}",
                    defs.b(b.def).id,
                    b.stock[i],
                    b.promised[i],
                    b.incoming[i]
                ));
            }
        }
        if let Kind::Store { food, capacity } = defs.b(b.def).kind {
            let (full, all) = shelves(b, food, capacity);
            if full > all {
                out.push(format!("{} {id:?} holds {full} of {all}", defs.b(b.def).id));
            }
        }
        for p in footprint(b.at, b.size) {
            if w.map.building_at(p) != Some(id) {
                out.push(format!("tile {p:?} forgot its building"));
            }
        }
    }
    for (id, k) in w.walkers.iter() {
        if let Some(h) = k.home
            && w.buildings.get(h).is_none()
        {
            out.push(format!("walker {id:?} {:?} has no home", k.kind));
        }
    }
    let mut fresh = w.clone();
    fresh.rebuild(defs);
    if fresh.desire != w.desire || fresh.stench != w.stench || fresh.wells != w.wells {
        out.push("a cache is stale".into());
    }
    out
}

/// Press a control by its key, as a click would.
pub fn press(g: &mut Game, key: &str) -> bool {
    let found = g.hits.iter().rev().find(|h| h.key == key).map(|h| h.act.clone());
    let ok = found.is_some();
    if let Some(a) = found {
        g.act(a);
    }
    ok
}

/// Files that are gone with the program.
#[derive(Default)]
pub struct Memory(pub BTreeMap<String, Vec<u8>>);
impl Host for Memory {
    fn list(&self) -> Vec<String> {
        self.0.keys().cloned().collect()
    }
    fn read(&self, name: &str) -> Option<Vec<u8>> {
        self.0.get(name).cloned()
    }
    fn write(&mut self, name: &str, bytes: &[u8]) -> Result<(), String> {
        self.0.insert(name.into(), bytes.into());
        Ok(())
    }
    fn delete(&mut self, name: &str) {
        self.0.remove(name);
    }
}
