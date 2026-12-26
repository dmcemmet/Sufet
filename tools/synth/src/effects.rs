//! Short sounds for events, and long ones for places.
use crate::instruments::*;
use crate::{RATE, Rng, Sound};
use std::f32::consts::TAU;

const R: f32 = RATE as f32;
/// Noise through a band filter whose centre and strength follow time.
pub(crate) fn wind(seconds: f32, seed: u32, shape: impl Fn(f32) -> (f32, f32), narrow: f32) -> Vec<f32> {
    let mut g = Rng(seed | 1);
    let (mut lo, mut band) = (0.0f32, 0.0f32);
    (0..(seconds * R) as usize)
        .map(|i| {
            let (f, a) = shape(i as f32 / R);
            let k = 2.0 * (std::f32::consts::PI * (f / R).min(0.16)).sin();
            for _ in 0..2 {
                lo += k * band * 0.5;
                band += k * (g.noise() - lo - narrow * band) * 0.5;
            }
            band * a
        })
        .collect()
}
/// Short bursts of noise by the dozen: embers, or many hands.
pub(crate) struct Spark {
    pub pitch: (f32, f32),
    pub long: f32,
    /// How fast each dies away.
    pub fall: f32,
    pub breath: f32,
    pub loud: (f32, f32),
    /// How far to each side.
    pub wide: f32,
}
impl Spark {
    pub fn spread(&self, g: &mut Rng, count: usize, when: (f32, f32), parts: &mut Vec<(f32, Vec<f32>, f32, f32)>) {
        let fall = self.fall;
        for _ in 0..count {
            let (f, s) = (g.range(self.pitch.0, self.pitch.1), (g.unit() * 1e8) as u32);
            let at = g.range(when.0, when.1);
            let burst = wind(self.long, s, move |t| (f, (-t * fall).exp()), self.breath);
            parts.push((at, burst, g.range(self.loud.0, self.loud.1), g.range(-self.wide, self.wide)));
        }
    }
}
/// A mono sound with a little room round it.
pub(crate) fn one(seconds: f32, peak: f32, echo: f32, parts: &[(f32, Vec<f32>, f32, f32)]) -> Sound {
    let mut s = Sound::silent(seconds);
    for (at, v, gain, pan) in parts {
        s.add(*at, v, *gain, *pan);
    }
    if echo > 0.0 {
        s.echo(echo, 0.8);
        // An echo that wrapped round would be heard before its cause.
        let n = s.len();
        for i in 0..2000.min(n) {
            let f = i as f32 / 2000.0;
            s.l[n - 1 - i] *= f;
            s.r[n - 1 - i] *= f;
        }
    }
    s.master(peak)
}
/// Join the end of a long noise to its start.
pub(crate) fn looped(mut v: Vec<f32>, join: f32) -> Vec<f32> {
    let k = (join * R) as usize;
    let n = v.len() - k;
    for i in 0..k {
        let f = i as f32 / k as f32;
        v[i] = v[i] * f.sqrt() + v[n + i] * (1.0 - f).sqrt();
    }
    v.truncate(n);
    v
}

