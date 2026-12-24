//! Buildings, trees and rocks, put together from simple shapes.
use crate::trace::{Mat::*, *};
use std::f32::consts::PI;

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
/// A cloth shade on posts, sloping towards +y.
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
pub fn palm(s: &mut Scene, x: f32, y: f32, h: f32, k: usize) {
    let lean = (r(k, 3) - 0.5) * 0.22;
    let top = [x + lean, y + lean * 0.6, h];
    let mut last = [x, y, 0.0];
    for i in 1..=8 {
        let t = i as f32 / 8.0;
        let p = [x + lean * t * t, y + lean * 0.6 * t * t, h * t];
        s.cap(last, p, 0.042 - 0.014 * t, Bark);
        last = p;
    }
    for i in 0..5 {
        let a = i as f32 * 1.26;
        s.ell(
            [top[0] + 0.045 * a.cos(), top[1] + 0.045 * a.sin(), h - 0.045],
            [0.022, 0.022, 0.03],
            Clay(rgb(0xB4672A)),
        );
    }
    for ring in 0..2 {
        let n = 9 - ring * 2;
        for i in 0..n {
            let a = i as f32 / n as f32 * 2.0 * PI + r(k, i) * 0.4 + ring as f32 * 0.4;
            let (len, rise) = (0.40 + r(k, i + 9) * 0.1, 0.10 + ring as f32 * 0.16);
            let side = [-a.sin(), a.cos()];
            let mut prev: Option<(V, f32)> = None;
            for j in 0..=6 {
                let t = j as f32 / 6.0;
                let p = [
                    top[0] + a.cos() * len * t,
                    top[1] + a.sin() * len * t,
                    h + rise * (t * 2.6).sin() - 0.34 * t * t * t,
                ];
                let w = 0.052 * (t * PI * 0.93 + 0.2).sin().max(0.05);
                if let Some((q, v)) = prev {
                    for sgn in [-1.0, 1.0] {
                        let e = |p: V, w: f32| [p[0] + side[0] * w * sgn, p[1] + side[1] * w * sgn, p[2] - w * 0.75];
                        let c = if (i + ring) % 2 == 0 { rgb(0x6F9A3C) } else { rgb(0x557F33) };
                        s.quad(q, p, e(p, w), e(q, v), Leaf(c));
                    }
                }
                prev = Some((p, w));
            }
        }
    }
}
pub(crate) fn bush(s: &mut Scene, x: f32, y: f32, k: f32, c: V, i: usize) {
    for j in 0..6 {
        let a = r(i, j) * 2.0 * PI;
        let d = r(i, j + 8) * 0.09 * k;
        s.ell(
            [x + a.cos() * d, y + a.sin() * d, (0.05 + r(i, j + 3) * 0.07) * k],
            [(0.05 + r(i, j + 5) * 0.03) * k; 3],
            Leaf(c),
        );
    }
}
pub(crate) fn flowers(s: &mut Scene, x: f32, y: f32, c: V, i: usize) {
    bush(s, x, y, 0.8, LEAF, i);
    for j in 0..9 {
        let a = r(i, j + 20) * 2.0 * PI;
        let d = r(i, j + 30) * 0.1;
        s.ell([x + a.cos() * d, y + a.sin() * d, 0.09 + r(i, j + 40) * 0.05], [0.016; 3], Flat(c));
    }
}
pub fn olive(s: &mut Scene, x: f32, y: f32, k: f32, i: usize) {
    s.cap([x, y, 0.0], [x + 0.03 * k, y, 0.2 * k], 0.045 * k, Bark);
    s.cap([x + 0.03 * k, y, 0.18 * k], [x + 0.11 * k, y + 0.05 * k, 0.33 * k], 0.026 * k, Bark);
    s.cap([x + 0.02 * k, y, 0.18 * k], [x - 0.08 * k, y - 0.03 * k, 0.33 * k], 0.026 * k, Bark);
    for j in 0..16 {
        let a = j as f32 * 2.4 + i as f32;
        let d = (0.05 + 0.2 * r(i, j)) * k;
        let z = (0.36 + 0.2 * r(i, j + 20)) * k;
        let c = if j % 3 == 0 { rgb(0x8E9C66) } else { rgb(0x71834C) };
        s.ell([x + a.cos() * d, y + a.sin() * d, z], [(0.085 + 0.04 * r(i, j + 40)) * k, 0.1 * k, 0.07 * k], Leaf(c));
    }
}
/// A flat plate of branches, thin at the rim, with tufts that stand up from it.
fn shelf(s: &mut Scene, at: V, wide: f32, k: f32, salt: usize) {
    let leaf = |n: usize| Leaf([DARKLEAF, rgb(0x4A6B3A), rgb(0x5C7C45)][n % 3]);
    s.ell(at, [wide * 0.78, wide * 0.7, 0.026 * k], leaf(0));
    for j in 0..11 {
        let a = j as f32 / 11.0 * 2.0 * PI + r(salt, j) * 0.5;
        let d = wide * (0.62 + 0.36 * r(salt, j + 20));
        let w = wide * (0.2 + 0.14 * r(salt, j + 40));
        s.ell([at[0] + a.cos() * d, at[1] + a.sin() * d, at[2] - 0.012 * k], [w, w, 0.028 * k], leaf(j));
    }
    for j in 0..6 {
        let (a, d) = (r(salt, j + 60) * 2.0 * PI, wide * 0.6 * r(salt, j + 70));
        let w = wide * 0.24;
        s.ell([at[0] + a.cos() * d, at[1] + a.sin() * d, at[2] + 0.025 * k], [w, w, 0.03 * k], leaf(j + 1));
    }
}
/// Cedar of Lebanon, full grown: a short thick trunk that forks, and broad flat
/// shelves one above another up to a level crown.
pub fn cedar(s: &mut Scene, x: f32, y: f32, k: f32, i: usize) {
    s.cone(x, y, 0.0, 0.42 * k, 0.085 * k, 0.055 * k, Bark);
    let turn = r(i, 90) * 2.0 * PI;
    // Height, distance from the trunk and width of each shelf.
    let shelves: &[(f32, f32, f32)] = match i % 3 {
        0 => &[(0.40, 0.17, 0.21), (0.52, 0.17, 0.25), (0.63, 0.12, 0.30), (0.76, 0.08, 0.30), (0.88, 0.03, 0.24)],
        1 => &[
            (0.36, 0.15, 0.19),
            (0.47, 0.18, 0.23),
            (0.57, 0.14, 0.27),
            (0.68, 0.11, 0.28),
            (0.80, 0.07, 0.26),
            (0.93, 0.02, 0.20),
        ],
        _ => &[(0.44, 0.2, 0.22), (0.58, 0.14, 0.31), (0.70, 0.13, 0.27), (0.80, 0.04, 0.33)],
    };
    for (n, (z, off, wide)) in shelves.iter().enumerate() {
        let a = turn + n as f32 * 2.3;
        let at = [x + a.cos() * off * k, y + a.sin() * off * k, z * k];
        s.cap([x, y, (z - 0.16).max(0.2) * k], [at[0], at[1], at[2] - 0.02 * k], 0.026 * k, Bark);
        shelf(s, at, wide * k, k, i * 17 + n * 5);
    }
}
/// A cypress: a dark flame.
pub fn cypress(s: &mut Scene, x: f32, y: f32, k: f32, i: usize) {
    s.cyl(x, y, 0.0, 0.16 * k, 0.026 * k, Bark);
    for l in 0..13 {
        let t = l as f32 / 12.0;
        // Widest a third of the way up.
        let wide = 0.115 * k * (t * 2.6 + 0.35).min(1.0) * (1.0 - t).powf(0.55).max(0.12);
        for j in 0..4 {
            let a = j as f32 * PI / 2.0 + l as f32 * 0.8 + i as f32;
            let c = if (l + j) % 3 == 0 { rgb(0x47633A) } else { DARKLEAF };
            let at = [x + a.cos() * wide * 0.4, y + a.sin() * wide * 0.4, (0.12 + 0.98 * t) * k];
            s.ell(at, [wide * 0.75, wide * 0.75, 0.085 * k], Leaf(c));
        }
    }
}
/// Limestone of several tones: grey, sandy, brown, pale, ochre.
const STONES: [V; 5] = [rgb(0xA8977E), rgb(0xB6A488), rgb(0x96866F), rgb(0xA39B8C), rgb(0xB59A74)];

