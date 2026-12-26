//! The rules, scenarios and maps, built into the program and checked on load.
// words: none
use sim::{Command, DAYS_PER_MONTH, DAYS_PER_YEAR, Defs, Scenario, TICKS_PER_DAY, TileMap, World};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub mod atelier;
pub mod campaigns;
pub mod codex;
pub mod land;
pub mod mapgen;
pub mod places;
pub mod survey;

/// A game made with this engine: its rules, its missions and their maps. The
/// one built in is ours; another can be read from a folder (see docs/ENGINE.md).
#[derive(Clone)]
pub struct Pack {
    pub defs: Defs,
    pub scenarios: Vec<Scenario>,
    pub voyages: campaigns::Campaigns,
    pub codex: codex::Codex,
    maps: BTreeMap<String, String>,
    /// What stands when a mission begins, for those that do not begin on empty land.
    towns: BTreeMap<String, String>,
}
macro_rules! file {
    ($name:literal) => {
        include_str!(concat!("../../../data/", $name))
    };
}
const FILES: [(&str, &str); 11] = [
    ("buildings.ron", file!("buildings.ron")),
    ("houses.ron", file!("houses.ron")),
    ("rules.ron", file!("rules.ron")),
    ("partners.ron", file!("partners.ron")),
    ("ventures.ron", file!("ventures.ron")),
    ("heroes.ron", file!("heroes.ron")),
    ("voices.ron", file!("voices.ron")),
    ("scenarios.ron", file!("scenarios.ron")),
    ("tales.ron", file!("tales.ron")),
    ("campaigns.ron", file!("campaigns.ron")),
    ("codex.ron", file!("codex.ron")),
];
const MAPS: [(&str, &str); 41] = [
    ("ugarit", file!("maps/ugarit.txt")),
    ("kinneret", file!("maps/kinneret.txt")),
    ("joppa", file!("maps/joppa.txt")),
    ("olbia", file!("maps/olbia.txt")),
    ("bouthoe", file!("maps/bouthoe.txt")),
    ("shiqmona", file!("maps/shiqmona.txt")),
    ("kommos", file!("maps/kommos.txt")),
    ("myriandos", file!("maps/myriandos.txt")),
    ("memphis", file!("maps/memphis.txt")),
    ("delos", file!("maps/delos.txt")),
    ("sarepta", file!("maps/sarepta.txt")),
    ("tyre", file!("maps/tyre.txt")),
    ("gadir", file!("maps/gadir.txt")),
    ("tyre_siege", file!("maps/tyre_siege.txt")),
    ("carthage_war", file!("maps/carthage_war.txt")),
    ("arwad", file!("maps/arwad.txt")),
    ("byblos", file!("maps/byblos.txt")),
    ("kition", file!("maps/kition.txt")),
    ("carthage", file!("maps/carthage.txt")),
    ("sidon", file!("maps/sidon.txt")),
    ("rhodes", file!("maps/rhodes.txt")),
    ("thera", file!("maps/thera.txt")),
    ("thasos", file!("maps/thasos.txt")),
    ("thebes", file!("maps/thebes.txt")),
    ("old_tyre", file!("maps/old_tyre.txt")),
    ("paphos", file!("maps/paphos.txt")),
    ("utica", file!("maps/utica.txt")),
    ("byrsa", file!("maps/byrsa.txt")),
    ("sulky", file!("maps/sulky.txt")),
    ("motya", file!("maps/motya.txt")),
    ("ybusim", file!("maps/ybusim.txt")),
    ("lixus", file!("maps/lixus.txt")),
    ("akko", file!("maps/akko.txt")),
    ("dor", file!("maps/dor.txt")),
    ("tripolis", file!("maps/tripolis.txt")),
    ("tyre_alexander", file!("maps/tyre_alexander.txt")),
    ("lilybaeum", file!("maps/lilybaeum.txt")),
    ("new_carthage", file!("maps/new_carthage.txt")),
    ("carthage_sufet", file!("maps/carthage_sufet.txt")),
    ("carthage_last", file!("maps/carthage_last.txt")),
    ("sandbox", file!("maps/sandbox.txt")),
];
const TOWNS: [(&str, &str); 13] = [
    ("delos", file!("towns/delos.txt")),
    ("tyre", file!("towns/tyre.txt")),
    ("tyre_siege", file!("towns/tyre_siege.txt")),
    ("sidon", file!("towns/sidon.txt")),
    ("carthage_war", file!("towns/carthage_war.txt")),
    ("utica", file!("towns/utica.txt")),
    ("akko", file!("towns/akko.txt")),
    ("dor", file!("towns/dor.txt")),
    ("tripolis", file!("towns/tripolis.txt")),
    ("tyre_alexander", file!("towns/tyre_alexander.txt")),
    ("lilybaeum", file!("towns/lilybaeum.txt")),
    ("carthage_sufet", file!("towns/carthage_sufet.txt")),
    ("carthage_last", file!("towns/carthage_last.txt")),
];

