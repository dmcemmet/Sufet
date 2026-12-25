//! Keys, which the player may change, and what each of them orders.
use crate::save::Settings;
use crate::*;
use scene::Style;
use sim::Command;
use words::{t, tr};

pub struct Key {
    pub id: &'static str,
    pub label: &'static str,
    /// The key it has until the player gives it another.
    pub key: &'static str,
}
const fn key(id: &'static str, label: &'static str, key: &'static str) -> Key {
    Key { id, label, key }
}
pub const KEYS: [Key; 40] = [
    key("left", "Look left", "a"),
    key("right", "Look right", "d"),
    key("up", "Look up", "w"),
    key("down", "Look down", "s"),
    key("closer", "Closer", "+"),
    key("farther", "Farther away", "-"),
    key("pause", "Stop or start the clock", "space"),
    key("slow", "Normal speed", "1"),
    key("fast", "Fast", "2"),
    key("fastest", "Fastest", "3"),
    key("road", "Road", "r"),
    key("avenue", "Avenue", "v"),
    key("house", "House plot", "h"),
    key("gate", "Gatepost", "j"),
    key("clear", "Clear", "x"),
    key("same", "The same as under the pointer", "q"),
    key("undo", "Undo", "u"),
    key("views", "Views", "tab"),
    key("overview", "Overview", "o"),
    key("labour", "Labour", "l"),
    key("people", "People", "p"),
    key("treasury", "Treasury", "t"),
    key("stores", "Stores", "g"),
    key("trade", "Trade", "b"),
    key("world", "The known world", "m"),
    key("gods", "The gods", "f"),
    key("army", "The army", "k"),
    key("messages", "Messages", "n"),
    key("years", "Through the years", "y"),
    key("help", "How a city works", "f1"),
    key("codex", "Codex", "c"),
    key("place1", "First marked place", "f2"),
    key("place2", "Second marked place", "f3"),
    key("place3", "Third marked place", "f4"),
    key("save", "Quick save", "f5"),
    key("load", "Quick load", "f9"),
    key("event", "Look at the last news", "e"),
    key("bare", "Hide the interface", "f10"),
    key("full", "Full screen", "f11"),
    key("picture", "Take a picture", "f12"),
];
/// These always do the same, whatever else is changed.
const FIXED: [&str; 8] = ["escape", "enter", "left", "right", "up", "down", "shift", "ctrl"];
/// Second keys, for as long as they have no other work.
const ALSO: [(&str, &str); 2] = [("=", "closer"), ("z", "undo")];

/// What is written on a key.
pub fn cap(key: &str) -> String {
    match key {
        "space" => tr("Space").into_owned(),
        "tab" => "Tab".into(),
        k => {
            let mut c = k.chars();
            c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
        }
    }
}

impl Settings {
    /// The key that gives an order.
    pub fn key_of(&self, id: &str) -> &str {
        let known = || KEYS.iter().find(|k| k.id == id).map_or("", |k| k.key);
        self.keys.get(id).map_or_else(known, String::as_str)
    }
    /// The order that a key gives.
    pub fn order_of(&self, key: &str) -> Option<&'static str> {
        let own = KEYS.iter().map(|k| k.id).find(|id| self.key_of(id) == key);
        own.or_else(|| ALSO.iter().find(|a| a.0 == key).map(|a| a.1))
    }
    /// Give an order another key. Whatever had that key takes the old one, so
    /// that every order always has a key of its own.
    pub fn bind(&mut self, id: &str, key: &str) -> bool {
        if FIXED.contains(&key) {
            return false;
        }
        let old = self.key_of(id).to_string();
        if let Some(other) = KEYS.iter().map(|k| k.id).find(|o| *o != id && self.key_of(o) == key) {
            self.keys.insert(other.into(), old);
        }
        self.keys.insert(id.into(), key.into());
        self.keys.retain(|id, key| KEYS.iter().any(|k| k.id == id && k.key != key));
        true
    }
}

impl Game {
    /// The name of the key for an order, as tips show it.
    pub(crate) fn cap(&self, id: &str) -> String {
        cap(self.profile.settings.key_of(id))
    }
    /// Whether the key for an order is down.
    pub(crate) fn holds(&self, id: &str) -> bool {
        self.ptr.keys.contains(self.profile.settings.key_of(id))
    }

    pub(crate) fn key(&mut self, k: &str) {
        if let Some(id) = self.asking {
            return self.rebind(id, k);
        }
        let order = self.profile.settings.order_of(k);
        if order == Some("full") {
            let mut s = self.profile.settings.clone();
            s.fullscreen = !s.fullscreen;
            return self.set(s);
        }
        if k == "escape" {
            return if self.bare { self.bare = false } else { self.act(Act::Back) };
        }
        if self.screen == Screen::Atelier && self.dialog.is_none() {
            return match order {
                Some("same") => self.same(),
                Some("undo") => self.turn(!self.ptr.keys.contains("shift")),
                Some("closer") => self.zoom(1),
                Some("farther") => self.zoom(-1),
                _ => {}
            };
        }
        if self.screen != Screen::City || self.dialog.is_some() {
            if k == "enter" && self.screen == Screen::Briefing && self.dialog.is_none() {
                self.act(Act::Start);
            }
            return;
        }
        if let Some(id) = order {
            self.order(id);
        }
    }

