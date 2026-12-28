//! The isometric city view.
use crate::*;
use sim::*;
mod camera;
mod overlay;
pub use camera::*;
use gather::*;
pub use overlay::*;
mod folk;
mod gather;
mod land;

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

/// Trees, lamps and small sphinxes take turns along an avenue.
fn lining(p: Pos) -> String {
    format!("avenue/{}", [0, 1, 2, 3][(p.x + p.y).rem_euclid(4) as usize])
}

/// What is sown, and grows from month to month. Trees and vines only bear.
fn is_field(kind: &str) -> bool {
    matches!(kind, "barley_farm" | "wheat_field" | "flax_field")
}

impl View<'_> {
    pub fn draw(&self, list: &mut DrawList, a: &Assets) {
        let size = list.size;
        // A city lies under all else, but a little scene fills no more than its frame.
        if list.quads.is_empty() {
            list.ground([16, 34, 46]);
        } else {
            list.fill(rect(0, 0, size.0, size.1), [16, 34, 46, 255]);
        }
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
        self.sea(list, a, tiles().filter(|p| shown(*p, t)));
        self.roads(list, a, tiles().filter(|p| shown(*p, t)));

        // Collect what stands on the ground.
        let mut heap = Heap::default();
        self.gather_land(&mut heap, a, tiles().filter(|p| shown(*p, reach)));
        self.gather_buildings(&mut heap, list, a, &|p| shown(p, reach));
        self.gather_living(&mut heap, &|p| shown(p, reach));
        for (s, p) in std::mem::take(&mut heap.shadows) {
            let (x, y) = eye.at(p);
            list.sprite(s, x, y, WHITE);
        }
        self.under(list, a, tiles().filter(|p| shown(*p, t)));
        self.gather_ghost(&mut heap, list, a);
        let things = heap.things;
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
            // The boats keep theirs under a roof.
            Kind::Cistern { capacity, boats: 0, .. } => third(b.water, *capacity),
            Kind::Store { food: true, capacity } => third(b.stock.iter().sum(), *capacity),
            Kind::Store { .. } => b.stock.iter().map(|n| (n + BAY - 1) / BAY).sum::<i32>().min(8),
            Kind::Producer { harvest: Some(m), .. } if !is_field(&d.id) => {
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
                } else if is_field(kind) {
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
