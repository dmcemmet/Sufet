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
        "Open routes on the world page. Ships need a dock and sail from April to October; caravans come to a storehouse all year. Your own ships, from a shipyard, get better prices. Some markets rise and fall: the Trade page says which, and why.",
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
        "Heroes",
        "In some cities a hero may be called: build a hall and fetch all that they ask for. A hero helps the city, fights raiders and goes on quests. A beast can be killed by one hero only, so do not send that one away.",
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
];

/// The colour of a bar that is good, or on its way.
pub(crate) const FULL: Rgba = [92, 150, 60, 255];
pub(crate) const PART: Rgba = [206, 150, 50, 255];
pub(crate) const LOW: Rgba = [200, 90, 50, 255];

pub(crate) fn head<'a>(text: impl Into<String>) -> Node<'a> {
    line(Style::Head, INK, text).tall(26)
}
/// Two columns of equal width.
pub(crate) fn halves<'a>(left: Vec<Node<'a>>, right: Vec<Node<'a>>) -> Node<'a> {
    grid(2, vec![col(left), col(right)]).gap(30).grow(1)
}

/// Some loads of each of these goods, as in "4 olive oil".
pub(crate) fn loads_of(goods: &[(Good, i32)]) -> Vec<String> {
    goods.iter().map(|(g, n)| heap(*g, n * LOAD)).collect()
}
/// An amount of a good for the middle of a sentence.
pub(crate) fn heap(g: Good, units: i32) -> String {
    format!("{} {}", g.amount(units), words::low(&tr(g.label())))
}

impl Game {
    /// The space left of the sidebar and under the top bar.
    pub(crate) fn field(&self) -> Rect {
        let (w, h) = self.units();
        rect(0, TOP, w - SIDE, h - TOP - self.skirt())
    }

    pub(crate) fn draw_page(&self, pen: &mut Pen, w: &World, page: Page) {
        let (title, body) = match page {
            Page::Overview => ("Overview", self.page_overview(w)),
            Page::Labour => ("Labour", self.page_labour(w)),
            Page::People => ("People", self.page_people(w)),
            Page::Treasury => ("Treasury", self.page_treasury(w)),
            Page::Trade => ("Trade", self.page_trade(w)),
            Page::Routes => ("The known world", self.page_routes(w)),
            Page::Voyages if self.has_heroes(w) => ("Voyages", self.page_voyages(w)),
            Page::Voyages => ("Voyages and games", self.page_voyages(w)),
            Page::Heroes => ("Heroes", self.page_heroes(w)),
            Page::Gods => ("The gods", self.page_gods(w)),
            Page::Army => ("The army", self.page_army(w)),
            Page::Stores => ("Stores", self.page_stores(w)),
            Page::Messages => ("Messages", self.page_messages(w)),
            Page::Years => ("Through the years", self.page_years(w)),
            Page::Help => ("How a city works", self.page_help()),
        };
        let wide = if page == Page::Routes { 1050 } else { 764 };
        let r = Sheet { title: title.into(), wide, tall: 480, body, foot: vec![] }.put(pen, self.field());
        pen.sign(rect(r.x + r.w - 44, r.y + 14, 28, 26), "close", Act::Back, "page:close", "Close (Esc)", false);
        let tabs = match page {
            Page::Routes | Page::Voyages | Page::Heroes => {
                let mut all =
                    vec![(Page::Routes, "Nations", "world:nations"), (Page::Voyages, "Voyages", "world:voyages")];
                if self.has_heroes(w) || page == Page::Heroes {
                    all.push((Page::Heroes, "Heroes", "world:heroes"));
                }
                all
            }
            Page::People | Page::Years => {
                vec![(Page::People, "Now", "people:now"), (Page::Years, "Years", "people:years")]
            }
            _ => return,
        };
        let tab = |p, name, key| {
            button(name, if p == page { Act::Nothing } else { Act::Open(p) }, key).on(p == page).tall(26)
        };
        // Two stand before the title, and a third behind it.
        let mut tabs: Vec<_> = tabs.into_iter().map(|(p, name, key)| tab(p, name, key)).collect();
        let third = tabs.split_off(2);
        row(tabs).gap(4).put(pen, rect(r.x + 24, r.y + 14, 230, 26));
        row([spring()].into_iter().chain(third).collect()).put(pen, rect(r.x + r.w - 190, r.y + 14, 138, 26));
    }

