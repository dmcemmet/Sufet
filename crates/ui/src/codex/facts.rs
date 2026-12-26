//! The numbers of one building, as the rules have them at the moment.
use crate::*;
use scene::*;
use sim::*;
use words::{t, tr};

fn ground(s: Site) -> &'static str {
    match s {
        Site::Land => "Any dry ground",
        Site::Fertile => "Fertile land",
        Site::Groundwater => "Damp ground",
        Site::Shore => "The shore",
        Site::Rock => "Bare rock",
        Site::Copper => "Rock with copper",
        Site::Iron => "Rock with iron",
        Site::Silver => "Rock with silver",
        Site::Trees => "Four trees near",
        Site::Clay => "Clay",
    }
}

/// Several goods, each with its amount.
fn list(goods: &[(Good, i32)]) -> String {
    let one = |(g, n): &(Good, i32)| t!("{n} {good:low}", n = g.amount(*n), good = g.label());
    goods.iter().map(one).collect::<Vec<_>>().join(", ")
}

/// What a building costs, needs and gives.
pub(super) fn table_of<'a>(defs: &Defs, d: &BuildingDef) -> Node<'a> {
    let mut rows: Vec<(&str, String)> = vec![("Size", t!("{n} × {n} tiles", n = d.size as i32))];
    if !d.granted {
        rows.push(("Price", t!("{n} {n|shekel|shekels}", n = d.cost)));
    }
    if d.workers > 0 {
        rows.push(("Workers", d.workers.to_string()));
    }
    rows.push(("Ground", tr(ground(d.site)).into_owned()));
    let tiles = |n: i32| t!("{n} {n|tile|tiles}", n);
    match &d.kind {
        Kind::House => {
            let most = defs.tiers.iter().filter(|t| t.elite == d.elite).map(|t| t.people).max().unwrap_or(0);
            rows.push(("People, at most", most.to_string()));
        }
        Kind::Well { radius } | Kind::Shrine { radius } => rows.push(("Serves houses within", tiles(*radius))),
        Kind::Cistern { capacity, area, .. } => {
            rows.push(("Holds", t!("{n} jars", n = words::number(*capacity as i64))));
            if *area > 0 {
                rows.push(("Collects rain within", tiles(*area)));
            }
        }
        Kind::Fountain { reach, range } => {
            rows.push(("Draws on a cistern within", tiles(*reach)));
            rows.push(("Length of a round", tiles(*range as i32)));
        }
        Kind::Service { range, .. }
        | Kind::Watch { range }
        | Kind::Mason { range }
        | Kind::Tax { range }
        | Kind::Bazaar { range, .. }
        | Kind::Temple { range, .. } => rows.push(("Length of a round", tiles(*range as i32))),
        Kind::Producer { inputs, output, harvest, .. } => {
            if !inputs.is_empty() {
                rows.push(("Uses in a year", list(inputs)));
            }
            rows.push(("Makes in a year", list(&[*output])));
            rows.extend(harvest.map(|m| ("Harvest", tr(MONTHS[m as usize]).into_owned())));
        }
        Kind::Mint { input: (good, n), pays } => {
            rows.push(("Uses in a year", list(&[(*good, *n)])));
            rows.push(("Makes in a year", t!("{n} {n|shekel|shekels}", n = n * pays / LOAD)));
        }
        Kind::Store { food: true, capacity } => {
            rows.push(("Holds", t!("{n} measures", n = words::number(*capacity as i64))))
        }
        Kind::Store { capacity, .. } | Kind::Dock { capacity } => {
            rows.push(("Holds", t!("{n} {n|load|loads}", n = capacity / LOAD)))
        }
        Kind::Shipyard { needs, days, .. } => {
            rows.push(("For one ship", list(needs)));
            rows.push(("Time for one ship", t!("{n} {n|day|days}", n = days)));
        }
        Kind::Monument { stages, .. } => {
            let mut needs: Vec<(Good, i32)> = vec![];
            for (good, n) in stages.iter().flat_map(|s| &s.needs) {
                match needs.iter_mut().find(|m| m.0 == *good) {
                    Some(m) => m.1 += n,
                    None => needs.push((*good, *n)),
                }
            }
            rows.push(("Stages", stages.len().to_string()));
            rows.extend(needs.iter().map(|m| (m.0.label(), t!("{n} {n|load|loads}", n = m.1 / LOAD))));
            rows.push(("Work in all", t!("{n} {n|day|days}", n = stages.iter().map(|s| s.days).sum::<i32>())));
        }
        Kind::Tower { range } => rows.push(("Shoots as far as", tiles(*range))),
        Kind::School { .. } | Kind::Decor | Kind::Ferry | Kind::Square | Kind::Barracks | Kind::Hall | Kind::Wall => {}
    }
    if d.desirability.0 != 0 {
        let (v, _, r) = d.desirability;
        let v = if v > 0 { format!("+{v}") } else { format!("−{}", -v) };
        rows.push(("Desirability nearby", t!("{v}, within {n} {n|tile|tiles}", v, n = r)));
    }
    let risk = |n: i32| {
        tr(match n {
            1..=3 => "Small",
            4..=6 => "Middling",
            _ => "Great",
        })
    };
    if d.fire > 0 {
        rows.push(("Danger of fire", risk(d.fire).into_owned()));
    }
    if d.stench > 0 {
        rows.push(("Stench", risk(d.stench).into_owned()));
    }
    let one = |(name, value): (&str, String)| {
        row(vec![line(Style::Small, FADED, name), spring(), words(Style::Small, INK, value).right()]).gap(8)
    };
    table(rows.into_iter().map(one).collect()).striped()
}
