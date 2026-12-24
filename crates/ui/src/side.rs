//! The sidebar, the top bar and the news.
use crate::*;
use scene::*;
use sim::*;
use words::{t, tr};

const AVENUE: &str = "Drag along a road to line it with cypresses, lamps and small sphinxes. The street and the houses on it grow more pleasant.";

/// The picture of a view of the city.
fn view_mark(o: Overlay) -> &'static str {
    match o {
        Overlay::None => "city",
        Overlay::Water => "water",
        Overlay::Food => "food",
        Overlay::Beauty => "beauty",
        Overlay::Stench => "stench",
        Overlay::Culture => "culture",
        Overlay::Fire => "fire",
        Overlay::Damage => "damage",
        Overlay::Crime => "crime",
        Overlay::Health => "health",
        Overlay::Faith => "faith",
        Overlay::Mood => "mood_good",
        Overlay::Tax => "tax",
        Overlay::Workers => "labour",
        Overlay::Problems => "problems",
    }
}

impl Game {
    pub(crate) fn minimap_rect(&self) -> Rect {
        rect(self.units().0 - SIDE + 12, 10, 212, 106)
    }

    pub(crate) fn draw_top(&self, pen: &mut Pen, w: &World) {
        let (sw, _) = self.units();
        let r = rect(0, 0, sw - SIDE, TOP);
        pen.p.frame("bar", r);
        pen.block(r);
        let c = &w.city;
        pen.p.text(Style::Head, 14, 7, GOLD, &c.name);
        let mut x = 14 + pen.p.width(Style::Head, &c.name) + 26;
        let mut item = |pen: &mut Pen, sign: &str, text: String, color: Rgba, page: Page, key: &str, tip: &str| {
            pen.p.image(&format!("mark/{sign}"), x - 3, 3, WHITE);
            pen.p.text(Style::Bold, x + 26, 6, color, &text);
            let wide = 26 + pen.p.width(Style::Bold, &text) + 22;
            pen.hit(rect(x - 4, 2, wide - 8, TOP - 4), Act::Open(page), key, tip);
            x += wide;
        };
        let money = if c.money < 0 { [255, 140, 110, 255] } else { CREAM };
        item(
            pen,
            if self.coins(w) { "coins" } else { "treasury" },
            number(c.money as i64),
            money,
            Page::Treasury,
            "top:money",
            if self.coins(w) {
                "Silver in the treasury, in shekels. The mints of Sidon and Tyre have begun to strike it into coins."
            } else {
                "Silver in the treasury. A shekel is a weight, not a coin: silver is cut and weighed on the scale. The first Phoenician coins come about 450 BCE."
            },
        );
        item(pen, "people", number(c.people as i64), CREAM, Page::People, "top:people", "People living in the city");
        let mood = if c.mood >= 20 {
            "mood_good"
        } else if c.mood >= 0 {
            "mood_fair"
        } else {
            "mood_bad"
        };
        item(
            pen,
            mood,
            format!("{:+}", c.mood),
            CREAM,
            Page::People,
            "top:mood",
            "The city's mood. Above 20 it draws as many settlers as there is room for; below zero nobody comes.",
        );
        if w.has_king() {
            item(
                pen,
                "favour",
                c.favour.to_string(),
                CREAM,
                Page::Overview,
                "top:favour",
                "What the king thinks of you, from 0 to 100. At zero you are dismissed.",
            );
        }
        if let Some(t) = w.city.threats.first() {
            let men = w.scenario.raids[t.raid as usize].men;
            item(
                pen,
                "army",
                men.to_string(),
                [255, 140, 110, 255],
                Page::Army,
                "top:raid",
                "Raiders are on their way.",
            );
        }
        let date = date_text(w);
        let dw = pen.p.width(Style::Bold, &date);
        let dx = sw - SIDE - 14 - dw;
        pen.p.text(Style::Bold, dx, 6, CREAM, &date);
        pen.p.image(if w.date().is_rainy() { "sign/rain" } else { "sign/sun" }, dx - 28, 5, WHITE);
        let tip = if w.date().is_rainy() {
            "The rains: cisterns fill, and ships stay in port."
        } else {
            "The dry season: ships sail, and cisterns only empty."
        };
        pen.hit(rect(dx - 28, 2, dw + 28, TOP - 4), Act::Nothing, "", tip);
        if self.speed == 0 && self.dialog.is_none() && self.page.is_none() {
            pen.p.text_mid(Style::Title, (sw - SIDE) / 2, TOP + 10, [40, 24, 12, 200], "Paused");
            pen.p.text_mid(Style::Title, (sw - SIDE) / 2 - 1, TOP + 9, GOLD, "Paused");
        }
    }

