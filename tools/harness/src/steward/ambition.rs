//! The thorough player. On top of what a careful governor does, it tries every
//! building and every order there is, each for the reason a person would have.
use super::*;

/// What a great city has, in the order it is built: kind, how many, the people
/// it takes, and how far from the homes it belongs.
const PLAN: &[(&str, i32, i32, i32)] = &[
    ("storehouse", 2, 200, 15),
    ("healer", 1, 200, 0),
    ("potter", 3, 220, 12),
    ("clay_pit", 2, 220, 12),
    ("olive_grove", 2, 260, 12),
    ("oil_press", 2, 280, 12),
    ("temple", 1, 250, 0),
    ("woodcutters", 1, 250, 12),
    ("flax_field", 1, 240, 12),
    ("linen_weaver", 1, 250, 8),
    ("sheepfold", 1, 280, 12),
    ("weaver", 1, 300, 8),
    ("stage", 1, 300, 0),
    ("wrestling_ground", 1, 350, 0),
    ("quarry", 1, 350, 12),
    ("temple_astarte", 1, 380, 0),
    ("square", 1, 400, 0),
    ("shipyard", 1, 420, 10),
    ("storehouse", 3, 450, 15),
    ("barracks", 1, 450, 8),
    ("potter", 6, 480, 12),
    ("clay_pit", 4, 480, 12),
    ("olive_grove", 4, 490, 12),
    ("oil_press", 4, 500, 12),
    ("copper_mine", 1, 500, 12),
    ("foundry", 1, 500, 15),
    ("bronzesmith", 1, 520, 12),
    ("tower", 1, 520, 0),
    ("scribal_school", 1, 550, 0),
    ("letters_court", 1, 550, 0),
    ("murex_landing", 1, 580, 25),
    ("dyeworks", 1, 600, 30),
    ("temple_eshmun", 1, 620, 0),
    ("singers_school", 1, 640, 0),
    ("banquet_hall", 1, 640, 0),
    ("arsenal", 1, 660, 10),
    ("robe_maker", 1, 660, 10),
    ("storehouse", 4, 700, 15),
    ("flax_field", 2, 700, 12),
    ("linen_weaver", 2, 700, 8),
    ("iron_mine", 1, 700, 12),
    ("bloomery", 1, 700, 15),
    ("blacksmith", 1, 720, 12),
    ("temple_baal", 1, 740, 0),
    ("water_boats", 1, 750, 0),
    ("silver_mine", 1, 760, 12),
    ("mint", 1, 780, 10),
    ("dock", 2, 800, 10),
    ("storehouse", 6, 900, 15),
    ("barracks", 2, 900, 8),
];
/// Raised one after another.
const GREAT_WORKS: &[&str] = &["mole", "palace", "royal_tomb", "great_temple", "great_temple_eshmun"];
const ORNAMENTS: &[&str] = &["palms", "paving", "pillar", "lotus_pool", "pavilion", "sphinx"];
const MOST: usize = 5;

impl Steward {
    /// What costs nothing, and so is done even in debt.
    pub(super) fn manage(&mut self, s: &mut Session) {
        self.retrench(s);
        self.reopen(s);
        self.throttle(s);
        self.market(s);
    }
    pub(super) fn aspire(&mut self, s: &mut Session, l: &Look) {
        self.stalls(s, l);
        self.abroad(s);
        self.honour_gods(s);
        // A great city needs silver in hand for a bad year.
        if s.world.city.money < 700 + s.world.city.people / 2 || s.world.city.fighting {
            return;
        }
        let _ = self.project(s) || self.great_work(s) || self.ferry(s);
        if s.world.city.money > 2500 {
            let _ = self.noble(s) || self.ornament(s, l) || self.avenue(s) || self.rampart(s);
        }
        self.tidy(s);
    }

    /// Goods lie in the stores and homes go without: too few hands carry them.
    fn stalls(&mut self, s: &mut Session, l: &Look) -> bool {
        let short = |n: &&(Need, Pos, bool)| match n.0 {
            Need::Ware(g) if !s.defs.is_luxury(g) => s.world.stored(&s.defs, g) > 300,
            Need::Food => true,
            _ => false,
        };
        let homes: Vec<Pos> = l.lacking.iter().filter(short).map(|n| n.1).collect();
        homes.len() > 6
            && self.count(s, "bazaar") * 8 < l.homes
            && self.waited(s, "bazaar", 32)
            && Self::crowd(&homes, 6).is_some_and(|at| self.build(s, "bazaar", at, 0))
    }

