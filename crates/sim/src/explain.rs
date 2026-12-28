//! "Why?" One set of reasons for the panel, the advisors, the walkers and tests.
use crate::*;
use serde::{Deserialize, Serialize};
use words::{t, tr};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Need {
    Water,
    SweetWater,
    Food,
    /// More kinds of food than the house has.
    MoreFood {
        have: u8,
        want: u8,
    },
    Ware(Good),
    /// A ware that only the merchant of a luxury market brings.
    Luxury(Good),
    Visit(Service),
    /// More kinds of culture.
    Culture {
        have: u8,
        want: u8,
    },
    Beauty,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(tag = "reason", rename_all = "snake_case")]
pub enum Reason {
    NoRoad,
    NoWorkersLinked,
    /// A storehouse that caravans cannot get to.
    NoMainRoad,
    ShortOfWorkers {
        have: i32,
        need: i32,
    },
    OnFire,
    /// The household lies ill.
    Ill,
    /// These may happen on any day now.
    FireSoon,
    CollapseSoon,
    FeverSoon,
    NobodyHome,
    /// Missing for the tier the house has now: it will decline.
    Losing {
        need: Need,
        days_left: i32,
    },
    /// Missing for the next tier.
    Wants {
        need: Need,
        tier: String,
    },
    FinestHouse,
    NoCisternInReach,
    CisternEmpty,
    NoRawMaterial {
        good: Good,
    },
    NowhereToDeliver {
        good: Good,
    },
    NothingToSell,
    NoLuxuries,
    StoreFull,
    NoShoal,
    NoGame,
    ExportsNothing,
    SeaClosed,
    WaitsForHarvest {
        month: u8,
    },
    /// A monument or a ship waits for these units.
    NeedsMaterial {
        good: Good,
        units: i32,
    },
    /// The work in hand, and how far it is, in percent.
    Building {
        text: String,
        percent: i32,
    },
    MonumentDone,
    /// Nobody watches a tomb: how far thieves have dug, in percent.
    Unguarded {
        percent: i32,
    },
    /// A landing without another across the water.
    NoFarLanding,
    NoCompany,
    /// A place of performance without anybody to perform.
    NoPerformers,
    /// The buyers of a bazaar cannot keep up.
    BuyersLate,
    /// No trade route is open.
    Closed,
    /// The governor has shut this workplace.
    Shut,
    Working,
}

