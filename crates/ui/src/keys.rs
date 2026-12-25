//! Keys, which the player may change, and what each of them orders.
use crate::save::Settings;
use crate::*;
use scene::{Overlay, Style};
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
const PAGE_UP: &str = "page up"; // words: skip
const PAGE_DOWN: &str = "page down"; // words: skip
/// The usual keys are those of the old city builders wherever these had one: the
/// clock, the advisors on the row of numbers, the views, the marked places.
pub const KEYS: [Key; 49] = [
    key("pause", "Stop or start the clock", "p"),
    key("slower", "Slower", "["),
    key("faster", "Faster", "]"),
    key("left", "Look left", ""),
    key("right", "Look right", ""),
    key("up", "Look up", ""),
    key("down", "Look down", ""),
    key("closer", "Closer", PAGE_UP),
    key("farther", "Farther away", PAGE_DOWN),
    key("road", "Road", "r"),
    key("avenue", "Avenue", "v"),
    key("house", "House plot", "h"),
    key("gate", "Gatepost", "g"),
    key("clear", "Clear", "delete"),
    key("same", "The same as under the pointer", "q"),
    key("undo", "Undo", "u"),
    key("labour", "Labour", "1"),
    key("army", "The army", "2"),
    key("world", "The known world", "3"),
    key("years", "Through the years", "4"),
    key("trade", "Trade", "5"),
    key("people", "People", "6"),
    key("stores", "Stores", "7"),
    key("messages", "Messages", "8"),
    key("codex", "Codex", "9"),
    key("gods", "The gods", "0"),
    key("heroes", "Heroes", "b"),
    key("treasury", "Treasury", "-"),
    key("overview", "Overview", "="),
    key("company", "Go to the next company", "l"),
    key("event", "Look at the last news", "e"),
    key("help", "How a city works", "i"),
    key("views", "List of views", "tab"),
    key("last_view", "The last view, and back", "space"),
    key("view_water", "", "w"),
    key("view_fire", "", "f"),
    key("view_damage", "", "d"),
    key("view_crime", "", "c"),
    key("view_problems", "", "t"),
    key("view_tax", "", "x"),
    key("view_health", "", "z"),
    key("place1", "First marked place", "f1"),
    key("place2", "Second marked place", "f2"),
    key("place3", "Third marked place", "f3"),
    key("save", "Quick save", "f5"),
    key("load", "Quick load", "f9"),
    key("full", "Full screen", "f6"),
    key("bare", "Hide the interface", "f10"),
    key("picture", "Take a picture", "f12"),
];
/// These always do the same, whatever else is changed.
const FIXED: [&str; 8] = ["escape", "enter", "left", "right", "up", "down", "shift", "ctrl"];
/// Second keys, for as long as they have no other work.
const ALSO: [(&str, &str); 6] =
    [("+", "closer"), ("backspace", "clear"), ("f11", "full"), ("m", "world"), ("n", "messages"), ("y", "years")];
/// For those who would rather move the view with the left hand. Water and damage
/// are then without a key until they are given one.
const LEFT_HAND: [(&str, &str); 4] = [("left", "a"), ("right", "d"), ("up", "w"), ("down", "s")];

/// The views with a key of their own, which the list calls by the view's name.
const VIEWS: [(&str, Overlay); 7] = [
    ("view_water", Overlay::Water),
    ("view_fire", Overlay::Fire),
    ("view_damage", Overlay::Damage),
    ("view_crime", Overlay::Crime),
    ("view_problems", Overlay::Problems),
    ("view_tax", Overlay::Tax),
    ("view_health", Overlay::Health),
];
/// The order that shows a view, if it has one of its own.
pub(crate) fn view_order(o: Overlay) -> Option<&'static str> {
    VIEWS.iter().find(|v| v.1 == o).map(|v| v.0)
}

/// What is written on a key.
pub fn cap(key: &str) -> String {
    match key {
        "space" => tr("Space").into_owned(),
        "tab" => "Tab".into(),
        PAGE_UP => "PgUp".into(),   // words: skip
        PAGE_DOWN => "PgDn".into(), // words: skip
        "delete" => "Del".into(),   // words: skip
        // An order may be without a key.
        "" => "–".into(),
        k => {
            let mut c = k.chars();
            c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
        }
    }
}

