//! Soldiers, raiders and walls.
use crate::*;
use serde::{Deserialize, Serialize};
mod battle;

pub const COMPANY: i32 = 16;
pub const MOST_COMPANIES: usize = 6;
/// Companies one barracks can house.
const PER_BARRACKS: usize = 2;
/// Days to train one soldier with every post filled.
const TRAINING: i32 = 5;
const PAY: i32 = 2;
const SIGHT: i32 = 6;
const BOWSHOT: i32 = 5;
/// Morale below which a company runs, and at which it will march again.
const ROUT: i32 = 25;
const RALLY: i32 = 50;
/// Months of warning before a raid.
pub(crate) const WARNING: u32 = 6;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Company {
    pub id: u16,
    pub troop: Troop,
    pub home: Id,
    /// Living soldiers, at the barracks or in the field.
    pub men: i32,
    /// 0 to 100.
    pub morale: i32,
    /// Where they have been sent to stand; `None` at the barracks.
    pub post: Option<Pos>,
    pub broken: bool,
    /// On a campaign abroad.
    pub away: bool,
    /// Soldiers lent by a nation, and the tick until which they stay.
    pub guests: Option<(u8, u64)>,
}

/// An attack written into a scenario.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Raid {
    pub year: u32,
    pub month: u8,
    pub from: String,
    pub men: i32,
    /// Shekels that would send them away; 0 if nothing would.
    pub ransom: i32,
    pub text: String,
    /// The nation that sends them. It wants the city itself, not only plunder.
    #[serde(default)]
    pub nation: Option<String>,
}
/// A raid that has been seen coming.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Threat {
    pub raid: u16,
    pub due: u64,
}

impl Troop {
    /// Who walks the streets for a company of these.
    pub(crate) fn walker(self) -> WalkerKind {
        match self {
            Troop::Spearmen => WalkerKind::Spearman,
            Troop::Archers => WalkerKind::Archer,
        }
    }
}
impl WalkerKind {
    fn health(self) -> i16 {
        match self {
            WalkerKind::Spearman => 34,
            WalkerKind::Archer => 18,
            _ => 24,
        }
    }
    /// Damage of one blow, its reach in tiles, and the ticks before the next.
    fn blow(self) -> (i16, i32, u16) {
        match self {
            WalkerKind::Spearman => (6, 1, 12),
            WalkerKind::Archer => (4, BOWSHOT, 26),
            WalkerKind::Hero => (14, 1, 12),
            WalkerKind::Beast => (9, 1, 16),
            _ => (5, 1, 14),
        }
    }
}

impl Walker {
    pub(crate) fn arm(&mut self) {
        self.health = self.kind.health();
    }
}

impl World {
    /// Raiders in the city, and those still aboard their ships.
    pub fn raiders(&self) -> usize {
        self.walkers
            .iter()
            .map(|(_, w)| match w.kind {
                WalkerKind::Raider => 1,
                WalkerKind::FoeShip => w.served as usize,
                _ => 0,
            })
            .sum()
    }
    /// The city's own soldiers, at home or abroad.
    pub fn soldiers(&self) -> i32 {
        self.own_companies().map(|c| c.men).sum()
    }
    pub(crate) fn own_companies(&self) -> impl Iterator<Item = &Company> {
        self.city.companies.iter().filter(|c| c.guests.is_none())
    }
    pub fn company(&self, id: u16) -> Option<&Company> {
        self.city.companies.iter().find(|c| c.id == id)
    }
    /// Heavy infantry follow the great houses, one company each beyond the first.
    fn captains(&self, defs: &Defs) -> usize {
        1 + self
            .buildings
            .iter()
            .filter(|(_, b)| defs.b(b.def).elite && b.house.as_ref().is_some_and(|h| h.people > 0))
            .count()
    }

