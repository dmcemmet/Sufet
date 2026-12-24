//! Interface art: carved cedar, bronze and papyrus.
use crate::trace::*;

fn hex(v: u32) -> V {
    [(v >> 16 & 255) as f32 / 255.0, (v >> 8 & 255) as f32 / 255.0, (v & 255) as f32 / 255.0]
}
fn out(c: V, a: f32) -> [f32; 4] {
    [c[0].clamp(0.0, 1.0), c[1].clamp(0.0, 1.0), c[2].clamp(0.0, 1.0), a]
}
/// Noise that repeats every `CENTRE` units, with this many cells along each axis,
/// so that the middle of a frame can be tiled without a seam.
fn cells(x: f32, y: f32, nx: i32, ny: i32, seed: i32) -> f32 {
    let (u, v) = ((x - BORDER as f32) / CENTRE as f32 * nx as f32, (y - BORDER as f32) / CENTRE as f32 * ny as f32);
    let (i, j) = (u.floor(), v.floor());
    let f = |t: f32| t * t * (3.0 - 2.0 * t);
    let (a, b) = (f(u - i), f(v - j));
    let h = |di: i32, dj: i32| hash((i as i32 + di).rem_euclid(nx), (j as i32 + dj).rem_euclid(ny), seed);
    let l = |p: f32, q: f32, t: f32| p + (q - p) * t;
    l(l(h(0, 0), h(1, 0), a), l(h(0, 1), h(1, 1), a), b)
}
fn wood(x: f32, y: f32, k: f32) -> V {
    let (x, y) = (x / k, y / k);
    let g = cells(x, y, 2, 21, 1) * 0.6 + cells(x, y, 7, 64, 7) * 0.4;
    let ring = ((cells(x, y, 1, 4, 3) * 16.0).sin() * 0.5 + 0.5) * 0.25;
    mix(hex(0x5B3820), hex(0x8A5A34), (g * 0.8 + ring).clamp(0.0, 1.0))
}
fn papyrus(x: f32, y: f32, k: f32) -> V {
    let (x, y) = (x / k, y / k);
    let weave = (cells(x, y, 48, 3, 2) + cells(x, y, 3, 48, 4)) * 0.5;
    let stain = cells(x, y, 2, 2, 9) * 0.6 + cells(x, y, 5, 5, 10) * 0.4;
    mix(hex(0xE2CF9F), hex(0xF1E4C1), (weave * 0.6 + stain * 0.4).clamp(0.0, 1.0))
}
/// A bevelled edge: brightness by distance from the border, lit from the upper left.
fn bevel(x: f32, y: f32, w: f32, h: f32, b: f32) -> f32 {
    let (l, t, r, d) = (x, y, w - x, h - y);
    let m = l.min(t).min(r).min(d);
    if m >= b {
        0.0
    } else if m == l || m == t {
        1.0 - m / b * 0.4
    } else {
        -(1.0 - m / b * 0.4)
    }
}

/// A row of petals, blue and red by turns, with a rosette in each corner. Edges
/// run from 2.5 to 12.5 and the row repeats every 32.
fn inlay(x: f32, y: f32, f: f32, edge: f32) -> V {
    let (ivory, gold) = (hex(0xEBDAB0), hex(0xB8873A));
    let (dx, dy) = (x.min(f - x), y.min(f - y));
    if dx.max(dy) < 13.0 {
        let (u, v) = (dx - 7.5, dy - 7.5);
        let r = u.hypot(v);
        let petal = 3.2 + 1.5 * (v.atan2(u) * 8.0).cos();
        return if r < 1.3 {
            hex(0xA8402A)
        } else if r < petal {
            ivory
        } else {
            mul(gold, 0.8)
        };
    }
    let t = (if dx < dy { y } else { x }) - BORDER as f32;
    let i = (t / 16.0).floor();
    let u = (t - (i + 0.5) * 16.0) / 7.0;
    let v = (edge - 2.5) / 10.0;
    // A tongue: straight sides with a round end.
    let d = if v < 0.45 { u.abs() } else { u.hypot((v - 0.45) * 1.7) };
    if d < 0.68 {
        let c = if (i as i32).rem_euclid(2) == 0 { hex(0x2E5E86) } else { hex(0x9C3A2A) };
        add(c, [(0.5 - v) * 0.12; 3])
    } else if d < 0.98 {
        ivory
    } else {
        mul(gold, 0.72)
    }
}

