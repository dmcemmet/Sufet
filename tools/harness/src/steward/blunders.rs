//! The mistakes of a clumsy player, such as people make who learn the game.
use super::*;

impl Steward {
    /// Whether this player at least tries to do things in the right order.
    pub(super) fn careful(&self) -> bool {
        matches!(self.manner, Manner::Careful | Manner::Clumsy)
    }
    fn roll(&mut self, n: u64) -> u64 {
        self.dice ^= self.dice << 13;
        self.dice ^= self.dice >> 7;
        self.dice ^= self.dice << 17;
        (self.dice >> 20) % n
    }
    /// Where a clumsy player thinks that a place is.
    pub(super) fn about(&mut self, p: Pos) -> Pos {
        if self.manner != Manner::Clumsy {
            return p;
        }
        let (x, y) = (self.roll(13) as i16 - 6, self.roll(13) as i16 - 6);
        pos(p.x + x, p.y + y)
    }
    /// One time in five, something that no good player would do.
    pub(super) fn blunder(&mut self, s: &mut Session) {
        if self.roll(5) > 0 {
            return;
        }
        let ids = s.world.buildings.ids();
        let any = self.roll(ids.len().max(1) as u64) as usize;
        let at = ids.get(any).and_then(|i| s.world.buildings.get(*i)).map(|b| b.at);
        let n = self.roll(1 << 20);
        let c = &s.world.city;
        match (self.roll(8), at) {
            // The wrong tile under the hammer.
            (0, Some(at)) => self.give(s, Command::Clear { from: at, to: at }),
            // A workshop shut to save wages, and forgotten.
            (1, Some(at)) => self.give(s, Command::Close { at, closed: true }),
            // A building nobody needs, because it looked nice in the menu.
            (2 | 3, _) if c.money > 1500 => {
                let can = |b: &&BuildingDef| s.world.may_build(&b.id) && b.cost > 0 && b.cost < c.money / 4;
                let all: Vec<String> = s.defs.buildings.iter().filter(can).map(|b| b.id.clone()).collect();
                let pick = all.get(n as usize % all.len().max(1)).cloned();
                pick.is_some_and(|k| self.build(s, &k, self.middle(), 0))
            }
            // Taxes up, or wages down, and a surprise when people leave.
            (4, _) => self.give(s, Command::Tax { rate: 13 + (n % 4) as i32 }),
            (5, _) => self.give(s, Command::Wage { rate: 40 + (n % 15) as i32 }),
            // Goods bought that nobody uses.
            (6, _) => {
                let good = Good::ALL[n as usize % Good::ALL.len()];
                self.give(s, Command::Deal { good, mode: Trade::Import, yearly: Some(300) })
            }
            // A road torn up in the middle of the town.
            (7, _) => {
                let mid = self.about(self.middle());
                self.give(s, Command::Clear { from: mid, to: mid })
            }
            _ => false,
        };
    }
}
