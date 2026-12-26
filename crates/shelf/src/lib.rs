//! Where the game's pictures and sounds are: in the program, or, with the feature
//! `apart`, in files beside it that several programs share.
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// The bytes of a file in `assets/`, by its path there. For the crates in `crates/`.
#[cfg(not(feature = "apart"))]
#[macro_export]
macro_rules! asset {
    ($($path:literal),+) => {
        include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/", $($path),+)).as_slice()
    };
}
/// The bytes of a file in `assets/`, by its path there.
#[cfg(feature = "apart")]
#[macro_export]
macro_rules! asset {
    ($($path:literal),+) => {
        $crate::read(concat!($($path),+))
    };
}

/// Where an application on macOS keeps its files: `Sufet.app/Contents/Resources`,
/// for the program `Sufet.app/Contents/MacOS/sufet`.
fn folder(program: &Path) -> Option<PathBuf> {
    Some(program.parent()?.parent()?.join("Resources/assets"))
}

/// A file that lies apart. It is read once and kept, as if it had been built in.
///
/// # Panics
/// If it is not there: the copy of the game is not whole.
pub fn read(path: &'static str) -> &'static [u8] {
    static KEPT: Mutex<Option<HashMap<&'static str, &'static [u8]>>> = Mutex::new(None);
    let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    kept.get_or_insert_default().entry(path).or_insert_with(|| {
        let program = std::env::current_exe().expect("the program's own place");
        let file = folder(&program).expect("a folder").join(path);
        let bytes = std::fs::read(&file).unwrap_or_else(|e| panic!("The game is not whole. {}: {e}", file.display()));
        Vec::leak(bytes)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_found_in_the_application() {
        let at = folder(Path::new("/Applications/Sufet.app/Contents/MacOS/sufet"));
        assert_eq!(at.unwrap(), Path::new("/Applications/Sufet.app/Contents/Resources/assets"));
    }
    #[test]
    fn a_file_apart_is_read_and_a_missing_one_named() {
        let home = folder(&std::env::current_exe().unwrap()).unwrap();
        std::fs::create_dir_all(&home).unwrap();
        std::fs::write(home.join("shelf-test"), "purple").unwrap();
        assert_eq!(read("shelf-test"), b"purple");
        std::fs::remove_file(home.join("shelf-test")).unwrap();
        assert_eq!(read("shelf-test"), b"purple", "kept");
        let told = std::panic::catch_unwind(|| read("shelf-none")).unwrap_err();
        assert!(told.downcast_ref::<String>().unwrap().contains("shelf-none"));
        assert_eq!(read("shelf-test"), b"purple", "and the rest still serves");
    }
    #[cfg(not(feature = "apart"))]
    #[test]
    fn a_file_is_built_in() {
        assert!(asset!("audio/", "click.ogg").starts_with(b"OggS"));
    }
}
