//! The page of the options that says what every button of a controller does.
use super::hints::cap;
use super::*;
use kit::Node;

/// Something to hold on a controller.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Grip {
    Key(PadButton),
    Turn(Stick),
    Cross,
    /// The touchpads of a Steam Deck.
    LeftTouch,
    RightTouch,
}
use Grip::*;
use PadButton::*;

/// When a layout holds.
pub const TIMES: [&str; 3] = ["In the city", "In panels and windows", "In the map editor"];

/// What lies left and right of the picture, from the top down.
pub fn layout(time: usize) -> [Vec<(Grip, &'static str)>; 2] {
    match time {
        0 => [
            vec![
                (Key(Lt), "Farther"),
                (Key(Lb), "Slower"),
                (Turn(Stick::Left), "Move the view"),
                (Key(L3), "The left stick, pressed: stop or start the clock"),
                (Cross, "One tile along the land"),
                (Key(View), "Views: water, beauty, risks"),
                (Key(L4), "Build the same as under the pointer"),
                (Key(L5), "Road"),
            ],
            vec![
                (Key(Rt), "Closer"),
                (Key(Rb), "Faster"),
                (Key(Y), "Advisors; with a tool in hand, undo"),
                (Key(X), "Tools; on an open paper, orders"),
                (Key(B), "Put away the tool, or close the paper"),
                (Key(A), "Build, or look. Hold it to draw"),
                (Turn(Stick::Right), "Move the pointer"),
                (Key(R3), "The right stick, pressed: the last news"),
                (Key(Menu), "Menu"),
                (Key(R4), "Clear"),
                (Key(R5), "House plots"),
            ],
        ],
        1 => [
            vec![
                (Key(Lb), "The page before"),
                (Turn(Stick::Left), "Go to the next control"),
                (Cross, "Go to the next control"),
            ],
            vec![
                (Key(Rb), "The page after"),
                (Key(B), "Back"),
                (Key(A), "Choose"),
                (Turn(Stick::Right), "Scroll"),
                (Key(Menu), "Close the menu"),
            ],
        ],
        _ => [
            vec![
                (Key(Lt), "Farther"),
                (Key(Lb), "Narrower brush"),
                (Turn(Stick::Left), "Move the view"),
                (Cross, "One tile along the land"),
                (Key(View), "Fill"),
                (Key(L4), "The ground under the pointer"),
            ],
            vec![
                (Key(Rt), "Closer"),
                (Key(Rb), "Wider brush"),
                (Key(Y), "Undo"),
                (Key(X), "Brushes"),
                (Key(B), "Back"),
                (Key(A), "Paint. Hold it to draw"),
                (Turn(Stick::Right), "Move the pointer"),
                (Key(Menu), "Menu"),
                (Key(R4), "Redo"),
            ],
        ],
    }
}

/// The picture's size, and where on it a button lies. The same places are in
/// `crates/art/src/gamepad.rs`.
const PICTURE: (i32, i32) = (400, 200);
fn spot(b: PadButton, deck: bool) -> Option<(i32, i32)> {
    let (face, d) = if deck { ((359, 90), 18) } else { ((288, 84), 21) };
    let side = |left: bool, y: i32| (if deck { [348, 52] } else { [288, 112] }[left as usize], y);
    Some(match b {
        A => (face.0, face.1 + d),
        B => (face.0 + d, face.1),
        X => (face.0 - d, face.1),
        Y => (face.0, face.1 - d),
        Lt | Rt => side(b == Lt, 12),
        Lb | Rb => side(b == Lb, if deck { 33 } else { 37 }),
        L3 => [(112, 84), (78, 88)][deck as usize],
        R3 => [(244, 122), (314, 88)][deck as usize],
        View => [(178, 84), (108, 62)][deck as usize],
        Menu => [(222, 84), (292, 62)][deck as usize],
        _ => return None,
    })
}

/// The sign of a grip in the list, 22 high. Gives its width.
fn sign(pen: &mut Pen, x: i32, y: i32, g: Grip, deck: bool) -> i32 {
    let (edge, dark): (Rgba, Rgba) = ([12, 8, 6, 255], [58, 52, 50, 255]);
    match g {
        Key(b) => return cap(pen, x, y, b, deck),
        Turn(_) => {
            cap(pen, x, y, L3, deck);
            pen.p.fill(rect(x + 6, y + 5, 12, 13), dark);
            for (dx, dy) in [(11, 4), (11, 18), (4, 11), (18, 11)] {
                pen.p.fill(rect(x + dx - 1, y + dy - 1, 3, 3), CREAM);
            }
        }
        Cross => {
            for (d, c) in [(0, edge), (1, dark)] {
                pen.p.fill(rect(x + 7 + d, y + 1 + d, 9 - 2 * d, 21 - 2 * d), c);
                pen.p.fill(rect(x + 1 + d, y + 7 + d, 21 - 2 * d, 9 - 2 * d), c);
            }
            pen.p.fill(rect(x + 8, y + 8, 7, 7), dark);
        }
        LeftTouch | RightTouch => {
            pen.p.fill(rect(x + 1, y + 1, 21, 21), edge);
            pen.p.fill(rect(x + 2, y + 2, 19, 19), dark);
            pen.p.outline(rect(x + 5, y + 5, 13, 13), CREAM);
        }
    }
    23
}

impl Game {
    /// Turn to the layout before or after.
    pub(crate) fn turn_layout(&mut self, by: i32) {
        self.pad.sheet = (self.pad.sheet as i32 + by).rem_euclid(TIMES.len() as i32) as usize;
    }

    pub(crate) fn pad_layout<'a>(&'a self) -> Node<'a, Act> {
        let now = self.pad.sheet;
        let tabs = TIMES
            .iter()
            .enumerate()
            .map(|(i, name)| button(*name, Act::PadSheet(i), format!("pad:{i}")).on(i == now).wide(230).tall(32));
        let (deck, [mut left, mut right]) = (self.deck, layout(now));
        if deck {
            left.push((LeftTouch, "Scrolls, if Steam is set so"));
            right.push((RightTouch, "Move the pointer, and press it to choose"));
        }
        let one = |(g, text): (Grip, &'static str)| {
            row(vec![
                paint(34, 24, move |pen, r| {
                    sign(pen, r.x, r.y + 1, g, deck);
                }),
                words(Style::Body, INK, text).grow(1),
            ])
            .gap(6)
        };
        let side = |v: Vec<_>| col(v.into_iter().map(one).collect()).gap(4).grow(1);
        let picture = paint(PICTURE.0, PICTURE.1, move |pen, r| {
            pen.p.image(if deck { "ornament/pad_deck" } else { "ornament/pad" }, r.x, r.y, [255; 4]);
            for b in PadButton::ALL {
                let Some((x, y)) = spot(b, deck) else { continue };
                let wide = if matches!(b, Lt | Rt | Lb | Rb) { 32 } else { 23 };
                let (x, y) = (r.x + x - wide / 2, r.y + y - 11);
                cap(pen, x, y, b, deck);
                if self.pad.down.contains(&b) {
                    for (d, c) in [(3, INK), (2, GOLD), (1, GOLD)] {
                        pen.p.outline(rect(x - d, y - d, wide + 2 * d, 23 + 2 * d), c);
                    }
                }
            }
        });
        let middle = col(vec![picture, words(Style::Small, FADED, "Press a button to see where it is.").mid()]).gap(8);
        let mut page = vec![row(tabs.collect()).gap(8), row(vec![side(left), middle, side(right)]).gap(14).top()];
        if now != 1 {
            let back = "L4 to R5 are on the back, and not every controller has them. On a Steam Deck set them in Steam's controller settings to these keys: L4 to Q, R4 to X, L5 to R and R5 to H.";
            page.push(words(Style::Small, FADED, back));
        }
        col(page).gap(12)
    }
}
