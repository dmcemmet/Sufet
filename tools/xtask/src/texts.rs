//! Finding the texts for the player in the source tree, and writing them into the
//! file for translators.
use words::po::{Entry, plain};

fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n"))
}
fn write(entry: &Entry) -> String {
    format!("msgid {}\nmsgstr {}\n", quote(&entry.id), quote(&entry.text))
}

/// The files with texts for the player, and the texts, in order.
pub fn sources(root: &str) -> Vec<(String, Vec<String>)> {
    let mut files: Vec<String> =
        ["buildings", "campaigns", "codex", "heroes", "houses", "partners", "scenarios", "tales", "ventures", "voices"]
            .map(|f| format!("data/{f}.ron"))
            .into();
    files.extend(
        [
            "types",
            "defs",
            "world",
            "world/events",
            "commands",
            "walkers",
            "walkers/arrivals",
            "walkers/errands",
            "nations",
            "explain",
            "heroes",
            "faith",
            "ventures",
        ]
        .map(|f| format!("crates/sim/src/{f}.rs")),
    );
    files.extend([
        "crates/data/src/mapgen.rs".into(),
        "crates/data/src/atelier.rs".into(),
        "crates/scene/src/city.rs".into(),
    ]);
    files.extend(
        [
            "campaign",
            "atelier",
            "pad",
            "pad/hints",
            "pad/layout",
            "typing",
            "heroes",
            "menus",
            "side",
            "frame",
            "info",
            "advisors",
            "realm",
            "game",
            "game/acts",
            "game/files",
            "keys",
            "codex",
            "ventures",
            "save",
            "news",
        ]
        .map(|f| format!("crates/ui/src/{f}.rs")),
    );
    let mut seen = std::collections::HashSet::new();
    let read = |f: String| {
        let text = std::fs::read_to_string(format!("{root}/{f}")).unwrap_or_else(|e| panic!("{f}: {e}"));
        let mut list = harvest(&text);
        list.retain(|t| seen.insert(t.clone()));
        (f, list)
    };
    files.into_iter().map(read).collect()
}

/// A new file from the old translations and the present texts. Also returns how
/// many still lack a translation.
pub fn merge(old: &[Entry], sources: &[(String, Vec<String>)]) -> (String, usize) {
    let mut out = String::from(concat!(
        "# Polish texts of Sufet. `cargo xtask words` keeps the list up to date.\n",
        "msgid \"\"\n",
        "msgstr \"\"\n",
        "\"Language: pl\\n\"\n",
        "\"Content-Type: text/plain; charset=UTF-8\\n\"\n"
    ));
    let mut empty = 0;
    for (file, list) in sources {
        for id in list {
            let plain = old.iter().find(|e| e.id == *id).cloned();
            let plain = plain.unwrap_or_else(|| Entry { id: id.clone(), ..Entry::default() });
            empty += plain.text.is_empty() as usize;
            out += &format!("\n#: {file}\n{}", write(&plain));
        }
    }
    (out, empty)
}

/// Whether there is anything to translate beside the values.
fn has_words(s: &str) -> bool {
    let mut inside = false;
    s.chars().any(|c| {
        inside = c == '{' || inside && c != '}';
        !inside && c.is_alphabetic()
    })
}

