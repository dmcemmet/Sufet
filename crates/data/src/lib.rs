//! The rules, scenarios and maps, built into the program and checked on load.
// words: none
use sim::{Command, DAYS_PER_MONTH, DAYS_PER_YEAR, Defs, Scenario, TICKS_PER_DAY, TileMap, World};

pub mod atelier;
pub mod campaigns;
pub mod codex;
mod files;
pub mod land;
pub mod mapgen;
mod pack;
pub mod places;
#[cfg(test)]
mod standing;
pub mod survey;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod thrift;

pub use pack::Pack;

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
