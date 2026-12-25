//! What the sea and strangers do to a city: storms, corsairs before the harbour,
//! fleets that shut it, and what is left after raiders have had their way.
use crate::army::WARNING;
use crate::*;
use serde::{Deserialize, Serialize};

/// The balance of one attack.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Fray {
    /// Bands that are in the city together.
    pub bands: i32,
    pub men: i32,
    pub slain: i32,
    /// Buildings robbed and burnt.
    pub sacked: i32,
}

/// Ships that lie before the harbour and let nobody in or out.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Blockade {
    pub until: u64,
    pub ships: i32,
    /// Shekels for which they would sail away. 0 if they are not for sale.
    pub toll: i32,
    /// `None` for corsairs, who serve nobody.
    pub nation: Option<u8>,
}

/// State that came after the first public saves, which read it as all zero.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Fortunes {
    pub fray: Fray,
    /// The city mourns what raiders took, until this tick.
    pub grief_until: u64,
    pub storm_until: u64,
    pub blockade: Option<Blockade>,
    /// No corsairs before this tick, and no new complaint of the same kind.
    pub corsairs_after: u64,
    pub short_after: u64,
    pub sour_after: u64,
    /// No corsairs, no armies, no soldiers.
    pub peace: bool,
    pub markets: Vec<Market>,
}

const MONTH: u64 = DAYS_PER_MONTH * TICKS_PER_DAY;
/// Days that a storm lasts, and its chance in each month of the season, in percent.
const STORM_DAYS: u64 = 5;
const STORM_CHANCE: u32 = 20;
/// Chance of corsairs in each sailing month, in percent, and the years of peace after.
const CORSAIR_CHANCE: u32 = 9;
const CORSAIR_PEACE: u64 = 3;
/// Men from which an army that has ships shuts the harbour before it lands.
const SIEGE: i32 = 16;
/// Mood that is lost after a sacking, for half a year.
pub(crate) const GRIEF: i32 = 12;

impl Date {
    /// Autumn to spring, a month wider at each end than the time when nobody sails.
    pub fn is_stormy(self) -> bool {
        self.month < 4 || self.month >= 9
    }
}

impl World {
    pub fn storm(&self) -> bool {
        self.tick < self.fortunes.storm_until
    }
    /// Whether ships and boats stay where they are.
    pub fn port_closed(&self) -> bool {
        self.storm() || self.fortunes.blockade.is_some()
    }

    /// Once a month: the weather, the corsairs, and a fire where nobody looked.
    pub(crate) fn turn_of_luck(&mut self, defs: &Defs) {
        let (date, risk) = (self.date(), self.city.level_now.risk() as u32);
        if date.year >= 1 && date.is_stormy() && self.rng.below(10_000) < STORM_CHANCE * risk {
            self.blow(defs);
        }
        let sails = (0..defs.partners.len())
            .any(|i| self.by_sea(&defs.partners[i]) && self.city.routes[i].open && self.knows(defs, i));
        let worth_it = sails && self.city.people > 500 && date.year >= 3 && self.city.all_time.exports > 1500;
        let calm = self.tick >= self.fortunes.corsairs_after && self.fortunes.blockade.is_none();
        if !self.fortunes.peace
            && worth_it
            && calm
            && !date.is_stormy()
            && self.rng.below(10_000) < CORSAIR_CHANCE * risk
        {
            self.corsairs(defs);
        }
        if !date.is_rainy()
            && date.year >= 1
            && self.rng.below(10_000) < (self.city.people as u32 / 7).min(300) * risk / 10
        {
            self.accident(defs);
        }
        self.keep_foes_coming();
    }

    /// A storm: boats stay in, blockades scatter, and what stands by the water
    /// suffers unless a mole breaks the waves.
    pub fn blow(&mut self, defs: &Defs) {
        self.fortunes.storm_until = self.tick + STORM_DAYS * TICKS_PER_DAY;
        self.event(None, EventKind::Storm);
        if self.fortunes.blockade.is_some() {
            self.lift_blockade();
        }
        if self.boons(defs).any(|b| matches!(b, Boon::Harbour(_))) {
            return;
        }
        for (_, b) in self.buildings.iter_mut() {
            let d = defs.b(b.def);
            if matches!(d.kind, Kind::Dock | Kind::Shipyard { .. } | Kind::Producer { boat: true, .. }) {
                b.damage += RISK_FULL / 5 + self.rng.below(RISK_FULL as u32 / 5) as i32;
            }
        }
        let at_sea: Vec<usize> = (0..self.city.routes.len()).filter(|i| self.city.routes[*i].ships > 0).collect();
        if !at_sea.is_empty() && !self.blessed(God::Melqart) && self.rng.below(100) < 25 {
            let i = at_sea[self.rng.below(at_sea.len() as u32) as usize];
            self.city.routes[i].ships -= 1;
            self.event(None, EventKind::ShipLost);
        }
    }

