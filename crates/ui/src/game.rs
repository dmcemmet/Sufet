//! The state around a city, what input does to it, and the order of drawing.
use crate::save::*;
use crate::*;
use data::Pack;
use data::mapgen::{Land, Plan};
use scene::*;
use serde::{Deserialize, Serialize};
use sim::*;
use std::sync::Arc;
use words::{t, tr};
mod acts;
mod files;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Menu,
    /// The choice of a campaign.
    Voyages,
    Chart,
    Free,
    Briefing,
    City,
    /// The maps that the player has made.
    Maps,
    /// The map editor.
    Atelier,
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
    Heroes,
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
    Give,
    Ask,
    War,
}
/// Windows that stop the clock.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dialog {
    Pause,
    Save,
    Load,
    /// A name for the map in the editor.
    KeepMap,
    Options,
    Keys,
    /// What the buttons of a controller do.
    Pad,
    Codex,
    /// The game broke the last time it ran.
    Crashed,
    Credits,
    /// A new stage of the mission, and what it is about.
    Stage,
    /// The king offers to lend silver.
    Loan,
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
    /// Take the loan on offer, or turn it down.
    Loan(bool),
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
    /// All keys as they were, or with the view on W, A, S and D.
    UsualKeys(bool),
    /// Show one of the layouts of a controller.
    PadSheet(usize),
    AllYears(bool),
    /// The trade page: foods, or everything else.
    Foods(bool),
    /// The list of a part of the codex, and one leaf of it.
    Codex(data::codex::Part),
    Read(String),
    PlayOn,
    LeaveCity,
    // The map editor, and the maps made with it.
    Ground(Ground),
    Width(i16),
    Pour,
    Shores,
    /// Back or forward by one stroke.
    Turn(bool),
    /// Bare land of this size.
    NewMap(usize),
    /// Change the map on the page of free play.
    EditSketch,
    EditMap(String),
    PlayMap(String),
    DeleteMap(String),
    PlayBench,
    LeaveBench,
    // Writing a name.
    Write,
    Letter(char),
    Erase,
    SaveText,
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
    /// What a keyboard writes, for fields.
    Text(String),
    Pad(PadButton, bool),
    /// From -1 to 1. Positive is right and down.
    Stick(Stick, f32, f32),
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
    /// A beast.
    Roar,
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
    /// Whether beasts of legend come, one after another.
    pub beasts: bool,
}

