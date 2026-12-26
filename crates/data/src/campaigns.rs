//! Campaigns: sets of missions, and the charts they are laid out on.
// words: none
use serde::Deserialize;
use std::collections::BTreeSet;

/// Degrees east and north.
type Degrees = (f32, f32);

/// `campaigns.ron`. A game may do without.
#[derive(Clone, Default, Deserialize)]
pub struct Campaigns {
    pub charts: Vec<Chart>,
    pub campaigns: Vec<Campaign>,
}
/// A sheet of the known world.
#[derive(Clone, Deserialize)]
pub struct Chart {
    pub id: String,
    /// The pictures of it: the sheet itself, and a smaller one for the World page.
    pub image: String,
    pub map: String,
    /// What it covers, from west to east and from south to north.
    pub lon: Degrees,
    pub lat: Degrees,
    /// Other towns, for the traveller's eye: name, place, the side of the label,
    /// and the year BCE they were founded.
    pub towns: Vec<(String, f32, f32, i32, u32)>,
}
#[derive(Clone, Deserialize)]
pub struct Campaign {
    pub id: String,
    pub name: String,
    pub age: String,
    /// How hard it is, from 1 to `HARDEST`.
    pub hard: u8,
    pub chart: String,
    pub about: String,
    /// Said when every mission is won.
    pub end: String,
    pub sites: Vec<Site>,
}
/// A mission as a place on the chart.
#[derive(Clone, Deserialize)]
pub struct Site {
    /// The scenario.
    pub id: String,
    pub name: String,
    pub at: Degrees,
    /// Open once any of these is won. Empty means open from the start.
    #[serde(default)]
    pub after: Vec<String>,
    /// Points the way there passes, where a straight line would cross the land.
    #[serde(default)]
    pub by: Vec<Degrees>,
    /// Where the label goes, from the mark: -1 left, 1 right.
    pub side: i32,
    /// Where the city lies in truth, if its mark stands beside it.
    #[serde(default)]
    pub seat: Option<Degrees>,
    /// What brings the governor here.
    pub call: String,
    /// What has become of the place when the mission is won.
    #[serde(default)]
    pub won: String,
}
pub const HARDEST: u8 = 5;

/// The Levant to Carthage, for a game that names no chart.
impl Default for Chart {
    fn default() -> Chart {
        let own = |s: &str| s.to_string();
        let (id, image, map) = (own("east"), own("chart"), own("map"));
        Chart { id, image, map, lon: (7.5, 37.5), lat: (29.5, 41.5), towns: vec![] }
    }
}

