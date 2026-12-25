//! What the city sounds like, without a sound card.
use sim::*;
use std::collections::BTreeSet;
use std::sync::{Arc, LazyLock};
use ui::*;

static ART: LazyLock<Arc<scene::Assets>> = LazyLock::new(|| Arc::new(scene::Assets::load()));

/// The demonstration town with everybody at work, seen from the middle.
fn town() -> Game {
    let mut g = Game::new(ART.clone(), Box::new(proof::Memory::default())).unwrap();
    g.input(Input::Resize(1600, 900));
    g.weather = false;
    let mut w = data::demo_town(&g.defs);
    for _ in 0..10 * TICKS_PER_DAY {
        w.step(&g.defs);
    }
    w.events.clear();
    g.enter(w);
    g.cam = scene::Camera::at(pos(37, 38), 1);
    g
}
fn listen(g: &mut Game, seconds: usize) -> Vec<Heard> {
    g.heard.clear();
    (0..seconds * 20).for_each(|_| g.update(0.05));
    std::mem::take(&mut g.heard)
}

#[test]
fn a_working_town_is_heard_in_all_its_variety_and_never_drowns_itself() {
    let mut g = town();
    let all = listen(&mut g, 60);
    let kinds: BTreeSet<Noise> = all.iter().map(|h| h.noise).collect();
    assert!(kinds.len() >= 8, "only {kinds:?}");
    assert!((30..=190).contains(&all.len()), "{} sounds in a minute", all.len());
    for h in &all {
        assert!((0.0..=1.0).contains(&h.gain) && h.pan.abs() <= 1.0 && (0.9..1.1).contains(&h.rate), "{h:?}");
    }
    assert!(all.iter().any(|h| h.pan < -0.2) && all.iter().any(|h| h.pan > 0.2), "all from one side");
}

#[test]
fn a_stopped_clock_an_open_page_of_options_and_empty_land_are_silent() {
    let mut g = town();
    g.speed = 0;
    assert!(listen(&mut g, 20).is_empty());
    g.speed = 1;
    g.dialog = Some(Dialog::Pause);
    assert!(listen(&mut g, 20).is_empty());
    g.dialog = None;
    let w = data::start("arwad", 1).unwrap();
    g.enter(w);
    assert!(listen(&mut g, 20).is_empty());
}

#[test]
fn far_away_is_quieter_and_a_fast_clock_is_not_noisier() {
    let mut g = town();
    let loudest = |v: &[Heard]| v.iter().map(|h| h.gain).fold(0.0, f32::max);
    let near = listen(&mut g, 30);
    g.cam.zoom = 0;
    let far = listen(&mut g, 30);
    assert!(loudest(&far) < loudest(&near));
    g.cam.zoom = 1;
    g.speed = 3;
    let fast = listen(&mut g, 30);
    assert!(fast.len() < near.len() * 3 / 2, "{} against {}", fast.len(), near.len());
}

#[test]
fn listening_changes_nothing_in_the_city() {
    let mut g = town();
    let mut alone = g.world.clone().unwrap();
    listen(&mut g, 20);
    let heard = g.world.as_ref().unwrap();
    while alone.tick < heard.tick {
        alone.step(&g.defs);
    }
    assert_eq!(alone.hash(), heard.hash());
}

#[test]
fn a_workplace_without_hands_is_silent_and_a_burning_one_crackles() {
    let mut g = town();
    let (id, _) = {
        let w = g.world.as_ref().unwrap();
        w.buildings.iter().find(|(_, b)| g.defs.b(b.def).id == "bazaar" && b.workers > 0).expect("a bazaar at work")
    };
    assert_eq!(g.noise_of(id), Some(Noise::Market));
    g.world.as_mut().unwrap().buildings.get_mut(id).unwrap().workers = 0;
    assert_eq!(g.noise_of(id), None);
    g.world.as_mut().unwrap().buildings.get_mut(id).unwrap().burning = 5;
    assert_eq!(g.noise_of(id), Some(Noise::Crackle));
}

#[test]
fn what_is_clicked_answers() {
    let mut g = town();
    g.speed = 0;
    let (id, b) = {
        let w = g.world.as_ref().unwrap();
        let (id, b) = w.buildings.iter().find(|(_, b)| b.house.as_ref().is_some_and(|h| h.people > 0)).unwrap();
        (id, b.at)
    };
    g.cam = scene::Camera::at(b, 2);
    g.draw();
    let (x, y) = g.cam.project(g.size(), b.x as f32 + 1.0, b.y as f32 + 1.0);
    g.input(Input::Move(x, y));
    g.input(Input::Down(Button::Left));
    g.input(Input::Up(Button::Left));
    assert!(g.selected == Some(id) || g.walker.is_some());
    assert_eq!(g.heard.len(), 1);
    assert_eq!(g.heard[0].gain, 1.0);
}

#[test]
fn every_kind_of_work_has_its_sound() {
    let d = data::defs().unwrap();
    // Those who only stand guard, keep accounts or are looked at have none.
    let quiet = ["great_house", "house", "counting_house", "tower", "palace", "mole", "royal_tomb"];
    for b in d.buildings.iter().filter(|b| b.workers > 0 && !quiet.contains(&b.id.as_str())) {
        assert!(b.sound.is_some(), "{} is silent", b.id);
    }
}

#[test]
fn moods_with_several_pieces_change_them_with_the_seasons() {
    let mut g = town();
    let mut seen = BTreeSet::new();
    for month in 0..36 {
        g.world.as_mut().unwrap().tick = month * 16 * TICKS_PER_DAY;
        seen.insert(g.ambience().music);
    }
    assert!(seen.len() >= 4 && seen.iter().all(|m| (1..13).contains(m)), "{seen:?}");
}