/// Names, at tile width 128 and 64. All nine-slices share a 24-pixel border at
/// double size.
pub const PANELS: &[&str] =
    &["panel", "wood", "inset", "button", "button_hover", "button_down", "button_off", "slot", "slot_on", "tip", "bar"];
pub const BORDER: usize = 24;
pub const CENTRE: usize = 128;

pub fn panel(kind: &str, k: f32) -> Picture {
    let n = ((2 * BORDER + CENTRE) as f32 * k) as usize;
    let f = n as f32;
    Picture::new(n, n, 0, 0, |px, py| {
        let (x, y) = (px as f32 + 0.5, py as f32 + 0.5);
        let edge = x.min(y).min(f - x).min(f - y) / k;
        let b = |w: f32| bevel(x, y, f, f, w * k);
        match kind {
            // Papyrus in a frame of ivory petals inlaid with colour, as on the
            // furniture from Nimrud and Arslan Tash.
            "panel" => {
                if edge > 15.0 {
                    let shade = ((20.0 - edge) / 5.0).clamp(0.0, 1.0);
                    out(mul(papyrus(x, y, k), 1.0 - 0.3 * shade), 1.0)
                } else if edge > 12.5 {
                    let inner = bevel(x - 12.5 * k, y - 12.5 * k, f - 25.0 * k, f - 25.0 * k, 2.5 * k);
                    out(add(hex(0xC79A45), [inner * 0.2; 3]), 1.0)
                } else if edge < 2.5 {
                    out(add(wood(x, y, k), [b(2.5) * 0.2; 3]), 1.0)
                } else {
                    out(inlay(x / k, y / k, f / k, edge), 1.0)
                }
            }
            "wood" | "bar" => {
                let c = wood(x, y, k);
                // Teeth of ivory let into the cedar.
                let t = if x.min(f - x) < y.min(f - y) { y } else { x } / k;
                let tooth = ((t - BORDER as f32) / 8.0).rem_euclid(1.0);
                let into = edge - 4.5;
                let c = if (0.0..5.0).contains(&into) && (tooth - 0.5).abs() * 2.0 < 1.0 - into / 5.0 {
                    mix(c, hex(0xE6D2A2), 0.85)
                } else if (edge - 3.8).abs() < 0.7 {
                    mix(c, hex(0xD9AE57), 0.8)
                } else {
                    add(c, [b(3.0) * 0.16; 3])
                };
                out(c, 1.0)
            }
            "inset" => out(add(mul(wood(x, y, k), 0.42), [-b(3.0) * 0.12; 3]), 1.0),
            "tip" => out(if edge < 1.5 { hex(0x5B3820) } else { papyrus(x, y, k) }, 1.0),
            "slot" | "slot_on" => {
                let on = kind == "slot_on";
                let c = if on { mix(papyrus(x, y, k), hex(0xF3C766), 0.45) } else { mul(papyrus(x, y, k), 0.88) };
                let rim = if on { hex(0xE9B443) } else { hex(0x7A5230) };
                out(if edge < 3.0 { add(rim, [b(3.0) * if on { 0.15 } else { -0.18 }; 3]) } else { c }, 1.0)
            }
            _ => {
                let (base, lift) = match kind {
                    "button" => (hex(0xC9A766), 1.0),
                    "button_hover" => (hex(0xE2C078), 1.0),
                    "button_down" => (hex(0xB08C4C), -1.0),
                    _ => (hex(0x9E9078), 0.35),
                };
                let g = cells(x / k, y / k, 4, 40, 5) - 0.5;
                let c = add(base, [g * 0.07 + b(5.0) * 0.2 * lift; 3]);
                out(if edge < 1.4 { hex(0x4A2D18) } else { c }, 1.0)
            }
        }
    })
}

