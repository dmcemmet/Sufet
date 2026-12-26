//! Gifts, requests, demands and tribute.
use super::*;

impl World {
    /// How many loads of a good make a decent gift, and what the next one would add to
    /// their regard.
    pub fn present(&self, defs: &Defs, nation: usize, good: Good) -> (i32, i32) {
        let price = |p: &Partner| p.buys.iter().find(|o| o.good == good).map(|o| o.price);
        let p = &defs.partners[nation];
        let usual = || defs.partners.iter().filter_map(price).max().unwrap_or(60);
        let loads = (GIFT_WORTH + price(p).unwrap_or_else(usual) - 1) / price(p).unwrap_or_else(usual).max(1);
        let makes = p.sells.iter().any(|o| o.good == good);
        let first = match (price(p), makes) {
            (Some(_), _) => WANTED,
            (None, false) => STRANGE,
            (None, true) => OWN_WARES,
        };
        (loads.clamp(1, GIFT_LOADS), first * (4 - self.city.relations[nation].gifts).max(0) / 4)
    }

    /// What the next gift of silver would add to their regard.
    pub fn silver_gift(&self, nation: usize) -> i32 {
        (14 - 4 * self.city.relations[nation].gifts).max(0)
    }

    pub(crate) fn give_goods(&mut self, defs: &Defs, id: &str, good: Good) -> Result<(), Rejected> {
        let i = self.may_give(defs, id)?;
        let (loads, worth) = self.present(defs, i, good);
        self.take_from_stores(defs, good, loads * LOAD)?;
        self.pleased(defs, i, worth);
        Ok(())
    }

    /// The nation of this name, if it would take one more gift.
    pub(super) fn may_give(&self, defs: &Defs, id: &str) -> Result<usize, Rejected> {
        let i = self.nation(defs, id)?;
        let r = &self.city.relations[i];
        if r.stance == Stance::Distant {
            Err(Rejected::NotAvailable)
        } else if r.gifts >= 4 {
            Err(Rejected::EnoughGifts)
        } else {
            Ok(i)
        }
    }

    pub(super) fn pleased(&mut self, defs: &Defs, i: usize, worth: i32) {
        self.city.relations[i].gifts += 1;
        self.warm(i, worth);
        // A colony that broke away can be won back with presents.
        if self.is_colony(i) && self.city.relations[i].regard >= FORGOTTEN {
            self.city.relations[i].revolt = false;
        }
        if self.city.relations[i].stance == Stance::Rival && self.city.relations[i].regard >= PEACE {
            self.turn(defs, i, Stance::Friend);
        }
    }

    pub(crate) fn gift(&mut self, defs: &Defs, id: &str) -> Result<(), Rejected> {
        let i = self.may_give(defs, id)?;
        self.pay(GIFT, |l| l.tribute -= GIFT)?;
        self.pleased(defs, i, self.silver_gift(i));
        Ok(())
    }

    /// A gift to the king, which makes up for a demand that was missed.
    pub(crate) fn homage(&mut self) -> Result<(), Rejected> {
        if self.tick < self.homage_after {
            return Err(Rejected::EnoughGifts);
        }
        self.pay(HOMAGE, |l| l.tribute -= HOMAGE)?;
        self.please_king(HOMAGE_FAVOUR);
        self.homage_after = self.in_months(HOMAGE_MONTHS);
        Ok(())
    }

    pub(crate) fn please_king(&mut self, by: i32) {
        self.city.favour = (self.city.favour + by).min(100);
    }
    /// Whether this city answers to a king whose favour counts.
    pub fn has_king(&self) -> bool {
        let s = &self.scenario;
        !s.demands.is_empty() || s.goals.iter().any(|g| g.metric == "favour")
    }

    /// Whether we demand things of this nation. Rivals, and those who do not like us,
    /// are never asked: they yield to force or not at all.
    pub fn demands(&self, nation: usize) -> bool {
        let r = &self.city.relations[nation];
        r.stance == Stance::Rival || Esteem::of(r.regard) < Esteem::Even
    }

    /// The soldiers at home who can stand behind a demand.
    pub fn guard(&self) -> i32 {
        self.own_companies().filter(|c| !c.away).map(|c| c.men).sum()
    }

    /// Whether this nation has too few men to refuse what we demand.
    pub fn fears_us(&self, defs: &Defs, nation: usize) -> bool {
        self.guard() >= self.might(defs, nation).max(1)
    }

    /// The regard at which they grant what a friend grants at this one.
    pub fn regard_to_grant(&self, nation: usize, regard: i32) -> i32 {
        match self.city.relations[nation].stance {
            // A vassal does as he is told, unless he hates it.
            Stance::Vassal => (regard - 40).max(0),
            _ => regard,
        }
    }

