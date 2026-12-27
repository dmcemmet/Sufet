//! Industry, trade abroad, gods, culture, great works and war.
mod common;
use common::*;
use sim::*;

// Raw materials and workshops

#[test]
fn mines_need_their_own_ore_and_woodcutters_a_wood() {
    let (d, w) = plain();
    let can = |kind: &str, x, y| w.can_place(&d.buildings[d.find(kind).unwrap()], pos(x, y));
    assert_eq!(can("copper_mine", 37, 1), Ok(()));
    assert_eq!(can("copper_mine", 43, 1), Err(Rejected::NeedsCopper));
    assert_eq!(can("iron_mine", 41, 1), Ok(()));
    assert_eq!(can("iron_mine", 37, 1), Err(Rejected::NeedsIron));
    assert_eq!(can("silver_mine", 44, 1), Ok(()));
    assert_eq!(can("silver_mine", 41, 1), Err(Rejected::NeedsSilver));
    assert_eq!(can("quarry", 39, 1), Ok(()));
    assert_eq!(can("quarry", 39, 0), Ok(()), "wholly in the rock");
    assert_eq!(can("quarry", 39, 2), Err(Rejected::NeedsRock), "beside it is not enough");
    assert_eq!(can("copper_mine", 38, 2), Err(Rejected::NeedsCopper));
    assert_eq!(can("potter", 39, 1), Err(Rejected::NotBuildable), "nothing else stands on rock");
    assert_eq!(can("quarry", 10, 20), Err(Rejected::NeedsRock));
    assert_eq!(can("woodcutters", 31, 4), Ok(()));
    assert_eq!(can("woodcutters", 10, 20), Err(Rejected::NeedsTrees));
}
#[test]
fn woodcutters_walk_to_the_trees_and_bring_timber() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    road(&d, &mut w, (33, 9), (33, 6));
    let camp = build(&d, &mut w, "woodcutters", 31, 5);
    let store = build(&d, &mut w, "storehouse", 34, 6);
    let mut out = false;
    for _ in 0..192 {
        days(&d, &mut w, 1);
        out |= w.walkers.iter().any(|(_, x)| x.kind == WalkerKind::Woodcutter && w.map.tree[w.map.i(x.tile)]);
    }
    assert!(out, "nobody was seen among the trees");
    let made = w.city.made[Good::Cedar.i()];
    assert!((900..=1200).contains(&made), "{made} measures in a year");
    assert!(has(&w, store, Good::Cedar) >= 800);
    assert!(has(&w, camp, Good::Cedar) < 200);
}
#[test]
fn a_foundry_wants_both_metals_in_their_measure() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    let f = build(&d, &mut w, "foundry", 30, 11);
    stock(&mut w, f, Good::Copper, 400);
    days(&d, &mut w, 60);
    assert_eq!(has(&w, f, Good::Bronze), 0, "no bronze without tin");
    assert!(w.explain(&d, f).contains(&Reason::NoRawMaterial { good: Good::Tin }));
    stock(&mut w, f, Good::Tin, 50);
    days(&d, &mut w, 192);
    let made = w.city.made[Good::Bronze.i()];
    assert_eq!(made, 300, "fifty of tin go into three hundred of bronze");
    assert_eq!((w.city.used[Good::Copper.i()], w.city.used[Good::Tin.i()]), (300, 50));
}
#[test]
fn iron_becomes_weapons_by_way_of_two_workshops() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    let bloom = build(&d, &mut w, "bloomery", 28, 11);
    build(&d, &mut w, "blacksmith", 32, 11);
    let s = build(&d, &mut w, "storehouse", 36, 11);
    stock(&mut w, s, Good::IronOre, 800);
    stock(&mut w, s, Good::Cedar, 800);
    days(&d, &mut w, 300);
    assert!(w.city.made[Good::Iron.i()] >= 400, "{}", w.city.made[Good::Iron.i()]);
    assert!(w.city.made[Good::Weapons.i()] >= 200);
    assert!(w.city.used[Good::Cedar.i()] > 0, "smelting burns timber");
    assert!(w.buildings.get(bloom).is_some());
}
#[test]
fn the_mint_turns_ore_into_shekels() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    let m = build(&d, &mut w, "mint", 30, 11);
    assert!(w.explain(&d, m).contains(&Reason::NoRawMaterial { good: Good::SilverOre }));
    stock(&mut w, m, Good::SilverOre, 200);
    days(&d, &mut w, 150);
    assert_eq!((w.city.all_time.mint, has(&w, m, Good::SilverOre)), (280, 0));
    assert_eq!(metric(&d, &w, "minted"), 280);
}

