//! What the hands are to feel: a tick in a touchpad of a Steam Deck, or a
//! controller that shakes at important news.
use crate::*;
use sim::Pos;

/// For the host to pass on.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Buzz {
    /// A tick under the left thumb.
    Left,
    /// Under the right one.
    Right,
    /// Something that the player should know.
    News,
    /// Something that cannot wait.
    Alarm,
}

impl Buzz {
    /// How a piece of news feels, if at all.
    pub(crate) fn of(bad: bool, cue: Cue) -> Option<Buzz> {
        match cue {
            Cue::Fire | Cue::Crash | Cue::Horn | Cue::Roar if bad => Some(Buzz::Alarm),
            // An army that comes home is good news, but no small one.
            Cue::Horn | Cue::Won => Some(Buzz::News),
            _ => bad.then_some(Buzz::News),
        }
    }
}

/// Seconds between two ticks: closer together they would be a hum.
const TICK: f32 = 0.03;
/// Seconds of peace after a shake. A burning street is one piece of news.
const PEACE: f32 = 4.0;

#[derive(Default)]
pub(crate) struct Feel {
    /// What the pointer was over: a control, or a tile.
    over: Option<(String, Option<Pos>)>,
    ticked: Option<f32>,
    shaken: Option<(f32, Buzz)>,
}

impl Game {
    /// A tick, if the player wants them and there is something to give it.
    pub(crate) fn tick_pad(&mut self, b: Buzz) {
        let soon = self.feel.ticked.is_some_and(|t| self.time - t < TICK);
        if self.deck && self.profile.settings.ticks && !soon {
            self.feel.ticked = Some(self.time);
            self.buzz.push(b);
        }
    }
    /// The right thumb feels when the pointer comes to another control, and with a
    /// tool in hand to another tile.
    pub(crate) fn feel_pointer(&mut self) {
        if !self.deck {
            return;
        }
        let k = self.scale();
        let (x, y) = (self.ptr.at.0 / k, self.ptr.at.1 / k);
        let control = self.hits.iter().rev().find(|h| h.r.has(x, y)).map(|h| h.key.clone()).unwrap_or_default();
        let tile = if self.tool.is_some() { self.tile() } else { None };
        let over = Some((control, tile));
        if over != self.feel.over {
            let something = over.as_ref().is_some_and(|(c, t)| !c.is_empty() || t.is_some());
            self.feel.over = over;
            if something {
                self.tick_pad(Buzz::Right);
            }
        }
    }
    /// Shake what the player holds. An alarm also comes soon after other news.
    pub(crate) fn shake(&mut self, b: Buzz) {
        let held = self.deck || self.pad.held;
        let lately = self.feel.shaken.is_some_and(|(t, old)| self.time - t < PEACE && (old == b || b == Buzz::News));
        if held && self.profile.settings.alerts && !lately {
            self.feel.shaken = Some((self.time, b));
            self.buzz.push(b);
        }
    }
}
