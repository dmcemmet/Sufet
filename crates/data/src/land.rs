//! New land for a free city or a mission. A map is made the way land is: first
//! the outline of the shore, then hills, streams that run from the hills to the
//! sea, damp and fertile ground along the streams, woods on the slopes, and last
//! the road that follows the easiest ground.
//!
//! How much of each there is does not depend on luck: the best tiles for it are
//! taken until there is enough. Only where it lies differs from map to map.
// words: none
use crate::mapgen::{Land, Plan, add_crag, add_ores, fbm, hash, noise, reached};
use crate::places::{Place, Spots, close};
use crate::survey::Ground;
use std::collections::{BinaryHeap, VecDeque};
use std::f32::consts::{PI, TAU};

type Grid = Vec<Vec<char>>;
const FAR: i32 = 9999;

/// Numbers for one map, by name, so that a new one does not shift the others.
#[derive(Clone, Copy)]
struct Luck(u32);
impl Luck {
    /// Between two values.
    fn of(self, what: i32, a: f32, b: f32) -> f32 {
        a + (b - a) * hash(what, 77, self.0)
    }
    fn chance(self, what: i32, p: f32) -> bool {
        self.of(what, 0.0, 1.0) < p
    }
}

fn around(n: usize, x: usize, y: usize) -> impl Iterator<Item = (usize, usize)> {
    [(1, 0), (0, 1), (-1, 0), (0, -1)].into_iter().filter_map(move |(a, b): (i32, i32)| {
        let (x, y) = (x as i32 + a, y as i32 + b);
        ((0..n as i32).contains(&x) && (0..n as i32).contains(&y)).then_some((x as usize, y as usize))
    })
}

/// Steps from the nearest tile that `f` picks.
fn steps(n: usize, f: impl Fn(usize, usize) -> bool) -> Vec<Vec<i32>> {
    let mut d = vec![vec![FAR; n]; n];
    let mut next = VecDeque::new();
    for y in 0..n {
        for x in 0..n {
            if f(x, y) {
                d[y][x] = 0;
                next.push_back((x, y));
            }
        }
    }
    while let Some((x, y)) = next.pop_front() {
        for (a, b) in around(n, x, y) {
            if d[b][a] == FAR {
                d[b][a] = d[y][x] + 1;
                next.push_back((a, b));
            }
        }
    }
    d
}

/// The groups of tiles that touch, largest first.
fn groups(n: usize, f: impl Fn(usize, usize) -> bool) -> Vec<Vec<(usize, usize)>> {
    let mut seen = vec![vec![false; n]; n];
    let mut out = vec![];
    for i in 0..n * n {
        let mut group = vec![(i % n, i / n)];
        let mut k = 0;
        if seen[i / n][i % n] || !f(i % n, i / n) {
            continue;
        }
        seen[i / n][i % n] = true;
        while k < group.len() {
            for (a, b) in around(n, group[k].0, group[k].1) {
                if !seen[b][a] && f(a, b) {
                    seen[b][a] = true;
                    group.push((a, b));
                }
            }
            k += 1;
        }
        out.push(group);
    }
    out.sort_by_key(|g| std::cmp::Reverse(g.len()));
    out
}

/// What the country is like, whatever its outline: the share of the land, from
/// and to, that is rock, damp, fertile and wooded.
pub(crate) struct Nature {
    pub rock: (f32, f32),
    pub damp: (f32, f32),
    pub fields: (f32, f32),
    pub woods: (f32, f32),
    pub lakes: usize,
    /// Tiles of sand along the shore.
    pub beach: f32,
}
const NATURES: [Nature; 6] = [
    // Rolling country with something of everything.
    Nature { rock: (0.07, 0.12), damp: (0.12, 0.17), fields: (0.15, 0.22), woods: (0.11, 0.17), lakes: 0, beach: 1.6 },
    // Highland.
    Nature { rock: (0.20, 0.29), damp: (0.10, 0.14), fields: (0.10, 0.15), woods: (0.14, 0.22), lakes: 0, beach: 0.9 },
    // Forest.
    Nature { rock: (0.05, 0.10), damp: (0.13, 0.18), fields: (0.12, 0.17), woods: (0.34, 0.46), lakes: 0, beach: 1.4 },
    // A broad green plain.
    Nature { rock: (0.025, 0.05), damp: (0.12, 0.18), fields: (0.28, 0.38), woods: (0.04, 0.08), lakes: 0, beach: 1.8 },
    // Dry country with wide sands.
    Nature { rock: (0.08, 0.16), damp: (0.07, 0.10), fields: (0.08, 0.13), woods: (0.02, 0.05), lakes: 0, beach: 4.4 },
    // Lakes and marsh.
    Nature { rock: (0.04, 0.09), damp: (0.22, 0.30), fields: (0.14, 0.20), woods: (0.10, 0.18), lakes: 3, beach: 1.3 },
];

