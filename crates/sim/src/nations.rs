//! Peoples abroad: how they stand to the city, and armies sent among them.
//!
//! The model is that of Zeus: friends, rivals, vassals and overlords, each with
//! a regard for the city that gifts, tribute, kept promises and wars change.
use crate::*;
use serde::{Deserialize, Serialize};
mod affairs;
mod favours;
mod war;
pub use war::{Aim, Campaign, Odds};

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
const HOMAGE_MONTHS: u32 = 6;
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
        let i = defs.partner(id).ok_or(Rejected::NothingThere)?;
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
}
