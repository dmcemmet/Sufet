//! Offline jobs: maps, art and music. Everything they make is committed.
use clap::Parser;
mod mapgen;

#[derive(Parser)]
enum Task {
    /// Redraw the text maps in data/maps (overwrites hand edits).
    Maps,
    /// Render every sprite and pack the atlases in assets/atlas.
    Art,
}
fn main() {
    match Task::parse() {
        Task::Art => {
            let entries = art::pack::entries();
            let _ = std::fs::remove_dir_all("assets/atlas");
            std::fs::create_dir_all("assets/atlas").expect("create assets/atlas");
            for (zoom, tile) in art::pack::TILES.iter().enumerate() {
                let a = art::pack::pack(&entries, zoom);
                std::fs::write(format!("assets/atlas/{tile}.txt"), &a.index).expect("write index");
                use rayon::prelude::*;
                a.pages.par_iter().enumerate().for_each(|(i, p)| {
                    let n = art::pack::PAGE as u32;
                    let f = std::fs::File::create(format!("assets/atlas/{tile}-{i}.png")).expect("create page");
                    let e = image::codecs::png::PngEncoder::new_with_quality(
                        std::io::BufWriter::new(f),
                        image::codecs::png::CompressionType::Best,
                        image::codecs::png::FilterType::Adaptive,
                    );
                    image::ImageEncoder::write_image(e, p, n, n, image::ExtendedColorType::Rgba8).expect("write page");
                });
                println!("tile {tile}: {} sprites on {} pages", a.index.lines().count(), a.pages.len());
            }
        }
        Task::Maps => {
            for id in ["sarepta", "arwad", "sandbox"] {
                std::fs::write(format!("data/maps/{id}.txt"), mapgen::generate(id)).expect("write map");
            }
        }
    }
}
