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
        "egyptian" => k(WHITE, BLUE, 0.2, false, None, false),
        "assyrian" => k(rgb(0x8E959C), RED, 0.14, false, None, true),
        "greek" => k(rgb(0xB9853E), WHITE, 0.2, false, None, true),
        "libyan" => k(rgb(0xD9B87C), rgb(0x9A4A2A), 0.13, false, None, true),
        "philistine" => k(rgb(0xB65A34), rgb(0xE8D8B0), 0.2, false, None, false),
        "persian" => k(rgb(0xD9A03C), rgb(0x4A6FA5), 0.06, false, None, true),
        "helmsman" => k(BLUE, OCHRE, 0.12, false, Some(RED), true),
        "sailor" => k(rgb(0xD8C7A0), RED, 0.22, false, None, false),
        "sailor2" => k(rgb(0xB9784E), rgb(0x4F8FB0), 0.22, false, Some(rgb(0xE8D8B0)), true),
        "fisher" => k(rgb(0x7B8C5A), rgb(0x5E4A38), 0.22, false, Some(STRAW), true),
        "raider" => k(rgb(0x7A3226), rgb(0x2E2620), 0.19, false, Some(rgb(0x3A322C)), true),
        _ => k(rgb(0x4A4038), rgb(0x2E2620), 0.2, false, Some(rgb(0x3A322C)), false),
    }
}

