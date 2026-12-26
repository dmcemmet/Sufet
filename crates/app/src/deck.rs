//! The touchpads of a Steam Deck. The left one is read from the Deck itself. Steam hands it on
//! only as something else, such as a wheel or a second mouse, and then it could not
//! be told from the right one. The form of the reports is in the source of Linux,
//! `drivers/hid/hid-steam.c`. The Deck is told nothing but to tick under a thumb.
use std::fs::File;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{SyncSender, sync_channel};
use std::time::{Duration, Instant};
use ui::Input;

/// How often to look for the Deck's controls while there are none.
const LOOK: Duration = Duration::from_secs(3);
/// A resting finger trembles by less than this.
const TREMBLE: f32 = 0.004;

#[derive(Default)]
pub struct Thumb {
    /// Only under Steam on a Deck. Elsewhere Linux itself would give up the
    /// controller as soon as somebody reads it like this.
    on: bool,
    from: Vec<(PathBuf, File)>,
    looked: Option<Instant>,
    at: Option<(f32, f32)>,
    /// The other thumb is on its pad. A mouse moves the pointer without it.
    right: bool,
    /// To the thread that makes them tick, once a report has shown which device it is.
    ticks: Option<SyncSender<Side>>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Side {
    Left,
    Right,
}

impl Thumb {
    pub fn new(on: bool) -> Thumb {
        Thumb { on, ..Default::default() }
    }
    /// Where the thumb went since the last call.
    pub fn poll(&mut self, ours: bool) -> Option<Input> {
        if !self.on {
            return None;
        }
        if self.from.is_empty() && self.looked.is_none_or(|t| t.elapsed() > LOOK) {
            self.looked = Some(Instant::now());
            self.from = find(Path::new("/sys/class/hidraw"), Path::new("/dev"));
        }
        let mut new = None;
        let (mut right, mut which) = (self.right, None);
        self.from.retain_mut(|(path, f)| {
            drain(f, |r| {
                if let Some(at) = place(r) {
                    (new, right) = (Some(at), r[10] & 16 != 0);
                    which = Some(path.clone());
                }
            })
        });
        self.right = right;
        if self.from.is_empty() {
            self.ticks = None;
        } else if self.ticks.is_none() {
            self.ticks = which.map(ticker);
        }
        let new = if self.from.is_empty() || !ours { Some(None) } else { new };
        self.turn(new?)
    }
    /// A light tick under that thumb, if it is there.
    pub fn tick(&self, side: Side) {
        if let Some(to) = self.ticks.as_ref().filter(|_| side == Side::Left || self.right) {
            // While one is on its way another would only be late.
            let _ = to.try_send(side);
        }
    }
    /// Tell of it only if it is news.
    fn turn(&mut self, new: Option<(f32, f32)>) -> Option<Input> {
        let same = match (self.at, new) {
            (Some(a), Some(b)) => (a.0 - b.0).abs().max((a.1 - b.1).abs()) < TREMBLE,
            (a, b) => a == b,
        };
        (!same).then(|| {
            self.at = new;
            Input::Thumb(new)
        })
    }
}

/// Read all that waits. False if the device is gone.
fn drain(f: &mut impl Read, mut each: impl FnMut(&[u8])) -> bool {
    let mut b = [0; 64];
    loop {
        match f.read(&mut b) {
            Ok(0) => return false,
            Ok(n) => each(&b[..n]),
            Err(e) if e.kind() == ErrorKind::WouldBlock => return true,
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(_) => return false,
        }
    }
}

/// What tells the Deck to tick once: "trigger haptic pulse" in the source of Linux.
/// First the number of the report, then the order, its length and the side; then
/// how long it pushes and rests in millionths of a second, how often, and how
/// much louder than usual.
fn pulse(side: Side) -> [u8; 65] {
    const PUSH: u16 = 400;
    let mut r = [0; 65];
    // The sides are the wrong way round here "for legacy reasons".
    r[1..4].copy_from_slice(&[0x8F, 8, (side == Side::Left) as u8]);
    r[4..6].copy_from_slice(&PUSH.to_le_bytes());
    r[8] = 1;
    r
}

/// A thread for the ticks: the Deck takes a moment to answer, and no picture shall
/// wait for it. It ends when nobody can send any more, or when the Deck refuses.
fn ticker(path: PathBuf) -> SyncSender<Side> {
    let (to, from) = sync_channel(1);
    std::thread::spawn(move || {
        if let Some(mut send) = teller(&path) {
            from.iter().take_while(|s| send(&pulse(*s))).for_each(drop);
        }
    });
    to
}
#[cfg(target_os = "linux")]
fn teller(path: &Path) -> Option<impl FnMut(&[u8]) -> bool + use<>> {
    let path = std::ffi::CString::new(path.to_str()?).ok()?;
    // We know which one it is.
    hidapi::HidApi::disable_device_discovery();
    let api = hidapi::HidApi::new().ok()?;
    let deck = api.open_path(&path).inspect_err(|e| eprintln!("The touchpads cannot tick: {e}")).ok()?;
    Some(move |r: &[u8]| deck.send_feature_report(r).is_ok())
}
#[cfg(not(target_os = "linux"))]
fn teller(_: &Path) -> Option<impl FnMut(&[u8]) -> bool + use<>> {
    None::<fn(&[u8]) -> bool>
}

/// Where the left thumb is, from -1 to 1 rightward and down; `Some(None)` when it is
/// lifted, and nothing if this is no report of the Deck's controls.
fn place(r: &[u8]) -> Option<Option<(f32, f32)>> {
    if r.len() < 20 || (r[0], r[2]) != (1, 9) {
        return None;
    }
    let at = |i: usize| i16::from_le_bytes([r[i], r[i + 1]]) as f32 / 32768.0;
    Some((r[10] & 8 != 0).then(|| (at(16), -at(18))))
}

/// The Deck's controls among the raw devices.
fn find(list: &Path, dev: &Path) -> Vec<(PathBuf, File)> {
    let Ok(all) = std::fs::read_dir(list) else { return vec![] };
    let is_deck = |p: &Path| {
        let about = std::fs::read_to_string(p.join("device/uevent")).unwrap_or_default();
        about.lines().any(|l| l.starts_with("HID_ID=") && l.ends_with(":000028DE:00001205"))
    };
    let names = all.flatten().filter(|e| is_deck(&e.path())).map(|e| dev.join(e.file_name()));
    names.filter_map(|p| open(&p).ok().map(|f| (p, f))).collect()
}
#[cfg(target_os = "linux")]
fn open(p: &Path) -> std::io::Result<File> {
    use std::os::unix::fs::OpenOptionsExt;
    // O_NONBLOCK, which is the same on every processor that the game is built for.
    File::options().read(true).custom_flags(0o4000).open(p)
}
#[cfg(not(target_os = "linux"))]
fn open(_: &Path) -> std::io::Result<File> {
    Err(ErrorKind::Unsupported.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(touched: bool, x: i16, y: i16) -> [u8; 64] {
        let mut r = [0; 64];
        (r[0], r[2], r[3], r[10]) = (1, 9, 56, if touched { 8 } else { 16 });
        r[16..18].copy_from_slice(&x.to_le_bytes());
        r[18..20].copy_from_slice(&y.to_le_bytes());
        r
    }

    #[test]
    fn the_left_thumb_is_read_and_nothing_else() {
        assert_eq!(place(&report(true, 16384, 16384)), Some(Some((0.5, -0.5))));
        assert_eq!(place(&report(true, -32768, 0)), Some(Some((-1.0, 0.0))));
        // The other thumb alone.
        assert_eq!(place(&report(false, 16384, 0)), Some(None));
        let mut battery = report(true, 1, 1);
        battery[2] = 4;
        assert_eq!((place(&battery), place(&[1, 0, 9]), place(&[])), (None, None, None));
    }
    #[test]
    fn a_tick_is_told_as_linux_tells_it() {
        let r = pulse(Side::Left);
        assert_eq!(r[..11], [0, 0x8F, 8, 1, 0x90, 1, 0, 0, 1, 0, 0]);
        assert_eq!((r.len(), pulse(Side::Right)[3]), (65, 0));
        assert!(r[11..].iter().all(|b| *b == 0));
    }
    #[test]
    fn only_the_thumb_that_is_there_feels_it() {
        let (to, from) = sync_channel(1);
        let mut t = Thumb { ticks: Some(to), ..Thumb::new(true) };
        t.tick(Side::Right);
        assert!(from.try_recv().is_err(), "a mouse moved the pointer");
        t.right = true;
        t.tick(Side::Right);
        t.tick(Side::Left);
        assert_eq!(from.try_iter().collect::<Vec<_>>(), [Side::Right], "no queue");
        Thumb::new(true).tick(Side::Left);
    }
    #[test]
    fn only_news_is_told() {
        let mut t = Thumb::new(true);
        assert_eq!(t.turn(None), None);
        assert_eq!(t.turn(Some((0.1, 0.1))), Some(Input::Thumb(Some((0.1, 0.1)))));
        assert_eq!(t.turn(Some((0.101, 0.1))), None, "it only trembles");
        assert_eq!(t.turn(Some((0.2, 0.1))), Some(Input::Thumb(Some((0.2, 0.1)))));
        assert_eq!(t.turn(None), Some(Input::Thumb(None)));
        assert!(Thumb::default().poll(true).is_none(), "off a Deck nothing is read");
    }
    #[test]
    fn everything_that_waits_is_read_and_a_lost_device_is_let_go() {
        let two = [report(true, 0, 0), report(true, 16384, 0)].concat();
        let mut last = None;
        assert!(!drain(&mut two.as_slice(), |r| last = place(r)), "the end of it means it is gone");
        assert_eq!(last, Some(Some((0.5, 0.0))));
    }
    #[test]
    #[cfg(target_os = "linux")]
    fn the_deck_is_found_among_other_devices() {
        let dir = std::env::temp_dir().join(format!("sufet-test-thumb-{}", std::process::id()));
        for (name, id) in [("hidraw0", "0003:0000046D:0000C52B"), ("hidraw1", "0003:000028DE:00001205")] {
            let of = dir.join("sys").join(name).join("device");
            std::fs::create_dir_all(&of).unwrap();
            std::fs::write(of.join("uevent"), format!("DRIVER=x\nHID_ID={id}\nHID_NAME=y\n")).unwrap();
            std::fs::create_dir_all(dir.join("dev")).unwrap();
            std::fs::write(dir.join("dev").join(name), report(true, 16384, 0)).unwrap();
        }
        let mut found = find(&dir.join("sys"), &dir.join("dev"));
        assert_eq!(found.len(), 1);
        let mut at = None;
        assert!(found[0].0.ends_with("hidraw1"));
        drain(&mut found[0].1, |r| at = place(r));
        assert_eq!(at, Some(Some((0.5, 0.0))));
        assert!(find(&dir.join("nowhere"), &dir).is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