    pub(crate) fn raise(&mut self, defs: &Defs, troop: Troop) -> Result<(), Rejected> {
        if self.own_companies().count() >= MOST_COMPANIES {
            return Err(Rejected::EnoughCompanies);
        }
        let spears = self.own_companies().filter(|c| c.troop == Troop::Spearmen).count();
        if troop == Troop::Spearmen && spears >= self.captains(defs) {
            return Err(Rejected::NoCaptain);
        }
        let home = self.buildings.iter().find(|(id, b)| {
            defs.b(b.def).kind == Kind::Barracks
                && self.own_companies().filter(|c| c.home == *id).count() < PER_BARRACKS
        });
        let home = home.ok_or(Rejected::NoBarracks)?.0;
        self.enlist(troop, home, 0);
        Ok(())
    }
    /// A new company with a number of its own.
    pub(crate) fn enlist(&mut self, troop: Troop, home: Id, men: i32) -> &mut Company {
        self.city.last_company += 1;
        let id = self.city.last_company;
        let (post, broken, away, guests) = (None, false, false, None);
        self.city.companies.push(Company { id, troop, home, men, morale: 60, post, broken, away, guests });
        self.city.companies.last_mut().expect("just added")
    }
    pub(crate) fn disband(&mut self, defs: &Defs, id: u16) -> Result<(), Rejected> {
        let i = self.city.companies.iter().position(|c| c.id == id).ok_or(Rejected::NothingThere)?;
        if self.city.companies[i].away {
            return Err(Rejected::OnCampaign);
        }
        self.city.companies.remove(i);
        for w in self.walkers.ids() {
            if self.walkers.get(w).is_some_and(|w| w.company == Some(id)) {
                self.dismiss(defs, w);
            }
        }
        Ok(())
    }

    /// Where each man of a company stands around its standard.
    pub fn ranks(&self, post: Pos) -> Vec<Pos> {
        let reach = self.map.flood(post, true, |p| self.map.is_open(p));
        let mut v: Vec<Pos> = area(&self.map, post, 1, 3)
            .filter(|p| self.map.is_open(*p) && reach.dist(&self.map, *p).is_some_and(|d| d < 8))
            .collect();
        v.sort_by_key(|p| (p.dist(post), p.y, p.x));
        v.truncate(COMPANY as usize);
        v
    }

    /// Send a company to a place, or home.
    pub(crate) fn muster(&mut self, id: u16, at: Option<Pos>) -> Result<(), Rejected> {
        let i = self.city.companies.iter().position(|c| c.id == id).ok_or(Rejected::NothingThere)?;
        let c = self.city.companies[i].clone();
        let men: Vec<Id> = self.walkers.iter().filter(|(_, w)| w.company == Some(id)).map(|w| w.0).collect();
        if c.away {
            return Err(Rejected::OnCampaign);
        }
        let Some(post) = at else {
            self.city.companies[i].post = None;
            for m in men {
                self.redirect(m, Job::Home);
            }
            return Ok(());
        };
        if c.men == 0 {
            return Err(Rejected::NoSoldiers);
        }
        if c.broken {
            return Err(Rejected::Broken);
        }
        let ranks = self.ranks(post);
        let door = self.buildings.get(c.home).and_then(|b| b.door).ok_or(Rejected::NoRoute)?;
        let way = self.map.flood(door, true, |p| self.map.is_open(p));
        if ranks.is_empty() || way.dist(&self.map, post).is_none() {
            return Err(Rejected::NoRoute);
        }
        self.city.companies[i].post = Some(post);
        for (n, m) in men.iter().enumerate() {
            self.redirect(*m, Job::Stand { at: ranks[n % ranks.len()] });
        }
        let kind = c.troop.walker();
        for n in men.len()..c.men as usize {
            let w = self.spawn(kind, Some(c.home), door, Job::Stand { at: ranks[n % ranks.len()] });
            let w = self.walkers.get_mut(w).unwrap();
            w.company = Some(id);
            w.arm();
            w.partner = c.guests.map(|g| g.0);
            w.wait = (n - men.len()) as u16 * 6;
        }
        Ok(())
    }
    /// Change a walker's errand without making it jump between tiles.
    pub(crate) fn redirect(&mut self, id: Id, job: Job) {
        let Some(mut w) = self.walkers.take(id) else { return };
        w.path.clear();
        w.job = job;
        self.walkers.put(id, w);
    }

