//! Fighting in the streets: soldiers, raiders, towers and walls.
use super::*;

impl World {
    pub(super) fn foe(&self, w: &Walker, reach: i32) -> Option<(Id, Pos)> {
        let raider = w.kind == WalkerKind::Raider;
        self.walkers
            .iter()
            .filter(|(_, o)| {
                if raider { o.kind.is_soldier() || o.kind == WalkerKind::Hero } else { o.kind == WalkerKind::Raider }
            })
            .filter(|(_, o)| o.health > 0)
            .map(|(id, o)| ((o.tile.dist(w.tile), id), o.tile))
            .filter(|(k, _)| k.0 <= reach)
            .min_by_key(|(k, _)| *k)
            .map(|((_, id), p)| (id, p))
    }

    pub(crate) fn strike(&mut self, defs: &Defs, w: &mut Walker, foe: Id, at: Pos) {
        let (blow, _, rest) = w.kind.blow();
        let mut blow = blow - 1 + self.rng.below(4) as i16;
        if w.kind == WalkerKind::Archer {
            blow = self.aimed(defs, blow);
        }
        w.wait = rest;
        w.aim = Some(at);
        if w.tile != at {
            w.look_at(at);
        }
        self.wound(defs, foe, blow);
    }

    /// Archers hit harder where a great archer lives.
    pub(super) fn aimed(&self, defs: &Defs, blow: i16) -> i16 {
        let more: i32 = self.gifts(defs).map(|g| if let Gift::Aim(n) = g { n } else { 0 }).sum();
        (blow as i32 * (100 + more) / 100) as i16
    }

    pub(super) fn wound(&mut self, defs: &Defs, id: Id, blow: i16) {
        let Some(t) = self.walkers.get_mut(id) else { return };
        t.health -= blow;
        let dead = t.health <= 0;
        if !self.story_wound(defs, id) && dead {
            self.fall(defs, id);
        }
    }

    pub(super) fn fall(&mut self, defs: &Defs, id: Id) {
        let Some(w) = self.walkers.get(id) else { return };
        let (kind, company, tile, w_nation) = (w.kind, w.company, w.tile, w.partner);
        self.dismiss(defs, id);
        self.event(Some(tile), EventKind::Fell { raider: kind == WalkerKind::Raider });
        if kind == WalkerKind::Raider {
            self.city.slain += 1;
            self.fortunes.fray.slain += 1;
            if self.raid_breaks() {
                self.rout_raiders();
            }
            return;
        }
        if w_nation.is_none() {
            self.bury(1);
        }
        let Some(c) = self.city.companies.iter_mut().find(|c| Some(c.id) == company) else { return };
        c.men -= 1;
        // Guests came to fight, and do.
        c.morale -= if c.guests.is_some() { 0 } else { 4 };
        if c.morale < ROUT && !c.broken {
            c.broken = true;
            let id = c.id;
            self.event(Some(tile), EventKind::Routed);
            let _ = self.muster(id, None);
        }
    }

    /// The raiders drop everything and run.
    pub(crate) fn rout_raiders(&mut self) {
        for (_, w) in self.walkers.iter_mut() {
            if w.kind == WalkerKind::Raider && w.job != Job::Leave {
                w.job = Job::Leave;
                w.path.clear();
            }
        }
    }

    /// One step greedily towards a place, over open ground.
    pub(crate) fn close_in(&self, w: &Walker, at: Pos) -> Option<Pos> {
        let far = |p: Pos| (p.x - at.x).abs() as i32 + (p.y - at.y).abs() as i32;
        DIRS8
            .iter()
            .map(|d| w.tile.step(*d))
            .filter(|p| self.map.is_open(*p) && far(*p) < far(w.tile))
            .min_by_key(|p| far(*p))
    }

