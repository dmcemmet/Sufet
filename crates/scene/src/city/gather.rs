//! What stands on the ground, collected to be drawn from back to front.
use super::*;

/// A drawable thing, sorted back to front.
pub(super) enum Thing {
    /// A tree, a rock, a gatepost: a picture on its tile.
    Still(Pos, Sprite),
    /// The altar in the middle of a festival square.
    Altar(Id),
    /// Half a tile's width of a building, between two columns from its origin.
    Strip {
        at: Pos,
        sprite: Sprite,
        from: i32,
        to: i32,
        tint: Rgba,
        /// Followed by what burns or smokes there.
        last: Option<Id>,
    },
    /// Flat ground and a column in place of a building.
    Column {
        id: Id,
        height: i32,
        color: Rgba,
    },
    Walker(Id),
    /// A wild animal, by its place in the list of all that are here.
    Animal(u32),
    Extra(crate::company::Extra),
    Ghost {
        at: Pos,
        ok: bool,
    },
}

/// What stands on the ground: a depth, a number that settles ties, and the thing.
#[derive(Default)]
pub(super) struct Heap {
    pub(super) things: Vec<(i32, u32, Thing)>,
    /// The shadows, which lie under all of it.
    pub(super) shadows: Vec<(Sprite, Pos)>,
}

