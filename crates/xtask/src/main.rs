//! Offline jobs: maps, art and music. Everything they make is committed.
use clap::Parser;
mod mapgen;

#[derive(Parser)]
enum Task {
    /// Redraw the text maps in data/maps (overwrites hand edits).
    Maps,
}
fn main() {
    match Task::parse() {
        Task::Maps => {
            for id in ["sarepta", "arwad", "sandbox"] {
                std::fs::write(format!("data/maps/{id}.txt"), mapgen::generate(id)).expect("write map");
            }
        }
    }
}
