//! Silver: what is paid and received, and how it is written down.
use crate::*;

impl World {
    /// Pay for something, if the city has the silver. `book` enters it in a ledger.
    pub(crate) fn pay(&mut self, cost: i32, book: impl Fn(&mut Ledger)) -> Result<(), Rejected> {
        self.afford(cost)?;
        self.lose(cost, book);
        Ok(())
    }
    pub(crate) fn afford(&self, cost: i32) -> Result<(), Rejected> {
        if self.city.money < cost { Err(Rejected::NotEnoughMoney) } else { Ok(()) }
    }
    /// Silver goes, whether there is enough or not.
    pub(crate) fn lose(&mut self, sum: i32, book: impl Fn(&mut Ledger)) {
        self.gain(-sum, book);
    }
    pub(crate) fn gain(&mut self, sum: i32, book: impl Fn(&mut Ledger)) {
        self.city.money += sum;
        self.city.book(book);
    }
    /// The cost of building, clearing and other works of the city.
    pub(crate) fn spend(&mut self, cost: i32) {
        self.lose(cost, |l| l.building += cost);
    }

    /// Once a month: wages, and interest for a city in debt.
    pub(crate) fn pay_wages(&mut self, defs: &Defs) {
        let c = &mut self.city;
        c.wage_part += c.employed * c.wage * 10 / 12;
        let wages = c.wage_part / 100;
        c.wage_part -= wages * 100;
        self.lose(wages, |l| l.wages += wages);
        if self.city.money < 0 {
            let interest = -self.city.money / 120;
            self.lose(interest, |l| l.interest += interest);
        }
        let c = &mut self.city;
        c.debt_months = if c.money < -defs.rules.debt_limit { c.debt_months + 1 } else { 0 };
        if c.debt_months == 1 {
            self.event(None, EventKind::Debt);
        }
    }
    /// Once a month: what each household owes the clerk.
    pub(crate) fn assess_taxes(&mut self, defs: &Defs) {
        let rate = self.city.tax_rate;
        let rule: i32 = 100
            + self.boons(defs).map(|b| if let Boon::Rule(n) = b { n } else { 0 }).sum::<i32>()
            + self.gifts(defs).map(|g| if let Gift::Rule(n) = g { n } else { 0 }).sum::<i32>();
        // People pay more gladly where it is pleasant to live.
        let desire: Vec<i32> = self.buildings.iter().map(|(_, b)| self.house_desire(b).clamp(-20, 20)).collect();
        for ((_, b), desire) in self.buildings.iter_mut().zip(desire) {
            let Some(h) = &mut b.house else { continue };
            let t = &defs.tiers[h.tier as usize];
            let due = t.tax * rate * 100 / 120 * h.people / t.people * (100 + desire) / 100 * rule / 100;
            // Households can owe at most a year.
            h.tax_due = (h.tax_due + due).min(due * 12);
        }
    }
}
