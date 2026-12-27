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
    /// A touchpad of a Steam Deck.
    Pad(Hand),
}
use Grip::*;
use PadButton::*;

/// When a layout holds.
pub const TIMES: [&str; 3] = ["In the city", "In panels and windows", "In the map editor"];

/// What the left hand holds, the buttons between, and what the right hand holds, each from
/// the shoulders to the back. So the same part of both sides stands in one line.
pub fn layout(time: usize) -> [Vec<(Grip, &'static str)>; 3] {
    match time {
        0 => [
            vec![
                (Key(Lb), "Slower"),
                (Key(Lt), "Farther"),
                (Turn(Stick::Left), "Move the view"),
                (Key(L3), "The left stick, pressed: stop or start the clock"),
                (Key(L4), "Build the same as under the pointer"),
                (Key(L5), "Road"),
            ],
            vec![
                (Key(A), "Build, or look. Hold it to draw"),
                (Key(B), "Put away the tool, or close the paper"),
                (Key(X), "Tools; on an open paper, orders"),
                (Key(Y), "Advisors; with a tool in hand, undo"),
                (Cross, "One tile along the land"),
                (Key(View), "Views: water, beauty, risks"),
                (Key(Menu), "Menu"),
            ],
            vec![
                (Key(Rb), "Faster"),
                (Key(Rt), "Closer"),
                (Turn(Stick::Right), "Move the pointer"),
                (Key(R3), "The right stick, pressed: the last news"),
                (Key(R4), "Clear"),
                (Key(R5), "House plots"),
            ],
        ],
        1 => [
            vec![(Key(Lb), "The page before"), (Turn(Stick::Left), "Go to the next control")],
            vec![
                (Key(A), "Choose"),
                (Key(B), "Back"),
                (Cross, "Go to the next control"),
                (Key(Menu), "Close the menu"),
            ],
            vec![(Key(Rb), "The page after"), (Turn(Stick::Right), "Scroll")],
        ],
        _ => [
            vec![
                (Key(Lb), "Narrower brush"),
                (Key(Lt), "Farther"),
                (Turn(Stick::Left), "Move the view"),
                (Key(L4), "The ground under the pointer"),
            ],
            vec![
                (Key(A), "Paint. Hold it to draw"),
                (Key(B), "Back"),
                (Key(X), "Brushes"),
                (Key(Y), "Undo"),
                (Cross, "One tile along the land"),
                (Key(View), "Fill"),
                (Key(Menu), "Menu"),
            ],
            vec![
                (Key(Rb), "Wider brush"),
                (Key(Rt), "Closer"),
                (Turn(Stick::Right), "Move the pointer"),
                (Key(R4), "Redo"),
            ],
        ],
    }
}

/// The picture's size, and where on it a button lies, with half its width and height.
/// The same places are in `tools/art/src/gamepad.rs`.
const PICTURE: (i32, i32) = (560, 264);
/// The middle of the left touchpad; the other lies as far from the right edge.
const PADS: (i32, i32) = (90, 149);
fn spot(b: PadButton, deck: bool) -> Option<[i32; 4]> {
    let left = |x: i32, yes: bool| if yes { x } else { PICTURE.0 - x };
    let at = |(x, y): (i32, i32), w, h| Some([x, y, w, h]);
    // The middle of the four, how far each lies from it, and how large it is.
    let (mid, d, r) = if deck { ((517, 81), 16, 9) } else { ((363, 98), 21, 12) };
    match b {
        A => at((mid.0, mid.1 + d), r, r),
        B => at((mid.0 + d, mid.1), r, r),
        X => at((mid.0 - d, mid.1), r, r),
        Y => at((mid.0, mid.1 - d), r, r),
        Up | Down | Left | Right => at([(238, 150), (44, 80)][deck as usize], 24, 24),
        Lt | Rt => at((left([213, 78][deck as usize], b == Lt), 11), 16, 10),
        Lb | Rb => at((left([176, 38][deck as usize], b == Lb), 11), 16, 10),
        L3 => at([(199, 97), (95, 89)][deck as usize], 21, 21),
        R3 => at([(325, 146), (465, 89)][deck as usize], 21, 21),
        View => at([(257, 97), (73, 59)][deck as usize], 10, 9),
        Menu => at([(304, 97), (487, 59)][deck as usize], 10, 9),
        _ => None,
    }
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
        Pad(hand) => {
            pen.p.fill(rect(x + 1, y + 1, 22, 21), edge);
            pen.p.fill(rect(x + 2, y + 2, 20, 19), dark);
            pen.p.outline(rect(x + 3, y + 3, 18, 17), CREAM);
            pen.p.text_mid(Style::Bold, x + 12, y + 1, CREAM, letter(hand));
        }
    }
    23
}

