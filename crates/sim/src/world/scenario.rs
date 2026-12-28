//! A mission as it is written down.
use super::*;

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
    /// Whether the player knows that the stores have all of it.
    #[serde(default)]
    pub ready: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Scenario {
    pub id: String,
    pub name: String,
    pub briefing: String,
    /// Year BCE at the start.
    pub year: u32,
    pub goals: Vec<Goal>,
    /// Not used any more: missions are told in `stages`. The oldest saves are read
    /// by position and still have it.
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
    /// Heroes who may be called, beasts that come, and what heroes are asked to
    /// do. A world moves them to its `legends`.
    #[serde(default, skip_serializing, deserialize_with = "in_data_files")]
    pub heroes: Vec<String>,
    #[serde(default, skip_serializing, deserialize_with = "in_data_files")]
    pub omens: Vec<Omen>,
    #[serde(default, skip_serializing, deserialize_with = "in_data_files")]
    pub quests: Vec<Quest>,
    /// The kinds of food that this land gives, or nothing for all of them. A
    /// world moves it to its list of `buildings`.
    #[serde(default, skip_serializing, deserialize_with = "in_data_files")]
    pub foods: Vec<Good>,
    /// The parts of the mission, and who lends silver. From `tales.ron`; a world
    /// moves them to its `story` and `loan`.
    #[serde(default, skip_serializing, deserialize_with = "in_data_files")]
    pub stages: Vec<Chapter>,
    #[serde(default, skip_serializing, deserialize_with = "in_data_files")]
    pub lender: String,
}

/// For fields that only the data files have. The oldest saves are read by position,
/// and there is nothing to read in them.
pub(super) fn in_data_files<'de, D: serde::Deserializer<'de>, T: Deserialize<'de> + Default>(
    d: D,
) -> Result<T, D::Error> {
    if d.is_human_readable() { T::deserialize(d) } else { Ok(T::default()) }
}

/// From the sea at the lower left of the screen towards the hills.
pub(super) fn sea_wind() -> (i16, i16) {
    (0, -1)
}
