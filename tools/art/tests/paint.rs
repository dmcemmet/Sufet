//! What the art programs must get right before anyone looks at the pictures.
use art::brush::*;
use art::{chart, models, ornament, trace::*, uiart};

fn length(p: &[P]) -> f32 {
    p.windows(2).map(|s| (s[1].0 - s[0].0).hypot(s[1].1 - s[0].1)).sum()
}

#[test]
fn a_curve_passes_through_its_points() {
    let p = [(0.0, 0.0), (10.0, 4.0), (20.0, -6.0), (31.0, 2.0)];
    let c = curve(&p, 8);
    for (i, q) in p.iter().enumerate() {
        assert!((c[i * 8].0 - q.0).abs() < 1e-3 && (c[i * 8].1 - q.1).abs() < 1e-3);
    }
}
#[test]
fn rivers_wind_but_begin_and_end_where_they_should() {
    let line = [(35.0, 39.0), (33.0, 38.0), (30.0, 38.5)];
    let (wild, tame) = (chart::course(&chart::EAST, &line, 3, 1.0), chart::course(&chart::EAST, &line, 3, 0.0));
    for i in [0, tame.len() - 1] {
        assert!((wild[i].0 - tame[i].0).hypot(wild[i].1 - tame[i].1) < 0.01);
    }
    assert!(length(&wild) > length(&tame) * 1.02, "{} {}", length(&wild), length(&tame));
}
#[test]
fn rivers_run_into_the_sea_without_a_bank_across_the_mouth() {
    let w = chart::Waters::drawn(&chart::EAST);
    // Down the western branch of the Nile, from the fork to open water.
    let nile = chart::RIVERS.iter().position(|r| r.0.contains("Canopic")).unwrap();
    let p = chart::course(&chart::EAST, chart::RIVERS[nile].2, nile as i32, 0.3);
    assert!(p.iter().all(|q| w.depth(*q) > 1.0));
    // Two hundred pixels out at sea there is no river.
    assert!(w.depth((1200.0, 600.0)) < -20.0);
}
#[test]
fn a_brush_leaves_the_rest_of_the_sheet_alone() {
    let mut c = Canvas::new(40, 40, |_, _| [1.0; 3]);
    c.line(&[(10.0, 20.0), (30.0, 20.0)], 4.0, [0.0; 3]);
    assert!(c.px[20 * 40 + 20][0] < 0.3);
    assert_eq!(c.px[5 * 40 + 20], [1.0; 3]);
}
#[test]
fn ornaments_have_edges_and_the_repeating_ones_join() {
    for (name, p) in ornament::all() {
        assert!(p.w % 2 == 0 && p.h % 2 == 0, "{name} has no exact half");
        let solid = p.px.iter().filter(|c| c[3] > 0.9).count();
        assert!(solid > 4, "{name} is empty");
        if ["frieze", "lintel"].contains(&name) {
            for y in 0..p.h {
                let (a, b) = (p.px[y * p.w], p.px[y * p.w + p.w - 1]);
                assert!((a[3] - b[3]).abs() < 0.6, "{name} breaks at row {y}");
            }
        }
    }
}
#[test]
fn frames_repeat_without_a_seam() {
    for n in uiart::PANELS {
        let p = uiart::panel(n, 1.0);
        let b = uiart::BORDER;
        // The column after the middle follows on from its last one.
        for y in b..b + uiart::CENTRE {
            let at = |x: usize| p.px[y * p.w + x];
            let step = (0..3).map(|i| (at(b)[i] - at(b + uiart::CENTRE - 1)[i]).abs()).fold(0.0, f32::max);
            assert!(step < 0.35, "{n} at row {y}: {step}");
        }
    }
}
#[test]
fn every_building_in_the_rules_has_a_model() {
    let defs = data::defs().unwrap();
    for b in defs.buildings.iter().filter(|b| b.id != "house") {
        let stages = if let sim::Kind::Monument { stages, .. } = &b.kind { stages.len() } else { 0 };
        for stage in 0..=stages {
            let mut s = Scene::default();
            models::building(&mut s, &b.id, stage);
            assert!(s.count() > 0, "{} {stage}", b.id);
        }
    }
    for t in 0..=defs.tiers.len() {
        for v in 0..2 {
            models::house(&mut Scene::default(), t, v);
        }
    }
}
