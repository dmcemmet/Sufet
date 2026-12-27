//! Fields, gardens and orchards, and the lodge of the hunters.
use super::*;

/// Wheat stands taller than barley, and is redder when it is ripe.
pub(super) fn wheat_field(s: &mut Scene, stage: usize) {
    grain_field(s, stage, 1.3, rgb(0xD99A3C));
    // Sheaves by the farmhouse when it has been cut.
    if stage == 0 {
        for i in 0..5 {
            let (x, y) = (1.3 + 0.32 * (i % 3) as f32, 0.5 + 0.35 * (i / 3) as f32);
            s.cone(x, y, 0.0, 0.2, 0.09, 0.035, Reed(rgb(0xD9A84C), 2));
            s.cone(x, y, 0.2, 0.32, 0.035, 0.09, Reed(rgb(0xE2BC5E), 2));
        }
    }
}

/// Flax is thin and upright. It is blue for as long as it flowers, and is pulled up
/// by the roots when it turns yellow.
pub(super) fn flax_field(s: &mut Scene, stage: usize) {
    grain_field(s, stage, 1.15, rgb(0xC2B25A));
    if stage == 3 {
        for i in 0..620 {
            let (x, y) = (0.16 + 2.7 * r(i, 11), 0.16 + 2.7 * r(i, 12));
            if x < 1.08 && y < 1.02 {
                continue;
            }
            let c = [rgb(0x6E93DC), rgb(0x86A6E8), rgb(0x5A7CCB)][i % 3];
            s.ell([x, y, 0.23 + 0.05 * r(i, 13)], [0.026, 0.026, 0.017], Clay(c));
        }
    }
    if stage == 0 {
        // Bundles set up to dry, and others that soak in a pond until the stalks are soft.
        for i in 0..8 {
            let (x, y) = (1.3 + 0.36 * (i % 4) as f32, 0.45 + 0.42 * (i / 4) as f32);
            for d in [-1.0f32, 1.0] {
                s.cap([x + 0.1 * d, y, 0.0], [x - 0.02 * d, y, 0.27], 0.04, Reed(rgb(0xCFC07A), 2));
            }
        }
        s.cyl(2.2, 2.2, 0.0, 0.03, 0.5, Dirt(EARTH));
        s.cyl(2.2, 2.2, 0.02, 0.035, 0.44, Flat(rgb(0x5E8A84)));
        for i in 0..5 {
            let y = 1.95 + 0.12 * i as f32;
            s.cap([2.02, y, 0.045], [2.4, y, 0.045], 0.03, Reed(rgb(0xA8A05E), 0));
        }
    }
}

pub(super) fn vegetable_garden(s: &mut Scene) {
    ground(s, 2.0, rgb(0x8A6A42));
    for bed in 0..5 {
        let y = 0.32 + bed as f32 * 0.35;
        let from = if bed < 2 { 0.95 } else { 0.18 };
        s.bx([from, y - 0.11, 0.0], [1.85, y + 0.11, 0.035], Dirt(rgb(0x5E4228)));
        let mut x = from + 0.1;
        let mut i = bed * 20;
        while x < 1.8 {
            let d = (r(i, 3) - 0.5) * 0.03;
            match bed {
                // Leeks, lentils, cucumbers, onions, lettuce.
                0 => {
                    s.cap([x, y + d, 0.03], [x, y + d, 0.1], 0.012, Clay(WHITE));
                    s.cone(x, y + d, 0.09, 0.22, 0.012, 0.034, Leaf(rgb(0x4E7F56)));
                }
                1 => bush(s, x, y + d, 0.5, rgb(0x7B9A48), i),
                2 => {
                    s.ell([x, y + d, 0.055], [0.065, 0.075, 0.03], Leaf(rgb(0x5E8A3A)));
                    s.cap([x - 0.03, y + 0.05, 0.075], [x + 0.045, y + 0.065, 0.07], 0.017, Clay(rgb(0x7FA83C)));
                }
                3 => {
                    s.ell([x, y + d, 0.045], [0.026, 0.026, 0.026], Clay(rgb(0xB5657A)));
                    for t in [-0.02, 0.0, 0.02] {
                        s.cap([x, y + d, 0.06], [x + t, y + d + t, 0.17], 0.006, Leaf(rgb(0x6FA04A)));
                    }
                }
                _ => {
                    s.ell([x, y + d, 0.06], [0.05, 0.05, 0.035], Leaf(rgb(0x9ABF52)));
                    s.ell([x, y + d, 0.08], [0.028, 0.028, 0.025], Leaf(rgb(0xB9D26E)));
                }
            }
            x += [0.085, 0.14, 0.16, 0.09, 0.13][bed];
            i += 1;
        }
    }
    block(s, [0.14, 0.14], [0.78, 0.74], 0.0, 0.42, Mudbrick);
    door_l(s, 0.36, 0.74, 0.0, 0.18, 0.3, DARKWOOD);
    // A sweep that lifts water from a pit.
    s.cyl(0.86, 0.9, 0.0, 0.42, 0.022, Bark);
    s.cap([0.62, 1.0, 0.26], [1.15, 0.78, 0.6], 0.014, Wood(CEDAR, 2));
    s.ell([0.62, 1.0, 0.25], [0.05, 0.05, 0.045], Clay(EARTH));
    basket(s, 0.3, 0.9, 0.0, rgb(0xB5657A));
}

