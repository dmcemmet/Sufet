//! The choice of campaigns, and the chart of one.
use super::*;

impl Game {
    /// The campaigns, from the easiest to the hardest.
    pub(crate) fn draw_voyages(&self, pen: &mut Pen) {
        self.dim(pen, 130);
        let done = &self.profile.done;
        let cards = self.pack.voyages.campaigns.iter().map(|c| {
            let pip = |i| if i < c.hard { "ornament/pip/shield" } else { "ornament/pip/hollow" };
            let pips = (0..HARDEST).map(|i| picture(pip(i), 16, 18));
            let (won, all) = (c.won(done), c.sites.len());
            let state = if won == all {
                line(Style::Bold, GREEN, "Complete")
            } else if won == 0 {
                line(Style::Small, FADED, t!("{n} {n|mission|missions}", n = all as i32))
            } else {
                line(Style::Bold, RED, t!("{won} of {all} won", won, all))
            };
            let top = vec![line(Style::Head, INK, &c.name), spring(), row(pips.collect()).gap(1).tip("How hard it is")];
            col(vec![
                row(top),
                row(vec![line(Style::Bold, FADED, &c.age), spring(), state]),
                words(Style::Small, INK, &c.about),
            ])
            .gap(3)
            .pad(16, 12)
            .face("slot")
            .press(Act::Voyage(c.id.clone()), format!("voyage:{}", c.id), "")
        });
        let sheet = Sheet {
            title: "Campaigns".into(),
            wide: 960,
            tall: 0,
            body: col(vec![
                line(Style::Small, FADED, "Each is a story of its own. New to the game? Begin with the first.").mid(),
                grid(2, cards.collect()).gap(10).grow(1),
            ])
            .gap(10),
            foot: vec![button("Main menu", Act::Go(Screen::Menu), "voyages:back").wide(160).tall(34), spring()],
        };
        sheet.put(pen, self.whole());
    }

    pub(crate) fn draw_chart(&self, pen: &mut Pen) {
        let Rect { w: sw, h: sh, .. } = self.whole();
        self.dim(pen, 150);
        let voyages = &self.pack.voyages;
        let Some(tale) = voyages.campaigns.iter().find(|c| c.id == self.course) else { return };
        let Some(chart) = voyages.chart(&tale.chart) else { return };
        let done = &self.profile.done;
        let (cw, ch) = CHART;
        let ox = (sw - cw) / 2;
        let oy = ((sh - ch) / 2 + 12).max(56);
        let put = |at: (f32, f32)| {
            let (x, y) = place(chart, at);
            (ox + x, oy + y)
        };
        pen.p.frame("panel", rect(ox - 14, oy - 14, cw + 28, ch + 28));
        pen.p.image(&chart.image, ox, oy, WHITE);
        pen.p.text_mid(Style::Title, sw / 2, (oy - 52).max(4), GOLD, &tale.name);
        let halo = |pen: &mut Pen, style: Style, x: i32, y: i32, c: Rgba, t: &str| {
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                pen.p.text(style, x + dx, y + dy, [244, 228, 188, 190], t);
            }
            pen.p.text(style, x, y, c, t);
        };
        // A town that is a goal of this campaign has its own mark.
        // Towns that stood by the end of the tale and are no mission of it.
        let ends = |s: &Site| self.pack.scenarios.iter().find(|x| x.id == s.id).map_or(0, |x| x.year);
        let end = tale.sites.iter().map(ends).min().unwrap_or(0);
        let others = chart.towns.iter().filter(|t| t.4 >= end && !tale.sites.iter().any(|s| s.near((t.1, t.2))));
        for (name, lon, lat, side, _) in others {
            let (x, y) = put((*lon, *lat));
            pen.p.image("ornament/town", x - 3, y - 3, WHITE);
            let w = pen.p.width(Style::Small, name);
            halo(pen, Style::Small, if *side > 0 { x + 6 } else { x - 6 - w }, y - 9, INK, name);
        }
        // Voyages, as dotted lines from each city that is won to those it opens.
        for s in &tale.sites {
            for f in s.after.iter().filter(|a| done.contains(*a)).filter_map(|a| tale.site(a)) {
                let way: Vec<_> = [&[f.at], &s.by[..], &[s.at]].concat().into_iter().map(put).collect();
                for leg in way.windows(2) {
                    // Long routes bend south round Crete and Sicily.
                    let bend = if (leg[1].0 - leg[0].0).abs() > 270 { 46.0 } else { 5.0 };
                    pen.route(leg[0], leg[1], if s.by.is_empty() { bend } else { 0.0 }, [150, 38, 28, 255]);
                }
            }
        }
        for s in &tale.sites {
            let (x, y) = put(s.at);
            let (won, open) = (done.contains(&s.id), s.open(done));
            let r = rect(x - 13, y - 13, 26, 26);
            let w = pen.p.width(Style::Bold, &s.name);
            let label = if s.side > 0 { rect(x + 15, y - 11, w, 22) } else { rect(x - 15 - w, y - 11, w, 22) };
            let over = pen.over(r) || pen.over(label);
            // Sparks go round the next cities.
            if open && !won {
                for i in 0..8 {
                    let a = i as f32 * std::f32::consts::FRAC_PI_4 + self.time;
                    let (dx, dy) = ((a.cos() * 17.0) as i32, (a.sin() * 15.0) as i32);
                    pen.p.image("ornament/dot", x + dx - 2, y + dy - 3, [255, 226, 130, 255]);
                }
            }
            let kind = match (won, open) {
                _ if over && open => "home",
                (true, _) => "done",
                (_, true) => "open",
                _ => "shut",
            };
            pen.city(x, y, kind);
            halo(pen, Style::Bold, label.x, label.y, if open { INK } else { [104, 74, 44, 255] }, &s.name);
            let best = self.profile.best.get(&s.id).map(|n| number(*n as i64));
            let best = best.map(|n| t!("Won, with {n} points. Click to play again.", n));
            let tip = if let Some(best) = &best {
                best
            } else if won {
                "Won. Click to play again."
            } else if open {
                "Click to hear your orders."
            } else {
                "Not yet reached."
            };
            let act = if open { Act::Brief(s.id.clone()) } else { Act::Nothing };
            pen.hit(r, act.clone(), &format!("site:{}", s.id), tip);
            pen.hit(label, act, "", tip);
        }
        let text = tale.next(done).map_or(&tale.end, |s| &s.call);
        let foot = (oy + ch + 24).min(sh - 40);
        pen.p.text_mid(Style::Bold, sw / 2 - 70, foot + 4, CREAM, text);
        button("Campaigns", Act::Go(Screen::Voyages), "chart:back").put(pen, rect(ox + cw - 126, foot, 140, 30));
    }
}