/// Texts for the player among the string literals of a Rust or RON file: those
/// with a capital or a space, and whatever is given to `t!` or `tr`. Error reports for
/// programmers are left out.
pub fn harvest(source: &str) -> Vec<String> {
    const NOT_FOR_PLAYERS: [&str; 11] = [
        "unreachable!(",
        "serde(",
        "expect(",
        "panic!(",
        "assert",
        "map_err(",
        "ok_or(",
        "concat!(",
        "env!(",
        "out.push(",
        "words: skip",
    ];
    let mut out = vec![];
    // Where the last code before a literal was.
    let mut before = String::new();
    let b = source.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let rest = &source[i..];
        if rest.starts_with("//") {
            let line = rest.lines().next().unwrap_or("");
            i += line.len();
        } else if rest.starts_with("'\"'") {
            i += 3;
        } else if b[i] == b'"' {
            let mut end = i + 1;
            while b[end] != b'"' {
                end += if b[end] == b'\\' { 2 } else { 1 };
            }
            let raw = &source[i + 1..end];
            let start = source[..i].rfind('\n').map_or(0, |p| p + 1);
            let stop = source[end..].find('\n').map_or(source.len(), |p| end + p);
            let line = &source[start..stop];
            // `t!(` or `tr(`, and not `format!(`.
            let call = before.trim_end();
            let call = call.strip_suffix("t!(").or_else(|| call.strip_suffix("tr("));
            let marked = call.is_some_and(|c| !c.ends_with(|c: char| c.is_alphanumeric() || c == '_'));
            let debug = ["{}", ":?}", ":+}", ".sufet"].iter().any(|k| raw.contains(k)) || before.ends_with('b');
            let shown = !debug && has_words(raw) && (raw.contains(' ') || raw.starts_with(char::is_uppercase));
            if marked || shown && !NOT_FOR_PLAYERS.iter().any(|n| line.contains(n)) {
                let text = plain(raw);
                if !out.contains(&text) {
                    out.push(text);
                }
            }
            before.clear();
            i = end + 1;
        } else {
            let c = rest.chars().next().unwrap();
            before.push(c);
            i += c.len_utf8();
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};
    use words::po;

    #[test]
    fn every_text_is_translated_and_none_is_left_over() {
        let book: BTreeMap<String, String> =
            po::parse(words::POLISH).unwrap().into_iter().map(|e| (e.id, e.text)).collect();
        let wanted: BTreeSet<String> =
            sources(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")).into_iter().flat_map(|s| s.1).collect();
        let missing: Vec<_> = wanted.iter().filter(|w| book.get(*w).is_none_or(|t| t.is_empty())).collect();
        assert!(missing.is_empty(), "run `cargo xtask words` and translate: {missing:#?}");
        let idle: Vec<_> = book.keys().filter(|k| !k.is_empty() && !wanted.contains(*k)).collect();
        assert!(idle.is_empty(), "no longer in the game: {idle:#?}");
    }
    /// A new file with texts would else be forgotten without a word.
    #[test]
    fn every_file_is_read_for_texts_or_known_to_have_none() {
        const WITHOUT: [&str; 21] = [
            "sim/src/army.rs",
            "sim/src/works.rs",
            "sim/src/voices.rs",
            "sim/src/story.rs",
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
            "sim/src/wild.rs",
            "sim/src/world/caches.rs",
            "ui/src/lib.rs",
            "ui/src/input.rs",
            "ui/src/swipe.rs",
            "ui/src/noise.rs",
            "ui/src/campaign.rs",
        ];
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        let read: BTreeSet<String> = sources(root).into_iter().map(|s| s.0).collect();
        let mut found = vec![];
        let mut folders: Vec<_> = ["sim", "ui"].map(|c| format!("crates/{c}/src")).into();
        while let Some(d) = folders.pop() {
            for f in std::fs::read_dir(format!("{root}/{d}")).unwrap() {
                let f = f.unwrap();
                let path = format!("{d}/{}", f.file_name().into_string().unwrap());
                if f.file_type().unwrap().is_dir() { folders.push(path) } else { found.push(path) }
            }
        }
        let lost: Vec<_> =
            found.iter().filter(|f| !read.contains(*f) && !WITHOUT.iter().any(|w| f.ends_with(w))).collect();
        assert!(lost.is_empty(), "add them to `sources`, or here if no player sees their words: {lost:#?}");
    }
    #[test]
    fn only_words_for_players_are_harvested() {
        let code = r#"
        // "A comment."
        x("Open the gate"); t!("for {n}"); format!("site:{}", a); format!("{} of {}", a, b);
        y.expect("a file"); let k = "routes"; unreachable!("never seen");
        z("Gate");
    "#;
        assert_eq!(harvest(code), ["Open the gate", "for {n}", "Gate"]);
    }
}
