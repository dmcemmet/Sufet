//! One frame: the city, what lies over it, and the order of the panels.
use crate::*;
use scene::*;
use sim::*;

impl Game {
    pub(crate) fn view<'a>(&'a self, w: &'a World, marks: &'a Marks) -> View<'a> {
        View {
            world: w,
            defs: &self.defs,
            cam: self.cam,
            overlay: self.overlay,
            time: self.time,
            between: if self.paused() { 0.0 } else { self.acc.min(1.0) },
            marks,
            weather: self.weather,
            light: self.profile.settings.light,
            safe: self.profile.settings.safe_colours,
        }
    }

    /// What to show over the city, and the price of the thing in hand.
    fn marks(&self, w: &World) -> (Marks, Option<(i32, Option<Rejected>)>) {
        if self.bare {
            return (Marks::default(), None);
        }
        let mut m = Marks { selected: self.selected, walker: self.walker, ..Default::default() };
        let mut price = None;
        let here = if self.dialog.is_none() { self.tile() } else { None };
        if let Some(Tool::Muster(_)) = self.tool {
            m.area = here.map(|p| w.ranks(p)).unwrap_or_default();
        } else if let (Some(p), Some(tool)) = (here, &self.tool)
            && let Some(c) = self.intent(self.ptr.drag.unwrap_or(p), p)
        {
            let plan = w.plan(&self.defs, &c);
            let (name, size) = match tool {
                Tool::Road => ("road".into(), 1),
                Tool::Avenue => ("avenue".into(), 1),
                Tool::Clear => ("clear".into(), 1),
                Tool::Gate | Tool::Muster(_) => ("gatepost".into(), 1),
                Tool::Build(k) => (k.clone(), self.defs.buildings[self.defs.find(k).unwrap()].size),
            };
            let ok = plan.pieces.iter().any(|p| p.1.is_ok());
            let why = if ok { None } else { plan.pieces.iter().find_map(|p| p.1.clone().err()) };
            price = Some((plan.cost, why));
            // Clearing leaves empty ground alone; do not paint it red.
            let clear = *tool == Tool::Clear;
            let pieces = plan
                .pieces
                .into_iter()
                .filter(|p| !clear || p.1.is_ok())
                .map(|(p, r)| (p, r.is_ok() && !clear))
                .collect();
            if let Tool::Build(k) = tool {
                let d = &self.defs.buildings[self.defs.find(k).unwrap()];
                let at = if let Command::Build { at, .. } = c { at } else { p };
                m.area = match d.kind {
                    _ if d.stench > 0 => {
                        smell(&w.map, at, size, d.stench, w.scenario.wind).into_iter().map(|s| s.0).collect()
                    }
                    Kind::Tower { range } => area(&w.map, at, size, range).collect(),
                    Kind::Well { radius } | Kind::Shrine { radius } => area(&w.map, at, size, radius).collect(),
                    Kind::Cistern { area: r, boats: 0, .. } => area(&w.map, at, size, r).collect(),
                    Kind::Fountain { reach, .. } => match w.cistern_for(&self.defs, at, size, reach) {
                        Some(id) => w.buildings.get(id).map(|c| footprint(c.at, c.size).collect()).unwrap_or_default(),
                        None => vec![],
                    },
                    _ => vec![],
                };
            }
            m.ghost = Some((name, size, pieces));
        } else if self.tool.is_none() {
            m.hover = here.filter(|_| self.selected.is_none());
        }
        if let Some(id) = self.selected
            && let Some(b) = w.buildings.get(id)
        {
            m.patrols = w.preview_patrols(&self.defs, id, 2);
            let d = self.defs.b(b.def);
            match d.kind {
                _ if d.stench > 0 && b.workers > 0 => {
                    m.area = smell(&w.map, b.at, b.size, d.stench, w.scenario.wind).into_iter().map(|s| s.0).collect()
                }
                Kind::Tower { range } => m.area = area(&w.map, b.at, b.size, range).collect(),
                Kind::Cistern { boats: 0, .. } => m.area = w.catchment(&self.defs, id),
                Kind::Ferry => m.area = w.crossing(id),
                Kind::Well { radius } | Kind::Shrine { radius } => {
                    m.area = area(&w.map, b.at, b.size, radius).collect()
                }
                _ => {}
            }
        }
        (m, price)
    }

    pub fn draw(&mut self) -> DrawList {
        // Forget what no longer exists.
        if let Some(w) = &self.world {
            self.selected = self.selected.filter(|i| w.buildings.get(*i).is_some());
            self.walker = self.walker.filter(|i| w.walkers.get(*i).is_some());
        }
        let assets = self.assets.clone();
        let mut list = DrawList::new(self.size.0, self.size.1);
        list.quads.reserve(self.pieces);
        let mut price = None;
        match (&self.world, self.screen) {
            (Some(w), Screen::City) => {
                let (marks, p) = self.marks(w);
                price = p;
                self.view(w, &marks).draw(&mut list, &assets);
            }
            (_, Screen::Atelier) => {
                let marks = self.bench_marks();
                if let Some(b) = &self.bench {
                    self.view(&b.land.world, &marks).draw(&mut list, &assets);
                }
            }
            _ => self.draw_backdrop(&mut list, &assets),
        }
        let scale = self.scale();
        let painter = Painter::new(&mut list, &assets, scale);
        #[cfg(feature = "proof")]
        let painter = Painter { audit: self.audit.as_ref().map(|_| scene::Audit::default()), ..painter };
        let mouse = (self.ptr.at.0 / scale, self.ptr.at.1 / scale);
        let mut pen = Pen::new(painter, self.rolls.fresh(), mouse);
        (pen.down, pen.low) = (self.ptr.down, self.low());
        match self.screen {
            Screen::Menu => self.draw_menu(&mut pen),
            Screen::Voyages => self.draw_voyages(&mut pen),
            Screen::Chart => self.draw_chart(&mut pen),
            Screen::Free => self.draw_free(&mut pen),
            Screen::Briefing => self.draw_briefing(&mut pen),
            Screen::Maps => self.draw_maps(&mut pen),
            Screen::Atelier => {
                self.draw_signs(&mut pen);
                pen.layer("side");
                self.draw_bench(&mut pen);
            }
            Screen::City if self.bare => {}
            Screen::City => {
                if let Some(w) = &self.world {
                    self.draw_news(&mut pen, w);
                    pen.layer("info");
                    self.draw_info(&mut pen, w);
                    pen.layer("top");
                    self.draw_top(&mut pen, w);
                    pen.layer("side");
                    self.draw_side(&mut pen, w);
                    if let Some(p) = self.page {
                        pen.layer("page");
                        self.draw_page(&mut pen, w, p);
                    }
                }
            }
        }
        if let Some(d) = self.dialog {
            pen.layer("dialog");
            self.draw_dialog(&mut pen, d);
        }
        pen.layer("foot");
        self.draw_pad(&mut pen);
        self.draw_pointer(&mut pen, price);
        self.hits = pen.hits;
        self.layers = pen.layers;
        self.rolls = pen.rolls;
        #[cfg(feature = "proof")]
        {
            self.audit = pen.p.audit;
        }
        self.pieces = list.quads.len();
        self.settle();
        list
    }

    /// The city on screen without the interface.
    pub fn picture(&mut self) -> DrawList {
        let (bare, note) = (std::mem::replace(&mut self.bare, true), self.note.take());
        let (hits, rolls, dialog) = (std::mem::take(&mut self.hits), self.rolls.clone(), self.dialog.take());
        let list = self.draw();
        (self.bare, self.note, self.dialog) = (bare, note, dialog);
        (self.hits, self.rolls) = (hits, rolls);
        list
    }
    /// Keep a picture, as a PNG file, beside the saves.
    pub fn keep_picture(&mut self, png: &[u8]) {
        let Some(w) = &self.world else { return };
        let base = format!("{}, {}", words::tr(&w.city.name), date_text(w));
        let mut names = (1..).map(|i| format!("pictures/{base} ({i}).png")); // words: skip
        let name = names.find(|n| self.host.read(n).is_none()).unwrap_or_default();
        match self.host.write(&name, png) {
            Ok(()) => self.say(words::t!("The picture is kept beside your saves: {name}", name)),
            Err(e) => self.say(words::t!("Could not save: {e}", e)),
        }
    }

    fn draw_backdrop(&self, list: &mut DrawList, assets: &Assets) {
        let marks = Marks::default();
        let mut v = self.view(&self.backdrop, &marks);
        // Drift slowly round the town.
        let t = self.time as f64 * 0.02;
        let zoom = if self.scale() == 2 { 2 } else { 1 };
        v.cam = Camera::at(pos(37, 40), zoom);
        v.cam.x += t.sin() * 420.0;
        v.cam.y += (t * 0.7).cos() * 260.0;
        v.between = self.acc.min(1.0);
        v.overlay = Overlay::None;
        v.weather = false;
        v.draw(list, assets);
    }

    /// The price beside the pointer, tooltips and passing notes.
    fn draw_pointer(&self, pen: &mut Pen, price: Option<(i32, Option<Rejected>)>) {
        let (sw, sh) = self.units();
        let (mx, my) = pen.mouse;
        if let Some((cost, why)) = price {
            let (text, c) = match why {
                Some(r) => (r.label().to_string(), RED),
                None => (words::t!("{n} {n|shekel|shekels}", n = cost), INK),
            };
            let w = pen.p.width(Style::Bold, &text) + 16;
            let r = rect((mx + 18).min(sw - SIDE - w), my + 18, w, 26);
            pen.p.frame("tip", r);
            pen.p.text(Style::Bold, r.x + 8, r.y + 3, c, &text);
        }
        let tip = pen.hits.iter().rev().find(|h| h.r.has(mx, my)).map(|h| h.tip.clone()).unwrap_or_default();
        if !tip.is_empty() && self.hides_pointer() {
            // Beside the pointer it would cover the next control. It lies at the
            // foot, out of the way.
            let wide = (sw - SIDE) * 2 / 3;
            let lines = pen.p.wrap(Style::Small, wide, &tip);
            let w = lines.iter().map(|l| pen.p.width(Style::Small, l)).max().unwrap_or(0) + 16;
            let h = lines.len() as i32 * Style::Small.line() + 8;
            let right = if self.on_land() { sw - SIDE } else { sw };
            let r = rect(right - w - 6, sh - h - 3, w, h);
            pen.p.frame("tip", r);
            for (i, l) in lines.iter().enumerate() {
                pen.p.text(Style::Small, r.x + 8, r.y + 4 + i as i32 * Style::Small.line(), INK, l);
            }
        } else if !tip.is_empty() && !self.ptr.down {
            let lines = pen.p.wrap(Style::Small, 260, &tip);
            let w = lines.iter().map(|l| pen.p.width(Style::Small, l)).max().unwrap_or(0) + 16;
            let h = lines.len() as i32 * Style::Small.line() + 12;
            let x = if mx + 16 + w > sw { mx - w - 8 } else { mx + 16 };
            let r = rect(x, (my + 20).min(sh - h - 2), w, h);
            pen.p.fill(rect(r.x + 3, r.y + 3, r.w, r.h), [0, 0, 0, 80]);
            pen.p.frame("tip", r);
            for (i, l) in lines.iter().enumerate() {
                pen.p.text(Style::Small, r.x + 8, r.y + 6 + i as i32 * Style::Small.line(), INK, l);
            }
        }
        if let Some((n, _)) = &self.note {
            let w = pen.p.width(Style::Bold, n) + 32;
            let mid = if self.on_land() { (sw - SIDE) / 2 } else { sw / 2 };
            let r = rect(mid - w / 2, sh - 60 - self.skirt(), w, 34);
            pen.p.frame("tip", r);
            pen.p.text(Style::Bold, r.x + 16, r.y + 7, INK, n);
        }
    }
}
