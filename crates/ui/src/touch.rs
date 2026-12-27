//! Fingers on a screen. They move the same pointer as a mouse and a controller,
//! so every button and tool works with them, and all of these can be used in turn:
//!
//! - a tap presses or looks; with a tool in hand it shows where the thing would
//!   stand, and a second tap or a button builds it: see `sketch.rs`;
//! - one finger pulls the land, or a page that scrolls; with a tool in hand it
//!   lays a street or a row of houses, or moves the building that is shown;
//! - two fingers move the land and zoom, and a tap with two means "enough of this";
//! - a finger that rests on a button shows what the button does, and presses
//!   nothing. Tools are the exception: to take one in hand does no harm.
//!
//! Steam may turn a touch into the click of a mouse. On a Steam Deck a pointer that
//! leaps and clicks at once is therefore taken for a finger too.
use crate::*;

/// What a finger does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Finger {
    Down,
    Move,
    Up,
    /// The system took it for something else.
    Lost,
}

/// Units a finger may slip and still tap.
const SLIP: i32 = 12;
/// The same on a button, where nothing else is near.
const ROLL: i32 = 22;
/// Seconds after which a resting finger asks a button what it does.
const REST: f32 = 0.5;
/// Seconds in which two fingers come and go in a tap.
const TAP: f32 = 0.35;
/// Units beside a button that still count as the button.
const NEAR: i32 = 12;
/// How far two fingers spread, as a part of what they were, for one step of zoom.
const SPREAD: f32 = 1.3;
/// Real pixels that a mouse never leaps in one go, and the seconds of rest before.
const LEAP: i32 = 40;
/// A mouse that moves less than this after a finger has not been moved by hand.
const KNOCK: i32 = 4;
const PAUSE: f32 = 0.15;
/// The number of the finger that comes as a mouse.
const GUESS: u64 = u64::MAX;

/// What the fingers on the screen are doing together.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Deed {
    #[default]
    Nothing,
    /// On open land, and it is not clear yet what for.
    Waits,
    /// On a control, which looks pressed.
    Presses,
    /// It asked a control what it does.
    Asks,
    /// It pulls the land or a page.
    Pulls,
    /// It does what a mouse with its button down would: lays a street, paints,
    /// moves the bar of a page or the frame on the small map.
    Draws,
    /// It moves what it has put on the land and not built yet.
    Shifts,
    /// Two of them, and whether they have moved. Then how far apart they were.
    Pair(bool, f32),
}

#[derive(Default)]
pub(crate) struct Touch {
    down: Vec<(u64, (i32, i32))>,
    deed: Deed,
    /// Where and when the first of them came.
    from: (i32, i32),
    since: f32,
    /// The pointer lies where a finger left it, and points at nothing.
    last: bool,
    /// When a mouse last leapt, and when it last moved at all.
    leapt: Option<f32>,
    moved: f32,
}

impl Game {
    /// A finger moved the pointer last, and has left the screen.
    pub(crate) fn untouched(&self) -> bool {
        self.fingers() && self.touch.down.is_empty()
    }
    /// The pointer belongs to fingers.
    pub(crate) fn fingers(&self) -> bool {
        self.touch.last && !self.pad.snapped
    }
    /// The pointer belongs to something else now.
    pub(crate) fn no_fingers(&mut self) {
        self.touch.last = false;
    }
    pub(crate) fn touching(&self) -> bool {
        !self.touch.down.is_empty()
    }
    /// A resting finger wants to know what lies under it.
    pub(crate) fn asks(&self) -> bool {
        self.touch.deed == Deed::Asks
    }

    /// A mouse while there are fingers. True if it should go no further.
    pub(crate) fn beside_fingers(&mut self, i: &Input) -> bool {
        let guessed = self.touch.down.first().is_some_and(|f| f.0 == GUESS);
        match *i {
            Input::Move(x, y) if guessed => self.touched(GUESS, x, y, Finger::Move),
            Input::Up(Button::Left) if guessed => {
                let (x, y) = self.touch.down[0].1;
                self.touched(GUESS, x, y, Finger::Up)
            }
            Input::Move(x, y) if !self.touching() => {
                let leap = (x - self.pad.mouse.0).abs().max((y - self.pad.mouse.1).abs());
                if self.fingers() && leap < KNOCK {
                    return true;
                }
                // The next touch may fall close to the last.
                let far = leap >= if self.touch.last { SLIP } else { LEAP };
                let sudden = far && self.time - self.touch.moved > PAUSE;
                self.touch.leapt = sudden.then_some(self.time);
                (self.touch.moved, self.touch.last) = (self.time, self.touch.last && sudden);
                return false;
            }
            Input::Down(Button::Left) if self.deck && !self.touching() => {
                let same = self.touch.last && self.time - self.touch.moved > PAUSE;
                if !same && self.touch.leapt.is_none_or(|t| self.time - t > 0.05) {
                    self.touch.last = false;
                    return false;
                }
                let (x, y) = self.ptr.at;
                self.touched(GUESS, x, y, Finger::Down)
            }
            // The system moves its own pointer along with a finger.
            Input::Move(..) | Input::Down(_) | Input::Up(_) => return self.touching(),
            _ => return false,
        }
        true
    }

