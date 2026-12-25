//! Heroes and the beasts they slay. A hero comes when a city has a hall and all
//! that they ask for, lives there, fights raiders, and goes on quests. A beast
//! lies in its lair, and wakes now and then to pull the city down. Only one hero
//! can kill it.
use crate::*;
use serde::{Deserialize, Serialize};

/// The building in which a hero lives.
pub const HALL: &str = "hero_hall";
pub const VIGOUR: i16 = 240;
/// A hero with less than this goes home to be healed.
const FAINT: i16 = VIGOUR / 4;
const BOWSHOT: i32 = 5;
/// How far off a hero and a beast fight. Nobody stands on a beast of that size.
const REACH: i32 = 2;
/// No lair is closer than this to the edge of the map.
const EDGE: i16 = 6;
/// Days from the call until the hero stands at the edge of the map, and in bed.
const ON_THE_WAY: u64 = 12;
const HEALING: u64 = 24;
/// Days before a new beast is hungry, and between its meals.
const FIRST_SLEEP: u64 = 5 * DAYS_PER_MONTH;
const SLEEP: u64 = 4 * DAYS_PER_MONTH;
/// Buildings that a beast pulls down before it sleeps again.
const MEAL: u8 = 2;
/// What a beast gets back in each sleep.
const MENDS: i16 = 120;
const GLORY: i32 = 12;
/// Mood that is lost while a beast is about.
pub(crate) const DREAD: i32 = 8;

/// What a city gains while a hero lives in it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Gift {
    /// Archers and towers hit this many percent harder.
    Aim(i32),
    /// Fields bear this many percent more.
    Harvest(i32),
    /// Fever spreads this many percent more slowly.
    Health(i32),
    /// Taxes bring in this many percent more.
    Rule(i32),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Hero {
    pub id: String,
    pub name: String,
    /// Whose child, or what they are called.
    pub title: String,
    pub text: String,
    /// The beast that only this hero can kill.
    pub slays: String,
    #[serde(default)]
    pub woman: bool,
    /// Shoots from afar.
    #[serde(default)]
    pub bow: bool,
    /// All that the city must have before the hero comes.
    pub wants: Vec<Goal>,
    pub gift: Gift,
    pub gift_text: String,
    /// What they say when somebody stops them in the street.
    pub lines: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Beast {
    pub id: String,
    pub name: String,
    pub text: String,
    pub health: i16,
    /// It has no legs, and hisses.
    #[serde(default)]
    pub crawls: bool,
    /// Its lair is by the water, and not in the wild.
    #[serde(default)]
    pub shore: bool,
}
/// Everybody that stories are told of. Saves know them by number, so new ones
/// may only be added at the end.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Lore {
    pub heroes: Vec<Hero>,
    pub beasts: Vec<Beast>,
}
impl Lore {
    pub fn hero(&self, id: &str) -> Option<usize> {
        self.heroes.iter().position(|h| h.id == id)
    }
    pub fn beast(&self, id: &str) -> Option<usize> {
        self.beasts.iter().position(|b| b.id == id)
    }
    /// The hero who can kill a beast.
    pub fn slayer(&self, beast: usize) -> Option<usize> {
        self.heroes.iter().position(|h| h.slays == self.beasts[beast].id)
    }
    pub(crate) fn problems(&self) -> Vec<String> {
        let mut out = vec![];
        for h in self.heroes.iter().filter(|h| self.beast(&h.slays).is_none()) {
            out.push(format!("hero '{}' slays '{}', which is no beast", h.id, h.slays));
        }
        for (i, b) in self.beasts.iter().enumerate().filter(|b| self.slayer(b.0).is_none()) {
            out.push(format!("nobody can slay beast {i}, '{}'", b.id));
        }
        out
    }
}

