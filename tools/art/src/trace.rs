//! A small ray tracer for sprites, in the game's 2:1 projection.
//! One unit is one tile; z points up. Runs offline only.
use crate::soft::Soft;
use rayon::prelude::*;
use std::f32::consts::PI;
use std::sync::Arc;

pub type V = [f32; 3];
pub fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn mul(a: V, k: f32) -> V {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn norm(a: V) -> V {
    mul(a, 1.0 / dot(a, a).sqrt().max(1e-9))
}
pub fn mix(a: V, b: V, t: f32) -> V {
    add(mul(a, 1.0 - t), mul(b, t))
}

pub fn hash(x: i32, y: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1)
        ^ (y as u32).wrapping_mul(0x85EB_CA77)
        ^ (z as u32).wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) & 0xFF_FFFF) as f32 / 16_777_215.0
}
/// Value noise in 0..1.
pub fn noise(p: V) -> f32 {
    let i = p.map(|c| c.floor());
    let f = [p[0] - i[0], p[1] - i[1], p[2] - i[2]].map(|t| t * t * (3.0 - 2.0 * t));
    let i = i.map(|c| c as i32);
    let mut out = 0.0;
    for k in 0..8 {
        let (a, b, c) = (k & 1, k >> 1 & 1, k >> 2 & 1);
        let w = |t: f32, b: i32| if b == 1 { t } else { 1.0 - t };
        out += hash(i[0] + a, i[1] + b, i[2] + c) * w(f[0], a) * w(f[1], b) * w(f[2], c);
    }
    out
}
/// How near a point is to the middle of its cell, where cells lie as close as
/// scales, from 1 in the middle to 0 on the seam. The second value is the cell's own.
fn cells(p: V) -> (f32, f32) {
    let i = p.map(|c| c.floor() as i32);
    let (mut first, mut second, mut own) = (9.0f32, 9.0f32, 0.0);
    for k in 0..27 {
        let c = [i[0] + k % 3 - 1, i[1] + k / 3 % 3 - 1, i[2] + k / 9 - 1];
        let at = |s: i32| 0.5 + (hash(c[0] + s, c[1] - s, c[2] + 7 * s) - 0.5) * 0.7;
        let to = sub([c[0] as f32 + at(11), c[1] as f32 + at(23), c[2] as f32 + at(37)], p);
        let d = dot(to, to).sqrt();
        if d < first {
            (second, first, own) = (first, d, hash(c[2], c[0], c[1]));
        } else {
            second = second.min(d);
        }
    }
    (((second - first) * 2.2).min(1.0), own)
}
pub fn fbm(p: V) -> f32 {
    noise(p) * 0.55 + noise(mul(p, 2.13)) * 0.28 + noise(mul(p, 4.41)) * 0.17
}

#[derive(Clone, Copy, Debug)]
pub enum Mat {
    Flat(V),
    /// Painted or limed plaster over brick.
    Plaster(V),
    Mudbrick,
    /// Squared limestone, block height in tiles.
    Ashlar(V, f32),
    /// Planks across the given local axis.
    Wood(V, usize),
    /// Reeds or straw combed along an axis.
    Reed(V, usize),
    MudRoof,
    Cloth(V, V, f32),
    Dirt(V),
    Leaf(V),
    Bark,
    Rock(V),
    Water,
    Clay(V),
    Metal(V),
    Skin(V),
    Hair(V),
    /// The hide of a serpent: overlapping scales, and a pale belly.
    Scales(V),
    /// Worn linen or wool, with a border of another colour below a height.
    Garb(V, V, f32),
    Glow(V),
    /// Rows of a crop, from 0 (bare) to 1 (ripe).
    Field(f32),
}

#[derive(Clone, Debug)]
pub enum Prim {
    Box(V, V),
    /// Centre x, y; bottom, top; radii at bottom and top.
    Cone(f32, f32, f32, f32, f32, f32),
    Ell(V, V),
    Cap(V, V, f32),
    Tri(V, V, V),
    /// Footprint ground with a ragged edge: size in tiles.
    Ground(f32),
    /// Flesh, hair and hanging cloth.
    Soft(Arc<Soft>),
}

#[derive(Clone, Copy)]
pub struct Xf {
    c: f32,
    s: f32,
    t: V,
    k: f32,
}
impl Xf {
    pub const ID: Xf = Xf { c: 1.0, s: 0.0, t: [0.0; 3], k: 1.0 };
    /// Scale, then turn about z, then move.
    pub fn new(angle: f32, t: V, k: f32) -> Xf {
        Xf { c: angle.cos(), s: angle.sin(), t, k }
    }
    fn rot(&self, v: V) -> V {
        [v[0] * self.c - v[1] * self.s, v[0] * self.s + v[1] * self.c, v[2]]
    }
    fn unrot(&self, v: V) -> V {
        [v[0] * self.c + v[1] * self.s, -v[0] * self.s + v[1] * self.c, v[2]]
    }
    fn point(&self, p: V) -> V {
        add(self.rot(mul(p, self.k)), self.t)
    }
    fn inv_point(&self, p: V) -> V {
        mul(self.unrot(sub(p, self.t)), 1.0 / self.k)
    }
    fn then(&self, inner: Xf) -> Xf {
        Xf {
            c: self.c * inner.c - self.s * inner.s,
            s: self.s * inner.c + self.c * inner.s,
            t: self.point(inner.t),
            k: self.k * inner.k,
        }
    }
}

