//! Mines and workshops, temples, schools, soldiers' quarters, ornaments, great
//! works and great houses.
use crate::models::*;
use crate::trace::{Mat::*, *};
use std::f32::consts::PI;
mod crafts;
pub use crafts::*;
mod culture;
use culture::*;
mod grounds;
use grounds::*;
mod guard;
use guard::*;
mod monuments;
use monuments::*;
mod mansions;
pub use mansions::*;

const BRONZE: V = rgb(0xB87A34);
const COPPER: V = rgb(0xC26A3E);
const IRON: V = rgb(0x6E7074);
const SILVER: V = rgb(0xCBD2D6);
const STONE: V = rgb(0xD8C7A2);
const ROCKY: V = rgb(0xA8977E);
const SOOT: V = rgb(0x4A4038);

/// Stepped merlons along the edge of a roof, as on Levantine walls.
fn merlons(s: &mut Scene, a: [f32; 2], b: [f32; 2], z: f32, m: V, back: bool) {
    let k = 0.2;
    let one = |s: &mut Scene, x: f32, y: f32, along_x: bool| {
        for (w, h) in [(0.075, 0.05), (0.04, 0.1)] {
            let (dx, dy) = if along_x { (w, 0.028) } else { (0.028, w) };
            s.bx([x - dx, y - dy, z], [x + dx, y + dy, z + h], Ashlar(m, 0.3));
        }
    };
    let steps = |lo: f32, hi: f32| {
        let n = ((hi - lo) / k).round().max(1.0);
        (0..n as i32).map(move |i| lo + (hi - lo) * (i as f32 + 0.5) / n)
    };
    for x in steps(a[0], b[0]) {
        one(s, x, b[1] - 0.03, true);
        if back {
            one(s, x, a[1] + 0.03, true);
        }
    }
    for y in steps(a[1], b[1]) {
        one(s, b[0] - 0.03, y, false);
        if back {
            one(s, a[0] + 0.03, y, false);
        }
    }
}
/// A painted band round the two faces we see.
fn band(s: &mut Scene, a: [f32; 2], b: [f32; 2], z: f32, h: f32, c: V) {
    s.bx([a[0] - 0.004, b[1] - 0.01, z], [b[0] + 0.008, b[1] + 0.008, z + h], Flat(c));
    s.bx([b[0] - 0.01, a[1] - 0.004, z], [b[0] + 0.008, b[1] + 0.008, z + h], Flat(c));
}
fn heap(s: &mut Scene, x: f32, y: f32, z: f32, k: f32, c: V, salt: usize) {
    for i in 0..12 {
        let (a, d) = (r(salt + i, 1) * 2.0 * PI, r(salt + i, 2) * 0.16 * k);
        let up = (0.16 * k - d) * 0.8;
        s.ell(
            [x + a.cos() * d, y + a.sin() * d, z + 0.03 + up.max(0.0)],
            [0.05 * k + 0.02 * r(i, 3), 0.05 * k, 0.045 * k],
            Rock(c),
        );
    }
}
/// An oxhide ingot, or a flat bar of another metal.
fn ingots(s: &mut Scene, x: f32, y: f32, z: f32, n: usize, c: V) {
    for i in 0..n {
        let z = z + i as f32 * 0.035;
        s.bx([x - 0.1, y - 0.06, z], [x + 0.1, y + 0.06, z + 0.028], Metal(c));
        for (dx, dy) in [(-0.1, -0.06), (0.1, -0.06), (-0.1, 0.06), (0.1, 0.06)] {
            s.ell([x + dx, y + dy, z + 0.014], [0.035, 0.028, 0.014], Metal(c));
        }
    }
}
fn log(s: &mut Scene, a: V, b: V, rad: f32) {
    s.cap(a, b, rad, Bark);
    s.ell(b, [rad * 0.8, rad * 0.8, rad * 0.8], Wood(rgb(0xD8B07A), 2));
}
/// A clay furnace with fire in its mouth.
fn furnace(s: &mut Scene, x: f32, y: f32, k: f32) {
    s.cone(x, y, 0.0, 0.62 * k, 0.25 * k, 0.14 * k, Plaster(rgb(0xA8714A)));
    s.cone(x, y, 0.6 * k, 0.68 * k, 0.15 * k, 0.17 * k, Plaster(rgb(0x7A5038)));
    s.cyl(x, y, 0.66 * k, 0.685 * k, 0.12 * k, Glow(rgb(0xE8762A)));
    s.ell([x + 0.04 * k, y + 0.21 * k, 0.12 * k], [0.09 * k, 0.05 * k, 0.09 * k], Glow(rgb(0xF5A040)));
    s.ell([x + 0.21 * k, y + 0.04 * k, 0.12 * k], [0.05 * k, 0.07 * k, 0.07 * k], Flat(HOLE));
}
fn anvil(s: &mut Scene, x: f32, y: f32) {
    s.cyl(x, y, 0.0, 0.13, 0.08, Bark);
    s.bx([x - 0.09, y - 0.045, 0.13], [x + 0.09, y + 0.045, 0.2], Metal(IRON));
}
/// A round shield with a boss, leaning against a wall that faces +y.
fn shield(s: &mut Scene, x: f32, y: f32, z: f32, k: f32, c: V) {
    s.ell([x, y, z], [0.1 * k, 0.025, 0.1 * k], Clay(c));
    s.ell([x, y + 0.012, z], [0.065 * k, 0.025, 0.065 * k], Metal(BRONZE));
    s.ell([x, y + 0.03, z], [0.025 * k, 0.02, 0.025 * k], Clay(c));
}
fn spears(s: &mut Scene, x: f32, y: f32, n: usize) {
    for i in 0..n {
        let x = x + i as f32 * 0.05;
        s.cap([x, y + 0.1, 0.0], [x + 0.02, y, 0.56], 0.008, Wood(CEDAR, 2));
        s.cone(x + 0.02, y, 0.56, 0.66, 0.018, 0.002, Metal(SILVER));
    }
}
/// A trodden patch on bare rock, with no edge that follows the tiles.
fn trodden(s: &mut Scene, x: f32, y: f32, k: f32, c: V, salt: usize) {
    for i in 0..9 {
        let (a, d) = (r(salt + i, 1) * 2.0 * PI, 0.45 * k * r(salt + i, 2));
        let (w, h) = (k * (0.3 + 0.2 * r(salt + i, 3)), k * (0.26 + 0.16 * r(salt + i, 4)));
        s.ell([x + a.cos() * d, y + a.sin() * d, 0.0], [w, h, 0.012 + 0.001 * i as f32], Dirt(c));
    }
}
/// A workshop: a room behind and an open hearth yard in front.
fn workshop(s: &mut Scene, wall: Mat, leaf: V) {
    ground(s, 2.0, EARTH);
    block(s, [0.12, 0.12], [1.2, 1.0], 0.0, 0.6, wall);
    door_l(s, 0.72, 1.0, 0.0, 0.24, 0.4, leaf);
    win_l(s, 0.32, 1.0, 0.3);
    win_r(s, 1.2, 0.3, 0.32);
}
fn fire(s: &mut Scene, x: f32, y: f32, z: f32) {
    s.ell([x, y, z + 0.05], [0.06, 0.05, 0.08], Glow(rgb(0xF5B050)));
    s.ell([x + 0.02, y, z + 0.1], [0.03, 0.03, 0.06], Glow(rgb(0xFFD890)));
}
/// A winged sphinx in a Phoenician crown, facing +x.
fn sphinx(s: &mut Scene, m: Mat, wing: V) {
    let paw = |s: &mut Scene, x: f32, y: f32| {
        s.cap([x, y, 0.16], [x + 0.03, y, 0.02], 0.03, m);
        s.ell([x + 0.06, y, 0.02], [0.05, 0.03, 0.022], m);
    };
    s.ell([-0.02, 0.0, 0.19], [0.21, 0.08, 0.085], m);
    for y in [-0.05, 0.05] {
        paw(s, 0.12, y);
        paw(s, -0.18, y);
        s.ell([-0.17, y, 0.13], [0.075, 0.04, 0.09], m);
        // Wings sweep up and back in three rows of feathers.
        for i in 0..5 {
            let f = i as f32;
            s.cap(
                [0.08, y * 1.3, 0.24],
                [-0.06 - f * 0.05, y * 2.2, 0.56 - f * 0.065],
                0.024,
                if i % 2 == 0 { Clay(wing) } else { Clay(OCHRE) },
            );
        }
    }
    s.cap([0.13, 0.0, 0.22], [0.17, 0.0, 0.36], 0.05, m);
    s.ell([0.185, 0.0, 0.42], [0.055, 0.05, 0.06], m);
    s.ell([0.165, 0.0, 0.41], [0.06, 0.065, 0.075], Clay(DARKWOOD));
    s.ell([0.2, 0.0, 0.42], [0.048, 0.042, 0.055], m);
    s.cone(0.175, 0.0, 0.47, 0.56, 0.05, 0.075, Metal(GOLD));
    s.cap([-0.22, 0.0, 0.2], [-0.3, 0.0, 0.34], 0.016, m);
}

