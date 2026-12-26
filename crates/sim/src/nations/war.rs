//! War: armies sent abroad, and what becomes of a city that is taken.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Aim {
    Conquer,
    Plunder(Good),
}

/// Companies on the march, or on the way home.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Campaign {
    pub nation: u8,
    pub aim: Aim,
    pub companies: Vec<u16>,
    /// The tick of arrival, there or at home.
    pub due: u64,
    pub home: bool,
    pub galleys: i32,
    pub loot: i32,
}

/// What a battle abroad would come to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Odds {
    Good,
    Even,
    Poor,
}

/// Percent of men lost by the winner and by the loser.
pub(super) fn losses(ours: i32, theirs: i32) -> (i32, i32) {
    let (weak, strong) = (ours.min(theirs), ours.max(theirs).max(1));
    (weak * 35 / strong, 40 + weak * 25 / strong)
}

impl World {
    /// Bow to an invader before he comes.
    pub(crate) fn submit(&mut self, defs: &Defs, threat: usize) -> Result<(), Rejected> {
        let t = *self.city.threats.get(threat).ok_or(Rejected::NothingThere)?;
        let i = self.foe_of(defs, t.raid).ok_or(Rejected::NotAvailable)?;
        self.city.threats.remove(threat);
        self.bow(defs, i);
        Ok(())
    }

    pub(super) fn bow(&mut self, defs: &Defs, nation: usize) {
        self.turn(defs, nation, Stance::Lord);
        let r = &mut self.city.relations[nation];
        r.regard = r.regard.max(40);
        r.provoked = false;
        r.owed = 0;
    }

    /// The nation behind a raid, if it is one that can be dealt with.
    pub fn foe_of(&self, defs: &Defs, raid: u16) -> Option<usize> {
        let id = self.scenario.raids[raid as usize].nation.as_ref()?;
        defs.partner(id)
    }

    /// Raiders have taken the seat of government.
    pub(crate) fn city_falls(&mut self, defs: &Defs, nation: usize) {
        self.city.yielded = true;
        let name = defs.partners[nation].name.clone();
        self.event(None, EventKind::CityFell { nation: name });
        self.bow(defs, nation);
        let r = &mut self.city.relations[nation];
        r.beaten += 1;
        if r.beaten >= 2 {
            self.city.over = true;
            self.event(None, EventKind::Lost);
        }
        self.rout_raiders();
    }

    /// The last raider is dead or gone.
    pub(crate) fn raid_beaten(&mut self, defs: &Defs) {
        let foe = self.city.foe.take();
        if std::mem::take(&mut self.city.yielded) {
            return;
        }
        if !self.raid_breaks() {
            return self.plundered();
        }
        self.event(None, EventKind::RaidBeaten);
        self.city.raids_met += self.fortunes.fray.bands;
        let Some(i) = foe.map(usize::from) else { return };
        let r = &mut self.city.relations[i];
        r.hurt = (r.hurt + 40).min(80);
        r.provoked = false;
        r.regard = r.regard.max(HOSTILE + 5);
        if r.stance == Stance::Lord {
            self.turn(defs, i, Stance::Rival);
        }
    }

    /// Strength of companies against a nation, and that of the nation.
    pub fn compare(&self, defs: &Defs, nation: usize, aim: Aim, companies: &[u16]) -> (i32, i32) {
        let ours: i32 = companies
            .iter()
            .filter_map(|c| self.company(*c))
            .map(|c| c.men * if c.troop == Troop::Spearmen { 10 } else { 7 } * (50 + c.morale / 2) / 100)
            .sum();
        let theirs = self.might(defs, nation) * 9;
        // A raid is over before the whole army has gathered.
        (ours, if aim == Aim::Conquer { theirs } else { theirs / 2 })
    }

    pub fn odds(&self, defs: &Defs, nation: usize, aim: Aim, companies: &[u16]) -> Odds {
        let (ours, theirs) = self.compare(defs, nation, aim, companies);
        match () {
            _ if ours * 85 > theirs * 100 => Odds::Good,
            _ if ours * 115 > theirs * 100 => Odds::Even,
            _ => Odds::Poor,
        }
    }

    /// Companies that could march today.
    pub fn ready(&self) -> impl Iterator<Item = &Company> {
        self.city
            .companies
            .iter()
            .filter(|c| c.men > 0 && !c.broken && !c.away && c.post.is_none() && c.guests.is_none())
    }

