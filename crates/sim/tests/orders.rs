//! What the governor may order, and what is refused.
mod common;
use common::*;
use sim::*;

fn refuse(d: &Defs, w: &mut World, c: Command) -> Rejected {
    let before = w.hash();
    let e = w.apply(d, &c).expect_err("should be refused");
    assert_eq!(before, w.hash(), "a refused order changed the city");
    e
}
fn put(kind: &str, x: i16, y: i16) -> Command {
    Command::Build { kind: kind.into(), at: pos(x, y) }
}

#[test]
fn ground_decides_what_can_be_built() {
    let (d, mut w) = plain();
    for (c, why) in [
        (put("castle", 5, 5), Rejected::UnknownBuilding),
        (put("house", 47, 5), Rejected::OutsideMap),
        (put("house", 5, 9), Rejected::Occupied),
        (put("house", 5, 44), Rejected::NotBuildable),
        (put("barley_farm", 5, 5), Rejected::NeedsFertileLand),
        (put("well", 5, 5), Rejected::NeedsGroundwater),
        (put("fishing_quay", 5, 5), Rejected::NeedsShore),
        (put("dock", 5, 36), Rejected::NeedsShore),
    ] {
        assert_eq!(refuse(&d, &mut w, c), why);
    }
    build(&d, &mut w, "house", 5, 5);
    assert_eq!(refuse(&d, &mut w, put("house", 6, 6)), Rejected::Occupied);
    build(&d, &mut w, "well", 5, 20);
    build(&d, &mut w, "barley_farm", 30, 20);
    build(&d, &mut w, "fishing_quay", 5, 39);
    build(&d, &mut w, "dock", 10, 39);
}
#[test]
fn a_mission_may_limit_the_buildings() {
    let (d, mut w) = plain();
    w.scenario.buildings = vec!["house".into()];
    assert_eq!(refuse(&d, &mut w, put("temple", 5, 5)), Rejected::NotAvailable);
    build(&d, &mut w, "house", 5, 5);
}
#[test]
fn a_plan_tells_the_price_and_apply_charges_it() {
    let (d, mut w) = plain();
    let c = Command::Fill { kind: "house".into(), from: pos(2, 11), to: pos(9, 12) };
    let p = w.plan(&d, &c);
    assert_eq!((p.pieces.len(), p.cost), (4, 60));
    let money = w.city.money;
    w.apply(&d, &c).unwrap();
    assert_eq!(w.city.money, money - 60);
    assert_eq!(metric(&d, &w, "count.house"), 4);
}
#[test]
fn roads_go_round_obstacles() {
    let (d, mut w) = plain();
    build(&d, &mut w, "temple", 20, 3);
    road(&d, &mut w, (18, 4), (25, 4));
    let there = w.map.road_flood(pos(18, 4));
    assert!(there.dist(&w.map, pos(25, 4)).unwrap() > 7);
}
#[test]
fn undo_gives_back_land_and_silver_in_reverse_order() {
    let (d, mut w) = plain();
    let (money, roads) = (w.city.money, metric(&d, &w, "roads"));
    road(&d, &mut w, (5, 11), (5, 15));
    build(&d, &mut w, "well", 6, 12);
    w.apply(&d, &Command::Undo).unwrap();
    assert!(w.map.building_at(pos(6, 12)).is_none() && w.map.is_road(pos(5, 15)));
    w.apply(&d, &Command::Undo).unwrap();
    assert_eq!((w.city.money, metric(&d, &w, "roads")), (money, roads));
    assert_eq!(refuse(&d, &mut w, Command::Undo), Rejected::NothingToUndo);
}
#[test]
fn clearing_removes_buildings_roads_and_trees() {
    let (d, mut w) = plain();
    build(&d, &mut w, "house", 5, 5);
    w.apply(&d, &Command::Clear { from: pos(5, 5), to: pos(6, 10) }).unwrap();
    assert!(w.map.building_at(pos(5, 5)).is_none() && !w.map.is_road(pos(5, 10)));
    assert!(proof::broken_invariants(&w, &d).is_empty());
}
#[test]
fn rates_and_levels_have_limits() {
    let (d, mut w) = plain();
    for c in [
        Command::Tax { rate: -1 },
        Command::Tax { rate: 101 },
        Command::Wage { rate: -5 },
        Command::Wage { rate: 100_000 },
    ] {
        assert_eq!(refuse(&d, &mut w, c), Rejected::BadValue);
    }
    w.apply(&d, &Command::Tax { rate: 7 }).unwrap();
    assert_eq!(w.city.tax_rate, 7);
}
#[test]
fn a_demand_takes_goods_pays_and_pleases() {
    let (d, mut w) = plain();
    w.scenario.demands = vec![Demand {
        year: 0,
        month: 0,
        from: "Tyre".into(),
        good: Good::Oil,
        loads: 2,
        months: 6,
        pay: 90,
        text: String::new(),
        nation: None,
    }];
    w.city.asked = vec![Asked { demand: 0, due: 100_000, ready: false }];
    let s = build(&d, &mut w, "storehouse", 5, 5);
    assert_eq!(refuse(&d, &mut w, Command::Send { demand: 0 }), Rejected::NotEnoughGoods);
    let g = Good::Oil.i();
    w.buildings.get_mut(s).unwrap().stock[g] = 250;
    w.city.made[g] = 250;
    let (money, favour) = (w.city.money, w.city.favour);
    w.apply(&d, &Command::Send { demand: 0 }).unwrap();
    assert_eq!((w.city.money, w.buildings.get(s).unwrap().stock[g]), (money + 90, 50));
    assert!(w.city.favour > favour && w.city.asked.is_empty());
    assert!(proof::broken_invariants(&w, &d).is_empty());
}
#[test]
fn a_closed_workplace_frees_its_workers_and_opens_again() {
    let (d, mut w) = plain();
    build(&d, &mut w, "house", 5, 5);
    let house = Command::Close { at: pos(5, 5), closed: true };
    assert_eq!(refuse(&d, &mut w, house), Rejected::NothingThere, "a home is no workplace");
    assert_eq!(refuse(&d, &mut w, Command::Close { at: pos(9, 9), closed: true }), Rejected::NothingThere);
    let (d, mut w) = plain();
    town(&d, &mut w);
    let at = pos(20, 8);
    let id = build(&d, &mut w, "goat_fold", at.x, at.y);
    days(&d, &mut w, 20);
    let (jobs, posts) = (w.city.jobs, d.b(w.buildings.get(id).unwrap().def).workers);
    assert!(w.buildings.get(id).unwrap().workers > 0);
    w.apply(&d, &Command::Close { at, closed: true }).unwrap();
    days(&d, &mut w, 2);
    assert_eq!((w.buildings.get(id).unwrap().workers, w.city.jobs), (0, jobs - posts));
    assert_eq!(w.explain(&d, id), vec![Reason::Shut]);
    let done = w.buildings.get(id).unwrap().progress;
    days(&d, &mut w, 20);
    assert_eq!(w.buildings.get(id).unwrap().progress, done, "nothing is made behind closed doors");
    w.apply(&d, &Command::Close { at, closed: false }).unwrap();
    days(&d, &mut w, 2);
    assert_eq!(w.city.jobs, jobs);
}
