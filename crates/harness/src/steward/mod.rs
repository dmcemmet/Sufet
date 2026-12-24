//! A computer player. It sees what a person can see and gives the same orders,
//! so a mission it wins can be won. It plans one town of straight streets, then
//! looks at the city twice a month and mends the most pressing want.
use crate::{Failure, Session};
use sim::*;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

mod ambition;
mod pursuit;

/// What kind of player this is.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Manner {
    /// Does what the goals ask, and takes no risks.
    #[default]
    Careful,
    /// Wants everything: every building, god, venture and war.
    Thorough,
    /// Taxes hard and forgets the watch, the masons and the raiders.
    Careless,
}

/// Tiles between parallel streets: two rows of houses fit between them.
const BLOCK: i16 = 5;
const WIDE: i16 = 19;
const ROWS: i16 = 4;
/// Rows of blocks for a player who wants a great city.
const MANY_ROWS: i16 = 6;

impl Manner {
    pub fn named(name: &str) -> Result<Manner, String> {
        [Manner::Careful, Manner::Thorough, Manner::Careless]
            .into_iter()
            .find(|m| format!("{m:?}").eq_ignore_ascii_case(name))
            .ok_or_else(|| format!("no manner '{name}'"))
    }
}

pub struct Steward {
    /// Top left corner of the street plan.
    pub site: Pos,
    /// Streets, now and later. Nothing is built on them.
    streets: BTreeSet<Pos>,
    /// Land kept for houses.
    homes: BTreeSet<Pos>,
    /// Rows of blocks opened so far, in the order chosen.
    rows: Vec<i16>,
    /// Rows that the plan has room for.
    most: i16,
    /// The day each kind was last built.
    last: BTreeMap<String, u64>,
    pub manner: Manner,
}

struct Look {
    homes: i32,
    empty: i32,
    jobless: i32,
    lacking: Vec<(Need, Pos, bool)>,
}

impl Steward {
    pub fn new(s: &Session) -> Steward {
        Steward::with(s, Manner::Careful)
    }
    pub fn with(s: &Session, manner: Manner) -> Steward {
        let most = if manner == Manner::Thorough { MANY_ROWS } else { ROWS };
        // Where a town stands, plan as those did who built it, and go on from there.
        let bare = data::map(&s.world.scenario.id).ok().filter(|_| !s.world.buildings.is_empty());
        let m = bare.as_ref().unwrap_or(&s.world.map);
        let reach = m.flood(m.land_entry, false, |p| m.is_open(p));
        let ok = |p: Pos| m.inside(p) && !m.is_road(p) && reach.dist(m, p).is_some();
        let sea = m.sea();
        let beach: Vec<Pos> = (0..m.terrain.len())
            .map(|i| m.at(i))
            .filter(|p| ok(*p) && ring(*p, 1, 1).iter().any(|q| m.is_sailable(*q) && sea.dist(m, *q).is_some()))
            .collect();
        let mut best = (i32::MIN, pos(0, 0));
        for y in 1..m.h - most * BLOCK - 1 {
            for x in 1..m.w - WIDE - 1 {
                let (mut good, mut damp) = (0, 0);
                for p in rect(x, y, WIDE, most * BLOCK + 1) {
                    good += ok(p) as i32;
                }
                // House rows that a well could serve.
                let wet = |p: Pos| area(m, p, 1, 3).any(|q| m.groundwater[m.i(q)] && ok(q));
                if good * 100 >= WIDE as i32 * (most * BLOCK + 1) as i32 * 70 {
                    damp = rect(0, 0, 5, most * BLOCK / 4)
                        .filter(|i| wet(pos(x + 1 + i.x * 4, y + 2 + i.y * 4)))
                        .count() as i32;
                }
                let share = good * 100 / (WIDE as i32 * (most * BLOCK + 1) as i32);
                let mid = pos(x + WIDE / 2, y + most * BLOCK / 2);
                let shore = beach.iter().step_by(3).map(|p| p.dist(mid)).min().unwrap_or(99);
                // Near the water, but with room on the shore for the quays.
                let score = share * 3 - (shore - 16).abs() * 2 + damp * 5;
                if score > best.0 {
                    best = (score, pos(x, y));
                }
            }
        }
        let site = best.1;
        let mut streets = BTreeSet::new();
        for r in 0..=most {
            streets.extend((0..WIDE).map(|i| pos(site.x + i, site.y + r * BLOCK)));
        }
        for c in [0, WIDE / 2, WIDE - 1] {
            streets.extend((0..=most * BLOCK).map(|i| pos(site.x + c, site.y + i)));
        }
        let homes = rect(site.x, site.y, WIDE, most * BLOCK + 1).filter(|p| !streets.contains(p)).collect();
        let laid = |r: &i16| {
            let row = |y: i16| (0..WIDE).filter(|i| s.world.map.is_road(pos(site.x + i, y))).count();
            bare.is_some() && row(site.y + r * BLOCK).min(row(site.y + (r + 1) * BLOCK)) > WIDE as usize / 2
        };
        let rows = (0..most).filter(laid).collect();
        Steward { site, streets, homes, rows, last: BTreeMap::new(), most, manner }
    }

    fn middle(&self) -> Pos {
        pos(self.site.x + WIDE / 2, self.site.y + BLOCK * self.most / 2)
    }

    /// Play until the goals are met or the time is up. True if they were met.
    pub fn play(&mut self, s: &mut Session, years: u64) -> Result<bool, Failure> {
        for _ in 0..years * DAYS_PER_YEAR {
            self.day(s)?;
            if s.world.city.won {
                return Ok(true);
            }
            if s.world.city.over {
                return Ok(false);
            }
        }
        Ok(false)
    }

