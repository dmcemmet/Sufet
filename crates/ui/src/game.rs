//! The state around a city, what input does to it, and the order of drawing.
use crate::save::*;
use crate::*;
use data::mapgen::{Land, Plan};
use scene::*;
use sim::*;
use std::collections::BTreeSet;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Menu,
    Chart,
    Free,
    Briefing,
    City,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Overview,
    Labour,
    People,
    Treasury,
    Trade,
    Stores,
    Messages,
    Help,
}
/// Windows that stop the clock.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dialog {
    Pause,
    Save,
    Load,
    Options,
    Credits,
    Won,
    Lost,
}
#[derive(Clone, PartialEq, Debug)]
pub enum Tool {
    Road,
    Clear,
    Gate,
    Build(String),
}

/// Everything a control can do.
#[derive(Clone, Debug)]
pub enum Act {
    Nothing,
    Go(Screen),
    Open(Page),
    Dialog(Dialog),
    Back,
    Tool(Tool),
    Shelf(Category),
    Views,
    View(Overlay),
    Speed(usize),
    Do(Command),
    Center(Pos),
    Brief(String),
    Shape(Wish),
    Settle,
    Start,
    SaveAs(String),
    LoadFrom(String),
    Delete(String),
    Minimap,
    Deselect,
    Set(Settings),
    PlayOn,
    LeaveCity,
    Quit,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Button {
    Left,
    Middle,
    Right,
}
#[derive(Clone, PartialEq, Debug)]
pub enum Input {
    /// Real pixels.
    Move(i32, i32),
    Down(Button),
    Up(Button),
    /// Positive zooms in.
    Wheel(i32),
    /// Lower-case names: "a", "left", "space", "escape", "f5", "+".
    Key(String, bool),
    Resize(i32, i32),
}

/// Sounds the host should play.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cue {
    Click,
    Road,
    Build,
    Clear,
    Deny,
    Coin,
    Fire,
    Crash,
    Ship,
    News,
    Won,
    Lost,
}
/// Loudness of each background sound, 0 to 1.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Ambience {
    pub sea: f32,
    pub town: f32,
    pub birds: f32,
    pub rain: f32,
    /// 0 menu, 1 calm, 2 lively, 3 uneasy.
    pub music: usize,
}

#[derive(Clone, Debug)]
pub struct Message {
    pub tick: u64,
    pub text: String,
    pub at: Option<Pos>,
    pub bad: bool,
    /// Seconds left on screen.
    pub left: f32,
}

/// A free city being planned.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Wish {
    pub plan: data::mapgen::Plan,
    pub money: i32,
}

pub struct Game {
    pub defs: Defs,
    pub assets: Arc<Assets>,
    pub host: Box<dyn Host>,
    pub scenarios: Vec<Scenario>,
    pub profile: Profile,
    pub world: Option<World>,
    /// The living town behind the menus.
    pub backdrop: World,
    pub screen: Screen,
    pub page: Option<Page>,
    pub dialog: Option<Dialog>,
    pub shelf: Option<Category>,
    pub views: bool,
    pub tool: Option<Tool>,
    pub cam: Camera,
    pub overlay: Overlay,
    pub selected: Option<Id>,
    pub walker: Option<Id>,
    /// 0 paused, then 1 to 3.
    pub speed: usize,
    pub messages: Vec<Message>,
    pub hits: Vec<Hit>,
    pub cues: Vec<Cue>,
    pub saves: Vec<(String, Meta)>,
    pub brief: String,
    pub wish: Wish,
    /// The land that `wish` describes.
    pub(crate) sketch: Option<TileMap>,
    /// Playing as part of the campaign.
    pub voyage: bool,
    pub quit: bool,
    /// Off to make pictures repeatable.
    pub weather: bool,
    pub time: f32,
    pub note: Option<(String, f32)>,
    pub(crate) size: (i32, i32),
    pub(crate) mouse: (i32, i32),
    pub(crate) drag: Option<Pos>,
    pan: Option<(i32, i32, bool)>,
    left_down: bool,
    on_minimap: bool,
    held: BTreeSet<String>,
    acc: f32,
}

/// Ticks per second at each speed.
const RATES: [f32; 4] = [0.0, 20.0, 60.0, 180.0];
pub const SIDE: i32 = 236;
pub const TOP: i32 = 32;

