//! The touchpads of a Steam Deck, read from the Deck itself. Steam hands them on only as
//! something else, such as a wheel, a stick or a mouse, by settings that the game does not
//! know, and then the two could not be told apart. The form of the reports is in the source of Linux,
//! `drivers/hid/hid-steam.c`. The Deck is told nothing but to tick under a thumb.
use std::fs::File;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{SyncSender, sync_channel};
use std::time::{Duration, Instant};
use ui::{Hand, Input};

/// How often to look for the Deck's controls while there are none.
const LOOK: Duration = Duration::from_secs(3);
/// A resting finger trembles by less than this.
const TREMBLE: f32 = 0.004;

/// What a report says of one touchpad.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
struct Pad {
    /// From -1 to 1 rightward and down.
    at: Option<(f32, f32)>,
    pressed: bool,
}

#[derive(Default)]
pub struct Thumbs {
    /// Only under Steam on a Deck. Elsewhere Linux itself would give up the
    /// controller as soon as somebody reads it like this.
    on: bool,
    from: Vec<(PathBuf, File)>,
    looked: Option<Instant>,
    /// Left and right, as the game knows them.
    told: [Pad; 2],
    /// To the thread that makes them tick, once a report has shown which device it is.
    ticks: Option<SyncSender<Hand>>,
}

