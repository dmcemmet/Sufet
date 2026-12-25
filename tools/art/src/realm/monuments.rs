//! The great works, from the cleared ground to the last stone.
use super::*;

/// A king's tomb: a shaft in the rock, and over it a tower like the ones that
/// still stand at Amrit, with lions round its foot. Stages: a marked rock, the
/// shaft with its coffin, half the tower, finished.
pub(super) fn royal_tomb(s: &mut Scene, stage: usize) {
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

pub(super) fn sphinx_small(s: &mut Scene, x: f32, y: f32, z: f32) {
    s.at(PI / 4.0, [x, y, z], 0.55, |s| sphinx(s, Rock(rgb(0xE0CDA2)), BLUE));
}

/// Builders' timber and stone, for works that are not finished.
pub(super) fn site(s: &mut Scene, n: f32, side: f32) {
    for i in 0..5 {
        let (x, y) = (n - 0.45 - (i % 2) as f32 * 0.34, side + (i / 2) as f32 * 0.3);
        s.bx([x - 0.14, y - 0.11, 0.1], [x + 0.14, y + 0.11, 0.27], Ashlar(LIME, 0.5));
    }
    s.cap([n - 0.7, side + 1.0, 0.1], [n - 0.5, side + 1.2, 1.35], 0.03, Wood(CEDAR, 2));
    s.cap([n - 0.25, side + 1.05, 0.1], [n - 0.5, side + 1.2, 1.35], 0.03, Wood(CEDAR, 2));
    s.cap([n - 0.5, side + 1.2, 1.33], [n - 0.45, side + 1.3, 0.4], 0.008, Flat(STRAW));
}

pub(super) fn scaffold(s: &mut Scene, a: [f32; 2], b: [f32; 2], z: f32) {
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
pub(super) fn great_temple(s: &mut Scene, melqart: bool, stage: usize) {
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
        // The spring comes out of the rock behind, and a channel leads it to the basin.
        spring(s, 4.42, 0.55, 0.1, 1.0);
        channel(s, 4.42, [0.75, 3.62], 0.1, 0.075);
        s.bx([4.27, 2.1, 0.1], [4.57, 2.34, 0.17], Ashlar(WHITE, 0.3));
        basin(s, [3.3, 3.62], [4.74, 4.7], 0.1);
        // The empty throne of Astarte between two sphinxes, at the foot of the wall.
        s.bx([3.42, 3.58, 0.1], [4.12, 3.86, 0.2], Ashlar(WHITE, 0.3));
        s.bx([3.62, 3.6, 0.2], [3.92, 3.82, 0.4], Rock(rgb(0xB9AE9C)));
        s.bx([3.62, 3.6, 0.4], [3.92, 3.66, 0.68], Rock(rgb(0xB9AE9C)));
        for x in [3.52, 4.02] {
            s.at(PI / 2.0, [x, 3.74, 0.2], 0.5, |s| sphinx(s, Rock(rgb(0xE0CDA2)), rgb(0x3F8A6B)));
        }
        for (i, (x, y)) in [(4.2, 1.2), (4.68, 1.6), (4.2, 1.85), (4.68, 2.7), (4.2, 3.1)].into_iter().enumerate() {
            bush(s, x, y, 0.75, if i % 2 == 0 { LEAF } else { rgb(0x8AA35A) }, 160 + i);
        }
        for i in 0..4 {
            flowers(s, 4.66, 2.0 + i as f32 * 0.36, [WHITE, RED][i % 2], 170 + i);
        }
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

/// Broken rock with water falling out of it in a thin sheet.
pub(super) fn spring(s: &mut Scene, x: f32, y: f32, z: f32, k: f32) {
    s.at(0.0, [x, y, z], k, |s| {
        for (i, (at, wide, tall)) in [
            ((0.0, -0.22), 0.3, 0.62),
            ((-0.2, -0.06), 0.2, 0.36),
            ((0.22, -0.04), 0.19, 0.3),
            ((0.33, 0.12), 0.09, 0.1),
        ]
        .into_iter()
        .enumerate()
        {
            let shade = [rgb(0xB3A588), rgb(0xA39678), rgb(0xBDB196)][i % 3];
            stone(s, Stone { at, wide, tall, top: 0.5, salt: 31 + i }, shade);
        }
        // Over a ledge, and down.
        s.quad([-0.05, -0.02, 0.34], [0.05, -0.02, 0.34], [0.05, 0.08, 0.31], [-0.05, 0.08, 0.31], Water);
        s.quad([-0.05, 0.08, 0.31], [0.05, 0.08, 0.31], [0.065, 0.14, 0.03], [-0.065, 0.14, 0.03], Water);
        s.bx([-0.075, -0.1, 0.1], [0.075, 0.075, 0.3], Rock(rgb(0x8F8268)));
        for (i, x) in [-0.05, 0.0, 0.05].into_iter().enumerate() {
            s.ell([x, 0.15, 0.03], [0.03, 0.022, 0.018 + 0.004 * i as f32], Clay(rgb(0xD6EEF0)));
        }
    });
}
/// A narrow channel between two rows of stone, along y.
pub(super) fn channel(s: &mut Scene, x: f32, y: [f32; 2], z: f32, half: f32) {
    s.bx([x - half - 0.05, y[0], z - 0.05], [x + half + 0.05, y[1], z + 0.035], Ashlar(LIME, 0.2));
    s.bx([x - half, y[0] - 0.02, z], [x + half, y[1] + 0.05, z + 0.04], Water);
}
/// A low basin with a paved rim, and steps by which the sick go down.
pub(super) fn basin(s: &mut Scene, a: [f32; 2], b: [f32; 2], z: f32) {
    let rim = 0.12;
    s.bx([a[0], a[1], z - 0.05], [b[0], b[1], z + 0.02], Ashlar(LIME, 0.2));
    for (p, q) in [
        ([a[0], a[1]], [b[0], a[1] + rim]),
        ([a[0], b[1] - rim], [b[0], b[1]]),
        ([a[0], a[1]], [a[0] + rim, b[1]]),
        ([b[0] - rim, a[1]], [b[0], b[1]]),
    ] {
        s.bx([p[0], p[1], z], [q[0], q[1], z + 0.075], Ashlar(LIME, 0.2));
    }
    s.bx([a[0] + rim, a[1] + rim, z], [b[0] - rim, b[1] - rim, z + 0.03], Water);
    let (w, y) = ((b[0] - a[0]) * 0.22, (a[1] + b[1]) / 2.0);
    for i in 0..2 {
        let d = 0.09 * (i + 1) as f32;
        s.bx([a[0] + rim, y - w, z], [a[0] + rim + d, y + w, z + 0.075 - 0.02 * i as f32], Ashlar(WHITE, 0.3));
    }
}

/// Four by four. Stages: marked ground, walls, roofs, finished.
pub(super) fn palace(s: &mut Scene, stage: usize) {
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
    canopy(s, [1.6, 0.35], [2.7, 1.0], 1.88, 0.03, PURPLE, WHITE);
    for i in 0..4 {
        flowers(s, 1.55, 2.2 + i as f32 * 0.25, [RED, OCHRE][i % 2], 170 + i);
    }
}

/// Three by three, half in the sea. Stages: stakes, rubble, courses, finished.
pub(super) fn mole(s: &mut Scene, stage: usize) {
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
