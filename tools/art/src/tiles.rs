//! Ground textures, coast masks, roads and effects.
use crate::brush::{hex, lattice};
use crate::trace::*;
use std::f32::consts::PI;

/// Textures repeat every four tiles, so each comes as sixteen seamless tiles.
pub const PERIOD: usize = 4;

/// Value noise on a lattice that wraps every `PERIOD` tiles.
fn wrap(x: f32, y: f32, freq: i32, seed: i32) -> f32 {
    let n = PERIOD as i32 * freq;
    lattice(x * freq as f32, y * freq as f32, (n, n), seed)
}
fn soft(x: f32, y: f32, seed: i32) -> f32 {
    wrap(x, y, 1, seed) * 0.5 + wrap(x, y, 2, seed + 1) * 0.3 + wrap(x, y, 5, seed + 2) * 0.2
}
fn grain(x: f32, y: f32, seed: i32) -> f32 {
    wrap(x, y, 14, seed) * 0.5 + wrap(x, y, 30, seed + 1) * 0.5
}
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Paint one tile diamond. Every screen pixel belongs to exactly one tile.
fn diamond(tw: usize, f: impl Fn(f32, f32) -> [f32; 4] + Sync) -> Picture {
    let (w, h) = (tw, tw / 2);
    Picture::new(w, h, -(w as i32) / 2, 0, |px, py| {
        let (a, b) = ((px as f32 + 0.5 - w as f32 / 2.0) / (w as f32 / 2.0), (py as f32 + 0.5) / (h as f32 / 2.0));
        let (x, y) = ((a + b) / 2.0, (b - a) / 2.0);
        if (0.0..1.0).contains(&x) && (0.0..1.0).contains(&y) { f(x, y) } else { [0.0; 4] }
    })
}
/// Average four samples to keep fine noise from shimmering at small sizes.
fn aa(tw: usize, f: impl Fn(f32, f32) -> [f32; 4]) -> impl Fn(f32, f32) -> [f32; 4] {
    let e = 0.25 / tw as f32;
    move |x, y| {
        let mut out = [0.0; 4];
        for (dx, dy) in [(-e, -e), (e, -e), (-e, e), (e, e)] {
            let c = f(x + dx * 2.0, y + dy * 2.0);
            for i in 0..4 {
                out[i] += c[i] / 4.0;
            }
        }
        out
    }
}

/// Each ground tile comes in this many versions, which the game mixes freely.
pub const VERSIONS: usize = 4;

/// One tile of ground. All versions are alike along their edges, so any two
/// meet without a seam; inside, each has its own grain and small finds.
pub fn ground(kind: &str, phase: usize, version: usize, tw: usize) -> Picture {
    let (px, py) = ((phase % PERIOD) as f32, (phase / PERIOD) as f32);
    diamond(
        tw,
        aa(tw, |x, y| {
            let (u, v) = (x + px, y + py);
            let mut c = earth(kind, u, v, 0);
            if version > 0 {
                let own = version as i32 * 1000;
                let border = x.min(y).min(1.0 - x).min(1.0 - y) + (wrap(u, v, 8, own + 90) - 0.5) * 0.12;
                let inside = smooth(0.04, 0.16, border) * smooth(0.0, 0.03, x.min(y).min(1.0 - x).min(1.0 - y));
                c = mix(c, finds(kind, version, u, v, earth(kind, u, v, own)), inside);
            }
            [c[0], c[1], c[2], 1.0]
        }),
    )
}

