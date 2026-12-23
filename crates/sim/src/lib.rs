//! SHOFET simulation: every rule of the game, with no window, clock, file,
//! sound or floating-point number. The same seed and commands always give the
//! same city, on every platform.
#![deny(clippy::float_arithmetic, clippy::disallowed_types)]
mod commands;
mod daily;
pub mod defs;
pub mod explain;
pub mod map;
mod metrics;
pub mod types;
mod walkers;
mod world;

pub use commands::*;
pub use daily::RISK_FULL;
pub use defs::*;
pub use explain::*;
pub use map::*;
pub use metrics::METRICS;
pub use types::*;
pub use walkers::{BAY, Job, TICKS_PER_TILE, Walker, roamer_of, store_room};
pub use world::*;

pub const TICKS_PER_DAY: u64 = 40;
pub const DAYS_PER_MONTH: u64 = 16;
pub const DAYS_PER_YEAR: u64 = 192;
pub const TICKS_PER_YEAR: u64 = TICKS_PER_DAY * DAYS_PER_YEAR;
/// Units in one load.
pub const LOAD: i32 = 100;
