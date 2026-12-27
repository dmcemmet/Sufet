//! What the city has laid by.
use super::*;

/// Some loads of each of these goods, as in "4 olive oil".
pub(crate) fn loads_of(goods: &[(Good, i32)]) -> Vec<String> {
    goods.iter().map(|(g, n)| heap(*g, n * LOAD)).collect()
}

/// An amount of a good for the middle of a sentence.
pub(crate) fn heap(g: Good, units: i32) -> String {
    format!("{} {}", g.amount(units), words::low(&tr(g.label())))
}

impl Game {
    pub(super) fn page_stores<'a>(&self, w: &World) -> Node<'a> {
        let c = &w.city;
        let years = (w.tick / TICKS_PER_DAY) as i64;
        let year = |g: Good, n: i32| g.count((n as i64 * DAYS_PER_YEAR as i64 / years.max(1)) as i32);
        let top = |t: &str| line(Style::Small, FADED, t).right().grow(1);
        let titles = ["In store", "Made a year", "Used a year", "Sold", "Bought"];
        let mut rows = vec![row([vec![space(0, 0)], titles.map(top).into()].into_iter().flatten().collect())];
        // Goods the city has never seen are left out.
        let seen = |g: &&Good| {
            let i = g.i();
            w.stored(&self.defs, **g) + c.made[i] + c.used[i] + c.imported[i] + c.exported[i] > 0
        };
        for g in Good::ALL.iter().filter(seen) {
            let i = g.i();
            let v = [
                g.count(w.stored(&self.defs, *g)),
                year(*g, c.made[i]),
                year(*g, c.used[i]),
                g.count(c.exported[i]),
                g.count(c.imported[i]),
            ];
            let mut cells = vec![line(Style::Body, INK, g.label()).wide(130)];
            cells.extend(v.map(|v| figure(Style::Body, INK, v)));
            rows.push(row(cells));
        }
        if rows.len() == 1 {
            rows.push(line(Style::Body, FADED, "Nothing has been made or stored yet."));
        }
        let food: i32 = Good::ALL.iter().filter(|g| g.is_food()).map(|g| w.stored(&self.defs, *g)).sum();
        let eaters: i32 = w
            .buildings
            .iter()
            .filter_map(|(_, b)| b.house.as_ref())
            .filter(|h| self.defs.tiers[h.tier as usize].foods > 0)
            .map(|h| h.people)
            .sum();
        let months = food * 12 / (eaters * self.defs.rules.food_use).max(1);
        let text = if eaters == 0 {
            tr("Nobody here depends on the bazaar for food yet.").into_owned()
        } else {
            t!("The granaries hold food for {n} {n|month|months}.", n = months)
        };
        let mut stores = vec![];
        // The granaries first, then the storehouses.
        let of = |wanted: bool| {
            w.buildings.iter().filter_map(move |(_, b)| match self.defs.b(b.def).kind {
                Kind::Store { food, capacity } if food == wanted => Some((b, food, capacity)),
                _ => None,
            })
        };
        for (b, food, capacity) in of(true).chain(of(false)) {
            let d = self.defs.b(b.def);
            let (full, all) = shelves(b, food, capacity);
            let held = Good::ALL.iter().filter(|g| b.stock[g.i()] > 0);
            let held: Vec<String> = held.map(|g| format!("{} {}", tr(g.label()), g.count(b.stock[g.i()]))).collect();
            let cells = vec![
                line(Style::Body, INK, &d.name),
                bar(full * 100 / all, if full >= all { LOW } else { PART }).tall(14).wide(140).grow(0),
                line(Style::Small, INK, words::progress(full as i64, all as i64)).wide(76).right(),
                // Two lines for each, whether it needs them now or not.
                row(vec![words(Style::Small, FADED, held.join(", "))]).tall(2 * Style::Small.line()).grow(1),
            ];
            stores.push(row(cells).pad(0, 2).press(Act::Center(b.at), at_key("store", b.at), "Click to look there"));
        }
        let short = eaters > 0 && months < 3;
        col(vec![table(rows).striped(), words(Style::Bold, if short { RED } else { INK }, text), table(stores)]).gap(8)
    }
}