    fn page_help<'a>(&self) -> Node<'a> {
        let half = (HELP.len() + 1).div_ceil(2);
        let tabs = ["The city", "The world"].into_iter().enumerate();
        let tabs = tabs.map(|(i, n)| button(n, Act::Leaf(i), format!("leaf{i}")).on(self.leaf == i)).collect();
        let keys = self.keys_help();
        let all: Vec<(&str, &str)> = HELP.iter().copied().chain([("Keys", keys.as_str())]).collect();
        let leaf = all.chunks(half).nth(self.leaf).unwrap_or(&[]);
        let part = |(h, t): &(&str, &str)| col(vec![line(Style::Bold, RED, *h), words(Style::Small, INK, *t)]).gap(0);
        let mut sides = leaf.chunks(half.div_ceil(2)).map(|c| c.iter().map(part).collect::<Vec<_>>());
        let (left, right) = (sides.next().unwrap_or_default(), sides.next().unwrap_or_default());
        let sides = grid(2, vec![col(left).gap(10), col(right).gap(10)]).gap(28).grow(1);
        col(vec![grid(2, tabs), sides]).gap(14)
    }

    /// A goal with how much of it is done.
    fn goal<'a>(&self, (text, have, want): (String, i64, i64)) -> Node<'a> {
        let done = have >= want;
        let value = format!("{} / {}", number(have), number(want));
        let part = (have * 100 / want.max(1)) as i32;
        col(vec![
            fact(text, value, if done { GREEN } else { INK }),
            bar(part, if done { FULL } else { PART }).tall(10),
            space(0, 2),
        ])
        .gap(2)
    }

    fn page_overview<'a>(&self, w: &World) -> Node<'a> {
        let mut goals = vec![];
        // The part of the mission that is being played, and then the whole of it.
        if let Some((_, s)) = w.stage().filter(|(_, s)| !s.steps.is_empty() && !w.city.won) {
            goals.push(words(Style::Head, INK, &s.name));
            goals.extend(w.aims(&self.defs).into_iter().map(|g| self.goal(g)));
        }
        if w.stage().is_some_and(|(_, s)| !s.story.is_empty()) {
            let again = button("Read the story again", Act::Dialog(Dialog::Stage), "stage:again");
            goals.push(row(vec![again.wide(220)]).pad(0, 3));
        }
        goals.push(head(if goals.is_empty() { "Goals" } else { "In the end" }));
        let list = w.progress(&self.defs);
        if list.is_empty() {
            goals.push(line(Style::Body, FADED, "None but your own."));
        }
        goals.extend(list.into_iter().map(|g| self.goal(g)));

        let mut asked = vec![head("Demands")];
        if w.city.asked.is_empty() {
            asked.push(line(Style::Body, FADED, "Nobody is waiting on you."));
        }
        for (i, a) in w.city.asked.iter().enumerate() {
            let d = &w.scenario.demands[a.demand as usize];
            let months = (a.due.saturating_sub(w.tick)).div_ceil(DAYS_PER_MONTH * TICKS_PER_DAY);
            let have = w.stored(&self.defs, d.good);
            let (want, good) = (d.loads * LOAD, d.good.label());
            let mut text = t!(
                "{have} of {want} {good:low} · {n} {n|month|months} left",
                have = d.good.amount(have.min(want)),
                want = d.good.amount(want),
                good,
                n = months
            );
            if d.pay > 0 {
                text += &t!(" · pays {pay}", pay = d.pay);
            }
            let send = button("Send it", Act::Do(Command::Send { demand: i }), format!("send{i}"));
            asked.push(
                col(vec![
                    line(Style::Bold, INK, &d.from),
                    words(Style::Small, INK, &d.text),
                    words(Style::Small, FADED, text),
                    row(vec![send.wide(130).tip("Goods leave from the storehouses").able(have >= want)]),
                    space(0, 4),
                ])
                .gap(2),
            );
        }
        if w.has_king() {
            let favour = w.city.favour;
            let waits = w.tick < w.homage_after;
            let gift = t!("Send a gift, {n} {n|shekel|shekels}", n = HOMAGE);
            let tip = if waits {
                "There has been a gift this half-year"
            } else {
                "To those you answer to. It makes up for a demand you missed"
            };
            asked.extend([
                fact("Favour", favour.to_string(), if favour < 30 { RED } else { INK }),
                bar(favour, PART).tall(10),
                space(0, 2),
                row(vec![
                    button(gift, Act::Do(Command::Homage), "homage").tip(tip).able(!waits && w.city.money >= HOMAGE),
                ]),
            ]);
        }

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
        let troubles = if found.is_empty() {
            line(Style::Body, GREEN, "None that anyone will admit to.")
        } else {
            let one = |(name, text, n, at, _): (String, String, i32, Pos, bool)| {
                let name = if n > 1 { format!("{} × {n}", tr(&name)) } else { name };
                row(vec![line(Style::Bold, INK, name), words(Style::Body, RED, text)])
                    .pad(0, if self.low() { 0 } else { 2 })
                    .press(Act::Center(at), "trouble", "Click to look there")
            };
            let mut all: Vec<_> = found.into_iter().map(one).collect();
            // A long list stands in two columns. What is still too long scrolls.
            if all.len() > 6 {
                let rest = all.split_off(all.len().div_ceil(2));
                grid(2, vec![table(all).gap(12), table(rest).gap(12)]).gap(24).grow(1).top()
            } else {
                table(all).gap(20)
            }
        };
        col(vec![halves(goals, asked), space(0, 4), head("Troubles"), troubles])
    }