fn orchard(s: &mut Scene, soil: u32, tree: impl Fn(&mut Scene, f32, f32, usize)) {
    ground(s, 3.0, rgb(soil));
    for i in 0..9usize {
        let (a, b) = (i % 3, i / 3);
        if i > 0 {
            tree(s, 0.5 + a as f32 + (r(a, b) - 0.5) * 0.15, 0.5 + b as f32 + (r(b, a + 5) - 0.5) * 0.15, i);
        }
    }
    block(s, [0.15, 0.15], [0.85, 0.8], 0.0, 0.42, Mudbrick);
    door_l(s, 0.4, 0.8, 0.0, 0.18, 0.3, DARKWOOD);
}

pub(super) fn fig_orchard(s: &mut Scene, ripe: bool) {
    orchard(s, 0xA88A54, |s, x, y, i| {
        // Several grey stems from the ground, and broad leaves in a low round head.
        for j in 0..4 {
            let a = j as f32 * 1.6 + i as f32;
            s.cap([x, y, 0.0], [x + 0.15 * a.cos(), y + 0.15 * a.sin(), 0.3], 0.028, Wood(rgb(0xA9A092), 2));
        }
        for j in 0..17 {
            let (a, d) = (j as f32 * 2.4, 0.3 * (j as f32 / 17.0).sqrt());
            let z = 0.46 - d * 0.55 + 0.05 * r(i * 9, j);
            let c = if j % 3 == 0 { rgb(0x6E9444) } else { rgb(0x537A36) };
            s.ell([x + d * a.cos(), y + d * a.sin(), z], [0.105, 0.105, 0.065], Leaf(c));
        }
        for j in 0..if ripe { 14 } else { 0 } {
            let a = j as f32 * 0.45 + 0.2;
            let d = 0.24 + 0.1 * r(i, j);
            s.ell([x + d * a.cos(), y + d * a.sin(), 0.32 + 0.12 * r(j, i)], [0.026, 0.026, 0.03], Clay(rgb(0x5B2F5E)));
        }
    });
    if ripe {
        // Figs drying on mats.
        s.bx([0.95, 1.02, 0.0], [1.5, 1.3, 0.02], Reed(STRAW, 0));
        for i in 0..18 {
            let (x, y) = (1.0 + (i % 6) as f32 * 0.085, 1.07 + (i / 6) as f32 * 0.08);
            s.ell([x, y, 0.03], [0.026, 0.026, 0.018], Clay(rgb(0x6A3E5A)));
        }
    }
    basket(s, 1.05, 0.95, 0.0, rgb(0x5B2F5E));
}

pub(super) fn vineyard(s: &mut Scene, ripe: bool) {
    ground(s, 3.0, rgb(0xB0905C));
    for row in 0..7 {
        let y = 0.3 + row as f32 * 0.4;
        let from = if y < 1.1 { 1.15 } else { 0.2 };
        let n = ((2.8 - from) / 0.32) as usize;
        s.cap([from, y, 0.34], [from + n as f32 * 0.32, y, 0.34], 0.008, Wood(CEDAR, 2));
        for i in 0..=n {
            let x = from + i as f32 * 0.32;
            let k = row * 20 + i;
            s.cyl(x, y, 0.0, 0.38, 0.013, Wood(CEDAR, 2));
            s.cap([x + 0.05, y, 0.0], [x + 0.02, y, 0.26], 0.02, Bark);
            if i == n {
                continue;
            }
            for j in 0..6 {
                let (dx, z) = (0.055 * j as f32, 0.24 + 0.16 * r(k, j));
                let c = if ripe && (k + j) % 4 == 0 { rgb(0xA8913A) } else { [rgb(0x6F9440), rgb(0x86A84C)][j % 2] };
                s.ell([x + dx, y + 0.07 * (r(k, j + 9) - 0.5), z], [0.06, 0.055, 0.05], Leaf(c));
            }
            for j in 0..if ripe { 3 } else { 0 } {
                let (gx, gz) = (x + 0.06 + 0.1 * j as f32, 0.2 + 0.05 * r(k, j + 20));
                for (dz, w) in [(0.0, 0.03), (-0.03, 0.024), (-0.055, 0.015)] {
                    s.ell([gx, y + 0.07, gz + dz], [w, w * 0.9, 0.022], Clay(rgb(0x5A2A6A)));
                }
            }
        }
    }
    block(s, [0.15, 0.15], [0.95, 0.85], 0.0, 0.42, Mudbrick);
    door_l(s, 0.45, 0.85, 0.0, 0.18, 0.3, DARKWOOD);
    basket(s, 0.3, 1.0, 0.0, rgb(0x5A2A6A));
    basket(s, 0.78, 0.98, 0.0, rgb(0x5A2A6A));
}