// Surroundings

#[test]
fn the_wind_carries_a_stench_downwind() {
    let (d, mut w) = plain();
    w.scenario.wind = (0, -1);
    build(&d, &mut w, "dyeworks", 20, 25);
    let at = |x, y| w.stench[w.map.i(pos(x, y))];
    assert!(at(21, 24) > at(21, 19) && at(21, 19) > 0, "it fades with distance");
    assert_eq!(at(21, 33), 0, "upwind is clean");
    assert!(at(21, 28) > 0, "but not next door");
    assert_eq!(at(33, 24), 0);
    assert!(w.desire[w.map.i(pos(21, 19))] < 0);
}
#[test]
fn gardens_please_a_household_and_industry_does_not() {
    let mood = |kind: &str| {
        let (d, mut w) = plain();
        let h = build(&d, &mut w, "house", 10, 11);
        build(&d, &mut w, "well", 9, 11);
        for i in 0..3 {
            if !kind.is_empty() {
                build(&d, &mut w, kind, 8 + i * 3, 14);
            }
        }
        days(&d, &mut w, 100);
        let b = w.buildings.get(h).unwrap();
        (b.house.as_ref().unwrap().mood, w.city.causes[MoodCause::Beauty.i()])
    };
    let (fair, plain, foul) = (mood("lotus_pool"), mood(""), mood("potter"));
    assert!(fair.0 > plain.0 && plain.0 > foul.0, "{fair:?} {plain:?} {foul:?}");
    assert!(fair.1 > 0 && foul.1 < 0);
}
#[test]
fn a_stele_must_be_earned() {
    let (d, mut w) = plain();
    let stele = |x| Command::Build { kind: "stele".into(), at: pos(x, 5) };
    assert_eq!(w.apply(&d, &stele(5)), Err(Rejected::NotEarned));
    w.city.peak = 600;
    assert_eq!(w.apply(&d, &stele(5)), Ok(()));
    assert_eq!(w.apply(&d, &stele(7)), Err(Rejected::NotEarned));
}

// Culture and great houses

#[test]
fn a_court_of_letters_waits_for_a_school() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    let court = build(&d, &mut w, "letters_court", 24, 11);
    days(&d, &mut w, 40);
    assert_eq!(w.explain(&d, court), [Reason::NoPerformers]);
    assert_eq!(w.buildings.get(court).unwrap().patrols, 0);
    build(&d, &mut w, "scribal_school", 28, 11);
    days(&d, &mut w, 90);
    let b = w.buildings.get(court).unwrap();
    assert!(b.troupe > 0 && b.patrols > 0);
    let taught = |w: &World| {
        w.buildings
            .iter()
            .filter_map(|(_, b)| b.house.as_ref())
            .filter(|h| h.services[Service::Letters.i()] > 0)
            .count()
    };
    assert!(taught(&w) >= 5, "scribes call at the houses");
    // Without a school the court falls silent again.
    w.apply(&d, &Command::Clear { from: pos(28, 11), to: pos(29, 12) }).unwrap();
    days(&d, &mut w, 220);
    assert_eq!(w.explain(&d, court), [Reason::NoPerformers]);
}
#[test]
fn better_houses_ask_for_more_kinds_of_culture() {
    let (d, mut w) = plain();
    let h = build(&d, &mut w, "house", 10, 11);
    let culture = |w: &World, tier| {
        let b = w.buildings.get(h).unwrap();
        w.lacks(&d, b, tier).into_iter().find(|n| matches!(n, Need::Culture { .. }))
    };
    let merchant = d.tiers.iter().position(|t| t.name == "Merchant's house").unwrap();
    assert_eq!(culture(&w, merchant), Some(Need::Culture { have: 0, want: 2 }));
    let s = &mut w.buildings.get_mut(h).unwrap().house.as_mut().unwrap().services;
    s[Service::Music.i()] = 9;
    s[Service::Faith.i()] = 9;
    assert_eq!(culture(&w, merchant), Some(Need::Culture { have: 1, want: 2 }), "a priest is not culture");
    assert_eq!(culture(&w, merchant - 1), None);
}
#[test]
fn the_great_families_want_beauty_stores_and_comfort() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    let plot = Command::Build { kind: "great_house".into(), at: pos(30, 11) };
    assert_eq!(w.apply(&d, &plot), Err(Rejected::NeedsBeauty));
    for x in [30, 32] {
        build(&d, &mut w, "lotus_pool", x, 14);
        build(&d, &mut w, "lotus_pool", x, 8);
    }
    assert_eq!(w.apply(&d, &plot), Err(Rejected::NeedsStores));
    let s = build(&d, &mut w, "storehouse", 36, 11);
    stock(&mut w, s, Good::Pottery, 400);
    stock(&mut w, s, Good::Oil, 400);
    assert_eq!(w.apply(&d, &plot), Err(Rejected::NeedsStores), "and linen");
    stock(&mut w, s, Good::Linen, 400);
    assert_eq!(w.apply(&d, &plot), Ok(()));
    let id = w.map.building_at(pos(30, 11)).unwrap();
    let before = w.city.workforce;
    days(&d, &mut w, 25);
    let h = |w: &World| w.buildings.get(id).unwrap().house.as_ref().unwrap().people;
    assert!(d.tiers[w.buildings.get(id).unwrap().house.as_ref().unwrap().tier as usize].elite);
    assert!(h(&w) > 0, "a family moved in");
    assert!(w.city.workforce >= before && w.city.workforce <= (w.city.people - h(&w)) * d.rules.workforce / 100);
    // Nobody brings them food or wares, so they leave rather than decline.
    let left = w.city.left;
    days(&d, &mut w, 40);
    assert!(w.city.left >= left + 10);
}

