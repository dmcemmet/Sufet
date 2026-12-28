//! The only way to change a city from outside.
use crate::*;
use serde::{Deserialize, Serialize};
mod buildings;
mod layout;
mod rejected;
mod sites;
pub use layout::Plan;
pub(crate) use layout::Undo;
pub use rejected::Rejected;

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub enum Command {
    /// Lay road along the shortest free route.
    Road {
        from: Pos,
        to: Pos,
    },
    /// A road on piles, straight from one shore to the other. Without a direction it
    /// takes the shortest way over from there.
    Bridge {
        from: Pos,
        to: Pos,
    },
    Build {
        kind: String,
        at: Pos,
    },
    /// Fill a rectangle with as many as fit.
    Fill {
        kind: String,
        from: Pos,
        to: Pos,
    },
    /// Line roads with trees and statues.
    Avenue {
        from: Pos,
        to: Pos,
    },
    Clear {
        from: Pos,
        to: Pos,
    },
    /// Place or remove a gatepost on a road tile.
    Gatepost {
        at: Pos,
    },
    Tax {
        rate: i32,
    },
    /// Move a sector to a place in the queue for workers (0 is first).
    Priority {
        sector: Sector,
        rank: usize,
    },
    Order {
        at: Pos,
        good: Good,
        order: Order,
    },
    /// How many units of a good a store may take in at most. None is as many as fit.
    Most {
        at: Pos,
        good: Good,
        units: Option<i32>,
    },
    /// The same order for all that a store can hold.
    OrderAll {
        at: Pos,
        order: Order,
    },
    /// Shut a workplace, or open it again. Its workers look for other posts.
    Close {
        at: Pos,
        closed: bool,
    },
    /// Shekels a year for ten workers.
    Wage {
        rate: i32,
    },
    Trade {
        good: Good,
        mode: Trade,
        level: i32,
    },
    /// The same as a person says it: so much a year, or as much as there are
    /// takers for.
    Deal {
        good: Good,
        mode: Trade,
        yearly: Option<i32>,
    },
    /// Send the goods asked for in one of the open demands.
    Send {
        demand: usize,
    },
    /// Open a trade route to a partner.
    Route {
        partner: String,
    },
    /// Put one of the city's own ships on a route, or take one off.
    Ship {
        partner: String,
        add: bool,
    },
    Feast {
        god: God,
        #[serde(default = "common")]
        scale: Scale,
    },
    /// Send a ship to found a colony or to look for something.
    Venture {
        id: String,
        escort: bool,
    },
    /// Send a champion to the games at Tyre.
    Compete {
        art: Art,
        trained: bool,
    },
    Level {
        level: Level,
    },
    Raise {
        troop: Troop,
    },
    Disband {
        company: u16,
    },
    /// Send a company to stand somewhere, or home.
    Muster {
        company: u16,
        at: Option<Pos>,
    },
    /// Send silver to the king of this mission.
    Homage,
    /// Take the loan on offer, or turn it down.
    Borrow {
        take: bool,
    },
    /// Pay back all that is owed.
    Repay,
    /// Send silver to a nation.
    Gift {
        nation: String,
    },
    /// Send goods to a nation: as many loads as make a decent gift.
    Present {
        nation: String,
        good: Good,
    },
    /// Ask a nation for silver.
    AskSilver {
        nation: String,
    },
    /// Ask a nation for goods, or for soldiers.
    Ask {
        nation: String,
        good: Good,
    },
    Aid {
        nation: String,
    },
    /// Pay what is owed to an overlord.
    Tribute {
        nation: String,
    },
    /// Send companies abroad.
    March {
        nation: String,
        aim: Aim,
        companies: Vec<u16>,
    },
    /// Bow to an army before it comes.
    Submit {
        threat: usize,
    },
    /// Buy off a threatened raid.
    Ransom {
        threat: usize,
    },
    /// Pay the ships before the harbour to go away.
    Toll,
    /// Call a hero to live in the city.
    CallHero {
        hero: String,
    },
    /// Send a hero on one of the scenario's quests.
    Quest {
        quest: usize,
    },
    Undo,
}

fn common() -> Scale {
    Scale::Common
}

