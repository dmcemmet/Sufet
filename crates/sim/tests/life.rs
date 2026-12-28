//! Homes, work, patrols, goods, risk and mood, each on a plain map.
mod common;
use common::*;
use sim::*;

#[test]
fn settlers_come_and_houses_grow_with_water_and_food() {
    let (d, mut w) = plain();
    hamlet(&d, &mut w, 8);
    days(&d, &mut w, 60);
    assert_eq!(metric(&d, &w, "atleast2"), 8, "huts need water alone");
    assert_eq!(metric(&d, &w, "atleast3"), 0, "cabins need food");
    build(&d, &mut w, "watchpost", 9, 9);
    build(&d, &mut w, "mason", 11, 9);
    road(&d, &mut w, (20, 11), (20, 38));
    build(&d, &mut w, "fishing_quay", 20, 39);
    build(&d, &mut w, "granary", 21, 14);
    build(&d, &mut w, "bazaar", 18, 8);
    days(&d, &mut w, 192);
    assert!(metric(&d, &w, "atleast3") >= 6, "fed houses become cabins");
}
#[test]
fn a_house_without_a_road_stays_empty() {
    let (d, mut w) = plain();
    let id = build(&d, &mut w, "house", 5, 20);
    days(&d, &mut w, 40);
    assert_eq!(w.city.people, 0);
    assert_eq!(w.explain(&d, id), [Reason::NoRoad]);
}
#[test]
fn houses_decline_when_their_water_goes() {
    let (d, mut w) = plain();
    hamlet(&d, &mut w, 4);
    days(&d, &mut w, 60);
    assert_eq!(metric(&d, &w, "atleast2"), 4);
    for x in [3, 9] {
        w.apply(&d, &Command::Clear { from: pos(x, 13), to: pos(x, 13) }).unwrap();
    }
    days(&d, &mut w, 60);
    assert_eq!(metric(&d, &w, "atleast2"), 0);
}
#[test]
fn workers_come_only_by_road_and_by_priority() {
    let (d, mut w) = plain();
    hamlet(&d, &mut w, 4);
    let near = build(&d, &mut w, "watchpost", 20, 11);
    let apart = build(&d, &mut w, "watchpost", 40, 30);
    days(&d, &mut w, 60);
    assert_eq!(w.buildings.get(near).unwrap().workers, 6);
    assert_eq!(w.buildings.get(apart).unwrap().workers, 0);
    // The far one has a road of its own, and then people who live beside it.
    road(&d, &mut w, (36, 31), (44, 31));
    days(&d, &mut w, 2);
    assert_eq!(w.buildings.get(apart).unwrap().workers, 0);
    assert_eq!(w.explain(&d, apart), [Reason::NoWorkersLinked]);
    // More posts than people: each sector is sure of half its part, and the rest
    // goes to the first one.
    for i in 0..3 {
        build(&d, &mut w, "clay_pit", 26 + i * 3, 11);
    }
    let first = |w: &World, s: Sector| w.city.priorities[0] == s;
    w.apply(&d, &Command::Priority { sector: Sector::Industry, rank: 0 }).unwrap();
    days(&d, &mut w, 2);
    assert!(first(&w, Sector::Industry));
    let left = w.buildings.get(near).unwrap().workers;
    assert!((1..4).contains(&left), "industry has left {left}");
    w.apply(&d, &Command::Priority { sector: Sector::Safety, rank: 0 }).unwrap();
    days(&d, &mut w, 2);
    assert_eq!(w.buildings.get(near).unwrap().workers, 6);
}
#[test]
fn patrols_take_the_least_used_way_and_the_preview_is_true() {
    let (d, mut w) = plain();
    hamlet(&d, &mut w, 4);
    road(&d, &mut w, (20, 11), (20, 20));
    let id = build(&d, &mut w, "watchpost", 15, 9);
    days(&d, &mut w, 20);
    // Every street is walked within a few rounds.
    let seen: std::collections::BTreeSet<Pos> = w.preview_patrols(&d, id, 4).concat().into_iter().collect();
    assert!(seen.contains(&pos(20, 18)) && seen.contains(&pos(2, 10)) && seen.contains(&pos(40, 10)));
    // Wait for the next patrol to leave, then compare its path with the preview.
    while w.buildings.get(id).unwrap().roamer.is_some() {
        w.step(&d);
    }
    let promised = w.preview_patrols(&d, id, 1).remove(0);
    let mut walked = vec![];
    while walked.len() < 25 {
        w.step(&d);
        if let Some(x) = w.buildings.get(id).unwrap().roamer.and_then(|r| w.walkers.get(r))
            && walked.last() != Some(&x.tile)
        {
            walked.push(x.tile);
        }
    }
    let skip = promised.iter().position(|p| *p == walked[0]).unwrap();
    assert_eq!(walked, promised[skip..skip + 25]);
}
#[test]
fn a_gatepost_turns_patrols_but_not_travellers() {
    let (d, mut w) = plain();
    hamlet(&d, &mut w, 4);
    let id = build(&d, &mut w, "watchpost", 9, 9);
    w.apply(&d, &Command::Gatepost { at: pos(12, 10) }).unwrap();
    let far = w.preview_patrols(&d, id, 6).concat().into_iter().map(|p| p.x).max().unwrap();
    assert_eq!(far, 11);
    days(&d, &mut w, 30);
    assert!(w.city.people > 0, "settlers came through the gate");
}
#[test]
fn clearing_a_gatepost_leaves_the_road() {
    let (d, mut w) = plain();
    hamlet(&d, &mut w, 4);
    let at = pos(12, 10);
    let clear = Command::Clear { from: at, to: at };
    w.apply(&d, &Command::Gatepost { at }).unwrap();
    w.apply(&d, &clear).unwrap();
    assert!(w.map.is_road(at) && !w.map.gate[w.map.i(at)]);
    w.apply(&d, &clear).unwrap();
    assert!(!w.map.is_road(at));
}
#[test]
fn one_order_holds_for_all_that_a_store_can_take() {
    let (d, mut w) = plain();
    for (kind, x, food) in [("storehouse", 24, false), ("granary", 30, true)] {
        let id = build(&d, &mut w, kind, x, 11);
        let at = pos(x, 11);
        for order in [Order::Refuse, Order::Accept] {
            w.apply(&d, &Command::Order { at, good: Good::Clay, order: Order::Fetch }).unwrap();
            w.apply(&d, &Command::OrderAll { at, order }).unwrap();
            let b = w.buildings.get(id).unwrap();
            for g in Good::ALL.iter().filter(|g| g.is_food() == food) {
                assert_eq!(b.orders[g.i()], order, "{kind} {g:?}");
            }
        }
        // One of them can still be ordered by itself.
        let good = if food { Good::Fish } else { Good::Clay };
        w.apply(&d, &Command::Order { at, good, order: Order::Refuse }).unwrap();
        assert_eq!(w.buildings.get(id).unwrap().orders.iter().filter(|o| **o == Order::Refuse).count(), 1);
    }
    build(&d, &mut w, "clay_pit", 20, 11);
    for at in [pos(20, 11), pos(2, 2)] {
        assert!(w.apply(&d, &Command::OrderAll { at, order: Order::Refuse }).is_err());
    }
}
#[test]
fn a_store_takes_in_no_more_of_a_good_than_it_may() {
    let (d, mut w) = plain();
    hamlet(&d, &mut w, 8);
    let granary = build(&d, &mut w, "granary", 20, 11);
    let fold = build(&d, &mut w, "goat_fold", 24, 11);
    let (at, good) = (pos(20, 11), Good::Cheese);
    w.apply(&d, &Command::Most { at, good, units: Some(300) }).unwrap();
    let mut most = 0;
    for _ in 0..TICKS_PER_DAY * 120 {
        w.step(&d);
        w.buildings.get_mut(fold).unwrap().stock[good.i()] = 400;
        let b = w.buildings.get(granary).unwrap();
        assert!(b.stock[good.i()] + b.incoming[good.i()] <= 300);
        most = most.max(b.stock[good.i()]);
    }
    assert_eq!(most, 300, "it takes in that much");
    let all = Command::Most { at, good, units: Some(99_999) };
    w.apply(&d, &all).unwrap();
    assert!(w.buildings.get(granary).unwrap().most.is_empty(), "as much as fits is no limit");
    // Not for wares in a granary, not for nothing at all, and only in a store.
    for (at, good, units) in [(at, Good::Clay, 400), (at, good, 0), (pos(24, 11), good, 300), (pos(2, 2), good, 300)] {
        assert!(w.apply(&d, &Command::Most { at, good, units: Some(units) }).is_err());
    }
}
#[test]
fn a_good_can_be_had_only_where_its_ore_lies() {
    let (mut d, mut w) = plain();
    assert!(w.can_have(&d, Good::Cheese));
    d.partners.clear();
    w.map.ore.fill(None);
    assert!(!w.can_have(&d, Good::IronOre) && !w.can_have(&d, Good::Iron), "no ore on this plain");
    let i = w.map.i(pos(5, 5));
    w.map.ore[i] = Some(Good::IronOre);
    assert!(w.can_have(&d, Good::IronOre));
}
#[test]
fn what_a_house_needs_is_told_once() {
    let wants = |need| Reason::Wants { need, tier: "Villa".into() };
    let all = [Need::Ware(Good::Oil), Need::Visit(Service::Healer), Need::Ware(Good::Pottery), Need::Beauty].map(wants);
    let told = points(&all);
    let [(_, head, below)] = &told[..] else { panic!("{told:?}") };
    assert_eq!(head, "To become a villa it needs:");
    let lines = ["from a bazaar seller: olive oil, pottery", "a visiting healer", "pleasanter surroundings"];
    assert_eq!(below, &lines);
    // One thing alone is still a sentence.
    let one = points(&all[3..]);
    assert_eq!(one[0].1, "To become a villa: pleasanter surroundings.");
    assert!(one[0].2.is_empty());
}
#[test]
fn a_bazaar_tells_how_each_good_fares() {
    let (d, mut w) = plain();
    hamlet(&d, &mut w, 6);
    let granary = build(&d, &mut w, "granary", 20, 11);
    let shop = build(&d, &mut w, "bazaar", 26, 11);
    let of = |w: &World, g: Good| w.wares(&d, shop).into_iter().find(|x| x.good == g).unwrap();
    assert!(w.wares(&d, granary).is_empty(), "only a bazaar has a stall");
    let fish = Good::Fish;
    assert_eq!(of(&w, fish), Ware { good: fish, here: 0, stored: 0, supply: Supply::Missing });
    w.buildings.get_mut(granary).unwrap().stock[fish.i()] = 900;
    assert_eq!(of(&w, fish).supply, Supply::Waits);
    // The buyer goes for it, and carries what he was sent for until it lies on the stall.
    let mut seen = vec![];
    for _ in 0..4000 {
        w.step(&d);
        let now = of(&w, fish);
        if let Supply::Coming(n) = now.supply {
            assert!(n > 0);
        }
        let kind = std::mem::discriminant(&now.supply);
        if seen.last() != Some(&kind) {
            seen.push(kind);
        }
        if now.here > 0 {
            break;
        }
    }
    let kinds = [Supply::Waits, Supply::Coming(1), Supply::OnSale].map(|s| std::mem::discriminant(&s));
    assert!(seen.ends_with(&kinds[1..]) && seen.len() <= 3, "{seen:?}");
    let mut set = |here: i32, stored: i32| {
        for (id, n) in [(shop, here), (granary, stored)] {
            let b = w.buildings.get_mut(id).unwrap();
            (b.stock[fish.i()], b.promised[fish.i()], b.courier) = (n, 0, None);
        }
        of(&w, fish)
    };
    assert_eq!(set(250, 0), Ware { good: fish, here: 250, stored: 0, supply: Supply::OnSale });
    assert_eq!(set(50, 0).supply, Supply::RunsOut);
    assert_eq!(set(50, 300).supply, Supply::OnSale);
    // Nobody here lives well enough to ask for the finest goods.
    let all = w.wares(&d, shop);
    assert!(all.iter().any(|x| x.supply == Supply::Unwanted && !x.good.is_food()), "{all:?}");
}
#[test]
fn a_bazaar_sends_one_buyer_for_food_and_one_for_wares() {
    let (d, mut w) = plain();
    hamlet(&d, &mut w, 6);
    let granary = build(&d, &mut w, "granary", 20, 11);
    let store = build(&d, &mut w, "storehouse", 24, 11);
    let shop = build(&d, &mut w, "bazaar", 28, 11);
    let wares = [Good::Pottery, Good::Oil, Good::Linen];
    for g in [Good::Fish, Good::Barley, Good::Cheese] {
        w.buildings.get_mut(granary).unwrap().stock[g.i()] = 700;
    }
    for g in wares {
        w.buildings.get_mut(store).unwrap().stock[g.i()] = 800;
    }
    // Families that ask for all three.
    for id in w.buildings.ids() {
        if let Some(h) = &mut w.buildings.get_mut(id).unwrap().house {
            h.tier = 5;
        }
    }
    w.buildings.get_mut(shop).unwrap().stock[Good::Linen.i()] = 10;
    let late = |w: &World| w.explain(&d, shop).contains(&Reason::BuyersLate);
    assert!(late(&w), "most of it lies in the stores: {:?}", w.wares(&d, shop));
    let mut both = false;
    for _ in 0..TICKS_PER_DAY * 60 {
        w.step(&d);
        let out: Vec<_> = w.wares(&d, shop).into_iter().filter(|x| matches!(x.supply, Supply::Coming(_))).collect();
        assert!(out.iter().filter(|x| x.good.is_food()).count() <= 1 && out.len() <= 2, "{out:?}");
        both |= out.len() == 2;
    }
    assert!(both, "they go at the same time");
    assert!(!late(&w), "{:?}", w.wares(&d, shop));
}
#[test]
fn a_store_keeps_its_orders() {
    let (d, mut w) = plain();
    hamlet(&d, &mut w, 6);
    build(&d, &mut w, "clay_pit", 20, 11);
    let s = build(&d, &mut w, "storehouse", 24, 11);
    let refuse = Command::Order { at: pos(24, 11), good: Good::Clay, order: Order::Refuse };
    w.apply(&d, &refuse).unwrap();
    days(&d, &mut w, 80);
    assert_eq!(w.buildings.get(s).unwrap().stock[Good::Clay.i()], 0);
    w.apply(&d, &Command::Order { at: pos(24, 11), good: Good::Clay, order: Order::Accept }).unwrap();
    days(&d, &mut w, 40);
    assert!(w.buildings.get(s).unwrap().stock[Good::Clay.i()] > 0);
}
#[test]
fn a_storehouse_bay_holds_one_good() {
    let (d, mut w) = plain();
    let id = build(&d, &mut w, "storehouse", 5, 5);
    let b = w.buildings.get_mut(id).unwrap();
    b.stock[Good::Clay.i()] = 1;
    // One unit takes a whole bay: seven are left, and the rest of its own.
    assert_eq!(store_room(b, false, 3200, Good::Oil), 7 * BAY);
    assert_eq!(store_room(b, false, 3200, Good::Clay), 8 * BAY - 1);
    b.stock[Good::Oil.i()] = 7 * BAY;
    assert_eq!(store_room(b, false, 3200, Good::Pottery), 0);
}
#[test]
fn unwatched_streets_burn_and_watched_ones_do_not() {
    let fires = |watched: bool| {
        let (d, mut w) = plain();
        hamlet(&d, &mut w, 8);
        if watched {
            build(&d, &mut w, "watchpost", 9, 9);
            build(&d, &mut w, "mason", 11, 9);
        }
        let mut n = 0;
        for _ in 0..400 * TICKS_PER_DAY {
            w.step(&d);
            n += w
                .events
                .iter()
                .filter(|e| matches!(e.kind, EventKind::Fire { .. } | EventKind::Collapsed { .. }))
                .count();
            w.events.clear();
        }
        n
    };
    assert!(fires(false) > 0);
    assert_eq!(fires(true), 0);
}
#[test]
fn exports_leave_by_ship_and_only_above_the_level() {
    let (d, mut w) = plain();
    hamlet(&d, &mut w, 10);
    road(&d, &mut w, (22, 11), (22, 38));
    build(&d, &mut w, "dock", 21, 39);
    let s = build(&d, &mut w, "storehouse", 23, 30);
    let g = Good::Pottery.i();
    w.buildings.get_mut(s).unwrap().stock[g] = 1000;
    w.city.made[g] = 1000;
    w.apply(&d, &Command::Trade { good: Good::Pottery, mode: Trade::Export, level: 400 }).unwrap();
    days(&d, &mut w, 192);
    assert_eq!((w.city.exported[g], w.buildings.get(s).unwrap().stock[g]), (600, 400));
    assert_eq!(w.city.all_time.exports, 660);
}
#[test]
fn harsh_rule_empties_the_city() {
    let (d, mut w) = plain();
    hamlet(&d, &mut w, 10);
    days(&d, &mut w, 100);
    let people = w.city.people;
    assert!(people > 60 && w.attraction() > 0);
    w.apply(&d, &Command::Tax { rate: 25 }).unwrap();
    w.apply(&d, &Command::Wage { rate: 0 }).unwrap();
    days(&d, &mut w, 500);
    assert!(w.city.mood < -20 && w.attraction() == 0);
    assert!(w.city.people < people / 2, "{} of {people} stayed", w.city.people);
}
#[test]
fn cisterns_fill_in_winter_only_and_less_in_a_drought() {
    let stored = |rain: Vec<(u32, i32)>| {
        let (d, mut w) = plain();
        w.scenario.rain = rain;
        hamlet(&d, &mut w, 4);
        let c = build(&d, &mut w, "cistern", 12, 11);
        // From June to the last day of October, then on to April.
        days(&d, &mut w, 5 * 16);
        let before = w.buildings.get(c).unwrap().water;
        days(&d, &mut w, 5 * 16 - 1);
        assert_eq!(w.buildings.get(c).unwrap().water, before, "rain in summer");
        days(&d, &mut w, 6 * 16);
        w.buildings.get(c).unwrap().water - before
    };
    let (full, dry) = (stored(vec![]), stored(vec![(1, 50)]));
    assert!(full > 200 && dry * 3 < full * 2, "{full} and {dry}");
}
#[test]
fn late_demands_cost_favour_and_end_in_dismissal() {
    let (d, mut w) = plain();
    let ask = |year, month| Demand {
        year,
        month,
        from: "Assyria".into(),
        good: Good::Oil,
        loads: 5,
        months: 2,
        pay: 0,
        text: String::new(),
        nation: None,
    };
    w.scenario.demands = vec![ask(0, 2), ask(0, 5), ask(0, 8)];
    days(&d, &mut w, 6 * 16);
    assert_eq!(w.city.favour, 30);
    days(&d, &mut w, 80);
    assert!(w.city.over, "favour {}", w.city.favour);
    assert_eq!(w.apply(&d, &Command::Tax { rate: 5 }), Err(Rejected::CityIsOver));
}
#[test]
fn a_city_without_people_is_given_up_after_two_years() {
    let (d, mut w) = plain();
    hamlet(&d, &mut w, 4);
    let homes: Vec<_> = w.buildings.iter().filter(|(_, b)| b.house.is_some()).map(|(_, b)| b.at).collect();
    days(&d, &mut w, 32);
    for at in homes {
        w.apply(&d, &Command::Clear { from: at, to: at }).unwrap();
    }
    w.events.clear();
    let mut told = vec![];
    for month in 1..=23 {
        days(&d, &mut w, DAYS_PER_MONTH);
        // There is no house left, so better wages alone would bring nobody.
        assert!(!w.events.iter().any(|e| e.kind == EventKind::Deserted));
        told.extend(w.events.drain(..).filter(|e| e.kind == EventKind::NoHomes).map(|_| month));
    }
    assert!(!w.city.over && told.len() == 2 && told[1] - told[0] == 11, "told in {told:?}");
    days(&d, &mut w, 2 * DAYS_PER_MONTH);
    assert!(w.city.over && w.downfall() == Some(Downfall::Deserted));
}
#[test]
fn a_gift_to_the_king_wins_back_favour_twice_a_year() {
    let (d, mut w) = plain();
    w.city.favour = 42;
    let money = w.city.money;
    w.apply(&d, &Command::Homage).unwrap();
    assert_eq!((w.city.favour, w.city.money, w.city.this_year.tribute), (48, money - 400, -400));
    assert_eq!(w.apply(&d, &Command::Homage), Err(Rejected::EnoughGifts));
    days(&d, &mut w, 6 * 16);
    w.apply(&d, &Command::Homage).unwrap();
    assert_eq!(w.city.favour, 54);
    days(&d, &mut w, 6 * 16);
    w.city.money = 399;
    assert_eq!(w.apply(&d, &Command::Homage), Err(Rejected::NotEnoughMoney));
}
#[test]
fn goals_are_won_once() {
    let (d, mut w) = plain();
    w.scenario.goals = vec![Goal { text: "people".into(), metric: "people".into(), want: 8 }];
    build(&d, &mut w, "house", 5, 11);
    let mut wins = 0;
    for _ in 0..60 * TICKS_PER_DAY {
        w.step(&d);
        wins += w.events.drain(..).filter(|e| e.kind == EventKind::Won).count();
    }
    assert_eq!(wins, 1);
}
#[test]
fn settlers_never_walk_across_a_plot() {
    let (d, mut w) = plain();
    // Rows on both sides of the road, and one behind that is two tiles from it.
    for x in 0..8 {
        build(&d, &mut w, "house", 10 + x * 2, 8);
        build(&d, &mut w, "house", 10 + x * 2, 11);
        build(&d, &mut w, "house", 10 + x * 2, 5);
    }
    let mut seen = 0;
    for _ in 0..40 * TICKS_PER_DAY {
        w.step(&d);
        for (_, s) in w.walkers.iter().filter(|(_, s)| s.kind == WalkerKind::Settler) {
            seen += 1;
            assert!(w.map.building_at(s.tile).is_none() && w.map.building_at(s.next).is_none(), "{:?}", s.tile);
        }
    }
    assert!(seen > 100 && w.city.people > 60, "{seen} sightings, {} people", w.city.people);
}
/// A cart that finds its goal gone brings its load home, where the shelf may
/// have been filled in the meantime. No store may ever hold more than it can.
#[test]
fn a_cart_that_comes_back_does_not_overfill_its_store() {
    for (kind, good, all) in [("granary", Good::Fish, 2400), ("storehouse", Good::Oil, 3200)] {
        let (d, mut w) = plain();
        hamlet(&d, &mut w, 6);
        let from = build(&d, &mut w, kind, 20, 11);
        let to = build(&d, &mut w, kind, 34, 11);
        let i = good.i();
        w.buildings.get_mut(from).unwrap().stock[i] = all;
        w.city.made[i] += all;
        w.apply(&d, &Command::Order { at: pos(20, 11), good, order: Order::Empty }).unwrap();
        let out =
            |w: &World| w.walkers.iter().any(|(_, x)| x.cargo.is_some_and(|c| c.0 == good) && x.home == Some(from));
        for _ in 0..200 * TICKS_PER_DAY {
            if out(&w) {
                break;
            }
            w.step(&d);
        }
        assert!(out(&w), "{kind}: nobody carries anything away");
        // The shelf is taken by others, and the goal is torn down.
        let b = w.buildings.get_mut(from).unwrap();
        let more = all - b.stock[i];
        b.stock[i] = all;
        w.city.made[i] += more;
        let gone = w.buildings.get(to).unwrap().at;
        w.apply(&d, &Command::Clear { from: gone, to: gone }).unwrap();
        for _ in 0..60 {
            days(&d, &mut w, 1);
            let b = w.buildings.get(from).unwrap();
            assert!(b.stock[i] <= all, "{kind}: {} of {all}", b.stock[i]);
        }
    }
}
#[test]
fn the_shelves_are_counted_in_loads_and_in_bays() {
    let (d, mut w) = plain();
    let id = build(&d, &mut w, "granary", 5, 5);
    let b = w.buildings.get_mut(id).unwrap();
    assert_eq!(shelves(b, true, 2400), (0, 2400));
    (b.stock[Good::Fish.i()], b.stock[Good::Barley.i()]) = (250, 60);
    assert_eq!(shelves(b, true, 2400), (310, 2400));
    assert_eq!(store_room(b, true, 2400, Good::Fish), 2090);
    // Scraps of three goods and a bay and a bit of a fourth: five bays.
    b.stock = [0; Good::N];
    for (g, n) in [(Good::Oil, 1), (Good::Clay, 100), (Good::Pottery, 400), (Good::Copper, 401)] {
        b.stock[g.i()] = n;
    }
    assert_eq!(shelves(b, false, 3200), (5, 8));
}

