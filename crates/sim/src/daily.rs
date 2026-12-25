//! What happens when a day, a month or a year turns.
use crate::walkers::{TROUPE_DAYS, work_per_unit};
use crate::*;
use std::collections::BTreeMap;

/// A risk meter at this level becomes a disaster.
pub const RISK_FULL: i32 = 1000;

/// Days a school with every post filled takes to train one performer.
const SCHOOLING: i32 = 40;

fn gcd(a: i32, b: i32) -> i32 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// What a tax rate does to the mood. Up to 12% people shrug; beyond it each
/// further point is felt almost twice as much.
fn tax_mood(rate: i32) -> i32 {
    (10 - rate) * 3 - (rate - 12).max(0) * 2
}
/// The same for wages above or below the usual, in shekels.
fn wage_mood(gap: i32) -> i32 {
    (gap - (-12 - gap).max(0)).clamp(-80, 15)
}

impl World {
    pub(crate) fn new_day(&mut self, defs: &Defs) {
        self.share_labour(defs);
        self.lay_lanes(defs);
        self.produce(defs);
        self.build_works(defs);
        self.drill(defs);
        self.teach(defs);
        self.watch_the_sea(defs);
        self.landings(defs);
        self.campaigns(defs);
        self.tell_stories(defs);
        self.landfalls(defs);
        self.revel(defs);
        self.rob_tombs(defs);
        self.moor_galleys(defs);
        self.rain(defs);
        self.live(defs);
        self.risks(defs);
        self.mood(defs);
        self.migrate(defs);
        self.call_merchants(defs);
        if self.day().is_multiple_of(DAYS_PER_MONTH) {
            self.new_month(defs);
        }
        if self.day().is_multiple_of(DAYS_PER_YEAR) {
            self.city.routes.iter_mut().for_each(|r| r.traded = [0; Good::N]);
            self.city.last_year = std::mem::take(&mut self.city.this_year);
            self.event(None, EventKind::NewYear);
        }
        self.judge(defs);
    }

    /// People work where a road from their door leads. So every network of roads has
    /// a workforce and jobs of its own.
    fn share_labour(&mut self, defs: &Defs) {
        let mut homes: BTreeMap<u32, i32> = BTreeMap::new();
        for (_, b) in self.buildings.iter() {
            // The great families live from their ships and land.
            if let Some(h) = b.house.as_ref().filter(|_| !defs.b(b.def).elite) {
                *homes.entry(self.network(b)).or_default() += h.people;
            }
        }
        for (_, b) in self.buildings.iter_mut() {
            b.workers = 0;
        }
        (self.city.jobs, self.city.workforce, self.city.employed) = (0, 0, 0);
        for (net, people) in homes.into_iter().filter(|h| h.0 != 0) {
            let hands = people * defs.rules.workforce / 100 * self.zeal() / 100;
            self.staff(defs, net, hands);
        }
    }

    /// Share the hands of one network among its workplaces.
    fn staff(&mut self, defs: &Defs, net: u32, workforce: i32) {
        let mut teams: Vec<(Vec<Id>, i32)> = self.city.priorities.iter().map(|_| (vec![], 0)).collect();
        for (id, b) in self.buildings.iter() {
            let team = self.city.priorities.iter().position(|s| defs.b(b.def).sector == Some(*s));
            if let Some(team) = team.filter(|_| b.linked && b.burning == 0 && self.network(b) == net) {
                teams[team].0.push(id);
                teams[team].1 += self.posts(defs, b);
            }
        }
        let jobs: i32 = teams.iter().map(|t| t.1).sum();
        // Half of what each could expect is sure, so that nothing stops altogether.
        // The rest goes by priority.
        let sure = |need: i32| if workforce >= jobs { need } else { need * workforce / jobs / 2 };
        let mut left = workforce - teams.iter().map(|t| sure(t.1)).sum::<i32>();
        for (ids, need) in teams {
            let more = (need - sure(need)).min(left);
            left -= more;
            let grant = sure(need) + more;
            // Whole buildings in slot order would starve the newest, so share evenly.
            let (mut given, mut seen) = (0, 0);
            for id in ids {
                seen += self.posts(defs, self.buildings.get(id).unwrap());
                let b = self.buildings.get_mut(id).unwrap();
                let upto = grant * seen / need.max(1);
                b.workers = upto - given;
                given = upto;
            }
        }
        self.city.jobs += jobs;
        self.city.workforce += workforce;
        self.city.employed += workforce - left;
    }

