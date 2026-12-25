//! The pictures on the shelves of the build menu. A shelf holds many buildings,
//! so it shows what they are for, not one of them: a fish and grain for food.
use crate::trace::*;
use std::f32::consts::PI;

type P = [f32; 2];

pub const KINDS: &[&str] = &[
    // The shelves.
    "food",
    "water",
    "raw",
    "industry",
    "storage",
    "safety",
    "faith",
    "culture",
    "beauty",
    "army",
    "works",
    // The tools.
    "house",
    "great",
    "road",
    "clear",
    "gate",
    // The advisors.
    "overview",
    "labour",
    "people",
    "treasury",
    "coins",
    "stores",
    "trade",
    "give",
    "ask",
    "demand",
    "war",
    "routes",
    "messages",
    "favour",
    "heroes",
    // The views of the city.
    "city",
    "stench",
    "fire",
    "damage",
    "crime",
    "health",
    "tax",
    "problems",
    "mood_good",
    "mood_fair",
    "mood_bad",
];

fn hex(v: u32) -> V {
    [16, 8, 0].map(|s| ((v >> s) & 255) as f32 / 255.0)
}
fn seg(p: P, a: P, b: P, w: f32) -> f32 {
    let (pa, ba) = ([p[0] - a[0], p[1] - a[1]], [b[0] - a[0], b[1] - a[1]]);
    let h = ((pa[0] * ba[0] + pa[1] * ba[1]) / (ba[0] * ba[0] + ba[1] * ba[1])).clamp(0.0, 1.0);
    (pa[0] - ba[0] * h).hypot(pa[1] - ba[1] * h) - w
}
fn block(p: P, c: P, r: P) -> f32 {
    let q = [(p[0] - c[0]).abs() - r[0], (p[1] - c[1]).abs() - r[1]];
    q[0].max(0.0).hypot(q[1].max(0.0)) + q[0].max(q[1]).min(0.0)
}
fn disc(p: P, c: P, r: f32) -> f32 {
    (p[0] - c[0]).hypot(p[1] - c[1]) - r
}
fn oval(p: P, c: P, r: P) -> f32 {
    (((p[0] - c[0]) / r[0]).hypot((p[1] - c[1]) / r[1]) - 1.0) * r[0].min(r[1])
}
/// An almond from `c` outwards, `a` turned to the right from straight up.
fn petal(p: P, c: P, a: f32, long: f32, half: f32) -> f32 {
    let (x, y) = (p[0] - c[0], p[1] - c[1]);
    let (u, v) = (x * a.cos() + y * a.sin(), y * a.cos() - x * a.sin() + long / 2.0);
    let r = (long * long / 4.0 + half * half) / (2.0 * half);
    (u.abs() + r - half).hypot(v) - r
}
/// Inside a shape with corners given clockwise on the screen.
fn poly(p: P, c: &[P]) -> f32 {
    (0..c.len())
        .map(|i| {
            let (a, b) = (c[i], c[(i + 1) % c.len()]);
            let e = [b[0] - a[0], b[1] - a[1]];
            ((p[0] - a[0]) * e[1] - (p[1] - a[1]) * e[0]) / e[0].hypot(e[1])
        })
        .fold(-9.0, f32::max)
}
/// `p` seen from `c`, turned by `a`.
fn turn(p: P, c: P, a: f32) -> P {
    let (x, y, s, k) = (p[0] - c[0], p[1] - c[1], a.sin(), a.cos());
    [x * k + y * s, y * k - x * s]
}
fn union(d: impl IntoIterator<Item = f32>) -> f32 {
    d.into_iter().fold(9.0, f32::min)
}
fn pick(when: bool, a: u32, b: u32) -> V {
    hex(if when { a } else { b })
}
fn amphora(p: P, c: P, k: f32) -> (f32, V) {
    let q = [(p[0] - c[0]) / k, (p[1] - c[1]) / k];
    let neck = block(q, [0.0, -0.6], [0.12, 0.2]).min(block(q, [0.0, -0.8], [0.2, 0.05]));
    let grip = disc([q[0].abs(), q[1]], [0.2, -0.5], 0.17).abs() - 0.05;
    let d = union([
        oval(q, [0.0, 0.05], [0.42, 0.55]),
        poly(q, &[[-0.2, 0.45], [0.2, 0.45], [0.05, 0.85], [-0.05, 0.85]]),
        neck,
        grip,
    ]);
    (d * k, pick((q[1] + 0.05).abs() < 0.07 || (q[1] - 0.14).abs() < 0.03, 0x5A2A1A, 0xCB7142))
}

/// A head and shoulders.
fn bust(p: P, c: P, k: f32, robe: u32) -> [(f32, V); 3] {
    let q = [(p[0] - c[0]) / k, (p[1] - c[1]) / k];
    let body = oval(q, [0.0, 0.62], [0.5, 0.5]).max(q[1] - 0.62);
    let hair = disc(q, [0.0, -0.2], 0.33).max(q[1] + 0.2);
    [(body * k, hex(robe)), (disc(q, [0.0, -0.16], 0.29) * k, hex(0xD99B6C)), (hair * k, hex(0x3A2418))]
}
fn flame(p: P, c: P, k: f32) -> f32 {
    let q = [(p[0] - c[0]) / k - 0.12 * ((p[1] - 0.4) * 4.0).sin(), (p[1] - c[1]) / k];
    disc(q, [0.0, 0.0], 0.48).min(poly(q, &[[0.05, -1.05], [0.44, -0.18], [-0.44, -0.18]])) * k
}
fn papyrus(p: P) -> Vec<(f32, V)> {
    vec![
        (block(p, [0.0, 0.0], [0.56, 0.7]), hex(0xF6E8C2)),
        (block(p, [0.0, -0.76], [0.72, 0.09]).min(block(p, [0.0, 0.76], [0.72, 0.09])), hex(0xC08A4A)),
    ]
}
/// A mudbrick wall with gaps between the courses.
fn wall(p: P) -> V {
    let row = ((p[1] + 1.0) * 4.0).floor();
    let x = (p[0] * 2.0 + row * 0.5).rem_euclid(1.0);
    pick(x < 0.07 || ((p[1] + 1.0) * 4.0).fract() < 0.13, 0x9A7A50, 0xE4CC98)
}

