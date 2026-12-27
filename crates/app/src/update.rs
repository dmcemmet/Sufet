//! Newer versions from GitHub: look, fetch, put in place, start again. The system's
//! own `curl` and `tar` do the work; Windows 10, macOS and SteamOS come with both.
//!
//! Everything happens in one folder beside the game, so that the last step is only
//! two renames, and a failure before it changes nothing. A running program can be
//! renamed on every system, though not deleted on Windows: the old one goes when the
//! game starts the next time.
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;
use ui::{Errand, Trouble, Update};

/// Set when the archives for players are built. Whoever builds the game from its
/// source, or packs it for a system of their own, updates it that way too.
const PACKED: bool = option_env!("SUFET_PACKED").is_some();
const NEWEST: &str = "https://api.github.com/repos/dmcemmet/Sufet/releases/latest";
/// The folder beside the game.
const YARD: &str = ".sufet-update";
/// What is replaced, as it is called in our archives.
const THING: &str = if cfg!(target_os = "macos") {
    "Sufet.app"
} else if cfg!(windows) {
    "sufet.exe"
} else {
    "sufet"
};
/// The program within the thing.
const WITHIN: &str = if cfg!(target_os = "macos") { "Contents/MacOS/sufet" } else { "" };

type Tried<T> = Result<T, Trouble>;

/// The answer of GitHub, as far as we need it.
#[derive(Deserialize, Debug)]
struct Release {
    tag_name: String,
    assets: Vec<Asset>,
}
#[derive(Deserialize, Debug, Clone)]
struct Asset {
    name: String,
    size: u64,
    browser_download_url: String,
    /// "sha256:" and 64 digits.
    digest: Option<String>,
}
/// A newer version for this system.
#[derive(Debug, Clone)]
struct Newer {
    version: String,
    asset: Asset,
}

/// Where the game lies.
#[derive(Debug, Clone, PartialEq)]
struct Place {
    /// The program, or on macOS the application's folder.
    thing: PathBuf,
    yard: PathBuf,
}
impl Place {
    fn of(program: &Path) -> Tried<Place> {
        // macOS runs what was just downloaded from a copy that nobody can change.
        if program.components().any(|c| c.as_os_str() == "AppTranslocation") {
            return Err(Trouble::Moved);
        }
        let thing = if WITHIN.is_empty() {
            Some(program)
        } else {
            program.ancestors().find(|p| p.extension().is_some_and(|e| e == "app"))
        };
        let thing = thing.ok_or(Trouble::Locked)?.to_path_buf();
        let yard = thing.parent().ok_or(Trouble::Locked)?.join(YARD);
        Ok(Place { thing, yard })
    }
    fn program(&self) -> PathBuf {
        program_of(&self.thing)
    }
}
fn program_of(thing: &Path) -> PathBuf {
    if WITHIN.is_empty() { thing.to_path_buf() } else { thing.join(WITHIN) }
}

/// "v0.10.2" is newer than "0.9".
fn number(v: &str) -> Option<Vec<u32>> {
    let mut all: Vec<u32> = v.trim_start_matches('v').split('.').map(|n| n.parse().ok()).collect::<Option<_>>()?;
    all.resize(all.len().max(3), 0);
    Some(all)
}

/// A program of the system. Under Steam it must not get the libraries of Steam.
fn tool(name: &str) -> Command {
    // Not by name alone: Windows would first look beside the game.
    let mut c = match std::env::var_os("SystemRoot").filter(|_| cfg!(windows)) {
        Some(root) => Command::new(PathBuf::from(root).join("System32").join(format!("{name}.exe"))),
        None => Command::new(name),
    };
    c.env_remove("LD_LIBRARY_PATH").env_remove("LD_PRELOAD");
    quiet(&mut c);
    c
}
/// Without a black window on Windows.
fn quiet(c: &mut Command) {
    c.stdin(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        c.creation_flags(CREATE_NO_WINDOW);
    }
}
/// It says only what it must: the name of the game, which GitHub asks for.
fn curl(url: &str) -> Command {
    let mut c = tool("curl");
    // Only a build of one's own may ask elsewhere, for tests.
    let kind = if PACKED || url.starts_with("https:") { "=https" } else { "=http" };
    c.args(["-q", "--silent", "--fail", "--location", "--proto", kind, "--proto-redir", kind])
        .args(["--connect-timeout", "10", "--speed-limit", "1000", "--speed-time", "20", "--user-agent", "sufet"])
        .arg(url);
    c
}