    pub(crate) fn touched(&mut self, id: u64, x: i32, y: i32, what: Finger) {
        let place = self.touch.down.iter().position(|f| f.0 == id);
        match (what, place) {
            (Finger::Down, None) => {
                self.touch.down.push((id, (x, y)));
                self.lay((x, y));
            }
            (Finger::Move, Some(i)) => {
                self.touch.down[i].1 = (x, y);
                self.slide();
            }
            (Finger::Up | Finger::Lost, Some(i)) => {
                self.touch.down[i].1 = (x, y);
                self.take_off(i, what == Finger::Lost);
            }
            _ => {}
        }
        self.pad.mouse = self.ptr.at;
    }

    /// One more finger on the screen.
    fn lay(&mut self, at: (i32, i32)) {
        if self.touch.down.len() > 1 {
            // Whatever the first began is not meant.
            if !matches!(self.touch.deed, Deed::Pair(..)) {
                self.let_go();
                self.touch.deed = Deed::Pair(false, 0.0);
            }
            return self.hold_apart();
        }
        (self.touch.last, self.pad.snapped) = (true, false);
        (self.touch.from, self.touch.since, self.ptr.at) = (at, self.time, at);
        let k = self.scale();
        let bar = self.rolls.grab((at.0 / k, at.1 / k));
        self.rolls.drop();
        let hit = self.hits.iter().rev().find(|h| h.r.has(at.0 / k, at.1 / k)).map(|h| &h.act);
        self.touch.deed = match hit {
            _ if bar || matches!(hit, Some(Act::Minimap)) => Deed::Draws,
            None if self.on_land() && self.dialog.is_none() && self.asking.is_none() => Deed::Waits,
            _ => Deed::Presses,
        };
        if self.touch.deed == Deed::Presses {
            self.lean();
        }
        if self.touch.deed != Deed::Waits {
            self.take_input(Input::Down(Button::Left));
        }
    }

    /// A finger is wider than an arrow: beside a button it means the button.
    fn lean(&mut self) {
        let k = self.scale();
        let (x, y) = (self.ptr.at.0 / k, self.ptr.at.1 / k);
        let idle = |h: &Hit| matches!(h.act, Act::Nothing) && h.key.is_empty();
        let Some(top) = self.hits.iter().rposition(|h| h.r.has(x, y)).filter(|i| idle(&self.hits[*i])) else { return };
        let near = |h: &Hit| {
            let (dx, dy) = ((h.r.x - x).max(x - h.r.x - h.r.w + 1), (h.r.y - y).max(y - h.r.y - h.r.h + 1));
            (h.r.w > 0 && !idle(h)).then_some(dx.max(dy)).filter(|d| *d <= NEAR)
        };
        // Only what lies on the same paper: that is drawn after it.
        if let Some(h) = self.hits[top..].iter().filter(|h| near(h).is_some()).min_by_key(|h| near(h)) {
            let to = (x.clamp(h.r.x, h.r.x + h.r.w - 1), y.clamp(h.r.y, h.r.y + h.r.h - 1));
            self.ptr.at = (to.0 * k, to.1 * k);
        }
    }

    /// The fingers have moved.
    fn slide(&mut self) {
        if let Deed::Pair(moved, apart) = self.touch.deed {
            return self.slide_pair(moved, apart);
        }
        let (at, k) = (self.touch.down[0].1, self.scale());
        let slip = if matches!(self.touch.deed, Deed::Presses | Deed::Asks) { ROLL } else { SLIP };
        let (dx, dy) = (at.0 - self.touch.from.0, at.1 - self.touch.from.1);
        let slipped = dx.abs().max(dy.abs()) > slip * k;
        if self.touch.deed == Deed::Waits && slipped && self.sketches() && self.sketch_grab(self.touch.from) {
            self.touch.deed = Deed::Shifts;
        }
        match self.touch.deed {
            Deed::Shifts => self.sketch_shift((dx, dy)),
            Deed::Waits if slipped && (self.tool.is_some() || self.screen == Screen::Atelier) => {
                // From where the finger came down.
                self.ptr.at = self.touch.from;
                self.take_input(Input::Down(Button::Left));
                self.touch.deed = Deed::Draws;
                self.take_input(Input::Move(at.0, at.1));
            }
            Deed::Waits | Deed::Presses | Deed::Asks if slipped => {
                self.let_go();
                self.touch.deed = Deed::Pulls;
                self.ptr.at = self.touch.from;
                self.pull(at);
            }
            Deed::Pulls => self.pull(at),
            Deed::Draws => self.take_input(Input::Move(at.0, at.1)),
            _ => {}
        }
    }
    /// The land or the page follows the finger.
    fn pull(&mut self, to: (i32, i32)) {
        let k = self.scale();
        let (dx, dy) = (to.0 - self.ptr.at.0, to.1 - self.ptr.at.1);
        let from = (self.touch.from.0 / k, self.touch.from.1 / k);
        // The page that it began on, wherever the finger is by now.
        if !self.rolls.wheel(from, self.ptr.at.1 / k - to.1 / k) && self.pulls_land() {
            self.pan_by(-dx as f64, -dy as f64);
        }
        self.ptr.at = to;
    }
    /// It began on the land, not on a window over it.
    fn pulls_land(&self) -> bool {
        let k = self.scale();
        let from = (self.touch.from.0 / k, self.touch.from.1 / k);
        self.on_land() && self.dialog.is_none() && !self.hits.iter().any(|h| h.r.has(from.0, from.1))
    }

