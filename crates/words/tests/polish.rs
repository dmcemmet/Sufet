//! The Polish catalogue is whole, current and sound.
use std::collections::BTreeSet;
use words::{Lang, number, po, speak, t, tr};

/// The values that a text wants.
fn holes(s: &str) -> BTreeSet<&str> {
    s.split('{').skip(1).filter_map(|h| h.split(['}', ':', '|']).next()).collect()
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
    let say = |n: i32| t!("{have} of {want} {good:low} · {n} {n|month|months} left", have = 3, want = 8, good, n);
    assert_eq!([say(1), say(20)], ["3 of 8 tin · 1 month left", "3 of 8 tin · 20 months left"]);
    assert_eq!(number(-1234567), "-1,234,567");
    let brief = [0, 999, 1000, 9493, 12_000, 999_960, 1_250_000, -9493].map(words::brief);
    assert_eq!(brief, ["0", "999", "1k", "9.5k", "12k", "1M", "1.3M", "-9.5k"]);
    let far = [(4990, 5000), (5000, 5000), (7, 5000), (9686, 5000)].map(|(a, b)| words::progress(a, b));
    assert_eq!(far, ["4.9k/5k", "5k/5k", "7/5k", "9.7k/5k"]);
    speak(Lang::Polish);
    assert_eq!(words::brief(9493), "9,5k");
    let all = [9999, 10_000, 12_345, 99_960, 123_456, 999_499, 999_500, 1_250_000, -123_456];
    let short = ["9999", "10k", "12,3k", "100k", "123k", "999k", "1M", "1,3M", "-123k"];
    assert_eq!(all.map(words::count), short);
    let ends =
        [(1, "miesiąc"), (2, "miesiące"), (5, "miesięcy"), (12, "miesięcy"), (22, "miesiące"), (112, "miesięcy")];
    for (n, word) in ends {
        assert_eq!(say(n), format!("Cyna: 3 z 8 · jeszcze {n} {word}"));
    }
    assert_eq!(say(101), "Cyna: 3 z 8 · jeszcze 101 miesięcy");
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
