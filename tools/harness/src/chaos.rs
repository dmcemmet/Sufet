//! Orders without sense, for tests: whatever is asked of a city, nothing may
//! panic and the books must balance.
use sim::*;

/// Any order at all. Most are refused.
pub fn order(d: &Defs, w: &World, g: &mut Rng) -> Command {
    let (wide, high) = (w.map.w as u32 + 2, w.map.h as u32 + 2);
    let mut p = || pos(g.below(wide) as i16 - 1, g.below(high) as i16 - 1);
    let (a, b) = (p(), p());
    let near = pos(a.x + g.below(6) as i16, a.y + g.below(6) as i16);
    let kind = d.buildings[g.below(d.buildings.len() as u32) as usize].id.clone();
    let good = Good::ALL[g.below(Good::N as u32) as usize];
    let n = g.below(700) as i32 - 50;
    match g.below(38) {
        0..3 => Command::Road { from: a, to: b },
        3..8 => Command::Build { kind, at: a },
        8 => Command::Fill { kind: "house".into(), from: a, to: near },
        9 => Command::Clear { from: a, to: near },
        10 => Command::Gatepost { at: a },
        11 => Command::Tax { rate: n / 10 },
        12 => Command::Priority { sector: Sector::ALL[g.below(Sector::N as u32) as usize], rank: g.below(10) as usize },
        13 if n % 3 == 0 => {
            Command::Close { at: w.buildings.iter().nth(n as usize % 7).map_or(a, |x| x.1.at), closed: n % 2 == 0 }
        }
        13 if n % 3 == 1 => {
            let at = w.buildings.iter().nth(n as usize % 7).map_or(a, |x| x.1.at);
            Command::OrderAll { at, order: if n % 2 == 0 { Order::Accept } else { Order::Refuse } }
        }
        13 if n % 3 == 2 && a.x % 2 == 0 => {
            let at = w.buildings.iter().nth(n as usize % 7).map_or(a, |x| x.1.at);
            let good = Good::ALL[g.below(Good::N as u32) as usize];
            Command::Most { at, good, units: (n % 4 > 0).then_some(n * 10) }
        }
        13 => {
            let at = w.buildings.iter().next().map_or(a, |x| x.1.at);
            Command::Order {
                at,
                good,
                order: [Order::Accept, Order::Refuse, Order::Fetch, Order::Empty][g.below(4) as usize],
            }
        }
        14 => {
            let mode = [Trade::None, Trade::Import, Trade::Export][g.below(3) as usize];
            if n % 2 == 0 {
                Command::Trade { good, mode, level: n }
            } else {
                Command::Deal { good, mode, yearly: (n % 3 != 0).then_some(n) }
            }
        }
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
        27 if n % 2 == 0 => Command::Bridge { from: a, to: if n % 4 == 0 { a } else { near } },
        27 => Command::Avenue { from: a, to: near },
        28 => Command::Venture {
            id: d.ventures[g.below(d.ventures.len() as u32) as usize].id.clone(),
            escort: n % 2 == 0,
        },
        29 => Command::Compete { art: Art::ALL[g.below(Art::ALL.len() as u32) as usize], trained: n % 2 == 0 },
        30 => Command::Level { level: Level::ALL[g.below(Level::ALL.len() as u32) as usize] },
        31 => Command::Homage,
        32 => Command::Toll,
        33 => Command::Borrow { take: n % 2 == 0 },
        34 => Command::Repay,
        35 => Command::Present { nation: d.partners[g.below(16) as usize].id.clone(), good },
        36 => Command::AskSilver { nation: d.partners[g.below(16) as usize].id.clone() },
        _ => Command::Undo,
    }
}

/// Give a city `rounds` times a dozen orders and two days to live with them.
/// Every fifty rounds a copy is saved and loaded, which must then fare the same.
/// Returns how many orders were taken.
pub fn riot(d: &Defs, w: &mut World, seed: u64, rounds: usize) -> usize {
    let (mut g, mut taken) = (Rng::new(seed), 0);
    let mut twin: Option<World> = None;
    for round in 0..rounds {
        if round % 50 == 0 {
            twin = Some(World::load(d, &w.save(d)).expect("a city can be saved at any time"));
        }
        for _ in 0..12 {
            let c = order(d, w, &mut g);
            let done = w.apply(d, &c);
            taken += done.is_ok() as usize;
            if let Some(t) = &mut twin {
                assert_eq!(t.apply(d, &c), done, "a loaded city took {c:?} differently");
            }
        }
        for _ in 0..2 * TICKS_PER_DAY {
            w.step(d);
            twin.iter_mut().for_each(|t| t.step(d));
        }
        let broken = proof::broken_invariants(w, d);
        assert!(broken.is_empty(), "seed {seed}, round {round}: {broken:?}");
        for id in w.buildings.ids() {
            assert!(!w.explain(d, id).is_empty());
        }
        assert_eq!(twin.as_ref().map(World::hash), Some(w.hash()), "seed {seed}, round {round}: saves differ");
    }
    taken
}
