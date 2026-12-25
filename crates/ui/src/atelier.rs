//! The map editor: a sidebar of brushes, the land under them, and the list of
//! maps that the player has made. What a brush does is in `data::atelier`.
use crate::advisors::head;
use crate::*;
use data::atelier::{Atelier, Lack, blank, judge};
use scene::*;
use sim::*;
use words::{t, tr};

/// Files with maps of the player's own.
const MAP: &str = ".map";
/// Where a map goes that was open when the program was closed.
const RESCUED: &str = "Unsaved map";
/// Seconds of rest before the land is judged again.
const REST: f32 = 0.25;
pub(crate) const WIDTHS: [i16; 5] = [1, 3, 5, 9, 15];

/// The editor's table: the land and what lies in the hand.
pub struct Bench {
    pub land: Atelier,
    pub name: String,
    pub ground: Ground,
    pub width: i16,
    /// Fill everything of one kind instead of drawing.
    pub pour: bool,
    /// Give new coasts a beach and a shallow edge.
    pub shores: bool,
    pub lacks: Vec<Lack>,
    /// The editions that were judged and saved last.
    judged: Option<u64>,
    saved: u64,
    /// Seconds since the brush last touched the land.
    rest: f32,
    pub(crate) drawing: bool,
}
impl Bench {
    pub fn dirty(&self) -> bool {
        self.land.edition != self.saved
    }
}

/// A map on the player's list.
pub struct OwnMap {
    pub name: String,
    pub text: String,
    /// Its size, if it can be read.
    pub size: Option<(i16, i16)>,
}

fn label(g: Ground) -> (&'static str, &'static str) {
    match g {
        Ground::Deep => ("Deep sea", "Ships and boats sail here"),
        Ground::Shallow => ("Shallows", "Docks and quays stand in them, beside dry land"),
        Ground::Shoal => ("Fish", "Shallow water where fishing boats go"),
        Ground::Sand => ("Beach", "Open ground on which nothing grows"),
        Ground::Grass => ("Grass", "Plain open ground"),
        Ground::Damp => ("Springs", "Damp grass over sweet water. Here wells can be dug"),
        Ground::Fertile => ("Fertile soil", "For farms, vines and olives"),
        Ground::Trees => ("Trees", "Woodcutters fell them"),
        Ground::Clay => ("Clay", "Clay pits are dug here"),
        Ground::Rock => ("Rock", "Nobody crosses it. Quarries are cut into its edge"),
        Ground::Copper => ("Copper", "A vein in the rock, for a copper mine"),
        Ground::Iron => ("Iron", "A vein in the rock, for an iron mine"),
        Ground::Silver => ("Silver", "A vein in the rock, for a silver mine"),
        Ground::Road => ("Road", "A road that is there from the start"),
        Ground::LandEntry => ("Settlers", "Where settlers and caravans come in. A map has one"),
        Ground::SeaEntry => ("Ships", "Where ships come in. A map has one"),
    }
}
/// The ground under a brush's little picture, and what stands on it.
fn look(g: Ground) -> (&'static str, &'static str) {
    match g {
        Ground::Deep => ("sea/0/0", ""),
        Ground::Shallow => ("shallow/0/0", ""),
        Ground::Shoal => ("shallow/0/0", "fish"),
        Ground::Sand => ("ground/sand/0/0", ""),
        Ground::Grass => ("ground/grass/0/0", ""),
        Ground::Damp => ("ground/damp/0/0", ""),
        Ground::Fertile => ("ground/fertile/0/0", ""),
        Ground::Trees => ("ground/grass/0/0", "tree/0"),
        Ground::Clay => ("ground/clay/0/0", ""),
        Ground::Rock => ("ground/stone/0/0", "rock/mid/0"),
        Ground::Copper => ("ground/stone/0/0", "ore/copper/0"),
        Ground::Iron => ("ground/stone/0/0", "ore/ironore/0"),
        Ground::Silver => ("ground/stone/0/0", "ore/silverore/0"),
        Ground::Road => ("ground/grass/0/0", "road/5/0"),
        Ground::LandEntry => ("ground/grass/0/0", "in"),
        Ground::SeaEntry => ("sea/0/0", "in"),
    }
}

