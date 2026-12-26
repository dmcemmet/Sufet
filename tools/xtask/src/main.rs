//! Offline jobs: maps, art and music. Everything they make is committed.
mod library;
mod listen;
mod texts;
use clap::Parser;

#[derive(Parser)]
enum Task {
    /// Redraw the text maps in data/maps (overwrites hand edits).
    Maps,
    /// Render every sprite and pack the atlases in assets/atlas.
    Art,
    /// Draw the program's icon into assets/icon, for all three systems.
    Icon,
    /// Make the pictures for the Steam library in assets/steam. Needs ffmpeg.
    Library,
    /// Add texts without a translation to data/words/pl.po, and drop those that
    /// the game no longer shows.
    Words,
    /// Render the music and effects into assets/audio. Needs ffmpeg to encode
    /// them. Give names to render only some, and --wav to keep plain WAV in out/.
    Audio {
        names: Vec<String>,
        #[arg(long)]
        wav: bool,
    },
    /// Record what is heard in a city, the demonstration town or a saved one.
    Listen {
        file: Option<String>,
        /// The tile in the middle of the screen, as x,y.
        #[arg(long, default_value = "37,38")]
        at: String,
        #[arg(long, default_value_t = 1)]
        zoom: usize,
        #[arg(long, default_value_t = 45.0)]
        seconds: f32,
        #[arg(long)]
        music: bool,
        #[arg(long, default_value = "out/listen.wav")]
        out: String,
    },
}
/// A page as a WebP file, half as large as a PNG. Colours may be off by a step or
/// two out of 256; shapes are exact.
fn webp(page: &[u8], side: u32) -> Vec<u8> {
    let mut c = webp::WebPConfig::new().expect("settings");
    (c.lossless, c.near_lossless, c.quality, c.method) = (1, 60, 90.0, 6);
    webp::Encoder::from_rgba(page, side, side).encode_advanced(&c).expect("a page as WebP").to_vec()
}
fn main() {
    match Task::parse() {
        Task::Art => {
            let entries = art::pack::entries();
            let _ = std::fs::remove_dir_all("assets/atlas");
            std::fs::create_dir_all("assets/atlas").expect("create assets/atlas");
            let mut list = String::from(
                "// Written by `cargo xtask art`. The index, the pages, and how many more the game makes.\n[\n",
            );
            for (zoom, tile) in art::pack::TILES.iter().enumerate() {
                let a = art::pack::pack(&entries, zoom);
                std::fs::write(format!("assets/atlas/{tile}.txt"), &a.index).expect("write index");
                use rayon::prelude::*;
                a.pages.par_iter().enumerate().for_each(|(i, p)| {
                    let n = art::pack::PAGE as u32;
                    std::fs::write(format!("assets/atlas/{tile}-{i}.webp"), webp(p, n)).expect("write page");
                });
                list += &format!("    (include_str!(\"{tile}.txt\"), vec![\n");
                for i in 0..a.pages.len() {
                    list += &format!("        shelf::asset!(\"atlas/{tile}-{i}.webp\"),\n");
                }
                list += &format!("    ], {}),\n", a.made);
                println!(
                    "tile {tile}: {} sprites on {} pages, and {} that the game makes",
                    a.index.lines().count(),
                    a.pages.len(),
                    a.made
                );
            }
            std::fs::write("assets/atlas/list.rs", list + "]\n").expect("write list");
        }
        Task::Icon => {
            std::fs::create_dir_all("assets/icon").expect("create assets/icon");
            let png = |p: &art::trace::Picture| {
                let px: Vec<u8> = p.px.iter().flatten().map(|v| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8).collect();
                let mut f = vec![];
                let e = image::codecs::png::PngEncoder::new(&mut f);
                image::ImageEncoder::write_image(e, &px, p.w as u32, p.h as u32, image::ExtendedColorType::Rgba8)
                    .expect("write icon");
                f
            };
            let files: Vec<_> = art::icon::sizes().iter().map(|p| (p.w, png(p))).collect();
            for (w, f) in files.iter().filter(|f| f.0 == 512 || f.0 == 64) {
                std::fs::write(format!("assets/icon/{w}.png"), f).expect("write icon");
            }
            std::fs::write("assets/icon/sufet.ico", art::icon::ico(&files)).expect("write icon");
            std::fs::write("assets/icon/sufet.icns", art::icon::icns(&files)).expect("write icon");
        }
        Task::Library => library::make(),
        Task::Words => {
            let path = "data/words/pl.po";
            let old = words::po::parse(&std::fs::read_to_string(path).expect("read pl.po")).expect("a sound pl.po");
            let (text, empty) = texts::merge(&old, &texts::sources("."));
            std::fs::write(path, text).expect("write pl.po");
            println!("{empty} texts to translate");
        }
        Task::Audio { names, wav } => {
            use rayon::prelude::*;
            std::fs::create_dir_all("assets/audio").expect("create assets/audio");
            std::fs::create_dir_all("out").expect("create out");
            synth::ALL.par_iter().filter(|(n, _)| names.is_empty() || names.iter().any(|x| x == n)).for_each(
                |(name, make)| {
                    let from = format!("out/{name}.wav");
                    std::fs::write(&from, make().wav()).expect("write WAV");
                    let ok = std::process::Command::new("ffmpeg")
                        .args(["-y", "-loglevel", "error", "-i", &from, "-c:a", "libvorbis", "-q:a", "3"])
                        // No encoder name or date, so that equal sound gives equal files.
                        .args(["-fflags", "+bitexact", "-flags:a", "+bitexact", &format!("assets/audio/{name}.ogg")])
                        .status()
                        .expect("run ffmpeg");
                    assert!(ok.success(), "ffmpeg failed on {name}");
                    if !wav {
                        let _ = std::fs::remove_file(from);
                    }
                    println!("{name}");
                },
            );
        }
        Task::Listen { file, at, zoom, seconds, music, out } => {
            let (x, y) = at.split_once(',').expect("--at x,y");
            let at = (x.parse().expect("a number"), y.parse().expect("a number"));
            let s = listen::record(&listen::Shot { file, at, zoom, seconds, music }).expect("a city to hear");
            std::fs::write(&out, s.wav()).expect("write WAV");
        }
        Task::Maps => {
            for p in &data::places::places() {
                std::fs::write(format!("data/maps/{}.txt", p.id), data::land::chart(p)).expect("write map");
            }
        }
    }
}
