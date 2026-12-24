//! The voyage of the Phoenicians: missions as places on a chart.

pub struct Site {
    /// Scenario id, or empty for a place that is only named.
    pub id: &'static str,
    pub name: &'static str,
    pub lon: f32,
    pub lat: f32,
    /// Open once any of these is won. Empty means open from the start.
    pub after: &'static [&'static str],
    /// Where the label goes, from the mark: -1 left, 1 right.
    pub side: i32,
}
const fn site(
    id: &'static str,
    name: &'static str,
    lon: f32,
    lat: f32,
    after: &'static [&'static str],
    side: i32,
) -> Site {
    Site { id, name, lon, lat, after, side }
}
/// The cities of the Levant stand a little further apart than in truth, so that
/// their marks do not cover each other.
pub const SITES: &[Site] = &[
    site("byblos", "Gebal", 35.65, 34.28, &[], -1),
    site("sarepta", "Sarepta", 35.22, 33.18, &["byblos"], -1),
    site("arwad", "Arwad", 35.86, 35.00, &["sarepta"], -1),
    site("kition", "Kition", 33.63, 34.92, &["sarepta"], -1),
    site("sidon", "Sidon", 35.42, 33.72, &["arwad", "kition"], -1),
    site("carthage", "Qart-hadasht", 10.33, 36.85, &["arwad", "kition"], 1),
];
/// Other towns of the age, for the traveller's eye.
pub const TOWNS: &[(&str, f32, f32, i32)] = &[
    ("Athens", 23.73, 37.98, 1),
    ("Knossos", 25.16, 35.30, 1),
    ("Tanis", 31.88, 30.98, 1),
    ("Rhodes", 28.2, 36.4, 1),
    ("Syracuse", 15.29, 37.07, -1),
    ("Troy", 26.2, 39.9, 1),
    ("Cyrene", 21.85, 32.8, 1),
];
/// The chart covers these degrees; `art` draws it with the same numbers.
pub const LON: (f32, f32) = (7.5, 37.5);
pub const LAT: (f32, f32) = (29.5, 41.5);
/// Its size in interface units.
pub const CHART: (i32, i32) = (1000, 500);

pub fn place(lon: f32, lat: f32) -> (i32, i32) {
    (
        ((lon - LON.0) / (LON.1 - LON.0) * CHART.0 as f32) as i32,
        ((LAT.1 - lat) / (LAT.1 - LAT.0) * CHART.1 as f32) as i32,
    )
}
pub fn open(s: &Site, done: &std::collections::BTreeSet<String>) -> bool {
    s.after.is_empty() || s.after.iter().any(|a| done.contains(*a))
}
