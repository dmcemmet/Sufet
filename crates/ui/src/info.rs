//! The panel about one building or one person.
use crate::advisors::{FULL, LOW, heap};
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

    /// Whom or what the paper is about.
    fn subject(&self) -> String {
        match (self.walker, self.selected) {
            (Some(w), _) => format!("info:w{}", w.idx),
            (_, b) => format!("info:b{}", b.map_or(0, |b| b.idx)),
        }
    }
    /// A paper in the middle of the city, as high as what is on it.
    fn paper<'a>(&self, pen: &mut Pen, title: &str, leaf: Option<&str>, body: Vec<Node<'a>>) {
        // Each part keeps the most room it has had, so that nothing jumps about while the
        // paper is open and the city lives on. Another house is another paper.
        let of = self.subject();
        let least = body.iter().map(|n| n.least(&pen.p)).max().unwrap_or(0);
        let wide = 396.max(least + 48).max(pen.p.width(Style::Title, title) + 160);
        let mut wide = pen.rolls.keep(&of, (wide, 0)).0;
        let part = |(i, n): (usize, Node<'a>)| {
            let high = n.high(&pen.p, wide - 48);
            let high = pen.rolls.keep(&format!("{of}:{i}"), (0, high)).1;
            n.tall(high)
        };
        let body = col(body.into_iter().enumerate().map(part).collect()).gap(6);
        let field = self.field();
        let room = field.h - 24;
        if body.high(&pen.p, wide - 48) + 74 > room {
            // Beside the track of the scroll there must be as much room.
            wide += kit::TRACK;
        }
        let h = (body.high(&pen.p, wide - 48) + 74).min(room);
        let r = rect(field.x + (field.w - wide) / 2, field.y + (field.h - h) / 2, wide, h);
        pen.panel(r, title);
        pen.sign(rect(r.x + r.w - 40, r.y + 14, 26, 24), "close", Act::Deselect, "info:close", "Close (Esc)", false);
        if let Some(leaf) = leaf {
            let sign = rect(r.x + r.w - 72, r.y + 14, 26, 24);
            pen.sign(sign, "help", Act::Read(leaf.into()), "info:help", "How this works", false);
        }
        scroll("info", body).put(pen, rect(r.x + 24, r.y + 56, r.w - 48, h - 74));
    }

    fn draw_walker(&self, pen: &mut Pen, w: &World, x: &Walker) {
        if let Some((name, body)) = self.tale(w, x) {
            return self.paper(pen, &name, None, body);
        }
        let from = x
            .home
            .and_then(|h| w.buildings.get(h))
            .map(|b| match &b.house {
                Some(h) => &self.defs.tiers[h.tier as usize].name,
                None => &self.defs.b(b.def).name,
            })
            .map(|house| t!("{who}, from the {house:low}", who = x.kind.label(), house));
        let from = from.unwrap_or_else(|| tr(x.kind.label()).into_owned());
        let said = t!("“{line}”", line = w.walker_line(&self.defs, x));
        let mut body = vec![words(Style::Bold, FADED, from), words(Style::Body, INK, said)];
        if let Some((g, n)) = x.cargo {
            body.push(words(Style::Bold, INK, t!("Carrying {n} {good:low}", n = g.amount(n), good = g.label())));
        } else if let Some(k) = x.company.and_then(|c| w.company(c)) {
            body.push(row(vec![
                button("Send…", Act::Tool(Tool::Muster(k.id)), "info:muster")
                    .tip("Then click where they should stand")
                    .able(!k.broken)
                    .wide(120),
                button("Home", Act::Do(Command::Muster { company: k.id, at: None }), "info:home"),
            ]));
        } else if x.kind.is_roamer() {
            body.push(words(Style::Small, FADED, t!("Houses served on this round: {n}", n = x.served)));
        }
        self.paper(pen, x.full_name(), None, body);
    }

    fn draw_building(&self, pen: &mut Pen, w: &World, id: Id, b: &Building) {
        let d = self.defs.b(b.def);
        let leaf = self.pack.codex.leaf(&d.id).map(|l| l.id.as_str());
        let mut texts: Vec<(String, Rgba, Vec<String>)> = vec![];
        for (r, text, below) in sim::points(&w.explain(&self.defs, id)).into_iter().take(4) {
            let c = match r {
                r if r.is_problem() => RED,
                Reason::Working => GREEN,
                _ => INK,
            };
            texts.push((text, c, below));
        }
        if b.house.is_some() && w.house_stench(b) > 0 {
            texts.push(("The wind brings a stench here.".into(), RED, vec![]));
        }
        let point = |(t, c, below): (String, Rgba, Vec<String>)| {
            let item = |t| row(vec![line(Style::Body, c, "   –"), words(Style::Body, c, t)]).top();
            let head = row(vec![line(Style::Body, c, "•"), words(Style::Body, c, t)]).top();
            col(std::iter::once(head).chain(below.into_iter().map(item)).collect()).gap(0)
        };
        let mut body = vec![col(texts.into_iter().map(point).collect()).gap(0)];
        let house = b.house.as_ref().filter(|h| h.people > 0);
        let goods: Vec<Good> = match &d.kind {
            Kind::Store { food, .. } => Good::ALL
                .iter()
                .copied()
                .filter(|g| g.is_food() == *food)
                .filter(|g| {
                    // What this land can never have is left out, unless it lies here all the same.
                    let known = b.stock[g.i()] > 0 || w.can_have(&self.defs, *g);
                    pen.rolls.once(&format!("{}:{g:?}", self.subject()), known)
                })
                .collect(),
            _ => vec![],
        };
        // What a workshop works with is always listed, and what has been here while the
        // paper is open stays in the list.
        let mut listed = |g: &Good| {
            let works = match &d.kind {
                Kind::Producer { inputs, output, .. } => output.0 == *g || inputs.iter().any(|i| i.0 == *g),
                Kind::Mint { input, .. } => input.0 == *g,
                _ => false,
            };
            pen.rolls.once(&format!("{}:{g:?}", self.subject()), works || b.stock[g.i()] > 0)
        };
        let all = Good::ALL.iter().copied();
        let wares = w.wares(&self.defs, id);
        let held: Vec<Good> =
            if goods.is_empty() && wares.is_empty() { all.filter(&mut listed).collect() } else { vec![] };
        let posts = w.posts(&self.defs, b);
        // Workers are asked for here, unless the governor has closed the place.
        let work = posts > 0 || b.closed;
        let link = match d.kind {
            Kind::Dock { .. } => Some(("Trade…", Page::Trade, "info:trade", "Choose what to buy and sell")),
            Kind::Shipyard { war: true, .. } => {
                Some(("Nations…", Page::Routes, "info:nations", "Send your galleys to war"))
            }
            Kind::Shipyard { .. } => Some(("Routes…", Page::Routes, "info:routes", "Give your ships a route")),
            Kind::Barracks | Kind::Tower { .. } => {
                Some(("The army…", Page::Army, "info:army", "Raise and send companies"))
            }
            Kind::Temple { .. } => Some(("The gods…", Page::Gods, "info:gods", "Devotion and feasts")),
            Kind::Hall => Some(("Heroes…", Page::Heroes, "info:heroes", "Call a hero to live here")),
            Kind::Square => Some(("Festivals…", Page::Gods, "info:gods", "Choose a god and a kind of feast")),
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
        if let Some(h) = house {
            body.extend(self.home(w, b, h));
            body.extend(self.history(&d.id).map(|n| row(vec![n])));
            return self.paper(pen, &self.defs.tiers[h.tier as usize].name, leaf, body);
        }
        if work {
            let c = if b.workers >= posts { GREEN } else { RED };
            let (name, tip) = if b.closed {
                ("Open again", "Let people work here")
            } else {
                ("Close down", "Stop the work and free its workers for other posts")
            };
            let act = Act::Do(Command::Close { at: b.at, closed: !b.closed });
            body.push(row(vec![
                fact("Workers", t!("{have} of {all}", have = b.workers, all = posts), c).grow(1),
                space(8, 0),
                button(name, act, "info:shut").tip(tip).on(b.closed).tall(26).wide(150),
            ]));
        }
        let gauge = |name: &str, have: i32, all: i32, c: Rgba| {
            row(vec![
                line(Style::Body, INK, name).wide(70),
                bar(have * 100 / all, c).tall(14),
                line(Style::Bold, INK, format!("{have}/{all}")).right().room(format!("{all}/{all}")),
            ])
        };
        if let Some((have, all)) = works {
            body.push(gauge("Stages", have, all, [150, 80, 140, 255]));
        }
        if let Kind::Store { food, capacity } = d.kind {
            let (full, all) = shelves(b, food, capacity);
            let c = if full >= all { LOW } else { FULL };
            body.push(gauge(if food { "Food" } else { "Bays" }, full, all, c));
        }
        if let Kind::Dock { capacity } = d.kind {
            let (full, all) = shelves(b, false, capacity);
            body.push(gauge("Bays", full, all, if full >= all { LOW } else { FULL }));
        }
        if let Kind::Cistern { capacity, .. } = d.kind {
            body.push(gauge("Water", b.water, capacity, [70, 150, 200, 255]));
        }
        if !wares.is_empty() {
            body.push(stall(&wares));
        }
        if !held.is_empty() {
            body.push(col(held.iter().map(|g| fact(g.label(), g.amount(b.stock[g.i()]), INK)).collect()).gap(6));
        }
        // Two lists for each good: what to do with it, and the most that is taken in.
        // Lines stand closer in a long list, so that all of it is seen on a small screen.
        let (tall, air) = if goods.len() > 14 { (21, 0) } else { (22, 1) };
        let orders = goods.iter().map(|g| {
            let list = |kind: &str, wide: i32| {
                let key = crate::menus::store_key(kind, *g);
                let now = self.choices_of(&key).into_iter().find(|c| c.on);
                let (name, tip) = now.map_or(Default::default(), |c| (c.name, c.tip));
                self.combo(&name, &key, tip).tall(tall).wide(wide)
            };
            let takes = matches!(b.orders[g.i()], Order::Accept | Order::Fetch);
            row(vec![
                line(Style::Small, INK, g.label()),
                figure(Style::Bold, INK, g.count(b.stock[g.i()])),
                list("order", 130),
                // Its place is kept, so that nothing moves.
                if takes { list("most", 110) } else { space(110, tall) },
            ])
            .pad(0, air)
        });
        if !goods.is_empty() {
            let all = |name: &str, tip: &str, order: Order| {
                let on = goods.iter().all(|g| b.orders[g.i()] == order);
                let key = format!("order:all:{order:?}").to_lowercase();
                button(name, Act::Do(Command::OrderAll { at: b.at, order }), key).tip(tip).on(on).tall(26).grow(1)
            };
            body.push(row(vec![
                all("Accept all", "Take everything that is brought", Order::Accept),
                all("Refuse all", "Take nothing more of anything", Order::Refuse),
            ]));
            let title = |t: &str| line(Style::Small, FADED, t);
            let titles = row(vec![space(1, 1), title("In store").right(), title("Order"), title("At most")]);
            body.push(table(std::iter::once(titles).chain(orders).collect()).gap(8));
        }
        let more = link.map(|(name, page, key, tip)| button(name, Act::Open(page), key).tip(tip).wide(170));
        let more: Vec<Node> = more.into_iter().chain(self.history(&d.id)).collect();
        if !more.is_empty() {
            body.push(row(more));
        }
        body.push(words(Style::Small, FADED, &d.text));
        self.paper(pen, self.called(w, d), leaf, body);
    }

    /// To the leaf of the codex about a kind of building.
    fn history<'a>(&self, building: &str) -> Option<Node<'a>> {
        let act = Act::Read(self.pack.codex.on(building)?.id.clone());
        Some(button("History…", act, "info:history").tip("What is known of such places").wide(120))
    }

    /// What there is to say about a house that people live in.
    fn home<'a>(&self, w: &World, b: &Building, h: &House) -> Vec<Node<'a>> {
        let t = &self.defs.tiers[h.tier as usize];
        let desire = w.house_desire(b);
        let tax = t.tax * w.city.tax_rate / 10 * h.people / t.people;
        let facts = vec![
            fact("People", t!("{have} of {all}", have = h.people, all = t.people), INK),
            fact("Mood", format!("{:+}", h.mood), if h.mood >= 0 { GREEN } else { RED }),
            fact("Desirability", desire.to_string(), if desire < 0 { RED } else { INK }),
            fact("Tax a year", tax.to_string(), INK),
        ];
        let larder = Good::ALL.iter().filter(|g| h.stock[g.i()] > 0);
        // Of wares a house has less than a load, so they are only named.
        let one = |g: &Good| if g.is_food() { heap(*g, h.stock[g.i()]) } else { words::low(&tr(g.label())) };
        let larder: Vec<String> = larder.map(one).collect();
        let larder = if larder.is_empty() {
            "Nothing in the larder.".into()
        } else {
            t!("In the larder: {list}.", list = larder.join(", "))
        };
        let well = w.has_well(b);
        let faith = footprint(b.at, b.size).any(|p| w.shrines[w.map.i(p)]);
        let one = |s: &Service| {
            let near = *s == Service::Sweet && well || *s == Service::Faith && faith;
            let on = h.services[s.i()] > 0 || near;
            let name = match s {
                Service::Sweet if h.services[s.i()] == 0 && well => "Well",
                Service::Faith => "Faith",
                s => s.label(),
            };
            let mark = picture(if on { "sign/check" } else { "sign/close" }, 22, 22);
            let mark = mark.tint(if on { WHITE } else { [255, 255, 255, 110] });
            row(vec![mark, line(Style::Small, if on { INK } else { FADED }, name)]).gap(2).whole()
        };
        vec![
            grid(2, facts).gap(24).grow(1),
            words(Style::Small, FADED, larder),
            grid(4, Service::ALL.iter().map(one).collect()).gap(4).grow(1),
        ]
    }
}

/// What a bazaar sells: how much lies on its stall and in the stores of the city, and how
/// it goes with each good.
fn stall<'a>(wares: &[Ware]) -> Node<'a> {
    let head = |t: &str| line(Style::Small, FADED, t).right();
    let coming = |g: Good, n: i32| t!("Buying: {n}", n = g.count(n));
    let mut rows = vec![row(vec![space(1, 1), head("At the stall"), head("In the stores"), space(1, 1)])];
    rows.extend(wares.iter().map(|x| {
        let (c, state) = match x.supply {
            Supply::Coming(n) => (GREEN, coming(x.good, n)),
            Supply::OnSale => (INK, "On sale".into()),
            Supply::Waits => (INK, "To be bought".into()),
            Supply::RunsOut => (RED, "Running out".into()),
            Supply::Missing => (RED, "Missing".into()),
            Supply::Unwanted => (FADED, "No demand".into()),
        };
        let n = |n: i32| figure(Style::Bold, if n > 0 { INK } else { FADED }, x.good.count(n));
        let state = line(Style::Body, c, state).room(coming(Good::Fish, 8888));
        row(vec![line(Style::Body, INK, x.good.label()), n(x.here), n(x.stored), state])
    }));
    table(rows).gap(10)
}