// Gods

#[test]
fn a_god_blesses_a_city_that_keeps_a_temple() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    assert_eq!(w.apply(&d, &Command::Feast { god: God::Baal, scale: Scale::Common }), Err(Rejected::NoTemple));
    let normal = w.rainfall();
    build(&d, &mut w, "temple_baal", 26, 11);
    days(&d, &mut w, 200);
    assert!(w.blessed(God::Baal), "devotion {:?}", w.city.devotion);
    assert!(!w.blessed(God::Melqart), "the others take no interest, and no offence");
    assert_eq!(w.rainfall(), normal * 120 / 100);
    let (money, was) = (w.city.money, w.city.devotion[God::Baal.i()]);
    let cost = w.feast_cost(Scale::Common);
    w.apply(&d, &Command::Feast { god: God::Baal, scale: Scale::Common }).unwrap();
    assert_eq!(w.city.money, money - cost);
    assert!(w.city.devotion[God::Baal.i()] > was);
    assert_eq!(w.apply(&d, &Command::Feast { god: God::Baal, scale: Scale::Common }), Err(Rejected::TooSoon));
}

// Great works and ships

#[test]
fn a_monument_rises_stage_by_stage() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    let id = build(&d, &mut w, "palace", 26, 11);
    let s = build(&d, &mut w, "storehouse", 32, 11);
    assert!(matches!(w.explain(&d, id)[0], Reason::ShortOfWorkers { .. } | Reason::NeedsMaterial { .. }));
    let again = Command::Build { kind: "palace".into(), at: pos(26, 20) };
    assert_eq!(w.apply(&d, &again), Err(Rejected::OnlyOne));
    stock(&mut w, s, Good::Stone, 800);
    days(&d, &mut w, 80);
    assert_eq!(w.buildings.get(id).unwrap().stage, 1);
    assert!(w.explain(&d, id).contains(&Reason::NeedsMaterial { good: Good::Cedar, units: 400 }));
    stock(&mut w, s, Good::Stone, 800);
    stock(&mut w, s, Good::Cedar, 1200);
    stock(&mut w, s, Good::Cloth, 200);
    assert_eq!((metric(&d, &w, "done.palace"), w.city.favour), (0, 50));
    days(&d, &mut w, 200);
    assert_eq!((metric(&d, &w, "done.palace"), w.city.favour), (1, 60), "kings like a splendid friend");
    assert_eq!(w.explain(&d, id), [Reason::MonumentDone]);
    assert_eq!(w.buildings.get(id).unwrap().workers, 0, "the builders have gone home");
    assert_eq!(w.boons(&d).collect::<Vec<_>>(), [Boon::Rule(20)]);
}
#[test]
fn a_shipyard_builds_ships_that_earn_more() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    shore_road(&d, &mut w, 26);
    let y = build(&d, &mut w, "shipyard", 23, 39);
    stock(&mut w, y, Good::Cedar, 600);
    stock(&mut w, y, Good::Linen, 200);
    days(&d, &mut w, 130);
    assert_eq!(w.city.ships, 1);
    let send = |add| Command::Ship { partner: "tyre".into(), add };
    assert_eq!(w.apply(&d, &send(false)), Err(Rejected::NoShip));
    assert_eq!(w.apply(&d, &Command::Ship { partner: "egypt".into(), add: true }), Err(Rejected::NotAvailable));
    w.apply(&d, &send(true)).unwrap();
    assert_eq!((w.city.ships, w.city.routes[0].ships), (0, 1));
    build(&d, &mut w, "dock", 18, 39);
    let s = build(&d, &mut w, "storehouse", 23, 30);
    stock(&mut w, s, Good::Pottery, 200);
    w.apply(&d, &Command::Trade { good: Good::Pottery, mode: Trade::Export, level: 0 }).unwrap();
    days(&d, &mut w, 192);
    assert_eq!(w.city.all_time.exports, 2 * 143, "a third more than strangers pay");
}