    /// Whether they would grant a favour that needs this much regard, or give in to
    /// a demand for it.
    pub fn grants(&self, defs: &Defs, nation: usize, regard: i32) -> Result<(), Rejected> {
        let r = &self.city.relations[nation];
        let demand = self.demands(nation);
        if r.revolt || matches!(r.stance, Stance::Lord | Stance::Distant) || demand && regard >= GIVES_AID {
            return Err(Rejected::NotAvailable);
        }
        if demand && !self.fears_us(defs, nation) {
            Err(Rejected::Unafraid)
        } else if !demand && r.regard < self.regard_to_grant(nation, regard) {
            Err(Rejected::LowRegard)
        } else if self.tick < r.ask_after {
            Err(Rejected::AskedLately)
        } else {
            Ok(())
        }
    }

    pub(crate) fn ask(&mut self, defs: &Defs, id: &str, good: Good) -> Result<(), Rejected> {
        let i = self.nation(defs, id)?;
        if !defs.partners[i].sells.iter().any(|o| o.good == good) {
            return Err(Rejected::NotAvailable);
        }
        self.grants(defs, i, if good.is_food() { GIVES_FOOD } else { GIVES_GOODS })?;
        if self.unload(defs, good, ASKED_LOADS) == 0 {
            return Err(Rejected::NoRoom);
        }
        self.granted(i, ASKED_GOODS);
        Ok(())
    }

    /// The silver they would send if we asked.
    pub fn purse(&self, defs: &Defs, nation: usize) -> i32 {
        defs.partners[nation].wealth * PURSE
    }

    pub(crate) fn ask_silver(&mut self, defs: &Defs, id: &str) -> Result<(), Rejected> {
        let i = self.nation(defs, id)?;
        self.grants(defs, i, GIVES_GOODS)?;
        let money = self.purse(defs, i);
        self.gain(money, |l| l.tribute += money);
        self.granted(i, ASKED_SILVER);
        Ok(())
    }

    /// What a request costs in regard. A demand costs more.
    pub fn asking_costs(&self, nation: usize, cost: i32) -> i32 {
        if self.demands(nation) { cost + DEMANDED } else { cost }
    }

    /// They gave us something. It costs regard.
    pub(super) fn granted(&mut self, i: usize, cost: i32) {
        let cost = self.asking_costs(i, cost);
        self.city.relations[i].ask_after = self.tick + TICKS_PER_YEAR;
        self.warm(i, -cost);
    }

    /// Those who like us send something of what they make, unasked.
    pub(super) fn send_present(&mut self, defs: &Defs, i: usize) {
        let r = &self.city.relations[i];
        let fond = matches!(r.stance, Stance::Friend | Stance::Vassal) && !r.revolt && r.regard >= GIVES_GOODS;
        if !fond || self.rng.below(100) >= PRESENTS {
            return;
        }
        let most = if Esteem::of(r.regard) == Esteem::Dear { 4 } else { 2 };
        // Something at random, or the next thing on their list that we have room for.
        let p = &defs.partners[i];
        let first = self.rng.below(p.sells.len().max(1) as u32) as usize;
        for o in p.sells.iter().cycle().skip(first).take(p.sells.len()) {
            let loads = self.unload(defs, o.good, most);
            if loads > 0 {
                self.event(None, EventKind::PresentCame { nation: p.name.clone(), good: o.good, loads });
                return;
            }
        }
    }

    /// Ask for soldiers to help hold the city.
    pub(crate) fn ask_aid(&mut self, defs: &Defs, id: &str) -> Result<(), Rejected> {
        let i = self.nation(defs, id)?;
        if self.city.threats.is_empty() && !self.city.fighting {
            return Err(Rejected::NoDanger);
        }
        self.grants(defs, i, GIVES_AID)?;
        let home = self.buildings.iter().find(|(_, b)| defs.b(b.def).kind == Kind::Barracks).map(|b| b.0);
        let home = home.ok_or(Rejected::NeedsBarracks)?;
        let stay = self.tick + GUEST_DAYS * TICKS_PER_DAY;
        let friends = self.enlist(Troop::Spearmen, home, GUESTS.min(self.might(defs, i)));
        (friends.morale, friends.guests) = (100, Some((i as u8, stay)));
        self.city.relations[i].ask_after = self.tick + TICKS_PER_YEAR;
        self.warm(i, -ASKED_AID);
        self.event(None, EventKind::AidCame { nation: defs.partners[i].name.clone() });
        Ok(())
    }

    pub(crate) fn pay_tribute(&mut self, defs: &Defs, id: &str) -> Result<(), Rejected> {
        let i = self.nation(defs, id)?;
        let owed = self.city.relations[i].owed;
        if owed == 0 {
            return Err(Rejected::NothingThere);
        }
        self.pay(owed, |l| l.tribute -= owed)?;
        self.city.relations[i].owed = 0;
        self.warm(i, TRIBUTE_PAID);
        Ok(())
    }
}
