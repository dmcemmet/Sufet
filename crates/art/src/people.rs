//! Walkers, animals and ships. Each faces +x in its own space and is turned.
use crate::models::*;
use crate::trace::{Mat::*, *};
use std::f32::consts::PI;

const SKIN: V = rgb(0xB9784E);
const HAIR: V = rgb(0x2A1C14);

struct Kit {
    robe: V,
    trim: V,
    /// Hem height: low is a long robe.
    hem: f32,
    woman: bool,
    cap: Option<V>,
    beard: bool,
}

fn kit(kind: &str) -> Kit {
    let k = |robe, trim, hem, woman, cap, beard| Kit { robe, trim, hem, woman, cap, beard };
    match kind {
        "settler" | "homeless" => k(rgb(0xB99B6B), rgb(0x8B5E3C), 0.2, false, None, true),
        "emigrant" => k(rgb(0x8E7E66), rgb(0x5E4A38), 0.2, false, None, true),
        "water_carrier" => k(rgb(0x4F8FB0), WHITE, 0.05, true, None, false),
        "priest" => k(WHITE, PURPLE, 0.03, true, Some(GOLD), false),
        "healer" => k(rgb(0x4C9A78), WHITE, 0.08, false, Some(WHITE), true),
        "musician" => k(OCHRE, PURPLE, 0.17, false, None, false),
        "watchman" => k(RED, rgb(0x7A4A22), 0.21, false, Some(rgb(0xC08A3A)), true),
        "mason" => k(rgb(0xC9A872), rgb(0x6E4A2C), 0.22, false, None, true),
        "tax_clerk" => k(BLUE, WHITE, 0.05, false, Some(RED), true),
        "seller" => k(TERRA, OCHRE, 0.05, true, None, false),
        "buyer" => k(rgb(0x9B6A3C), OCHRE, 0.2, false, Some(RED), true),
        "cart" => k(rgb(0xD8C7A0), RED, 0.22, false, None, true),
        "porter" => k(rgb(0x7B8C5A), WHITE, 0.22, false, None, true),
        "scribe" => k(WHITE, BLUE, 0.04, false, Some(BLUE), true),
        "athlete" => k(rgb(0xB9784E), WHITE, 0.24, false, None, false),
        "host" => k(PURPLE, GOLD, 0.05, false, Some(OCHRE), true),
        "woodcutter" => k(rgb(0x7E8A4A), rgb(0x5E3C24), 0.21, false, None, true),
        "spearman" => k(WHITE, PURPLE, 0.2, false, Some(rgb(0xB87A34)), true),
        "archer" => k(OCHRE, BLUE, 0.2, false, Some(WHITE), true),
        "raider" => k(rgb(0x7A3226), rgb(0x2E2620), 0.19, false, Some(rgb(0x3A322C)), true),
        _ => k(rgb(0x4A4038), rgb(0x2E2620), 0.2, false, Some(rgb(0x3A322C)), false),
    }
}