    /// Whether the city has people for a new workplace. A young town must grow
    /// into its first ones, nobody waits to plant corn, and the first of its
    /// kind (or a great work, which ends) is worth some empty posts elsewhere.
    pub(super) fn hands(&self, s: &Session, d: &BuildingDef) -> bool {
        let c = &s.world.city;
        let easy = c.people < 800 || d.workers == 0 || d.sector == Some(Sector::Food);
        let margin = if self.count(s, &d.id) == 0 { 110 } else { 100 };
        easy || c.jobs + d.workers <= c.workforce * margin / 100
    }

    /// Too few hands: see to food, order and taxes first, and if that does not
    /// help, close the workplace that would be missed least.
    fn retrench(&mut self, s: &mut Session) {
        use Sector::*;
        let c = &s.world.city;
        let (jobs, hands) = (c.jobs, c.workforce);
        const FIRST: [Sector; 8] = [Food, Water, Safety, Storage, Services, Works, Industry, Trade];
        if jobs > hands && c.priorities[..FIRST.len()] != FIRST {
            for (rank, sector) in FIRST.into_iter().enumerate() {
                self.give(s, Command::Priority { sector, rank });
            }
        }
        // In debt, soldiers go home and idle workplaces save their wages.
        let c = &s.world.city;
        let (broke, quiet) = (c.money < -500, c.threats.is_empty() && !c.fighting);
        let company = c.companies.iter().find(|c| !c.away && c.guests.is_none()).map(|c| c.id);
        if let Some(company) = company.filter(|_| broke && quiet && self.waited(s, "disband", 48)) {
            self.last.insert("disband".into(), s.world.day());
            self.give(s, Command::Disband { company });
        }
        if jobs * 100 <= hands * 108 && !broke || !self.waited(s, "retrench", 16) {
            return;
        }
        self.last.insert("retrench".into(), s.world.day());
        // Bread, jars and oil keep a city; ships, arms and marble can wait.
        const SPARE: [&str; 12] = [
            "arsenal",
            "iron_mine",
            "bloomery",
            "blacksmith",
            "copper_mine",
            "foundry",
            "bronzesmith",
            "shipyard",
            "woodcutters",
            "quarry",
            "silver_mine",
            "tower",
        ];
        let rank = |b: &Building| SPARE.iter().position(|k| *k == s.defs.b(b.def).id);
        let spare = s.world.buildings.iter().map(|b| b.1).filter(|b| !b.closed && rank(b).is_some());
        if let Some(at) = spare.min_by_key(|b| (rank(b), b.at)).map(|b| b.at) {
            self.give(s, Command::Close { at, closed: true });
        }
    }
    /// Hands to spare again: open what was closed, if it makes nothing that is
    /// already plentiful (see `throttle`).
    fn reopen(&mut self, s: &mut Session) {
        let c = &s.world.city;
        let spare = c.workforce * 97 / 100 - c.jobs;
        let idle = |b: &&Building| {
            let d = s.defs.b(b.def);
            c.money > 500 && b.closed && !matches!(d.kind, Kind::Producer { .. }) && d.workers <= spare
        };
        let at = s.world.buildings.iter().map(|b| b.1).find(idle).map(|b| b.at);
        if let Some(at) = at {
            self.give(s, Command::Close { at, closed: false });
        }
    }

    /// Like `build`, but remembers a kind for which there is no place.
    fn attempt(&mut self, s: &mut Session, kind: &str, near: Pos, apart: i32) -> bool {
        if !self.waited(s, &format!("no {kind}"), DAYS_PER_YEAR) {
            return false;
        }
        let ok = self.build(s, kind, near, apart);
        if !ok && s.world.city.money > 3000 {
            self.last.insert(format!("no {kind}"), s.world.day());
        }
        ok
    }

