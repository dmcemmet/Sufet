//! Searches over the map. They share memory and may stop early, which must
//! never show in what they find.
use sim::*;

/// Land with walls strewn about: '^' is rock and ',' is grass.
fn maze(w: i16, h: i16, seed: u64) -> TileMap {
    let mut r = Rng::new(seed);
    let row = |r: &mut Rng| (0..w).map(|_| if r.below(100) < 28 { '^' } else { ',' }).collect::<String>();
    let text: Vec<String> = (0..h).map(|_| row(&mut r)).collect();
    TileMap::parse(&text.join("\n")).unwrap()
}
fn tiles(m: &TileMap) -> impl Iterator<Item = Pos> + use<> {
    let (w, h) = (m.w, m.h);
    (0..h).flat_map(move |y| (0..w).map(move |x| pos(x, y)))
}

#[test]
fn a_search_that_stops_early_finds_the_same_ways() {
    for seed in 0..12 {
        // Small after large: old marks lie beyond and within the new map.
        let m = maze(40 - seed as i16 * 2, 30 - seed as i16, seed);
        let open = |p: Pos| m.is_open(p);
        for diagonal in [false, true] {
            let start = pos(3, 4);
            let all = m.flood(start, diagonal, open);
            for goal in tiles(&m).step_by(7) {
                let way = m.route(start, goal, diagonal, open);
                assert_eq!(way, all.path(&m, goal), "{goal:?} on map {seed}");
                assert_eq!(way.map(|w| w.len()), all.dist(&m, goal).map(|d| d as usize));
            }
            let near = m.flood_until(start, diagonal, open, |_, d| d >= 6);
            for p in tiles(&m) {
                assert_eq!(near.dist(&m, p), all.dist(&m, p).filter(|d| *d <= 6), "{p:?} on map {seed}");
            }
        }
    }
}

#[test]
fn searches_under_way_together_do_not_mix() {
    let m = maze(30, 30, 5);
    let far = |f: &Flood| tiles(&m).map(|p| f.dist(&m, p)).collect::<Vec<_>>();
    let a = m.flood(pos(1, 1), true, |_| true);
    let before = far(&a);
    let b = m.flood(pos(28, 28), true, |_| true);
    assert_eq!(far(&a), before);
    assert_eq!((b.dist(&m, pos(1, 1)), a.dist(&m, pos(28, 28))), (Some(27), Some(27)));
    drop(a);
    // This one gets the memory of the first, and none of what it knew.
    let c = m.flood(pos(9, 9), false, |p| p == pos(9, 10));
    assert_eq!(far(&c).iter().flatten().count(), 2);
}

#[test]
fn a_search_from_its_own_goal_or_from_outside_goes_nowhere() {
    let m = maze(10, 10, 1);
    assert_eq!(m.route(pos(2, 2), pos(2, 2), false, |_| true), Some(vec![]));
    assert_eq!(m.route(pos(-1, 2), pos(2, 2), false, |_| true), None);
    assert_eq!(m.route(pos(2, 2), pos(2, 99), false, |_| true), None);
}
