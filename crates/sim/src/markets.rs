//! Prices that rise and fall. A scenario says when, where and why; the player
//! hears of it when it begins, and it lasts long enough to act on.
use crate::*;
use serde::{Deserialize, Serialize};

fn usual() -> i32 {
    100
}
/// A season in which a good is worth more, or less, than usual.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Market {
    /// Years after the start, and the month (0 = January).
    pub year: u32,
    pub month: u8,
    /// How long it lasts.
    pub months: u32,
    pub good: Good,
    /// Percent of the usual price, whether one buys or sells.
    #[serde(default = "usual")]
    pub price: i32,
    /// Percent of the loads that are usually wanted and offered.
    #[serde(default = "usual")]
    pub loads: i32,
    /// The partners it touches. Empty means all.
    #[serde(default)]
    pub partners: Vec<String>,
    /// What has happened.
    pub text: String,
}
impl Market {
    fn from(&self) -> u32 {
        self.year * 12 + self.month as u32
    }
    /// The first month in which all is as usual again.
    fn until(&self) -> u32 {
        self.from() + self.months
    }
    fn touches(&self, partner: &str, good: Good) -> bool {
        self.good == good && (self.partners.is_empty() || self.partners.iter().any(|p| p == partner))
    }
    /// Whether it is worse than usual for a city that sells.
    pub fn is_bad(&self) -> bool {
        self.price * self.loads < 100 * 100
    }
}
impl Date {
    /// Months since the start.
    pub fn months(self) -> u32 {
        self.year * 12 + self.month as u32
    }
}

impl World {
    /// What is out of the usual now, and the months it will still last.
    pub fn markets(&self) -> impl Iterator<Item = (&Market, u32)> {
        let now = self.date().months();
        let on = move |m: &&Market| (m.from()..m.until()).contains(&now);
        self.fortunes.markets.iter().filter(on).map(move |m| (m, m.until() - now))
    }
    /// Percent of the usual price and of the usual loads for a good at a partner.
    pub fn market(&self, partner: &str, good: Good) -> (i32, i32) {
        let on = self.markets().filter(|(m, _)| m.touches(partner, good));
        on.fold((100, 100), |(p, l), (m, _)| (p * m.price / 100, l * m.loads / 100))
    }
    /// Once a month: spread the word.
    pub(crate) fn hear_of_markets(&mut self) {
        let now = self.date().months();
        let news: Vec<EventKind> = self
            .fortunes
            .markets
            .iter()
            .filter_map(|m| {
                let (good, text) = (m.good, m.text.clone());
                if m.from() == now {
                    Some(EventKind::MarketTurned { good, text, bad: m.is_bad() })
                } else {
                    (m.until() == now).then_some(EventKind::MarketSettled { good })
                }
            })
            .collect();
        for n in news {
            self.event(None, n);
        }
    }
}