    /// One day: a look at the city every eighth, and at its enemies always.
    pub fn day(&mut self, s: &mut Session) -> Result<(), Failure> {
        if s.world.day().is_multiple_of(8) {
            self.think(s);
        }
        if self.manner == Manner::Thorough || Self::must_fight(s) {
            self.guard(s);
        }
        s.run(TICKS_PER_DAY)
    }

    /// Whether the goals say that raids must be beaten off, not paid off.
    fn for_glory(s: &Session) -> bool {
        s.world.scenario.goals.iter().any(|g| matches!(g.metric.as_str(), "raids_met" | "vassals"))
    }
    /// Whether the city needs soldiers: for that, or because some raiders take no
    /// silver, or more than a town can spare.
    fn must_fight(s: &Session) -> bool {
        Self::for_glory(s) || s.world.scenario.raids.iter().any(|r| r.ransom == 0 || r.ransom >= 1500)
    }
    /// Whether an army is on its way that we could not face yet. Everything that
    /// can wait does then.
    fn arming(s: &Session) -> bool {
        let day = s.world.day();
        let near = |r: &&Raid| {
            let due = (r.year as u64 - 1) * DAYS_PER_YEAR + (r.month as u64 - 1) * DAYS_PER_MONTH;
            r.ransom == 0 && day < due + DAYS_PER_MONTH && due < day + DAYS_PER_YEAR * 3 / 2
        };
        let foes = s.world.scenario.raids.iter().filter(near).map(|r| r.men).max().unwrap_or(0);
        let men: i32 = s.world.city.companies.iter().filter(|c| c.guests.is_none()).map(|c| c.men).sum();
        men < foes * 3 / 2
    }
    /// A rich city does not wait for idle hands before it builds, as long as there
    /// are not far too many posts already.
    fn rich(s: &Session) -> bool {
        let c = &s.world.city;
        c.money > 5000 && c.jobs * 4 < c.workforce * 5
    }
    /// Whether nothing is left to do but to fill the treasury.
    fn saving(s: &Session) -> bool {
        let goals = &s.world.scenario.goals;
        let mut left = s.world.progress(&s.defs).into_iter().zip(goals).filter(|((_, have, want), _)| have < want);
        left.next().is_some_and(|(_, g)| g.metric == "money") && left.next().is_none()
    }

    /// Whether some nation must be made to bow.
    fn conquers(s: &Session) -> bool {
        s.world.scenario.goals.iter().any(|g| g.metric == "vassals")
    }
    fn give(&self, s: &mut Session, c: Command) -> bool {
        s.command(c).is_ok()
    }
    fn count(&self, s: &Session, kind: &str) -> i32 {
        s.world.metric(&s.defs, &format!("count.{kind}"), None).unwrap_or(0) as i32
    }
    /// A building of this game that the scenario allows.
    fn known(s: &Session, kind: &str) -> Option<BuildingDef> {
        s.world.may_build(kind).then(|| s.defs.find(kind).map(|i| s.defs.buildings[i].clone())).flatten()
    }
    fn waited(&self, s: &Session, kind: &str, days: u64) -> bool {
        self.last.get(kind).is_none_or(|d| s.world.day() >= d + days)
    }

    fn think(&mut self, s: &mut Session) {
        if self.rows.is_empty() {
            self.open_row(s);
        }
        self.repair_streets(s);
        self.govern(s);
        if self.manner != Manner::Careless {
            self.sort_stores(s);
            self.defend(s);
        }
        let look = self.look(s);
        if self.manner == Manner::Thorough {
            self.manage(s);
        } else if self.manner == Manner::Careful {
            // Those whose catch or jars no store has room for are hands to spare.
            self.throttle(s);
        }
        // Keep something back for wages and mishaps.
        let purse = s.world.city.money;
        if purse < 150 {
            return;
        }
        if self.safety(s, &look) || self.water(s, &look) || self.food(s, &look) {
            return;
        }
        let careful = self.manner == Manner::Careful;
        // An army first, if there are already hands enough to feed it.
        let earns = s.world.city.this_year.exports + s.world.city.last_year.exports > 1000;
        let arming = careful && Self::arming(s) && s.world.city.people > 350 && earns;
        if arming && purse > 400 && self.realm(s) {
            return;
        }
        let saving = careful && (Self::saving(s) || arming && purse < 2500);
        if purse > 400 {
            // Books in the red call for something to sell, not for more homes.
            let _ = Self::losing(s) && self.trade(s)
                || self.sells(s) && self.pursue(s)
                || !saving && self.grow(s, &look)
                || self.trade(s)
                || !saving && (self.realm(s) || self.pursue(s) || self.wants(s, &look));
        }
        // Gardens come after workshops for a player with great plans.
        if purse > if self.manner == Manner::Thorough { 4000 } else { 900 } && !Self::losing(s) && !saving {
            self.adorn(s, &look);
        }
        if self.manner == Manner::Thorough {
            self.aspire(s, &look);
        }
    }

    fn look(&self, s: &Session) -> Look {
        let w = &s.world;
        let mut l = Look { homes: 0, empty: 0, jobless: w.jobless_percent(), lacking: vec![] };
        for (_, b) in w.buildings.iter() {
            let Some(h) = &b.house else { continue };
            l.homes += 1;
            if h.people == 0 {
                l.empty += 1;
                continue;
            }
            for n in w.lacks(&s.defs, b, h.tier as usize) {
                l.lacking.push((n, b.at, true));
            }
            if let Some(next) = s.defs.next_tier(h.tier) {
                for n in w.lacks(&s.defs, b, next as usize) {
                    l.lacking.push((n, b.at, false));
                }
            }
        }
        l
    }

