//! Play a city that has hunters up to a shot at a herd, for a picture. Prints where.
//! `hunt CITY.world OUT.world [aim|fallen|carry]`
use sim::*;

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let defs = data::defs()?;
    let mut w = World::load(&defs, &std::fs::read(&args[0]).map_err(|e| e.to_string())?)?;
    let what = args.get(2).map_or("aim", |s| s.as_str());
    for _ in 0..DAYS_PER_YEAR * 2 * TICKS_PER_DAY {
        w.step(&defs);
        let seen = w.walkers.iter().map(|w| w.1).find(|h| {
            h.kind == WalkerKind::Hunter
                // Not behind trees.
                && area(&w.map, h.tile, 1, 4).all(|p| !w.map.tree[w.map.i(p)])
                && match what {
                    "aim" => h.aim.is_some() && h.wait == 3,
                    "fallen" => h.served == 3 && h.wait > 20,
                    _ => h.cargo.is_some(),
                }
        });
        if let Some(h) = seen {
            println!("{},{}", h.tile.x, h.tile.y);
            return std::fs::write(&args[1], w.save(&defs)).map_err(|e| e.to_string());
        }
    }
    Err("nobody hunted".into())
}
