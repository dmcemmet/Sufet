//! The page of voyages and games, and the choice of how hard the world is.
use crate::*;
use scene::*;
use sim::*;
use words::{t, tr};

impl Game {
    pub(crate) fn page_voyages(&self, pen: &mut Pen, w: &World, r: Rect) {
        let mut y = self.games(pen, w, r) + 10;
        pen.p.text(Style::Head, r.x, y, INK, "Voyages");
        let line = t!(
            "In port: {ships} {ships|ship|ships}, {galleys} {galleys|galley|galleys} · Renown: {renown}",
            ships = w.city.ships,
            galleys = w.city.galleys,
            renown = w.city.renown
        );
        pen.p.text_right(Style::Small, r.x + r.w, y + 4, FADED, &line);
        y += 26;
        for v in &w.city.voyages {
            let months = v.due.saturating_sub(w.tick).div_ceil(DAYS_PER_MONTH * TICKS_PER_DAY);
            pen.p.frame("slot_on", rect(r.x, y, r.w, 46));
            pen.p.image("sign/ship", r.x + 12, y + 11, WHITE);
            pen.p.text(Style::Bold, r.x + 46, y + 5, INK, &self.defs.ventures[v.venture as usize].name);
            let line = t!("Under way. We expect news in {n} {n|month|months}.", n = months);
            pen.p.text(Style::Small, r.x + 46, y + 24, FADED, &line);
            y += 50;
        }
        let open: Vec<usize> = (0..self.defs.ventures.len()).filter(|i| w.can_venture(&self.defs, *i)).collect();
        if open.is_empty() && w.city.voyages.is_empty() {
            pen.p.text(Style::Body, r.x, y, FADED, "Nobody knows of a shore worth the sailing, for now.");
        }
        for i in open {
            let v = &self.defs.ventures[i];
            let slot = rect(r.x, y, r.w, 46);
            pen.p.frame("slot", slot);
            let colony = matches!(v.prize, Prize::Colony(_));
            pen.p.image(if colony { "mark/people" } else { "mark/city" }, r.x + 10, y + 9, WHITE);
            pen.p.text(Style::Bold, r.x + 46, y + 5, INK, &v.name);
            pen.tip(slot, &v.text);
            // What is missing is named by the refusal; here, all that is needed.
            let goods = v.goods.iter().map(|(g, n)| format!("{n} {}", words::low(&tr(g.label()))));
            let mut needs = vec![t!("{n} {n|shekel|shekels}", n = v.money)];
            if v.people > 0 {
                needs.push(t!("{n} {n|settler|settlers}", n = v.people));
            }
            needs.extend(goods);
            let danger = self.danger_text(w, i, false);
            pen.p.text(Style::Small, r.x + 46, y + 24, FADED, &needs.join(", "));
            let line = t!("{n} {n|month|months} · danger: {danger}", n = v.months, danger);
            pen.p.text_right(Style::Small, r.x + r.w - 224, y + 7, FADED, &line);
            let sail = |escort| Act::Do(Command::Venture { id: v.id.clone(), escort });
            let ready = w.city.ships > 0 && w.city.money >= v.money && !w.date().is_rainy();
            let tip = "One of your ships sails between April and October. Goods leave from the storehouses.";
            pen.button(
                rect(r.x + r.w - 214, y + 9, 84, 28),
                "Set sail",
                sail(false),
                &format!("sail:{}", v.id),
                tip,
                false,
                ready,
            );
            let tip =
                t!("A war galley goes along, and the danger falls to {danger}.", danger = self.danger_text(w, i, true));
            let key = format!("escort:{}", v.id);
            let can = ready && w.city.galleys > 0;
            pen.button(rect(r.x + r.w - 126, y + 9, 114, 28), "With escort", sail(true), &key, &tip, false, can);
            y += 50;
        }
    }
    fn danger_text(&self, w: &World, venture: usize, escort: bool) -> String {
        format!("{}%", w.danger(&self.defs, venture, escort))
    }

