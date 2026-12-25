//! Saves outlive the version that wrote them.
use sim::*;
use ui::save::{pack, unpack};

const OLD: [(&str, &[u8]); 2] = [
    ("Sarepta", include_bytes!("../../../tests/saves/sarepta_v5.sufet")),
    ("Carthage at war", include_bytes!("../../../tests/saves/carthage_v5.sufet")),
];

fn days(d: &Defs, w: &mut World, n: u64) {
    (0..n * TICKS_PER_DAY).for_each(|_| w.step(d));
    w.events.clear();
}

/// Written by the last version whose saves held numbers without names.
#[test]
fn cities_from_the_first_versions_still_open_and_live() {
    let d = data::defs().unwrap();
    for (name, bytes) in OLD {
        let (meta, mut w) = unpack(&d, bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!((meta.people, meta.money), (w.city.people, w.city.money), "{name}");
        assert!(w.city.people > 300 && w.buildings.len() > 50, "{name}");
        let before = w.city.people;
        days(&d, &mut w, 48);
        assert!(w.city.people > before / 2, "{name}: {before} people, then {}", w.city.people);
    }
}
/// A later version may put a building, a nation or a venture anywhere in its list.
#[test]
fn a_city_survives_new_buildings_and_nations() {
    let d = data::defs().unwrap();
    let mut later = d.clone();
    later.buildings.insert(0, d.buildings[20].clone());
    later.buildings[0].id = "novelty".into();
    later.partners.reverse();
    later.partners.insert(3, d.partners[5].clone());
    later.partners[3].id = "strangers".into();
    later.ventures.rotate_left(2);
    for (name, bytes) in OLD {
        let w = unpack(&d, bytes).unwrap().1;
        for file in [pack(&d, &w, true, [None; 3], &[]), bytes.to_vec()] {
            let mut v = unpack(&later, &file).unwrap().1;
            for ((_, a), (_, b)) in w.buildings.iter().zip(v.buildings.iter()) {
                assert_eq!(d.b(a.def).id, later.b(b.def).id, "{name}");
            }
            for (i, p) in d.partners.iter().enumerate() {
                let j = later.partners.iter().position(|q| q.id == p.id).unwrap();
                let (a, b) = (&w.city.relations[i], &v.city.relations[j]);
                assert_eq!((a.stance, a.regard, w.city.routes[i].open), (b.stance, b.regard, v.city.routes[j].open));
            }
            assert_eq!(v.city.relations.len(), later.partners.len());
            days(&later, &mut v, 16);
            // And one that lacks something says what.
            let mut poorer = d.clone();
            poorer.buildings.retain(|b| b.id != "potter");
            assert!(unpack(&poorer, &file).is_err());
        }
    }
}
/// Any changed byte is noticed, and nothing is made of it.
#[test]
fn a_damaged_city_is_refused() {
    let d = data::defs().unwrap();
    let w = unpack(&d, OLD[0].1).unwrap().1;
    let good = w.save(&d);
    assert_eq!(World::load(&d, &good).unwrap().hash(), w.hash());
    let mut r = Rng::new(9);
    for _ in 0..200 {
        let mut bad = good.clone();
        let i = r.below(bad.len() as u32) as usize;
        bad[i] ^= 1 << r.below(8);
        assert!(World::load(&d, &bad).is_err(), "byte {i}");
        assert!(World::load(&d, &good[..i]).is_err(), "cut at {i}");
    }
}
