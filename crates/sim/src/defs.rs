//! Rules read from data files. The simulation never opens files itself.
use crate::nations::Stance;
use crate::types::*;
use serde::{Deserialize, Serialize};

simple_enum!(Category {
    Housing = "Housing and roads", Food = "Food", Water = "Water", Raw = "Mines and raw materials", Industry = "Workshops",
    Storage = "Storage and trade", Safety = "Safety and health", Faith = "Religion",
    Culture = "Culture and government", Beauty = "Beautification", Army = "Army and walls", Works = "Great works",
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
    /// Cut into bare rock: at least half of the footprint. A mine must also lie
    /// over a tile that holds its ore.
    Rock,
    Copper,
    Iron,
    Silver,
    /// With at least four trees within three tiles.
    Trees,
    /// Clay ground under at least half of the footprint. On old maps, which show
    /// none, any dry land will do.
    Clay,
}
impl Site {
    /// Cut into rock, on which nothing else can be built.
    pub fn in_rock(self) -> bool {
        matches!(self, Site::Rock | Site::Copper | Site::Iron | Site::Silver)
    }
}

/// One step in the building of a monument.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Stage {
    pub text: String,
    /// Units of each material that must be brought first.
    pub needs: Vec<(Good, i32)>,
    /// Days the work takes with every post filled.
    pub days: i32,
}
/// What the city gains from a finished monument.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Boon {
    /// Counts as four temples of the god, and serves every house.
    Worship(God),
    /// Taxes bring in this many percent more.
    Rule(i32),
    /// Every partner trades this many percent more.
    Harbour(i32),
    /// The people honour the dead who rest here, while nobody robs them.
    Ancestors,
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
        /// Jars that a boat brings each time from a spring in the sea.
        #[serde(default)]
        boats: i32,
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
        /// Performers must first be trained in a school.
        #[serde(default)]
        trained: bool,
    },
    /// Trains performers and sends them to the places where they appear.
    School {
        service: Service,
        walker: WalkerKind,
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
    /// Sells food and wares to the houses; a fine one, luxuries to the great houses alone.
    Bazaar {
        range: u16,
        #[serde(default)]
        fine: bool,
    },
    /// Sends priestesses, and pleases one god.
    Temple {
        god: God,
        range: u16,
    },
    Producer {
        /// All of these are needed. Units a year, as for the output.
        inputs: Vec<(Good, i32)>,
        output: (Good, i32),
        harvest: Option<u8>,
        boat: bool,
        /// Hunters bring it home from the wild.
        #[serde(default)]
        hunt: bool,
    },
    /// Turns silver ore into money.
    Mint {
        input: (Good, i32),
        /// Shekels struck from one load.
        pays: i32,
    },
    Store {
        food: bool,
        capacity: i32,
    },
    /// Merchant ships call here. Its quay has bays like a storehouse.
    Dock {
        capacity: i32,
    },
    /// One end of a crossing. Two of them on facing shores make a ferry.
    Ferry,
    /// Where festivals are held.
    Square,
    /// Builds the city's own ships: merchantmen, or galleys for war.
    Shipyard {
        #[serde(default)]
        war: bool,
        needs: Vec<(Good, i32)>,
        days: i32,
    },
    Monument {
        stages: Vec<Stage>,
        boon: Boon,
    },
    Barracks,
    /// Where a hero lives.
    Hall,
    /// Its guards shoot at raiders within the range.
    Tower {
        range: i32,
    },
    Wall,
}

simple_enum!(
    /// Sounds of work and of life. Only the player's ear needs them, but the data
    /// files name them. Each is `at_<name>.ogg`.
    Noise {
        Hammer = "hammer", Furnace = "furnace", Strike = "strike", Pick = "pick", Chisel = "chisel", Axe = "axe", Saw = "saw", Loom = "loom", Wheel = "wheel", Press = "press", Splash = "splash", Pour = "pour", Dig = "dig", Rustle = "rustle", Jars = "jars", Mortar = "mortar", Oars = "oars", Cart = "cart", March = "march", Clash = "clash", Crackle = "crackle", Thunder = "thunder", Man = "man", ManCross = "man_cross", Woman = "woman", WomanCross = "woman_cross", Child = "child", Market = "market", Pupils = "pupils", Cheer = "cheer", Chant = "chant", Strings = "strings", Goats = "goats", Sheep = "sheep", Donkey = "donkey", Dog = "dog", Gulls = "gulls", Roar = "roar", Hiss = "hiss"
    }
);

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
    /// How badly it smells. The wind carries the smell.
    #[serde(default)]
    pub stench: i32,
    /// A plot for the great families, with house tiers of its own.
    #[serde(default)]
    pub elite: bool,
    /// Cannot be bought: the city must earn each one.
    #[serde(default)]
    pub granted: bool,
    /// What is heard there while it works. Nothing in the city depends on it.
    #[serde(default)]
    pub sound: Option<Noise>,
    pub kind: Kind,
    pub text: String,
}
impl BuildingDef {
    /// A granary or a storehouse.
    pub fn is_dock(&self) -> bool {
        matches!(self.kind, Kind::Dock { .. })
    }
    pub fn is_store(&self) -> bool {
        matches!(self.kind, Kind::Store { .. })
    }
    /// Someone goes out to bring the goods home: a boat, woodcutters or hunters.
    pub fn gathers(&self) -> bool {
        matches!(self.kind, Kind::Producer { boat, hunt, .. } if boat || hunt || self.site == Site::Trees)
    }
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
    /// How many kinds of culture must visit.
    #[serde(default)]
    pub culture: usize,
    /// Homes of the great families. They do not work for wages.
    #[serde(default)]
    pub elite: bool,
}

