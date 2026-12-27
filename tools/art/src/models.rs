//! Buildings, trees and rocks, put together from simple shapes.
use crate::trace::{Mat::*, *};
use std::f32::consts::PI;
mod nature;
pub use nature::*;
mod homes;
pub use homes::*;
mod crops;
use crops::*;
mod land;
use land::*;
mod street;
use street::*;

pub const LIME: V = rgb(0xE9DDC4);
pub const WHITE: V = rgb(0xF3EADB);
pub const SAND: V = rgb(0xD9BC8C);
pub const EARTH: V = rgb(0xB89468);
pub const CEDAR: V = rgb(0x8A5A35);
pub const DARKWOOD: V = rgb(0x5E3C24);
pub const STRAW: V = rgb(0xD8B568);
pub const REED: V = rgb(0xB89B55);
pub const PURPLE: V = rgb(0x7A2A6B);
pub const RED: V = rgb(0xB03A2A);
pub const BLUE: V = rgb(0x2D6C9A);
pub const OCHRE: V = rgb(0xD69A36);
pub const TERRA: V = rgb(0xBC6239);
pub const GOLD: V = rgb(0xE8B93F);
pub const LEAF: V = rgb(0x5C7A2E);
pub const DARKLEAF: V = rgb(0x35562B);
pub(crate) const HOLE: V = rgb(0x2C1E16);

/// A deterministic scatter value.
pub(crate) fn r(i: usize, k: usize) -> f32 {
    hash(i as i32 * 7 + 1, k as i32 * 13 + 5, 91)
}

pub(crate) fn ground(s: &mut Scene, n: f32, c: V) {
    s.push(Prim::Ground(n), Dirt(c));
}

