//! The codex: a list of its leaves, and one leaf laid open.
use crate::advisors::head;
use crate::*;
use data::codex::{Leaf, Part};
use scene::*;
use sim::TileMap;
use words::tr;

const PARTS: [(Part, &str); 4] =
    [(Part::People, "The people"), (Part::Mission, "The missions"), (Part::City, "The city"), (Part::God, "The gods")];

/// What lies open.
#[derive(Default)]
pub struct Reader {
    pub(crate) part: Part,
    /// The leaf, by its id. None is the list of the part.
    pub open: Option<String>,
    /// The land of a mission, for its picture.
    pub(crate) plate: Option<TileMap>,
    /// The leaf was opened from the list, and closes to it.
    pub(crate) listed: bool,
}

impl Game {
    /// A leaf's own title, or the name of its mission.
    fn leaf_title<'a>(&'a self, l: &'a Leaf) -> &'a str {
        let mission = || self.pack.scenarios.iter().find(|s| s.id == l.id).map_or("", |s| s.name.as_str());
        if l.title.is_empty() { mission() } else { &l.title }
    }
    pub(crate) fn read(&mut self, id: &str) {
        let Some(l) = self.pack.codex.leaf(id) else { return };
        (self.codex.part, self.codex.open) = (l.part, Some(id.into()));
        self.codex.plate = if l.part == Part::Mission { self.pack.map(id).ok() } else { None };
        self.dialog = Some(Dialog::Codex);
    }

    pub(crate) fn draw_codex(&self, pen: &mut Pen) {
        let all = self.whole();
        let back = button("Back", Act::Back, "dialog:back").wide(140).tall(34);
        let Some(l) = self.codex.open.as_deref().and_then(|id| self.pack.codex.leaf(id)) else {
            let sheet =
                Sheet { title: "Codex".into(), wide: 760, tall: 560, body: self.contents(&pen.p), foot: vec![back] };
            sheet.put(pen, all);
            return;
        };
        let leaves: Vec<&Leaf> = self.pack.codex.0.iter().filter(|o| o.part == l.part).collect();
        let at = leaves.iter().position(|o| o.id == l.id).unwrap_or(0);
        let turn = |to: Option<&&Leaf>, name: &str, key: &str| {
            let act = to.map_or(Act::Nothing, |o| Act::Read(o.id.clone()));
            button(name, act, key).able(to.is_some()).wide(110).tall(34)
        };
        let foot = vec![
            back,
            button("All pages", Act::Codex(l.part), "codex:all").wide(140).tall(34),
            spring(),
            turn(at.checked_sub(1).and_then(|i| leaves.get(i)), "Previous", "codex:less"),
            turn(leaves.get(at + 1), "Next", "codex:more"),
        ];
        let mut text = vec![words(Style::Body, INK, &l.known)];
        if !l.ours.is_empty() {
            text.push(col(vec![head("What we made up"), words(Style::Body, INK, &l.ours)]).gap(0));
        }
        let mut side = vec![paint(260, 220, |pen, r| self.plate_of(pen, r, l))];
        if l.about.len() > 1 {
            let icon = |b: &String| {
                let name = self.pack.defs.find(b).map_or("", |i| self.defs.buildings[i].name.as_str());
                picture(format!("icon/{b}"), 44, 44).tip(tr(name))
            };
            side.push(grid(5, l.about.iter().map(icon).collect()).gap(8));
        }
        let body = row(vec![col(side).gap(10).wide(260), col(text).gap(10).grow(1)]).gap(24).top();
        Sheet { title: self.leaf_title(l).into(), wide: 800, tall: 420, body, foot }.put(pen, all);
    }

    /// The picture of a leaf: the land of a mission, or a building.
    fn plate_of(&self, pen: &mut Pen, r: Rect, l: &Leaf) {
        if let Some(m) = &self.codex.plate {
            return self.draw_land(pen, rect(r.x + 8, r.y + 8, r.w - 16, (r.w - 16) / 2), m, |_| None);
        }
        pen.p.frame("inset", r);
        pen.p.fill(r.inset(6), [134, 142, 84, 255]);
        let zoom = pen.p.scale as usize;
        let assets = pen.p.assets;
        // The last picture of a building shows it finished, full or ripe.
        let of = |b: &String| {
            let names = (0..10).rev().flat_map(|i| [format!("{b}/{i}"), format!("{b}/{i}/0")]);
            names.filter_map(|n| assets.sprite(zoom, &n)).next()
        };
        let found = if l.picture.is_empty() { l.about.first().and_then(of) } else { assets.sprite(zoom, &l.picture) };
        if let Some(s) = found {
            let k = pen.p.scale;
            let (x, y) = ((r.x + r.w / 2) * k - s.w as i32 / 2, (r.y + r.h / 2) * k - s.h as i32 / 2);
            pen.p.list.sprite(s, x - s.ox as i32, y - s.oy as i32, WHITE);
        }
    }

    fn contents<'a>(&'a self, p: &Painter) -> Node<'a> {
        let tabs = PARTS.iter().map(|(part, name)| {
            button(*name, Act::Codex(*part), format!("codex:{part:?}").to_lowercase()).on(self.codex.part == *part)
        });
        let high = if self.low() { 28 } else { 34 };
        let one =
            |l: &'a Leaf| button(self.leaf_title(l), Act::Read(l.id.clone()), format!("leaf:{}", l.id)).tall(high);
        let mut parts = vec![grid(4, tabs.collect()).gap(6).grow(1), space(0, 4)];
        // As many beside each other as their names allow.
        let shelf = |v: Vec<Node<'a>>| {
            let widest = v.iter().map(|n| n.wish(p)).max().unwrap_or(1);
            grid((700 / (widest + 6)).clamp(1, 4) as usize, v).gap(6).grow(1)
        };
        if self.codex.part == Part::Mission {
            let tale = |c: &'a data::campaigns::Campaign| {
                let leaves: Vec<_> = c.sites.iter().filter_map(|s| self.pack.codex.leaf(&s.id)).map(one).collect();
                [head(&c.name), if self.low() { grid(2, leaves).gap(4).grow(1) } else { shelf(leaves) }]
            };
            let all = &self.pack.voyages.campaigns;
            if self.low() {
                // Two campaigns beside each other, or the last ones would be out of sight.
                let half = |c: &'a [data::campaigns::Campaign]| col(c.iter().flat_map(tale).collect()).gap(4).grow(1);
                let (left, right) = all.split_at(all.len().div_ceil(2));
                parts.push(row(vec![half(left), half(right)]).gap(16).top());
            } else {
                parts.extend(all.iter().flat_map(tale));
            }
        } else if matches!(self.codex.part, Part::People | Part::God) {
            // Few enough to say how each begins.
            let mut rows = vec![];
            for l in self.pack.codex.0.iter().filter(|l| l.part == self.codex.part) {
                let text = tr(&l.known);
                let first = text.split_inclusive(". ").take(2).collect::<String>();
                rows.push(row(vec![one(l).wide(260), words(Style::Small, INK, first.trim_end()).grow(1)]).gap(16));
            }
            parts.push(col(rows).gap(8));
        } else {
            parts.push(shelf(self.pack.codex.0.iter().filter(|l| l.part == self.codex.part).map(one).collect()));
        }
        col(parts).gap(6)
    }
}