    fn produce(&mut self, defs: &Defs) {
        let month_start = self.day().is_multiple_of(DAYS_PER_MONTH);
        let month = self.date().month;
        let fertile = 100 + self.gifts(defs).map(|g| if let Gift::Harvest(n) = g { n } else { 0 }).sum::<i32>();
        for id in self.buildings.ids() {
            let b = self.buildings.get_mut(id).unwrap();
            let d = defs.b(b.def);
            if let Kind::Mint { input: (g, yearly), pays } = d.kind {
                b.progress = (b.progress + yearly * b.workers).min(4 * LOAD * work_per_unit(d));
                let lot = LOAD / 4;
                while b.progress >= lot * work_per_unit(d) && b.stock[g.i()] >= lot {
                    b.progress -= lot * work_per_unit(d);
                    b.stock[g.i()] -= lot;
                    let at = b.at;
                    self.city.used[g.i()] += lot;
                    self.city.money += pays / 4;
                    self.city.book(|l| l.mint += pays / 4);
                    self.events.push(Event {
                        tick: self.tick,
                        at: Some(at),
                        kind: EventKind::Minted { money: pays / 4 },
                    });
                }
                continue;
            }
            let Kind::Producer { inputs, output: (g, yearly), harvest, .. } = &d.kind else { continue };
            let unit = work_per_unit(d);
            if !inputs.is_empty() {
                // No raw material, or a full yard: the workshop waits.
                if inputs.iter().any(|(i, _)| b.stock[i.i()] <= 0) || b.stock[g.i()] >= 300 {
                    continue;
                }
                b.progress += yearly * b.workers;
                // Work in the smallest lot that uses whole units of everything.
                let lot = yearly / inputs.iter().fold(*yearly, |a, (_, n)| gcd(a, *n));
                let most = inputs.iter().map(|(i, used)| b.stock[i.i()] * yearly / used).min().unwrap_or(0);
                let n = (b.progress / unit).min(most) / lot * lot;
                b.progress = (b.progress - n * unit).min(unit * lot);
                for (i, yearly_use) in inputs {
                    let used = n * yearly_use / yearly;
                    b.stock[i.i()] -= used;
                    self.city.used[i.i()] += used;
                }
                b.stock[g.i()] += n;
                self.city.made[g.i()] += n;
                continue;
            }
            if b.workers * 4 < d.workers || (harvest.is_none() && b.stock[g.i()] >= 400) {
                continue;
            }
            // A boat brings home at most what its hold can carry, and a woodcutter a trunk.
            let cap = match (d.gathers(), d.site) {
                (true, Site::Trees) => LOAD * unit,
                (true, _) => 3 * LOAD * unit,
                _ => yearly * unit,
            };
            b.progress = (b.progress + yearly * b.workers).min(cap);
            let ripe = harvest.is_some_and(|m| month_start && m == month);
            if ripe || (harvest.is_none() && !d.gathers()) {
                let n = b.progress / unit;
                b.progress -= n * unit;
                let n = if ripe { n * fertile / 100 } else { n };
                b.stock[g.i()] += n;
                self.city.made[g.i()] += n;
                if ripe && n > 0 {
                    let at = b.at;
                    self.event(Some(at), EventKind::Harvest { good: *g, units: n });
                }
            }
        }
    }

