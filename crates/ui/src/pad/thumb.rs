//! The touchpads of a Steam Deck. The land hangs on one thumb and goes on a little
//! when it lifts; in a window that thumb scrolls. The other one has the pointer. Which
//! is which the player decides.
//!
//! The host reads both pads from the Deck itself, and Steam makes something of the same
//! thumbs too: a mouse, a stick, a wheel, a click, by settings that the game does not
//! know. All of that is passed over, so that the pads always do the same.
use super::*;

/// One of the player's hands, and what lies under it.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Hand {
    Left,
    Right,
}
impl Hand {
    pub const BOTH: [Hand; 2] = [Hand::Left, Hand::Right];
    pub fn other(self) -> Hand {
        Hand::BOTH[1 - self as usize]
    }
}

/// How far the land goes, in points, when the thumb crosses half of the pad.
const REACH: f32 = 560.0;
/// The same for the pointer when the thumb goes slowly, and how much farther it goes
/// for a quick one: a slow thumb aims, a quick one crosses the screen.
const AIM: f32 = 420.0;
const DASH: f32 = 1.2;
/// The part of the pad that a quick thumb crosses from one report to the next.
const QUICK: f32 = 0.12;
/// Beyond this a pressed thumb has come to the rim, and what it draws goes on by
/// itself, so many points a second.
const RIM: f32 = 0.8;
const ON: f32 = 420.0;
/// The part of its speed that the land has left after a second of gliding.
const LEFT_OVER: f32 = 0.004;
/// Points a second below which it stands.
const SLOW: f32 = 30.0;
/// Points of the way between two ticks.
const NOTCH: f32 = 40.0;
/// Seconds after the thumb in which Steam may still send what it made of it.
const AFTER: f32 = 0.5;
/// The same after a press of the pad.
const CLICK: f32 = 0.3;

#[derive(Default)]
struct Thumb {
    at: Option<(f32, f32)>,
    /// When it was last there, and when it last pressed.
    last: Option<f32>,
    clicked: Option<f32>,
}

#[derive(Default)]
pub(crate) struct Thumbs {
    of: [Thumb; 2],
    /// Points that have not been told to the land yet.
    moved: (f32, f32),
    /// Points a second.
    speed: (f32, f32),
    /// The way since the last tick.
    way: f32,
    /// Parts of a point that the pointer has still to go.
    rest: (f32, f32),
    /// A press of the pad holds the button of the pointer.
    presses: bool,
    /// The game moved the pointer by a pad last, so the system's arrow lies elsewhere.
    pub(super) steers: bool,
}
impl Thumbs {
    /// Let go. The pointer stays whose it is.
    pub(super) fn lift(&mut self) {
        *self = Thumbs { steers: self.steers, ..Default::default() };
    }
}

impl Game {
    /// The hand whose touchpad moves the land.
    pub(crate) fn land_hand(&self) -> Hand {
        if self.profile.settings.swap_pads { Hand::Right } else { Hand::Left }
    }
    /// That thumb lies on its touchpad.
    pub(crate) fn rests(&self, h: Hand) -> bool {
        self.pad.thumbs.of[h as usize].at.is_some()
    }
    /// That touchpad is pressed.
    pub(crate) fn squeezes(&self, h: Hand) -> bool {
        self.pad.down_pads[h as usize]
    }
    /// The pointer is moved by a pad that the game reads itself.
    pub(crate) fn steers(&self) -> bool {
        self.pad.thumbs.steers && !self.pad.snapped && !self.fingers()
    }

