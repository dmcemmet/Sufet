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
//! * `{good:low}` makes its first letter small, for the middle of a sentence.
//!   There are no other cases: a translation puts the noun where it can stand in
//!   the nominative, as after a colon.
//! * `{n|load|loads}` picks the word that goes with a number, by the language's
//!   own rule. English has two forms and Polish three.
//!
//! The language belongs to the thread, and is English until [`speak`] is called.
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::LazyLock;

pub mod po;
#[cfg(feature = "proof")]
mod watch;
#[cfg(feature = "proof")]
pub use watch::{missing, watch};
/// Players' games take no notes.
#[cfg(not(feature = "proof"))]
mod watch {
    pub fn note(_: &str) {}
    pub fn complain(_: &str) {}
}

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

/// Texts by their English.
type Book = HashMap<String, String>;
pub const POLISH: &str = include_str!("../../../data/words/pl.po");
static PL: LazyLock<Book> = LazyLock::new(|| {
    let list = po::parse(POLISH).expect("pl.po is tested");
    list.into_iter().filter(|e| !e.text.is_empty()).map(|e| (e.id, e.text)).collect()
});

thread_local! {
    static LANG: Cell<Lang> = const { Cell::new(Lang::English) };
}

pub fn speak(lang: Lang) {
    LANG.set(lang);
}
pub fn lang() -> Lang {
    LANG.get()
}
fn find(s: &str) -> Option<&'static str> {
    let book = match lang() {
        Lang::English => return None,
        Lang::Polish => &*PL,
    };
    let found = book.get(s).map(String::as_str);
    match found {
        Some(t) => watch::note(t),
        None => watch::complain(s),
    }
    found
}

/// The text in the language now spoken, or as it is when there is no other.
pub fn tr(s: &str) -> Cow<'_, str> {
    find(s).map_or(Cow::Borrowed(s), Cow::Borrowed)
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

/// Hundredths as wholes, with one place after the point where it matters: 250 as
/// "2.5", 1200 as "12". A little is never nothing.
pub fn hundredths(n: i64) -> String {
    let tenths = if n > 0 { (n / 10).max(1) } else { n / 10 };
    let point = if lang() == Lang::Polish { ',' } else { '.' };
    match tenths % 10 {
        0 => number(tenths / 10),
        t => format!("{}{point}{}", number(tenths / 10), t.abs()),
    }
}

/// The same where there is little room: 9493 as "9.5k", 1250000 as "1.3M".
pub fn brief(n: i64) -> String {
    tenths(n, 1)
}
/// For columns of numbers that must not move as they grow: 9493 in full, 12345 as
/// "12.3k", 123456 as "123k". It is never wider than [`ROOM`].
pub fn count(n: i64) -> String {
    match n.abs() {
        0..10_000 => number(n),
        100_000..999_500 => format!("{}k", (n + n.signum() * 500) / 1000),
        999_500..1_000_000 => brief(n.signum() * 1_000_000),
        _ => brief(n),
    }
}
/// As wide as any count.
pub const ROOM: &str = "88.8k";
/// "9.5k/12k". What is not reached yet never looks as if it were.
pub fn progress(have: i64, want: i64) -> String {
    let (mut a, b) = (brief(have), brief(want));
    if have < want && a == b {
        a = tenths(have, 0);
    }
    format!("{a}/{b}")
}
/// To one place after the point, to the nearest for 1 and downwards for 0.
fn tenths(n: i64, nearest: i64) -> String {
    let point = if lang() == Lang::Polish { ',' } else { '.' };
    let size = n.abs();
    let (unit, sign) = match size {
        0..1000 => return number(n),
        1000..999_950 => (1000, "k"),
        _ => (1_000_000, "M"),
    };
    let t = (size + nearest * unit / 20) / (unit / 10);
    let less = if n < 0 { "-" } else { "" };
    let part = if t % 10 == 0 { String::new() } else { format!("{point}{}", t % 10) };
    format!("{less}{}{part}{sign}", t / 10)
}

/// For the middle of a sentence. Names inside keep their capitals.
pub fn low(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_lowercase().chain(c).collect())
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
            Arg::Text(s) if how == ":low" => out += &low(&tr(s)),
            Arg::Text(s) => out += &tr(s),
        }
    }
    out += rest;
    watch::note(&out);
    out
}
