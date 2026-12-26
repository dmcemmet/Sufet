//! A whole game, read from its files and checked.
// words: none
use crate::{atelier, campaigns, codex, files, mapgen};
use sim::{Defs, Scenario, TileMap, World};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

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
/// What `tales.ron` says about a mission.
#[derive(serde::Deserialize)]
struct Tale {
    /// Who lends silver there.
    #[serde(default)]
    lender: String,
    stages: Vec<sim::Chapter>,
}

/// How the rules are read: a text by its name.
type Reader<'a> = &'a dyn Fn(&str) -> Result<String, String>;

/// What a game may do without, and what is read then.
const SPARE: [(&str, &str); 5] = [
    ("campaigns", "(charts: [], campaigns: [])"),
    ("heroes", "(heroes: [], beasts: [])"),
    ("tales", "{}"),
    ("codex", "[]"),
    ("guide", "[]"),
];

/// Goals that nobody can reach in a scenario at peace.
const WARLIKE: [&str; 5] = ["raids_met", "vassals", "slain", "soldiers", "galleys"];

impl Pack {
    /// Read once, and kept.
    pub(crate) fn kept() -> Result<&'static Pack, String> {
        static OURS: OnceLock<Result<Pack, String>> = OnceLock::new();
        OURS.get_or_init(Pack::ours).as_ref().map_err(String::clone)
    }
    pub fn ours() -> Result<Pack, String> {
        let text = |name: &str| Ok(files::RULES.iter().find(|f| f.0 == name).expect("it is listed").1.to_string());
        let owned = |list: &[(&str, &str)]| list.iter().map(|(id, m)| (id.to_string(), m.to_string())).collect();
        Pack::parse(&text, owned(files::MAPS), owned(files::TOWNS))
    }
    /// Read a folder with the same files as ours, and a folder `maps` in it.
    pub fn read(dir: &Path) -> Result<Pack, String> {
        let text = |p: &Path| {
            let spare = SPARE.iter().find(|(name, _)| p.file_stem().is_some_and(|s| s == *name));
            if let Some((_, empty)) = spare.filter(|_| !p.exists()) {
                return Ok(empty.to_string());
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
        Pack::parse(&|name| text(&dir.join(format!("{name}.ron"))), all(dir.join("maps"))?, towns)
    }
    /// Any mistake in the files is reported here, and not in the middle of a game.
    fn parse(text: Reader, maps: BTreeMap<String, String>, towns: BTreeMap<String, String>) -> Result<Pack, String> {
        fn part<T: serde::de::DeserializeOwned>(text: Reader, name: &str) -> Result<T, String> {
            ron::from_str(&text(name)?).map_err(|e| format!("{name}.ron: {e}"))
        }
        let defs = Defs {
            buildings: part(text, "buildings")?,
            tiers: part(text, "houses")?,
            rules: part(text, "rules")?,
            partners: part(text, "partners")?,
            ventures: part(text, "ventures")?,
            lore: part(text, "heroes")?,
            voices: part(text, "voices")?,
        };
        let mut scenarios: Vec<Scenario> = part(text, "scenarios")?;
        let mut tales: BTreeMap<String, Tale> = part(text, "tales")?;
        for s in &mut scenarios {
            if let Some(t) = tales.remove(&s.id) {
                (s.lender, s.stages) = (t.lender, t.stages);
            }
        }
        if let Some(id) = tales.keys().next() {
            return Err(format!("tales.ron: no scenario called '{id}'"));
        }
        // How it works, and then the history.
        let mut codex: codex::Codex = part(text, "guide")?;
        codex.0.extend(part::<codex::Codex>(text, "codex")?.0);
        let pack = Pack { defs, scenarios, voyages: part(text, "campaigns")?, codex, maps, towns };
        let problems = pack.problems();
        if problems.is_empty() { Ok(pack) } else { Err(problems.join("\n")) }
    }
    fn problems(&self) -> Vec<String> {
        let mut problems = self.defs.problems();
        for s in &self.scenarios {
            problems.extend(self.wrong_in(s));
        }
        problems.extend(self.voyages.problems(|id| self.scenarios.iter().any(|s| s.id == id)));
        let scenario = |id: &str| self.scenarios.iter().any(|s| s.id == id);
        problems.extend(self.codex.problems(scenario, |b| self.defs.find(b).is_some()));
        problems.extend(self.towns.keys().filter_map(|id| self.start(id, 1).err()));
        problems
    }
    /// The mistakes in one scenario.
    fn wrong_in(&self, s: &Scenario) -> Vec<String> {
        let mut problems = vec![];
        problems.extend(self.map(&s.id).err());
        for b in s.buildings.iter().filter(|b| self.defs.find(b).is_none()) {
            problems.push(format!("{} allows '{b}', which is no building", s.id));
        }
        for p in s.partners.iter().filter(|p| !self.defs.partners.iter().any(|q| q.id == **p)) {
            problems.push(format!("{} knows '{p}', who is nobody", s.id));
        }
        for m in &s.markets {
            let deals = |p: &&sim::Partner| {
                let known = s.partners.is_empty() || s.partners.contains(&p.id);
                known && p.buys.iter().chain(&p.sells).any(|o| o.good == m.good)
            };
            let here: Vec<&str> = self.defs.partners.iter().filter(deals).map(|p| p.id.as_str()).collect();
            if here.is_empty() || !m.partners.iter().all(|p| here.contains(&p.as_str())) {
                problems.push(format!("{}: nobody there deals in {:?}: {}", s.id, m.good, m.text));
            }
        }
        for h in s.heroes.iter().chain(s.quests.iter().map(|q| &q.hero)) {
            if self.defs.lore.hero(h).is_none() || !s.heroes.contains(h) {
                problems.push(format!("{}: '{h}' is no hero who can be called there", s.id));
            }
        }
        for o in &s.omens {
            let slayer = self.defs.lore.beast(&o.beast).and_then(|b| self.defs.lore.slayer(b));
            if slayer.is_none_or(|h| !s.heroes.contains(&self.defs.lore.heroes[h].id)) {
                problems.push(format!("{}: nobody there can slay '{}'", s.id, o.beast));
            }
        }
        problems.extend(self.start(&s.id, 1).iter().flat_map(|w| w.tale_problems(&self.defs)));
        if s.peace && (!s.raids.is_empty() || s.goals.iter().any(|g| WARLIKE.contains(&g.metric.as_str()))) {
            problems.push(format!("{} is at peace, and has raids or asks for war", s.id));
        }
        problems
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