// Trade abroad

#[test]
fn a_caravan_trades_at_the_storehouse() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    let s = build(&d, &mut w, "storehouse", 26, 11);
    stock(&mut w, s, Good::Oil, 500);
    w.apply(&d, &Command::Trade { good: Good::Oil, mode: Trade::Export, level: 200 }).unwrap();
    w.apply(&d, &Command::Trade { good: Good::Wool, mode: Trade::Import, level: 300 }).unwrap();
    days(&d, &mut w, 40);
    assert_eq!(w.city.exported[Good::Oil.i()], 0, "no route, no caravan");
    let money = w.city.money;
    let open = Command::Route { partner: "damascus".into() };
    w.apply(&d, &open).unwrap();
    assert_eq!(w.city.money, money - 500);
    assert_eq!(w.apply(&d, &open), Err(Rejected::NotAvailable));
    days(&d, &mut w, 60);
    assert_eq!(w.city.exported[Good::Oil.i()], 300, "down to the level and no further");
    assert_eq!(has(&w, s, Good::Wool), 300);
}
/// A dock kept full of these goods, from new year to new year with these partners.
fn a_year_at_the_quay(goods: &[Good], partners: &[&str]) -> World {
    let (d, mut w) = plain();
    town(&d, &mut w);
    shore_road(&d, &mut w, 22);
    let dock = build(&d, &mut w, "dock", 18, 39);
    for p in partners {
        w.apply(&d, &Command::Route { partner: (*p).into() }).unwrap();
    }
    for g in goods {
        w.apply(&d, &Command::Trade { good: *g, mode: Trade::Export, level: 0 }).unwrap();
    }
    let year = w.date().year + 1;
    while w.date().year < year || w.date().month < 11 {
        let quay = w.buildings.get_mut(dock).unwrap();
        (quay.fire, quay.damage) = (0, 0);
        goods.iter().for_each(|g| quay.stock[g.i()] = 1200);
        w.step(&d);
        (1..TICKS_PER_DAY).for_each(|_| w.step(&d));
    }
    w
}
#[test]
fn merchants_spread_their_holds_over_everything_for_sale() {
    let w = a_year_at_the_quay(&[Good::Pottery, Good::Oil, Good::Copper], &[]);
    let sold = [Good::Pottery, Good::Oil, Good::Copper].map(|g| w.city.exported[g.i()]);
    assert!(sold.iter().all(|n| *n >= 500), "{sold:?}");
}
#[test]
fn partners_take_turns_at_the_berth() {
    let w = a_year_at_the_quay(&[Good::Cedar], &["egypt", "cyprus"]);
    let sold: Vec<i32> = w.city.routes.iter().filter(|r| r.open).map(|r| r.traded[Good::Cedar.i()]).collect();
    assert!(sold.len() == 3 && sold.iter().all(|n| *n > 0), "{sold:?}");
}
#[test]
fn a_dock_keeps_three_porters_on_the_road() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    shore_road(&d, &mut w, 22);
    build(&d, &mut w, "dock", 18, 39);
    let s = build(&d, &mut w, "storehouse", 23, 30);
    stock(&mut w, s, Good::Pottery, 1500);
    w.apply(&d, &Command::Trade { good: Good::Pottery, mode: Trade::Export, level: 0 }).unwrap();
    let mut most = 0;
    for _ in 0..20 * TICKS_PER_DAY {
        w.step(&d);
        most = most.max(w.walkers.iter().filter(|x| x.1.kind == WalkerKind::Porter).count());
    }
    assert_eq!(most, 3);
}
#[test]
fn partners_belong_to_their_age() {
    let (d, mut w) = plain();
    let known = |w: &World| {
        d.partners.iter().enumerate().filter(|(i, _)| w.knows(&d, *i)).map(|p| p.1.id.as_str()).collect::<Vec<_>>()
    };
    w.scenario.year = 1070;
    assert!(known(&w).contains(&"egypt") && !known(&w).contains(&"assyria"));
    w.scenario.year = 450;
    assert!(!known(&w).contains(&"assyria") && !known(&w).contains(&"israel"));
    w.scenario.partners = vec!["cyprus".into()];
    assert_eq!(known(&w), ["cyprus"]);
}

