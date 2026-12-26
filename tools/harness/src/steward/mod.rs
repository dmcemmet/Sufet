//! A computer player. It sees what a person can see and gives the same orders,
//! so a mission it wins can be won. It plans one town of straight streets, then
//! looks at the city twice a month and mends the most pressing want.
use crate::{Failure, Session};
use sim::*;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

mod ambition;
mod blunders;
mod dealings;
mod legends;
mod needs;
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
    /// Means well like the careful one, but is slow to notice, puts things in odd
    /// places, and now and then does something silly.
    Clumsy,
}

/// Tiles between parallel streets: two rows of houses fit between them.
const BLOCK: i16 = 5;
/// What it will owe to get a trade going.
const CREDIT: i32 = 1800;
const WIDE: i16 = 19;
const ROWS: i16 = 4;
/// Rows of blocks for a player who wants a great city.
const MANY_ROWS: i16 = 6;

impl Manner {
    pub fn named(name: &str) -> Result<Manner, String> {
        [Manner::Careful, Manner::Thorough, Manner::Careless, Manner::Clumsy]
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
    /// For the clumsy.
    dice: u64,
    /// Shekels it is ready to owe at the moment.
    credit: i32,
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
        Steward {
            site,
            streets,
            homes,
            rows,
            last: BTreeMap::new(),
            most,
            manner,
            dice: s.world.tick ^ s.world.scenario.year as u64 | 1,
            credit: 0,
        }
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
        let clumsy = self.manner == Manner::Clumsy;
        if s.world.day().is_multiple_of(if clumsy { 16 } else { 8 }) {
            self.think(s);
            if clumsy {
                self.blunder(s);
            }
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
        Self::steps(s).iter().any(|g| g.0 == "soldiers")
            || Self::for_glory(s)
            || s.world.scenario.raids.iter().any(|r| r.ransom == 0 || r.ransom >= 1500)
    }
    /// Whether an army is on its way that we could not face yet. Everything that
    /// can wait does then.
    fn arming(s: &Session) -> bool {
        let day = s.world.day();
        let near = |r: &&Raid| {
            let due = r.year as u64 * DAYS_PER_YEAR + r.month as u64 * DAYS_PER_MONTH;
            r.ransom == 0 && day < due + DAYS_PER_MONTH && due < day + 2 * DAYS_PER_YEAR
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
        } else if self.careful() {
            // Those whose catch or jars no store has room for are hands to spare.
            self.throttle(s);
        }
        // Keep something back for wages and mishaps.
        let purse = s.world.city.money;
        if purse < 150 {
            // No silver: what brings some in is worth a debt, and nothing else is.
            if purse > -CREDIT {
                self.credit = CREDIT;
                self.trade(s);
                self.credit = 0;
            }
            return;
        }
        if self.safety(s, &look) || self.water(s, &look) || self.food(s, &look) {
            return;
        }
        let careful = self.careful();
        // An army first, if there are already hands enough to feed it.
        let earns = s.world.city.this_year.exports + s.world.city.last_year.exports > 1000;
        let arming = careful && Self::arming(s) && s.world.city.people > 350 && earns;
        if arming && purse > 400 && self.realm(s) {
            return;
        }
        if purse > 400 && self.follow(s) {
            return;
        }
        let saving = careful && (Self::saving(s) || arming && purse < 2500);
        if purse > 400 {
            // Books in the red call for something to sell, not for more homes.
            let _ = Self::losing(s) && self.trade(s)
                || self.sells(s) && self.pursue(s)
                || !saving && self.grow(s, &look)
                || self.trade(s)
                || !saving && (self.heroes(s) || self.realm(s) || self.pursue(s) || self.wants(s, &look));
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
        let mut l = Look { homes: 0, empty: 0, jobless: Self::idle(w), lacking: vec![] };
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

    /// The streets that people live on. Rock and water may cut the plan in pieces,
    /// and what stands on a piece without homes finds no workers.
    fn town_net(&self, s: &Session) -> Option<Flood> {
        let m = &s.world.map;
        // The first row opened is the town, until there are homes to tell.
        let first = self.rows.first().map(|r| pos(self.site.x, self.site.y + r * BLOCK));
        let mut left: BTreeSet<Pos> = self.streets.iter().filter(|p| m.is_road(**p)).copied().collect();
        let mut best: Option<((i32, bool, usize), Flood)> = None;
        while let Some(start) = left.first().copied() {
            let net = m.road_flood(start);
            let on = |p: &Pos| net.dist(m, *p).is_some();
            let homes = s.world.buildings.iter().filter(|(_, b)| b.door.as_ref().is_some_and(on));
            let people = homes.filter_map(|(_, b)| b.house.as_ref()).map(|h| h.people).sum::<i32>();
            let all = left.len();
            left.retain(|p| !on(p));
            left.remove(&start);
            let worth = (people, first.as_ref().is_some_and(on), all - left.len());
            if best.as_ref().is_none_or(|b| worth > b.0) {
                best = Some((worth, net));
            }
        }
        best.map(|b| b.1)
    }

    /// Steps from the town's streets to each tile that a new road could cross.
    fn distances(&self, s: &Session) -> (Vec<u16>, Vec<u16>) {
        let m = &s.world.map;
        let mut dist = vec![u16::MAX; m.terrain.len()];
        let mut back = vec![u16::MAX; m.terrain.len()];
        let mut q = VecDeque::new();
        if let Some(net) = self.town_net(s) {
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
        let near = self.about(near);
        let (dist, back) = self.distances(s);
        let m = &s.world.map;
        // Small things that need no road may stand among the houses.
        let small = d.size == 1 && d.workers == 0;
        let mid = self.middle();
        let sea = matches!(d.kind, Kind::Dock { .. } | Kind::Shipyard { .. }).then(|| m.sea());
        // Players, priests and sellers do not pass the gateposts, so theirs must be
        // a door on the town's own streets, if need be on a plot between the homes.
        let calls = matches!(d.sector, Some(Sector::Services)) || matches!(d.kind, Kind::Fountain { .. });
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
            if inside > 0 && !small && !(calls && d.size <= 2) {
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
            if s.world.city.money + self.credit < d.cost + far * s.defs.rules.road_cost + 60 {
                continue;
            }
            let keep_off = (apart - dist_to_rect(at, pos(self.site.x, self.site.y), 1).min(at.dist(mid) - 10)).max(0);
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

    pub(super) fn deal(&self, s: &mut Session, good: Good, mode: Trade, level: i32) {
        let c = &s.world.city;
        if c.trade[good.i()] != mode || c.level[good.i()] != level {
            // With nothing to keep back it says so as a person does.
            let all = mode == Trade::Export && level == 0;
            self.give(
                s,
                if all { Command::Deal { good, mode, yearly: None } } else { Command::Trade { good, mode, level } },
            );
        }
    }
}

fn rect(x: i16, y: i16, w: i16, h: i16) -> impl Iterator<Item = Pos> {
    (y..y + h).flat_map(move |y| (x..x + w).map(move |x| pos(x, y)))
}