    pub(crate) fn order(&mut self, id: &str) {
        let page = match id {
            "overview" => Page::Overview,
            "labour" => Page::Labour,
            "people" => Page::People,
            "treasury" => Page::Treasury,
            "stores" => Page::Stores,
            "trade" => Page::Trade,
            "world" => Page::Routes,
            "gods" => Page::Gods,
            "army" => Page::Army,
            "messages" => Page::Messages,
            "years" => Page::Years,
            "help" => Page::Help,
            _ => return self.deed(id),
        };
        let peace = self.world.as_ref().is_some_and(|w| w.fortunes.peace);
        if page == Page::Army && peace {
            return self.say(crate::realm::PEACE);
        }
        self.bare = false;
        self.act(Act::Open(page));
    }
    fn deed(&mut self, id: &str) {
        let mark = self.ptr.keys.contains("shift");
        match id {
            "pause" => self.speed = if self.speed == 0 { 1 } else { 0 },
            "slow" => self.speed = 1,
            "fast" => self.speed = 2,
            "fastest" => self.speed = 3,
            "closer" => self.zoom(1),
            "farther" => self.zoom(-1),
            "road" => self.act(Act::Tool(Tool::Road)),
            "house" => self.act(Act::Tool(Tool::Build("house".into()))),
            "avenue" => self.act(Act::Tool(Tool::Avenue)),
            "gate" => self.act(Act::Tool(Tool::Gate)),
            "clear" => self.act(Act::Tool(Tool::Clear)),
            "same" => self.same(),
            "undo" => self.act(Act::Do(Command::Undo)),
            "views" => self.act(Act::Views),
            "codex" => self.act(Act::Codex(Default::default())),
            "place1" => self.place(0, mark),
            "place2" => self.place(1, mark),
            "place3" => self.place(2, mark),
            "save" => self.save("Quick save"),
            "load" => self.load("Quick save.sufet"),
            "event" => {
                if let Some(p) = self.messages.iter().rev().find_map(|m| m.at) {
                    self.act(Act::Center(p));
                }
            }
            "bare" => self.bare = !self.bare,
            "picture" => self.snap = true,
            _ => {}
        }
    }

    /// Take in hand what is under the pointer: a road, a building, or in the
    /// editor a kind of ground. On open land the last tool comes back.
    fn same(&mut self) {
        let Some(p) = self.tile() else { return };
        if let Some(b) = &mut self.bench {
            b.ground = b.land.world.map.ground(p);
            return;
        }
        let Some(w) = &self.world else { return };
        let there = w.map.building_at(p).and_then(|id| w.buildings.get(id)).map(|b| self.defs.b(b.def).id.clone());
        let tool = match there {
            Some(id) if w.may_build(&id) => Some(Tool::Build(id)),
            Some(_) => None,
            None if w.map.is_road(p) => Some(Tool::Road),
            None => self.before.clone(),
        };
        // Taken twice, a tool would be put away.
        if let Some(t) = tool.filter(|t| self.tool.as_ref() != Some(t)) {
            self.act(Act::Tool(t));
        }
    }

    fn rebind(&mut self, id: &'static str, k: &str) {
        if k == "escape" {
            self.asking = None;
            return;
        }
        let mut s = self.profile.settings.clone();
        if s.bind(id, k) {
            self.asking = None;
            self.set(s);
        } else if !matches!(k, "shift" | "ctrl") {
            self.say("That key always does the same thing.");
        }
    }

    pub(crate) fn keys_list<'a>(&self) -> Node<'a> {
        let s = &self.profile.settings;
        let one = |k: &Key| {
            let asked = self.asking == Some(k.id);
            let name = if asked { "…".into() } else { cap(s.key_of(k.id)) };
            let key = button(name, Act::Ask(k.id), format!("key:{}", k.id)).on(asked).wide(84).tall(28);
            row(vec![line(Style::Body, INK, k.label), spring(), key])
        };
        let n = if self.low() { 3 } else { 2 };
        let sides = KEYS.chunks(KEYS.len().div_ceil(n)).map(|c| col(c.iter().map(one).collect()).gap(3)).collect();
        let text = t!(
            "Press the key beside an order, then the new one. The arrows always move the view, and Shift with {a}, {b} or {c} marks a place.",
            a = self.cap("place1"),
            b = self.cap("place2"),
            c = self.cap("place3")
        );
        col(vec![words(Style::Small, FADED, text), grid(n, sides).gap(28).grow(1)]).gap(8)
    }
}
