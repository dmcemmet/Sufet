//! Full pages: overview, labour, people, treasury, trade, stores, messages, help.
use crate::*;
use scene::*;
use sim::*;

const HELP: &[(&str, &str)] = &[
    (
        "Streets carry everything",
        "Workers, carts, water and food all travel by road. A building needs a road beside it that leads to houses; a house needs one within two tiles.",
    ),
    (
        "Patrols",
        "Bazaar sellers, water carriers, priestesses, watchmen, masons and clerks walk the streets and serve houses within two tiles. At a crossing they take the way they have used least lately, so every street gets its turn. Click the building to see its next two rounds in yellow and blue.",
    ),
    (
        "Short loops work best",
        "Many branches make a long wait between visits. Keep a quarter small, with few crossings, or set a gatepost: patrols turn back there, while carts and travellers go through.",
    ),
    (
        "People come and go",
        "Settlers come while the city's mood is fair and homes are empty. Work for all, food, fair tax and wages keep it so. The angriest leave first.",
    ),
    (
        "Stores",
        "Each store can accept, refuse, fetch or empty each kind of goods. A storehouse bay holds one kind at a time. Exports leave from the storehouses.",
    ),
    (
        "Keys",
        "R road · H house · X clear · U undo · Space pause · 1 2 3 speed · + - or wheel zoom · W A S D or arrows move · Tab views · F5 quick save · F9 quick load · Esc back. Drag with the right button to move the view.",
    ),
];

impl Game {
    pub(crate) fn draw_page(&self, pen: &mut Pen, w: &World, page: Page) {
        let (sw, sh) = self.units();
        let (pw, ph) = ((sw - SIDE - 24).min(764), (sh - TOP - 24).min(620));
        let r = rect((sw - SIDE - pw) / 2, TOP + (sh - TOP - ph) / 2, pw, ph);
        let title = match page {
            Page::Overview => "Overview",
            Page::Labour => "Labour",
            Page::People => "People",
            Page::Treasury => "Treasury",
            Page::Trade => "Trade",
            Page::Stores => "Stores",
            Page::Messages => "Messages",
            Page::Help => "How a city works",
        };
        pen.panel(r, title);
        pen.sign(rect(r.x + r.w - 44, r.y + 14, 28, 26), "close", Act::Back, "page:close", "Close (Esc)", false);
        let b = rect(r.x + 28, r.y + 62, r.w - 56, r.h - 84);
        match page {
            Page::Overview => self.page_overview(pen, w, b),
            Page::Labour => self.page_labour(pen, w, b),
            Page::People => self.page_people(pen, w, b),
            Page::Treasury => self.page_treasury(pen, w, b),
            Page::Trade => self.page_trade(pen, w, b),
            Page::Stores => self.page_stores(pen, w, b),
            Page::Messages => self.page_messages(pen, w, b),
            Page::Help => {
                let mut y = b.y;
                for (h, t) in HELP {
                    pen.p.text(Style::Head, b.x, y, INK, h);
                    y += 24 + pen.p.paragraph(Style::Body, b.x, y + 24, b.w, INK, t) + 8;
                }
            }
        }
    }

