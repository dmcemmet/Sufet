//! Turns a city and an interface into one flat list of textured rectangles.
//! Both renderers, software and GPU, draw exactly this list.
mod air;
mod assets;
mod city;
mod company;
mod draw;
mod sea;
pub use assets::*;
pub use city::*;
pub use draw::*;