    /// Every tile as a dot. `building` colours the tiles that have one.
    pub(crate) fn draw_land(&self, pen: &mut Pen, r: Rect, m: &TileMap, building: impl Fn(Id) -> Option<Rgba>) {
        pen.p.frame("inset", rect(r.x - 6, r.y - 6, r.w + 12, r.h + 12));
        let k = pen.p.scale;
        let n = (m.w as i32).max(m.h as i32);
        let (rw, rh) = (r.w * k, r.h * k);
        let at = |x: i32, y: i32| (r.x * k + rw / 2 + (x - y) * rw / (2 * n), r.y * k + (x + y) * rh / (2 * n));
        let cell = rect(0, 0, rw / (2 * n) * 2 + 1, rh / (2 * n) + k + 1);
        for y in 0..m.h {
            for x in 0..m.w {
                let i = m.i(pos(x, y));
                let c: Rgba = if let Some(c) = m.building[i].and_then(&building) {
                    c
                } else if m.road[i] {
                    [214, 190, 140, 255]
                } else {
                    match m.terrain[i] {
                        Terrain::Deep => [26, 78, 108, 255],
                        Terrain::Shallow => [64, 140, 156, 255],
                        Terrain::Sand => [220, 198, 146, 255],
                        Terrain::Rock => match m.ore[i] {
                            Some(Good::Copper) => [70, 150, 110, 255],
                            Some(Good::IronOre) => [168, 78, 48, 255],
                            Some(_) => [214, 220, 226, 255],
                            None => [150, 136, 116, 255],
                        },
                        Terrain::Fertile => [96, 130, 56, 255],
                        Terrain::Grass if m.tree[i] => [72, 96, 46, 255],
                        Terrain::Grass if m.groundwater[i] => [104, 146, 92, 255],
                        Terrain::Grass => [140, 150, 82, 255],
                    }
                };
                let (sx, sy) = at(x as i32, y as i32);
                pen.p.list.fill(rect(sx - cell.w / 2, sy, cell.w, cell.h), c);
            }
        }
    }

    fn draw_minimap(&self, pen: &mut Pen, w: &World) {
        let r = self.minimap_rect();
        self.draw_land(pen, r, &w.map, |id| {
            let b = w.buildings.get(id)?;
            Some(if b.burning > 0 {
                [255, 80, 20, 255]
            } else if b.house.is_some() {
                [244, 226, 190, 255]
            } else {
                match self.defs.b(b.def).category {
                    Category::Food | Category::Storage => [226, 160, 60, 255],
                    Category::Water => [90, 190, 230, 255],
                    Category::Industry | Category::Raw => [190, 90, 50, 255],
                    Category::Army => [150, 30, 30, 255],
                    Category::Works => [246, 200, 70, 255],
                    Category::Beauty => [120, 190, 90, 255],
                    _ => [200, 110, 190, 255],
                }
            })
        });
        let k = pen.p.scale;
        let n = (w.map.w as i32).max(w.map.h as i32);
        let (rw, rh) = (r.w * k, r.h * k);
        let at = |x: i32, y: i32| (r.x * k + rw / 2 + (x - y) * rw / (2 * n), r.y * k + (x + y) * rh / (2 * n));
        // The part of the map on screen.
        let size = self.size();
        let mid = |x, y| {
            let p = self.cam.pick(size, x, y);
            at(p.x as i32, p.y as i32)
        };
        let (a, b) = (mid(0, 0), mid(size.0 - SIDE * k, size.1));
        let lim = rect(r.x * k, r.y * k, rw, rh);
        let (x0, y0) = (a.0.clamp(lim.x, lim.x + rw), a.1.clamp(lim.y, lim.y + rh));
        let (x1, y1) = (b.0.clamp(lim.x, lim.x + rw), b.1.clamp(lim.y, lim.y + rh));
        for (x, y, w, h) in
            [(x0, y0, x1 - x0, k), (x0, y1 - k, x1 - x0, k), (x0, y0, k, y1 - y0), (x1 - k, y0, k, y1 - y0)]
        {
            pen.p.list.fill(rect(x, y, w, h), [255, 240, 170, 255]);
        }
        pen.hit(r, Act::Minimap, "minimap", "");
        // The land is a diamond, which leaves the corners free.
        let y = r.y + r.h - 24;
        pen.sign(rect(r.x, y, 26, 24), "minus", Act::Zoom(-1), "zoom:out", "Farther away (-)", false);
        pen.sign(rect(r.x + r.w - 26, y, 26, 24), "plus", Act::Zoom(1), "zoom:in", "Closer (+)", false);
    }

