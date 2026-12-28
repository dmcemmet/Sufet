//! Fingers, wheel, buttons and keys.
mod common;
use common::*;
use std::collections::BTreeSet;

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
    press(&mut g, "opt:swipe");
    press(&mut g, "opt:swipe1");
    key(&mut g, "escape");
    key(&mut g, "escape");
    scroll(&mut g, 0.0, 1.0, false);
    assert!(g.cam.zoom == 1 && g.cam.y < at.y, "a wheel moves the map if the player says so");
    press(&mut g, "menu");
    scroll(&mut g, 0.0, 50.0, true);
    press(&mut g, "pause:options");
    press(&mut g, "opt:swipe");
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
                // A king or a nation that asks for something opens a window of its own.
                let w = g.world.as_mut().unwrap();
                w.scenario.demands.clear();
                w.city.asked.clear();
                g.dialog = None;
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
/// An order that is not on the list would be shown to the player as a dash.
#[test]
#[should_panic(expected = "no order")]
#[cfg(debug_assertions)]
fn unknown_orders_are_noticed() {
    save::Settings::default().key_of("fastest");
}

fn begin_again(g: &mut Game) {
    g.start("byblos").unwrap();
    assert_eq!(g.places, [None; 3]);
    g.draw();
}