    fn page_overview(&self, pen: &mut Pen, w: &World, r: Rect) {
        let mut y = r.y;
        let half = (r.w - 30) / 2;
        // Left: goals. Right: demands.
        pen.p.text(Style::Head, r.x, y, INK, "Goals");
        pen.p.text(Style::Head, r.x + half + 30, y, INK, "Demands");
        y += 28;
        let mut gy = y;
        let goals = w.progress(&self.defs);
        if goals.is_empty() {
            pen.p.text(Style::Body, r.x, gy, FADED, "None but your own.");
            gy += 24;
        }
        for (t, have, want) in goals {
            let done = have >= want;
            pen.row(r.x, gy, half, &t, &format!("{} / {}", number(have), number(want)), if done { GREEN } else { INK });
            pen.bar(
                rect(r.x, gy + 22, half, 10),
                (have * 100 / want.max(1)) as i32,
                if done { [92, 150, 60, 255] } else { [206, 150, 50, 255] },
            );
            gy += 38;
        }
        let dx = r.x + half + 30;
        let mut dy = y;
        if w.city.asked.is_empty() {
            pen.p.text(Style::Body, dx, dy, FADED, "Nobody is waiting on you.");
            dy += 24;
        }
        for (i, a) in w.city.asked.iter().enumerate() {
            let d = &w.scenario.demands[a.demand as usize];
            pen.p.text(Style::Bold, dx, dy, INK, &d.from);
            dy += 20 + pen.p.paragraph(Style::Small, dx, dy + 20, half, INK, &d.text);
            let months = (a.due.saturating_sub(w.tick)).div_ceil(DAYS_PER_MONTH * TICKS_PER_DAY);
            let have = w.stored(&self.defs, d.good);
            let line = format!(
                "{} of {} {} · {months} months left{}",
                have.min(d.loads * LOAD),
                d.loads * LOAD,
                d.good.label().to_lowercase(),
                if d.pay > 0 { format!(" · pays {}", d.pay) } else { String::new() }
            );
            pen.p.text(Style::Small, dx, dy + 2, FADED, &line);
            pen.button(
                rect(dx, dy + 22, 130, 26),
                "Send it",
                Act::Do(Command::Send { demand: i }),
                &format!("send{i}"),
                "Goods leave from the storehouses",
                false,
                have >= d.loads * LOAD,
            );
            dy += 58;
        }
        y = gy.max(dy) + 10;
        pen.p.text(Style::Head, r.x, y, INK, "Troubles");
        y += 28;
        // Group equal complaints: one line for ten thirsty houses.
        let mut found: Vec<(String, String, i32, Pos, bool)> = vec![];
        for (id, b) in w.buildings.iter() {
            let d = self.defs.b(b.def);
            let Some(why) = w.explain(&self.defs, id).into_iter().find(Reason::is_problem) else { continue };
            // Counts differ from house to house; the need is what matters.
            let text = match &why {
                Reason::ShortOfWorkers { .. } => "Short of workers.".into(),
                Reason::Losing { need, .. } => Reason::Wants { need: *need, tier: String::new() }
                    .text()
                    .replace("To become a : ", "Going without "),
                r => r.text(),
            };
            let name = if b.house.is_some() { "House".to_string() } else { d.name.clone() };
            match found.iter_mut().find(|f| f.0 == name && f.1 == text) {
                Some(f) => f.2 += 1,
                None => found.push((name, text, 1, b.at, why == Reason::OnFire)),
            }
        }
        found.sort_by_key(|f| (!f.4, -f.2));
        if found.is_empty() {
            pen.p.text(Style::Body, r.x, y, GREEN, "None that anyone will admit to.");
        }
        let rows = ((r.y + r.h - y) / 26).max(0) as usize;
        for (name, text, n, at, _) in found.into_iter().take(rows) {
            let line = rect(r.x - 6, y - 2, r.w + 12, 25);
            if pen.over(line) {
                pen.p.fill(line, [200, 150, 60, 70]);
            }
            pen.p.text(Style::Bold, r.x, y, INK, &if n > 1 { format!("{name} × {n}") } else { name });
            pen.p.text(Style::Body, r.x + 170, y, RED, &text);
            pen.hit(line, Act::Center(at), "trouble", "Click to look there");
            y += 26;
        }
    }

