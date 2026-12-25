//! The state around a city, what input does to it, and the order of drawing.
use crate::save::*;
use crate::*;
use data::Pack;
use data::mapgen::{Land, Plan};
use scene::*;
use serde::{Deserialize, Serialize};
use sim::*;
use std::collections::BTreeSet;
use std::sync::Arc;
use words::{t, tr};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Menu,
    /// The choice of a campaign.
    Voyages,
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
    Routes,
    Voyages,
    Gods,
    Army,
    Stores,
    Messages,
    /// The city month by month.
    Years,
    Help,
}
/// What to do with a nation.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Affair {
    Trade,
    Favours,
    War,
}
/// Windows that stop the clock.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dialog {
    Pause,
    Save,
    Load,
    Options,
    Keys,
    Codex,
    /// The game broke the last time it ran.
    Crashed,
    Credits,
    Won,
    Lost,
}
#[derive(Clone, PartialEq, Debug)]
pub enum Tool {
    Road,
    Avenue,
    Clear,
    Gate,
    Build(String),
    /// Choose where a company should stand.
    Muster(u16),
}

/// Everything a control can do.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Act {
    #[default]
    Nothing,
    /// Closer to the middle of the view, or farther away.
    Zoom(i32),
    Go(Screen),
    /// To the chart of a campaign, by its id.
    Voyage(String),
    Open(Page),
    Dialog(Dialog),
    Back,
    Tool(Tool),
    Shelf(Category),
    Partner(usize),
    Leaf(usize),
    Affair(Affair),
    /// Pick or drop a company for a campaign.
    Pick(u16),
    /// The scale of the next festival.
    Rite(Scale),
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
    /// Wait for a new key for this order.
    Ask(&'static str),
    OldKeys,
    AllYears(bool),
    /// The list of a part of the codex, and one leaf of it.
    Codex(data::codex::Part),
    Read(String),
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
    /// A wheel or two fingers: lines, or exact pixels. Positive is right and down.
    Scroll {
        x: f32,
        y: f32,
        exact: bool,
    },
    /// Two fingers spreading apart, as a part of the present size.
    Pinch(f32),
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
    /// Raiders are coming.
    Horn,
    /// A god, a feast or a finished stage.
    Bell,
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
    pub wind: f32,
    /// 0 menu, 1 calm, 2 lively, 3 uneasy, 4 late summer, 5 the rains,
    /// 6 a city its gods love, 7 war. Then those that take turns: 8 calm, 9 lively,
    /// 10 a feast, 11 uneasy, 12 a great city.
    pub music: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub tick: u64,
    pub text: String,
    pub at: Option<Pos>,
    pub bad: bool,
    /// Seconds left on screen.
    #[serde(skip)]
    pub left: f32,
}

/// A free city being planned.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Wish {
    pub plan: data::mapgen::Plan,
    pub money: i32,
    pub lively: bool,
}

