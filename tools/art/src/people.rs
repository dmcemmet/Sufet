//! What people push, lead and sail. Each faces +x in its own space and is turned.
use crate::figure::*;
use crate::models::*;
use crate::trace::{Mat::*, *};
use std::f32::consts::PI;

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
            "wheat" => {
                s.cone(x, y, z, z + 0.08, 0.05, 0.022, Reed(rgb(0xD9A84C), 2));
                s.cone(x, y, z + 0.08, z + 0.15, 0.022, 0.06, Reed(rgb(0xD99A3C), 2));
            }
            "vegetables" => {
                s.ell([x - 0.02, y, z + 0.045], [0.05, 0.05, 0.045], Leaf(rgb(0x9ABF52)));
                s.ell([x + 0.045, y + 0.03, z + 0.035], [0.032; 3], Clay(rgb(0xB5657A)));
                s.ell([x + 0.04, y - 0.035, z + 0.035], [0.032; 3], Clay(rgb(0xB5657A)));
            }
            "figs" | "grapes" | "dates" => {
                let c = match load {
                    "figs" => rgb(0x5B2F5E),
                    "grapes" => rgb(0x7E9A3C),
                    _ => rgb(0x9A5226),
                };
                basket(s, x, y, z, c);
            }
            "meat" => {
                s.ell([x, y, z + 0.045], [0.07, 0.05, 0.045], Clay([rgb(0x9A3E30), rgb(0xB05A44)][i % 2]));
                s.cap([x + 0.05, y, z + 0.05], [x + 0.1, y, z + 0.07], 0.012, Clay(WHITE));
            }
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
            "flax" => {
                if i < 6 {
                    let (y, z) = (-0.08 + (i % 3) as f32 * 0.08, z + 0.05 + (i / 3) as f32 * 0.08);
                    s.cap([0.2, y, z], [0.7, y, z], 0.042, Reed(rgb(0xCDBE78), 0));
                    s.cap([0.43, y, z], [0.47, y, z], 0.046, Clay(rgb(0x8A7440)));
                }
            }
            "linen" => {
                s.cap([x - 0.045, y, z + 0.04], [x + 0.045, y, z + 0.04], 0.045, Clay(rgb(0xF4EEDC)));
                s.cap([x, y - 0.03, z + 0.1], [x, y + 0.04, z + 0.1], 0.036, Clay(rgb(0xE6DCC0)));
            }
            // Folded and stacked, with the borders outward.
            "robes" => {
                let c = [WHITE, BLUE, OCHRE][i % 3];
                for (j, c) in [c, PURPLE, c].into_iter().enumerate() {
                    let z = z + 0.045 * j as f32;
                    s.bx([x - 0.065, y - 0.05, z], [x + 0.065, y + 0.05, z + 0.042], Clay(c));
                }
            }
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
            const M: usize = 14;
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
            hand("helmsman", -0.62, 0.05, 0.17, 0.0, STILL);
            hand("sailor", 0.14, 0.12, 0.11, PI, STILL);
            hand("sailor2", 0.16, -0.12, 0.11, PI * 0.8, STILL);
            hand(if own { "tax_clerk" } else { "buyer" }, 0.6, 0.0, 0.15, 0.4, STILL);
        } else {
            hand("helmsman", -0.55, 0.02, 0.15, 0.0, STILL);
            hand("fisher", 0.34, 0.0, 0.11, PI / 2.0, STILL);
        }
    });
}

/// The ferry: a flat, broad boat that carries a cart, with a man at the sweep.
pub fn barge(s: &mut Scene, dir: usize) {
    s.at(dir as f32 * PI / 4.0, [0.5, 0.5, -0.02], 1.0, |s| {
        let hull = rgb(0x9A6A3C);
        s.bx([-0.46, -0.26, 0.0], [0.46, 0.26, 0.05], Wood(rgb(0xC29A64), 0));
        for y in [-0.27, 0.27] {
            s.bx([-0.46, y - 0.02, -0.06], [0.46, y + 0.02, 0.11], Wood(hull, 0));
            s.cap([-0.5, y, 0.11], [0.5, y, 0.11], 0.016, Flat(BLUE));
        }
        for x in [-0.46, 0.46] {
            let out = x * 1.3;
            s.quad([x, -0.27, 0.05], [x, 0.27, 0.05], [out, 0.22, 0.13], [out, -0.22, 0.13], Wood(hull, 1));
            s.quad([x, -0.27, -0.06], [x, 0.27, -0.06], [out, 0.22, 0.13], [out, -0.22, 0.13], Wood(hull, 1));
        }
        s.cap([-0.42, 0.2, 0.36], [-0.86, 0.3, -0.06], 0.014, Wood(CEDAR, 2));
        s.at(0.3, [-0.38, 0.14, 0.05], 0.92, |s| figure(s, "sailor2", STILL));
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
            s.at(turn, [x, 0.0, 0.19], 1.06 / 1.5, |s| figure(s, kind, STILL));
        }
        s.cap([0.02, 0.0, 0.1], [0.02, 0.0, 0.98], 0.02, Wood(CEDAR, 2));
        s.cap([0.05, -0.4, 0.92], [0.05, 0.4, 0.92], 0.016, Wood(CEDAR, 2));
        let (a, b) = if foe { (rgb(0x3E322C), RED) } else { (PURPLE, rgb(0xE8C868)) };
        if sail {
            const M: usize = 14;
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