/// One person, walking. `phase` runs 0..1 over a stride of two steps.
pub fn person(s: &mut Scene, kind: &str, dir: usize, phase: f32) {
    s.at(dir as f32 * PI / 4.0, [0.5, 0.5, 0.0], 1.12, |s| figure(s, kind, phase));
}
/// The same figure at the origin, facing +x, for walkers and ships' crews alike.
fn figure(s: &mut Scene, kind: &str, phase: f32) {
    {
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
        headgear(s, kind, hz);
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
            "egyptian" | "assyrian" | "greek" | "libyan" | "philistine" | "persian" => {
                let tip = if kind == "assyrian" { rgb(0x9A9EA4) } else { rgb(0xC9A050) };
                s.cap([0.1, 0.1, 0.04], [0.12, 0.1, 0.84], 0.011, Wood(CEDAR, 2));
                s.cone(0.12, 0.1, 0.84, 0.95, 0.024, 0.002, Metal(tip));
                reach(s, r, [0.105, 0.1, 0.4]);
                nation_shield(s, kind);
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
            // One hand each on the loom of a steering oar at his side.
            "helmsman" => {
                reach(s, l, [0.12, -0.1, 0.37]);
                reach(s, r, [0.13, 0.02, 0.36]);
                s.cap([0.13, 0.06, 0.36], [0.1, -0.26, 0.36], 0.012, Wood(CEDAR, 2));
            }
            // Hauling on a rope that comes down from the yard.
            "sailor" | "sailor2" => {
                reach(s, l, [0.1, -0.03, 0.56]);
                reach(s, r, [0.12, 0.02, 0.44]);
                s.cap([0.09, -0.03, 0.72], [0.13, 0.03, 0.18], 0.007, Flat(STRAW));
            }
            // Drawing a net over the side, with a fish or two in it.
            "fisher" => {
                reach(s, l, [0.14, -0.07, 0.3]);
                reach(s, r, [0.14, 0.07, 0.3]);
                for i in 0..5 {
                    let y = -0.12 + i as f32 * 0.06;
                    s.cap([0.14, y * 0.7, 0.31], [0.2, y, 0.12], 0.007, Flat(rgb(0xD8C89C)));
                    s.cap([0.2, y, 0.12], [0.2, y + 0.06, 0.2], 0.006, Flat(rgb(0xD8C89C)));
                }
                s.ell([0.18, 0.02, 0.17], [0.02, 0.05, 0.018], Metal(rgb(0xB9C4C4)));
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
    }
}

/// What the soldiers of each people wore on their heads.
fn headgear(s: &mut Scene, kind: &str, hz: f32) {
    let ring = |i: i32, n: i32| {
        let t = i as f32 / n as f32 * 2.0 * PI;
        (t.cos(), t.sin())
    };
    match kind {
        // A cloth striped in blue, falling to the shoulders.
        "egyptian" => {
            s.ell([-0.012, 0.0, hz + 0.018], [0.053, 0.052, 0.048], Cloth(BLUE, WHITE, 0.03));
            for y in [-0.045, 0.045] {
                s.cap([-0.01, y, hz], [0.0, y * 1.2, hz - 0.1], 0.02, Cloth(BLUE, WHITE, 0.03));
            }
        }
        // The tall pointed helmet of the palace reliefs.
        "assyrian" => {
            s.cone(-0.006, 0.0, hz + 0.01, hz + 0.16, 0.053, 0.004, Metal(rgb(0xAEB4BA)));
            s.cyl(-0.006, 0.0, hz + 0.008, hz + 0.026, 0.055, Metal(GOLD));
            s.ell([0.035, 0.0, hz - 0.06], [0.028, 0.03, 0.055], Clay(HAIR));
        }
        // Bronze, with a horsehair crest from brow to nape.
        "greek" => {
            s.ell([-0.004, 0.0, hz + 0.012], [0.055, 0.052, 0.055], Metal(rgb(0xC89040)));
            for i in 0..9 {
                let t = PI * (0.12 + i as f32 * 0.105);
                let (x, z) = (0.066 * t.cos(), 0.075 * t.sin());
                s.ell([x - 0.004, 0.0, hz + 0.03 + z], [0.02, 0.012, 0.024], Clay(RED));
            }
        }
        // Ostrich feathers in the hair.
        "libyan" => {
            for (y, x) in [(-0.02, 0.03), (0.02, -0.02)] {
                s.cap([0.0, y, hz + 0.04], [x, y * 1.6, hz + 0.17], 0.013, Clay(WHITE));
            }
            s.cyl(-0.01, 0.0, hz + 0.02, hz + 0.034, 0.05, Clay(RED));
        }
        // A band with a crown of stiff plumes, as on the walls of Medinet Habu.
        "philistine" => {
            s.cyl(-0.008, 0.0, hz + 0.014, hz + 0.04, 0.053, Metal(rgb(0xC89040)));
            for i in 0..12 {
                let (c, d) = ring(i, 12);
                let c1 = if i % 2 == 0 { rgb(0xE8D8B0) } else { RED };
                s.cap(
                    [-0.008 + 0.046 * c, 0.046 * d, hz + 0.04],
                    [-0.008 + 0.064 * c, 0.064 * d, hz + 0.12],
                    0.011,
                    Clay(c1),
                );
            }
        }
        // A soft felt cap that falls forward.
        "persian" => {
            s.ell([-0.008, 0.0, hz + 0.025], [0.054, 0.052, 0.056], Clay(rgb(0xE8D3A2)));
            s.ell([0.02, 0.0, hz + 0.075], [0.034, 0.03, 0.026], Clay(rgb(0xE8D3A2)));
            for y in [-0.044, 0.044] {
                s.cap([0.0, y, hz], [0.02, y, hz - 0.07], 0.014, Clay(rgb(0xE8D3A2)));
            }
        }
        _ => {}
    }
}
fn nation_shield(s: &mut Scene, kind: &str) {
    let y = -0.135;
    match kind {
        // Hide on a frame, square below and round above.
        "egyptian" => {
            let c = Cloth(rgb(0xE6D6B4), rgb(0x7A4A2A), 0.09);
            s.bx([-0.02, y - 0.012, 0.16], [0.15, y + 0.012, 0.42], c);
            s.ell([0.065, y, 0.42], [0.085, 0.013, 0.085], c);
        }
        // A tower of wicker with a round boss.
        "assyrian" => {
            s.bx([-0.03, y - 0.014, 0.08], [0.15, y + 0.014, 0.56], Reed(rgb(0xB08A4E), 2));
            s.bx([-0.03, y - 0.018, 0.3], [0.15, y + 0.018, 0.33], Clay(RED));
            s.ell([0.06, y - 0.014, 0.4], [0.045, 0.02, 0.045], Metal(rgb(0xC9CDD0)));
        }
        "greek" => {
            s.ell([0.06, y, 0.34], [0.125, 0.028, 0.14], Metal(rgb(0xC89040)));
            s.ell([0.06, y - 0.012, 0.34], [0.1, 0.028, 0.112], Clay(rgb(0x2E2620)));
            for i in 0..3 {
                let t = i as f32 * 2.0 * PI / 3.0 + 0.5;
                s.cap(
                    [0.06, y - 0.03, 0.34],
                    [0.06 + 0.07 * t.cos(), y - 0.03, 0.34 + 0.08 * t.sin()],
                    0.013,
                    Clay(WHITE),
                );
            }
        }
        "libyan" => {
            s.ell([0.06, y, 0.33], [0.09, 0.02, 0.1], Clay(rgb(0x8A5A34)));
            s.ell([0.06, y - 0.01, 0.33], [0.05, 0.02, 0.055], Clay(rgb(0xE6D6B4)));
        }
        "philistine" => {
            s.ell([0.06, y, 0.34], [0.105, 0.025, 0.12], Clay(rgb(0xE8D8B0)));
            for i in 0..7 {
                let t = i as f32 * 2.0 * PI / 6.0;
                let q = if i == 6 { 0.0 } else { 0.065 };
                s.ell(
                    [0.06 + q * t.cos(), y - 0.022, 0.34 + q * 1.1 * t.sin()],
                    [0.018, 0.012, 0.02],
                    Metal(rgb(0xB87A34)),
                );
            }
        }
        // The spara: reeds threaded through leather.
        _ => {
            s.bx([-0.02, y - 0.012, 0.14], [0.14, y + 0.012, 0.54], Cloth(rgb(0x9A5A34), rgb(0xE0B45C), 0.05));
        }
    }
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
        // The crew, at the size of people in the streets.
        let mut hand = |kind: &str, x: f32, y: f32, z: f32, turn: f32, step: f32| {
            s.at(turn, [x, y, z], 1.06 / k * if big { 1.0 } else { 0.84 }, |s| figure(s, kind, step));
        };
        if big {
            hand("helmsman", -0.62, 0.05, 0.17, 0.0, 0.0);
            hand("sailor", 0.14, 0.12, 0.11, PI, 0.1);
            hand("sailor2", 0.16, -0.12, 0.11, PI * 0.8, 0.4);
            hand(if own { "tax_clerk" } else { "buyer" }, 0.6, 0.0, 0.15, 0.4, 0.0);
        } else {
            hand("helmsman", -0.55, 0.02, 0.15, 0.0, 0.0);
            hand("fisher", 0.34, 0.0, 0.11, PI / 2.0, 0.1);
        }
    });
}