    pub(crate) fn march(&mut self, defs: &Defs, id: &str, aim: Aim, companies: &[u16]) -> Result<(), Rejected> {
        let i = self.nation(defs, id)?;
        let p = &defs.partners[i];
        let r = &self.city.relations[i];
        if r.stance == Stance::Distant || r.stance == Stance::Vassal && !r.revolt {
            return Err(Rejected::NotAvailable);
        }
        if matches!(aim, Aim::Plunder(g) if !p.sells.iter().any(|o| o.good == g)) {
            return Err(Rejected::NotAvailable);
        }
        if self.city.fighting {
            return Err(Rejected::UnderAttack);
        }
        let mut list: Vec<u16> = companies.to_vec();
        list.sort();
        list.dedup();
        if list.is_empty() || !list.iter().all(|c| self.ready().any(|k| k.id == *c)) {
            return Err(Rejected::NoSoldiers);
        }
        let galleys = if self.by_sea(p) { list.len() as i32 } else { 0 };
        if self.city.galleys < galleys {
            return Err(Rejected::NoGalley);
        }
        if self.by_sea(p) && self.date().is_rainy() {
            return Err(Rejected::SeaClosed);
        }
        self.city.galleys -= galleys;
        let due = self.in_months(p.months);
        for c in &list {
            self.parade(defs, *c, true, self.by_sea(p));
            self.city.companies.iter_mut().find(|k| k.id == *c).unwrap().away = true;
        }
        self.city.campaigns.push(Campaign {
            nation: i as u8,
            aim,
            companies: list,
            due,
            home: false,
            galleys,
            loot: 0,
        });
        // Word of the attack goes ahead of it.
        let was = self.city.relations[i].stance;
        self.warm(i, -40);
        self.city.relations[i].provoked = true;
        match was {
            Stance::Friend => {
                self.rumour(i, Stance::Friend, -25);
                self.turn(defs, i, Stance::Rival);
            }
            Stance::Rival => self.rumour(i, Stance::Rival, 8),
            Stance::Vassal => self.rumour(i, Stance::Vassal, -5),
            _ => {}
        }
        Ok(())
    }

    /// The men of a company walk out of the city, or back in.
    pub(super) fn parade(&mut self, defs: &Defs, company: u16, out: bool, sea: bool) {
        let c = self.company(company).unwrap().clone();
        let Some(barracks) = self.buildings.get(c.home).and_then(|b| b.door) else { return };
        let port = self.arsenal(defs).and_then(|id| Some((id, self.buildings.get(id)?.door?)));
        let gate = port.filter(|_| sea);
        let kind = c.troop.walker();
        for n in 0..c.men {
            let (home, from, job) = match (out, gate) {
                (true, None) => (c.home, barracks, Job::Leave),
                (true, Some((id, _))) => (id, barracks, Job::Home),
                (false, None) => (c.home, self.map.land_entry, Job::Home),
                (false, Some((_, door))) => (c.home, door, Job::Home),
            };
            let w = self.spawn(kind, Some(home), from, job);
            self.walkers.get_mut(w).unwrap().wait = n as u16 * 6;
        }
    }

    pub(super) fn arsenal(&self, defs: &Defs) -> Option<Id> {
        self.buildings.iter().find(|(_, b)| matches!(defs.b(b.def).kind, Kind::Shipyard { war: true, .. })).map(|b| b.0)
    }
    /// Armies arrive, there or at home.
    pub(crate) fn campaigns(&mut self, defs: &Defs) {
        for n in (0..self.city.campaigns.len()).rev() {
            if self.city.campaigns[n].due > self.tick {
                continue;
            }
            if self.city.campaigns[n].home {
                let c = self.city.campaigns.remove(n);
                self.come_home(defs, c);
            } else {
                self.battle(defs, n);
            }
        }
    }