    /// The games of Melqart at Tyre. Returns where the section ends.
    fn games(&self, pen: &mut Pen, w: &World, r: Rect) -> i32 {
        let mut y = r.y;
        pen.p.text(Style::Head, r.x, y, INK, "The games of Melqart");
        if w.city.games_won > 0 {
            let line = t!("Prizes won: {n}", n = w.city.games_won);
            pen.p.text_right(Style::Small, r.x + r.w, y + 4, GREEN, &line);
        }
        y += 26;
        if let Some(e) = w.city.champion {
            let line = match e.art {
                Art::Wrestling => "Our wrestler is on the way to Tyre. The games are at midsummer.",
                Art::Song => "Our singer is on the way to Tyre. The games are at midsummer.",
            };
            pen.p.text(Style::Body, r.x, y, INK, line);
            return y + 26;
        }
        if !w.games_open() {
            let text = "Every second year Tyre calls wrestlers and singers from all the cities. Heralds come in March; send a champion before midsummer.";
            return y + pen.p.paragraph(Style::Small, r.x, y, r.w, FADED, text);
        }
        for (n, art) in Art::ALL.iter().enumerate() {
            let x = r.x + n as i32 * (r.w / 2 + 6);
            let name = match art {
                Art::Wrestling => "A wrestler",
                Art::Song => "A singer",
            };
            pen.p.text(Style::Bold, x, y + 5, INK, name);
            let chance = |trained| w.games_chance(&self.defs, *art, trained);
            if chance(false).is_none() {
                let why = match art {
                    Art::Wrestling => "No wrestling ground is at work.",
                    Art::Song => "No music stage is at work.",
                };
                pen.p.text(Style::Small, x + 90, y + 7, RED, why);
                continue;
            }
            for (i, trained) in [false, true].into_iter().enumerate() {
                let cost = FARE + trained as i32 * TRAINING;
                let label = if trained { t!("Train, {n}", n = cost) } else { t!("Send, {n}", n = cost) };
                let tip = t!(
                    "{cost} {cost|shekel|shekels}. Chance of the first prize: {n}%. More halls and more homes that enjoy them raise it.",
                    cost,
                    n = chance(trained).unwrap_or(0)
                );
                let act = Act::Do(Command::Compete { art: *art, trained });
                let key = format!("games:{art:?}:{trained}").to_lowercase();
                let at = rect(x + 90 + i as i32 * 124, y, 118, 28);
                pen.button(at, &label, act, &key, &tip, false, w.city.money >= cost);
            }
        }
        y + 34
    }

    /// Four buttons that choose the level.
    pub(crate) fn level_row(&self, pen: &mut Pen, x: i32, y: i32, wide: i32) {
        let now = self.level();
        for (i, l) in Level::ALL.iter().enumerate() {
            let mut s = self.profile.settings.clone();
            s.level = *l;
            let at = rect(x + i as i32 * (wide + 4), y, wide, 28);
            pen.button(at, l.label(), Act::Set(s), &format!("level{i}"), l.text(), now == *l, true);
        }
    }

    /// The score, line by line, in two columns. Returns its height.
    pub(crate) fn score_lines(&self, pen: &mut Pen, w: &World, x: i32, y: i32, wide: i32) -> i32 {
        let lines = w.score(&self.defs);
        let half = lines.len().div_ceil(2);
        for (i, (name, n)) in lines.iter().enumerate() {
            let (cx, cy) = (x + (i / half) as i32 * (wide / 2 + 10), y + (i % half) as i32 * 22);
            pen.row(cx, cy, wide / 2 - 10, name, &number(*n as i64), if *n < 0 { RED } else { INK });
        }
        let y = y + half as i32 * 22 + 4;
        pen.row(x, y, wide, "Score", &number(w.total_score(&self.defs) as i64), GREEN);
        half as i32 * 22 + 30
    }
}