    fn page_labour(&self, pen: &mut Pen, w: &World, r: Rect) {
        let c = &w.city;
        let mut y = r.y;
        let line = format!(
            "{} people can work. {} posts are open, and {} are filled. {}% have no work.",
            number(c.workforce as i64),
            c.jobs,
            c.employed,
            w.jobless_percent()
        );
        y += pen.p.paragraph(Style::Body, r.x, y, r.w, INK, &line) + 4;
        y += pen.p.paragraph(
            Style::Small,
            r.x,
            y,
            r.w,
            FADED,
            "Sectors at the top are staffed first. Move the ones the city cannot do without upwards.",
        ) + 10;
        for (i, s) in c.priorities.iter().enumerate() {
            let (mut have, mut need) = (0, 0);
            for (_, b) in w.buildings.iter().filter(|(_, b)| self.defs.b(b.def).sector == Some(*s)) {
                have += b.workers;
                need += self.defs.b(b.def).workers;
            }
            pen.p.text(Style::Bold, r.x, y + 3, INK, &format!("{}. {}", i + 1, s.label()));
            let short = have < need;
            pen.bar(
                rect(r.x + 230, y + 7, 200, 14),
                if need > 0 { have * 100 / need } else { 0 },
                if short { [200, 90, 50, 255] } else { [110, 150, 70, 255] },
            );
            pen.p.text_right(
                Style::Body,
                r.x + 510,
                y + 3,
                if short { RED } else { INK },
                &format!("{have} of {need}"),
            );
            for (j, (sign, rank, tip)) in
                [("up", i.wrapping_sub(1), "Staff this sooner"), ("down", i + 1, "Staff this later")]
                    .into_iter()
                    .enumerate()
            {
                if rank < Sector::N {
                    let act = Act::Do(Command::Priority { sector: *s, rank });
                    pen.sign(
                        rect(r.x + 540 + j as i32 * 36, y, 32, 26),
                        sign,
                        act,
                        &format!("{sign}:{s:?}").to_lowercase(),
                        tip,
                        false,
                    );
                }
            }
            y += 34;
        }
        y += 12;
        pen.p.text(Style::Bold, r.x, y + 2, INK, "Wages");
        let set = |d: i32| Act::Do(Command::Wage { rate: c.wage + d });
        pen.stepper(r.x + 230, y, 200, &format!("{} a year", c.wage), set(-5), set(5), "wage");
        pen.p.text(
            Style::Small,
            r.x + 450,
            y + 4,
            FADED,
            &format!("for ten workers. The king pays {}.", self.defs.rules.wage),
        );
    }

    /// A line of history with its scale.
    fn chart(&self, pen: &mut Pen, r: Rect, title: &str, values: &[i32], c: Rgba) {
        pen.p.text(Style::Bold, r.x, r.y, INK, title);
        let g = rect(r.x, r.y + 22, r.w, r.h - 22);
        pen.p.fill(g, [226, 208, 164, 255]);
        pen.p.outline(g, [150, 112, 62, 255]);
        let lo = values.iter().copied().min().unwrap_or(0).min(0);
        let hi = values.iter().copied().max().unwrap_or(1).max(lo + 10);
        let y = |v: i32| g.y + g.h - 3 - ((v - lo) as i64 * (g.h - 6) as i64 / (hi - lo) as i64) as i32;
        pen.p.fill(rect(g.x + 1, y(0), g.w - 2, 1), [150, 112, 62, 160]);
        let n = values.len();
        for px in 0..g.w - 2 {
            if n < 2 {
                break;
            }
            let v = |px: i32| values[px as usize * (n - 1) / (g.w - 3) as usize];
            let (a, b) = (y(v(px)), y(v((px + 1).min(g.w - 3))));
            pen.p.fill(rect(g.x + 1 + px, a.min(b), 1, (a - b).abs().max(1) + 1), c);
        }
        pen.p.text_right(
            Style::Small,
            r.x + r.w,
            r.y + 2,
            FADED,
            &format!("{} to {}", number(lo as i64), number(hi as i64)),
        );
    }

