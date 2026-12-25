//! Reading and writing the small part of gettext's `.po` format that is used,
//! and finding the texts in the source tree that belong in it.

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub id: String,
    pub text: String,
}

fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n"))
}
/// The inside of a literal, as Rust, RON and gettext all write it.
fn plain(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        match (c, if c == '\\' { it.next() } else { None }) {
            (_, Some('n')) => out.push('\n'),
            (_, Some(c)) => out.push(c),
            (c, None) => out.push(c),
        }
    }
    out
}

pub fn parse(text: &str) -> Result<Vec<Entry>, String> {
    let mut out: Vec<Entry> = vec![];
    let mut now = Entry::default();
    let mut field = "";
    for (n, line) in text.lines().map(str::trim).enumerate() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = if line.starts_with('"') { ("", line) } else { line.split_once(' ').unwrap_or((line, "")) };
        let value = value.strip_prefix('"').and_then(|v| v.strip_suffix('"'));
        let value = plain(value.ok_or_else(|| format!("line {}: a quoted text is missing", n + 1))?);
        if key == "msgid" && field == "msgstr" {
            out.push(std::mem::take(&mut now));
        }
        match key {
            "" => {}
            "msgid" => field = key,
            "msgstr" if field == "msgid" => field = key,
            _ => return Err(format!("line {}: '{key}' is not expected", n + 1)),
        }
        match field {
            "msgid" => now.id += &value,
            _ => now.text += &value,
        }
    }
    if field == "msgstr" {
        out.push(now);
    }
    // The first entry, with an empty id, describes the file.
    out.retain(|e| !e.id.is_empty());
    Ok(out)
}

pub fn write(entry: &Entry) -> String {
    format!("msgid {}\nmsgstr {}\n", quote(&entry.id), quote(&entry.text))
}

/// The files with texts for the player, and the texts, in order.
pub fn sources(root: &str) -> Vec<(String, Vec<String>)> {
    let mut files: Vec<String> =
        ["buildings", "campaigns", "codex", "houses", "partners", "scenarios", "ventures", "voices"]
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
