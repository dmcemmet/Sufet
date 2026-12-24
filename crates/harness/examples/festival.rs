//! A grand festival, a ferry, a royal tomb and an avenue, arranged by hand and
//! not earned by play: for looking at art and for the pictures in the documents.
//! `cargo run --release -p harness --example festival out/festival.world`
use data::mapgen::{Land, Plan};
use sim::*;

fn main() {
    let defs = data::defs().unwrap();
    let plan = Plan { land: Land::Coast, size: 64, seed: 3 };
    let mut w = data::free(&defs, plan, 500_000, true).unwrap();
    let (x0, y0) = (10i16, 8i16);
    let at = |x: i16, y: i16| pos(x0 + x, y0 + y);
    // Two banks with a channel between them, joined by a sound to the open sea.
    for y in 0..26 {
        for x in 0..44 {
            let i = w.map.i(at(x, y));
            let shore = (21..23).contains(&x) || (31..33).contains(&x);
            w.map.terrain[i] = match x {
                23..31 => Terrain::Deep,
                _ if shore => Terrain::Sand,
                _ => Terrain::Grass,
            };
            (w.map.tree[i], w.map.groundwater[i], w.map.ore[i], w.map.road[i]) = (false, true, None, false);
        }
    }
    // Kings are buried in rock.
    let crag = [(18, 1), (18, 2), (18, 3), (18, 4), (19, 2), (19, 3), (17, 1), (16, 1)];
    for (x, y) in crag.into_iter().chain((0..8).map(|i| (14 + i % 4, 2 + i / 4))) {
        let i = w.map.i(at(x, y));
        w.map.terrain[i] = Terrain::Rock;
    }
    let order = |w: &mut World, c: Command| {
        if let Err(e) = w.apply(&defs, &c) {
            println!("{c:?}: {}", e.label());
        }
    };
    for (a, b) in
        [((0, 10), (20, 10)), ((33, 10), (43, 10)), ((13, 0), (13, 25)), ((4, 0), (4, 25)), ((38, 2), (38, 18))]
    {
        order(&mut w, Command::Road { from: at(a.0, a.1), to: at(b.0, b.1) });
    }
    for (a, b) in [((4, 14), (13, 14)), ((4, 20), (13, 20)), ((13, 16), (20, 16)), ((13, 19), (20, 19))] {
        order(&mut w, Command::Road { from: at(a.0, a.1), to: at(b.0, b.1) });
    }
    order(&mut w, Command::Avenue { from: at(0, 10), to: at(20, 10) });
    order(&mut w, Command::Avenue { from: at(13, 0), to: at(13, 25) });
    for (kind, x, y) in [
        ("square", 14, 11),
        ("temple", 14, 7),
        ("temple_astarte", 9, 7),
        ("royal_tomb", 14, 2),
        ("stage", 10, 11),
        ("wrestling_ground", 5, 11),
        ("storehouse", 5, 7),
        ("watchpost", 11, 2),
        ("ferry", 21, 9),
        ("ferry", 31, 9),
        ("water_boats", 21, 14),
        ("fountain", 14, 17),
        ("statue", 12, 9),
        ("palms", 12, 11),
        ("storehouse", 34, 11),
        ("garden", 17, 9),
        // The street of the arts.
        ("banquet_hall", 5, 15),
        ("letters_court", 8, 15),
        ("scribal_school", 10, 15),
        ("singers_school", 11, 17),
        ("healer", 11, 19),
        ("bazaar", 8, 11),
        ("mason", 3, 11),
        ("counting_house", 6, 5),
        ("granary", 0, 11),
    ] {
        order(&mut w, Command::Build { kind: kind.into(), at: at(x, y) });
    }
    for (a, b) in [
        ((2, 1), (3, 24)),
        ((5, 1), (9, 4)),
        ((5, 18), (10, 19)),
        ((5, 21), (12, 22)),
        ((16, 17), (20, 18)),
        ((16, 20), (20, 21)),
        ((36, 3), (41, 8)),
    ] {
        order(&mut w, Command::Fill { kind: "house".into(), from: at(a.0, a.1), to: at(b.0, b.1) });
    }
    for id in w.buildings.ids() {
        let b = w.buildings.get_mut(id).unwrap();
        let d = defs.b(b.def);
        b.workers = d.workers;
        match &d.kind {
            Kind::Monument { stages, .. } => b.stage = stages.len() as u8,
            Kind::Store { food: true, .. } | Kind::Bazaar { .. } => {
                b.stock[Good::Barley.i()] = 800;
                w.city.made[Good::Barley.i()] += 800;
            }
            Kind::Store { food: false, .. } => {
                for g in [Good::Barley, Good::Oil, Good::Pottery] {
                    let n = if b.at.x > x0 + 30 { 700 } else { 100 };
                    if !g.is_food() {
                        b.stock[g.i()] = n;
                        w.city.made[g.i()] += n;
                    }
                }
            }
            _ => {}
        }
        if matches!(d.kind, Kind::Service { trained: true, .. }) {
            b.troupe = 96;
        }
        if let Some(h) = &mut b.house {
            h.tier = 4 + (b.at.x % 3) as u8;
            h.people = defs.tiers[h.tier as usize].people;
            w.city.people += h.people;
            w.city.arrived += h.people;
            h.services = [200; Service::N];
        }
    }
    // The island sends to the far bank for jars.
    order(&mut w, Command::Order { at: at(5, 7), good: Good::Pottery, order: Order::Fetch });
    w.tick = 5 * DAYS_PER_MONTH * TICKS_PER_DAY;
    w.rebuild(&defs);
    w.city.festival = Some(Festival { god: God::Melqart, scale: Scale::Grand, due: w.tick });
    w.city.ships = 2;
    w.city.galleys = 1;
    println!("square at {:?}, ferry at {:?}", at(16, 13), at(26, 10));
    std::fs::write(std::env::args().nth(1).unwrap(), w.save()).unwrap();
}
