//! What a free city's map can be, and the parts that every map is made with. The
//! drawing itself is in `land.rs`. A map is text that `TileMap::parse` reads. A map
//! is stored whole in saves, so the floating-point numbers here cannot make two
//! computers disagree about a city.

/// The shape of the land in a free city.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Land {
    Coast,
    Bay,
    Island,
    Peninsula,
    Valley,
    Archipelago,
}
impl Land {
    pub const ALL: [Land; 6] = [Land::Coast, Land::Bay, Land::Island, Land::Peninsula, Land::Valley, Land::Archipelago];
    pub fn label(self) -> &'static str {
        match self {
            Land::Coast => "Open coast",
            Land::Bay => "Deep bay",
            Land::Island => "Island",
            Land::Peninsula => "Peninsula",
            Land::Valley => "River mouth",
            Land::Archipelago => "Archipelago",
        }
    }
    pub fn text(self) -> &'static str {
        match self {
            Land::Coast => "A long shore and a broad plain. The easiest start.",
            Land::Bay => "A sheltered harbour that divides the land around it.",
            Land::Island => "Sea on every side. Little fertile land, and few springs.",
            Land::Peninsula => "Water on three sides and one road in.",
            Land::Valley => "A wide river runs to the sea through rich fields.",
            Land::Archipelago => "One large island among small ones, with fish everywhere.",
        }
    }
}

/// What to draw for a free city.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Plan {
    pub land: Land,
    /// Tiles along each side, 48 to 224.
    pub size: usize,
    pub seed: u32,
}

pub(crate) fn hash(x: i32, y: i32, s: u32) -> f32 {
    let mut h =
        (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ s.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) & 0xFFFF) as f32 / 65535.0
}
pub(crate) fn noise(x: f32, y: f32, s: u32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let f = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (f(x - xi), f(y - yi));
    let (i, j) = (xi as i32, yi as i32);
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    l(l(hash(i, j, s), hash(i + 1, j, s), u), l(hash(i, j + 1, s), hash(i + 1, j + 1, s), u), v)
}
pub(crate) fn fbm(x: f32, y: f32, s: u32) -> f32 {
    noise(x, y, s) * 0.6 + noise(x * 2.1, y * 2.1, s + 1) * 0.28 + noise(x * 4.3, y * 4.3, s + 2) * 0.12
}

/// A free city's map. The same plan always gives the same map.
pub fn free(plan: Plan) -> String {
    crate::land::draw(Plan { size: plan.size.clamp(48, 224), ..plan })
}

fn dry(c: char) -> bool {
    !matches!(c, '~' | '-' | '^' | 'c' | 'i' | 's')
}
/// The ground that settlers reach.
pub(crate) fn reached(g: &[Vec<char>]) -> Vec<Vec<bool>> {
    let n = g.len();
    let mut seen = vec![vec![false; n]; n];
    let mut next: Vec<(usize, usize)> = (0..n * n).map(|i| (i % n, i / n)).filter(|(x, y)| g[*y][*x] == 'E').collect();
    while let Some((x, y)) = next.pop() {
        if !std::mem::replace(&mut seen[y][x], true) {
            let near = [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)];
            next.extend(near.into_iter().filter(|(a, b)| *a < n && *b < n && dry(g[*b][*a])));
        }
    }
    seen
}

/// Kings are buried in rock. Where no crag beside open ground is large enough
/// for a tomb, one is raised.
pub(crate) fn add_crag(g: &mut [Vec<char>], seed: u32) {
    let n = g.len();
    let seen = reached(g);
    let spots = || (3..n - 7).flat_map(|y| (3..n - 7).map(move |x| (x, y)));
    let open = |x: usize, y: usize| seen[y][x] && !matches!(g[y][x], '=' | 'E');
    let tomb = |x: usize, y: usize| {
        let rock = |i: usize| !dry(g[y + i / 4][x + i % 4]) && !matches!(g[y + i / 4][x + i % 4], '~' | '-');
        (0..16).all(|i| rock(i) || open(x + i % 4, y + i / 4))
            && (4..=8).contains(&(0..16).filter(|i| !rock(*i)).count())
    };
    if spots().any(|(x, y)| tomb(x, y)) {
        return;
    }
    let room = |x: usize, y: usize| (0..42).all(|i| open(x - 1 + i % 6, y - 1 + i / 6));
    let dice = |x: usize, y: usize| (hash(x as i32, y as i32, seed + 300) * 1000.0) as usize;
    if let Some((x, y)) = spots().filter(|(x, y)| room(*x, *y)).max_by_key(|(x, y)| dice(*x, *y)) {
        for i in 0..12 {
            g[y + i / 4][x + i % 4] = '^';
        }
    }
}

/// Put a vein of each ore into rock that a mine can be cut into from open ground. Where the land
/// has no such rock left, a small outcrop is added.
pub(crate) fn add_ores(g: &mut [Vec<char>], ores: &str, seed: u32) {
    let n = g.len();
    let seen = reached(g);
    let mut veins: Vec<(usize, usize)> = vec![];
    for (k, ore) in ores.chars().enumerate() {
        let free = |x: usize, y: usize| seen[y][x] && dry(g[y][x]) && !matches!(g[y][x], '=' | 'E');
        let square = |x: usize, y: usize, m: usize| (0..m * m).all(|i| free(x + i % m, y + i / m));
        let dice = |x: usize, y: usize| (hash(x as i32, y as i32, seed + 200 + k as u32) * 1000.0) as usize;
        let apart = |x: usize, y: usize| veins.iter().map(|v| v.0.abs_diff(x) + v.1.abs_diff(y)).min().unwrap_or(99);
        let spots = (3..n - 5).flat_map(|y| (3..n - 5).map(move |x| (x, y))).filter(|(x, y)| apart(*x, *y) > 7);
        let rock = |x: usize, y: usize| {
            let beside = [(x + 1, y), (x - 2, y), (x, y + 1), (x, y - 2)];
            // Two tiles of rock, and nothing but rock and open ground.
            let cut = |a: usize, b: usize| {
                let c: Vec<_> = (0..4).map(|i| (a + i % 2, b + i / 2)).collect();
                c.iter().all(|(a, b)| g[*b][*a] == '^' || free(*a, *b))
                    && c.iter().filter(|(a, b)| g[*b][*a] == '^').count() >= 2
            };
            g[y][x] == '^' && beside.iter().any(|(a, b)| square(*a, *b, 2)) && (0..4).any(|i| cut(x - i % 2, y - i / 2))
        };
        let vein = spots.clone().filter(|(x, y)| rock(*x, *y)).max_by_key(|(x, y)| dice(*x, *y)).or_else(|| {
            // An outcrop of its own, with room all round it.
            spots.filter(|(x, y)| square(x - 2, y - 2, 6)).max_by_key(|(x, y)| dice(*x, *y))
        });
        let Some((x, y)) = vein else { continue };
        for i in 0..4 {
            let (a, b) = (x + i % 2, y + i / 2);
            if g[y][x] != '^' && i > 0 {
                g[b][a] = '^';
            }
        }
        for b in y - 1..=y + 1 {
            for a in x - 1..=x + 1 {
                if g[b][a] == '^' && a.abs_diff(x) + b.abs_diff(y) <= 1 {
                    g[b][a] = ore;
                }
            }
        }
        g[y][x] = ore;
        veins.push((x, y));
    }
}
