//! The page of voyages and games, and the choice of how hard the world is.
use crate::advisors::*;
use crate::*;
use scene::*;
use sim::*;
use words::{t, tr};

impl Game {
    pub(crate) fn page_voyages<'a>(&self, w: &World) -> Node<'a> {
        let mut parts = self.games(w);
        let peace = w.fortunes.peace;
        let port =
            t!("In port: {ships} {ships|ship|ships} · Renown: {renown}", ships = w.city.ships, renown = w.city.renown);
        let armed = t!(
            "In port: {ships} {ships|ship|ships}, {galleys} {galleys|galley|galleys} · Renown: {renown}",
            ships = w.city.ships,
            galleys = w.city.galleys,
            renown = w.city.renown
        );
        parts.push(space(0, 6));
        let port = if peace { port } else { armed };
        parts.push(row(vec![head("Voyages"), spring(), line(Style::Small, FADED, port)]));
        let entry = |mark: &str, name: &str, below: String, more: Vec<Node<'a>>| {
            let text = col(vec![line(Style::Bold, INK, name), words(Style::Small, FADED, below)]).gap(0).grow(1);
            row([vec![picture(mark, 28, 28), text], more].into_iter().flatten().collect()).pad(12, 5)
        };
        for v in &w.city.voyages {
            let months = v.due.saturating_sub(w.tick).div_ceil(DAYS_PER_MONTH * TICKS_PER_DAY);
            let text = t!("Under way. We expect news in {n} {n|month|months}.", n = months);
            let name = &self.defs.ventures[v.venture as usize].name;
            parts.push(entry("sign/ship", name, text, vec![]).face("slot_on"));
        }
        let open: Vec<usize> = (0..self.defs.ventures.len()).filter(|i| w.can_venture(&self.defs, *i)).collect();
        if open.is_empty() && w.city.voyages.is_empty() {
            parts.push(words(Style::Body, FADED, "Nobody knows of a shore worth the sailing, for now."));
        }
        for i in open {
            let v = &self.defs.ventures[i];
            // What is missing is named by the refusal; here, all that is needed.
            let goods = v.goods.iter().map(|(g, n)| format!("{} {}", number(*n as i64), words::low(&tr(g.label()))));
            let mut needs = vec![t!("{n} {n|shekel|shekels}", n = v.money)];
            if v.people > 0 {
                needs.push(t!("{n} {n|settler|settlers}", n = v.people));
            }
            needs.extend(goods);
            let danger = |escort| format!("{}%", w.danger(&self.defs, i, escort));
            let time = t!("{n} {n|month|months} · danger: {danger}", n = v.months, danger = danger(false));
            let sail = |escort| Act::Do(Command::Venture { id: v.id.clone(), escort });
            let ready = w.city.ships > 0 && w.city.money >= v.money && !w.date().is_rainy();
            let tip = "One of your ships sails between April and October. Goods leave from the storehouses.";
            let guard = t!("A war galley goes along, and the danger falls to {danger}.", danger = danger(true));
            let mut go = vec![button("Set sail", sail(false), format!("sail:{}", v.id)).tip(tip).able(ready)];
            if !peace {
                let escort = button("With escort", sail(true), format!("escort:{}", v.id));
                go.push(escort.tip(guard).able(ready && w.city.galleys > 0));
            }
            let mark = if matches!(v.prize, Prize::Colony(_)) { "mark/people" } else { "mark/city" };
            let side = col(vec![line(Style::Small, FADED, time).right(), row(go).gap(4)]).gap(2);
            parts.push(entry(mark, &v.name, needs.join(", "), vec![side]).face("slot").tip(&v.text));
        }
        col(parts).gap(4)
    }

    /// The games of Melqart at Tyre.
    fn games<'a>(&self, w: &World) -> Vec<Node<'a>> {
        let mut top = vec![head("The games of Melqart"), spring()];
        if w.city.games_won > 0 {
            top.push(line(Style::Small, GREEN, t!("Prizes won: {n}", n = w.city.games_won)));
        }
        let mut out = vec![row(top)];
        if let Some(e) = w.city.champion {
            let text = match e.art {
                Art::Wrestling => "Our wrestler is on the way to Tyre. The games are at midsummer.",
                Art::Song => "Our singer is on the way to Tyre. The games are at midsummer.",
            };
            out.push(words(Style::Body, INK, text));
            return out;
        }
        if !w.games_open() {
            let text = "Every second year Tyre calls wrestlers and singers from all the cities. Heralds come in March; send a champion before midsummer.";
            out.push(words(Style::Small, FADED, text));
            return out;
        }
        let of = |art: &Art| {
            let (name, why) = match art {
                Art::Wrestling => ("A wrestler", "No wrestling ground is at work."),
                Art::Song => ("A singer", "No music stage is at work."),
            };
            let chance = |trained| w.games_chance(&self.defs, *art, trained);
            let mut parts = vec![line(Style::Bold, INK, name).wide(80)];
            if chance(false).is_none() {
                parts.push(words(Style::Small, RED, why));
                return row(parts);
            }
            for trained in [false, true] {
                let cost = FARE + trained as i32 * TRAINING;
                let label = if trained { t!("Train, {n}", n = cost) } else { t!("Send, {n}", n = cost) };
                let tip = t!(
                    "{cost} {cost|shekel|shekels}. Chance of the first prize: {n}%. More halls and more homes that enjoy them raise it.",
                    cost,
                    n = chance(trained).unwrap_or(0)
                );
                let act = Act::Do(Command::Compete { art: *art, trained });
                let key = format!("games:{art:?}:{trained}").to_lowercase();
                parts.push(button(label, act, key).tip(tip).able(w.city.money >= cost));
            }
            row(parts)
        };
        out.push(grid(2, Art::ALL.iter().map(of).collect()).gap(12).grow(1));
        out
    }

    /// Four buttons that choose the level.
    pub(crate) fn levels<'a>(&self) -> Node<'a> {
        let now = self.level();
        let one = |(i, l): (usize, &Level)| {
            let mut s = self.profile.settings.clone();
            s.level = *l;
            button(l.label(), Act::Set(s), format!("level{i}")).tip(l.text()).on(now == *l)
        };
        grid(4, Level::ALL.iter().enumerate().map(one).collect()).gap(4)
    }

    /// The score, line by line, in two columns.
    pub(crate) fn score<'a>(&self, w: &World) -> Node<'a> {
        let lines = w.score(&self.defs);
        let one = |(name, n): &(&str, i32)| fact(*name, number(*n as i64), if *n < 0 { RED } else { INK });
        let (a, b) = lines.split_at(lines.len().div_ceil(2));
        let sides = halves(a.iter().map(one).collect(), b.iter().map(one).collect());
        col(vec![sides, fact("Score", number(w.total_score(&self.defs) as i64), GREEN)])
    }
}