/// A flat-roofed block with a parapet, beams and a mud roof.
pub(crate) fn block(s: &mut Scene, a: [f32; 2], b: [f32; 2], z0: f32, z1: f32, wall: Mat) {
    let t = 0.055;
    s.bx([a[0], a[1], z0], [b[0], b[1], z1], wall);
    let p = z1 + 0.075;
    s.bx([a[0] + t, a[1] + t, z1 - 0.02], [b[0] - t, b[1] - t, z1 + 0.012], MudRoof);
    s.bx([a[0], a[1], z1], [b[0], a[1] + t, p], wall);
    s.bx([a[0], a[1], z1], [a[0] + t, b[1], p], wall);
    s.bx([a[0], b[1] - t, z1], [b[0], b[1], p], wall);
    s.bx([b[0] - t, a[1], z1], [b[0], b[1], p], wall);
    // Beam ends under the roof line, on the two faces we can see.
    let mut x = a[0] + 0.12;
    while x < b[0] - 0.05 {
        s.cap([x, b[1] - 0.02, z1 - 0.06], [x, b[1] + 0.045, z1 - 0.06], 0.017, Wood(DARKWOOD, 2));
        x += 0.17;
    }
    let mut y = a[1] + 0.12;
    while y < b[1] - 0.05 {
        s.cap([b[0] - 0.02, y, z1 - 0.06], [b[0] + 0.045, y, z1 - 0.06], 0.017, Wood(DARKWOOD, 2));
        y += 0.17;
    }
}
/// Openings on the lower-left face (y = `y`) and the lower-right face (x = `x`).
pub(crate) fn door_l(s: &mut Scene, x: f32, y: f32, z: f32, w: f32, h: f32, leaf: V) {
    s.bx([x - 0.03, y - 0.03, z], [x + w + 0.03, y + 0.022, z + h + 0.035], Wood(CEDAR, 0));
    s.bx([x, y - 0.02, z], [x + w, y + 0.026, z + h], Wood(leaf, 0));
}
pub(crate) fn door_r(s: &mut Scene, x: f32, y: f32, z: f32, w: f32, h: f32, leaf: V) {
    s.bx([x - 0.03, y - 0.03, z], [x + 0.022, y + w + 0.03, z + h + 0.035], Wood(CEDAR, 1));
    s.bx([x - 0.02, y, z], [x + 0.026, y + w, z + h], Wood(leaf, 1));
}
pub(crate) fn win_l(s: &mut Scene, x: f32, y: f32, z: f32) {
    s.bx([x - 0.018, y - 0.03, z - 0.018], [x + 0.108, y + 0.014, z + 0.138], Wood(CEDAR, 0));
    s.bx([x, y - 0.03, z], [x + 0.09, y + 0.018, z + 0.12], Flat(HOLE));
}
pub(crate) fn win_r(s: &mut Scene, x: f32, y: f32, z: f32) {
    s.bx([x - 0.03, y - 0.018, z - 0.018], [x + 0.014, y + 0.108, z + 0.138], Wood(CEDAR, 1));
    s.bx([x - 0.03, y, z], [x + 0.018, y + 0.09, z + 0.12], Flat(HOLE));
}
/// A cloth shade that hangs from a wall behind it, on two posts, sloping towards +y.
pub(crate) fn shade(s: &mut Scene, a: [f32; 2], b: [f32; 2], z: f32, drop: f32, c1: V, c2: V) {
    const N: usize = 5;
    let y = |i: usize| a[1] + (b[1] - a[1]) * i as f32 / N as f32;
    let h = |i: usize| {
        let t = i as f32 / N as f32;
        z - drop * t - 0.05 * (t * PI).sin()
    };
    for i in 0..N {
        s.quad(
            [a[0], y(i), h(i)],
            [b[0], y(i), h(i)],
            [b[0], y(i + 1), h(i + 1)],
            [a[0], y(i + 1), h(i + 1)],
            Cloth(c1, c2, 0.16),
        );
    }
    for x in [a[0] + 0.02, b[0] - 0.02] {
        s.cyl(x, b[1] - 0.02, 0.0, z - drop, 0.014, Wood(CEDAR, 2));
    }
}
/// A shade that stands free, on four posts.
pub(crate) fn canopy(s: &mut Scene, a: [f32; 2], b: [f32; 2], z: f32, drop: f32, c1: V, c2: V) {
    shade(s, a, b, z, drop, c1, c2);
    for x in [a[0] + 0.02, b[0] - 0.02] {
        s.cyl(x, a[1] + 0.02, 0.0, z - 0.035, 0.014, Wood(CEDAR, 2));
    }
}
pub fn amphora(s: &mut Scene, x: f32, y: f32, z: f32, k: f32, c: V) {
    s.at(0.0, [x, y, z], k, |s| {
        s.cone(0.0, 0.0, 0.0, 0.09, 0.028, 0.068, Clay(c));
        s.ell([0.0, 0.0, 0.115], [0.072, 0.072, 0.07], Clay(c));
        s.cone(0.0, 0.0, 0.16, 0.235, 0.034, 0.024, Clay(c));
        s.cyl(0.0, 0.0, 0.23, 0.25, 0.036, Clay(mul(c, 0.7)));
        s.cap([0.028, 0.0, 0.215], [0.062, 0.0, 0.15], 0.009, Clay(mul(c, 0.85)));
        s.cap([-0.028, 0.0, 0.215], [-0.062, 0.0, 0.15], 0.009, Clay(mul(c, 0.85)));
    });
}
pub(crate) fn basket(s: &mut Scene, x: f32, y: f32, z: f32, fill: V) {
    s.cone(x, y, z, z + 0.1, 0.055, 0.075, Reed(STRAW, 2));
    for i in 0..5 {
        let a = i as f32 * 1.26;
        s.ell([x + 0.035 * a.cos(), y + 0.035 * a.sin(), z + 0.105], [0.03; 3], Clay(fill));
    }
}
pub(crate) fn crate_(s: &mut Scene, x: f32, y: f32, z: f32, k: f32) {
    s.bx([x, y, z], [x + k, y + k, z + k * 0.8], Wood(rgb(0xA97A48), 2));
}
pub(crate) fn sack(s: &mut Scene, x: f32, y: f32, z: f32, c: V) {
    s.ell([x, y, z + 0.06], [0.065, 0.055, 0.07], Clay(c));
    s.cone(x, y, z + 0.115, z + 0.15, 0.018, 0.03, Clay(c));
}
pub(crate) fn ladder(s: &mut Scene, x: f32, y: f32, h: f32) {
    for dx in [0.0, 0.1] {
        s.cap([x + dx, y + 0.13, 0.0], [x + dx, y + 0.03, h + 0.12], 0.012, Wood(CEDAR, 2));
    }
    let n = (h / 0.09) as usize;
    for i in 1..=n {
        let t = i as f32 / (n + 1) as f32;
        let (yy, z) = (y + 0.13 - 0.1 * t, (h + 0.12) * t);
        s.cap([x, yy, z], [x + 0.1, yy, z], 0.009, Wood(CEDAR, 2));
    }
}

pub(crate) fn fence(s: &mut Scene, a: [f32; 2], b: [f32; 2]) {
    let n = (((b[0] - a[0]).abs() + (b[1] - a[1]).abs()) / 0.16) as usize;
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let (x, y) = (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t);
        s.cyl(x, y, 0.0, 0.17 + 0.02 * r(i, 2), 0.014, Wood(CEDAR, 2));
    }
    for z in [0.07, 0.14] {
        s.cap([a[0], a[1], z], [b[0], b[1], z], 0.01, Wood(CEDAR, 2));
    }
}
pub(crate) fn goat(s: &mut Scene, x: f32, y: f32, a: f32, c: V) {
    s.at(a, [x, y, 0.0], 1.0, |s| {
        s.ell([0.0, 0.0, 0.13], [0.1, 0.048, 0.055], Clay(c));
        s.cap([0.08, 0.0, 0.16], [0.13, 0.0, 0.21], 0.026, Clay(c));
        s.ell([0.155, 0.0, 0.215], [0.04, 0.024, 0.024], Clay(c));
        for (dx, dy) in [(0.07, 0.025), (0.07, -0.025), (-0.07, 0.025), (-0.07, -0.025)] {
            s.cap([dx, dy, 0.1], [dx, dy, 0.0], 0.012, Clay(mul(c, 0.7)));
        }
        for dy in [0.014, -0.014] {
            s.cap([0.14, dy, 0.235], [0.1, dy * 2.0, 0.28], 0.007, Clay(rgb(0x6B5A44)));
        }
    });
}

