//! Peoples abroad: how they stand to the city, and armies sent among them.
//!
//! The model is that of Zeus: friends, rivals, vassals and overlords, each with
//! a regard for the city that gifts, tribute, kept promises and wars change.
use crate::*;
use serde::{Deserialize, Serialize};

simple_enum!(
    /// How a nation stands to the city. The distant ones only trade.
    Stance {
        Friend = "Friend", Rival = "Rival", Vassal = "Vassal", Lord = "Overlord",
        Distant = "Far away",
    }
);

simple_enum!(
    /// What a nation thinks of the city, in a word. It decides how they trade.
    Esteem {
        Hated = "They hate us", Cold = "Cold towards us", Even = "They neither like nor dislike us",
        Warm = "Well disposed", Dear = "Devoted friends",
    }
);
impl Esteem {
    pub fn of(regard: i32) -> Esteem {
        match regard {
            ..=14 => Esteem::Hated,
            15..=29 => Esteem::Cold,
            30..=59 => Esteem::Even,
            60..=79 => Esteem::Warm,
            _ => Esteem::Dear,
        }
    }
    /// Percent better or worse that they pay and ask, and percent of the usual loads
    /// that they trade in a year.
    pub fn terms(self) -> (i32, i32) {
        match self {
            Esteem::Hated => (-15, 50),
            Esteem::Cold => (-8, 75),
            Esteem::Even => (0, 100),
            Esteem::Warm => (5, 120),
            Esteem::Dear => (10, 150),
        }
    }
}

pub const GIFT: i32 = 200;
/// The least that a gift of goods is worth, in shekels, and the most loads in one.
const GIFT_WORTH: i32 = 240;
const GIFT_LOADS: i32 = 8;
/// What the first gift of a year adds to regard: goods they buy, goods they neither
/// buy nor make, and goods they have enough of. Silver lies between the first two.
const WANTED: i32 = 20;
const STRANGE: i32 = 10;
const OWN_WARES: i32 = 4;
/// Silver that a nation sends on request, for each point of its wealth.
const PURSE: i32 = 100;
/// Percent of friendly nations that send a present in a month.
const PRESENTS: u32 = 4;
/// What the king expects of a gift, and what it does for the governor's favour.
pub const HOMAGE: i32 = 400;
pub const HOMAGE_FAVOUR: i32 = 6;
const HOMAGE_MONTHS: u64 = 6;
/// Regard at which things are granted, or go wrong.
pub const GIVES_FOOD: i32 = 45;
pub const GIVES_GOODS: i32 = 60;
pub const GIVES_AID: i32 = 75;
const PEACE: i32 = 70;
const COLD: i32 = 10;
const HOSTILE: i32 = 25;
const REVOLT: i32 = 12;
/// Loads sent on request.
pub const ASKED_LOADS: i32 = 4;
/// What a granted request costs in regard, and what tribute paid adds to it.
pub const ASKED_GOODS: i32 = 8;
pub const ASKED_SILVER: i32 = 12;
pub const ASKED_AID: i32 = 12;
/// What a demand costs on top of that.
pub const DEMANDED: i32 = 12;
pub const TRIBUTE_PAID: i32 = 6;
/// Soldiers that a friend sends, and the days they stay without a fight.
const GUESTS: i32 = 12;
const GUEST_DAYS: u64 = 160;
/// Men that one galley sinks or drives off before a fleet lands.
const SUNK: i32 = 4;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Relation {
    pub stance: Stance,
    /// 0 hatred, 100 love.
    pub regard: i32,
    /// Gifts in the last year. Each is worth less than the one before.
    pub gifts: i32,
    /// The tick from which another favour may be asked.
    pub ask_after: u64,
    /// Tribute that the city owes them and has not paid.
    pub owed: i32,
    /// How often they have taken the city.
    pub beaten: u8,
    /// Percent of their army that is lost for now.
    pub hurt: i32,
    /// A vassal in revolt.
    pub revolt: bool,
    /// They have been wronged, and will come even in a quiet world.
    pub provoked: bool,
}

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
fn losses(ours: i32, theirs: i32) -> (i32, i32) {
    let (weak, strong) = (ours.min(theirs), ours.max(theirs).max(1));
    (weak * 35 / strong, 40 + weak * 25 / strong)
}

