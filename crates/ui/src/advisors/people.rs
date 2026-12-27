//! Who lives in the city and who works where.
use super::*;

impl Game {
    pub(super) fn page_labour<'a>(&self, w: &World) -> Node<'a> {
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
                line(Style::Body, if short { RED } else { INK }, t!("{have} of {all}", have, all = need))
                    .right()
                    .room(t!("{have} of {all}", have = 888, all = 888)),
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

    pub(super) fn wages<'a>(&self, w: &World, text: String) -> Node<'a> {
        let set = |d: i32| Act::Do(Command::Wage { rate: w.city.wage + d });
        stepper(text, set(-5), set(5), "wage").wide(200)
    }

    pub(super) fn page_people<'a>(&self, w: &World) -> Node<'a> {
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
                figure(Style::Bold, ink, words::count(of().count() as i64)),
                figure(Style::Small, FADED, words::count(of().map(|h| h.people as i64).sum())).wide(50),
            ]));
        }
        tiers.push(row(vec![
            line(Style::Body, INK, "Empty plots"),
            line(Style::Bold, FADED, homes().filter(|h| h.people == 0).count().to_string()).right(),
        ]));
        let mut moves = vec![head("What moves the mood")];
        for m in MoodCause::ALL {
            // Each has its own line, also while it moves nothing.
            moves.push(match c.causes[m.i()] {
                0 => row(vec![line(Style::Body, FADED, m.label()), spring(), line(Style::Bold, FADED, "0")]),
                v => fact(m.label(), format!("{v:+}"), if v > 0 { GREEN } else { RED }),
            });
        }
        col(vec![charts, words(Style::Body, INK, draw), halves(vec![head("Homes"), table(tiers)], moves)]).gap(10)
    }
}
