//! A contact sheet of models: `cargo run --release -p art --example sheet -- houses out/a.png`
use art::{models, people, trace::*};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    // A third argument draws larger than the game does, to judge the models.
    let scale = a.get(3).map_or(128.0, |k| k.parse().unwrap());
    let mut pics = vec![];
    let mut one = |f: &dyn Fn(&mut Scene)| {
        let mut s = Scene::default();
        f(&mut s);
        let p = s.render(scale);
        let sh = s.shadow(scale, &p);
        pics.push((p, sh));
    };
    match a[1].as_str() {
        "houses" => {
            for t in 0..8 {
                for v in 0..2 {
                    one(&|s| models::house(s, t, v));
                }
            }
        }
        "game" => {
            use art::game::{Gait::*, *};
            for k in GAME {
                for g in [Walk(0.0), Walk(0.25), Run(0.0), Run(0.25), Run(0.5), Run(0.75), Graze(true), Fallen] {
                    one(&|s| animal(s, k, 1, g));
                }
            }
            for k in ["hunter", "hunter_draws", "hunter_laden", "merchant"] {
                for (d, f) in [(1, 0.0), (1, 0.6), (3, 0.3), (5, 0.3)] {
                    one(&|s| art::figure::person(s, k, d, f));
                }
            }
        }
        "crops" => {
            for (id, n) in [
                ("wheat_field", 5),
                ("vegetable_garden", 1),
                ("fig_orchard", 2),
                ("vineyard", 2),
                ("date_grove", 2),
                ("hunters_lodge", 1),
                ("luxury_market", 1),
            ] {
                (0..n).for_each(|i| one(&|s| models::building(s, id, i)));
            }
        }
        // Any buildings of the realm, by name, finished: `sheet realm out/a.png 128 palace`.
        "realm" => a[4..].iter().for_each(|id| one(&|s| models::building(s, id, 4))),
        // Columns of the views, two, five and eight drums high.
        "meters" => {
            use art::meters::*;
            for n in [2, 5, 8] {
                one(&|s| {
                    base(s);
                    let up = |i: i32| [0.0, 0.0, (BASE + DRUM * i as f32) / Z_PX];
                    (0..n).for_each(|i| s.at(0.0, up(i), 1.0, drum));
                    s.at(0.0, up(n), 1.0, capital);
                });
            }
        }
        "rocks" => {
            for k in ["low", "mid", "peak", "great"] {
                (0..10).for_each(|i| one(&|s| models::rock(s, k, i)));
            }
        }
        "ores" => {
            for k in ["copper", "ironore", "silverore"] {
                (0..art::realm::ORES).for_each(|i| one(&|s| art::realm::ore(s, k, i)));
            }
        }
        "people" => {
            for k in ["scribe", "athlete", "host", "woodcutter", "spearman", "archer", "raider"] {
                for d in 0..8 {
                    one(&|s| art::figure::person(s, k, d, d as f32 / 8.0));
                }
            }
        }
        "heroes" => {
            for k in ["aqhat", "pughat", "iolaos", "kadmos"] {
                for d in [1, 0, 2, 5] {
                    one(&|s| art::figure::person(s, k, d, 0.12));
                }
            }
        }
        "beasts" => {
            for k in art::beasts::BEASTS {
                for (d, f) in [(1, 0.1), (0, 0.4), (5, 0.8)] {
                    one(&|s| art::beasts::beast(s, k, d, Some(f)));
                }
                one(&|s| art::beasts::beast(s, k, 1, None));
            }
        }
        "one" => {
            // `name` faces the viewer; `name:4` faces that eighth of the compass.
            for k in a[4..].iter() {
                let (k, d) = k.split_once(':').map_or((k.as_str(), 1), |(k, d)| (k, d.parse().unwrap()));
                one(&|s| art::figure::person(s, k, d, 0.12));
            }
        }
        "faces" => {
            for k in ["settler", "water_carrier", "priest", "tax_clerk", "mason", "spearman", "archer", "host"] {
                one(&|s| art::figure::person(s, k, 1, 0.12));
            }
            for f in 0..4 {
                one(&|s| art::figure::person(s, "porter", 2, f as f32 / 4.0));
                one(&|s| art::figure::person(s, "seller", 0, f as f32 / 4.0));
            }
        }
        "ships" => {
            for d in 0..4 {
                one(&|s| people::ship(s, false, false, d, d % 2 == 0));
                one(&|s| people::ship(s, true, false, d, d % 2 == 0));
                one(&|s| people::ship(s, true, true, d, d % 2 == 1));
                one(&|s| people::galley(s, d % 2 == 1, d, d < 2));
            }
        }
        "galleys" => {
            for d in 0..8 {
                one(&|s| people::galley(s, d > 3, d, d % 2 == 0));
            }
        }
        "nations" => {
            for k in ["egyptian", "assyrian", "greek", "libyan", "philistine", "persian", "roman"] {
                for d in 0..8 {
                    one(&|s| art::figure::person(s, k, d, d as f32 / 8.0));
                }
            }
        }
        "carts" => {
            for d in 0..8 {
                one(&|s| {
                    art::figure::person(s, "cart", d, 0.2);
                    people::cart(s, d, 0.2, "pottery")
                });
                one(&|s| {
                    art::figure::person(s, "buyer", d, 0.2);
                    people::donkey(s, d, 0.2, "fish")
                });
                one(&|s| people::ship(s, false, false, d, true));
                one(&|s| people::ship(s, true, d > 3, d, d % 2 == 0));
            }
        }
        "loads" => {
            for load in
                "copper tin ironore bronze iron weapons stone cedar wool cloth murex purple silverore".split(' ')
            {
                one(&|s| people::cart(s, 1, 0.2, load));
                one(&|s| people::cart(s, 7, 0.2, load));
            }
        }
        list => {
            for id in list.split(',') {
                let (n, st) = id.split_once('/').unwrap_or((id, "0"));
                one(&|s| match n {
                    "barge" => people::barge(s, st.parse().unwrap()),
                    "cedar" => models::cedar(s, 0.5, 0.5, 1.3, 3),
                    "olive" => models::olive(s, 0.5, 0.5, 1.3, 3),
                    "rock" => models::rock(s, "great", 1),
                    "house" => models::house(s, st.parse().unwrap(), 0),
                    "house2" => models::house(s, st.parse().unwrap(), 1),
                    "copper" | "ironore" | "silverore" => art::realm::ore(s, n, 1),
                    _ => models::building(s, n, st.parse().unwrap()),
                });
            }
        }
    }
    let cell = pics.iter().map(|p| (p.0.w, p.0.h)).fold((0, 0), |m, p| (m.0.max(p.0 + 40), m.1.max(p.1 + 10)));
    let cols = (1800 / cell.0).max(1);
    let rows = pics.len().div_ceil(cols);
    let mut img =
        image::RgbImage::from_pixel((cols * cell.0) as u32, (rows * cell.1) as u32, image::Rgb([150, 158, 96]));
    for (i, (p, sh)) in pics.iter().enumerate() {
        let (cx, cy) = ((i % cols * cell.0) as i32 + 5 - p.ox, (i / cols * cell.1) as i32 + 5 - p.oy);
        for q in [sh, p] {
            for y in 0..q.h {
                for x in 0..q.w {
                    let s = q.px[y * q.w + x];
                    let (dx, dy) = (cx + q.ox + x as i32, cy + q.oy + y as i32);
                    if dx < 0 || dy < 0 || dx >= img.width() as i32 || dy >= img.height() as i32 {
                        continue;
                    }
                    let d = img.get_pixel_mut(dx as u32, dy as u32);
                    for c in 0..3 {
                        d.0[c] = (d.0[c] as f32 * (1.0 - s[3]) + s[c] * 255.0 * s[3]) as u8;
                    }
                }
            }
        }
    }
    img.save(&a[2]).unwrap();
}