    fn project(&mut self, s: &mut Session) -> bool {
        // Luxuries wait until the city can earn its bread.
        if !self.in_reach(s) || self.count(s, "counting_house") == 0 {
            return false;
        }
        let people = s.world.city.people;
        for (kind, n, from, apart) in PLAN {
            let Some(cost) = Self::known(s, kind).map(|d| d.cost) else { continue };
            let due = people >= *from && self.count(s, kind) < *n && s.world.city.money > cost + 900;
            if due && self.waited(s, kind, 40) {
                // Towers look the way that raiders come, and kilns stand by the clay.
                let near = match *kind {
                    "tower" => self.gate(s),
                    "potter" => self.pit(s).unwrap_or(self.middle()),
                    _ => self.middle(),
                };
                if !self.attempt(s, kind, near, *apart) {
                    continue;
                }
                return true;
            }
        }
        false
    }

    /// The street corner nearest to the road from abroad.
    pub(super) fn gate(&self, s: &Session) -> Pos {
        let near = |p: &&Pos| p.dist(s.world.map.land_entry);
        self.streets.iter().filter(|p| s.world.map.is_road(**p)).min_by_key(near).copied().unwrap_or(self.middle())
    }

    /// The monument being raised now, or the next one.
    fn great_work(&mut self, s: &mut Session) -> bool {
        if s.world.city.people < 480 || self.count(s, "quarry") == 0 {
            return false;
        }
        // Every city has its own order.
        let first = s.seed as usize % GREAT_WORKS.len();
        for kind in GREAT_WORKS.iter().cycle().skip(first).take(GREAT_WORKS.len()) {
            if self.count(s, kind) == 0 {
                let Some(cost) = Self::known(s, kind).map(|d| d.cost) else { continue };
                if s.world.city.money > cost + 1500 && self.attempt(s, kind, self.middle(), 4) {
                    self.give(s, Command::Priority { sector: Sector::Works, rank: 3 });
                    return true;
                }
            } else if s.world.metric(&s.defs, &format!("done.{kind}"), None) == Some(0) {
                return false;
            }
        }
        // A finished tomb lies far from the watchmen's rounds, and thieves know it.
        let robbed = s.world.buildings.iter().find(|(_, b)| s.world.digging(&s.defs, b).is_some_and(|d| d > 60));
        let at = robbed.map(|b| b.1.at);
        at.is_some_and(|at| self.waited(s, "watchpost", 100) && self.build(s, "watchpost", at, 0))
    }

    /// A plot for a great family, where the city is at its best.
    fn noble(&mut self, s: &mut Session) -> bool {
        self.fine_market(s) || self.great_house(s)
    }
    /// One luxury market for every four great houses, in the middle of them.
    pub(super) fn fine_market(&mut self, s: &mut Session) -> bool {
        let great = |b: &&Building| s.defs.b(b.def).id == "great_house";
        let homes: Vec<Pos> = s.world.buildings.iter().map(|b| b.1).filter(great).map(|b| b.at).collect();
        if self.count(s, "luxury_market") * 4 >= homes.len() as i32 || !self.waited(s, "luxury_market", 40) {
            return false;
        }
        self.last.insert("luxury_market".into(), s.world.day());
        Self::crowd(&homes, 12).is_some_and(|at| self.build(s, "luxury_market", at, 0))
    }
    fn great_house(&mut self, s: &mut Session) -> bool {
        let people = s.world.city.people;
        if people < 500 || self.count(s, "great_house") >= (people / 250).min(6) || !self.waited(s, "great_house", 60) {
            return false;
        }
        self.last.insert("great_house".into(), s.world.day());
        if [Good::Pottery, Good::Oil].iter().any(|g| s.world.stored(&s.defs, *g) < LOAD) {
            return false;
        }
        self.build(s, "great_house", self.middle(), 0)
    }

