//! Colonies, voyages, festivals, games, ferries, tombs, earthquakes and score.
mod common;
use common::*;
use sim::*;

/// A town in the dry season with a ship, silver and full stores.
fn port() -> (Defs, World) {
    let (d, mut w) = plain();
    town(&d, &mut w);
    let granary = build(&d, &mut w, "granary", 24, 7);
    let stores = [build(&d, &mut w, "storehouse", 28, 7), build(&d, &mut w, "storehouse", 32, 7)];
    stock(&mut w, granary, Good::Barley, 1600);
    for g in [Good::Cedar, Good::Pottery, Good::Oil, Good::Cloth] {
        stock(&mut w, stores[(g == Good::Oil) as usize], g, 800);
    }
    w.city.ships = 2;
    days(&d, &mut w, 4 * DAYS_PER_MONTH);
    (d, w)
}
fn send(id: &str, escort: bool) -> Command {
    Command::Venture { id: id.into(), escort }
}
/// Send the same ship from copies of a city until one voyage ends as wanted.
fn until(d: &Defs, w: &World, id: &str, months: u64, want: impl Fn(&EventKind) -> bool) -> World {
    for seed in 0..60 {
        let mut w = w.clone();
        w.rng = Rng::new(seed);
        w.apply(d, &send(id, false)).unwrap();
        w.events.clear();
        days(d, &mut w, months * DAYS_PER_MONTH + 1);
        if w.events.iter().any(|e| want(&e.kind)) {
            return w;
        }
    }
    panic!("sixty voyages, and none ended so");
}

