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

/// A map that is read, written and read again is the same map.
#[test]
fn a_map_goes_to_text_and_back() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/maps");
    let mut n = 0;
    for f in std::fs::read_dir(folder).unwrap() {
        let text = std::fs::read_to_string(f.unwrap().path()).unwrap();
        let bare: String = text.lines().filter(|l| !l.starts_with('#')).map(|l| format!("{l}\n")).collect();
        assert_eq!(TileMap::parse(&text).unwrap().text().trim(), bare.trim());
        n += 1;
    }
    assert!(n > 30);
}
#[test]
fn painting_a_tile_leaves_nothing_of_what_was_there() {
    let mut m = TileMap::parse("E,,\n,,,\n~~S\n").unwrap();
    for a in Ground::ALL {
        assert_eq!(Ground::from_letter(a.letter()), Some(a));
        for b in Ground::ALL {
            m.put(pos(1, 1), a);
            m.put(pos(1, 1), b);
            assert_eq!(m.ground(pos(1, 1)), b, "{a:?} under {b:?}");
        }
    }
    m.put(pos(1, 0), Ground::LandEntry);
    assert_eq!((m.ground(pos(0, 0)), m.land_entry), (Ground::Road, pos(1, 0)), "there is one way in");
    m.put(pos(0, 2), Ground::SeaEntry);
    assert_eq!((m.ground(pos(2, 2)), m.sea_entry), (Ground::Deep, pos(0, 2)));
}
