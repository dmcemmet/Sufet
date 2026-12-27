//! Layout. A screen is a tree of nodes that says what belongs together, and
//! never where it goes: sizes follow from the words, whatever the language.
//!
//! Every node can tell its natural width, the least it can do with, and its
//! height at a given width. Rows that run out of room go on in a second line,
//! grids lose columns, paragraphs wrap, and what is too high can be scrolled.
use crate::*;

type Drawing<'a, A> = Box<dyn Fn(&mut Pen<A>, Rect) + 'a>;

/// What a control is and does.
#[derive(Clone)]
struct Control<A> {
    label: String,
    picture: String,
    act: A,
    key: String,
    tip: String,
    on: bool,
    able: bool,
}

impl<A: Clone + Default> Control<A> {
    /// What a press does now: nothing, if the control is not able.
    fn act(&self) -> A {
        if self.able { self.act.clone() } else { A::default() }
    }
}

enum Kind<'a, A> {
    Line(Style, Rgba, String),
    Words(Style, Rgba, String),
    Button(Control<A>),
    Sign(Control<A>),
    Mark(Control<A>),
    Slot(Control<A>),
    Picture(String, Rgba),
    /// Percent, colour, and a line to reach.
    Bar(i32, Rgba, Option<i32>),
    Row(Vec<Node<'a, A>>),
    Col(Vec<Node<'a, A>>),
    /// Cells of one width, in at most so many columns. Lines keep close together.
    Grid(Vec<Node<'a, A>>, usize),
    /// Rows whose cells share columns. Anything but a row lies across them all.
    Table(Vec<Node<'a, A>>, bool),
    Scroll(Box<Node<'a, A>>, String),
    Space,
    Paint(Drawing<'a, A>),
}

#[derive(Clone, Copy, PartialEq)]
enum Side {
    Left,
    Mid,
    Right,
}

/// One part of a screen.
pub struct Node<'a, A> {
    kind: Kind<'a, A>,
    gap: i32,
    /// Its share of the room that is left over.
    grow: i32,
    side: Side,
    top: bool,
    /// A row whose parts never go on below.
    whole: bool,
    wide: i32,
    most: i32,
    tall: i32,
    pad: (i32, i32),
    /// Words that it has room for, whatever it says at the moment.
    room: String,
    face: Option<&'static str>,
    lit: bool,
    press: Option<(A, String, String)>,
}

fn node<'a, A>(kind: Kind<'a, A>) -> Node<'a, A> {
    Node {
        kind,
        gap: 0,
        grow: 0,
        side: Side::Left,
        top: false,
        whole: false,
        wide: 0,
        most: i32::MAX,
        tall: 0,
        pad: (0, 0),
        room: String::new(),
        face: None,
        lit: false,
        press: None,
    }
}
/// One line of text. Short of room it is set smaller, and at worst cut.
pub fn line<'a, A>(style: Style, color: Rgba, text: impl Into<String>) -> Node<'a, A> {
    node(Kind::Line(style, color, text.into()))
}
/// A paragraph, which takes the room it is given.
pub fn words<'a, A>(style: Style, color: Rgba, text: impl Into<String>) -> Node<'a, A> {
    node(Kind::Words(style, color, text.into())).grow(1)
}
fn control<A>(label: &str, picture: &str, act: A, key: impl Into<String>) -> Control<A> {
    let (label, picture) = (label.into(), picture.into());
    Control { label, picture, act, key: key.into(), tip: String::new(), on: false, able: true }
}
pub fn button<'a, A>(label: impl AsRef<str>, act: A, key: impl Into<String>) -> Node<'a, A> {
    node(Kind::Button(control(label.as_ref(), "", act, key))).tall(28)
}
/// A small button with a sign on it and no words.
pub fn sign<'a, A>(sign: &str, act: A, key: impl Into<String>) -> Node<'a, A> {
    node(Kind::Sign(control("", sign, act, key))).wide(32).tall(26)
}
/// A button with a small painting, and a label if there is one.
pub fn mark<'a, A>(mark: &str, label: &str, act: A, key: impl Into<String>) -> Node<'a, A> {
    node(Kind::Mark(control(label, mark, act, key))).tall(29)
}
/// A papyrus square with a picture.
pub fn slot<'a, A>(picture: &str, act: A, key: impl Into<String>) -> Node<'a, A> {
    node(Kind::Slot(control("", picture, act, key))).wide(52).tall(50)
}
pub fn picture<'a, A>(name: impl Into<String>, wide: i32, tall: i32) -> Node<'a, A> {
    node(Kind::Picture(name.into(), WHITE)).wide(wide).tall(tall)
}
pub fn bar<'a, A>(percent: i32, color: Rgba) -> Node<'a, A> {
    node(Kind::Bar(percent, color, None)).wide(60).tall(12).grow(1)
}
pub fn row<'a, A>(items: Vec<Node<'a, A>>) -> Node<'a, A> {
    node(Kind::Row(items)).gap(8)
}
pub fn col<'a, A>(items: Vec<Node<'a, A>>) -> Node<'a, A> {
    node(Kind::Col(items)).gap(4)
}
pub fn grid<'a, A>(cols: usize, items: Vec<Node<'a, A>>) -> Node<'a, A> {
    node(Kind::Grid(items, cols.max(1))).gap(6)
}
pub fn table<'a, A>(rows: Vec<Node<'a, A>>) -> Node<'a, A> {
    node(Kind::Table(rows, false)).gap(12)
}
/// Shows a part of something high, which the wheel moves.
pub fn scroll<'a, A>(key: impl Into<String>, child: Node<'a, A>) -> Node<'a, A> {
    node(Kind::Scroll(Box::new(child), key.into()))
}
pub fn space<'a, A>(wide: i32, tall: i32) -> Node<'a, A> {
    node(Kind::Space).wide(wide).tall(tall)
}
/// Takes all the room that is left, and so pushes what follows to the far side.
pub fn spring<'a, A>() -> Node<'a, A> {
    node(Kind::Space).grow(1)
}
/// Anything that must be drawn by hand, in a box of this size.
pub fn paint<'a, A>(wide: i32, tall: i32, f: impl Fn(&mut Pen<A>, Rect) + 'a) -> Node<'a, A> {
    node(Kind::Paint(Box::new(f))).wide(wide).tall(tall)
}
/// A label on the left and a value on the right.
pub fn fact<'a, A: Clone + Default + PartialEq + 'a>(
    label: impl Into<String>,
    value: impl Into<String>,
    c: Rgba,
) -> Node<'a, A> {
    row(vec![line(Style::Body, INK, label), spring(), line(Style::Bold, c, value)])
}
/// A number in a column. The column is wide enough for larger ones too, so that
/// nothing beside it moves.
pub fn figure<'a, A: Clone + Default + PartialEq + 'a>(style: Style, c: Rgba, value: impl Into<String>) -> Node<'a, A> {
    line(style, c, value).right().room(words::ROOM)
}
/// Minus, value, plus.
pub fn stepper<'a, A>(value: impl Into<String>, less: A, more: A, key: &str) -> Node<'a, A> {
    row(vec![
        sign("minus", less, format!("{key}-")).wide(26).tall(24),
        line(Style::Bold, INK, value).mid().grow(1),
        sign("plus", more, format!("{key}+")).wide(26).tall(24),
    ])
    .gap(6)
}

