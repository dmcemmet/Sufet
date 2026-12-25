//! Friends, rivals, vassals and overlords; war abroad, at sea and at the gates.
mod common;
use common::*;
use sim::*;

fn at(d: &Defs, id: &str) -> usize {
    d.partners.iter().position(|p| p.id == id).unwrap()
}
fn does(d: &Defs, w: &mut World, c: Command) -> Result<(), Rejected> {
    w.apply(d, &c)
}
fn gift(id: &str) -> Command {
    Command::Gift { nation: id.into() }
}
fn events(w: &mut World) -> Vec<EventKind> {
    w.events.drain(..).map(|e| e.kind).collect()
}
/// A town in a world where nobody acts by himself.
fn quiet() -> (Defs, World) {
    let (d, mut w) = plain();
    w.scenario.lively = false;
    town(&d, &mut w);
    (d, w)
}
/// A full company of trained men, without waiting for them.
fn company(d: &Defs, w: &mut World, troop: Troop) -> u16 {
    if !w.buildings.iter().any(|(_, b)| d.b(b.def).kind == Kind::Barracks) {
        build(d, w, "barracks", 26, 11);
    }
    does(d, w, Command::Raise { troop }).unwrap();
    let c = w.city.companies.last_mut().unwrap();
    c.men = COMPANY;
    c.morale = 80;
    c.id
}
fn march(id: &str, aim: Aim, companies: &[u16]) -> Command {
    Command::March { nation: id.into(), aim, companies: companies.to_vec() }
}
/// Run until the armies are home again.
fn campaign(d: &Defs, w: &mut World) -> Vec<EventKind> {
    let mut seen = vec![];
    for _ in 0..200 {
        days(d, w, 1);
        seen.extend(events(w));
        if w.city.campaigns.is_empty() {
            return seen;
        }
    }
    panic!("the army never came home");
}
fn threaten(d: &Defs, w: &mut World, id: &str, men: i32) {
    let nation = Some(id.to_string());
    let from = d.partners[at(d, id)].name.clone();
    w.scenario.raids.push(Raid { year: 99, month: 0, from, men, ransom: 100, text: String::new(), nation });
    let raid = w.scenario.raids.len() as u16 - 1;
    w.city.threats.push(Threat { raid, due: w.tick + 5 * TICKS_PER_DAY });
}

// Peace

