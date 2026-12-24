//! The gods. They reward attention and, as in the later of the old games, a
//! god without a temple simply takes no interest.
use crate::*;

/// People one temple can serve.
const FLOCK: i32 = 400;
/// Devotion at which a god blesses the city.
pub const BLESSING: i32 = 60;

impl World {
    pub fn blessed(&self, g: God) -> bool {
        self.city.blessed_by[g.i()]
    }
    /// Where a god's regard for the city is heading, 0 to 100.
    pub fn devotion_goal(&self, defs: &Defs, g: God) -> i32 {
        let temples: i32 = self
            .buildings
            .iter()
            .map(|(_, b)| match defs.b(b.def).kind {
                Kind::Temple { god, .. } if god == g && self.staffed(defs, b) => 1,
                Kind::Monument { boon: Boon::Worship(god), .. } if god == g && self.finished(defs, b) => 4,
                _ => 0,
            })
            .sum();
        (temples * FLOCK * 90 / self.city.people.max(100)).min(90)
    }
    pub(crate) fn please_gods(&mut self, defs: &Defs) {
        for g in God::ALL {
            let goal = self.devotion_goal(defs, *g);
            let d = &mut self.city.devotion[g.i()];
            *d += (goal - *d).clamp(-6, 6);
            let now = *d >= BLESSING;
            if now && !self.city.blessed_by[g.i()] {
                self.event(None, EventKind::Blessed { god: *g });
            }
            self.city.blessed_by[g.i()] = now;
        }
    }
    pub fn feast_cost(&self) -> i32 {
        50 + self.city.people / 3
    }
    /// A feast pleases its god at once and the people for a season.
    pub(crate) fn feast(&mut self, defs: &Defs, g: God) -> Result<(), Rejected> {
        if self.tick < self.city.feast_after {
            return Err(Rejected::TooSoon);
        }
        if self.devotion_goal(defs, g) == 0 {
            return Err(Rejected::NoTemple);
        }
        let cost = self.feast_cost();
        if self.city.money < cost {
            return Err(Rejected::NotEnoughMoney);
        }
        self.spend(cost);
        self.city.devotion[g.i()] = (self.city.devotion[g.i()] + 30).min(100);
        self.city.feast_after = self.tick + TICKS_PER_YEAR / 2;
        self.city.feast_until = self.tick + TICKS_PER_YEAR / 4;
        self.event(None, EventKind::Feast { god: g });
        Ok(())
    }
}
