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
        let docks = w.buildings.iter().any(|(_, b)| defs.b(b.def).kind == Kind::Dock);
        let stores = w.buildings.iter().any(|(_, b)| matches!(defs.b(b.def).kind, Kind::Store { food: false, .. }));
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
                (number(w.stored(defs, g) as i64), INK),
                (price(&pay), tint(&pay, true)),
                (price(&ask), tint(&ask, false)),
                (format!("{done}/{}", done + left), INK),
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
                Trade::Export => t!("keep {n}", n = number(n as i64)),
                _ => t!("up to {n}", n = number(n as i64)),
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
        col([Some(map), chosen.map(|i| self.nation(w, i))].into_iter().flatten().collect()).gap(8)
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

    /// Everything about one nation, below the map.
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
        top.push(spring());
        let peace = w.fortunes.peace;
        let affair = if peace && self.affair == Affair::War { Affair::Trade } else { self.affair };
        let mut tabs = vec![(Affair::Trade, "Trade"), (Affair::Favours, "Favours"), (Affair::War, "War")];
        tabs.truncate(if peace { 2 } else { 3 });
        let wide = tabs.len();
        let tabs = tabs.into_iter().map(|(a, name)| {
            button(name, Act::Affair(a), format!("affair:{name}").to_lowercase()).on(affair == a).tall(26)
        });
        top.push(grid(wide, tabs.collect()).gap(2));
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
        let mut below = vec![words(Style::Bold, colour, state)];
        if k.stance != Stance::Distant {
            let regard = vec![
                line(Style::Small, FADED, "Regard"),
                bar(k.regard, if k.regard < 30 { LOW } else { FULL }).tall(11).wide(174),
            ];
            let tip = "What they think of the city. Gifts and kept promises raise it.";
            below.push(row(regard).wide(240).tip(tip));
        }
        let body = match affair {
            Affair::Trade => self.nation_trade(w, i),
            Affair::Favours => self.nation_favours(w, i),
            Affair::War => self.nation_war(w, i),
        };
        col(vec![row(top), row(below), body])
    }

    fn nation_trade<'a>(&self, w: &World, i: usize) -> Node<'a> {
        let (p, route) = (&self.defs.partners[i], &w.city.routes[i]);
        let mut about = vec![words(Style::Small, INK, &p.text)];
        for (buys, list) in [(true, &p.buys), (false, &p.sells)] {
            let one = |x: &Offer| {
                let done = route.traded[x.good.i()] / LOAD;
                format!(
                    "{} {} ({done}/{})",
                    words::low(&tr(x.good.label())),
                    number(w.price(&self.defs, i, x, buys, false) as i64),
                    w.quota(&self.defs, i, x)
                )
            };
            let list = list.iter().map(one).collect::<Vec<_>>().join(", ");
            about.push(words(
                Style::Small,
                INK,
                if buys { t!("Buys: {list}.", list) } else { t!("Sells: {list}.", list) },
            ));
        }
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
        } else {
            vec![words(Style::Small, FADED, "Caravans call at a storehouse with room beside a road.")]
        };
        // The offers take two thirds, and the route the rest.
        row(vec![col(about).gap(2).grow(3), col(side).grow(1)]).gap(20).top()
    }

    fn nation_favours<'a>(&self, w: &World, i: usize) -> Node<'a> {
        let (p, k) = (&self.defs.partners[i], w.relation(i));
        if k.stance == Stance::Distant {
            let text = "They know us only by our merchants. No gift or army would reach them.";
            return words(Style::Body, FADED, text);
        }
        let nation = || p.id.clone();
        let mut deeds = vec![
            button(t!("Gift, {n} {n|shekel|shekels}", n = GIFT), Act::Do(Command::Gift { nation: nation() }), "gift")
                .tip("Each gift in a year is worth less than the one before")
                .able(k.gifts < 4 && w.city.money >= GIFT),
        ];
        if !w.fortunes.peace {
            deeds.push(
                button("Ask for soldiers", Act::Do(Command::Aid { nation: nation() }), "aid")
                    .tip("Twelve men, when the city is threatened. You need a barracks.")
                    .able((!w.city.threats.is_empty() || w.city.fighting) && w.grants(i, GIVES_AID).is_ok()),
            );
        }
        if k.stance == Stance::Lord && k.owed > 0 {
            let pay = t!("Pay tribute, {n} {n|shekel|shekels}", n = k.owed);
            deeds.push(
                button(pay, Act::Do(Command::Tribute { nation: nation() }), "tribute")
                    .tip("Half a year late, and they lose patience")
                    .able(w.city.money >= k.owed),
            );
        }
        let mut goods = vec![line(Style::Small, INK, "Ask for four loads of")];
        for o in &p.sells {
            let act = Act::Do(Command::Ask { nation: nation(), good: o.good });
            let need = if o.good.is_food() { GIVES_FOOD } else { GIVES_GOODS };
            let key = format!("ask:{:?}", o.good).to_lowercase();
            let name = words::low(&tr(o.good.label()));
            goods.push(button(name, act, key).tip("Once a year").able(w.grants(i, need).is_ok()).tall(26));
        }
        let text = match w.grants(i, GIVES_FOOD) {
            Err(Rejected::AskedLately) => "They granted us something less than a year ago.",
            Ok(()) => "Friends share food readily, goods if they like us well, and soldiers if they love us.",
            Err(_) => "They do not think well enough of us to grant anything. Gifts would help.",
        };
        col(vec![row(deeds), row(goods), words(Style::Small, FADED, text)]).gap(6)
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
            Stance::Distant => Some("They know us only by our merchants. No gift or army would reach them."),
            Stance::Vassal if !k.revolt => Some("They serve us already."),
            _ if w.ready().next().is_none() => Some("No company is ready to march. Raise one at the barracks."),
            _ => None,
        };
        if let Some(why) = why {
            return words(Style::Body, FADED, why);
        }
        let picked: Vec<u16> = w.ready().map(|c| c.id).filter(|c| self.picked.contains(c)).collect();
        let mut send = vec![line(Style::Small, INK, "Send")];
        for c in w.ready() {
            let name = format!("{} {}", c.men, words::low(&tr(c.troop.label())));
            send.push(
                button(name, Act::Pick(c.id), format!("pick{}", c.id))
                    .tip("Click to pick this company")
                    .on(picked.contains(&c.id))
                    .tall(26),
            );
        }
        let galleys = if w.by_sea(p) { picked.len() as i32 } else { 0 };
        let closed = w.by_sea(p) && w.date().is_rainy();
        let can = !picked.is_empty() && !w.city.fighting && w.city.galleys >= galleys && !closed;
        let mut goals = vec![line(Style::Small, INK, "in order to")];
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
            let act = Act::Do(Command::March { nation: p.id.clone(), aim, companies: picked.clone() });
            let key = match aim {
                Aim::Conquer => "conquer".into(),
                Aim::Plunder(g) => format!("plunder:{g:?}").to_lowercase(),
            };
            let under = paint(0, 3, move |pen, r| pen.p.fill(rect(r.x + 8, r.y, r.w - 16, r.h), colour));
            goals.push(col(vec![button(name, act, key).tip(tip).able(can).tall(26), under]).gap(1));
        }
        let n = p.months;
        let text = if w.by_sea(p) && closed {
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
        let key = "Under each aim: green, we should win; amber, it could go either way; red, we should lose.";
        col(vec![
            row(send),
            row(goals),
            words(Style::Small, if closed || w.city.galleys < galleys { RED } else { FADED }, text),
            words(Style::Small, FADED, key),
        ])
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
        let one = |(g, n): &(Good, i32)| format!("{} {}", number(*n as i64), words::low(&tr(g.label())));
        let needs = w.feast_goods(self.rite).iter().map(one).collect::<Vec<_>>().join(", ");
        let (need, bad) = if self.rite != Scale::Common && !square {
            (tr("Needs a festival square.").into_owned(), true)
        } else if !needs.is_empty() {
            (t!("Loads needed: {list}", list = needs), false)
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
            let about = col(vec![
                row(vec![
                    line(Style::Head, INK, g.label()),
                    line(Style::Small, if blessed { GREEN } else { FADED }, state),
                ])
                .gap(16),
                words(Style::Body, INK, g.gift()),
                bar(d, if blessed { FULL } else { [150, 80, 140, 255] }).goal(BLESSING),
            ]);
            let cost = t!("Feast, {n} {n|shekel|shekels}", n = w.feast_cost(self.rite));
            let feast = button(
                cost,
                Act::Do(Command::Feast { god: *g, scale: self.rite }),
                format!("feast:{g:?}").to_lowercase(),
            )
            .tip("Pleases the god at once, and the people for a season. Twice a year at most.")
            .able(ready);
            let sign = picture(format!("sign/{}", ["pillar", "star", "serpent", "storm"][i]), 24, 24);
            parts.push(row(vec![sign, about.grow(1), feast]).gap(16).pad(14, 8).face(if blessed {
                "slot_on"
            } else {
                "slot"
            }));
        }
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
            "Soldiers: {men} · Loads of weapons in store: {loads} · Raids beaten off: {raids} · Raiders slain: {slain}",
            men = w.soldiers(),
            loads = w.stored(defs, Good::Weapons) / LOAD,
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