struct Obj {
    prim: Prim,
    mat: Mat,
    xf: Xf,
    lo: V,
    hi: V,
}

pub struct Scene {
    objs: Vec<Obj>,
    xf: Xf,
    nodes: Vec<(V, V, u32, u32)>,
    pub seed: f32,
}
impl Default for Scene {
    fn default() -> Self {
        Scene { objs: vec![], xf: Xf::ID, nodes: vec![], seed: 0.0 }
    }
}

struct Hit {
    t: f32,
    n: V,
    obj: usize,
    local: V,
    ln: V,
}

fn slab(o: V, d: V, lo: V, hi: V) -> Option<(f32, f32, usize, usize)> {
    let (mut a, mut b, mut ax, mut bx) = (f32::MIN, f32::MAX, 0, 0);
    for i in 0..3 {
        let inv = 1.0 / if d[i].abs() < 1e-9 { 1e-9 } else { d[i] };
        let (mut t0, mut t1) = ((lo[i] - o[i]) * inv, (hi[i] - o[i]) * inv);
        if t0 > t1 {
            std::mem::swap(&mut t0, &mut t1);
        }
        if t0 > a {
            a = t0;
            ax = i;
        }
        if t1 < b {
            b = t1;
            bx = i;
        }
    }
    (a <= b).then_some((a, b, ax, bx))
}

impl Prim {
    fn bounds(&self) -> (V, V) {
        match *self {
            Prim::Box(a, b) => (a, b),
            Prim::Cone(x, y, z0, z1, r0, r1) => {
                let r = r0.max(r1);
                ([x - r, y - r, z0], [x + r, y + r, z1])
            }
            Prim::Ell(c, r) => (sub(c, r), add(c, r)),
            Prim::Cap(a, b, r) => (
                [a[0].min(b[0]) - r, a[1].min(b[1]) - r, a[2].min(b[2]) - r],
                [a[0].max(b[0]) + r, a[1].max(b[1]) + r, a[2].max(b[2]) + r],
            ),
            Prim::Tri(a, b, c) => {
                ([0, 1, 2].map(|i| a[i].min(b[i]).min(c[i]) - 1e-3), [0, 1, 2].map(|i| a[i].max(b[i]).max(c[i]) + 1e-3))
            }
            Prim::Ground(n) => ([0.0, 0.0, -0.01], [n, n, 0.012]),
            Prim::Soft(ref s) => (s.lo, s.hi),
        }
    }
    /// Nearest hit beyond `min`, with an outward normal.
    fn hit(&self, o: V, d: V, min: f32) -> Option<(f32, V)> {
        match *self {
            Prim::Box(lo, hi) => {
                let (a, b, ax, bx) = slab(o, d, lo, hi)?;
                let (t, i, s) = if a > min {
                    (a, ax, -1.0)
                } else if b > min {
                    (b, bx, 1.0)
                } else {
                    return None;
                };
                let mut n = [0.0; 3];
                n[i] = s * d[i].signum();
                Some((t, n))
            }
            Prim::Ground(n) => {
                let t = (0.012 - o[2]) / d[2];
                if t <= min {
                    return None;
                }
                let p = add(o, mul(d, t));
                let edge = p[0].min(p[1]).min(n - p[0]).min(n - p[1]);
                let rag = fbm([p[0] * 5.0, p[1] * 5.0, 3.0]) * 0.22 - 0.05;
                (edge > rag.max(0.0)).then_some((t, [0.0, 0.0, 1.0]))
            }
            Prim::Soft(ref s) => {
                let (a, b, ..) = slab(o, d, s.lo, s.hi)?;
                s.march(o, d, a.max(min), b)
            }
            Prim::Ell(c, r) => {
                let oc = sub(o, c);
                let (p, q) = ([oc[0] / r[0], oc[1] / r[1], oc[2] / r[2]], [d[0] / r[0], d[1] / r[1], d[2] / r[2]]);
                let (a, b, k) = (dot(q, q), dot(p, q), dot(p, p) - 1.0);
                let h = b * b - a * k;
                if h < 0.0 {
                    return None;
                }
                let h = h.sqrt();
                let t = [(-b - h) / a, (-b + h) / a].into_iter().find(|t| *t > min)?;
                let s = add(p, mul(q, t));
                Some((t, norm([s[0] / r[0], s[1] / r[1], s[2] / r[2]])))
            }
            Prim::Cone(cx, cy, z0, z1, r0, r1) => {
                let k = (r1 - r0) / (z1 - z0);
                let (ox, oy) = (o[0] - cx, o[1] - cy);
                let ro = r0 + (o[2] - z0) * k;
                let rd = d[2] * k;
                let a = d[0] * d[0] + d[1] * d[1] - rd * rd;
                let b = ox * d[0] + oy * d[1] - ro * rd;
                let c = ox * ox + oy * oy - ro * ro;
                let mut best: Option<(f32, V)> = None;
                let mut take = |t: f32, n: V| {
                    if t > min && best.is_none_or(|b| t < b.0) {
                        best = Some((t, n));
                    }
                };
                let h = b * b - a * c;
                if h >= 0.0 && a.abs() > 1e-9 {
                    for t in [(-b - h.sqrt()) / a, (-b + h.sqrt()) / a] {
                        let z = o[2] + d[2] * t;
                        if z >= z0 && z <= z1 {
                            take(t, norm([ox + d[0] * t, oy + d[1] * t, -k * (r0 + (z - z0) * k)]));
                        }
                    }
                }
                for (z, r, s) in [(z0, r0, -1.0), (z1, r1, 1.0)] {
                    let t = (z - o[2]) / d[2];
                    let (x, y) = (ox + d[0] * t, oy + d[1] * t);
                    if x * x + y * y <= r * r {
                        take(t, [0.0, 0.0, s]);
                    }
                }
                best
            }
            Prim::Cap(a, b, r) => {
                let ba = sub(b, a);
                let oa = sub(o, a);
                let (baba, bard, baoa, rdoa, oaoa) = (dot(ba, ba), dot(ba, d), dot(ba, oa), dot(d, oa), dot(oa, oa));
                let (qa, qb, qc) =
                    (baba - bard * bard, baba * rdoa - baoa * bard, baba * oaoa - baoa * baoa - r * r * baba);
                let h = qb * qb - qa * qc;
                if h < 0.0 {
                    return None;
                }
                let t = (-qb - h.sqrt()) / qa;
                let y = baoa + t * bard;
                if y > 0.0 && y < baba && t > min {
                    let p = add(o, mul(d, t));
                    return Some((t, norm(sub(p, add(a, mul(ba, y / baba))))));
                }
                let c = if y <= 0.0 { a } else { b };
                Prim::Ell(c, [r; 3]).hit(o, d, min)
            }
            Prim::Tri(a, b, c) => {
                let (e1, e2) = (sub(b, a), sub(c, a));
                let p = cross(d, e2);
                let det = dot(e1, p);
                if det.abs() < 1e-9 {
                    return None;
                }
                let s = sub(o, a);
                let u = dot(s, p) / det;
                let q = cross(s, e1);
                let v = dot(d, q) / det;
                let t = dot(e2, q) / det;
                if u < 0.0 || v < 0.0 || u + v > 1.0 || t <= min {
                    return None;
                }
                let n = norm(cross(e1, e2));
                Some((t, if dot(n, d) > 0.0 { mul(n, -1.0) } else { n }))
            }
        }
    }
}