impl Thumbs {
    pub fn new(on: bool) -> Thumbs {
        Thumbs { on, ..Default::default() }
    }
    /// What the thumbs did since the last call.
    pub fn poll(&mut self, ours: bool) -> Vec<Input> {
        let mut out = vec![];
        if !self.on {
            return out;
        }
        if self.from.is_empty() && self.looked.is_none_or(|t| t.elapsed() > LOOK) {
            self.looked = Some(Instant::now());
            self.from = find(Path::new("/sys/class/hidraw"), Path::new("/dev"));
        }
        let mut from = std::mem::take(&mut self.from);
        let (mut now, mut which) = (None, None);
        from.retain_mut(|(path, f)| {
            drain(f, |r| {
                let Some(new) = pads(r) else { return };
                // A quick press may begin and end within one picture.
                if ours && Hand::BOTH.iter().any(|h| new[*h as usize].pressed != self.told[*h as usize].pressed) {
                    self.turn(new, &mut out);
                }
                now = Some(new);
                which.get_or_insert_with(|| path.clone());
            })
        });
        self.from = from;
        if self.from.is_empty() {
            self.ticks = None;
        } else if self.ticks.is_none() {
            self.ticks = which.map(ticker);
        }
        if self.from.is_empty() || !ours {
            now = Some(Default::default());
        }
        if let Some(now) = now {
            self.turn(now, &mut out);
        }
        out
    }
    /// A light tick under that thumb, if it is there. A mouse moves the pointer without it.
    pub fn tick(&self, hand: Hand) {
        if let Some(to) = self.ticks.as_ref().filter(|_| self.told[hand as usize].at.is_some()) {
            // While one is on its way another would only be late.
            let _ = to.try_send(hand);
        }
    }
    /// Tell of it only if it is news: first where a thumb is, then whether it presses.
    fn turn(&mut self, new: [Pad; 2], out: &mut Vec<Input>) {
        for hand in Hand::BOTH {
            let (new, old) = (new[hand as usize], &mut self.told[hand as usize]);
            let same = match (old.at, new.at) {
                (Some(a), Some(b)) => (a.0 - b.0).abs().max((a.1 - b.1).abs()) < TREMBLE,
                (a, b) => a == b,
            };
            if !same {
                old.at = new.at;
                out.push(Input::Thumb(hand, new.at));
            }
            if std::mem::replace(&mut old.pressed, new.pressed) != new.pressed {
                out.push(Input::Squeeze(hand, new.pressed));
            }
        }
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
fn pulse(side: Hand) -> [u8; 65] {
    const PUSH: u16 = 400;
    let mut r = [0; 65];
    // The sides are the wrong way round here "for legacy reasons".
    r[1..4].copy_from_slice(&[0x8F, 8, (side == Hand::Left) as u8]);
    r[4..6].copy_from_slice(&PUSH.to_le_bytes());
    r[8] = 1;
    r
}

/// A thread for the ticks: the Deck takes a moment to answer, and no picture shall
/// wait for it. It ends when nobody can send any more, or when the Deck refuses.
fn ticker(path: PathBuf) -> SyncSender<Hand> {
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

/// The left and the right touchpad, or nothing if this is no report of the Deck's controls.
fn pads(r: &[u8]) -> Option<[Pad; 2]> {
    if r.len() < 24 || (r[0], r[2]) != (1, 9) {
        return None;
    }
    let at = |i: usize| i16::from_le_bytes([r[i], r[i + 1]]) as f32 / 32768.0;
    let one = |touch: u8, press: u8, i: usize| Pad {
        at: (r[10] & touch != 0).then(|| (at(i), -at(i + 2))),
        pressed: r[10] & press != 0,
    };
    Some([one(8, 2, 16), one(16, 4, 20)])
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

    /// Which bits are set, and where the left and the right thumb are.
    fn report(bits: u8, left: (i16, i16), right: (i16, i16)) -> [u8; 64] {
        let mut r = [0; 64];
        (r[0], r[2], r[3], r[10]) = (1, 9, 56, bits);
        for (i, n) in [left.0, left.1, right.0, right.1].into_iter().enumerate() {
            r[16 + 2 * i..18 + 2 * i].copy_from_slice(&n.to_le_bytes());
        }
        r
    }
    fn pad(at: Option<(f32, f32)>, pressed: bool) -> Pad {
        Pad { at, pressed }
    }

    #[test]
    fn both_thumbs_are_read_and_nothing_else() {
        let none = Pad::default();
        assert_eq!(pads(&report(8, (16384, 16384), (0, 0))), Some([pad(Some((0.5, -0.5)), false), none]));
        assert_eq!(pads(&report(16 + 4, (1, 1), (-32768, 0))), Some([none, pad(Some((-1.0, 0.0)), true)]));
        assert_eq!(pads(&report(2, (0, 0), (0, 0))), Some([pad(None, true), none]));
        // The left stick, pressed.
        assert_eq!(pads(&report(64, (0, 0), (0, 0))), Some([none, none]));
        let mut battery = report(8, (1, 1), (0, 0));
        battery[2] = 4;
        assert_eq!((pads(&battery), pads(&[1, 0, 9]), pads(&[])), (None, None, None));
    }
    #[test]
    fn a_tick_is_told_as_linux_tells_it() {
        let r = pulse(Hand::Left);
        assert_eq!(r[..11], [0, 0x8F, 8, 1, 0x90, 1, 0, 0, 1, 0, 0]);
        assert_eq!((r.len(), pulse(Hand::Right)[3]), (65, 0));
        assert!(r[11..].iter().all(|b| *b == 0));
    }
    #[test]
    fn only_the_thumb_that_is_there_feels_it() {
        let (to, from) = sync_channel(1);
        let mut t = Thumbs { ticks: Some(to), ..Thumbs::new(true) };
        t.tick(Hand::Right);
        assert!(from.try_recv().is_err(), "a mouse moved the pointer");
        t.told = [pad(Some((0.0, 0.0)), false); 2];
        t.tick(Hand::Right);
        t.tick(Hand::Left);
        assert_eq!(from.try_iter().collect::<Vec<_>>(), [Hand::Right], "no queue");
        Thumbs::new(true).tick(Hand::Left);
    }
    #[test]
    fn only_news_is_told() {
        let mut t = Thumbs::new(true);
        let mut told = |left, right| {
            let mut out = vec![];
            t.turn([left, right], &mut out);
            out
        };
        let none = Pad::default();
        assert_eq!(told(none, none), []);
        let at = |x| Some((x, 0.1));
        assert_eq!(told(none, pad(at(0.1), false)), [Input::Thumb(Hand::Right, at(0.1))]);
        assert_eq!(told(none, pad(at(0.101), false)), [], "it only trembles");
        // Where it is comes before the press, and a press without a move is news.
        let both = [Input::Thumb(Hand::Right, at(0.2)), Input::Squeeze(Hand::Right, true)];
        assert_eq!(told(none, pad(at(0.2), true)), both);
        assert_eq!(told(none, pad(at(0.2), false)), [Input::Squeeze(Hand::Right, false)]);
        assert_eq!(told(pad(at(0.0), false), none).len(), 2);
        assert!(Thumbs::default().poll(true).is_empty(), "off a Deck nothing is read");
    }
    #[test]
    #[cfg(target_os = "linux")]
    fn a_press_within_one_picture_is_not_lost() {
        let file = std::env::temp_dir().join(format!("sufet-test-press-{}", std::process::id()));
        let all = [16, 16 + 4, 16].map(|b| report(b, (0, 0), (0, 0))).concat();
        std::fs::write(&file, all).unwrap();
        let from = vec![(file.clone(), File::open(&file).unwrap())];
        let mut t = Thumbs { from, looked: Some(Instant::now()), ..Thumbs::new(true) };
        let press = |d| Input::Squeeze(Hand::Right, d);
        let out = t.poll(true);
        // The file ends, so the device is taken for gone, and the thumb for lifted.
        let there = Input::Thumb(Hand::Right, Some((0.0, 0.0)));
        assert_eq!(out, [there, press(true), press(false), Input::Thumb(Hand::Right, None)]);
        std::fs::remove_file(file).unwrap();
    }
    #[test]
    fn everything_that_waits_is_read_and_a_lost_device_is_let_go() {
        let two = [report(8, (0, 0), (0, 0)), report(8, (16384, 0), (0, 0))].concat();
        let mut last = None;
        assert!(!drain(&mut two.as_slice(), |r| last = pads(r)), "the end of it means it is gone");
        assert_eq!(last.unwrap()[0].at, Some((0.5, 0.0)));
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
            std::fs::write(dir.join("dev").join(name), report(8, (16384, 0), (0, 0))).unwrap();
        }
        let mut found = find(&dir.join("sys"), &dir.join("dev"));
        assert_eq!(found.len(), 1);
        let mut at = None;
        assert!(found[0].0.ends_with("hidraw1"));
        drain(&mut found[0].1, |r| at = pads(r));
        assert_eq!(at.unwrap()[0].at, Some((0.5, 0.0)));
        assert!(find(&dir.join("nowhere"), &dir).is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
