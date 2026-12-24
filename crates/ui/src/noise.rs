//! What can be heard in the part of the city on screen: workshops, beasts, carts
//! and people, each now and then and from where it stands. The simulation knows
//! nothing of it, and it uses no chance of the city's own.
use crate::Game;
use crate::game::Screen;
use scene::{Marks, View};
use sim::*;

/// One sound to play now.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Heard {
    pub noise: Noise,
    /// Loudness, 0 to 1.
    pub gain: f32,
    /// From -1, left, to 1.
    pub pan: f32,
    /// How fast it is played, so that no two blows are quite alike.
    pub rate: f32,
}

/// Seconds between two sounds, at the least.
const BREATH: f32 = 0.7;
/// How loud a place is from far, in the middle and near.
const ZOOM: [f32; 3] = [0.3, 0.65, 1.0];

/// What the ear remembers.
pub(crate) struct Ear {
    /// When it listens again.
    next: f32,
    /// When each noise may be heard again.
    rest: [f32; Noise::N],
    turn: u32,
}
impl Default for Ear {
    fn default() -> Ear {
        Ear { next: 0.0, rest: [0.0; Noise::N], turn: 0 }
    }
}
impl Ear {
    /// 0 to 1.
    fn chance(&mut self) -> f32 {
        self.turn = self.turn.wrapping_add(0x9E37_79B9);
        let mut h = self.turn;
        h = (h ^ (h >> 16)).wrapping_mul(0x85EB_CA6B);
        h = (h ^ (h >> 13)).wrapping_mul(0xC2B2_AE35);
        (h >> 8) as f32 / (1 << 24) as f32
    }
}
/// Seconds before the same noise is wanted again. Work is steady; a beast or a
/// voice is only now and then.
fn gap(n: Noise) -> f32 {
    match n {
        Noise::Crackle => 2.2,
        Noise::Clash => 1.4,
        Noise::Man | Noise::Woman | Noise::Child | Noise::ManCross | Noise::WomanCross => 22.0,
        Noise::Dog | Noise::Donkey | Noise::Goats | Noise::Sheep | Noise::Gulls | Noise::Thunder => 11.0,
        Noise::Chant | Noise::Market | Noise::Pupils | Noise::Cheer | Noise::Strings => 9.0,
        _ => 6.5,
    }
}

/// How somebody speaks who looks like this.
fn voice(woman: bool, cross: bool) -> Noise {
    match (woman, cross) {
        (true, false) => Noise::Woman,
        (true, true) => Noise::WomanCross,
        (false, false) => Noise::Man,
        (false, true) => Noise::ManCross,
    }
}

impl Game {
    /// What a building sounds like at this moment, if it makes any sound.
    pub fn noise_of(&self, id: Id) -> Option<Noise> {
        let w = self.world.as_ref()?;
        let b = w.buildings.get(id)?;
        let d = self.defs.b(b.def);
        if b.burning > 0 {
            return Some(Noise::Crackle);
        }
        if let Some(h) = &b.house {
            let who = |n| match n {
                0 => Noise::Child,
                n => voice(n == 1, h.mood < 0 || h.hungry),
            };
            return (h.people > 0).then(|| who(id.idx % 3));
        }
        match &d.kind {
            Kind::Monument { stages, .. } if (b.stage as usize) < stages.len() => {
                return (b.workers > 0).then_some(Noise::Chisel);
            }
            Kind::Square if w.tick >= w.city.feast_until => return None,
            Kind::Service { trained: true, .. } if b.troupe == 0 => return None,
            _ => {}
        }
        d.sound.filter(|_| (d.workers == 0 || b.workers > 0) && !b.closed)
    }
    /// What a walker sounds like: a cart, a pair of oars, or a voice.
    pub fn noise_from(&self, id: Id) -> Option<Noise> {
        use WalkerKind::*;
        let w = self.world.as_ref()?;
        let who = w.walkers.get(id)?;
        let cross = w.city.mood < 0;
        Some(match who.kind {
            _ if who.kind.is_vessel() => Noise::Oars,
            _ if who.aim.is_some() => Noise::Clash,
            BasketBoy => Noise::Child,
            WaterCarrier | Priest | Seller => voice(true, cross),
            // As they are dressed in the picture.
            Citizen => voice(who.name % 3 != 1, cross),
            Raider | Thief | Homeless | Emigrant => Noise::ManCross,
            _ => voice(false, cross),
        })
    }

