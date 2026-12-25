//! The pictures that a Steam library shows: a tall and a wide cover, a banner,
//! and the name alone. They are drawn by the game itself.
use scene::*;
use std::process::Command;

const GOLD: Rgba = [246, 214, 130, 255];
const CREAM: Rgba = [250, 238, 208, 255];

/// The demonstration town in the evening, seen from this tile.
fn town(list: &mut DrawList, assets: &Assets, at: (i16, i16), zoom: usize) {
    let defs = data::defs().expect("our data is valid");
    let mut world = data::demo_town(&defs);
    // Until the streets are busy.
    (0..sim::TICKS_PER_DAY * 2).for_each(|_| world.step(&defs));
    let marks = Marks::default();
    let view = View {
        world: &world,
        defs: &defs,
        cam: Camera::at(sim::pos(at.0, at.1), zoom),
        overlay: Overlay::None,
        time: 3.0,
        between: 0.0,
        marks: &marks,
        weather: false,
        light: true,
        safe: false,
    };
    view.draw(list, assets);
}

/// The name of the game and what it is about, `mid` being the middle.
fn title(p: &mut Painter, mid: i32, y: i32, wide: i32) {
    for (d, c) in [(5, [10, 5, 2, 110]), (3, [10, 5, 2, 210]), (0, GOLD)] {
        p.name_mid(Style::Huge, mid + d, y + d, wide, c, "SUFET");
    }
    let under = "Cities of the Purple Dye"; // words: skip
    p.text_mid(Style::Head, mid + 1, y + 113, [10, 5, 2, 220], under);
    p.text_mid(Style::Head, mid, y + 112, CREAM, under);
}

fn shade(p: &mut Painter, w: i32, from: i32, to: i32) {
    for y in from.min(to)..from.max(to) {
        let far = (y - to).abs() * 220 / (from - to).abs();
        p.fill(Rect { x: 0, y, w, h: 1 }, [18, 8, 6, far as u8]);
    }
}

fn save(name: &str, (w, h): (i32, i32), px: &[u8]) {
    image::save_buffer(name, px, w as u32, h as u32, image::ExtendedColorType::Rgba8).expect("write picture");
}

fn photograph(name: &str, assets: &Assets, list: &DrawList) {
    let from = format!("out/{name}.png");
    save(&from, list.size, &raster::render(&assets.pages, list));
    let to = format!("assets/steam/{name}.jpg");
    let ok = Command::new("ffmpeg")
        .args(["-y", "-loglevel", "error", "-i", &from, "-q:v", "3", "-fflags", "+bitexact", &to])
        .status()
        .expect("run ffmpeg");
    assert!(ok.success(), "ffmpeg failed on {name}");
}

pub fn make() {
    let assets = Assets::load();
    for d in ["assets/steam", "out"] {
        std::fs::create_dir_all(d).expect("create the folder");
    }
    // Text is laid out in units of `scale` pixels.
    for (name, size, at, zoom, scale, top) in [
        ("cover", (600, 900), (34, 34), 2, 1, 40),
        ("wide", (920, 430), (38, 38), 1, 1, 250),
        ("hero", (1920, 620), (38, 38), 2, 1, 0),
    ] {
        let mut list = DrawList::new(size.0, size.1);
        town(&mut list, &assets, at, zoom);
        let mut p = Painter::new(&mut list, &assets, scale);
        match name {
            // Steam lays the name over the banner by itself.
            "hero" => shade(&mut p, size.0, size.1, size.1 / 3),
            "wide" => shade(&mut p, size.0, size.1, size.1 / 4),
            _ => shade(&mut p, size.0, 0, size.1 / 2),
        }
        if top > 0 {
            title(&mut p, size.0 / 2, top, 460);
        }
        photograph(name, &assets, &list);
    }
    // On nothing: how far black and white show through tells how thick the paint is.
    let size = (500, 160);
    let on = |c: u8| {
        let mut list = DrawList::new(size.0, size.1);
        let mut p = Painter::new(&mut list, &assets, 1);
        p.fill(Rect { x: 0, y: 0, w: size.0, h: size.1 }, [c, c, c, 255]);
        title(&mut p, size.0 / 2, 12, 460);
        raster::render(&assets.pages, &list)
    };
    let (black, white) = (on(0), on(255));
    let px: Vec<u8> = black
        .chunks(4)
        .zip(white.chunks(4))
        .flat_map(|(b, w)| {
            let thick = 255 - (0..3).map(|i| w[i].saturating_sub(b[i])).max().unwrap_or(0) as u32;
            let part = |i: usize| (b[i] as u32 * 255).checked_div(thick).unwrap_or(0).min(255) as u8;
            [part(0), part(1), part(2), thick as u8]
        })
        .collect();
    save("assets/steam/logo.png", size, &px);
}
