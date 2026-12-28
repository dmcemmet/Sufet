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
mod features;
mod grid;
mod outline;
use features::*;
use grid::*;
use outline::outline;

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
    if let Some(&(x, y)) = place.laid.first() {
        g.iter_mut().flatten().filter(|c| **c == 'E').for_each(|c| *c = '=');
        for to in place.laid.windows(2) {
            let ((ax, ay), (bx, by)) = (to[0], to[1]);
            for y in ay.min(by)..=ay.max(by) {
                for t in &mut g[y][ax.min(bx)..=ax.max(bx)] {
                    *t = if matches!(*t, '~' | '-' | '*') { 'H' } else { '=' };
                }
            }
        }
        g[y][x] = 'E';
    }
    let mut out = format!(
        "# {}: ~ deep - shallow * shoal S sea entry . sand , grass : damp ; fertile ^ rock c copper i iron s silver k clay T tree = road E land entry{}\n", // words: skip
        place.id,
        if place.laid.is_empty() { "" } else { " H bridge" }
    );
    for row in g {
        out.extend(row);
        out.push('\n');
    }
    out
}

/// Slow and quick noise round nought: by place, wave length and a number of its own.
fn weather(seed: u32) -> impl Fn(usize, usize, f32, u32) -> f32 {
    move |x, y, wave, k| fbm(x as f32 / wave, y as f32 / wave, seed.wrapping_add(k)) - 0.5
}

/// Which tiles rise from the water, and the tiles of the open sea.
fn dry_land(n: usize, luck: Luck, land: Land, place: Option<&Place>) -> (Vec<Vec<bool>>, Vec<(usize, usize)>) {
    let wild = weather(luck.0);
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
    (dry, sea)
}

fn dig_lakes(dry: &mut [Vec<bool>], count: usize, luck: Luck) {
    let (n, wild) = (dry.len(), weather(luck.0));
    let shore = steps(n, |x, y| !dry[y][x]);
    for i in 0..count as i32 {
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
}

/// How high each tile lies: hills in ranges, higher inland, with gaps between them.
fn height<'a>(
    n: usize,
    luck: Luck,
    from_water: &'a [Vec<i32>],
    place: Option<&'a Place>,
) -> impl Fn(usize, usize) -> f32 + 'a {
    let wild = weather(luck.0);
    let deep = from_water.iter().flatten().filter(|d| **d < FAR).max().copied().unwrap_or(1).max(1) as f32;
    let wave = luck.of(200, 15.0, 26.0);
    move |x: usize, y: usize| {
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
    }
}

/// The beds of streams from the hills to the sea: damp ground with a spring line,
/// too small to be water on this scale. The springs are known, or only how many.
fn streams(
    main: &[(usize, usize)],
    from_water: &[Vec<i32>],
    wanted: Result<&[(f32, f32)], usize>,
    luck: Luck,
) -> Vec<Vec<bool>> {
    let (n, wild) = (from_water.len(), weather(luck.0));
    let mut bed = vec![vec![false; n]; n];
    let mut springs: Vec<(usize, usize)> = vec![];
    let count = wanted.map_or_else(|n| n, <[_]>::len);
    for i in 0..count {
        let score = |x: usize, y: usize| {
            let apart = springs.iter().map(|s| s.0.abs_diff(x) + s.1.abs_diff(y)).min().unwrap_or(n).min(n / 2);
            from_water[y][x] as f32 * 0.7 + apart as f32 + wild(x, y, 5.0, 20 + springs.len() as u32) * 24.0
        };
        let top = main.iter().filter(|(x, y)| from_water[*y][*x] > 6);
        let spring = match wanted {
            Ok(known) => Some((known[i].0 as usize, known[i].1 as usize)),
            Err(_) => top.max_by(|a, b| score(a.0, a.1).total_cmp(&score(b.0, b.1))).copied(),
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
    bed
}

/// The land inside an outline, with all that lies on it.
fn shape(n: usize, seed: u32, nature: &Nature, (land, island): (Land, bool), place: Option<&Place>) -> Grid {
    let luck = Luck(seed);
    let wild = weather(seed);

    let (mut dry, sea) = dry_land(n, luck, land, place);
    dig_lakes(&mut dry, nature.lakes, luck);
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

    let height = height(n, luck, &from_water, place);
    for (x, y) in best(n, share(201, nature.rock.0, nature.rock.1), |x, y| (from_water[y][x] > 4).then(|| height(x, y)))
    {
        g[y][x] = '^';
    }
    for lone in groups(n, |x, y| g[y][x] == '^').into_iter().filter(|r| r.len() < 5) {
        lone.into_iter().for_each(|(x, y)| g[y][x] = ',');
    }

    let main = groups(n, |x, y| dry[y][x] && g[y][x] != '^').into_iter().next().unwrap_or_default();
    let springs = place.map_or(Err(2 + n / 40 + luck.chance(210, 0.5) as usize), |p| Ok(p.springs.as_slice()));
    let bed = streams(&main, &from_water, springs, luck);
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