    // Streets

    fn open_row(&mut self, s: &mut Session) -> bool {
        let m = &s.world.map;
        let free = |r: &i16| {
            rect(self.site.x, self.site.y + r * BLOCK, WIDE, BLOCK + 1)
                .filter(|p| m.is_open(*p) && m.building_at(*p).is_none())
                .count()
        };
        let next = |r: &i16| self.rows.is_empty() || self.rows.iter().any(|o| (o - r).abs() == 1);
        let Some(r) = (0..self.most).filter(|r| !self.rows.contains(r) && next(r)).max_by_key(free) else {
            return false;
        };
        self.rows.push(r);
        self.repair_streets(s);
        true
    }
    /// Lay every street tile of the open rows that is missing.
    fn repair_streets(&self, s: &mut Session) {
        for r in &self.rows {
            let span = rect(self.site.x, self.site.y + r * BLOCK, WIDE, BLOCK + 1);
            for p in span.filter(|p| self.streets.contains(p)) {
                if !s.world.map.is_road(p) && s.world.map.is_open(p) && s.world.map.building_at(p).is_none() {
                    self.give(s, Command::Road { from: p, to: p });
                }
            }
        }
    }

    // Placing

    /// Steps from the town's streets to each tile that a new road could cross.
    fn distances(&self, s: &Session) -> (Vec<u16>, Vec<u16>) {
        let m = &s.world.map;
        let mut dist = vec![u16::MAX; m.terrain.len()];
        let mut back = vec![u16::MAX; m.terrain.len()];
        let mut q = VecDeque::new();
        // The first row opened is the town; the old coast road may cross a later one.
        let town = self.rows.first().map(|r| pos(self.site.x, self.site.y + r * BLOCK));
        let start = town.filter(|p| m.is_road(*p)).or_else(|| self.streets.iter().find(|p| m.is_road(**p)).copied());
        if let Some(start) = start {
            let net = m.road_flood(start);
            for i in 0..m.terrain.len() {
                if net.dist(m, m.at(i)).is_some() {
                    dist[i] = 0;
                    q.push_back(m.at(i));
                }
            }
        }
        while let Some(p) = q.pop_front() {
            for d in DIRS4 {
                let n = p.step(d);
                if !m.inside(n) || dist[m.i(n)] != u16::MAX {
                    continue;
                }
                let i = m.i(n);
                let free = m.building[i].is_none() && !m.terrain[i].is_water() && m.terrain[i] != Terrain::Rock;
                if free && !self.homes.contains(&n) {
                    dist[i] = dist[m.i(p)] + 1;
                    back[i] = m.i(p) as u16;
                    q.push_back(n);
                }
            }
        }
        (dist, back)
    }

    /// Build near a place, and join it to the streets.
    fn build(&mut self, s: &mut Session, kind: &str, near: Pos, apart: i32) -> bool {
        let Some(d) = Self::known(s, kind) else { return false };
        if self.manner == Manner::Thorough && !self.hands(s, &d) {
            return false;
        }
        let (dist, back) = self.distances(s);
        let m = &s.world.map;
        // Small things that need no road may stand among the houses.
        let small = d.size == 1 && d.workers == 0;
        let mid = self.middle();
        let sea = matches!(d.kind, Kind::Dock | Kind::Shipyard { .. }).then(|| m.sea());
        let mut best: Option<(i32, Pos, Option<Pos>)> = None;
        for i in 0..m.terrain.len() {
            let at = m.at(i);
            if d.elite && footprint(at, d.size).filter(|p| m.inside(*p)).all(|p| s.world.desire[m.i(p)] < 6) {
                continue;
            }
            if s.world.can_place(&d, at).is_err() || footprint(at, d.size).any(|p| self.streets.contains(&p)) {
                continue;
            }
            // A quay is worth more the sooner ships reach it from the open sea.
            let mut sail = 0;
            if let Some(sea) = &sea {
                match ring(at, d.size, 1).into_iter().filter_map(|p| sea.dist(m, p)).min() {
                    Some(n) => sail = n as i32 / 4,
                    None => continue,
                }
            }
            let inside = footprint(at, d.size).filter(|p| self.homes.contains(p)).count() as i32;
            if inside > 0 && !small {
                continue;
            }
            let door = ring(at, d.size, 1)
                .into_iter()
                .filter(|p| m.inside(*p) && dist[m.i(*p)] != u16::MAX)
                .min_by_key(|p| dist[m.i(*p)]);
            let far = match (small, door) {
                (true, _) => 0,
                (false, Some(p)) => dist[m.i(p)] as i32,
                _ => continue,
            };
            if s.world.city.money < d.cost + far * s.defs.rules.road_cost + 60 {
                continue;
            }
            let keep_off = (apart - dist_to_rect(at, pos(self.site.x, self.site.y), 1).min(at.dist(mid) - 10)).max(0);
            // Players, priests and sellers do not pass the gateposts, so theirs
            // must be a door on the town's own streets.
            let calls = matches!(d.sector, Some(Sector::Services)) || matches!(d.kind, Kind::Fountain { .. });
            let shut_out = calls && door.is_none_or(|p| !self.streets.contains(&p));
            // Clay that is built over cannot be dug.
            let wasted = d.site != Site::Clay && footprint(at, d.size).any(|p| m.is_clay(m.i(p)));
            let score = at.dist(near) * 2
                + far * 2
                + inside * 6
                + keep_off * 6
                + shut_out as i32 * 80
                + wasted as i32 * 16
                + sail;
            if best.is_none_or(|b| score < b.0) {
                best = Some((score, at, door));
            }
        }
        let Some((_, at, door)) = best else { return false };
        if !small && let Some(mut p) = door {
            let mut path = vec![];
            while dist[s.world.map.i(p)] > 0 {
                path.push(p);
                p = s.world.map.at(back[s.world.map.i(p)] as usize);
            }
            let long = path.len();
            for p in path.iter().rev() {
                self.give(s, Command::Road { from: *p, to: *p });
            }
            // Keep the town's patrols from wandering off down a country lane.
            if long > 7 {
                self.give(s, Command::Gatepost { at: path[long - 1] });
            }
        }
        let ok = self.give(s, Command::Build { kind: kind.into(), at });
        if ok {
            self.last.insert(kind.into(), s.world.day());
        }
        ok
    }

