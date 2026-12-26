//! The main menu, the campaign chart, briefings and dialogs.
use crate::advisors::*;
use crate::campaign::*;
use crate::save::Settings;
use crate::*;
use data::mapgen::{Land, Plan};
use scene::*;
use sim::{TICKS_PER_YEAR, World};
use words::{Lang, t, tr};

/// Some other place: a walk through the plans that looks like chance.
fn chance(p: Plan) -> Plan {
    let from = p.seed.wrapping_mul(31).wrapping_add(p.size as u32 * 7 + p.land as u32);
    let next = |k: u32| (from ^ k).wrapping_mul(2_654_435_761).rotate_left(13).wrapping_mul(97) >> 8;
    let pick = |k: u32, n: usize| next(k) as usize % n;
    Plan { land: Land::ALL[pick(1, Land::ALL.len())], size: SIZES[pick(2, SIZES.len())].1, seed: 1 + next(3) % 9999 }
}

pub(crate) const SIZES: [(&str, usize); 6] =
    [("Tiny", 48), ("Small", 64), ("Middling", 96), ("Large", 128), ("Vast", 160), ("Boundless", 224)];
const PURSES: [(&str, i32); 3] = [("Lean", 3000), ("Enough", 6000), ("Rich", 15000)];

const CREDITS: &str = "SUFET is a city builder in the spirit of the great ones of the nineties, set among the Phoenicians, who left the world its alphabet and very few books.\n\nEvery picture, sound and tune is made by the programs in the source tree. The lettering is Cinzel, by Natanael Gama, Metamorphous, by James Grieshaber, and Gabriela, by Eduardo Tunni.\n\nFree software under the MIT licence.";

fn part<'a>(title: &str, cols: usize, items: Vec<Node<'a>>) -> Node<'a> {
    col(vec![head(title), grid(cols, items).gap(4).grow(1)]).gap(2)
}

impl Game {
    pub(crate) fn dim(&self, pen: &mut Pen, a: u8) {
        let (w, h) = self.units();
        pen.p.fill(rect(0, 0, w + 1, h + 1), [18, 10, 6, a]);
    }

    pub(crate) fn draw_menu(&self, pen: &mut Pen) {
        let sh = self.units().1;
        self.dim(pen, 40);
        // A shade on the left, so the letters stand out from the town.
        const SHADE: i32 = 170;
        for i in 0..SHADE {
            // Full for the width of the name, then fading without an edge.
            let t = ((SHADE - i) * 256 / (SHADE - 60)).min(256);
            let a = 215 * t / 256 * t / 256 * (768 - 2 * t) / 256;
            pen.p.fill(rect(i * 4, 0, 4, sh + 1), [16, 8, 4, a as u8]);
        }
        let x = 88;
        let y = (sh / 2 - 345).max(4);
        // The name spans the shrine below and shares its axis.
        const BEAM: i32 = 400;
        let mid = x + 140;
        for (d, c) in [(5, [10, 5, 2, 110]), (3, [10, 5, 2, 210]), (0, [246, 214, 130, 255])] {
            pen.p.name_mid(Style::Huge, mid + d, y + d, BEAM - 56, c, "SUFET");
        }
        let under = "Cities of the Purple Dye";
        let half = pen.p.width(Style::Head, under) / 2 + 14;
        pen.p.text_mid(Style::Head, mid, y + 114, CREAM, under);
        let line = [214, 164, 78, 255];
        let long = BEAM / 2 - 28 - half;
        for from in [mid - half - long, mid + half] {
            pen.p.fill(rect(from, y + 124, long, 2), line);
        }
        // The choices stand in a shrine: two columns, a beam and the winged sun.
        let top = y + 158;
        pen.p.fill(rect(x - 24, top + 20, 328, 436), [24, 12, 6, 170]);
        for cx in [x - 56, x + 292] {
            pen.column(cx, top + 30, 430);
        }
        pen.p.repeat("ornament/lintel", x - 60, top, BEAM, false);
        pen.p.image("ornament/sun", x + 65, top + 14, WHITE);
        let items: [(&str, Act, &str); 8] = [
            ("Campaigns", Act::Go(Screen::Voyages), "menu:campaign"),
            ("Free play", Act::Go(Screen::Free), "menu:free"),
            ("Map editor", Act::Go(Screen::Maps), "menu:maps"),
            ("Load a city", Act::Dialog(Dialog::Load), "menu:load"),
            ("Codex", Act::Codex(Default::default()), "menu:codex"),
            ("Options", Act::Dialog(Dialog::Options), "menu:options"),
            ("About", Act::Dialog(Dialog::Credits), "menu:credits"),
            ("Quit", Act::Quit, "menu:quit"),
        ];
        // A game without campaigns does not offer any.
        let none = self.pack.voyages.campaigns.is_empty();
        for (i, (label, act, key)) in items.into_iter().skip(none as usize).enumerate() {
            let r = rect(x, top + 48 + i as i32 * 49, 280, 43);
            let over = pen.over(r) && self.dialog.is_none();
            pen.p.frame(if over { "button_hover" } else { "plank" }, r);
            pen.p.text_mid(Style::Head, r.x + r.w / 2, r.y + 13, if over { INK } else { GOLD }, label);
            pen.hit(r, act, key, "");
        }
        pen.p.text(
            Style::Small,
            16,
            sh - 24 - self.skirt(),
            [246, 233, 203, 170],
            &t!("Version {v}", v = env!("CARGO_PKG_VERSION")),
        );
    }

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

