//! What a button does.
use super::*;

impl Game {
    /// The shelf that a tool lies on. Roads, plots and the like lie on none.
    pub(super) fn shelf_of(&self, t: &Tool) -> Option<Category> {
        match t {
            Tool::Build(k) if k != "house" && k != "great_house" => {
                self.defs.buildings.iter().find(|b| b.id == *k).map(|b| b.category)
            }
            Tool::Avenue => Some(Category::Beauty),
            Tool::Bridge => Some(Category::Storage),
            _ => None,
        }
    }

    pub fn act(&mut self, a: Act) {
        if !matches!(a, Act::Nothing | Act::Do(_) | Act::Minimap) {
            self.cues.push(Cue::Click);
        }
        let asks = matches!(a, Act::Delete(_) | Act::LeaveCity | Act::DeleteMap(_) | Act::LeaveBench | Act::SaveText);
        if !asks {
            self.sure = None;
        }
        // Whatever is not a submenu closes the one that is open. A shelf stays while
        // things are taken from it, but not in the way of a controller, which could
        // not leave it for the land.
        let stays = match &a {
            Act::Nothing | Act::Minimap | Act::Shelf(_) | Act::Views => true,
            // For fingers it would lie over the land where they want to build.
            Act::Tool(t) => {
                !self.pad.snapped && !self.fingers() && self.shelf.is_some() && self.shelf == self.shelf_of(t)
            }
            _ => false,
        };
        // A list closes with the choice, and whatever else is done.
        if !matches!(a, Act::Nothing | Act::List(_) | Act::Back) {
            self.list = None;
        }
        if !stays {
            (self.shelf, self.views) = (None, false);
        }
        if !matches!(a, Act::Nothing | Act::Letter(_) | Act::Erase | Act::Write) {
            self.typing = None;
        }
        // With a thing in hand the controller goes back to the land.
        if matches!(a, Act::Tool(_) | Act::View(_) | Act::Ground(_) | Act::Center(_) | Act::Open(_)) {
            self.pad.zone = Default::default();
        }
        match a {
            Act::Nothing => {}
            Act::List(key) => self.toggle_list(key),
            Act::Place(build) => self.settle_sketch(build),
            Act::Go(s) => {
                self.screen = s;
                if s == Screen::Maps {
                    self.list_maps();
                }
                if s == Screen::Free {
                    self.free.wish.plan.seed = 1 + (self.time * 10.0) as u32 % 9999;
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
                match d {
                    Dialog::Save => self.text = self.fresh_name(),
                    Dialog::Pad => self.pad.from_menu = self.dialog == Some(Dialog::Pause),
                    Dialog::KeepMap => self.text = self.bench.as_ref().map_or(String::new(), |b| b.name.clone()),
                    _ => {}
                }
                self.dialog = Some(d);
                // With a controller or a finger the field waits to be chosen, for writing opens a keyboard.
                if d == Dialog::KeepMap && !self.pad.held && !self.fingers() {
                    self.write_here();
                }
            }
            Act::Back => self.back(),
            Act::Tool(t) => {
                self.sketch = None;
                self.take(t);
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
            Act::View(o) => {
                if o != Overlay::None {
                    self.last_view = o;
                }
                (self.overlay, self.views) = (o, false);
            }
            Act::Speed(s) => self.speed = s,
            Act::Do(c) => {
                self.command(c);
            }
            Act::Center(p) => {
                // The middle of what stands there, not its corner.
                let b = self.world.as_ref().and_then(|w| w.map.building_at(p).and_then(|id| w.buildings.get(id)));
                let to = b.map_or(p, |b| pos(b.at.x + b.size / 2, b.at.y + b.size / 2));
                self.cam = Camera::at(to, self.cam.zoom);
                self.page = None;
            }
            Act::Brief(id) => {
                self.set_course(&id);
                self.brief = id;
                self.dialog = None;
                self.screen = Screen::Briefing;
            }
            Act::Shape(w) => {
                let other = w.plan != self.free.wish.plan;
                self.free.wish = w;
                // Silver and neighbours do not change the land.
                if other || self.free.own.is_none() {
                    self.survey();
                }
            }
            Act::Settle => {
                let Wish { plan, money, lively, beasts } = self.free.wish;
                let made = match &self.free.own {
                    Some((_, map)) => self.pack.free_on(map, plan.seed as u64, money, lively),
                    None => self.pack.free(plan, money, lively),
                };
                match made {
                    Ok(mut w) => {
                        self.voyage = false;
                        if beasts {
                            w.let_beasts_loose(&self.defs, plan.seed as u64);
                        }
                        self.set_level(&mut w);
                        self.enter(w);
                    }
                    Err(e) => self.say(e),
                }
            }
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
            Act::Sort(sort) => self.trade_sort = sort,
            Act::Codex(part) => {
                (self.codex.part, self.codex.open, self.codex.listed) = (part, None, true);
                (self.codex.scene, self.codex.trail) = (None, vec![]);
                self.dialog = Some(Dialog::Codex);
            }
            Act::Read(id) => {
                self.codex.listed &= self.dialog == Some(Dialog::Codex);
                self.codex.trail.clear();
                self.read(&id);
            }
            Act::Follow(id) => {
                self.codex.trail.extend(self.codex.open.take());
                self.read(&id);
            }
            Act::Volume(kind) => self.codex.shelf = Some(kind),
            Act::Ask(id) => self.asking = if self.asking == Some(id) { None } else { Some(id) },
            Act::PadSheet(i) => self.pad.sheet = i,
            Act::UsualKeys(letters) => {
                let mut s = self.profile.settings.clone();
                s.keys.clear();
                if letters {
                    s.look_with_letters();
                }
                self.set(s);
            }
            Act::PlayOn => self.dialog = None,
            Act::Update(e) => self.errand(e),
            Act::Loan(take) => {
                self.dialog = None;
                self.act(Act::Do(Command::Borrow { take }));
            }
            Act::Grant(demand) => {
                self.dialog = None;
                self.act(Act::Do(Command::Send { demand }));
            }
            Act::LeaveCity => self.leave_city(),
            Act::Ground(g) => {
                if let Some(b) = &mut self.bench {
                    b.ground = g;
                }
            }
            Act::Width(w) => {
                if let Some(b) = &mut self.bench {
                    (b.width, b.pour) = (w, false);
                }
            }
            Act::Pour => {
                if let Some(b) = &mut self.bench {
                    b.pour = !b.pour;
                }
            }
            Act::Shores => {
                if let Some(b) = &mut self.bench {
                    b.shores = !b.shores;
                }
            }
            Act::Turn(back) => self.turn(back),
            Act::NewMap(size) => self.blank_map(size),
            Act::EditSketch => {
                let (name, text) = match self.free.own.take() {
                    Some(own) => own,
                    None => (String::new(), data::mapgen::free(self.free.wish.plan)),
                };
                self.edit(&name, &text);
            }
            Act::EditMap(n) => {
                if let Some(text) = self.own_map(&n).map(|m| m.text.clone()) {
                    self.edit(&n, &text);
                }
            }
            Act::PlayMap(n) => {
                if let Some(text) = self.own_map(&n).map(|m| m.text.clone()) {
                    self.choose_own((n, text));
                }
            }
            Act::DeleteMap(n) => self.delete_map(&n),
            Act::PlayBench => self.play_bench(),
            Act::LeaveBench => self.leave_bench(),
            Act::Write => self.write_here(),
            Act::Letter(c) => self.letter(c),
            Act::Erase => self.erase(),
            Act::SaveText => self.save_text(),
            Act::Quit => self.quit = true,
        }
    }

    /// Lay out the chart that a mission is on.
    pub(super) fn set_course(&mut self, scenario: &str) {
        if let Some(c) = self.pack.voyages.of(scenario) {
            self.course = c.id.clone();
        }
    }

    /// Take a tool in hand, or put it away if it is there already.
    pub(super) fn take(&mut self, t: Tool) {
        if !matches!(t, Tool::Muster(_)) {
            self.before = Some(t.clone());
        }
        // The same again puts it down; a controller has B for that.
        let down = self.tool.as_ref() == Some(&t) && !self.pad.snapped;
        self.tool = if down { None } else { Some(t) };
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
        let alerts = s.alerts && !self.profile.settings.alerts;
        self.profile.settings = s;
        self.keep();
        if alerts {
            // So this is how it feels.
            self.shake(Buzz::News);
        }
    }

    /// Back to the chart or the menu. What is not saved is asked about once.
    pub(super) fn leave_city(&mut self) {
        let new = self.world.as_ref().is_some_and(|w| w.tick > self.saved && !w.city.over);
        if new
            && self.dialog == Some(Dialog::Pause)
            && !self.certain("leave", "Not saved. Press again to leave anyway.")
        {
            return;
        }
        self.world = None;
        self.clear_table();
        self.screen = if self.voyage { Screen::Chart } else { Screen::Menu };
    }

    pub(crate) fn back(&mut self) {
        (self.asking, self.typing) = (None, None);
        if self.list.take().is_some() {
            return;
        }
        if self.dialog == Some(Dialog::Codex)
            && let Some(before) = self.codex.back()
        {
            self.codex.scene = None;
            return before.into_iter().for_each(|id| self.read(&id));
        }
        if let Some(d) = self.dialog {
            let inner = matches!(d, Dialog::Save | Dialog::Load | Dialog::Options);
            self.dialog = match d {
                Dialog::Pad if self.pad.from_menu => Some(Dialog::Pause),
                Dialog::Keys | Dialog::Pad => Some(Dialog::Options),
                Dialog::Lost => Some(d),
                _ => (inner && self.on_land()).then_some(Dialog::Pause),
            };
        } else if self.page.is_some() {
            self.page = None;
        } else if self.tool.is_some() || self.shelf.is_some() || self.views {
            (self.tool, self.shelf, self.views, self.ptr.drag) = (None, None, false, None);
        } else if self.selected.is_some() || self.walker.is_some() {
            (self.selected, self.walker) = (None, None);
        } else {
            match self.screen {
                Screen::City | Screen::Atelier => self.dialog = Some(Dialog::Pause),
                Screen::Briefing => {
                    let sailing = self.pack.voyages.of(&self.brief).is_some();
                    self.screen = if sailing { Screen::Chart } else { Screen::Menu };
                }
                Screen::Chart => self.screen = Screen::Voyages,
                Screen::Free if self.free.own.is_some() => self.act(Act::Go(Screen::Maps)),
                Screen::Voyages | Screen::Free | Screen::Maps => self.screen = Screen::Menu,
                Screen::Menu => {}
            }
        }
    }

    /// Give an order to the city, with a sound and an explanation if refused.
    pub fn command(&mut self, c: Command) -> bool {
        let Some(w) = &mut self.world else { return false };
        let cue = match &c {
            Command::Road { .. } | Command::Avenue { .. } | Command::Bridge { .. } | Command::Gatepost { .. } => {
                Cue::Road
            }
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
            Tool::Bridge => Command::Bridge { from, to },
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
}
