//! Pages about the world beyond the houses: trade, routes, the gods and the army.
use crate::*;
use scene::*;
use sim::*;
use words::{t, tr};

/// Size of the world map on its page, in interface units.
const MAP: (i32, i32) = (700, 350);

impl Game {
    pub(crate) fn page_trade(&self, pen: &mut Pen, w: &World, r: Rect) {
        let c = &w.city;
        let defs = &self.defs;
        let docks = w.buildings.iter().any(|(_, b)| defs.b(b.def).kind == Kind::Dock);
        let stores = w.buildings.iter().any(|(_, b)| matches!(defs.b(b.def).kind, Kind::Store { food: false, .. }));
        let mut y = r.y;
        let (intro, bad) = if !stores {
            ("Trade goods leave from storehouses. Build one, and a trade dock for the ships.", true)
        } else if !docks {
            ("Merchant ships need a trade dock. They call from April to October. Caravans come to a storehouse.", true)
        } else {
            (
                "Prices are in shekels for a load of 100. What you sell leaves only what is above the level you set.",
                false,
            )
        };
        pen.p.text(Style::Small, r.x, y, if bad { RED } else { FADED }, intro);
        pen.button(
            rect(r.x + r.w - 130, y - 4, 130, 26),
            "Trade routes…",
            Act::Open(Page::Routes),
            "trade:routes",
            "Partners abroad, and your own ships",
            false,
            true,
        );
        y += 28;
        for (x, t) in [(0, "Goods"), (152, "In store"), (204, "They pay"), (256, "They ask"), (318, "This year")] {
            if x == 0 {
                pen.p.text(Style::Small, r.x, y, FADED, t);
            } else {
                pen.p.text_right(Style::Small, r.x + x + 8, y, FADED, t);
            }
        }
        y += 20;
        let mut any = false;
        for (n, g) in Good::ALL.iter().copied().enumerate() {
            let i = g.i();
            let (pay, ask) = (w.offers(defs, g, true, None), w.offers(defs, g, false, None));
            if pay.is_empty() && ask.is_empty() {
                continue;
            }
            any = true;
            if n % 2 == 0 {
                pen.p.fill(rect(r.x - 4, y - 1, r.w + 8, 26), [180, 130, 60, 26]);
            }
            pen.p.text(Style::Bold, r.x, y + 2, INK, g.label());
            let price = |o: &[(usize, i32, i32)]| o.first().map_or("–".into(), |o| o.1.to_string());
            let done: i32 = c.routes.iter().map(|r| r.traded[i] / LOAD).sum();
            let side = if c.trade[i] == Trade::Import || pay.is_empty() { &ask } else { &pay };
            let left: i32 = side.iter().map(|o| o.2.max(0)).sum();
            let values =
                [number(w.stored(defs, g) as i64), price(&pay), price(&ask), format!("{done}/{}", done + left)];
            for (x, v) in [160, 212, 264, 326].iter().zip(values) {
                pen.p.text_right(Style::Body, r.x + x, y + 2, INK, &v);
            }
            for (j, (mode, name, tip, can)) in [
                (Trade::None, "Neither", "Do not trade", true),
                (Trade::Export, "Sell", "Sell whatever is above the level kept", !pay.is_empty()),
                (Trade::Import, "Buy", "Buy up to the level kept", !ask.is_empty()),
            ]
            .into_iter()
            .enumerate()
            {
                let act = Act::Do(Command::Trade { good: g, mode, level: c.level[i] });
                let key = format!("trade:{g:?}:{name}").to_lowercase();
                pen.button(rect(r.x + 342 + j as i32 * 58, y, 56, 24), name, act, &key, tip, c.trade[i] == mode, can);
            }
            if c.trade[i] != Trade::None {
                let set =
                    |d: i32| Act::Do(Command::Trade { good: g, mode: c.trade[i], level: (c.level[i] + d).max(0) });
                let n = c.level[i];
                let text = if c.trade[i] == Trade::Export { t!("keep {n}", n) } else { t!("up to {n}", n) };
                pen.stepper(r.x + 524, y, 176, &text, set(-100), set(100), &format!("level:{g:?}").to_lowercase());
            }
            y += 26;
        }
        if !any {
            pen.p.text(Style::Body, r.x, y + 8, RED, "No route is open. Nobody buys or sells here.");
        }
    }