    /// What a soldier or raider standing on a tile does next. `None` leaves the
    /// walker to go on along its path.
    pub(crate) fn fight(&mut self, defs: &Defs, w: &mut Walker) -> Option<bool> {
        w.aim = None;
        if !w.kind.is_soldier() && w.kind != WalkerKind::Raider {
            return None;
        }
        let reach = w.kind.blow().1;
        match w.job.clone() {
            Job::Stand { at } => {
                if let Some((foe, there)) = self.foe(w, SIGHT) {
                    if there.dist(w.tile) <= reach {
                        self.strike(defs, w, foe, there);
                        return Some(true);
                    }
                    if w.kind == WalkerKind::Spearman
                        && there.dist(at) <= SIGHT
                        && let Some(p) = self.close_in(w, there)
                    {
                        w.path.clear();
                        self.face(w, p);
                        return Some(true);
                    }
                }
                if w.tile == at {
                    w.path.clear();
                    w.wait = 8;
                    return Some(true);
                }
                None
            }
            Job::Raid { target, sacked } => {
                if let Some((foe, there)) = self.foe(w, reach) {
                    self.strike(defs, w, foe, there);
                    return Some(true);
                }
                let b = target.and_then(|t| Some((t, self.buildings.get(t)?)));
                match b {
                    Some((t, b)) if dist_to_rect(w.tile, b.at, b.size) <= 1 => Some(self.sack(defs, w, t, sacked)),
                    Some(_) if !w.path.is_empty() => None,
                    // On the way to a gate, which is no building.
                    None if target.is_none() && !w.path.is_empty() => None,
                    _ => Some(self.seek_plunder(defs, w, sacked)),
                }
            }
            _ => None,
        }
    }

    /// Find the nearest thing worth taking; if walls close the way, a wall.
    pub(super) fn seek_plunder(&mut self, defs: &Defs, w: &mut Walker, sacked: u8) -> bool {
        let way = self.map.flood(w.tile, true, |p| self.map.is_undefended(p));
        let beside = |b: &Building| {
            ring(b.at, b.size, 1).into_iter().filter_map(|p| Some((way.dist(&self.map, p)?, p))).min_by_key(|d| d.0)
        };
        let worth = |b: &Building| match defs.b(b.def).kind {
            Kind::Decor | Kind::Wall | Kind::Well { .. } | Kind::Shrine { .. } => None,
            _ if b.burning > 0 => None,
            // An army comes for the seat of government.
            Kind::Tax { .. } | Kind::Monument { boon: Boon::Rule(_), .. } if w.partner.is_some() => Some(0),
            Kind::Store { .. } if w.partner.is_some() => Some(24),
            Kind::Store { .. } | Kind::Tax { .. } => Some(0),
            _ if b.house.as_ref().is_some_and(|h| h.people == 0) => None,
            _ if w.partner.is_some() => Some(40),
            _ => Some(12u16),
        };
        // They spread out: a place that others have picked is less tempting.
        let picked = |id: Id| {
            let there = |w: &Walker| matches!(w.job, Job::Raid { target: Some(t), .. } if t == id);
            8 * self.walkers.iter().filter(|(_, w)| there(w)).count() as u16
        };
        let goal = self
            .buildings
            .iter()
            .filter_map(|(id, b)| {
                let (d, p) = beside(b)?;
                Some((worth(b)? + d + picked(id), id, p))
            })
            .min_by_key(|g| (g.0, g.1));
        if let Some((_, id, p)) = goal {
            w.job = Job::Raid { target: Some(id), sacked };
            w.path = way.path(&self.map, p).unwrap_or_default();
            w.wait = 1;
            return true;
        }
        // Shut out: break the nearest gate or wall.
        let wall = self
            .buildings
            .iter()
            .filter(|(_, b)| defs.b(b.def).kind == Kind::Wall)
            .filter_map(|(id, b)| beside(b).map(|(d, p)| (d, Some(id), p, b.at)));
        let gates = (0..self.map.gate.len()).filter(|i| self.map.gate[*i]).filter_map(|i| {
            let g = self.map.at(i);
            ring(g, 1, 1).into_iter().filter_map(|p| Some((way.dist(&self.map, p)?, None, p, g))).min_by_key(|d| d.0)
        });
        let Some((d, id, p, at)) = wall.chain(gates).min_by_key(|b| (b.0, b.3)) else {
            return self.go(w, Job::Leave);
        };
        if d > 0 {
            w.path = way.path(&self.map, p).unwrap_or_default();
            w.job = Job::Raid { target: id, sacked };
            // Gates are no building, so walk there and look again.
            return true;
        }
        self.breach(defs, w, id, at);
        true
    }

