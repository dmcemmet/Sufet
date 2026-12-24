//! Another game on the same engine: a village on the Nile, made of data alone.
use harness::Session;
use harness::steward::Steward;
use serde_json::json;
use std::path::Path;

const NILE: &str = "../../examples/nile";

#[test]
fn the_computer_wins_a_game_that_is_not_ours() {
    let mut s = Session::pack(Path::new(NILE), "village", 3).unwrap();
    let mut mind = Steward::new(&s);
    let won = mind.play(&mut s, 12).unwrap();
    let c = &s.world.city;
    assert!(won, "{} people, {} shekels, {:?}", c.people, c.money, s.world.progress(&s.defs));
    // Its own words are on the screen, and none of ours.
    s.game().audit = Some(Default::default());
    s.line(&json!({"ui": "press", "key": "shelf:industry"}).to_string()).unwrap();
    s.game().draw();
    let texts: Vec<String> = s.game().audit.clone().unwrap().texts.into_iter().map(|t| t.1).collect();
    let has = |t: &str| texts.iter().any(|x| x.contains(t));
    assert!(has("Potter of the south wind") && has("The bend in the river") && !has("Purple"), "{texts:?}");
}
#[test]
fn mistakes_in_a_game_are_named_before_it_begins() {
    let dir = std::env::temp_dir().join(format!("sufet-engine-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("maps")).unwrap();
    for f in ["buildings", "houses", "rules", "partners", "ventures", "voices", "scenarios"] {
        let f = format!("{f}.ron");
        std::fs::copy(Path::new(NILE).join(&f), dir.join(&f)).unwrap();
    }
    let scenarios = std::fs::read_to_string(dir.join("scenarios.ron")).unwrap();
    std::fs::write(dir.join("scenarios.ron"), scenarios.replace("\"shrine\"", "\"pyramid\"")).unwrap();
    let e = data::Pack::read(&dir).err().unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(e.contains("no map called 'village'") && e.contains("allows 'pyramid'"), "{e}");
}
