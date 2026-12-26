//! Cities kept in files, and the profile of the player.
use super::*;
use words::{t, tr};

impl Game {
    pub(crate) fn keep(&mut self) {
        let _ = self.host.write(PROFILE, &self.profile.write());
    }
    /// Keep the city if the program is closing.
    pub fn closing(&mut self) {
        self.rescue(self.profile.settings.autosave);
    }
    /// The same before the game starts again by itself, whatever the settings say.
    pub(crate) fn keep_all(&mut self) {
        self.rescue(true);
    }
    fn rescue(&mut self, city: bool) {
        self.rescue_map();
        if let Some(w) = self.world.as_ref().filter(|w| city && w.tick > self.saved) {
            let _ = self
                .host
                .write(&format!("{AUTOSAVE}.sufet"), &pack(&self.defs, w, self.voyage, self.places, &self.messages));
        }
    }
    pub(super) fn list_saves(&mut self) {
        self.saves = self
            .host
            .list()
            .into_iter()
            .filter(|n| n.ends_with(".sufet"))
            .filter_map(|n| Some((n.clone(), meta(&self.host.read(&n)?).ok()?)))
            .collect();
    }
    pub fn save(&mut self, name: &str) {
        let Some(w) = &self.world else { return };
        let bytes = pack(&self.defs, w, self.voyage, self.places, &self.messages);
        match self.host.write(&format!("{name}.sufet"), &bytes) {
            Ok(()) => {
                self.saved = self.world.as_ref().map_or(0, |w| w.tick);
                self.say(t!("Saved as “{name}”.", name))
            }
            Err(e) => self.say(t!("Could not save: {e}", e)),
        }
    }
    pub fn load(&mut self, name: &str) {
        let Some(bytes) = self.host.read(name) else { return self.say("That save is gone.") };
        match unpack(&self.defs, &bytes) {
            Ok((m, w)) => {
                self.voyage = m.campaign;
                self.set_course(&w.scenario.id);
                self.saved = w.tick;
                self.enter(w);
                (self.places, self.messages) = (m.places, m.news);
                self.speed = 0;
                self.say(t!("Loaded. The clock is stopped: press {key} to go on.", key = self.cap("pause")));
            }
            Err(e) => self.say(e),
        }
    }
    /// A name for a new save that does not overwrite another.
    pub(crate) fn fresh_name(&self) -> String {
        let Some(w) = &self.world else { return String::new() };
        let base = format!("{}, {}", tr(&w.city.name), date_text(w));
        let taken = |n: &str| self.saves.iter().any(|s| s.0 == format!("{n}.sufet"));
        (1..).map(|i| if i == 1 { base.clone() } else { format!("{base} ({i})") }).find(|n| !taken(n)).unwrap()
    }
}