pub fn building(s: &mut Scene, id: &str, stage: usize) {
    s.seed = id.len() as f32 + stage as f32 * 0.0;
    match id {
        "well" => well(s),
        "cistern" => cistern(s, stage),
        "fountain" => fountain(s),
        "fishing_quay" => fishing_quay(s),
        "barley_farm" => barley_farm(s, stage),
        "olive_grove" => olive_grove(s),
        "wheat_field" => wheat_field(s, stage),
        "flax_field" => flax_field(s, stage),
        "vegetable_garden" => vegetable_garden(s),
        "fig_orchard" => fig_orchard(s, stage > 0),
        "vineyard" => vineyard(s, stage > 0),
        "date_grove" => date_grove(s, stage > 0),
        "hunters_lodge" => hunters_lodge(s),
        "goat_fold" => goat_fold(s),
        "clay_pit" => clay_pit(s),
        "potter" => potter(s),
        "oil_press" => oil_press(s),
        "granary" => granary(s, stage),
        "storehouse" => storehouse(s, stage),
        "bazaar" => bazaar(s),
        "luxury_market" => luxury_market(s),
        "dock" => dock(s),
        "watchpost" => watchpost(s),
        "mason" => mason(s),
        "healer" => healer(s),
        "shrine" => shrine(s),
        "temple" => temple_melqart(s),
        "stage" => theatre(s),
        "counting_house" => counting_house(s),
        "garden" => match stage {
            0 => {
                ground(s, 1.0, rgb(0x8E9A52));
                palm(s, 0.5, 0.45, 1.05, 21);
                flowers(s, 0.25, 0.7, RED, 21);
                flowers(s, 0.75, 0.75, rgb(0xF0E0A0), 22);
            }
            1 => {
                ground(s, 1.0, rgb(0x8E9A52));
                for i in 0..5 {
                    flowers(s, 0.2 + 0.6 * r(i, 50), 0.2 + 0.6 * r(i, 51), [RED, rgb(0xE7C6D8), OCHRE][i % 3], 24 + i);
                }
                bush(s, 0.5, 0.35, 1.7, LEAF, 23);
            }
            _ => {
                ground(s, 1.0, rgb(0x8E9A52));
                olive(s, 0.5, 0.5, 1.1, 25);
                flowers(s, 0.72, 0.8, rgb(0xB58AD0), 29);
                flowers(s, 0.2, 0.75, OCHRE, 30);
            }
        },
        "paving" => paving(s, stage),
        "statue" => statue(s),
        "gatepost" => gatepost(s),
        "rubble" => rubble(s, stage),
        _ => crate::realm::building(s, id, stage),
    }
}

pub(crate) fn column(s: &mut Scene, x: f32, y: f32, z0: f32, z1: f32, rad: f32) {
    s.cyl(x, y, z0, z0 + 0.04, rad * 1.5, Ashlar(WHITE, 0.4));
    s.cone(x, y, z0 + 0.04, z1 - 0.1, rad, rad * 0.88, Plaster(WHITE));
    // Paired volutes, the Levantine capital that Greece borrowed.
    s.bx([x - rad * 1.7, y - rad * 1.1, z1 - 0.05], [x + rad * 1.7, y + rad * 1.1, z1], Ashlar(WHITE, 0.4));
    for sgn in [-1.0, 1.0] {
        s.cap(
            [x + sgn * rad * 1.25, y - rad, z1 - 0.08],
            [x + sgn * rad * 1.25, y + rad, z1 - 0.08],
            rad * 0.55,
            Plaster(LIME),
        );
    }
}
/// A timber platform on piles, level with the shore.
pub(crate) fn pier(s: &mut Scene, n: f32) {
    s.bx([0.03, 0.03, 0.06], [n - 0.03, n - 0.03, 0.12], Wood(rgb(0xB19468), 0));
    s.bx([0.03, n - 0.05, 0.0], [n - 0.03, n - 0.02, 0.12], Wood(CEDAR, 2));
    s.bx([n - 0.05, 0.03, 0.0], [n - 0.02, n - 0.03, 0.12], Wood(CEDAR, 2));
    let mut t = 0.2;
    while t < n {
        s.cyl(t, n - 0.08, -0.16, 0.1, 0.035, Bark);
        s.cyl(n - 0.08, t, -0.16, 0.1, 0.035, Bark);
        t += 0.4;
    }
}
