//! What lies over a city: the menu, saves, options, stories and the end.
use super::*;

impl Game {
    pub(super) fn pause<'a>(&self) -> Node<'a> {
        let one = |name: &str, act: Act, key: &str, tip: &str| button(name, act, key).tip(tip).tall(36);
        let options = one("Options", Act::Dialog(Dialog::Options), "pause:options", "");
        let pad = one("Controller", Act::Dialog(Dialog::Pad), "pause:pad", "What the buttons of a controller do");
        let items = if self.screen == Screen::Atelier {
            vec![
                one("Return to the map", Act::PlayOn, "pause:resume", ""),
                one("Save", Act::Dialog(Dialog::KeepMap), "pause:save", ""),
                options,
                pad,
                one("Leave the map", Act::LeaveBench, "pause:leave", ""),
            ]
        } else {
            let again = Act::Brief(self.world.as_ref().map_or(String::new(), |w| w.scenario.id.clone()));
            vec![
                one("Return to the city", Act::PlayOn, "pause:resume", ""),
                one("Save", Act::Dialog(Dialog::Save), "pause:save", ""),
                one("Load", Act::Dialog(Dialog::Load), "pause:load", ""),
                options,
                pad,
                one("Begin again", again, "pause:again", ""),
                one("Leave the city", Act::LeaveCity, "pause:leave", "The game also saves by itself each New Year."),
            ]
        };
        col(items).gap(6).pad(12, 0)
    }