/// What `tales.ron` says about a mission.
#[derive(serde::Deserialize)]
struct Tale {
    /// Who lends silver there.
    #[serde(default)]
    lender: String,
    stages: Vec<sim::Chapter>,
}

/// Goals that nobody can reach in a scenario at peace.
const WARLIKE: [&str; 5] = ["raids_met", "vassals", "slain", "soldiers", "galleys"];

impl Pack {
    /// Read once, and kept.
    fn kept() -> Result<&'static Pack, String> {
        static OURS: OnceLock<Result<Pack, String>> = OnceLock::new();
        OURS.get_or_init(Pack::ours).as_ref().map_err(String::clone)
    }
    pub fn ours() -> Result<Pack, String> {
        let text = |name: &str| Ok(FILES.iter().find(|f| f.0 == name).expect("it is listed").1.to_string());
        let owned = |list: &[(&str, &str)]| list.iter().map(|(id, m)| (id.to_string(), m.to_string())).collect();
        Pack::parse(&text, owned(&MAPS), owned(&TOWNS))
    }
    /// Read a folder with the same files as ours, and a folder `maps` in it.
    pub fn read(dir: &Path) -> Result<Pack, String> {
        let text = |p: &Path| {
            // Not every game has campaigns or a codex.
            if p.ends_with("campaigns.ron") && !p.exists() {
                return Ok("(charts: [], campaigns: [])".into());
            }
            if p.ends_with("heroes.ron") && !p.exists() {
                return Ok("(heroes: [], beasts: [])".into());
            }
            if p.ends_with("tales.ron") && !p.exists() {
                return Ok("{}".into());
            }
            if p.ends_with("codex.ron") && !p.exists() {
                return Ok("[]".into());
            }
            std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))
        };
        let all = |folder: PathBuf| {
            let mut found = BTreeMap::new();
            for f in std::fs::read_dir(&folder).map_err(|e| format!("{}: {e}", folder.display()))? {
                let p = f.map_err(|e| e.to_string())?.path();
                if let Some(id) = p.file_stem().and_then(|s| s.to_str()) {
                    found.insert(id.to_string(), text(&p)?);
                }
            }
            Ok::<_, String>(found)
        };
        // Not every game has towns that stand from the start.
        let towns = if dir.join("towns").is_dir() { all(dir.join("towns"))? } else { BTreeMap::new() };
        Pack::parse(&|name| text(&dir.join(name)), all(dir.join("maps"))?, towns)
    }
    /// Any mistake in the files is reported here, and not in the middle of a game.
    fn parse(
        text: &dyn Fn(&str) -> Result<String, String>,
        maps: BTreeMap<String, String>,
        towns: BTreeMap<String, String>,
    ) -> Result<Pack, String> {
        fn part<T: serde::de::DeserializeOwned>(
            text: &dyn Fn(&str) -> Result<String, String>,
            name: &str,
        ) -> Result<T, String> {
            ron::from_str(&text(name)?).map_err(|e| format!("{name}: {e}"))
        }
        let defs = Defs {
            buildings: part(text, "buildings.ron")?,
            tiers: part(text, "houses.ron")?,
            rules: part(text, "rules.ron")?,
            partners: part(text, "partners.ron")?,
            ventures: part(text, "ventures.ron")?,
            lore: part(text, "heroes.ron")?,
            voices: part(text, "voices.ron")?,
        };
        let mut scenarios: Vec<Scenario> = part(text, "scenarios.ron")?;
        let mut tales: BTreeMap<String, Tale> = part(text, "tales.ron")?;
        for s in &mut scenarios {
            if let Some(t) = tales.remove(&s.id) {
                (s.lender, s.stages) = (t.lender, t.stages);
            }
        }
        if let Some(id) = tales.keys().next() {
            return Err(format!("tales.ron: no scenario called '{id}'"));
        }
        let pack = Pack {
            defs,
            scenarios,
            voyages: part(text, "campaigns.ron")?,
            codex: part(text, "codex.ron")?,
            maps,
            towns,
        };
        let mut problems = pack.defs.problems();
        for s in &pack.scenarios {
            problems.extend(pack.map(&s.id).err());
            for b in s.buildings.iter().filter(|b| pack.defs.find(b).is_none()) {
                problems.push(format!("{} allows '{b}', which is no building", s.id));
            }
            for p in s.partners.iter().filter(|p| !pack.defs.partners.iter().any(|q| q.id == **p)) {
                problems.push(format!("{} knows '{p}', who is nobody", s.id));
            }
            for m in &s.markets {
                let deals = |p: &&sim::Partner| {
                    let known = s.partners.is_empty() || s.partners.contains(&p.id);
                    known && p.buys.iter().chain(&p.sells).any(|o| o.good == m.good)
                };
                let here: Vec<&str> = pack.defs.partners.iter().filter(deals).map(|p| p.id.as_str()).collect();
                if here.is_empty() || !m.partners.iter().all(|p| here.contains(&p.as_str())) {
                    problems.push(format!("{}: nobody there deals in {:?}: {}", s.id, m.good, m.text));
                }
            }
            for h in s.heroes.iter().chain(s.quests.iter().map(|q| &q.hero)) {
                if pack.defs.lore.hero(h).is_none() || !s.heroes.contains(h) {
                    problems.push(format!("{}: '{h}' is no hero who can be called there", s.id));
                }
            }
            for o in &s.omens {
                let slayer = pack.defs.lore.beast(&o.beast).and_then(|b| pack.defs.lore.slayer(b));
                if slayer.is_none_or(|h| !s.heroes.contains(&pack.defs.lore.heroes[h].id)) {
                    problems.push(format!("{}: nobody there can slay '{}'", s.id, o.beast));
                }
            }
            problems.extend(pack.start(&s.id, 1).iter().flat_map(|w| w.tale_problems(&pack.defs)));
            if s.peace && (!s.raids.is_empty() || s.goals.iter().any(|g| WARLIKE.contains(&g.metric.as_str()))) {
                problems.push(format!("{} is at peace, and has raids or asks for war", s.id));
            }
        }
        problems.extend(pack.voyages.problems(|id| pack.scenarios.iter().any(|s| s.id == id)));
        let scenario = |id: &str| pack.scenarios.iter().any(|s| s.id == id);
        problems.extend(pack.codex.problems(scenario, |b| pack.defs.find(b).is_some()));
        problems.extend(pack.towns.keys().filter_map(|id| pack.start(id, 1).err()));
        if problems.is_empty() { Ok(pack) } else { Err(problems.join("\n")) }
    }
    pub fn map(&self, id: &str) -> Result<TileMap, String> {
        TileMap::parse(self.maps.get(id).ok_or(format!("no map called '{id}'"))?).map_err(|e| format!("{id}: {e}"))
    }
    fn scenario(&self, id: &str) -> Result<Scenario, String> {
        self.scenarios.iter().find(|s| s.id == id).cloned().ok_or(format!("no scenario called '{id}'"))
    }
    /// Start a scenario from its id.
    pub fn start(&self, id: &str, seed: u64) -> Result<World, String> {
        let mut w = self.bare(id, seed)?;
        if let Some(town) = self.towns.get(id) {
            w.settle(&self.defs, town).map_err(|e| format!("towns/{id}: {e}"))?;
        }
        Ok(w)
    }
    /// The same on empty land, whatever stands there otherwise.
    pub fn bare(&self, id: &str, seed: u64) -> Result<World, String> {
        Ok(World::new(&self.defs, self.scenario(id)?, self.map(id)?, seed))
    }
    /// The land of one map with the rules of another scenario.
    pub fn bare_on(&self, id: &str, map: TileMap) -> Result<World, String> {
        Ok(World::new(&self.defs, self.scenario(id)?, map, 1))
    }
    /// Start a free city on a new map, among neighbours who act by themselves or not.
    pub fn free(&self, plan: mapgen::Plan, money: i32, lively: bool) -> Result<World, String> {
        self.free_on(&mapgen::free(plan), plan.seed as u64, money, lively)
    }
    /// The same on a map of one's own, as text.
    pub fn free_on(&self, map: &str, seed: u64, money: i32, lively: bool) -> Result<World, String> {
        let mut s = self.scenario("sandbox")?;
        (s.money, s.lively) = (money, lively);
        let map = TileMap::parse(map)?;
        atelier::fits(&map)?;
        atelier::has_ways_in(&map)?;
        Ok(World::new(&self.defs, s, map, seed))
    }
}