    /// Schools send performers to the place that needs them most.
    fn teach(&mut self, defs: &Defs) {
        self.city.peak = self.city.peak.max(self.city.people);
        for (_, b) in self.buildings.iter_mut() {
            b.troupe = b.troupe.saturating_sub(1);
        }
        for id in self.buildings.ids() {
            let b = self.buildings.get_mut(id).unwrap();
            let d = defs.b(b.def);
            let Kind::School { service: taught, walker } = d.kind else { continue };
            let (full, Some(door)) = (SCHOOLING * d.workers, b.door) else { continue };
            b.progress = (b.progress + b.workers).min(full);
            if b.progress < full {
                continue;
            }
            let way = self.map.road_flood(door);
            let coming = |at: Id| self.walkers.iter().any(|(_, w)| w.job == Job::Perform { at });
            let venue = self
                .buildings
                .iter()
                .filter(|(_, v)| {
                    let k = &defs.b(v.def).kind;
                    matches!(k, Kind::Service { service, trained: true, .. } if *service == taught)
                })
                .filter(|(i, v)| v.troupe < TROUPE_DAYS && !coming(*i))
                .filter(|(_, v)| v.door.is_some_and(|p| way.dist(&self.map, p).is_some()))
                .min_by_key(|(i, v)| (v.troupe, *i))
                .map(|v| v.0);
            if let Some(at) = venue {
                self.buildings.get_mut(id).unwrap().progress = 0;
                self.spawn(walker, Some(id), door, Job::Perform { at });
            }
        }
    }

    fn rain(&mut self, defs: &Defs) {
        for id in self.buildings.ids() {
            let b = self.buildings.get(id).unwrap();
            let Kind::Cistern { capacity, .. } = defs.b(b.def).kind else { continue };
            if self.date().is_rainy() && b.workers > 0 {
                // A year's rain falls in 80 days. Rounding is spread by the day number.
                let yearly = self.catchment(defs, id).len() as i32 * defs.rules.rain_yield * self.rainfall() / 100;
                let day = (self.day() % 80) as i32;
                let today = yearly * (day + 1) / 80 - yearly * day / 80;
                let b = self.buildings.get_mut(id).unwrap();
                b.water = (b.water + today).min(capacity);
            }
        }
    }

    /// Whether a house has everything a tier asks for.
    pub fn meets(&self, defs: &Defs, b: &Building, tier: usize) -> bool {
        self.lacks(defs, b, tier).is_empty()
    }
    /// What a house lacks for a tier.
    pub fn lacks(&self, defs: &Defs, b: &Building, tier: usize) -> Vec<Need> {
        let t = &defs.tiers[tier];
        let h = b.house.as_ref().expect("only houses have tiers");
        let mut out = vec![];
        let sweet = h.services[Service::Sweet.i()] > 0;
        if t.water == 1 && !sweet && !self.has_well(b) {
            out.push(Need::Water);
        }
        if t.water >= 2 && !sweet {
            out.push(Need::SweetWater);
        }
        let foods = Good::ALL.iter().filter(|g| g.is_food() && h.stock[g.i()] > 0).count();
        if foods < t.foods {
            out.push(if foods == 0 { Need::Food } else { Need::MoreFood { have: foods as u8, want: t.foods as u8 } });
        }
        for g in &t.goods {
            if h.stock[g.i()] <= 0 {
                let merchant = defs.is_luxury(*g) && self.has_fine_markets(defs);
                out.push(if merchant { Need::Luxury(*g) } else { Need::Ware(*g) });
            }
        }
        for s in &t.services {
            if h.services[s.i()] == 0 {
                out.push(Need::Visit(*s));
            }
        }
        if h.culture() < t.culture {
            out.push(Need::Culture { have: h.culture() as u8, want: t.culture as u8 });
        }
        if self.house_desire(b) < t.desirability {
            out.push(Need::Beauty);
        }
        out
    }
    pub fn has_well(&self, b: &Building) -> bool {
        footprint(b.at, b.size).any(|p| self.wells[self.map.i(p)])
    }

