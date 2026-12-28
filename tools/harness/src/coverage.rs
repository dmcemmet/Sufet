//! What a played city has made use of: which buildings did their work, which
//! orders were given, what happened, and who walked the streets. A player that
//! leaves something out has not tested it.
use sim::*;
use std::collections::BTreeMap;

/// A function that names the variant of an enum, and the list of all names. The
/// match has no fallback, so a new variant must be added here to compile.
macro_rules! names {
    ($list:ident, $f:ident, $t:ident: $($v:ident)*) => {
        pub const $list: &[&str] = &[$(stringify!($v)),*];
        pub fn $f(x: &$t) -> &'static str {
            match x { $($t::$v { .. } => stringify!($v)),* }
        }
    };
}
names!(ORDERS, order_name, Command:
    Road Avenue Bridge Build Fill Clear Gatepost Tax Priority Order Most OrderAll Close Wage Trade Deal Send Route Ship Feast Venture Compete Level
    Raise Disband Muster Homage Borrow Repay Gift Present AskSilver Ask Aid Tribute March Submit Ransom Toll CallHero Quest Undo);
names!(EVENTS, event_name, EventKind:
    BeastSeen Ravaged BeastSlain HeroCame HeroHurt HeroLeft QuestAsked QuestDone
    Storm Blockade PortOpen Skirmish RaidBeaten Plundered ShortOfHands Grumbling
    Placed Cleared Settled Left Upgraded Declined Fire FireOut Minted BurnedDown Collapsed Theft Fever Harvest
    ShipArrived ShipLeft Exported Imported TaxPaid Hungry Deserted NoHomes CisternDry NewMonth NewYear Debt Drought Demanded DemandWaits DemandReady DemandMet
    DemandFailed CaravanArrived CaravanLeft RouteOpened ShipBuilt GalleyBuilt StanceChanged Revolt TributePaid
    TributeDue AidCame Battle ArmyHome CityFell SeaFight ShipLost ColonyFounded VoyageHome VoyageVain VoyageLost
    GamesCalled GamesHeld Quake TombRobbed StageDone MonumentDone Blessed Feast CompanyReady RaidSeen RaidBought
    RaidLanded Sacked Breach Fell Routed RaidOver Won Lost MarketTurned MarketSettled
    NewStage LoanOffered LoanPart LoanMissed LoanRepaid PresentCame);

/// How far a kind of building got.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Used {
    Built,
    /// It had workers, or needs none.
    Staffed,
    /// It did what it is for: made goods, served a house, trained a man.
    Worked,
}

#[derive(Clone, Default, Debug)]
pub struct Coverage {
    pub buildings: BTreeMap<String, Used>,
    pub orders: BTreeMap<&'static str, u32>,
    pub events: BTreeMap<&'static str, u32>,
    pub walkers: BTreeMap<String, u32>,
    /// What homes went without, in house-days.
    pub wants: BTreeMap<String, u32>,
}

impl Coverage {
    pub(crate) fn order(&mut self, c: &Command) {
        *self.orders.entry(order_name(c)).or_default() += 1;
    }
    pub(crate) fn event(&mut self, e: &EventKind) {
        *self.events.entry(event_name(e)).or_default() += 1;
    }
    /// Look at the city, once a day.
    pub(crate) fn look(&mut self, w: &World, defs: &Defs) {
        for (id, b) in w.buildings.iter() {
            let d = defs.b(b.def);
            if let Some(h) = b.house.as_ref().filter(|h| h.people > 0) {
                for n in w.lacks(defs, b, h.tier as usize) {
                    *self.wants.entry(need_name(&n)).or_default() += 1;
                }
            }
            let was = self.buildings.get(&d.id).copied();
            if was == Some(Used::Worked) {
                continue;
            }
            let now = if works(w, defs, id, b) {
                Used::Worked
            } else if b.workers > 0 || d.workers == 0 {
                Used::Staffed
            } else {
                Used::Built
            };
            if was.is_none_or(|u| u < now) {
                self.buildings.insert(d.id.clone(), now);
            }
        }
        for (_, x) in w.walkers.iter() {
            let kind = format!("{:?}", x.kind);
            *self.walkers.entry(kind).or_default() += 1;
        }
    }
    /// Add what another city saw.
    pub fn join(&mut self, o: &Coverage) {
        for (k, u) in &o.buildings {
            let e = self.buildings.entry(k.clone()).or_insert(*u);
            *e = (*e).max(*u);
        }
        for (mine, theirs) in [(&mut self.orders, &o.orders), (&mut self.events, &o.events)] {
            theirs.iter().for_each(|(k, n)| *mine.entry(k).or_default() += n);
        }
        o.walkers.iter().for_each(|(k, n)| *self.walkers.entry(k.clone()).or_default() += n);
    }

