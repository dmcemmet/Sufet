//! What people say when the player asks them. The lines are data; here is decided
//! which of them are true at the moment.
// words: none
use crate::types::simple_enum;
use crate::*;
use serde::{Deserialize, Serialize};

simple_enum!(
    /// What a line is about.
    Topic {
        // Always true
        Any = "Anything",
        // How things are around the speaker
        Glad = "Glad", Fair = "Fair", Sour = "Sour",
        Hunger = "Hunger", Thirst = "Thirst", Stench = "Stench", Sick = "Fever", Thieves = "Thieves", Pots = "No pottery", Rags = "No linen",
        // How the city is
        Jobless = "No work", Short = "Too few hands", Taxes = "Taxes", Wages = "Wages", Envy = "Envy", Debt = "Debt",
        Drought = "Drought", Feast = "A feast", Works = "A great work", Raid = "A raid",
        // What the speaker is doing
        Laden = "Carrying something", Empty = "Carrying nothing", Fire = "Fighting a fire", Revel = "Dancing",
    }
);

/// Lines about one topic, for some kinds of people.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Voice {
    /// Empty for anybody of the town.
    pub who: Vec<WalkerKind>,
    pub on: Topic,
    pub lines: Vec<String>,
}

impl WalkerKind {
    /// Whether they live here and care, and are not at sea or under arms.
    pub fn is_townsman(self) -> bool {
        use WalkerKind::*;
        !self.is_vessel()
            && !self.is_soldier()
            && !matches!(self, Settler | Emigrant | Homeless | Thief | Raider | Caravan | Hero | Beast)
    }
}

impl World {
    /// What this walker could talk about, and how much it matters to them.
    pub fn topics(&self, defs: &Defs, w: &Walker) -> Vec<(Topic, u32)> {
        use Topic::*;
        let c = &self.city;
        let near: Vec<&House> = {
            let mut ids: Vec<Id> = area(&self.map, w.tile, 1, 3).filter_map(|p| self.map.building_at(p)).collect();
            ids.sort();
            ids.dedup();
            ids.iter().filter_map(|i| self.buildings.get(*i)?.house.as_ref()).filter(|h| h.people > 0).collect()
        };
        // Some have only one thing on their minds.
        match w.job {
            Job::FightFire { .. } => return vec![(Fire, 1)],
            Job::Revel { .. } => return vec![(Revel, 1)],
            _ => {}
        }
        if w.kind == WalkerKind::Raider {
            return vec![(if matches!(w.job, Job::Raid { .. } | Job::Stand { .. }) { Any } else { Empty }, 1)];
        }
        if w.kind == WalkerKind::Beast {
            return vec![(Any, 1)];
        }
        let trouble = !c.threats.is_empty() || c.fighting;
        if w.kind.is_soldier() && (trouble || matches!(w.job, Job::Stand { .. })) {
            return vec![(Raid, 1)];
        }
        if w.kind == WalkerKind::Emigrant {
            // The worst of the city's troubles, in the leaver's own words.
            let worst = MoodCause::ALL.iter().min_by_key(|m| c.causes[m.i()]).expect("there are causes");
            let why = match worst {
                MoodCause::Tax => Taxes,
                MoodCause::Wages => Wages,
                MoodCause::Jobs => Jobless,
                MoodCause::Hunger => Hunger,
                MoodCause::Envy => Envy,
                _ => Any,
            };
            return vec![(why, 3), (Any, 1)];
        }
        let here = if near.is_empty() { c.mood } else { near.iter().map(|h| h.mood).sum::<i32>() / near.len() as i32 };
        let mood = match here {
            45.. => Glad,
            10..45 => Fair,
            _ => Sour,
        };
        let laden = match w.kind {
            WalkerKind::Citizen => matches!(w.job, Job::Errand { laden: true, .. }),
            WalkerKind::FishingBoat => matches!(w.job, Job::BringHome),
            _ => w.cargo.is_some(),
        };
        let wants = |need: fn(&TierDef) -> bool, h: &House| need(&defs.tiers[h.tier as usize]);
        let dry = |h: &&House| h.services[Service::Sweet.i()] == 0 && wants(|t| t.water > 1, h);
        let mut out = vec![(Any, 3), (mood, 3), (if laden { Laden } else { Empty }, 3)];
        let felt = |cause: MoodCause| c.causes[cause.i()] <= -8;
        let works = |b: &Building| matches!(defs.b(b.def).kind, Kind::Monument { .. }) && !self.finished(defs, b);
        out.extend(
            [
                (Hunger, 5, near.iter().any(|h| h.hungry)),
                (Thirst, 3, near.iter().any(dry)),
                (Stench, 4, self.stench[self.map.i(w.tile)] > 4),
                (Sick, 4, near.iter().any(|h| h.sickness > 500 || h.ill > 0)),
                (Thieves, 4, near.iter().any(|h| h.crime > 500)),
                (Pots, 3, near.iter().any(|h| h.tier >= 3 && h.stock[Good::Pottery.i()] == 0)),
                (
                    Rags,
                    3,
                    near.iter().any(|h| wants(|t| t.goods.contains(&Good::Linen), h) && h.stock[Good::Linen.i()] == 0),
                ),
                (Jobless, 3, self.jobless_percent() > 20 && c.people > 100),
                (Short, 2, c.employed < c.jobs * 8 / 10),
                (Taxes, 2, c.tax_rate > 12 || felt(MoodCause::Tax)),
                (Wages, 2, felt(MoodCause::Wages)),
                (Envy, 1, felt(MoodCause::Envy)),
                (Debt, 2, c.money < 0),
                (Drought, 2, self.rainfall() < 80),
                (Feast, 4, c.festival.is_some() || c.feast_until > self.tick),
                (Works, 1, self.buildings.iter().any(|(_, b)| works(b))),
                (Raid, 6, trouble),
            ]
            .into_iter()
            .filter(|t| t.2)
            .map(|t| (t.0, t.1)),
        );
        out
    }