    pub(crate) fn draw_side(&self, pen: &mut Pen, w: &World) {
        let (sw, sh) = self.units();
        let x0 = sw - SIDE;
        let side = rect(x0, 0, SIDE, sh);
        pen.p.frame("wood", side);
        pen.block(side);
        self.draw_minimap(pen, w);

        let y = 126;
        let label = t!("View: {name}", name = self.overlay.label());
        pen.mark(
            rect(x0 + 10, y, 174, 28),
            view_mark(self.overlay),
            &label,
            Act::Views,
            "views",
            "Look at the city another way (Tab)",
            self.views,
        );
        pen.sign(
            rect(x0 + 188, y, 38, 28),
            "gear",
            Act::Dialog(Dialog::Pause),
            "menu",
            "Menu: save, load, options (Esc)",
            false,
        );

        let pages = [
            ("overview", Page::Overview, "overview", "Overview: goals, demands and troubles"),
            ("labour", Page::Labour, "labour", "Labour: who works where"),
            ("people", Page::People, "people", "People: homes, mood and newcomers"),
            (
                if self.coins(w) { "coins" } else { "treasury" },
                Page::Treasury,
                "treasury",
                "Treasury: taxes, wages and accounts",
            ),
            ("stores", Page::Stores, "stores", "Stores: what the city has laid by"),
            ("trade", Page::Trade, "trade", "Trade: what to buy and sell"),
            ("routes", Page::Routes, "routes", "World: partners, routes and your own ships"),
            ("faith", Page::Gods, "gods", "The gods: temples, blessings and feasts"),
            ("army", Page::Army, "army", "The army: companies and raiders"),
            ("messages", Page::Messages, "messages", "Messages"),
        ];
        for (i, (sign, p, key, tip)) in pages.into_iter().enumerate() {
            let (cx, cy) = (i as i32 % 5, i as i32 / 5);
            let r = rect(x0 + 10 + cx * 43, y + 32 + cy * 34, 42, 32);
            pen.mark(r, sign, "", Act::Open(p), key, tip, self.page == Some(p));
        }

        // Sixteen squares: tools and plots, the shelves, and the gatepost.
        let y = y + 104;
        let tool = |t: &Tool| self.tool.as_ref() == Some(t);
        let house = Tool::Build("house".into());
        let great = Tool::Build("great_house".into());
        let mut cells: Vec<(&str, Act, &str, &str, bool)> = vec![
            (
                "kind/road",
                Act::Tool(Tool::Road),
                "tool:road",
                "Road, 4 shekels a tile (R). Drag to lay it.",
                tool(&Tool::Road),
            ),
            ("kind/clear", Act::Tool(Tool::Clear), "tool:clear", "Clear land and buildings (X)", tool(&Tool::Clear)),
            (
                "kind/house",
                Act::Tool(house.clone()),
                "tool:house",
                "House plot, 15 shekels each (H). Drag to mark out several.",
                tool(&house),
            ),
        ];
        if w.may_build("great_house") {
            cells.push(("kind/great", Act::Tool(great.clone()), "tool:great", "Great house plot, 120 shekels, for the first families. They want a fine quarter, and pottery and oil in the stores.", tool(&great)));
        } else {
            cells.push(("kind/great", Act::Nothing, "", "Great houses are not known in this city.", false));
        }
        let shelves = [
            (Category::Food, "kind/food", "shelf:food"),
            (Category::Water, "kind/water", "shelf:water"),
            (Category::Raw, "kind/raw", "shelf:raw"),
            (Category::Industry, "kind/industry", "shelf:industry"),
            (Category::Storage, "kind/storage", "shelf:storage"),
            (Category::Safety, "kind/safety", "shelf:safety"),
            (Category::Faith, "kind/faith", "shelf:faith"),
            (Category::Culture, "kind/culture", "shelf:culture"),
            (Category::Beauty, "kind/beauty", "shelf:beauty"),
            (Category::Army, "kind/army", "shelf:army"),
            (Category::Works, "kind/works", "shelf:works"),
        ];
        for (c, icon, key) in shelves {
            cells.push((icon, Act::Shelf(c), key, c.label(), self.shelf == Some(c)));
        }
        cells.push((
            "kind/gate",
            Act::Tool(Tool::Gate),
            "tool:gate",
            "Gatepost, 20 shekels. Patrols turn back here; carts and travellers pass.",
            tool(&Tool::Gate),
        ));
        for (i, (icon, act, key, tip, on)) in cells.into_iter().enumerate() {
            let (cx, cy) = (i as i32 % 4, i as i32 / 4);
            pen.slot(rect(x0 + 10 + cx * 54, y + cy * 53, 52, 50), icon, act, key, tip, on);
        }

        let y = y + 4 * 53 + 4;
        pen.sign(rect(x0 + 10, y, 40, 30), "undo", Act::Do(Command::Undo), "undo", "Undo the last building (U)", false);
        for (i, (sign, tip)) in [
            ("pause", "Stop the clock (Space)"),
            ("play", "Normal speed (1)"),
            ("fast", "Fast (2)"),
            ("faster", "Fastest (3)"),
        ]
        .into_iter()
        .enumerate()
        {
            pen.sign(
                rect(x0 + 54 + i as i32 * 43, y, 42, 30),
                sign,
                Act::Speed(i),
                &format!("speed{i}"),
                tip,
                self.speed == i,
            );
        }

        self.draw_card(pen, w, rect(x0 + 10, y + 38, SIDE - 20, sh - y - 48));
        if let Some(c) = self.shelf {
            self.draw_shelf(pen, w, c, x0);
        }
        if self.views {
            let n = Overlay::ALL.len() as i32;
            let r = rect(x0 - 216, 120, 212, n * 30 + 22);
            pen.panel(r, "");
            for (i, o) in Overlay::ALL.into_iter().enumerate() {
                let b = rect(r.x + 14, r.y + 12 + i as i32 * 30, r.w - 28, 29);
                pen.mark(
                    b,
                    view_mark(o),
                    o.label(),
                    Act::View(o),
                    &format!("view:{}", o.label()),
                    o.legend(),
                    self.overlay == o,
                );
            }
        }
    }

