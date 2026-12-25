//! The only way to change a city from outside.
use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub enum Command {
    /// Lay road along the shortest free route.
    Road {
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

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rejected {
    UnknownBuilding,
    OutsideMap,
    Occupied,
    NotBuildable,
    NeedsFertileLand,
    NeedsGroundwater,
    NeedsShore,
    NoRoute,
    NotEnoughMoney,
    NotARoad,
    NothingThere,
    NothingToUndo,
    BadValue,
    CityIsOver,
    NotAvailable,
    NotEnoughGoods,
    NoWayToSea,
    NeedsRock,
    NeedsCopper,
    NeedsIron,
    NeedsSilver,
    NeedsTrees,
    NotEarned,
    NeedsBeauty,
    NeedsStores,
    OnlyOne,
    NoShip,
    TooSoon,
    NoTemple,
    NoBarracks,
    NoSoldiers,
    NoCaptain,
    EnoughCompanies,
    Broken,
    UnderAttack,
    EnoughGifts,
    LowRegard,
    AskedLately,
    NoRoom,
    NoDanger,
    NeedsBarracks,
    NoGalley,
    SeaClosed,
    OnCampaign,
    TooFewPeople,
    NoGames,
    NoChampion,
    NoSquare,
    NoRoadHere,
    PortClosed,
    NeedsClay,
    NoHall,
    HeroAsksMore,
    HeroNotHere,
    Unafraid,
}
impl Rejected {
    pub fn label(&self) -> &'static str {
        use Rejected::*;
        match self {
            UnknownBuilding => "No such building",
            OutsideMap => "Outside the map",
            Occupied => "Something is in the way",
            NotBuildable => "Cannot build on this ground",
            NeedsFertileLand => "Needs fertile land",
            NeedsGroundwater => "Needs groundwater, shown by damp grass",
            NeedsShore => "Must stand on the shoreline",
            NoRoute => "No free route",
            NotEnoughMoney => "Not enough silver",
            NotARoad => "Gateposts stand on roads",
            NothingThere => "Nothing to clear",
            NothingToUndo => "Nothing to undo",
            BadValue => "Value out of range",
            CityIsOver => "The city's story has ended",
            NotAvailable => "Not known in this city",
            NotEnoughGoods => "The storehouses do not hold enough",
            NoWayToSea => "No ship could come here: this water does not lead to the sea",
            NeedsRock => "Must be cut into bare rock",
            NeedsCopper => "Must be cut into green copper-bearing rock",
            NeedsIron => "Must be cut into red iron-bearing rock",
            NeedsSilver => "Must be cut into pale silver-bearing rock",
            NotEarned => {
                "Granted for a great deed: 500, 1000 or 2000 people, a raid beaten off, or a first prize at the games"
            }
            NeedsClay => "Must be dug in clay: bare, red-brown ground",
            NeedsTrees => "Needs a wood: four trees within three tiles",
            NeedsBeauty => "The great families want a finer neighbourhood (desirability 6)",
            NeedsStores => "The great families want pottery and oil in the storehouses first",
            OnlyOne => "One is enough for any city",
            NoShip => "No ship is free",
            PortClosed => "Nothing can leave the harbour now",
            TooSoon => "The last feast was less than half a year ago",
            NoTemple => "That god has no temple here",
            NoBarracks => "No barracks has room for another company",
            NoSoldiers => "Nobody has been trained yet",
            NoCaptain => "Another company of spearmen needs another great house to lead it",
            EnoughCompanies => "Six companies are the most a city can keep",
            Broken => "They are beaten men. Give them time",
            UnderAttack => "Not with raiders so near",
            EnoughGifts => "More gifts this year would only make them wonder",
            Unafraid => "They have no reason to fear our soldiers",
            LowRegard => "They do not think well enough of us",
            AskedLately => "We asked them for something less than a year ago",
            NoRoom => "The stores have no room for it",
            NoDanger => "Nobody threatens the city",
            NeedsBarracks => "Their soldiers would need a barracks to camp in",
            NoGalley => "Each company needs a war galley in port to cross the sea",
            SeaClosed => "No fleet sails before April",
            OnCampaign => "They are on campaign abroad",
            TooFewPeople => "The city could not spare so many people",
            NoGames => "No games are calling for champions",
            NoChampion => "Nobody here is fit to be sent. A wrestling ground or a music stage must be at work",
            NoSquare => "So great a festival needs a festival square beside a road",
            NoHall => "A hero needs a hall of their own on a street where people live",
            HeroAsksMore => "The city does not yet have all that the hero asks for",
            HeroNotHere => "Only the right hero can do this, and they must be at home and well",
            NoRoadHere => "Avenues are made of roads",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Undo {
    avenues: Vec<Pos>,
    roads: Vec<Pos>,
    buildings: Vec<Id>,
    cost: i32,
    pub(crate) tick: u64,
}

/// What placing something would do, shown before the player commits.
#[derive(Clone, Debug, Default)]
pub struct Plan {
    /// Top-left tile of each piece and whether it can go there.
    pub pieces: Vec<(Pos, Result<(), Rejected>)>,
    pub cost: i32,
}

impl World {
    pub fn can_place(&self, d: &BuildingDef, at: Pos) -> Result<(), Rejected> {
        let (mut fertile, mut damp, mut wet, mut dry, mut rock, mut clay) = (0, 0, 0, 0, 0, 0);
        for p in footprint(at, d.size) {
            if !self.map.inside(p) {
                return Err(Rejected::OutsideMap);
            }
            let i = self.map.i(p);
            if self.map.building[i].is_some() || self.map.road[i] {
                return Err(Rejected::Occupied);
            }
            match self.map.terrain[i] {
                Terrain::Rock if d.site.in_rock() => rock += 1,
                Terrain::Rock | Terrain::Deep => return Err(Rejected::NotBuildable),
                Terrain::Shallow if d.site != Site::Shore => return Err(Rejected::NotBuildable),
                Terrain::Shallow => wet += 1,
                t => {
                    dry += 1;
                    fertile += (t == Terrain::Fertile) as i32;
                }
            }
            damp += self.map.groundwater[i] as i32;
            clay += self.map.is_clay(i) as i32;
        }
        let near =
            |r: i32, f: &dyn Fn(usize) -> bool| area(&self.map, at, d.size, r).filter(|p| f(self.map.i(*p))).count();
        let half = (d.size * d.size) as i32;
        let rock = rock * 2 >= half;
        let ore = |g: Good| rock && footprint(at, d.size).any(|p| self.map.ore[self.map.i(p)] == Some(g));
        match d.site {
            Site::Land => Ok(()),
            Site::Rock if rock => Ok(()),
            Site::Rock => Err(Rejected::NeedsRock),
            Site::Copper if ore(Good::Copper) => Ok(()),
            Site::Copper => Err(Rejected::NeedsCopper),
            Site::Iron if ore(Good::IronOre) => Ok(()),
            Site::Iron => Err(Rejected::NeedsIron),
            Site::Silver if ore(Good::SilverOre) => Ok(()),
            Site::Silver => Err(Rejected::NeedsSilver),
            Site::Trees if near(3, &|i| self.map.tree[i]) >= 4 => Ok(()),
            Site::Trees => Err(Rejected::NeedsTrees),
            Site::Clay if clay * 2 >= half || !self.map.has_clay => Ok(()),
            Site::Clay => Err(Rejected::NeedsClay),
            Site::Fertile if fertile * 2 >= half => Ok(()),
            Site::Fertile => Err(Rejected::NeedsFertileLand),
            Site::Groundwater if damp > 0 => Ok(()),
            Site::Groundwater => Err(Rejected::NeedsGroundwater),
            Site::Shore => {
                let beside = ring(at, d.size, 1);
                let water = wet + beside.iter().filter(|p| self.map.is_sailable(**p)).count();
                let open = beside.iter().any(|p| self.map.is_sailable(*p));
                let land = dry > 0 && beside.iter().any(|p| self.map.inside(*p) && !self.map.is_water(*p));
                if water >= 2 && open && land { Ok(()) } else { Err(Rejected::NeedsShore) }
            }
        }
    }

    /// Conditions that the ground alone cannot answer.
    fn may_place(&self, defs: &Defs, d: &BuildingDef, at: Pos) -> Result<(), Rejected> {
        self.can_place(d, at)?;
        if self.raiders_near(at, d.size) {
            return Err(Rejected::UnderAttack);
        }
        if matches!(d.kind, Kind::Dock | Kind::Shipyard { .. }) && !self.map.by_the_sea(at, d.size) {
            return Err(Rejected::NoWayToSea);
        }
        let same = || self.buildings.iter().any(|(_, b)| defs.b(b.def).id == d.id);
        if matches!(d.kind, Kind::Monument { .. }) && same() {
            return Err(Rejected::OnlyOne);
        }
        if d.granted && self.honours() <= self.buildings.iter().filter(|(_, b)| defs.b(b.def).granted).count() {
            return Err(Rejected::NotEarned);
        }
        if d.elite {
            if footprint(at, d.size).map(|p| self.desire[self.map.i(p)]).max().unwrap_or(0) < 6 {
                return Err(Rejected::NeedsBeauty);
            }
            let goods = &defs.tiers[defs.first_tier(d) as usize].goods;
            if goods.iter().any(|g| self.stored(defs, *g) < LOAD) {
                return Err(Rejected::NeedsStores);
            }
        }
        Ok(())
    }
    /// Monuments to its own deeds that the city has earned so far.
    pub fn honours(&self) -> usize {
        [500, 1000, 2000].iter().filter(|n| self.city.peak >= **n).count()
            + self.city.raids_met as usize
            + self.city.games_won as usize
    }
    fn raiders_near(&self, at: Pos, size: i16) -> bool {
        self.city.fighting
            && self.walkers.iter().any(|(_, w)| w.kind == WalkerKind::Raider && dist_to_rect(w.tile, at, size) < 5)
    }

    /// Tiles a road drag would cover, new and existing.
    fn road_route(&self, from: Pos, to: Pos) -> Option<Vec<Pos>> {
        let free = |p: Pos| {
            self.map.inside(p) && {
                let i = self.map.i(p);
                self.map.road[i]
                    || (self.map.building[i].is_none()
                        && !self.map.terrain[i].is_water()
                        && self.map.terrain[i] != Terrain::Rock)
            }
        };
        if !free(from) || !free(to) {
            return None;
        }
        // Prefer a clean bend: along x, then along y; search only if blocked.
        let mut bend = vec![from];
        let mut p = from;
        while p.x != to.x {
            p.x += (to.x - p.x).signum();
            bend.push(p);
        }
        while p.y != to.y {
            p.y += (to.y - p.y).signum();
            bend.push(p);
        }
        if bend.iter().all(|p| free(*p)) {
            return Some(bend);
        }
        let mut v = self.map.flood(from, false, free).path(&self.map, to)?;
        v.push(from);
        v.reverse();
        Some(v)
    }

    pub fn plan(&self, defs: &Defs, cmd: &Command) -> Plan {
        let mut plan = Plan::default();
        match cmd {
            Command::Road { from, to } => match self.road_route(*from, *to) {
                Some(v) => {
                    for p in v {
                        if !self.map.is_road(p) {
                            plan.cost += defs.rules.road_cost;
                        }
                        plan.pieces.push((p, Ok(())));
                    }
                }
                None => plan.pieces.push((*to, Err(Rejected::NoRoute))),
            },
            Command::Build { kind, at } => {
                if let Some(i) = defs.find(kind) {
                    let d = &defs.buildings[i];
                    plan.pieces.push((*at, self.may_place(defs, d, *at)));
                    plan.cost = d.cost;
                }
            }
            Command::Fill { kind, from, to } => {
                if let Some(i) = defs.find(kind) {
                    let d = &defs.buildings[i];
                    let s = d.size;
                    let nx = (to.x - from.x).abs() / s + 1;
                    let ny = (to.y - from.y).abs() / s + 1;
                    for j in 0..ny {
                        for i in 0..nx {
                            let at = pos(
                                from.x + i * s * if to.x < from.x { -1 } else { 1 },
                                from.y + j * s * if to.y < from.y { -1 } else { 1 },
                            );
                            let r = self.may_place(defs, d, at);
                            if r.is_ok() {
                                plan.cost += d.cost;
                            }
                            plan.pieces.push((at, r));
                        }
                    }
                }
            }
            Command::Avenue { from, to } => {
                let plain = |p: &Pos| self.map.is_road(*p) && !self.map.avenue[self.map.i(*p)];
                let v: Vec<Pos> = self.road_route(*from, *to).unwrap_or_default().into_iter().filter(plain).collect();
                plan.cost = v.len() as i32 * defs.rules.avenue_cost;
                plan.pieces.extend(v.into_iter().map(|p| (p, Ok(()))));
                if plan.pieces.is_empty() {
                    plan.pieces.push((*to, Err(Rejected::NoRoadHere)));
                }
            }
            Command::Clear { from, to } => {
                for y in from.y.min(to.y)..=from.y.max(to.y) {
                    for x in from.x.min(to.x)..=from.x.max(to.x) {
                        let p = pos(x, y);
                        if self.clearable(p) {
                            plan.cost += defs.rules.clear_cost;
                            plan.pieces.push((p, Ok(())));
                        } else {
                            plan.pieces.push((p, Err(Rejected::NothingThere)));
                        }
                    }
                }
            }
            Command::Gatepost { at } => {
                plan.cost = defs.rules.gatepost_cost;
                plan.pieces.push((*at, if self.map.is_road(*at) { Ok(()) } else { Err(Rejected::NotARoad) }));
            }
            _ => {}
        }
        if plan.cost > 0 && self.city.money - plan.cost < -defs.rules.debt_limit {
            for p in &mut plan.pieces {
                p.1 = Err(Rejected::NotEnoughMoney);
            }
        }
        plan
    }
    fn clearable(&self, p: Pos) -> bool {
        self.map.inside(p) && {
            let i = self.map.i(p);
            // The road where caravans and settlers enter must stay.
            p != self.map.land_entry
                && (self.map.building[i].is_some() || self.map.road[i] || self.map.tree[i] || self.map.rubble[i])
        }
    }

    pub(crate) fn spend(&mut self, cost: i32) {
        self.city.money -= cost;
        self.city.this_year.building += cost;
        self.city.all_time.building += cost;
    }

    pub fn apply(&mut self, defs: &Defs, cmd: &Command) -> Result<(), Rejected> {
        if self.city.over {
            return Err(Rejected::CityIsOver);
        }
        match cmd {
            Command::Road { .. }
            | Command::Avenue { .. }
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
            Command::Muster { company, at } => self.muster(defs, *company, *at),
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

    /// Roads, buildings and clearing: whatever has a plan and a price.
    fn lay_out(&mut self, defs: &Defs, cmd: &Command) -> Result<(), Rejected> {
        if let Command::Build { kind, .. } | Command::Fill { kind, .. } = cmd
            && defs.find(kind).is_none()
        {
            return Err(Rejected::UnknownBuilding);
        }
        if let Command::Build { kind, .. } | Command::Fill { kind, .. } = cmd
            && !self.may_build(kind)
        {
            return Err(Rejected::NotAvailable);
        }
        let plan = self.plan(defs, cmd);
        let good: Vec<Pos> = plan.pieces.iter().filter(|p| p.1.is_ok()).map(|p| p.0).collect();
        if good.is_empty() {
            return Err(plan.pieces.into_iter().find_map(|p| p.1.err()).unwrap_or(Rejected::BadValue));
        }
        let mut undo = Undo { avenues: vec![], roads: vec![], buildings: vec![], cost: plan.cost, tick: self.tick };
        match cmd {
            Command::Road { .. } => {
                for p in good {
                    let i = self.map.i(p);
                    if !self.map.road[i] {
                        self.map.road[i] = true;
                        self.map.tree[i] = false;
                        self.map.rubble[i] = false;
                        undo.roads.push(p);
                    }
                }
                self.undo.push(undo);
            }
            Command::Avenue { .. } => {
                for p in &good {
                    let i = self.map.i(*p);
                    self.map.avenue[i] = true;
                }
                undo.avenues = good;
                self.undo.push(undo);
            }
            Command::Build { kind, .. } | Command::Fill { kind, .. } => {
                let k = defs.find(kind).unwrap();
                for p in good {
                    undo.buildings.push(self.place(defs, k as u16, p));
                }
                self.undo.push(undo);
                self.event(plan.pieces.first().map(|p| p.0), EventKind::Placed { kind: kind.clone() });
            }
            Command::Clear { .. } => {
                for p in good {
                    self.clear(defs, p);
                }
                self.undo.clear();
                self.event(plan.pieces.first().map(|p| p.0), EventKind::Cleared);
            }
            Command::Gatepost { at } => {
                let i = self.map.i(*at);
                self.map.gate[i] = !self.map.gate[i];
            }
            _ => unreachable!(),
        }
        self.spend(plan.cost);
        self.rebuild(defs);
        Ok(())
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
        self.city.money += d.pay;
        self.city.this_year.exports += d.pay;
        self.city.all_time.exports += d.pay;
        if !self.answered(defs, &d, true) {
            self.city.favour = (self.city.favour + 12).min(100);
        }
        self.city.asked.remove(demand);
        self.event(None, EventKind::DemandMet { from: d.from });
        Ok(())
    }
    /// Undo the last thing that was laid out, and return its price.
    fn take_back(&mut self, defs: &Defs) -> Result<(), Rejected> {
        let u = self.undo.pop().ok_or(Rejected::NothingToUndo)?;
        for p in u.avenues {
            let i = self.map.i(p);
            self.map.avenue[i] = false;
        }
        for p in u.roads {
            let i = self.map.i(p);
            self.map.road[i] = false;
        }
        for id in u.buildings {
            self.demolish(defs, id, false);
        }
        self.spend(-u.cost);
        self.rebuild(defs);
        Ok(())
    }
    /// Units in the stores that nobody has been promised.
    pub fn unpromised(&self, defs: &Defs, g: Good) -> i32 {
        let store = |b: &Building| matches!(defs.b(b.def).kind, Kind::Store { .. });
        self.buildings.iter().filter(|(_, b)| store(b)).map(|(_, b)| b.stock[g.i()] - b.promised[g.i()]).sum()
    }
    /// Send units out of the city, from whichever stores hold them.
    pub(crate) fn take_from_stores(&mut self, defs: &Defs, g: Good, units: i32) -> Result<(), Rejected> {
        if self.unpromised(defs, g) < units {
            return Err(Rejected::NotEnoughGoods);
        }
        let mut left = units;
        for (_, b) in self.buildings.iter_mut().filter(|(_, b)| matches!(defs.b(b.def).kind, Kind::Store { .. })) {
            let n = (b.stock[g.i()] - b.promised[g.i()]).min(left);
            b.stock[g.i()] -= n;
            left -= n;
        }
        self.city.exported[g.i()] += units;
        Ok(())
    }

    pub(crate) fn place(&mut self, defs: &Defs, def: u16, at: Pos) -> Id {
        let d = defs.b(def);
        // Stagger neighbours so that a street does not burn or patrol in step.
        let jitter = self.rng.below(200) as i32;
        let id = self.buildings.insert(Building {
            def,
            at,
            size: d.size,
            built: self.tick,
            workers: 0,
            burning: 0,
            fire: jitter,
            damage: 200 - jitter,
            stock: [0; Good::N],
            incoming: [0; Good::N],
            promised: [0; Good::N],
            orders: [Order::Accept; Good::N],
            progress: 0,
            water: if let Kind::Cistern { capacity, .. } = d.kind { capacity / 4 } else { 0 },
            stage: 0,
            troupe: 0,
            aim: None,
            rest: 20 + jitter as u16 / 4,
            roamer: None,
            relief: None,
            closed: false,
            courier: None,
            patrols: 0,
            memory: Default::default(),
            memory_clock: 0,
            house: (d.kind == Kind::House).then(|| House { tier: defs.first_tier(d), ..Default::default() }),
            door: None,
            linked: false,
        });
        for p in footprint(at, d.size) {
            let i = self.map.i(p);
            self.map.building[i] = Some(id);
            self.map.tree[i] = false;
            self.map.rubble[i] = false;
        }
        id
    }

    fn clear(&mut self, defs: &Defs, p: Pos) {
        if let Some(id) = self.map.building_at(p) {
            self.demolish(defs, id, false);
        }
        let i = self.map.i(p);
        // A gatepost goes first, and leaves the road it stood on.
        if self.map.gate[i] {
            self.map.gate[i] = false;
            return;
        }
        self.map.road[i] = false;
        self.map.avenue[i] = false;
        self.map.tree[i] = false;
        self.map.rubble[i] = false;
    }

    /// Remove a building, keeping the books: residents leave, goods are lost,
    /// its walkers vanish and promises made to it are cancelled.
    pub(crate) fn demolish(&mut self, defs: &Defs, id: Id, rubble: bool) {
        let Some(b) = self.buildings.remove(id) else { return };
        for g in 0..Good::N {
            self.city.lost[g] += b.stock[g];
        }
        if let Some(h) = &b.house {
            for g in 0..Good::N {
                self.city.lost[g] += h.stock[g];
            }
            self.city.people -= h.people;
            self.city.left += h.people;
            if h.people > 0 {
                self.spawn_emigrants(b.at, b.size);
            }
        }
        for p in footprint(b.at, b.size) {
            let i = self.map.i(p);
            self.map.building[i] = None;
            self.map.rubble[i] = rubble && !self.map.terrain[i].is_water();
        }
        self.city.companies.retain(|c| c.home != id);
        for w in self.walkers.ids() {
            if self.walkers.get(w).is_some_and(|w| w.home == Some(id)) {
                self.dismiss(defs, w);
            }
        }
    }
}
