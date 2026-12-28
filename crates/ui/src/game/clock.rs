//! What happens by itself while time goes on.
use super::*;

/// Ticks per second at each speed.
pub(super) const RATES: [f32; 4] = [0.0, 20.0, 60.0, 180.0];
/// Pictures a second, at work and at rest.
const FULL: u32 = 60;
const CALM: u32 = 30;
/// Only water, clouds and birds move.
const STILL: u32 = 20;
/// Seconds after the last touch in which the picture stays quick.
const LIVELY: f32 = 1.0;

impl Game {
    pub(crate) fn paused(&self) -> bool {
        self.speed == 0 || self.dialog.is_some()
    }
    /// How many pictures a second are worth drawing now. A host that draws no more
    /// spares the battery: only a hand at work needs them all.
    pub fn pace(&self) -> u32 {
        let hands = self.ptr.down || self.touching() || self.ptr.pan.is_some();
        if hands || self.time - self.stirred < LIVELY {
            return FULL;
        }
        let lives = self.screen == Screen::City && !self.paused();
        match self.screen {
            Screen::City | Screen::Atelier if !lives => STILL,
            _ if lives && !self.profile.settings.thrift => FULL,
            _ => CALM,
        }
    }
    /// Advance by real seconds.
    pub fn update(&mut self, dt: f32) {
        let dt = dt.min(0.25);
        self.time += dt;
        for m in &mut self.messages {
            m.left -= dt;
        }
        if let Some(n) = &mut self.note {
            n.1 -= dt;
            if n.1 <= 0.0 {
                self.note = None;
            }
        }
        self.offer_update();
        self.update_pad(dt);
        self.update_touch();
        if self.screen == Screen::Atelier {
            self.scroll(dt);
            return self.update_bench(dt);
        }
        if self.screen != Screen::City {
            self.acc += dt * RATES[1];
            while self.acc >= 1.0 {
                self.acc -= 1.0;
                self.backdrop.step(&self.defs);
                self.backdrop.events.clear();
            }
            return;
        }
        self.scroll(dt);
        self.listen();
        if !self.paused() {
            self.acc += dt * RATES[self.speed];
            // A slow machine slows the city down instead of falling behind.
            let mut most = 30;
            while self.acc >= 1.0 && self.dialog.is_none() {
                self.acc -= 1.0;
                most -= 1;
                if most == 0 {
                    self.acc = 0.0;
                }
                if let Some(w) = &mut self.world {
                    w.step(&self.defs);
                }
                self.hear();
            }
        }
    }

    pub(super) fn scroll(&mut self, dt: f32) {
        if self.typing.is_some() {
            return;
        }
        let held = |k: &str| self.ptr.keys.contains(k);
        let (mut x, mut y) = (0.0, 0.0);
        let edge = self.profile.settings.edge_scroll && self.dialog.is_none() && !self.fingers();
        if held("left") || self.holds("left") || edge && self.ptr.at.0 <= 1 {
            x -= 1.0;
        }
        if held("right") || self.holds("right") || edge && self.ptr.at.0 >= self.size.0 - 2 {
            x += 1.0;
        }
        if held("up") || self.holds("up") || edge && self.ptr.at.1 <= 1 {
            y -= 1.0;
        }
        if held("down") || self.holds("down") || edge && self.ptr.at.1 >= self.size.1 - 2 {
            y += 1.0;
        }
        if (x, y) != (0.0, 0.0) {
            self.stirred = self.time;
        }
        let v = dt as f64 * 900.0 * self.scale() as f64;
        self.pan_by(x * v, y * v);
    }

    /// Turn what happened in the city into messages, sounds and endings.
    pub fn hear(&mut self) {
        let mut felt = None;
        self.tell(&mut felt);
        if let Some(b) = felt {
            self.shake(b);
        }
    }
    /// `felt` becomes the strongest thing for the hands to feel.
    fn tell(&mut self, felt: &mut Option<Buzz>) {
        // What has been sent in the meantime need not be asked for again.
        let open = |d: &Dialog| match (d, &self.world) {
            (Dialog::Asked(n), Some(w)) => w.city.asked.iter().any(|a| a.demand == *n),
            _ => true,
        };
        self.waiting.retain(open);
        if self.dialog.is_none() && !self.waiting.is_empty() {
            self.dialog = Some(self.waiting.remove(0));
        }
        let Some(w) = &mut self.world else { return };
        let events = std::mem::take(&mut w.events);
        for e in events {
            match &e.kind {
                EventKind::Won => {
                    self.dialog = Some(Dialog::Won);
                    *felt = Some(Buzz::News);
                    self.cues.push(Cue::Won);
                    self.profile.won(&self.defs, w);
                    self.bare = false;
                    self.keep();
                    return;
                }
                EventKind::Lost => {
                    self.dialog = Some(Dialog::Lost);
                    *felt = Some(Buzz::Alarm);
                    self.cues.push(Cue::Lost);
                    self.bare = false;
                    return;
                }
                EventKind::NewStage { .. } => {
                    self.waiting.push(Dialog::Stage);
                    *felt = Some(Buzz::News).max(*felt);
                    self.cues.push(Cue::Bell);
                }
                EventKind::LoanOffered { .. } => {
                    self.waiting.push(Dialog::Loan);
                    *felt = Some(Buzz::News).max(*felt);
                }
                EventKind::Demanded { from, good, loads }
                | EventKind::DemandReady { from, good, loads }
                | EventKind::DemandWaits { from, good, loads, .. } => {
                    let same = |a: &&sim::Asked| {
                        let d = &w.scenario.demands[a.demand as usize];
                        (&d.from, d.good, d.loads) == (from, *good, *loads)
                    };
                    if let Some(d) = w.city.asked.iter().rfind(same).map(|a| Dialog::Asked(a.demand))
                        && !self.waiting.contains(&d)
                    {
                        self.waiting.push(d);
                    }
                }
                EventKind::NewYear if self.profile.settings.autosave => {
                    let bytes = pack(&self.defs, w, self.voyage, self.places, &self.messages);
                    let _ = self.host.write(&format!("{AUTOSAVE}.sufet"), &bytes);
                }
                _ => {}
            }
            let Some((mut text, bad, cue)) = crate::news::news(&self.defs, &e.kind) else { continue };
            if w.city.trade.iter().all(|t| *t == sim::Trade::None)
                && let Some(vain) = crate::news::in_vain(&e.kind)
            {
                text = vain;
            }
            self.cues.push(cue);
            // Do not repeat the same news within a fortnight.
            let fresh = |m: &Message| m.text == text && e.tick < m.tick + 14 * TICKS_PER_DAY;
            if !self.messages.iter().rev().take(6).any(fresh) {
                self.messages.push(Message { tick: e.tick, text, at: e.at, bad, left: 9.0 });
                *felt = Buzz::of(bad, cue).max(*felt);
            }
        }
    }

    pub(super) fn survey(&mut self) {
        self.free.own = None;
        self.free.map = TileMap::parse(&data::mapgen::free(self.free.wish.plan)).ok();
    }
}
