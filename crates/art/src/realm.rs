//! Mines and workshops, temples, schools, soldiers' quarters, ornaments, great
//! works and great houses.
use crate::models::*;
use crate::trace::{Mat::*, *};
use std::f32::consts::PI;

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
/// Crags like those of the open rock, so that a cutting looks part of them:
/// where each one stands, and how large it is.
fn crags(s: &mut Scene, at: &[(f32, f32, f32)], shade: V, vein: V) {
    for (i, (x, y, k)) in at.iter().enumerate() {
        s.at(0.0, [*x, *y, 0.0], *k, |s| crag(s, i + 1, shade, vein));
    }
}
/// The colours of an ore: the vein, and the rock that holds it.
fn vein(kind: &str) -> (V, V) {
    match kind {
        "copper" => (rgb(0x3FA088), rgb(0xA08A6C)),
        "ironore" => (rgb(0xA8402A), rgb(0x9A8068)),
        _ => (rgb(0xE2E8EE), rgb(0x8E8A86)),
    }
}
/// The mouth of a mine in the crag that holds its ore, and what comes out.
fn mine(s: &mut Scene, kind: &str) {
    let (ore, base) = vein(kind);
    let spoil = mix(base, rgb(0xC9A878), 0.45);
    trodden(s, 1.3, 1.4, 0.75, spoil, 3);
    crags(
        s,
        &[(-0.08, -0.08, 1.15), (0.85, -0.1, 1.0), (-0.12, 0.85, 0.85), (0.35, 0.3, 0.95), (1.4, 0.45, 0.5)],
        base,
        ore,
    );
    // Props and a dark opening.
    s.bx([0.68, 0.7, 0.0], [1.14, 1.26, 0.52], Rock(base));
    s.bx([0.72, 0.9, 0.0], [1.1, 1.27, 0.46], Flat(HOLE));
    for x in [0.7, 1.12] {
        s.cyl(x, 1.28, 0.0, 0.48, 0.035, Bark);
    }
    s.cap([0.62, 1.28, 0.5], [1.2, 1.28, 0.5], 0.04, Bark);
    s.bx([0.8, 1.28, 0.0], [1.04, 1.8, 0.025], Wood(rgb(0x9A7A54), 1));
    heap(s, 1.55, 1.05, 0.0, 1.1, ore, 3);
    heap(s, 1.6, 1.55, 0.0, 0.85, ore, 23);
    heap(s, 0.45, 1.62, 0.0, 0.9, base, 43);
    for i in 0..3 {
        basket(s, 1.24 + i as f32 * 0.05, 1.35 + i as f32 * 0.17, 0.0, ore);
    }
    s.cap([0.5, 1.5, 0.0], [0.64, 1.31, 0.4], 0.012, Wood(CEDAR, 2));
}
/// A crag cut back in benches, with squared blocks waiting on the floor.
fn quarry(s: &mut Scene) {
    let (bare, fresh) = (rgb(0xA8977E), rgb(0xD6C7A6));
    trodden(s, 1.25, 1.3, 0.85, mix(bare, fresh, 0.6), 5);
    crags(
        s,
        &[(-0.1, -0.1, 1.2), (0.75, -0.12, 1.05), (-0.12, 0.75, 1.05), (1.35, 0.0, 0.7), (0.0, 1.4, 0.65)],
        bare,
        bare,
    );
    // Benches of fresh stone, each a course lower and ragged at its ends.
    for i in 0..4 {
        let (d, h) = (0.52 + 0.17 * i as f32, 0.68 - 0.17 * i as f32);
        for j in 0..7 {
            let a = 0.3 + 0.17 * j as f32;
            let cut = 0.05 * r(i * 9 + j, 61);
            let top = h - 0.05 * r(i * 9 + j, 62);
            let c = Rock(mix(fresh, bare, 0.35 * r(i * 9 + j, 63)));
            if a + 0.17 < 1.62 - 0.12 * i as f32 {
                s.bx([a, 0.25, 0.0], [a + 0.168, d - cut, top], c);
                s.bx([0.25, a, 0.0], [d - cut, a + 0.168, top], c);
            }
        }
    }
    for (i, (x, y)) in [(1.35, 1.3), (1.68, 1.2), (1.4, 1.65), (1.74, 1.58)].into_iter().enumerate() {
        s.bx([x - 0.13, y - 0.1, 0.0], [x + 0.13, y + 0.1, 0.17], Ashlar(LIME, 0.5));
        if i == 3 {
            s.bx([x - 0.12, y - 0.09, 0.17], [x + 0.11, y + 0.09, 0.33], Ashlar(LIME, 0.5));
        }
    }
    // Shear-legs over the cut.
    s.cap([1.0, 1.15, 0.0], [1.15, 1.2, 1.1], 0.026, Wood(CEDAR, 2));
    s.cap([1.5, 0.95, 0.0], [1.15, 1.2, 1.1], 0.026, Wood(CEDAR, 2));
    s.cap([1.15, 1.2, 1.08], [1.35, 1.3, 0.2], 0.007, Flat(STRAW));
    ladder(s, 0.85, 1.12, 0.45);
    heap(s, 0.6, 1.72, 0.0, 0.8, fresh, 7);
    heap(s, 1.75, 0.75, 0.0, 0.6, bare, 19);
}
/// A workshop: a room behind and an open hearth yard in front.
fn workshop(s: &mut Scene, wall: Mat, leaf: V) {
    ground(s, 2.0, EARTH);
    block(s, [0.12, 0.12], [1.2, 1.0], 0.0, 0.6, wall);
    door_l(s, 0.72, 1.0, 0.0, 0.24, 0.4, leaf);
    win_l(s, 0.32, 1.0, 0.3);
    win_r(s, 1.2, 0.3, 0.32);
}
/// The common form of the smaller temples: a court, a porch and a hall.
fn temple(s: &mut Scene, paint: V, second: V, leaf: V) {
    ground(s, 3.0, SAND);
    let w = Ashlar(LIME, 0.17);
    s.bx([0.08, 0.08, 0.0], [2.92, 2.92, 0.09], Ashlar(SAND, 0.2));
    s.bx([0.25, 0.2, 0.09], [2.35, 2.0, 0.2], w);
    for i in 0..3 {
        s.bx([0.85, 2.0, 0.09], [1.75, 2.1 + i as f32 * 0.09, 0.2 - i as f32 * 0.036], Ashlar(WHITE, 0.3));
    }
    s.bx([0.35, 0.28, 0.2], [2.25, 1.45, 1.2], w);
    s.bx([0.3, 0.23, 1.18], [2.3, 1.5, 1.29], Ashlar(WHITE, 0.3));
    s.bx([0.42, 0.35, 1.28], [2.18, 1.38, 1.3], MudRoof);
    merlons(s, [0.3, 0.23], [2.3, 1.5], 1.29, WHITE, false);
    band(s, [0.35, 0.28], [2.25, 1.45], 0.98, 0.07, paint);
    band(s, [0.35, 0.28], [2.25, 1.45], 0.9, 0.03, second);
    for x in [0.5, 1.02, 1.58, 2.1] {
        column(s, x, 1.88, 0.2, 0.98, 0.06);
    }
    s.bx([0.38, 1.45, 0.97], [2.22, 1.98, 1.07], Ashlar(WHITE, 0.3));
    s.bx([0.38, 1.97, 0.99], [2.225, 1.99, 1.05], Flat(paint));
    s.bx([2.21, 1.45, 0.99], [2.232, 1.99, 1.05], Flat(paint));
    s.bx([1.1, 1.44, 0.2], [1.5, 1.47, 0.82], Wood(leaf, 0));
    for y in [0.5, 0.95] {
        win_r(s, 2.25, y, 0.62);
    }
}
fn dove(s: &mut Scene, x: f32, y: f32, z: f32) {
    s.ell([x, y, z + 0.03], [0.04, 0.025, 0.025], Clay(WHITE));
    s.ell([x + 0.035, y, z + 0.055], [0.018; 3], Clay(WHITE));
}
/// A standing stone that stood for a god.
fn betyl(s: &mut Scene, x: f32, y: f32, z: f32, h: f32) {
    s.bx([x - 0.13, y - 0.1, z], [x + 0.13, y + 0.1, z + 0.06], Ashlar(WHITE, 0.3));
    s.cone(x, y, z + 0.06, z + h * 0.8, 0.09, 0.065, Rock(STONE));
    s.ell([x, y, z + h * 0.8], [0.065, 0.065, 0.08], Rock(STONE));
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
/// A great house or palace wall with buttresses and a high painted frieze.
fn mansion(s: &mut Scene, a: [f32; 2], b: [f32; 2], z0: f32, z1: f32, wall: Mat, paint: V) {
    block(s, a, b, z0, z1, wall);
    band(s, a, b, z1 - 0.2, 0.06, paint);
}

pub fn building(s: &mut Scene, id: &str, stage: usize) {
    s.seed = 40.0 + stage as f32;
    match id {
        "woodcutters" => {
            ground(s, 2.0, EARTH);
            block(s, [0.12, 0.12], [0.95, 0.8], 0.0, 0.46, Wood(rgb(0x9A6E44), 2));
            door_l(s, 0.4, 0.8, 0.0, 0.24, 0.34, DARKWOOD);
            for i in 0..9 {
                let (row, k) = if i < 4 {
                    (0, i)
                } else if i < 7 {
                    (1, i - 4)
                } else {
                    (2, i - 7)
                };
                let (y, z) = (1.2 + k as f32 * 0.16 + row as f32 * 0.08, 0.08 + row as f32 * 0.14);
                log(s, [0.25, y, z], [1.3, y, z], 0.076);
            }
            // A trunk on trestles, half sawn into planks.
            for x in [1.35, 1.75] {
                for d in [-0.1, 0.1] {
                    s.cap([x, 0.5 + d * 1.6, 0.0], [x, 0.5 - d * 0.3, 0.3], 0.018, Wood(CEDAR, 2));
                }
            }
            log(s, [1.2, 0.5, 0.36], [1.9, 0.5, 0.36], 0.08);
            for i in 0..4 {
                s.bx(
                    [1.5, 0.9 + i as f32 * 0.02, i as f32 * 0.03],
                    [1.9, 1.15 + i as f32 * 0.02, 0.025 + i as f32 * 0.03],
                    Wood(rgb(0xD0A46C), 0),
                );
            }
            s.cyl(1.6, 1.55, 0.0, 0.14, 0.09, Bark);
            s.cap([1.6, 1.55, 0.16], [1.78, 1.6, 0.34], 0.012, Wood(CEDAR, 2));
            s.bx([1.55, 1.52, 0.12], [1.63, 1.58, 0.2], Metal(BRONZE));
            bush(s, 1.75, 1.8, 0.8, DARKLEAF, 4);
        }
        "quarry" => quarry(s),
        "copper_mine" => mine(s, "copper"),
        "iron_mine" => mine(s, "ironore"),
        "silver_mine" => mine(s, "silverore"),
        "sheepfold" => {
            ground(s, 2.0, rgb(0xA9A560));
            block(s, [0.12, 0.12], [0.95, 0.7], 0.0, 0.44, Mudbrick);
            door_l(s, 0.4, 0.7, 0.0, 0.22, 0.32, DARKWOOD);
            fence(s, [0.12, 0.95], [0.12, 1.88]);
            fence(s, [0.12, 1.88], [1.88, 1.88]);
            fence(s, [1.88, 0.2], [1.88, 1.88]);
            fence(s, [1.05, 0.2], [1.88, 0.2]);
            for i in 0..8 {
                let (x, y) = (0.4 + 1.25 * r(i, 11), 0.95 + 0.75 * r(i, 12));
                s.at(r(i, 13) * 6.3, [x, y, 0.0], 1.0, |s| {
                    let fleece = if i == 5 { rgb(0x6B5A4A) } else { rgb(0xEDE4D0) };
                    for j in 0..6 {
                        s.ell(
                            [-0.08 + 0.03 * j as f32, 0.02 * (j % 3) as f32 - 0.02, 0.14 + 0.015 * (j % 2) as f32],
                            [0.06, 0.06, 0.06],
                            Rock(fleece),
                        );
                    }
                    s.ell([0.13, 0.0, 0.18], [0.04, 0.028, 0.03], Clay(rgb(0x5A4636)));
                    for (dx, dy) in [(0.06, 0.03), (0.06, -0.03), (-0.06, 0.03), (-0.06, -0.03)] {
                        s.cap([dx, dy, 0.1], [dx, dy, 0.0], 0.011, Clay(rgb(0x5A4636)));
                    }
                });
            }
            for i in 0..3 {
                s.ell([1.2 + i as f32 * 0.17, 0.42, 0.07], [0.09, 0.08, 0.07], Rock(rgb(0xEDE4D0)));
            }
        }
        "murex_landing" => {
            pier(s, 2.0);
            block(s, [0.15, 0.15], [0.9, 0.75], 0.12, 0.56, Wood(rgb(0xA07C54), 2));
            door_l(s, 0.4, 0.75, 0.12, 0.22, 0.32, PURPLE);
            // Wicker pots on lines, and heaps of spiny shells.
            for i in 0..5 {
                let x = 1.15 + (i % 3) as f32 * 0.27;
                let y = 0.35 + (i / 3) as f32 * 0.3;
                s.cone(x, y, 0.12, 0.3, 0.11, 0.05, Reed(REED, 2));
            }
            for (hx, hy, salt) in [(0.5, 1.35, 1), (1.2, 1.5, 31)] {
                s.cone(hx, hy, 0.12, 0.28, 0.27, 0.04, Rock(rgb(0xD0B8A8)));
                for i in 0..34 {
                    let (a, d) = (r(i + salt, 4) * 2.0 * PI, r(i + salt, 5) * 0.26);
                    let (x, y, z) = (hx + a.cos() * d, hy + a.sin() * d, 0.14 + (0.26 - d) * 0.6);
                    let c = if i % 3 == 0 { rgb(0xB58A9A) } else { rgb(0xD8C4A4) };
                    s.ell([x, y, z], [0.045, 0.035, 0.035], Clay(c));
                    s.cap([x, y, z], [x + 0.07 * a.sin(), y + 0.06 * a.cos(), z + 0.03], 0.012, Clay(c));
                }
            }
            for y in [1.75, 1.3] {
                basket(s, 1.75, y, 0.12, rgb(0xB58A9A));
            }
            s.at(0.4, [1.6, 1.0, 0.12], 0.35, |s| {
                s.ell([0.0, 0.0, 0.06], [0.5, 0.2, 0.12], Wood(rgb(0x8E6238), 0));
            });
        }
        "foundry" | "bloomery" => {
            let bronze = id == "foundry";
            workshop(s, if bronze { Plaster(rgb(0xD8B48A)) } else { Mudbrick }, DARKWOOD);
            band(s, [0.12, 0.12], [1.2, 1.0], 0.46, 0.05, if bronze { COPPER } else { IRON });
            furnace(s, 1.45, 0.5, 1.15);
            if bronze {
                furnace(s, 1.6, 1.2, 0.8);
            }
            // Bellows and a heap of charcoal.
            s.ell([1.1, 1.3, 0.08], [0.14, 0.09, 0.07], Clay(rgb(0x7A4B2A)));
            s.cap([1.2, 1.25, 0.08], [1.4, 1.05, 0.08], 0.015, Clay(DARKWOOD));
            heap(s, 0.35, 1.6, 0.0, 0.95, SOOT, 61);
            if bronze {
                heap(s, 0.35, 1.2, 0.0, 0.7, rgb(0x4F9A7C), 71);
                ingots(s, 0.85, 1.55, 0.0, 4, COPPER);
                ingots(s, 1.15, 1.72, 0.0, 3, rgb(0xC9CDCB));
                ingots(s, 1.6, 1.72, 0.0, 5, BRONZE);
            } else {
                heap(s, 0.4, 1.22, 0.0, 0.7, rgb(0x9A4A30), 71);
                heap(s, 1.65, 1.2, 0.0, 0.55, rgb(0x3E3A38), 81);
                anvil(s, 0.95, 1.6);
                for i in 0..4 {
                    s.cap(
                        [1.35 + i as f32 * 0.09, 1.55, 0.03],
                        [1.35 + i as f32 * 0.09, 1.85, 0.03],
                        0.028,
                        Metal(IRON),
                    );
                }
            }
        }
        "bronzesmith" | "blacksmith" => {
            let bronze = id == "bronzesmith";
            let c = if bronze { BRONZE } else { IRON };
            workshop(
                s,
                if bronze { Plaster(rgb(0xE6CDA0)) } else { Plaster(rgb(0xBFA78A)) },
                if bronze { BLUE } else { RED },
            );
            // The forge under a chimney, and an awning over the anvil.
            s.bx([1.25, 0.25, 0.0], [1.7, 0.7, 0.24], Ashlar(rgb(0xB59A78), 0.12));
            s.cyl(1.45, 0.45, 0.24, 0.26, 0.13, Glow(rgb(0xF08030)));
            s.bx([1.28, 0.28, 0.24], [1.36, 0.67, 0.7], Ashlar(rgb(0xB59A78), 0.12));
            shade(s, [0.3, 1.0], [1.15, 1.6], 0.56, 0.1, if bronze { OCHRE } else { RED }, WHITE);
            anvil(s, 0.75, 1.45);
            for i in 0..3 {
                shield(s, 1.35 + i as f32 * 0.22, 1.75, 0.11, 1.05, [RED, BLUE, OCHRE][i]);
            }
            if bronze {
                for i in 0..3 {
                    s.cone(1.5 + (i % 2) as f32 * 0.2, 1.1 + i as f32 * 0.13, 0.0, 0.13, 0.05, 0.085, Metal(c));
                }
            } else {
                spears(s, 1.45, 1.15, 6);
            }
            ingots(s, 0.35, 1.72, 0.0, 3, c);
        }
        "weaver" => {
            ground(s, 2.0, SAND);
            block(s, [0.12, 0.12], [1.3, 0.9], 0.0, 0.6, Plaster(rgb(0xEAD8B4)));
            band(s, [0.12, 0.12], [1.3, 0.9], 0.46, 0.05, PURPLE);
            door_l(s, 0.3, 0.9, 0.0, 0.24, 0.4, rgb(0x3F8A6B));
            win_r(s, 1.3, 0.4, 0.3);
            // An upright loom with weights.
            for x in [0.75, 1.3] {
                s.cap([x, 1.3, 0.0], [x, 1.14, 0.72], 0.022, Wood(CEDAR, 2));
            }
            s.cap([0.68, 1.15, 0.7], [1.37, 1.15, 0.7], 0.024, Wood(CEDAR, 2));
            s.quad(
                [0.8, 1.16, 0.68],
                [1.25, 1.16, 0.68],
                [1.25, 1.22, 0.36],
                [0.8, 1.22, 0.36],
                Cloth(RED, OCHRE, 0.09),
            );
            s.quad(
                [0.8, 1.22, 0.36],
                [1.25, 1.22, 0.36],
                [1.25, 1.28, 0.1],
                [0.8, 1.28, 0.1],
                Cloth(WHITE, LIME, 0.04),
            );
            for i in 0..6 {
                s.ell([0.84 + i as f32 * 0.075, 1.29, 0.08], [0.022, 0.022, 0.03], Clay(TERRA));
            }
            // Dyed lengths on a line.
            for x in [1.5, 1.86] {
                s.cyl(x, 0.4, 0.0, 0.66, 0.016, Wood(CEDAR, 2));
                s.cyl(x, 1.75, 0.0, 0.66, 0.016, Wood(CEDAR, 2));
            }
            for (i, c) in [BLUE, OCHRE, RED].into_iter().enumerate() {
                let y = 0.45 + i as f32 * 0.44;
                s.quad(
                    [1.68, y, 0.64],
                    [1.68, y + 0.38, 0.64],
                    [1.72, y + 0.38, 0.2],
                    [1.72, y, 0.2],
                    Cloth(c, mul(c, 0.85), 0.1),
                );
            }
            s.cap([1.68, 0.4, 0.65], [1.68, 1.8, 0.65], 0.007, Flat(STRAW));
            for i in 0..4 {
                basket(s, 0.3 + (i % 2) as f32 * 0.2, 1.5 + (i / 2) as f32 * 0.2, 0.0, rgb(0xEDE4D0));
            }
        }
        "dyeworks" => {
            ground(s, 3.0, rgb(0xB59A78));
            block(s, [0.12, 0.12], [1.7, 0.95], 0.0, 0.58, Plaster(rgb(0xDCC3A0)));
            band(s, [0.12, 0.12], [1.7, 0.95], 0.44, 0.05, PURPLE);
            door_l(s, 1.1, 0.95, 0.0, 0.26, 0.4, PURPLE);
            win_l(s, 0.5, 0.95, 0.3);
            // Rows of vats, from grey broth to full purple.
            for i in 0..9 {
                let (x, y) = (0.45 + (i % 3) as f32 * 0.55, 1.35 + (i / 3) as f32 * 0.52);
                s.cone(x, y, 0.0, 0.2, 0.2, 0.225, Plaster(rgb(0x9A7B60)));
                let c = [rgb(0x8E8A5A), rgb(0x6A5A78), rgb(0x8A2A78)][(i + i / 3) % 3];
                s.cyl(x, y, 0.19, 0.205, 0.19, Clay(c));
            }
            // Wool drying, and the hill of broken shells every dyeworks left behind.
            for x in [2.1, 2.85] {
                s.cyl(x, 0.55, 0.0, 0.75, 0.02, Wood(CEDAR, 2));
            }
            s.cap([2.1, 0.55, 0.73], [2.85, 0.55, 0.73], 0.01, Flat(STRAW));
            for i in 0..3 {
                let x = 2.14 + i as f32 * 0.24;
                let c = [PURPLE, rgb(0x9A3A6A), rgb(0x5A2A78)][i];
                s.quad(
                    [x, 0.55, 0.72],
                    [x + 0.2, 0.55, 0.72],
                    [x + 0.2, 0.62, 0.25],
                    [x, 0.62, 0.25],
                    Cloth(c, mul(c, 0.8), 0.07),
                );
            }
            s.cone(2.4, 1.95, 0.0, 0.3, 0.42, 0.06, Rock(rgb(0xD0B8A8)));
            for i in 0..90 {
                let (a, d) = (r(i, 4) * 2.0 * PI, r(i, 5).sqrt() * 0.42);
                let z = (0.42 - d) * 0.75;
                let c = [rgb(0xE4D4BA), rgb(0xC8A8A8), rgb(0xB58A9A)][i % 3];
                s.ell([2.4 + a.cos() * d, 1.95 + a.sin() * d, 0.03 + z], [0.05, 0.04, 0.035], Clay(c));
            }
            basket(s, 2.2, 1.2, 0.0, rgb(0xB58A9A));
            basket(s, 2.45, 1.25, 0.0, rgb(0xB58A9A));
        }
        "mint" => {
            ground(s, 2.0, SAND);
            block(s, [0.12, 0.12], [1.3, 1.25], 0.0, 0.72, Ashlar(rgb(0xDCCBA6), 0.16));
            band(s, [0.12, 0.12], [1.3, 1.25], 0.56, 0.06, BLUE);
            merlons(s, [0.12, 0.12], [1.3, 1.25], 0.79, LIME, false);
            door_l(s, 0.55, 1.25, 0.0, 0.26, 0.44, IRON);
            for x in [0.25, 1.0] {
                win_l(s, x, 1.25, 0.32);
            }
            // The cupel hearth where silver is parted from lead.
            furnace(s, 1.55, 0.45, 0.8);
            s.bx([0.3, 1.5, 0.0], [0.95, 1.75, 0.16], Wood(CEDAR, 0));
            for i in 0..12 {
                let (x, y) = (0.36 + (i % 6) as f32 * 0.1, 1.57 + (i / 6) as f32 * 0.1);
                s.cyl(x, y, 0.16, 0.175 + 0.012 * (i % 3) as f32, 0.036, Metal(SILVER));
            }
            // A block, a die and a hammer.
            s.cyl(1.35, 1.6, 0.0, 0.18, 0.09, Bark);
            s.cyl(1.35, 1.6, 0.18, 0.22, 0.04, Metal(IRON));
            s.cap([1.4, 1.65, 0.23], [1.6, 1.75, 0.3], 0.013, Wood(CEDAR, 2));
            s.bx([1.33, 1.6, 0.22], [1.43, 1.68, 0.29], Metal(IRON));
            heap(s, 1.65, 1.1, 0.0, 0.7, rgb(0x9FA8B0), 13);
        }
        "shipyard" => {
            pier(s, 3.0);
            s.bx([0.05, 0.05, 0.1], [2.95, 2.95, 0.125], Dirt(rgb(0xC4A878)));
            block(s, [0.15, 0.15], [1.1, 0.75], 0.12, 0.68, Wood(rgb(0xA07C54), 2));
            door_l(s, 0.45, 0.75, 0.12, 0.3, 0.42, DARKWOOD);
            // A hull on the slip, its ribs showing.
            s.at(PI / 4.0, [1.75, 1.75, 0.16], 1.35, |s| {
                s.cap([-0.75, 0.0, 0.06], [0.75, 0.0, 0.06], 0.03, Wood(CEDAR, 0));
                for i in 0..15 {
                    let t = i as f32 / 14.0 * 2.0 - 1.0;
                    let w = 0.26 * (1.0 - t.abs().powf(2.4)).max(0.0).sqrt();
                    let h = 0.24 + 0.2 * t.abs().powi(3);
                    for g in [-1.0, 1.0] {
                        s.cap([t * 0.76, 0.0, 0.06], [t * 0.76, g * w * 0.8, 0.12], 0.016, Wood(rgb(0xC09058), 2));
                        s.cap([t * 0.76, g * w * 0.8, 0.12], [t * 0.76, g * w, h], 0.016, Wood(rgb(0xC09058), 2));
                    }
                }
                for i in 0..14 {
                    let f = |i: usize| {
                        let t = i as f32 / 14.0 * 2.0 - 1.0;
                        (t * 0.76, 0.265 * (1.0 - t.abs().powf(2.4)).max(0.0).sqrt(), 0.24 + 0.2 * t.abs().powi(3))
                    };
                    let ((x0, w0, h0), (x1, w1, h1)) = (f(i), f(i + 1));
                    for g in [-1.0, 1.0] {
                        s.cap([x0, g * w0, h0], [x1, g * w1, h1], 0.016, Wood(rgb(0x9A6536), 0));
                        if i < 10 {
                            s.quad(
                                [x0, g * w0 * 0.8, 0.1],
                                [x1, g * w1 * 0.8, 0.1],
                                [x1, g * w1, h1 * 0.72],
                                [x0, g * w0, h0 * 0.72],
                                Wood(rgb(0xB07A44), 0),
                            );
                        }
                    }
                }
                s.cap([0.74, 0.0, 0.4], [0.84, 0.0, 0.66], 0.03, Wood(rgb(0x9A6536), 2));
                s.cap([0.84, 0.0, 0.66], [0.95, 0.0, 0.62], 0.03, Wood(rgb(0x9A6536), 2));
                s.cap([-0.74, 0.0, 0.4], [-0.86, 0.0, 0.64], 0.028, Wood(rgb(0x9A6536), 2));
            });
            for i in 0..5 {
                let y = 0.3 + (i % 3) as f32 * 0.16 + (i / 3) as f32 * 0.08;
                log(s, [1.5, y, 0.2 + (i / 3) as f32 * 0.13], [2.6, y, 0.2 + (i / 3) as f32 * 0.13], 0.07);
            }
            for i in 0..4 {
                s.bx(
                    [0.3, 2.35 + i as f32 * 0.02, 0.12 + i as f32 * 0.035],
                    [1.1, 2.7 + i as f32 * 0.02, 0.15 + i as f32 * 0.035],
                    Wood(rgb(0xD0A46C), 0),
                );
            }
            s.cone(0.4, 1.3, 0.12, 0.34, 0.14, 0.16, Clay(SOOT));
            s.cyl(0.4, 1.3, 0.33, 0.345, 0.14, Clay(rgb(0x1E1814)));
        }
        "temple_astarte" => {
            temple(s, rgb(0xC0506A), GOLD, rgb(0x9A3A52));
            // Doves, a basin with fish and a small grove.
            s.cyl(0.6, 2.55, 0.09, 0.22, 0.27, Ashlar(WHITE, 0.2));
            s.cyl(0.6, 2.55, 0.2, 0.225, 0.22, Water);
            for (x, y, z) in
                [(0.8, 2.5, 0.22), (1.35, 2.75, 0.32), (0.7, 1.45, 1.42), (1.7, 1.46, 1.42), (2.25, 0.9, 1.42)]
            {
                dove(s, x, y, z);
            }
            s.bx([1.18, 2.62, 0.09], [1.5, 2.85, 0.32], Ashlar(WHITE, 0.2));
            fire(s, 1.28, 2.72, 0.32);
            for (i, (x, y)) in [(2.65, 0.4), (2.65, 1.15), (2.6, 2.6)].into_iter().enumerate() {
                olive(s, x, y, 1.0, 51 + i);
            }
            for i in 0..4 {
                flowers(s, 2.0 + i as f32 * 0.16, 2.75, [RED, rgb(0xE7C6D8)][i % 2], 60 + i);
            }
        }
        "temple_eshmun" => {
            temple(s, rgb(0x3F8A6B), WHITE, rgb(0x2F6A52));
            // A spring led through basins, for the sick to bathe in.
            for (i, (x, y)) in [(2.62, 0.55), (2.62, 1.25), (2.62, 1.95)].into_iter().enumerate() {
                let z = 0.34 - i as f32 * 0.09;
                s.bx([x - 0.22, y - 0.3, 0.05], [x + 0.22, y + 0.3, z], Ashlar(WHITE, 0.2));
                s.bx([x - 0.17, y - 0.25, z - 0.03], [x + 0.17, y + 0.31, z + 0.004], Water);
            }
            // A serpent on a staff.
            s.cyl(1.3, 2.6, 0.09, 0.95, 0.022, Metal(BRONZE));
            for i in 0..22 {
                let f = |i: usize| {
                    let a = i as f32 * 0.75;
                    [1.3 + 0.06 * a.cos(), 2.6 + 0.06 * a.sin(), 0.16 + i as f32 * 0.036]
                };
                s.cap(f(i), f(i + 1), 0.02, Metal(rgb(0x4F9A6C)));
            }
            s.cyl(1.3, 2.6, 0.09, 0.15, 0.13, Ashlar(WHITE, 0.3));
            for i in 0..8 {
                bush(
                    s,
                    0.3 + (i % 4) as f32 * 0.18,
                    2.4 + (i / 4) as f32 * 0.24,
                    0.62,
                    if i % 3 == 0 { rgb(0x8AA35A) } else { LEAF },
                    i,
                );
            }
        }
        "temple_baal" => {
            temple(s, RED, rgb(0x2F4F78), rgb(0x7A2A1E));
            // The lord of the skies: two bulls, a tall stone and a great fire.
            for x in [0.55, 2.1] {
                s.bx([x - 0.2, 2.45, 0.09], [x + 0.2, 2.72, 0.24], Ashlar(WHITE, 0.2));
                s.at(PI / 2.0, [x, 2.56, 0.24], 1.25, |s| {
                    let m = Metal(BRONZE);
                    s.ell([-0.02, 0.0, 0.16], [0.13, 0.055, 0.065], m);
                    s.ell([0.08, 0.0, 0.2], [0.06, 0.05, 0.06], m);
                    s.ell([0.15, 0.0, 0.2], [0.05, 0.03, 0.032], m);
                    for y in [-0.03, 0.03] {
                        s.cap([0.07, y, 0.12], [0.08, y, 0.0], 0.016, m);
                        s.cap([-0.1, y, 0.12], [-0.1, y, 0.0], 0.016, m);
                        s.cap([0.13, y * 0.6, 0.23], [0.15, y * 2.2, 0.29], 0.01, Metal(GOLD));
                    }
                });
            }
            s.bx([1.12, 2.55, 0.09], [1.52, 2.88, 0.36], Ashlar(rgb(0xB8A484), 0.14));
            fire(s, 1.25, 2.72, 0.36);
            fire(s, 1.38, 2.7, 0.36);
            betyl(s, 2.65, 1.2, 0.09, 0.95);
            palm(s, 2.65, 0.45, 1.3, 71);
            palm(s, 2.7, 2.1, 1.1, 72);
        }
        "wrestling_ground" => {
            ground(s, 3.0, SAND);
            s.bx([0.6, 0.75, 0.0], [2.9, 2.9, 0.05], Ashlar(LIME, 0.2));
            s.bx([0.78, 0.93, 0.04], [2.72, 2.72, 0.056], Dirt(rgb(0xE8CE98)));
            block(s, [0.1, 0.1], [2.9, 0.55], 0.0, 0.56, Plaster(rgb(0xEAD8B4)));
            block(s, [0.1, 0.55], [0.5, 2.9], 0.0, 0.56, Plaster(rgb(0xEAD8B4)));
            band(s, [0.1, 0.1], [2.9, 0.55], 0.43, 0.05, TERRA);
            for i in 0..6 {
                column(s, 0.72 + i as f32 * 0.42, 0.75, 0.0, 0.5, 0.034);
            }
            for i in 1..6 {
                column(s, 0.62, 0.72 + i as f32 * 0.42, 0.0, 0.5, 0.034);
            }
            s.bx([0.5, 0.55, 0.49], [2.9, 0.8, 0.53], Wood(CEDAR, 0));
            s.bx([0.5, 0.55, 0.49], [0.68, 2.9, 0.53], Wood(CEDAR, 1));
            for i in 0..4 {
                amphora(s, 2.55, 0.95 + i as f32 * 0.14, 0.05, 0.75, rgb(0xC98B4B));
            }
            s.bx([1.2, 2.76, 0.05], [2.2, 2.88, 0.14], Ashlar(WHITE, 0.3));
        }
        "scribal_school" => {
            ground(s, 2.0, SAND);
            block(s, [0.12, 0.12], [1.88, 0.8], 0.0, 0.64, Plaster(WHITE));
            block(s, [0.12, 0.12], [0.95, 0.8], 0.64, 1.1, Plaster(WHITE));
            band(s, [0.12, 0.12], [1.88, 0.8], 0.5, 0.05, BLUE);
            band(s, [0.12, 0.12], [0.95, 0.8], 0.96, 0.05, BLUE);
            door_l(s, 1.35, 0.8, 0.0, 0.24, 0.42, BLUE);
            win_l(s, 0.4, 0.8, 0.32);
            win_l(s, 0.7, 0.8, 0.32);
            win_l(s, 0.5, 0.8, 0.78);
            shade(s, [0.2, 0.8], [1.2, 1.5], 0.56, 0.08, BLUE, WHITE);
            // Pupils on mats before a slab of letters.
            s.bx([1.5, 1.3, 0.0], [1.58, 1.75, 0.5], Ashlar(WHITE, 0.6));
            for i in 0..12 {
                let (y, z) = (1.35 + (i % 4) as f32 * 0.1, 0.4 - (i / 4) as f32 * 0.12);
                s.cap([1.585, y, z], [1.585, y + 0.05, z + 0.03 * r(i, 3)], 0.007, Flat(HOLE));
                s.cap([1.585, y + 0.03, z - 0.03], [1.585, y + 0.03, z + 0.05], 0.007, Flat(HOLE));
            }
            for i in 0..5 {
                let (x, y) = (0.4 + (i % 3) as f32 * 0.3, 1.25 + (i / 3) as f32 * 0.32);
                s.bx([x - 0.11, y - 0.1, 0.0], [x + 0.11, y + 0.1, 0.014], Reed(STRAW, 0));
                s.cone(x, y, 0.0, 0.17, 0.085, 0.05, Clay([OCHRE, TERRA, BLUE, RED, LEAF][i]));
                s.ell([x, y, 0.225], [0.04; 3], Clay(DARKWOOD));
                s.ell([x + 0.012, y, 0.22], [0.036; 3], Skin(rgb(0xB9784E)));
            }
            palm(s, 1.75, 1.0, 1.1, 81);
        }
        "letters_court" => {
            ground(s, 2.0, SAND);
            s.bx([0.08, 0.08, 0.0], [1.92, 1.92, 0.06], Ashlar(LIME, 0.2));
            // A half ring of benches round a speaker's stone.
            for ring in 0..3 {
                let rad = 0.55 + ring as f32 * 0.17;
                let h = 0.12 + ring as f32 * 0.1;
                for i in 0..15 {
                    let a = PI * (0.92 + 0.66 * i as f32 / 14.0);
                    s.at(a, [1.05, 1.05, 0.06], 1.0, |s| {
                        s.bx([rad, -0.075, 0.0], [rad + 0.17, 0.075, h], Ashlar(WHITE, 0.4));
                    });
                }
            }
            s.cyl(1.1, 1.1, 0.06, 0.16, 0.16, Ashlar(STONE, 0.3));
            s.cyl(1.1, 1.1, 0.16, 0.18, 0.13, Flat(BLUE));
            for (x, y) in [(1.7, 0.3), (0.3, 1.7)] {
                column(s, x, y, 0.06, 1.0, 0.06);
                sphinx_small(s, x, y, 1.0);
            }
            for i in 0..5 {
                let a = PI * (1.0 + 0.5 * i as f32 / 4.0);
                let (x, y) = (1.05 + 0.75 * a.cos(), 1.05 + 0.75 * a.sin());
                s.cone(x, y, 0.27, 0.46, 0.08, 0.05, Clay([RED, WHITE, OCHRE, BLUE, PURPLE][i]));
                s.ell([x, y, 0.52], [0.042; 3], Clay(DARKWOOD));
            }
            flowers(s, 1.75, 1.75, RED, 90);
        }
        "singers_school" => {
            ground(s, 2.0, SAND);
            block(s, [0.12, 0.12], [0.8, 1.88], 0.0, 0.62, Plaster(rgb(0xF0DDB8)));
            block(s, [0.8, 0.12], [1.88, 0.75], 0.0, 0.62, Plaster(rgb(0xF0DDB8)));
            band(s, [0.12, 0.12], [0.8, 1.88], 0.48, 0.05, PURPLE);
            band(s, [0.8, 0.12], [1.88, 0.75], 0.48, 0.05, PURPLE);
            door_r(s, 0.8, 1.2, 0.0, 0.24, 0.42, PURPLE);
            win_r(s, 0.8, 1.6, 0.32);
            win_l(s, 1.1, 0.75, 0.32);
            win_l(s, 1.5, 0.75, 0.32);
            shade(s, [0.9, 0.75], [1.8, 1.2], 0.54, 0.07, PURPLE, OCHRE);
            // A great standing lyre as the sign of the house.
            s.at(-0.5, [1.4, 1.55, 0.0], 1.35, |s| {
                s.bx([-0.2, -0.07, 0.0], [0.2, 0.07, 0.05], Ashlar(WHITE, 0.3));
                s.ell([0.0, 0.0, 0.16], [0.17, 0.05, 0.1], Wood(CEDAR, 0));
                for g in [-1.0, 1.0] {
                    s.cap([g * 0.12, 0.0, 0.2], [g * 0.2, 0.0, 0.42], 0.022, Wood(GOLD, 2));
                    s.cap([g * 0.2, 0.0, 0.42], [g * 0.14, 0.0, 0.6], 0.02, Wood(GOLD, 2));
                }
                s.cap([-0.2, 0.0, 0.6], [0.2, 0.0, 0.6], 0.018, Wood(CEDAR, 2));
                for i in 0..6 {
                    let x = -0.09 + i as f32 * 0.036;
                    s.cap([x, 0.0, 0.18], [x * 1.1, 0.0, 0.6], 0.004, Flat(WHITE));
                }
            });
            s.cyl(1.0, 1.7, 0.0, 0.13, 0.1, Wood(RED, 2));
            s.cyl(1.0, 1.7, 0.13, 0.14, 0.1, Clay(WHITE));
        }
        "banquet_hall" => {
            ground(s, 3.0, SAND);
            s.bx([0.08, 0.08, 0.0], [2.92, 2.92, 0.07], Ashlar(LIME, 0.2));
            block(s, [0.15, 0.15], [2.85, 1.1], 0.07, 0.86, Plaster(WHITE));
            band(s, [0.15, 0.15], [2.85, 1.1], 0.7, 0.06, TERRA);
            band(s, [0.15, 0.15], [2.85, 1.1], 0.64, 0.03, OCHRE);
            merlons(s, [0.15, 0.15], [2.85, 1.1], 0.93, WHITE, false);
            s.bx([1.3, 1.08, 0.07], [1.75, 1.12, 0.62], Wood(rgb(0x7A3A22), 0));
            for i in 0..6 {
                column(s, 0.3 + i as f32 * 0.48, 1.45, 0.07, 0.68, 0.045);
            }
            s.bx([0.15, 1.1, 0.67], [2.85, 1.55, 0.72], Wood(CEDAR, 0));
            // Couches round low tables, a mixing bowl and wine.
            for i in 0..3 {
                let x = 0.55 + i as f32 * 0.85;
                s.bx([x - 0.3, 1.85, 0.07], [x + 0.3, 2.05, 0.19], Wood(CEDAR, 0));
                s.bx([x - 0.28, 1.86, 0.19], [x + 0.28, 2.04, 0.22], Cloth([RED, PURPLE, BLUE][i], OCHRE, 0.1));
                s.bx([x - 0.17, 2.18, 0.07], [x + 0.17, 2.36, 0.15], Wood(rgb(0xA97A48), 0));
                for j in 0..3 {
                    s.ell(
                        [x - 0.1 + j as f32 * 0.1, 2.27, 0.165],
                        [0.035, 0.035, 0.025],
                        Clay([OCHRE, RED, rgb(0xEFE3B8)][j]),
                    );
                }
            }
            s.cone(1.45, 2.65, 0.07, 0.3, 0.08, 0.17, Metal(BRONZE));
            s.cyl(1.45, 2.65, 0.29, 0.3, 0.14, Clay(rgb(0x5A1A2A)));
            for i in 0..5 {
                amphora(s, 0.3 + i as f32 * 0.16, 2.75, 0.07, 1.0, TERRA);
            }
            palm(s, 2.65, 2.62, 1.2, 95);
        }
        "palms" => {
            ground(s, 1.0, rgb(0xB9A862));
            for i in 0..1 + stage % 3 {
                let (x, y) = [(0.4, 0.42), (0.68, 0.62), (0.3, 0.72)][i];
                palm(s, x, y, [1.25, 0.95, 0.75][i], 101 + stage * 5 + i);
            }
            bush(s, 0.7, 0.3, 0.55, LEAF, stage);
        }
        "pillar" => {
            ground(s, 1.0, SAND);
            s.bx([0.18, 0.18, 0.0], [0.82, 0.82, 0.05], Ashlar(LIME, 0.2));
            s.bx([0.28, 0.28, 0.05], [0.72, 0.72, 0.16], Ashlar(WHITE, 0.3));
            s.cone(0.5, 0.5, 0.16, 0.98, 0.09, 0.075, Plaster(WHITE));
            for (z, c) in [(0.88, RED), (0.93, BLUE)] {
                s.cyl(0.5, 0.5, z, z + 0.035, 0.082, Flat(c));
            }
            // The volute capital: two great curls round a triangle.
            for g in [-1.0f32, 1.0] {
                for j in 0..14 {
                    let f = |j: usize| {
                        let a = j as f32 * 0.42;
                        let d = 0.13 - a * 0.017;
                        [0.5 + g * (0.15 - d * a.cos()), 0.5, 1.09 + d * a.sin() * 0.95]
                    };
                    let (a, b) = (f(j), f(j + 1));
                    s.cap([a[0], 0.42, a[2]], [b[0], 0.42, b[2]], 0.026, Plaster(OCHRE));
                    s.cap([a[0], 0.58, a[2]], [b[0], 0.58, b[2]], 0.026, Plaster(OCHRE));
                    s.quad(
                        [a[0], 0.42, a[2]],
                        [b[0], 0.42, b[2]],
                        [b[0], 0.58, b[2]],
                        [a[0], 0.58, a[2]],
                        Plaster(LIME),
                    );
                }
            }
            s.bx([0.26, 0.4, 1.23], [0.74, 0.6, 1.3], Ashlar(WHITE, 0.4));
            flowers(s, 0.22, 0.8, RED, 105);
        }
        "sphinx" => {
            ground(s, 1.0, SAND);
            s.bx([0.08, 0.08, 0.0], [0.92, 0.92, 0.05], Ashlar(LIME, 0.2));
            s.bx([0.2, 0.14, 0.05], [0.8, 0.86, 0.27], Ashlar(WHITE, 0.24));
            s.bx([0.195, 0.855, 0.19], [0.805, 0.866, 0.23], Flat(BLUE));
            s.bx([0.795, 0.135, 0.19], [0.806, 0.866, 0.23], Flat(BLUE));
            s.at(PI / 2.0, [0.5, 0.48, 0.27], 1.25, |s| sphinx(s, Rock(rgb(0xE0CDA2)), BLUE));
        }
        "lotus_pool" => {
            ground(s, 2.0, rgb(0x8E9A52));
            s.bx([0.1, 0.1, 0.0], [1.9, 1.9, 0.08], Ashlar(WHITE, 0.2));
            s.bx([0.28, 0.28, 0.05], [1.72, 1.72, 0.085], Water);
            for i in 0..13 {
                let (x, y) = (0.42 + 1.15 * r(i, 71), 0.42 + 1.15 * r(i, 72));
                s.cyl(x, y, 0.085, 0.094, 0.07 + 0.04 * r(i, 73), Leaf(rgb(0x5F8A42)));
                if i % 2 == 0 {
                    let c = if i % 4 == 0 { rgb(0xF2C6D4) } else { rgb(0xBFD4F0) };
                    for j in 0..6 {
                        let a = j as f32 * PI / 3.0;
                        s.cap([x, y, 0.1], [x + 0.045 * a.cos(), y + 0.045 * a.sin(), 0.16], 0.016, Clay(c));
                    }
                    s.ell([x, y, 0.125], [0.018; 3], Clay(GOLD));
                }
            }
            for (i, (x, y)) in [(0.17, 0.17), (1.83, 0.17), (0.17, 1.83), (1.83, 1.83)].into_iter().enumerate() {
                s.cone(x, y, 0.08, 0.22, 0.05, 0.085, Clay(TERRA));
                bush(s, x, y, 0.55, LEAF, i);
                s.ell([x, y, 0.27], [0.06, 0.06, 0.06], Leaf(LEAF));
            }
        }
        "pavilion" => {
            ground(s, 2.0, rgb(0x8E9A52));
            for i in 0..3 {
                let k = i as f32 * 0.08;
                s.bx(
                    [0.3 + k, 0.3 + k, i as f32 * 0.05],
                    [1.7 - k, 1.7 - k, 0.05 + i as f32 * 0.05],
                    Ashlar(WHITE, 0.24),
                );
            }
            for (x, y) in [(0.55, 0.55), (1.45, 0.55), (0.55, 1.45), (1.45, 1.45)] {
                column(s, x, y, 0.15, 0.92, 0.055);
            }
            s.bx([0.44, 0.44, 0.92], [1.56, 1.56, 1.0], Ashlar(WHITE, 0.3));
            band(s, [0.44, 0.44], [1.56, 1.56], 0.94, 0.035, PURPLE);
            // A tented roof of striped cloth with a gilded bud.
            let top = [1.0, 1.0, 1.48];
            let c = [[0.4, 0.4, 1.0], [1.6, 0.4, 1.0], [1.6, 1.6, 1.0], [0.4, 1.6, 1.0]];
            for i in 0..4 {
                let (a, b) = (c[i], c[(i + 1) % 4]);
                for j in 0..6 {
                    let l = |t: f32| [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t);
                    s.push(
                        Prim::Tri(l(j as f32 / 6.0), l((j + 1) as f32 / 6.0), top),
                        Clay(if j % 2 == 0 { PURPLE } else { WHITE }),
                    );
                }
            }
            s.ell([1.0, 1.0, 1.52], [0.04, 0.04, 0.07], Metal(GOLD));
            s.cone(1.0, 1.0, 0.15, 0.38, 0.06, 0.12, Ashlar(WHITE, 0.4));
            s.cyl(1.0, 1.0, 0.37, 0.385, 0.1, Water);
            for (i, (x, y)) in [(0.2, 1.75), (1.8, 0.25), (1.75, 1.78), (0.22, 0.25)].into_iter().enumerate() {
                flowers(s, x, y, [RED, OCHRE, rgb(0xE7C6D8), rgb(0xB58AD0)][i], 110 + i);
            }
        }
        "stele" => {
            ground(s, 1.0, SAND);
            s.bx([0.12, 0.16, 0.0], [0.88, 0.84, 0.07], Ashlar(LIME, 0.2));
            s.bx([0.24, 0.32, 0.07], [0.76, 0.68, 0.18], Ashlar(WHITE, 0.24));
            s.bx([0.31, 0.4, 0.18], [0.69, 0.58, 1.02], Rock(rgb(0xE4D6B4)));
            s.at(0.0, [0.5, 0.49, 1.02], 1.0, |s| s.ell([0.0, 0.0, 0.0], [0.19, 0.09, 0.15], Rock(rgb(0xE4D6B4))));
            // A crescent over a disc, and lines of writing.
            s.ell([0.5, 0.585, 1.0], [0.075, 0.012, 0.075], Metal(GOLD));
            s.ell([0.5, 0.59, 1.03], [0.06, 0.013, 0.06], Rock(rgb(0xD8C8A2)));
            s.ell([0.5, 0.592, 1.02], [0.03, 0.012, 0.03], Metal(GOLD));
            for i in 0..24 {
                let (x, z) = (0.36 + (i % 6) as f32 * 0.052, 0.82 - (i / 6) as f32 * 0.12);
                s.cap([x, 0.584, z], [x + 0.03 * r(i, 2), 0.584, z + 0.05], 0.006, Flat(HOLE));
                s.cap([x, 0.584, z + 0.03], [x + 0.03, 0.584, z + 0.02 + 0.03 * r(i, 3)], 0.005, Flat(HOLE));
            }
            flowers(s, 0.2, 0.8, RED, 120);
            flowers(s, 0.8, 0.8, rgb(0xF0E0A0), 121);
        }
        // Two ship sheds with slips running into the water, as at Kition.
        "arsenal" => {
            pier(s, 3.0);
            s.bx([0.05, 0.05, 0.1], [2.95, 2.95, 0.125], Dirt(rgb(0xC4A878)));
            block(s, [0.1, 0.1], [2.9, 0.5], 0.12, 0.95, Ashlar(rgb(0xDCC59C), 0.14));
            merlons(s, [0.1, 0.1], [2.9, 0.5], 1.02, LIME, true);
            band(s, [0.1, 0.1], [2.9, 0.5], 0.8, 0.05, PURPLE);
            for x in [0.2, 1.1, 2.0] {
                for i in 0..3 {
                    let y = 0.75 + i as f32 * 0.55;
                    s.cyl(x, y, 0.12, 0.92, 0.055, Clay(LIME));
                    s.bx([x - 0.08, y - 0.08, 0.92], [x + 0.08, y + 0.08, 0.98], Clay(PURPLE));
                }
                s.cap([x, 0.5, 1.0], [x, 1.95, 1.0], 0.04, Wood(CEDAR, 1));
            }
            for (a, b) in [(0.12, 1.1), (1.1, 2.08)] {
                let m = (a + b) / 2.0;
                let roof = Reed(rgb(0xB99A5C), 0);
                s.quad([a, 0.5, 1.02], [m, 0.5, 1.36], [m, 1.5, 1.36], [a, 1.5, 1.02], roof);
                s.quad([m, 0.5, 1.36], [b, 0.5, 1.02], [b, 1.5, 1.02], [m, 1.5, 1.36], roof);
            }
            // One galley on its slip, the other shed waiting.
            s.at(PI / 2.0, [0.65 + 0.36, 1.9 - 0.36, 0.16], 0.72, |s| crate::people::galley(s, false, 0, false));
            for i in 0..6 {
                let y = 0.9 + i as f32 * 0.32;
                s.cap([1.35, y, 0.14], [1.85, y, 0.14], 0.03, Wood(rgb(0xA07C54), 2));
            }
            block(s, [2.25, 0.5], [2.9, 1.2], 0.12, 0.62, Clay(LIME));
            band(s, [2.25, 0.5], [2.9, 1.2], 0.5, 0.04, PURPLE);
            door_l(s, 2.55, 1.2, 0.12, 0.24, 0.36, DARKWOOD);
            for i in 0..5 {
                let y = 1.5 + (i % 3) as f32 * 0.16 + (i / 3) as f32 * 0.08;
                let z = 0.2 + (i / 3) as f32 * 0.13;
                log(s, [2.2, y, z], [2.85, y, z], 0.07);
            }
            spears(s, 2.3, 2.45, 6);
            shield(s, 2.75, 2.5, 0.2, 1.0, PURPLE);
        }
        "barracks" => {
            ground(s, 3.0, EARTH);
            block(s, [0.1, 0.1], [2.9, 0.8], 0.0, 0.62, Ashlar(rgb(0xDCC59C), 0.14));
            block(s, [0.1, 0.8], [0.75, 2.9], 0.0, 0.62, Ashlar(rgb(0xDCC59C), 0.14));
            block(s, [0.1, 0.1], [0.8, 0.8], 0.62, 1.2, Ashlar(rgb(0xDCC59C), 0.14));
            merlons(s, [0.1, 0.1], [0.8, 0.8], 1.27, LIME, true);
            band(s, [0.1, 0.1], [2.9, 0.8], 0.48, 0.05, RED);
            band(s, [0.1, 0.8], [0.75, 2.9], 0.48, 0.05, RED);
            for x in [1.1, 1.8, 2.45] {
                door_l(s, x, 0.8, 0.0, 0.22, 0.38, RED);
            }
            for y in [1.3, 2.1] {
                door_r(s, 0.75, y, 0.0, 0.22, 0.38, RED);
            }
            // The drill yard: racks, a dummy and targets.
            for i in 0..5 {
                shield(s, 1.4 + i as f32 * 0.24, 0.9, 0.12, 1.0, [RED, OCHRE, BLUE, RED, PURPLE][i]);
            }
            spears(s, 1.0, 2.6, 8);
            s.bx([0.95, 2.62, 0.24], [1.45, 2.66, 0.28], Wood(CEDAR, 0));
            for y in [1.35, 2.0] {
                s.cyl(2.5, y, 0.0, 0.42, 0.028, Wood(CEDAR, 2));
                s.at(-0.3, [2.5, y, 0.42], 1.0, |s| {
                    s.ell([-0.03, 0.0, 0.0], [0.04, 0.17, 0.17], Reed(STRAW, 2));
                    s.ell([-0.045, 0.0, 0.0], [0.035, 0.1, 0.1], Clay(RED));
                    s.ell([0.01, 0.0, 0.0], [0.035, 0.1, 0.1], Clay(RED));
                    s.ell([0.022, 0.0, 0.0], [0.035, 0.04, 0.04], Clay(WHITE));
                });
            }
            s.cap([1.7, 1.8, 0.0], [1.7, 1.8, 0.5], 0.03, Wood(CEDAR, 2));
            s.cap([1.55, 1.8, 0.36], [1.85, 1.8, 0.36], 0.022, Wood(CEDAR, 2));
            s.ell([1.7, 1.8, 0.3], [0.09, 0.07, 0.12], Reed(STRAW, 2));
            s.ell([1.7, 1.8, 0.55], [0.055; 3], Reed(STRAW, 2));
            fence(s, [1.0, 2.88], [2.9, 2.88]);
            fence(s, [2.88, 1.0], [2.88, 2.88]);
        }
        "tower" => {
            ground(s, 2.0, EARTH);
            s.bx([0.18, 0.18, 0.0], [1.82, 1.82, 0.16], Ashlar(rgb(0xCDB68C), 0.16));
            s.bx([0.3, 0.3, 0.1], [1.7, 1.7, 1.7], Ashlar(rgb(0xDCC59C), 0.17));
            band(s, [0.3, 0.3], [1.7, 1.7], 1.42, 0.05, RED);
            // The fighting platform stands out on beam ends.
            for i in 0..6 {
                let t = 0.4 + i as f32 * 0.24;
                s.cap([t, 1.68, 1.64], [t, 1.82, 1.64], 0.03, Wood(DARKWOOD, 2));
                s.cap([1.68, t, 1.64], [1.82, t, 1.64], 0.03, Wood(DARKWOOD, 2));
            }
            s.bx([0.2, 0.2, 1.68], [1.8, 1.8, 1.8], Ashlar(LIME, 0.17));
            s.bx([0.3, 0.3, 1.79], [1.7, 1.7, 1.81], MudRoof);
            merlons(s, [0.2, 0.2], [1.8, 1.8], 1.8, LIME, true);
            door_l(s, 0.88, 1.7, 0.16, 0.26, 0.42, DARKWOOD);
            for z in [0.85, 1.2] {
                s.bx([0.99, 1.68, z], [1.02, 1.705, z + 0.17], Flat(HOLE));
                s.bx([1.68, 0.99, z], [1.705, 1.02, z + 0.17], Flat(HOLE));
            }
            s.cap([1.0, 1.0, 1.8], [1.0, 1.0, 2.45], 0.018, Wood(CEDAR, 2));
            s.quad(
                [1.0, 1.0, 2.42],
                [1.42, 1.06, 2.38],
                [1.38, 1.05, 2.16],
                [1.0, 1.0, 2.18],
                Cloth(PURPLE, PURPLE, 1.0),
            );
        }
        "wall" => {
            s.bx([0.0, 0.0, 0.0], [1.0, 1.0, 0.72], Ashlar(rgb(0xDCC59C), 0.18));
            s.bx([0.0, 0.0, 0.72], [1.0, 1.0, 0.76], Ashlar(LIME, 0.25));
            for (a, b) in
                [([0.0, 0.9], [1.0, 1.0]), ([0.9, 0.0], [1.0, 1.0]), ([0.0, 0.0], [1.0, 0.1]), ([0.0, 0.0], [0.1, 1.0])]
            {
                s.bx([a[0], a[1], 0.76], [b[0], b[1], 0.82], Ashlar(LIME, 0.25));
            }
            merlons(s, [0.0, 0.0], [1.0, 1.0], 0.82, LIME, true);
        }
        "great_temple" | "great_temple_eshmun" => great_temple(s, id == "great_temple", stage),
        "palace" => palace(s, stage),
        "mole" => mole(s, stage),
        "royal_tomb" => royal_tomb(s, stage),
        // Boats fetch sweet water from a spring in the sea bed, through a funnel
        // of lead and a pipe of leather, as they did at Arwad.
        "water_boats" => {
            pier(s, 2.0);
            s.bx([0.15, 0.15, 0.1], [1.25, 1.25, 0.46], Ashlar(LIME, 0.17));
            s.bx([0.27, 0.27, 0.2], [1.13, 1.13, 0.465], Water);
            s.bx([0.11, 1.13, 0.46], [1.29, 1.29, 0.52], Ashlar(WHITE, 0.3));
            s.bx([1.13, 0.11, 0.46], [1.29, 1.29, 0.52], Ashlar(WHITE, 0.3));
            s.bx([0.11, 0.11, 0.46], [1.29, 0.27, 0.52], Ashlar(WHITE, 0.3));
            s.bx([0.11, 0.11, 0.46], [0.27, 1.29, 0.52], Ashlar(WHITE, 0.3));
            band(s, [0.15, 0.15], [1.25, 1.25], 0.32, 0.05, BLUE);
            // The funnel hangs from a frame, its pipe in coils beside it.
            for y in [0.5, 1.1] {
                s.cap([1.66, y - 0.12, 0.12], [1.66, y, 0.98], 0.024, Wood(CEDAR, 2));
                s.cap([1.66, y + 0.12, 0.12], [1.66, y, 0.98], 0.024, Wood(CEDAR, 2));
            }
            s.cap([1.66, 0.42, 0.98], [1.66, 1.18, 0.98], 0.026, Wood(CEDAR, 1));
            s.cap([1.66, 0.8, 0.98], [1.66, 0.8, 0.74], 0.008, Flat(STRAW));
            s.cone(1.66, 0.8, 0.42, 0.74, 0.2, 0.04, Metal(rgb(0x7C858E)));
            for i in 0..4 {
                let k = 0.15 - 0.012 * i as f32;
                for j in 0..14 {
                    let p = |j: usize| {
                        let a = j as f32 * PI / 7.0;
                        [1.45 + k * a.cos(), 1.6 + k * a.sin(), 0.15 + 0.045 * i as f32]
                    };
                    s.cap(p(j), p(j + 1), 0.026, Clay(rgb(0x8A5532)));
                }
            }
            for (i, (x, y)) in
                [(0.3, 1.55), (0.5, 1.62), (0.72, 1.52), (0.42, 1.8), (0.66, 1.78)].into_iter().enumerate()
            {
                amphora(s, x, y, 0.1, 0.9 + 0.1 * r(i, 3), if i % 2 == 0 { TERRA } else { rgb(0xA8552F) });
            }
            for (x, y) in [(1.92, 1.92), (0.1, 1.93), (1.93, 0.1)] {
                s.cyl(x, y, -0.1, 0.34, 0.035, Bark);
            }
        }
        // A landing with a shelter for those who wait, and a horn to call the boat.
        "ferry" => {
            pier(s, 2.0);
            for (x, y) in [(0.2, 0.2), (1.2, 0.2), (0.2, 0.95), (1.2, 0.95)] {
                s.cyl(x, y, 0.1, 0.74, 0.032, Wood(CEDAR, 2));
            }
            s.bx([0.16, 0.14, 0.1], [1.24, 0.22, 0.6], Wood(rgb(0xA98B66), 0));
            s.bx([0.3, 0.3, 0.12], [1.1, 0.44, 0.24], Wood(rgb(0x8E6A44), 0));
            shade(s, [0.1, 0.12], [1.3, 1.08], 0.84, 0.12, BLUE, WHITE);
            // The ramp down to the boat, two lamps and the great shell horn.
            s.quad([0.75, 1.9, 0.13], [1.35, 1.9, 0.13], [1.35, 2.12, 0.0], [0.75, 2.12, 0.0], Wood(rgb(0xB19468), 1));
            for x in [0.68, 1.42] {
                s.cyl(x, 1.88, -0.1, 0.62, 0.032, Wood(CEDAR, 2));
                s.ell([x, 1.88, 0.67], [0.05, 0.05, 0.06], Metal(BRONZE));
                s.ell([x, 1.88, 0.73], [0.025, 0.025, 0.04], Glow(rgb(0xF5B050)));
            }
            s.cyl(1.66, 0.4, 0.1, 0.62, 0.028, Wood(CEDAR, 2));
            s.cone(1.66, 0.4, 0.6, 0.78, 0.03, 0.09, Clay(rgb(0xEBC9A8)));
            crate_(s, 1.6, 1.1, 0.12, 0.2);
            sack(s, 1.72, 1.4, 0.12, rgb(0xC9B386));
            sack(s, 0.3, 1.35, 0.12, rgb(0xB99B6B));
            amphora(s, 0.3, 1.62, 0.1, 1.0, TERRA);
            s.quad([1.3, 1.6, 0.13], [1.7, 1.58, 0.13], [1.72, 1.8, 0.13], [1.32, 1.82, 0.13], Reed(STRAW, 1));
        }
        // Only the floor and its rim: people walk here, so nothing may stand up.
        "square" => {
            s.bx([0.04, 0.04, 0.0], [4.96, 4.96, 0.03], Ashlar(LIME, 0.25));
            s.bx([0.22, 0.22, 0.02], [4.78, 4.78, 0.034], Ashlar(rgb(0xC98F62), 0.2));
            s.bx([0.34, 0.34, 0.02], [4.66, 4.66, 0.038], Ashlar(WHITE, 0.25));
            for (d, w, c) in [(1.75, 0.09, BLUE), (1.5, 0.05, TERRA), (0.95, 0.07, PURPLE)] {
                s.cyl(2.5, 2.5, 0.03, 0.04 + 0.002 * (2.0 - d), d, Flat(c));
                s.cyl(2.5, 2.5, 0.03, 0.041 + 0.002 * (2.0 - d), d - w, Ashlar(WHITE, 0.25));
            }
            // A star of eight points, in dark pebbles.
            for i in 0..8 {
                let a = i as f32 * PI / 4.0;
                let at = |a: f32, d: f32| [2.5 + d * a.cos(), 2.5 + d * a.sin(), 0.0485];
                let c = if i % 2 == 0 { PURPLE } else { rgb(0xB0522E) };
                s.push(Prim::Tri(at(a - 0.22, 0.98), at(a + 0.22, 0.98), at(a, 1.46)), Flat(c));
            }
            for (x, y) in [(0.62, 0.62), (4.38, 0.62), (0.62, 4.38), (4.38, 4.38)] {
                s.cyl(x, y, 0.03, 0.044, 0.2, Flat(BLUE));
                s.cyl(x, y, 0.03, 0.046, 0.13, Flat(WHITE));
            }
        }
        "altar" => {
            s.bx([0.06, 0.06, 0.03], [0.94, 0.94, 0.1], Ashlar(LIME, 0.2));
            s.bx([0.16, 0.16, 0.1], [0.84, 0.84, 0.17], Ashlar(WHITE, 0.24));
            s.bx([0.27, 0.27, 0.17], [0.73, 0.73, 0.5], Ashlar(LIME, 0.17));
            band(s, [0.27, 0.27], [0.73, 0.73], 0.36, 0.05, PURPLE);
            s.bx([0.23, 0.23, 0.5], [0.77, 0.77, 0.56], Ashlar(WHITE, 0.3));
            for (x, y) in [(0.27, 0.27), (0.73, 0.27), (0.27, 0.73), (0.73, 0.73)] {
                s.cone(x, y, 0.56, 0.68, 0.045, 0.012, Ashlar(WHITE, 0.4));
            }
            fire(s, 0.5, 0.5, 0.56);
        }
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
        "great_house" => {
            ground(s, 3.0, rgb(0xC4A878));
            s.bx([0.15, 0.15, 0.0], [2.85, 2.85, 0.05], Ashlar(SAND, 0.24));
            for (a, b) in [([0.2, 0.2], [2.8, 0.32]), ([0.2, 0.2], [0.32, 2.8]), ([0.2, 1.5], [1.6, 1.62])] {
                s.bx([a[0], a[1], 0.05], [b[0], b[1], 0.2], Ashlar(LIME, 0.15));
            }
            for (x, y) in [(0.2, 2.8), (2.8, 2.8), (2.8, 0.2)] {
                s.cyl(x, y, 0.0, 0.32, 0.025, Wood(CEDAR, 2));
            }
            s.cap([0.2, 2.8, 0.24], [2.8, 2.8, 0.24], 0.007, Flat(STRAW));
            s.cap([2.8, 0.2, 0.24], [2.8, 2.8, 0.24], 0.007, Flat(STRAW));
            for i in 0..4 {
                s.bx(
                    [2.0 + (i % 2) as f32 * 0.32, 2.0, 0.05 + (i / 2) as f32 * 0.17],
                    [2.28 + (i % 2) as f32 * 0.32, 2.22, 0.21 + (i / 2) as f32 * 0.17],
                    Ashlar(LIME, 0.5),
                );
            }
            for i in 0..3 {
                log(s, [0.6, 2.1 + i as f32 * 0.17, 0.12], [1.5, 2.1 + i as f32 * 0.17, 0.12], 0.07);
            }
        }
        _ => panic!("no model for '{id}'"),
    }
}
/// A king's tomb: a shaft in the rock, and over it a tower like the ones that
/// still stand at Amrit, with lions round its foot. Stages: a marked rock, the
/// shaft with its coffin, half the tower, finished.
fn royal_tomb(s: &mut Scene, stage: usize) {
    let bare = rgb(0xA8977E);
    trodden(s, 2.0, 2.1, 2.2, mix(bare, rgb(0xD6C7A6), 0.6), 11);
    let back = [(-0.1, -0.1, 0.95), (0.95, -0.15, 0.75), (2.1, -0.12, 0.7), (3.15, -0.05, 0.75), (-0.15, 0.95, 0.75)];
    crags(s, &[&back[..], &[(-0.12, 2.1, 0.7), (-0.05, 3.2, 0.65)]].concat(), bare, bare);
    let shaft = |s: &mut Scene| {
        s.bx([0.75, 2.75, 0.0], [2.0, 3.6, 0.05], Ashlar(LIME, 0.2));
        s.bx([0.88, 2.87, 0.0], [1.87, 3.48, 0.055], Flat(HOLE));
        for i in 0..5 {
            let x = 0.95 + 0.17 * i as f32;
            s.bx([x, 2.95, 0.05], [x + 0.13, 3.4, 0.058], Ashlar(mul(LIME, 0.8 - 0.13 * i as f32), 0.4));
        }
    };
    if stage == 0 {
        for (a, b) in
            [((0.7, 0.7), (3.3, 0.7)), ((0.7, 0.7), (0.7, 3.3)), ((3.3, 0.7), (3.3, 3.3)), ((0.7, 3.3), (3.3, 3.3))]
        {
            s.cap([a.0, a.1, 0.18], [b.0, b.1, 0.18], 0.008, Flat(STRAW));
        }
        for (x, y) in [(0.7, 0.7), (3.3, 0.7), (0.7, 3.3), (3.3, 3.3)] {
            s.cyl(x, y, 0.0, 0.3, 0.03, Wood(CEDAR, 2));
        }
        s.bx([1.3, 1.3, 0.0], [2.5, 2.2, 0.02], Flat(HOLE));
        heap(s, 2.8, 2.3, 0.0, 1.7, ROCKY, 5);
        heap(s, 1.1, 2.6, 0.0, 1.2, ROCKY, 21);
        return;
    }
    shaft(s);
    if stage == 1 {
        // The stone coffin waits beside the shaft, its lid ajar.
        s.bx([2.4, 2.6, 0.05], [3.4, 3.1, 0.38], Rock(rgb(0xE4D6B4)));
        s.bx([2.5, 2.68, 0.3], [3.3, 3.02, 0.385], Flat(HOLE));
        band(s, [2.4, 2.6], [3.4, 3.1], 0.24, 0.06, rgb(0x9A4A2A));
        s.at(0.25, [2.85, 2.95, 0.39], 1.0, |s| s.bx([-0.55, -0.24, 0.0], [0.45, 0.24, 0.12], Rock(rgb(0xDCCBA4))));
        s.bx([0.95, 0.85, 0.0], [2.95, 2.35, 0.16], Ashlar(LIME, 0.2));
        site(s, 3.7, 0.7);
        return;
    }
    s.bx([0.8, 0.5, 0.0], [3.0, 2.5, 0.12], Ashlar(SAND, 0.24));
    s.bx([0.98, 0.65, 0.12], [2.82, 2.35, 0.24], Ashlar(LIME, 0.2));
    s.bx([1.15, 0.8, 0.24], [2.65, 2.2, 1.0], Ashlar(LIME, 0.2));
    let (x, y) = (1.9, 1.5);
    if stage == 2 {
        s.cyl(x, y, 1.0, 1.4, 0.56, Ashlar(LIME, 0.2));
        scaffold(s, [1.05, 0.7], [2.75, 2.35], 1.7);
        site(s, 3.75, 2.5);
        return;
    }
    s.bx([1.08, 0.73, 1.0], [2.72, 2.27, 1.1], Ashlar(WHITE, 0.3));
    merlons(s, [1.08, 0.73], [2.72, 2.27], 1.1, WHITE, true);
    band(s, [1.15, 0.8], [2.65, 2.2], 0.82, 0.07, PURPLE);
    s.cyl(x, y, 1.1, 2.0, 0.56, Ashlar(LIME, 0.2));
    s.cyl(x, y, 1.62, 1.7, 0.568, Flat(BLUE));
    s.cyl(x, y, 1.98, 2.08, 0.62, Ashlar(WHITE, 0.3));
    for i in 0..18 {
        let a = i as f32 * PI / 9.0;
        s.at(a, [x, y, 2.08], 1.0, |s| {
            s.bx([0.54, -0.06, 0.0], [0.61, 0.06, 0.06], Ashlar(WHITE, 0.3));
            s.bx([0.54, -0.03, 0.06], [0.61, 0.03, 0.12], Ashlar(WHITE, 0.3));
        });
    }
    s.cone(x, y, 2.08, 2.75, 0.5, 0.06, Ashlar(LIME, 0.14));
    s.ell([x, y, 2.79], [0.07, 0.07, 0.09], Metal(GOLD));
    // A false door, sealed, with the curse beside it.
    door_l(s, 1.9, 2.2, 0.24, 0.36, 0.5, rgb(0x9A4A2A));
    for i in 0..12 {
        let (u, z) = (2.25 + (i % 4) as f32 * 0.075, 0.64 - (i / 4) as f32 * 0.1);
        s.cap([u, 2.205, z], [u + 0.04 * r(i, 2), 2.205, z + 0.055], 0.008, Flat(HOLE));
    }
    // Lions look out from the corners of the base.
    for (x, y, a) in [(0.95, 2.5, PI * 0.5), (2.85, 2.5, PI * 0.5), (3.0, 0.75, 0.0)] {
        s.at(a, [x, y, 0.12], 0.9, |s| {
            let c = Rock(rgb(0xD8C49C));
            s.bx([-0.2, -0.13, -0.02], [0.24, 0.13, 0.1], Ashlar(WHITE, 0.3));
            s.ell([-0.04, 0.0, 0.2], [0.17, 0.09, 0.11], c);
            s.ell([0.12, 0.0, 0.32], [0.11, 0.11, 0.12], Rock(rgb(0xC09A5C)));
            s.ell([0.18, 0.0, 0.32], [0.075, 0.07, 0.075], c);
            for y in [-0.06, 0.06] {
                s.cap([0.1, y, 0.13], [0.26, y, 0.12], 0.03, c);
            }
        });
    }
    for (i, (x, y)) in [(0.35, 1.0), (3.6, 3.5), (3.5, 1.7)].into_iter().enumerate() {
        cedar(s, x, y, 0.75, i);
    }
    amphora(s, 2.3, 2.75, 0.05, 1.0, TERRA);
    amphora(s, 2.5, 2.8, 0.05, 0.85, rgb(0xA8552F));
}
fn sphinx_small(s: &mut Scene, x: f32, y: f32, z: f32) {
    s.at(PI / 4.0, [x, y, z], 0.55, |s| sphinx(s, Rock(rgb(0xE0CDA2)), BLUE));
}

/// Builders' timber and stone, for works that are not finished.
fn site(s: &mut Scene, n: f32, side: f32) {
    for i in 0..5 {
        let (x, y) = (n - 0.45 - (i % 2) as f32 * 0.34, side + (i / 2) as f32 * 0.3);
        s.bx([x - 0.14, y - 0.11, 0.1], [x + 0.14, y + 0.11, 0.27], Ashlar(LIME, 0.5));
    }
    s.cap([n - 0.7, side + 1.0, 0.1], [n - 0.5, side + 1.2, 1.35], 0.03, Wood(CEDAR, 2));
    s.cap([n - 0.25, side + 1.05, 0.1], [n - 0.5, side + 1.2, 1.35], 0.03, Wood(CEDAR, 2));
    s.cap([n - 0.5, side + 1.2, 1.33], [n - 0.45, side + 1.3, 0.4], 0.008, Flat(STRAW));
}
fn scaffold(s: &mut Scene, a: [f32; 2], b: [f32; 2], z: f32) {
    let y = b[1] + 0.12;
    let n = ((b[0] - a[0]) / 0.45) as usize;
    for i in 0..=n {
        let x = a[0] + (b[0] - a[0]) * i as f32 / n as f32;
        s.cyl(x, y, 0.1, z, 0.018, Wood(CEDAR, 2));
    }
    let mut h = 0.5;
    while h < z {
        s.bx([a[0], y - 0.1, h], [b[0], y + 0.03, h + 0.025], Wood(rgb(0xC29A64), 0));
        h += 0.42;
    }
}

/// Five by five. Stages: marked ground, terrace, walls, roof, finished.
fn great_temple(s: &mut Scene, melqart: bool, stage: usize) {
    ground(s, 5.0, SAND);
    let paint = if melqart { PURPLE } else { rgb(0x3F8A6B) };
    if stage == 0 {
        for (a, b) in
            [((0.4, 0.4), (4.6, 0.4)), ((0.4, 0.4), (0.4, 4.6)), ((4.6, 0.4), (4.6, 4.6)), ((0.4, 4.6), (4.6, 4.6))]
        {
            s.cap([a.0, a.1, 0.16], [b.0, b.1, 0.16], 0.008, Flat(STRAW));
        }
        for (x, y) in [(0.4, 0.4), (4.6, 0.4), (0.4, 4.6), (4.6, 4.6), (2.5, 0.4), (0.4, 2.5)] {
            s.cyl(x, y, 0.0, 0.3, 0.03, Wood(CEDAR, 2));
        }
        s.bx([0.5, 0.5, 0.0], [2.6, 1.6, 0.03], Dirt(rgb(0x9A7648)));
        heap(s, 3.2, 1.0, 0.0, 1.6, rgb(0xA88458), 5);
        site(s, 5.0, 2.6);
        return;
    }
    // Eshmun's stands on a high podium above his spring; Melqart's on a broad court.
    let z = if melqart { 0.3 } else { 0.62 };
    s.bx([0.12, 0.12, 0.0], [4.88, 4.88, 0.1], Ashlar(SAND, 0.24));
    s.bx([0.35, 0.3, 0.1], [4.0, 3.55, z], Ashlar(LIME, 0.2));
    for i in 0..5 {
        let d = 0.13 * (5 - i) as f32;
        s.bx([1.5, 3.5, 0.1], [2.85, 3.55 + d, 0.1 + (z - 0.1) * (i + 1) as f32 / 5.0], Ashlar(WHITE, 0.3));
    }
    if stage == 1 {
        s.bx([0.7, 0.6, z], [3.65, 2.5, z + 0.16], Ashlar(LIME, 0.17));
        site(s, 5.0, 2.7);
        site(s, 3.6, 0.9);
        return;
    }
    let hall = ([0.65, 0.55], [3.7, 2.45]);
    let high = z + if stage == 2 { 1.0 } else { 1.65 };
    s.bx([hall.0[0], hall.0[1], z], [hall.1[0], hall.1[1], high], Ashlar(LIME, 0.2));
    // Side towers before the porch.
    let tower = high - if stage == 2 { 0.25 } else { -0.35 };
    for x in [0.65, 3.05] {
        s.bx([x, 2.45, z], [x + 0.65, 3.1, tower], Ashlar(LIME, 0.2));
    }
    s.bx([1.85, 2.43, z], [2.5, 2.48, z + 0.95], Flat(HOLE));
    if stage == 2 {
        scaffold(s, [0.6, 0.6], [3.7, 3.1], high + 0.25);
        site(s, 5.0, 2.7);
        return;
    }
    s.bx([0.58, 0.48, high - 0.02], [3.77, 2.52, high + 0.1], Ashlar(WHITE, 0.3));
    s.bx([0.7, 0.6, high + 0.09], [3.65, 2.4, high + 0.11], if stage == 3 { Wood(rgb(0xC29A64), 1) } else { MudRoof });
    for x in [0.65, 3.05] {
        s.bx([x - 0.05, 2.4, tower - 0.02], [x + 0.7, 3.15, tower + 0.09], Ashlar(WHITE, 0.3));
    }
    if stage == 3 {
        for i in 0..9 {
            log(s, [0.9 + i as f32 * 0.32, 0.6, high + 0.16], [0.9 + i as f32 * 0.32, 2.45, high + 0.16], 0.055);
        }
        scaffold(s, [0.6, 0.6], [3.7, 3.1], tower);
        site(s, 5.0, 2.7);
        return;
    }
    // Finished: doors, paint, merlons and the court.
    merlons(s, [0.58, 0.48], [3.77, 2.52], high + 0.1, WHITE, true);
    for x in [0.65, 3.05] {
        merlons(s, [x - 0.05, 2.4], [x + 0.7, 3.15], tower + 0.09, WHITE, true);
        band(s, [x, 2.45], [x + 0.65, 3.1], tower - 0.3, 0.09, paint);
        band(s, [x, 2.45], [x + 0.65, 3.1], tower - 0.38, 0.035, OCHRE);
        for k in 0..2 {
            s.bx(
                [x + 0.29, 3.09, z + 0.6 + k as f32 * 0.55],
                [x + 0.36, 3.108, z + 0.85 + k as f32 * 0.55],
                Flat(HOLE),
            );
        }
    }
    band(s, hall.0, hall.1, high - 0.3, 0.09, paint);
    band(s, hall.0, hall.1, high - 0.38, 0.035, OCHRE);
    s.bx([1.85, 2.46, z], [2.165, 2.52, z + 0.93], Metal(rgb(0xC08A3A)));
    s.bx([2.185, 2.46, z], [2.5, 2.52, z + 0.93], Metal(rgb(0xC08A3A)));
    for x in [1.5, 2.85] {
        column(s, x, 2.95, z, z + 1.15, 0.085);
    }
    s.bx([1.3, 2.45, z + 1.14], [3.05, 3.1, z + 1.28], Ashlar(WHITE, 0.3));
    s.bx([1.3, 3.09, z + 1.17], [3.05, 3.112, z + 1.25], Flat(paint));
    // The winged sun over the door.
    s.ell([2.175, 3.12, z + 1.21], [0.09, 0.02, 0.09], Metal(GOLD));
    for g in [-1.0, 1.0] {
        s.quad(
            [2.175 + g * 0.08, 3.118, z + 1.27],
            [2.175 + g * 0.55, 3.118, z + 1.27],
            [2.175 + g * 0.45, 3.118, z + 1.2],
            [2.175 + g * 0.08, 3.118, z + 1.16],
            Flat(OCHRE),
        );
    }
    for i in 0..4 {
        win_r(s, 3.7, 0.75 + i as f32 * 0.4, z + 0.95);
    }
    if melqart {
        // Herodotus saw two pillars at Tyre, one of gold and one of emerald.
        for (x, c) in [(1.2, GOLD), (3.15, rgb(0x2F9A70))] {
            s.cyl(x, 3.35, z, z + 0.12, 0.17, Ashlar(WHITE, 0.4));
            s.cyl(x, 3.35, z + 0.12, z + 1.75, 0.11, Metal(c));
            s.cone(x, 3.35, z + 1.75, z + 1.92, 0.11, 0.2, Metal(GOLD));
        }
        s.bx([1.75, 4.25, 0.1], [2.6, 4.65, 0.42], Ashlar(WHITE, 0.2));
        for i in 0..4 {
            fire(s, 1.88 + i as f32 * 0.19, 4.45, 0.42);
        }
        for (i, (x, y)) in [(4.45, 0.6), (4.45, 1.7), (4.45, 2.8), (0.6, 4.4), (4.4, 4.4)].into_iter().enumerate() {
            palm(s, x, y, 1.35, 130 + i);
        }
        for x in [1.2, 3.15] {
            s.bx([x - 0.25, 4.1, 0.1], [x + 0.25, 4.5, 0.3], Ashlar(WHITE, 0.24));
            s.at(PI / 2.0, [x, 4.28, 0.3], 1.1, |s| sphinx(s, Rock(rgb(0xE0CDA2)), BLUE));
        }
    } else {
        // Terraces of running water down the slope.
        for i in 0..5 {
            let (y, h) = (0.5 + i as f32 * 0.62, 0.62 - i as f32 * 0.1);
            s.bx([4.15, y, 0.1], [4.72, y + 0.58, h], Ashlar(WHITE, 0.2));
            s.bx([4.2, y + 0.04, h - 0.03], [4.67, y + 0.6, h + 0.004], Water);
        }
        s.bx([3.2, 3.95, 0.1], [4.7, 4.7, 0.2], Ashlar(WHITE, 0.2));
        s.bx([3.28, 4.03, 0.16], [4.62, 4.62, 0.205], Water);
        s.cyl(2.175, 4.35, 0.1, 0.3, 0.2, Ashlar(WHITE, 0.3));
        s.cyl(2.175, 4.35, 0.3, 1.5, 0.03, Metal(BRONZE));
        for i in 0..34 {
            let f = |i: usize| {
                let a = i as f32 * 0.7;
                [2.175 + 0.085 * a.cos(), 4.35 + 0.085 * a.sin(), 0.36 + i as f32 * 0.032]
            };
            s.cap(f(i), f(i + 1), 0.028, Metal(rgb(0x4F9A6C)));
        }
        for (i, (x, y)) in [(0.6, 4.0), (1.2, 4.5), (0.55, 4.6)].into_iter().enumerate() {
            olive(s, x, y, 1.1, 140 + i);
        }
        cedar(s, 3.0, 4.75, 0.7, 3);
        for i in 0..5 {
            flowers(s, 1.6 + i as f32 * 0.26, 4.72, [WHITE, RED, rgb(0xB58AD0)][i % 3], 150 + i);
        }
    }
}

/// Four by four. Stages: marked ground, walls, roofs, finished.
fn palace(s: &mut Scene, stage: usize) {
    ground(s, 4.0, SAND);
    if stage == 0 {
        s.bx([0.4, 0.4, 0.0], [3.6, 0.7, 0.03], Dirt(rgb(0x9A7648)));
        s.bx([0.4, 0.4, 0.0], [0.7, 3.6, 0.03], Dirt(rgb(0x9A7648)));
        for (x, y) in [(0.35, 0.35), (3.65, 0.35), (0.35, 3.65), (3.65, 3.65)] {
            s.cyl(x, y, 0.0, 0.3, 0.03, Wood(CEDAR, 2));
        }
        s.cap([0.35, 3.65, 0.2], [3.65, 3.65, 0.2], 0.008, Flat(STRAW));
        s.cap([3.65, 0.35, 0.2], [3.65, 3.65, 0.2], 0.008, Flat(STRAW));
        site(s, 4.0, 1.7);
        return;
    }
    s.bx([0.1, 0.1, 0.0], [3.9, 3.9, 0.1], Ashlar(LIME, 0.22));
    let w = Ashlar(rgb(0xEADBB8), 0.17);
    if stage == 1 {
        s.bx([0.25, 0.25, 0.1], [3.75, 1.4, 0.7], w);
        s.bx([0.25, 1.4, 0.1], [1.3, 3.75, 0.55], w);
        s.bx([0.4, 0.4, 0.69], [3.6, 1.25, 0.705], Dirt(rgb(0x9A7648)));
        scaffold(s, [1.4, 0.4], [3.7, 1.4], 1.0);
        site(s, 4.0, 2.0);
        return;
    }
    let done = stage >= 3;
    let paint = if done { PURPLE } else { LIME };
    mansion(s, [0.25, 0.25], [3.75, 1.4], 0.1, 0.92, w, paint);
    mansion(s, [0.25, 1.4], [1.3, 3.75], 0.1, 0.92, w, paint);
    mansion(s, [0.25, 0.25], [1.5, 1.4], 0.92, 1.9, w, paint);
    mansion(s, [1.5, 0.25], [2.8, 1.1], 0.92, 1.5, w, paint);
    if !done {
        scaffold(s, [0.3, 0.3], [1.5, 1.4], 2.0);
        site(s, 4.0, 2.0);
        return;
    }
    merlons(s, [0.25, 0.25], [1.5, 1.4], 1.97, WHITE, true);
    merlons(s, [1.5, 0.25], [2.8, 1.1], 1.57, WHITE, false);
    // The gallery and its balusters: the window where the lady sits.
    for i in 0..6 {
        column(s, 1.5 + i as f32 * 0.42, 1.72, 0.1, 0.82, 0.05);
    }
    s.bx([1.3, 1.4, 0.81], [3.75, 1.85, 0.89], Wood(CEDAR, 0));
    s.bx([1.3, 1.84, 0.82], [3.75, 1.862, 0.88], Flat(PURPLE));
    s.bx([0.6, 1.39, 1.25], [1.1, 1.42, 1.62], Wood(CEDAR, 0));
    s.bx([0.66, 1.4, 1.3], [1.04, 1.43, 1.57], Flat(HOLE));
    s.ell([0.85, 1.42, 1.45], [0.05, 0.03, 0.06], Skin(rgb(0xC98A5E)));
    for i in 0..4 {
        s.cyl(0.7 + i as f32 * 0.1, 1.43, 1.3, 1.38, 0.014, Plaster(WHITE));
    }
    door_l(s, 2.35, 1.4, 0.1, 0.36, 0.56, PURPLE);
    door_r(s, 1.3, 2.4, 0.1, 0.32, 0.52, PURPLE);
    for x in [1.8, 2.3] {
        win_l(s, x, 1.1, 1.15);
    }
    for y in [0.5, 0.95] {
        win_r(s, 3.75, y, 0.45);
        win_r(s, 1.5, y, 1.65);
    }
    win_r(s, 1.3, 1.95, 0.45);
    win_r(s, 1.3, 3.2, 0.45);
    // Court: a pool, palms and two sphinxes at the gate.
    s.bx([2.1, 2.3, 0.1], [3.1, 2.95, 0.2], Ashlar(WHITE, 0.24));
    s.bx([2.18, 2.38, 0.16], [3.02, 2.87, 0.205], Water);
    for (i, (x, y)) in [(3.5, 2.2), (1.7, 3.5), (3.55, 1.95)].into_iter().take(2).enumerate() {
        palm(s, x, y, 1.35, 160 + i);
    }
    for x in [2.25, 3.05] {
        s.bx([x - 0.2, 3.35, 0.1], [x + 0.2, 3.75, 0.27], Ashlar(WHITE, 0.24));
        s.at(PI / 2.0, [x, 3.53, 0.27], 1.05, |s| sphinx(s, Rock(rgb(0xE0CDA2)), BLUE));
    }
    shade(s, [1.6, 0.35], [2.7, 1.0], 1.88, 0.03, PURPLE, WHITE);
    for i in 0..4 {
        flowers(s, 1.55, 2.2 + i as f32 * 0.25, [RED, OCHRE][i % 2], 170 + i);
    }
}

/// Three by three, half in the sea. Stages: stakes, rubble, courses, finished.
fn mole(s: &mut Scene, stage: usize) {
    if stage == 0 {
        for i in 0..7 {
            let t = 0.3 + i as f32 * 0.4;
            s.cyl(t, 2.7, -0.15, 0.3, 0.03, Bark);
            s.cyl(2.7, t, -0.15, 0.3, 0.03, Bark);
        }
        s.cap([0.3, 2.7, 0.24], [2.7, 2.7, 0.24], 0.01, Flat(STRAW));
        s.cap([2.7, 0.3, 0.24], [2.7, 2.7, 0.24], 0.01, Flat(STRAW));
        s.bx([0.1, 0.1, 0.0], [1.4, 1.4, 0.06], Dirt(rgb(0xC4A878)));
        return;
    }
    for i in 0..70 {
        let (x, y) = (0.2 + 2.6 * r(i, 1), 0.2 + 2.6 * r(i, 2));
        s.ell([x, y, 0.0], [0.16 + 0.08 * r(i, 3), 0.15, 0.1 + 0.08 * r(i, 4)], Rock(ROCKY));
    }
    if stage == 1 {
        s.bx([0.3, 0.3, 0.0], [1.3, 1.3, 0.16], Ashlar(STONE, 0.3));
        return;
    }
    s.bx([0.15, 0.15, 0.0], [2.85, 2.85, 0.24], Ashlar(STONE, 0.24));
    if stage == 2 {
        s.bx([0.15, 0.15, 0.24], [2.85, 1.2, 0.34], Ashlar(LIME, 0.3));
        s.cap([1.6, 1.8, 0.24], [1.8, 2.0, 1.4], 0.03, Wood(CEDAR, 2));
        s.cap([2.1, 1.75, 0.24], [1.8, 2.0, 1.4], 0.03, Wood(CEDAR, 2));
        s.cap([1.8, 2.0, 1.38], [1.85, 2.1, 0.6], 0.008, Flat(STRAW));
        s.bx([1.72, 2.0, 0.45], [1.98, 2.2, 0.6], Ashlar(LIME, 0.5));
        return;
    }
    // Finished: a paved quay with a breakwater wall, bollards and a beacon.
    s.bx([0.15, 0.15, 0.24], [2.85, 2.85, 0.32], Ashlar(LIME, 0.3));
    s.bx([0.15, 0.15, 0.32], [2.85, 0.45, 0.62], Ashlar(STONE, 0.2));
    s.bx([0.15, 0.15, 0.32], [0.45, 2.85, 0.62], Ashlar(STONE, 0.2));
    s.bx([0.3, 0.3, 0.32], [1.15, 1.15, 1.55], Ashlar(LIME, 0.2));
    band(s, [0.3, 0.3], [1.15, 1.15], 1.35, 0.06, PURPLE);
    s.bx([0.24, 0.24, 1.53], [1.21, 1.21, 1.62], Ashlar(WHITE, 0.3));
    merlons(s, [0.24, 0.24], [1.21, 1.21], 1.62, WHITE, true);
    door_l(s, 0.6, 1.15, 0.32, 0.24, 0.42, BLUE);
    s.cone(0.72, 0.72, 1.62, 1.9, 0.1, 0.2, Metal(BRONZE));
    fire(s, 0.7, 0.72, 1.9);
    fire(s, 0.77, 0.75, 1.92);
    for (x, y) in [(0.8, 2.7), (1.7, 2.7), (2.7, 2.7), (2.7, 1.7), (2.7, 0.8)] {
        s.cyl(x, y, 0.32, 0.5, 0.055, Ashlar(WHITE, 0.4));
        s.cyl(x, y, 0.47, 0.51, 0.075, Ashlar(WHITE, 0.4));
    }
    for i in 0..6 {
        amphora(s, 1.5 + (i % 3) as f32 * 0.18, 0.75 + (i / 3) as f32 * 0.18, 0.32, 1.05, TERRA);
    }
    crate_(s, 1.6, 1.4, 0.32, 0.28);
    crate_(s, 1.95, 1.45, 0.32, 0.24);
}

/// The last common tier, on a 2x2 plot, and the four great houses on 3x3.
pub fn mansion_of(s: &mut Scene, tier: usize, v: usize) {
    s.seed = (60 + tier * 2 + v) as f32;
    let w = Plaster(WHITE);
    let base = Ashlar(LIME, 0.14);
    let n = if tier == 8 { 2.0 } else { 3.0 };
    ground(s, n, SAND);
    s.bx([0.06, 0.06, 0.0], [n - 0.06, n - 0.06, 0.04], Ashlar(SAND, 0.2));
    let foot = |s: &mut Scene, a: [f32; 2], b: [f32; 2]| {
        s.bx([a[0] - 0.01, b[1] - 0.01, 0.0], [b[0] + 0.012, b[1] + 0.012, 0.2], base);
        s.bx([b[0] - 0.01, a[1] - 0.01, 0.0], [b[0] + 0.012, b[1] + 0.012, 0.2], base);
    };
    if tier == 8 {
        // A merchant's tower house over his shop.
        let (a, b) = ([0.1, 0.1], [1.9, 1.3]);
        mansion(s, a, b, 0.0, 0.68, w, TERRA);
        foot(s, a, b);
        let (c, d) = if v == 0 { ([0.1, 0.1], [1.15, 1.1]) } else { ([0.85, 0.1], [1.9, 1.1]) };
        mansion(s, c, d, 0.68, 1.3, w, BLUE);
        mansion(s, [c[0] + 0.05, 0.12], [c[0] + 0.8, 0.85], 1.3, 1.85, w, PURPLE);
        merlons(s, [c[0] + 0.05, 0.12], [c[0] + 0.8, 0.85], 1.92, WHITE, true);
        win_l(s, c[0] + 0.2, d[1], 0.9);
        win_l(s, c[0] + 0.7, d[1], 0.9);
        win_l(s, c[0] + 0.35, 0.85, 1.5);
        win_r(s, d[0], 0.4, 0.92);
        win_r(s, b[0], 0.5, 0.34);
        door_l(s, 0.25, 1.3, 0.0, 0.24, 0.44, PURPLE);
        for i in 0..4 {
            column(s, 0.7 + i as f32 * 0.36, 1.6, 0.0, 0.56, 0.036);
        }
        s.bx([0.62, 1.3, 0.55], [1.86, 1.68, 0.61], Wood(CEDAR, 0));
        for i in 0..5 {
            amphora(s, 0.85 + i as f32 * 0.17, 1.42, 0.03, 0.95, if i % 2 == 0 { TERRA } else { OCHRE });
        }
        let x = if v == 0 { 1.25 } else { 0.18 };
        shade(s, [x, 0.2], [x + 0.55, 1.0], 1.08, 0.03, RED, WHITE);
        palm(s, 0.25, 1.75, 1.1, 180 + v);
        flowers(s, 1.75, 1.8, RED, 181 + v);
        return;
    }
    let rank = tier - 9;
    let paint = [BLUE, TERRA, PURPLE, PURPLE][rank];
    let flip = v == 1;
    // A court of rooms, open towards the viewer, that gains floors with rank.
    let (h1, h2, h3) = (0.68, 1.28 + 0.05 * rank as f32, 1.9 + 0.08 * rank as f32);
    mansion(s, [0.1, 0.1], [2.9, 1.05], 0.0, h1, w, paint);
    mansion(s, [0.1, 1.05], [1.0, 2.9], 0.0, h1, w, paint);
    foot(s, [1.0, 0.1], [2.9, 1.05]);
    foot(s, [0.1, 1.05], [1.0, 2.9]);
    if rank == 0 {
        s.bx([2.8, 1.05, 0.0], [2.9, 2.9, 0.42], w);
        s.bx([1.6, 2.8, 0.0], [2.9, 2.9, 0.42], w);
        let x = if flip { 1.9 } else { 0.1 };
        mansion(s, [x, 0.1], [x + 1.0, 1.05], h1, h2, w, paint);
        win_l(s, x + 0.4, 1.05, h1 + 0.25);
    } else {
        let (x0, x1) = if flip { (1.2, 2.9) } else { (0.1, 1.8) };
        mansion(s, [x0, 0.1], [x1, 1.05], h1, h2, w, paint);
        for i in 0..3 {
            win_l(s, x0 + 0.25 + i as f32 * 0.5, 1.05, h1 + 0.24);
        }
        win_r(s, x1, 0.45, h1 + 0.24);
        for i in 0..4 {
            column(s, 1.3 + i as f32 * 0.48, 1.32, 0.04, 0.6, 0.042);
        }
        s.bx([1.0, 1.05, 0.59], [2.9, 1.42, 0.65], Wood(CEDAR, 0));
        if rank >= 2 {
            let x = if flip { 1.95 } else { 0.1 };
            mansion(s, [x, 0.1], [x + 0.95, 1.0], h2, h3, w, OCHRE);
            merlons(s, [x, 0.1], [x + 0.95, 1.0], h3 + 0.075, WHITE, true);
            win_l(s, x + 0.4, 1.0, h2 + 0.22);
            mansion(s, [0.1, 1.05], [1.0, 2.1], h1, h2 - 0.05, w, paint);
            win_r(s, 1.0, 1.5, h1 + 0.24);
        }
        if rank == 3 {
            merlons(s, [0.1, 1.05], [1.0, 2.1], h2 + 0.03, WHITE, false);
            merlons(s, [x0, 0.1], [x1, 1.05], h2 + 0.075, WHITE, false);
            for i in 0..3 {
                column(s, 1.22, 1.75 + i as f32 * 0.45, 0.04, 0.6, 0.042);
            }
            s.bx([1.0, 1.42, 0.59], [1.32, 2.9, 0.65], Wood(CEDAR, 1));
        }
    }
    door_l(s, 1.8, 1.05, 0.04, 0.28, 0.46, paint);
    door_r(s, 1.0, 1.95, 0.04, 0.26, 0.46, paint);
    win_l(s, 0.45, 2.9, 0.32);
    win_r(s, 2.9, 0.45, 0.34);
    win_r(s, 1.0, 2.5, 0.32);
    if rank >= 1 {
        let (a, b) = ([1.55, 1.75], [2.35, 2.3]);
        s.bx([a[0], a[1], 0.03], [b[0], b[1], 0.13], Ashlar(WHITE, 0.24));
        s.bx([a[0] + 0.07, a[1] + 0.07, 0.1], [b[0] - 0.07, b[1] - 0.07, 0.135], Water);
    }
    let sail = if flip { [0.2, 2.2] } else { [2.0, 0.2] };
    if !flip {
        shade(s, sail, [2.8, 0.95], h1 + 0.42, 0.03, paint, WHITE);
    } else if rank < 2 {
        shade(s, [0.2, 1.2], [0.95, 2.0], h1 + 0.42, 0.03, paint, WHITE);
    }
    palm(s, 2.62, 1.75, 1.2 + 0.08 * rank as f32, 190 + v);
    if rank >= 2 {
        palm(s, 1.45, 2.65, 1.15, 195 + v);
        for x in [1.95, 2.65] {
            s.bx([x - 0.15, 2.5, 0.04], [x + 0.15, 2.82, 0.17], Ashlar(WHITE, 0.24));
            s.at(PI / 2.0, [x, 2.64, 0.17], 0.8, |s| sphinx(s, Rock(rgb(0xE0CDA2)), BLUE));
        }
    } else {
        olive(s, 1.5, 2.5, 0.95, 20 + v);
        amphora(s, 1.9, 2.7, 0.04, 0.95, TERRA);
        amphora(s, 2.05, 2.72, 0.04, 0.85, OCHRE);
    }
    for i in 0..3 + rank {
        flowers(
            s,
            1.25 + 0.27 * i as f32,
            2.42 + 0.35 * r(i, 6) * (rank < 2) as i32 as f32,
            [RED, OCHRE, rgb(0xE7C6D8)][i % 3],
            200 + i,
        );
    }
}

/// Bare veins of ore in the rock: what a mine must stand on.
pub fn ore(s: &mut Scene, kind: &str, i: usize) {
    s.seed = i as f32;
    let (c, base) = vein(kind);
    crag(s, i, base, c);
    for j in 0..7 {
        let (x, y) = (0.2 + 0.11 * j as f32, 0.84 + 0.1 * r(j + i, 3));
        s.ell([x, y, 0.03], [0.05, 0.045, 0.045], if kind == "silverore" { Metal(c) } else { Rock(c) });
    }
}
