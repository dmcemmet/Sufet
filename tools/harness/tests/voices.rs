//! What people say when they are asked: always something, and always true.
use sim::*;

/// What a kind may say about a topic: its own lines, or those of the town.
fn lines(defs: &Defs, kind: WalkerKind, on: Topic) -> Vec<&String> {
    let own: Vec<_> =
        defs.voices.iter().filter(|v| v.on == on && v.who.contains(&kind)).flat_map(|v| &v.lines).collect();
    if own.is_empty() && kind.is_townsman() {
        return defs.voices.iter().filter(|v| v.on == on && v.who.is_empty()).flat_map(|v| &v.lines).collect();
    }
    own
}

/// A town with people in the streets, and one of them, turned into each kind.
fn town() -> (Defs, World, Id) {
    let defs = data::defs().unwrap();
    let w = data::demo_town(&defs);
    let id = w.walkers.iter().find(|(_, x)| x.kind.is_townsman()).expect("somebody is out").0;
    (defs, w, id)
}

/// Everything that a walker of this kind says over many months.
fn said(defs: &Defs, w: &mut World, id: Id, kind: WalkerKind, job: Job) -> std::collections::BTreeSet<String> {
    let mut x = w.walkers.get(id).unwrap().clone();
    (x.kind, x.job, x.cargo) = (kind, job, None);
    let start = w.tick;
    let all = (0..200)
        .map(|m| {
            w.tick = start + m * TICKS_PER_DAY * DAYS_PER_MONTH;
            w.walker_line(defs, &x)
        })
        .collect();
    w.tick = start;
    all
}

#[test]
fn everyone_has_several_things_to_say() {
    let (defs, mut w, id) = town();
    let job = w.walkers.get(id).unwrap().job.clone();
    // Heroes have words of their own, in `heroes.ron`, and beasts have none.
    assert!(defs.lore.heroes.iter().all(|h| h.lines.len() >= 2));
    for kind in WalkerKind::ALL.iter().filter(|k| !matches!(k, WalkerKind::Hero | WalkerKind::Beast)) {
        let all = said(&defs, &mut w, id, *kind, job.clone());
        assert!(all.len() >= 2 && !all.contains(""), "{kind:?} says only {all:?}");
    }
    for kind in WalkerKind::ALL.iter().filter(|k| k.is_townsman()) {
        for mood in [Topic::Glad, Topic::Fair, Topic::Sour] {
            assert!(lines(&defs, *kind, mood).len() >= 2, "{kind:?} is {mood:?} and has nothing to say");
        }
    }
}

#[test]
fn every_trouble_is_spoken_of_when_it_is_there_and_only_then() {
    let (defs, mut w, id) = town();
    let mut x = w.walkers.get(id).unwrap().clone();
    (x.kind, x.cargo) = (WalkerKind::Citizen, None);
    let houses: Vec<Id> = w.buildings.iter().filter(|(_, b)| b.house.is_some()).map(|b| b.0).collect();
    let all_houses = |w: &mut World, f: &dyn Fn(&mut House)| {
        houses.iter().for_each(|h| f(w.buildings.get_mut(*h).unwrap().house.as_mut().unwrap()));
    };
    // Somebody standing at a house that is lived in.
    let (_, b) = w.buildings.iter().find(|(_, b)| b.house.as_ref().is_some_and(|h| h.people > 0)).unwrap();
    x.tile = b.at;
    all_houses(&mut w, &|h| (h.hungry, h.sickness, h.crime, h.mood) = (false, 0, 0, 80));
    w.city.threats.clear();
    w.city.causes = [0; MoodCause::N];
    (w.city.fighting, w.city.tax_rate, w.city.money) = (false, 8, 500);
    let has = |w: &World, on: Topic| w.topics(&defs, &x).iter().any(|t| t.0 == on);
    let quiet = [Topic::Hunger, Topic::Sick, Topic::Thieves, Topic::Taxes, Topic::Wages, Topic::Debt, Topic::Raid];
    assert!(quiet.iter().all(|t| !has(&w, *t)), "{:?}", w.topics(&defs, &x));
    assert!(has(&w, Topic::Glad) && !has(&w, Topic::Sour));

    all_houses(&mut w, &|h| (h.hungry, h.sickness, h.crime, h.mood) = (true, 900, 900, -60));
    w.city.causes[MoodCause::Wages.i()] = -20;
    (w.city.fighting, w.city.tax_rate, w.city.money) = (true, 20, -500);
    assert!(quiet.iter().all(|t| has(&w, *t)), "{:?}", w.topics(&defs, &x));
    assert!(has(&w, Topic::Sour) && !has(&w, Topic::Glad));
}

/// The lines in the file, in both languages: nothing twice, and no value that
/// nobody can fill in.
#[test]
fn the_lines_are_well_formed() {
    let defs = data::defs().unwrap();
    let mut seen = std::collections::HashSet::new();
    for v in &defs.voices {
        assert!(!v.lines.is_empty(), "{:?} {:?} has no lines", v.who, v.on);
        for l in &v.lines {
            assert!(seen.insert(l), "twice: {l}");
            assert!(!l.contains('{') || v.on == Topic::Laden, "{l} needs a load");
        }
    }
}

/// To ask somebody must not change what happens in the city.
#[test]
fn a_question_changes_nothing_and_the_answer_stays() {
    let (defs, w, id) = town();
    let before = w.hash();
    let x = w.walkers.get(id).unwrap();
    assert_eq!(w.walker_line(&defs, x), w.walker_line(&defs, x));
    assert_eq!(w.hash(), before);
}