    /// One more thing of beauty where a house or a great family asks for it.
    fn ornament(&mut self, s: &mut Session, l: &Look) -> bool {
        let earned = s.world.honours() as i32 > self.count(s, "stele");
        let kind = if earned { "stele" } else { ORNAMENTS.iter().copied().min_by_key(|k| self.count(s, k)).unwrap() };
        if !self.waited(s, "ornament", 24) {
            return false;
        }
        let ugly: Vec<Pos> = l.lacking.iter().filter(|n| n.0 == Need::Beauty).map(|n| n.1).collect();
        let near = Self::crowd(&ugly, 4).unwrap_or(self.middle());
        self.last.insert("ornament".into(), s.world.day());
        if !self.build(s, kind, near, 0) {
            return false;
        }
        // Too far off to please anybody: think again.
        let at = s.world.buildings.iter().filter(|(_, b)| s.defs.b(b.def).id == kind).max_by_key(|(_, b)| b.built);
        let far = at.is_some_and(|(_, b)| b.at.dist(near) > 8);
        if !earned && far && self.waited(s, "second thoughts", 4 * DAYS_PER_YEAR) {
            self.give(s, Command::Undo);
            self.last.insert("second thoughts".into(), s.world.day());
        }
        true
    }

    /// Pave the streets of the town, one after another.
    fn avenue(&mut self, s: &mut Session) -> bool {
        if s.world.city.money < 4000 || !self.waited(s, "avenue", 48) {
            return false;
        }
        self.last.insert("avenue".into(), s.world.day());
        for r in self.rows.clone() {
            let y = self.site.y + r * BLOCK;
            let (from, to) = (pos(self.site.x, y), pos(self.site.x + WIDE - 1, y));
            if self.give(s, Command::Avenue { from, to }) {
                return true;
            }
        }
        false
    }

    /// A stretch of wall on the side from which raiders come, beside the tower.
    fn rampart(&mut self, s: &mut Session) -> bool {
        let tower = s.world.buildings.iter().find(|(_, b)| s.defs.b(b.def).id == "tower").map(|b| b.1.at);
        let Some(tower) = tower.filter(|_| self.count(s, "wall") < 5) else { return false };
        let Some(wall) = Self::known(s, "wall") else { return false };
        let free =
            |p: Pos| s.world.can_place(&wall, p).is_ok() && !self.homes.contains(&p) && !self.streets.contains(&p);
        let run = |a: Pos, d: (i16, i16)| (0..5).all(|i| free(pos(a.x + d.0 * i, a.y + d.1 * i)));
        let best = area(&s.world.map, tower, 2, 5)
            .flat_map(|a| [(a, (1, 0)), (a, (0, 1))])
            .filter(|(a, d)| run(*a, *d))
            .min_by_key(|(a, _)| a.dist(s.world.map.land_entry));
        let Some((from, d)) = best else { return false };
        let to = pos(from.x + d.0 * 4, from.y + d.1 * 4);
        self.give(s, Command::Fill { kind: "wall".into(), from, to })
    }

    /// Two landings on facing shores, and a farmstead on the far one.
    fn ferry(&mut self, s: &mut Session) -> bool {
        if s.world.city.people < 450 || self.count(s, "ferry") > 0 || !self.waited(s, "ferry", 2 * DAYS_PER_YEAR) {
            return false;
        }
        self.last.insert("ferry".into(), s.world.day());
        let (dist, _) = self.distances(s);
        let m = &s.world.map;
        let Some(def) = Self::known(s, "ferry") else { return false };
        let open = |p: Pos| m.is_open(p) && !m.is_road(p) && !self.homes.contains(&p) && !self.streets.contains(&p);
        let landings: Vec<Pos> =
            (0..m.terrain.len()).map(|i| m.at(i)).filter(|p| s.world.can_place(&def, *p).is_ok()).collect();
        let steps =
            |p: Pos| ring(p, 2, 1).into_iter().filter(|q| m.inside(*q)).map(|q| dist[m.i(q)]).min().unwrap_or(u16::MAX);
        let near = |p: &&Pos| steps(**p) < 25;
        let far = |p: Pos| {
            // Land that no road from the town reaches, or only by a long way round.
            steps(p) > 45 && ring(p, 2, 1).into_iter().any(open)
        };
        let mut best: Option<(i32, Pos, Pos)> = None;
        for a in landings.iter().filter(near) {
            let Some(water) = ring(*a, 2, 1).into_iter().find(|q| m.is_sailable(*q)) else { continue };
            let sea = m.flood(water, false, |p| m.is_sailable(p) && p.dist(*a) < 30);
            for b in landings.iter().copied().filter(|b| b.dist(*a) < 26 && far(*b)) {
                let over = ring(b, 2, 1).into_iter().filter_map(|q| sea.dist(m, q)).min();
                if let Some(d) = over.filter(|d| (3..30).contains(d)) {
                    let score = d as i32 + steps(*a) as i32;
                    if best.is_none_or(|x| score < x.0) {
                        best = Some((score, *a, b));
                    }
                }
            }
        }
        let Some((_, a, b)) = best else { return false };
        let road = ring(b, 2, 1).into_iter().find(|q| open(*q)).unwrap();
        if !self.build(s, "ferry", a, 0) || !self.give(s, Command::Road { from: road, to: road }) {
            return false;
        }
        self.give(s, Command::Build { kind: "ferry".into(), at: b });
        // Something to fetch from over there.
        let Some(fold) = Self::known(s, "goat_fold") else { return false };
        let beside = area(&s.world.map, road, 1, 3)
            .find(|p| s.world.can_place(&fold, *p).is_ok() && ring(*p, 2, 1).contains(&road));
        beside.is_some_and(|at| self.give(s, Command::Build { kind: "goat_fold".into(), at }))
    }

