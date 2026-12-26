//! Widgets and layout for a city builder, or for any game drawn with `scene`.
//! `A` is whatever pressing a control means to the game: the kit only carries
//! it. Its default value stands for "nothing".
mod choice;
mod layout;
mod pen;
pub use choice::*;
pub use layout::*;
pub use pen::*;
pub use scene::{Painter, Rect, Rgba, Style, WHITE, rect};
use words::tr;
