//! Small shared types: positions, goods, ids, the arena and the random generator.
use crate::LOAD;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Default, Serialize, Deserialize)]
#[serde(from = "(i16, i16)", into = "(i16, i16)")]
pub struct Pos {
    pub x: i16,
    pub y: i16,
}
impl From<(i16, i16)> for Pos {
    fn from(t: (i16, i16)) -> Self {
        Pos { x: t.0, y: t.1 }
    }
}
impl From<Pos> for (i16, i16) {
    fn from(p: Pos) -> Self {
        (p.x, p.y)
    }
}
pub const fn pos(x: i16, y: i16) -> Pos {
    Pos { x, y }
}
/// North, east, south, west: clockwise on the map.
pub const DIRS4: [(i16, i16); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
/// Sprite facings: index 0 looks along +x, then clockwise in eighths.
pub const DIRS8: [(i16, i16); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];

impl Pos {
    pub fn step(self, d: (i16, i16)) -> Pos {
        pos(self.x + d.0, self.y + d.1)
    }
    /// The facing from here towards another place, as an index into `DIRS8`.
    pub fn facing(self, to: Pos) -> Option<u8> {
        let d = ((to.x - self.x).signum(), (to.y - self.y).signum());
        DIRS8.iter().position(|e| *e == d).map(|f| f as u8)
    }
    /// Chebyshev distance.
    pub fn dist(self, o: Pos) -> i32 {
        ((self.x - o.x).abs().max((self.y - o.y).abs())) as i32
    }
}
/// Distance from a tile to a square footprint (0 when inside).
pub fn dist_to_rect(p: Pos, at: Pos, size: i16) -> i32 {
    let dx = (at.x - p.x).max(p.x - (at.x + size - 1)).max(0);
    let dy = (at.y - p.y).max(p.y - (at.y + size - 1)).max(0);
    dx.max(dy) as i32
}

macro_rules! simple_enum {
    ($(#[$m:meta])* $name:ident { $($v:ident = $s:literal),+ $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Serialize, Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum $name { $($v),+ }
        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$v),+];
            pub const N: usize = Self::ALL.len();
            pub fn label(self) -> &'static str { match self { $($name::$v => $s),+ } }
            pub fn i(self) -> usize { self as usize }
        }
    };
}
pub(crate) use simple_enum;

simple_enum!(Good {
    Fish = "Fish", Barley = "Barley", Cheese = "Cheese",
    Clay = "Clay", Pottery = "Pottery", Olives = "Olives", Oil = "Olive oil",
    Copper = "Copper ore", Tin = "Tin", IronOre = "Iron ore", Bronze = "Bronze", Iron = "Iron", Weapons = "Weapons",
    Stone = "Stone", Cedar = "Cedar timber", Wool = "Wool", Cloth = "Woollen cloth", Murex = "Murex shells", Purple = "Purple cloth",
    SilverOre = "Silver ore",
    Meat = "Meat", Wheat = "Wheat", Vegetables = "Vegetables", Figs = "Figs", Grapes = "Grapes", Dates = "Dates",
    Flax = "Flax", Linen = "Linen", Robes = "Fine robes",
});
simple_enum!(Sort { Raw = "Raw goods", Ware = "Wares", Food = "Food" });
impl Good {
    /// An amount as the player reads it. Food is counted in measures, a hundred to
    /// a load: 1200. Everything else is counted in loads: 12.
    pub fn amount(self, units: i32) -> String {
        if self.is_food() { words::number(units as i64) } else { words::hundredths(units as i64) }
    }
    /// The same for a column of numbers, where a large sum is written short.
    pub fn count(self, units: i32) -> String {
        if self.is_food() { words::count(units as i64) } else { words::hundredths(units as i64) }
    }
    /// The units in one of what the player counts.
    pub fn unit(self) -> i32 {
        if self.is_food() { 1 } else { LOAD }
    }
    pub fn is_food(self) -> bool {
        use Good::*;
        matches!(self, Fish | Barley | Cheese | Meat | Wheat | Vegetables | Figs | Grapes | Dates)
    }
    /// Where a list of all goods that is too long for one page puts this one.
    pub fn sort(self) -> Sort {
        use Good::*;
        match self {
            _ if self.is_food() => Sort::Food,
            Clay | Olives | Copper | Tin | IronOre | SilverOre | Stone | Cedar | Wool | Flax | Murex => Sort::Raw,
            _ => Sort::Ware,
        }
    }
    pub fn is_clothing(self) -> bool {
        matches!(self, Good::Linen | Good::Cloth | Good::Robes)
    }
    pub fn foods() -> impl Iterator<Item = Good> {
        Good::ALL.iter().copied().filter(|g| g.is_food())
    }
}
pub type Goods = [i32; Good::N];
/// How many kinds of food there are among goods.
pub fn kinds_of_food(stock: &Goods) -> usize {
    Good::foods().filter(|g| stock[g.i()] > 0).count()
}