    // What the city needs, most pressing first

    fn safety(&mut self, s: &mut Session, _: &Look) -> bool {
        if self.manner == Manner::Careless {
            return false;
        }
        for (kind, of) in [("watchpost", true), ("mason", false)] {
            if self.count(s, "house") >= 6 && self.count(s, kind) == 0 {
                return self.build(s, kind, self.middle(), 0);
            }
            // A meter that keeps rising is out of the patrols' way.
            let worst =
                s.world.buildings.iter().map(|(_, b)| (if of { b.fire } else { b.damage }, b.at)).max_by_key(|b| b.0);
            if let Some((level, at)) = worst
                && level > 550
                && self.waited(s, kind, 40)
                // Some places no patrol reaches, however many there are.
                && self.count(s, kind) <= s.world.buildings.iter().count() as i32 / 16
                && self.build(s, kind, at, 0)
            {
                return true;
            }
        }
        false
    }

    /// The place with most of these around it.
    fn crowd(places: &[Pos], reach: i32) -> Option<Pos> {
        places.iter().copied().max_by_key(|p| places.iter().filter(|q| q.dist(*p) <= reach).count())
    }

    fn water(&mut self, s: &mut Session, l: &Look) -> bool {
        let dry: Vec<Pos> = l.lacking.iter().filter(|n| n.0 == Need::Water).map(|n| n.1).collect();
        let Some(at) = Self::crowd(&dry, 4) else { return false };
        // The well has to stand within its reach of the thirsty.
        let w = &s.world;
        let Some(def) = &Self::known(s, "well") else { return false };
        let spot = area(&w.map, at, 2, 4).find(|p| w.can_place(def, *p).is_ok() && !self.streets.contains(p));
        if let Some(p) = spot {
            return self.give(s, Command::Build { kind: "well".into(), at: p });
        }
        self.sweet(s, at)
    }
    fn sweet(&mut self, s: &mut Session, near: Pos) -> bool {
        let people = s.world.city.people;
        let store: i32 = s.world.buildings.iter().map(|(_, b)| b.water).sum();
        let cisterns = self.count(s, "cistern");
        // A cistern waters about 280 people from one winter to the next.
        if cisterns * 260 < people.max(1) && s.world.city.money > 300 && self.waited(s, "cistern", 24) {
            return self.build(s, "cistern", near, 0);
        }
        // A fountain that no cistern feeds needs one, not another fountain.
        let dry = |b: &&Building| match s.defs.b(b.def).kind {
            Kind::Fountain { reach, .. } => s.world.cistern_for(&s.defs, b.at, 1, reach).is_none(),
            _ => false,
        };
        let unfed = s.world.buildings.iter().map(|(_, b)| b).find(dry).map(|b| b.at);
        if let Some(at) = unfed {
            return self.waited(s, "cistern", 48) && self.build(s, "cistern", at, 0);
        }
        if cisterns > 0 && self.count(s, "fountain") * 250 < people && self.waited(s, "fountain", 60) {
            return self.build(s, "fountain", near, 0);
        }
        if store < people * 3 && s.world.date().month == 3 && self.waited(s, "cistern", 100) {
            return self.build(s, "cistern", near, 0);
        }
        false
    }

    fn food(&mut self, s: &mut Session, l: &Look) -> bool {
        let people = s.world.city.people;
        if people < 40 {
            return false;
        }
        let eaten = people * s.defs.rules.food_use + 300;
        let made = self.count(s, "fishing_quay") * 900
            + self.count(s, "barley_farm") * 1000
            + self.count(s, "goat_fold") * 700;
        let hungry = l.lacking.iter().filter(|n| n.0 == Need::Food).count() as i32;
        if made == 0 || self.count(s, "granary") == 0 {
            return if made == 0 { self.farm(s) } else { self.build(s, "granary", self.middle(), 0) };
        }
        if self.count(s, "bazaar") == 0 {
            return self.build(s, "bazaar", self.middle(), 0);
        }
        if made * 100 < eaten * 125 && self.waited(s, "farm", 12) {
            return self.farm(s);
        }
        let stored: i32 = Good::ALL.iter().filter(|g| g.is_food()).map(|g| s.world.stored(&s.defs, *g)).sum();
        if self.count(s, "granary") * 300 < people
            && stored > self.count(s, "granary") * 2100
            && self.waited(s, "granary", 60)
        {
            return self.build(s, "granary", self.middle(), 0);
        }
        // Food in store and hungry houses: too few sellers.
        if stored > 300 && hungry * 5 > l.homes && self.waited(s, "bazaar", 60) {
            let at = l.lacking.iter().find(|n| n.0 == Need::Food).unwrap().1;
            return self.build(s, "bazaar", at, 0);
        }
        false
    }
    /// Whichever source of food there is least of.
    fn farm(&mut self, s: &mut Session) -> bool {
        self.last.insert("farm".into(), s.world.day());
        let mut kinds = ["fishing_quay", "barley_farm", "goat_fold"];
        kinds.sort_by_key(|k| (self.count(s, k) - (*k == "fishing_quay") as i32, *k == "barley_farm"));
        kinds.into_iter().any(|k| self.build(s, k, self.middle(), 14))
    }

