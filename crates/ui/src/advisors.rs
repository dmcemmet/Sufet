//! Full pages: overview, labour, people, treasury, trade, stores, messages, help.
use crate::*;
use scene::*;
use sim::*;
use words::{t, tr};
mod help;
mod people;
mod stores;
mod treasury;
pub(crate) use stores::*;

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

/// A line about a place needs a name of its own, or a controller could not tell it from
/// the next.
pub(crate) fn at_key(what: &str, p: Pos) -> String {
    format!("{what}:{}:{}", p.x, p.y)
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
            let months = w.months_until(a.due);
            let have = w.unpromised(&self.defs, d.good).max(0);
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
                    .press(Act::Center(at), at_key("trouble", at), "Click to look there")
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

    fn page_messages<'a>(&self, w: &World) -> Node<'a> {
        if self.messages.is_empty() {
            return line(Style::Body, FADED, "No news yet.");
        }
        let one = |(i, m): (usize, &Message)| {
            let day = m.tick / TICKS_PER_DAY;
            let year = (w.scenario.year as u64).saturating_sub(day / DAYS_PER_YEAR);
            let when = format!("{} {year}", tr(MONTHS[(day / DAYS_PER_MONTH % 12) as usize]));
            let text = words(Style::Body, if m.bad { RED } else { INK }, &m.text);
            let r = row(vec![line(Style::Small, FADED, when), text]).pad(0, 3);
            match m.at {
                Some(p) => r.press(Act::Center(p), format!("message:{i}"), "Click to look there"),
                None => r,
            }
        };
        table(self.messages.iter().rev().enumerate().map(one).collect()).gap(20)
    }
}
