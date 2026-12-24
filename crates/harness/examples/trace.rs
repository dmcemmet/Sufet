use harness::{Session, steward::Steward};
use sim::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut s = Session::new(&a[1], 7).unwrap();
    let mut st = Steward::new(&s);
    for y in 0..a[2].parse::<u64>().unwrap() {
        let r = st.play(&mut s, 1);
        let c = &s.world.city;
        let mut n = std::collections::BTreeMap::new();
        for (_, b) in s.world.buildings.iter() {
            *n.entry(s.defs.b(b.def).id.clone()).or_insert(0) += 1;
        }
        println!(
            "y{y} won {:?} ppl {} jobs {} wf {} $ {} mood {} fav {} goals {:?}\n  {:?}",
            r.is_ok_and(|x| x),
            c.people,
            c.jobs,
            c.workforce,
            c.money,
            c.mood,
            c.favour,
            s.world.progress(&s.defs).iter().map(|g| g.1).collect::<Vec<_>>(),
            n
        );
        for (i, b) in s.world.buildings.iter() {
            let d = s.defs.b(b.def);
            if a[3..].contains(&d.id) {
                println!(
                    "   {} at {:?} w {} stock {:?} {:?}",
                    d.id,
                    b.at,
                    b.workers,
                    Good::ALL.iter().filter(|g| b.stock[g.i()] > 0).map(|g| (g, b.stock[g.i()])).collect::<Vec<_>>(),
                    s.world.explain(&s.defs, i)
                );
            }
        }
        if c.won || c.over {
            break;
        }
    }
}
