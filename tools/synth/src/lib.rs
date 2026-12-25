//! All the game's sound, made from arithmetic. `cargo run --release -p xtask --
//! audio` renders it into `assets/audio`; the game only plays the results.
mod effects;
mod instruments;
mod music;
mod places;

pub const RATE: usize = 44100;

/// Two channels of samples, nominally within -1 to 1.
#[derive(Clone, Default)]
pub struct Sound {
    pub l: Vec<f32>,
    pub r: Vec<f32>,
}

impl Sound {
    pub fn silent(seconds: f32) -> Sound {
        let n = (seconds * RATE as f32) as usize;
        Sound { l: vec![0.0; n], r: vec![0.0; n] }
    }
    pub fn len(&self) -> usize {
        self.l.len()
    }
    pub fn is_empty(&self) -> bool {
        self.l.is_empty()
    }
    /// Mix in a mono voice. `pan` runs from -1, left, to 1. What passes the end
    /// comes back at the start, so that pieces loop without a seam.
    pub fn add(&mut self, at: f32, voice: &[f32], gain: f32, pan: f32) {
        let n = self.len();
        let start = (at.max(0.0) * RATE as f32) as usize;
        let a = (pan + 1.0) * std::f32::consts::FRAC_PI_4;
        for (i, v) in voice.iter().enumerate() {
            let k = (start + i) % n;
            self.l[k] += v * gain * a.cos();
            self.r[k] += v * gain * a.sin();
        }
    }
    /// A courtyard's echo: parallel combs, then all-passes, run round the loop twice.
    pub fn echo(&mut self, amount: f32, seconds: f32) {
        let n = self.len();
        for (side, spread) in [(&mut self.l, 0usize), (&mut self.r, 23)] {
            let mut wet = vec![0.0f32; n];
            for d in [1557usize, 1617, 1491, 1422, 1277, 1356] {
                let d = d + spread;
                let back = 0.001f32.powf(d as f32 / RATE as f32 / seconds);
                let (mut buf, mut low) = (vec![0.0f32; d], 0.0f32);
                for i in 0..2 * n {
                    let y = buf[i % d];
                    low = y * 0.72 + low * 0.28;
                    buf[i % d] = side[i % n] + low * back;
                    if i >= n {
                        wet[i - n] += y / 6.0;
                    }
                }
            }
            for d in [225usize, 556] {
                let mut buf = vec![0.0f32; d + spread];
                let m = buf.len();
                for i in 0..2 * n {
                    let (x, b) = (wet[i % n], buf[i % m]);
                    let y = b - 0.5 * x;
                    buf[i % m] = x + 0.5 * y;
                    if i >= n {
                        wet[i - n] = y;
                    }
                }
            }
            for (s, w) in side.iter_mut().zip(wet) {
                *s += w * amount;
            }
        }
    }
    /// Scale to a peak, rounding off the loudest moments.
    pub fn master(mut self, peak: f32) -> Sound {
        let all = || self.l.iter().chain(&self.r).map(|v| v.abs());
        // The level that only one sample in two thousand passes.
        let mut v: Vec<f32> = all().step_by(7).collect();
        v.sort_by(f32::total_cmp);
        let loud = v[v.len() - 1 - v.len() / 2000].max(1e-6);
        for s in self.l.iter_mut().chain(&mut self.r) {
            *s = (*s / loud * 1.2).tanh() * peak;
        }
        self
    }
    /// 16-bit WAV.
    pub fn wav(&self) -> Vec<u8> {
        let bytes = (self.len() * 4) as u32;
        let mut o = Vec::with_capacity(bytes as usize + 44);
        o.extend(b"RIFF");
        o.extend((bytes + 36).to_le_bytes());
        o.extend(b"WAVEfmt ");
        o.extend(16u32.to_le_bytes());
        o.extend([1u16, 2].map(u16::to_le_bytes).concat());
        o.extend([RATE as u32, RATE as u32 * 4].map(u32::to_le_bytes).concat());
        o.extend([4u16, 16].map(u16::to_le_bytes).concat());
        o.extend(b"data");
        o.extend(bytes.to_le_bytes());
        for (l, r) in self.l.iter().zip(&self.r) {
            for v in [l, r] {
                o.extend(((v.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
            }
        }
        o
    }
}

/// A small random source, so that every render is the same.
pub struct Rng(pub u32);
impl Rng {
    /// 0 to 1.
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32
    }
    /// -1 to 1.
    pub fn noise(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
}

pub type Maker = fn() -> Sound;
/// File name, and what makes it.
pub const ALL: &[(&str, Maker)] = &[
    ("music_menu", music::purple_sea),
    ("music_calm", music::morning),
    ("music_lively", music::harbour),
    ("music_uneasy", music::dry_well),
    ("music_still", music::still_water),
    ("music_rains", music::winter_rain),
    ("music_incense", music::incense),
    ("music_war", music::war),
    ("music_orchard", music::orchard),
    ("music_caravan", music::caravan),
    ("music_feast", music::feast),
    ("music_elders", music::elders),
    ("music_voyage", music::voyage),
    ("sea", effects::sea),
    ("town", effects::town),
    ("birds", effects::birds),
    ("rain", effects::rain),
    ("click", effects::click),
    ("road", effects::road),
    ("build", effects::build),
    ("clear", effects::clear),
    ("deny", effects::deny),
    ("coin", effects::coin),
    ("fire", effects::fire),
    ("crash", effects::crash),
    ("ship", effects::ship),
    ("news", effects::news),
    ("horn", effects::alarm),
    ("bell", effects::bell),
    ("won", effects::won),
    ("lost", effects::lost),
    ("wind", places::gusts),
    ("at_hammer", places::hammer),
    ("at_furnace", places::furnace),
    ("at_strike", places::strike),
    ("at_pick", places::pick),
    ("at_chisel", places::chisel),
    ("at_axe", places::axe),
    ("at_saw", places::saw),
    ("at_loom", places::loom),
    ("at_wheel", places::wheel),
    ("at_press", places::press),
    ("at_splash", places::splash),
    ("at_pour", places::pour),
    ("at_dig", places::dig),
    ("at_rustle", places::rustle),
    ("at_jars", places::jars),
    ("at_mortar", places::mortar),
    ("at_oars", places::oars),
    ("at_cart", places::cart),
    ("at_march", places::march),
    ("at_clash", places::clash),
    ("at_crackle", places::crackle),
    ("at_thunder", places::thunder),
    ("at_man", places::man),
    ("at_man_cross", places::man_cross),
    ("at_woman", places::woman),
    ("at_woman_cross", places::woman_cross),
    ("at_child", places::child),
    ("at_market", places::market),
    ("at_pupils", places::pupils),
    ("at_cheer", places::cheer),
    ("at_chant", places::chant),
    ("at_strings", places::strings),
    ("at_goats", places::goats),
    ("at_sheep", places::sheep),
    ("at_donkey", places::donkey),
    ("at_dog", places::dog),
    ("at_roar", places::roar),
    ("at_hiss", places::hiss),
    ("at_gulls", places::gulls),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sounds_are_audible_clean_and_repeatable() {
        for (name, make) in ALL.iter().filter(|a| !a.0.starts_with("music")) {
            let s = make();
            assert_eq!(s.l.len(), s.r.len(), "{name}");
            assert!(s.l.iter().chain(&s.r).all(|v| v.is_finite() && v.abs() <= 1.0), "{name} clips");
            let power = s.l.iter().map(|v| v * v).sum::<f32>() / s.len() as f32;
            assert!(power > 1e-5, "{name} is silent");
            assert!(make().l == s.l, "{name} differs between renders");
        }
    }
    #[test]
    fn voices_wrap_round_a_loop() {
        let mut s = Sound::silent(0.01);
        s.add(0.009, &[1.0; 100], 1.0, -1.0);
        assert!(s.l[0] > 0.9 && s.r[0].abs() < 1e-3);
    }
    #[test]
    fn wav_header_matches_its_data() {
        let w = Sound::silent(0.1).wav();
        assert_eq!(u32::from_le_bytes(w[40..44].try_into().unwrap()) as usize, w.len() - 44);
    }
}
