//! Households: what they need, eat and become, and who moves in and out.
use super::*;

impl World {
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
        let foods = kinds_of_food(&h.stock);
        if foods < t.foods {
            out.push(if foods == 0 { Need::Food } else { Need::MoreFood { have: foods as u8, want: t.foods as u8 } });
        }
        for g in &t.goods {
            if h.stock[g.i()] <= 0 {
                let merchant = defs.is_luxury(*g) && self.has_fine_markets(defs);
                out.push(if merchant { Need::Luxury(*g) } else { Need::Ware(*g) });
            }
        }
        for s in &t.services {
            if h.services[s.i()] == 0 {
                out.push(Need::Visit(*s));
            }
        }
        if h.culture() < t.culture {
            out.push(Need::Culture { have: h.culture() as u8, want: t.culture as u8 });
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
    pub(super) fn live(&mut self, defs: &Defs) {
        let r = &defs.rules;
        // A great temple is everybody's shrine.
        let blessing = self.boons(defs).any(|b| matches!(b, Boon::Worship(_)));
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
            if shrine || blessing {
                h.services[Service::Faith.i()] = r.service_days;
            }
            // Food comes from the fullest jar, so variety lasts as long as it can.
            h.eaten += h.people * r.food_use;
            let mut fed = true;
            while h.eaten >= DAYS_PER_YEAR as i32 {
                let g = Good::foods().max_by_key(|g| h.stock[g.i()]).unwrap();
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
            } else if kinds_of_food(&h.stock) > 0 {
                h.hungry = false;
            }
            h.used += h.people * r.goods_use;
            h.worn += h.people * r.clothes_use;
            let year = DAYS_PER_YEAR as i32;
            let units = [h.used / year, h.worn / year];
            (h.used, h.worn) = (h.used % year, h.worn % year);
            for g in &defs.tiers[h.tier as usize].goods {
                for _ in 0..units[g.is_clothing() as usize] {
                    if h.stock[g.i()] > 0 {
                        h.stock[g.i()] -= 1;
                        self.city.used[g.i()] += 1;
                    }
                }
            }
            // Evolution, with patience in both directions.
            let b = self.buildings.get(id).unwrap();
            let tier = b.house.as_ref().unwrap().tier;
            // Nobody builds on a house he is thinking of leaving.
            let content = b.house.as_ref().is_some_and(|h| h.mood >= 0);
            let up = content && defs.next_tier(tier).is_some_and(|t| self.meets(defs, b, t as usize));
            let base = tier == defs.first_tier(defs.b(b.def));
            // Reed shelters ask for nothing, but a great family will not live in want.
            let down = (!base || defs.b(b.def).elite) && !self.meets(defs, b, tier as usize);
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
                if base {
                    let all = h.people;
                    self.move_out(defs, id, all, false);
                    continue;
                }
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
    pub(super) fn move_out(&mut self, defs: &Defs, id: Id, n: i32, seek_home: bool) {
        let b = self.buildings.get_mut(id).unwrap();
        let (at, size) = (b.at, b.size);
        let h = b.house.as_mut().unwrap();
        let mut n = n.min(h.people);
        h.people -= n;
        self.city.people -= n;
        self.city.left += n;
        self.event(Some(at), EventKind::Left { people: n });
        let start = self.outside(at, size);
        if let (true, Some(start)) = (seek_home, start) {
            for (house, room) in self.vacancies(defs).into_iter().take(3) {
                let grand = |i: Id| self.buildings.get(i).is_some_and(|b| defs.b(b.def).elite);
                if n == 0 || house == id || grand(house) {
                    continue;
                }
                let people = n.min(room);
                n -= people;
                self.spawn(WalkerKind::Homeless, None, start, Job::Settle { house, people });
                self.buildings.get_mut(house).unwrap().house.as_mut().unwrap().incoming += people;
            }
        }
        if n > 0 {
            self.spawn_emigrants(at, size);
        }
    }

    /// Houses with room, pleasantest first.
    pub(super) fn vacancies(&self, defs: &Defs) -> Vec<(Id, i32)> {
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

    /// Percent of the full flow of newcomers that the city's name attracts.
    pub fn attraction(&self) -> i32 {
        match self.city.mood {
            40.. => 100,
            25..40 => 85,
            10..25 => 60,
            0..10 => 30,
            -10..0 => 12,
            _ => 0,
        }
    }

    /// Word of the city's mood spreads. A fair name fills vacant houses; under a
    /// foul one the angriest households pack up first.
    pub(super) fn migrate(&mut self, defs: &Defs) {
        let mood = self.city.mood;
        // Founders hold out longer than townspeople.
        let patience = if self.city.people < 150 { 0 } else { 10 };
        if mood < patience && self.day().is_multiple_of(4) {
            let angriest = self
                .buildings
                .iter()
                .filter_map(|(i, b)| Some((b.house.as_ref().filter(|h| h.people > 0)?.mood, i)))
                .min();
            // A grumbling city loses its angriest; under a foul name whole streets go.
            let many = if mood < -20 { 3 + self.city.people / 150 } else { 2 + self.city.people / 250 };
            if let Some((_, id)) = angriest.filter(|h| h.0 < 5) {
                self.move_out(defs, id, many, false);
            }
        }
        // Between eight families a month and, in a large city, many more.
        let charm = if self.blessed(God::Astarte) { 125 } else { 100 };
        let flow = (50 + self.city.people / 8) * self.attraction() / 100 * charm / 100
            * (200 + self.city.renown.clamp(0, 100))
            / 200;
        if self.city.fighting {
            return;
        }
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
}