pub fn date_text(w: &World) -> String {
    let d = w.date();
    format!("{} {} BCE", MONTHS[d.month as usize], w.scenario.year.saturating_sub(d.year))
}
/// 12345 as "12,345".
pub fn number(n: i64) -> String {
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 { format!("-{out}") } else { out }
}

impl Game {
    pub fn new(assets: Arc<Assets>, host: Box<dyn Host>) -> Result<Game, String> {
        let defs = data::defs()?;
        let backdrop = data::demo_town(&defs);
        let profile = host.read(PROFILE).and_then(|b| postcard::from_bytes(&b).ok()).unwrap_or_default();
        Ok(Game {
            scenarios: data::scenarios()?,
            defs,
            assets,
            host,
            profile,
            world: None,
            backdrop,
            screen: Screen::Menu,
            page: None,
            dialog: None,
            shelf: None,
            views: false,
            tool: None,
            cam: Camera::at(pos(36, 37), 1),
            overlay: Overlay::None,
            selected: None,
            walker: None,
            speed: 1,
            messages: vec![],
            hits: vec![],
            cues: vec![],
            saves: vec![],
            brief: String::new(),
            wish: Wish { plan: Plan { land: Land::Coast, size: 96, seed: 1 }, money: 6000 },
            sketch: None,
            voyage: false,
            quit: false,
            weather: true,
            time: 0.0,
            note: None,
            size: (1280, 720),
            mouse: (0, 0),
            drag: None,
            pan: None,
            left_down: false,
            on_minimap: false,
            held: BTreeSet::new(),
            acc: 0.0,
        })
    }

