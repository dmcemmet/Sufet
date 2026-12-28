//! Trade, neighbours, defence and the running of the city.
use super::*;

impl Steward {
    /// Work and silver.
    pub(super) fn trade(&mut self, s: &mut Session) -> bool {
        let people = s.world.city.people;
        let idle = Self::idle(&s.world);
        let has = |g: &str| s.world.may_build(g);
        if people >= 110 && has("clay_pit") {
            // Where clay lies in patches, find it first and put the works round it.
            let patches = s.world.map.has_clay;
            let first = if patches { ["clay_pit", "storehouse"] } else { ["storehouse", "clay_pit"] };
            for k in first.into_iter().chain(["potter", "counting_house", "dock"]) {
                if self.count(s, k) == 0 && s.world.may_build(k) {
                    let (near, apart) = match k {
                        "storehouse" | "potter" if patches => (self.pit(s).unwrap_or(self.middle()), 15),
                        "counting_house" => (self.middle(), 0),
                        _ => (self.middle(), 15),
                    };
                    return self.build(s, k, near, apart);
                }
            }
        } else if people >= 110 && has("counting_house") && self.count(s, "counting_house") == 0 {
            return self.build(s, "counting_house", self.middle(), 0);
        }
        // Somebody has to come for the jars. Tyre asks nothing; the others want a gift first.
        let open = s.world.city.routes.iter().filter(|r| r.open).count() as i64;
        let asked = Self::asked(s, "routes").max(1);
        // A route is no use if nobody at its end wants our wares, and one market is
        // not enough to live on, unless it is as large as the mother city's.
        let wares = |i: &usize| {
            let ours = s.defs.partners[*i].buys.iter().filter(|o| matches!(o.good, Good::Pottery | Good::Oil));
            ours.map(|o| o.loads).sum::<i32>()
        };
        let markets: Vec<i32> = (0..s.defs.partners.len())
            .filter(|i| s.world.city.routes[*i].open && s.world.knows(&s.defs, *i) && s.world.trades(*i))
            .map(|i| wares(&i))
            .filter(|n| *n > 0)
            .collect();
        let great = markets.iter().any(|n| *n >= 50);
        // Wares that pile up have too few buyers.
        let piled = [Good::Pottery, Good::Oil].iter().map(|g| s.world.stored(&s.defs, *g)).sum::<i32>() > 2500;
        let (money, more) = (s.world.city.money, if great && !piled { 4500 } else { 1300 });
        let short = markets.is_empty() && money > 800 || money > more && markets.len() < if piled { 5 } else { 3 };
        if (short || open < asked && money > 1300) && self.in_reach(s) {
            let buys = |i: &usize| {
                let p = &s.defs.partners[*i];
                let at_peace = s.world.relation(*i).stance != Stance::Rival;
                s.world.knows(&s.defs, *i)
                    && at_peace
                    && !s.world.city.routes[*i].open
                    && p.buys.iter().any(|o| matches!(o.good, Good::Pottery | Good::Oil))
            };
            self.open_cheapest(s, (0..s.defs.partners.len()).filter(buys).collect());
        }
        // Room in the stores comes before anything that would fill them.
        let (mut held, mut room) = (0, 0);
        for (_, b) in s.world.buildings.iter() {
            if let Kind::Store { food: false, capacity } = s.defs.b(b.def).kind {
                held += b.stock.iter().sum::<i32>();
                room += capacity;
            }
        }
        if held * 100 > room * 75 && room > 0 && self.waited(s, "storehouse", 40) {
            return self.build(s, "storehouse", self.middle(), 15);
        }
        let losing = Self::losing(s) && idle > 2;
        if (idle < 10 && !losing) || people < 150 || !self.waited(s, "work", 16) {
            return false;
        }
        let near = s
            .world
            .buildings
            .iter()
            .find(|(_, b)| s.defs.b(b.def).id == "storehouse")
            .map_or(self.middle(), |b| b.1.at);
        let n = |k: &str| self.count(s, k);
        let (pits, potters, groves, presses) = (n("clay_pit"), n("potter"), n("olive_grove"), n("oil_press"));
        // More kilns than the markets abroad can empty are no use.
        if self.manner == Manner::Thorough && potters + presses >= 4 + people / 140 {
            return false;
        }
        let oil = s.world.scenario.goals.iter().any(|g| g.metric.contains("oil")) || people > 300;
        let pick = if n("storehouse") * 6 < potters + presses + groves + pits {
            "storehouse"
        } else if potters < 2 && potters < pits * 2 {
            "potter"
        } else if oil && groves * 2 <= presses {
            "olive_grove"
        } else if oil && presses < 3 {
            "oil_press"
        } else if potters < pits * 2 {
            "potter"
        } else {
            "clay_pit"
        };
        let ok = self.build(s, pick, near, 15);
        if ok {
            self.last.insert("work".into(), s.world.day());
        }
        ok
    }

