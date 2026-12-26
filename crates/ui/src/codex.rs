//! The codex: a list of its leaves, and one leaf laid open.
use crate::advisors::head;
use crate::diorama::Diorama;
use crate::*;
use data::codex::{Leaf, Part};
use scene::*;
use sim::{Category, TileMap};
use words::tr;
mod facts;

const PARTS: [(Part, &str); 6] = [
    (Part::Building, "Buildings"),
    (Part::Rule, "How it works"),
    (Part::People, "The people"),
    (Part::Mission, "The missions"),
    (Part::City, "The city"),
    (Part::God, "The gods"),
];
/// How large the picture of a leaf is.
const PLATE: (i32, i32) = (340, 240);

/// What lies open.
#[derive(Default)]
pub struct Reader {
    pub(crate) part: Part,
    /// Which buildings are listed.
    pub(crate) shelf: Option<Category>,
    /// The leaf, by its id. None is the list of the part.
    pub open: Option<String>,
    /// The land of a mission.
    pub(crate) plate: Option<TileMap>,
    /// The living picture of the leaf.
    pub(crate) scene: Option<Diorama>,
    /// The leaves that led to this one.
    pub(crate) trail: Vec<String>,
    /// The leaf was opened from the list, and closes to it.
    pub(crate) listed: bool,
}

impl Reader {
    /// One leaf back, or to the list. False if there is nothing to go back to.
    pub(crate) fn back(&mut self) -> Option<Option<String>> {
        let before = self.trail.pop();
        if before.is_some() {
            return Some(before);
        }
        (self.listed && self.open.take().is_some()).then_some(None)
    }
}

impl Game {
    /// A leaf's own title, or the name of its mission or building.
    fn leaf_title<'a>(&'a self, l: &'a Leaf) -> &'a str {
        match l.part {
            Part::Mission => self.pack.scenarios.iter().find(|s| s.id == l.id).map_or("", |s| &s.name),
            Part::Building => self.defs.find(&l.id).map_or("", |i| &self.defs.buildings[i].name),
            _ => &l.title,
        }
    }
    pub(crate) fn read(&mut self, id: &str) {
        let Some(l) = self.pack.codex.leaf(id) else { return };
        (self.codex.part, self.codex.open) = (l.part, Some(id.into()));
        if let Some(i) = self.defs.find(id) {
            self.codex.shelf = Some(self.defs.buildings[i].category);
        }
        self.codex.plate = if l.part == Part::Mission { self.pack.map(id).ok() } else { None };
        self.codex.scene = self.scene_of(l).and_then(|s| s.ok());
        self.dialog = Some(Dialog::Codex);
    }
    /// The scene of a leaf: its own, or the first building it speaks of. None if it
    /// speaks of none.
    pub fn scene_of(&self, l: &Leaf) -> Option<Result<Diorama, String>> {
        let first = if l.part == Part::Building { Some(&l.id) } else { l.about.first() };
        let lines = match first {
            _ if !l.scene.is_empty() => l.scene.clone(),
            Some(b) => vec![["of", b].join(" ")],
            None => return None,
        };
        let mut rules = self.pack.scenarios.first()?.clone();
        (rules.buildings, rules.foods) = (vec![], vec![]);
        Some(Diorama::new(&self.defs, rules, &lines))
    }