/// The page of free play: what is wished for, and the land that it gives.
pub struct Free {
    pub wish: Wish,
    pub(crate) map: Option<TileMap>,
    /// A map of the player's own to play on instead: its name and its text.
    pub(crate) own: Option<(String, String)>,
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
    /// Windows to open as soon as none is.
    pub(crate) waiting: Vec<Dialog>,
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
    /// The one before, to take up again.
    pub(crate) before: Option<Tool>,
    pub cam: Camera,
    pub overlay: Overlay,
    pub selected: Option<Id>,
    pub walker: Option<Id>,
    /// 0 paused, then 1 to 3.
    pub speed: usize,
    /// The view last looked at, to come back to.
    pub(crate) last_view: Overlay,
    /// The company last gone to.
    pub(crate) company: u16,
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
    pub free: Free,
    /// Set by tests that want to know where the last frame put its words.
    #[cfg(feature = "proof")]
    pub audit: Option<scene::Audit>,
    pub maps: Vec<OwnMap>,
    pub bench: Option<Bench>,
    pub pad: crate::pad::Pad,
    /// The buttons are named as on a Steam Deck, not as on an Xbox controller.
    pub deck: bool,
    /// The host can open Steam's keyboard on the screen.
    pub steam_keys: bool,
    /// What stands in the field of the open window, and the caret in it.
    pub text: String,
    pub typing: Option<crate::typing::Typing>,
    /// The parts of the last frame, and the first control of each.
    pub(crate) layers: Vec<(&'static str, usize)>,
    /// Playing as part of the campaign.
    pub voyage: bool,
    /// The campaign whose chart is on the table.
    pub course: String,
    pub quit: bool,
    /// The city without the interface.
    pub bare: bool,
    /// A picture is wanted: the host draws `picture` and hands it to `keep_picture`.
    pub snap: bool,
    pub codex: crate::codex::Reader,
    /// Where the report of the last crash lies.
    pub(crate) wreck: String,
    /// The order that waits for a new key.
    pub asking: Option<&'static str>,
    /// The years on the page of history: the last ten, or all.
    pub all_years: bool,
    pub trade_foods: bool,
    /// Off to make pictures repeatable.
    pub weather: bool,
    pub time: f32,
    pub note: Option<(String, f32)>,
    /// A control that loses something acts only when pressed twice.
    pub(crate) sure: Option<String>,
    /// The tick of the last save, so that leaving can warn of what would be lost.
    saved: u64,
    pub(crate) size: (i32, i32),
    pub ptr: crate::input::Pointer,
    /// How many pieces the last picture had: the next will have about as many.
    pub(crate) pieces: usize,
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
            waiting: vec![],
            partner: 0,
            leaf: 0,
            #[cfg(feature = "proof")]
            audit: None,
            affair: Affair::Trade,
            picked: vec![],
            rite: Scale::Common,
            places: [None; 3],
            hand: Default::default(),
            views: false,
            tool: None,
            before: None,
            cam: Camera::at(pos(36, 37), 1),
            overlay: Overlay::None,
            selected: None,
            walker: None,
            speed: 1,
            last_view: Overlay::None,
            company: 0,
            messages: vec![],
            hits: vec![],
            rolls: Rolls::default(),
            cues: vec![],
            heard: vec![],
            ear: Default::default(),
            saves: vec![],
            brief: String::new(),
            free: Free {
                wish: Wish {
                    plan: Plan { land: Land::Coast, size: 96, seed: 1 },
                    money: 6000,
                    lively: true,
                    beasts: false,
                },
                map: None,
                own: None,
            },
            maps: vec![],
            bench: None,
            pad: Default::default(),
            deck: false,
            steam_keys: false,
            text: String::new(),
            typing: None,
            layers: vec![],
            voyage: false,
            course: String::new(),
            quit: false,
            bare: false,
            snap: false,
            codex: Default::default(),
            wreck: String::new(),
            asking: None,
            all_years: false,
            trade_foods: false,
            weather: true,
            time: 0.0,
            note: None,
            sure: None,
            saved: 0,
            size: (1280, 720),
            ptr: Default::default(),
            pieces: 0,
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
    /// A screen as low as that of a Steam Deck, where every line counts.
    pub(crate) fn low(&self) -> bool {
        self.units().1 <= 800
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
        self.update_pad(dt);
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

    fn scroll(&mut self, dt: f32) {
        if self.typing.is_some() {
            return;
        }
        let held = |k: &str| self.ptr.keys.contains(k);
        let (mut x, mut y) = (0.0, 0.0);
        let edge = self.profile.settings.edge_scroll && self.dialog.is_none();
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
        let v = dt as f64 * 900.0 * self.scale() as f64;
        self.pan_by(x * v, y * v);
    }

    /// Turn what happened in the city into messages, sounds and endings.
    pub fn hear(&mut self) {
        if self.dialog.is_none() && !self.waiting.is_empty() {
            self.dialog = Some(self.waiting.remove(0));
        }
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
                EventKind::NewStage { .. } => {
                    self.waiting.push(Dialog::Stage);
                    self.cues.push(Cue::Bell);
                }
                EventKind::LoanOffered { .. } => self.waiting.push(Dialog::Loan),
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

    /// True the second time in a row that the same thing is asked.
    pub(crate) fn certain(&mut self, what: &str, warning: &str) -> bool {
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
    pub(crate) fn say(&mut self, text: impl Into<String>) {
        self.note = Some((text.into(), 4.0));
    }

    fn survey(&mut self) {
        self.free.own = None;
        self.free.map = TileMap::parse(&data::mapgen::free(self.free.wish.plan)).ok();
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
            self.say(t!("Ctrl and {key} marks this place.", key));
        }
    }
    /// Nothing of one city or map stays open over the next one, or behind the menus.
    pub(crate) fn clear_table(&mut self) {
        (self.dialog, self.page, self.shelf, self.views) = (None, None, None, false);
        (self.selected, self.walker, self.overlay) = (None, None, Overlay::None);
        (self.tool, self.before, self.note) = (None, None, None);
        self.pad.zone = Default::default();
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
        self.clear_table();
        self.speed = 1;
        self.messages.clear();
        self.waiting.clear();
        self.bare = false;
        self.places = [None; 3];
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
}
