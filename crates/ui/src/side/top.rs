//! The bar along the top.
use super::*;

impl Game {
    pub(crate) fn draw_top(&self, pen: &mut Pen, w: &World) {
        let (sw, _) = self.units();
        let r = rect(0, 0, sw - SIDE, TOP);
        pen.p.frame("bar", r);
        pen.block(r);
        let c = &w.city;
        let mut parts = vec![line(Style::Head, GOLD, &c.name).pad(2, 0)];
        let mut item = |sign: &str, text: String, color: Rgba, page: Page, key: &str, tip: &str| {
            // What follows stays where it is while the number grows.
            let room = match key {
                "top:money" => "88,888",
                "top:people" => "8,888",
                "top:mood" => "+88",
                _ => "88",
            };
            let text = line(Style::Bold, color, text).room(room);
            parts.push(row(vec![picture(format!("mark/{sign}"), 26, 26), text]).gap(3).press(
                Act::Open(page),
                key,
                tip,
            ));
        };
        let money = if c.money < 0 { [255, 140, 110, 255] } else { CREAM };
        item(
            if self.coins(w) { "coins" } else { "treasury" },
            if c.money.abs() < 100_000 { number(c.money as i64) } else { words::count(c.money as i64) },
            money,
            Page::Treasury,
            "top:money",
            if self.coins(w) {
                "Silver in the treasury, in shekels. The mints of Sidon and Tyre have begun to strike it into coins."
            } else {
                "Silver in the treasury. A shekel is a weight, not a coin: silver is cut and weighed on the scale. The first Phoenician coins come about 450 BCE."
            },
        );
        item("people", words::count(c.people as i64), CREAM, Page::People, "top:people", "People living in the city");
        let mood = if c.mood >= 20 {
            "mood_good"
        } else if c.mood >= 0 {
            "mood_fair"
        } else {
            "mood_bad"
        };
        item(
            mood,
            format!("{:+}", c.mood),
            CREAM,
            Page::People,
            "top:mood",
            "The city's mood. Above 20 it draws as many settlers as there is room for; below zero nobody comes.",
        );
        if w.has_king() {
            item(
                "favour",
                c.favour.to_string(),
                CREAM,
                Page::Overview,
                "top:favour",
                "How you stand with those you answer to, from 0 to 100. At zero you are dismissed.",
            );
        }
        if let Some(t) = w.city.threats.first() {
            let men = w.scenario.raids[t.raid as usize].men;
            item("army", men.to_string(), [255, 140, 110, 255], Page::Army, "top:raid", "Raiders are on their way.");
        }
        if !w.legends.dens.is_empty() {
            let n = w.legends.dens.len().to_string();
            item(
                "heroes",
                n,
                [255, 140, 110, 255],
                Page::Heroes,
                "top:beast",
                "A beast is about. Only the right hero can kill it.",
            );
        }
        if let Some(b) = &w.fortunes.blockade {
            let tip = "Strange ships shut the harbour. Pay them, fight them, or wait.";
            item("problems", b.ships.to_string(), [255, 140, 110, 255], Page::Army, "top:blockade", tip);
        }
        let (sky, tip) = if w.storm() {
            ("sign/rain", "A storm: every boat stays in the harbour.")
        } else if w.date().is_rainy() {
            ("sign/rain", "The rains: cisterns fill, and ships stay in port.")
        } else {
            ("sign/sun", "The dry season: ships sail, and cisterns only empty.")
        };
        parts.push(spring());
        parts.push(row(vec![picture(sky, 22, 22), line(Style::Bold, CREAM, date_text(w))]).tip(tip));
        row(parts).gap(20).put(pen, rect(12, 2, r.w - 24, TOP - 4));
    }

    /// A sign that time stands still. A tall paper may lie over it.
    pub(crate) fn draw_paused(&self, pen: &mut Pen) {
        let (sw, _) = self.units();
        if self.speed == 0 && self.dialog.is_none() && self.page.is_none() {
            // On a plate of its own: white roofs would swallow the letters.
            let wide = pen.p.width(Style::Head, "Paused") + 36;
            let plate = rect((sw - SIDE - wide) / 2, TOP + 8, wide, 30);
            pen.p.fill(plate, [40, 24, 12, 200]);
            pen.p.outline(plate, GOLD);
            line(Style::Head, GOLD, "Paused").mid().put(pen, plate);
        }
    }
}