    /// Clear ruins from the land kept for homes and streets.
    fn tidy(&self, s: &mut Session) {
        let ruin = |p: &&Pos| s.world.map.rubble[s.world.map.i(**p)];
        if let Some(p) = self.homes.iter().chain(&self.streets).find(ruin).copied() {
            self.give(s, Command::Clear { from: p, to: p });
        }
    }

    // Trade and the wider world

    /// How much of each good the city would like to have by it, and whether it
    /// makes the good itself.
    fn stocks(&self, s: &Session) -> [(i32, bool); Good::N] {
        let w = &s.world;
        let mut v = [(0, false); Good::N];
        for (_, b) in w.buildings.iter() {
            let d = s.defs.b(b.def);
            match &d.kind {
                Kind::Producer { inputs, output, .. } => {
                    let busy = !b.closed as i32;
                    inputs.iter().for_each(|(g, n)| v[g.i()].0 += busy * n / 4);
                    v[output.0.i()].1 |= b.workers > 0;
                }
                Kind::Mint { input, .. } => v[input.0.i()].0 += input.1 / 2,
                _ => w.materials(&s.defs, b).iter().for_each(|(g, n)| v[g.i()].0 += n - b.stock[g.i()].min(*n)),
            }
        }
        for g in [Good::Pottery, Good::Oil, Good::Linen, Good::Cloth] {
            v[g.i()].0 += 200 + w.city.people / 4;
        }
        if self.count(s, "great_house") > 0 {
            v[Good::Bronze.i()].0 += 200;
            v[Good::Purple.i()].0 += 100;
            v[Good::Robes.i()].0 += 200;
        }
        if self.count(s, "barracks") > 0 {
            v[Good::Weapons.i()].0 += 600;
        }
        // Barley for voyages and festivals.
        v[Good::Barley.i()].0 += 900;
        for a in &w.city.asked {
            let d = &w.scenario.demands[a.demand as usize];
            v[d.good.i()].0 += d.loads * LOAD;
        }
        v
    }

    /// Close workplaces whose goods nobody waits for, and open them in need.
    pub(super) fn throttle(&self, s: &mut Session) {
        let food = |g: &Good| g.is_food();
        let eaten = s.world.city.people * s.defs.rules.food_use;
        let larder: i32 = Good::ALL.iter().filter(|g| food(g)).map(|g| s.world.stored(&s.defs, *g)).sum();
        let stocks = self.stocks(s);
        let hands = s.world.city.jobs < s.world.city.workforce;
        let mut changed = [false; Good::N];
        let mut orders = vec![];
        // The newest first.
        let mut makers: Vec<&Building> = s.world.buildings.iter().map(|b| b.1).collect();
        makers.sort_by_key(|b| std::cmp::Reverse(b.built));
        for b in makers {
            let Kind::Producer { output: (g, _), .. } = s.defs.b(b.def).kind else { continue };
            let (have, low, high) = if g.is_food() {
                (larder, eaten * 2 / 3, eaten * 5 / 4)
            } else {
                let want = stocks[g.i()].0;
                (s.world.stored(&s.defs, g), want, want + 1200)
            };
            // Demands, voyages and festivals ask for this one by name.
            let short = g.is_food() && s.world.stored(&s.defs, g) < stocks[g.i()].0;
            let closed = if have > high && !short {
                true
            } else if have < low || short || (hands && self.careful()) {
                false
            } else {
                continue;
            };
            // With hands to spare, a full store is no reason to send people home.
            let idle = Self::idle(&s.world) > 6 && self.careful();
            if closed && idle {
                continue;
            }
            // Homes fall without jars, oil and cloth, whoever has to give way.
            use Good::*;
            let vital = g.is_food() || matches!(g, Pottery | Oil | Linen | Cloth | Clay | Olives | Flax | Wool);
            if !closed && !hands && !vital {
                continue;
            }
            // One at a time: the next look will show whether that was enough.
            if b.closed != closed && !std::mem::replace(&mut changed[g.i()], true) {
                orders.push(Command::Close { at: b.at, closed });
            }
        }
        for c in orders {
            self.give(s, c);
        }
    }

