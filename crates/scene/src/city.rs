//! The isometric city view.
use crate::*;
use sim::*;
mod folk;
mod land;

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
            Overlay::Health => "Health",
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
    /// Clouds, birds and evening light, in fair weather.
    pub light: bool,
    /// Good and bad in blue and orange, for those who cannot tell green from red.
    pub safe: bool,
}

pub(crate) fn mixed(a: i32, b: i32, c: i32) -> u32 {
    let mut h = (a as u32).wrapping_mul(0x9E37_79B1)
        ^ (b as u32).wrapping_mul(0x85EB_CA77)
        ^ (c as u32).wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h ^ (h >> 13)
}
/// The colours of a column as risk rises from 0 to 100, after paints of the time:
/// malachite, ochre and madder. Or blue through a pale grey to orange, which also
/// differ in brightness.
fn heat(v: i32, safe: bool) -> Rgba {
    let v = v.clamp(0, 100);
    let [low, middle, high]: [[i32; 3]; 3] = if safe {
        [[38, 96, 190], [226, 222, 206], [226, 98, 12]]
    } else {
        [[104, 172, 130], [236, 186, 92], [204, 62, 46]]
    };
    let (a, b, t) = if v < 50 { (low, middle, v) } else { (middle, high, v - 50) };
    let mix = |i: usize| (a[i] + (b[i] - a[i]) * t / 50) as u8;
    [mix(0), mix(1), mix(2), 255]
}

/// How a building is drawn in a view: clearly and in the colour of its state, or
/// as a shade of itself if the view has nothing to say about it.
fn seen(state: Option<Rgba>) -> Rgba {
    state.map_or([255, 255, 255, 51], |[r, g, b, _]| [r, g, b, 204])
}

/// The drums of a column that shows a hundred percent.
const DRUMS: i32 = 8;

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
    /// A wild animal, by its place in the list of all that are here.
    Animal(u32),
    Extra(crate::company::Extra),
    Ghost {
        at: Pos,
        ok: bool,
    },
}

