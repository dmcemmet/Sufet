//! What is painted on the sheet: hills, trees, ships and the border.
use super::*;

/// The larger of two, with the corner between them filled over `k`.
pub(super) fn swell(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.max(b) + h * h * k * 0.25
}

/// One hill, as Assyrian carvers heaped them: a rounded scale with a rim.
pub(super) fn hill(c: &mut Canvas, (x, y): P, r: f32, tint: V) {
    let dome = |k: f32| -> Vec<P> {
        (0..=14)
            .map(|i| i as f32 / 14.0 * std::f32::consts::PI)
            .map(|a| (x - a.cos() * r * k, y - a.sin().powf(0.8) * r * 1.25 * k))
            .collect()
    };
    c.fill(&dome(1.0), tint, 1.0);
    c.line(&dome(0.62), 1.6, mix(tint, hex(INK), 0.45));
    c.line(&dome(1.0), 2.4, hex(INK));
}

pub(super) fn tree(c: &mut Canvas, kind: u8, (x, y): P) {
    let ink = hex(INK);
    match kind {
        0 => {
            // Flat shelves on a forked trunk, wide at the top.
            let bark = hex(0x6A4428);
            c.stroke(&[(x, y), (x, y - 17.0)], |t| 6.5 - 1.5 * t, bark, 1.0);
            c.stroke(&[(x, y - 15.0), (x - 7.0, y - 31.0)], |t| 4.0 - 1.5 * t, bark, 1.0);
            c.stroke(&[(x, y - 15.0), (x + 4.0, y - 38.0)], |t| 4.0 - 1.5 * t, bark, 1.0);
            for (dx, dy, w) in [(12.0, -17.0, 11.0), (-11.0, -21.0, 13.0), (9.0, -28.0, 14.0), (-4.0, -37.0, 14.0)] {
                let (a, b) = (x + dx, y + dy);
                let shelf =
                    [(a - w, b), (a - w * 0.6, b - 5.0), (a + w * 0.1, b - 7.0), (a + w * 0.7, b - 4.5), (a + w, b)];
                c.shape(&shelf, hex(0x4F7148), ink, 1.5);
            }
        }
        1 => {
            c.stroke(&curve(&[(x, y), (x + 1.5, y - 14.0), (x, y - 30.0)], 6), |t| 5.5 - 2.5 * t, hex(0x7A4A28), 1.0);
            for a in [-2.0f32, -1.25, -0.5, 0.5, 1.25, 2.0] {
                let (dx, dy) = (a * 10.0, -13.0 + a.abs() * 8.5);
                let leaf = curve(&[(x, y - 30.0), (x + dx * 0.55, y - 37.0 + dy * 0.45), (x + dx, y - 28.0 + dy)], 6);
                c.stroke(&leaf, |t| 5.5 - 4.0 * t, hex(GREEN), 1.0);
            }
            for s in [-1.0, 1.0] {
                c.fill(&ellipse((x + s * 4.0, y - 26.0), (2.6, 3.6), 10), hex(OCHRE), 1.0);
            }
        }
        2 => {
            c.line(&curve(&[(x, y), (x - 2.0, y - 8.0), (x + 1.0, y - 15.0)], 5), 3.6, hex(0x6A4428));
            for (dx, dy) in [(-8.0, -17.0), (8.0, -17.0), (0.0, -24.0)] {
                c.shape(&ellipse((x + dx, y + dy), (8.5, 7.0), 14), hex(0x7F9158), ink, 1.5);
            }
        }
        _ => {
            for a in [-1.0f32, 0.0, 1.0] {
                let top = (x + a * 9.0, y - 24.0 + a.abs() * 4.0);
                c.line(&curve(&[(x + a * 3.0, y), (x + a * 5.0, y - 12.0), top], 5), 2.0, hex(GREEN));
                let fan = [top, (top.0 - 6.0, top.1 - 8.0), (top.0, top.1 - 10.5), (top.0 + 6.0, top.1 - 8.0)];
                c.shape(&fan, hex(0x7C9A4E), ink, 1.2);
            }
        }
    }
}

