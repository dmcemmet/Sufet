//! Fingers on the screen, alone and beside a controller and a mouse.
mod common;
use common::*;
use sim::{Pos, pos};
use ui::{Finger, PadButton, Stick};

fn finger(g: &mut Game, id: u64, at: (i32, i32), what: Finger) {
    g.input(Input::Touch(id, at.0, at.1, what));
    g.draw();
}
fn tap(g: &mut Game, at: (i32, i32)) {
    g.draw();
    finger(g, 0, at, Finger::Down);
    finger(g, 0, at, Finger::Up);
}
fn control(g: &mut Game, key: &str) -> (i32, i32) {
    g.draw();
    let h = g.hits.iter().rev().find(|h| h.key == key).unwrap_or_else(|| panic!("no {key}"));
    (h.r.x + h.r.w / 2, h.r.y + h.r.h / 2)
}
fn on(g: &Game, p: Pos) -> (i32, i32) {
    g.cam.project(g.size(), p.x as f32 + 0.5, p.y as f32 + 0.5)
}
fn open(m: &sim::TileMap, p: Pos) -> bool {
    m.ground(p) == sim::Ground::Grass && m.building_at(p).is_none() && !m.is_road(p)
}
/// Open land near the middle of the view, a few tiles in a row.
fn meadow(g: &Game) -> Pos {
    let m = &world(g).map;
    let mid = g.cam.pick(g.size(), 500, 400);
    let free = |p: Pos| (0..6).all(|i| (0..2).all(|j| open(m, pos(p.x + i, p.y + j))));
    let near = |p: &Pos| (p.x - mid.x).pow(2) + (p.y - mid.y).pow(2);
    let all = (4..m.w - 8).flat_map(|x| (4..m.w - 8).map(move |y| pos(x, y)));
    all.filter(|p| free(*p)).min_by_key(near).unwrap()
}
fn rest(g: &mut Game, seconds: f32) {
    (0..(seconds * 20.0).ceil() as i32).for_each(|_| g.update(0.05));
    g.draw();
}
fn city() -> Game {
    let mut g = game();
    begin(&mut g, "byblos");
    g.speed = 0;
    g.input(Input::Resize(1280, 800));
    g.draw();
    g
}

#[test]
fn a_tap_presses_and_leaves_nothing_lit() {
    let mut g = city();
    let at = control(&mut g, "overview");
    tap(&mut g, at);
    assert_eq!(g.page, Some(Page::Overview));
    assert!(g.hides_pointer(), "no arrow stays where the finger was");
    // Two fingers that come and go close it.
    finger(&mut g, 0, (300, 300), Finger::Down);
    finger(&mut g, 1, (400, 300), Finger::Down);
    finger(&mut g, 0, (300, 300), Finger::Up);
    finger(&mut g, 1, (400, 300), Finger::Up);
    assert_eq!(g.page, None);
    // With nothing open they do not call the menu.
    finger(&mut g, 0, (300, 300), Finger::Down);
    finger(&mut g, 1, (400, 300), Finger::Down);
    finger(&mut g, 1, (400, 300), Finger::Up);
    finger(&mut g, 0, (300, 300), Finger::Up);
    assert_eq!(g.dialog, None);
}

