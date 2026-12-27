//! Interface art on one sheet: `cargo run --release -p art --example ui out.png`
use art::{kinds, ornament, trace::Picture, uiart};
fn main() {
    let mut pics: Vec<Picture> = uiart::PANELS.iter().map(|n| uiart::panel(n, 2.0).half()).collect();
    pics.extend(ornament::all().into_iter().map(|p| p.1));
    pics.extend(uiart::SYMBOLS.iter().map(|n| uiart::symbol(n, 1.0)));
    pics.extend(kinds::KINDS.iter().flat_map(|n| [kinds::kind(n, 26), kinds::kind(n, 40), kinds::kind(n, 80)]));
    let mut img = image::RgbImage::from_pixel(1400, 1200, image::Rgb([176, 150, 110]));
    let (mut x, mut y, mut row) = (8, 8, 0);
    for p in pics {
        if x + p.w > 1390 {
            (x, y, row) = (8, y + row + 8, 0);
        }
        for (i, c) in p.px.iter().enumerate() {
            if y + i / p.w < 1200 {
                let d = img.get_pixel_mut((x + i % p.w) as u32, (y + i / p.w) as u32);
                for k in 0..3 {
                    d.0[k] = (d.0[k] as f32 * (1.0 - c[3]) + c[k] * 255.0 * c[3]) as u8;
                }
            }
        }
        row = row.max(p.h);
        x += p.w + 8;
    }
    img.save(std::env::args().nth(1).unwrap()).unwrap();
}