#[test]
fn a_colony_takes_people_goods_and_a_ship_and_then_trades() {
    let (d, w) = port();
    let i = nation(&d, "kition");
    assert!(!w.knows(&d, i), "nobody has founded it");
    let (people, cedar) = (w.city.people, w.stored(&d, Good::Cedar));
    let mut early = w.clone();
    early.apply(&d, &send("found_kition", false)).unwrap();
    assert_eq!(early.city.people, people - 24);
    assert_eq!(early.stored(&d, Good::Cedar), cedar - 200);
    assert_eq!(early.apply(&d, &send("found_kition", false)), Err(Rejected::NotAvailable), "it is on its way");
    let w = until(&d, &w, "found_kition", 3, |e| matches!(e, EventKind::ColonyFounded { .. }));
    assert!(w.knows(&d, i) && w.trades(i) && w.city.routes[i].open);
    assert_eq!(
        (w.is_colony(i), w.relation(i).stance, w.city.ships),
        (true, Stance::Vassal, 1),
        "the ship stays with them"
    );
    assert_eq!(metric(&d, &w, "colonies"), 1);
    assert!(!w.can_venture(&d, d.ventures.iter().position(|v| v.id == "found_kition").unwrap()));
}
#[test]
fn a_ship_needs_everything_on_its_list() {
    let (d, w) = port();
    let no = |f: &dyn Fn(&mut World), id: &str, escort| {
        let mut w = w.clone();
        f(&mut w);
        w.apply(&d, &send(id, escort)).unwrap_err()
    };
    assert_eq!(no(&|w| w.city.ships = 0, "found_kition", false), Rejected::NoShip);
    assert_eq!(no(&|_| {}, "found_kition", true), Rejected::NoGalley);
    assert_eq!(no(&|w| w.city.money = 10, "found_kition", false), Rejected::NotEnoughMoney);
    assert_eq!(no(&|w| w.city.people = 60, "found_kition", false), Rejected::TooFewPeople);
    assert_eq!(no(&|_| {}, "africa", false), Rejected::NotAvailable);
    assert_eq!(no(&|w| w.tick = 0, "found_kition", false), Rejected::SeaClosed);
    let empty = |w: &mut World| w.buildings.iter_mut().for_each(|(_, b)| b.stock = [0; Good::N]);
    assert_eq!(no(&empty, "found_kition", false), Rejected::NotEnoughGoods);
}
#[test]
fn a_neglected_colony_breaks_away_and_gifts_win_it_back() {
    let (d, w) = port();
    let i = nation(&d, "kition");
    let mut w = until(&d, &w, "found_kition", 3, |e| matches!(e, EventKind::ColonyFounded { .. }));
    let mut kept = w.clone();
    let mut years = 0;
    while !w.relation(i).revolt {
        days(&d, &mut w, DAYS_PER_YEAR);
        w.city.money = w.city.money.max(3000);
        w.city.start_money = w.city.money - w.city.all_time.net();
        years += 1;
        assert!(years < 9, "it never broke away: {}", w.relation(i).regard);
    }
    assert!(years >= 3, "it lost patience in {years} years");
    assert_eq!((w.trades(i), w.is_colony(i), w.relation(i).revolt), (false, true, true));
    for _ in 0..3 {
        w.apply(&d, &Command::Gift { nation: "kition".into() }).unwrap();
        days(&d, &mut w, 1);
    }
    assert!(w.trades(i), "regard {}", w.relation(i).regard);
    // One present a year is enough to be remembered.
    for _ in 0..years {
        kept.apply(&d, &Command::Gift { nation: "kition".into() }).unwrap();
        days(&d, &mut kept, DAYS_PER_YEAR);
    }
    assert!(!kept.relation(i).revolt && kept.relation(i).regard > 60);
}
#[test]
fn ships_come_home_rich_or_empty_or_not_at_all() {
    let (d, w) = port();
    let rich = until(&d, &w, "isles", 12, |e| matches!(e, EventKind::VoyageHome { .. }));
    assert_eq!((rich.city.renown, rich.city.ships), (12, 2));
    assert_eq!(metric(&d, &rich, "voyages"), 1);
    let vain = until(&d, &w, "isles", 12, |e| matches!(e, EventKind::VoyageVain { .. }));
    assert_eq!((vain.city.renown, vain.city.ships), (4, 2));
    let lost = until(&d, &w, "isles", 12, |e| matches!(e, EventKind::VoyageLost { .. }));
    assert_eq!((lost.city.renown, lost.city.ships), (0, 1));
    let i = d.ventures.iter().position(|v| v.id == "isles").unwrap();
    assert!(lost.can_venture(&d, i) && !rich.can_venture(&d, i));
    assert_eq!((w.danger(&d, i, false), w.danger(&d, i, true)), (16, 8));
}
#[test]
fn an_earlier_city_is_remembered() {
    let (d, mut w) = plain();
    let i = nation(&d, "qart");
    w.inherit(&d, "qart", 80);
    assert!(w.knows(&d, i) && w.trades(i));
    assert_eq!((w.is_colony(i), w.relation(i).stance, w.relation(i).regard), (true, Stance::Friend, 80));
    w.inherit(&d, "egypt", 0);
    assert_eq!(w.city.colonies.len(), 1, "Egypt is nobody's colony");
}

// Festivals and games

