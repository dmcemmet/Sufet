//! Who works where.
use super::*;
use std::collections::BTreeMap;

impl World {
    /// People work where a road from their door leads. So every network of roads has
    /// a workforce and jobs of its own.
    pub(super) fn share_labour(&mut self, defs: &Defs) {
        let mut homes: BTreeMap<u32, i32> = BTreeMap::new();
        for (_, b) in self.buildings.iter() {
            // The great families live from their ships and land.
            if let Some(h) = b.house.as_ref().filter(|_| !defs.b(b.def).elite) {
                *homes.entry(self.network(b)).or_default() += h.people;
            }
        }
        for (_, b) in self.buildings.iter_mut() {
            b.workers = 0;
        }
        (self.city.jobs, self.city.workforce, self.city.employed) = (0, 0, 0);
        for (net, people) in homes.into_iter().filter(|h| h.0 != 0) {
            let hands = people * defs.rules.workforce / 100 * self.zeal() / 100;
            self.staff(defs, net, hands);
        }
    }

    /// Share the hands of one network among its workplaces.
    pub(super) fn staff(&mut self, defs: &Defs, net: u32, workforce: i32) {
        let mut teams: Vec<(Vec<Id>, i32)> = self.city.priorities.iter().map(|_| (vec![], 0)).collect();
        for (id, b) in self.buildings.iter() {
            let team = self.city.priorities.iter().position(|s| defs.b(b.def).sector == Some(*s));
            if let Some(team) = team.filter(|_| b.linked && b.burning == 0 && self.network(b) == net) {
                teams[team].0.push(id);
                teams[team].1 += self.posts(defs, b);
            }
        }
        let jobs: i32 = teams.iter().map(|t| t.1).sum();
        // Half of what each could expect is sure, so that nothing stops altogether.
        // The rest goes by priority.
        let sure = |need: i32| if workforce >= jobs { need } else { need * workforce / jobs / 2 };
        let mut left = workforce - teams.iter().map(|t| sure(t.1)).sum::<i32>();
        for (ids, need) in teams {
            let more = (need - sure(need)).min(left);
            left -= more;
            let grant = sure(need) + more;
            // Whole buildings in slot order would starve the newest, so share evenly.
            let (mut given, mut seen) = (0, 0);
            for id in ids {
                seen += self.posts(defs, self.buildings.get(id).unwrap());
                let b = self.buildings.get_mut(id).unwrap();
                let upto = grant * seen / need.max(1);
                b.workers = upto - given;
                given = upto;
            }
        }
        self.city.jobs += jobs;
        self.city.workforce += workforce;
        self.city.employed += workforce - left;
    }

    pub fn jobless_percent(&self) -> i32 {
        (self.city.workforce - self.city.employed) * 100 / self.city.workforce.max(1)
    }
}