    fn grow(&mut self, s: &mut Session, l: &Look) -> bool {
        let c = &s.world.city;
        let want = s.world.scenario.goals.iter().find(|g| g.metric == "people").map_or(800, |g| g.want as i32);
        let want = if self.manner == Manner::Thorough { want.max(1500) } else { want };
        // Work without hands calls for people beyond the goal.
        let short = c.jobs > c.workforce;
        if l.empty >= 3 || c.mood < 0 || (l.jobless > 18 && c.people > 150) || (c.people > want * 5 / 4 && !short) {
            return false;
        }
        // Do not outrun the food.
        if c.people > 150 && l.lacking.iter().filter(|n| n.0 == Need::Food && n.2).count() > 4 {
            return false;
        }
        for r in self.rows.clone() {
            for x in 0..WIDE {
                for y in [1, 3] {
                    let at = pos(self.site.x + x, self.site.y + r * BLOCK + y);
                    // Two columns of four houses on each side of the middle street.
                    let col = if x > WIDE / 2 { x - WIDE / 2 } else { x };
                    // One plot in eight stays green, for wells, shrines and gardens.
                    let green = col == 3 && y == 3;
                    if col % 2 == 1 && !green && footprint(at, 2).all(|p| self.homes.contains(&p)) {
                        let kind = s.defs.find("house").unwrap();
                        if s.world.can_place(&s.defs.buildings[kind], at).is_ok()
                            && self.give(s, Command::Build { kind: "house".into(), at })
                        {
                            return true;
                        }
                    }
                }
            }
        }
        self.open_row(s)
    }

    /// Whether silver runs out faster than it comes in.
    fn losing(s: &Session) -> bool {
        let c = &s.world.city;
        let spare = c.last_year.net() + c.last_year.building;
        s.world.day() > DAYS_PER_YEAR && spare < 0 && c.money < 4000
    }
    /// The newest clay pit, on a map where clay lies in patches.
    fn pit(&self, s: &Session) -> Option<Pos> {
        let pits = s.world.buildings.iter().map(|b| b.1).filter(|b| s.defs.b(b.def).id == "clay_pit");
        pits.max_by_key(|b| b.built).filter(|_| s.world.map.has_clay).map(|b| b.at)
    }
    /// Work and silver.
    fn trade(&mut self, s: &mut Session) -> bool {
        let people = s.world.city.people;
        let idle = s.world.jobless_percent();
        let has = |g: &str| s.world.may_build(g);
        if people >= 110 && has("clay_pit") {
            // Where clay lies in patches, find it first and put the works round it.
            let patches = s.world.map.has_clay;
            let first = if patches { ["clay_pit", "storehouse"] } else { ["storehouse", "clay_pit"] };
            for k in first.into_iter().chain(["potter", "counting_house", "dock"]) {
                if self.count(s, k) == 0 {
                    let (near, apart) = match k {
                        "storehouse" | "potter" if patches => (self.pit(s).unwrap_or(self.middle()), 15),
                        "counting_house" => (self.middle(), 0),
                        _ => (self.middle(), 15),
                    };
                    return self.build(s, k, near, apart);
                }
            }
        } else if people >= 110 && has("counting_house") && self.count(s, "counting_house") == 0 {
            return self.build(s, "counting_house", self.middle(), 0);
        }
        // Somebody has to come for the jars. Tyre asks nothing; the others want a gift first.
        let open = s.world.city.routes.iter().filter(|r| r.open).count() as i64;
        let asked = s.world.scenario.goals.iter().find(|g| g.metric == "routes").map_or(1, |g| g.want.max(1));
        // A route is no use if nobody at its end wants our wares, and one market is
        // not enough to live on, unless it is as large as the mother city's.
        let wares = |i: &usize| {
            let ours = s.defs.partners[*i].buys.iter().filter(|o| matches!(o.good, Good::Pottery | Good::Oil));
            ours.map(|o| o.loads).sum::<i32>()
        };
        let markets: Vec<i32> = (0..s.defs.partners.len())
            .filter(|i| s.world.city.routes[*i].open && s.world.knows(&s.defs, *i) && s.world.trades(*i))
            .map(|i| wares(&i))
            .filter(|n| *n > 0)
            .collect();
        let great = markets.iter().any(|n| *n >= 50);
        // Wares that pile up have too few buyers.
        let piled = [Good::Pottery, Good::Oil].iter().map(|g| s.world.stored(&s.defs, *g)).sum::<i32>() > 2500;
        let (money, more) = (s.world.city.money, if great && !piled { 4500 } else { 1300 });
        let short = markets.is_empty() && money > 800 || money > more && markets.len() < if piled { 5 } else { 3 };
        if (short || open < asked && money > 1300) && self.count(s, "dock") > 0 {
            let buys = |i: &usize| {
                let p = &s.defs.partners[*i];
                let at_peace = s.world.relation(*i).stance != Stance::Rival;
                s.world.knows(&s.defs, *i)
                    && at_peace
                    && !s.world.city.routes[*i].open
                    && p.buys.iter().any(|o| matches!(o.good, Good::Pottery | Good::Oil))
            };
            let pick = (0..s.defs.partners.len()).filter(buys).min_by_key(|i| s.defs.partners[*i].cost);
            if let Some(i) = pick {
                let partner = s.defs.partners[i].id.clone();
                self.give(s, Command::Route { partner });
            }
        }
        // Room in the stores comes before anything that would fill them.
        let (mut held, mut room) = (0, 0);
        for (_, b) in s.world.buildings.iter() {
            if let Kind::Store { food: false, capacity } = s.defs.b(b.def).kind {
                held += b.stock.iter().sum::<i32>();
                room += capacity;
            }
        }
        if held * 100 > room * 75 && room > 0 && self.waited(s, "storehouse", 40) {
            return self.build(s, "storehouse", self.middle(), 15);
        }
        let losing = Self::losing(s) && idle > 2;
        if (idle < 10 && !losing) || people < 150 || !self.waited(s, "work", 16) {
            return false;
        }
        let near = s
            .world
            .buildings
            .iter()
            .find(|(_, b)| s.defs.b(b.def).id == "storehouse")
            .map_or(self.middle(), |b| b.1.at);
        let n = |k: &str| self.count(s, k);
        let (pits, potters, groves, presses) = (n("clay_pit"), n("potter"), n("olive_grove"), n("oil_press"));
        // More kilns than the markets abroad can empty are no use.
        if self.manner == Manner::Thorough && potters + presses >= 4 + people / 140 {
            return false;
        }
        let oil = s.world.scenario.goals.iter().any(|g| g.metric.contains("oil")) || people > 300;
        let pick = if n("storehouse") * 6 < potters + presses + groves + pits {
            "storehouse"
        } else if potters < 2 && potters < pits * 2 {
            "potter"
        } else if oil && groves * 2 <= presses {
            "olive_grove"
        } else if oil && presses < 3 {
            "oil_press"
        } else if potters < pits * 2 {
            "potter"
        } else {
            "clay_pit"
        };
        let ok = self.build(s, pick, near, 15);
        if ok {
            self.last.insert("work".into(), s.world.day());
        }
        ok
    }

