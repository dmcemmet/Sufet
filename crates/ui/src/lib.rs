//! The whole player-facing game: menus, campaign map, city screen, saving.
//! It knows nothing of windows. A host feeds it input and time, shows its draw
//! list and stores its files, so the harness can play it exactly as a person does.
mod advisors;
pub mod campaign;
mod frame;
mod game;
mod info;
mod input;
mod menus;
mod pen;
mod realm;
pub mod save;
mod side;
mod swipe;
mod ventures;

pub use game::*;
pub use pen::*;
pub use save::{Folder, Host, Memory};
pub use swipe::Swipe;
