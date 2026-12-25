//! The columns that stand on buildings in the views of the map: a base, as many
//! drums as the value is high, and a capital with volutes. The game paints the
//! drums, so they are of white stone here.
use crate::models::*;
use crate::trace::{Mat::*, *};

/// How far a base and a drum lift what stands on them, in pixels at the largest
/// zoom. The game knows these numbers too, and halves them for the other zooms.
pub const BASE: f32 = 8.0;
pub const DRUM: f32 = 12.0;
const RADIUS: f32 = 0.105;
const STONE: V = [0.93, 0.89, 0.79];

pub fn base(s: &mut Scene) {
    let z = BASE / Z_PX;
    s.bx([-0.17, -0.17, 0.0], [0.17, 0.17, z * 0.5], Plaster(STONE));
    s.cone(0.0, 0.0, z * 0.5, z, RADIUS * 1.4, RADIUS * 1.15, Plaster(STONE));
}
pub fn drum(s: &mut Scene) {
    let z = DRUM / Z_PX;
    s.cone(0.0, 0.0, 0.0, z * 0.12, RADIUS * 0.92, RADIUS, Plaster([0.96; 3]));
    s.cyl(0.0, 0.0, z * 0.12, z * 0.9, RADIUS, Plaster([0.96; 3]));
    s.cone(0.0, 0.0, z * 0.9, z, RADIUS, RADIUS * 0.92, Plaster([0.96; 3]));
}
/// Two volutes and a slab, as on the capitals of the Levant.
pub fn capital(s: &mut Scene) {
    let r = RADIUS;
    s.cone(0.0, 0.0, 0.0, 0.05, r * 0.95, r * 1.25, Plaster(STONE));
    for side in [-1.0, 1.0] {
        s.cap([side * r * 1.25, -r * 0.95, 0.055], [side * r * 1.25, r * 0.95, 0.055], r * 0.5, Plaster(STONE));
        s.ell([side * r * 1.25, r * 1.42, 0.055], [r * 0.2, r * 0.08, r * 0.2], Metal(GOLD));
    }
    s.bx([-r * 1.75, -r * 1.35, 0.1], [r * 1.75, r * 1.35, 0.14], Plaster(STONE));
}
