//! A game controller. It moves the same pointer that a mouse moves, so every
//! button, tip and drag of the game works with it:
//!
//! - in menus and panels the pointer leaps from control to control;
//! - over the land it rests in the middle of the view, and the land moves.
//!
//! A real mouse may be used at the same time. On a Steam Deck the right
//! touchpad is one: when it moves, the pointer is free and follows it; the
//! buttons then act where it points. See docs/CONTROLLER.md.
use crate::*;
use scene::{Rect, Rgba, Style, rect};
use sim::Command;
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum PadButton {
    A,
    B,
    X,
    Y,
    Lb,
    Rb,
    Lt,
    Rt,
    View,
    Menu,
    L3,
    R3,
    /// The buttons on the back: two on some controllers, four on a Steam Deck.
    L4,
    R4,
    L5,
    R5,
    Up,
    Down,
    Left,
    Right,
}
impl PadButton {
    pub const ALL: [PadButton; 20] = [
        PadButton::A,
        PadButton::B,
        PadButton::X,
        PadButton::Y,
        PadButton::Lb,
        PadButton::Rb,
        PadButton::Lt,
        PadButton::Rt,
        PadButton::View,
        PadButton::Menu,
        PadButton::L3,
        PadButton::R3,
        PadButton::L4,
        PadButton::R4,
        PadButton::L5,
        PadButton::R5,
        PadButton::Up,
        PadButton::Down,
        PadButton::Left,
        PadButton::Right,
    ];
    /// What is written on it, on an Xbox controller or on a Steam Deck.
    fn cap(self, deck: bool) -> &'static str {
        match self {
            PadButton::A => "A",                          // words: skip
            PadButton::B => "B",                          // words: skip
            PadButton::X => "X",                          // words: skip
            PadButton::Y => "Y",                          // words: skip
            PadButton::Lb => ["LB", "L1"][deck as usize], // words: skip
            PadButton::Rb => ["RB", "R1"][deck as usize], // words: skip
            PadButton::Lt => ["LT", "L2"][deck as usize], // words: skip
            PadButton::Rt => ["RT", "R2"][deck as usize], // words: skip
            PadButton::L3 => "L3",                        // words: skip
            PadButton::R3 => "R3",                        // words: skip
            PadButton::L4 => "L4",                        // words: skip
            PadButton::R4 => "R4",                        // words: skip
            PadButton::L5 => "L5",                        // words: skip
            PadButton::R5 => "R5",                        // words: skip
            _ => "",
        }
    }
    fn way(self) -> Option<(i32, i32)> {
        Some(match self {
            PadButton::Up => (0, -1),
            PadButton::Down => (0, 1),
            PadButton::Left => (-1, 0),
            PadButton::Right => (1, 0),
            _ => return None,
        })
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stick {
    Left,
    Right,
}

/// What the controller works on while the land is on the screen and no window
/// lies over it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Zone {
    #[default]
    Land,
    Side,
    /// The paper about the building or the person that was clicked.
    Info,
}