    pub(super) fn files<'a>(&'a self, saving: bool) -> Node<'a> {
        let mut parts = vec![];
        if saving {
            parts.push(self.name_field());
        }
        if self.saves.is_empty() {
            parts.push(line(Style::Body, FADED, "There are no saved cities yet.").mid().tall(60));
        }
        for (i, (file, m)) in self.saves.iter().enumerate() {
            let name = file.trim_end_matches(".sufet");
            let text = t!(
                "{city}, {date} · People: {people} · Shekels: {money}",
                city = m.city,
                date = m.date,
                people = m.people,
                money = m.money
            );
            let (act, tip) = if saving {
                (Act::SaveAs(name.into()), "Overwrite this save")
            } else {
                (Act::LoadFrom(file.clone()), "")
            };
            let about = col(vec![line(Style::Bold, INK, name), line(Style::Small, FADED, text)]).gap(0);
            let delete = sign("close", Act::Delete(file.clone()), format!("delete{i}")).tip("Delete this save");
            parts.push(row(vec![
                about.pad(12, 3).face("slot").press(act, format!("slot{i}"), tip).grow(1),
                delete.wide(34).tall(32),
            ]));
        }
        col(parts)
    }

    pub(crate) fn stage_mark(&self, w: &World, n: usize) -> String {
        t!("Part {n} of {all}", n = n + 1, all = w.story.stages.len())
    }
    /// What the city is told when a new part of the mission begins, and what to do.
    pub(super) fn stage<'a>(&self, w: &World, story: &str) -> Node<'a> {
        let aims = w.aims(&self.defs).into_iter().map(|(text, have, want)| {
            let ink = if have >= want { GREEN } else { RED };
            fact(text, format!("{} / {}", number(have), number(want)), ink)
        });
        let mut parts = vec![words(Style::Body, INK, story)];
        parts.push(col(std::iter::once(head("What to do now")).chain(aims).collect()).gap(4));
        let new: Vec<_> = w.news(&self.defs).iter().map(|d| tr(&d.name).into_owned()).collect();
        if !new.is_empty() {
            parts.push(col(vec![head("New buildings"), words(Style::Small, INK, new.join(" · "))]));
        }
        if w.story.at > 0 {
            parts.push(fact("Silver sent to help you", number(sim::GRANT as i64), GREEN));
        }
        if let Some(how) = w.advice(&self.defs) {
            parts.push(words(Style::Small, FADED, how));
        }
        col(parts).gap(12)
    }

    pub(super) fn loan<'a>(&self, w: &World) -> Node<'a> {
        let (sum, all) = (w.loan.offer, sim::Loan::price(w.loan.offer));
        let text = "The treasury is empty, and word gets around. A messenger has come to you with the offer of a loan, because you are well thought of.";
        let terms = vec![
            fact("Who lends", tr(&w.loan.lender).into_owned(), INK),
            fact("You receive now", number(sum as i64), GREEN),
            fact("You pay back each year, for five years", number((all / sim::LOAN_YEARS) as i64), RED),
            fact("You pay back in all", number(all as i64), INK),
        ];
        let rest = "The payment leaves the treasury by itself once a year. If there is not enough silver on that day, your favour falls. You can pay the whole debt sooner, on the Treasury page. Borrowed silver does not count towards the goals of the mission.";
        col(vec![words(Style::Body, INK, text), col(terms).gap(4), words(Style::Small, FADED, rest)]).gap(12)
    }

    /// What somebody asks for, what the stores have of it, and how long there is.
    fn asked<'a>(&self, w: &World, i: usize) -> Node<'a> {
        let a = &w.city.asked[i];
        let d = &w.scenario.demands[a.demand as usize];
        let (want, have) = (d.loads * sim::LOAD, w.at_hand(&self.defs, d.good));
        let quay = w.on_quays(&self.defs, d.good);
        let months = w.months_until(a.due);
        let mut facts = vec![
            fact("They ask for", t!("{good:low}, {n}", good = d.good.label(), n = d.good.amount(want)), INK),
            fact("In your stores", d.good.amount(have - quay), if have >= want { GREEN } else { RED }),
            fact("Time left", t!("{n} {n|month|months}", n = months), if months <= 1 { RED } else { INK }),
        ];
        if quay > 0 {
            facts.insert(2, fact("At the docks", d.good.amount(quay), if have >= want { GREEN } else { RED }));
        }
        if d.pay > 0 {
            facts.push(fact("They pay", t!("{n} {n|shekel|shekels}", n = d.pay), GREEN));
        }
        let rest = match (have >= want, months <= 1) {
            (true, _) => {
                "You have all of it, and can send it at once. If you wait, you can still send it from the Overview page."
            }
            (false, false) => {
                "You do not have enough yet. You will be reminded before the time runs out, and you can send it from the Overview page."
            }
            (false, true) => {
                "You do not have enough, and this is the last month. If nothing comes, they will remember it."
            }
        };
        let from = line(Style::Head, INK, &d.from);
        col(vec![from, words(Style::Body, INK, &d.text), col(facts).gap(4), words(Style::Small, FADED, rest)]).gap(12)
    }

    /// The end of a mission, for better or worse.
    pub(super) fn ending<'a>(&self, w: &World, won: bool) -> Node<'a> {
        let text = if !won {
            match w.downfall() {
                Some(sim::Downfall::Favour) => {
                    "You have disappointed too many, too often. A messenger has come with a new governor behind him."
                }
                Some(sim::Downfall::Taken) => {
                    "Enemies have taken the city twice. Whoever governs here from now on, they will choose him."
                }
                Some(sim::Downfall::Deserted) => {
                    "For two years nobody has lived here. The wind goes in and out of the houses. There is nothing left to govern."
                }
                _ => "After a year of debt nobody has any patience left. Another will govern here.",
            }
        } else {
            let site = self.pack.voyages.of(&w.scenario.id).and_then(|c| c.site(&w.scenario.id));
            site.map(|s| s.won.as_str())
                .filter(|t| !t.is_empty())
                .unwrap_or("The city has become all it was meant to be.")
        };
        let sums = t!(
            "People: {people} · Shekels: {money} · Years: {years}",
            people = w.city.people,
            money = w.city.money,
            years = w.tick / TICKS_PER_YEAR
        );
        let mut parts = vec![words(Style::Body, INK, text), words(Style::Bold, FADED, sums)];
        if won {
            let level = t!("Difficulty: {level}", level = tr(w.city.easiest.label()));
            parts.extend([line(Style::Small, FADED, level), self.score(w)]);
        }
        col(parts).gap(8)
    }

    pub(crate) fn draw_dialog(&self, pen: &mut Pen, d: Dialog) {
        self.dim(pen, 110);
        let all = self.whole();
        let (w, h) = self.units();
        pen.block(rect(0, 0, w + 1, h + 1));
        // What lies under the dialog keeps still.
        pen.rolls.seen.clear();
        let back = || vec![button("Back", Act::Back, "dialog:back").wide(140).tall(34)];
        let end = |a: (&str, Act, &str, &str), b: (&str, Act, &str)| {
            vec![button(a.0, a.1, a.2).tip(a.3).wide(200).tall(36), spring(), button(b.0, b.1, b.2).wide(200).tall(36)]
        };
        let (title, wide, tall, body, foot) = match d {
            Dialog::Pause => ("Menu", 320, 0, self.pause(), vec![]),
            Dialog::Save => ("Save the city", 620, 480, self.files(true), back()),
            Dialog::Load => ("Load a city", 620, 480, self.files(false), back()),
            Dialog::KeepMap => {
                let text = "Your maps are plain files beside the saves, and can be given to others.";
                let body = col(vec![self.name_field(), words(Style::Small, FADED, text)]);
                ("Save the map", 560, 0, body.gap(12), back())
            }
            Dialog::Options => ("Options", 940, 0, self.options(), back()),
            Dialog::Keys => {
                let mut foot = back();
                foot.extend([
                    spring(),
                    button("Look with W, A, S and D", Act::UsualKeys(true), "key:letters")
                        .tip("The usual keys, but these four move the view.")
                        .tall(34),
                    button("The usual keys", Act::UsualKeys(false), "key:usual").wide(200).tall(34),
                ]);
                ("Keys", 1000, 0, self.keys_list(), foot)
            }
            Dialog::Pad => ("Controller", 1000, 0, self.pad_layout(), back()),
            Dialog::Codex => return self.draw_codex(pen),
            Dialog::Crashed => {
                let text = "The game broke down the last time it ran. We are sorry. Your saves are safe: load the latest, or the one the game made by itself. What went wrong is written in this file, and sending it to us helps us to mend it:";
                let body = col(vec![words(Style::Body, INK, text), words(Style::Small, FADED, self.wreck.as_str())]);
                ("Something went wrong", 560, 0, body.gap(8), back())
            }
            Dialog::Update => {
                let (body, foot) = self.update_page();
                ("New versions", 560, 0, body, foot)
            }
            Dialog::Credits => ("About", 560, 0, words(Style::Body, INK, CREDITS), back()),
            Dialog::Stage => {
                let Some(w) = &self.world else { return };
                let Some((n, s)) = w.stage() else { return };
                let on = button("To work", Act::PlayOn, "stage:on").wide(200).tall(34);
                let foot = vec![line(Style::Bold, FADED, self.stage_mark(w, n)), spring(), on];
                Sheet { title: s.name.clone(), wide: 600, tall: 0, body: self.stage(w, &s.story), foot }.put(pen, all);
                return;
            }
            Dialog::Loan => {
                let Some(w) = &self.world else { return };
                let foot = end(
                    ("Take the silver", Act::Loan(true), "loan:take", ""),
                    ("No, thank you", Act::Loan(false), "loan:no"),
                );
                ("An empty treasury", 560, 0, self.loan(w), foot)
            }
            Dialog::Asked(n) => {
                let Some(w) = &self.world else { return };
                let Some(i) = w.city.asked.iter().position(|a| a.demand == n) else { return };
                let d = &w.scenario.demands[n as usize];
                let send =
                    button("Send it", Act::Grant(i), "asked:send").tip("Goods leave from the stores and the docks");
                let able = w.at_hand(&self.defs, d.good) >= d.loads * sim::LOAD;
                let later = button(if able { "Not now" } else { "Close" }, Act::PlayOn, "asked:later");
                let foot = vec![send.able(able).wide(200).tall(36), spring(), later.wide(200).tall(36)];
                let first = w.months_until(w.city.asked[i].due) >= d.months as u64;
                let title = match (first, able) {
                    (true, _) => "A request",
                    (_, true) => "You have what they asked for",
                    _ => "Somebody is still waiting",
                };
                (title, 560, 0, self.asked(w, i), foot)
            }
            Dialog::Won | Dialog::Lost => {
                let Some(w) = &self.world else { return };
                let foot = if d == Dialog::Won {
                    end(
                        ("Stay a while", Act::PlayOn, "won:stay", "Go on building here"),
                        (if self.voyage { "Sail on" } else { "Main menu" }, Act::LeaveCity, "won:leave"),
                    )
                } else {
                    end(
                        ("Begin again", Act::Brief(w.scenario.id.clone()), "lost:again", ""),
                        ("Leave", Act::LeaveCity, "lost:leave"),
                    )
                };
                let title = if d == Dialog::Won { "The city stands" } else { "Dismissed" };
                (title, 560, 0, self.ending(w, d == Dialog::Won), foot)
            }
        };
        Sheet { title: title.into(), wide, tall, body, foot }.put(pen, all);
    }
}