#[test]
fn a_great_festival_takes_months_and_ends_in_the_square() {
    let (d, mut w) = port();
    let feast = |scale| Command::Feast { god: God::Melqart, scale };
    assert_eq!(w.apply(&d, &feast(Scale::Common)), Err(Rejected::NoTemple));
    build(&d, &mut w, "temple", 23, 11);
    days(&d, &mut w, 2);
    assert_eq!(w.apply(&d, &feast(Scale::Great)), Err(Rejected::NoSquare));
    let square = build(&d, &mut w, "square", 30, 11);
    let (oil, need) = (w.stored(&d, Good::Oil), w.feast_goods(Scale::Grand)[1].1 * LOAD);
    w.apply(&d, &feast(Scale::Grand)).unwrap();
    assert_eq!(w.stored(&d, Good::Oil), oil - need, "lamps burn oil");
    assert_eq!(w.apply(&d, &feast(Scale::Common)), Err(Rejected::TooSoon));
    let before = w.city.devotion[0];
    let revellers = |w: &World| {
        let here = |x: &&Walker| w.map.building_at(x.tile) == Some(square);
        w.walkers.iter().map(|x| x.1).filter(here).count()
    };
    days(&d, &mut w, 2 * DAYS_PER_MONTH);
    assert_eq!(revellers(&w), 0, "three months of preparation");
    days(&d, &mut w, DAYS_PER_MONTH + 1);
    assert!(w.city.devotion[0] >= (before + 60).min(100));
    assert_eq!(w.city.causes[MoodCause::Feast.i()], 18);
    let mut most = 0;
    for _ in 0..12 {
        days(&d, &mut w, 1);
        most = most.max(revellers(&w));
    }
    assert!(most >= 15, "only {most} in the square");
    let altar = w.walkers.iter().filter(|(_, x)| x.tile == pos(32, 13)).count();
    assert_eq!(altar, 0, "nobody stands on the altar");
    days(&d, &mut w, 20);
    assert_eq!(revellers(&w), 0, "they have gone home");
}
#[test]
fn champions_go_to_the_games_every_other_summer() {
    let (d, mut w) = port();
    let send = |trained| Command::Compete { art: Art::Song, trained };
    assert_eq!(w.apply(&d, &send(false)), Err(Rejected::NoGames), "no games in the first year");
    days(&d, &mut w, DAYS_PER_YEAR);
    assert!(w.games_open());
    assert_eq!(w.apply(&d, &send(false)), Err(Rejected::NoChampion));
    build(&d, &mut w, "stage", 23, 11);
    days(&d, &mut w, 8);
    let (plain, taught) = (w.games_chance(&d, Art::Song, false).unwrap(), w.games_chance(&d, Art::Song, true).unwrap());
    assert!(plain >= 17 && taught == plain + 20);
    w.apply(&d, &send(true)).unwrap();
    assert_eq!(w.apply(&d, &send(true)), Err(Rejected::NoGames), "one champion for each games");
    let mut places = [0; 3];
    for seed in 0..40 {
        let mut w = w.clone();
        w.rng = Rng::new(seed);
        w.events.clear();
        days(&d, &mut w, 3 * DAYS_PER_MONTH);
        let place = w.events.iter().find_map(|e| match e.kind {
            EventKind::GamesHeld { place, .. } => Some(place as usize),
            _ => None,
        });
        let place = place.expect("the games were held");
        places[place] += 1;
        assert_eq!((w.city.games_won, w.city.renown), [(0, 0), (1, 10), (0, 3)][place]);
    }
    assert!(places.iter().all(|n| *n > 2), "{places:?}");
}

// Water