/// A round ship under sail. `s` is 1 facing right and -1 facing left.
pub(super) fn ship(c: &mut Canvas, (x, y): P, k: f32, s: f32) {
    let ink = hex(INK);
    let q = |u: f32, v: f32| (x + u * k * s, y + v * k);
    let hull = curve(&[q(-34.0, -10.0), q(-27.0, 4.0), q(-10.0, 10.0), q(12.0, 10.0), q(28.0, 3.0), q(34.0, -12.0)], 6);
    let mut body = hull.clone();
    body.extend([q(26.0, -5.0), q(0.0, 0.0), q(-26.0, -4.0)]);
    c.line(&[q(0.0, 0.0), q(0.0, -50.0)], 3.0 * k, ink);
    let sail = [q(-21.0, -46.0), q(21.0, -46.0), q(18.0, -30.0), q(22.0, -12.0), q(-22.0, -12.0), q(-18.0, -30.0)];
    c.fill(&sail, hex(CREAM), 1.0);
    for u in [-15.0, -3.0, 9.0] {
        c.fill(&[q(u, -46.0), q(u + 6.0, -46.0), q(u + 6.0, -12.0), q(u, -12.0)], hex(0x7A3A68), 1.0);
    }
    c.shape(&sail, hex(CREAM), ink, 0.1);
    for u in [-17.0, -5.0, 7.0] {
        c.fill(&[q(u, -45.5), q(u + 6.5, -45.5), q(u + 6.5, -12.5), q(u, -12.5)], hex(0x7A3A68), 1.0);
    }
    let mut ring = sail.to_vec();
    ring.push(sail[0]);
    c.line(&ring, 2.0 * k, ink);
    c.shape(&body, hex(OCHRE), ink, 2.2 * k);
    c.line(&[q(-24.0, 1.0), q(0.0, 5.0), q(25.0, 0.0)], 2.0 * k, hex(CREAM));
    // The horse's head at the prow, and a stern that curls inboard.
    let neck = curve(&[q(32.0, -8.0), q(37.0, -20.0), q(38.0, -29.0)], 5);
    c.stroke(&neck, |t| (8.0 - 2.0 * t) * k, ink, 1.0);
    c.stroke(&[q(37.0, -29.0), q(46.0, -24.0)], |t| (6.5 - 2.5 * t) * k, ink, 1.0);
    c.line(&[q(37.0, -30.0), q(36.0, -36.0)], 2.4 * k, ink);
    c.stroke(
        &curve(&[q(-33.0, -8.0), q(-40.0, -20.0), q(-36.0, -31.0), q(-29.0, -28.0)], 6),
        |t| (6.0 - 3.0 * t) * k,
        ink,
        1.0,
    );
    // Two steering oars.
    c.line(&[q(-27.0, -8.0), q(-34.0, 14.0)], 2.4 * k, ink);
}

pub(super) fn fish(c: &mut Canvas, (x, y): P, k: f32, s: f32, tint: V) {
    let q = |u: f32, v: f32| (x + u * k * s, y + v * k);
    let body =
        curve(&[q(20.0, 0.0), q(8.0, -7.0), q(-8.0, -4.0), q(-15.0, 0.0), q(-8.0, 4.0), q(8.0, 7.0), q(20.0, 0.0)], 5);
    c.shape(&[q(-13.0, 0.0), q(-23.0, -8.0), q(-20.0, 0.0), q(-23.0, 8.0)], tint, hex(INK), 1.6 * k);
    c.shape(&body, tint, hex(INK), 1.8 * k);
    c.line(&curve(&[q(9.0, -6.0), q(7.0, 0.0), q(9.0, 6.0)], 4), 1.5 * k, hex(INK));
    c.fill(&ellipse(q(13.5, -1.5), (1.6 * k, 1.6 * k), 8), hex(INK), 1.0);
}

