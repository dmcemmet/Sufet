//! Once a month: opinions drift, tribute falls due, and nations make up their minds.
use super::*;

impl World {
    /// Once a month: opinions drift, tribute falls due, and rivals take the field.
    pub(crate) fn affairs(&mut self, defs: &Defs) {
        let date = self.date();
        let soldiers = self.soldiers();
        let rich = self.city.money > 8000 || self.city.people > 600;
        for i in 0..defs.partners.len() {
            if !self.knows(defs, i) {
                continue;
            }
            let weak = soldiers * 2 < self.might(defs, i);
            let (lively, colony) = (self.scenario.lively, self.is_colony(i));
            if colony && date.month == 11 {
                self.weigh_colony(i);
            }
            let r = &mut self.city.relations[i];
            r.hurt = (r.hurt - 2).max(0);
            if date.month == 0 {
                r.gifts = 0;
            }
            let rest = match r.stance {
                Stance::Friend => 50,
                Stance::Rival if lively && rich && weak => 0,
                // A wrong is not forgotten until it is avenged, or paid for in gifts.
                Stance::Rival if r.provoked => r.regard,
                Stance::Rival => 35,
                // No one likes to be a vassal, least of all to the weak.
                // A colony goes by how it was treated, once a year.
                Stance::Vassal if colony => r.regard,
                Stance::Vassal if weak => 0,
                Stance::Vassal => 35,
                Stance::Lord | Stance::Distant => r.regard,
            };
            r.regard += (rest - r.regard).signum();
            self.tribute(defs, i, date.month);
            let r = &self.city.relations[i];
            match r.stance {
                Stance::Friend if r.regard < COLD => self.turn(defs, i, Stance::Rival),
                Stance::Vassal if r.regard < REVOLT && !r.revolt => {
                    self.city.relations[i].revolt = true;
                    self.event(None, EventKind::Revolt { nation: defs.partners[i].name.clone() });
                }
                _ => {}
            }
            self.declare(defs, i, date);
            let trading = self.city.routes[i].open && self.city.relations[i].stance == Stance::Friend;
            if (lively || colony || trading) && date.year > 0 {
                self.plead(defs, i, date);
                self.send_present(defs, i);
            }
        }
        let tick = self.tick;
        let quiet = self.city.threats.is_empty() && !self.city.fighting;
        let gone: Vec<u16> = self
            .city
            .companies
            .iter()
            .filter(|c| c.guests.is_some_and(|g| quiet && g.1 <= tick))
            .map(|c| c.id)
            .collect();
        for id in gone {
            let _ = self.disband(defs, id);
        }
    }

    pub(super) fn tribute(&mut self, defs: &Defs, i: usize, month: u8) {
        let p = &defs.partners[i];
        let r = &mut self.city.relations[i];
        match (r.stance, month) {
            (Stance::Vassal, 0) if !r.revolt => {
                let money = p.wealth * 120;
                self.gain(money, |l| l.tribute += money);
                self.event(None, EventKind::TributePaid { nation: p.name.clone(), money });
            }
            (Stance::Lord, 0) => {
                r.owed += p.wealth * 80;
                let money = r.owed;
                self.event(None, EventKind::TributeDue { nation: p.name.clone(), money });
            }
            // Half a year late: patience is at an end.
            (Stance::Lord, 6) if r.owed > 0 => {
                r.regard = (r.regard - 25).max(0);
                r.provoked |= r.regard < HOSTILE;
            }
            _ => {}
        }
    }

    /// An angry rival, or an overlord who is not paid, raises an army.
    pub(super) fn declare(&mut self, defs: &Defs, i: usize, date: Date) {
        if self.fortunes.peace {
            return;
        }
        let r = &self.city.relations[i];
        let hostile = matches!(r.stance, Stance::Rival | Stance::Lord) && r.regard < HOSTILE;
        if !hostile || !(r.provoked || self.scenario.lively && date.year >= 2 && r.stance == Stance::Rival) {
            return;
        }
        let chance = if r.provoked { 30 } else { (HOSTILE - r.regard) / 3 };
        let coming = (0..self.city.threats.len()).any(|t| self.foe_of(defs, self.city.threats[t].raid).is_some());
        if coming || self.city.fighting || self.rng.below(100) as i32 >= chance {
            return;
        }
        let p = &defs.partners[i];
        let men = (self.might(defs, i) / 2).min(10 + self.city.people / 40).clamp(6, 48);
        const NOTICE: u32 = 5;
        let when = date.year * 12 + date.month as u32 + NOTICE;
        self.scenario.raids.push(Raid {
            year: when / 12,
            month: (when % 12) as u8,
            from: p.name.clone(),
            men,
            ransom: men * 40,
            text: "They want tribute every year, and mean to have it from the governor's own hand.".into(),
            nation: Some(p.id.clone()),
        });
        let raid = self.scenario.raids.len() as u16 - 1;
        let due = self.in_months(NOTICE);
        self.city.threats.push(Threat { raid, due });
        self.event(None, EventKind::RaidSeen { from: p.name.clone(), men });
    }

    /// Friends and vassals ask for help now and then; rivals ask without the please.
    pub(super) fn plead(&mut self, defs: &Defs, i: usize, date: Date) {
        let r = &self.city.relations[i];
        // Where there is peace, a rival has nothing to threaten with.
        let mute =
            matches!(r.stance, Stance::Lord | Stance::Distant) || self.fortunes.peace && r.stance == Stance::Rival;
        if mute || r.revolt || self.rng.below(100) > 1 {
            return;
        }
        let open = |a: &Asked| self.scenario.demands[a.demand as usize].nation.is_some();
        if self.city.asked.iter().any(open) {
            return;
        }
        let p = &defs.partners[i];
        let known: Vec<Good> = p.buys.iter().map(|o| o.good).filter(|g| self.city.made[g.i()] > 0).collect();
        let Some(good) = self.rng.pick(&known) else { return };
        let loads = 2 + self.rng.below(4) as i32;
        const MONTHS_GIVEN: u32 = 10;
        let text = if r.stance == Stance::Rival {
            "Send it, or they will come and take it."
        } else {
            "They are in need, and will remember who helped."
        };
        self.scenario.demands.push(Demand {
            year: date.year,
            month: date.month,
            from: p.name.clone(),
            good,
            loads,
            months: MONTHS_GIVEN,
            pay: 0,
            text: text.into(),
            nation: Some(p.id.clone()),
        });
        let due = self.in_months(MONTHS_GIVEN);
        self.city.asked.push(Asked { demand: self.scenario.demands.len() as u16 - 1, due });
        self.event(None, EventKind::Demanded { from: p.name.clone(), good, loads });
    }

    /// A request from a nation was met, or not. Returns false for any other request.
    pub(crate) fn answered(&mut self, defs: &Defs, demand: &Demand, met: bool) -> bool {
        let Some(id) = &demand.nation else { return false };
        let Some(i) = defs.partner(id) else { return false };
        self.warm(i, if met { 15 } else { -15 });
        if !met && self.city.relations[i].stance == Stance::Rival {
            self.city.relations[i].provoked = true;
        }
        true
    }
}
