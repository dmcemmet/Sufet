//! The sidebar, the top bar and the news.
use crate::advisors::*;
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
    /// What the colours of a view mean.
    fn legend(&self, o: Overlay) -> &'static str {
        o.legend(self.profile.settings.safe_colours)
    }
    pub(crate) fn minimap_rect(&self) -> Rect {
        rect(self.units().0 - SIDE + 12, 10, 212, 106)
    }

    pub(crate) fn draw_top(&self, pen: &mut Pen, w: &World) {
        let (sw, _) = self.units();
        let r = rect(0, 0, sw - SIDE, TOP);
        pen.p.frame("bar", r);
        pen.block(r);
        let c = &w.city;
        let mut parts = vec![line(Style::Head, GOLD, &c.name).pad(2, 0)];
        let mut item = |sign: &str, text: String, color: Rgba, page: Page, key: &str, tip: &str| {
            let text = line(Style::Bold, color, text);
            parts.push(row(vec![picture(format!("mark/{sign}"), 26, 26), text]).gap(3).press(
                Act::Open(page),
                key,
                tip,
            ));
        };
        let money = if c.money < 0 { [255, 140, 110, 255] } else { CREAM };
        item(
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
        item("people", number(c.people as i64), CREAM, Page::People, "top:people", "People living in the city");
        let mood = if c.mood >= 20 {
            "mood_good"
        } else if c.mood >= 0 {
            "mood_fair"
        } else {
            "mood_bad"
        };
        item(
            mood,
            format!("{:+}", c.mood),
            CREAM,
            Page::People,
            "top:mood",
            "The city's mood. Above 20 it draws as many settlers as there is room for; below zero nobody comes.",
        );
        if w.has_king() {
            item(
                "favour",
                c.favour.to_string(),
                CREAM,
                Page::Overview,
                "top:favour",
                "How you stand with those you answer to, from 0 to 100. At zero you are dismissed.",
            );
        }
        if let Some(t) = w.city.threats.first() {
            let men = w.scenario.raids[t.raid as usize].men;
            item("army", men.to_string(), [255, 140, 110, 255], Page::Army, "top:raid", "Raiders are on their way.");
        }
        if !w.legends.dens.is_empty() {
            let n = w.legends.dens.len().to_string();
            item(
                "heroes",
                n,
                [255, 140, 110, 255],
                Page::Heroes,
                "top:beast",
                "A beast is about. Only the right hero can kill it.",
            );
        }
        if let Some(b) = &w.fortunes.blockade {
            let tip = "Strange ships shut the harbour. Pay them, fight them, or wait.";
            item("problems", b.ships.to_string(), [255, 140, 110, 255], Page::Army, "top:blockade", tip);
        }
        let (sky, tip) = if w.storm() {
            ("sign/rain", "A storm: every boat stays in the harbour.")
        } else if w.date().is_rainy() {
            ("sign/rain", "The rains: cisterns fill, and ships stay in port.")
        } else {
            ("sign/sun", "The dry season: ships sail, and cisterns only empty.")
        };
        parts.push(spring());
        parts.push(row(vec![picture(sky, 22, 22), line(Style::Bold, CREAM, date_text(w))]).tip(tip));
        row(parts).gap(20).put(pen, rect(12, 2, r.w - 24, TOP - 4));
        if self.speed == 0 && self.dialog.is_none() && self.page.is_none() {
            // On a plate of its own: white roofs would swallow the letters.
            let wide = pen.p.width(Style::Head, "Paused") + 36;
            let plate = rect((sw - SIDE - wide) / 2, TOP + 8, wide, 30);
            pen.p.fill(plate, [40, 24, 12, 200]);
            pen.p.outline(plate, GOLD);
            line(Style::Head, GOLD, "Paused").mid().put(pen, plate);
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
        // Tiles are smaller than pixels, so they are laid out here first.
        let edge = (cell.w, cell.h);
        let (wide, tall) = ((rw + 2 * edge.0) as usize, (rh + 2 * edge.1) as usize);
        let mut px = vec![[0; 4]; wide * tall];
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
                        _ if m.is_clay(i) => [186, 122, 84, 255],
                        Terrain::Fertile => [96, 130, 56, 255],
                        Terrain::Grass if m.tree[i] => [72, 96, 46, 255],
                        Terrain::Grass if m.groundwater[i] => [104, 146, 92, 255],
                        Terrain::Grass => [140, 150, 82, 255],
                    }
                };
                let (sx, sy) = at(x as i32, y as i32);
                let (sx, sy) = ((sx - r.x * k - cell.w / 2 + edge.0) as usize, (sy - r.y * k + edge.1) as usize);
                for row in px.chunks_exact_mut(wide).skip(sy).take(cell.h as usize) {
                    row[sx..sx + cell.w as usize].fill(c);
                }
            }
        }
        pen.p.list.mosaic(r.x * k - edge.0, r.y * k - edge.1, wide, &px);
    }

    pub(crate) fn draw_minimap(&self, pen: &mut Pen, w: &World) {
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
        pen.sign(
            rect(r.x, y, 26, 24),
            "minus",
            Act::Zoom(-1),
            "zoom:out",
            &t!("Farther away ({key})", key = self.cap("farther")),
            false,
        );
        pen.sign(
            rect(r.x + r.w - 26, y, 26, 24),
            "plus",
            Act::Zoom(1),
            "zoom:in",
            &t!("Closer ({key})", key = self.cap("closer")),
            false,
        );
    }

    /// The marks of the advisors' pages.
    fn page_marks<'a>(&self, w: &World) -> [Node<'a>; 10] {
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
        // A city at peace has no use for soldiers, but everything keeps its place.
        pages.map(|(sign, p, key, tip)| {
            let off = p == Page::Army && w.fortunes.peace;
            let order = if key == "routes" { "world" } else { key };
            let tip =
                if off { tr(crate::realm::PEACE).into_owned() } else { format!("{} ({})", tr(tip), self.cap(order)) };
            mark(sign, "", Act::Open(p), key).tip(tip).on(self.page == Some(p)).able(!off).tall(32)
        })
    }
    /// Sixteen squares: tools and plots, the shelves, and the gatepost. Each has
    /// its picture, what it does, its name, a tip, and whether it is in use.
    fn squares(&self, w: &World) -> Vec<(&'static str, Act, &'static str, String, bool)> {
        let tool = |t: &Tool| self.tool.as_ref() == Some(t);
        let house = Tool::Build("house".into());
        let great = Tool::Build("great_house".into());
        let mut cells = vec![
            (
                "kind/road",
                Act::Tool(Tool::Road),
                "tool:road",
                t!("Road, 4 shekels a tile ({key}). Drag to lay it.", key = self.cap("road")),
                tool(&Tool::Road),
            ),
            (
                "kind/clear",
                Act::Tool(Tool::Clear),
                "tool:clear",
                t!("Clear land and buildings ({key})", key = self.cap("clear")),
                tool(&Tool::Clear),
            ),
            (
                "kind/house",
                Act::Tool(house.clone()),
                "tool:house",
                t!("House plot, 15 shekels each ({key}). Drag to mark out several.", key = self.cap("house")),
                tool(&house),
            ),
        ];
        if w.may_build("great_house") {
            cells.push(("kind/great", Act::Tool(great.clone()), "tool:great", "Great house plot, 120 shekels, for the first families. They want a fine quarter, and pottery and oil in the stores.".into(), tool(&great)));
        } else {
            cells.push(("kind/great", Act::Nothing, "", "Great houses are not known in this city.".into(), false));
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
            cells.push(if c == Category::Army && w.fortunes.peace {
                (icon, Act::Nothing, key, crate::realm::PEACE.into(), false)
            } else if !self.stocked(w, c) {
                let tip = t!("{kind}: nothing to build in this mission", kind = tr(c.label()));
                (icon, Act::Nothing, key, tip, false)
            } else {
                (icon, Act::Shelf(c), key, c.label().into(), self.shelf == Some(c))
            });
        }
        cells.push((
            "kind/gate",
            Act::Tool(Tool::Gate),
            "tool:gate",
            t!(
                "Gatepost, 20 shekels ({key}). Patrols turn back here; carts and travellers pass.",
                key = self.cap("gate")
            ),
            tool(&Tool::Gate),
        ));
        cells
    }
    /// Undo, and the speeds of the clock.
    fn clock_marks<'a>(&self) -> Vec<Node<'a>> {
        let speeds = [
            ("pause", t!("Stop the clock ({key})", key = self.cap("pause"))),
            ("play", t!("Normal speed (slower: {key})", key = self.cap("slower"))),
            ("fast", t!("Fast (faster: {key})", key = self.cap("faster"))),
            ("faster", t!("Fastest (faster: {key})", key = self.cap("faster"))),
        ];
        let undo = sign("undo", Act::Do(Command::Undo), "undo")
            .tip(t!("Undo the last building ({key})", key = self.cap("undo")));
        let mut clock = vec![undo.wide(40).tall(30)];
        clock.extend(speeds.into_iter().enumerate().map(|(i, (name, tip))| {
            sign(name, Act::Speed(i), format!("speed{i}")).tip(tip).on(self.speed == i).wide(40).tall(30)
        }));
        clock
    }

    pub(crate) fn draw_side(&self, pen: &mut Pen, w: &World) {
        let (sw, sh) = self.units();
        let x0 = sw - SIDE;
        let side = rect(x0, 0, SIDE, sh);
        pen.p.frame("wood", side);
        pen.block(side);
        self.draw_minimap(pen, w);

        let label = t!("View: {name}", name = self.overlay.label());
        let views = mark(view_mark(self.overlay), &label, Act::Views, "views").tall(28).grow(1);
        let menu = sign("gear", Act::Dialog(Dialog::Pause), "menu").wide(38).tall(28);
        let top = vec![
            views.tip(t!("Look at the city another way ({key})", key = self.cap("views"))).on(self.views),
            menu.tip("Menu: save, load, options (Esc)"),
        ];

        let pages = self.page_marks(w);
        let cells = self.squares(w).into_iter().map(|(icon, act, key, tip, on)| slot(icon, act, key).tip(tip).on(on));
        let clock = self.clock_marks();
        let board = col(vec![
            row(top).gap(4),
            grid(5, pages.into()).gap(2).grow(1),
            grid(4, cells.collect()).gap(2).grow(1),
            grid(5, clock).gap(2).grow(1),
        ])
        .gap(5);
        let y = 126 + board.high(&pen.p, SIDE - 20);
        board.put(pen, rect(x0 + 10, 126, SIDE - 20, y - 126));

        self.draw_card(pen, w, rect(x0 + 10, y + 8, SIDE - 20, sh - y - 18));
        if let Some(c) = self.shelf {
            self.draw_shelf(pen, w, c, x0);
        }
        if self.views {
            let one = |o: Overlay| {
                let key = format!("view:{}", o.label());
                let mut tip = tr(self.legend(o)).into_owned();
                if let Some(id) = crate::keys::view_order(o) {
                    tip = format!("{tip} ({})", self.cap(id));
                }
                mark(view_mark(o), o.label(), Act::View(o), key).tip(tip).on(self.overlay == o)
            };
            let list = col(Overlay::ALL.into_iter().map(one).collect()).gap(1);
            self.drawer(pen, x0, 120, 212, "", list);
        }
    }
    /// A panel that opens beside the sidebar, near the height `y`.
    fn drawer(&self, pen: &mut Pen, x0: i32, y: i32, wide: i32, title: &str, body: Node) {
        let sh = self.units().1;
        let wide = wide.max(body.wish(&pen.p) + 28);
        let head = if title.is_empty() { 12 } else { 42 };
        let h = (body.high(&pen.p, wide - 28) + head + 14).min(sh - TOP - 10);
        let r = rect(x0 - wide - 4, y.min(sh - h - 6).max(TOP + 2), wide, h);
        pen.panel(r, "");
        line(Style::Head, INK, title)
            .mid()
            .put(pen, rect(r.x + 14, r.y + 12, wide - 28, if title.is_empty() { 0 } else { 26 }));
        pen.layer("drawer");
        scroll("drawer", body).put(pen, rect(r.x + 14, r.y + head, wide - 28, h - head - 14));
    }

    /// Below the controls: the thing in hand, the legend, or what to do now.
    fn draw_card(&self, pen: &mut Pen, w: &World, r: Rect) {
        if r.h < 60 {
            return;
        }
        pen.p.frame("tip", r);
        let small = |t: &str| words(Style::Small, INK, t);
        let parts = if let Some(Tool::Build(id)) = &self.tool {
            let d = &self.defs.buildings[self.defs.find(id).unwrap()];
            let mut cost = t!("{n} {n|shekel|shekels}", n = d.cost);
            if d.workers > 0 {
                cost += &t!(" · {n} {n|worker|workers}", n = d.workers);
            }
            vec![head(self.called(w, d)), words(Style::Bold, RED, cost), small(&d.text)]
        } else if self.tool == Some(Tool::Avenue) {
            let cost = t!("{n} {n|shekel|shekels} a tile", n = self.defs.rules.avenue_cost);
            vec![head("Avenue"), words(Style::Bold, RED, cost), small(AVENUE)]
        } else if let Some(Tool::Muster(_)) = &self.tool {
            let text = "Click where they should stand. They fight whoever comes within reach.";
            vec![head("Send the company"), small(text)]
        } else if self.overlay != Overlay::None {
            vec![head(self.overlay.label()), small(self.legend(self.overlay))]
        } else {
            let mut parts = match w.stage().filter(|_| !w.city.won) {
                Some((n, s)) => {
                    vec![words(Style::Head, INK, &s.name), line(Style::Small, FADED, self.stage_mark(w, n))]
                }
                None => vec![head(if w.city.won { "Goals reached" } else { "Goals" })],
            };
            let list = w.aims(&self.defs);
            if list.is_empty() {
                parts.push(small("None but your own."));
            }
            // Room for the longest number, so that all bars end at one line.
            let sum = |have: i64, want: i64| {
                let whole = format!("{}/{}", number(have), number(want));
                if pen.p.width(Style::Small, &whole) <= 58 { whole } else { words::progress(have, want) }
            };
            let room = list.iter().map(|(_, have, want)| pen.p.width(Style::Small, &sum(*have, *want))).max();
            for (text, have, want) in list {
                let done = have >= want;
                let part = bar((have * 100 / want.max(1)) as i32, if done { FULL } else { PART });
                let count = line(Style::Small, if done { GREEN } else { INK }, sum(have, want));
                parts.push(small(&text));
                parts.push(row(vec![part, count.right().wide(room.unwrap_or(0))]));
            }
            if let Some(how) = w.advice(&self.defs).filter(|_| !w.city.won) {
                parts.push(words(Style::Small, INK, how).pad(0, 6));
            }
            let used: i32 = parts.iter().map(|p| p.high(&pen.p, r.w - 20) + 1).sum();
            parts.extend(self.latest(pen, r.w - 20, r.h - 16 - used));
            parts
        };
        scroll("card", col(parts).gap(1)).put(pen, rect(r.x + 10, r.y + 8, r.w - 20, r.h - 16));
    }

    /// Whether the city can build anything of a kind.
    pub(crate) fn stocked(&self, w: &World, c: Category) -> bool {
        c == Category::Beauty || self.defs.buildings.iter().any(|b| b.category == c && w.usable(b))
    }
    /// What the city can build of a kind. What it cannot is left out.
    fn draw_shelf(&self, pen: &mut Pen, w: &World, c: Category, x0: i32) {
        let mut rows = vec![];
        let one = |icon: &str, name: Node<'static>, under: &str, cost: Node<'static>| {
            let text = col(vec![name, line(Style::Small, FADED, under)]).gap(0).grow(1);
            row(vec![picture(format!("icon/{icon}"), 44, 44), text, cost]).gap(6).pad(7, 4)
        };
        let face = |on: bool| if on { "slot_on" } else { "slot" };
        if c == Category::Beauty {
            let cost = line(Style::Bold, INK, self.defs.rules.avenue_cost.to_string());
            let on = self.tool == Some(Tool::Avenue);
            rows.push(
                one(
                    "avenue",
                    line(Style::Bold, INK, "Avenue"),
                    &t!("Along a road ({key})", key = self.cap("avenue")),
                    cost,
                )
                .face(face(on))
                .press(Act::Tool(Tool::Avenue), "tool:avenue", AVENUE),
            );
        }
        for d in self.defs.buildings.iter().filter(|b| b.category == c && w.usable(b)) {
            let tool = Tool::Build(d.id.clone());
            let on = self.tool.as_ref() == Some(&tool);
            let under = if d.granted {
                t!("{n} earned", n = w.honours())
            } else if d.workers > 0 {
                t!("{n} {n|worker|workers}", n = d.workers)
            } else {
                tr("No workers").into_owned()
            };
            let ink = if w.city.money >= d.cost { INK } else { RED };
            let cost = line(Style::Bold, ink, number(d.cost as i64));
            let name = line(Style::Bold, INK, self.called(w, d));
            let free =
                !d.granted || w.honours() as i64 > w.metric(&self.defs, &format!("count.{}", d.id), None).unwrap_or(0);
            let entry = one(&d.id, name, &under, cost).face(face(on));
            let key = format!("build:{}", d.id);
            rows.push(if free {
                entry.press(Act::Tool(tool), key, &d.text)
            } else {
                entry.press(Act::Nothing, key, &d.text).still()
            });
        }
        self.drawer(pen, x0, 180, 264, c.label(), col(rows).gap(2));
    }

    /// The latest news, as much as there is room for.
    fn latest<'a>(&self, pen: &Pen, wide: i32, room: i32) -> Vec<Node<'a>> {
        let mut parts = vec![space(0, 10), head("Latest news")];
        let mut left = room - parts.iter().map(|p| p.high(&pen.p, wide) + 1).sum::<i32>();
        // What still hangs over the city need not be said twice.
        for m in self.messages.iter().rev().filter(|m| m.left <= 0.0) {
            let text = words(Style::Small, if m.bad { RED } else { INK }, m.text.clone()).pad(0, 3);
            left -= text.high(&pen.p, wide) + 1;
            if left < 0 {
                break;
            }
            parts.push(match m.at {
                Some(p) => text.press(Act::Center(p), "latest", "Click to look there"),
                None => text,
            });
        }
        if parts.len() > 2 { parts } else { vec![] }
    }

    pub(crate) fn draw_news(&self, pen: &mut Pen, _: &World) {
        let mut y = TOP + 8;
        for m in self.messages.iter().rev().filter(|m| m.left > 0.0).take(4) {
            let (act, tip) = match m.at {
                Some(p) => (Act::Center(p), "Click to look there"),
                None => (Act::Open(Page::Messages), ""),
            };
            let mark = picture(if m.bad { "mark/problems" } else { "mark/messages" }, 28, 26);
            let text = line(Style::Body, if m.bad { RED } else { INK }, &m.text);
            let note = row(vec![mark, text]).gap(4).pad(5, 1).tall(28).face("tip").press(act, "news", tip);
            let wide = note.wish(&pen.p).min(self.field().w - 20);
            note.put(pen, rect(10, y, wide, 28));
            y += 32;
        }
    }
}