#[test]
fn gifts_please_less_each_time_and_win_over_a_rival() {
    let (d, mut w) = quiet();
    let i = at(&d, "philistia");
    assert_eq!(w.relation(i).stance, Stance::Rival);
    assert!(!w.trades(i));
    let route = Command::Route { partner: "philistia".into() };
    assert!(does(&d, &mut w, route.clone()).is_err(), "rivals do not trade");
    let (money, mut steps) = (w.city.money, vec![]);
    for _ in 0..4 {
        let was = w.relation(i).regard;
        does(&d, &mut w, gift("philistia")).unwrap();
        steps.push(w.relation(i).regard - was);
    }
    assert!(steps.windows(2).all(|s| s[1] < s[0]) && steps[3] > 0, "{steps:?}");
    assert_eq!(w.city.money, money - 4 * GIFT);
    assert_eq!(does(&d, &mut w, gift("philistia")), Err(Rejected::EnoughGifts));
    assert_eq!(w.relation(i).stance, Stance::Rival, "friendship is not bought in a day");
    days(&d, &mut w, 192);
    for _ in 0..2 {
        does(&d, &mut w, gift("philistia")).unwrap();
    }
    assert_eq!(w.relation(i).stance, Stance::Friend);
    does(&d, &mut w, route).unwrap();
    assert_eq!(does(&d, &mut w, gift("tarshish")), Err(Rejected::NotAvailable), "too far away");
}
#[test]
fn friends_grant_a_favour_a_year() {
    let (d, mut w) = quiet();
    let i = at(&d, "egypt");
    let sells = |g: Good| d.partners[i].sells.iter().any(|o| o.good == g);
    let good = Good::ALL.iter().copied().find(|g| sells(*g) && !g.is_food()).unwrap();
    let ask = Command::Ask { nation: "egypt".into(), good };
    assert_eq!(does(&d, &mut w, ask.clone()), Err(Rejected::LowRegard));
    does(&d, &mut w, gift("egypt")).unwrap();
    assert_eq!(does(&d, &mut w, ask.clone()), Err(Rejected::NoRoom));
    build(&d, &mut w, "storehouse", 26, 14);
    let regard = w.relation(i).regard;
    does(&d, &mut w, ask.clone()).unwrap();
    assert_eq!(w.city.imported[good.i()], 4 * LOAD);
    assert_eq!(w.stored(&d, good), 4 * LOAD);
    assert!(w.relation(i).regard < regard);
    assert!(matches!(does(&d, &mut w, ask), Err(Rejected::LowRegard | Rejected::AskedLately)));
    assert!(proof::broken_invariants(&w, &d).is_empty());
}
#[test]
fn a_neglected_friend_stops_trading_and_then_turns_away() {
    let (d, mut w) = quiet();
    let i = at(&d, "cyprus");
    does(&d, &mut w, Command::Route { partner: "cyprus".into() }).unwrap();
    w.city.relations[i].regard = 9;
    assert!(!w.trades(i));
    assert!(w.offers(&d, d.partners[i].sells[0].good, false, None).iter().all(|o| o.0 != i));
    w.city.relations[i].regard = 5;
    days(&d, &mut w, 17);
    assert_eq!(w.relation(i).stance, Stance::Rival);
}
#[test]
fn requests_from_a_nation_change_its_regard_not_the_kings() {
    for met in [true, false] {
        let (d, mut w) = quiet();
        let s = build(&d, &mut w, "storehouse", 26, 14);
        stock(&mut w, s, Good::Pottery, 500);
        w.scenario.demands = vec![Demand {
            year: 0,
            month: w.date().month + 1,
            from: "Egypt".into(),
            good: Good::Pottery,
            loads: 3,
            months: 2,
            pay: 0,
            text: String::new(),
            nation: Some("egypt".into()),
        }];
        days(&d, &mut w, 17);
        assert_eq!(w.city.asked.len(), 1);
        let (i, favour) = (at(&d, "egypt"), w.city.favour);
        let regard = w.relation(i).regard;
        if met {
            does(&d, &mut w, Command::Send { demand: 0 }).unwrap();
            assert_eq!(w.relation(i).regard, regard + 15);
        } else {
            days(&d, &mut w, 40);
            assert!(w.city.asked.is_empty() && w.relation(i).regard <= regard - 10);
        }
        assert_eq!(w.city.favour, favour);
    }
}

// War abroad

