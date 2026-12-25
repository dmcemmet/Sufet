//! A mission told in stages, each with goals of its own, and the king's loan to a
//! city whose silver has run out.
use crate::*;
use serde::{Deserialize, Serialize};

/// Something to reach on the way: a metric, its target, and how to get there.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Step {
    pub text: String,
    pub metric: String,
    pub want: i64,
    #[serde(default)]
    pub how: String,
}

/// A part of a mission. The last one has no steps: it asks for the goals of the
/// mission itself.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Chapter {
    pub name: String,
    /// What the player reads when it begins. The first has none, since the
    /// briefing has just been read.
    #[serde(default)]
    pub story: String,
    /// Buildings that the player gets when it begins. All that no part names are
    /// there from the start.
    #[serde(default)]
    pub opens: Vec<String>,
    #[serde(default)]
    pub steps: Vec<Step>,
}

/// The stages of this mission, and how far the city has come. Missions made up
/// for a map, free play and old saves have no stages.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Story {
    pub stages: Vec<Chapter>,
    pub at: u8,
    /// The tick when the stage began.
    pub since: u64,
}

/// Silver borrowed from the king, or offered by him.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Loan {
    /// Who lends here. Empty if nobody does.
    pub lender: String,
    /// Shekels on offer, and until when.
    pub offer: i32,
    pub offer_until: u64,
    /// No new offer before this tick.
    pub quiet_until: u64,
    /// Shekels still to be paid back, what is due each year, and when next.
    pub owed: i32,
    pub part: i32,
    pub due: u64,
    /// Lent silver that has not gone back. No income, so the ledger leaves it out.
    pub lent: i32,
}

/// Silver that comes with every new part of a mission, from whoever backs the city.
pub const GRANT: i32 = 600;
const MONTH: u64 = DAYS_PER_MONTH * TICKS_PER_DAY;
/// Years to pay a loan back, and what it costs on top, in percent.
pub const LOAN_YEARS: i32 = 5;
pub const LOAN_COST: i32 = 10;
/// The favour from which a king lends, what a missed payment costs of it, and how
/// low it can bring it: nobody loses the city over a loan alone.
pub const LOAN_FAVOUR: i32 = 50;
pub const LOAN_MISSED: i32 = 4;
pub const LOAN_FLOOR: i32 = 20;
/// The least and the most that is lent.
const LOAN_SUMS: (i32, i32) = (2000, 6000);

impl Loan {
    /// What has to be paid back for a sum, in all.
    pub fn price(sum: i32) -> i32 {
        sum + sum * LOAN_COST / 100
    }
}

