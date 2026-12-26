//! What lies on the land: roads, clay, shoals, and the way in from the sea.
use super::*;

/// Specks of one kind of ground in another look like noise, and are of no use.
pub(super) fn clear_specks(g: &mut Grid) {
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
pub(super) fn add_sea_entry(g: &mut Grid, sea: &[(usize, usize)], from_land: &[Vec<i32>]) {
    let n = g.len();
    let rim = sea.iter().filter(|(x, y)| (*x == 0 || *y == 0 || *x == n - 1 || *y == n - 1) && g[*y][*x] == '~');
    if let Some((x, y)) =
        rim.max_by_key(|(x, y)| (from_land[*y][*x].min(n as i32 / 4), x.abs_diff(n / 2) + y.abs_diff(n / 2)))
    {
        g[*y][*x] = 'S';
    }
}

/// Fishing grounds, where the shallows end.
pub(super) fn add_shoals(g: &mut Grid, open_sea: &[Vec<bool>], seed: u32) {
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
pub(super) fn add_clay(
    g: &mut Grid,
    chosen: Option<&[(f32, f32)]>,
    bank: impl Fn(usize, usize) -> i32,
    luck: Luck,
    seed: u32,
) {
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
pub(super) type Ends = ((usize, usize), (usize, usize));
/// The road: across the mainland from edge to edge, or up from the beach of an island.
pub(super) fn add_road(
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