/// How far inside the land a point lies, in tiles, before the shore is roughened.
fn outline(land: Land, n: usize, luck: Luck) -> impl Fn(f32, f32) -> f32 {
    let c = n as f32;
    let l = move |k, a, b| luck.of(k, a, b);
    // Bends of the open shore: two or three capes and bays, each map its own.
    let shore = move |x: f32| {
        let (a, b) = (l(1, 0.05, 0.13), l(2, 0.02, 0.07));
        let bend = a * (x * l(3, 1.4, 3.2) * PI + l(4, 0.0, TAU)).sin() + b * (x * 17.0 + l(5, 0.0, TAU)).sin();
        bend + (x - 0.5) * l(6, -0.22, 0.22)
    };
    let isle = move |x: f32, y: f32, k: i32, at: (f32, f32), r: f32| {
        let (dx, dy, turn) = (x - at.0, y - at.1, l(k, 0.0, PI));
        let (u, v) = (dx * turn.cos() + dy * turn.sin(), dy * turn.cos() - dx * turn.sin());
        let stretch = l(k + 1, 1.0, 1.45);
        let a = v.atan2(u);
        let lobes = 0.16 * (a * 2.0 + l(k + 2, 0.0, TAU)).sin() + 0.11 * (a * 3.0 + l(k + 3, 0.0, TAU)).sin();
        r * (1.0 + lobes) - (u / stretch).hypot(v * stretch.sqrt())
    };
    move |x: f32, y: f32| {
        let (x, y) = (x / c, y / c);
        let level = match land {
            Land::Coast | Land::Valley => 0.70,
            Land::Bay => 0.80,
            Land::Peninsula => 0.30,
            _ => 0.0,
        };
        let plain = level + shore(x) - y;
        let far_isles = || {
            (0..3)
                .filter(|i| luck.chance(40 + i, 0.4))
                .map(|i| isle(x, y, 50 + i * 5, (l(60 + i, 0.1, 0.9), l(70 + i, 0.86, 0.94)), l(80 + i, 0.03, 0.07)))
                .fold(-9.0, f32::max)
        };
        // Every kind of land takes one of a few forms.
        let form = (l(9, 0.0, 4.0) as i32).min(3);
        let to = |a: (f32, f32), b: (f32, f32)| {
            let (px, py, bx, by) = (x - a.0, y - a.1, b.0 - a.0, b.1 - a.1);
            let h = ((px * bx + py * by) / (bx * bx + by * by)).clamp(0.0, 1.0);
            (px - bx * h).hypot(py - by * h)
        };
        let d = match (land, form) {
            // A corner of the mainland: the sea takes two sides.
            (Land::Coast, 1) => {
                let side = l(30, 0.60, 0.72) + 0.08 * (y * l(31, 5.0, 9.0) + l(32, 0.0, TAU)).sin() - x;
                (0.72 + shore(x) - y).min(side).max(far_isles())
            }
            // A lagoon behind a bar of sand.
            (Land::Coast, 2) => {
                let (mid, half) = (l(30, 0.35, 0.65), l(31, 0.2, 0.32));
                let water = 1.0 - ((x - mid) / half).powi(2) - ((y - 0.62 - shore(x)) / l(32, 0.09, 0.13)).powi(2);
                let mouth = (x - mid - half * l(33, -0.6, 0.6)).abs() - 0.035;
                (0.80 + shore(x) - y)
                    .min(-water * 0.1)
                    .min(if y > 0.6 + shore(x) { mouth } else { 9.0 })
                    .max(far_isles())
            }
            // One great cape.
            (Land::Coast, 3) => {
                let (at, half) = (l(30, 0.25, 0.75), l(31, 0.12, 0.2));
                let cape = l(32, 0.26, 0.4) * (-((x - at) / half).powi(2)).exp();
                (0.52 + shore(x) * 0.7 + cape - y).max(far_isles())
            }
            (Land::Coast, _) => plain.max(far_isles()),
            // A round harbour with a narrow mouth.
            (Land::Bay, 1) => {
                let (at, r) = ((l(22, 0.36, 0.64), l(23, 0.46, 0.56)), l(28, 0.17, 0.23));
                let pool = r - (x - at.0).hypot((y - at.1) * 1.15);
                let mouth = l(29, 0.045, 0.08) - to(at, (at.0 + l(33, -0.15, 0.15), 1.1));
                (0.82 + shore(x) * 0.6 - y).min(-pool.max(mouth))
            }
            // A wide bight between two horns.
            (Land::Bay, 2) => {
                let (at, half) = (l(22, 0.4, 0.6), l(28, 0.28, 0.36));
                let bight = l(23, 0.36, 0.48) * (1.0 - ((x - at) / half).powi(2)).max(0.0).sqrt();
                (0.86 + shore(x) * 0.4 - bight - y).max(far_isles())
            }
            (Land::Bay, _) => {
                // A gulf that leans, and in one form a second beside it.
                let gulf = |k: i32, at: f32, deep: f32| {
                    let mid = at + (y - 0.8) * l(k, -0.9, 0.9);
                    let wide = l(k + 1, 0.09, 0.19) * (0.75 + 0.5 * ((y - 0.8 + deep) / deep).clamp(0.0, 1.0));
                    (wide - (x - mid).abs()).min(y - (0.8 - deep)).max(-9.0)
                };
                let first = gulf(20, if form == 3 { l(22, 0.26, 0.36) } else { l(22, 0.34, 0.66) }, l(23, 0.34, 0.52));
                let second = if form == 3 { gulf(26, l(25, 0.7, 0.82), l(28, 0.2, 0.4)) } else { -9.0 };
                plain.min(-first.max(second)).max(far_isles())
            }
            // An island tied to the shore by a neck of sand, like Tyre after Alexander.
            (Land::Peninsula, 1) => {
                let (at, root) = ((l(20, 0.35, 0.65), l(21, 0.60, 0.66)), l(22, 0.3, 0.7));
                let neck = l(23, 0.045, 0.065) - to((root, 0.2), at);
                plain.max(neck).max(isle(x, y, 30, at, l(25, 0.23, 0.28)))
            }
            // A hook that shelters the water behind it.
            (Land::Peninsula, 2) => {
                let side = if luck.chance(20, 0.5) { 1.0 } else { -1.0 };
                let (a, b) = ((0.5 - side * 0.26, 0.2), (0.5 - side * l(21, 0.14, 0.24), l(22, 0.66, 0.76)));
                let tip = (0.5 + side * l(23, 0.18, 0.3), b.1 + l(24, -0.12, 0.08));
                plain.max(l(25, 0.12, 0.16) - to(a, b)).max(l(26, 0.10, 0.14) - to(b, tip))
            }
            (Land::Peninsula, _) => {
                // A neck that bends, and a broad head at the end of it, or a point.
                let (end, root) = (l(20, 0.72, 0.88), l(21, 0.32, 0.68));
                let mid = root + l(22, -0.16, 0.16) * ((y - 0.25) * l(23, 2.0, 5.0)).sin();
                let head = mid.clamp(0.3, 0.7);
                let taper = if form == 3 { 0.34 - 0.36 * (y - 0.2) } else { l(24, 0.13, 0.2) };
                let neck = (taper - (x - mid).abs()).min(end - y);
                let head = if form == 3 { -9.0 } else { isle(x, y, 30, (head, end - 0.2), l(25, 0.2, 0.27)) };
                plain.max(neck).max(head).max(far_isles())
            }
            (Land::Valley, _) => {
                // A river in bends that widens to the sea; with two or three mouths; or a firth.
                let bed = |y: f32| {
                    l(20, 0.34, 0.66)
                        + l(21, 0.04, 0.13) * (y * l(22, 5.0, 11.0) + l(23, 0.0, TAU)).sin()
                        + (y - 0.5) * l(24, -0.6, 0.6)
                };
                let wide = (1.7 + 1.6 * y) / c.max(72.0) * (c / 96.0).max(1.0).sqrt();
                let firth = if form == 3 { ((y - 0.3).max(0.0) * 0.3).powf(1.1) } else { 0.0 };
                let mut river = (x - bed(y)).abs() * 0.8 - wide - firth;
                let fork = l(25, 0.38, 0.52);
                for (i, side) in [1.0, -1.0].into_iter().enumerate().take(if form == 3 { 0 } else { form as usize }) {
                    if y > fork {
                        let arm = bed(y) + side * (y - fork) * l(28 + i as i32, 0.5, 1.0);
                        river = river.min((x - arm).abs() * 0.7 - wide * 0.8);
                    }
                }
                (plain + if form == 2 { 0.08 } else { 0.0 }).min(river)
            }
            // A crescent round a wide harbour.
            (Land::Island, 1) => {
                let a = l(25, 0.0, TAU);
                let ring = isle(x, y, 20, (0.5, 0.5), l(24, 0.36, 0.40));
                let pool = l(26, 0.15, 0.19) - (x - 0.5 - 0.17 * a.cos()).hypot(y - 0.5 - 0.17 * a.sin());
                let mouth = 0.06 - to((0.5, 0.5), (0.5 + a.cos(), 0.5 + a.sin()));
                ring.min(-pool.max(mouth))
            }
            // Long and narrow.
            (Land::Island, 2) => {
                let a = l(25, 0.0, PI);
                let (u, v) = (0.3 * a.cos(), 0.3 * a.sin());
                let bend = (0.5 + l(26, -0.1, 0.1), 0.5 + l(27, -0.1, 0.1));
                let spine = to((0.5 - u, 0.5 - v), bend).min(to(bend, (0.5 + u, 0.5 + v)));
                (l(28, 0.15, 0.2) - spine).max(far_isles())
            }
            // Two halves with a waist between them.
            (Land::Island, 3) => {
                let a = l(25, 0.0, TAU);
                let at = |s: f32| (0.5 + s * a.cos(), 0.5 + s * a.sin());
                isle(x, y, 20, at(0.17), l(26, 0.23, 0.27))
                    .max(isle(x, y, 30, at(-0.21), l(27, 0.16, 0.22)))
                    .max(0.07 - to(at(0.2), at(-0.2)))
            }
            (Land::Island, _) => {
                let main = isle(x, y, 20, (0.5, 0.5), l(24, 0.33, 0.38));
                // A bite out of it makes a harbour.
                let (a, deep) = (l(25, 0.0, TAU), l(26, 0.05, 0.13));
                let bite = deep - (x - 0.5 - 0.33 * a.cos()).hypot(y - 0.5 - 0.33 * a.sin());
                main.min(-bite * 1.4).max(far_isles())
            }
            // A chain from corner to corner.
            (Land::Archipelago, 1) => {
                let (tilt, count) = (l(28, -0.25, 0.25), 4 + l(27, 0.0, 3.0) as i32);
                let main = isle(x, y, 20, (l(24, 0.4, 0.6), 0.5), l(26, 0.25, 0.29));
                (0..count)
                    .map(|i| {
                        let t = (i as f32 + 0.5) / count as f32;
                        let at = (t, 0.5 + (t - 0.5) * (0.9 + tilt) + l(100 + i, -0.14, 0.14));
                        isle(x, y, 120 + i * 5, at, l(170 + i, 0.07, 0.14))
                    })
                    .fold(main, f32::max)
            }
            // Two sisters across a strait.
            (Land::Archipelago, 2) => {
                let a = l(25, -0.6, 0.6);
                let at = |s: f32| (0.5 + s * a.cos(), 0.5 + s * a.sin());
                let main = isle(x, y, 20, at(-0.2), l(26, 0.25, 0.29)).max(isle(x, y, 30, at(0.31), l(27, 0.15, 0.2)));
                main.max(far_isles())
            }
            (Land::Archipelago, _) => {
                // One large island in a ring of small ones, or among a scatter of them.
                let main = isle(x, y, 20, (l(24, 0.40, 0.60), l(25, 0.40, 0.60)), l(26, 0.25, 0.30));
                let count = if form == 3 { 14 } else { 5 + (l(27, 0.0, 4.0) as i32) };
                let turn = l(28, 0.0, TAU);
                (0..count)
                    .map(|i| {
                        let a = turn + i as f32 / count as f32 * TAU + l(100 + i, -0.3, 0.3);
                        let far = l(130 + i, if form == 3 { 0.3 } else { 0.40 }, 0.52);
                        let r = if form == 3 { l(150 + i, 0.025, 0.07) } else { l(170 + i, 0.05, 0.13) };
                        isle(x, y, 300 + i * 5, (0.5 + far * a.cos(), 0.5 + far * a.sin()), r)
                    })
                    .fold(main, f32::max)
            }
        };
        // Small maps have no room to spare.
        d * c + (80.0 - c).max(0.0) * 0.1
    }
}