pub const SUN: V = [-0.274, 0.566, 0.777];
const FILL: V = [0.87, 0.17, 0.46];
/// Direction from the eye into the scene: 30 degrees above the horizon.
const VIEW: V = [-0.612_372, -0.612_372, -0.5];
/// Pixels per unit of height when a tile is 128 pixels wide.
pub const Z_PX: f32 = 78.384;

impl Scene {
    /// How far the first `held` shapes go into the bodies after them, and where.
    /// Hands are left out: they close round what they hold.
    #[cfg(test)]
    pub(crate) fn deepest(&self, held: usize) -> (f32, V) {
        let mut worst = (0.0, [0.0; 3]);
        let bodies: Vec<&Soft> = self.objs[held..]
            .iter()
            .filter_map(|o| if let Prim::Soft(s) = &o.prim { Some(&**s) } else { None })
            .filter(|s| s.hi[2] - s.lo[2] > 0.07 || s.hi[1] - s.lo[1] > 0.07)
            .collect();
        for o in self.objs[..held].iter().filter(|o| !matches!(o.prim, Prim::Soft(_))) {
            // Points through the shape: along a rod, or a grid in its box.
            let mut points = vec![];
            match o.prim {
                Prim::Cap(a, b, _) => points.extend((0..=20).map(|i| mix(a, b, i as f32 / 20.0))),
                _ => {
                    let (lo, hi) = o.prim.bounds();
                    for i in 0..27 {
                        let t = [i % 3, i / 3 % 3, i / 9].map(|k| 0.15 + 0.35 * k as f32);
                        points.push([0, 1, 2].map(|k| lo[k] + (hi[k] - lo[k]) * t[k]));
                    }
                }
            }
            for p in points {
                let p = o.xf.point(p);
                for b in &bodies {
                    let d = -b.dist(p);
                    if d > worst.0 {
                        worst = (d, p);
                    }
                }
            }
        }
        worst
    }
    /// Every shape in words, enough to tell two scenes apart.
    pub fn describe(&self) -> String {
        let mut s = format!("{}", self.seed);
        for o in &self.objs {
            s += &format!("{:?}{:?}{:?}{:?}{}{}", o.prim, o.mat, o.xf.t, o.xf.c, o.xf.s, o.xf.k);
        }
        s
    }
    /// How many shapes it holds.
    pub fn count(&self) -> usize {
        self.objs.len()
    }
    pub fn push(&mut self, prim: Prim, mat: Mat) {
        let (lo, hi) = prim.bounds();
        let (mut wl, mut wh) = ([f32::MAX; 3], [f32::MIN; 3]);
        for k in 0..8 {
            let p = self.xf.point([
                if k & 1 == 0 { lo[0] } else { hi[0] },
                if k & 2 == 0 { lo[1] } else { hi[1] },
                if k & 4 == 0 { lo[2] } else { hi[2] },
            ]);
            for i in 0..3 {
                wl[i] = wl[i].min(p[i]);
                wh[i] = wh[i].max(p[i]);
            }
        }
        self.objs.push(Obj { prim, mat, xf: self.xf, lo: wl, hi: wh });
    }
    /// Draw with a nested transform.
    pub fn at(&mut self, angle: f32, t: V, k: f32, f: impl FnOnce(&mut Scene)) {
        let old = self.xf;
        self.xf = old.then(Xf::new(angle, t, k));
        f(self);
        self.xf = old;
    }
    pub fn bx(&mut self, a: V, b: V, m: Mat) {
        self.push(Prim::Box(a, b), m);
    }
    pub fn cyl(&mut self, x: f32, y: f32, z0: f32, z1: f32, r: f32, m: Mat) {
        self.push(Prim::Cone(x, y, z0, z1, r, r), m);
    }
    pub fn cone(&mut self, x: f32, y: f32, z0: f32, z1: f32, r0: f32, r1: f32, m: Mat) {
        self.push(Prim::Cone(x, y, z0, z1, r0, r1), m);
    }
    pub fn ell(&mut self, c: V, r: V, m: Mat) {
        self.push(Prim::Ell(c, r), m);
    }
    pub fn cap(&mut self, a: V, b: V, r: f32, m: Mat) {
        self.push(Prim::Cap(a, b, r), m);
    }
    pub fn soft(&mut self, s: Soft, m: Mat) {
        self.push(Prim::Soft(Arc::new(s.sized())), m);
    }
    pub fn quad(&mut self, a: V, b: V, c: V, d: V, m: Mat) {
        self.push(Prim::Tri(a, b, c), m);
        self.push(Prim::Tri(a, c, d), m);
    }

