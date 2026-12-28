//! The ground, roads and what grows on it.
use super::*;

/// A tint a little darker or paler, in wide patches: no two fields look quite
/// alike. It changes so little from tile to tile that no edge shows.
fn tone(c: Rgba, x: i16, y: i16) -> Rgba {
    let patch = |size: i32, salt: i32| {
        let (x, y) = (x as i32, y as i32);
        let (i, j) = (x.div_euclid(size), y.div_euclid(size));
        let ease = |n: i32| {
            let t = n.rem_euclid(size) as f32 / size as f32;
            t * t * (3.0 - 2.0 * t)
        };
        let (u, v) = (ease(x), ease(y));
        let h = |a: i32, b: i32| (mixed(i + a, j + b, salt) % 1000) as f32 / 1000.0;
        (h(0, 0) * (1.0 - u) + h(1, 0) * u) * (1.0 - v) + (h(0, 1) * (1.0 - u) + h(1, 1) * u) * v
    };
    let dark = patch(13, 22) * 0.6 + patch(7, 23) * 0.4;
    let warm = patch(17, 24);
    let part = |v: u8, k: f32| (v as f32 * (1.0 - k)) as u8;
    [
        part(c[0], dark * 0.13 + (1.0 - warm) * 0.05),
        part(c[1], dark * 0.13),
        part(c[2], dark * 0.13 + warm * 0.10),
        c[3],
    ]
}