    /// Eat, drink, forget, and move up or down in the world.
    fn live(&mut self, defs: &Defs) {
        let r = &defs.rules;
        // A great temple is everybody's shrine.
        let blessing = self.boons(defs).any(|b| matches!(b, Boon::Worship(_)));
        for id in self.buildings.ids() {
            let b = self.buildings.get(id).unwrap();
            if b.house.as_ref().is_none_or(|h| h.people == 0) || b.burning > 0 {
                continue;
            }
            let shrine = footprint(b.at, b.size).any(|p| self.shrines[self.map.i(p)]);
            let at = b.at;
            let h = self.buildings.get_mut(id).unwrap().house.as_mut().unwrap();
            for s in &mut h.services {
                *s = s.saturating_sub(1);
            }
            if shrine || blessing {
                h.services[Service::Faith.i()] = r.service_days;
            }
            // Food comes from the fullest jar, so variety lasts as long as it can.
            h.eaten += h.people * r.food_use;
            let mut fed = true;
            while h.eaten >= DAYS_PER_YEAR as i32 {
                let g = *Good::ALL.iter().filter(|g| g.is_food()).max_by_key(|g| h.stock[g.i()]).unwrap();
                h.eaten -= DAYS_PER_YEAR as i32;
                if h.stock[g.i()] > 0 {
                    h.stock[g.i()] -= 1;
                    self.city.used[g.i()] += 1;
                } else {
                    fed = false;
                }
            }
            if !fed {
                h.hungry = true;
            } else if Good::ALL.iter().any(|g| g.is_food() && h.stock[g.i()] > 0) {
                h.hungry = false;
            }
            h.used += h.people * r.goods_use;
            while h.used >= DAYS_PER_YEAR as i32 {
                h.used -= DAYS_PER_YEAR as i32;
                for g in &defs.tiers[h.tier as usize].goods {
                    if h.stock[g.i()] > 0 {
                        h.stock[g.i()] -= 1;
                        self.city.used[g.i()] += 1;
                    }
                }
            }
            // Evolution, with patience in both directions.
            let b = self.buildings.get(id).unwrap();
            let tier = b.house.as_ref().unwrap().tier;
            // Nobody builds on a house he is thinking of leaving.
            let content = b.house.as_ref().is_some_and(|h| h.mood >= 0);
            let up = content && defs.next_tier(tier).is_some_and(|t| self.meets(defs, b, t as usize));
            let base = tier == defs.first_tier(defs.b(b.def));
            // Reed shelters ask for nothing, but a great family will not live in want.
            let down = (!base || defs.b(b.def).elite) && !self.meets(defs, b, tier as usize);
            let h = self.buildings.get_mut(id).unwrap().house.as_mut().unwrap();
            h.good_days = if up { h.good_days + 1 } else { 0 };
            h.bad_days = if down { h.bad_days + 1 } else { 0 };
            if h.good_days >= r.upgrade_days {
                h.good_days = 0;
                h.tier += 1;
                let tier = h.tier + 1;
                self.event(Some(at), EventKind::Upgraded { tier });
            } else if h.bad_days >= r.decline_days {
                h.bad_days = 0;
                if base {
                    let all = h.people;
                    self.move_out(defs, id, all, false);
                    continue;
                }
                h.tier -= 1;
                let too_many = h.people - defs.tiers[h.tier as usize].people;
                let tier = h.tier + 1;
                self.event(Some(at), EventKind::Declined { tier });
                if too_many > 0 {
                    self.move_out(defs, id, too_many, true);
                }
            }
        }
    }

    /// People leave a house. Those crowded out of a declining house first look
    /// for a home elsewhere in the city; the angry simply go.
    fn move_out(&mut self, defs: &Defs, id: Id, n: i32, seek_home: bool) {
        let b = self.buildings.get_mut(id).unwrap();
        let (at, size) = (b.at, b.size);
        let h = b.house.as_mut().unwrap();
        let mut n = n.min(h.people);
        h.people -= n;
        self.city.people -= n;
        self.city.left += n;
        self.event(Some(at), EventKind::Left { people: n });
        let start = (1..4).flat_map(|r| ring(at, size, r)).find(|p| self.map.is_open(*p));
        if let (true, Some(start)) = (seek_home, start) {
            for (house, room) in self.vacancies(defs).into_iter().take(3) {
                let grand = |i: Id| self.buildings.get(i).is_some_and(|b| defs.b(b.def).elite);
                if n == 0 || house == id || grand(house) {
                    continue;
                }
                let people = n.min(room);
                n -= people;
                self.spawn(WalkerKind::Homeless, None, start, Job::Settle { house, people });
                self.buildings.get_mut(house).unwrap().house.as_mut().unwrap().incoming += people;
            }
        }
        if n > 0 {
            self.spawn_emigrants(at, size);
        }
    }

