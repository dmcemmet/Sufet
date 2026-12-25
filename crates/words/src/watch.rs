//! Notes for the tests: which texts were shown without a translation.
use std::cell::RefCell;
use std::collections::BTreeSet;

/// What a test wants to know: the words produced so far, and the texts that
/// were shown without being translated.
#[derive(Default)]
struct Watch {
    said: BTreeSet<String>,
    missing: BTreeSet<String>,
}
thread_local! {
    static WATCH: RefCell<Option<Watch>> = const { RefCell::new(None) };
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
fn atoms(s: &str) -> impl Iterator<Item = String> {
    s.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).map(str::to_lowercase)
}
pub fn note(out: &str) {
    WATCH.with_borrow_mut(|w| {
        if let Some(w) = w {
            w.said.extend(atoms(out));
        }
    });
}
pub fn complain(s: &str) {
    WATCH.with_borrow_mut(|w| {
        if let Some(w) = w
            && atoms(s).any(|a| !w.said.contains(&a))
        {
            w.missing.insert(s.into());
        }
    });
}
