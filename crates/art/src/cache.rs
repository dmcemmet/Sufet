//! Remembers finished pictures under `target/`, so that only models that
//! changed are traced again. Deleting the folder costs nothing but time.
use crate::trace::{Picture, Scene};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;

/// The tracer itself is part of every picture.
const TRACER: [&str; 2] = [include_str!("trace.rs"), include_str!("soft.rs")];

fn place(key: u64) -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/sprites")).join(format!("{key:016x}"))
}

/// The picture of a scene at full size, and its shadow.
pub fn picture(s: &mut Scene) -> (Picture, Picture) {
    let mut h = DefaultHasher::new();
    (TRACER, s.describe()).hash(&mut h);
    let file = place(h.finish());
    if let Some(found) = std::fs::read(&file).ok().and_then(|b| unpack(&b)) {
        return found;
    }
    let p = s.render(128.0);
    let sh = s.shadow(128.0, &p);
    let bytes = pack(&p, &sh);
    // Written aside and renamed, so a stopped run leaves no half picture.
    let aside = file.with_extension("tmp");
    if std::fs::create_dir_all(file.parent().unwrap()).and_then(|_| std::fs::write(&aside, &bytes)).is_ok() {
        let _ = std::fs::rename(&aside, &file);
    }
    // The same rounding whether or not it was remembered.
    unpack(&bytes).unwrap()
}

fn pack(p: &Picture, sh: &Picture) -> Vec<u8> {
    let mut out = vec![];
    for q in [p, sh] {
        for n in [q.w as i32, q.h as i32, q.ox, q.oy] {
            out.extend(n.to_le_bytes());
        }
        out.extend(q.bytes());
    }
    out
}
fn unpack(b: &[u8]) -> Option<(Picture, Picture)> {
    let (p, rest) = one(b)?;
    let (sh, rest) = one(rest)?;
    rest.is_empty().then_some((p, sh))
}
fn one(b: &[u8]) -> Option<(Picture, &[u8])> {
    let (head, rest) = b.split_at_checked(16)?;
    let n = |i: usize| i32::from_le_bytes(head[i * 4..i * 4 + 4].try_into().unwrap());
    let (w, h) = (usize::try_from(n(0)).ok()?, usize::try_from(n(1)).ok()?);
    let (px, rest) = rest.split_at_checked(w.checked_mul(h)?.checked_mul(4)?)?;
    let px = px.chunks_exact(4).map(|c| [0, 1, 2, 3].map(|i| c[i] as f32 / 255.0)).collect();
    Some((Picture { w, h, ox: n(2), oy: n(3), px }, rest))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_remembered_picture_is_the_same_and_a_torn_file_is_refused() {
        let p = Picture::new(3, 2, -1, 4, |x, y| [x as f32 / 2.0, y as f32, 0.2, 1.0]);
        let sh = Picture::new(1, 1, 0, 0, |_, _| [0.0; 4]);
        let b = pack(&p, &sh);
        let (q, r) = unpack(&b).unwrap();
        assert_eq!((q.w, q.h, q.ox, q.oy, q.bytes()), (3, 2, -1, 4, p.bytes()));
        assert_eq!(r.bytes(), sh.bytes());
        for cut in [0, 10, b.len() - 1] {
            assert!(unpack(&b[..cut]).is_none());
        }
    }
}