/// What stands on a touchpad, here and in the picture.
fn letter(hand: Hand) -> &'static str {
    ["L", "R"][hand as usize] // words: skip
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
        let (deck, [mut left, middle, mut right]) = (self.deck, layout(now));
        if deck {
            for (hand, side) in Hand::BOTH.into_iter().zip([&mut left, &mut right]) {
                let text = match (hand == self.land_hand(), now) {
                    (true, 1) => "Touchpad: scroll. Press it to go back",
                    (true, _) => "Touchpad: move the view. Press it to go back",
                    (false, 1) => "Touchpad: move the pointer. Press it to choose",
                    (false, _) => "Touchpad: move the pointer. Press it to choose or build",
                };
                // Below the sticks, and above what is on the back.
                let at = side.iter().position(|x| matches!(x.0, Key(L4 | R4))).unwrap_or(side.len());
                side.insert(at, (Pad(hand), text));
            }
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
        let picture = paint(PICTURE.0, PICTURE.1, move |pen, r| {
            pen.p.image(if deck { "ornament/pad_deck" } else { "ornament/pad" }, r.x, r.y, [255; 4]);
            for b in PadButton::ALL {
                let Some([x, y, w, h]) = spot(b, deck) else { continue };
                let (x, y) = (r.x + x, r.y + y);
                let shoulder = matches!(b, Lt | Rt | Lb | Rb);
                if shoulder {
                    // A tag, and a pin down to the part it names.
                    let foot = match b {
                        Lt | Rt => 26,
                        _ if deck => 47,
                        _ => 52,
                    };
                    pen.p.fill(rect(x, y, 1, foot - 11), INK);
                    pen.p.fill(rect(x - 1, y + foot - 13, 3, 3), GOLD);
                    let wide = pen.p.width(Style::Bold, b.cap(deck)) + 12;
                    cap(pen, x - wide / 2, y - 11, b, deck);
                }
                if self.pad.down.contains(&b) {
                    ring(pen, (x, y), (w + 3, h + 3), shoulder);
                }
            }
            for hand in Hand::BOTH.into_iter().filter(|_| deck) {
                let (x, y) = (r.x + [PADS.0, PICTURE.0 - PADS.0][hand as usize], r.y + PADS.1);
                pen.p.text_mid(Style::Title, x, y - Style::Title.line() / 2, GOLD, letter(hand));
                // Lit under the thumb, and with a ring when it is pressed.
                if self.rests(hand) || self.squeezes(hand) {
                    pen.p.fill(rect(x - 22, y - 22, 45, 45), [255, 222, 120, 60]);
                }
                if self.squeezes(hand) {
                    ring(pen, (x, y), (31, 31), true);
                }
            }
        });
        let sides = [left, middle, right];
        let tall = sides.iter().map(Vec::len).max().unwrap_or(0);
        let cell = |x: Option<&_>| x.map_or_else(|| space(1, 1), |x| one(*x)).wide(308).most(308);
        let line = |i: usize| row(sides.iter().map(|s| cell(s.get(i))).collect()).gap(14);
        let list = col((0..tall).map(line).collect());
        let back = "L4 to R5 are on the back, and not every controller has them. On a Steam Deck set them in Steam's controller settings to these keys: L4 to Q, R4 to Del, L5 to R and R5 to H.";
        let note = |text| col(vec![words(Style::Small, FADED, text)]).wide(184).most(184);
        let (press, back) = (
            note(if deck {
                "Press a button to see where it is. The touchscreen works too: tap to choose, move the view with one finger, zoom with two."
            } else {
                "Press a button to see where it is."
            }),
            note(if now == 1 { "" } else { back }),
        );
        let mut page = vec![row(tabs.collect()).gap(8), row(vec![press, picture, back]).gap(12), list];
        if deck {
            let s = &self.profile.settings;
            let swap = "The left touchpad then has the pointer, and the right one the view.";
            let free = "Off, the pointer stays over the city and what lies open there, and the side panel is reached with X. On, it goes over the whole screen, like that of a mouse.";
            page.push(
                grid(
                    2,
                    vec![
                        tick(
                            "Swap the touchpads",
                            s.swap_pads,
                            self.with(|n| n.swap_pads = !n.swap_pads),
                            "pad:swap",
                            swap,
                        ),
                        tick(
                            "Pointer over the whole screen",
                            s.free_pointer,
                            self.with(|n| n.free_pointer = !n.free_pointer),
                            "pad:free",
                            free,
                        ),
                    ],
                )
                .gap(36),
            );
        }
        col(page).gap(10)
    }
}

/// A ring about a pressed button: ivory on the stone, gold on the page.
fn ring(pen: &mut Pen, at: (i32, i32), half: (i32, i32), square: bool) {
    let (w, h) = half;
    if square {
        for (d, c) in [(3, INK), (2, GOLD), (1, GOLD), (0, GOLD)] {
            pen.p.outline(rect(at.0 - w - d, at.1 - h - d, 2 * (w + d) + 1, 2 * (h + d) + 1), c);
        }
        return;
    }
    // Row by row, so that the edge is clean.
    for (out, thick, c) in [(3, 5, INK), (2, 3, CREAM)] {
        let far = |r: i32, dy: i32| ((r * r + r - dy * dy).max(0) as f32).sqrt() as i32;
        let (r, small) = (w + out, w + out - thick);
        for dy in -r..=r {
            let outer = far(r, dy);
            let inner = if dy.abs() <= small { far(small, dy) } else { -1 };
            pen.p.fill(rect(at.0 - outer, at.1 + dy, outer - inner, 1), c);
            pen.p.fill(rect(at.0 + inner + 1, at.1 + dy, outer - inner, 1), c);
        }
    }
}