impl View<'_> {
    pub(super) fn ground(&self, list: &mut DrawList, a: &Assets, r: (i16, i16, i16, i16), shown: &dyn Fn(Pos) -> bool) {
        let m = &self.world.map;
        let t = &a.tiles[self.cam.zoom];
        let half = self.cam.tile_width() / 4;
        // A quarry shows the rock that it is cut into, over all of its ground.
        let mut cut = vec![false; m.terrain.len()];
        for (_, b) in self.world.buildings.iter().filter(|(_, b)| self.defs.b(b.def).site.in_rock()) {
            footprint(b.at, b.size).for_each(|p| cut[m.i(p)] = true);
        }
        // So does a clay pit its clay.
        let mut clay: Vec<bool> = (0..m.terrain.len()).map(|i| m.is_clay(i)).collect();
        for (_, b) in self.world.buildings.iter().filter(|(_, b)| self.defs.b(b.def).site == Site::Clay) {
            footprint(b.at, b.size).for_each(|p| clay[m.i(p)] = true);
        }
        let terrain = |x: i16, y: i16| m.i(pos(x.clamp(0, m.w - 1), y.clamp(0, m.h - 1)));
        let eye = self.cam.eye(list.size);
        let frame = (self.time * 5.0) as usize % 8;
        let grass = self.grass();
        // Each diamond is centred on the point where four tiles meet, and
        // blends the ground of those four.
        for y in r.1.max(0)..=r.3.min(m.h) {
            for x in r.0.max(0)..=r.2.min(m.w) {
                if !shown(pos(x, y)) {
                    continue;
                }
                let at = [terrain(x - 1, y - 1), terrain(x, y - 1), terrain(x, y), terrain(x - 1, y)];
                let bits = |f: &dyn Fn(usize) -> bool| (0..4).filter(|i| f(at[*i])).fold(0, |b, i| b | 1 << i);
                let k = |i: usize| if cut[i] { Terrain::Rock } else { m.terrain[i] };
                let layers = [
                    (0, bits(&|i| !k(i).is_water())),
                    (1, bits(&|i| matches!(k(i), Terrain::Grass | Terrain::Fertile | Terrain::Rock))),
                    (2, bits(&|i| m.groundwater[i] && k(i) == Terrain::Grass)),
                    (3, bits(&|i| k(i) == Terrain::Fertile)),
                    (5, bits(&|i| clay[i] && !k(i).is_water())),
                    (4, bits(&|i| k(i) == Terrain::Rock)),
                ];
                let shallow = bits(&|i| k(i) != Terrain::Deep);
                let phase = (y.rem_euclid(4) * 4 + x.rem_euclid(4)) as usize;
                let version = mixed(x as i32, y as i32, 21) as usize % 4;
                let (sx, sy) = eye.at(pos(x, y));
                let sy = sy - half;
                let full = layers.iter().rposition(|l| l.1 == 15);
                if full.is_none() {
                    if shallow == 15 {
                        list.sprite(t.shallow[phase][frame], sx, sy, WHITE);
                    } else {
                        list.sprite(t.sea[phase][frame], sx, sy, WHITE);
                        if shallow > 0 {
                            list.masked(t.shallow[phase][frame], t.mask[shallow][phase], CUT, sx, sy, WHITE);
                        }
                    }
                    let land = layers[0].1;
                    if land > 0 {
                        // Waves wash up at a different moment along the shore.
                        let wave = (self.time * 2.2 + (mixed(x as i32 / 2, y as i32 / 2, 8) % 8) as f32) as u8 % 8;
                        list.masked(
                            t.ground[0][phase][version],
                            t.mask[land][phase],
                            SURF + wave,
                            sx,
                            sy,
                            [255, 255, 255, 220],
                        );
                    }
                }
                for (i, (kind, b)) in layers.iter().enumerate().skip(full.unwrap_or(0)) {
                    let s = t.ground[*kind][phase][version];
                    let tint = tone(if (1..=3).contains(kind) { grass } else { WHITE }, x, y);
                    if Some(i) == full {
                        list.sprite(s, sx, sy, tint);
                    } else if *b > 0 && *b < 15 {
                        list.masked(s, t.mask[*b][phase], CUT, sx, sy, tint);
                    }
                }
            }
        }
    }

    pub(super) fn roads(&self, list: &mut DrawList, a: &Assets, tiles: impl Iterator<Item = Pos>) {
        let m = &self.world.map;
        let t = &a.tiles[self.cam.zoom];
        let eye = self.cam.eye(list.size);
        for p in tiles.filter(|p| m.is_road(*p)) {
            if m.is_water(p) {
                // The way it runs is the one that comes ashore on both sides.
                let ashore = |d: (i16, i16)| {
                    let mut q = p;
                    while m.is_bridge(q) {
                        q = q.step(d);
                    }
                    m.is_road(q)
                };
                let left = ashore((0, 1)) && ashore((0, -1)) || !(ashore((1, 0)) || ashore((-1, 0)));
                if let Some((s, shadow)) = a.shaded(self.cam.zoom, if left { "bridge/1" } else { "bridge/0" }) {
                    let (x, y) = eye.at(p);
                    shadow.into_iter().chain([s]).for_each(|s| list.sprite(s, x, y, WHITE));
                }
                continue;
            }
            let links = DIRS4.iter().enumerate().filter(|(_, d)| {
                let q = p.step(**d);
                // Roads run off the edge of the map.
                m.is_road(q) || (p == m.land_entry && !m.inside(q))
            });
            let links = links.fold(0, |b, (i, _)| b | 1 << i);
            let phase = (p.y.rem_euclid(2) * 2 + p.x.rem_euclid(2)) as usize;
            let (x, y) = eye.at(p);
            // A pleasant street earns its paving, as in the old games.
            let set = if self.world.desire[m.i(p)] >= 6 { &t.paved } else { &t.road };
            list.sprite(set[links][phase], x, y, WHITE);
        }
    }

    pub(super) fn tree(&self, p: Pos) -> String {
        let r = mixed(p.x as i32, p.y as i32, 1);
        // Cedars on high ground, palms by the shore, olives and cypresses between.
        let m = &self.world.map;
        let near = |t: Terrain| area(m, p, 1, 4).any(|q| m.terrain[m.i(q)] == t);
        let i = if near(Terrain::Rock) {
            [0, 1, 2, 0, 1, 2, 7][r as usize % 7]
        } else if near(Terrain::Sand) {
            5 + r % 2
        } else {
            [0, 3, 1, 4, 7, 2, 3, 8][r as usize % 8]
        };
        format!("tree/{i}")
    }

    /// The corner of the great rock that covers this tile, where there is one:
    /// four tiles of open rock with nothing on them.
    pub(super) fn great(&self, p: Pos) -> Option<Pos> {
        let m = &self.world.map;
        let at = pos(p.x & !1, p.y & !1);
        let open = |q: Pos| {
            let i = m.i(q);
            m.terrain[i] == Terrain::Rock && m.ore[i].is_none() && m.building[i].is_none() && !m.tree[i]
        };
        let inside = m.inside(pos(at.x + 1, at.y + 1));
        (inside && mixed(at.x as i32, at.y as i32, 12) % 5 < 3 && footprint(at, 2).all(open)).then_some(at)
    }

    pub(super) fn rock(&self, p: Pos) -> String {
        let r = mixed(p.x as i32, p.y as i32, 2);
        match self.world.map.ore[self.world.map.i(p)] {
            Some(g) => format!("ore/{}/{}", format!("{g:?}").to_lowercase(), r % 10),
            None if self.great(p).is_some() => format!("rock/great/{}", r % 10),
            None => {
                // Low at the edge of a crag and high in its heart.
                let m = &self.world.map;
                let bare = |far: i32| area(m, p, 1, far).any(|q| m.terrain[m.i(q)] != Terrain::Rock);
                match () {
                    _ if bare(1) => format!("rock/low/{}", r % 15),
                    _ if bare(2) || !r.is_multiple_of(4) => format!("rock/mid/{}", r / 4 % 15),
                    _ => format!("rock/peak/{}", r / 4 % 10),
                }
            }
        }
    }

    /// Shading that belongs under the buildings.
    pub(super) fn under(&self, list: &mut DrawList, a: &Assets, tiles: impl Iterator<Item = Pos>) {
        let w = self.world;
        let blank = a.tiles[self.cam.zoom].blank;
        let eye = self.cam.eye(list.size);
        let mut paint = |p: Pos, c: Rgba| {
            let (x, y) = eye.at(p);
            list.sprite(blank, x, y, c);
        };
        for p in tiles {
            let i = w.map.i(p);
            match self.overlay {
                Overlay::Water if w.wells[i] => paint(p, [70, 140, 230, 120]),
                Overlay::Faith if w.shrines[i] => paint(p, [180, 110, 220, 110]),
                Overlay::Beauty => {
                    let d = w.desire[i] as i32;
                    if d != 0 && !w.map.terrain[i].is_water() {
                        let ([r, g, b], a) = match (d > 0, self.safe) {
                            (true, true) => ([40, 110, 220], (50 + d * 8).min(190)),
                            (true, false) => ([90, 200, 80], (50 + d * 8).min(190)),
                            (false, true) => ([240, 120, 10], (50 - d * 14).min(200)),
                            (false, false) => ([225, 70, 40], (50 - d * 14).min(200)),
                        };
                        paint(p, [r, g, b, a as u8]);
                    }
                }
                Overlay::Stench if w.stench[i] > 0 => {
                    paint(p, [120, 92, 30, (50 + w.stench[i] as i32 * 14).min(200) as u8])
                }
                _ => {}
            }
        }
        for p in &self.marks.area {
            paint(*p, [90, 180, 240, 90]);
        }
        for (n, route) in self.marks.patrols.iter().enumerate() {
            for p in route {
                paint(*p, [[250, 210, 70, 110], [90, 190, 250, 90], [240, 130, 200, 80], [160, 230, 110, 70]][n % 4]);
            }
        }
        if let Some(p) = self.marks.hover.filter(|p| w.map.inside(*p)) {
            paint(p, [255, 255, 255, 90]);
        }
        if let Some(b) = self.marks.selected.and_then(|id| w.buildings.get(id)) {
            for p in area(&w.map, b.at, b.size, 0) {
                paint(p, [255, 225, 90, 220]);
            }
        }
    }
}
