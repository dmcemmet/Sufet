//! Generated missions, each played by the computer player: were the goals met,
//! and is the city that met them one that works?
use crate::{Session, steward::*};
use data::mapgen::Land;
use sim::{Need, Reason};
use std::fmt;
use std::ops::Range;

pub struct Trial {
    pub land: Land,
    pub size: usize,
    pub seed: u64,
    pub theme: String,
    /// The day the goals were met.
    pub won: Option<u64>,
    /// Each goal, what was reached, and what was wanted.
    pub goals: Vec<(String, i64, i64)>,
    pub people: i32,
    pub money: i32,
    pub mood: i32,
    pub jobless: i32,
    /// Homes, and how many of them go without food or water.
    pub homes: usize,
    pub wanting: usize,
    /// Workplaces, and how many of them stand idle against the player's will.
    pub works: usize,
    pub idle: usize,
    pub burnt: u32,
}

/// Play one. An error is a broken invariant, which no player should be able to cause.
pub fn play(land: Land, size: usize, seed: u64, years: u64, manner: Manner) -> Result<Trial, String> {
    let mut s = Session::mission(&format!("{land:?}"), size, seed)?;
    let won = Steward::with(&s, manner).play(&mut s, years);
    let won = won.map_err(|f| format!("{land:?} {size} {seed}: {}", f.message))?;
    let (w, c) = (&s.world, &s.world.city);
    let homes =
        || w.buildings.iter().map(|b| b.1).filter_map(|b| Some((b, b.house.as_ref().filter(|h| h.people > 0)?)));
    let wants = |b, tier| w.lacks(&s.defs, b, tier).iter().any(|n| matches!(n, Need::Food | Need::Water));
    let works = || w.buildings.iter().filter(|(_, b)| s.defs.b(b.def).workers > 0 && !b.closed);
    // Below a quarter of its workers a building stops.
    let idle = |id| {
        w.explain(&s.defs, id).iter().any(|r| match r {
            Reason::NoRoad | Reason::NoWorkersLinked => true,
            Reason::ShortOfWorkers { have, need } => have * 4 < *need,
            _ => false,
        })
    };
    Ok(Trial {
        land,
        size,
        seed,
        theme: w.scenario.name.clone(),
        won: won.then(|| w.day()),
        goals: w.progress(&s.defs).into_iter().map(|g| (g.0.to_string(), g.1, g.2)).collect(),
        people: c.people,
        money: c.money,
        mood: c.mood,
        jobless: w.jobless_percent(),
        homes: homes().count(),
        wanting: homes().filter(|(b, h)| wants(*b, h.tier as usize)).count(),
        works: works().count(),
        idle: works().filter(|(id, _)| idle(*id)).count(),
        burnt: s.coverage.events.get("BurnedDown").copied().unwrap_or(0),
    })
}

/// Missions on every land in three sizes, four at a time, in a fixed order.
pub fn all(seeds: Range<u64>, years: u64, manner: Manner) -> Result<Vec<Trial>, String> {
    let list: Vec<_> =
        seeds.flat_map(|s| Land::ALL.map(|l| (l, [72, 96, 120][(s + l as u64) as usize % 3], s))).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let hand = || {
        let mut done = vec![];
        while let Some((i, t)) = {
            let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            list.get(i).map(|t| (i, t))
        } {
            done.push((i, play(t.0, t.1, t.2, years, manner)));
        }
        done
    };
    let mut all: Vec<_> = std::thread::scope(|t| {
        let hands: Vec<_> = (0..4).map(|_| t.spawn(hand)).collect();
        hands.into_iter().flat_map(|h| h.join().expect("a game panicked")).collect()
    });
    all.sort_by_key(|t| t.0);
    all.into_iter().map(|t| t.1).collect()
}

impl Trial {
    /// What is wrong with the city, whether or not it met its goals.
    pub fn ills(&self) -> Vec<String> {
        let mut v = vec![];
        let mut say = |bad: bool, text: String| {
            if bad {
                v.push(text)
            }
        };
        say(self.money < 0, format!("in debt by {}", -self.money));
        say(self.mood < 0, format!("mood {}", self.mood));
        say(self.jobless > 25, format!("{}% jobless", self.jobless));
        say(self.wanting * 10 > self.homes, format!("{} of {} homes without food or water", self.wanting, self.homes));
        say(self.idle * 4 > self.works, format!("{} of {} workplaces idle", self.idle, self.works));
        say(self.burnt > 10, format!("{} buildings burnt down", self.burnt));
        v
    }
}
impl fmt::Display for Trial {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let name = format!("{:?} {} seed {}", self.land, self.size, self.seed);
        let end = match self.won {
            Some(d) => format!("won in year {}", d / sim::DAYS_PER_YEAR + 1),
            None => {
                let open: Vec<_> = self.goals.iter().filter(|g| g.1 < g.2).collect();
                let open: Vec<_> = open.iter().map(|g| format!("{} {}/{}", g.0, g.1, g.2)).collect();
                format!("NOT WON: {}", open.join(", "))
            }
        };
        let city =
            format!("{} people, {} shekels, mood {}, {}% jobless", self.people, self.money, self.mood, self.jobless);
        write!(f, "{name:24} {:9} {end}; {city}", self.theme)?;
        if self.ills().is_empty() { Ok(()) } else { write!(f, "; ILL: {}", self.ills().join(", ")) }
    }
}
