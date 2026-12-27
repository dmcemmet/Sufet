//! Paint only a world chart: `cargo run --release -p art --example chart out.png [west]`.
fn main() {
    let p = art::chart::draw(if std::env::args().nth(2).is_some() { &art::chart::WEST } else { &art::chart::EAST });
    let to = std::env::args().nth(1).expect("a file to write");
    image::save_buffer(to, &p.bytes(), p.w as u32, p.h as u32, image::ExtendedColorType::Rgba8).expect("write");
}
