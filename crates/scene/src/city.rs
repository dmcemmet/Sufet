//! The isometric city view.
use crate::*;
use sim::*;

/// What the ground shows besides itself.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Overlay {
    #[default]
    None,
    Water,
    Food,
    Beauty,
    Stench,
    Culture,
    Fire,
    Damage,
    Crime,
    Health,
    Faith,
    Mood,
    Tax,
    Workers,
    Problems,
}
impl Overlay {
    pub const ALL: [Overlay; 15] = [
        Overlay::None,
        Overlay::Water,
        Overlay::Food,
        Overlay::Beauty,
        Overlay::Stench,
        Overlay::Culture,
        Overlay::Fire,
        Overlay::Damage,
        Overlay::Crime,
        Overlay::Health,
        Overlay::Faith,
        Overlay::Mood,
        Overlay::Tax,
        Overlay::Workers,
        Overlay::Problems,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Overlay::None => "City",
            Overlay::Water => "Water",
            Overlay::Food => "Food",
            Overlay::Beauty => "Desirability",
            Overlay::Stench => "Stench",
            Overlay::Culture => "Culture",
            Overlay::Fire => "Fire risk",
            Overlay::Damage => "Collapse risk",
            Overlay::Crime => "Crime",
            Overlay::Health => "Fever",
            Overlay::Faith => "Faith",
            Overlay::Mood => "Mood",
            Overlay::Tax => "Tax collection",
            Overlay::Workers => "Workers",
            Overlay::Problems => "Problems",
        }
    }
    /// What tall and coloured columns mean.
    pub fn legend(self, safe: bool) -> &'static str {
        match self {
            Overlay::Food if safe => "Columns show food in the larder. Orange is hungry.",
            Overlay::Beauty if safe => "Blue ground is pleasant; orange ground is not.",
            Overlay::Mood if safe => "Blue households are content; orange ones are angry.",
            Overlay::None => "The city as it is.",
            Overlay::Water => "Blue ground is near a well. Damp grass hides groundwater. Columns: sweet water.",
            Overlay::Food => "Columns show food in the larder. Red is hungry.",
            Overlay::Beauty => "Green ground is pleasant; red ground is not.",
            Overlay::Stench => "Brown air stinks. The wind carries it from dyeworks, smelters and murex landings.",
            Overlay::Culture => "Columns: how many of the four kinds of culture have visited.",
            Overlay::Fire => "Taller columns are nearer to catching fire.",
            Overlay::Damage => "Taller columns are nearer to collapse.",
            Overlay::Crime => "Taller columns are nearer to theft.",
            Overlay::Health => "Taller columns are nearer to fever.",
            Overlay::Faith => "Shaded ground is near a shrine. Columns: visits by a priestess.",
            Overlay::Mood => "Green households are content; red ones are angry.",
            Overlay::Tax => "Columns show tax waiting for the clerk.",
            Overlay::Workers => "Columns show the share of posts filled.",
            Overlay::Problems => "Only buildings with something wrong.",
        }
    }
}

/// Where the view looks. Coordinates are pixels at the largest zoom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub x: f64,
    pub y: f64,
    /// 0, 1 or 2 for tiles 32, 64 or 128 pixels wide.
    pub zoom: usize,
}
impl Camera {
    pub fn at(p: Pos, zoom: usize) -> Camera {
        Camera { x: (p.x - p.y) as f64 * 64.0, y: (p.x + p.y + 1) as f64 * 32.0, zoom }
    }
    pub fn tile_width(&self) -> i32 {
        32 << self.zoom
    }
    fn k(&self) -> f64 {
        self.tile_width() as f64 / 128.0
    }
    /// Screen position of the map's origin.
    fn origin(&self, size: (i32, i32)) -> (i32, i32) {
        (
            (size.0 as f64 / 2.0 - self.x * self.k()).round() as i32,
            (size.1 as f64 / 2.0 - self.y * self.k()).round() as i32,
        )
    }
    /// Screen position of a point on the ground, in tiles.
    pub fn project(&self, size: (i32, i32), x: f32, y: f32) -> (i32, i32) {
        let (ox, oy) = self.origin(size);
        let t = self.tile_width() as f32;
        (ox + ((x - y) * t / 2.0).round() as i32, oy + ((x + y) * t / 4.0).round() as i32)
    }
    /// The same for tiles, of which a frame needs tens of thousands.
    fn eye(&self, size: (i32, i32)) -> Eye {
        Eye { origin: self.origin(size), half: self.tile_width() / 2 }
    }
    /// The tile under a screen position.
    pub fn pick(&self, size: (i32, i32), sx: i32, sy: i32) -> Pos {
        let (ox, oy) = self.origin(size);
        let t = self.tile_width() as f64;
        let (a, b) = ((sx - ox) as f64 / (t / 2.0), (sy - oy) as f64 / (t / 4.0));
        pos(((a + b) / 2.0).floor() as i16, ((b - a) / 2.0).floor() as i16)
    }
    pub fn pan(&mut self, m: &TileMap, dx: f64, dy: f64) {
        self.x += dx / self.k();
        self.y += dy / self.k();
        // Keep the centre of the view on the map.
        let (u, v) = (self.x / 64.0, self.y / 32.0);
        let (x, y) = (((u + v) / 2.0).clamp(0.0, m.w as f64), ((v - u) / 2.0).clamp(0.0, m.h as f64));
        (self.x, self.y) = ((x - y) * 64.0, (x + y) * 32.0);
    }
}