pub struct Game {
    pub defs: Defs,
    pub pack: Pack,
    pub assets: Arc<Assets>,
    pub host: Box<dyn Host>,
    pub profile: Profile,
    pub world: Option<World>,
    /// The living town behind the menus.
    pub backdrop: World,
    pub screen: Screen,
    pub page: Option<Page>,
    pub dialog: Option<Dialog>,
    pub shelf: Option<Category>,
    /// The partner shown on the page of routes.
    pub partner: usize,
    /// The half of the help now open.
    pub leaf: usize,
    /// What the page about nations is dealing with, and the companies picked for war.
    pub affair: Affair,
    pub picked: Vec<u16>,
    pub rite: Scale,
    /// Places to come back to with F2, F3 and F4.
    pub places: [Option<Pos>; 3],
    pub(crate) hand: crate::swipe::Hand,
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
    /// What scrolls on the pages, and how far it is.
    pub rolls: Rolls,
    pub cues: Vec<Cue>,
    /// Sounds of the city itself, for the host to play.
    pub heard: Vec<crate::noise::Heard>,
    pub(crate) ear: crate::noise::Ear,
    pub saves: Vec<(String, Meta)>,
    pub brief: String,
    pub wish: Wish,
    /// Set by tests that want to know where the last frame put its words.
    pub audit: Option<scene::Audit>,
    /// The land that `wish` describes.
    pub(crate) sketch: Option<TileMap>,
    /// Playing as part of the campaign.
    pub voyage: bool,
    /// The campaign whose chart is on the table.
    pub course: String,
    pub quit: bool,
    /// The city without the interface.
    pub bare: bool,
    /// A picture is wanted: the host draws `picture` and hands it to `keep_picture`.
    pub snap: bool,
    /// The order that waits for a new key.
    /// The part of the codex on the table, the leaf that is open, and its map.
    pub(crate) part: data::codex::Part,
    pub open: Option<String>,
    pub(crate) plate: Option<TileMap>,
    /// The leaf was opened from the list, and closes to it.
    pub(crate) listed: bool,
    /// Where the report of the last crash lies.
    pub(crate) wreck: String,
    pub asking: Option<&'static str>,
    /// The years on the page of history: the last ten, or all.
    pub all_years: bool,
    /// Off to make pictures repeatable.
    pub weather: bool,
    pub time: f32,
    pub note: Option<(String, f32)>,
    /// A control that loses something acts only when pressed twice.
    pub(crate) sure: Option<String>,
    /// The tick of the last save, so that leaving can warn of what would be lost.
    saved: u64,
    pub(crate) size: (i32, i32),
    pub(crate) mouse: (i32, i32),
    pub(crate) drag: Option<Pos>,
    pub(crate) pan: Option<(i32, i32, bool)>,
    pub(crate) left_down: bool,
    /// The button being pressed, and where: its key and what it does.
    pub pressed: Option<(String, Act, (i32, i32))>,
    /// The button pressed last, where and when.
    pub(crate) last: Option<(String, (i32, i32), f32)>,
    pub(crate) on_minimap: bool,
    /// How many pieces the last picture had: the next will have about as many.
    pub(crate) pieces: usize,
    pub(crate) held: BTreeSet<String>,
    pub(crate) acc: f32,
}

/// Ticks per second at each speed.
const RATES: [f32; 4] = [0.0, 20.0, 60.0, 180.0];
pub const SIDE: i32 = 236;
pub const TOP: i32 = 32;

pub fn date_text(w: &World) -> String {
    let d = w.date();
    let year = w.scenario.year.saturating_sub(d.year).to_string();
    t!("{month} {year} BCE", month = MONTHS[d.month as usize], year)
}
pub use words::number;