    pub(crate) fn page_routes(&self, pen: &mut Pen, w: &World, r: Rect) {
        let defs = &self.defs;
        let o = (r.x + (r.w - MAP.0) / 2, r.y + 4);
        let frame = rect(o.0 - 6, o.1 - 6, MAP.0 + 12, MAP.1 + 12);
        pen.p.frame("inset", frame);
        pen.p.image("map", o.0, o.1, WHITE);
        // Tarshish and Assyria lie beyond the edges; they wait there.
        let on_map = |lon: f32, lat: f32| {
            let (x, y) = campaign::place(lon, lat);
            let (x, y) = (x * MAP.0 / campaign::CHART.0, y * MAP.1 / campaign::CHART.1);
            (o.0 + x.clamp(12, MAP.0 - 14), o.1 + y.clamp(12, MAP.1 - 12), x < 0, x > MAP.0)
        };
        let home = campaign::SITES.iter().find(|s| s.id == w.scenario.id).map_or((35.3, 33.6), |s| (s.lon, s.lat));
        let (hx, hy, ..) = on_map(home.0, home.1);
        let known: Vec<usize> = (0..defs.partners.len()).filter(|i| w.knows(defs, *i)).collect();
        for i in &known {
            let p = &defs.partners[*i];
            let (x, y, ..) = on_map(p.at.0 as f32 / 10.0, p.at.1 as f32 / 10.0);
            let route = &w.city.routes[*i];
            if route.open {
                let c = if p.sea { [122, 42, 107, 255] } else { [150, 84, 30, 255] };
                pen.route((hx, hy), (x, y), if (x - hx).abs() > 200 { 34.0 } else { 0.0 }, c);
            }
        }
        pen.city(hx, hy, "home");
        let chosen = known.iter().copied().find(|i| *i == self.partner).or(known.first().copied());
        let mut taken: Vec<Rect> = vec![];
        for i in &known {
            let p = &defs.partners[*i];
            let (x, y, west, east) = on_map(p.at.0 as f32 / 10.0, p.at.1 as f32 / 10.0);
            let open = w.city.routes[*i].open;
            let name = format!("{}{}{}", if west { "‹ " } else { "" }, tr(&p.name), if east { " ›" } else { "" });
            let wide = pen.p.width(Style::Bold, &name) + 16;
            // The Levant is crowded: each label takes the nearest free place, on
            // the side with room for it.
            let right = x + 13 + wide <= o.0 + MAP.0;
            let place = |k: i32| {
                let left = (k % 2 == 1) == right;
                let step = [0, 25, -25, 50, -50, 75, -75][(k / 2) as usize % 7];
                rect(if left { x - 13 - wide } else { x + 13 }, y - 12 + step, wide, 24)
            };
            let fits = |l: &Rect| {
                let inside = l.x >= o.0 && l.x + l.w <= o.0 + MAP.0 && l.y >= o.1 && l.y + l.h <= o.1 + MAP.1;
                inside
                    && !taken.iter().any(|t| t.x < l.x + l.w && l.x < t.x + t.w && t.y < l.y + l.h && l.y < t.y + t.h)
            };
            let label = (0..14).map(place).find(fits).unwrap_or_else(|| place(0));
            taken.push(label);
            let on = chosen == Some(*i);
            pen.city(x, y, if open { "done" } else { "open" });
            pen.button(
                label,
                &name,
                Act::Partner(*i),
                &format!("partner:{}", p.id),
                if open { "This route is open" } else { "No route yet" },
                on,
                true,
            );
        }
        let Some(i) = chosen else { return };
        let (p, route) = (&defs.partners[i], &w.city.routes[i]);
        let mut y = o.1 + MAP.1 + 16;
        let wide = r.w - 210;
        pen.p.text(Style::Head, r.x, y, INK, &p.name);
        let by = r.x + pen.p.width(Style::Head, &p.name) + 12;
        pen.p.text(
            Style::Small,
            by,
            y + 4,
            FADED,
            if p.sea { "by ship, April to October" } else { "by caravan, all year" },
        );
        y += 24;
        y += pen.p.paragraph(Style::Small, r.x, y, wide, INK, &p.text) + 4;
        for (buys, list) in [(true, &p.buys), (false, &p.sells)] {
            let text: Vec<String> = list
                .iter()
                .map(|x| {
                    format!(
                        "{} {} ({}/{})",
                        tr(x.good.label()).to_lowercase(),
                        x.price,
                        route.traded[x.good.i()] / LOAD,
                        w.quota(defs, x)
                    )
                })
                .collect();
            let list = text.join(", ");
            let line = if buys { t!("Buys: {list}.", list) } else { t!("Sells: {list}.", list) };
            y += pen.p.paragraph(Style::Small, r.x, y, wide, INK, &line) + 2;
        }
        let (bx, by) = (r.x + r.w - 190, o.1 + MAP.1 + 18);
        if !route.open {
            let act = Act::Do(Command::Route { partner: p.id.clone() });
            pen.button(
                rect(bx, by, 190, 32),
                &t!("Open for {cost}", cost = p.cost),
                act,
                "route:open",
                "Paid once, in gifts and promises",
                false,
                w.city.money >= p.cost,
            );
        } else if p.sea {
            pen.p.text(Style::Bold, bx, by, INK, "Your own ships here");
            let set = |add: bool| Act::Do(Command::Ship { partner: p.id.clone(), add });
            pen.stepper(bx, by + 24, 190, &route.ships.to_string(), set(false), set(true), "ships");
            let free = t!("{n} waiting in port. They sell a third dearer and buy a fifth cheaper.", n = w.city.ships);
            pen.p.paragraph(Style::Small, bx, by + 52, 190, FADED, &free);
        } else {
            pen.p.paragraph(Style::Small, bx, by, 190, FADED, "Caravans call at a storehouse with room beside a road.");
        }
    }

