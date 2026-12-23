//! Renders everything and packs it into one atlas per zoom level.
use crate::trace::*;
use crate::{models, people, tiles, uiart};
use rayon::prelude::*;
use std::fmt::Write;

pub const PAGE: usize = 2048;
/// Tile widths of the zoom levels.
pub const TILES: [usize; 3] = [32, 64, 128];

/// Pictures at the three zooms. Interface art skips the smallest.
type Entry = (String, [Option<Picture>; 3]);

fn world(name: String, p: Picture) -> Entry {
    let p = p.trimmed();
    let h = p.half();
    let q = h.half();
    (name, [Some(q), Some(h), Some(p)])
}
type Draw = Box<dyn Fn(&mut Scene) + Send + Sync>;

pub fn entries() -> Vec<Entry> {
    let mut models: Vec<(String, bool, Draw)> = vec![];
    let mut add = |n: String, icon: bool, f: Draw| models.push((n, icon, f));
    for t in 0..8 {
        for v in 0..2 {
            add(format!("house/{t}/{v}"), t == 5 && v == 0, Box::new(move |s| models::house(s, t, v)));
        }
    }
    let staged: &[(&'static str, usize, usize)] = &[
        ("well", 1, 0),
        ("cistern", 4, 3),
        ("fountain", 1, 0),
        ("fishing_quay", 1, 0),
        ("barley_farm", 5, 4),
        ("olive_grove", 1, 0),
        ("goat_fold", 1, 0),
        ("clay_pit", 1, 0),
        ("potter", 1, 0),
        ("oil_press", 1, 0),
        ("granary", 4, 3),
        ("storehouse", 9, 6),
        ("bazaar", 1, 0),
        ("dock", 1, 0),
        ("watchpost", 1, 0),
        ("mason", 1, 0),
        ("healer", 1, 0),
        ("shrine", 1, 0),
        ("temple", 1, 0),
        ("stage", 1, 0),
        ("counting_house", 1, 0),
        ("garden", 3, 0),
        ("paving", 2, 1),
        ("statue", 1, 0),
        ("gatepost", 1, 0),
        ("rubble", 3, 0),
    ];
    for (id, stages, icon) in staged {
        for g in 0..*stages {
            let id = *id;
            add(format!("{id}/{g}"), g == *icon, Box::new(move |s| models::building(s, id, g)));
        }
    }
    for i in 0..7usize {
        add(
            format!("tree/{i}"),
            false,
            Box::new(move |s| {
                s.seed = i as f32;
                match i {
                    0..3 => models::cedar(s, 0.5, 0.5, 1.15 + 0.2 * i as f32, i),
                    3..5 => models::olive(s, 0.5, 0.5, 1.2 + 0.2 * (i - 3) as f32, i),
                    _ => models::palm(s, 0.5, 0.5, 1.0 + 0.25 * (i - 5) as f32, i),
                }
            }),
        );
    }
    for i in 0..5usize {
        add(
            format!("rock/{i}"),
            false,
            Box::new(move |s| {
                s.seed = i as f32;
                models::rock(s, i)
            }),
        );
    }
    for i in 0..6usize {
        add(
            format!("tuft/{i}"),
            false,
            Box::new(move |s| {
                for j in 0..7 + i % 3 {
                    let h = |k: usize| hash(i as i32, j as i32, k as i32);
                    let (x, y) = (0.5 + (h(1) - 0.5) * 0.3, 0.5 + (h(2) - 0.5) * 0.3);
                    if i == 5 {
                        s.ell([x, y, 0.0], [0.05 * (0.6 + h(3)), 0.05, 0.035], Mat::Rock(rgb(0xB5A78E)));
                    } else {
                        s.cone(
                            x,
                            y,
                            0.0,
                            0.1 + 0.1 * h(4),
                            0.014,
                            0.002,
                            Mat::Flat(if i % 2 == 0 { rgb(0x8E9C48) } else { rgb(0xB9A85C) }),
                        );
                    }
                }
            }),
        );
    }
    const KINDS: [&str; 14] = [
        "settler",
        "homeless",
        "emigrant",
        "water_carrier",
        "priest",
        "healer",
        "musician",
        "watchman",
        "mason",
        "tax_clerk",
        "seller",
        "buyer",
        "cart",
        "thief",
    ];
    for k in KINDS {
        for d in 0..8 {
            for f in 0..8 {
                add(format!("walker/{k}/{d}/{f}"), false, Box::new(move |s| people::person(s, k, d, f as f32 / 8.0)));
            }
        }
    }
    for load in ["none", "fish", "barley", "cheese", "clay", "pottery", "olives", "oil"] {
        for d in 0..8 {
            for f in 0..2 {
                let phase = f as f32 / 4.0;
                add(format!("cart/{load}/{d}/{f}"), false, Box::new(move |s| people::cart(s, d, phase, load)));
            }
        }
    }
    for d in 0..8 {
        for f in 0..4 {
            for (n, load) in [("empty", ""), ("full", "x")] {
                add(
                    format!("donkey/{n}/{d}/{f}"),
                    false,
                    Box::new(move |s| {
                        people::donkey(s, d, f as f32 / 4.0, if load.is_empty() { "" } else { "barley" })
                    }),
                );
            }
        }
        for sail in [true, false] {
            let n = if sail { "sail" } else { "moored" };
            add(format!("boat/{n}/{d}"), false, Box::new(move |s| people::ship(s, false, d, sail)));
            add(format!("ship/{n}/{d}"), false, Box::new(move |s| people::ship(s, true, d, sail)));
        }
    }
    let mut out: Vec<Entry> = models
        .par_iter()
        .flat_map(|(name, icon, f)| {
            let mut s = Scene::default();
            f(&mut s);
            let p = s.render(128.0);
            let sh = s.shadow(128.0, &p);
            let mut v = vec![];
            if *icon {
                let id = name.split('/').next().unwrap();
                v.push((format!("icon/{id}"), [None, Some(uiart::icon(&p, 44)), Some(uiart::icon(&p, 88))]));
            }
            v.push(world(format!("shadow/{name}"), sh));
            v.push(world(name.clone(), p));
            v
        })
        .collect();
    let mut tile = |name: String, f: &dyn Fn(usize) -> Picture| out.push((name, TILES.map(|t| Some(f(t)))));
    for p in 0..16 {
        for k in ["sand", "grass", "fertile", "damp", "stone"] {
            tile(format!("ground/{k}/{p}"), &|t| tiles::ground(k, p, t));
        }
        for f in 0..8 {
            tile(format!("sea/{p}/{f}"), &|t| tiles::water(false, p, f, t));
            tile(format!("shallow/{p}/{f}"), &|t| tiles::water(true, p, f, t));
        }
        for m in 1..15 {
            tile(format!("mask/{m}/{p}"), &|t| tiles::mask(m, p, t));
        }
    }
    for links in 0..16 {
        for p in 0..4 {
            tile(format!("road/{links}/{p}"), &|t| tiles::road(false, links, p, t));
            tile(format!("paved/{links}/{p}"), &|t| tiles::road(true, links, p, t));
        }
    }
    tile("blank".into(), &tiles::blank);
    for f in 0..8 {
        out.push(world(format!("flame/{f}"), tiles::flame(f)));
        out.push(world(format!("smoke/{f}"), tiles::smoke(f)));
    }
    let chart = crate::chart::draw();
    out.push(("chart".into(), [None, Some(chart.half()), Some(chart)]));
    for n in uiart::PANELS {
        out.push((format!("ui/{n}"), [None, Some(uiart::panel(n, 0.5)), Some(uiart::panel(n, 1.0))]));
    }
    for n in uiart::SYMBOLS {
        out.push((format!("sign/{n}"), [None, Some(uiart::symbol(n, 0.5)), Some(uiart::symbol(n, 1.0))]));
    }
    out
}

pub struct Atlas {
    pub pages: Vec<Vec<u8>>,
    /// One line per sprite: name, page, x, y, width, height, offset x, offset y.
    pub index: String,
}

pub fn pack(entries: &[Entry], zoom: usize) -> Atlas {
    let mut items: Vec<(&str, &Picture)> =
        entries.iter().filter_map(|(n, p)| Some((n.as_str(), p[zoom].as_ref()?))).collect();
    items.sort_by_key(|(n, p)| (std::cmp::Reverse(p.h), *n));
    let mut pages: Vec<Vec<u8>> = vec![];
    let mut index = String::new();
    let (mut x, mut y, mut row) = (PAGE, PAGE, 0);
    for (name, p) in items {
        if x + p.w + 1 > PAGE {
            x = 0;
            y += row;
            row = p.h + 1;
        }
        if y + p.h + 1 > PAGE {
            pages.push(vec![0; PAGE * PAGE * 4]);
            (x, y, row) = (0, 0, p.h + 1);
        }
        let page = pages.last_mut().unwrap();
        for (j, line) in p.bytes().chunks(p.w * 4).enumerate() {
            let at = ((y + j) * PAGE + x) * 4;
            page[at..at + line.len()].copy_from_slice(line);
        }
        writeln!(index, "{name} {} {x} {y} {} {} {} {}", pages.len() - 1, p.w, p.h, p.ox, p.oy).unwrap();
        x += p.w + 1;
    }
    Atlas { pages, index }
}
