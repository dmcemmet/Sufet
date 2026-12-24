//! What a city does beyond its own walls and for its own name: colonies,
//! voyages of discovery, games abroad, and the score of it all.
use crate::*;
use serde::{Deserialize, Serialize};

simple_enum!(
    /// How hard the world is on a city.
    Level { Gentle = "Gentle", Fair = "Fair", Stern = "Stern", Cruel = "Cruel" }
);
impl Level {
    /// Percent of the usual fire, decay, crime and fever.
    pub fn risk(self) -> i32 {
        [50, 100, 130, 160][self.i()]
    }
    /// Percent of the usual silver at the start.
    pub fn purse(self) -> i32 {
        [130, 100, 85, 70][self.i()]
    }
    /// Percent of the usual price for what the city sells.
    pub fn price(self) -> i32 {
        [110, 100, 95, 90][self.i()]
    }
    /// Percent of the usual number of raiders.
    pub fn raiders(self) -> i32 {
        [70, 100, 130, 160][self.i()]
    }
    /// What the people think before the governor has done anything.
    pub fn mood(self) -> i32 {
        [6, 0, -3, -6][self.i()]
    }
    /// Chance of an earthquake each month, in a thousand.
    pub fn quakes(self) -> u32 {
        [0, 4, 6, 9][self.i()]
    }
    /// Percent of the score that counts.
    pub fn worth(self) -> i32 {
        [70, 100, 140, 180][self.i()]
    }
    pub fn text(self) -> &'static str {
        match self {
            Level::Gentle => "More silver, few raiders, half the fires and no earthquakes. Seven tenths of the score.",
            Level::Fair => "The world as it was meant to be.",
            Level::Stern => "Less silver, more raiders and a third more misfortune. Four tenths more score.",
            Level::Cruel => "Little silver, great raids and a hard people to please. Four fifths more score.",
        }
    }
}

simple_enum!(
    /// What a city can send to the games.
    Art { Wrestling = "Wrestling", Song = "Song" }
);

/// A ship that is away on a venture: an index into `Defs::ventures`.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Voyage {
    pub venture: u8,
    pub due: u64,
    /// Sailing with a war galley beside it.
    pub escort: bool,
}
/// A champion entered for the next games.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Entry {
    pub art: Art,
    pub trained: bool,
}

/// Regard below which a colony feels forgotten.
pub const FORGOTTEN: i32 = 30;
/// Silver to send a champion, and to have him trained as well.
pub const FARE: i32 = 100;
pub const TRAINING: i32 = 300;
/// Entries close, and the games are held, at the turn of this month.
const GAMES_MONTH: u8 = 6;
const CALL_MONTH: u8 = 2;
/// Percent of returning ships that found nothing worth the voyage.
const EMPTY_HANDED: u32 = 20;
const YEARS_EXPECTED: i32 = 12;

