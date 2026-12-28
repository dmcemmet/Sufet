//! Missions in stages, the king's loan, and what the roads join together.
mod common;
use common::*;
use sim::*;

const MONTH: u64 = DAYS_PER_MONTH;

fn chapter(name: &str, steps: &[(&str, i64)]) -> Chapter {
    let step = |s: &(&str, i64)| Step { text: s.0.into(), metric: s.0.into(), want: s.1, how: format!("do {}", s.0) };
    Chapter { name: name.into(), story: String::new(), opens: vec![], steps: steps.iter().map(step).collect() }
}
fn told(w: &World) -> usize {
    w.events.iter().filter(|e| matches!(e.kind, EventKind::NewStage { .. })).count()
}
fn heard(w: &mut World, is: impl Fn(&EventKind) -> bool) -> usize {
    w.events.drain(..).filter(|e| is(&e.kind)).count()
}

#[test]
fn a_mission_goes_on_stage_by_stage() {
    let (d, mut w) = plain();
    w.scenario.goals = vec![Goal { text: "people".into(), metric: "people".into(), want: 9000 }];
    let two = [("count.well", 1), ("count.granary", 1)];
    w.story.stages = vec![chapter("a", &[("count.house", 1)]), chapter("b", &two), chapter("c", &[])];
    days(&d, &mut w, 2);
    assert_eq!((w.stage().unwrap().0, w.advice(&d)), (0, Some("do count.house")));
    build(&d, &mut w, "house", 5, 11);
    build(&d, &mut w, "well", 3, 13);
    days(&d, &mut w, 1);
    assert_eq!((w.stage().unwrap().0, told(&w)), (1, 1));
    assert_eq!(w.aims(&d), [("count.well".into(), 1, 1), ("count.granary".into(), 0, 1)]);
    assert_eq!(w.advice(&d), Some("do count.granary"), "of the first step that is open");
    // Done at once, but there is a month to read the story.
    build(&d, &mut w, "granary", 21, 14);
    days(&d, &mut w, MONTH - 2);
    assert_eq!(w.stage().unwrap().0, 1);
    days(&d, &mut w, 2);
    assert_eq!((w.stage().unwrap().0, told(&w)), (2, 2));
    assert_eq!(w.aims(&d), w.progress(&d), "the last asks for the goals of the mission");
    // What was done stays done.
    w.apply(&d, &Command::Clear { from: pos(3, 13), to: pos(3, 13) }).unwrap();
    days(&d, &mut w, 3 * MONTH);
    assert_eq!((w.stage().unwrap().0, told(&w)), (2, 2));
}
#[test]
fn stages_survive_a_save_and_never_hold_up_the_victory() {
    let (d, mut w) = plain();
    w.scenario.goals = vec![Goal { text: "people".into(), metric: "people".into(), want: 4 }];
    w.story.stages = vec![chapter("a", &[("count.granary", 1)]), chapter("b", &[])];
    let mut back = World::load(&d, &w.save(&d)).unwrap();
    assert_eq!((&back.story, &back.loan), (&w.story, &w.loan));
    build(&d, &mut back, "house", 5, 11);
    days(&d, &mut back, 40);
    assert!(back.city.won && back.story.at == 0);
}
/// Every mission of the campaigns has stages, a lender, and steps that can be done.
#[test]
fn every_mission_is_told_in_stages() {
    let d = data::defs().unwrap();
    for s in data::scenarios().unwrap().iter().filter(|s| s.id != "sandbox") {
        let w = data::start(&s.id, 1).unwrap();
        assert!(w.story.stages.len() >= 3 && !w.loan.lender.is_empty(), "{}", s.id);
        assert_eq!(w.tale_problems(&d), [""; 0], "{}", s.id);
        assert!(w.advice(&d).is_some(), "{}: a word of advice to begin with", s.id);
    }
    let w = data::start("sandbox", 1).unwrap();
    assert!(w.stage().is_none() && w.loan.lender.is_empty());
}

/// Put so much silver into the treasury, and enter it in the books.
fn purse(w: &mut World, money: i32) {
    w.city.start_money += money - w.city.money;
    w.city.money = money;
}
/// A town without silver, and a king who thinks well of it.
fn poor() -> (Defs, World) {
    let (d, mut w) = plain();
    town(&d, &mut w);
    w.loan.lender = "The king".into();
    w.city.favour = 60;
    purse(&mut w, -300);
    (d, w)
}
fn offered(k: &EventKind) -> bool {
    matches!(k, EventKind::LoanOffered { .. })
}

