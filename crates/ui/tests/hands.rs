//! The map editor, writing names, and playing with a controller.
mod common;
use common::*;
use std::collections::BTreeSet;

fn land(g: &Game) -> &TileMap {
    &g.bench.as_ref().unwrap().land.world.map
}
fn write(g: &mut Game, s: &str) {
    g.input(Input::Text(s.into()));
    g.draw();
}
/// Press and let go, with a frame after each, as on a real screen.
fn pad(g: &mut Game, b: PadButton) {
    g.input(Input::Pad(b, true));
    g.draw();
    g.input(Input::Pad(b, false));
    g.draw();
}
fn hold(g: &mut Game, seconds: f32) {
    for _ in 0..(seconds * 30.0) as usize {
        g.update(1.0 / 30.0);
        g.draw();
    }
}
fn roads(g: &Game) -> usize {
    world(g).map.road.iter().filter(|r| **r).count()
}
/// The control under the controller's pointer.
fn chosen(g: &Game) -> String {
    g.chosen().unwrap_or_default().to_string()
}

#[test]
fn a_map_is_drawn_saved_changed_and_played() {
    let mut g = game();
    press(&mut g, "menu:maps");
    press(&mut g, "blank1");
    assert_eq!((g.screen, land(&g).w), (Screen::Atelier, 64));
    // A strip of rock, and back again.
    press(&mut g, "ground:Rock");
    press(&mut g, "width3");
    drag(&mut g, pos(30, 30), pos(38, 30));
    let rocks = |g: &Game| land(g).terrain.iter().filter(|t| **t == Terrain::Rock).count();
    assert_eq!(rocks(&g), 11 * 3, "three wide, and one more at each end");
    key(&mut g, "u");
    assert_eq!(rocks(&g), 0);
    g.input(Input::Key("shift".into(), true));
    key(&mut g, "u");
    g.input(Input::Key("shift".into(), false));
    assert_ne!(rocks(&g), 0);
    // What is not saved is asked about, and cannot be played.
    press(&mut g, "bench:play");
    assert_eq!(g.dialog, Some(Dialog::KeepMap));
    write(&mut g, "Wyspa: Żółwi/");
    assert_eq!(g.text, "Wyspa Żółwi", "a file's name has no such signs");
    key(&mut g, "enter");
    assert!(g.dialog.is_none() && g.host.read("Wyspa Żółwi.map").is_some());
    press(&mut g, "bench:play");
    assert_eq!(g.screen, Screen::Free);
    press(&mut g, "purse2");
    press(&mut g, "free:start");
    let w = g.world.as_ref().unwrap();
    assert_eq!((w.map.w, w.city.money), (64, 15000));
    assert_eq!(w.map.terrain[w.map.i(pos(34, 30))], Terrain::Rock);
    // It is on the list, and goes when asked twice.
    press(&mut g, "menu");
    press(&mut g, "pause:leave");
    press(&mut g, "menu:maps");
    press(&mut g, "unmap0");
    assert_eq!(g.maps.len(), 1);
    press(&mut g, "unmap0");
    assert!(g.maps.is_empty() && g.host.read("Wyspa Żółwi.map").is_none());
}
#[test]
fn leaving_a_map_warns_and_closing_the_program_keeps_it() {
    let mut g = game();
    press(&mut g, "menu:free");
    press(&mut g, "free:edit");
    let before = land(&g).text();
    press(&mut g, "ground:Trees");
    drag(&mut g, pos(48, 48), pos(50, 50));
    g.closing();
    let kept = String::from_utf8(g.host.read("Unsaved map.map").unwrap()).unwrap();
    assert!(kept == land(&g).text() && kept != before);
    key(&mut g, "escape");
    press(&mut g, "pause:leave");
    assert_eq!(g.screen, Screen::Atelier, "asked first");
    press(&mut g, "pause:leave");
    assert_eq!((g.screen, g.bench.is_none(), g.maps.len()), (Screen::Maps, true, 1));
}
#[test]
fn a_broken_file_among_the_maps_harms_nothing() {
    let mut files = proof::Memory::default();
    files.write("odd.map", b"\xff\x00 no map").unwrap();
    files.write("tiny.map", b"E,\n~S\n").unwrap();
    let mut g = Game::new(ART.clone(), Box::new(files)).unwrap();
    g.draw();
    press(&mut g, "menu:maps");
    assert!(g.maps.len() == 2 && g.maps.iter().all(|m| m.size.is_none()));
    press(&mut g, "play0");
    press(&mut g, "map0");
    assert_eq!(g.screen, Screen::Maps);
}
#[test]
fn a_name_is_written_and_corrected() {
    let mut g = game();
    g.start("byblos").unwrap();
    g.draw();
    press(&mut g, "menu");
    press(&mut g, "pause:save");
    press(&mut g, "field");
    let long = g.text.chars().count();
    (0..long + 3).for_each(|_| key(&mut g, "backspace"));
    write(&mut g, "Gebl");
    key(&mut g, "left");
    write(&mut g, "a");
    key(&mut g, "home");
    key(&mut g, "delete");
    write(&mut g, "g");
    assert_eq!(g.text, "gebal");
    write(&mut g, &"x".repeat(99));
    assert_eq!(g.text.chars().count(), 40);
    // Esc leaves the field first, and the window next.
    key(&mut g, "escape");
    assert_eq!(g.dialog, Some(Dialog::Save));
    press(&mut g, "save:new");
    assert!(g.host.list().iter().any(|n| n.starts_with("gxxx") && n.ends_with("ebal.sufet")), "{:?}", g.host.list());
}

