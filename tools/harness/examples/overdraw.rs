//! How often the graphics card paints each pixel: `overdraw FILE.world… `.
//! Give saves of large cities; the screen is that of a Steam Deck.
use scene::*;

fn main() {
    let assets = std::sync::Arc::new(Assets::load());
    for file in std::env::args().skip(1) {
        let bytes = std::fs::read(&file).unwrap();
        let world = sim::World::load(&data::defs().unwrap(), &bytes).unwrap();
        let mid =
            world.buildings.iter().fold((0, 0, 0), |a, (_, b)| (a.0 + b.at.x as i32, a.1 + b.at.y as i32, a.2 + 1));
        for zoom in 0..3 {
            let mut g = ui::Game::new(assets.clone(), Box::new(proof::Memory::default())).unwrap();
            g.input(ui::Input::Resize(1280, 800));
            g.enter(world.clone());
            g.cam = Camera::at(sim::pos((mid.0 / mid.2) as i16, (mid.1 / mid.2) as i16), zoom);
            g.time = 3.0;
            g.draw();
            let list = g.draw();
            let all = (1280 * 800) as f64;
            let (mut area, mut clear, mut faint, mut masked) = (0.0, 0.0, 0.0, 0.0);
            // From the top down: what is already covered need not have been painted.
            let mut solid = vec![false; 1280 * 800];
            let (mut hidden, mut painted) = (0.0, 0.0);
            for q in list.quads.iter().rev() {
                let n = q.dst[2] as f64 * q.dst[3] as f64;
                area += n;
                if q.mode != PLAIN {
                    masked += n
                }
                let ground = q.is_ground(list.size);
                for y in 0..q.dst[3] as usize {
                    for x in 0..q.dst[2] as usize {
                        painted += (!ground && !q.is_cut(x as i32, y as i32)) as u8 as f64;
                        let sx = q.src[0] as usize + x * q.src[2] as usize / q.dst[2] as usize;
                        let sy = q.src[1] as usize + y * q.src[3] as usize / q.dst[3] as usize;
                        let a = assets.pages[q.layer as usize][(sy * PAGE + sx) * 4 + 3];
                        let at = (q.dst[1] as usize + y) * 1280 + q.dst[0] as usize + x;
                        if a == 0 {
                            clear += 1.0
                        } else if a < 255 || q.tint[3] < 255 {
                            faint += 1.0
                        }
                        if solid[at] && a > 0 {
                            hidden += 1.0
                        }
                        if a == 255 && q.tint[3] == 255 && q.mode == PLAIN {
                            solid[at] = true
                        }
                    }
                }
            }
            println!(
                "{file} zoom {zoom}: {} quads, {:.1} layers, {:.1} painted; clear {:.1}, see-through {:.1}, masked {:.1}, hidden {:.1}",
                list.quads.len(),
                area / all,
                painted / all,
                clear / all,
                faint / all,
                masked / all,
                hidden / all
            );
        }
    }
}
