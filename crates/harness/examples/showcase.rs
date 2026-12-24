//! A quarter with one of everything, arranged by hand and not earned by play:
//! for looking at art and for the pictures in the documents.
//! `cargo run --release -p harness --example showcase out/showcase.world`
use data::mapgen::{Land, Plan};
use sim::*;

/// What stands where, from the upper corner of the quarter.
const PLAN: &[(&str, i16, i16)] = &[
    ("storehouse", 1, 18),
    ("great_temple", 1, 1),
    ("great_temple_eshmun", 7, 1),
    ("palace", 13, 1),
    ("sphinx", 18, 1),
    ("sphinx", 18, 3),
    ("pillar", 19, 5),
    ("palms", 18, 5),
    ("palms", 17, 5),
    ("palms", 13, 5),
    ("lotus_pool", 14, 5),
    ("temple_astarte", 21, 1),
    ("temple_eshmun", 25, 1),
    ("temple_baal", 29, 1),
    ("temple", 33, 1),
    ("lotus_pool", 21, 5),
    ("pavilion", 24, 5),
    ("stele", 27, 5),
    ("stele", 28, 5),
    ("palms", 29, 5),
    ("pavilion", 31, 5),
    ("statue", 34, 5),
    ("palms", 35, 5),
    ("garden", 30, 6),
    ("great_house", 1, 8),
    ("great_house", 4, 8),
    ("great_house", 7, 8),
    ("great_house", 10, 8),
    ("great_house", 1, 11),
    ("great_house", 4, 11),
    ("great_house", 7, 11),
    ("great_house", 10, 11),
    ("wrestling_ground", 21, 8),
    ("banquet_hall", 25, 8),
    ("scribal_school", 21, 12),
    ("letters_court", 24, 12),
    ("singers_school", 27, 12),
    ("stage", 30, 12),
    ("healer", 30, 8),
    ("fountain", 33, 8),
    ("bazaar", 33, 12),
    ("barracks", 1, 15),
    ("barracks", 5, 15),
    ("mint", 21, 15),
    ("foundry", 24, 15),
    ("bronzesmith", 27, 15),
    ("bloomery", 30, 15),
    ("blacksmith", 33, 15),
    ("dyeworks", 21, 18),
    ("weaver", 25, 19),
    ("woodcutters", 28, 19),
    ("sheepfold", 31, 19),
    ("quarry", 34, 19),
    ("copper_mine", 37, 1),
    ("iron_mine", 37, 8),
    ("silver_mine", 37, 15),
    ("tower", 9, 19),
    ("tower", 15, 19),
];

/// The first families will not come to an empty storehouse.
fn stock(w: &mut World) {
    let id = w.buildings.ids().pop().unwrap();
    let b = w.buildings.get_mut(id).unwrap();
    for g in [Good::Pottery, Good::Oil, Good::Weapons, Good::Purple] {
        b.stock[g.i()] = 800;
        w.city.made[g.i()] += 800;
    }
}

/// Every kind of neighbour, galleys at the nearest shore, an army abroad and an
/// Egyptian fleet on its way.
fn neighbours(defs: &Defs, w: &mut World, near: Pos) {
    let shed = &defs.buildings[defs.find("arsenal").unwrap()];
    let mut shores: Vec<Pos> = (0..w.map.terrain.len()).map(|i| w.map.at(i)).collect();
    shores.sort_by_key(|p| (p.dist(near), *p));
    let shore = shores.into_iter().find(|p| w.can_place(shed, *p).is_ok()).unwrap();
    w.apply(defs, &Command::Build { kind: shed.id.clone(), at: shore }).unwrap();
    println!("ship sheds at {shore:?}");
    let nation = |id: &str| defs.partners.iter().position(|p| p.id == id).unwrap();
    for (id, stance, regard) in [
        ("israel", Stance::Vassal, 40),
        ("cyprus", Stance::Vassal, 8),
        ("assyria", Stance::Lord, 45),
        ("egypt", Stance::Rival, 5),
        ("greece", Stance::Friend, 90),
    ] {
        let r = &mut w.city.relations[nation(id)];
        (r.stance, r.regard, r.revolt) = (stance, regard, id == "cyprus");
    }
    w.city.relations[nation("assyria")].owed = 400;
    w.city.galleys = 5;
    for c in &mut w.city.companies {
        (c.men, c.morale) = (COMPANY, 80);
    }
    w.tick = 5 * DAYS_PER_MONTH * TICKS_PER_DAY;
    w.scenario.raids.push(Raid {
        year: 99,
        month: 0,
        from: "Egypt".into(),
        men: 24,
        ransom: 900,
        text: "They want tribute every year, and mean to have it from the governor's own hand.".into(),
        nation: Some("egypt".into()),
    });
    let due = w.tick + 6 * TICKS_PER_DAY;
    w.city.threats.push(Threat { raid: w.scenario.raids.len() as u16 - 1, due });
    let company = w.city.companies[1].id;
    for c in [
        Command::March { nation: "philistia".into(), aim: Aim::Plunder(Good::Oil), companies: vec![company] },
        Command::Aid { nation: "greece".into() },
    ] {
        w.apply(defs, &c).unwrap_or_else(|e| println!("{c:?}: {}", e.label()));
    }
}

