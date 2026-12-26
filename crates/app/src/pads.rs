//! Controllers, and the keyboard that Steam shows on the screen.
use gilrs::ff::{BaseEffect, BaseEffectType, Effect, EffectBuilder, Repeat, Replay, Ticks};
use gilrs::{Axis, Event, EventType, Gilrs};
use std::process::{Child, Command, Stdio};
use ui::{Input, PadButton, Stick};

pub struct Pads {
    all: Option<Gilrs>,
    left: (f32, f32),
    right: (f32, f32),
    /// The last shake, which would end if it were dropped.
    shake: Option<Effect>,
}

impl Pads {
    pub fn new() -> Pads {
        let all = Gilrs::new().inspect_err(|e| eprintln!("No controllers: {e}")).ok();
        Pads { all, left: (0.0, 0.0), right: (0.0, 0.0), shake: None }
    }
    /// What the controllers did since the last call. While another window has the
    /// keyboard they belong to that one.
    pub fn poll(&mut self, ours: bool) -> Vec<Input> {
        let mut out = vec![];
        while let Some(Event { event, .. }) = self.all.as_mut().and_then(Gilrs::next_event) {
            if ours {
                out.extend(self.take(event));
            }
        }
        out
    }
    /// Shake every controller that can: once and lightly, or twice and hard.
    pub fn shake(&mut self, hard: bool) {
        let Some(all) = &mut self.all else { return };
        let able: Vec<_> = all.gamepads().filter(|(_, g)| g.is_ff_supported()).map(|(id, _)| id).collect();
        if able.is_empty() {
            return;
        }
        let (long, pause, times) = if hard { (200, 120, 2) } else { (140, 0, 1) };
        let of = |ms: u32| Ticks::from_ms(ms);
        let when = Replay { play_for: of(long), with_delay: of(pause), ..Default::default() };
        let kinds = if hard {
            [BaseEffectType::Strong { magnitude: 45_000 }, BaseEffectType::Weak { magnitude: 30_000 }]
        } else {
            [BaseEffectType::Strong { magnitude: 12_000 }, BaseEffectType::Weak { magnitude: 24_000 }]
        };
        let mut b = EffectBuilder::new();
        for kind in kinds {
            b.add_effect(BaseEffect { kind, scheduling: when, ..Default::default() });
        }
        b.repeat(Repeat::For(of((long + pause) * times))).gamepads(&able);
        // A controller that cannot after all is no reason to stop the game.
        self.shake = b.finish(all).ok().filter(|e| e.play().is_ok());
    }
    fn take(&mut self, e: EventType) -> Vec<Input> {
        let press = |b, down| button(b).map(|b| Input::Pad(b, down)).into_iter().collect();
        match e {
            EventType::ButtonPressed(gilrs::Button::Unknown, c) => back(c.into_u32(), true),
            EventType::ButtonReleased(gilrs::Button::Unknown, c) => back(c.into_u32(), false),
            EventType::ButtonPressed(b, _) => press(b, true),
            EventType::ButtonReleased(b, _) => press(b, false),
            EventType::AxisChanged(a, v, _) => {
                let (stick, (x, y)) = match a {
                    Axis::LeftStickX | Axis::LeftStickY => (Stick::Left, &mut self.left),
                    Axis::RightStickX | Axis::RightStickY => (Stick::Right, &mut self.right),
                    _ => return vec![],
                };
                // Up is positive for a controller, and down for a screen.
                match a {
                    Axis::LeftStickX | Axis::RightStickX => *x = v,
                    _ => *y = -v,
                }
                vec![Input::Stick(stick, *x, *y)]
            }
            // Nobody is there to let go of what was held.
            EventType::Disconnected => {
                (self.left, self.right) = ((0.0, 0.0), (0.0, 0.0));
                let still = [Stick::Left, Stick::Right].map(|s| Input::Stick(s, 0.0, 0.0));
                still.into_iter().chain(PadButton::ALL.map(|b| Input::Pad(b, false))).collect()
            }
            _ => vec![],
        }
    }
}

/// By their place on an Xbox controller, whatever is printed on them.
fn button(b: gilrs::Button) -> Option<PadButton> {
    use gilrs::Button::*;
    Some(match b {
        South => PadButton::A,
        East => PadButton::B,
        West => PadButton::X,
        North => PadButton::Y,
        LeftTrigger => PadButton::Lb,
        RightTrigger => PadButton::Rb,
        LeftTrigger2 => PadButton::Lt,
        RightTrigger2 => PadButton::Rt,
        Select => PadButton::View,
        Start => PadButton::Menu,
        LeftThumb => PadButton::L3,
        RightThumb => PadButton::R3,
        DPadUp => PadButton::Up,
        DPadDown => PadButton::Down,
        DPadLeft => PadButton::Left,
        DPadRight => PadButton::Right,
        _ => return None,
    })
}