/// Shapes from back to front: how far outside each a point lies, and its colour.
fn layers(name: &str, p: P) -> Vec<(f32, V)> {
    let m = [p[0].abs(), p[1]];
    match name {
        "food" => food(p),
        "water" => water(p),
        "raw" => raw(p),
        "industry" => industry(p),
        "storage" => {
            let c = [0.24, 0.3];
            let edge = block(p, c, [0.56, 0.48]) > -0.1;
            let cross = seg(p, [-0.3, -0.16], [0.78, 0.76], 0.06) < 0.0;
            vec![(block(p, c, [0.58, 0.5]), pick(edge || cross, 0xA9703A, 0xDDAE6A)), amphora(p, [-0.42, 0.06], 0.88)]
        }
        "safety" => safety(p),
        "faith" => faith(p),
        "culture" => culture(p, m),
        "beauty" => beauty(p),
        "army" => army(p),
        "heroes" => heroes(p),
        "house" => house(p),
        "great" => great(p),
        "road" => road(p),
        "clear" => clear(p),
        "gate" => gate(p),
        "overview" => overview(p),
        "labour" => labour(p),
        "people" => {
            let mut out = bust(p, [-0.5, -0.12], 0.86, 0x3E7CA0).to_vec();
            out.extend(bust(p, [0.5, -0.12], 0.86, 0x5E8E3E));
            out.extend(bust(p, [0.0, 0.18], 1.06, 0xC4583A));
            out
        }
        "treasury" => treasury(p),
        "coins" => coins(p),
        "stores" => stores(p),
        "trade" => trade(p),
        "give" => give(p),
        "ask" => ask(p),
        "demand" => demand(p),
        "war" => war(p),
        "routes" => routes(p),
        "messages" => messages(p),
        "city" => city(p),
        "stench" => stench(p),
        "fire" => vec![
            (flame(p, [0.0, 0.3], 1.16), hex(0xE0561E)),
            (flame(p, [0.02, 0.42], 0.8), hex(0xF7922A)),
            (flame(p, [0.02, 0.54], 0.45), hex(0xFBE07A)),
        ],
        "damage" => {
            let bolt = [[0.06, -0.8], [-0.16, -0.34], [0.14, -0.02], [-0.1, 0.36], [0.1, 0.82]];
            let crack = union(bolt.windows(2).map(|w| seg(p, w[0], w[1], 0.05)))
                .min(seg(p, [0.14, -0.02], [0.5, 0.2], 0.035))
                .min(seg(p, [-0.16, -0.34], [-0.5, -0.24], 0.035));
            vec![(block(p, [0.0, 0.0], [0.82, 0.78]), wall(p)), (crack, hex(0x3B2314))]
        }
        "crime" => crime(p),
        "health" => {
            let lobe = disc(m, [0.36, -0.24], 0.42);
            let tip = poly(p, &[[-0.7, 0.0], [0.0, -0.3], [0.7, 0.0], [0.0, 0.84]]);
            let plus = block(p, [0.0, 0.02], [0.34, 0.11]).min(block(p, [0.0, 0.02], [0.11, 0.34]));
            vec![(lobe.min(tip), hex(0xD63A3A)), (plus + 0.03, hex(0xFFF6E0))]
        }
        "tax" => tax(p),
        "problems" => {
            let sign = poly(p, &[[0.0, -0.84], [0.88, 0.7], [-0.88, 0.7]]) - 0.04;
            let bang = block(p, [0.0, -0.04], [0.06, 0.26]).min(disc(p, [0.0, 0.46], 0.09));
            vec![(sign, hex(0xF6BC2E)), (bang, hex(0x3B2314))]
        }
        "mood_good" => mood_good(p),
        "mood_fair" => mood_fair(p),
        "mood_bad" => mood_bad(p),
        "favour" => favour(p),
        _ => unknown(p),
    }
}

fn food(p: P) -> Vec<(f32, V)> {
    let mut out = vec![];
    for (a, x) in [(-0.42, -0.5), (0.42, 0.42), (0.0, -0.04)] {
        let q = turn(p, [x * 0.35, 0.75], a);
        out.push((seg(q, [0.0, 0.0], [0.0, -0.8], 0.035), hex(0xB98A2E)));
        let grains = (0..4).flat_map(|i| {
            [-1.0f32, 1.0].map(|s| {
                let g = turn(q, [s * 0.1, -0.72 - i as f32 * 0.19], s * 0.5);
                oval(g, [0.0, 0.0], [0.085, 0.14])
            })
        });
        out.push((union(grains).min(oval(q, [0.0, -1.46], [0.07, 0.14])), hex(0xF0BE3C)));
    }
    let f = turn(p, [0.0, 0.42], -0.12);
    let tail = poly(f, &[[0.4, -0.06], [0.88, -0.32], [0.76, 0.02], [0.4, 0.06]]);
    let tail = tail.min(poly(f, &[[0.4, -0.06], [0.76, -0.02], [0.88, 0.32], [0.4, 0.06]]));
    let fin = poly(f, &[[-0.2, -0.2], [0.12, -0.46], [0.24, -0.16]]);
    out.push((tail.min(fin), hex(0x3E7CA0)));
    let body = oval(f, [-0.12, 0.0], [0.66, 0.3]);
    let gill = (disc(f, [-0.72, 0.0], 0.36).abs() < 0.025) && f[0] > -0.6;
    let c = if disc(f, [-0.54, -0.06], 0.06) < 0.0 || gill {
        hex(0x1F3444)
    } else {
        mix(hex(0x4F93B8), hex(0xE6F1F2), ((f[1] + 0.1) * 5.0).clamp(0.0, 1.0))
    };
    out.push((body, c));
    out
}