impl Game {
    /// Put a map on the table.
    pub(crate) fn edit(&mut self, name: &str, text: &str) {
        let made = TileMap::parse(text).and_then(|m| Atelier::new(&self.pack, m));
        let land = match made {
            Ok(l) => l,
            Err(_) => return self.say("This map cannot be read."),
        };
        let m = &land.world.map;
        self.cam = Camera::at(pos(m.w / 2, m.h / 2), 0);
        let (width, ground) = (5, Ground::Grass);
        let lacks = judge(&self.defs, &land.world);
        self.bench = Some(Bench {
            name: name.into(),
            ground,
            width,
            pour: false,
            shores: true,
            lacks,
            judged: Some(land.edition),
            saved: land.edition,
            rest: 0.0,
            drawing: false,
            land,
        });
        self.world = None;
        self.clear_table();
        self.screen = Screen::Atelier;
    }
    pub(crate) fn list_maps(&mut self) {
        let own = |n: String| {
            let text = String::from_utf8(self.host.read(&n)?).unwrap_or_default();
            let size = TileMap::parse(&text).ok().filter(|m| data::atelier::fits(m).is_ok()).map(|m| (m.w, m.h));
            Some(OwnMap { name: n.strip_suffix(MAP)?.into(), text, size })
        };
        self.maps = self.host.list().into_iter().filter(|n| n.ends_with(MAP)).filter_map(own).collect();
    }
    pub(crate) fn own_map(&self, name: &str) -> Option<&OwnMap> {
        self.maps.iter().find(|m| m.name == name)
    }
    pub(crate) fn delete_map(&mut self, name: &str) {
        if self.certain(name, "Press again to delete this map.") {
            self.host.delete(&format!("{name}{MAP}"));
            self.list_maps();
        }
    }
    /// Save the map on the table under the name in the field.
    pub(crate) fn keep_map(&mut self) {
        let name = self.text.trim().to_string();
        let Some(b) = &self.bench else { return };
        let other = name != b.name && self.host.read(&format!("{name}{MAP}")).is_some();
        if name.is_empty() {
            return self.say("Give it a name first.");
        }
        if other && !self.certain(&name, "There is a map of that name. Press again to replace it.") {
            return;
        }
        let Some(b) = &mut self.bench else { return };
        let text = format!("# {name}\n{}", b.land.text());
        match self.host.write(&format!("{name}{MAP}"), text.as_bytes()) {
            Ok(()) => {
                (b.saved, b.name) = (b.land.edition, name.clone());
                self.dialog = None;
                self.say(t!("Saved as “{name}”.", name));
            }
            Err(e) => self.say(t!("Could not save: {e}", e)),
        }
    }
    /// Keep a map that was not saved when the program closes.
    pub(crate) fn rescue_map(&mut self) {
        if let Some(b) = self.bench.as_ref().filter(|b| b.dirty()) {
            let _ = self.host.write(&format!("{RESCUED}{MAP}"), b.land.text().as_bytes());
        }
    }
    /// To the choice of silver and neighbours, with this map on the table there.
    pub(crate) fn play_bench(&mut self) {
        let Some(b) = &self.bench else { return };
        if let Some(l) = judge(&self.defs, &b.land.world).into_iter().find(|l| l.grave()) {
            return self.say(l.text());
        }
        if b.dirty() || b.name.is_empty() {
            self.act(Act::Dialog(Dialog::KeepMap));
            return self.say("Save the map first.");
        }
        let own = (b.name.clone(), b.land.text());
        self.bench = None;
        self.choose_own(own);
    }
    pub(crate) fn choose_own(&mut self, own: (String, String)) {
        (self.free.map, self.free.own) = (TileMap::parse(&own.1).ok(), Some(own));
        self.screen = Screen::Free;
    }
    pub(crate) fn leave_bench(&mut self) {
        let new = self.bench.as_ref().is_some_and(Bench::dirty);
        if new && !self.certain("leave", "Not saved. Press again to leave anyway.") {
            return;
        }
        self.bench = None;
        self.clear_table();
        self.list_maps();
        self.screen = Screen::Maps;
    }

