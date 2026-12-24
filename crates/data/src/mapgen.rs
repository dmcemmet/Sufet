//! Draws maps: the campaign's, once and offline, and a new one for each free
//! city. Both come out as text in the format that `TileMap::parse` reads. A map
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
    /// Tiles along each side, 48 to 160.
    pub size: usize,
    pub seed: u32,
}

fn hash(x: i32, y: i32, s: u32) -> f32 {
    let mut h =
        (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ s.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) & 0xFFFF) as f32 / 65535.0
}
fn noise(x: f32, y: f32, s: u32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let f = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (f(x - xi), f(y - yi));
    let (i, j) = (xi as i32, yi as i32);
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    l(l(hash(i, j, s), hash(i + 1, j, s), u), l(hash(i, j + 1, s), hash(i + 1, j + 1, s), u), v)
}
fn fbm(x: f32, y: f32, s: u32) -> f32 {
    noise(x, y, s) * 0.6 + noise(x * 2.1, y * 2.1, s + 1) * 0.28 + noise(x * 4.3, y * 4.3, s + 2) * 0.12
}

/// A map of the campaign, by scenario id.
pub fn campaign(id: &str) -> String {
    let n = if id == "arwad" { 72 } else { 80 };
    let seed = match id {
        "sarepta" => 11,
        "arwad" => 23,
        "byblos" => 31,
        "kition" => 47,
        "carthage" => 62,
        "sidon" => 78,
        _ => 5,
    };
    draw(id, n, seed)
}

/// A free city's map. The same plan always gives the same map.
pub fn free(plan: Plan) -> String {
    let id = match plan.land {
        Land::Coast => "coast",
        Land::Bay => "bay",
        Land::Island => "island",
        Land::Peninsula => "peninsula",
        Land::Valley => "valley",
        Land::Archipelago => "archipelago",
    };
    draw(id, plan.size.clamp(48, 160), plan.seed.wrapping_mul(97).wrapping_add(1000))
}