    /// Something true that this walker might say. It stays the same for a month,
    /// and differs from one walker to the next.
    pub fn walker_line(&self, defs: &Defs, w: &Walker) -> String {
        if let Some(h) = w.hero(defs) {
            let month = self.tick / TICKS_PER_MONTH;
            let i = (month as usize + w.name as usize) % h.lines.len().max(1);
            return h.lines.get(i).map_or(String::new(), |l| words::tr(l).into_owned());
        }
        let about = |on: Topic| {
            let own = defs.voices.iter().filter(|v| v.on == on && v.who.contains(&w.kind));
            let own: Vec<&String> = own.flat_map(|v| &v.lines).collect();
            if !own.is_empty() || !w.kind.is_townsman() {
                return own;
            }
            defs.voices.iter().filter(|v| v.on == on && v.who.is_empty()).flat_map(|v| &v.lines).collect()
        };
        let topics = self.topics(defs, w);
        let mut pools: Vec<(Vec<&String>, u32)> = topics.into_iter().map(|(t, n)| (about(t), n)).collect();
        pools.retain(|p| !p.0.is_empty());
        if pools.is_empty() {
            pools = [Topic::Any, Topic::Fair].map(|t| (about(t), 1)).into();
            pools.retain(|p| !p.0.is_empty());
        }
        // Not the city's own dice: to look must not change what happens.
        let month = self.tick / TICKS_PER_MONTH;
        let mut dice = Rng::new(w.born.wrapping_mul(31) ^ (w.name as u64) << 32 ^ month.wrapping_mul(0x9E37_79B9));
        let mut at = dice.below(pools.iter().map(|p| p.1).sum::<u32>().max(1));
        for (lines, n) in &pools {
            if at < *n {
                let load = w.cargo.map_or("", |(g, _)| g.label());
                return words::fill(lines[dice.below(lines.len() as u32) as usize], &[("goods", load.into())]);
            }
            at -= n;
        }
        String::new()
    }
}
