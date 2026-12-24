//! Shapes without edges: limbs that flow into a body, and cloth hanging in
//! folds. Tapered rods are melted together and found by marching along the ray.
use crate::trace::*;

/// A rod from `a` to `b` with a radius at each end, squeezed front to back.
#[derive(Clone, Copy, Debug)]
pub struct Rod {
    a: V,
    b: V,
    ra: f32,
    rb: f32,
    flat: f32,
}
impl Rod {
    fn dist(&self, p: V) -> f32 {
        let sq = |v: V| [v[0] / self.flat, v[1], v[2]];
        let (pa, ba) = (sq(sub(p, self.a)), sq(sub(self.b, self.a)));
        let t = (dot(pa, ba) / dot(ba, ba).max(1e-9)).clamp(0.0, 1.0);
        let r = self.ra + (self.rb - self.ra) * t;
        let q = sub(pa, mul(ba, t));
        dot(q, q).sqrt() - r
    }
}

#[derive(Clone, Debug)]
pub struct Soft {
    rods: Vec<Rod>,
    /// How far apart two rods begin to melt together.
    melt: f32,
    grow: f32,
    /// Everything outside these heights is cut away.
    from: f32,
    to: f32,
    /// Depth of the folds, their number round the body, and where they begin.
    folds: (f32, f32, f32),
    pub lo: V,
    pub hi: V,
}
impl Soft {
    pub fn new(melt: f32) -> Soft {
        let folds = (0.0, 0.0, 0.0);
        Soft { rods: vec![], melt, grow: 0.0, from: -9.0, to: 9.0, folds, lo: [0.0; 3], hi: [0.0; 3] }
    }
    pub fn rod(mut self, a: V, b: V, ra: f32, rb: f32) -> Soft {
        self.rods.push(Rod { a, b, ra, rb, flat: 1.0 });
        self
    }
    /// As `rod`, but thinner from front to back.
    pub fn slab(mut self, a: V, b: V, ra: f32, rb: f32, flat: f32) -> Soft {
        self.rods.push(Rod { a, b, ra, rb, flat });
        self
    }
    pub fn join(mut self, other: &Soft) -> Soft {
        self.rods.extend(&other.rods);
        self
    }
    /// A layer worn over the same body.
    pub fn over(&self, grow: f32) -> Soft {
        Soft { grow: self.grow + grow, ..self.clone() }
    }
    pub fn cut(self, from: f32, to: f32) -> Soft {
        Soft { from, to, ..self }
    }
    pub fn folded(self, depth: f32, count: f32, below: f32) -> Soft {
        Soft { folds: (depth, count, below), ..self }
    }
    /// Work out the box that holds it. Done once, when it enters a scene.
    pub fn sized(mut self) -> Soft {
        (self.lo, self.hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        let more = self.grow + self.folds.0 + self.melt * 0.25;
        for r in &self.rods {
            for (p, w) in [(r.a, r.ra), (r.b, r.rb)] {
                for i in 0..3 {
                    let w = if i == 0 { (w + more) * r.flat.max(0.8) } else { w + more };
                    self.lo[i] = self.lo[i].min(p[i] - w);
                    self.hi[i] = self.hi[i].max(p[i] + w);
                }
            }
        }
        self.lo[2] = self.lo[2].max(self.from - 0.012);
        self.hi[2] = self.hi[2].min(self.to);
        self
    }
    /// Distance to the surface; less than nothing inside.
    pub fn dist(&self, p: V) -> f32 {
        let mut d = f32::MAX;
        for r in &self.rods {
            let e = r.dist(p);
            let h = (self.melt - (d - e).abs()).max(0.0) / self.melt;
            d = d.min(e) - h * h * self.melt * 0.25;
        }
        d -= self.grow;
        let (depth, count, below) = self.folds;
        let mut hem = 0.0;
        if depth > 0.0 && d < depth * 3.0 {
            // Deep pleats below the belt, small slanting creases above it.
            let round = p[1].atan2(p[0]);
            let stray = noise([p[0] * 9.0, p[1] * 9.0, p[2] * 5.0 + 7.0]);
            let hang = ((below - p[2]) / 0.12).clamp(0.0, 1.0);
            // Cloth bends round but creases sharp: broad ridges with narrow valleys between.
            let ridge = |a: f32| 1.0 - 2.0 * (a * 0.5).sin().abs().sqrt();
            let pleat = 0.7 * ridge(round * count + stray * 5.0) + 0.3 * ridge(round * count * 2.3 + stray * 11.0);
            // Above the belt cloth is pulled this way and that: no two creases alike.
            let slant = p[2] + p[1] * 0.7 * p[0].signum();
            let valley = |v: V| 1.0 - 2.0 * (2.0 * noise(v) - 1.0).abs().sqrt();
            let crease = 0.7 * -valley([p[0] * 13.0 + 3.0, p[1] * 15.0, slant * 44.0])
                + 0.3 * -valley([p[0] * 40.0, p[1] * 40.0 + 9.0, slant * 90.0]);
            d += depth * (0.62 * pleat * hang + 0.42 * crease * (1.0 - hang) + 0.25);
            hem = 0.006 * pleat;
        }
        d.max(self.from + hem - p[2]).max(p[2] - self.to)
    }
    /// First meeting with a ray between two distances, and the normal there.
    pub fn march(&self, o: V, d: V, near: f32, far: f32) -> Option<(f32, V)> {
        let at = |t: f32| add(o, mul(d, t));
        let mut t = near;
        for _ in 0..90 {
            if t > far {
                return None;
            }
            let e = self.dist(at(t));
            if e < 3e-4 {
                let p = at(t);
                const H: f32 = 1.2e-3;
                let g = |i: usize| {
                    let (mut a, mut b) = (p, p);
                    a[i] += H;
                    b[i] -= H;
                    self.dist(a) - self.dist(b)
                };
                let n = norm([g(0), g(1), g(2)]);
                // Leaving the surface that the ray set out from is no hit.
                if dot(n, d) < 0.0 {
                    return Some((t, n));
                }
                t += 2e-3;
                continue;
            }
            t += e.max(4e-4) * 0.6;
        }
        None
    }
}