/// What lies on the ground here and there: pebbles, flowers, bare patches.
fn finds(kind: &str, version: usize, x: f32, y: f32, c: V) -> V {
    let own = version as i32 * 1000;
    let patch = smooth(0.52, 0.70, wrap(x, y, 2, own + 91) * 0.6 + wrap(x, y, 7, own + 92) * 0.4);
    let dots = |freq: i32, k: i32| {
        // One round dot at most in each cell of a lattice, away from its edges.
        let f = freq as f32;
        let (i, j) = ((x * f).floor(), (y * f).floor());
        let n = PERIOD as i32 * freq;
        let h = |s: i32| hash((i as i32).rem_euclid(n), (j as i32).rem_euclid(n), own + k + s);
        let (dx, dy) = (x * f - i - 0.3 - 0.4 * h(0), y * f - j - 0.3 - 0.4 * h(1));
        let size = 0.12 + 0.16 * h(2);
        (h(3), (dx * dx + dy * dy).sqrt() / size, dx - dy)
    };
    // A dot of stone, pale to the light and dark away from it.
    let stones = |c: V, freq: i32, share: f32, tone: V| {
        let (h, d, side) = dots(freq, 93);
        if h < share && d < 1.0 { mul(tone, 1.0 - side * 1.1) } else { c }
    };
    let flowers = |c: V, share: f32, tone: V| {
        let (h, d, _) = dots(16, 94);
        if h < share * patch && d < 0.75 { tone } else { c }
    };
    match (kind, version) {
        ("grass", 1) => mix(c, hex(0xB39A6B), patch * 0.5),
        ("grass", 2) => flowers(mix(c, hex(0x7F9A45), patch * 0.35), 0.4, hex(0xE8D98A)),
        ("grass", _) => stones(c, 9, 0.16, hex(0xB5A78E)),
        ("fertile", 1) => mix(c, hex(0x8FA84A), patch * 0.5),
        ("fertile", 2) => flowers(c, 0.45, hex(0xC9563F)),
        ("fertile", _) => mix(c, hex(0x52742F), patch * 0.55),
        ("damp", 1) => mix(c, hex(0x6E9A52), patch * 0.5),
        ("damp", 2) => flowers(c, 0.4, hex(0xEFEBDC)),
        ("damp", _) => mix(c, hex(0x6A7A50), patch * 0.45),
        ("sand", 1) => stones(c, 10, 0.14, hex(0xBFA98A)),
        ("sand", 2) => mix(c, hex(0xCDB07A), patch * 0.5),
        ("sand", _) => stones(mix(c, hex(0xEEDDB6), patch * 0.5), 12, 0.07, hex(0xF2E9D8)),
        ("clay", 1) => mix(c, hex(0x9A5F3C), patch * 0.5),
        ("clay", 2) => mix(c, hex(0xD0A47A), patch * 0.5),
        ("clay", _) => stones(c, 9, 0.12, hex(0xA08468)),
        (_, 1) => mix(c, hex(0x8F806A), patch * 0.45),
        (_, 2) => mix(c, hex(0x8E9A5C), patch * 0.5),
        _ => stones(c, 8, 0.2, hex(0xC9BA9E)),
    }
}

