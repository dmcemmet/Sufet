//! The measuring tool must keep working, though what it finds is not judged here:
//! that depends on the machine.
use harness::*;

#[test]
fn a_city_can_be_measured_alone_and_many_times_over() {
    let defs = data::defs().unwrap();
    let one = data::demo_town(&defs);
    let four = bench::copies(&one, &defs, 2);
    assert_eq!((four.map.w, four.map.h), (one.map.w * 2, one.map.h * 2));
    assert!(four.city.people > one.city.people * 2, "{} people became {}", one.city.people, four.city.people);
    let report = bench::report(four, &defs, 1, (640, 400)).unwrap();
    for what in ["tick ", "tick that begins a day", "save", "load", "list, zoom 2", "paint"] {
        assert!(report.contains(what), "no '{what}' in\n{report}");
    }
}
