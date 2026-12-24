//! What a map offers a city. The generator is judged by this, and so are its tests.
use sim::*;

/// Tiles from the middle of a town to what it needs.
const REACH: i16 = 16;

#[derive(Clone, Debug, Default)]
pub struct Survey {
    /// Tiles that settlers reach on foot, and those of them that are damp or fertile.
    pub open: i32,
    pub damp: i32,
    pub fields: i32,
    /// Places for a trade dock, on water that leads to the sea and ground that settlers reach.
    pub docks: i32,
    pub shoals: i32,
    pub trees: i32,
    /// Places for each building that needs rock, clay or trees.
    pub dug: Vec<(String, i32)>,
    /// Tiles from which a whole town is in reach: room for its houses, wells,
    /// fields and a dock.
    pub hearts: Vec<Pos>,
}

/// Sums over rectangles.
struct Sums(usize, Vec<i32>);
impl Sums {
    fn new(w: usize, tiles: &[bool]) -> Sums {
        let (w, h) = (w + 1, tiles.len() / w);
        let mut v = vec![0; w * (h + 1)];
        for y in 1..=h {
            for x in 1..w {
                v[y * w + x] = v[(y - 1) * w + x] + v[y * w + x - 1] - v[(y - 1) * w + x - 1]
                    + tiles[(y - 1) * (w - 1) + x - 1] as i32;
            }
        }
        Sums(w, v)
    }
    fn round(&self, p: Pos, r: i16) -> i32 {
        let (w, h) = (self.0, self.1.len() / self.0);
        let cut = |v: i16, n: usize| (v.max(0) as usize).min(n - 1);
        let (x0, y0, x1, y1) = (cut(p.x - r, w), cut(p.y - r, h), cut(p.x + r + 1, w), cut(p.y + r + 1, h));
        self.1[y1 * w + x1] - self.1[y0 * w + x1] - self.1[y1 * w + x0] + self.1[y0 * w + x0]
    }
}

/// The ground of a map `w` tiles wide, as a town sees it.
pub(crate) struct Ground {
    pub open: Vec<bool>,
    pub damp: Vec<bool>,
    pub fields: Vec<bool>,
    pub docks: Vec<bool>,
}
impl Ground {
    /// Where a whole town is in reach.
    pub fn hearts(&self, w: usize) -> Vec<usize> {
        let sums = [
            (Sums::new(w, &self.open), 12, 380),
            (Sums::new(w, &self.damp), 12, 12),
            (Sums::new(w, &self.fields), REACH, 40),
            (Sums::new(w, &self.docks), REACH + 6, 1),
        ];
        let at = |i: usize| pos((i % w) as i16, (i / w) as i16);
        let whole = |i: &usize| self.open[*i] && sums.iter().all(|(s, r, least)| s.round(at(*i), *r) >= *least);
        (0..self.open.len()).filter(whole).collect()
    }
}

/// Look over the land of a world on which nothing has been built.
pub fn survey(defs: &Defs, w: &World) -> Survey {
    let m = &w.map;
    let (sea, land) = (m.sea(), m.flood(m.land_entry, false, |p| m.is_open(p)));
    let all = || (0..m.terrain.len()).map(|i| m.at(i));
    let walked = |p: Pos| land.dist(m, p).is_some();
    let beside = |p: Pos, size: i16| ring(p, size, 1).into_iter().any(walked);
    let def = |id: &str| &defs.buildings[defs.find(id).expect("a building")];
    let open: Vec<bool> = all().map(walked).collect();
    let dock = def("dock");
    let docks: Vec<bool> = all()
        .map(|p| {
            w.can_place(dock, p).is_ok()
                && beside(p, dock.size)
                && ring(p, dock.size, 1).into_iter().any(|q| sea.dist(m, q).is_some())
        })
        .collect();
    let dug =
        ["clay_pit", "copper_mine", "iron_mine", "silver_mine", "quarry", "woodcutters", "royal_tomb"].map(|id| {
            let d = def(id);
            (id.to_string(), all().filter(|p| w.can_place(d, *p).is_ok() && beside(*p, d.size)).count() as i32)
        });
    let tiles = 0..m.terrain.len();
    let ground = Ground {
        damp: tiles.clone().map(|i| open[i] && m.groundwater[i]).collect(),
        fields: tiles.map(|i| open[i] && m.terrain[i] == Terrain::Fertile).collect(),
        open,
        docks,
    };
    let count = |v: &[bool]| v.iter().filter(|t| **t).count() as i32;
    Survey {
        open: count(&ground.open),
        damp: count(&ground.damp),
        fields: count(&ground.fields),
        docks: count(&ground.docks),
        shoals: m.shoals.iter().filter(|p| sea.dist(m, **p).is_some()).count() as i32,
        trees: all().filter(|p| walked(*p) && m.tree[m.i(*p)]).count() as i32,
        dug: dug.into(),
        hearts: ground.hearts(m.w as usize).into_iter().map(|i| m.at(i)).collect(),
    }
}
