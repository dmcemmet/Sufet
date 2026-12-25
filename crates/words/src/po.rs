//! Reading the small part of gettext's `.po` format that is used. It is written
//! by `tools/xtask`.

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub id: String,
    pub text: String,
}

/// The inside of a literal, as Rust, RON and gettext all write it.
pub fn plain(s: &str) -> String {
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
