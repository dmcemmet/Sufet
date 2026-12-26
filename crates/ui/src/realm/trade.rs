//! What to buy and sell, and what the markets say.
use super::*;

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
    pub(super) fn word_from_markets<'a>(&self, w: &World) -> Option<Node<'a>> {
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
}
