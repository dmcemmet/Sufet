//! What the mouse and the keyboard do.
use crate::*;
use scene::*;
use sim::*;

/// Seconds in which a second press counts as part of a double click.
const DOUBLE: f32 = 0.4;

impl Game {
    /// The tile under the pointer, unless a control is in the way.
    pub(crate) fn tile(&self) -> Option<Pos> {
        let k = self.scale();
        let (x, y) = (self.mouse.0 / k, self.mouse.1 / k);
        if self.screen != Screen::City || self.hits.iter().any(|h| h.r.has(x, y)) {
            return None;
        }
        Some(self.cam.pick(self.size, self.mouse.0, self.mouse.1))
    }

    pub(crate) fn jump(&mut self) {
        let Some(w) = &self.world else { return };
        let r = self.minimap_rect();
        let k = self.scale();
        let (mx, my) = (self.mouse.0 as f32 / k as f32 - r.x as f32, self.mouse.1 as f32 / k as f32 - r.y as f32);
        let n = w.map.w as f32;
        let (a, b) = ((mx / r.w as f32 - 0.5) * 2.0 * n, my / r.h as f32 * 2.0 * n);
        let p = pos(((a + b) / 2.0).clamp(0.0, n - 1.0) as i16, ((b - a) / 2.0).clamp(0.0, n - 1.0) as i16);
        self.cam = Camera::at(p, self.cam.zoom);
    }

    /// The middle of the city on screen, left of the sidebar.
    pub(crate) fn middle(&self) -> (i32, i32) {
        ((self.size.0 - SIDE * self.scale()) / 2, self.size.1 / 2)
    }
    pub(crate) fn zoom(&mut self, by: i32) {
        self.zoom_at(by, self.mouse);
    }
    pub(crate) fn zoom_at(&mut self, by: i32, at: (i32, i32)) {
        let Some(w) = &self.world else { return };
        let z = (self.cam.zoom as i32 + by).clamp(0, 2) as usize;
        if z == self.cam.zoom {
            return;
        }
        // Keep the ground at this point still.
        let (dx, dy) = ((at.0 - self.size.0 / 2) as f64, (at.1 - self.size.1 / 2) as f64);
        self.cam.pan(&w.map, dx, dy);
        self.cam.zoom = z;
        self.cam.pan(&w.map, -dx, -dy);
    }

    fn still(&self, at: (i32, i32)) -> bool {
        let far = 6 * self.scale();
        (self.mouse.0 - at.0).abs() <= far && (self.mouse.1 - at.1).abs() <= far
    }
    /// The second press of a double click, where the first has changed what lies
    /// under the pointer or would now be undone. It means nothing new.
    fn again(&self, hit: Option<(&str, &Act)>) -> bool {
        let Some((key, at, when)) = &self.last else { return false };
        let quick = self.time - when < DOUBLE && self.still(*at);
        quick && !hit.is_some_and(|(k, a)| k == key && !matches!(a, Act::Open(_) | Act::Shelf(_) | Act::Views))
    }

