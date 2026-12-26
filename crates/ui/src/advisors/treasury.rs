//! Money: this year, the years before, and what is owed.
use super::*;

impl Game {
    pub(super) fn page_treasury<'a>(&self, w: &World) -> Node<'a> {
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
    pub(super) fn debts<'a>(&self, w: &World) -> Vec<Node<'a>> {
        let l = &w.loan;
        if l.offer > 0 {
            let see = button("See the offer", Act::Dialog(Dialog::Loan), "loan:see").wide(200);
            return vec![head("A loan on offer"), words(Style::Body, INK, &l.lender), row(vec![see])];
        }
        if l.owed == 0 {
            return vec![];
        }
        let months = w.months_until(l.due);
        let next = t!("In {n} {n|month|months}", n = months);
        let all = button("Pay it all back", Act::Do(Command::Repay), "loan:repay").wide(200);
        vec![
            head("Loan"),
            fact("Still owed", number(l.owed as i64), RED),
            fact(next, number(l.part.min(l.owed) as i64), INK),
            row(vec![all.able(w.city.money >= l.owed)]),
        ]
    }

    /// The city month by month: the last ten years, or all of them.
    pub(super) fn page_years<'a>(&self, w: &World) -> Node<'a> {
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
    pub(super) fn chart<'a>(&self, tall: i32, title: &'a str, values: Vec<i32>, c: Rgba) -> Node<'a> {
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
}
