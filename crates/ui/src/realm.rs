//! Pages about the world beyond the houses: trade, routes, the gods and the army.
use crate::advisors::*;
use crate::*;
use scene::*;
use sim::*;
use words::{t, tr};
mod affairs;
mod army;
mod gods;
mod map;
mod trade;

/// Size of the world map on its page, in interface units.
const MAP: (i32, i32) = (700, 350);
pub(crate) const PEACE: &str = "This city lives in peace. It keeps no soldiers, and nobody will attack it.";

impl Game {
    pub(crate) fn page_routes<'a>(&'a self, w: &'a World) -> Node<'a> {
        let known: Vec<usize> = (0..self.defs.partners.len()).filter(|i| w.knows(&self.defs, *i)).collect();
        let chosen = known.iter().copied().find(|i| *i == self.partner).or(known.first().copied());
        let map = paint(MAP.0 + 12, MAP.1 + 12, move |pen, r| self.map(pen, w, r, &known, chosen));
        let Some(i) = chosen else { return map };
        // Who they are lies under the map, and what can be done beside it.
        let left = col(vec![map, self.nation(w, i)]).gap(8).wide(MAP.0 + 12);
        row(vec![left, self.dealings(w, i).grow(1)]).gap(16).top().whole()
    }

    /// Who a nation is and what it thinks of the city.
    fn nation<'a>(&self, w: &World, i: usize) -> Node<'a> {
        let (p, k) = (&self.defs.partners[i], w.relation(i));
        let mut top = vec![line(Style::Head, INK, &p.name)];
        for (n, pip, tip) in [
            (p.wealth, "ornament/pip/coin", "How rich they are"),
            ((w.might(&self.defs, i) + 29) / 30, "ornament/pip/shield", "How strong their army is"),
        ] {
            let pips = (0..n.min(6)).map(|_| picture(pip, 14, 14)).collect();
            top.push(row(pips).gap(0).tip(tip));
        }
        let (state, colour) = match k.stance {
            Stance::Friend if w.is_colony(i) => ("A city of your own founding, and a friend", GREEN),
            Stance::Friend => ("A friend of the city", GREEN),
            Stance::Rival => ("A rival. They send no merchants.", RED),
            Stance::Vassal if k.revolt && w.is_colony(i) => ("Our colony no longer. Gifts might win it back.", RED),
            Stance::Vassal if w.is_colony(i) => ("Our colony. Forget it, and it will forget us.", GREEN),
            Stance::Vassal if k.revolt => ("In revolt against us", RED),
            Stance::Vassal => ("Our vassal. Pays tribute each year.", GREEN),
            Stance::Lord => ("Our overlord. Expects tribute each year.", RED),
            Stance::Distant => ("Too far away for anything but trade", FADED),
        };
        top.extend([spring(), line(Style::Bold, colour, state)]);
        let mut parts = vec![row(top)];
        if k.stance != Stance::Distant {
            let esteem = Esteem::of(k.regard);
            let ink = if esteem < Esteem::Even { RED } else { INK };
            let tip = "What they think of the city. Gifts and kept promises raise it.";
            parts.push(
                row(vec![
                    line(Style::Small, FADED, "Regard"),
                    bar(k.regard, if esteem < Esteem::Even { LOW } else { FULL }).tall(11),
                    line(Style::Bold, INK, k.regard.to_string()),
                    line(Style::Small, ink, esteem.label()),
                ])
                .tip(tip),
            );
        }
        parts.push(words(Style::Small, INK, &p.text));
        let (price, loads) = w.terms(i);
        if price != 0 {
            let (by, more) = (price.abs(), (loads - 100).abs());
            parts.push(if price > 0 {
                let text = t!("They like us: prices are {by}% better for us, and they trade {more}% more.", by, more);
                words(Style::Small, GREEN, text)
            } else {
                let text =
                    t!("They do not like us: prices are {by}% worse for us, and they trade {more}% less.", by, more);
                words(Style::Small, RED, text)
            });
        }
        col(parts).gap(5)
    }
}
