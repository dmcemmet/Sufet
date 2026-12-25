//! The interface, worked as a player works it: by pointing and pressing.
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
/// The tools beside the shelves close them; what lies on a shelf leaves it open.
/// Go to the last part of the mission, where every building is open.
fn all_parts(g: &mut Game) {
    g.world.as_mut().unwrap().open_all();
}
#[test]
fn a_shelf_closes_when_something_else_is_taken() {
    let mut g = game();
    g.start("arwad").unwrap();
    all_parts(&mut g);
    g.draw();
    for tool in ["tool:road", "tool:clear", "tool:house", "tool:great", "tool:gate"] {
        press(&mut g, "shelf:water");
        press(&mut g, "build:well");
        assert_eq!(g.shelf, Some(Category::Water));
        press(&mut g, tool);
        assert!(g.shelf.is_none() && g.tool.is_some(), "{tool}");
        // Putting it down again closes a shelf as well.
        press(&mut g, "shelf:water");
        press(&mut g, tool);
        assert_eq!((g.shelf, &g.tool), (None, &None), "{tool} twice");
    }
    for other in ["undo", "speed0", "speed2", "zoom:in", "stores", "menu"] {
        press(&mut g, "shelf:water");
        press(&mut g, other);
        assert_eq!(g.shelf, None, "{other}");
        if other == "menu" {
            key(&mut g, "escape");
        }
        press(&mut g, "views");
        press(&mut g, other);
        assert!(!g.views, "{other} and the views");
        if other == "menu" {
            key(&mut g, "escape");
        }
    }
    for k in ["r", "h", "delete"] {
        press(&mut g, "shelf:food");
        key(&mut g, k);
        assert_eq!(g.shelf, None, "key {k}");
    }
    press(&mut g, "shelf:beauty");
    press(&mut g, "tool:avenue");
    assert_eq!(g.shelf, Some(Category::Beauty));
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
            let w = if lively { data::demo_town(&g.defs) } else { data::start("arwad", 1).unwrap() };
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
            proof::press(&mut g, &k);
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
/// Peace takes war off every page, and the markets speak on the Trade page.
#[test]
fn a_city_at_peace_offers_no_war_and_tells_of_the_markets() {
    let mut g = game();
    let mut w = data::start("memphis", 1).unwrap();
    assert!(w.fortunes.peace);
    w.fortunes.markets[0].year = 0;
    w.fortunes.markets[0].month = 1;
    w.city.routes.iter_mut().for_each(|r| r.open = true);
    g.enter(w);
    g.draw();
    let has = |g: &Game, k: &str| g.hits.iter().any(|h| h.key == k);
    press(&mut g, "shelf:army");
    assert_eq!(g.shelf, None, "nothing for war is on the shelves");
    press(&mut g, "army");
    assert_eq!(g.page, None, "the army page is shut");
    press(&mut g, "routes");
    press(&mut g, "partner:greece");
    assert!(has(&g, "affair:ask") && !has(&g, "affair:war"));
    // Even if the war page was open in another city.
    g.affair = Affair::War;
    g.draw();
    press(&mut g, "affair:ask");
    assert!(!has(&g, "aid"));
    press(&mut g, "world:voyages");
    let keys = |s: &str| g.hits.iter().filter(|h| h.key.starts_with(s)).count();
    assert!(keys("sail:") > 0 && keys("escort:") == 0, "no galley will ever go along");
    key(&mut g, "escape");
    let before = world(&g).markets().count();
    let defs = g.defs.clone();
    for _ in 0..DAYS_PER_MONTH * TICKS_PER_DAY {
        g.world.as_mut().unwrap().step(&defs);
    }
    assert_eq!((before, world(&g).markets().count()), (0, 1));
    let told = world(&g).events.iter().any(|e| matches!(e.kind, EventKind::MarketTurned { good: Good::Barley, .. }));
    assert!(told, "the news tells of it");
    press(&mut g, "trade");
}
/// A workplace is closed and opened from its own panel, and says so.
#[test]
fn a_workplace_is_closed_and_opened_again() {
    let mut g = game();
    let mut w = data::start("sandbox", 1).unwrap();
    let d = g.defs.buildings.iter().find(|d| d.id == "potter").unwrap().clone();
    let at = (0..w.map.terrain.len()).map(|i| w.map.at(i)).find(|p| w.can_place(&d, *p).is_ok()).unwrap();
    w.apply(&g.defs, &Command::Build { kind: "potter".into(), at }).unwrap();
    g.enter(w);
    g.selected = world(&g).map.building_at(at);
    g.draw();
    let closed = |g: &Game| world(g).buildings.iter().find(|(_, b)| b.at == at).unwrap().1.closed;
    for want in [true, false] {
        press(&mut g, "info:shut");
        assert_eq!(closed(&g), want);
    }
}
/// Every nation in every mood, with the page of dealings open: gifts are sent,
/// armies march, and an invader can be bowed to.
#[test]
fn nations_are_courted_and_fought_from_the_world_page() {
    let mut g = game();
    let mut w = data::start("sandbox", 1).unwrap();
    let known: Vec<usize> = (0..g.defs.partners.len()).filter(|i| w.knows(&g.defs, *i)).collect();
    let moods = [Stance::Friend, Stance::Rival, Stance::Vassal, Stance::Lord];
    for (n, i) in known.iter().enumerate() {
        let r = &mut w.city.relations[*i];
        if r.stance != Stance::Distant {
            r.stance = moods[n % 4];
            (r.revolt, r.owed) = (n % 8 == 2, if n % 4 == 3 { 300 } else { 0 });
        }
    }
    let company = |id| Company {
        id,
        troop: Troop::Spearmen,
        home: Id::default(),
        men: COMPANY,
        morale: 80,
        post: None,
        broken: false,
        away: false,
        guests: None,
    };
    w.city.companies = (1..=6).map(company).collect();
    w.city.galleys = 6;
    w.tick = 100 * TICKS_PER_DAY;
    g.enter(w);
    g.draw();
    press(&mut g, "routes");
    for i in &known {
        let id = g.defs.partners[*i].id.clone();
        press(&mut g, &format!("partner:{id}"));
        for a in ["affair:war", "affair:give", "affair:ask", "affair:trade"] {
            press(&mut g, a);
        }
    }
    let rival = known.iter().copied().find(|i| world(&g).relation(*i).stance == Stance::Rival).unwrap();
    let id = g.defs.partners[rival].id.clone();
    press(&mut g, &format!("partner:{id}"));
    press(&mut g, "affair:give");
    let regard = world(&g).relation(rival).regard;
    press(&mut g, "gift");
    assert!(world(&g).relation(rival).regard > regard);
    press(&mut g, "affair:war");
    for c in 1..=6 {
        press(&mut g, &format!("pick{c}"));
    }
    press(&mut g, "pick6");
    press(&mut g, "conquer");
    assert_eq!(world(&g).city.campaigns[0].companies, [1, 2, 3, 4, 5]);
    press(&mut g, "army");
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
fn numbers_are_grouped() {
    assert_eq!([number(0), number(999), number(1000), number(-1234567)], ["0", "999", "1,000", "-1,234,567"]);
}

// Two fingers and a wheel

#[test]
fn two_fingers_move_the_map_and_a_wheel_zooms() {
    let mut g = game();
    begin(&mut g, "byblos");
    let start = g.cam;
    // macOS and Wayland: exact pixels. The ground follows the fingers.
    scroll(&mut g, 40.0, 24.0, true);
    assert_eq!((g.cam.x, g.cam.y, g.cam.zoom), (start.x - 80.0, start.y - 48.0, start.zoom));
    // Slow fingers send parts of a pixel, and none are lost.
    for _ in 0..8 {
        scroll(&mut g, -5.0, -3.0, true);
    }
    for _ in 0..80 {
        scroll(&mut g, 0.0, 0.25, true);
        scroll(&mut g, 0.0, -0.25, true);
    }
    assert_eq!((g.cam.x, g.cam.y), (start.x, start.y));
    // A whole notch just after a swipe still belongs to it; later it is a wheel.
    scroll(&mut g, 0.0, 1.0, false);
    assert_eq!(g.cam.zoom, start.zoom);
    g.speed = 0;
    (0..4).for_each(|_| g.update(0.2));
    scroll(&mut g, 0.0, 1.0, false);
    assert_eq!(g.cam.zoom, start.zoom + 1);
    scroll(&mut g, 0.0, -2.0, false);
    assert_eq!(g.cam.zoom, start.zoom);
    // Windows and X11: fingers send parts of a line.
    let before = g.cam;
    scroll(&mut g, 0.0, -0.4, false);
    assert!(g.cam.y > before.y && g.cam.zoom == before.zoom);
    scroll(&mut g, 1.0, 0.0, false);
    assert!(g.cam.x < before.x, "only fingers go sideways");
}
#[test]
fn a_pinch_and_control_zoom_and_the_player_can_choose() {
    let mut g = game();
    begin(&mut g, "byblos");
    g.cam.zoom = 1;
    for _ in 0..3 {
        g.input(Input::Pinch(0.1));
    }
    assert_eq!(g.cam.zoom, 2);
    for _ in 0..3 {
        g.input(Input::Pinch(-0.1));
    }
    assert_eq!(g.cam.zoom, 1);
    // Windows sends a pinch as Control and scrolling.
    let at = g.cam;
    g.input(Input::Key("ctrl".into(), true));
    (0..4).for_each(|_| scroll(&mut g, 0.0, 0.3, false));
    g.input(Input::Key("ctrl".into(), false));
    assert_eq!(g.cam.zoom, 2);
    g.cam = at;
    press(&mut g, "menu");
    press(&mut g, "pause:options");
    press(&mut g, "opt:swipe1");
    key(&mut g, "escape");
    key(&mut g, "escape");
    scroll(&mut g, 0.0, 1.0, false);
    assert!(g.cam.zoom == 1 && g.cam.y < at.y, "a wheel moves the map if the player says so");
    press(&mut g, "menu");
    scroll(&mut g, 0.0, 50.0, true);
    press(&mut g, "pause:options");
    press(&mut g, "opt:swipe2");
    key(&mut g, "escape");
    key(&mut g, "escape");
    let at = g.cam;
    scroll(&mut g, 0.0, 70.0, true);
    assert_eq!(g.cam.zoom, 2);
    scroll(&mut g, 0.0, -70.0, true);
    assert_eq!(g.cam, at);
}
#[test]
fn marked_places_are_kept_in_a_save() {
    let mut g = game();
    begin(&mut g, "byblos");
    g.cam = scene::Camera::at(pos(20, 30), 1);
    key(&mut g, "f1");
    assert!(g.note.as_ref().unwrap().0.contains("Ctrl"), "nothing is marked yet");
    g.input(Input::Key("ctrl".into(), true));
    key(&mut g, "f1");
    g.input(Input::Key("ctrl".into(), false));
    let marked = g.places[0].unwrap();
    assert!(marked.dist(pos(20, 30)) <= 1);
    g.cam = scene::Camera::at(pos(50, 50), 2);
    key(&mut g, "f1");
    assert_eq!(g.cam, scene::Camera::at(marked, 2));
    key(&mut g, "f5");
    begin_again(&mut g);
    key(&mut g, "f9");
    assert_eq!(g.places[0], Some(marked));
}
fn begin_again(g: &mut Game) {
    g.start("byblos").unwrap();
    assert_eq!(g.places, [None; 3]);
    g.draw();
}
#[test]
fn an_avenue_is_drawn_along_a_road() {
    let mut g = game();
    begin(&mut g, "byblos");
    g.cam = scene::Camera::at(pos(34, 30), 1);
    key(&mut g, "r");
    drag(&mut g, pos(32, 30), pos(38, 30));
    key(&mut g, "v");
    drag(&mut g, pos(32, 30), pos(38, 30));
    assert_eq!(world(&g).map.avenue.iter().filter(|a| **a).count(), 7);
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
    press(&mut g, "level0");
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
    let i = g.defs.partners.iter().position(|p| p.id == "kition").unwrap();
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
fn a_ship_sails_from_the_page_of_voyages() {
    let mut g = game();
    let mut w = data::demo_town(&g.defs);
    (w.city.ships, w.city.money, w.city.people) = (1, 9000, w.city.people);
    while w.date().is_rainy() {
        w.step(&g.defs);
    }
    for (_, b) in w.buildings.iter_mut() {
        if matches!(g.defs.b(b.def).kind, Kind::Store { .. }) {
            b.stock[Good::Barley.i()] += 800;
            b.stock[Good::Oil.i()] += 800;
        }
    }
    g.enter(w);
    g.draw();
    press(&mut g, "routes");
    press(&mut g, "world:voyages");
    let sail = g.hits.iter().find(|h| h.key == "sail:isles").map(|h| h.act.clone());
    let Some(Act::Do(c)) = sail else { panic!("{:?}", g.hits.iter().map(|h| &h.key).collect::<Vec<_>>()) };
    assert!(g.command(c), "{:?}", g.note);
    g.draw();
    assert_eq!((world(&g).city.voyages.len(), world(&g).city.ships), (1, 0));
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
fn a_long_page_scrolls_with_the_wheel_and_its_bar() {
    let mut g = game();
    begin(&mut g, "byblos");
    let text = "A ship has come in.".to_string();
    let one = Message { text, at: None, bad: false, tick: 0, left: 0.0 };
    g.messages = vec![one; 60];
    press(&mut g, "messages");
    let (zoom, roll) = (g.cam.zoom, g.rolls.seen[0].clone());
    let (r, k) = (roll.r, g.scale());
    g.input(Input::Move((r.x + 40) * k, (r.y + 40) * k));
    g.input(Input::Scroll { x: 0.0, y: -2.0, exact: false });
    g.draw();
    assert_eq!((g.rolls.at(&roll.key), g.cam.zoom), (120, zoom));
    // To the end, by the bar.
    let bar = (r.x + r.w - 4) * k;
    g.input(Input::Move(bar, (r.y + 5) * k));
    g.input(Input::Down(Button::Left));
    g.input(Input::Move(bar, (r.y + r.h) * k));
    g.input(Input::Up(Button::Left));
    g.draw();
    assert_eq!(g.rolls.at(&roll.key), roll.most);
    assert_eq!(g.page, Some(Page::Messages));
}
#[test]
fn buttons_zoom_about_the_middle_of_the_view() {
    let mut g = game();
    begin(&mut g, "byblos");
    let middle = |g: &Game| g.cam.pick(g.size(), (g.size().0 - 236 * g.scale()) / 2, g.size().1 / 2);
    let (zoom, at) = (g.cam.zoom, middle(&g));
    press(&mut g, "zoom:out");
    assert_eq!(g.cam.zoom, zoom - 1);
    assert!(middle(&g).dist(at) <= 1, "{at:?} {:?}", middle(&g));
    press(&mut g, "zoom:in");
    press(&mut g, "zoom:in");
    assert_eq!(g.cam.zoom, zoom + 1);
    assert!(middle(&g).dist(at) <= 1);
}
#[test]
fn corsairs_are_paid_on_the_army_page() {
    let mut g = game();
    g.start("arwad").unwrap();
    g.draw();
    let defs = g.defs.clone();
    g.world.as_mut().unwrap().corsairs(&defs);
    g.draw();
    press(&mut g, "top:blockade");
    g.draw();
    let had = world(&g).city.money;
    press(&mut g, "toll");
    assert!(world(&g).city.money < had && world(&g).fortunes.blockade.is_none());
    g.draw();
    assert!(!proof::press(&mut g, "top:blockade"));
}
#[test]
fn a_town_that_stands_is_seen_from_its_middle() {
    for id in ["tyre_siege", "carthage_war"] {
        let mut g = game();
        g.enter(data::start(id, 1).unwrap());
        let w = g.world.as_ref().unwrap();
        let homes: Vec<_> = w.buildings.iter().filter(|(_, b)| b.house.is_some()).map(|(_, b)| b.at).collect();
        let near = |p: sim::Pos| homes.iter().filter(|q| q.dist(p) <= 14).count();
        let (mx, my) = (homes.iter().map(|p| p.x as i32).sum::<i32>(), homes.iter().map(|p| p.y as i32).sum::<i32>());
        let n = homes.len() as i32;
        let heart = pos((mx / n) as i16, (my / n) as i16);
        assert!(near(heart) * 2 > homes.len(), "{id}: the town is in one piece");
        let want = scene::Camera::at(homes.iter().copied().min_by_key(|p| p.dist(heart)).unwrap(), 1);
        assert_eq!((g.cam.x, g.cam.y), (want.x, want.y), "{id}");
    }
}
/// Pressed once or twice in quick succession while the city runs on behind it:
/// the second press must not pick somebody in the street, which closed the page.
#[test]
fn a_press_on_a_panel_always_does_what_it_says() {
    let base = data::demo_town(&game().defs);
    let mut bad = vec![];
    let mut done = 0;
    for size in [(1280, 800), (1024, 720), (2880, 1800)] {
        let mut g = game();
        g.input(Input::Resize(size.0, size.1));
        g.enter(base.clone());
        let dock = g.defs.buildings.iter().position(|b| b.id == "dock").unwrap() as u16;
        let dock = world(&g).buildings.iter().find(|(_, b)| b.def == dock).unwrap().0;
        g.speed = 3;
        for i in 0..150 {
            for twice in [false, true] {
                (g.page, g.walker, g.selected) = (None, None, Some(dock));
                for _ in 0..5 {
                    g.update(0.13);
                }
                g.draw();
                let r = g.hits.iter().find(|h| h.key == "info:trade").unwrap().r;
                let k = g.size().0 / g.units().0;
                let at = ((r.x + r.w / 2) * k, (r.y + 2 + i % (r.h - 4)) * k);
                for _ in 0..1 + twice as usize {
                    g.input(Input::Move(at.0, at.1));
                    g.input(Input::Down(Button::Left));
                    g.update(0.1);
                    g.draw();
                    g.input(Input::Up(Button::Left));
                    g.draw();
                }
                done += 1;
                if g.page != Some(ui::Page::Trade) {
                    bad.push((size, i, twice, r.y));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} of {done}: {:?}", bad.len(), &bad[..bad.len().min(12)]);
}
#[test]
fn quick_presses_repeat_a_button_but_do_not_undo_a_page() {
    let mut g = game();
    g.start("arwad").unwrap();
    g.draw();
    let click = |g: &mut Game, key: &str, times: usize| {
        g.update(1.0);
        g.update(1.0);
        g.draw();
        let r = g.hits.iter().find(|h| h.key == key).unwrap_or_else(|| panic!("no {key}")).r;
        let k = g.size().0 / g.units().0;
        g.input(Input::Move((r.x + r.w / 2) * k, (r.y + r.h / 2) * k));
        for _ in 0..times {
            g.input(Input::Down(Button::Left));
            g.input(Input::Up(Button::Left));
            g.draw();
        }
    };
    click(&mut g, "treasury", 2);
    assert_eq!(g.page, Some(ui::Page::Treasury), "opened, and not closed again");
    let tax = world(&g).city.tax_rate;
    click(&mut g, "tax+", 3);
    assert_eq!(world(&g).city.tax_rate, tax + 3, "each press counts");
    click(&mut g, "treasury", 1);
    assert_eq!(g.page, None, "a later press closes it");
}
/// Every button answers over all of its face, corners excepted.
#[test]
fn buttons_answer_wherever_they_are_pressed() {
    let mut bad: Vec<String> = vec![];
    let mut tried = 0;
    let mut scan = |g: &mut Game, name: &str| {
        g.draw();
        let k = g.size().0 / g.units().0;
        let all: Vec<_> = g
            .hits
            .iter()
            .filter(|h| h.act != ui::Act::default() && h.act != ui::Act::Minimap && h.r.w > 0)
            .map(|h| (h.r, h.key.clone()))
            // A window in front of everything keeps the rest from being pressed.
            .filter(|(_, key)| !name.ends_with("pause") || key.starts_with("pause"))
            .collect();
        for (r, key) in all {
            let mut miss = vec![];
            for i in 0..11 {
                for j in 0..5 {
                    let (x, y) = (r.x + 2 + (r.w - 5) * i / 10, r.y + 2 + (r.h - 5) * j / 4);
                    g.input(Input::Move(x * k, y * k));
                    g.input(Input::Down(Button::Left));
                    let got = g.ptr.pressed.as_ref().map(|p| p.0.clone());
                    // Slide off, so that nothing happens.
                    g.input(Input::Move(-100, -100));
                    g.input(Input::Up(Button::Left));
                    tried += 1;
                    if got.as_deref() != Some(key.as_str()) {
                        miss.push((i, j, got.unwrap_or("nothing".into())));
                    }
                }
            }
            if !miss.is_empty() {
                bad.push(format!("{name}: '{key}' misses {} of 55, e.g. {:?}", miss.len(), miss[0]));
            }
        }
    };
    for size in [(1024, 720), (1440, 900), (2880, 1800)] {
        let mut g = game();
        g.input(Input::Resize(size.0, size.1));
        scan(&mut g, "menu");
        g.enter(data::demo_town(&g.defs));
        scan(&mut g, &format!("{size:?} city"));
        let mut kinds = std::collections::BTreeSet::new();
        let all: Vec<_> =
            world(&g).buildings.iter().filter(|(_, b)| kinds.insert(b.def)).map(|(id, b)| (id, b.def)).collect();
        for (id, def) in all {
            g.selected = Some(id);
            let name = format!("{size:?} {}", g.defs.b(def).id);
            scan(&mut g, &name);
        }
        g.selected = None;
        for page in ["overview", "labour", "people", "treasury", "stores", "trade", "routes", "gods", "messages"] {
            press(&mut g, page);
            scan(&mut g, &format!("{size:?} {page}"));
            press(&mut g, page);
        }
        for shelf in ["views", "shelf:food", "shelf:raw", "shelf:industry", "shelf:beauty", "shelf:works"] {
            press(&mut g, shelf);
            scan(&mut g, &format!("{size:?} {shelf}"));
            press(&mut g, shelf);
        }
        press(&mut g, "menu");
        scan(&mut g, &format!("{size:?} pause"));
    }
    assert!(bad.is_empty(), "{} buttons, {tried} presses:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn news_comes_back_with_a_saved_city() {
    let mut g = game();
    begin(&mut g, "byblos");
    let old = |i: u64| Message { tick: i, text: format!("News {i}"), at: Some(pos(3, 4)), bad: i == 9, left: 5.0 };
    g.messages = (0..230).map(old).collect();
    g.save("News");
    g.load("News.sufet");
    assert_eq!(g.messages.len(), 200, "the oldest are let go");
    assert_eq!(g.messages[199], Message { left: 0.0, ..old(229) }, "kept, but not shown afresh");
    g.start("byblos").unwrap();
    assert!(g.messages.is_empty());
}
#[test]
fn orders_take_other_keys_and_keep_them() {
    let usual = save::Settings::default();
    let ids: BTreeSet<_> = keys::KEYS.iter().map(|k| k.id).collect();
    let given: Vec<_> = keys::KEYS.iter().map(|k| k.key).filter(|k| !k.is_empty()).collect();
    let caps: BTreeSet<_> = given.iter().collect();
    assert_eq!((ids.len(), caps.len()), (keys::KEYS.len(), given.len()), "no two alike");
    assert_eq!((usual.order_of("backspace"), usual.order_of("m")), (Some("clear"), Some("world")));
    assert_eq!((usual.order_of(""), usual.key_of("left")), (None, ""), "only the arrows move the view");

    let mut g = game();
    press(&mut g, "menu:options");
    press(&mut g, "opt:keys");
    press(&mut g, "key:road");
    key(&mut g, "up");
    assert_eq!(g.asking, Some("road"), "an arrow always moves the view");
    key(&mut g, "h");
    assert_eq!(g.asking, None);
    press(&mut g, "key:undo");
    key(&mut g, "escape");
    assert_eq!((g.asking, g.dialog), (None, Some(Dialog::Keys)), "Esc only stops asking");
    let s = g.profile.settings.clone();
    assert_eq!((s.key_of("road"), s.key_of("house"), s.key_of("undo")), ("h", "r", "u"));
    press(&mut g, "dialog:back");
    assert_eq!(g.dialog, Some(Dialog::Options));
    press(&mut g, "dialog:back");
    begin(&mut g, "byblos");
    key(&mut g, "h");
    assert_eq!(g.tool, Some(Tool::Road));
    // They are kept with the profile, and the usual ones come back when asked for.
    let read = save::Profile::read(&g.profile.write()).unwrap();
    assert_eq!(read.settings, s);
    g.act(Act::UsualKeys(true));
    let s = &g.profile.settings;
    assert_eq!((s.order_of("w"), s.order_of("d"), s.order_of("f")), (Some("up"), Some("right"), Some("view_fire")));
    assert_eq!((s.key_of("view_water"), s.key_of("view_damage")), ("", ""), "they gave their keys away");
    // One of them can be given another.
    let mut s = s.clone();
    assert!(s.bind("view_water", "k"));
    assert_eq!((s.order_of("k"), s.order_of("w")), (Some("view_water"), Some("up")));
    g.act(Act::UsualKeys(false));
    assert_eq!(g.profile.settings, usual);
}
#[test]
fn pages_open_by_their_keys() {
    let mut g = game();
    g.start("arwad").unwrap();
    g.draw();
    let pages = [
        ("1", Page::Labour),
        ("3", Page::Routes),
        ("m", Page::Routes),
        ("4", Page::Years),
        ("5", Page::Trade),
        ("6", Page::People),
        ("7", Page::Stores),
        ("8", Page::Messages),
        ("0", Page::Gods),
        ("-", Page::Treasury),
        ("=", Page::Overview),
        ("i", Page::Help),
    ];
    for (k, page) in pages {
        key(&mut g, k);
        assert_eq!(g.page, Some(page), "{k}");
        key(&mut g, k);
        assert_eq!(g.page, None, "{k} again");
    }
}
/// As in the old city builders.
#[test]
fn views_and_the_clock_have_their_keys() {
    use scene::Overlay;
    let mut g = game();
    begin(&mut g, "byblos");
    g.speed = 1;
    key(&mut g, "p");
    assert_eq!(g.speed, 0);
    let speeds: Vec<usize> = ["[", "]", "]", "]", "]", "["].map(|k| (key(&mut g, k), g.speed).1).into();
    assert_eq!(speeds, [0, 1, 2, 3, 3, 2], "slower never stops it");
    key(&mut g, "space");
    assert!(g.views, "with no last view, the list of them");
    let views = [
        ("w", Overlay::Water),
        ("f", Overlay::Fire),
        ("d", Overlay::Damage),
        ("c", Overlay::Crime),
        ("t", Overlay::Problems),
        ("x", Overlay::Tax),
        ("z", Overlay::Health),
    ];
    for (k, view) in views {
        key(&mut g, k);
        assert_eq!(g.overlay, view, "{k}");
    }
    let shown = ["z", "space", "space"].map(|k| (key(&mut g, k), g.overlay).1);
    assert_eq!(shown, [Overlay::None, Overlay::Health, Overlay::None]);
    key(&mut g, "l");
    assert!(g.note.as_ref().unwrap().0.contains("company"));
    // Control and Z undoes, as everywhere.
    key(&mut g, "r");
    drag(&mut g, pos(33, 34), pos(36, 34));
    let roads = world(&g).map.road.iter().filter(|r| **r).count();
    g.input(Input::Key("ctrl".into(), true));
    key(&mut g, "z");
    assert!(world(&g).map.road.iter().filter(|r| **r).count() < roads);
}
#[test]
fn a_picture_shows_the_city_alone() {
    let mut g = game();
    begin(&mut g, "byblos");
    g.time = 0.0;
    key(&mut g, "f12");
    assert!(std::mem::take(&mut g.snap));
    let (all, controls) = (g.draw().quads.len(), g.hits.len());
    let city = g.picture().quads.len();
    assert!(city < all && city > 1000, "{city} of {all}");
    assert_eq!((g.bare, g.hits.len()), (false, controls), "the interface is as it was");
    g.keep_picture(b"one");
    g.keep_picture(b"two");
    let kept: Vec<String> = g.host.list().into_iter().filter(|n| n.starts_with("pictures/")).collect();
    assert_eq!(kept.len(), 2, "{kept:?}");
    // Hidden by a key, and back with Esc without opening the menu.
    key(&mut g, "f10");
    assert!(g.bare && g.hits.is_empty());
    key(&mut g, "escape");
    assert!(!g.bare && g.dialog.is_none() && !g.hits.is_empty());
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

#[test]
fn the_codex_opens_from_the_menu_a_briefing_and_a_building() {
    let mut g = game();
    press(&mut g, "menu:codex");
    press(&mut g, "codex:mission");
    press(&mut g, "leaf:sarepta");
    assert_eq!(g.codex.open.as_deref(), Some("sarepta"));
    press(&mut g, "codex:more");
    assert_eq!(g.codex.open.as_deref(), Some("tyre"));
    key(&mut g, "escape");
    assert_eq!((g.dialog, g.codex.open.as_deref()), (Some(Dialog::Codex), None), "back to the list first");
    key(&mut g, "escape");
    assert_eq!((g.dialog, g.screen), (None, Screen::Menu));
    press(&mut g, "menu:campaign");
    press(&mut g, "voyage:voyage");
    press(&mut g, "site:byblos");
    press(&mut g, "brief:history");
    key(&mut g, "escape");
    assert_eq!((g.dialog, g.screen), (None, Screen::Briefing), "straight back to the briefing");
    g.start("tyre").unwrap();
    let (at, kind) = world(&g).buildings.iter().next().map(|(i, b)| (i, g.defs.b(b.def).id.clone())).unwrap();
    let leaf = g.pack.codex.on(&kind).unwrap().id.clone();
    g.selected = Some(at);
    g.draw();
    press(&mut g, "info:history");
    assert_eq!((g.dialog, g.codex.open.as_deref()), (Some(Dialog::Codex), Some(leaf.as_str())));
    key(&mut g, "escape");
    assert!(g.dialog.is_none() && g.selected.is_some());
}
/// The free paper under the goals holds the latest news, and never more.
#[test]
fn the_latest_news_lie_under_the_goals() {
    let mut g = game();
    begin(&mut g, "byblos");
    g.world.as_mut().unwrap().story.stages.clear();
    let news =
        |i: u64| Message { tick: i, text: format!("News of day {i}"), at: Some(pos(3, 4)), bad: false, left: 0.0 };
    g.messages = (0..60).map(news).collect();
    for (size, least) in [((1920, 1080), 8), ((1280, 800), 2), ((1024, 720), 0)] {
        g.input(Input::Resize(size.0, size.1));
        g.draw();
        let shown = g.hits.iter().filter(|h| h.key == "latest").count();
        assert!(shown >= least && shown < 60, "{shown} at {size:?}");
        assert!(g.rolls.seen.iter().all(|r| r.key != "card" || r.most == 0), "it scrolls at {size:?}");
    }
    g.input(Input::Resize(1920, 1080));
    g.draw();
    let at = g.cam;
    press(&mut g, "latest");
    assert_ne!(g.cam, at);
}
/// An order that is not on the list would be shown to the player as a dash.
#[test]
#[should_panic(expected = "no order")]
#[cfg(debug_assertions)]
fn unknown_orders_are_noticed() {
    save::Settings::default().key_of("fastest");
}
#[test]
fn a_hero_is_called_and_sent_on_a_quest_from_the_page_of_heroes() {
    let mut g = game();
    let mut w = data::start("ugarit", 1).unwrap();
    w.city.money = 50_000;
    // Any town will do for this one.
    let mut defs = g.defs.clone();
    defs.lore.heroes.iter_mut().for_each(|h| h.wants.clear());
    g.defs = defs.clone();
    g.enter(w);
    all_parts(&mut g);
    key(&mut g, "b");
    assert_eq!(g.page, Some(Page::Heroes));
    assert!(g.hits.iter().any(|h| h.key == "call:aqhat"));
    press(&mut g, "call:aqhat");
    assert!(world(&g).legends.champions.is_empty(), "there is no hall");
    let w = g.world.as_mut().unwrap();
    let hall = &defs.buildings[defs.find("hero_hall").unwrap()];
    let road = (0..w.map.terrain.len()).map(|i| w.map.at(i)).filter(|p| w.map.is_road(*p)).collect::<Vec<_>>();
    let mut beside =
        road.iter().flat_map(|r| [pos(r.x + 1, r.y), pos(r.x, r.y + 1), pos(r.x - 3, r.y), pos(r.x, r.y - 3)]);
    let at = beside.find(|p| w.can_place(hall, *p).is_ok()).expect("room by the road");
    w.apply(&defs, &Command::Build { kind: "hero_hall".into(), at }).unwrap();
    // A street counts once somebody lives on it.
    let house = &defs.buildings[defs.find("house").unwrap()];
    let ends = road.iter().flat_map(|r| [pos(r.x + 1, r.y), pos(r.x, r.y + 1), pos(r.x - 2, r.y), pos(r.x, r.y - 2)]);
    let at = { ends }.find(|p| w.can_place(house, *p).is_ok()).expect("room for a house");
    w.apply(&defs, &Command::Build { kind: "house".into(), at }).unwrap();
    for id in w.buildings.ids() {
        if let Some(h) = &mut w.buildings.get_mut(id).unwrap().house {
            (h.people, w.city.people, w.city.arrived) = (8, 8, 8);
        }
    }
    w.rebuild(&defs);
    (0..TICKS_PER_DAY).for_each(|_| w.step(&defs));
    g.draw();
    assert!(world(&g).free_hall(&defs).is_some());
    assert_eq!(world(&g).may_call(&defs, 0).err(), None);
    press(&mut g, "call:aqhat");
    let w = g.world.as_mut().unwrap();
    assert_eq!(w.legends.champions.len(), 1);
    (0..13 * TICKS_PER_DAY).for_each(|_| w.step(&defs));
    g.draw();
    press(&mut g, "find:aqhat");
    assert_eq!(g.page, None, "the city is shown, with the hero in the middle");
    let id = world(&g).hero_walker(0).unwrap();
    g.walker = Some(id);
    g.draw();
    press(&mut g, "info:heroes");
    assert_eq!(g.page, Some(Page::Heroes));
}
/// A mission offers what it allows and nothing else; a kind with nothing in it
/// keeps its button, which does nothing.
#[test]
fn menus_hold_only_what_the_mission_allows() {
    let mut g = game();
    begin(&mut g, "byblos");
    g.draw();
    let has = |g: &Game, key: &str| g.hits.iter().any(|h| h.key == key);
    let food = g.hits.iter().find(|h| h.key == "shelf:food").expect("the button is still drawn");
    assert!(matches!(food.act, Act::Nothing), "food comes with a later part");
    all_parts(&mut g);
    g.draw();
    press(&mut g, "shelf:food");
    g.draw();
    assert!(
        has(&g, "build:fishing_quay") && has(&g, "build:goat_fold") && !has(&g, "build:barley_farm"),
        "and barley not at all"
    );
    let army = g.hits.iter().find(|h| h.key == "shelf:army").expect("the button is still drawn");
    assert!(matches!(army.act, Act::Nothing) && !army.tip.is_empty());
    press(&mut g, "shelf:army");
    assert!(g.shelf != Some(sim::Category::Army));
}
/// The next part of a mission begins with a window, an offer of silver waits for
/// its turn behind it, and both can be read again.
#[test]
fn stories_and_offers_open_one_after_the_other() {
    let mut g = game();
    begin(&mut g, "byblos");
    let w = g.world.as_mut().unwrap();
    w.story.at = 1;
    w.loan.offer = 2000;
    let from = w.loan.lender.clone();
    let tell = |kind| Event { tick: 1, at: None, kind };
    w.events.push(tell(EventKind::NewStage { stage: 1 }));
    w.events.push(tell(EventKind::LoanOffered { from, money: 2000 }));
    g.update(0.25);
    g.draw();
    assert_eq!(g.dialog, Some(Dialog::Stage));
    press(&mut g, "stage:on");
    g.update(0.25);
    g.draw();
    assert_eq!(g.dialog, Some(Dialog::Loan));
    let had = g.world.as_ref().unwrap().city.money;
    press(&mut g, "loan:take");
    assert_eq!((g.dialog, g.world.as_ref().unwrap().city.money), (None, had + 2000));
    press(&mut g, "overview");
    press(&mut g, "stage:again");
    assert_eq!(g.dialog, Some(Dialog::Stage));
    key(&mut g, "escape");
    press(&mut g, "treasury");
    press(&mut g, "loan:repay");
    assert_eq!(g.world.as_ref().unwrap().loan.owed, 0);
}