/// Mark the `count` tiles that score highest, among those that `score` allows.
fn best(n: usize, count: usize, score: impl Fn(usize, usize) -> Option<f32>) -> Vec<(usize, usize)> {
    let mut all: Vec<(f32, usize, usize)> =
        (0..n * n).filter_map(|i| score(i % n, i / n).map(|s| (s, i % n, i / n))).collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    all.into_iter().take(count).map(|(_, x, y)| (x, y)).collect()
}

/// The easiest way between two tiles. Turning costs, so roads run straight where they can.
fn way(
    n: usize,
    from: (usize, usize),
    to: (usize, usize),
    cost: impl Fn(usize, usize) -> Option<i32>,
) -> Vec<(usize, usize)> {
    let at = |x: usize, y: usize, d: usize| (y * n + x) * 4 + d;
    let mut known = vec![i32::MAX; n * n * 4];
    let mut back = vec![usize::MAX; n * n * 4];
    let mut heap = BinaryHeap::new();
    for d in 0..4 {
        known[at(from.0, from.1, d)] = 0;
        heap.push((0, at(from.0, from.1, d)));
    }
    let mut end = None;
    while let Some((k, i)) = heap.pop() {
        if -k > known[i] {
            continue;
        }
        let (x, y, d) = (i / 4 % n, i / 4 / n, i % 4);
        if (x, y) == to {
            end = Some(i);
            break;
        }
        for (e, (dx, dy)) in [(1i32, 0i32), (0, 1), (-1, 0), (0, -1)].into_iter().enumerate() {
            let (a, b) = (x as i32 + dx, y as i32 + dy);
            if !(0..n as i32).contains(&a) || !(0..n as i32).contains(&b) {
                continue;
            }
            let (a, b) = (a as usize, b as usize);
            let Some(step) = cost(a, b) else { continue };
            let (j, sum) = (at(a, b, e), -k + step + if d == e { 0 } else { 24 });
            if sum < known[j] {
                (known[j], back[j]) = (sum, i);
                heap.push((-sum, j));
            }
        }
    }
    let mut out = vec![];
    while let Some(i) = end {
        out.push((i / 4 % n, i / 4 / n));
        end = (back[i] != usize::MAX).then(|| back[i]);
    }
    out.reverse();
    out.dedup();
    out
}

