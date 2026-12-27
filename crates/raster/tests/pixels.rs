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
    let px = raster::render(&a.pages, &l);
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
            safe: false,
            light: true,
        }
        .draw(&mut l, &a);
        raster::render(&a.pages, &l)
    };
    let one = draw();
    assert!(one == draw());
    // And it is a picture: many colours, nothing left unpainted.
    let colours: std::collections::HashSet<_> = one.chunks(4).map(|c| c.to_vec()).collect();
    assert!(colours.len() > 5000);
}

/// What the renderer promises, one pixel at a time and without short cuts.
fn plainly(pages: &[Vec<u8>], l: &DrawList) -> Vec<u8> {
    let mul = |a: u32, b: u32| (a * b + 127) / 255;
    let (w, h) = (l.size.0 as usize, l.size.1 as usize);
    let mut px = vec![255u8; w * h * 4];
    for q in &l.quads {
        let [x, y, qw, qh] = q.dst.map(|v| v as usize);
        for (i, j) in (0..qh).flat_map(|j| (0..qw).map(move |i| (i, j))) {
            let u = q.src[0] as usize + i * q.src[2] as usize / qw;
            let v = q.src[1] as usize + j * q.src[3] as usize / qh;
            let s: [u8; 4] = pages[q.layer as usize][(v * PAGE + u) * 4..][..4].try_into().unwrap();
            let mut s = s.map(u32::from);
            let mut alpha = mul(s[3], q.tint[3] as u32);
            let m = pages[q.mask_layer as usize]
                [((q.mask[1] as usize + j) % PAGE * PAGE + (q.mask[0] as usize + i) % PAGE) * 4]
                as i32;
            if q.mode == CUT {
                alpha = mul(alpha, ((m - 112) * 8).clamp(0, 255) as u32);
            } else if q.mode >= SURF {
                let wave = [0, 5, 12, 20, 26, 22, 14, 6][(q.mode - SURF) as usize];
                alpha = mul(alpha, (170 - (m - (78 + wave)).abs() * 7).clamp(0, 255) as u32);
                s = [236, 246, 240, 255];
            }
            let d = &mut px[((y + j) * w + x + i) * 4..][..3];
            for k in 0..3 {
                d[k] = (mul(mul(s[k], q.tint[k] as u32), alpha) + mul(d[k] as u32, 255 - alpha)).min(255) as u8;
            }
        }
    }
    px
}

#[test]
fn short_cuts_do_not_change_a_pixel() {
    let a = Assets::load();
    let mut r = sim::Rng::new(3);
    let mut n = |k: usize| r.below(k as u32) as usize;
    let mut l = DrawList::new(300, 200);
    for i in 0..1500 {
        let (w, h) = (1 + n(60), 1 + n(60));
        let one = i % 5 == 0;
        // Every kind of piece: drawn as it is, stretched, or from a single pixel.
        let (sw, sh) = if one { (1, 1) } else { (if i % 7 == 0 { 1 + n(60) } else { w }, h) };
        l.quads.push(Quad {
            dst: [n(300 - w) as i16, n(200 - h) as i16, w as i16, h as i16],
            src: [n(1900) as u16, n(1900) as u16, sw as u16, sh as u16],
            mask: [n(1900) as u16, n(1900) as u16],
            layer: n(a.pages.len()) as u8,
            mask_layer: 1 + n(a.pages.len() - 1) as u8,
            mode: [PLAIN, PLAIN, CUT, SURF + (i % 8) as u8][n(4)],
            tint: if n(2) == 0 { WHITE } else { [n(256) as u8, n(256) as u8, n(256) as u8, n(256) as u8] },
            cut: [0; 4],
        });
    }
    assert!(raster::render(&a.pages, &l) == plainly(&a.pages, &l));
}

#[test]
fn a_mosaic_shows_every_pixel_it_was_given() {
    let a = Assets::load();
    let mut r = sim::Rng::new(8);
    let (w, h) = (70, 50);
    // Blocks of a few colours, with holes, so that there is something to join.
    let blocks: Vec<u32> = (0..w * h).map(|_| r.below(4)).collect();
    let color = |x: usize, y: usize| match blocks[y / 3 * w + x / 4] {
        0 => [0; 4],
        n => [n as u8 * 60, 90, 200 - n as u8 * 40, 255],
    };
    let px: Vec<Rgba> = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| color(x, y)).collect();
    let (mut whole, mut dots) = (DrawList::new(90, 60), DrawList::new(90, 60));
    // Partly off the screen, which must cut it as it cuts anything else.
    whole.mosaic(25, 15, w, &px);
    for (i, c) in px.iter().enumerate() {
        dots.fill(rect(25 + (i % w) as i32, 15 + (i / w) as i32, 1, 1), *c);
    }
    assert!(whole.quads.len() * 4 < dots.quads.len());
    assert!(raster::render(&a.pages, &whole) == raster::render(&a.pages, &dots));
}
