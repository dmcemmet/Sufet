//! The small map in the corner.
use super::*;

/// Where the tiles of a map lie on the small one, in pixels of the screen.
struct Small {
    area: Rect,
    tiles: i32,
}
impl Small {
    fn new(r: Rect, k: i32, m: &TileMap) -> Small {
        Small { area: rect(r.x * k, r.y * k, r.w * k, r.h * k), tiles: m.w.max(m.h) as i32 }
    }
    fn at(&self, x: i32, y: i32) -> (i32, i32) {
        let (r, n) = (self.area, 2 * self.tiles);
        (r.x + r.w / 2 + (x - y) * r.w / n, r.y + (x + y) * r.h / n)
    }
}

impl Game {
    pub(crate) fn minimap_rect(&self) -> Rect {
        rect(self.units().0 - SIDE + 12, 10, 212, 106)
    }
    /// Every tile as a dot. `building` colours the tiles that have one.
    pub(crate) fn draw_land(&self, pen: &mut Pen, r: Rect, m: &TileMap, building: impl Fn(Id) -> Option<Rgba>) {
        pen.p.frame("inset", rect(r.x - 6, r.y - 6, r.w + 12, r.h + 12));
        let k = pen.p.scale;
        let small = Small::new(r, k, m);
        let (n, rw, rh) = (small.tiles, small.area.w, small.area.h);
        let cell = rect(0, 0, rw / (2 * n) * 2 + 1, rh / (2 * n) + k + 1);
        // Tiles are smaller than pixels, so they are laid out here first.
        let edge = (cell.w, cell.h);
        let (wide, tall) = ((rw + 2 * edge.0) as usize, (rh + 2 * edge.1) as usize);
        let mut px = vec![[0; 4]; wide * tall];
        for y in 0..m.h {
            for x in 0..m.w {
                let i = m.i(pos(x, y));
                let c: Rgba = if let Some(c) = m.building[i].and_then(&building) {
                    c
                } else if m.road[i] {
                    [214, 190, 140, 255]
                } else {
                    match m.terrain[i] {
                        Terrain::Deep => [26, 78, 108, 255],
                        Terrain::Shallow => [64, 140, 156, 255],
                        Terrain::Sand => [220, 198, 146, 255],
                        Terrain::Rock => match m.ore[i] {
                            Some(Good::Copper) => [70, 150, 110, 255],
                            Some(Good::IronOre) => [168, 78, 48, 255],
                            Some(_) => [214, 220, 226, 255],
                            None => [150, 136, 116, 255],
                        },
                        _ if m.is_clay(i) => [186, 122, 84, 255],
                        Terrain::Fertile => [96, 130, 56, 255],
                        Terrain::Grass if m.tree[i] => [72, 96, 46, 255],
                        Terrain::Grass if m.groundwater[i] => [104, 146, 92, 255],
                        Terrain::Grass => [140, 150, 82, 255],
                    }
                };
                let (sx, sy) = small.at(x as i32, y as i32);
                let (sx, sy) = ((sx - r.x * k - cell.w / 2 + edge.0) as usize, (sy - r.y * k + edge.1) as usize);
                for row in px.chunks_exact_mut(wide).skip(sy).take(cell.h as usize) {
                    row[sx..sx + cell.w as usize].fill(c);
                }
            }
        }
        pen.p.list.mosaic(r.x * k - edge.0, r.y * k - edge.1, wide, &px);
    }

    pub(crate) fn draw_minimap(&self, pen: &mut Pen, w: &World) {
        let r = self.minimap_rect();
        self.draw_land(pen, r, &w.map, |id| {
            let b = w.buildings.get(id)?;
            Some(if b.burning > 0 {
                [255, 80, 20, 255]
            } else if b.house.is_some() {
                [244, 226, 190, 255]
            } else {
                match self.defs.b(b.def).category {
                    Category::Food | Category::Storage => [226, 160, 60, 255],
                    Category::Water => [90, 190, 230, 255],
                    Category::Industry | Category::Raw => [190, 90, 50, 255],
                    Category::Army => [150, 30, 30, 255],
                    Category::Works => [246, 200, 70, 255],
                    Category::Beauty => [120, 190, 90, 255],
                    _ => [200, 110, 190, 255],
                }
            })
        });
        let k = pen.p.scale;
        let small = Small::new(r, k, &w.map);
        // The part of the map on screen.
        let size = self.size();
        let mid = |x, y| {
            let p = self.cam.pick(size, x, y);
            small.at(p.x as i32, p.y as i32)
        };
        let (a, b) = (mid(0, 0), mid(size.0 - SIDE * k, size.1));
        let lim = small.area;
        let within = |(x, y): (i32, i32)| (x.clamp(lim.x, lim.x + lim.w), y.clamp(lim.y, lim.y + lim.h));
        let ((x0, y0), (x1, y1)) = (within(a), within(b));
        for (x, y, w, h) in
            [(x0, y0, x1 - x0, k), (x0, y1 - k, x1 - x0, k), (x0, y0, k, y1 - y0), (x1 - k, y0, k, y1 - y0)]
        {
            pen.p.list.fill(rect(x, y, w, h), [255, 240, 170, 255]);
        }
        pen.hit(r, Act::Minimap, "minimap", "");
        // The land is a diamond, which leaves the corners free.
        let mut zoom = |x: i32, sign: &str, by: i32, key: &str, tip: String| {
            pen.sign(rect(x, r.y + r.h - 24, 26, 24), sign, Act::Zoom(by), key, &tip, false);
        };
        zoom(r.x, "minus", -1, "zoom:out", t!("Farther away ({key})", key = self.cap("farther")));
        zoom(r.x + r.w - 26, "plus", 1, "zoom:in", t!("Closer ({key})", key = self.cap("closer")));
    }
}
