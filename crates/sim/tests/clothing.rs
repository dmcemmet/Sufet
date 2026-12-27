//! Linen for ordinary good houses, wool for merchants, robes for the greatest.
mod common;
use common::*;
use sim::*;

fn wants(d: &Defs, house: &str, g: Good) -> bool {
    d.tiers.iter().find(|t| t.name == house).unwrap().goods.contains(&g)
}

#[test]
fn clothes_follow_rank() {
    let d = data::defs().unwrap();
    for (house, linen, cloth, robes) in [
        ("Plastered house", false, false, false),
        ("Courtyard house", true, false, false),
        ("Two-storey house", true, false, false),
        ("Merchant's house", true, true, false),
        ("Walled house", true, false, false),
        ("Pillared house", false, true, false),
        ("Shipowner's mansion", false, false, true),
        ("House of a merchant prince", false, false, true),
    ] {
        let worn = [Good::Linen, Good::Cloth, Good::Robes].map(|g| wants(&d, house, g));
        assert_eq!(worn, [linen, cloth, robes], "{house}");
    }
    assert!(d.is_luxury(Good::Robes), "ordinary bazaars leave robes to the luxury market");
    assert!(!d.is_luxury(Good::Linen) && !d.is_luxury(Good::Cloth));
}

#[test]
fn a_robe_goes_through_every_workshop() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    for (kind, x, from, to) in [
        ("linen_weaver", 26, vec![(Good::Flax, 400)], Good::Linen),
        ("robe_maker", 30, vec![(Good::Cloth, 300), (Good::Purple, 100)], Good::Robes),
    ] {
        let id = build(&d, &mut w, kind, x, 11);
        from.iter().for_each(|(g, n)| stock(&mut w, id, *g, *n));
        days(&d, &mut w, 100);
        assert!(w.city.made[to.i()] > 0, "{kind}: {:?}", w.explain(&d, id));
    }
}

/// One household in a year, with more of everything than it can use.
#[test]
fn clothes_last_longer_than_jars() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    let tier = d.tiers.iter().position(|t| t.name == "Courtyard house").unwrap() as u8;
    let id = w.buildings.iter().find(|(_, b)| b.house.is_some()).unwrap().0;
    let goods = [Good::Pottery, Good::Linen];
    let mut used = [0; 2];
    for _ in 0..96 {
        let h = w.buildings.get_mut(id).unwrap().house.as_mut().unwrap();
        (h.tier, h.people, h.bad_days) = (tier, 32, 0);
        goods.iter().for_each(|g| h.stock[g.i()] = 500);
        // Goods out of nowhere would upset the books that `days` checks.
        (0..TICKS_PER_DAY).for_each(|_| w.step(&d));
        let h = w.buildings.get(id).unwrap().house.as_ref().unwrap();
        // The seller may bring some, but nothing else takes any away.
        goods.iter().enumerate().for_each(|(i, g)| used[i] += (500 - h.stock[g.i()]).max(0));
    }
    assert!((31..=33).contains(&used[0]), "half a year of jars for 32 people: {used:?}");
    assert!((15..=17).contains(&used[1]), "and clothes: {used:?}");
}

/// A bazaar has one buyer, who should not walk for what nobody would take.
#[test]
fn bazaars_leave_what_no_house_wants() {
    let (d, mut w) = plain();
    town(&d, &mut w);
    let store = build(&d, &mut w, "storehouse", 26, 11);
    let shop = w.buildings.iter().find(|(_, b)| d.b(b.def).id == "bazaar").map(|b| b.0);
    let shop = shop.unwrap_or_else(|| build(&d, &mut w, "bazaar", 30, 11));
    for g in [Good::Cloth, Good::Pottery] {
        stock(&mut w, store, g, 800);
    }
    days(&d, &mut w, 60);
    let poor = w.buildings.iter().filter_map(|(_, b)| b.house.as_ref()).all(|h| h.tier < 6);
    assert!(poor, "nobody here is near a merchant's house");
    assert_eq!(has(&w, shop, Good::Cloth), 0);
}

/// Linen stands between a plastered house and all the better ones, so no mission may be without.
#[test]
fn every_mission_can_get_linen() {
    let d = data::defs().unwrap();
    for s in data::scenarios().unwrap() {
        let mut w = data::start(&s.id, 1).unwrap();
        w.story.at = w.story.stages.len().saturating_sub(1) as u8;
        w.city.money = 100_000;
        let bought = (0..d.partners.len())
            .any(|i| w.knows(&d, i) && d.partners[i].sells.iter().any(|o| matches!(o.good, Good::Linen | Good::Flax)));
        let grown = w.allows("linen_weaver") && w.allows("flax_field") && {
            let (wide, tall) = (w.map.w as i16, w.map.h as i16);
            let spots = (0..tall).flat_map(|y| (0..wide).map(move |x| pos(x, y)));
            let sow = |at| Command::Build { kind: "flax_field".into(), at };
            spots.into_iter().any(|at| w.apply(&d, &sow(at)).is_ok())
        };
        assert!(bought || grown, "{}", s.id);
        println!("{}: grown {grown}, bought {bought}", s.id);
    }
}
