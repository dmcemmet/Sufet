//! A mission offers what it is about, not all there is: every building in its list has a
//! reason, and whatever a part of it asks for can be had by then.
use sim::{Category, Defs, Good, Kind, World, good_called};
use std::collections::BTreeSet;

/// The most buildings that a part brings after the first.
const HANDFUL: usize = 15;
/// What every town lives on, up to its two-storey houses.
const BASICS: &str = "house well cistern fountain granary storehouse bazaar dock watchpost mason healer shrine stage counting_house garden statue palms clay_pit potter olive_grove oil_press flax_field linen_weaver"; // words: skip
/// Things to enjoy at the end of a mission; it has one of these at most.
const TREATS: [&[&str]; 8] = [
    &["great_house", "luxury_market"],
    &["singers_school", "banquet_hall"],
    &["royal_tomb"],
    &["pillar"],
    &["sphinx"],
    &["lotus_pool"],
    &["pavilion"],
    &["stele"],
];

fn missions() -> impl Iterator<Item = World> {
    let all = crate::scenarios().unwrap().into_iter().filter(|s| s.id != "sandbox");
    all.map(|s| crate::start(&s.id, 1).unwrap())
}
/// The metrics of the goals, and of the steps of all parts.
fn targets(w: &World) -> impl Iterator<Item = &str> {
    let steps = w.story.stages.iter().flat_map(|s| &s.steps).map(|s| s.metric.as_str());
    w.scenario.goals.iter().map(|g| g.metric.as_str()).chain(steps)
}
/// The heroes that must come if the mission is to be won.
fn heroes<'a>(d: &'a Defs, m: &'a str) -> impl Iterator<Item = &'a sim::Hero> {
    let (by_name, by_beast) = (m.strip_prefix("hero."), m.strip_prefix("beast."));
    d.lore.heroes.iter().filter(move |h| Some(h.id.as_str()) == by_name || Some(h.slays.as_str()) == by_beast)
}
/// The goods that somebody or something in this mission wants.
fn wanted(d: &Defs, w: &World) -> BTreeSet<Good> {
    let mut out: BTreeSet<Good> = w.scenario.demands.iter().map(|x| x.good).collect();
    for m in targets(w) {
        out.extend(m.strip_prefix("exported.").or(m.strip_prefix("stored.")).and_then(good_called));
        for want in heroes(d, m).flat_map(|h| &h.wants) {
            out.extend(want.metric.strip_prefix("stored.").and_then(good_called));
        }
        // A workshop to be built must have work.
        if let Some(Kind::Producer { output, .. }) =
            m.strip_prefix("count.").and_then(|b| d.find(b)).map(|b| &d.buildings[b].kind)
        {
            out.insert(output.0);
        }
        // Who has to live by trade may sell timber.
        out.extend((m == "exports").then_some(Good::Cedar));
    }
    // A second entertainment is there for the merchants' houses, which want wool.
    out.extend(w.allows("wrestling_ground").then_some(Good::Cloth));
    for b in d.buildings.iter().filter(|b| w.allows(&b.id)) {
        match &b.kind {
            Kind::Barracks => out.extend([Good::Weapons]),
            Kind::Mint { input, .. } => out.extend([input.0]),
            Kind::Shipyard { needs, .. } => out.extend(needs.iter().map(|n| n.0)),
            Kind::Monument { stages, .. } => out.extend(stages.iter().flat_map(|s| &s.needs).map(|n| n.0)),
            _ => {}
        }
    }
    // Whatever these are made of is wanted as well.
    loop {
        let before = out.len();
        for b in d.buildings.iter().filter(|b| w.allows(&b.id)) {
            if let Kind::Producer { inputs, output, .. } = &b.kind
                && out.contains(&output.0)
            {
                out.extend(inputs.iter().map(|i| i.0));
            }
        }
        if out.len() == before {
            return out;
        }
    }
}

