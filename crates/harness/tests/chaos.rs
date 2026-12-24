//! Thousands of random orders to towns large and small.
use harness::{Session, chaos::riot};

fn town(id: &str) {
    for seed in 0..6 {
        let mut s = Session::new(id, seed).unwrap();
        s.world.city.money = 30_000;
        s.world.city.start_money = 30_000;
        let taken = riot(&s.defs, &mut s.world, seed, 150);
        assert!(taken > 150, "{id}: only {taken} orders were taken");
    }
}
/// Cities of eight hundred and more, saved by an older version of the game.
fn city(save: &[u8]) {
    let d = data::defs().unwrap();
    let world = ui::save::unpack(&d, save).unwrap().1;
    for seed in 0..6 {
        let taken = riot(&d, &mut world.clone(), seed, 150);
        assert!(taken > 150, "only {taken} orders were taken");
    }
}

#[test]
fn an_empty_shore_survives_anything() {
    town("sarepta");
}
#[test]
fn a_town_at_war_survives_anything() {
    town("carthage_war");
}
#[test]
fn an_island_under_siege_survives_anything() {
    town("tyre_siege");
}
#[test]
fn a_potters_town_survives_anything() {
    city(include_bytes!("../../../tests/saves/sarepta_v5.sufet"));
}
#[test]
fn a_great_city_survives_anything() {
    city(include_bytes!("../../../tests/saves/carthage_v5.sufet"));
}
