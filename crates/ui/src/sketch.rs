//! Where a finger wants to build. A finger hides what lies under it and is wider
//! than a tile, so a tap only shows the thing on the land. Then it can be moved,
//! from wherever the finger is, and a large button builds it.
use crate::*;
use scene::{Style, rect};
use sim::*;

/// The size of the two buttons. A fingertip on a Steam Deck covers as much.
const KEY: (i32, i32) = (76, 60);

#[derive(Clone, Debug)]
pub(crate) struct Sketch {
    pub at: Pos,
    /// What was in hand. With another tool it means nothing.
    tool: Tool,
    /// Where it stood when a finger began to move it.
    from: Pos,
}

impl Game {
    /// What a finger has put on the land and not built yet.
    pub(crate) fn sketch(&self) -> Option<&Sketch> {
        let here = self.fingers() && self.screen == Screen::City && self.dialog.is_none() && self.page.is_none();
        self.sketch.as_ref().filter(|s| here && self.tool.as_ref() == Some(&s.tool))
    }
    /// Whether fingers show first and build then. In war a company is sent at once.
    pub(crate) fn sketches(&self) -> bool {
        self.screen == Screen::City && self.tool.as_ref().is_some_and(|t| !matches!(t, Tool::Muster(_)))
    }
    /// Whether the thing in hand is laid out by dragging.
    fn in_rows(&self) -> bool {
        let origin = pos(0, 0);
        !matches!(self.intent(origin, origin), Some(Command::Build { .. } | Command::Gatepost { .. }))
    }
    /// The ground that it would take.
    fn plot(&self, s: &Sketch) -> (Pos, i16) {
        match (&s.tool, self.intent(s.at, s.at)) {
            (Tool::Build(k), Some(Command::Build { at, .. })) => {
                (at, self.defs.find(k).map_or(1, |i| self.defs.buildings[i].size))
            }
            _ => (s.at, 1),
        }
    }

    /// A tap with something in hand: show it there, or build it if it is there already.
    pub(crate) fn sketch_tap(&mut self) {
        let Some(at) = self.tile() else { return };
        if let Some(s) = self.sketch() {
            let (p, n) = self.plot(s);
            if footprint(p, n).any(|q| q == at) {
                return self.settle_sketch(true);
            }
        }
        self.sketch = self.tool.clone().map(|tool| Sketch { at, tool, from: at });
        self.cues.push(Cue::Click);
    }
    /// A finger moves with something in hand. True if it moves what is shown, and
    /// false if it lays a row from where it came down.
    pub(crate) fn sketch_grab(&mut self, from: (i32, i32)) -> bool {
        let rows = self.in_rows();
        if let Some(s) = self.sketch() {
            let (p, n) = self.plot(s);
            let half = n as f32 / 2.0;
            let mid = self.cam.project(self.size, p.x as f32 + half, p.y as f32 + half);
            let far = (mid.0 - from.0).abs().max((mid.1 - from.1).abs());
            if rows && far > 90 * self.scale() {
                self.sketch = None;
                return false;
            }
        } else {
            if rows {
                return false;
            }
            self.ptr.at = from;
            let Some(at) = self.tile() else { return false };
            self.sketch = self.tool.clone().map(|tool| Sketch { at, tool, from: at });
        }
        if let Some(s) = &mut self.sketch {
            s.from = s.at;
        }
        true
    }
    /// It goes as far as the finger has gone.
    pub(crate) fn sketch_shift(&mut self, by: (i32, i32)) {
        let Some(s) = &self.sketch else { return };
        let was = self.cam.project(self.size, s.from.x as f32 + 0.5, s.from.y as f32 + 0.5);
        let to = self.cam.pick(self.size, was.0 + by.0, was.1 + by.1);
        if self.land().is_some_and(|m| m.inside(to)) {
            self.sketch.as_mut().unwrap().at = to;
        }
    }
    /// Build it, or put the thing away.
    pub(crate) fn settle_sketch(&mut self, build: bool) {
        let Some(at) = self.sketch().map(|s| s.at) else { return };
        if !build {
            (self.sketch, self.tool) = (None, None);
        } else if let Some(c) = self.intent(at, at)
            && self.command(c)
        {
            self.sketch = None;
        }
    }

    /// The price between two large buttons, just below the thing.
    pub(crate) fn draw_sketch(&self, pen: &mut Pen, price: &Option<(i32, Option<Rejected>)>) {
        let (Some(s), false) = (self.sketch(), self.ptr.drag.is_some()) else { return };
        let k = self.scale();
        let (p, n) = self.plot(s);
        let foot = self.cam.project(self.size, (p.x + n) as f32, (p.y + n) as f32);
        let head = self.cam.project(self.size, p.x as f32, p.y as f32);
        let (text, ink) = match price {
            Some((_, Some(why))) => (words::tr(why.label()).into_owned(), RED),
            Some((cost, None)) => (words::t!("{n} {n|shekel|shekels}", n = *cost), INK),
            None => (String::new(), INK),
        };
        let able = matches!(price, Some((_, None)));
        let key = |icon: &str, act, key: &str, tip: &str, able: bool| {
            let sign = picture(icon.to_string(), 22, 22).tint([255, 255, 255, if able { 255 } else { 70 }]);
            let face = row(vec![sign]).pad((KEY.0 - 22) / 2, (KEY.1 - 22) / 2).face("slot").press(act, key, tip);
            if able { face } else { face.still() }
        };
        let body = row(vec![
            key("sign/close", Act::Place(false), "sketch:no", "Put it away", true),
            line(Style::Bold, ink, text).mid(),
            key("sign/check", if able { Act::Place(true) } else { Act::Nothing }, "sketch:yes", "Build it here", able),
        ])
        .gap(10);
        let (sw, sh) = self.units();
        let (w, h) = (body.wish(&pen.p) + 16, KEY.1 + 16);
        let x = (foot.0 / k - w / 2).clamp(4, (sw - SIDE - w - 4).max(4));
        let below = foot.1 / k + 14;
        let floor = sh - self.skirt() - 6;
        let y = if below + h > floor { (head.1 / k - h - 60).min(floor - h) } else { below }.max(TOP + 4);
        let r = rect(x, y, w, h);
        pen.p.fill(rect(r.x + 3, r.y + 4, r.w, r.h), [0, 0, 0, 80]);
        pen.p.frame("tip", r);
        pen.block(r);
        body.put(pen, r.inset(8));
    }
}