// War

fn raid(w: &mut World, men: i32, ransom: i32) {
    let text = String::new();
    w.scenario.raids = vec![Raid { year: 0, month: 11, from: "Libyans".into(), men, ransom, text, nation: None }];
}
#[test]
fn a_raid_is_seen_coming_and_can_be_bought_off() {
    let (d, mut w) = plain();
    hamlet(&d, &mut w, 4);
    raid(&mut w, 6, 300);
    days(&d, &mut w, 5 * 16);
    assert_eq!(w.city.threats.len(), 1);
    let money = w.city.money;
    w.apply(&d, &Command::Ransom { threat: 0 }).unwrap();
    assert_eq!(w.city.money, money - 300);
    days(&d, &mut w, 130);
    assert_eq!((w.raiders(), w.city.raids_met), (0, 0));
}
#[test]
fn an_undefended_city_is_robbed_and_burnt() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    let s = build(&d, &mut w, "storehouse", 26, 11);
    stock(&mut w, s, Good::Pottery, 800);
    raid(&mut w, 8, 0);
    assert!(w.apply(&d, &Command::Ransom { threat: 0 }).is_err());
    let mut sacked = 0;
    for _ in 0..16 * 20 {
        days(&d, &mut w, 1);
        sacked += w.events.drain(..).filter(|e| matches!(e.kind, EventKind::Sacked { .. })).count();
    }
    assert!(sacked >= 3, "{sacked} buildings were sacked");
    assert!(w.city.lost[Good::Pottery.i()] > 0);
    assert!(!w.city.fighting, "they went home in the end");
}
#[test]
fn trained_companies_and_towers_beat_a_raid() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    assert_eq!(w.apply(&d, &Command::Raise { troop: Troop::Spearmen }), Err(Rejected::NoBarracks));
    let b = build(&d, &mut w, "barracks", 26, 11);
    build(&d, &mut w, "tower", 36, 11);
    w.apply(&d, &Command::Raise { troop: Troop::Spearmen }).unwrap();
    w.apply(&d, &Command::Raise { troop: Troop::Archers }).unwrap();
    assert_eq!(w.apply(&d, &Command::Raise { troop: Troop::Spearmen }), Err(Rejected::NoCaptain));
    assert_eq!(w.apply(&d, &Command::Raise { troop: Troop::Archers }), Err(Rejected::NoBarracks));
    let post = Some(pos(38, 9));
    assert_eq!(w.apply(&d, &Command::Muster { company: 1, at: post }), Err(Rejected::NoSoldiers));
    stock(&mut w, b, Good::Weapons, 1600);
    raid(&mut w, 10, 0);
    days(&d, &mut w, 180);
    assert_eq!(w.soldiers(), 32);
    assert!(w.city.all_time.army > 0, "soldiers are paid");
    assert!(!w.walkers.iter().any(|(_, x)| x.kind.is_soldier()), "they stay indoors until called");
    for company in [1, 2] {
        w.apply(&d, &Command::Muster { company, at: post }).unwrap();
    }
    while w.city.raids_met == 0 {
        days(&d, &mut w, 1);
        assert!(w.day() < 260, "{} raiders left", w.raiders());
    }
    assert!(w.city.slain >= 8, "{} fell", w.city.slain);
    assert!(w.soldiers() > 16);
    for company in [1, 2] {
        w.apply(&d, &Command::Muster { company, at: None }).unwrap();
    }
    days(&d, &mut w, 20);
    assert!(!w.walkers.iter().any(|(_, x)| x.kind.is_soldier()));
}
#[test]
fn walls_hold_raiders_until_they_are_breached() {
    let (d, mut w) = plain();
    hamlet(&d, &mut w, 6);
    for y in 0..40 {
        let at = pos(28, y);
        if w.map.is_road(at) {
            w.apply(&d, &Command::Gatepost { at }).unwrap();
        } else {
            let _ = w.apply(&d, &Command::Build { kind: "wall".into(), at });
        }
    }
    raid(&mut w, 6, 0);
    let mut first = None;
    for _ in 0..16 * 14 {
        days(&d, &mut w, 1);
        for e in w.events.drain(..) {
            if matches!(e.kind, EventKind::Breach | EventKind::Sacked { .. }) {
                first.get_or_insert(e.kind);
            }
        }
    }
    assert_eq!(first, Some(EventKind::Breach), "nobody got in before the wall was broken");
}
/// Cliffs on both sides leave only the gate, which raiders must walk to.
#[test]
fn raiders_walk_to_a_gate_and_break_it() {
    let (d, mut w) = plain();
    hamlet(&d, &mut w, 6);
    for y in 0..40 {
        let at = pos(28, y);
        if w.map.is_road(at) {
            w.apply(&d, &Command::Gatepost { at }).unwrap();
        } else {
            let i = w.map.i(at);
            w.map.terrain[i] = Terrain::Rock;
        }
    }
    raid(&mut w, 6, 0);
    // Nobody fights fires here, so the raiders come before the first one.
    w.scenario.raids[0].month = 7;
    let mut seen = vec![];
    for _ in 0..16 * 14 {
        days(&d, &mut w, 1);
        seen.extend(w.events.drain(..).map(|e| e.kind));
    }
    let breach = seen.iter().position(|e| *e == EventKind::Breach).expect("the gate falls");
    let sacked = seen.iter().position(|e| matches!(e, EventKind::Sacked { .. })).expect("then they plunder");
    assert!(breach < sacked);
    assert!(seen.contains(&EventKind::RaidOver));
}
#[test]
fn clay_is_dug_where_it_lies_and_anywhere_on_maps_that_show_none() {
    let (d, mut w) = plain();
    let can = |w: &World, kind: &str, x, y| w.can_place(&d.buildings[d.find(kind).unwrap()], pos(x, y));
    assert_eq!(can(&w, "clay_pit", 10, 12), Ok(()), "a map from before there was clay ground");
    for p in [pos(20, 12), pos(20, 13), pos(21, 13)] {
        let i = w.map.i(p);
        w.map.ore[i] = Some(Good::Clay);
    }
    // The map learns of it when it is read again, as from a save.
    let w = World::load(&d, &w.save(&d)).unwrap();
    assert!(w.map.has_clay);
    assert_eq!(can(&w, "clay_pit", 10, 12), Err(Rejected::NeedsClay));
    assert_eq!(can(&w, "clay_pit", 20, 12), Ok(()));
    assert_eq!(can(&w, "clay_pit", 19, 12), Ok(()), "half of it will do");
    assert_eq!(can(&w, "clay_pit", 21, 12), Err(Rejected::NeedsClay), "a quarter will not");
    assert_eq!(can(&w, "potter", 20, 12), Ok(()), "others may stand there too");
    assert_eq!(can(&w, "copper_mine", 20, 12), Err(Rejected::NeedsCopper));
    assert!(TileMap::parse("k,\nE,").unwrap().has_clay);
}