    /// Keep clay, olives and timber from filling the stores, or there is no room left for
    /// the pots and the oil that are made of them. In a granary no food may crowd out the others.
    pub(super) fn sort_stores(&self, s: &mut Session) {
        let mut orders = vec![];
        // What goes abroad may fill them all.
        let sold = |g: Good| g.is_food() && s.world.city.trade[g.i()] == Trade::Export;
        for (_, b) in s.world.buildings.iter() {
            let Kind::Store { food, capacity } = s.defs.b(b.def).kind else { continue };
            let raw = |g: Good| {
                if food { g.is_food() } else { [Good::Clay, Good::Olives, Good::Cedar, Good::Flax].contains(&g) }
            };
            for good in Good::ALL.iter().copied().filter(|g| raw(*g)) {
                // A third of a granary, a quarter of a storehouse.
                let part = if food { 3 } else { 4 };
                let (held, now) = (b.stock[good.i()], b.orders[good.i()]);
                let order = match now {
                    Order::Accept if held * part > capacity && !sold(good) => Order::Refuse,
                    Order::Refuse if held * part * 2 < capacity || sold(good) => Order::Accept,
                    _ => continue,
                };
                orders.push(Command::Order { at: b.at, good, order });
            }
        }
        for o in orders {
            self.give(s, o);
        }
    }

    /// Mines, the mint and great works, when the goals call for them.
    pub(super) fn realm(&mut self, s: &mut Session) -> bool {
        let goal = |m: &str| s.world.scenario.goals.iter().any(|g| g.metric == m);
        let work = s.world.scenario.goals.iter().find_map(|g| g.metric.strip_prefix("done.")).map(String::from);
        let (copper, mint) = (goal("exported.copper"), goal("minted"));
        let people = s.world.city.people;
        let has = |s: &Session, k: &str| s.world.buildings.iter().any(|(_, b)| s.defs.b(b.def).id == k);
        // A rich city does not wait for idle hands: the works come first in its list.
        let rich = s.world.city.money > 6000 && Self::rich(s);
        let far = |t: &mut Steward, s: &mut Session, k: &str, n: i32| {
            (rich || Self::idle(&s.world) > 4)
                && t.count(s, k) < n
                && t.waited(s, k, 24)
                && t.build(s, k, t.middle(), 6)
        };
        // The king's fleet wants timber too.
        let timber = work.is_some() || s.world.scenario.demands.iter().any(|d| d.good == Good::Cedar);
        if timber && people > 150 && s.world.may_build("woodcutters") && far(self, s, "woodcutters", 2) {
            return true;
        }
        if people < 220 || !self.in_reach(s) {
            return false;
        }
        // A second quay once the first is never empty.
        // Where there is no room for one, the rest of the list still counts.
        let quay = (mint || work.is_some()) && people > 450 && s.world.city.money > 3000 && self.count(s, "dock") < 2;
        if quay && self.build(s, "dock", self.middle(), 10) {
            return true;
        }
        if Self::must_fight(s)
            && !Self::arms_for_a_hero(s)
            && s.world.city.money > if Self::arming(s) { 500 } else { 1200 }
        {
            let gate = self.gate(s);
            // Two companies hold a landing; to march out takes four.
            // A hall trains one man at a time, so a great host needs a second.
            let host = s.world.scenario.raids.iter().any(|r| r.men > 24 && r.ransom == 0);
            // With a full chest it raises one more.
            let halls = match (Self::conquers(s) || host) && people > 600 {
                true => 2 + (host && s.world.city.money > 6000) as i32,
                false => 1,
            };
            if self.count(s, "barracks") < halls && self.build(s, "barracks", gate, 8) {
                return true;
            }
            self.obtain(s, Good::Weapons, 1200);
            let towers = s.world.scenario.raids.iter().map(|r| r.men / 9).max().unwrap_or(2).clamp(2, 4);
            if self.count(s, "tower") < towers && self.waited(s, "tower", 60) && self.build(s, "tower", gate, 0) {
                return true;
            }
        }
        if copper {
            self.market_for(s, Good::Copper);
            self.deal(s, Good::Copper, Trade::Export, 0);
            if far(self, s, "copper_mine", 2) {
                return true;
            }
        }
        if mint && people > 300 && s.world.city.money > 1700 {
            self.obtain(s, Good::SilverOre, 800);
            // It is what the city is for, so it does not wait for idle hands.
            if !has(s, "mint") && self.build(s, "mint", self.middle(), 10) {
                return true;
            }
        }
        if let Some(work) = work.filter(|_| people > 350) {
            let def = &s.defs.buildings[s.defs.find(&work).expect("goals name buildings")];
            let Kind::Monument { stages, .. } = &def.kind else { return false };
            let needs: Vec<(Good, i32)> = stages.iter().flat_map(|x| x.needs.clone()).collect();
            if !has(s, &work) {
                return (s.world.city.money > 3500 || Self::idle(&s.world) > 8)
                    && s.world.city.money > def.cost + 600
                    && self.build(s, &work, self.middle(), 4);
            }
            // The great work comes early while there is silver, and last when there is not.
            let rank = s.world.city.priorities.iter().position(|p| *p == Sector::Works).unwrap_or(3);
            let last = s.world.city.priorities.len() - 1;
            if rank > 3 && s.world.city.money > 2500 {
                self.give(s, Command::Priority { sector: Sector::Works, rank: 3 });
            } else if rank < last && s.world.city.money < 900 {
                self.give(s, Command::Priority { sector: Sector::Works, rank: last });
            }
            if needs.iter().any(|n| n.0 == Good::Stone) && far(self, s, "quarry", 2) {
                return true;
            }
            // Timber and stone are bought where the land gives none.
            for g in [Good::Cedar, Good::Stone] {
                let n: i32 = needs.iter().filter(|n| n.0 == g).map(|n| n.1).sum();
                if n > 0 && s.world.city.money > 2500 && s.world.stored(&s.defs, g) == 0 {
                    self.obtain(s, g, n.min(800));
                }
            }
            for g in [Good::Bronze, Good::Cloth] {
                let n: i32 = needs.iter().filter(|n| n.0 == g).map(|n| n.1).sum();
                if n > 0 && s.world.city.money > 1500 && self.provide(s, g, n + LOAD) {
                    return true;
                }
            }
        }
        false
    }

