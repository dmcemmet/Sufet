//! Roads, buildings and clearing: the plan, its price, and how it is undone.
use super::*;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Undo {
    avenues: Vec<Pos>,
    roads: Vec<Pos>,
    buildings: Vec<Id>,
    cost: i32,
    pub(crate) tick: u64,
}

/// Tiles of water under the longest bridge.
const SPAN: i16 = 24;

/// What placing something would do, shown before the player commits.
#[derive(Clone, Debug, Default)]
pub struct Plan {
    /// Top-left tile of each piece and whether it can go there.
    pub pieces: Vec<(Pos, Result<(), Rejected>)>,
    pub cost: i32,
}

impl World {
    /// Tiles a road drag would cover, new and existing.
    pub(super) fn road_route(&self, from: Pos, to: Pos) -> Option<Vec<Pos>> {
        let free = |p: Pos| {
            self.map.inside(p) && {
                let i = self.map.i(p);
                self.map.road[i]
                    || (self.map.building[i].is_none()
                        && !self.map.terrain[i].is_water()
                        && self.map.terrain[i] != Terrain::Rock)
            }
        };
        if !free(from) || !free(to) {
            return None;
        }
        // Prefer a clean bend: along x, then along y; search only if blocked.
        let mut bend = vec![from];
        let mut p = from;
        while p.x != to.x {
            p.x += (to.x - p.x).signum();
            bend.push(p);
        }
        while p.y != to.y {
            p.y += (to.y - p.y).signum();
            bend.push(p);
        }
        if bend.iter().all(|p| free(*p)) {
            return Some(bend);
        }
        let mut v = self.map.flood(from, false, free).path(&self.map, to)?;
        v.push(from);
        v.reverse();
        Some(v)
    }

    /// A bridge: the two landings, and what lies between them.
    fn span(&self, from: Pos, to: Pos) -> Option<Vec<Pos>> {
        let (dx, dy) = (to.x - from.x, to.y - from.y);
        let ways = match (dx, dy) {
            (0, 0) => DIRS4.to_vec(),
            _ if dx.abs() >= dy.abs() => vec![(dx.signum(), 0)],
            _ => vec![(0, dy.signum())],
        };
        // How far on the land the drag may begin.
        let run = dx.abs().max(dy.abs()).max(1);
        let wet = |p: Pos| self.map.is_water(p);
        let landing = |p: Pos| self.map.is_open(p) && !wet(p);
        let over = |d: (i16, i16)| {
            let along = |p: Pos, n: i16| pos(p.x + d.0 * n, p.y + d.1 * n);
            // Back to the shore from water, or on to the water's edge from land.
            let p = if wet(from) {
                (1..=SPAN).map(|n| along(from, -n)).find(|p| !wet(*p))?
            } else {
                (0..run).map(|n| along(from, n)).find(|p| wet(p.step(d)))?
            };
            let water = (1..=SPAN + 1).map(|n| along(p, n)).take_while(|p| wet(*p));
            let mut v: Vec<Pos> = [p].into_iter().chain(water).collect();
            let far = v[v.len() - 1].step(d);
            let good = v.len() > 1 && v.len() as i16 <= SPAN + 1 && landing(p) && landing(far);
            v.push(far);
            (good && v[1..v.len() - 1].iter().all(|p| self.map.is_sailable(*p))).then_some(v)
        };
        ways.into_iter().filter_map(over).min_by_key(|v| v.len())
    }
    /// Whether a bridge there would cut a harbour off from the sea.
    fn bars_ships(&self, defs: &Defs, span: &[Pos]) -> bool {
        let sea =
            |shut: &[Pos]| self.map.flood(self.map.sea_entry, true, |p| self.map.is_sailable(p) && !shut.contains(&p));
        let (now, then) = (sea(&[]), sea(span));
        let harbours = self.buildings.iter().filter(|(_, b)| defs.b(b.def).site == Site::Shore);
        harbours.map(|(_, b)| ring(b.at, b.size, 1)).any(|r| {
            let reached = |f: &Flood| r.iter().any(|p| f.dist(&self.map, *p).is_some());
            reached(&now) && !reached(&then)
        })
    }

