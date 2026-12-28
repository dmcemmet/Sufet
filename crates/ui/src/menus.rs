//! The main menu, the campaign chart, briefings and dialogs.
use crate::advisors::*;
use crate::campaign::*;
use crate::save::Settings;
use crate::*;
use data::mapgen::{Land, Plan};
use scene::*;
use sim::{TICKS_PER_YEAR, World};
use words::{Lang, t, tr};
mod dialogs;
mod free;
mod options;
mod voyages;
pub(crate) use free::SIZES;
pub(crate) use options::{store_key, trade_key};

const CREDITS: &str = "SUFET is a city builder in the spirit of the great ones of the nineties, set among the Phoenicians, who left the world its alphabet and very few books.\n\nEvery picture, sound and tune is made by the programs in the source tree. The lettering is Cinzel, by Natanael Gama, Metamorphous, by James Grieshaber, and Gabriela, by Eduardo Tunni.\n\nFree software under the MIT licence.";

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

    pub(crate) fn whole(&self) -> Rect {
        let (w, h) = self.units();
        rect(0, 0, w, h - self.skirt())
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
}
