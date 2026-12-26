//! The whole player-facing game: menus, campaign map, city screen, saving.
//! It knows nothing of windows. A host feeds it input and time, shows its draw
//! list and stores its files, so the harness can play it exactly as a person does.
mod advisors;
mod atelier;
mod buzz;
pub mod campaign;
mod codex;
mod diorama;
mod frame;
mod game;
mod heroes;
mod info;
mod input;
pub mod keys;
mod menus;
mod news;
mod noise;
mod pad;
mod realm;
pub mod save;
mod side;
mod swipe;
mod touch;
mod typing;
mod update;
mod ventures;

pub use atelier::{Bench, OwnMap};
pub use buzz::Buzz;
pub use diorama::Diorama;
pub use game::*;
pub(crate) use kit::{
    BLUE, CREAM, FADED, GOLD, GREEN, INK, RED, Sheet, bar, button, col, fact, grid, line, mark, paint, picture, row,
    scroll, sign, slot, space, spring, stepper, table, words,
};
pub use kit::{Roll, Rolls};
pub type Pen<'a> = kit::Pen<'a, Act>;
pub type Hit = kit::Hit<Act>;
pub(crate) type Node<'a> = kit::Node<'a, Act>;
pub use noise::{Ambience, Heard};
pub use pad::layout as controller;
pub use pad::{PadButton, Stick};
pub use save::{Folder, Host};
pub use swipe::Swipe;
pub use touch::Finger;
pub use update::{Errand, Trouble, Update};