/// Where a camera sees each tile, in whole numbers.
#[derive(Clone, Copy)]
struct Eye {
    origin: (i32, i32),
    /// Half a tile's width.
    half: i32,
}
impl Eye {
    fn at(&self, p: Pos) -> (i32, i32) {
        let (x, y) = (p.x as i32, p.y as i32);
        (self.origin.0 + (x - y) * self.half, self.origin.1 + (x + y) * self.half / 2)
    }
}

/// What is about to be placed: its name, its size, and where, with whether
/// each piece can go there.
pub type Ghost = (String, i16, Vec<(Pos, bool)>);

/// Things drawn on top of the city: a placement, a selection, a patrol.
#[derive(Default)]
pub struct Marks {
    /// Building or tool to place, its pieces, and whether each fits.
    pub ghost: Option<Ghost>,
    pub selected: Option<Id>,
    pub walker: Option<Id>,
    pub hover: Option<Pos>,
    pub patrols: Vec<Vec<Pos>>,
    /// Tiles to shade: a well's circle, a cistern's catchment.
    pub area: Vec<Pos>,
}

pub struct View<'a> {
    pub world: &'a World,
    pub defs: &'a Defs,
    pub cam: Camera,
    pub overlay: Overlay,
    /// Seconds of real time, for water, fire and smoke.
    pub time: f32,
    /// How far the clock is between two ticks, 0 to 1.
    pub between: f32,
    pub marks: &'a Marks,
    /// Off for tests that compare pictures of calm weather.
    pub weather: bool,
    /// Good and bad in blue and orange, for those who cannot tell green from red.
    pub safe: bool,
}

fn mixed(a: i32, b: i32, c: i32) -> u32 {
    let mut h = (a as u32).wrapping_mul(0x9E37_79B1)
        ^ (b as u32).wrapping_mul(0x85EB_CA77)
        ^ (c as u32).wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h ^ (h >> 13)
}
/// Green through yellow to red as risk rises from 0 to 100, or blue through a
/// pale grey to orange. Those also differ in brightness.
fn heat(v: i32, safe: bool) -> Rgba {
    let v = v.clamp(0, 100);
    if safe {
        let (a, b, t) =
            if v < 50 { ([38, 96, 190], [226, 222, 206], v) } else { ([226, 222, 206], [226, 98, 12], v - 50) };
        let mix = |i: usize| (a[i] + (b[i] - a[i]) * t / 50) as u8;
        return [mix(0), mix(1), mix(2), 255];
    }
    if v < 50 { [(90 + v * 3) as u8, 180, 70, 255] } else { [235, (180 - (v - 50) * 3) as u8, 55, 255] }
}

/// Trees, lamps and small sphinxes take turns along an avenue.
fn lining(p: Pos) -> String {
    format!("avenue/{}", [0, 1, 2, 3][(p.x + p.y).rem_euclid(4) as usize])
}

/// A drawable thing, sorted back to front.
enum Thing {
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
    Extra(crate::company::Extra),
    Ghost {
        at: Pos,
        ok: bool,
    },
}