    fn page_people(&self, pen: &mut Pen, w: &World, r: Rect) {
        let c = &w.city;
        let half = (r.w - 34) / 2;
        let h = &c.history;
        let recent = &h[h.len().saturating_sub(120)..];
        self.chart(
            pen,
            rect(r.x, r.y, half, 130),
            "People",
            &recent.iter().map(|m| m.people).collect::<Vec<_>>(),
            BLUE,
        );
        self.chart(
            pen,
            rect(r.x + half + 34, r.y, half, 130),
            "Mood",
            &recent.iter().map(|m| m.mood).collect::<Vec<_>>(),
            RED,
        );
        let mut y = r.y + 144;
        let draw = match w.attraction() {
            0 => "The city has a bad name. Nobody new will come.".to_string(),
            100 => "The city has a good name. Settlers come as fast as there are homes for them.".into(),
            n => format!("Word of the city is mixed. {n}% of the settlers who might come do."),
        };
        y += pen.p.paragraph(Style::Body, r.x, y, r.w, INK, &draw) + 10;
        pen.p.text(Style::Head, r.x, y, INK, "Homes");
        pen.p.text(Style::Head, r.x + half + 34, y, INK, "What moves the mood");
        y += 28;
        let mut hy = y;
        for (i, t) in self.defs.tiers.iter().enumerate() {
            let homes = || {
                w.buildings
                    .iter()
                    .filter_map(|(_, b)| b.house.as_ref())
                    .filter(|h| h.people > 0 && h.tier as usize == i)
            };
            pen.row(r.x, hy, half - 60, &t.name, &homes().count().to_string(), INK);
            pen.p.text_right(Style::Small, r.x + half, hy + 2, FADED, &number(homes().map(|h| h.people as i64).sum()));
            hy += 23;
        }
        let empty = w.buildings.iter().filter(|(_, b)| b.house.as_ref().is_some_and(|h| h.people == 0)).count();
        pen.row(r.x, hy, half - 60, "Empty plots", &empty.to_string(), FADED);
        for m in MoodCause::ALL {
            let v = c.causes[m.i()];
            if v != 0 {
                pen.row(r.x + half + 34, y, half, m.label(), &format!("{v:+}"), if v > 0 { GREEN } else { RED });
                y += 23;
            }
        }
    }

    fn page_treasury(&self, pen: &mut Pen, w: &World, r: Rect) {
        let c = &w.city;
        let (a, b) = (r.x + 330, r.x + 460);
        let mut y = r.y;
        pen.p.text_right(Style::Bold, a, y, FADED, "Last year");
        pen.p.text_right(Style::Bold, b, y, FADED, "This year");
        y += 26;
        let row = |pen: &mut Pen, y: i32, name: &str, l: i32, t: i32, bold: bool| {
            let s = if bold { Style::Bold } else { Style::Body };
            pen.p.text(s, r.x, y, INK, name);
            for (x, v) in [(a, l), (b, t)] {
                pen.p.text_right(s, x, y, if v < 0 { RED } else { INK }, &number(v as i64));
            }
        };
        let (l, t) = (&c.last_year, &c.this_year);
        for (n, l, t) in [
            ("Taxes", l.taxes, t.taxes),
            ("Sales abroad", l.exports, t.exports),
            ("Purchases abroad", -l.imports, -t.imports),
            ("Wages", -l.wages, -t.wages),
            ("Building", -l.building, -t.building),
            ("Interest on debt", -l.interest, -t.interest),
            ("Stolen", -l.theft, -t.theft),
        ] {
            row(pen, y, n, l, t, false);
            y += 23;
        }
        pen.p.fill(rect(r.x, y + 1, b - r.x, 1), FADED);
        row(pen, y + 5, "Balance", l.net(), t.net(), true);
        y += 46;
        pen.p.text(Style::Bold, r.x, y + 2, INK, "Tax");
        let set = |d: i32| Act::Do(Command::Tax { rate: c.tax_rate + d });
        pen.stepper(r.x + 130, y, 200, &format!("{}%", c.tax_rate), set(-1), set(1), "tax");
        let homes = || w.buildings.iter().filter_map(|(_, b)| b.house.as_ref()).filter(|h| h.people > 0);
        let due: i32 = homes().map(|h| h.tax_due).sum::<i32>() / 100;
        pen.p.text(
            Style::Small,
            r.x + 350,
            y + 4,
            FADED,
            &format!("{} shekels wait to be collected.", number(due as i64)),
        );
        y += 34;
        pen.p.text(Style::Bold, r.x, y + 2, INK, "Wages");
        let set = |d: i32| Act::Do(Command::Wage { rate: c.wage + d });
        pen.stepper(r.x + 130, y, 200, &c.wage.to_string(), set(-5), set(5), "wage");
        let bill = c.employed * c.wage / 10;
        pen.p.text(
            Style::Small,
            r.x + 350,
            y + 4,
            FADED,
            &format!("{} shekels a year at this rate.", number(bill as i64)),
        );
        y += 42;
        let h = &c.history;
        let recent: Vec<i32> = h[h.len().saturating_sub(120)..].iter().map(|m| m.money).collect();
        self.chart(
            pen,
            rect(r.x, y, r.w, (r.y + r.h - y).clamp(60, 160)),
            "Silver over ten years",
            &recent,
            [150, 104, 30, 255],
        );
    }

