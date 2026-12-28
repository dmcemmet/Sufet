//! What the stores hold must reach the stalls.
use harness::{Session, steward::*};
use sim::*;

/// Cities of a thousand and more, watched for two years: how often a stall has nothing of
/// what lies in the stores by the cartload, in percent.
#[test]
fn stalls_are_seldom_bare_while_the_stores_are_full() {
    let watch = |id: &str| {
        let mut s = Session::new(id, 7).unwrap();
        Steward::with(&s, Manner::Careful).play(&mut s, 6).unwrap();
        let (d, mut bare, mut all) = (s.defs.clone(), 0, 0);
        for _ in 0..96 {
            s.run(4 * TICKS_PER_DAY).unwrap();
            for (id, _) in s.world.buildings.iter() {
                let full = |w: &Ware| w.stored >= 400 && w.supply != Supply::Unwanted;
                let wares: Vec<_> = s.world.wares(&d, id).into_iter().filter(full).collect();
                all += wares.len();
                bare += wares.iter().filter(|w| w.here == 0).count();
            }
        }
        (id.to_string(), 100 * bare / all.max(1), s.world.city.people)
    };
    let ids = [
        "tyre",
        "carthage",
        "gadir",
        "sidon",
        "tyre_siege",
        "tyre_alexander",
        "delos",
        "tripolis",
        "akko",
        "lilybaeum",
    ];
    let found: Vec<_> = std::thread::scope(|t| {
        let all: Vec<_> = ids.iter().map(|id| t.spawn(move || watch(id))).collect();
        all.into_iter().map(|h| h.join().unwrap()).collect()
    });
    println!("{found:?}");
    assert!(found.iter().map(|f| f.1).sum::<usize>() <= 25 * ids.len(), "{found:?}");
}
