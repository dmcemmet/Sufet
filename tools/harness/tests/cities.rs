//! Whole cities, played from end to end.
use harness::{Session, duration, steward::Steward};

fn win(id: &str, years: u64) {
    let mut s = Session::new(id, 7).unwrap();
    let won = Steward::new(&s).play(&mut s, years).unwrap_or_else(|f| panic!("{id}: {}", f.message));
    assert!(won, "{id} was not won in {years} years: {:?}", s.world.progress(&s.defs));
    // The orders given, replayed as a script, lead to the same city.
    let mut again = Session::new(id, 7).unwrap();
    again.check = false;
    for l in s.script().lines() {
        again.line(l).unwrap();
    }
    assert_eq!(again.world.hash(), s.world.hash(), "{id} replayed differently");
}
#[test]
fn byblos_can_be_won() {
    win("byblos", 6);
}
#[test]
fn sarepta_can_be_won() {
    win("sarepta", 10);
}
#[test]
fn arwad_can_be_won() {
    win("arwad", 10);
}
#[test]
fn kition_can_be_won() {
    win("kition", 12);
}
#[test]
fn carthage_can_be_won() {
    win("carthage", 14);
}
#[test]
fn sidon_can_be_won() {
    win("sidon", 16);
}
#[test]
fn tyre_can_be_won() {
    win("tyre", 11);
}
#[test]
fn gadir_can_be_won() {
    win("gadir", 13);
}
#[test]
fn tyre_can_be_held_against_babylon() {
    win("tyre_siege", 13);
}
#[test]
fn carthage_can_win_its_war() {
    win("carthage_war", 16);
}
#[test]
fn the_player_wins_rhodes_in_the_search_for_europa() {
    win("rhodes", 8);
}
#[test]
fn the_player_wins_thera_in_the_search_for_europa() {
    win("thera", 8);
}
#[test]
fn the_player_wins_thasos_in_the_search_for_europa() {
    win("thasos", 14);
}
#[test]
fn the_player_wins_thebes_in_the_search_for_europa() {
    win("thebes", 14);
}
#[test]
fn the_player_wins_old_tyre_in_the_flight_of_elissa() {
    win("old_tyre", 18);
}
#[test]
fn the_player_wins_paphos_in_the_flight_of_elissa() {
    win("paphos", 18);
}
#[test]
fn the_player_wins_utica_in_the_flight_of_elissa() {
    win("utica", 12);
}
#[test]
fn the_player_wins_byrsa_in_the_flight_of_elissa() {
    win("byrsa", 16);
}
#[test]
fn the_player_wins_sulky_in_the_islands_of_the_west() {
    win("sulky", 18);
}
#[test]
fn the_player_wins_motya_in_the_islands_of_the_west() {
    win("motya", 18);
}
#[test]
fn the_player_wins_ybusim_in_the_islands_of_the_west() {
    win("ybusim", 18);
}
#[test]
fn the_player_wins_lixus_in_the_islands_of_the_west() {
    win("lixus", 20);
}
#[test]
fn the_player_wins_akko_in_the_great_kings() {
    win("akko", 13);
}
#[test]
fn the_player_wins_dor_in_the_great_kings() {
    win("dor", 16);
}
#[test]
fn the_player_wins_tripolis_in_the_great_kings() {
    win("tripolis", 13);
}
#[test]
fn the_player_wins_tyre_alexander_in_the_great_kings() {
    win("tyre_alexander", 20);
}
#[test]
fn the_player_wins_lilybaeum_in_the_wars_with_rome() {
    win("lilybaeum", 16);
}
#[test]
fn the_player_wins_new_carthage_in_the_wars_with_rome() {
    win("new_carthage", 20);
}
#[test]
fn the_player_wins_carthage_sufet_in_the_wars_with_rome() {
    win("carthage_sufet", 20);
}
#[test]
fn the_player_wins_carthage_last_in_the_wars_with_rome() {
    win("carthage_last", 15);
}
#[test]
fn the_player_wins_shiqmona_with_honest_weights() {
    win("shiqmona", 10);
}
#[test]
fn the_player_wins_kommos_with_honest_weights() {
    win("kommos", 12);
}
#[test]
fn the_player_wins_myriandos_with_honest_weights() {
    win("myriandos", 12);
}
#[test]
fn the_player_wins_memphis_with_honest_weights() {
    win("memphis", 12);
}
#[test]
fn the_player_wins_delos_with_honest_weights() {
    win("delos", 18);
}
#[test]
fn a_town_thrives_on_every_land() {
    for land in ["coast", "bay", "island", "peninsula", "valley", "archipelago"] {
        for seed in [3, 21] {
            let mut s = Session::free(land, 64 + 16 * (seed as usize % 3), seed).unwrap();
            Steward::new(&s).play(&mut s, 6).unwrap_or_else(|f| panic!("{land} {seed}: {}", f.message));
            let c = &s.world.city;
            // Small islands live from ship to ship: one tribute of 1,000 can put
            // them in debt for a year, and the limit is 3,000.
            assert!(
                c.people >= 350 && c.money > -1000 && c.mood >= 0,
                "{land} {seed}: {} people, {} money, mood {}",
                c.people,
                c.money,
                c.mood
            );
        }
    }
}
/// The hash changes whenever a rule or number does. That is fine, but it must
/// be on purpose: run the script with the harness and put the new value here.
#[test]
fn the_reference_town_is_as_it_was() {
    let mut s = Session::new("sarepta", 7).unwrap();
    for l in std::fs::read_to_string("../../tests/scenarios/potters_town.jsonl")
        .unwrap()
        .lines()
        .filter(|l| l.starts_with('{'))
    {
        let r = s.line(l).unwrap_or_else(|f| panic!("{l}: {}", f.message));
        assert_eq!(r["ok"], true, "{l}: {r}");
    }
    assert!(s.world.city.won, "{:?}", s.world.progress(&s.defs));
    assert_eq!(format!("{:016x}", s.world.hash()), "afd724ea8c5e375f");
}
#[test]
fn scripts_answer_and_fail_as_documented() {
    let mut s = Session::new("sarepta", 7).unwrap();
    assert_eq!(s.line(r#"{"assert":"money >= 5000"}"#).unwrap()["value"], 5000);
    assert_eq!(s.line(r#"{"assert":"money < 1"}"#).unwrap_err().code, 1);
    for bad in [
        "{",
        r#"{"run":"3w"}"#,
        r#"{"assert":"luck > 1"}"#,
        r#"{"do":"fly"}"#,
        r#"{"shot":"x.png","overlay":"none such"}"#,
    ] {
        assert_eq!(s.line(bad).unwrap_err().code, 2, "{bad}");
    }
    assert!(s.line(r#"{"do":"build","kind":"house","at":[0,0]}"#).unwrap()["ok"].as_bool().is_some());
    assert_eq!(
        (duration("1y6m"), duration("2d"), duration("5"), duration("x")),
        (Some(7680 + 3840), Some(80), None, None)
    );
}
#[test]
fn the_window_can_be_worked_and_photographed() {
    let mut s = Session::new("byblos", 7).unwrap();
    let file = std::env::temp_dir().join(format!("sufet-{}.png", std::process::id()));
    s.line(r#"{"ui":"press","key":"tool:road"}"#).unwrap();
    let before = s.world.map.road.iter().filter(|r| **r).count();
    s.line(r#"{"ui":"drag","tile":[33,40],"to_tile":[36,40]}"#).unwrap();
    assert!(s.world.map.road.iter().filter(|r| **r).count() > before, "a drag in the window reaches the city");
    // A controller lays one more tile, where its pointer rests.
    let before = s.world.map.road.iter().filter(|r| **r).count();
    s.line(r#"{"ui":"pad","key":"right"}"#).unwrap();
    s.line(r#"{"ui":"pad","key":"a"}"#).unwrap();
    assert_eq!(s.world.map.road.iter().filter(|r| **r).count(), before + 1);
    assert_eq!(s.line(r#"{"ui":"pad","key":"turbo"}"#).unwrap_err().code, 2);
    let r = s.line(&format!(r#"{{"shot":{file:?},"size":[1100,730]}}"#)).unwrap();
    assert_eq!(r["size"][0], 1100);
    assert!(std::fs::metadata(&file).unwrap().len() > 100_000);
    std::fs::remove_file(file).unwrap();
}
#[test]
fn the_lion_of_ugarit_can_be_killed() {
    win("ugarit", 9);
}
#[test]
fn pughat_can_avenge_her_brother_at_kinneret() {
    win("kinneret", 10);
}
#[test]
fn litan_can_be_driven_from_joppa() {
    win("joppa", 9);
}
#[test]
fn iolaos_can_settle_olbia_and_wake_melqart() {
    win("olbia", 12);
}
#[test]
fn kadmos_can_grow_old_at_bouthoe() {
    win("bouthoe", 16);
}
