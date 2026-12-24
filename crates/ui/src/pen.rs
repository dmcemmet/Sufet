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
    /// Words that appear when the pointer rests here.
    pub fn tip(&mut self, r: Rect, tip: &str) {
        self.hit(r, Act::Nothing, "", tip);
    }
    pub fn panel(&mut self, r: Rect, title: &str) {
        self.p.fill(rect(r.x + 5, r.y + 5, r.w, r.h), [0, 0, 0, 70]);
        self.p.audit.iter_mut().for_each(|a| a.paper(r));
        self.p.frame("panel", r);
        self.block(r);
        if !title.is_empty() {
            let mid = r.x + r.w / 2;
            let half = self.p.width(Style::Title, title) / 2;
            self.p.text_mid(Style::Title, mid, r.y + 14, INK, title);
            if half + 76 < r.w / 2 {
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
        self.p.audit.iter_mut().for_each(|a| a.faces.push(r));
        self.p.frame(name, r);
    }
    fn face(&mut self, r: Rect, on: bool, enabled: bool) -> i32 {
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
    pub fn button(&mut self, r: Rect, label: &str, act: Act, key: &str, tip: &str, on: bool, enabled: bool) {
        let d = self.face(r, on, enabled);
        let style = if self.p.width(Style::Bold, label) > r.w - 14 { Style::Small } else { Style::Bold };
        let c = if enabled { INK } else { [90, 78, 64, 255] };
        let (mid, wide) = (r.x + r.w / 2, self.p.width(style, label));
        self.p.text_mid(style, mid, r.y + (r.h - style.line()) / 2 + 1 + d, c, label);
        if enabled && r.w >= 150 && wide + 64 < r.w {
            self.buds(r, d);
        }
        self.hit(r, if enabled { act } else { Act::Nothing }, key, tip);
    }
    /// A name on a map: a slip of papyrus that can be clicked.
    pub fn plate(&mut self, r: Rect, name: &str, act: Act, key: &str, tip: &str, on: bool) {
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
    pub fn sign(&mut self, r: Rect, sign: &str, act: Act, key: &str, tip: &str, on: bool) {
        let d = self.face(r, on, true);
        self.p.image(&format!("sign/{sign}"), r.x + (r.w - 22) / 2, r.y + (r.h - 22) / 2 + d, WHITE);
        self.hit(r, act, key, tip);
    }
    /// A button with a small painted picture, and a label beside it if there is one.
    pub fn mark(&mut self, r: Rect, mark: &str, label: &str, act: Act, key: &str, tip: &str, on: bool) {
        let d = self.face(r, on, true);
        let x = if label.is_empty() { r.x + (r.w - 26) / 2 } else { r.x + 5 };
        self.p.image(&format!("mark/{mark}"), x, r.y + (r.h - 26) / 2 + d, WHITE);
        let style = if self.p.width(Style::Bold, label) > r.w - 42 { Style::Small } else { Style::Bold };
        self.p.text(style, x + 32, r.y + (r.h - style.line()) / 2 + 1 + d, INK, label);
        self.hit(r, act, key, tip);
    }
    /// A papyrus square with a picture.
    pub fn slot(&mut self, r: Rect, picture: &str, act: Act, key: &str, tip: &str, on: bool) {
        let over = self.over(r);
        self.rimmed(if on || over { "slot_on" } else { "slot" }, r);
        let k = match picture.split('/').next() {
            Some("sign") => 22,
            Some("kind") => 40,
            _ => 44,
        };
        // What this city cannot have is a shadow of itself.
        let tint = if matches!(act, Act::Nothing) { [120, 110, 100, 110] } else { WHITE };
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