    /// Train recruits, pay nobody yet, and let spirits recover.
    pub(crate) fn drill(&mut self, defs: &Defs) {
        let limit = self.city.people / 8;
        for id in self.buildings.ids() {
            let b = self.buildings.get(id).unwrap();
            if defs.b(b.def).kind != Kind::Barracks {
                continue;
            }
            let armed = b.stock[Good::Weapons.i()] >= LOAD;
            let soldiers = self.soldiers();
            let place = self.city.companies.iter().position(|c| {
                let here = c.home == id && c.post.is_none() && !c.away && c.guests.is_none();
                here && c.men < COMPANY && (armed || c.troop == Troop::Archers)
            });
            let Some(i) = place.filter(|_| soldiers < limit) else { continue };
            let b = self.buildings.get_mut(id).unwrap();
            b.progress += b.workers;
            if b.progress < TRAINING * defs.b(b.def).workers {
                continue;
            }
            b.progress = 0;
            if self.city.companies[i].troop == Troop::Spearmen {
                b.stock[Good::Weapons.i()] -= LOAD;
                self.city.used[Good::Weapons.i()] += LOAD;
            }
            self.city.companies[i].men += 1;
            if self.city.companies[i].men == COMPANY {
                let at = b.at;
                self.event(Some(at), EventKind::CompanyReady);
            }
        }
        for c in &mut self.city.companies {
            if c.post.is_none() && !c.away {
                c.morale = (c.morale + 1).min(80.max(c.morale));
                c.broken &= c.morale < RALLY;
            }
        }
    }
    /// Units of weapons a barracks still wants.
    pub(crate) fn arms_wanted(&self, id: Id) -> i32 {
        let men: i32 =
            self.own_companies().filter(|c| c.home == id && c.troop == Troop::Spearmen).map(|c| COMPANY - c.men).sum();
        men * LOAD
    }

    /// Warnings, wages and landings, once a month.
    pub(crate) fn watch_borders(&mut self) {
        let d = self.date();
        let now = d.year * 12 + d.month as u32;
        for (i, r) in self.scenario.raids.iter().enumerate() {
            let due = r.year * 12 + r.month as u32;
            if due == now + WARNING {
                let at = self.in_months(WARNING);
                self.city.threats.push(Threat { raid: i as u16, due: at });
                let kind = EventKind::RaidSeen { from: r.from.clone(), men: r.men };
                self.events.push(Event { tick: self.tick, at: None, kind });
            }
        }
        let pay = self.soldiers() * PAY;
        self.lose(pay, |l| l.army += pay);
    }
    pub(crate) fn landings(&mut self, defs: &Defs) {
        let tick = self.tick;
        let here: Vec<Threat> = self.city.threats.iter().filter(|t| t.due <= tick).copied().collect();
        self.city.threats.retain(|t| t.due > tick);
        for t in here {
            let r = &self.scenario.raids[t.raid as usize];
            let (men, from) = ((r.men * self.city.level_now.raiders() / 100).max(1), r.from.clone());
            let at = self.map.land_entry;
            let foe = self.foe_of(defs, t.raid).map(|i| i as u8);
            self.city.foe = foe;
            let by_sea = foe.filter(|i| self.by_sea(&defs.partners[*i as usize]));
            if !by_sea.is_some_and(|i| self.sail_in(i, men)) {
                self.disembark(at, foe, men);
            }
            // A second band may come while the first is still here.
            if !self.city.fighting {
                self.fortunes.fray = Fray::default();
            }
            self.fortunes.fray.men += men;
            self.fortunes.fray.bands += 1;
            self.city.fighting = true;
            self.event(Some(at), EventKind::RaidLanded { from });
        }
    }
    pub(crate) fn pay_ransom(&mut self, threat: usize) -> Result<(), Rejected> {
        let t = *self.city.threats.get(threat).ok_or(Rejected::NothingThere)?;
        let r = &self.scenario.raids[t.raid as usize];
        let (cost, from) = (r.ransom, r.from.clone());
        if cost == 0 {
            return Err(Rejected::NotAvailable);
        }
        self.pay(cost, |l| l.army += cost)?;
        self.city.threats.remove(threat);
        self.event(None, EventKind::RaidBought { from });
        Ok(())
    }
}