#[test]
fn a_king_lends_to_a_friend_without_silver() {
    let (d, mut w) = poor();
    let refused = w.apply(&d, &Command::Borrow { take: true });
    assert_eq!(refused, Err(Rejected::NotAvailable), "nobody has offered");
    days(&d, &mut w, MONTH);
    let sum = w.loan.offer;
    assert!((2000..=6000).contains(&sum) && sum % 500 == 0, "{sum}");
    assert_eq!(heard(&mut w, offered), 1);
    let had = w.city.money;
    w.apply(&d, &Command::Borrow { take: true }).unwrap();
    assert_eq!((w.city.money, w.loan.owed), (had + sum, Loan::price(sum)));
    assert_eq!(metric(&d, &w, "money"), (w.city.money - w.loan.owed) as i64, "it does not help to win");
    // Five payments, and nothing is left.
    for year in 1..=5 {
        purse(&mut w, 20_000);
        days(&d, &mut w, 12 * MONTH);
        assert_eq!(w.loan.owed, Loan::price(sum) / 5 * (5 - year), "year {year}");
    }
    assert_eq!(heard(&mut w, |k| matches!(k, EventKind::LoanPart { .. })), 4);
    assert!(w.city.favour >= 60 - 5 * 5, "{}", w.city.favour);
}
#[test]
fn no_loan_without_favour_or_need_or_soon_after_a_refusal() {
    let (d, mut w) = poor();
    w.city.favour = LOAN_FAVOUR - 20;
    days(&d, &mut w, MONTH);
    assert_eq!(w.loan.offer, 0, "out of favour");
    w.city.favour = 70;
    purse(&mut w, 5000);
    days(&d, &mut w, MONTH);
    assert_eq!(w.loan.offer, 0, "there is silver");
    purse(&mut w, -100);
    days(&d, &mut w, MONTH);
    assert!(w.loan.offer > 0);
    w.apply(&d, &Command::Borrow { take: false }).unwrap();
    assert_eq!((w.loan.offer, w.loan.owed), (0, 0));
    for _ in 0..11 {
        w.city.favour = 70;
        purse(&mut w, -100);
        days(&d, &mut w, MONTH);
        assert_eq!(w.loan.offer, 0, "not within a year");
    }
    w.city.favour = 70;
    days(&d, &mut w, 2 * MONTH);
    assert!(w.loan.offer > 0);
    // An offer does not stand for ever.
    purse(&mut w, 50_000);
    days(&d, &mut w, 7 * MONTH);
    assert_eq!(w.loan.offer, 0);
}
#[test]
fn a_missed_payment_costs_favour_and_all_can_be_paid_early() {
    let (d, mut w) = poor();
    days(&d, &mut w, MONTH);
    w.apply(&d, &Command::Borrow { take: true }).unwrap();
    let owed = w.loan.owed;
    purse(&mut w, 100);
    assert_eq!(w.apply(&d, &Command::Repay), Err(Rejected::NotEnoughMoney));
    w.loan.due = w.tick + 1;
    w.events.clear();
    days(&d, &mut w, MONTH);
    assert_eq!(heard(&mut w, |k| matches!(k, EventKind::LoanMissed { .. })), 1);
    assert_eq!(w.loan.owed, owed, "and it is still owed");
    assert_eq!(w.city.favour, 60 - LOAN_MISSED);
    // Nobody loses the city over a loan alone.
    (w.city.favour, w.loan.due) = (LOAN_FLOOR + 1, w.tick + 1);
    days(&d, &mut w, MONTH);
    assert_eq!(w.city.favour, LOAN_FLOOR);
    assert!(w.loan.due > w.tick + MONTH * TICKS_PER_DAY, "they come again later");
    purse(&mut w, owed + 10);
    w.apply(&d, &Command::Repay).unwrap();
    assert_eq!((w.city.money, w.loan.owed), (10, 0));
    assert_eq!(w.apply(&d, &Command::Repay), Err(Rejected::NotAvailable));
}

