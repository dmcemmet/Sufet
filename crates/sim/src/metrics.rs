//! Numbers that describe a city, by name: for goals, tests and tables.
use crate::*;

/// Columns of the monthly metrics file. All of them also work in assertions.
pub const METRICS: &[&str] = &[
    "day",
    "people",
    "workforce",
    "jobs",
    "jobless",
    "money",
    "taxes",
    "exports",
    "imports",
    "wages",
    "mood",
    "food",
    "pottery",
    "water",
    "houses",
    "tier1",
    "tier2",
    "tier3",
    "tier4",
    "tier5",
    "tier6",
    "tier7",
    "hungry",
    "burning",
    "walkers",
    "arrived",
    "left",
];

/// `oil` or `iron_ore`, as the data and the tests write them.
/// The good that a metric speaks of, as in `exported.iron_ore`.
pub fn good_called(name: &str) -> Option<Good> {
    let name = name.replace('_', "");
    Good::ALL.iter().copied().find(|g| format!("{g:?}").eq_ignore_ascii_case(&name))
}
/// How much of a metric makes one of what the player counts: a load of wares.
pub fn metric_unit(metric: &str) -> i64 {
    let good = metric.strip_prefix("exported.").or(metric.strip_prefix("stored.")).and_then(good_called);
    good.or((metric == "pottery").then_some(Good::Pottery)).map_or(1, Good::unit) as i64
}

impl World {
    /// A number describing the city, or the building at `at` for names with a dot.
    pub fn metric(&self, d: &Defs, name: &str, at: Option<Pos>) -> Option<i64> {
        let w = self;
        let c = &w.city;
        let houses = || w.buildings.iter().filter_map(|(_, b)| b.house.as_ref()).filter(|h| h.people > 0);
        if let Some(kind) = name.strip_prefix("count.") {
            let k = d.find(kind)? as u16;
            return Some(w.buildings.iter().filter(|(_, b)| b.def == k).count() as i64);
        }
        let good = good_called;
        if let Some(g) = name.strip_prefix("exported.") {
            return Some(c.exported[good(g)?.i()] as i64);
        }
        // Finished monuments of a kind, and what a god thinks of the city.
        if let Some(kind) = name.strip_prefix("done.") {
            let k = d.find(kind)? as u16;
            return Some(w.buildings.iter().filter(|(_, b)| b.def == k && w.finished(d, b)).count() as i64);
        }
        if let Some(god) = name.strip_prefix("devotion.") {
            let g = God::ALL.iter().find(|g| format!("{g:?}").eq_ignore_ascii_case(god))?;
            return Some(c.devotion[g.i()] as i64);
        }
        if let Some(g) = name.strip_prefix("stored.") {
            return Some(w.stored(d, good(g)?) as i64);
        }
        // Beasts slain, heroes who live here, and quests done.
        let count =
            |list: &[u8], i: Option<usize>| Some(list.iter().filter(|n| Some(**n as usize) == i).count() as i64);
        if let Some(b) = name.strip_prefix("beast.") {
            return count(&w.legends.slain, Some(d.lore.beast(b)?));
        }
        if let Some(h) = name.strip_prefix("hero.") {
            return Some(w.legends.champion(d.lore.hero(h)?).is_some() as i64);
        }
        if let Some(q) = name.strip_prefix("quest.") {
            return count(&w.legends.done, Some(w.legends.quests.iter().position(|x| x.id == q)?));
        }
        if name.contains('.') {
            let b = w.buildings.get(w.map.building_at(at?)?)?;
            let h = b.house.as_ref();
            return Some(match name {
                "house.tier" => h?.tier as i64 + 1,
                "house.people" => h?.people as i64,
                "house.mood" => h?.mood as i64,
                "building.workers" => b.workers as i64,
                "building.water" => b.water as i64,
                "building.stock" => b.stock.iter().sum::<i32>() as i64,
                _ => return None,
            });
        }
        Some(match name {
            "day" => w.day() as i64,
            "people" => c.people as i64,
            "workforce" => c.workforce as i64,
            "jobs" => c.jobs as i64,
            "jobless" => w.jobless_percent() as i64,
            // Borrowed silver is not one's own.
            "money" => (c.money - w.loan.owed) as i64,
            "taxes" => c.all_time.taxes as i64,
            "exports" => c.all_time.exports as i64,
            "imports" => c.all_time.imports as i64,
            // What was left of last year's silver.
            "balance" => c.last_year.net() as i64,
            "wages" => c.all_time.wages as i64,
            "mood" => c.mood as i64,
            "food" => Good::foods().map(|g| w.stored(d, g) as i64).sum(),
            "pottery" => w.stored(d, Good::Pottery) as i64,
            "water" => w.buildings.iter().map(|(_, b)| b.water as i64).sum(),
            "houses" => houses().count() as i64,
            "hungry" => houses().filter(|h| h.hungry).count() as i64,
            "burning" => w.buildings.iter().filter(|(_, b)| b.burning > 0).count() as i64,
            "walkers" => w.walkers.len() as i64,
            "arrived" => c.arrived as i64,
            "left" => c.left as i64,
            "galleys" => c.galleys as i64,
            "vassals" => {
                let bows = |(i, r): &(usize, &Relation)| w.knows(d, *i) && r.stance == Stance::Vassal && !r.revolt;
                c.relations.iter().enumerate().filter(bows).count() as i64
            }
            "friends" => {
                c.relations.iter().enumerate().filter(|(i, r)| w.knows(d, *i) && r.stance == Stance::Friend).count()
                    as i64
            }
            "soldiers" => w.soldiers() as i64,
            "raiders" => w.raiders() as i64,
            "raids_met" => c.raids_met as i64,
            "minted" => c.all_time.mint as i64,
            "slain" => c.slain as i64,
            "ships" => (c.ships + c.routes.iter().map(|r| r.ships).sum::<i32>()) as i64,
            "routes" => c.routes.iter().filter(|r| r.open).count() as i64,
            "noble" => houses().filter(|h| d.tiers[h.tier as usize].elite).count() as i64,
            "favour" => c.favour as i64,
            "renown" => c.renown as i64,
            "colonies" => c.colonies.len() as i64,
            "voyages" => c.explored.len() as i64,
            "games_won" => c.games_won as i64,
            "beasts" => w.legends.slain.len() as i64,
            "heroes" => w.legends.champions.len() as i64,
            "quests" => w.legends.done.len() as i64,
            "score" => w.total_score(d) as i64,
            "roads" => w.map.road.iter().filter(|r| **r).count() as i64,
            "won" => c.won as i64,
            // `atleast5` counts houses of tier 5 and better.
            t if t.starts_with("atleast") => {
                let t: u8 = t["atleast".len()..].parse().ok()?;
                houses().filter(|h| h.tier + 1 >= t).count() as i64
            }
            t => {
                let t: u8 = t.strip_prefix("tier")?.parse().ok()?;
                houses().filter(|h| h.tier + 1 == t).count() as i64
            }
        })
    }
}
