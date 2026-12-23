//! The rules, scenarios and maps, built into the program and checked on load.
use sim::{BuildingDef, Defs, Rules, Scenario, TierDef, TileMap, World};

fn options() -> ron::Options {
    ron::Options::default()
}

/// Read the rules. Any mistake in the data files is reported here.
pub fn defs() -> Result<Defs, String> {
    let o = options();
    let buildings: Vec<BuildingDef> =
        o.from_str(include_str!("../../../data/buildings.ron")).map_err(|e| format!("buildings.ron: {e}"))?;
    let tiers: Vec<TierDef> =
        o.from_str(include_str!("../../../data/houses.ron")).map_err(|e| format!("houses.ron: {e}"))?;
    let rules: Rules = o.from_str(include_str!("../../../data/rules.ron")).map_err(|e| format!("rules.ron: {e}"))?;
    let defs = Defs { buildings, tiers, rules };
    let problems = defs.problems();
    if problems.is_empty() { Ok(defs) } else { Err(problems.join("\n")) }
}

pub fn scenarios() -> Result<Vec<Scenario>, String> {
    options().from_str(include_str!("../../../data/scenarios.ron")).map_err(|e| format!("scenarios.ron: {e}"))
}

pub fn map(id: &str) -> Result<TileMap, String> {
    let text = match id {
        "sarepta" => include_str!("../../../data/maps/sarepta.txt"),
        "arwad" => include_str!("../../../data/maps/arwad.txt"),
        "sandbox" => include_str!("../../../data/maps/sandbox.txt"),
        _ => return Err(format!("no map called '{id}'")),
    };
    TileMap::parse(text).map_err(|e| format!("{id}: {e}"))
}

/// Start a scenario from its id.
pub fn start(defs: &Defs, id: &str, seed: u64) -> Result<World, String> {
    let s = scenarios()?.into_iter().find(|s| s.id == id).ok_or(format!("no scenario called '{id}'"))?;
    Ok(World::new(defs, s, map(id)?, seed))
}

#[cfg(test)]
mod tests {
    #[test]
    fn data_is_valid() {
        super::defs().unwrap();
        for s in super::scenarios().unwrap() {
            let m = super::map(&s.id).unwrap();
            assert!(m.is_water(m.sea_entry), "{}: ships need a sea entry", s.id);
            assert!(!m.shoals.is_empty(), "{}: boats need a shoal", s.id);
            let sea = m.flood(m.sea_entry, true, |p| m.is_sailable(p));
            assert!(m.shoals.iter().all(|p| sea.dist(&m, *p).is_some()), "{}: landlocked shoal", s.id);
            assert!(m.is_road(m.land_entry), "{}: settlers need a road in", s.id);
        }
    }
}