/// Terms on which a partner buys or sells one good.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Offer {
    pub good: Good,
    /// Shekels for a load.
    pub price: i32,
    /// Loads a year.
    pub loads: i32,
}
/// A city or land abroad that will trade once the route is opened.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Partner {
    pub id: String,
    pub name: String,
    pub text: String,
    /// By ship if true, by donkey caravan if not.
    pub sea: bool,
    /// Shekels to open the route. A free route is open from the start.
    pub cost: i32,
    /// Year BCE from which it can be reached.
    pub since: u32,
    /// Year BCE after which it is no more. 0 if it outlasts the game.
    #[serde(default)]
    pub until: u32,
    /// Place on the chart: longitude and latitude in tenths of a degree.
    pub at: (i32, i32),
    /// The mark on the map: `ornament/nation/…`.
    pub mark: String,
    /// The dress of their soldiers: `walker/…`.
    pub dress: String,
    /// Fighting men, and riches from 1 to 5.
    pub might: i32,
    pub wealth: i32,
    /// Comes by land, but has the ships of others to shut a harbour.
    #[serde(default)]
    pub fleet: bool,
    /// Missions in which their army already stands on our side of the sea.
    #[serde(default)]
    pub ashore: Vec<String>,
    /// Months on the march, one way.
    pub months: u32,
    pub stance: Stance,
    /// Not there until the city, or its founder, has planted it.
    #[serde(default)]
    pub colony: bool,
    /// What they buy from the city, and what they sell to it.
    pub buys: Vec<Offer>,
    pub sells: Vec<Offer>,
}

