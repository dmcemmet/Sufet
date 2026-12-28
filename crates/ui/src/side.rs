//! The sidebar, the top bar and the news.
use crate::advisors::*;
use crate::*;
use scene::*;
use sim::*;
use words::{t, tr};
mod minimap;
mod tools;
mod top;

impl Game {
    /// What the colours of a view mean.
    fn legend(&self, o: Overlay) -> &'static str {
        o.legend(self.profile.settings.safe_colours)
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

    /// The ground of the sidebar, with the small map.
    pub(crate) fn sidebar(&self, pen: &mut Pen, w: &World) {
        let (sw, sh) = self.units();
        let side = rect(sw - SIDE, 0, SIDE, sh);
        pen.p.frame("wood", side);
        pen.block(side);
        self.draw_minimap(pen, w);
    }
    /// Puts the controls below the small map, and says where the card goes.
    pub(crate) fn lay_controls(&self, pen: &mut Pen, board: Node) -> Rect {
        let (sw, sh) = self.units();
        let (x, wide) = (sw - SIDE + 10, SIDE - 20);
        let y = 126 + board.high(&pen.p, wide);
        board.put(pen, rect(x, 126, wide, y - 126));
        rect(x, y + 8, wide, sh - y - 18)
    }

    pub(crate) fn draw_side(&self, pen: &mut Pen, w: &World) {
        let x0 = self.units().0 - SIDE;
        self.sidebar(pen, w);
        let label = t!("View: {name}", name = self.overlay.label());
        let views = mark(self.overlay.mark(), &label, Act::Views, "views").tall(28).grow(1);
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
        let card = self.lay_controls(pen, board);
        self.draw_card(pen, w, card);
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
                mark(o.mark(), o.label(), Act::View(o), key).tip(tip).on(self.overlay == o)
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
            vec![head("Avenue"), words(Style::Bold, RED, cost), small(tools::AVENUE)]
        } else if self.tool == Some(Tool::Bridge) {
            let cost = t!("{n} {n|shekel|shekels} a tile", n = self.defs.rules.bridge_cost);
            vec![head("Bridge"), words(Style::Bold, RED, cost), small(tools::BRIDGE)]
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

    /// The latest news, as much as there is room for.
    fn latest<'a>(&self, pen: &Pen, wide: i32, room: i32) -> Vec<Node<'a>> {
        let mut parts = vec![space(0, 10), head("Latest news")];
        let mut left = room - parts.iter().map(|p| p.high(&pen.p, wide) + 1).sum::<i32>();
        // What still hangs over the city need not be said twice.
        for (i, m) in self.messages.iter().rev().enumerate().filter(|(_, m)| m.left <= 0.0) {
            let text = words(Style::Small, if m.bad { RED } else { INK }, m.text.clone()).pad(0, 3);
            left -= text.high(&pen.p, wide) + 1;
            if left < 0 {
                break;
            }
            parts.push(match m.at {
                Some(p) => text.press(Act::Center(p), format!("latest:{i}"), "Click to look there"),
                None => text,
            });
        }
        if parts.len() > 2 { parts } else { vec![] }
    }

    pub(crate) fn draw_news(&self, pen: &mut Pen, _: &World) {
        let mut y = TOP + 8;
        for (i, m) in self.messages.iter().rev().enumerate().filter(|(_, m)| m.left > 0.0).take(4) {
            let (act, tip) = match m.at {
                Some(p) => (Act::Center(p), "Click to look there"),
                None => (Act::Open(Page::Messages), ""),
            };
            let mark = picture(if m.bad { "mark/problems" } else { "mark/messages" }, 28, 26);
            let text = line(Style::Body, if m.bad { RED } else { INK }, &m.text);
            let note = row(vec![mark, text]).gap(4).pad(5, 1).tall(28).face("tip").press(act, format!("news:{i}"), tip);
            let wide = note.wish(&pen.p).min(self.field().w - 20);
            note.put(pen, rect(10, y, wide, 28));
            y += 32;
        }
    }
}
