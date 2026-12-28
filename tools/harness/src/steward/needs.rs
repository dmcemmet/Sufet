//! Water, food, houses, safety and beauty.
use super::*;

impl Steward {
    /// People without work, in per cent. Where places stand empty all the same, they
    /// live on streets that do not lead there, and more places would not help them.
    pub(super) fn idle(w: &World) -> i32 {
        if w.city.jobs > w.city.workforce { 0 } else { w.jobless_percent() }
    }
    pub(super) fn safety(&mut self, s: &mut Session, _: &Look) -> bool {
        if self.manner == Manner::Careless {
            return false;
        }
        for (kind, of) in [("watchpost", true), ("mason", false)] {
            if self.count(s, "house") >= 6 && self.count(s, kind) == 0 {
                return self.build(s, kind, self.middle(), 0);
            }
            // A meter that keeps rising is out of the patrols' way.
            let worst =
                s.world.buildings.iter().map(|(_, b)| (if of { b.fire } else { b.damage }, b.at)).max_by_key(|b| b.0);
            if let Some((level, at)) = worst
                && level > 550
                && self.waited(s, kind, 40)
                // Some places no patrol reaches, however many there are.
                && self.count(s, kind) <= s.world.buildings.iter().count() as i32 / 16
                && self.build(s, kind, at, 0)
            {
                return true;
            }
        }
        false
    }

    /// The place with most of these around it.
    pub(super) fn crowd(places: &[Pos], reach: i32) -> Option<Pos> {
        places.iter().copied().max_by_key(|p| places.iter().filter(|q| q.dist(*p) <= reach).count())
    }

    pub(super) fn water(&mut self, s: &mut Session, l: &Look) -> bool {
        let dry: Vec<Pos> = l.lacking.iter().filter(|n| n.0 == Need::Water).map(|n| n.1).collect();
        let Some(at) = Self::crowd(&dry, 4) else { return false };
        // The well has to stand within its reach of the thirsty.
        let w = &s.world;
        let Some(def) = &Self::known(s, "well") else { return false };
        // Where it helps the most of them, and then as near to them as can be.
        let worth = |p: &Pos| {
            let far = dry.iter().map(|h| dist_to_rect(*p, *h, 2)).filter(|v| *v <= 4);
            let (n, sum) = far.fold((0, 0), |(n, sum), v| (n + 1, sum + v));
            (n, -sum, std::cmp::Reverse(*p))
        };
        let free = |p: &Pos| w.can_place(def, *p).is_ok() && !self.streets.contains(p);
        let spot = area(&w.map, at, 2, 4).filter(free).max_by_key(worth);
        if let Some(p) = spot {
            return self.give(s, Command::Build { kind: "well".into(), at: p });
        }
        self.sweet(s, at)
    }

    pub(super) fn sweet(&mut self, s: &mut Session, near: Pos) -> bool {
        let people = s.world.city.people;
        let store: i32 = s.world.buildings.iter().map(|(_, b)| b.water).sum();
        let cisterns = self.count(s, "cistern");
        // A cistern waters about 280 people from one winter to the next.
        if cisterns * 260 < people.max(1) && s.world.city.money > 300 && self.waited(s, "cistern", 24) {
            return self.build(s, "cistern", near, 0);
        }
        // A fountain that no cistern feeds needs one, not another fountain.
        let dry = |b: &&Building| match s.defs.b(b.def).kind {
            Kind::Fountain { reach, .. } => s.world.cistern_for(&s.defs, b.at, 1, reach).is_none(),
            _ => false,
        };
        let unfed = s.world.buildings.iter().map(|(_, b)| b).find(dry).map(|b| b.at);
        if let Some(at) = unfed {
            return self.waited(s, "cistern", 48) && self.build(s, "cistern", at, 0);
        }
        if cisterns > 0 && self.count(s, "fountain") * 250 < people && self.waited(s, "fountain", 60) {
            return self.build(s, "fountain", near, 0);
        }
        if store < people * 3 && s.world.date().month == 3 && self.waited(s, "cistern", 100) {
            return self.build(s, "cistern", near, 0);
        }
        false
    }

    pub(super) fn food(&mut self, s: &mut Session, l: &Look) -> bool {
        let people = s.world.city.people;
        if people < 40 {
            return false;
        }
        let eaten = people * s.defs.rules.food_use + 300;
        // Never all that a place can give: hands are short, boats are far out, and
        // a great harvest is a year away.
        let gives = |b: &Building| match &s.defs.b(b.def).kind {
            Kind::Producer { output: (g, n), .. } if g.is_food() => (n * 3 / 4).min(900),
            _ => 0,
        };
        let made: i32 = s.world.buildings.iter().map(|(_, b)| gives(b)).sum();
        let hungry = l.lacking.iter().filter(|n| n.0 == Need::Food).count() as i32;
        if made == 0 || self.count(s, "granary") == 0 {
            return if made == 0 { self.farm(s) } else { self.build(s, "granary", self.middle(), 0) };
        }
        if self.count(s, "bazaar") == 0 {
            return self.build(s, "bazaar", self.middle(), 0);
        }
        let stored: i32 = Good::ALL.iter().filter(|g| g.is_food()).map(|g| s.world.stored(&s.defs, *g)).sum();
        // Full granaries feed nobody twice.
        if made * 100 < eaten * 125 && stored < people * 4 && self.waited(s, "farm", 12) {
            return self.farm(s);
        }
        if self.count(s, "granary") * 300 < people
            && stored > self.count(s, "granary") * 2100
            && self.waited(s, "granary", 60)
        {
            return self.build(s, "granary", self.middle(), 0);
        }
        // Food in store and hungry houses: too few sellers.
        if stored > 300 && hungry * 5 > l.homes && self.waited(s, "bazaar", 60) {
            let at = l.lacking.iter().find(|n| n.0 == Need::Food).unwrap().1;
            return self.build(s, "bazaar", at, 0);
        }
        false
    }