/// What a venture is for.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Prize {
    /// A new city: the id of a partner marked as a colony.
    Colony(String),
    /// Silver, loads of goods, and a name.
    Find { money: i32, goods: Vec<(Good, i32)>, renown: i32 },
}
/// Something to send a ship out for.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Venture {
    pub id: String,
    pub name: String,
    pub text: String,
    /// Years BCE between which it can be tried.
    pub since: u32,
    #[serde(default)]
    pub until: u32,
    /// The scenario that is this very place, and so cannot found it.
    #[serde(default)]
    pub not_from: String,
    /// Silver, settlers, and loads for the hold.
    pub money: i32,
    #[serde(default)]
    pub people: i32,
    pub goods: Vec<(Good, i32)>,
    /// Months until news of it.
    pub months: u32,
    /// Percent of ships lost.
    pub risk: i32,
    pub prize: Prize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rules {
    pub avenue_cost: i32,
    /// For a tile of water. The landings are paid as roads.
    pub bridge_cost: i32,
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
    /// Clothes last longer than jars and oil.
    pub clothes_use: i32,
    /// Jars per person per year, and per roofed or paved tile per year.
    pub water_use: i32,
    pub rain_yield: i32,
    pub upgrade_days: u8,
    pub decline_days: u8,
    /// How long a house remembers a visit, in days.
    pub service_days: u8,
    pub ship_loads: i32,
    pub caravan_loads: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Defs {
    pub buildings: Vec<BuildingDef>,
    pub tiers: Vec<TierDef>,
    pub rules: Rules,
    pub partners: Vec<Partner>,
    pub ventures: Vec<Venture>,
    /// Heroes and beasts.
    pub lore: crate::Lore,
    /// What people say.
    pub voices: Vec<crate::Voice>,
}
impl Defs {
    /// The number of a trade partner by its name in the data.
    pub fn partner(&self, id: &str) -> Option<usize> {
        self.partners.iter().position(|p| p.id == id)
    }
    /// Goods that bazaars fetch: food, and whatever some house wants.
    pub fn is_household(&self, g: Good) -> bool {
        g.is_food() || self.tiers.iter().any(|t| t.goods.contains(&g))
    }
    /// What a market of the great houses fetches: every ware that they ask for.
    pub fn is_fine(&self, g: Good) -> bool {
        self.tiers.iter().any(|t| t.elite && t.goods.contains(&g))
    }
    /// What nobody but the great houses wants.
    pub fn is_luxury(&self, g: Good) -> bool {
        self.is_fine(g) && !self.tiers.iter().any(|t| !t.elite && t.goods.contains(&g))
    }
    /// The tier in which a new house of this kind starts.
    pub fn first_tier(&self, d: &BuildingDef) -> u8 {
        self.tiers.iter().position(|t| t.elite == d.elite).unwrap_or(0) as u8
    }
    /// The next tier up, within the same class of houses.
    pub fn next_tier(&self, tier: u8) -> Option<u8> {
        let next = self.tiers.get(tier as usize + 1)?;
        (next.elite == self.tiers[tier as usize].elite).then_some(tier + 1)
    }
    pub fn find(&self, id: &str) -> Option<usize> {
        self.buildings.iter().position(|b| b.id == id)
    }
    pub fn b(&self, i: u16) -> &BuildingDef {
        &self.buildings[i as usize]
    }
    /// Problems a rules author should hear about. Empty means valid.
    pub fn problems(&self) -> Vec<String> {
        let mut out = vec![];
        // Whatever is made here or sold by somebody can be had.
        let mut made: Vec<Good> = self
            .buildings
            .iter()
            .filter_map(|b| if let Kind::Producer { output, .. } = &b.kind { Some(output.0) } else { None })
            .collect();
        made.extend(self.partners.iter().flat_map(|p| &p.sells).map(|o| o.good));
        for (i, b) in self.buildings.iter().enumerate() {
            if self.find(&b.id) != Some(i) {
                out.push(format!("building id '{}' is used twice", b.id));
            }
            if b.workers > 0 && b.sector.is_none() {
                out.push(format!("'{}' has workers but no sector", b.id));
            }
            let needs: Vec<Good> = match &b.kind {
                Kind::Producer { inputs, .. } => inputs.iter().map(|n| n.0).collect(),
                Kind::Mint { input, .. } => vec![input.0],
                Kind::Shipyard { needs, .. } => needs.iter().map(|n| n.0).collect(),
                Kind::Monument { stages, .. } => stages.iter().flat_map(|s| &s.needs).map(|n| n.0).collect(),
                _ => vec![],
            };
            for g in needs.iter().filter(|g| !made.contains(g)) {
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
        for v in &self.ventures {
            if let Prize::Colony(id) = &v.prize
                && !self.partners.iter().any(|p| p.colony && p.sea && p.id == *id)
            {
                out.push(format!("venture '{}' founds '{id}', which is no colony", v.id));
            }
        }
        out.extend(self.lore.problems());
        if !self.buildings.iter().any(|b| b.kind == Kind::House) {
            out.push("no house building".into());
        }
        out
    }
}

simple_enum!(WalkerKind {
    Settler = "Settler", Emigrant = "Emigrant", Homeless = "Homeless family", WaterCarrier = "Water carrier", Priest = "Priestess",
    Healer = "Healer", Musician = "Musician", Watchman = "Watchman", Mason = "Mason",
    TaxClerk = "Tax clerk", Scribe = "Scribe", Athlete = "Athlete", Host = "Banquet host", Seller = "Bazaar seller", Buyer = "Bazaar buyer", Cart = "Cart-pusher",
    Porter = "Dock porter", Thief = "Thief", FishingBoat = "Fishing boat", Merchantman = "Merchant ship",
    OwnShip = "Ship of the city", Galley = "War galley", FoeShip = "Enemy galley", Caravan = "Caravan", Spearman = "Spearman", Archer = "Archer", Raider = "Raider", Woodcutter = "Woodcutter", Citizen = "Citizen", WaterBoat = "Water boat", BasketBoy = "Basket boy", Hero = "Hero", Beast = "Beast", Hunter = "Hunter", Merchant = "Luxury merchant",
});
impl WalkerKind {
    pub fn is_vessel(self) -> bool {
        matches!(
            self,
            WalkerKind::FishingBoat
                | WalkerKind::WaterBoat
                | WalkerKind::Merchantman
                | WalkerKind::OwnShip
                | WalkerKind::Galley
                | WalkerKind::FoeShip
        )
    }
    pub fn is_soldier(self) -> bool {
        matches!(self, WalkerKind::Spearman | WalkerKind::Archer)
    }
    pub fn is_roamer(self) -> bool {
        use WalkerKind::*;
        matches!(
            self,
            WaterCarrier
                | Priest
                | Healer
                | Musician
                | Watchman
                | Mason
                | TaxClerk
                | Seller
                | Scribe
                | Athlete
                | Host
                | Merchant
        )
    }
}

impl Rules {
    /// Units of a ware that one person uses up in a year.
    pub fn wears_out(&self, g: Good) -> i32 {
        if g.is_clothing() { self.clothes_use } else { self.goods_use }
    }
}