    /// Houses with room, pleasantest first.
    fn vacancies(&self, defs: &Defs) -> Vec<(Id, i32)> {
        let mut v: Vec<(i32, Id, i32)> = self
            .buildings
            .iter()
            .filter(|(_, b)| b.door.is_some() && b.burning == 0)
            .filter_map(|(id, b)| {
                let h = b.house.as_ref()?;
                let room = defs.tiers[h.tier as usize].people - h.people - h.incoming;
                (room > 0).then_some((-self.house_desire(b), id, room))
            })
            .collect();
        v.sort();
        v.into_iter().map(|(_, id, room)| (id, room)).collect()
    }

    fn risks(&mut self, defs: &Defs) {
        let dry = !self.date().is_rainy();
        let health = if self.blessed(God::Eshmun) { 1 } else { 2 };
        // Days on which the fever rests.
        let slower: i32 = self.gifts(defs).map(|g| if let Gift::Health(n) = g { n } else { 0 }).sum();
        let fever = self.day() as i32 * 37 % 100 >= slower;
        for id in self.buildings.ids() {
            let roll = self.rng.below(5) as i32;
            let city_mood = self.city.mood;
            let level = self.city.level_now;
            let harder = |n: i32| (n * level.risk() + roll * 20) / 100;
            let jobless = self.jobless_percent();
            let b = self.buildings.get_mut(id).unwrap();
            let d = defs.b(b.def);
            let (at, size) = (b.at, b.size);
            if b.burning > 0 {
                b.burning -= 1;
                if b.burning == 0 {
                    self.event(Some(at), EventKind::BurnedDown);
                    self.demolish(defs, id, true);
                    self.rebuild(defs);
                } else if roll == 0 && b.burning.is_multiple_of(4) {
                    self.spread(defs, id);
                }
                continue;
            }
            let (mut fire, mut damage) = (d.fire, d.damage);
            if let Some(h) = &b.house {
                if h.people == 0 {
                    continue;
                }
                fire = defs.tiers[h.tier as usize].fire;
                damage += (h.tier as i32 / 2).min(3);
            }
            if fire > 0 {
                b.fire += harder(fire + dry as i32 + roll / 2);
            }
            if damage > 0 {
                b.damage += harder(damage + roll / 3);
            }
            if b.fire >= RISK_FULL {
                b.burning = 24;
                b.workers = 0;
                self.event(Some(at), EventKind::Fire { kind: d.id.clone() });
                continue;
            }
            if b.damage >= RISK_FULL {
                self.event(Some(at), EventKind::Collapsed { kind: d.id.clone() });
                self.demolish(defs, id, true);
                self.rebuild(defs);
                continue;
            }
            let Some(h) = b.house.as_mut() else { continue };
            // A household turns to theft when it is angry or idle, but a contented
            // city restrains its neighbours. Crowding without a healer brings fever.
            h.crime += harder(((-h.mood / 8).max(0) + ((jobless - 12) / 6).max(0)).min((60 - city_mood).max(0) / 5));
            if fever && h.services[Service::Healer.i()] == 0 && h.people >= 20 {
                h.sickness += harder(health + roll / 4);
            }
            let (crime, sick, people) = (h.crime, h.sickness, h.people);
            if crime >= RISK_FULL {
                h.crime = 0;
                let money = (self.city.money / 20).clamp(0, 200);
                self.city.money -= money;
                self.city.this_year.theft += money;
                self.city.all_time.theft += money;
                self.event(Some(at), EventKind::Theft { money });
                if let Some(p) = (1..4).flat_map(|r| ring(at, size, r)).find(|p| self.map.is_open(*p)) {
                    self.spawn(WalkerKind::Thief, None, p, Job::Leave);
                }
            }
            if sick >= RISK_FULL {
                let lost = people / 4;
                let h = self.buildings.get_mut(id).unwrap().house.as_mut().unwrap();
                h.sickness = 0;
                h.people -= lost;
                self.city.people -= lost;
                self.city.left += lost;
                self.event(Some(at), EventKind::Fever { people: lost });
            }
        }
    }

