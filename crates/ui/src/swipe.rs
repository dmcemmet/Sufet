//! Two fingers on a touchpad, or the wheel of a mouse? Both arrive as
//! scrolling, and each system describes it in its own way:
//!
//! - macOS and Wayland give exact pixels for a touchpad, and lines for a wheel;
//! - Windows and X11 give lines for both, but a wheel turns by whole notches
//!   and fingers by fractions of one.
//!
//! Fingers move the map and a wheel zooms, unless the player has said otherwise.
use crate::*;
use serde::{Deserialize, Serialize};

/// What scrolling does.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Swipe {
    #[default]
    Auto,
    Move,
    Zoom,
}

/// Seconds after a swipe in which a whole notch still belongs to it.
const LINGER: f32 = 0.4;
/// Pixels that one line of scrolling moves the map.
const LINE: f32 = 60.0;
/// Pixels of a swipe, or part of a pinch, that make one step of zoom.
const STEP: f32 = 60.0;
const PINCH: f32 = 0.25;

/// What the hand has been doing lately.
#[derive(Default)]
pub(crate) struct Hand {
    /// The time until which scrolling is taken for a swipe.
    until: f32,
    /// Parts of a step of zoom.
    zoom: f32,
    pinch: f32,
    /// Parts of a pixel.
    rest: (f32, f32),
    /// Parts of a unit of a page that scrolls.
    roll: f32,
}

impl Game {
    /// Scrolling, in lines or in exact pixels. Positive moves the picture right and down.
    pub(crate) fn scrolled(&mut self, x: f32, y: f32, exact: bool) {
        let k = self.scale();
        let at = (self.mouse.0 / k, self.mouse.1 / k);
        let by = self.hand.roll - y * if exact { 1.0 / k as f32 } else { LINE };
        if self.rolls.wheel(at, by.trunc() as i32) {
            self.hand.roll = by.fract();
            return;
        }
        if self.screen != Screen::City || self.dialog.is_some() || self.page.is_some() {
            return;
        }
        let fingers = exact || x != 0.0 || y.fract() != 0.0;
        if fingers {
            self.hand.until = self.time + LINGER;
        }
        let k = if exact { 1.0 } else { LINE };
        let moves = match self.profile.settings.swipe {
            Swipe::Move => true,
            Swipe::Zoom => false,
            Swipe::Auto => self.time < self.hand.until,
        };
        // Windows reports a pinch as scrolling with Control held down.
        if moves && !self.held.contains("ctrl") {
            let (dx, dy) = (self.hand.rest.0 + x * k, self.hand.rest.1 + y * k);
            self.hand.rest = (dx.fract(), dy.fract());
            if let Some(w) = &self.world {
                self.cam.pan(&w.map, -dx.trunc() as f64, -dy.trunc() as f64);
            }
            return;
        }
        if !exact && y.fract() == 0.0 {
            self.hand.zoom = 0.0;
            return self.zoom(y.signum() as i32 * (y != 0.0) as i32);
        }
        self.hand.zoom += y * k;
        if self.hand.zoom.abs() >= STEP {
            self.zoom(self.hand.zoom.signum() as i32);
            self.hand.zoom = 0.0;
        }
    }
    /// Two fingers spread apart (positive) or draw together.
    pub(crate) fn pinched(&mut self, by: f32) {
        if self.screen != Screen::City || self.dialog.is_some() || self.page.is_some() {
            return;
        }
        self.hand.pinch += by;
        if self.hand.pinch.abs() >= PINCH {
            self.zoom(self.hand.pinch.signum() as i32);
            self.hand.pinch = 0.0;
        }
    }
}
