//! What is worked out from the city again whenever it changes.
use super::*;

impl World {
    /// Recompute every cache from the map and buildings.
    pub fn rebuild(&mut self, defs: &Defs) {
        // Label road networks, and note which have people beside them.
        let n = self.map.terrain.len();
        self.lay_lanes(defs);
        let mut net = vec![0u32; n];
        let mut size = vec![0u32];
        for i in 0..n {
            if self.map.road[i] && net[i] == 0 {
                let label = size.len() as u32;
                size.push(0);
                let mut stack = vec![self.map.at(i)];
                net[i] = label;
                while let Some(p) = stack.pop() {
                    size[label as usize] += 1;
                    for d in DIRS4 {
                        let q = p.step(d);
                        if (self.map.is_road(q) || self.map.is_crossing(q)) && net[self.map.i(q)] == 0 {
                            net[self.map.i(q)] = label;
                            stack.push(q);
                        }
                    }
                }
            }
        }
        let mut peopled = vec![false; size.len()];
        let mut doors = vec![];
        for (id, b) in self.buildings.iter() {
            // Prefer the largest network, then the first tile clockwise.
            let reach = if b.house.is_some() { 2 } else { 1 };
            let mut best: Option<(u32, Pos)> = None;
            for r in 1..=reach {
                for p in ring(b.at, b.size, r) {
                    if self.map.is_road(p) {
                        let s = size[net[self.map.i(p)] as usize];
                        if best.is_none_or(|(bs, _)| s > bs) {
                            best = Some((s, p));
                        }
                    }
                }
                if best.is_some() {
                    break;
                }
            }
            let door = best.map(|b| b.1);
            if let (Some(h), Some(d)) = (&b.house, door)
                && h.people > 0
            {
                peopled[net[self.map.i(d)] as usize] = true;
            }
            doors.push((id, door));
        }
        for (id, door) in doors {
            let linked = door.is_some_and(|d| peopled[net[self.map.i(d)] as usize]);
            let b = self.buildings.get_mut(id).unwrap();
            b.door = door;
            b.linked = linked;
        }
        self.net = net;
        // Desirability, wells and shrines.
        self.desire = vec![0; n];
        self.stench = vec![0; n];
        self.wells = vec![false; n];
        self.shrines = vec![false; n];
        for i in (0..n).filter(|i| self.map.avenue[*i]) {
            for p in area(&self.map, self.map.at(i), 1, AVENUE_REACH) {
                self.desire[self.map.i(p)] += 1;
            }
        }
        for (_, b) in self.buildings.iter() {
            let d = defs.b(b.def);
            let (value, step, range) = d.desirability;
            if value != 0 {
                for p in area(&self.map, b.at, b.size, range) {
                    let far = dist_to_rect(p, b.at, b.size);
                    let v = value.abs() - step * (far - 1).max(0);
                    if v > 0 {
                        self.desire[self.map.i(p)] += (v * value.signum()) as i16;
                    }
                }
            }
            if d.stench > 0 {
                for (p, v) in smell(&self.map, b.at, b.size, d.stench, self.scenario.wind) {
                    let i = self.map.i(p);
                    self.stench[i] += v as i16;
                    self.desire[i] -= v as i16;
                }
            }
            let (cover, radius) = match d.kind {
                Kind::Well { radius } => (&mut self.wells, radius),
                Kind::Shrine { radius } => (&mut self.shrines, radius),
                _ => continue,
            };
            for p in area(&self.map, b.at, b.size, radius) {
                cover[self.map.i(p)] = true;
            }
        }
    }

    /// Join ferry landings in pairs, each with the nearest across the water, and
    /// mark the tiles their boats cross.
    pub(crate) fn lay_lanes(&mut self, defs: &Defs) {
        self.map.lane = vec![Lane::None; self.map.terrain.len()];
        self.map.has_clay = self.map.ore.contains(&Some(Good::Clay));
        let mut ends: Vec<(Id, Pos)> = vec![];
        for (id, b) in self.buildings.iter().filter(|(_, b)| defs.b(b.def).kind == Kind::Ferry) {
            if let Some(door) = ring(b.at, b.size, 1).into_iter().find(|p| self.map.is_road(*p)) {
                ends.push((id, door));
            }
        }
        while let Some((id, door)) = ends.pop() {
            let mine = |p: Pos, id: Id| self.map.building_at(p) == Some(id);
            let landing = |p: Pos| ends.iter().any(|e| mine(p, e.0));
            let flood = self.map.flood(door, false, |p| {
                mine(p, id) || landing(p) || self.map.is_sailable(p) || ends.iter().any(|e| e.1 == p)
            });
            let near = ends.iter().enumerate().filter_map(|(k, e)| Some((flood.dist(&self.map, e.1)?, k))).min();
            let Some((_, k)) = near.filter(|n| n.0 <= CROSSING) else { continue };
            let (other, far) = ends.remove(k);
            let path = flood.path(&self.map, far).unwrap_or_default();
            // A way along the shore is no crossing.
            if !path.iter().any(|p| self.map.is_sailable(*p)) {
                continue;
            }
            let manned = [id, other].iter().all(|i| {
                let b = self.buildings.get(*i).unwrap();
                b.burning == 0 && b.workers > 0 && b.workers * 4 >= defs.b(b.def).workers
            });
            for p in path.into_iter().filter(|p| *p != far) {
                let i = self.map.i(p);
                self.map.lane[i] = if manned { Lane::Working } else { Lane::Idle };
            }
        }
    }
}
