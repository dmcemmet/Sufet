//! A small, plain map on which one rule can be seen at a time.
#![allow(dead_code)]
use sim::*;

/// 48 by 48: road along y = 10, the sea from y = 40, damp ground west of x = 24
/// and fertile ground east of it, below the road. Along the top edge, a wood and
/// rock with every ore.
pub fn plain() -> (Defs, World) {
    let mut t = String::new();
    for y in 0..48 {
        for x in 0..48 {
            t.push(match (x, y) {
                (47, 10) => 'E',
                (30..35, 0..3) => 'T',
                (38, 1) => 'c',
                (41, 1) => 'i',
                (44, 1) => 's',
                (37..46, 0..2) => '^',
                (_, 10) => '=',
                (2, 47) => 'S',
                (20, 44) => '*',
                (_, 42..) => '~',
                (_, 40..) => '-',
                (0..24, 11..30) => ':',
                (24.., 11..30) => ';',
                _ => ',',
            });
        }
        t.push('\n');
    }
    let defs = data::defs().unwrap();
    let s = data::scenarios().unwrap().into_iter().find(|s| s.id == "sandbox").unwrap();
    let mut w = World::new(&defs, s, TileMap::parse(&t).unwrap(), 1);
    w.city.money = 50_000;
    w.city.start_money = 50_000;
    (defs, w)
}
pub fn build(d: &Defs, w: &mut World, kind: &str, x: i16, y: i16) -> Id {
    w.apply(d, &Command::Build { kind: kind.into(), at: pos(x, y) })
        .unwrap_or_else(|e| panic!("{kind} at {x},{y}: {e:?}"));
    w.map.building_at(pos(x, y)).unwrap()
}
pub fn road(d: &Defs, w: &mut World, a: (i16, i16), b: (i16, i16)) {
    w.apply(d, &Command::Road { from: pos(a.0, a.1), to: pos(b.0, b.1) }).unwrap();
}
/// Run days, checking the books every day.
pub fn days(d: &Defs, w: &mut World, n: u64) {
    for _ in 0..n {
        (0..TICKS_PER_DAY).for_each(|_| w.step(d));
        let broken = proof::broken_invariants(w, d);
        assert!(broken.is_empty(), "day {}: {broken:?}", w.day());
    }
}
/// A street of houses along the coast road, with a well.
pub fn hamlet(d: &Defs, w: &mut World, houses: i16) {
    for i in 0..houses {
        build(d, w, "house", 2 + i * 2, 11);
    }
    for i in 0..=houses / 3 {
        build(d, w, "well", 3 + i * 6, 13);
    }
}
/// Put goods into a building, and enter them in the books.
pub fn stock(w: &mut World, id: Id, good: Good, units: i32) {
    w.buildings.get_mut(id).unwrap().stock[good.i()] += units;
    w.city.made[good.i()] += units;
}
/// Units of a good in a building.
pub fn has(w: &World, id: Id, g: Good) -> i32 {
    w.buildings.get(id).unwrap().stock[g.i()]
}
/// A road from the town to the shore, and along it as far as `end`.
pub fn shore_road(d: &Defs, w: &mut World, end: i16) {
    road(d, w, (22, 11), (22, 38));
    road(d, w, (18, 38), (end, 38));
}
/// The number of a nation, by its id.
pub fn nation(d: &Defs, id: &str) -> usize {
    d.partner(id).unwrap()
}
/// A crowded, well-watched street, for rules that need many hands.
pub fn town(d: &Defs, w: &mut World) {
    hamlet(d, w, 10);
    build(d, w, "watchpost", 1, 9);
    build(d, w, "mason", 0, 9);
    for id in w.buildings.ids() {
        if let Some(h) = &mut w.buildings.get_mut(id).unwrap().house {
            h.people = 40;
            h.mood = 40;
            w.city.people += 40;
            w.city.arrived += 40;
        }
    }
    w.rebuild(d);
}
pub fn metric(d: &Defs, w: &World, name: &str) -> i64 {
    w.metric(d, name, None).unwrap()
}
