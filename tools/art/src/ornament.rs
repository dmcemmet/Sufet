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
pub fn cut_out(w: usize, h: usize, paint: impl Fn(&mut Canvas)) -> Picture {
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
        ("bud_l", bud(1.0)),
        ("bud_r", bud(-1.0)),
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
    out.extend(nations());
    out.extend(crate::gods::all());
    out.extend(crate::gamepad::all());
    out
}

/// A lotus bud on its side, for the ends of a button. It opens to the right for 1.
fn bud(way: f32) -> Picture {
    let at = |x: f32, y: f32| (16.0 + (x - 16.0) * way, 12.0 + y);
    let leaf = |tip: P, a: P, b: P| -> Vec<P> {
        let curve = |c: P, back: bool| {
            (0..=8).map(move |i| {
                let t = if back { 8 - i } else { i } as f32 / 8.0;
                let (p, q, r) = ((1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t);
                at(p * 5.0 + q * c.0 + r * tip.0, q * c.1 + r * tip.1)
            })
        };
        curve(a, false).chain(curve(b, true)).collect()
    };
    cut_out(32, 24, |c| {
        for side in [-1.0, 1.0] {
            c.shape(&leaf((22.0, side * 8.5), (9.0, side * 9.0), (17.0, side * 2.0)), hex(LAPIS), hex(INK), 1.4);
        }
        c.shape(&leaf((28.0, 0.0), (15.0, -8.0), (15.0, 8.0)), hex(RED), hex(INK), 1.4);
        let (x, y) = at(5.0, 0.0);
        c.shape(&ellipse((x, y), (3.0, 3.0), 12), hex(OCHRE), hex(INK), 1.4);
    })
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

type Dots<'a> = &'a [P];
/// The marks of the peoples on the world map, 80 by 64: each by what its cities
/// were known for. Then the banners that say how they stand to us.
fn nations() -> Vec<(&'static str, Picture)> {
    let ink = hex(INK);
    let part = move |c: &mut Canvas, shape: Dots, tint: u32| c.shape(shape, hex(tint), ink, 2.0);
    let slab = move |c: &mut Canvas, x0: f32, y0: f32, x1: f32, y1: f32, tint: u32| {
        part(c, &[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], tint)
    };
    let wall = move |c: &mut Canvas, x0: f32, y0: f32, x1: f32, y1: f32, tint: u32| {
        slab(c, x0, y0, x1, y1, tint);
        let n = ((x1 - x0) / 7.0).round().max(2.0);
        let w = (x1 - x0) / (2.0 * n - 1.0);
        for i in 0..n as i32 {
            let x = x0 + 2.0 * i as f32 * w;
            slab(c, x, y0 - 4.0, x + w, y0 + 0.6, tint);
        }
    };
    let gate = move |c: &mut Canvas, x: f32, y: f32, w: f32, h: f32| {
        c.fill(&[(x - w, y), (x - w, y - h + w), (x, y - h), (x + w, y - h + w), (x + w, y)], ink, 1.0)
    };
    // The ground under a town, so that the mark sits on the map.
    let base = move |c: &mut Canvas| c.fill(&ellipse((40.0, 55.0), (36.0, 6.0), 24), hex(0x8E6E42), 0.55);
    let mark = |f: &dyn Fn(&mut Canvas)| {
        cut_out(80, 64, |c| {
            base(c);
            f(c);
        })
    };
    let banner = |f: &dyn Fn(&mut Canvas)| cut_out(36, 44, f);
    let pole = move |c: &mut Canvas| c.line(&[(6.0, 3.0), (6.0, 42.0)], 3.0, ink);
    vec![
        // Two pyramids behind the pylon of a temple.
        (
            "nation/egypt",
            mark(&|c| {
                for (x, w, h) in [(56.0, 22.0, 34.0), (24.0, 22.0, 42.0)] {
                    part(c, &[(x - w, 56.0), (x, 56.0 - h), (x + w, 56.0)], 0xE4C27A);
                    part(c, &[(x + w * 0.2, 56.0), (x, 56.0 - h), (x + w, 56.0)], 0xB98F4C);
                }
                for x in [33.0, 49.0] {
                    part(c, &[(x - 7.5, 57.0), (x - 5.5, 34.0), (x + 5.5, 34.0), (x + 7.5, 57.0)], IVORY);
                    slab(c, x - 7.0, 31.0, x + 7.0, 35.0, LAPIS);
                }
                slab(c, 39.0, 41.0, 43.0, 57.0, OCHRE);
            }),
        ),
        // A stepped tower with a shrine on top.
        (
            "nation/assyria",
            mark(&|c| {
                for (i, tint) in [0xB9774A, 0xE0C48C, LAPIS, 0xE0C48C].into_iter().enumerate() {
                    let (i, w) = (i as f32, 32.0 - i as f32 * 7.0);
                    slab(c, 40.0 - w, 46.0 - i * 10.0, 40.0 + w, 56.0 - i * 10.0, tint);
                }
                slab(c, 35.0, 8.0, 45.0, 16.0, GREEN);
                part(c, &[(36.0, 56.0), (38.0, 16.0), (42.0, 16.0), (44.0, 56.0)], IVORY);
            }),
        ),
        // A gable over columns.
        (
            "nation/greece",
            mark(&|c| {
                slab(c, 10.0, 51.0, 70.0, 57.0, 0xD8C39A);
                slab(c, 15.0, 24.0, 65.0, 51.0, 0xC9A876);
                for i in 0..5 {
                    let x = 18.0 + i as f32 * 11.0;
                    slab(c, x - 2.7, 26.0, x + 2.7, 51.0, IVORY);
                }
                slab(c, 11.0, 21.0, 69.0, 27.0, RED);
                part(c, &[(8.0, 21.0), (40.0, 6.0), (72.0, 21.0)], 0xE3C486);
                part(c, &[(20.0, 19.0), (40.0, 10.5), (60.0, 19.0)], LAPIS);
            }),
        ),
        // Walls and flat roofs on a hill.
        (
            "nation/levant",
            mark(&|c| {
                part(c, &[(4.0, 57.0), (16.0, 42.0), (64.0, 42.0), (76.0, 57.0)], 0x9CA065);
                wall(c, 30.0, 14.0, 48.0, 42.0, 0xE8D2A0);
                for (x0, x1, y) in [(18.0, 32.0, 26.0), (46.0, 62.0, 24.0)] {
                    slab(c, x0, y, x1, 42.0, 0xD9B981);
                }
                gate(c, 39.0, 30.0, 3.0, 9.0);
                wall(c, 11.0, 39.0, 69.0, 52.0, 0xCFAE76);
                gate(c, 40.0, 52.0, 4.5, 12.0);
            }),
        ),
        // Broad tents under a date palm.
        (
            "nation/libya",
            mark(&|c| {
                c.line(&[(60.0, 56.0), (62.0, 34.0), (60.0, 16.0)], 5.0, ink);
                c.line(&[(60.0, 56.0), (62.0, 34.0), (60.0, 16.0)], 2.4, hex(0x9A6A3C));
                for i in 0..7 {
                    let a = i as f32 * 0.62 - 0.3;
                    let (dx, dy) = (a.cos() * 15.0, -a.sin() * 9.0);
                    let leaf = curve(&[(60.0, 16.0), (60.0 - dx * 0.6, 12.0 + dy), (60.0 - dx, 20.0 + dy * 0.6)], 4);
                    c.line(&leaf, 5.2, ink);
                    c.line(&leaf, 2.8, hex(GREEN));
                }
                for (x, w, h, tint) in [(48.0, 17.0, 21.0, 0xA8402A), (24.0, 21.0, 27.0, 0x5A4436)] {
                    let top = 57.0 - h;
                    part(
                        c,
                        &[(x - w, 57.0), (x - w * 0.4, top + 4.0), (x, top), (x + w * 0.4, top + 4.0), (x + w, 57.0)],
                        tint,
                    );
                    part(c, &[(x - 4.0, 57.0), (x, top + 8.0), (x + 4.0, 57.0)], 0xE4D0A0);
                }
            }),
        ),
        // A nuraghe: a cone of great stones with a lower tower beside it.
        (
            "nation/sardinia",
            mark(&|c| {
                for (x, w, top, tint) in
                    [(60.0, 12.0, 32.0, 0x94887A), (22.0, 13.0, 30.0, 0xA89C8A), (40.0, 17.0, 10.0, 0xC0B39C)]
                {
                    part(c, &[(x - w, 57.0), (x - w * 0.66, top), (x + w * 0.66, top), (x + w, 57.0)], tint);
                    let mut y = top + 7.0;
                    while y < 55.0 {
                        let k = w * (0.66 + 0.34 * (y - top) / (57.0 - top)) - 1.5;
                        c.line(&[(x - k, y), (x + k, y)], 1.0, hex(0x6A5F52));
                        y += 7.0;
                    }
                }
                gate(c, 40.0, 57.0, 4.0, 13.0);
            }),
        ),
        // A hall of slender columns on a terrace.
        (
            "nation/persia",
            mark(&|c| {
                slab(c, 6.0, 46.0, 74.0, 57.0, 0xCDB68C);
                part(c, &[(30.0, 57.0), (36.0, 46.0), (44.0, 46.0), (50.0, 57.0)], IVORY);
                slab(c, 14.0, 22.0, 66.0, 46.0, 0x9A5A3A);
                for i in 0..6 {
                    let x = 16.0 + i as f32 * 9.6;
                    slab(c, x - 1.8, 20.0, x + 1.8, 46.0, IVORY);
                }
                slab(c, 10.0, 13.0, 70.0, 20.0, LAPIS);
                for i in 0..7 {
                    c.fill(&ellipse((15.0 + i as f32 * 8.4, 16.5), (1.8, 1.8), 10), hex(0xF0C860), 1.0);
                }
                wall(c, 24.0, 8.0, 56.0, 13.0, 0xE3C486);
            }),
        ),
        // Terracotta roofs over a wooden temple, and a round tomb.
        (
            "nation/etruria",
            mark(&|c| {
                part(c, &[(46.0, 57.0), (48.0, 44.0), (60.0, 36.0), (74.0, 44.0), (77.0, 57.0)], GREEN);
                slab(c, 47.0, 49.0, 76.0, 57.0, 0xD8C39A);
                gate(c, 61.0, 57.0, 3.0, 8.0);
                slab(c, 8.0, 28.0, 48.0, 57.0, 0xE8D2A0);
                for x in [12.0, 23.0, 34.0, 44.0] {
                    slab(c, x - 2.2, 28.0, x + 2.2, 57.0, 0x9A4A2A);
                }
                part(c, &[(2.0, 29.0), (28.0, 10.0), (54.0, 29.0)], 0xC0623A);
                for x in [8.0, 28.0, 48.0] {
                    c.fill(&ellipse((x, if x == 28.0 { 9.0 } else { 26.0 }), (3.0, 4.0), 10), hex(RED), 1.0);
                }
            }),
        ),
        // A gate of huge stones, with the triangle above its lintel.
        (
            "nation/mycenae",
            mark(&|c| {
                part(c, &[(3.0, 57.0), (7.0, 24.0), (28.0, 18.0), (28.0, 57.0)], 0xB9A684);
                part(c, &[(77.0, 57.0), (73.0, 24.0), (52.0, 18.0), (52.0, 57.0)], 0xB9A684);
                for (x0, x1) in [(6.0, 27.0), (53.0, 74.0)] {
                    for (i, y) in [27.0, 36.0, 46.0].into_iter().enumerate() {
                        c.line(&[(x0, y), (x1, y - 1.0)], 1.2, hex(0x6A5F52));
                        let x = x0 + 7.0 + i as f32 * 4.0;
                        c.line(&[(x, y), (x + 0.5, y + 9.0)], 1.2, hex(0x6A5F52));
                    }
                }
                part(c, &[(27.0, 24.0), (40.0, 6.0), (53.0, 24.0)], 0xD8C39A);
                slab(c, 38.4, 11.0, 41.6, 24.0, RED);
                for s in [-1.0, 1.0] {
                    c.line(
                        &curve(&[(40.0 + s * 9.0, 23.0), (40.0 + s * 5.0, 17.0), (40.0 + s * 4.0, 11.0)], 4),
                        3.4,
                        ink,
                    );
                }
                slab(c, 24.0, 24.0, 56.0, 30.0, 0xCDB68C);
                c.fill(&[(31.0, 57.0), (32.5, 30.0), (47.5, 30.0), (49.0, 57.0)], ink, 1.0);
            }),
        ),
        // Round houses with roofs of straw, behind a fence of stakes.
        (
            "nation/hillfort",
            mark(&|c| {
                part(c, &[(2.0, 57.0), (18.0, 38.0), (62.0, 38.0), (78.0, 57.0)], 0x9CA065);
                for (x, y, w) in [(56.0, 40.0, 13.0), (23.0, 41.0, 13.0), (40.0, 46.0, 16.0)] {
                    slab(c, x - w * 0.72, y - 10.0, x + w * 0.72, y, 0xD9C09A);
                    part(c, &[(x - w, y - 9.0), (x, y - 9.0 - w * 1.5), (x + w, y - 9.0)], 0xB8923E);
                    c.line(&[(x, y - 8.0 - w * 1.5), (x - w * 0.4, y - 10.0)], 1.1, hex(0x7A5A24));
                    c.line(&[(x, y - 8.0 - w * 1.5), (x + w * 0.4, y - 10.0)], 1.1, hex(0x7A5A24));
                    gate(c, x, y, 2.6, 7.5);
                }
                for i in 0..15 {
                    let x = 8.0 + i as f32 * 4.6;
                    part(c, &[(x - 1.8, 57.0), (x - 1.8, 48.0), (x, 45.0), (x + 1.8, 48.0), (x + 1.8, 57.0)], 0x9A6536);
                }
            }),
        ),
        // The sun of its kings on a round shield, before long pikes.
        (
            "nation/macedon",
            mark(&|c| {
                for i in 0..5 {
                    let x = 16.0 + i as f32 * 12.0;
                    c.line(&[(x, 56.0), (x + (x - 40.0) * 0.18, 5.0)], 2.6, hex(0x6E4A2C));
                    part(
                        c,
                        &[
                            (x + (x - 40.0) * 0.18 - 2.4, 9.0),
                            (x + (x - 40.0) * 0.19, 1.5),
                            (x + (x - 40.0) * 0.18 + 2.4, 9.0),
                        ],
                        0xC9CDD0,
                    );
                }
                c.shape(&ellipse((40.0, 36.0), (21.0, 21.0), 32), hex(LAPIS), ink, 2.4);
                for i in 0..12 {
                    let a = i as f32 * std::f32::consts::PI / 6.0;
                    let (u, v) = (a.sin(), -a.cos());
                    c.fill(
                        &[
                            (40.0 + v * 2.6, 36.0 - u * 2.6),
                            (40.0 + u * 17.5, 36.0 + v * 17.5),
                            (40.0 - v * 2.6, 36.0 + u * 2.6),
                        ],
                        hex(0xF0C860),
                        1.0,
                    );
                }
                c.shape(&ellipse((40.0, 36.0), (5.4, 5.4), 16), hex(0xF0C860), ink, 1.4);
            }),
        ),
        // A tiled temple on a high platform, and an eagle on a pole.
        (
            "nation/rome",
            mark(&|c| {
                slab(c, 4.0, 44.0, 58.0, 57.0, 0xCDB68C);
                part(c, &[(22.0, 57.0), (25.0, 44.0), (37.0, 44.0), (40.0, 57.0)], IVORY);
                slab(c, 9.0, 24.0, 53.0, 44.0, 0x9A5A3A);
                for i in 0..4 {
                    let x = 12.5 + i as f32 * 12.3;
                    slab(c, x - 2.4, 25.0, x + 2.4, 44.0, IVORY);
                }
                part(c, &[(2.0, 25.0), (31.0, 8.0), (60.0, 25.0)], 0xC0623A);
                part(c, &[(12.0, 23.4), (31.0, 12.6), (50.0, 23.4)], 0xE8D2A0);
                c.line(&[(68.0, 57.0), (68.0, 14.0)], 3.0, ink);
                slab(c, 63.0, 21.0, 73.0, 30.0, RED);
                part(c, &[(68.0, 17.0), (60.0, 11.0), (58.0, 3.5), (68.0, 9.5), (78.0, 3.5), (76.0, 11.0)], 0xF0C860);
            }),
        ),
        // Harbour towers with a ship between them.
        (
            "nation/phoenicia",
            mark(&|c| {
                c.fill(&ellipse((40.0, 54.0), (34.0, 7.0), 24), hex(LAPIS), 1.0);
                for x in [13.0, 67.0] {
                    wall(c, x - 8.0, 20.0, x + 8.0, 54.0, 0xE8D2A0);
                    slab(c, x - 8.0, 26.0, x + 8.0, 30.0, PURPLE);
                    gate(c, x, 42.0, 2.4, 7.0);
                }
                c.line(&[(40.0, 48.0), (40.0, 14.0)], 2.6, ink);
                part(c, &[(28.0, 18.0), (52.0, 18.0), (54.0, 38.0), (26.0, 38.0)], PURPLE);
                slab(c, 35.0, 18.0, 45.0, 38.0, IVORY);
                part(
                    c,
                    &[(20.0, 38.0), (24.0, 45.0), (56.0, 45.0), (61.0, 36.0), (57.0, 53.0), (24.0, 53.0)],
                    0x9A6536,
                );
            }),
        ),
        // One tower on a new shore, a palm, and a ship that has just come in.
        (
            "nation/colony",
            mark(&|c| {
                c.fill(&ellipse((46.0, 55.0), (30.0, 6.0), 24), hex(LAPIS), 1.0);
                wall(c, 14.0, 26.0, 32.0, 55.0, 0xE8D2A0);
                slab(c, 14.0, 32.0, 32.0, 36.0, LAPIS);
                gate(c, 23.0, 55.0, 3.0, 9.0);
                c.line(&[(7.0, 55.0), (8.0, 36.0)], 3.0, hex(0x6E4A2C));
                for (x, y) in [(0.0, 34.0), (3.0, 28.0), (9.0, 26.0), (14.0, 29.0)] {
                    c.line(&[(8.0, 36.0), (x, y)], 3.2, hex(0x5E7A3A));
                }
                c.line(&[(54.0, 48.0), (54.0, 20.0)], 2.4, ink);
                part(c, &[(44.0, 23.0), (64.0, 23.0), (66.0, 40.0), (42.0, 40.0)], IVORY);
                slab(c, 50.0, 23.0, 58.0, 40.0, PURPLE);
                part(
                    c,
                    &[(38.0, 40.0), (42.0, 46.0), (67.0, 46.0), (72.0, 38.0), (68.0, 53.0), (43.0, 53.0)],
                    0x9A6536,
                );
            }),
        ),
        // A small flag for a friend.
        (
            "stance/ally",
            banner(&|c| {
                pole(c);
                part(c, &[(7.0, 4.0), (31.0, 11.0), (7.0, 19.0)], 0x5F9148);
            }),
        ),
        // Our purple, with a star, over those who bowed to us.
        (
            "stance/vassal",
            banner(&|c| {
                pole(c);
                slab(c, 7.0, 4.0, 32.0, 24.0, PURPLE);
                for a in 0..4 {
                    let t = a as f32 * std::f32::consts::FRAC_PI_4;
                    let (x, y) = (7.0 * t.cos(), 7.0 * t.sin());
                    c.line(&[(19.5 - x, 14.0 - y), (19.5 + x, 14.0 + y)], 2.0, hex(0xF0C860));
                }
            }),
        ),
        // Crossed spears for a rival.
        (
            "stance/rival",
            banner(&|c| {
                for s in [-1.0, 1.0] {
                    let at = |t: f32| (18.0 + s * (t - 0.5) * 26.0, 40.0 - t * 34.0);
                    c.line(&[at(0.0), at(0.9)], 4.2, ink);
                    c.line(&[at(0.02), at(0.88)], 1.8, hex(0xC98A35));
                    let (x, y) = at(1.0);
                    part(c, &[(x + s * 1.5, y - 3.0), (x + s * 2.0, y + 7.0), (x - s * 6.5, y + 3.0)], 0xD8DCE0);
                }
                part(c, &ellipse((18.0, 24.0), (7.5, 7.5), 18), RED);
                part(c, &ellipse((18.0, 24.0), (2.8, 2.8), 12), 0xE3C486);
            }),
        ),
        // A crown over those we bow to.
        (
            "stance/lord",
            banner(&|c| {
                part(
                    c,
                    &[(4.0, 34.0), (2.0, 13.0), (11.0, 22.0), (18.0, 8.0), (25.0, 22.0), (34.0, 13.0), (32.0, 34.0)],
                    0xE8B840,
                );
                slab(c, 4.0, 31.0, 32.0, 37.0, RED);
                for x in [2.8, 18.0, 33.2] {
                    c.fill(&ellipse((x, if x == 18.0 { 7.0 } else { 12.0 }), (2.6, 2.6), 10), hex(PURPLE), 1.0);
                }
            }),
        ),
        // A torch over a vassal in revolt.
        (
            "stance/rebel",
            banner(&|c| {
                part(c, &[(14.0, 20.0), (22.0, 20.0), (19.5, 42.0), (16.5, 42.0)], 0x8A5630);
                part(
                    c,
                    &curve(
                        &[(18.0, 21.0), (8.0, 16.0), (12.0, 8.0), (18.0, 1.0), (22.0, 8.0), (28.0, 14.0), (18.0, 21.0)],
                        5,
                    ),
                    0xE0602A,
                );
                c.fill(&ellipse((18.0, 14.5), (4.0, 5.0), 14), hex(0xF8D060), 1.0);
            }),
        ),
        // Coins and shields, to be counted: wealth and strength.
        (
            "pip/coin",
            cut_out(16, 18, |c| {
                part(c, &ellipse((8.0, 9.0), (6.0, 6.0), 16), 0xD8DCE0);
                c.line(&ellipse((8.0, 9.0), (3.0, 3.0), 12), 1.0, hex(0x7A8088));
            }),
        ),
        (
            "pip/hollow",
            cut_out(16, 18, |c| {
                let rim = [(2.0, 3.0), (14.0, 3.0), (13.5, 10.0), (8.0, 16.0), (2.5, 10.0), (2.0, 3.0)];
                c.fill(&rim, hex(0xB79C6A), 0.35);
                c.line(&rim, 1.2, hex(0x8E7650));
            }),
        ),
        (
            "pip/shield",
            cut_out(16, 18, |c| {
                part(c, &[(2.0, 3.0), (14.0, 3.0), (13.5, 10.0), (8.0, 16.0), (2.5, 10.0)], RED);
                c.line(&[(8.0, 4.0), (8.0, 14.0)], 1.4, hex(0xF0C860));
            }),
        ),
        // An army on the road, and a fleet at sea.
        (
            "march/land",
            cut_out(48, 40, |c| {
                for i in 0..4 {
                    let x = 7.0 + i as f32 * 10.0;
                    c.line(&[(x + 6.0, 3.0), (x + 4.0, 32.0)], 2.4, ink);
                    part(c, &ellipse((x, 13.0), (3.6, 4.0), 12), 0xC08858);
                    part(c, &[(x - 5.0, 17.0), (x + 5.0, 17.0), (x + 4.5, 34.0), (x - 4.5, 34.0)], 0xE8D8B0);
                    part(c, &ellipse((x, 24.0), (5.0, 6.0), 14), PURPLE);
                }
            }),
        ),
        (
            "march/sea",
            cut_out(48, 40, |c| {
                c.line(&[(23.0, 30.0), (23.0, 3.0)], 2.4, ink);
                part(c, &[(13.0, 6.0), (33.0, 6.0), (35.0, 22.0), (11.0, 22.0)], PURPLE);
                part(c, &[(4.0, 16.0), (8.0, 25.0), (38.0, 25.0), (47.0, 31.0), (38.0, 34.0), (8.0, 34.0)], 0x9A6536);
                for i in 0..6 {
                    let x = 11.0 + i as f32 * 5.0;
                    c.line(&[(x, 29.0), (x - 3.0, 39.0)], 1.4, ink);
                }
            }),
        ),
    ]
}