    pub(crate) fn draw_codex(&self, pen: &mut Pen) {
        let all = self.whole();
        let back = button("Back", Act::Back, "dialog:back").wide(140).tall(34);
        let Some(l) = self.codex.open.as_deref().and_then(|id| self.pack.codex.leaf(id)) else {
            let sheet =
                Sheet { title: "Codex".into(), wide: 860, tall: 600, body: self.contents(&pen.p), foot: vec![back] };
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
        let def = self.defs.find(&l.id).filter(|_| l.part == Part::Building).map(|i| &self.defs.buildings[i]);
        let mut side = vec![];
        if let Some(m) = &self.codex.plate {
            let land =
                |pen: &mut Pen, r: Rect| self.draw_land(pen, rect(r.x + 6, r.y + 6, r.w - 12, r.h - 12), m, |_| None);
            side.push(paint(PLATE.0, PLATE.0 / 2, land));
        }
        if let Some(d) = &self.codex.scene {
            side.push(paint(PLATE.0, PLATE.1, |pen, r| d.draw(pen, &self.defs, r, self.time)));
        }
        side.extend(def.map(|d| facts::table_of(&self.defs, d)));
        let mut text = vec![];
        if l.part == Part::God {
            // Beside the portrait of the god.
            let stele = picture(format!("ornament/{}", l.id), 108, 138);
            text.push(row(vec![stele, words(Style::Body, INK, &l.known)]).gap(16).top());
        } else {
            text.extend(def.map(|d| words(Style::Bold, FADED, &d.text)));
            text.extend(tr(&l.known).split("\n").map(|t| words(Style::Body, INK, t)));
        }
        if !l.ours.is_empty() {
            text.push(col(vec![head("What we made up"), words(Style::Body, INK, &l.ours)]).gap(0));
        }
        let more: Vec<_> =
            if def.is_some() { self.pack.codex.about(&l.id).map(|o| self.link(o)).collect() } else { vec![] };
        if !more.is_empty() {
            text.push(col(vec![head("Read more"), grid(2, more).gap(6).grow(1)]).gap(4));
        }
        if !l.about.is_empty() {
            let icon = |b: &String| {
                let name = self.defs.find(b).map_or("", |i| self.defs.buildings[i].name.as_str());
                picture(format!("icon/{b}"), 44, 44).press(Act::Follow(b.clone()), format!("about:{b}"), tr(name))
            };
            let icons = l.about.iter().map(icon).chain([spring()]).collect();
            text.push(col(vec![head("Buildings"), row(icons).gap(8)]).gap(4));
        }
        let body = row(vec![col(side).gap(10).wide(PLATE.0), col(text).gap(10).grow(1)]).gap(24).top();
        Sheet { title: self.leaf_title(l).into(), wide: 900, tall: 420, body, foot }.put(pen, all);
    }
    /// A button to another leaf, from which one comes back here.
    fn link<'a>(&'a self, l: &'a Leaf) -> Node<'a> {
        button(self.leaf_title(l), Act::Follow(l.id.clone()), format!("see:{}", l.id)).tall(30)
    }

    fn contents<'a>(&'a self, p: &Painter) -> Node<'a> {
        let tabs = PARTS.iter().map(|(part, name)| {
            button(*name, Act::Codex(*part), format!("codex:{part:?}").to_lowercase()).on(self.codex.part == *part)
        });
        let high = if self.low() { 28 } else { 34 };
        let one =
            |l: &'a Leaf| button(self.leaf_title(l), Act::Read(l.id.clone()), format!("leaf:{}", l.id)).tall(high);
        let mut parts = vec![grid(3, tabs.collect()).gap(6).grow(1), space(0, 4)];
        // As many beside each other as their names allow.
        let shelf = |v: Vec<Node<'a>>| {
            let widest = v.iter().map(|n| n.wish(p)).max().unwrap_or(1);
            grid((800 / (widest + 6)).clamp(1, 4) as usize, v).gap(6).grow(1)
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
        } else if self.codex.part == Part::Building {
            parts.push(self.shelves());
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

    /// The kinds of buildings, and those of the kind that is chosen.
    fn shelves(&self) -> Node<'_> {
        let chosen = self.codex.shelf.unwrap_or(Category::Housing);
        let high = if self.low() { 30 } else { 34 };
        let kind = |c: &Category| {
            button(c.label(), Act::Volume(*c), format!("volume:{c:?}").to_lowercase()).on(*c == chosen).tall(high)
        };
        let one = |d: &'_ sim::BuildingDef| {
            row(vec![picture(format!("icon/{}", d.id), 44, 44), line(Style::Bold, INK, d.name.as_str()).grow(1)])
                .gap(8)
                .pad(7, 4)
                .face("slot")
                .press(Act::Read(d.id.clone()), format!("leaf:{}", d.id), &d.text)
        };
        let all = self.defs.buildings.iter().filter(|d| d.category == chosen).map(one).collect();
        row(vec![col(Category::ALL.iter().map(kind).collect()).gap(5).wide(250), grid(2, all).gap(6).grow(1)])
            .gap(20)
            .top()
    }
}
