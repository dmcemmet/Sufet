//! What a city is made of: houses, buildings, its books and its standing.
use super::*;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct House {
    pub tier: u8,
    pub people: i32,
    /// Settlers walking here now.
    pub incoming: i32,
    /// Days until each service is forgotten.
    #[serde(with = "crate::saves::list")]
    pub services: [u8; Service::N],
    #[serde(with = "crate::saves::list")]
    pub stock: Goods,
    /// Fractions of a unit eaten or used, in 1/192.
    pub eaten: i32,
    pub used: i32,
    #[serde(default, deserialize_with = "crate::saves::list::later")]
    pub worn: i32,
    pub good_days: u8,
    pub bad_days: u8,
    /// Hundredths of a shekel waiting for the clerk.
    pub tax_due: i32,
    pub crime: i32,
    pub sickness: i32,
    /// Days for which this household still lies ill.
    #[serde(default, deserialize_with = "crate::saves::list::later")]
    pub ill: u8,
    pub hungry: bool,
    /// How this household feels, from -100 to 100.
    pub mood: i32,
}

impl House {
    /// How many kinds of culture have visited lately.
    pub fn culture(&self) -> usize {
        Service::CULTURE.iter().filter(|s| self.services[s.i()] > 0).count()
    }
}

/// What the dock does with one good.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Trade {
    #[default]
    None,
    Export,
    Import,
}

/// What a store does with one good.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Order {
    #[default]
    Accept,
    Refuse,
    /// Send a donkey to bring this good from other stores.
    Fetch,
    Empty,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Building {
    pub def: u16,
    pub at: Pos,
    pub size: i16,
    pub built: u64,
    pub workers: i32,
    /// Days left to burn; 0 when not on fire.
    pub burning: u8,
    pub fire: i32,
    pub damage: i32,
    #[serde(with = "crate::saves::list")]
    pub stock: Goods,
    /// Units on their way here, and units promised to someone on their way.
    #[serde(with = "crate::saves::list")]
    pub incoming: Goods,
    #[serde(with = "crate::saves::list")]
    pub promised: Goods,
    #[serde(with = "crate::saves::list")]
    pub orders: [Order; Good::N],
    /// The most units of a good that a store takes in, where the governor has set it.
    #[serde(default, deserialize_with = "crate::saves::list::later")]
    pub most: std::collections::BTreeMap<Good, i32>,
    /// Shut by the governor: it has no posts and does no work.
    pub closed: bool,
    /// Work done, in worker-days, times the yearly output.
    pub progress: i32,
    /// Jars, for a cistern.
    pub water: i32,
    /// Days that trained performers will still appear here.
    pub troupe: u16,
    /// Stages finished, for a monument.
    pub stage: u8,
    /// Where a tower last shot.
    pub aim: Option<Pos>,
    /// Ticks until the next patrol may leave.
    pub rest: u16,
    pub roamer: Option<Id>,
    /// A second patrol, from a building with all its workers.
    pub relief: Option<Id>,
    pub courier: Option<Id>,
    /// The buyer of a bazaar who goes for wares, while the courier goes for food.
    #[serde(default, deserialize_with = "crate::saves::list::later")]
    pub shopper: Option<Id>,
    pub patrols: u32,
    /// Junction memory: when each of the four exits of a tile was last taken.
    pub memory: BTreeMap<Pos, [u32; 4]>,
    pub memory_clock: u32,
    pub house: Option<House>,
    /// Road tile used as the front door. A cache, rebuilt when the map changes.
    #[serde(skip)]
    pub door: Option<Pos>,
    /// Whether that road leads to an inhabited house. Also a cache.
    #[serde(skip)]
    pub linked: bool,
}

simple_enum!(MoodCause {
    Base = "Hopes for a new city", Tax = "Taxes", Wages = "Wages", Jobs = "Work", Hunger = "Hunger",
    Envy = "Poor among the rich",
    Food = "Varied food", Faith = "Faith and music", Housing = "Good houses",
    Beauty = "Surroundings", Stench = "Stench", Feast = "Feasts, games and the gods", War = "War",
    Trouble = "Fire and illness next door",
});