    pub(crate) fn page_gods(&self, pen: &mut Pen, w: &World, r: Rect) {
        let mut y = r.y;
        y += pen.p.paragraph(Style::Small, r.x, y, r.w, FADED, "A temple serves four hundred people. A god who is honoured well enough gives the city a blessing; a god without a temple takes no interest, and no offence.") + 14;
        for g in God::ALL {
            let i = g.i();
            let (d, goal, blessed) = (w.city.devotion[i], w.devotion_goal(&self.defs, *g), w.blessed(*g));
            pen.p.frame(if blessed { "slot_on" } else { "slot" }, rect(r.x, y, r.w, 86));
            pen.p.image(&format!("sign/{}", ["pillar", "star", "serpent", "storm"][i]), r.x + 16, y + 12, WHITE);
            pen.p.text(Style::Head, r.x + 50, y + 10, INK, g.label());
            let state = if goal == 0 {
                "has no temple here"
            } else if blessed {
                "blesses the city"
            } else if goal >= BLESSING {
                "is growing fond of the city"
            } else {
                "wants another temple"
            };
            pen.p.text(Style::Small, r.x + 200, y + 14, if blessed { GREEN } else { FADED }, state);
            pen.p.text(Style::Body, r.x + 50, y + 34, INK, g.gift());
            let bar = rect(r.x + 50, y + 62, 420, 12);
            pen.bar(bar, d, if blessed { [92, 150, 60, 255] } else { [150, 80, 140, 255] });
            pen.p.fill(rect(bar.x + bar.w * BLESSING / 100, bar.y - 3, 2, bar.h + 6), INK);
            let act = Act::Do(Command::Feast { god: *g });
            let ready = goal > 0 && w.tick >= w.city.feast_after;
            pen.button(
                rect(r.x + r.w - 176, y + 28, 160, 30),
                &t!("Feast, {n} {n|shekel|shekels}", n = w.feast_cost()),
                act,
                &format!("feast:{g:?}").to_lowercase(),
                "Pleases the god at once, and the people for a season. Twice a year at most.",
                false,
                ready,
            );
            y += 96;
        }
        if w.tick < w.city.feast_until {
            pen.p.text(Style::Bold, r.x, y + 2, GREEN, "The city is still talking of the feast.");
        }
    }