    /// Below the controls: the thing in hand, the legend, the lesson, or the goals.
    fn draw_card(&self, pen: &mut Pen, w: &World, r: Rect) {
        if r.h < 60 {
            return;
        }
        pen.p.frame("tip", r);
        let (x, wide) = (r.x + 10, r.w - 20);
        let mut y = r.y + 8;
        let k = pen.p.scale;
        pen.p.list.clip(Some(rect(r.x * k, r.y * k, r.w * k, r.h * k)));
        if let Some(Tool::Build(id)) = &self.tool {
            let d = &self.defs.buildings[self.defs.find(id).unwrap()];
            pen.p.text(Style::Head, x, y, INK, self.called(w, d));
            y += 26;
            let mut line = t!("{n} {n|shekel|shekels}", n = d.cost);
            if d.workers > 0 {
                line += &t!(" · {n} {n|worker|workers}", n = d.workers);
            }
            pen.p.text(Style::Bold, x, y, RED, &line);
            pen.p.paragraph(Style::Small, x, y + 24, wide, INK, &d.text);
        } else if self.tool == Some(Tool::Avenue) {
            pen.p.text(Style::Head, x, y, INK, "Avenue");
            let line = t!("{n} {n|shekel|shekels} a tile", n = self.defs.rules.avenue_cost);
            pen.p.text(Style::Bold, x, y + 26, RED, &line);
            pen.p.paragraph(Style::Small, x, y + 50, wide, INK, AVENUE);
        } else if let Some(Tool::Muster(_)) = &self.tool {
            pen.p.text(Style::Head, x, y, INK, "Send the company");
            pen.p.paragraph(
                Style::Small,
                x,
                y + 26,
                wide,
                INK,
                "Click where they should stand. They fight whoever comes within reach.",
            );
        } else if self.overlay != Overlay::None {
            pen.p.text(Style::Head, x, y, INK, self.overlay.label());
            pen.p.paragraph(Style::Small, x, y + 26, wide, INK, self.overlay.legend());
        } else if let Some((n, l)) = w.lesson(&self.defs) {
            pen.p.text(Style::Head, x, y, INK, &t!("Step {n} of {all}", n = n + 1, all = w.scenario.lessons.len()));
            pen.p.paragraph(Style::Body, x, y + 28, wide, INK, &l.text);
        } else {
            pen.p.text(Style::Head, x, y, INK, if w.city.won { "Goals reached" } else { "Goals" });
            y += 28;
            let p = w.progress(&self.defs);
            if p.is_empty() {
                pen.p.paragraph(Style::Small, x, y, wide, INK, "None but your own.");
            }
            for (text, have, want) in p {
                y += pen.p.paragraph(Style::Small, x, y, wide, INK, &text);
                let done = have >= want;
                pen.bar(
                    rect(x, y + 1, wide - 84, 12),
                    (have * 100 / want.max(1)) as i32,
                    if done { [92, 150, 60, 255] } else { [206, 150, 50, 255] },
                );
                pen.p.text_right(
                    Style::Small,
                    x + wide,
                    y - 2,
                    if done { GREEN } else { INK },
                    &format!("{}/{}", number(have), number(want)),
                );
                y += 20;
            }
        }
        pen.p.clip(None);
    }