fn look(from: &str, own: &str) -> Tried<Option<Newer>> {
    let out = curl(from).args(["--max-time", "30"]).output().map_err(|_| Trouble::Silence)?;
    if !out.status.success() {
        return Err(Trouble::Silence);
    }
    choose(&out.stdout, own)
}
/// A version counts only once there is something of it for this system.
fn choose(answer: &[u8], own: &str) -> Tried<Option<Newer>> {
    let r: Release = serde_json::from_slice(answer).map_err(|_| Trouble::Silence)?;
    let version = r.tag_name.trim_start_matches('v').to_string();
    if number(&version).ok_or(Trouble::Silence)? <= number(own).ok_or(Trouble::Silence)? {
        return Ok(None);
    }
    let end = if cfg!(target_os = "linux") { "tar.gz" } else { "zip" };
    let name = format!("sufet-{version}-{}.{end}", std::env::consts::OS);
    Ok(r.assets.into_iter().find(|a| a.name == name).map(|asset| Newer { version, asset }))
}

/// Everything but the last step. Returns the new thing, tried and ready.
fn fetch(new: &Newer, at: &Place, mut tell: impl FnMut(i32)) -> Tried<PathBuf> {
    let _ = std::fs::remove_dir_all(&at.yard);
    std::fs::create_dir(&at.yard).map_err(|_| Trouble::Locked)?;
    let got = unpacked(new, at, &mut tell);
    if got.is_err() {
        let _ = std::fs::remove_dir_all(&at.yard);
    }
    got
}
fn unpacked(new: &Newer, at: &Place, tell: &mut impl FnMut(i32)) -> Tried<PathBuf> {
    let file = at.yard.join(&new.asset.name);
    let mut load = curl(&new.asset.browser_download_url)
        .arg("--output")
        .arg(&file)
        .stdout(Stdio::null())
        .spawn()
        .map_err(|_| Trouble::Silence)?;
    let done = loop {
        if let Some(done) = load.try_wait().map_err(|_| Trouble::Silence)? {
            break done;
        }
        let size = std::fs::metadata(&file).map_or(0, |m| m.len());
        tell((size * 100 / new.asset.size.max(1)).min(99) as i32);
        std::thread::sleep(Duration::from_millis(150));
    };
    if !done.success() {
        return Err(Trouble::Silence);
    }
    let bytes = std::fs::read(&file).map_err(|_| Trouble::Broken)?;
    let sum: String = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
    if new.asset.digest.as_deref() != Some(&format!("sha256:{sum}")) {
        return Err(Trouble::Broken);
    }
    let into = at.yard.join("new");
    std::fs::create_dir(&into).map_err(|_| Trouble::Locked)?;
    let mut tar = tool("tar");
    tar.arg("-xf").arg(&file).arg("-C").arg(&into).stdout(Stdio::null());
    if !tar.status().is_ok_and(|s| s.success()) {
        return Err(Trouble::Broken);
    }
    // Everything lies in one folder with the name of the version.
    let folders = std::fs::read_dir(&into).map_err(|_| Trouble::Broken)?.flatten();
    let thing = folders.map(|f| f.path().join(THING)).find(|p| p.exists()).ok_or(Trouble::Broken)?;
    // Does it run here, and is it what it says?
    let mut ask = Command::new(program_of(&thing));
    quiet(ask.arg("--version"));
    let said = ask.output().map_err(|_| Trouble::Broken)?;
    if String::from_utf8_lossy(&said.stdout).trim() != format!("sufet {}", new.version) {
        return Err(Trouble::Broken);
    }
    Ok(thing)
}

/// The new thing takes the place of the old one, or nothing changes.
fn place(new: &Path, at: &Place) -> Tried<()> {
    let old = at.yard.join("old");
    std::fs::rename(&at.thing, &old).map_err(|_| Trouble::Locked)?;
    std::fs::rename(new, &at.thing).map_err(|_| {
        let _ = std::fs::rename(&old, &at.thing);
        Trouble::Locked
    })
}

