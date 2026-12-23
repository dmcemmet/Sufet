//! What happens when a day, a month or a year turns.
use crate::walkers::work_per_unit;
use crate::*;

/// A risk meter at this level becomes a disaster.
pub const RISK_FULL: i32 = 1000;

impl World {
    pub(crate) fn new_day(&mut self, defs: &Defs) {
        self.share_labour(defs);
        self.produce(defs);
        self.rain(defs);
        self.live(defs);
        self.risks(defs);
        self.mood(defs);
        self.migrate(defs);
        self.call_ships(defs);
        if self.day().is_multiple_of(DAYS_PER_MONTH) {
            self.new_month(defs);
        }
        if self.day().is_multiple_of(DAYS_PER_YEAR) {
            self.city.traded = [0; Good::N];
            self.city.last_year = std::mem::take(&mut self.city.this_year);
            self.event(None, EventKind::NewYear);
        }
        self.judge(defs);
    }

    fn share_labour(&mut self, defs: &Defs) {
        let workforce = self.city.people * defs.rules.workforce / 100;
        let mut left = workforce;
        self.city.jobs = 0;
        for sector in self.city.priorities.clone() {
            let ids: Vec<Id> = self
                .buildings
                .iter()
                .filter(|(_, b)| defs.b(b.def).sector == Some(sector) && b.linked && b.burning == 0)
                .map(|(i, _)| i)
                .collect();
            let need: i32 = ids.iter().map(|i| defs.b(self.buildings.get(*i).unwrap().def).workers).sum();
            self.city.jobs += need;
            // Whole buildings in slot order would starve the newest, so share evenly.
            let grant = need.min(left);
            left -= grant;
            let (mut given, mut seen) = (0, 0);
            for id in ids {
                let b = self.buildings.get_mut(id).unwrap();
                seen += defs.b(b.def).workers;
                let upto = grant * seen / need.max(1);
                b.workers = upto - given;
                given = upto;
            }
        }
        for (_, b) in self.buildings.iter_mut() {
            if !b.linked || b.burning > 0 {
                b.workers = 0;
            }
        }
        self.city.workforce = workforce;
        self.city.employed = workforce - left;
    }