    /// Touch the land under the pointer.
    pub(crate) fn paint(&mut self) {
        let Some(at) = self.tile() else { return };
        let Some(b) = &mut self.bench else { return };
        if b.pour {
            if !std::mem::replace(&mut b.drawing, true) {
                b.land.pour(at, b.ground);
            }
        } else {
            b.drawing = true;
            b.land.stroke(at, b.ground, b.width);
        }
        b.rest = 0.0;
    }
    pub(crate) fn lift(&mut self) {
        if let Some(b) = &mut self.bench
            && std::mem::take(&mut b.drawing)
        {
            b.land.lift(b.shores);
            self.cues.push(Cue::Road);
        }
    }
    pub(crate) fn turn(&mut self, back: bool) {
        let Some(b) = &mut self.bench else { return };
        b.rest = 0.0;
        if !(if back { b.land.undo() } else { b.land.redo() }) {
            self.cues.push(Cue::Deny);
        }
    }
    /// The next wider or narrower brush.
    pub(crate) fn widen(&mut self, by: i32) {
        let Some(b) = &mut self.bench else { return };
        let i = WIDTHS.iter().position(|w| *w == b.width).unwrap_or(0) as i32;
        (b.width, b.pour) = (WIDTHS[(i + by).clamp(0, WIDTHS.len() as i32 - 1) as usize], false);
    }
    pub(crate) fn update_bench(&mut self, dt: f32) {
        if self.ptr.down && self.bench.as_ref().is_some_and(|b| b.drawing && !b.pour) {
            // The view may move under a pointer that rests.
            self.paint();
        }
        let Some(b) = &mut self.bench else { return };
        b.rest += dt;
        if b.rest > REST && !b.drawing && b.judged != Some(b.land.edition) {
            b.judged = Some(b.land.edition);
            b.lacks = judge(&self.defs, &b.land.world);
        }
    }

    /// What the brush would cover, for the view to shade.
    pub(crate) fn bench_marks(&self) -> Marks {
        let (Some(b), None) = (&self.bench, self.dialog) else { return Marks::default() };
        let at = self.tile().filter(|p| b.land.world.map.inside(*p));
        let width = if b.pour { 1 } else { b.width };
        Marks { area: at.map(|p| b.land.dab(p, b.ground, width)).unwrap_or_default(), ..Default::default() }
    }

    /// Signs over what the land hides: fish, and the ways in.
    pub(crate) fn draw_signs(&self, pen: &mut Pen) {
        let Some(b) = &self.bench else { return };
        let m = &b.land.world.map;
        let k = self.scale();
        let field = self.field();
        let entries = [(m.land_entry, "mark/people"), (m.sea_entry, "sign/ship")];
        let fish = m.shoals.iter().map(|p| (*p, "good/fish"));
        for (p, sign) in fish.chain(entries).filter(|(p, _)| m.inside(*p)) {
            let (x, y) = self.cam.project(self.size, p.x as f32 + 0.5, p.y as f32 + 0.5);
            let (x, y) = (x / k, y / k);
            if !field.has(x, y) {
                continue;
            }
            if sign == "good/fish" {
                fish_mark(pen, x, y);
            } else {
                let r = rect(x - 17, y - 34, 34, 32);
                pen.p.fill(rect(x - 1, y - 4, 3, 6), INK);
                pen.p.frame("tip", r);
                let edge = if sign.starts_with("sign") { 22 } else { 26 };
                pen.p.image(sign, r.x + (34 - edge) / 2, r.y + (32 - edge) / 2, WHITE);
            }
        }
    }

