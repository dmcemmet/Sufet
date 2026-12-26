//! Pages about the world beyond the houses: trade, routes, the gods and the army.
use crate::advisors::*;
use crate::*;
use scene::*;
use sim::*;
use words::{t, tr};

/// Size of the world map on its page, in interface units.
const MAP: (i32, i32) = (700, 350);
pub(crate) const PEACE: &str = "This city lives in peace. It keeps no soldiers, and nobody will attack it.";

impl Game {
    pub(crate) fn page_trade<'a>(&self, w: &World) -> Node<'a> {
        let c = &w.city;
        let defs = &self.defs;
        let docks = w.buildings.iter().any(|(_, b)| defs.b(b.def).is_dock());
        let stores = w.buildings.iter().any(|(_, b)| matches!(defs.b(b.def).kind, Kind::Store { food: false, .. }));
        let (intro, bad) = if !stores {
            ("Trade goods leave from storehouses. Build one, and a trade dock for the ships.", true)
        } else if !docks {
            ("Merchant ships need a trade dock. They call from April to October. Caravans come to a storehouse.", true)
        } else {
            (
                "Prices are in shekels for one load of wares, or for 100 measures of food. What you sell leaves only what is above the level you set.",
                false,
            )
        };
        let routes =
            button("Trade routes…", Act::Open(Page::Routes), "trade:routes").tip("Partners abroad, and your own ships");
        let top = row(vec![words(Style::Small, if bad { RED } else { FADED }, intro), routes]).gap(16);
        let title = |t: &str| line(Style::Small, FADED, t);
        let mut rows = vec![row(vec![
            title("Goods"),
            title("In store").right(),
            title("Pays").right(),
            title("Asks").right(),
            title("This year").right(),
        ])];
        let offers = |g: Good| (w.offers(defs, g, true, None), w.offers(defs, g, false, None));
        let traded = |g: &Good| [true, false].iter().any(|sell| !w.offers(defs, *g, *sell, None).is_empty());
        let all: Vec<Good> = Good::ALL.iter().copied().filter(traded).collect();
        // A long list is shown in two parts, so that nobody has to scroll.
        let parted = all.len() > 13;
        for g in all.into_iter().filter(|g| !parted || g.is_food() == self.trade_foods) {
            let i = g.i();
            let (pay, ask) = offers(g);
            let price = |o: &[(usize, i32, i32)]| o.first().map_or("–".into(), |o| number(o.1 as i64));
            let done: i32 = c.routes.iter().map(|r| r.traded[i] / LOAD).sum();
            let side = if c.trade[i] == Trade::Import || pay.is_empty() { &ask } else { &pay };
            let left: i32 = side.iter().map(|o| o.2.max(0)).sum();
            // Green is good for us: they pay more than usual, or ask less.
            let tint = |o: &[(usize, i32, i32)], selling: bool| {
                let now = o.first().map_or(100, |o| w.market(&defs.partners[o.0].id, g).0);
                match if selling { now - 100 } else { 100 - now } {
                    0 => INK,
                    1.. => GREEN,
                    _ => RED,
                }
            };
            let values = [
                (g.amount(w.stored(defs, g)), INK),
                (price(&pay), tint(&pay, true)),
                (price(&ask), tint(&ask, false)),
                (format!("{}/{}", g.amount(done * LOAD), g.amount((done + left) * LOAD)), INK),
            ];
            let mut cells = vec![line(Style::Bold, INK, g.label())];
            cells.extend(values.map(|(v, tint)| line(Style::Body, tint, v).right()));
            let modes = [
                (Trade::None, "Neither", "Do not trade", true),
                (Trade::Export, "Sell", "Sell whatever is above the level kept", !pay.is_empty()),
                (Trade::Import, "Buy", "Buy up to the level kept", !ask.is_empty()),
            ];
            let modes = modes.into_iter().map(|(mode, name, tip, can)| {
                let act = Act::Do(Command::Trade { good: g, mode, level: c.level[i] });
                let key = format!("trade:{g:?}:{name}").to_lowercase();
                button(name, act, key).tip(tip).on(c.trade[i] == mode).able(can).tall(24)
            });
            cells.push(grid(3, modes.collect()).gap(2));
            let n = c.level[i];
            let set = |d: i32| Act::Do(Command::Trade { good: g, mode: c.trade[i], level: (n + d).max(0) });
            let text = match c.trade[i] {
                Trade::Export => t!("keep {n}", n = g.amount(n)),
                _ => t!("up to {n}", n = g.amount(n)),
            };
            // Its place is kept, so that nothing moves when trade begins.
            cells.push(if c.trade[i] == Trade::None {
                space(146, 24)
            } else {
                stepper(text, set(-100), set(100), &format!("level:{g:?}").to_lowercase()).wide(146)
            });
            rows.push(row(cells).pad(0, 1));
        }
        let none = rows.len() == 1 && !parted;
        let goods = table(rows).striped().gap(8);
        let mut parts = vec![top];
        parts.extend(self.word_from_markets(w));
        if parted {
            let part = |name: &'static str, food: bool, key: &str| {
                button(name, Act::Foods(food), key).on(self.trade_foods == food).tall(26).wide(150)
            };
            parts.push(row(vec![part("Wares", false, "trade:wares"), part("Food", true, "trade:food")]).gap(4));
        }
        parts.push(goods);
        if none {
            parts.push(words(Style::Body, RED, "No route is open. Nobody buys or sells here."));
        }
        col(parts).gap(10)
    }
    /// What is dear or cheap at the moment, where, why and for how long.
    fn word_from_markets<'a>(&self, w: &World) -> Option<Node<'a>> {
        let mut rows = vec![];
        for (m, left) in w.markets() {
            let mut say = vec![];
            if m.price != 100 {
                let by = (m.price - 100).abs();
                say.push(if m.price > 100 { t!("{by}% dearer", by) } else { t!("{by}% cheaper", by) });
            }
            if m.loads != 100 {
                let by = (m.loads - 100).abs();
                say.push(if m.loads > 100 { t!("{by}% more trade", by) } else { t!("{by}% less trade", by) });
            }
            let names = self.defs.partners.iter().filter(|p| m.partners.contains(&p.id)).map(|p| tr(&p.name));
            let names = names.collect::<Vec<_>>().join(", ");
            say.push(if names.is_empty() { tr("everywhere").into_owned() } else { names });
            say.push(t!("{n} more {n|month|months}", n = left));
            let top = vec![line(Style::Bold, INK, m.good.label()), line(Style::Small, BLUE, say.join(" · "))];
            rows.push(col(vec![row(top).gap(10), words(Style::Small, INK, &m.text)]).gap(0));
        }
        let first = line(Style::Small, FADED, "Word from the markets");
        (!rows.is_empty()).then(|| col(std::iter::once(first).chain(rows).collect()).gap(4))
    }

    pub(crate) fn page_routes<'a>(&'a self, w: &'a World) -> Node<'a> {
        let known: Vec<usize> = (0..self.defs.partners.len()).filter(|i| w.knows(&self.defs, *i)).collect();
        let chosen = known.iter().copied().find(|i| *i == self.partner).or(known.first().copied());
        let map = paint(MAP.0 + 12, MAP.1 + 12, move |pen, r| self.map(pen, w, r, &known, chosen));
        let Some(i) = chosen else { return map };
        // Who they are lies under the map, and what can be done beside it.
        let left = col(vec![map, self.nation(w, i)]).gap(8).wide(MAP.0 + 12);
        row(vec![left, self.dealings(w, i).grow(1)]).gap(16).top().whole()
    }

    /// The known world, with everyone who lives there.
    fn map(&self, pen: &mut Pen, w: &World, r: Rect, known: &[usize], chosen: Option<usize>) {
        let defs = &self.defs;
        let o = (r.x + (r.w - MAP.0) / 2, r.y + 6);
        let frame = rect(o.0 - 6, o.1 - 6, MAP.0 + 12, MAP.1 + 12);
        pen.p.frame("inset", frame);
        let voyages = &self.pack.voyages;
        let ours = voyages.of(&w.scenario.id).and_then(|c| voyages.chart(&c.chart));
        let chart = ours.cloned().unwrap_or_default();
        pen.p.image(&chart.map, o.0, o.1, WHITE);
        // Tarshish and Assyria lie beyond the edges; they wait there.
        let on_map = |lon: f32, lat: f32| {
            let (x, y) = campaign::place(&chart, (lon, lat));
            let (x, y) = (x * MAP.0 / campaign::CHART.0, y * MAP.1 / campaign::CHART.1);
            (o.0 + x.clamp(12, MAP.0 - 14), o.1 + y.clamp(12, MAP.1 - 12), x < 0, x > MAP.0)
        };
        let home = voyages.seat(&w.scenario.id).unwrap_or(campaign::SOMEWHERE);
        let (hx, hy, ..) = on_map(home.0, home.1);
        for i in known {
            let p = &defs.partners[*i];
            let (x, y, ..) = on_map(p.at.0 as f32 / 10.0, p.at.1 as f32 / 10.0);
            let route = &w.city.routes[*i];
            if route.open {
                let c = if w.by_sea(p) { [122, 42, 107, 255] } else { [150, 84, 30, 255] };
                pen.route((hx, hy), (x, y), if (x - hx).abs() > 200 { 34.0 } else { 0.0 }, c);
            }
        }
        let mut taken = vec![rect(hx - 12, hy - 14, 24, 28)];
        for i in known {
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
        for i in known {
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
            pen.plate(label, &name, Act::Partner(*i), &key, tip, chosen == Some(*i));
        }
        for c in &w.city.campaigns {
            let p = &defs.partners[c.nation as usize];
            let (x, y, ..) = on_map(p.at.0 as f32 / 10.0, p.at.1 as f32 / 10.0);
            let way = (p.months as u64 * DAYS_PER_MONTH * TICKS_PER_DAY) as f32;
            let left = (c.due.saturating_sub(w.tick) as f32 / way).min(1.0);
            let t = if c.home { left } else { 1.0 - left };
            let at = |a: i32, b: i32| a + ((b - a) as f32 * (0.15 + t * 0.7)) as i32;
            let mark = if w.by_sea(p) { "ornament/march/sea" } else { "ornament/march/land" };
            pen.route((hx, hy), (x, y), 0.0, RED);
            pen.p.image(mark, at(hx, x) - 12, at(hy, y) - 12, WHITE);
        }
    }

    /// Who a nation is and what it thinks of the city.
    fn nation<'a>(&self, w: &World, i: usize) -> Node<'a> {
        let (p, k) = (&self.defs.partners[i], w.relation(i));
        let mut top = vec![line(Style::Head, INK, &p.name)];
        for (n, pip, tip) in [
            (p.wealth, "ornament/pip/coin", "How rich they are"),
            ((w.might(&self.defs, i) + 29) / 30, "ornament/pip/shield", "How strong their army is"),
        ] {
            let pips = (0..n.min(6)).map(|_| picture(pip, 14, 14)).collect();
            top.push(row(pips).gap(0).tip(tip));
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
        top.extend([spring(), line(Style::Bold, colour, state)]);
        let mut parts = vec![row(top)];
        if k.stance != Stance::Distant {
            let esteem = Esteem::of(k.regard);
            let ink = if esteem < Esteem::Even { RED } else { INK };
            let tip = "What they think of the city. Gifts and kept promises raise it.";
            parts.push(
                row(vec![
                    line(Style::Small, FADED, "Regard"),
                    bar(k.regard, if esteem < Esteem::Even { LOW } else { FULL }).tall(11),
                    line(Style::Bold, INK, k.regard.to_string()),
                    line(Style::Small, ink, esteem.label()),
                ])
                .tip(tip),
            );
        }
        parts.push(words(Style::Small, INK, &p.text));
        let (price, loads) = w.terms(i);
        if price != 0 {
            let (by, more) = (price.abs(), (loads - 100).abs());
            parts.push(if price > 0 {
                let text = t!("They like us: prices are {by}% better for us, and they trade {more}% more.", by, more);
                words(Style::Small, GREEN, text)
            } else {
                let text =
                    t!("They do not like us: prices are {by}% worse for us, and they trade {more}% less.", by, more);
                words(Style::Small, RED, text)
            });
        }
        col(parts).gap(5)
    }

    /// Trade, gifts, requests and war: one list at a time.
    fn dealings<'a>(&self, w: &World, i: usize) -> Node<'a> {
        let peace = w.fortunes.peace;
        let affair = if peace && self.affair == Affair::War { Affair::Trade } else { self.affair };
        let (sign, ask) = if w.demands(i) { ("demand", "Demand") } else { ("ask", "Ask") };
        let tabs = [
            (Affair::Trade, "trade", "Trade", "affair:trade"),
            (Affair::Give, "give", "Give", "affair:give"),
            (Affair::Ask, sign, ask, "affair:ask"),
            (Affair::War, "war", "War", "affair:war"),
        ];
        let tabs = tabs.into_iter().filter(|t| !peace || t.0 != Affair::War);
        let mut heading = "";
        let tabs = tabs.map(|(a, sign, name, key)| {
            if affair == a {
                heading = name;
            }
            mark(sign, "", Act::Affair(a), key).tip(name).on(affair == a).tall(36).grow(1)
        });
        let far = w.relation(i).stance == Stance::Distant && affair != Affair::Trade;
        let body = match affair {
            _ if far => {
                words(Style::Small, FADED, "They know us only by our merchants. No gift or army would reach them.")
            }
            Affair::Trade => self.nation_trade(w, i),
            Affair::Give => self.nation_gifts(w, i),
            Affair::Ask => self.nation_requests(w, i),
            Affair::War => self.nation_war(w, i),
        };
        let tabs = row(tabs.collect()).gap(4);
        col(vec![tabs, line(Style::Head, INK, heading), body]).gap(8)
    }

    /// One thing that can be done: a picture, what it is, and what comes of it.
    fn choice<'a>(
        &self,
        icon: &str,
        name: String,
        note: (String, Rgba),
        deed: Option<Act>,
        key: &str,
        tip: String,
    ) -> Node<'a> {
        let (ink, note_ink, tint) = match deed {
            Some(_) => (INK, note.1, WHITE),
            None => (FADED, FADED, [255, 255, 255, 110]),
        };
        let parts = vec![
            picture(icon, 28, 28).tint(tint),
            line(Style::Bold, ink, name).grow(1),
            line(Style::Bold, note_ink, note.0).right(),
        ];
        let entry = row(parts).pad(8, 2).tall(32).face("slot");
        match deed {
            Some(act) => entry.press(act, key, tip),
            None => entry.tip(tip),
        }
    }
    /// The picture of a good is that of the place it is made in, or landed at.
    fn emblem(&self, g: Good) -> String {
        let makes = |d: &&BuildingDef| matches!(&d.kind, Kind::Producer { output, .. } if output.0 == g);
        format!("small/{}", self.defs.buildings.iter().find(makes).map_or("dock", |d| d.id.as_str()))
    }

    fn nation_trade<'a>(&self, w: &World, i: usize) -> Node<'a> {
        let (p, route) = (&self.defs.partners[i], &w.city.routes[i]);
        let title = |t: &str| line(Style::Small, FADED, t).right();
        let mut rows = vec![row(vec![space(0, 0), title("Pays"), title("Asks"), title("This year")])];
        let of = |list: &[Offer], g: Good| list.iter().find(|o| o.good == g).cloned();
        for g in Good::ALL {
            let (buys, sells) = (of(&p.buys, *g), of(&p.sells, *g));
            let Some(any) = buys.as_ref().or(sells.as_ref()) else { continue };
            let price = |o: &Option<Offer>, selling| match o {
                Some(o) => number(w.price(&self.defs, i, o, selling, false) as i64),
                None => "–".into(),
            };
            let done = g.amount(route.traded[g.i()]);
            let done = format!("{done}/{}", g.amount(w.quota(&self.defs, i, any) * LOAD));
            let cell = |c, t| line(Style::Small, c, t).right();
            rows.push(row(vec![
                line(Style::Small, INK, g.label()),
                cell(GREEN, price(&buys, true)),
                cell(INK, price(&sells, false)),
                cell(FADED, done),
            ]));
        }
        let goods = table(rows).striped().gap(8);
        let side = if !route.open {
            let act = Act::Do(Command::Route { partner: p.id.clone() });
            vec![
                button(t!("Open for {cost}", cost = p.cost), act, "route:open")
                    .tip("Paid once, in gifts and promises")
                    .able(w.trades(i) && w.city.money >= p.cost),
                words(
                    Style::Small,
                    FADED,
                    if w.by_sea(p) { "By ship, April to October" } else { "By caravan, all year" },
                ),
            ]
        } else if !w.trades(i) {
            vec![words(Style::Small, RED, "The route is closed until they think better of us.")]
        } else if w.by_sea(p) {
            let set = |add: bool| Act::Do(Command::Ship { partner: p.id.clone(), add });
            vec![
                stepper(t!("our ships: {n}", n = route.ships), set(false), set(true), "ships"),
                words(
                    Style::Small,
                    FADED,
                    t!("{n} waiting in port. They sell a third dearer and buy a fifth cheaper.", n = w.city.ships),
                ),
            ]
        } else if w.cut_off(&self.defs) {
            let text = "Caravans cannot reach us. Build a storehouse and join it by road to the main road.";
            vec![words(Style::Small, RED, text)]
        } else {
            vec![words(Style::Small, FADED, "Caravans call at a storehouse joined by road to the main road.")]
        };
        col(vec![goods, col(side)]).gap(10)
    }

    fn nation_gifts<'a>(&self, w: &World, i: usize) -> Node<'a> {
        let (p, k) = (&self.defs.partners[i], w.relation(i));
        let nation = || p.id.clone();
        let left = (4 - k.gifts).max(0);
        let up = |n: i32| (format!("+{n}"), GREEN);
        let mut list = vec![];
        if k.stance == Stance::Lord && k.owed > 0 {
            let act = Act::Do(Command::Tribute { nation: nation() });
            let name = t!("Tribute: {n} {n|shekel|shekels}", n = k.owed);
            let act = (w.city.money >= k.owed).then_some(act);
            let tip = tr("Half a year late, and they lose patience").into_owned();
            list.push(self.choice("small/counting_house", name, up(TRIBUTE_PAID), act, "tribute", tip));
        }
        let act = (left > 0 && w.city.money >= GIFT).then_some(Act::Do(Command::Gift { nation: nation() }));
        let name = t!("{n} {n|shekel|shekels}", n = GIFT);
        list.push(self.choice("small/mint", name, up(w.silver_gift(i)), act, "gift", String::new()));
        for (g, loads, worth, have) in self.presents(w, i) {
            let act = (have && left > 0).then_some(Act::Do(Command::Present { nation: nation(), good: g }));
            let tip = if !have {
                tr("We do not have enough of it in store")
            } else if p.buys.iter().any(|o| o.good == g) {
                tr("They buy this, so they will be glad of it")
            } else if p.sells.iter().any(|o| o.good == g) {
                tr("They make this themselves")
            } else {
                tr("They do not know this, but will be pleased")
            };
            let key = format!("give:{g:?}").to_lowercase();
            list.push(self.choice(
                &self.emblem(g),
                format!("{}: {}", tr(g.label()), g.amount(loads * LOAD)),
                up(worth),
                act,
                &key,
                tip.into(),
            ));
        }
        let text = if left > 0 {
            t!(
                "On the right, what a gift adds to their regard. Each gift in a year adds less. {n} {n|gift|gifts} left this year.",
                n = left
            )
        } else {
            tr("Four gifts a year are enough. More would only make them wonder.").into_owned()
        };
        col(vec![col(list).gap(3), words(Style::Small, FADED, text)]).gap(8)
    }
    /// Goods to offer as a gift: those in store first, and of these what pleases most.
    /// Good, loads, what it adds to their regard, and whether there is enough of it.
    fn presents(&self, w: &World, i: usize) -> Vec<(Good, i32, i32, bool)> {
        const MOST: usize = 8;
        let of = |g: &Good| {
            let (loads, worth) = w.present(&self.defs, i, *g);
            (*g, loads, worth, w.unpromised(&self.defs, *g) >= loads * LOAD)
        };
        let wanted = |g: Good| self.defs.partners[i].buys.iter().any(|o| o.good == g);
        let mut all: Vec<_> = Good::ALL.iter().map(of).filter(|x| x.3 || wanted(x.0)).collect();
        all.sort_by_key(|x| (!x.3, -x.2));
        all.truncate(MOST);
        all
    }

    fn nation_requests<'a>(&self, w: &World, i: usize) -> Node<'a> {
        let (defs, p) = (&self.defs, &self.defs.partners[i]);
        let nation = || p.id.clone();
        let (demand, men, might) = (w.demands(i), w.guard(), w.might(defs, i));
        let may = |regard: i32| w.grants(defs, i, regard).is_ok();
        // What stands in the way is worth more than the price.
        let row = |icon: &str, name: String, need: i32, cost: i32, able: bool, act: Command, key: &str| {
            let cost = (format!("-{}", w.asking_costs(i, cost)), RED);
            let tip = if demand {
                t!(
                    "They yield only to at least as many soldiers as they have. We have {men}, they have {might}.",
                    men,
                    might
                )
            } else {
                t!("They grant this from a regard of {n}", n = w.regard_to_grant(i, need))
            };
            self.choice(icon, name, cost, (able && may(need)).then_some(Act::Do(act)), key, tip)
        };
        let silver = t!("{n} {n|shekel|shekels}", n = w.purse(defs, i));
        let act = Command::AskSilver { nation: nation() };
        let mut list = vec![row("small/mint", silver, GIVES_GOODS, ASKED_SILVER, true, act, "ask:silver")];
        if !w.fortunes.peace && !demand {
            let danger = !w.city.threats.is_empty() || w.city.fighting;
            let name = tr("Twelve soldiers").into_owned();
            let act = Command::Aid { nation: nation() };
            list.push(row("small/barracks", name, GIVES_AID, ASKED_AID, danger, act, "aid"));
        }
        for o in &p.sells {
            let need = if o.good.is_food() { GIVES_FOOD } else { GIVES_GOODS };
            let key = format!("ask:{:?}", o.good).to_lowercase();
            let act = Command::Ask { nation: nation(), good: o.good };
            let name = format!("{}: {}", tr(o.good.label()), o.good.amount(ASKED_LOADS * LOAD));
            list.push(row(&self.emblem(o.good), name, need, ASKED_GOODS, true, act, &key));
        }
        let text = match w.grants(defs, i, GIVES_FOOD) {
            _ if w.relation(i).revolt => "They have risen against us. Only an army will bring them back.",
            _ if w.relation(i).stance == Stance::Lord => "An overlord takes tribute and grants nothing.",
            Err(Rejected::AskedLately) => "They granted us something less than a year ago.",
            Ok(()) if demand => "They fear our soldiers and will not refuse, but they will hate us for it.",
            Err(Rejected::Unafraid) => {
                "They do not like us, so asking is no use. They would yield only if our companies at home had at least as many soldiers as they do."
            }
            Ok(()) => {
                "One thing a year. On the right, what it costs in regard. Soldiers come only when we are in danger, and need a barracks."
            }
            Err(_) => "They do not think well enough of us to grant anything. Gifts would help.",
        };
        col(vec![col(list).gap(3), words(Style::Small, FADED, text)]).gap(8)
    }

    fn nation_war<'a>(&self, w: &World, i: usize) -> Node<'a> {
        let defs = &self.defs;
        let (p, k) = (&defs.partners[i], w.relation(i));
        if let Some(c) = w.city.campaigns.iter().find(|c| c.nation as usize == i) {
            let n = c.due.saturating_sub(w.tick).div_ceil(DAYS_PER_MONTH * TICKS_PER_DAY);
            let text = if c.home {
                t!("Our army is coming home. It will be here in {n} {n|month|months}.", n)
            } else {
                t!("Our army is on the way. It will be there in {n} {n|month|months}.", n)
            };
            return words(Style::Bold, INK, text);
        }
        let why = match k.stance {
            Stance::Vassal if !k.revolt => Some("They serve us already."),
            _ if w.ready().next().is_none() => Some("No company is ready to march. Raise one at the barracks."),
            _ => None,
        };
        if let Some(why) = why {
            return words(Style::Small, FADED, why);
        }
        let picked: Vec<u16> = w.ready().map(|c| c.id).filter(|c| self.picked.contains(c)).collect();
        let send = w.ready().map(|c| {
            let name = format!("{} {}", c.men, words::low(&tr(c.troop.label())));
            button(name, Act::Pick(c.id), format!("pick{}", c.id))
                .tip("Click to pick this company")
                .on(picked.contains(&c.id))
                .tall(26)
        });
        let send = grid(2, send.collect()).gap(4);
        let galleys = if w.by_sea(p) { picked.len() as i32 } else { 0 };
        let closed = w.by_sea(p) && w.date().is_rainy();
        let can = !picked.is_empty() && !w.city.fighting && w.city.galleys >= galleys && !closed;
        let conquer = (Aim::Conquer, tr("Conquer").into_owned(), "They will pay tribute every year");
        let aims = std::iter::once(conquer).chain(p.sells.iter().map(|o| {
            let tip = "Easier than conquest: only half their army will be there";
            (Aim::Plunder(o.good), t!("Plunder: {good:low}", good = o.good.label()), tip)
        }));
        let aims = aims.map(|(aim, name, tip)| {
            let odds = match w.odds(defs, i, aim, &picked) {
                _ if picked.is_empty() => (String::new(), FADED),
                Odds::Good => (tr("we should win").into_owned(), GREEN),
                Odds::Even => (tr("uncertain").into_owned(), [176, 116, 20, 255]),
                Odds::Poor => (tr("we should lose").into_owned(), RED),
            };
            let (key, icon) = match aim {
                Aim::Conquer => ("conquer".into(), "small/barracks".into()),
                Aim::Plunder(g) => (format!("plunder:{g:?}").to_lowercase(), self.emblem(g)),
            };
            let act = Act::Do(Command::March { nation: p.id.clone(), aim, companies: picked.clone() });
            self.choice(&icon, name, odds, can.then_some(act), &key, tr(tip).into_owned())
        });
        let aims = col(aims.collect()).gap(3);
        let n = p.months;
        let text = if closed {
            tr("No fleet sails before April.").into_owned()
        } else if w.by_sea(p) {
            t!(
                "{n} {n|month|months} by sea, with a galley for each company. In port: {have}.",
                n,
                have = w.city.galleys
            )
        } else {
            t!("{n} {n|month|months} on foot.", n)
        };
        let red = closed || w.city.galleys < galleys;
        col(vec![
            line(Style::Small, FADED, "Who marches"),
            send,
            line(Style::Small, FADED, "What for"),
            aims,
            words(Style::Small, if red { RED } else { FADED }, text),
        ])
        .gap(6)
    }

    pub(crate) fn page_gods<'a>(&self, w: &World) -> Node<'a> {
        let square = w.square(&self.defs).is_some();
        let mut rites: Vec<Node> = vec![];
        for s in Scale::ALL {
            let tip = match s {
                Scale::Common => "Held at once. It needs a temple and nothing more.",
                Scale::Great => "Two months of preparation, and a procession to the festival square.",
                Scale::Grand => {
                    "Three months of preparation, food and lamps for everyone, and a name that is heard abroad."
                }
            };
            let key = format!("rite:{s:?}").to_lowercase();
            rites.push(button(s.label(), Act::Rite(*s), key).tip(tip).on(self.rite == *s));
        }
        let needs = loads_of(&w.feast_goods(self.rite)).join(", ");
        let (need, bad) = if self.rite != Scale::Common && !square {
            (tr("Needs a festival square.").into_owned(), true)
        } else if !needs.is_empty() {
            (t!("Goods needed: {list}", list = needs), false)
        } else {
            (String::new(), false)
        };
        let mut parts = vec![
            words(
                Style::Small,
                FADED,
                "A temple serves four hundred people. A god who is honoured well enough gives the city a blessing; a god without a temple takes no interest, and no offence.",
            ),
            row(vec![grid(3, rites), words(Style::Small, if bad { RED } else { FADED }, need)]).tall(32).gap(14),
        ];
        let mut gods = vec![];
        for g in God::ALL {
            let i = g.i();
            let (d, goal, blessed) = (w.city.devotion[i], w.devotion_goal(&self.defs, *g), w.blessed(*g));
            let state = if goal == 0 {
                "has no temple here"
            } else if blessed {
                "blesses the city"
            } else if goal >= BLESSING {
                "is growing fond of the city"
            } else {
                "wants another temple"
            };
            let ready = goal > 0
                && w.tick >= w.city.feast_after
                && w.city.festival.is_none()
                && (self.rite == Scale::Common || square);
            let cost = t!("Feast, {n} {n|shekel|shekels}", n = w.feast_cost(self.rite));
            let feast = button(
                cost,
                Act::Do(Command::Feast { god: *g, scale: self.rite }),
                format!("feast:{g:?}").to_lowercase(),
            )
            .tip("Pleases the god at once, and the people for a season. Twice a year at most.")
            .able(ready);
            let stele = picture(format!("ornament/{}", ["melqart", "astarte", "eshmun", "baal"][i]), 108, 138);
            let about = vec![
                row(vec![spring(), stele, spring()]),
                words(Style::Head, INK, g.label()).mid(),
                words(Style::Small, if blessed { GREEN } else { FADED }, state).mid(),
                bar(d, if blessed { FULL } else { [150, 80, 140, 255] }).goal(BLESSING),
                feast,
                words(Style::Body, INK, g.gift()),
            ];
            gods.push(col(about).gap(6).pad(12, 12).grow(1).face(if blessed { "slot_on" } else { "slot" }));
        }
        parts.push(grid(4, gods).gap(8));
        if let Some(f) = w.city.festival {
            let n = f.due.saturating_sub(w.tick).div_ceil(TICKS_PER_DAY);
            let god = f.god.label();
            let text = t!("The city is getting ready for the festival of {god}: {n} {n|day|days}.", god, n);
            parts.push(words(Style::Bold, INK, text));
        } else if w.tick < w.city.feast_until {
            parts.push(words(Style::Bold, GREEN, "The city is still talking of the feast."));
        }
        col(parts).gap(8)
    }

    /// Who is on the way or before the harbour, and what can be done about it.
    fn dangers<'a>(&self, w: &World) -> Vec<Node<'a>> {
        let (c, defs) = (&w.city, &self.defs);
        let mut parts = vec![];
        for (at, t) in c.threats.iter().enumerate() {
            let raid = &w.scenario.raids[t.raid as usize];
            let days = t.due.saturating_sub(w.tick) / TICKS_PER_DAY;
            let (from, men, n) = (&raid.from, raid.men, days.div_ceil(DAYS_PER_MONTH));
            let text = if days == 0 {
                t!("{from}: {men} {men|man is|men are} here", from, men)
            } else {
                t!("{from}: {men} {men|man|men} in {n} {n|month|months}", from, men, n)
            };
            let mut ways: Vec<Node> = vec![];
            if raid.ransom > 0 {
                let pay = t!("Pay {n} {n|shekel|shekels}", n = raid.ransom);
                ways.push(
                    button(pay, Act::Do(Command::Ransom { threat: at }), format!("ransom{at}"))
                        .tip("They will take it and go home")
                        .able(c.money >= raid.ransom)
                        .tall(26),
                );
            }
            if w.foe_of(defs, t.raid).is_some() {
                ways.push(
                    button("Submit", Act::Do(Command::Submit { threat: at }), format!("submit{at}"))
                        .tip("Bow to them, and pay tribute every year")
                        .tall(26),
                );
            }
            let about = col(vec![words(Style::Bold, RED, text), words(Style::Small, INK, &raid.text)]).grow(1);
            let entry = vec![picture("mark/problems", 28, 28), about, col(ways).wide(156)];
            parts.push(row(entry).gap(10).pad(12, 7).face("slot"));
        }
        if let Some(b) = &w.fortunes.blockade {
            let text = match b.nation {
                Some(i) => t!("Ships from {nation} shut the harbour", nation = tr(&defs.partners[i as usize].name)),
                None => tr("Corsairs lie before the harbour").into_owned(),
            };
            let what = "No merchant and no fishing boat can pass. War galleys can drive them off.";
            let about = col(vec![words(Style::Bold, RED, text), words(Style::Small, INK, what)]).grow(1);
            let mut ways = vec![];
            if b.toll > 0 {
                let pay = t!("Pay {n} {n|shekel|shekels}", n = b.toll);
                let pay = button(pay, Act::Do(Command::Toll), "toll").tip("They will take it and go home");
                ways.push(pay.able(c.money >= b.toll).tall(26));
            }
            let entry = vec![picture("mark/problems", 28, 28), about, col(ways).wide(156)];
            parts.push(row(entry).gap(10).pad(12, 7).face("slot"));
        }
        parts
    }
    /// A row for each company, with its orders.
    fn companies<'a>(&self, w: &World) -> Vec<Node<'a>> {
        let (c, defs) = (&w.city, &self.defs);
        let mut rows = vec![];
        for (n, k) in c.companies.iter().enumerate() {
            let name = match k.guests {
                Some((i, _)) => t!("Men of {nation}", nation = tr(&defs.partners[i as usize].name)),
                None => {
                    let place = c.companies[..n].iter().filter(|c| c.guests.is_none()).count();
                    let which = ["First", "Second", "Third", "Fourth", "Fifth", "Sixth"][place.min(5)];
                    t!("{which} {troop:low}", which, troop = k.troop.label())
                }
            };
            let at = if k.away {
                "on campaign"
            } else if k.broken {
                "in disorder"
            } else if k.post.is_some() {
                "in the field"
            } else {
                "at the barracks"
            };
            let orders = vec![
                button("Send…", Act::Tool(Tool::Muster(k.id)), format!("muster{n}"))
                    .tip("Then click where they should stand")
                    .able(k.men > 0 && !k.broken && !k.away),
                button("Home", Act::Do(Command::Muster { company: k.id, at: None }), format!("home{n}"))
                    .tip("Back to the barracks")
                    .able(k.post.is_some()),
                button("Disband", Act::Do(Command::Disband { company: k.id }), format!("disband{n}"))
                    .tip("The men go back to their trades")
                    .able(!k.away),
            ];
            rows.push(
                row(vec![
                    line(Style::Bold, INK, name),
                    line(Style::Body, INK, t!("{have} of {all}", have = k.men, all = COMPANY)).right(),
                    bar(k.morale, if k.morale < 40 { LOW } else { FULL }),
                    line(Style::Small, if k.broken { RED } else { FADED }, at),
                    grid(3, orders.into_iter().map(|b| b.tall(26)).collect()).gap(4),
                ])
                .pad(0, 3),
            );
        }
        rows
    }
    pub(crate) fn page_army<'a>(&self, w: &World) -> Node<'a> {
        let c = &w.city;
        let defs = &self.defs;
        if w.fortunes.peace {
            return words(Style::Body, GREEN, PEACE);
        }
        let mut parts = self.dangers(w);
        if c.threats.is_empty() {
            let here = w.raiders() > 0;
            let text = if here { "Raiders are in the city!" } else { "No enemy has been seen." };
            parts.push(words(Style::Body, if here { RED } else { GREEN }, text));
        }
        let text = t!(
            "Soldiers: {men} · Weapons in store: {loads} · Raids beaten off: {raids} · Raiders slain: {slain}",
            men = w.soldiers(),
            loads = Good::Weapons.amount(w.stored(defs, Good::Weapons)),
            raids = c.raids_met,
            slain = c.slain
        );
        parts.push(words(Style::Small, FADED, text));
        parts.push(table(self.companies(w)));
        let barracks = w.buildings.iter().any(|(_, b)| defs.b(b.def).kind == Kind::Barracks);
        if c.companies.is_empty() {
            let text = if barracks {
                "The barracks is empty. Raise a company."
            } else {
                "A city without a barracks can only pay, or hide."
            };
            parts.push(words(Style::Body, FADED, text));
        }
        let raise = [
            (Troop::Spearmen, "Shield and spear. Each man needs a load of weapons. A second company needs a great house to lead it, and so on."),
            (Troop::Archers, "They bring their own bows, and shoot over five tiles. They do not like to be reached."),
        ]
        .map(|(t, tip)| {
            let key = format!("raise:{t:?}").to_lowercase();
            button(t!("Raise {troop:low}", troop = t.label()), Act::Do(Command::Raise { troop: t }), key)
                .tip(tip)
                .able(barracks)
                .tall(30)
        });
        parts.push(grid(2, raise.into()));
        parts.push(words(Style::Small, FADED, "A barracks houses two companies. Recruits come from the people, one in eight at most, and are paid by the treasury. The dead are not replaced for free: the city is smaller without them."));
        col(parts).gap(10)
    }
}