impl World {
    pub fn relation(&self, nation: usize) -> &Relation {
        &self.city.relations[nation]
    }
    /// Whether their merchants come: rivals and rebels send none, nor do friends
    /// who have cooled.
    pub fn trades(&self, nation: usize) -> bool {
        let r = &self.city.relations[nation];
        match r.stance {
            Stance::Rival => false,
            Stance::Vassal => !r.revolt,
            Stance::Friend => r.regard >= COLD,
            Stance::Lord | Stance::Distant => true,
        }
    }
    /// Fighting men they can put in the field now.
    pub fn might(&self, defs: &Defs, nation: usize) -> i32 {
        defs.partners[nation].might * (100 - self.city.relations[nation].hurt) / 100
    }
    fn nation(&self, defs: &Defs, id: &str) -> Result<usize, Rejected> {
        let i = defs.partners.iter().position(|p| p.id == id).ok_or(Rejected::NothingThere)?;
        if self.knows(defs, i) { Ok(i) } else { Err(Rejected::NotAvailable) }
    }
    pub(crate) fn warm(&mut self, nation: usize, by: i32) {
        let r = &mut self.city.relations[nation].regard;
        *r = (*r + by).clamp(0, 100);
    }
    /// Friends hear what is done to friends, and rivals respect a blow to a rival.
    fn rumour(&mut self, nation: usize, among: Stance, by: i32) {
        for i in 0..self.city.relations.len() {
            if i != nation && self.city.relations[i].stance == among {
                self.warm(i, by);
            }
        }
    }
    fn turn(&mut self, defs: &Defs, nation: usize, stance: Stance) {
        let r = &mut self.city.relations[nation];
        if r.stance == stance {
            return;
        }
        r.stance = stance;
        r.revolt = false;
        if stance != Stance::Lord {
            r.owed = 0;
        }
        if stance == Stance::Friend {
            r.provoked = false;
        }
        self.event(None, EventKind::StanceChanged { nation: defs.partners[nation].name.clone(), stance });
    }

