//! What makes a street beautiful: palms, pillars, a pool, a square.
use super::*;

pub(super) fn palms(s: &mut Scene, stage: usize) {
    ground(s, 1.0, rgb(0xB9A862));
    for i in 0..1 + stage % 3 {
        let (x, y) = [(0.4, 0.42), (0.68, 0.62), (0.3, 0.72)][i];
        palm(s, x, y, [1.25, 0.95, 0.75][i], 101 + stage * 5 + i);
    }
    bush(s, 0.7, 0.3, 0.55, LEAF, stage);
}

pub(super) fn pillar(s: &mut Scene) {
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
            s.quad([a[0], 0.42, a[2]], [b[0], 0.42, b[2]], [b[0], 0.58, b[2]], [a[0], 0.58, a[2]], Plaster(LIME));
        }
    }
    s.bx([0.26, 0.4, 1.23], [0.74, 0.6, 1.3], Ashlar(WHITE, 0.4));
    flowers(s, 0.22, 0.8, RED, 105);
}

pub(super) fn lone_sphinx(s: &mut Scene) {
    ground(s, 1.0, SAND);
    s.bx([0.08, 0.08, 0.0], [0.92, 0.92, 0.05], Ashlar(LIME, 0.2));
    s.bx([0.2, 0.14, 0.05], [0.8, 0.86, 0.27], Ashlar(WHITE, 0.24));
    s.bx([0.195, 0.855, 0.19], [0.805, 0.866, 0.23], Flat(BLUE));
    s.bx([0.795, 0.135, 0.19], [0.806, 0.866, 0.23], Flat(BLUE));
    s.at(PI / 2.0, [0.5, 0.48, 0.27], 1.25, |s| sphinx(s, Rock(rgb(0xE0CDA2)), BLUE));
}

pub(super) fn lotus_pool(s: &mut Scene) {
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

pub(super) fn pavilion(s: &mut Scene) {
    ground(s, 2.0, rgb(0x8E9A52));
    for i in 0..3 {
        let k = i as f32 * 0.08;
        s.bx([0.3 + k, 0.3 + k, i as f32 * 0.05], [1.7 - k, 1.7 - k, 0.05 + i as f32 * 0.05], Ashlar(WHITE, 0.24));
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

pub(super) fn stele(s: &mut Scene) {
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

/// Only the floor and its rim: people walk here, so nothing may stand up.
pub(super) fn square(s: &mut Scene) {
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

pub(super) fn altar(s: &mut Scene) {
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