/// One set of controls: a screen, a window over it, a page, or a part of these.
type Place = (Option<&'static str>, Screen, Option<Dialog>, Option<Page>);

#[derive(Default)]
pub struct Pad {
    /// A controller was used last, so its buttons are named on the screen.
    pub held: bool,
    /// The controller has the pointer, and a mouse has not moved since.
    pub(crate) snapped: bool,
    pub(crate) zone: Zone,
    /// The control to go to when it is next on the screen.
    pub(crate) want: Option<String>,
    /// The control under the pointer.
    pub(crate) focus: Option<String>,
    left: (f32, f32),
    right: (f32, f32),
    down: BTreeSet<PadButton>,
    /// Seconds until a held direction, or a held trigger, counts again.
    step: f32,
    /// The held direction has counted once.
    pushed: bool,
    zoom: f32,
    /// A step that waits until a page has scrolled.
    pending: Option<(i32, i32)>,
    roll: f32,
    /// What was before the player in the last frame.
    place: Option<Place>,
    /// Buttons on the back were used, so there are some.
    back: bool,
    /// The control that was chosen last in each place, to come back to.
    been: Vec<(Place, String)>,
    /// Where the mouse itself is, and when it and the controller last moved.
    mouse: (i32, i32),
    moved: f32,
    last: f32,
}
/// The first wait before a held direction repeats, and the later ones.
const FIRST: f32 = 0.35;
const NEXT: f32 = 0.11;
/// Seconds in which the other hand's device still counts as in use.
const TOGETHER: f32 = 8.0;
/// A mouse that moves less than this has only been knocked.
const KNOCK: i32 = 5;
/// Controls that a window would rather have chosen first.
const FIRST_CHOICE: [&str; 3] = ["brief:start", "won:leave", "save:new"];

fn curve(v: (f32, f32)) -> (f64, f64) {
    // Gentle near the middle and fast at the rim.
    let n = v.0.hypot(v.1).min(1.0);
    ((v.0 * n) as f64, (v.1 * n) as f64)
}

impl Game {
    /// The pointer of the system should not be seen: the controller has its own.
    pub fn hides_pointer(&self) -> bool {
        self.pad.snapped
    }
    /// The control that the controller would press now.
    pub fn chosen(&self) -> Option<&str> {
        self.pad.focus.as_deref()
    }
    /// Every control that it can go to without leaving this part of the screen.
    pub fn choices(&self) -> Vec<String> {
        let all = self.part().map(|p| self.controls(p)).unwrap_or_default();
        all.into_iter().map(|c| self.hits[c.0].key.clone()).collect()
    }
    /// Go straight to one of them.
    pub fn choose(&mut self, key: &str) -> bool {
        let Some(part) = self.part() else { return false };
        let found = self.controls(part).into_iter().find(|c| self.hits[c.0].key == key);
        self.pad.snapped = true;
        if let Some((i, at)) = found {
            self.point_at(i, at);
        }
        found.is_some()
    }
    /// Something came from a mouse or a keyboard. True if it should go no further.
    pub(crate) fn other_hand(&mut self, i: &Input) -> bool {
        if let Input::Move(x, y) = *i {
            let (dx, dy) = (x - self.pad.mouse.0, y - self.pad.mouse.1);
            if self.pad.snapped && dx.abs() + dy.abs() < KNOCK {
                return true;
            }
            (self.pad.mouse, self.pad.moved, self.pad.snapped) = ((x, y), self.time, false);
        }
        // On a Steam Deck keys come from the buttons on its back, which Steam can
        // make press them.
        let back = self.deck && matches!(i, Input::Key(k, true) if self.back_key(k));
        self.pad.back |= back;
        let pressed = matches!(i, Input::Down(_) | Input::Key(_, true)) && !back;
        if pressed && self.time - self.pad.last > TOGETHER {
            self.pad.held = false;
        }
        false
    }

    /// Whether a key has the work of a button on the back.
    fn back_key(&self, k: &str) -> bool {
        let order = self.profile.settings.order_of(k);
        order.is_some_and(|o| ["same", "clear", "road", "house"].contains(&o))
    }

    /// The part of the screen whose controls the pointer leaps between. None
    /// while it rests over the land.
    fn part(&self) -> Option<&'static str> {
        if self.dialog.is_some() {
            Some("dialog")
        } else if !self.on_land() {
            Some("")
        } else if self.page.is_some() {
            Some("page")
        } else if self.shelf.is_some() || self.views {
            Some("drawer")
        } else {
            match self.pad.zone {
                Zone::Land => None,
                Zone::Side => Some("side"),
                Zone::Info => Some("info"),
            }
        }
    }
    /// The controls of a part of the screen that can be pressed, and a point on
    /// each that nothing covers.
    fn controls(&self, place: &str) -> Vec<(usize, (i32, i32))> {
        let from = self.layers.iter().rposition(|l| l.0 == place);
        let (from, to) = match from {
            Some(i) => (self.layers[i].1, self.layers.get(i + 1).map_or(self.hits.len(), |l| l.1)),
            None if place.is_empty() => (0, self.hits.len()),
            None => return vec![],
        };
        let point = |i: usize| {
            let h = &self.hits[i];
            let good = h.r.w > 0 && !h.key.is_empty() && !matches!(h.act, Act::Nothing | Act::Minimap);
            let free = |p: &(i32, i32)| self.hits.iter().rposition(|h| h.r.has(p.0, p.1)) == Some(i);
            let mid = h.r.y + h.r.h / 2;
            let points = [(h.r.x + h.r.w / 2, mid), (h.r.x + h.r.w / 6, mid)];
            good.then(|| points.into_iter().find(free)).flatten()
        };
        (from..to).filter_map(|i| Some((i, point(i)?))).collect()
    }
    fn point_at(&mut self, i: usize, at: (i32, i32)) {
        let k = self.scale();
        self.pad.focus = Some(self.hits[i].key.clone());
        self.mouse = (at.0 * k, at.1 * k);
    }
    /// After each frame: keep the pointer on a control, wherever it went.
    pub(crate) fn settle(&mut self) {
        let place = self.part();
        let now: Place = (place, self.screen, self.dialog, self.page);
        let new = self.pad.place.replace(now) != Some(now);
        if !self.pad.snapped {
            self.pad.focus = None;
            return;
        }
        let Some(place) = place else {
            self.pad.focus = None;
            if new {
                self.mouse = self.middle();
            }
            return;
        };
        let all = self.controls(place);
        let called = |key: &str| all.iter().find(|c| self.hits[c.0].key == key).copied();
        let wanted = self.pad.want.as_deref().and_then(called);
        if wanted.is_some() {
            self.pad.want = None;
        }
        let kept = || self.pad.focus.as_deref().filter(|_| !new).and_then(called);
        let been = || self.pad.been.iter().find(|b| b.0 == now).and_then(|b| called(&b.1));
        let first = || FIRST_CHOICE.into_iter().find_map(called).or_else(been).or(all.first().copied());
        let first = || new.then(first).flatten();
        let k = self.scale();
        let far = |p: (i32, i32)| (p.0 - self.mouse.0 / k).pow(2) + (p.1 - self.mouse.1 / k).pow(2);
        let near = || all.iter().min_by_key(|c| far(c.1)).copied();
        match wanted.or_else(kept).or_else(first).or_else(near) {
            Some((i, at)) => self.point_at(i, at),
            None => {
                self.pad.focus = None;
                let f = self.field();
                self.mouse = ((f.x + f.w / 2) * k, (f.y + f.h / 2) * k);
            }
        }
        if let Some(way) = self.pad.pending.take() {
            self.leap(way, false);
        }
        if let Some(key) = self.pad.focus.clone() {
            self.pad.been.retain(|b| b.0 != now);
            self.pad.been.push((now, key));
        }
    }
    /// To the next control in a direction. A page scrolls when it ends there.
    fn leap(&mut self, way: (i32, i32), scrolls: bool) {
        let Some(place) = self.part() else { return };
        let all = self.controls(place);
        let k = self.scale();
        let here = (self.mouse.0 / k, self.mouse.1 / k);
        let Some(now) = all.iter().find(|c| Some(&self.hits[c.0].key) == self.pad.focus.as_ref()) else {
            self.pad.roll += way.1 as f32 * 60.0;
            return;
        };
        let a = self.hits[now.0].r;
        // Along the way, and how far aside.
        let measure = |b: Rect| {
            let apart = |a0: i32, a1: i32, b0: i32, b1: i32| (b0 - a1).max(a0 - b1).max(0);
            let mid = |r: Rect| (r.x + r.w / 2, r.y + r.h / 2);
            let (ma, mb) = (mid(a), mid(b));
            let (along, aside, off) = if way.0 != 0 {
                let gap = if way.0 > 0 { b.x - (a.x + a.w) } else { a.x - (b.x + b.w) };
                (gap, apart(a.y, a.y + a.h, b.y, b.y + b.h), (ma.1 - mb.1).abs())
            } else {
                let gap = if way.1 > 0 { b.y - (a.y + a.h) } else { a.y - (b.y + b.h) };
                (gap, apart(a.x, a.x + a.w, b.x, b.x + b.w), (ma.0 - mb.0).abs())
            };
            // Neighbours may touch, and overlap by a hair.
            (along >= -6).then_some(along.max(0) * 4 + aside * 12 + off)
        };
        let best = all
            .iter()
            .filter(|c| c.0 != now.0)
            .filter_map(|c| Some((measure(self.hits[c.0].r)?, *c)))
            .min_by_key(|m| m.0)
            .map(|m| m.1);
        // Inside a part that scrolls, go on there before leaving it.
        let roll = self.rolls.seen.iter().rev().find(|r| r.r.has(here.0, here.1)).cloned();
        if let (Some(r), true) = (roll, scrolls && way.0 == 0) {
            let at = self.rolls.at(&r.key).clamp(0, r.most);
            let more = if way.1 > 0 { at < r.most } else { at > 0 };
            if more && !best.is_some_and(|b| r.r.has(b.1.0, b.1.1)) {
                self.rolls.wheel(here, way.1 * 60);
                self.pad.pending = Some(way);
                return;
            }
        }
        if let Some((i, at)) = best {
            self.point_at(i, at);
        }
    }

    /// The controller takes the pointer.
    fn snap(&mut self) {
        if !std::mem::replace(&mut self.pad.snapped, true) {
            match self.part() {
                Some(_) => self.settle(),
                None => self.mouse = self.middle(),
            }
        }
    }
    fn go_to(&mut self, z: Zone, want: &str) {
        self.pad.zone = z;
        self.pad.want = Some(want.into()).filter(|w: &String| !w.is_empty());
        (self.pad.snapped, self.pad.place) = (true, None);
        if z == Zone::Land {
            self.mouse = self.middle();
        }
    }
    /// Nothing but the land is before the player.
    fn over_land(&self) -> bool {
        self.on_land() && self.dialog.is_none() && self.page.is_none()
    }
    fn next_step(&mut self, way: (i32, i32)) {
        if self.part().is_some() {
            return self.leap(way, true);
        }
        // One tile along an axis of the land, so any tile can be reached.
        self.mouse = self.middle();
        let t = self.cam.tile_width();
        self.pan_by(((way.0 - way.1) * t / 2) as f64, ((way.0 + way.1) * t / 4) as f64);
    }

    pub(crate) fn pad_button(&mut self, b: PadButton, down: bool) {
        (self.pad.held, self.pad.last) = (true, self.time);
        if !down {
            let was = self.pad.down.remove(&b);
            if was && b == PadButton::A {
                self.take_input(Input::Up(Button::Left));
            }
            return;
        }
        if !self.pad.down.insert(b) {
            return;
        }
        if self.bare {
            self.bare = false;
            return;
        }
        if let Some(way) = b.way() {
            let fresh = !self.pad.snapped;
            self.snap();
            (self.pad.step, self.pad.pushed) = (FIRST, true);
            // The first press only shows where the pointer is.
            if !fresh || self.part().is_none() {
                self.next_step(way);
            }
            return;
        }
        let land = self.over_land();
        let editor = self.screen == Screen::Atelier;
        match b {
            PadButton::A => self.take_input(Input::Down(Button::Left)),
            PadButton::B => self.pad_back(),
            PadButton::X if land && self.pad.zone != Zone::Land => self.go_to(Zone::Land, ""),
            PadButton::X if land && (self.selected.is_some() || self.walker.is_some()) => self.go_to(Zone::Info, ""),
            PadButton::X if land => self.go_to(Zone::Side, if editor { "ground:Grass" } else { "tool:road" }),
            PadButton::Y if land && editor => self.turn(true),
            PadButton::Y if land && self.tool.is_some() => self.act(Act::Do(Command::Undo)),
            PadButton::Y if land => {
                (self.shelf, self.views) = (None, false);
                self.go_to(Zone::Side, "overview")
            }
            PadButton::Lb | PadButton::Rb => {
                let by = if b == PadButton::Rb { 1 } else { -1 };
                if let (Some(p), None) = (self.page, self.dialog) {
                    self.turn_page(p, by);
                } else if land && editor {
                    self.widen(by);
                } else if land {
                    self.speed = (self.speed as i32 + by).clamp(0, 3) as usize;
                }
            }
            PadButton::Lt | PadButton::Rt if land => {
                self.pad.zoom = FIRST;
                self.pad_zoom();
            }
            PadButton::View if land && editor => self.act(Act::Pour),
            PadButton::View if land => {
                self.pad.snapped = true;
                self.act(Act::Views)
            }
            PadButton::Menu if self.on_land() && self.dialog.is_none() => self.act(Act::Dialog(Dialog::Pause)),
            PadButton::Menu if self.dialog == Some(Dialog::Pause) => self.act(Act::PlayOn),
            PadButton::L3 if land && !editor => self.order("pause"),
            PadButton::R3 if land && !editor => self.order("event"),
            PadButton::L4 | PadButton::R4 | PadButton::L5 | PadButton::R5 => {
                self.pad.back = true;
                match b {
                    _ if !land => {}
                    PadButton::L4 => self.order("same"),
                    PadButton::R4 if editor => self.turn(false),
                    PadButton::R4 => self.order("clear"),
                    PadButton::L5 if !editor => self.order("road"),
                    PadButton::R5 if !editor => self.order("house"),
                    _ => {}
                }
            }
            _ => {}
        }
    }
    fn pad_zoom(&mut self) {
        let by = self.pad.down.contains(&PadButton::Rt) as i32 - self.pad.down.contains(&PadButton::Lt) as i32;
        let at = if self.pad.snapped { self.middle() } else { self.mouse };
        self.zoom_at(by, at);
    }
    fn pad_back(&mut self) {
        if self.typing.is_some() {
            self.typing = None;
        } else if self.over_land() && (self.shelf.is_some() || self.views) {
            // The thing in hand stays there.
            (self.shelf, self.views) = (None, false);
        } else if self.over_land() && self.pad.zone != Zone::Land {
            self.go_to(Zone::Land, "");
        } else if self.over_land() && self.tool.is_none() && self.selected.is_none() && self.walker.is_none() {
            // Nothing to leave: the menu has a button of its own.
        } else {
            self.act(Act::Back);
        }
    }
    fn turn_page(&mut self, now: Page, by: i32) {
        let all = [
            Page::Overview,
            Page::Labour,
            Page::People,
            Page::Treasury,
            Page::Stores,
            Page::Trade,
            Page::Routes,
            Page::Gods,
            Page::Army,
            Page::Messages,
        ];
        let peace = self.world.as_ref().is_some_and(|w| w.fortunes.peace);
        let open: Vec<Page> = all.into_iter().filter(|p| *p != Page::Army || !peace).collect();
        let n = open.len() as i32;
        let i = open.iter().position(|p| *p == now).unwrap_or(0) as i32;
        self.page = Some(open[(i + by).rem_euclid(n) as usize]);
        self.pad.place = None;
        self.cues.push(Cue::Click);
    }

    pub(crate) fn stick(&mut self, s: Stick, x: f32, y: f32) {
        // A stick at rest never points quite to the middle.
        let v = if x.hypot(y) < 0.18 { (0.0, 0.0) } else { (x, y) };
        match s {
            Stick::Left => self.pad.left = v,
            Stick::Right => self.pad.right = v,
        }
        if v != (0.0, 0.0) {
            (self.pad.held, self.pad.last) = (true, self.time);
        }
    }
    /// Let go of everything, as when the window loses the controller.
    pub(crate) fn drop_pad(&mut self) {
        self.pad.down.clear();
        (self.pad.left, self.pad.right, self.pad.pending) = ((0.0, 0.0), (0.0, 0.0), None);
    }

    pub(crate) fn update_pad(&mut self, dt: f32) {
        let (left, right) = (self.pad.left, self.pad.right);
        let still = left == (0.0, 0.0) && right == (0.0, 0.0);
        if still && self.pad.down.is_empty() && self.pad.roll == 0.0 {
            return;
        }
        self.pad.last = self.time;
        let k = self.scale();
        self.pad.zoom -= dt;
        if self.over_land() && self.pad.zoom <= 0.0 {
            self.pad.zoom = FIRST;
            if self.pad.down.contains(&PadButton::Lt) || self.pad.down.contains(&PadButton::Rt) {
                self.pad_zoom();
            }
        }
        let land = self.part().is_none();
        let far = |v: f32| if v.abs() > 0.55 { v.signum() as i32 } else { 0 };
        let mut way = self.pad.down.iter().find_map(|b| b.way());
        if land {
            if left != (0.0, 0.0) {
                // With a mouse in the other hand the pointer stays where it is.
                if self.time - self.pad.moved > TOGETHER {
                    self.snap();
                }
                let (x, y) = curve(left);
                let v = dt as f64 * 1300.0 * k as f64;
                self.pan_by(x * v, y * v);
            }
            if right != (0.0, 0.0) {
                self.snap();
                let (x, y) = curve(right);
                let v = dt as f64 * 900.0 * k as f64;
                let f = self.field();
                let to = |a: i32, d: f64, lo: i32, n: i32| (a + (d * v).round() as i32).clamp(lo * k, (lo + n - 1) * k);
                let at = (to(self.mouse.0, x, f.x, f.w), to(self.mouse.1, y, f.y, f.h));
                self.mouse = at;
            }
        } else {
            if left != (0.0, 0.0) && way.is_none() {
                way = if left.0.abs() > left.1.abs() { Some((far(left.0), 0)) } else { Some((0, far(left.1))) };
                way = way.filter(|w| *w != (0, 0));
                if way.is_some() {
                    self.snap();
                }
            }
            self.pad.roll += right.1 * dt * 900.0;
            let by = self.pad.roll.trunc() as i32;
            self.pad.roll = self.pad.roll.fract();
            if by != 0 {
                // The part under the pointer, or the one that there is.
                let at = (self.mouse.0 / k, self.mouse.1 / k);
                let other = self.rolls.seen.last().map(|r| (r.r.x + 1, r.r.y + 1));
                if !self.rolls.wheel(at, by)
                    && let Some(p) = other
                {
                    self.rolls.wheel(p, by);
                }
            }
        }
        match way {
            None => (self.pad.step, self.pad.pushed) = (0.0, false),
            Some(w) => {
                self.pad.step -= dt;
                if self.pad.step <= 0.0 {
                    self.pad.step = if std::mem::replace(&mut self.pad.pushed, true) { NEXT } else { FIRST };
                    self.next_step(w);
                }
            }
        }
    }

    /// A screen as low as that of a Steam Deck, where every line counts.
    pub(crate) fn low(&self) -> bool {
        self.units().1 <= 800
    }
    /// Room at the foot of the screen for the names of the buttons.
    pub(crate) fn skirt(&self) -> i32 {
        if self.pad.held && !self.bare { 30 } else { 0 }
    }
    fn hints(&self) -> Vec<(PadButton, &'static str)> {
        use PadButton::*;
        let mut v = vec![];
        let scrolls = !self.rolls.seen.is_empty();
        match self.part() {
            Some(place) => {
                v.extend([(A, "Choose"), (B, if place == "side" || place == "info" { "To the map" } else { "Back" })]);
                if place == "page" {
                    v.extend([(Lb, ""), (Rb, "Other pages")]);
                }
                if scrolls && place != "side" {
                    v.push((R3, "Scroll"));
                }
            }
            None if self.screen == Screen::Atelier => v.extend([
                (A, "Paint"),
                (X, "Brushes"),
                (Y, "Undo"),
                (Lb, ""),
                (Rb, "Brush size"),
                (Lt, ""),
                (Rt, "Zoom"),
                (View, "Fill"),
                (Menu, "Menu"),
                (L4, "The same"),
                (R4, "Redo"),
            ]),
            None if self.tool.is_some() => v.extend([
                (A, "Build"),
                (B, "Put away"),
                (X, "Tools"),
                (Y, "Undo"),
                (Lt, ""),
                (Rt, "Zoom"),
                (Menu, "Menu"),
                (L4, "The same"),
                (R4, "Clear"),
                (L5, "Road"),
                (R5, "House"),
            ]),
            None => {
                let open = self.selected.is_some() || self.walker.is_some();
                v.push((A, "Look"));
                v.extend(open.then_some((B, "Close")));
                v.extend([
                    (X, if open { "Orders" } else { "Tools" }),
                    (Y, "Advisors"),
                    (Lb, ""),
                    (Rb, "Speed"),
                    (Lt, ""),
                    (Rt, "Zoom"),
                    (View, "Views"),
                    (Menu, "Menu"),
                    (L3, if self.speed == 0 { "Go on" } else { "Stop" }),
                    (R3, "News"),
                    (L4, "The same"),
                    (R4, "Clear"),
                    (L5, "Road"),
                    (R5, "House"),
                ]);
            }
        }
        // Not every controller has them, so they wait until one is pressed.
        v.retain(|(b, _)| self.pad.back || ![L4, R4, L5, R5].contains(b));
        v
    }
    /// The ring round the chosen control, and what the buttons do now.
    pub(crate) fn draw_pad(&self, pen: &mut Pen) {
        if self.pad.snapped {
            let hit = self.pad.focus.as_ref().and_then(|f| pen.hits.iter().rev().find(|h| h.key == *f));
            if let Some(r) = hit.map(|h| h.r).filter(|r| r.w > 0) {
                for (d, c) in [(2, [70, 34, 10, 255]), (1, [255, 222, 120, 255]), (0, [255, 222, 120, 255])] {
                    pen.p.outline(rect(r.x - d, r.y - d, r.w + 2 * d, r.h + 2 * d), c);
                }
            } else if self.part().is_none() {
                let (x, y) = pen.mouse;
                for (dx, dy) in [(-11, 0), (11, 0), (0, -9), (0, 9)] {
                    pen.p.image("ornament/dot", x + dx - 2, y + dy - 2, [255, 226, 130, 255]);
                }
            }
        }
        if self.skirt() == 0 {
            return;
        }
        let (w, h) = self.units();
        let w = if self.on_land() && self.dialog.is_none() { w - SIDE } else { w };
        let r = rect(0, h - 30, w, 30);
        pen.p.fill(r, [22, 12, 6, 215]);
        pen.block(r);
        let mut x = 14;
        for (b, text) in self.hints() {
            // The first ones matter most.
            if x + 44 + pen.p.width(Style::Body, text) > w - 6 {
                break;
            }
            x += cap(pen, x, r.y + 4, b, self.deck) + if text.is_empty() { 3 } else { 6 };
            if !text.is_empty() {
                pen.p.text(Style::Body, x, r.y + 5, CREAM, text);
                x += pen.p.width(Style::Body, text) + 18;
            }
        }
    }
}

