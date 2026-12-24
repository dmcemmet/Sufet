//! The panel about one building or one person.
use crate::*;
use scene::*;
use sim::*;
use words::{t, tr};

impl Game {
    pub(crate) fn draw_info(&self, pen: &mut Pen, w: &World) {
        if self.page.is_some() {
            return;
        }
        if let Some(x) = self.walker.and_then(|id| w.walkers.get(id)) {
            self.draw_walker(pen, w, x);
        } else if let Some((id, b)) = self.selected.and_then(|id| Some((id, w.buildings.get(id)?))) {
            self.draw_building(pen, w, id, b);
        }
    }

    fn frame(&self, pen: &mut Pen, h: i32, title: &str) -> Rect {
        let r = rect(12, self.units().1 - h - 12, 396, h);
        pen.panel(r, title);
        pen.sign(rect(r.x + r.w - 40, r.y + 14, 26, 24), "close", Act::Deselect, "info:close", "Close (Esc)", false);
        r
    }

    fn draw_walker(&self, pen: &mut Pen, w: &World, x: &Walker) {
        let r = self.frame(pen, 176, x.full_name());
        let (tx, wide) = (r.x + 24, r.w - 48);
        let mut y = r.y + 56;
        let from = x
            .home
            .and_then(|h| w.buildings.get(h))
            .map(|b| t!("{who}, from the {house:low}", who = x.kind.label(), house = self.defs.b(b.def).name));
        pen.p.text(Style::Bold, tx, y, FADED, from.as_deref().unwrap_or(x.kind.label()));
        y += 26;
        y += pen.p.paragraph(Style::Body, tx, y, wide, INK, &t!("“{line}”", line = w.walker_line(&self.defs, x)));
        if let Some((g, n)) = x.cargo {
            pen.p.text(Style::Bold, tx, y + 6, INK, &t!("Carrying {n} {good:low}", n, good = g.label()));
        } else if let Some(k) = x.company.and_then(|c| w.company(c)) {
            let ready = !k.broken;
            pen.button(
                rect(tx, y + 4, 120, 26),
                "Send…",
                Act::Tool(Tool::Muster(k.id)),
                "info:muster",
                "Then click where they should stand",
                false,
                ready,
            );
            pen.button(
                rect(tx + 126, y + 4, 90, 26),
                "Home",
                Act::Do(Command::Muster { company: k.id, at: None }),
                "info:home",
                "",
                false,
                true,
            );
        } else if x.kind.is_roamer() {
            pen.p.text(Style::Small, tx, y + 6, FADED, &t!("Houses served on this round: {n}", n = x.served));
        }
    }

