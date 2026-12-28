//! Renders everything and packs it into one atlas per zoom level.
use crate::game::{self, Gait};
use crate::trace::*;
use crate::{beasts, cache, chart, figure, models, people, realm, tiles, uiart};
use rayon::prelude::*;
use std::fmt::Write;

pub const PAGE: usize = 2048;
/// Tile widths of the zoom levels.
pub const TILES: [usize; 3] = [32, 64, 128];

/// Pictures at the three zooms. Interface art skips the smallest.
pub struct Entry {
    name: String,
    at: [Option<Picture>; 3],
    /// The smaller ones are the largest made half as large, and half again. They
    /// are not kept in files: the game makes them itself as it starts.
    halved: bool,
}
/// Drawn anew for each zoom.
fn drawn(name: String, at: [Option<Picture>; 3]) -> Entry {
    Entry { name, at, halved: false }
}
/// Interface art, drawn at its largest.
fn shown(name: String, p: Picture) -> Entry {
    Entry { name, at: [None, Some(p.half()), Some(p)], halved: true }
}

fn world(name: String, p: Picture) -> Entry {
    let p = p.trimmed();
    let h = p.half();
    let q = h.half();
    Entry { name, at: [Some(q), Some(h), Some(p)], halved: true }
}
type Draw = Box<dyn Fn(&mut Scene) + Send + Sync>;