/// The ground itself, with a grain that depends on `own`.
fn earth(kind: &str, x: f32, y: f32, own: i32) -> V {
    let wrap = |x: f32, y: f32, freq: i32, seed: i32| self::wrap(x, y, freq, seed + own);
    let (s, g) = (soft(x, y, 10 + own), grain(x, y, 30 + own));
    // Light comes from the left, so slopes facing it are paler.
    let lit = (soft(x + 0.05, y - 0.05, 10 + own) - s) * 1.6 + (grain(x + 0.02, y - 0.02, 30 + own) - g) * 0.35;
    let c = match kind {
        "sand" => {
            let ripple = ((x - y) * 26.0 + wrap(x, y, 3, 77) * 9.0).sin() * 0.018;
            let c = mix(hex(0xD9BF8B), hex(0xE9D5A8), s);
            add(c, [ripple + (g - 0.5) * 0.09; 3])
        }
        "grass" => {
            let blades = wrap(x, y, 36, 50);
            let dry = smooth(0.50, 0.78, wrap(x, y, 2, 60) * 0.6 + wrap(x, y, 6, 61) * 0.4);
            let c = mix(hex(0x7E8F45), hex(0x98A455), s);
            let c = mix(c, hex(0xB9A864), dry * 0.55);
            add(c, [(blades - 0.5) * 0.13 + (g - 0.5) * 0.08; 3])
        }
        "fertile" => {
            let blades = wrap(x, y, 40, 51);
            let c = mix(hex(0x5E7F33), hex(0x7DA041), s);
            let bloom = wrap(x, y, 22, 71) > 0.90;
            let c = add(c, [(blades - 0.5) * 0.17 + (g - 0.5) * 0.07; 3]);
            if bloom { mix(c, hex(0xE3D77A), 0.6) } else { c }
        }
        "damp" => {
            let c = mix(hex(0x5D8A4A), hex(0x4E7C4C), s);
            let glint = smooth(0.74, 0.86, wrap(x, y, 9, 72));
            mix(add(c, [(g - 0.5) * 0.14; 3]), hex(0x7FB0A0), glint * 0.5)
        }
        "clay" => {
            // Bare and cracked by the sun, darker where it is wet, with
            // a little grass that has crept in.
            let wet = smooth(0.52, 0.72, wrap(x, y, 3, 75));
            let c = mix(hex(0xB07A52), hex(0xC59268), s);
            let c = mix(c, hex(0x8E5636), wet * 0.45);
            let edge = |f: i32, k: i32| (wrap(x, y, f, k) - 0.5).abs();
            let crack = edge(7, 76).min(edge(9, 78)) < 0.018;
            let c = add(c, [(g - 0.5) * 0.13; 3]);
            let c = if crack { mul(c, 0.78) } else { c };
            let grass = smooth(0.70, 0.78, wrap(x, y, 5, 79));
            mix(c, hex(0x8C9450), grass * 0.7)
        }
        "stone" => {
            let crack = (wrap(x, y, 6, 73) - 0.5).abs() < 0.025;
            let c = mix(hex(0xA3937B), hex(0xC2B296), s);
            mul(add(c, [(g - 0.5) * 0.16; 3]), if crack { 0.8 } else { 1.0 })
        }
        _ => panic!("no ground '{kind}'"),
    };
    add(c, [lit * 0.42; 3]).map(|v| v.clamp(0.0, 1.0))
}

/// Eight frames of open water, or of the paler shallows.
pub fn water(shallow: bool, phase: usize, frame: usize, tw: usize) -> Picture {
    let (px, py) = ((phase % PERIOD) as f32, (phase / PERIOD) as f32);
    let t = frame as f32 / 8.0 * 2.0 * PI;
    diamond(
        tw,
        aa(tw, |x, y| {
            let (x, y) = (x + px, y + py);
            // Ripples whose phase varies over the surface, so the loop has no seam.
            let r = |f: i32, k: i32| (t + wrap(x, y, f, k) * 4.0 * PI).sin();
            let swell = (soft(x, y, 80) - 0.5) * 0.6 + r(2, 81) * 0.10;
            let crest = smooth(0.62, 1.0, r(5, 82) * 0.55 + r(9, 83) * 0.45);
            let (a, b) = if shallow { (hex(0x3E93A0), hex(0x66B5B1)) } else { (hex(0x1D5E80), hex(0x2F7C98)) };
            let c = mix(a, b, (0.5 + swell).clamp(0.0, 1.0));
            let c = mix(c, hex(0xD5F0EA), crest * if shallow { 0.32 } else { 0.24 });
            [c[0], c[1], c[2], 1.0]
        }),
    )
}