    fn page_trade(&self, pen: &mut Pen, w: &World, r: Rect) {
        let c = &w.city;
        let docks = w.buildings.iter().filter(|(_, b)| self.defs.b(b.def).kind == Kind::Dock).count();
        let mut y = r.y;
        let intro = if docks == 0 {
            "Merchants need a trade dock. They call from April to October, and trade in whole loads of 100."
        } else {
            "Ships call from April to October. Porters carry goods between the dock and your storehouses, in whole loads of 100."
        };
        y += pen.p.paragraph(Style::Body, r.x, y, r.w, if docks == 0 { RED } else { INK }, intro) + 12;
        let cols = [0, 112, 190, 262, 344];
        for (x, t) in cols.iter().zip(["Goods", "In store", "They pay", "They ask", "This year"]) {
            pen.p.text(Style::Small, r.x + x, y, FADED, t);
        }
        y += 22;
        for m in &self.defs.rules.market {
            let i = m.good.i();
            pen.p.text(Style::Bold, r.x, y + 3, INK, m.good.label());
            let values = [
                number(w.stored(&self.defs, m.good) as i64),
                m.sell.to_string(),
                m.buy.to_string(),
                format!("{}/{}", c.traded[i] / LOAD, m.quota),
            ];
            for (x, v) in cols[1..].iter().zip(values) {
                pen.p.text(Style::Body, r.x + x, y + 3, INK, &v);
            }
            for (j, (mode, name, tip)) in [
                (Trade::None, "Neither", "Do not trade"),
                (Trade::Export, "Sell", "Sell whatever is above the level kept"),
                (Trade::Import, "Buy", "Buy up to the level kept"),
            ]
            .into_iter()
            .enumerate()
            {
                let act = Act::Do(Command::Trade { good: m.good, mode, level: c.level[i] });
                let key = format!("trade:{:?}:{name}", m.good).to_lowercase();
                pen.button(rect(r.x + 416 + j as i32 * 66, y, 64, 26), name, act, &key, tip, c.trade[i] == mode, true);
            }
            y += 30;
            if c.trade[i] != Trade::None {
                let set =
                    |d: i32| Act::Do(Command::Trade { good: m.good, mode: c.trade[i], level: (c.level[i] + d).max(0) });
                pen.p.text_right(
                    Style::Small,
                    r.x + 410,
                    y + 4,
                    FADED,
                    if c.trade[i] == Trade::Export { "Sell only above" } else { "Buy until there are" },
                );
                pen.stepper(
                    r.x + 416,
                    y,
                    196,
                    &c.level[i].to_string(),
                    set(-100),
                    set(100),
                    &format!("level:{:?}", m.good).to_lowercase(),
                );
                y += 30;
            }
            y += 6;
        }
        y += 6;
        pen.p.paragraph(Style::Small, r.x, y, r.w, FADED, "Finished goods earn several times what raw ones do. “This year” counts loads against the most that merchants will take.");
    }

