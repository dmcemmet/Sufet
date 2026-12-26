//! Shapes on the ground: footprints, rings and what lies around them.
use super::*;

/// Where a smell of this strength reaches: a little way all round, and far down
/// a widening cone where the wind takes it.
pub fn smell(m: &TileMap, at: Pos, size: i16, strength: i32, wind: (i16, i16)) -> Vec<(Pos, i32)> {
    area(m, at, size, strength.min(12))
        .filter_map(|p| {
            // Twice the offset from the middle, along and across the wind.
            let (dx, dy) = (2 * (p.x - at.x) - size + 1, 2 * (p.y - at.y) - size + 1);
            let along = ((dx * wind.0 + dy * wind.1 - size + 1) as i32).max(0) / 2;
            let across = ((dx * wind.1 - dy * wind.0).abs() - size + 1) as i32 / 2;
            let down = if along > 0 && across <= along / 2 { strength + 1 - along } else { 0 };
            let near = (strength / 2) - 2 * (dist_to_rect(p, at, size) - 1).max(0);
            let near = if dist_to_rect(p, at, size) <= 2 { near } else { 0 };
            let v = down.max(near);
            (v > 0).then_some((p, v))
        })
        .collect()
}

pub fn footprint(at: Pos, size: i16) -> impl Iterator<Item = Pos> {
    (0..size).flat_map(move |y| (0..size).map(move |x| pos(at.x + x, at.y + y)))
}
/// The cistern with the most water, and of equals the first.
pub(crate) fn fullest<'a>(cisterns: impl Iterator<Item = (Id, &'a Building)>) -> Option<Id> {
    cisterns.max_by_key(|(id, c)| (c.water, std::cmp::Reverse(*id))).map(|c| c.0)
}

/// Tiles within `r` of a footprint, inside the map.
pub fn area(m: &TileMap, at: Pos, size: i16, r: i32) -> impl Iterator<Item = Pos> + use<> {
    let r = r as i16;
    let (x0, y0) = ((at.x - r).max(0), (at.y - r).max(0));
    let (x1, y1) = ((at.x + size + r).min(m.w), (at.y + size + r).min(m.h));
    (y0..y1).flat_map(move |y| (x0..x1).map(move |x| pos(x, y)))
}

/// The square ring at distance `r` around a footprint, without its corners
/// when `r` is 1: those tiles touch only diagonally.
pub fn ring(at: Pos, size: i16, r: i16) -> Vec<Pos> {
    let mut v = vec![];
    let (a, b) = (-r, size + r - 1);
    let c = if r == 1 { 0 } else { r };
    v.extend((-c..size + c).map(|i| pos(at.x + i, at.y + a)));
    v.extend((-c..size + c).map(|i| pos(at.x + b, at.y + i)));
    v.extend((-c..size + c).map(|i| pos(at.x + i, at.y + b)));
    v.extend((-c..size + c).map(|i| pos(at.x + a, at.y + i)));
    v
}