pub fn click() -> Sound {
    let knock = |f: f32, d: f32| -> Vec<f32> {
        (0..2600).map(|i| i as f32 / R).map(|t| (TAU * f * t).sin() * (-t * d).exp()).collect()
    };
    one(0.09, 0.35, 0.0, &[(0.0, knock(920.0, 95.0), 1.0, 0.0), (0.002, knock(1730.0, 160.0), 0.5, 0.0)])
}
pub fn road() -> Sound {
    let scrape = |s: u32| wind(0.16, s, |t| (1500.0 - t * 4000.0, (t * 60.0).min(1.0) * (-t * 22.0).exp()), 0.8);
    one(
        0.42,
        0.5,
        0.0,
        &[(0.0, scrape(3), 1.0, -0.1), (0.12, scrape(5), 0.7, 0.1), (0.13, drum(true, 0.5, 9), 0.4, 0.0)],
    )
}
pub fn build() -> Sound {
    let tap = |s, f| {
        let mut v = drum(false, f, s);
        v.iter_mut().zip(wind(0.05, s, |t| (900.0, (-t * 90.0).exp()), 0.5)).for_each(|(a, b)| *a += b);
        v
    };
    one(
        0.75,
        0.55,
        0.25,
        &[
            (0.0, tap(1, 1.0), 1.0, -0.2),
            (0.17, tap(2, 0.7), 1.0, 0.1),
            (0.31, tap(3, 1.0), 1.0, 0.0),
            (0.31, drum(true, 0.8, 4), 0.6, 0.0),
        ],
    )
}
pub fn clear() -> Sound {
    let mut parts =
        vec![(0.0, wind(0.55, 21, |t| (700.0 - t * 700.0, (t * 40.0).min(1.0) * (-t * 7.0).exp()), 0.7), 1.0, 0.0)];
    let mut g = Rng(77);
    for _ in 0..9 {
        let f = g.range(0.3, 0.7);
        parts.push((g.range(0.0, 0.3), drum(false, f, (g.unit() * 1e8) as u32), 0.6, g.range(-0.5, 0.5)));
    }
    one(0.7, 0.5, 0.15, &parts)
}
pub fn deny() -> Sound {
    one(0.4, 0.4, 0.0, &[(0.0, drum(true, 0.9, 5), 1.0, 0.0), (0.12, drum(true, 0.7, 6), 0.9, 0.0)])
}
pub fn coin() -> Sound {
    let mut g = Rng(41);
    let parts: Vec<_> = (0..7)
        .map(|i| {
            (
                i as f32 * 0.055 + g.range(0.0, 0.03),
                cymbal(g.range(0.5, 1.0), 0.45, i * 77 + 3),
                0.8,
                g.range(-0.4, 0.4),
            )
        })
        .collect();
    one(0.9, 0.4, 0.15, &parts)
}
pub fn fire() -> Sound {
    let mut g = Rng(99);
    let roar =
        wind(2.4, 7, |t| (320.0 + 120.0 * (t * 9.0).sin(), (t * 4.0).min(1.0) * ((2.4 - t) * 1.2).min(1.0)), 0.9);
    let mut parts = vec![(0.0, roar, 1.0, 0.0)];
    let spark = Spark { pitch: (1400.0, 4200.0), long: 0.025, fall: 210.0, breath: 0.4, loud: (0.5, 2.4), wide: 0.7 };
    spark.spread(&mut g, 42, (0.05, 2.1), &mut parts);
    parts.push((0.0, horn(294.0, 0.28, 0.6), 0.5, 0.0));
    parts.push((0.32, horn(294.0, 0.28, 0.6), 0.5, 0.0));
    one(2.5, 0.6, 0.1, &parts)
}
pub fn crash() -> Sound {
    let mut g = Rng(1234);
    let mut parts = vec![(
        0.0,
        wind(1.7, 13, |t| (900.0 * (-t * 2.4).exp() + 90.0, (t * 60.0).min(1.0) * (-t * 2.6).exp()), 0.7),
        1.6,
        0.0,
    )];
    for i in 0..16 {
        let t = i as f32 * 0.07 + g.range(0.0, 0.06);
        let f = (1.0 - t * 0.6).max(0.15) * g.range(0.5, 1.0);
        parts.push((t, drum(g.unit() < 0.5, f, (g.unit() * 1e8) as u32), 0.9, g.range(-0.7, 0.7)));
    }
    one(1.9, 0.65, 0.3, &parts)
}
pub fn ship() -> Sound {
    one(1.8, 0.45, 0.5, &[(0.0, horn(196.0, 0.45, 0.8), 1.0, -0.2), (0.5, horn(294.0, 0.8, 0.9), 1.0, -0.2)])
}
/// Raiders are seen: a long low call, and its answer.
pub fn alarm() -> Sound {
    let calls = [(0.0, horn(146.8, 0.7, 0.95), 1.0, -0.4), (0.75, horn(174.6, 0.9, 0.95), 0.9, 0.3)];
    let mut parts = calls.to_vec();
    parts.extend((0..4).map(|i| (i as f32 * 0.22, drum(true, 0.8, i + 3), 0.7, 0.0)));
    one(2.2, 0.55, 0.5, &parts)
}
/// Something holy or finished: a small gong and two strings.
pub fn bell() -> Sound {
    let ring = |f: f32, long: f32| -> Vec<f32> {
        (0..(long * R) as usize)
            .map(|i| i as f32 / R)
            .map(|t| {
                [(1.0, 1.0, 1.6), (2.02, 0.5, 2.6), (2.74, 0.4, 3.5), (5.41, 0.2, 7.0)]
                    .iter()
                    .map(|(k, a, d)| (TAU * f * k * t).sin() * a * (-t * d).exp())
                    .sum::<f32>()
                    * ((long - t) * 5.0).min(1.0)
            })
            .collect()
    };
    let parts = [
        (0.0, ring(392.0, 2.6), 0.5, 0.0),
        (0.05, lyre(587.3, 2.0, 0.7, 3), 0.6, 0.2),
        (0.22, lyre(784.0, 2.0, 0.7, 5), 0.5, -0.2),
    ];
    one(2.8, 0.4, 0.5, &parts)
}
pub fn news() -> Sound {
    one(1.4, 0.4, 0.4, &[(0.0, lyre(440.0, 1.2, 0.9, 3), 1.0, 0.0), (0.13, lyre(587.3, 1.2, 0.9, 5), 1.0, 0.1)])
}
pub fn won() -> Sound {
    let mut parts = vec![];
    for (i, (f, long)) in
        [(293.7, 0.24), (293.7, 0.12), (392.0, 0.36), (440.0, 0.36), (587.3, 1.6)].into_iter().enumerate()
    {
        let at = [0.0, 0.26, 0.40, 0.78, 1.16][i];
        parts.push((at, horn(f, long, 0.9), 0.8, -0.15));
        parts.push((at, horn(f * 0.75, long, 0.7), 0.5, 0.2));
        parts.push((at, drum(true, 0.9, i as u32 + 2), 0.8, 0.0));
    }
    for i in 0..8 {
        parts.push((
            1.2 + i as f32 * 0.09,
            lyre(293.7 * [1.0, 1.25, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0][i], 1.8, 0.8, i as u32 + 9),
            0.8,
            0.1,
        ));
    }
    parts.push((1.16, cymbal(1.0, 1.6, 4), 0.5, 0.3));
    one(3.6, 0.7, 0.5, &parts)
}
pub fn lost() -> Sound {
    let mut parts = vec![(0.0, drone(73.4, 4.0), 0.8, 0.0)];
    for (i, f) in [349.2, 311.1, 293.7, 220.0].into_iter().enumerate() {
        parts.push((i as f32 * 0.62, pipe(f, if i == 3 { 1.8 } else { 0.62 }, 0.8, i as u32 + 4), 0.8, 0.1));
        parts.push((i as f32 * 0.62, drum(true, 0.6, i as u32), 0.7, 0.0));
    }
    one(4.4, 0.6, 0.6, &parts)
}

