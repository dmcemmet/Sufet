//! The whole state: saving, repeating, and surviving nonsense.
mod common;
use common::*;
use sim::*;

/// A city loaded from a save must go on exactly as the one that was saved,
/// whatever its people were doing at the time.
#[test]
fn a_loaded_city_goes_on_identically() {
    let d = data::defs().unwrap();
    let mut a = data::demo_town(&d);
    for part in [1, 333, 2000] {
        (0..part).for_each(|_| a.step(&d));
        let mut b = World::load(&d, &a.save(&d)).unwrap();
        assert_eq!(a.hash(), b.hash());
        (0..1500).for_each(|_| {
            a.step(&d);
            b.step(&d)
        });
        assert_eq!(a.hash(), b.hash());
    }
    assert!(a.walkers.len() > 10, "the test needs a busy town");
}
#[test]
fn the_same_seed_and_orders_give_the_same_city() {
    let d = data::defs().unwrap();
    assert_eq!(data::demo_town(&d).hash(), data::demo_town(&d).hash());
}
#[test]
fn damaged_saves_are_refused_without_a_panic() {
    let (d, w) = plain();
    let good = w.save(&d);
    assert!(World::load(&d, &good[..good.len() / 2]).is_err());
    assert!(World::load(&d, &[]).is_err());
}
