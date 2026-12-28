//! Every building, order and event, met in cities that a computer player runs
//! as a person would. What no city uses, nobody has tried.
use harness::{Session, coverage::Coverage, steward::*};

/// Cities played at the same time, and what they used between them.
fn play(cities: &[(&str, u64, i32, u64, Manner)]) -> Coverage {
    let run = |&(land, seed, money, years, manner): &(&str, u64, i32, u64, Manner)| {
        let mut s = if let Some(name) = land.strip_prefix('@') {
            Session::new(name, seed).unwrap()
        } else {
            Session::endowed(land, 112, seed, money).unwrap()
        };
        let won = Steward::with(&s, manner).play(&mut s, years);
        won.unwrap_or_else(|f| panic!("{land} {seed} {manner:?}: {}", f.message));
        println!("{land} {seed} {money} {manner:?}\n{}", s.coverage.report(&s.defs));
        s.coverage
    };
    let mut all = Coverage::default();
    std::thread::scope(|t| {
        let games: Vec<_> = cities.iter().map(|c| t.spawn(move || run(c))).collect();
        games.into_iter().for_each(|g| all.join(&g.join().unwrap()));
    });
    all
}

#[test]
fn between_them_the_cities_use_everything() {
    // The seed decides which great work comes first, so each begins another one.
    let all = play(&[
        ("valley", 3, 60_000, 30, Manner::Thorough),
        ("coast", 5, 60_000, 30, Manner::Thorough),
        ("bay", 7, 60_000, 30, Manner::Thorough),
        ("valley", 1, 60_000, 30, Manner::Thorough),
        ("peninsula", 25, 60_000, 30, Manner::Thorough),
        // News from the markets, and an end, are for missions alone.
        ("@memphis", 7, 0, 14, Manner::Thorough),
    ]);
    let defs = data::defs().unwrap();
    println!("TOGETHER\n{}", all.report(&defs));
    // A few great works may be unfinished, or a tower may have had no raider in
    // sight, but there is no kind that nobody ever built. The temple of Eshmun
    // is raised in the mission at Sidon, which `cities.rs` plays.
    let idle: Vec<_> = all.idle(&defs).into_iter().filter(|(id, _)| id != "great_temple_eshmun").collect();
    assert!(idle.iter().all(|(_, used)| used.is_some()), "never built: {idle:?}");
    assert!(idle.len() <= 6, "built, but never of use: {idle:?}");
    // Heroes and beasts have missions of their own, which `cities.rs` plays.
    let tales = ["Beast", "Hero", "Quest", "Ravaged"];
    // Nor does this player build bridges or trouble with the shelves; the tests of the rules do.
    let told = ["Quest", "Bridge", "Most", "OrderAll"];
    let unordered: Vec<_> = all.unordered().into_iter().filter(|o| !told.contains(o)).collect();
    assert!(unordered.len() <= 4, "orders never given: {unordered:?}");
    // Bankruptcy, defeat and burning ruins are for the careless.
    let unseen: Vec<_> = all.unseen().into_iter().filter(|e| !tales.iter().any(|t| e.starts_with(t))).collect();
    assert!(unseen.len() <= 14, "never happened: {unseen:?}");
    assert!(all.absent().len() <= 2, "never in the streets: {:?}", all.absent());
}

#[test]
fn a_careless_governor_gets_the_city_he_deserves() {
    let all = play(&[("coast", 5, 6000, 12, Manner::Careless), ("@carthage", 7, 0, 14, Manner::Careless)]);
    for trouble in ["Fire", "BurnedDown", "Collapsed", "Hungry", "Grumbling", "Left", "RaidLanded", "Sacked"] {
        assert!(all.events.contains_key(trouble), "no {trouble}: {:?}", all.events);
    }
    assert!(!all.events.contains_key("Won"));
}

/// The first missions forgive a player who is slow, builds in odd places and now
/// and then tears down or shuts the wrong thing.
#[test]
fn a_clumsy_governor_can_win_the_first_missions() {
    for name in ["byblos", "tyre", "arwad"] {
        let mut s = Session::new(name, 7).unwrap();
        let won =
            Steward::with(&s, Manner::Clumsy).play(&mut s, 14).unwrap_or_else(|f| panic!("{name}: {}", f.message));
        assert!(won, "{name}: {:?}", s.world.progress(&s.defs));
    }
}