/// How far each scrolled part has moved. It lives as long as the game does.
#[derive(Default, Clone, Debug)]
pub struct Rolls {
    at: std::collections::BTreeMap<String, i32>,
    /// How large each window has been since it opened, and which were there in this frame.
    sizes: std::collections::BTreeMap<String, ((i32, i32), bool)>,
    /// The parts of the last frame that can move.
    pub seen: Vec<Roll>,
    held: Option<usize>,
}
#[derive(Clone, Debug)]
pub struct Roll {
    pub key: String,
    pub r: Rect,
    /// How far down it can go.
    pub most: i32,
}
/// The width that a scroll bar takes on the right.
pub const TRACK: i32 = 16;

impl Rolls {
    /// Forget what the last frame showed; where things stood is kept.
    pub fn fresh(&self) -> Rolls {
        // One that was closed may open in another size.
        let open = self.sizes.iter().filter(|s| s.1.1);
        let sizes = open.map(|(k, s)| (k.clone(), (s.0, false))).collect();
        Rolls { at: self.at.clone(), sizes, seen: vec![], held: self.held }
    }
    /// What is open does not shrink: it only grows if there is more to show. Give what
    /// it needs now, and get what it keeps.
    pub fn keep(&mut self, key: &str, now: (i32, i32)) -> (i32, i32) {
        let old = self.sizes.get(key).map_or(now, |s| s.0);
        let size = (now.0.max(old.0), now.1.max(old.1));
        self.sizes.insert(key.into(), (size, true));
        size
    }
    /// True from the first time that `now` is, for as long as this goes on being asked:
    /// what has once been listed stays in the list.
    pub fn once(&mut self, key: &str, now: bool) -> bool {
        let yes = now || self.sizes.contains_key(key);
        if yes {
            self.keep(key, (0, 0));
        }
        yes
    }
    pub fn at(&self, key: &str) -> i32 {
        self.at.get(key).copied().unwrap_or(0)
    }
    /// Move the part under this point by so many units. False if there is none.
    pub fn wheel(&mut self, at: (i32, i32), by: i32) -> bool {
        let Some(s) = self.seen.iter().rev().find(|s| s.r.has(at.0, at.1)) else { return false };
        let now = self.at.get(&s.key).copied().unwrap_or(0).min(s.most);
        self.at.insert(s.key.clone(), (now + by).clamp(0, s.most));
        true
    }
    /// Take hold of a scroll bar. False if there is none here.
    pub fn grab(&mut self, at: (i32, i32)) -> bool {
        self.held = self.seen.iter().rposition(|s| s.r.has(at.0, at.1) && at.0 >= s.r.x + s.r.w - TRACK);
        self.drag(at)
    }
    pub fn drag(&mut self, at: (i32, i32)) -> bool {
        let Some(s) = self.held.and_then(|i| self.seen.get(i)) else { return false };
        // The middle of the thumb follows the pointer.
        let thumb = thumb(s.r.h, s.most);
        let to = (at.1 - s.r.y - thumb / 2) * s.most / (s.r.h - thumb).max(1);
        self.at.insert(s.key.clone(), to.clamp(0, s.most));
        true
    }
    /// Let go. True if something was held.
    pub fn drop(&mut self) -> bool {
        self.held.take().is_some()
    }
}
fn thumb(high: i32, most: i32) -> i32 {
    (high * high / (high + most)).max(24)
}