    fn market(&mut self, s: &mut Session) {
        if self.count(s, "dock") == 0 {
            return;
        }
        let money = s.world.city.money;
        for (g, (want, made)) in Good::ALL.iter().zip(self.stocks(s)) {
            let have = s.world.stored(&s.defs, *g);
            if want > 0 && (!made || have * 6 < want) && money > 1500 {
                self.obtain(s, *g, want);
            } else if made && !g.is_food() {
                self.deal(s, *g, Trade::Export, want);
            } else {
                self.deal(s, *g, Trade::None, want);
            }
        }
    }

    fn abroad(&mut self, s: &mut Session) {
        let nations = s.defs.partners.len();
        // Another market, once the last one has paid for itself.
        if self.count(s, "dock") > 0 && self.waited(s, "route", 40) {
            let shut = |i: &usize| s.world.knows(&s.defs, *i) && s.world.trades(*i) && !s.world.city.routes[*i].open;
            if let Some(i) = (0..nations).filter(shut).min_by_key(|i| s.defs.partners[*i].cost) {
                let partner = s.defs.partners[i].id.clone();
                let ready = s.world.city.money > s.defs.partners[i].cost + 900;
                if ready && self.give(s, Command::Route { partner }) {
                    self.last.insert("route".into(), s.world.day());
                }
            }
        }
        // What is short may be had for the asking.
        for (g, (want, _)) in Good::ALL.iter().zip(self.stocks(s)) {
            if want == 0 || s.world.stored(&s.defs, *g) * 2 > want {
                continue;
            }
            let least = if g.is_food() { GIVES_FOOD } else { GIVES_GOODS };
            let has = |i: &usize| s.defs.partners[*i].sells.iter().any(|o| o.good == *g);
            let willing = (0..nations)
                .find(|i| has(i) && s.world.knows(&s.defs, *i) && s.world.grants(&s.defs, *i, least).is_ok());
            if let Some(i) = willing {
                let nation = s.defs.partners[i].id.clone();
                self.give(s, Command::Ask { nation, good: *g });
            }
        }
        self.voyages(s);
        if s.world.games_open() && s.world.city.champion.is_none() && s.world.city.money > 800 {
            let trained = s.world.city.money > 2000;
            let art = Art::ALL.iter().copied().max_by_key(|a| s.world.games_chance(&s.defs, *a, trained));
            self.give(s, Command::Compete { art: art.unwrap(), trained });
        }
    }

    /// Ships found colonies and look for wonders; the rest carry cargo.
    pub(super) fn voyages(&mut self, s: &mut Session) {
        let mut waiting = false;
        for i in (0..s.defs.ventures.len()).filter(|i| s.world.can_venture(&s.defs, *i)).collect::<Vec<_>>() {
            let v = &s.defs.ventures[i];
            waiting = true;
            if s.world.city.people < 500 || s.world.city.money < v.money + 1500 {
                continue;
            }
            let (id, escort) = (v.id.clone(), s.world.city.galleys > 2);
            if s.world.city.ships == 0 && !s.world.date().is_rainy() {
                // Call one home from the trade routes.
                let on = (0..s.defs.partners.len()).find(|i| s.world.city.routes[*i].ships > 0);
                if let Some(i) = on.filter(|_| self.waited(s, "recall", DAYS_PER_YEAR)) {
                    let partner = s.defs.partners[i].id.clone();
                    self.give(s, Command::Ship { partner, add: false });
                    self.last.insert("recall".into(), s.world.day());
                }
            }
            if self.give(s, Command::Venture { id, escort }) {
                return;
            }
        }
        if s.world.city.ships > waiting as i32 {
            let open = |i: &usize| s.world.city.routes[*i].open && s.world.by_sea(&s.defs.partners[*i]);
            let route = (0..s.defs.partners.len()).filter(open).min_by_key(|i| s.world.city.routes[*i].ships);
            if let Some(i) = route {
                let partner = s.defs.partners[i].id.clone();
                self.give(s, Command::Ship { partner, add: true });
            }
        }
    }

