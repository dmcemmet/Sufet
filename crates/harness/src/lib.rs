//! Drives the whole game from scripts, with no window. See docs/HARNESS.md.
use serde_json::{Value, json};
use sim::*;
use std::io::Write;

pub mod textmap;

pub struct Session {
    pub defs: Defs,
    pub world: World,
    pub seed: u64,
    pub trace: Option<Box<dyn Write>>,
    pub metrics: Option<Box<dyn Write>>,
    pub hashes: Vec<(u64, u64)>,
    pub commands: Vec<(u64, Command)>,
    /// Check invariants every day. On by default; turn off to measure speed.
    pub check: bool,
    pub last_events: Vec<Event>,
}

/// A script line that failed: 1 for a false assertion, 2 for bad input, 3 for a
/// broken invariant.
#[derive(Debug)]
pub struct Failure {
    pub code: i32,
    pub message: String,
}
fn bad(message: impl Into<String>) -> Failure {
    Failure { code: 2, message: message.into() }
}

impl Session {
    pub fn new(scenario: &str, seed: u64) -> Result<Session, String> {
        let defs = data::defs()?;
        let world = data::start(&defs, scenario, seed)?;
        Ok(Session {
            defs,
            world,
            seed,
            trace: None,
            metrics: None,
            hashes: vec![],
            commands: vec![],
            check: true,
            last_events: vec![],
        })
    }

    pub fn run(&mut self, ticks: u64) -> Result<(), Failure> {
        for _ in 0..ticks {
            self.world.step(&self.defs);
            self.drain();
            if self.check && self.world.tick.is_multiple_of(TICKS_PER_DAY) {
                let broken = self.world.broken_invariants(&self.defs);
                if !broken.is_empty() {
                    return Err(Failure {
                        code: 3,
                        message: format!("tick {}: {}", self.world.tick, broken.join("; ")),
                    });
                }
            }
        }
        Ok(())
    }

    fn drain(&mut self) {
        for e in std::mem::take(&mut self.world.events) {
            if let Some(t) = &mut self.trace {
                let _ = writeln!(t, "{}", serde_json::to_string(&e).unwrap());
            }
            if e.kind == EventKind::NewMonth {
                self.hashes.push((self.world.tick, self.world.hash()));
                if let Some(m) = &mut self.metrics {
                    if self.hashes.len() == 1 {
                        let _ = writeln!(m, "{}", METRICS.join(","));
                    }
                    let row: Vec<String> =
                        METRICS.iter().map(|n| metric(&self.defs, &self.world, n, None).unwrap().to_string()).collect();
                    let _ = writeln!(m, "{}", row.join(","));
                }
            }
            self.last_events.push(e);
        }
        if self.last_events.len() > 1000 {
            self.last_events.drain(..500);
        }
    }

    pub fn command(&mut self, c: Command) -> Result<(), Rejected> {
        self.world.apply(&self.defs, &c)?;
        self.commands.push((self.world.tick, c));
        self.drain();
        Ok(())
    }

    /// Run one line of a script and describe the result.
    pub fn line(&mut self, text: &str) -> Result<Value, Failure> {
        let v: Value = serde_json::from_str(text).map_err(|e| bad(format!("not JSON: {e}")))?;
        let at = v.get("at").and_then(|a| serde_json::from_value::<Pos>(a.clone()).ok());
        let tick = |s: &Self, mut o: Value| {
            o["ok"] = json!(true);
            o["tick"] = json!(s.world.tick);
            o
        };
        if v.get("do").is_some() {
            let c: Command = serde_json::from_value(v).map_err(|e| bad(format!("bad command: {e}")))?;
            return match self.command(c) {
                Ok(()) => Ok(tick(self, json!({"money": self.world.city.money}))),
                Err(r) => Ok(json!({"ok": false, "tick": self.world.tick, "error": r, "text": r.label()})),
            };
        }
        if let Some(d) = v.get("run").and_then(Value::as_str) {
            self.run(duration(d).ok_or_else(|| bad(format!("bad duration '{d}'")))?)?;
            return Ok(tick(self, json!({"people": self.world.city.people, "money": self.world.city.money})));
        }
        if let Some(a) = v.get("assert").and_then(Value::as_str) {
            let (holds, have) = self.holds(a, at)?;
            return if holds {
                Ok(tick(self, json!({"assert": a, "value": have})))
            } else {
                Err(Failure { code: 1, message: format!("tick {}: '{a}' is false, value is {have}", self.world.tick) })
            };
        }
        if v.get("explain").is_some() {
            let id = at.and_then(|p| self.world.map.building_at(p)).ok_or_else(|| bad("nothing at that tile"))?;
            let r = self.world.explain(&self.defs, id);
            let words: Vec<String> = r.iter().map(Reason::text).collect();
            return Ok(tick(self, json!({"reasons": r, "text": words})));
        }
        if let Some(m) = v.get("map").and_then(Value::as_str) {
            let from = v.get("from").and_then(|a| serde_json::from_value(a.clone()).ok()).unwrap_or(pos(0, 0));
            let to = v.get("to").and_then(|a| serde_json::from_value(a.clone()).ok());
            let to = to.unwrap_or(pos(self.world.map.w - 1, self.world.map.h - 1));
            let rows = textmap::draw(&self.defs, &self.world, m, from, to).ok_or_else(|| bad("unknown map kind"))?;
            return Ok(tick(self, json!({"map": rows})));
        }
        if let Some(q) = v.get("query").and_then(Value::as_str) {
            return Ok(tick(self, self.query(q, at)?));
        }
        if v.get("help").is_some() {
            return Ok(tick(
                self,
                json!({
                "lines": ["do", "run", "assert", "explain", "map", "query", "help"],
                "metrics": METRICS, "queries": ["city", "building", "walkers", "houses", "problems", "patrols", "events"],
                "buildings": self.defs.buildings.iter().map(|b| b.id.clone()).collect::<Vec<_>>()}),
            ));
        }
        Err(bad("unknown line; try {\"help\":true}"))
    }