/// One boulder with flat faces, which narrows upwards.
struct Stone {
    at: (f32, f32),
    wide: f32,
    tall: f32,
    /// How much of its width is left at the top: 0.1 is a peak and 0.8 a block.
    top: f32,
    salt: usize,
}
fn stone(s: &mut Scene, q: Stone, shade: V) {
    const N: usize = 7;
    let (x, y) = q.at;
    let ring = |z: f32, wide: f32, salt: usize| -> [V; N] {
        std::array::from_fn(|n| {
            let a = n as f32 / N as f32 * 2.0 * PI + r(q.salt, 41) * 2.0 + 0.25 * r(q.salt, salt);
            let d = q.wide * wide * (0.78 + 0.22 * r(q.salt * 5, n) + 0.2 * r(q.salt * 5, n + salt));
            [x + a.cos() * d, y + a.sin() * d, z * (0.86 + 0.28 * r(q.salt * 3, n + salt + 9))]
        })
    };
    let (low, mid, top) =
        (ring(0.0, 1.0, 50), ring(q.tall * 0.6, 0.5 + 0.45 * q.top.max(0.3), 70), ring(q.tall, q.top, 90));
    for n in 0..N {
        let m = (n + 1) % N;
        s.quad(low[n], low[m], mid[m], mid[n], Rock(shade));
        s.quad(mid[n], mid[m], top[m], top[n], Rock(shade));
        s.push(Prim::Tri(top[n], top[m], [x, y, q.tall * 1.17]), Rock(shade));
    }
}
/// Beds of stone one on another, each a little smaller and of another tone.
fn beds(s: &mut Scene, at: (f32, f32), wide: f32, tall: f32, n: usize, salt: usize, shade: V) {
    const N: usize = 9;
    let edge: [f32; N] = std::array::from_fn(|k| 0.78 + 0.34 * r(salt, k + 7));
    for b in 0..n {
        let k = wide * (1.0 - 0.62 * b as f32 / n as f32);
        let (dx, dy) = (0.09 * wide * (r(salt + b, 1) - 0.8), 0.09 * wide * (r(salt + b, 2) - 0.8));
        let (z0, z1) = (tall * b as f32 / n as f32, tall * (b + 1) as f32 / n as f32);
        let ring = |z: f32, k: f32| -> [V; N] {
            std::array::from_fn(|i| {
                let a = i as f32 / N as f32 * 2.0 * PI;
                let d = k * edge[i] * (0.94 + 0.12 * r(salt + b, i));
                [at.0 + dx * b as f32 + a.cos() * d, at.1 + dy * b as f32 + a.sin() * d, z]
            })
        };
        let (low, top) = (ring(z0, k), ring(z1, k * 0.95));
        let c = if b % 2 == 0 { shade } else { mul(shade, 0.87) };
        for i in 0..N {
            let j = (i + 1) % N;
            s.quad(low[i], low[j], top[j], top[i], Rock(c));
            s.push(Prim::Tri(top[i], top[j], [at.0 + dx * b as f32, at.1 + dy * b as f32, z1 + 0.015]), Rock(shade));
        }
    }
}
fn scree(s: &mut Scene, n: usize, side: f32, salt: usize, shade: V) {
    for j in 0..n {
        let k = 0.03 + 0.06 * r(salt + j, 63).powi(2);
        let at = (side * (0.08 + 0.84 * r(salt + j, 61)), side * (0.08 + 0.84 * r(salt + j, 62)));
        stone(s, Stone { at, wide: k, tall: k * 1.1, top: 0.6, salt: salt + j }, shade);
    }
}
/// Grass and a bush that found some earth between the stones.
fn growth(s: &mut Scene, x: f32, y: f32, z: f32, bush: bool, salt: usize) {
    for j in 0..6 {
        let (a, b) = (x + 0.16 * (r(salt, j) - 0.5), y + 0.16 * (r(salt, j + 9) - 0.5));
        s.cone(a, b, z, z + 0.09 + 0.07 * r(salt, j + 20), 0.013, 0.002, Mat::Flat(rgb(0x8A9850)));
    }
    for j in 0..if bush { 5 } else { 0 } {
        let (a, b) = (x + 0.15 * (r(salt, j + 30) - 0.5), y + 0.15 * (r(salt, j + 40) - 0.5));
        s.ell(
            [a, b, z + 0.06 + 0.05 * r(salt, j)],
            [0.07, 0.07, 0.055],
            Leaf(if j % 2 == 0 { rgb(0x6F8646) } else { DARKLEAF }),
        );
    }
}
pub const ROCKS: [(&str, usize); 4] = [("low", 9), ("mid", 9), ("peak", 5), ("great", 6)];

