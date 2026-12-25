//! The graphics card and the software renderer must show the same city.
use scene::*;

#[test]
fn matches_the_software_renderer() {
    let assets = Assets::load();
    let mut gpu = match gpu::Gpu::offscreen(&assets.pages) {
        Ok(g) => g,
        Err(e) => {
            // Said aloud, so that a skipped check is not mistaken for a passed one.
            eprintln!("SKIPPED: no graphics adapter ({e})");
            return;
        }
    };
    let defs = data::defs().unwrap();
    let world = data::demo_town(&defs);
    let marks = Marks { area: vec![sim::pos(37, 37)], ..Default::default() };
    for zoom in 0..3 {
        let mut list = DrawList::new(1000, 600);
        let view = View {
            world: &world,
            defs: &defs,
            cam: Camera::at(sim::pos(30, 48), zoom),
            overlay: Overlay::None,
            time: 3.0,
            between: 0.5,
            marks: &marks,
            weather: true,
            safe: false,
            light: true,
        };
        view.draw(&mut list, &assets);
        Painter::new(&mut list, &assets, 1).text(Style::Title, 20, 20, WHITE, "Tyre");
        let (a, b) = (raster::render(&assets.pages, &list), gpu.picture(&list));
        // Each overlapping layer may round differently, by one step at most.
        let far = a.chunks(4).zip(b.chunks(4)).filter(|(a, b)| (0..3).any(|k| a[k].abs_diff(b[k]) > 4)).count();
        assert!(far * 2000 < a.len() / 4, "{far} pixels differ at zoom {zoom} on {}", gpu.name);
    }
}
