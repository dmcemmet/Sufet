//! Maps drawn by hand: brushes, a way back, and a judgement of the land. It
//! knows nothing of screens; `ui` shows it.
use crate::Pack;
use crate::survey::survey;
use sim::*;
use std::collections::{BTreeMap, BTreeSet};

/// The widest brush, in tiles.
pub const WIDEST: i16 = 15;
/// Strokes that can be taken back.
const DEPTH: usize = 200;
/// The least open ground on which a city can be founded at all.
const ROOM: i32 = 60;

/// What a stroke did: each tile that changed, and what it was before.
type Stroke = Vec<(Pos, Ground)>;

pub struct Atelier {
    /// The land, as a world on which nothing stands.
    pub world: World,
    past: Vec<Stroke>,
    future: Vec<Stroke>,
    /// The stroke now being made. Each tile keeps what it was at first.
    now: BTreeMap<(i16, i16), Ground>,
    last: Option<Pos>,
    /// Counts every change, so that others know when to look again.
    pub edition: u64,
}

impl Atelier {
    pub fn new(pack: &Pack, map: TileMap) -> Result<Atelier, String> {
        fits(&map)?;
        let world = pack.bare_on("sandbox", map)?;
        Ok(Atelier { world, past: vec![], future: vec![], now: BTreeMap::new(), last: None, edition: 0 })
    }
    pub fn text(&self) -> String {
        self.world.map.text()
    }

    fn lay(&mut self, p: Pos, g: Ground) {
        let m = &mut self.world.map;
        let was = m.ground(p);
        if was == g {
            return;
        }
        // An entry leaves the tile it had.
        let old = match g {
            Ground::LandEntry => m.land_entry,
            Ground::SeaEntry => m.sea_entry,
            _ => p,
        };
        if m.inside(old) && old != p {
            self.now.entry((old.y, old.x)).or_insert(m.ground(old));
        }
        self.now.entry((p.y, p.x)).or_insert(was);
        m.put(p, g);
        self.edition += 1;
    }

    /// Lead the brush to a tile. The first call begins a stroke, and the next
    /// ones draw on from where it was.
    pub fn stroke(&mut self, to: Pos, g: Ground, width: i16) {
        let from = self.last.replace(to).unwrap_or(to);
        // The ways in are single tiles; the last one touched is meant.
        let from = if g.is_entry() { to } else { from };
        let n = (to.x - from.x).abs().max((to.y - from.y).abs()).max(1);
        for i in 0..=n {
            let at = |a: i16, b: i16| a + ((b - a) as f32 * i as f32 / n as f32).round() as i16;
            for p in self.dab(pos(at(from.x, to.x), at(from.y, to.y)), g, width) {
                self.lay(p, g);
            }
        }
    }
    /// The tiles that a brush covers when it rests here.
    pub fn dab(&self, at: Pos, g: Ground, width: i16) -> Vec<Pos> {
        let width = if g.is_entry() || matches!(g, Ground::Road | Ground::Bridge) { 1 } else { width.clamp(1, WIDEST) };
        let r = width as f32 / 2.0;
        let back = width / 2;
        let m = &self.world.map;
        let round = |x: i16, y: i16| {
            let off = |v: i16| (v - back) as f32 + if width % 2 == 0 { 0.5 } else { 0.0 };
            // Small brushes are square; the wide ones lose their corners.
            width <= 2 || off(x).hypot(off(y)) <= r + 0.1
        };
        (0..width * width)
            .map(|i| (i % width, i / width))
            .filter(|(x, y)| round(*x, *y))
            .map(|(x, y)| pos(at.x - back + x, at.y - back + y))
            .filter(|p| m.inside(*p))
            .collect()
    }
    /// Pour a ground over everything of one kind that hangs together here.
    pub fn pour(&mut self, at: Pos, g: Ground) {
        let m = &self.world.map;
        if !m.inside(at) || g.is_entry() || m.ground(at) == g {
            return;
        }
        let from = m.ground(at);
        let all = m.flood(at, false, |p| m.ground(p) == from);
        let tiles: Vec<Pos> = (0..m.terrain.len()).map(|i| m.at(i)).filter(|p| all.dist(m, *p).is_some()).collect();
        tiles.into_iter().for_each(|p| self.lay(p, g));
    }
    /// On a map without any clay, pits may be dug anywhere.
    fn look_for_clay(&mut self) {
        let m = &mut self.world.map;
        m.has_clay = m.ore.contains(&Some(Good::Clay));
    }
    /// Lift the brush. With `shores`, land that now meets the sea gets a beach
    /// and the deep a shallow edge.
    pub fn lift(&mut self, shores: bool) {
        self.last = None;
        if self.now.is_empty() {
            return;
        }
        if shores {
            self.shores();
        }
        self.look_for_clay();
        let m = &self.world.map;
        let done = std::mem::take(&mut self.now).into_iter().map(|((y, x), g)| (pos(x, y), g));
        let done: Stroke = done.filter(|(p, g)| m.ground(*p) != *g).collect();
        if !done.is_empty() {
            self.past.push(done);
            self.future.clear();
            if self.past.len() > DEPTH {
                self.past.remove(0);
            }
        }
    }
    fn shores(&mut self) {
        let m = &self.world.map;
        let near = |p: Pos| area(m, p, 1, 1);
        let touched: BTreeSet<(i16, i16)> =
            self.now.keys().flat_map(|(y, x)| near(pos(*x, *y)).map(|p| (p.y, p.x)).collect::<Vec<_>>()).collect();
        let mut out = vec![];
        for (y, x) in touched {
            let p = pos(x, y);
            let beside = |water: bool| near(p).any(|q| m.ground(q).is_water() == water);
            match m.ground(p) {
                Ground::Deep if beside(false) => out.push((p, Ground::Shallow)),
                Ground::Grass | Ground::Damp if beside(true) => out.push((p, Ground::Sand)),
                _ => {}
            }
        }
        out.into_iter().for_each(|(p, g)| self.lay(p, g));
    }

