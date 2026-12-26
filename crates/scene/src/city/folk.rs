//! Walkers and what they carry.
use super::*;

impl View<'_> {
    /// Whether a walker belongs in this view: a view shows those whose work it is
    /// about. Attackers and beasts are always seen.
    pub fn follows(&self, w: &Walker) -> bool {
        use WalkerKind::*;
        let foe = matches!(w.kind, Raider | FoeShip | Beast);
        let food = |g: Good| g.is_food();
        let brings_food = match (&w.job, w.cargo) {
            (_, Some((g, _))) => food(g),
            (Job::Fetch { good, .. }, None) => food(*good),
            _ => false,
        };
        foe || match self.overlay {
            Overlay::None => true,
            Overlay::Water => matches!(w.kind, WaterCarrier | WaterBoat),
            Overlay::Food => match w.kind {
                Seller | Hunter | FishingBoat => true,
                Buyer | BasketBoy | Cart | Porter => brings_food,
                _ => false,
            },
            Overlay::Culture => matches!(w.kind, Musician | Scribe | Athlete | Host),
            Overlay::Fire => w.kind == Watchman,
            Overlay::Damage => w.kind == Mason,
            Overlay::Crime => matches!(w.kind, Watchman | Thief),
            Overlay::Health => w.kind == Healer,
            Overlay::Faith => w.kind == Priest,
            Overlay::Tax => w.kind == TaxClerk,
            // Those who leave, or have lost their home.
            Overlay::Mood => matches!(w.kind, Emigrant | Homeless),
            Overlay::Workers => matches!(w.kind, Cart | Porter | Woodcutter | Hunter | FishingBoat),
            Overlay::Beauty | Overlay::Stench | Overlay::Problems => false,
        }
    }

    /// Ground position in tiles and stride, between ticks.
    pub fn position(&self, w: &Walker) -> (f32, f32, f32) {
        // People keep a little apart rather than walking through each other.
        let side = if w.kind.is_vessel() { 0.0 } else { (w.name % 5) as f32 * 0.07 - 0.14 };
        let (x, y, f) = self.between_tiles(w.tile, w.next, w.wait == 0, w.prog, w.ticks_per_tile());
        (x + side, y - side, f)
    }

    /// The same for a wild animal.
    pub(super) fn stands(&self, h: &Head) -> (f32, f32, f32) {
        self.between_tiles(h.tile, h.next, h.wait == 0, h.prog, h.ticks_per_tile())
    }
    /// How far somebody is on the way from one tile to the next, and where that is.
    fn between_tiles(&self, a: Pos, b: Pos, walks: bool, prog: u8, ticks: u8) -> (f32, f32, f32) {
        let moving = walks && a != b;
        let f = if moving { ((prog as f32 + self.between) / ticks as f32).min(1.0) } else { 0.0 };
        let l = |a: i16, b: i16| a as f32 + (b - a) as f32 * f;
        (l(a.x, b.x), l(a.y, b.y), f)
    }
    pub(super) fn animal(&self, list: &mut DrawList, a: &Assets, i: usize) {
        let Some((kind, h)) = self.world.animals().nth(i) else { return };
        let (fx, fy, f) = self.stands(h);
        let (x, y) = self.cam.project(list.size, fx, fy);
        let (d, frame) = (h.facing as usize % 8, (f * 4.0) as usize % 4);
        let moving = h.next != h.tile && h.wait == 0;
        let pose = match h.mood {
            Mood::Fallen => format!("fallen/{d}"),
            Mood::Bolting(..) if moving => format!("run/{d}/{frame}"),
            _ if moving => format!("walk/{d}/{frame}"),
            // They look up from the grass now and then, each at another moment.
            _ => format!("graze/{d}/{}", ((self.time * 0.4 + i as f32 * 0.37) as usize).is_multiple_of(4) as usize),
        };
        let name = format!("game/{}/{pose}", kind.label().to_lowercase());
        let Some((s, shadow)) = a.shaded(self.cam.zoom, &name) else { return };
        if let Some(shadow) = shadow {
            list.sprite(shadow, x, y, WHITE);
        }
        list.sprite(s, x, y, WHITE);
    }

    pub(super) fn walker(&self, list: &mut DrawList, a: &Assets, w: &Walker) {
        let z = self.cam.zoom;
        let (fx, fy, f) = self.position(w);
        let (x, y) = self.cam.project(list.size, fx, fy);
        let d = w.facing as usize % 8;
        let mut step = (f * 8.0) as usize % 8;
        if let Some(p) = w.aim.filter(|_| w.kind == WalkerKind::Hunter) {
            // One shot: the string is drawn back slowly, and the arrow flies at the end.
            let left = w.wait as f32 - self.between;
            step = ((AIMING as f32 - left) / 3.0).clamp(0.0, 7.0) as usize;
            if left < 5.0 && z > 0 {
                let up = self.cam.tile_width() / 4;
                let t = (1.0 - left / 5.0).clamp(0.0, 1.0);
                self.arrow(list, (fx + 0.5, fy + 0.5, up), (p.x as f32 + 0.5, p.y as f32 + 0.5, up / 2), t);
            }
        } else if let Some(p) = w.aim {
            // Fighting: feet and arms work while the man stands his ground.
            step = (self.time * 9.0 + w.name as f32) as usize % 8;
            let archer = match w.kind {
                WalkerKind::Hero => self.defs.lore.heroes.get(w.name as usize).is_some_and(|h| h.bow),
                kind => kind == WalkerKind::Archer,
            };
            if archer && z > 0 {
                let up = self.cam.tile_width() / 4;
                let t = (self.time * 1.6 + w.name as f32 * 0.37).fract();
                self.arrow(list, (fx + 0.5, fy + 0.5, up), (p.x as f32 + 0.5, p.y as f32 + 0.5, up), t);
            }
        }
        let mut put = |name: String, bob: i32| {
            let Some((s, shadow)) = a.shaded(z, &name) else { return };
            if let Some(shadow) = shadow {
                list.sprite(shadow, x, y, if w.kind.is_vessel() { [255, 255, 255, 150] } else { WHITE });
            }
            list.sprite(s, x, y + bob, WHITE);
        };
        if w.kind == WalkerKind::Beast {
            let Some(beast) = self.defs.lore.beasts.get(w.name as usize) else { return };
            let asleep = matches!(w.job, Job::Lie { at, .. } if at == w.tile);
            let pose = if asleep { "asleep".into() } else { format!("{d}/{}", step / 2) };
            return put(format!("beast/{}/{pose}", beast.id), 0);
        }
        let kind: &str = match w.kind {
            _ if w.kind.is_vessel() => {
                let hull = match w.kind {
                    WalkerKind::FishingBoat | WalkerKind::WaterBoat => "boat",
                    WalkerKind::OwnShip => "own",
                    WalkerKind::Galley => "galley",
                    WalkerKind::FoeShip => "foe",
                    _ => "ship",
                };
                let sail = if w.next != w.tile && w.wait == 0 { "sail" } else { "moored" };
                let bob = ((self.time * 1.6 + w.name as f32).sin() * (z as f32 + 1.0) * 0.8).round() as i32;
                return put(format!("{hull}/{sail}/{d}"), bob);
            }
            // Soldiers from abroad wear what their people wear.
            WalkerKind::Spearman | WalkerKind::Raider if w.partner.is_some() => {
                &self.defs.partners[w.partner.unwrap() as usize].dress
            }
            WalkerKind::Beast => unreachable!("beasts are drawn above"),
            WalkerKind::Hero => self.defs.lore.heroes.get(w.name as usize).map_or("spearman", |h| &h.id),
            WalkerKind::Settler => "settler",
            WalkerKind::Citizen => match w.job {
                Job::Errand { to, laden: true, .. } => {
                    let stall = |b: &Building| matches!(self.defs.b(b.def).kind, Kind::Bazaar { .. });
                    if self.world.buildings.get(to).is_some_and(stall) { "basket_woman" } else { "jar_woman" }
                }
                Job::Errand { .. } => ["citizen", "townsman", "matron"][w.name as usize % 3],
                _ => ["citizen", "townsman", "basket_woman"][w.name as usize % 3],
            },
            WalkerKind::BasketBoy => "basket_boy",
            WalkerKind::Homeless => "homeless",
            WalkerKind::Emigrant => "emigrant",
            WalkerKind::WaterCarrier => "water_carrier",
            WalkerKind::Priest => "priest",
            WalkerKind::Healer => "healer",
            WalkerKind::Musician => "musician",
            WalkerKind::Watchman => "watchman",
            WalkerKind::Mason => "mason",
            WalkerKind::TaxClerk => "tax_clerk",
            WalkerKind::Seller => "seller",
            WalkerKind::Merchant => "merchant",
            WalkerKind::Buyer | WalkerKind::Caravan => "buyer",
            WalkerKind::Scribe => "scribe",
            WalkerKind::Athlete => "athlete",
            WalkerKind::Host => "host",
            WalkerKind::Spearman => "spearman",
            WalkerKind::Archer => "archer",
            WalkerKind::Raider => "raider",
            WalkerKind::Woodcutter => "woodcutter",
            WalkerKind::Hunter if w.cargo.is_some() => "hunter_laden",
            WalkerKind::Hunter if w.aim.is_some() => "hunter_draws",
            WalkerKind::Hunter => "hunter",
            WalkerKind::Cart | WalkerKind::Porter => "cart",
            WalkerKind::Thief => "thief",
            WalkerKind::FishingBoat
            | WalkerKind::WaterBoat
            | WalkerKind::Merchantman
            | WalkerKind::OwnShip
            | WalkerKind::Galley
            | WalkerKind::FoeShip => unreachable!("vessels are drawn above"),
        };
        let over = |p: Pos| self.world.map.is_water(p) && self.world.map.is_crossing(p);
        if over(w.tile) || over(w.next) {
            put(format!("barge/{d}"), 0);
        }
        let person = format!("walker/{kind}/{d}/{step}");
        // What a walker pushes or leads is nearer to us in some directions.
        let (beside, ahead) = match w.kind {
            WalkerKind::Woodcutter if w.cargo.is_none() => (None, false),
            WalkerKind::Cart | WalkerKind::Porter | WalkerKind::Woodcutter => {
                let load = w.cargo.map_or("none".into(), |c| format!("{:?}", c.0).to_lowercase());
                (Some(format!("cart/{load}/{d}/{}", step / 2 % 2)), d <= 2 || d == 7)
            }
            WalkerKind::Buyer | WalkerKind::Caravan => {
                let load = if w.cargo.is_some() || w.kind == WalkerKind::Caravan { "full" } else { "empty" };
                (Some(format!("donkey/{load}/{d}/{}", step / 2)), !(d <= 2 || d == 7))
            }
            _ => (None, false),
        };
        match beside {
            Some(b) if ahead => {
                put(person, 0);
                put(b, 0);
            }
            Some(b) => {
                put(b, 0);
                put(person, 0);
            }
            None => put(person, 0),
        }
    }

    /// The walker drawn nearest to a screen point.
    pub fn walker_at(&self, size: (i32, i32), x: i32, y: i32) -> Option<Id> {
        let t = self.cam.tile_width();
        self.world
            .walkers
            .iter()
            .filter(|w| self.follows(w.1))
            .filter_map(|(id, w)| {
                let (fx, fy, _) = self.position(w);
                let (sx, sy) = self.cam.project(size, fx + 0.5, fy + 0.5);
                let (rx, ry) = match w.kind {
                    k if k.is_vessel() => (t / 2, t / 2),
                    WalkerKind::Beast => (t * 2 / 3, t / 2),
                    _ => (t / 7, t / 5),
                };
                let (dx, dy) = ((x - sx).abs(), (y - (sy - ry)).abs());
                (dx <= rx && dy <= ry + t / 16).then_some((dx + dy, id))
            })
            .min()
            .map(|v| v.1)
    }
}