    pub(crate) fn page_army(&self, pen: &mut Pen, w: &World, r: Rect) {
        let c = &w.city;
        let defs = &self.defs;
        let mut y = r.y;
        for (at, t) in c.threats.iter().enumerate() {
            let raid = &w.scenario.raids[t.raid as usize];
            let days = t.due.saturating_sub(w.tick) / TICKS_PER_DAY;
            pen.p.frame("slot", rect(r.x, y, r.w, 74));
            pen.p.image("sign/warn", r.x + 12, y + 10, WHITE);
            let (from, men, n) = (&raid.from, raid.men, days.div_ceil(DAYS_PER_MONTH));
            let line = if days == 0 {
                t!("{from}: {men} {men|man is|men are} here", from, men)
            } else {
                t!("{from}: {men} {men|man|men} in {n} {n|month|months}", from, men, n)
            };
            pen.p.text(Style::Bold, r.x + 44, y + 8, RED, &line);
            pen.p.paragraph(Style::Small, r.x + 44, y + 30, r.w - 230, INK, &raid.text);
            if raid.ransom > 0 {
                let act = Act::Do(Command::Ransom { threat: at });
                pen.button(
                    rect(r.x + r.w - 170, y + 22, 156, 30),
                    &t!("Pay {n} {n|shekel|shekels}", n = raid.ransom),
                    act,
                    &format!("ransom{at}"),
                    "They will take it and go home",
                    false,
                    c.money >= raid.ransom,
                );
            }
            y += 82;
        }
        if c.threats.is_empty() {
            let text = if w.raiders() > 0 { "Raiders are in the city!" } else { "No enemy has been seen." };
            pen.p.text(Style::Body, r.x, y, if w.raiders() > 0 { RED } else { GREEN }, text);
            y += 28;
        }
        let weapons = w.stored(defs, Good::Weapons);
        let line = t!(
            "Soldiers: {men} · Loads of weapons in store: {loads} · Raids beaten off: {raids} · Raiders slain: {slain}",
            men = w.soldiers(),
            loads = weapons / LOAD,
            raids = c.raids_met,
            slain = c.slain
        );
        pen.p.text(Style::Small, r.x, y, FADED, &line);
        y += 28;
        for (n, k) in c.companies.iter().enumerate() {
            let which = ["First", "Second", "Third", "Fourth", "Fifth", "Sixth"][n.min(5)];
            let name = t!("{which} {troop:low}", which, troop = k.troop.label());
            pen.p.text(Style::Bold, r.x, y + 3, INK, &name);
            pen.p.text_right(Style::Body, r.x + 200, y + 3, INK, &t!("{have} of {all}", have = k.men, all = COMPANY));
            pen.bar(
                rect(r.x + 216, y + 7, 100, 12),
                k.morale,
                if k.morale < 40 { [200, 90, 50, 255] } else { [92, 150, 60, 255] },
            );
            let at = if k.broken {
                "broken"
            } else if k.post.is_some() {
                "in the field"
            } else {
                "at the barracks"
            };
            pen.p.text(Style::Small, r.x + 326, y + 4, if k.broken { RED } else { FADED }, at);
            let ready = k.men > 0 && !k.broken;
            pen.button(
                rect(r.x + 434, y, 90, 26),
                "Send…",
                Act::Tool(Tool::Muster(k.id)),
                &format!("muster{n}"),
                "Then click where they should stand",
                false,
                ready,
            );
            pen.button(
                rect(r.x + 528, y, 80, 26),
                "Home",
                Act::Do(Command::Muster { company: k.id, at: None }),
                &format!("home{n}"),
                "Back to the barracks",
                false,
                k.post.is_some(),
            );
            pen.button(
                rect(r.x + 612, y, 92, 26),
                "Disband",
                Act::Do(Command::Disband { company: k.id }),
                &format!("disband{n}"),
                "The men go back to their trades",
                false,
                true,
            );
            y += 34;
        }
        let barracks = w.buildings.iter().any(|(_, b)| defs.b(b.def).kind == Kind::Barracks);
        if c.companies.is_empty() {
            let text = if barracks {
                "The barracks is empty. Raise a company."
            } else {
                "A city without a barracks can only pay, or hide."
            };
            pen.p.text(Style::Body, r.x, y, FADED, text);
            y += 30;
        }
        y += 6;
        for (n, (t, tip)) in [
            (Troop::Spearmen, "Shield and spear. Each man needs a load of weapons. A second company needs a great house to lead it, and so on."),
            (Troop::Archers, "They bring their own bows, and shoot over five tiles. They do not like to be reached."),
        ]
        .into_iter()
        .enumerate()
        {
            let act = Act::Do(Command::Raise { troop: t });
            let label = t!("Raise {troop:low}", troop = t.label());
            pen.button(rect(r.x + n as i32 * 186, y, 178, 30), &label, act, &format!("raise:{t:?}").to_lowercase(), tip, false, barracks);
        }
        y += 44;
        pen.p.paragraph(Style::Small, r.x, y, r.w, FADED, "A barracks houses two companies. Recruits come from the people, one in eight at most, and are paid by the treasury. The dead are not replaced for free: the city is smaller without them.");
    }
}