    fn build(&mut self) {
        self.nodes.clear();
        let mut order: Vec<usize> = (0..self.objs.len()).collect();
        // Sort objects into leaf order while splitting on the longest axis.
        fn split(s: &mut Scene, order: &mut [usize], base: u32) -> u32 {
            let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
            for &i in order.iter() {
                for k in 0..3 {
                    lo[k] = lo[k].min(s.objs[i].lo[k]);
                    hi[k] = hi[k].max(s.objs[i].hi[k]);
                }
            }
            let me = s.nodes.len() as u32;
            s.nodes.push((lo, hi, base, order.len() as u32));
            if order.len() > 4 {
                let e = sub(hi, lo);
                let k = if e[0] > e[1] && e[0] > e[2] {
                    0
                } else if e[1] > e[2] {
                    1
                } else {
                    2
                };
                order.sort_by(|a, b| {
                    (s.objs[*a].lo[k] + s.objs[*a].hi[k]).total_cmp(&(s.objs[*b].lo[k] + s.objs[*b].hi[k]))
                });
                let mid = order.len() / 2;
                let (l, r) = order.split_at_mut(mid);
                split(s, l, base);
                let right = split(s, r, base + mid as u32);
                // Inner node: count 0, and where the right child sits.
                s.nodes[me as usize].2 = right;
                s.nodes[me as usize].3 = 0;
            }
            me
        }
        if order.is_empty() {
            return;
        }
        split(self, &mut order, 0);
        let mut old: Vec<Option<Obj>> = std::mem::take(&mut self.objs).into_iter().map(Some).collect();
        self.objs = order.iter().map(|i| old[*i].take().unwrap()).collect();
    }

    fn cast(&self, o: V, d: V, max: f32, any: bool) -> Option<Hit> {
        if self.nodes.is_empty() {
            return None;
        }
        let mut best: Option<Hit> = None;
        let mut far = max;
        let mut stack = [0u32; 48];
        let mut n = 1;
        while n > 0 {
            n -= 1;
            let i = stack[n];
            let (lo, hi, a, count) = self.nodes[i as usize];
            match slab(o, d, lo, hi) {
                Some((t0, t1, ..)) if t1 > 0.0 && t0 < far => {}
                _ => continue,
            }
            if count == 0 {
                stack[n] = a;
                stack[n + 1] = i + 1;
                n += 2;
                continue;
            }
            for k in a as usize..(a + count) as usize {
                let ob = &self.objs[k];
                let (lo, ld) = (ob.xf.inv_point(o), ob.xf.unrot(d));
                // Start near the shape: thin ones vanish in rounding error from afar.
                let (pa, pb) = ob.prim.bounds();
                let skip = dot(sub(mul(add(pa, pb), 0.5), lo), ld) - 4.0;
                let skip = skip.max(0.0);
                let near = add(lo, mul(ld, skip));
                if let Some((t, ln)) = ob.prim.hit(near, ld, 1e-4 - skip) {
                    let t = t + skip;
                    let world = t * ob.xf.k;
                    if world < far {
                        far = world;
                        best = Some(Hit { t: world, n: ob.xf.rot(ln), obj: k, local: add(lo, mul(ld, t)), ln });
                        if any {
                            return best;
                        }
                    }
                }
            }
        }
        best
    }