#[test]
fn a_controller_goes_from_the_menu_into_a_city_and_builds() {
    let mut g = game();
    pad(&mut g, PadButton::Down);
    assert_eq!(chosen(&g), "menu:campaign", "the first press shows where the pointer is");
    pad(&mut g, PadButton::Down);
    assert_eq!(chosen(&g), "menu:free");
    pad(&mut g, PadButton::Up);
    pad(&mut g, PadButton::A);
    assert_eq!((g.screen, chosen(&g).as_str()), (Screen::Voyages, "voyage:voyage"));
    pad(&mut g, PadButton::A);
    assert_eq!((g.screen, chosen(&g).as_str()), (Screen::Chart, "site:byblos"));
    pad(&mut g, PadButton::A);
    assert_eq!((g.screen, chosen(&g).as_str()), (Screen::Briefing, "brief:start"));
    pad(&mut g, PadButton::A);
    assert_eq!(g.screen, Screen::City);
    assert_eq!(chosen(&g), "", "the pointer rests over the land");
    // Take the road tool from the sidebar, and lay a road by holding A.
    g.cam = scene::Camera::at(pos(34, 30), 1);
    let roads = |g: &Game| g.world.as_ref().unwrap().map.road.iter().filter(|r| **r).count();
    let before = roads(&g);
    pad(&mut g, PadButton::X);
    assert_eq!(chosen(&g), "tool:road");
    pad(&mut g, PadButton::A);
    assert_eq!((&g.tool, chosen(&g).as_str()), (&Some(Tool::Road), ""));
    g.input(Input::Pad(PadButton::A, true));
    (0..4).for_each(|_| pad(&mut g, PadButton::Right));
    g.input(Input::Pad(PadButton::A, false));
    assert_eq!(roads(&g), before + 5);
    pad(&mut g, PadButton::Y);
    assert_eq!(roads(&g), before, "Y takes it back");
    pad(&mut g, PadButton::B);
    assert!(g.tool.is_none());
    pad(&mut g, PadButton::B);
    assert!(g.dialog.is_none(), "B does not open the menu");
}
#[test]
fn shelves_pages_and_windows_open_and_close_with_a_controller() {
    let mut g = game();
    g.start("arwad").unwrap();
    g.draw();
    pad(&mut g, PadButton::X);
    pad(&mut g, PadButton::Down);
    assert_eq!(chosen(&g), "shelf:food");
    pad(&mut g, PadButton::A);
    assert!(chosen(&g).starts_with("build:"), "{}", chosen(&g));
    pad(&mut g, PadButton::B);
    assert!(g.shelf.is_none() && chosen(&g).starts_with("shelf:"), "back among the shelves: {}", chosen(&g));
    pad(&mut g, PadButton::B);
    assert_eq!(chosen(&g), "");
    pad(&mut g, PadButton::Y);
    assert_eq!(chosen(&g), "overview");
    pad(&mut g, PadButton::A);
    assert_eq!(g.page, Some(Page::Overview));
    pad(&mut g, PadButton::Rb);
    assert_eq!(g.page, Some(Page::Labour));
    pad(&mut g, PadButton::B);
    assert!(g.page.is_none() && chosen(&g).is_empty());
    pad(&mut g, PadButton::View);
    assert!(g.views && chosen(&g).starts_with("view:"));
    pad(&mut g, PadButton::Down);
    pad(&mut g, PadButton::A);
    assert!(!g.views && g.overlay != scene::Overlay::None);
    let speed = g.speed;
    pad(&mut g, PadButton::Rb);
    assert_eq!(g.speed, speed + 1);
    pad(&mut g, PadButton::Menu);
    assert_eq!((g.dialog, chosen(&g).as_str()), (Some(Dialog::Pause), "pause:resume"));
    pad(&mut g, PadButton::Menu);
    assert!(g.dialog.is_none());
}
/// Whatever is chosen from a shelf is in hand, and the next press of A builds it.
#[test]
fn a_controller_takes_buildings_from_the_shelves_to_the_land() {
    let mut g = game();
    g.enter(data::demo_town(&g.defs.clone()));
    g.draw();
    pad(&mut g, PadButton::X);
    let shelves: Vec<_> = g.choices().into_iter().filter(|k| k.starts_with("shelf:")).collect();
    let mut taken = 0;
    for shelf in shelves {
        let open = |g: &mut Game| {
            pad(g, PadButton::X);
            assert!(g.choose(&shelf));
            pad(g, PadButton::A);
        };
        pad(&mut g, PadButton::B);
        open(&mut g);
        let things = g.choices();
        for thing in things {
            // Twice, for the second time it is in hand already.
            for _ in 0..2 {
                assert!(g.choose(&thing), "{thing}");
                pad(&mut g, PadButton::A);
                assert!(g.tool.is_some() && g.shelf.is_none(), "{thing} from {shelf}");
                assert_eq!(chosen(&g), "", "the pointer is over the land with {thing}");
                open(&mut g);
            }
            taken += 1;
        }
        pad(&mut g, PadButton::B);
        pad(&mut g, PadButton::B);
        pad(&mut g, PadButton::B);
    }
    assert!(taken > 20, "only {taken}");
}
#[test]
fn a_well_is_built_with_nothing_but_a_controller() {
    let mut g = game();
    g.start("tyre").unwrap();
    g.draw();
    let wells = |g: &Game| world(g).buildings.iter().filter(|(_, b)| g.defs.b(b.def).id == "well").count();
    let before = wells(&g);
    pad(&mut g, PadButton::X);
    assert!(g.choose("shelf:water"));
    pad(&mut g, PadButton::A);
    assert!(g.choose("build:well"));
    pad(&mut g, PadButton::A);
    // Tile by tile, until there is room.
    for _ in 0..40 {
        pad(&mut g, PadButton::A);
        if wells(&g) > before {
            break;
        }
        pad(&mut g, PadButton::Right);
    }
    assert_eq!(wells(&g), before + 1);
}
/// Every control of every window can be reached with the four directions.
#[test]
fn every_control_can_be_reached_with_a_controller() {
    let mut g = game();
    g.enter(data::demo_town(&g.defs.clone()));
    g.draw();
    let mut bad = vec![];
    let pages = [Page::Overview, Page::Labour, Page::People, Page::Treasury, Page::Trade, Page::Routes, Page::Gods];
    let more = [Page::Voyages, Page::Army, Page::Stores, Page::Messages, Page::Years, Page::Help, Page::Heroes];
    for p in pages.into_iter().chain(more) {
        g.page = Some(p);
        bad.extend(unreached(&mut g, &format!("{p:?}")));
    }
    g.page = None;
    for d in [Dialog::Pause, Dialog::Options, Dialog::Keys, Dialog::Pad, Dialog::Save, Dialog::Codex] {
        g.act(Act::Dialog(d));
        bad.extend(unreached(&mut g, &format!("{d:?}")));
    }
    g.dialog = None;
    g.act(Act::LeaveCity);
    for s in [Screen::Menu, Screen::Voyages, Screen::Free, Screen::Maps] {
        g.act(Act::Go(s));
        bad.extend(unreached(&mut g, &format!("{s:?}")));
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
/// Walk from the first control in all directions, as far as they lead.
fn unreached(g: &mut Game, what: &str) -> Vec<String> {
    use std::collections::BTreeSet;
    pad(g, PadButton::L3);
    let start = g.choices();
    let ways = [PadButton::Down, PadButton::Right, PadButton::Left, PadButton::Up];
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut next: Vec<String> = start.first().cloned().into_iter().collect();
    while let Some(k) = next.pop() {
        if !seen.insert(k.clone()) {
            continue;
        }
        for w in ways {
            if g.choose(&k) {
                pad(g, w);
                g.draw();
                next.push(chosen(g));
            }
        }
    }
    let left = start.into_iter().filter(|k| !seen.contains(k));
    left.map(|k| format!("{what}: {k}")).collect()
}
#[test]
fn a_mouse_and_a_controller_work_together() {
    let mut g = game();
    g.start("arwad").unwrap();
    g.draw();
    let spot = pos(30, 30);
    g.cam = scene::Camera::at(spot, 1);
    hold(&mut g, 9.0);
    // The right touchpad points, and A does what it does there.
    g.act(Act::Tool(Tool::Road));
    let at = pos(33, 28);
    point(&mut g, at);
    assert!(!g.hides_pointer());
    let had = g.world.as_ref().unwrap().map.is_road(at);
    pad(&mut g, PadButton::A);
    assert!(!had && g.world.as_ref().unwrap().map.is_road(at), "at the mouse, and not in the middle");
    // The left stick moves the view, and leaves the pointer to the mouse.
    let cam = g.cam.x;
    g.input(Input::Stick(Stick::Left, 1.0, 0.0));
    hold(&mut g, 0.5);
    g.input(Input::Stick(Stick::Left, 0.0, 0.0));
    assert!(g.cam.x > cam && !g.hides_pointer());
    // With the mouse long at rest the controller takes the pointer.
    hold(&mut g, 9.0);
    g.input(Input::Stick(Stick::Left, 1.0, 0.0));
    hold(&mut g, 0.2);
    g.input(Input::Stick(Stick::Left, 0.0, 0.0));
    assert!(g.hides_pointer());
    // A mouse that is only knocked does not take it back.
    let (x, y) = g.cam.project(g.size(), at.x as f32, at.y as f32);
    g.input(Input::Move(x, y));
    pad(&mut g, PadButton::Right);
    g.input(Input::Move(x + 1, y + 1));
    assert!(g.hides_pointer());
    g.input(Input::Move(x + 40, y));
    assert!(!g.hides_pointer());
}
#[test]
fn sticks_and_triggers_move_zoom_scroll_and_repeat() {
    let mut g = game();
    g.start("arwad").unwrap();
    g.draw();
    let zoom = g.cam.zoom;
    pad(&mut g, PadButton::Lt);
    assert_eq!(g.cam.zoom, zoom - 1);
    g.input(Input::Stick(Stick::Left, 0.1, 0.1));
    let cam = (g.cam.x, g.cam.y);
    hold(&mut g, 0.5);
    assert_eq!((g.cam.x, g.cam.y), cam, "a stick at rest is not quite in the middle");
    g.act(Act::Dialog(Dialog::Codex));
    g.draw();
    g.input(Input::Pad(PadButton::Down, true));
    hold(&mut g, 0.2);
    let one = chosen(&g);
    hold(&mut g, 1.0);
    assert_ne!(chosen(&g), one, "held, it goes on");
    // Letting go of the window lets go of the buttons.
    g.release();
    let now = chosen(&g);
    hold(&mut g, 1.0);
    assert_eq!(chosen(&g), now);
}
#[test]
fn a_controller_paints_in_the_editor() {
    let mut g = game();
    press(&mut g, "menu:maps");
    press(&mut g, "blank2");
    let fields = |g: &Game| land(g).terrain.iter().filter(|t| **t == Terrain::Fertile).count();
    pad(&mut g, PadButton::X);
    assert!(g.choose("ground:Fertile"));
    pad(&mut g, PadButton::A);
    assert_eq!(chosen(&g), "");
    pad(&mut g, PadButton::Lb);
    assert_eq!(g.bench.as_ref().unwrap().width, 3);
    g.input(Input::Pad(PadButton::A, true));
    g.input(Input::Stick(Stick::Left, 1.0, 0.0));
    hold(&mut g, 1.0);
    g.input(Input::Stick(Stick::Left, 0.0, 0.0));
    g.input(Input::Pad(PadButton::A, false));
    assert!(fields(&g) > 30, "the land moves under the brush: {}", fields(&g));
    pad(&mut g, PadButton::Y);
    assert_eq!(fields(&g), 0, "and it was one stroke");
}
#[test]
fn a_field_asks_for_the_keyboard_only_when_a_controller_opened_it() {
    let mut g = game();
    g.steam_keys = true;
    press(&mut g, "menu:maps");
    press(&mut g, "blank0");
    press(&mut g, "bench:save");
    assert!(g.typing.is_some() && g.wants_keyboard().is_none(), "a mouse opened it: there is a keyboard");
    key(&mut g, "escape");
    key(&mut g, "escape");
    pad(&mut g, PadButton::Menu);
    assert!(g.choose("pause:save"));
    pad(&mut g, PadButton::A);
    assert!(g.typing.is_none(), "it waits to be chosen");
    assert!(g.choose("field"));
    pad(&mut g, PadButton::A);
    let r = g.wants_keyboard().unwrap();
    assert!(r.w > 100 && r.y > 0);
    // Steam's keyboard types like any other, and closes when the name is saved.
    write(&mut g, "Deck");
    key(&mut g, "enter");
    assert!(g.wants_keyboard().is_none() && g.host.read("Deck.map").is_some());
}
#[test]
fn without_steam_a_controller_writes_on_our_own_letters() {
    let mut g = game();
    press(&mut g, "menu:maps");
    press(&mut g, "blank0");
    pad(&mut g, PadButton::Menu);
    g.choose("pause:save");
    pad(&mut g, PadButton::A);
    g.choose("field");
    pad(&mut g, PadButton::A);
    assert_eq!(chosen(&g), "letter:a");
    assert!(g.wants_keyboard().is_none());
    for k in ["t", "y", "r", "space", "ł", "a", "erase"] {
        assert!(g.choose(&format!("letter:{k}")), "{k}");
        pad(&mut g, PadButton::A);
    }
    assert_eq!(g.text, "Tyr Ł");
    pad(&mut g, PadButton::B);
    assert_eq!((g.typing, g.dialog), (None, Some(Dialog::KeepMap)));
}
/// The two touchpads of a Steam Deck do not get in each other's way.
#[test]
fn the_left_touchpad_moves_the_land_and_the_right_one_the_pointer() {
    let mut g = game();
    g.enter(data::demo_town(&g.defs.clone()));
    g.deck = true;
    g.draw();
    let swipe = |g: &mut Game, way: (f32, f32), mouse: Option<(i32, i32)>| {
        for n in 0..=6 {
            let part = n as f32 / 6.0;
            g.input(Input::Thumb(Hand::Left, Some((way.0 * part, way.1 * part))));
            if let Some((x, y)) = mouse {
                g.input(Input::Move(x + n * 10, y));
            }
            g.update(1.0 / 30.0);
            g.draw();
        }
    };
    // Both thumbs at once: the land goes with the left, the pointer with the right.
    g.act(Act::Tool(Tool::Road));
    let before = g.cam;
    swipe(&mut g, (0.4, 0.2), Some((400, 300)));
    let held = g.cam;
    assert!(held.x < before.x && held.y < before.y, "the land hangs on the thumb");
    assert_eq!(g.pointer(), (460, 300));
    assert!(!g.hides_pointer(), "the arrow is the right thumb's");
    // It goes on a little, and stops.
    g.input(Input::Thumb(Hand::Left, None));
    hold(&mut g, 0.2);
    assert!(g.cam.x < held.x, "it glides");
    hold(&mut g, 3.0);
    let rest = g.cam;
    hold(&mut g, 0.5);
    assert_eq!((g.cam.x, g.cam.y, g.pointer()), (rest.x, rest.y, (460, 300)));
    // A thumb that rests before it lifts throws nothing.
    swipe(&mut g, (0.3, 0.0), None);
    hold(&mut g, 0.5);
    let there = g.cam;
    // What Steam makes of the same thumb does not count.
    let zoom = g.cam.zoom;
    g.input(Input::Scroll { x: 0.0, y: 1.0, exact: false });
    g.input(Input::Pad(PadButton::Up, true));
    g.input(Input::Stick(Stick::Left, 1.0, 0.0));
    g.input(Input::Thumb(Hand::Left, None));
    hold(&mut g, 0.3);
    assert_eq!((g.cam.x, g.cam.y, g.cam.zoom), (there.x, there.y, zoom));
    // Later it does, for it is another thumb's.
    hold(&mut g, 1.0);
    g.input(Input::Scroll { x: 0.0, y: 1.0, exact: false });
    assert_ne!(g.cam.zoom, zoom);
    // In a window it scrolls, and the land stays.
    let text = "A ship has come in.".to_string();
    g.messages = vec![Message { text, at: None, bad: false, tick: 0, left: 0.0 }; 60];
    g.act(Act::Open(Page::Messages));
    g.draw();
    let (land, roll) = (g.cam, g.rolls.seen[0].clone());
    assert!(roll.most > 0);
    swipe(&mut g, (0.0, -0.8), None);
    assert_eq!((g.cam.x, g.cam.y), (land.x, land.y));
    assert!(g.rolls.at(&roll.key) > 0, "the page moves");
}
#[test]
fn the_touchpads_tick_only_if_wished_for() {
    let mut g = game();
    g.enter(data::demo_town(&g.defs.clone()));
    g.draw();
    let left = |g: &mut Game| {
        g.buzz.clear();
        for n in 0..=20 {
            g.input(Input::Thumb(Hand::Left, Some((n as f32 * 0.02, 0.0))));
            g.update(0.05);
        }
        g.input(Input::Thumb(Hand::Left, None));
        std::mem::take(&mut g.buzz)
    };
    let right = |g: &mut Game, key: &str| {
        let at = |g: &Game, key: &str| g.hits.iter().find(|h| h.key == key).unwrap().r;
        g.input(Input::Move(700, 400));
        hold(g, 0.1);
        g.buzz.clear();
        let r = at(g, key);
        // Over the button, and about on it.
        for d in [4, 8, 12] {
            g.input(Input::Move(r.x + d, r.y + d));
            hold(g, 0.1);
        }
        std::mem::take(&mut g.buzz)
    };
    assert_eq!((left(&mut g), right(&mut g, "menu")), (vec![], vec![]), "this is no Deck");
    g.deck = true;
    let ticks = left(&mut g);
    assert!((4..=7).contains(&ticks.len()) && ticks.iter().all(|b| *b == Buzz::Tick(Hand::Left)), "{ticks:?}");
    assert_eq!(right(&mut g, "menu"), [Buzz::Tick(Hand::Right)], "once for each button");
    // With a tool in hand every tile is felt.
    g.act(Act::Tool(Tool::Road));
    g.draw();
    point(&mut g, pos(8, 30));
    hold(&mut g, 0.1);
    g.buzz.clear();
    point(&mut g, pos(9, 30));
    assert_eq!(g.buzz, [Buzz::Tick(Hand::Right)]);
    g.profile.settings.ticks = false;
    assert_eq!((left(&mut g), right(&mut g, "menu")), (vec![], vec![]));
}
#[test]
fn a_controller_shakes_at_important_news() {
    let mut g = game();
    g.enter(data::demo_town(&g.defs.clone()));
    let tell = |g: &mut Game, kind: EventKind| {
        // Each a month later, or it would be the same news again.
        g.time += 10.0;
        let w = g.world.as_mut().unwrap();
        w.tick += TICKS_PER_MONTH;
        let tick = w.tick;
        w.events = vec![Event { tick, kind, at: None }];
        g.buzz.clear();
        g.hear();
        std::mem::take(&mut g.buzz)
    };
    assert_eq!(tell(&mut g, EventKind::Quake), [], "nobody holds a controller");
    pad(&mut g, PadButton::Y);
    pad(&mut g, PadButton::B);
    assert_eq!(tell(&mut g, EventKind::Quake), [Buzz::Alarm]);
    assert_eq!(tell(&mut g, EventKind::Hungry), [Buzz::News]);
    assert_eq!(tell(&mut g, EventKind::CaravanArrived), [], "that is everyday news");
    // Two at once are one shake.
    let w = g.world.as_mut().unwrap();
    let tick = w.tick + TICKS_PER_MONTH;
    g.time += 10.0;
    w.events = [EventKind::Quake, EventKind::TombRobbed].map(|kind| Event { tick, kind, at: None }).into();
    g.hear();
    assert_eq!(std::mem::take(&mut g.buzz), [Buzz::Alarm]);
    g.profile.settings.alerts = false;
    assert_eq!(tell(&mut g, EventKind::Quake), []);
    // The two do not depend on each other.
    assert!(g.profile.settings.ticks);
}
/// The land can be moved while a street is being laid.
#[test]
fn a_street_grows_while_the_left_touchpad_moves_the_land() {
    let mut g = game();
    g.start("byblos").unwrap();
    g.deck = true;
    g.draw();
    let before = roads(&g);
    g.act(Act::Tool(Tool::Road));
    g.draw();
    g.input(Input::Pad(PadButton::Right, true));
    g.input(Input::Pad(PadButton::Right, false));
    g.input(Input::Pad(PadButton::A, true));
    for n in 0..10 {
        g.input(Input::Thumb(Hand::Left, Some((-0.02 * n as f32, -0.01 * n as f32))));
        g.update(1.0 / 30.0);
        g.draw();
    }
    g.input(Input::Pad(PadButton::A, false));
    assert!(roads(&g) > before + 1, "{} after {before}", roads(&g));
}
#[test]
fn the_buttons_on_the_back_and_the_sticks_are_shortcuts() {
    let mut g = game();
    g.enter(data::demo_town(&g.defs.clone()));
    g.deck = true;
    pad(&mut g, PadButton::L3);
    assert_eq!(g.speed, 0);
    pad(&mut g, PadButton::L3);
    assert_eq!(g.speed, 1);
    let of = |s: &str| Some(Tool::Build(s.into()));
    pad(&mut g, PadButton::L5);
    assert_eq!(g.tool, Some(Tool::Road));
    pad(&mut g, PadButton::R5);
    assert_eq!(g.tool, of("house"));
    pad(&mut g, PadButton::R4);
    assert_eq!(g.tool, Some(Tool::Clear));
    // The same as stands under the pointer, or the last tool where nothing does.
    let w = g.world.as_ref().unwrap();
    let at = |id: &str| w.buildings.iter().find(|(_, b)| g.defs.b(b.def).id == id).unwrap().1.at;
    let (fountain, open) = (at("fountain"), pos(8, 30));
    assert!(w.map.building_at(open).is_none());
    point(&mut g, fountain);
    pad(&mut g, PadButton::L4);
    assert_eq!(g.tool, of("fountain"));
    pad(&mut g, PadButton::L4);
    assert_eq!(g.tool, of("fountain"), "again it stays in hand");
    key(&mut g, "escape");
    assert!(g.tool.is_none());
    g.cam = scene::Camera::at(open, 1);
    point(&mut g, open);
    // As Steam sends it from the back of a Deck: a key, which leaves the controller in charge.
    hold(&mut g, 9.0);
    key(&mut g, "q");
    assert_eq!(g.tool, of("fountain"));
    assert!(g.pad.held);
    g.deck = false;
    hold(&mut g, 9.0);
    key(&mut g, "q");
    assert!(!g.pad.held, "elsewhere a key is a keyboard");
}
#[test]
fn the_editor_takes_up_the_ground_under_the_pointer() {
    let mut g = game();
    press(&mut g, "menu:maps");
    press(&mut g, "blank2");
    press(&mut g, "ground:Clay");
    drag(&mut g, pos(48, 48), pos(50, 48));
    press(&mut g, "ground:Trees");
    point(&mut g, pos(49, 48));
    key(&mut g, "q");
    assert_eq!(g.bench.as_ref().unwrap().ground, Ground::Clay);
}

#[test]
fn the_page_of_the_controller_turns_and_names_every_button_once() {
    use ui::controller::{Grip, TIMES, layout};
    let mut g = game();
    press(&mut g, "menu:options");
    press(&mut g, "opt:pad");
    assert_eq!(g.pad.sheet, 0);
    pad(&mut g, PadButton::Rb);
    assert_eq!(g.pad.sheet, 1);
    pad(&mut g, PadButton::Lb);
    pad(&mut g, PadButton::Lb);
    assert_eq!(g.pad.sheet, TIMES.len(), "it goes round");
    pad(&mut g, PadButton::B);
    assert_eq!(g.dialog, Some(Dialog::Options));
    // In a city, and in the map editor, the menu leads there and back.
    let w = data::demo_town(&g.defs);
    g.enter(w);
    for place in ["city", "editor"] {
        g.dialog = None;
        pad(&mut g, PadButton::Menu);
        press(&mut g, "pause:pad");
        assert_eq!(g.dialog, Some(Dialog::Pad), "{place}");
        pad(&mut g, PadButton::B);
        assert_eq!(g.dialog, Some(Dialog::Pause), "{place}");
        press(&mut g, "pause:options");
        press(&mut g, "opt:pad");
        pad(&mut g, PadButton::B);
        assert_eq!(g.dialog, Some(Dialog::Options), "{place}");
        g.act(Act::NewMap(0));
    }
    for i in 0..TIMES.len() {
        let all: Vec<Grip> = layout(i).concat().into_iter().map(|x| x.0).collect();
        assert!(all.iter().enumerate().all(|(n, g)| !all[..n].contains(g)), "{all:?}");
        // Everything of a kind is in one group, left before right.
        let kind = |g: &Grip| match g {
            Grip::Key(PadButton::L3 | PadButton::R3) | Grip::Turn(_) | Grip::Pad(_) => 1,
            Grip::Key(b) if "LR".contains(&format!("{b:?}")[..1]) && format!("{b:?}").len() == 2 => 0,
            _ => 2,
        };
        for (n, group) in layout(i).iter().enumerate() {
            assert!(group.iter().all(|x| kind(&x.0) == n), "{group:?}");
        }
        // In the city every button does something; the arrows are one cross.
        let named = |b: &PadButton| all.contains(&Grip::Key(*b));
        assert!(i > 0 || PadButton::ALL.iter().take(16).all(named), "{all:?}");
    }
}

#[test]
fn settings_and_their_lists_need_nothing_but_a_controller() {
    let mut g = game();
    press(&mut g, "menu:options");
    (g.updates, g.deck) = (true, true);
    pad(&mut g, PadButton::Down);
    // Every control can be reached with the arrows alone.
    let all: BTreeSet<String> = g.choices().into_iter().collect();
    assert!(all.len() > 20, "{all:?}");
    let ways = [PadButton::Up, PadButton::Down, PadButton::Left, PadButton::Right];
    let (mut seen, mut left) = (BTreeSet::new(), vec![g.chosen().unwrap().to_string()]);
    while let Some(k) = left.pop() {
        if !seen.insert(k.clone()) {
            continue;
        }
        for w in ways {
            assert!(g.choose(&k), "{k}");
            pad(&mut g, w);
            left.push(g.chosen().unwrap().into());
        }
    }
    assert_eq!(seen, all);
    for key in ["opt:scale", "opt:lang", "opt:level", "opt:swipe", "opt:shake"] {
        // The list opens on what is chosen, and holds the controller.
        assert!(g.choose(key));
        pad(&mut g, PadButton::A);
        let items = g.choices();
        assert!(items.len() > 1 && items.iter().all(|i| i.starts_with(key)), "{items:?}");
        assert!(items.contains(&g.chosen().unwrap().to_string()));
        // B closes the list and not the window.
        pad(&mut g, PadButton::B);
        assert_eq!((g.dialog, g.chosen()), (Some(Dialog::Options), Some(key)));
        pad(&mut g, PadButton::A);
        g.choose(&items[0]);
        (1..items.len()).for_each(|_| pad(&mut g, PadButton::Down));
        assert_eq!(g.chosen(), items.last().map(|i| i.as_str()));
        pad(&mut g, PadButton::A);
        assert_eq!((g.dialog, g.chosen()), (Some(Dialog::Options), Some(key)), "back at the box");
    }
    let s = &g.profile.settings;
    assert_eq!((s.scale, s.language, s.swipe), (2, words::Lang::Polish, ui::Swipe::Zoom));
    assert!(s.alerts && s.ticks);
    // A tick and a slide.
    for (key, was) in [("opt:edge", s.edge_scroll), ("opt:light", s.light)] {
        assert!(g.choose(key));
        pad(&mut g, PadButton::A);
        let s = &g.profile.settings;
        assert_eq!(if key == "opt:edge" { s.edge_scroll } else { s.light }, !was);
    }
    let was = g.profile.settings.music;
    assert!(g.choose("opt:music-"));
    pad(&mut g, PadButton::A);
    assert_eq!(g.profile.settings.music, was - 1);
}
#[test]
fn a_press_beside_a_list_only_closes_it() {
    let mut g = game();
    press(&mut g, "menu:options");
    let before = g.profile.settings.clone();
    press(&mut g, "opt:level");
    assert!(g.hits.iter().any(|h| h.key == "opt:level0"));
    let at = g.hits.iter().find(|h| h.key == "opt:full").unwrap().r;
    let k = g.scale();
    g.input(Input::Move((at.x + 9) * k, (at.y + 9) * k));
    g.input(Input::Down(Button::Left));
    g.input(Input::Up(Button::Left));
    g.draw();
    assert!(!g.hits.iter().any(|h| h.key == "opt:level0"));
    assert_eq!((g.dialog, &g.profile.settings), (Some(Dialog::Options), &before));
}
/// Lay a thumb on a touchpad, move it so far and lift it.
fn stroke(g: &mut Game, hand: Hand, by: (f32, f32)) {
    for n in 0..=8 {
        let part = n as f32 / 8.0;
        g.input(Input::Thumb(hand, Some((by.0 * part, by.1 * part))));
        g.update(1.0 / 60.0);
        g.draw();
    }
    g.input(Input::Thumb(hand, None));
}
fn on_deck() -> Game {
    let mut g = game();
    g.start("tyre").unwrap();
    g.dialog = None;
    g.deck = true;
    g.input(Input::Resize(1280, 800));
    g.draw();
    hold(&mut g, 1.0);
    g
}
/// Whatever Steam makes of the pads, the pointer goes with one of them and its press clicks.
#[test]
fn a_touchpad_moves_the_pointer_and_clicks() {
    let mut g = on_deck();
    let was = g.pointer();
    stroke(&mut g, Hand::Right, (0.3, 0.2));
    let now = g.pointer();
    assert!(now.0 > was.0 + 50 && now.1 > was.1 + 30, "{was:?} to {now:?}");
    assert!(g.hides_pointer(), "the system's arrow lies elsewhere");
    // Steam's own reading of the same thumb is not a second hand.
    g.input(Input::Move(5, 5));
    g.input(Input::Stick(Stick::Right, 1.0, 0.0));
    g.input(Input::Pad(PadButton::R3, true));
    g.update(0.1);
    assert_eq!(g.pointer(), now);
    // The press presses what lies under the pointer, once, even if Steam clicks too.
    g.act(Act::Open(Page::Stores));
    g.draw();
    let r = g.hits.iter().find(|h| h.key == "help:page" || h.key.starts_with("help")).map(|h| h.r);
    let key = g.hits.iter().rev().find(|h| h.key == "page:close").map(|h| h.r).or(r).unwrap();
    for _ in 0..400 {
        let p = g.pointer();
        let (dx, dy) = (key.x + key.w / 2 - p.0, key.y + key.h / 2 - p.1);
        if dx.abs() < 4 && dy.abs() < 4 {
            break;
        }
        let unit = |d: i32| (d as f32 / 900.0).clamp(-0.4, 0.4);
        stroke(&mut g, Hand::Right, (unit(dx), unit(dy)));
    }
    g.input(Input::Squeeze(Hand::Right, true));
    g.input(Input::Down(Button::Left));
    g.input(Input::Squeeze(Hand::Right, false));
    g.input(Input::Up(Button::Left));
    assert!(g.page != Some(Page::Stores) || g.dialog.is_some(), "the button was pressed");
}
/// The pads change places, and the pointer keeps to the land unless it is let off.
#[test]
fn the_touchpads_can_be_swapped_and_the_pointer_set_free() {
    let mut g = on_deck();
    let far = |g: &mut Game, hand| {
        for _ in 0..6 {
            stroke(g, hand, (0.9, 0.0));
        }
        g.pointer().0
    };
    let edge = far(&mut g, Hand::Right);
    assert!((900..1200).contains(&edge), "it stays beside the panel: {edge}");
    g.profile.settings.free_pointer = true;
    assert_eq!(far(&mut g, Hand::Right), 1279);
    // In a window it goes everywhere anyway.
    g.profile.settings.free_pointer = false;
    g.act(Act::Dialog(Dialog::Pad));
    g.draw();
    assert_eq!(far(&mut g, Hand::Right), 1279);
    g.dialog = None;
    g.draw();
    g.profile.settings.swap_pads = true;
    let (cam, was) = (g.cam, g.pointer());
    stroke(&mut g, Hand::Left, (-0.4, 0.0));
    assert!(g.pointer().0 < was.0 - 100);
    assert_eq!((g.cam.x, g.cam.y), (cam.x, cam.y));
    let was = g.pointer();
    stroke(&mut g, Hand::Right, (0.3, 0.0));
    assert!(g.cam.x < cam.x);
    assert_eq!(g.pointer(), was);
}
/// A tile with open land about it, most of it towards smaller x.
fn meadow(g: &Game) -> Pos {
    let m = &world(g).map;
    let open = |p: &Pos| (-12..4).all(|x| (-2..4).all(|y| m.is_open(pos(p.x + x, p.y + y))));
    let inside = |p: &Pos| (14..m.w - 6).contains(&p.x) && (6..m.h - 6).contains(&p.y);
    (0..m.terrain.len()).map(|i| m.at(i)).filter(inside).find(open).unwrap()
}
/// A press that moves lays a street, longer than the pad is wide.
#[test]
fn a_pressed_touchpad_draws_streets_and_rows_of_houses() {
    for tool in [Tool::Road, Tool::Build("house".into())] {
        let mut g = game();
        g.start("tyre").unwrap();
        g.dialog = None;
        g.deck = true;
        g.world.as_mut().unwrap().city.money = 5000;
        g.act(Act::Tool(tool.clone()));
        g.draw();
        let count = |g: &Game| roads(g) + g.world.as_ref().unwrap().buildings.len();
        // Open land in the middle of the view, and a street, for houses stand along one.
        let p = meadow(&g);
        let street = Command::Road { from: pos(p.x + 2, p.y - 1), to: pos(p.x - 11, p.y - 1) };
        let defs = g.defs.clone();
        g.world.as_mut().unwrap().apply(&defs, &street).unwrap();
        g.cam = scene::Camera::at(p, 1);
        point(&mut g, p);
        let before = count(&g);
        g.input(Input::Thumb(Hand::Right, Some((0.0, 0.0))));
        g.input(Input::Squeeze(Hand::Right, true));
        for n in 1..=6 {
            g.input(Input::Thumb(Hand::Right, Some((-0.05 * n as f32, -0.025 * n as f32))));
            g.update(1.0 / 60.0);
            g.draw();
        }
        assert_eq!(count(&g), before, "nothing is built before it is let go");
        g.input(Input::Squeeze(Hand::Right, false));
        assert!(count(&g) >= before + 3, "{tool:?}: {} after {before}", count(&g));
    }
    // At the rim it goes on by itself, and at the end of the screen the land moves.
    let mut g = on_deck();
    g.act(Act::Tool(Tool::Road));
    stroke(&mut g, Hand::Right, (0.2, 0.0));
    stroke(&mut g, Hand::Right, (-0.9, 0.0));
    g.input(Input::Thumb(Hand::Right, Some((0.9, 0.0))));
    g.input(Input::Squeeze(Hand::Right, true));
    let cam = g.cam;
    let from = g.pointer();
    hold(&mut g, 0.3);
    assert!(g.pointer().0 > from.0 + 60);
    hold(&mut g, 3.0);
    assert!(g.cam.x > cam.x);
}
/// The paper about a house or a workshop takes the controller at once.
#[test]
fn the_controller_goes_to_the_paper_that_it_opens() {
    let mut g = game();
    g.enter(data::demo_town(&g.defs.clone()));
    let at = {
        let w = g.world.as_ref().unwrap();
        w.buildings.iter().find(|(_, b)| b.house.is_some()).unwrap().1.at
    };
    g.cam = scene::Camera::at(at, 1);
    g.draw();
    pad(&mut g, PadButton::Right);
    pad(&mut g, PadButton::Left);
    pad(&mut g, PadButton::A);
    g.draw();
    assert!(g.selected.is_some());
    let first = g.chosen().expect("a button is chosen").to_string();
    let all = g.choices();
    assert!(all.len() > 1, "{all:?}");
    let ways = [PadButton::Up, PadButton::Down, PadButton::Left, PadButton::Right];
    let moved = ways.into_iter().any(|b| {
        pad(&mut g, b);
        g.draw();
        g.chosen() != Some(&first)
    });
    assert!(moved);
    // The other touchpad scrolls, and pressed it means B.
    g.deck = true;
    g.input(Input::Squeeze(Hand::Left, true));
    g.input(Input::Squeeze(Hand::Left, false));
    assert!(g.selected.is_none());
    hold(&mut g, 0.4);
    pad(&mut g, PadButton::Right);
    pad(&mut g, PadButton::Left);
    pad(&mut g, PadButton::A);
    g.draw();
    assert!(g.selected.is_some() && g.chosen().is_some());
    // One B closes it, and the controller has the land again.
    pad(&mut g, PadButton::B);
    g.draw();
    assert!(g.selected.is_none() && g.chosen().is_none());
}
/// A held down and the pointer or the land moved by whatever there is: a street, not a tile.
#[test]
fn a_held_button_draws_with_every_stick_and_pad() {
    let mut wrong = vec![];
    for way in ["right stick", "left stick", "left pad", "right pad", "cross"] {
        for free in [false, true] {
            let mut g = on_deck();
            g.cam = scene::Camera::at(meadow(&g), 1);
            pad(&mut g, PadButton::Right);
            if free {
                // The pointer was moved by a thumb before.
                stroke(&mut g, Hand::Right, (0.05, 0.05));
                hold(&mut g, 1.0);
            }
            g.act(Act::Tool(Tool::Road));
            g.draw();
            if !free {
                pad(&mut g, PadButton::Right);
            }
            hold(&mut g, 0.5);
            let before = roads(&g);
            g.input(Input::Pad(PadButton::A, true));
            for n in 0..12 {
                let part = n as f32 * 0.03;
                match way {
                    "right stick" => g.input(Input::Stick(Stick::Right, -1.0, -0.5)),
                    "left stick" => g.input(Input::Stick(Stick::Left, -1.0, -0.5)),
                    "left pad" => g.input(Input::Thumb(Hand::Left, Some((part, part / 2.0)))),
                    "right pad" => g.input(Input::Thumb(Hand::Right, Some((-part, -part / 2.0)))),
                    _ => {
                        g.input(Input::Pad(PadButton::Left, true));
                        g.input(Input::Pad(PadButton::Left, false));
                    }
                }
                g.update(1.0 / 30.0);
                g.draw();
            }
            g.input(Input::Pad(PadButton::A, false));
            let laid = roads(&g) - before;
            if laid < 3 {
                wrong.push(format!("{way}, free {free}: {laid}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
/// Every store on its page can be reached, however long the list, and leads to its place.
#[test]
fn the_list_of_stores_can_be_walked_scrolled_and_pressed() {
    let mut g = on_deck();
    let defs = g.defs.clone();
    let w = g.world.as_mut().unwrap();
    w.city.money = 100_000;
    // Seen goods make the page long, and the stores stand below them.
    w.city.made = w.city.made.map(|_| 100);
    let shed = &defs.buildings[defs.find("granary").unwrap()];
    let all: Vec<Pos> = (0..w.map.terrain.len()).map(|i| w.map.at(i)).collect();
    for p in all {
        let stores = w.buildings.iter().filter(|(_, b)| defs.b(b.def).id == "granary").count();
        if stores < 14 && w.can_place(shed, p).is_ok() {
            w.apply(&defs, &Command::Build { kind: "granary".into(), at: p }).unwrap();
        }
    }
    g.act(Act::Open(Page::Stores));
    g.draw();
    assert!(g.rolls.seen[0].most > 100, "too long for the screen");
    pad(&mut g, PadButton::Down);
    let mut been = BTreeSet::new();
    let mut last = String::new();
    for _ in 0..80 {
        pad(&mut g, PadButton::Down);
        g.draw();
        if let Some(k) = g.chosen().filter(|k| k.starts_with("store:")) {
            last = k.to_string();
            been.insert(last.clone());
        }
    }
    assert!(been.len() >= 14, "{been:?}");
    // A goes there.
    pad(&mut g, PadButton::A);
    g.draw();
    let goal = last.split(':').skip(1).map(|n| n.parse::<i16>().unwrap()).collect::<Vec<_>>();
    let at = |g: &Game| g.cam.pick(g.size(), g.size().0 / 2, g.size().1 / 2);
    assert!(g.page.is_none() && at(&g).dist(pos(goal[0], goal[1])) <= 3, "{:?} for {last}", at(&g));
    // The thumb of the land scrolls the list, and the other one presses a line of it.
    g.act(Act::Open(Page::Stores));
    g.draw();
    stroke(&mut g, Hand::Left, (0.0, 0.9));
    hold(&mut g, 2.0);
    let top = g.rolls.at(&g.rolls.seen[0].key);
    for _ in 0..4 {
        stroke(&mut g, Hand::Left, (0.0, -0.9));
    }
    hold(&mut g, 2.0);
    assert!(g.rolls.at(&g.rolls.seen[0].key) > top + 100);
    let on = |g: &Game| {
        let (x, y) = g.pointer();
        g.hits.iter().rev().find(|h| h.r.has(x, y)).is_some_and(|h| h.key.starts_with("store:"))
    };
    for _ in 0..40 {
        if on(&g) {
            break;
        }
        let r = g.hits.iter().find(|h| h.key.starts_with("store:") && h.r.h > 0).unwrap().r;
        let p = g.pointer();
        let unit = |d: i32| (d as f32 / 900.0).clamp(-0.4, 0.4);
        stroke(&mut g, Hand::Right, (unit(r.x + r.w / 2 - p.0), unit(r.y + r.h / 2 - p.1)));
    }
    assert!(on(&g));
    g.input(Input::Squeeze(Hand::Right, true));
    g.input(Input::Squeeze(Hand::Right, false));
    assert!(g.page.is_none());
}
/// The sensitivity of the touchpads and the sticks, each for the pointer and for the view.
#[test]
fn touchpads_and_sticks_are_as_quick_as_the_player_wants() {
    // How far the pointer or the view goes, with everything at 5, 2 or 8 but for this one.
    let way = |set: fn(&mut ui::save::Settings, i32), to: i32, go: &dyn Fn(&mut Game)| {
        let mut g = on_deck();
        set(&mut g.profile.settings, to);
        g.input(Input::Move(500, 400));
        // The first push only fetches the pointer from where a mouse left it.
        go(&mut g);
        hold(&mut g, 2.0);
        let (p, c) = (g.pointer(), g.cam);
        go(&mut g);
        let (q, d) = (g.pointer(), g.cam);
        ((q.0 - p.0) as f64).abs() + (d.x - c.x).hypot(d.y - c.y)
    };
    let pad = |h| move |g: &mut Game| stroke(g, h, (0.1, 0.0));
    let stick = |s| {
        move |g: &mut Game| {
            g.input(Input::Stick(s, 0.7, 0.0));
            hold(g, 0.25);
            g.input(Input::Stick(s, 0.0, 0.0));
        }
    };
    type Set = fn(&mut ui::save::Settings, i32);
    type Go = Box<dyn Fn(&mut Game)>;
    let all: [(&str, Set, Go); 4] = [
        ("pad_pointer", |s, v| s.pad_pointer = v, Box::new(pad(Hand::Right))),
        ("pad_view", |s, v| s.pad_view = v, Box::new(pad(Hand::Left))),
        ("stick_pointer", |s, v| s.stick_pointer = v, Box::new(stick(ui::Stick::Right))),
        ("stick_view", |s, v| s.stick_view = v, Box::new(stick(ui::Stick::Left))),
    ];
    for (i, (name, set, go)) in all.iter().enumerate() {
        let [slow, usual, quick] = [2, 5, 8].map(|v| way(*set, v, go));
        assert!(
            (usual / slow - 2.0).abs() < 0.25 && (quick / usual - 2.0).abs() < 0.25,
            "{name}: {slow} {usual} {quick}"
        );
        // Each of them changes only its own.
        for (j, (_, other, _)) in all.iter().enumerate().filter(|(j, _)| *j != i) {
            assert!((way(*other, 8, go) - usual).abs() < 0.01, "{name} by {j}");
        }
    }
    // The slowest still moves with the lightest push.
    let light = |g: &mut Game| {
        g.input(Input::Stick(ui::Stick::Right, 0.3, 0.0));
        hold(g, 1.0);
    };
    assert!(way(|s, v| s.stick_pointer = v, 0, &light) > 3.0);
}
/// They are set in the controller window, with the controller itself.
#[test]
fn the_sensitivity_is_set_in_the_controller_window() {
    let mut g = on_deck();
    g.act(Act::Dialog(Dialog::Pad));
    g.draw();
    pad(&mut g, PadButton::Lb);
    g.draw();
    for (key, of) in [
        ("pad:point", (|s| s.pad_pointer) as fn(&ui::save::Settings) -> i32),
        ("pad:view", |s| s.pad_view),
        ("stick:point", |s| s.stick_pointer),
        ("stick:view", |s| s.stick_view),
    ] {
        press(&mut g, &format!("{key}+"));
        press(&mut g, &format!("{key}+"));
        press(&mut g, &format!("{key}-"));
        assert_eq!(of(&g.profile.settings), 6, "{key}");
        g.draw();
        assert!(g.choose(&format!("{key}-")), "{key}");
        pad(&mut g, PadButton::A);
        assert_eq!(of(&g.profile.settings), 5, "{key}");
    }
    // Other controllers have no touchpads.
    g.deck = false;
    g.draw();
    assert!(g.hits.iter().any(|h| h.key == "stick:view+") && !g.hits.iter().any(|h| h.key.starts_with("pad:view")));
}
