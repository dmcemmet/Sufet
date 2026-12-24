//! Painted ornaments for the interface: the winged sun, palmettes, a frieze of
//! lotus and buds, a column with a volute capital, and the marks on the maps.
use crate::brush::*;
use crate::chart::{palmette, winged_sun};
use crate::trace::*;

const INK: u32 = 0x33200F;
const CREAM: u32 = 0xF6E9CB;
const OCHRE: u32 = 0xC98A35;
const LAPIS: u32 = 0x2E5E86;
const RED: u32 = 0xA8402A;
const GREEN: u32 = 0x5E8560;
const PURPLE: u32 = 0x7A2A6B;
const IVORY: u32 = 0xEFE0BC;

/// What a brush leaves on nothing: painted once on black and once on white, the
/// difference tells how much of the ground shows through.
fn cut_out(w: usize, h: usize, paint: impl Fn(&mut Canvas)) -> Picture {
    let on = |v: f32| {
        let mut c = Canvas::new(w, h, |_, _| [v; 3]);
        paint(&mut c);
        c.px
    };
    let (black, white) = (on(0.0), on(1.0));
    Picture::new(w, h, 0, 0, |x, y| {
        let (b, w) = (black[y * w + x], white[y * w + x]);
        let a = (1.0 - (0..3).map(|i| w[i] - b[i]).sum::<f32>() / 3.0).clamp(0.0, 1.0);
        if a < 0.01 {
            return [0.0; 4];
        }
        let c = b.map(|v| (v / a).clamp(0.0, 1.0));
        [c[0], c[1], c[2], a]
    })
}
fn bar(c: &mut Canvas, x: (f32, f32), y: (f32, f32), tint: u32) {
    c.fill(&[(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)], hex(tint), 1.0);
}

/// Everything here at double size, with its name after `ornament/`.
pub fn all() -> Vec<(&'static str, Picture)> {
    let ink = hex(INK);
    let mut out = vec![
        ("sun", cut_out(300, 56, |c| winged_sun(c, (150.0, 18.0), 0.88))),
        ("palmette_l", cut_out(44, 40, |c| palmette(c, (6.0, 20.0), 1.35, (1.0, 0.0), hex(LAPIS)))),
        ("palmette_r", cut_out(44, 40, |c| palmette(c, (38.0, 20.0), 1.35, (-1.0, 0.0), hex(LAPIS)))),
        ("frieze", frieze()),
        ("capital", capital()),
        ("shaft", shaft()),
        ("base", base()),
        ("lintel", lintel()),
        ("dot", cut_out(8, 8, |c| c.fill(&ellipse((4.0, 4.0), (2.7, 2.4), 12), [1.0; 3], 1.0))),
        ("town", cut_out(14, 14, |c| c.shape(&ellipse((7.0, 7.0), (4.0, 4.0), 16), hex(CREAM), ink, 2.2))),
    ];
    for (name, wall) in
        [("city_shut", 0xB5A284), ("city_open", 0xC4452E), ("city_done", 0x5F9148), ("city_home", 0xE2AE45)]
    {
        out.push((name, city(wall)));
    }
    out
}

/// Lotus and buds hanging from a double line. Repeats every 64 units.
fn frieze() -> Picture {
    cut_out(128, 22, |c| {
        bar(c, (-2.0, 130.0), (0.0, 2.0), INK);
        bar(c, (-2.0, 130.0), (3.4, 5.4), OCHRE);
        for i in -1..5 {
            let x = i as f32 * 32.0 + 16.0;
            let arc: Vec<P> = (0..=10)
                .map(|j| j as f32 / 10.0)
                .map(|t| (x + 32.0 * t, 5.5 + 3.4 * (t * std::f32::consts::PI).sin()))
                .collect();
            c.line(&arc, 1.4, hex(INK));
            for (a, tint) in [(-0.85f32, LAPIS), (0.85, LAPIS), (-0.42, IVORY), (0.42, IVORY), (0.0, RED)] {
                let (s, k) = a.sin_cos();
                let tip = (x + s * 14.0, 6.0 + k * 13.5);
                let mid = (x + s * 7.5, 6.0 + k * 8.0);
                c.shape(
                    &[(x, 5.5), (mid.0 + 2.5 * k, mid.1 - 2.5 * s), tip, (mid.0 - 2.5 * k, mid.1 + 2.5 * s)],
                    hex(tint),
                    hex(INK),
                    1.0,
                );
            }
            c.shape(
                &[(x + 16.0, 8.0), (x + 19.0, 12.0), (x + 16.0, 17.0), (x + 13.0, 12.0)],
                hex(OCHRE),
                hex(INK),
                1.0,
            );
        }
    })
}

