//! Who is in the streets: the average number of each kind of walker over some
//! days of a saved city, and how many of the buildings that send them have
//! somebody out. `cargo run --release -p harness --example crowd out/x.world`
use sim::*;
use std::collections::BTreeMap;

fn main() {
    let defs = data::defs().unwrap();
    for file in std::env::args().skip(1) {
        let mut w = World::load(&defs, &std::fs::read(&file).unwrap()).unwrap();
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        let (mut out, mut all, mut n) = (BTreeMap::<String, usize>::new(), BTreeMap::<String, usize>::new(), 0);
        for t in 0..64 * TICKS_PER_DAY {
            w.step(&defs);
            if t % 97 != 0 {
                continue;
            }
            n += 1;
            for (_, x) in w.walkers.iter() {
                *seen.entry(format!("{:?}", x.kind)).or_default() += 1;
            }
            for (id, b) in w.buildings.iter() {
                let d = defs.b(b.def);
                if d.workers == 0 || b.workers == 0 {
                    continue;
                }
                *all.entry(d.id.clone()).or_default() += 1;
                *out.entry(d.id.clone()).or_default() += w.walkers.iter().any(|(_, x)| x.home == Some(id)) as usize;
            }
        }
        let roads = w.map.road.iter().filter(|r| **r).count();
        println!("{file}: {} people, {roads} road tiles, day {}", w.city.people, w.day());
        let sum: usize = seen.values().sum();
        println!(
            "  {} in the streets: {:?}",
            sum / n,
            seen.iter().map(|(k, v)| (k, (*v as f32 / n as f32 * 10.0).round() / 10.0)).collect::<Vec<_>>()
        );
        println!(
            "  share with somebody out: {:?}",
            all.iter().map(|(k, v)| format!("{k}×{} {}%", v / n, out[k] * 100 / v)).collect::<Vec<_>>()
        );
    }
}
