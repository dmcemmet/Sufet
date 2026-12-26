//! Writing a name. A keyboard types it; with a controller or a finger the host opens the
//! system's keyboard on the screen, or where it has none we show our own.
use crate::*;
use scene::{Rect, Style, rect};

/// The longest name that fits everywhere.
const LONGEST: usize = 40;
/// Not allowed in a file's name on one system or another.
const BARRED: &str = "/\\:*?\"<>|";
const LETTERS: &str = "abcdefghijklmnopqrstuvwxyząćęłńóśźż0123456789-,.'";

/// The field that is being written in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Typing {
    /// The caret, in letters from the start.
    pub at: usize,
    /// It began with a controller or a finger, so there may be no keyboard.
    pub by_pad: bool,
}

impl Game {
    /// Put the caret at the end of the field.
    pub(crate) fn write_here(&mut self) {
        self.typing = Some(Typing { at: self.text.chars().count(), by_pad: self.pad.held || self.fingers() });
        if self.board() {
            self.pad.want = Some("letter:a".into());
        }
    }
    /// Show letters to choose from: a controller or a finger writes, and the system has no
    /// keyboard for it.
    pub(crate) fn board(&self) -> bool {
        !self.steam_keys && self.typing.is_some_and(|t| t.by_pad)
    }
    /// Where the field is that wants the system's keyboard on the screen, in real
    /// pixels. The host opens it, and closes it when this is gone.
    pub fn wants_keyboard(&self) -> Option<Rect> {
        let t = self.typing.filter(|t| t.by_pad && self.steam_keys);
        t.and_then(|_| self.hits.iter().find(|h| h.key == "field")).map(|h| {
            let k = self.scale();
            rect(h.r.x * k, h.r.y * k, h.r.w * k, h.r.h * k)
        })
    }
    fn split(&self, at: usize) -> usize {
        self.text.char_indices().nth(at).map_or(self.text.len(), |c| c.0)
    }
    /// Letters from a keyboard of any kind.
    pub(crate) fn typed(&mut self, s: &str) {
        for c in s.chars() {
            let Some(at) = self.typing.map(|t| t.at) else { return };
            let good = !c.is_control() && !BARRED.contains(c) && self.assets.can_write(c);
            if good && self.text.chars().count() < LONGEST {
                self.text.insert(self.split(at), c);
                self.typing.as_mut().unwrap().at += 1;
            }
        }
    }
    pub(crate) fn erase(&mut self) {
        if let Some(t) = self.typing.as_mut().filter(|t| t.at > 0) {
            t.at -= 1;
            let at = t.at;
            self.text.remove(self.split(at));
        }
    }
    /// A key that is no letter, while something is being written.
    pub(crate) fn typing_key(&mut self, k: &str) {
        let n = self.text.chars().count();
        let Some(t) = &mut self.typing else { return };
        match k {
            "left" => t.at = t.at.saturating_sub(1),
            "right" => t.at = (t.at + 1).min(n),
            "home" | "up" => t.at = 0,
            "end" | "down" => t.at = n,
            "backspace" => self.erase(),
            "delete" if t.at < n => {
                t.at += 1;
                self.erase();
            }
            "enter" => self.act(Act::SaveText),
            "escape" => self.typing = None,
            _ => {}
        }
    }

    /// The field, a button that saves under what is written, and the letters if
    /// they are needed.
    pub(crate) fn name_field<'a>(&'a self) -> Node<'a> {
        let on = self.typing.is_some();
        let field = paint(200, 34, move |pen, r| {
            pen.p.frame(if on { "slot_on" } else { "slot" }, r);
            let inner = rect(r.x + 10, r.y, r.w - 20, r.h);
            // Of a name that is too long its end is shown.
            let at = self.typing.map_or(0, |t| self.split(t.at));
            let caret = pen.p.width(Style::Bold, &self.text[..at]);
            let back = (caret + 4 - inner.w).max(0);
            pen.within(inner, |pen| {
                pen.p.text(Style::Bold, inner.x - back, r.y + 7, INK, &self.text);
                if on && (self.time * 2.0) as i32 % 2 == 0 {
                    pen.p.fill(rect(inner.x + caret - back, r.y + 7, 2, 20), RED);
                }
            });
        });
        let field = field.grow(1).press(Act::Write, "field", if on { "" } else { "Click to change the name" });
        let save = button("Save", Act::SaveText, "save:new").wide(110).tall(34);
        let mut parts = vec![row(vec![field, save])];
        if self.board() {
            let letter = |c: char| button(c.to_uppercase().to_string(), Act::Letter(c), format!("letter:{c}")).tall(30);
            parts.push(grid(13, LETTERS.chars().map(letter).collect()).gap(3).grow(1));
            parts.push(
                row(vec![
                    button("Space", Act::Letter(' '), "letter:space").tall(30).grow(1),
                    button("Erase", Act::Erase, "letter:erase").tall(30).grow(1),
                ])
                .gap(3),
            );
        }
        col(parts).gap(6)
    }
    /// The next letter from our own board. A name and each word of it begin with
    /// a capital.
    pub(crate) fn letter(&mut self, c: char) {
        let Some(t) = self.typing else { return };
        let before = self.text[..self.split(t.at)].chars().next_back();
        let first = before.is_none_or(|b| b == ' ');
        let s: String = if first { c.to_uppercase().collect() } else { c.into() };
        self.typed(&s);
    }
    pub(crate) fn save_text(&mut self) {
        self.typing = None;
        match self.dialog {
            Some(Dialog::KeepMap) => self.keep_map(),
            Some(Dialog::Save) => {
                let name = self.text.trim().to_string();
                let taken = self.saves.iter().any(|s| s.0 == format!("{name}.sufet"));
                if name.is_empty() {
                    self.say("Give it a name first.");
                } else if !taken || self.certain(&name, "There is a save of that name. Press again to replace it.") {
                    self.save(&name);
                    self.dialog = None;
                }
            }
            _ => {}
        }
    }
}
