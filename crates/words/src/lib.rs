//! The game in other languages.
//!
//! The English text is the key, as in gettext, and each other language is a
//! `.po` file in `data/words`. Plain strings are looked up where they are drawn;
//! sentences with something in them are written with [`t!`]:
//!
//! ```
//! use words::t;
//! let (n, good) = (3, "Tin");
//! assert_eq!(t!("{n} {n|load|loads} of {good:low}", n, good), "3 loads of tin");
//! ```
//!
//! * `{n}` puts a value in. A text is itself looked up first.
//! * `{good:low}` makes it lower case, for the middle of a sentence.
//! * `{good:gen}` takes another form of the noun: the entry whose `msgctxt` is
//!   `gen`. Languages with cases need this; English does not.
//! * `{n|load|loads}` picks the word that goes with a number, by the language's
//!   own rule. English has two forms and Polish three.
//!
//! The language belongs to the thread, and is English until [`speak`] is called.
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap};
use std::sync::LazyLock;

pub mod po;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Lang {
    #[default]
    English,
    Polish,
}
impl Lang {
    pub const ALL: [Lang; 2] = [Lang::English, Lang::Polish];
    /// The language's name for itself.
    pub fn name(self) -> &'static str {
        match self {
            Lang::English => "English",
            Lang::Polish => "Polski",
        }
    }
    /// From a code such as "pl" or "pl_PL.UTF-8".
    pub fn from_code(code: &str) -> Option<Lang> {
        match code.get(..2)?.to_ascii_lowercase().as_str() {
            "en" => Some(Lang::English),
            "pl" => Some(Lang::Polish),
            _ => None,
        }
    }
    /// Which word goes with a number.
    fn form(self, n: i64) -> usize {
        let n = n.unsigned_abs();
        match self {
            Lang::English => (n != 1) as usize,
            Lang::Polish if n == 1 => 0,
            Lang::Polish if (2..=4).contains(&(n % 10)) && !(12..=14).contains(&(n % 100)) => 1,
            Lang::Polish => 2,
        }
    }
}

/// Texts by form ("" for the plain one) and English.
type Book = HashMap<(String, String), String>;
pub const POLISH: &str = include_str!("../../../data/words/pl.po");
static PL: LazyLock<Book> = LazyLock::new(|| {
    let list = po::parse(POLISH).expect("pl.po is tested");
    list.into_iter().filter(|e| !e.text.is_empty()).map(|e| ((e.form, e.id), e.text)).collect()
});

/// What a test wants to know: the words produced so far, and the texts that
/// were shown without being translated.
#[derive(Default)]
struct Watch {
    said: BTreeSet<String>,
    missing: BTreeSet<String>,
}
thread_local! {
    static LANG: Cell<Lang> = const { Cell::new(Lang::English) };
    static WATCH: RefCell<Option<Watch>> = const { RefCell::new(None) };
}

pub fn speak(lang: Lang) {
    LANG.set(lang);
}
pub fn lang() -> Lang {
    LANG.get()
}
/// Start to note texts without a translation; see [`missing`].
pub fn watch() {
    WATCH.set(Some(Watch::default()));
}
/// Texts looked up since [`watch`] that had no translation and hold words which
/// no translation produced.
pub fn missing() -> Vec<String> {
    WATCH.with_borrow(|w| w.iter().flat_map(|w| w.missing.iter().cloned()).collect())
}
fn atoms(s: &str) -> impl Iterator<Item = &str> {
    s.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty())
}
fn note(out: &str) {
    WATCH.with_borrow_mut(|w| {
        if let Some(w) = w {
            w.said.extend(atoms(out).map(str::to_string));
        }
    });
}
fn complain(form: &str, s: &str) {
    WATCH.with_borrow_mut(|w| {
        if let Some(w) = w
            && (!form.is_empty() || atoms(s).any(|a| !w.said.contains(a)))
        {
            w.missing.insert(if form.is_empty() { s.into() } else { format!("{form}: {s}") });
        }
    });
}

fn find(form: &str, s: &str) -> Option<&'static str> {
    let book = match lang() {
        Lang::English => return None,
        Lang::Polish => &*PL,
    };
    let found = book.get(&(form.to_string(), s.to_string())).map(String::as_str);
    match found {
        Some(t) => note(t),
        None => complain(form, s),
    }
    found
}

/// The text in the language now spoken, or as it is when there is no other.
pub fn tr(s: &str) -> Cow<'_, str> {
    find("", s).map_or(Cow::Borrowed(s), Cow::Borrowed)
}

/// 12345 as "12,345" or "12 345".
pub fn number(n: i64) -> String {
    let s = n.unsigned_abs().to_string();
    // A space that does not break the line. Polish leaves four digits alone.
    let (gap, least) = match lang() {
        Lang::English => (',', 4),
        Lang::Polish => ('\u{a0}', 5),
    };
    let mut out = String::from(if n < 0 { "-" } else { "" });
    for (i, c) in s.chars().enumerate() {
        if i > 0 && s.len() >= least && (s.len() - i).is_multiple_of(3) {
            out.push(gap);
        }
        out.push(c);
    }
    out
}

/// A value for a sentence. Made by [`t!`].
pub enum Arg<'a> {
    Num(i64),
    Text(&'a str),
}
macro_rules! numbers {
    ($($t:ty)+) => { $(
        impl From<&$t> for Arg<'_> { fn from(n: &$t) -> Self { Arg::Num(*n as i64) } }
        impl From<&&$t> for Arg<'_> { fn from(n: &&$t) -> Self { Arg::Num(**n as i64) } }
    )+ };
}
numbers!(i32 i64 u8 u16 u32 u64 usize);
macro_rules! texts {
    ($($t:ty)+) => { $(
        impl<'a> From<&'a $t> for Arg<'a> { fn from(s: &'a $t) -> Self { Arg::Text(s) } }
    )+ };
}
texts!(str String &str &String Cow<'_, str>);

/// A sentence with values in it. See the top of this crate.
#[macro_export]
macro_rules! t {
    (@ $k:ident) => { $crate::Arg::from(&$k) };
    (@ $k:ident $v:expr) => { $crate::Arg::from(&$v) };
    ($s:literal $(, $k:ident $(= $v:expr)?)* $(,)?) => {
        $crate::fill($s, &[$((stringify!($k), $crate::t!(@ $k $($v)?))),*])
    };
}

pub fn fill(template: &str, args: &[(&str, Arg)]) -> String {
    let text = tr(template);
    let mut out = String::new();
    let mut rest = &*text;
    while let Some((before, after)) = rest.split_once('{') {
        out += before;
        let (hole, after) = after.split_once('}').unwrap_or((after, ""));
        rest = after;
        let end = hole.find([':', '|']).unwrap_or(hole.len());
        let Some((_, arg)) = args.iter().find(|a| a.0 == &hole[..end]) else {
            debug_assert!(false, "no value for {{{hole}}} in {template:?}");
            continue;
        };
        let how = &hole[end..];
        match arg {
            Arg::Num(n) if how.starts_with('|') => {
                let forms: Vec<&str> = how[1..].split('|').collect();
                // An untranslated sentence still has English forms.
                out += forms[lang().form(*n).min(forms.len() - 1)];
            }
            Arg::Num(n) => out += &number(*n),
            Arg::Text(s) => match how {
                "" => out += &tr(s),
                ":low" => out += &tr(s).to_lowercase(),
                form => match find(&form[1..], s) {
                    Some(t) => out += t,
                    None => out += &tr(s).to_lowercase(),
                },
            },
        }
    }
    out += rest;
    note(&out);
    out
}