#[test]
fn every_building_in_a_mission_has_a_reason() {
    let d = crate::defs().unwrap();
    let mut bad = vec![];
    for w in missions() {
        let s = &w.scenario;
        let goods = wanted(&d, &w);
        let stands: BTreeSet<&str> = w.buildings.iter().map(|(_, b)| d.b(b.def).id.as_str()).collect();
        let named: BTreeSet<String> = targets(&w)
            .chain(targets(&w).flat_map(|m| heroes(&d, m)).flat_map(|h| &h.wants).map(|g| g.metric.as_str()))
            .filter_map(|m| m.strip_prefix("count.").or(m.strip_prefix("done.")).map(String::from))
            .collect();
        let asks = |m: &str| targets(&w).any(|x| x == m);
        let open = |p| w.map.is_open(p);
        let near = w.map.flood(w.map.land_entry, false, open);
        let land: Vec<_> = (0..w.map.terrain.len()).map(|i| w.map.at(i)).filter(|p| open(*p)).collect();
        let far = land.iter().filter(|p| near.dist(&w.map, **p).is_none()).count();
        let crossing = far * 10 >= land.len() - far || land.iter().any(|p| w.map.is_bridge(*p));
        let war = !s.raids.is_empty() || s.goals.iter().any(|g| g.metric == "vassals");
        for b in d.buildings.iter().filter(|b| w.allows(&b.id)) {
            let id = b.id.as_str();
            let reason = BASICS.split_whitespace().any(|x| x == id)
                || stands.contains(id)
                || named.contains(id)
                || TREATS.iter().any(|t| t.contains(&id))
                || match &b.kind {
                    Kind::Producer { output, .. } => output.0.is_food() || goods.contains(&output.0),
                    Kind::Mint { .. } => asks("minted"),
                    Kind::Shipyard { war: false, .. } => asks("ships") || asks("voyages"),
                    Kind::Ferry => crossing,
                    _ if b.category == Category::Army => war,
                    // Feasts are for a mission about the people's mood.
                    _ if id == "square" || id == "temple" => asks("mood"),
                    _ if id == "wrestling_ground" => s.goals.iter().any(|g| g.metric == "people" && g.want >= 1800),
                    _ if id == "letters_court" => w.allows("scribal_school"),
                    _ => false,
                };
            if !reason {
                bad.push(format!("{}: what is a {id} for?", s.id));
            }
        }
        let treats = TREATS.iter().filter(|t| t.iter().any(|b| w.allows(b) && !named.contains(*b))).count();
        // Great houses are a goal at Dor.
        if treats > 1 + asks("noble") as usize {
            bad.push(format!("{}: {treats} things that it could do without", s.id));
        }
        for c in w.story.stages.iter().filter(|c| c.opens.len() > HANDFUL) {
            bad.push(format!("{}, '{}': {} open at once", s.id, c.name, c.opens.len()));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Whether a good can be bought, or made with the buildings open in a part.
fn to_be_had(d: &Defs, w: &World, open: &dyn Fn(&str) -> bool, g: Good) -> bool {
    let sold = |i: usize| w.knows(d, i) && d.partners[i].sells.iter().any(|o| o.good == g);
    (0..d.partners.len()).any(sold)
        || d.buildings.iter().any(|b| match &b.kind {
            Kind::Producer { output, inputs, .. } => {
                output.0 == g && open(&b.id) && w.can_have(d, g) && inputs.iter().all(|i| to_be_had(d, w, open, i.0))
            }
            _ => false,
        })
}

#[test]
fn a_part_asks_only_for_what_can_be_had_by_then() {
    let d = crate::defs().unwrap();
    let mut bad = vec![];
    for w in missions() {
        let last = w.story.stages.len() - 1;
        for (i, part) in w.story.stages.iter().enumerate() {
            let later: BTreeSet<&str> =
                w.story.stages[i + 1..].iter().flat_map(|s| &s.opens).map(String::as_str).collect();
            let open = |b: &str| w.allows(b) && !later.contains(b);
            let mut say = |what: &str| bad.push(format!("{}, '{}': {what}", w.scenario.id, part.name));
            let goals = w.scenario.goals.iter().filter(|_| i == last).map(|g| g.metric.as_str());
            for m in part.steps.iter().map(|s| s.metric.as_str()).chain(goals) {
                let wants = heroes(&d, m).flat_map(|h| &h.wants).map(|g| g.metric.as_str());
                for m in std::iter::once(m).chain(wants) {
                    let built = m.strip_prefix("count.").or(m.strip_prefix("done.")).or(match m {
                        "ships" | "voyages" => Some("shipyard"),
                        "soldiers" => Some("barracks"),
                        "minted" => Some("mint"),
                        "noble" => Some("great_house"),
                        _ => None,
                    });
                    if built.is_some_and(|b| !open(b)) {
                        say(&format!("no {} for {m}", built.unwrap()));
                    }
                    let needs: Vec<Good> = match built.and_then(|b| d.find(b)).map(|b| &d.buildings[b].kind) {
                        Some(Kind::Shipyard { needs, .. }) => needs.iter().map(|n| n.0).collect(),
                        Some(Kind::Mint { input, .. }) => vec![input.0],
                        Some(Kind::Producer { inputs, .. }) => inputs.iter().map(|n| n.0).collect(),
                        Some(Kind::Monument { stages, .. }) if m.starts_with("done.") => {
                            stages.iter().flat_map(|s| &s.needs).map(|n| n.0).collect()
                        }
                        _ => m.strip_prefix("stored.").and_then(good_called).into_iter().collect(),
                    };
                    for g in needs.into_iter().filter(|g| !to_be_had(&d, &w, &open, *g)) {
                        say(&format!("no {} for {m}", g.label()));
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