    pub(super) fn battle(&mut self, defs: &Defs, n: usize) {
        let c = self.city.campaigns[n].clone();
        let i = c.nation as usize;
        let p = &defs.partners[i];
        let (ours, theirs) = self.compare(defs, i, c.aim, &c.companies);
        let won = ours * (85 + self.rng.below(31) as i32) / 100 > theirs;
        let (light, heavy) = losses(ours, theirs);
        let (us, them) = if won { (light, heavy) } else { (heavy, light) };
        let mut fallen = 0;
        for k in self.city.companies.iter_mut().filter(|k| c.companies.contains(&k.id)) {
            let dead = (k.men * us + 50) / 100;
            k.men -= dead;
            k.morale = if won { (k.morale + 15).min(100) } else { (k.morale - 35).max(5) };
            fallen += dead;
        }
        self.bury(fallen);
        let r = &mut self.city.relations[i];
        r.hurt = (r.hurt + (100 - r.hurt) * them / 100).min(90);
        let mut loot = 0;
        if won {
            match c.aim {
                Aim::Conquer => {
                    self.turn(defs, i, Stance::Vassal);
                    let r = &mut self.city.relations[i];
                    (r.revolt, r.provoked, r.beaten, r.regard) = (false, false, 0, 45);
                    self.city.routes[i].open = true;
                    self.please_king(5);
                }
                Aim::Plunder(g) => {
                    let men: i32 = c.companies.iter().filter_map(|k| self.company(*k)).map(|k| k.men).sum();
                    let most = p.sells.iter().find(|o| o.good == g).map_or(0, |o| o.loads);
                    loot = (4 + men / 4).min(most);
                }
            }
        }
        let galleys = if won { c.galleys } else { c.galleys - c.galleys / 2 };
        let due = self.in_months(p.months);
        let back = &mut self.city.campaigns[n];
        (back.home, back.due, back.galleys, back.loot) = (true, due, galleys, loot);
        self.event(None, EventKind::Battle { nation: p.name.clone(), won, fallen });
    }

    pub(super) fn come_home(&mut self, defs: &Defs, c: Campaign) {
        self.city.galleys += c.galleys;
        if let Aim::Plunder(g) = c.aim {
            self.unload(defs, g, c.loot);
        }
        let sea = self.by_sea(&defs.partners[c.nation as usize]);
        for k in c.companies {
            let Some(at) = self.city.companies.iter().position(|q| q.id == k) else { continue };
            self.city.companies[at].away = false;
            self.city.companies[at].broken = self.city.companies[at].morale < 25;
            self.parade(defs, k, false, sea);
        }
        self.event(None, EventKind::ArmyHome);
    }

    /// Soldiers are citizens: when they die, households lose sons.
    pub(crate) fn bury(&mut self, n: i32) {
        for _ in 0..n {
            let house = self
                .buildings
                .iter()
                .filter_map(|(i, b)| Some((b.house.as_ref()?.people, i)))
                .filter(|h| h.0 > 0)
                .max_by_key(|h| (h.0, std::cmp::Reverse(h.1)));
            let Some((_, h)) = house else { return };
            self.buildings.get_mut(h).unwrap().house.as_mut().unwrap().people -= 1;
            self.city.people -= 1;
            self.city.left += 1;
        }
    }

    /// Keep as many galleys at the mooring as the city has in port.
    pub(crate) fn moor_galleys(&mut self, defs: &Defs) {
        let there: Vec<Id> = self
            .walkers
            .iter()
            .filter(|(_, w)| w.kind == WalkerKind::Galley && matches!(w.job, Job::Moor { .. }))
            .map(|w| w.0)
            .collect();
        let port = self.arsenal(defs);
        let want = if port.is_some() { self.city.galleys.clamp(0, 6) as usize } else { 0 };
        if there.len() > want {
            let mut w = self.walkers.take(there[0]).unwrap();
            let gone = !self.go(&mut w, Job::ShipOut);
            self.walkers.put(there[0], w);
            if gone {
                self.dismiss(defs, there[0]);
            }
        } else if let Some(id) = port.filter(|_| there.len() < want) {
            let b = self.buildings.get(id).unwrap();
            let taken: Vec<Pos> = there
                .iter()
                .filter_map(|w| match self.walkers.get(*w)?.job {
                    Job::Moor { at } => Some(at),
                    _ => None,
                })
                .collect();
            let spot = area(&self.map, b.at, b.size, 9)
                .filter(|p| self.map.is_sailable(*p) && taken.iter().all(|t| t.dist(*p) > 3))
                .filter(|p| dist_to_rect(*p, b.at, b.size) > 1)
                .min_by_key(|p| (dist_to_rect(*p, b.at, b.size), *p));
            if let Some(at) = spot {
                self.spawn(WalkerKind::Galley, None, self.map.sea_entry, Job::Moor { at });
            }
        }
    }
}
