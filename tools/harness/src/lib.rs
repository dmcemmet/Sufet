//! Drives the whole game from scripts, with no window. See docs/HARNESS.md.
use serde_json::{Value, json};
use sim::*;
use std::io::Write;

pub mod atlas;
pub mod bench;
pub mod chaos;
pub mod coverage;
mod eyes;
pub mod inspect;
pub mod missions;
pub mod steward;
pub mod textmap;
pub mod trials;

use data::mapgen::{Land, Plan};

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
    /// Everything that this session has made use of.
    pub coverage: coverage::Coverage,
    /// The full game, for pictures and clicks. Made when first needed, because
    /// loading the art takes a moment.
    pub game: Option<ui::Game>,
    /// The game that is played, if it is not ours.
    pack: Option<data::Pack>,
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

fn plan(land: &str, size: usize, seed: u64) -> Result<Plan, String> {
    let find = |l: &Land| format!("{l:?}").eq_ignore_ascii_case(land);
    let land = Land::ALL.into_iter().find(find).ok_or_else(|| format!("no land '{land}'"))?;
    Ok(Plan { land, size, seed: seed as u32 })
}

impl Session {
    pub fn new(scenario: &str, seed: u64) -> Result<Session, String> {
        let defs = data::defs()?;
        let world = data::start(scenario, seed)?;
        Ok(Session::of(defs, world, seed))
    }
    /// A mission on empty land, though a town stands there otherwise.
    pub fn bare(scenario: &str, seed: u64) -> Result<Session, String> {
        let defs = data::defs()?;
        let world = data::Pack::ours()?.bare(scenario, seed)?;
        Ok(Session::of(defs, world, seed))
    }
    /// A free city on a new map. `land` is a name from `Land`, in any case.
    pub fn free(land: &str, size: usize, seed: u64) -> Result<Session, String> {
        Session::endowed(land, size, seed, 6000)
    }
    /// The same with a purse of one's own choice.
    pub fn endowed(land: &str, size: usize, seed: u64, money: i32) -> Result<Session, String> {
        let defs = data::defs()?;
        let world = data::ours()?.free(plan(land, size, seed)?, money, true)?;
        Ok(Session::of(defs, world, seed))
    }
    /// A mission made up for a new map (see `missions`).
    pub fn mission(land: &str, size: usize, seed: u64) -> Result<Session, String> {
        let defs = data::defs()?;
        let world = missions::start(&defs, plan(land, size, seed)?, None)?;
        Ok(Session::of(defs, world, seed))
    }
    /// Another game, read from a folder (see docs/ENGINE.md).
    pub fn pack(dir: &std::path::Path, scenario: &str, seed: u64) -> Result<Session, String> {
        let pack = data::Pack::read(dir)?;
        let world = pack.start(scenario, seed)?;
        let mut s = Session::of(pack.defs.clone(), world, seed);
        s.pack = Some(pack);
        Ok(s)
    }
    fn of(defs: Defs, world: World, seed: u64) -> Session {
        Session {
            defs,
            world,
            seed,
            trace: None,
            metrics: None,
            hashes: vec![],
            commands: vec![],
            check: true,
            last_events: vec![],
            coverage: Default::default(),
            game: None,
            pack: None,
        }
    }

    /// Everything ordered so far, as a script.
    pub fn script(&self) -> String {
        let (mut out, mut tick) = (String::new(), 0);
        for (t, c) in &self.commands {
            if *t > tick {
                out += &format!("{}\n", json!({"run": format!("{}t", t - tick)}));
                tick = *t;
            }
            out += &serde_json::to_string(c).unwrap();
            out.push('\n');
        }
        if self.world.tick > tick {
            out += &format!("{}\n", json!({"run": format!("{}t", self.world.tick - tick)}));
        }
        out
    }

    pub fn run(&mut self, ticks: u64) -> Result<(), Failure> {
        for _ in 0..ticks {
            self.world.step(&self.defs);
            self.drain();
            if self.world.tick.is_multiple_of(TICKS_PER_DAY) {
                self.coverage.look(&self.world, &self.defs);
            }
            if self.check && self.world.tick.is_multiple_of(TICKS_PER_DAY) {
                let broken = proof::broken_invariants(&self.world, &self.defs);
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
            self.coverage.event(&e.kind);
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
                        METRICS.iter().map(|n| self.world.metric(&self.defs, n, None).unwrap().to_string()).collect();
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
        self.coverage.order(&c);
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
        if v.get("open").is_some() {
            self.world.open_all();
            return Ok(tick(self, json!({})));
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
        if let Some(r) = self.look(&v)? {
            return Ok(tick(self, r));
        }
        if v.get("help").is_some() {
            return Ok(tick(
                self,
                json!({
                "lines": ["do", "run", "open", "assert", "explain", "map", "query", "shot", "ui", "help"],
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
        let have = self.world.metric(&self.defs, name, at).ok_or_else(|| bad(format!("unknown metric '{name}'")))?;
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
            "city" => json!({"date": w.date(), "city": w.city, "fortunes": w.fortunes, "legends": w.legends, "story": w.story, "loan": w.loan, "goals": w.progress(d)}),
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