impl World {
    /// Silver and hardship to suit a level. Before the first tick it also sets
    /// the purse; later it only changes what is still to come.
    pub(crate) fn set_level(&mut self, defs: &Defs, level: Level) {
        if self.tick == 0 {
            let usual = if self.scenario.money > 0 { self.scenario.money } else { defs.rules.start_money };
            let purse = usual * level.purse() / 100;
            self.city.money += purse - self.city.start_money;
            self.city.start_money = purse;
            self.city.easiest = level;
        }
        self.city.level_now = level;
        self.city.easiest = self.city.easiest.min(level);
    }
    pub fn is_colony(&self, nation: usize) -> bool {
        self.city.colonies.contains(&(nation as u8))
    }
    /// What the two cities are to each other, in a word.
    pub fn bond(&self, nation: usize) -> &'static str {
        let r = &self.city.relations[nation];
        match r.stance {
            Stance::Vassal if self.is_colony(nation) && r.revolt => "Lost colony",
            Stance::Vassal if self.is_colony(nation) => "Colony",
            Stance::Friend if self.is_colony(nation) => "Sister city",
            s => s.label(),
        }
    }
    /// A city the player ruled in an earlier mission, and what it thinks of the player.
    pub fn inherit(&mut self, defs: &Defs, id: &str, regard: i32) {
        let Some(i) = defs.partners.iter().position(|p| p.id == id && p.colony) else { return };
        self.adopt(i, Stance::Friend, regard);
    }
    fn adopt(&mut self, nation: usize, stance: Stance, regard: i32) {
        if !self.is_colony(nation) {
            self.city.colonies.push(nation as u8);
        }
        self.city.routes[nation].open = true;
        let r = &mut self.city.relations[nation];
        (r.stance, r.regard, r.revolt) = (stance, regard.clamp(0, 100), false);
    }

    /// Whether this is an age for a venture, and it has not been done or begun.
    pub fn can_venture(&self, defs: &Defs, i: usize) -> bool {
        let v = &defs.ventures[i];
        let begun = self.city.voyages.iter().any(|y| y.venture as usize == i);
        let settled = match &v.prize {
            Prize::Colony(id) => defs.partners.iter().position(|p| p.id == *id).is_none_or(|p| self.knows(defs, p)),
            Prize::Find { .. } => self.city.explored.contains(&(i as u8)),
        };
        (v.until..=v.since).contains(&self.year()) && !begun && !settled && self.scenario.id != v.not_from
    }
    /// Percent of such ships that are never heard of again.
    pub fn danger(&self, defs: &Defs, i: usize, escort: bool) -> i32 {
        let mut n = defs.ventures[i].risk;
        if self.blessed(God::Melqart) {
            n = n * 3 / 4;
        }
        if escort { n / 2 } else { n }
    }
    pub(crate) fn set_out(&mut self, defs: &Defs, id: &str, escort: bool) -> Result<(), Rejected> {
        let i = defs.ventures.iter().position(|v| v.id == id).ok_or(Rejected::NothingThere)?;
        let v = &defs.ventures[i];
        if !self.can_venture(defs, i) {
            return Err(Rejected::NotAvailable);
        }
        if self.city.ships == 0 {
            return Err(Rejected::NoShip);
        }
        if escort && self.city.galleys == 0 {
            return Err(Rejected::NoGalley);
        }
        if self.date().is_rainy() {
            return Err(Rejected::SeaClosed);
        }
        if self.port_closed() {
            return Err(Rejected::PortClosed);
        }
        if self.city.people < v.people * 4 {
            return Err(Rejected::TooFewPeople);
        }
        if self.city.money < v.money {
            return Err(Rejected::NotEnoughMoney);
        }
        if v.goods.iter().any(|(g, n)| self.unpromised(defs, *g) < n * LOAD) {
            return Err(Rejected::NotEnoughGoods);
        }
        for (g, n) in &v.goods {
            self.take_from_stores(defs, *g, n * LOAD)?;
        }
        self.spend(v.money);
        self.bury(v.people);
        self.city.ships -= 1;
        self.city.galleys -= escort as i32;
        let due = self.tick + v.months as u64 * DAYS_PER_MONTH * TICKS_PER_DAY;
        self.city.voyages.push(Voyage { venture: i as u8, due, escort });
        // Anyone on the shore can watch the sail grow small.
        let port =
            self.buildings.iter().find(|(_, b)| matches!(defs.b(b.def).kind, Kind::Shipyard { .. } | Kind::Dock));
        if let Some(at) = port.and_then(|p| self.berth(p.0)) {
            self.spawn(WalkerKind::OwnShip, None, at, Job::ShipOut);
        }
        Ok(())
    }
    /// Ships arrive, or do not.
    pub(crate) fn landfalls(&mut self, defs: &Defs) {
        let (tick, mut back) = (self.tick, vec![]);
        self.city.voyages.retain(|v| {
            let due = v.due <= tick;
            if due {
                back.push(*v);
            }
            !due
        });
        for y in back {
            let v = &defs.ventures[y.venture as usize];
            let (danger, roll) = (self.danger(defs, y.venture as usize, y.escort) as u32, self.rng.below(100));
            let name = v.name.clone();
            if roll < danger {
                self.event(None, EventKind::VoyageLost { name });
                continue;
            }
            self.city.galleys += y.escort as i32;
            match &v.prize {
                // The ship stays with the settlers.
                Prize::Colony(id) => {
                    let i = defs.partners.iter().position(|p| p.id == *id).expect("checked on load");
                    self.adopt(i, Stance::Vassal, 70);
                    self.city.renown += 12;
                    self.event(None, EventKind::ColonyFounded { nation: defs.partners[i].name.clone() });
                }
                Prize::Find { money, goods, renown } => {
                    self.city.ships += 1;
                    self.city.explored.push(y.venture);
                    if roll < danger + EMPTY_HANDED {
                        self.city.renown += renown / 3;
                        self.event(None, EventKind::VoyageVain { name });
                        continue;
                    }
                    self.city.renown += renown;
                    self.city.money += money;
                    self.city.book(|l| l.exports += money);
                    for (g, n) in goods {
                        self.unload(defs, *g, *n);
                    }
                    self.event(None, EventKind::VoyageHome { name, money: *money });
                }
            }
        }
    }
    /// Each December a colony weighs how it was treated: trade, gifts and
    /// answered prayers against silence.
    pub(crate) fn weigh_colony(&mut self, nation: usize) {
        let kept = self.city.routes[nation].traded.iter().sum::<i32>() > 0 || self.city.relations[nation].gifts > 0;
        self.warm(nation, if kept { 8 } else { -14 });
    }

    /// Whether this is a year of games.
    pub fn games_year(&self) -> bool {
        self.date().year % 2 == 1
    }
    /// Whether heralds have called and entries are still open.
    pub fn games_open(&self) -> bool {
        self.games_year() && (CALL_MONTH..GAMES_MONTH).contains(&self.date().month)
    }
    /// Percent chance of the first prize. None if nobody could be sent.
    pub fn games_chance(&self, defs: &Defs, art: Art, trained: bool) -> Option<i32> {
        let (walker, service) = match art {
            Art::Wrestling => (WalkerKind::Athlete, Service::Games),
            Art::Song => (WalkerKind::Musician, Service::Music),
        };
        let halls = self
            .buildings
            .iter()
            .filter(|(_, b)| matches!(defs.b(b.def).kind, Kind::Service { walker: w, .. } if w == walker))
            .filter(|(_, b)| self.staffed(defs, b))
            .count() as i32;
        if halls == 0 {
            return None;
        }
        let homes = || self.buildings.iter().filter_map(|(_, b)| b.house.as_ref()).filter(|h| h.people > 0);
        let reached = homes().filter(|h| h.services[service.i()] > 0).count() as i32;
        let keen = reached * 100 / (homes().count() as i32).max(1);
        Some((10 + halls.min(4) * 7 + keen / 5 + trained as i32 * 20).min(80))
    }
    pub(crate) fn compete(&mut self, defs: &Defs, art: Art, trained: bool) -> Result<(), Rejected> {
        if !self.games_open() || self.city.champion.is_some() {
            return Err(Rejected::NoGames);
        }
        if self.games_chance(defs, art, trained).is_none() {
            return Err(Rejected::NoChampion);
        }
        let cost = FARE + trained as i32 * TRAINING;
        if self.city.money < cost {
            return Err(Rejected::NotEnoughMoney);
        }
        self.spend(cost);
        self.city.champion = Some(Entry { art, trained });
        Ok(())
    }
    /// The heralds call in spring; the games are held at midsummer.
    pub(crate) fn games(&mut self, defs: &Defs) {
        if !self.games_year() {
            return;
        }
        let month = self.date().month;
        if month == CALL_MONTH && self.city.people >= 200 {
            self.event(None, EventKind::GamesCalled);
        }
        if month != GAMES_MONTH {
            return;
        }
        let Some(e) = self.city.champion.take() else { return };
        let chance = self.games_chance(defs, e.art, e.trained).unwrap_or(0) as u32;
        let roll = self.rng.below(100);
        let place = if roll < chance {
            1
        } else if roll < chance + 25 {
            2
        } else {
            0
        };
        match place {
            1 => {
                self.city.games_won += 1;
                self.city.renown += 10;
                self.city.favour = (self.city.favour + 6).min(100);
                self.city.feast_until = self.city.feast_until.max(self.tick + TICKS_PER_YEAR / 4);
                for i in 0..defs.partners.len() {
                    if self.knows(defs, i) && self.city.relations[i].stance != Stance::Distant {
                        self.warm(i, 5);
                    }
                }
            }
            2 => self.city.renown += 3,
            _ => {}
        }
        self.event(None, EventKind::GamesHeld { art: e.art, place });
    }

    /// The ground shakes. What masons have kept sound stays up.
    pub(crate) fn quake(&mut self, defs: &Defs) {
        let calm = self.date().year < 2 || self.city.quiet_until > self.tick;
        if calm || self.rng.below(1000) >= self.city.level_now.quakes() {
            return;
        }
        self.shake(defs);
    }
    pub fn shake(&mut self, defs: &Defs) {
        self.city.quiet_until = self.tick + 4 * TICKS_PER_YEAR;
        for (_, b) in self.buildings.iter_mut() {
            if defs.b(b.def).damage > 0 {
                b.damage += 200 + self.rng.below(500) as i32;
            }
        }
        self.event(None, EventKind::Quake);
    }

    /// What the city is worth, line by line. The last line is the level's share.
    pub fn score(&self, defs: &Defs) -> Vec<(&'static str, i32)> {
        let c = &self.city;
        let works = self.buildings.iter().filter(|(_, b)| self.finished(defs, b)).count() as i32;
        let years = (self.city.won_at.unwrap_or(self.tick) / TICKS_PER_YEAR) as i32;
        let mut v = vec![
            ("People", c.people),
            ("Silver", (c.money / 10).clamp(0, 2000)),
            ("Mood", c.mood.max(0) * 5),
            ("Renown", c.renown.max(0) * 10),
            ("Great works", works * 250),
            ("Colonies", c.colonies.len() as i32 * 150),
            ("Swiftness", (YEARS_EXPECTED - years).max(0) * 60 * self.city.won as i32),
        ];
        let sum: i32 = v.iter().map(|l| l.1).sum();
        v.push(("Difficulty", sum * (c.easiest.worth() - 100) / 100));
        v
    }
    pub fn total_score(&self, defs: &Defs) -> i32 {
        self.score(defs).iter().map(|l| l.1).sum()
    }
}