/// A beast written into a scenario.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Omen {
    pub beast: String,
    pub year: u32,
    pub month: u8,
    pub text: String,
}
/// An errand that only one hero can do, written into a scenario.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Quest {
    pub id: String,
    pub hero: String,
    pub year: u32,
    pub month: u8,
    pub from: String,
    pub name: String,
    pub text: String,
    /// What is told when it is done.
    pub done: String,
    /// Months that the hero is away.
    pub months: u32,
    /// Loads to take along.
    #[serde(default)]
    pub goods: Vec<(Good, i32)>,
    /// What the hero brings home.
    #[serde(default)]
    pub silver: i32,
    #[serde(default)]
    pub renown: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Whereabouts {
    /// Called, and at the gates on this tick.
    Coming(u64),
    Here,
    /// In bed until this tick.
    Hurt(u64),
    /// On a quest, by its number in the scenario, until this tick.
    Away(u8, u64),
}
/// A hero who has answered the call.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Champion {
    pub hero: u8,
    pub hall: Id,
    pub at: Whereabouts,
}
/// A beast that is alive.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Den {
    pub beast: u8,
    pub walker: Id,
    pub lair: Pos,
}

/// The part of a world that stories are made of.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Legends {
    /// Heroes who may be called to this city.
    pub known: Vec<u8>,
    pub omens: Vec<Omen>,
    pub quests: Vec<Quest>,
    pub champions: Vec<Champion>,
    pub dens: Vec<Den>,
    /// Beasts killed, and quests done, by number.
    pub slain: Vec<u8>,
    pub done: Vec<u8>,
}

impl Legends {
    pub(crate) fn of(lore: &Lore, s: &mut Scenario) -> Legends {
        let known = std::mem::take(&mut s.heroes);
        Legends {
            known: known.iter().filter_map(|h| lore.hero(h)).map(|i| i as u8).collect(),
            omens: std::mem::take(&mut s.omens),
            quests: std::mem::take(&mut s.quests),
            ..Legends::default()
        }
    }
    pub fn champion(&self, hero: usize) -> Option<&Champion> {
        self.champions.iter().find(|c| c.hero as usize == hero)
    }
    fn champion_mut(&mut self, hero: usize) -> Option<&mut Champion> {
        self.champions.iter_mut().find(|c| c.hero as usize == hero)
    }
}

impl Walker {
    /// Heroes and beasts are known by their number in the lore, kept in the name.
    pub fn hero<'a>(&self, defs: &'a Defs) -> Option<&'a Hero> {
        defs.lore.heroes.get(self.name as usize).filter(|_| self.kind == WalkerKind::Hero)
    }
    pub fn beast<'a>(&self, defs: &'a Defs) -> Option<&'a Beast> {
        defs.lore.beasts.get(self.name as usize).filter(|_| self.kind == WalkerKind::Beast)
    }
}

impl World {
    /// Let a beast come to a city whose scenario knows of none.
    pub fn foretell(&mut self, omen: Omen) {
        self.legends.omens.push(omen);
    }
    /// Every beast in turn, one each few years, in an order that the seed decides.
    pub fn let_beasts_loose(&mut self, defs: &Defs, seed: u64) {
        let all = &defs.lore.beasts;
        for i in 0..all.len() {
            let b = &all[(i + seed as usize) % all.len()];
            let (year, month) = (2 + 3 * i as u32, ((3 + 5 * i) % 12) as u8);
            self.foretell(Omen { beast: b.id.clone(), year, month, text: b.text.clone() });
        }
    }
    /// What a hero asks for: name, have, want.
    pub fn hero_wants(&self, defs: &Defs, hero: usize) -> Vec<(String, i64, i64)> {
        let have = |g: &Goal| (g.text.clone(), self.metric(defs, &g.metric, None).unwrap_or(0), g.want);
        defs.lore.heroes[hero].wants.iter().map(have).collect()
    }
    /// A hall on a street, in which nobody lives yet.
    pub fn free_hall(&self, defs: &Defs) -> Option<Id> {
        let empty = |id: Id| self.legends.champions.iter().all(|c| c.hall != id);
        let halls = self.buildings.iter().filter(|(_, b)| defs.b(b.def).kind == Kind::Hall && b.linked);
        halls.map(|h| h.0).find(|id| empty(*id))
    }
    pub fn may_call(&self, defs: &Defs, hero: usize) -> Result<Id, Rejected> {
        if !self.legends.known.contains(&(hero as u8)) || self.legends.champion(hero).is_some() {
            return Err(Rejected::NotAvailable);
        }
        let hall = self.free_hall(defs).ok_or(Rejected::NoHall)?;
        if self.hero_wants(defs, hero).iter().any(|w| w.1 < w.2) {
            return Err(Rejected::HeroAsksMore);
        }
        Ok(hall)
    }
    pub(crate) fn call_hero(&mut self, defs: &Defs, id: &str) -> Result<(), Rejected> {
        let hero = defs.lore.hero(id).ok_or(Rejected::NothingThere)?;
        let hall = self.may_call(defs, hero)?;
        let at = Whereabouts::Coming(self.tick + ON_THE_WAY * TICKS_PER_DAY);
        self.legends.champions.push(Champion { hero: hero as u8, hall, at });
        Ok(())
    }

