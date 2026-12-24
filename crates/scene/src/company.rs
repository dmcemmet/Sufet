//! People that only the eye needs: the companions of artists, teachers and
//! athletes in the streets, and the shows at the places where they appear.
//! They follow from what the city already knows, and change nothing in it.
use crate::*;
use sim::*;

/// Somebody drawn at a point on the ground, `up` tiles above it.
pub(crate) struct Extra {
    pub look: &'static str,
    pub x: f32,
    pub y: f32,
    pub up: f32,
    pub dir: usize,
    pub step: usize,
}

/// Who goes about with whom. The first walks half a tile behind, the second a
/// whole one.
pub(crate) fn companions(k: WalkerKind) -> &'static [&'static str] {
    match k {
        WalkerKind::Musician => &["dancer", "drummer"],
        WalkerKind::Athlete => &["wrestler", "runner"],
        WalkerKind::Scribe => &["pupil", "pupil"],
        WalkerKind::Host => &["flutist", "dancer"],
        WalkerKind::Priest => &["acolyte"],
        _ => &[],
    }
}

/// A place in a show: the look, where on the building's ground, and facing.
type Place = (&'static str, f32, f32, usize);

/// How high the floor of a show lies, and who stands there.
fn show(id: &str) -> (f32, &'static [Place]) {
    match id {
        "stage" => (0.19, &[("dancer", 0.75, 1.25, 1), ("flutist", 0.5, 0.85, 1), ("drummer", 1.2, 0.72, 1)]),
        "wrestling_ground" => (
            0.056,
            &[
                ("wrestler", 1.38, 1.62, 0),
                ("wrestler", 1.66, 1.62, 4),
                ("wrestler", 1.98, 2.12, 2),
                ("wrestler", 1.98, 2.4, 6),
            ],
        ),
        "letters_court" => (0.18, &[("scribe", 1.1, 1.1, 5)]),
        "banquet_hall" => (0.07, &[("dancer", 1.05, 2.5, 1), ("flutist", 1.85, 2.5, 1), ("host", 2.25, 2.6, 5)]),
        "singers_school" => (0.0, &[("flutist", 1.5, 1.05, 2), ("pupil", 1.15, 1.35, 7)]),
        _ => (0.0, &[]),
    }
}

/// A runner's place on the round about the wrestling court, and facing.
fn lap(t: f32) -> (f32, f32, usize) {
    const NEAR: f32 = 1.0;
    const FAR: f32 = 2.62;
    let t = t.rem_euclid(4.0);
    let d = NEAR + (FAR - NEAR) * t.fract();
    let back = NEAR + FAR - d;
    match t as i32 {
        0 => (d, NEAR, 0),
        1 => (FAR, d, 2),
        2 => (back, FAR, 4),
        _ => (NEAR, back, 6),
    }
}

impl View<'_> {
    /// Companions follow in the leader's own steps.
    pub(crate) fn company(&self, w: &Walker) -> Vec<Extra> {
        if !matches!(w.job, Job::Roam { .. } | Job::Home | Job::Perform { .. }) || w.wait > 0 {
            return vec![];
        }
        let (_, _, f) = self.position(w);
        let mut out = vec![];
        for (i, look) in companions(w.kind).iter().enumerate() {
            let t = f + 1.0 - 0.5 * (i + 1) as f32;
            let (a, b, t) = if t >= 1.0 { (w.tile, w.next, t - 1.0) } else { (w.came_from, w.tile, t) };
            let way = ((b.x - a.x).signum(), (b.y - a.y).signum());
            // At a door there is no way behind the leader yet.
            let Some(dir) = DIRS8.iter().position(|d| *d == way) else { continue };
            let side = if i % 2 == 0 { 0.1 } else { -0.1 };
            out.push(Extra {
                look,
                x: a.x as f32 + (b.x - a.x) as f32 * t + side,
                y: a.y as f32 + (b.y - a.y) as f32 * t + side,
                up: 0.0,
                dir,
                step: ((t + 0.37 * i as f32) * 8.0) as usize % 8,
            });
        }
        out
    }

    /// What can be seen at a hall, a stage or a court with people at work.
    pub(crate) fn show(&self, b: &Building) -> Vec<Extra> {
        let d = self.defs.b(b.def);
        let trained = matches!(d.kind, Kind::Service { trained: true, .. });
        if b.workers == 0 || b.burning > 0 || !b.linked || (trained && b.troupe == 0) {
            return vec![];
        }
        let (up, places) = show(&d.id);
        let at = |x: f32, y: f32| (b.at.x as f32 + x - 0.5, b.at.y as f32 + y - 0.5);
        let mut out: Vec<Extra> = places
            .iter()
            .enumerate()
            .map(|(i, (look, x, y, dir))| {
                let (x, y) = at(*x, *y);
                // Dancers turn as they go.
                let beat = self.time * if *look == "dancer" { 7.0 } else { 4.0 } + i as f32 * 3.0;
                let turn = if *look == "dancer" { (self.time * 0.9) as usize } else { 0 };
                let step = if matches!(*look, "scribe" | "host") { 2 } else { beat as usize % 8 };
                Extra { look, x, y, up, dir: (dir + turn) % 8, step }
            })
            .collect();
        if d.id == "wrestling_ground" {
            let (x, y, dir) = lap(self.time * 0.42 + b.at.x as f32);
            let (x, y) = at(x, y);
            out.push(Extra { look: "runner", x, y, up, dir, step: (self.time * 12.0) as usize % 8 });
        }
        out
    }

    pub(crate) fn extra(&self, list: &mut DrawList, a: &Assets, e: &Extra) {
        let z = self.cam.zoom;
        let (x, y) = self.cam.project(list.size, e.x, e.y);
        let y = y - (e.up * art_height(self.cam.tile_width())) as i32;
        let name = format!("walker/{}/{}/{}", e.look, e.dir, e.step);
        for name in [format!("shadow/{name}"), name] {
            if let Some(s) = a.sprite(z, &name) {
                list.sprite(s, x, y, WHITE);
            }
        }
    }
}

/// Pixels per tile of height, for tiles this wide.
fn art_height(tile: i32) -> f32 {
    tile as f32 * 0.612_4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_runner_stays_on_the_court_and_never_jumps() {
        let mut last = lap(0.0);
        for i in 1..=400 {
            let p = lap(i as f32 * 0.02);
            assert!((0.95..2.7).contains(&p.0) && (0.95..2.7).contains(&p.1));
            assert!((p.0 - last.0).abs() + (p.1 - last.1).abs() < 0.07, "{last:?} to {p:?}");
            last = p;
        }
    }
    #[test]
    fn shows_are_held_at_buildings_that_exist() {
        let defs = data::defs().unwrap();
        for id in ["stage", "wrestling_ground", "letters_court", "banquet_hall", "singers_school"] {
            let size = defs.buildings[defs.find(id).unwrap()].size as f32;
            let (_, places) = show(id);
            assert!(!places.is_empty());
            assert!(places.iter().all(|p| p.1 < size && p.2 < size), "{id}");
        }
    }
}