/// One person, walking. `phase` runs 0..1 over a stride of two steps.
pub fn person(s: &mut Scene, kind: &str, dir: usize, phase: f32) {
    let angle = dir as f32 * PI / 4.0;
    s.at(angle, [0.5, 0.5, 0.0], 1.12, |s| {
        let k = kit(kind);
        let a = phase * 2.0 * PI;
        let bob = 0.012 * (a * 2.0).cos().abs();
        let swing = a.sin();
        let skin = Skin(SKIN);
        let robe = Clay(k.robe);
        let hip = 0.265 + bob;
        let shoulder = 0.46 + bob;
        for (side, sgn) in [(-0.034, 1.0f32), (0.034, -1.0)] {
            let f = swing * sgn;
            let knee = [f * 0.05 + 0.02, side, 0.14 + 0.02 * f.max(0.0)];
            let foot = [f * 0.105, side, 0.018 + 0.03 * (a + if sgn > 0.0 { 0.0 } else { PI }).cos().max(0.0)];
            s.cap([0.0, side, hip], knee, 0.03, skin);
            s.cap(knee, foot, 0.023, skin);
            s.cap(foot, [foot[0] + 0.045, side, foot[2]], 0.016, Clay(rgb(0x6B4326)));
        }
        // Tunic or robe, then the body and its sash.
        let flare = if k.hem < 0.1 { 0.105 } else { 0.092 };
        s.cone(0.0, 0.0, k.hem, hip + 0.03, flare, 0.066, robe);
        s.cyl(0.0, 0.0, k.hem, k.hem + 0.022, flare + 0.003, Clay(k.trim));
        s.ell([0.0, 0.0, 0.37 + bob], [0.062, 0.078, 0.115], robe);
        s.cyl(0.0, 0.0, hip + 0.015, hip + 0.045, 0.071, Clay(k.trim));
        s.cap([0.0, -0.066, shoulder - 0.015], [0.0, 0.066, shoulder - 0.015], 0.03, robe);
        // Head.
        let hz = 0.555 + bob;
        s.cap([0.0, 0.0, shoulder], [0.004, 0.0, hz - 0.03], 0.022, skin);
        s.ell([0.008, 0.0, hz], [0.045, 0.041, 0.05], skin);
        s.ell([-0.012, 0.0, hz + 0.012], [0.046, 0.045, 0.047], Clay(HAIR));
        if k.beard {
            s.ell([0.034, 0.0, hz - 0.034], [0.024, 0.028, 0.034], Clay(HAIR));
        }
        if k.woman {
            s.cap([-0.04, 0.0, hz], [-0.05, 0.0, hz - 0.13], 0.026, Clay(HAIR));
        }
        if let Some(c) = k.cap {
            // The tall rounded cap of Phoenician figurines.
            s.cone(-0.006, 0.0, hz + 0.02, hz + 0.1, 0.046, 0.022, Clay(c));
            s.ell([-0.006, 0.0, hz + 0.1], [0.022, 0.022, 0.02], Clay(c));
        }
        // Arms: free ones swing against the legs; busy ones hold a load.
        let free = |s: &mut Scene, side: f32| {
            let f = -swing * if side < 0.0 { 1.0 } else { -1.0 };
            let elbow = [f * 0.045, side * 1.14, shoulder - 0.11];
            s.cap([0.0, side, shoulder - 0.015], elbow, 0.023, robe);
            s.cap(elbow, [f * 0.1 + 0.02, side * 1.1, shoulder - 0.2], 0.018, skin);
        };
        let reach = |s: &mut Scene, side: f32, to: V| {
            let elbow = [to[0] * 0.45 - 0.01, side * 1.2, (shoulder + to[2]) * 0.5 - 0.02];
            s.cap([0.0, side, shoulder - 0.015], elbow, 0.023, robe);
            s.cap(elbow, to, 0.018, skin);
        };
        let (l, r) = (-0.075, 0.075);
        match kind {
            "water_carrier" => {
                amphora(s, 0.0, 0.0, hz + 0.045, 0.85, TERRA);
                reach(s, r, [0.02, 0.05, hz + 0.1]);
                free(s, l);
            }
            "seller" => {
                s.cone(0.0, 0.0, hz + 0.045, hz + 0.1, 0.06, 0.095, Reed(STRAW, 2));
                for i in 0..5 {
                    let t = i as f32 * 1.26;
                    s.ell(
                        [0.045 * t.cos(), 0.045 * t.sin(), hz + 0.11],
                        [0.035, 0.035, 0.03],
                        Clay([OCHRE, RED, rgb(0xEFE3B8)][i % 3]),
                    );
                }
                reach(s, l, [0.02, -0.06, hz + 0.07]);
                free(s, r);
            }
            "priest" => {
                let h = [0.13, 0.0, 0.42 + bob];
                reach(s, l, h);
                reach(s, r, h);
                s.cone(h[0] + 0.01, 0.0, h[2], h[2] + 0.05, 0.018, 0.04, Metal(GOLD));
                s.ell([h[0] + 0.01, 0.0, h[2] + 0.07], [0.016, 0.016, 0.028], Glow(rgb(0xF5B050)));
            }
            "healer" => {
                s.cap([0.11, 0.09, 0.02], [0.12, 0.09, 0.62], 0.01, Wood(CEDAR, 2));
                reach(s, r, [0.115, 0.09, 0.4]);
                s.ell([-0.02, -0.105, 0.27], [0.05, 0.03, 0.045], Clay(rgb(0x7A4B2A)));
                free(s, l);
            }
            "musician" => {
                let c = [0.1, 0.0, 0.37 + bob];
                s.ell([c[0], 0.0, c[2] - 0.02], [0.022, 0.06, 0.035], Wood(CEDAR, 1));
                for y in [-0.05, 0.05] {
                    s.cap([c[0], y, c[2]], [c[0], y * 1.5, c[2] + 0.14], 0.01, Wood(GOLD, 2));
                }
                s.cap([c[0], -0.08, c[2] + 0.13], [c[0], 0.08, c[2] + 0.13], 0.009, Wood(GOLD, 2));
                reach(s, l, [0.1, -0.04, 0.4]);
                reach(s, r, [0.12, 0.03, 0.42]);
            }
            "watchman" => {
                s.cap([0.1, 0.1, 0.02], [0.1, 0.1, 0.68], 0.011, Wood(CEDAR, 2));
                s.cone(0.1, 0.1, 0.68, 0.78, 0.022, 0.002, Metal(rgb(0xC9CDD0)));
                reach(s, r, [0.1, 0.1, 0.38]);
                s.cone(f32::sin(a) * 0.03, -0.13, 0.13, 0.22, 0.036, 0.048, Reed(REED, 2));
                reach(s, l, [0.0, -0.13, 0.25]);
            }
            "mason" => {
                s.cap([-0.1, 0.07, 0.5], [0.12, 0.07, 0.42], 0.011, Wood(CEDAR, 2));
                s.bx([-0.145, 0.04, 0.47], [-0.085, 0.1, 0.55], Metal(rgb(0x8C8F92)));
                reach(s, r, [0.09, 0.075, 0.43]);
                free(s, l);
            }
            "scribe" => {
                // A tablet held open and a reed pen.
                s.bx([0.09, -0.07, 0.38], [0.105, 0.06, 0.5], Wood(CEDAR, 1));
                s.bx([0.086, -0.06, 0.39], [0.092, 0.05, 0.49], Clay(rgb(0xF0E2BD)));
                reach(s, l, [0.09, -0.06, 0.41]);
                reach(s, r, [0.08, 0.03, 0.45]);
                s.cap([0.08, 0.03, 0.45], [0.05, 0.06, 0.53], 0.006, Flat(REED));
            }
            "athlete" => {
                s.ell([0.05, 0.0, 0.41 + bob], [0.028, 0.055, 0.05], skin);
                free(s, l);
                free(s, r);
                s.ell([-0.02, -0.1, 0.5], [0.05, 0.03, 0.02], Clay(WHITE));
            }
            "host" => {
                s.cone(0.13, 0.05, 0.38, 0.45, 0.012, 0.038, Metal(GOLD));
                reach(s, r, [0.12, 0.05, 0.4]);
                amphora(s, 0.02, -0.13, 0.17, 0.62, TERRA);
                reach(s, l, [0.02, -0.13, 0.31]);
            }
            "woodcutter" => {
                s.cap([-0.13, 0.075, 0.58], [0.1, 0.075, 0.4], 0.012, Wood(CEDAR, 2));
                s.bx([-0.16, 0.06, 0.55], [-0.1, 0.09, 0.65], Metal(rgb(0xB87A34)));
                reach(s, r, [0.09, 0.075, 0.41]);
                free(s, l);
            }
            "spearman" | "raider" => {
                let ours = kind == "spearman";
                s.cap([0.1, 0.1, 0.04], [0.12, 0.1, 0.82], 0.011, Wood(CEDAR, 2));
                s.cone(0.12, 0.1, 0.82, 0.94, 0.024, 0.002, Metal(rgb(0xC9CDD0)));
                reach(s, r, [0.105, 0.1, 0.4]);
                // Round shields for the city, long hide ones for the tribes.
                if ours {
                    s.ell([0.07, -0.13, 0.34], [0.1, 0.03, 0.12], Clay(PURPLE));
                    s.ell([0.07, -0.145, 0.34], [0.065, 0.028, 0.08], Metal(rgb(0xD0A050)));
                    s.ell([0.07, -0.16, 0.34], [0.022, 0.022, 0.026], Clay(PURPLE));
                } else {
                    s.ell([0.06, -0.13, 0.33], [0.075, 0.025, 0.18], Clay(rgb(0xC9A878)));
                    s.ell([0.06, -0.14, 0.33], [0.02, 0.025, 0.15], Clay(rgb(0x4A2E1E)));
                }
                reach(s, l, [0.04, -0.12, 0.36]);
            }
            "archer" => {
                // A bow in the left hand and a quiver behind.
                for i in 0..8 {
                    let f = |i: usize| {
                        let t = i as f32 / 8.0 * 2.0 - 1.0;
                        [0.17 - 0.09 * t * t, -0.07, 0.38 + t * 0.21]
                    };
                    s.cap(f(i), f(i + 1), 0.011, Wood(DARKWOOD, 2));
                }
                s.cap([0.08, -0.07, 0.18], [0.08, -0.07, 0.58], 0.003, Flat(WHITE));
                reach(s, l, [0.16, -0.07, 0.38]);
                s.cap([-0.09, 0.05, 0.3], [-0.1, -0.03, 0.53], 0.03, Clay(rgb(0x7A3A22)));
                for y in [-0.05, -0.03, -0.01] {
                    s.cap([-0.1, y, 0.53], [-0.1, y, 0.61], 0.007, Flat(WHITE));
                }
                free(s, r);
            }
            "tax_clerk" => {
                s.bx([0.09, -0.06, 0.36], [0.105, 0.05, 0.47], Clay(rgb(0xE8D8B0)));
                reach(s, l, [0.09, -0.05, 0.4]);
                reach(s, r, [0.11, 0.03, 0.43]);
                s.ell([0.0, 0.1, 0.25], [0.035, 0.03, 0.045], Clay(rgb(0x8A6A3A)));
            }
            "settler" | "homeless" | "emigrant" | "thief" => {
                s.ell(
                    [-0.09, 0.0, 0.46],
                    [0.07, 0.08, 0.09],
                    Clay(if kind == "settler" { rgb(0xC98B4B) } else { rgb(0x7E6B52) }),
                );
                s.cap([-0.06, 0.03, 0.52], [0.05, 0.05, 0.44], 0.01, Clay(rgb(0x6B4326)));
                reach(s, r, [0.06, 0.05, 0.44]);
                if kind == "settler" {
                    s.cap([0.12, -0.1, 0.02], [0.13, -0.1, 0.55], 0.01, Wood(CEDAR, 2));
                    reach(s, l, [0.12, -0.1, 0.38]);
                } else {
                    free(s, l);
                }
            }
            _ => {
                reach(s, l, [0.12, -0.075, 0.3]);
                reach(s, r, [0.12, 0.075, 0.3]);
            }
        }
    });
}