/// Open rock. `low` lies at the edge of a crag, `mid` within it, `peak` in the
/// heart of a large one, and `great` covers two tiles by two.
pub fn rock(s: &mut Scene, kind: &str, i: usize) {
    s.seed = i as f32;
    let c = STONES[i % STONES.len()];
    let salt = i * 13 + kind.len() * 101;
    let v = |k: usize| r(salt, k);
    let put = |s: &mut Scene, x: f32, y: f32, wide: f32, tall: f32, top: f32, k: usize| {
        stone(s, Stone { at: (x, y), wide, tall, top, salt: salt + k }, mix(c, STONES[(i + k) % 5], 0.35));
    };
    match (kind, i % 3) {
        ("low", 0) => {
            // Boulders in the grass.
            put(s, 0.36 + 0.2 * v(1), 0.4, 0.25, 0.3 + 0.12 * v(2), 0.5, 1);
            put(s, 0.72, 0.62 + 0.14 * v(3), 0.16, 0.18, 0.55, 2);
            put(s, 0.28, 0.76, 0.11, 0.12, 0.6, 3);
            scree(s, 5, 1.0, salt, c);
            growth(s, 0.55, 0.78, 0.0, i == 3, salt);
        }
        ("low", 1) => {
            beds(s, (0.5, 0.46), 0.4, 0.2 + 0.12 * v(1), 2 + i / 4, salt, c);
            put(s, 0.72, 0.76, 0.12, 0.14, 0.5, 4);
            scree(s, 6, 1.0, salt, c);
            growth(s, 0.3, 0.84, 0.0, i == 7, salt);
        }
        ("low", _) => {
            // Scree, and one block that rolled down.
            scree(s, 16, 1.0, salt, c);
            put(s, 0.3 + 0.4 * v(1), 0.3 + 0.4 * v(2), 0.2, 0.26, 0.7, 1);
            growth(s, 0.76, 0.36, 0.0, i == 5, salt);
            growth(s, 0.24, 0.7, 0.0, false, salt + 1);
        }
        ("mid", 0) => crag(s, i, c, mix(c, STONES[(i + 1) % 5], 0.5)),
        ("mid", 1) => {
            beds(s, (0.46, 0.44), 0.52, 0.42 + 0.22 * v(1), 3 + i / 4, salt, c);
            put(s, 0.78, 0.78, 0.2, 0.26, 0.45, 2);
            put(s, 0.2, 0.84, 0.15, 0.2, 0.5, 3);
        }
        ("mid", _) => {
            // A split rock.
            put(s, 0.32, 0.42, 0.36, 0.42 + 0.16 * v(1), 0.6, 1);
            put(s, 0.74, 0.52, 0.32, 0.32 + 0.16 * v(2), 0.65, 2);
            put(s, 0.5, 0.84, 0.17, 0.2, 0.5, 3);
            growth(s, 0.52, 0.62, 0.1, i.is_multiple_of(2), salt);
        }
        ("peak", _) => {
            put(s, 0.46, 0.44, 0.52, 0.8 + 0.3 * v(1), 0.3 + 0.12 * v(2), 1);
            put(s, 0.78, 0.34, 0.27, 0.5, 0.4, 2);
            put(s, 0.28, 0.78, 0.28, 0.4 + 0.15 * v(3), 0.42, 3);
            put(s, 0.74, 0.78, 0.2, 0.3, 0.4, 4);
        }
        (_, 0) => {
            // A cliff in beds, with a bush on its ledge.
            beds(s, (0.94, 0.9), 0.98, 1.0 + 0.3 * v(1), 6, salt, c);
            put(s, 1.62, 1.6, 0.3, 0.36, 0.5, 2);
            put(s, 0.4, 1.68, 0.24, 0.3, 0.5, 3);
            growth(s, 1.36, 1.34, 0.36, true, salt);
            scree(s, 8, 2.0, salt, c);
        }
        (_, 1) => {
            // A single great peak and its shoulders.
            put(s, 0.88, 0.86, 0.88, 1.35 + 0.25 * v(1), 0.24, 1);
            put(s, 1.5, 0.7, 0.46, 0.8, 0.34, 2);
            put(s, 0.62, 1.5, 0.46, 0.65 + 0.2 * v(2), 0.36, 3);
            put(s, 1.4, 1.42, 0.38, 0.5, 0.4, 4);
            growth(s, 1.72, 1.7, 0.0, false, salt);
        }
        _ => {
            // Towers side by side with a gully between.
            put(s, 0.62, 0.62, 0.56, 1.05, 0.5, 1);
            put(s, 1.42, 0.62, 0.5, 0.75 + 0.25 * v(1), 0.55, 2);
            put(s, 0.57, 1.42, 0.5, 0.65 + 0.25 * v(2), 0.55, 3);
            put(s, 1.42, 1.44, 0.36, 0.45, 0.6, 4);
            growth(s, 1.0, 1.1, 0.08, true, salt);
            scree(s, 9, 2.0, salt, c);
        }
    }
}
/// The same with some facets of another colour.
pub fn crag(s: &mut Scene, i: usize, shade: V, vein: V) {
    for j in 0..5 {
        let (x, y) = (0.24 + 0.52 * r(i, j), 0.24 + 0.52 * r(i, j + 10));
        let k = 0.24 + 0.16 * r(i, j + 20);
        let tall = k * if j < 2 { 1.7 } else { 0.9 } * (0.7 + 0.5 * r(i, j + 30));
        const N: usize = 7;
        let ring = |z: f32, wide: f32, salt: usize| -> [V; N] {
            std::array::from_fn(|n| {
                let a = n as f32 / N as f32 * 2.0 * PI + r(i + j, salt) * 2.0;
                let d = k * wide * (0.72 + 0.5 * r(i * 5 + j, n + salt));
                [x + a.cos() * d, y + a.sin() * d, z * (0.85 + 0.3 * r(i * 3 + j, n + salt + 9))]
            })
        };
        let (low, mid, top) = (ring(0.0, 1.05, 50), ring(tall * 0.62, 0.86, 70), ring(tall, 0.42, 90));
        for n in 0..N {
            let m = (n + 1) % N;
            let of = |k: usize| Rock(if (n + j + k).is_multiple_of(3) { vein } else { shade });
            s.quad(low[n], low[m], mid[m], mid[n], of(0));
            s.quad(mid[n], mid[m], top[m], top[n], of(1));
            s.push(Prim::Tri(top[n], top[m], [x, y, tall * 1.04]), Rock(shade));
        }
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

/// House tiers 1 to 7 on a 2x2 plot, in two arrangements. 0 is the empty plot.
pub fn house(s: &mut Scene, tier: usize, v: usize) {
    if tier > 7 {
        return crate::realm::mansion_of(s, tier, v);
    }
    s.seed = (tier * 2 + v) as f32;
    let wild = 0x5EED + v;
    match tier {
        0 => {
            ground(s, 2.0, EARTH);
            for (x, y) in [(0.25, 0.25), (1.75, 0.25), (0.25, 1.75), (1.75, 1.75)] {
                s.cyl(x, y, 0.0, 0.26, 0.022, Wood(CEDAR, 2));
                s.cyl(x, y, 0.2, 0.26, 0.026, Flat(RED));
            }
            for (a, b) in [
                ([0.25, 0.25], [1.75, 0.25]),
                ([1.75, 0.25], [1.75, 1.75]),
                ([1.75, 1.75], [0.25, 1.75]),
                ([0.25, 1.75], [0.25, 0.25]),
            ] {
                s.cap([a[0], a[1], 0.18], [b[0], b[1], 0.18], 0.006, Flat(STRAW));
            }
        }
        1 => {
            ground(s, 2.0, SAND);
            let hut = |s: &mut Scene, x: f32, y: f32, a: f32, k: f32| {
                s.at(a, [x, y, 0.0], k, |s| {
                    for sgn in [-1.0f32, 1.0] {
                        s.quad(
                            [-0.34, 0.0, 0.44],
                            [0.34, 0.0, 0.44],
                            [0.38, sgn * 0.34, 0.0],
                            [-0.38, sgn * 0.34, 0.0],
                            Reed(REED, 1),
                        );
                        s.quad(
                            [-0.36, 0.0, 0.46],
                            [0.36, 0.0, 0.46],
                            [0.36, sgn * 0.15, 0.28],
                            [-0.36, sgn * 0.15, 0.28],
                            Reed(STRAW, 1),
                        );
                        s.cap([0.34, sgn * 0.33, 0.0], [0.34, -sgn * 0.05, 0.52], 0.013, Wood(CEDAR, 2));
                        s.cap([-0.34, sgn * 0.33, 0.0], [-0.34, -sgn * 0.05, 0.52], 0.013, Wood(CEDAR, 2));
                    }
                    s.bx([0.3, -0.24, 0.0], [0.305, 0.24, 0.12], Flat(HOLE));
                });
            };
            if v == 0 {
                hut(s, 0.62, 0.66, 0.25, 1.0);
                hut(s, 1.36, 1.3, PI / 2.0 - 0.2, 0.95);
            } else {
                hut(s, 0.7, 1.3, 0.1, 1.0);
                hut(s, 1.35, 0.6, PI / 2.0 + 0.3, 0.9);
            }
            let f = if v == 0 { [0.55, 1.45] } else { [1.35, 1.35] };
            for i in 0..7 {
                let a = i as f32 * 0.9;
                s.ell([f[0] + 0.1 * a.cos(), f[1] + 0.1 * a.sin(), 0.02], [0.034; 3], Rock(rgb(0x8D8375)));
            }
            s.cap([f[0] - 0.05, f[1], 0.03], [f[0] + 0.05, f[1] + 0.02, 0.05], 0.015, Bark);
            s.ell([f[0], f[1], 0.06], [0.03, 0.03, 0.05], Glow(rgb(0xF0A040)));
            basket(s, 1.0, 1.0, 0.0, OCHRE);
        }
        2 => {
            ground(s, 2.0, SAND);
            let hut = |s: &mut Scene, a: [f32; 2], b: [f32; 2], h: f32| {
                s.bx([a[0], a[1], 0.0], [b[0], b[1], h], Wood(rgb(0xA88A66), 0));
                s.bx([a[0] + 0.01, a[1] + 0.01, 0.0], [b[0] + 0.004, b[1] - 0.01, h - 0.01], Wood(rgb(0x9C7F5E), 1));
                let m = (a[1] + b[1]) / 2.0;
                for (y0, y1) in [(m, a[1] - 0.09), (m, b[1] + 0.09)] {
                    s.quad(
                        [a[0] - 0.08, y0, h + 0.24],
                        [b[0] + 0.08, y0, h + 0.24],
                        [b[0] + 0.08, y1, h - 0.03],
                        [a[0] - 0.08, y1, h - 0.03],
                        Reed(REED, 1),
                    );
                }
                s.push(Prim::Tri([b[0], a[1], h], [b[0], b[1], h], [b[0], m, h + 0.22]), Wood(rgb(0x9C7F5E), 1));
                s.cap([a[0] - 0.08, m, h + 0.245], [b[0] + 0.08, m, h + 0.245], 0.02, Reed(STRAW, 0));
            };
            if v == 0 {
                hut(s, [0.3, 0.3], [1.25, 1.05], 0.42);
                door_l(s, 0.62, 1.05, 0.0, 0.2, 0.33, DARKWOOD);
                hut(s, [1.25, 1.2], [1.75, 1.65], 0.3);
                basket(s, 0.5, 1.4, 0.0, TERRA);
            } else {
                hut(s, [0.7, 0.55], [1.7, 1.3], 0.42);
                door_l(s, 1.1, 1.3, 0.0, 0.2, 0.33, DARKWOOD);
                fence(s, [0.25, 0.4], [0.25, 1.6]);
                goat(s, 0.45, 1.55, 0.3, rgb(0xC9B8A0));
            }
            amphora(s, 1.05, 1.62, 0.0, 0.9, TERRA);
            win_r(s, if v == 0 { 1.25 } else { 1.7 }, 0.72, 0.17);
        }
        3 => {
            ground(s, 2.0, EARTH);
            if v == 0 {
                block(s, [0.28, 0.28], [1.35, 1.2], 0.0, 0.5, Mudbrick);
                door_l(s, 0.72, 1.2, 0.0, 0.2, 0.34, DARKWOOD);
                win_r(s, 1.35, 0.6, 0.22);
                fence(s, [1.72, 0.3], [1.72, 1.7]);
                fence(s, [0.9, 1.72], [1.72, 1.72]);
                goat(s, 1.45, 1.45, 2.5, rgb(0x8A6A4C));
                ladder(s, 0.36, 1.2, 0.5);
            } else {
                block(s, [0.6, 0.5], [1.7, 1.35], 0.0, 0.5, Mudbrick);
                door_l(s, 1.2, 1.35, 0.0, 0.2, 0.34, DARKWOOD);
                win_l(s, 0.8, 1.35, 0.24);
                win_r(s, 1.7, 0.8, 0.22);
                bush(s, 0.35, 0.8, 1.3, LEAF, wild);
                s.cyl(0.35, 1.45, 0.0, 0.14, 0.12, Mudbrick);
                s.cyl(0.35, 1.45, 0.14, 0.15, 0.09, Flat(HOLE));
            }
            amphora(s, 1.05, 1.5, 0.0, 1.0, TERRA);
            amphora(s, 1.19, 1.56, 0.0, 0.85, rgb(0xA8552F));
        }
        4 => {
            ground(s, 2.0, EARTH);
            if v == 0 {
                block(s, [0.2, 0.2], [1.4, 1.3], 0.0, 0.56, Mudbrick);
                block(s, [1.4, 0.35], [1.8, 1.1], 0.0, 0.4, Mudbrick);
                block(s, [0.25, 0.25], [0.8, 0.8], 0.56, 0.95, Mudbrick);
                door_l(s, 0.85, 1.3, 0.0, 0.2, 0.36, rgb(0x8E4B2C));
                win_l(s, 0.4, 1.3, 0.26);
                win_r(s, 0.8, 0.45, 0.7);
                shade(s, [0.3, 1.3], [1.35, 1.72], 0.46, 0.08, rgb(0xC9A15A), WHITE);
                ladder(s, 1.12, 1.24, 0.6);
            } else {
                block(s, [0.55, 0.25], [1.75, 1.35], 0.0, 0.56, Mudbrick);
                block(s, [1.1, 0.3], [1.7, 0.85], 0.56, 0.95, Mudbrick);
                door_r(s, 1.75, 0.95, 0.0, 0.2, 0.36, rgb(0x8E4B2C));
                win_l(s, 0.75, 1.35, 0.26);
                win_l(s, 1.25, 0.85, 0.7);
                win_r(s, 1.75, 0.45, 0.28);
                shade(s, [0.7, 1.35], [1.5, 1.75], 0.46, 0.08, RED, WHITE);
                palm(s, 0.3, 1.1, 0.95, wild);
            }
            amphora(s, 1.6, 1.55, 0.0, 1.0, TERRA);
            basket(s, 0.45, 1.8, 0.0, OCHRE);
        }
        5 => {
            ground(s, 2.0, SAND);
            let w = Plaster(WHITE);
            if v == 0 {
                block(s, [0.18, 0.18], [1.5, 1.35], 0.0, 0.6, w);
                block(s, [0.18, 0.18], [0.95, 0.85], 0.6, 1.08, w);
                s.bx([0.17, 1.34, 0.0], [1.51, 1.36, 0.12], Flat(TERRA));
                s.bx([1.49, 0.17, 0.0], [1.51, 1.36, 0.12], Flat(TERRA));
                door_l(s, 0.95, 1.35, 0.0, 0.22, 0.4, BLUE);
                win_l(s, 0.38, 1.35, 0.3);
                win_l(s, 0.45, 0.85, 0.78);
                win_r(s, 1.5, 0.5, 0.3);
                win_r(s, 0.95, 0.4, 0.78);
                shade(s, [1.0, 0.25], [1.45, 1.2], 0.98, 0.04, BLUE, WHITE);
                palm(s, 1.75, 1.7, 1.05, wild);
                flowers(s, 0.4, 1.65, RED, 3);
            } else {
                block(s, [0.5, 0.18], [1.82, 1.35], 0.0, 0.6, w);
                block(s, [1.05, 0.18], [1.82, 0.85], 0.6, 1.08, w);
                s.bx([0.49, 1.34, 0.0], [1.83, 1.36, 0.12], Flat(BLUE));
                s.bx([1.81, 0.17, 0.0], [1.83, 1.36, 0.12], Flat(BLUE));
                door_l(s, 0.8, 1.35, 0.0, 0.22, 0.4, rgb(0x9A3F28));
                win_l(s, 1.3, 1.35, 0.3);
                win_r(s, 1.82, 0.4, 0.3);
                win_r(s, 1.82, 0.85, 0.3);
                win_r(s, 1.82, 0.4, 0.8);
                win_l(s, 1.3, 0.85, 0.78);
                shade(s, [0.55, 0.25], [1.0, 1.25], 0.98, 0.04, OCHRE, WHITE);
                bush(s, 0.28, 0.6, 1.6, LEAF, 4);
                flowers(s, 0.35, 1.6, rgb(0xE7C6D8), 5);
            }
            amphora(s, 1.25, 1.52, 0.0, 1.0, TERRA);
            amphora(s, 1.38, 1.5, 0.0, 0.8, rgb(0xA8552F));
        }
        6 => {
            ground(s, 2.0, SAND);
            let w = Plaster(WHITE);
            let base = Ashlar(LIME, 0.13);
            // Rooms round a court that opens towards the viewer.
            s.bx([0.1, 0.1, 0.0], [1.9, 1.9, 0.035], Ashlar(SAND, 0.2));
            block(s, [0.12, 0.12], [1.88, 0.85], 0.0, 0.62, w);
            block(s, [0.12, 0.85], [0.75, 1.88], 0.0, 0.62, w);
            s.bx([0.11, 1.87, 0.0], [0.76, 1.89, 0.16], base);
            s.bx([1.87, 0.11, 0.0], [1.89, 0.86, 0.16], base);
            if v == 0 {
                block(s, [0.12, 0.12], [0.95, 0.85], 0.62, 1.14, w);
                win_r(s, 0.95, 0.4, 0.82);
                shade(s, [1.0, 0.18], [1.8, 0.8], 1.02, 0.03, PURPLE, WHITE);
            } else {
                block(s, [1.0, 0.12], [1.88, 0.85], 0.62, 1.14, w);
                win_r(s, 1.88, 0.4, 0.82);
                win_l(s, 1.35, 0.85, 0.84);
                shade(s, [0.18, 0.95], [0.7, 1.8], 1.02, 0.03, RED, WHITE);
            }
            door_l(s, 1.1, 0.85, 0.035, 0.22, 0.42, BLUE);
            door_r(s, 0.75, 1.2, 0.035, 0.2, 0.4, BLUE);
            win_l(s, 1.55, 0.85, 0.32);
            win_l(s, 0.38, 1.88, 0.32);
            win_r(s, 1.88, 0.4, 0.32);
            // Low court wall with a gate gap.
            s.bx([1.82, 0.85, 0.0], [1.89, 1.88, 0.24], w);
            s.bx([1.35, 1.82, 0.0], [1.88, 1.89, 0.24], w);
            s.bx([0.95, 1.18, 0.0], [1.45, 1.6, 0.09], base);
            s.bx([1.0, 1.23, 0.06], [1.4, 1.55, 0.095], Water);
            if v == 0 {
                palm(s, 1.65, 1.6, 1.05, 77)
            } else {
                olive(s, 1.62, 1.1, 1.0, 5)
            }
            flowers(s, 0.88, 1.7, RED, 7);
            amphora(s, 1.7, 0.98, 0.03, 0.9, TERRA);
        }
        _ => {
            ground(s, 2.0, SAND);
            let w = Plaster(WHITE);
            let base = Ashlar(LIME, 0.14);
            s.bx([0.08, 0.08, 0.0], [1.92, 1.92, 0.04], Ashlar(SAND, 0.2));
            let (a, b) = if v == 0 { ([0.12, 0.12], [1.55, 1.45]) } else { ([0.35, 0.12], [1.88, 1.45]) };
            block(s, a, b, 0.0, 0.66, w);
            s.bx([a[0] - 0.01, b[1] - 0.01, 0.0], [b[0] + 0.01, b[1] + 0.012, 0.2], base);
            s.bx([b[0] - 0.01, a[1] - 0.01, 0.0], [b[0] + 0.012, b[1] + 0.01, 0.2], base);
            let (c, d) = ([a[0], a[1]], [b[0], b[1] - 0.38]);
            block(s, c, d, 0.66, 1.26, w);
            s.bx([c[0] - 0.005, d[1] - 0.01, 1.16], [d[0] + 0.008, d[1] + 0.01, 1.22], Flat(PURPLE));
            s.bx([d[0] - 0.01, c[1], 1.16], [d[0] + 0.01, d[1] + 0.01, 1.22], Flat(PURPLE));
            // Gallery with cedar posts over the street.
            for i in 0..5 {
                let x = a[0] + 0.08 + (b[0] - a[0] - 0.16) * i as f32 / 4.0;
                s.cyl(x, b[1] - 0.05, 0.66, 1.08, 0.02, Wood(CEDAR, 2));
            }
            s.bx([a[0], d[1], 1.07], [b[0], b[1], 1.1], Wood(CEDAR, 0));
            s.cap([a[0] + 0.05, b[1] - 0.05, 0.84], [b[0] - 0.05, b[1] - 0.05, 0.84], 0.014, Wood(CEDAR, 2));
            // A roof room.
            let e = if v == 0 { a[0] + 0.1 } else { b[0] - 0.75 };
            block(s, [e, a[1] + 0.05], [e + 0.62, a[1] + 0.6], 1.26, 1.62, w);
            win_l(s, e + 0.25, a[1] + 0.6, 1.38);
            win_r(s, e + 0.62, a[1] + 0.2, 1.38);
            for x in [0.3, 0.75, 1.05] {
                win_l(s, a[0] + x, d[1], 0.86);
            }
            for y in [0.3, 0.7] {
                win_r(s, b[0], a[1] + y, 0.86);
                win_r(s, b[0], a[1] + y, 0.32);
            }
            door_l(s, a[0] + 0.62, b[1], 0.0, 0.26, 0.44, PURPLE);
            win_l(s, a[0] + 0.25, b[1], 0.34);
            win_l(s, a[0] + 1.1, b[1], 0.34);
            shade(s, [a[0] + 0.45, b[1]], [a[0] + 1.05, b[1] + 0.35], 0.58, 0.08, PURPLE, WHITE);
            if v == 0 {
                palm(s, 1.76, 1.72, 1.2, 31);
                flowers(s, 0.35, 1.72, RED, 8);
            } else {
                palm(s, 0.22, 1.74, 1.2, 32);
                flowers(s, 1.65, 1.72, OCHRE, 9);
            }
            amphora(s, 1.05, 1.82, 0.03, 0.9, TERRA);
        }
    }
}

pub fn building(s: &mut Scene, id: &str, stage: usize) {
    s.seed = id.len() as f32 + stage as f32 * 0.0;
    match id {
        "well" => {
            ground(s, 1.0, EARTH);
            s.cyl(0.5, 0.5, 0.0, 0.2, 0.26, Ashlar(LIME, 0.09));
            s.cyl(0.5, 0.5, 0.19, 0.205, 0.19, Water);
            for x in [0.22, 0.78] {
                s.cap([x, 0.5, 0.0], [x, 0.5, 0.6], 0.026, Wood(CEDAR, 2));
            }
            s.cap([0.16, 0.5, 0.6], [0.84, 0.5, 0.6], 0.028, Wood(CEDAR, 1));
            s.cap([0.5, 0.5, 0.6], [0.5, 0.5, 0.36], 0.007, Flat(STRAW));
            s.cone(0.5, 0.5, 0.28, 0.38, 0.05, 0.065, Reed(REED, 2));
            amphora(s, 0.82, 0.8, 0.0, 0.8, TERRA);
        }
        "cistern" => {
            ground(s, 3.0, SAND);
            let w = Ashlar(LIME, 0.14);
            s.bx([0.15, 0.15, 0.0], [2.85, 2.85, 0.1], Ashlar(SAND, 0.22));
            for (a, b) in
                [([0.3, 0.3], [2.7, 0.5]), ([0.3, 0.3], [0.5, 2.7]), ([0.3, 2.5], [2.7, 2.7]), ([2.5, 0.3], [2.7, 2.7])]
            {
                s.bx([a[0], a[1], 0.0], [b[0], b[1], 0.36], w);
                s.bx([a[0] - 0.03, a[1] - 0.03, 0.33], [b[0] + 0.03, b[1] + 0.03, 0.38], Ashlar(WHITE, 0.3));
            }
            // Water stands higher the fuller it is (stages 0 to 3).
            let z = [0.11, 0.17, 0.24, 0.31][stage.min(3)];
            s.bx([0.5, 0.5, 0.0], [2.5, 2.5, z], if stage == 0 { Dirt(EARTH) } else { Water });
            for i in 0..4 {
                s.bx([1.1, 0.5 + i as f32 * 0.1, 0.0], [1.6, 0.62 + i as f32 * 0.1, 0.32 - i as f32 * 0.07], w);
            }
            block(s, [2.0, 0.12], [2.88, 0.95], 0.0, 0.66, Plaster(WHITE));
            door_l(s, 2.3, 0.95, 0.0, 0.2, 0.4, BLUE);
            win_r(s, 2.88, 0.45, 0.34);
            for i in 0..3 {
                amphora(s, 0.5 + i as f32 * 0.17, 2.85, 0.02, 1.0, TERRA);
            }
        }
        "fountain" => {
            ground(s, 2.0, SAND);
            s.bx([0.12, 0.12, 0.0], [1.88, 1.88, 0.07], Ashlar(SAND, 0.2));
            s.bx([0.25, 0.25, 0.0], [1.75, 0.5, 0.85], Ashlar(LIME, 0.15));
            s.bx([0.2, 0.2, 0.85], [1.8, 1.12, 0.95], Ashlar(WHITE, 0.3));
            s.bx([0.25, 0.25, 0.93], [1.75, 1.07, 0.985], MudRoof);
            for i in 0..4 {
                column(s, 0.32 + i as f32 * 0.453, 1.0, 0.07, 0.85, 0.055);
            }
            s.bx([0.4, 1.15, 0.0], [1.6, 1.68, 0.24], Ashlar(LIME, 0.12));
            s.bx([0.47, 1.22, 0.2], [1.53, 1.61, 0.246], Water);
            for i in 0..3 {
                let x = 0.6 + i as f32 * 0.4;
                s.ell([x, 0.53, 0.42], [0.06, 0.05, 0.06], Metal(rgb(0xB5803A)));
                s.bx([x - 0.13, 0.5, 0.12], [x + 0.13, 0.75, 0.2], Ashlar(LIME, 0.2));
            }
            amphora(s, 1.75, 1.5, 0.07, 1.0, TERRA);
            amphora(s, 0.27, 1.45, 0.07, 1.0, rgb(0xA8552F));
            amphora(s, 0.3, 1.65, 0.07, 0.85, TERRA);
        }
        "fishing_quay" => {
            pier(s, 2.0);
            s.bx([0.25, 0.25, 0.12], [1.05, 1.05, 0.5], Wood(rgb(0xA98B66), 0));
            s.bx([0.26, 0.26, 0.12], [1.056, 1.04, 0.5], Wood(rgb(0x98795A), 1));
            for (y0, y1) in [(0.65, 0.15), (0.65, 1.15)] {
                s.quad([0.17, y0, 0.78], [1.13, y0, 0.78], [1.13, y1, 0.46], [0.17, y1, 0.46], Reed(REED, 1));
            }
            s.push(Prim::Tri([1.055, 0.25, 0.5], [1.055, 1.05, 0.5], [1.055, 0.65, 0.76]), Wood(rgb(0x98795A), 1));
            door_l(s, 0.55, 1.05, 0.12, 0.2, 0.32, DARKWOOD);
            // Drying nets and racks of fish.
            for x in [1.3, 1.78] {
                s.cyl(x, 0.35, 0.12, 0.62, 0.016, Wood(CEDAR, 2));
                s.cyl(x, 1.0, 0.12, 0.62, 0.016, Wood(CEDAR, 2));
            }
            for y in [0.35, 1.0] {
                s.cap([1.3, y, 0.6], [1.78, y, 0.6], 0.01, Wood(CEDAR, 2));
                for i in 0..6 {
                    s.ell([1.34 + i as f32 * 0.08, y, 0.52], [0.012, 0.02, 0.065], Metal(rgb(0xA9B4B4)));
                }
            }
            for i in 0..4 {
                basket(s, 1.2 + r(i, 1) * 0.5, 1.3 + i as f32 * 0.14, 0.12, rgb(0xA9B4B4));
            }
            for (x, y) in [(0.08, 1.9), (1.0, 1.92), (1.92, 1.92), (1.92, 1.0), (1.92, 0.08)] {
                s.cyl(x, y, -0.1, 0.32, 0.035, Bark);
            }
            s.quad([0.25, 1.35, 0.14], [0.85, 1.3, 0.17], [0.9, 1.75, 0.14], [0.2, 1.7, 0.15], Reed(rgb(0x8B7B5C), 0));
        }
        "barley_farm" => {
            ground(s, 3.0, rgb(0x9A7444));
            let ripe = stage as f32 / 4.0;
            s.bx([0.08, 0.08, 0.0], [2.92, 2.92, 0.02], Field(ripe));
            // The farmhouse stands in the far corner.
            block(s, [0.15, 0.15], [0.95, 0.85], 0.0, 0.45, Mudbrick);
            door_l(s, 0.45, 0.85, 0.0, 0.18, 0.32, DARKWOOD);
            win_r(s, 0.95, 0.4, 0.2);
            let c = mix(rgb(0x7FA23C), rgb(0xE0B650), ((ripe - 0.4) * 1.8).clamp(0.0, 1.0));
            let h = 0.05 + 0.2 * ripe;
            if stage > 0 {
                for i in 0..20 {
                    for j in 0..26 {
                        let (x, y) = (0.18 + i as f32 / 7.0, 0.16 + j as f32 * 0.108);
                        if x > 2.88 || (x < 1.1 && y < 1.05) {
                            continue;
                        }
                        let k = i * 40 + j;
                        let (dx, dy) = ((r(k, 1) - 0.5) * 0.05, (r(k, 2) - 0.5) * 0.06);
                        s.ell(
                            [x + dx, y + dy, h * 0.5],
                            [0.032 + 0.012 * ripe, 0.055, h * (0.5 + 0.12 * r(k, 3))],
                            Leaf(mul(c, 0.8)),
                        );
                    }
                }
            } else {
                for i in 0..5 {
                    s.ell([1.3 + 0.3 * i as f32, 2.0 + 0.3 * r(i, 5), 0.02], [0.05; 3], Dirt(EARTH));
                }
            }
        }
        "olive_grove" => {
            ground(s, 3.0, rgb(0xAE9158));
            for i in 0..3 {
                for j in 0..3 {
                    if i == 0 && j == 0 {
                        continue;
                    }
                    olive(
                        s,
                        0.5 + i as f32 + (r(i, j) - 0.5) * 0.15,
                        0.5 + j as f32 + (r(j, i + 5) - 0.5) * 0.15,
                        1.35,
                        i * 3 + j,
                    );
                }
            }
            block(s, [0.15, 0.15], [0.85, 0.8], 0.0, 0.42, Mudbrick);
            door_l(s, 0.4, 0.8, 0.0, 0.18, 0.3, DARKWOOD);
            basket(s, 1.05, 1.0, 0.0, rgb(0x55602C));
            basket(s, 1.95, 2.0, 0.0, rgb(0x55602C));
        }
        "goat_fold" => {
            ground(s, 2.0, rgb(0xB39A62));
            fence(s, [0.12, 0.12], [1.88, 0.12]);
            fence(s, [0.12, 0.12], [0.12, 1.88]);
            s.bx([0.2, 0.2, 0.0], [0.95, 0.75, 0.36], Mudbrick);
            for i in 0..2 {
                let y = [0.12, 0.83][i];
                s.quad([0.12, 0.47, 0.6], [1.03, 0.47, 0.6], [1.03, y, 0.34], [0.12, y, 0.34], Reed(STRAW, 1));
            }
            s.bx([0.4, 0.74, 0.0], [0.75, 0.765, 0.26], Flat(HOLE));
            goat(s, 1.3, 0.6, 0.6, rgb(0xE4D8C4));
            goat(s, 0.6, 1.25, 2.4, rgb(0x7B5B40));
            goat(s, 1.4, 1.2, 3.6, rgb(0xC9B08C));
            goat(s, 1.05, 1.6, 5.6, rgb(0x55402F));
            s.bx([1.45, 0.25, 0.0], [1.78, 0.45, 0.09], Wood(CEDAR, 0));
            fence(s, [1.88, 0.12], [1.88, 1.88]);
            fence(s, [0.12, 1.88], [1.88, 1.88]);
        }
        "clay_pit" => {
            ground(s, 2.0, rgb(0xA9683F));
            for i in 0..16 {
                let a = i as f32 * 0.393;
                s.ell(
                    [0.85 + 0.6 * a.cos(), 0.95 + 0.6 * a.sin(), 0.0],
                    [0.2, 0.2, 0.12 + 0.07 * r(i, 3)],
                    Dirt(rgb(0xB5714A)),
                );
            }
            s.cyl(0.85, 0.95, 0.0, 0.03, 0.52, Dirt(rgb(0x7E4629)));
            s.ell([0.95, 1.05, 0.03], [0.26, 0.2, 0.012], Water);
            s.cap([0.5, 0.6, 0.0], [0.95, 0.75, 0.55], 0.016, Wood(CEDAR, 2));
            for i in 0..9 {
                let (a, b, c) = ((i % 3) as f32, (i / 3 % 2) as f32, (i / 6) as f32);
                s.ell(
                    [1.5 + a * 0.13, 1.5 + b * 0.13 + c * 0.07, 0.05 + c * 0.09],
                    [0.075, 0.07, 0.055],
                    Clay(rgb(0xAE6A45)),
                );
            }
            s.bx([1.35, 0.2, 0.0], [1.85, 0.65, 0.04], Wood(rgb(0xA98B66), 0));
            shade(s, [1.35, 0.2], [1.85, 0.68], 0.5, 0.06, rgb(0xC9A15A), WHITE);
            basket(s, 1.6, 1.05, 0.0, rgb(0xAE6A45));
            basket(s, 0.3, 1.75, 0.0, rgb(0xAE6A45));
        }
        "potter" => {
            ground(s, 2.0, EARTH);
            block(s, [0.15, 0.15], [1.2, 0.95], 0.0, 0.55, Mudbrick);
            door_l(s, 0.7, 0.95, 0.0, 0.22, 0.36, rgb(0x8E4B2C));
            win_r(s, 1.2, 0.4, 0.26);
            // Domed kiln with a glowing mouth.
            s.cone(1.52, 0.55, 0.0, 0.25, 0.33, 0.31, Mudbrick);
            s.ell([1.52, 0.55, 0.25], [0.31, 0.31, 0.3], Clay(rgb(0xB9794E)));
            s.cyl(1.52, 0.55, 0.5, 0.64, 0.07, Mudbrick);
            s.bx([1.42, 0.86, 0.0], [1.62, 0.9, 0.17], Flat(HOLE));
            s.bx([1.455, 0.86, 0.0], [1.585, 0.905, 0.11], Glow(rgb(0xF08A35)));
            shade(s, [0.2, 0.95], [1.15, 1.4], 0.48, 0.08, TERRA, WHITE);
            s.bx([0.3, 1.5, 0.0], [1.15, 1.72, 0.12], Wood(rgb(0xA98B66), 0));
            for i in 0..5 {
                amphora(
                    s,
                    0.38 + i as f32 * 0.17,
                    1.6,
                    0.12,
                    0.8 + 0.2 * r(i, 1),
                    if i % 2 == 0 { TERRA } else { rgb(0xD08A54) },
                );
            }
            for i in 0..7 {
                amphora(
                    s,
                    1.38 + (i % 3) as f32 * 0.17,
                    1.35 + (i / 3) as f32 * 0.18,
                    0.0,
                    1.05,
                    if i % 3 == 0 { rgb(0xA8552F) } else { TERRA },
                );
            }
            for i in 0..4 {
                amphora(s, 0.35 + i as f32 * 0.2, 0.3 + 0.1 * r(i, 6), 0.56, 0.75, TERRA);
            }
        }
        "oil_press" => {
            ground(s, 2.0, EARTH);
            block(s, [0.15, 0.15], [1.35, 0.95], 0.0, 0.58, Plaster(rgb(0xE8D5B0)));
            door_l(s, 0.85, 0.95, 0.0, 0.24, 0.4, rgb(0x5D7A3A));
            win_l(s, 0.4, 0.95, 0.3);
            win_r(s, 1.35, 0.45, 0.28);
            // Crushing basin with a roller, and a beam press.
            s.cyl(1.35, 1.45, 0.0, 0.16, 0.38, Ashlar(LIME, 0.09));
            s.cyl(1.35, 1.45, 0.15, 0.172, 0.31, Clay(rgb(0x5B5E2B)));
            s.cyl(1.35, 1.45, 0.1, 0.42, 0.04, Wood(CEDAR, 2));
            s.ell([1.2, 1.58, 0.28], [0.06, 0.13, 0.13], Rock(rgb(0xB3A58C)));
            s.cap([1.35, 1.45, 0.3], [0.9, 1.84, 0.3], 0.02, Wood(CEDAR, 2));
            s.bx([0.3, 1.25, 0.0], [0.55, 1.5, 0.2], Ashlar(LIME, 0.1));
            for i in 0..3 {
                s.cyl(0.425, 1.375, 0.2 + i as f32 * 0.05, 0.245 + i as f32 * 0.05, 0.11, Reed(STRAW, 2));
            }
            s.cap([0.425, 1.1, 0.4], [0.425, 1.85, 0.34], 0.028, Wood(CEDAR, 2));
            s.ell([0.425, 1.8, 0.16], [0.08, 0.08, 0.1], Rock(rgb(0xB3A58C)));
            for i in 0..4 {
                amphora(s, 1.55 + (i % 2) as f32 * 0.16, 0.75 + (i / 2) as f32 * 0.17, 0.0, 1.05, rgb(0xC98B4B));
            }
            basket(s, 0.75, 1.75, 0.0, rgb(0x55602C));
        }
        "granary" => {
            ground(s, 3.0, SAND);
            s.bx([0.12, 0.12, 0.0], [2.88, 2.88, 0.12], Ashlar(LIME, 0.12));
            // Four domed silos round a covered hall.
            for (i, (x, y)) in [(0.75, 0.75), (2.2, 0.75), (0.75, 2.2)].into_iter().enumerate() {
                s.cyl(x, y, 0.1, 0.78, 0.52, Plaster(rgb(0xEBD9B6)));
                s.ell([x, y, 0.78], [0.52, 0.52, 0.42], Plaster(rgb(0xF0E1C4)));
                s.cyl(x, y, 1.17, 1.23, 0.1, Wood(CEDAR, 0));
                s.bx([x - 0.1, y + 0.4, 0.42], [x + 0.1, y + 0.54, 0.62], Wood(CEDAR, 0));
                s.cyl(x, y, 0.62, 0.67, 0.53, Flat(if i == 1 { BLUE } else { TERRA }));
            }
            s.bx([1.35, 1.35, 0.12], [2.75, 2.75, 0.16], Ashlar(SAND, 0.18));
            for (x, y) in [(1.45, 1.45), (2.65, 1.45), (1.45, 2.65), (2.65, 2.65)] {
                s.cyl(x, y, 0.12, 0.72, 0.035, Wood(CEDAR, 2));
            }
            // Grain and baskets by how full it is; the roof stays off the front.
            let heaps = [0, 3, 6, 9][stage.min(3)];
            for i in 0..heaps {
                let (x, y) = (1.65 + (i % 3) as f32 * 0.36, 1.65 + (i / 3) as f32 * 0.36);
                match i % 3 {
                    0 => {
                        s.cone(x, y, 0.16, 0.32, 0.17, 0.02, Clay(rgb(0xE2BC5E)));
                    }
                    1 => {
                        basket(s, x - 0.08, y, 0.16, rgb(0xA9B4B4));
                        basket(s, x + 0.09, y + 0.05, 0.16, rgb(0xEFE3B8));
                    }
                    _ => {
                        sack(s, x - 0.06, y, 0.16, rgb(0xCDB588));
                        sack(s, x + 0.08, y + 0.04, 0.16, rgb(0xBFA270));
                        sack(s, x, y, 0.27, rgb(0xCDB588));
                    }
                }
            }
            s.quad([1.38, 1.38, 0.78], [2.72, 1.38, 0.78], [2.72, 1.8, 0.72], [1.38, 1.8, 0.72], Reed(STRAW, 1));
        }
        "storehouse" => {
            ground(s, 3.0, EARTH);
            s.bx([0.08, 0.08, 0.0], [2.92, 2.92, 0.05], Ashlar(SAND, 0.22));
            block(s, [0.12, 0.12], [1.0, 1.0], 0.0, 0.72, Plaster(rgb(0xEAD8B4)));
            block(s, [0.18, 0.18], [0.7, 0.7], 0.72, 1.05, Plaster(rgb(0xEAD8B4)));
            door_l(s, 0.42, 1.0, 0.0, 0.26, 0.46, rgb(0x7A4527));
            win_r(s, 1.0, 0.5, 0.36);
            s.cap([0.3, 0.3, 1.1], [0.3, 0.3, 1.6], 0.016, Wood(CEDAR, 2));
            s.quad([0.3, 0.3, 1.58], [0.62, 0.36, 1.55], [0.6, 0.36, 1.38], [0.3, 0.3, 1.4], Cloth(RED, RED, 1.0));
            // Eight open bays; stock fills them one by one (stages 0 to 8).
            for i in 0..8 {
                let k = i + 1;
                let (bx, by) = ((k % 3) as f32, (k / 3) as f32);
                s.bx([bx + 0.1, by + 0.1, 0.05], [bx + 0.9, by + 0.9, 0.085], Wood(rgb(0xB08A5C), 0));
                if i >= stage {
                    continue;
                }
                match i % 4 {
                    0 | 2 => {
                        for j in 0..16 {
                            amphora(
                                s,
                                bx + 0.2 + (j % 4) as f32 * 0.19,
                                by + 0.2 + (j / 4) as f32 * 0.19,
                                0.085,
                                1.15,
                                if (i + j) % 3 == 0 { rgb(0xA8552F) } else { TERRA },
                            );
                        }
                    }
                    1 => {
                        for j in 0..12 {
                            let (a, b, c) = ((j % 3) as f32, (j / 3 % 2) as f32, (j / 6) as f32);
                            s.ell(
                                [bx + 0.25 + a * 0.24, by + 0.32 + b * 0.32, 0.15 + c * 0.14],
                                [0.13, 0.15, 0.08],
                                Clay(rgb(0xAE6A45)),
                            );
                        }
                    }
                    _ => {
                        for j in 0..4 {
                            crate_(s, bx + 0.16 + (j % 2) as f32 * 0.36, by + 0.16 + (j / 2) as f32 * 0.36, 0.085, 0.3);
                        }
                        crate_(s, bx + 0.33, by + 0.33, 0.325, 0.3);
                    }
                }
            }
        }
        "bazaar" => {
            ground(s, 2.0, SAND);
            s.bx([0.08, 0.08, 0.0], [1.92, 1.92, 0.03], Ashlar(SAND, 0.2));
            let stall = |s: &mut Scene, x: f32, y: f32, c: V, goods: usize| {
                s.bx([x, y + 0.35, 0.03], [x + 0.75, y + 0.58, 0.22], Wood(rgb(0xA98B66), 0));
                shade(s, [x - 0.04, y], [x + 0.79, y + 0.66], 0.68, 0.14, c, WHITE);
                for dx in [0.0, 0.75] {
                    s.cyl(x + dx, y + 0.02, 0.0, 0.67, 0.016, Wood(CEDAR, 2));
                }
                for i in 0..5 {
                    let gx = x + 0.09 + i as f32 * 0.145;
                    match goods {
                        0 => s.ell([gx, y + 0.46, 0.24], [0.05, 0.08, 0.02], Metal(rgb(0xA9B4B4))),
                        1 => amphora(s, gx, y + 0.46, 0.22, 0.72, if i % 2 == 0 { TERRA } else { OCHRE }),
                        2 => s.ell([gx, y + 0.46, 0.25], [0.055, 0.055, 0.04], Clay(rgb(0xE8D8A0))),
                        _ => s.cone(gx, y + 0.46, 0.22, 0.32, 0.065, 0.01, Clay([OCHRE, RED, STRAW][i % 3])),
                    }
                }
            };
            stall(s, 0.18, 0.12, RED, 1);
            stall(s, 1.08, 0.12, BLUE, 3);
            stall(s, 0.18, 1.05, OCHRE, 0);
            stall(s, 1.08, 1.05, PURPLE, 2);
            basket(s, 1.0, 1.82, 0.03, OCHRE);
            basket(s, 0.95, 0.92, 0.03, TERRA);
            amphora(s, 1.82, 1.84, 0.03, 0.9, TERRA);
        }
        "dock" => {
            pier(s, 3.0);
            block(s, [0.2, 0.2], [1.5, 1.15], 0.12, 0.72, Plaster(rgb(0xEAD8B4)));
            block(s, [0.25, 0.25], [0.8, 0.8], 0.72, 1.1, Plaster(rgb(0xEAD8B4)));
            door_l(s, 0.7, 1.15, 0.12, 0.3, 0.42, BLUE);
            win_r(s, 1.5, 0.55, 0.4);
            // A crane for the cargo.
            s.cap([2.35, 0.9, 0.12], [2.35, 0.9, 1.15], 0.045, Wood(CEDAR, 2));
            s.cap([2.35, 0.9, 1.1], [2.75, 1.55, 1.45], 0.03, Wood(CEDAR, 2));
            s.cap([2.35, 0.9, 1.1], [2.1, 0.5, 0.9], 0.03, Wood(CEDAR, 2));
            s.cap([2.75, 1.55, 1.45], [2.75, 1.55, 0.75], 0.008, Flat(STRAW));
            crate_(s, 2.63, 1.43, 0.52, 0.26);
            for i in 0..12 {
                amphora(
                    s,
                    0.35 + (i % 4) as f32 * 0.18,
                    1.75 + (i / 4) as f32 * 0.18,
                    0.12,
                    1.15,
                    if i % 3 == 0 { rgb(0xA8552F) } else { TERRA },
                );
            }
            for i in 0..4 {
                crate_(s, 1.4 + (i % 2) as f32 * 0.32, 1.9 + (i / 2) as f32 * 0.32, 0.12, 0.28);
            }
            crate_(s, 1.55, 2.05, 0.35, 0.28);
            for i in 0..3 {
                sack(s, 1.9 + i as f32 * 0.13, 0.4, 0.12, rgb(0xCDB588));
            }
            for (x, y) in [(0.1, 2.9), (1.5, 2.9), (2.9, 2.9), (2.9, 1.5), (2.9, 0.1)] {
                s.cyl(x, y, -0.1, 0.36, 0.045, Bark);
            }
        }
        "watchpost" => {
            ground(s, 1.0, EARTH);
            block(s, [0.18, 0.18], [0.82, 0.82], 0.0, 0.95, Ashlar(rgb(0xDCC59C), 0.12));
            door_l(s, 0.38, 0.82, 0.0, 0.2, 0.36, rgb(0x8E3A2A));
            win_r(s, 0.82, 0.45, 0.55);
            for (x, y) in [(0.22, 0.22), (0.78, 0.22), (0.22, 0.78), (0.78, 0.78)] {
                s.cyl(x, y, 0.95, 1.38, 0.022, Wood(CEDAR, 2));
            }
            s.quad([0.1, 0.5, 1.55], [0.9, 0.5, 1.55], [0.9, 0.08, 1.34], [0.1, 0.08, 1.34], Reed(REED, 1));
            s.quad([0.1, 0.5, 1.55], [0.9, 0.5, 1.55], [0.9, 0.92, 1.34], [0.1, 0.92, 1.34], Reed(REED, 1));
            for i in 0..3 {
                s.cone(0.88, 0.3 + i as f32 * 0.17, 0.0, 0.12, 0.05, 0.065, Reed(REED, 2));
            }
        }
        "mason" => {
            ground(s, 1.0, SAND);
            block(s, [0.12, 0.12], [0.7, 0.6], 0.0, 0.48, Mudbrick);
            door_l(s, 0.32, 0.6, 0.0, 0.18, 0.33, DARKWOOD);
            for i in 0..5 {
                let (a, z) = ((i % 3) as f32, (i / 3) as f32);
                s.bx(
                    [0.12 + a * 0.2 + z * 0.1, 0.74, z * 0.1],
                    [0.3 + a * 0.2 + z * 0.1, 0.9, 0.1 + z * 0.1],
                    Ashlar(LIME, 0.3),
                );
            }
            for i in 0..3 {
                s.cap(
                    [0.82 + i as f32 * 0.045, 0.15, 0.03],
                    [0.82 + i as f32 * 0.045, 0.85, 0.03],
                    0.024,
                    Wood(CEDAR, 2),
                );
            }
            s.cap([0.78, 0.5, 0.0], [0.72, 0.4, 0.55], 0.012, Wood(CEDAR, 2));
        }
        "healer" => {
            ground(s, 2.0, SAND);
            block(s, [0.15, 0.15], [1.4, 1.05], 0.0, 0.62, Plaster(WHITE));
            block(s, [0.15, 0.15], [0.8, 0.8], 0.62, 1.05, Plaster(WHITE));
            s.bx([0.14, 1.04, 0.5], [1.41, 1.062, 0.56], Flat(rgb(0x3F8A6B)));
            s.bx([1.39, 0.14, 0.5], [1.412, 1.06, 0.56], Flat(rgb(0x3F8A6B)));
            door_l(s, 0.85, 1.05, 0.0, 0.24, 0.42, rgb(0x3F8A6B));
            win_l(s, 0.4, 1.05, 0.28);
            win_r(s, 1.4, 0.5, 0.28);
            shade(s, [0.65, 1.05], [1.3, 1.45], 0.5, 0.08, rgb(0x3F8A6B), WHITE);
            // Physic garden.
            for i in 0..12 {
                let (x, y) = (0.3 + (i % 6) as f32 * 0.26, 1.62 + (i / 6) as f32 * 0.2);
                bush(s, x, y, 0.6, if i % 3 == 0 { rgb(0x8AA35A) } else { LEAF }, i);
            }
            flowers(s, 1.65, 0.5, rgb(0xB58AD0), 2);
            flowers(s, 1.65, 0.9, rgb(0xF0E0A0), 3);
            for i in 0..3 {
                amphora(s, 1.55 + i as f32 * 0.13, 1.25, 0.0, 0.75, rgb(0xD9C6A0));
            }
        }
        "shrine" => {
            ground(s, 1.0, SAND);
            s.bx([0.15, 0.15, 0.0], [0.85, 0.85, 0.08], Ashlar(LIME, 0.2));
            s.bx([0.22, 0.22, 0.08], [0.72, 0.72, 0.15], Ashlar(LIME, 0.2));
            s.bx([0.25, 0.25, 0.15], [0.69, 0.4, 0.66], Ashlar(LIME, 0.14));
            s.bx([0.25, 0.25, 0.15], [0.35, 0.66, 0.66], Ashlar(LIME, 0.14));
            s.cyl(0.63, 0.62, 0.15, 0.62, 0.035, Ashlar(WHITE, 0.4));
            s.bx([0.21, 0.21, 0.64], [0.73, 0.72, 0.74], Ashlar(WHITE, 0.3));
            s.cone(0.5, 0.52, 0.15, 0.42, 0.09, 0.05, Rock(rgb(0x5C5348)));
            s.ell([0.5, 0.52, 0.47], [0.06; 3], Metal(GOLD));
            s.cone(0.72, 0.82, 0.08, 0.2, 0.03, 0.055, Metal(rgb(0xB5803A)));
            s.ell([0.72, 0.82, 0.22], [0.03, 0.03, 0.05], Glow(rgb(0xF5B050)));
            flowers(s, 0.24, 0.84, RED, 6);
        }
        "temple" => {
            ground(s, 3.0, SAND);
            let w = Ashlar(LIME, 0.17);
            s.bx([0.08, 0.08, 0.0], [2.92, 2.92, 0.1], Ashlar(SAND, 0.2));
            s.bx([0.3, 0.2, 0.1], [2.5, 2.35, 0.24], w);
            for i in 0..3 {
                s.bx([0.85, 2.35, 0.1], [1.95, 2.45 + i as f32 * 0.1, 0.24 - i as f32 * 0.045], Ashlar(WHITE, 0.3));
            }
            // Hall, porch and two free-standing pillars, after the Levantine plan.
            s.bx([0.42, 0.3, 0.24], [2.38, 1.65, 1.35], w);
            s.bx([0.36, 0.24, 1.33], [2.44, 1.71, 1.45], Ashlar(WHITE, 0.3));
            s.bx([0.5, 0.38, 1.44], [2.3, 1.57, 1.462], MudRoof);
            let mut x = 0.4;
            while x < 2.4 {
                s.bx([x, 1.64, 1.45], [x + 0.11, 1.71, 1.56], Ashlar(WHITE, 0.3));
                x += 0.19;
            }
            let mut y = 0.28;
            while y < 1.65 {
                s.bx([2.37, y, 1.45], [2.44, y + 0.11, 1.56], Ashlar(WHITE, 0.3));
                y += 0.19;
            }
            s.bx([0.42, 1.65, 0.24], [0.75, 2.2, 1.12], w);
            s.bx([2.05, 1.65, 0.24], [2.38, 2.2, 1.12], w);
            s.bx([0.37, 1.65, 1.1], [2.43, 2.25, 1.2], Ashlar(WHITE, 0.3));
            s.bx([1.12, 1.63, 0.24], [1.68, 1.68, 0.95], Wood(CEDAR, 0));
            for i in 0..2 {
                s.bx([1.16 + i as f32 * 0.26, 1.66, 0.24], [1.38 + i as f32 * 0.26, 1.69, 0.9], Metal(rgb(0xC08A3A)));
            }
            for x in [0.98, 1.82] {
                s.cyl(x, 2.32, 0.24, 1.42, 0.085, Metal(if x < 1.0 { GOLD } else { rgb(0x3F9A78) }));
                s.cone(x, 2.32, 1.42, 1.56, 0.085, 0.15, Metal(rgb(0xD9A53A)));
                s.cyl(x, 2.32, 0.24, 0.32, 0.13, Ashlar(WHITE, 0.4));
            }
            s.bx([0.4, 1.64, 1.0], [2.4, 1.665, 1.06], Flat(PURPLE));
            s.bx([2.375, 0.3, 1.0], [2.4, 1.66, 1.06], Flat(PURPLE));
            for y in [0.55, 1.05] {
                win_r(s, 2.38, y, 0.7);
            }
            // Altar, basin and palms.
            s.bx([1.2, 2.62, 0.1], [1.5, 2.85, 0.3], Ashlar(WHITE, 0.2));
            s.ell([1.35, 2.73, 0.33], [0.06, 0.05, 0.08], Glow(rgb(0xF5B050)));
            palm(s, 2.7, 0.4, 1.35, 61);
            palm(s, 2.72, 2.68, 1.2, 62);
            flowers(s, 0.3, 2.65, RED, 11);
            flowers(s, 2.72, 1.6, rgb(0xE7C6D8), 12);
        }
        "stage" => {
            ground(s, 2.0, SAND);
            s.cyl(0.9, 0.9, 0.0, 0.16, 0.68, Ashlar(LIME, 0.1));
            s.cyl(0.9, 0.9, 0.16, 0.19, 0.62, Wood(rgb(0xB48A5A), 0));
            for i in 0..4 {
                let x = 0.35 + i as f32 * 0.36;
                s.cyl(x, 0.3, 0.1, 0.85, 0.024, Wood(CEDAR, 2));
            }
            s.quad(
                [0.3, 0.3, 0.86],
                [1.48, 0.3, 0.86],
                [1.4, 0.75, 0.74],
                [0.38, 0.75, 0.74],
                Cloth(PURPLE, OCHRE, 0.24),
            );
            s.quad(
                [0.36, 0.3, 0.84],
                [1.42, 0.3, 0.84],
                [1.42, 0.29, 0.2],
                [0.36, 0.29, 0.2],
                Cloth(RED, rgb(0x8E2A20), 0.2),
            );
            // A lyre on its stand and a drum.
            s.cap([0.72, 0.9, 0.19], [0.66, 0.9, 0.5], 0.018, Wood(GOLD, 2));
            s.cap([0.88, 0.9, 0.19], [0.94, 0.9, 0.5], 0.018, Wood(GOLD, 2));
            s.cap([0.62, 0.9, 0.48], [0.98, 0.9, 0.48], 0.014, Wood(CEDAR, 2));
            s.ell([0.8, 0.9, 0.23], [0.12, 0.04, 0.06], Wood(CEDAR, 0));
            s.cyl(1.2, 1.0, 0.19, 0.32, 0.1, Wood(RED, 2));
            s.cyl(1.2, 1.0, 0.32, 0.33, 0.1, Clay(WHITE));
            for i in 0..3 {
                s.bx([0.3 + i as f32 * 0.5, 1.7, 0.0], [0.65 + i as f32 * 0.5, 1.82, 0.1], Wood(CEDAR, 0));
            }
            flowers(s, 1.75, 0.35, RED, 14);
            palm(s, 1.75, 1.15, 1.0, 15);
        }
        "counting_house" => {
            ground(s, 2.0, SAND);
            block(s, [0.15, 0.15], [1.6, 1.3], 0.0, 0.68, Ashlar(rgb(0xE4D2AC), 0.14));
            block(s, [0.6, 0.15], [1.6, 0.85], 0.68, 1.18, Plaster(WHITE));
            s.bx([0.59, 0.84, 1.06], [1.61, 0.862, 1.13], Flat(BLUE));
            s.bx([1.59, 0.14, 1.06], [1.612, 0.86, 1.13], Flat(BLUE));
            door_l(s, 0.75, 1.3, 0.0, 0.28, 0.46, rgb(0x2F5C86));
            for x in [0.62, 1.16] {
                column(s, x, 1.42, 0.0, 0.56, 0.045);
            }
            s.bx([0.55, 1.28, 0.55], [1.23, 1.5, 0.62], Ashlar(WHITE, 0.3));
            win_l(s, 0.3, 1.3, 0.34);
            win_r(s, 1.6, 0.4, 0.34);
            win_r(s, 1.6, 0.85, 0.34);
            win_l(s, 0.95, 0.85, 0.86);
            win_r(s, 1.6, 0.4, 0.86);
            // The great scale that weighs the silver.
            s.cyl(1.72, 1.62, 0.0, 0.52, 0.02, Metal(rgb(0xB5803A)));
            s.cap([1.52, 1.62, 0.5], [1.92, 1.62, 0.5], 0.012, Metal(rgb(0xB5803A)));
            for x in [1.52, 1.92] {
                s.cap([x, 1.62, 0.5], [x, 1.62, 0.28], 0.004, Flat(STRAW));
                s.cone(x, 1.62, 0.25, 0.29, 0.03, 0.08, Metal(GOLD));
            }
            flowers(s, 0.3, 1.6, rgb(0xF0E0A0), 16);
        }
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
        "paving" => {
            s.bx([0.0, 0.0, 0.0], [1.0, 1.0, 0.03], Ashlar(WHITE, 0.24));
            if stage == 1 {
                s.cyl(0.5, 0.5, 0.03, 0.034, 0.3, Flat(TERRA));
                s.cyl(0.5, 0.5, 0.034, 0.037, 0.2, Flat(WHITE));
                s.cyl(0.5, 0.5, 0.037, 0.04, 0.09, Flat(BLUE));
            }
        }
        "statue" => {
            ground(s, 1.0, SAND);
            s.bx([0.1, 0.1, 0.0], [0.9, 0.9, 0.06], Ashlar(LIME, 0.2));
            s.bx([0.22, 0.28, 0.06], [0.78, 0.72, 0.3], Ashlar(WHITE, 0.24));
            let c = Rock(rgb(0xD8C49C));
            // A seated lion, looking down the street to the left.
            s.at(PI / 2.0, [0.5, 0.5, 0.3], 1.0, |s| {
                s.ell([-0.06, 0.0, 0.13], [0.17, 0.1, 0.12], c);
                s.ell([0.06, 0.0, 0.22], [0.1, 0.09, 0.17], c);
                s.ell([0.1, 0.0, 0.42], [0.12, 0.12, 0.13], Rock(rgb(0xC09A5C)));
                s.ell([0.17, 0.0, 0.42], [0.08, 0.075, 0.08], c);
                for y in [-0.06, 0.06] {
                    s.cap([0.14, y, 0.2], [0.17, y, 0.02], 0.032, c);
                    s.ell([0.2, y, 0.02], [0.05, 0.035, 0.025], c);
                    s.ell([0.08, y * 1.3, 0.52], [0.025; 3], c);
                }
            });
        }
        // A boundary post with the raised hand on it, and stones at the other
        // corners, so that it bars a road the same whichever way that runs.
        "gatepost" => {
            for (x, y) in [(0.13, 0.87), (0.87, 0.13), (0.87, 0.87)] {
                s.cone(x, y, 0.0, 0.2, 0.07, 0.06, Ashlar(LIME, 0.4));
                s.ell([x, y, 0.2], [0.062, 0.062, 0.05], Clay(RED));
            }
            let (x, y, k) = (0.17, 0.17, 0.13);
            s.bx([x - k - 0.04, y - k - 0.04, 0.0], [x + k + 0.04, y + k + 0.04, 0.1], Ashlar(LIME, 0.2));
            s.bx([x - k, y - k, 0.1], [x + k, y + k, 0.98], Rock(rgb(0xEFE2C4)));
            s.bx([x - k - 0.012, y - k - 0.012, 0.86], [x + k + 0.012, y + k + 0.012, 0.95], Plaster(RED));
            s.bx([x - k - 0.04, y - k - 0.04, 0.98], [x + k + 0.04, y + k + 0.04, 1.04], Ashlar(WHITE, 0.4));
            s.cone(x, y, 1.04, 1.24, 0.13, 0.01, Metal(GOLD));
            // A palm and five fingers on each of the two faces in view.
            for side in 0..2 {
                let at = |u: f32, z: f32| if side == 0 { [x + u, y + k, z] } else { [x + k, y - u, z] };
                let flat = |r: f32, h: f32| if side == 0 { [r, 0.014, h] } else { [0.014, r, h] };
                s.ell(at(0.0, 0.5), flat(0.062, 0.075), Clay(RED));
                for (u, h) in [(-0.045, 0.66), (-0.015, 0.7), (0.016, 0.69), (0.046, 0.64)] {
                    s.cap(at(u, 0.54), at(u * 1.25, h), 0.013, Clay(RED));
                }
                s.cap(at(0.05, 0.48), at(0.095, 0.56), 0.013, Clay(RED));
            }
        }
        "rubble" => {
            for i in 0..16 {
                let (x, y) = (0.15 + 0.7 * r(i, 60 + stage), 0.15 + 0.7 * r(i, 70 + stage));
                s.at(r(i, 80) * 6.0, [x, y, 0.0], 1.0, |s| {
                    let k = 0.05 + 0.08 * r(i, 90);
                    s.bx(
                        [-k, -k * 0.7, 0.0],
                        [k, k * 0.7, k * (0.8 + r(i, 95))],
                        if i % 3 == 0 { Mudbrick } else { Dirt(rgb(0x8E7B64)) },
                    );
                });
            }
            for i in 0..3 {
                s.cap(
                    [0.2 + 0.25 * i as f32, 0.2, 0.05],
                    [0.45 + 0.2 * i as f32, 0.8, 0.18],
                    0.025,
                    Flat(rgb(0x3A2C22)),
                );
            }
        }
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