    /// How a nation trades with us for what it thinks of us. Those too far away
    /// think nothing, and an overlord looks only at the tribute.
    pub fn terms(&self, nation: usize) -> (i32, i32) {
        let r = &self.city.relations[nation];
        match r.stance {
            Stance::Distant | Stance::Lord => (0, 100),
            _ => Esteem::of(r.regard).terms(),
        }
    }
    /// How many loads of a good make a decent gift, and what the next one would add to
    /// their regard.
    pub fn present(&self, defs: &Defs, nation: usize, good: Good) -> (i32, i32) {
        let price = |p: &Partner| p.buys.iter().find(|o| o.good == good).map(|o| o.price);
        let p = &defs.partners[nation];
        let usual = || defs.partners.iter().filter_map(price).max().unwrap_or(60);
        let loads = (GIFT_WORTH + price(p).unwrap_or_else(usual) - 1) / price(p).unwrap_or_else(usual).max(1);
        let makes = p.sells.iter().any(|o| o.good == good);
        let first = match (price(p), makes) {
            (Some(_), _) => WANTED,
            (None, false) => STRANGE,
            (None, true) => OWN_WARES,
        };
        (loads.clamp(1, GIFT_LOADS), first * (4 - self.city.relations[nation].gifts).max(0) / 4)
    }
    /// What the next gift of silver would add to their regard.
    pub fn silver_gift(&self, nation: usize) -> i32 {
        (14 - 4 * self.city.relations[nation].gifts).max(0)
    }
    pub(crate) fn give_goods(&mut self, defs: &Defs, id: &str, good: Good) -> Result<(), Rejected> {
        let i = self.may_give(defs, id)?;
        let (loads, worth) = self.present(defs, i, good);
        self.take_from_stores(defs, good, loads * LOAD)?;
        self.pleased(defs, i, worth);
        Ok(())
    }
    /// The nation of this name, if it would take one more gift.
    fn may_give(&self, defs: &Defs, id: &str) -> Result<usize, Rejected> {
        let i = self.nation(defs, id)?;
        let r = &self.city.relations[i];
        if r.stance == Stance::Distant {
            Err(Rejected::NotAvailable)
        } else if r.gifts >= 4 {
            Err(Rejected::EnoughGifts)
        } else {
            Ok(i)
        }
    }
    fn pleased(&mut self, defs: &Defs, i: usize, worth: i32) {
        self.city.relations[i].gifts += 1;
        self.warm(i, worth);
        // A colony that broke away can be won back with presents.
        if self.is_colony(i) && self.city.relations[i].regard >= FORGOTTEN {
            self.city.relations[i].revolt = false;
        }
        if self.city.relations[i].stance == Stance::Rival && self.city.relations[i].regard >= PEACE {
            self.turn(defs, i, Stance::Friend);
        }
    }
    pub(crate) fn gift(&mut self, defs: &Defs, id: &str) -> Result<(), Rejected> {
        let i = self.may_give(defs, id)?;
        if self.city.money < GIFT {
            return Err(Rejected::NotEnoughMoney);
        }
        let worth = self.silver_gift(i);
        self.city.money -= GIFT;
        self.city.book(|l| l.tribute -= GIFT);
        self.pleased(defs, i, worth);
        Ok(())
    }

    /// A gift to the king, which makes up for a demand that was missed.
    pub(crate) fn homage(&mut self) -> Result<(), Rejected> {
        if self.tick < self.homage_after {
            return Err(Rejected::EnoughGifts);
        }
        if self.city.money < HOMAGE {
            return Err(Rejected::NotEnoughMoney);
        }
        self.city.money -= HOMAGE;
        self.city.book(|l| l.tribute -= HOMAGE);
        self.city.favour = (self.city.favour + HOMAGE_FAVOUR).min(100);
        self.homage_after = self.tick + HOMAGE_MONTHS * DAYS_PER_MONTH * TICKS_PER_DAY;
        Ok(())
    }
    /// Whether this city answers to a king whose favour counts.
    pub fn has_king(&self) -> bool {
        let s = &self.scenario;
        !s.demands.is_empty() || s.goals.iter().any(|g| g.metric == "favour")
    }