    pub(crate) fn whole(&self) -> Rect {
        let (w, h) = self.units();
        rect(0, 0, w, h - self.skirt())
    }

    /// Choose the land for a free city.
    pub(crate) fn draw_free(&self, pen: &mut Pen) {
        self.dim(pen, 130);
        let w = self.free.wish;
        let shape = |plan: Plan| Act::Shape(Wish { plan, ..w });
        let lands = Land::ALL.into_iter().enumerate().map(|(i, land)| {
            button(land.label(), shape(Plan { land, ..w.plan }), format!("land{i}"))
                .tip(land.text())
                .on(w.plan.land == land && self.free.own.is_none())
                .tall(32)
        });
        let sizes = SIZES.into_iter().enumerate().map(|(i, (name, size))| {
            button(name, shape(Plan { size, ..w.plan }), format!("size{i}"))
                .tip(t!("{size} × {size} tiles", size))
                .on(w.plan.size == size && self.free.own.is_none())
                .tall(32)
        });
        let purses = PURSES.into_iter().enumerate().map(|(i, (name, money))| {
            button(name, Act::Shape(Wish { money, ..w }), format!("purse{i}"))
                .tip(t!("{n} {n|shekel|shekels}", n = money))
                .on(w.money == money)
                .tall(32)
        });
        let moods = [
            ("Quiet", false, "They trade, and leave you alone unless you wrong them"),
            ("Lively", true, "They ask for help, and rivals who dislike you come with an army"),
        ];
        let moods = moods.into_iter().enumerate().map(|(i, (name, lively, tip))| {
            button(name, Act::Shape(Wish { lively, ..w }), format!("lively{i}"))
                .tip(tip)
                .on(w.lively == lively)
                .tall(32)
        });
        let fears = [
            ("None", false, "You may still call heroes"),
            ("Some", true, "Every few years a beast comes, and only one hero can kill it"),
        ];
        let fears = fears.into_iter().enumerate().map(|(i, (name, beasts, tip))| {
            let act = Act::Shape(Wish { beasts, ..w });
            button(name, act, format!("beasts{i}")).tip(tip).on(w.beasts == beasts).tall(32)
        });
        let less = shape(Plan { seed: (w.plan.seed + 9997) % 9999 + 1, ..w.plan });
        let more = shape(Plan { seed: w.plan.seed % 9999 + 1, ..w.plan });
        let number = stepper(t!("Number {n}", n = w.plan.seed.to_string()), less, more, "seed").wide(200);
        let choices = col(vec![
            part("The land", 2, lands.collect()),
            part("Its size", 3, sizes.collect()),
            part("Silver in hand", 3, purses.collect()),
            row(vec![head("The map"), spring(), number]),
            row(vec![part("The neighbours", 2, moods.collect()).grow(1), part("Beasts", 2, fears.collect()).grow(1)])
                .gap(12),
            col(vec![head("Difficulty"), self.levels()]).gap(2),
        ])
        .gap(10);
        let map = paint(420, 222, |pen, r| {
            if let Some(t) = &self.free.map {
                self.draw_land(pen, rect(r.x + (r.w - 408) / 2, r.y + 6, 408, 204), t, |_| None);
            }
        });
        let surprise = button("Surprise me", shape(chance(w.plan)), "surprise")
            .tip("Another land, of any size, somewhere on this sea")
            .tall(34);
        let place = match &self.free.own {
            Some((name, _)) => t!("Your map: {name}", name),
            None => tr(w.plan.land.text()).into_owned(),
        };
        let about = col(vec![
            map,
            words(Style::Body, INK, place),
            words(
                Style::Small,
                FADED,
                "There are no goals, and no king to please. The same land, size and number always give the same map.",
            ),
            row(vec![spring(), surprise.wide(200), spring()]),
        ])
        .gap(12);
        let sheet = Sheet {
            title: "Free play".into(),
            wide: 860,
            tall: 0,
            body: row(vec![choices.grow(1), about.wide(420).most(420)]).gap(32).top(),
            foot: vec![
                button("Back", Act::Back, "free:back").wide(140).tall(34),
                spring(),
                button("Change this map…", Act::EditSketch, "free:edit")
                    .tip("Open it in the map editor")
                    .wide(200)
                    .tall(34),
                spring(),
                button("Found the city", Act::Settle, "free:start").wide(200).tall(34),
            ],
        };
        sheet.put(pen, self.whole());
    }

