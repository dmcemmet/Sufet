//! The living pictures of the codex on one sheet, to see them all at once:
//! `cargo run --release -p harness --example scenes -- out/scenes.png dock potter`
//! draws those of the named pages, and without names those of every page.
use scene::{Assets, DrawList, Painter, rect};

const ACROSS: i32 = 4;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let assets = std::sync::Arc::new(Assets::load());
    let g = ui::Game::new(assets.clone(), Box::new(proof::Memory::default())).unwrap();
    let named = |l: &&data::codex::Leaf| args.len() < 2 || args[1..].contains(&l.id);
    let leaves: Vec<_> = g.pack.codex.0.iter().filter(named).collect();
    let (wide, tall) = (340, 256);
    let rows = (leaves.len() as i32 + ACROSS - 1) / ACROSS;
    let mut list = DrawList::new(wide * ACROSS, tall * rows);
    let mut pen = ui::Pen::new(Painter::new(&mut list, &assets, 1), Default::default(), (-1, -1));
    for (i, l) in leaves.iter().enumerate() {
        let (x, y) = (i as i32 % ACROSS * wide, i as i32 / ACROSS * tall);
        match g.scene_of(l) {
            Some(Ok(d)) => d.draw(&mut pen, &g.defs, rect(x, y, wide, 240), 1.0),
            Some(Err(e)) => println!("{}: {e}", l.id),
            None => println!("{}: no scene", l.id),
        }
        pen.p.text(scene::Style::Small, x + 4, y + 240, scene::WHITE, &l.id);
    }
    let px = raster::render(&g.assets.pages, &list);
    let size = (list.size.0 as u32, list.size.1 as u32);
    image::save_buffer(&args[0], &px, size.0, size.1, image::ExtendedColorType::Rgba8).unwrap();
}