/// The buttons on the back, which Linux tells of on a Steam Deck, a Steam
/// Controller and an Xbox Elite. gilrs has no names for them.
fn back(code: u32, down: bool) -> Vec<Input> {
    // BTN_GRIPL, BTN_GRIPR, BTN_GRIPL2 and BTN_GRIPR2 of <linux/input-event-codes.h>.
    const FIRST: u32 = 0x1_0224;
    let all = [PadButton::L4, PadButton::R4, PadButton::L5, PadButton::R5];
    let b = cfg!(target_os = "linux").then(|| all.get(code.checked_sub(FIRST)? as usize)).flatten();
    b.map(|b| Input::Pad(*b, down)).into_iter().collect()
}

/// Whether this is a Steam Deck, and whether Steam runs us, from the
/// variables that it sets for the games it starts.
pub fn steam(var: impl Fn(&str) -> Option<String>) -> (bool, bool) {
    let deck = var("SteamDeck").as_deref() == Some("1");
    let names = ["SteamGameId", "SteamAppId", "SteamOverlayGameId", "SteamClientLaunch"];
    (deck, deck || names.iter().any(|n| var(n).is_some_and(|v| !v.is_empty() && v != "0")))
}

/// Steam's keyboard on the screen. It is asked for by a link, so that the game
/// needs nothing from Valve; what is typed on it comes as from any keyboard.
#[derive(Default)]
pub struct Keys {
    at: Option<scene::Rect>,
    /// The programs that carried the links.
    gone: Vec<Child>,
}

impl Keys {
    /// Show it below or above the field `at`, or put it away.
    pub fn show(&mut self, at: Option<scene::Rect>) {
        self.gone.retain_mut(|c| matches!(c.try_wait(), Ok(None)));
        if at.is_some() == self.at.is_some() {
            return;
        }
        self.at = at;
        match open(&link(at)).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
            Ok(c) => self.gone.push(c),
            Err(e) => eprintln!("Steam's keyboard cannot be reached: {e}"),
        }
    }
}

/// `Mode=0` is a field of one line, which the return key leaves.
fn link(at: Option<scene::Rect>) -> String {
    match at {
        Some(r) => {
            format!("steam://open/keyboard?XPosition={}&YPosition={}&Width={}&Height={}&Mode=0", r.x, r.y, r.w, r.h)
        }
        None => "steam://close/keyboard".into(),
    }
}
/// The program with which this system opens links.
fn open(link: &str) -> Command {
    let mut c = if cfg!(windows) {
        let mut c = Command::new("rundll32");
        c.arg("url.dll,FileProtocolHandler");
        c
    } else {
        Command::new(if cfg!(target_os = "macos") { "open" } else { "xdg-open" })
    };
    // Steam's overlay is for the game alone, and breaks the helpers it starts.
    c.arg(link).env_remove("LD_PRELOAD");
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_button_of_the_game_is_on_the_controller() {
        use gilrs::Button::*;
        let all = [
            South,
            East,
            West,
            North,
            LeftTrigger,
            RightTrigger,
            LeftTrigger2,
            RightTrigger2,
            Select,
            Start,
            LeftThumb,
            RightThumb,
            DPadUp,
            DPadDown,
            DPadLeft,
            DPadRight,
        ];
        let ours: Vec<PadButton> = all.into_iter().filter_map(button).collect();
        let grips: Vec<Input> = (0x1_0223..0x1_0229).flat_map(|c| back(c, true)).collect();
        assert_eq!(grips.len(), if cfg!(target_os = "linux") { 4 } else { 0 });
        assert_eq!(ours.len() + 4, PadButton::ALL.len(), "and four on the back");
        assert_eq!(button(Mode), None, "that one is Steam's");
    }
    #[test]
    fn a_controller_that_is_pulled_out_lets_go_of_everything() {
        let mut p = Pads { all: None, left: (0.5, -1.0), right: (0.0, 0.0), shake: None };
        let out = p.take(EventType::Disconnected);
        assert_eq!(out.len(), 2 + PadButton::ALL.len());
        assert_eq!(p.left, (0.0, 0.0));
        assert!(p.poll(true).is_empty());
    }
    #[test]
    fn steam_is_known_by_what_it_sets() {
        let with = |set: &'static [(&'static str, &'static str)]| {
            steam(|n| set.iter().find(|s| s.0 == n).map(|s| s.1.to_string()))
        };
        assert_eq!(with(&[]), (false, false));
        assert_eq!(with(&[("SteamDeck", "0"), ("SteamGameId", "123")]), (false, true));
        assert_eq!(with(&[("SteamDeck", "1")]), (true, true));
        assert_eq!(with(&[("SteamGameId", "0")]), (false, false));
    }
    #[test]
    fn the_keyboard_is_asked_for_beside_the_field_and_once() {
        let at = scene::rect(310, 250, 380, 34);
        assert!(link(Some(at)).ends_with("XPosition=310&YPosition=250&Width=380&Height=34&Mode=0"));
        assert_eq!(link(None), "steam://close/keyboard");
        let mut k = Keys::default();
        k.show(None);
        assert!(k.gone.is_empty(), "nothing to put away");
    }
}