impl Settings {
    /// The key that gives an order. What the player chose comes before the usual
    /// keys, so an order may be left without one.
    pub fn key_of(&self, id: &str) -> &str {
        if let Some(own) = self.keys.get(id) {
            return own;
        }
        debug_assert!(KEYS.iter().any(|k| k.id == id), "no order '{id}'");
        let known = KEYS.iter().find(|k| k.id == id).map_or("", |k| k.key);
        let taken = KEYS.iter().any(|k| self.keys.get(k.id).is_some_and(|own| own == known));
        if taken { "" } else { known }
    }
    /// The order that a key gives.
    pub fn order_of(&self, key: &str) -> Option<&'static str> {
        if key.is_empty() {
            return None;
        }
        let own = KEYS.iter().map(|k| k.id).find(|id| self.key_of(id) == key);
        own.or_else(|| ALSO.iter().find(|a| a.0 == key).map(|a| a.1))
    }
    /// Give an order another key. Whatever had that key takes the old one, so
    /// that no key has two orders.
    /// The letters on the left move the view, and all else is as usual.
    pub fn look_with_letters(&mut self) {
        self.keys = LEFT_HAND.iter().map(|(id, key)| (id.to_string(), key.to_string())).collect();
    }
    pub fn bind(&mut self, id: &str, key: &str) -> bool {
        if FIXED.contains(&key) {
            return false;
        }
        let old = self.key_of(id).to_string();
        if old == key {
            return true;
        }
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
        let ctrl = self.ptr.keys.contains("ctrl");
        let order = if ctrl && k == "z" { Some("undo") } else { self.profile.settings.order_of(k) };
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
            "heroes" => Page::Heroes,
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
    /// Show a view, or the plain city if it is shown already.
    fn look_at(&mut self, o: Overlay) {
        (self.bare, self.page) = (false, None);
        self.act(Act::View(if self.overlay == o { Overlay::None } else { o }));
    }
    /// Go from one company to the next.
    fn next_company(&mut self) {
        let Some(w) = &self.world else { return };
        let here = |c: &&sim::Company| !c.away;
        let all: Vec<_> = w.city.companies.iter().filter(here).collect();
        let next = all.iter().find(|c| c.id > self.company).or(all.first());
        let at = next.and_then(|c| Some((c.id, c.post.or_else(|| w.buildings.get(c.home).map(|b| b.at))?)));
        match at {
            Some((id, at)) => {
                self.company = id;
                self.act(Act::Center(at));
            }
            None => self.say("No company is in the city."),
        }
    }
    fn deed(&mut self, id: &str) {
        let mark = ["ctrl", "shift"].iter().any(|k| self.ptr.keys.contains(*k));
        match id {
            "pause" => self.speed = if self.speed == 0 { 1 } else { 0 },
            "slower" => self.speed = self.speed.min(1).max(self.speed.saturating_sub(1)),
            "faster" => self.speed = (self.speed + 1).min(3),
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
            "last_view" if self.last_view == Overlay::None => self.act(Act::Views),
            "last_view" => self.look_at(self.last_view),
            "company" => self.next_company(),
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
            _ => {
                if let Some(v) = VIEWS.iter().find(|v| v.0 == id) {
                    self.look_at(v.1);
                }
            }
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
            let key = button(name, Act::Ask(k.id), format!("key:{}", k.id)).on(asked).wide(70).tall(28);
            let label = match VIEWS.iter().find(|v| v.0 == k.id) {
                Some((_, view)) => t!("View: {name}", name = view.label()),
                None => words::tr(k.label).into_owned(),
            };
            row(vec![line(Style::Body, INK, label), spring(), key])
        };
        let n = 3;
        let sides = KEYS.chunks(KEYS.len().div_ceil(n)).map(|c| col(c.iter().map(one).collect()).gap(3)).collect();
        let text = t!(
            "Press the key beside an order, then the new one. The arrows always move the view, and Ctrl with {a}, {b} or {c} marks a place.",
            a = self.cap("place1"),
            b = self.cap("place2"),
            c = self.cap("place3")
        );
        col(vec![words(Style::Small, FADED, text), grid(n, sides).gap(28).grow(1)]).gap(8)
    }
}