    fn open_cheapest(&self, s: &mut Session, partners: Vec<usize>) {
        if let Some(i) = partners.into_iter().min_by_key(|i| s.defs.partners[*i].cost) {
            let partner = s.defs.partners[i].id.clone();
            self.give(s, Command::Route { partner });
        }
    }
    /// Buy a good abroad, opening the cheapest route to somebody who sells it.
    pub(super) fn obtain(&self, s: &mut Session, good: Good, level: i32) {
        if s.world.offers(&s.defs, good, false, None).is_empty() {
            let sells =
                |i: &usize| s.world.knows(&s.defs, *i) && s.defs.partners[*i].sells.iter().any(|o| o.good == good);
            self.open_cheapest(s, (0..s.defs.partners.len()).filter(sells).collect());
        }
        self.deal(s, good, Trade::Import, level);
    }

    /// Pay overlords and raiders while there is silver, for a town of traders has
    /// no soldiers. Send gifts where a trading partner grows cold, and what
    /// nations ask for if it can be spared.
    pub(super) fn defend(&mut self, s: &mut Session) {
        for i in 0..s.defs.partners.len() {
            let (k, nation) = (s.world.relation(i).clone(), s.defs.partners[i].id.clone());
            if k.owed > 0 && s.world.city.money > k.owed + 200 {
                self.give(s, Command::Tribute { nation });
                continue;
            }
            // Rivals are won over where they would otherwise come with an army.
            let angry = self.careful() && s.world.scenario.lively && k.stance == Stance::Rival && !Self::conquers(s);
            let cold = s.world.city.routes[i].open && k.regard < 25;
            if !s.world.knows(&s.defs, i) {
                continue;
            }
            // A friend's silver comes before a loan, and before the wages stop.
            if s.world.city.money < 300 && s.world.grants(&s.defs, i, GIVES_GOODS).is_ok() {
                self.give(s, Command::AskSilver { nation });
                continue;
            }
            // What they want and we have plenty of pleases more than silver.
            let spare = |g: &Good| {
                let (loads, worth) = s.world.present(&s.defs, i, *g);
                let left = s.world.unpromised(&s.defs, *g) - loads * LOAD;
                (worth >= 10 && !g.is_food() && left >= s.world.city.level[g.i()].max(600)).then_some((worth, *g))
            };
            let goods = Good::ALL.iter().filter_map(spare).max_by_key(|x| x.0).map(|x| x.1);
            let fair = s.world.city.routes[i].open && k.regard < 60 && k.stance != Stance::Distant;
            if let Some(good) = goods.filter(|_| (angry || cold || fair) && k.gifts < 2) {
                self.give(s, Command::Present { nation, good });
            } else if (angry || cold) && k.gifts < 3 && s.world.city.money > 2500 {
                self.give(s, Command::Gift { nation });
            }
        }
        // Without galleys, silver opens the harbour, if there is enough of it.
        if s.world.fortunes.blockade.is_some_and(|b| b.toll > 0 && s.world.city.money > b.toll * 2) {
            self.give(s, Command::Toll);
        }
        for i in (0..s.world.city.threats.len()).rev() {
            let t = s.world.city.threats[i];
            if self.manner == Manner::Thorough && self.answer(s, i) {
                continue;
            }
            let price = s.world.scenario.raids[t.raid as usize].ransom;
            if price > 0 && s.world.city.money > price + 300 && !Self::for_glory(s) {
                self.give(s, Command::Ransom { threat: i });
            }
        }
    }

