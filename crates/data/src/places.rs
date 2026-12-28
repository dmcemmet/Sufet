//! The places of the campaigns, after the real ones: outlines and circles in
//! `data/places.ron`, which the generator turns into maps.
use crate::land::Nature;
use serde::Deserialize;

type Points = Vec<(f32, f32)>;
/// Circles: east, south, radius.
pub(crate) type Spots = Vec<(f32, f32, f32)>;

/// Outlines, laid over each other in order.
#[derive(Deserialize)]
pub(crate) enum Shape {
    Land(Points),
    Water(Points),
}
use Shape::{Land, Water};

/// How much of what there is, as shares of the land.
#[derive(Deserialize)]
struct Shares {
    rock: f32,
    damp: f32,
    fields: f32,
    woods: f32,
    beach: f32,
}

#[derive(Deserialize)]
pub struct Place {
    pub id: String,
    pub size: usize,
    pub(crate) seed: u32,
    pub(crate) turn: u8,
    pub(crate) island: bool,
    nature: Shares,
    pub(crate) shore: Vec<Shape>,
    pub(crate) hills: Spots,
    pub(crate) springs: Points,
    pub(crate) fields: Spots,
    pub(crate) woods: Spots,
    pub(crate) road: ((usize, usize), (usize, usize)),
    /// A main road laid by hand, corner by corner from the edge of the finished map. Over
    /// water it is a bridge.
    #[serde(default)]
    pub(crate) laid: Vec<(usize, usize)>,
    pub(crate) ores: String,
    /// Where clay lies bare.
    pub(crate) clay: Points,
}
/// All of ours.
pub fn places() -> Vec<Place> {
    ron::from_str(include_str!("../../../data/places.ron")).unwrap_or_else(|e| panic!("places.ron: {e}"))
}

impl Place {
    pub(crate) fn nature(&self) -> Nature {
        let Shares { rock, damp, fields, woods, beach } = self.nature;
        let same = |v| (v, v);
        Nature { rock: same(rock), damp: same(damp), fields: same(fields), woods: same(woods), lakes: 0, beach }
    }
    /// How far inside the land a point lies, in tiles.
    pub(crate) fn inside(&self, x: f32, y: f32) -> f32 {
        self.shore.iter().fold(-99.0, |d, s| match s {
            Land(p) => d.max(within(p, x, y)),
            Water(p) => d.min(-within(p, x, y)),
        })
    }
}

/// The distance from the edge of an outline, positive inside.
fn within(p: &[(f32, f32)], x: f32, y: f32) -> f32 {
    let (mut near, mut odd) = (f32::MAX, false);
    for i in 0..p.len() {
        let ((ax, ay), (bx, by)) = (p[i], p[(i + 1) % p.len()]);
        let (dx, dy, px, py) = (bx - ax, by - ay, x - ax, y - ay);
        let t = ((px * dx + py * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        near = near.min((px - dx * t).hypot(py - dy * t));
        odd ^= (ay > y) != (by > y) && x < dx * (y - ay) / dy + ax;
    }
    if odd { near } else { -near }
}
/// How near the middle of the nearest circle a point lies: 1 there, 0 at its edge.
pub(crate) fn close(spots: &[(f32, f32, f32)], x: usize, y: usize) -> f32 {
    spots.iter().map(|(a, b, r)| 1.0 - (x as f32 - a).hypot(y as f32 - b) / r).fold(-3.0, f32::max)
}
