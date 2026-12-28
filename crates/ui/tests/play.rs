//! The interface, worked as a player works it: by pointing and pressing.
mod common;
use common::*;
use std::collections::BTreeSet;

/// The tools beside the shelves close them; what lies on a shelf leaves it open.
/// Go to the last part of the mission, where every building is open.
fn all_parts(g: &mut Game) {
    g.world.as_mut().unwrap().open_all();
}
#[test]
fn a_shelf_closes_when_something_else_is_taken() {
    let mut g = game();
    g.start("dor").unwrap();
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
    let i = g.defs.partner(&partner).unwrap();
    if !world(&g).city.routes[i].open {
        let money = world(&g).city.money;
        press(&mut g, "route:open");
        assert_eq!(world(&g).city.money, money - g.defs.partners[i].cost);
    }
    assert!(world(&g).city.routes[i].open);
    press(&mut g, "trade");
    // Each ware has a list: no trade, sell, buy.
    let list =
        |g: &Game| g.hits.iter().filter(|h| matches!(h.act, Act::List(_))).map(|h| h.key.clone()).collect::<Vec<_>>();
    let sold = list(&g).into_iter().find(|k| {
        press(&mut g, k);
        press(&mut g, &format!("{k}1"));
        world(&g).city.trade.contains(&Trade::Export)
    });
    press(&mut g, &sold.expect("somebody buys something"));
    assert!(g.hits.iter().any(|h| h.key.ends_with('0')));
    // The list does not outlive the page.
    key(&mut g, "escape");
    assert_eq!(g.page, Some(Page::Trade));
    key(&mut g, "escape");
    assert_eq!(g.page, None);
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
    for _ in 0..TICKS_PER_MONTH {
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
fn numbers_are_grouped() {
    assert_eq!([number(0), number(999), number(1000), number(-1234567)], ["0", "999", "1,000", "-1,234,567"]);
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
fn corsairs_are_paid_on_the_army_page() {
    let mut g = game();
    g.start("kition").unwrap();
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
/// The sign in the corner of a building leads to its page, and that to others.
#[test]
fn every_building_explains_itself() {
    let mut g = game();
    g.start("tyre").unwrap();
    let all: Vec<_> =
        world(&g).buildings.iter().map(|(i, b)| (i, g.defs.b(b.def).id.clone(), b.house.is_some())).collect();
    let work = all.iter().find(|b| !b.2).unwrap().clone();
    let home = all.iter().find(|b| b.2).unwrap().clone();
    for (at, kind, _) in [work, home] {
        g.selected = Some(at);
        g.audit = Some(Default::default());
        g.draw();
        // The window lies in the middle of the city, between the top bar and the side.
        let (w, h) = g.units();
        let paper = g.audit.take().unwrap().papers.pop().unwrap();
        let off = (2 * paper.x + paper.w - (w - ui::SIDE), 2 * paper.y + paper.h - (h + ui::TOP));
        assert!(off.0.abs() <= 1 && off.1.abs() <= 1, "{off:?} beside the middle");
        press(&mut g, "info:help");
        assert_eq!(g.codex.open.as_deref(), Some(kind.as_str()));
        let more = g.pack.codex.about(&kind).next().unwrap().id.clone();
        press(&mut g, &format!("see:{more}"));
        assert_eq!(g.codex.open.as_ref(), Some(&more));
        press(&mut g, &format!("about:{kind}"));
        assert_eq!(g.codex.open.as_deref(), Some(kind.as_str()), "and round again");
        key(&mut g, "escape");
        key(&mut g, "escape");
        assert_eq!((g.dialog, g.codex.open.as_deref()), (Some(Dialog::Codex), Some(kind.as_str())), "step by step");
        key(&mut g, "escape");
        assert!(g.dialog.is_none() && g.selected == Some(at), "back in the city");
    }
}
/// Each page has a picture, and the city in it goes on living.
#[test]
fn every_page_of_the_codex_has_a_picture() {
    let part = |n: usize| {
        let g = game();
        let one = |l: &data::codex::Leaf| match g.scene_of(l) {
            Some(Ok(d)) => {
                // Only those are there who are asked for, and nobody came to harm.
                let asked = |word: &str| l.scene.iter().filter(|s| s.starts_with(word)).count();
                let (people, w) = (d.world().walkers.iter().count(), d.world());
                let fires = w.buildings.iter().filter(|(_, b)| b.burning > 0).count();
                let empty = w.buildings.iter().filter(|(_, b)| b.house.as_ref().is_some_and(|h| h.people == 0)).count();
                let worn = w.buildings.iter().filter(|(_, b)| b.fire.max(b.damage) > sim::RISK_FULL / 2).count();
                let wrong = (people, fires, empty, worn) != (asked("walker "), asked("burning "), 0, 0);
                wrong.then(|| format!("{}: {people} people, {fires} fires, {empty} empty, {worn} worn", l.id))
            }
            Some(Err(e)) => Some(format!("{}: {e}", l.id)),
            None => Some(format!("{}: no picture", l.id)),
        };
        g.pack.codex.0.iter().skip(n).step_by(4).filter_map(one).collect::<Vec<_>>()
    };
    let bad: Vec<String> = std::thread::scope(|t| {
        let work: Vec<_> = (0..4).map(|n| t.spawn(move || part(n))).collect();
        work.into_iter().flat_map(|w| w.join().unwrap()).collect()
    });
    let g = game();
    assert!(bad.is_empty(), "{bad:#?}");
    let stage = |lines: &[&str]| {
        let lines: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
        ui::Diorama::new(&g.defs, g.pack.scenarios[0].clone(), &lines)
    };
    assert!(stage(&["of pyramid"]).is_err() && stage(&["dance 3 4"]).is_err());
}
/// A letter that the faces were not asked for would be drawn as a question mark.
#[test]
fn every_character_of_every_text_can_be_written() {
    fn walk(dir: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()) {
            if e.is_dir() {
                walk(&e, found);
            } else if e.extension().is_some_and(|x| x == "ron" || x == "po" || x == "rs") {
                found.push(e);
            }
        }
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = vec![];
    ["data", "crates/ui/src", "crates/sim/src", "crates/data/src", "crates/scene/src"]
        .iter()
        .for_each(|d| walk(&root.join(d), &mut files));
    assert!(files.len() > 50);
    let g = game();
    let mut lost = std::collections::BTreeMap::new();
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap();
        let strange = |c: &char| !c.is_control() && !g.assets.can_write(*c);
        text.chars().filter(strange).for_each(|c| {
            lost.entry(c).or_insert(f.clone());
        });
    }
    assert!(lost.is_empty(), "{lost:?}");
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
        let shown = g.hits.iter().filter(|h| h.key.starts_with("latest:")).count();
        assert!(shown >= least && shown < 60, "{shown} at {size:?}");
        assert!(g.rolls.seen.iter().all(|r| r.key != "card" || r.most == 0), "it scrolls at {size:?}");
    }
    g.input(Input::Resize(1920, 1080));
    g.draw();
    let at = g.cam;
    let last = g.hits.iter().find(|h| h.key.starts_with("latest:")).unwrap().key.clone();
    press(&mut g, &last);
    assert_ne!(g.cam, at);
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

fn jars_for_tyre() -> sim::Demand {
    sim::Demand {
        year: 0,
        month: 0,
        from: "Tyre".into(),
        good: Good::Purple,
        loads: 3,
        months: 9,
        pay: 0,
        text: "They need jars.".into(),
        nation: None,
    }
}
/// Whoever asks for something opens a window, and again before the time is up. It has a
/// button to send the goods as soon as there are enough.
#[test]
fn a_request_opens_a_window_and_is_repeated() {
    let mut g = game();
    g.enter(data::start("sidon", 1).unwrap());
    let w = g.world.as_mut().unwrap();
    (w.scenario.demands, w.fortunes.peace) = (vec![], true);
    let now = w.date();
    w.scenario.demands.push(sim::Demand { year: now.year, month: now.month + 1, ..jars_for_tyre() });
    let mut seen = vec![];
    for _ in 0..sim::TICKS_PER_MONTH * 11 {
        g.world.as_mut().unwrap().step(&g.defs);
        g.hear();
        g.hear();
        match g.dialog {
            Some(Dialog::Asked(0)) => {
                let w = g.world.as_ref().unwrap();
                seen.push(w.months_until(w.city.asked[0].due));
                g.draw();
                let send = g.hits.iter().find(|h| h.key == "asked:send").unwrap();
                assert!(matches!(send.act, Act::Nothing), "the stores are empty");
                press(&mut g, "asked:later");
                assert_eq!(g.dialog, None);
            }
            _ => g.dialog = None,
        }
    }
    assert_eq!(seen, [9, 6, 3, 1]);
    assert!(g.world.as_ref().unwrap().city.asked.is_empty(), "the time is up");
    // The same with full stores.
    g.enter(data::demo_town(&g.defs));
    let w = g.world.as_mut().unwrap();
    let store = w.buildings.iter().find(|(_, b)| g.defs.b(b.def).id == "storehouse").unwrap().0;
    w.buildings.get_mut(store).unwrap().stock[Good::Purple.i()] = 900;
    let last = w.scenario.demands.len() as u16;
    w.scenario.demands.push(sim::Demand { year: 99, ..jars_for_tyre() });
    w.city.asked = vec![sim::Asked { demand: last, due: w.tick + 90_000, ready: true }];
    g.dialog = Some(Dialog::Asked(last));
    g.draw();
    press(&mut g, "asked:send");
    assert!(g.dialog.is_none() && g.world.as_ref().unwrap().city.asked.is_empty());
}
/// Put off for want of goods, a request comes back by itself once they are all there: once,
/// not whenever a load comes and goes, and again only after most of them have gone.
#[test]
fn a_request_comes_back_when_the_goods_are_there() {
    let mut g = game();
    g.enter(data::demo_town(&g.defs));
    let defs = g.defs.clone();
    let w = g.world.as_mut().unwrap();
    let store = w.buildings.iter().find(|(_, b)| defs.b(b.def).id == "storehouse").unwrap().0;
    let last = w.scenario.demands.len() as u16;
    w.scenario.demands.push(sim::Demand { year: 99, ..jars_for_tyre() });
    w.city.asked = vec![sim::Asked { demand: last, due: w.tick + 90_000, ready: false }];
    // The days until a window opens, with so many units in store.
    let wait = |g: &mut Game, units: i32| {
        g.world.as_mut().unwrap().buildings.get_mut(store).unwrap().stock[Good::Purple.i()] = units;
        for _ in 0..sim::TICKS_PER_DAY * 3 {
            g.world.as_mut().unwrap().step(&defs);
            g.hear();
            g.hear();
            if g.dialog == Some(Dialog::Asked(last)) {
                return true;
            }
            g.dialog = None;
        }
        false
    };
    assert!(!wait(&mut g, 200), "one load is missing");
    assert!(wait(&mut g, 300));
    g.draw();
    press(&mut g, "asked:later");
    assert!(!wait(&mut g, 200) && !wait(&mut g, 300), "told already");
    assert!(!wait(&mut g, 0) && wait(&mut g, 400), "a new stock is news again");
    g.draw();
    press(&mut g, "asked:send");
    let w = world(&g);
    assert!(w.city.asked.is_empty() && w.stored(&g.defs, Good::Purple) == 100);
}

/// A picture that nobody needs costs battery.
#[test]
fn the_picture_is_quick_only_while_something_happens() {
    let mut g = game();
    let rest = |g: &mut Game| (0..30).for_each(|_| g.update(0.05));
    rest(&mut g);
    assert_eq!(g.pace(), 30, "the menu");
    g.input(Input::Move(300, 300));
    assert_eq!(g.pace(), 60, "a hand is at work");
    begin(&mut g, "byblos");
    g.speed = 1;
    rest(&mut g);
    assert_eq!(g.pace(), 60, "people walk");
    g.speed = 0;
    assert_eq!(g.pace(), 20, "they stand");
    // A stick that trembles is no hand; one that is pushed is.
    g.input(Input::Stick(ui::Stick::Left, 0.05, 0.02));
    g.update(0.05);
    assert_eq!(g.pace(), 20);
    g.input(Input::Stick(ui::Stick::Left, 0.9, 0.0));
    g.update(0.05);
    assert_eq!(g.pace(), 60);
    g.input(Input::Stick(ui::Stick::Left, 0.0, 0.0));
    g.input(Input::Down(Button::Left));
    rest(&mut g);
    assert_eq!(g.pace(), 60, "a button is held");
    g.input(Input::Up(Button::Left));
    // The player can ask for less.
    press(&mut g, "menu");
    press(&mut g, "pause:options");
    press(&mut g, "opt:thrift");
    key(&mut g, "escape");
    key(&mut g, "escape");
    assert!(g.dialog.is_none());
    g.speed = 1;
    rest(&mut g);
    assert_eq!(g.pace(), 30);
    g.input(Input::Key("left".into(), true));
    rest(&mut g);
    assert_eq!(g.pace(), 60, "the view moves");
}

/// From the news of a version to the moment when the host puts it in place.
#[test]
fn a_new_version_is_offered_in_the_menu_and_put_in_place_when_asked() {
    let mut g = game();
    let found = || Update::Ready("9.0.0".into());
    // Without a host that can do it there is no such choice.
    press(&mut g, "menu:options");
    assert!(!g.hits.iter().any(|h| h.key == "opt:look"));
    key(&mut g, "escape");
    g.updates = true;
    g.updated(found());
    g.update(0.1);
    g.draw();
    assert_eq!(g.dialog, Some(Dialog::Update));
    // No is no, until the game starts again.
    press(&mut g, "dialog:back");
    g.update(0.1);
    assert_eq!((g.dialog, g.errand), (None, None));
    // By hand, from the options.
    press(&mut g, "menu:options");
    press(&mut g, "opt:look");
    assert_eq!((g.errand.take(), &g.update), (Some(Errand::Look), &Update::Looking));
    g.updated(found());
    g.draw();
    press(&mut g, "update:go");
    assert_eq!((g.errand.take(), &g.update), (Some(Errand::Fetch), &Update::Loading(0)));
    g.updated(Update::Loading(50));
    g.draw();
    g.updated(Update::Fetched("9.0.0".into()));
    g.draw();
    assert_eq!((g.dialog, g.errand), (Some(Dialog::Update), None), "it asks before it starts again");
    press(&mut g, "update:go");
    assert_eq!(g.errand.take(), Some(Errand::Place));
}
#[test]
fn a_new_version_asks_before_it_ends_a_game_and_loses_nothing() {
    let mut g = game();
    g.updates = true;
    g.profile.settings.autosave = false;
    g.enter(data::demo_town(&g.defs.clone()));
    g.updated(Update::Ready("9.0.0".into()));
    g.update(0.1);
    assert_eq!(g.dialog, None);
    // Loading goes on when its window is closed, and then the player is not thrown out.
    g.act(Act::Update(Errand::Fetch));
    g.draw();
    press(&mut g, "dialog:back");
    g.errand = None;
    // Not while something is being built, but as soon as the hands are free.
    g.act(Act::Tool(Tool::Road));
    g.updated(Update::Fetched("9.0.0".into()));
    g.update(0.1);
    assert_eq!(g.dialog, None);
    g.act(Act::Back);
    g.update(0.1);
    g.draw();
    assert_eq!((g.dialog, g.errand), (Some(Dialog::Update), None));
    // To play on is no request, and it is not asked twice.
    press(&mut g, "dialog:back");
    g.update(0.1);
    assert_eq!((g.dialog, g.errand), (None, None));
    g.world.as_mut().unwrap().step(&g.defs.clone());
    g.act(Act::Update(Errand::Place));
    assert!(g.host.list().iter().any(|n| n.starts_with(ui::save::AUTOSAVE)), "the city is kept first");
}
/// An amount for the year: all that is wanted at first, less step by step, and never below nothing.
#[test]
fn a_person_sets_how_much_is_sold_in_a_year() {
    let mut g = game();
    let mut w = data::demo_town(&g.defs);
    w.city.routes.iter_mut().for_each(|r| r.open = true);
    g.enter(w);
    g.draw();
    press(&mut g, "trade");
    press(&mut g, "trade:pottery");
    press(&mut g, "trade:pottery1");
    let i = Good::Pottery.i();
    assert_eq!((world(&g).city.trade[i], world(&g).city.level[i]), (Trade::Export, 0), "nothing is held back");
    let set = |g: &Game| world(g).city.yearly.get(&Good::Pottery).copied();
    assert_eq!(set(&g), None, "as much as there are takers for");
    press(&mut g, "yearly:pottery-");
    let first = set(&g).expect("a limit");
    press(&mut g, "yearly:pottery-");
    assert!(set(&g).unwrap() < first && first % LOAD == 0);
    for _ in 0..100 {
        press(&mut g, "yearly:pottery-");
    }
    assert_eq!(set(&g), Some(0));
    for _ in 0..100 {
        press(&mut g, "yearly:pottery+");
    }
    assert_eq!(set(&g), None);
}
/// A storehouse and a granary take everything, or nothing, at one press.
#[test]
fn a_store_takes_all_or_nothing_at_one_press() {
    let mut g = game();
    g.enter(data::demo_town(&g.defs));
    for kind in ["storehouse", "granary"] {
        let w = g.world.as_ref().unwrap();
        let id = w.buildings.iter().find(|(_, b)| g.defs.b(b.def).id == kind).map(|(id, _)| id);
        let Some(id) = id else { panic!("no {kind}") };
        g.selected = Some(id);
        let count = |g: &Game, o| {
            let b = g.world.as_ref().unwrap().buildings.get(id).unwrap();
            Good::ALL.iter().filter(|x| x.is_food() == (kind == "granary") && b.orders[x.i()] == o).count()
        };
        let all = count(&g, Order::Accept);
        assert!(all > 3);
        for (key, order) in [("order:all:refuse", Order::Refuse), ("order:all:accept", Order::Accept)] {
            g.draw();
            press(&mut g, key);
            assert_eq!(count(&g, order), all, "{kind} {key}");
        }
        // And no more of one good than is set, step by step.
        let (key, good) = if kind == "granary" { ("cheese", Good::Cheese) } else { ("clay", Good::Clay) };
        let most = |g: &Game| g.world.as_ref().unwrap().buildings.get(id).unwrap().most.get(&good).copied();
        let mut seen = vec![most(&g)];
        for line in [1, 7, 0] {
            g.draw();
            press(&mut g, &format!("most:{key}"));
            g.draw();
            press(&mut g, &format!("most:{key}{line}"));
            seen.push(most(&g));
        }
        let part = if kind == "granary" { 300 } else { 400 };
        assert_eq!(seen, [None, Some(7 * part), Some(part), None]);
        // What it is told to send away has no such limit to set.
        g.draw();
        press(&mut g, &format!("order:{key}"));
        g.draw();
        press(&mut g, &format!("order:{key}3"));
        g.draw();
        assert_eq!(g.world.as_ref().unwrap().buildings.get(id).unwrap().orders[good.i()], Order::Empty);
        assert!(!g.hits.iter().any(|h| h.key == format!("most:{key}")));
    }
}