/// A button as it looks on the controller, 22 high. Gives its width.
fn cap(pen: &mut Pen, x: i32, y: i32, b: PadButton, deck: bool) -> i32 {
    let dark: Rgba = [58, 52, 50, 255];
    let face = |pen: &mut Pen, c: Rgba| {
        for (r, c) in [(11, [12, 8, 6, 255]), (10, c)] {
            for dy in -r..=r {
                let half = (((r * r - dy * dy) as f32 + r as f32).sqrt()) as i32;
                pen.p.fill(rect(x + 11 - half, y + 11 + dy, 2 * half + 1, 1), c);
            }
        }
    };
    let text = b.cap(deck);
    match b {
        PadButton::A | PadButton::B | PadButton::X | PadButton::Y => {
            let c = match b {
                _ if deck => dark,
                PadButton::A => [70, 128, 50, 255],
                PadButton::B => [168, 48, 34, 255],
                PadButton::X => [44, 92, 156, 255],
                _ => [178, 128, 24, 255],
            };
            face(pen, c);
            pen.p.text_mid(Style::Bold, x + 11, y + 1, CREAM, text);
            23
        }
        PadButton::L3 | PadButton::R3 => {
            face(pen, dark);
            pen.p.text_mid(Style::Bold, x + 11, y + 1, CREAM, &text[..1]);
            23
        }
        PadButton::View | PadButton::Menu => {
            face(pen, dark);
            if b == PadButton::Menu {
                (0..3).for_each(|i| pen.p.fill(rect(x + 6, y + 6 + i * 4, 11, 2), CREAM));
            } else {
                pen.p.outline(rect(x + 5, y + 6, 8, 7), CREAM);
                pen.p.fill(rect(x + 9, y + 9, 8, 7), dark);
                pen.p.outline(rect(x + 9, y + 9, 8, 7), CREAM);
            }
            23
        }
        _ => {
            let w = pen.p.width(Style::Bold, text) + 12;
            pen.p.fill(rect(x, y + 1, w, 20), [12, 8, 6, 255]);
            pen.p.fill(rect(x + 1, y + 2, w - 2, 18), dark);
            pen.p.text(Style::Bold, x + 6, y + 1, CREAM, text);
            w
        }
    }
}