    fn page_labour<'a>(&self, w: &World) -> Node<'a> {
        let c = &w.city;
        let text = t!(
            "People who can work: {hands}. Posts open: {jobs}, and {filled} are filled. {idle}% have no work.",
            hands = c.workforce,
            jobs = c.jobs,
            filled = c.employed,
            idle = w.jobless_percent()
        );
        let sector = |(i, s): (usize, &Sector)| {
            let (mut have, mut need) = (0, 0);
            for (_, b) in w.buildings.iter().filter(|(_, b)| self.defs.b(b.def).sector == Some(*s)) {
                have += b.workers;
                need += w.posts(&self.defs, b);
            }
            let short = have < need;
            let step = |sign_: &str, rank: usize, tip: &str| {
                if rank >= Sector::N {
                    return space(32, 26);
                }
                let act = Act::Do(Command::Priority { sector: *s, rank });
                sign(sign_, act, format!("{sign_}:{s:?}").to_lowercase()).tip(tip)
            };
            row(vec![
                line(Style::Bold, INK, format!("{}. {}", i + 1, tr(s.label()))),
                bar(if need > 0 { have * 100 / need } else { 0 }, if short { LOW } else { FULL }).tall(14),
                line(Style::Body, if short { RED } else { INK }, t!("{have} of {all}", have, all = need)).right(),
                row(vec![step("up", i.wrapping_sub(1), "Staff this sooner"), step("down", i + 1, "Staff this later")])
                    .gap(4),
            ])
            .pad(0, 4)
        };
        let king = t!("for ten workers. Other cities pay {n}.", n = self.defs.rules.wage);
        col(vec![
            words(Style::Body, INK, text),
            words(
                Style::Small,
                FADED,
                "Sectors at the top are staffed first. Move the ones the city cannot do without upwards.",
            ),
            table(c.priorities.iter().enumerate().map(sector).collect()).gap(20),
            space(0, 4),
            row(vec![
                line(Style::Bold, INK, "Wages"),
                space(8, 0),
                self.wages(w, t!("{n} a year", n = c.wage)),
                words(Style::Small, FADED, king),
            ]),
        ])
        .gap(6)
    }
    fn wages<'a>(&self, w: &World, text: String) -> Node<'a> {
        let set = |d: i32| Act::Do(Command::Wage { rate: w.city.wage + d });
        stepper(text, set(-5), set(5), "wage").wide(200)
    }