/// A war galley: two banks of oars, a bronze ram, shields along the rail and an
/// eye to see the way, as on the reliefs of Sennacherib's palace.
pub fn galley(s: &mut Scene, foe: bool, dir: usize, sail: bool) {
    let livery = if foe { RED } else { PURPLE };
    s.at(dir as f32 * PI / 4.0, [0.5, 0.5, 0.0], 1.5, |s| {
        const N: usize = 16;
        let hull = if foe { rgb(0x6E4630) } else { rgb(0x8A5630) };
        let sec = |i: usize| {
            let t = i as f32 / N as f32 * 2.0 - 1.0;
            (t * 0.92, 0.155 * (1.0 - t.abs().powf(3.4)).max(0.0).sqrt(), 0.23 + 0.06 * t.abs().powi(4))
        };
        for i in 0..N {
            let ((x0, w0, h0), (x1, w1, h1)) = (sec(i), sec(i + 1));
            for g in [-1.0f32, 1.0] {
                s.quad(
                    [x0, g * w0 * 0.6, -0.05],
                    [x1, g * w1 * 0.6, -0.05],
                    [x1, g * w1, h1],
                    [x0, g * w0, h0],
                    Wood(hull, 2),
                );
                s.cap([x0, g * w0, h0], [x1, g * w1, h1], 0.014, Flat(livery));
                s.cap([x0, g * w0 * 0.93, h0 * 0.62], [x1, g * w1 * 0.93, h1 * 0.62], 0.01, Flat(GOLD));
            }
            s.quad(
                [x0, -w0 * 0.95, h0 * 0.85],
                [x1, -w1 * 0.95, h1 * 0.85],
                [x1, w1 * 0.95, h1 * 0.85],
                [x0, w0 * 0.95, h0 * 0.85],
                Wood(rgb(0xC29A64), 1),
            );
        }
        // The ram, at the waterline, and the upright stem above it.
        for i in 0..5 {
            let x = |i: i32| 0.88 + i as f32 * 0.036;
            s.cap([x(i), 0.0, 0.07], [x(i + 1), 0.0, 0.07], 0.034 - 0.005 * i as f32, Metal(rgb(0xB87A34)));
        }
        s.cap([0.88, 0.0, 0.05], [0.93, 0.0, 0.42], 0.03, Wood(hull, 2));
        s.cap([0.93, 0.0, 0.42], [0.87, 0.0, 0.52], 0.022, Clay(livery));
        for g in [-1.0, 1.0] {
            s.ell([0.79, g * 0.088, 0.17], [0.04, 0.02, 0.028], Clay(WHITE));
            s.ell([0.795, g * 0.1, 0.17], [0.016, 0.016, 0.016], Clay(HAIR));
        }
        // The stern sweeps up and forward like a scorpion's tail.
        let tail = |t: f32| [-0.88 - 0.14 * (t * 2.4).sin(), 0.0, 0.2 + 0.42 * t];
        for i in 0..6 {
            s.cap(tail(i as f32 / 6.0), tail((i + 1) as f32 / 6.0), 0.028 - 0.002 * i as f32, Wood(hull, 2));
        }
        s.ell(tail(1.0), [0.03, 0.02, 0.045], Clay(livery));
        // Oars in two banks, and the marines' shields above them.
        for i in 0..11 {
            let x = -0.62 + i as f32 * 0.115;
            for g in [-1.0f32, 1.0] {
                for (dx, z, out) in [(0.0, 0.17, 0.36), (0.055, 0.12, 0.3)] {
                    s.cap([x + dx, g * 0.13, z], [x + dx - 0.07, g * out, 0.0], 0.008, Wood(rgb(0xD8B07A), 2));
                }
                if i < 10 {
                    s.ell([x + 0.05, g * 0.165, 0.285], [0.042, 0.012, 0.042], Metal(rgb(0xD0A050)));
                    s.ell([x + 0.05, g * 0.174, 0.285], [0.026, 0.012, 0.026], Clay(livery));
                }
            }
        }
        for i in 0..10 {
            for g in [-1.0, 1.0] {
                rower(s, -0.55 + i as f32 * 0.115, g, if foe { rgb(0x5A4636) } else { [WHITE, OCHRE, BLUE][i % 3] });
            }
        }
        let marine = if foe { "raider" } else { "spearman" };
        for (kind, x, turn) in
            [("helmsman", -0.76, 0.0), (marine, 0.62, 0.0), (marine, 0.3, 0.3), (marine, -0.28, -0.3)]
        {
            s.at(turn, [x, 0.0, 0.19], 1.06 / 1.5, |s| figure(s, kind, 0.0));
        }
        s.cap([0.02, 0.0, 0.1], [0.02, 0.0, 0.98], 0.02, Wood(CEDAR, 2));
        s.cap([0.05, -0.4, 0.92], [0.05, 0.4, 0.92], 0.016, Wood(CEDAR, 2));
        let (a, b) = if foe { (rgb(0x3E322C), RED) } else { (PURPLE, rgb(0xE8C868)) };
        if sail {
            const M: usize = 6;
            let p = |i: usize, j: usize| {
                let (u, v) = (i as f32 / M as f32, j as f32 / M as f32);
                [0.06 + 0.17 * (u * PI).sin() * (v * PI * 0.8 + 0.3).sin(), (u - 0.5) * 0.78, 0.92 - v * 0.46]
            };
            for i in 0..M {
                for j in 0..M {
                    s.quad(p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1), Cloth(a, b, 0.26));
                }
            }
        } else {
            s.cap([0.06, -0.37, 0.94], [0.06, 0.37, 0.94], 0.03, Clay(a));
        }
        s.cap([0.02, 0.0, 0.97], [0.9, 0.0, 0.42], 0.004, Flat(STRAW));
        s.cap([0.02, 0.0, 0.97], [-0.9, 0.0, 0.42], 0.004, Flat(STRAW));
    });
}

/// An oarsman on his bench, seen from the waist up, leaning into the stroke.
fn rower(s: &mut Scene, x: f32, side: f32, tunic: V) {
    let y = side * 0.085;
    let skin = Skin(SKIN);
    s.ell([x, y, 0.255], [0.036, 0.042, 0.062], Clay(tunic));
    s.cap([x + 0.004, y - 0.034, 0.295], [x + 0.004, y + 0.034, 0.295], 0.017, skin);
    s.ell([x + 0.012, y, 0.35], [0.026, 0.024, 0.029], skin);
    s.ell([x + 0.002, y, 0.359], [0.027, 0.026, 0.026], Clay(HAIR));
    let grip = [x + 0.07, side * 0.11, 0.255];
    for d in [-0.034, 0.034] {
        s.cap([x + 0.006, y + d, 0.292], [x + 0.045, y + d * 1.2, 0.26], 0.011, skin);
        s.cap([x + 0.045, y + d * 1.2, 0.26], grip, 0.009, skin);
    }
    s.cap(grip, [x + 0.03, side * 0.16, 0.2], 0.008, Wood(rgb(0xD8B07A), 2));
}
