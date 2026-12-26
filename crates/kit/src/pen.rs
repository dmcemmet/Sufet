//! Widgets. Each frame draws every control and records where it is and what it
//! does; a click then looks up the last frame. A control's `key` lets scripts
//! press it by name.
use crate::*;

pub const INK: Rgba = [58, 34, 20, 255];
pub const FADED: Rgba = [112, 84, 56, 255];
pub const CREAM: Rgba = [246, 233, 203, 255];
pub const GOLD: Rgba = [240, 196, 96, 255];
pub const RED: Rgba = [168, 40, 24, 255];
pub const GREEN: Rgba = [52, 108, 40, 255];
pub const BLUE: Rgba = [36, 88, 134, 255];
/// The tint of a picture on a control that does nothing now.
const SHADOW: Rgba = [120, 110, 100, 110];

#[derive(Clone, Debug)]
pub struct Hit<A> {
    pub r: Rect,
    pub act: A,
    pub key: String,
    pub tip: String,
}

pub struct Pen<'a, A> {
    pub p: Painter<'a>,
    pub hits: Vec<Hit<A>>,
    /// The parts that scroll, and how far they are.
    pub rolls: Rolls,
    /// The pointer in interface units.
    pub mouse: (i32, i32),
    pub down: bool,
    /// The screen is low: papers grow wider before they scroll.
    pub low: bool,
    /// The parts of the frame by name, and the number of the first control of each.
    pub layers: Vec<(&'static str, usize)>,
}