pub const SYMBOLS: &[&str] = &[
    "pause",
    "play",
    "fast",
    "faster",
    "undo",
    "clear",
    "road",
    "close",
    "check",
    "warn",
    "plus",
    "minus",
    "gear",
    "coin",
    "person",
    "sun",
    "rain",
    "wind",
    "up",
    "down",
    "left",
    "right",
    "scroll",
    "eye",
    "ship",
    "jar",
    "mood_good",
    "mood_fair",
    "mood_bad",
    "map",
    "pillar",
    "shield",
    "great",
    "star",
    "serpent",
    "storm",
];

/// Signs drawn from distance fields in a unit square, -1..1.
pub fn symbol(name: &str, k: f32) -> Picture {
    let n = (44.0 * k) as usize;
    let seg = |p: [f32; 2], a: [f32; 2], b: [f32; 2]| {
        let (pa, ba) = ([p[0] - a[0], p[1] - a[1]], [b[0] - a[0], b[1] - a[1]]);
        let h = ((pa[0] * ba[0] + pa[1] * ba[1]) / (ba[0] * ba[0] + ba[1] * ba[1])).clamp(0.0, 1.0);
        (pa[0] - ba[0] * h).hypot(pa[1] - ba[1] * h)
    };
    let boxd = |p: [f32; 2], c: [f32; 2], r: [f32; 2]| {
        let q = [(p[0] - c[0]).abs() - r[0], (p[1] - c[1]).abs() - r[1]];
        q[0].max(0.0).hypot(q[1].max(0.0)) + q[0].max(q[1]).min(0.0)
    };
    // A triangle pointing right, centred at x.
    let tri = move |p: [f32; 2], x: f32| ((p[0] - x) * 0.6 + p[1].abs() * 0.8 - 0.3).max(-(p[0] - x) - 0.35);
    let ink = hex(0x3B2314);
    let bronze = hex(0xD9A441);
    let shape = move |p: [f32; 2]| -> (f32, V) {
        let r = p[0].hypot(p[1]);
        let line = |v: f32, w: f32| v - w;
        match name {
            "pause" => (boxd(p, [-0.28, 0.0], [0.14, 0.5]).min(boxd(p, [0.28, 0.0], [0.14, 0.5])), ink),
            "play" => (tri(p, -0.05), ink),
            "fast" => (tri(p, -0.35).min(tri(p, 0.3)), ink),
            "faster" => (tri(p, -0.55).min(tri(p, 0.0)).min(tri(p, 0.55)), ink),
            "undo" => {
                let arc = if p[1] > -0.1 || p[0] > 0.0 {
                    ((p[0] - 0.05).hypot(p[1] - 0.05) - 0.42).abs() - 0.10
                } else {
                    9.0
                };
                let head = tri([-(p[0] + 0.36), p[1] + 0.32], -0.05);
                (arc.min(head), ink)
            }
            "clear" => {
                let handle = line(seg(p, [-0.6, 0.6], [0.25, -0.25]), 0.09);
                let head = line(seg(p, [-0.05, -0.62], [0.62, 0.05]), 0.13 - (p[0] + p[1]).abs() * 0.05);
                if head < handle { (head, hex(0x707A80)) } else { (handle, hex(0x8A5A34)) }
            }
            "road" => {
                let d = boxd([p[0] + p[1] * 0.45, p[1]], [0.0, 0.0], [0.36, 0.72]);
                let mark = (p[0] + p[1] * 0.45).abs() < 0.06 && (p[1] * 2.6).fract().abs() < 0.55;
                (d, if mark { hex(0x9A7A4C) } else { hex(0xE0C592) })
            }
            "close" => (
                line(seg(p, [-0.45, -0.45], [0.45, 0.45]).min(seg(p, [0.45, -0.45], [-0.45, 0.45])), 0.13),
                hex(0x8E2F20),
            ),
            "check" => (
                line(seg(p, [-0.5, 0.05], [-0.12, 0.42]).min(seg(p, [-0.12, 0.42], [0.55, -0.42])), 0.13),
                hex(0x3F7A36),
            ),
            "warn" => {
                let t = (p[0].abs() * 0.88 - p[1] * 0.48 - 0.36).max(p[1] - 0.62);
                let bang = line(seg(p, [0.0, -0.28], [0.0, 0.18]), 0.09).min((p[0]).hypot(p[1] - 0.42) - 0.1);
                (t, if bang < 0.0 { ink } else { hex(0xF0B030) })
            }
            "plus" => (boxd(p, [0.0, 0.0], [0.5, 0.12]).min(boxd(p, [0.0, 0.0], [0.12, 0.5])), ink),
            "minus" => (boxd(p, [0.0, 0.0], [0.5, 0.12]), ink),
            "gear" => {
                let a = p[1].atan2(p[0]);
                ((r - 0.5 - 0.12 * (a * 8.0).cos().signum() * 0.8).max(0.2 - r), ink)
            }
            "coin" => {
                // Weighed silver: a cut ingot with a stamp.
                let d = r - 0.62 + noise([p[0] * 3.0, p[1] * 3.0, 0.0]) * 0.12;
                let stamp = (r - 0.3).abs() < 0.05 || seg(p, [-0.2, 0.0], [0.2, 0.0]) < 0.05;
                (d, if stamp { hex(0x8C949A) } else { mix(hex(0xDDE3E6), hex(0xA9B2B8), (p[0] + p[1]) * 0.5 + 0.5) })
            }
            "person" => ((p[0].hypot(p[1] + 0.36) - 0.24).min(boxd(p, [0.0, 0.34], [0.2, 0.18]) - 0.16), hex(0xB5532F)),
            "sun" => {
                let a = p[1].atan2(p[0]);
                (r - 0.36 - 0.22 * (a * 8.0).cos().max(0.0).powi(3), hex(0xF2B632))
            }
            "rain" => {
                let cloud = (p[0] + 0.25).hypot(p[1] + 0.2).min((p[0] - 0.2).hypot(p[1] + 0.28) - 0.05) - 0.3;
                let drops = [-0.35, 0.0, 0.35]
                    .iter()
                    .map(|x| line(seg(p, [*x, 0.25], [x - 0.12, 0.6]), 0.06))
                    .fold(9.0, f32::min);
                if cloud < drops { (cloud, hex(0xE8EEF2)) } else { (drops, hex(0x5BA5D6)) }
            }
            "wind" => {
                let d = [-0.35f32, 0.0, 0.35]
                    .iter()
                    .enumerate()
                    .map(|(i, y)| {
                        line(
                            (p[1] - y - 0.09 * (p[0] * 5.0 + i as f32).sin())
                                .abs()
                                .max(p[0].abs() - 0.62 + 0.12 * i as f32),
                            0.055,
                        )
                    })
                    .fold(9.0, f32::min);
                (d, hex(0xE8EEF2))
            }
            "up" => (tri([-p[1], p[0]], 0.0), ink),
            "down" => (tri([p[1], p[0]], 0.0), ink),
            "left" => (tri([-p[0], p[1]], 0.0), ink),
            "right" => (tri(p, 0.0), ink),
            "scroll" => {
                let d = boxd(p, [0.0, 0.0], [0.4, 0.56]);
                let text = (p[1] * 3.6).fract().abs() < 0.3 && p[0].abs() < 0.28 && p[1].abs() < 0.42;
                let roll = boxd(p, [0.0, -0.58], [0.52, 0.09]).min(boxd(p, [0.0, 0.58], [0.52, 0.09]));
                if roll < 0.0 { (roll, bronze) } else { (d.min(roll), if text { ink } else { hex(0xF0E2BD) }) }
            }
            "eye" => {
                let lid = (p[0].hypot(p[1] + 0.42) - 0.78).max(p[0].hypot(p[1] - 0.42) - 0.78);
                (
                    lid,
                    if r < 0.12 {
                        ink
                    } else if r < 0.27 {
                        hex(0x2D6C9A)
                    } else {
                        hex(0xF6F0E0)
                    },
                )
            }
            "ship" => {
                let hull = (p[0].hypot(p[1] + 0.35) - 0.9).max(0.22 - p[1]).max(p[0].abs() - 0.72);
                let prow = line(seg(p, [0.62, 0.3], [0.74, -0.02]).min(seg(p, [-0.62, 0.3], [-0.74, 0.02])), 0.07);
                let sail = boxd(p, [0.0, -0.28], [0.42 - (p[1] + 0.28).abs() * 0.12, 0.33]);
                let mast = line(seg(p, [0.0, -0.75], [0.0, 0.3]), 0.045);
                if sail < 0.0 {
                    (sail, if (p[0] * 4.0).rem_euclid(1.0) < 0.5 { hex(0x8E3A80) } else { hex(0xF4ECDC) })
                } else {
                    (hull.min(prow).min(mast), hex(0x7A4A28))
                }
            }
            "jar" => {
                let body = (p[0] / 0.40).hypot((p[1] - 0.08) / 0.56) - 1.0;
                let neck = boxd(p, [0.0, -0.52], [0.13, 0.16]).min(boxd(p, [0.0, -0.68], [0.2, 0.05]));
                let grip = ((p[0].abs() - 0.24).hypot(p[1] + 0.42) - 0.17).abs() - 0.05;
                let band = (p[1] - 0.02).abs() < 0.06 || (p[1] - 0.22).abs() < 0.03;
                ((body * 0.4).min(neck).min(grip), if band { hex(0x5A2A1A) } else { hex(0xC0683C) })
            }
            "map" => {
                let d = boxd(p, [0.0, 0.0], [0.66, 0.5]);
                // A coast across the sheet, and a road of dots over the sea.
                let coast = p[1] - 0.1 - 0.16 * (p[0] * 5.0).sin();
                let route = (p[0] * 3.4).rem_euclid(1.0) < 0.5 && (p[1] - p[0] * 0.2 + 0.26).abs() < 0.055;
                let c = if d > -0.09 {
                    hex(0xE8D4A0)
                } else if route {
                    hex(0xA8322A)
                } else if coast.abs() < 0.04 {
                    ink
                } else if coast > 0.0 {
                    hex(0xD9BE7E)
                } else {
                    hex(0x6FA9C4)
                };
                (d, c)
            }
            "pillar" => {
                let q = [p[0].abs(), p[1]];
                let shaft = boxd(p, [0.0, 0.2], [0.15, 0.44]);
                let slab = boxd(p, [0.0, -0.66], [0.5, 0.07]).min(boxd(p, [0.0, 0.68], [0.36, 0.08]));
                let curl = (q[0] - 0.3).hypot(q[1] + 0.33) - 0.25;
                let hole = (q[0] - 0.3).hypot(q[1] + 0.33);
                let d = shaft.min(slab).min(curl).min(boxd(p, [0.0, -0.45], [0.3, 0.16]));
                let c = if hole < 0.07 || (0.13..0.17).contains(&hole) { hex(0x9A4A2A) } else { hex(0xF0E2BD) };
                (d, c)
            }
            "shield" => {
                let ring = (r - 0.42).abs() < 0.05;
                let a = (p[1].atan2(p[0]) * 8.0).cos() > 0.0;
                let c = if r < 0.16 {
                    hex(0xE3B04A)
                } else if ring {
                    hex(0xF0E2BD)
                } else if r > 0.48 && a {
                    hex(0xC24A32)
                } else {
                    hex(0x9C3226)
                };
                (r - 0.68, c)
            }
            "great" => {
                // A great house with a tower.
                let low = boxd(p, [0.1, 0.32], [0.58, 0.32]);
                let high = boxd(p, [-0.24, -0.06], [0.26, 0.6]);
                let teeth = boxd([(p[0] + 0.24).abs() - 0.17, p[1]], [0.0, -0.7], [0.09, 0.09]);
                let door = boxd(p, [0.32, 0.46], [0.11, 0.18]) < 0.0;
                let window = boxd(p, [-0.24, -0.28], [0.08, 0.1]) < 0.0;
                let band = (p[1] + 0.52).abs() < 0.05 || (p[1] - 0.1).abs() < 0.04;
                let c = if door || window {
                    ink
                } else if band {
                    hex(0x8E3A80)
                } else {
                    hex(0xF0E2BD)
                };
                (low.min(high).min(teeth), c)
            }
            // The star of Astarte.
            "star" => {
                let a = p[1].atan2(p[0]);
                let d = r - 0.3 - 0.4 * (a * 4.0).cos().abs().powi(6);
                (d, if r < 0.13 { hex(0xC24A6A) } else { hex(0xF2C64A) })
            }
            // The serpent of Eshmun on his staff.
            "serpent" => {
                let staff = line(seg(p, [0.0, -0.7], [0.0, 0.72]), 0.055);
                let x = 0.27 * (p[1] * 5.6).sin();
                let body = ((p[0] - x).abs() * 0.62 - 0.085).max(p[1].abs() - 0.52);
                let head = (p[0] - 0.12).hypot((p[1] + 0.56) * 1.3) - 0.14;
                let snake = body.min(head);
                // The snake passes before the staff and behind it by turns.
                let front = (p[1] * 5.6).cos() > 0.0;
                if snake < 0.0 && (front || staff > 0.0) {
                    (snake, hex(0x4F9A6C))
                } else {
                    (staff.min(snake), if staff < 0.0 { hex(0xC0853A) } else { hex(0x4F9A6C) })
                }
            }
            // The storm of Baal.
            "storm" => {
                let cloud = (p[0] + 0.28).hypot(p[1] + 0.3).min((p[0] - 0.22).hypot(p[1] + 0.36) - 0.06) - 0.3;
                let cloud = cloud.min(boxd(p, [0.0, -0.12], [0.46, 0.08]));
                let bolt = seg(p, [0.12, -0.1], [-0.12, 0.24]).min(seg(p, [-0.12, 0.24], [0.14, 0.24])).min(seg(
                    p,
                    [0.14, 0.24],
                    [-0.08, 0.7],
                ));
                if cloud < 0.0 { (cloud, hex(0x8FA0B4)) } else { (cloud.min(line(bolt, 0.075)), hex(0xF5BE36)) }
            }
            face => {
                let (c, curve) = match face {
                    "mood_good" => (hex(0x86B04A), 0.5),
                    "mood_fair" => (hex(0xE6BD48), 0.0),
                    _ => (hex(0xCC5A3C), -0.5),
                };
                let eyes = (p[0].abs() - 0.22).hypot(p[1] + 0.16) < 0.085;
                let m = p[1] - 0.26 - curve * (0.12 - p[0] * p[0] * 1.6);
                let mouth = m.abs() < 0.05 && p[0].abs() < 0.32;
                (r - 0.62, if eyes || mouth { ink } else { c })
            }
        }
    };
    Picture::new(n, n, 0, 0, |px, py| {
        let (mut c, mut a) = ([0.0; 3], 0.0);
        for s in 0..16 {
            let x = (px as f32 + ((s % 4) as f32 + 0.5) / 4.0) / n as f32 * 2.0 - 1.0;
            let y = (py as f32 + ((s / 4) as f32 + 0.5) / 4.0) / n as f32 * 2.0 - 1.0;
            let (d, col) = shape([x, y]);
            if d < 0.0 {
                // Coloured signs get a dark rim so they read on any ground.
                let rim = d > -0.06 && col != ink;
                c = add(c, if rim { mul(col, 0.45) } else { col });
                a += 1.0;
            }
        }
        if a > 0.0 { out(mul(c, 1.0 / a), a / 16.0) } else { [0.0; 4] }
    })
}

