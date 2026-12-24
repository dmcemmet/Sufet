//! The main menu, the campaign chart, briefings and dialogs.
use crate::campaign::*;
use crate::save::Settings;
use crate::*;
use data::mapgen::{Land, Plan};
use scene::*;
use sim::TICKS_PER_YEAR;
use words::{Lang, t, tr};

/// Some other place: a walk through the plans that looks like chance.
fn chance(p: Plan) -> Plan {
    let from = p.seed.wrapping_mul(31).wrapping_add(p.size as u32 * 7 + p.land as u32);
    let next = |k: u32| (from ^ k).wrapping_mul(2_654_435_761).rotate_left(13).wrapping_mul(97) >> 8;
    let pick = |k: u32, n: usize| next(k) as usize % n;
    Plan { land: Land::ALL[pick(1, Land::ALL.len())], size: SIZES[pick(2, SIZES.len())].1, seed: 1 + next(3) % 9999 }
}

const SIZES: [(&str, usize); 6] =
    [("Tiny", 48), ("Small", 64), ("Middling", 96), ("Large", 128), ("Vast", 160), ("Boundless", 224)];
const PURSES: [(&str, i32); 3] = [("Lean", 3000), ("Fair", 6000), ("Rich", 15000)];

const CREDITS: &str = "SUFET is a city builder in the spirit of the great ones of the nineties, set among the Phoenicians, who left the world its alphabet and very few books.\n\nEvery picture, sound and tune is made by the programs in the source tree. The lettering is Cinzel, by Natanael Gama, Metamorphous, by James Grieshaber, and Gabriela, by Eduardo Tunni.\n\nFree software under the MIT licence.";

impl Game {
    fn dim(&self, pen: &mut Pen, a: u8) {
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
        let y = (sh / 2 - 322).max(4);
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
        pen.p.fill(rect(x - 24, top + 20, 328, 390), [24, 12, 6, 170]);
        for cx in [x - 56, x + 292] {
            pen.column(cx, top + 30, 384);
        }
        pen.p.repeat("ornament/lintel", x - 60, top, BEAM, false);
        pen.p.image("ornament/sun", x + 65, top + 14, WHITE);
        let fresh = self.profile.done.is_empty();
        let items: [(&str, Act, &str); 6] = [
            (if fresh { "Begin the voyage" } else { "Continue the voyage" }, Act::Go(Screen::Chart), "menu:campaign"),
            ("Free play", Act::Go(Screen::Free), "menu:free"),
            ("Load a city", Act::Dialog(Dialog::Load), "menu:load"),
            ("Options", Act::Dialog(Dialog::Options), "menu:options"),
            ("About", Act::Dialog(Dialog::Credits), "menu:credits"),
            ("Quit", Act::Quit, "menu:quit"),
        ];
        for (i, (label, act, key)) in items.into_iter().enumerate() {
            let r = rect(x, top + 58 + i as i32 * 56, 280, 46);
            let over = pen.over(r) && self.dialog.is_none();
            pen.p.frame(if over { "button_hover" } else { "plank" }, r);
            pen.p.text_mid(Style::Head, r.x + r.w / 2, r.y + 14, if over { INK } else { GOLD }, label);
            pen.hit(r, act, key, "");
        }
        pen.p.text(Style::Small, 16, sh - 24, [246, 233, 203, 170], &t!("Version {v}", v = env!("CARGO_PKG_VERSION")));
    }

