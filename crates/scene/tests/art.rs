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
            }
            if z > 0 {
                need(format!("icon/{}", b.id));
            }
        }
        for t in 0..=defs.tiers.len() {
            need(format!("house/{t}/0"));
        }
        if z > 0 {
            need("chart".into());
            for s in [
                "pause",
                "play",
                "fast",
                "faster",
                "undo",
                "clear",
                "road",
                "close",
                "check",
                "warn",
                "plus",
                "minus",
                "gear",
                "coin",
                "person",
                "sun",
                "rain",
                "up",
                "down",
                "scroll",
                "eye",
                "ship",
                "jar",
                "mood_good",
                "mood_fair",
                "mood_bad",
            ] {
                need(format!("sign/{s}"));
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
    let p = Painter { list: &mut list, assets: &a, scale: 1 };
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
    Painter { list: &mut list, assets: &a, scale: 1 }.text(Style::Title, 45, 45, WHITE, "Sidon");
    for q in &list.quads {
        assert!(q.dst[0] >= 50 && q.dst[1] >= 50 && q.dst[0] + q.dst[2] <= 70 && q.dst[1] + q.dst[3] <= 70);
    }
}
