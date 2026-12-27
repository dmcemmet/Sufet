//! The four steles side by side: `cargo run --release -p art --example gods out.png`
fn main() {
    let pics = art::gods::all();
    let (w, h) = (pics[0].1.w, pics[0].1.h);
    let mut img = image::RgbImage::from_pixel((w * pics.len()) as u32, h as u32, image::Rgb([232, 214, 172]));
    for (k, (_, p)) in pics.iter().enumerate() {
        for (i, c) in p.px.iter().enumerate() {
            let d = img.get_pixel_mut((i % w + k * w) as u32, (i / w) as u32);
            for j in 0..3 {
                d.0[j] = (d.0[j] as f32 * (1.0 - c[3]) + c[j] * 255.0 * c[3]) as u8;
            }
        }
    }
    img.save(std::env::args().nth(1).unwrap()).unwrap();
}