    fn turn(&mut self, back: bool) -> bool {
        self.lift(false);
        let Some(stroke) = (if back { self.past.pop() } else { self.future.pop() }) else { return false };
        for (p, g) in &stroke {
            self.lay(*p, *g);
        }
        self.look_for_clay();
        // A road that was once the way in could have taken it along.
        let was: Stroke = std::mem::take(&mut self.now).into_iter().map(|((y, x), g)| (pos(x, y), g)).collect();
        if back {
            self.future.push(was)
        } else {
            self.past.push(was)
        }
        true
    }
    pub fn undo(&mut self) -> bool {
        self.turn(true)
    }
    pub fn redo(&mut self) -> bool {
        self.turn(false)
    }
    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }
}

/// Without them nobody could ever arrive.
pub fn has_ways_in(m: &TileMap) -> Result<(), String> {
    let all = m.inside(m.land_entry) && m.inside(m.sea_entry);
    if all { Ok(()) } else { Err("This map has no way in for settlers or for ships.".into()) }
}

/// Whether a map is of a size that the game can show and play.
pub fn fits(m: &TileMap) -> Result<(), String> {
    let good = 32..=256;
    if good.contains(&m.w) && good.contains(&m.h) { Ok(()) } else { Err(format!("a map of {} by {} tiles", m.w, m.h)) }
}

/// Something about the land that its maker should know.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lack {
    // No city can be founded.
    WayIn,
    SeaWay,
    Room,
    // A city can be founded, and will want for something.
    Dock,
    Damp,
    Fields,
    Heart,
    Clay,
    Trees,
    Fish,
    Rock,
    Ore,
}
impl Lack {
    /// Whether the land cannot be played at all.
    pub fn grave(self) -> bool {
        matches!(self, Lack::WayIn | Lack::SeaWay | Lack::Room)
    }
    pub fn text(self) -> &'static str {
        match self {
            Lack::WayIn => {
                "There is no way in for settlers. Put it where their road begins: at the edge of the map, or on the shore of an island."
            }
            Lack::Room => "Settlers have too little open ground to walk on.",
            Lack::SeaWay => "There is no way in for ships. Put it in deep water at the edge of the map.",
            Lack::Dock => "There is no place for a trade dock that both ships and settlers can reach.",
            Lack::Damp => "No damp ground: wells cannot be dug.",
            Lack::Fields => "No fertile soil: farms cannot be built.",
            Lack::Heart => "Water, fields, a dock and room for houses are nowhere close together.",
            Lack::Clay => "No place for a clay pit, so no pottery.",
            Lack::Trees => "No trees for woodcutters.",
            Lack::Fish => "No fish that boats can reach.",
            Lack::Rock => "No place for a quarry.",
            Lack::Ore => "No place for a mine.",
        }
    }
}

