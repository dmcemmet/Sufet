//! Full pages: overview, labour, people, treasury, trade, stores, messages, help.
use crate::*;
use scene::*;
use sim::*;
use words::{t, tr};

const HELP: &[(&str, &str)] = &[
    (
        "Streets carry everything",
        "Workers, carts, water and food all travel by road. A building needs a road beside it that leads to houses; a house needs one within two tiles.",
    ),
    (
        "Patrols",
        "Sellers, water carriers, priestesses, watchmen and the rest walk the streets and serve houses within two tiles. At a crossing they take the way used least lately. Click a building to see its next two rounds.",
    ),
    (
        "Short loops work best",
        "Many branches make a long wait between visits. Keep a quarter small, or set a gatepost: patrols turn back there, while carts and travellers go through.",
    ),
    (
        "People come and go",
        "Settlers come while the mood is fair and homes are empty. Work, food, fair tax and pleasant streets keep it so. Industry, and above all stench, spoils it.",
    ),
    (
        "Better houses",
        "Houses grow by themselves as they get water, food, faith, wares, culture and beauty. The great families want plots of their own in a fine quarter; they pay well and do no work.",
    ),
    (
        "Culture",
        "Music, letters, games and banquets are four kinds. The better the house, the more kinds it wants. Courts and banquet halls stay empty until a school sends them somebody.",
    ),
    (
        "Trade",
        "Open routes on the world page. Ships need a dock and sail from April to October; caravans come to a storehouse all year. Your own ships, from a shipyard, get better prices.",
    ),
    (
        "Over the water",
        "Two ferry landings that face each other across the sea join their roads. Water boats fill a tank from a spring under the sea, where there is no rain or well.",
    ),
    (
        "Metals",
        "Copper and a little tin make bronze; iron ore and timber make iron. Smiths turn either into weapons. Silver ore becomes money. There is no tin in these hills.",
    ),
    (
        "The gods",
        "Each god with a temple grows fond of the city, and gives a blessing above 60. Feasts help; the larger ones need a festival square and months of preparation. Large cities need more temples, or a great one.",
    ),
    (
        "Nations",
        "Friends trade, and help if they like you well; gifts and kept promises please them. Rivals close their markets and may come with an army. An overlord wants tribute every year, and a vassal pays it.",
    ),
    (
        "Voyages",
        "With a ship of your own you can found colonies and look for new lands: see Voyages, on the world page. A colony trades and sends silver each year, but one that is forgotten breaks away.",
    ),
    (
        "War abroad",
        "Send companies from the world page to conquer a land or plunder its goods. Over the sea each needs a war galley from the ship sheds. Attack a friend, and all the others will hear of it.",
    ),
    (
        "War",
        "Raiders are seen months ahead. Pay them, bow to them, or raise companies in a barracks and send them out from the army page. An army that reaches the counting house takes the city; twice, and it is lost.",
    ),
    (
        "Great works",
        "Monuments rise in stages. Each stage needs stone, timber or finer things from the storehouses, and many hands.",
    ),
    (
        "Keys",
        "R road · H house · V avenue · X clear · U undo · Space pause · 1 2 3 speed · + - or wheel zoom · W A S D or arrows move · Tab views · F5 save · F9 load · Shift with F2, F3 or F4 marks a place, and the key alone goes back to it · Esc back. Two fingers on a touchpad or the right button move the view; Options can change that.",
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
            Page::Routes => "The known world",
            Page::Voyages => "Voyages and games",
            Page::Gods => "The gods",
            Page::Army => "The army",
            Page::Stores => "Stores",
            Page::Messages => "Messages",
            Page::Help => "How a city works",
        };
        pen.panel(r, title);
        pen.sign(rect(r.x + r.w - 44, r.y + 14, 28, 26), "close", Act::Back, "page:close", "Close (Esc)", false);
        let b = rect(r.x + 28, r.y + 62, r.w - 56, r.h - 84);
        if matches!(page, Page::Routes | Page::Voyages) {
            for (i, (p, name, key)) in
                [(Page::Routes, "Nations", "world:nations"), (Page::Voyages, "Voyages", "world:voyages")]
                    .into_iter()
                    .enumerate()
            {
                let at = rect(r.x + 28 + i as i32 * 108, r.y + 14, 104, 26);
                let act = if p == page { Act::Nothing } else { Act::Open(p) };
                pen.button(at, name, act, key, "", p == page, true);
            }
        }
        match page {
            Page::Overview => self.page_overview(pen, w, b),
            Page::Labour => self.page_labour(pen, w, b),
            Page::People => self.page_people(pen, w, b),
            Page::Treasury => self.page_treasury(pen, w, b),
            Page::Trade => self.page_trade(pen, w, b),
            Page::Routes => self.page_routes(pen, w, b),
            Page::Voyages => self.page_voyages(pen, w, b),
            Page::Gods => self.page_gods(pen, w, b),
            Page::Army => self.page_army(pen, w, b),
            Page::Stores => self.page_stores(pen, w, b),
            Page::Messages => self.page_messages(pen, w, b),
            Page::Help => {
                let wide = (b.w - 28) / 2;
                let half = HELP.len().div_ceil(2);
                for (i, name) in ["The city", "The world"].into_iter().enumerate() {
                    let r = rect(b.x + i as i32 * 168, b.y, 160, 28);
                    pen.button(r, name, Act::Leaf(i), &format!("leaf{i}"), "", self.leaf == i, true);
                }
                let leaf = HELP.chunks(half).nth(self.leaf).unwrap_or(&[]);
                for (i, col) in leaf.chunks(half.div_ceil(2)).enumerate() {
                    let (x, mut y) = (b.x + i as i32 * (wide + 28), b.y + 44);
                    for (h, t) in col {
                        pen.p.text(Style::Bold, x, y, RED, h);
                        y += 21 + pen.p.paragraph(Style::Small, x, y + 21, wide, INK, t) + 10;
                    }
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
            let (want, good) = (d.loads * LOAD, d.good.label());
            let mut line = t!(
                "{have} of {want} {good:low} · {n} {n|month|months} left",
                have = have.min(want),
                want,
                good,
                n = months
            );
            if d.pay > 0 {
                line += &t!(" · pays {pay}", pay = d.pay);
            }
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
        if w.has_king() {
            let favour = w.city.favour;
            pen.row(dx, dy, half, "The king's favour", &favour.to_string(), if favour < 30 { RED } else { INK });
            pen.bar(rect(dx, dy + 22, half, 10), favour, [206, 150, 50, 255]);
            let waits = w.tick < w.homage_after;
            pen.button(
                rect(dx, dy + 38, 270, 26),
                &t!("Gift to the king, {n} {n|shekel|shekels}", n = HOMAGE),
                Act::Do(Command::Homage),
                "homage",
                if waits { "He has had a gift this half-year" } else { "Makes up for a demand you missed" },
                false,
                !waits && w.city.money >= HOMAGE,
            );
            dy += 74;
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
                Reason::ShortOfWorkers { .. } => tr("Short of workers.").into_owned(),
                Reason::Losing { need, .. } => t!("Going without {need}.", need = need.text()),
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
            pen.p.text(Style::Bold, r.x, y, INK, &if n > 1 { format!("{} × {n}", tr(&name)) } else { name });
            pen.p.text(Style::Body, r.x + 170, y, RED, &text);
            pen.hit(line, Act::Center(at), "trouble", "Click to look there");
            y += 26;
        }
    }

    fn page_labour(&self, pen: &mut Pen, w: &World, r: Rect) {
        let c = &w.city;
        let mut y = r.y;
        let line = t!(
            "People who can work: {hands}. Posts open: {jobs}, and {filled} are filled. {idle}% have no work.",
            hands = c.workforce,
            jobs = c.jobs,
            filled = c.employed,
            idle = w.jobless_percent()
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
                need += w.posts(&self.defs, b);
            }
            pen.p.text(Style::Bold, r.x, y + 3, INK, &format!("{}. {}", i + 1, tr(s.label())));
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
                &t!("{have} of {all}", have, all = need),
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
        pen.stepper(r.x + 230, y, 200, &t!("{n} a year", n = c.wage), set(-5), set(5), "wage");
        pen.p.text(
            Style::Small,
            r.x + 450,
            y + 4,
            FADED,
            &t!("for ten workers. The king pays {n}.", n = self.defs.rules.wage),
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
        pen.p.text_right(Style::Small, r.x + r.w, r.y + 2, FADED, &t!("{low} to {high}", low = lo, high = hi));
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
            0 => tr("The city has a bad name. Nobody new will come.").into_owned(),
            100 => tr("The city has a good name. Settlers come as fast as there are homes for them.").into_owned(),
            n => t!("Word of the city is mixed. {n}% of the settlers who might come do.", n),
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
            (if self.coins(w) { "Coins struck" } else { "Silver smelted" }, l.mint, t.mint),
            ("Purchases and routes", -l.imports, -t.imports),
            ("Wages", -l.wages, -t.wages),
            ("Building and feasts", -l.building, -t.building),
            ("Soldiers and ransoms", -l.army, -t.army),
            ("Tribute and gifts", l.tribute, t.tribute),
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
            &t!("{n} {n|shekel waits|shekels wait} to be collected.", n = due),
        );
        y += 34;
        pen.p.text(Style::Bold, r.x, y + 2, INK, "Wages");
        let set = |d: i32| Act::Do(Command::Wage { rate: c.wage + d });
        pen.stepper(r.x + 130, y, 200, &c.wage.to_string(), set(-5), set(5), "wage");
        let bill = c.employed * c.wage / 10;
        pen.p.text(Style::Small, r.x + 350, y + 4, FADED, &t!("{n} {n|shekel|shekels} a year at this rate.", n = bill));
        y += 42;
        let h = &c.history;
        let recent: Vec<i32> = h[h.len().saturating_sub(120)..].iter().map(|m| m.money).collect();
        self.chart(
            pen,
            rect(r.x, y, r.w, (r.y + r.h - y).clamp(60, 160)),
            if self.coins(w) { "Silver over ten years" } else { "Silver over ten years, by weight" },
            &recent,
            [150, 104, 30, 255],
        );
    }

    fn page_stores(&self, pen: &mut Pen, w: &World, r: Rect) {
        let c = &w.city;
        let years = (w.tick / TICKS_PER_DAY) as i64;
        let year = |n: i32| number(n as i64 * DAYS_PER_YEAR as i64 / years.max(1));
        let mut y = r.y;
        let cols = [220, 340, 460, 580, 700];
        for (x, t) in cols.iter().zip(["In store", "Made a year", "Used a year", "Sold", "Bought"]) {
            pen.p.text_right(Style::Small, r.x + x, y, FADED, t);
        }
        y += 19;
        // Goods the city has never seen are left out.
        let seen = |g: &&Good| {
            let i = g.i();
            w.stored(&self.defs, **g) + c.made[i] + c.used[i] + c.imported[i] + c.exported[i] > 0
        };
        let goods: Vec<Good> = Good::ALL.iter().filter(seen).copied().collect();
        if goods.is_empty() {
            pen.p.text(Style::Body, r.x, y, FADED, "Nothing has been made or stored yet.");
            y += 24;
        }
        for (n, g) in goods.into_iter().enumerate() {
            let i = g.i();
            if n % 2 == 0 {
                pen.p.fill(rect(r.x - 4, y, r.w + 8, 20), [180, 130, 60, 26]);
            }
            pen.p.text(Style::Body, r.x, y - 1, INK, g.label());
            let v = [
                number(w.stored(&self.defs, g) as i64),
                year(c.made[i]),
                year(c.used[i]),
                number(c.exported[i] as i64),
                number(c.imported[i] as i64),
            ];
            for (x, v) in cols.iter().zip(v) {
                pen.p.text_right(Style::Body, r.x + x, y - 1, INK, &v);
            }
            y += 20;
        }
        let food: i32 = Good::ALL.iter().filter(|g| g.is_food()).map(|g| w.stored(&self.defs, *g)).sum();
        let eaters: i32 = w
            .buildings
            .iter()
            .filter_map(|(_, b)| b.house.as_ref())
            .filter(|h| self.defs.tiers[h.tier as usize].foods > 0)
            .map(|h| h.people)
            .sum();
        let months = food * 12 / (eaters * self.defs.rules.food_use).max(1);
        y += 6;
        let line = if eaters == 0 {
            tr("Nobody here depends on the bazaar for food yet.").into_owned()
        } else {
            t!("The granaries hold food for {n} {n|month|months}.", n = months)
        };
        pen.p.text(Style::Bold, r.x, y, if eaters > 0 && months < 3 { RED } else { INK }, &line);
        y += 26;
        let rows = ((r.y + r.h - y) / 25).max(0) as usize;
        for (_, b) in
            w.buildings.iter().filter(|(_, b)| matches!(self.defs.b(b.def).kind, Kind::Store { .. })).take(rows)
        {
            let d = self.defs.b(b.def);
            let Kind::Store { capacity, .. } = d.kind else { continue };
            let sum: i32 = b.stock.iter().sum();
            pen.p.text(Style::Body, r.x, y, INK, &d.name);
            pen.bar(rect(r.x + 110, y + 4, 140, 14), sum * 100 / capacity, [206, 150, 50, 255]);
            let list: Vec<String> = Good::ALL
                .iter()
                .filter(|g| b.stock[g.i()] > 0)
                .map(|g| format!("{} {}", tr(g.label()), b.stock[g.i()]))
                .collect();
            let text = list.join(", ");
            let lines = pen.p.wrap(Style::Small, r.w - 262, &text);
            let more = if lines.len() > 1 { " …" } else { "" };
            pen.p.text(Style::Small, r.x + 262, y + 2, FADED, &format!("{}{more}", lines[0]));
            pen.hit(rect(r.x, y - 2, r.w, 25), Act::Center(b.at), "store", &text);
            y += 25;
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
            let when = format!("{} {year}", tr(MONTHS[(day / DAYS_PER_MONTH % 12) as usize]));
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