fn dry(c: char) -> bool {
    !matches!(c, '~' | '-' | '^' | 'c' | 'i' | 's')
}
/// The ground that settlers reach.
fn reached(g: &[Vec<char>]) -> Vec<Vec<bool>> {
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
fn add_crag(g: &mut [Vec<char>], seed: u32) {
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
fn add_ores(g: &mut [Vec<char>], ores: &str, seed: u32) {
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

fn draw(id: &str, n: usize, seed: u32) -> String {
    let c = n as f32;
    // Places in the formulas below are given for a map 80 tiles wide.
    let u = c / 80.0;
    // Little islands are dry.
    let fertile = match id {
        "arwad" => 0.70,
        "island" => 0.66,
        "archipelago" => 0.53,
        _ => 0.60,
    };
    // Height above the sea, in tiles from the shore.
    let land = |x: f32, y: f32| -> f32 {
        let wob = (fbm(x / 13.0, y / 13.0, seed) - 0.5) * 16.0;
        match id {
            // Sea to the lower left of the screen, with a round bay and a headland.
            "sarepta" => {
                let shore = c * 0.70 + (x * 0.10) - y;
                let bay = 11.0 - ((x - 40.0).powi(2) + (y - 60.0).powi(2)).sqrt();
                shore + wob * 0.6 - bay.max(0.0) * 1.4
            }
            "arwad" => {
                let d = (((x - c / 2.0) / 1.25).powi(2) + (y - c / 2.0).powi(2)).sqrt();
                25.0 - d + wob * 0.7
            }
            // A narrow plain under the mountain, with a headland between two coves.
            "byblos" => {
                let head = 13.0 - (((x - 42.0) / 1.2).powi(2) + (y - 52.0).powi(2)).sqrt();
                let coves = [(22.0, 10.0), (62.0, 9.0)]
                    .map(|(a, r): (f32, f32)| (r - ((x - a).powi(2) + (y - 56.0).powi(2)).sqrt()).max(0.0));
                c * 0.62 - y + wob * 0.6 + head.max(0.0) * 1.5 - (coves[0] + coves[1]) * 1.4
            }
            // A blunt headland with an islet before it, which shelters the harbour.
            "sidon" => {
                let head = 12.0 - (((x - 38.0) / 1.3).powi(2) + (y - 56.0).powi(2)).sqrt();
                let islet = 4.5 - (((x - 60.0) / 1.7).powi(2) + (y - 66.0).powi(2)).sqrt();
                (c * 0.66 - y + wob * 0.6 + head.max(0.0) * 1.4).max(islet)
            }
            // A deep harbour reaching inland, and a salt lake.
            "kition" => {
                let creek = 7.0 - ((x - 50.0) / 1.1).abs().max(46.0 - y);
                let lake = 7.0 - ((x - 18.0).powi(2) + (y - 48.0).powi(2)).sqrt();
                c * 0.76 - y + wob * 0.5 - creek.max(0.0) * 2.0 - lake.max(0.0) * 3.4
            }
            // A blunt peninsula: sea below and to the right, a lagoon at the top right.
            "carthage" => {
                let south = c * 0.76 - y;
                let east = c * 0.86 - x - ((y - 40.0) / 9.0).powi(2) * 0.35;
                let lagoon = 9.0 - (((x - 66.0) / 1.2).powi(2) + (y - 8.0).powi(2)).sqrt();
                south.min(east) + wob * 0.5 - lagoon.max(0.0) * 2.0
            }
            "bay" => {
                let mouth = ((x - c * 0.5) / (15.0 * u)).powi(2);
                c * 0.80 - y + wob - (34.0 * u * (1.0 - mouth)).max(0.0)
            }
            "island" => c * 0.37 - (((x - c * 0.5) / 1.15).powi(2) + (y - c * 0.48).powi(2)).sqrt() + wob * 0.8,
            "peninsula" => {
                let side = c * 0.27 - (x - c * 0.5).abs() + (c * 0.32 - y).max(0.0) * 3.0;
                side.min(c * 0.84 - y) + wob * 0.6
            }
            "valley" => {
                let bed = c * 0.5 + (fbm(y / 17.0, 3.0, seed + 7) - 0.5) * 34.0 * u;
                let river = (x - bed).abs() - 2.6 - y / c * 3.0;
                (c * 0.80 - y + wob * 0.7).min(river * 1.3)
            }
            "archipelago" => {
                let main = c * 0.27 - (((x - c * 0.46) / 1.2).powi(2) + (y - c * 0.42).powi(2)).sqrt();
                let far = |a: f32, b: f32, r: f32| r * u - ((x - c * a).powi(2) + (y - c * b).powi(2)).sqrt();
                main.max(far(0.84, 0.30, 9.0))
                    .max(far(0.80, 0.74, 11.0))
                    .max(far(0.22, 0.80, 9.0))
                    .max(far(0.12, 0.16, 7.0))
                    + wob * 0.7
            }
            _ => c * 0.74 - y + wob,
        }
    };
    let mut g = vec![vec![','; n]; n];
    for y in 0..n {
        for x in 0..n {
            let (fx, fy) = (x as f32, y as f32);
            let h = land(fx, fy);
            let wet = fbm(fx / 9.0, fy / 9.0, seed + 40);
            let wood = fbm(fx / 7.0, fy / 7.0, seed + 60);
            let rock = fbm(fx / 6.0, fy / 6.0, seed + 80);
            let island = matches!(id, "arwad" | "island");
            // Byrsa, the hill of Carthage.
            if id == "carthage" && (fx - 40.0).hypot((fy - 20.0) * 1.3) < 4.5 + wet * 3.0 && fy < 26.0 {
                g[y][x] = '^';
                continue;
            }
            // The foot of Lebanon: crags at the edge of the map, then cedars.
            let mountain = if id == "byblos" { 17.0 - fy + (wood - 0.5) * 16.0 } else { -9.0 };
            if mountain > 5.0 && rock > 0.36 {
                g[y][x] = '^';
                continue;
            }
            // Woods, with a few trees standing alone at their edges.
            let dice = hash(x as i32, y as i32, 9);
            let trees = (mountain > -2.0 && dice < 0.62)
                || (wood > 0.62 && dice < 0.72 && h > 4.0)
                || (wood > 0.45 && dice < 0.05);
            // Arwad has a single spring.
            let damp = if id == "arwad" {
                (fx - c * 0.42).hypot(fy - c * 0.45) < 3.5
            } else {
                (0.30..if island { 0.36 } else { 0.44 }).contains(&wet)
            };
            g[y][x] = if h < -4.0 {
                '~'
            } else if h < 0.0 {
                '-'
            } else if h < 2.0 {
                '.'
            } else if rock > if island { 0.69 } else { 0.74 } && h > 6.0 {
                '^'
            } else if wet > fertile && h > 5.0 && h < 42.0 {
                ';'
            } else if trees && h > 3.0 {
                'T'
            } else if damp && h > 5.0 {
                ':'
            } else {
                ','
            };
        }
    }
    // Settle single-tile spikes along the shore so quays find straight edges.
    let wet = |ch: char| ch == '-' || ch == '~';
    for _ in 0..3 {
        let old = g.clone();
        for y in 1..n - 1 {
            for x in 1..n - 1 {
                let k = [(0, 1), (2, 1), (1, 0), (1, 2)].iter().filter(|(a, b)| wet(old[y + b - 1][x + a - 1])).count();
                if wet(old[y][x]) && k <= 1 {
                    g[y][x] = '.';
                }
                if !wet(old[y][x]) && k >= 3 {
                    g[y][x] = '-';
                }
            }
        }
    }
    let road = |g: &mut Vec<Vec<char>>, x: usize, y: usize| {
        if !wet(g[y][x]) && g[y][x] != 'E' {
            g[y][x] = '=';
        }
    };
    if matches!(id, "arwad" | "island" | "archipelago") {
        // Settlers land on the beach nearest the mainland, at the right of the screen.
        let y = n / 2;
        // From the middle outwards, so that they land on the main island.
        let x = (n / 2..n).find(|x| wet(g[y][x + 1])).unwrap();
        for i in 0..8 {
            road(&mut g, x - i, y);
        }
        g[y][x] = 'E';
    } else {
        // The coast road crosses the whole map.
        let y = match id {
            "sarepta" => 28,
            "bay" | "peninsula" => n / 6,
            "byblos" | "kition" | "carthage" | "sandbox" | "sidon" => 30,
            _ => n * 3 / 8,
        };
        // The road enters from the left of the screen where the right is sea.
        if id == "carthage" {
            for x in 0..34 {
                road(&mut g, x, y);
            }
            g[y][0] = 'E';
        } else {
            // A river cuts the road; settlers use the bank they arrive on.
            for x in (0..n).rev().take_while(|x| !(id == "valley" && wet(g[y][*x]))).collect::<Vec<_>>() {
                road(&mut g, x, y);
            }
            g[y][n - 1] = 'E';
        }
    }
    let ores = match id {
        "kition" => "c",
        "carthage" | "sidon" => "i",
        "sarepta" | "arwad" | "byblos" => "",
        _ => "cis",
    };
    add_ores(&mut g, ores, seed);
    add_crag(&mut g, seed);
    g[n - 1][2] = 'S';
    // Fishing grounds: shallow water a little way out.
    let mut found: Vec<(usize, usize)> = vec![];
    for y in (2..n - 2).rev() {
        for x in 2..n - 2 {
            let far = found.iter().all(|(a, b)| a.abs_diff(x) + b.abs_diff(y) > 14);
            if far
                && found.len() < 6
                && g[y][x] == '-'
                && g[y - 1][x] == '-'
                && g[y][x + 1] == '-'
                && (g[y + 1][x] == '~' || g[y][x - 1] == '~')
                && land(x as f32, y as f32) < -3.0
            {
                found.push((x, y));
            }
        }
    }
    for (x, y) in found {
        g[y][x] = '*';
    }
    // The sea lies to the lower left of the screen, but at Byblos to the lower right.
    if id == "byblos" {
        g = (0..n).map(|y| (0..n).map(|x| g[x][y]).collect()).collect();
    }
    let mut out = format!(
        "# {id}: ~ deep - shallow * shoal S sea entry . sand , grass : damp ; fertile ^ rock c copper i iron s silver T tree = road E land entry\n" // words: skip
    );
    for row in g {
        out.extend(row);
        out.push('\n');
    }
    out
}