    pub fn corsairs(&mut self, defs: &Defs) {
        let ships = (1 + self.city.people / 600).min(4);
        // They leave before the autumn storms.
        let toll = 100 + 80 * ships + self.city.money.clamp(0, 10_000) / 25;
        self.fortunes.corsairs_after = self.tick + CORSAIR_PEACE * TICKS_PER_YEAR;
        self.close_port(defs, Blockade { until: self.tick + 4 * MONTH, ships, toll, nation: None });
    }
    fn close_port(&mut self, defs: &Defs, b: Blockade) {
        let berths = self.lurking_places(defs, b.ships as usize);
        for at in berths {
            let w = self.spawn(WalkerKind::FoeShip, None, self.map.sea_entry, Job::Moor { at });
            self.walkers.get_mut(w).unwrap().partner = b.nation;
        }
        self.fortunes.blockade = Some(b);
        self.event(None, EventKind::Blockade { ships: b.ships });
    }
    /// Open water off the docks, or at the way in where there are none, not too
    /// close together.
    fn lurking_places(&self, defs: &Defs, n: usize) -> Vec<Pos> {
        let docks = self.buildings.iter().filter(|(_, b)| defs.b(b.def).kind == Kind::Dock);
        let berth = docks.filter_map(|(id, _)| self.berth(id)).next().unwrap_or(self.map.sea_entry);
        let sea = self.map.flood(berth, true, |p| self.map.is_sailable(p));
        let mut near: Vec<(u16, Pos)> = (0..self.map.terrain.len())
            .map(|i| self.map.at(i))
            .filter_map(|p| Some((sea.dist(&self.map, p).filter(|d| (6..24).contains(d))?, p)))
            .collect();
        near.sort();
        let mut spots: Vec<Pos> = vec![];
        for (_, p) in near {
            if spots.len() < n && spots.iter().all(|s| s.dist(p) > 4) {
                spots.push(p);
            }
        }
        spots
    }
    pub(crate) fn lift_blockade(&mut self) {
        self.fortunes.blockade = None;
        self.event(None, EventKind::PortOpen);
    }
    pub(crate) fn pay_toll(&mut self) -> Result<(), Rejected> {
        let b = self.fortunes.blockade.ok_or(Rejected::NothingThere)?;
        if b.toll == 0 {
            return Err(Rejected::NotAvailable);
        }
        if self.city.money < b.toll {
            return Err(Rejected::NotEnoughMoney);
        }
        self.city.money -= b.toll;
        self.city.book(|l| l.army += b.toll);
        self.lift_blockade();
        Ok(())
    }

    /// Every day: ships that shut the harbour come, are fought, and go.
    pub(crate) fn watch_the_sea(&mut self, defs: &Defs) {
        if self.fortunes.blockade.is_none() {
            // An army with ships shuts the harbour in the last two months.
            let siege = self.city.threats.iter().find_map(|t| {
                let i = self.foe_of(defs, t.raid)?;
                let p = &defs.partners[i];
                let near = t.due.saturating_sub(self.tick) < 2 * MONTH;
                let men = self.scenario.raids[t.raid as usize].men;
                (near && men >= SIEGE && (self.by_sea(p) || p.fleet)).then_some((i as u8, t.due, men))
            });
            if let Some((nation, due, men)) = siege.filter(|_| !self.storm()) {
                let until = due + 8 * TICKS_PER_DAY;
                self.close_port(defs, Blockade { until, ships: (men / 10).clamp(1, 4), toll: 0, nation: Some(nation) });
            }
            return;
        }
        if self.tick >= self.fortunes.blockade.map_or(0, |b| b.until) {
            return self.lift_blockade();
        }
        // Galleys row out every fourth day.
        if self.city.galleys == 0 || !self.day().is_multiple_of(4) {
            return;
        }
        let Some(b) = &mut self.fortunes.blockade else { return };
        let sunk = (0..self.city.galleys.min(b.ships)).filter(|_| self.rng.below(100) < 45).count() as i32;
        let lost = (0..self.city.galleys.min(b.ships)).filter(|_| self.rng.below(100) < 12).count() as i32;
        b.ships -= sunk;
        let over = b.ships <= 0;
        self.city.galleys -= lost;
        self.bury(lost * 2);
        if sunk + lost > 0 {
            self.event(None, EventKind::Skirmish { sunk, lost });
        }
        if over {
            self.city.renown += 3;
            self.lift_blockade();
        }
    }

