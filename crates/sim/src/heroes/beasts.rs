//! Beasts: how they come, sleep, hunt for buildings, and die.
use super::*;

impl World {
    pub(super) fn beasts_come(&mut self, defs: &Defs) {
        let d = self.date();
        for o in self.legends.omens.clone() {
            if (o.year, o.month, 0) != (d.year, d.month, d.day) {
                continue;
            }
            let Some(beast) = defs.lore.beast(&o.beast) else { continue };
            let Some(lair) = self.lair(defs.lore.beasts[beast].shore) else { continue };
            let until = self.tick + FIRST_SLEEP * TICKS_PER_DAY;
            let w = self.enter(WalkerKind::Beast, None, lair, Job::Lie { at: lair, until }, beast as u16);
            let walker = self.walkers.get_mut(w).expect("just entered");
            (walker.health, walker.facing) = (defs.lore.beasts[beast].health, 1);
            self.legends.dens.push(Den { beast: beast as u8, walker: w, lair });
            self.event(Some(lair), EventKind::BeastSeen { text: o.text });
        }
    }

    /// Where a beast lies down: on ground that people reach, near enough to the
    /// town to be feared, and not in it.
    pub(super) fn lair(&mut self, shore: bool) -> Option<Pos> {
        let land = self.map.flood(self.map.land_entry, true, |p| self.map.is_open(p));
        let town: Vec<(Pos, i16)> = self.buildings.iter().map(|(_, b)| (b.at, b.size)).collect();
        let far = |p: Pos| town.iter().map(|(at, size)| dist_to_rect(p, *at, *size)).min().unwrap_or(14);
        let fits = |p: &Pos| {
            let near = |r: i32, f: &dyn Fn(Pos) -> bool| area(&self.map, *p, 1, r).filter(|q| f(*q)).count();
            let inside = |v: i16, most: i16| v >= EDGE && v < most - EDGE;
            inside(p.x, self.map.w)
                && inside(p.y, self.map.h)
                && land.dist(&self.map, *p).is_some_and(|d| d > 6)
                && near(1, &|q| self.map.is_open(q) && !self.map.is_road(q)) >= if shore { 5 } else { 9 }
                && (near(2, &|q| self.map.is_water(q)) > 0) == shore
        };
        let tiles = (0..self.map.terrain.len()).map(|i| self.map.at(i));
        let mut spots: Vec<(i32, Pos)> = tiles.filter(fits).map(|p| ((far(p) - 14).abs(), p)).collect();
        spots.sort();
        // Any of the best, so that it is not always the first corner.
        spots.retain({
            let best = spots.first().map_or(0, |s| s.0);
            move |s| s.0 <= best + 2
        });
        self.rng.pick(&spots).map(|s| s.1)
    }

    pub(super) fn act_beast(&mut self, defs: &Defs, w: &mut Walker) -> Option<bool> {
        let near = |o: &Walker| o.kind == WalkerKind::Hero && o.health > 0 && o.tile.dist(w.tile) <= BOWSHOT;
        let hero = self.walkers.iter().find(|(_, o)| near(o)).map(|(id, o)| (id, o.tile));
        // It minds only the one who can hurt it.
        let hero = hero.filter(|(id, _)| {
            let h = self.walkers.get(*id).and_then(|o| o.hero(defs));
            h.is_some_and(|h| defs.lore.beast(&h.slays) == Some(w.name as usize))
        });
        if let Some((id, there)) = hero {
            if there.dist(w.tile) <= REACH {
                self.strike(defs, w, id, there);
                return Some(true);
            }
            if let Some(p) = self.close_in(w, there) {
                w.path.clear();
                self.face(w, p);
                return Some(true);
            }
        }
        match w.job {
            Job::Lie { at, .. } if at != w.tile => None,
            Job::Lie { at, until: 0 } => {
                w.job = Job::Lie { at, until: self.tick + SLEEP * TICKS_PER_DAY };
                let most = w.beast(defs).map_or(0, |b| b.health);
                w.health = (w.health + MENDS).min(most);
                Some(true)
            }
            Job::Lie { until, .. } if self.tick < until => {
                w.wait = 20;
                Some(true)
            }
            Job::Lie { .. } => Some(self.sniff_out(defs, w, 0)),
            Job::Prowl { target, eaten } => match self.buildings.get(target) {
                Some(b) if dist_to_rect(w.tile, b.at, b.size) <= 1 => Some(self.devour(defs, w, target, eaten)),
                Some(_) if !w.path.is_empty() => None,
                _ => Some(self.sniff_out(defs, w, eaten)),
            },
            _ => Some(self.crawl_back(w)),
        }
    }