    /// Whether we demand things of this nation. Rivals, and those who do not like us,
    /// are never asked: they yield to force or not at all.
    pub fn demands(&self, nation: usize) -> bool {
        let r = &self.city.relations[nation];
        r.stance == Stance::Rival || Esteem::of(r.regard) < Esteem::Even
    }
    /// The soldiers at home who can stand behind a demand.
    pub fn guard(&self) -> i32 {
        self.city.companies.iter().filter(|c| c.guests.is_none() && !c.away).map(|c| c.men).sum()
    }
    /// Whether this nation has too few men to refuse what we demand.
    pub fn fears_us(&self, defs: &Defs, nation: usize) -> bool {
        self.guard() >= self.might(defs, nation).max(1)
    }
    /// The regard at which they grant what a friend grants at this one.
    pub fn regard_to_grant(&self, nation: usize, regard: i32) -> i32 {
        match self.city.relations[nation].stance {
            // A vassal does as he is told, unless he hates it.
            Stance::Vassal => (regard - 40).max(0),
            _ => regard,
        }
    }
    /// Whether they would grant a favour that needs this much regard, or give in to
    /// a demand for it.
    pub fn grants(&self, defs: &Defs, nation: usize, regard: i32) -> Result<(), Rejected> {
        let r = &self.city.relations[nation];
        let demand = self.demands(nation);
        if r.revolt || matches!(r.stance, Stance::Lord | Stance::Distant) || demand && regard >= GIVES_AID {
            return Err(Rejected::NotAvailable);
        }
        if demand && !self.fears_us(defs, nation) {
            Err(Rejected::Unafraid)
        } else if !demand && r.regard < self.regard_to_grant(nation, regard) {
            Err(Rejected::LowRegard)
        } else if self.tick < r.ask_after {
            Err(Rejected::AskedLately)
        } else {
            Ok(())
        }
    }
    pub(crate) fn ask(&mut self, defs: &Defs, id: &str, good: Good) -> Result<(), Rejected> {
        let i = self.nation(defs, id)?;
        if !defs.partners[i].sells.iter().any(|o| o.good == good) {
            return Err(Rejected::NotAvailable);
        }
        self.grants(defs, i, if good.is_food() { GIVES_FOOD } else { GIVES_GOODS })?;
        if self.unload(defs, good, ASKED_LOADS) == 0 {
            return Err(Rejected::NoRoom);
        }
        self.granted(i, ASKED_GOODS);
        Ok(())
    }
    /// The silver they would send if we asked.
    pub fn purse(&self, defs: &Defs, nation: usize) -> i32 {
        defs.partners[nation].wealth * PURSE
    }
    pub(crate) fn ask_silver(&mut self, defs: &Defs, id: &str) -> Result<(), Rejected> {
        let i = self.nation(defs, id)?;
        self.grants(defs, i, GIVES_GOODS)?;
        let money = self.purse(defs, i);
        self.city.money += money;
        self.city.book(|l| l.tribute += money);
        self.granted(i, ASKED_SILVER);
        Ok(())
    }
    /// What a request costs in regard. A demand costs more.
    pub fn asking_costs(&self, nation: usize, cost: i32) -> i32 {
        if self.demands(nation) { cost + DEMANDED } else { cost }
    }
    /// They gave us something. It costs regard.
    fn granted(&mut self, i: usize, cost: i32) {
        let cost = self.asking_costs(i, cost);
        self.city.relations[i].ask_after = self.tick + TICKS_PER_YEAR;
        self.warm(i, -cost);
    }
    /// Those who like us send something of what they make, unasked.
    fn send_present(&mut self, defs: &Defs, i: usize) {
        let r = &self.city.relations[i];
        let fond = matches!(r.stance, Stance::Friend | Stance::Vassal) && !r.revolt && r.regard >= GIVES_GOODS;
        if !fond || self.rng.below(100) >= PRESENTS {
            return;
        }
        let most = if Esteem::of(r.regard) == Esteem::Dear { 4 } else { 2 };
        // Something at random, or the next thing on their list that we have room for.
        let p = &defs.partners[i];
        let first = self.rng.below(p.sells.len().max(1) as u32) as usize;
        for o in p.sells.iter().cycle().skip(first).take(p.sells.len()) {
            let loads = self.unload(defs, o.good, most);
            if loads > 0 {
                self.event(None, EventKind::PresentCame { nation: p.name.clone(), good: o.good, loads });
                return;
            }
        }
    }
    /// Put loads from abroad into the stores. Returns how many found room.
    pub(crate) fn unload(&mut self, defs: &Defs, good: Good, loads: i32) -> i32 {
        let mut n = 0;
        while n < loads {
            let fits =
                |b: &Building| matches!(defs.b(b.def).kind, Kind::Store { .. }) && self.room(defs, b, good) >= LOAD;
            let Some(id) = self.buildings.iter().find(|(_, b)| fits(b)).map(|b| b.0) else { break };
            self.buildings.get_mut(id).unwrap().stock[good.i()] += LOAD;
            self.city.imported[good.i()] += LOAD;
            n += 1;
        }
        n
    }

