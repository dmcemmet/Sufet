//! The Polish catalogue is whole, current and sound.
use std::collections::{BTreeMap, BTreeSet};
use words::{Lang, number, po, speak, t, tr};

/// The values that a text wants.
fn holes(s: &str) -> BTreeSet<&str> {
    s.split('{').skip(1).filter_map(|h| h.split(['}', ':', '|']).next()).collect()
}
#[test]
fn every_text_is_translated_and_none_is_left_over() {
    let book: BTreeMap<String, String> =
        po::parse(words::POLISH).unwrap().into_iter().map(|e| (e.id, e.text)).collect();
    let wanted: BTreeSet<String> =
        po::sources(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")).into_iter().flat_map(|s| s.1).collect();
    let missing: Vec<_> = wanted.iter().filter(|w| book.get(*w).is_none_or(|t| t.is_empty())).collect();
    assert!(missing.is_empty(), "run `cargo xtask words` and translate: {missing:#?}");
    let idle: Vec<_> = book.keys().filter(|k| !k.is_empty() && !wanted.contains(*k)).collect();
    assert!(idle.is_empty(), "no longer in the game: {idle:#?}");
}
/// A new file with texts would else be forgotten without a word.
#[test]
fn every_file_is_read_for_texts_or_known_to_have_none() {
    const WITHOUT: [&str; 19] = [
        "sim/src/army.rs",
        "sim/src/works.rs",
        "sim/src/voices.rs",
        "sim/src/markets.rs",
        "sim/src/trade.rs",
        "sim/src/lib.rs",
        "sim/src/saves.rs",
        "sim/src/streets.rs",
        "sim/src/map.rs",
        "sim/src/daily.rs",
        "sim/src/metrics.rs",
        "sim/src/fortunes.rs",
        "sim/src/town.rs",
        "sim/src/world/caches.rs",
        "ui/src/lib.rs",
        "ui/src/input.rs",
        "ui/src/swipe.rs",
        "ui/src/noise.rs",
        "ui/src/campaign.rs",
    ];
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let read: BTreeSet<String> = po::sources(root).into_iter().map(|s| s.0).collect();
    let mut found = vec![];
    let mut folders: Vec<_> = ["sim", "ui"].map(|c| format!("crates/{c}/src")).into();
    while let Some(d) = folders.pop() {
        for f in std::fs::read_dir(format!("{root}/{d}")).unwrap() {
            let f = f.unwrap();
            let path = format!("{d}/{}", f.file_name().into_string().unwrap());
            if f.file_type().unwrap().is_dir() { folders.push(path) } else { found.push(path) }
        }
    }
    let lost: Vec<_> = found.iter().filter(|f| !read.contains(*f) && !WITHOUT.iter().any(|w| f.ends_with(w))).collect();
    assert!(lost.is_empty(), "add them to `sources`, or here if no player sees their words: {lost:#?}");
}
#[test]
fn translations_keep_the_values_and_have_three_plurals() {
    for e in po::parse(words::POLISH).unwrap() {
        assert_eq!(holes(&e.id), holes(&e.text), "{:?}", e.id);
        assert_eq!(e.id.matches('\n').count(), e.text.matches('\n').count(), "paragraphs of {:?}", e.id);
        for h in e.text.split('{').skip(1).filter_map(|h| h.split('}').next()).filter(|h| h.contains('|')) {
            assert_eq!(h.split('|').count(), 4, "{h} in {:?}", e.text);
        }
        let end = |s: &str| s.ends_with(['.', '!', '?', ':', '…']);
        assert!(!end(&e.id) || end(&e.text), "the end of {:?} is lost", e.id);
        assert!(!e.text.contains("  ") && e.text.trim_end() == e.text, "loose spaces in {:?}", e.text);
    }
}
#[test]
fn sentences_are_put_together_by_the_rules_of_the_language() {
    let good = "Tin";
    let say = |n: i32| t!("Harvest: {units} {units|measure|measures} of {good:low}.", units = n, good);
    assert_eq!([say(1), say(200)], ["Harvest: 1 measure of tin.", "Harvest: 200 measures of tin."]);
    assert_eq!(number(-1234567), "-1,234,567");
    speak(Lang::Polish);
    let ends = [(1, "miara"), (2, "miary"), (5, "miar"), (12, "miar"), (22, "miary"), (112, "miar"), (101, "miar")];
    for (n, word) in ends {
        assert_eq!(say(n), format!("Zbiory: cyna, {n} {word}."));
    }
    assert_eq!((number(1234), number(12345)), ("1234".into(), "12\u{a0}345".into()));
    assert_eq!(tr("no such text"), "no such text");
    speak(Lang::English);
    assert_eq!(tr("Tin"), "Tin");
    assert_eq!(words::low("Temple of Melqart"), "temple of Melqart");
}
#[test]
fn broken_catalogues_are_refused() {
    for bad in ["msgid \"a\nmsgstr \"b\"", "msgstr \"b\"", "nonsense"] {
        assert!(po::parse(bad).is_err(), "{bad:?}");
    }
    let one = po::parse("msgid \"a \\\"b\\\"\\n\"\nmsgstr \"c\"\n").unwrap();
    assert_eq!((one[0].id.as_str(), one[0].text.as_str()), ("a \"b\"\n", "c"));
}
#[test]
fn only_words_for_players_are_harvested() {
    let code = r#"
        // "A comment."
        x("Open the gate"); t!("for {n}"); format!("site:{}", a); format!("{} of {}", a, b);
        y.expect("a file"); let k = "routes"; unreachable!("never seen");
        z("Gate");
    "#;
    assert_eq!(po::harvest(code), ["Open the gate", "for {n}", "Gate"]);
}
