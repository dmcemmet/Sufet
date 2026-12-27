//! While a city lives on, the numbers on its pages and papers change and nothing else
//! moves: no word, no button, no edge of a paper.
mod common;
use common::*;
use scene::Rect;
use std::collections::BTreeMap;

/// Where everything is that has a name and is there once: words without a number, buttons.
fn places(g: &Game) -> BTreeMap<String, Rect> {
    let words = g.audit.as_ref().unwrap().texts.iter().map(|(r, t)| (t.clone(), *r));
    let words = words.filter(|(t, _)| t.chars().count() > 2 && !t.chars().any(|c| c.is_ascii_digit()));
    let keys = g.hits.iter().filter(|h| !h.key.is_empty()).map(|h| (format!("[{}]", h.key), h.r));
    let mut out: BTreeMap<String, Option<Rect>> = BTreeMap::new();
    for (k, r) in words.chain(keys) {
        out.entry(k).and_modify(|r| *r = None).or_insert(Some(r));
    }
    out.into_iter().filter_map(|(k, r)| Some((k, r?))).collect()
}
/// Let the city live a year and look at it every few days.
fn moved(g: &mut Game, what: &str, months: u64) -> Vec<String> {
    let defs = g.defs.clone();
    let look = |g: &mut Game| {
        g.audit = Some(Default::default());
        g.draw();
        places(g)
    };
    // It may find its size in the first month.
    let mut out = vec![];
    let mut old = look(g);
    for step in 0..months * 4 {
        for _ in 0..TICKS_PER_MONTH / 4 {
            g.world.as_mut().unwrap().step(&defs);
        }
        let new = look(g);
        // Something else may have to be said, and then the paper may grow. Numbers alone do nothing.
        for (k, r) in old.iter().filter(|_| step > 0) {
            if new.get(k).is_some_and(|n| n != r) {
                out.push(format!("{what}: {k} went from {r:?} to {:?}", new[k]));
            }
        }
        old = new;
    }
    out.truncate(3);
    out
}

#[test]
fn numbers_change_and_nothing_moves() {
    let mut wrong = vec![];
    for lang in words::Lang::ALL {
        let mut g = game();
        g.enter(data::demo_town(&g.defs.clone()));
        g.profile.settings.language = lang;
        for page in [Page::Stores, Page::Trade, Page::Treasury, Page::Labour, Page::People, Page::Routes, Page::Gods] {
            g.act(Act::Open(page));
            wrong.extend(moved(&mut g, &format!("{page:?}"), 4));
        }
        g.act(Act::Back);
        let mut kinds: BTreeMap<String, Id> = BTreeMap::new();
        for (id, b) in world(&g).buildings.iter() {
            kinds.entry(g.defs.b(b.def).id.clone()).or_insert(id);
        }
        for (name, id) in kinds {
            g.selected = Some(id);
            wrong.extend(moved(&mut g, &name, 2));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
#[test]
fn a_paper_does_not_shrink_until_it_is_closed() {
    let mut g = game();
    g.enter(data::demo_town(&g.defs.clone()));
    let paper = |g: &mut Game, id| {
        g.selected = id;
        g.audit = Some(Default::default());
        g.draw();
        *g.audit.as_ref().unwrap().papers.last().unwrap()
    };
    let of = |g: &Game, kind: &str| {
        world(g).buildings.iter().find(|(_, b)| g.defs.b(b.def).id == kind).map(|(id, _)| id).unwrap()
    };
    let shed = of(&g, "storehouse");
    let well = of(&g, "fountain");
    let (wide, small) = (paper(&mut g, Some(shed)), paper(&mut g, Some(well)));
    assert!(small.h < wide.h, "each has its own size");
    let full = paper(&mut g, Some(shed));
    assert_eq!(full, wide);
}