    pub(crate) fn draw_bench(&self, pen: &mut Pen) {
        let Some(b) = &self.bench else { return };
        let (sw, sh) = self.units();
        let x0 = sw - SIDE;
        let side = rect(x0, 0, SIDE, sh);
        pen.p.frame("wood", side);
        pen.block(side);
        self.draw_minimap(pen, &b.land.world);

        let top = vec![
            button("Save…", Act::Dialog(Dialog::KeepMap), "bench:save").tall(28).grow(1),
            button("Play", Act::PlayBench, "bench:play").tip("Found a city here").tall(28).grow(1),
            sign("gear", Act::Dialog(Dialog::Pause), "menu").tip("Menu: save, options, leave (Esc)").wide(38).tall(28),
        ];
        let brushes = Ground::ALL.map(|g| {
            let (name, tip) = label(g);
            let picture = paint(34, 26, move |pen, r| swatch(pen, r, g));
            let on = b.ground == g;
            row(vec![picture, line(Style::Small, INK, name)])
                .gap(3)
                .pad(2, 1)
                .face(if on { "slot_on" } else { "slot" })
                .press(Act::Ground(g), format!("ground:{g:?}"), tip)
        });
        let widths = WIDTHS.map(|w| {
            button(w.to_string(), Act::Width(w), format!("width{w}"))
                .tip(t!("A brush {n} {n|tile|tiles} wide", n = w as i32))
                .on(!b.pour && b.width == w)
                .tall(28)
        });
        let fill = button("Fill", Act::Pour, "bench:fill")
            .tip("Change everything of one kind that hangs together under the pointer")
            .on(b.pour);
        let shores = button("Beaches", Act::Shores, "bench:shores")
            .tip("New coasts get a beach and shallow water by themselves")
            .on(b.shores);
        let turn = |sign_: &str, back: bool, able: bool, key: &str, tip: String| {
            sign(sign_, if able { Act::Turn(back) } else { Act::Nothing }, key).tip(tip).wide(36).tall(28)
        };
        let undo = turn("undo", true, b.land.can_undo(), "undo", t!("Undo ({key})", key = self.cap("undo")));
        let redo = turn("redo", false, b.land.can_redo(), "redo", t!("Redo (Shift and {key})", key = self.cap("undo")));
        let board = col(vec![
            row(top).gap(4),
            grid(2, brushes.into()).gap(3).grow(1),
            grid(5, widths.into()).gap(2).grow(1),
            row(vec![fill.tall(28).grow(1), shores.tall(28).grow(1), undo, redo]).gap(2),
        ])
        .gap(6);
        let y = 126 + board.high(&pen.p, SIDE - 20);
        board.put(pen, rect(x0 + 10, 126, SIDE - 20, y - 126));

        let r = rect(x0 + 10, y + 8, SIDE - 20, sh - y - 18);
        if r.h >= 60 {
            pen.p.frame("tip", r);
            let mut parts = vec![head("The land")];
            if b.lacks.is_empty() {
                parts.push(words(Style::Small, GREEN, "It has all that a city needs."));
            }
            for l in &b.lacks {
                parts.push(words(Style::Small, if l.grave() { RED } else { INK }, l.text()));
            }
            scroll("card", col(parts).gap(4)).put(pen, rect(r.x + 10, r.y + 8, r.w - 20, r.h - 16));
        }
        self.draw_bench_top(pen, b);
    }
    fn draw_bench_top(&self, pen: &mut Pen, b: &Bench) {
        let r = rect(0, 0, self.units().0 - SIDE, TOP);
        pen.p.frame("bar", r);
        pen.block(r);
        let m = &b.land.world.map;
        let name = if b.name.is_empty() { tr("New map").into_owned() } else { b.name.clone() };
        let size = t!("{w} × {h} tiles", w = m.w as i32, h = m.h as i32);
        let mut parts = vec![line(Style::Head, GOLD, name), line(Style::Bold, CREAM, size)];
        parts.push(spring());
        if b.dirty() {
            parts.push(line(Style::Bold, CREAM, "Not saved"));
        }
        row(parts).gap(20).put(pen, rect(14, 2, r.w - 28, TOP - 4));
    }