#[test]
fn a_land_is_conquered_pays_and_revolts_when_we_are_weak() {
    let (d, mut w) = quiet();
    let i = at(&d, "israel");
    let men = [company(&d, &mut w, Troop::Spearmen)];
    w.city.relations[i].hurt = 85;
    assert_eq!(w.odds(&d, i, Aim::Conquer, &men), Odds::Good);
    assert_eq!(does(&d, &mut w, march("israel", Aim::Conquer, &[])), Err(Rejected::NoSoldiers));
    assert_eq!(does(&d, &mut w, march("tarshish", Aim::Conquer, &men)), Err(Rejected::NotAvailable));
    let (egypt, stance) = (at(&d, "egypt"), w.relation(i).stance);
    assert_eq!(stance, Stance::Friend);
    let regard = w.relation(egypt).regard;
    does(&d, &mut w, march("israel", Aim::Conquer, &men)).unwrap();
    assert_eq!(w.relation(i).stance, Stance::Rival, "an attacked friend is a friend no more");
    assert_eq!(w.relation(egypt).regard, regard - 25, "and the others have heard of it");
    let home = Command::Muster { company: men[0], at: Some(pos(30, 9)) };
    assert_eq!(does(&d, &mut w, home), Err(Rejected::OnCampaign));
    let seen = campaign(&d, &mut w);
    assert!(seen.iter().any(|e| matches!(e, EventKind::Battle { won: true, .. })), "{seen:?}");
    assert_eq!(w.relation(i).stance, Stance::Vassal);
    assert!(w.city.routes[i].open && w.trades(i));
    assert_eq!(w.metric(&d, "vassals", None), Some(1));
    let mut paid = 0;
    for _ in 0..192 {
        days(&d, &mut w, 1);
        paid += events(&mut w).iter().filter(|e| matches!(e, EventKind::TributePaid { .. })).count();
    }
    assert_eq!(paid, 1, "once a year");
    does(&d, &mut w, Command::Disband { company: men[0] }).unwrap();
    w.city.relations[i].regard = 13;
    days(&d, &mut w, 33);
    assert!(w.relation(i).revolt && !w.trades(i));
}
#[test]
fn a_plundering_army_brings_loads_home_by_sea() {
    let (d, mut w) = quiet();
    let men = [company(&d, &mut w, Troop::Spearmen), company(&d, &mut w, Troop::Archers)];
    build(&d, &mut w, "storehouse", 26, 15);
    let good = Good::Copper;
    let raid = march("cyprus", Aim::Plunder(good), &men);
    assert_eq!(does(&d, &mut w, raid.clone()), Err(Rejected::NoGalley));
    w.city.galleys = 2;
    w.city.relations[at(&d, "cyprus")].hurt = 60;
    while w.date().is_rainy() {
        assert_eq!(does(&d, &mut w, raid.clone()), Err(Rejected::SeaClosed));
        days(&d, &mut w, 8);
    }
    does(&d, &mut w, raid).unwrap();
    assert_eq!(w.city.galleys, 0);
    let before = w.stored(&d, good);
    campaign(&d, &mut w);
    assert_eq!(w.city.galleys, 2);
    assert!(w.stored(&d, good) >= before + 4 * LOAD);
    assert_eq!(w.relation(at(&d, "cyprus")).stance, Stance::Rival);
}
#[test]
fn a_lost_battle_costs_citizens() {
    let (d, mut w) = quiet();
    let men = [company(&d, &mut w, Troop::Archers)];
    let people = w.city.people;
    assert_eq!(w.odds(&d, at(&d, "assyria"), Aim::Conquer, &men), Odds::Poor);
    does(&d, &mut w, march("assyria", Aim::Conquer, &men)).unwrap();
    let seen = campaign(&d, &mut w);
    let fallen = seen
        .iter()
        .find_map(|e| if let EventKind::Battle { won: false, fallen, .. } = e { Some(*fallen) } else { None });
    assert!(fallen.unwrap() >= 5);
    assert_eq!(w.soldiers(), COMPANY - fallen.unwrap());
    assert!(w.city.people < people + 40);
}

// War at home