    /// Whether a quest has been asked for and not yet been done or begun.
    pub fn quest_open(&self, i: usize) -> bool {
        let Some(q) = self.legends.quests.get(i) else { return false };
        let d = self.date();
        let begun = |c: &Champion| matches!(c.at, Whereabouts::Away(n, _) if n as usize == i);
        (d.year, d.month) >= (q.year, q.month)
            && !self.legends.done.contains(&(i as u8))
            && !self.legends.champions.iter().any(begun)
    }
    pub fn may_send(&self, defs: &Defs, i: usize) -> Result<usize, Rejected> {
        if !self.quest_open(i) {
            return Err(Rejected::NothingThere);
        }
        let q = &self.legends.quests[i];
        let hero = defs.lore.hero(&q.hero).ok_or(Rejected::NothingThere)?;
        if self.legends.champion(hero).is_none_or(|c| c.at != Whereabouts::Here) {
            return Err(Rejected::HeroNotHere);
        }
        if q.goods.iter().any(|(g, n)| self.unpromised(defs, *g) < n * LOAD) {
            return Err(Rejected::NotEnoughGoods);
        }
        Ok(hero)
    }
    pub(crate) fn send_hero(&mut self, defs: &Defs, i: usize) -> Result<(), Rejected> {
        let hero = self.may_send(defs, i)?;
        let q = self.legends.quests[i].clone();
        for (g, n) in &q.goods {
            self.take_from_stores(defs, *g, n * LOAD)?;
        }
        let back = self.tick + q.months as u64 * DAYS_PER_MONTH * TICKS_PER_DAY;
        let hall = self.legends.champion(hero).expect("asked above").hall;
        self.legends.champion_mut(hero).expect("asked above").at = Whereabouts::Away(i as u8, back);
        match self.hero_walker(hero) {
            Some(id) => self.redirect(id, Job::Leave),
            None => {
                if let Some(door) = self.buildings.get(hall).and_then(|b| b.door) {
                    self.hero_steps_out(hero, hall, door, Job::Leave);
                }
            }
        }
        Ok(())
    }
    /// The hero in the streets, if they are not indoors.
    pub fn hero_walker(&self, hero: usize) -> Option<Id> {
        self.walkers.iter().find(|(_, w)| w.kind == WalkerKind::Hero && w.name as usize == hero).map(|w| w.0)
    }
    fn hero_steps_out(&mut self, hero: usize, hall: Id, at: Pos, job: Job) {
        let w = self.enter(WalkerKind::Hero, Some(hall), at, job, hero as u16);
        self.walkers.get_mut(w).expect("just entered").health = VIGOUR;
    }

    /// What the heroes who live here, and are here, do for the city.
    pub(crate) fn gifts<'a>(&'a self, defs: &'a Defs) -> impl Iterator<Item = Gift> + 'a {
        let here = |c: &&Champion| matches!(c.at, Whereabouts::Here | Whereabouts::Hurt(_));
        self.legends.champions.iter().filter(here).map(|c| defs.lore.heroes[c.hero as usize].gift)
    }