/// The winged horse of the sea that Tyre and Arwad put on their coins.
pub(super) fn hippocamp(c: &mut Canvas, (x, y): P, k: f32) {
    let ink = hex(INK);
    let q = |u: f32, v: f32| (x + u * k, y + v * k);
    let spine = curve(
        &[q(20.0, -14.0), q(8.0, -4.0), q(-10.0, 4.0), q(-30.0, 2.0), q(-44.0, -8.0), q(-40.0, -20.0), q(-32.0, -17.0)],
        8,
    );
    c.stroke(&spine, |t| (19.0 * (1.0 - t).powf(0.8) + 3.5) * k, ink, 1.0);
    c.stroke(&spine, |t| (14.0 * (1.0 - t).powf(0.8) + 1.0) * k, hex(0xD8C08C), 1.0);
    let neck = curve(&[q(17.0, -12.0), q(24.0, -26.0), q(27.0, -36.0)], 6);
    c.stroke(&neck, |t| (16.0 - 5.0 * t) * k, ink, 1.0);
    c.stroke(&neck, |t| (11.5 - 4.5 * t) * k, hex(0xD8C08C), 1.0);
    let head = [q(24.0, -42.0), q(30.0, -42.0), q(43.0, -31.0), q(40.0, -26.0), q(29.0, -31.0)];
    c.shape(&head, hex(0xD8C08C), ink, 2.0 * k);
    c.fill(&ellipse(q(31.0, -37.0), (1.5 * k, 1.5 * k), 8), ink, 1.0);
    c.line(&[q(25.0, -42.0), q(25.0, -49.0)], 2.6 * k, ink);
    for i in 0..5 {
        let (u, v) = (22.0 - i as f32 * 2.6, -40.0 + i as f32 * 6.0);
        c.line(&[q(u, v), q(u - 7.0, v + 1.0)], 2.6 * k, hex(OCHRE));
    }
    for (a, b) in [((26.0, -6.0), (38.0, -10.0)), ((22.0, -2.0), (35.0, 1.0))] {
        c.line(&[q(18.0, -8.0), q(a.0, a.1), q(b.0, b.1)], 3.6 * k, ink);
    }
    for i in 0..5 {
        let f = i as f32;
        let feather =
            curve(&[q(8.0, -8.0), q(-2.0 - f * 3.0, -26.0 + f * 3.0), q(-14.0 - f * 4.0, -36.0 + f * 7.0)], 5);
        c.stroke(&feather, |t| (6.5 - 2.0 * t) * k, ink, 1.0);
        c.stroke(&feather, |t| (3.6 - 1.0 * t) * k, hex([LAPIS, OCHRE][i % 2]), 1.0);
    }
    c.shape(&[q(-34.0, -17.0), q(-26.0, -28.0), q(-28.0, -16.0), q(-22.0, -9.0)], hex(LAPIS), ink, 1.8 * k);
}

/// The winged disc that spreads over Phoenician doorways.
pub fn winged_sun(c: &mut Canvas, (x, y): P, k: f32) {
    let ink = hex(INK);
    for s in [-1.0f32, 1.0] {
        let q = |u: f32, v: f32| (x + u * k * s, y + v * k);
        for (row, tint) in [(2, LAPIS), (1, OCHRE), (0, GREEN)] {
            let (long, deep) = (70.0 + row as f32 * 42.0, 13.0 + row as f32 * 9.0);
            let wing =
                [q(12.0, -10.0), q(long, -15.0), q(long + 7.0, -8.0), q(long * 0.75, deep * 0.55), q(14.0, deep)];
            c.shape(&wing, hex(tint), ink, 2.0 * k);
            let n = 6 + row * 4;
            for i in 1..n {
                let u = 14.0 + (long - 14.0) * i as f32 / n as f32;
                c.line(
                    &[q(u, -11.0 - 3.0 * i as f32 / n as f32), q(u * 0.96, deep * (1.0 - 0.75 * i as f32 / n as f32))],
                    1.3 * k,
                    hex(CREAM),
                );
            }
        }
        // A cobra on each side of the disc.
        let snake = curve(&[q(9.0, 14.0), q(20.0, 24.0), q(12.0, 32.0), q(22.0, 38.0), q(28.0, 28.0)], 6);
        c.stroke(&snake, |t| (3.0 + 4.0 * t * t) * k, ink, 1.0);
    }
    c.shape(&ellipse((x, y), (17.0 * k, 17.0 * k), 28), hex(OCHRE), ink, 2.6 * k);
    c.shape(&ellipse((x, y), (10.5 * k, 10.5 * k), 24), hex(GOLD), ink, 1.4 * k);
}

