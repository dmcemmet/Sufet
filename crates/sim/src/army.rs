//! Soldiers, raiders and walls.
use crate::*;
use serde::{Deserialize, Serialize};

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
        self.city.last_company += 1;
        let id = self.city.last_company;
        self.city.companies.push(Company {
            id,
            troop,
            home,
            men: 0,
            morale: 60,
            post: None,
            broken: false,
            away: false,
            guests: None,
        });
        Ok(())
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
    pub(crate) fn muster(&mut self, defs: &Defs, id: u16, at: Option<Pos>) -> Result<(), Rejected> {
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
        let kind = if c.troop == Troop::Spearmen { WalkerKind::Spearman } else { WalkerKind::Archer };
        for n in men.len()..c.men as usize {
            let w = self.spawn(kind, Some(c.home), door, Job::Stand { at: ranks[n % ranks.len()] });
            let w = self.walkers.get_mut(w).unwrap();
            w.company = Some(id);
            w.arm();
            w.partner = c.guests.map(|g| g.0);
            w.wait = (n - men.len()) as u16 * 6;
        }
        let _ = defs;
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
                let at = self.tick + WARNING as u64 * DAYS_PER_MONTH * TICKS_PER_DAY;
                self.city.threats.push(Threat { raid: i as u16, due: at });
                let kind = EventKind::RaidSeen { from: r.from.clone(), men: r.men };
                self.events.push(Event { tick: self.tick, at: None, kind });
            }
        }
        let pay = self.soldiers() * PAY;
        self.city.money -= pay;
        self.city.book(|l| l.army += pay);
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
        if self.city.money < cost {
            return Err(Rejected::NotEnoughMoney);
        }
        self.city.money -= cost;
        self.city.book(|l| l.army += cost);
        self.city.threats.remove(threat);
        self.event(None, EventKind::RaidBought { from });
        Ok(())
    }

    fn foe(&self, w: &Walker, reach: i32) -> Option<(Id, Pos)> {
        let raider = w.kind == WalkerKind::Raider;
        self.walkers
            .iter()
            .filter(|(_, o)| {
                if raider { o.kind.is_soldier() || o.kind == WalkerKind::Hero } else { o.kind == WalkerKind::Raider }
            })
            .filter(|(_, o)| o.health > 0)
            .map(|(id, o)| ((o.tile.dist(w.tile), id), o.tile))
            .filter(|(k, _)| k.0 <= reach)
            .min_by_key(|(k, _)| *k)
            .map(|((_, id), p)| (id, p))
    }
    pub(crate) fn strike(&mut self, defs: &Defs, w: &mut Walker, foe: Id, at: Pos) {
        let (blow, _, rest) = w.kind.blow();
        let mut blow = blow - 1 + self.rng.below(4) as i16;
        if w.kind == WalkerKind::Archer {
            blow = self.aimed(defs, blow);
        }
        w.wait = rest;
        w.aim = Some(at);
        if w.tile != at {
            let d = ((at.x - w.tile.x).signum(), (at.y - w.tile.y).signum());
            w.facing = DIRS8.iter().position(|e| *e == d).unwrap_or(0) as u8;
        }
        self.wound(defs, foe, blow);
    }
    /// Archers hit harder where a great archer lives.
    fn aimed(&self, defs: &Defs, blow: i16) -> i16 {
        let more: i32 = self.gifts(defs).map(|g| if let Gift::Aim(n) = g { n } else { 0 }).sum();
        (blow as i32 * (100 + more) / 100) as i16
    }
    fn wound(&mut self, defs: &Defs, id: Id, blow: i16) {
        let Some(t) = self.walkers.get_mut(id) else { return };
        t.health -= blow;
        let dead = t.health <= 0;
        if !self.story_wound(defs, id) && dead {
            self.fall(defs, id);
        }
    }
    fn fall(&mut self, defs: &Defs, id: Id) {
        let Some(w) = self.walkers.get(id) else { return };
        let (kind, company, tile, w_nation) = (w.kind, w.company, w.tile, w.partner);
        self.dismiss(defs, id);
        self.event(Some(tile), EventKind::Fell { raider: kind == WalkerKind::Raider });
        if kind == WalkerKind::Raider {
            self.city.slain += 1;
            self.fortunes.fray.slain += 1;
            if self.raid_breaks() {
                self.rout_raiders();
            }
            return;
        }
        if w_nation.is_none() {
            self.bury(1);
        }
        let Some(c) = self.city.companies.iter_mut().find(|c| Some(c.id) == company) else { return };
        c.men -= 1;
        // Guests came to fight, and do.
        c.morale -= if c.guests.is_some() { 0 } else { 4 };
        if c.morale < ROUT && !c.broken {
            c.broken = true;
            let id = c.id;
            self.event(Some(tile), EventKind::Routed);
            let _ = self.muster(defs, id, None);
        }
    }

    /// Too many are dead: the others drop everything and run.
    fn rout_raiders(&mut self) {
        for (_, w) in self.walkers.iter_mut() {
            if w.kind == WalkerKind::Raider && w.job != Job::Leave {
                w.job = Job::Leave;
                w.path.clear();
            }
        }
    }

    /// One step greedily towards a place, over open ground.
    pub(crate) fn close_in(&self, w: &Walker, at: Pos) -> Option<Pos> {
        let far = |p: Pos| (p.x - at.x).abs() as i32 + (p.y - at.y).abs() as i32;
        DIRS8
            .iter()
            .map(|d| w.tile.step(*d))
            .filter(|p| self.map.is_open(*p) && far(*p) < far(w.tile))
            .min_by_key(|p| far(*p))
    }

    /// What a soldier or raider standing on a tile does next. `None` leaves the
    /// walker to go on along its path.
    pub(crate) fn fight(&mut self, defs: &Defs, w: &mut Walker) -> Option<bool> {
        w.aim = None;
        if !w.kind.is_soldier() && w.kind != WalkerKind::Raider {
            return None;
        }
        let reach = w.kind.blow().1;
        match w.job.clone() {
            Job::Stand { at } => {
                if let Some((foe, there)) = self.foe(w, SIGHT) {
                    if there.dist(w.tile) <= reach {
                        self.strike(defs, w, foe, there);
                        return Some(true);
                    }
                    if w.kind == WalkerKind::Spearman
                        && there.dist(at) <= SIGHT
                        && let Some(p) = self.close_in(w, there)
                    {
                        w.path.clear();
                        self.face(w, p);
                        return Some(true);
                    }
                }
                if w.tile == at {
                    w.path.clear();
                    w.wait = 8;
                    return Some(true);
                }
                None
            }
            Job::Raid { target, sacked } => {
                if let Some((foe, there)) = self.foe(w, reach) {
                    self.strike(defs, w, foe, there);
                    return Some(true);
                }
                let b = target.and_then(|t| Some((t, self.buildings.get(t)?)));
                match b {
                    Some((t, b)) if dist_to_rect(w.tile, b.at, b.size) <= 1 => Some(self.sack(defs, w, t, sacked)),
                    Some(_) if !w.path.is_empty() => None,
                    // On the way to a gate, which is no building.
                    None if target.is_none() && !w.path.is_empty() => None,
                    _ => Some(self.seek_plunder(defs, w, sacked)),
                }
            }
            _ => None,
        }
    }

    /// Find the nearest thing worth taking; if walls close the way, a wall.
    fn seek_plunder(&mut self, defs: &Defs, w: &mut Walker, sacked: u8) -> bool {
        let way = self.map.flood(w.tile, true, |p| self.map.is_undefended(p));
        let beside = |b: &Building| {
            ring(b.at, b.size, 1).into_iter().filter_map(|p| Some((way.dist(&self.map, p)?, p))).min_by_key(|d| d.0)
        };
        let worth = |b: &Building| match defs.b(b.def).kind {
            Kind::Decor | Kind::Wall | Kind::Well { .. } | Kind::Shrine { .. } => None,
            _ if b.burning > 0 => None,
            // An army comes for the seat of government.
            Kind::Tax { .. } | Kind::Monument { boon: Boon::Rule(_), .. } if w.partner.is_some() => Some(0),
            Kind::Store { .. } if w.partner.is_some() => Some(24),
            Kind::Store { .. } | Kind::Tax { .. } => Some(0),
            _ if b.house.as_ref().is_some_and(|h| h.people == 0) => None,
            _ if w.partner.is_some() => Some(40),
            _ => Some(12u16),
        };
        // They spread out: a place that others have picked is less tempting.
        let picked = |id: Id| {
            let there = |w: &Walker| matches!(w.job, Job::Raid { target: Some(t), .. } if t == id);
            8 * self.walkers.iter().filter(|(_, w)| there(w)).count() as u16
        };
        let goal = self
            .buildings
            .iter()
            .filter_map(|(id, b)| {
                let (d, p) = beside(b)?;
                Some((worth(b)? + d + picked(id), id, p))
            })
            .min_by_key(|g| (g.0, g.1));
        if let Some((_, id, p)) = goal {
            w.job = Job::Raid { target: Some(id), sacked };
            w.path = way.path(&self.map, p).unwrap_or_default();
            w.wait = 1;
            return true;
        }
        // Shut out: break the nearest gate or wall.
        let wall = self
            .buildings
            .iter()
            .filter(|(_, b)| defs.b(b.def).kind == Kind::Wall)
            .filter_map(|(id, b)| beside(b).map(|(d, p)| (d, Some(id), p, b.at)));
        let gates = (0..self.map.gate.len()).filter(|i| self.map.gate[*i]).filter_map(|i| {
            let g = self.map.at(i);
            ring(g, 1, 1).into_iter().filter_map(|p| Some((way.dist(&self.map, p)?, None, p, g))).min_by_key(|d| d.0)
        });
        let Some((d, id, p, at)) = wall.chain(gates).min_by_key(|b| (b.0, b.3)) else {
            return self.go(w, Job::Leave);
        };
        if d > 0 {
            w.path = way.path(&self.map, p).unwrap_or_default();
            w.job = Job::Raid { target: id, sacked };
            // Gates are no building, so walk there and look again.
            return true;
        }
        self.breach(defs, w, id, at);
        true
    }
    /// Several blows bring down a wall or a gate.
    fn breach(&mut self, defs: &Defs, w: &mut Walker, wall: Option<Id>, at: Pos) {
        w.wait = 30;
        w.aim = Some(at);
        match wall {
            Some(id) => {
                let b = self.buildings.get_mut(id).unwrap();
                b.damage += RISK_FULL / 12;
                if b.damage < RISK_FULL {
                    return;
                }
                self.demolish(defs, id, true);
            }
            None => {
                if self.rng.below(10) > 0 {
                    return;
                }
                let i = self.map.i(at);
                self.map.gate[i] = false;
            }
        }
        self.event(Some(at), EventKind::Breach);
        self.rebuild(defs);
    }

    /// At the door: rob the place, set it alight, and move on.
    fn sack(&mut self, defs: &Defs, w: &mut Walker, id: Id, sacked: u8) -> bool {
        let b = self.buildings.get(id).unwrap();
        if defs.b(b.def).kind == Kind::Wall {
            let at = b.at;
            self.breach(defs, w, Some(id), at);
            return true;
        }
        if w.served == 0 {
            // It takes a while to break in.
            w.served = 1;
            w.wait = 60;
            w.aim = Some(b.at);
            return true;
        }
        w.served = 0;
        let (at, kind) = (b.at, defs.b(b.def).id.clone());
        let seat = matches!(defs.b(b.def).kind, Kind::Tax { .. } | Kind::Monument { boon: Boon::Rule(_), .. });
        let b = self.buildings.get_mut(id).unwrap();
        if w.cargo.is_none()
            && let Some(g) = Good::ALL.iter().max_by_key(|g| b.stock[g.i()] - b.promised[g.i()])
        {
            let n = (b.stock[g.i()] - b.promised[g.i()]).min(LOAD);
            if n > 0 {
                b.stock[g.i()] -= n;
                w.cargo = Some((*g, n));
            }
        }
        if b.burning == 0 {
            b.burning = 24;
            b.workers = 0;
            self.fortunes.fray.sacked += 1;
            self.event(Some(at), EventKind::Sacked { kind });
        }
        if let Some(n) = w.partner.filter(|_| seat) {
            self.city_falls(defs, n as usize);
            return self.go(w, Job::Leave);
        }
        if sacked + 1 >= 2 {
            return self.go(w, Job::Leave);
        }
        w.job = Job::Raid { target: None, sacked: sacked + 1 };
        w.path.clear();
        true
    }

    /// Towers shoot, and a raid ends when nobody is left of it.
    pub(crate) fn defend(&mut self, defs: &Defs) {
        if !self.city.fighting {
            return;
        }
        if self.tick.is_multiple_of(20) {
            for id in self.buildings.ids() {
                let b = self.buildings.get(id).unwrap();
                let Kind::Tower { range } = defs.b(b.def).kind else { continue };
                if !self.staffed(defs, b) {
                    continue;
                }
                let (at, size) = (b.at, b.size);
                let near = self
                    .walkers
                    .iter()
                    .filter(|(_, w)| w.kind == WalkerKind::Raider)
                    .map(|(i, w)| ((dist_to_rect(w.tile, at, size), i), w.tile))
                    .filter(|(k, _)| k.0 <= range)
                    .min_by_key(|(k, _)| *k);
                let shot = near.map(|n| n.1);
                self.buildings.get_mut(id).unwrap().aim = shot;
                if let Some(((_, foe), _)) = near {
                    let blow = 5 + self.rng.below(3) as i16;
                    let blow = self.aimed(defs, blow);
                    self.wound(defs, foe, blow);
                }
            }
        }
        if self.raiders() == 0 {
            self.city.fighting = false;
            for (_, b) in self.buildings.iter_mut() {
                b.aim = None;
            }
            for c in &mut self.city.companies {
                if c.post.is_some() {
                    c.morale = (c.morale + 20).min(100);
                }
            }
            self.raid_beaten(defs);
            self.event(None, EventKind::RaidOver);
        }
    }
}
