//! Tyre under siege, in a storm or with corsairs before the harbour, for the
//! screenshots. It was arranged, not played.
use harness::{Session, steward::Steward};
use sim::*;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut s = Session::new("tyre_siege", 1).unwrap();
    Steward::new(&s).play(&mut s, 1).unwrap();
    if args[1] == "storm" {
        s.world.blow(&s.defs);
        s.run(TICKS_PER_DAY).unwrap();
    } else {
        s.world.corsairs(&s.defs);
        s.run(12 * TICKS_PER_DAY).unwrap();
    }
    std::fs::write(&args[2], s.world.save(&s.defs)).unwrap();
}
