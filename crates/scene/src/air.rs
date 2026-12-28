//! What moves over the city: rain, the shadows of clouds, birds, and the light
//! of the evening. None of it changes anything in the city.
use crate::city::mixed;
use crate::*;
use sim::*;

/// The tint of grass in the middle of each month. It is greenest at the end of
/// the rains and straw-coloured before them.
const GRASS: [[i32; 3]; 12] = [
    [226, 250, 226],
    [226, 254, 222],
    [232, 255, 222],
    [242, 255, 222],
    [255, 252, 214],
    [255, 245, 200],
    [255, 238, 184],
    [255, 233, 172],
    [255, 233, 172],
    [255, 239, 190],
    [246, 246, 214],
    [232, 248, 226],
];
/// Seconds from one evening to the next. It keeps no step with the calendar,
/// whose days pass in two seconds.
const DAY: f32 = 540.0;
/// A bird in the air: where, how high in tiles, and which way it flies.
struct Bird {
    kind: &'static str,
    at: (f32, f32),
    up: f32,
    way: (f32, f32),
    wing: usize,
}
/// Clouds are drawn this many times larger than their picture.
const PUFF: i32 = 4;

impl View<'_> {
    pub(crate) fn weather_is_wet(&self) -> bool {
        // Showers pass over in spells of three days.
        self.world.storm()
            || self.world.date().is_rainy() && !mixed((self.world.day() / 3) as i32, 5, 5).is_multiple_of(3)
    }

    /// The colour of grass today, between the middle of one month and the next.
    pub(crate) fn grass(&self) -> Rgba {
        let d = self.world.date();
        let half = DAYS_PER_MONTH as i32 / 2;
        let (m, day) = (d.month as usize, d.day as i32 - half);
        let other = if day < 0 { m + 11 } else { m + 1 } % 12;
        let mix = |i: usize| (GRASS[m][i] + (GRASS[other][i] - GRASS[m][i]) * day.abs() / (2 * half)) as u8;
        [mix(0), mix(1), mix(2), 255]
    }

    /// Everything over the roofs, from the ground up.
    pub(crate) fn air(&self, list: &mut DrawList, a: &Assets) {
        let wet = self.weather && self.weather_is_wet();
        if self.weather && self.light {
            if !wet {
                self.clouds(list, a);
            }
            self.birds(list, a);
            self.evening(list);
        }
        if wet {
            self.rain(list);
        }
    }

    fn rain(&self, list: &mut DrawList) {
        // A storm is darker, and drives twice the rain before it at a slant.
        let size = list.size;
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

    /// Soft shadows that drift with the wind. The summer sky is almost empty.
    fn clouds(&self, list: &mut DrawList, a: &Assets) {
        let Some(puff) = a.sprite(self.cam.zoom, "cloud/0") else { return };
        // One cloud, or none, for each square of this many tiles.
        const CELL: f32 = 34.0;
        let share = [6, 6, 5, 4, 3, 2, 1, 1, 2, 4, 5, 6][self.world.date().month as usize];
        let (dx, dy) = self.world.scenario.wind;
        let (wx, wy) = (dx as f32 * self.time * 0.35, dy as f32 * self.time * 0.35);
        let corners = [(0, 0), (list.size.0, 0), (0, list.size.1), list.size];
        let corners = corners.map(|(x, y)| self.cam.pick(list.size, x, y));
        let cell = |v: f32| (v / CELL).floor() as i32;
        let least = |f: &dyn Fn(&Pos) -> i16| corners.iter().map(f).min().unwrap_or(0) as f32;
        let most = |f: &dyn Fn(&Pos) -> i16| corners.iter().map(f).max().unwrap_or(0) as f32;
        for cy in cell(least(&|p| p.y) - wy) - 1..=cell(most(&|p| p.y) - wy) + 1 {
            for cx in cell(least(&|p| p.x) - wx) - 1..=cell(most(&|p| p.x) - wx) + 1 {
                let r = mixed(cx, cy, 21);
                if r % 9 >= share {
                    continue;
                }
                let at = |k: u32| ((r >> k) % 100) as f32 / 100.0;
                let (x, y) = ((cx as f32 + 0.2 + at(4) * 0.6) * CELL + wx, (cy as f32 + 0.2 + at(9) * 0.6) * CELL + wy);
                for i in 0..5 {
                    let q = mixed(cx * 7 + i, cy, 22);
                    let off = |k: u32| ((q >> k) % 100) as f32 / 7.0 - 7.0;
                    let (px, py) = self.cam.project(list.size, x + off(2), y + off(12));
                    list.stretched(puff, px, py, PUFF, [18, 26, 48, 44]);
                }
            }
        }
    }

    /// A bird and its shadow on the ground.
    fn bird(&self, list: &mut DrawList, a: &Assets, b: Bird) {
        let dir = (b.way.1.atan2(b.way.0) / std::f32::consts::FRAC_PI_4).round() as i32;
        let name = format!("bird/{}/{}/{}", b.kind, dir.rem_euclid(8), b.wing % 4);
        let Some(s) = a.sprite(self.cam.zoom, &name) else { return };
        // The shadow falls where those of the houses do.
        let (x, y) = self.cam.project(list.size, b.at.0 + b.up * 0.55, b.at.1 - b.up * 0.1);
        list.sprite(s, x, y, [0, 0, 0, 60]);
        let (x, y) = self.cam.project(list.size, b.at.0, b.at.1);
        list.sprite(s, x, y - (b.up * self.cam.tile_width() as f32 * 0.6) as i32, WHITE);
    }

    fn birds(&self, list: &mut DrawList, a: &Assets) {
        if self.cam.zoom == 0 {
            return;
        }
        let m = &self.world.map;
        // Gulls circle over some places by the shore.
        const REACH: i32 = 14;
        let mid = self.cam.pick(list.size, list.size.0 / 2, list.size.1 / 2);
        let far = 2 + 1280 / self.cam.tile_width() / REACH;
        let (mx, my) = (mid.x as i32 / REACH, mid.y as i32 / REACH);
        for cy in my - far..=my + far {
            for cx in mx - far..=mx + far {
                let r = mixed(cx, cy, 31);
                let p = pos((cx * REACH + (r % 14) as i32) as i16, (cy * REACH + (r / 14 % 14) as i32) as i16);
                if !m.inside(p) || !matches!(m.terrain[m.i(p)], Terrain::Shallow | Terrain::Sand) {
                    continue;
                }
                for i in 0..1 + r / 200 % 3 {
                    let q = mixed(cx * 5 + i as i32, cy, 32);
                    let wide = 1.8 + (q % 20) as f32 * 0.1;
                    let turn = if q & 64 == 0 { 1.0 } else { -1.0 };
                    let t = self.time * 0.55 * turn + (q % 63) as f32 * 0.1;
                    let at = (p.x as f32 + t.cos() * wide, p.y as f32 + t.sin() * wide);
                    // A few strokes, then a glide.
                    let beat = (self.time * 0.45 + (q % 10) as f32) % 3.0;
                    let wing = if beat < 1.0 { (self.time * 9.0) as usize } else { 1 };
                    let up = 2.0 + (q % 9) as f32 * 0.1 + (self.time * 0.6 + i as f32).sin() * 0.15;
                    self.bird(list, a, Bird { kind: "gull", at, up, way: (-t.sin() * turn, t.cos() * turn), wing });
                }
            }
        }
        // Storks pass over this coast twice a year: north in spring, and back
        // to Africa in autumn.
        let north = match self.world.date().month {
            2 | 3 => -1.0,
            8 | 9 => 1.0,
            _ => return,
        };
        // They keep to lanes over the land, wherever one looks from: a lane is so wide, and
        // its flocks follow each other so far apart. A lane leans a little to the west.
        const LANE: f32 = 40.0;
        const APART: f32 = 224.0;
        const PACE: f32 = 3.2;
        const LEAN: f32 = 0.35;
        // How far along the way the middle of the screen lies, and how far across.
        let along = north * mid.y as f32;
        let across = mid.x as f32 + LEAN * along;
        for lane in ((across - 50.0) / LANE).floor() as i32..=((across + 50.0) / LANE).floor() as i32 {
            let gone = self.time * PACE + (mixed(lane, 3, 3) % APART as u32) as f32;
            let first = ((along - 60.0 - gone) / APART).ceil() as i32;
            let last = ((along + 60.0 - gone) / APART).floor() as i32;
            for flock in first..=last {
                let s = flock as f32 * APART + gone;
                let aside = 14.0 + (mixed(lane, flock, 5) % 13) as f32;
                let head = (lane as f32 * LANE + aside - LEAN * s, north * s);
                self.storks(list, a, head, north, mixed(lane, flock, 4));
            }
        }
    }

    /// A flock behind its leader.
    fn storks(&self, list: &mut DrawList, a: &Assets, head: (f32, f32), north: f32, chance: u32) {
        let n = 7 + (chance % 6) as i32;
        for i in 0..n {
            // Two arms trail behind the first.
            let (rank, arm) = ((i + 1) / 2, if i % 2 == 0 { 1.0 } else { -1.0 });
            let sway = (self.time * 0.8 + i as f32).sin() * 0.08;
            let at = (head.0 + arm * rank as f32 * 0.62 + sway, head.1 - north * rank as f32 * 0.7);
            let beat = (self.time * 0.5 + i as f32 * 0.13) % 4.0;
            let wing = if beat < 1.6 { (self.time * 5.0 + i as f32) as usize } else { 1 };
            self.bird(list, a, Bird { kind: "stork", at, up: 3.2, way: (-0.35, north), wing });
        }
    }

    /// Late in the day the light turns to gold, and then a little blue.
    fn evening(&self, list: &mut DrawList) {
        let t = self.time % DAY / DAY;
        let bump = |from: f32, top: f32, to: f32| {
            let v = if t < top { (t - from) / (top - from) } else { (to - t) / (to - top) };
            let v = v.clamp(0.0, 1.0);
            v * v * (3.0 - 2.0 * v)
        };
        let all = rect(0, 0, list.size.0, list.size.1);
        list.fill(all, [255, 146, 48, (bump(0.62, 0.8, 0.95) * 38.0) as u8]);
        list.fill(all, [34, 28, 84, (bump(0.76, 0.9, 1.0) * 62.0) as u8]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(month: u8, time: f32, light: bool) -> (Rgba, usize, Vec<Rgba>) {
        let (grass, l) = drawn(month, time, light, pos(36, 37), |v, l, a| v.air(l, a));
        let whole = l.quads.iter().filter(|q| q.dst == [0, 0, 1280, 800]).map(|q| q.tint).collect();
        (grass, l.quads.len(), whole)
    }
    type Draw = fn(&View, &mut DrawList, &Assets);
    fn drawn(month: u8, time: f32, light: bool, at: Pos, draw: Draw) -> (Rgba, DrawList) {
        let defs = data::defs().unwrap();
        let mut w = data::demo_town(&defs);
        w.tick = TICKS_PER_DAY * (DAYS_PER_MONTH * month as u64 + DAYS_PER_MONTH / 2);
        w.fortunes.storm_until = 0;
        let marks = Marks::default();
        let v = View {
            world: &w,
            defs: &defs,
            cam: Camera::at(at, 1),
            overlay: Overlay::None,
            time,
            between: 0.0,
            marks: &marks,
            weather: true,
            light,
            safe: false,
        };
        let mut l = DrawList::new(1280, 800);
        static ART: std::sync::LazyLock<Assets> = std::sync::LazyLock::new(Assets::load);
        draw(&v, &mut l, &ART);
        (v.grass(), l)
    }

    #[test]
    fn grass_is_green_after_the_rains_and_dry_before_them() {
        let (spring, summer) = (seen(2, 0.0, false).0, seen(8, 0.0, false).0);
        assert!(spring[1] > spring[0] && summer[0] > summer[1], "{spring:?} {summer:?}");
        assert!(summer[2] < spring[2]);
    }

    #[test]
    fn storks_pass_in_spring_and_autumn_and_can_be_turned_off() {
        assert_eq!(seen(8, 12.0, false).1, 0);
        // There and back, a flock comes by in little more than a minute.
        for month in [2, 8] {
            let more = |t: i32| seen(month, t as f32, true).1 as i32 - seen(6, t as f32, true).1 as i32;
            let most = (0..72).step_by(6).map(more).max().unwrap();
            assert!(most >= 14, "seven birds and their shadows: {most}");
        }
    }

    #[test]
    fn birds_fly_over_the_land_and_not_with_the_eye() {
        // The view goes three tiles down the screen, which is so many pixels.
        let (a, b) = (pos(36, 37), pos(39, 40));
        let birds = |t: i32, at: Pos| drawn(8, t as f32, true, at, |v, l, a| v.birds(l, a)).1.quads;
        let (from, to) = (Camera::at(a, 1), Camera::at(b, 1));
        let shift = from.project((1280, 800), 36.0, 37.0).1 - to.project((1280, 800), 36.0, 37.0).1;
        assert!(shift > 50);
        let mut met = 0;
        for t in (0..72).step_by(6) {
            let after = birds(t, b);
            for q in birds(t, a) {
                let [x, y, w, h] = q.dst.map(|v| v as i32);
                // Those near the rim may leave the screen.
                if x < 10 || x + w > 1270 || y < shift + 10 || y + h > 790 {
                    continue;
                }
                let twin = |o: &Quad| {
                    let near = |i: usize, v: i32| (o.dst[i] as i32 - v).abs() <= 1;
                    o.src == q.src && o.tint == q.tint && near(0, x) && near(1, y - shift)
                };
                assert!(after.iter().any(twin), "at {t}: a bird at {x}, {y} went with the eye");
                met += 1;
            }
        }
        assert!(met > 30, "{met}");
    }

    #[test]
    fn the_evening_is_golden_then_blue_and_noon_is_clear() {
        assert!(seen(6, DAY * 0.3, true).2.is_empty());
        let gold = seen(6, DAY * 0.72, true).2;
        assert!(gold.iter().any(|c| c[0] > c[2] && c[3] > 10), "{gold:?}");
        let blue = seen(6, DAY * 0.94, true).2;
        assert!(blue.iter().any(|c| c[2] > c[0] && c[3] > 20), "{blue:?}");
    }
}
