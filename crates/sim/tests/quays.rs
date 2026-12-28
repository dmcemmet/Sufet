//! What a quay holds, and how goods are counted.
mod common;
use common::*;
use sim::*;

/// A town with a dock and a storehouse full of these wares, all for sale.
fn harbour(goods: &[Good]) -> (Defs, World, Id) {
    let (d, mut w) = plain();
    town(&d, &mut w);
    shore_road(&d, &mut w, 22);
    let dock = build(&d, &mut w, "dock", 18, 39);
    let shed = build(&d, &mut w, "storehouse", 23, 30);
    for g in goods {
        stock(&mut w, shed, *g, 3200 / goods.len() as i32 / LOAD * LOAD);
        w.apply(&d, &Command::Trade { good: *g, mode: Trade::Export, level: 0 }).unwrap();
    }
    (d, w, dock)
}
fn bays(w: &World, dock: Id) -> i32 {
    shelves(w.buildings.get(dock).unwrap(), false, 6000).0
}

#[test]
fn porters_bring_no_more_than_the_quay_has_room_for() {
    let (d, mut w, dock) = harbour(&[Good::Pottery]);
    // The rainy months, when no ship takes anything away.
    w.tick = 0;
    assert!(w.date().is_rainy() || w.date().month < 3);
    days(&d, &mut w, 40);
    assert_eq!(has(&w, dock, Good::Pottery), 1200, "one good fills no more than a ship can take");
    // Stone that no store takes lies on all bays but one.
    w.buildings.get_mut(dock).unwrap().stock = [0; Good::N];
    w.apply(&d, &Command::Order { at: pos(23, 30), good: Good::Stone, order: Order::Refuse }).unwrap();
    for _ in 0..12 * TICKS_PER_DAY {
        w.buildings.get_mut(dock).unwrap().stock[Good::Stone.i()] = 5600;
        w.step(&d);
        assert!(bays(&w, dock) <= 15);
    }
    assert_eq!(has(&w, dock, Good::Pottery), BAY);
}
#[test]
fn many_wares_share_the_bays_of_a_quay() {
    let goods = [Good::Pottery, Good::Oil, Good::Copper, Good::Cedar, Good::Cloth, Good::Purple, Good::Olives];
    let (d, mut w, dock) = harbour(&goods);
    days(&d, &mut w, 60);
    let quay = w.buildings.get(dock).unwrap();
    let held: Vec<i32> = goods.iter().map(|g| quay.stock[g.i()]).collect();
    assert!(held.iter().all(|n| (LOAD..=2 * BAY).contains(n)), "each has its place: {held:?}");
}
#[test]
fn a_merchant_lands_nothing_on_a_full_quay() {
    let landed = |full: bool| {
        let (d, mut w, dock) = harbour(&[]);
        w.apply(&d, &Command::Trade { good: Good::Barley, mode: Trade::Import, level: 2000 }).unwrap();
        w.apply(&d, &Command::Trade { good: Good::Tin, mode: Trade::Import, level: 2000 }).unwrap();
        for r in &mut w.city.routes {
            r.open = true;
        }
        for _ in 0..DAYS_PER_YEAR {
            if full {
                w.buildings.get_mut(dock).unwrap().stock[Good::Stone.i()] = 6000;
            }
            (0..TICKS_PER_DAY).for_each(|_| w.step(&d));
        }
        w.city.imported[Good::Barley.i()] + w.city.imported[Good::Tin.i()]
    };
    assert_eq!(landed(true), 0);
    assert!(landed(false) > 0);
}
#[test]
fn wares_are_counted_in_loads_and_food_in_measures() {
    assert_eq!([0, 40, 100, 250, 1200, 160_000].map(|n| Good::Oil.amount(n)), ["0", "0.4", "1", "2.5", "12", "1,600"]);
    assert_eq!(Good::Oil.amount(3), "0.1", "a little is not nothing");
    assert_eq!([0, 40, 1200].map(|n| Good::Barley.amount(n)), ["0", "40", "1,200"]);
    let (d, mut w) = plain();
    let goal = |text: &str, metric: &str, want| Goal { text: text.into(), metric: metric.into(), want };
    w.scenario.goals = vec![
        goal("oil", "exported.oil", 2000),
        goal("ore", "stored.iron_ore", 400),
        goal("jars", "pottery", 500),
        goal("barley", "exported.barley", 6000),
    ];
    w.city.exported[Good::Oil.i()] = 1999;
    w.city.exported[Good::Barley.i()] = 700;
    let seen: Vec<_> = w.progress(&d).into_iter().map(|g| (g.1, g.2)).collect();
    assert_eq!(seen, [(19, 20), (0, 4), (0, 5), (700, 6000)], "not reached until the last measure is sold");
}
#[test]
fn an_old_save_counts_its_goals_in_loads_too() {
    let (d, mut w) = plain();
    let goal = |text: &str, metric: &str| Goal { text: text.into(), metric: metric.into(), want: 2000 };
    w.scenario.goals = vec![
        goal("Measures of oil sold abroad", "exported.oil"),
        goal("Measures of barley sold abroad", "exported.barley"),
    ];
    let again = World::load(&d, &w.save(&d)).unwrap();
    let texts: Vec<_> = again.scenario.goals.iter().map(|g| g.text.as_str()).collect();
    assert_eq!(texts, ["Loads of oil sold abroad", "Measures of barley sold abroad"]);
}
/// All that lies on a shelf or a quay counts for a demand, whoever is on the way for it.
/// Those who come too late go home with less, or with nothing.
#[test]
fn a_demand_counts_what_others_are_on_their_way_for() {
    let (d, mut w, dock) = harbour(&[Good::Pottery]);
    let (g, shed) = (Good::Pottery, w.map.building_at(pos(23, 30)).unwrap());
    let far = build(&d, &mut w, "storehouse", 23, 12);
    w.apply(&d, &Command::Order { at: pos(23, 12), good: g, order: Order::Fetch }).unwrap();
    w.scenario.demands = vec![Demand {
        year: 99,
        month: 0,
        from: "Tyre".into(),
        good: g,
        loads: 0,
        months: 6,
        pay: 0,
        text: String::new(),
        nation: None,
    }];
    let (mut porter, mut donkey, mut n) = (false, false, 0);
    while !(porter && donkey) {
        w.step(&d);
        n += 1;
        assert!(n < 60 * TICKS_PER_DAY, "nobody goes to fetch it");
        let promised = w.buildings.get(shed).unwrap().promised[g.i()];
        let after = |home: Id| {
            let goes = |x: &Walker| x.home == Some(home) && matches!(x.job, Job::Fetch { .. });
            w.walkers.iter().any(|(_, x)| goes(x))
        };
        if promised == 0 || !(after(dock) && !porter || after(far) && !donkey) {
            continue;
        }
        (porter, donkey) = (porter || after(dock), donkey || after(far));
        let mut w = w.clone();
        let all = w.stored(&d, g) + w.on_quays(&d, g);
        assert_eq!(w.at_hand(&d, g), all);
        w.scenario.demands[0].loads = all / LOAD;
        w.city.asked = vec![Asked { demand: 0, due: 1_000_000, ready: true }];
        w.apply(&d, &Command::Send { demand: 0 }).unwrap();
        assert!(w.at_hand(&d, g) < LOAD);
        assert_eq!(proof::broken_invariants(&w, &d), Vec::<String>::new());
        days(&d, &mut w, 20);
        assert_eq!(w.buildings.get(far).unwrap().incoming[g.i()], 0);
    }
}