    fn holds(&self, text: &str, at: Option<Pos>) -> Result<(bool, i64), Failure> {
        let mut w = text.split_whitespace();
        let (Some(name), Some(op), Some(n)) = (w.next(), w.next(), w.next().and_then(|n| n.parse::<i64>().ok())) else {
            return Err(bad("an assertion looks like 'people >= 300'"));
        };
        let have = metric(&self.defs, &self.world, name, at).ok_or_else(|| bad(format!("unknown metric '{name}'")))?;
        let ok = match op {
            ">=" => have >= n,
            "<=" => have <= n,
            ">" => have > n,
            "<" => have < n,
            "==" => have == n,
            "!=" => have != n,
            _ => return Err(bad(format!("unknown comparison '{op}'"))),
        };
        Ok((ok, have))
    }

    fn query(&self, q: &str, at: Option<Pos>) -> Result<Value, Failure> {
        let (w, d) = (&self.world, &self.defs);
        Ok(match q {
            "city" => json!({"date": w.date(), "city": w.city, "goals": w.progress()}),
            "building" => {
                let id = at.and_then(|p| w.map.building_at(p)).ok_or_else(|| bad("nothing at that tile"))?;
                let b = w.buildings.get(id).unwrap();
                json!({"kind": d.b(b.def).id, "building": b, "door": b.door, "linked": b.linked,
                       "desirability": w.house_desire(b)})
            }
            "patrols" => {
                let id = at.and_then(|p| w.map.building_at(p)).ok_or_else(|| bad("nothing at that tile"))?;
                json!({"patrols": w.preview_patrols(d, id, 4)})
            }
            "walkers" => Value::Array(
                w.walkers
                    .iter()
                    .map(|(_, x)| json!({"kind": x.kind, "tile": x.tile, "job": x.job, "cargo": x.cargo, "says": w.walker_line(d, x)}))
                    .collect(),
            )
            .into_wrapped("walkers"),
            "houses" => Value::Array(
                w.buildings
                    .iter()
                    .filter_map(|(_, b)| {
                        let h = b.house.as_ref()?;
                        Some(json!({"at": b.at, "tier": h.tier + 1, "people": h.people, "mood": h.mood, "desirability": w.house_desire(b)}))
                    })
                    .collect(),
            )
            .into_wrapped("houses"),
            "problems" => Value::Array(
                w.buildings
                    .iter()
                    .filter_map(|(id, b)| {
                        let r: Vec<String> =
                            w.explain(d, id).iter().filter(|r| r.is_problem()).map(Reason::text).collect();
                        (!r.is_empty()).then(|| json!({"kind": d.b(b.def).id, "at": b.at, "text": r}))
                    })
                    .collect(),
            )
            .into_wrapped("problems"),
            "events" => json!({"events": self.last_events.iter().rev().take(30).collect::<Vec<_>>()}),
            _ => return Err(bad(format!("unknown query '{q}'"))),
        })
    }
}

trait Wrap {
    fn into_wrapped(self, name: &str) -> Value;
}
impl Wrap for Value {
    fn into_wrapped(self, name: &str) -> Value {
        json!({ name: self })
    }
}

/// `40t`, `3d`, `2m`, `1y`, or several together: `1y6m`.
pub fn duration(s: &str) -> Option<u64> {
    let (mut total, mut n) = (0, String::new());
    for c in s.chars() {
        if c.is_ascii_digit() {
            n.push(c);
            continue;
        }
        let k: u64 = n.parse().ok()?;
        n.clear();
        total += k * match c {
            't' => 1,
            'd' => TICKS_PER_DAY,
            'm' => TICKS_PER_DAY * DAYS_PER_MONTH,
            'y' => TICKS_PER_YEAR,
            _ => return None,
        };
    }
    n.is_empty().then_some(total)
}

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

/// A number describing the city, or the building at `at` for names with a dot.
pub fn metric(d: &Defs, w: &World, name: &str, at: Option<Pos>) -> Option<i64> {
    let c = &w.city;
    let houses = || w.buildings.iter().filter_map(|(_, b)| b.house.as_ref()).filter(|h| h.people > 0);
    if let Some(kind) = name.strip_prefix("count.") {
        let k = d.find(kind)? as u16;
        return Some(w.buildings.iter().filter(|(_, b)| b.def == k).count() as i64);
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
        "money" => c.money as i64,
        "taxes" => c.all_time.taxes as i64,
        "exports" => c.all_time.exports as i64,
        "imports" => c.all_time.imports as i64,
        "wages" => c.all_time.wages as i64,
        "mood" => c.mood as i64,
        "food" => Good::ALL.iter().filter(|g| g.is_food()).map(|g| w.stored(d, *g) as i64).sum(),
        "pottery" => w.stored(d, Good::Pottery) as i64,
        "water" => w.buildings.iter().map(|(_, b)| b.water as i64).sum(),
        "houses" => houses().count() as i64,
        "hungry" => houses().filter(|h| h.hungry).count() as i64,
        "burning" => w.buildings.iter().filter(|(_, b)| b.burning > 0).count() as i64,
        "walkers" => w.walkers.len() as i64,
        "arrived" => c.arrived as i64,
        "left" => c.left as i64,
        "won" => c.won as i64,
        t => {
            let t: u8 = t.strip_prefix("tier")?.parse().ok()?;
            houses().filter(|h| h.tier + 1 == t).count() as i64
        }
    })
}