    /// Buildings that never did their work, and how far they got.
    pub fn idle(&self, defs: &Defs) -> Vec<(String, Option<Used>)> {
        let state = |d: &BuildingDef| (d.id.clone(), self.buildings.get(&d.id).copied());
        defs.buildings.iter().map(state).filter(|b| b.1 != Some(Used::Worked)).collect()
    }
    pub fn unordered(&self) -> Vec<&'static str> {
        ORDERS.iter().copied().filter(|n| !self.orders.contains_key(n)).collect()
    }
    pub fn unseen(&self) -> Vec<&'static str> {
        EVENTS.iter().copied().filter(|n| !self.events.contains_key(n)).collect()
    }
    pub fn absent(&self) -> Vec<String> {
        WalkerKind::ALL.iter().map(|k| format!("{k:?}")).filter(|n| !self.walkers.contains_key(n)).collect()
    }
    pub fn report(&self, defs: &Defs) -> String {
        let idle = self.idle(defs);
        let line = |what: &str, all: usize, missing: Vec<String>| {
            let rest = if missing.is_empty() { String::new() } else { format!("; not {}", missing.join(", ")) };
            format!("{what}: {} of {all}{rest}\n", all - missing.len())
        };
        let words = |v: Vec<&str>| v.into_iter().map(String::from).collect::<Vec<_>>();
        let state = |(k, u): (String, Option<Used>)| match u {
            None => k,
            Some(u) => format!("{k} ({})", format!("{u:?}").to_lowercase()),
        };
        line("buildings that did their work", defs.buildings.len(), idle.into_iter().map(state).collect())
            + &line("orders given", ORDERS.len(), words(self.unordered()))
            + &line("events", EVENTS.len(), words(self.unseen()))
            + &line("kinds of walkers", WalkerKind::ALL.len(), self.absent())
    }
}

fn need_name(n: &Need) -> String {
    match n {
        Need::Visit(s) => format!("{s:?}"),
        Need::Ware(g) | Need::Luxury(g) => format!("{g:?}"),
        Need::Culture { .. } => "Culture".into(),
        n => format!("{n:?}"),
    }
}

/// Whether a building is doing today what it was built for.
fn works(w: &World, defs: &Defs, id: Id, b: &Building) -> bool {
    let d = defs.b(b.def);
    let houses = || w.buildings.iter().filter(|(_, h)| h.house.as_ref().is_some_and(|h| h.people > 0));
    let covered =
        |radius: i32| houses().any(|(_, h)| footprint(h.at, h.size).any(|p| dist_to_rect(p, b.at, b.size) <= radius));
    let someone = |kind: WalkerKind| w.walkers.iter().any(|(_, x)| x.home == Some(id) && x.kind == kind);
    match &d.kind {
        Kind::House => b.house.as_ref().is_some_and(|h| h.people > 0),
        Kind::Decor | Kind::Wall => true,
        Kind::Well { radius } | Kind::Shrine { radius } => covered(*radius),
        Kind::Cistern { .. } => b.workers > 0 && b.water > 0,
        // Half of a batch cannot be made without the materials for it.
        Kind::Producer { .. } | Kind::Mint { .. } | Kind::Shipyard { .. } => b.workers > 0 && b.progress > 0,
        Kind::Service { trained: true, .. } => b.troupe > 0 && b.roamer.is_some(),
        Kind::Fountain { .. }
        | Kind::Service { .. }
        | Kind::Watch { .. }
        | Kind::Mason { .. }
        | Kind::Tax { .. }
        | Kind::Temple { .. } => b.roamer.is_some(),
        Kind::School { walker, .. } => someone(*walker),
        Kind::Bazaar { .. } | Kind::Store { .. } | Kind::Dock { .. } => b.stock.iter().any(|n| *n > 0),
        Kind::Ferry => w.crossing(id).iter().any(|p| w.map.is_way(*p)),
        Kind::Square => {
            w.walkers.iter().any(|(_, x)| x.kind == WalkerKind::Priest && dist_to_rect(x.tile, b.at, b.size) == 0)
        }
        Kind::Monument { .. } => w.finished(defs, b),
        Kind::Hall => w.legends.champions.iter().any(|c| c.hall == id),
        Kind::Barracks => w.city.companies.iter().any(|c| c.home == id && c.men > 0),
        Kind::Tower { .. } => b.aim.is_some(),
    }
}

#[cfg(test)]
mod tests {
    use crate::Session;
    use sim::*;

    #[test]
    fn nothing_is_covered_until_it_happens() {
        let mut s = Session::new("sandbox", 1).unwrap();
        let defs = s.defs.clone();
        assert_eq!(s.coverage.unordered().len(), super::ORDERS.len());
        assert_eq!(s.coverage.idle(&defs).len(), s.coverage.idle(&defs).iter().filter(|u| u.1.is_none()).count());
        s.command(Command::Tax { rate: 7 }).unwrap();
        s.run(TICKS_PER_DAY * 2).unwrap();
        assert!(!s.coverage.unordered().contains(&"Tax"));
        assert_eq!(s.coverage.unordered().len(), super::ORDERS.len() - 1);
    }

    #[test]
    fn joining_adds_up() {
        let mut a = Session::new("sandbox", 1).unwrap();
        a.command(Command::Tax { rate: 7 }).unwrap();
        let mut b = Session::new("sandbox", 1).unwrap();
        b.command(Command::Tax { rate: 8 }).unwrap();
        a.coverage.join(&b.coverage);
        assert_eq!(a.coverage.orders["Tax"], 2);
        assert!(a.coverage.report(&a.defs).contains("orders given: 1 of"));
    }
}
