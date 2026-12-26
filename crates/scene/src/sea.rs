//! What moves in the water: glints of the sun, the crests of waves, and fish. None
//! of it changes anything in the city; where boats fish, the fish are more.
use crate::city::mixed;
use crate::*;
use sim::*;
use std::f32::consts::{FRAC_PI_4, PI};

/// One school, at most, for each square of this many tiles.
const CELL: i32 = 8;
/// Seconds that a fish is in the air, and that the rings last after it.
const LEAP: f32 = 0.9;
const RINGS: f32 = 1.3;

/// Fish that keep together.
struct School {
    home: (f32, f32),
    /// How far from there they swim, in tiles.
    wide: f32,
    fish: i32,
    /// Seconds from one leap to the next.
    calm: f32,
    /// Makes this school unlike the others.
    seed: u32,
}
impl School {
    /// Where its middle is, on a path that crosses itself.
    fn at(&self, t: f32) -> (f32, f32) {
        let t = t * 0.22 + (self.seed % 628) as f32 * 0.01;
        (self.home.0 + (t * 2.0).cos() * self.wide, self.home.1 + (t * 3.0 + 1.0).sin() * self.wide)
    }
}

impl View<'_> {
    pub(crate) fn sea(&self, list: &mut DrawList, a: &Assets, tiles: impl Iterator<Item = Pos>) {
        // From high above nothing of it could be seen.
        if self.cam.zoom == 0 {
            return;
        }
        // In a storm the fish stay deep down.
        if !self.world.storm() {
            self.schools(list, a);
        }
        self.waves(list, a, tiles);
    }

    /// Glints come and go; crests drift with the wind for a while. A storm has more.
    fn waves(&self, list: &mut DrawList, a: &Assets, tiles: impl Iterator<Item = Pos>) {
        let m = &self.world.map;
        let storm = self.world.storm();
        let (dx, dy) = self.world.scenario.wind;
        let glints: [_; 3] = std::array::from_fn(|i| a.sprite(self.cam.zoom, &format!("glint/{i}")));
        let crests: [_; 3] = std::array::from_fn(|i| a.sprite(self.cam.zoom, &format!("crest/{i}")));
        for p in tiles.filter(|p| m.is_water(*p)) {
            let r = mixed(p.x as i32, p.y as i32, 41);
            let crest = r.is_multiple_of(if storm { 3 } else { 8 }) && self.open(p, 1);
            if !crest && !r.is_multiple_of(3) {
                continue;
            }
            let (life, every, most) = match (crest, storm) {
                (true, true) => (2.6, 4.0, 190.0),
                (true, false) => (4.2, 9.0 + (r % 5) as f32, 150.0),
                _ => (1.1, 3.0 + (r % 7) as f32 * 0.5, 170.0),
            };
            let t = self.time + (r % 997) as f32 * 0.1;
            let (turn, age) = ((t / every) as i32, t % every / life);
            if age >= 1.0 {
                continue;
            }
            // Each time in another place on its tile.
            let q = mixed(p.x as i32 + turn * 31, p.y as i32, 42);
            let off = |k: u32| ((q >> k) % 80) as f32 / 100.0 + 0.1;
            let far = if crest { (age - 0.5) * 0.9 } else { 0.0 };
            let (x, y) = (p.x as f32 + off(2) + dx as f32 * far, p.y as f32 + off(10) + dy as f32 * far);
            let Some(s) = (if crest { crests } else { glints })[q as usize % 3] else { return };
            let (x, y) = self.cam.project(list.size, x, y);
            list.sprite(s, x, y, [255, 255, 255, ((age * PI).sin() * most) as u8]);
        }
    }

    /// Nothing but water within so many tiles, and nothing built there.
    fn open(&self, p: Pos, far: i32) -> bool {
        let m = &self.world.map;
        (-far..=far).all(|dy| {
            (-far..=far).all(|dx| {
                let q = pos(p.x + dx as i16, p.y + dy as i16);
                m.inside(q) && m.is_water(q) && m.building_at(q).is_none()
            })
        })
    }

    fn schools(&self, list: &mut DrawList, a: &Assets) {
        let m = &self.world.map;
        let mid = self.cam.pick(list.size, list.size.0 / 2, list.size.1 / 2);
        let (tall, wide) = (list.size.1 * 2 / self.cam.tile_width(), list.size.0 / self.cam.tile_width());
        let reach = (tall + wide) / 2 + 3;
        for p in m.shoals.iter().filter(|p| p.dist(mid) <= reach) {
            let seed = mixed(p.x as i32, p.y as i32, 43);
            let home = (p.x as f32 + 0.5, p.y as f32 + 0.5);
            self.school(list, a, &School { home, wide: 0.8, fish: 8, calm: 5.0 + (seed % 4) as f32, seed });
        }
        let cells = |v: i16| (v as i32 - reach).div_euclid(CELL)..=(v as i32 + reach).div_euclid(CELL);
        for cy in cells(mid.y) {
            for cx in cells(mid.x) {
                // A few places are tried, for the shore is crooked.
                let found = (0..4).find_map(|n| {
                    let seed = mixed(cx * 4 + n, cy, 44);
                    let of = |k: u32| (seed >> k) as i32 % CELL;
                    let p = pos((cx * CELL + of(3)) as i16, (cy * CELL + of(9)) as i16);
                    self.open(p, 2).then_some((p, seed))
                });
                let Some((p, seed)) = found.filter(|f| f.1 % 4 != 0) else { continue };
                let home = (p.x as f32 + 0.5, p.y as f32 + 0.5);
                let fish = 3 + (seed / 5 % 5) as i32;
                self.school(list, a, &School { home, wide: 1.4, fish, calm: 14.0 + (seed % 17) as f32, seed });
            }
        }
    }

    fn school(&self, list: &mut DrawList, a: &Assets, s: &School) {
        for i in 0..s.fish {
            let r = mixed(i, s.seed as i32, 45);
            let of = |k: u32| ((r >> k) % 100) as f32 / 100.0;
            // Each follows a little later than the one before, and beside it.
            let t = self.time - i as f32 * 0.5;
            let ((x, y), (nx, ny)) = (s.at(t), s.at(t + 0.1));
            let way = (ny - y).atan2(nx - x);
            let side = (of(3) - 0.5) * 1.1 + (self.time * 0.9 + i as f32).sin() * 0.05;
            let (x, y) = (x - way.sin() * side, y + way.cos() * side);
            let dir = (way / FRAC_PI_4).round() as i32;
            let beat = (self.time * 7.0 + of(9) * 4.0) as i32;
            let name = format!("fish/{}/{}", dir.rem_euclid(8), beat.rem_euclid(4));
            let Some(p) = a.sprite(self.cam.zoom, &name) else { return };
            let (x, y) = self.cam.project(list.size, x, y);
            // Some swim deeper than others.
            list.sprite(p, x, y, [255, 255, 255, 120 + (of(12) * 90.0) as u8]);
        }
        let t = self.time + (s.seed % 311) as f32 * 0.1;
        let (turn, age) = ((t / s.calm) as i32, t % s.calm);
        if age >= LEAP + RINGS {
            return;
        }
        // It leaps where the school was when this began.
        let (x, y) = s.at(self.time - age);
        let (x, y) = self.cam.project(list.size, x, y);
        let unit = self.cam.tile_width() as f32;
        let left = mixed(turn, s.seed as i32, 46) & 1;
        let ahead = if left == 1 { -1.0 } else { 1.0 } * unit * 0.3;
        let ring = |list: &mut DrawList, x: i32, age: f32| {
            let part = age / RINGS;
            if (0.0..1.0).contains(&part)
                && let Some(p) = a.sprite(self.cam.zoom, &format!("ring/{}", (part * 6.0) as usize))
            {
                list.sprite(p, x, y, [255, 255, 255, ((1.0 - part) * 200.0) as u8]);
            }
        };
        ring(list, x, age);
        ring(list, x + ahead as i32, age - LEAP);
        if age < LEAP {
            let part = age / LEAP;
            let up = (part * PI).sin() * unit * 0.24;
            if let Some(p) = a.sprite(self.cam.zoom, &format!("leap/{left}/{}", (part * 5.0) as usize)) {
                list.sprite(p, x + (ahead * part) as i32, y - up as i32, WHITE);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(zoom: usize, time: f32, storm: bool) -> DrawList {
        let defs = data::defs().unwrap();
        let mut w = data::demo_town(&defs);
        w.fortunes.storm_until = if storm { u64::MAX } else { 0 };
        let m = &w.map;
        // Over the open sea.
        let sea = |p: &Pos| (-3..=3).all(|d| [(d, 0), (0, d)].iter().all(|(x, y)| m.is_water(pos(p.x + x, p.y + y))));
        let at = (4..m.h - 4).flat_map(|y| (4..m.w - 4).map(move |x| pos(x, y))).find(sea).expect("a sea");
        let marks = Marks::default();
        let v = View {
            world: &w,
            defs: &defs,
            cam: Camera::at(at, zoom),
            overlay: Overlay::None,
            time,
            between: 0.0,
            marks: &marks,
            weather: true,
            light: true,
            safe: false,
        };
        let mut l = DrawList::new(1280, 800);
        let all = (0..m.h).flat_map(|y| (0..m.w).map(move |x| pos(x, y)));
        v.sea(&mut l, &Assets::load(), all);
        l
    }

    #[test]
    fn the_sea_is_alive_and_a_storm_makes_it_wild() {
        let (now, later) = (seen(1, 20.0, false), seen(1, 20.4, false));
        assert!(now.quads.len() > 20, "{}", now.quads.len());
        assert!(now.quads != later.quads, "it moves");
        assert_eq!(now.quads, seen(1, 20.0, false).quads, "the same moment looks the same");
        let wild = seen(1, 20.0, true);
        assert!(wild.quads != now.quads && wild.quads.len() > 20, "{}", wild.quads.len());
        assert!(seen(0, 20.0, false).quads.is_empty(), "from high above it is still");
    }

    #[test]
    fn a_school_keeps_near_its_home() {
        let s = School { home: (10.0, 10.0), wide: 1.4, fish: 5, calm: 9.0, seed: 77 };
        for i in 0..500 {
            let ((x, y), (nx, ny)) = (s.at(i as f32 * 0.2), s.at(i as f32 * 0.2 + 0.1));
            assert!((x - 10.0).abs() <= 1.41 && (y - 10.0).abs() <= 1.41);
            assert!((nx - x).hypot(ny - y) < 0.12, "no fish swims like an arrow");
        }
    }
}