pub fn entries() -> Vec<Entry> {
    let mut models: Vec<(String, bool, Draw)> = vec![];
    let mut add = |n: String, icon: bool, f: Draw| models.push((n, icon, f));
    for t in 0..13 {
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
        ("wheat_field", 5, 4),
        ("flax_field", 5, 3),
        ("vegetable_garden", 1, 0),
        ("fig_orchard", 2, 1),
        ("vineyard", 2, 1),
        ("date_grove", 2, 1),
        ("hunters_lodge", 1, 0),
        ("goat_fold", 1, 0),
        ("clay_pit", 1, 0),
        ("potter", 1, 0),
        ("oil_press", 1, 0),
        ("granary", 4, 3),
        ("storehouse", 9, 6),
        ("bazaar", 1, 0),
        ("luxury_market", 1, 0),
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
        ("woodcutters", 1, 0),
        ("quarry", 1, 0),
        ("copper_mine", 1, 0),
        ("iron_mine", 1, 0),
        ("silver_mine", 1, 0),
        ("sheepfold", 1, 0),
        ("murex_landing", 1, 0),
        ("foundry", 1, 0),
        ("bloomery", 1, 0),
        ("bronzesmith", 1, 0),
        ("blacksmith", 1, 0),
        ("weaver", 1, 0),
        ("linen_weaver", 1, 0),
        ("robe_maker", 1, 0),
        ("dyeworks", 1, 0),
        ("mint", 1, 0),
        ("shipyard", 1, 0),
        ("temple_astarte", 1, 0),
        ("temple_eshmun", 1, 0),
        ("temple_baal", 1, 0),
        ("wrestling_ground", 1, 0),
        ("hero_hall", 1, 0),
        ("scribal_school", 1, 0),
        ("letters_court", 1, 0),
        ("singers_school", 1, 0),
        ("banquet_hall", 1, 0),
        ("palms", 3, 1),
        ("pillar", 1, 0),
        ("sphinx", 1, 0),
        ("lotus_pool", 1, 0),
        ("pavilion", 1, 0),
        ("stele", 1, 0),
        ("barracks", 1, 0),
        ("arsenal", 1, 0),
        ("tower", 1, 0),
        ("wall", 1, 0),
        ("great_house", 1, 0),
        ("great_temple", 5, 4),
        ("great_temple_eshmun", 5, 4),
        ("palace", 4, 3),
        ("mole", 4, 3),
        ("royal_tomb", 4, 3),
        ("water_boats", 1, 0),
        ("ferry", 1, 0),
        ("square", 1, 0),
        ("altar", 1, 0),
        ("avenue", 4, 0),
        ("bridge", 2, 0),
    ];
    for (id, stages, icon) in staged {
        for g in 0..*stages {
            let id = *id;
            add(format!("{id}/{g}"), g == *icon, Box::new(move |s| models::building(s, id, g)));
        }
    }
    for i in 0..9usize {
        add(
            format!("tree/{i}"),
            false,
            Box::new(move |s| {
                s.seed = i as f32;
                match i {
                    0..3 => models::cedar(s, 0.5, 0.5, 1.2 + 0.15 * i as f32, i),
                    3..5 => models::olive(s, 0.5, 0.5, 1.2 + 0.2 * (i - 3) as f32, i),
                    7.. => models::cypress(s, 0.5, 0.5, 1.1 + 0.25 * (i - 7) as f32, i),
                    _ => models::palm(s, 0.5, 0.5, 1.0 + 0.25 * (i - 5) as f32, i),
                }
            }),
        );
    }
    for (kind, n) in models::ROCKS {
        for i in 0..n {
            add(format!("rock/{kind}/{i}"), false, Box::new(move |s| models::rock(s, kind, i)));
        }
    }
    for ore in ["copper", "ironore", "silverore"] {
        for i in 0..realm::ORES {
            add(format!("ore/{ore}/{i}"), false, Box::new(move |s| realm::ore(s, ore, i)));
        }
    }
    for i in 0..10usize {
        add(
            format!("tuft/{i}"),
            false,
            Box::new(move |s| {
                for j in 0..7 + i % 3 {
                    let h = |k: usize| hash(i as i32, j as i32, k as i32);
                    let (x, y) = (0.5 + (h(1) - 0.5) * 0.3, 0.5 + (h(2) - 0.5) * 0.3);
                    let flower = match i {
                        6 => Some(rgb(0xC23B2E)),
                        7 => Some(rgb(0xE6C64A)),
                        8 => Some(rgb(0x9A6FA8)),
                        _ => None,
                    };
                    if i == 5 || (i == 9 && j < 4) {
                        s.ell([x, y, 0.0], [0.05 * (0.6 + h(3)), 0.05, 0.035], Mat::Rock(rgb(0xB5A78E)));
                    } else if let Some(c) = flower {
                        let z = 0.07 + 0.06 * h(4);
                        s.cone(x, y, 0.0, z, 0.009, 0.006, Mat::Flat(rgb(0x6F8A3C)));
                        s.ell([x, y, z], [0.022, 0.022, 0.015], Mat::Flat(c));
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
    const KINDS: [&str; 49] = [
        "aqhat",
        "pughat",
        "iolaos",
        "kadmos",
        "dancer",
        "drummer",
        "wrestler",
        "runner",
        "pupil",
        "flutist",
        "acolyte",
        "citizen",
        "matron",
        "jar_woman",
        "basket_woman",
        "basket_boy",
        "townsman",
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
        "merchant",
        "buyer",
        "cart",
        "thief",
        "scribe",
        "athlete",
        "host",
        "woodcutter",
        "hunter",
        "hunter_draws",
        "hunter_laden",
        "spearman",
        "archer",
        "raider",
        "egyptian",
        "assyrian",
        "greek",
        "libyan",
        "philistine",
        "persian",
        "roman",
    ];
    for k in KINDS {
        for d in 0..8 {
            for f in 0..8 {
                add(format!("walker/{k}/{d}/{f}"), false, Box::new(move |s| figure::person(s, k, d, f as f32 / 8.0)));
            }
        }
    }
    add("meter/base".into(), false, Box::new(crate::meters::base));
    add("meter/drum".into(), false, Box::new(crate::meters::drum));
    add("meter/capital".into(), false, Box::new(crate::meters::capital));
    for k in game::GAME {
        for d in 0..8 {
            for f in 0..4 {
                let t = f as f32 / 4.0;
                add(format!("game/{k}/walk/{d}/{f}"), false, Box::new(move |s| game::animal(s, k, d, Gait::Walk(t))));
                add(format!("game/{k}/run/{d}/{f}"), false, Box::new(move |s| game::animal(s, k, d, Gait::Run(t))));
            }
            for f in 0..2 {
                let gait = Gait::Graze(f == 0);
                add(format!("game/{k}/graze/{d}/{f}"), false, Box::new(move |s| game::animal(s, k, d, gait)));
            }
            add(format!("game/{k}/fallen/{d}"), false, Box::new(move |s| game::animal(s, k, d, Gait::Fallen)));
        }
    }
    for k in beasts::BEASTS {
        for d in 0..8 {
            for f in 0..4 {
                let phase = Some(f as f32 / 4.0);
                add(format!("beast/{k}/{d}/{f}"), false, Box::new(move |s| beasts::beast(s, k, d, phase)));
            }
        }
        add(format!("beast/{k}/asleep"), false, Box::new(move |s| beasts::beast(s, k, 1, None)));
    }
    let loads = "none fish barley cheese clay pottery olives oil copper tin ironore bronze iron weapons stone cedar \
                 wool cloth murex purple silverore meat wheat vegetables figs grapes dates flax linen robes";
    for load in loads.split_whitespace() {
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
        add(format!("barge/{d}"), false, Box::new(move |s| people::barge(s, d)));
        for sail in [true, false] {
            let n = if sail { "sail" } else { "moored" };
            add(format!("boat/{n}/{d}"), false, Box::new(move |s| people::ship(s, false, false, d, sail)));
            add(format!("ship/{n}/{d}"), false, Box::new(move |s| people::ship(s, true, false, d, sail)));
            add(format!("galley/{n}/{d}"), false, Box::new(move |s| people::galley(s, false, d, sail)));
            add(format!("foe/{n}/{d}"), false, Box::new(move |s| people::galley(s, true, d, sail)));
            add(format!("own/{n}/{d}"), false, Box::new(move |s| people::ship(s, true, true, d, sail)));
        }
    }
    let mut out: Vec<Entry> = models
        .par_iter()
        .flat_map(|(name, icon, f)| {
            let mut s = Scene::default();
            f(&mut s);
            let (p, sh) = cache::picture(&mut s);
            let mut v = vec![];
            if *icon {
                let id = name.split('/').next().unwrap();
                v.push(drawn(format!("icon/{id}"), [None, Some(uiart::icon(&p, 44)), Some(uiart::icon(&p, 88))]));
                v.push(drawn(format!("small/{id}"), [None, Some(uiart::icon(&p, 28)), Some(uiart::icon(&p, 56))]));
            }
            v.push(world(format!("shadow/{name}"), sh));
            v.push(world(name.clone(), p));
            v
        })
        .collect();
    let mut tile = |name: String, f: &dyn Fn(usize) -> Picture| out.push(drawn(name, TILES.map(|t| Some(f(t)))));
    for p in 0..16 {
        for k in ["sand", "grass", "fertile", "damp", "stone", "clay"] {
            for v in 0..tiles::VERSIONS {
                tile(format!("ground/{k}/{p}/{v}"), &|t| tiles::ground(k, p, v, t));
            }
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
    out.push(world("cloud/0".into(), tiles::cloud()));
    for (n, stork) in [("gull", false), ("stork", true)] {
        for d in 0..8 {
            for f in 0..4 {
                out.push(world(format!("bird/{n}/{d}/{f}"), tiles::bird(stork, d, f)));
            }
        }
    }
    for f in 0..4 {
        (0..8).for_each(|d| out.push(world(format!("fish/{d}/{f}"), tiles::fish(d, f))));
    }
    for f in 0..5 {
        (0..2).for_each(|left| out.push(world(format!("leap/{left}/{f}"), tiles::leap(left == 1, f))));
    }
    (0..6).for_each(|f| out.push(world(format!("ring/{f}"), tiles::ring(f))));
    for v in 0..3 {
        out.push(world(format!("crest/{v}"), tiles::crest(v)));
        out.push(world(format!("glint/{v}"), tiles::glint(v)));
    }
    for (sheet, end) in [(&chart::EAST, ""), (&chart::WEST, "_west")] {
        let whole = chart::draw(sheet);
        let small = chart::reduced(&whole, 1400, 700);
        out.push(shown(format!("map{end}"), small));
        out.push(shown(format!("chart{end}"), whole));
    }
    for (n, p) in crate::ornament::all() {
        out.push(shown(format!("ornament/{n}"), p));
    }
    for n in uiart::PANELS {
        let p = uiart::panel(n, 2.0).half();
        out.push(shown(format!("ui/{n}"), p));
    }
    for n in crate::kinds::KINDS {
        out.push(drawn(format!("mark/{n}"), [None, Some(crate::kinds::kind(n, 26)), Some(crate::kinds::kind(n, 52))]));
        out.push(drawn(format!("kind/{n}"), [None, Some(crate::kinds::kind(n, 40)), Some(crate::kinds::kind(n, 80))]));
    }
    for n in uiart::SYMBOLS {
        out.push(drawn(format!("sign/{n}"), [None, Some(uiart::symbol(n, 0.5)), Some(uiart::symbol(n, 1.0))]));
    }
    out
}

pub struct Atlas {
    /// The pages kept in files.
    pub pages: Vec<Vec<u8>>,
    /// How many more there are, which the game makes from the next larger zoom.
    pub made: usize,
    /// One line per sprite: name, page, x, y, width, height, offset x, offset y.
    pub index: String,
}

pub fn pack(entries: &[Entry], zoom: usize) -> Atlas {
    let mut items: Vec<(bool, &str, &Picture)> = entries
        .iter()
        .filter_map(|e| Some((e.halved && zoom + 1 < TILES.len(), e.name.as_str(), e.at[zoom].as_ref()?)))
        .collect();
    items.sort_by_key(|(made, n, p)| (*made, std::cmp::Reverse(p.h), *n));
    let mut pages: Vec<Vec<u8>> = vec![];
    let mut kept = 0;
    let mut index = String::new();
    let (mut x, mut y, mut row) = (PAGE, PAGE, 0);
    let mut before = false;
    for (made, name, p) in items {
        // What the game makes itself begins on a page of its own.
        if made && !before {
            (x, y, row, kept, before) = (PAGE, PAGE, 0, pages.len(), true);
        }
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
    if !before {
        kept = pages.len();
    }
    let made = pages.len() - kept;
    pages.truncate(kept);
    Atlas { pages, made, index }
}