impl View<'_> {
    /// Trees, rocks, rubble, tufts of grass and what lines an avenue.
    pub(super) fn gather_land(&self, heap: &mut Heap, a: &Assets, tiles: impl Iterator<Item = Pos>) {
        let (m, z) = (&self.world.map, self.cam.zoom);
        let ghosted: Vec<Pos> = match &self.marks.ghost {
            Some((_, s, pieces)) => pieces.iter().flat_map(|(at, _)| footprint(*at, *s)).collect(),
            None => vec![],
        };
        for p in tiles {
            let i = m.i(p);
            let key = (p.x + p.y) as i32 * 16;
            let mut put = |after: i32, name: &str, shaded: bool| {
                if let Some((s, shadow)) = a.shaded(z, name) {
                    heap.things.push((key + after, 0, Thing::Still(p, s)));
                    heap.shadows.extend(shadow.filter(|_| shaded).map(|s| (s, p)));
                }
            };
            if m.tree[i] && !ghosted.contains(&p) {
                put(0, &self.tree(p), true);
            } else if m.terrain[i] == Terrain::Rock {
                if m.building[i].is_some() || ghosted.contains(&p) {
                    continue;
                }
                match self.great(p) {
                    // Sorted by the corner nearest to the viewer.
                    Some(at) if at == p => put(32, &self.rock(p), true),
                    Some(_) => {}
                    None => put(0, &self.rock(p), true),
                }
            } else if m.rubble[i] {
                put(0, &format!("rubble/{}", mixed(p.x as i32, p.y as i32, 9) % 3), true);
            } else if m.gate[i] {
                put(0, "gatepost/0", false);
            } else if m.building[i].is_none()
                && !m.road[i]
                && matches!(m.terrain[i], Terrain::Grass | Terrain::Fertile | Terrain::Sand)
                && mixed(p.x as i32, p.y as i32, 3).is_multiple_of(if m.terrain[i] == Terrain::Sand { 19 } else { 6 })
            {
                let r = mixed(p.x as i32, p.y as i32, 6);
                let dry = m.terrain[i] == Terrain::Sand || r.is_multiple_of(7);
                put(
                    0,
                    &format!(
                        "tuft/{}",
                        if dry {
                            [5, 9][r as usize / 7 % 2]
                        } else {
                            [0, 1, 2, 3, 4, 6, 7, 8, 0, 1, 2, 3][r as usize / 7 % 12]
                        }
                    ),
                    false,
                );
            }
            if m.avenue[i] {
                put(0, &lining(p), true);
            }
        }
    }

    pub(super) fn gather_buildings(
        &self,
        heap: &mut Heap,
        list: &mut DrawList,
        a: &Assets,
        shown: &dyn Fn(Pos) -> bool,
    ) {
        let (z, eye) = (self.cam.zoom, self.cam.eye(list.size));
        for (id, b) in self.world.buildings.iter() {
            let n = b.size as i32;
            if !shown(b.at) && !shown(pos(b.at.x + b.size, b.at.y + b.size)) {
                continue;
            }
            let picture = a.shaded(z, &self.picture(b));
            let column = self.columns(b);
            if let (Some((_, Some(s))), None) = (picture, column) {
                let (x, y) = eye.at(b.at);
                list.sprite(s, x, y, WHITE);
            }
            if matches!(self.defs.b(b.def).kind, Kind::Square) {
                // People walk on a square, so its floor lies under everything.
                let (x, y) = eye.at(b.at);
                if let Some(s) = a.sprite(z, "square/0") {
                    list.sprite(s, x, y, column.map_or(WHITE, |c| seen(c.1)));
                }
                heap.things.push(((b.at.x + b.at.y + b.size - 1) as i32 * 16 + 1, id.idx, Thing::Altar(id)));
                heap.shadows.extend(a.shaded(z, "altar/0").and_then(|s| s.1).map(|s| (s, self.middle(id))));
                continue;
            }
            // A wide building is cut into half-tile strips, each sorted by the
            // tile in front of it, so walkers pass behind and before correctly.
            let (bx, by) = (b.at.x as i32, b.at.y as i32);
            if let Some((height @ 1.., Some(color))) = column {
                // In front of the building, which lets it show through.
                let depth = bx + by + 2 * n - 2;
                heap.things.push((depth * 16 + 2, id.idx, Thing::Column { id, height, color }));
            }
            let Some((sprite, _)) = picture else { continue };
            let tint = match column {
                Some((_, state)) => seen(state),
                None if b.burning > 0 => [120, 92, 84, 255],
                None => WHITE,
            };
            let last = (id, column.is_none());
            for h in 0..2 * n {
                let depth = if h < n { bx + h + by + n - 1 } else { bx + n - 1 + by + n - 1 - (h - n) };
                let from = if h == 0 { -99 } else { h - n };
                let to = if h == 2 * n - 1 { 99 } else { h - n + 1 };
                heap.things.push((
                    depth * 16 + 1,
                    id.idx,
                    Thing::Strip { at: b.at, sprite, from, to, tint, last: (h == n && last.1).then_some(last.0) },
                ));
            }
            if z > 0 && column.is_none() {
                // On the floor of the building: in front of all of it.
                let front = (bx + by + 2 * n - 2) * 16 + 2;
                heap.things.extend(self.show(b).into_iter().map(|e| (front, id.idx, Thing::Extra(e))));
            }
        }
    }

    /// People, vessels and animals.
    pub(super) fn gather_living(&self, heap: &mut Heap, shown: &dyn Fn(Pos) -> bool) {
        for (id, w) in self.world.walkers.iter().filter(|w| self.follows(w.1)) {
            let (x, y, _) = self.position(w);
            if shown(pos(x as i16, y as i16)) {
                heap.things.push((((x + y) * 16.0) as i32 + 2, id.idx, Thing::Walker(id)));
                for e in self.company(w) {
                    heap.things.push((((e.x + e.y) * 16.0) as i32 + 2, id.idx, Thing::Extra(e)));
                }
            }
        }
        for (i, (_, h)) in self.world.animals().enumerate() {
            if shown(h.tile) && matches!(self.overlay, Overlay::None | Overlay::Food) {
                let (x, y, _) = self.stands(h);
                heap.things.push((((x + y) * 16.0) as i32 + 2, i as u32, Thing::Animal(i as u32)));
            }
        }
    }

    /// What is about to be placed, and the ground it would take.
    pub(super) fn gather_ghost(&self, heap: &mut Heap, list: &mut DrawList, a: &Assets) {
        let (z, eye) = (self.cam.zoom, self.cam.eye(list.size));
        if let Some((kind, s, pieces)) = &self.marks.ghost {
            for (at, ok) in pieces {
                for p in footprint(*at, *s) {
                    let (x, y) = eye.at(p);
                    let c = match (*ok, self.safe) {
                        (true, false) => [120, 235, 120, 120],
                        (true, true) => [90, 170, 250, 120],
                        (false, _) => [240, 70, 50, 170],
                    };
                    list.sprite(a.tiles[z].blank, x, y, c);
                }
                if kind != "road" && kind != "clear" {
                    let key = (at.x + at.y + 2 * s - 2) as i32 * 16 + 3;
                    heap.things.push((key, u32::MAX, Thing::Ghost { at: *at, ok: *ok }));
                }
            }
        }
    }
}