    fn draw_building(&self, pen: &mut Pen, w: &World, id: Id, b: &Building) {
        let d = self.defs.b(b.def);
        let reasons = w.explain(&self.defs, id);
        let mut texts: Vec<(String, Rgba)> = reasons
            .iter()
            .take(4)
            .map(|r| {
                (
                    r.text(),
                    if r.is_problem() {
                        RED
                    } else if *r == Reason::Working {
                        GREEN
                    } else {
                        INK
                    },
                )
            })
            .collect();
        if b.house.is_some() && w.house_stench(b) > 0 {
            texts.push(("The wind brings a stench here.".into(), RED));
        }
        let wide = 348;
        let lines: i32 = texts.iter().map(|t| pen.p.wrap(Style::Body, wide - 14, &t.0).len() as i32).sum();
        let house = b.house.as_ref().filter(|h| h.people > 0);
        let goods: Vec<Good> = match &d.kind {
            Kind::Store { food, .. } => Good::ALL.iter().copied().filter(|g| g.is_food() == *food).collect(),
            _ => vec![],
        };
        let held: Vec<Good> =
            if goods.is_empty() { Good::ALL.iter().copied().filter(|g| b.stock[g.i()] > 0).collect() } else { vec![] };
        let about = pen.p.wrap(Style::Small, wide, &d.text).len() as i32 * Style::Small.line();
        let posts = w.posts(&self.defs, b);
        // Workers are asked for here, unless the governor has closed the place.
        let work = posts > 0 || b.closed;
        let link = match d.kind {
            Kind::Dock => Some(("Trade…", Page::Trade, "info:trade", "Choose what to buy and sell")),
            Kind::Shipyard { war: true, .. } => {
                Some(("Nations…", Page::Routes, "info:nations", "Send your galleys to war"))
            }
            Kind::Shipyard { .. } => Some(("Routes…", Page::Routes, "info:routes", "Give your ships a route")),
            Kind::Barracks | Kind::Tower { .. } => {
                Some(("The army…", Page::Army, "info:army", "Raise and send companies"))
            }
            Kind::Temple { .. } => Some(("The gods…", Page::Gods, "info:gods", "Devotion and feasts")),
            Kind::Square => Some(("Festivals…", Page::Gods, "info:gods", "Choose a god and a day")),
            Kind::Service { walker: WalkerKind::Athlete | WalkerKind::Musician, .. } if w.games_open() => {
                Some(("The games…", Page::Voyages, "info:games", "Send a champion to Tyre"))
            }
            _ => None,
        };
        // Stages finished, and stages in all.
        let works = if let Kind::Monument { stages, .. } = &d.kind {
            Some((b.stage as i32, stages.len() as i32))
        } else {
            None
        };
        let water = matches!(d.kind, Kind::Cistern { .. }) as i32;
        let h = 72
            + lines * Style::Body.line()
            + if house.is_some() { 158 } else { about + 12 }
            + work as i32 * 30
            + goods.len() as i32 * 24
            + held.len() as i32 * 22
            + water * 26
            + (link.is_some()) as i32 * 36
            + works.is_some() as i32 * 26;
        let title = match house {
            Some(h) => &self.defs.tiers[h.tier as usize].name,
            None => self.called(w, d),
        };
        let r = self.frame(pen, h, title);
        let x = r.x + 24;
        let mut y = r.y + 56;
        for (t, c) in &texts {
            pen.p.text(Style::Body, x, y, *c, "•");
            y += pen.p.paragraph(Style::Body, x + 14, y, wide - 14, *c, t);
        }
        y += 6;
        if let Some(h) = house {
            let t = &self.defs.tiers[h.tier as usize];
            pen.row(x, y, 160, "People", &t!("{have} of {all}", have = h.people, all = t.people), INK);
            let c = if h.mood >= 0 { GREEN } else { RED };
            pen.row(x + 188, y, 160, "Mood", &format!("{:+}", h.mood), c);
            y += 22;
            let desire = w.house_desire(b);
            pen.row(x, y, 160, "Desirability", &desire.to_string(), if desire < 0 { RED } else { INK });
            pen.row(
                x + 188,
                y,
                160,
                "Tax a year",
                &(t.tax * w.city.tax_rate / 10 * h.people / t.people).to_string(),
                INK,
            );
            y += 26;
            let larder: Vec<String> = Good::ALL
                .iter()
                .filter(|g| h.stock[g.i()] > 0)
                .map(|g| format!("{} {}", h.stock[g.i()], words::low(&tr(g.label()))))
                .collect();
            let larder = if larder.is_empty() {
                "Nothing in the larder.".into()
            } else {
                t!("In the larder: {list}.", list = larder.join(", "))
            };
            y += pen.p.paragraph(Style::Small, x, y, wide, FADED, &larder) + 4;
            let well = w.has_well(b);
            let faith = footprint(b.at, b.size).any(|p| w.shrines[w.map.i(p)]);
            for (i, s) in Service::ALL.iter().enumerate() {
                let near = *s == Service::Sweet && well || *s == Service::Faith && faith;
                let on = h.services[s.i()] > 0 || near;
                let name = match s {
                    Service::Sweet if h.services[s.i()] == 0 && well => "Well",
                    Service::Faith => "Faith",
                    s => s.label(),
                };
                let (cx, y) = (x + i as i32 % 4 * 90, y + i as i32 / 4 * 24);
                pen.p.image(
                    if on { "sign/check" } else { "sign/close" },
                    cx,
                    y,
                    if on { WHITE } else { [255, 255, 255, 110] },
                );
                pen.p.text(Style::Small, cx + 23, y + 3, if on { INK } else { FADED }, name);
            }
            return;
        }
        if work {
            let c = if b.workers >= posts { GREEN } else { RED };
            pen.row(x, y + 3, 160, "Workers", &t!("{have} of {all}", have = b.workers, all = posts), c);
            let (name, tip) = if b.closed {
                ("Open again", "Let people work here")
            } else {
                ("Close down", "Stop the work and free its workers for other posts")
            };
            let act = Act::Do(Command::Close { at: b.at, closed: !b.closed });
            pen.button(rect(x + 188, y, 160, 26), name, act, "info:shut", tip, b.closed, true);
            y += 30;
        }
        if let Some((have, all)) = works {
            pen.p.text(Style::Body, x, y, INK, "Stages");
            pen.bar(rect(x + 70, y + 4, 180, 14), have * 100 / all, [150, 80, 140, 255]);
            pen.p.text_right(Style::Bold, x + wide, y, INK, &format!("{have}/{all}"));
            y += 26;
        }
        if let Kind::Cistern { capacity, .. } = d.kind {
            pen.p.text(Style::Body, x, y, INK, "Water");
            pen.bar(rect(x + 70, y + 4, 180, 14), b.water * 100 / capacity, [70, 150, 200, 255]);
            pen.p.text_right(Style::Bold, x + wide, y, INK, &format!("{}/{}", b.water, capacity));
            y += 26;
        }
        for g in held {
            pen.row(x, y, 200, g.label(), &b.stock[g.i()].to_string(), INK);
            y += 22;
        }
        for g in goods {
            pen.p.text(Style::Small, x, y + 2, INK, g.label());
            pen.p.text_right(Style::Bold, x + 122, y + 1, INK, &b.stock[g.i()].to_string());
            for (i, (o, name, tip)) in [
                (Order::Accept, "Accept", "Take what is brought"),
                (Order::Refuse, "Refuse", "Take no more"),
                (Order::Fetch, "Fetch", "Send a donkey to bring it from other stores"),
                (Order::Empty, "Empty", "Send it away to other stores"),
            ]
            .into_iter()
            .enumerate()
            {
                let act = Act::Do(Command::Order { at: b.at, good: g, order: o });
                let key = format!("order:{g:?}:{name}").to_lowercase();
                pen.button(rect(x + 128 + i as i32 * 56, y, 54, 22), name, act, &key, tip, b.orders[g.i()] == o, true);
            }
            y += 24;
        }
        if let Some((name, page, key, tip)) = link {
            pen.button(rect(x, y, 180, 28), name, Act::Open(page), key, tip, false, true);
            y += 36;
        }
        pen.p.paragraph(Style::Small, x, y + 2, wide, FADED, &d.text);
    }
}