    pub fn plan(&self, defs: &Defs, cmd: &Command) -> Plan {
        let mut plan = Plan::default();
        match cmd {
            Command::Road { from, to } => match self.road_route(*from, *to) {
                Some(v) => {
                    for p in v {
                        if !self.map.is_road(p) {
                            plan.cost += defs.rules.road_cost;
                        }
                        plan.pieces.push((p, Ok(())));
                    }
                }
                None => plan.pieces.push((*to, Err(Rejected::NoRoute))),
            },
            Command::Build { kind, at } => {
                if let Some(i) = defs.find(kind) {
                    let d = &defs.buildings[i];
                    plan.pieces.push((*at, self.may_place(defs, d, *at)));
                    plan.cost = d.cost;
                }
            }
            Command::Fill { kind, from, to } => {
                if let Some(i) = defs.find(kind) {
                    let d = &defs.buildings[i];
                    let s = d.size;
                    let nx = (to.x - from.x).abs() / s + 1;
                    let ny = (to.y - from.y).abs() / s + 1;
                    for j in 0..ny {
                        for i in 0..nx {
                            let at = pos(
                                from.x + i * s * if to.x < from.x { -1 } else { 1 },
                                from.y + j * s * if to.y < from.y { -1 } else { 1 },
                            );
                            let r = self.may_place(defs, d, at);
                            if r.is_ok() {
                                plan.cost += d.cost;
                            }
                            plan.pieces.push((at, r));
                        }
                    }
                }
            }
            Command::Bridge { from, to } => match self.span(*from, *to) {
                Some(v) => {
                    let shut = self.bars_ships(defs, &v);
                    for p in v {
                        plan.cost += match () {
                            _ if self.map.is_road(p) => 0,
                            _ if self.map.is_water(p) => defs.rules.bridge_cost,
                            _ => defs.rules.road_cost,
                        };
                        plan.pieces.push((p, if shut { Err(Rejected::BarsShips) } else { Ok(()) }));
                    }
                }
                None => plan.pieces.push((*to, Err(Rejected::NoFarShore))),
            },
            Command::Avenue { from, to } => {
                let plain =
                    |p: &Pos| self.map.is_road(*p) && !self.map.is_water(*p) && !self.map.avenue[self.map.i(*p)];
                let v: Vec<Pos> = self.road_route(*from, *to).unwrap_or_default().into_iter().filter(plain).collect();
                plan.cost = v.len() as i32 * defs.rules.avenue_cost;
                plan.pieces.extend(v.into_iter().map(|p| (p, Ok(()))));
                if plan.pieces.is_empty() {
                    plan.pieces.push((*to, Err(Rejected::NoRoadHere)));
                }
            }
            Command::Clear { from, to } => {
                for y in from.y.min(to.y)..=from.y.max(to.y) {
                    for x in from.x.min(to.x)..=from.x.max(to.x) {
                        let p = pos(x, y);
                        if self.clearable(p) {
                            plan.cost += defs.rules.clear_cost;
                            plan.pieces.push((p, Ok(())));
                        } else {
                            plan.pieces.push((p, Err(Rejected::NothingThere)));
                        }
                    }
                }
            }
            Command::Gatepost { at } => {
                plan.cost = defs.rules.gatepost_cost;
                plan.pieces.push((
                    *at,
                    if self.map.is_road(*at) && !self.map.is_water(*at) { Ok(()) } else { Err(Rejected::NotARoad) },
                ));
            }
            _ => {}
        }
        if plan.cost > 0 && self.city.money - plan.cost < -defs.rules.debt_limit {
            for p in &mut plan.pieces {
                p.1 = Err(Rejected::NotEnoughMoney);
            }
        }
        plan
    }

    /// Roads, buildings and clearing: whatever has a plan and a price.
    pub(super) fn lay_out(&mut self, defs: &Defs, cmd: &Command) -> Result<(), Rejected> {
        if let Command::Build { kind, .. } | Command::Fill { kind, .. } = cmd
            && defs.find(kind).is_none()
        {
            return Err(Rejected::UnknownBuilding);
        }
        if let Command::Build { kind, .. } | Command::Fill { kind, .. } = cmd
            && !self.may_build(kind)
        {
            return Err(Rejected::NotAvailable);
        }
        if matches!(cmd, Command::Bridge { .. }) && !self.may_bridge() {
            return Err(Rejected::NotAvailable);
        }
        let plan = self.plan(defs, cmd);
        let good: Vec<Pos> = plan.pieces.iter().filter(|p| p.1.is_ok()).map(|p| p.0).collect();
        if good.is_empty() {
            return Err(plan.pieces.into_iter().find_map(|p| p.1.err()).unwrap_or(Rejected::BadValue));
        }
        let mut undo = Undo { avenues: vec![], roads: vec![], buildings: vec![], cost: plan.cost, tick: self.tick };
        match cmd {
            Command::Road { .. } | Command::Bridge { .. } => {
                for p in good {
                    let i = self.map.i(p);
                    if !self.map.road[i] {
                        self.map.road[i] = true;
                        self.map.tree[i] = false;
                        self.map.rubble[i] = false;
                        undo.roads.push(p);
                    }
                }
                self.undo.push(undo);
            }
            Command::Avenue { .. } => {
                for p in &good {
                    let i = self.map.i(*p);
                    self.map.avenue[i] = true;
                }
                undo.avenues = good;
                self.undo.push(undo);
            }
            Command::Build { kind, .. } | Command::Fill { kind, .. } => {
                let k = defs.find(kind).unwrap();
                for p in good {
                    undo.buildings.push(self.place(defs, k as u16, p));
                }
                self.undo.push(undo);
                self.event(plan.pieces.first().map(|p| p.0), EventKind::Placed { kind: kind.clone() });
            }
            Command::Clear { .. } => {
                for p in good {
                    self.clear(defs, p);
                }
                self.undo.clear();
                self.event(plan.pieces.first().map(|p| p.0), EventKind::Cleared);
            }
            Command::Gatepost { at } => {
                let i = self.map.i(*at);
                self.map.gate[i] = !self.map.gate[i];
            }
            _ => unreachable!(),
        }
        self.spend(plan.cost);
        self.rebuild(defs);
        Ok(())
    }

    /// Undo the last thing that was laid out, and return its price.
    pub(super) fn take_back(&mut self, defs: &Defs) -> Result<(), Rejected> {
        let u = self.undo.pop().ok_or(Rejected::NothingToUndo)?;
        for p in u.avenues {
            let i = self.map.i(p);
            self.map.avenue[i] = false;
        }
        for p in u.roads {
            let i = self.map.i(p);
            self.map.road[i] = false;
        }
        for id in u.buildings {
            self.demolish(defs, id, false);
        }
        self.spend(-u.cost);
        self.rebuild(defs);
        Ok(())
    }
}