/// Draw the land of a plan as text for `TileMap::parse`. Land on which a town
/// could not live is thrown away and drawn again.
pub fn draw(plan: Plan) -> String {
    let tries = (0..12).map(|k| attempt(plan, k)).map(|g| (town_sites(&g), g));
    let mut most = (0, vec![]);
    for t in tries {
        if most.1.is_empty() || t.0 > most.0 {
            most = t;
        }
        if most.0 >= 80 {
            break;
        }
    }
    let mut out = format!("# {:?} {} {}\n", plan.land, plan.size, plan.seed); // words: skip
    for row in most.1 {
        out.extend(row);
        out.push('\n');
    }
    out
}

/// In how many places a town would find all it needs.
fn town_sites(g: &Grid) -> usize {
    let n = g.len();
    let open: Vec<bool> = reached(g).concat();
    let is = |set: &'static str| (0..n * n).map(move |i| set.contains(g[i / n][i % n]));
    let sea: Vec<bool> = {
        let from = (0..n * n).find(|i| g[i / n][i % n] == 'S');
        let water = groups(n, |x, y| matches!(g[y][x], '~' | '-' | '*' | 'S'));
        let mut v = vec![false; n * n];
        let own = water.into_iter().find(|w| from.is_some_and(|s| w.contains(&(s % n, s / n))));
        own.unwrap_or_default().into_iter().for_each(|(x, y)| v[y * n + x] = true);
        v
    };
    let trees = is("T").zip(&open).filter(|(t, o)| *t && **o).count();
    if trees < 12 || !is("*").any(|s| s) {
        return 0;
    }
    let with = |v: Vec<bool>| v.into_iter().zip(&open).map(|(t, o)| t && *o).collect();
    let quay = |i: usize| around(n, i % n, i / n).any(|(x, y)| sea[y * n + x]);
    let ground = Ground {
        damp: with(is(":").collect()),
        fields: with(is(";").collect()),
        docks: with((0..n * n).map(quay).collect()),
        open: open.clone(),
    };
    ground.hearts(n).len()
}

