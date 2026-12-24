//! The state of a city, and the caches derived from it.
use crate::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Date {
    pub year: u32,
    /// 0 = January.
    pub month: u8,
    pub day: u8,
}
pub const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
impl Date {
    pub fn is_rainy(self) -> bool {
        self.month < 3 || self.month >= 10
    }
}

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
    pub good_days: u8,
    pub bad_days: u8,
    /// Hundredths of a shekel waiting for the clerk.
    pub tax_due: i32,
    pub crime: i32,
    pub sickness: i32,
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

impl City {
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

/// Something to reach: a metric (see `metrics.rs`) and its target.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Goal {
    pub text: String,
    pub metric: String,
    pub want: i64,
}

/// A request from a king or a city, made on a given date.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Demand {
    /// Years after the start, and the month (0 = January).
    pub year: u32,
    pub month: u8,
    pub from: String,
    pub good: Good,
    pub loads: i32,
    /// Months allowed.
    pub months: u32,
    /// Shekels paid on delivery; 0 for tribute.
    pub pay: i32,
    pub text: String,
    /// The nation that asks, if the answer changes its regard for the city.
    #[serde(default)]
    pub nation: Option<String>,
}

/// A demand that has been made and not yet settled.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Asked {
    /// Index into the scenario's demands.
    pub demand: u16,
    pub due: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Scenario {
    pub id: String,
    pub name: String,
    pub briefing: String,
    /// Year BCE at the start.
    pub year: u32,
    pub goals: Vec<Goal>,
    /// Steps of a guided start. Each is done when its metric reaches its target.
    #[serde(default)]
    pub lessons: Vec<Goal>,
    /// Buildings the governor may use. Empty means all.
    #[serde(default)]
    pub buildings: Vec<String>,
    /// Shekels in hand; 0 for the usual sum.
    #[serde(default)]
    pub money: i32,
    #[serde(default)]
    pub demands: Vec<Demand>,
    /// Rainfall in given winters, in percent of the usual. Winters are numbered
    /// by the year in which they end.
    #[serde(default)]
    pub rain: Vec<(u32, i32)>,
    #[serde(default)]
    pub raids: Vec<Raid>,
    /// Trade partners by id. Empty means all.
    #[serde(default)]
    pub partners: Vec<String>,
    /// Nations that stand otherwise than usual to this city.
    #[serde(default)]
    pub stances: Vec<(String, Stance)>,
    /// Whether nations make requests and rivals make war by themselves.
    #[serde(default)]
    pub lively: bool,
    /// The way the wind blows on the map.
    #[serde(default = "sea_wind")]
    pub wind: (i16, i16),
    /// Nobody makes war here, and the city keeps no soldiers. A world moves this
    /// and the next to its `fortunes`, so saves do not hold them here.
    #[serde(default, skip_serializing, deserialize_with = "in_data_files")]
    pub peace: bool,
    /// Prices that rise and fall.
    #[serde(default, skip_serializing, deserialize_with = "in_data_files")]
    pub markets: Vec<Market>,
}
/// For fields that only the data files have. The oldest saves are read by position,
/// and there is nothing to read in them.
fn in_data_files<'de, D: serde::Deserializer<'de>, T: Deserialize<'de> + Default>(d: D) -> Result<T, D::Error> {
    if d.is_human_readable() { T::deserialize(d) } else { Ok(T::default()) }
}
/// From the sea at the lower left of the screen towards the hills.
fn sea_wind() -> (i16, i16) {
    (0, -1)
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum EventKind {
    Placed {
        kind: String,
    },
    Cleared,
    Settled {
        people: i32,
    },
    Left {
        people: i32,
    },
    Upgraded {
        tier: u8,
    },
    Declined {
        tier: u8,
    },
    Fire {
        kind: String,
    },
    FireOut,
    /// A price has left its usual level, or come back to it.
    MarketTurned {
        good: Good,
        text: String,
        bad: bool,
    },
    MarketSettled {
        good: Good,
    },
    /// The mint has struck silver.
    Minted {
        money: i32,
    },
    BurnedDown,
    Collapsed {
        kind: String,
    },
    Theft {
        money: i32,
    },
    Fever {
        people: i32,
    },
    Harvest {
        good: Good,
        units: i32,
    },
    ShipArrived,
    ShipLeft {
        money: i32,
    },
    Exported {
        good: Good,
        units: i32,
        money: i32,
    },
    Imported {
        good: Good,
        units: i32,
        money: i32,
    },
    TaxPaid {
        money: i32,
    },
    Hungry,
    CisternDry,
    NewMonth,
    NewYear,
    Debt,
    Drought,
    Demanded {
        from: String,
        good: Good,
        loads: i32,
    },
    DemandMet {
        from: String,
    },
    DemandFailed {
        from: String,
    },
    CaravanArrived,
    CaravanLeft {
        money: i32,
    },
    RouteOpened {
        partner: String,
    },
    ShipBuilt,
    GalleyBuilt,
    StanceChanged {
        nation: String,
        stance: Stance,
    },
    Revolt {
        nation: String,
    },
    TributePaid {
        nation: String,
        money: i32,
    },
    TributeDue {
        nation: String,
        money: i32,
    },
    AidCame {
        nation: String,
    },
    Battle {
        nation: String,
        won: bool,
        fallen: i32,
    },
    ArmyHome,
    CityFell {
        nation: String,
    },
    SeaFight {
        sunk: i32,
        lost: i32,
    },
    ShipLost,
    Storm,
    /// Ships lie before the harbour; they are gone; our galleys fought them.
    Blockade {
        ships: i32,
    },
    PortOpen,
    Skirmish {
        sunk: i32,
        lost: i32,
    },
    /// How an attack ended, if the city was not taken.
    RaidBeaten,
    Plundered {
        money: i32,
        people: i32,
    },
    ShortOfHands {
        missing: i32,
    },
    Grumbling,
    ColonyFounded {
        nation: String,
    },
    /// Home with something to show, with nothing, or not at all.
    VoyageHome {
        name: String,
        money: i32,
    },
    VoyageVain {
        name: String,
    },
    VoyageLost {
        name: String,
    },
    GamesCalled,
    /// First, second, or 0 for no place.
    GamesHeld {
        art: Art,
        place: u8,
    },
    Quake,
    TombRobbed,
    StageDone {
        kind: String,
    },
    MonumentDone {
        kind: String,
    },
    Blessed {
        god: God,
    },
    Feast {
        god: God,
    },
    CompanyReady,
    RaidSeen {
        from: String,
        men: i32,
    },
    RaidBought {
        from: String,
    },
    RaidLanded {
        from: String,
    },
    Sacked {
        kind: String,
    },
    Breach,
    Fell {
        raider: bool,
    },
    Routed,
    RaidOver,
    Won,
    Lost,
}
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Event {
    pub tick: u64,
    pub at: Option<Pos>,
    #[serde(flatten)]
    pub kind: EventKind,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct World {
    pub tick: u64,
    pub rng: Rng,
    pub scenario: Scenario,
    pub map: TileMap,
    pub buildings: Arena<Building>,
    pub walkers: Arena<Walker>,
    pub city: City,
    pub(crate) undo: Vec<Undo>,
    /// No gift to the king before this tick. The oldest saves end just before it.
    pub homage_after: u64,
    /// Last, since saves of the first public version end before it.
    #[serde(default)]
    pub fortunes: Fortunes,
    #[serde(skip)]
    pub events: Vec<Event>,
    /// Desirability per tile. A cache.
    #[serde(skip)]
    pub desire: Vec<i16>,
    /// How bad the air is, per tile. A cache.
    #[serde(skip)]
    pub stench: Vec<i16>,
    /// Tiles with basic water, and with a shrine in reach. Caches.
    #[serde(skip)]
    pub wells: Vec<bool>,
    #[serde(skip)]
    pub shrines: Vec<bool>,
}

impl World {
    pub fn new(defs: &Defs, mut scenario: Scenario, map: TileMap, seed: u64) -> World {
        let start_money = if scenario.money > 0 { scenario.money } else { defs.rules.start_money };
        let (relations, routes) = City::strangers(defs, &scenario);
        let fortunes = Fortunes {
            peace: std::mem::take(&mut scenario.peace),
            markets: std::mem::take(&mut scenario.markets),
            ..Fortunes::default()
        };
        if fortunes.peace {
            // The list then names whatever is left.
            let all = scenario.buildings.is_empty();
            let left = defs.buildings.iter().filter(|b| b.category != Category::Army);
            let left = left.filter(|b| all || scenario.buildings.contains(&b.id)).map(|b| b.id.clone());
            scenario.buildings = left.collect();
        }
        let mut w = World {
            tick: 0,
            rng: Rng::new(seed),
            city: City {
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
                level: [200; Good::N],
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
            },
            scenario,
            map,
            buildings: Arena::default(),
            walkers: Arena::default(),
            undo: vec![],
            homage_after: 0,
            fortunes,
            events: vec![],
            desire: vec![],
            stench: vec![],
            wells: vec![],
            shrines: vec![],
        };
        for i in 0..defs.partners.len() {
            w.city.routes[i].open &= w.knows(defs, i);
        }
        w.rebuild(defs);
        w
    }

    pub fn date(&self) -> Date {
        let d = self.tick / TICKS_PER_DAY;
        Date {
            year: (d / DAYS_PER_YEAR) as u32,
            month: (d / DAYS_PER_MONTH % 12) as u8,
            day: (d % DAYS_PER_MONTH) as u8,
        }
    }
    pub fn day(&self) -> u64 {
        self.tick / TICKS_PER_DAY
    }

    pub(crate) fn event(&mut self, at: Option<Pos>, kind: EventKind) {
        self.events.push(Event { tick: self.tick, at, kind });
    }

    /// One tick: people move, then the day, month and year turn if it is time.
    pub fn step(&mut self, defs: &Defs) {
        if self.city.over {
            return;
        }
        self.tick += 1;
        // A placement can be undone for five seconds at normal speed.
        let tick = self.tick;
        self.undo.retain(|u| tick - u.tick < 100);
        self.move_walkers(defs);
        self.dispatch(defs);
        self.send_neighbours(defs);
        self.defend(defs);
        if self.tick.is_multiple_of(TICKS_PER_DAY) {
            self.new_day(defs);
        }
    }

    /// Recompute every cache from the map and buildings.
    pub fn rebuild(&mut self, defs: &Defs) {
        // Label road networks, and note which have people beside them.
        let n = self.map.terrain.len();
        self.lay_lanes(defs);
        let mut net = vec![0u32; n];
        let mut size = vec![0u32];
        for i in 0..n {
            if self.map.road[i] && net[i] == 0 {
                let label = size.len() as u32;
                size.push(0);
                let mut stack = vec![self.map.at(i)];
                net[i] = label;
                while let Some(p) = stack.pop() {
                    size[label as usize] += 1;
                    for d in DIRS4 {
                        let q = p.step(d);
                        if (self.map.is_road(q) || self.map.is_crossing(q)) && net[self.map.i(q)] == 0 {
                            net[self.map.i(q)] = label;
                            stack.push(q);
                        }
                    }
                }
            }
        }
        let mut peopled = vec![false; size.len()];
        let mut doors = vec![];
        for (id, b) in self.buildings.iter() {
            // Prefer the largest network, then the first tile clockwise.
            let reach = if b.house.is_some() { 2 } else { 1 };
            let mut best: Option<(u32, Pos)> = None;
            for r in 1..=reach {
                for p in ring(b.at, b.size, r) {
                    if self.map.is_road(p) {
                        let s = size[net[self.map.i(p)] as usize];
                        if best.is_none_or(|(bs, _)| s > bs) {
                            best = Some((s, p));
                        }
                    }
                }
                if best.is_some() {
                    break;
                }
            }
            let door = best.map(|b| b.1);
            if let (Some(h), Some(d)) = (&b.house, door)
                && h.people > 0
            {
                peopled[net[self.map.i(d)] as usize] = true;
            }
            doors.push((id, door));
        }
        for (id, door) in doors {
            let linked = door.is_some_and(|d| peopled[net[self.map.i(d)] as usize]);
            let b = self.buildings.get_mut(id).unwrap();
            b.door = door;
            b.linked = linked;
        }
        // Desirability, wells and shrines.
        self.desire = vec![0; n];
        self.stench = vec![0; n];
        self.wells = vec![false; n];
        self.shrines = vec![false; n];
        for i in (0..n).filter(|i| self.map.avenue[*i]) {
            for p in area(&self.map, self.map.at(i), 1, AVENUE_REACH) {
                self.desire[self.map.i(p)] += 1;
            }
        }
        for (_, b) in self.buildings.iter() {
            let d = defs.b(b.def);
            let (value, step, range) = d.desirability;
            if value != 0 {
                for p in area(&self.map, b.at, b.size, range) {
                    let far = dist_to_rect(p, b.at, b.size);
                    let v = value.abs() - step * (far - 1).max(0);
                    if v > 0 {
                        self.desire[self.map.i(p)] += (v * value.signum()) as i16;
                    }
                }
            }
            if d.stench > 0 {
                for (p, v) in smell(&self.map, b.at, b.size, d.stench, self.scenario.wind) {
                    let i = self.map.i(p);
                    self.stench[i] += v as i16;
                    self.desire[i] -= v as i16;
                }
            }
            let (cover, radius) = match d.kind {
                Kind::Well { radius } => (&mut self.wells, radius),
                Kind::Shrine { radius } => (&mut self.shrines, radius),
                _ => continue,
            };
            for p in area(&self.map, b.at, b.size, radius) {
                cover[self.map.i(p)] = true;
            }
        }
    }

    /// Join ferry landings in pairs, each with the nearest across the water, and
    /// mark the tiles their boats cross.
    pub(crate) fn lay_lanes(&mut self, defs: &Defs) {
        self.map.lane = vec![Lane::None; self.map.terrain.len()];
        self.map.has_clay = self.map.ore.contains(&Some(Good::Clay));
        let mut ends: Vec<(Id, Pos)> = vec![];
        for (id, b) in self.buildings.iter().filter(|(_, b)| defs.b(b.def).kind == Kind::Ferry) {
            if let Some(door) = ring(b.at, b.size, 1).into_iter().find(|p| self.map.is_road(*p)) {
                ends.push((id, door));
            }
        }
        while let Some((id, door)) = ends.pop() {
            let mine = |p: Pos, id: Id| self.map.building_at(p) == Some(id);
            let landing = |p: Pos| ends.iter().any(|e| mine(p, e.0));
            let flood = self.map.flood(door, false, |p| {
                mine(p, id) || landing(p) || self.map.is_sailable(p) || ends.iter().any(|e| e.1 == p)
            });
            let near = ends.iter().enumerate().filter_map(|(k, e)| Some((flood.dist(&self.map, e.1)?, k))).min();
            let Some((_, k)) = near.filter(|n| n.0 <= CROSSING) else { continue };
            let (other, far) = ends.remove(k);
            let path = flood.path(&self.map, far).unwrap_or_default();
            // A way along the shore is no crossing.
            if !path.iter().any(|p| self.map.is_sailable(*p)) {
                continue;
            }
            let manned = [id, other].iter().all(|i| {
                let b = self.buildings.get(*i).unwrap();
                b.burning == 0 && b.workers > 0 && b.workers * 4 >= defs.b(b.def).workers
            });
            for p in path.into_iter().filter(|p| *p != far) {
                let i = self.map.i(p);
                self.map.lane[i] = if manned { Lane::Working } else { Lane::Idle };
            }
        }
    }
    /// The tiles of the crossing that a landing belongs to.
    pub fn crossing(&self, id: Id) -> Vec<Pos> {
        let Some(b) = self.buildings.get(id) else { return vec![] };
        let Some(start) = footprint(b.at, b.size).find(|p| self.map.is_crossing(*p)) else { return vec![] };
        let flood = self.map.flood(start, false, |p| self.map.is_crossing(p));
        (0..self.map.terrain.len()).map(|i| self.map.at(i)).filter(|p| flood.dist(&self.map, *p).is_some()).collect()
    }

    pub fn house_desire(&self, b: &Building) -> i32 {
        footprint(b.at, b.size).map(|p| self.desire[self.map.i(p)] as i32).max().unwrap_or(0)
    }
    pub fn house_stench(&self, b: &Building) -> i32 {
        footprint(b.at, b.size).map(|p| self.stench[self.map.i(p)] as i32).max().unwrap_or(0)
    }
    /// The cistern that feeds a fountain house: the fullest within reach.
    pub fn cistern_for(&self, defs: &Defs, at: Pos, size: i16, reach: i32) -> Option<Id> {
        fullest(self.cisterns_near(defs, at, size, reach))
    }
    pub(crate) fn cisterns_near(
        &self,
        defs: &Defs,
        at: Pos,
        size: i16,
        reach: i32,
    ) -> impl Iterator<Item = (Id, &Building)> {
        let near = move |c: &Building| {
            let gap = |a: i16, b: i16| (a - (b + c.size - 1)).max(b - (a + size - 1)).max(0) as i32;
            gap(at.x, c.at.x).max(gap(at.y, c.at.y)) <= reach
        };
        self.buildings.iter().filter(move |(_, c)| matches!(defs.b(c.def).kind, Kind::Cistern { .. }) && near(c))
    }
    /// Roofed, paved or road tiles nearest to this cistern.
    pub fn catchment(&self, defs: &Defs, id: Id) -> Vec<Pos> {
        let Some(c) = self.buildings.get(id) else { return vec![] };
        let Kind::Cistern { area: reach, .. } = defs.b(c.def).kind else { return vec![] };
        let others: Vec<(Id, Pos, i16)> = self
            .buildings
            .iter()
            .filter(|(i, b)| *i != id && matches!(defs.b(b.def).kind, Kind::Cistern { .. }))
            .map(|(i, b)| (i, b.at, b.size))
            .collect();
        area(&self.map, c.at, c.size, reach)
            .filter(|p| {
                let i = self.map.i(*p);
                let roofed = self.map.road[i]
                    || self.map.building[i].and_then(|b| self.buildings.get(b)).is_some_and(|b| {
                        let d = defs.b(b.def);
                        d.kind != Kind::Decor || d.id == "paving"
                    });
                roofed && {
                    let mine = (dist_to_rect(*p, c.at, c.size), id);
                    others.iter().all(|(o, at, s)| mine <= (dist_to_rect(*p, *at, *s), *o))
                }
            })
            .collect()
    }
    pub fn may_build(&self, id: &str) -> bool {
        let list = &self.scenario.buildings;
        list.is_empty() || list.iter().any(|b| b == id)
    }
    /// Units of a good held in all stores.
    pub fn stored(&self, defs: &Defs, g: Good) -> i32 {
        self.buildings
            .iter()
            .filter(|(_, b)| matches!(defs.b(b.def).kind, Kind::Store { .. }))
            .map(|(_, b)| b.stock[g.i()])
            .sum()
    }

    /// Statements that must always hold. Returns the first few that do not.
    pub fn broken_invariants(&self, defs: &Defs) -> Vec<String> {
        let mut out = vec![];
        for g in Good::ALL {
            let i = g.i();
            let held: i32 = self
                .buildings
                .iter()
                .map(|(_, b)| b.stock[i] + b.house.as_ref().map_or(0, |h| h.stock[i]))
                .sum::<i32>()
                + self.walkers.iter().filter_map(|(_, w)| w.cargo).filter(|c| c.0 == *g).map(|c| c.1).sum::<i32>();
            let c = &self.city;
            if c.made[i] + c.imported[i] != c.used[i] + c.exported[i] + c.lost[i] + held {
                out.push(format!(
                    "{g:?}: made {} but used {} + exported {} + lost {} + held {held}",
                    c.made[i], c.used[i], c.exported[i], c.lost[i]
                ));
            }
        }
        if self.city.money != self.city.start_money + self.city.all_time.net() {
            out.push(format!("treasury {} differs from the ledger", self.city.money));
        }
        let people: i32 = self.buildings.iter().filter_map(|(_, b)| b.house.as_ref()).map(|h| h.people).sum();
        if people != self.city.people || people != self.city.arrived - self.city.left {
            out.push(format!("people {} but houses hold {people}", self.city.people));
        }
        for (id, b) in self.buildings.iter() {
            for g in Good::ALL {
                let i = g.i();
                if b.stock[i] < 0 || b.promised[i] < 0 || b.incoming[i] < 0 || b.promised[i] > b.stock[i] {
                    out.push(format!(
                        "{} {id:?} {g:?}: stock {} promised {} incoming {}",
                        defs.b(b.def).id,
                        b.stock[i],
                        b.promised[i],
                        b.incoming[i]
                    ));
                }
            }
            if let Kind::Store { food, capacity } = defs.b(b.def).kind {
                let (full, all) = shelves(b, food, capacity);
                if full > all {
                    out.push(format!("{} {id:?} holds {full} of {all}", defs.b(b.def).id));
                }
            }
            for p in footprint(b.at, b.size) {
                if self.map.building_at(p) != Some(id) {
                    out.push(format!("tile {p:?} forgot its building"));
                }
            }
        }
        for (id, w) in self.walkers.iter() {
            if let Some(h) = w.home
                && self.buildings.get(h).is_none()
            {
                out.push(format!("walker {id:?} {:?} has no home", w.kind));
            }
        }
        let mut fresh = self.clone();
        fresh.rebuild(defs);
        if fresh.desire != self.desire || fresh.stench != self.stench || fresh.wells != self.wells {
            out.push("a cache is stale".into());
        }
        out
    }
}

/// Tiles that an avenue makes pleasanter, and the longest ferry crossing.
const AVENUE_REACH: i32 = 2;
const CROSSING: u16 = 40;

/// Where a smell of this strength reaches: a little way all round, and far down
/// a widening cone where the wind takes it.
pub fn smell(m: &TileMap, at: Pos, size: i16, strength: i32, wind: (i16, i16)) -> Vec<(Pos, i32)> {
    area(m, at, size, strength.min(12))
        .filter_map(|p| {
            // Twice the offset from the middle, along and across the wind.
            let (dx, dy) = (2 * (p.x - at.x) - size + 1, 2 * (p.y - at.y) - size + 1);
            let along = ((dx * wind.0 + dy * wind.1 - size + 1) as i32).max(0) / 2;
            let across = ((dx * wind.1 - dy * wind.0).abs() - size + 1) as i32 / 2;
            let down = if along > 0 && across <= along / 2 { strength + 1 - along } else { 0 };
            let near = (strength / 2) - 2 * (dist_to_rect(p, at, size) - 1).max(0);
            let near = if dist_to_rect(p, at, size) <= 2 { near } else { 0 };
            let v = down.max(near);
            (v > 0).then_some((p, v))
        })
        .collect()
}
pub fn footprint(at: Pos, size: i16) -> impl Iterator<Item = Pos> {
    (0..size).flat_map(move |y| (0..size).map(move |x| pos(at.x + x, at.y + y)))
}
/// The cistern with the most water, and of equals the first.
pub(crate) fn fullest<'a>(cisterns: impl Iterator<Item = (Id, &'a Building)>) -> Option<Id> {
    cisterns.max_by_key(|(id, c)| (c.water, std::cmp::Reverse(*id))).map(|c| c.0)
}
/// Tiles within `r` of a footprint, inside the map.
pub fn area(m: &TileMap, at: Pos, size: i16, r: i32) -> impl Iterator<Item = Pos> + use<> {
    let r = r as i16;
    let (x0, y0) = ((at.x - r).max(0), (at.y - r).max(0));
    let (x1, y1) = ((at.x + size + r).min(m.w), (at.y + size + r).min(m.h));
    (y0..y1).flat_map(move |y| (x0..x1).map(move |x| pos(x, y)))
}
/// The square ring at distance `r` around a footprint, without its corners
/// when `r` is 1: those tiles touch only diagonally.
pub fn ring(at: Pos, size: i16, r: i16) -> Vec<Pos> {
    let mut v = vec![];
    let (a, b) = (-r, size + r - 1);
    let c = if r == 1 { 0 } else { r };
    v.extend((-c..size + c).map(|i| pos(at.x + i, at.y + a)));
    v.extend((-c..size + c).map(|i| pos(at.x + b, at.y + i)));
    v.extend((-c..size + c).map(|i| pos(at.x + i, at.y + b)));
    v.extend((-c..size + c).map(|i| pos(at.x + a, at.y + i)));
    v
}
