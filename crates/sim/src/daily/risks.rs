//! Fire, collapse, theft and fever.
use super::*;
use std::collections::BTreeSet;

/// A risk meter at this level becomes a disaster, but not at once: on each day
/// after it there is one chance in `BREAKS_OUT`. A patrol may still come in time.
pub const RISK_FULL: i32 = 1000;
const BREAKS_OUT: u32 = 8;
/// Days for which a household lies ill, unless a healer comes.
pub(crate) const ILL_DAYS: u8 = 24;
/// How far a fire and an illness are felt.
const NEARBY: i32 = 1;
/// What they add each day to the meters of the neighbours.
const HEAT: i32 = 12;
const SOOT: i32 = 6;
const CATCHING: i32 = 12;
/// Whether a building could catch fire now.
pub(crate) fn burns(defs: &Defs, b: &Building) -> bool {
    b.burning == 0 && (defs.b(b.def).fire > 0 || b.house.as_ref().is_some_and(|h| h.people > 0))
}

impl Building {
    /// Set it alight. It burns for a month and a half, and nobody works there.
    pub(crate) fn kindle(&mut self) {
        self.burning = 24;
        self.workers = 0;
    }
}

impl World {
    /// Who lives or works beside a fire, and who beside a household that is ill.
    pub(super) fn troubled(&self) -> (BTreeSet<Id>, BTreeSet<Id>) {
        let beside = |bad: &dyn Fn(&Building) -> bool| {
            let mut near = BTreeSet::new();
            for (id, b) in self.buildings.iter().filter(|(_, b)| bad(b)) {
                let all = area(&self.map, b.at, b.size, NEARBY).filter_map(|p| self.map.building_at(p));
                near.extend(all.filter(|n| *n != id));
            }
            near
        };
        (beside(&|b| b.burning > 0), beside(&|b| b.house.as_ref().is_some_and(|h| h.ill > 0)))
    }

    pub(super) fn risks(&mut self, defs: &Defs) {
        let (by_fire, by_illness) = self.troubled();
        let dry = !self.date().is_rainy();
        let health = if self.blessed(God::Eshmun) { 1 } else { 2 };
        // Days on which the fever rests.
        let slower: i32 = self.gifts(defs).map(|g| if let Gift::Health(n) = g { n } else { 0 }).sum();
        let fever = self.day() as i32 * 37 % 100 >= slower;
        for id in self.buildings.ids() {
            let roll = self.rng.below(5) as i32;
            let now = self.rng.below(BREAKS_OUT) == 0;
            let city_mood = self.city.mood;
            let level = self.city.level_now;
            let harder = |n: i32| (n * level.risk() + roll * 20) / 100;
            let jobless = self.jobless_percent();
            let b = self.buildings.get_mut(id).unwrap();
            let d = defs.b(b.def);
            let (at, size) = (b.at, b.size);
            if b.burning > 0 {
                b.burning -= 1;
                if b.burning == 0 {
                    self.event(Some(at), EventKind::BurnedDown);
                    self.demolish(defs, id, true);
                    self.rebuild(defs);
                } else if roll == 0 && b.burning.is_multiple_of(4) {
                    self.spread(defs, id);
                }
                continue;
            }
            let (mut fire, mut damage) = (d.fire, d.damage);
            if let Some(h) = &b.house {
                if h.people == 0 {
                    continue;
                }
                fire = defs.tiers[h.tier as usize].fire;
                damage += (h.tier as i32 / 2).min(3);
            }
            if fire > 0 {
                let heat = if by_fire.contains(&id) { HEAT } else { 0 };
                b.fire = (b.fire + harder(fire + dry as i32 + roll / 2) + heat).min(RISK_FULL);
            }
            if damage > 0 {
                let soot = if by_fire.contains(&id) { SOOT } else { 0 };
                b.damage = (b.damage + harder(damage + roll / 3) + soot).min(RISK_FULL);
            }
            if now && b.fire >= RISK_FULL {
                self.ignite(defs, id);
                continue;
            }
            if now && b.damage >= RISK_FULL {
                self.collapse(defs, id);
                self.rebuild(defs);
                continue;
            }
            let Some(h) = b.house.as_mut() else { continue };
            // A household turns to theft when it is angry or idle, but a contented
            // city restrains its neighbours. Crowding without a healer brings fever.
            h.crime += harder(((-h.mood / 8).max(0) + ((jobless - 12) / 6).max(0)).min((60 - city_mood).max(0) / 5));
            h.ill = h.ill.saturating_sub(1);
            if h.services[Service::Healer.i()] == 0 && h.ill == 0 {
                if fever && h.people >= 20 {
                    h.sickness += harder(health + roll / 4);
                }
                // From next door it comes to small households too.
                if by_illness.contains(&id) {
                    h.sickness += CATCHING;
                }
                h.sickness = h.sickness.min(RISK_FULL);
            }
            let (crime, sick, people) = (h.crime, h.sickness, h.people);
            if crime >= RISK_FULL {
                h.crime = 0;
                let money = (self.city.money / 20).clamp(0, 200);
                self.lose(money, |l| l.theft += money);
                self.event(Some(at), EventKind::Theft { money });
                if let Some(p) = self.outside(at, size) {
                    self.spawn(WalkerKind::Thief, None, p, Job::Leave);
                }
            }
            if now && sick >= RISK_FULL {
                let lost = people / 4;
                let h = self.buildings.get_mut(id).unwrap().house.as_mut().unwrap();
                (h.sickness, h.ill) = (0, ILL_DAYS);
                h.people -= lost;
                self.city.people -= lost;
                self.city.left += lost;
                self.event(Some(at), EventKind::Fever { people: lost });
            }
        }
    }

    pub(crate) fn collapse(&mut self, defs: &Defs, id: Id) {
        let Some(b) = self.buildings.get(id) else { return };
        let (at, kind) = (b.at, defs.b(b.def).id.clone());
        self.event(Some(at), EventKind::Collapsed { kind });
        self.demolish(defs, id, true);
    }

    /// A building catches fire.
    pub(crate) fn ignite(&mut self, defs: &Defs, id: Id) {
        let Some(b) = self.buildings.get_mut(id) else { return };
        b.kindle();
        let (at, kind) = (b.at, defs.b(b.def).id.clone());
        self.event(Some(at), EventKind::Fire { kind });
    }

    pub(super) fn spread(&mut self, defs: &Defs, id: Id) {
        let b = self.buildings.get(id).unwrap();
        let mut near: Vec<Id> = area(&self.map, b.at, b.size, 1).filter_map(|p| self.map.building_at(p)).collect();
        near.sort();
        near.dedup();
        near.retain(|n| {
            let o = self.buildings.get(*n).unwrap();
            *n != id && burns(defs, o)
        });
        if let Some(id) = self.rng.pick(&near) {
            self.ignite(defs, id);
        }
    }

    /// A lamp falls over in the dry season. Watchmen prevent what grows slowly, but
    /// not this; they can only be near.
    pub(crate) fn accident(&mut self, defs: &Defs) {
        let tinder: Vec<Id> = self
            .buildings
            .iter()
            .filter(|(_, b)| defs.b(b.def).kind != Kind::Wall && burns(defs, b))
            .map(|b| b.0)
            .collect();
        if let Some(id) = self.rng.pick(&tinder) {
            self.ignite(defs, id);
        }
    }
}
