//! The state around a city, what input does to it, and the order of drawing.
use crate::save::*;
use crate::*;
use data::Pack;
use data::mapgen::{Land, Plan};
use scene::*;
use sim::*;
use std::collections::BTreeSet;
use std::sync::Arc;
use words::{t, tr};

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
    Routes,
    Voyages,
    Gods,
    Army,
    Stores,
    Messages,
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
    /// 0 menu, 1 calm, 2 lively, 3 uneasy, 4 late summer, 5 the rains,
    /// 6 a city its gods love, 7 war.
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
    pub saves: Vec<(String, Meta)>,
    pub brief: String,
    pub wish: Wish,
    /// Set by tests that want to know where the last frame put its words.
    pub audit: Option<scene::Audit>,
    /// The land that `wish` describes.
    pub(crate) sketch: Option<TileMap>,
    /// Playing as part of the campaign.
    pub voyage: bool,
    pub quit: bool,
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
    pub(crate) on_minimap: bool,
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
            saves: vec![],
            brief: String::new(),
            wish: Wish { plan: Plan { land: Land::Coast, size: 96, seed: 1 }, money: 6000, lively: true },
            sketch: None,
            voyage: false,
            quit: false,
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
            on_minimap: false,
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
            let name = |k: &str| self.defs.find(k).map_or("Building", |i| &*self.defs.buildings[i].name);
            let (text, bad, cue) = match &e.kind {
                Fire { kind } => (t!("Fire! A {what:low} is burning.", what = name(kind)), true, Cue::Fire),
                BurnedDown => (tr("A building has burned to the ground.").into_owned(), true, Cue::Crash),
                Collapsed { kind } => (
                    t!("A {what:low} has collapsed. A mason might have saved it.", what = name(kind)),
                    true,
                    Cue::Crash,
                ),
                Theft { money } => (t!("Thieves have taken {money} {money|shekel|shekels}.", money), true, Cue::News),
                Fever { people } => {
                    (t!("Fever has carried off {people} {people|person|people}.", people), true, Cue::News)
                }
                Harvest { good, units } => (
                    t!("Harvest: {units} {units|measure|measures} of {good:low}.", units, good = good.label()),
                    false,
                    Cue::News,
                ),
                ShipArrived => (tr("A merchant ship has reached the dock.").into_owned(), false, Cue::Ship),
                CaravanArrived => (tr("A caravan has come in from the hills.").into_owned(), false, Cue::News),
                ShipLeft { money } | CaravanLeft { money } if *money > 0 => {
                    (t!("The merchants paid {money} {money|shekel|shekels}.", money), false, Cue::Coin)
                }
                Hungry => (tr("People are going hungry.").into_owned(), true, Cue::News),
                CisternDry => (tr("A cistern has run dry.").into_owned(), true, Cue::News),
                Debt => {
                    (tr("The treasury is deep in debt. The king will not wait a year.").into_owned(), true, Cue::News)
                }
                Drought => (tr("The rains have failed. Look to your cisterns.").into_owned(), true, Cue::News),
                Demanded { from, good, loads } => (
                    t!("{from} asks for {loads} {loads|load|loads} of {good:low}.", from, loads, good = good.label()),
                    false,
                    Cue::News,
                ),
                DemandMet { from } => (t!("{from} is satisfied.", from), false, Cue::Coin),
                DemandFailed { from } => (t!("{from} waited in vain, and is angry.", from), true, Cue::News),
                RouteOpened { partner } => (t!("{partner} will trade with us.", partner), false, Cue::Coin),
                ShipBuilt => {
                    (tr("A ship of our own has left the slip. Give it a route.").into_owned(), false, Cue::Ship)
                }
                GalleyBuilt => (tr("A war galley has left the slip.").into_owned(), false, Cue::Ship),
                StanceChanged { nation, stance } => {
                    let nation = tr(nation);
                    let text = match stance {
                        Stance::Friend => t!("{nation} is now a friend of the city.", nation),
                        Stance::Rival => t!("{nation} is now a rival of the city.", nation),
                        Stance::Vassal => t!("{nation} bows to the city, and will pay tribute.", nation),
                        Stance::Lord => t!("The city bows to {nation}, and owes tribute.", nation),
                        Stance::Distant => continue,
                    };
                    (text, matches!(stance, Stance::Rival | Stance::Lord), Cue::Horn)
                }
                Revolt { nation } => (t!("{nation} has thrown off our rule!", nation), true, Cue::Horn),
                TributePaid { nation, money } => {
                    (t!("Tribute from {nation}: {money} {money|shekel|shekels}.", nation, money), false, Cue::Coin)
                }
                TributeDue { nation, money } => (
                    t!("{nation} expects tribute: {money} {money|shekel|shekels}, by midsummer.", nation, money),
                    true,
                    Cue::News,
                ),
                AidCame { nation } => (t!("Soldiers from {nation} have come to our aid.", nation), false, Cue::Horn),
                Battle { nation, won, fallen } => {
                    let text = if *won {
                        t!("Victory over {nation}! {fallen} {fallen|man|men} fell.", nation, fallen)
                    } else {
                        t!("Defeat by {nation}. {fallen} {fallen|man|men} fell.", nation, fallen)
                    };
                    (text, !won, if *won { Cue::Won } else { Cue::Horn })
                }
                ArmyHome => (tr("The army has come home.").into_owned(), false, Cue::Horn),
                CityFell { nation } => {
                    (t!("The city has fallen to {nation}! It must pay tribute.", nation), true, Cue::Crash)
                }
                SeaFight { sunk, lost } => (
                    t!(
                        "Our galleys met the enemy at sea: {sunk} of them drowned, {lost} {lost|galley|galleys} lost.",
                        sunk,
                        lost
                    ),
                    *lost > 0,
                    Cue::Ship,
                ),
                ShipLost => (tr("One of our ships has not come home.").into_owned(), true, Cue::News),
                StageDone { kind } => {
                    (t!("Another stage of the {what:low} is finished.", what = name(kind)), false, Cue::Bell)
                }
                MonumentDone { kind } => (t!("The {what:low} is finished!", what = name(kind)), false, Cue::Won),
                Blessed { god } => (t!("{god} smiles on the city.", god = god.label()), false, Cue::Bell),
                Feast { god } => (t!("The city keeps the feast of {god}.", god = god.label()), false, Cue::Bell),
                CompanyReady => (tr("A company stands at full strength.").into_owned(), false, Cue::Horn),
                RaidSeen { from, men } => (
                    t!("{from}: {men} {men|man is|men are} gathering against us. See the army page.", from, men),
                    true,
                    Cue::Horn,
                ),
                RaidBought { from } => (t!("{from} took the silver and went home.", from), false, Cue::Coin),
                RaidLanded { from } => (t!("{from} are at the edge of the city!", from), true, Cue::Horn),
                Sacked { kind } => (t!("Raiders have sacked a {what:low}.", what = name(kind)), true, Cue::Crash),
                Breach => (tr("The wall is breached!").into_owned(), true, Cue::Crash),
                Routed => (tr("A company has broken and run.").into_owned(), true, Cue::Horn),
                RaidOver => (tr("The raiders are gone.").into_owned(), false, Cue::Bell),
                Won => {
                    self.dialog = Some(Dialog::Won);
                    self.cues.push(Cue::Won);
                    self.profile.won(&self.defs, w);
                    self.keep();
                    return;
                }
                Lost => {
                    self.dialog = Some(Dialog::Lost);
                    self.cues.push(Cue::Lost);
                    return;
                }
                ColonyFounded { nation } => {
                    (t!("The settlers have landed. {nation} is ours.", nation = tr(nation)), false, Cue::Won)
                }
                VoyageHome { name, money } => {
                    let name = tr(name);
                    let text = if *money > 0 {
                        t!("{name}: the ship is home, with {money} {money|shekel|shekels} and a story.", name, money)
                    } else {
                        t!("{name}: the ship is home, with a full hold and a story.", name)
                    };
                    (text, false, Cue::Ship)
                }
                VoyageVain { name } => {
                    (t!("{name}: the ship is home. They found nothing.", name = tr(name)), true, Cue::Ship)
                }
                VoyageLost { name } => (t!("{name}: the ship was never seen again.", name = tr(name)), true, Cue::News),
                GamesCalled => (
                    tr("Heralds from Tyre call champions to the games of Melqart at midsummer.").into_owned(),
                    false,
                    Cue::Horn,
                ),
                GamesHeld { art, place } => {
                    let text = match (art, place) {
                        (Art::Wrestling, 1) => "Our wrestler has won at the games of Melqart!",
                        (Art::Song, 1) => "Our singer has won at the games of Melqart!",
                        (_, 2) => "Our champion took the second prize at the games.",
                        _ => "Our champion came home from the games with nothing.",
                    };
                    (tr(text).into_owned(), *place == 0, if *place == 1 { Cue::Won } else { Cue::News })
                }
                Quake => (tr("The ground shakes! Weak walls are coming down.").into_owned(), true, Cue::Crash),
                TombRobbed => {
                    (tr("Robbers have opened the royal tomb, curse or no curse.").into_owned(), true, Cue::Crash)
                }
                NewYear if self.profile.settings.autosave => {
                    let bytes = pack(&self.defs, w, self.voyage, self.places);
                    let _ = self.host.write(&format!("{AUTOSAVE}.sufet"), &bytes);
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
    /// Keep the city if the program is closing.
    pub fn closing(&mut self) {
        if let Some(w) = self.world.as_ref().filter(|w| w.tick > self.saved && self.profile.settings.autosave) {
            let _ = self.host.write("Autosave.sufet", &pack(&self.defs, w, self.voyage, self.places));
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
        if mark {
            let at = self.cam.pick(self.size, self.size.0 / 2, self.size.1 / 2);
            self.places[i] = Some(at);
            self.say(t!("Marked. F{n} brings you back here.", n = i + 2));
        } else if let Some(p) = self.places[i] {
            self.cam = Camera::at(p, self.cam.zoom);
        } else {
            self.say(t!("Shift and F{n} marks this place.", n = i + 2));
        }
    }
    pub fn enter(&mut self, w: World) {
        self.saved = self.saved.min(w.tick);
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
        let bytes = pack(&self.defs, w, self.voyage, self.places);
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
                self.saved = w.tick;
                self.enter(w);
                self.places = m.places;
                self.speed = 0;
                self.say("Loaded. The clock is stopped: press Space to go on.");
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

    pub fn act(&mut self, a: Act) {
        if !matches!(a, Act::Nothing | Act::Do(_) | Act::Minimap) {
            self.cues.push(Cue::Click);
        }
        if !matches!(a, Act::Delete(_) | Act::LeaveCity) {
            self.sure = None;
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
                if self.certain(&n, "Press again to delete this save.") {
                    self.host.delete(&n);
                    self.list_saves();
                }
            }
            Act::Minimap => self.jump(),
            Act::Zoom(by) => self.zoom_at(by, self.middle()),
            Act::Deselect => (self.selected, self.walker) = (None, None),
            Act::Set(s) => {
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
            Act::PlayOn => self.dialog = None,
            Act::LeaveCity => {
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
            Act::Quit => self.quit = true,
        }
    }

    pub(crate) fn back(&mut self) {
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
            music: self.mood_music(w),
        }
    }

    /// Tunes in spring and early summer, slow music in late summer and winter.
    fn mood_music(&self, w: &World) -> usize {
        let d = w.date();
        if w.raiders() > 0 {
            7
        } else if w.city.mood < 0 || w.city.money < 0 {
            3
        } else if d.is_rainy() {
            if w.city.blessed_by.contains(&true) { 6 } else { 5 }
        } else if d.month >= 7 {
            4
        } else if w.city.people >= 300 {
            2
        } else {
            1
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