fn attempt(plan: Plan, again: u32) -> Grid {
    let n = plan.size;
    let seed =
        (plan.seed.wrapping_mul(7919)).wrapping_add(plan.land as u32 * 131 + n as u32 * 977 + again * 50_021 + 17);
    let luck = Luck(seed);
    let nature = &NATURES[(luck.of(8, 0.0, 6.0) as usize).min(5)];
    let g = shape(n, seed, nature, (plan.land, matches!(plan.land, Land::Island | Land::Archipelago)), None);
    // The sea may lie on any side of the screen.
    let (swap, flip, turn) = (luck.chance(230, 0.5), luck.chance(231, 0.5), luck.chance(232, 0.5));
    let at = |x: usize, y: usize| {
        let (a, b) = if swap { (y, x) } else { (x, y) };
        g[if turn { n - 1 - b } else { b }][if flip { n - 1 - a } else { a }]
    };
    (0..n).map(|y| (0..n).map(|x| at(x, y)).collect()).collect()
}

/// Draw a place of the campaign.
pub fn chart(place: &Place) -> String {
    let n = place.size;
    let mut g = shape(n, place.seed, &place.nature(), (Land::Coast, place.island), Some(place));
    for _ in 0..place.turn {
        g = (0..n).map(|y| (0..n).map(|x| g[x][n - 1 - y]).collect()).collect();
    }
    let mut out = format!(
        "# {}: ~ deep - shallow * shoal S sea entry . sand , grass : damp ; fertile ^ rock c copper i iron s silver k clay T tree = road E land entry\n", // words: skip
        place.id
    );
    for row in g {
        out.extend(row);
        out.push('\n');
    }
    out
}