    fn draw_shelf(&self, pen: &mut Pen, w: &World, c: Category, x0: i32) {
        let items: Vec<&BuildingDef> = self.defs.buildings.iter().filter(|b| b.category == c).collect();
        let first = (c == Category::Beauty) as i32;
        let h = (items.len() as i32 + first) * 54 + 58;
        // Wide enough for the longest name, whatever the language.
        let names = items.iter().map(|d| pen.p.width(Style::Bold, self.called(w, d))).max().unwrap_or(0);
        let wide = (names + 94).max(264);
        let r = rect(x0 - wide - 4, 180.min(self.units().1 - h - 6).max(TOP + 2), wide, h);
        pen.panel(r, "");
        pen.p.text_mid(Style::Head, r.x + r.w / 2, r.y + 14, INK, c.label());
        if first > 0 {
            let b = rect(r.x + 14, r.y + 42, r.w - 28, 52);
            pen.p.frame(if self.tool == Some(Tool::Avenue) || pen.over(b) { "slot_on" } else { "slot" }, b);
            pen.p.image("icon/avenue", b.x + 4, b.y + 4, WHITE);
            pen.p.text(Style::Bold, b.x + 54, b.y + 7, INK, "Avenue");
            pen.p.text(Style::Small, b.x + 54, b.y + 27, FADED, "Along a road (V)");
            let cost = self.defs.rules.avenue_cost.to_string();
            pen.p.text_right(Style::Bold, b.x + b.w - 8, b.y + 26, INK, &cost);
            pen.hit(b, Act::Tool(Tool::Avenue), "tool:avenue", AVENUE);
        }
        for (i, d) in items.into_iter().enumerate() {
            let b = rect(r.x + 14, r.y + 42 + (i as i32 + first) * 54, r.w - 28, 52);
            let known = w.may_build(&d.id);
            let tool = Tool::Build(d.id.clone());
            let on = self.tool.as_ref() == Some(&tool);
            pen.p.frame(if known && (on || pen.over(b)) { "slot_on" } else { "slot" }, b);
            pen.p.image(&format!("icon/{}", d.id), b.x + 4, b.y + 4, if known { WHITE } else { [120, 110, 100, 130] });
            pen.p.text(Style::Bold, b.x + 54, b.y + 7, if known { INK } else { FADED }, self.called(w, d));
            let under = if !known {
                tr("Not known in this city").into_owned()
            } else if d.granted {
                t!("{n} earned", n = w.honours())
            } else if d.workers > 0 {
                t!("{n} {n|worker|workers}", n = d.workers)
            } else {
                tr("No workers").into_owned()
            };
            pen.p.text(Style::Small, b.x + 54, b.y + 27, FADED, &under);
            if known {
                let c = if w.city.money >= d.cost { INK } else { RED };
                pen.p.text_right(Style::Bold, b.x + b.w - 8, b.y + 26, c, &d.cost.to_string());
            }
            let known = known
                && !(d.granted
                    && w.honours() as i64 <= w.metric(&self.defs, &format!("count.{}", d.id), None).unwrap_or(0));
            pen.hit(b, if known { Act::Tool(tool) } else { Act::Nothing }, &format!("build:{}", d.id), &d.text);
        }
    }

    pub(crate) fn draw_news(&self, pen: &mut Pen, _: &World) {
        let mut y = TOP + 8;
        for m in self.messages.iter().rev().filter(|m| m.left > 0.0).take(4) {
            let w = pen.p.width(Style::Body, &m.text) + 44;
            let r = rect(10, y, w, 28);
            pen.p.frame("tip", r);
            pen.p.image(if m.bad { "mark/problems" } else { "mark/messages" }, r.x + 4, r.y + 1, WHITE);
            pen.p.text(Style::Body, r.x + 34, r.y + 4, if m.bad { RED } else { INK }, &m.text);
            let (act, tip) = if let Some(p) = m.at {
                (Act::Center(p), "Click to look there")
            } else {
                (Act::Open(Page::Messages), "")
            };
            pen.hit(r, act, "news", tip);
            y += 32;
        }
    }
}
