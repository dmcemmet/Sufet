//! The menus round the game: choosing, saving, options, profiles.
mod common;
use common::*;
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn from_the_menu_to_a_street_of_houses() {
    let mut g = game();
    begin(&mut g, "byblos");
    g.cam = scene::Camera::at(pos(34, 30), 1);
    g.draw();
    let roads = world(&g).map.road.iter().filter(|r| **r).count();
    key(&mut g, "r");
    drag(&mut g, pos(32, 30), pos(38, 30));
    assert_eq!(world(&g).map.road.iter().filter(|r| **r).count(), roads + 7);
    key(&mut g, "h");
    drag(&mut g, pos(33, 31), pos(38, 32));
    let houses = world(&g).metric(&g.defs, "count.house", None).unwrap();
    assert!(houses >= 2, "{houses}");
    // A right click puts the tool away; a click then looks at a house.
    g.input(Input::Down(Button::Right));
    g.input(Input::Up(Button::Right));
    assert!(g.tool.is_none());
    let at = world(&g).buildings.iter().next().unwrap().1.at;
    drag(&mut g, at, at);
    assert!(g.selected.is_some());
    press(&mut g, "undo");
    assert_eq!(world(&g).metric(&g.defs, "count.house", None).unwrap(), 0);
}
#[test]
fn saving_loading_and_leaving() {
    let mut g = game();
    begin(&mut g, "byblos");
    for _ in 0..40 {
        g.update(0.1);
    }
    let hash = world(&g).hash();
    key(&mut g, "f5");
    g.speed = 3;
    for _ in 0..40 {
        g.update(0.1);
    }
    assert_ne!(world(&g).hash(), hash);
    // Leaving warns once, because there is something to lose.
    press(&mut g, "menu");
    press(&mut g, "pause:leave");
    assert_eq!(g.screen, Screen::City);
    press(&mut g, "pause:leave");
    assert_eq!(g.screen, Screen::Chart);
    press(&mut g, "chart:back");
    press(&mut g, "voyages:back");
    press(&mut g, "menu:load");
    assert_eq!(g.saves.len(), 1);
    press(&mut g, "slot0");
    assert_eq!(world(&g).hash(), hash);
    assert!(g.voyage, "a campaign city is still one after loading");
    press(&mut g, "menu");
    press(&mut g, "pause:save");
    press(&mut g, "save:new");
    press(&mut g, "menu");
    press(&mut g, "pause:load");
    assert_eq!(g.saves.len(), 2);
    press(&mut g, "delete0");
    assert_eq!(g.saves.len(), 2, "deleting asks first");
    press(&mut g, "delete0");
    assert_eq!(g.saves.len(), 1);
}
#[test]
fn a_damaged_save_is_reported() {
    let mut g = game();
    g.host.write("Bad.sufet", b"nonsense").unwrap();
    g.load("Bad.sufet");
    assert!(g.note.is_some() && g.world.is_none());
    begin(&mut g, "byblos");
    let mut bytes = save::pack(&g.defs, world(&g), true, [None; 3], &[]);
    let n = bytes.len();
    bytes.truncate(n / 2);
    assert!(save::unpack(&g.defs, &bytes).is_err());
}
#[test]
fn winning_opens_the_next_missions_and_is_remembered() {
    let mut g = game();
    press(&mut g, "menu:campaign");
    press(&mut g, "voyage:voyage");
    press(&mut g, "site:sarepta");
    assert_eq!(g.screen, Screen::Chart, "Sarepta is closed at first");
    press(&mut g, "chart:back");
    press(&mut g, "voyages:back");
    begin(&mut g, "byblos");
    g.world.as_mut().unwrap().events.push(Event { tick: 1, at: None, kind: EventKind::Won });
    g.hear();
    g.draw();
    assert!(g.cues.contains(&Cue::Won));
    press(&mut g, "won:leave");
    press(&mut g, "site:sarepta");
    assert_eq!(g.screen, Screen::Briefing);
    // The profile is on disk, not only in memory.
    let p: save::Profile = save::Profile::read(&g.host.read(save::PROFILE).unwrap()).unwrap();
    assert!(p.done.contains("byblos"));
}
#[test]
fn every_campaign_can_be_chosen_and_played() {
    let mut g = game();
    let all = g.pack.voyages.clone();
    assert!(all.campaigns.len() > 1);
    for c in &all.campaigns {
        press(&mut g, "menu:campaign");
        assert_eq!(g.screen, Screen::Voyages);
        press(&mut g, &format!("voyage:{}", c.id));
        assert_eq!(g.screen, Screen::Chart);
        press(&mut g, &format!("site:{}", c.sites[0].id));
        press(&mut g, "brief:start");
        assert_eq!((world(&g).scenario.id.as_str(), g.voyage), (c.sites[0].id.as_str(), true));
        // Its own chart hangs on the World page, with the city on it.
        press(&mut g, "routes");
        let map = &all.chart(&c.chart).unwrap().map;
        let m = ART.sprite(1, map).unwrap();
        // Clipped or not, as the page has room for it.
        let on = |q: &scene::Quad| {
            q.layer == m.layer && (m.x..m.x + m.w).contains(&q.src[0]) && (m.y..m.y + m.h).contains(&q.src[1])
        };
        assert!(g.draw().quads.iter().any(on), "{}", c.id);
        key(&mut g, "escape");
        press(&mut g, "menu");
        press(&mut g, "pause:leave");
        assert_eq!(g.screen, Screen::Chart);
        press(&mut g, "chart:back");
        press(&mut g, "voyages:back");
    }
    // Back goes one page at a time.
    press(&mut g, "menu:campaign");
    press(&mut g, "voyage:rome");
    press(&mut g, "chart:back");
    assert_eq!(g.screen, Screen::Voyages);
    press(&mut g, "voyages:back");
    assert_eq!(g.screen, Screen::Menu);
}
#[test]
fn free_play_offers_every_land_and_founds_a_city() {
    let mut g = game();
    press(&mut g, "menu:free");
    for i in 0..data::mapgen::Land::ALL.len() {
        press(&mut g, &format!("land{i}"));
    }
    // Chance leads to every land and size in time.
    let mut met = BTreeSet::new();
    for _ in 0..60 {
        press(&mut g, "surprise");
        let p = g.free.wish.plan;
        met.insert((0, p.land as usize));
        met.insert((1, p.size));
        assert!((1..=9999).contains(&p.seed));
    }
    assert_eq!(met.len(), 12, "{met:?}");
    press(&mut g, "size0");
    press(&mut g, "purse2");
    press(&mut g, "seed+");
    press(&mut g, "lively0");
    press(&mut g, "beasts1");
    press(&mut g, "free:start");
    assert!(!world(&g).scenario.lively);
    assert_eq!(world(&g).legends.omens.len(), 4);
    assert_eq!((world(&g).map.w, world(&g).city.money, g.voyage), (48, 15000, false));
}
#[test]
fn options_are_kept() {
    let mut g = game();
    press(&mut g, "menu:options");
    press(&mut g, "opt:music-");
    press(&mut g, "opt:edge");
    press(&mut g, "opt:lang");
    press(&mut g, "opt:lang1");
    assert_eq!(words::lang(), words::Lang::Polish);
    let host = std::mem::replace(&mut g.host, Box::new(proof::Memory::default()));
    let g = Game::new(ART.clone(), host).unwrap();
    let s = &g.profile.settings;
    assert_eq!((s.music, s.edge_scroll, s.language), (5, true, words::Lang::Polish));
}
#[test]
fn a_new_player_is_greeted_in_the_computers_language() {
    #[derive(Default)]
    struct Warsaw(proof::Memory);
    impl Host for Warsaw {
        fn list(&self) -> Vec<String> {
            self.0.list()
        }
        fn read(&self, name: &str) -> Option<Vec<u8>> {
            self.0.read(name)
        }
        fn write(&mut self, name: &str, bytes: &[u8]) -> Result<(), String> {
            self.0.write(name, bytes)
        }
        fn delete(&mut self, name: &str) {
            self.0.delete(name)
        }
        fn language(&self) -> words::Lang {
            words::Lang::from_code("pl-PL").unwrap()
        }
    }
    Game::new(ART.clone(), Box::new(Warsaw::default())).unwrap();
    assert_eq!(words::tr("Tin"), "Cyna");
    // Whoever chose English keeps it.
    let mut g = game();
    press(&mut g, "menu:options");
    press(&mut g, "opt:lang");
    press(&mut g, "opt:lang0");
    let file = g.host.read(save::PROFILE).unwrap();
    let mut home = Warsaw::default();
    home.write(save::PROFILE, &file).unwrap();
    Game::new(ART.clone(), Box::new(home)).unwrap();
    assert_eq!(words::tr("Tin"), "Tin");
}
#[test]
fn the_folder_host_keeps_files() {
    let dir = std::env::temp_dir().join(format!("sufet-test-{}", std::process::id()));
    let mut h = Folder(dir.clone());
    assert!(h.list().is_empty() && h.read("a").is_none());
    h.write("a", b"1").unwrap();
    h.write("a", b"22").unwrap();
    assert_eq!((h.list(), h.read("a")), (vec!["a".to_string()], Some(b"22".to_vec())));
    h.delete("a");
    assert!(h.list().is_empty());
    std::fs::remove_dir(dir).unwrap();
}
#[test]
fn the_level_is_chosen_before_and_during_a_city() {
    let mut g = game();
    press(&mut g, "menu:campaign");
    press(&mut g, "voyage:voyage");
    press(&mut g, "site:byblos");
    press(&mut g, "level2");
    press(&mut g, "brief:start");
    let c = &world(&g).city;
    assert_eq!((c.level_now, c.easiest), (Level::Stern, Level::Stern));
    press(&mut g, "menu");
    press(&mut g, "pause:options");
    press(&mut g, "opt:level");
    press(&mut g, "opt:level0");
    let c = &world(&g).city;
    assert_eq!((c.level_now, c.easiest), (Level::Gentle, Level::Gentle));
    assert_eq!(g.profile.settings.level, Level::Gentle);
}
#[test]
fn cities_that_were_won_are_there_in_later_missions() {
    let mut g = game();
    g.start("kition").unwrap();
    let w = g.world.as_mut().unwrap();
    (w.city.mood, w.city.people, w.city.won) = (40, 900, true);
    let points = w.total_score(&g.defs);
    g.profile.won(&g.defs, g.world.as_ref().unwrap());
    assert_eq!((g.profile.best["kition"], g.profile.regard["kition"]), (points, 75));
    g.start("carthage").unwrap();
    let i = g.defs.partner("kition").unwrap();
    assert!(world(&g).is_colony(i) && world(&g).trades(i));
    assert_eq!(
        (world(&g).is_colony(i), world(&g).relation(i).stance, world(&g).relation(i).regard),
        (true, Stance::Friend, 75)
    );
    g.start("arwad").unwrap();
    assert!(!world(&g).is_colony(i), "Arwad comes before Kition");
    // The best score stays the best.
    g.start("kition").unwrap();
    g.profile.won(&g.defs, g.world.as_ref().unwrap());
    assert_eq!(g.profile.best["kition"], points);
}
#[test]
fn profiles_from_older_versions_can_still_be_read() {
    #[derive(serde::Serialize)]
    struct Old {
        done: BTreeSet<String>,
        scale: i32,
        music: i32,
        sound: i32,
        edge: bool,
        full: bool,
        auto: bool,
    }
    let done: BTreeSet<String> = ["byblos".to_string()].into();
    let old = Old { done: done.clone(), scale: 1, music: 3, sound: 4, edge: true, full: false, auto: true };
    let first = postcard::to_stdvec(&old).unwrap();
    let second = [&first[..], &[words::Lang::Polish as u8]].concat();
    for (bytes, lang) in [(first, words::Lang::English), (second, words::Lang::Polish)] {
        let p = save::Profile::read(&bytes).unwrap();
        let s = &p.settings;
        assert_eq!((&p.done, s.music, s.edge_scroll, s.language), (&done, 3, true, lang));
        assert_eq!((s.swipe, s.level, p.best.len()), (Swipe::Auto, Level::Fair, 0));
        assert_eq!((s.sound, s.city), (4, save::Settings::default().city));
    }
    // The last profiles without names also held scores.
    let best: BTreeMap<String, i32> = [("byblos".to_string(), 812)].into();
    let last = (&old, words::Lang::Polish, Swipe::Auto, Level::Stern, &best, BTreeMap::from([("byblos", 70)]));
    let p = save::Profile::read(&postcard::to_stdvec(&last).unwrap()).unwrap();
    assert_eq!((&p.done, &p.best, p.regard["byblos"], p.settings.level), (&done, &best, 70, Level::Stern));
}
#[test]
fn nothing_of_a_city_stays_open_behind_the_menus() {
    let mut g = game();
    begin(&mut g, "byblos");
    press(&mut g, "tool:road");
    press(&mut g, "shelf:water");
    press(&mut g, "menu");
    press(&mut g, "pause:leave");
    press(&mut g, "site:byblos");
    press(&mut g, "brief:back");
    assert_eq!(g.screen, Screen::Chart);
}
#[test]
fn a_crash_is_told_of_at_the_next_start() {
    let mut g = game();
    g.audit = Some(Default::default());
    g.crashed("/home/somebody/.local/share/sufet/last crash.txt".into());
    g.draw();
    press(&mut g, "dialog:back");
    assert_eq!((g.dialog, g.screen), (None, Screen::Menu));
}
