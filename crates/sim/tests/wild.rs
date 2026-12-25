//! Wild animals, the hunters who live off them, and the many kinds of food.
use sim::*;
mod common;
use common::*;

/// A lodge on the road far from everything, with a granary and people to work.
fn lodge() -> (Defs, World, Id) {
    let (d, mut w) = plain();
    hamlet(&d, &mut w, 8);
    build(&d, &mut w, "granary", 24, 11);
    let lodge = build(&d, &mut w, "hunters_lodge", 28, 11);
    (d, w, lodge)
}
fn count(w: &World, f: impl Fn(&Head) -> bool) -> usize {
    w.wild.herds.iter().flat_map(|h| &h.heads).filter(|h| f(h)).count()
}

#[test]
fn herds_graze_on_open_land_away_from_houses() {
    let (d, mut w) = plain();
    hamlet(&d, &mut w, 8);
    days(&d, &mut w, 20);
    assert!(w.wild.herds.len() >= 2, "{:?}", w.wild.herds.len());
    for (_, h) in w.animals() {
        assert!(w.map.is_open(h.tile), "an animal stands in something");
    }
    let before: Vec<Pos> = w.animals().map(|(_, h)| h.tile).collect();
    days(&d, &mut w, 5);
    let after: Vec<Pos> = w.animals().map(|(_, h)| h.tile).collect();
    assert_ne!(before, after, "nothing moves");
}
#[test]
fn a_hunter_stalks_shoots_and_carries_the_meat_home() {
    let (d, mut w, _) = lodge();
    let (mut aimed, mut fell, mut bolted, mut carried) = (false, false, false, false);
    for _ in 0..DAYS_PER_MONTH * 12 * TICKS_PER_DAY {
        w.step(&d);
        fell |= count(&w, |h| h.mood == Mood::Fallen) > 0;
        bolted |= count(&w, |h| matches!(h.mood, Mood::Bolting(..))) > 0;
        for (_, h) in w.walkers.iter().filter(|(_, h)| h.kind == WalkerKind::Hunter) {
            aimed |= h.aim.is_some();
            carried |= h.cargo.is_some_and(|(g, n)| g == Good::Meat && n > 0);
        }
    }
    assert!(aimed && fell && bolted && carried, "{aimed} {fell} {bolted} {carried}");
    let meat: i32 = w.buildings.iter().map(|(_, b)| b.stock[Good::Meat.i()]).sum();
    assert!(meat > 0, "no meat came home");
    assert!(proof::broken_invariants(&w, &d).is_empty());
}
#[test]
fn another_animal_comes_for_one_that_was_killed() {
    let (d, mut w) = plain();
    days(&d, &mut w, 1);
    let all = count(&w, |_| true);
    let until = w.tick + RETURNS * TICKS_PER_DAY;
    w.wild.herds[0].heads[0].mood = Mood::Gone(until);
    days(&d, &mut w, RETURNS - 2);
    assert_eq!(w.animals().count(), all - 1, "it came back too soon");
    days(&d, &mut w, 4);
    assert_eq!(w.animals().count(), all, "nothing came back");
    days(&d, &mut w, DAYS_PER_MONTH * 2);
    let herd = &w.wild.herds[0];
    assert!(herd.heads[0].tile.dist(herd.home) <= 15, "it never found its herd");
}
#[test]
fn herds_leave_when_the_city_comes_too_near() {
    let (d, mut w) = plain();
    days(&d, &mut w, 1);
    let home = w.wild.herds[0].home;
    let near = area(&w.map, home, 1, 2).find(|p| w.apply(&d, &Command::Build { kind: "house".into(), at: *p }).is_ok());
    assert!(near.is_some(), "nowhere to build");
    days(&d, &mut w, DAYS_PER_MONTH + 2);
    assert_ne!(w.wild.herds[0].home, home);
}
#[test]
fn animals_are_kept_in_saves_and_change_nothing_else() {
    let (d, mut w, _) = lodge();
    days(&d, &mut w, 200);
    let mut again = World::load(&d, &w.save(&d)).unwrap();
    days(&d, &mut w, 60);
    days(&d, &mut again, 60);
    assert_eq!(w.save(&d), again.save(&d));
}
#[test]
fn the_land_of_a_mission_gives_only_its_own_foods() {
    let (d, w) = plain();
    let mut s = w.scenario.clone();
    s.buildings = vec![];
    s.foods = vec![Good::Fish, Good::Figs];
    let w = World::new(&d, s, w.map.clone(), 1);
    assert!(w.may_build("fishing_quay") && w.may_build("fig_orchard") && w.may_build("granary"));
    assert!(!w.may_build("barley_farm") && !w.may_build("hunters_lodge"));
    assert!(w.can_have(&d, Good::Figs) && !w.can_have(&d, Good::Meat));
}
#[test]
fn a_better_house_asks_for_more_kinds_of_food() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    days(&d, &mut w, 2);
    let kinds: Vec<usize> = d.tiers.iter().filter(|t| !t.elite).map(|t| t.foods).collect();
    assert!(kinds.windows(2).all(|k| k[0] <= k[1]) && *kinds.last().unwrap() >= 3, "{kinds:?}");
    let short = d.tiers.iter().position(|t| t.foods == 2).unwrap();
    let id = w.buildings.iter().find(|(_, b)| b.house.is_some()).unwrap().0;
    let mut wants = |foods: &[Good]| {
        let h = w.buildings.get_mut(id).unwrap().house.as_mut().unwrap();
        h.stock.fill(0);
        foods.iter().for_each(|g| h.stock[g.i()] = 50);
        w.lacks(&d, w.buildings.get(id).unwrap(), short)
    };
    assert!(wants(&[Good::Figs]).contains(&Need::MoreFood { have: 1, want: 2 }));
    assert!(!wants(&[Good::Figs, Good::Meat]).iter().any(|n| matches!(n, Need::MoreFood { .. })));
}
/// Crumbs of a rare food must not leave a house with half a larder.
#[test]
fn a_seller_with_little_of_one_food_gives_more_of_another() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    let bazaar = build(&d, &mut w, "bazaar", 24, 11);
    let full = |w: &World| {
        let food = |h: &House| Good::ALL.iter().filter(|g| g.is_food()).map(|g| h.stock[g.i()]).sum::<i32>();
        let mut homes = w.buildings.iter().filter_map(|(_, b)| b.house.as_ref());
        homes.any(|h| h.people > 0 && food(h) >= h.people * d.rules.food_use / 2 - 8)
    };
    for _ in 0..DAYS_PER_MONTH * 6 {
        let b = w.buildings.get_mut(bazaar).unwrap();
        b.stock[Good::Grapes.i()] = 400;
        b.stock[Good::Figs.i()] = 2;
        (0..TICKS_PER_DAY).for_each(|_| w.step(&d));
        if full(&w) {
            return;
        }
    }
    panic!("no house was ever well supplied");
}
