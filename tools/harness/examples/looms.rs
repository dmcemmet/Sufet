//! A clothiers' quarter beside the reference town, in February, when the flax is in
//! flower, for a picture. `looms TOWN.world OUT.world`
use sim::*;

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let defs = data::defs()?;
    let mut w = World::load(&defs, &std::fs::read(&args[0]).map_err(|e| e.to_string())?)?;
    w.city.money = 20_000;
    // Sarepta does not know robes.
    w.scenario.buildings.clear();
    // Hands for the new workshops: those of the clay pits.
    let idle: Vec<Pos> = w.buildings.iter().filter(|b| defs.b(b.1.def).id == "clay_pit").map(|b| b.1.at).collect();
    let mut orders = vec![Command::Road { from: Pos { x: 46, y: 39 }, to: Pos { x: 46, y: 42 } }];
    orders.push(Command::Road { from: Pos { x: 46, y: 42 }, to: Pos { x: 53, y: 42 } });
    orders.extend(idle.into_iter().map(|at| Command::Clear { from: at, to: at }));
    for (kind, x, y) in [
        ("flax_field", 47, 39),
        ("flax_field", 50, 39),
        ("sheepfold", 53, 43),
        ("linen_weaver", 47, 43),
        ("robe_maker", 49, 43),
        ("weaver", 51, 43),
    ] {
        orders.push(Command::Build { kind: kind.into(), at: Pos { x, y } });
    }
    for o in orders {
        w.apply(&defs, &o).map_err(|e| format!("{o:?}: {}", e.label()))?;
    }
    let shops: Vec<Id> = w.buildings.iter().filter(|b| b.1.at.y == 43 && b.1.at.x >= 47).map(|b| b.0).collect();
    for id in shops {
        let b = w.buildings.get_mut(id).unwrap();
        for g in [Good::Flax, Good::Cloth, Good::Purple] {
            b.stock[g.i()] = 600;
        }
    }
    for _ in 0..DAYS_PER_YEAR / 2 * TICKS_PER_DAY {
        w.step(&defs);
    }
    while w.date().month != 1 {
        w.step(&defs);
    }
    for (_, b) in w.buildings.iter().filter(|(_, b)| b.at.y >= 40 && b.at.x >= 44) {
        println!("{} {}/{}", defs.b(b.def).id, b.workers, defs.b(b.def).workers);
    }
    std::fs::write(&args[1], w.save(&defs)).map_err(|e| e.to_string())
}