/// The land inside an outline, with all that lies on it.
fn shape(n: usize, seed: u32, nature: &Nature, (land, island): (Land, bool), place: Option<&Place>) -> Grid {
    let luck = Luck(seed);
    let wild =
        |x: usize, y: usize, wave: f32, k: u32| fbm(x as f32 / wave, y as f32 / wave, seed.wrapping_add(k)) - 0.5;

    // The shore: the outline, bent by slow noise and broken by quick noise.
    let free = outline(land, n, luck);
    let inside = |x: f32, y: f32| place.map_or_else(|| free(x, y), |p| p.inside(x, y));
    // The shore of a real place is known, and is roughened only a little.
    let (bend, rough) = if place.is_some() { (1.5, 2.0) } else { (9.0 + n as f32 / 16.0, 5.0) };
    let mut dry: Vec<Vec<bool>> = (0..n)
        .map(|y| {
            (0..n)
                .map(|x| {
                    let (dx, dy) = (wild(x, y, 23.0, 1) * bend * 1.6, wild(x, y, 23.0, 2) * bend * 1.6);
                    inside(x as f32 + dx, y as f32 + dy) + wild(x, y, 7.0, 3) * rough > 0.0
                })
                .collect()
        })
        .collect();
    // Straighten single-tile spikes, so that quays find a shore to stand on.
    for _ in 0..4 {
        let old = dry.clone();
        for y in 1..n - 1 {
            for x in 1..n - 1 {
                let k = around(n, x, y).filter(|(a, b)| old[*b][*a]).count();
                if k >= 3 || k <= 1 {
                    dry[y][x] = k >= 3;
                }
            }
        }
    }
    // Puddles and single rocks in the sea are only noise. A pond may stay a lake.
    for g in groups(n, |x, y| dry[y][x]).into_iter().filter(|g| g.len() < 12) {
        g.into_iter().for_each(|(x, y)| dry[y][x] = false);
    }
    let sea = groups(n, |x, y| !dry[y][x]).into_iter().next().unwrap_or_default();
    for g in groups(n, |x, y| !dry[y][x]).into_iter().skip(1).filter(|g| g.len() < 40) {
        g.into_iter().for_each(|(x, y)| dry[y][x] = true);
    }
    let shore = steps(n, |x, y| !dry[y][x]);
    for i in 0..nature.lakes as i32 {
        let spot = best(n, 1, |x, y| (shore[y][x] > 9 && shore[y][x] < FAR).then(|| wild(x, y, 9.0, 90 + i as u32)));
        let r = luck.of(250 + i, 2.6, 5.5);
        for &(a, b) in &spot {
            for y in b.saturating_sub(8)..(b + 8).min(n) {
                for x in a.saturating_sub(8)..(a + 8).min(n) {
                    let far = (x as f32 - a as f32).hypot((y as f32 - b as f32) * luck.of(260 + i, 0.8, 1.4));
                    // Never so near the sea that it cuts the land in two.
                    if far < r + wild(x, y, 4.0, 95) * 4.0 && shore[y][x] > 4 {
                        dry[y][x] = false;
                    }
                }
            }
        }
    }
    let from_land = steps(n, |x, y| dry[y][x]);
    let from_water = steps(n, |x, y| !dry[y][x]);
    let mut open_sea = vec![vec![false; n]; n];
    sea.iter().for_each(|(x, y)| open_sea[*y][*x] = true);
    let mut g: Grid = vec![vec![','; n]; n];
    for y in 0..n {
        for x in 0..n {
            let shelf = 3.4 + wild(x, y, 11.0, 4) * 5.0;
            let beach = nature.beach + wild(x, y, 9.0, 5) * (2.0 + nature.beach);
            g[y][x] = match (from_land[y][x], from_water[y][x]) {
                (0, d) if d as f32 <= beach => '.',
                (0, _) => ',',
                (d, _) if d as f32 <= shelf.max(1.0) => '-',
                _ => '~',
            };
        }
    }
    let land: usize = dry.iter().flatten().filter(|d| **d).count();
    let share = |k: i32, a: f32, b: f32| (land as f32 * luck.of(k, a, b)) as usize;

    // Hills in ranges, higher inland, with gaps between them.
    let deep = from_water.iter().flatten().filter(|d| **d < FAR).max().copied().unwrap_or(1).max(1) as f32;
    let wave = luck.of(200, 15.0, 26.0);
    let height = |x: usize, y: usize| {
        if let Some(p) = place {
            return close(&p.hills, x, y) + wild(x, y, 6.0, 11) * 0.9;
        }
        let ridge = 1.0 - (wild(x, y, wave, 10) * 5.0).abs();
        let inland = (from_water[y][x] as f32 / deep).min(1.0);
        let rough = wild(x, y, 6.0, 11) * 1.3;
        let (u, v) = (x as f32 / n as f32, y as f32 / n as f32);
        rough
            + match luck.of(202, 0.0, 4.0) as i32 {
                // One mountain.
                0 => 1.6 - 4.0 * (u - luck.of(203, 0.25, 0.75)).hypot(v - luck.of(204, 0.15, 0.6)),
                // A long wall across the country.
                1 => {
                    let a = luck.of(203, 0.0, 3.1);
                    1.0 - 7.0 * ((u - 0.5) * a.cos() + (v - luck.of(204, 0.25, 0.55)) * a.sin()).abs()
                }
                // Knolls everywhere.
                2 => wild(x, y, 9.0, 13) * 4.0,
                _ => ridge * 0.6 + wild(x, y, 40.0, 12) * 2.0 + inland * 0.9,
            }
    };
    for (x, y) in best(n, share(201, nature.rock.0, nature.rock.1), |x, y| (from_water[y][x] > 4).then(|| height(x, y)))
    {
        g[y][x] = '^';
    }
    for lone in groups(n, |x, y| g[y][x] == '^').into_iter().filter(|r| r.len() < 5) {
        lone.into_iter().for_each(|(x, y)| g[y][x] = ',');
    }

    // Streams from the hills to the sea. Their beds are damp ground with a
    // spring line; they are too small to be water on this scale.
    let main = groups(n, |x, y| dry[y][x] && g[y][x] != '^').into_iter().next().unwrap_or_default();
    let mut bed = vec![vec![false; n]; n];
    let mut springs: Vec<(usize, usize)> = vec![];
    let wanted = place.map_or(2 + n / 40 + luck.chance(210, 0.5) as usize, |p| p.springs.len());
    for i in 0..wanted {
        let score = |x: usize, y: usize| {
            let apart = springs.iter().map(|s| s.0.abs_diff(x) + s.1.abs_diff(y)).min().unwrap_or(n).min(n / 2);
            from_water[y][x] as f32 * 0.7 + apart as f32 + wild(x, y, 5.0, 20 + springs.len() as u32) * 24.0
        };
        let top = main.iter().filter(|(x, y)| from_water[*y][*x] > 6);
        let spring = match place {
            Some(p) => Some((p.springs[i].0 as usize, p.springs[i].1 as usize)),
            None => top.max_by(|a, b| score(a.0, a.1).total_cmp(&score(b.0, b.1))).copied(),
        };
        let Some(spring) = spring else { break };
        springs.push(spring);
        let (mut x, mut y) = spring;
        for _ in 0..3 * n {
            bed[y][x] = true;
            if from_water[y][x] <= 2 {
                break;
            }
            // Downhill, in bends.
            let fall = |(a, b): &(usize, usize)| {
                from_water[*b][*a] as f32
                    + wild(*a, *b, 6.0, 30) * 9.0
                    + wild(*a, *b, 24.0, 31) * 60.0
                    + if bed[*b][*a] { 30.0 } else { 0.0 }
            };
            let Some(next) = around(n, x, y).min_by(|a, b| fall(a).total_cmp(&fall(b))) else { break };
            (x, y) = next;
        }
    }
    let from_bed = steps(n, |x, y| bed[y][x]);
    let soft = |x: usize, y: usize| g[y][x] == ',' && from_water[y][x] > 2;
    let known = |of: fn(&Place) -> &Spots, x: usize, y: usize| place.map_or(0.0, |p| close(of(p), x, y).max(-0.5));
    // Islands have thin soil.
    let poor = if island { 0.75 } else { 1.0 };
    let damp = best(n, share(211, nature.damp.0, nature.damp.1), |x, y| {
        soft(x, y).then(|| -(from_bed[y][x].min(30) as f32) + wild(x, y, 8.0, 40) * 14.0)
    });
    let mut wet = vec![vec![false; n]; n];
    damp.iter().for_each(|(x, y)| wet[*y][*x] = true);
    let from_wet = steps(n, |x, y| wet[y][x]);
    // The plain beside a stream is the best soil; further off there are fields by chance.
    let fields = best(n, share(212, nature.fields.0 * poor, nature.fields.1 * poor), |x, y| {
        let near = from_wet[y][x].min(12) as f32;
        (soft(x, y) && !wet[y][x]).then(|| wild(x, y, 12.0, 41) * 22.0 - near * 0.8 + known(|p| &p.fields, x, y) * 14.0)
    });
    for (x, y) in damp {
        g[y][x] = ':';
    }
    for (x, y) in fields {
        g[y][x] = ';';
    }
    clear_specks(&mut g);
    // Woods on the slopes and in groves; a few trees stand alone.
    let from_rock = steps(n, |x, y| g[y][x] == '^');
    let woods = best(n, share(220, nature.woods.0, nature.woods.1), |x, y| {
        let slope = 1.0 - from_rock[y][x].min(9) as f32 / 9.0;
        let ground = matches!(g[y][x], ',' | ':') && from_water[y][x] > 2;
        ground.then(|| {
            wild(x, y, 8.0, 50) * 2.2 + slope * 0.7 - (g[y][x] == ':') as i32 as f32 * 0.35
                + known(|p| &p.woods, x, y) * 1.4
        })
    });
    for (x, y) in woods {
        if hash(x as i32, y as i32, seed + 51) < 0.8 {
            g[y][x] = 'T';
        }
    }
    for y in 0..n {
        for x in 0..n {
            if g[y][x] == ',' && from_water[y][x] > 2 && hash(x as i32, y as i32, seed + 52) < 0.025 {
                g[y][x] = 'T';
            }
        }
    }

    let ends = place.map(|p| p.road);
    add_road(&mut g, &from_water, (&main, island, ends), luck, |x, y| wild(x, y, 10.0, 60));
    add_ores(&mut g, place.map_or("cis", |p| p.ores.as_str()), seed);
    add_crag(&mut g, seed);
    let bank = |x: usize, y: usize| from_bed[y][x].min(from_water[y][x] - 2);
    add_clay(&mut g, place.map(|p| p.clay.as_slice()), bank, luck, seed);

    add_sea_entry(&mut g, &sea, &from_land);
    add_shoals(&mut g, &open_sea, seed);
    g
}