    fn shade(&self, o: V, d: V, h: &Hit, jitter: u32) -> V {
        let ob = &self.objs[h.obj];
        let mut n = h.n;
        let p = add(add(o, mul(d, h.t)), mul(n, 2e-3));
        let (albedo, bump, glow) = texture(ob.mat, h.local, h.ln, self.seed);
        if glow {
            return albedo;
        }
        if bump > 0.0 {
            let w = mul(p, 9.0);
            n = norm(add(
                n,
                mul([noise(w) - 0.5, noise(add(w, [31.0; 3])) - 0.5, noise(add(w, [77.0; 3])) - 0.5], bump),
            ));
        }
        // People get the finer treatment: they are small, and always looked at.
        let alive = matches!(ob.prim, Prim::Soft(_));
        let mut light = [0.0; 3];
        let ndl = dot(n, SUN);
        if let Mat::Skin(_) = ob.mat {
            // Light that enters the skin comes out red around the edge of a shadow.
            let edge = (1.0 - (ndl - 0.05).abs() * 3.2).max(0.0);
            light = mul([0.5, 0.16, 0.07], edge * 0.55);
        }
        if ndl > 0.0 {
            let j = jitter as f32;
            let s = norm(add(SUN, [(j * 0.618).fract() * 0.05 - 0.025, (j * 0.414).fract() * 0.05 - 0.025, 0.0]));
            if self.cast(p, s, 20.0, true).is_none() {
                light = mul([2.05, 1.86, 1.52], ndl);
            }
        }
        // Sky light, darkened in corners.
        let mut open = 0.0;
        let rays = if alive { 9 } else { 6 };
        let mut bounce = 0.0;
        for k in 0..rays {
            let u = (k as f32 + 0.5) / rays as f32;
            let a = (jitter as f32 * 0.37 + k as f32 * 0.618) * 2.0 * PI;
            let (z, r) = ((1.0 - u).sqrt(), u.sqrt());
            let t1 = norm(cross(n, if n[2].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 0.0, 1.0] }));
            let t2 = cross(n, t1);
            let dir = add(add(mul(t1, r * a.cos()), mul(t2, r * a.sin())), mul(n, z));
            open += match self.cast(p, dir, 0.9, false) {
                Some(h) => 0.75 * (h.t / 0.9),
                None if alive && dir[2] < 0.0 => {
                    // The ground, sunlit unless it is right under the feet.
                    bounce += (p[2] / -dir[2] * 3.0).min(1.0);
                    0.0
                }
                None => 1.0,
            };
        }
        let sky = 0.58 * (open / rays as f32) * (0.8 + 0.2 * n[2]);
        // Deep folds, armpits and the shade under a chin go properly dark.
        let sky = if alive { sky * (0.35 + 0.9 * open / rays as f32) } else { sky };
        light = add(light, mul([0.86, 0.95, 1.18], sky));
        // Flat light from the side makes a body look moulded, so people get little of it.
        light = add(light, mul([1.0, 0.86, 0.66], if alive { 0.13 } else { 0.42 } * dot(n, FILL).max(0.0)));
        if alive {
            light = add(light, mul([0.62, 0.5, 0.3], 0.8 * bounce / rays as f32));
        }
        let mut c = [albedo[0] * light[0], albedo[1] * light[1], albedo[2] * light[2]];
        if let Mat::Metal(_) | Mat::Water = ob.mat {
            let r = sub(SUN, mul(n, 2.0 * dot(SUN, n)));
            c = add(c, mul([1.0, 0.95, 0.8], dot(r, d).max(0.0).powi(24) * 0.5));
        }
        let edge = 1.0 + dot(n, d);
        match ob.mat {
            Mat::Skin(_) | Mat::Hair(_) if ndl > 0.0 => {
                let r = sub(SUN, mul(n, 2.0 * dot(SUN, n)));
                c = add(c, mul([1.0, 0.9, 0.75], dot(r, d).max(0.0).powi(9) * 0.07 * (light[0]).min(1.0)));
            }
            Mat::Scales(_) if ndl > 0.0 => {
                let r = sub(SUN, mul(n, 2.0 * dot(SUN, n)));
                c = add(c, mul([1.0, 0.95, 0.8], dot(r, d).max(0.0).powi(12) * 0.16 * light[0].min(1.0)));
            }
            // Loose fibres catch the sky along the outline.
            Mat::Garb(..) => c = add(c, mul(mix(albedo, [0.8, 0.9, 1.0], 0.3), edge.powi(3) * 0.22 * sky / 0.58)),
            _ => {}
        }
        c
    }

    /// Render to a sprite. `scale` is the tile width in pixels.
    pub fn render(&mut self, scale: f32) -> Picture {
        self.build();
        let k = scale / 128.0;
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for o in &self.objs {
            for c in 0..8 {
                let p = [
                    if c & 1 == 0 { o.lo[0] } else { o.hi[0] },
                    if c & 2 == 0 { o.lo[1] } else { o.hi[1] },
                    if c & 4 == 0 { o.lo[2] } else { o.hi[2] },
                ];
                let (sx, sy) = ((p[0] - p[1]) * 64.0 * k, (p[0] + p[1]) * 32.0 * k - p[2] * Z_PX * k);
                x0 = x0.min(sx);
                x1 = x1.max(sx);
                y0 = y0.min(sy);
                y1 = y1.max(sy);
            }
        }
        let (ox, oy) = (x0.floor() as i32 - 1, y0.floor() as i32 - 1);
        let (w, h) = ((x1.ceil() as i32 + 1 - ox) as usize, (y1.ceil() as i32 + 1 - oy) as usize);
        const SS: usize = 4;
        let eye = |sx: f32, sy: f32| -> V {
            let (a, b) = (sx / (64.0 * k), sy / (32.0 * k));
            sub([(a + b) / 2.0, (b - a) / 2.0, 0.0], mul(VIEW, 40.0))
        };
        let mut px = vec![[0f32; 4]; w * h];
        px.par_chunks_mut(w).enumerate().for_each(|(y, row)| {
            for (x, out) in row.iter_mut().enumerate() {
                let (mut c, mut a) = ([0.0; 3], 0.0);
                let (mut first, mut edges) = (usize::MAX, 0);
                for s in 0..SS * SS {
                    let sx = (ox + x as i32) as f32 + ((s % SS) as f32 + 0.5) / SS as f32;
                    let sy = (oy + y as i32) as f32 + ((s / SS) as f32 + 0.5) / SS as f32;
                    let o = eye(sx, sy);
                    if let Some(hit) = self.cast(o, VIEW, 100.0, false) {
                        let col = self.shade(o, VIEW, &hit, (s + x * 7 + y * 13) as u32);
                        // Tone map each sample so bright ones do not swamp a pixel.
                        c = add(c, col.map(tone));
                        a += 1.0;
                        if first == usize::MAX {
                            first = hit.obj;
                        } else if first != hit.obj {
                            // Triangles belong to one curved sheet: no ink between them.
                            let tri = |i: usize| matches!(self.objs[i].prim, Prim::Tri(..));
                            edges += !(tri(first) && tri(hit.obj)) as i32;
                        }
                    }
                }
                if a > 0.0 {
                    // A faint darkening where objects meet keeps small shapes legible.
                    let ink = 1.0 - 0.16 * (edges as f32 / 8.0).min(1.0);
                    let v = mul(c, ink / a);
                    *out = [v[0], v[1], v[2], a / (SS * SS) as f32];
                }
            }
        });
        let mut pic = Picture { w, h, ox, oy, px };
        pic.sharpen(0.35);
        pic
    }

    /// The shadow this scene throws on flat ground, as black with alpha.
    pub fn shadow(&self, scale: f32, over: &Picture) -> Picture {
        let k = scale / 128.0;
        // Shadows fall to the right of the screen and slightly up.
        let grow = (self.objs.iter().map(|o| o.hi[2]).fold(0.0, f32::max) * 90.0 * k) as usize + 4;
        // A broad crown over a thin trunk also throws it below the foot.
        let (w, h) = (over.w + grow, over.h + (48.0 * k) as usize);
        let mut px = vec![[0f32; 4]; w * h];
        px.par_chunks_mut(w).enumerate().for_each(|(y, row)| {
            for (x, out) in row.iter_mut().enumerate() {
                let mut a = 0.0;
                for s in 0..9 {
                    let sx = (over.ox + x as i32) as f32 + ((s % 3) as f32 + 0.5) / 3.0;
                    let sy = (over.oy + y as i32) as f32 + ((s / 3) as f32 + 0.5) / 3.0;
                    let (u, v) = (sx / (64.0 * k), sy / (32.0 * k));
                    let p = [(u + v) / 2.0, (v - u) / 2.0, 0.014];
                    let j = s as f32;
                    let d = norm(add(SUN, [(j * 0.618).fract() * 0.06 - 0.03, (j * 0.414).fract() * 0.06 - 0.03, 0.0]));
                    a += self.cast(p, d, 20.0, true).is_some() as i32 as f32;
                }
                *out = [0.07, 0.06, 0.12, a / 9.0 * 0.42];
            }
        });
        Picture { w, h, ox: over.ox, oy: over.oy, px }.trimmed()
    }
}