/// The two-wheeled handcart pushed in front, empty or loaded.
pub fn cart(s: &mut Scene, dir: usize, phase: f32, load: &str) {
    s.at(dir as f32 * PI / 4.0, [0.5, 0.5, 0.0], 1.12, |s| {
        for y in [-0.085, 0.085] {
            s.cap([0.1, y, 0.3], [0.62, y * 1.2, 0.2], 0.012, Wood(CEDAR, 2));
        }
        s.bx([0.24, -0.13, 0.19], [0.62, 0.13, 0.215], Wood(rgb(0xA97A48), 1));
        for y in [-0.13, 0.115] {
            s.bx([0.24, y, 0.2], [0.62, y + 0.015, 0.27], Wood(rgb(0xA97A48), 2));
        }
        for y in [-0.165, 0.165] {
            let n = 14;
            for i in 0..n {
                let t = |i: usize| i as f32 / n as f32 * 2.0 * PI;
                let p = |i: usize| [0.44 + 0.125 * t(i).cos(), y, 0.135 + 0.125 * t(i).sin()];
                s.cap(p(i), p(i + 1), 0.015, Wood(DARKWOOD, 2));
            }
            for i in 0..3 {
                let t = i as f32 * PI / 3.0 - phase * 2.0 * PI * 0.8;
                s.cap(
                    [0.44 + 0.12 * t.cos(), y, 0.135 + 0.12 * t.sin()],
                    [0.44 - 0.12 * t.cos(), y, 0.135 - 0.12 * t.sin()],
                    0.009,
                    Wood(CEDAR, 2),
                );
            }
        }
        load_on(s, load, 0.215);
    });
}
fn load_on(s: &mut Scene, load: &str, z: f32) {
    for i in 0..6 {
        let (x, y) = (0.31 + (i % 3) as f32 * 0.12, -0.06 + (i / 3) as f32 * 0.12);
        match load {
            "pottery" | "oil" => amphora(s, x, y, z, 0.85, if load == "oil" { rgb(0xC98B4B) } else { TERRA }),
            "clay" => s.ell([x, y, z + 0.05], [0.075, 0.07, 0.06], Clay(rgb(0xAE6A45))),
            "fish" => {
                for j in 0..3 {
                    s.ell(
                        [x, y + j as f32 * 0.03 - 0.03, z + 0.03 + 0.02 * (j % 2) as f32],
                        [0.06, 0.018, 0.02],
                        Metal(rgb(0xA9B4B4)),
                    );
                }
            }
            "barley" => s.ell([x, y, z + 0.05], [0.07, 0.065, 0.06], Clay(rgb(0xE2BC5E))),
            "cheese" => s.ell([x, y, z + 0.04], [0.055, 0.055, 0.04], Clay(rgb(0xEFE3B8))),
            "olives" => s.ell([x, y, z + 0.04], [0.07, 0.065, 0.05], Leaf(rgb(0x55602C))),
            "copper" | "tin" | "bronze" | "iron" => {
                let c = match load {
                    "copper" => rgb(0xC26A3E),
                    "tin" => rgb(0xC9CDCB),
                    "bronze" => rgb(0xB87A34),
                    _ => rgb(0x6E7074),
                };
                for j in 0..2 {
                    let z = z + j as f32 * 0.04;
                    s.bx([x - 0.05, y - 0.045, z], [x + 0.05, y + 0.045, z + 0.032], Metal(c));
                }
            }
            "ironore" | "silverore" => {
                let c = if load == "ironore" { rgb(0x9A4A30) } else { rgb(0x9FA8B0) };
                s.ell([x, y, z + 0.045], [0.06, 0.055, 0.05], Rock(c));
                s.ell([x + 0.03, y + 0.02, z + 0.08], [0.035; 3], Rock(c));
            }
            "stone" if i < 2 => s.bx([x - 0.05, -0.1, z], [x + 0.1, 0.1, z + 0.14], Ashlar(rgb(0xD8C7A2), 0.5)),
            "stone" => {}
            "cedar" => {
                let (y, z) =
                    (-0.09 + (i % 3) as f32 * 0.09 + (i / 3) as f32 * 0.045, z + 0.04 + (i / 3) as f32 * 0.075);
                if i < 5 {
                    s.cap([0.14, y, z], [0.72, y, z], 0.042, Bark);
                    s.ell([0.72, y, z], [0.034; 3], Wood(rgb(0xD8B07A), 2));
                }
            }
            "wool" => s.ell([x, y, z + 0.06], [0.08, 0.075, 0.07], Rock(rgb(0xEDE4D0))),
            "cloth" | "purple" => {
                let c = if load == "purple" { PURPLE } else { [BLUE, OCHRE, RED][i % 3] };
                s.cap([x - 0.04, y, z + 0.04], [x + 0.04, y, z + 0.04], 0.045, Clay(c));
                s.cap([x, y - 0.02, z + 0.1], [x, y + 0.04, z + 0.1], 0.035, Clay(mul(c, 0.85)));
            }
            "murex" => {
                let c = if i % 2 == 0 { rgb(0xB58A9A) } else { rgb(0xD8C4A4) };
                for j in 0..3 {
                    let a = (i * 3 + j) as f32 * 1.9;
                    let (x, y) = (x + 0.035 * a.cos(), y + 0.035 * a.sin());
                    s.ell([x, y, z + 0.04 + 0.02 * j as f32], [0.04, 0.03, 0.03], Clay(c));
                    s.cap([x, y, z + 0.05], [x + 0.05 * a.cos(), y + 0.05 * a.sin(), z + 0.1], 0.01, Clay(c));
                }
            }
            "weapons" => {
                if i < 4 {
                    let y = -0.09 + i as f32 * 0.06;
                    s.cap([0.16, y, z + 0.03], [0.74, y, z + 0.05], 0.011, Wood(CEDAR, 2));
                    s.cap([0.74, y, z + 0.05], [0.82, y, z + 0.053], 0.016, Metal(rgb(0xC9CDD0)));
                } else {
                    let x = 0.34 + (i - 4) as f32 * 0.17;
                    s.ell([x, 0.0, z + 0.08], [0.09, 0.09, 0.03], Clay(RED));
                    s.ell([x, 0.0, z + 0.1], [0.055, 0.055, 0.03], Metal(rgb(0xD0A050)));
                }
            }
            _ => return,
        }
    }
}
/// A donkey led on a rope behind the buyer.
pub fn donkey(s: &mut Scene, dir: usize, phase: f32, load: &str) {
    s.at(dir as f32 * PI / 4.0, [0.5, 0.5, 0.0], 1.12, |s| {
        let c = Clay(rgb(0x8C7C6C));
        let a = phase * 2.0 * PI;
        s.at(0.0, [-0.52, 0.0, 0.0], 1.0, |s| {
            s.ell([0.0, 0.0, 0.27], [0.19, 0.085, 0.095], c);
            s.cap([0.15, 0.0, 0.31], [0.25, 0.0, 0.43], 0.045, c);
            s.ell([0.31, 0.0, 0.43], [0.075, 0.038, 0.042], c);
            s.ell([0.365, 0.0, 0.415], [0.03, 0.03, 0.03], Clay(rgb(0xD5CABB)));
            for y in [-0.022, 0.022] {
                s.cap([0.25, y, 0.46], [0.235, y * 2.0, 0.56], 0.014, c);
            }
            s.cap([-0.19, 0.0, 0.31], [-0.23, 0.0, 0.17], 0.01, c);
            for (i, (x, y)) in [(0.12, 0.045), (0.12, -0.045), (-0.12, 0.045), (-0.12, -0.045)].into_iter().enumerate()
            {
                let f = (a + if i == 0 || i == 3 { 0.0 } else { PI }).sin() * 0.055;
                s.cap([x, y, 0.23], [x + f, y, 0.015], 0.02, c);
            }
            s.bx([-0.1, -0.1, 0.33], [0.1, 0.1, 0.37], Cloth(RED, OCHRE, 0.06));
            for y in [-0.13, 0.13] {
                s.ell([0.0, y, 0.28], [0.095, 0.05, 0.085], Reed(STRAW, 2));
            }
            s.at(0.0, [-0.215, 0.0, 0.0], 0.5, |s| {
                let _ = &s;
            });
            if !load.is_empty() {
                s.at(0.0, [-0.2, 0.0, 0.2], 0.48, |s| load_on(s, load, 0.33));
            }
        });
        s.cap([0.05, 0.09, 0.3], [-0.2, 0.0, 0.4], 0.006, Clay(rgb(0x6B4326)));
    });
}