/// Give away or take back room so that widths fill `room`. Each entry is what a
/// part takes now, the least it can do with, and its share of what is left.
fn fit(parts: &[(i32, i32, i32)], room: i32) -> Vec<i32> {
    let mut out: Vec<i32> = parts.iter().map(|p| p.0).collect();
    let left = room - out.iter().sum::<i32>();
    let share = |weights: Vec<i32>, all: i32| -> Vec<i32> {
        // Exact: rounding never loses a unit.
        let sum = weights.iter().map(|w| *w as i64).sum::<i64>().max(1);
        let (mut seen, mut given) = (0i64, 0);
        weights
            .iter()
            .map(|w| {
                seen += *w as i64;
                let to = (all as i64 * seen / sum) as i32;
                to - std::mem::replace(&mut given, to)
            })
            .collect()
    };
    if left > 0 {
        let extra = share(parts.iter().map(|p| p.2).collect(), left);
        out.iter_mut().zip(extra).for_each(|(o, e)| *o += e);
    } else if left < 0 {
        let slack: Vec<i32> = parts.iter().map(|p| (p.0 - p.1).max(0)).collect();
        let cut = share(slack.clone(), (-left).min(slack.iter().sum()));
        out.iter_mut().zip(cut).for_each(|(o, c)| *o -= c);
        let over = out.iter().sum::<i32>() - room;
        if over > 0 {
            // Even the least is too much: everyone gives in proportion.
            let cut = share(out.clone(), over);
            out.iter_mut().zip(cut).for_each(|(o, c)| *o = (*o - c).max(0));
        }
    }
    out
}