fn main() {
    let defs = data::defs().unwrap();
    let plan = Plan { land: Land::Peninsula, size: 96, seed: 5 };
    let mut w = data::free(&defs, plan, 500_000, true).unwrap();
    // The place with the fewest tiles of water, and among those the nearest to it.
    let water = |w: &World, x: i16, y: i16, dx: i16, dy: i16| {
        (y..y + dy)
            .flat_map(|y| (x..x + dx).map(move |x| pos(x, y)))
            .filter(|p| w.map.terrain[w.map.i(*p)].is_water())
            .count()
    };
    let (_, _, x0, y0) = (4..50i16)
        .flat_map(|x| (4..66i16).map(move |y| (x, y)))
        .map(|(x, y)| (water(&w, x, y, 41, 23), usize::MAX - water(&w, x - 4, y - 4, 49, 31), x, y))
        .min()
        .unwrap();
    for y in y0..y0 + 23 {
        for x in x0..x0 + 41 {
            let i = w.map.i(pos(x, y));
            w.map.terrain[i] = Terrain::Grass;
            (w.map.tree[i], w.map.groundwater[i], w.map.ore[i]) = (false, true, None);
        }
    }
    for (y, g) in [(1, Good::Copper), (8, Good::IronOre), (15, Good::SilverOre)] {
        // The mine is cut into the corner of its outcrop, beside the street.
        for (dx, dy) in (0..16).map(|i| (i % 4, i / 4)).filter(|t| !matches!(t, (0 | 1, 1))) {
            let i = w.map.i(pos(x0 + 37 + dx, y0 + y + dy));
            w.map.terrain[i] = Terrain::Rock;
            w.map.ore[i] = Some(g);
        }
    }
    for (dx, dy) in [(27, 19), (27, 20), (30, 19), (30, 20), (28, 18), (29, 18)] {
        let i = w.map.i(pos(x0 + dx, y0 + dy));
        w.map.tree[i] = true;
    }
    for (dx, dy) in [(35, 18), (34, 18), (33, 18), (34, 19), (35, 19)] {
        let i = w.map.i(pos(x0 + dx, y0 + dy));
        w.map.terrain[i] = Terrain::Rock;
    }
    let order = |w: &mut World, c: Command| {
        if let Err(e) = w.apply(&defs, &c) {
            println!("{c:?}: {}", e.label());
        }
    };
    let at = |x: i16, y: i16| pos(x0 + x, y0 + y);
    for y in [0, 7, 14, 21] {
        order(&mut w, Command::Road { from: at(0, y), to: at(40, y) });
    }
    for x in [0, 20, 36] {
        order(&mut w, Command::Road { from: at(x, 0), to: at(x, 21) });
    }
    for x in 0..=40 {
        order(&mut w, Command::Build { kind: "wall".into(), at: at(x, 22) });
    }
    for (kind, x, y) in PLAN {
        order(&mut w, Command::Build { kind: (*kind).into(), at: at(*x, *y) });
        if *kind == "storehouse" {
            stock(&mut w);
        }
    }
    order(&mut w, Command::Fill { kind: "house".into(), from: at(13, 8), to: at(18, 13) });
    order(&mut w, Command::Fill { kind: "house".into(), from: at(9, 15), to: at(18, 18) });
    let mut lords = 0;
    for id in w.buildings.ids() {
        let b = w.buildings.get_mut(id).unwrap();
        let d = defs.b(b.def);
        b.workers = d.workers;
        if let Kind::Monument { stages, .. } = &d.kind {
            b.stage = stages.len() as u8;
        }
        if let Some(h) = &mut b.house {
            if d.elite {
                h.tier = 8 + lords % 4;
                lords += 1;
            } else {
                h.tier = 5 + (b.at.x % 3) as u8;
            }
            h.people = defs.tiers[h.tier as usize].people;
            w.city.people += h.people;
            w.city.arrived += h.people;
            h.services = [200; Service::N];
        }
    }
    w.rebuild(&defs);
    for troop in [Troop::Spearmen, Troop::Archers] {
        w.apply(&defs, &Command::Raise { troop }).unwrap_or_else(|e| println!("{troop:?}: {}", e.label()));
    }
    let homes: Vec<_> = w.city.companies.iter().map(|c| c.id).collect();
    println!("quarter at {x0},{y0}; companies {homes:?}");
    neighbours(&defs, &mut w, at(20, 11));
    std::fs::write(std::env::args().nth(1).unwrap(), w.save()).unwrap();
}
