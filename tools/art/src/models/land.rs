//! Water, farms, the quay and the clay pit.
use super::*;

pub(super) fn well(s: &mut Scene) {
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

pub(super) fn cistern(s: &mut Scene, stage: usize) {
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

pub(super) fn fountain(s: &mut Scene) {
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

pub(super) fn fishing_quay(s: &mut Scene) {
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

pub(super) fn barley_farm(s: &mut Scene, stage: usize) {
    grain_field(s, stage, 1.0, rgb(0xE0B650));
}
/// A field from the seed to the harvest, with grain of some height and colour.
pub(super) fn grain_field(s: &mut Scene, stage: usize, tall: f32, gold: V) {
    ground(s, 3.0, rgb(0x9A7444));
    let ripe = stage as f32 / 4.0;
    s.bx([0.08, 0.08, 0.0], [2.92, 2.92, 0.02], Field(ripe));
    // The farmhouse stands in the far corner.
    block(s, [0.15, 0.15], [0.95, 0.85], 0.0, 0.45, Mudbrick);
    door_l(s, 0.45, 0.85, 0.0, 0.18, 0.32, DARKWOOD);
    win_r(s, 0.95, 0.4, 0.2);
    let c = mix(rgb(0x7FA23C), gold, ((ripe - 0.4) * 1.8).clamp(0.0, 1.0));
    let h = (0.05 + 0.2 * ripe) * tall;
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

pub(super) fn olive_grove(s: &mut Scene) {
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

pub(super) fn goat_fold(s: &mut Scene) {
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

/// A hole dug in steps into bands of clay, with water standing at the bottom.
/// The ground round it is part of the model, and hides the near walls.
pub(super) fn clay_pit(s: &mut Scene) {
    const N: usize = 28;
    let (bare, wet) = (rgb(0xB88058), rgb(0x7C452B));
    let bands = [rgb(0x9C6A44), rgb(0xB9693F), rgb(0x8F4A2E)];
    // An uneven outline: how far from the middle it runs, by step.
    let edge = |i: usize, wide: f32, salt: usize| -> [f32; 2] {
        let a = (i % N) as f32 / N as f32 * 2.0 * PI;
        let k = wide * (1.0 + 0.07 * (a * 2.0 + 0.6).sin() + 0.05 * (a * 3.0 + 2.0).cos());
        let k = k + 0.035 * (r(i % N, salt) - 0.5);
        [0.93 + a.cos() * k * 1.08, 0.93 + a.sin() * k]
    };
    let at = |p: [f32; 2], z: f32| [p[0], p[1], z];
    // Each step: how wide it is, its floor, and the band of clay in its wall.
    let steps = [(0.66, 0.0), (0.52, -0.15), (0.37, -0.29), (0.25, -0.4)];
    for i in 0..N {
        let j = i + 1;
        let out = |i: usize| at(edge(i, 0.93 + 0.1 * r(i % N, 41), 42), 0.0);
        let (p, q) = (edge(i, steps[0].0, 1), edge(j, steps[0].0, 1));
        s.quad(out(i), out(j), at(q, 0.004), at(p, 0.004), Dirt(bare));
        for k in 0..3 {
            let ((wide, top), (next, floor)) = (steps[k], steps[k + 1]);
            let (p, q) = (edge(i, wide, 1 + k), edge(j, wide, 1 + k));
            // The wall leans in a little; the step below it is trodden flat.
            let (a, b) = (edge(i, wide - 0.035, 1 + k), edge(j, wide - 0.035, 1 + k));
            s.quad(at(p, top), at(q, top), at(b, floor), at(a, floor), Dirt(bands[k]));
            let (c, d) = (edge(i, next, 2 + k), edge(j, next, 2 + k));
            s.quad(
                at(a, floor),
                at(b, floor),
                at(d, floor),
                at(c, floor),
                Dirt(mix(bare, wet, 0.25 + 0.25 * k as f32)),
            );
        }
        let (p, q) = (edge(i, 0.26, 4), edge(j, 0.26, 4));
        s.quad(at(p, -0.4), at(q, -0.4), [0.93, 0.93, -0.4], [0.93, 0.93, -0.4], Dirt(wet));
    }
    s.ell([0.84, 0.88, -0.4], [0.15, 0.1, 0.01], Flat(rgb(0x7E8A7A)));
    // Lumps that broke off, on the steps and along the rim.
    for i in 0..22 {
        let ring = [(0.46, -0.15), (0.32, -0.3), (0.74, 0.0)][i % 3];
        let p = edge((i * 11) % N, ring.0 + 0.04 * r(i, 5), 6);
        let k = 0.016 + 0.02 * r(i, 7);
        s.ell(at(p, ring.1 + k * 0.2), [k * 1.3, k, k * 0.6], Rock(mix(bands[1], bare, r(i, 8))));
    }
    // What was dug lies heaped behind, and cut blocks wait in front.
    let bank = |t: f32, salt: usize| {
        // High in the middle, running out at its ends: how high, and how wide.
        let k = (t * PI).sin().max(0.0).sqrt();
        (0.17 * k * (0.75 + 0.5 * r((t * 16.0) as usize, salt)), 0.05 + 0.1 * k)
    };
    for i in 0..16 {
        for side in 0..2 {
            let line = |i: usize, across: f32| -> V {
                let t = i as f32 / 16.0;
                let (up, wide) = bank(t, 21 + side);
                let along = 0.1 + 1.3 * t;
                let off = 0.17 + across * wide + 0.03 * (r(i, 23 + side) - 0.5);
                let z = up * (1.0 - across * across);
                if side == 0 { [off, along, z] } else { [along, off, z] }
            };
            for j in 0..6 {
                let (a, b) = (j as f32 / 3.0 - 1.0, (j + 1) as f32 / 3.0 - 1.0);
                let c = Dirt(mix(bare, bands[2], 0.1 + 0.25 * r(i * 6 + j, 24)));
                s.quad(line(i, a), line(i + 1, a), line(i + 1, b), line(i, b), c);
            }
        }
    }
    for i in 0..26 {
        let (t, o) = (0.1 + 0.8 * r(i, 25), 0.17 + 0.2 * (r(i, 26) - 0.5));
        let (x, y) = if i % 2 == 0 { (o, 0.1 + 1.3 * t) } else { (0.1 + 1.3 * t, o) };
        let up = bank(t, 21 + i % 2).0 * (1.0 - ((o - 0.17) * 8.0).powi(2)).max(0.0);
        let k = 0.018 + 0.022 * r(i, 27);
        s.ell([x, y, up], [k * 1.3, k * 1.1, k * 0.8], Dirt(mix(bands[1], bare, r(i, 28))));
    }
    for dx in [0.0, 0.11] {
        s.cap([0.48 + dx, 0.5, 0.1], [0.62 + dx, 0.68, -0.29], 0.013, Wood(CEDAR, 2));
    }
    for i in 0..5 {
        let t = 0.12 + 0.19 * i as f32;
        let (x, y, z) = (0.48 + 0.14 * t, 0.5 + 0.18 * t, 0.1 - 0.39 * t);
        s.cap([x, y, z], [x + 0.11, y, z], 0.009, Wood(CEDAR, 0));
    }
    s.cap([0.5, 0.86, -0.3], [0.36, 0.76, 0.12], 0.014, Wood(CEDAR, 2));
    s.bx([1.18, 1.62, 0.0], [1.86, 1.9, 0.03], Wood(rgb(0xA98B66), 0));
    for i in 0..11 {
        let (a, b, c) = ((i % 4) as f32, (i / 4 % 2) as f32, (i / 8) as f32);
        let (x, y, z) = (1.23 + a * 0.155 + c * 0.07, 1.65 + b * 0.12 + c * 0.05, 0.03 + c * 0.085);
        s.bx([x, y, z], [x + 0.135, y + 0.1, z + 0.08], Clay(mix(bands[1], bands[2], 0.6 * r(i, 14))));
    }
    s.bx([1.5, 0.12, 0.0], [1.9, 0.5, 0.03], Wood(rgb(0xA98B66), 0));
    canopy(s, [1.45, 0.1], [1.92, 0.56], 0.5, 0.06, rgb(0xC9A15A), WHITE);
    basket(s, 1.6, 0.3, 0.03, bands[1]);
    basket(s, 1.78, 0.36, 0.03, bands[1]);
    basket(s, 1.72, 1.2, 0.0, bands[1]);
    basket(s, 1.62, 1.36, 0.0, bands[1]);
}
