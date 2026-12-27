//! What the mouse and the keyboard do.
use crate::*;
use scene::*;
use sim::*;
use std::collections::BTreeSet;

/// Seconds in which a second press counts as part of a double click.
const DOUBLE: f32 = 0.4;

/// The pointer, whoever moves it, and the keys that are down.
#[derive(Default)]
pub struct Pointer {
    /// Real pixels.
    pub(crate) at: (i32, i32),
    /// The left button is down.
    pub(crate) down: bool,
    /// The tile where a drag over the land began.
    pub(crate) drag: Option<Pos>,
    /// The view is being pulled: from where, and whether it has moved yet.
    pub(crate) pan: Option<(i32, i32, bool)>,
    /// The control being pressed, and where: its key and what it does.
    pub pressed: Option<(String, Act, (i32, i32))>,
    /// The control pressed last, where and when.
    pub(crate) last: Option<(String, (i32, i32), f32)>,
    pub(crate) on_minimap: bool,
    pub(crate) keys: BTreeSet<String>,
}

impl Game {
    /// A map fills the screen: a city, or the land in the editor.
    pub(crate) fn on_land(&self) -> bool {
        matches!(self.screen, Screen::City | Screen::Atelier)
    }
    /// That map.
    pub(crate) fn land(&self) -> Option<&TileMap> {
        match self.screen {
            Screen::Atelier => self.bench.as_ref().map(|b| &b.land.world.map),
            _ => self.world.as_ref().map(|w| &w.map),
        }
    }
    /// Move the view by real pixels.
    pub(crate) fn pan_by(&mut self, dx: f64, dy: f64) {
        let mut cam = self.cam;
        if let Some(m) = self.land() {
            cam.pan(m, dx, dy);
        }
        self.cam = cam;
    }

    /// The tile under the pointer, unless a control is in the way.
    pub(crate) fn tile(&self) -> Option<Pos> {
        let k = self.scale();
        let (x, y) = (self.ptr.at.0 / k, self.ptr.at.1 / k);
        if !self.on_land() || self.untouched() || self.hits.iter().any(|h| h.r.has(x, y)) {
            return None;
        }
        Some(self.cam.pick(self.size, self.ptr.at.0, self.ptr.at.1))
    }

    pub(crate) fn jump(&mut self) {
        let Some(m) = self.land() else { return };
        let n = m.w as f32;
        let r = self.minimap_rect();
        let k = self.scale();
        let (mx, my) = (self.ptr.at.0 as f32 / k as f32 - r.x as f32, self.ptr.at.1 as f32 / k as f32 - r.y as f32);
        let (a, b) = ((mx / r.w as f32 - 0.5) * 2.0 * n, my / r.h as f32 * 2.0 * n);
        let p = pos(((a + b) / 2.0).clamp(0.0, n - 1.0) as i16, ((b - a) / 2.0).clamp(0.0, n - 1.0) as i16);
        self.cam = Camera::at(p, self.cam.zoom);
    }

    /// The middle of the city on screen, left of the sidebar.
    pub(crate) fn middle(&self) -> (i32, i32) {
        ((self.size.0 - SIDE * self.scale()) / 2, self.size.1 / 2)
    }
    pub(crate) fn zoom(&mut self, by: i32) {
        self.zoom_at(by, self.ptr.at);
    }
    pub(crate) fn zoom_at(&mut self, by: i32, at: (i32, i32)) {
        let z = (self.cam.zoom as i32 + by).clamp(0, 2) as usize;
        if z == self.cam.zoom {
            return;
        }
        // Keep the ground at this point still.
        let (dx, dy) = ((at.0 - self.size.0 / 2) as f64, (at.1 - self.size.1 / 2) as f64);
        self.pan_by(dx, dy);
        self.cam.zoom = z;
        self.pan_by(-dx, -dy);
    }

    fn still(&self, at: (i32, i32)) -> bool {
        let far = 6 * self.scale();
        (self.ptr.at.0 - at.0).abs() <= far && (self.ptr.at.1 - at.1).abs() <= far
    }
    /// The second press of a double click, where the first has changed what lies
    /// under the pointer or would now be undone. It means nothing new.
    fn again(&self, hit: Option<(&str, &Act)>) -> bool {
        let Some((key, at, when)) = &self.ptr.last else { return false };
        let quick = self.time - when < DOUBLE && self.still(*at);
        quick && !hit.is_some_and(|(k, a)| k == key && !matches!(a, Act::Open(_) | Act::Shelf(_) | Act::Views))
    }