    /// Once a day: beasts come, heroes arrive, heal, return and take the air.
    pub(crate) fn tell_stories(&mut self, defs: &Defs) {
        self.beasts_come(defs);
        for i in 0..self.legends.quests.len() {
            let (q, d) = (&self.legends.quests[i], self.date());
            if (q.year, q.month, 0) == (d.year, d.month, d.day) {
                let (name, from) = (q.name.clone(), q.from.clone());
                self.event(None, EventKind::QuestAsked { name, from });
            }
        }
        for c in self.legends.champions.clone() {
            let (hero, tick) = (c.hero as usize, self.tick);
            let name = || defs.lore.heroes[hero].name.clone();
            let Some(hall) = self.buildings.get(c.hall) else {
                self.legends.champions.retain(|o| o.hero != c.hero);
                self.event(None, EventKind::HeroLeft { hero: name() });
                continue;
            };
            let (door, at) = (hall.door, hall.at);
            match c.at {
                Whereabouts::Coming(due) if due <= tick => {
                    self.hero_returns(hero, c.hall);
                    self.event(Some(at), EventKind::HeroCame { hero: name() });
                }
                Whereabouts::Away(quest, due) if due <= tick => {
                    self.hero_returns(hero, c.hall);
                    self.legends.done.push(quest);
                    let q = self.legends.quests[quest as usize].clone();
                    self.city.renown += q.renown;
                    self.city.money += q.silver;
                    self.city.book(|l| l.tribute += q.silver);
                    self.event(Some(at), EventKind::QuestDone { text: q.done });
                }
                Whereabouts::Hurt(due) if due <= tick => {
                    self.legends.champion_mut(hero).expect("it is there").at = Whereabouts::Here;
                }
                Whereabouts::Here if self.hero_walker(hero).is_none() => {
                    let Some(door) = door else { continue };
                    if self.prey(defs, hero, door).is_some() {
                        // The way is found on the first step.
                        self.hero_steps_out(hero, c.hall, door, Job::Home);
                    } else if self.day() % 5 == hero as u64 % 5
                        && let Some(to) = self.somewhere_to_go()
                    {
                        self.hero_steps_out(hero, c.hall, door, Job::Stroll { to });
                    }
                }
                _ => {}
            }
        }
    }
    fn hero_returns(&mut self, hero: usize, hall: Id) {
        self.legends.champion_mut(hero).expect("it is there").at = Whereabouts::Here;
        if self.hero_walker(hero).is_none() {
            self.hero_steps_out(hero, hall, self.map.land_entry, Job::Home);
        }
    }
    fn somewhere_to_go(&mut self) -> Option<Pos> {
        let doors: Vec<Pos> = self.buildings.iter().filter(|(_, b)| b.linked).filter_map(|(_, b)| b.door).collect();
        if doors.is_empty() { None } else { Some(doors[self.rng.below(doors.len() as u32) as usize]) }
    }

    fn beasts_come(&mut self, defs: &Defs) {
        let d = self.date();
        for o in self.legends.omens.clone() {
            if (o.year, o.month, 0) != (d.year, d.month, d.day) {
                continue;
            }
            let Some(beast) = defs.lore.beast(&o.beast) else { continue };
            let Some(lair) = self.lair(defs.lore.beasts[beast].shore) else { continue };
            let until = self.tick + FIRST_SLEEP * TICKS_PER_DAY;
            let w = self.enter(WalkerKind::Beast, None, lair, Job::Lie { at: lair, until }, beast as u16);
            let walker = self.walkers.get_mut(w).expect("just entered");
            (walker.health, walker.facing) = (defs.lore.beasts[beast].health, 1);
            self.legends.dens.push(Den { beast: beast as u8, walker: w, lair });
            self.event(Some(lair), EventKind::BeastSeen { text: o.text });
        }
    }
    /// Where a beast lies down: on ground that people reach, near enough to the
    /// town to be feared, and not in it.
    fn lair(&mut self, shore: bool) -> Option<Pos> {
        let land = self.map.flood(self.map.land_entry, true, |p| self.map.is_open(p));
        let town: Vec<(Pos, i16)> = self.buildings.iter().map(|(_, b)| (b.at, b.size)).collect();
        let far = |p: Pos| town.iter().map(|(at, size)| dist_to_rect(p, *at, *size)).min().unwrap_or(14);
        let fits = |p: &Pos| {
            let near = |r: i32, f: &dyn Fn(Pos) -> bool| area(&self.map, *p, 1, r).filter(|q| f(*q)).count();
            let inside = |v: i16, most: i16| v >= EDGE && v < most - EDGE;
            inside(p.x, self.map.w)
                && inside(p.y, self.map.h)
                && land.dist(&self.map, *p).is_some_and(|d| d > 6)
                && near(1, &|q| self.map.is_open(q) && !self.map.is_road(q)) >= if shore { 5 } else { 9 }
                && (near(2, &|q| self.map.is_water(q)) > 0) == shore
        };
        let tiles = (0..self.map.terrain.len()).map(|i| self.map.at(i));
        let mut spots: Vec<(i32, Pos)> = tiles.filter(fits).map(|p| ((far(p) - 14).abs(), p)).collect();
        spots.sort();
        // Any of the best, so that it is not always the first corner.
        let best = spots.iter().take_while(|s| s.0 <= spots[0].0 + 2).count();
        if best == 0 { None } else { Some(spots[self.rng.below(best as u32) as usize].1) }
    }