#[test]
fn a_finger_pulls_the_land_and_two_zoom() {
    let mut g = city();
    let start = g.cam;
    finger(&mut g, 0, (500, 400), Finger::Down);
    finger(&mut g, 0, (505, 402), Finger::Move);
    assert_eq!((g.cam.x, g.cam.y), (start.x, start.y), "it only slipped");
    finger(&mut g, 0, (400, 350), Finger::Move);
    assert!(g.cam.x > start.x && g.cam.y > start.y, "the land follows the finger");
    let ground = g.cam.pick(g.size(), 400, 350);
    let first = { start.pick(g.size(), 500, 400) };
    assert_eq!(ground, first, "the same ground is under it");
    finger(&mut g, 0, (400, 350), Finger::Up);
    assert!(g.selected.is_none() && g.walker.is_none(), "nothing was looked at");
    // At the edge of the screen a finger that has gone does not scroll.
    finger(&mut g, 0, (0, 400), Finger::Down);
    finger(&mut g, 0, (0, 400), Finger::Up);
    let still = g.cam;
    rest(&mut g, 0.5);
    assert_eq!((g.cam.x, g.cam.y), (still.x, still.y));

    g.cam.zoom = 1;
    finger(&mut g, 0, (450, 400), Finger::Down);
    finger(&mut g, 1, (550, 400), Finger::Down);
    finger(&mut g, 0, (420, 400), Finger::Move);
    finger(&mut g, 1, (580, 400), Finger::Move);
    assert_eq!(g.cam.zoom, 2);
    finger(&mut g, 0, (460, 400), Finger::Move);
    finger(&mut g, 1, (540, 400), Finger::Move);
    assert_eq!(g.cam.zoom, 1);
    let before = g.cam;
    finger(&mut g, 0, (460, 460), Finger::Move);
    finger(&mut g, 1, (540, 460), Finger::Move);
    assert!(g.cam.y < before.y && g.cam.zoom == 1);
    // One finger leaves, and the land does not jump.
    let before = g.cam;
    finger(&mut g, 1, (540, 460), Finger::Up);
    assert_eq!((g.cam.x, g.cam.y), (before.x, before.y));
    finger(&mut g, 0, (460, 460), Finger::Up);
    assert!(g.dialog.is_none());
}

#[test]
fn a_finger_builds_and_a_second_one_calls_it_off() {
    let mut g = city();
    let p = meadow(&g);
    g.cam = scene::Camera::at(p, 1);
    let at = control(&mut g, "tool:road");
    tap(&mut g, at);
    assert!(g.tool.is_some());
    let roads = |g: &Game| (0..5).filter(|i| world(g).map.is_road(pos(p.x + i, p.y))).count();
    let (a, b) = (on(&g, p), on(&g, pos(p.x + 4, p.y)));
    let view = g.cam;
    finger(&mut g, 0, a, Finger::Down);
    finger(&mut g, 0, b, Finger::Move);
    finger(&mut g, 1, (300, 300), Finger::Down);
    finger(&mut g, 0, b, Finger::Up);
    finger(&mut g, 1, (300, 300), Finger::Up);
    assert_eq!(roads(&g), 0, "called off");
    let at = control(&mut g, "tool:road");
    if g.tool.is_none() {
        tap(&mut g, at);
    }
    finger(&mut g, 0, a, Finger::Down);
    finger(&mut g, 0, b, Finger::Move);
    finger(&mut g, 0, b, Finger::Up);
    assert_eq!(roads(&g), 5);
    assert_eq!((g.cam.x, g.cam.y), (view.x, view.y), "the land stayed");
    // A finger the system took away builds nothing.
    let q = pos(p.x + 2, p.y + 1);
    let at = on(&g, q);
    finger(&mut g, 0, at, Finger::Down);
    finger(&mut g, 0, at, Finger::Lost);
    assert!(!world(&g).map.is_road(q));
    tap(&mut g, at);
    assert!(!world(&g).map.is_road(q), "a tap shows where");
    tap(&mut g, at);
    assert!(world(&g).map.is_road(q), "a second one builds");
}

