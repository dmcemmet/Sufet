//! Trees, bushes and rocks.
use super::*;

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
pub(super) fn shelf(s: &mut Scene, at: V, wide: f32, k: f32, salt: usize) {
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
pub(crate) const STONES: [V; 5] = [rgb(0xA8977E), rgb(0xB6A488), rgb(0x96866F), rgb(0xA39B8C), rgb(0xB59A74)];

/// One boulder with flat faces, which narrows upwards.
pub(crate) struct Stone {
    pub at: (f32, f32),
    pub wide: f32,
    pub tall: f32,
    /// How much of its width is left at the top: 0.1 is a peak and 0.8 a block.
    pub top: f32,
    pub salt: usize,
}

pub(crate) fn stone(s: &mut Scene, q: Stone, shade: V) {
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
pub(super) fn beds(s: &mut Scene, at: (f32, f32), wide: f32, tall: f32, n: usize, salt: usize, shade: V) {
    seams(s, at, wide, tall, n, salt, (shade, mul(shade, 0.87)));
}

/// Beds of two kinds of stone in turn.
pub(crate) fn seams(
    s: &mut Scene,
    at: (f32, f32),
    wide: f32,
    tall: f32,
    n: usize,
    salt: usize,
    (shade, other): (V, V),
) {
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
        let c = if b % 2 == 0 { shade } else { other };
        for i in 0..N {
            let j = (i + 1) % N;
            s.quad(low[i], low[j], top[j], top[i], Rock(c));
            s.push(Prim::Tri(top[i], top[j], [at.0 + dx * b as f32, at.1 + dy * b as f32, z1 + 0.015]), Rock(shade));
        }
    }
}

pub(super) fn scree(s: &mut Scene, n: usize, side: f32, salt: usize, shade: V) {
    for j in 0..n {
        let k = 0.03 + 0.06 * r(salt + j, 63).powi(2);
        let at = (side * (0.08 + 0.84 * r(salt + j, 61)), side * (0.08 + 0.84 * r(salt + j, 62)));
        stone(s, Stone { at, wide: k, tall: k * 1.1, top: 0.6, salt: salt + j }, shade);
    }
}

/// Grass and a bush that found some earth between the stones.
pub(crate) fn growth(s: &mut Scene, x: f32, y: f32, z: f32, bush: bool, salt: usize) {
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

pub const ROCKS: [(&str, usize); 4] = [("low", 15), ("mid", 15), ("peak", 10), ("great", 10)];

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
    match (kind, i % 5) {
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
        ("low", 2) => {
            // Flat slabs, half sunk in the turf.
            for (j, (x, y)) in [(0.3, 0.32), (0.68, 0.36), (0.36, 0.72), (0.74, 0.74)].into_iter().enumerate() {
                put(s, x + 0.08 * v(j), y, 0.17 + 0.07 * v(j + 5), 0.07 + 0.05 * v(j + 9), 0.85, j);
            }
            growth(s, 0.52, 0.54, 0.0, i == 7, salt);
        }
        ("low", 3) => {
            // Two standing stones.
            put(s, 0.36, 0.4 + 0.1 * v(1), 0.17, 0.42 + 0.14 * v(2), 0.5, 1);
            put(s, 0.66, 0.6, 0.14, 0.3 + 0.12 * v(3), 0.45, 2);
            scree(s, 9, 1.0, salt, c);
            growth(s, 0.34, 0.76, 0.0, i == 8, salt);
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
        ("mid", 2) => {
            // A row of teeth.
            for j in 0..4 {
                let t = j as f32 / 3.0;
                let tall = 0.34 + 0.34 * v(j + 1);
                put(s, 0.22 + 0.56 * t, 0.68 - 0.36 * t + 0.08 * v(j + 9), 0.22, tall, 0.32, j);
            }
            put(s, 0.74, 0.8, 0.15, 0.17, 0.5, 6);
            scree(s, 7, 1.0, salt, c);
        }
        ("mid", 3) => {
            // A flat top with room for a bush.
            put(s, 0.48, 0.46, 0.46, 0.4 + 0.16 * v(1), 0.84, 1);
            put(s, 0.76, 0.78, 0.17, 0.2, 0.55, 2);
            growth(s, 0.42, 0.42, 0.44 + 0.18 * v(1), true, salt);
        }
        ("mid", _) => {
            // A split rock.
            put(s, 0.32, 0.42, 0.36, 0.42 + 0.16 * v(1), 0.6, 1);
            put(s, 0.74, 0.52, 0.32, 0.32 + 0.16 * v(2), 0.65, 2);
            put(s, 0.5, 0.84, 0.17, 0.2, 0.5, 3);
            growth(s, 0.52, 0.62, 0.1, i.is_multiple_of(2), salt);
        }
        ("peak", 0) => {
            beds(s, (0.5, 0.48), 0.6, 0.95 + 0.3 * v(1), 7, salt, c);
            put(s, 0.8, 0.8, 0.2, 0.26, 0.45, 2);
        }
        ("peak", 1) => {
            // Twin horns.
            put(s, 0.34, 0.44, 0.38, 0.9 + 0.25 * v(1), 0.22, 1);
            put(s, 0.72, 0.42, 0.34, 0.65 + 0.25 * v(2), 0.26, 2);
            put(s, 0.52, 0.78, 0.26, 0.36, 0.45, 3);
        }
        ("peak", 2) => {
            // A tower with a ledge.
            put(s, 0.44, 0.42, 0.42, 0.95 + 0.2 * v(1), 0.62, 1);
            put(s, 0.66, 0.68, 0.32, 0.5 + 0.15 * v(2), 0.7, 2);
            growth(s, 0.7, 0.72, 0.56 + 0.17 * v(2), i > 4, salt);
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
        (_, 2) => {
            // A tableland with a fallen edge.
            put(s, 0.84, 0.86, 0.9, 0.7 + 0.2 * v(1), 0.82, 1);
            put(s, 0.7, 0.66, 0.5, 1.0 + 0.2 * v(2), 0.76, 2);
            put(s, 1.62, 1.3, 0.28, 0.32, 0.5, 3);
            put(s, 1.2, 1.7, 0.24, 0.26, 0.5, 4);
            growth(s, 1.2, 1.1, 0.74 + 0.22 * v(1), true, salt);
            scree(s, 9, 2.0, salt, c);
        }
        (_, 3) => {
            // A ridge that falls from one end to the other.
            for j in 0..5 {
                let t = j as f32 / 4.0;
                let at = (0.4 + 1.15 * t, 0.62 + 0.5 * t + 0.2 * v(j));
                put(s, at.0, at.1, 0.5 - 0.16 * t, 1.25 - 0.75 * t + 0.15 * v(j + 7), 0.34, j);
            }
            put(s, 0.6, 1.5, 0.32, 0.4, 0.5, 6);
            growth(s, 1.1, 1.62, 0.0, true, salt);
            scree(s, 10, 2.0, salt, c);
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