    /// For a varied table: a kind of food that nobody grows here yet.
    fn another_food(&mut self, s: &mut Session) -> bool {
        self.last.insert("farm".into(), s.world.day());
        let kinds = Self::fields(s);
        kinds.into_iter().any(|(k, _)| self.count(s, &k) == 0 && self.build(s, &k, self.middle(), 14))
    }
    /// Whichever source of food there is least of.
    pub(super) fn farm(&mut self, s: &mut Session) -> bool {
        self.last.insert("farm".into(), s.world.day());
        let mut kinds = Self::fields(s);
        // One of each, and two of the quays; what is harvested once a year last.
        kinds.sort_by_key(|(k, slow)| (self.count(s, k) - (k == "fishing_quay") as i32, *slow));
        kinds.into_iter().any(|(k, _)| self.build(s, &k, self.middle(), 14))
    }
    /// All that can give food here, and whether it does so only once a year.
    fn fields(s: &Session) -> Vec<(String, bool)> {
        let grows = |d: &&BuildingDef| {
            matches!(&d.kind, Kind::Producer { output: (g, _), .. } if g.is_food()) && s.world.may_build(&d.id)
        };
        let field = |d: &BuildingDef| (d.id.clone(), matches!(d.kind, Kind::Producer { harvest: Some(_), .. }));
        s.defs.buildings.iter().filter(grows).map(field).collect()
    }

    pub(super) fn grow(&mut self, s: &mut Session, l: &Look) -> bool {
        let c = &s.world.city;
        let want = s.world.scenario.goals.iter().find(|g| g.metric == "people").map_or(800, |g| g.want as i32);
        let want = if self.manner == Manner::Thorough { want.max(1500) } else { want };
        // Work without hands calls for people beyond the goal.
        let short = c.jobs > c.workforce;
        if l.empty >= 3 || c.mood < 0 || (l.jobless > 18 && c.people > 150) || (c.people > want * 5 / 4 && !short) {
            return false;
        }
        // Do not outrun the food.
        if c.people > 150 && l.lacking.iter().filter(|n| n.0 == Need::Food && n.2).count() > 4 {
            return false;
        }
        for r in self.rows.clone() {
            for x in 0..WIDE {
                for y in [1, 3] {
                    let at = pos(self.site.x + x, self.site.y + r * BLOCK + y);
                    // Two columns of four houses on each side of the middle street.
                    let col = if x > WIDE / 2 { x - WIDE / 2 } else { x };
                    // One plot in eight stays green, for wells, shrines and gardens.
                    let green = col == 3 && y == 3;
                    if col % 2 == 1 && !green && footprint(at, 2).all(|p| self.homes.contains(&p)) {
                        let kind = s.defs.find("house").unwrap();
                        if s.world.can_place(&s.defs.buildings[kind], at).is_ok()
                            && self.give(s, Command::Build { kind: "house".into(), at })
                        {
                            return true;
                        }
                    }
                }
            }
        }
        self.open_row(s)
    }

    /// Whether silver runs out faster than it comes in.
    pub(super) fn losing(s: &Session) -> bool {
        let c = &s.world.city;
        let spare = c.last_year.net() + c.last_year.building;
        s.world.day() > DAYS_PER_YEAR && spare < 0 && c.money < 4000
    }

    /// The newest clay pit, on a map where clay lies in patches.
    pub(super) fn pit(&self, s: &Session) -> Option<Pos> {
        let pits = s.world.buildings.iter().map(|b| b.1).filter(|b| s.defs.b(b.def).id == "clay_pit");
        pits.max_by_key(|b| b.built).filter(|_| s.world.map.has_clay).map(|b| b.at)
    }