/// Take away what the last update left. On Windows the old program may still be
/// about to end.
fn tidy(at: &Place) {
    for _ in 0..20 {
        if !at.yard.exists() || std::fs::remove_dir_all(&at.yard).is_ok() {
            return;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
}

/// Where to ask, and which version this is taken for.
fn source() -> Option<(String, String)> {
    let own = || env!("CARGO_PKG_VERSION").to_string();
    if PACKED {
        return Some((NEWEST.into(), own()));
    }
    let from = std::env::var("SUFET_UPDATES").ok()?;
    Some((from, std::env::var("SUFET_TAKEN_FOR").unwrap_or_else(|_| own())))
}

/// What the errands bring back.
enum News {
    Tell(Update),
    Found(Newer),
    Here(String, PathBuf),
}

/// Runs the errands of the game, each in a thread.
pub struct Updater {
    source: Option<(String, String)>,
    at: Tried<Place>,
    from: Receiver<News>,
    to: Sender<News>,
    newer: Option<Newer>,
    /// The new thing, waiting.
    here: Option<PathBuf>,
}

impl Updater {
    /// `mine`: this is our game, not another one in our engine.
    pub fn new(mine: bool) -> Updater {
        let (to, from) = channel();
        let at = std::env::current_exe().map_err(|_| Trouble::Locked).and_then(|p| Place::of(&p));
        Updater { source: source().filter(|_| mine), at, from, to, newer: None, here: None }
    }
    pub fn can(&self) -> bool {
        self.source.is_some()
    }
    /// When the game starts: tidy up, then look if the player wants that.
    pub fn begin(&self, look: bool) {
        self.search(look, false);
    }
    fn search(&self, look_too: bool, aloud: bool) {
        let Some((from, own)) = self.source.clone() else { return };
        let (to, at) = (self.to.clone(), self.at.clone());
        std::thread::spawn(move || {
            if let (false, Ok(at)) = (aloud, &at) {
                tidy(at);
            }
            if !look_too {
                return;
            }
            let _ = to.send(match look(&from, &own) {
                Ok(Some(n)) => News::Found(n),
                Ok(None) => News::Tell(Update::Newest),
                // Nobody asked, so nobody is told.
                Err(_) if !aloud => return,
                Err(e) => News::Tell(Update::Failed(e)),
            });
        });
    }
    /// Do what the game asks for, and tell what has come of it. True if the new
    /// version is in place, and this one should end.
    pub fn run(&mut self, errand: Option<Errand>, mut tell: impl FnMut(Update)) -> bool {
        match errand {
            Some(Errand::Look) => self.search(true, true),
            Some(Errand::Fetch) => match (self.newer.clone(), self.at.clone()) {
                (Some(new), Ok(at)) => {
                    let to = self.to.clone();
                    std::thread::spawn(move || {
                        let part = |p| drop(to.send(News::Tell(Update::Loading(p))));
                        let _ = to.send(match fetch(&new, &at, part) {
                            Ok(thing) => News::Here(new.version, thing),
                            Err(e) => News::Tell(Update::Failed(e)),
                        });
                    });
                }
                (_, at) => tell(Update::Failed(at.err().unwrap_or(Trouble::Silence))),
            },
            Some(Errand::Place) => match (self.here.take(), &self.at) {
                (Some(thing), Ok(at)) => match place(&thing, at) {
                    Ok(()) => return true,
                    Err(e) => tell(Update::Failed(e)),
                },
                _ => tell(Update::Failed(Trouble::Broken)),
            },
            None => {}
        }
        for n in self.from.try_iter() {
            tell(match n {
                News::Tell(u) => u,
                News::Found(n) => {
                    let version = n.version.clone();
                    self.newer = Some(n);
                    Update::Ready(version)
                }
                News::Here(version, thing) => {
                    self.here = Some(thing);
                    Update::Fetched(version)
                }
            });
        }
        false
    }
    /// The game ends, and the player has not started it again: the new version takes its
    /// place now, to be there the next time.
    pub fn leave(&mut self) {
        if let (Some(thing), Ok(at)) = (self.here.take(), &self.at)
            && let Err(e) = place(&thing, at)
        {
            eprintln!("The new version is not in place: {e:?}");
        }
    }
    /// All of it at once, without a window: `sufet --update`.
    pub fn now(&self) -> Tried<Option<String>> {
        let (from, own) = self.source.as_ref().ok_or(Trouble::Silence)?;
        let at = self.at.as_ref().map_err(|e| *e)?;
        tidy(at);
        let Some(new) = look(from, own)? else { return Ok(None) };
        place(&fetch(&new, at, |_| {})?, at)?;
        Ok(Some(new.version))
    }
    /// Start what lies in our place now, as we were started.
    pub fn restart(&self) -> std::io::Result<()> {
        let Ok(at) = &self.at else { return Ok(()) };
        let mut c = Command::new(at.program());
        c.args(again(std::env::args_os().skip(1)));
        // Steam and a terminal wait for the same program, so on Linux it stays the same.
        #[cfg(target_os = "linux")]
        return Err(std::os::unix::process::CommandExt::exec(&mut c));
        #[cfg(not(target_os = "linux"))]
        c.spawn().map(drop)
    }
}
fn again(words: impl Iterator<Item = OsString>) -> impl Iterator<Item = OsString> {
    words.filter(|w| w != "--update")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(version: &str) -> String {
        let of = |system: &str, end: &str| {
            format!(
                r#"{{"name":"sufet-{version}-{system}.{end}","size":5,"browser_download_url":"https://x/{system}","digest":null,"id":1}}"#
            )
        };
        let all = [of("linux", "tar.gz"), of("macos", "zip"), of("windows", "zip")].join(",");
        format!(r#"{{"tag_name":"v{version}","draft":false,"assets":[{all}]}}"#)
    }

    #[test]
    fn versions_are_numbers_and_not_words() {
        assert!(number("v0.10.0") > number("0.9.9"));
        assert!(number("1") > number("0.99.99"));
        assert_eq!(number("v1.0"), number("1.0.0"));
        assert_eq!((number("nightly"), number("1.0-beta")), (None, None));
    }
    #[test]
    fn only_a_newer_version_for_this_system_counts() {
        let new = choose(answer("0.10.0").as_bytes(), "0.9.0").unwrap().unwrap();
        assert_eq!((&*new.version, new.asset.size), ("0.10.0", 5));
        assert!(new.asset.browser_download_url.ends_with(std::env::consts::OS));
        assert!(choose(answer("0.9.0").as_bytes(), "0.9.0").unwrap().is_none());
        assert!(choose(answer("0.8.0").as_bytes(), "0.9.0").unwrap().is_none());
        // The archives come one after the other.
        let none = r#"{"tag_name":"v0.10.0","assets":[]}"#;
        assert!(choose(none.as_bytes(), "0.9.0").unwrap().is_none());
        assert_eq!(choose(b"<html>", "0.9.0").unwrap_err(), Trouble::Silence);
    }
    #[test]
    fn the_place_is_the_program_or_its_application() {
        let hidden = Path::new("/private/var/folders/x/AppTranslocation/y/d/Sufet.app/Contents/MacOS/sufet");
        assert_eq!(Place::of(hidden), Err(Trouble::Moved));
        let home = Path::new("/home/a b/Sufet.app/Contents/MacOS/sufet");
        let at = Place::of(home).unwrap();
        assert_eq!(at.program(), home);
        let beside = if cfg!(target_os = "macos") { "/home/a b" } else { "/home/a b/Sufet.app/Contents/MacOS" };
        assert_eq!(at.yard, Path::new(beside).join(YARD));
    }
    #[test]
    fn who_plays_on_gets_the_new_version_the_next_time() {
        let dir = std::env::temp_dir().join(format!("sufet-test-leave-{}", std::process::id()));
        let at = Place { thing: dir.join("sufet"), yard: dir.join(YARD) };
        std::fs::create_dir_all(&at.yard).unwrap();
        let new = at.yard.join("new");
        std::fs::write(&at.thing, "old").unwrap();
        std::fs::write(&new, "new").unwrap();
        let mut u = Updater { at: Ok(at.clone()), here: None, ..Updater::new(false) };
        let now = || std::fs::read_to_string(&at.thing).unwrap();
        u.leave();
        assert_eq!(now(), "old", "nothing was fetched");
        u.here = Some(new);
        u.leave();
        assert_eq!(now(), "new");
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn it_starts_again_as_it_was_started() {
        let words = ["--update", "--data", "a b", "--check"].map(OsString::from);
        assert_eq!(again(words.into_iter()).collect::<Vec<_>>(), ["--data", "a b", "--check"]);
    }
}