    /// Ask for soldiers to help hold the city.
    pub(crate) fn ask_aid(&mut self, defs: &Defs, id: &str) -> Result<(), Rejected> {
        let i = self.nation(defs, id)?;
        if self.city.threats.is_empty() && !self.city.fighting {
            return Err(Rejected::NoDanger);
        }
        self.grants(defs, i, GIVES_AID)?;
        let home = self.buildings.iter().find(|(_, b)| defs.b(b.def).kind == Kind::Barracks).map(|b| b.0);
        let home = home.ok_or(Rejected::NeedsBarracks)?;
        self.city.last_company += 1;
        let id = self.city.last_company;
        self.city.companies.push(Company {
            id,
            troop: Troop::Spearmen,
            home,
            men: GUESTS.min(self.might(defs, i)),
            morale: 100,
            post: None,
            broken: false,
            away: false,
            guests: Some((i as u8, self.tick + GUEST_DAYS * TICKS_PER_DAY)),
        });
        self.city.relations[i].ask_after = self.tick + TICKS_PER_YEAR;
        self.warm(i, -ASKED_AID);
        self.event(None, EventKind::AidCame { nation: defs.partners[i].name.clone() });
        Ok(())
    }

    pub(crate) fn pay_tribute(&mut self, defs: &Defs, id: &str) -> Result<(), Rejected> {
        let i = self.nation(defs, id)?;
        let owed = self.city.relations[i].owed;
        if owed == 0 {
            return Err(Rejected::NothingThere);
        }
        if self.city.money < owed {
            return Err(Rejected::NotEnoughMoney);
        }
        self.city.money -= owed;
        self.city.book(|l| l.tribute -= owed);
        self.city.relations[i].owed = 0;
        self.warm(i, TRIBUTE_PAID);
        Ok(())
    }
    /// Bow to an invader before he comes.
    pub(crate) fn submit(&mut self, defs: &Defs, threat: usize) -> Result<(), Rejected> {
        let t = *self.city.threats.get(threat).ok_or(Rejected::NothingThere)?;
        let i = self.foe_of(defs, t.raid).ok_or(Rejected::NotAvailable)?;
        self.city.threats.remove(threat);
        self.bow(defs, i);
        Ok(())
    }
    fn bow(&mut self, defs: &Defs, nation: usize) {
        self.turn(defs, nation, Stance::Lord);
        let r = &mut self.city.relations[nation];
        r.regard = r.regard.max(40);
        r.provoked = false;
        r.owed = 0;
    }
    /// The nation behind a raid, if it is one that can be dealt with.
    pub fn foe_of(&self, defs: &Defs, raid: u16) -> Option<usize> {
        let id = self.scenario.raids[raid as usize].nation.as_ref()?;
        defs.partners.iter().position(|p| p.id == *id)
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
        for id in self.walkers.ids() {
            let Some(mut w) = self.walkers.take(id) else { continue };
            if w.kind == WalkerKind::Raider {
                w.job = Job::Leave;
                w.path.clear();
            }
            self.walkers.put(id, w);
        }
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
        let due = self.tick + p.months as u64 * DAYS_PER_MONTH * TICKS_PER_DAY;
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
    fn parade(&mut self, defs: &Defs, company: u16, out: bool, sea: bool) {
        let c = self.company(company).unwrap().clone();
        let Some(barracks) = self.buildings.get(c.home).and_then(|b| b.door) else { return };
        let port = self.arsenal(defs).and_then(|id| Some((id, self.buildings.get(id)?.door?)));
        let gate = port.filter(|_| sea);
        let kind = if c.troop == Troop::Spearmen { WalkerKind::Spearman } else { WalkerKind::Archer };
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
    fn arsenal(&self, defs: &Defs) -> Option<Id> {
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
    fn battle(&mut self, defs: &Defs, n: usize) {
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
                    self.city.favour = (self.city.favour + 5).min(100);
                }
                Aim::Plunder(g) => {
                    let men: i32 = c.companies.iter().filter_map(|k| self.company(*k)).map(|k| k.men).sum();
                    let most = p.sells.iter().find(|o| o.good == g).map_or(0, |o| o.loads);
                    loot = (4 + men / 4).min(most);
                }
            }
        }
        let galleys = if won { c.galleys } else { c.galleys - c.galleys / 2 };
        let due = self.tick + p.months as u64 * DAYS_PER_MONTH * TICKS_PER_DAY;
        let back = &mut self.city.campaigns[n];
        (back.home, back.due, back.galleys, back.loot) = (true, due, galleys, loot);
        self.event(None, EventKind::Battle { nation: p.name.clone(), won, fallen });
    }
    fn come_home(&mut self, defs: &Defs, c: Campaign) {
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

    /// Once a month: opinions drift, tribute falls due, and rivals take the field.
    pub(crate) fn affairs(&mut self, defs: &Defs) {
        let date = self.date();
        let soldiers: i32 = self.city.companies.iter().filter(|c| c.guests.is_none()).map(|c| c.men).sum();
        let rich = self.city.money > 8000 || self.city.people > 600;
        for i in 0..defs.partners.len() {
            if !self.knows(defs, i) {
                continue;
            }
            let weak = soldiers * 2 < self.might(defs, i);
            let (lively, colony) = (self.scenario.lively, self.is_colony(i));
            if colony && date.month == 11 {
                self.weigh_colony(i);
            }
            let r = &mut self.city.relations[i];
            r.hurt = (r.hurt - 2).max(0);
            if date.month == 0 {
                r.gifts = 0;
            }
            let rest = match r.stance {
                Stance::Friend => 50,
                Stance::Rival if lively && rich && weak => 0,
                // A wrong is not forgotten until it is avenged, or paid for in gifts.
                Stance::Rival if r.provoked => r.regard,
                Stance::Rival => 35,
                // No one likes to be a vassal, least of all to the weak.
                // A colony goes by how it was treated, once a year.
                Stance::Vassal if colony => r.regard,
                Stance::Vassal if weak => 0,
                Stance::Vassal => 35,
                Stance::Lord | Stance::Distant => r.regard,
            };
            r.regard += (rest - r.regard).signum();
            self.tribute(defs, i, date.month);
            let r = &self.city.relations[i];
            match r.stance {
                Stance::Friend if r.regard < COLD => self.turn(defs, i, Stance::Rival),
                Stance::Vassal if r.regard < REVOLT && !r.revolt => {
                    self.city.relations[i].revolt = true;
                    self.event(None, EventKind::Revolt { nation: defs.partners[i].name.clone() });
                }
                _ => {}
            }
            self.declare(defs, i, date);
            let trading = self.city.routes[i].open && self.city.relations[i].stance == Stance::Friend;
            if (lively || colony || trading) && date.year > 0 {
                self.plead(defs, i, date);
                self.send_present(defs, i);
            }
        }
        let tick = self.tick;
        let quiet = self.city.threats.is_empty() && !self.city.fighting;
        let gone: Vec<u16> = self
            .city
            .companies
            .iter()
            .filter(|c| c.guests.is_some_and(|g| quiet && g.1 <= tick))
            .map(|c| c.id)
            .collect();
        for id in gone {
            let _ = self.disband(defs, id);
        }
    }
    fn tribute(&mut self, defs: &Defs, i: usize, month: u8) {
        let p = &defs.partners[i];
        let r = &mut self.city.relations[i];
        match (r.stance, month) {
            (Stance::Vassal, 0) if !r.revolt => {
                let money = p.wealth * 120;
                self.city.money += money;
                self.city.book(|l| l.tribute += money);
                self.event(None, EventKind::TributePaid { nation: p.name.clone(), money });
            }
            (Stance::Lord, 0) => {
                r.owed += p.wealth * 80;
                let money = r.owed;
                self.event(None, EventKind::TributeDue { nation: p.name.clone(), money });
            }
            // Half a year late: patience is at an end.
            (Stance::Lord, 6) if r.owed > 0 => {
                r.regard = (r.regard - 25).max(0);
                r.provoked |= r.regard < HOSTILE;
            }
            _ => {}
        }
    }
    /// An angry rival, or an overlord who is not paid, raises an army.
    fn declare(&mut self, defs: &Defs, i: usize, date: Date) {
        if self.fortunes.peace {
            return;
        }
        let r = &self.city.relations[i];
        let hostile = matches!(r.stance, Stance::Rival | Stance::Lord) && r.regard < HOSTILE;
        if !hostile || !(r.provoked || self.scenario.lively && date.year >= 2 && r.stance == Stance::Rival) {
            return;
        }
        let chance = if r.provoked { 30 } else { (HOSTILE - r.regard) / 3 };
        let coming = (0..self.city.threats.len()).any(|t| self.foe_of(defs, self.city.threats[t].raid).is_some());
        if coming || self.city.fighting || self.rng.below(100) as i32 >= chance {
            return;
        }
        let p = &defs.partners[i];
        let men = (self.might(defs, i) / 2).min(10 + self.city.people / 40).clamp(6, 48);
        const NOTICE: u32 = 5;
        let when = date.year * 12 + date.month as u32 + NOTICE;
        self.scenario.raids.push(Raid {
            year: when / 12,
            month: (when % 12) as u8,
            from: p.name.clone(),
            men,
            ransom: men * 40,
            text: "They want tribute every year, and mean to have it from the governor's own hand.".into(),
            nation: Some(p.id.clone()),
        });
        let raid = self.scenario.raids.len() as u16 - 1;
        let due = self.tick + NOTICE as u64 * DAYS_PER_MONTH * TICKS_PER_DAY;
        self.city.threats.push(Threat { raid, due });
        self.event(None, EventKind::RaidSeen { from: p.name.clone(), men });
    }
    /// Friends and vassals ask for help now and then; rivals ask without the please.
    fn plead(&mut self, defs: &Defs, i: usize, date: Date) {
        let r = &self.city.relations[i];
        // Where there is peace, a rival has nothing to threaten with.
        let mute =
            matches!(r.stance, Stance::Lord | Stance::Distant) || self.fortunes.peace && r.stance == Stance::Rival;
        if mute || r.revolt || self.rng.below(100) > 1 {
            return;
        }
        let open = |a: &Asked| self.scenario.demands[a.demand as usize].nation.is_some();
        if self.city.asked.iter().any(open) {
            return;
        }
        let p = &defs.partners[i];
        let known: Vec<Good> = p.buys.iter().map(|o| o.good).filter(|g| self.city.made[g.i()] > 0).collect();
        if known.is_empty() {
            return;
        }
        let good = known[self.rng.below(known.len() as u32) as usize];
        let loads = 2 + self.rng.below(4) as i32;
        const MONTHS_GIVEN: u32 = 10;
        let text = if r.stance == Stance::Rival {
            "Send it, or they will come and take it."
        } else {
            "They are in need, and will remember who helped."
        };
        self.scenario.demands.push(Demand {
            year: date.year,
            month: date.month,
            from: p.name.clone(),
            good,
            loads,
            months: MONTHS_GIVEN,
            pay: 0,
            text: text.into(),
            nation: Some(p.id.clone()),
        });
        let due = self.tick + MONTHS_GIVEN as u64 * DAYS_PER_MONTH * TICKS_PER_DAY;
        self.city.asked.push(Asked { demand: self.scenario.demands.len() as u16 - 1, due });
        self.event(None, EventKind::Demanded { from: p.name.clone(), good, loads });
    }
    /// A request from a nation was met, or not. Returns false for any other request.
    pub(crate) fn answered(&mut self, defs: &Defs, demand: &Demand, met: bool) -> bool {
        let Some(id) = &demand.nation else { return false };
        let Some(i) = defs.partners.iter().position(|p| p.id == *id) else { return false };
        self.warm(i, if met { 15 } else { -15 });
        if !met && self.city.relations[i].stance == Stance::Rival {
            self.city.relations[i].provoked = true;
        }
        true
    }

    /// Whether ships go between this nation and the city, and not caravans.
    pub fn by_sea(&self, p: &Partner) -> bool {
        p.sea && !p.ashore.contains(&self.scenario.id)
    }
    /// Where the men of a raid will set foot on our ground.
    pub fn arrival(&self, defs: &Defs, raid: u16) -> Pos {
        let ships = self.foe_of(defs, raid).is_some_and(|i| self.by_sea(&defs.partners[i]));
        self.beach().filter(|_| ships).map_or(self.map.land_entry, |b| b.0)
    }
    /// The nearest beach to the open sea: where to land, and the water before it.
    fn beach(&self) -> Option<(Pos, Pos)> {
        let sea = self.map.flood(self.map.sea_entry, true, |p| self.map.is_sailable(p));
        let land = self.map.flood(self.map.land_entry, true, |p| self.map.is_undefended(p));
        (0..self.map.terrain.len())
            .map(|i| self.map.at(i))
            .filter(|p| self.map.is_open(*p) && land.dist(&self.map, *p).is_some())
            .filter_map(|p| {
                let near = DIRS4.iter().map(|d| p.step(*d)).filter_map(|q| Some((sea.dist(&self.map, q)?, q)));
                near.min_by_key(|n| (n.0, n.1)).map(|(d, q)| (d, p, q))
            })
            .min_by_key(|b| (b.0, b.1))
            .map(|(_, p, q)| (p, q))
    }
    /// Where raiders who came by sea go aboard again.
    pub(crate) fn waiting_ship(&self, w: &Walker) -> Option<Pos> {
        if w.kind != WalkerKind::Raider {
            return None;
        }
        let ship = self.walkers.iter().find(|(_, s)| s.kind == WalkerKind::FoeShip)?.1.tile;
        DIRS4.iter().map(|d| ship.step(*d)).find(|p| self.map.is_open(*p))
    }
    /// An enemy ship makes for the beach with these men aboard.
    pub(crate) fn sail_in(&mut self, nation: u8, men: i32) -> bool {
        let Some((_, water)) = self.beach() else { return false };
        let w = self.spawn(WalkerKind::FoeShip, None, self.map.sea_entry, Job::Moor { at: water });
        let w = self.walkers.get_mut(w).unwrap();
        w.partner = Some(nation);
        w.served = men as u16;
        true
    }
    /// A warship at its mooring.
    pub(crate) fn moored(&mut self, defs: &Defs, w: &mut Walker) -> bool {
        w.wait = 20;
        if w.kind != WalkerKind::FoeShip {
            return true;
        }
        if w.served == 0 {
            return self.raiders() > 0 || self.fortunes.blockade.is_some() || self.go(w, Job::ShipOut);
        }
        // Our galleys meet them first.
        let mut men = w.served as i32;
        w.served = 0;
        if self.city.galleys > 0 {
            let sunk = (self.city.galleys * SUNK).min(men);
            let lost = (0..self.city.galleys).filter(|_| self.rng.below(100) < 20).count() as i32;
            men -= sunk;
            self.city.galleys -= lost;
            self.city.slain += sunk;
            self.fortunes.fray.slain += sunk;
            self.bury(lost * 2);
            self.event(Some(w.tile), EventKind::SeaFight { sunk, lost });
        }
        let _ = defs;
        let Some((land, _)) = self.beach() else { return true };
        self.disembark(land, w.partner, men);
        true
    }
    pub(crate) fn disembark(&mut self, at: Pos, nation: Option<u8>, men: i32) {
        for n in 0..men {
            let w = self.spawn(WalkerKind::Raider, None, at, Job::Raid { target: None, sacked: 0 });
            let w = self.walkers.get_mut(w).unwrap();
            w.arm();
            w.partner = nation;
            w.wait = n as u16 * 8;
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