    fn keys_help(&self) -> String {
        let k = |id: &str| self.cap(id);
        t!(
            "{road} road · {house} house · {avenue} avenue · {clear} clear · {undo} undo · {pause} pause · {slower} {faster} speed · {closer} {farther} or wheel zoom · arrows move the view · {last} last view · {views} all views · {save} save · {load} load · {bare} hides the interface · {picture} takes a picture · Esc back. Every page and most views have a key too: point at the button. Options, Keys lists them all, and lets you change them. Two fingers on a touchpad or the right button also move the view.",
            road = k("road"),
            house = k("house"),
            avenue = k("avenue"),
            clear = k("clear"),
            undo = k("undo"),
            pause = k("pause"),
            slower = k("slower"),
            faster = k("faster"),
            closer = k("closer"),
            farther = k("farther"),
            last = k("last_view"),
            views = k("views"),
            save = k("save"),
            load = k("load"),
            bare = k("bare"),
            picture = k("picture")
        )
    }

    /// The city month by month: the last ten years, or all of them.
    fn page_years<'a>(&self, w: &World) -> Node<'a> {
        let all = &w.city.history;
        let from = if self.all_years { 0 } else { all.len().saturating_sub(120) };
        let v = |f: fn(&Month) -> i32| all[from..].iter().map(f).collect::<Vec<i32>>();
        let year = |m: Option<&Month>| {
            let tick = m.map_or(w.tick, |m| m.tick);
            (w.scenario.year as u64).saturating_sub(tick / TICKS_PER_YEAR)
        };
        let span = t!("From {a} to {b} BCE", a = year(all.get(from)), b = year(all.last()));
        let button = |name, act, key, on| button(name, act, key).on(on).tall(26);
        let top = row(vec![
            line(Style::Bold, FADED, span),
            spring(),
            button("Ten years", Act::AllYears(false), "years:ten", !self.all_years),
            button("From the beginning", Act::AllYears(true), "years:all", self.all_years),
        ]);
        let silver = if self.coins(w) { "Silver" } else { "Silver, by weight" };
        col(vec![
            top,
            halves(
                vec![
                    self.chart(96, "People", v(|m| m.people), BLUE),
                    self.chart(96, "Food in the granaries", v(|m| m.food), [92, 120, 40, 255]),
                ],
                vec![
                    self.chart(96, "Mood", v(|m| m.mood), RED),
                    self.chart(96, "Without work, in percent", v(|m| m.jobless), [120, 70, 130, 255]),
                ],
            ),
            self.chart(96, silver, v(|m| m.money), [150, 104, 30, 255]),
        ])
        .gap(10)
    }