    /// The maps that the player has made, and where new ones come from.
    pub(crate) fn draw_maps(&self, pen: &mut Pen) {
        self.dim(pen, 130);
        let mut list = vec![];
        if self.maps.is_empty() {
            list.push(line(Style::Body, FADED, "You have not made any maps yet.").mid().tall(60));
        }
        for (i, m) in self.maps.iter().enumerate() {
            let about = match m.size {
                Some((w, h)) => t!("{w} × {h} tiles", w = w as i32, h = h as i32),
                None => tr("This map cannot be read.").into_owned(),
            };
            let name = col(vec![line(Style::Bold, INK, &m.name), line(Style::Small, FADED, about)]).gap(0);
            let does = |a: Act| if m.size.is_some() { a } else { Act::Nothing };
            list.push(row(vec![
                name.pad(12, 3)
                    .face("slot")
                    .press(does(Act::EditMap(m.name.clone())), format!("map{i}"), "Change it")
                    .grow(1),
                button("Play", does(Act::PlayMap(m.name.clone())), format!("play{i}"))
                    .tip("Found a city here")
                    .wide(90)
                    .tall(34),
                sign("close", Act::DeleteMap(m.name.clone()), format!("unmap{i}"))
                    .tip("Delete this map")
                    .wide(34)
                    .tall(32),
            ]));
        }
        let sizes = crate::menus::SIZES.into_iter().enumerate().map(|(i, (name, size))| {
            button(name, Act::NewMap(size), format!("blank{i}")).tip(t!("{size} × {size} tiles", size)).tall(32)
        });
        let new = col(vec![
            head("A new map"),
            words(Style::Small, FADED, "Begin with bare land by the sea:"),
            grid(3, sizes.collect()).gap(4).grow(1),
            words(Style::Small, FADED, "Or let the game draw a land for you, and change it:"),
            row(vec![button("Draw a land…", Act::Go(Screen::Free), "maps:drawn").wide(220).tall(34)]),
        ])
        .gap(6);
        let sheet = Sheet {
            title: "Map editor".into(),
            wide: 700,
            tall: 520,
            body: col(vec![new, head("Your maps"), col(list)]).gap(10),
            foot: vec![button("Main menu", Act::Go(Screen::Menu), "maps:back").wide(160).tall(34), spring()],
        };
        sheet.put(pen, self.whole());
    }
    pub(crate) fn blank_map(&mut self, size: usize) {
        self.edit("", &blank(size));
    }
}

/// A small picture of a ground: its diamond, and what stands there.
fn swatch(pen: &mut Pen, r: Rect, g: Ground) {
    let k = pen.p.scale;
    let zoom = (k - 1).clamp(0, 1) as usize;
    let (under, on) = look(g);
    let (x, y) = ((r.x + 1) * k, (r.y + 9) * k);
    let a = pen.p.assets;
    // Sand would be lost on the paper of the button.
    pen.p.fill(rect(r.x, r.y - 1, r.w, r.h + 2), [104, 70, 38, 120]);
    // The sprites know where they hang from the top corner of their tile.
    for name in [under, on].into_iter().filter(|n| n.contains('/')) {
        if let Some(s) = a.sprite(zoom, name) {
            pen.p.list.clip(Some(rect(r.x * k, (r.y - 1) * k, r.w * k, (r.h + 2) * k)));
            pen.p.list.sprite(s, x + 16 * k, y, WHITE);
            pen.p.list.clip(None);
        }
    }
    match on {
        "fish" => fish_mark(pen, r.x + 17, r.y + 17),
        "in" => pen.p.image(if g == Ground::SeaEntry { "sign/ship" } else { "mark/people" }, r.x + 5, r.y + 1, WHITE),
        _ => {}
    }
}
/// Two fish, drawn with a few strokes.
fn fish_mark(pen: &mut Pen, x: i32, y: i32) {
    for (dx, dy) in [(-3, -4), (3, 3)] {
        let (x, y) = (x + dx, y + dy);
        for (i, half) in [1, 2, 3, 3, 3, 2, 2, 1, 1, 2, 3].into_iter().enumerate() {
            pen.p.fill(rect(x - 6 + i as i32, y - half, 1, 2 * half), [24, 52, 74, 235]);
        }
        pen.p.fill(rect(x - 4, y - 1, 1, 1), [240, 240, 220, 255]);
    }
}
