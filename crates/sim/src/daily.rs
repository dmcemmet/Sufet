//! What happens when a day, a month or a year turns.
use crate::*;
mod homes;
mod industry;
mod labour;
mod mood;
mod risks;
pub use risks::RISK_FULL;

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
        self.look_for_the_asked(defs);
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

    /// Winters are numbered by the year in which they end.
    pub fn rainfall(&self) -> i32 {
        let d = self.date();
        let winter = d.year + (d.month >= 6) as u32;
        self.scenario.rain.iter().find(|r| r.0 == winter).map_or(100, |r| r.1)
            * if self.blessed(God::Baal) { 120 } else { 100 }
            / 100
    }

    /// A word about a request that is still open: when a third of the time is gone, when two
    /// thirds are, and in the last month.
    fn reminder(&self, a: &Asked) -> Option<EventKind> {
        let d = &self.scenario.demands[a.demand as usize];
        let (all, months) = (d.months as u64, self.months_until(a.due));
        let now = months < all && (months == 1 || months == all / 3 || months == all - all / 3);
        now.then(|| EventKind::DemandWaits { from: d.from.clone(), good: d.good, loads: d.loads, months })
    }

    /// A demand is made. Whoever has the goods already is told so at once, not once more.
    pub(crate) fn make_demand(&mut self, defs: &Defs, demand: usize) {
        let d = &self.scenario.demands[demand];
        let kind = EventKind::Demanded { from: d.from.clone(), good: d.good, loads: d.loads };
        let ready = self.at_hand(defs, d.good) >= d.loads * LOAD;
        let due = self.in_months(d.months);
        self.city.asked.push(Asked { demand: demand as u16, due, ready });
        self.event(None, kind);
    }
    /// Tell the player when the stores come to hold what somebody waits for. It is told
    /// again only after half of it has gone, not whenever a load comes and goes.
    fn look_for_the_asked(&mut self, defs: &Defs) {
        for i in 0..self.city.asked.len() {
            let Asked { demand, ready, .. } = self.city.asked[i];
            let d = &self.scenario.demands[demand as usize];
            let (have, want) = (self.at_hand(defs, d.good), d.loads * LOAD);
            if !ready && have >= want {
                let kind = EventKind::DemandReady { from: d.from.clone(), good: d.good, loads: d.loads };
                self.event(None, kind);
                self.city.asked[i].ready = true;
            } else if ready && have * 2 < want {
                self.city.asked[i].ready = false;
            }
        }
    }

    fn requests(&mut self, defs: &Defs) {
        let d = self.date();
        for i in 0..self.scenario.demands.len() {
            let r = &self.scenario.demands[i];
            if r.year == d.year && r.month == d.month {
                self.make_demand(defs, i);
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
        let waits: Vec<EventKind> = self.city.asked.iter().filter_map(|a| self.reminder(a)).collect();
        for kind in waits {
            self.event(None, kind);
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
        self.pay_wages(defs);
        self.settle_loan();
        self.assess_taxes(defs);
        // A new city has had no winter yet to fill them.
        let settled = self.tick > TICKS_PER_YEAR / 4;
        let low = |b: &Building| settled && matches!(defs.b(b.def).kind, Kind::Cistern { .. }) && b.water < 50;
        let dry: Vec<Pos> = self.buildings.iter().filter(|(_, b)| low(b)).map(|(_, b)| b.at).collect();
        for at in dry {
            self.event(Some(at), EventKind::CisternDry);
        }
        let hungry = self.buildings.iter().filter(|(_, b)| b.house.as_ref().is_some_and(|h| h.hungry)).count();
        if hungry >= 3 {
            self.event(None, EventKind::Hungry);
        }
        let food = Good::foods().map(|g| self.stored(defs, g)).sum();
        self.city.history.push(Month {
            tick: self.tick,
            people: self.city.people,
            money: self.city.money,
            mood: self.city.mood,
            jobless: self.jobless_percent(),
            food,
        });
        // Said when the last inhabitant leaves, and again a year before the end.
        if matches!(self.city.empty_months(), 1 | 12) {
            let homes = !self.vacancies(defs).is_empty();
            self.event(None, if homes { EventKind::Deserted } else { EventKind::NoHomes });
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
        self.scenario.goals.iter().map(|g| self.towards(defs, &g.text, &g.metric, g.want)).collect()
    }
    /// Something to reach: its name, how far the city is, and the target. Wares are
    /// counted in loads, though the data and `metric` count units.
    pub(crate) fn towards(&self, defs: &Defs, text: &str, metric: &str, want: i64) -> (String, i64, i64) {
        let unit = metric_unit(metric);
        (text.into(), self.metric(defs, metric, None).unwrap_or(0) / unit, want / unit)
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
