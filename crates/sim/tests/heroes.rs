//! Heroes, the beasts they slay, and what they are sent to do.
use sim::*;
mod common;
use common::*;

fn legend(beast: &str) -> Omen {
    Omen { beast: beast.into(), year: 0, month: 0, text: "It is here.".into() }
}
/// A town with a hall, in which any hero is content.
fn famous() -> (Defs, World, Id) {
    let (mut d, mut w) = plain();
    d.lore.heroes.iter_mut().for_each(|h| h.wants.truncate(1));
    town(&d, &mut w);
    w.legends.known = vec![0, 1, 2, 3];
    let hall = build(&d, &mut w, "hero_hall", 24, 11);
    days(&d, &mut w, 1);
    w.events.clear();
    (d, w, hall)
}
fn call(d: &Defs, w: &mut World, hero: &str) {
    w.city.arrived += 700 - w.city.people;
    let more = 700 - w.city.people;
    let house = w.buildings.iter().find(|(_, b)| b.house.is_some()).unwrap().0;
    w.buildings.get_mut(house).unwrap().house.as_mut().unwrap().people += more;
    w.city.people = 700;
    w.apply(d, &Command::CallHero { hero: hero.into() }).unwrap();
}
fn arrive(d: &Defs, w: &mut World, hero: &str) {
    call(d, w, hero);
    days(d, w, 13);
    let i = d.lore.hero(hero).unwrap();
    assert_eq!(w.legends.champion(i).unwrap().at, Whereabouts::Here);
}
fn happened(w: &World, f: impl Fn(&EventKind) -> bool) -> bool {
    w.events.iter().any(|e| f(&e.kind))
}

