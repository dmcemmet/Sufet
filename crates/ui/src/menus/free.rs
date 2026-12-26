//! A city of the player's own choosing.
use super::*;

/// Some other place: a walk through the plans that looks like chance.
pub(super) fn chance(p: Plan) -> Plan {
    let from = p.seed.wrapping_mul(31).wrapping_add(p.size as u32 * 7 + p.land as u32);
    let next = |k: u32| (from ^ k).wrapping_mul(2_654_435_761).rotate_left(13).wrapping_mul(97) >> 8;
    let pick = |k: u32, n: usize| next(k) as usize % n;
    Plan { land: Land::ALL[pick(1, Land::ALL.len())], size: SIZES[pick(2, SIZES.len())].1, seed: 1 + next(3) % 9999 }
}

pub(crate) const SIZES: [(&str, usize); 6] =
    [("Tiny", 48), ("Small", 64), ("Middling", 96), ("Large", 128), ("Vast", 160), ("Boundless", 224)];
pub(super) const PURSES: [(&str, i32); 3] = [("Lean", 3000), ("Enough", 6000), ("Rich", 15000)];
pub(super) fn part<'a>(title: &str, cols: usize, items: Vec<Node<'a>>) -> Node<'a> {
    col(vec![head(title), grid(cols, items).gap(4).grow(1)]).gap(2)
}
impl Game {
    /// Choose the land for a free city.
    pub(crate) fn draw_free(&self, pen: &mut Pen) {
        self.dim(pen, 130);
        let w = self.free.wish;
        let shape = |plan: Plan| Act::Shape(Wish { plan, ..w });
        let one =
            |name: &str, act: Act, key: String, tip: &str, on: bool| button(name, act, key).tip(tip).on(on).tall(32);
        let drawn = self.free.own.is_none();
        let lands = Land::ALL.into_iter().enumerate().map(|(i, land)| {
            let act = shape(Plan { land, ..w.plan });
            one(land.label(), act, format!("land{i}"), land.text(), drawn && w.plan.land == land)
        });
        let sizes = SIZES.into_iter().enumerate().map(|(i, (name, size))| {
            let act = shape(Plan { size, ..w.plan });
            one(name, act, format!("size{i}"), &t!("{size} × {size} tiles", size), drawn && w.plan.size == size)
        });
        let purses = PURSES.into_iter().enumerate().map(|(i, (name, money))| {
            let tip = t!("{n} {n|shekel|shekels}", n = money);
            one(name, Act::Shape(Wish { money, ..w }), format!("purse{i}"), &tip, w.money == money)
        });
        let moods = [
            ("Quiet", false, "They trade, and leave you alone unless you wrong them"),
            ("Lively", true, "They ask for help, and rivals who dislike you come with an army"),
        ];
        let moods = moods.into_iter().enumerate().map(|(i, (name, lively, tip))| {
            one(name, Act::Shape(Wish { lively, ..w }), format!("lively{i}"), tip, w.lively == lively)
        });
        let fears = [
            ("None", false, "You may still call heroes"),
            ("Some", true, "Every few years a beast comes, and only one hero can kill it"),
        ];
        let fears = fears.into_iter().enumerate().map(|(i, (name, beasts, tip))| {
            one(name, Act::Shape(Wish { beasts, ..w }), format!("beasts{i}"), tip, w.beasts == beasts)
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
}