    pub(crate) fn draw_briefing(&self, pen: &mut Pen) {
        self.dim(pen, 130);
        let Some(s) = self.pack.scenarios.iter().find(|s| s.id == self.brief) else { return };
        let mut parts = vec![
            line(Style::Bold, FADED, t!("{year} BCE", year = s.year.to_string())).mid(),
            words(Style::Body, INK, &s.briefing),
        ];
        if !s.goals.is_empty() {
            let goals =
                s.goals.iter().map(|g| fact(&g.text, number(g.want / sim::metric_unit(&g.metric)), RED)).collect();
            parts.push(col(vec![head("Your charge"), grid(2, goals).gap(28).grow(1)]));
        }
        if s.peace {
            parts.push(words(Style::Small, GREEN, crate::realm::PEACE));
        }
        parts.push(row(vec![head("Difficulty"), spring(), self.levels()]));
        let history = match self.pack.codex.leaf(&s.id) {
            Some(l) => button("History…", Act::Read(l.id.clone()), "brief:history")
                .tip("What is known of this place, and what we made up")
                .wide(140)
                .tall(34),
            None => space(0, 0),
        };
        let sheet = Sheet {
            title: s.name.clone(),
            wide: 660,
            tall: 0,
            body: col(parts).gap(12),
            foot: vec![
                button("Back", Act::Back, "brief:back").wide(140).tall(34),
                spring(),
                history,
                spring(),
                button("To the city", Act::Start, "brief:start").wide(200).tall(34),
            ],
        };
        sheet.put(pen, self.whole());
    }

    fn pause<'a>(&self) -> Node<'a> {
        if self.screen == Screen::Atelier {
            let items = [
                ("Return to the map", Act::PlayOn, "pause:resume"),
                ("Save", Act::Dialog(Dialog::KeepMap), "pause:save"),
                ("Options", Act::Dialog(Dialog::Options), "pause:options"),
                ("Controller", Act::Dialog(Dialog::Pad), "pause:pad"),
                ("Leave the map", Act::LeaveBench, "pause:leave"),
            ];
            return col(items.map(|(name, act, key)| button(name, act, key).tall(36)).into()).gap(6).pad(12, 0);
        }
        let again = Act::Brief(self.world.as_ref().map_or(String::new(), |w| w.scenario.id.clone()));
        let items = [
            ("Return to the city", Act::PlayOn, "pause:resume", ""),
            ("Save", Act::Dialog(Dialog::Save), "pause:save", ""),
            ("Load", Act::Dialog(Dialog::Load), "pause:load", ""),
            ("Options", Act::Dialog(Dialog::Options), "pause:options", ""),
            ("Controller", Act::Dialog(Dialog::Pad), "pause:pad", "What the buttons of a controller do"),
            ("Begin again", again, "pause:again", ""),
            ("Leave the city", Act::LeaveCity, "pause:leave", "The game also saves by itself each New Year."),
        ];
        col(items.map(|(name, act, key, tip)| button(name, act, key).tip(tip).tall(36)).into()).gap(6).pad(12, 0)
    }

    fn files<'a>(&'a self, saving: bool) -> Node<'a> {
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

    fn options<'a>(&self) -> Node<'a> {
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
        let rows: Vec<(&str, Node)> = vec![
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
        ];
        let one = |(name, control)| row(vec![line(Style::Bold, INK, name), control]).pad(0, 5);
        table(rows.into_iter().map(one).collect()).gap(24)
    }

    pub(crate) fn stage_mark(&self, w: &World, n: usize) -> String {
        t!("Part {n} of {all}", n = n + 1, all = w.story.stages.len())
    }
    /// What the city is told when a new part of the mission begins, and what to do.
    fn stage<'a>(&self, w: &World, story: &str) -> Node<'a> {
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
    fn loan<'a>(&self, w: &World) -> Node<'a> {
        let (sum, all) = (w.loan.offer, sim::Loan::price(w.loan.offer));
        let text = "The treasury is empty, and word gets around. A messenger has come to you with the offer of a loan, because you are well thought of.";
        let terms = vec![
            fact("Who lends", tr(&w.loan.lender).into_owned(), INK),
            fact("You receive now", number(sum as i64), GREEN),
            fact("You pay back each year, for five years", number((all / sim::LOAN_YEARS) as i64), RED),
            fact("You pay back in all", number(all as i64), INK),
        ];
        let rest = "The payment leaves the treasury by itself once a year. If there is not enough silver on that day, your favour falls. You can pay the whole debt sooner, on the page of the treasury. Borrowed silver does not count towards the goals of the mission.";
        col(vec![words(Style::Body, INK, text), col(terms).gap(4), words(Style::Small, FADED, rest)]).gap(12)
    }

    /// The end of a mission, for better or worse.
    fn ending<'a>(&self, w: &World, won: bool) -> Node<'a> {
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
