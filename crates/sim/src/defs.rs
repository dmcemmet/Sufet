//! Rules read from data files. The simulation never opens files itself.
use crate::types::*;
use serde::{Deserialize, Serialize};

simple_enum!(Category {
    Housing = "Housing and roads", Food = "Food", Water = "Water", Industry = "Industry",
    Storage = "Storage and trade", Safety = "Safety and health", Faith = "Religion",
    Culture = "Culture and government", Beauty = "Beautification",
});

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Site {
    /// Any dry land.
    Land,
    /// Fertile plain under at least half of the footprint.
    Fertile,
    /// At least one tile over groundwater.
    Groundwater,
    /// On the waterline: some land, and some water beneath or beside it.
    Shore,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Kind {
    House,
    Decor,
    /// Water for every house within the radius.
    Well {
        radius: i32,
    },
    /// Faith for every house within the radius.
    Shrine {
        radius: i32,
    },
    Cistern {
        capacity: i32,
        area: i32,
    },
    /// Sends water carriers, drawing on a cistern within `reach`.
    Fountain {
        reach: i32,
        range: u16,
    },
    Service {
        service: Service,
        walker: WalkerKind,
        range: u16,
    },
    Watch {
        range: u16,
    },
    Mason {
        range: u16,
    },
    Tax {
        range: u16,
    },
    Bazaar {
        range: u16,
    },
    Producer {
        input: Option<(Good, i32)>,
        output: (Good, i32),
        harvest: Option<u8>,
        boat: bool,
    },
    Store {
        food: bool,
        capacity: i32,
    },
    Dock,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BuildingDef {
    pub id: String,
    pub name: String,
    pub category: Category,
    pub size: i16,
    pub cost: i32,
    #[serde(default)]
    pub workers: i32,
    #[serde(default)]
    pub sector: Option<Sector>,
    #[serde(default = "land")]
    pub site: Site,
    /// Value beside the building, loss per tile of distance, and reach.
    #[serde(default)]
    pub desirability: (i32, i32, i32),
    /// Points per day towards the 1000 that start a fire, or a collapse.
    #[serde(default)]
    pub fire: i32,
    #[serde(default)]
    pub damage: i32,
    pub kind: Kind,
    pub text: String,
}
fn land() -> Site {
    Site::Land
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TierDef {
    pub name: String,
    pub people: i32,
    pub desirability: i32,
    /// Shekels per year at a 10% rate.
    pub tax: i32,
    pub fire: i32,
    /// 0 none, 1 any water, 2 sweet water.
    pub water: u8,
    pub foods: usize,
    #[serde(default)]
    pub goods: Vec<Good>,
    #[serde(default)]
    pub services: Vec<Service>,
}

/// Terms on which merchants trade one good.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Market {
    pub good: Good,
    /// What merchants pay for a load, and what they ask for one.
    pub sell: i32,
    pub buy: i32,
    /// Loads a year, in each direction.
    pub quota: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rules {
    pub start_money: i32,
    pub debt_limit: i32,
    pub road_cost: i32,
    pub clear_cost: i32,
    pub gatepost_cost: i32,
    /// Percent of the people who work.
    pub workforce: i32,
    /// The king's rate: shekels a year for ten workers.
    pub wage: i32,
    /// Units per person per year.
    pub food_use: i32,
    pub goods_use: i32,
    /// Jars per person per year, and per roofed or paved tile per year.
    pub water_use: i32,
    pub rain_yield: i32,
    pub upgrade_days: u8,
    pub decline_days: u8,
    /// How long a house remembers a visit, in days.
    pub service_days: u8,
    pub market: Vec<Market>,
    pub ship_loads: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Defs {
    pub buildings: Vec<BuildingDef>,
    pub tiers: Vec<TierDef>,
    pub rules: Rules,
}
impl Defs {
    pub fn find(&self, id: &str) -> Option<usize> {
        self.buildings.iter().position(|b| b.id == id)
    }
    pub fn b(&self, i: u16) -> &BuildingDef {
        &self.buildings[i as usize]
    }
    /// Problems a rules author should hear about. Empty means valid.
    pub fn problems(&self) -> Vec<String> {
        let mut out = vec![];
        let made: Vec<Good> = self
            .buildings
            .iter()
            .filter_map(|b| if let Kind::Producer { output, .. } = &b.kind { Some(output.0) } else { None })
            .collect();
        for (i, b) in self.buildings.iter().enumerate() {
            if self.find(&b.id) != Some(i) {
                out.push(format!("building id '{}' is used twice", b.id));
            }
            if b.workers > 0 && b.sector.is_none() {
                out.push(format!("'{}' has workers but no sector", b.id));
            }
            if let Kind::Producer { input: Some((g, _)), .. } = &b.kind
                && !made.contains(g)
            {
                out.push(format!("'{}' needs {} but nothing makes it", b.id, g.label()));
            }
        }
        for t in &self.tiers {
            for g in &t.goods {
                if !made.contains(g) {
                    out.push(format!("house '{}' needs {} but nothing makes it", t.name, g.label()));
                }
            }
            if t.foods > made.iter().filter(|g| g.is_food()).count() {
                out.push(format!("house '{}' needs more foods than exist", t.name));
            }
        }
        if !self.buildings.iter().any(|b| b.kind == Kind::House) {
            out.push("no house building".into());
        }
        out
    }
}

simple_enum!(WalkerKind {
    Settler = "Settler", Emigrant = "Emigrant", Homeless = "Homeless family", WaterCarrier = "Water carrier", Priest = "Priestess",
    Healer = "Healer", Musician = "Musician", Watchman = "Watchman", Mason = "Mason",
    TaxClerk = "Tax clerk", Seller = "Bazaar seller", Buyer = "Bazaar buyer", Cart = "Cart-pusher",
    Porter = "Dock porter", Thief = "Thief", FishingBoat = "Fishing boat", Merchantman = "Merchant ship",
});
impl WalkerKind {
    pub fn is_vessel(self) -> bool {
        matches!(self, WalkerKind::FishingBoat | WalkerKind::Merchantman)
    }
    pub fn is_roamer(self) -> bool {
        use WalkerKind::*;
        matches!(self, WaterCarrier | Priest | Healer | Musician | Watchman | Mason | TaxClerk | Seller)
    }
}
