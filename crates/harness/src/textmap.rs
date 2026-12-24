//! The city as text, for quick checks without a picture.
use sim::*;

pub const KINDS: &[&str] = &["city", "terrain", "desirability", "tiers", "water"];

pub fn draw(d: &Defs, w: &World, kind: &str, from: Pos, to: Pos) -> Option<Vec<String>> {
    if !KINDS.contains(&kind) {
        return None;
    }
    let m = &w.map;
    let cell = |p: Pos| -> String {
        let i = m.i(p);
        let ground = match m.terrain[i] {
            Terrain::Deep => '~',
            Terrain::Shallow => '-',
            Terrain::Sand => '.',
            Terrain::Rock => '^',
            _ if m.tree[i] => 'T',
            _ if m.is_clay(i) => 'k',
            Terrain::Fertile => ';',
            _ if m.groundwater[i] => ':',
            _ => ',',
        };
        let b = m.building[i].and_then(|b| w.buildings.get(b));
        match kind {
            "desirability" => return format!("{:>4}", w.desire[i]),
            "water" if w.wells[i] => return "w".into(),
            "tiers" => {
                if let Some(h) = b.and_then(|b| b.house.as_ref()) {
                    return (h.tier + 1).to_string();
                }
            }
            "terrain" => return ground.into(),
            _ => {}
        }
        if m.gate[i] {
            "#".into()
        } else if m.road[i] {
            "=".into()
        } else if let Some(b) = b {
            // Houses are H; everything else shows the first letter of its id.
            if b.house.is_some() { "H".into() } else { d.b(b.def).id[..1].to_string() }
        } else {
            ground.into()
        }
    };
    Some(
        (from.y.max(0)..=to.y.min(m.h - 1))
            .map(|y| (from.x.max(0)..=to.x.min(m.w - 1)).map(|x| cell(pos(x, y))).collect())
            .collect(),
    )
}