    /// Several blows bring down a wall or a gate.
    pub(super) fn breach(&mut self, defs: &Defs, w: &mut Walker, wall: Option<Id>, at: Pos) {
        w.wait = 30;
        w.aim = Some(at);
        match wall {
            Some(id) => {
                let b = self.buildings.get_mut(id).unwrap();
                b.damage += RISK_FULL / 12;
                if b.damage < RISK_FULL {
                    return;
                }
                self.demolish(defs, id, true);
            }
            None => {
                if self.rng.below(10) > 0 {
                    return;
                }
                let i = self.map.i(at);
                self.map.gate[i] = false;
            }
        }
        self.event(Some(at), EventKind::Breach);
        self.rebuild(defs);
    }

    /// At the door: rob the place, set it alight, and move on.
    pub(super) fn sack(&mut self, defs: &Defs, w: &mut Walker, id: Id, sacked: u8) -> bool {
        let b = self.buildings.get(id).unwrap();
        if defs.b(b.def).kind == Kind::Wall {
            let at = b.at;
            self.breach(defs, w, Some(id), at);
            return true;
        }
        if w.served == 0 {
            // It takes a while to break in.
            w.served = 1;
            w.wait = 60;
            w.aim = Some(b.at);
            return true;
        }
        w.served = 0;
        let (at, kind) = (b.at, defs.b(b.def).id.clone());
        let seat = matches!(defs.b(b.def).kind, Kind::Tax { .. } | Kind::Monument { boon: Boon::Rule(_), .. });
        let b = self.buildings.get_mut(id).unwrap();
        if w.cargo.is_none()
            && let Some(g) = Good::ALL.iter().max_by_key(|g| b.free(**g))
        {
            let n = b.free(*g).min(LOAD);
            if n > 0 {
                b.stock[g.i()] -= n;
                w.cargo = Some((*g, n));
            }
        }
        if b.burning == 0 {
            b.kindle();
            self.fortunes.fray.sacked += 1;
            self.event(Some(at), EventKind::Sacked { kind });
        }
        if let Some(n) = w.partner.filter(|_| seat) {
            self.city_falls(defs, n as usize);
            return self.go(w, Job::Leave);
        }
        if sacked + 1 >= 2 {
            return self.go(w, Job::Leave);
        }
        w.job = Job::Raid { target: None, sacked: sacked + 1 };
        w.path.clear();
        true
    }

    /// Towers shoot, and a raid ends when nobody is left of it.
    pub(crate) fn defend(&mut self, defs: &Defs) {
        if !self.city.fighting {
            return;
        }
        if self.tick.is_multiple_of(20) {
            for id in self.buildings.ids() {
                let b = self.buildings.get(id).unwrap();
                let Kind::Tower { range } = defs.b(b.def).kind else { continue };
                if !self.staffed(defs, b) {
                    continue;
                }
                let (at, size) = (b.at, b.size);
                let near = self
                    .walkers
                    .iter()
                    .filter(|(_, w)| w.kind == WalkerKind::Raider)
                    .map(|(i, w)| ((dist_to_rect(w.tile, at, size), i), w.tile))
                    .filter(|(k, _)| k.0 <= range)
                    .min_by_key(|(k, _)| *k);
                let shot = near.map(|n| n.1);
                self.buildings.get_mut(id).unwrap().aim = shot;
                if let Some(((_, foe), _)) = near {
                    let blow = 5 + self.rng.below(3) as i16;
                    let blow = self.aimed(defs, blow);
                    self.wound(defs, foe, blow);
                }
            }
        }
        if self.raiders() == 0 {
            self.city.fighting = false;
            for (_, b) in self.buildings.iter_mut() {
                b.aim = None;
            }
            for c in &mut self.city.companies {
                if c.post.is_some() {
                    c.morale = (c.morale + 20).min(100);
                }
            }
            self.raid_beaten(defs);
            self.event(None, EventKind::RaidOver);
        }
    }
}
