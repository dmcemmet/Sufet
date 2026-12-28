//! The map of the known world.
use super::*;

impl Game {
    /// The known world, with everyone who lives there.
    pub(super) fn map(&self, pen: &mut Pen, w: &World, r: Rect, known: &[usize], chosen: Option<usize>) {
        let defs = &self.defs;
        let o = (r.x + (r.w - MAP.0) / 2, r.y + 6);
        let frame = rect(o.0 - 6, o.1 - 6, MAP.0 + 12, MAP.1 + 12);
        pen.p.frame("inset", frame);
        let voyages = &self.pack.voyages;
        let ours = voyages.of(&w.scenario.id).and_then(|c| voyages.chart(&c.chart));
        let chart = ours.cloned().unwrap_or_default();
        pen.p.image(&chart.map, o.0, o.1, WHITE);
        // Tarshish and Assyria lie beyond the edges; they wait there.
        let on_map = |lon: f32, lat: f32| {
            let (x, y) = campaign::place(&chart, (lon, lat));
            let (x, y) = (x * MAP.0 / campaign::CHART.0, y * MAP.1 / campaign::CHART.1);
            // The whole mark and its flag stay inside the painted border.
            (o.0 + x.clamp(36, MAP.0 - 38), o.1 + y.clamp(42, MAP.1 - 32), x < 0, x > MAP.0)
        };
        let home = voyages.seat(&w.scenario.id).unwrap_or(campaign::SOMEWHERE);
        let (hx, hy, ..) = on_map(home.0, home.1);
        for i in known {
            let p = &defs.partners[*i];
            let (x, y, ..) = on_map(p.at.0 as f32 / 10.0, p.at.1 as f32 / 10.0);
            let route = &w.city.routes[*i];
            if route.open {
                let c = if w.by_sea(p) { [122, 42, 107, 255] } else { [150, 84, 30, 255] };
                pen.route((hx, hy), (x, y), if (x - hx).abs() > 200 { 34.0 } else { 0.0 }, c);
            }
        }
        let mut taken = vec![rect(hx - 12, hy - 14, 24, 28)];
        for i in known {
            let p = &defs.partners[*i];
            let (x, y, ..) = on_map(p.at.0 as f32 / 10.0, p.at.1 as f32 / 10.0);
            pen.p.image(&format!("ornament/nation/{}", p.mark), x - 20, y - 16, WHITE);
            let k = w.relation(*i);
            let flag = match k.stance {
                Stance::Friend => Some("ally"),
                Stance::Vassal if k.revolt => Some("rebel"),
                Stance::Vassal => Some("vassal"),
                Stance::Lord => Some("lord"),
                Stance::Rival => Some("rival"),
                Stance::Distant => None,
            };
            if let Some(flag) = flag {
                pen.p.image(&format!("ornament/stance/{flag}"), x + 8, y - 25, WHITE);
            }
            taken.push(rect(x - 19, y - 14, 38, 28));
        }
        pen.city(hx, hy, "home");
        for i in known {
            let p = &defs.partners[*i];
            let (x, y, west, east) = on_map(p.at.0 as f32 / 10.0, p.at.1 as f32 / 10.0);
            let name = format!("{}{}{}", if west { "‹ " } else { "" }, tr(&p.name), if east { " ›" } else { "" });
            let wide = pen.p.width(Style::Small, &name) + 8;
            // The Levant is crowded: each label takes the first free place around
            // its mark.
            let mid = (x - wide / 2).clamp(o.0, o.0 + MAP.0 - wide);
            let (right, left) = (x + 21, x - 21 - wide);
            let places = [(right, -10), (left, -10), (mid, 15), (mid, -46), (right, 8), (left, 8), (right, -28)];
            let spots = places.map(|(at, dy)| rect(at, y + dy, wide, 20));
            let fits = |l: &&Rect| {
                let inside = l.x >= o.0 && l.x + l.w <= o.0 + MAP.0 && l.y >= o.1 && l.y + l.h <= o.1 + MAP.1;
                inside
                    && !taken.iter().any(|t| t.x < l.x + l.w && l.x < t.x + t.w && t.y < l.y + l.h && l.y < t.y + t.h)
            };
            let label = *spots.iter().find(fits).unwrap_or(&spots[2]);
            taken.push(label);
            let tip = if w.city.routes[*i].open { "This route is open" } else { "No route yet" };
            let key = format!("partner:{}", p.id);
            pen.hit(rect(x - 20, y - 16, 40, 32), Act::Partner(*i), "", tip);
            pen.plate(label, &name, Act::Partner(*i), &key, tip, chosen == Some(*i));
        }
        for c in &w.city.campaigns {
            let p = &defs.partners[c.nation as usize];
            let (x, y, ..) = on_map(p.at.0 as f32 / 10.0, p.at.1 as f32 / 10.0);
            let way = (p.months as u64 * TICKS_PER_MONTH) as f32;
            let left = (c.due.saturating_sub(w.tick) as f32 / way).min(1.0);
            let t = if c.home { left } else { 1.0 - left };
            let at = |a: i32, b: i32| a + ((b - a) as f32 * (0.15 + t * 0.7)) as i32;
            let mark = if w.by_sea(p) { "ornament/march/sea" } else { "ornament/march/land" };
            pen.route((hx, hy), (x, y), 0.0, RED);
            pen.p.image(mark, at(hx, x) - 12, at(hy, y) - 12, WHITE);
        }
    }
}