/// Look over the land. The gravest faults come first.
pub fn judge(defs: &Defs, w: &World) -> Vec<Lack> {
    let m = &w.map;
    let s = survey(defs, w);
    let none = |ids: &[&str]| s.dug.iter().filter(|d| ids.contains(&d.0.as_str())).all(|d| d.1 == 0);
    let found = [
        (Lack::WayIn, !m.inside(m.land_entry)),
        (Lack::SeaWay, !m.inside(m.sea_entry)),
        (Lack::Room, s.open < ROOM),
        (Lack::Dock, s.docks == 0),
        (Lack::Damp, s.damp == 0),
        (Lack::Fields, s.fields == 0),
        (Lack::Heart, s.hearts.is_empty()),
        (Lack::Clay, none(&["clay_pit"])),
        (Lack::Trees, s.trees == 0),
        (Lack::Fish, s.shoals == 0),
        (Lack::Rock, none(&["quarry"])),
        (Lack::Ore, none(&["copper_mine", "iron_mine", "silver_mine"])),
    ];
    let lacks: Vec<Lack> = found.into_iter().filter(|f| f.1).map(|f| f.0).collect();
    // One reason is enough where the others only follow from it.
    let has = |l: Lack| lacks.contains(&l);
    let follows = |l: Lack| match l {
        Lack::WayIn => false,
        Lack::Room => has(Lack::WayIn),
        _ if has(Lack::WayIn) || has(Lack::Room) => l != Lack::SeaWay,
        Lack::Dock => has(Lack::SeaWay),
        Lack::Heart => has(Lack::SeaWay) || has(Lack::Dock) || has(Lack::Damp) || has(Lack::Fields),
        Lack::Fish => has(Lack::SeaWay),
        _ => false,
    };
    lacks.iter().copied().filter(|l| !follows(*l)).collect()
}