    pub(crate) fn draw_chart(&self, pen: &mut Pen) {
        let (sw, sh) = self.units();
        self.dim(pen, 150);
        let (cw, ch) = CHART;
        let ox = (sw - cw) / 2;
        let oy = ((sh - ch) / 2 + 12).max(56);
        pen.p.frame("panel", rect(ox - 14, oy - 14, cw + 28, ch + 28));
        pen.p.image("chart", ox, oy, WHITE);
        pen.p.text_mid(Style::Title, sw / 2, (oy - 52).max(4), GOLD, "The Great Sea");
        let halo = |pen: &mut Pen, style: Style, x: i32, y: i32, c: Rgba, t: &str| {
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                pen.p.text(style, x + dx, y + dy, [244, 228, 188, 150], t);
            }
            pen.p.text(style, x, y, c, t);
        };
        for (name, lon, lat, side) in TOWNS {
            let (x, y) = place(*lon, *lat);
            let (x, y) = (ox + x, oy + y);
            pen.p.image("ornament/town", x - 3, y - 3, WHITE);
            let w = pen.p.width(Style::Small, name);
            halo(pen, Style::Small, if *side > 0 { x + 6 } else { x - 6 - w }, y - 9, INK, name);
        }
        // Voyages, as dotted lines from each city to those it opens.
        for s in SITES {
            for a in s.after {
                let f = SITES.iter().find(|q| q.id == *a).unwrap();
                let (x0, y0) = place(f.lon, f.lat);
                let (x1, y1) = place(s.lon, s.lat);
                let lit = self.profile.done.contains(*a);
                // Long routes bend south round Crete and Sicily.
                let bend = if (x1 - x0).abs() > 270 { 46.0 } else { 5.0 };
                let c = if lit { [150, 38, 28, 255] } else { [96, 72, 48, 130] };
                pen.route((ox + x0, oy + y0), (ox + x1, oy + y1), bend, c);
            }
        }
        for s in SITES {
            let (x, y) = place(s.lon, s.lat);
            let (x, y) = (ox + x, oy + y);
            let (done, open) = (self.profile.done.contains(s.id), open(s, &self.profile.done));
            let r = rect(x - 13, y - 13, 26, 26);
            let w = pen.p.width(Style::Bold, s.name);
            let label = if s.side > 0 { rect(x + 15, y - 11, w, 22) } else { rect(x - 15 - w, y - 11, w, 22) };
            let over = pen.over(r) || pen.over(label);
            // Sparks go round the next cities.
            if open && !done {
                for i in 0..8 {
                    let a = i as f32 * std::f32::consts::FRAC_PI_4 + self.time;
                    let (dx, dy) = ((a.cos() * 17.0) as i32, (a.sin() * 15.0) as i32);
                    pen.p.image("ornament/dot", x + dx - 2, y + dy - 3, [255, 226, 130, 255]);
                }
            }
            let kind = match (done, open) {
                _ if over && open => "home",
                (true, _) => "done",
                (_, true) => "open",
                _ => "shut",
            };
            pen.city(x, y, kind);
            halo(pen, Style::Bold, label.x, label.y, if open { INK } else { FADED }, s.name);
            let best = self.profile.best.get(s.id).map(|n| number(*n as i64));
            let best = best.map(|n| t!("Won, with {n} points. Click to play again.", n));
            let tip = if let Some(best) = &best {
                best
            } else if done {
                "Won. Click to play again."
            } else if open {
                "Click to hear your orders."
            } else {
                "Not yet reached."
            };
            let act = if open { Act::Brief(s.id.into()) } else { Act::Nothing };
            pen.hit(r, act.clone(), &format!("site:{}", s.id), tip);
            pen.hit(label, act, "", tip);
        }
        let won = SITES.iter().filter(|s| self.profile.done.contains(s.id)).count();
        let text = match won {
            0 => "Egypt has gone home and the old palaces are ash. Begin at Gebal.",
            1 => "Gebal lives again. Tyre has heard of you.",
            _ if won == SITES.len() => "The New City stands, and Sidon strikes its own silver. The voyage is complete.",
            _ if self.profile.done.contains("carthage") => {
                "The New City stands. There are still orders to answer in the east."
            }
            2 => "Choose your road: tribute for Assyria at Arwad, or a colony on Cyprus. Either opens the way on.",
            _ if self.profile.done.contains("sidon") => {
                "Sidon strikes its own silver. Elissa's ships are waiting. Sail west."
            }
            _ => "Elissa's ships are waiting to sail west, and Sidon wants a temple and a mint.",
        };
        let foot = (oy + ch + 24).min(sh - 40);
        pen.p.text_mid(Style::Bold, sw / 2 - 70, foot + 4, CREAM, text);
        pen.button(
            rect(ox + cw - 126, foot, 140, 30),
            "Main menu",
            Act::Go(Screen::Menu),
            "chart:back",
            "",
            false,
            true,
        );
    }

    /// Choose the land for a free city.
    pub(crate) fn draw_free(&self, pen: &mut Pen) {
        let (sw, sh) = self.units();
        self.dim(pen, 130);
        let r = rect((sw - 860) / 2, (sh - 660) / 2, 860, 660);
        pen.panel(r, "Free play");
        let w = self.wish;
        let x = r.x + 28;
        let mut y = r.y + 66;
        pen.p.text(Style::Head, x, y, INK, "The land");
        y += 28;
        let shape = |plan: Plan| Act::Shape(Wish { plan, ..w });
        for (i, land) in Land::ALL.into_iter().enumerate() {
            let b = rect(x + i as i32 % 2 * 170, y + i as i32 / 2 * 36, 162, 32);
            pen.button(
                b,
                land.label(),
                shape(Plan { land, ..w.plan }),
                &format!("land{i}"),
                land.text(),
                w.plan.land == land,
                true,
            );
        }
        y += 118;
        pen.p.text(Style::Head, x, y, INK, "Its size");
        y += 28;
        for (i, (name, size)) in SIZES.into_iter().enumerate() {
            let tip = t!("{size} × {size} tiles", size);
            pen.button(
                rect(x + i as i32 % 3 * 112, y + i as i32 / 3 * 36, 108, 32),
                name,
                shape(Plan { size, ..w.plan }),
                &format!("size{i}"),
                &tip,
                w.plan.size == size,
                true,
            );
        }
        y += 84;
        pen.p.text(Style::Head, x, y, INK, "Silver in hand");
        y += 28;
        for (i, (name, money)) in PURSES.into_iter().enumerate() {
            let act = Act::Shape(Wish { money, ..w });
            pen.button(
                rect(x + i as i32 * 112, y, 108, 32),
                name,
                act,
                &format!("purse{i}"),
                &t!("{n} {n|shekel|shekels}", n = money),
                w.money == money,
                true,
            );
        }
        y += 48;
        pen.p.text(Style::Head, x, y, INK, "The map");
        let less = shape(Plan { seed: (w.plan.seed + 9997) % 9999 + 1, ..w.plan });
        let more = shape(Plan { seed: w.plan.seed % 9999 + 1, ..w.plan });
        pen.stepper(x + 112, y - 2, 220, &t!("Number {n}", n = w.plan.seed.to_string()), less, more, "seed");
        pen.button(
            rect(r.x + 520, r.y + 424, 200, 34),
            "Surprise me",
            shape(chance(w.plan)),
            "surprise",
            "Another land, of any size, somewhere on this sea",
            false,
            true,
        );
        y += 38;
        pen.p.text(Style::Head, x, y, INK, "The neighbours");
        y += 28;
        for (i, (name, lively, tip)) in [
            ("Quiet", false, "They trade, and leave you alone unless you wrong them"),
            ("Lively", true, "They ask for help, and rivals who dislike you come with an army"),
        ]
        .into_iter()
        .enumerate()
        {
            let act = Act::Shape(Wish { lively, ..w });
            pen.button(
                rect(x + i as i32 * 112, y, 108, 32),
                name,
                act,
                &format!("lively{i}"),
                tip,
                w.lively == lively,
                true,
            );
        }
        y += 48;
        pen.p.text(Style::Head, x, y, INK, "Difficulty");
        self.level_row(pen, x, y + 28, 80);
        let m = rect(r.x + 410, r.y + 84, 420, 210);
        if let Some(t) = &self.sketch {
            self.draw_land(pen, m, t, |_| None);
        }
        pen.p.paragraph(Style::Body, m.x, m.y + m.h + 20, m.w, INK, w.plan.land.text());
        pen.p.paragraph(
            Style::Small,
            m.x,
            m.y + m.h + 66,
            m.w,
            FADED,
            "There are no goals, and no king to please. The same land, size and number always give the same map.",
        );
        let by = r.y + r.h - 54;
        pen.button(rect(x, by, 140, 34), "Back", Act::Back, "free:back", "", false, true);
        pen.button(rect(r.x + r.w - 228, by, 200, 34), "Found the city", Act::Settle, "free:start", "", false, true);
    }

    pub(crate) fn draw_briefing(&self, pen: &mut Pen) {
        let (sw, sh) = self.units();
        self.dim(pen, 130);
        let Some(s) = self.scenarios.iter().find(|s| s.id == self.brief) else { return };
        let lines = pen.p.wrap(Style::Body, 604, &s.briefing).len() as i32;
        let half = (s.goals.len() as i32 + 1) / 2;
        let h = 226 + lines * Style::Body.line() + if half > 0 { 36 + half * 24 } else { 0 };
        let r = rect((sw - 660) / 2, (sh - h) / 2, 660, h);
        pen.panel(r, &s.name);
        let x = r.x + 28;
        let mut y = r.y + 58;
        pen.p.text_mid(Style::Bold, r.x + r.w / 2, y, FADED, &t!("{year} BCE", year = s.year.to_string()));
        y += 28;
        y += pen.p.paragraph(Style::Body, x, y, 604, INK, &s.briefing) + 12;
        if half > 0 {
            pen.p.text(Style::Head, x, y, INK, "Your charge");
            y += 28;
            for (i, g) in s.goals.iter().enumerate() {
                let (cx, cy) = (x + (i as i32 % 2) * 310, y + i as i32 / 2 * 24);
                pen.row(cx, cy, 290, &g.text, &number(g.want), RED);
            }
        }
        let by = r.y + r.h - 54;
        pen.p.text(Style::Head, x, by - 44, INK, "Difficulty");
        self.level_row(pen, x + 208, by - 48, 96);
        pen.button(rect(x, by, 140, 34), "Back", Act::Back, "brief:back", "", false, true);
        pen.button(rect(r.x + r.w - 28 - 200, by, 200, 34), "To the city", Act::Start, "brief:start", "", false, true);
    }

    pub(crate) fn draw_dialog(&self, pen: &mut Pen, d: Dialog) {
        let (sw, sh) = self.units();
        self.dim(pen, 110);
        pen.block(rect(0, 0, sw + 1, sh + 1));
        let centre = |w: i32, h: i32| rect((sw - w) / 2, (sh - h) / 2, w, h);
        match d {
            Dialog::Pause => {
                let r = centre(320, 344);
                pen.panel(r, "Menu");
                let items = [
                    ("Return to the city", Act::PlayOn, "pause:resume"),
                    ("Save", Act::Dialog(Dialog::Save), "pause:save"),
                    ("Load", Act::Dialog(Dialog::Load), "pause:load"),
                    ("Options", Act::Dialog(Dialog::Options), "pause:options"),
                    (
                        "Begin again",
                        Act::Brief(self.world.as_ref().map_or(String::new(), |w| w.scenario.id.clone())),
                        "pause:again",
                    ),
                    ("Leave the city", Act::LeaveCity, "pause:leave"),
                ];
                for (i, (t, a, k)) in items.into_iter().enumerate() {
                    let tip = if i == 5 { "The game also saves by itself each New Year." } else { "" };
                    pen.button(rect(r.x + 40, r.y + 62 + i as i32 * 42, 240, 36), t, a, k, tip, false, true);
                }
            }
            Dialog::Save | Dialog::Load => {
                let saving = d == Dialog::Save;
                let r = centre(620, 480);
                pen.panel(r, if saving { "Save the city" } else { "Load a city" });
                let mut y = r.y + 62;
                if saving {
                    let name = self.fresh_name();
                    pen.button(
                        rect(r.x + 28, y, r.w - 56, 34),
                        &t!("New save: {name}", name),
                        Act::SaveAs(name.clone()),
                        "save:new",
                        "",
                        false,
                        true,
                    );
                    y += 44;
                }
                if self.saves.is_empty() {
                    pen.p.text_mid(Style::Body, r.x + r.w / 2, y + 20, FADED, "There are no saved cities yet.");
                }
                let rows = (r.y + r.h - 64 - y) / 44;
                for (i, (file, m)) in self.saves.iter().take(rows as usize).enumerate() {
                    let name = file.trim_end_matches(".sufet");
                    let b = rect(r.x + 28, y, r.w - 100, 40);
                    pen.p.frame(if pen.over(b) { "slot_on" } else { "slot" }, b);
                    pen.p.text(Style::Bold, b.x + 12, b.y + 3, INK, name);
                    let line = t!(
                        "{city}, {date} · People: {people} · Shekels: {money}",
                        city = m.city,
                        date = m.date,
                        people = m.people,
                        money = m.money
                    );
                    pen.p.text(Style::Small, b.x + 12, b.y + 21, FADED, &line);
                    let (act, tip) = if saving {
                        (Act::SaveAs(name.into()), "Overwrite this save")
                    } else {
                        (Act::LoadFrom(file.clone()), "")
                    };
                    pen.hit(b, act, &format!("slot{i}"), tip);
                    pen.sign(
                        rect(b.x + b.w + 8, y + 4, 34, 32),
                        "close",
                        Act::Delete(file.clone()),
                        &format!("delete{i}"),
                        "Delete this save",
                        false,
                    );
                    y += 44;
                }
                pen.button(rect(r.x + 28, r.y + r.h - 54, 140, 34), "Back", Act::Back, "dialog:back", "", false, true);
            }
            Dialog::Options => {
                let r = centre(520, 490);
                pen.panel(r, "Options");
                let s = &self.profile.settings;
                let x = r.x + 40;
                let mut y = r.y + 66;
                let with = |f: &dyn Fn(&mut Settings)| {
                    let mut n = s.clone();
                    f(&mut n);
                    Act::Set(n)
                };
                for (t, v, key) in [("Music", s.music, "music"), ("Sounds", s.sound, "sound")] {
                    pen.p.text(Style::Bold, x, y + 2, INK, t);
                    let set = |d: i32| {
                        with(&|n| {
                            let v = if key == "music" { &mut n.music } else { &mut n.sound };
                            *v = (*v + d).clamp(0, 10);
                        })
                    };
                    let (less, more) = (set(-1), set(1));
                    pen.stepper(x + 230, y, 200, &v.to_string(), less, more, &format!("opt:{key}"));
                    y += 38;
                }
                pen.p.text(Style::Bold, x, y + 2, INK, "Size of the interface");
                for (i, t) in ["Auto", "Small", "Large"].into_iter().enumerate() {
                    pen.button(
                        rect(x + 230 + i as i32 * 68, y, 64, 26),
                        t,
                        with(&|n| n.scale = i as i32),
                        &format!("opt:scale{i}"),
                        "Large needs a screen of at least 2048 × 1400.",
                        s.scale == i as i32,
                        true,
                    );
                }
                y += 38;
                pen.p.text(Style::Bold, x, y + 2, INK, "Language");
                for (i, l) in Lang::ALL.into_iter().enumerate() {
                    let r = rect(x + 230 + i as i32 * 102, y, 98, 26);
                    let act = with(&|n| n.language = l);
                    pen.button(r, l.name(), act, &format!("opt:lang{i}"), "", s.language == l, true);
                }
                y += 38;
                pen.p.text(Style::Bold, x, y + 2, INK, "Difficulty");
                self.level_row(pen, x + 122, y - 1, 74);
                y += 38;
                pen.p.text(Style::Bold, x, y + 2, INK, "Touchpad and wheel");
                for (i, (k, name, tip)) in [
                    (Swipe::Auto, "Auto", "Two fingers move the view, and a wheel zooms. Some touchpads look like a wheel to the game: then choose Move."),
                    (Swipe::Move, "Move", "Scrolling always moves the view. Hold Ctrl to zoom."),
                    (Swipe::Zoom, "Zoom", "Scrolling always zooms"),
                ]
                .into_iter()
                .enumerate()
                {
                    let at = rect(x + 230 + i as i32 * 68, y, 64, 26);
                    pen.button(at, name, with(&|n| n.swipe = k), &format!("opt:swipe{i}"), tip, s.swipe == k, true);
                }
                y += 38;
                let mut toggle = |t: &str, on: bool, a: Act, key: &str, tip: &str| {
                    pen.p.text(Style::Bold, x, y + 2, INK, t);
                    pen.button(rect(x + 230, y, 80, 26), if on { "Yes" } else { "No" }, a, key, tip, on, true);
                    y += 38;
                };
                toggle("Full screen", s.fullscreen, with(&|n| n.fullscreen = !n.fullscreen), "opt:full", "");
                toggle(
                    "Scroll at the screen's edge",
                    s.edge_scroll,
                    with(&|n| n.edge_scroll = !n.edge_scroll),
                    "opt:edge",
                    "",
                );
                toggle("Save every New Year", s.autosave, with(&|n| n.autosave = !n.autosave), "opt:auto", "");
                pen.button(rect(x, r.y + r.h - 54, 140, 34), "Back", Act::Back, "dialog:back", "", false, true);
            }
            Dialog::Credits => {
                let r = centre(560, 370);
                pen.panel(r, "About");
                pen.p.paragraph(Style::Body, r.x + 32, r.y + 66, r.w - 64, INK, CREDITS);
                pen.button(rect(r.x + 32, r.y + r.h - 54, 140, 34), "Back", Act::Back, "dialog:back", "", false, true);
            }
            Dialog::Won | Dialog::Lost => {
                let Some(w) = &self.world else { return };
                let won = d == Dialog::Won;
                let r = centre(560, if won { 440 } else { 310 });
                pen.panel(r, if won { "The city stands" } else { "Dismissed" });
                let text = if !won && w.city.favour <= 0 {
                    "You have disappointed too many, too often. A messenger has come with a new governor behind him."
                } else if !won {
                    "A year of debt has ended the king's patience. Another will govern here."
                } else {
                    match w.scenario.id.as_str() {
                        "byblos" => {
                            "Smoke rises from the hearths of Gebal again. When the next envoy comes from Egypt, he will find the harbour busy and the price fixed."
                        }
                        "sarepta" => {
                            "The kilns of Sarepta burn day and night, and jars with your potters' marks are drying on every shore from here to the pillars of Melqart."
                        }
                        "arwad" => {
                            "The Assyrian has his silver and his jars, and has gone home. Arwad keeps its walls, its ships and its name."
                        }
                        "kition" => {
                            "Kition sends oil to Tyre and keeps the best for itself. The temple on the old ruins will be used for five hundred years."
                        }
                        "sidon" => {
                            "Water runs through the terraces of Eshmun, and the merchants of the whole sea count out coins with a galley of Sidon on them."
                        }
                        "carthage" => {
                            "The New City has outgrown the oxhide many times over. In years to come Tyre will be glad to call it daughter."
                        }
                        _ => "The city has become all it was meant to be.",
                    }
                };
                let mut y = r.y + 66;
                y += pen.p.paragraph(Style::Body, r.x + 32, y, r.w - 64, INK, text) + 16;
                let years = w.tick / TICKS_PER_YEAR;
                pen.p.text(
                    Style::Bold,
                    r.x + 32,
                    y,
                    FADED,
                    &t!(
                        "People: {people} · Shekels: {money} · Years: {years}",
                        people = w.city.people,
                        money = w.city.money,
                        years
                    ),
                );
                if won {
                    let level = t!("Difficulty: {level}", level = tr(w.city.easiest.label()));
                    pen.p.text(Style::Small, r.x + 32, y + 22, FADED, &level);
                    self.score_lines(pen, w, r.x + 32, y + 46, r.w - 64);
                }
                let by = r.y + r.h - 56;
                if won {
                    pen.button(
                        rect(r.x + 32, by, 200, 36),
                        "Stay a while",
                        Act::PlayOn,
                        "won:stay",
                        "Go on building here",
                        false,
                        true,
                    );
                    pen.button(
                        rect(r.x + r.w - 232, by, 200, 36),
                        if self.voyage { "Sail on" } else { "Main menu" },
                        Act::LeaveCity,
                        "won:leave",
                        "",
                        false,
                        true,
                    );
                } else {
                    pen.button(
                        rect(r.x + 32, by, 200, 36),
                        "Begin again",
                        Act::Brief(w.scenario.id.clone()),
                        "lost:again",
                        "",
                        false,
                        true,
                    );
                    pen.button(
                        rect(r.x + r.w - 232, by, 200, 36),
                        "Leave",
                        Act::LeaveCity,
                        "lost:leave",
                        "",
                        false,
                        true,
                    );
                }
            }
        }
    }
}
