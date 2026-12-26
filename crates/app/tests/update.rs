//! The whole way of an update with the real program, on the system the tests run
//! on: a stand-in for GitHub offers an archive, and an installed copy replaces
//! itself with what is in it and starts again.
use sha2::{Digest, Sha256};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, SystemTime};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const THING: &str = if cfg!(target_os = "macos") {
    "Sufet.app/Contents/MacOS/sufet"
} else if cfg!(windows) {
    "sufet.exe"
} else {
    "sufet"
};

struct Try {
    dir: PathBuf,
    program: PathBuf,
    url: String,
}
impl Drop for Try {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// The new program is older than any other file, and so can be told from the old one.
fn long_ago() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000)
}
fn put(program: &Path) {
    std::fs::create_dir_all(program.parent().unwrap()).unwrap();
    std::fs::copy(env!("CARGO_BIN_EXE_sufet"), program).unwrap();
}

/// An installed game in a folder with a space, and a release `tag` whose sum may be false.
fn installed(name: &str, tag: &str, honest: bool) -> Try {
    let dir = std::env::temp_dir().join(format!("sufet test {name} {}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let program = dir.join("my games").join(THING);
    put(&program);
    // Packed as `packaging/pack.sh` does it.
    let folder = format!("sufet-{tag}-{}", std::env::consts::OS);
    let new = dir.join(&folder).join(THING);
    put(&new);
    std::fs::File::options().write(true).open(&new).unwrap().set_modified(long_ago()).unwrap();
    let linux = cfg!(target_os = "linux");
    let file = format!("{folder}.{}", if linux { "tar.gz" } else { "zip" });
    let tar = match std::env::var("SystemRoot") {
        Ok(root) if cfg!(windows) => format!("{root}\\System32\\tar.exe"),
        _ => "tar".into(),
    };
    let how = if linux { "-czf" } else { "-acf" };
    assert!(Command::new(tar).current_dir(&dir).args([how, &file, &folder]).status().unwrap().success());
    let bytes = std::fs::read(dir.join(&file)).unwrap();
    let mut sum: String = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
    if !honest {
        sum = "0".repeat(64);
    }
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", server.local_addr().unwrap());
    let answer = format!(
        r#"{{"tag_name":"v{tag}","assets":[{{"name":"{file}","size":{},"browser_download_url":"{url}/file","digest":"sha256:{sum}"}}]}}"#,
        bytes.len()
    );
    std::thread::spawn(move || {
        for s in server.incoming() {
            let mut s = s.unwrap();
            let asked: Vec<String> =
                BufReader::new(&s).lines().map_while(Result::ok).take_while(|l| !l.is_empty()).collect();
            // Nothing about the player or the computer goes out.
            assert!(asked.iter().any(|l| l.eq_ignore_ascii_case("user-agent: sufet")), "{asked:?}");
            let body = if asked[0].contains("/file") { &bytes[..] } else { answer.as_bytes() };
            let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
            let _ = s.write_all(head.as_bytes()).and_then(|_| s.write_all(body));
        }
    });
    Try { dir, program, url }
}
impl Try {
    fn run(&self, words: &[&str], taken_for: &str) -> Output {
        Command::new(&self.program)
            .args(words)
            .arg("--data")
            .arg(self.dir.join("my saves"))
            .envs([("SUFET_UPDATES", &*self.url), ("SUFET_TAKEN_FOR", taken_for), ("NO_PROXY", "127.0.0.1")])
            .output()
            .unwrap()
    }
    fn is_new(&self) -> bool {
        std::fs::metadata(&self.program).unwrap().modified().unwrap() == long_ago()
    }
    fn yard(&self) -> PathBuf {
        self.dir.join("my games").join(".sufet-update")
    }
}
fn said(o: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

#[test]
fn the_game_replaces_itself_and_starts_again() {
    let t = installed("whole", VERSION, true);
    assert!(!t.is_new());
    // The new one gets the other words: it checks itself, and says so.
    let out = t.run(&["--update", "--check"], "0.0.1");
    assert!(out.status.success(), "{}", said(&out));
    assert!(said(&out).contains(&format!("Updated to {VERSION}")), "{}", said(&out));
    assert!(said(&out).contains("All is well."), "{}", said(&out));
    assert!(t.is_new(), "the other program is in place");
    // Nothing is left to do, and what the update left is taken away.
    let out = t.run(&["--update", "--check"], VERSION);
    assert!(said(&out).contains("newest version") && said(&out).contains("All is well."), "{}", said(&out));
    assert!(!t.yard().exists());
}
#[test]
fn a_damaged_or_false_download_changes_nothing() {
    // The first has another sum; the second is not the version that it is called.
    for (name, tag, honest) in [("damaged", VERSION, false), ("false", "99.0.0", true)] {
        let t = installed(name, tag, honest);
        let out = t.run(&["--update", "--check"], "0.0.1");
        assert_eq!(out.status.code(), Some(1), "{name}: {}", said(&out));
        assert!(!t.is_new() && !t.yard().exists(), "{name}");
        assert!(!said(&out).contains("All is well."), "{name}");
    }
}
#[test]
fn without_a_connection_the_game_says_so_and_stays() {
    let mut t = installed("silence", VERSION, true);
    // Nobody listens there.
    t.url = "http://127.0.0.1:9".into();
    let out = t.run(&["--update"], "0.0.1");
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    assert!(said(&out).contains("GitHub") && !t.is_new());
}
