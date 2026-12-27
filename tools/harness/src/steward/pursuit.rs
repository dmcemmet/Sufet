//! Goals beyond people, silver and safety: goods to sell, buildings to have,
//! ships and voyages. Each is taken apart into what it needs.
use super::*;

/// What a trade is made of: the good, then workplaces and how many of each, the
/// first ones first, and what may be bought to keep them busy.
type Chain = (Good, &'static [(&'static str, i32)], &'static [(Good, i32)]);
const CHAINS: &[Chain] = &[
    (
        Good::Linen,
        &[("flax_field", 1), ("linen_weaver", 1), ("flax_field", 2), ("linen_weaver", 2)],
        &[(Good::Flax, 800)],
    ),
    (Good::Cloth, &[("sheepfold", 2), ("weaver", 2), ("sheepfold", 4), ("weaver", 4)], &[(Good::Wool, 1600)]),
    (
        Good::Purple,
        &[
            ("murex_landing", 1),
            ("weaver", 1),
            ("dyeworks", 1),
            ("sheepfold", 1),
            ("murex_landing", 2),
            ("dyeworks", 2),
        ],
        &[(Good::Wool, 800), (Good::Cloth, 600)],
    ),
    (
        Good::Robes,
        &[("murex_landing", 1), ("weaver", 1), ("dyeworks", 1), ("sheepfold", 1), ("robe_maker", 1)],
        &[(Good::Wool, 800), (Good::Cloth, 600), (Good::Purple, 100)],
    ),
    (Good::Bronze, &[("copper_mine", 1), ("foundry", 1)], &[(Good::Copper, 800), (Good::Tin, 200)]),
    (
        Good::Iron,
        &[("woodcutters", 1), ("iron_mine", 1), ("bloomery", 1), ("iron_mine", 2), ("bloomery", 2), ("iron_mine", 3)],
        &[(Good::IronOre, 800), (Good::Cedar, 400)],
    ),
    (
        Good::Barley,
        &[("barley_farm", 6), ("granary", 3), ("barley_farm", 12), ("granary", 4), ("barley_farm", 16)],
        &[],
    ),
];

impl Steward {
    /// What this part of the mission still asks for.
    pub(super) fn steps(s: &Session) -> Vec<(String, i64)> {
        let have = |m: &str| s.world.metric(&s.defs, m, None).unwrap_or(0);
        let all = s.world.stage().map_or(&[][..], |x| &x.1.steps);
        all.iter().filter(|g| have(&g.metric) < g.want).map(|g| (g.metric.clone(), g.want)).collect()
    }
    /// The most that a goal of the mission or a step of this part asks for.
    pub(super) fn asked(s: &Session, metric: &str) -> i64 {
        let goals = s.world.scenario.goals.iter().filter(|g| g.metric == metric).map(|g| g.want);
        goals.chain(Self::steps(s).into_iter().filter(|g| g.0 == metric).map(|g| g.1)).max().unwrap_or(0)
    }
    /// What this part of the mission asks for comes before all that can wait.
    pub(super) fn follow(&mut self, s: &mut Session) -> bool {
        for (metric, want) in Self::steps(s) {
            let done = match metric.split_once('.') {
                Some(("count", kind)) => self.add(s, kind, want as i32, 0),
                Some(("exported" | "stored", good)) => {
                    let Some(good) = Good::ALL.iter().copied().find(|g| format!("{g:?}").to_lowercase() == good) else {
                        continue;
                    };
                    let abroad = metric.starts_with("exported");
                    if let Some(chain) = CHAINS.iter().find(|c| abroad && c.0 == good) {
                        if self.sell(s, chain) {
                            return true;
                        }
                        continue;
                    }
                    if abroad {
                        self.market_for(s, good);
                        self.deal(s, good, Trade::Export, 0);
                    } else {
                        self.deal(s, good, Trade::Export, want as i32 + LOAD);
                    }
                    let makes = |d: &&BuildingDef| matches!(d.kind, Kind::Producer { output, .. } if output.0 == good);
                    let maker = s.defs.buildings.iter().find(makes).map(|d| d.id.clone());
                    maker.is_some_and(|m| self.add(s, &m, 2, 6))
                }
                _ => match metric.as_str() {
                    "ships" => self.fit_out(s),
                    "minted" => {
                        self.obtain(s, Good::SilverOre, 800);
                        false
                    }
                    _ => false,
                },
            };
            if done {
                return true;
            }
        }
        false
    }
    /// The next step towards a goal that calls for more than a good town.
    pub(super) fn pursue(&mut self, s: &mut Session) -> bool {
        let people = s.world.city.people;
        let goals: Vec<(String, i64)> = s
            .world
            .progress(&s.defs)
            .into_iter()
            .zip(&s.world.scenario.goals)
            .filter(|((_, have, want), _)| have < want)
            .map(|((_, _, want), g)| (g.metric.clone(), want))
            .collect();
        for (metric, want) in goals {
            let done = if let Some(kind) = metric.strip_prefix("count.") {
                people > 300 && self.add(s, kind, want as i32, 0)
            } else if let Some(chain) = CHAINS.iter().find(|c| metric == format!("exported.{:?}", c.0).to_lowercase()) {
                self.sell(s, chain)
            } else {
                match metric.as_str() {
                    "ships" => self.fit_out(s),
                    "voyages" => {
                        // Ships put to sea with a hold full of barley.
                        let built = (people > 300 && self.add(s, "barley_farm", 3, 14)) || self.fit_out(s);
                        self.voyages(s);
                        built
                    }
                    "noble" if self.fine_market(s) => true,
                    "noble" => {
                        people > 450 && self.waited(s, "great_house", 60) && {
                            self.last.insert("great_house".into(), s.world.day());
                            self.obtain(s, Good::Bronze, 200);
                            self.build(s, "great_house", self.middle(), 0)
                        }
                    }
                    _ => false,
                }
            };
            if done {
                return true;
            }
        }
        false
    }