    fn spread(&mut self, defs: &Defs, id: Id) {
        let b = self.buildings.get(id).unwrap();
        let mut near: Vec<Id> = area(&self.map, b.at, b.size, 1).filter_map(|p| self.map.building_at(p)).collect();
        near.sort();
        near.dedup();
        near.retain(|n| {
            let o = self.buildings.get(*n).unwrap();
            *n != id && o.burning == 0 && (defs.b(o.def).fire > 0 || o.house.as_ref().is_some_and(|h| h.people > 0))
        });
        if !near.is_empty() {
            let pick = near[self.rng.below(near.len() as u32) as usize];
            let o = self.buildings.get_mut(pick).unwrap();
            o.burning = 24;
            o.workers = 0;
            let (at, kind) = (o.at, defs.b(o.def).id.clone());
            self.event(Some(at), EventKind::Fire { kind });
        }
    }

    pub fn jobless_percent(&self) -> i32 {
        (self.city.workforce - self.city.employed) * 100 / self.city.workforce.max(1)
    }

    /// Each household has its own mood, which drifts towards what its life
    /// deserves. A grievance therefore costs more the longer it lasts. The
    /// city's mood is the average over its people.
    fn mood(&mut self, defs: &Defs) {
        let c = &self.city;
        let mut common = [0; MoodCause::N];
        // Newcomers forgive much; the welcome fades over three years.
        common[MoodCause::Base.i()] = 40 - (self.tick * 25 / (3 * TICKS_PER_YEAR)).min(25) as i32 + c.level_now.mood();
        common[MoodCause::Tax.i()] = tax_mood(c.tax_rate);
        common[MoodCause::Wages.i()] = wage_mood(c.wage - defs.rules.wage);
        // A hamlet has no jobs yet; do not blame the governor.
        common[MoodCause::Jobs.i()] = if c.people < 150 {
            0
        } else {
            let idle = self.jobless_percent();
            if idle > 10 { -(idle - 10).min(40) } else { (10 - idle) / 2 }
        };
        let feast = (self.tick < c.feast_until) as i32 * c.cheer.max(10);
        let dead = self.boons(defs).any(|b| b == Boon::Ancestors) as i32 * 5;
        common[MoodCause::Feast.i()] = feast + dead + self.blessed(God::Astarte) as i32 * 6;
        common[MoodCause::War.i()] = {
            let grief = if self.tick < self.fortunes.grief_until { crate::fortunes::GRIEF } else { 0 };
            let dread = if self.legends.dens.is_empty() { 0 } else { crate::heroes::DREAD };
            -grief - dread - if c.fighting { 15 } else { 0 }
        };
        let people = c.people.max(1);
        // The great houses are another world; neighbours compare with each other.
        let ordinary = |b: &Building| !defs.b(b.def).elite;
        let standard = self
            .buildings
            .iter()
            .filter(|(_, b)| ordinary(b))
            .filter_map(|(_, b)| b.house.as_ref())
            .map(|h| h.tier as i32 * h.people)
            .sum::<i32>()
            / people;
        let mut total = [0; MoodCause::N];
        let mut sum = 0;
        let air: Vec<(i32, i32)> =
            self.buildings.iter().map(|(_, b)| (self.house_desire(b), self.house_stench(b))).collect();
        for ((_, b), (desire, stench)) in self.buildings.iter_mut().zip(air) {
            let grand = defs.b(b.def).elite;
            let Some(h) = b.house.as_mut().filter(|h| h.people > 0) else { continue };
            let mut c = common;
            // Gardens cheer a street. Kilns, forges and pigsties of industry do not.
            c[MoodCause::Beauty.i()] = (desire + stench).clamp(-16, 24) / 2;
            c[MoodCause::Stench.i()] = -stench.min(20);
            let foods = Good::ALL.iter().filter(|g| g.is_food() && h.stock[g.i()] > 0).count();
            // Shelters and huts live off the land. Mudbrick homes expect a bazaar.
            c[MoodCause::Hunger.i()] = if h.tier >= 2 && h.hungry { -50 } else { 0 };
            c[MoodCause::Food.i()] = foods.saturating_sub(1).min(2) as i32 * 7;
            c[MoodCause::Faith.i()] =
                (h.services[Service::Faith.i()] > 0) as i32 * 6 + (h.culture() as i32 * 6).min(12);
            c[MoodCause::Housing.i()] = ((h.tier as i32 - 3).max(0) * 4).min(16);
            // Hardship shared is borne; hardship beside comfort is resented.
            c[MoodCause::Envy.i()] = if grand { 0 } else { -((standard - h.tier as i32 - 1).max(0) * 12) };
            let goal = c.iter().sum::<i32>().clamp(-100, 100);
            let gap = goal - h.mood;
            h.mood += gap.signum() * (1 + gap.abs() / 50);
            sum += h.mood * h.people;
            for (t, v) in total.iter_mut().zip(c) {
                *t += v * h.people;
            }
        }
        self.city.causes = total.map(|t| t / people);
        // An empty town is judged by what it asks and pays, so that a better
        // governor can fill it again.
        self.city.mood = if self.city.people > 0 { sum / people } else { common.iter().sum::<i32>().clamp(-100, 100) };
    }