impl<'a, A: Clone + Default + PartialEq + 'a> Node<'a, A> {
    // The least room for a paragraph beside something else.
    const NARROW: i32 = 150;

    fn natural(&self, p: &Painter) -> i32 {
        let of = |v: &[Node<'a, A>]| v.iter().map(|n| n.wish(p)).max().unwrap_or(0);
        let inner = match &self.kind {
            Kind::Line(s, _, t) => p.width(*s, t).max(p.width(*s, &self.room)),
            Kind::Words(s, _, t) => tr(t).split('\n').map(|l| p.width(*s, l)).max().unwrap_or(0),
            Kind::Button(c) => (p.width(Style::Bold, &c.label) + 28).max(58),
            Kind::Mark(c) if !c.label.is_empty() => p.width(Style::Bold, &c.label) + 46,
            Kind::Mark(_) => 38,
            Kind::Row(v) => {
                v.iter().map(|n| n.wish(p) + self.gap).sum::<i32>() - self.gap.min(v.len() as i32 * self.gap)
            }
            Kind::Col(v) => of(v),
            Kind::Grid(v, n) => {
                let n = (*n).min(v.len().max(1)) as i32;
                of(v) * n + self.gap * (n - 1)
            }
            Kind::Table(..) => self.columns(p).iter().map(|c| c.0 + self.gap).sum::<i32>() - self.gap,
            Kind::Scroll(c, _) => c.wish(p) + TRACK,
            Kind::Sign(_) | Kind::Slot(_) | Kind::Picture(..) | Kind::Bar(..) | Kind::Space | Kind::Paint(_) => 0,
        };
        inner.max(0)
    }
    /// The width it would like.
    pub fn wish(&self, p: &Painter) -> i32 {
        (self.natural(p) + 2 * self.pad.0).max(self.wide).min(self.most)
    }
    /// The least width that shows all of it.
    pub fn least(&self, p: &Painter) -> i32 {
        let of = |v: &[Node<'a, A>]| v.iter().map(|n| n.least(p)).max().unwrap_or(0);
        let inner = match &self.kind {
            Kind::Line(Style::Body | Style::Bold, _, t) => {
                p.width(Style::Small, t).max(p.width(Style::Small, &self.room))
            }
            Kind::Words(s, _, t) => {
                let longest = tr(t).split([' ', '\n']).map(|w| p.width(*s, w)).max().unwrap_or(0);
                longest.max(self.natural(p).min(Self::NARROW))
            }
            Kind::Button(c) => p.width(Style::Small, &c.label) + 14,
            Kind::Mark(c) if !c.label.is_empty() => p.width(Style::Small, &c.label) + 42,
            Kind::Row(v) if self.whole => v.iter().map(|n| n.least(p) + self.gap).sum::<i32>() - self.gap,
            Kind::Row(v) | Kind::Col(v) | Kind::Grid(v, _) => of(v),
            Kind::Table(..) => self.columns(p).iter().map(|c| c.1 + self.gap).sum::<i32>() - self.gap,
            Kind::Scroll(c, _) => c.least(p) + TRACK,
            _ => self.natural(p),
        };
        let fixed = !matches!(self.kind, Kind::Row(_) | Kind::Col(_) | Kind::Line(..) | Kind::Button(_));
        (inner.max(0) + 2 * self.pad.0).max(if fixed { self.wide } else { 0 })
    }

    /// Natural width, least width and share of each column of a table.
    fn columns(&self, p: &Painter) -> Vec<(i32, i32, i32)> {
        let Kind::Table(rows, _) = &self.kind else { return vec![] };
        let mut out: Vec<(i32, i32, i32)> = vec![];
        for cells in rows.iter().filter_map(|r| if let Kind::Row(c) = &r.kind { Some(c) } else { None }) {
            out.resize(out.len().max(cells.len()), (0, 0, 0));
            for (o, c) in out.iter_mut().zip(cells) {
                let least = c.least(p);
                *o = (o.0.max(c.wish(p)), o.1.max(least), o.2.max(c.grow));
            }
        }
        out
    }
    fn table_widths(&self, p: &Painter, w: i32) -> Vec<i32> {
        let mut parts = self.columns(p);
        let gaps = self.gap * (parts.len() as i32 - 1).max(0);
        if parts.iter().map(|c| c.0).sum::<i32>() + gaps > w {
            // Paragraphs give way before anything else does.
            parts.iter_mut().filter(|c| c.2 > 0).for_each(|c| c.0 = c.1);
        }
        fit(&parts, w - gaps)
    }
    /// The parts of a row, line by line, with their widths.
    fn lines(&self, p: &Painter, w: i32) -> Vec<Vec<(usize, i32)>> {
        let Kind::Row(items) = &self.kind else { return vec![] };
        let parts: Vec<(i32, i32, i32)> = items
            .iter()
            .map(|n| {
                let least = n.least(p);
                (if n.grow > 0 { least } else { n.wish(p) }, least, n.grow)
            })
            .collect();
        let mut lines: Vec<std::ops::Range<usize>> = vec![];
        let (mut from, mut used) = (0, 0);
        for (i, q) in parts.iter().enumerate() {
            if i > from && used + self.gap + q.0 > w {
                lines.push(from..i);
                (from, used) = (i, 0);
            }
            used += q.0 + if i > from { self.gap } else { 0 };
        }
        lines.push(from..parts.len());
        let width = |l: std::ops::Range<usize>| {
            let room = w - self.gap * (l.len() as i32 - 1).max(0);
            l.clone().zip(fit(&parts[l], room)).collect()
        };
        lines.into_iter().map(width).collect()
    }
    /// How many columns fit, and how wide each is.
    fn cells(&self, p: &Painter, w: i32) -> (usize, i32) {
        let Kind::Grid(items, most) = &self.kind else { return (1, w) };
        let most = (*most).min(items.len().max(1)) as i32;
        let fill = self.grow > 0;
        let of = |f: &dyn Fn(&Node<'a, A>) -> i32| items.iter().map(f).max().unwrap_or(0);
        let (wish, least) = (of(&|n| n.wish(p)), of(&|n| n.least(p)));
        let room = |n: i32| (w - self.gap * (n - 1)) / n;
        let n = (1..=most).rev().find(|n| room(*n) >= least).unwrap_or(1);
        (n as usize, if fill { room(n) } else { room(n).min(wish) })
    }

    /// Its height when it is this wide.
    pub fn high(&self, p: &Painter, w: i32) -> i32 {
        let w = w - 2 * self.pad.0;
        let stack = |h: &mut dyn Iterator<Item = i32>, gap: i32| h.fold(-gap, |a, b| a + b + gap).max(0);
        let inner = match &self.kind {
            Kind::Line(s, ..) => s.line(),
            Kind::Words(s, _, t) if t.is_empty() => 0,
            Kind::Words(s, _, t) => p.wrap(*s, w, t).len() as i32 * s.line(),
            Kind::Row(v) => stack(
                &mut self.lines(p, w).iter().map(|l| l.iter().map(|(i, w)| v[*i].high(p, *w)).max().unwrap_or(0)),
                4,
            ),
            Kind::Col(v) => stack(&mut v.iter().map(|n| n.high(p, w)), self.gap),
            Kind::Grid(v, _) => {
                let (n, cw) = self.cells(p, w);
                stack(&mut v.chunks(n).map(|c| c.iter().map(|n| n.high(p, cw)).max().unwrap_or(0)), self.gap.min(8))
            }
            Kind::Table(rows, _) => {
                let cols = self.table_widths(p, w);
                rows.iter().map(|r| r.high_in(p, w, &cols)).sum()
            }
            Kind::Scroll(c, _) => c.high(p, w),
            _ => 0,
        };
        (inner + 2 * self.pad.1).max(self.tall)
    }
    /// The height of one row of a table with these columns.
    fn high_in(&self, p: &Painter, w: i32, cols: &[i32]) -> i32 {
        let Kind::Row(cells) = &self.kind else { return self.high(p, w) };
        let h = cells.iter().zip(cols).map(|(c, w)| c.high(p, *w)).max().unwrap_or(0);
        (h + 2 * self.pad.1).max(self.tall)
    }

    /// Draw it in this box, and note what can be pressed.
    pub fn put(&self, pen: &mut Pen<A>, r: Rect) {
        self.under(pen, r);
        let q = rect(r.x + self.pad.0, r.y + self.pad.1, r.w - 2 * self.pad.0, r.h - 2 * self.pad.1);
        let mid = |wide: i32| match self.side {
            Side::Left => q.x,
            Side::Mid => q.x + (q.w - wide) / 2,
            Side::Right => q.x + q.w - wide,
        };
        match &self.kind {
            Kind::Line(style, c, text) => {
                let smaller = matches!(style, Style::Body | Style::Bold) && pen.p.width(*style, text) > q.w;
                let style = if smaller { Style::Small } else { *style };
                let y = q.y + (q.h - style.line()) / 2;
                let wide = pen.p.width(style, text);
                if wide <= q.w {
                    return pen.p.text(style, mid(wide), y, *c, text);
                }
                let mut t = tr(text).into_owned();
                while !t.is_empty() && pen.p.width(style, &format!("{t}…")) > q.w {
                    t.pop();
                }
                pen.p.audit().into_iter().for_each(|a| a.cut.push(text.clone()));
                pen.p.text(style, q.x, y, *c, &format!("{t}…"));
                if !pen.hits.iter().any(|h| h.r.has(q.x, q.y) && h.act != A::default()) {
                    pen.tip(q, text);
                }
            }
            Kind::Words(style, c, text) if !text.is_empty() => {
                for (i, l) in pen.p.wrap(*style, q.w, text).iter().enumerate() {
                    let x = mid(pen.p.width(*style, l));
                    pen.p.text(*style, x, q.y + i as i32 * style.line(), *c, l);
                }
            }
            Kind::Button(c) => pen.button(q, &c.label, c.act.clone(), &c.key, &c.tip, c.on, c.able),
            Kind::Sign(c) => pen.sign(q, &c.picture, c.act(), &c.key, &c.tip, c.on),
            Kind::Mark(c) => pen.mark(q, &c.picture, &c.label, c.act(), &c.key, &c.tip, c.on),
            Kind::Slot(c) => pen.slot(q, &c.picture, c.act(), &c.key, &c.tip, c.on),
            Kind::Picture(name, tint) => pen.p.image(name, mid(self.wide - 2 * self.pad.0), q.y, *tint),
            Kind::Bar(n, c, goal) => {
                pen.bar(q, *n, *c);
                if let Some(g) = goal {
                    pen.p.fill(rect(q.x + q.w * g / 100, q.y - 3, 2, q.h + 6), INK);
                }
            }
            Kind::Row(v) => {
                let mut y = q.y;
                let lines = self.lines(&pen.p, q.w);
                let one = lines.len() == 1;
                for l in lines {
                    let high = l.iter().map(|(i, w)| v[*i].high(&pen.p, *w)).max().unwrap_or(0);
                    // A single line lies in the middle of the box it was given.
                    let high = if one { high.max(q.h) } else { high };
                    let mut x = q.x;
                    for (i, w) in l {
                        v[i].put_in(pen, rect(x, y, w, high), !self.top);
                        x += w + self.gap;
                    }
                    y += high + 4;
                }
            }
            Kind::Col(v) => {
                let mut y = q.y;
                for n in v {
                    let h = n.high(&pen.p, q.w);
                    n.put(pen, rect(q.x, y, q.w, h));
                    y += h + self.gap;
                }
            }
            Kind::Grid(v, _) => {
                let (n, w) = self.cells(&pen.p, q.w);
                let mut y = q.y;
                for line in v.chunks(n) {
                    // Cards side by side are equally high.
                    let high = line.iter().map(|c| c.high(&pen.p, w)).max().unwrap_or(0);
                    for (i, c) in line.iter().enumerate() {
                        let h = if c.face.is_some() { high } else { c.high(&pen.p, w) };
                        c.put(pen, rect(q.x + i as i32 * (w + self.gap), y, w, h));
                    }
                    y += high + self.gap.min(8);
                }
            }
            Kind::Table(rows, striped) => {
                let cols = self.table_widths(&pen.p, q.w);
                let mut y = q.y;
                for (n, row) in rows.iter().enumerate() {
                    let r = rect(q.x, y, q.w, row.high_in(&pen.p, q.w, &cols));
                    y += r.h;
                    let Kind::Row(cells) = &row.kind else {
                        row.put(pen, r);
                        continue;
                    };
                    if *striped && n % 2 == 1 {
                        pen.p.fill(rect(r.x - 4, r.y, r.w + 8, r.h), [180, 130, 60, 26]);
                    }
                    row.under(pen, r);
                    let mut x = r.x;
                    for (c, w) in cells.iter().zip(&cols) {
                        c.put_in(pen, rect(x, r.y + row.pad.1, *w, r.h - 2 * row.pad.1), !row.top);
                        x += w + self.gap;
                    }
                }
            }
            Kind::Scroll(child, key) => {
                let all = child.high(&pen.p, q.w);
                if all <= q.h {
                    return child.put(pen, rect(q.x, q.y, q.w, all));
                }
                let w = q.w - TRACK;
                let all = child.high(&pen.p, w);
                let most = (all - q.h).max(1);
                let at = pen.rolls.at(key).clamp(0, most);
                pen.rolls.seen.push(Roll { key: key.clone(), r: q, most });
                pen.within(q, |pen| child.put(pen, rect(q.x, q.y - at, w, all)));
                let track = rect(q.x + q.w - 9, q.y, 9, q.h);
                pen.p.fill(track, [92, 62, 36, 70]);
                let high = thumb(q.h, most);
                let t = rect(track.x, q.y + (q.h - high) * at / most, 9, high);
                pen.p.fill(t, [150, 104, 52, 255]);
                pen.p.outline(t, [92, 58, 30, 255]);
                pen.block(rect(q.x + q.w - TRACK, q.y, TRACK, q.h));
            }
            Kind::Space | Kind::Words(..) => {}
            Kind::Paint(f) => f(pen, q),
        }
    }
    /// Draw it in a box that may be higher than it is.
    fn put_in(&self, pen: &mut Pen<A>, r: Rect, mid: bool) {
        // Lines find their own middle; pictures with an edge keep their height.
        let h = self.high(&pen.p, r.w).min(r.h);
        let y = if mid { r.y + (r.h - h) / 2 } else { r.y };
        self.put(pen, rect(r.x, y, r.w, h));
    }
    /// Its frame, its light under the pointer, and what pressing it does.
    fn under(&self, pen: &mut Pen<A>, r: Rect) {
        let over = self.lit && pen.over(r);
        if let Some(f) = self.face {
            pen.p.frame(if over && f == "slot" { "slot_on" } else { f }, r);
        } else if over {
            pen.p.fill(rect(r.x - 6, r.y, r.w + 12, r.h), [200, 150, 60, 70]);
        }
        if let Some((act, key, tip)) = &self.press {
            pen.hit(r, act.clone(), key, tip);
        }
    }
}

/// How a node is set apart from the others of its kind.
impl<'a, A> Node<'a, A> {
    pub fn gap(mut self, n: i32) -> Self {
        self.gap = n;
        self
    }
    /// Take this share of the room that is left. A grid fills its width.
    pub fn grow(mut self, n: i32) -> Self {
        self.grow = n;
        self
    }
    pub fn mid(mut self) -> Self {
        self.side = Side::Mid;
        self
    }
    pub fn right(mut self) -> Self {
        self.side = Side::Right;
        self
    }
    /// The parts of a row begin at one height, in place of sharing a middle.
    pub fn top(mut self) -> Self {
        self.top = true;
        self
    }
    /// The parts of a row stay beside each other: it asks for room for all of them.
    pub fn whole(mut self) -> Self {
        self.whole = true;
        self
    }
    /// At least this wide, if there is room.
    pub fn wide(mut self, n: i32) -> Self {
        self.wide = n;
        self
    }
    /// It does not wish to be wider than this, however long its text.
    pub fn most(mut self, n: i32) -> Self {
        self.most = n;
        self
    }
    /// Keep room for these words, so that its neighbours stay where they are.
    pub fn room(mut self, words: impl Into<String>) -> Self {
        self.room = words.into();
        self
    }
    pub fn tall(mut self, n: i32) -> Self {
        self.tall = n;
        self
    }
    pub fn pad(mut self, x: i32, y: i32) -> Self {
        self.pad = (x, y);
        self
    }
    /// Lie on a frame of the atlas, such as `slot`.
    pub fn face(mut self, name: &'static str) -> Self {
        self.face = Some(name);
        self
    }
    /// The whole of it can be pressed, and lights up under the pointer.
    pub fn press(mut self, act: A, key: impl Into<String>, tip: impl Into<String>) -> Self {
        self.press = Some((act, key.into(), tip.into()));
        self.lit = true;
        self
    }
    /// It does not light up under the pointer.
    pub fn still(mut self) -> Self {
        self.lit = false;
        self
    }
    /// Every second row of a table is a little darker.
    pub fn striped(mut self) -> Self {
        if let Kind::Table(_, s) = &mut self.kind {
            *s = true;
        }
        self
    }
    fn control(&mut self) -> Option<&mut Control<A>> {
        match &mut self.kind {
            Kind::Button(c) | Kind::Sign(c) | Kind::Mark(c) | Kind::Slot(c) => Some(c),
            _ => None,
        }
    }
    /// Words that appear when the pointer rests on it.
    pub fn tip(mut self, tip: impl Into<String>) -> Self
    where
        A: Default,
    {
        let tip = tip.into();
        match self.control() {
            Some(c) => c.tip = tip,
            None => self.press = Some((A::default(), String::new(), tip)),
        }
        self
    }
    /// This is the choice in force.
    pub fn on(mut self, on: bool) -> Self {
        self.control().into_iter().for_each(|c| c.on = on);
        self
    }
    /// Whether it can be used now.
    pub fn able(mut self, able: bool) -> Self {
        self.control().into_iter().for_each(|c| c.able = able);
        self
    }
    pub fn tint(mut self, c: Rgba) -> Self {
        if let Kind::Picture(_, t) = &mut self.kind {
            *t = c;
        }
        self
    }
    /// A line on a bar that has to be reached.
    pub fn goal(mut self, at: i32) -> Self {
        if let Kind::Bar(_, _, g) = &mut self.kind {
            *g = Some(at);
        }
        self
    }
}

/// A paper in the middle of an area: a title, a body that scrolls if it has to,
/// and a row of buttons at the foot.
pub struct Sheet<'a, A> {
    pub title: String,
    /// It grows wider if its parts need more, and never leaves the area.
    pub wide: i32,
    /// The least height, for pages that should not jump about.
    pub tall: i32,
    pub body: Node<'a, A>,
    pub foot: Vec<Node<'a, A>>,
}
impl<'a, A: Clone + Default + PartialEq + 'a> Sheet<'a, A> {
    const EDGE: i32 = 28;
    const HEAD: i32 = 62;
    pub fn put(self, pen: &mut Pen<A>, area: Rect) -> Rect {
        let side = 2 * Self::EDGE;
        let foot = if self.foot.is_empty() { None } else { Some(row(self.foot)) };
        let need = foot.as_ref().map_or(0, |f| f.wish(&pen.p)).max(self.body.least(&pen.p));
        let most = area.w - 8;
        let mut w = self.wide.max(need + side).min(most);
        while pen.low && w < most && self.body.high(&pen.p, w - side) + Self::HEAD + 70 > area.h - 24 {
            w = (w + 40).min(most);
        }
        w = pen.rolls.keep(&format!("{}:wide", self.title), (w, 0)).0.min(most);
        let foot_high = foot.as_ref().map_or(0, |f| f.high(&pen.p, w - side) + 14);
        let around = Self::HEAD + foot_high + 22;
        let h = (self.body.high(&pen.p, w - side) + around).max(self.tall);
        let h = pen.rolls.keep(&self.title, (0, h)).1.min(area.h - 24);
        // The winged sun rises above the edge.
        let r = rect(area.x + (area.w - w) / 2, area.y + (area.h - h) / 2 + 4, w, h);
        pen.panel(r, &self.title);
        let x = r.x + Self::EDGE;
        scroll(self.title, self.body).put(pen, rect(x, r.y + Self::HEAD, w - side, h - around));
        if let Some(f) = foot {
            f.put(pen, rect(x, r.y + h - 8 - foot_high, w - side, foot_high - 14));
        }
        r
    }
}
