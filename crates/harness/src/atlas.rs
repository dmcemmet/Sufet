//! Many generated maps side by side, for judging the generator.
use data::mapgen::{Land, Plan};
use data::survey::{Survey, survey};
use sim::*;

pub struct Sheet {
    pub plan: Plan,
    pub map: TileMap,
    pub offers: Survey,
}
impl Sheet {
    /// Whether a town can live there and has some choice of where.
    pub fn good(&self) -> bool {
        let s = &self.offers;
        s.hearts.len() >= 40 && s.docks >= 6 && s.shoals > 0 && s.dug.iter().all(|d| d.1 > 0)
    }
}
impl std::fmt::Display for Sheet {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let (p, s) = (self.plan, &self.offers);
        let dug: Vec<String> = s.dug.iter().map(|d| d.1.to_string()).collect();
        write!(
            f,
            "{:12} {:3} seed {:<4} town sites {:5}, open {:5}, damp {:4}, fields {:4}, trees {:4}, docks {:3}, shoals {}, dug {}{}",
            format!("{:?}", p.land),
            p.size,
            p.seed,
            s.hearts.len(),
            s.open,
            s.damp,
            s.fields,
            s.trees,
            s.docks,
            s.shoals,
            dug.join("/"),
            if self.good() { "" } else { "  POOR" }
        )
    }
}

/// Every land at each of these sizes, `count` seeds of each.
pub fn atlas(sizes: &[usize], seed: u32, count: u32) -> Vec<Sheet> {
    let defs = data::defs().expect("the data files are valid");
    let plans: Vec<Plan> = Land::ALL
        .into_iter()
        .flat_map(|land| sizes.iter().flat_map(move |size| (seed..seed + count).map(move |s| (land, *size, s))))
        .map(|(land, size, seed)| Plan { land, size, seed })
        .collect();
    let draw = |plan: &Plan| {
        let w = data::ours().expect("our data is valid").free(*plan, 0, false).expect("every plan gives a map");
        Sheet { plan: *plan, offers: survey(&defs, &w), map: w.map }
    };
    let part = plans.len().div_ceil(4).max(1);
    std::thread::scope(|s| {
        let work: Vec<_> =
            plans.chunks(part).map(|c| s.spawn(move || c.iter().map(draw).collect::<Vec<_>>())).collect();
        work.into_iter().flat_map(|w| w.join().expect("a map")).collect()
    })
}

fn color(m: &TileMap, i: usize) -> [u8; 3] {
    match m.terrain[i] {
        _ if m.shoals.contains(&m.at(i)) => [240, 240, 255],
        _ if m.road[i] => [250, 230, 180],
        Terrain::Deep => [26, 78, 108],
        Terrain::Shallow => [64, 140, 156],
        Terrain::Sand => [220, 198, 146],
        Terrain::Rock if m.ore[i].is_some() => [220, 60, 40],
        Terrain::Rock => [128, 116, 100],
        _ if m.is_clay(i) => [196, 112, 66],
        Terrain::Fertile => [86, 130, 46],
        Terrain::Grass if m.tree[i] => [40, 74, 36],
        Terrain::Grass if m.groundwater[i] => [104, 160, 150],
        Terrain::Grass => [160, 164, 92],
    }
}
/// The maps as pictures, `across` in a row, each at a scale that fills its square.
pub fn sheet(maps: &[Sheet], across: usize) -> image::RgbImage {
    const SIDE: u32 = 168;
    let rows = maps.len().div_ceil(across) as u32;
    let mut img = image::RgbImage::new(across as u32 * SIDE, rows * SIDE);
    for (n, s) in maps.iter().enumerate() {
        let (ox, oy) = ((n % across) as u32 * SIDE, (n / across) as u32 * SIDE);
        let side = SIDE - 6;
        for y in 0..side {
            for x in 0..side {
                let at = |v: u32, n: i16| (v * n as u32 / side) as usize;
                let i = at(y, s.map.h) * s.map.w as usize + at(x, s.map.w);
                img.put_pixel(ox + x, oy + y, image::Rgb(color(&s.map, i)));
            }
        }
    }
    img
}