    fn page_stores(&self, pen: &mut Pen, w: &World, r: Rect) {
        let c = &w.city;
        let years = (w.tick / TICKS_PER_DAY) as i64;
        let year = |n: i32| number(n as i64 * DAYS_PER_YEAR as i64 / years.max(1));
        let mut y = r.y;
        let cols = [130, 230, 340, 450, 560];
        for (x, t) in cols.iter().zip(["In store", "Made a year", "Used a year", "Sold", "Bought"]) {
            pen.p.text(Style::Small, r.x + x, y, FADED, t);
        }
        y += 22;
        for g in Good::ALL {
            let i = g.i();
            pen.p.text(Style::Bold, r.x, y, INK, g.label());
            let v = [
                number(w.stored(&self.defs, *g) as i64),
                year(c.made[i]),
                year(c.used[i]),
                number(c.exported[i] as i64),
                number(c.imported[i] as i64),
            ];
            for (x, v) in cols.iter().zip(v) {
                pen.p.text(Style::Body, r.x + x, y, INK, &v);
            }
            y += 25;
        }
        let food: i32 = Good::ALL.iter().filter(|g| g.is_food()).map(|g| w.stored(&self.defs, *g)).sum();
        let eaters: i32 =
            w.buildings.iter().filter_map(|(_, b)| b.house.as_ref()).filter(|h| h.tier >= 2).map(|h| h.people).sum();
        let months = food * 12 / (eaters * self.defs.rules.food_use).max(1);
        y += 8;
        let line = if eaters == 0 {
            "Nobody here depends on the bazaar for food yet.".into()
        } else {
            format!("The granaries hold food for {months} months.")
        };
        pen.p.text(Style::Bold, r.x, y, if eaters > 0 && months < 3 { RED } else { INK }, &line);
        y += 34;
        pen.p.text(Style::Head, r.x, y, INK, "Granaries and storehouses");
        y += 28;
        let rows = ((r.y + r.h - y) / 27).max(0) as usize;
        for (_, b) in
            w.buildings.iter().filter(|(_, b)| matches!(self.defs.b(b.def).kind, Kind::Store { .. })).take(rows)
        {
            let d = self.defs.b(b.def);
            let Kind::Store { capacity, .. } = d.kind else { continue };
            let sum: i32 = b.stock.iter().sum();
            pen.p.text(Style::Body, r.x, y, INK, &d.name);
            pen.bar(rect(r.x + 130, y + 4, 180, 14), sum * 100 / capacity, [206, 150, 50, 255]);
            let list: Vec<String> = Good::ALL
                .iter()
                .filter(|g| b.stock[g.i()] > 0)
                .map(|g| format!("{} {}", g.label(), b.stock[g.i()]))
                .collect();
            pen.p.text(Style::Small, r.x + 324, y + 2, FADED, &list.join(", "));
            pen.hit(rect(r.x, y - 2, r.w, 25), Act::Center(b.at), "store", "Click to look there");
            y += 27;
        }
    }

    fn page_messages(&self, pen: &mut Pen, w: &World, r: Rect) {
        if self.messages.is_empty() {
            pen.p.text(Style::Body, r.x, r.y, FADED, "No news yet.");
        }
        let mut y = r.y;
        for m in self.messages.iter().rev().take((r.h / 27) as usize) {
            let day = m.tick / TICKS_PER_DAY;
            let year = (w.scenario.year as u64).saturating_sub(day / DAYS_PER_YEAR);
            let when = format!("{} {year}", MONTHS[(day / DAYS_PER_MONTH % 12) as usize]);
            let line = rect(r.x - 6, y - 3, r.w + 12, 26);
            if m.at.is_some() && pen.over(line) {
                pen.p.fill(line, [200, 150, 60, 70]);
            }
            pen.p.text(Style::Small, r.x, y + 2, FADED, &when);
            pen.p.text(Style::Body, r.x + 90, y, if m.bad { RED } else { INK }, &m.text);
            if let Some(p) = m.at {
                pen.hit(line, Act::Center(p), "message", "Click to look there");
            }
            y += 27;
        }
    }
}
