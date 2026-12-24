//! The interface, worked as a player works it: by pointing and pressing.
use scene::Assets;
use sim::*;
use std::collections::BTreeSet;
use std::sync::{Arc, LazyLock};
use ui::*;

static ART: LazyLock<Arc<Assets>> = LazyLock::new(|| Arc::new(Assets::load()));

fn game() -> Game {
    let mut g = Game::new(ART.clone(), Box::new(Memory::default())).unwrap();
    g.input(Input::Resize(1280, 800));
    g.draw();
    g
}
fn press(g: &mut Game, key: &str) {
    assert!(g.press(key), "no control '{key}'; there are {:?}", g.hits.iter().map(|h| &h.key).collect::<Vec<_>>());
    g.draw();
}
fn key(g: &mut Game, k: &str) {
    g.input(Input::Key(k.into(), true));
    g.input(Input::Key(k.into(), false));
    g.draw();
}
fn point(g: &mut Game, p: Pos) {
    let (x, y) = g.cam.project(g.size(), p.x as f32 + 0.5, p.y as f32 + 0.5);
    g.input(Input::Move(x, y));
    g.draw();
}
fn drag(g: &mut Game, a: Pos, b: Pos) {
    point(g, a);
    g.input(Input::Down(Button::Left));
    point(g, b);
    g.input(Input::Up(Button::Left));
    g.draw();
}
fn begin(g: &mut Game, id: &str) {
    press(g, "menu:campaign");
    press(g, &format!("site:{id}"));
    press(g, "brief:start");
    assert_eq!(g.screen, Screen::City);
}
fn world(g: &Game) -> &World {
    g.world.as_ref().unwrap()
}