/// Two shores, sixteen tiles of water between them. Settlers come in on the right.
fn strait() -> (Defs, World) {
    let mut t = String::new();
    for y in 0..40 {
        for x in 0..48 {
            t.push(match (x, y) {
                (47, 10) => 'E',
                (36.., 10) => '=',
                (16..32, 39) if x == 20 => 'S',
                (14..30, _) => '~',
                (0..14, 14..24) => ':',
                _ => ',',
            });
        }
        t.push('\n');
    }
    let (d, w) = plain();
    let mut w = World::new(&d, w.scenario, TileMap::parse(&t).unwrap(), 1);
    (w.city.money, w.city.start_money) = (50_000, 50_000);
    (d, w)
}
#[test]
fn a_bridge_joins_two_shores_and_bars_ships() {
    let (d, mut w) = strait();
    let line = |x: i16, y: i16, to: (i16, i16)| Command::Bridge { from: pos(x, y), to: pos(to.0, to.1) };
    let money = w.city.money;
    let wide = (0..w.map.w).filter(|x| w.map.is_water(pos(*x, 20))).count() as i32;
    let west = (0..w.map.w).find(|x| w.map.is_water(pos(x + 1, 20))).unwrap();
    let east = west + wide as i16 + 1;
    assert_eq!(w.apply(&d, &line(west, 20, (west, 24))), Err(Rejected::NoFarShore), "along the shore");
    assert_eq!(w.apply(&d, &line(2, 20, (5, 20))), Err(Rejected::NoFarShore), "nowhere near the water");
    // A drag that stops short still reaches the other side.
    w.apply(&d, &line(west - 1, 20, (west + 2, 20))).unwrap();
    assert_eq!(money - w.city.money, wide * d.rules.bridge_cost + 2 * d.rules.road_cost);
    assert!((west..=east).all(|x| w.map.is_way(pos(x, 20)) && w.map.is_open(pos(x, 20))));
    let mid = pos(west + 3, 20);
    assert!(w.map.is_bridge(mid) && !w.map.is_sailable(mid) && w.map.is_sailable(pos(west + 3, 21)));
    assert_eq!(w.map.ground(mid), Ground::Bridge);
    assert_eq!(w.apply(&d, &Command::Gatepost { at: mid }), Err(Rejected::NotARoad));
    // It lasts in a save and in the text of a town.
    let twin = World::load(&d, &w.save(&d)).unwrap();
    assert_eq!(twin.map.road, w.map.road);
    let mut bare = strait().1;
    bare.settle(&d, &w.town(&d)).unwrap();
    assert_eq!(bare.map.road, w.map.road);
    // Clearing any part takes all of it, and leaves the landings.
    w.apply(&d, &Command::Clear { from: mid, to: mid }).unwrap();
    assert!((west + 1..east).all(|x| !w.map.is_road(pos(x, 20))) && w.map.is_road(pos(west, 20)));
    // One press on the water finds the shortest way, and can be taken back.
    w.apply(&d, &line(mid.x, 20, (mid.x, 20))).unwrap();
    assert!(w.map.is_bridge(mid));
    w.apply(&d, &Command::Undo).unwrap();
    assert!(!w.map.is_bridge(mid));
    // Not between a quay and the open sea.
    let quay = d.buildings.iter().find(|b| b.id == "fishing_quay").unwrap();
    (0..6).for_each(|y| w.map.put(pos(west + 1, y), Ground::Shallow));
    let at = (0..6).map(|y| pos(west, y)).find(|p| w.can_place(quay, *p).is_ok()).unwrap();
    w.apply(&d, &Command::Build { kind: "fishing_quay".into(), at }).unwrap();
    let sea = w.map.sea_entry.y;
    let between = (at.y + sea) / 2;
    assert_eq!(w.apply(&d, &line(west, between, (east, between))), Err(Rejected::BarsShips));
}

/// Whoever stands on a bridge when it goes does not stay on the water.
#[test]
fn carts_and_settlers_use_a_bridge() {
    let (d, mut w) = strait();
    let (west, east) = (13, 30);
    w.apply(&d, &Command::Bridge { from: pos(west, 10), to: pos(east, 10) }).unwrap();
    road(&d, &mut w, (2, 10), (west, 10));
    road(&d, &mut w, (east, 10), (36, 10));
    (0..5).for_each(|i| _ = build(&d, &mut w, "house", 2 + 2 * i, 11));
    build(&d, &mut w, "well", 6, 14);
    let fold = build(&d, &mut w, "goat_fold", east + 2, 11);
    let granary = build(&d, &mut w, "granary", 4, 7);
    let over = |w: &World| w.walkers.iter().filter(|(_, x)| w.map.is_bridge(x.tile)).count();
    let mut crossed = 0;
    for _ in 0..TICKS_PER_DAY * 120 {
        w.step(&d);
        crossed += over(&w);
    }
    assert!(crossed > 0, "nobody ever used it");
    let why = (w.city.people, w.city.workforce, w.explain(&d, fold));
    assert!(w.buildings.get(fold).unwrap().workers > 0, "people work on the far side: {why:?}");
    assert!(w.buildings.get(granary).unwrap().stock[Good::Cheese.i()] > 0, "and their cheese comes home");
    while over(&w) == 0 {
        w.step(&d);
    }
    w.apply(&d, &Command::Clear { from: pos(west + 1, 10), to: pos(west + 1, 10) }).unwrap();
    for _ in 0..TICKS_PER_DAY * 3 {
        w.step(&d);
    }
    let wet = |x: &Walker| w.map.is_water(x.tile) && !x.kind.is_vessel();
    assert!(!w.walkers.iter().any(|(_, x)| wet(x)), "somebody walks on the water");
}