/// Full danger is not the disaster yet: it strikes within some days, never on the
/// same one, and help that comes before that is in time.
#[test]
fn a_danger_at_its_height_waits_some_days_before_it_strikes() {
    let wait = |seed: u64| {
        let (d, mut w) = plain();
        build(&d, &mut w, "potter", 9, 11);
        w.rng = Rng::new(seed);
        let id = w.map.building_at(pos(9, 11)).unwrap();
        w.buildings.get_mut(id).unwrap().fire = RISK_FULL;
        assert_eq!(w.explain(&d, id)[0], Reason::FireSoon, "the player can read of it");
        (1..200)
            .find(|_| {
                days(&d, &mut w, 1);
                let b = w.buildings.get(id).unwrap();
                assert!(b.fire <= RISK_FULL);
                b.burning > 0
            })
            .expect("it burns in the end")
    };
    let all: Vec<i32> = (1..=40).map(wait).collect();
    let mean = all.iter().sum::<i32>() / 40;
    assert!((4..=13).contains(&mean), "{all:?}");
    assert!(all.iter().filter(|n| **n > 3).count() > 20, "most leave time for help: {all:?}");
}
#[test]
fn a_fire_and_an_illness_are_felt_next_door() {
    let (d, mut w) = plain();
    // The one in trouble, its neighbour, and one farther down the street.
    let [bad, near, far] = [4, 6, 12].map(|x| build(&d, &mut w, "house", x, 11));
    let start = w.clone();
    let after = |fire: bool, ill: bool| {
        let mut w = start.clone();
        for id in [bad, near, far] {
            let h = w.buildings.get_mut(id).unwrap().house.as_mut().unwrap();
            // Content, as in a city that has stood for a while.
            (h.people, h.mood) = (8, 32);
        }
        (w.city.people, w.city.arrived, w.city.left) = (24, 24, 0);
        let b = w.buildings.get_mut(bad).unwrap();
        b.burning = if fire { 20 } else { 0 };
        b.house.as_mut().unwrap().ill = if ill { 20 } else { 0 };
        days(&d, &mut w, 8);
        [near, far].map(|id| {
            let b = w.buildings.get(id).unwrap();
            let h = b.house.as_ref().unwrap();
            (b.fire, b.damage, h.sickness, h.mood)
        })
    };
    let ([calm, calm_far], [hot, hot_far], [caught, caught_far]) =
        (after(false, false), after(true, false), after(false, true));
    assert!(hot.0 > calm.0 + 60 && hot.1 > calm.1 + 30 && hot.3 < calm.3, "{hot:?} {calm:?}");
    assert!(caught.2 > calm.2 + 60 && caught.3 < calm.3, "{caught:?} {calm:?}");
    // It does not reach across the street's length.
    assert!(hot_far.0 < calm_far.0 + 30 && caught_far.2 == calm_far.2);
}
#[test]
fn a_household_lies_ill_until_a_healer_comes() {
    let (d, mut w) = plain();
    hamlet(&d, &mut w, 6);
    days(&d, &mut w, 60);
    let id = w.map.building_at(pos(6, 11)).unwrap();
    let ill = |w: &World| w.buildings.get(id).unwrap().house.as_ref().unwrap().ill;
    w.buildings.get_mut(id).unwrap().house.as_mut().unwrap().ill = 200;
    assert!(w.explain(&d, id).contains(&Reason::Ill));
    days(&d, &mut w, 20);
    assert_eq!(ill(&w), 180, "nobody helps");
    build(&d, &mut w, "healer", 9, 8);
    days(&d, &mut w, 90);
    assert_eq!(ill(&w), 0);
}
#[test]
fn a_house_needs_a_road_right_beside_it() {
    let (d, mut w) = plain();
    let [beside, behind] = [(4, 11), (4, 13)].map(|(x, y)| build(&d, &mut w, "house", x, y));
    // At the corner is not beside.
    road(&d, &mut w, (20, 11), (20, 13));
    let corner = build(&d, &mut w, "house", 21, 14);
    days(&d, &mut w, 90);
    let of = |id: Id| w.buildings.get(id).unwrap();
    assert!(of(beside).door.is_some() && of(beside).house.as_ref().unwrap().people > 0);
    for id in [behind, corner] {
        assert_eq!((of(id).door, of(id).house.as_ref().unwrap().people), (None, 0));
        assert_eq!(w.explain(&d, id)[0], Reason::NoRoad);
    }
}