#[test]
fn heroes_come_only_when_called_to_a_hall_with_all_they_ask_for() {
    let (d, mut w) = plain();
    let ask = Command::CallHero { hero: "kadmos".into() };
    assert!(!w.may_build(HALL) || w.legends.known.contains(&3));
    w.legends.known = vec![];
    assert!(!w.may_build(HALL), "no hall where no hero is known");
    assert_eq!(w.apply(&d, &ask), Err(Rejected::NotAvailable));
    w.legends.known = vec![3];
    assert_eq!(w.apply(&d, &ask), Err(Rejected::NoHall));
    town(&d, &mut w);
    build(&d, &mut w, "hero_hall", 24, 11);
    days(&d, &mut w, 1);
    assert_eq!(w.apply(&d, &ask), Err(Rejected::HeroAsksMore));
    let wants = w.hero_wants(&d, 3);
    assert_eq!(wants.len(), 3);
    assert!(wants[0].1 >= 300 && wants[0].2 == 600, "{wants:?}");
}
#[test]
fn a_called_hero_walks_in_and_strolls_about() {
    let (d, mut w, _) = famous();
    call(&d, &mut w, "aqhat");
    assert_eq!(w.metric(&d, "heroes", None), Some(1));
    assert_eq!(w.apply(&d, &Command::CallHero { hero: "aqhat".into() }), Err(Rejected::NotAvailable), "once");
    assert_eq!(w.apply(&d, &Command::CallHero { hero: "kadmos".into() }), Err(Rejected::NoHall), "one to a hall");
    assert!(w.hero_walker(0).is_none(), "still on the way");
    days(&d, &mut w, 12);
    let at = w.walkers.get(w.hero_walker(0).unwrap()).unwrap();
    assert!(at.tile.dist(w.map.land_entry) < 8, "comes from the edge of the map");
    let mut strolls = 0;
    for _ in 0..60 {
        days(&d, &mut w, 1);
        let out = w.hero_walker(0).and_then(|i| w.walkers.get(i));
        strolls += out.is_some_and(|w| matches!(w.job, Job::Stroll { .. })) as i32;
    }
    assert!(strolls > 2, "{strolls}");
}
#[test]
fn a_beast_sleeps_then_pulls_down_two_buildings_and_sleeps_again() {
    let (d, mut w, _) = famous();
    w.tick = 0;
    w.legends.omens = vec![Omen { month: 1, ..legend("lion") }];
    let until = |w: &mut World, n: u64| days(&d, w, n);
    until(&mut w, 16);
    assert_eq!(w.legends.dens.len(), 1);
    let den = w.legends.dens[0];
    let near = w.buildings.iter().map(|(_, b)| b.at.dist(den.lair)).min().unwrap();
    assert!(near >= 8, "{near} tiles from a house");
    let before = w.buildings.len();
    until(&mut w, 70);
    assert_eq!(w.buildings.len(), before, "asleep");
    until(&mut w, 40);
    let eaten = w.events.iter().filter(|e| matches!(e.kind, EventKind::Ravaged { .. })).count();
    assert_eq!(eaten, 2);
    let lion = w.walkers.get(den.walker).unwrap();
    assert!(matches!(lion.job, Job::Lie { until, .. } if until > w.tick) && lion.tile == den.lair, "{:?}", lion.job);
    assert!(w.city.causes[MoodCause::War.i()] < 0, "the people are afraid");
}
#[test]
fn only_the_right_hero_slays_a_beast() {
    for (n, hero) in ["aqhat", "pughat", "iolaos", "kadmos"].into_iter().enumerate() {
        let (d, mut w, _) = famous();
        let beast = d.lore.heroes[n].slays.clone();
        let other = d.lore.heroes[(n + 1) % 4].slays.clone();
        arrive(&d, &mut w, hero);
        // A month begins, and two beasts with it.
        let n = 16 - w.day() % 16 - 1;
        days(&d, &mut w, n);
        let next = w.date().month + 1;
        w.legends.omens = vec![Omen { month: next, ..legend(&beast) }, Omen { month: next, ..legend(&other) }];
        days(&d, &mut w, 60);
        assert_eq!(w.metric(&d, &format!("beast.{beast}"), None), Some(1), "{hero} and {beast}");
        assert_eq!(w.metric(&d, &format!("beast.{other}"), None), Some(0), "{hero} and {other}");
        assert_eq!(w.legends.dens.len(), 1);
        assert!(happened(&w, |e| matches!(e, EventKind::BeastSlain { .. })));
    }
}
#[test]
fn a_wounded_hero_goes_home_and_heals() {
    let (d, mut w, _) = famous();
    arrive(&d, &mut w, "iolaos");
    let n = 16 - w.day() % 16 - 1;
    days(&d, &mut w, n);
    w.legends.omens = vec![Omen { month: w.date().month + 1, ..legend("litan") }];
    days(&d, &mut w, 1);
    let litan = w.legends.dens[0].walker;
    let mut hurt = false;
    for _ in 0..60 {
        // It will not die today.
        w.walkers.get_mut(litan).unwrap().health = 5000;
        days(&d, &mut w, 1);
        hurt |= matches!(w.legends.champions[0].at, Whereabouts::Hurt(_));
    }
    assert!(hurt && happened(&w, |e| matches!(e, EventKind::HeroHurt { .. })));
    assert_eq!(w.legends.champions.len(), 1, "heroes do not die");
}
#[test]
fn heroes_fight_raiders() {
    let (d, mut w, _) = famous();
    arrive(&d, &mut w, "pughat");
    let (from, text) = ("Thieves".into(), String::new());
    w.scenario.raids = vec![Raid { year: 0, month: 0, from, men: 3, ransom: 0, text, nation: None }];
    w.city.threats = vec![Threat { raid: 0, due: w.tick }];
    days(&d, &mut w, 25);
    assert!(w.city.slain >= 2, "{} slain", w.city.slain);
}
#[test]
fn quests_take_a_hero_away_and_bring_something_back() {
    let (d, mut w, hall) = famous();
    let quest = Quest {
        id: "bow".into(),
        hero: "aqhat".into(),
        year: 0,
        month: 0,
        from: "Danel".into(),
        name: "The bow".into(),
        text: "Fetch it.".into(),
        done: "Fetched.".into(),
        months: 3,
        goods: vec![(Good::Oil, 1)],
        silver: 500,
        renown: 7,
    };
    w.legends.quests = vec![quest];
    let go = Command::Quest { quest: 0 };
    assert_eq!(w.apply(&d, &go), Err(Rejected::HeroNotHere));
    arrive(&d, &mut w, "aqhat");
    assert_eq!(w.apply(&d, &go), Err(Rejected::NotEnoughGoods));
    let store = build(&d, &mut w, "storehouse", 28, 11);
    stock(&mut w, store, Good::Oil, 100);
    let renown = w.city.renown;
    w.apply(&d, &go).unwrap();
    assert_eq!(w.apply(&d, &go), Err(Rejected::NothingThere), "once is enough");
    days(&d, &mut w, 40);
    assert!(w.hero_walker(0).is_none(), "gone");
    assert_eq!(w.metric(&d, "quest.bow", None), Some(0));
    let money = w.city.all_time.tribute;
    days(&d, &mut w, 9);
    assert_eq!((w.city.all_time.tribute - money, w.city.renown - renown), (500, 7));
    assert_eq!(w.metric(&d, "quests", None), Some(1));
    // Without a hall there is no hero.
    let at = w.buildings.get(hall).unwrap().at;
    w.apply(&d, &Command::Clear { from: at, to: at }).unwrap();
    days(&d, &mut w, 1);
    assert_eq!(w.metric(&d, "hero.aqhat", None), Some(0));
    assert!(happened(&w, |e| matches!(e, EventKind::HeroLeft { .. })));
}
#[test]
fn each_hero_has_a_gift() {
    let (d, mut w, _) = famous();
    arrive(&d, &mut w, "pughat");
    // The same city on the same day, but with somebody else in the hall.
    let mut bare = w.clone();
    bare.legends.champions[0].hero = 0;
    let grown = |mut w: World| {
        let farm = build(&d, &mut w, "barley_farm", 30, 14);
        road(&d, &mut w, (30, 10), (30, 13));
        let (before, year) = (w.city.made[Good::Barley.i()], DAYS_PER_YEAR);
        days(&d, &mut w, year);
        assert!(w.buildings.get(farm).is_some());
        w.city.made[Good::Barley.i()] - before
    };
    let (with, without) = (grown(w), grown(bare));
    assert!(with * 100 > without * 115, "{with} against {without}");
}
#[test]
fn stories_are_saved_with_the_city() {
    let (d, mut w, _) = famous();
    w.legends.omens = vec![Omen { month: 1, ..legend("serpent") }];
    call(&d, &mut w, "kadmos");
    days(&d, &mut w, 16);
    let mut again = World::load(&d, &w.save(&d)).unwrap();
    assert_eq!(again.hash(), w.hash());
    days(&d, &mut w, 20);
    days(&d, &mut again, 20);
    assert_eq!(again.hash(), w.hash());
}
#[test]
fn beasts_let_loose_come_one_by_one_in_an_order_of_their_own() {
    let (d, _) = plain();
    let order = |seed| {
        let (_, mut w) = plain();
        w.let_beasts_loose(&d, seed);
        assert!(w.legends.omens.windows(2).all(|o| o[1].year == o[0].year + 3));
        w.legends.omens.iter().map(|o| o.beast.clone()).collect::<Vec<_>>()
    };
    let (a, b) = (order(1), order(2));
    assert_eq!(a.len(), d.lore.beasts.len());
    assert_ne!(a, b);
}
#[test]
fn a_beast_spares_the_only_building_of_its_kind() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    let only = |w: &World| {
        let mut n = std::collections::BTreeMap::new();
        w.buildings.iter().for_each(|(_, b)| *n.entry(b.def).or_insert(0) += 1);
        n.into_iter().filter(|(_, n)| *n == 1).map(|(k, _)| k).collect::<Vec<_>>()
    };
    let before = only(&w);
    assert!(!before.is_empty());
    w.foretell(Omen { month: 1, ..legend("lion") });
    days(&d, &mut w, 8 * DAYS_PER_MONTH);
    assert!(happened(&w, |e| matches!(e, EventKind::Ravaged { .. })), "it has eaten");
    assert!(before.iter().all(|k| w.buildings.iter().any(|(_, b)| b.def == *k)), "something is gone for good");
}