impl World {
    /// The stage the city is in, and its number from 0.
    pub fn stage(&self) -> Option<(usize, &Chapter)> {
        let at = self.story.at as usize;
        self.story.stages.get(at).map(|s| (at, s))
    }
    /// Jump to the last part of the mission, where every building may be put up. For
    /// towns that are laid out by a script.
    pub fn open_all(&mut self) {
        self.story.at = self.story.stages.len().saturating_sub(1) as u8;
    }
    /// Whether this part of the mission has a building already.
    pub fn is_open(&self, id: &str) -> bool {
        !self.story.stages.iter().skip(self.story.at as usize + 1).any(|s| s.opens.iter().any(|b| b == id))
    }
    /// What this part has brought that can be used on this map.
    pub fn news<'a>(&self, defs: &'a Defs) -> Vec<&'a BuildingDef> {
        let opens = self.stage().map_or(&[][..], |s| &s.1.opens);
        opens.iter().filter_map(|id| defs.find(id)).map(|i| &defs.buildings[i]).filter(|d| self.usable(d)).collect()
    }
    /// What to do now: the steps of this stage, or the goals of the mission.
    pub fn aims(&self, defs: &Defs) -> Vec<(String, i64, i64)> {
        match self.stage() {
            Some((_, s)) if !s.steps.is_empty() && !self.city.won => {
                let have = |g: &Step| (g.text.clone(), self.metric(defs, &g.metric, None).unwrap_or(0), g.want);
                s.steps.iter().map(have).collect()
            }
            _ => self.progress(defs),
        }
    }
    /// Advice for the first step of this stage that is still open.
    pub fn advice(&self, defs: &Defs) -> Option<&str> {
        let open = |g: &&Step| self.metric(defs, &g.metric, None).unwrap_or(0) < g.want;
        self.stage()?.1.steps.iter().find(open).map(|g| g.how.as_str()).filter(|h| !h.is_empty())
    }
    /// Mistakes in the stages of a mission that has just begun.
    pub fn tale_problems(&self, defs: &Defs) -> Vec<String> {
        let mut bad = vec![];
        let all = &self.story.stages;
        for (i, s) in all.iter().enumerate() {
            let mut say = |what: &str| bad.push(format!("{}, stage '{}': {what}", self.scenario.id, s.name));
            if s.steps.is_empty() != (i + 1 == all.len()) {
                say("only the last has no steps");
            }
            if s.story.is_empty() != (i == 0) {
                say("only the first has no story");
            }
            for b in &s.opens {
                if i == 0 || !self.allows(b) || defs.find(b).is_none() {
                    say(&format!("cannot open '{b}'"));
                }
                if all[..i].iter().any(|t| t.opens.contains(b)) {
                    say(&format!("'{b}' is open already"));
                }
            }
            for g in &s.steps {
                match self.metric(defs, &g.metric, None) {
                    None => say(&format!("no metric '{}'", g.metric)),
                    Some(have) if i == 0 && s.steps.len() == 1 && have >= g.want => say("done before it begins"),
                    _ => {}
                }
                if let Some(b) = g
                    .metric
                    .strip_prefix("count.")
                    .filter(|b| !self.allows(b) || all[i + 1..].iter().any(|t| t.opens.iter().any(|o| o == b)))
                {
                    say(&format!("'{b}' cannot be built yet"));
                }
            }
        }
        bad
    }
    /// Go on to the next stage when all steps are done, with a month between two.
    pub(crate) fn turn_page(&mut self, defs: &Defs) {
        let Some((at, stage)) = self.stage() else { return };
        let rested = at == 0 || self.tick >= self.story.since + MONTH;
        if self.city.won || stage.steps.is_empty() || !rested {
            return;
        }
        if self.aims(defs).iter().all(|(_, have, want)| have >= want) && at + 1 < self.story.stages.len() {
            self.story.at += 1;
            self.story.since = self.tick;
            if !self.loan.lender.is_empty() {
                self.city.money += GRANT;
                self.city.book(|l| l.tribute += GRANT);
            }
            self.event(None, EventKind::NewStage { stage: self.story.at });
        }
    }

    /// Once a month: an offer to a city without silver, or the yearly payment.
    pub(crate) fn settle_loan(&mut self) {
        let l = &mut self.loan;
        if l.offer > 0 && self.tick >= l.offer_until {
            l.offer = 0;
        }
        if l.owed > 0 {
            if self.tick >= l.due {
                self.pay_part();
            }
            return;
        }
        let kind = !l.lender.is_empty() && self.city.favour >= LOAN_FAVOUR;
        if kind && self.city.money <= 0 && l.offer == 0 && self.tick >= l.quiet_until {
            // Enough to get out of debt and pay the wages of a year.
            let sum = self.city.employed * self.city.wage / 10 - self.city.money;
            l.offer = (sum / 500 * 500).clamp(LOAN_SUMS.0, LOAN_SUMS.1);
            l.offer_until = self.tick + 6 * MONTH;
            self.event(None, EventKind::LoanOffered { from: self.loan.lender.clone(), money: self.loan.offer });
        }
    }
    fn pay_part(&mut self) {
        let sum = self.loan.part.min(self.loan.owed);
        if self.city.money < sum {
            let after = (self.city.favour - LOAN_MISSED).max(LOAN_FLOOR);
            self.city.favour = self.city.favour.min(after);
            self.loan.due = self.tick + 6 * MONTH;
            return self.event(None, EventKind::LoanMissed { from: self.loan.lender.clone(), money: sum });
        }
        self.pay_back(sum);
        self.loan.due = self.tick + 12 * MONTH;
        let kind = if self.loan.owed == 0 {
            EventKind::LoanRepaid { from: self.loan.lender.clone() }
        } else {
            EventKind::LoanPart { from: self.loan.lender.clone(), money: sum }
        };
        self.event(None, kind);
    }
    /// The silver goes back, and what it cost is written down as interest.
    fn pay_back(&mut self, sum: i32) {
        self.city.money -= sum;
        self.loan.owed -= sum;
        let cost = sum * LOAN_COST / (100 + LOAN_COST);
        // The last payment clears what rounding has left.
        let cost = if self.loan.owed == 0 { sum - self.loan.lent } else { cost };
        self.loan.lent -= sum - cost;
        self.city.book(|l| l.interest += cost);
        if self.loan.owed == 0 {
            self.loan.quiet_until = self.tick + 12 * MONTH;
        }
    }
    /// Take the loan on offer, or turn it down.
    pub(crate) fn answer_loan(&mut self, take: bool) -> Result<(), Rejected> {
        let sum = std::mem::take(&mut self.loan.offer);
        if sum == 0 {
            return Err(Rejected::NotAvailable);
        }
        if take {
            self.city.money += sum;
            self.loan.lent = sum;
            self.loan.owed = Loan::price(sum);
            self.loan.part = self.loan.owed / LOAN_YEARS;
            self.loan.due = self.tick + 12 * MONTH;
        } else {
            self.loan.quiet_until = self.tick + 12 * MONTH;
        }
        Ok(())
    }
    /// Pay back all that is owed at once.
    pub(crate) fn repay(&mut self) -> Result<(), Rejected> {
        match self.loan.owed {
            0 => Err(Rejected::NotAvailable),
            sum if self.city.money < sum => Err(Rejected::NotEnoughMoney),
            sum => {
                self.pay_back(sum);
                self.event(None, EventKind::LoanRepaid { from: self.loan.lender.clone() });
                Ok(())
            }
        }
    }
}
