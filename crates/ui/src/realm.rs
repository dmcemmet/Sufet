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
        let deep = pen.p.paragraph(Style::Small, r.x, y, r.w - 146, if bad { RED } else { FADED }, intro);
        pen.button(
            rect(r.x + r.w - 130, y - 4, 130, 26),
            "Trade routes…",
            Act::Open(Page::Routes),
            "trade:routes",
            "Partners abroad, and your own ships",
            false,
            true,
        );
        y += deep.max(18) + 10;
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
        let home = campaign::SITES.iter().find(|s| s.id == w.scenario.id).map_or((35.9, 35.0), |s| (s.lon, s.lat));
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
        let chosen = known.iter().copied().find(|i| *i == self.partner).or(known.first().copied());
        let mut taken = vec![rect(hx - 12, hy - 14, 24, 28)];
        for i in &known {
            let p = &defs.partners[*i];
            let (x, y, ..) = on_map(p.at.0 as f32 / 10.0, p.at.1 as f32 / 10.0);
            pen.p.image(&format!("ornament/nation/{}", p.mark), x - 20, y - 16, WHITE);
            let k = w.relation(*i);
            let flag = match k.stance {
                Stance::Friend => Some("ally"),
                Stance::Vassal if k.revolt => Some("rebel"),
                Stance::Vassal => Some("vassal"),
                Stance::Lord => Some("lord"),
                Stance::Rival => Some("rival"),
                Stance::Distant => None,
            };
            if let Some(flag) = flag {
                pen.p.image(&format!("ornament/stance/{flag}"), x + 8, y - 25, WHITE);
            }
            taken.push(rect(x - 19, y - 14, 38, 28));
        }
        pen.city(hx, hy, "home");
        for i in &known {
            let p = &defs.partners[*i];
            let (x, y, west, east) = on_map(p.at.0 as f32 / 10.0, p.at.1 as f32 / 10.0);
            let name = format!("{}{}{}", if west { "‹ " } else { "" }, tr(&p.name), if east { " ›" } else { "" });
            let wide = pen.p.width(Style::Small, &name) + 8;
            // The Levant is crowded: each label takes the first free place around
            // its mark.
            let mid = (x - wide / 2).clamp(o.0, o.0 + MAP.0 - wide);
            let (right, left) = (x + 21, x - 21 - wide);
            let places = [(right, -10), (left, -10), (mid, 15), (mid, -46), (right, 8), (left, 8), (right, -28)];
            let spots = places.map(|(at, dy)| rect(at, y + dy, wide, 20));
            let fits = |l: &&Rect| {
                let inside = l.x >= o.0 && l.x + l.w <= o.0 + MAP.0 && l.y >= o.1 && l.y + l.h <= o.1 + MAP.1;
                inside
                    && !taken.iter().any(|t| t.x < l.x + l.w && l.x < t.x + t.w && t.y < l.y + l.h && l.y < t.y + t.h)
            };
            let label = *spots.iter().find(fits).unwrap_or(&spots[2]);
            taken.push(label);
            let tip = if w.city.routes[*i].open { "This route is open" } else { "No route yet" };
            let key = format!("partner:{}", p.id);
            pen.hit(rect(x - 20, y - 16, 40, 32), Act::Partner(*i), "", tip);
            pen.button(label, &name, Act::Partner(*i), &key, tip, chosen == Some(*i), true);
        }
        for c in &w.city.campaigns {
            let p = &defs.partners[c.nation as usize];
            let (x, y, ..) = on_map(p.at.0 as f32 / 10.0, p.at.1 as f32 / 10.0);
            let way = (p.months as u64 * DAYS_PER_MONTH * TICKS_PER_DAY) as f32;
            let left = (c.due.saturating_sub(w.tick) as f32 / way).min(1.0);
            let t = if c.home { left } else { 1.0 - left };
            let at = |a: i32, b: i32| a + ((b - a) as f32 * (0.15 + t * 0.7)) as i32;
            let mark = if p.sea { "ornament/march/sea" } else { "ornament/march/land" };
            pen.route((hx, hy), (x, y), 0.0, RED);
            pen.p.image(mark, at(hx, x) - 12, at(hy, y) - 12, WHITE);
        }
        if let Some(i) = chosen {
            self.nation(pen, w, i, rect(r.x, o.1 + MAP.1 + 12, r.w, r.y + r.h - o.1 - MAP.1 - 12));
        }
    }

    /// Everything about one nation, below the map.
    fn nation(&self, pen: &mut Pen, w: &World, i: usize, r: Rect) {
        let (p, k) = (&self.defs.partners[i], w.relation(i));
        pen.p.text(Style::Head, r.x, r.y, INK, &p.name);
        let mut x = r.x + pen.p.width(Style::Head, &p.name) + 12;
        for (n, pip, tip) in [
            (p.wealth, "ornament/pip/coin", "How rich they are"),
            ((w.might(&self.defs, i) + 29) / 30, "ornament/pip/shield", "How strong their army is"),
        ] {
            let from = x;
            for _ in 0..n.min(6) {
                pen.p.image(pip, x, r.y + 5, WHITE);
                x += 14;
            }
            pen.tip(rect(from, r.y, x - from, 24), tip);
            x += 8;
        }
        let tabs = [(Affair::Trade, "Trade"), (Affair::Favours, "Favours"), (Affair::War, "War")];
        for (n, (a, name)) in tabs.into_iter().enumerate() {
            let at = rect(r.x + r.w - 264 + n as i32 * 88, r.y - 2, 86, 26);
            let key = format!("affair:{name}").to_lowercase();
            pen.button(at, name, Act::Affair(a), &key, "", self.affair == a, true);
        }
        let (state, colour) = match k.stance {
            Stance::Friend if w.is_colony(i) => ("A city of your own founding, and a friend", GREEN),
            Stance::Friend => ("A friend of the city", GREEN),
            Stance::Rival => ("A rival. They send no merchants.", RED),
            Stance::Vassal if k.revolt && w.is_colony(i) => ("Our colony no longer. Gifts might win it back.", RED),
            Stance::Vassal if w.is_colony(i) => ("Our colony. Forget it, and it will forget us.", GREEN),
            Stance::Vassal if k.revolt => ("In revolt against us", RED),
            Stance::Vassal => ("Our vassal. Pays tribute each year.", GREEN),
            Stance::Lord => ("Our overlord. Expects tribute each year.", RED),
            Stance::Distant => ("Too far away for anything but trade", FADED),
        };
        let y = r.y + 27;
        pen.p.text(Style::Bold, r.x, y, colour, state);
        if k.stance != Stance::Distant {
            let x = r.x + r.w - 264;
            pen.p.text(Style::Small, x, y + 1, FADED, "Regard");
            let bar = rect(x + 88, y + 3, 174, 11);
            pen.bar(bar, k.regard, if k.regard < 30 { [200, 90, 50, 255] } else { [92, 150, 60, 255] });
            pen.tip(rect(x, y, 264, 18), "What they think of the city. Gifts and kept promises raise it.");
        }
        let body = rect(r.x, y + 24, r.w, r.y + r.h - y - 24);
        match self.affair {
            Affair::Trade => self.nation_trade(pen, w, i, body),
            Affair::Favours => self.nation_favours(pen, w, i, body),
            Affair::War => self.nation_war(pen, w, i, body),
        }
    }

    fn nation_trade(&self, pen: &mut Pen, w: &World, i: usize, r: Rect) {
        let (p, route) = (&self.defs.partners[i], &w.city.routes[i]);
        let wide = r.w - 210;
        let mut y = r.y;
        y += pen.p.paragraph(Style::Small, r.x, y, wide, INK, &p.text) + 3;
        for (buys, list) in [(true, &p.buys), (false, &p.sells)] {
            let one = |x: &Offer| {
                let done = route.traded[x.good.i()] / LOAD;
                format!("{} {} ({done}/{})", words::low(&tr(x.good.label())), x.price, w.quota(&self.defs, x))
            };
            let list = list.iter().map(one).collect::<Vec<_>>().join(", ");
            let line = if buys { t!("Buys: {list}.", list) } else { t!("Sells: {list}.", list) };
            y += pen.p.paragraph(Style::Small, r.x, y, wide, INK, &line) + 2;
        }
        let bx = r.x + r.w - 190;
        let by = if p.sea { "By ship, April to October" } else { "By caravan, all year" };
        if !route.open {
            pen.button(
                rect(bx, r.y, 190, 30),
                &t!("Open for {cost}", cost = p.cost),
                Act::Do(Command::Route { partner: p.id.clone() }),
                "route:open",
                "Paid once, in gifts and promises",
                false,
                w.trades(i) && w.city.money >= p.cost,
            );
            pen.p.paragraph(Style::Small, bx, r.y + 36, 190, FADED, by);
        } else if !w.trades(i) {
            pen.p.paragraph(Style::Small, bx, r.y, 190, RED, "The route is closed until they think better of us.");
        } else if p.sea {
            let set = |add: bool| Act::Do(Command::Ship { partner: p.id.clone(), add });
            let ships = t!("our ships: {n}", n = route.ships);
            pen.stepper(bx, r.y, 190, &ships, set(false), set(true), "ships");
            let free = t!("{n} waiting in port. They sell a third dearer and buy a fifth cheaper.", n = w.city.ships);
            pen.p.paragraph(Style::Small, bx, r.y + 30, 190, FADED, &free);
        } else {
            let text = "Caravans call at a storehouse with room beside a road.";
            pen.p.paragraph(Style::Small, bx, r.y, 190, FADED, text);
        }
    }

    fn nation_favours(&self, pen: &mut Pen, w: &World, i: usize, r: Rect) {
        let (p, k) = (&self.defs.partners[i], w.relation(i));
        if k.stance == Stance::Distant {
            let text = "They know us only by our merchants. No gift or army would reach them.";
            pen.p.text(Style::Body, r.x, r.y, FADED, text);
            return;
        }
        let nation = || p.id.clone();
        let mut x = r.x;
        let mut put = |pen: &mut Pen, wide: i32, name: &str, c: Command, key: &str, tip: &str, can: bool| {
            pen.button(rect(x, r.y, wide, 28), name, Act::Do(c), key, tip, false, can);
            x += wide + 8;
        };
        let gift = t!("Gift, {n} {n|shekel|shekels}", n = GIFT);
        let tip = "Each gift in a year is worth less than the one before";
        put(pen, 170, &gift, Command::Gift { nation: nation() }, "gift", tip, k.gifts < 4 && w.city.money >= GIFT);
        let danger = !w.city.threats.is_empty() || w.city.fighting;
        let can = danger && w.grants(i, GIVES_AID).is_ok();
        let tip = "Twelve men, when the city is threatened. You need a barracks.";
        put(pen, 170, "Ask for soldiers", Command::Aid { nation: nation() }, "aid", tip, can);
        if k.stance == Stance::Lord && k.owed > 0 {
            let pay = t!("Pay tribute, {n} {n|shekel|shekels}", n = k.owed);
            let tip = "Half a year late, and they lose patience";
            put(pen, 220, &pay, Command::Tribute { nation: nation() }, "tribute", tip, w.city.money >= k.owed);
        }
        let y = r.y + 36;
        pen.p.text(Style::Small, r.x, y + 5, INK, "Ask for four loads of");
        let mut x = r.x + pen.p.width(Style::Small, "Ask for four loads of") + 10;
        for o in &p.sells {
            let name = words::low(&tr(o.good.label()));
            let wide = pen.p.width(Style::Bold, &name) + 24;
            let act = Act::Do(Command::Ask { nation: nation(), good: o.good });
            let need = if o.good.is_food() { GIVES_FOOD } else { GIVES_GOODS };
            let key = format!("ask:{:?}", o.good).to_lowercase();
            pen.button(rect(x, y, wide, 26), &name, act, &key, "Once a year", false, w.grants(i, need).is_ok());
            x += wide + 6;
        }
        let text = match w.grants(i, GIVES_FOOD) {
            Err(Rejected::AskedLately) => "They granted us something less than a year ago.",
            Ok(()) => "Friends share food readily, goods if they like us well, and soldiers if they love us.",
            Err(_) => "They do not think well enough of us to grant anything. Gifts would help.",
        };
        pen.p.text(Style::Small, r.x, y + 32, FADED, text);
    }

    fn nation_war(&self, pen: &mut Pen, w: &World, i: usize, r: Rect) {
        let defs = &self.defs;
        let (p, k) = (&defs.partners[i], w.relation(i));
        if let Some(c) = w.city.campaigns.iter().find(|c| c.nation as usize == i) {
            let n = c.due.saturating_sub(w.tick).div_ceil(DAYS_PER_MONTH * TICKS_PER_DAY);
            let text = if c.home {
                t!("Our army is coming home. It will be here in {n} {n|month|months}.", n)
            } else {
                t!("Our army is on the way. It will be there in {n} {n|month|months}.", n)
            };
            pen.p.text(Style::Bold, r.x, r.y, INK, &text);
            return;
        }
        let why = match k.stance {
            Stance::Distant => Some("They know us only by our merchants. No gift or army would reach them."),
            Stance::Vassal if !k.revolt => Some("They serve us already."),
            _ if w.ready().next().is_none() => Some("No company is ready to march. Raise one at the barracks."),
            _ => None,
        };
        if let Some(why) = why {
            pen.p.text(Style::Body, r.x, r.y, FADED, why);
            return;
        }
        pen.p.text(Style::Small, r.x, r.y + 5, INK, "Send");
        let mut x = r.x + 58;
        let picked: Vec<u16> = w.ready().map(|c| c.id).filter(|c| self.picked.contains(c)).collect();
        for c in w.ready() {
            let name = format!("{} {}", c.men, words::low(&tr(c.troop.label())));
            let key = format!("pick{}", c.id);
            let on = picked.contains(&c.id);
            pen.button(rect(x, r.y, 104, 26), &name, Act::Pick(c.id), &key, "Click to pick this company", on, true);
            x += 108;
        }
        let galleys = if p.sea { picked.len() as i32 } else { 0 };
        let closed = p.sea && w.date().is_rainy();
        let can = !picked.is_empty() && !w.city.fighting && w.city.galleys >= galleys && !closed;
        let y = r.y + 32;
        pen.p.text(Style::Small, r.x, y + 5, INK, "in order to");
        let mut x = r.x + pen.p.width(Style::Small, "in order to").max(50) + 8;
        let aims =
            std::iter::once((Aim::Conquer, tr("conquer").into_owned(), "They will pay tribute every year".to_string()))
                .chain(p.sells.iter().map(|o| {
                    (
                        Aim::Plunder(o.good),
                        t!("plunder {good:low}", good = o.good.label()),
                        "Easier than conquest: only half their army will be there".into(),
                    )
                }));
        for (aim, name, tip) in aims {
            let colour = match w.odds(defs, i, aim, &picked) {
                _ if picked.is_empty() => FADED,
                Odds::Good => GREEN,
                Odds::Even => [176, 116, 20, 255],
                Odds::Poor => RED,
            };
            let wide = pen.p.width(Style::Bold, &name) + 24;
            let act = Act::Do(Command::March { nation: p.id.clone(), aim, companies: picked.clone() });
            let key = match aim {
                Aim::Conquer => "conquer".into(),
                Aim::Plunder(g) => format!("plunder:{g:?}").to_lowercase(),
            };
            pen.button(rect(x, y, wide, 26), &name, act, &key, &tip, false, can);
            pen.p.fill(rect(x + 8, y + 27, wide - 16, 3), colour);
            x += wide + 6;
        }
        let y = y + 36;
        let n = p.months;
        let text = if p.sea && closed {
            tr("No fleet sails before April.").into_owned()
        } else if p.sea {
            t!(
                "{n} {n|month|months} by sea, with a galley for each company. In port: {have}.",
                n,
                have = w.city.galleys
            )
        } else {
            t!("{n} {n|month|months} on foot.", n)
        };
        pen.p.text(Style::Small, r.x, y, if closed || w.city.galleys < galleys { RED } else { FADED }, &text);
        let text = "Under each aim: green, we should win; amber, it could go either way; red, we should not.";
        pen.p.text(Style::Small, r.x, y + 17, FADED, text);
    }

    pub(crate) fn page_gods(&self, pen: &mut Pen, w: &World, r: Rect) {
        let mut y = r.y;
        y += pen.p.paragraph(Style::Small, r.x, y, r.w, FADED, "A temple serves four hundred people. A god who is honoured well enough gives the city a blessing; a god without a temple takes no interest, and no offence.") + 14;
        let square = w.square(&self.defs).is_some();
        for (i, s) in Scale::ALL.iter().enumerate() {
            let tip = match s {
                Scale::Common => "Held at once. It needs a temple and nothing more.",
                Scale::Great => "Two months of preparation, and a procession to the festival square.",
                Scale::Grand => {
                    "Three months of preparation, food and lamps for everyone, and a name that is heard abroad."
                }
            };
            let at = rect(r.x + i as i32 * 172, y, 166, 28);
            let key = format!("rite:{s:?}").to_lowercase();
            pen.button(at, s.label(), Act::Rite(*s), &key, tip, self.rite == *s, true);
        }
        let x = r.x + 3 * 172 + 8;
        let one = |(g, n): &(Good, i32)| format!("{n} {}", words::low(&tr(g.label())));
        let needs = w.feast_goods(self.rite).iter().map(one).collect::<Vec<_>>().join(", ");
        let (need, bad) = if self.rite != Scale::Common && !square {
            (tr("Needs a festival square.").into_owned(), true)
        } else if !needs.is_empty() {
            (t!("Loads needed: {list}", list = needs), false)
        } else {
            (String::new(), false)
        };
        pen.p.paragraph(Style::Small, x, y - 1, r.w - 3 * 172 - 8, if bad { RED } else { FADED }, &need);
        y += 40;
        for g in God::ALL {
            let i = g.i();
            let (d, goal, blessed) = (w.city.devotion[i], w.devotion_goal(&self.defs, *g), w.blessed(*g));
            pen.p.frame(if blessed { "slot_on" } else { "slot" }, rect(r.x, y, r.w, 82));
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
            let act = Act::Do(Command::Feast { god: *g, scale: self.rite });
            let ready = goal > 0
                && w.tick >= w.city.feast_after
                && w.city.festival.is_none()
                && (self.rite == Scale::Common || square);
            pen.button(
                rect(r.x + r.w - 176, y + 28, 160, 30),
                &t!("Feast, {n} {n|shekel|shekels}", n = w.feast_cost(self.rite)),
                act,
                &format!("feast:{g:?}").to_lowercase(),
                "Pleases the god at once, and the people for a season. Twice a year at most.",
                false,
                ready,
            );
            y += 88;
        }
        if let Some(f) = w.city.festival {
            let n = f.due.saturating_sub(w.tick).div_ceil(TICKS_PER_DAY);
            let god = f.god.label();
            let line = t!("The city is getting ready for the festival of {god}: {n} {n|day|days}.", god, n);
            pen.p.text(Style::Bold, r.x, y + 2, INK, &line);
        } else if w.tick < w.city.feast_until {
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
            let nation = w.foe_of(defs, t.raid);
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
                    rect(r.x + r.w - 170, y + if nation.is_some() { 9 } else { 24 }, 156, 26),
                    &t!("Pay {n} {n|shekel|shekels}", n = raid.ransom),
                    act,
                    &format!("ransom{at}"),
                    "They will take it and go home",
                    false,
                    c.money >= raid.ransom,
                );
            }
            if nation.is_some() {
                pen.button(
                    rect(r.x + r.w - 170, y + 40, 156, 26),
                    "Submit",
                    Act::Do(Command::Submit { threat: at }),
                    &format!("submit{at}"),
                    "Bow to them, and pay tribute every year",
                    false,
                    true,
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
            let name = match k.guests {
                Some((i, _)) => t!("Men of {nation}", nation = tr(&defs.partners[i as usize].name)),
                None => {
                    let place = c.companies[..n].iter().filter(|c| c.guests.is_none()).count();
                    let which = ["First", "Second", "Third", "Fourth", "Fifth", "Sixth"][place.min(5)];
                    t!("{which} {troop:low}", which, troop = k.troop.label())
                }
            };
            pen.p.text(Style::Bold, r.x, y + 3, INK, &name);
            pen.p.text_right(Style::Body, r.x + 200, y + 3, INK, &t!("{have} of {all}", have = k.men, all = COMPANY));
            pen.bar(
                rect(r.x + 216, y + 7, 100, 12),
                k.morale,
                if k.morale < 40 { [200, 90, 50, 255] } else { [92, 150, 60, 255] },
            );
            let at = if k.away {
                "on campaign"
            } else if k.broken {
                "in disorder"
            } else if k.post.is_some() {
                "in the field"
            } else {
                "at the barracks"
            };
            pen.p.text(Style::Small, r.x + 326, y + 4, if k.broken { RED } else { FADED }, at);
            let ready = k.men > 0 && !k.broken && !k.away;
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
                !k.away,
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