    /// Keep clay and olives from filling the stores, or there is no room left for
    /// the pots and the oil that are made of them.
    fn sort_stores(&self, s: &mut Session) {
        let mut orders = vec![];
        for (_, b) in s.world.buildings.iter() {
            let Kind::Store { food: false, capacity } = s.defs.b(b.def).kind else { continue };
            for good in [Good::Clay, Good::Olives] {
                let (held, now) = (b.stock[good.i()], b.orders[good.i()]);
                let order = match now {
                    Order::Accept if held * 4 > capacity => Order::Refuse,
                    Order::Refuse if held * 8 < capacity => Order::Accept,
                    _ => continue,
                };
                orders.push(Command::Order { at: b.at, good, order });
            }
        }
        for o in orders {
            self.give(s, o);
        }
    }

    /// Mines, the mint and great works, when the goals call for them.
    fn realm(&mut self, s: &mut Session) -> bool {
        let goal = |m: &str| s.world.scenario.goals.iter().any(|g| g.metric == m);
        let work = s.world.scenario.goals.iter().find_map(|g| g.metric.strip_prefix("done.")).map(String::from);
        let (copper, mint) = (goal("exported.copper"), goal("minted"));
        let people = s.world.city.people;
        let has = |s: &Session, k: &str| s.world.buildings.iter().any(|(_, b)| s.defs.b(b.def).id == k);
        // A rich city does not wait for idle hands: the works come first in its list.
        let rich = s.world.city.money > 6000 && Self::rich(s);
        let far = |t: &mut Steward, s: &mut Session, k: &str, n: i32| {
            (rich || s.world.jobless_percent() > 4)
                && t.count(s, k) < n
                && t.waited(s, k, 24)
                && t.build(s, k, t.middle(), 6)
        };
        // The king's fleet wants timber too.
        let timber = work.is_some() || s.world.scenario.demands.iter().any(|d| d.good == Good::Cedar);
        if timber && people > 150 && s.world.may_build("woodcutters") && far(self, s, "woodcutters", 2) {
            return true;
        }
        if people < 220 || !has(s, "dock") {
            return false;
        }
        // A second quay once the first is never empty.
        if (mint || work.is_some()) && people > 450 && s.world.city.money > 3000 && self.count(s, "dock") < 2 {
            return self.build(s, "dock", self.middle(), 10);
        }
        if Self::must_fight(s) && s.world.city.money > if Self::arming(s) { 500 } else { 1200 } {
            let gate = self.gate(s);
            // Two companies hold a landing; to march out takes four.
            // A hall trains one man at a time, so a great host needs a second.
            let host = s.world.scenario.raids.iter().any(|r| r.men > 24 && r.ransom == 0);
            let halls = if (Self::conquers(s) || host) && people > 600 { 2 } else { 1 };
            if self.count(s, "barracks") < halls {
                return self.build(s, "barracks", gate, 8);
            }
            self.obtain(s, Good::Weapons, 1200);
            let towers = s.world.scenario.raids.iter().map(|r| r.men / 9).max().unwrap_or(2).clamp(2, 4);
            if self.count(s, "tower") < towers && self.waited(s, "tower", 60) && self.build(s, "tower", gate, 0) {
                return true;
            }
        }
        if copper {
            self.market_for(s, Good::Copper);
            self.deal(s, Good::Copper, Trade::Export, 0);
            if far(self, s, "copper_mine", 2) {
                return true;
            }
        }
        if mint && people > 300 && s.world.city.money > 1700 {
            self.obtain(s, Good::SilverOre, 800);
            if !has(s, "mint") {
                return s.world.jobless_percent() > 4 && self.build(s, "mint", self.middle(), 10);
            }
        }
        if let Some(work) = work.filter(|_| people > 350) {
            let def = &s.defs.buildings[s.defs.find(&work).expect("goals name buildings")];
            let Kind::Monument { stages, .. } = &def.kind else { return false };
            let needs: Vec<(Good, i32)> = stages.iter().flat_map(|x| x.needs.clone()).collect();
            if !has(s, &work) {
                return (s.world.city.money > 3500 || s.world.jobless_percent() > 8)
                    && s.world.city.money > def.cost + 600
                    && self.build(s, &work, self.middle(), 4);
            }
            // The great work comes early while there is silver, and last when there is not.
            let rank = s.world.city.priorities.iter().position(|p| *p == Sector::Works).unwrap_or(3);
            let last = s.world.city.priorities.len() - 1;
            if rank > 3 && s.world.city.money > 2500 {
                self.give(s, Command::Priority { sector: Sector::Works, rank: 3 });
            } else if rank < last && s.world.city.money < 900 {
                self.give(s, Command::Priority { sector: Sector::Works, rank: last });
            }
            if needs.iter().any(|n| n.0 == Good::Stone) && far(self, s, "quarry", 2) {
                return true;
            }
            for g in [Good::Bronze, Good::Cloth] {
                let n: i32 = needs.iter().filter(|n| n.0 == g).map(|n| n.1).sum();
                if n > 0 && s.world.city.money > 1500 && self.provide(s, g, n + LOAD) {
                    return true;
                }
            }
        }
        false
    }
    pub(super) fn deal(&self, s: &mut Session, good: Good, mode: Trade, level: i32) {
        let c = &s.world.city;
        if c.trade[good.i()] != mode || c.level[good.i()] != level {
            self.give(s, Command::Trade { good, mode, level });
        }
    }
    /// Buy a good abroad, opening the cheapest route to somebody who sells it.
    fn obtain(&self, s: &mut Session, good: Good, level: i32) {
        if s.world.offers(&s.defs, good, false, None).is_empty() {
            let sells =
                |i: &usize| s.world.knows(&s.defs, *i) && s.defs.partners[*i].sells.iter().any(|o| o.good == good);
            let pick = (0..s.defs.partners.len()).filter(sells).min_by_key(|i| s.defs.partners[*i].cost);
            if let Some(i) = pick {
                let partner = s.defs.partners[i].id.clone();
                self.give(s, Command::Route { partner });
            }
        }
        self.deal(s, good, Trade::Import, level);
    }
    /// Pay overlords and raiders while there is silver, for a town of traders has
    /// no soldiers. Send gifts where a trading partner grows cold, and what
    /// nations ask for if it can be spared.
    fn defend(&mut self, s: &mut Session) {
        for i in 0..s.defs.partners.len() {
            let (k, nation) = (s.world.relation(i).clone(), s.defs.partners[i].id.clone());
            if k.owed > 0 && s.world.city.money > k.owed + 200 {
                self.give(s, Command::Tribute { nation });
                continue;
            }
            // Rivals are won over where they would otherwise come with an army.
            let angry = self.manner == Manner::Careful
                && s.world.scenario.lively
                && k.stance == Stance::Rival
                && !Self::conquers(s);
            let cold = s.world.city.routes[i].open && k.regard < 25;
            if s.world.knows(&s.defs, i) && (angry || cold) && k.gifts < 3 && s.world.city.money > 2500 {
                self.give(s, Command::Gift { nation });
            }
        }
        // Without galleys, silver opens the harbour, if there is enough of it.
        if s.world.fortunes.blockade.is_some_and(|b| b.toll > 0 && s.world.city.money > b.toll * 2) {
            self.give(s, Command::Toll);
        }
        for i in (0..s.world.city.threats.len()).rev() {
            let t = s.world.city.threats[i];
            if self.manner == Manner::Thorough && self.answer(s, i) {
                continue;
            }
            let price = s.world.scenario.raids[t.raid as usize].ransom;
            if price > 0 && s.world.city.money > price + 300 && !Self::for_glory(s) {
                self.give(s, Command::Ransom { threat: i });
            }
        }
    }