    /// The point between the fingers, and how far apart they are.
    fn between(&self) -> ((i32, i32), f32) {
        let f = &self.touch.down;
        let n = f.len().max(1) as i32;
        let mid = (f.iter().map(|f| f.1.0).sum::<i32>() / n, f.iter().map(|f| f.1.1).sum::<i32>() / n);
        let apart = match f[..] {
            [a, b, ..] => ((a.1.0 - b.1.0) as f32).hypot((a.1.1 - b.1.1) as f32),
            _ => 0.0,
        };
        (mid, apart)
    }
    /// Measure from here, as when a finger comes or goes.
    fn hold_apart(&mut self) {
        let (mid, apart) = self.between();
        self.ptr.at = mid;
        if let Deed::Pair(_, a) = &mut self.touch.deed {
            *a = apart;
        }
    }
    fn slide_pair(&mut self, moved: bool, was: f32) {
        let (mid, apart) = self.between();
        let (dx, dy) = (mid.0 - self.ptr.at.0, mid.1 - self.ptr.at.1);
        let slip = (SLIP * self.scale()) as f32;
        if !moved && dx.abs().max(dy.abs()) as f32 <= slip && (apart - was).abs() <= slip {
            return;
        }
        let k = self.scale();
        if self.on_land() && self.dialog.is_none() && self.page.is_none() {
            self.pan_by(-dx as f64, -dy as f64);
        } else {
            self.rolls.wheel((mid.0 / k, mid.1 / k), self.ptr.at.1 / k - mid.1 / k);
        }
        self.ptr.at = mid;
        let step = if was <= 0.0 { 0 } else { (apart >= was * SPREAD) as i32 - (apart * SPREAD <= was) as i32 };
        if step != 0 && self.on_land() && self.dialog.is_none() && self.page.is_none() {
            self.zoom_at(step, mid);
        }
        self.touch.deed = Deed::Pair(true, if step == 0 { was } else { apart });
    }

    /// A finger leaves the screen.
    fn take_off(&mut self, i: usize, lost: bool) {
        if self.touch.down.len() > 1 {
            self.touch.down.remove(i);
            return self.hold_apart();
        }
        // It still points while it does what it came for.
        self.finish(self.touch.down[i].1, lost);
        self.drop_touch();
    }
    fn finish(&mut self, at: (i32, i32), lost: bool) {
        let quick = self.time - self.touch.since < TAP;
        let deed = std::mem::take(&mut self.touch.deed);
        if lost {
            return self.let_go();
        }
        if self.bare && matches!(deed, Deed::Waits | Deed::Pair(false, _)) {
            self.bare = false;
            return;
        }
        match deed {
            Deed::Waits if self.sketches() => self.sketch_tap(),
            Deed::Asks => {
                let k = self.scale();
                let (x, y) = (self.ptr.at.0 / k, self.ptr.at.1 / k);
                let act = self.hits.iter().rev().find(|h| h.r.has(x, y)).map(|h| h.act.clone());
                if let Some(a @ (Act::Tool(_) | Act::Shelf(_))) = act {
                    self.act(a);
                }
            }
            Deed::Waits => {
                self.take_input(Input::Down(Button::Left));
                self.take_input(Input::Up(Button::Left));
            }
            Deed::Draws => {
                self.take_input(Input::Move(at.0, at.1));
                self.take_input(Input::Up(Button::Left));
            }
            Deed::Presses => self.take_input(Input::Up(Button::Left)),
            Deed::Pair(false, _) if quick => self.enough(),
            _ => self.let_go(),
        }
    }
    /// Forget what the button of the pointer began.
    fn let_go(&mut self) {
        self.rolls.drop();
        (self.ptr.down, self.ptr.drag, self.ptr.pressed, self.ptr.on_minimap) = (false, None, None, false);
        self.lift();
    }
    pub(crate) fn drop_touch(&mut self) {
        self.touch.down.clear();
        self.touch.deed = Deed::Nothing;
    }

    /// A finger that rests on a button asks what it does.
    pub(crate) fn update_touch(&mut self) {
        if self.touch.deed == Deed::Presses && self.time - self.touch.since >= REST {
            let k = self.scale();
            let (x, y) = (self.ptr.at.0 / k, self.ptr.at.1 / k);
            if self.hits.iter().rev().find(|h| h.r.has(x, y)).is_some_and(|h| !h.tip.is_empty()) {
                self.let_go();
                self.touch.deed = Deed::Asks;
            }
        }
    }
}
