use scene::*;

fn at(px: &[u8], w: usize, x: usize, y: usize) -> [u8; 3] {
    px[(y * w + x) * 4..][..3].try_into().unwrap()
}
#[test]
fn fills_blend_and_stay_within_their_edges() {
    let a = Assets::load();
    let mut l = DrawList::new(100, 80);
    l.fill(rect(0, 0, 100, 80), [0, 0, 0, 255]);
    l.fill(rect(10, 30, 20, 10), [200, 100, 50, 255]);
    l.fill(rect(10, 30, 10, 10), [0, 0, 0, 128]);
    let px = raster::render(&a, &l);
    assert_eq!(px.len(), 100 * 80 * 4);
    assert_eq!(at(&px, 100, 29, 39), [200, 100, 50]);
    assert_eq!(at(&px, 100, 30, 39), [0, 0, 0]);
    // Row 32 is the border between two bands drawn by different threads.
    for y in [31, 32] {
        assert!(at(&px, 100, 10, y)[0].abs_diff(100) <= 1);
    }
}
#[test]
fn a_picture_is_the_same_every_time() {
    let a = Assets::load();
    let defs = data::defs().unwrap();
    let w = data::demo_town(&defs);
    let marks = Marks::default();
    let draw = || {
        let mut l = DrawList::new(640, 400);
        View {
            world: &w,
            defs: &defs,
            cam: Camera::at(sim::pos(36, 37), 1),
            overlay: Overlay::None,
            time: 1.0,
            between: 0.0,
            marks: &marks,
            weather: false,
        }
        .draw(&mut l, &a);
        raster::render(&a, &l)
    };
    let one = draw();
    assert!(one == draw());
    // And it is a picture: many colours, nothing left unpainted.
    let colours: std::collections::HashSet<_> = one.chunks(4).map(|c| c.to_vec()).collect();
    assert!(colours.len() > 5000);
}