/// Bare land with the sea along its north-western side, a road in, and a way for ships.
pub fn blank(size: usize) -> String {
    let sea = size / 4;
    let letter = |x: usize, y: usize| match x {
        0 if y == size / 2 => 'S',
        _ if x + 2 < sea => '~',
        _ if x < sea => '-',
        _ if x == sea => '.',
        _ if y == size / 2 && x == size - 1 => 'E',
        _ if y == size / 2 && x + 6 >= size => '=',
        _ => ',',
    };
    (0..size).map(|y| (0..size).map(|x| letter(x, y)).chain(['\n']).collect::<String>()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mapgen::{Land, Plan, free};

    fn on(map: &str) -> Atelier {
        Atelier::new(&Pack::ours().unwrap(), TileMap::parse(map).unwrap()).unwrap()
    }
    fn count(a: &Atelier, g: Ground) -> usize {
        a.text().chars().filter(|c| *c == g.letter()).count()
    }

    #[test]
    fn a_stroke_has_no_gaps_and_is_taken_back_whole() {
        let mut a = on(&blank(48));
        let before = a.text();
        a.stroke(pos(20, 5), Ground::Rock, 3);
        a.stroke(pos(40, 12), Ground::Rock, 3);
        a.lift(false);
        assert!((20..=40).all(|x| (0..48).any(|y| a.world.map.ground(pos(x, y)) == Ground::Rock)));
        let after = a.text();
        assert!(a.undo() && !a.can_undo());
        assert_eq!(a.text(), before);
        assert!(a.redo() && !a.can_redo());
        assert_eq!(a.text(), after);
        a.undo();
        a.stroke(pos(20, 5), Ground::Trees, 1);
        a.lift(false);
        assert!(!a.can_redo(), "a new stroke leaves nothing to bring back");
    }
    #[test]
    fn a_way_in_moves_and_comes_back() {
        let mut a = on(&blank(48));
        let (before, was) = (a.text(), a.world.map.land_entry);
        a.stroke(pos(30, 0), Ground::LandEntry, 9);
        a.stroke(pos(33, 0), Ground::LandEntry, 9);
        a.lift(true);
        assert_eq!((count(&a, Ground::LandEntry), a.world.map.land_entry), (1, pos(33, 0)));
        a.undo();
        assert_eq!((a.text(), a.world.map.land_entry), (before.clone(), was));
        // Painting over it leaves none, and that can be taken back too.
        a.stroke(was, Ground::Rock, 1);
        a.lift(false);
        assert_eq!(a.world.map.land_entry, NOWHERE);
        a.undo();
        assert_eq!((a.text(), a.world.map.land_entry), (before, was));
    }
    #[test]
    fn a_lake_gets_a_beach_and_a_shallow_edge() {
        let mut a = on(&blank(64));
        a.stroke(pos(40, 20), Ground::Deep, 9);
        a.lift(true);
        let m = &a.world.map;
        for i in 0..m.terrain.len() {
            let p = m.at(i);
            if p.x < 30 {
                continue;
            }
            let round = || area(m, p, 1, 1).map(|q| m.ground(q));
            match m.ground(p) {
                Ground::Deep => assert!(round().all(Ground::is_water), "{p:?} is deep at the shore"),
                Ground::Grass => assert!(!round().any(Ground::is_water), "{p:?} has no beach"),
                _ => {}
            }
        }
        assert!(count(&a, Ground::Deep) > 60);
    }
    #[test]
    fn pouring_stops_where_the_ground_changes() {
        let mut a = on(&blank(48));
        let sea = count(&a, Ground::Deep);
        a.pour(pos(30, 40), Ground::Fertile);
        a.lift(false);
        assert_eq!((count(&a, Ground::Deep), a.world.map.ground(pos(20, 1))), (sea, Ground::Fertile));
        assert_eq!(count(&a, Ground::Grass), 0);
    }
    #[test]
    fn brushes_are_as_wide_as_they_say_and_stay_on_the_map() {
        let a = on(&blank(48));
        for w in 1..=WIDEST {
            let v = a.dab(pos(24, 24), Ground::Rock, w);
            let wide = v.iter().map(|p| p.x).max().unwrap() - v.iter().map(|p| p.x).min().unwrap() + 1;
            assert_eq!(wide, w);
        }
        assert!(a.dab(pos(0, 47), Ground::Rock, 9).iter().all(|p| a.world.map.inside(*p)));
        assert_eq!(a.dab(pos(9, 9), Ground::SeaEntry, 9).len(), 1);
    }
    #[test]
    fn the_land_is_judged_fairly() {
        let defs = crate::defs().unwrap();
        // What the generator makes lacks nothing.
        for land in Land::ALL {
            let a = on(&free(Plan { land, size: 96, seed: 5 }));
            assert_eq!(judge(&defs, &a.world), vec![], "{land:?}");
        }
        let mut a = on(&blank(48));
        let bare = judge(&defs, &a.world);
        assert!(
            bare.contains(&Lack::Damp) && bare.contains(&Lack::Rock) && !bare.iter().any(|l| l.grave()),
            "{bare:?}"
        );
        a.stroke(a.world.map.land_entry, Ground::Rock, 1);
        a.lift(false);
        assert_eq!(judge(&defs, &a.world), vec![Lack::WayIn]);
        a.undo();
        a.stroke(a.world.map.sea_entry, Ground::Deep, 1);
        a.lift(false);
        assert_eq!(judge(&defs, &a.world)[0], Lack::SeaWay);
    }
    #[test]
    fn a_city_can_be_founded_on_a_map_of_ones_own() {
        let pack = Pack::ours().unwrap();
        let mut w = pack.free_on(&blank(48), 1, 6000, false).unwrap();
        (0..TICKS_PER_DAY * 40).for_each(|_| w.step(&pack.defs));
        assert!(proof::broken_invariants(&w, &pack.defs).is_empty());
        assert!(pack.free_on("nonsense!", 1, 6000, false).is_err());
    }
}