const COLUMN: usize = 88;
/// Two volutes springing from a triangle, under a stepped slab.
fn capital() -> Picture {
    cut_out(COLUMN, 84, |c| {
        let ink = hex(INK);
        let m = COLUMN as f32 / 2.0;
        for (half, y0, y1, tint) in [(42.0, 1.5, 9.0, IVORY), (37.0, 9.0, 16.0, OCHRE), (32.0, 16.0, 22.0, IVORY)] {
            c.shape(&[(m - half, y0), (m + half, y0), (m + half, y1), (m - half, y1)], hex(tint), ink, 1.8);
        }
        c.shape(&[(m - 27.0, 22.0), (m + 27.0, 22.0), (m + 18.0, 83.0), (m - 18.0, 83.0)], hex(IVORY), ink, 1.8);
        for s in [-1.0f32, 1.0] {
            let volute: Vec<P> = (0..46)
                .map(|i| {
                    let a = i as f32 * 0.21;
                    let r = 19.0 - a * 1.75;
                    (m + s * (22.0 - r * a.cos()), 44.0 - r * a.sin())
                })
                .collect();
            let mut stem = vec![(m + s * 13.0, 82.0), (m + s * 5.0, 62.0)];
            stem.extend(&volute);
            let stem = curve(&stem, 3);
            c.line(&stem, 8.4, ink);
            c.line(&stem, 4.8, hex(0xE3C486));
            c.shape(&ellipse((m + s * 22.0, 44.0), (3.6, 3.6), 14), hex(RED), ink, 1.2);
        }
        c.shape(&[(m, 50.0), (m + 11.0, 76.0), (m - 11.0, 76.0)], hex(LAPIS), ink, 1.8);
        c.shape(&[(m, 60.0), (m + 5.0, 72.0), (m - 5.0, 72.0)], hex(OCHRE), ink, 1.0);
        palmette(c, (m, 47.0), 1.15, (0.0, -1.0), hex(GREEN));
    })
}
fn round(x: f32) -> V {
    // Lit from the left.
    let t = (x - COLUMN as f32 / 2.0) / 19.0;
    let light = (1.0 - (t + 0.35).powi(2)).max(0.0).sqrt();
    mul(hex(IVORY), 0.55 + 0.45 * light)
}
/// One drum of the shaft. Repeats every 64 units.
fn shaft() -> Picture {
    Picture::new(COLUMN, 128, 0, 0, |x, y| {
        let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
        let d = 19.0 - (fx - COLUMN as f32 / 2.0).abs();
        // Noise on a ring, so that the drums join.
        let a = fy / 128.0 * std::f32::consts::TAU;
        let n = noise([a.cos() * 3.0 + fx * 0.12, a.sin() * 3.0, 4.0]) - 0.5;
        let c = if d < 2.0 {
            hex(INK)
        } else if fy < 1.6 {
            mul(round(fx), 0.7)
        } else {
            add(round(fx), [n * 0.09; 3])
        };
        [c[0], c[1], c[2], d.clamp(0.0, 1.0)]
    })
}
fn base() -> Picture {
    cut_out(COLUMN, 32, |c| {
        let m = COLUMN as f32 / 2.0;
        for (half, y0, y1, tint) in [(24.0, 1.0, 9.0, RED), (30.0, 9.0, 19.0, IVORY), (38.0, 19.0, 30.5, IVORY)] {
            c.shape(&[(m - half, y0), (m + half, y0), (m + half, y1), (m - half, y1)], hex(tint), hex(INK), 1.8);
        }
    })
}
/// The beam of a shrine: a row of cobras' hoods over a cavetto, as at Amrit.
/// Repeats every 32 units.
fn lintel() -> Picture {
    cut_out(64, 60, |c| {
        let ink = hex(INK);
        bar(c, (-2.0, 66.0), (0.0, 60.0), IVORY);
        for i in 0..4 {
            let x = i as f32 * 16.0 + 8.0;
            let hood =
                [(x - 5.5, 21.0), (x - 6.5, 10.0), (x - 2.5, 3.0), (x + 2.5, 3.0), (x + 6.5, 10.0), (x + 5.5, 21.0)];
            c.shape(&hood, hex([PURPLE, LAPIS][i % 2]), ink, 1.4);
            c.fill(&ellipse((x, 6.0), (3.0, 3.0), 12), hex(OCHRE), 1.0);
        }
        bar(c, (-2.0, 66.0), (21.0, 24.0), INK);
        for i in 0..8 {
            let x = i as f32 * 8.0;
            bar(c, (x + 1.0, x + 7.0), (24.0, 40.0), [0xD9C08C, 0xE8D3A2][i % 2]);
            bar(c, (x - 0.6, x + 0.8), (24.0, 40.0), 0x9A7A4C);
        }
        bar(c, (-2.0, 66.0), (40.0, 43.0), INK);
        bar(c, (-2.0, 66.0), (43.0, 57.0), 0xE4D0A0);
        bar(c, (-2.0, 66.0), (57.0, 60.0), INK);
    })
}
/// A walled city as reliefs show it: towers and a gate.
fn city(wall: u32) -> Picture {
    cut_out(48, 48, |c| {
        let ink = hex(INK);
        let tower = |x: f32, w: f32, top: f32| {
            [
                (x - w, 41.0),
                (x - w, top + 6.0),
                (x - w - 2.5, top + 6.0),
                (x - w - 2.5, top),
                (x - w * 0.4, top),
                (x - w * 0.4, top + 3.5),
                (x + w * 0.4, top + 3.5),
                (x + w * 0.4, top),
                (x + w + 2.5, top),
                (x + w + 2.5, top + 6.0),
                (x + w, top + 6.0),
                (x + w, 41.0),
            ]
        };
        c.shape(&[(8.0, 41.0), (8.0, 23.0), (40.0, 23.0), (40.0, 41.0)], hex(wall), ink, 2.6);
        for x in [9.5, 38.5] {
            c.shape(&tower(x, 4.6, 15.0), hex(wall), ink, 2.4);
        }
        c.shape(&tower(24.0, 6.4, 7.0), hex(wall), ink, 2.4);
        c.shape(&[(20.5, 41.0), (20.5, 32.0), (24.0, 28.5), (27.5, 32.0), (27.5, 41.0)], hex(CREAM), ink, 1.6);
    })
}