/// Two streets that no road joins: each lives from its own people.
#[test]
fn each_network_of_roads_has_workers_of_its_own() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    road(&d, &mut w, (30, 20), (44, 20));
    let far = build(&d, &mut w, "potter", 36, 21);
    let home = build(&d, &mut w, "house", 31, 21);
    let h = w.buildings.get_mut(home).unwrap().house.as_mut().unwrap();
    (h.people, h.mood) = (8, 40);
    (w.city.people, w.city.arrived) = (w.city.people + 8, w.city.arrived + 8);
    w.rebuild(&d);
    days(&d, &mut w, 1);
    let posts = d.b(w.buildings.get(far).unwrap().def).workers;
    let hands = |w: &World| w.buildings.get(far).unwrap().workers;
    assert!(hands(&w) > 0 && hands(&w) < posts, "one household is not enough: {} of {posts}", hands(&w));
    assert!(w.city.workforce > w.city.jobs, "though the town has people without work");
    road(&d, &mut w, (30, 11), (30, 20));
    days(&d, &mut w, 1);
    assert_eq!(hands(&w), posts, "now they can walk there");
}
#[test]
fn caravans_need_the_main_road() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    // The road to the edge of the map is broken.
    w.apply(&d, &Command::Clear { from: pos(40, 10), to: pos(42, 10) }).unwrap();
    let s = build(&d, &mut w, "storehouse", 26, 11);
    stock(&mut w, s, Good::Oil, 500);
    w.apply(&d, &Command::Trade { good: Good::Oil, mode: Trade::Export, level: 0 }).unwrap();
    assert!(!w.cut_off(&d), "no route is open yet");
    w.apply(&d, &Command::Route { partner: "damascus".into() }).unwrap();
    days(&d, &mut w, 40);
    assert_eq!(w.city.exported[Good::Oil.i()], 0);
    assert!(w.cut_off(&d) && w.explain(&d, s).contains(&Reason::NoMainRoad));
    road(&d, &mut w, (39, 10), (43, 10));
    let mut seen = 0;
    for _ in 0..60 * TICKS_PER_DAY {
        w.step(&d);
        for (_, c) in w.walkers.iter().filter(|(_, c)| c.kind == WalkerKind::Caravan) {
            seen += 1;
            assert!(w.map.is_road(c.tile), "a caravan keeps to the road: {:?}", c.tile);
        }
    }
    assert!(seen > 0 && w.city.exported[Good::Oil.i()] > 0);
    assert!(!w.explain(&d, s).contains(&Reason::NoMainRoad));
}
/// A part of a mission can bring buildings that nobody had before.
#[test]
fn chapters_bring_new_buildings() {
    let (d, mut w) = plain();
    let mut second = chapter("b", &[("count.well", 1)]);
    second.opens = vec!["bazaar".into(), "copper_mine".into(), "well".into()];
    w.story.stages = vec![chapter("a", &[("count.house", 1)]), second, chapter("c", &[])];
    let place = |w: &mut World| w.apply(&d, &Command::Build { kind: "bazaar".into(), at: pos(18, 8) });
    assert_eq!(place(&mut w), Err(Rejected::NotAvailable));
    assert!(w.allows("bazaar") && !w.may_build("bazaar") && w.may_build("house"));
    assert!(w.news(&d).is_empty(), "nothing is new at the start");
    build(&d, &mut w, "house", 5, 11);
    days(&d, &mut w, 1);
    let new: Vec<_> = w.news(&d).iter().map(|b| b.id.as_str()).collect();
    assert_eq!(new, ["bazaar", "copper_mine", "well"]);
    place(&mut w).unwrap();
    // A mine is no use where there is no ore.
    w.map.ore.iter_mut().for_each(|o| *o = None);
    assert!(w.may_build("copper_mine") && !w.usable(&d.buildings[d.find("copper_mine").unwrap()]));
    assert_eq!(w.news(&d).len(), 2);
}
/// The first part of every mission has little to choose from, but all it asks for;
/// arms are there before the first attack, and the last part holds nothing back.
#[test]
fn every_mission_opens_its_buildings_part_by_part() {
    let d = data::defs().unwrap();
    for s in data::scenarios().unwrap().iter().filter(|s| s.id != "sandbox") {
        let mut w = data::start(&s.id, 1).unwrap();
        let count = |w: &World| d.buildings.iter().filter(|b| w.may_build(&b.id)).count();
        let all = d.buildings.iter().filter(|b| w.allows(&b.id)).count();
        let (mut had, first) = (0, count(&w));
        // What stands in the town already is no news to anybody.
        let stands: std::collections::BTreeSet<_> = w.buildings.iter().map(|(_, b)| b.def).collect();
        let first = first - stands.len();
        assert!(first * 2 <= all, "{}: {first} new ones of {all} at once", s.id);
        let shut: Vec<_> = w.buildings.iter().map(|(_, b)| &d.b(b.def).id).filter(|id| !w.may_build(id)).collect();
        assert!(shut.is_empty(), "{}: {shut:?} stand here, and could not be built again", s.id);
        let soon = w.scenario.raids.iter().any(|r| r.year <= 2);
        assert!(!soon || w.may_build("barracks"), "{}: an early attack", s.id);
        for at in 0..w.story.stages.len() {
            w.story.at = at as u8;
            assert!(count(&w) >= had, "{}", s.id);
            had = count(&w);
        }
        assert_eq!(had, all, "{}", s.id);
    }
}