#[test]
fn an_army_that_takes_the_counting_house_makes_us_pay() {
    let (d, mut w) = quiet();
    build(&d, &mut w, "counting_house", 34, 11);
    let i = at(&d, "israel");
    threaten(&d, &mut w, "israel", 10);
    let mut seen = vec![];
    for _ in 0..120 {
        days(&d, &mut w, 1);
        seen.extend(events(&mut w));
    }
    assert!(seen.iter().any(|e| matches!(e, EventKind::CityFell { .. })), "{seen:?}");
    assert!(!w.city.fighting && !w.city.over);
    assert_eq!((w.relation(i).stance, w.city.raids_met), (Stance::Lord, 0));
    while w.relation(i).owed == 0 {
        days(&d, &mut w, 1);
    }
    let (owed, money) = (w.relation(i).owed, w.city.money);
    does(&d, &mut w, Command::Tribute { nation: "israel".into() }).unwrap();
    assert_eq!((w.relation(i).owed, w.city.money), (0, money - owed));
    // Taken twice by the same people, a city is theirs for good.
    if !w.buildings.iter().any(|(_, b)| matches!(d.b(b.def).kind, Kind::Tax { .. })) {
        build(&d, &mut w, "counting_house", 34, 11);
    }
    threaten(&d, &mut w, "israel", 10);
    for _ in 0..120 {
        days(&d, &mut w, 1);
        if w.city.over {
            return;
        }
    }
    panic!("the city outlived a second fall");
}
#[test]
fn beating_an_overlord_at_home_sets_the_city_free() {
    let (d, mut w) = quiet();
    let i = at(&d, "israel");
    w.city.relations[i].stance = Stance::Lord;
    for x in [36, 38, 40] {
        build(&d, &mut w, "tower", x, 11);
    }
    let c = company(&d, &mut w, Troop::Spearmen);
    does(&d, &mut w, Command::Muster { company: c, at: Some(pos(40, 9)) }).unwrap();
    threaten(&d, &mut w, "israel", 6);
    days(&d, &mut w, 60);
    assert_eq!((w.city.raids_met, w.relation(i).stance), (1, Stance::Rival));
    assert!(w.relation(i).hurt > 0);
}
#[test]
fn a_city_can_submit_before_the_army_comes() {
    let (d, mut w) = quiet();
    threaten(&d, &mut w, "egypt", 40);
    does(&d, &mut w, Command::Submit { threat: 0 }).unwrap();
    assert_eq!((w.city.threats.len(), w.relation(at(&d, "egypt")).stance), (0, Stance::Lord));
    w.scenario.raids = vec![];
    days(&d, &mut w, 20);
    assert_eq!(w.raiders(), 0);
}
#[test]
fn a_fleet_lands_on_the_beach_and_galleys_thin_it() {
    let landed = |galleys: i32| {
        let (d, mut w) = quiet();
        w.city.galleys = galleys;
        threaten(&d, &mut w, "egypt", 14);
        let (mut most, mut ship) = (0, false);
        for _ in 0..40 {
            days(&d, &mut w, 1);
            ship |= w.walkers.iter().any(|(_, x)| x.kind == WalkerKind::FoeShip);
            let ashore: Vec<Pos> =
                w.walkers.iter().filter(|x| x.1.kind == WalkerKind::Raider).map(|x| x.1.tile).collect();
            if most == 0 {
                assert!(ashore.iter().all(|p| p.y > 20), "they come from the sea");
            }
            most = most.max(ashore.len());
        }
        assert!(ship);
        while w.city.fighting {
            days(&d, &mut w, 1);
            let ashore = || w.walkers.iter().filter(|x| x.1.kind == WalkerKind::Raider);
            assert!(ashore().all(|x| x.1.tile != w.map.land_entry), "they go home by sea");
        }
        days(&d, &mut w, 20);
        assert!(!w.walkers.iter().any(|(_, x)| x.kind == WalkerKind::FoeShip));
        most
    };
    assert_eq!((landed(0), landed(2)), (14, 6));
}
#[test]
fn friends_send_soldiers_who_need_no_pay_and_leave_in_peace() {
    let (d, mut w) = quiet();
    let aid = Command::Aid { nation: "egypt".into() };
    assert_eq!(does(&d, &mut w, aid.clone()), Err(Rejected::NoDanger));
    threaten(&d, &mut w, "israel", 5);
    w.city.threats[0].due += 400 * TICKS_PER_DAY;
    assert_eq!(does(&d, &mut w, aid.clone()), Err(Rejected::LowRegard));
    w.city.relations[at(&d, "egypt")].regard = 90;
    assert_eq!(does(&d, &mut w, aid.clone()), Err(Rejected::NeedsBarracks));
    build(&d, &mut w, "barracks", 26, 11);
    does(&d, &mut w, aid).unwrap();
    assert_eq!((w.city.companies.len(), w.soldiers()), (1, 0));
    let id = w.city.companies[0].id;
    does(&d, &mut w, Command::Muster { company: id, at: Some(pos(38, 9)) }).unwrap();
    assert!(w.walkers.iter().any(|(_, x)| x.kind == WalkerKind::Spearman && x.partner == Some(at(&d, "egypt") as u8)));
    assert_eq!(w.ready().count(), 0, "guests do not march abroad for us");
    days(&d, &mut w, 180);
    assert_eq!(w.city.companies.len(), 1, "not while there is danger");
    w.city.threats.clear();
    days(&d, &mut w, 17);
    assert!(w.city.companies.is_empty());
}
#[test]
fn wronged_rivals_come_even_in_a_quiet_world() {
    let (d, mut w) = quiet();
    let i = at(&d, "philistia");
    w.city.relations[i].regard = 0;
    days(&d, &mut w, 3 * 192);
    assert!(w.city.threats.is_empty() && w.city.raids_met == 0);
    w.city.relations[i].provoked = true;
    w.city.relations[i].regard = 0;
    let mut seen = false;
    for _ in 0..2 * 192 {
        days(&d, &mut w, 1);
        seen |= !w.city.threats.is_empty();
    }
    assert!(seen);
}
#[test]
fn ship_sheds_build_galleys_that_lie_at_anchor() {
    let (d, mut w) = quiet();
    road(&d, &mut w, (22, 11), (22, 38));
    road(&d, &mut w, (18, 38), (22, 38));
    let a = build(&d, &mut w, "arsenal", 18, 39);
    stock(&mut w, a, Good::Cedar, 400);
    stock(&mut w, a, Good::Weapons, 200);
    days(&d, &mut w, 80);
    assert_eq!((w.city.galleys, w.city.ships), (1, 0));
    assert_eq!(w.metric(&d, "galleys", None), Some(1));
    days(&d, &mut w, 20);
    assert_eq!(w.walkers.iter().filter(|(_, x)| x.kind == WalkerKind::Galley).count(), 1);
}
#[test]
fn a_seafaring_nation_that_is_already_ashore_comes_by_road() {
    let (mut d, mut w) = quiet();
    let egypt = at(&d, "egypt");
    threaten(&d, &mut w, "egypt", 6);
    let raid = w.city.threats[0].raid;
    assert_ne!(w.arrival(&d, raid), w.map.land_entry, "from its ships");
    d.partners[egypt].ashore.push(w.scenario.id.clone());
    assert_eq!(w.arrival(&d, raid), w.map.land_entry);
    let mut most = 0;
    for _ in 0..40 {
        days(&d, &mut w, 1);
        assert!(!w.walkers.iter().any(|(_, x)| x.kind == WalkerKind::FoeShip));
        most = most.max(w.walkers.iter().filter(|x| x.1.kind == WalkerKind::Raider).count());
    }
    assert_eq!(most, 6);
}

