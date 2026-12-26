//! Controls that show a value and change it: a box that opens a list, a box with
//! a tick, and a slide.
use crate::*;

/// Shows what is chosen. Pressing it should open a list; see `pick_list`.
pub fn combo<'a, A: Clone + Default + PartialEq + 'a>(
    chosen: impl Into<String>,
    open: bool,
    act: A,
    key: impl Into<String>,
    tip: impl Into<String>,
) -> Node<'a, A> {
    let (chosen, key, tip) = (chosen.into(), key.into(), tip.into());
    paint(190, 28, move |pen, r| {
        let d = pen.face(r, open, true);
        let style = if pen.p.width(Style::Bold, &chosen) > r.w - 44 { Style::Small } else { Style::Bold };
        pen.p.text(style, r.x + 12, r.y + (r.h - style.line()) / 2 + d, INK, &chosen);
        let sign = if open { "sign/up" } else { "sign/down" };
        pen.p.image(sign, r.x + r.w - 28, r.y + (r.h - 22) / 2 + d, WHITE);
        pen.hit(r, act.clone(), &key, &tip);
    })
}
/// One line of a list. What is chosen has a tick, and what cannot be is faint.
pub struct Item<A> {
    pub name: String,
    pub act: A,
    pub key: String,
    pub tip: String,
    pub on: bool,
    pub able: bool,
}
const HIGH: i32 = 30;
/// The open list of a `combo` that was drawn at `from`: below it, or above if the
/// room ends at `floor`. A press beside it does `shut`.
pub fn pick_list<A: Clone + Default + PartialEq>(
    pen: &mut Pen<A>,
    from: Rect,
    floor: i32,
    shut: A,
    items: Vec<Item<A>>,
) {
    let widest = items.iter().map(|i| pen.p.width(Style::Bold, &i.name)).max().unwrap_or(0);
    let w = from.w.max(widest + 60);
    let h = items.len() as i32 * HIGH + 10;
    let below = from.y + from.h + 2;
    let y = if below + h > floor { from.y - h - 2 } else { below };
    let r = rect(from.x + from.w - w, y, w, h);
    pen.hit(rect(0, 0, 1 << 14, 1 << 14), shut, "", "");
    pen.p.fill(rect(r.x + 3, r.y + 4, r.w, r.h), [0, 0, 0, 90]);
    pen.p.audit().into_iter().for_each(|a| a.paper(r));
    pen.p.frame("tip", r);
    pen.block(r);
    for (i, item) in (0..).zip(items) {
        let line = rect(r.x + 5, r.y + 5 + i * HIGH, r.w - 10, HIGH);
        if item.able && pen.over(line) {
            pen.p.fill(line, [226, 170, 62, 150]);
        }
        pen.p.audit().into_iter().for_each(|a| a.faces.push(line));
        if item.on {
            pen.p.image("sign/check", line.x + 4, line.y + (HIGH - 22) / 2, WHITE);
        }
        let ink = if item.able { INK } else { [90, 78, 64, 150] };
        pen.p.text(Style::Bold, line.x + 32, line.y + (HIGH - Style::Bold.line()) / 2, ink, &item.name);
        pen.hit(line, if item.able { item.act } else { A::default() }, &item.key, &item.tip);
    }
}
/// A line that can be ticked. All of it can be pressed.
pub fn tick<'a, A: Clone + Default + PartialEq + 'a>(
    label: impl Into<String>,
    on: bool,
    act: A,
    key: impl Into<String>,
    tip: impl Into<String>,
) -> Node<'a, A> {
    let mark = paint(28, 28, move |pen: &mut Pen<A>, r| {
        let d = pen.face(r, false, true);
        if on {
            pen.p.image("sign/check", r.x + 3, r.y + 3 + d, WHITE);
        }
    });
    row(vec![line(Style::Bold, INK, label).grow(1), mark]).press(act, key, tip)
}
/// A bar of so many parts between minus and plus. A press on a part sets it.
pub fn slide<'a, A: Clone + Default + PartialEq + 'a>(
    now: i32,
    most: i32,
    key: &str,
    set: impl Fn(i32) -> A,
) -> Node<'a, A> {
    let all: Vec<A> = (1..=most).map(&set).collect();
    let bar = paint(1, 16, move |pen: &mut Pen<A>, r| {
        let x = |i: i32| r.x + r.w * i / most;
        for (i, act) in (0..).zip(&all) {
            let part = rect(x(i), r.y, x(i + 1) - x(i) - 2, r.h);
            pen.p.fill(part, [92, 62, 36, 255]);
            pen.p.fill(part.inset(1), if i < now { [198, 142, 48, 255] } else { [226, 208, 166, 255] });
            pen.hit(rect(x(i), r.y - 6, x(i + 1) - x(i), r.h + 12), act.clone(), "", "");
        }
    });
    row(vec![
        sign("minus", set((now - 1).max(0)), format!("{key}-")).wide(28).tall(28),
        bar.grow(1),
        sign("plus", set((now + 1).min(most)), format!("{key}+")).wide(28).tall(28),
    ])
    .gap(6)
    .wide(190)
}
