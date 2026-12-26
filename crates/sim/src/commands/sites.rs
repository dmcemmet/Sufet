//! Where a building may stand.
use super::*;

impl World {
    pub fn can_place(&self, d: &BuildingDef, at: Pos) -> Result<(), Rejected> {
        let (mut fertile, mut damp, mut wet, mut dry, mut rock, mut clay) = (0, 0, 0, 0, 0, 0);
        for p in footprint(at, d.size) {
            if !self.map.inside(p) {
                return Err(Rejected::OutsideMap);
            }
            let i = self.map.i(p);
            if self.map.building[i].is_some() || self.map.road[i] {
                return Err(Rejected::Occupied);
            }
            match self.map.terrain[i] {
                Terrain::Rock if d.site.in_rock() => rock += 1,
                Terrain::Rock | Terrain::Deep => return Err(Rejected::NotBuildable),
                Terrain::Shallow if d.site != Site::Shore => return Err(Rejected::NotBuildable),
                Terrain::Shallow => wet += 1,
                t => {
                    dry += 1;
                    fertile += (t == Terrain::Fertile) as i32;
                }
            }
            damp += self.map.groundwater[i] as i32;
            clay += self.map.is_clay(i) as i32;
        }
        let near =
            |r: i32, f: &dyn Fn(usize) -> bool| area(&self.map, at, d.size, r).filter(|p| f(self.map.i(*p))).count();
        let half = (d.size * d.size) as i32;
        let rock = rock * 2 >= half;
        let ore = |g: Good| rock && footprint(at, d.size).any(|p| self.map.ore[self.map.i(p)] == Some(g));
        match d.site {
            Site::Land => Ok(()),
            Site::Rock if rock => Ok(()),
            Site::Rock => Err(Rejected::NeedsRock),
            Site::Copper if ore(Good::Copper) => Ok(()),
            Site::Copper => Err(Rejected::NeedsCopper),
            Site::Iron if ore(Good::IronOre) => Ok(()),
            Site::Iron => Err(Rejected::NeedsIron),
            Site::Silver if ore(Good::SilverOre) => Ok(()),
            Site::Silver => Err(Rejected::NeedsSilver),
            Site::Trees if near(3, &|i| self.map.tree[i]) >= 4 => Ok(()),
            Site::Trees => Err(Rejected::NeedsTrees),
            Site::Clay if clay * 2 >= half || !self.map.has_clay => Ok(()),
            Site::Clay => Err(Rejected::NeedsClay),
            Site::Fertile if fertile * 2 >= half => Ok(()),
            Site::Fertile => Err(Rejected::NeedsFertileLand),
            Site::Groundwater if damp > 0 => Ok(()),
            Site::Groundwater => Err(Rejected::NeedsGroundwater),
            Site::Shore => {
                let beside = ring(at, d.size, 1);
                let water = wet + beside.iter().filter(|p| self.map.is_sailable(**p)).count();
                let open = beside.iter().any(|p| self.map.is_sailable(*p));
                let land = dry > 0 && beside.iter().any(|p| self.map.inside(*p) && !self.map.is_water(*p));
                if water >= 2 && open && land { Ok(()) } else { Err(Rejected::NeedsShore) }
            }
        }
    }

    /// Conditions that the ground alone cannot answer.
    pub(super) fn may_place(&self, defs: &Defs, d: &BuildingDef, at: Pos) -> Result<(), Rejected> {
        self.can_place(d, at)?;
        if self.raiders_near(at, d.size) {
            return Err(Rejected::UnderAttack);
        }
        if matches!(d.kind, Kind::Dock { .. } | Kind::Shipyard { .. }) && !self.map.by_the_sea(at, d.size) {
            return Err(Rejected::NoWayToSea);
        }
        let same = || self.buildings.iter().any(|(_, b)| defs.b(b.def).id == d.id);
        if matches!(d.kind, Kind::Monument { .. }) && same() {
            return Err(Rejected::OnlyOne);
        }
        if d.granted && self.honours() <= self.buildings.iter().filter(|(_, b)| defs.b(b.def).granted).count() {
            return Err(Rejected::NotEarned);
        }
        if d.elite {
            if footprint(at, d.size).map(|p| self.desire[self.map.i(p)]).max().unwrap_or(0) < 6 {
                return Err(Rejected::NeedsBeauty);
            }
            let goods = &defs.tiers[defs.first_tier(d) as usize].goods;
            if goods.iter().any(|g| self.stored(defs, *g) < LOAD) {
                return Err(Rejected::NeedsStores);
            }
        }
        Ok(())
    }

    /// Monuments to its own deeds that the city has earned so far.
    pub fn honours(&self) -> usize {
        [500, 1000, 2000].iter().filter(|n| self.city.peak >= **n).count()
            + self.city.raids_met as usize
            + self.city.games_won as usize
    }

    pub(super) fn raiders_near(&self, at: Pos, size: i16) -> bool {
        self.city.fighting
            && self.walkers.iter().any(|(_, w)| w.kind == WalkerKind::Raider && dist_to_rect(w.tile, at, size) < 5)
    }

    pub(super) fn clearable(&self, p: Pos) -> bool {
        self.map.inside(p) && {
            let i = self.map.i(p);
            // The road where caravans and settlers enter must stay.
            p != self.map.land_entry
                && (self.map.building[i].is_some() || self.map.road[i] || self.map.tree[i] || self.map.rubble[i])
        }
    }
}