    pub(crate) fn thumb(&mut self, h: Hand, to: Option<(f32, f32)>) {
        (self.pad.held, self.pad.last) = (true, self.time);
        let land = h == self.land_hand();
        let s = &self.profile.settings;
        let pace = Settings::pace(if land { s.pad_view } else { s.pad_pointer });
        let t = &mut self.pad.thumbs;
        let was = std::mem::replace(&mut t.of[h as usize].at, to);
        t.of[h as usize].last = Some(self.time);
        match (was, to) {
            (Some(a), Some(b)) if land => {
                let by = ((b.0 - a.0) * REACH * pace, (b.1 - a.1) * REACH * pace);
                t.moved = (t.moved.0 + by.0, t.moved.1 + by.1);
                t.way += by.0.hypot(by.1);
                let notch = t.way >= NOTCH;
                t.way %= NOTCH;
                if notch {
                    self.tick_pad(h);
                }
            }
            (Some(a), Some(b)) => {
                let by = (b.0 - a.0, b.1 - a.1);
                let far = pace * AIM * (1.0 + DASH * (by.0.hypot(by.1) / QUICK).min(1.0));
                self.steer((by.0 * far, by.1 * far));
            }
            // It stops what still glides.
            (None, Some(_)) if land => (t.moved, t.speed, t.way) = Default::default(),
            _ => {}
        }
    }
    /// How far a thumb may take the pointer: over the land and what lies open on it. In a
    /// window, or if the player wants that, everywhere.
    fn reach(&self) -> Rect {
        let (w, h) = self.units();
        if self.profile.settings.free_pointer || !self.over_land() {
            return rect(0, 0, w, h);
        }
        let mut all = self.field();
        for (i, l) in self.layers.iter().enumerate() {
            if !["info", "drawer", "sketch"].contains(&l.0) {
                continue;
            }
            let end = self.layers.get(i + 1).map_or(self.hits.len(), |l| l.1);
            for r in self.hits[l.1..end].iter().map(|h| h.r).filter(|r| r.w > 0) {
                let (x, y) = (all.x.min(r.x), all.y.min(r.y));
                all = rect(x, y, (all.x + all.w).max(r.x + r.w) - x, (all.y + all.h).max(r.y + r.h) - y);
            }
        }
        all
    }
    /// The pointer goes with a thumb, so many points.
    fn steer(&mut self, by: (f32, f32)) {
        let (k, r) = (self.scale(), self.reach());
        let t = &mut self.pad.thumbs;
        let to = (t.rest.0 + by.0 * k as f32, t.rest.1 + by.1 * k as f32);
        t.rest = (to.0.fract(), to.1.fract());
        t.steers = true;
        let (x, y) = (self.ptr.at.0 + to.0.trunc() as i32, self.ptr.at.1 + to.1.trunc() as i32);
        let at = (x.clamp(r.x * k, (r.x + r.w) * k - 1), y.clamp(r.y * k, (r.y + r.h) * k - 1));
        (self.pad.moved, self.pad.snapped) = (self.time, false);
        self.no_fingers();
        self.take_input(Input::Move(at.0, at.1));
    }

    /// A street may be longer than the pad is wide: with the thumb at the rim and pressed the
    /// pointer goes on, and at the end of the screen the land comes to meet it.
    fn draw_on(&mut self, dt: f32) {
        let Some(at) = self.pad.thumbs.of[self.land_hand().other() as usize].at else { return };
        let far = at.0.hypot(at.1);
        if !self.pad.thumbs.presses || self.ptr.drag.is_none() || far < RIM {
            return;
        }
        let (by, was) = ((at.0 / far * ON * dt, at.1 / far * ON * dt), self.ptr.at);
        self.steer(by);
        let k = self.scale() as f32;
        let left = |d: f32, went: i32| if went == 0 { (d * k) as f64 } else { 0.0 };
        let (x, y) = (left(by.0, self.ptr.at.0 - was.0), left(by.1, self.ptr.at.1 - was.1));
        // A step too small to see is no end of the screen.
        let (x, y) = (if by.0.abs() * k < 1.5 { 0.0 } else { x }, if by.1.abs() * k < 1.5 { 0.0 } else { y });
        if (x, y) != (0.0, 0.0) {
            self.pan_by(x, y);
        }
        self.stirred = self.time;
    }