    /// What houses ask for before they improve.
    fn wants(&mut self, s: &mut Session, l: &Look) -> bool {
        let mut n: Vec<(usize, Need, Pos)> = vec![];
        for (need, at, _) in l.lacking.iter().filter(|n| n.0 != Need::Beauty) {
            match n.iter_mut().find(|x| x.1 == *need) {
                Some(x) => x.0 += 1,
                None => n.push((1, *need, *at)),
            }
        }
        n.sort_by_key(|x| std::cmp::Reverse(x.0));
        for (count, need, _) in n {
            if count < 3 {
                break;
            }
            let places: Vec<Pos> = l.lacking.iter().filter(|x| x.0 == need).map(|x| x.1).collect();
            let at = Self::crowd(&places, 6).unwrap();
            let done = match need {
                Need::SweetWater => self.sweet(s, at),
                Need::MoreFood => self.waited(s, "farm", 60) && self.farm(s),
                Need::Visit(Service::Faith) => {
                    let w = &s.world;
                    let Some(def) = &Self::known(s, "shrine") else { continue };
                    let p = area(&w.map, at, 2, 4)
                        .filter(|p| w.can_place(def, *p).is_ok() && !self.streets.contains(p))
                        .min_by_key(|p| self.homes.contains(p));
                    p.is_some_and(|at| self.give(s, Command::Build { kind: "shrine".into(), at }))
                }
                Need::Culture { have, .. } => {
                    let kind = if have == 0 { "stage" } else { "wrestling_ground" };
                    self.more(s, kind, at, l)
                }
                Need::Visit(Service::Healer) => self.more(s, "healer", at, l),
                Need::Ware(_) if s.world.stored(&s.defs, Good::Pottery) > 200 => self.more(s, "bazaar", at, l),
                _ => false,
            };
            if done {
                return true;
            }
        }
        let temple = s.world.scenario.goals.iter().any(|g| g.metric == "count.temple");
        if temple && self.count(s, "temple") == 0 && s.world.city.people > 250 {
            return self.build(s, "temple", self.middle(), 0);
        }
        let people = s.world.city.people;
        if l.jobless > 2
            && people > self.count(s, "counting_house") * 450
            && self.count(s, "counting_house") > 0
            && self.waited(s, "counting_house", 90)
        {
            return self.build(s, "counting_house", self.middle(), 0);
        }
        false
    }
    fn more(&mut self, s: &mut Session, kind: &str, at: Pos, l: &Look) -> bool {
        (l.jobless > 4 || Self::rich(s))
            && self.count(s, kind) * 28 < l.homes + 20
            && self.waited(s, kind, 60)
            && self.build(s, kind, at, 0)
    }

