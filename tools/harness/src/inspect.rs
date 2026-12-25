//! A doctor's report on a city: what its houses wait for and what stops its
//! workplaces, counted by kind.
use sim::*;
use std::collections::BTreeMap;
use std::fmt::Write;

fn most(m: BTreeMap<String, usize>) -> String {
    let mut v: Vec<_> = m.into_iter().collect();
    v.sort_by_key(|(k, n)| (std::cmp::Reverse(*n), k.clone()));
    v.iter().map(|(k, n)| format!("{k} {n}")).collect::<Vec<_>>().join(", ")
}

pub fn report(w: &World, defs: &Defs) -> String {
    let (mut tiers, mut lack, mut next) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
    let mut trouble: BTreeMap<&str, (usize, BTreeMap<String, usize>)> = BTreeMap::new();
    for (id, b) in w.buildings.iter() {
        if let Some(h) = b.house.as_ref() {
            let name = if h.people == 0 { "empty plot".into() } else { defs.tiers[h.tier as usize].name.clone() };
            *tiers.entry(name).or_default() += 1;
            for n in w.lacks(defs, b, h.tier as usize) {
                *lack.entry(format!("{n:?}")).or_default() += 1;
            }
            for n in defs.next_tier(h.tier).map(|t| w.lacks(defs, b, t as usize)).unwrap_or_default() {
                *next.entry(format!("{n:?}")).or_default() += 1;
            }
            continue;
        }
        let e = trouble.entry(&defs.b(b.def).id).or_default();
        e.0 += 1;
        for r in w.explain(defs, id).iter().filter(|r| r.is_problem()) {
            *e.1.entry(r.text()).or_default() += 1;
        }
    }
    let c = &w.city;
    let stock = Good::ALL.iter().map(|g| (format!("{g:?}"), w.stored(defs, *g) as usize)).filter(|g| g.1 > 0);
    let mut out = String::new();
    let _ = writeln!(
        out,
        "{} people, {} shekels, mood {}, {} posts for {} hands",
        c.people, c.money, c.mood, c.jobs, c.workforce
    );
    let _ = writeln!(out, "houses: {}", most(tiers));
    let _ = writeln!(out, "go without: {}", most(lack));
    let _ = writeln!(out, "need to improve: {}", most(next));
    let _ = writeln!(out, "in store: {}", most(stock.collect()));
    let army = |f: fn(&Company) -> bool| c.companies.iter().filter(|c| f(c)).map(|c| c.men).sum::<i32>();
    let _ = writeln!(
        out,
        "army: {} companies, {} men, {} of them spearmen; taken {} times",
        c.companies.len(),
        army(|_| true),
        army(|c| c.troop == Troop::Spearmen),
        c.relations.iter().map(|r| r.beaten as i32).sum::<i32>()
    );
    for (kind, (n, why)) in trouble.into_iter().filter(|t| !t.1.1.is_empty()) {
        let _ = writeln!(out, "{n} {kind}: {}", most(why));
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_report_names_what_is_wrong() {
        let mut s = crate::Session::new("sandbox", 1).unwrap();
        let d = s.defs.buildings.iter().find(|d| d.id == "potter").unwrap().clone();
        let at = (0..s.world.map.terrain.len()).map(|i| s.world.map.at(i)).find(|p| s.world.can_place(&d, *p).is_ok());
        s.command(sim::Command::Build { kind: "potter".into(), at: at.unwrap() }).unwrap();
        let text = super::report(&s.world, &s.defs);
        assert!(text.contains("1 potter: ") && text.contains("0 people"), "{text}");
    }
}