    /// A lamp falls over in the dry season. Watchmen prevent what grows slowly, but
    /// not this; they can only be near.
    fn accident(&mut self, defs: &Defs) {
        let burns: Vec<Id> = self
            .buildings
            .iter()
            .filter(|(_, b)| b.burning == 0 && defs.b(b.def).kind != Kind::Wall)
            .filter(|(_, b)| defs.b(b.def).fire > 0 || b.house.as_ref().is_some_and(|h| h.people > 0))
            .map(|b| b.0)
            .collect();
        if burns.is_empty() {
            return;
        }
        let id = burns[self.rng.below(burns.len() as u32) as usize];
        let b = self.buildings.get_mut(id).unwrap();
        b.burning = 24;
        b.workers = 0;
        let (at, kind) = (b.at, defs.b(b.def).id.clone());
        self.event(Some(at), EventKind::Fire { kind });
    }

    /// Raiders run when half of them are dead.
    pub(crate) fn raid_breaks(&self) -> bool {
        let f = &self.fortunes.fray;
        f.men > 0 && f.slain * 2 >= f.men
    }
    /// Nobody stopped them. They carry off silver and people, and the city grieves.
    pub(crate) fn plundered(&mut self) {
        let f = self.fortunes.fray;
        if f.sacked == 0 {
            return;
        }
        let money = self.city.money.max(0) * (f.sacked * 3).min(40) / 100;
        self.city.money -= money;
        self.city.book(|l| l.theft += money);
        let people = (f.sacked * 2).min(self.city.people / 8);
        self.bury(people);
        self.fortunes.grief_until = self.tick + TICKS_PER_YEAR / 2;
        self.event(None, EventKind::Plundered { money, people });
    }
    /// A mission that asks for attacks beaten off must not run out of them.
    fn keep_foes_coming(&mut self) {
        let Some(goal) = self.scenario.goals.iter().find(|g| g.metric == "raids_met") else { return };
        let d = self.date();
        let now = d.year * 12 + d.month as u32;
        let ahead = self.scenario.raids.iter().filter(|r| r.year * 12 + r.month as u32 > now + WARNING).count();
        let sure = self.city.raids_met as i64 + (ahead + self.city.threats.len()) as i64 + self.city.fighting as i64;
        if sure >= goal.want || self.city.fighting {
            return;
        }
        let Some(mut next) = self.scenario.raids.last().cloned() else { return };
        // Never two in a year, so that there is time to prepare.
        let last = self.scenario.raids.iter().map(|r| r.year * 12 + r.month as u32).max().unwrap_or(0);
        let when = (now + 14).max(last + 12);
        (next.year, next.month) = (when / 12, (when % 12) as u8);
        self.scenario.raids.push(next);
    }

    /// Percent of the workforce that turns up. Grumbling costs hands.
    pub fn zeal(&self) -> i32 {
        (100 - (15 - self.city.mood).max(0)).clamp(60, 100)
    }
    /// Tell the governor in time about what would otherwise be found out late.
    pub(crate) fn complain(&mut self) {
        let c = &self.city;
        let (short, sour) = (c.workforce * 10 < c.jobs * 8, c.mood < 10 && c.people > 150);
        if short && self.tick >= self.fortunes.short_after {
            self.fortunes.short_after = self.tick + TICKS_PER_YEAR / 2;
            let missing = c.jobs - c.workforce;
            self.event(None, EventKind::ShortOfHands { missing });
        }
        if sour && self.tick >= self.fortunes.sour_after {
            self.fortunes.sour_after = self.tick + TICKS_PER_YEAR / 2;
            self.event(None, EventKind::Grumbling);
        }
    }
}