/// Specks of one kind of ground in another look like noise, and are of no use.
fn clear_specks(g: &mut Grid) {
    let n = g.len();
    for _ in 0..2 {
        let old = g.clone();
        for y in 1..n - 1 {
            for x in 1..n - 1 {
                if matches!(old[y][x], ',' | ':' | ';') {
                    let same = |c: char| around(n, x, y).filter(|(a, b)| old[*b][*a] == c).count();
                    if let Some(c) = [',', ':', ';'].into_iter().find(|c| *c != old[y][x] && same(*c) >= 3) {
                        g[y][x] = c;
                    }
                }
            }
        }
    }
}
/// Ships come in at the corner of the open sea that lies farthest off.
fn add_sea_entry(g: &mut Grid, sea: &[(usize, usize)], from_land: &[Vec<i32>]) {
    let n = g.len();
    let rim = sea.iter().filter(|(x, y)| (*x == 0 || *y == 0 || *x == n - 1 || *y == n - 1) && g[*y][*x] == '~');
    if let Some((x, y)) =
        rim.max_by_key(|(x, y)| (from_land[*y][*x].min(n as i32 / 4), x.abs_diff(n / 2) + y.abs_diff(n / 2)))
    {
        g[*y][*x] = 'S';
    }
}
/// Fishing grounds, where the shallows end.
fn add_shoals(g: &mut Grid, open_sea: &[Vec<bool>], seed: u32) {
    let n = g.len();
    let mut found: Vec<(usize, usize)> = vec![];
    let edge = |x: usize, y: usize| {
        let ends = around(n, x, y).any(|(a, b)| g[b][a] == '~');
        (open_sea[y][x] && g[y][x] == '-' && ends && x > 1 && y > 1 && x < n - 2 && y < n - 2)
            .then(|| hash(x as i32, y as i32, seed + 70))
    };
    for (x, y) in best(n, n * n, edge) {
        if found.len() < 4 + n / 24 && found.iter().all(|(a, b)| a.abs_diff(x) + b.abs_diff(y) > 13) {
            found.push((x, y));
        }
    }
    for (x, y) in found {
        g[y][x] = '*';
    }
}

