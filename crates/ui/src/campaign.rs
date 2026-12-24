//! The charts of the campaigns, as they lie on the screen.
pub use data::campaigns::{Chart, HARDEST, Site};

/// The size of a chart in interface units.
pub const CHART: (i32, i32) = (1000, 500);
/// Where a city lies that no campaign knows: somewhere on the Syrian coast.
pub const SOMEWHERE: (f32, f32) = (35.9, 35.0);

pub fn place(c: &Chart, (lon, lat): (f32, f32)) -> (i32, i32) {
    (
        ((lon - c.lon.0) / (c.lon.1 - c.lon.0) * CHART.0 as f32) as i32,
        ((c.lat.1 - lat) / (c.lat.1 - c.lat.0) * CHART.1 as f32) as i32,
    )
}
