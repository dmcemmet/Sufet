//! Towns that stand when a mission begins, as text that can be read and edited:
//! one road or building to a line.
//!
//! ```text
//! road 12 30 8                 eight tiles, eastward from 12,30
//! house 12 31 tier=3 people=18 water=9 seller=11 fish=40
//! granary 20 31 barley=900
//! ```
// words: none
use crate::*;
use serde::Deserialize;
use std::fmt::Write;

impl Good {
    /// By its name in the text of a town.
    pub fn named(name: &str) -> Option<Good> {
        Good::ALL.iter().copied().find(|g| format!("{g:?}").eq_ignore_ascii_case(name))
    }
}
fn service(name: &str) -> Option<Service> {
    Service::ALL.iter().copied().find(|s| format!("{s:?}").eq_ignore_ascii_case(name))
}

impl World {
    /// The town as text: what stands, who lives there and what is in store.
    pub fn town(&self, defs: &Defs) -> String {
        let mut out = String::new();
        let m = &self.map;
        for y in 0..m.h {
            let mut x = 0;
            while x < m.w {
                let bridge = m.is_bridge(pos(x, y));
                let same = |x: &i16| m.is_road(pos(*x, y)) && m.is_bridge(pos(*x, y)) == bridge;
                let n = (x..m.w).take_while(same).count() as i16;
                if n > 0 {
                    writeln!(out, "{} {x} {y} {n}", if bridge { "bridge" } else { "road" }).unwrap();
                }
                x += n.max(1);
            }
        }
        for (_, b) in self.buildings.iter().filter(|(_, b)| b.burning == 0) {
            write!(out, "{} {} {}", defs.b(b.def).id, b.at.x, b.at.y).unwrap();
            let mut stock = b.stock;
            if let Some(h) = &b.house {
                write!(out, " tier={} people={}", h.tier + 1, h.people).unwrap();
                for s in Service::ALL.iter().filter(|s| h.services[s.i()] > 0) {
                    write!(out, " {}={}", format!("{s:?}").to_lowercase(), h.services[s.i()]).unwrap();
                }
                stock = h.stock;
            }
            for g in Good::ALL.iter().filter(|g| stock[g.i()] > 0) {
                write!(out, " {}={}", format!("{g:?}").to_lowercase(), stock[g.i()]).unwrap();
            }
            out.push('\n');
        }
        out
    }

    /// Somebody who only stands there, for a picture: a kind as it is written in
    /// saves. True for people, who would walk away when time goes on; ships lie at
    /// anchor.
    pub fn pose(&mut self, kind: &str, at: Pos, facing: u8, load: Option<Good>) -> Option<bool> {
        type Text<'a> = serde::de::value::StrDeserializer<'a, serde::de::value::Error>;
        let kind = WalkerKind::deserialize(Text::new(kind)).ok()?;
        let job = if kind.is_vessel() { Job::Moor { at } } else { Job::Stand { at } };
        let id = self.spawn(kind, None, at, job);
        let w = self.walkers.get_mut(id)?;
        (w.facing, w.cargo) = (facing % 8, load.map(|g| (g, LOAD)));
        Some(!kind.is_vessel())
    }

    /// Put a town on an empty map. Its people were always here, and it costs nothing.
    pub fn settle(&mut self, defs: &Defs, town: &str) -> Result<(), String> {
        for (n, line) in town.lines().enumerate().filter(|(_, l)| !l.is_empty() && !l.starts_with('#')) {
            self.settle_line(defs, line).ok_or(format!("line {}: cannot place '{line}'", n + 1))?;
        }
        self.rebuild(defs);
        // They are at work on the first morning too.
        self.share_labour(defs);
        self.events.clear();
        Ok(())
    }
    /// Place what one line says. The caches wait for `rebuild`.
    pub fn settle_line(&mut self, defs: &Defs, line: &str) -> Option<()> {
        let mut words = line.split_whitespace();
        let kind = words.next()?;
        let at = pos(words.next()?.parse().ok()?, words.next()?.parse().ok()?);
        if kind == "road" || kind == "bridge" {
            for i in 0..words.next()?.parse().ok()? {
                let p = pos(at.x + i, at.y);
                let fits =
                    if kind == "road" { self.map.is_open(p) } else { self.map.is_sailable(p) || self.map.is_bridge(p) };
                if !fits {
                    return None;
                }
                let i = self.map.i(p);
                (self.map.road[i], self.map.tree[i]) = (true, false);
            }
            return Some(());
        }
        let def = defs.find(kind)?;
        self.can_place(&defs.buildings[def], at).ok()?;
        let id = self.place(defs, def as u16, at);
        let b = self.buildings.get_mut(id)?;
        if let Kind::Cistern { capacity, .. } = defs.buildings[def].kind {
            b.water = capacity;
        }
        for word in words {
            let (name, n) = word.split_once('=')?;
            let n: i32 = n.parse().ok().filter(|n| *n >= 0)?;
            match (&mut b.house, name) {
                (Some(h), "tier") => h.tier = u8::try_from(n - 1).ok().filter(|t| (*t as usize) < defs.tiers.len())?,
                (Some(h), "people") => {
                    (h.people, h.mood) = (n, 30);
                    self.city.people += n;
                    self.city.arrived += n;
                }
                (house, _) => {
                    if let (Some(h), Some(s)) = (house.as_mut(), service(name)) {
                        h.services[s.i()] = u8::try_from(n).ok()?;
                        continue;
                    }
                    let g = Good::named(name)?.i();
                    self.city.made[g] += n;
                    match house {
                        Some(h) => h.stock[g] += n,
                        None => b.stock[g] += n,
                    }
                }
            }
        }
        Some(())
    }
}