    /// A line of history with its scale.
    fn chart<'a>(&self, tall: i32, title: &'a str, values: Vec<i32>, c: Rgba) -> Node<'a> {
        let lo = values.iter().copied().min().unwrap_or(0).min(0);
        let hi = values.iter().copied().max().unwrap_or(1).max(lo + 10);
        let draw = move |pen: &mut Pen, g: Rect| {
            pen.p.fill(g, [226, 208, 164, 255]);
            pen.p.outline(g, [150, 112, 62, 255]);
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
        };
        let scale = t!("{low} to {high}", low = number(lo as i64), high = number(hi as i64));
        col(vec![
            row(vec![line(Style::Bold, INK, title), spring(), line(Style::Small, FADED, scale)]),
            paint(200, tall, draw),
        ])
        .gap(2)
    }

    fn page_people<'a>(&self, w: &World) -> Node<'a> {
        let c = &w.city;
        let recent = &c.history[c.history.len().saturating_sub(120)..];
        let charts = halves(
            vec![self.chart(108, "People", recent.iter().map(|m| m.people).collect(), BLUE)],
            vec![self.chart(108, "Mood", recent.iter().map(|m| m.mood).collect(), RED)],
        );
        let draw = match w.attraction() {
            0 => tr("The city has a bad name. Nobody new will come.").into_owned(),
            100 => tr("The city has a good name. Settlers come as fast as there are homes for them.").into_owned(),
            n => t!("Word of the city is mixed. {n}% of the settlers who might come do.", n),
        };
        let homes = || w.buildings.iter().filter_map(|(_, b)| b.house.as_ref());
        let mut tiers: Vec<Node> = vec![];
        for (i, t) in self.defs.tiers.iter().enumerate() {
            let of = || homes().filter(|h| h.people > 0 && h.tier as usize == i);
            // What the city lacks is only whispered.
            let ink = if of().next().is_some() { INK } else { FADED };
            tiers.push(row(vec![
                line(Style::Body, ink, &t.name).grow(1),
                line(Style::Bold, ink, of().count().to_string()).right(),
                line(Style::Small, FADED, number(of().map(|h| h.people as i64).sum())).right().wide(50),
            ]));
        }
        tiers.push(row(vec![
            line(Style::Body, INK, "Empty plots"),
            line(Style::Bold, FADED, homes().filter(|h| h.people == 0).count().to_string()).right(),
        ]));
        let mut moves = vec![head("What moves the mood")];
        for m in MoodCause::ALL {
            let v = c.causes[m.i()];
            if v != 0 {
                moves.push(fact(m.label(), format!("{v:+}"), if v > 0 { GREEN } else { RED }));
            }
        }
        col(vec![charts, words(Style::Body, INK, draw), halves(vec![head("Homes"), table(tiers)], moves)]).gap(10)
    }

    fn page_treasury<'a>(&self, w: &World) -> Node<'a> {
        let c = &w.city;
        let cells = |s: Style, name: &str, v: [i32; 2]| {
            let sum = |v: i32| line(s, if v < 0 { RED } else { INK }, number(v as i64)).right().wide(120);
            row(vec![line(s, INK, name).wide(200), sum(v[0]), sum(v[1])])
        };
        let year = |name: &str| line(Style::Bold, FADED, name).right();
        let mut rows = vec![row(vec![space(0, 0), year("Last year"), year("This year")])];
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
            rows.push(cells(Style::Body, n, [l, t]));
        }
        rows.push(paint(0, 7, |pen, r| pen.p.fill(rect(r.x, r.y + 3, r.w, 1), FADED)));
        rows.push(cells(Style::Bold, "Balance", [l.net(), t.net()]));
        let homes = || w.buildings.iter().filter_map(|(_, b)| b.house.as_ref()).filter(|h| h.people > 0);
        let due: i32 = homes().map(|h| h.tax_due).sum::<i32>() / 100;
        let bill = c.employed * c.wage / 10;
        let set = |d: i32| Act::Do(Command::Tax { rate: c.tax_rate + d });
        let rates = table(vec![
            row(vec![
                line(Style::Bold, INK, "Tax"),
                stepper(format!("{}%", c.tax_rate), set(-1), set(1), "tax").wide(200),
                words(Style::Small, FADED, t!("{n} {n|shekel waits|shekels wait} to be collected.", n = due)),
            ])
            .pad(0, 3),
            row(vec![
                line(Style::Bold, INK, "Wages"),
                self.wages(w, c.wage.to_string()),
                words(Style::Small, FADED, t!("{n} {n|shekel|shekels} a year at this rate.", n = bill)),
            ])
            .pad(0, 3),
        ])
        .gap(24);
        let recent: Vec<i32> = c.history[c.history.len().saturating_sub(120)..].iter().map(|m| m.money).collect();
        let title = if self.coins(w) { "Silver over ten years" } else { "Silver over ten years, by weight" };
        let accounts = row(vec![table(rows), spring(), col(self.debts(w)).gap(4).wide(300)]).top();
        col(vec![accounts, rates, self.chart(90, title, recent, [150, 104, 30, 255])]).gap(8)
    }

    /// The king's loan: what is owed, or what is on offer.
    fn debts<'a>(&self, w: &World) -> Vec<Node<'a>> {
        let l = &w.loan;
        if l.offer > 0 {
            let see = button("See the offer", Act::Dialog(Dialog::Loan), "loan:see").wide(200);
            return vec![head("A loan on offer"), words(Style::Body, INK, &l.lender), row(vec![see])];
        }
        if l.owed == 0 {
            return vec![];
        }
        let months = l.due.saturating_sub(w.tick).div_ceil(DAYS_PER_MONTH * TICKS_PER_DAY);
        let next = t!("In {n} {n|month|months}", n = months);
        let all = button("Pay it all back", Act::Do(Command::Repay), "loan:repay").wide(200);
        vec![
            head("Loan"),
            fact("Still owed", number(l.owed as i64), RED),
            fact(next, number(l.part.min(l.owed) as i64), INK),
            row(vec![all.able(w.city.money >= l.owed)]),
        ]
    }
    fn page_stores<'a>(&self, w: &World) -> Node<'a> {
        let c = &w.city;
        let years = (w.tick / TICKS_PER_DAY) as i64;
        let year = |g: Good, n: i32| g.amount((n as i64 * DAYS_PER_YEAR as i64 / years.max(1)) as i32);
        let top = |t: &str| line(Style::Small, FADED, t).right().grow(1);
        let titles = ["In store", "Made a year", "Used a year", "Sold", "Bought"];
        let mut rows = vec![row([vec![space(0, 0)], titles.map(top).into()].into_iter().flatten().collect())];
        // Goods the city has never seen are left out.
        let seen = |g: &&Good| {
            let i = g.i();
            w.stored(&self.defs, **g) + c.made[i] + c.used[i] + c.imported[i] + c.exported[i] > 0
        };
        for g in Good::ALL.iter().filter(seen) {
            let i = g.i();
            let v = [
                g.amount(w.stored(&self.defs, *g)),
                year(*g, c.made[i]),
                year(*g, c.used[i]),
                g.amount(c.exported[i]),
                g.amount(c.imported[i]),
            ];
            let mut cells = vec![line(Style::Body, INK, g.label()).wide(130)];
            cells.extend(v.map(|v| line(Style::Body, INK, v).right()));
            rows.push(row(cells));
        }
        if rows.len() == 1 {
            rows.push(line(Style::Body, FADED, "Nothing has been made or stored yet."));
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
        let text = if eaters == 0 {
            tr("Nobody here depends on the bazaar for food yet.").into_owned()
        } else {
            t!("The granaries hold food for {n} {n|month|months}.", n = months)
        };
        let mut stores = vec![];
        // The granaries first, then the storehouses.
        let of = |wanted: bool| {
            w.buildings.iter().filter_map(move |(_, b)| match self.defs.b(b.def).kind {
                Kind::Store { food, capacity } if food == wanted => Some((b, food, capacity)),
                _ => None,
            })
        };
        for (b, food, capacity) in of(true).chain(of(false)) {
            let d = self.defs.b(b.def);
            let (full, all) = shelves(b, food, capacity);
            let held = Good::ALL.iter().filter(|g| b.stock[g.i()] > 0);
            let held: Vec<String> = held.map(|g| format!("{} {}", tr(g.label()), g.amount(b.stock[g.i()]))).collect();
            let cells = vec![
                line(Style::Body, INK, &d.name),
                bar(full * 100 / all, if full >= all { LOW } else { PART }).tall(14).wide(140).grow(0),
                line(Style::Small, INK, words::progress(full as i64, all as i64)).wide(76).right(),
                words(Style::Small, FADED, held.join(", ")),
            ];
            stores.push(row(cells).pad(0, 2).press(Act::Center(b.at), "store", "Click to look there"));
        }
        let short = eaters > 0 && months < 3;
        col(vec![table(rows).striped(), words(Style::Bold, if short { RED } else { INK }, text), table(stores)]).gap(8)
    }

    fn page_messages<'a>(&self, w: &World) -> Node<'a> {
        if self.messages.is_empty() {
            return line(Style::Body, FADED, "No news yet.");
        }
        let one = |m: &Message| {
            let day = m.tick / TICKS_PER_DAY;
            let year = (w.scenario.year as u64).saturating_sub(day / DAYS_PER_YEAR);
            let when = format!("{} {year}", tr(MONTHS[(day / DAYS_PER_MONTH % 12) as usize]));
            let text = words(Style::Body, if m.bad { RED } else { INK }, &m.text);
            let r = row(vec![line(Style::Small, FADED, when), text]).pad(0, 3);
            match m.at {
                Some(p) => r.press(Act::Center(p), "message", "Click to look there"),
                None => r,
            }
        };
        table(self.messages.iter().rev().map(one).collect()).gap(20)
    }
}