// Gifts and requests

#[test]
fn a_nation_likes_best_what_it_buys() {
    let (d, mut w) = quiet();
    let store = build(&d, &mut w, "storehouse", 26, 14);
    let i = at(&d, "egypt");
    let sells = |g: Good| d.partners[i].sells.iter().any(|o| o.good == g);
    let buys = |g: Good| d.partners[i].buys.iter().any(|o| o.good == g);
    let find = |f: &dyn Fn(Good) -> bool| Good::ALL.iter().copied().find(|g| !g.is_food() && f(*g)).unwrap();
    let (wanted, other, own) = (find(&buys), find(&|g| !buys(g) && !sells(g)), find(&|g| !buys(g) && sells(g)));
    let worth = |g| w.present(&d, i, g).1;
    assert!(worth(wanted) > worth(other) && worth(other) > worth(own) && worth(own) > 0);
    let give = Command::Present { nation: "egypt".into(), good: wanted };
    assert_eq!(does(&d, &mut w, give.clone()), Err(Rejected::NotEnoughGoods));
    let loads = w.present(&d, i, wanted).0;
    stock(&mut w, store, wanted, loads * LOAD * 4);
    let mut was = (w.relation(i).regard, i32::MAX);
    for n in 0..4 {
        does(&d, &mut w, give.clone()).unwrap();
        let by = w.relation(i).regard - was.0;
        assert!(by > 0 && by < was.1, "gift {n} added {by}");
        assert_eq!(w.stored(&d, wanted), loads * LOAD * (3 - n));
        was = (w.relation(i).regard, by);
    }
    assert_eq!(does(&d, &mut w, give), Err(Rejected::EnoughGifts));
    let far = Command::Present { nation: "tarshish".into(), good: wanted };
    assert_eq!(does(&d, &mut w, far), Err(Rejected::NotAvailable));
    assert!(proof::broken_invariants(&w, &d).is_empty());
}
#[test]
fn a_loved_city_trades_on_better_terms() {
    let (d, mut w) = quiet();
    let i = at(&d, "egypt");
    let (buys, sells) = (&d.partners[i].buys[0], &d.partners[i].sells[0]);
    let mut seen = vec![];
    for regard in [10, 20, 50, 70, 90] {
        w.city.relations[i].regard = regard;
        seen.push((w.price(&d, i, buys, true, false), -w.price(&d, i, sells, false, false), w.quota(&d, i, buys)));
    }
    assert!(seen.windows(2).all(|s| s[0].0 < s[1].0 && s[0].1 < s[1].1 && s[0].2 <= s[1].2), "{seen:?}");
    assert!(seen[0].2 < seen[4].2);
    assert_eq!((seen[2].0, seen[2].2), (buys.price, buys.loads), "in between, the usual price");
    let far = at(&d, "tarshish");
    w.city.relations[far].regard = 0;
    assert_eq!(w.terms(far), (0, 100), "those far away think nothing of us");
}
#[test]
fn friends_lend_a_hand_with_silver_once_a_year() {
    let (d, mut w) = quiet();
    let i = at(&d, "egypt");
    let ask = Command::AskSilver { nation: "egypt".into() };
    w.city.relations[i].regard = GIVES_GOODS - 1;
    assert_eq!(does(&d, &mut w, ask.clone()), Err(Rejected::LowRegard));
    w.city.relations[i].regard = 95;
    let money = w.city.money;
    does(&d, &mut w, ask.clone()).unwrap();
    assert_eq!(w.city.money, money + w.purse(&d, i));
    assert!(w.relation(i).regard < 95);
    assert_eq!(does(&d, &mut w, ask), Err(Rejected::AskedLately));
    assert!(proof::broken_invariants(&w, &d).is_empty());
}
#[test]
fn a_weak_rival_gives_in_to_a_strong_city() {
    let (d, mut w) = quiet();
    let i = at(&d, "philistia");
    let ask = Command::AskSilver { nation: "philistia".into() };
    w.city.relations[i].regard = 65;
    assert!(w.demands(i), "a rival is never asked, however mild");
    assert_eq!(does(&d, &mut w, ask.clone()), Err(Rejected::Unafraid));
    w.city.relations[i].regard = 40;
    company(&d, &mut w, Troop::Archers);
    w.city.relations[i].hurt = 90;
    assert!(w.fears_us(&d, i));
    does(&d, &mut w, ask).unwrap();
    assert!(w.relation(i).regard < 20, "and hates it for that");
    // Those who like us are asked, and no number of soldiers changes their answer.
    let j = at(&d, "egypt");
    w.city.relations[j].hurt = 100;
    w.city.relations[j].regard = 30;
    assert!(!w.demands(j) && w.fears_us(&d, j));
    assert_eq!(w.grants(&d, j, GIVES_GOODS), Err(Rejected::LowRegard));
    w.city.relations[j].regard = 29;
    assert!(w.demands(j) && w.grants(&d, j, GIVES_GOODS).is_ok());
    assert_eq!(w.grants(&d, j, GIVES_AID), Err(Rejected::NotAvailable), "no soldiers from those who hate us");
}
#[test]
fn fond_partners_send_presents() {
    let came = [40, 90].map(|regard| {
        let (d, mut w) = quiet();
        build(&d, &mut w, "storehouse", 26, 14);
        let i = at(&d, "egypt");
        does(&d, &mut w, Command::Route { partner: "egypt".into() }).unwrap();
        (0..240).any(|_| {
            w.city.relations[i].regard = regard;
            // Nobody mends anything here.
            w.buildings.iter_mut().for_each(|(_, b)| (b.fire, b.damage) = (0, 0));
            days(&d, &mut w, 16);
            events(&mut w).iter().any(|e| matches!(e, EventKind::PresentCame { loads: 1.., .. }))
        })
    });
    assert_eq!(came, [false, true]);
}