    pub fn input(&mut self, i: Input) {
        // A stick trembles at rest; one that is pushed counts in `update_pad`.
        if !matches!(i, Input::Stick(..)) {
            self.stirred = self.time;
        }
        if self.thumb_made(&i) {
            return;
        }
        match i {
            Input::Thumb(h, at) => self.thumb(h, at),
            Input::Squeeze(h, down) => self.squeeze(h, down),
            Input::Pad(b, down) => self.pad_button(b, down),
            Input::Stick(s, x, y) => self.stick(s, x, y),
            Input::Touch(id, x, y, what) => self.touched(id, x, y, what),
            i if self.other_hand(&i) => {}
            i => self.take_input(i),
        }
    }
    /// The same, whoever moves the pointer.
    pub(crate) fn take_input(&mut self, i: Input) {
        match i {
            Input::Pad(..) | Input::Stick(..) | Input::Thumb(..) | Input::Squeeze(..) | Input::Touch(..) => {}
            Input::Text(s) => self.typed(&s),
            Input::Resize(w, h) => self.size = (w.max(320), h.max(240)),
            Input::Move(x, y) => {
                self.ptr.at = (x, y);
                self.feel_pointer();
                let k = self.scale();
                if self.rolls.drag((x / k, y / k)) {
                } else if let Some((px, py, _)) = self.ptr.pan {
                    if (x - px).abs() + (y - py).abs() > 0 {
                        self.pan_by((px - x) as f64, (py - y) as f64);
                        self.ptr.pan = Some((x, y, true));
                    }
                } else if self.ptr.on_minimap {
                    self.jump();
                } else if self.bench.as_ref().is_some_and(|b| b.drawing) {
                    self.paint();
                }
            }
            Input::Down(_) if self.asking.is_some() && self.dialog != Some(Dialog::Keys) => self.asking = None,
            Input::Down(Button::Left) => {
                self.ptr.down = true;
                let k = self.scale();
                let (x, y) = (self.ptr.at.0 / k, self.ptr.at.1 / k);
                (self.ptr.drag, self.ptr.pressed) = (None, None);
                let hit = self.hits.iter().rev().find(|h| h.r.has(x, y));
                if self.rolls.grab((x, y)) || self.again(hit.map(|h| (h.key.as_str(), &h.act))) {
                } else if let Some(h) = hit {
                    self.ptr.pressed = Some((h.key.clone(), h.act.clone(), self.ptr.at));
                    if matches!(h.act, Act::Minimap) {
                        self.ptr.on_minimap = true;
                        self.jump();
                    }
                } else if self.dialog.is_none() && self.screen == Screen::Atelier {
                    self.paint();
                } else if self.dialog.is_none() {
                    self.ptr.drag = self.tile();
                }
            }
            Input::Up(Button::Left) => {
                self.ptr.down = false;
                self.lift();
                if self.rolls.drop() || std::mem::take(&mut self.ptr.on_minimap) {
                    return;
                }
                let k = self.scale();
                let (x, y) = (self.ptr.at.0 / k, self.ptr.at.1 / k);
                let drag = self.ptr.drag.take();
                let hit = self.hits.iter().rev().find(|h| h.r.has(x, y));
                // A press belongs to the button it began on, even if that has moved
                // from under a pointer that kept still. A drag that began on the map
                // presses nothing.
                if let Some((key, act, at)) = self.ptr.pressed.take() {
                    if hit.is_some_and(|h| h.key == key) || self.still(at) {
                        self.ptr.last = Some((key, self.ptr.at, self.time));
                        self.act(act);
                    }
                } else if hit.is_some() {
                } else if let (Some(from), Some(to)) = (drag, self.tile()) {
                    if let Some(c) = self.intent(from, to) {
                        self.command(c);
                    } else {
                        self.pick(to);
                    }
                }
            }
            Input::Down(_) if self.on_land() && self.dialog.is_none() => {
                self.ptr.pan = Some((self.ptr.at.0, self.ptr.at.1, false))
            }
            Input::Up(b) => {
                // A right click that did not pan means "enough of this".
                if let Some((_, _, false)) = self.ptr.pan.take()
                    && b == Button::Right
                {
                    self.enough();
                }
            }
            Input::Down(_) => {}
            Input::Scroll { x, y, exact } => self.scrolled(x, y, exact),
            Input::Pinch(by) => self.pinched(by),
            Input::Key(k, false) => {
                self.ptr.keys.remove(&k);
            }
            Input::Key(k, true) if self.typing.is_some() => self.typing_key(&k),
            Input::Key(k, true) => {
                if self.ptr.keys.insert(k.clone()) {
                    self.key(&k);
                }
            }
        }
    }

    /// Put down the tool or close what is open. With nothing to leave it does nothing.
    pub(crate) fn enough(&mut self) {
        let held = self.tool.is_some() || self.shelf.is_some() || self.selected.is_some() || self.walker.is_some();
        if held || self.page.is_some() || self.views && self.fingers() || self.dialog.is_some() && self.fingers() {
            self.back();
        }
    }

    /// The window lost the keyboard: let go of everything.
    pub fn release(&mut self) {
        self.ptr.keys.clear();
        self.rolls.drop();
        (self.ptr.pan, self.ptr.drag, self.ptr.down, self.ptr.on_minimap) = (None, None, false, false);
        self.ptr.pressed = None;
        self.lift();
        self.drop_pad();
        self.drop_touch();
    }

    /// Look at what stands under the pointer.
    fn pick(&mut self, p: Pos) {
        let Some(w) = &self.world else { return };
        let marks = Marks::default();
        let hit = self.view(w, &marks).walker_at(self.size, self.ptr.at.0, self.ptr.at.1);
        self.walker = hit;
        self.selected = if hit.is_some() { None } else { w.map.building_at(p) };
        if self.walker.is_some() || self.selected.is_some() {
            // It answers for itself, if it has a sound.
            let own = self.walker.and_then(|id| self.noise_from(id));
            match own.or_else(|| self.selected.and_then(|id| self.noise_of(id))) {
                Some(n) => self.utter(n, 1.0, 0.0),
                None => self.cues.push(Cue::Click),
            }
            (self.page, self.shelf, self.views) = (None, None, false);
            self.pad_reads();
        }
    }
}