fn water(p: P) -> Vec<(f32, V)> {
    let drop = |c: P, k: f32| {
        let q = [(p[0] - c[0]) / k, (p[1] - c[1]) / k];
        let d = disc(q, [0.0, 0.2], 0.5).min(poly(q, &[[0.0, -0.86], [0.46, 0.0], [-0.46, 0.0]]));
        let shine = disc(q, [0.0, 0.2], 0.33).abs() < 0.05 && q[0] < -0.12 && q[1] > 0.1;
        (d * k, if shine { hex(0xE8F8FF) } else { mix(hex(0x7CCBEE), hex(0x1F78B4), (q[1] + 0.5).clamp(0.0, 1.0)) })
    };
    vec![drop([0.52, 0.42], 0.55), drop([-0.16, 0.02], 1.05)]
}

/// Cut stone and felled cedar.
fn raw(p: P) -> Vec<(f32, V)> {
    let stone = |x: f32, y: f32, w: f32| {
        let top = poly(p, &[[x - w + 0.14, y - 0.4], [x + w + 0.14, y - 0.4], [x + w, y - 0.22], [x - w, y - 0.22]]);
        let side = poly(p, &[[x + w, y - 0.22], [x + w + 0.14, y - 0.4], [x + w + 0.14, y + 0.12], [x + w, y + 0.26]]);
        [(block(p, [x, y + 0.02], [w, 0.24]), hex(0xB9B2A4)), (side, hex(0x8C8578)), (top, hex(0xE2DCCE))]
    };
    let mut out = stone(0.36, 0.56, 0.42).to_vec();
    out.extend(stone(0.26, -0.06, 0.34));
    for c in [[-0.62, 0.56], [-0.02, 0.56], [-0.32, 0.04]] {
        let r = disc(p, c, 0.0);
        let c = if r > 0.24 { hex(0x7A4A28) } else { pick((r * 11.0).fract() < 0.3, 0xC48A4E, 0xE9C083) };
        out.push((r - 0.31, c));
    }
    out
}

fn industry(p: P) -> Vec<(f32, V)> {
    let top = poly(p, &[[-0.55, 0.02], [0.8, 0.02], [0.72, 0.28], [-0.3, 0.28]]);
    let horn = poly(p, &[[-0.92, 0.04], [-0.4, 0.02], [-0.3, 0.26]]);
    let foot = poly(p, &[[-0.1, 0.24], [0.5, 0.24], [0.42, 0.55], [0.0, 0.55]]);
    let base = block(p, [0.2, 0.68], [0.46, 0.12]);
    let h = turn(p, [0.1, -0.42], -0.5);
    vec![
        (union([top, horn, foot, base]), pick(p[1] < 0.1, 0xA9B4BC, 0x66727C)),
        (block(h, [0.38, 0.0], [0.5, 0.07]), hex(0xA9703A)),
        (block(h, [-0.18, 0.0], [0.19, 0.31]), pick(h[0] < -0.2, 0xD9A441, 0xB57F2C)),
    ]
}

fn safety(p: P) -> Vec<(f32, V)> {
    let pail = poly(p, &[[0.02, 0.16], [0.86, 0.16], [0.74, 0.86], [0.14, 0.86]]);
    let hoop = (p[1] - 0.34).abs() < 0.05 || (p[1] - 0.68).abs() < 0.05;
    let grip = (disc(p, [0.44, 0.14], 0.36).abs() - 0.04).max(p[1] - 0.16);
    vec![
        (flame(p, [-0.2, 0.3], 1.0), hex(0xE0561E)),
        (flame(p, [-0.2, 0.36], 0.62), hex(0xF9C440)),
        (grip, hex(0x59636B)),
        (pail, pick(hoop, 0x59636B, 0xB9793E)),
        (oval(p, [0.44, 0.16], [0.42, 0.12]), hex(0x5DB7E4)),
    ]
}

fn faith(p: P) -> Vec<(f32, V)> {
    let steps = block(p, [0.0, 0.62], [0.72, 0.07]).min(block(p, [0.0, 0.78], [0.86, 0.09]));
    let posts = union([-0.54, -0.18, 0.18, 0.54].map(|x| block(p, [x, 0.14], [0.09, 0.42])));
    let roof = poly(p, &[[0.0, -0.88], [0.86, -0.4], [-0.86, -0.4]]).min(block(p, [0.0, -0.34], [0.78, 0.07]));
    vec![
        (block(p, [0.0, 0.14], [0.6, 0.42]), hex(0x6A3F56)),
        (steps, hex(0xD8C69C)),
        (posts, hex(0xFFF6E0)),
        (roof, pick(p[1] > -0.42, 0x8E3A80, 0xF3E3BC)),
        (disc(p, [0.0, -0.58], 0.12), hex(0xF2B632)),
    ]
}