/// A round-hulled boat with the horse-headed prow the Greeks named "hippos".
///
/// The city's own ships are merchantmen with a blue rail and a star on the sail.
pub fn ship(s: &mut Scene, big: bool, own: bool, dir: usize, sail: bool) {
    let k = if big { 1.55 } else { 0.72 };
    let livery = if own { BLUE } else { PURPLE };
    s.at(dir as f32 * PI / 4.0, [0.5, 0.5, 0.0], k, |s| {
        const N: usize = 14;
        let sec = |i: usize| {
            let t = i as f32 / N as f32 * 2.0 - 1.0;
            let w = 0.23 * (1.0 - t.abs().powf(2.6)).max(0.0).sqrt();
            (t * 0.78, w, 0.17 + 0.17 * t.abs().powi(3), 0.02 * t * t)
        };
        let hull = if big { rgb(0x9A6536) } else { rgb(0xA5794A) };
        for i in 0..N {
            let ((x0, w0, h0, b0), (x1, w1, h1, b1)) = (sec(i), sec(i + 1));
            for sg in [-1.0f32, 1.0] {
                let mid = |x: f32, w: f32, h: f32| [x, sg * w * 0.95, h * 0.55];
                s.quad(
                    [x0, sg * w0 * 0.5, b0 - 0.06],
                    [x1, sg * w1 * 0.5, b1 - 0.06],
                    mid(x1, w1, h1),
                    mid(x0, w0, h0),
                    Wood(mul(hull, 0.8), 2),
                );
                s.quad(mid(x0, w0, h0), mid(x1, w1, h1), [x1, sg * w1, h1], [x0, sg * w0, h0], Wood(hull, 2));
                s.cap([x0, sg * w0, h0], [x1, sg * w1, h1], 0.014, Flat(if big { livery } else { TERRA }));
            }
            s.quad(
                [x0, -w0 * 0.9, h0 * 0.62],
                [x1, -w1 * 0.9, h1 * 0.62],
                [x1, w1 * 0.9, h1 * 0.62],
                [x0, w0 * 0.9, h0 * 0.62],
                Wood(rgb(0xC29A64), 1),
            );
        }
        // Prow and curling stern.
        s.cap([0.76, 0.0, 0.3], [0.86, 0.0, 0.52], 0.034, Wood(hull, 2));
        s.cap([0.86, 0.0, 0.52], [0.97, 0.0, 0.5], 0.032, Wood(hull, 2));
        s.cap([0.855, 0.0, 0.55], [0.8, 0.0, 0.42], 0.018, Clay(RED));
        s.cap([-0.76, 0.0, 0.3], [-0.88, 0.0, 0.52], 0.03, Wood(hull, 2));
        s.cap([-0.88, 0.0, 0.52], [-0.8, 0.0, 0.62], 0.024, Wood(hull, 2));
        for y in [-0.19, 0.19] {
            s.cap([-0.6, y, 0.28], [-0.74, y * 1.3, -0.04], 0.016, Wood(CEDAR, 2));
        }
        s.cap([0.02, 0.0, 0.05], [0.02, 0.0, 1.12], 0.022, Wood(CEDAR, 2));
        let yard = if sail { 1.02 } else { 0.98 };
        s.cap([0.05, -0.46, yard], [0.05, 0.46, yard], 0.018, Wood(CEDAR, 2));
        if sail {
            let (c1, c2) = if own {
                (WHITE, WHITE)
            } else if big {
                (PURPLE, WHITE)
            } else {
                (rgb(0xE4D3AC), rgb(0xD9C294))
            };
            const M: usize = 6;
            let p = |i: usize, j: usize| {
                let (u, v) = (i as f32 / M as f32, j as f32 / M as f32);
                [
                    0.06 + 0.2 * (u * PI).sin() * (v * PI * 0.8 + 0.3).sin(),
                    (u - 0.5) * (0.9 - 0.08 * v),
                    yard - v * 0.66,
                ]
            };
            for i in 0..M {
                for j in 0..M {
                    let edge = own && (j == 0 || j == M - 1);
                    let m = if edge { Cloth(BLUE, BLUE, 1.0) } else { Cloth(c1, c2, 0.22) };
                    s.quad(p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1), m);
                }
            }
            if own {
                // An eight-pointed star, seen from both sides.
                for a in 0..4 {
                    let t = a as f32 * PI / 4.0;
                    let at = |g: f32| [0.265, g * 0.17 * t.cos(), yard - 0.33 + g * 0.17 * t.sin()];
                    s.cap(at(-1.0), at(1.0), 0.02, Clay(BLUE));
                }
            }
        } else {
            s.cap(
                [0.07, -0.42, yard + 0.02],
                [0.07, 0.42, yard + 0.02],
                0.034,
                Clay(if big { livery } else { rgb(0xE4D3AC) }),
            );
        }
        s.cap([0.02, 0.0, 1.1], [0.78, 0.0, 0.34], 0.004, Flat(STRAW));
        s.cap([0.02, 0.0, 1.1], [-0.78, 0.0, 0.36], 0.004, Flat(STRAW));
        if big {
            for i in 0..8 {
                amphora(s, -0.48 + (i % 4) as f32 * 0.09, -0.06 + (i / 4) as f32 * 0.11, 0.11, 0.7, TERRA);
            }
            s.bx([0.3, -0.09, 0.1], [0.5, 0.09, 0.24], Wood(rgb(0xA97A48), 0));
        } else {
            s.ell([-0.3, 0.0, 0.17], [0.13, 0.09, 0.05], Reed(rgb(0x8B7B5C), 0));
        }
        // The crew.
        for (x, y, c) in [(-0.58, 0.05, RED), (0.42, -0.08, OCHRE)] {
            s.ell([x, y, 0.27], [0.045, 0.05, 0.1], Clay(c));
            s.ell([x, y, 0.4], [0.034; 3], Skin(SKIN));
            s.ell([x - 0.005, y, 0.415], [0.034; 3], Clay(HAIR));
        }
    });
}