/// A fan of petals over two curling leaves: the palmette of the ivories.
pub fn palmette(c: &mut Canvas, (x, y): P, k: f32, up: (f32, f32), tint: V) {
    let ink = hex(INK);
    let q = |u: f32, v: f32| (x + (u * -up.1 + v * up.0) * k, y + (u * up.0 + v * up.1) * k);
    for a in [-1.15f32, 1.15, -0.75, 0.75, -0.36, 0.36, 0.0] {
        let tip = (a.sin() * 13.0, 3.0 + a.cos() * 13.0);
        let side = (a.cos() * 2.6, -a.sin() * 2.6);
        let mid = (tip.0 * 0.72, 3.0 + (tip.1 - 3.0) * 0.72);
        let petal =
            [q(0.0, 2.0), q(mid.0 + side.0, mid.1 + side.1), q(tip.0, tip.1), q(mid.0 - side.0, mid.1 - side.1)];
        c.shape(&petal, tint, ink, 1.2 * k);
    }
    for s in [-1.0, 1.0] {
        let curl = [q(0.0, 0.0), q(s * 6.0, -1.0), q(s * 10.0, 2.5), q(s * 8.5, 6.0), q(s * 6.0, 4.0)];
        c.line(&curve(&curl, 5), 2.0 * k, ink);
    }
}

pub(super) fn border(c: &mut Canvas) {
    let (w, h, e) = (W as f32, H as f32, EDGE);
    for (a, b) in [((0.0, 0.0), (w, e)), ((0.0, h - e), (w, h)), ((0.0, 0.0), (e, h)), ((w - e, 0.0), (w, h))] {
        c.fill(&[(a.0, a.1), (b.0, a.1), (b.0, b.1), (a.0, b.1)], hex(0xDDBF86), 1.0);
    }
    let ring = |m: f32| [(m, m), (w - m, m), (w - m, h - m), (m, h - m), (m, m)];
    c.line(&ring(4.0), 5.0, hex(OCHRE));
    c.line(&ring(e), 5.0, hex(INK));
    c.line(&ring(e - 5.5), 2.4, hex(LAPIS));
    // Buds and palmettes by turns, joined by arcs, all growing inwards.
    let mut side = |from: P, to: P, up: P| {
        let long = (to.0 - from.0).abs() + (to.1 - from.1).abs();
        let n = (long / 36.0).round() as i32;
        let step = ((to.0 - from.0) / n as f32, (to.1 - from.1) / n as f32);
        for i in 0..n {
            let p = (from.0 + step.0 * (i as f32 + 0.5), from.1 + step.1 * (i as f32 + 0.5));
            if i + 1 < n {
                let arc: Vec<P> = (0..=8)
                    .map(|j| j as f32 / 8.0)
                    .map(|t| {
                        let lift = (t * std::f32::consts::PI).sin() * 3.0 - 1.0;
                        (p.0 + step.0 * t - up.0 * lift, p.1 + step.1 * t - up.1 * lift)
                    })
                    .collect();
                c.line(&arc, 1.8, hex(INK));
            }
            if i % 2 == 0 {
                palmette(c, p, 1.08, up, hex([GREEN, LAPIS][(i / 2 % 2) as usize]));
            } else {
                let q = |u: f32, v: f32| (p.0 - u * up.1 + v * up.0, p.1 + u * up.0 + v * up.1);
                c.shape(
                    &[q(-2.0, 0.0), q(-5.5, 9.0), q(0.0, 17.0), q(5.5, 9.0), q(2.0, 0.0)],
                    hex(OCHRE),
                    hex(INK),
                    1.4,
                );
            }
        }
    };
    let m = 9.0;
    side((e, m), (w - e, m), (0.0, 1.0));
    side((e, h - m), (w - e, h - m), (0.0, -1.0));
    side((m, e), (m, h - e), (1.0, 0.0));
    side((w - m, e), (w - m, h - e), (-1.0, 0.0));
    for x in [e / 2.0, w - e / 2.0] {
        for y in [e / 2.0, h - e / 2.0] {
            c.shape(&ellipse((x, y), (11.0, 11.0), 20), hex(GOLD), hex(INK), 2.0);
            for a in 0..8 {
                let t = a as f32 * std::f32::consts::FRAC_PI_4;
                c.line(
                    &[(x + t.cos() * 3.5, y + t.sin() * 3.5), (x + t.cos() * 9.0, y + t.sin() * 9.0)],
                    2.0,
                    hex(OCHRE),
                );
            }
        }
    }
}
