//! A small, plain map on which one rule can be seen at a time.
#![allow(dead_code)]
use sim::*;

/// 48 by 48: road along y = 10, the sea from y = 40, damp ground west of x = 24
/// and fertile ground east of it, below the road.
pub fn plain() -> (Defs, World) {
    let mut t = String::new();
    for y in 0..48 {
        for x in 0..48 {
            t.push(match (x, y) {
                (47, 10) => 'E',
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
        let broken = w.broken_invariants(d);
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
pub fn metric(d: &Defs, w: &World, name: &str) -> i64 {
    w.metric(d, name, None).unwrap()
}