    pub fn scale(&self) -> i32 {
        let k = self.profile.settings.scale;
        // Two real pixels a unit needs room for the smallest layout.
        let most = if self.size.0 >= 2048 && self.size.1 >= 1400 { 2 } else { 1 };
        if k == 0 { most } else { k.min(most) }
    }
    /// The size of the screen in interface units.
    pub fn units(&self) -> (i32, i32) {
        (self.size.0 / self.scale(), self.size.1 / self.scale())
    }
    pub fn size(&self) -> (i32, i32) {
        self.size
    }
    fn paused(&self) -> bool {
        self.speed == 0 || self.dialog.is_some()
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

    fn scroll(&mut self, dt: f32) {
        let Some(w) = &self.world else { return };
        let held = |k: &str| self.held.contains(k);
        let (mut x, mut y) = (0.0, 0.0);
        let edge = self.profile.settings.edge_scroll && self.dialog.is_none();
        if held("left") || held("a") || edge && self.mouse.0 <= 1 {
            x -= 1.0;
        }
        if held("right") || held("d") || edge && self.mouse.0 >= self.size.0 - 2 {
            x += 1.0;
        }
        if held("up") || held("w") || edge && self.mouse.1 <= 1 {
            y -= 1.0;
        }
        if held("down") || held("s") || edge && self.mouse.1 >= self.size.1 - 2 {
            y += 1.0;
        }
        let v = dt as f64 * 900.0 * self.scale() as f64;
        self.cam.pan(&w.map, x * v, y * v);
    }

    /// Turn what happened in the city into messages, sounds and endings.
    pub fn hear(&mut self) {
        let Some(w) = &mut self.world else { return };
        let events = std::mem::take(&mut w.events);
        for e in events {
            use EventKind::*;
            let name =
                |k: &str| self.defs.find(k).map_or("building".into(), |i| self.defs.buildings[i].name.to_lowercase());
            let (text, bad, cue) = match &e.kind {
                Fire { kind } => (format!("Fire! A {} is burning.", name(kind)), true, Cue::Fire),
                BurnedDown => ("A building has burned to the ground.".into(), true, Cue::Crash),
                Collapsed { kind } => {
                    (format!("A {} has collapsed. A mason might have saved it.", name(kind)), true, Cue::Crash)
                }
                Theft { money } => (format!("Thieves have taken {money} shekels."), true, Cue::News),
                Fever { people } => (format!("Fever has carried off {people} people."), true, Cue::News),
                Harvest { good, units } => {
                    (format!("Harvest: {units} measures of {}.", good.label().to_lowercase()), false, Cue::News)
                }
                ShipArrived => ("A merchant ship has reached the dock.".into(), false, Cue::Ship),
                ShipLeft { money } if *money > 0 => (format!("The merchants paid {money} shekels."), false, Cue::Coin),
                Hungry => ("People are going hungry.".into(), true, Cue::News),
                CisternDry => ("A cistern has run dry.".into(), true, Cue::News),
                Debt => ("The treasury is deep in debt. The king will not wait a year.".into(), true, Cue::News),
                Drought => ("The rains have failed. Look to your cisterns.".into(), true, Cue::News),
                Demanded { from, good, loads } => {
                    (format!("{from} asks for {loads} loads of {}.", good.label().to_lowercase()), false, Cue::News)
                }
                DemandMet { from } => (format!("{from} is satisfied."), false, Cue::Coin),
                DemandFailed { from } => (format!("{from} waited in vain, and is angry."), true, Cue::News),
                Won => {
                    self.dialog = Some(Dialog::Won);
                    self.cues.push(Cue::Won);
                    let id = w.scenario.id.clone();
                    self.profile.done.insert(id);
                    self.keep();
                    return;
                }
                Lost => {
                    self.dialog = Some(Dialog::Lost);
                    self.cues.push(Cue::Lost);
                    return;
                }
                NewYear if self.profile.settings.autosave => {
                    let bytes = pack(w, self.voyage);
                    let _ = self.host.write("Autosave.shofet", &bytes);
                    continue;
                }
                _ => continue,
            };
            self.cues.push(cue);
            // Do not repeat the same news within a fortnight.
            let fresh = |m: &Message| m.text == text && e.tick < m.tick + 14 * TICKS_PER_DAY;
            if !self.messages.iter().rev().take(6).any(fresh) {
                self.messages.push(Message { tick: e.tick, text, at: e.at, bad, left: 9.0 });
            }
        }
    }

    pub(crate) fn keep(&mut self) {
        let _ = self.host.write(PROFILE, &postcard::to_stdvec(&self.profile).expect("plain data"));
    }
    pub(crate) fn say(&mut self, text: impl Into<String>) {
        self.note = Some((text.into(), 4.0));
    }

    fn survey(&mut self) {
        self.sketch = TileMap::parse(&data::mapgen::free(self.wish.plan)).ok();
    }

    /// Enter a scenario.
    pub fn start(&mut self, id: &str) -> Result<(), String> {
        let w = data::start(&self.defs, id, 7 + self.time as u64)?;
        self.enter(w);
        Ok(())
    }
    pub fn enter(&mut self, w: World) {
        // Look at the town, or at the middle of the land if there is none.
        let busy = w.buildings.iter().next().map(|(_, b)| b.at);
        let m = &w.map;
        let shore = m.flood(m.land_entry, false, |p| m.is_open(p));
        // The open ground nearest to the middle of the map.
        let want = pos(m.w / 2, m.h * 42 / 80);
        let mid = (0..m.terrain.len())
            .map(|i| m.at(i))
            .filter(|p| shore.dist(m, *p).is_some())
            .min_by_key(|p| p.dist(want))
            .unwrap_or(want);
        self.cam = Camera::at(busy.unwrap_or(mid), 1);
        self.world = Some(w);
        self.screen = Screen::City;
        (self.dialog, self.page, self.shelf, self.tool) = (None, None, None, None);
        (self.selected, self.walker, self.overlay, self.speed) = (None, None, Overlay::None, 1);
        self.messages.clear();
    }
    fn list_saves(&mut self) {
        self.saves = self
            .host
            .list()
            .into_iter()
            .filter(|n| n.ends_with(".shofet"))
            .filter_map(|n| Some((n.clone(), meta(&self.host.read(&n)?).ok()?)))
            .collect();
    }
    pub fn save(&mut self, name: &str) {
        let Some(w) = &self.world else { return };
        let bytes = pack(w, self.voyage);
        match self.host.write(&format!("{name}.shofet"), &bytes) {
            Ok(()) => self.say(format!("Saved as “{name}”.")),
            Err(e) => self.say(format!("Could not save: {e}")),
        }
    }
    pub fn load(&mut self, name: &str) {
        let Some(bytes) = self.host.read(name) else { return self.say("That save is gone.") };
        match unpack(&self.defs, &bytes) {
            Ok((m, w)) => {
                self.voyage = m.campaign;
                self.enter(w);
                self.speed = 0;
                self.say("Loaded. The clock is stopped: press Space to go on.");
            }
            Err(e) => self.say(e),
        }
    }
    /// A name for a new save that does not overwrite another.
    pub(crate) fn fresh_name(&self) -> String {
        let Some(w) = &self.world else { return String::new() };
        let base = format!("{}, {}", w.city.name, date_text(w));
        let taken = |n: &str| self.saves.iter().any(|s| s.0 == format!("{n}.shofet"));
        (1..).map(|i| if i == 1 { base.clone() } else { format!("{base} ({i})") }).find(|n| !taken(n)).unwrap()
    }

    pub fn act(&mut self, a: Act) {
        if !matches!(a, Act::Nothing | Act::Do(_) | Act::Minimap) {
            self.cues.push(Cue::Click);
        }
        match a {
            Act::Nothing => {}
            Act::Go(s) => {
                self.screen = s;
                if s == Screen::Free {
                    self.wish.plan.seed = 1 + (self.time * 10.0) as u32 % 9999;
                    self.survey();
                }
                self.dialog = None;
            }
            Act::Open(p) => {
                self.page = if self.page == Some(p) { None } else { Some(p) };
                (self.shelf, self.views, self.tool) = (None, false, None);
            }
            Act::Dialog(d) => {
                if matches!(d, Dialog::Save | Dialog::Load) {
                    self.list_saves();
                }
                self.dialog = Some(d);
            }
            Act::Back => self.back(),
            Act::Tool(t) => {
                self.tool = if self.tool.as_ref() == Some(&t) { None } else { Some(t) };
                (self.page, self.selected, self.walker, self.views) = (None, None, None, false);
                // Show what matters for the thing in hand.
                let near = match &self.tool {
                    Some(Tool::Build(k)) if k == "well" => Overlay::Water,
                    _ if self.overlay == Overlay::Water => Overlay::None,
                    _ => self.overlay,
                };
                self.overlay = near;
            }
            Act::Shelf(c) => {
                self.shelf = if self.shelf == Some(c) { None } else { Some(c) };
                (self.views, self.page) = (false, None);
            }
            Act::Views => (self.views, self.shelf) = (!self.views, None),
            Act::View(o) => (self.overlay, self.views) = (o, false),
            Act::Speed(s) => self.speed = s,
            Act::Do(c) => {
                self.command(c);
            }
            Act::Center(p) => {
                self.cam = Camera::at(p, self.cam.zoom);
                self.page = None;
            }
            Act::Brief(id) => {
                self.brief = id;
                self.dialog = None;
                self.screen = Screen::Briefing;
            }
            Act::Shape(w) => {
                self.wish = w;
                self.survey();
            }
            Act::Settle => match data::free(&self.defs, self.wish.plan, self.wish.money) {
                Ok(w) => {
                    self.voyage = false;
                    self.enter(w);
                }
                Err(e) => self.say(e),
            },
            Act::Start => {
                self.voyage = campaign::SITES.iter().any(|s| s.id == self.brief);
                let id = self.brief.clone();
                if let Err(e) = self.start(&id) {
                    self.say(e);
                }
            }
            Act::SaveAs(n) => {
                self.save(&n);
                self.dialog = None;
            }
            Act::LoadFrom(n) => self.load(&n),
            Act::Delete(n) => {
                self.host.delete(&n);
                self.list_saves();
            }
            Act::Minimap => self.jump(),
            Act::Deselect => (self.selected, self.walker) = (None, None),
            Act::Set(s) => {
                self.profile.settings = s;
                self.keep();
            }
            Act::PlayOn => self.dialog = None,
            Act::LeaveCity => {
                self.world = None;
                self.dialog = None;
                self.screen = if self.voyage { Screen::Chart } else { Screen::Menu };
            }
            Act::Quit => self.quit = true,
        }
    }

    fn back(&mut self) {
        if let Some(d) = self.dialog {
            let inner = matches!(d, Dialog::Save | Dialog::Load | Dialog::Options);
            self.dialog = if inner && self.screen == Screen::City {
                Some(Dialog::Pause)
            } else if d == Dialog::Lost {
                Some(d)
            } else {
                None
            };
        } else if self.page.is_some() {
            self.page = None;
        } else if self.tool.is_some() || self.shelf.is_some() || self.views {
            (self.tool, self.shelf, self.views, self.drag) = (None, None, false, None);
        } else if self.selected.is_some() || self.walker.is_some() {
            (self.selected, self.walker) = (None, None);
        } else {
            match self.screen {
                Screen::City => self.dialog = Some(Dialog::Pause),
                Screen::Briefing => {
                    let sailing = campaign::SITES.iter().any(|s| s.id == self.brief);
                    self.screen = if sailing { Screen::Chart } else { Screen::Menu };
                }
                Screen::Chart | Screen::Free => self.screen = Screen::Menu,
                Screen::Menu => {}
            }
        }
    }

    /// Give an order to the city, with a sound and an explanation if refused.
    pub fn command(&mut self, c: Command) -> bool {
        let Some(w) = &mut self.world else { return false };
        let cue = match &c {
            Command::Road { .. } | Command::Gatepost { .. } => Cue::Road,
            Command::Build { .. } | Command::Fill { .. } => Cue::Build,
            Command::Clear { .. } => Cue::Clear,
            _ => Cue::Click,
        };
        match w.apply(&self.defs, &c) {
            Ok(()) => {
                self.cues.push(cue);
                self.hear();
                true
            }
            Err(r) => {
                self.cues.push(Cue::Deny);
                self.say(format!("{}.", r.label()));
                false
            }
        }
    }

    /// The order a tool would give for a drag between two tiles.
    pub(crate) fn intent(&self, from: Pos, to: Pos) -> Option<Command> {
        Some(match self.tool.as_ref()? {
            Tool::Road => Command::Road { from, to },
            Tool::Clear => Command::Clear { from, to },
            Tool::Gate => Command::Gatepost { at: to },
            Tool::Build(k) => {
                let size = self.defs.buildings[self.defs.find(k)?].size;
                if matches!(k.as_str(), "house" | "garden" | "paving") {
                    Command::Fill { kind: k.clone(), from, to }
                } else {
                    let back = (size - 1) / 2;
                    Command::Build { kind: k.clone(), at: pos(to.x - back, to.y - back) }
                }
            }
        })
    }

    /// The tile under the pointer, unless a control is in the way.
    pub(crate) fn tile(&self) -> Option<Pos> {
        let k = self.scale();
        let (x, y) = (self.mouse.0 / k, self.mouse.1 / k);
        if self.screen != Screen::City || self.hits.iter().any(|h| h.r.has(x, y)) {
            return None;
        }
        Some(self.cam.pick(self.size, self.mouse.0, self.mouse.1))
    }

    fn jump(&mut self) {
        let Some(w) = &self.world else { return };
        let r = self.minimap_rect();
        let k = self.scale();
        let (mx, my) = (self.mouse.0 as f32 / k as f32 - r.x as f32, self.mouse.1 as f32 / k as f32 - r.y as f32);
        let n = w.map.w as f32;
        let (a, b) = ((mx / r.w as f32 - 0.5) * 2.0 * n, my / r.h as f32 * 2.0 * n);
        let p = pos(((a + b) / 2.0).clamp(0.0, n - 1.0) as i16, ((b - a) / 2.0).clamp(0.0, n - 1.0) as i16);
        self.cam = Camera::at(p, self.cam.zoom);
    }

    fn zoom(&mut self, by: i32) {
        let Some(w) = &self.world else { return };
        let z = (self.cam.zoom as i32 + by).clamp(0, 2) as usize;
        if z == self.cam.zoom {
            return;
        }
        // Keep the ground under the pointer still.
        let (dx, dy) = ((self.mouse.0 - self.size.0 / 2) as f64, (self.mouse.1 - self.size.1 / 2) as f64);
        self.cam.pan(&w.map, dx, dy);
        self.cam.zoom = z;
        self.cam.pan(&w.map, -dx, -dy);
    }

    pub fn input(&mut self, i: Input) {
        match i {
            Input::Resize(w, h) => self.size = (w.max(320), h.max(240)),
            Input::Move(x, y) => {
                self.mouse = (x, y);
                if let Some((px, py, _)) = self.pan
                    && let Some(w) = &self.world
                {
                    if (x - px).abs() + (y - py).abs() > 0 {
                        self.cam.pan(&w.map, (px - x) as f64, (py - y) as f64);
                        self.pan = Some((x, y, true));
                    }
                } else if self.on_minimap {
                    self.jump();
                }
            }
            Input::Down(Button::Left) => {
                self.left_down = true;
                let k = self.scale();
                let (x, y) = (self.mouse.0 / k, self.mouse.1 / k);
                if let Some(h) = self.hits.iter().rev().find(|h| h.r.has(x, y)) {
                    if matches!(h.act, Act::Minimap) {
                        self.on_minimap = true;
                        self.jump();
                    }
                } else if self.dialog.is_none() {
                    self.drag = self.tile();
                }
            }
            Input::Up(Button::Left) => {
                self.left_down = false;
                if std::mem::take(&mut self.on_minimap) {
                    return;
                }
                let k = self.scale();
                let (x, y) = (self.mouse.0 / k, self.mouse.1 / k);
                let drag = self.drag.take();
                if let Some(h) = self.hits.iter().rev().find(|h| h.r.has(x, y)) {
                    // A drag that began on the map does not press buttons.
                    if drag.is_none() {
                        let a = h.act.clone();
                        self.act(a);
                    }
                } else if let (Some(from), Some(to)) = (drag, self.tile()) {
                    if let Some(c) = self.intent(from, to) {
                        self.command(c);
                    } else {
                        self.pick(to);
                    }
                }
            }
            Input::Down(_) if self.screen == Screen::City && self.dialog.is_none() => {
                self.pan = Some((self.mouse.0, self.mouse.1, false))
            }
            Input::Up(b) => {
                // A right click that did not pan means "enough of this".
                if let Some((_, _, false)) = self.pan.take()
                    && b == Button::Right
                {
                    if self.tool.is_some()
                        || self.page.is_some()
                        || self.shelf.is_some()
                        || self.selected.is_some()
                        || self.walker.is_some()
                    {
                        self.back();
                    }
                }
            }
            Input::Down(_) => {}
            Input::Wheel(n) => {
                if self.screen == Screen::City && self.dialog.is_none() && self.page.is_none() {
                    self.zoom(n.signum())
                }
            }
            Input::Key(k, false) => {
                self.held.remove(&k);
            }
            Input::Key(k, true) => {
                if self.held.insert(k.clone()) {
                    self.key(&k);
                }
            }
        }
    }

    /// The window lost the keyboard: let go of everything.
    pub fn release(&mut self) {
        self.held.clear();
        (self.pan, self.drag, self.left_down, self.on_minimap) = (None, None, false, false);
    }

    fn key(&mut self, k: &str) {
        if k == "escape" {
            return self.act(Act::Back);
        }
        if self.screen != Screen::City || self.dialog.is_some() {
            if k == "enter" && self.screen == Screen::Briefing && self.dialog.is_none() {
                self.act(Act::Start);
            }
            return;
        }
        match k {
            "space" | "p" => self.speed = if self.speed == 0 { 1 } else { 0 },
            "1" | "2" | "3" => self.speed = k.parse().unwrap(),
            "+" | "=" => self.zoom(1),
            "-" => self.zoom(-1),
            "r" => self.act(Act::Tool(Tool::Road)),
            "h" => self.act(Act::Tool(Tool::Build("house".into()))),
            "x" => self.act(Act::Tool(Tool::Clear)),
            "u" | "z" => self.act(Act::Do(Command::Undo)),
            "tab" => self.act(Act::Views),
            "f1" => self.act(Act::Open(Page::Help)),
            "f5" => self.save("Quick save"),
            "f9" => self.load("Quick save.shofet"),
            _ => {}
        }
    }

    fn pick(&mut self, p: Pos) {
        let Some(w) = &self.world else { return };
        let marks = Marks::default();
        let hit = self.view(w, &marks).walker_at(self.size, self.mouse.0, self.mouse.1);
        self.walker = hit;
        self.selected = if hit.is_some() { None } else { w.map.building_at(p) };
        if self.walker.is_some() || self.selected.is_some() {
            self.cues.push(Cue::Click);
            (self.page, self.shelf, self.views) = (None, None, false);
        }
    }

    pub(crate) fn view<'a>(&'a self, w: &'a World, marks: &'a Marks) -> View<'a> {
        View {
            world: w,
            defs: &self.defs,
            cam: self.cam,
            overlay: self.overlay,
            time: self.time,
            between: if self.paused() { 0.0 } else { self.acc.min(1.0) },
            marks,
            weather: self.weather,
        }
    }

    /// What to show over the city, and the price of the thing in hand.
    fn marks(&self, w: &World) -> (Marks, Option<(i32, Option<Rejected>)>) {
        let mut m = Marks { selected: self.selected, walker: self.walker, ..Default::default() };
        let mut price = None;
        let here = if self.dialog.is_none() { self.tile() } else { None };
        if let (Some(p), Some(tool)) = (here, &self.tool)
            && let Some(c) = self.intent(self.drag.unwrap_or(p), p)
        {
            let plan = w.plan(&self.defs, &c);
            let (name, size) = match tool {
                Tool::Road => ("road".into(), 1),
                Tool::Clear => ("clear".into(), 1),
                Tool::Gate => ("gatepost".into(), 1),
                Tool::Build(k) => (k.clone(), self.defs.buildings[self.defs.find(k).unwrap()].size),
            };
            let ok = plan.pieces.iter().any(|p| p.1.is_ok());
            let why = if ok { None } else { plan.pieces.iter().find_map(|p| p.1.clone().err()) };
            price = Some((plan.cost, why));
            // Clearing leaves empty ground alone; do not paint it red.
            let clear = *tool == Tool::Clear;
            let pieces = plan
                .pieces
                .into_iter()
                .filter(|p| !clear || p.1.is_ok())
                .map(|(p, r)| (p, r.is_ok() && !clear))
                .collect();
            if let Tool::Build(k) = tool {
                let d = &self.defs.buildings[self.defs.find(k).unwrap()];
                let at = if let Command::Build { at, .. } = c { at } else { p };
                m.area = match d.kind {
                    Kind::Well { radius } | Kind::Shrine { radius } => area(&w.map, at, size, radius).collect(),
                    Kind::Cistern { area: r, .. } => area(&w.map, at, size, r).collect(),
                    Kind::Fountain { reach, .. } => match w.cistern_for(&self.defs, at, size, reach) {
                        Some(id) => w.buildings.get(id).map(|c| footprint(c.at, c.size).collect()).unwrap_or_default(),
                        None => vec![],
                    },
                    _ => vec![],
                };
            }
            m.ghost = Some((name, size, pieces));
        } else if self.tool.is_none() {
            m.hover = here.filter(|_| self.selected.is_none());
        }
        if let Some(id) = self.selected
            && let Some(b) = w.buildings.get(id)
        {
            m.patrols = w.preview_patrols(&self.defs, id, 2);
            match self.defs.b(b.def).kind {
                Kind::Cistern { .. } => m.area = w.catchment(&self.defs, id),
                Kind::Well { radius } | Kind::Shrine { radius } => {
                    m.area = area(&w.map, b.at, b.size, radius).collect()
                }
                _ => {}
            }
        }
        (m, price)
    }

    pub fn draw(&mut self) -> DrawList {
        // Forget what no longer exists.
        if let Some(w) = &self.world {
            self.selected = self.selected.filter(|i| w.buildings.get(*i).is_some());
            self.walker = self.walker.filter(|i| w.walkers.get(*i).is_some());
        }
        let assets = self.assets.clone();
        let mut list = DrawList::new(self.size.0, self.size.1);
        let mut price = None;
        match (&self.world, self.screen) {
            (Some(w), Screen::City) => {
                let (marks, p) = self.marks(w);
                price = p;
                self.view(w, &marks).draw(&mut list, &assets);
            }
            _ => self.draw_backdrop(&mut list, &assets),
        }
        let scale = self.scale();
        let mut pen = Pen {
            p: Painter { list: &mut list, assets: &assets, scale },
            hits: vec![],
            mouse: (self.mouse.0 / scale, self.mouse.1 / scale),
            down: self.left_down,
        };
        match self.screen {
            Screen::Menu => self.draw_menu(&mut pen),
            Screen::Chart => self.draw_chart(&mut pen),
            Screen::Free => self.draw_free(&mut pen),
            Screen::Briefing => self.draw_briefing(&mut pen),
            Screen::City => {
                if let Some(w) = &self.world {
                    self.draw_news(&mut pen, w);
                    self.draw_info(&mut pen, w);
                    self.draw_side(&mut pen, w);
                    self.draw_top(&mut pen, w);
                    if let Some(p) = self.page {
                        self.draw_page(&mut pen, w, p);
                    }
                }
            }
        }
        if let Some(d) = self.dialog {
            self.draw_dialog(&mut pen, d);
        }
        self.draw_pointer(&mut pen, price);
        self.hits = pen.hits;
        list
    }

    fn draw_backdrop(&self, list: &mut DrawList, assets: &Assets) {
        let marks = Marks::default();
        let mut v = self.view(&self.backdrop, &marks);
        // Drift slowly round the town.
        let t = self.time as f64 * 0.02;
        let zoom = if self.scale() == 2 { 2 } else { 1 };
        v.cam = Camera::at(pos(37, 40), zoom);
        v.cam.x += t.sin() * 420.0;
        v.cam.y += (t * 0.7).cos() * 260.0;
        v.between = self.acc.min(1.0);
        v.overlay = Overlay::None;
        v.weather = false;
        v.draw(list, assets);
    }

    /// The price beside the pointer, tooltips and passing notes.
    fn draw_pointer(&self, pen: &mut Pen, price: Option<(i32, Option<Rejected>)>) {
        let (sw, sh) = self.units();
        let (mx, my) = pen.mouse;
        if let Some((cost, why)) = price {
            let (text, c) = match why {
                Some(r) => (r.label().to_string(), RED),
                None => (format!("{cost} shekels"), INK),
            };
            let w = pen.p.width(Style::Bold, &text) + 16;
            let r = rect((mx + 18).min(sw - SIDE - w), my + 18, w, 26);
            pen.p.frame("tip", r);
            pen.p.text(Style::Bold, r.x + 8, r.y + 3, c, &text);
        }
        let tip = pen.hits.iter().rev().find(|h| h.r.has(mx, my)).map(|h| h.tip.clone()).unwrap_or_default();
        if !tip.is_empty() && !self.left_down {
            let lines = pen.p.wrap(Style::Small, 260, &tip);
            let w = lines.iter().map(|l| pen.p.width(Style::Small, l)).max().unwrap_or(0) + 16;
            let h = lines.len() as i32 * Style::Small.line() + 12;
            let x = if mx + 16 + w > sw { mx - w - 8 } else { mx + 16 };
            let r = rect(x, (my + 20).min(sh - h - 2), w, h);
            pen.p.fill(rect(r.x + 3, r.y + 3, r.w, r.h), [0, 0, 0, 80]);
            pen.p.frame("tip", r);
            for (i, l) in lines.iter().enumerate() {
                pen.p.text(Style::Small, r.x + 8, r.y + 6 + i as i32 * Style::Small.line(), INK, l);
            }
        }
        if let Some((n, _)) = &self.note {
            let w = pen.p.width(Style::Bold, n) + 32;
            let mid = if self.screen == Screen::City { (sw - SIDE) / 2 } else { sw / 2 };
            let r = rect(mid - w / 2, sh - 60, w, 34);
            pen.p.frame("tip", r);
            pen.p.text(Style::Bold, r.x + 16, r.y + 7, INK, n);
        }
    }

    /// Background sound for what is on screen.
    pub fn ambience(&self) -> Ambience {
        let (w, cam) = match (&self.world, self.screen) {
            (Some(w), Screen::City) => (w, self.cam),
            _ => return Ambience { sea: 0.25, birds: 0.1, ..Default::default() },
        };
        let c = cam.pick((2, 2), 1, 1);
        let (mut sea, mut town, mut all) = (0, 0, 0);
        for p in area(&w.map, pos(c.x.clamp(0, w.map.w - 1), c.y.clamp(0, w.map.h - 1)), 1, 11 >> cam.zoom.min(1)) {
            all += 1;
            sea += w.map.is_water(p) as i32;
            town += w.map.building_at(p).is_some() as i32;
        }
        let share = |n: i32| n as f32 / all.max(1) as f32;
        let wet = w.date().is_rainy() && self.weather;
        Ambience {
            sea: (share(sea) * 1.6).min(1.0),
            town: (share(town) * 2.2).min(1.0) * (w.city.people as f32 / 300.0).min(1.0),
            birds: (1.0 - share(sea) - share(town) * 1.5).clamp(0.0, 1.0) * if wet { 0.3 } else { 1.0 },
            rain: if wet { 0.5 } else { 0.0 },
            music: if w.city.mood < 0 || w.city.money < 0 {
                3
            } else if w.city.people >= 300 {
                2
            } else {
                1
            },
        }
    }

    /// Press a control by its key, as a click would.
    pub fn press(&mut self, key: &str) -> bool {
        let found = self.hits.iter().rev().find(|h| h.key == key).map(|h| h.act.clone());
        let ok = found.is_some();
        if let Some(a) = found {
            self.act(a);
        }
        ok
    }
}