/// Everything that changed the treasury, by cause.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Ledger {
    pub taxes: i32,
    pub exports: i32,
    pub imports: i32,
    pub wages: i32,
    pub building: i32,
    pub interest: i32,
    pub theft: i32,
    /// Silver struck by the mint.
    pub mint: i32,
    /// Soldiers' pay and ransoms.
    pub army: i32,
    /// Tribute received, less tribute and gifts sent.
    pub tribute: i32,
}

impl Ledger {
    pub fn net(&self) -> i32 {
        self.taxes + self.exports + self.mint + self.tribute
            - self.imports
            - self.wages
            - self.building
            - self.interest
            - self.theft
            - self.army
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Month {
    pub tick: u64,
    pub people: i32,
    pub money: i32,
    pub mood: i32,
    pub jobless: i32,
    pub food: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct City {
    pub name: String,
    pub money: i32,
    pub tax_rate: i32,
    pub mood: i32,
    #[serde(with = "crate::saves::list")]
    pub causes: [i32; MoodCause::N],
    /// What the kings think of the governor, 0 to 100.
    pub favour: i32,
    pub asked: Vec<Asked>,
    pub start_money: i32,
    pub people: i32,
    pub workforce: i32,
    pub jobs: i32,
    pub employed: i32,
    pub priorities: Vec<Sector>,
    /// Shekels a year for ten workers.
    pub wage: i32,
    #[serde(with = "crate::saves::list")]
    pub trade: [Trade; Good::N],
    /// Units: exports keep this much back, imports stop at this much.
    #[serde(with = "crate::saves::list")]
    pub level: Goods,
    /// Units to sell or buy in a year. What is not here has no limit.
    #[serde(default, deserialize_with = "crate::saves::list::later")]
    pub yearly: BTreeMap<Good, i32>,
    pub routes: Vec<Route>,
    /// The city's own ships that wait for a route.
    pub ships: i32,
    /// The most people the city has ever had.
    pub peak: i32,
    /// What each god thinks of the city, 0 to 100, and whether that is enough.
    #[serde(with = "crate::saves::list")]
    pub devotion: [i32; God::N],
    #[serde(with = "crate::saves::list")]
    pub blessed_by: [bool; God::N],
    pub feast_after: u64,
    pub feast_until: u64,
    /// How much the last festival cheers people, and the next one.
    pub cheer: i32,
    pub festival: Option<Festival>,
    /// Partners that this city, or its governor, founded.
    pub colonies: Vec<u8>,
    pub voyages: Vec<Voyage>,
    /// Ventures from which a ship has returned.
    pub explored: Vec<u8>,
    /// How widely the city is spoken of.
    pub renown: i32,
    pub champion: Option<Entry>,
    pub games_won: i32,
    pub level_now: Level,
    /// The lowest level ever played at, which is the one that counts.
    pub easiest: Level,
    /// No earthquake before this tick.
    pub quiet_until: u64,
    pub won_at: Option<u64>,
    pub companies: Vec<Company>,
    pub last_company: u16,
    pub threats: Vec<Threat>,
    pub fighting: bool,
    /// The nation whose men are in the city, and whether it has given in to them.
    pub foe: Option<u8>,
    pub yielded: bool,
    /// How each partner stands to the city, in the order of `Defs::partners`.
    pub relations: Vec<Relation>,
    pub campaigns: Vec<Campaign>,
    /// War galleys in port.
    pub galleys: i32,
    pub raids_met: i32,
    pub slain: i32,
    pub this_year: Ledger,
    pub last_year: Ledger,
    pub all_time: Ledger,
    /// Hundredths of a shekel of wages not yet paid.
    pub wage_part: i32,
    pub debt_months: u8,
    pub history: Vec<Month>,
    #[serde(with = "crate::saves::list")]
    pub made: Goods,
    #[serde(with = "crate::saves::list")]
    pub used: Goods,
    #[serde(with = "crate::saves::list")]
    pub imported: Goods,
    #[serde(with = "crate::saves::list")]
    pub exported: Goods,
    #[serde(with = "crate::saves::list")]
    pub lost: Goods,
    pub arrived: i32,
    pub left: i32,
    pub won: bool,
    pub over: bool,
}

/// How a governor can lose a city.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Downfall {
    /// A year of debt.
    Debt,
    /// The kings have had enough.
    Favour,
    /// Enemies took the city twice.
    Taken,
    /// Two years without a single inhabitant.
    Deserted,
}

impl City {
    /// For how many months nobody has lived in a city that once had people.
    pub fn empty_months(&self) -> usize {
        let empty = self.history.iter().rev().take_while(|m| m.people == 0).count();
        if empty < self.history.len() { empty } else { 0 }
    }
    /// A city on its first day.
    pub(crate) fn found(defs: &Defs, scenario: &Scenario) -> City {
        let start_money = if scenario.money > 0 { scenario.money } else { defs.rules.start_money };
        let (relations, routes) = City::strangers(defs, scenario);
        City {
            name: scenario.name.clone(),
            money: start_money,
            start_money,
            favour: 50,
            asked: vec![],
            tax_rate: 10,
            mood: 40,
            causes: [0; MoodCause::N],
            people: 0,
            workforce: 0,
            jobs: 0,
            employed: 0,
            priorities: Sector::ALL.to_vec(),
            wage: defs.rules.wage,
            trade: [Trade::None; Good::N],
            level: [0; Good::N],
            yearly: BTreeMap::new(),
            routes,
            ships: 0,
            peak: 0,
            devotion: [0; God::N],
            blessed_by: [false; God::N],
            feast_after: 0,
            feast_until: 0,
            cheer: 0,
            festival: None,
            colonies: vec![],
            voyages: vec![],
            explored: vec![],
            renown: 0,
            champion: None,
            games_won: 0,
            level_now: Level::Fair,
            easiest: Level::Fair,
            quiet_until: 0,
            won_at: None,
            companies: vec![],
            last_company: 0,
            threats: vec![],
            fighting: false,
            foe: None,
            yielded: false,
            relations,
            campaigns: vec![],
            galleys: 0,
            raids_met: 0,
            slain: 0,
            this_year: Ledger::default(),
            last_year: Ledger::default(),
            all_time: Ledger::default(),
            wage_part: 0,
            debt_months: 0,
            history: vec![],
            made: [0; Good::N],
            used: [0; Good::N],
            imported: [0; Good::N],
            exported: [0; Good::N],
            lost: [0; Good::N],
            arrived: 0,
            left: 0,
            won: false,
            over: false,
        }
    }
    /// How each nation stands to a city that nobody has heard of yet.
    pub(crate) fn strangers(defs: &Defs, scenario: &Scenario) -> (Vec<Relation>, Vec<Route>) {
        let relations = defs
            .partners
            .iter()
            .map(|p| {
                // A colony that others founded is a sister, and pays us nothing.
                let sister = p.colony && scenario.partners.contains(&p.id);
                let usual = if sister { Stance::Friend } else { p.stance };
                let stance = scenario.stances.iter().find(|s| s.0 == p.id).map_or(usual, |s| s.1);
                let regard = if stance == Stance::Rival { 35 } else { 50 };
                Relation {
                    stance,
                    regard,
                    gifts: 0,
                    ask_after: 0,
                    owed: 0,
                    beaten: 0,
                    hurt: 0,
                    revolt: false,
                    provoked: false,
                }
            })
            .collect();
        (relations, defs.partners.iter().map(|p| Route { open: p.cost == 0, ..Default::default() }).collect())
    }
    /// Enter a change of the treasury in both ledgers.
    pub(crate) fn book(&mut self, f: impl Fn(&mut Ledger)) {
        f(&mut self.this_year);
        f(&mut self.all_time);
    }
}