    fn produce(&mut self, defs: &Defs) {
        let month_start = self.day().is_multiple_of(DAYS_PER_MONTH);
        let month = self.date().month;
        for id in self.buildings.ids() {
            let b = self.buildings.get_mut(id).unwrap();
            let d = defs.b(b.def);
            let Kind::Producer { input, output: (g, yearly), harvest, boat } = &d.kind else { continue };
            let unit = work_per_unit(d);
            if let Some((i, used_yearly)) = input {
                // No raw material, or a full yard: the workshop waits.
                if b.stock[i.i()] <= 0 || b.stock[g.i()] >= 300 {
                    continue;
                }
                b.progress += yearly * b.workers;
                let n = (b.progress / unit).min(b.stock[i.i()] * yearly / used_yearly);
                let used = (n * used_yearly + yearly - 1) / yearly;
                b.progress = (b.progress - n * unit).min(unit);
                b.stock[i.i()] -= used;
                b.stock[g.i()] += n;
                self.city.used[i.i()] += used;
                self.city.made[g.i()] += n;
                continue;
            }
            if b.workers * 4 < d.workers || (harvest.is_none() && b.stock[g.i()] >= 400) {
                continue;
            }
            // A boat brings home at most what its hold can carry.
            let cap = if *boat { 300 * unit } else { yearly * unit };
            b.progress = (b.progress + yearly * b.workers).min(cap);
            let ripe = harvest.is_some_and(|m| month_start && m == month);
            if ripe || (harvest.is_none() && !boat) {
                let n = b.progress / unit;
                b.progress -= n * unit;
                b.stock[g.i()] += n;
                self.city.made[g.i()] += n;
                if ripe && n > 0 {
                    let at = b.at;
                    self.event(Some(at), EventKind::Harvest { good: *g, units: n });
                }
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
            out.push(if foods == 0 { Need::Food } else { Need::MoreFood });
        }
        for g in &t.goods {
            if h.stock[g.i()] <= 0 {
                out.push(Need::Ware(*g));
            }
        }
        for s in &t.services {
            if h.services[s.i()] == 0 {
                out.push(Need::Visit(*s));
            }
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
            if shrine {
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
            let tier = b.house.as_ref().unwrap().tier as usize;
            let up = tier + 1 < defs.tiers.len() && self.meets(defs, b, tier + 1);
            let down = tier > 0 && !self.meets(defs, b, tier);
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
        let at = b.at;
        let h = b.house.as_mut().unwrap();
        let mut n = n.min(h.people);
        h.people -= n;
        self.city.people -= n;
        self.city.left += n;
        self.event(Some(at), EventKind::Left { people: n });
        let start = (1..4).flat_map(|r| ring(at, 2, r)).find(|p| self.map.is_open(*p));
        if let (true, Some(start)) = (seek_home, start) {
            for (house, room) in self.vacancies(defs).into_iter().take(3) {
                if n == 0 || house == id {
                    continue;
                }
                let people = n.min(room);
                n -= people;
                self.spawn(WalkerKind::Homeless, None, start, Job::Settle { house, people });
                self.buildings.get_mut(house).unwrap().house.as_mut().unwrap().incoming += people;
            }
        }
        if n > 0 {
            self.spawn_emigrants(at, n);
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
        for id in self.buildings.ids() {
            let roll = self.rng.below(5) as i32;
            let city_mood = self.city.mood;
            let jobless = self.jobless_percent();
            let b = self.buildings.get_mut(id).unwrap();
            let d = defs.b(b.def);
            let at = b.at;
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
                damage += h.tier as i32 / 2;
            }
            if fire > 0 {
                b.fire += fire + dry as i32 + roll / 2;
            }
            if damage > 0 {
                b.damage += damage + roll / 3;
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
            h.crime += ((-h.mood / 8).max(0) + ((jobless - 12) / 6).max(0)).min((60 - city_mood).max(0) / 5);
            if h.services[Service::Healer.i()] == 0 && h.people >= 20 {
                h.sickness += 2 + roll / 4;
            }
            let (crime, sick, people) = (h.crime, h.sickness, h.people);
            if crime >= RISK_FULL {
                h.crime = 0;
                let money = (self.city.money / 20).clamp(0, 200);
                self.city.money -= money;
                self.city.this_year.theft += money;
                self.city.all_time.theft += money;
                self.event(Some(at), EventKind::Theft { money });
                if let Some(p) = (1..4).flat_map(|r| ring(at, 2, r)).find(|p| self.map.is_open(*p)) {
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
        common[MoodCause::Base.i()] = 40 - (self.tick * 25 / (3 * TICKS_PER_YEAR)).min(25) as i32;
        common[MoodCause::Tax.i()] = (10 - c.tax_rate) * 3;
        common[MoodCause::Wages.i()] = (c.wage - defs.rules.wage).clamp(-40, 15);
        // A hamlet has no jobs yet; do not blame the governor.
        common[MoodCause::Jobs.i()] = if c.people < 150 {
            0
        } else {
            let idle = self.jobless_percent();
            if idle > 10 { -(idle - 10).min(40) } else { (10 - idle) / 2 }
        };
        let people = c.people.max(1);
        let standard =
            self.buildings.iter().filter_map(|(_, b)| b.house.as_ref()).map(|h| h.tier as i32 * h.people).sum::<i32>()
                / people;
        let mut total = [0; MoodCause::N];
        let mut sum = 0;
        for (_, b) in self.buildings.iter_mut() {
            let Some(h) = b.house.as_mut().filter(|h| h.people > 0) else { continue };
            let mut c = common;
            let foods = Good::ALL.iter().filter(|g| g.is_food() && h.stock[g.i()] > 0).count();
            // Shelters and huts live off the land. Mudbrick homes expect a bazaar.
            c[MoodCause::Hunger.i()] = if h.tier >= 2 && h.hungry { -50 } else { 0 };
            c[MoodCause::Food.i()] = foods.saturating_sub(1).min(2) as i32 * 7;
            c[MoodCause::Faith.i()] =
                (h.services[Service::Faith.i()] > 0) as i32 * 6 + (h.services[Service::Music.i()] > 0) as i32 * 6;
            c[MoodCause::Housing.i()] = (h.tier as i32 - 3).max(0) * 4;
            // Hardship shared is borne; hardship beside comfort is resented.
            c[MoodCause::Envy.i()] = -((standard - h.tier as i32 - 1).max(0) * 12);
            let goal = c.iter().sum::<i32>().clamp(-100, 100);
            let gap = goal - h.mood;
            h.mood += gap.signum() * (1 + gap.abs() / 50);
            sum += h.mood * h.people;
            for (t, v) in total.iter_mut().zip(c) {
                *t += v * h.people;
            }
        }
        self.city.causes = total.map(|t| t / people);
        if self.city.people > 0 {
            self.city.mood = sum / people;
        }
    }

    /// Percent of the full flow of newcomers that the city's name attracts.
    pub fn attraction(&self) -> i32 {
        match self.city.mood {
            20.. => 100,
            10..20 => 80,
            0..10 => 60,
            _ => 0,
        }
    }

    /// Word of the city's mood spreads. A fair name fills vacant houses; under a
    /// foul one the angriest households pack up first.
    fn migrate(&mut self, defs: &Defs) {
        if self.city.mood < -20 && self.day().is_multiple_of(4) {
            let angriest = self
                .buildings
                .iter()
                .filter_map(|(i, b)| Some((b.house.as_ref().filter(|h| h.people > 0)?.mood, i)))
                .min();
            if let Some((_, id)) = angriest {
                self.move_out(defs, id, 4 + self.city.people / 100, false);
            }
        }
        // Between eight families a month and, in a large city, many more.
        let flow = (50 + self.city.people / 8) * self.attraction() / 100;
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

    fn call_ships(&mut self, defs: &Defs) {
        // Ships sail from April to October and call every second month or so.
        if self.date().is_rainy() || !self.day().is_multiple_of(24) {
            return;
        }
        for id in self.buildings.ids() {
            let b = self.buildings.get(id).unwrap();
            if defs.b(b.def).kind == Kind::Dock
                && b.roamer.is_none()
                && self.staffed(defs, b)
                && self.berth(id).is_some()
            {
                let entry = self.map.sea_entry;
                let w = self.spawn(WalkerKind::Merchantman, Some(id), entry, Job::ShipIn);
                self.buildings.get_mut(id).unwrap().roamer = Some(w);
            }
        }
    }

    /// Winters are numbered by the year in which they end.
    pub fn rainfall(&self) -> i32 {
        let d = self.date();
        let winter = d.year + (d.month >= 6) as u32;
        self.scenario.rain.iter().find(|r| r.0 == winter).map_or(100, |r| r.1)
    }

    fn requests(&mut self) {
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
            self.city.favour -= 20;
            let from = self.scenario.demands[a.demand as usize].from.clone();
            self.event(None, EventKind::DemandFailed { from });
        }
        if d.month == 10 && self.rainfall() < 80 {
            self.event(None, EventKind::Drought);
        }
    }

    fn new_month(&mut self, defs: &Defs) {
        self.requests();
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
        let rate = self.city.tax_rate;
        let mut dry = vec![];
        let mut hungry = 0;
        for (_, b) in self.buildings.iter_mut() {
            if let Some(h) = &mut b.house {
                let t = &defs.tiers[h.tier as usize];
                let due = t.tax * rate * 100 / 120 * h.people / t.people;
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
        self.event(None, EventKind::NewMonth);
    }

    /// Current progress towards each goal: name, have, want.
    pub fn progress(&self, defs: &Defs) -> Vec<(String, i64, i64)> {
        let have = |g: &Goal| (g.text.clone(), self.metric(defs, &g.metric, None).unwrap_or(0), g.want);
        self.scenario.goals.iter().map(have).collect()
    }
    /// The first lesson not yet learnt, and its number.
    pub fn lesson(&self, defs: &Defs) -> Option<(usize, &Goal)> {
        self.scenario.lessons.iter().enumerate().find(|(_, g)| self.metric(defs, &g.metric, None).unwrap_or(0) < g.want)
    }

    fn judge(&mut self, defs: &Defs) {
        let p = self.progress(defs);
        if !self.city.won && !p.is_empty() && p.iter().all(|(_, have, want)| have >= want) {
            self.city.won = true;
            self.event(None, EventKind::Won);
        }
        if self.city.debt_months >= 12 || self.city.favour <= 0 {
            self.city.over = true;
            self.event(None, EventKind::Lost);
        }
    }
}
