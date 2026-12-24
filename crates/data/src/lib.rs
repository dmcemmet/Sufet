//! The rules, scenarios and maps, built into the program and checked on load.
use sim::{
    BuildingDef, Command, DAYS_PER_MONTH, DAYS_PER_YEAR, Defs, Partner, Rules, Scenario, TICKS_PER_DAY, TierDef,
    TileMap, Venture, World,
};

mod land;
pub mod mapgen;
pub mod missions;
pub mod survey;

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
    let partners: Vec<Partner> =
        o.from_str(include_str!("../../../data/partners.ron")).map_err(|e| format!("partners.ron: {e}"))?;
    let ventures: Vec<Venture> =
        o.from_str(include_str!("../../../data/ventures.ron")).map_err(|e| format!("ventures.ron: {e}"))?;
    let defs = Defs { buildings, tiers, rules, partners, ventures };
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
        "byblos" => include_str!("../../../data/maps/byblos.txt"),
        "kition" => include_str!("../../../data/maps/kition.txt"),
        "carthage" => include_str!("../../../data/maps/carthage.txt"),
        "sidon" => include_str!("../../../data/maps/sidon.txt"),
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

/// Start a free city on a new map, among neighbours who act by themselves or not.
pub fn free(defs: &Defs, plan: mapgen::Plan, money: i32, lively: bool) -> Result<World, String> {
    free_on(defs, &mapgen::free(plan), plan.seed as u64, money, lively)
}
/// The same on a map of one's own, as text.
pub fn free_on(defs: &Defs, map: &str, seed: u64, money: i32, lively: bool) -> Result<World, String> {
    let mut s = scenarios()?.into_iter().find(|s| s.id == "sandbox").ok_or("no sandbox")?;
    (s.money, s.lively) = (money, lively);
    Ok(World::new(defs, s, TileMap::parse(map)?, seed))
}

/// The reference town of the test scripts, played up to a lively moment. It is
/// the backdrop of the main menu.
pub fn demo_town(defs: &Defs) -> World {
    let mut w = start(defs, "sarepta", 7).expect("sarepta is valid");
    for line in include_str!("../../../tests/scenarios/potters_town.jsonl").lines().filter(|l| l.starts_with('{')) {
        let v: serde_json::Value = serde_json::from_str(line).expect("the town script is JSON");
        if let Some(d) = v["run"].as_str() {
            let (n, unit) = d.split_at(d.len() - 1);
            let days = n.parse::<u64>().expect("a number") * if unit == "y" { DAYS_PER_YEAR } else { DAYS_PER_MONTH };
            (0..days * TICKS_PER_DAY).for_each(|_| w.step(defs));
        } else if let Ok(c) = serde_json::from_value::<Command>(v) {
            let _ = w.apply(defs, &c);
        }
        w.events.clear();
    }
    w
}

#[cfg(test)]
mod tests {
    use crate::mapgen::*;
    use sim::{Good, Site, ring};

    /// The committed maps are what the generator draws today.
    #[test]
    fn campaign_maps_are_up_to_date() {
        for f in std::fs::read_dir("../../data/maps").unwrap() {
            let f = f.unwrap().path();
            let id = f.file_stem().unwrap().to_str().unwrap();
            // Windows checkouts may change the line ends.
            let kept = std::fs::read_to_string(&f).unwrap().replace('\r', "");
            assert!(kept == campaign(id), "{id} differs: run `cargo run -p xtask -- maps`");
        }
    }

    fn every_plan(sizes: &[usize], seeds: std::ops::Range<u32>) -> Vec<Plan> {
        let lands = Land::ALL.into_iter();
        let sized = lands.flat_map(|land| sizes.iter().map(move |size| (land, *size)));
        sized.flat_map(|(land, size)| seeds.clone().map(move |seed| Plan { land, size, seed })).collect()
    }

    /// Every free map must offer what a city needs, on the ground settlers reach.
    #[test]
    fn free_maps_are_playable() {
        let defs = crate::defs().unwrap();
        let poor = |plan: &Plan| {
            let w = crate::free(&defs, *plan, 0, true).unwrap();
            let s = crate::survey::survey(&defs, &w);
            let whole = s.hearts.len() >= 40 && s.docks >= 6 && s.shoals > 0 && s.trees > 8;
            let good = whole && s.dug.iter().all(|d| d.1 > 0) && w.map.is_road(w.map.land_entry);
            (!good).then(|| format!("{plan:?}: {} town sites, {} docks, {:?}", s.hearts.len(), s.docks, s.dug))
        };
        let plans = every_plan(&[48, 64, 88, 120, 200], 0..8);
        let bad: Vec<String> = std::thread::scope(|t| {
            let work: Vec<_> = plans
                .chunks(plans.len().div_ceil(4))
                .map(|c| t.spawn(|| c.iter().filter_map(poor).collect::<Vec<_>>()))
                .collect();
            work.into_iter().flat_map(|w| w.join().unwrap()).collect()
        });
        assert!(bad.is_empty(), "{} poor maps:\n{}", bad.len(), bad.join("\n"));
    }
    /// Two numbers must not give the same place twice.
    #[test]
    fn free_maps_differ_in_outline_and_in_what_grows_there() {
        for land in Land::ALL {
            let maps: Vec<sim::TileMap> =
                (1..13).map(|seed| sim::TileMap::parse(&free(Plan { land, size: 80, seed })).unwrap()).collect();
            let mut alike = 0;
            for (i, a) in maps.iter().enumerate() {
                for b in &maps[..i] {
                    let same = (0..80 * 80).filter(|t| a.terrain[*t].is_water() == b.terrain[*t].is_water()).count();
                    alike += (same * 100 > 80 * 80 * 88) as i32;
                }
            }
            assert!(alike <= 3, "{land:?}: {alike} of 66 pairs have nearly the same shore");
            let woods = maps.iter().map(|m| m.tree.iter().filter(|t| **t).count());
            let (least, most) = (woods.clone().min().unwrap(), woods.max().unwrap());
            assert!(most > least * 3, "{land:?}: woods from {least} to {most} tiles");
        }
    }
    #[test]
    fn the_same_plan_gives_the_same_map() {
        let p = Plan { land: Land::Bay, size: 80, seed: 3 };
        assert_eq!(free(p), free(p));
        assert_ne!(free(p), free(Plan { seed: 4, ..p }));
    }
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
            // Whatever the mission lets the player dig, there is rock to dig it from.
            let (defs, id) = (crate::defs().unwrap(), s.id.clone());
            let w = crate::start(&defs, &id, 1).unwrap();
            let shore = m.flood(m.land_entry, false, |p| m.is_open(p));
            for d in defs.buildings.iter().filter(|d| d.site.in_rock() && w.may_build(&d.id)) {
                let ore = match d.site {
                    Site::Copper => Some(Good::Copper),
                    Site::Iron => Some(Good::IronOre),
                    Site::Silver => Some(Good::SilverOre),
                    _ => None,
                };
                if ore.is_some() && !m.ore.contains(&ore) {
                    continue;
                }
                let reached = |p| ring(p, d.size, 1).into_iter().any(|q| shore.dist(&m, q).is_some());
                let spots = (0..m.terrain.len()).map(|i| m.at(i)).filter(|p| w.can_place(d, *p).is_ok() && reached(*p));
                assert!(spots.count() > 0, "{id}: nowhere to put a {}", d.id);
            }
        }
    }
}
