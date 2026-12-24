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
    MoreFood,
    Ware(Good),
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
    ShortOfWorkers {
        have: i32,
        need: i32,
    },
    OnFire,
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
    StoreFull,
    NoShoal,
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
            Reason::NoWorkersLinked => "Its road does not lead to any inhabited house, so nobody can come to work.",
            Reason::OnFire => "It is on fire!",
            Reason::NobodyHome => "Empty. Settlers will come while the city's mood is fair.",
            Reason::FinestHouse => "The finest house this city can support.",
            Reason::NoCisternInReach => "No cistern is within reach.",
            Reason::CisternEmpty => "The cistern is empty. Rain falls from November to March.",
            Reason::NothingToSell => "The stalls are bare. Is there food in a granary it can reach?",
            Reason::StoreFull => "It is full.",
            Reason::NoShoal => "No fishing ground can be reached by boat.",
            Reason::ExportsNothing => "No goods are marked for trade. See the trade advisor.",
            Reason::SeaClosed => "Ships stay in port until April.",
            Reason::MonumentDone => "Finished, and the pride of the city.",
            Reason::NoFarLanding => "It needs a second landing with a road across the water.",
            Reason::NoCompany => "No company has been raised. See the army page.",
            Reason::NoPerformers => "Nobody to perform here. A school must train and send them.",
            Reason::Shut => "Closed by your order. Nobody works here until you open it again.",
            Reason::Closed => "No route is open. See the world map on the trade page.",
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
                return t!("Waits for {units} more measures of {good:low}.", units, good = good.label());
            }
            Reason::Building { text, percent } => return t!("{text} {percent}% done.", text, percent),
        };
        tr(plain).into_owned()
    }
}
impl Need {
    pub fn text(&self) -> String {
        let plain = match self {
            Need::Water => "water: a well nearby, or water carriers",
            Need::SweetWater => "sweet water from a fountain house",
            Need::Food => "food from a bazaar seller",
            Need::MoreFood => "a second kind of food",
            Need::Visit(Service::Faith) => "a shrine nearby, or a visiting priestess",
            Need::Visit(Service::Healer) => "a visiting healer",
            Need::Visit(Service::Sweet) => "sweet water",
            Need::Beauty => "pleasanter surroundings",
            Need::Ware(g) => return t!("{good:low} from a bazaar seller", good = g.label()),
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
            Kind::Producer { inputs, output, harvest, boat } => {
                for (good, _) in inputs.iter().filter(|(g, _)| b.stock[g.i()] == 0) {
                    out.push(Reason::NoRawMaterial { good: *good });
                }
                if b.stock[output.0.i()] >= 200 && b.courier.is_none() {
                    out.push(Reason::NowhereToDeliver { good: output.0 });
                }
                if *boat && self.map.shoals.is_empty() {
                    out.push(Reason::NoShoal);
                }
                if let Some(m) = harvest {
                    out.push(Reason::WaitsForHarvest { month: *m });
                }
            }
            Kind::Store { food, capacity }
                if Good::ALL
                    .iter()
                    .filter(|g| g.is_food() == *food)
                    .all(|g| store_room(b, *food, *capacity, *g) < LOAD) =>
            {
                out.push(Reason::StoreFull)
            }
            Kind::Bazaar { .. } if b.stock.iter().sum::<i32>() == 0 => out.push(Reason::NothingToSell),
            Kind::Dock => {
                if !defs.partners.iter().zip(&self.city.routes).any(|(p, r)| p.sea && r.open) {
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

    /// The most useful true thing this walker could say.
    pub fn walker_line(&self, _: &Defs, w: &Walker) -> String {
        let near: Vec<&House> = {
            let mut ids: Vec<Id> = area(&self.map, w.tile, 1, 3).filter_map(|p| self.map.building_at(p)).collect();
            ids.sort();
            ids.dedup();
            ids.iter().filter_map(|i| self.buildings.get(*i)?.house.as_ref()).filter(|h| h.people > 0).collect()
        };
        match w.job {
            Job::FightFire { .. } => return tr("Fire! Make way there, bring water!").into_owned(),
            Job::Settle { .. } => {
                return t!("They say {city} has room for honest hands.", city = self.city.name);
            }
            Job::GoGather { .. } | Job::BringHome if w.kind == WalkerKind::WaterBoat => {
                return tr(
                    "Lead funnel down, wait for the salt to clear, and there it is: sweet water from the sea bed.",
                )
                .into_owned();
            }
            Job::Revel { .. } => return tr("Up to the square! Today nobody works and everybody eats.").into_owned(),
            Job::Errand { laden: true, .. } => {
                return tr("Home before it gets heavy. There is a pot waiting.").into_owned();
            }
            Job::GoGather { .. } => return tr("The shoals are running. Melqart fill our nets!").into_owned(),
            Job::BringHome => return tr("A fair catch today. Mind the gulls.").into_owned(),
            Job::ShipIn | Job::ShipOut | Job::Barter { .. } if w.kind.is_vessel() => {
                return tr("Fair winds and full holds, if your storehouse can manage it.").into_owned();
            }
            Job::Raid { .. } => return tr("Take what shines, burn what does not!").into_owned(),
            Job::Stand { .. } => return tr("Shields up. Let them come to us.").into_owned(),
            _ => {}
        }
        if w.kind == WalkerKind::Caravan {
            return tr("Forty days of dust, and all for your fine goods.").into_owned();
        }
        if w.kind == WalkerKind::Raider {
            return tr("Run! We have enough!").into_owned();
        }
        if w.kind.is_soldier() {
            return tr("Back to the barracks, and to supper.").into_owned();
        }
        // The nose knows first.
        if self.stench[self.map.i(w.tile)] > 4 {
            return tr("Phew! That purple may be fit for kings, but not the smell of it.").into_owned();
        }
        if near.iter().any(|h| h.hungry) {
            return tr("People on this street are going hungry, governor.").into_owned();
        }
        match w.kind {
            WalkerKind::Thief => return tr("Nothing to see here. Good day!").into_owned(),
            WalkerKind::Homeless => {
                return tr("Our house went down in the world, and there was no room for us.").into_owned();
            }
            WalkerKind::Emigrant => {
                // The worst of the city's troubles, in the leaver's own words.
                let worst = MoodCause::ALL.iter().min_by_key(|c| self.city.causes[c.i()]).unwrap();
                let why = match worst {
                    MoodCause::Tax => "The taxes here would strip a miser. We are leaving.",
                    MoodCause::Wages => "They pay better elsewhere. We are leaving.",
                    MoodCause::Jobs => "There is no work for me here. We are leaving.",
                    MoodCause::Hunger => "My children are hungry. We are leaving.",
                    MoodCause::Envy => "Palaces for some, reeds for us. We are leaving.",
                    _ => "There is no life for us here. We are leaving.",
                };
                return tr(why).into_owned();
            }
            WalkerKind::BasketBoy => {
                return tr("The donkey gets the road, and I get the basket.").into_owned();
            }
            WalkerKind::Cart | WalkerKind::Porter | WalkerKind::Buyer => {
                return match w.cargo {
                    Some((g, n)) => {
                        t!("{n} measures of {good:low}, and my back feels each one.", n, good = g.label())
                    }
                    None => tr("Empty-handed for now, but there is always another load.").into_owned(),
                };
            }
            WalkerKind::Watchman if near.iter().any(|h| h.crime > 500) => {
                return tr("There are thieves about. Idle hands and sour faces.").into_owned();
            }
            WalkerKind::Healer if near.iter().any(|h| h.sickness > 500) => {
                return tr("Fever is close on this street. I came none too soon.").into_owned();
            }
            WalkerKind::Seller if near.iter().any(|h| h.tier >= 3 && h.stock[Good::Pottery.i()] == 0) => {
                return tr("They keep asking me for good pottery, and I have none to sell.").into_owned();
            }
            WalkerKind::TaxClerk if self.city.tax_rate > 12 => {
                return tr("They pay, but you should hear what they say about you.").into_owned();
            }
            _ => {}
        }
        if self.jobless_percent() > 20 && self.city.people > 100 {
            return tr("Too many of us have no work.").into_owned();
        }
        if self.city.workforce < self.city.jobs * 8 / 10 {
            return tr("More work than hands in this city. We could use new neighbours.").into_owned();
        }
        let line = match w.kind {
            WalkerKind::WaterCarrier => "Sweet water! Fresh from the cistern!",
            WalkerKind::Priest => "Astarte keep this house and all within it.",
            WalkerKind::Healer => "Eshmun's hand is on this city. Everyone looks well.",
            WalkerKind::Musician => "A song for your supper? No, for theirs!",
            WalkerKind::Woodcutter => "Cedar smells sweeter than any temple. Mind your head!",
            WalkerKind::Scribe => "Twenty-two letters. A child can learn them in a summer.",
            WalkerKind::Athlete => "Wrestling at the ground today! Melqart loves a strong arm.",
            WalkerKind::Host => "The hall is swept and the wine is mixed. Come and sing!",
            WalkerKind::Watchman => "All quiet. No smoke but the cooking fires.",
            WalkerKind::Mason => "Sound walls, straight beams. I like this street.",
            WalkerKind::TaxClerk => "A fair rate, fairly weighed.",
            WalkerKind::Seller => "Fish, barley, cheese! Bring your own jar!",
            _ => "A good day to you, governor.",
        };
        tr(line).into_owned()
    }
}