fn culture(p: P, m: P) -> Vec<(f32, V)> {
    let arm = (oval(m, [0.0, -0.1], [0.62, 0.86]).abs() - 0.075).max(-(p[1] + 0.72)).max(p[1] - 0.4);
    let tips = disc(m, [0.5, -0.74], 0.12);
    let strings = union([0.0, 0.13, 0.26].map(|x| block(m, [x, -0.1], [0.022, 0.42])));
    let bowl = oval(p, [0.0, 0.5], [0.5, 0.36]).max(0.24 - p[1]);
    vec![
        (strings, hex(0xFFF6E0)),
        (arm.min(tips), hex(0xE0A636)),
        (seg(p, [-0.66, -0.52], [0.66, -0.52], 0.07), hex(0xB5532F)),
        (bowl, pick((p[1] - 0.4).abs() < 0.04, 0xF7DD8A, 0xC4762E)),
    ]
}

fn beauty(p: P) -> Vec<(f32, V)> {
    let sway = 0.12 * ((p[1] + 0.3) * 1.6).sin();
    let trunk = block([p[0] - sway, p[1]], [0.0, 0.3], [0.085, 0.56]);
    let leaves = [-2.95f32, -2.3, -1.57, -0.84, -0.2, 0.55, 2.6].map(|a| {
        let q = turn(p, [-0.04, -0.3], a);
        oval([q[0], q[1] - 0.28 * q[0] * q[0] * a.cos().signum()], [0.42, 0.0], [0.46, 0.12])
    });
    let mut out = vec![
        (oval(p, [0.06, 0.84], [0.6, 0.12]), hex(0xD9BE7E)),
        (trunk, pick((p[1] * 6.0).rem_euclid(1.0) < 0.3, 0x7A4A28, 0xB07A44)),
    ];
    out.extend(leaves.into_iter().enumerate().map(|(i, d)| (d, pick(i % 2 == 0, 0x4F9A3C, 0x72B84A))));
    out.push((union([[-0.16, -0.14], [0.02, -0.08], [0.16, -0.16]].map(|c| disc(p, c, 0.09))), hex(0xB5532F)));
    out
}

fn army(p: P) -> Vec<(f32, V)> {
    let mut out = vec![];
    for s in [-1.0f32, 1.0] {
        let q = turn(p, [0.0, 0.0], s * 0.72);
        out.push((block(q, [0.0, 0.1], [0.05, 0.92]), hex(0xA9703A)));
        out.push((poly(q, &[[0.0, -1.2], [0.15, -0.86], [0.0, -0.68], [-0.15, -0.86]]), hex(0xDCE4E8)));
    }
    let r = disc(p, [0.0, 0.08], 0.0);
    let c = if r < 0.16 {
        hex(0xF2C64A)
    } else if (0.36..0.44).contains(&r) {
        hex(0xF7E8C4)
    } else {
        hex(0xB23424)
    };
    out.push((r - 0.58, c));
    out
}

/// A bow with an arrow on it.
fn heroes(p: P) -> Vec<(f32, V)> {
    let q = turn(p, [0.0, 0.0], PI / 4.0);
    // The bow is a part of a ring, open to the left.
    let ring = ((q[0] + 0.45).hypot(q[1]) - 1.0).abs() - 0.1;
    let bow = ring.max(q[1].abs() - 0.86).max(-q[0] - 0.1);
    vec![
        (seg(q, [0.04, -0.84], [-0.42, 0.0], 0.03).min(seg(q, [-0.42, 0.0], [0.04, 0.84], 0.03)), hex(0xF6E8C2)),
        (bow, pick(q[1].abs() < 0.2 || q[1].abs() > 0.7, 0xF2C64A, 0xA9502A)),
        (seg(q, [-0.8, 0.0], [0.86, 0.0], 0.05), hex(0xC08A4A)),
        (poly(q, &[[1.16, 0.0], [0.78, 0.18], [0.78, -0.18]]), hex(0xDCE4E8)),
        (poly(q, &[[-0.98, 0.17], [-0.62, 0.0], [-0.98, -0.17], [-0.8, 0.0]]), hex(0xB23424)),
    ]
}

fn house(p: P) -> Vec<(f32, V)> {
    let room = block(p, [-0.26, -0.42], [0.36, 0.3]);
    let body = block(p, [0.0, 0.34], [0.74, 0.46]);
    let edge = block(p, [0.0, -0.14], [0.82, 0.08]).min(block(p, [-0.26, -0.74], [0.44, 0.07]));
    let hole = |c: P, r: P| (block(p, c, r), hex(0x2C5F8A));
    vec![
        (room, hex(0xF0DEB4)),
        (body, hex(0xFAEDCB)),
        (edge, hex(0xC4583A)),
        (block(p, [0.3, 0.5], [0.17, 0.3]), hex(0x8A5230)),
        hole([-0.36, 0.3], [0.15, 0.14]),
        hole([-0.26, -0.44], [0.11, 0.11]),
    ]
}

fn great(p: P) -> Vec<(f32, V)> {
    let posts = union([0.12, 0.38, 0.64].map(|x| block(p, [x, 0.42], [0.055, 0.36])));
    let teeth = union([-0.72, -0.46, -0.2].map(|x| block(p, [x, -0.8], [0.075, 0.09])));
    vec![
        (block(p, [0.36, 0.42], [0.46, 0.38]), hex(0x7A4A62)),
        (posts, hex(0xFFF6E0)),
        (block(p, [0.36, 0.02], [0.52, 0.09]), hex(0x8E3A80)),
        (block(p, [-0.46, 0.06], [0.36, 0.74]).min(teeth), hex(0xFAEDCB)),
        (block(p, [-0.46, -0.52], [0.42, 0.07]), hex(0x8E3A80)),
        (block(p, [-0.46, 0.56], [0.14, 0.24]), hex(0x8A5230)),
        (block(p, [-0.46, -0.16], [0.1, 0.13]), hex(0x2C5F8A)),
        (block(p, [0.0, 0.84], [0.9, 0.05]), hex(0xF2C64A)),
    ]
}

