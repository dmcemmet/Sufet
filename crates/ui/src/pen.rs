//! Widgets. Each frame draws every control and records where it is and what it
//! does; a click then looks up the last frame. A control's `key` lets scripts
//! press it by name.
use crate::*;
use scene::*;

pub const INK: Rgba = [58, 34, 20, 255];
pub const FADED: Rgba = [112, 84, 56, 255];
pub const CREAM: Rgba = [246, 233, 203, 255];
pub const GOLD: Rgba = [240, 196, 96, 255];
pub const RED: Rgba = [168, 40, 24, 255];
pub const GREEN: Rgba = [52, 108, 40, 255];
pub const BLUE: Rgba = [36, 88, 134, 255];

#[derive(Clone, Debug)]
pub struct Hit {
    pub r: Rect,
    pub act: Act,
    pub key: String,
    pub tip: String,
}

pub struct Pen<'a> {
    pub p: Painter<'a>,
    pub hits: Vec<Hit>,
    /// The pointer in interface units.
    pub mouse: (i32, i32),
    pub down: bool,
}

impl Pen<'_> {
    pub fn over(&self, r: Rect) -> bool {
        r.has(self.mouse.0, self.mouse.1)
    }
    /// An area that swallows clicks, so they do not reach the city.
    pub fn block(&mut self, r: Rect) {
        self.hit(r, Act::Nothing, "", "");
    }
    pub fn hit(&mut self, r: Rect, act: Act, key: &str, tip: &str) {
        self.hits.push(Hit { r, act, key: key.into(), tip: tip.into() });
    }
    pub fn panel(&mut self, r: Rect, title: &str) {
        self.p.fill(rect(r.x + 5, r.y + 5, r.w, r.h), [0, 0, 0, 70]);
        self.p.frame("panel", r);
        self.block(r);
        if !title.is_empty() {
            self.p.text_mid(Style::Title, r.x + r.w / 2, r.y + 14, INK, title);
            self.p.fill(rect(r.x + 24, r.y + 48, r.w - 48, 1), [150, 104, 50, 255]);
        }
    }
    fn face(&mut self, r: Rect, on: bool, enabled: bool) -> i32 {
        let over = enabled && self.over(r);
        let name = if !enabled {
            "button_off"
        } else if on || (over && self.down) {
            "button_down"
        } else if over {
            "button_hover"
        } else {
            "button"
        };
        self.p.frame(name, r);
        if on {
            self.p.outline(r.inset(1), GOLD);
        }
        (over && self.down) as i32
    }
    pub fn button(&mut self, r: Rect, label: &str, act: Act, key: &str, tip: &str, on: bool, enabled: bool) {
        let d = self.face(r, on, enabled);
        let style = if self.p.width(Style::Bold, label) > r.w - 8 { Style::Small } else { Style::Bold };
        let c = if enabled { INK } else { [90, 78, 64, 255] };
        self.p.text_mid(style, r.x + r.w / 2, r.y + (r.h - style.line()) / 2 + 1 + d, c, label);
        self.hit(r, if enabled { act } else { Act::Nothing }, key, tip);
    }
    pub fn sign(&mut self, r: Rect, sign: &str, act: Act, key: &str, tip: &str, on: bool) {
        let d = self.face(r, on, true);
        self.p.image(&format!("sign/{sign}"), r.x + (r.w - 22) / 2, r.y + (r.h - 22) / 2 + d, WHITE);
        self.hit(r, act, key, tip);
    }
    /// A papyrus square with a picture.
    pub fn slot(&mut self, r: Rect, picture: &str, act: Act, key: &str, tip: &str, on: bool) {
        let over = self.over(r);
        self.p.frame(if on || over { "slot_on" } else { "slot" }, r);
        let k = if picture.starts_with("sign") { 22 } else { 44 };
        self.p.image(picture, r.x + (r.w - k) / 2, r.y + (r.h - k) / 2, WHITE);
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
    /// A label on the left and a value on the right.
    pub fn row(&mut self, x: i32, y: i32, w: i32, label: &str, value: &str, c: Rgba) {
        self.p.text(Style::Body, x, y, INK, label);
        self.p.text_right(Style::Bold, x + w, y, c, value);
    }
    /// Minus, value, plus.
    pub fn stepper(&mut self, x: i32, y: i32, w: i32, value: &str, less: Act, more: Act, key: &str) {
        self.sign(rect(x, y, 26, 24), "minus", less, &format!("{key}-"), "", false);
        self.p.text_mid(Style::Bold, x + w / 2, y + 2, INK, value);
        self.sign(rect(x + w - 26, y, 26, 24), "plus", more, &format!("{key}+"), "", false);
    }
}
