//! The whole state: saving, repeating, and surviving nonsense.
mod common;
use common::*;
use sim::*;

/// A city loaded from a save must go on exactly as the one that was saved,
/// whatever its people were doing at the time.
#[test]
fn a_loaded_city_goes_on_identically() {
    let d = data::defs().unwrap();
    let mut a = data::demo_town(&d);
    for part in [1, 333, 2000] {
        (0..part).for_each(|_| a.step(&d));
        let mut b = World::load(&d, &a.save(&d)).unwrap();
        assert_eq!(a.hash(), b.hash());
        (0..1500).for_each(|_| {
            a.step(&d);
            b.step(&d)
        });
        assert_eq!(a.hash(), b.hash());
    }
    assert!(a.walkers.len() > 10, "the test needs a busy town");
}
#[test]
fn the_same_seed_and_orders_give_the_same_city() {
    let d = data::defs().unwrap();
    assert_eq!(data::demo_town(&d).hash(), data::demo_town(&d).hash());
}
#[test]
fn damaged_saves_are_refused_without_a_panic() {
    let (d, w) = plain();
    let good = w.save(&d);
    assert!(World::load(&d, &good[..good.len() / 2]).is_err());
    assert!(World::load(&d, &[]).is_err());
}

/// Thousands of random orders, sensible or not. Nothing may panic, and the
/// books must balance every day.
#[test]
fn random_orders_never_break_the_city() {
    for seed in 0..6u64 {
        let (d, mut w) = plain();
        w.scenario.raids = (0..3)
            .map(|i| Raid {
                year: i,
                month: 11,
                from: "Pirates".into(),
                men: 9,
                ransom: 200,
                text: String::new(),
                nation: None,
            })
            .collect();
        let mut g = Rng::new(seed);
        let mut done = 0;
        for _ in 0..150 {
            for _ in 0..12 {
                let mut p = || pos(g.below(50) as i16 - 1, g.below(50) as i16 - 1);
                let (a, b) = (p(), p());
                let near = pos(a.x + g.below(6) as i16, a.y + g.below(6) as i16);
                let kind = d.buildings[g.below(d.buildings.len() as u32) as usize].id.clone();
                let good = Good::ALL[g.below(Good::N as u32) as usize];
                let n = g.below(700) as i32 - 50;
                let c = match g.below(34) {
                    0..3 => Command::Road { from: a, to: b },
                    3..8 => Command::Build { kind, at: a },
                    8 => Command::Fill { kind: "house".into(), from: a, to: near },
                    9 => Command::Clear { from: a, to: near },
                    10 => Command::Gatepost { at: a },
                    11 => Command::Tax { rate: n / 10 },
                    12 => Command::Priority {
                        sector: Sector::ALL[g.below(Sector::N as u32) as usize],
                        rank: g.below(10) as usize,
                    },
                    13 if n % 3 == 0 => Command::Close {
                        at: w.buildings.iter().nth(n as usize % 7).map_or(a, |x| x.1.at),
                        closed: n % 2 == 0,
                    },
                    13 => {
                        let at = w.buildings.iter().next().map_or(a, |x| x.1.at);
                        Command::Order {
                            at,
                            good,
                            order: [Order::Accept, Order::Refuse, Order::Fetch, Order::Empty][g.below(4) as usize],
                        }
                    }
                    14 => Command::Trade {
                        good,
                        mode: [Trade::None, Trade::Import, Trade::Export][g.below(3) as usize],
                        level: n,
                    },
                    15 => Command::Route { partner: d.partners[g.below(8) as usize].id.clone() },
                    16 => Command::Ship { partner: d.partners[g.below(8) as usize].id.clone(), add: n % 2 == 0 },
                    17 => Command::Feast { god: God::ALL[g.below(4) as usize], scale: Scale::ALL[g.below(3) as usize] },
                    18 => Command::Raise { troop: Troop::ALL[g.below(2) as usize] },
                    19 => {
                        let company = 1 + g.below(4) as u16;
                        if n % 9 == 0 {
                            Command::Disband { company }
                        } else {
                            Command::Muster { company, at: (n % 3 > 0).then_some(a) }
                        }
                    }
                    20 => Command::Ransom { threat: g.below(3) as usize },
                    21 => Command::Gift { nation: d.partners[g.below(16) as usize].id.clone() },
                    22 => Command::Ask { nation: d.partners[g.below(16) as usize].id.clone(), good },
                    23 => Command::Aid { nation: d.partners[g.below(16) as usize].id.clone() },
                    24 => Command::Tribute { nation: d.partners[g.below(16) as usize].id.clone() },
                    25 => Command::March {
                        nation: d.partners[g.below(16) as usize].id.clone(),
                        aim: if n % 2 == 0 { Aim::Conquer } else { Aim::Plunder(good) },
                        companies: w.ready().map(|c| c.id).collect(),
                    },
                    26 => Command::Submit { threat: g.below(3) as usize },
                    27 => Command::Avenue { from: a, to: near },
                    28 => Command::Venture {
                        id: d.ventures[g.below(d.ventures.len() as u32) as usize].id.clone(),
                        escort: n % 2 == 0,
                    },
                    29 => {
                        Command::Compete { art: Art::ALL[g.below(Art::ALL.len() as u32) as usize], trained: n % 2 == 0 }
                    }
                    30 => Command::Level { level: Level::ALL[g.below(Level::ALL.len() as u32) as usize] },
                    31 => Command::Homage,
                    32 => Command::Toll,
                    _ => Command::Undo,
                };
                done += w.apply(&d, &c).is_ok() as i32;
            }
            days(&d, &mut w, 2);
            for id in w.buildings.ids() {
                assert!(!w.explain(&d, id).is_empty());
            }
        }
        assert!(done > 200, "only {done} orders were taken");
        assert_eq!(World::load(&d, &w.save(&d)).unwrap().hash(), w.hash());
    }
}