    /// Percent of the full flow of newcomers that the city's name attracts.
    pub fn attraction(&self) -> i32 {
        match self.city.mood {
            40.. => 100,
            25..40 => 85,
            10..25 => 60,
            0..10 => 30,
            -10..0 => 12,
            _ => 0,
        }
    }

    /// Word of the city's mood spreads. A fair name fills vacant houses; under a
    /// foul one the angriest households pack up first.
    fn migrate(&mut self, defs: &Defs) {
        let mood = self.city.mood;
        // Founders hold out longer than townspeople.
        let patience = if self.city.people < 150 { 0 } else { 10 };
        if mood < patience && self.day().is_multiple_of(4) {
            let angriest = self
                .buildings
                .iter()
                .filter_map(|(i, b)| Some((b.house.as_ref().filter(|h| h.people > 0)?.mood, i)))
                .min();
            // A grumbling city loses its angriest; under a foul name whole streets go.
            let many = if mood < -20 { 3 + self.city.people / 150 } else { 2 + self.city.people / 250 };
            if let Some((_, id)) = angriest.filter(|h| h.0 < 5) {
                self.move_out(defs, id, many, false);
            }
        }
        // Between eight families a month and, in a large city, many more.
        let charm = if self.blessed(God::Astarte) { 125 } else { 100 };
        let flow = (50 + self.city.people / 8) * self.attraction() / 100 * charm / 100
            * (200 + self.city.renown.clamp(0, 100))
            / 200;
        if self.city.fighting {
            return;
        }
        let day = (self.day() % 100) as i32;
        let groups = flow * (day + 1) / 100 - flow * day / 100;
        let extra = (self.attraction() > 0) as i32;
        for (house, room) in self.vacancies(defs).into_iter().take((groups + extra) as usize) {
            let people = room.min(8);
            let entry = self.map.land_entry;
            self.spawn(WalkerKind::Settler, None, entry, Job::Settle { house, people });
            self.buildings.get_mut(house).unwrap().house.as_mut().unwrap().incoming += people;
        }
    }

    /// Winters are numbered by the year in which they end.
    pub fn rainfall(&self) -> i32 {
        let d = self.date();
        let winter = d.year + (d.month >= 6) as u32;
        self.scenario.rain.iter().find(|r| r.0 == winter).map_or(100, |r| r.1)
            * if self.blessed(God::Baal) { 120 } else { 100 }
            / 100
    }

    fn requests(&mut self, defs: &Defs) {
        let d = self.date();
        for i in 0..self.scenario.demands.len() {
            let r = &self.scenario.demands[i];
            if r.year == d.year && r.month == d.month {
                let kind = EventKind::Demanded { from: r.from.clone(), good: r.good, loads: r.loads };
                let due = self.tick + r.months as u64 * DAYS_PER_MONTH * TICKS_PER_DAY;
                self.city.asked.push(Asked { demand: i as u16, due });
                self.event(None, kind);
            }
        }
        let tick = self.tick;
        let late: Vec<Asked> = self.city.asked.iter().filter(|a| a.due <= tick).copied().collect();
        self.city.asked.retain(|a| a.due > tick);
        for a in late {
            let d = self.scenario.demands[a.demand as usize].clone();
            if !self.answered(defs, &d, false) {
                self.city.favour -= 20;
            }
            let from = d.from;
            self.event(None, EventKind::DemandFailed { from });
        }
        if d.month == 10 && self.rainfall() < 80 {
            self.event(None, EventKind::Drought);
        }
    }

