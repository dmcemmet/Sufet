//! How people feel, and why.
use super::*;

/// What a tax rate does to the mood. Up to 12% people shrug; beyond it each
/// further point is felt almost twice as much.
pub(super) fn tax_mood(rate: i32) -> i32 {
    (10 - rate) * 3 - (rate - 12).max(0) * 2
}

/// The same for wages above or below the usual, in shekels.
pub(super) fn wage_mood(gap: i32) -> i32 {
    (gap - (-12 - gap).max(0)).clamp(-80, 15)
}

impl World {
    /// Each household has its own mood, which drifts towards what its life
    /// deserves. A grievance therefore costs more the longer it lasts. The
    /// city's mood is the average over its people.
    pub(super) fn mood(&mut self, defs: &Defs) {
        let c = &self.city;
        let mut common = [0; MoodCause::N];
        // Newcomers forgive much; the welcome fades over three years.
        common[MoodCause::Base.i()] = 40 - (self.tick * 25 / (3 * TICKS_PER_YEAR)).min(25) as i32 + c.level_now.mood();
        common[MoodCause::Tax.i()] = tax_mood(c.tax_rate);
        common[MoodCause::Wages.i()] = wage_mood(c.wage - defs.rules.wage);
        // A hamlet has no jobs yet; do not blame the governor.
        common[MoodCause::Jobs.i()] = if c.people < 150 {
            0
        } else {
            let idle = self.jobless_percent();
            if idle > 10 { -(idle - 10).min(40) } else { (10 - idle) / 2 }
        };
        let feast = (self.tick < c.feast_until) as i32 * c.cheer.max(10);
        let dead = self.boons(defs).any(|b| b == Boon::Ancestors) as i32 * 5;
        common[MoodCause::Feast.i()] = feast + dead + self.blessed(God::Astarte) as i32 * 6;
        common[MoodCause::War.i()] = {
            let grief = if self.tick < self.fortunes.grief_until { crate::fortunes::GRIEF } else { 0 };
            let dread = if self.legends.dens.is_empty() { 0 } else { crate::heroes::DREAD };
            -grief - dread - if c.fighting { 15 } else { 0 }
        };
        let people = c.people.max(1);
        // The great houses are another world; neighbours compare with each other.
        let ordinary = |b: &Building| !defs.b(b.def).elite;
        let standard = self
            .buildings
            .iter()
            .filter(|(_, b)| ordinary(b))
            .filter_map(|(_, b)| b.house.as_ref())
            .map(|h| h.tier as i32 * h.people)
            .sum::<i32>()
            / people;
        let mut total = [0; MoodCause::N];
        let mut sum = 0;
        let air: Vec<(i32, i32)> =
            self.buildings.iter().map(|(_, b)| (self.house_desire(b), self.house_stench(b))).collect();
        let (by_fire, by_illness) = self.troubled();
        for ((id, b), (desire, stench)) in self.buildings.iter_mut().zip(air) {
            let grand = defs.b(b.def).elite;
            let Some(h) = b.house.as_mut().filter(|h| h.people > 0) else { continue };
            let mut c = common;
            let ill = if h.ill > 0 { 20 } else { 0 };
            let near = by_fire.contains(&id) as i32 * 15 + by_illness.contains(&id) as i32 * 8;
            c[MoodCause::Trouble.i()] = -ill - near;
            // Gardens cheer a street. Kilns, forges and pigsties of industry do not.
            c[MoodCause::Beauty.i()] = (desire + stench).clamp(-16, 24) / 2;
            c[MoodCause::Stench.i()] = -stench.min(20);
            let foods = kinds_of_food(&h.stock);
            // Shelters and huts live off the land. Mudbrick homes expect a bazaar.
            c[MoodCause::Hunger.i()] = if h.tier >= 2 && h.hungry { -50 } else { 0 };
            c[MoodCause::Food.i()] = foods.saturating_sub(1).min(2) as i32 * 7;
            c[MoodCause::Faith.i()] =
                (h.services[Service::Faith.i()] > 0) as i32 * 6 + (h.culture() as i32 * 6).min(12);
            c[MoodCause::Housing.i()] = ((h.tier as i32 - 3).max(0) * 4).min(16);
            // Hardship shared is borne; hardship beside comfort is resented.
            c[MoodCause::Envy.i()] = if grand { 0 } else { -((standard - h.tier as i32 - 1).max(0) * 12) };
            let goal = c.iter().sum::<i32>().clamp(-100, 100);
            let gap = goal - h.mood;
            h.mood += gap.signum() * (1 + gap.abs() / 50);
            sum += h.mood * h.people;
            for (t, v) in total.iter_mut().zip(c) {
                *t += v * h.people;
            }
        }
        self.city.causes = total.map(|t| t / people);
        // An empty town is judged by what it asks and pays, so that a better
        // governor can fill it again.
        self.city.mood = if self.city.people > 0 { sum / people } else { common.iter().sum::<i32>().clamp(-100, 100) };
    }
}
