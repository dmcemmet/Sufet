//! Hands and eyes for the tests of the interface.
#![allow(dead_code)] // Not every test file needs all of them.
use scene::Assets;
pub use sim::*;
use std::sync::{Arc, LazyLock};
pub use ui::*;

pub static ART: LazyLock<Arc<Assets>> = LazyLock::new(|| Arc::new(Assets::load()));

pub fn game() -> Game {
    let mut g = Game::new(ART.clone(), Box::new(proof::Memory::default())).unwrap();
    g.input(Input::Resize(1280, 800));
    g.draw();
    g
}
pub fn press(g: &mut Game, key: &str) {
    assert!(
        proof::press(g, key),
        "no control '{key}'; there are {:?}",
        g.hits.iter().map(|h| &h.key).collect::<Vec<_>>()
    );
    g.draw();
}
pub fn key(g: &mut Game, k: &str) {
    g.input(Input::Key(k.into(), true));
    g.input(Input::Key(k.into(), false));
    g.draw();
}
pub fn point(g: &mut Game, p: Pos) {
    let (x, y) = g.cam.project(g.size(), p.x as f32 + 0.5, p.y as f32 + 0.5);
    g.input(Input::Move(x, y));
    g.draw();
}
pub fn drag(g: &mut Game, a: Pos, b: Pos) {
    point(g, a);
    g.input(Input::Down(Button::Left));
    point(g, b);
    g.input(Input::Up(Button::Left));
    g.draw();
}
pub fn begin(g: &mut Game, id: &str) {
    press(g, "menu:campaign");
    press(g, "voyage:voyage");
    press(g, &format!("site:{id}"));
    press(g, "brief:start");
    assert_eq!(g.screen, Screen::City);
}
pub fn world(g: &Game) -> &World {
    g.world.as_ref().unwrap()
}

pub fn scroll(g: &mut Game, x: f32, y: f32, exact: bool) {
    g.input(Input::Scroll { x, y, exact });
    g.draw();
}