impl<'a, A: Clone + Default + PartialEq> Pen<'a, A> {
    /// For a new frame. `rolls` are those of the last one, made `fresh`.
    pub fn new(p: Painter<'a>, rolls: Rolls, mouse: (i32, i32)) -> Self {
        Pen { p, hits: vec![], rolls, mouse, down: false, low: false, layers: vec![] }
    }
    /// What is drawn from here on belongs to this part.
    pub fn layer(&mut self, name: &'static str) {
        self.layers.push((name, self.hits.len()));
    }
    pub fn over(&self, r: Rect) -> bool {
        r.has(self.mouse.0, self.mouse.1)
    }
    /// An area that swallows clicks, so they do not reach the city.
    pub fn block(&mut self, r: Rect) {
        self.hit(r, A::default(), "", "");
    }
    pub fn hit(&mut self, r: Rect, act: A, key: &str, tip: &str) {
        self.hits.push(Hit { r, act, key: key.into(), tip: tip.into() });
    }
    /// Words that appear when the pointer rests here.
    pub fn tip(&mut self, r: Rect, tip: &str) {
        self.hit(r, A::default(), "", tip);
    }
    /// Draw something of which only the part inside `r` may be seen or pressed.
    pub fn within(&mut self, r: Rect, draw: impl FnOnce(&mut Self)) {
        let (hits, texts, faces) =
            (self.hits.len(), self.p.audit().map_or(0, |a| a.texts.len()), self.p.audit().map_or(0, |a| a.faces.len()));
        self.p.clip(Some(r));
        draw(self);
        self.p.clip(None);
        for h in &mut self.hits[hits..] {
            let (x, y) = (h.r.x.max(r.x), h.r.y.max(r.y));
            let (w, high) = ((h.r.x + h.r.w).min(r.x + r.w) - x, (h.r.y + h.r.h).min(r.y + r.h) - y);
            // What is out of sight can still be called by its key.
            h.r = if w > 0 && high > 0 { rect(x, y, w, high) } else { rect(r.x, r.y, 0, 0) };
        }
        if let Some(a) = self.p.audit() {
            let seen = |t: &Rect| t.y >= r.y && t.y + t.h <= r.y + r.h;
            let mut n = 0;
            a.texts.retain(|(t, _)| {
                n += 1;
                n <= texts || seen(t)
            });
            n = 0;
            a.faces.retain(|t| {
                n += 1;
                n <= faces || seen(t)
            });
        }
    }
    pub fn panel(&mut self, r: Rect, title: &str) {
        self.p.fill(rect(r.x + 5, r.y + 5, r.w, r.h), [0, 0, 0, 70]);
        self.p.audit().into_iter().for_each(|a| a.paper(r));
        self.p.frame("panel", r);
        self.block(r);
        if !title.is_empty() {
            let mid = r.x + r.w / 2;
            let half = self.p.width(Style::Title, title) / 2;
            self.p.text_mid(Style::Title, mid, r.y + 14, INK, title);
            // The small ones carry two signs in the corner.
            let signs = if r.w < 500 { 120 } else { 76 };
            if half + signs < r.w / 2 {
                self.p.image("ornament/palmette_l", mid - half - 32, r.y + 19, WHITE);
                self.p.image("ornament/palmette_r", mid + half + 10, r.y + 19, WHITE);
            }
            self.p.repeat("ornament/frieze", r.x + 24, r.y + 46, r.w - 48, false);
            // The larger papers carry the winged sun, as doorways did.
            if r.w >= 500 {
                self.p.image("ornament/sun", mid - 75, r.y - 17, WHITE);
            }
        }
    }
    /// A column with a volute capital: 44 wide and this high.
    pub fn column(&mut self, x: i32, y: i32, h: i32) {
        self.p.repeat("ornament/shaft", x, y + 41, h - 57, true);
        self.p.image("ornament/capital", x, y, WHITE);
        self.p.image("ornament/base", x, y + h - 16, WHITE);
    }
    /// A route over a map, in dabs of paint. Long ones bend to the south.
    pub fn route(&mut self, a: (i32, i32), b: (i32, i32), bend: f32, c: Rgba) {
        let (dx, dy) = ((b.0 - a.0) as f32, (b.1 - a.1) as f32);
        let n = (dx.hypot(dy) / 8.0) as i32;
        for i in 1..n {
            let t = i as f32 / n as f32;
            let sag = (t * std::f32::consts::PI).sin() * bend;
            self.p.image("ornament/dot", a.0 + (dx * t) as i32 - 2, a.1 + (dy * t + sag) as i32 - 2, c);
        }
    }
    /// The little walled city that marks a place on a map.
    pub fn city(&mut self, x: i32, y: i32, kind: &str) {
        self.p.image(&format!("ornament/city_{kind}"), x - 12, y - 14, WHITE);
    }
    fn rimmed(&mut self, name: &str, r: Rect) {
        self.p.audit().into_iter().for_each(|a| a.faces.push(r));
        self.p.frame(name, r);
    }
    pub(crate) fn face(&mut self, r: Rect, on: bool, enabled: bool) -> i32 {
        let over = enabled && self.over(r);
        let name = if !enabled {
            "button_off"
        } else if over && self.down {
            "button_down"
        } else if on {
            "button_on"
        } else if over {
            "button_hover"
        } else {
            "button"
        };
        self.rimmed(name, r);
        (over && self.down) as i32
    }
    pub fn button(&mut self, r: Rect, label: &str, act: A, key: &str, tip: &str, on: bool, enabled: bool) {
        let d = self.face(r, on, enabled);
        let style = if self.p.width(Style::Bold, label) > r.w - 14 { Style::Small } else { Style::Bold };
        let c = if enabled { INK } else { [90, 78, 64, 255] };
        let (mid, wide) = (r.x + r.w / 2, self.p.width(style, label));
        self.p.text_mid(style, mid, r.y + (r.h - style.line()) / 2 + d, c, label);
        if enabled && r.w >= 150 && wide + 64 < r.w {
            self.buds(r, d);
        }
        self.hit(r, if enabled { act } else { A::default() }, key, tip);
    }
    /// A name on a map: a slip of papyrus that can be clicked.
    pub fn plate(&mut self, r: Rect, name: &str, act: A, key: &str, tip: &str, on: bool) {
        let paper = if on || self.over(r) { [248, 214, 128, 255] } else { [236, 220, 178, 240] };
        self.p.fill(rect(r.x + 1, r.y + 2, r.w, r.h), [0, 0, 0, 60]);
        self.p.fill(r, paper);
        self.p.outline(r, if on { RED } else { [122, 82, 48, 255] });
        self.p.text_mid(Style::Small, r.x + r.w / 2, r.y + 2, INK, name);
        self.hit(r, act, key, tip);
    }
    /// Lotus buds at either end of a wide button, `d` lower when it is pressed.
    pub fn buds(&mut self, r: Rect, d: i32) {
        let y = r.y + (r.h - 12) / 2 + d;
        self.p.image("ornament/bud_l", r.x + 13, y, WHITE);
        self.p.image("ornament/bud_r", r.x + r.w - 29, y, WHITE);
    }
    pub fn sign(&mut self, r: Rect, sign: &str, act: A, key: &str, tip: &str, on: bool) {
        let able = act != A::default();
        let d = self.face(r, on, able);
        let tint = if able { WHITE } else { SHADOW };
        self.p.image(&format!("sign/{sign}"), r.x + (r.w - 22) / 2, r.y + (r.h - 22) / 2 + d, tint);
        self.hit(r, act, key, tip);
    }
    /// A button with a small painted picture, and a label beside it if there is one.
    pub fn mark(&mut self, r: Rect, mark: &str, label: &str, act: A, key: &str, tip: &str, on: bool) {
        let able = act != A::default();
        let d = self.face(r, on, able);
        let x = if label.is_empty() { r.x + (r.w - 26) / 2 } else { r.x + 5 };
        let tint = if able { WHITE } else { SHADOW };
        self.p.image(&format!("mark/{mark}"), x, r.y + (r.h - 26) / 2 + d, tint);
        let style = if self.p.width(Style::Bold, label) > r.w - 42 { Style::Small } else { Style::Bold };
        self.p.text(style, x + 32, r.y + (r.h - style.line()) / 2 + d, INK, label);
        self.hit(r, act, key, tip);
    }
    /// A papyrus square with a picture.
    pub fn slot(&mut self, r: Rect, picture: &str, act: A, key: &str, tip: &str, on: bool) {
        let over = self.over(r);
        self.rimmed(if on || over { "slot_on" } else { "slot" }, r);
        let k = match picture.split('/').next() {
            Some("sign") => 22,
            Some("kind") => 40,
            _ => 44,
        };
        let tint = if act == A::default() { SHADOW } else { WHITE };
        self.p.image(picture, r.x + (r.w - k) / 2, r.y + (r.h - k) / 2, tint);
        self.hit(r, act, key, tip);
    }
    /// A filled bar from 0 to 100.
    pub fn bar(&mut self, r: Rect, percent: i32, c: Rgba) {
        self.p.fill(r, [92, 62, 36, 255]);
        self.p.fill(r.inset(1), [214, 192, 146, 255]);
        let w = (r.w - 2) * percent.clamp(0, 100) / 100;
        self.p.fill(rect(r.x + 1, r.y + 1, w, r.h - 2), c);
        self.p.fill(rect(r.x + 1, r.y + 1, w, 1), [255, 255, 255, 70]);
    }
}