/// Our own game. Read once, and kept.
pub fn ours() -> Result<&'static Pack, String> {
    Pack::kept()
}
/// Read our own rules.
pub fn defs() -> Result<Defs, String> {
    Pack::kept().map(|p| p.defs.clone())
}
pub fn scenarios() -> Result<Vec<Scenario>, String> {
    Pack::kept().map(|p| p.scenarios.clone())
}
pub fn map(id: &str) -> Result<TileMap, String> {
    Pack::kept()?.map(id)
}
/// Start one of our scenarios from its id.
pub fn start(id: &str, seed: u64) -> Result<World, String> {
    Pack::kept()?.start(id, seed)
}
/// The reference town of the test scripts, played up to a lively moment. It is
/// the backdrop of the main menu.
pub fn demo_town(defs: &Defs) -> World {
    let mut w = start("sarepta", 7).expect("sarepta is valid");
    for line in include_str!("../../../tests/scenarios/potters_town.jsonl").lines().filter(|l| l.starts_with('{')) {
        let v: serde_json::Value = serde_json::from_str(line).expect("the town script is JSON");
        if let Some(d) = v["run"].as_str() {
            let (n, unit) = d.split_at(d.len() - 1);
            let days = n.parse::<u64>().expect("a number") * if unit == "y" { DAYS_PER_YEAR } else { DAYS_PER_MONTH };
            (0..days * TICKS_PER_DAY).for_each(|_| w.step(defs));
        } else if v.get("open").is_some() {
            w.open_all();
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

    /// Nothing that can be played or built is without its page of history.
    #[test]
    fn the_codex_speaks_of_everything() {
        let pack = crate::Pack::ours().unwrap();
        for s in pack.voyages.campaigns.iter().flat_map(|c| &c.sites) {
            assert!(pack.codex.leaf(&s.id).is_some(), "nothing on {}", s.id);
        }
        for b in &pack.defs.buildings {
            assert!(pack.codex.on(&b.id).is_some(), "nothing on {}", b.id);
        }
        assert_eq!(pack.codex.on("temple_eshmun").unwrap().id, "eshmun", "a god before the general leaf");
        let mut wrong = pack.codex.clone();
        wrong.0[3].about.push("pyramid".into());
        wrong.0[6].id = "atlantis".into();
        wrong.0[7].known.clear();
        assert_eq!(wrong.problems(|id| id != "atlantis", |b| b != "pyramid").len(), 3);
    }

    /// The committed maps are what the generator draws today.
    #[test]
    fn campaign_maps_are_up_to_date() {
        for p in &crate::places::places() {
            // Windows checkouts may change the line ends.
            let kept = std::fs::read_to_string(format!("../../data/maps/{}.txt", p.id)).unwrap().replace('\r', "");
            assert!(kept == crate::land::chart(p), "{} differs: run `cargo run -p xtask -- maps`", p.id);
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
            let w = crate::ours().unwrap().free(*plan, 0, true).unwrap();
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
    /// A town that cannot build an army must not meet one, nor corsairs.
    #[test]
    fn missions_without_a_barracks_are_at_peace() {
        for s in super::scenarios().unwrap().iter().filter(|s| !s.buildings.is_empty() && !s.peace) {
            assert!(s.buildings.iter().any(|b| b == "barracks"), "{}", s.id);
        }
    }
    /// Every mission grows several foods on its land, and with what is sold there
    /// a house can go up to the last floor.
    #[test]
    fn every_mission_feeds_its_houses_well() {
        let defs = crate::defs().unwrap();
        let best = |elite| defs.tiers.iter().filter(|t| t.elite == elite).map(|t| t.foods).max().unwrap();
        let foods = || Good::ALL.iter().copied().filter(|g| g.is_food());
        let mut bad = vec![];
        for s in super::scenarios().unwrap() {
            let mut w = crate::ours().unwrap().bare(&s.id, 1).unwrap();
            // The herds are looked for on the first day.
            w.step(&defs);
            let shore = w.map.flood(w.map.land_entry, false, |p| w.map.is_open(p));
            let spots = |d: &sim::BuildingDef| {
                let reached = |p| ring(p, d.size, 1).into_iter().any(|q| shore.dist(&w.map, q).is_some());
                let all = (0..w.map.terrain.len()).map(|i| w.map.at(i));
                let hunt = matches!(d.kind, sim::Kind::Producer { hunt: true, .. });
                all.filter(|p| w.can_place(d, *p).is_ok() && reached(*p) && (!hunt || w.has_game(*p))).count()
            };
            let mut grown = 0;
            for d in &defs.buildings {
                let sim::Kind::Producer { output: (g, _), .. } = d.kind else { continue };
                if g.is_food() && w.allows(&d.id) {
                    let n = spots(d);
                    grown += (n > 0) as usize;
                    // Room for some of them, not for a single one in a corner.
                    if n < 12 {
                        bad.push(format!("{}: {n} places for a {}", s.id, d.id));
                    }
                }
            }
            let all = foods().filter(|g| w.can_have(&defs, *g)).count();
            if grown < 3 || all < best(false).max(if w.allows("great_house") { best(true) } else { 0 }) {
                bad.push(format!("{}: {grown} foods grown, {all} with trade", s.id));
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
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
            assert!(m.has_clay, "{}: no clay", s.id);
            // Whatever the mission lets the player dig, there is rock to dig it from.
            let (defs, id) = (crate::defs().unwrap(), s.id.clone());
            let w = crate::start(&id, 1).unwrap();
            let shore = m.flood(m.land_entry, false, |p| m.is_open(p));
            for d in defs.buildings.iter().filter(|d| (d.site.in_rock() || d.site == Site::Clay) && w.allows(&d.id)) {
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