#[test]
fn settlers_and_carts_cross_by_ferry() {
    let (d, mut w) = strait();
    road(&d, &mut w, (2, 10), (11, 10));
    for x in 0..4 {
        build(&d, &mut w, "house", 2 + 2 * x, 11);
    }
    let near = build(&d, &mut w, "ferry", 12, 10);
    assert!(w.explain(&d, near).contains(&Reason::NoFarLanding));
    days(&d, &mut w, 60);
    assert_eq!(w.city.people, 0, "nobody can swim so far");
    let far = build(&d, &mut w, "ferry", 30, 10);
    road(&d, &mut w, (32, 10), (36, 10));
    assert!(w.crossing(near).len() >= 16 && w.crossing(near) == w.crossing(far));
    assert!(!w.map.is_way(pos(20, 10)) && w.map.is_crossing(pos(20, 10)), "nobody works it yet");
    days(&d, &mut w, 90);
    assert!(w.city.people >= 20, "settlers row themselves: {}", w.city.people);
    days(&d, &mut w, 60);
    assert!(w.map.is_way(pos(20, 10)), "the ferrymen live on the far side and still come to work");
    // A load of stone from the mainland to a store on the island.
    let store = build(&d, &mut w, "storehouse", 2, 7);
    let from = build(&d, &mut w, "storehouse", 38, 11);
    stock(&mut w, from, Good::Stone, 400);
    for g in Good::ALL {
        w.apply(&d, &Command::Order { at: pos(38, 11), good: *g, order: Order::Empty }).unwrap();
    }
    for x in 0..4 {
        let b = w.map.building_at(pos(2 + 2 * x, 11)).unwrap();
        let h = w.buildings.get_mut(b).unwrap().house.as_mut().unwrap();
        w.city.people += 60 - h.people;
        w.city.arrived += 60 - h.people;
        h.people = 60;
    }
    let mut afloat = false;
    for _ in 0..60 * TICKS_PER_DAY {
        w.step(&d);
        afloat |= w.walkers.iter().any(|(_, x)| x.kind == WalkerKind::Cart && w.map.is_water(x.tile));
    }
    assert!(afloat, "no cart was seen on the water");
    assert!(w.buildings.get(store).unwrap().stock[Good::Stone.i()] >= 100);
    // Take one landing away, and the way is closed.
    w.apply(&d, &Command::Clear { from: pos(30, 10), to: pos(30, 10) }).unwrap();
    assert!(w.crossing(near).is_empty() && !w.map.is_way(pos(20, 10)));
    days(&d, &mut w, 20);
}
#[test]
fn water_boats_fill_a_tank_without_rain() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    road(&d, &mut w, (24, 11), (24, 38));
    let tank = build(&d, &mut w, "water_boats", 24, 39);
    days(&d, &mut w, 4 * DAYS_PER_MONTH);
    let before = w.buildings.get(tank).unwrap().water;
    days(&d, &mut w, 2 * DAYS_PER_MONTH);
    let after = w.buildings.get(tank).unwrap().water;
    assert!(after >= before + 150 || after == 1200, "{before} to {after} jars in two dry months");
    assert!(w.cistern_for(&d, pos(24, 36), 2, 14) == Some(tank), "a fountain house can draw on it");
}

// Tombs, earthquakes, avenues, difficulty and score