/// A finger hides a tile, so a building is shown first, then moved, then built.
#[test]
fn a_building_is_shown_moved_and_built() {
    let mut g = city();
    let p = meadow(&g);
    g.cam = scene::Camera::at(p, 1);
    for key in ["shelf:water", "build:well"] {
        let at = control(&mut g, key);
        tap(&mut g, at);
    }
    assert_eq!((&g.tool, g.shelf), (&Some(Tool::Build("well".into())), None), "nothing lies over the land");
    // The land has its own mind about wells, so the plot of a house will do.
    let at = control(&mut g, "tool:house");
    // A finger that rests on a tool still takes it.
    finger(&mut g, 0, at, Finger::Down);
    rest(&mut g, 0.8);
    finger(&mut g, 0, at, Finger::Up);
    assert_eq!(g.tool, Some(Tool::Build("house".into())));
    let house = |g: &Game, p: Pos| world(g).map.building_at(p).is_some();
    let a = on(&g, p);
    tap(&mut g, a);
    assert!(!house(&g, p));
    // From beside it, so that the finger does not lie on it.
    let by = (on(&g, pos(p.x + 2, p.y)).0 - a.0, on(&g, pos(p.x + 2, p.y)).1 - a.1);
    let from = (a.0 - 60, a.1 + 20);
    let view = g.cam;
    finger(&mut g, 0, from, Finger::Down);
    finger(&mut g, 0, (from.0 + by.0, from.1 + by.1), Finger::Move);
    finger(&mut g, 0, (from.0 + by.0, from.1 + by.1), Finger::Up);
    assert_eq!((g.cam.x, g.cam.y), (view.x, view.y), "the land stayed");
    assert!(!house(&g, p) && !house(&g, pos(p.x + 2, p.y)));
    let yes = control(&mut g, "sketch:yes");
    let r = g.hits.iter().find(|h| h.key == "sketch:yes").unwrap().r;
    assert!(r.w >= 60 && r.h >= 56, "as large as a fingertip: {r:?}");
    tap(&mut g, yes);
    assert!(house(&g, pos(p.x + 2, p.y)) && !house(&g, p));
    assert!(g.tool.is_some() && !g.hits.iter().any(|h| h.key == "sketch:yes"), "ready for the next");
    // The other button puts it away.
    tap(&mut g, a);
    let no = control(&mut g, "sketch:no");
    tap(&mut g, no);
    assert!(g.tool.is_none() && !house(&g, p));
    // A mouse builds at once, as ever.
    let at = control(&mut g, "tool:house");
    tap(&mut g, at);
    (1..12).for_each(|i| g.input(Input::Move(a.0 - 12 + i, a.1)));
    g.draw();
    g.input(Input::Down(Button::Left));
    g.input(Input::Up(Button::Left));
    assert!(house(&g, p));
}

#[test]
fn a_resting_finger_asks_and_a_near_one_is_forgiven() {
    let mut g = city();
    let at = control(&mut g, "overview");
    g.audit = Some(Default::default());
    finger(&mut g, 0, at, Finger::Down);
    let tip = g.hits.iter().find(|h| h.key == "overview").unwrap().tip.clone();
    let seen = |g: &Game| g.audit.as_ref().unwrap().texts.iter().any(|t| tip.contains(t.1.as_str()) && t.1.len() > 3);
    assert!(!seen(&g));
    rest(&mut g, 0.6);
    assert!(seen(&g), "it tells what the button does");
    finger(&mut g, 0, at, Finger::Up);
    assert!(!seen(&g) && g.page.is_none(), "and does not press it");

    tap(&mut g, at);
    let r = g.hits.iter().rev().find(|h| h.key == "page:close").map(|h| h.r).expect("a way out");
    tap(&mut g, (r.x + r.w / 2, r.y + r.h + 6));
    assert_eq!(g.page, None, "just beside the button");
}

#[test]
fn a_finger_scrolls_a_page_without_pressing() {
    let mut g = city();
    let text = "A ship has come in.".to_string();
    g.messages = vec![Message { text, at: None, bad: false, tick: 0, left: 0.0 }; 60];
    let at = control(&mut g, "messages");
    tap(&mut g, at);
    let roll = g.rolls.seen[0].clone();
    let from = (roll.r.x + roll.r.w / 2, roll.r.y + roll.r.h - 20);
    finger(&mut g, 0, from, Finger::Down);
    finger(&mut g, 0, (from.0, from.1 - 60), Finger::Move);
    assert_eq!(g.rolls.at(&roll.key), 60.min(roll.most));
    // On, even past the edge of the list.
    finger(&mut g, 0, (from.0, 5), Finger::Move);
    assert_eq!(g.rolls.at(&roll.key), (from.1 - 5).min(roll.most));
    finger(&mut g, 0, (from.0, 5), Finger::Up);
    assert!(g.page == Some(Page::Messages) && g.dialog.is_none(), "nothing was pressed");
}