    fn new_month(&mut self, defs: &Defs) {
        self.requests(defs);
        self.hear_of_markets();
        self.watch_borders();
        self.affairs(defs);
        self.please_gods(defs);
        self.games(defs);
        self.quake(defs);
        self.turn_of_luck(defs);
        self.complain();
        let c = &mut self.city;
        c.wage_part += c.employed * c.wage * 10 / 12;
        let wages = c.wage_part / 100;
        c.wage_part -= wages * 100;
        c.money -= wages;
        c.this_year.wages += wages;
        c.all_time.wages += wages;
        if c.money < 0 {
            let i = -c.money / 120;
            c.money -= i;
            c.this_year.interest += i;
            c.all_time.interest += i;
        }
        c.debt_months = if c.money < -defs.rules.debt_limit { c.debt_months + 1 } else { 0 };
        if c.debt_months == 1 {
            self.event(None, EventKind::Debt);
        }
        self.settle_loan();
        let rate = self.city.tax_rate;
        let mut dry = vec![];
        let mut hungry = 0;
        let rule: i32 = 100
            + self.boons(defs).map(|b| if let Boon::Rule(n) = b { n } else { 0 }).sum::<i32>()
            + self.gifts(defs).map(|g| if let Gift::Rule(n) = g { n } else { 0 }).sum::<i32>();
        // People pay more gladly where it is pleasant to live.
        let desire: Vec<i32> = self.buildings.iter().map(|(_, b)| self.house_desire(b).clamp(-20, 20)).collect();
        for ((_, b), desire) in self.buildings.iter_mut().zip(desire) {
            if let Some(h) = &mut b.house {
                let t = &defs.tiers[h.tier as usize];
                let due = t.tax * rate * 100 / 120 * h.people / t.people * (100 + desire) / 100 * rule / 100;
                // Households can owe at most a year.
                h.tax_due = (h.tax_due + due).min(due * 12);
                hungry += h.hungry as i32;
            }
            if matches!(defs.b(b.def).kind, Kind::Cistern { .. }) && b.water < 50 && self.tick > TICKS_PER_YEAR / 4 {
                dry.push(b.at);
            }
        }
        for at in dry {
            self.event(Some(at), EventKind::CisternDry);
        }
        if hungry >= 3 {
            self.event(None, EventKind::Hungry);
        }
        let food = Good::ALL.iter().filter(|g| g.is_food()).map(|g| self.stored(defs, *g)).sum();
        self.city.history.push(Month {
            tick: self.tick,
            people: self.city.people,
            money: self.city.money,
            mood: self.city.mood,
            jobless: self.jobless_percent(),
            food,
        });
        if self.city.empty_months() == 1 {
            self.event(None, EventKind::Deserted);
        }
        self.event(None, EventKind::NewMonth);
    }

    /// Why the governor has to go, if he has to.
    pub fn downfall(&self) -> Option<Downfall> {
        let c = &self.city;
        if c.favour <= 0 {
            Some(Downfall::Favour)
        } else if c.relations.iter().any(|r| r.beaten >= 2) {
            Some(Downfall::Taken)
        } else if c.empty_months() >= 24 {
            Some(Downfall::Deserted)
        } else {
            (c.debt_months >= 12).then_some(Downfall::Debt)
        }
    }

    /// Current progress towards each goal: name, have, want.
    pub fn progress(&self, defs: &Defs) -> Vec<(String, i64, i64)> {
        let have = |g: &Goal| (g.text.clone(), self.metric(defs, &g.metric, None).unwrap_or(0), g.want);
        self.scenario.goals.iter().map(have).collect()
    }

    fn judge(&mut self, defs: &Defs) {
        let p = self.progress(defs);
        if !self.city.won && !p.is_empty() && p.iter().all(|(_, have, want)| have >= want) {
            self.city.won = true;
            self.city.won_at = Some(self.tick);
            self.event(None, EventKind::Won);
        }
        self.turn_page(defs);
        if self.downfall().is_some() {
            self.city.over = true;
            self.event(None, EventKind::Lost);
        }
    }
}
