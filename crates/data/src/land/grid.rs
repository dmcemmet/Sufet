//! Distances, groups and ways on a square of tiles.
use super::*;

pub(super) fn around(n: usize, x: usize, y: usize) -> impl Iterator<Item = (usize, usize)> {
    [(1, 0), (0, 1), (-1, 0), (0, -1)].into_iter().filter_map(move |(a, b): (i32, i32)| {
        let (x, y) = (x as i32 + a, y as i32 + b);
        ((0..n as i32).contains(&x) && (0..n as i32).contains(&y)).then_some((x as usize, y as usize))
    })
}

/// Steps from the nearest tile that `f` picks.
pub(super) fn steps(n: usize, f: impl Fn(usize, usize) -> bool) -> Vec<Vec<i32>> {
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
pub(super) fn groups(n: usize, f: impl Fn(usize, usize) -> bool) -> Vec<Vec<(usize, usize)>> {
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

/// Mark the `count` tiles that score highest, among those that `score` allows.
pub(super) fn best(n: usize, count: usize, score: impl Fn(usize, usize) -> Option<f32>) -> Vec<(usize, usize)> {
    let mut all: Vec<(f32, usize, usize)> =
        (0..n * n).filter_map(|i| score(i % n, i / n).map(|s| (s, i % n, i / n))).collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    all.into_iter().take(count).map(|(_, x, y)| (x, y)).collect()
}

/// The easiest way between two tiles. Turning costs, so roads run straight where they can.
pub(super) fn way(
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