    /// Taxes, wages, trade and the demands of kings.
    pub(super) fn govern(&self, s: &mut Session) {
        let careful = self.careful();
        let c = &s.world.city;
        let (mood, money, people) = (c.mood, c.money, c.people);
        let want_mood = s.world.scenario.goals.iter().find(|g| g.metric == "mood").map_or(12, |g| g.want as i32 + 4);
        let rate = if money < 300 && mood > 25 {
            15
        } else if money < 300 {
            12
        } else if mood < want_mood {
            8
        } else if mood > want_mood + 25 && money < 6000 {
            // People who are well off bear a little more.
            12
        } else {
            10
        };
        let rate = if self.manner == Manner::Careless { 16 } else { rate };
        if c.tax_rate != rate {
            self.give(s, Command::Tax { rate });
        }
        let base = s.defs.rules.wage;
        let wage = if people > 150 && mood < want_mood && money > 1500 {
            base + 10
        } else if money < 0 && mood > 8 {
            // A city in debt pays a little less until it is out of it.
            base - 10
        } else {
            base
        };
        if s.world.city.wage != wage {
            self.give(s, Command::Wage { rate: wage });
        }
        // Recruits do not train where nobody is there to teach them.
        let rank = |s: &Session, x| s.world.city.priorities.iter().position(|p| *p == x);
        if careful && Self::arming(s) && rank(s, Sector::Army).is_some_and(|n| n > 1) {
            self.give(s, Command::Priority { sector: Sector::Army, rank: 1 });
        }
        // Ships come first when hands are short: they pay for the rest.
        if s.world.city.priorities.iter().position(|p| *p == Sector::Trade).is_some_and(|n| n > 2) {
            self.give(s, Command::Priority { sector: Sector::Trade, rank: 2 });
        }
        // The thorough player keeps a market of its own.
        let wares: &[Good] = match self.manner {
            Manner::Thorough => &[],
            _ => &[Good::Pottery, Good::Oil, Good::Cedar],
        };
        for good in wares.iter().copied() {
            // Keep back what has been asked for, or soon will be.
            let year = s.world.date().year;
            let asked: i32 = s
                .world
                .city
                .asked
                .iter()
                .map(|a| &s.world.scenario.demands[a.demand as usize])
                .filter(|d| d.good == good)
                .map(|d| d.loads)
                .sum();
            let soon: i32 =
                s.world.scenario.demands.iter().filter(|d| d.good == good && d.year == year + 1).map(|d| d.loads).sum();
            // Timber is kept for the great works while there are any.
            let works = s.world.scenario.goals.iter().any(|g| g.metric.starts_with("done."));
            let keep = if good == Good::Cedar && works { 1600 } else { 200 };
            let level = (asked.max(soon) * LOAD).max(keep);
            let c = &s.world.city;
            if self.in_reach(s) && (c.trade[good.i()] != Trade::Export || c.level[good.i()] != level) {
                self.give(s, Command::Trade { good, mode: Trade::Export, level });
            }
        }
        let wanted = s.world.scenario.goals.iter().find(|g| g.metric == "favour").map_or(0, |g| g.want as i32);
        if s.world.city.favour < wanted && s.world.city.money > 1500 && s.world.tick >= s.world.homage_after {
            self.give(s, Command::Homage);
        }
        // A loan is the last resort, deep in debt or when the city has not got back on
        // its feet while the offer stood. It is paid back as soon as there is silver.
        let (l, money) = (&s.world.loan, s.world.city.money);
        let last_call = s.world.tick + TICKS_PER_MONTH >= l.offer_until;
        if l.offer > 0 && (money < -s.defs.rules.debt_limit / 2 || last_call && money < 150) {
            self.give(s, Command::Borrow { take: true });
        } else if l.owed > 0 && money > l.owed + 2500 {
            self.give(s, Command::Repay);
        }
        for i in (0..s.world.city.asked.len()).rev() {
            let d = &s.world.scenario.demands[s.world.city.asked[i].demand as usize];
            if s.world.stored(&s.defs, d.good) >= d.loads * LOAD {
                self.give(s, Command::Send { demand: i });
            }
        }
    }
}
