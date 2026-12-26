//! The left touchpad of a Steam Deck. The land hangs on that thumb and goes on a
//! little when it lifts; the pointer stays where the other hand has it. In a window
//! it scrolls.
use super::*;

/// How far the land goes, in points, when the thumb crosses half of the pad.
const REACH: f32 = 560.0;
/// The part of its speed that the land has left after a second of gliding.
const LEFT_OVER: f32 = 0.004;
/// Points a second below which it stands.
const SLOW: f32 = 30.0;
/// Points of the way between two ticks.
const NOTCH: f32 = 40.0;
/// Seconds after the thumb in which Steam may still send what it made of it.
const AFTER: f32 = 0.5;

#[derive(Default)]
pub(crate) struct Thumb {
    at: Option<(f32, f32)>,
    /// When it was last there.
    last: Option<f32>,
    /// Points that have not been told to the land yet.
    moved: (f32, f32),
    /// Points a second.
    speed: (f32, f32),
    /// The way since the last tick.
    way: f32,
}

impl Game {
    pub(crate) fn thumb(&mut self, to: Option<(f32, f32)>) {
        (self.pad.held, self.pad.last) = (true, self.time);
        let t = &mut self.pad.thumb;
        let mut notch = false;
        match (t.at, to) {
            (Some(a), Some(b)) => {
                let by = ((b.0 - a.0) * REACH, (b.1 - a.1) * REACH);
                t.moved = (t.moved.0 + by.0, t.moved.1 + by.1);
                t.way += by.0.hypot(by.1);
                notch = t.way >= NOTCH;
                t.way %= NOTCH;
            }
            // It stops what still glides.
            (None, Some(_)) => (t.moved, t.speed, t.way) = Default::default(),
            _ => {}
        }
        (t.at, t.last) = (to, Some(self.time));
        if notch {
            self.tick_pad(Buzz::Left);
        }
    }

    /// Steam may be set to make a wheel, a cross or a stick of the same pad. The
    /// thumb cannot be in two places, so that is no wish of the player.
    pub(crate) fn thumb_made(&self, i: &Input) -> bool {
        let t = &self.pad.thumb;
        let lately = t.at.is_some() || t.last.is_some_and(|l| self.time - l < AFTER);
        lately
            && match *i {
                Input::Scroll { .. } => true,
                Input::Pad(b, down) => down && b.way().is_some(),
                Input::Stick(Stick::Left, x, y) => (x, y) != (0.0, 0.0),
                _ => false,
            }
    }

    pub(crate) fn update_thumb(&mut self, dt: f32) {
        let t = &mut self.pad.thumb;
        let by = if t.at.is_some() || t.moved != (0.0, 0.0) {
            // How fast it goes, from the last few pictures.
            let of = |old: f32, d: f32| old * 0.5 + d / dt.max(0.001) * 0.5;
            t.speed = (of(t.speed.0, t.moved.0), of(t.speed.1, t.moved.1));
            std::mem::take(&mut t.moved)
        } else if t.speed != (0.0, 0.0) {
            let keep = LEFT_OVER.powf(dt);
            t.speed = (t.speed.0 * keep, t.speed.1 * keep);
            if t.speed.0.hypot(t.speed.1) < SLOW {
                t.speed = (0.0, 0.0);
            }
            (t.speed.0 * dt, t.speed.1 * dt)
        } else {
            return;
        };
        if by == (0.0, 0.0) {
            return;
        }
        (self.stirred, self.pad.last) = (self.time, self.time);
        if self.over_land() {
            let k = self.scale() as f64;
            self.pan_by(-by.0 as f64 * k, -by.1 as f64 * k);
        } else {
            self.pad.roll -= by.1;
        }
    }
}
