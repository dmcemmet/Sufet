//! When the game breaks, it says so in a file: a Windows game has no console, and
//! nobody reads the one of a game started from its icon.
use std::path::{Path, PathBuf};

/// Written as the game breaks, and renamed once the player has been told.
const NEW: &str = "crash.txt";
const TOLD: &str = "last crash.txt";

/// What went wrong and on what kind of system. Nothing about the player.
fn report(what: &str, trace: &str) -> String {
    format!(
        "Sufet {} on {} {}\n\n{what}\n\n{trace}\n",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH
    )
}
fn write(folder: &Path, text: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(folder)?;
    std::fs::write(folder.join(NEW), text)
}

/// The report of a crash not yet told of, under the name it is kept by.
fn unread(folder: &Path) -> Option<PathBuf> {
    let kept = folder.join(TOLD);
    std::fs::rename(folder.join(NEW), &kept).ok().map(|_| kept)
}

/// From now on a crash leaves a report. Returns the one that the last crash left.
pub fn watch(folder: &Path) -> Option<PathBuf> {
    let (last, home) = (unread(folder), folder.to_path_buf());
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        usual(info);
        let trace = std::backtrace::Backtrace::force_capture();
        let _ = write(&home, &report(&info.to_string(), &trace.to_string()));
    }));
    last
}

/// The game cannot even show a window: write why, and open the file if the
/// system has a program for that.
pub fn tell(folder: &Path, what: &str) {
    if write(folder, &report(what, "")).is_err() {
        return;
    }
    let Some(kept) = unread(folder) else { return };
    let with = |program: &str, args: &[&str]| {
        let _ = std::process::Command::new(program).args(args).arg(&kept).spawn();
    };
    match std::env::consts::OS {
        "windows" => with("notepad", &[]),
        "macos" => with("open", &["-t"]),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crash_is_reported_once() {
        let folder = std::env::temp_dir().join(format!("sufet-crash-{}", std::process::id()));
        assert_eq!(watch(&folder), None);
        let _ = std::thread::spawn(|| panic!("the walls fell")).join();
        let _ = std::panic::take_hook();
        let file = unread(&folder).expect("a report");
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.contains("the walls fell") && text.contains("crash.rs") && text.contains(std::env::consts::OS));
        assert_eq!(unread(&folder), None, "told once");
        std::fs::remove_dir_all(folder).unwrap();
    }
}