fn tone(v: f32) -> f32 {
    // Filmic shoulder, then display gamma.
    let v = v * 0.80;
    let v = (v * (1.0 + v * 0.12)) / (1.0 + v * 0.34);
    v.max(0.0).powf(1.0 / 2.2).min(1.0)
}

/// Colours in this module are linear; this converts from familiar values.
pub const fn rgb(hex: u32) -> V {
    // A cheap square approximates display gamma well enough for paint.
    const fn ch(v: u32) -> f32 {
        let v = (v & 255) as f32 / 255.0;
        v * v * (0.85 + 0.15 * v)
    }
    [ch(hex >> 16), ch(hex >> 8), ch(hex)]
}

/// Albedo, roughness of the surface normal, and whether it shines by itself.
fn texture(m: Mat, p: V, n: V, seed: f32) -> (V, f32, bool) {
    let q = add(p, [seed * 3.7, seed * 1.9, 0.0]);
    // Coordinates along a wall: u sideways, v up; on flat faces, x and y.
    let (u, v) = if n[2].abs() > 0.7 {
        (q[0], q[1])
    } else if n[0].abs() > n[1].abs() {
        (q[1], q[2])
    } else {
        (q[0], q[2])
    };
    let grain = fbm(mul(q, 14.0));
    let broad = fbm(mul(q, 2.6));
    match m {
        Mat::Flat(c) => (mul(c, 0.92 + grain * 0.16), 0.0, false),
        Mat::Glow(c) => (c, 0.0, true),
        Mat::Skin(c) => {
            // Blood and sun in patches, and a fine grain of pores and hair.
            let flush = mix(c, [c[0] * 1.12, c[1] * 0.84, c[2] * 0.78], (broad * 2.2 - 0.6).clamp(0.0, 1.0));
            let fine = noise(mul(q, 120.0));
            (mul(flush, 0.66 + grain * 0.36 + fine * 0.26), 0.3, false)
        }
        Mat::Hair(c) => (mul(c, 0.5 + noise([q[0] * 130.0, q[1] * 130.0, q[2] * 46.0]) * 1.4), 1.2, false),
        Mat::Scales(c) => {
            let (middle, own) = cells(mul(q, 52.0));
            let band = ((broad - 0.42) * 3.0).clamp(0.0, 1.0);
            let c = mix(c, mul(c, 0.4), band * 0.8);
            let belly = (-n[2] * 1.6 - 0.2).clamp(0.0, 0.75);
            (mul(mix(c, rgb(0xCDBE8E), belly), (0.3 + 0.75 * middle.sqrt()) * (0.8 + own * 0.5)), 0.5, false)
        }
        Mat::Garb(c, trim, hem) => {
            // Thread runs down, colour fades in patches, and dust climbs from the street.
            let thread = noise([q[0] * 70.0, q[1] * 70.0, q[2] * 9.0]);
            let border = p[2] < hem && p[2] > hem - 0.016 || (hem + 0.008..hem + 0.014).contains(&p[2]);
            // Dyes of the time were muted, and sun and washing pale them unevenly.
            let dull = |c: V| mix(c, [dot(c, [0.3, 0.55, 0.15]) * 1.04; 3], 0.24);
            let worn = noise(mul(q, 11.0));
            let c = if border {
                dull(trim)
            } else {
                mul(mix(dull(c), rgb(0xD8C8A8), worn * worn * 0.16), 0.66 + broad * 0.5)
            };
            let weft = noise([q[0] * 34.0, q[1] * 34.0, q[2] * 210.0]);
            let dust = (0.3 - p[2] * 2.2).clamp(0.0, 0.3);
            (mul(mix(c, rgb(0xA88A60), dust), 0.6 + thread * 0.44 + weft * 0.3), 0.3, false)
        }
        Mat::Plaster(c) => {
            let stain = ((broad - 0.45) * 1.6).clamp(0.0, 0.5);
            let foot = if n[2].abs() < 0.5 { (0.22 - p[2]).max(0.0) * 1.6 } else { 0.0 };
            let c = mix(c, rgb(0xA8845A), (stain * 0.7 + foot).min(0.7));
            (mul(c, 0.84 + grain * 0.32), 0.35, false)
        }
        Mat::Mudbrick => {
            let (bw, bh) = (0.17, 0.07);
            let row = (v / bh).floor();
            let col = u / bw + if row as i32 % 2 == 0 { 0.0 } else { 0.5 };
            let joint = (v / bh).fract().rem_euclid(1.0) < 0.16 || col.rem_euclid(1.0) < 0.08;
            let tone = hash(col.floor() as i32, row as i32, 5);
            let c = mix(rgb(0xB98C5A), rgb(0xD0A873), tone * 0.8 + broad * 0.2);
            let c = if joint && n[2].abs() < 0.7 { mul(c, 0.68) } else { c };
            (mul(c, 0.8 + grain * 0.4), 0.45, false)
        }
        Mat::Ashlar(c, bh) => {
            let bw = bh * 2.1;
            let row = (v / bh + 0.02).floor();
            let col = u / bw + if row as i32 % 2 == 0 { 0.0 } else { 0.5 };
            let joint = (v / bh + 0.02).rem_euclid(1.0) < 0.09 || col.rem_euclid(1.0) < 0.05;
            let tone = hash(col.floor() as i32, row as i32, 8);
            let c = mul(mix(c, rgb(0xC9A878), broad * 0.35), 0.86 + tone * 0.2);
            (mul(if joint { mul(c, 0.66) } else { c }, 0.86 + grain * 0.28), 0.3, false)
        }
        Mat::Wood(c, axis) => {
            let w = q[axis] / 0.085;
            let tone = hash(w.floor() as i32, axis as i32, 2);
            let gap = w.rem_euclid(1.0) < 0.12;
            let mut s = mul(q, 5.0);
            s[axis] *= 7.0;
            let c = mul(c, 0.74 + tone * 0.36 + (noise(s) - 0.5) * 0.4);
            (if gap { mul(c, 0.5) } else { c }, 0.2, false)
        }
        Mat::Reed(c, axis) => {
            let mut s = mul(q, 38.0);
            s[axis] *= 0.08;
            (mul(c, 0.55 + noise(s) * 0.75 + (broad - 0.5) * 0.3), 0.5, false)
        }
        Mat::MudRoof => (mul(mix(rgb(0xC6A172), rgb(0xE0C59A), broad), 0.8 + grain * 0.36), 0.5, false),
        Mat::Cloth(a, b, w) => {
            let c = if (u / w).rem_euclid(1.0) < 0.5 { a } else { b };
            (mul(c, 0.86 + grain * 0.26), 0.15, false)
        }
        Mat::Dirt(c) => {
            let pebble = noise(mul(q, 34.0));
            let c = mul(c, 0.72 + broad * 0.36 + grain * 0.2);
            (if pebble > 0.86 { mul(c, 1.3) } else { c }, 0.6, false)
        }
        Mat::Leaf(c) => {
            let l = noise(mul(q, 30.0));
            (mul(mix(c, mul(c, 1.9), (l - 0.35).max(0.0)), 0.55 + l * 0.75), 1.6, false)
        }
        Mat::Bark => (mul(rgb(0x7A5A3C), 0.6 + noise([q[0] * 40.0, q[1] * 40.0, q[2] * 12.0]) * 0.8), 0.6, false),
        Mat::Rock(c) => {
            let crack = (noise(mul(q, 5.0)) - 0.5).abs() < 0.03;
            (mul(mix(c, rgb(0xE6D6B8), broad * 0.5), if crack { 0.6 } else { 0.76 + grain * 0.42 }), 1.1, false)
        }
        Mat::Water => (mix(rgb(0x1F6F86), rgb(0x4FA5AC), noise(mul(q, 9.0))), 0.25, false),
        Mat::Clay(c) => (mul(c, 0.82 + grain * 0.3), 0.1, false),
        Mat::Metal(c) => (mul(c, 0.8 + grain * 0.3), 0.15, false),
        Mat::Field(r) => {
            let row = (q[0] * 7.0).rem_euclid(1.0);
            let soil = mul(mix(rgb(0x7C5634), rgb(0x94693F), broad), 0.75 + grain * 0.4);
            (if row < 0.4 { mul(soil, 0.72) } else { mix(soil, rgb(0x8C7A3C), r * 0.4) }, 0.5, false)
        }
    }
}

