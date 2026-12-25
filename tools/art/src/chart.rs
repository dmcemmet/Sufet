//! The world charts: the Great Sea in two overlapping sheets, painted on papyrus.
//!
//! No Phoenician map survives. The coasts are true, in degrees of longitude and
//! latitude; the manner is borrowed from the neighbours who did leave pictures of
//! land: water as rows of zigzags and hills as heaps of scales, as in Egypt and
//! Assyria, a hippocamp and a horse-headed ship from coins and reliefs, and a
//! border of palmettes and lotus from Phoenician ivories and bowls.
use crate::brush::*;
use crate::trace::*;
mod coasts;
pub use coasts::*;
mod marks;
pub use marks::*;

/// One sheet: the degrees it covers, and what swims and sails there. The degrees
/// must match `data/campaigns.ron`.
pub struct Sheet {
    lon: (f32, f32),
    lat: (f32, f32),
    /// Place, size, and 1 facing right or -1 facing left.
    ships: &'static [(f32, f32, f32, f32)],
    fish: &'static [(f32, f32, f32, f32, u32)],
    beast: P,
    sun: P,
}
/// From Carthage to the Levant.
pub const EAST: Sheet = Sheet {
    lon: (7.5, 37.5),
    lat: (29.5, 41.5),
    ships: &[(18.6, 35.6, 1.15, -1.0), (30.0, 33.9, 1.0, -1.0), (12.0, 39.9, 0.9, 1.0)],
    fish: &[
        (28.4, 32.2, 1.2, 1.0, OCHRE),
        (27.0, 32.7, 1.0, 1.0, GOLD),
        (26.7, 33.9, 0.9, -1.0, 0xC7B07A),
        (13.0, 34.6, 1.0, 1.0, OCHRE),
        (11.0, 38.6, 1.1, -1.0, GOLD),
        (18.6, 38.4, 1.1, 1.0, 0xC7B07A),
        (20.4, 34.3, 0.9, -1.0, OCHRE),
        (25.2, 38.75, 0.7, 1.0, GOLD),
        (31.6, 35.8, 0.8, 1.0, OCHRE),
    ],
    beast: (17.4, 33.1),
    sun: (24.6, 30.68),
};
/// From the ocean to Sicily.
pub const WEST: Sheet = Sheet {
    lon: (-12.0, 18.0),
    lat: (30.0, 42.0),
    ships: &[(5.6, 39.9, 1.15, -1.0), (-10.3, 38.0, 1.0, 1.0), (15.9, 34.3, 1.0, -1.0), (11.5, 40.6, 0.8, 1.0)],
    fish: &[
        (6.4, 38.4, 1.1, 1.0, OCHRE),
        (3.3, 37.7, 0.9, -1.0, GOLD),
        (-8.2, 36.2, 1.1, -1.0, OCHRE),
        (-9.6, 36.9, 0.9, 1.0, 0xC7B07A),
        (-10.6, 40.3, 1.0, 1.0, GOLD),
        (11.6, 39.2, 1.0, 1.0, 0xC7B07A),
        (16.6, 36.0, 1.1, -1.0, GOLD),
        (12.3, 35.4, 0.8, 1.0, OCHRE),
    ],
    beast: (-10.0, 33.5),
    sun: (2.6, 30.95),
};
impl Sheet {
    /// Where a place falls on the sheet.
    fn at(&self, p: P) -> P {
        (
            (p.0 - self.lon.0) / (self.lon.1 - self.lon.0) * W as f32,
            (self.lat.1 - p.1) / (self.lat.1 - self.lat.0) * H as f32,
        )
    }
    /// And what place lies under a point of it.
    fn degrees(&self, x: f32, y: f32) -> P {
        (self.lon.0 + x / W as f32 * (self.lon.1 - self.lon.0), self.lat.1 - y / H as f32 * (self.lat.1 - self.lat.0))
    }
}

const PAPYRUS: u32 = 0xE6D2A2;
const INK: u32 = 0x3A2416;
const OCHRE: u32 = 0xB4532B;
const GREEN: u32 = 0x5F7F45;
const BLUE: u32 = 0x5E9AA5;
const LAPIS: u32 = 0x2F6480;
const CREAM: u32 = 0xF3E7C6;
const GOLD: u32 = 0xD49A3A;
const W: usize = 2000;
const H: usize = 1000;
/// The painted border.
const EDGE: f32 = 34.0;