#[test]
fn controller_mouse_and_fingers_take_turns() {
    let mut g = city();
    g.deck = true;
    g.input(Input::Pad(PadButton::B, true));
    g.input(Input::Pad(PadButton::B, false));
    rest(&mut g, 20.0);
    let at = control(&mut g, "overview");
    tap(&mut g, at);
    assert!(g.pad.held && g.page == Some(Page::Overview), "the names of the buttons stay");
    // The first press of A only shows where the pointer is.
    g.input(Input::Pad(PadButton::A, true));
    g.input(Input::Pad(PadButton::A, false));
    g.draw();
    assert!(g.page == Some(Page::Overview) && g.chosen().is_some());
    g.input(Input::Pad(PadButton::B, true));
    g.input(Input::Pad(PadButton::B, false));
    g.draw();
    assert_eq!(g.page, None);
    // The stick moves the view while a finger rests, and after it.
    let view = g.cam;
    tap(&mut g, (500, 500));
    g.input(Input::Stick(Stick::Left, 1.0, 0.0));
    rest(&mut g, 0.2);
    assert!(g.cam.x != view.x);
    g.input(Input::Stick(Stick::Left, 0.0, 0.0));
    // The touchpad brings the arrow back.
    tap(&mut g, (500, 500));
    assert!(g.hides_pointer());
    (1..12).for_each(|i| g.input(Input::Move(500 + i, 500)));
    assert!(!g.hides_pointer());
}

/// Steam can send a touch as the click of a mouse.
#[test]
fn a_touch_that_comes_as_a_click_is_known_on_a_deck() {
    for deck in [true, false] {
        let mut g = city();
        g.deck = deck;
        g.input(Input::Move(700, 200));
        rest(&mut g, 1.0);
        let view = g.cam;
        g.input(Input::Move(500, 500));
        g.input(Input::Down(Button::Left));
        for i in 1..10 {
            g.input(Input::Move(500 - 10 * i, 500));
            g.update(0.016);
        }
        g.input(Input::Up(Button::Left));
        g.draw();
        assert_eq!(g.cam.x > view.x, deck, "a finger pulls the land, a mouse does not");
        assert_eq!(g.hides_pointer(), deck);
        // A touchpad glides, so its click stays a click.
        rest(&mut g, 1.0);
        let view = g.cam;
        for i in 0..30 {
            g.input(Input::Move(410 + 5 * i, 480));
            g.update(0.016);
        }
        g.input(Input::Down(Button::Left));
        g.input(Input::Move(300, 480));
        g.input(Input::Up(Button::Left));
        assert_eq!(g.cam.x, view.x);
        assert!(!g.hides_pointer());
    }
}

#[test]
fn a_field_that_is_tapped_brings_letters() {
    let mut g = city();
    for key in ["menu", "pause:save", "field"] {
        let at = control(&mut g, key);
        tap(&mut g, at);
    }
    assert!(g.typing.is_some_and(|t| t.by_pad));
    let before = g.text.clone();
    let at = control(&mut g, "letter:a");
    tap(&mut g, at);
    assert_eq!(g.text, before + "a");
}

#[test]
fn fingers_paint_in_the_editor_and_two_do_not() {
    let mut g = game();
    g.input(Input::Resize(1280, 800));
    press(&mut g, "menu:maps");
    press(&mut g, "blank0");
    press(&mut g, "ground:Rock");
    assert_eq!(g.screen, Screen::Atelier);
    finger(&mut g, 0, (400, 400), Finger::Down);
    finger(&mut g, 1, (500, 400), Finger::Down);
    finger(&mut g, 0, (400, 460), Finger::Move);
    finger(&mut g, 1, (500, 460), Finger::Move);
    finger(&mut g, 0, (400, 460), Finger::Up);
    finger(&mut g, 1, (500, 460), Finger::Up);
    assert!(!g.bench.as_mut().unwrap().land.undo(), "two fingers only move the view");
    let rock = |g: &Game, at: (i32, i32)| {
        g.bench.as_ref().unwrap().land.world.map.ground(g.cam.pick(g.size(), at.0, at.1)) == sim::Ground::Rock
    };
    assert!(!rock(&g, (480, 420)));
    finger(&mut g, 0, (400, 400), Finger::Down);
    finger(&mut g, 0, (520, 430), Finger::Move);
    finger(&mut g, 0, (520, 430), Finger::Up);
    assert!(rock(&g, (400, 400)) && rock(&g, (520, 430)), "one paints");
}
