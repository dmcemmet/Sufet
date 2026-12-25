//! Prices that rise and fall, and cities where nobody makes war.
mod common;
use common::*;
use sim::*;

fn market(good: Good, price: i32, loads: i32, partners: &[&str]) -> Market {
    let partners = partners.iter().map(|p| p.to_string()).collect();
    Market { year: 0, month: 2, months: 3, good, price, loads, partners, text: "Something has happened.".into() }
}
fn at(d: &Defs, id: &str) -> usize {
    d.partners.iter().position(|p| p.id == id).unwrap()
}
/// What a partner pays for a good now, and how many loads it wants.
fn deal(d: &Defs, w: &World, partner: &str, good: Good) -> (i32, i32) {
    let i = at(d, partner);
    let o = d.partners[i].buys.iter().find(|o| o.good == good).unwrap();
    (w.price(d, i, o, true, false), w.quota(d, i, o))
}
/// The scenario of the sandbox, changed.
fn with(change: impl FnOnce(&mut Scenario)) -> (Defs, World) {
    let (d, w) = plain();
    let mut s = data::scenarios().unwrap().into_iter().find(|s| s.id == "sandbox").unwrap();
    change(&mut s);
    let w = World::new(&d, s, w.map.clone(), 1);
    (d, w)
}

#[test]
fn a_price_rises_at_one_partner_for_a_season_and_comes_back() {
    let (d, mut w) = with(|s| s.markets = vec![market(Good::Oil, 150, 50, &["egypt"])]);
    let (usual, elsewhere) = (deal(&d, &w, "egypt", Good::Oil), deal(&d, &w, "tyre", Good::Oil));
    let mut told = vec![];
    for month in 0..7 {
        let now = deal(&d, &w, "egypt", Good::Oil);
        let on = (2..5).contains(&month);
        assert_eq!(now, if on { (usual.0 * 150 / 100, usual.1 / 2) } else { usual }, "month {month}");
        assert_eq!(deal(&d, &w, "tyre", Good::Oil), elsewhere);
        assert_eq!(w.markets().map(|m| m.1).collect::<Vec<_>>(), if on { vec![5 - month] } else { vec![] });
        days(&d, &mut w, DAYS_PER_MONTH);
        told.extend(w.events.drain(..).filter_map(|e| match e.kind {
            EventKind::MarketTurned { good, bad, .. } => Some((good, Some(bad))),
            EventKind::MarketSettled { good } => Some((good, None)),
            _ => None,
        }));
    }
    assert_eq!(told, [(Good::Oil, Some(true)), (Good::Oil, None)], "dearer, but half as much");
}
#[test]
fn two_reasons_at_once_count_together() {
    let both = vec![market(Good::Oil, 150, 100, &[]), market(Good::Oil, 50, 100, &["egypt"])];
    let (d, mut w) = with(|s| s.markets = both);
    days(&d, &mut w, 2 * DAYS_PER_MONTH);
    assert_eq!((w.market("egypt", Good::Oil).0, w.market("tyre", Good::Oil).0), (75, 150));
    assert_eq!(w.market("egypt", Good::Purple), (100, 100));
}
#[test]
fn a_save_remembers_the_markets_and_the_peace() {
    let (d, mut w) = with(|s| (s.markets, s.peace) = (vec![market(Good::Oil, 150, 100, &[])], true));
    days(&d, &mut w, 2 * DAYS_PER_MONTH);
    let mut again = World::load(&d, &w.save(&d)).unwrap();
    assert_eq!(again.hash(), w.hash());
    assert!(again.fortunes.peace && again.markets().count() == 1);
    days(&d, &mut again, 200);
    days(&d, &mut w, 200);
    assert_eq!(again.hash(), w.hash());
}
#[test]
fn a_city_at_peace_builds_everything_but_what_is_for_war() {
    let (d, w) = with(|s| s.peace = true);
    // Halls are for cities that know a hero.
    for b in d.buildings.iter().filter(|b| b.id != HALL) {
        assert_eq!(w.may_build(&b.id), b.category != Category::Army, "{}", b.id);
    }
    // A list of buildings still holds.
    let (_, w) = with(|s| (s.peace, s.buildings) = (true, vec!["house".into(), "barracks".into()]));
    assert!(w.may_build("house") && !w.may_build("barracks") && !w.may_build("well"));
}
#[test]
fn hatred_brings_an_army_only_where_there_is_war() {
    for peace in [false, true] {
        let (d, mut w) = with(|s| (s.peace, s.lively) = (peace, true));
        let i = at(&d, "egypt");
        for _ in 0..36 {
            let r = &mut w.city.relations[i];
            (r.stance, r.regard, r.provoked) = (Stance::Rival, 0, true);
            days(&d, &mut w, DAYS_PER_MONTH);
        }
        assert_eq!(w.scenario.raids.is_empty(), peace, "peace: {peace}");
    }
}
#[test]
fn corsairs_stay_away_from_a_city_at_peace() {
    for peace in [false, true] {
        let (d, mut w) = with(|s| s.peace = peace);
        (w.city.money, w.city.start_money) = (500_000, 500_000);
        w.city.routes[at(&d, "egypt")].open = true;
        let mut seen = false;
        for _ in 0..12 * 12 {
            // As rich and as large as they like it.
            (w.city.people, w.city.all_time.exports) = (900, 9000);
            (0..DAYS_PER_MONTH * TICKS_PER_DAY).for_each(|_| w.step(&d));
            seen |= w.events.drain(..).any(|e| matches!(e.kind, EventKind::Blockade { .. }));
        }
        assert_eq!(seen, !peace, "peace: {peace}");
    }
}