    /// The best festival the city can afford, for the god who has had least.
    fn honour_gods(&mut self, s: &mut Session) {
        let w = &s.world;
        if w.tick < w.city.feast_after || w.city.festival.is_some() || w.city.money < 1500 {
            return;
        }
        let served = God::ALL.iter().copied().filter(|g| w.devotion_goal(&s.defs, *g) > 0);
        let Some(god) = served.min_by_key(|g| w.city.devotion[g.i()]) else { return };
        for scale in [Scale::Grand, Scale::Great, Scale::Common] {
            if self.give(s, Command::Feast { god, scale }) {
                return;
            }
        }
    }

    // War

    /// Once a day: raise men, meet raiders, and settle old scores.
    pub(super) fn guard(&mut self, s: &mut Session) {
        if self.count(s, "barracks") == 0 {
            return;
        }
        let own: Vec<Company> = s.world.city.companies.iter().filter(|c| c.guests.is_none()).cloned().collect();
        let least = if Self::arming(s) { 350 } else { 1500 };
        // Peace: men with nothing left to guard against cost more than they earn.
        let quiet = self.careful()
            && !s.world.scenario.lively
            && s.world.city.threats.is_empty()
            && s.world.scenario.raids.iter().all(|r| r.year < s.world.date().year);
        if quiet && own.len() > 1 && Self::saving(s) {
            self.give(s, Command::Disband { company: own[0].id });
            return;
        }
        if s.world.city.money > least && own.len() < MOST {
            let troop = if own.len() % 2 == 1 { Troop::Spearmen } else { Troop::Archers };
            let _ = self.give(s, Command::Raise { troop }) || self.give(s, Command::Raise { troop: Troop::Archers });
        } else if s.world.city.threats.is_empty()
            && let archers = own.iter().filter(|c| c.troop == Troop::Archers && !c.away).collect::<Vec<_>>()
            && archers.len() > 2
            && s.world.stored(&s.defs, Good::Weapons) >= 6 * LOAD
            && self.waited(s, "reform", DAYS_PER_YEAR)
        {
            // Heavy infantry wins wars, now that there are arms for it.
            let company = archers.iter().min_by_key(|c| c.men).unwrap().id;
            self.last.insert("reform".into(), s.world.day());
            if self.give(s, Command::Disband { company }) && !self.give(s, Command::Raise { troop: Troop::Spearmen }) {
                self.give(s, Command::Raise { troop: Troop::Archers });
            }
        }
        let soon = s.world.city.threats.iter().any(|t| t.due < s.world.tick + 6 * TICKS_PER_DAY);
        if soon || s.world.city.fighting {
            self.meet(s);
            return;
        }
        for c in s.world.city.companies.clone().iter().filter(|c| c.post.is_some()) {
            self.give(s, Command::Muster { company: c.id, at: None });
        }
        if (Self::conquers(s) || self.manner == Manner::Thorough) && s.world.day().is_multiple_of(8) {
            self.campaign(s);
        }
    }
    /// Stand at whatever the raiders will reach first, or go where they are now.
    fn meet(&mut self, s: &mut Session) {
        let w = &s.world;
        let foes: Vec<Pos> =
            w.walkers.iter().filter(|(_, x)| x.kind == WalkerKind::Raider).map(|(_, x)| x.tile).collect();
        // An army comes for the seat of government, robbers for whatever is near.
        let seat = |d: &BuildingDef| matches!(d.kind, Kind::Tax { .. } | Kind::Monument { boon: Boon::Rule(_), .. });
        let prey =
            |d: &BuildingDef| !matches!(d.kind, Kind::Decor | Kind::Wall | Kind::Well { .. } | Kind::Shrine { .. });
        let palace = w.buildings.iter().find(|(_, b)| seat(s.defs.b(b.def))).map_or(self.middle(), |(_, b)| b.at);
        // Ashore, whoever is closest to it is met; before that, the men wait at the
        // first thing on the way from the landing.
        let next = w.city.threats.iter().min_by_key(|t| t.due).map(|t| w.arrival(&s.defs, t.raid));
        let post = foes.iter().copied().min_by_key(|p| (p.dist(palace), *p)).or_else(|| {
            let from = next.unwrap_or(w.map.land_entry);
            let all = w.buildings.iter().filter(|(_, b)| prey(s.defs.b(b.def)));
            let (_, b) = all.min_by_key(|(id, b)| (dist_to_rect(from, b.at, b.size), *id))?;
            let near = area(&w.map, b.at, b.size, 2).filter(|p| w.map.is_open(*p));
            near.min_by_key(|p| (p.dist(from), *p))
        });
        let Some(post) = post else { return };
        for c in w.city.companies.clone() {
            if !c.away && !c.broken && c.men > 0 && c.post.is_none_or(|p| p.dist(post) > 4) {
                self.give(s, Command::Muster { company: c.id, at: Some(post) });
            }
        }
    }
    /// Against rivals: first a raid for their goods, then a war for good.
    fn campaign(&mut self, s: &mut Session) {
        let w = &s.world;
        let mut men: Vec<&Company> = w.ready().filter(|c| c.men * 3 >= COMPANY * 2).collect();
        if !w.city.threats.is_empty() || !w.city.campaigns.is_empty() || men.len() < 2 || w.city.money < 900 {
            return;
        }
        men.sort_by_key(|c| std::cmp::Reverse(c.men * if c.troop == Troop::Spearmen { 10 } else { 7 }));
        let hostile = |i: &usize| {
            let r = w.relation(*i);
            let yoke = Self::conquers(s) && r.stance == Stance::Lord;
            w.knows(&s.defs, *i) && (yoke || r.stance == Stance::Rival || r.stance == Stance::Vassal && r.revolt)
        };
        let Some(i) = (0..s.defs.partners.len()).filter(hostile).min_by_key(|i| w.might(&s.defs, *i)) else { return };
        let p = &s.defs.partners[i];
        let most = if w.by_sea(p) { men.len().min(w.city.galleys as usize) } else { men.len() };
        let list: Vec<u16> = men.iter().take(most).map(|c| c.id).collect();
        let loot = p.sells.iter().max_by_key(|o| o.price).map(|o| Aim::Plunder(o.good));
        let nation = p.id.clone();
        for aim in
            [Some(Aim::Conquer), loot.filter(|_| self.waited(s, "plunder", 2 * DAYS_PER_YEAR))].into_iter().flatten()
        {
            if s.world.odds(&s.defs, i, aim, &list) == Odds::Good
                && self.give(s, Command::March { nation: nation.clone(), aim, companies: list.clone() })
            {
                if aim != Aim::Conquer {
                    self.last.insert("plunder".into(), s.world.day());
                }
                return;
            }
        }
    }
    /// How to answer a threat: with friends, with silver, or on one's knees.
    /// True if the army will see to it.
    pub(super) fn answer(&mut self, s: &mut Session, threat: usize) -> bool {
        let t = s.world.city.threats[threat];
        let raid = &s.world.scenario.raids[t.raid as usize];
        let (men, ransom) = (raid.men, raid.ransom);
        for i in 0..s.defs.partners.len() {
            if s.world.knows(&s.defs, i) && s.world.grants(&s.defs, i, GIVES_AID).is_ok() {
                let nation = s.defs.partners[i].id.clone();
                if self.give(s, Command::Aid { nation }) {
                    break;
                }
            }
        }
        let ours: i32 = s.world.city.companies.iter().filter(|c| !c.away).map(|c| c.men).sum();
        if ours >= men {
            return true;
        }
        if t.due < s.world.tick + 24 * TICKS_PER_DAY && s.world.city.money < ransom {
            return self.give(s, Command::Submit { threat });
        }
        false
    }
}