impl Game {
    pub fn new(assets: Arc<Assets>, host: Box<dyn Host>) -> Result<Game, String> {
        let pack = Pack::ours()?;
        let backdrop = data::demo_town(&pack.defs);
        Ok(Game::of(pack, backdrop, assets, host))
    }
    /// Another game than ours, with this city behind its menus.
    pub fn of(pack: Pack, backdrop: World, assets: Arc<Assets>, host: Box<dyn Host>) -> Game {
        let profile = host.read(PROFILE).and_then(|b| Profile::read(&b)).unwrap_or_else(|| {
            let mut fresh = Profile::default();
            fresh.settings.language = host.language();
            fresh
        });
        words::speak(profile.settings.language);
        Game {
            defs: pack.defs.clone(),
            pack,
            assets,
            host,
            profile,
            world: None,
            backdrop,
            screen: Screen::Menu,
            page: None,
            dialog: None,
            shelf: None,
            partner: 0,
            leaf: 0,
            audit: None,
            affair: Affair::Trade,
            picked: vec![],
            rite: Scale::Common,
            places: [None; 3],
            hand: Default::default(),
            views: false,
            tool: None,
            cam: Camera::at(pos(36, 37), 1),
            overlay: Overlay::None,
            selected: None,
            walker: None,
            speed: 1,
            messages: vec![],
            hits: vec![],
            rolls: Rolls::default(),
            cues: vec![],
            heard: vec![],
            ear: Default::default(),
            saves: vec![],
            brief: String::new(),
            wish: Wish { plan: Plan { land: Land::Coast, size: 96, seed: 1 }, money: 6000, lively: true },
            sketch: None,
            voyage: false,
            course: String::new(),
            quit: false,
            bare: false,
            snap: false,
            part: Default::default(),
            open: None,
            plate: None,
            listed: false,
            wreck: String::new(),
            asking: None,
            all_years: false,
            weather: true,
            time: 0.0,
            note: None,
            sure: None,
            saved: 0,
            size: (1280, 720),
            mouse: (0, 0),
            drag: None,
            pan: None,
            left_down: false,
            pressed: None,
            last: None,
            on_minimap: false,
            pieces: 0,
            held: BTreeSet::new(),
            acc: 0.0,
        }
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
    pub(crate) fn paused(&self) -> bool {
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

    fn scroll(&mut self, dt: f32) {
        let Some(w) = &self.world else { return };
        let held = |k: &str| self.held.contains(k);
        let (mut x, mut y) = (0.0, 0.0);
        let edge = self.profile.settings.edge_scroll && self.dialog.is_none();
        if held("left") || self.holds("left") || edge && self.mouse.0 <= 1 {
            x -= 1.0;
        }
        if held("right") || self.holds("right") || edge && self.mouse.0 >= self.size.0 - 2 {
            x += 1.0;
        }
        if held("up") || self.holds("up") || edge && self.mouse.1 <= 1 {
            y -= 1.0;
        }
        if held("down") || self.holds("down") || edge && self.mouse.1 >= self.size.1 - 2 {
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
            match &e.kind {
                EventKind::Won => {
                    self.dialog = Some(Dialog::Won);
                    self.cues.push(Cue::Won);
                    self.profile.won(&self.defs, w);
                    self.bare = false;
                    self.keep();
                    return;
                }
                EventKind::Lost => {
                    self.dialog = Some(Dialog::Lost);
                    self.cues.push(Cue::Lost);
                    self.bare = false;
                    return;
                }
                EventKind::NewYear if self.profile.settings.autosave => {
                    let bytes = pack(&self.defs, w, self.voyage, self.places, &self.messages);
                    let _ = self.host.write(&format!("{AUTOSAVE}.sufet"), &bytes);
                }
                _ => {}
            }
            let Some((text, bad, cue)) = crate::news::news(&self.defs, &e.kind) else { continue };
            self.cues.push(cue);
            // Do not repeat the same news within a fortnight.
            let fresh = |m: &Message| m.text == text && e.tick < m.tick + 14 * TICKS_PER_DAY;
            if !self.messages.iter().rev().take(6).any(fresh) {
                self.messages.push(Message { tick: e.tick, text, at: e.at, bad, left: 9.0 });
            }
        }
    }

    pub(crate) fn keep(&mut self) {
        let _ = self.host.write(PROFILE, &self.profile.write());
    }
    /// True the second time in a row that the same thing is asked.
    fn certain(&mut self, what: &str, warning: &str) -> bool {
        if self.sure.as_deref() == Some(what) {
            self.sure = None;
            return true;
        }
        self.sure = Some(what.into());
        self.say(warning);
        false
    }
    /// Tell the player that the game broke last time, and where the report is.
    pub fn crashed(&mut self, report: String) {
        (self.wreck, self.dialog) = (report, Some(Dialog::Crashed));
    }
    /// Keep the city if the program is closing.
    pub fn closing(&mut self) {
        if let Some(w) = self.world.as_ref().filter(|w| w.tick > self.saved && self.profile.settings.autosave) {
            let _ = self.host.write("Autosave.sufet", &pack(&self.defs, w, self.voyage, self.places, &self.messages));
        }
    }
    pub(crate) fn say(&mut self, text: impl Into<String>) {
        self.note = Some((text.into(), 4.0));
    }

    fn survey(&mut self) {
        self.sketch = TileMap::parse(&data::mapgen::free(self.wish.plan)).ok();
    }

    /// Enter a scenario.
    pub fn start(&mut self, id: &str) -> Result<(), String> {
        self.saved = 0;
        let mut w = self.pack.start(id, 7 + self.time as u64)?;
        self.profile.bequeath(&self.defs, &mut w);
        self.set_level(&mut w);
        self.enter(w);
        Ok(())
    }
    fn set_level(&self, w: &mut World) {
        let level = self.profile.settings.level;
        if level != w.city.level_now {
            let _ = w.apply(&self.defs, &Command::Level { level });
            w.events.clear();
        }
    }
    /// Go to a place that was marked, or mark the one in view.
    pub(crate) fn place(&mut self, i: usize, mark: bool) {
        let key = self.cap(["place1", "place2", "place3"][i]);
        if mark {
            let at = self.cam.pick(self.size, self.size.0 / 2, self.size.1 / 2);
            self.places[i] = Some(at);
            self.say(t!("Marked. {key} brings you back here.", key));
        } else if let Some(p) = self.places[i] {
            self.cam = Camera::at(p, self.cam.zoom);
        } else {
            self.say(t!("Shift and {key} marks this place.", key));
        }
    }
    pub fn enter(&mut self, w: World) {
        self.saved = self.saved.min(w.tick);
        // Look at the town, or at the middle of the land if there is none.
        let homes = || w.buildings.iter().filter(|(_, b)| b.house.is_some()).map(|(_, b)| b.at);
        let n = (homes().count() as i32).max(1);
        let sum = homes().fold((0, 0), |s, p| (s.0 + p.x as i32, s.1 + p.y as i32));
        let heart = pos((sum.0 / n) as i16, (sum.1 / n) as i16);
        let busy = homes().min_by_key(|p| p.dist(heart)).or(w.buildings.iter().next().map(|(_, b)| b.at));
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
        self.bare = false;
        self.places = [None; 3];
    }
    fn list_saves(&mut self) {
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

    /// The shelf that a tool lies on. Roads, plots and the like lie on none.
    fn shelf_of(&self, t: &Tool) -> Option<Category> {
        match t {
            Tool::Build(k) if k != "house" && k != "great_house" => {
                self.defs.buildings.iter().find(|b| b.id == *k).map(|b| b.category)
            }
            Tool::Avenue => Some(Category::Beauty),
            _ => None,
        }
    }
    pub fn act(&mut self, a: Act) {
        if !matches!(a, Act::Nothing | Act::Do(_) | Act::Minimap) {
            self.cues.push(Cue::Click);
        }
        if !matches!(a, Act::Delete(_) | Act::LeaveCity) {
            self.sure = None;
        }
        // Whatever is not a submenu closes the one that is open. A shelf stays while
        // things are taken from it.
        let stays = match &a {
            Act::Nothing | Act::Minimap | Act::Shelf(_) | Act::Views => true,
            Act::Tool(t) => self.shelf.is_some() && self.shelf == self.shelf_of(t),
            _ => false,
        };
        if !stays {
            (self.shelf, self.views) = (None, false);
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
            Act::Voyage(id) => {
                self.course = id;
                self.screen = Screen::Chart;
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
            Act::Tool(t) => self.take(t),
            Act::Shelf(c) => {
                self.shelf = if self.shelf == Some(c) { None } else { Some(c) };
                (self.views, self.page) = (false, None);
            }
            Act::Partner(i) => self.partner = i,
            Act::Leaf(i) => self.leaf = i,
            Act::Affair(a) => self.affair = a,
            Act::Pick(id) => match self.picked.iter().position(|p| *p == id) {
                Some(i) => {
                    self.picked.remove(i);
                }
                None => self.picked.push(id),
            },
            Act::Rite(s) => self.rite = s,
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
                self.set_course(&id);
                self.brief = id;
                self.dialog = None;
                self.screen = Screen::Briefing;
            }
            Act::Shape(w) => {
                self.wish = w;
                self.survey();
            }
            Act::Settle => match self.pack.free(self.wish.plan, self.wish.money, self.wish.lively) {
                Ok(mut w) => {
                    self.voyage = false;
                    self.set_level(&mut w);
                    self.enter(w);
                }
                Err(e) => self.say(e),
            },
            Act::Start => {
                self.voyage = self.pack.voyages.of(&self.brief).is_some();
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
                if self.certain(&n, "Press again to delete this save.") {
                    self.host.delete(&n);
                    self.list_saves();
                }
            }
            Act::Minimap => self.jump(),
            Act::Zoom(by) => self.zoom_at(by, self.middle()),
            Act::Deselect => (self.selected, self.walker) = (None, None),
            Act::Set(s) => self.set(s),
            Act::AllYears(all) => self.all_years = all,
            Act::Codex(part) => {
                (self.part, self.open, self.listed) = (part, None, true);
                self.dialog = Some(Dialog::Codex);
            }
            Act::Read(id) => {
                self.listed &= self.dialog == Some(Dialog::Codex);
                self.read(&id);
            }
            Act::Ask(id) => self.asking = if self.asking == Some(id) { None } else { Some(id) },
            Act::OldKeys => {
                let mut s = self.profile.settings.clone();
                s.keys.clear();
                self.set(s);
            }
            Act::PlayOn => self.dialog = None,
            Act::LeaveCity => self.leave_city(),
            Act::Quit => self.quit = true,
        }
    }

    /// Lay out the chart that a mission is on.
    fn set_course(&mut self, scenario: &str) {
        if let Some(c) = self.pack.voyages.of(scenario) {
            self.course = c.id.clone();
        }
    }
    /// Take a tool in hand, or put it away if it is there already.
    fn take(&mut self, t: Tool) {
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
    /// New settings hold at once, and are kept.
    pub(crate) fn set(&mut self, s: Settings) {
        words::speak(s.language);
        // A city already begun takes the new level too.
        if s.level != self.level()
            && self.screen == Screen::City
            && let Some(w) = &mut self.world
        {
            let _ = w.apply(&self.defs, &Command::Level { level: s.level });
        }
        self.profile.settings = s;
        self.keep();
    }
    /// Back to the chart or the menu. What is not saved is asked about once.
    fn leave_city(&mut self) {
        let new = self.world.as_ref().is_some_and(|w| w.tick > self.saved && !w.city.over);
        if new
            && self.dialog == Some(Dialog::Pause)
            && !self.certain("leave", "Not saved. Press again to leave anyway.")
        {
            return;
        }
        self.world = None;
        self.dialog = None;
        // Nothing of the city stays open behind the menus.
        (self.page, self.shelf, self.tool, self.views) = (None, None, None, false);
        (self.selected, self.walker, self.overlay) = (None, None, Overlay::None);
        self.screen = if self.voyage { Screen::Chart } else { Screen::Menu };
    }
    pub(crate) fn back(&mut self) {
        self.asking = None;
        if self.dialog == Some(Dialog::Codex) && self.listed && self.open.take().is_some() {
            return;
        }
        if let Some(d) = self.dialog {
            let inner = matches!(d, Dialog::Save | Dialog::Load | Dialog::Options);
            self.dialog = if d == Dialog::Keys {
                Some(Dialog::Options)
            } else if inner && self.screen == Screen::City {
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
                    let sailing = self.pack.voyages.of(&self.brief).is_some();
                    self.screen = if sailing { Screen::Chart } else { Screen::Menu };
                }
                Screen::Chart => self.screen = Screen::Voyages,
                Screen::Voyages | Screen::Free => self.screen = Screen::Menu,
                Screen::Menu => {}
            }
        }
    }

    /// Give an order to the city, with a sound and an explanation if refused.
    pub fn command(&mut self, c: Command) -> bool {
        let Some(w) = &mut self.world else { return false };
        let cue = match &c {
            Command::Road { .. } | Command::Avenue { .. } | Command::Gatepost { .. } => Cue::Road,
            Command::Build { .. } | Command::Fill { .. } => Cue::Build,
            Command::Clear { .. } => Cue::Clear,
            Command::Route { .. } | Command::Ransom { .. } | Command::Compete { .. } => Cue::Coin,
            Command::Venture { .. } => Cue::Ship,
            Command::Muster { .. } | Command::Raise { .. } => Cue::Horn,
            _ => Cue::Click,
        };
        match w.apply(&self.defs, &c) {
            Ok(()) => {
                self.cues.push(cue);
                if matches!(c, Command::Muster { .. }) {
                    self.tool = None;
                }
                self.hear();
                true
            }
            Err(r) => {
                self.cues.push(Cue::Deny);
                self.say(format!("{}.", tr(r.label())));
                false
            }
        }
    }

    /// The order a tool would give for a drag between two tiles.
    pub(crate) fn intent(&self, from: Pos, to: Pos) -> Option<Command> {
        Some(match self.tool.as_ref()? {
            Tool::Road => Command::Road { from, to },
            Tool::Avenue => Command::Avenue { from, to },
            Tool::Clear => Command::Clear { from, to },
            Tool::Gate => Command::Gatepost { at: to },
            Tool::Muster(c) => Command::Muster { company: *c, at: Some(to) },
            Tool::Build(k) => {
                let size = self.defs.buildings[self.defs.find(k)?].size;
                let d = &self.defs.buildings[self.defs.find(k)?];
                // Small things that need no hands are laid out by dragging.
                if k == "house" || size == 1 && d.workers == 0 && matches!(d.kind, Kind::Decor | Kind::Wall) {
                    Command::Fill { kind: k.clone(), from, to }
                } else {
                    let back = (size - 1) / 2;
                    Command::Build { kind: k.clone(), at: pos(to.x - back, to.y - back) }
                }
            }
        })
    }

    /// The level of the city on screen, or of the next one.
    pub(crate) fn level(&self) -> Level {
        match (&self.world, self.screen) {
            (Some(w), Screen::City) => w.city.level_now,
            _ => self.profile.settings.level,
        }
    }

    /// The first Phoenician coins were struck about 450 BCE. Before that, silver
    /// was weighed.
    pub(crate) fn coins(&self, w: &World) -> bool {
        w.year() <= 450
    }
    /// What a building is called in the year it is.
    pub(crate) fn called<'a>(&self, w: &World, d: &'a BuildingDef) -> &'a str {
        match d.kind {
            Kind::Mint { .. } if self.coins(w) => "Mint",
            Kind::Mint { .. } => "Silver house",
            _ => &d.name,
        }
    }

    /// Background sound for what is on screen.
    pub fn ambience(&self) -> Ambience {
        let (w, cam) = match (&self.world, self.screen) {
            (Some(w), Screen::City) => (w, self.cam),
            _ => return Ambience { sea: 0.25, birds: 0.1, ..Default::default() },
        };
        let c = cam.pick((2, 2), 1, 1);
        let (mut sea, mut town, mut rock, mut all) = (0, 0, 0, 0);
        for p in area(&w.map, pos(c.x.clamp(0, w.map.w - 1), c.y.clamp(0, w.map.h - 1)), 1, 11 >> cam.zoom.min(1)) {
            all += 1;
            sea += w.map.is_water(p) as i32;
            rock += (w.map.terrain[w.map.i(p)] == Terrain::Rock) as i32;
            town += w.map.building_at(p).is_some() as i32;
        }
        let share = |n: i32| n as f32 / all.max(1) as f32;
        let wet = (w.date().is_rainy() || w.storm()) && self.weather;
        Ambience {
            sea: (share(sea) * 1.6).min(1.0),
            town: (share(town) * 2.2).min(1.0) * (w.city.people as f32 / 300.0).min(1.0),
            birds: (1.0 - share(sea) - share(town) * 1.5).clamp(0.0, 1.0) * if wet { 0.3 } else { 1.0 },
            rain: if wet && w.storm() {
                1.0
            } else if wet {
                0.5
            } else {
                0.0
            },
            wind: (share(rock) * 1.8 + if w.storm() { 0.6 } else { 0.05 }).min(1.0),
            music: self.mood_music(w),
        }
    }

    /// Tunes in spring and early summer, slow music in late summer and winter.
    /// Where a mood has several pieces they change every three months.
    fn mood_music(&self, w: &World) -> usize {
        let d = w.date();
        let of = |pieces: &[usize]| pieces[(d.year as usize * 4 + d.month as usize / 3) % pieces.len()];
        if w.raiders() > 0 || w.fortunes.blockade.is_some() {
            7
        } else if w.city.mood < 0 || w.city.money < 0 {
            of(&[3, 11])
        } else if w.tick < w.city.feast_until {
            10
        } else if d.is_rainy() {
            if w.city.blessed_by.contains(&true) { 6 } else { 5 }
        } else if d.month >= 7 {
            of(&[4, 12, 4])
        } else if w.city.people >= 1200 {
            of(&[2, 12, 9])
        } else if w.city.people >= 300 {
            of(&[2, 9, 8])
        } else {
            of(&[1, 8])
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