#[test]
fn trade_stops_when_the_amount_for_the_year_is_reached() {
    let sold = |yearly: Option<i32>| {
        let (d, mut w) = plain();
        town(&d, &mut w);
        let s = build(&d, &mut w, "storehouse", 26, 11);
        stock(&mut w, s, Good::Oil, 1000);
        w.apply(&d, &Command::Deal { good: Good::Oil, mode: Trade::Export, yearly }).unwrap();
        w.apply(&d, &Command::Route { partner: "damascus".into() }).unwrap();
        days(&d, &mut w, 60);
        w.traded(Good::Oil)
    };
    assert!(sold(None) >= 2 * LOAD);
    assert_eq!(sold(Some(LOAD)), LOAD);
    assert_eq!(sold(Some(0)), 0);
    let (d, mut w) = plain();
    let deal = Command::Deal { good: Good::Pottery, mode: Trade::Export, yearly: Some(-1) };
    assert_eq!(w.apply(&d, &deal), Err(Rejected::BadValue));
    // What an older city bought up to a level it now buys by the year.
    w.apply(&d, &Command::Trade { good: Good::Tin, mode: Trade::Import, level: 800 }).unwrap();
    w.deal_by_year();
    assert_eq!(w.city.yearly.get(&Good::Tin), Some(&800));
}
