//! The names of the buttons at the foot of the screen, and the pointer of the controller.
use super::*;

impl PadButton {
    /// What is written on it, on an Xbox controller or on a Steam Deck.
    pub(super) fn cap(self, deck: bool) -> &'static str {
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
}

impl Game {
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
                let back = match place {
                    "side" => "To the map",
                    "info" => "Close",
                    _ => "Back",
                };
                v.extend([(A, "Choose"), (B, back)]);
                if place == "info" {
                    v.push((X, "To the map"));
                }
                if place == "page" || self.dialog == Some(Dialog::Pad) {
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
        self.draw_strip(pen);
    }
    fn draw_strip(&self, pen: &mut Pen) {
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

/// An arrow with its point at `at`, for a pointer that the system knows nothing of.
pub(crate) fn draw_arrow(pen: &mut Pen, at: (i32, i32)) {
    // Where each row begins and ends, from the point down; then the tail.
    let row = |y: i32| if y < 12 { (0, y) } else { (4 + (y - 12) / 2, 8 + (y - 12) / 2) };
    for (out, c) in [(1, [24, 12, 6, 255]), (0, [255, 236, 190, 255])] {
        for y in 0..17 {
            let (a, b) = row(y);
            pen.p.fill(rect(at.0 + a - out, at.1 + y - out, b - a + 1 + 2 * out, 1 + 2 * out), c);
        }
    }
}

/// A button as it looks on the controller, 22 high. Gives its width.
pub(super) fn cap(pen: &mut Pen, x: i32, y: i32, b: PadButton, deck: bool) -> i32 {
    let dark: Rgba = [58, 52, 50, 255];
    let face = |pen: &mut Pen, c: Rgba| disc(pen, x, y, c);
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

/// A round face 23 wide, with a dark edge.
pub(super) fn disc(pen: &mut Pen, x: i32, y: i32, c: Rgba) {
    for (r, c) in [(11, [12, 8, 6, 255]), (10, c)] {
        for dy in -r..=r {
            let half = (((r * r - dy * dy) as f32 + r as f32).sqrt()) as i32;
            pen.p.fill(rect(x + 11 - half, y + 11 + dy, 2 * half + 1, 1), c);
        }
    }
}