/// How deep inside a region a point lies: 0.5 on its ragged border. `corners`
/// has one bit per tile corner, in the order (0,0) (1,0) (1,1) (0,1).
pub fn mask(corners: usize, phase: usize, tw: usize) -> Picture {
    let (px, py) = ((phase % PERIOD) as f32, (phase / PERIOD) as f32);
    let c = |i: usize| (corners >> i & 1) as f32;
    diamond(tw, |x, y| {
        let (ex, ey) = (x * x * (3.0 - 2.0 * x), y * y * (3.0 - 2.0 * y));
        let f = (c(0) * (1.0 - ex) + c(1) * ex) * (1.0 - ey) + (c(3) * (1.0 - ex) + c(2) * ex) * ey;
        // Ragged only where there is a border, so that full tiles stay full.
        let edge = (f * (1.0 - f) * 4.0).clamp(0.0, 1.0);
        let n =
            wrap(x + px, y + py, 2, 90) * 0.5 + wrap(x + px, y + py, 5, 91) * 0.3 + wrap(x + px, y + py, 11, 92) * 0.2;
        let v = (f + (n - 0.5) * 0.75 * edge).clamp(0.0, 1.0);
        [v, v, v, 1.0]
    })
}

/// Road pieces. `links` has a bit per neighbour (north, east, south, west).
pub fn road(paved: bool, links: usize, phase: usize, tw: usize) -> Picture {
    let (px, py) = ((phase % 2) as f32, (phase / 2) as f32);
    diamond(
        tw,
        aa(tw, |x, y| {
            let (u, v) = (x - 0.5, y - 0.5);
            let half = 0.40;
            // Distance outside the union of the middle and each arm.
            let arm = |on: bool, along: f32, across: f32| if on && along > 0.0 { across.abs() - half } else { 9.0 };
            let mid = (u.abs().max(v.abs()) - half).max((u * u + v * v).sqrt() - half * 1.22);
            let d = mid
                .min(arm(links & 1 > 0, -v, u))
                .min(arm(links & 2 > 0, u, v))
                .min(arm(links & 4 > 0, v, u))
                .min(arm(links & 8 > 0, -u, v));
            let (wx, wy) = (x + px, y + py);
            let n = wrap(wx, wy, 6, 95) * 0.6 + wrap(wx, wy, 13, 96) * 0.4;
            let edge = d + (n - 0.5) * if paved { 0.03 } else { 0.10 };
            let a = 1.0 - smooth(-0.02, 0.025, edge);
            let g = grain(wx, wy, 97);
            let c = if paved {
                // Irregular flagstones: nearest of a jittered lattice that wraps.
                let k = 5.0;
                let (gx, gy) = (wx * k, wy * k);
                let (mut d1, mut d2, mut id) = (9.0f32, 9.0f32, 0.0);
                for i in -1..=1 {
                    for j in -1..=1 {
                        let (cx, cy) = (gx.floor() as i32 + i, gy.floor() as i32 + j);
                        let (hx, hy) = (cx.rem_euclid(20), cy.rem_euclid(20));
                        let q = [cx as f32 + 0.2 + 0.6 * hash(hx, hy, 1), cy as f32 + 0.2 + 0.6 * hash(hx, hy, 2)];
                        let e = (q[0] - gx).hypot(q[1] - gy);
                        if e < d1 {
                            d2 = d1;
                            d1 = e;
                            id = hash(hx, hy, 3);
                        } else if e < d2 {
                            d2 = e;
                        }
                    }
                }
                let joint = 1.0 - smooth(0.04, 0.14, d2 - d1);
                let c = mix(hex(0xC9BA9A), hex(0xE2D6BA), id);
                mix(add(c, [(g - 0.5) * 0.12 + (0.35 - d1) * 0.08; 3]), hex(0x8A7A5E), joint * 0.75)
            } else {
                let c = mix(hex(0xC9A873), hex(0xDCC08E), soft(wx, wy, 98));
                let pebble = wrap(wx, wy, 26, 99) > 0.88;
                let rut = (1.0 - ((d + 0.24).abs() * 14.0).min(1.0)) * 0.07;
                add(c, [(g - 0.5) * 0.12 - rut + if pebble { 0.09 } else { 0.0 }; 3])
            };
            let rim = smooth(-0.10, 0.0, edge) * 0.16;
            let c = sub(c, [rim; 3]).map(|v| v.clamp(0.0, 1.0));
            [c[0], c[1], c[2], a]
        }),
    )
}