    /// Whom a hero goes for: raiders close by, their own beast, then raiders anywhere.
    fn prey(&self, defs: &Defs, hero: usize, from: Pos) -> Option<Id> {
        let slays = defs.lore.beast(&defs.lore.heroes[hero].slays);
        let rank = |w: &Walker| match w.kind {
            WalkerKind::Raider => Some(if w.tile.dist(from) <= 6 { 0 } else { 2 }),
            WalkerKind::Beast if Some(w.name as usize) == slays => Some(1),
            _ => None,
        };
        let all = self.walkers.iter().filter(|(_, w)| w.health > 0);
        all.filter_map(|(id, w)| Some((rank(w)?, w.tile.dist(from), id))).min().map(|k| k.2)
    }
    /// What a hero or a beast on a tile does next. `None` leaves them to go on
    /// along their path.
    pub(crate) fn act_story(&mut self, defs: &Defs, w: &mut Walker) -> Option<bool> {
        w.aim = None;
        match w.kind {
            WalkerKind::Hero => self.act_hero(defs, w),
            WalkerKind::Beast => self.act_beast(defs, w),
            WalkerKind::Hunter => self.act_hunter(defs, w),
            _ => None,
        }
    }
    fn act_hero(&mut self, defs: &Defs, w: &mut Walker) -> Option<bool> {
        let hero = w.name as usize;
        let ready = self.legends.champion(hero).is_some_and(|c| c.at == Whereabouts::Here);
        if !ready {
            return None;
        }
        let Some(id) = self.prey(defs, hero, w.tile) else {
            return match w.job {
                Job::Hunt { .. } => Some(self.go(w, Job::Home)),
                // They stand and talk for a while, and go home.
                Job::Stroll { to } if to == w.tile => {
                    w.wait = 3 * TICKS_PER_DAY as u16;
                    Some(self.go(w, Job::Home))
                }
                _ => None,
            };
        };
        let there = self.walkers.get(id)?.tile;
        if there.dist(w.tile) <= if defs.lore.heroes[hero].bow { BOWSHOT } else { REACH } {
            self.strike(defs, w, id, there);
            return Some(true);
        }
        // Keep to the way while it still leads to them.
        let bound = w.path.first().is_some_and(|p| p.dist(there) <= 1);
        if bound && w.job == (Job::Hunt { prey: id }) {
            return None;
        }
        if self.go(w, Job::Hunt { prey: id }) {
            return None;
        }
        // Nobody can get there, for now.
        w.wait = TICKS_PER_DAY as u16;
        Some(self.go(w, Job::Home))
    }
    fn act_beast(&mut self, defs: &Defs, w: &mut Walker) -> Option<bool> {
        let near = |o: &Walker| o.kind == WalkerKind::Hero && o.health > 0 && o.tile.dist(w.tile) <= BOWSHOT;
        let hero = self.walkers.iter().find(|(_, o)| near(o)).map(|(id, o)| (id, o.tile));
        // It minds only the one who can hurt it.
        let hero = hero.filter(|(id, _)| {
            let h = self.walkers.get(*id).and_then(|o| o.hero(defs));
            h.is_some_and(|h| defs.lore.beast(&h.slays) == Some(w.name as usize))
        });
        if let Some((id, there)) = hero {
            if there.dist(w.tile) <= REACH {
                self.strike(defs, w, id, there);
                return Some(true);
            }
            if let Some(p) = self.close_in(w, there) {
                w.path.clear();
                self.face(w, p);
                return Some(true);
            }
        }
        match w.job {
            Job::Lie { at, .. } if at != w.tile => None,
            Job::Lie { at, until: 0 } => {
                w.job = Job::Lie { at, until: self.tick + SLEEP * TICKS_PER_DAY };
                let most = w.beast(defs).map_or(0, |b| b.health);
                w.health = (w.health + MENDS).min(most);
                Some(true)
            }
            Job::Lie { until, .. } if self.tick < until => {
                w.wait = 20;
                Some(true)
            }
            Job::Lie { .. } => Some(self.sniff_out(defs, w, 0)),
            Job::Prowl { target, eaten } => match self.buildings.get(target) {
                Some(b) if dist_to_rect(w.tile, b.at, b.size) <= 1 => Some(self.devour(defs, w, target, eaten)),
                Some(_) if !w.path.is_empty() => None,
                _ => Some(self.sniff_out(defs, w, eaten)),
            },
            _ => Some(self.crawl_back(w)),
        }
    }
    pub(crate) fn crawl_back(&self, w: &mut Walker) -> bool {
        let lair = self.legends.dens.iter().find(|d| d.beast as u16 == w.name).map_or(w.tile, |d| d.lair);
        if !self.go(w, Job::Lie { at: lair, until: 0 }) {
            // Somebody has built in the way: it sleeps where it is.
            w.job = Job::Lie { at: w.tile, until: 0 };
        }
        true
    }
    /// Go for the nearest thing that people have made.
    fn sniff_out(&mut self, defs: &Defs, w: &mut Walker, eaten: u8) -> bool {
        let way = self.map.flood(w.tile, true, |p| self.map.is_open(p));
        let mut kinds = vec![0; defs.buildings.len()];
        self.buildings.iter().for_each(|(_, b)| kinds[b.def as usize] += 1);
        let taste = |b: &Building| match defs.b(b.def).kind {
            Kind::Monument { .. } | Kind::Hall => None,
            Kind::Decor | Kind::Wall => Some(20u16),
            // A city that has lost its only dock may never recover.
            _ if kinds[b.def as usize] == 1 => Some(400),
            _ => Some(0),
        };
        let meal = |(id, b): (Id, &Building)| {
            let beside = ring(b.at, b.size, 1).into_iter().filter_map(|p| Some((way.dist(&self.map, p)?, p)));
            let (d, p) = beside.min()?;
            Some((d + taste(b)?, id, p))
        };
        let Some((_, target, p)) = self.buildings.iter().filter_map(meal).min() else { return self.crawl_back(w) };
        w.job = Job::Prowl { target, eaten };
        w.path = way.path(&self.map, p).unwrap_or_default();
        w.wait = 1;
        true
    }
    fn devour(&mut self, defs: &Defs, w: &mut Walker, target: Id, eaten: u8) -> bool {
        let b = self.buildings.get(target).expect("asked above");
        let at = b.at;
        w.aim = Some(at);
        w.path.clear();
        if w.served == 0 {
            w.served = 1;
            w.wait = 80;
            return true;
        }
        w.served = 0;
        let kind = defs.b(b.def).id.clone();
        self.demolish(defs, target, true);
        self.rebuild(defs);
        let beast = w.beast(defs).map_or(String::new(), |b| b.name.clone());
        self.event(Some(at), EventKind::Ravaged { beast, kind });
        if eaten + 1 >= MEAL { self.crawl_back(w) } else { self.sniff_out(defs, w, eaten + 1) }
    }