simple_enum!(
    /// Services delivered by a visiting walker and remembered by a house.
    Service { Sweet = "Sweet water", Faith = "Priestess", Healer = "Healer", Music = "Music",
              Letters = "Scribe", Games = "Athletes", Feast = "Banquet" }
);
impl Service {
    /// Visits that count as culture. Better houses want several kinds.
    pub const CULTURE: [Service; 4] = [Service::Music, Service::Letters, Service::Games, Service::Feast];
}
simple_enum!(
    /// Employment sectors, in their default order of priority.
    Sector { Food = "Food", Water = "Water", Safety = "Safety", Storage = "Storage and bazaars",
             Industry = "Industry", Trade = "Trade", Services = "Services and tax", Faith = "Religion",
             Works = "Monuments and shipyards", Army = "Army" }
);

simple_enum!(
    /// The gods who take an interest in a city.
    God { Melqart = "Melqart", Astarte = "Astarte", Eshmun = "Eshmun", Baal = "Baal Shamem" }
);
impl God {
    /// What a contented god does for the city.
    pub fn gift(self) -> &'static str {
        match self {
            God::Melqart => "Merchants pay a tenth more, and your own ships come home safe.",
            God::Astarte => "People are happier, and more settlers come.",
            God::Eshmun => "Fever takes twice as long to break out.",
            God::Baal => "A fifth more rain falls into the cisterns.",
        }
    }
}
simple_enum!(
    /// Kinds of soldiers a barracks can train.
    Troop { Spearmen = "Spearmen", Archers = "Archers" }
);

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Default, Serialize, Deserialize)]
pub struct Id {
    pub idx: u32,
    pub generation: u32,
}

/// Generational arena. Iteration is in slot order, so it is deterministic, and
/// an id held after its owner died never refers to a newcomer.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Arena<T> {
    slots: Vec<(u32, Option<T>)>,
    free: Vec<u32>,
}
impl<T> Default for Arena<T> {
    fn default() -> Self {
        Arena { slots: vec![], free: vec![] }
    }
}
impl<T> Arena<T> {
    pub fn insert(&mut self, v: T) -> Id {
        if let Some(idx) = self.free.pop() {
            let s = &mut self.slots[idx as usize];
            s.1 = Some(v);
            Id { idx, generation: s.0 }
        } else {
            self.slots.push((1, Some(v)));
            Id { idx: self.slots.len() as u32 - 1, generation: 1 }
        }
    }
    pub fn get(&self, id: Id) -> Option<&T> {
        self.slots.get(id.idx as usize).filter(|s| s.0 == id.generation)?.1.as_ref()
    }
    pub fn get_mut(&mut self, id: Id) -> Option<&mut T> {
        self.slots.get_mut(id.idx as usize).filter(|s| s.0 == id.generation)?.1.as_mut()
    }
    pub fn remove(&mut self, id: Id) -> Option<T> {
        let s = self.slots.get_mut(id.idx as usize).filter(|s| s.0 == id.generation)?;
        let v = s.1.take()?;
        s.0 += 1;
        self.free.push(id.idx);
        Some(v)
    }
    /// Lift a value out while it acts on the world; `put` returns it.
    pub fn take(&mut self, id: Id) -> Option<T> {
        self.slots.get_mut(id.idx as usize).filter(|s| s.0 == id.generation)?.1.take()
    }
    pub fn put(&mut self, id: Id, v: T) {
        self.slots[id.idx as usize].1 = Some(v);
    }
    pub fn ids(&self) -> Vec<Id> {
        self.iter().map(|(i, _)| i).collect()
    }
    pub fn iter(&self) -> impl Iterator<Item = (Id, &T)> {
        self.slots
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.1.as_ref().map(|v| (Id { idx: i as u32, generation: s.0 }, v)))
    }
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (Id, &mut T)> {
        self.slots.iter_mut().enumerate().filter_map(|(i, s)| {
            let g = s.0;
            s.1.as_mut().map(|v| (Id { idx: i as u32, generation: g }, v))
        })
    }
    pub fn len(&self) -> usize {
        self.slots.len() - self.free.len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// PCG32. Written out here so that no library update can change a replay.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self {
        let mut r = Rng(seed.wrapping_add(0x9E37_79B9_7F4A_7C15));
        r.next_u32();
        r
    }
    pub fn next_u32(&mut self) -> u32 {
        let s = self.0;
        self.0 = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((((s >> 18) ^ s) >> 27) as u32).rotate_right((s >> 59) as u32)
    }
    /// One of a list, each as likely. Nothing is drawn for an empty one.
    pub fn pick<T: Copy>(&mut self, list: &[T]) -> Option<T> {
        if list.is_empty() { None } else { Some(list[self.below(list.len() as u32) as usize]) }
    }
    /// Uniform in `0..n`.
    pub fn below(&mut self, n: u32) -> u32 {
        ((self.next_u32() as u64 * n as u64) >> 32) as u32
    }
}