/// Shrink a sprite into a square icon, centred.
pub fn icon(p: &Picture, size: usize) -> Picture {
    let k = (p.w as f32 / size as f32).max(p.h as f32 / size as f32);
    let (ox, oy) = ((size as f32 - p.w as f32 / k) / 2.0, (size as f32 - p.h as f32 / k) / 2.0);
    let mut o = Picture::new(size, size, 0, 0, |x, y| {
        let (x0, y0) = ((x as f32 - ox) * k, (y as f32 - oy) * k);
        let (mut c, mut a, mut n) = ([0.0; 3], 0.0, 0.0);
        let steps = (k.ceil() as i32 * 2).max(2);
        for j in 0..steps {
            for i in 0..steps {
                let (sx, sy) = (x0 + k * (i as f32 + 0.5) / steps as f32, y0 + k * (j as f32 + 0.5) / steps as f32);
                n += 1.0;
                if sx >= 0.0 && sy >= 0.0 && (sx as usize) < p.w && (sy as usize) < p.h {
                    let q = p.px[sy as usize * p.w + sx as usize];
                    c = add(c, mul([q[0], q[1], q[2]], q[3]));
                    a += q[3];
                }
            }
        }
        if a > 0.0 { out(mul(c, 1.0 / a), a / n) } else { [0.0; 4] }
    });
    o.sharpen(0.4);
    o
}