    /// Everything on screen that makes a sound: which, how loud and from where.
    fn sources(&self) -> Vec<(Noise, f32, f32)> {
        let Some(w) = &self.world else { return vec![] };
        let marks = Marks::default();
        let view: View = self.view(w, &marks);
        let size = self.size();
        let (mx, my) = (size.0 as f32 / 2.0, size.1 as f32 / 2.0);
        let at = |x: f32, y: f32| {
            let (sx, sy) = self.cam.project(size, x, y);
            let (dx, dy) = ((sx as f32 - mx) / mx, (sy as f32 - my) / my);
            let far = dx.abs().max(dy.abs());
            (far < 1.0).then(|| (ZOOM[self.cam.zoom] * (1.0 - 0.65 * far * far), dx * 0.8))
        };
        let mut out = vec![];
        for (id, b) in w.buildings.iter() {
            let m = b.size as f32 / 2.0;
            if let Some((gain, pan)) = at(b.at.x as f32 + m, b.at.y as f32 + m)
                && let Some(n) = self.noise_of(id)
            {
                // Homes are quiet beside the street.
                out.push((n, if b.house.is_some() && b.burning == 0 { gain * 0.45 } else { gain }, pan));
            }
        }
        for (id, who) in w.walkers.iter() {
            let (x, y, _) = view.position(who);
            let Some((gain, pan)) = at(x + 0.5, y + 0.5) else { continue };
            let still = who.wait > 0 || who.next == who.tile;
            let n = match who.kind {
                WalkerKind::Cart | WalkerKind::Porter if !still => Some((Noise::Cart, 0.7)),
                WalkerKind::Buyer | WalkerKind::Caravan => Some((Noise::Donkey, 0.6)),
                _ if who.kind.is_vessel() && still => None,
                _ => self.noise_from(id).map(|n| (n, if n == Noise::Clash { 1.0 } else { 0.5 })),
            };
            out.extend(n.map(|(n, k)| (n, gain * k, pan)));
        }
        if w.storm() && self.weather {
            out.push((Noise::Thunder, 0.9, 0.0));
        }
        out
    }

    /// Listen to the city on screen. Called with real seconds, so a faster clock
    /// does not make a noisier city.
    pub(crate) fn listen(&mut self) {
        if self.time < self.ear.next {
            return;
        }
        self.ear.next = self.time + BREATH * (0.7 + 0.6 * self.ear.chance());
        if self.screen != Screen::City || self.paused() || self.dialog.is_some() {
            return;
        }
        let all = self.sources();
        // Whichever has been silent longest has its turn.
        let due = all.iter().map(|s| s.0).filter(|n| self.ear.rest[n.i()] <= self.time);
        let Some(noise) = due.min_by(|a, b| self.ear.rest[a.i()].total_cmp(&self.ear.rest[b.i()])) else { return };
        let of: Vec<_> = all.into_iter().filter(|s| s.0 == noise).collect();
        let pick = (self.ear.chance() * of.len() as f32) as usize;
        let (_, gain, pan) = of[pick.min(of.len() - 1)];
        // Three smithies ring more often than one, but not three times.
        let often = (of.len() as f32).sqrt().min(2.5);
        self.ear.rest[noise.i()] = self.time + gap(noise) * (0.7 + 0.8 * self.ear.chance()) / often;
        self.utter(noise, gain, pan);
    }
    /// Make a sound now.
    pub(crate) fn utter(&mut self, noise: Noise, gain: f32, pan: f32) {
        let rate = 0.93 + 0.14 * self.ear.chance();
        self.heard.push(Heard { noise, gain, pan, rate });
    }
}