impl View<'_> {
    fn weather_is_wet(&self) -> bool {
        // Showers pass over in spells of three days.
        self.world.storm()
            || self.world.date().is_rainy() && !mixed((self.world.day() / 3) as i32, 5, 5).is_multiple_of(3)
    }

    pub fn draw(&self, list: &mut DrawList, a: &Assets) {
        let size = list.size;
        list.fill(rect(0, 0, size.0, size.1), [16, 34, 46, 255]);
        let z = self.cam.zoom;
        let t = self.cam.tile_width();
        let m = &self.world.map;
        let corners = [(0, 0), (size.0, 0), (0, size.1), (size.0, size.1)].map(|(x, y)| self.cam.pick(size, x, y));
        let x0 = corners.iter().map(|p| p.x).min().unwrap().max(0) - 1;
        let x1 = corners.iter().map(|p| p.x).max().unwrap().min(m.w - 1) + 2;
        let y0 = corners.iter().map(|p| p.y).min().unwrap().max(0) - 1;
        let y1 = corners.iter().map(|p| p.y).max().unwrap().min(m.h - 1) + 2;
        // Tall things below the screen still reach into it.
        let reach = 4 * t;
        let eye = self.cam.eye(size);
        let shown = |p: Pos, below: i32| {
            let (x, y) = eye.at(p);
            x > -t * 2 && x < size.0 + t * 2 && y > -t * 2 && y < size.1 + below
        };
        let tiles = || (y0.max(0)..y1.min(m.h)).flat_map(move |y| (x0.max(0)..x1.min(m.w)).map(move |x| pos(x, y)));

        self.ground(list, a, (x0, y0, x1, y1), &|p| shown(p, t));
        self.roads(list, a, tiles().filter(|p| shown(*p, t)));

        // Collect what stands on the ground.
        let mut things: Vec<(i32, u32, Thing)> = vec![];
        let mut shadows: Vec<(Sprite, Pos)> = vec![];
        let ghosted: Vec<Pos> = match &self.marks.ghost {
            Some((_, s, pieces)) => pieces.iter().flat_map(|(at, _)| footprint(*at, *s)).collect(),
            None => vec![],
        };
        for p in tiles().filter(|p| shown(*p, reach)) {
            let i = m.i(p);
            let key = (p.x + p.y) as i32 * 16;
            let mut put = |after: i32, name: &str, shaded: bool| {
                if let Some((s, shadow)) = a.shaded(z, name) {
                    things.push((key + after, 0, Thing::Still(p, s)));
                    shadows.extend(shadow.filter(|_| shaded).map(|s| (s, p)));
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
                put(0, &format!("tuft/{}", if dry { 5 } else { r % 5 }), false);
            }
            if m.avenue[i] {
                put(0, &lining(p), true);
            }
        }
        for (id, b) in self.world.buildings.iter() {
            let n = b.size as i32;
            if !shown(b.at, reach) && !shown(pos(b.at.x + b.size, b.at.y + b.size), reach) {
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
                    list.sprite(s, x, y, WHITE);
                }
                things.push(((b.at.x + b.at.y + b.size - 1) as i32 * 16 + 1, id.idx, Thing::Altar(id)));
                shadows.extend(a.shaded(z, "altar/0").and_then(|s| s.1).map(|s| (s, self.middle(id))));
                continue;
            }
            // A wide building is cut into half-tile strips, each sorted by the
            // tile in front of it, so walkers pass behind and before correctly.
            let (bx, by) = (b.at.x as i32, b.at.y as i32);
            if let Some((height, color)) = column {
                let depth = bx + by + 2 * n - 2;
                things.push((depth * 16 + 1, id.idx, Thing::Column { id, height, color }));
                continue;
            }
            let Some((sprite, _)) = picture else { continue };
            let tint = if b.burning > 0 { [120, 92, 84, 255] } else { WHITE };
            for h in 0..2 * n {
                let depth = if h < n { bx + h + by + n - 1 } else { bx + n - 1 + by + n - 1 - (h - n) };
                let from = if h == 0 { -99 } else { h - n };
                let to = if h == 2 * n - 1 { 99 } else { h - n + 1 };
                things.push((
                    depth * 16 + 1,
                    id.idx,
                    Thing::Strip { at: b.at, sprite, from, to, tint, last: (h == n).then_some(id) },
                ));
            }
            if z > 0 {
                // On the floor of the building: in front of all of it.
                let front = (bx + by + 2 * n - 2) * 16 + 2;
                things.extend(self.show(b).into_iter().map(|e| (front, id.idx, Thing::Extra(e))));
            }
        }
        for (id, w) in self.world.walkers.iter() {
            let (x, y, _) = self.position(w);
            if shown(pos(x as i16, y as i16), reach) {
                things.push((((x + y) * 16.0) as i32 + 2, id.idx, Thing::Walker(id)));
                for e in self.company(w) {
                    things.push((((e.x + e.y) * 16.0) as i32 + 2, id.idx, Thing::Extra(e)));
                }
            }
        }
        for (s, p) in shadows {
            let (x, y) = eye.at(p);
            list.sprite(s, x, y, WHITE);
        }
        self.under(list, a, tiles().filter(|p| shown(*p, t)));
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
                    things.push((key, u32::MAX, Thing::Ghost { at: *at, ok: *ok }));
                }
            }
        }
        // The number of each keeps equals in the order they were found.
        let mut order: Vec<(i32, u32, u32)> = things.iter().enumerate().map(|(i, t)| (t.0, t.1, i as u32)).collect();
        order.sort_unstable();
        for (_, _, i) in order {
            self.thing(list, a, &things[i as usize].2);
        }
        self.over(list, a);
        if self.weather && self.weather_is_wet() {
            // A storm is darker, and drives twice the rain before it at a slant.
            let storm = self.world.storm();
            list.fill(rect(0, 0, size.0, size.1), if storm { [26, 36, 60, 92] } else { [40, 56, 84, 44] });
            for i in 0..size.0 * size.1 / if storm { 4500 } else { 9000 } {
                let r = mixed(i, 1, 2);
                let speed = 900.0 + (r % 400) as f32;
                let y = ((r / 7 % 4096) as f32 + self.time * speed) % (size.1 + 60) as f32 - 30.0;
                let x = (r / 3 % size.0 as u32) as i32;
                let (long, rain) = (10 + (r % 9) as i32, [205, 225, 240, 105]);
                if storm {
                    let x = (x - y as i32 / 3).rem_euclid(size.0);
                    (0..4).for_each(|k| list.fill(rect(x - k, y as i32 + k * long / 4, 1, long / 4 + 1), rain));
                } else {
                    list.fill(rect(x, y as i32, 1, long), rain);
                }
            }
        }
    }

    fn ground(&self, list: &mut DrawList, a: &Assets, r: (i16, i16, i16, i16), shown: &dyn Fn(Pos) -> bool) {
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
        // Grass is greenest at the end of the rains and palest before them.
        let dry = [0, 0, 0, 1, 3, 5, 7, 8, 8, 6, 3, 1][self.world.date().month as usize];
        let grass = [255, 255 - dry * 2, 255 - dry * 5, 255];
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
                        list.masked(t.ground[0][phase], t.mask[land][phase], SURF + wave, sx, sy, [255, 255, 255, 220]);
                    }
                }
                for (i, (kind, b)) in layers.iter().enumerate().skip(full.unwrap_or(0)) {
                    let s = t.ground[*kind][phase];
                    let tint = if (1..=3).contains(kind) { grass } else { WHITE };
                    if Some(i) == full {
                        list.sprite(s, sx, sy, tint);
                    } else if *b > 0 && *b < 15 {
                        list.masked(s, t.mask[*b][phase], CUT, sx, sy, tint);
                    }
                }
            }
        }
    }

    fn roads(&self, list: &mut DrawList, a: &Assets, tiles: impl Iterator<Item = Pos>) {
        let m = &self.world.map;
        let t = &a.tiles[self.cam.zoom];
        let eye = self.cam.eye(list.size);
        for p in tiles.filter(|p| m.is_road(*p)) {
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

    fn middle(&self, id: Id) -> Pos {
        let b = self.world.buildings.get(id).unwrap();
        pos(b.at.x + b.size / 2, b.at.y + b.size / 2)
    }
    fn tree(&self, p: Pos) -> String {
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
    fn great(&self, p: Pos) -> Option<Pos> {
        let m = &self.world.map;
        let at = pos(p.x & !1, p.y & !1);
        let open = |q: Pos| {
            let i = m.i(q);
            m.terrain[i] == Terrain::Rock && m.ore[i].is_none() && m.building[i].is_none() && !m.tree[i]
        };
        let inside = m.inside(pos(at.x + 1, at.y + 1));
        (inside && mixed(at.x as i32, at.y as i32, 12) % 5 < 3 && footprint(at, 2).all(open)).then_some(at)
    }
    fn rock(&self, p: Pos) -> String {
        let r = mixed(p.x as i32, p.y as i32, 2);
        match self.world.map.ore[self.world.map.i(p)] {
            Some(g) => format!("ore/{}/{}", format!("{g:?}").to_lowercase(), r % 3),
            None if self.great(p).is_some() => format!("rock/great/{}", r % 6),
            None => {
                // Low at the edge of a crag and high in its heart.
                let m = &self.world.map;
                let bare = |far: i32| area(m, p, 1, far).any(|q| m.terrain[m.i(q)] != Terrain::Rock);
                match () {
                    _ if bare(1) => format!("rock/low/{}", r % 9),
                    _ if bare(2) || !r.is_multiple_of(4) => format!("rock/mid/{}", r / 3 % 9),
                    _ => format!("rock/peak/{}", r / 3 % 5),
                }
            }
        }
    }

    /// Which picture shows a building in its present state.
    pub fn picture(&self, b: &Building) -> String {
        let d = self.defs.b(b.def);
        let r = mixed(b.at.x as i32, b.at.y as i32, 4) as usize;
        let third = |have: i32, full: i32| if have <= 0 { 0 } else { (1 + have * 3 / (full + 1)).min(3) };
        let stage = match &d.kind {
            Kind::House => {
                let h = b.house.as_ref().unwrap();
                if h.people == 0 && d.elite {
                    return "great_house/0".into();
                }
                let t = if h.people > 0 { h.tier as usize + 1 } else { 0 };
                return format!("house/{t}/{}", r % 2);
            }
            Kind::Cistern { capacity, .. } => third(b.water, *capacity),
            Kind::Store { food: true, capacity } => third(b.stock.iter().sum(), *capacity),
            Kind::Store { .. } => b.stock.iter().map(|n| (n + BAY - 1) / BAY).sum::<i32>().min(8),
            Kind::Producer { .. } if d.id == "barley_farm" => {
                if b.workers == 0 {
                    0
                } else {
                    [2, 2, 3, 4, 4, 0, 0, 0, 0, 0, 1, 1][self.world.date().month as usize]
                }
            }
            Kind::Monument { .. } => b.stage as i32,
            _ if d.id == "garden" || d.id == "palms" => (r % 3) as i32,
            _ if d.id == "paving" => r.is_multiple_of(4) as i32,
            _ => 0,
        };
        format!("{}/{stage}", d.id)
    }

    /// In an overlay, the height (0 to 100) and colour that replace a building.
    /// `None` draws the building itself.
    fn columns(&self, b: &Building) -> Option<(i32, Rgba)> {
        let d = self.defs.b(b.def);
        let h = b.house.as_ref().filter(|h| h.people > 0);
        let heat = |v: i32| heat(v, self.safe);
        let good = |v: i32| heat(100 - v);
        let risk = |v: i32| Some((v * 100 / RISK_FULL, heat(v * 100 / RISK_FULL)));
        let service = |s: Service| h.map(|h| h.services[s.i()] as i32 * 100 / self.defs.rules.service_days as i32);
        let flat = Some((0, [200, 188, 160, 255]));
        let keep = |yes: bool| if yes { None } else { flat };
        match self.overlay {
            Overlay::None => None,
            Overlay::Water => match service(Service::Sweet) {
                Some(v) => Some((v, [80, 170, 230, 255])),
                None => keep(d.category == Category::Water),
            },
            Overlay::Food => match h {
                Some(h) => {
                    let have: i32 = Good::ALL.iter().filter(|g| g.is_food()).map(|g| h.stock[g.i()]).sum();
                    let v = (have * 100 / h.people.max(1)).min(100);
                    Some(if h.hungry { (20, heat(100)) } else { (v, good(v)) })
                }
                None => keep(d.category == Category::Food || d.id == "granary" || d.id == "bazaar"),
            },
            Overlay::Beauty => keep(d.category == Category::Beauty || d.category == Category::Faith),
            Overlay::Stench => keep(d.stench > 0),
            Overlay::Culture => match h {
                Some(h) => Some((h.culture() as i32 * 25, [190, 120, 70, 255])),
                None => keep(d.category == Category::Culture),
            },
            Overlay::Fire => {
                if matches!(d.kind, Kind::Watch { .. }) {
                    None
                } else {
                    risk(b.fire)
                }
            }
            Overlay::Damage => {
                if matches!(d.kind, Kind::Mason { .. }) {
                    None
                } else {
                    risk(b.damage)
                }
            }
            Overlay::Crime => match h {
                Some(h) => risk(h.crime),
                None => keep(matches!(d.kind, Kind::Watch { .. })),
            },
            Overlay::Health => match h {
                Some(h) => risk(h.sickness),
                None => keep(d.id == "healer"),
            },
            Overlay::Faith => match service(Service::Faith) {
                Some(v) => Some((v, [200, 150, 225, 255])),
                None => keep(d.category == Category::Faith),
            },
            Overlay::Mood => match h {
                Some(h) => Some(((h.mood + 100) / 2, good((h.mood + 50).clamp(0, 100)))),
                None => flat,
            },
            Overlay::Tax => match h {
                Some(h) => Some(((h.tax_due / 20).min(100), [240, 200, 80, 255])),
                None => keep(matches!(d.kind, Kind::Tax { .. })),
            },
            Overlay::Workers => {
                if d.workers == 0 {
                    return flat;
                }
                let v = b.workers * 100 / d.workers;
                Some((v, good(v)))
            }
            Overlay::Problems => {
                let id = self.world.map.building_at(b.at)?;
                keep(self.world.explain(self.defs, id).iter().any(Reason::is_problem))
            }
        }
    }

    /// Shading that belongs under the buildings.
    fn under(&self, list: &mut DrawList, a: &Assets, tiles: impl Iterator<Item = Pos>) {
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
                        paint(
                            p,
                            if d > 0 {
                                {
                                    let [r, g, b] = if self.safe { [40, 110, 220] } else { [90, 200, 80] };
                                    [r, g, b, (50 + d * 8).min(190) as u8]
                                }
                            } else {
                                {
                                    let [r, g, b] = if self.safe { [240, 120, 10] } else { [225, 70, 40] };
                                    [r, g, b, (50 - d * 14).min(200) as u8]
                                }
                            },
                        );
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
                paint(p, [255, 235, 130, 150]);
            }
        }
    }

    /// Ground position in tiles and stride, between ticks.
    pub fn position(&self, w: &Walker) -> (f32, f32, f32) {
        let moving = w.next != w.tile && w.wait == 0;
        let f = if moving { ((w.prog as f32 + self.between) / w.ticks_per_tile() as f32).min(1.0) } else { 0.0 };
        // People keep a little apart rather than walking through each other.
        let side = if w.kind.is_vessel() { 0.0 } else { (w.name % 5) as f32 * 0.07 - 0.14 };
        let l = |a: i16, b: i16| a as f32 + (b - a) as f32 * f;
        (l(w.tile.x, w.next.x) + side, l(w.tile.y, w.next.y) - side, f)
    }

    fn thing(&self, list: &mut DrawList, a: &Assets, t: &Thing) {
        let z = self.cam.zoom;
        let size = list.size;
        let eye = self.cam.eye(size);
        let tile = |p: Pos| eye.at(p);
        let half = self.cam.tile_width() / 2;
        let plain = |list: &mut DrawList, name: &str, p: Pos| {
            let (x, y) = tile(p);
            if let Some(s) = a.sprite(z, name) {
                list.sprite(s, x, y, WHITE);
            }
        };
        match t {
            Thing::Still(p, s) => {
                let (x, y) = tile(*p);
                list.sprite(*s, x, y, WHITE);
            }
            Thing::Altar(id) => {
                let b = self.world.buildings.get(*id).unwrap();
                if self.columns(b).is_none() {
                    plain(list, "altar/0", self.middle(*id));
                    self.trimmings(list, a, b);
                }
            }
            Thing::Ghost { at, ok } => {
                let Some((kind, ..)) = &self.marks.ghost else { return };
                let name = if kind == "house" {
                    "house/0/0".into()
                } else if kind == "barley_farm" {
                    "barley_farm/2".into()
                } else {
                    format!("{kind}/0")
                };
                if let Some(s) = a.sprite(z, &name) {
                    let (x, y) = tile(*at);
                    list.sprite(s, x, y, if *ok { [205, 255, 205, 205] } else { [255, 110, 90, 170] });
                }
            }
            Thing::Strip { at, sprite, from, to, tint, last } => {
                let (x, y) = tile(*at);
                list.strip(*sprite, x, y, x + from * half, x + to * half, *tint);
                if let Some(b) = last.and_then(|id| self.world.buildings.get(id)) {
                    self.trimmings(list, a, b);
                }
            }
            Thing::Column { id, height, color } => {
                self.column(list, a, self.world.buildings.get(*id).unwrap(), *height, *color)
            }
            Thing::Extra(e) => self.extra(list, a, e),
            Thing::Walker(id) => self.walker(list, a, self.world.walkers.get(*id).unwrap()),
        }
    }

    fn column(&self, list: &mut DrawList, a: &Assets, b: &Building, height: i32, c: Rgba) {
        let blank = a.tiles[self.cam.zoom].blank;
        for p in footprint(b.at, b.size) {
            let (x, y) = self.cam.project(list.size, p.x as f32, p.y as f32);
            list.sprite(blank, x, y, [c[0] / 2 + 60, c[1] / 2 + 60, c[2] / 2 + 50, 255]);
        }
        if height <= 0 {
            return;
        }
        let k = self.cam.tile_width();
        let m = b.size as f32 / 2.0;
        let (x, y) = self.cam.project(list.size, b.at.x as f32 + m, b.at.y as f32 + m);
        let (w, h) = (k / 5, height * k * 9 / 1000 + k / 16);
        // Two faces, lit as the buildings are, and a cap.
        let dark = [c[0] / 5 * 3, c[1] / 5 * 3, c[2] / 5 * 3, 255];
        for i in 0..w {
            let foot = y + k / 8 - (i - w).abs().min(w) / 2;
            list.fill(rect(x - w + i, foot - h, 1, h), c);
            let foot = y + k / 8 - i / 2;
            list.fill(rect(x + i, foot - h, 1, h), dark);
            let light = [c[0].saturating_add(30), c[1].saturating_add(30), c[2].saturating_add(30), 255];
            let top = y + k / 8 - h;
            list.fill(rect(x - w + i, top - (w - i) / 2 - i / 2, 1, i / 2 * 2 + 1 - i / 2), light);
            list.fill(rect(x + i, top - w / 2, 1, (w - i) / 2 + 1), light);
        }
    }

    /// Fire, smoke and warning signs.
    fn trimmings(&self, list: &mut DrawList, a: &Assets, b: &Building) {
        let z = self.cam.zoom;
        let k = self.cam.tile_width();
        let seed = mixed(b.at.x as i32, b.at.y as i32, 7);
        let size = list.size;
        let puff = |list: &mut DrawList, x: f32, y: f32, up: i32, n: u32| {
            for i in 0..n {
                let t = (self.time * 0.32 + i as f32 / n as f32 + (seed % 100) as f32 * 0.01).fract();
                if let Some(s) = a.sprite(z, &format!("smoke/{}", ((t * 8.0) as usize).min(7))) {
                    let (px, py) = self.cam.project(size, x, y);
                    list.sprite(s, px + (t * k as f32 * 0.35) as i32, py - up - (t * k as f32 * 0.8) as i32, WHITE);
                }
            }
        };
        let d = self.defs.b(b.def);
        if b.burning > 0 {
            puff(list, b.at.x as f32 + b.size as f32 / 2.0, b.at.y as f32 + b.size as f32 / 2.0, k / 2, 5);
            for (i, p) in footprint(b.at, b.size).enumerate() {
                let f = ((self.time * 10.0) as usize + i * 3 + seed as usize) % 8;
                if let Some(s) = a.sprite(z, &format!("flame/{f}")) {
                    let (x, y) = self.cam.project(size, p.x as f32 + 0.5, p.y as f32 + 0.5);
                    list.sprite(s, x, y - k / 8, WHITE);
                }
            }
        } else if b.workers > 0 {
            // Chimneys: where they stand, how high, and how many puffs.
            let at = match d.id.as_str() {
                "potter" => Some((1.52, 0.55, 2, 4)),
                "foundry" | "bloomery" => Some((1.45, 0.5, 5, 6)),
                "bronzesmith" | "blacksmith" | "mint" => Some((1.45, 0.45, 3, 3)),
                _ => None,
            };
            if let Some((x, y, up, n)) = at {
                puff(list, b.at.x as f32 + x, b.at.y as f32 + y, k * up / 5, n);
            }
        }
        // An arrow on its way from a tower.
        if let Some(p) = b.aim.filter(|_| z > 0) {
            let m = b.size as f32 / 2.0;
            let t = (self.time * 2.4).fract();
            let (x, y) = (b.at.x as f32 + m, b.at.y as f32 + m);
            self.arrow(list, (x, y, k), (p.x as f32 + 0.5, p.y as f32 + 0.5, k / 4), t);
        }
        let cut_off = if b.house.is_some() {
            b.door.is_none()
        } else {
            self.world.posts(self.defs, b) > 0 && (b.door.is_none() || !b.linked)
        };
        if cut_off
            && z > 0
            && let Some(s) = a.sprite(z, "sign/warn")
        {
            let m = b.size as f32 / 2.0;
            let (x, y) = self.cam.project(size, b.at.x as f32 + m, b.at.y as f32 + m);
            let bob = ((self.time * 3.0).sin() * 3.0) as i32;
            list.sprite(s, x - s.w as i32 / 2, y - k - bob, WHITE);
        }
    }

    /// A streak in flight between two points, each with its height in pixels.
    fn arrow(&self, list: &mut DrawList, a: (f32, f32, i32), b: (f32, f32, i32), t: f32) {
        for i in 0..5 {
            let t = (t + i as f32 * 0.012).min(1.0);
            let (x, y) = self.cam.project(list.size, a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            let up = a.2 as f32 + (b.2 - a.2) as f32 * t + (t * std::f32::consts::PI).sin() * 14.0;
            list.fill(rect(x, y - up as i32, 2, 2), [60, 40, 26, 255]);
        }
    }

    fn walker(&self, list: &mut DrawList, a: &Assets, w: &Walker) {
        let z = self.cam.zoom;
        let (fx, fy, f) = self.position(w);
        let (x, y) = self.cam.project(list.size, fx, fy);
        let d = w.facing as usize % 8;
        let mut step = (f * 8.0) as usize % 8;
        if let Some(p) = w.aim {
            // Fighting: feet and arms work while the man stands his ground.
            step = (self.time * 9.0 + w.name as f32) as usize % 8;
            if w.kind == WalkerKind::Archer && z > 0 {
                let up = self.cam.tile_width() / 4;
                let t = (self.time * 1.6 + w.name as f32 * 0.37).fract();
                self.arrow(list, (fx + 0.5, fy + 0.5, up), (p.x as f32 + 0.5, p.y as f32 + 0.5, up), t);
            }
        }
        let mut put = |name: String, bob: i32| {
            let Some((s, shadow)) = a.shaded(z, &name) else { return };
            if let Some(shadow) = shadow {
                list.sprite(shadow, x, y, if w.kind.is_vessel() { [255, 255, 255, 150] } else { WHITE });
            }
            list.sprite(s, x, y + bob, WHITE);
        };
        let kind = match w.kind {
            _ if w.kind.is_vessel() => {
                let hull = match w.kind {
                    WalkerKind::FishingBoat | WalkerKind::WaterBoat => "boat",
                    WalkerKind::OwnShip => "own",
                    WalkerKind::Galley => "galley",
                    WalkerKind::FoeShip => "foe",
                    _ => "ship",
                };
                let sail = if w.next != w.tile && w.wait == 0 { "sail" } else { "moored" };
                let bob = ((self.time * 1.6 + w.name as f32).sin() * (z as f32 + 1.0) * 0.8).round() as i32;
                return put(format!("{hull}/{sail}/{d}"), bob);
            }
            // Soldiers from abroad wear what their people wear.
            WalkerKind::Spearman | WalkerKind::Raider if w.partner.is_some() => {
                &self.defs.partners[w.partner.unwrap() as usize].dress
            }
            WalkerKind::Settler => "settler",
            WalkerKind::Citizen => match w.job {
                Job::Errand { to, laden: true, .. } => {
                    let stall = |b: &Building| matches!(self.defs.b(b.def).kind, Kind::Bazaar { .. });
                    if self.world.buildings.get(to).is_some_and(stall) { "basket_woman" } else { "jar_woman" }
                }
                Job::Errand { .. } => ["citizen", "townsman", "matron"][w.name as usize % 3],
                _ => ["citizen", "townsman", "basket_woman"][w.name as usize % 3],
            },
            WalkerKind::BasketBoy => "basket_boy",
            WalkerKind::Homeless => "homeless",
            WalkerKind::Emigrant => "emigrant",
            WalkerKind::WaterCarrier => "water_carrier",
            WalkerKind::Priest => "priest",
            WalkerKind::Healer => "healer",
            WalkerKind::Musician => "musician",
            WalkerKind::Watchman => "watchman",
            WalkerKind::Mason => "mason",
            WalkerKind::TaxClerk => "tax_clerk",
            WalkerKind::Seller => "seller",
            WalkerKind::Buyer | WalkerKind::Caravan => "buyer",
            WalkerKind::Scribe => "scribe",
            WalkerKind::Athlete => "athlete",
            WalkerKind::Host => "host",
            WalkerKind::Spearman => "spearman",
            WalkerKind::Archer => "archer",
            WalkerKind::Raider => "raider",
            WalkerKind::Woodcutter => "woodcutter",
            WalkerKind::Cart | WalkerKind::Porter => "cart",
            WalkerKind::Thief => "thief",
            WalkerKind::FishingBoat
            | WalkerKind::WaterBoat
            | WalkerKind::Merchantman
            | WalkerKind::OwnShip
            | WalkerKind::Galley
            | WalkerKind::FoeShip => unreachable!("vessels are drawn above"),
        };
        let over = |p: Pos| self.world.map.is_water(p) && self.world.map.is_crossing(p);
        if over(w.tile) || over(w.next) {
            put(format!("barge/{d}"), 0);
        }
        let person = format!("walker/{kind}/{d}/{step}");
        // What a walker pushes or leads is nearer to us in some directions.
        let (beside, ahead) = match w.kind {
            WalkerKind::Woodcutter if w.cargo.is_none() => (None, false),
            WalkerKind::Cart | WalkerKind::Porter | WalkerKind::Woodcutter => {
                let load = w.cargo.map_or("none".into(), |c| format!("{:?}", c.0).to_lowercase());
                (Some(format!("cart/{load}/{d}/{}", step / 2 % 2)), d <= 2 || d == 7)
            }
            WalkerKind::Buyer | WalkerKind::Caravan => {
                let load = if w.cargo.is_some() || w.kind == WalkerKind::Caravan { "full" } else { "empty" };
                (Some(format!("donkey/{load}/{d}/{}", step / 2)), !(d <= 2 || d == 7))
            }
            _ => (None, false),
        };
        match beside {
            Some(b) if ahead => {
                put(person, 0);
                put(b, 0);
            }
            Some(b) => {
                put(b, 0);
                put(person, 0);
            }
            None => put(person, 0),
        }
    }

    /// A ring around the selected walker, drawn last.
    fn over(&self, list: &mut DrawList, a: &Assets) {
        if let Some(w) = self.marks.walker.and_then(|id| self.world.walkers.get(id)) {
            let (fx, fy, _) = self.position(w);
            let (x, y) = self.cam.project(list.size, fx, fy);
            if let Some(s) = a.sprite(self.cam.zoom.max(1), "sign/down") {
                let t = self.cam.tile_width();
                list.sprite(s, x - s.w as i32 / 2, y - t / 2 - s.h as i32 / 2, [255, 225, 90, 255]);
            }
        }
    }

    /// The walker drawn nearest to a screen point.
    pub fn walker_at(&self, size: (i32, i32), x: i32, y: i32) -> Option<Id> {
        let t = self.cam.tile_width();
        self.world
            .walkers
            .iter()
            .filter_map(|(id, w)| {
                let (fx, fy, _) = self.position(w);
                let (sx, sy) = self.cam.project(size, fx + 0.5, fy + 0.5);
                let (rx, ry) = if w.kind.is_vessel() { (t / 2, t / 2) } else { (t / 7, t / 5) };
                let (dx, dy) = ((x - sx).abs(), (y - (sy - ry)).abs());
                (dx <= rx && dy <= ry + t / 16).then_some((dx + dy, id))
            })
            .min()
            .map(|v| v.1)
    }
}