fn to_line(p: P, a: P, b: P) -> f32 {
    // Degrees of longitude are shorter than degrees of latitude here.
    let k = 0.82;
    let (px, py, bx, by) = ((p.0 - a.0) * k, p.1 - a.1, (b.0 - a.0) * k, b.1 - a.1);
    let t = ((px * bx + py * by) / (bx * bx + by * by).max(1e-9)).clamp(0.0, 1.0);
    (px - bx * t).hypot(py - by * t)
}
/// Degrees inland; negative at sea.
fn inland(land: &[Vec<P>], p: P) -> f32 {
    let mut d = 99.0f32;
    let mut inside = false;
    for poly in land {
        let mut odd = false;
        for i in 0..poly.len() {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            d = d.min(to_line(p, a, b));
            if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 {
                odd = !odd;
            }
        }
        inside |= odd;
    }
    let mut v = if inside { d } else { -d };
    for (x, y, r) in ISLES {
        v = v.max(r - ((p.0 - x) * 0.82).hypot(p.1 - y));
    }
    v
}
/// A river's course with its bends, which no straight line between points has.
pub fn course(sheet: &Sheet, line: &[P], seed: i32, wild: f32) -> Vec<P> {
    let on: Vec<P> = line.iter().map(|p| sheet.at(*p)).collect();
    let p = curve(&on, 24);
    let n = p.len();
    let mut far = 0.0;
    (0..n)
        .map(|i| {
            let (a, b) = (p[i.saturating_sub(1)], p[(i + 1).min(n - 1)]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let long = dx.hypot(dy).max(1e-3);
            far += long / 2.0;
            // The ends stay where they were put.
            let hold = (i.min(n - 1 - i) as f32 / 12.0).min(1.0);
            let of = |k: f32, z: f32| noise([far * k, seed as f32 * 7.3, z]) - 0.5;
            let bend = (of(0.022, 3.0) * 34.0 + of(0.07, 9.0) * 17.0) * hold * wild;
            (p[i].0 - dy / long * bend, p[i].1 + dx / long * bend)
        })
        .collect()
}

/// How deep inside a river each pixel lies, or how far from one: positive in the
/// water. Beyond `REACH` it is just far.
pub struct Waters(Vec<f32>);
const REACH: f32 = 46.0;
impl Waters {
    /// At a place on the sheet, in pixels.
    pub fn depth(&self, (x, y): P) -> f32 {
        self.0[(y.max(0.0) as usize).min(H - 1) * W + (x.max(0.0) as usize).min(W - 1)]
    }
    pub fn drawn(sheet: &Sheet) -> Waters {
        let mut all = vec![-REACH; W * H];
        let mut splat = |own: Vec<(P, P, f32, f32)>| {
            let mut near = std::collections::HashMap::new();
            for (a, b, wa, wb) in own {
                let (lx, ly) = (b.0 - a.0, b.1 - a.1);
                let long = (lx * lx + ly * ly).max(1e-6);
                let clip = |v: f32, n: usize| (v.max(0.0) as usize).min(n);
                for y in clip(a.1.min(b.1) - REACH, H)..clip(a.1.max(b.1) + REACH, H) {
                    for x in clip(a.0.min(b.0) - REACH, W)..clip(a.0.max(b.0) + REACH, W) {
                        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                        let t = (((px - a.0) * lx + (py - a.1) * ly) / long).clamp(0.0, 1.0);
                        let v = wa + (wb - wa) * t - (px - a.0 - lx * t).hypot(py - a.1 - ly * t);
                        let q: &mut f32 = near.entry(y * W + x).or_insert(-REACH);
                        *q = q.max(v);
                    }
                }
            }
            // Where two waters meet the bank between them is rounded off.
            for (i, v) in near {
                all[i] = swell(all[i], v, 5.0);
            }
        };
        for (i, (name, wide, line)) in RIVERS.iter().enumerate() {
            let great = name.starts_with("Nile");
            // The branches of the delta fan out calmly, or they would tangle.
            let p = course(sheet, line, i as i32, if great { 0.3 } else { 1.0 });
            let n = (p.len() - 1) as f32;
            // A river rises as a thread and opens at its mouth.
            let half = |i: usize| {
                let t = i as f32 / n;
                let grow = if great { 1.0 } else { t.powf(0.6) };
                (wide / 2.0 + 0.8) * grow * (1.0 + 0.5 * ((t - 0.8) / 0.2).max(0.0))
            };
            splat(p.windows(2).enumerate().map(|(i, s)| (s[0], s[1], half(i), half(i + 1))).collect());
        }
        for (p, r) in LAKES {
            let c = sheet.at(*p);
            splat(vec![((c.0, c.1 - r.1 + r.0), (c.0, c.1 + r.1 - r.0), r.0, r.0)]);
        }
        Waters(all)
    }
}

pub fn draw(sheet: &Sheet) -> Picture {
    // Rounded, as a brush would take them.
    let land: Vec<Vec<P>> = LAND
        .iter()
        .map(|l| {
            let ring: Vec<P> = l.iter().chain(&l[..1]).copied().collect();
            curve(&ring, 4)
        })
        .collect();
    let step = |a: f32, b: f32, x: f32| ((x - a) / (b - a)).clamp(0.0, 1.0);
    let waters = Waters::drawn(sheet);
    let mut c = Canvas::new(W, H, |x, y| {
        let p = sheet.degrees(x, y);
        // The sheet: strips laid across strips, worn and stained.
        let strips = noise([x * 0.9, y * 0.012, 5.0]) + noise([x * 0.012, y * 0.9, 6.0]) - 1.0;
        let sheets = ((x / 250.0).fract() < 0.008) as i32 as f32;
        let stain = fbm([x * 0.004, y * 0.004, 7.0]) - 0.5;
        let mut paper = add(hex(PAPYRUS), [strips * 0.085 + stain * 0.17 - sheets * 0.06; 3]);
        paper = mix(paper, hex(0xB98B4E), step(0.62, 0.8, fbm([x * 0.006, y * 0.006, 19.0])) * 0.3);
        // The brush rounds a coast and trembles a little.
        let tremble = (fbm([p.0 * 4.0, p.1 * 4.0, 1.0]) - 0.5) * 0.13;
        let shore = inland(&land, p) + tremble + (noise([p.0 * 9.0, p.1 * 9.0, 2.0]) - 0.5) * 0.07;
        // Rivers are cut out of the land, so that bank and coast are one line.
        let river = waters.depth((x, y)) * (sheet.lat.1 - sheet.lat.0) / H as f32;
        let d = -swell(-shore, river, 0.09);
        let uneven = fbm([x * 0.012, y * 0.02, 3.0]);
        let mut col = paper;
        if d > 0.0 {
            // A thin wash of green where rain falls, and bare sheet in the desert.
            let desert = step(33.6, 31.4, p.1 + (fbm([p.0, p.1, 3.0]) - 0.5) * 2.0);
            let wash = mix(hex(0xB9BC78), hex(0xE3BE7C), desert);
            col = mix(col, wash, 0.30 + 0.5 * uneven);
            // The delta, black with silt and green with crops.
            let delta = step(1.05, 0.55, (p.0 - 31.2).abs() * (1.1 + (31.5 - p.1).max(0.0) * 0.55))
                * step(30.1, 30.5, p.1)
                * step(32.0, 31.8, p.1);
            col = mix(col, hex(0x8FA35A), delta * 0.65);
            // Fields along the banks.
            col = mix(col, hex(0x8FA35A), step(-0.36, -0.04, river) * 0.5);
            col = mix(col, hex(0xC98F52), step(0.16, 0.0, shore) * 0.45);
        } else {
            col = mix(col, hex(BLUE), 0.62 + 0.45 * uneven);
            col = mix(col, hex(LAPIS), step(0.2, 2.2, -d) * 0.24);
            // Rows of zigzags stand for water, as they do in Egyptian writing.
            let row = (y / 17.0).floor();
            let shift = hash(row as i32, 0, 60) * 24.0;
            let tooth = (((x + shift) / 24.0).fract() - 0.5).abs() * 4.0 - 1.0;
            let off = (y - (row + 0.5) * 17.0 - tooth * 3.6).abs();
            let here = hash(((x + shift) / 24.0 / 9.0).floor() as i32, row as i32, 61);
            let ink = (1.7 - off).clamp(0.0, 1.0) * step(0.12, 0.3, -d) * if here > 0.12 { 0.38 } else { 0.0 };
            col = mix(col, hex(0x23506A), ink);
            // A pale line along the shore, as a painter leaves between two washes.
            let open = step(0.0, 0.05, -shore);
            col = mix(col, hex(CREAM), step(0.075, 0.045, -d) * 0.75 * open);
            col = mix(col, hex(0x7DB4BE), (1.0 - open) * 0.45);
        }
        // The coast itself, in black ink that thins and thickens.
        let nib = 0.008 + 0.016 * noise([x * 0.03, y * 0.03, 8.0]);
        // On a river the ink keeps to the bank, or it would fill the narrow ones.
        let bank = step(0.0, 0.05, shore);
        let line = d.abs().max(-d * bank * 9.0);
        let nib = nib * (1.0 - 0.3 * bank);
        mix(col, hex(INK), step(nib + 0.012, nib, line) * 0.9)
    });

    let tints = [0xB9764C, 0xC99261, 0xA88A5C, 0xBB6B52];
    for (n, (ridge, rows, size)) in RANGES.iter().enumerate() {
        let line = curve(&ridge.iter().map(|p| sheet.at(*p)).collect::<Vec<_>>(), 12);
        // Even steps along the ridge, then from the back to the front.
        let mut hills: Vec<P> = vec![];
        let mut next = 0.0;
        for s in line.windows(2) {
            next -= (s[1].0 - s[0].0).hypot(s[1].1 - s[0].1);
            if next <= 0.0 {
                next += size * 1.25;
                for r in 0..*rows {
                    let odd = if r % 2 == 1 { size * 0.62 } else { 0.0 };
                    hills.push((s[0].0 + odd, s[0].1 + (r as f32 - (*rows - 1) as f32 / 2.0) * size * 0.85));
                }
            }
        }
        hills.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.total_cmp(&b.0)));
        for (i, p) in hills.into_iter().enumerate() {
            let r = size * (0.9 + 0.25 * hash(n as i32, i as i32, 5));
            hill(&mut c, (p.0, p.1 + size * 0.5), r, hex(tints[(hash(i as i32, n as i32, 6) * 3.99) as usize]));
        }
    }
    let mut trees = TREES.to_vec();
    trees.sort_by(|a, b| b.2.total_cmp(&a.2));
    for (kind, x, y) in trees {
        tree(&mut c, kind, sheet.at((x, y)));
    }

    for (x, y, k, s) in sheet.ships {
        ship(&mut c, sheet.at((*x, *y)), *k, *s);
    }
    hippocamp(&mut c, sheet.at(sheet.beast), 1.35);
    for (x, y, k, s, tint) in sheet.fish {
        fish(&mut c, sheet.at((*x, *y)), *k, *s, hex(*tint));
    }
    winged_sun(&mut c, sheet.at(sheet.sun), 0.85);

    border(&mut c);
    // Years of hands: darker towards the edges, and lighter where it was folded.
    let mut out = c.picture();
    for (i, q) in out.px.iter_mut().enumerate() {
        let (x, y) = ((i % W) as f32, (i / W) as f32);
        let edge = x.min(y).min(W as f32 - x).min(H as f32 - y);
        let fold = [500.0, 1000.0, 1500.0].iter().map(|f| (x - f).abs()).fold(99.0, f32::min);
        let worn = noise([x * 0.05, y * 0.05, 90.0]) * noise([x * 0.4, y * 0.4, 91.0]);
        let light = (1.0 - fold / 3.0).max(0.0) * worn * 0.35 - (1.0 - edge / 120.0).max(0.0) * 0.10;
        for v in &mut q[..3] {
            *v = (*v + light).clamp(0.0, 1.0);
        }
    }
    out
}

/// The chart at another width, for the routes page.
pub fn reduced(p: &Picture, w: usize, h: usize) -> Picture {
    let (kx, ky) = (p.w as f32 / w as f32, p.h as f32 / h as f32);
    let mut o = Picture::new(w, h, 0, 0, |x, y| {
        let mut c = [0.0; 3];
        for k in 0..9 {
            let sx = ((x as f32 + ((k % 3) as f32 + 0.5) / 3.0) * kx) as usize;
            let sy = ((y as f32 + ((k / 3) as f32 + 0.5) / 3.0) * ky) as usize;
            let q = p.px[sy.min(p.h - 1) * p.w + sx.min(p.w - 1)];
            c = add(c, [q[0], q[1], q[2]]);
        }
        [c[0] / 9.0, c[1] / 9.0, c[2] / 9.0, 1.0]
    });
    o.sharpen(0.2);
    o
}
