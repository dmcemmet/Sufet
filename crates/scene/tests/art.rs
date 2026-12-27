//! The art and the rules must agree on names.
use scene::*;

#[test]
fn every_building_good_and_walker_has_its_pictures() {
    let a = Assets::load();
    let defs = data::defs().unwrap();
    let mut missing = vec![];
    for z in 0..3 {
        let mut need = |n: String| {
            if a.sprite(z, &n).is_none() {
                missing.push(format!("{n} at zoom {z}"));
            }
        };
        for b in &defs.buildings {
            if b.id != "house" {
                need(format!("{}/0", b.id));
                need(format!("shadow/{}/0", b.id));
            }
            match &b.kind {
                sim::Kind::Cistern { boats: 0, .. } | sim::Kind::Store { food: true, .. } => {
                    (1..4).for_each(|i| need(format!("{}/{i}", b.id)))
                }
                sim::Kind::Store { .. } => (1..9).for_each(|i| need(format!("{}/{i}", b.id))),
                _ => {}
            }
            if let sim::Kind::Monument { stages, .. } = &b.kind {
                for i in 0..=stages.len() {
                    need(format!("{}/{i}", b.id));
                }
            }
            if z > 0 {
                need(format!("icon/{}", b.id));
            }
        }
        for t in 0..=defs.tiers.len() {
            need(format!("house/{t}/0"));
            need(format!("house/{t}/1"));
        }
        for part in ["base", "drum", "capital"] {
            need(format!("meter/{part}"));
        }
        for (farm, stages) in [
            ("barley_farm", 5),
            ("wheat_field", 5),
            ("flax_field", 5),
            ("fig_orchard", 2),
            ("vineyard", 2),
            ("date_grove", 2),
        ] {
            (0..stages).for_each(|i| need(format!("{farm}/{i}")));
        }
        for i in 0..3 {
            for ore in ["copper", "ironore", "silverore"] {
                need(format!("ore/{ore}/{i}"));
            }
            need(format!("palms/{i}"));
        }
        for d in 0..8 {
            for g in sim::Good::ALL {
                need(format!("cart/{}/{d}/0", format!("{g:?}").to_lowercase()));
            }
            for hull in ["boat", "ship", "own"] {
                need(format!("{hull}/sail/{d}"));
                need(format!("{hull}/moored/{d}"));
            }
            for g in ["gazelle", "deer", "boar"] {
                for pose in ["walk", "run"] {
                    (0..4).for_each(|f| need(format!("game/{g}/{pose}/{d}/{f}")));
                }
                (0..2).for_each(|f| need(format!("game/{g}/graze/{d}/{f}")));
                need(format!("game/{g}/fallen/{d}"));
            }
            let people = "settler emigrant water_carrier priest healer musician watchman mason tax_clerk seller merchant buyer \
                          cart thief scribe athlete host woodcutter hunter hunter_draws hunter_laden spearman archer raider";
            for k in people.split_whitespace() {
                for step in 0..4 {
                    need(format!("walker/{k}/{d}/{step}"));
                }
            }
        }
        if z > 0 {
            for sheet in ["chart", "map", "chart_west", "map_west"] {
                need(sheet.into());
            }
            for o in "sun palmette_l palmette_r frieze capital shaft base lintel dot town city_shut city_open city_done city_home"
                .split_whitespace()
            {
                need(format!("ornament/{o}"));
            }
            for s in [
                "pause", "play", "fast", "faster", "undo", "close", "check", "warn", "plus", "minus", "gear", "sun",
                "rain", "up", "down", "ship", "pillar", "star", "serpent", "storm",
            ] {
                need(format!("sign/{s}"));
            }
            for k in "food water raw industry storage safety faith culture beauty army works house great road clear gate \
                      overview labour people treasury stores trade routes messages city stench fire damage crime health \
                      tax problems mood_good mood_fair mood_bad"
                .split_whitespace()
            {
                need(format!("kind/{k}"));
                need(format!("mark/{k}"));
            }
        }
    }
    assert!(missing.is_empty(), "{missing:?}");
}
#[test]
fn the_camera_picks_the_tile_it_projects() {
    let size = (1280, 720);
    for zoom in 0..3 {
        let c = Camera::at(sim::pos(40, 33), zoom);
        for y in 0..80i16 {
            for x in 0..80i16 {
                let (sx, sy) = c.project(size, x as f32 + 0.5, y as f32 + 0.5);
                assert_eq!(c.pick(size, sx, sy), sim::pos(x, y));
            }
        }
    }
}
#[test]
fn text_wraps_within_its_width_and_keeps_every_word() {
    let a = Assets::load();
    let mut list = DrawList::new(600, 400);
    let p = Painter::new(&mut list, &a, 1);
    let text = "At a crossing they take the way they have used least lately, so every street gets its turn.";
    let lines = p.wrap(Style::Body, 180, text);
    assert!(lines.len() > 2 && lines.iter().all(|l| p.width(Style::Body, l) <= 180));
    assert_eq!(lines.join(" "), text);
}
#[test]
fn clipping_keeps_quads_inside() {
    let a = Assets::load();
    let mut list = DrawList::new(200, 200);
    list.clip(Some(rect(50, 50, 20, 20)));
    list.fill(rect(0, 0, 200, 200), WHITE);
    Painter::new(&mut list, &a, 1).text(Style::Title, 45, 45, WHITE, "Sidon");
    for q in &list.quads {
        assert!(q.dst[0] >= 50 && q.dst[1] >= 50 && q.dst[0] + q.dst[2] <= 70 && q.dst[1] + q.dst[3] <= 70);
    }
}
/// The arrowhead stands above the middle of the chosen building, whatever the zoom.
#[test]
fn a_chosen_building_is_pointed_at() {
    let (assets, defs) = (Assets::load(), data::defs().unwrap());
    let world = data::demo_town(&defs);
    let (id, b) = world.buildings.iter().find(|(_, b)| b.house.is_some()).unwrap();
    for zoom in 0..3 {
        let cam = Camera::at(b.at, zoom);
        let gold = |selected| {
            let marks = Marks { selected, ..Default::default() };
            let mut list = DrawList::new(800, 600);
            let (world, defs, marks) = (&world, &defs, &marks);
            let (overlay, time, between) = (Overlay::None, 0.0, 0.0);
            View { world, defs, cam, overlay, time, between, marks, weather: false, safe: false, light: false }
                .draw(&mut list, &assets);
            list.quads.into_iter().filter(|q| q.tint == [255, 206, 74, 255]).collect::<Vec<_>>()
        };
        assert_eq!(gold(None).len(), 0);
        let m = b.size as f32 / 2.0;
        let (x, y) = cam.project((800, 600), b.at.x as f32 + m, b.at.y as f32 + m);
        let head = gold(Some(id));
        assert!(!head.is_empty());
        for q in head {
            assert!((q.dst[0] as i32 + q.dst[2] as i32 / 2 - x).abs() <= 1, "off the middle at zoom {zoom}");
            assert!((q.dst[1] as i32) < y, "below it at zoom {zoom}");
        }
    }
}
/// A view of one thing shows those who work at it, those who attack, and nobody else.
#[test]
fn a_view_shows_only_its_own_people() {
    use sim::{Good, Job, WalkerKind::*};
    let defs = data::defs().unwrap();
    let world = data::demo_town(&defs);
    let marks = Marks::default();
    let one = world.walkers.iter().next().expect("somebody is in the street").1.clone();
    let seen = |overlay, kind, cargo| {
        let w = sim::Walker { kind, cargo, job: Job::Home, ..one.clone() };
        let cam = Camera::at(w.tile, 1);
        let (world, defs, marks) = (&world, &defs, &marks);
        let (time, between) = (0.0, 0.0);
        View { world, defs, cam, overlay, time, between, marks, weather: false, safe: false, light: false }.follows(&w)
    };
    for (view, own) in [
        (Overlay::Water, WaterCarrier),
        (Overlay::Food, Seller),
        (Overlay::Culture, Musician),
        (Overlay::Fire, Watchman),
        (Overlay::Damage, Mason),
        (Overlay::Crime, Thief),
        (Overlay::Health, Healer),
        (Overlay::Faith, Priest),
        (Overlay::Tax, TaxClerk),
        (Overlay::Workers, Woodcutter),
    ] {
        assert!(seen(view, own, None), "{view:?} hides the {own:?}");
        assert!(!seen(view, Citizen, None) && !seen(view, Settler, None), "{view:?} shows passers-by");
        assert!(seen(view, Raider, None), "{view:?} hides an attack");
    }
    assert!(!seen(Overlay::Health, Watchman, None) && !seen(Overlay::Water, Seller, None));
    assert!(seen(Overlay::Food, Cart, Some((Good::Fish, 100))) && !seen(Overlay::Food, Cart, Some((Good::Clay, 100))));
    assert!(seen(Overlay::None, Citizen, None));
}