    /// What houses ask for before they improve.
    pub(super) fn wants(&mut self, s: &mut Session, l: &Look) -> bool {
        let mut n: Vec<(usize, Need, Pos)> = vec![];
        for (need, at, _) in l.lacking.iter().filter(|n| n.0 != Need::Beauty) {
            match n.iter_mut().find(|x| x.1 == *need) {
                Some(x) => x.0 += 1,
                None => n.push((1, *need, *at)),
            }
        }
        n.sort_by_key(|x| std::cmp::Reverse(x.0));
        for (count, need, _) in n {
            if count < 3 {
                break;
            }
            let places: Vec<Pos> = l.lacking.iter().filter(|x| x.0 == need).map(|x| x.1).collect();
            let at = Self::crowd(&places, 6).unwrap();
            let done = match need {
                Need::SweetWater => self.sweet(s, at),
                Need::MoreFood { .. } => self.waited(s, "farm", 60) && self.another_food(s),
                Need::Visit(Service::Faith) => {
                    let w = &s.world;
                    let Some(def) = &Self::known(s, "shrine") else { continue };
                    let p = area(&w.map, at, 2, 4)
                        .filter(|p| w.can_place(def, *p).is_ok() && !self.streets.contains(p))
                        .min_by_key(|p| self.homes.contains(p));
                    p.is_some_and(|at| self.give(s, Command::Build { kind: "shrine".into(), at }))
                }
                Need::Culture { have, .. } => {
                    let kind = if have == 0 { "stage" } else { "wrestling_ground" };
                    // Another stage is no help while those that stand have no players.
                    let c = &s.world.city;
                    let players = c.priorities.iter().take(4).any(|x| *x == Sector::Services);
                    if c.jobs > c.workforce && !players && self.count(s, kind) > 0 {
                        self.give(s, Command::Priority { sector: Sector::Services, rank: 2 })
                    } else {
                        self.more(s, kind, at, l)
                    }
                }
                Need::Visit(Service::Healer) => self.more(s, "healer", at, l),
                Need::Ware(g @ (Good::Linen | Good::Cloth)) if s.world.stored(&s.defs, g) < s.world.city.people / 4 => {
                    self.clothe(s, g)
                }
                Need::Ware(_) if s.world.stored(&s.defs, Good::Pottery) > 200 => self.more(s, "bazaar", at, l),
                _ => false,
            };
            if done {
                return true;
            }
        }
        let temple = s.world.scenario.goals.iter().any(|g| g.metric == "count.temple");
        if temple && self.count(s, "temple") == 0 && s.world.city.people > 250 {
            return self.build(s, "temple", self.middle(), 0);
        }
        let people = s.world.city.people;
        if l.jobless > 2
            && people > self.count(s, "counting_house") * 450
            && self.count(s, "counting_house") > 0
            && self.waited(s, "counting_house", 90)
        {
            return self.build(s, "counting_house", self.middle(), 0);
        }
        false
    }

    /// Linen or cloth for the homes: made here where the ground allows it, else bought.
    fn clothe(&mut self, s: &mut Session, good: Good) -> bool {
        // One field and one loom clothe some twelve hundred people from harvest to harvest.
        // Ships' sails take as much again.
        let sails = good == Good::Linen && self.count(s, "shipyard") > 0;
        let n = 1 + s.world.city.people / 900 + sails as i32;
        let makers = if good == Good::Linen { ["flax_field", "linen_weaver"] } else { ["sheepfold", "weaver"] };
        // Where hands are short, it is cheaper to buy than to make.
        let idle = Self::idle(&s.world) >= 3;
        // Linen is worth taking hands from other work. Wool is not.
        let hands = idle || good == Good::Linen && s.world.offers(&s.defs, good, false, None).is_empty();
        for kind in makers.into_iter().filter(|_| hands) {
            let known = Self::known(s, kind).is_some_and(|d| s.world.city.money > d.cost + 300);
            if known && self.count(s, kind) < n && self.waited(s, kind, 40) && self.build(s, kind, self.middle(), 10) {
                return true;
            }
        }
        if s.world.city.money > 1000 {
            self.obtain(s, good, 3 * LOAD);
        }
        false
    }

    pub(super) fn more(&mut self, s: &mut Session, kind: &str, at: Pos, l: &Look) -> bool {
        (l.jobless > 4 || Self::rich(s))
            && self.count(s, kind) * 28 < l.homes + 20
            && self.waited(s, kind, 60)
            && self.build(s, kind, at, 0)
    }

    /// Gardens and statues where a little beauty would lift a house.
    pub(super) fn adorn(&mut self, s: &mut Session, l: &Look) {
        let n = s.world.city.money / 700;
        let ugly: Vec<Pos> = l.lacking.iter().filter(|n| n.0 == Need::Beauty).map(|n| n.1).collect();
        for _ in 0..n.min(6) {
            let Some(at) = Self::crowd(&ugly, 3) else { return };
            let w = &s.world;
            let statue = w.may_build("statue") && w.city.money > 1500 && w.city.people > 300;
            let kind = if statue { "statue" } else { "garden" };
            let Some(def) = &Self::known(s, kind) else { return };
            let spot = area(&w.map, at, 2, 3)
                .filter(|p| w.can_place(def, *p).is_ok() && !self.streets.contains(p))
                .min_by_key(|p| (self.homes.contains(p), p.dist(at)));
            let Some(p) = spot else { return };
            self.give(s, Command::Build { kind: kind.into(), at: p });
        }
    }
}
