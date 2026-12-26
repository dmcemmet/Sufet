//! The page of the army, and what threatens the city.
use super::*;

impl Game {
    /// Who is on the way or before the harbour, and what can be done about it.
    pub(super) fn dangers<'a>(&self, w: &World) -> Vec<Node<'a>> {
        let (c, defs) = (&w.city, &self.defs);
        let mut parts = vec![];
        for (at, t) in c.threats.iter().enumerate() {
            let raid = &w.scenario.raids[t.raid as usize];
            let days = t.due.saturating_sub(w.tick) / TICKS_PER_DAY;
            let (from, men, n) = (&raid.from, raid.men, days.div_ceil(DAYS_PER_MONTH));
            let text = if days == 0 {
                t!("{from}: {men} {men|man is|men are} here", from, men)
            } else {
                t!("{from}: {men} {men|man|men} in {n} {n|month|months}", from, men, n)
            };
            let mut ways: Vec<Node> = vec![];
            if raid.ransom > 0 {
                let pay = t!("Pay {n} {n|shekel|shekels}", n = raid.ransom);
                ways.push(
                    button(pay, Act::Do(Command::Ransom { threat: at }), format!("ransom{at}"))
                        .tip("They will take it and go home")
                        .able(c.money >= raid.ransom)
                        .tall(26),
                );
            }
            if w.foe_of(defs, t.raid).is_some() {
                ways.push(
                    button("Submit", Act::Do(Command::Submit { threat: at }), format!("submit{at}"))
                        .tip("Bow to them, and pay tribute every year")
                        .tall(26),
                );
            }
            let about = col(vec![words(Style::Bold, RED, text), words(Style::Small, INK, &raid.text)]).grow(1);
            let entry = vec![picture("mark/problems", 28, 28), about, col(ways).wide(156)];
            parts.push(row(entry).gap(10).pad(12, 7).face("slot"));
        }
        if let Some(b) = &w.fortunes.blockade {
            let text = match b.nation {
                Some(i) => t!("Ships from {nation} shut the harbour", nation = tr(&defs.partners[i as usize].name)),
                None => tr("Corsairs lie before the harbour").into_owned(),
            };
            let what = "No merchant and no fishing boat can pass. War galleys can drive them off.";
            let about = col(vec![words(Style::Bold, RED, text), words(Style::Small, INK, what)]).grow(1);
            let mut ways = vec![];
            if b.toll > 0 {
                let pay = t!("Pay {n} {n|shekel|shekels}", n = b.toll);
                let pay = button(pay, Act::Do(Command::Toll), "toll").tip("They will take it and go home");
                ways.push(pay.able(c.money >= b.toll).tall(26));
            }
            let entry = vec![picture("mark/problems", 28, 28), about, col(ways).wide(156)];
            parts.push(row(entry).gap(10).pad(12, 7).face("slot"));
        }
        parts
    }

    /// A row for each company, with its orders.
    pub(super) fn companies<'a>(&self, w: &World) -> Vec<Node<'a>> {
        let (c, defs) = (&w.city, &self.defs);
        let mut rows = vec![];
        for (n, k) in c.companies.iter().enumerate() {
            let name = match k.guests {
                Some((i, _)) => t!("Men of {nation}", nation = tr(&defs.partners[i as usize].name)),
                None => {
                    let place = c.companies[..n].iter().filter(|c| c.guests.is_none()).count();
                    let which = ["First", "Second", "Third", "Fourth", "Fifth", "Sixth"][place.min(5)];
                    t!("{which} {troop:low}", which, troop = k.troop.label())
                }
            };
            let at = if k.away {
                "on campaign"
            } else if k.broken {
                "in disorder"
            } else if k.post.is_some() {
                "in the field"
            } else {
                "at the barracks"
            };
            let orders = vec![
                button("Send…", Act::Tool(Tool::Muster(k.id)), format!("muster{n}"))
                    .tip("Then click where they should stand")
                    .able(k.men > 0 && !k.broken && !k.away),
                button("Home", Act::Do(Command::Muster { company: k.id, at: None }), format!("home{n}"))
                    .tip("Back to the barracks")
                    .able(k.post.is_some()),
                button("Disband", Act::Do(Command::Disband { company: k.id }), format!("disband{n}"))
                    .tip("The men go back to their trades")
                    .able(!k.away),
            ];
            rows.push(
                row(vec![
                    line(Style::Bold, INK, name),
                    line(Style::Body, INK, t!("{have} of {all}", have = k.men, all = COMPANY)).right(),
                    bar(k.morale, if k.morale < 40 { LOW } else { FULL }),
                    line(Style::Small, if k.broken { RED } else { FADED }, at),
                    grid(3, orders.into_iter().map(|b| b.tall(26)).collect()).gap(4),
                ])
                .pad(0, 3),
            );
        }
        rows
    }

    pub(crate) fn page_army<'a>(&self, w: &World) -> Node<'a> {
        let c = &w.city;
        let defs = &self.defs;
        if w.fortunes.peace {
            return words(Style::Body, GREEN, PEACE);
        }
        let mut parts = self.dangers(w);
        if c.threats.is_empty() {
            let here = w.raiders() > 0;
            let text = if here { "Raiders are in the city!" } else { "No enemy has been seen." };
            parts.push(words(Style::Body, if here { RED } else { GREEN }, text));
        }
        let text = t!(
            "Soldiers: {men} · Weapons in store: {loads} · Raids beaten off: {raids} · Raiders slain: {slain}",
            men = w.soldiers(),
            loads = Good::Weapons.amount(w.stored(defs, Good::Weapons)),
            raids = c.raids_met,
            slain = c.slain
        );
        parts.push(words(Style::Small, FADED, text));
        parts.push(table(self.companies(w)));
        let barracks = w.buildings.iter().any(|(_, b)| defs.b(b.def).kind == Kind::Barracks);
        if c.companies.is_empty() {
            let text = if barracks {
                "The barracks is empty. Raise a company."
            } else {
                "A city without a barracks can only pay, or hide."
            };
            parts.push(words(Style::Body, FADED, text));
        }
        let raise = [
            (Troop::Spearmen, "Shield and spear. Each man needs a load of weapons. A second company needs a great house to lead it, and so on."),
            (Troop::Archers, "They bring their own bows, and shoot over five tiles. They do not like to be reached."),
        ]
        .map(|(t, tip)| {
            let key = format!("raise:{t:?}").to_lowercase();
            button(t!("Raise {troop:low}", troop = t.label()), Act::Do(Command::Raise { troop: t }), key)
                .tip(tip)
                .able(barracks)
                .tall(30)
        });
        parts.push(grid(2, raise.into()));
        parts.push(words(Style::Small, FADED, "A barracks houses two companies. Recruits come from the people, one in eight at most, and are paid by the treasury. The dead are not replaced for free: the city is smaller without them."));
        col(parts).gap(10)
    }
}
