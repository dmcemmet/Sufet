//! SUFET simulation: every rule of the game, with no window, clock, file,
//! sound or floating-point number. The same seed and commands always give the
//! same city, on every platform.
#![deny(clippy::float_arithmetic, clippy::disallowed_types)]
mod army;
mod commands;
mod daily;
pub mod defs;
pub mod explain;
mod faith;
mod fortunes;
mod heroes;
pub mod map;
mod markets;
mod metrics;
pub mod nations;
mod saves;
mod story;
mod streets;
mod town;
mod trade;
pub mod types;
mod ventures;
mod voices;
mod walkers;
mod wild;
mod works;
mod world;

pub use army::*;
pub use commands::*;
pub use daily::RISK_FULL;
pub use defs::*;
pub use explain::*;
pub use faith::{BLESSING, Festival, Scale};
pub use fortunes::{Blockade, Fortunes, Fray};
pub use heroes::*;
pub use map::*;
pub use markets::Market;
pub use metrics::METRICS;
pub use nations::*;
pub use story::*;
pub use trade::Route;
pub use types::*;
pub use ventures::*;
pub use voices::{Topic, Voice};
pub use walkers::{BAY, Job, TICKS_PER_TILE, Walker, roamer_of, shelves, store_room};
pub use wild::*;
pub use world::*;

pub const TICKS_PER_DAY: u64 = 40;
pub const DAYS_PER_MONTH: u64 = 16;
pub const DAYS_PER_YEAR: u64 = 192;
pub const TICKS_PER_YEAR: u64 = TICKS_PER_DAY * DAYS_PER_YEAR;
/// Units in one load.
pub const LOAD: i32 = 100;
