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

    pub(super) fn options<'a>(&self) -> Node<'a> {
        let s = &self.profile.settings;
        let with = |f: &dyn Fn(&mut Settings)| {
            let mut n = s.clone();
            f(&mut n);
            Act::Set(n)
        };
        let volume = |v: i32, key: &str, set: &dyn Fn(&mut Settings, i32)| {
            let to = |d: i32| with(&|n| set(n, (v + d).clamp(0, 10)));
            row(vec![stepper(v.to_string(), to(-1), to(1), &format!("opt:{key}")).wide(200)])
        };
        let scales = ["Auto", "Small", "Large"].into_iter().enumerate().map(|(i, name)| {
            button(name, with(&|n| n.scale = i as i32), format!("opt:scale{i}"))
                .tip("Large needs a screen of at least 2048 × 1400.")
                .on(s.scale == i as i32)
        });
        let langs = Lang::ALL
            .into_iter()
            .enumerate()
            .map(|(i, l)| button(l.name(), with(&|n| n.language = l), format!("opt:lang{i}")).on(s.language == l));
        let swipes = [
            (
                Swipe::Auto,
                "Auto",
                "Two fingers move the view, and a wheel zooms. Some touchpads look like a wheel to the game: then choose Move.",
            ),
            (Swipe::Move, "Move", "Scrolling always moves the view. Hold Ctrl to zoom."),
            (Swipe::Zoom, "Zoom", "Scrolling always zooms"),
        ];
        let swipes = swipes.into_iter().enumerate().map(|(i, (k, name, tip))| {
            button(name, with(&|n| n.swipe = k), format!("opt:swipe{i}")).tip(tip).on(s.swipe == k)
        });
        let toggle =
            |on: bool, act: Act, key: &str| row(vec![button(if on { "Yes" } else { "No" }, act, key).on(on).wide(80)]);
        let choices = |v: Vec<Node<'a>>| grid(4, v).gap(4);
        let alerts = button("At important news", with(&|n| n.alerts = !n.alerts), "opt:alerts")
            .tip("The controller vibrates when there is a fire, a raid or other important news.")
            .on(s.alerts);
        let ticks = button("In the touchpads", with(&|n| n.ticks = !n.ticks), "opt:ticks")
            .tip("A light tick under the thumb when the map moves, and when the pointer reaches a button.")
            .on(s.ticks);
        // Only a Steam Deck has touchpads that tick.
        let shakes = if self.deck { vec![alerts, ticks] } else { vec![alerts] };
        let mut rows: Vec<(&str, Node)> = vec![
            ("Music", volume(s.music, "music", &|n, v| n.music = v)),
            ("Sounds", volume(s.sound, "sound", &|n, v| n.sound = v)),
            ("City sounds", volume(s.city, "city", &|n, v| n.city = v)),
            ("Size of the interface", choices(scales.collect())),
            ("Language", choices(langs.collect())),
            ("Difficulty", self.levels()),
            ("Touchpad and wheel", choices(swipes.collect())),
            ("Full screen", toggle(s.fullscreen, with(&|n| n.fullscreen = !n.fullscreen), "opt:full")),
            (
                "Scroll at the screen's edge",
                toggle(s.edge_scroll, with(&|n| n.edge_scroll = !n.edge_scroll), "opt:edge"),
            ),
            ("Clouds, birds and evening light", toggle(s.light, with(&|n| n.light = !n.light), "opt:light")),
            (
                "Save energy",
                row(vec![
                    button(if s.thrift { "Yes" } else { "No" }, with(&|n| n.thrift = !n.thrift), "opt:thrift")
                        .tip("Draws the living city 30 times a second instead of 60. Moving the view stays smooth.")
                        .on(s.thrift)
                        .wide(80),
                ]),
            ),
            (
                "Colour-blind friendly views",
                toggle(s.safe_colours, with(&|n| n.safe_colours = !n.safe_colours), "opt:safe"),
            ),
            (
                "Keys and controller",
                choices(vec![
                    button("Keys…", Act::Dialog(Dialog::Keys), "opt:keys").tip("See the keys, and change them"),
                    button("Controller…", Act::Dialog(Dialog::Pad), "opt:pad")
                        .tip("What the buttons of a controller do"),
                ]),
            ),
            ("Save every New Year", toggle(s.autosave, with(&|n| n.autosave = !n.autosave), "opt:auto")),
            ("Vibration", choices(shakes)),
        ];
        if self.updates {
            let each = button(if s.updates { "Yes" } else { "No" }, with(&|n| n.updates = !n.updates), "opt:updates")
                .tip("Asks GitHub for the newest version each time the game starts. It sends nothing but the name of the game.")
                .on(s.updates)
                .wide(80);
            let now = button("Look now", Act::Update(Errand::Look), "opt:look").wide(120);
            rows.push(("Look for new versions at the start", row(vec![each, now])));
        }
        let one = |(name, control)| row(vec![line(Style::Bold, INK, name), control]).pad(0, 5);
        table(rows.into_iter().map(one).collect()).gap(24)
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
            Dialog::Options => ("Options", 620, 0, self.options(), back()),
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