#[test]
fn an_unwatched_tomb_is_robbed_and_a_watched_one_is_not() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    w.apply(&d, &Command::Clear { from: pos(1, 9), to: pos(1, 9) }).unwrap();
    road(&d, &mut w, (39, 9), (39, 4));
    let tomb = build(&d, &mut w, "royal_tomb", 40, 0);
    let k = w.buildings.get(tomb).unwrap().def;
    let Kind::Monument { stages, .. } = &d.b(k).kind else { panic!() };
    w.buildings.get_mut(tomb).unwrap().stage = stages.len() as u8;
    assert!(w.boons(&d).any(|b| b == Boon::Ancestors));
    let mut watched = w.clone();
    days(&d, &mut w, 100);
    assert!(matches!(w.explain(&d, tomb)[..], [Reason::Unguarded { .. }]));
    w.events.clear();
    days(&d, &mut w, 60);
    assert!(w.events.iter().any(|e| e.kind == EventKind::TombRobbed));
    assert!(!w.finished(&d, w.buildings.get(tomb).unwrap()), "it must be furnished again");
    build(&d, &mut watched, "watchpost", 38, 7);
    days(&d, &mut watched, 300);
    assert_eq!(metric(&d, &watched, "done.royal_tomb"), 1);
}
#[test]
fn an_earthquake_fells_what_no_mason_has_seen() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    days(&d, &mut w, 60);
    let ids = w.buildings.ids();
    for (n, id) in ids.iter().enumerate() {
        w.buildings.get_mut(*id).unwrap().damage = if n % 2 == 0 { 0 } else { 900 };
    }
    w.shake(&d);
    days(&d, &mut w, 1);
    for (n, id) in ids.iter().enumerate() {
        let Some(b) = w.buildings.get(*id) else {
            assert!(n % 2 == 1, "a sound building fell");
            continue;
        };
        assert!(n % 2 == 0 || d.b(b.def).damage == 0, "{} stood", d.b(b.def).id);
    }
}
#[test]
fn an_avenue_lines_a_road_and_pleases_the_street() {
    let (d, mut w) = plain();
    let line = |a: i16, b: i16, y| Command::Avenue { from: pos(a, y), to: pos(b, y) };
    assert_eq!(w.apply(&d, &line(2, 9, 20)), Err(Rejected::NoRoadHere));
    let money = w.city.money;
    w.apply(&d, &line(2, 9, 10)).unwrap();
    assert_eq!(money - w.city.money, 8 * d.rules.avenue_cost);
    assert_eq!(w.desire[w.map.i(pos(5, 11))], 5);
    assert_eq!(w.plan(&d, &line(2, 10, 10)).cost, d.rules.avenue_cost, "only the new tile costs");
    w.apply(&d, &Command::Undo).unwrap();
    assert_eq!((w.city.money, w.desire[w.map.i(pos(5, 11))]), (money, 0));
    w.apply(&d, &line(2, 9, 10)).unwrap();
    w.apply(&d, &Command::Clear { from: pos(5, 10), to: pos(5, 10) }).unwrap();
    assert!(!w.map.avenue[w.map.i(pos(5, 10))]);
}
#[test]
fn a_hard_level_is_harder_and_worth_more() {
    let (d, _) = plain();
    let run = |level| {
        let (_, mut w) = plain();
        w.apply(&d, &Command::Level { level }).unwrap();
        town(&d, &mut w);
        (0..30 * TICKS_PER_DAY).for_each(|_| w.step(&d));
        let risk: i32 = w.buildings.iter().map(|(_, b)| b.fire).sum();
        (w.city.start_money, risk, w.city.causes[0], w)
    };
    let all: Vec<_> = Level::ALL.iter().map(|l| run(*l)).collect();
    for p in all.windows(2) {
        assert!(p[0].0 > p[1].0 && p[0].2 > p[1].2, "purse and hopes shrink");
    }
    assert!(all[0].1 < all[3].1, "fire: {} and {}", all[0].1, all[3].1);
    // The easiest level ever used is the one that counts.
    let mut w = all[3].3.clone();
    let hard = w.total_score(&d);
    w.apply(&d, &Command::Level { level: Level::Gentle }).unwrap();
    w.apply(&d, &Command::Level { level: Level::Cruel }).unwrap();
    assert_eq!((w.city.level_now, w.city.easiest), (Level::Cruel, Level::Gentle));
    assert!(w.total_score(&d) < hard);
    assert_eq!(metric(&d, &w, "score"), w.total_score(&d) as i64);
}
