//! Prices abroad: no work is wasted, and nobody grows rich by sailing in circles.
mod common;
use common::*;
use sim::*;

/// What partners usually pay for a load, or None if nobody buys it.
fn worth(d: &Defs, good: Good) -> Option<i32> {
    let mut p: Vec<i32> = d.partners.iter().flat_map(|p| &p.buys).filter(|o| o.good == good).map(|o| o.price).collect();
    p.sort_unstable();
    p.get(p.len() / 2).copied()
}
type Maker<'a> = (i32, &'a [(Good, i32)], i32);
/// Who makes a good: workers, inputs and output of a year.
fn maker(d: &Defs, good: Good) -> Option<Maker<'_>> {
    d.buildings.iter().find_map(|b| match &b.kind {
        Kind::Producer { inputs, output, .. } if output.0 == good => Some((b.workers, &inputs[..], output.1)),
        _ => None,
    })
}
/// Workers for a hundred loads a year, those at the raw goods included, and what must be bought.
fn chain(d: &Defs, good: Good) -> (i32, i32) {
    let Some((workers, inputs, out)) = maker(d, good) else {
        let ask = d.partners.iter().flat_map(|p| &p.sells).filter(|o| o.good == good).map(|o| o.price).min();
        return (0, 100 * ask.unwrap());
    };
    let mut sum = (workers * 100 * LOAD / out, 0);
    for (g, n) in inputs {
        let c = chain(d, *g);
        sum = (sum.0 + c.0 * n / out, sum.1 + c.1 * n / out);
    }
    sum
}

#[test]
fn every_ware_pays_for_the_work_in_it() {
    let (d, _) = plain();
    let wares = Good::ALL.iter().copied().filter(|g| maker(&d, *g).is_some_and(|m| !m.1.is_empty()));
    let mut seen = 0;
    for g in wares {
        let (workers, bought) = chain(&d, g);
        let each = (100 * worth(&d, g).unwrap() - bought) / workers;
        assert!((60..=125).contains(&each), "{g:?}: {each} shekels a worker");
        seen += 1;
    }
    assert!(seen >= 9, "{seen}");
}
#[test]
fn a_workshop_earns_more_than_its_raw_goods_would() {
    let (d, _) = plain();
    for g in Good::ALL.iter().copied() {
        let Some((workers, inputs, out)) = maker(&d, g).filter(|m| !m.1.is_empty()) else { continue };
        let raw: i32 = inputs.iter().map(|(i, n)| worth(&d, *i).unwrap_or(0) * n / LOAD).sum();
        let added = (worth(&d, g).unwrap() * out / LOAD - raw) / workers;
        assert!(added >= 60, "{g:?} adds {added} shekels a worker");
    }
}
#[test]
fn nobody_buys_his_own_wares_back_at_a_loss() {
    let (d, mut w) = plain();
    let mut both = 0;
    for (i, p) in d.partners.iter().enumerate() {
        for sells in &p.sells {
            let Some(buys) = p.buys.iter().find(|o| o.good == sells.good) else { continue };
            both += 1;
            for (regard, own) in [(0, false), (50, true), (100, false), (100, true)] {
                w.city.relations[i].regard = regard;
                let (pays, asks) = (w.price(&d, i, buys, true, own), w.price(&d, i, sells, false, own));
                assert!(pays <= asks, "{} {:?}: pays {pays}, asks {asks}", p.id, sells.good);
            }
        }
    }
    assert!(both > 0);
}
