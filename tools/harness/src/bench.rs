//! How long things take: the numbers in docs/TECHNICAL_DESIGN.md come from here.
use sim::{Defs, TICKS_PER_DAY, World};
use std::fmt::Write;
use std::sync::Arc;
use std::time::Instant;
use ui::{Game, Input};

/// Many measurements of one thing, in milliseconds.
#[derive(Default)]
struct Times(Vec<f64>);
impl Times {
    fn take<T>(&mut self, f: impl FnOnce() -> T) -> T {
        let t = Instant::now();
        let r = f();
        self.0.push(t.elapsed().as_secs_f64() * 1000.0);
        r
    }
    fn line(mut self, name: &str) -> String {
        if self.0.is_empty() {
            return String::new();
        }
        self.0.sort_by(f64::total_cmp);
        let at = |share: f64| self.0[((self.0.len() - 1) as f64 * share) as usize];
        let mean = self.0.iter().sum::<f64>() / self.0.len() as f64;
        format!("{name:<28}{mean:>10.3}{:>10.3}{:>10.3}{:>10.3}{:>8}\n", at(0.5), at(0.99), at(1.0), self.0.len())
    }
}
fn repeat(n: usize, mut f: impl FnMut()) -> Times {
    let mut t = Times::default();
    for _ in 0..n {
        t.take(&mut f);
    }
    t
}

/// The most memory this program has held, where the system tells.
fn memory() -> Option<u64> {
    let s = std::fs::read_to_string("/proc/self/status").ok()?;
    s.lines().find(|l| l.starts_with("VmHWM"))?.split_whitespace().nth(1)?.parse::<u64>().ok().map(|k| k / 1024)
}

/// Measure a city: its days, its saves and its pictures at this size.
pub fn report(world: World, defs: &Defs, days: u64, size: (i32, i32)) -> Result<String, String> {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "{} people, {} buildings, {} walkers, {}x{} tiles",
        world.city.people,
        world.buildings.iter().count(),
        world.walkers.iter().count(),
        world.map.w,
        world.map.h
    );
    let _ =
        writeln!(out, "{:<28}{:>10}{:>10}{:>10}{:>10}{:>8}", "milliseconds", "mean", "median", "99%", "worst", "times");

    let (mut ticks, mut dawns) = (Times::default(), Times::default());
    let mut w = world.clone();
    for _ in 0..days * TICKS_PER_DAY {
        let dawn = (w.tick + 1).is_multiple_of(TICKS_PER_DAY);
        if dawn { &mut dawns } else { &mut ticks }.take(|| w.step(defs));
        w.events.clear();
    }
    out += &ticks.line("tick");
    out += &dawns.line("tick that begins a day");
    let bytes = world.save(defs);
    out += &repeat(10, || drop(world.save(defs))).line("save");
    out += &repeat(10, || drop(World::load(defs, &bytes))).line("load");

    let mut art = Times::default();
    let assets = Arc::new(art.take(scene::Assets::load));
    out += &art.line("load the pictures");
    let mut g = Game::new(assets.clone(), Box::new(proof::Memory::default()))?;
    g.input(Input::Resize(size.0, size.1));
    let middle =
        world.buildings.iter().fold((0, 0, 0), |a, (_, b)| (a.0 + b.at.x as i32, a.1 + b.at.y as i32, a.2 + 1));
    let middle = sim::pos((middle.0 / middle.2.max(1)) as i16, (middle.1 / middle.2.max(1)) as i16);
    g.enter(world);
    for zoom in 0..3 {
        g.cam = scene::Camera::at(middle, zoom);
        let mut list = g.draw();
        out += &repeat(40, || list = g.draw()).line(&format!("list, zoom {zoom}"));
        let quads = list.quads.len();
        out += &repeat(10, || drop(raster::render(&assets.pages, &list))).line(&format!("paint, {quads} pieces"));
    }
    if let Some(m) = memory() {
        let _ = writeln!(out, "{m} MB of memory at most");
    }
    Ok(out)
}

/// A city as large as we could ever need: `n` by `n` copies of this one, side by
/// side on one map. Only the first has a road to the world.
pub fn copies(w: &World, defs: &Defs, n: i16) -> World {
    let (from, at) = (&w.map, |x: i16, y: i16| w.map.i(sim::pos(x % w.map.w, y % w.map.h)));
    let mut map = from.clone();
    (map.w, map.h) = (from.w * n, from.h * n);
    let tiles: Vec<usize> = (0..map.h).flat_map(|y| (0..map.w).map(move |x| (x, y))).map(|(x, y)| at(x, y)).collect();
    fn spread<T: Copy>(v: &mut Vec<T>, tiles: &[usize]) {
        *v = tiles.iter().map(|i| v[*i]).collect();
    }
    spread(&mut map.terrain, &tiles);
    spread(&mut map.tree, &tiles);
    spread(&mut map.ore, &tiles);
    spread(&mut map.groundwater, &tiles);
    spread(&mut map.rubble, &tiles);
    map.building = vec![None; tiles.len()];
    for v in [&mut map.road, &mut map.gate, &mut map.avenue] {
        *v = vec![false; tiles.len()];
    }
    map.lane.clear();
    let offsets = || (0..n).flat_map(move |j| (0..n).map(move |i| (i * from.w, j * from.h)));
    map.shoals = offsets().flat_map(|o| from.shoals.iter().map(move |p| p.step(o))).collect();
    let mut big = World::new(defs, w.scenario.clone(), map, 1);
    big.scenario.goals.clear();
    big.scenario.raids.clear();
    big.scenario.demands.clear();
    let town = w.town(defs);
    for (dx, dy) in offsets() {
        for l in town.lines() {
            let mut f = l.splitn(4, ' ');
            let (id, x, y) = (f.next().unwrap(), f.next().unwrap(), f.next().unwrap());
            let (x, y): (i16, i16) = (x.parse().unwrap(), y.parse().unwrap());
            let l = format!("{id} {} {} {}", x + dx, y + dy, f.next().unwrap_or(""));
            // What a city may have only once, or must earn, is left out.
            let _ = big.settle_line(defs, &l);
        }
    }
    big.rebuild(defs);
    big.city.money = 1_000_000;
    // Let the streets fill.
    for _ in 0..30 * TICKS_PER_DAY {
        big.step(defs);
        big.events.clear();
    }
    big
}