impl Reason {
    pub fn is_problem(&self) -> bool {
        !matches!(
            self,
            Reason::Working
                | Reason::WaitsForHarvest { .. }
                | Reason::FinestHouse
                | Reason::Wants { .. }
                | Reason::SeaClosed
                | Reason::Shut
                | Reason::Building { .. }
                | Reason::MonumentDone
                | Reason::NeedsMaterial { .. }
        )
    }
    pub fn text(&self) -> String {
        let plain = match self {
            Reason::NoRoad => "No road reaches this place.",
            Reason::NoWorkersLinked => {
                "Its road does not lead to any inhabited house, so nobody can come to work here."
            }
            Reason::NoMainRoad => "Caravans cannot get here: no road joins it to the main road.",
            Reason::OnFire => "It is on fire!",
            Reason::Ill => "The people here have a fever, and the neighbours may catch it. A healer ends it.",
            Reason::FireSoon => "It may catch fire any day now, unless a watchman passes.",
            Reason::CollapseSoon => "It may collapse any day now, unless a mason passes.",
            Reason::FeverSoon => "Fever may break out here any day now, unless a healer passes.",
            Reason::NobodyHome => "Empty. Settlers will come while the city's mood is fair.",
            Reason::FinestHouse => "The finest house this city can support.",
            Reason::NoCisternInReach => "No cistern is within reach.",
            Reason::CisternEmpty => "The cistern is empty. Rain falls from November to March.",
            Reason::NoLuxuries => {
                "The stalls are bare. Great houses want jars, oil, clothing, bronze and purple. Is there any in a storehouse?"
            }
            Reason::BuyersLate => {
                "The buyers cannot keep up with so many goods. Build another bazaar, or a store closer to this one."
            }
            Reason::NothingToSell => "The stalls are bare. Is there food in a granary it can reach?",
            Reason::StoreFull => "It is full.",
            Reason::NoShoal => "No fishing ground can be reached by boat.",
            Reason::NoGame => "No wild animals live near enough. Herds keep away from houses.",
            Reason::ExportsNothing => "No goods are marked for trade. See the Trade page.",
            Reason::SeaClosed => "Ships stay in port until April.",
            Reason::MonumentDone => "Finished, and the pride of the city.",
            Reason::NoFarLanding => "It needs a second landing with a road across the water.",
            Reason::NoCompany => "No company has been raised. See the Army page.",
            Reason::NoPerformers => "Nobody to perform here. A school must train and send them.",
            Reason::Shut => "Closed by your order. Nobody works here until you open it again.",
            Reason::Closed => "No route is open. See the World page.",
            Reason::Working => "All is well here.",
            Reason::ShortOfWorkers { have, need } => return t!("Short of workers: {have} of {need}.", have, need),
            Reason::Losing { need, days_left } => {
                let (need, n) = (need.text(), days_left);
                return t!("Going without {need}. It will decline in {n} {n|day|days}.", need, n);
            }
            Reason::Wants { need, tier } => return t!("To become a {tier:low}: {need}.", need = need.text(), tier),
            Reason::NoRawMaterial { good } => return t!("Waiting for {good:low}.", good = good.label()),
            Reason::NowhereToDeliver { good } => {
                return t!("Nowhere to deliver {good:low}. Build a store, or make room in one.", good = good.label());
            }
            Reason::WaitsForHarvest { month } => {
                return t!("The harvest comes in {month}.", month = MONTHS[*month as usize]);
            }
            Reason::Unguarded { percent } => {
                return t!("No watchman passes, and thieves are digging: {percent}% of the way in.", percent);
            }
            Reason::NeedsMaterial { good, units } => {
                return t!("Still needed: {good:low}, {n}.", good = good.label(), n = good.amount(*units));
            }
            Reason::Building { text, percent } => return t!("{text} {percent}% done.", text, percent),
        };
        tr(plain).into_owned()
    }
}
/// Reasons as points of a list, each with what stands under it. What a house needs is
/// told once: a heading, and the needs below it.
pub fn points(reasons: &[Reason]) -> Vec<(&Reason, String, Vec<String>)> {
    let mut out: Vec<(&Reason, String, Vec<String>)> = vec![];
    let of = |losing: bool| -> Vec<Need> {
        let needs = reasons.iter().filter_map(|r| match r {
            Reason::Losing { need, .. } if losing => Some(*need),
            Reason::Wants { need, .. } if !losing => Some(*need),
            _ => None,
        });
        needs.collect()
    };
    for r in reasons {
        let (losing, head) = match r {
            Reason::Losing { days_left: n, .. } => {
                (true, t!("The house will decline in {n} {n|day|days}. Missing:", n))
            }
            Reason::Wants { tier, .. } => (false, t!("To become a {tier:low} it needs:", tier)),
            _ => {
                out.push((r, r.text(), vec![]));
                continue;
            }
        };
        if out.iter().any(|o| std::mem::discriminant(o.0) == std::mem::discriminant(r)) {
            continue;
        }
        let needs = of(losing);
        out.push(if needs.len() == 1 { (r, r.text(), vec![]) } else { (r, head, summed(&needs)) });
    }
    out
}
/// Needs in words, with those that come from the same hands on one line.
fn summed(needs: &[Need]) -> Vec<String> {
    let mut out = vec![];
    let from = |n: &Need| match n {
        Need::Ware(g) => Some((0, g.label())),
        Need::Luxury(g) => Some((1, g.label())),
        Need::Visit(Service::Faith | Service::Healer | Service::Sweet) => None,
        Need::Visit(s) => Some((2, s.label())),
        _ => None,
    };
    for (i, need) in needs.iter().enumerate() {
        let Some((whom, _)) = from(need) else {
            out.push(need.text());
            continue;
        };
        let same = |n: &Need| from(n).filter(|f| f.0 == whom).map(|f| words::low(&tr(f.1)));
        if needs[..i].iter().any(|n| same(n).is_some()) {
            continue;
        }
        let all: Vec<String> = needs.iter().filter_map(same).collect();
        let list = all.join(", ");
        out.push(match whom {
            _ if all.len() == 1 => need.text(),
            0 => t!("from a bazaar seller: {list}", list),
            1 => t!("from a luxury market: {list}", list),
            _ => t!("visits: {list}", list),
        });
    }
    out
}
impl Need {
    pub fn text(&self) -> String {
        let plain = match self {
            Need::Water => "water: a well nearby, or water carriers",
            Need::SweetWater => "sweet water from a fountain house",
            Need::Food => "food from a bazaar seller",
            Need::MoreFood { want: 2, .. } => "a second kind of food",
            Need::MoreFood { have, want } => return t!("more kinds of food, {have} of {want}", have, want),
            Need::Visit(Service::Faith) => "a shrine nearby, or a visiting priestess",
            Need::Visit(Service::Healer) => "a visiting healer",
            Need::Visit(Service::Sweet) => "sweet water",
            Need::Beauty => "pleasanter surroundings",
            Need::Ware(g) => return t!("{good:low} from a bazaar seller", good = g.label()),
            Need::Luxury(g) => return t!("{good:low} from a luxury market", good = g.label()),
            Need::Culture { have, want } if *want == 1 => {
                return t!(
                    "one kind of culture, {have} of {want}: music, letters, games or a banquet hall",
                    have,
                    want
                );
            }
            Need::Culture { have, want } => {
                return t!(
                    "more kinds of culture, {have} of {want}: music, letters, games or a banquet hall",
                    have,
                    want
                );
            }
            Need::Visit(s) => return t!("a visit: {service:low}", service = s.label()),
        };
        tr(plain).into_owned()
    }
}