impl World {
    pub fn apply(&mut self, defs: &Defs, cmd: &Command) -> Result<(), Rejected> {
        if self.city.over {
            return Err(Rejected::CityIsOver);
        }
        match cmd {
            Command::Road { .. }
            | Command::Avenue { .. }
            | Command::Bridge { .. }
            | Command::Build { .. }
            | Command::Fill { .. }
            | Command::Clear { .. }
            | Command::Gatepost { .. } => self.lay_out(defs, cmd),
            Command::Tax { rate } => {
                if !(0..=25).contains(rate) {
                    return Err(Rejected::BadValue);
                }
                self.city.tax_rate = *rate;
                Ok(())
            }
            Command::Priority { sector, rank } => {
                if *rank >= Sector::N {
                    return Err(Rejected::BadValue);
                }
                self.city.priorities.retain(|s| s != sector);
                self.city.priorities.insert(*rank, *sector);
                Ok(())
            }
            Command::Order { at, good, order } => {
                let id = self.map.building_at(*at).ok_or(Rejected::NothingThere)?;
                self.buildings.get_mut(id).ok_or(Rejected::NothingThere)?.orders[good.i()] = *order;
                Ok(())
            }
            Command::Most { at, good, units } => {
                let id = self.map.building_at(*at).ok_or(Rejected::NothingThere)?;
                let b = self.buildings.get_mut(id).ok_or(Rejected::NothingThere)?;
                match (&defs.b(b.def).kind, *units) {
                    (Kind::Store { food, .. }, _) if *food != good.is_food() => return Err(Rejected::BadValue),
                    (Kind::Store { capacity, .. }, Some(n)) if n < *capacity => {
                        if n <= 0 {
                            return Err(Rejected::BadValue);
                        }
                        b.most.insert(*good, n);
                    }
                    (Kind::Store { .. }, _) => _ = b.most.remove(good),
                    _ => return Err(Rejected::NothingThere),
                }
                Ok(())
            }
            Command::OrderAll { at, order } => {
                let id = self.map.building_at(*at).ok_or(Rejected::NothingThere)?;
                let b = self.buildings.get_mut(id).ok_or(Rejected::NothingThere)?;
                let Kind::Store { food, .. } = defs.b(b.def).kind else { return Err(Rejected::NothingThere) };
                Good::ALL.iter().filter(|g| g.is_food() == food).for_each(|g| b.orders[g.i()] = *order);
                Ok(())
            }
            Command::Close { at, closed } => self.close(defs, *at, *closed),
            Command::Wage { rate } => {
                if !(0..=120).contains(rate) {
                    return Err(Rejected::BadValue);
                }
                self.city.wage = *rate;
                Ok(())
            }
            Command::Trade { good, mode, level } => {
                if *level < 0 {
                    return Err(Rejected::BadValue);
                }
                self.city.trade[good.i()] = *mode;
                self.city.level[good.i()] = *level;
                self.city.yearly.remove(good);
                Ok(())
            }
            Command::Deal { good, mode, yearly } => {
                if yearly.is_some_and(|n| n < 0) {
                    return Err(Rejected::BadValue);
                }
                self.deal(*good, *mode, *yearly);
                Ok(())
            }
            Command::Send { demand } => self.send(defs, *demand),
            Command::Route { partner } => self.open_route(defs, partner),
            Command::Ship { partner, add } => self.assign_ship(defs, partner, *add),
            Command::Feast { god, scale } => self.feast(defs, *god, *scale),
            Command::Venture { id, escort } => self.set_out(defs, id, *escort),
            Command::Compete { art, trained } => self.compete(defs, *art, *trained),
            Command::Level { level } => {
                self.set_level(defs, *level);
                Ok(())
            }
            Command::Raise { troop } => self.raise(defs, *troop),
            Command::Disband { company } => self.disband(defs, *company),
            Command::Muster { company, at } => self.muster(*company, *at),
            Command::Homage => self.homage(),
            Command::Borrow { take } => self.answer_loan(*take),
            Command::Repay => self.repay(),
            Command::Gift { nation } => self.gift(defs, nation),
            Command::Present { nation, good } => self.give_goods(defs, nation, *good),
            Command::AskSilver { nation } => self.ask_silver(defs, nation),
            Command::Ask { nation, good } => self.ask(defs, nation, *good),
            Command::Aid { nation } => self.ask_aid(defs, nation),
            Command::Tribute { nation } => self.pay_tribute(defs, nation),
            Command::March { nation, aim, companies } => self.march(defs, nation, *aim, companies),
            Command::Submit { threat } => self.submit(defs, *threat),
            Command::Ransom { threat } => self.pay_ransom(*threat),
            Command::Toll => self.pay_toll(),
            Command::CallHero { hero } => self.call_hero(defs, hero),
            Command::Quest { quest } => self.send_hero(defs, *quest),
            Command::Undo => self.take_back(defs),
        }
    }

    /// Send the workers home, or call them back.
    fn close(&mut self, defs: &Defs, at: Pos, closed: bool) -> Result<(), Rejected> {
        let id = self.map.building_at(at).ok_or(Rejected::NothingThere)?;
        let b = self.buildings.get(id).ok_or(Rejected::NothingThere)?;
        if defs.b(b.def).workers == 0 || self.finished(defs, b) {
            return Err(Rejected::NothingThere);
        }
        self.buildings.get_mut(id).unwrap().closed = closed;
        Ok(())
    }
    /// Give a king what he asked for.
    fn send(&mut self, defs: &Defs, demand: usize) -> Result<(), Rejected> {
        let asked = *self.city.asked.get(demand).ok_or(Rejected::NothingThere)?;
        let d = self.scenario.demands[asked.demand as usize].clone();
        self.take_from_stores(defs, d.good, d.loads * LOAD)?;
        self.gain(d.pay, |l| l.exports += d.pay);
        if !self.answered(defs, &d, true) {
            self.please_king(12);
        }
        self.city.asked.remove(demand);
        self.event(None, EventKind::DemandMet { from: d.from });
        Ok(())
    }
}