pub fn sea() -> Sound {
    // Two sets of waves, whose periods divide the loop.
    let long = 24.0;
    let mut s = Sound::silent(long);
    for (seed, period, phase, pan) in [(5, 8.0, 0.0, -0.5), (17, 6.0, 0.4, 0.5), (29, 4.8, 0.7, 0.0)] {
        let v = wind(
            long + 1.0,
            seed,
            |t| {
                let p = (t / period + phase).fract();
                // Rises slowly, breaks, and hisses back down the sand.
                let a = if p < 0.4 { (p / 0.4).powi(2) } else { (-(p - 0.4) * 5.0).exp() };
                (260.0 + 900.0 * a, 0.12 + a)
            },
            1.1,
        );
        s.add(0.0, &looped(v, 1.0), 0.7, pan);
    }
    s.master(0.5)
}
pub fn rain() -> Sound {
    let mut g = Rng(606);
    let mut s = Sound::silent(12.0);
    for (seed, pan) in [(3, -0.7), (8, 0.7)] {
        s.add(0.0, &looped(wind(13.0, seed, |t| (3600.0 + 500.0 * (TAU * t / 6.0).sin(), 0.5), 1.4), 1.0), 0.8, pan);
    }
    for _ in 0..500 {
        let f = g.range(900.0, 2600.0);
        let v = wind(0.03, (g.unit() * 1e8) as u32, move |t| (f, (-t * 170.0).exp()), 0.15);
        s.add(g.range(0.0, 11.9), &v, g.range(0.1, 0.9), g.range(-0.9, 0.9));
    }
    s.master(0.4)
}
pub fn birds() -> Sound {
    let mut g = Rng(31415);
    let mut s = Sound::silent(26.0);
    // Cicadas far away.
    let hum: Vec<f32> = (0..26 * RATE)
        .map(|i| {
            let t = i as f32 / R;
            let swell = (0.5 + 0.5 * (TAU * t / 13.0).sin()).powi(2);
            (TAU * 4300.0 * t).sin() * (0.5 + 0.5 * (TAU * 38.0 * t).sin()).powi(3) * swell
        })
        .collect();
    s.add(0.0, &hum, 0.035, 0.4);
    for _ in 0..15 {
        let (mut at, pan, f, gain) =
            (g.range(0.0, 24.0), g.range(-0.8, 0.8), g.range(2300.0, 3900.0), g.range(0.2, 0.6));
        for _ in 0..(g.unit() * 5.0) as usize + 2 {
            let (rise, long) = (g.range(-900.0, 1300.0), g.range(0.05, 0.13));
            let mut ph = 0.0f32;
            let v: Vec<f32> = (0..(long * R) as usize)
                .map(|i| {
                    let u = i as f32 / R / long;
                    ph += (f + rise * u + 160.0 * (u * 40.0).sin()) / R;
                    (TAU * ph).sin() * (u * std::f32::consts::PI).sin()
                })
                .collect();
            s.add(at, &v, gain, pan);
            at += long + g.range(0.04, 0.12);
        }
    }
    s.echo(0.3, 1.0);
    s.master(0.35)
}
pub fn town() -> Sound {
    let mut g = Rng(2718);
    let mut s = Sound::silent(24.0);
    // A murmur: many short vowels, each two resonances over a buzzing voice.
    for _ in 0..240 {
        let (f0, long) = (g.range(95.0, 230.0), g.range(0.12, 0.34));
        let (a, b) = [(700.0, 1200.0), (450.0, 1900.0), (320.0, 2300.0), (500.0, 900.0), (350.0, 750.0)]
            [(g.unit() * 4.99) as usize];
        let bend = g.range(-0.15, 0.1);
        let mut ph = 0.0f32;
        let v: Vec<f32> = (0..(long * R) as usize)
            .map(|i| {
                let u = i as f32 / R / long;
                ph = (ph + f0 * (1.0 + bend * u) / R).fract();
                let voice: f32 = (1..18)
                    .map(|h| {
                        let f = f0 * h as f32;
                        let near = |c: f32, w: f32| 1.0 / (1.0 + ((f - c) / w).powi(2));
                        (TAU * ph * h as f32).sin() * (near(a, 110.0) + 0.5 * near(b, 150.0) + 0.03)
                    })
                    .sum();
                voice * (u * std::f32::consts::PI).sin()
            })
            .collect();
        s.add(g.range(0.0, 23.9), &v, g.range(0.05, 0.3), g.range(-0.9, 0.9));
    }
    // Someone hammering, a jar set down, a donkey's bell.
    for (at, n, gap) in [(2.0, 5, 0.42), (11.5, 7, 0.38), (19.0, 4, 0.45)] {
        for i in 0..n {
            s.add(at + i as f32 * gap, &drum(false, 0.7, i as u32 * 7 + 1), 0.35, 0.5);
        }
    }
    for (at, pan) in [(6.0, -0.6), (6.5, -0.55), (7.0, -0.5), (15.0, 0.3), (15.5, 0.35)] {
        s.add(at, &cymbal(0.5, 0.5, 9), 0.10, pan);
    }
    s.echo(0.7, 1.4);
    s.master(0.4)
}