    pub(crate) fn crawl_back(&self, w: &mut Walker) -> bool {
        let lair = self.legends.dens.iter().find(|d| d.beast as u16 == w.name).map_or(w.tile, |d| d.lair);
        if !self.go(w, Job::Lie { at: lair, until: 0 }) {
            // Somebody has built in the way: it sleeps where it is.
            w.job = Job::Lie { at: w.tile, until: 0 };
        }
        true
    }

    /// Go for the nearest thing that people have made.
    pub(super) fn sniff_out(&mut self, defs: &Defs, w: &mut Walker, eaten: u8) -> bool {
        let way = self.map.flood(w.tile, true, |p| self.map.is_open(p));
        let mut kinds = vec![0; defs.buildings.len()];
        self.buildings.iter().for_each(|(_, b)| kinds[b.def as usize] += 1);
        let taste = |b: &Building| match defs.b(b.def).kind {
            Kind::Monument { .. } | Kind::Hall => None,
            Kind::Decor | Kind::Wall => Some(20u16),
            // A city that has lost its only dock may never recover.
            _ if kinds[b.def as usize] == 1 => Some(400),
            _ => Some(0),
        };
        let meal = |(id, b): (Id, &Building)| {
            let beside = ring(b.at, b.size, 1).into_iter().filter_map(|p| Some((way.dist(&self.map, p)?, p)));
            let (d, p) = beside.min()?;
            Some((d + taste(b)?, id, p))
        };
        let Some((_, target, p)) = self.buildings.iter().filter_map(meal).min() else { return self.crawl_back(w) };
        w.job = Job::Prowl { target, eaten };
        w.path = way.path(&self.map, p).unwrap_or_default();
        w.wait = 1;
        true
    }

    pub(super) fn devour(&mut self, defs: &Defs, w: &mut Walker, target: Id, eaten: u8) -> bool {
        let b = self.buildings.get(target).expect("asked above");
        let at = b.at;
        w.aim = Some(at);
        w.path.clear();
        if w.served == 0 {
            w.served = 1;
            w.wait = 80;
            return true;
        }
        w.served = 0;
        let kind = defs.b(b.def).id.clone();
        self.demolish(defs, target, true);
        self.rebuild(defs);
        let beast = w.beast(defs).map_or(String::new(), |b| b.name.clone());
        self.event(Some(at), EventKind::Ravaged { beast, kind });
        if eaten + 1 >= MEAL { self.crawl_back(w) } else { self.sniff_out(defs, w, eaten + 1) }
    }

    /// A hero or a beast has been struck. True if the blow was dealt with here.
    pub(crate) fn story_wound(&mut self, defs: &Defs, id: Id) -> bool {
        let Some(w) = self.walkers.get(id) else { return true };
        let (kind, health, tile, n) = (w.kind, w.health, w.tile, w.name);
        match kind {
            WalkerKind::Hero => {
                if health < FAINT
                    && let Some(c) = self.legends.champion_mut(n as usize).filter(|c| c.at == Whereabouts::Here)
                {
                    c.at = Whereabouts::Hurt(self.tick + HEALING * TICKS_PER_DAY);
                    self.redirect(id, Job::Home);
                    let hero = defs.lore.heroes[n as usize].name.clone();
                    self.event(Some(tile), EventKind::HeroHurt { hero });
                }
            }
            WalkerKind::Beast if health <= 0 => {
                self.dismiss(defs, id);
                self.legends.dens.retain(|d| d.walker != id);
                self.legends.slain.push(n as u8);
                self.city.renown += GLORY;
                let (b, slayer) = (&defs.lore.beasts[n as usize], defs.lore.slayer(n as usize));
                let hero = slayer.map_or(String::new(), |h| defs.lore.heroes[h].name.clone());
                self.event(Some(tile), EventKind::BeastSlain { beast: b.name.clone(), hero });
            }
            WalkerKind::Beast => {}
            _ => return false,
        }
        true
    }
}