impl World {
    /// Why a building is as it is, most urgent first. Never empty.
    pub fn explain(&self, defs: &Defs, id: Id) -> Vec<Reason> {
        let Some(b) = self.buildings.get(id) else { return vec![] };
        let d = defs.b(b.def);
        let mut out = vec![];
        if b.burning > 0 {
            out.push(Reason::OnFire);
        } else if b.fire >= RISK_FULL {
            out.push(Reason::FireSoon);
        }
        if b.damage >= RISK_FULL {
            out.push(Reason::CollapseSoon);
        }
        match &b.house {
            Some(h) if h.ill > 0 => out.push(Reason::Ill),
            Some(h) if h.sickness >= RISK_FULL => out.push(Reason::FeverSoon),
            _ => {}
        }
        if let Some(h) = &b.house {
            if b.door.is_none() {
                out.push(Reason::NoRoad);
            }
            if h.people == 0 {
                // Nobody can come without a road, so do not promise it.
                if b.door.is_some() {
                    out.push(Reason::NobodyHome);
                }
                return out;
            }
            for need in self.lacks(defs, b, h.tier as usize) {
                out.push(Reason::Losing { need, days_left: (defs.rules.decline_days - h.bad_days) as i32 });
            }
            match defs.next_tier(h.tier).map(|t| &defs.tiers[t as usize]) {
                Some(t) => {
                    for need in self.lacks(defs, b, h.tier as usize + 1) {
                        if !out.iter().any(|r| matches!(r, Reason::Losing { need: n, .. } if *n == need)) {
                            out.push(Reason::Wants { need, tier: t.name.clone() });
                        }
                    }
                }
                None => out.push(Reason::FinestHouse),
            }
            if out.is_empty() {
                out.push(Reason::Working);
            }
            return out;
        }
        if self.finished(defs, b) {
            return match self.digging(defs, b) {
                Some(percent) if percent > 35 => vec![Reason::Unguarded { percent }],
                _ => vec![Reason::MonumentDone],
            };
        }
        if b.closed {
            out.push(Reason::Shut);
            return out;
        }
        if d.workers > 0 {
            if b.door.is_none() {
                out.push(Reason::NoRoad);
            } else if !b.linked {
                out.push(Reason::NoWorkersLinked);
            } else if b.workers < d.workers {
                out.push(Reason::ShortOfWorkers { have: b.workers, need: d.workers });
            }
        }
        match &d.kind {
            Kind::Cistern { .. } if b.water < 50 => out.push(Reason::CisternEmpty),
            Kind::Fountain { reach, .. } => match self.cistern_for(defs, b.at, b.size, *reach) {
                None => out.push(Reason::NoCisternInReach),
                Some(c) if self.buildings.get(c).unwrap().water < 50 => out.push(Reason::CisternEmpty),
                _ => {}
            },
            Kind::Monument { stages, .. } => {
                let s = &stages[b.stage as usize];
                self.explain_materials(defs, b, &s.text, s.days * d.workers, &mut out);
            }
            Kind::Shipyard { days, war, .. } => {
                let text = if *war { "A war galley is on the slip." } else { "A merchant ship is on the slip." };
                self.explain_materials(defs, b, text, days * d.workers, &mut out);
            }
            Kind::Mint { input: (good, _), .. } if b.stock[good.i()] == 0 => {
                out.push(Reason::NoRawMaterial { good: *good })
            }
            Kind::Service { trained: true, .. } if b.troupe == 0 => out.push(Reason::NoPerformers),
            Kind::Ferry if self.crossing(id).is_empty() => out.push(Reason::NoFarLanding),
            Kind::Barracks => {
                let mine = || self.city.companies.iter().filter(|c| c.home == id);
                if mine().count() == 0 {
                    out.push(Reason::NoCompany);
                } else if b.stock[Good::Weapons.i()] < LOAD && self.arms_wanted(id) > 0 {
                    out.push(Reason::NoRawMaterial { good: Good::Weapons });
                }
            }
            Kind::Producer { inputs, output, harvest, boat, hunt } => {
                for (good, _) in inputs.iter().filter(|(g, _)| b.stock[g.i()] == 0) {
                    out.push(Reason::NoRawMaterial { good: *good });
                }
                if b.stock[output.0.i()] >= 200 && b.courier.is_none() {
                    out.push(Reason::NowhereToDeliver { good: output.0 });
                }
                if *boat && self.map.shoals.is_empty() {
                    out.push(Reason::NoShoal);
                }
                if *hunt && !self.has_game(b.at) {
                    out.push(Reason::NoGame);
                }
                if let Some(m) = harvest {
                    out.push(Reason::WaitsForHarvest { month: *m });
                }
            }
            Kind::Store { food: false, .. } if self.cut_off(defs) => out.push(Reason::NoMainRoad),
            Kind::Store { food, capacity }
                if Good::ALL
                    .iter()
                    .filter(|g| g.is_food() == *food)
                    .all(|g| store_room(b, *food, *capacity, *g) < LOAD) =>
            {
                out.push(Reason::StoreFull)
            }
            Kind::Bazaar { fine, .. } if b.stock.iter().sum::<i32>() == 0 => {
                out.push(if *fine { Reason::NoLuxuries } else { Reason::NothingToSell })
            }
            // Goods lie in the stores, and the stall is without most of them.
            Kind::Bazaar { .. }
                if {
                    let wares = self.wares(defs, id);
                    let late = wares.iter().filter(|w| w.here == 0 && w.supply == Supply::Waits).count();
                    late >= 3 && late * 2 >= wares.iter().filter(|w| w.stored > 0).count()
                } =>
            {
                out.push(Reason::BuyersLate)
            }
            Kind::Dock { .. } => {
                if !defs.partners.iter().zip(&self.city.routes).any(|(p, r)| self.by_sea(p) && r.open) {
                    out.push(Reason::Closed);
                }
                if self.city.trade.iter().all(|t| *t == Trade::None) {
                    out.push(Reason::ExportsNothing);
                }
                if self.date().is_rainy() {
                    out.push(Reason::SeaClosed);
                }
            }
            _ => {}
        }
        if out.is_empty() {
            out.push(Reason::Working);
        }
        out
    }

    fn explain_materials(&self, defs: &Defs, b: &Building, text: &str, work: i32, out: &mut Vec<Reason>) {
        let before = out.len();
        for (good, n) in self.materials(defs, b) {
            let units = n - b.stock[good.i()];
            if units > 0 {
                out.push(Reason::NeedsMaterial { good: *good, units });
            }
        }
        if out.len() == before {
            out.push(Reason::Building { text: text.into(), percent: b.progress * 100 / work.max(1) });
        }
    }
}