    /// Gardens and statues where a little beauty would lift a house.
    fn adorn(&mut self, s: &mut Session, l: &Look) {
        let n = s.world.city.money / 700;
        let ugly: Vec<Pos> = l.lacking.iter().filter(|n| n.0 == Need::Beauty).map(|n| n.1).collect();
        for _ in 0..n.min(6) {
            let Some(at) = Self::crowd(&ugly, 3) else { return };
            let w = &s.world;
            let statue = w.may_build("statue") && w.city.money > 1500 && w.city.people > 300;
            let kind = if statue { "statue" } else { "garden" };
            let Some(def) = &Self::known(s, kind) else { return };
            let spot = area(&w.map, at, 2, 3)
                .filter(|p| w.can_place(def, *p).is_ok() && !self.streets.contains(p))
                .min_by_key(|p| (self.homes.contains(p), p.dist(at)));
            let Some(p) = spot else { return };
            self.give(s, Command::Build { kind: kind.into(), at: p });
        }
    }

    /// Taxes, wages, trade and the demands of kings.
    fn govern(&self, s: &mut Session) {
        let careful = self.manner == Manner::Careful;
        let c = &s.world.city;
        let (mood, money, people) = (c.mood, c.money, c.people);
        let want_mood = s.world.scenario.goals.iter().find(|g| g.metric == "mood").map_or(12, |g| g.want as i32 + 4);
        let rate = if money < 300 && mood > 25 {
            15
        } else if money < 300 {
            12
        } else if mood < want_mood {
            8
        } else if mood > want_mood + 25 && money < 6000 {
            // People who are well off bear a little more.
            12
        } else {
            10
        };
        let rate = if self.manner == Manner::Careless { 16 } else { rate };
        if c.tax_rate != rate {
            self.give(s, Command::Tax { rate });
        }
        let base = s.defs.rules.wage;
        let wage = if people > 150 && mood < want_mood && money > 1500 {
            base + 10
        } else if money < 0 && mood > 8 {
            // A city in debt pays a little less until it is out of it.
            base - 10
        } else {
            base
        };
        if s.world.city.wage != wage {
            self.give(s, Command::Wage { rate: wage });
        }
        // Recruits do not train where nobody is there to teach them.
        let rank = |s: &Session, x| s.world.city.priorities.iter().position(|p| *p == x);
        if careful && Self::arming(s) && rank(s, Sector::Army).is_some_and(|n| n > 1) {
            self.give(s, Command::Priority { sector: Sector::Army, rank: 1 });
        }
        // Ships come first when hands are short: they pay for the rest.
        if s.world.city.priorities.iter().position(|p| *p == Sector::Trade).is_some_and(|n| n > 2) {
            self.give(s, Command::Priority { sector: Sector::Trade, rank: 2 });
        }
        // The thorough player keeps a market of its own.
        let wares: &[Good] = match self.manner {
            Manner::Thorough => &[],
            _ => &[Good::Pottery, Good::Oil, Good::Cedar],
        };
        for good in wares.iter().copied() {
            // Keep back what has been asked for, or soon will be.
            let year = s.world.date().year;
            let asked: i32 = s
                .world
                .city
                .asked
                .iter()
                .map(|a| &s.world.scenario.demands[a.demand as usize])
                .filter(|d| d.good == good)
                .map(|d| d.loads)
                .sum();
            let soon: i32 =
                s.world.scenario.demands.iter().filter(|d| d.good == good && d.year == year + 1).map(|d| d.loads).sum();
            // Timber is kept for the great works while there are any.
            let works = s.world.scenario.goals.iter().any(|g| g.metric.starts_with("done."));
            let keep = if good == Good::Cedar && works { 1600 } else { 200 };
            let level = (asked.max(soon) * LOAD).max(keep);
            let c = &s.world.city;
            if self.count(s, "dock") > 0 && (c.trade[good.i()] != Trade::Export || c.level[good.i()] != level) {
                self.give(s, Command::Trade { good, mode: Trade::Export, level });
            }
        }
        let wanted = s.world.scenario.goals.iter().find(|g| g.metric == "favour").map_or(0, |g| g.want as i32);
        if s.world.city.favour < wanted && s.world.city.money > 1500 && s.world.tick >= s.world.homage_after {
            self.give(s, Command::Homage);
        }
        for i in (0..s.world.city.asked.len()).rev() {
            let d = &s.world.scenario.demands[s.world.city.asked[i].demand as usize];
            if s.world.stored(&s.defs, d.good) >= d.loads * LOAD {
                self.give(s, Command::Send { demand: i });
            }
        }
    }
}

fn rect(x: i16, y: i16, w: i16, h: i16) -> impl Iterator<Item = Pos> {
    (y..y + h).flat_map(move |y| (x..x + w).map(move |x| pos(x, y)))
}