/// Patches of bare clay: near where the chart has them, or else well apart, and
/// always where people can reach them. Water lays clay down, so every patch
/// touches a stream, a lake or the shore; `bank` is how far that is.
fn add_clay(g: &mut Grid, chosen: Option<&[(f32, f32)]>, bank: impl Fn(usize, usize) -> i32, luck: Luck, seed: u32) {
    let n = g.len();
    let seen = reached(g);
    let soft = |g: &Grid, x: usize, y: usize| seen[y][x] && matches!(g[y][x], ',' | ':' | ';' | 'T');
    // How much of the ground round a spot could be clay.
    let room = |x: usize, y: usize| (0..25).filter(|i| soft(g, x + i % 5 - 2, y + i / 5 - 2)).count();
    let good = |x: usize, y: usize, wide: usize| {
        let inside = x.min(y) > 5 && x.max(y) + 6 < n;
        inside && bank(x, y) <= 2 && soft(g, x, y) && room(x, y) >= wide
    };
    let mut spots: Vec<(usize, usize)> = vec![];
    match chosen {
        Some(chart) => {
            for (a, b) in chart {
                let off = |x: usize, y: usize| (x as f32 - a).hypot(y as f32 - b);
                let next = best(n, 1, |x, y| good(x, y, 16).then(|| -off(x, y)));
                spots.extend(if next.is_empty() { vec![(*a as usize, *b as usize)] } else { next });
            }
        }
        None => {
            for _ in 0..3 + n / 32 {
                let next = best(n, 1, |x, y| {
                    let far = spots.iter().map(|s| s.0.abs_diff(x) + s.1.abs_diff(y)).min().unwrap_or(n);
                    good(x, y, 20).then(|| {
                        let lone = far.min(n / 3) as f32 * 40.0 / n as f32;
                        lone + noise(x as f32 / 6.0, y as f32 / 6.0, seed + 80) * 16.0
                    })
                });
                spots.extend(next);
            }
        }
    }
    for (k, (a, b)) in spots.into_iter().enumerate() {
        let (r, flat) = (luck.of(270 + k as i32, 2.4, 3.4), luck.of(290 + k as i32, 0.75, 1.3));
        for y in b.saturating_sub(5)..(b + 6).min(n) {
            for x in a.saturating_sub(5)..(a + 6).min(n) {
                let far = ((x as f32 - a as f32) * flat).hypot((y as f32 - b as f32) / flat);
                if soft(g, x, y) && far < r + (noise(x as f32 / 2.5, y as f32 / 2.5, seed + 81) - 0.5) * 3.0 {
                    g[y][x] = 'k';
                }
            }
        }
    }
}

/// Where a road begins and ends.
type Ends = ((usize, usize), (usize, usize));

/// The road: across the mainland from edge to edge, or up from the beach of an island.
fn add_road(
    g: &mut Grid,
    from_water: &[Vec<i32>],
    (main, island, ends): (&[(usize, usize)], bool, Option<Ends>),
    luck: Luck,
    rough: impl Fn(usize, usize) -> f32,
) {
    let n = g.len();
    let cost = |x: usize, y: usize| {
        let ground = match g[y][x] {
            '~' | '-' => return None,
            '^' => 60,
            'T' | ';' | '.' => 14,
            _ => 10,
        };
        // The edge of the map is no place for a road.
        let edge = x.min(y).min(n - 1 - x).min(n - 1 - y);
        let ground = ground + if edge < 6 { 30 } else { 0 };
        Some(ground + (rough(x, y) * 40.0) as i32 + (6 - from_water[y][x]).max(0) * 8).map(|k| k.max(2))
    };
    let far = |a: (usize, usize), b: (usize, usize)| a.0.abs_diff(b.0) + a.1.abs_diff(b.1);
    let rim: Vec<_> = main
        .iter()
        .copied()
        .filter(|(x, y)| (*x == 0 || *y == 0 || *x == n - 1 || *y == n - 1) && from_water[*y][*x] > 5)
        .collect();
    let (from, to) = if let Some(ends) = ends {
        ends
    } else if island || rim.is_empty() {
        let angle = luck.of(240, 0.0, TAU);
        let out = |p: &(usize, usize)| (p.0 as f32 * angle.cos() + p.1 as f32 * angle.sin()) as i32;
        let Some(&beach) = main.iter().filter(|(x, y)| from_water[*y][*x] == 1).max_by_key(|p| out(p)) else { return };
        let up = main.iter().filter(|(x, y)| from_water[*y][*x] >= 8 || far((*x, *y), beach) >= 12);
        let Some(&up) = up.min_by_key(|p| far(**p, beach)) else { return };
        (beach, up)
    } else {
        // In by the edge at a sensible distance from the sea, out by the farthest.
        let fair = |p: &(usize, usize)| (from_water[p.1][p.0] - (n as i32 * 2 / 5)).abs();
        let from = *rim.iter().min_by_key(|p| (fair(p), p.0, p.1)).unwrap();
        let to = *rim.iter().max_by_key(|p| far(**p, from) as i32 * 2 - fair(p)).unwrap();
        (from, to)
    };
    for (x, y) in way(n, from, to, cost) {
        g[y][x] = '=';
    }
    g[from.1][from.0] = 'E';
}
