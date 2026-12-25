//! Joppa as the computer player builds it, on the day that Iolaos meets Litan,
//! and Ugarit with its lion asleep, for the screenshots.
use harness::{Session, steward::Steward};
use sim::*;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut s = Session::new(&args[1], 7).unwrap();
    let mut player = Steward::new(&s);
    let fighting = |w: &World| {
        let beast = |x: &Walker| x.kind == WalkerKind::Beast;
        let near = |p: Pos| w.walkers.iter().any(|(_, x)| x.kind == WalkerKind::Hero && x.tile.dist(p) < 3);
        w.walkers.iter().find(|(_, x)| beast(x) && near(x.tile)).map(|(_, x)| x.tile)
    };
    for _ in 0..12 * DAYS_PER_YEAR {
        player.day(&mut s).unwrap();
        for _ in 0..4 {
            if let Some(p) = fighting(&s.world) {
                println!("{},{}", p.x, p.y);
                std::fs::write(&args[2], s.world.save(&s.defs)).unwrap();
                return;
            }
            s.run(TICKS_PER_DAY / 20).unwrap();
        }
    }
    panic!("the hero never met the beast");
}