/// A plain white tile, tinted at run time for overlays and placement.
pub fn blank(tw: usize) -> Picture {
    diamond(tw, |x, y| {
        let e = x.min(y).min(1.0 - x).min(1.0 - y);
        [1.0, 1.0, 1.0, if e < 0.035 { 1.0 } else { 0.62 }]
    })
}

/// Flames, 8 looping frames, standing on the middle of a tile.
pub fn flame(frame: usize) -> Picture {
    let (w, h) = (72usize, 104usize);
    let t = frame as f32 / 8.0;
    Picture::new(w, h, -(w as i32) / 2, 40 - h as i32, |px, py| {
        let (x, y) = ((px as f32 + 0.5) / w as f32 * 2.0 - 1.0, 1.0 - (py as f32 + 0.5) / h as f32);
        // The noise scrolls up one full period in eight frames.
        let n = |f: i32, k: i32| {
            let u = x * 1.2 + 2.0;
            wrap(u, (y * 1.4 - t * 4.0).rem_euclid(4.0), f, k)
        };
        let tongue = n(2, 5) * 0.6 + n(5, 6) * 0.4;
        let body =
            (1.0 - x * x * (1.2 + y * 2.4)).max(0.0) * (1.0 - y).powf(0.7) + (tongue - 0.5) * 0.9 * (0.3 + y) - 0.12;
        let a = smooth(0.08, 0.3, body) * smooth(0.0, 0.05, y);
        let c = mix(hex(0xD8431C), hex(0xF9A02B), smooth(0.2, 0.5, body));
        let c = mix(c, hex(0xFFF0A8), smooth(0.5, 0.8, body));
        [c[0], c[1], c[2], a * 0.95]
    })
}
/// Smoke, from a fresh puff (0) to a fading one (7).
pub fn smoke(frame: usize) -> Picture {
    let t = frame as f32 / 7.0;
    let r = 9.0 + 17.0 * t;
    let w = 56usize;
    Picture::new(w, w, -(w as i32) / 2, -(w as i32) / 2, |px, py| {
        let (x, y) = (px as f32 + 0.5 - 28.0, py as f32 + 0.5 - 28.0);
        let n = fbm([x * 0.09 + 5.0, y * 0.09, t * 1.5]);
        let d = x.hypot(y) / r + (n - 0.5) * 0.9;
        let v = 0.66 + 0.18 * n - (x + y) * 0.004;
        [v, v * 0.97, v * 0.93, (1.0 - smooth(0.35, 1.0, d)) * 0.55 * (1.0 - t * 0.85)]
    })
}
/// The soft shadow of a small cloud. The game draws it four times as large.
pub fn cloud() -> Picture {
    let (w, h) = (256usize, 128usize);
    Picture::new(w, h, -(w as i32) / 2, -(h as i32) / 2, |px, py| {
        let (x, y) = ((px as f32 + 0.5) / 128.0 - 1.0, (py as f32 + 0.5) / 64.0 - 1.0);
        let n = fbm([x * 2.2 + 9.0, y * 2.2, 3.0]);
        let d = x.hypot(y) + (n - 0.5) * 0.7;
        [1.0, 1.0, 1.0, (1.0 - smooth(0.1, 0.92, d)) * (1.0 - smooth(0.75, 0.98, x.hypot(y)))]
    })
}
/// A limb: from where to where, half its width at both ends, and its colour.
type Limb = ([f32; 2], [f32; 2], f32, f32, V);
/// A gull or a stork seen from above and the side, wings up, level, down and
/// level again.
pub fn bird(stork: bool, dir: usize, frame: usize) -> Picture {
    let (w, h) = (72usize, 60usize);
    let turn = dir as f32 * std::f32::consts::FRAC_PI_4;
    let (f, r) = ([turn.cos(), turn.sin()], [-turn.sin(), turn.cos()]);
    let lift = [0.55, 0.12, -0.32, 0.12][frame];
    let k = if stork { 26.0 } else { 19.0 };
    // Forward, to the right and up, as the city is seen.
    let at = |a: f32, b: f32, up: f32| {
        let (x, y) = (f[0] * a + r[0] * b, f[1] * a + r[1] * b);
        [(x - y) * k * 0.72, (x + y) * k * 0.36 - up * k * 0.8]
    };
    let (white, grey, black, red) = (hex(0xF8F6F0), hex(0xC2C8CE), hex(0x2A2A30), hex(0xC8482A));
    // From, to, half widths at both ends, and colour.
    let mut parts: Vec<Limb> = vec![];
    let mut add = |a: [f32; 3], b: [f32; 3], p: f32, q: f32, c: V| {
        parts.push((at(a[0], a[1], a[2]), at(b[0], b[1], b[2]), p, q, c));
    };
    let long = if stork { 1.0 } else { 0.0 };
    if stork {
        add([-0.3, 0.05, 0.0], [-0.95, 0.05, -0.05], 0.9, 0.7, red);
        add([0.7, 0.0, 0.05], [1.05, 0.0, 0.0], 0.9, 0.5, red);
    }
    add([-0.42, 0.0, 0.0], [-0.65 + long * 0.1, 0.0, 0.0], 2.4, 1.8, if stork { white } else { grey });
    add([-0.4, 0.0, 0.0], [0.3, 0.0, 0.0], 2.6, 2.6, white);
    add([0.3, 0.0, 0.0], [0.5 + long * 0.22, 0.0, 0.05], 2.0, 1.4, white);
    for side in [-1.0, 1.0] {
        let (mid, tip) = ([0.16, side * 0.55, lift * 0.7], [-0.12, side * 1.15, lift * 1.15]);
        add([0.05, 0.0, 0.05], mid, 2.6, 2.4, if stork { white } else { grey });
        add(mid, tip, 2.4, 0.9, if stork { black } else { grey });
        if stork {
            add([-0.2, side * 0.12, 0.0], [-0.12, side * 0.6, lift * 0.7], 1.6, 1.6, black);
        }
        add([-0.03, side * 0.98, lift], tip, 1.4, 0.8, black);
    }
    limbs(w, h, &parts, 0.22)
}
/// Limbs one over the other, around the middle. The lower edge of each lies in
/// its own shade.
fn limbs(w: usize, h: usize, parts: &[Limb], dark: f32) -> Picture {
    Picture::new(w, h, -(w as i32) / 2, -(h as i32) / 2, |px, py| {
        let p = [px as f32 + 0.5 - w as f32 / 2.0, py as f32 + 0.5 - h as f32 / 2.0];
        let mut out = [0.0; 4];
        for (a, b, wa, wb, c) in parts {
            let (pa, ba) = ([p[0] - a[0], p[1] - a[1]], [b[0] - a[0], b[1] - a[1]]);
            let t = ((pa[0] * ba[0] + pa[1] * ba[1]) / (ba[0] * ba[0] + ba[1] * ba[1]).max(1e-4)).clamp(0.0, 1.0);
            let d = (pa[0] - ba[0] * t).hypot(pa[1] - ba[1] * t) - (wa + (wb - wa) * t);
            let cover = smooth(0.7, -0.7, d);
            let shade = 1.0 - dark * smooth(-0.5, 2.0, pa[1] - ba[1] * t);
            let all = cover + out[3] * (1.0 - cover);
            if all > 0.0 {
                for i in 0..3 {
                    out[i] = (c[i] * shade * cover + out[i] * out[3] * (1.0 - cover)) / all;
                }
            }
            out[3] = all;
        }
        out
    })
}