impl View<'_> {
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
                    list.sprite(s, x, y, column.map_or(WHITE, |c| seen(c.1)));
                }
                things.push(((b.at.x + b.at.y + b.size - 1) as i32 * 16 + 1, id.idx, Thing::Altar(id)));
                shadows.extend(a.shaded(z, "altar/0").and_then(|s| s.1).map(|s| (s, self.middle(id))));
                continue;
            }
            // A wide building is cut into half-tile strips, each sorted by the
            // tile in front of it, so walkers pass behind and before correctly.
            let (bx, by) = (b.at.x as i32, b.at.y as i32);
            if let Some((height @ 1.., Some(color))) = column {
                // In front of the building, which lets it show through.
                let depth = bx + by + 2 * n - 2;
                things.push((depth * 16 + 2, id.idx, Thing::Column { id, height, color }));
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
                things.push((
                    depth * 16 + 1,
                    id.idx,
                    Thing::Strip { at: b.at, sprite, from, to, tint, last: (h == n && last.1).then_some(last.0) },
                ));
            }
            if z > 0 && column.is_none() {
                // On the floor of the building: in front of all of it.
                let front = (bx + by + 2 * n - 2) * 16 + 2;
                things.extend(self.show(b).into_iter().map(|e| (front, id.idx, Thing::Extra(e))));
            }
        }
        for (id, w) in self.world.walkers.iter().filter(|w| self.follows(w.1)) {
            let (x, y, _) = self.position(w);
            if shown(pos(x as i16, y as i16), reach) {
                things.push((((x + y) * 16.0) as i32 + 2, id.idx, Thing::Walker(id)));
                for e in self.company(w) {
                    things.push((((e.x + e.y) * 16.0) as i32 + 2, id.idx, Thing::Extra(e)));
                }
            }
        }
        for (i, (_, h)) in self.world.animals().enumerate() {
            if shown(h.tile, reach) && matches!(self.overlay, Overlay::None | Overlay::Food) {
                let (x, y, _) = self.stands(h);
                things.push((((x + y) * 16.0) as i32 + 2, i as u32, Thing::Animal(i as u32)));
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
        self.over(list);
        self.air(list, a);
    }

    fn middle(&self, id: Id) -> Pos {
        let b = self.world.buildings.get(id).unwrap();
        pos(b.at.x + b.size / 2, b.at.y + b.size / 2)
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
            Kind::Producer { harvest: Some(m), .. } if d.id != "barley_farm" && d.id != "wheat_field" => {
                // Fruit shows for two months before it is picked.
                ((m + 11 - self.world.date().month) % 12 < 2 && b.workers > 0) as i32
            }
            Kind::Producer { harvest: Some(m), .. } => {
                if b.workers == 0 {
                    0
                } else {
                    [2, 2, 3, 4, 4, 0, 0, 0, 0, 0, 1, 1][(self.world.date().month as usize + 16 - *m as usize) % 12]
                }
            }
            Kind::Monument { .. } => b.stage as i32,
            _ if d.id == "garden" || d.id == "palms" => (r % 3) as i32,
            _ if d.id == "paving" => r.is_multiple_of(4) as i32,
            _ => 0,
        };
        format!("{}/{stage}", d.id)
    }

    /// In an overlay, the height (0 to 100) of the column on a building, and the
    /// colour of both, if the view is about it at all. `None` draws it as it is.
    fn columns(&self, b: &Building) -> Option<(i32, Option<Rgba>)> {
        let d = self.defs.b(b.def);
        let h = b.house.as_ref().filter(|h| h.people > 0);
        let heat = |v: i32| heat(v, self.safe);
        let good = |v: i32| heat(100 - v);
        let risk = |v: i32| Some((v * 100 / RISK_FULL, Some(heat(v * 100 / RISK_FULL))));
        let service = |s: Service| h.map(|h| h.services[s.i()] as i32 * 100 / self.defs.rules.service_days as i32);
        let flat = Some((0, None));
        let keep = |yes: bool| if yes { None } else { flat };
        match self.overlay {
            Overlay::None => None,
            Overlay::Water => match service(Service::Sweet) {
                Some(v) => Some((v, Some([92, 158, 214, 255]))),
                None => keep(d.category == Category::Water),
            },
            Overlay::Food => match h {
                Some(h) => {
                    let have: i32 = Good::ALL.iter().filter(|g| g.is_food()).map(|g| h.stock[g.i()]).sum();
                    let v = (have * 100 / h.people.max(1)).min(100);
                    Some(if h.hungry { (20, Some(heat(100))) } else { (v, Some(good(v))) })
                }
                None => keep(d.category == Category::Food || d.id == "granary" || d.id == "bazaar"),
            },
            Overlay::Beauty => keep(d.category == Category::Beauty || d.category == Category::Faith),
            Overlay::Stench => keep(d.stench > 0),
            Overlay::Culture => match h {
                Some(h) => Some((h.culture() as i32 * 25, Some([206, 132, 88, 255]))),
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
                Some(v) => Some((v, Some([176, 116, 186, 255]))),
                None => keep(d.category == Category::Faith),
            },
            Overlay::Mood => match h {
                Some(h) => Some(((h.mood + 100) / 2, Some(good((h.mood + 50).clamp(0, 100))))),
                None => flat,
            },
            Overlay::Tax => match h {
                Some(h) => Some(((h.tax_due / 20).min(100), Some([240, 200, 80, 255]))),
                None => keep(matches!(d.kind, Kind::Tax { .. })),
            },
            Overlay::Workers => {
                if d.workers == 0 {
                    return flat;
                }
                let v = b.workers * 100 / d.workers;
                Some((v, Some(good(v))))
            }
            Overlay::Problems => {
                let id = self.world.map.building_at(b.at)?;
                keep(self.world.explain(self.defs, id).iter().any(Reason::is_problem))
            }
        }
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
                } else if kind == "barley_farm" || kind == "wheat_field" {
                    format!("{kind}/2")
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
            Thing::Animal(i) => self.animal(list, a, *i as usize),
            Thing::Walker(id) => self.walker(list, a, self.world.walkers.get(*id).unwrap()),
        }
    }

    /// A column that stands in the middle of a building.
    fn column(&self, list: &mut DrawList, a: &Assets, b: &Building, height: i32, c: Rgba) {
        let z = self.cam.zoom;
        let m = b.size as f32 / 2.0;
        let (x, y) = self.cam.project(list.size, b.at.x as f32 + m, b.at.y as f32 + m);
        // As the sprites are drawn: see `meters.rs` of the art tool.
        let (base, drum) = (8 >> (2 - z), 12 >> (2 - z));
        let drums = (height.min(100) * DRUMS + 99) / 100;
        let mut put = |name: &str, up: i32, tint: Rgba| {
            let Some((s, shadow)) = a.shaded(z, name) else { return };
            if let Some(shadow) = shadow.filter(|_| up == 0) {
                list.sprite(shadow, x, y, WHITE);
            }
            list.sprite(s, x, y - up, tint);
        };
        put("meter/base", 0, WHITE);
        for i in 0..drums {
            put("meter/drum", base + i * drum, c);
        }
        put("meter/capital", base + drums * drum, WHITE);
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

    /// A pointer over the chosen walker or building, drawn last.
    fn over(&self, list: &mut DrawList) {
        let k = self.cam.tile_width();
        if let Some(b) = self.marks.selected.and_then(|id| self.world.buildings.get(id)) {
            let m = b.size as f32 / 2.0;
            let at = self.cam.project(list.size, b.at.x as f32 + m, b.at.y as f32 + m);
            self.pointer(list, at, k * b.size as i32 / 3 + k / 4);
        }
        if let Some(w) = self.marks.walker.and_then(|id| self.world.walkers.get(id)).filter(|w| self.follows(w)) {
            let (x, y, _) = self.position(w);
            self.pointer(list, self.cam.project(list.size, x, y), k / 2);
        }
    }
    /// A golden arrowhead that bobs, its tip `up` pixels above a place.
    fn pointer(&self, list: &mut DrawList, (x, y): (i32, i32), up: i32) {
        let tip = y - up - ((self.time * 3.0).sin() * 2.0) as i32;
        let half = (self.cam.tile_width() / 8).clamp(6, 12);
        for (grow, color) in [(2, [58, 34, 20, 255]), (0, [255, 206, 74, 255])] {
            for i in 0..half + grow {
                list.fill(rect(x - i, tip - i - 2 + grow, 2 * i + 1, 1), color);
            }
            list.fill(rect(x - half - grow + 1, tip - half - 2 - grow / 2, 2 * (half + grow) - 1, grow), color);
        }
    }
}
