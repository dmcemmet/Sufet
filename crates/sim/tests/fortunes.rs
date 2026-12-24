//! Storms, corsairs, shut harbours, and what a lost fight costs.
mod common;
use common::*;
use sim::*;

fn events(w: &mut World, d: &Defs, n: u64) -> Vec<EventKind> {
    let mut out = vec![];
    for _ in 0..n {
        days(d, w, 1);
        out.extend(w.events.drain(..).map(|e| e.kind));
    }
    out
}
fn raid(w: &mut World, men: i32) {
    w.scenario.raids =
        vec![Raid { year: 1, month: 0, from: "Raiders".into(), text: String::new(), men, ransom: 0, nation: None }];
    w.city.threats.push(Threat { raid: 0, due: w.tick });
}

#[test]
fn raiders_whom_nobody_stops_are_not_beaten_off() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    days(&d, &mut w, 20);
    let (money, people, mood) = (w.city.money, w.city.people, w.city.mood);
    raid(&mut w, 8);
    let seen = events(&mut w, &d, 120);
    let took = seen.iter().find_map(|e| match e {
        EventKind::Plundered { money, people } => Some((*money, *people)),
        _ => None,
    });
    let (silver, lost) = took.expect("they robbed the city");
    assert!(silver > money / 50 && lost > 0, "{silver} of {money}, {lost} of {people}");
    assert_eq!((w.city.raids_met, w.city.fighting), (0, false));
    assert!(w.city.mood < mood, "nobody mourned");
    assert_eq!(w.city.all_time.theft, silver);
}
#[test]
fn half_of_them_dead_the_others_run() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    let b = build(&d, &mut w, "barracks", 26, 11);
    w.apply(&d, &Command::Raise { troop: Troop::Archers }).unwrap();
    stock(&mut w, b, Good::Weapons, 1600);
    days(&d, &mut w, 150);
    w.apply(&d, &Command::Muster { company: 1, at: Some(pos(38, 9)) }).unwrap();
    days(&d, &mut w, 10);
    raid(&mut w, 10);
    let seen = events(&mut w, &d, 60);
    assert!(seen.contains(&EventKind::RaidBeaten));
    assert!(!seen.iter().any(|e| matches!(e, EventKind::Plundered { .. })));
    assert_eq!((w.city.raids_met, w.raiders()), (1, 0));
    assert!(w.city.slain >= 5);
}
#[test]
fn a_mission_never_runs_out_of_the_raids_it_asks_for() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    raid(&mut w, 6);
    w.scenario.goals = vec![Goal { metric: "raids_met".into(), want: 1, text: "Attacks beaten off".into() }];
    let seen = events(&mut w, &d, 3 * DAYS_PER_YEAR);
    let n = seen.iter().filter(|e| matches!(e, EventKind::RaidLanded { .. })).count();
    assert!((2..=4).contains(&n), "{n} raids in three years");
}
#[test]
fn a_storm_holds_the_boats_and_passes() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    road(&d, &mut w, (22, 11), (22, 38));
    let quay = build(&d, &mut w, "fishing_quay", 21, 39);
    let boats = |w: &World| w.walkers.iter().filter(|x| x.1.kind == WalkerKind::FishingBoat).count();
    let mut went = 0;
    for _ in 0..40 {
        days(&d, &mut w, 1);
        went += boats(&w);
    }
    assert!(went > 0, "no boat ever went out");
    let before = w.buildings.get(quay).unwrap().damage;
    w.blow(&d);
    assert!(w.port_closed() && w.buildings.get(quay).unwrap().damage > before);
    while boats(&w) > 0 {
        days(&d, &mut w, 1);
        assert!(w.storm(), "the boat did not come home in time");
    }
    days(&d, &mut w, 1);
    assert_eq!(boats(&w), 0);
    days(&d, &mut w, 5);
    assert!(!w.port_closed());
}
#[test]
fn corsairs_stop_the_merchants_until_they_are_paid() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    days(&d, &mut w, 2);
    assert_eq!(w.apply(&d, &Command::Toll), Err(Rejected::NothingThere));
    w.corsairs(&d);
    let toll = w.fortunes.blockade.unwrap().toll;
    days(&d, &mut w, 12);
    let ships = |w: &World| w.walkers.iter().filter(|x| x.1.kind == WalkerKind::FoeShip).count();
    assert!(ships(&w) > 0 && toll > 0);
    assert!(!w.walkers.iter().any(|x| x.1.kind == WalkerKind::Merchantman), "a merchant slipped through");
    let had = w.city.money;
    w.apply(&d, &Command::Toll).unwrap();
    assert_eq!(w.city.money, had - toll);
    days(&d, &mut w, 30);
    assert_eq!((ships(&w), w.port_closed()), (0, false));
}
#[test]
fn galleys_break_a_blockade_and_time_ends_it_too() {
    let ends = |galleys: i32| {
        let (d, mut w) = plain();
        town(&d, &mut w);
        days(&d, &mut w, 1);
        w.city.galleys = galleys;
        w.corsairs(&d);
        let start = w.day();
        while w.fortunes.blockade.is_some() {
            days(&d, &mut w, 1);
            assert!(w.day() - start < 80, "it never ended");
        }
        w.day() - start
    };
    let (fought, waited) = (ends(4), ends(0));
    assert!(fought < 30 && waited > 40, "{fought} and {waited} days");
}
#[test]
fn a_nation_with_ships_shuts_the_harbour_before_it_lands() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    raid(&mut w, 20);
    w.scenario.raids[0].nation = Some("babylon".into());
    w.city.threats[0].due = w.tick + 28 * TICKS_PER_DAY;
    days(&d, &mut w, 2);
    let b = w.fortunes.blockade.expect("nobody came");
    assert_eq!(b.nation, d.partners.iter().position(|p| p.id == "babylon").map(|i| i as u8));
    assert_eq!(w.apply(&d, &Command::Toll), Err(Rejected::NotAvailable));
    // A save made by one version finds the same nation in the next.
    let back = World::load(&d, &w.save(&d)).unwrap();
    assert_eq!((back.hash(), back.fortunes.blockade.unwrap().nation), (w.hash(), b.nation));
}
#[test]
fn taxes_and_wages_are_felt() {
    let mood = |rate: i32, wage: i32| {
        let (d, mut w) = plain();
        town(&d, &mut w);
        w.apply(&d, &Command::Tax { rate }).unwrap();
        w.apply(&d, &Command::Wage { rate: d.rules.wage + wage }).unwrap();
        days(&d, &mut w, 40);
        (w.city.mood, w.zeal(), w.attraction())
    };
    let (fair, heavy, mean) = (mood(9, 0), mood(20, 0), mood(9, -30));
    assert!(fair.0 > heavy.0 + 15 && fair.0 > mean.0 + 15, "{fair:?} {heavy:?} {mean:?}");
    assert!(fair.2 > heavy.2 && fair.1 > heavy.1 && fair.1 > mean.1);
}
#[test]
fn a_city_short_of_hands_is_told_so_but_not_every_month() {
    let (d, mut w) = plain();
    hamlet(&d, &mut w, 4);
    days(&d, &mut w, 60);
    for i in 0..5 {
        build(&d, &mut w, "clay_pit", 26 + i * 3, 11);
    }
    days(&d, &mut w, 1);
    let digging: i32 = w.buildings.iter().filter(|b| d.b(b.1.def).id == "clay_pit").map(|b| b.1.workers).sum();
    assert!(digging > 0, "a trade stands still");
    build(&d, &mut w, "watchpost", 1, 9);
    build(&d, &mut w, "mason", 0, 9);
    let seen = events(&mut w, &d, DAYS_PER_YEAR);
    let n = seen.iter().filter(|e| matches!(e, EventKind::ShortOfHands { .. })).count();
    assert!((1..=2).contains(&n), "told {n} times");
}
#[test]
fn an_empty_town_fills_again_under_a_better_governor() {
    let (d, mut w) = plain();
    hamlet(&d, &mut w, 10);
    build(&d, &mut w, "watchpost", 1, 9);
    build(&d, &mut w, "mason", 0, 9);
    w.apply(&d, &Command::Tax { rate: 25 }).unwrap();
    w.apply(&d, &Command::Wage { rate: 0 }).unwrap();
    days(&d, &mut w, 2 * DAYS_PER_YEAR);
    assert_eq!((w.city.people, w.attraction()), (0, 0));
    w.apply(&d, &Command::Tax { rate: 8 }).unwrap();
    w.apply(&d, &Command::Wage { rate: d.rules.wage }).unwrap();
    days(&d, &mut w, 60);
    assert!(w.city.people > 40, "{} came", w.city.people);
}
