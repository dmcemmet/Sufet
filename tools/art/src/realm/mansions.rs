//! The houses of the great.
use super::*;

/// A great house or palace wall with buttresses and a high painted frieze.
pub(super) fn mansion(s: &mut Scene, a: [f32; 2], b: [f32; 2], z0: f32, z1: f32, wall: Mat, paint: V) {
    block(s, a, b, z0, z1, wall);
    band(s, a, b, z1 - 0.2, 0.06, paint);
}

pub(super) fn great_house(s: &mut Scene) {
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
        canopy(s, [x, 0.2], [x + 0.55, 1.0], 1.08, 0.03, RED, WHITE);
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
        canopy(s, sail, [2.8, 0.95], h1 + 0.42, 0.03, paint, WHITE);
    } else if rank < 2 {
        canopy(s, [0.2, 1.2], [0.95, 2.0], h1 + 0.42, 0.03, paint, WHITE);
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