#[test]
fn from_the_menu_to_a_street_of_houses() {
    let mut g = game();
    begin(&mut g, "byblos");
    g.cam = scene::Camera::at(pos(30, 34), 1);
    g.draw();
    let roads = world(&g).map.road.iter().filter(|r| **r).count();
    key(&mut g, "r");
    drag(&mut g, pos(30, 32), pos(30, 38));
    assert_eq!(world(&g).map.road.iter().filter(|r| **r).count(), roads + 7);
    key(&mut g, "h");
    drag(&mut g, pos(31, 33), pos(32, 38));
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
fn a_refused_order_says_why() {
    let mut g = game();
    begin(&mut g, "byblos");
    press(&mut g, "shelf:water");
    press(&mut g, "build:well");
    assert_eq!(g.overlay, scene::Overlay::Water);
    let rock = {
        let m = &world(&g).map;
        (0..m.terrain.len())
            .map(|i| m.at(i))
            .find(|p| m.terrain[m.i(*p)] == Terrain::Rock && p.x > 20 && p.y > 20)
            .unwrap()
    };
    g.cam = scene::Camera::at(rock, 1);
    drag(&mut g, rock, rock);
    assert_eq!(g.note.as_ref().unwrap().0, "Cannot build on this ground.");
    assert!(g.cues.contains(&Cue::Deny));
}
#[test]
fn every_page_view_and_shelf_opens_in_a_lively_city_and_an_empty_one() {
    for lively in [true, false] {
        for size in [(1024, 720), (1920, 1080), (2880, 1800)] {
            let mut g = game();
            g.input(Input::Resize(size.0, size.1));
            let w = if lively { data::demo_town(&g.defs) } else { data::start(&g.defs, "arwad", 1).unwrap() };
            g.enter(w);
            g.draw();
            let (sw, sh) = g.units();
            let keys = [
                "overview",
                "labour",
                "people",
                "treasury",
                "trade",
                "routes",
                "gods",
                "army",
                "stores",
                "messages",
                "shelf:food",
                "shelf:water",
                "shelf:raw",
                "shelf:industry",
                "shelf:storage",
                "shelf:safety",
                "shelf:faith",
                "shelf:culture",
                "shelf:beauty",
                "shelf:army",
                "shelf:works",
                "views",
            ];
            for k in keys {
                press(&mut g, k);
                for h in &g.hits {
                    let r = h.r;
                    assert!(
                        r.x >= 0 && r.y >= 0 && r.x + r.w <= sw + 1 && r.y + r.h <= sh + 1,
                        "{k}: {h:?} is off a {sw}x{sh} screen"
                    );
                }
            }
            press(&mut g, "views");
            for o in scene::Overlay::ALL {
                press(&mut g, "views");
                press(&mut g, &format!("view:{}", o.label()));
                assert_eq!(g.overlay, o);
            }
            for id in world(&g).buildings.ids() {
                g.selected = Some(id);
                g.draw();
            }
            g.selected = None;
            for (id, _) in world(&g).walkers.iter().map(|w| (w.0, 0)).collect::<Vec<_>>() {
                g.walker = Some(id);
                g.draw();
            }
        }
    }
}
#[test]
fn every_control_can_be_pressed() {
    // A fresh game for each control, so that one press does not hide another.
    let base = data::demo_town(&game().defs);
    for page in
        ["overview", "labour", "treasury", "trade", "routes", "gods", "army", "shelf:culture", "shelf:army", "menu", ""]
    {
        let open = |g: &mut Game| {
            g.enter(base.clone());
            g.draw();
            if !page.is_empty() {
                press(g, page);
            }
        };
        let mut g = game();
        open(&mut g);
        let keys: BTreeSet<String> = g.hits.iter().map(|h| h.key.clone()).filter(|k| !k.is_empty()).collect();
        for k in keys {
            open(&mut g);
            g.press(&k);
            g.draw();
        }
    }
}
#[test]
fn a_route_is_opened_and_goods_put_up_for_sale() {
    let mut g = game();
    begin(&mut g, "byblos");
    press(&mut g, "shelf:storage");
    press(&mut g, "routes");
    let partner =
        g.hits.iter().find_map(|h| h.key.strip_prefix("partner:").map(String::from)).expect("someone lives abroad");
    press(&mut g, &format!("partner:{partner}"));
    let i = g.defs.partners.iter().position(|p| p.id == partner).unwrap();
    if !world(&g).city.routes[i].open {
        let money = world(&g).city.money;
        press(&mut g, "route:open");
        assert_eq!(world(&g).city.money, money - g.defs.partners[i].cost);
    }
    assert!(world(&g).city.routes[i].open);
    press(&mut g, "trade");
    let sell = g.hits.iter().map(|h| h.key.clone()).find(|k| k.starts_with("trade:") && k.ends_with(":sell")).unwrap();
    press(&mut g, &sell);
    assert!(world(&g).city.trade.contains(&Trade::Export));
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
    let mut bytes = save::pack(world(&g), true);
    let n = bytes.len();
    bytes.truncate(n / 2);
    assert!(save::unpack(&g.defs, &bytes).is_err());
}
#[test]
fn winning_opens_the_next_missions_and_is_remembered() {
    let mut g = game();
    press(&mut g, "menu:campaign");
    press(&mut g, "site:sarepta");
    assert_eq!(g.screen, Screen::Chart, "Sarepta is closed at first");
    press(&mut g, "chart:back");
    begin(&mut g, "byblos");
    g.world.as_mut().unwrap().events.push(Event { tick: 1, at: None, kind: EventKind::Won });
    g.hear();
    g.draw();
    assert!(g.cues.contains(&Cue::Won));
    press(&mut g, "won:leave");
    press(&mut g, "site:sarepta");
    assert_eq!(g.screen, Screen::Briefing);
    // The profile is on disk, not only in memory.
    let p: save::Profile = postcard::from_bytes(&g.host.read(save::PROFILE).unwrap()).unwrap();
    assert!(p.done.contains("byblos"));
}
#[test]
fn the_campaign_has_a_way_through() {
    let g = game();
    let mut done = BTreeSet::new();
    for _ in 0..campaign::SITES.len() {
        for s in campaign::SITES {
            assert!(g.scenarios.iter().any(|x| x.id == s.id), "{} has no scenario", s.id);
            if campaign::open(s, &done) {
                done.insert(s.id.to_string());
            }
        }
    }
    assert_eq!(done.len(), campaign::SITES.len());
    // Arwad and Kition each lead west.
    for one in ["arwad", "kition"] {
        assert!(campaign::open(campaign::SITES.last().unwrap(), &BTreeSet::from([one.to_string()])));
    }
}
#[test]
fn free_play_offers_every_land_and_founds_a_city() {
    let mut g = game();
    press(&mut g, "menu:free");
    for i in 0..data::mapgen::Land::ALL.len() {
        press(&mut g, &format!("land{i}"));
    }
    press(&mut g, "size0");
    press(&mut g, "purse2");
    press(&mut g, "seed+");
    press(&mut g, "free:start");
    assert_eq!((world(&g).map.w, world(&g).city.money, g.voyage), (64, 15000, false));
}
#[test]
fn options_are_kept() {
    let mut g = game();
    press(&mut g, "menu:options");
    press(&mut g, "opt:music-");
    press(&mut g, "opt:edge");
    let host = std::mem::replace(&mut g.host, Box::new(Memory::default()));
    let g = Game::new(ART.clone(), host).unwrap();
    assert_eq!((g.profile.settings.music, g.profile.settings.edge_scroll), (5, true));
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
fn numbers_are_grouped() {
    assert_eq!([number(0), number(999), number(1000), number(-1234567)], ["0", "999", "1,000", "-1,234,567"]);
}