impl Chart {
    pub fn holds(&self, (lon, lat): Degrees) -> bool {
        (self.lon.0..=self.lon.1).contains(&lon) && (self.lat.0..=self.lat.1).contains(&lat)
    }
}
impl Site {
    /// Whatever has been won stays open, even if the way there has changed since.
    pub fn open(&self, done: &BTreeSet<String>) -> bool {
        done.contains(&self.id) || self.after.is_empty() || self.after.iter().any(|a| done.contains(a))
    }
    /// Whether a town would lie under this mark.
    pub fn near(&self, (lon, lat): Degrees) -> bool {
        (self.at.0 - lon).hypot(self.at.1 - lat) < 0.6
    }
}
impl Campaign {
    pub fn site(&self, id: &str) -> Option<&Site> {
        self.sites.iter().find(|s| s.id == id)
    }
    pub fn won(&self, done: &BTreeSet<String>) -> usize {
        self.sites.iter().filter(|s| done.contains(&s.id)).count()
    }
    /// The first city that waits for its governor.
    pub fn next(&self, done: &BTreeSet<String>) -> Option<&Site> {
        self.sites.iter().find(|s| s.open(done) && !done.contains(&s.id))
    }
}
impl Campaigns {
    /// The campaign that a scenario belongs to.
    pub fn of(&self, scenario: &str) -> Option<&Campaign> {
        self.campaigns.iter().find(|c| c.site(scenario).is_some())
    }
    pub fn chart(&self, id: &str) -> Option<&Chart> {
        self.charts.iter().find(|c| c.id == id)
    }
    /// Where a city lies, if a campaign says so.
    pub fn seat(&self, scenario: &str) -> Option<Degrees> {
        self.of(scenario)?.site(scenario).map(|s| s.seat.unwrap_or(s.at))
    }
    pub(crate) fn problems(&self, known: impl Fn(&str) -> bool) -> Vec<String> {
        let mut bad: Vec<String> = vec![];
        for c in &self.charts {
            let off = c.towns.iter().filter(|t| !c.holds((t.1, t.2)));
            bad.extend(off.map(|t| format!("{} lies off the chart '{}'", t.0, c.id)));
        }
        let mut seen = BTreeSet::new();
        for c in &self.campaigns {
            if self.chart(&c.chart).is_none() {
                bad.push(format!("the campaign {} is drawn on '{}', which is no chart", c.id, c.chart));
            }
            if !(1..=HARDEST).contains(&c.hard) {
                bad.push(format!("the campaign {} is {} hard, of {HARDEST}", c.id, c.hard));
            }
            // Win what is open until nothing more opens.
            let mut done = BTreeSet::new();
            while let Some(s) = c.next(&done) {
                done.insert(s.id.clone());
            }
            for s in &c.sites {
                if !done.contains(&s.id) {
                    bad.push(format!("no way leads to {} in the campaign {}", s.id, c.id));
                }
                if self.chart(&c.chart).is_some_and(|x| !x.holds(s.at)) {
                    bad.push(format!("{} lies off the chart '{}'", s.id, c.chart));
                }
                if !known(&s.id) {
                    bad.push(format!("the campaign {} goes to '{}', which is no scenario", c.id, s.id));
                }
                if !seen.insert(&s.id) {
                    bad.push(format!("'{}' is a place in two campaigns", s.id));
                }
                bad.extend(
                    s.after
                        .iter()
                        .filter(|a| c.site(a).is_none())
                        .map(|a| format!("{} opens after '{a}', which is not in the campaign {}", s.id, c.id)),
                );
            }
        }
        bad
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Pack;

    fn ours() -> Campaigns {
        Pack::ours().unwrap().voyages.clone()
    }
    #[test]
    fn what_was_won_opens_the_next_and_stays_open() {
        let all = ours();
        let old = BTreeSet::from(["byblos".to_string(), "sidon".to_string()]);
        let c = all.of("sidon").unwrap();
        assert!(c.site("sidon").unwrap().open(&old) && !c.site("tyre_siege").unwrap().open(&old));
        assert_eq!((c.won(&old), c.next(&old).unwrap().id.as_str()), (2, "sarepta"));
        // Arwad and Kition each lead west.
        for one in ["arwad", "kition"] {
            assert!(c.site("carthage").unwrap().open(&BTreeSet::from([one.to_string()])));
        }
    }
    #[test]
    fn campaigns_grow_harder_and_none_waits_for_another() {
        let all = ours();
        assert!(all.campaigns.is_sorted_by_key(|c| c.hard));
        assert!(all.campaigns.iter().all(|c| c.sites[0].after.is_empty()));
    }
    #[test]
    fn mistakes_in_a_campaign_are_named() {
        type Spoil = fn(&mut Campaigns);
        let spoil = |f: Spoil| {
            let mut all = ours();
            f(&mut all);
            all.problems(|id| id != "nowhere").join("; ")
        };
        assert_eq!(spoil(|_| {}), "");
        let all: [(Spoil, &str); 8] = [
            (|c| c.campaigns[1].chart = "moon".into(), "no chart"),
            (|c| c.campaigns[1].hard = 9, "is 9 hard"),
            (|c| c.campaigns[1].sites[0].id = "nowhere".into(), "no scenario"),
            (|c| c.campaigns[1].sites[0].id = "byblos".into(), "a place in two"),
            (|c| c.campaigns[1].sites[2].after = vec!["byblos".into()], "not in the campaign"),
            (|c| c.campaigns[1].sites[0].after = vec!["thebes".into()], "no way leads to"),
            (|c| c.campaigns[1].sites[0].at = (90.0, 0.0), "off the chart"),
            (|c| c.charts[0].towns[0].1 = 90.0, "off the chart"),
        ];
        for (f, said) in all {
            assert!(spoil(f).contains(said), "{said}: {}", spoil(f));
        }
    }

    #[test]
    fn every_mission_of_ours_is_begun_and_ended_with_words_of_its_own() {
        let all = ours();
        let mut said = std::collections::BTreeSet::new();
        for s in all.campaigns.iter().flat_map(|c| &c.sites) {
            assert!(!s.call.is_empty() && !s.won.is_empty(), "{} says nothing", s.id);
            assert!(said.insert(&s.call) && said.insert(&s.won), "{} repeats another", s.id);
        }
    }
}
