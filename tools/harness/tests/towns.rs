//! The towns that stand when some missions begin.
use harness::Session;
use sim::*;

const TOWNS: [&str; 4] = ["tyre", "tyre_siege", "sidon", "carthage_war"];

#[test]
fn a_standing_town_lives_a_year_by_itself() {
    for id in TOWNS {
        let mut s = Session::new(id, 3).unwrap();
        let people = s.world.city.people;
        assert!(people >= 250 && s.world.city.money == s.world.city.start_money, "{id}");
        s.run(DAYS_PER_YEAR * TICKS_PER_DAY).unwrap_or_else(|e| panic!("{id}: {}", e.message));
        let now = s.world.city.people;
        assert!(now * 10 >= people * 8, "{id}: {now} of {people} are left");
        assert!(!s.world.city.over);
    }
}
#[test]
fn a_town_written_down_is_the_same_town() {
    for id in TOWNS {
        let s = Session::new(id, 1).unwrap();
        let text = s.world.town(&s.defs);
        let mut again = Session::bare(id, 1).unwrap();
        again.world.settle(&s.defs, &text).unwrap();
        assert_eq!(again.world.town(&s.defs), text, "{id}");
        assert_eq!(again.world.city.people, s.world.city.people);
    }
}
#[test]
fn mistakes_in_a_town_are_named_by_line() {
    let mut s = Session::bare("sidon", 1).unwrap();
    let defs = s.defs.clone();
    for bad in ["lighthouse 3 3", "road 1 1", "house -4 2", "house 1 1 gold=3", "road 0 0 9999"] {
        let e = s.world.settle(&defs, &format!("# a town\n{bad}")).unwrap_err();
        assert!(e.contains("line 2"), "{bad}: {e}");
    }
}
