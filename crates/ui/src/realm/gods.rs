//! The page of the gods.
use super::*;

impl Game {
    pub(crate) fn page_gods<'a>(&self, w: &World) -> Node<'a> {
        let square = w.square(&self.defs).is_some();
        let mut rites: Vec<Node> = vec![];
        for s in Scale::ALL {
            let tip = match s {
                Scale::Common => "Held at once. It needs a temple and nothing more.",
                Scale::Great => "Two months of preparation, and a procession to the festival square.",
                Scale::Grand => {
                    "Three months of preparation, food and lamps for everyone, and a name that is heard abroad."
                }
            };
            let key = format!("rite:{s:?}").to_lowercase();
            rites.push(button(s.label(), Act::Rite(*s), key).tip(tip).on(self.rite == *s));
        }
        let needs = loads_of(&w.feast_goods(self.rite)).join(", ");
        let (need, bad) = if self.rite != Scale::Common && !square {
            (tr("Needs a festival square.").into_owned(), true)
        } else if !needs.is_empty() {
            (t!("Goods needed: {list}", list = needs), false)
        } else {
            (String::new(), false)
        };
        let mut parts = vec![
            words(
                Style::Small,
                FADED,
                "A temple serves four hundred people. A god who is honoured well enough gives the city a blessing; a god without a temple takes no interest, and no offence.",
            ),
            row(vec![grid(3, rites), words(Style::Small, if bad { RED } else { FADED }, need)]).tall(32).gap(14),
        ];
        let mut gods = vec![];
        for g in God::ALL {
            let i = g.i();
            let (d, goal, blessed) = (w.city.devotion[i], w.devotion_goal(&self.defs, *g), w.blessed(*g));
            let state = if goal == 0 {
                "has no temple here"
            } else if blessed {
                "blesses the city"
            } else if goal >= BLESSING {
                "is growing fond of the city"
            } else {
                "wants another temple"
            };
            let ready = goal > 0
                && w.tick >= w.city.feast_after
                && w.city.festival.is_none()
                && (self.rite == Scale::Common || square);
            let cost = t!("Feast, {n} {n|shekel|shekels}", n = w.feast_cost(self.rite));
            let feast = button(
                cost,
                Act::Do(Command::Feast { god: *g, scale: self.rite }),
                format!("feast:{g:?}").to_lowercase(),
            )
            .tip("Pleases the god at once, and the people for a season. Twice a year at most.")
            .able(ready);
            let stele = picture(format!("ornament/{}", ["melqart", "astarte", "eshmun", "baal"][i]), 108, 138);
            let about = vec![
                row(vec![spring(), stele, spring()]),
                words(Style::Head, INK, g.label()).mid(),
                words(Style::Small, if blessed { GREEN } else { FADED }, state).mid(),
                bar(d, if blessed { FULL } else { [150, 80, 140, 255] }).goal(BLESSING),
                feast,
                words(Style::Body, INK, g.gift()),
            ];
            gods.push(col(about).gap(6).pad(12, 12).grow(1).face(if blessed { "slot_on" } else { "slot" }));
        }
        parts.push(grid(4, gods).gap(8));
        if let Some(f) = w.city.festival {
            let n = f.due.saturating_sub(w.tick).div_ceil(TICKS_PER_DAY);
            let god = f.god.label();
            let text = t!("The city is getting ready for the festival of {god}: {n} {n|day|days}.", god, n);
            parts.push(words(Style::Bold, INK, text));
        } else if w.tick < w.city.feast_until {
            parts.push(words(Style::Bold, GREEN, "The city is still talking of the feast."));
        }
        col(parts).gap(8)
    }
}