    /// A hero or a beast has been struck. True if the blow was dealt with here.
    pub(crate) fn story_wound(&mut self, defs: &Defs, id: Id) -> bool {
        let Some(w) = self.walkers.get(id) else { return true };
        let (kind, health, tile, n) = (w.kind, w.health, w.tile, w.name);
        match kind {
            WalkerKind::Hero => {
                if health < FAINT
                    && let Some(c) = self.legends.champion_mut(n as usize).filter(|c| c.at == Whereabouts::Here)
                {
                    c.at = Whereabouts::Hurt(self.tick + HEALING * TICKS_PER_DAY);
                    self.redirect(id, Job::Home);
                    let hero = defs.lore.heroes[n as usize].name.clone();
                    self.event(Some(tile), EventKind::HeroHurt { hero });
                }
            }
            WalkerKind::Beast if health <= 0 => {
                self.dismiss(defs, id);
                self.legends.dens.retain(|d| d.walker != id);
                self.legends.slain.push(n as u8);
                self.city.renown += GLORY;
                let (b, slayer) = (&defs.lore.beasts[n as usize], defs.lore.slayer(n as usize));
                let hero = slayer.map_or(String::new(), |h| defs.lore.heroes[h].name.clone());
                self.event(Some(tile), EventKind::BeastSlain { beast: b.name.clone(), hero });
            }
            WalkerKind::Beast => {}
            _ => return false,
        }
        true
    }
}
