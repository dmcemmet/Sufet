//! What the player builds with: the squares and their shelves.
use super::*;

pub(super) const AVENUE: &str = "Drag along a road to line it with cypresses, lamps and small sphinxes. The street and the houses on it grow more pleasant.";
pub(super) const BRIDGE: &str = "Drag from one shore straight to the other, or click the water where the way over is short. A bridge needs no workers, but ships and boats cannot pass it.";
impl Game {
    /// Sixteen squares: tools and plots, the shelves, and the gatepost. Each has
    /// its picture, what it does, its name, a tip, and whether it is in use.
    pub(super) fn squares(&self, w: &World) -> Vec<(&'static str, Act, &'static str, String, bool)> {
        let tool = |t: &Tool| self.tool.as_ref() == Some(t);
        let house = Tool::Build("house".into());
        let great = Tool::Build("great_house".into());
        let mut cells = vec![
            (
                "kind/road",
                Act::Tool(Tool::Road),
                "tool:road",
                t!("Road, 4 shekels a tile ({key}). Drag to lay it.", key = self.cap("road")),
                tool(&Tool::Road),
            ),
            (
                "kind/clear",
                Act::Tool(Tool::Clear),
                "tool:clear",
                t!("Clear land and buildings ({key})", key = self.cap("clear")),
                tool(&Tool::Clear),
            ),
            (
                "kind/house",
                Act::Tool(house.clone()),
                "tool:house",
                t!("House plot, 15 shekels each ({key}). Drag to mark out several.", key = self.cap("house")),
                tool(&house),
            ),
        ];
        if w.may_build("great_house") {
            cells.push(("kind/great", Act::Tool(great.clone()), "tool:great", "Great house plot, 120 shekels, for the first families. They want a fine quarter, and pottery, oil and linen in the stores.".into(), tool(&great)));
        } else {
            cells.push(("kind/great", Act::Nothing, "", "Great houses are not known in this city.".into(), false));
        }
        let shelves = [
            (Category::Food, "kind/food", "shelf:food"),
            (Category::Water, "kind/water", "shelf:water"),
            (Category::Raw, "kind/raw", "shelf:raw"),
            (Category::Industry, "kind/industry", "shelf:industry"),
            (Category::Storage, "kind/storage", "shelf:storage"),
            (Category::Safety, "kind/safety", "shelf:safety"),
            (Category::Faith, "kind/faith", "shelf:faith"),
            (Category::Culture, "kind/culture", "shelf:culture"),
            (Category::Beauty, "kind/beauty", "shelf:beauty"),
            (Category::Army, "kind/army", "shelf:army"),
            (Category::Works, "kind/works", "shelf:works"),
        ];
        for (c, icon, key) in shelves {
            cells.push(if c == Category::Army && w.fortunes.peace {
                (icon, Act::Nothing, key, crate::realm::PEACE.into(), false)
            } else if !self.stocked(w, c) {
                let tip = t!("{kind}: nothing to build in this mission", kind = tr(c.label()));
                (icon, Act::Nothing, key, tip, false)
            } else {
                (icon, Act::Shelf(c), key, c.label().into(), self.shelf == Some(c))
            });
        }
        cells.push((
            "kind/gate",
            Act::Tool(Tool::Gate),
            "tool:gate",
            t!(
                "Gatepost, 20 shekels ({key}). Patrols turn back here; carts and travellers pass.",
                key = self.cap("gate")
            ),
            tool(&Tool::Gate),
        ));
        cells
    }

    /// Whether the city can build anything of a kind.
    pub(crate) fn stocked(&self, w: &World, c: Category) -> bool {
        c == Category::Beauty
            || c == Category::Storage && w.may_bridge()
            || self.defs.buildings.iter().any(|b| b.category == c && w.usable(b))
    }

    /// What the city can build of a kind. What it cannot is left out.
    pub(super) fn draw_shelf(&self, pen: &mut Pen, w: &World, c: Category, x0: i32) {
        let mut rows = vec![];
        // A fingertip is wider than an arrow.
        let (pad, wide) = if self.fingers() { (11, 310) } else { (4, 264) };
        let one = |icon: &str, name: Node<'static>, under: &str, cost: Node<'static>| {
            let text = col(vec![name, line(Style::Small, FADED, under)]).gap(0).grow(1);
            row(vec![picture(format!("icon/{icon}"), 44, 44), text, cost]).gap(6).pad(7, pad)
        };
        let face = |on: bool| if on { "slot_on" } else { "slot" };
        if c == Category::Beauty {
            let cost = line(Style::Bold, INK, self.defs.rules.avenue_cost.to_string());
            let on = self.tool == Some(Tool::Avenue);
            rows.push(
                one(
                    "avenue",
                    line(Style::Bold, INK, "Avenue"),
                    &t!("Along a road ({key})", key = self.cap("avenue")),
                    cost,
                )
                .face(face(on))
                .press(Act::Tool(Tool::Avenue), "tool:avenue", AVENUE),
            );
        }
        for d in self.defs.buildings.iter().filter(|b| b.category == c && w.usable(b)) {
            let tool = Tool::Build(d.id.clone());
            let on = self.tool.as_ref() == Some(&tool);
            let under = if d.granted {
                t!("{n} earned", n = w.honours())
            } else if d.workers > 0 {
                t!("{n} {n|worker|workers}", n = d.workers)
            } else {
                tr("No workers").into_owned()
            };
            let ink = if w.city.money >= d.cost { INK } else { RED };
            let cost = line(Style::Bold, ink, number(d.cost as i64));
            let name = line(Style::Bold, INK, self.called(w, d));
            let free =
                !d.granted || w.honours() as i64 > w.metric(&self.defs, &format!("count.{}", d.id), None).unwrap_or(0);
            let entry = one(&d.id, name, &under, cost).face(face(on));
            let key = format!("build:{}", d.id);
            rows.push(if free {
                entry.press(Act::Tool(tool), key, &d.text)
            } else {
                entry.press(Act::Nothing, key, &d.text).still()
            });
        }
        if c == Category::Storage && w.may_bridge() {
            let cost = line(Style::Bold, INK, self.defs.rules.bridge_cost.to_string());
            rows.push(
                one("bridge", line(Style::Bold, INK, "Bridge"), "For each tile of water", cost)
                    .face(face(self.tool == Some(Tool::Bridge)))
                    .press(Act::Tool(Tool::Bridge), "tool:bridge", BRIDGE),
            );
        }
        self.drawer(pen, x0, 180, wide, c.label(), col(rows).gap(2));
    }
}