    /// A touchpad is pressed, or let go. The pointer's one is the button of a mouse, the
    /// other one means "enough of this", as B does.
    pub(crate) fn squeeze(&mut self, h: Hand, down: bool) {
        self.pad.down_pads[h as usize] = down;
        if !down {
            if h != self.land_hand() && std::mem::take(&mut self.pad.thumbs.presses) {
                self.take_input(Input::Up(Button::Left));
            }
            return;
        }
        self.pad.thumbs.of[h as usize].clicked = Some(self.time);
        (self.pad.held, self.pad.last) = (true, self.time);
        if std::mem::take(&mut self.bare) {
            return;
        }
        if h == self.land_hand() {
            // Not a thumb that pushes a little too hard while it pulls the land.
            let s = self.pad.thumbs.speed;
            if s.0.hypot(s.1) < SLOW {
                self.pad_back();
            }
        } else if self.fingers() {
            // The pointer still lies where a finger was.
            if !self.touching() {
                self.snap();
            }
        } else if !self.ptr.down {
            // Otherwise Steam's click was quicker.
            self.pad.thumbs.presses = true;
            self.take_input(Input::Down(Button::Left));
        }
    }

    /// What Steam made of a thumb that the game has seen itself. A thumb cannot be in
    /// two places, so that is no wish of the player.
    pub(crate) fn thumb_made(&self, i: &Input) -> bool {
        let t = &self.pad.thumbs;
        let lately = |h: Hand| {
            let t = &t.of[h as usize];
            t.at.is_some() || t.last.is_some_and(|l| self.time - l < AFTER)
        };
        let clicked = Hand::BOTH.map(|h| t.of[h as usize].clicked.is_some_and(|c| self.time - c < CLICK));
        let (left, right) = (lately(Hand::Left), lately(Hand::Right));
        match *i {
            Input::Scroll { .. } => left || right,
            // With one thumb on the land there may be a real mouse in the other hand.
            Input::Move(..) => right || left && t.steers,
            Input::Pad(PadButton::L3, down) => down && left,
            Input::Pad(PadButton::R3, down) => down && right,
            Input::Pad(PadButton::A, down) => down && (clicked[0] || clicked[1]),
            Input::Pad(b, down) => left && down && b.way().is_some(),
            Input::Stick(Stick::Left, x, y) => left && (x, y) != (0.0, 0.0),
            Input::Stick(Stick::Right, x, y) => right && (x, y) != (0.0, 0.0),
            // A trigger may be set to click, so only a press of a pad stands against it.
            Input::Down(_) => clicked[0] || clicked[1],
            Input::Up(_) => self.pad.thumbs.presses,
            _ => false,
        }
    }

    pub(crate) fn update_thumbs(&mut self, dt: f32) {
        self.draw_on(dt);
        let there = self.rests(self.land_hand());
        let t = &mut self.pad.thumbs;
        let by = if there || t.moved != (0.0, 0.0) {
            // How fast it goes, from the last few pictures.
            let of = |old: f32, d: f32| old * 0.5 + d / dt.max(0.001) * 0.5;
            t.speed = (of(t.speed.0, t.moved.0), of(t.speed.1, t.moved.1));
            std::mem::take(&mut t.moved)
        } else if t.speed != (0.0, 0.0) {
            let keep = LEFT_OVER.powf(dt);
            t.speed = (t.speed.0 * keep, t.speed.1 * keep);
            if t.speed.0.hypot(t.speed.1) < SLOW {
                t.speed = (0.0, 0.0);
            }
            (t.speed.0 * dt, t.speed.1 * dt)
        } else {
            return;
        };
        if by == (0.0, 0.0) {
            return;
        }
        (self.stirred, self.pad.last) = (self.time, self.time);
        if self.over_land() {
            let k = self.scale() as f64;
            self.pan_by(-by.0 as f64 * k, -by.1 as f64 * k);
        } else {
            self.pad.roll -= by.1;
        }
    }
}
