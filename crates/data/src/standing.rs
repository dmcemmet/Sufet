//! Towns that stand when a mission begins make sense: people live there, everything
//! has a use and a road, and nothing is left over from the day it was laid out.
use sim::{Kind, World, dist_to_rect};

/// Tiles from a well or a shrine to the houses it is there for.
const NEAR: i32 = 5;

fn towns() -> impl Iterator<Item = World> {
    let all = crate::scenarios().unwrap().into_iter().map(|s| crate::start(&s.id, 1).unwrap());
    all.filter(|w| !w.buildings.is_empty())
}

#[test]
fn everything_in_a_standing_town_has_a_use() {
    let d = crate::defs().unwrap();
    let (mut bad, mut n) = (vec![], 0);
    for w in towns() {
        n += 1;
        let id = &w.scenario.id;
        let all: Vec<_> = w.buildings.iter().map(|(_, b)| b).collect();
        let count = |kind: &str| all.iter().filter(|b| d.b(b.def).id == kind).count();
        let houses: Vec<_> = all.iter().filter(|b| b.house.is_some()).collect();
        for b in &houses {
            if b.house.as_ref().is_some_and(|h| h.people == 0) {
                bad.push(format!("{id}: nobody lives at {:?}", b.at));
            }
        }
        for b in &all {
            let def = d.b(b.def);
            let around = houses.iter().filter(|h| dist_to_rect(b.at, h.at, h.size) <= NEAR).count();
            if matches!(def.kind, Kind::Well { .. } | Kind::Shrine { .. }) && around < 3 {
                bad.push(format!("{id}: a {} for {around} houses at {:?}", def.id, b.at));
            }
            if def.workers > 0 && b.workers == 0 {
                bad.push(format!("{id}: nobody works at the {} at {:?}", def.id, b.at));
            }
        }
        let homes = houses.len();
        for (kind, most) in
            [("statue", homes / 10), ("bazaar", homes / 20 + 1), ("oil_press", count("olive_grove") + 1)]
        {
            if count(kind) > most.max(1) {
                bad.push(format!("{id}: {} times {kind} for {homes} houses", count(kind)));
            }
        }
        if count("shrine") == 0 {
            bad.push(format!("{id}: there is nowhere to pray")); // words: skip
        }
        // A road ends at a building, at a bridge, at the edge of the map or where people come in.
        for p in (0..w.map.terrain.len()).map(|i| w.map.at(i)).filter(|p| w.map.is_road(*p)) {
            let around = [(1, 0), (-1, 0), (0, 1), (0, -1)].map(|(x, y)| sim::pos(p.x + x, p.y + y));
            let ways = around.iter().filter(|q| w.map.is_way(**q)).count();
            let used = around.iter().any(|q| w.map.building_at(*q).is_some());
            let edge = p.x == 0 || p.y == 0 || p.x == w.map.w - 1 || p.y == w.map.h - 1;
            if ways < 2 && !used && !edge && p != w.map.land_entry {
                bad.push(format!("{id}: a road leads nowhere at {p:?}"));
            }
        }
    }
    assert!(n >= 13 && bad.is_empty(), "{n} towns\n{}", bad.join("\n"));
}