/// Half the width of a fish, `a` from its nose at 1 towards its tail at -0.85.
fn girth(a: f32) -> f32 {
    if !(-0.85..1.0).contains(&a) {
        return 0.0;
    }
    let s = (1.0 - a) / 1.85;
    0.92 * s.powf(0.62) * (1.0 - s).powf(1.15) + 0.045
}
/// The mean of many looks at each pixel, for shapes with fine edges.
fn fine(w: usize, h: usize, look: impl Fn(f32, f32) -> [f32; 4] + Sync) -> Picture {
    const N: usize = 5;
    Picture::new(w, h, -(w as i32) / 2, -(h as i32) / 2, |px, py| {
        let mut sum = [0.0; 4];
        for i in 0..N * N {
            let at = |p: usize, i: usize, of: usize| p as f32 + (i as f32 + 0.5) / N as f32 - of as f32 / 2.0;
            let c = look(at(px, i % N, w), at(py, i / N, h));
            (0..3).for_each(|k| sum[k] += c[k] * c[3]);
            sum[3] += c[3];
        }
        let all = sum[3].max(1e-6);
        [sum[0] / all, sum[1] / all, sum[2] / all, sum[3] / (N * N) as f32]
    })
}
/// A fish under the water, seen from above: thickest behind the head, slender
/// before the forked tail, and bent as the tail beats.
pub fn fish(dir: usize, frame: usize) -> Picture {
    let turn = dir as f32 * std::f32::consts::FRAC_PI_4;
    let (sin, cos) = turn.sin_cos();
    let beat = [0.0, 1.0, 0.0, -1.0][frame];
    let (back, side, fin) = (hex(0x103A50), hex(0x86B8BC), hex(0x1F5468));
    fine(60, 44, |sx, sy| {
        let (p, q) = (sx / 12.0, sy / 8.0);
        let (x, y) = ((p + q) / 2.0, (q - p) / 2.0);
        let (a, b) = (x * cos + y * sin, y * cos - x * sin);
        let behind = (0.25 - a).max(0.0);
        let b = (b - beat * 0.17 * behind * behind).abs();
        let w = girth(a);
        if b < w {
            let k = smooth(0.35, 1.0, b / w) * 0.6;
            let c = [0, 1, 2].map(|i| back[i] * (1.0 - k) + side[i] * k);
            return [c[0], c[1], c[2], 1.0];
        }
        // How far along the tail, and along the fins behind the head.
        let k = (-0.7 - a) / 0.5;
        let tail = (0.0..1.0).contains(&k) && b < 0.05 + 0.36 * k && b > (k - 0.5) * 0.5;
        let k = (0.4 - a) / 0.42;
        let fins = (0.0..1.0).contains(&k) && b < w + 0.26 * k && b > w + 0.3 * (k - 0.5);
        [fin[0], fin[1], fin[2], if tail || fins { 0.85 } else { 0.0 }]
    })
}
/// A silver fish out of the water, seen from the side: nose up at first and nose
/// down at last.
pub fn leap(left: bool, frame: usize) -> Picture {
    let (sin, cos) = [-0.95f32, -0.5, 0.0, 0.5, 0.95][frame].sin_cos();
    let way = if left { -1.0 } else { 1.0 };
    let (back, belly, fin) = (hex(0x2F5A70), hex(0xEEF5F3), hex(0x6C94A0));
    fine(48, 40, |sx, sy| {
        let (x, y) = (sx * way / 11.0, sy / 11.0);
        let (a, b) = (x * cos + y * sin, y * cos - x * sin);
        // Bent like a bow.
        let b = b - a * a * 0.16;
        let w = girth(a) * 1.05;
        let mut c = fin;
        let mut there = 0.95;
        if b.abs() < w {
            let k = smooth(-0.45, 0.15, b / w);
            c = [0, 1, 2].map(|i| back[i] * (1.0 - k) + belly[i] * k);
            // The eye, and the edge of the gill.
            if (a - 0.72).hypot(b + 0.05) < 0.075 {
                c = hex(0x101C22);
            } else if (a - 0.48 + b * b * 1.5).abs() < 0.03 {
                c = c.map(|v| v * 0.72);
            }
        } else {
            let k = (-0.7 - a) / 0.5;
            let tail = (0.0..1.0).contains(&k) && b.abs() < 0.05 + 0.42 * k && b.abs() > (k - 0.45) * 0.55;
            let k = (0.3 - a) / 0.6;
            let above = (0.0..1.0).contains(&k) && b < 0.0 && b > -w - 0.24 * (k * std::f32::consts::PI).sin();
            let k = (0.0 - a) / 0.35;
            let below = (0.0..1.0).contains(&k) && b > 0.0 && b < w + 0.18 * k;
            if !(tail || above || below) {
                there = 0.0;
            }
        }
        [c[0], c[1], c[2], there]
    })
}
/// Rings that run out where something broke the water.
pub fn ring(frame: usize) -> Picture {
    let (w, h) = (96usize, 48usize);
    let far = 0.18 + frame as f32 * 0.15;
    Picture::new(w, h, -(w as i32) / 2, -(h as i32) / 2, |px, py| {
        let (x, y) = ((px as f32 + 0.5) / 48.0 - 1.0, (py as f32 + 0.5) / 24.0 - 1.0);
        let d = x.hypot(y);
        let line = |r: f32, half: f32| smooth(half, 0.0, (d - r).abs());
        let v = line(far, 0.07) + line(far * 0.55, 0.06) * 0.6;
        [0.86, 0.96, 0.95, (v * smooth(1.0, 0.85, d)).min(1.0)]
    })
}
/// A crest that catches the light: a thin bow, thick in the middle.
pub fn crest(version: usize) -> Picture {
    let (w, h) = (88usize, 26usize);
    let seed = version as f32 * 7.0;
    Picture::new(w, h, -(w as i32) / 2, -(h as i32) / 2, |px, py| {
        let (x, y) = ((px as f32 + 0.5) / 44.0 - 1.0, py as f32 + 0.5 - 13.0);
        let line = |shift: f32, long: f32, bow: f32| {
            let u = (x - shift) / long;
            let rise = bow * u * u + (fbm([x * 2.5 + seed, shift, 2.0]) - 0.5) * 5.0 - bow * 0.4;
            let half = 1.7 * (1.0 - u * u).max(0.0) + 0.05;
            // Sharp above, and soft where the wave falls away below.
            let d = y - rise;
            let v = if d < 0.0 { smooth(-half, 0.0, d) } else { smooth(half * 2.6, 0.0, d) };
            v * smooth(1.0, 0.5, u.abs())
        };
        let v = line(-0.12, 0.8, 6.0).max(line(0.45, 0.42, -4.0) * 0.6);
        [0.88, 0.97, 0.96, v.min(1.0)]
    })
}
/// The sun on a ripple.
pub fn glint(version: usize) -> Picture {
    let (w, h) = (30usize, 12usize);
    Picture::new(w, h, -(w as i32) / 2, -(h as i32) / 2, |px, py| {
        let (x, y) = (px as f32 + 0.5 - 15.0, py as f32 + 0.5 - 6.0);
        let dash = |cx: f32, cy: f32, long: f32| {
            let u = ((x - cx) / long).abs();
            smooth(1.5 * (1.0 - u * u).max(0.0) + 0.01, 0.0, (y - cy).abs()) * smooth(1.0, 0.6, u)
        };
        let v = match version {
            0 => dash(0.0, 0.0, 9.0),
            1 => dash(-4.0, -1.5, 6.0).max(dash(5.0, 1.5, 7.0)),
            _ => dash(3.0, -2.0, 7.0).max(dash(-5.0, 2.0, 5.0) * 0.8),
        };
        [1.0, 1.0, 0.94, v]
    })
}