    pub fn input(&mut self, i: Input) {
        match i {
            Input::Resize(w, h) => self.size = (w.max(320), h.max(240)),
            Input::Move(x, y) => {
                self.mouse = (x, y);
                let k = self.scale();
                if self.rolls.drag((x / k, y / k)) {
                } else if let Some((px, py, _)) = self.pan
                    && let Some(w) = &self.world
                {
                    if (x - px).abs() + (y - py).abs() > 0 {
                        self.cam.pan(&w.map, (px - x) as f64, (py - y) as f64);
                        self.pan = Some((x, y, true));
                    }
                } else if self.on_minimap {
                    self.jump();
                }
            }
            Input::Down(Button::Left) => {
                self.left_down = true;
                let k = self.scale();
                let (x, y) = (self.mouse.0 / k, self.mouse.1 / k);
                (self.drag, self.pressed) = (None, None);
                let hit = self.hits.iter().rev().find(|h| h.r.has(x, y));
                if self.rolls.grab((x, y)) || self.again(hit.map(|h| (h.key.as_str(), &h.act))) {
                } else if let Some(h) = hit {
                    self.pressed = Some((h.key.clone(), h.act.clone(), self.mouse));
                    if matches!(h.act, Act::Minimap) {
                        self.on_minimap = true;
                        self.jump();
                    }
                } else if self.dialog.is_none() {
                    self.drag = self.tile();
                }
            }
            Input::Up(Button::Left) => {
                self.left_down = false;
                if self.rolls.drop() || std::mem::take(&mut self.on_minimap) {
                    return;
                }
                let k = self.scale();
                let (x, y) = (self.mouse.0 / k, self.mouse.1 / k);
                let drag = self.drag.take();
                let hit = self.hits.iter().rev().find(|h| h.r.has(x, y));
                // A press belongs to the button it began on, even if that has moved
                // from under a pointer that kept still. A drag that began on the map
                // presses nothing.
                if let Some((key, act, at)) = self.pressed.take() {
                    if hit.is_some_and(|h| h.key == key) || self.still(at) {
                        self.last = Some((key, self.mouse, self.time));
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
            Input::Down(_) if self.screen == Screen::City && self.dialog.is_none() => {
                self.pan = Some((self.mouse.0, self.mouse.1, false))
            }
            Input::Up(b) => {
                // A right click that did not pan means "enough of this".
                if let Some((_, _, false)) = self.pan.take()
                    && b == Button::Right
                    && (self.tool.is_some()
                        || self.page.is_some()
                        || self.shelf.is_some()
                        || self.selected.is_some()
                        || self.walker.is_some())
                {
                    self.back();
                }
            }
            Input::Down(_) => {}
            Input::Scroll { x, y, exact } => self.scrolled(x, y, exact),
            Input::Pinch(by) => self.pinched(by),
            Input::Key(k, false) => {
                self.held.remove(&k);
            }
            Input::Key(k, true) => {
                if self.held.insert(k.clone()) {
                    self.key(&k);
                }
            }
        }
    }

    /// The window lost the keyboard: let go of everything.
    pub fn release(&mut self) {
        self.held.clear();
        self.rolls.drop();
        (self.pan, self.drag, self.left_down, self.on_minimap) = (None, None, false, false);
        self.pressed = None;
    }

    fn key(&mut self, k: &str) {
        if k == "escape" {
            return self.act(Act::Back);
        }
        if self.screen != Screen::City || self.dialog.is_some() {
            if k == "enter" && self.screen == Screen::Briefing && self.dialog.is_none() {
                self.act(Act::Start);
            }
            return;
        }
        match k {
            "space" | "p" => self.speed = if self.speed == 0 { 1 } else { 0 },
            "1" | "2" | "3" => self.speed = k.parse().unwrap(),
            "+" | "=" => self.zoom(1),
            "-" => self.zoom(-1),
            "r" => self.act(Act::Tool(Tool::Road)),
            "h" => self.act(Act::Tool(Tool::Build("house".into()))),
            "v" => self.act(Act::Tool(Tool::Avenue)),
            "x" => self.act(Act::Tool(Tool::Clear)),
            "u" | "z" => self.act(Act::Do(Command::Undo)),
            "tab" => self.act(Act::Views),
            "f2" => self.place(0, self.held.contains("shift")),
            "f3" => self.place(1, self.held.contains("shift")),
            "f4" => self.place(2, self.held.contains("shift")),
            "f1" => self.act(Act::Open(Page::Help)),
            "f5" => self.save("Quick save"),
            "f9" => self.load("Quick save.sufet"),
            _ => {}
        }
    }

    fn pick(&mut self, p: Pos) {
        let Some(w) = &self.world else { return };
        let marks = Marks::default();
        let hit = self.view(w, &marks).walker_at(self.size, self.mouse.0, self.mouse.1);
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
        }
    }
}
