//! A sheet to paint on with a reed brush: strokes, washes and outlines.
use crate::trace::*;

pub type P = (f32, f32);

pub fn hex(v: u32) -> V {
    [(v >> 16 & 255) as f32 / 255.0, (v >> 8 & 255) as f32 / 255.0, (v & 255) as f32 / 255.0]
}
/// Smooth noise in the plane that repeats after `n` cells each way.
pub fn lattice(x: f32, y: f32, n: (i32, i32), seed: i32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let f = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (f(x - xi), f(y - yi));
    let h = |i: i32, j: i32| hash((xi as i32 + i).rem_euclid(n.0), (yi as i32 + j).rem_euclid(n.1), seed);
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    l(l(h(0, 0), h(1, 0), u), l(h(0, 1), h(1, 1), u), v)
}

pub struct Canvas {
    pub w: usize,
    pub h: usize,
    pub px: Vec<V>,
    /// How many pixels one unit of a drawing takes.
    pub scale: f32,
}
impl Canvas {
    pub fn new(w: usize, h: usize, f: impl Fn(f32, f32) -> V + Sync) -> Canvas {
        let p = Picture::new(w, h, 0, 0, |x, y| {
            let c = f(x as f32 + 0.5, y as f32 + 0.5);
            [c[0], c[1], c[2], 1.0]
        });
        Canvas { w, h, px: p.px.iter().map(|c| [c[0], c[1], c[2]]).collect(), scale: 1.0 }
    }
    pub fn picture(&self) -> Picture {
        Picture::new(self.w, self.h, 0, 0, |x, y| {
            let c = self.px[y * self.w + x].map(|v| v.clamp(0.0, 1.0));
            [c[0], c[1], c[2], 1.0]
        })
    }
    /// Blend a colour over a box by how much `cover` says, 0 to 1.
    fn blend(&mut self, (x0, y0, x1, y1): (f32, f32, f32, f32), c: V, cover: impl Fn(f32, f32) -> f32) {
        let clip = |v: f32, n: usize| (v.max(0.0) as usize).min(n);
        for y in clip(y0, self.h)..clip(y1 + 1.0, self.h) {
            for x in clip(x0, self.w)..clip(x1 + 1.0, self.w) {
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                let a = cover(fx, fy);
                if a > 0.0 {
                    // Pigment lies unevenly on the fibres.
                    let a = a * (0.80 + 0.28 * noise([fx * 0.35, fy * 0.35, 77.0])).min(1.0);
                    let q = &mut self.px[y * self.w + x];
                    *q = mix(*q, c, a);
                }
            }
        }
    }
    /// A stroke whose width may change along it, from 0 to 1.
    pub fn stroke(&mut self, line: &[P], width: impl Fn(f32) -> f32, c: V, alpha: f32) {
        if line.len() < 2 {
            return;
        }
        let k = self.scale;
        let line: Vec<P> = line.iter().map(|p| (p.0 * k, p.1 * k)).collect();
        let width = |t: f32| width(t) * k;
        let n = (line.len() - 1) as f32;
        let most = (0..=20).map(|i| width(i as f32 / 20.0)).fold(0.0, f32::max) + 2.0;
        // Long strokes go down in pieces, each owning the pixels nearest to it.
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, 0.0f32, 0.0f32);
        for (x, y) in &line {
            (x0, y0, x1, y1) = (x0.min(x - most), y0.min(y - most), x1.max(x + most), y1.max(y + most));
        }
        let (bx, by) = (x0.max(0.0) as usize, y0.max(0.0) as usize);
        let (bw, bh) = ((x1 - bx as f32).max(0.0) as usize + 2, (y1 - by as f32).max(0.0) as usize + 2);
        let mut cover = vec![0.0f32; bw * bh];
        for (i, s) in line.windows(2).enumerate() {
            let (a, b) = (s[0], s[1]);
            let (lx, ly) = (b.0 - a.0, b.1 - a.1);
            let long = (lx * lx + ly * ly).max(1e-6);
            let range = |lo: f32, hi: f32, o: usize, n: usize| {
                let f = |v: f32| ((v - o as f32).max(0.0) as usize).min(n);
                f(lo - most)..f(hi + most + 1.0)
            };
            for y in range(a.1.min(b.1), a.1.max(b.1), by, bh) {
                for x in range(a.0.min(b.0), a.0.max(b.0), bx, bw) {
                    let (px, py) = ((bx + x) as f32 + 0.5, (by + y) as f32 + 0.5);
                    let t = (((px - a.0) * lx + (py - a.1) * ly) / long).clamp(0.0, 1.0);
                    let d = (px - a.0 - lx * t).hypot(py - a.1 - ly * t);
                    let hand = 0.8 + 0.4 * noise([px * 0.05, py * 0.05, 31.0]);
                    let v = (width((i as f32 + t) / n) * 0.5 * hand - d + 0.5).clamp(0.0, 1.0);
                    let q = &mut cover[y * bw + x];
                    *q = q.max(v);
                }
            }
        }
        self.blend((x0, y0, x1, y1), c, |x, y| {
            alpha * cover.get((y as usize - by) * bw + (x as usize - bx)).copied().unwrap_or(0.0)
        });
    }
    pub fn line(&mut self, line: &[P], width: f32, c: V) {
        self.stroke(line, |_| width, c, 1.0);
    }
    /// A filled outline.
    pub fn fill(&mut self, shape: &[P], c: V, alpha: f32) {
        let shape: Vec<P> = shape.iter().map(|p| (p.0 * self.scale, p.1 * self.scale)).collect();
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, 0.0f32, 0.0f32);
        for (x, y) in &shape {
            (x0, y0, x1, y1) = (x0.min(*x), y0.min(*y), x1.max(*x), y1.max(*y));
        }
        let inside = |x: f32, y: f32| {
            let mut odd = false;
            for i in 0..shape.len() {
                let (a, b) = (shape[i], shape[(i + 1) % shape.len()]);
                if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 {
                    odd = !odd;
                }
            }
            odd
        };
        self.blend((x0, y0, x1, y1), c, |x, y| {
            let n =
                (0..9).filter(|k| inside(x + ((k % 3) as f32 - 1.0) / 3.0, y + ((k / 3) as f32 - 1.0) / 3.0)).count();
            alpha * n as f32 / 9.0
        });
    }
    /// Filled, then outlined.
    pub fn shape(&mut self, shape: &[P], fill: V, edge: V, width: f32) {
        self.fill(shape, fill, 1.0);
        let mut ring = shape.to_vec();
        ring.push(shape[0]);
        self.line(&ring, width, edge);
    }
}

/// A smooth line through all the points, with this many steps between them.
pub fn curve(p: &[P], steps: usize) -> Vec<P> {
    if steps < 2 || p.len() < 3 {
        return p.to_vec();
    }
    let at = |i: isize| p[i.clamp(0, p.len() as isize - 1) as usize];
    let mut out = vec![];
    for i in 0..p.len() - 1 {
        let (a, b, c, d) = (at(i as isize - 1), p[i], p[i + 1], at(i as isize + 2));
        for k in 0..steps {
            let t = k as f32 / steps as f32;
            let f = |a: f32, b: f32, c: f32, d: f32| {
                0.5 * (2.0 * b
                    + (c - a) * t
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
                    + (3.0 * b - a - 3.0 * c + d) * t * t * t)
            };
            out.push((f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1)));
        }
    }
    out.push(p[p.len() - 1]);
    out
}
pub fn ellipse(c: P, r: P, steps: usize) -> Vec<P> {
    (0..steps)
        .map(|i| i as f32 / steps as f32 * std::f32::consts::TAU)
        .map(|a| (c.0 + r.0 * a.cos(), c.1 + r.1 * a.sin()))
        .collect()
}