pub fn building(s: &mut Scene, id: &str, stage: usize) {
    s.seed = 40.0 + stage as f32;
    match id {
        "woodcutters" => woodcutters(s),
        "quarry" => quarry(s),
        "copper_mine" => mine(s, "copper"),
        "iron_mine" => mine(s, "ironore"),
        "silver_mine" => mine(s, "silverore"),
        "sheepfold" => sheepfold(s),
        "murex_landing" => murex_landing(s),
        "foundry" | "bloomery" => foundry(s, id),
        "bronzesmith" | "blacksmith" => bronzesmith(s, id),
        "weaver" => weaver(s),
        "linen_weaver" => linen_weaver(s),
        "robe_maker" => robe_maker(s),
        "dyeworks" => dyeworks(s),
        "mint" => mint(s),
        "shipyard" => shipyard(s),
        "temple_astarte" => temple_astarte(s),
        "temple_eshmun" => temple_eshmun(s),
        "temple_baal" => temple_baal(s),
        "wrestling_ground" => wrestling_ground(s),
        "hero_hall" => hero_hall(s),
        "scribal_school" => scribal_school(s),
        "letters_court" => letters_court(s),
        "singers_school" => singers_school(s),
        "banquet_hall" => banquet_hall(s),
        "palms" => palms(s, stage),
        "pillar" => pillar(s),
        "sphinx" => lone_sphinx(s),
        "lotus_pool" => lotus_pool(s),
        "pavilion" => pavilion(s),
        "stele" => stele(s),
        "arsenal" => arsenal(s),
        "barracks" => barracks(s),
        "tower" => tower(s),
        "wall" => wall(s),
        "great_temple" | "great_temple_eshmun" => great_temple(s, id == "great_temple", stage),
        "palace" => palace(s, stage),
        "mole" => mole(s, stage),
        "royal_tomb" => royal_tomb(s, stage),
        "water_boats" => water_boats(s),
        "ferry" => ferry(s),
        "bridge" => bridge(s, stage > 0),
        "square" => square(s),
        "altar" => altar(s),
        // What lines an avenue; each stands at the back corner of its tile.
        "avenue" => match stage {
            0 | 2 => {
                s.cyl(0.13, 0.13, 0.0, 0.05, 0.12, Ashlar(LIME, 0.2));
                s.cyl(0.13, 0.13, 0.03, 0.055, 0.09, Dirt(rgb(0x6E5236)));
                // A young cypress.
                let h = if stage == 0 { 1.0 } else { 0.86 };
                s.cap([0.13, 0.13, 0.04], [0.13, 0.13, 0.3], 0.02, Bark);
                for i in 0..9 {
                    let t = i as f32 / 8.0;
                    let w = 0.095 * (1.0 - t).powf(0.7) * (0.75 + 0.5 * (t * 5.0).min(1.0)) + 0.012;
                    s.ell([0.13, 0.13, (0.24 + 0.72 * t) * h], [w, w, 0.12], Leaf(rgb(0x3F6A3A)));
                }
            }
            1 => {
                // A lamp on a small column.
                s.bx([0.04, 0.04, 0.0], [0.24, 0.24, 0.07], Ashlar(LIME, 0.2));
                s.cone(0.14, 0.14, 0.07, 0.5, 0.045, 0.036, Plaster(WHITE));
                s.cyl(0.14, 0.14, 0.4, 0.43, 0.043, Flat(PURPLE));
                s.bx([0.07, 0.07, 0.5], [0.21, 0.21, 0.54], Ashlar(WHITE, 0.4));
                s.cone(0.14, 0.14, 0.54, 0.62, 0.03, 0.08, Metal(BRONZE));
                s.ell([0.14, 0.14, 0.66], [0.035, 0.035, 0.06], Glow(rgb(0xF5B050)));
            }
            _ => {
                // A little sphinx on a block.
                s.bx([0.02, 0.02, 0.0], [0.28, 0.28, 0.2], Ashlar(LIME, 0.2));
                s.bx([0.0, 0.0, 0.2], [0.3, 0.3, 0.235], Ashlar(WHITE, 0.4));
                s.at(PI / 4.0, [0.15, 0.15, 0.235], 0.52, |s| sphinx(s, Rock(rgb(0xE0CDA2)), BLUE));
            }
        },
        "great_house" => great_house(s),
        _ => panic!("no model for '{id}'"),
    }
}
