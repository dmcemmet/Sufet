//! The interface, worked as a player works it: by pointing and pressing.
use scene::{Assets, Rect};
use sim::*;
use std::collections::{BTreeMap, BTreeSet};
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
    press(g, "voyage:voyage");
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
#[test]
fn a_shelf_closes_when_something_else_is_taken() {
    let mut g = game();
    g.start("arwad").unwrap();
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
    for k in ["r", "h", "x"] {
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
    assert!(has(&g, "affair:favours") && !has(&g, "affair:war"));
    // Even if the war page was open in another city.
    g.affair = Affair::War;
    g.draw();
    press(&mut g, "affair:favours");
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
        for a in ["affair:war", "affair:favours", "affair:trade"] {
            press(&mut g, a);
        }
    }
    let rival = known.iter().copied().find(|i| world(&g).relation(*i).stance == Stance::Rival).unwrap();
    let id = g.defs.partners[rival].id.clone();
    press(&mut g, &format!("partner:{id}"));
    press(&mut g, "affair:favours");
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
        let p = g.wish.plan;
        met.insert((0, p.land as usize));
        met.insert((1, p.size));
        assert!((1..=9999).contains(&p.seed));
    }
    assert_eq!(met.len(), 12, "{met:?}");
    press(&mut g, "size0");
    press(&mut g, "purse2");
    press(&mut g, "seed+");
    press(&mut g, "lively0");
    press(&mut g, "free:start");
    assert!(!world(&g).scenario.lively);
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
    let host = std::mem::replace(&mut g.host, Box::new(Memory::default()));
    let g = Game::new(ART.clone(), host).unwrap();
    let s = &g.profile.settings;
    assert_eq!((s.music, s.edge_scroll, s.language), (5, true, words::Lang::Polish));
}
#[test]
fn a_new_player_is_greeted_in_the_computers_language() {
    #[derive(Default)]
    struct Warsaw(Memory);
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

/// Words stay on their paper, on their button and off each other. Languages differ
/// in length, so each one is tried.
const SHELVES: [&str; 11] =
    ["food", "water", "raw", "industry", "storage", "safety", "faith", "culture", "beauty", "army", "works"];

fn tidy(g: &Game, what: &str) -> Vec<String> {
    let a = g.audit.as_ref().unwrap();
    assert!(a.texts.len() > 5 && !a.papers.is_empty() || !what.contains("leaf"), "{what}: nothing was seen");
    // Lines may touch above and below, but not side by side.
    let apart = |a: &Rect, b: &Rect| {
        a.x + a.w + 2 <= b.x || b.x + b.w + 2 <= a.x || a.y + a.h <= b.y + 4 || b.y + b.h <= a.y + 4
    };
    let within = |t: &Rect, r: &Rect| t.x >= r.x && t.x + t.w <= r.x + r.w && t.y >= r.y && t.y + t.h <= r.y + r.h + 3;
    let mut out: Vec<String> = a.cut.iter().map(|t| format!("{what}: '{t}' was cut short")).collect();
    for (i, (r, t)) in a.texts.iter().enumerate() {
        if t.trim().is_empty() {
            continue;
        }
        let (sw, sh) = g.units();
        if !within(r, &scene::rect(0, 0, sw, sh)) {
            out.push(format!("{what}: '{t}' runs off the screen"));
        }
        for p in a.papers.iter().filter(|p| p.has(r.x, r.y)) {
            if !within(r, &p.inset(8)) {
                out.push(format!("{what}: '{t}' runs off its paper"));
            }
        }
        // The bronze rim is four units wide.
        for f in a.faces.iter().filter(|f| !apart(r, f)) {
            if r.x < f.x + 5 || r.x + r.w > f.x + f.w - 5 || r.y < f.y || r.y + r.h > f.y + f.h + 1 {
                let key = g.hits.iter().find(|h| h.r == *f).map_or("?", |h| &h.key);
                out.push(format!("{what}: '{t}' does not fit the button {key}"));
            }
        }
        for (q, u) in a.texts[i + 1..].iter().filter(|(q, u)| !u.trim().is_empty() && !apart(r, q)) {
            // The shadow under a line that lies on the open city.
            if t != u {
                out.push(format!("{what}: '{t}' and '{u}' overlap at {},{}", q.x, q.y));
            }
        }
    }
    out
}
/// A storehouse without a dock, an army in every state, a fleet on its way and
/// neighbours in every mood.
fn besieged(d: &Defs, w: &mut World) {
    w.city.money = 1_234_567;
    let shed = &d.buildings[d.find("storehouse").unwrap()];
    let at = (0..w.map.terrain.len()).map(|i| w.map.at(i)).find(|p| w.can_place(shed, *p).is_ok()).unwrap();
    w.apply(d, &Command::Build { kind: "storehouse".into(), at }).unwrap();
    for (i, r) in w.city.relations.iter_mut().enumerate().filter(|(_, r)| r.stance != Stance::Distant) {
        r.stance = [Stance::Rival, Stance::Friend, Stance::Lord, Stance::Vassal][i % 4];
        (r.revolt, r.owed, r.provoked) = (i % 8 == 3, 1400, i % 4 == 0);
        r.regard = if i % 4 == 0 { 0 } else { 80 };
    }
    // Wait for one of the rivals to declare war.
    while w.city.threats.is_empty() {
        w.step(d);
    }
    let company = |id: u16| Company {
        id,
        troop: Troop::ALL[id as usize % 2],
        home: Id::default(),
        men: COMPANY,
        morale: 10 * id as i32,
        post: (id == 1).then_some(at),
        broken: id == 2,
        away: id == 3,
        guests: (id == 7).then_some((1, 1 << 40)),
    };
    w.city.companies = (1..=7).map(company).collect();
    let campaign = |nation, home| Campaign {
        nation,
        aim: Aim::Conquer,
        companies: vec![3],
        due: w.tick + 3000,
        home,
        galleys: 1,
        loot: 0,
    };
    w.city.campaigns = vec![campaign(0, false), campaign(1, true)];
}
/// The world beyond, at three moments: nothing begun, games called, everything
/// under way at once in a late year.
fn afar(d: &Defs, w: &mut World, moment: usize) {
    match moment {
        0 => {}
        1 => w.tick = TICKS_PER_YEAR + 100 * TICKS_PER_DAY,
        _ => {
            w.city.champion = Some(Entry { art: Art::Song, trained: true });
            w.city.voyages = vec![Voyage { venture: 6, due: w.tick + 9000, escort: true }];
            w.city.festival = Some(Festival { god: God::Eshmun, scale: Scale::Grand, due: w.tick + 900 });
            (w.city.games_won, w.city.renown) = (2, 48);
            // Carthage cannot be its own colony.
            let second = if w.scenario.id.starts_with("carthage") { "nora" } else { "qart" };
            for (n, id) in ["utica", second].iter().enumerate() {
                let i = d.partners.iter().position(|p| p.id == *id).unwrap();
                w.inherit(d, id, 70);
                w.city.relations[i].stance = Stance::Vassal;
                w.city.relations[i].revolt = n == 1;
            }
        }
    }
}
// Two fingers and a wheel

fn scroll(g: &mut Game, x: f32, y: f32, exact: bool) {
    g.input(Input::Scroll { x, y, exact });
    g.draw();
}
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
    key(&mut g, "f2");
    assert!(g.note.as_ref().unwrap().0.contains("Shift"), "nothing is marked yet");
    g.input(Input::Key("shift".into(), true));
    key(&mut g, "f2");
    g.input(Input::Key("shift".into(), false));
    let marked = g.places[0].unwrap();
    assert!(marked.dist(pos(20, 30)) <= 1);
    g.cam = scene::Camera::at(pos(50, 50), 2);
    key(&mut g, "f2");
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
    assert_eq!((world(&g).bond(i), world(&g).relation(i).regard), ("Sister city", 75));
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
/// A city where everything that can be built is short of workers.
#[test]
fn a_long_list_of_troubles_stands_in_two_columns_and_scrolls() {
    let mut g = game();
    g.input(Input::Resize(1024, 720));
    let mut w = data::start("sandbox", 1).unwrap();
    let defs = g.defs.clone();
    w.city.money = 1_000_000;
    for d in &defs.buildings {
        let spot = (0..w.map.terrain.len()).map(|i| w.map.at(i)).find(|p| w.can_place(d, *p).is_ok());
        if let Some(at) = spot {
            let _ = w.apply(&defs, &Command::Build { kind: d.id.clone(), at });
        }
    }
    g.enter(w);
    g.audit = Some(Default::default());
    g.draw();
    press(&mut g, "overview");
    let faults = tidy(&g, "troubles");
    assert!(faults.is_empty(), "{faults:#?}");
    let rows = |g: &Game| g.hits.iter().filter(|h| h.key == "trouble").map(|h| h.r).collect::<Vec<_>>();
    let seen = rows(&g);
    assert!(seen.iter().any(|a| seen.iter().any(|b| a.y == b.y && a.x < b.x)), "two columns");
    let roll = g.rolls.seen.iter().find(|r| r.key == "Overview").expect("it scrolls").most;
    assert!(roll > 0);
    // The wheel brings the last ones into sight, and nothing leaves the paper.
    g.input(Input::Move(seen[0].x + 5, seen[0].y + 5));
    (0..60).for_each(|_| g.input(Input::Scroll { x: 0.0, y: -3.0, exact: false }));
    g.draw();
    assert_ne!(rows(&g), seen);
    let faults = tidy(&g, "troubles, below");
    assert!(faults.is_empty(), "{faults:#?}");
}
#[test]
fn words_fit_in_every_language() {
    let bad: Vec<String> = std::thread::scope(|t| {
        // The second is a Steam Deck, held in the hands.
        let sizes = [(1024, 720), DECK, TV, (1366, 768), (1920, 1080), (3840, 2160)];
        let runs: Vec<_> = words::Lang::ALL
            .into_iter()
            .flat_map(|lang| sizes.map(|size| t.spawn(move || misfits(lang, size))))
            .collect();
        runs.into_iter().flat_map(|r| r.join().unwrap()).collect()
    });
    assert!(bad.is_empty(), "{} faults:\n{}", bad.len(), bad.join("\n"));
}
const DECK: (i32, i32) = (1280, 800);
/// A television, across the room from a controller.
const TV: (i32, i32) = (1280, 720);
fn misfits(lang: words::Lang, size: (i32, i32)) -> BTreeSet<String> {
    let mut bad = BTreeSet::new();
    {
        let mut g = game();
        g.input(Input::Resize(size.0, size.1));
        g.audit = Some(Default::default());
        words::speak(lang);
        words::watch();
        let mut look = |g: &mut Game, what: &str| {
            g.draw();
            let what = format!("{} {}x{} {what}", lang.name(), size.0, size.1);
            bad.extend(tidy(g, &what));
            if size == DECK {
                let all = g.rolls.seen.iter();
                bad.extend(all.map(|r| format!("{what}: '{}' has to scroll by {}", r.key, r.most)));
            }
        };
        (g.pad.held, g.deck) = (size == DECK || size == TV, size == DECK);
        look(&mut g, "menu");
        g.crashed("/home/somebody/.local/share/sufet/last crash.txt".into());
        look(&mut g, "crashed");
        key(&mut g, "escape");
        for k in ["menu:options", "menu:credits", "menu:load"] {
            press(&mut g, k);
            look(&mut g, k);
            key(&mut g, "escape");
        }
        press(&mut g, "menu:codex");
        for part in ["people", "mission", "city", "god"] {
            press(&mut g, &format!("codex:{part}"));
            look(&mut g, &format!("codex {part}"));
        }
        for l in g.pack.codex.0.clone() {
            g.act(Act::Read(l.id.clone()));
            look(&mut g, &format!("codex {}", l.id));
        }
        key(&mut g, "escape");
        key(&mut g, "escape");
        press(&mut g, "menu:maps");
        look(&mut g, "maps");
        press(&mut g, "blank2");
        look(&mut g, "editor");
        press(&mut g, "bench:save");
        g.act(Act::Write);
        look(&mut g, "a name for a map");
        g.input(Input::Text("Ważna mapa".into()));
        press(&mut g, "save:new");
        for l in [pos(95, 48), pos(0, 48)] {
            g.bench.as_mut().unwrap().land.stroke(l, Ground::Rock, 1);
            g.bench.as_mut().unwrap().land.lift(false);
            g.update(0.2);
            g.update(0.2);
            look(&mut g, "a faulty map");
        }
        key(&mut g, "escape");
        look(&mut g, "editor's menu");
        press(&mut g, "pause:leave");
        press(&mut g, "pause:leave");
        look(&mut g, "maps, with one");
        press(&mut g, "play0");
        look(&mut g, "free play on a map of one's own");
        key(&mut g, "escape");
        key(&mut g, "escape");
        press(&mut g, "menu:free");
        for i in 0..data::mapgen::Land::ALL.len() {
            press(&mut g, &format!("land{i}"));
            look(&mut g, "free play");
        }
        key(&mut g, "escape");
        let all = g.pack.voyages.campaigns.clone();
        g.profile.done = all.iter().flat_map(|c| &c.sites).map(|s| s.id.clone()).collect();
        press(&mut g, "menu:campaign");
        look(&mut g, "campaigns, won");
        for c in &all {
            press(&mut g, &format!("voyage:{}", c.id));
            look(&mut g, &c.id);
            for s in &c.sites {
                press(&mut g, &format!("site:{}", s.id));
                look(&mut g, &s.id);
                key(&mut g, "escape");
            }
            key(&mut g, "escape");
        }
        key(&mut g, "escape");
        for id in [
            "town",
            "byblos",
            "sarepta",
            "tyre",
            "arwad",
            "kition",
            "carthage",
            "gadir",
            "tyre_siege",
            "sidon",
            "carthage_war",
            "sandbox",
            "lixus",
            "carthage_sufet",
            "tyre_alexander",
        ] {
            let mut w = if id == "town" { data::demo_town(&g.defs) } else { data::start(id, 1).unwrap() };
            // The latest demands and threats of the mission, all at once.
            let n = w.scenario.demands.len().min(3);
            w.city.asked = (0..n).map(|i| Asked { demand: i as u16, due: 9 * TICKS_PER_DAY }).collect();
            let n = w.scenario.raids.len().min(2);
            w.city.threats = (0..n).map(|i| Threat { raid: i as u16, due: 40 * TICKS_PER_DAY }).collect();
            if id == "sandbox" {
                besieged(&g.defs, &mut w);
            }
            g.enter(w);
            look(&mut g, id);
            for k in
                ["overview", "labour", "people", "treasury", "trade", "gods", "army", "stores", "messages", "views"]
            {
                press(&mut g, k);
                look(&mut g, &format!("{id} {k}"));
            }
            for k in ["rite:great", "rite:grand"] {
                press(&mut g, "gods");
                press(&mut g, k);
                look(&mut g, k);
                key(&mut g, "escape");
            }
            for k in SHELVES {
                press(&mut g, &format!("shelf:{k}"));
                look(&mut g, &format!("{id} shelf {k}"));
            }
            press(&mut g, "shelf:beauty");
            press(&mut g, "tool:avenue");
            look(&mut g, "avenue");
            key(&mut g, "escape");
            for n in [0, 1, 2] {
                afar(&g.defs, g.world.as_mut().unwrap(), n);
                press(&mut g, "routes");
                press(&mut g, "world:voyages");
                look(&mut g, &format!("{id} voyages {n}"));
                key(&mut g, "escape");
            }
            press(&mut g, "people");
            press(&mut g, "people:years");
            look(&mut g, &format!("{id} years"));
            key(&mut g, "escape");
            for d in [Dialog::Won, Dialog::Lost, Dialog::Options, Dialog::Keys, Dialog::Pause] {
                g.dialog = Some(d);
                look(&mut g, &format!("{id} {d:?}"));
            }
            // How every mission ends.
            for site in all.iter().flat_map(|c| &c.sites).filter(|_| id == "lixus") {
                g.dialog = Some(Dialog::Won);
                let was = std::mem::replace(&mut g.world.as_mut().unwrap().scenario.id, site.id.clone());
                look(&mut g, &format!("the end of {}", site.id));
                g.world.as_mut().unwrap().scenario.id = was;
            }
            g.dialog = None;
            press(&mut g, "routes");
            for i in 0..g.defs.partners.len() {
                if !world(&g).knows(&g.defs, i) {
                    continue;
                }
                let k = format!("partner:{}", g.defs.partners[i].id);
                press(&mut g, &k);
                let peace = world(&g).fortunes.peace;
                for a in ["affair:war", "affair:favours", "affair:trade"].into_iter().skip(peace as usize) {
                    press(&mut g, a);
                    look(&mut g, &format!("{id} {k} {a}"));
                }
            }
            key(&mut g, "f1");
            for k in ["leaf0", "leaf1"] {
                press(&mut g, k);
                look(&mut g, k);
            }
            key(&mut g, "escape");
            for id in world(&g).buildings.ids() {
                g.selected = Some(id);
                look(&mut g, "building");
            }
            g.selected = None;
            for id in world(&g).walkers.ids() {
                g.walker = Some(id);
                look(&mut g, "walker");
            }
            g.walker = None;
        }
        // Word from the markets, two at a time, with every route open.
        for id in ["shiqmona", "kommos", "myriandos", "memphis", "delos"] {
            let mut w = data::start(id, 1).unwrap();
            w.city.routes.iter_mut().for_each(|r| r.open = true);
            let all = w.fortunes.markets.clone();
            g.enter(w);
            press(&mut g, "trade");
            for two in all.windows(2) {
                let now = two.iter().map(|m| Market { year: 0, month: 0, months: 14, ..m.clone() }).collect();
                g.world.as_mut().unwrap().fortunes.markets = now;
                look(&mut g, &format!("{id} trade, {:?} and {:?}", two[0].good, two[1].good));
            }
            press(&mut g, "trade:routes");
            for i in (0..g.defs.partners.len()).filter(|i| world(&g).knows(&g.defs, *i)).collect::<Vec<_>>() {
                let k = format!("partner:{}", g.defs.partners[i].id);
                press(&mut g, &k);
                look(&mut g, &format!("{id} {k}"));
            }
            key(&mut g, "escape");
        }
        let missing = if lang == words::Lang::English { vec![] } else { words::missing() };
        // Each language is offered under its own name; keys and files have but one.
        let own = |m: &String| {
            words::Lang::ALL.iter().any(|l| l.name() == m)
                || keys::KEYS.iter().any(|k| keys::cap(k.key) == *m)
                || m.chars().count() <= 2
                || ["crash.txt", "/sufet/", "Ważna mapa"].iter().any(|f| m.contains(f))
        };
        bad.extend(missing.into_iter().filter(|m| !own(m)).map(|m| format!("{} lacks '{m}'", lang.name())));
    }
    bad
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
    assert!(!g.press("top:blockade"));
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
                    let got = g.pressed.as_ref().map(|p| p.0.clone());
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
    let caps: BTreeSet<_> = keys::KEYS.iter().map(|k| k.key).collect();
    assert_eq!((ids.len(), caps.len()), (keys::KEYS.len(), keys::KEYS.len()), "no two alike");
    assert_eq!((usual.order_of("z"), usual.order_of("=")), (Some("undo"), Some("closer")));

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
    g.act(Act::OldKeys);
    assert_eq!(g.profile.settings, usual);
}
#[test]
fn pages_open_by_their_keys() {
    let mut g = game();
    g.start("arwad").unwrap();
    g.draw();
    let pages = [
        ("o", Page::Overview),
        ("l", Page::Labour),
        ("p", Page::People),
        ("t", Page::Treasury),
        ("g", Page::Stores),
        ("b", Page::Trade),
        ("m", Page::Routes),
        ("f", Page::Gods),
        ("n", Page::Messages),
        ("y", Page::Years),
        ("f1", Page::Help),
    ];
    for (k, page) in pages {
        key(&mut g, k);
        assert_eq!(g.page, Some(page), "{k}");
        key(&mut g, k);
        assert_eq!(g.page, None, "{k} again");
    }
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
    assert_eq!(g.open.as_deref(), Some("sarepta"));
    press(&mut g, "codex:more");
    assert_eq!(g.open.as_deref(), Some("tyre"));
    key(&mut g, "escape");
    assert_eq!((g.dialog, g.open.as_deref()), (Some(Dialog::Codex), None), "back to the list first");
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
    assert_eq!((g.dialog, g.open.as_deref()), (Some(Dialog::Codex), Some(leaf.as_str())));
    key(&mut g, "escape");
    assert!(g.dialog.is_none() && g.selected.is_some());
}
