//! People in the streets: neighbours on errands, second patrols, basket boys.
mod common;
use common::*;
use sim::*;

fn out(w: &World, k: WalkerKind) -> usize {
    w.walkers.iter().filter(|(_, x)| x.kind == k).count()
}
/// The most seen at once over some days.
fn most(d: &Defs, w: &mut World, k: WalkerKind, days: u64) -> usize {
    let mut n = 0;
    for _ in 0..days * TICKS_PER_DAY {
        w.step(d);
        n = n.max(out(w, k));
    }
    n
}

#[test]
fn neighbours_fetch_water_and_carry_it_home() {
    let (d, mut w) = plain();
    hamlet(&d, &mut w, 6);
    build(&d, &mut w, "well", 15, 11);
    let mut jars = 0;
    for _ in 0..60 * TICKS_PER_DAY {
        w.step(&d);
        for (_, x) in w.walkers.iter() {
            if let Job::Errand { to, back, laden } = x.job {
                assert!(back || !laden, "nobody carries a full jar to the well");
                let well = matches!(d.b(w.buildings.get(to).unwrap().def).kind, Kind::Well { .. });
                jars += (laden && well) as i32;
                assert!(x.cargo.is_none(), "errands move no goods");
            }
        }
    }
    assert!(jars > 0, "nobody went for water");
}
#[test]
fn errands_change_nothing_in_the_city() {
    let (d, mut w) = plain();
    hamlet(&d, &mut w, 6);
    days(&d, &mut w, 40);
    let mut empty = w.clone();
    // The same city, with every neighbour sent home each day.
    for _ in 0..40 {
        for id in empty.walkers.ids() {
            if empty.walkers.get(id).unwrap().kind == WalkerKind::Citizen {
                empty.walkers.remove(id);
            }
        }
        days(&d, &mut w, 1);
        days(&d, &mut empty, 1);
        assert_eq!((w.city.people, w.city.money, w.city.mood), (empty.city.people, empty.city.money, empty.city.mood));
    }
}
#[test]
fn a_full_crew_keeps_two_patrols_and_a_short_one_a_single() {
    let (d, mut w) = plain();
    hamlet(&d, &mut w, 8);
    let id = build(&d, &mut w, "watchpost", 20, 11);
    w.apply(&d, &Command::Priority { sector: Sector::Safety, rank: 0 }).unwrap();
    days(&d, &mut w, 20);
    assert_eq!(w.buildings.get(id).unwrap().workers, d.b(w.buildings.get(id).unwrap().def).workers);
    assert_eq!(most(&d, &mut w, WalkerKind::Watchman, 40), 2);
    // Fewer hands than places from now on.
    for _ in 0..40 * TICKS_PER_DAY {
        w.buildings.get_mut(id).unwrap().workers = 2;
        w.step(&d);
    }
    let mut n = 0;
    for _ in 0..40 * TICKS_PER_DAY {
        w.buildings.get_mut(id).unwrap().workers = 2;
        w.step(&d);
        n = n.max(out(&w, WalkerKind::Watchman));
    }
    assert_eq!(n, 1);
}