pub(super) fn date_grove(s: &mut Scene, ripe: bool) {
    orchard(s, 0xB89C62, |s, x, y, i| {
        let tall = 1.05 + 0.3 * r(i, 2);
        palm(s, x, y, tall, i);
        let lean = (r(i, 3) - 0.5) * 0.22;
        for j in 0..if ripe { 6 } else { 0 } {
            let a = j as f32 * 1.05 + 0.4;
            let (cx, cy) = (x + lean + 0.1 * a.cos(), y + lean * 0.6 + 0.1 * a.sin());
            for (dz, w) in [(-0.05, 0.03), (-0.1, 0.042), (-0.15, 0.03)] {
                s.ell([cx, cy, tall + dz], [w, w, 0.035], Clay([rgb(0xB5622A), rgb(0x8A4420)][j % 2]));
            }
        }
    });
    // A ditch brings water to the feet of the palms.
    s.bx([1.0, 0.98, 0.0], [2.95, 1.06, 0.012], Flat(rgb(0x5E9AA0)));
    s.bx([0.05, 1.96, 0.0], [2.95, 2.04, 0.012], Flat(rgb(0x5E9AA0)));
    basket(s, 1.02, 0.86, 0.0, rgb(0x8A4420));
}

pub(super) fn hunters_lodge(s: &mut Scene) {
    ground(s, 2.0, rgb(0xA08656));
    block(s, [0.12, 0.12], [1.0, 0.86], 0.0, 0.46, Wood(rgb(0x8E6540), 2));
    door_l(s, 0.42, 0.86, 0.0, 0.22, 0.34, DARKWOOD);
    // Horns over the door.
    for d in [-1.0f32, 1.0] {
        s.cap([0.53, 0.9, 0.43], [0.53 + d * 0.09, 0.93, 0.5], 0.012, Clay(rgb(0xE0D2B0)));
        s.cap([0.53 + d * 0.09, 0.93, 0.5], [0.53 + d * 0.07, 0.93, 0.6], 0.009, Clay(rgb(0xE0D2B0)));
    }
    // Hides stretched in frames.
    for (i, (x, y)) in [(1.3, 0.3), (1.3, 0.85)].into_iter().enumerate() {
        for dy in [0.0, 0.42] {
            s.cap([x, y + dy, 0.0], [x, y + dy, 0.52], 0.016, Wood(CEDAR, 2));
        }
        for z in [0.08, 0.5] {
            s.cap([x, y, z], [x, y + 0.42, z], 0.013, Wood(CEDAR, 2));
        }
        let c = Hair([rgb(0xC08A50), rgb(0x6E5442)][i]);
        s.soft(
            crate::soft::Soft::new(0.03)
                .rod([x, y + 0.21, 0.16], [x, y + 0.21, 0.42], 0.1, 0.09)
                .rod([x, y + 0.1, 0.14], [x, y + 0.32, 0.43], 0.04, 0.035)
                .rod([x, y + 0.32, 0.14], [x, y + 0.1, 0.43], 0.04, 0.035),
            c,
        );
    }
    // Joints of meat smoking over a fire.
    for x in [0.35, 1.05] {
        s.cap([x, 1.35, 0.0], [x, 1.55, 0.44], 0.015, Wood(CEDAR, 2));
        s.cap([x, 1.75, 0.0], [x, 1.55, 0.44], 0.015, Wood(CEDAR, 2));
    }
    s.cap([0.3, 1.55, 0.43], [1.1, 1.55, 0.43], 0.014, Wood(CEDAR, 2));
    for i in 0..4 {
        let x = 0.44 + 0.17 * i as f32;
        s.cap([x, 1.55, 0.42], [x, 1.55, 0.36], 0.005, Flat(STRAW));
        s.ell([x, 1.55, 0.29], [0.042, 0.035, 0.07], Clay([rgb(0x9A3E30), rgb(0xB05A44)][i % 2]));
        s.cap([x, 1.55, 0.23], [x, 1.55, 0.18], 0.01, Clay(WHITE));
    }
    for i in 0..7 {
        let a = i as f32 * 0.9;
        s.ell([0.7 + 0.13 * a.cos(), 1.55 + 0.13 * a.sin(), 0.02], [0.04, 0.035, 0.03], Rock(rgb(0x8E8A86)));
    }
    s.ell([0.7, 1.55, 0.02], [0.08, 0.08, 0.03], Glow(rgb(0xE8792A)));
    // Bows and arrows by the wall.
    for i in 0..3 {
        let x = 1.1 + 0.07 * i as f32;
        s.cap([x, 0.2, 0.0], [x - 0.08, 0.2, 0.44], 0.009, Wood(DARKWOOD, 2));
    }
    basket(s, 1.55, 1.6, 0.0, rgb(0xB05A44));
    basket(s, 1.7, 1.42, 0.0, rgb(0xB05A44));
}