/// Straight-alpha pixels in display space, with the offset of the top-left
/// corner from the sprite's origin (the top corner of its first tile).
#[derive(Clone)]
pub struct Picture {
    pub w: usize,
    pub h: usize,
    pub ox: i32,
    pub oy: i32,
    pub px: Vec<[f32; 4]>,
}
impl Picture {
    pub fn new(w: usize, h: usize, ox: i32, oy: i32, f: impl Fn(usize, usize) -> [f32; 4] + Sync) -> Picture {
        let px = (0..w * h).into_par_iter().map(|i| f(i % w, i / w)).collect();
        Picture { w, h, ox, oy, px }
    }
    pub fn sharpen(&mut self, amount: f32) {
        let src = self.px.clone();
        let at = |x: i32, y: i32| -> Option<[f32; 4]> {
            (x >= 0 && y >= 0 && x < self.w as i32 && y < self.h as i32)
                .then(|| src[y as usize * self.w + x as usize])
                .filter(|p| p[3] > 0.6)
        };
        for y in 0..self.h {
            for x in 0..self.w {
                let i = y * self.w + x;
                let (mut sum, mut n) = ([0.0; 3], 0.0);
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    if let Some(p) = at(x as i32 + dx, y as i32 + dy) {
                        sum = add(sum, [p[0], p[1], p[2]]);
                        n += 1.0;
                    }
                }
                if n > 0.0 && src[i][3] > 0.6 {
                    for c in 0..3 {
                        self.px[i][c] = (src[i][c] + (src[i][c] - sum[c] / n) * amount).clamp(0.0, 1.0);
                    }
                }
            }
        }
    }
    /// Half size, averaging by coverage. Offsets must be even for a clean grid.
    pub fn half(&self) -> Picture {
        let (ox, oy) = (self.ox.div_euclid(2), self.oy.div_euclid(2));
        let (dx, dy) = ((self.ox - ox * 2) as usize, (self.oy - oy * 2) as usize);
        let (w, h) = ((self.w + dx).div_ceil(2), (self.h + dy).div_ceil(2));
        let mut out = Picture::new(w, h, ox, oy, |x, y| {
            let (mut c, mut a) = ([0.0; 3], 0.0);
            for k in 0..4 {
                let (sx, sy) = ((x * 2 + k % 2) as i32 - dx as i32, (y * 2 + k / 2) as i32 - dy as i32);
                if sx >= 0 && sy >= 0 && sx < self.w as i32 && sy < self.h as i32 {
                    let p = self.px[sy as usize * self.w + sx as usize];
                    c = add(c, mul([p[0], p[1], p[2]], p[3]));
                    a += p[3];
                }
            }
            if a > 0.0 { [c[0] / a, c[1] / a, c[2] / a, a / 4.0] } else { [0.0; 4] }
        });
        out.sharpen(0.25);
        out
    }
    pub fn trimmed(&self) -> Picture {
        let (mut x0, mut y0, mut x1, mut y1) = (self.w, self.h, 0, 0);
        for y in 0..self.h {
            for x in 0..self.w {
                if self.px[y * self.w + x][3] > 0.004 {
                    x0 = x0.min(x);
                    y0 = y0.min(y);
                    x1 = x1.max(x + 1);
                    y1 = y1.max(y + 1);
                }
            }
        }
        if x0 >= x1 {
            return Picture { w: 1, h: 1, ox: 0, oy: 0, px: vec![[0.0; 4]] };
        }
        Picture::new(x1 - x0, y1 - y0, self.ox + x0 as i32, self.oy + y0 as i32, |x, y| {
            self.px[(y + y0) * self.w + x + x0]
        })
    }
    pub fn bytes(&self) -> Vec<u8> {
        self.px.iter().flat_map(|p| p.map(|v| (v * 255.0 + 0.5) as u8)).collect()
    }
}
