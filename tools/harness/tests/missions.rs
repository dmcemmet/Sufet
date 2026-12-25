//! Made-up missions on made-up maps, tried by the computer player.
use data::mapgen::Land;
use harness::{atlas, steward::Manner, trials};

/// A mission must be within reach and the city must work, whatever the land.
/// The computer player is no better than a fair human one, so a few may fail.
#[test]
fn nearly_all_missions_can_be_won_by_healthy_cities() {
    let all = trials::all(1..5, 14, Manner::Careful).unwrap();
    let lines: Vec<String> = all.iter().map(|t| t.to_string()).collect();
    let won = all.iter().filter(|t| t.won.is_some()).count();
    let well = all.iter().filter(|t| t.ills().is_empty()).count();
    assert!(won >= 21 && well >= 18, "{won} won and {well} well of {}:\n{}", all.len(), lines.join("\n"));
}
#[test]
fn maps_of_every_size_are_good_land_and_can_be_drawn_on_a_sheet() {
    let all = atlas::atlas(&[48, 72, 96, 160, 224], 21, 2);
    assert_eq!(all.len(), Land::ALL.len() * 10);
    for s in &all {
        assert!(s.good(), "{s}");
    }
    let img = atlas::sheet(&all[..10], 5);
    assert_eq!((img.width(), img.height()), (5 * 168, 2 * 168));
}
#[test]
fn every_place_of_the_campaign_has_what_a_city_needs() {
    let pack = data::Pack::ours().unwrap();
    for p in data::places::places() {
        let w = pack.start(&p.id, 1).unwrap();
        let s = data::survey::survey(&pack.defs, &w);
        println!(
            "{}: sites {} docks {} shoals {} trees {} {:?}",
            p.id,
            s.hearts.len(),
            s.docks,
            s.shoals,
            s.trees,
            s.dug
        );
        assert!(s.hearts.len() >= 40 && s.docks >= 20 && s.shoals >= 2 && s.trees >= 12, "{}: {s:?}", p.id);
        // Rock for a quarry, and for the tomb of a king.
        assert!(s.dug.iter().all(|(k, n)| *n > 0 || k.ends_with("_mine")), "{}: {:?}", p.id, s.dug);
    }
}