/// Water boats keep their water under a roof, so they always look the same.
#[test]
fn buildings_have_a_picture_however_full_they_are() {
    let (a, defs, marks) = (Assets::load(), data::defs().unwrap(), Marks::default());
    let world = data::demo_town(&defs);
    let (time, between) = (0.0, 0.0);
    let (world, defs, marks) = (&world, &defs, &marks);
    let cam = Camera::at(sim::pos(0, 0), 1);
    let overlay = Overlay::None;
    let view = View { world, defs, cam, overlay, time, between, marks, weather: false, safe: false, light: false };
    let some = world.buildings.iter().find(|b| b.1.house.is_none()).unwrap().1;
    for (i, d) in defs.buildings.iter().enumerate() {
        if let sim::Kind::Cistern { capacity, .. } = d.kind {
            for water in [0, 1, capacity / 2, capacity] {
                let name = view.picture(&sim::Building { def: i as _, water, ..some.clone() });
                assert!(a.sprite(1, &name).is_some(), "{} with {water}: {name}", d.id);
            }
        }
    }
}

#[test]
fn empty_corners_are_left_out_and_nothing_else() {
    let (a, defs) = (Assets::load(), data::defs().unwrap());
    let world = data::demo_town(&defs);
    let marks = Marks::default();
    for zoom in 0..3 {
        // A crooked window and clip, so that many pictures are cropped at each side.
        let mut list = DrawList::new(701, 503);
        list.clip(Some(rect(13, 7, 601, 455)));
        let cam = Camera::at(sim::pos(36, 40), zoom);
        let (overlay, light) = (Overlay::None, true);
        let v = View {
            world: &world,
            defs: &defs,
            cam,
            overlay,
            time: 3.0,
            between: 0.5,
            marks: &marks,
            weather: true,
            safe: false,
            light,
        };
        v.draw(&mut list, &a);
        assert!(list.quads[0].is_ground(list.size));
        let (mut whole, mut left) = (0, 0);
        for q in &list.quads[1..] {
            let page = &a.pages[q.layer as usize];
            for (y, x) in (0..q.dst[3] as i32).flat_map(|y| (0..q.dst[2] as i32).map(move |x| (y, x))) {
                whole += 1;
                if q.is_cut(x, y) {
                    let at = (q.src[1] as usize + y as usize) * PAGE + q.src[0] as usize + x as usize;
                    assert_eq!(page[at * 4 + 3], 0, "{q:?} loses a pixel at {x},{y}");
                } else {
                    left += 1;
                }
            }
        }
        assert!(left * 3 < whole * 2, "at zoom {zoom} {left} of {whole} pixels are still painted");
    }
}