/// A paved road running away to the hills.
fn road(p: P) -> Vec<(f32, V)> {
    let far = (p[1] + 0.62) / 1.5;
    let row = (far.max(0.0).powf(0.6) * 5.0).fract();
    let x = p[0] / (0.12 + 0.68 * far.max(0.0));
    let joint = row < 0.16 || (x * 1.5 + ((far.max(0.0).powf(0.6) * 5.0).floor()) * 0.5).rem_euclid(1.0) < 0.1;
    let hills = disc(p, [-0.44, -0.3], 0.4).min(disc(p, [0.4, -0.24], 0.46)).max(p[1] + 0.3);
    vec![
        (hills, hex(0x8FA75A)),
        (block(p, [0.0, 0.28], [0.88, 0.6]), hex(0x74A048)),
        (poly(p, &[[-0.12, -0.32], [0.12, -0.32], [0.66, 0.88], [-0.66, 0.88]]), pick(joint, 0xA07C4C, 0xEAD2A0)),
    ]
}

/// A broken wall, struck out.
fn clear(p: P) -> Vec<(f32, V)> {
    let wall_top = [[-0.86, -0.5], [-0.46, -0.62], [-0.2, -0.24], [0.14, -0.36], [0.4, 0.06], [0.86, 0.1]];
    let i = wall_top.windows(2).position(|w| p[0] < w[1][0]).unwrap_or(4);
    let (a, b) = (wall_top[i], wall_top[i + 1]);
    let top = a[1] + (b[1] - a[1]) * ((p[0] - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
    let ruin = block(p, [0.0, 0.0], [0.86, 0.84]).max((top - p[1]) * 0.8);
    let cross = seg(p, [-0.56, -0.56], [0.56, 0.56], 0.15).min(seg(p, [0.56, -0.56], [-0.56, 0.56], 0.15));
    vec![(ruin, wall(p)), (cross, hex(0xD03A28))]
}

/// A boundary stone with the raised hand: go no farther.
fn gate(p: P) -> Vec<(f32, V)> {
    let stone = block(p, [0.0, 0.08], [0.46, 0.7]).min(disc(p, [0.0, -0.5], 0.46));
    let fingers = [(-0.24, -0.22), (-0.08, -0.4), (0.09, -0.36), (0.25, -0.16)];
    let hand = union(fingers.map(|(x, y)| seg(p, [x * 0.8, 0.24], [x, y], 0.066)))
        .min(oval(p, [0.0, 0.26], [0.25, 0.24]))
        .min(seg(p, [0.14, 0.36], [0.38, 0.1], 0.066));
    vec![(block(p, [0.0, 0.78], [0.66, 0.12]), hex(0xC9B68C)), (stone, hex(0xF6E8C2)), (hand, hex(0xC8372A))]
}

fn overview(p: P) -> Vec<(f32, V)> {
    let mut out = papyrus(p);
    for y in [-0.42, 0.0, 0.42] {
        let tick = seg(p, [-0.42, y], [-0.32, y + 0.12], 0.04).min(seg(p, [-0.32, y + 0.12], [-0.14, y - 0.12], 0.04));
        out.push((tick + 0.05, hex(0x2F8A34)));
        out.push((block(p, [0.2, y], [0.22, 0.045]) + 0.05, hex(0x5A3A22)));
    }
    out
}

fn labour(p: P) -> Vec<(f32, V)> {
    let h = turn(p, [0.44, 0.1], 0.35);
    let mut out = bust(p, [-0.24, 0.0], 1.18, 0xC4583A).to_vec();
    out.push((block(p, [-0.24, -0.36], [0.35, 0.06]), hex(0xF6E8C2)));
    out.push((block(h, [0.0, 0.2], [0.07, 0.58]), hex(0xA9703A)));
    out.push((block(h, [0.0, -0.42], [0.36, 0.18]), hex(0x8D99A2)));
    out
}

/// Silver before coins: cast bars, one of them cut, and a ring.
fn treasury(p: P) -> Vec<(f32, V)> {
    let bar = |x: f32, y: f32| {
        let front = poly(p, &[[x - 0.5, y - 0.12], [x + 0.36, y - 0.12], [x + 0.46, y + 0.2], [x - 0.6, y + 0.2]]);
        let top = poly(p, &[[x - 0.3, y - 0.34], [x + 0.5, y - 0.34], [x + 0.36, y - 0.12], [x - 0.5, y - 0.12]]);
        let end = poly(p, &[[x + 0.5, y - 0.34], [x + 0.62, y - 0.06], [x + 0.46, y + 0.2], [x + 0.36, y - 0.12]]);
        [(front, hex(0xB9C2CC)), (top, hex(0xEEF3F6)), (end, hex(0x8D98A6))]
    };
    let ring = disc(p, [0.5, 0.52], 0.24).abs() - 0.085;
    let bit = poly(p, &[[-0.16, 0.5], [0.12, 0.46], [0.16, 0.8], [-0.22, 0.8]]);
    [bar(-0.3, 0.42).to_vec(), bar(0.3, 0.3).to_vec(), bar(-0.02, -0.24).to_vec()]
        .concat()
        .into_iter()
        .chain([(bit, hex(0xDCE4EA)), (ring, hex(0xD3DCE4))])
        .collect()
}

/// The double shekel of Sidon: a galley over waves.
fn coins(p: P) -> Vec<(f32, V)> {
    let face = |c: P, r: f32| {
        let q = [(p[0] - c[0]) / r, (p[1] - c[1]) / r];
        let hull = disc(q, [0.0, -0.5], 0.78).max(-(q[1] - 0.02)).max(q[0].abs() - 0.62);
        let stern = seg(q, [0.56, 0.06], [0.62, -0.3], 0.07);
        let mast = seg(q, [0.0, 0.0], [0.0, -0.56], 0.05).min(seg(q, [-0.4, -0.5], [0.4, -0.5], 0.05));
        let wave = (q[1] - 0.52 - 0.06 * (q[0] * 14.0).sin()).abs().max(q[0].abs() - 0.58) - 0.03;
        let rim = q[0].hypot(q[1]) > 0.84;
        let mark = hull.min(stern).min(mast).min(wave) < 0.0;
        (disc(p, c, r), if mark { hex(0x5E6875) } else { pick(rim, 0xAEB8C2, 0xE3EAEF) })
    };
    vec![face([0.36, -0.34], 0.5), face([-0.24, 0.2], 0.68)]
}

/// A sack of grain and an open jar.
fn stores(p: P) -> Vec<(f32, V)> {
    let sack = oval(p, [0.22, 0.4], [0.62, 0.5]).min(block(p, [0.22, 0.06], [0.4, 0.14]));
    let grain = oval(p, [0.22, -0.08], [0.42, 0.2]);
    let speck = ((p[0] * 9.0).sin() * (p[1] * 11.0).cos()) > 0.4;
    vec![
        (grain, pick(speck, 0xC8922A, 0xF4C64C)),
        (sack, hex(0xD8BC88)),
        (block(p, [0.22, 0.1], [0.46, 0.08]), hex(0xB5905A)),
        amphora(p, [-0.5, 0.14], 0.8),
    ]
}

/// Scales, as silver was weighed.
fn trade(p: P) -> Vec<(f32, V)> {
    let q = turn(p, [0.0, -0.56], 0.14);
    let pan = |x: f32, y: f32| oval(p, [x, y], [0.36, 0.26]).max(y - p[1]);
    let cord = |x: f32, y: f32| seg(p, [x, y - 0.6], [x - 0.3, y], 0.02).min(seg(p, [x, y - 0.6], [x + 0.3, y], 0.02));
    vec![
        (cord(-0.6, 0.06).min(cord(0.6, 0.24)), hex(0x6A4A2A)),
        (block(p, [0.0, 0.1], [0.07, 0.68]).min(block(p, [0.0, 0.8], [0.36, 0.08])), hex(0xC08A3A)),
        (block(q, [0.0, 0.0], [0.7, 0.06]), hex(0xE0A636)),
        (disc(p, [0.0, -0.62], 0.14), hex(0xF2C64A)),
        (union([[-0.7, -0.0], [-0.5, -0.02]].map(|c| disc(p, c, 0.13))), hex(0xD6DEE4)),
        (disc(p, [0.6, 0.16], 0.15), hex(0x8E3A80)),
        (pan(-0.6, 0.06).min(pan(0.6, 0.24)), hex(0xE0A636)),
    ]
}

/// A jar held out on an open hand.
fn give(p: P) -> Vec<(f32, V)> {
    let palm = seg(p, [-0.34, 0.6], [0.44, 0.56], 0.13).min(seg(p, [0.44, 0.56], [0.78, 0.36], 0.08));
    let thumb = seg(p, [-0.3, 0.56], [-0.02, 0.36], 0.09);
    let cuff = poly(turn(p, [-0.62, 0.66], -0.12), &[[-0.3, -0.2], [0.24, -0.17], [0.24, 0.19], [-0.3, 0.24]]);
    let ray = |a: f32| seg(turn(p, [0.2, -0.24], a), [0.0, -0.66], [0.0, -0.84], 0.05);
    vec![
        (union([ray(-1.35), ray(-0.8), ray(0.8), ray(1.35)]), hex(0xF2C64A)),
        amphora(p, [0.2, -0.2], 0.78),
        (palm.min(thumb), hex(0xD99B6C)),
        (cuff, pick(p[0] > -0.5, 0xF2C64A, 0x7A2A6B)),
    ]
}

/// An envoy who speaks of silver.
fn ask(p: P) -> Vec<(f32, V)> {
    let words = oval(p, [0.36, -0.42], [0.54, 0.44]).min(poly(p, &[[0.0, -0.2], [0.32, -0.08], [-0.08, 0.2]]));
    let coin = disc(p, [0.36, -0.42], 0.0);
    let mut out = bust(p, [-0.38, 0.22], 0.98, 0x2E5E86).to_vec();
    out.push((words, hex(0xFFF6DC)));
    out.push((coin - 0.24, pick(coin > 0.15, 0x9AA6B2, 0xE3EAEF)));
    out
}

/// A soldier who names a sum.
fn demand(p: P) -> Vec<(f32, V)> {
    let mut out = ask(p);
    let q = [p[0] + 0.38, p[1] - 0.02];
    out[0].1 = hex(0xB23424);
    out[2] = (disc(q, [0.0, 0.0], 0.36).max(q[1] + 0.02), hex(0xE0A636));
    out[3].1 = hex(0xF0B49C);
    let crest = disc(q, [0.0, 0.0], 0.46).abs().max(q[1] + 0.12) - 0.07;
    out.insert(3, (crest, hex(0xB23424)));
    out
}

/// Two bronze swords, crossed.
fn war(p: P) -> Vec<(f32, V)> {
    let mut out = vec![];
    for s in [-1.0f32, 1.0] {
        let q = turn(p, [0.0, 0.0], s * 0.78);
        let edge = if q[0] > 0.0 { 0xF3DDA0 } else { 0xCF8F3C };
        out.push((poly(q, &[[0.0, -1.1], [0.17, -0.8], [0.12, 0.46], [-0.12, 0.46], [-0.17, -0.8]]), hex(edge)));
        out.push((block(q, [0.0, 0.5], [0.32, 0.07]), hex(0xB23424)));
        out.push((block(q, [0.0, 0.72], [0.07, 0.18]), hex(0x5A3420)));
        out.push((disc(q, [0.0, 0.94], 0.12), hex(0xF2C64A)));
    }
    out
}

fn routes(p: P) -> Vec<(f32, V)> {
    let coast = p[1] - 0.2 - 0.2 * (p[0] * 4.0).sin();
    let sea = pick(coast.abs() < 0.05, 0x7A5A30, if coast > 0.0 { 0xD9BE7E } else { 0x6DB4D8 });
    let way = (p[0] * 3.0).rem_euclid(1.0) < 0.55 && (p[1] + 0.3 + p[0] * 0.24).abs() < 0.06;
    let sheet = block([p[0], p[1] + 0.08 * (p[0] * 3.2).sin()], [0.0, 0.0], [0.84, 0.62]);
    let c = if sheet > -0.08 {
        hex(0xF6E8C2)
    } else if way && p[0].abs() < 0.56 {
        hex(0xFFF6E0)
    } else {
        sea
    };
    let pin = disc(p, [0.52, -0.56], 0.22).min(poly(p, &[[0.32, -0.48], [0.72, -0.48], [0.52, -0.06]]));
    vec![(sheet, c), (pin, hex(0xD03A28)), (disc(p, [0.52, -0.56], 0.03), hex(0xFFF6E0))]
}

/// A letter, tied and sealed.
fn messages(p: P) -> Vec<(f32, V)> {
    let q = turn(p, [0.0, 0.0], -0.42);
    let end = |x: f32| oval(q, [x, 0.0], [0.13, 0.34]);
    vec![
        (block(q, [0.0, 0.0], [0.76, 0.3]), hex(0xF6E8C2)),
        (end(-0.78).min(end(0.78)), hex(0xD8BC88)),
        (block(q, [0.0, 0.0], [0.07, 0.3]), hex(0x8E3A80)),
        (disc(q, [0.0, 0.04], 0.21), pick(disc(q, [0.0, 0.04], 0.1).abs() < 0.03, 0x7E1C14, 0xD03A28)),
    ]
}

fn city(p: P) -> Vec<(f32, V)> {
    let lid = disc(p, [0.0, 0.62], 1.06).max(disc(p, [0.0, -0.62], 1.06));
    let r = disc(p, [0.0, 0.0], 0.0);
    let glint = disc(p, [0.12, -0.12], 0.08) < 0.0;
    vec![
        (lid, hex(0xFFFAEC)),
        (r - 0.36, pick(r < 0.17, 0x22160E, 0x2F86BC)),
        (if glint { -1.0 } else { 9.0 }, hex(0xFFFFFF)),
    ]
}

fn stench(p: P) -> Vec<(f32, V)> {
    let puff = |c: P| {
        union(
            [[-0.3, 0.06], [0.0, -0.1], [0.32, 0.04], [0.02, 0.14]].map(|o| disc(p, [c[0] + o[0], c[1] + o[1]], 0.25)),
        )
    };
    let wave = |x: f32| {
        let d = (p[0] - x - 0.09 * (p[1] * 9.0).sin()).abs() - 0.05;
        d.max((p[1] + 0.52).abs() - 0.3)
    };
    vec![
        (union([-0.4, 0.0, 0.4].map(wave)), hex(0x9CB43A)),
        (puff([-0.24, 0.36]).min(puff([0.24, 0.42])), hex(0x86A030)),
    ]
}

/// A dagger.
fn crime(p: P) -> Vec<(f32, V)> {
    let q = turn(p, [0.0, 0.0], 0.7);
    vec![
        (poly(q, &[[-0.17, -0.2], [0.17, -0.2], [0.15, 0.6], [0.0, 1.0], [-0.15, 0.6]].map(|c: P| [c[0], c[1]])), {
            pick(q[0] > 0.0, 0xAEBAC2, 0xE6EEF2)
        }),
        (block(q, [0.0, -0.56], [0.1, 0.3]), pick((q[1] * 8.0).rem_euclid(1.0) < 0.3, 0x5A2A1A, 0x8E3A2A)),
        (block(q, [0.0, -0.24], [0.4, 0.08]), hex(0xE0A636)),
        (disc(q, [0.0, -0.9], 0.15), hex(0xF2C64A)),
    ]
}

/// A purse for the clerk.
fn tax(p: P) -> Vec<(f32, V)> {
    let bag = oval(p, [-0.12, 0.3], [0.66, 0.54]);
    let neck = poly(p, &[[-0.46, -0.66], [0.22, -0.66], [0.06, -0.2], [-0.3, -0.2]]);
    vec![
        (neck, hex(0xB9793E)),
        (bag, hex(0xC98A4A)),
        (block(p, [-0.12, -0.22], [0.27, 0.07]), hex(0x8E3A80)),
        (disc(p, [0.5, 0.56], 0.3), pick(disc(p, [0.5, 0.56], 0.13) < 0.0, 0x8D98A6, 0xDCE4EA)),
    ]
}

/// The city's mood is a lotus: open, half shut, or hanging its head.
fn mood_good(p: P) -> Vec<(f32, V)> {
    let base = [0.0, 0.52];
    let of = |a: f32, l: f32| petal(p, base, a, l, 0.2).min(petal(p, base, -a, l, 0.2));
    vec![
        (of(1.32, 0.86), hex(0x7A2F72)),
        (of(0.92, 1.05), hex(0xB4478F)),
        (of(0.46, 1.2), hex(0xE58FB4)),
        (petal(p, base, 0.0, 1.32, 0.23), hex(0xF7DCE0)),
        (oval(p, [0.0, 0.6], [0.34, 0.2]), hex(0x5F9A3C)),
    ]
}

fn mood_fair(p: P) -> Vec<(f32, V)> {
    let base = [0.0, 0.5];
    let of = |a: f32, l: f32, w: f32| petal(p, base, a, l, w).min(petal(p, base, -a, l, w));
    vec![
        (seg(p, [0.0, 0.5], [0.0, 0.9], 0.07), hex(0x5F9A3C)),
        (of(0.36, 1.12, 0.2), hex(0x9C4A86)),
        (petal(p, base, 0.0, 1.3, 0.24), hex(0xE7A6BE)),
        (of(0.5, 0.72, 0.17), hex(0x6FA544)),
    ]
}

fn mood_bad(p: P) -> Vec<(f32, V)> {
    let head = [0.36, -0.42];
    let stem = seg(p, [-0.42, 0.88], [-0.4, -0.1], 0.07)
        .min(seg(p, [-0.4, -0.1], [-0.18, -0.6], 0.07))
        .min(seg(p, [-0.18, -0.6], [0.14, -0.72], 0.07))
        .min(seg(p, [0.14, -0.72], head, 0.07));
    let of = |a: f32, l: f32| petal(p, head, PI + a, l, 0.17).min(petal(p, head, PI - a, l, 0.17));
    vec![
        (petal(p, [-0.2, 0.84], 1.5, 0.62, 0.12), hex(0x9A6B4C)),
        (stem, hex(0x7F7A3A)),
        (of(0.46, 0.8), hex(0x7C5240)),
        (petal(p, head, PI, 0.98, 0.19), hex(0xB58563)),
        (oval(p, head, [0.24, 0.15]), hex(0x7F7A3A)),
    ]
}

/// The king's favour is his crown.
fn favour(p: P) -> Vec<(f32, V)> {
    let x = p[0].abs();
    let spike = |x0: f32, top: f32, w: f32| poly([x, p[1]], &[[x0, top], [x0 + w, 0.3], [x0 - w, 0.3]]);
    let points = spike(0.0, -0.66, 0.3).min(spike(0.72, -0.52, 0.34).max(x - 0.8)).min(spike(0.4, -0.28, 0.24));
    let balls = disc(p, [0.0, -0.7], 0.13).min(disc([x, p[1]], [0.73, -0.56], 0.12));
    let gems = disc(p, [0.0, 0.5], 0.13);
    vec![
        (oval(p, [0.0, 0.02], [0.6, 0.44]), hex(0x7A2F72)),
        (points, hex(0xF2BE42)),
        (balls, hex(0xF7E3A0)),
        (block(p, [0.0, 0.5], [0.8, 0.24]), hex(0xE2A32E)),
        (gems, hex(0xC23A2C)),
        (disc([x, p[1]], [0.46, 0.5], 0.11), hex(0x2E6E9E)),
    ]
}

/// A tomb tower like those of Amrit, with its lions left out.
fn unknown(p: P) -> Vec<(f32, V)> {
    let low = block(p, [0.0, 0.72], [0.8, 0.13]).min(block(p, [0.0, 0.44], [0.6, 0.18]));
    let drum = block(p, [0.0, 0.0], [0.42, 0.3]);
    let dome = disc(p, [0.0, -0.3], 0.38).max(p[1] + 0.3);
    let teeth = (p[0] * 6.0).rem_euclid(1.0) < 0.5 && (p[1] + 0.2).abs() < 0.05;
    vec![
        (low, hex(0xD8C69C)),
        (drum, pick(teeth || block(p, [0.0, 0.16], [0.12, 0.14]) < 0.0, 0x8E3A80, 0xF3E3BC)),
        (dome, hex(0xF2C64A)),
        (seg(p, [0.0, -0.68], [0.0, -0.84], 0.04).min(disc(p, [0.0, -0.86], 0.09)), hex(0xF2C64A)),
    ]
}

/// `size` pixels square. Every shape has a dark line round it, and light from above.
pub fn kind(name: &str, size: usize) -> Picture {
    const LINE: f32 = 0.055;
    let ink = hex(0x3B2314);
    Picture::new(size, size, 0, 0, |px, py| {
        let (mut c, mut a) = ([0.0; 3], 0.0);
        for s in 0..16 {
            let at = |v: usize, s: usize| ((v as f32 + (s as f32 + 0.5) / 4.0) / size as f32 * 2.0 - 1.0) * 1.04;
            let p = [at(px, s % 4), at(py, s / 4)];
            if let Some((d, col)) = layers(name, p).into_iter().rfind(|l| l.0 < LINE) {
                c = add(c, if d > 0.0 { ink } else { mul(col, 1.06 - 0.16 * p[1]) });
                a += 1.0;
            }
        }
        if a > 0.0 {
            let c = mul(c, 1.0 / a);
            [c[0].min(1.0), c[1].min(1.0), c[2].min(1.0), a / 16.0]
        } else {
            [0.0; 4]
        }
    })
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_has_a_picture_of_its_own() {
        let all: Vec<_> = KINDS.iter().map(|k| kind(k, 40)).collect();
        for (i, a) in all.iter().enumerate() {
            let inked = a.px.iter().filter(|p| p[3] > 0.5).count();
            assert!((300..1500).contains(&inked), "{}: {inked}", KINDS[i]);
            assert!(all[..i].iter().all(|b| b.px != a.px), "{} looks like another", KINDS[i]);
        }
    }
}