    /// One more of a kind, up to a number, if there is silver for it.
    fn add(&mut self, s: &mut Session, kind: &str, most: i32, apart: i32) -> bool {
        let Some(cost) = Self::known(s, kind).map(|d| d.cost) else { return false };
        self.count(s, kind) < most
            && s.world.city.money > cost + 300
            && self.waited(s, kind, 24)
            && self.build(s, kind, self.middle(), apart)
    }

    fn sell(&mut self, s: &mut Session, (good, makers, wares): &Chain) -> bool {
        if s.world.city.people < 250 {
            return false;
        }
        self.market_for(s, *good);
        let keep = if good.is_food() { s.world.city.people * s.defs.rules.food_use * 5 / 4 } else { 0 };
        self.deal(s, *good, Trade::Export, keep);
        // Nothing is bought before there is a workshop for it.
        let uses = |s: &Session, g: Good| {
            s.world.buildings.iter().any(|(_, b)| {
                matches!(&s.defs.b(b.def).kind, Kind::Producer { inputs, .. } if inputs.iter().any(|i| i.0 == g))
            })
        };
        for (g, n) in *wares {
            if uses(s, *g) {
                self.deal(s, *g, if s.world.city.money > 900 { Trade::Import } else { Trade::None }, *n);
                if s.world.city.money > 1200 {
                    self.obtain(s, *g, *n);
                }
            }
        }
        self.make(s, makers, good.is_food())
    }
    /// The next workplace of a chain.
    fn make(&mut self, s: &mut Session, makers: &[(&str, i32)], food: bool) -> bool {
        if Self::idle(&s.world) <= 3 && !Self::rich(s) {
            return false;
        }
        // What the ground does not offer has to be bought: go on to the next.
        for (kind, n) in makers {
            if Self::known(s, kind).is_none() || self.count(s, kind) >= *n {
                continue;
            }
            if !self.waited(s, kind, 24) {
                return false;
            }
            if self.add(s, kind, *n, if food { 0 } else { 14 }) {
                return true;
            }
        }
        false
    }
    /// Whether a goal is to sell something that pays better than jars.
    pub(super) fn sells(&self, s: &Session) -> bool {
        s.world.scenario.goals.iter().any(|g| matches!(g.metric.as_str(), "exported.purple" | "exported.cloth"))
    }
    /// Open the cheapest route to somebody who wants a good, if nobody we trade
    /// with does.
    pub(super) fn market_for(&self, s: &mut Session, good: Good) {
        if !s.world.offers(&s.defs, good, true, None).is_empty() || s.world.city.money < 1200 {
            return;
        }
        let buys = |i: &usize| {
            let p = &s.defs.partners[*i];
            s.world.knows(&s.defs, *i) && s.world.trades(*i) && p.buys.iter().any(|o| o.good == good)
        };
        if let Some(i) = (0..s.defs.partners.len()).filter(buys).min_by_key(|i| s.defs.partners[*i].cost) {
            let partner = s.defs.partners[i].id.clone();
            self.give(s, Command::Route { partner });
        }
    }
    /// A good for our own use: bought if somebody sells it, or else made here.
    pub(super) fn provide(&mut self, s: &mut Session, good: Good, level: i32) -> bool {
        if s.world.stored(&s.defs, good) >= level {
            return false;
        }
        self.obtain(s, good, level);
        let sold = !s.world.offers(&s.defs, good, false, None).is_empty();
        let Some((_, makers, wares)) = CHAINS.iter().find(|c| c.0 == good).filter(|_| !sold) else { return false };
        for (g, n) in *wares {
            self.obtain(s, *g, *n);
        }
        // Enough for ourselves, not for a market.
        let few: Vec<(&str, i32)> = makers.iter().copied().take(3).collect();
        self.make(s, &few, false)
    }

    /// A yard, with timber and linen for the sails for it.
    fn fit_out(&mut self, s: &mut Session) -> bool {
        if s.world.city.people < 300 || s.world.city.money < 1200 {
            return false;
        }
        for (good, n) in [(Good::Cedar, 800), (Good::Linen, 400)] {
            if self.provide(s, good, n) {
                return true;
            }
        }
        self.add(s, "shipyard", 1, 8) || self.add(s, "woodcutters", 1, 10)
    }
}
