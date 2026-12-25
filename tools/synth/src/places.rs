//! What is heard at a workshop, a pen or a market, and from people in the
//! street. Each is a second or two long and plays now and then, never as a loop.
use crate::effects::{one, wind};
use crate::instruments::*;
use crate::{RATE, Rng, Sound};
use std::f32::consts::{PI, TAU};

const R: f32 = RATE as f32;
/// When, what, how loud, and how far to the right.
type Part = (f32, Vec<f32>, f32, f32);

/// A struck thing: tones that die away, each with its pitch, strength and
/// haste, and the short noise of the blow. Metal rings long and out of tune,
/// wood and stone hardly at all.
fn struck(tones: &[(f32, f32, f32)], long: f32, blow: (f32, f32), seed: u32) -> Vec<f32> {
    let mut v = wind(long, seed, |t| (blow.0, blow.1 * (-t * 130.0).exp()), 0.5);
    for (i, s) in v.iter_mut().enumerate() {
        let t = i as f32 / R;
        let ring: f32 = tones.iter().map(|(f, a, d)| (TAU * f * t).sin() * a * (-t * d).exp()).sum();
        *s += ring * (t * 3000.0).min(1.0) * ((long - t) * 30.0).min(1.0);
    }
    v
}
/// The same blow struck a little higher or lower.
fn tuned(tones: &[(f32, f32, f32)], k: f32) -> Vec<(f32, f32, f32)> {
    tones.iter().map(|(f, a, d)| (f * k, *a, *d)).collect()
}
const ANVIL: [(f32, f32, f32); 5] =
    [(1130.0, 0.5, 9.0), (1870.0, 0.7, 7.0), (2940.0, 0.6, 8.0), (4210.0, 0.35, 11.0), (6350.0, 0.2, 16.0)];
const STONE: [(f32, f32, f32); 3] = [(1650.0, 0.6, 70.0), (2480.0, 0.5, 90.0), (3900.0, 0.3, 120.0)];
const WOOD: [(f32, f32, f32); 3] = [(210.0, 0.9, 34.0), (390.0, 0.6, 46.0), (840.0, 0.3, 70.0)];
const CLAY: [(f32, f32, f32); 3] = [(340.0, 0.7, 30.0), (760.0, 0.5, 38.0), (1420.0, 0.25, 55.0)];

/// Blows at these moments, by hands that are never quite even.
fn blows(at: &[(f32, f32)], tones: &[(f32, f32, f32)], long: f32, blow: (f32, f32), pan: f32, seed: u32) -> Vec<Part> {
    let mut g = Rng(seed | 1);
    at.iter()
        .map(|(t, force)| {
            let k = g.range(0.985, 1.015);
            let s = (g.unit() * 1e8) as u32;
            (t + g.range(0.0, 0.02), struck(&tuned(tones, k), long, blow, s), *force, pan)
        })
        .collect()
}
/// A breath of filtered noise that swells and fades: a sweep, a rub, a splash.
fn rub(long: f32, from: f32, to: f32, narrow: f32, seed: u32) -> Vec<f32> {
    wind(long, seed, |t| (from + (to - from) * t / long, (PI * t / long).sin().max(0.0).powf(1.4)), narrow)
}

pub fn hammer() -> Sound {
    let mut p = blows(&[(0.0, 1.0), (0.62, 1.0), (0.86, 0.35), (1.24, 1.0)], &ANVIL, 0.7, (2600.0, 1.6), 0.0, 3);
    p.extend(blows(&[(0.0, 0.5), (0.62, 0.5), (1.24, 0.5)], &WOOD, 0.2, (500.0, 1.0), 0.0, 5));
    one(2.1, 0.4, 0.2, &p)
}
/// Bellows: in through the skin, out through the coals.
pub fn furnace() -> Sound {
    let mut p = vec![];
    for i in 0..2 {
        let t = i as f32 * 1.3;
        p.push((t, rub(0.5, 900.0, 1500.0, 0.8, 11 + i), 0.35, -0.2));
        p.push((t + 0.45, rub(0.85, 420.0, 230.0, 0.9, 17 + i), 1.6, 0.0));
        p.extend(blows(&[(t + 0.44, 0.35)], &WOOD, 0.2, (400.0, 0.6), -0.2, 23 + i));
    }
    let mut g = Rng(37);
    for _ in 0..16 {
        let (f, s) = (g.range(1500.0, 3800.0), (g.unit() * 1e8) as u32);
        p.push((g.range(0.4, 2.5), wind(0.02, s, move |t| (f, (-t * 220.0).exp()), 0.4), g.range(0.2, 0.8), 0.1));
    }
    one(2.9, 0.35, 0.12, &p)
}
/// One blow on the die, and the coin falls among the others.
pub fn strike() -> Sound {
    let mut p = blows(&[(0.0, 1.0), (0.95, 1.0)], &tuned(&ANVIL, 1.5), 0.35, (3400.0, 1.6), 0.0, 41);
    for (i, t) in [0.42, 0.5, 1.36, 1.45].into_iter().enumerate() {
        p.push((t, cymbal(0.6, 0.4, i as u32 * 31 + 7), 0.35, 0.2));
    }
    one(1.9, 0.35, 0.15, &p)
}
pub fn pick() -> Sound {
    let mut p = blows(&[(0.0, 1.0), (0.7, 0.9), (1.4, 1.0)], &STONE, 0.12, (1900.0, 2.4), -0.1, 43);
    p.extend(blows(&[(0.33, 0.5), (1.05, 0.6)], &STONE, 0.12, (1500.0, 2.0), 0.5, 47));
    // Loose stones run down.
    let mut g = Rng(53);
    for _ in 0..10 {
        let k = g.range(0.6, 1.3);
        p.push((g.range(1.45, 1.95), struck(&tuned(&CLAY, k), 0.08, (1200.0, 0.8), 59), g.range(0.1, 0.3), 0.1));
    }
    one(2.2, 0.4, 0.45, &p)
}
pub fn chisel() -> Sound {
    let taps: Vec<(f32, f32)> =
        (0..9).map(|i| (i as f32 * 0.17 + if i > 4 { 0.25 } else { 0.0 }, 0.6 + (i % 3) as f32 * 0.2)).collect();
    one(2.0, 0.32, 0.2, &blows(&taps, &tuned(&STONE, 1.35), 0.09, (2900.0, 1.3), 0.0, 61))
}
pub fn axe() -> Sound {
    let mut p = blows(&[(0.0, 1.0), (0.85, 0.9), (1.7, 1.0)], &tuned(&WOOD, 1.3), 0.22, (1100.0, 2.6), 0.0, 67);
    p.push((1.78, rub(0.5, 2600.0, 1300.0, 1.2, 71), 0.25, 0.2));
    one(2.4, 0.4, 0.4, &p)
}
pub fn saw() -> Sound {
    let mut p = vec![];
    for i in 0..5u32 {
        let (at, push) = (i as f32 * 0.36, i % 2 == 0);
        let (a, b) = if push { (1500.0, 2500.0) } else { (2100.0, 1300.0) };
        // Teeth, one after another, make the stroke rasp.
        let v: Vec<f32> = rub(0.33, a, b, 0.45, 73 + i)
            .into_iter()
            .enumerate()
            .map(|(k, s)| s * (0.45 + 0.55 * (TAU * 62.0 * k as f32 / R).sin().max(0.0)))
            .collect();
        p.push((at, v, if push { 1.0 } else { 0.6 }, 0.0));
    }
    p.extend(blows(&[(1.95, 0.8), (2.2, 0.8)], &WOOD, 0.2, (700.0, 1.4), 0.4, 79));
    one(2.6, 0.32, 0.15, &p)
}
/// The shuttle runs, the beater knocks, and the clay weights answer.
pub fn loom() -> Sound {
    let mut p = vec![];
    for i in 0..3u32 {
        let t = i as f32 * 0.72;
        p.push((t, rub(0.24, 1400.0, 2400.0, 0.9, 83 + i), 0.45, if i % 2 == 0 { -0.3 } else { 0.3 }));
        p.extend(blows(&[(t + 0.30, 1.0), (t + 0.41, 0.8)], &tuned(&WOOD, 1.7), 0.14, (900.0, 1.0), 0.0, 89 + i));
        let rattle = [(t + 0.52, 0.2), (t + 0.56, 0.16), (t + 0.61, 0.12)];
        p.extend(blows(&rattle, &tuned(&CLAY, 1.6), 0.07, (1800.0, 0.5), 0.1, 97 + i));
    }
    one(2.3, 0.34, 0.12, &p)
}
/// Stone on stone, round and round, with a wet hand on the clay.
pub fn wheel() -> Sound {
    let turn = wind(2.4, 101, |t| (230.0 + 90.0 * (TAU * 2.1 * t).sin(), 0.7 * (PI * t / 2.4).sin()), 0.5);
    let wet = wind(2.2, 103, |t| (1300.0 + 500.0 * (TAU * 1.05 * t).sin(), 0.18 * (PI * t / 2.2).sin()), 0.7);
    let mut p = vec![(0.0, turn, 1.4, 0.0), (0.1, wet, 1.0, 0.2)];
    p.extend(blows(&[(0.2, 0.25), (0.68, 0.22), (1.16, 0.25), (1.64, 0.2)], &WOOD, 0.1, (400.0, 0.4), 0.0, 107));
    one(2.5, 0.3, 0.1, &p)
}
/// A beam that takes the weight of a stone, and oil that runs.
pub fn press() -> Sound {
    let mut g = Rng(109);
    let mut ph = 0.0f32;
    // Wood sticks and slips: a run of small clicks whose rate wanders.
    let creak: Vec<f32> = (0..(1.3 * R) as usize)
        .map(|i| {
            let t = i as f32 / R;
            let was = ph;
            ph += (55.0 + 45.0 * (t * 2.6).sin() + 14.0 * (t * 11.0).sin()) / R;
            let click = if ph.floor() > was.floor() { g.range(0.5, 1.0) } else { 0.0 };
            click * (PI * t / 1.3).sin()
        })
        .collect();
    let body = creak
        .iter()
        .scan([0.0f32; 4], |m, x| {
            // The beam's own tones.
            let mut out = 0.0;
            for (k, f) in [430.0f32, 980.0].into_iter().enumerate() {
                let (w, r) = (TAU * f / R, 0.994f32);
                let y = x + 2.0 * r * w.cos() * m[k * 2] - r * r * m[k * 2 + 1];
                (m[k * 2 + 1], m[k * 2]) = (m[k * 2], y);
                out += y * w.sin();
            }
            Some(out)
        })
        .collect();
    one(2.2, 0.3, 0.2, &[(0.0, body, 1.0, 0.0), (1.0, bubbles(1.1, 26, 113), 0.45, 0.2)])
}
/// Many small drops: each a tone that climbs as its bubble closes.
fn bubbles(long: f32, n: usize, seed: u32) -> Vec<f32> {
    let mut g = Rng(seed | 1);
    let mut out = vec![0.0f32; (long * R) as usize];
    for _ in 0..n {
        let (at, f, d) = (g.range(0.0, long - 0.09), g.range(500.0, 1900.0), g.range(28.0, 70.0));
        let (rise, a) = (g.range(1.0, 5.0), g.range(0.2, 1.0));
        let start = (at * R) as usize;
        for i in 0..(0.085 * R) as usize {
            let t = i as f32 / R;
            let v = (TAU * f * (t + rise * t * t)).sin() * (-t * d).exp() * (t * 900.0).min(1.0);
            out[start + i] += v * a * (1.0 - t / 0.085);
        }
    }
    out
}
pub fn splash() -> Sound {
    let p = [
        (0.0, rub(0.5, 1500.0, 600.0, 1.1, 127), 1.0, -0.1),
        (0.1, bubbles(1.0, 34, 131), 0.5, 0.0),
        (0.95, rub(0.45, 1300.0, 700.0, 1.1, 137), 0.8, 0.2),
        (1.1, bubbles(0.8, 22, 139), 0.4, 0.2),
    ];
    one(2.1, 0.32, 0.15, &p)
}
/// Water poured from a jar, whose note climbs as the other fills.
pub fn pour() -> Sound {
    let stream =
        wind(1.7, 149, |t| (520.0 + 620.0 * (t / 1.7).powi(2), (t * 9.0).min(1.0) * ((1.7 - t) * 6.0).min(1.0)), 0.35);
    let mut p = vec![(0.1, stream, 0.7, 0.0), (0.15, bubbles(1.6, 60, 151), 0.5, 0.0)];
    p.extend(blows(&[(0.0, 0.3), (1.95, 0.5)], &CLAY, 0.18, (900.0, 0.6), 0.1, 157));
    one(2.3, 0.3, 0.25, &p)
}
/// A hoe in dry soil.
pub fn dig() -> Sound {
    let mut p = vec![];
    for i in 0..3u32 {
        let t = i as f32 * 0.78;
        p.push((t, wind(0.12, 163 + i, |t| (650.0, (-t * 45.0).exp()), 0.8), 1.6, 0.0));
        p.push((t + 0.09, rub(0.32, 1100.0, 2300.0, 1.3, 167 + i), 0.5, 0.2));
    }
    one(2.2, 0.3, 0.05, &p)
}
/// Someone shakes a branch, and olives fall on a cloth.
pub fn rustle() -> Sound {
    let mut g = Rng(173);
    let leaves = |s: u32| -> Vec<f32> {
        let v = wind(0.9, s, |t| (3300.0, (PI * t / 0.9).sin().max(0.0)), 1.3);
        v.into_iter().enumerate().map(|(i, x)| x * (0.4 + 0.6 * (TAU * 9.0 * i as f32 / R).sin().abs())).collect()
    };
    let mut p = vec![(0.0, leaves(179), 0.8, -0.2), (0.9, leaves(181), 0.7, 0.1)];
    for _ in 0..22 {
        let s = (g.unit() * 1e8) as u32;
        p.push((g.range(0.3, 1.9), struck(&[(260.0, 0.6, 60.0)], 0.06, (500.0, 0.5), s), g.range(0.2, 0.7), 0.0));
    }
    one(2.1, 0.26, 0.1, &p)
}
/// Jars set down side by side.
pub fn jars() -> Sound {
    let mut p = blows(&[(0.0, 0.9), (0.55, 1.0), (1.2, 0.8)], &CLAY, 0.3, (700.0, 1.0), 0.0, 191);
    p.extend(blows(&[(0.6, 0.5), (1.26, 0.4)], &tuned(&CLAY, 1.4), 0.25, (1500.0, 0.6), 0.2, 193));
    p.extend(blows(&[(0.0, 0.5), (0.55, 0.5), (1.2, 0.5)], &WOOD, 0.2, (300.0, 0.8), 0.0, 197));
    one(1.8, 0.34, 0.3, &p)
}
/// The healer grinds roots.
pub fn mortar() -> Sound {
    let mut p = blows(&[(0.0, 0.8), (0.34, 0.8), (0.68, 0.8)], &tuned(&CLAY, 1.2), 0.15, (1300.0, 1.0), 0.0, 199);
    p.extend((0..3u32).map(|i| (1.0 + i as f32 * 0.34, rub(0.32, 900.0, 1500.0, 0.8, 211 + i), 0.6, 0.0)));
    one(2.2, 0.28, 0.12, &p)
}
pub fn oars() -> Sound {
    let mut p = vec![];
    for i in 0..2u32 {
        let t = i as f32 * 1.25;
        p.extend(blows(&[(t, 0.6)], &WOOD, 0.25, (350.0, 0.8), -0.1, 223 + i));
        p.push((t + 0.12, rub(0.75, 500.0, 1100.0, 1.0, 227 + i), 0.9, 0.1));
        p.push((t + 0.55, bubbles(0.6, 14, 229 + i), 0.35, 0.1));
    }
    one(2.5, 0.3, 0.12, &p)
}
/// An axle that wants grease, on a stony road.
pub fn cart() -> Sound {
    let mut p = vec![];
    let roll = wind(
        2.4,
        233,
        |t| (260.0 + 60.0 * (t * 21.0).sin(), (PI * t / 2.4).sin() * (0.6 + 0.4 * (t * 33.0).sin().abs())),
        0.8,
    );
    p.push((0.0, roll, 1.4, 0.0));
    for i in 0..3 {
        let f = 720.0 + 40.0 * i as f32;
        let squeak: Vec<f32> = (0..(0.26 * R) as usize)
            .map(|k| {
                let u = k as f32 / R / 0.26;
                let turn = f * u * 0.26 + 30.0 * (1.0 - (PI * u).cos()) / PI;
                ((TAU * turn).sin() + 0.4 * (TAU * 2.0 * turn).sin()) * (PI * u).sin().powi(2)
            })
            .collect();
        p.push((0.3 + i as f32 * 0.7, squeak, 0.10, 0.1));
    }
    let mut g = Rng(239);
    for _ in 0..7 {
        let s = (g.unit() * 1e8) as u32;
        p.push((g.range(0.2, 2.0), struck(&WOOD, 0.12, (500.0, 0.8), s), g.range(0.2, 0.5), 0.0));
    }
    one(2.5, 0.3, 0.05, &p)
}
/// Feet and shields on parade.
pub fn march() -> Sound {
    let mut p = vec![];
    for i in 0..4u32 {
        let t = i as f32 * 0.55;
        for k in 0..6u32 {
            let pan = k as f32 * 0.3 - 0.75;
            let v = wind(0.11, 241 + i * 7 + k, |t| (420.0, (-t * 50.0).exp()), 0.9);
            p.push((t + k as f32 * 0.011, v, 0.7, pan));
        }
        if i % 2 == 1 {
            p.extend(blows(&[(t + 0.02, 0.5)], &tuned(&WOOD, 1.2), 0.2, (900.0, 1.0), 0.3, 251 + i));
        }
    }
    one(2.4, 0.34, 0.25, &p)
}
/// Bronze on bronze and on wood.
pub fn clash() -> Sound {
    let mut p =
        blows(&[(0.0, 0.8), (0.41, 1.0), (0.95, 0.7), (1.2, 0.9)], &tuned(&ANVIL, 1.25), 0.5, (3800.0, 2.0), -0.2, 257);
    p.extend(blows(&[(0.2, 1.0), (0.72, 1.0), (1.42, 1.0)], &WOOD, 0.25, (900.0, 2.4), 0.3, 263));
    one(2.0, 0.38, 0.3, &p)
}
pub fn crackle() -> Sound {
    let mut g = Rng(269);
    let mut p = vec![(0.0, wind(2.3, 271, |t| (300.0 + 90.0 * (t * 13.0).sin(), (PI * t / 2.3).sin()), 0.9), 0.9, 0.0)];
    for _ in 0..40 {
        let (f, s) = (g.range(1300.0, 4600.0), (g.unit() * 1e8) as u32);
        p.push((
            g.range(0.1, 2.1),
            wind(0.022, s, move |t| (f, (-t * 230.0).exp()), 0.4),
            g.range(0.4, 2.0),
            g.range(-0.6, 0.6),
        ));
    }
    one(2.4, 0.36, 0.1, &p)
}
/// Far thunder: a crack that is mostly gone, then the long roll.
pub fn thunder() -> Sound {
    let mut g = Rng(277);
    let mut p = vec![(0.0, wind(0.5, 281, |t| (900.0 - t * 1200.0, (-t * 9.0).exp()), 0.8), 0.6, 0.2)];
    for i in 0..9u32 {
        let (at, long) = (0.1 + i as f32 * 0.42 + g.range(0.0, 0.25), g.range(0.9, 1.7));
        let f = g.range(70.0, 170.0);
        let v = wind(long, 283 + i, move |t| (f, (t * 9.0).min(1.0) * ((long - t) / long).powi(2)), 0.8);
        p.push((at, v, 3.2 * (1.0 - i as f32 * 0.09), g.range(-0.6, 0.6)));
    }
    one(5.6, 0.5, 0.4, &p)
}
/// Wind over bare rock, as a loop.
pub fn gusts() -> Sound {
    let long = 22.0;
    let mut s = Sound::silent(long);
    for (seed, a, b, pan) in [(293, 2.0, 5.0, -0.6), (307, 3.0, 4.0, 0.6)] {
        let v = wind(
            long + 1.0,
            seed,
            |t| {
                // Whole turns in the loop, so that its end meets its start.
                let g = 0.5 + 0.3 * (TAU * a * t / long).sin() + 0.2 * (TAU * b * t / long + pan).sin();
                (260.0 + 480.0 * g, 0.15 + g * g)
            },
            0.5,
        );
        s.add(0.0, &crate::effects::looped(v, 1.0), 0.8, pan);
    }
    s.master(0.3)
}

// Throats: people and beasts.

/// The two lowest resonances of a mouth shaped to a vowel, for a grown man.
const AH: (f32, f32) = (730.0, 1150.0);
const EH: (f32, f32) = (530.0, 1800.0);
const EE: (f32, f32) = (300.0, 2250.0);
const OH: (f32, f32) = (500.0, 880.0);
const OO: (f32, f32) = (330.0, 780.0);

/// How a consonant opens a syllable.
#[derive(Clone, Copy)]
enum Open {
    /// k, t, b: a stop, and a puff of noise at this pitch.
    Stop(f32),
    /// s, sh, h.
    Hiss(f32),
    /// m, n, l: the voice alone, through the nose.
    Hum,
}
struct Throat {
    /// Pitch of the voice, and of the mouth compared with a man's.
    pitch: f32,
    mouth: f32,
    /// Roughness: 0 sings, 1 growls.
    rough: f32,
}
const MAN: Throat = Throat { pitch: 118.0, mouth: 1.0, rough: 0.25 };
const WOMAN: Throat = Throat { pitch: 205.0, mouth: 1.17, rough: 0.12 };
const CHILD: Throat = Throat { pitch: 300.0, mouth: 1.35, rough: 0.08 };

/// A voiced sound whose pitch and mouth move over time. `at` gives pitch in Hz,
/// both resonances and loudness for a moment from 0 to 1.
fn voiced(long: f32, rough: f32, seed: u32, at: impl Fn(f32) -> (f32, (f32, f32), f32)) -> Vec<f32> {
    let mut g = Rng(seed | 1);
    let (mut ph, mut drift) = (0.0f32, 0.0f32);
    // Resonators driven by a pulse for each opening of the vocal folds.
    let mut m = [[0.0f32; 2]; 3];
    let (mut air, mut last) = (0.0f32, 0.0f32);
    (0..(long * R) as usize)
        .map(|i| {
            let (f0, (a, b), loud) = at(i as f32 / R / long);
            drift += (g.noise() - drift) * 0.002;
            ph += f0 * (1.0 + drift * (0.6 + rough * 6.0)) / R;
            if ph >= 1.0 {
                ph -= 1.0;
            }
            // Folds open slowly and shut at once.
            let open = 0.62;
            let pulse = if ph < open { (PI * ph / open).sin().powi(2) * ph / open } else { 0.0 };
            air += (g.noise() - air) * 0.5;
            let source = pulse - 0.16 + air * (0.03 + rough * 0.25) * (0.3 + pulse);
            let mut out = 0.0;
            for (k, (f, wide, gain)) in
                [(a, 90.0, 1.0), (b, 110.0, 2.4), (b.max(1500.0) + 950.0, 200.0, 1.3)].into_iter().enumerate()
            {
                let r = (-PI * wide / R).exp();
                let w = TAU * f.min(9000.0) / R;
                let y = source * (1.0 - r) * 2.0 + 2.0 * r * w.cos() * m[k][0] - r * r * m[k][1];
                m[k] = [y, m[k][0]];
                out += y * gain * w.sin().max(0.05) * 6.0;
            }
            // Lips pass on change, not pressure, which favours the higher tones.
            let heard = out - 0.96 * last;
            last = out;
            heard * 5.0 * loud
        })
        .collect()
}
/// Words in no language: syllables that glide from one mouth to the next. The
/// tune gives each its pitch, compared with the speaker's own.
fn speech(who: &Throat, at: f32, words: &[(Open, (f32, f32), f32, f32)], gain: f32, pan: f32, seed: u32) -> Vec<Part> {
    let mut out = vec![];
    let mut now = at;
    for (i, (open, vowel, long, tune)) in words.iter().enumerate() {
        let s = seed + i as u32 * 17;
        let scale = |v: (f32, f32)| (v.0 * who.mouth, v.1 * who.mouth);
        let next = words.get(i + 1).map_or(*vowel, |w| w.1);
        let to = words.get(i + 1).map_or(tune * 0.92, |w| w.3);
        let (a, b, p) = (scale(*vowel), scale(next), who.pitch);
        let humming = matches!(open, Open::Hum);
        match open {
            Open::Stop(f) => {
                let f = f * who.mouth;
                out.push((now, wind(0.03, s, move |t| (f, (-t * 150.0).exp()), 0.6), gain * 0.5, pan));
                now += 0.025;
            }
            Open::Hiss(f) => {
                let f = f * who.mouth;
                out.push((now, wind(0.1, s, move |t| (f, (PI * t / 0.1).sin().max(0.0)), 0.9), gain * 0.16, pan));
                now += 0.075;
            }
            _ => {}
        }
        let v = voiced(*long + 0.04, who.rough, s, |u| {
            let glide = ((u - 0.55) / 0.45).clamp(0.0, 1.0) * 0.6;
            let mut mouth = (a.0 + (b.0 - a.0) * glide, a.1 + (b.1 - a.1) * glide);
            let mut loud = (u * 14.0).min(1.0) * ((1.0 - u) * 7.0).min(1.0);
            if humming && u < 0.3 {
                mouth = (270.0 * who.mouth, 1100.0);
                loud *= 0.5;
            }
            (p * (tune + (to - tune) * u), mouth, loud)
        });
        out.push((now, v, gain, pan));
        now += long;
    }
    out
}
/// A word or two in passing, content or cross.
fn remark(who: &Throat, cross: bool, seed: u32) -> Sound {
    use Open::*;
    let k = Stop(1900.0);
    let p = if cross {
        // Short, hard, and falling.
        let words = [
            (Hiss(1300.0), AH, 0.13, 1.25),
            (k, AH, 0.12, 1.3),
            (Stop(900.0), OH, 0.22, 1.05),
            (Hum, EH, 0.12, 1.0),
            (k, OO, 0.3, 0.8),
        ];
        speech(who, 0.0, &words, 1.0, 0.0, seed)
    } else {
        // A greeting that lifts at the end.
        let words = [
            (Hiss(3200.0), AH, 0.17, 1.0),
            (Hum, OH, 0.2, 1.14),
            (Hum, EE, 0.1, 1.05),
            (Stop(1500.0), AH, 0.15, 1.0),
            (Hum, EH, 0.27, 1.25),
        ];
        speech(who, 0.0, &words, 1.0, 0.0, seed)
    };
    one(1.4, 0.32, 0.12, &p)
}
pub fn man() -> Sound {
    remark(&MAN, false, 311)
}
pub fn man_cross() -> Sound {
    remark(&MAN, true, 313)
}
pub fn woman() -> Sound {
    remark(&WOMAN, false, 317)
}
pub fn woman_cross() -> Sound {
    remark(&WOMAN, true, 331)
}
pub fn child() -> Sound {
    remark(&CHILD, false, 337)
}
/// A seller's cry, drawn out, and somebody who haggles.
pub fn market() -> Sound {
    use Open::*;
    let cry = [(Hum, AH, 0.3, 1.5), (Stop(1700.0), EH, 0.18, 1.7), (Hum, AH, 0.62, 1.95), (Hum, OO, 0.3, 1.4)];
    let mut p = speech(&WOMAN, 0.0, &cry, 1.0, -0.2, 347);
    let reply = [(Stop(1200.0), OH, 0.15, 1.0), (Hum, AH, 0.14, 1.1), (Stop(1900.0), EH, 0.2, 0.9)];
    p.extend(speech(&MAN, 1.5, &reply, 0.7, 0.4, 349));
    p.extend((0..3).map(|i| (1.9 + i as f32 * 0.07, cymbal(0.4, 0.3, i * 13 + 5), 0.12, 0.3)));
    one(2.7, 0.32, 0.3, &p)
}
/// Pupils say a line after their teacher, more or less together.
pub fn pupils() -> Sound {
    use Open::*;
    let mut g = Rng(353);
    let line =
        [(Stop(900.0), AH, 0.24, 1.0), (Hum, EH, 0.24, 1.0), (Stop(1700.0), AH, 0.24, 1.12), (Hum, OH, 0.4, 0.95)];
    let mut p = speech(&MAN, 0.0, &line, 0.8, -0.3, 359);
    for i in 0..6u32 {
        let who = Throat { pitch: 285.0 * g.range(0.9, 1.12), mouth: g.range(1.28, 1.42), rough: 0.1 };
        p.extend(speech(&who, 1.35 + g.range(0.0, 0.07), &line, 0.45, i as f32 * 0.25 - 0.4, 367 + i * 101));
    }
    one(2.9, 0.28, 0.3, &p)
}
/// A crowd that likes what it sees.
pub fn cheer() -> Sound {
    let mut g = Rng(373);
    let mut p = vec![];
    for i in 0..22u32 {
        let (f, mouth, long) = (g.range(120.0, 300.0), g.range(1.0, 1.35), g.range(0.7, 1.5));
        let v = voiced(long, 0.35, 379 + i * 3, |u| {
            let a = (AH.0 * mouth, AH.1 * mouth);
            (f * (1.0 + 0.35 * (PI * u).sin()), a, (u * 6.0).min(1.0) * (1.0 - u).powf(0.7))
        });
        p.push((g.range(0.0, 0.5), v, g.range(0.2, 0.6), g.range(-0.8, 0.8)));
    }
    for _ in 0..70 {
        let (f, s) = (g.range(900.0, 1700.0), (g.unit() * 1e8) as u32);
        p.push((
            g.range(0.3, 2.1),
            wind(0.03, s, move |t| (f, (-t * 150.0).exp()), 0.6),
            g.range(0.3, 0.9),
            g.range(-0.8, 0.8),
        ));
    }
    one(2.5, 0.28, 0.4, &p)
}
/// Priestesses hum before the altar, and a sistrum shakes.
pub fn chant() -> Sound {
    let mut p = vec![];
    for (i, (f, at, long)) in [(220.0, 0.0, 1.5), (247.0, 1.2, 1.2), (196.0, 2.1, 1.9)].into_iter().enumerate() {
        for k in 0..3u32 {
            let tune = [0.996, 1.0, 1.005][k as usize];
            let v = voiced(long, 0.02, 383 + i as u32 * 7 + k, |u| {
                let shape = (u * 5.0).min(1.0) * ((1.0 - u) * 4.0).min(1.0);
                (f * tune * (1.0 + 0.006 * (TAU * 5.0 * u * long).sin()), (OH.0 * 1.15, OH.1 * 1.15), shape)
            });
            p.push((at, v, 0.5, k as f32 * 0.5 - 0.5));
        }
    }
    p.extend((0..5).map(|i| (0.2 + i as f32 * 0.7, cymbal(0.4, 0.35, i * 11 + 3), 0.12, 0.5)));
    one(4.2, 0.26, 0.6, &p)
}
/// Somebody practises a turn of a tune.
pub fn strings() -> Sound {
    let tune = [(0.0, 293.7), (0.22, 349.2), (0.44, 392.0), (0.88, 440.0), (1.1, 392.0), (1.32, 349.2), (1.76, 293.7)];
    let p: Vec<Part> = tune
        .into_iter()
        .enumerate()
        .map(|(i, (at, f))| (at, lyre(f, 1.6, if i % 3 == 0 { 0.8 } else { 0.6 }, i as u32 * 5 + 3), 1.0, 0.0))
        .chain([
            (0.0, drum(true, 0.5, 3), 0.6, -0.2),
            (0.88, drum(true, 0.5, 5), 0.6, -0.2),
            (1.76, drum(false, 0.5, 7), 0.6, -0.2),
        ])
        .collect();
    one(3.4, 0.3, 0.4, &p)
}

fn bleat(pitch: f32, mouth: f32, long: f32, shake: f32, seed: u32) -> Vec<f32> {
    voiced(long, 0.5, seed, |u| {
        // The shake is what makes a bleat.
        let s = (TAU * shake * u * long).sin();
        let open = (u * 8.0).min(1.0);
        let shape = (u * 12.0).min(1.0) * ((1.0 - u) * 5.0).min(1.0) * (0.62 + 0.38 * s);
        (pitch * (1.08 - 0.2 * u + 0.05 * s), ((350.0 + 420.0 * open) * mouth, 1750.0 * mouth), shape)
    })
}
pub fn goats() -> Sound {
    let p = [
        (0.0, bleat(335.0, 1.15, 0.75, 10.5, 389), 1.0, -0.2),
        (1.0, bleat(440.0, 1.35, 0.5, 12.0, 397), 0.6, 0.5),
        (0.7, cymbal(0.3, 0.4, 5), 0.12, 0.3),
        (1.5, cymbal(0.3, 0.4, 9), 0.10, 0.3),
    ];
    one(2.0, 0.3, 0.15, &p)
}
pub fn sheep() -> Sound {
    let p = [
        (0.0, bleat(190.0, 0.95, 0.95, 7.2, 401), 1.0, 0.1),
        (1.15, bleat(260.0, 1.15, 0.7, 8.5, 409), 0.6, -0.5),
        (0.5, cymbal(0.25, 0.5, 15), 0.10, -0.2),
    ];
    one(2.2, 0.3, 0.15, &p)
}
pub fn donkey() -> Sound {
    let mut p = vec![];
    for i in 0..3u32 {
        let t = i as f32 * 0.62;
        let hee = voiced(0.26, 0.9, 419 + i, |u| (520.0 + 160.0 * u, (900.0, 1900.0), (PI * u).sin()));
        let haw = voiced(0.34, 0.8, 421 + i, |u| (215.0 - 40.0 * u, (620.0, 1150.0), (PI * u).sin().powf(0.6)));
        p.push((t, hee, 0.35, 0.0));
        p.push((t + 0.26, haw, 1.0 - i as f32 * 0.2, 0.0));
    }
    one(2.1, 0.3, 0.2, &p)
}
pub fn dog() -> Sound {
    let bark = |pitch: f32, seed: u32| {
        voiced(0.17, 0.9, seed, |u| {
            (pitch * (1.25 - 0.5 * u), (750.0 - 250.0 * u, 1500.0), (u * 14.0).min(1.0) * (1.0 - u).powf(0.8))
        })
    };
    let p = [(0.0, bark(330.0, 431), 1.0, 0.0), (0.32, bark(320.0, 433), 0.9, 0.0), (0.95, bark(340.0, 439), 1.0, 0.0)];
    one(1.5, 0.3, 0.35, &p)
}
/// A long roar from a deep chest, and two short ones after it.
pub fn roar() -> Sound {
    let one_of = |long: f32, pitch: f32, seed: u32| {
        voiced(long, 2.4, seed, move |u| {
            let open = (PI * u.powf(0.6)).sin();
            (pitch * (0.8 + 0.5 * open), (420.0 + 330.0 * open, 1050.0), (u * 9.0).min(1.0) * (1.0 - u).powf(0.6))
        })
    };
    let p = [
        (0.0, one_of(1.5, 92.0, 457), 1.0, 0.0),
        (0.02, one_of(1.45, 61.0, 461), 0.9, 0.1),
        (1.45, one_of(0.4, 84.0, 463), 0.6, 0.0),
        (1.9, one_of(0.35, 78.0, 467), 0.45, 0.0),
    ];
    one(2.8, 0.45, 0.45, &p)
}
/// A big snake: breath through teeth, with a rattle under it.
pub fn hiss() -> Sound {
    let mut g = Rng(479);
    let mut last = 0.0f32;
    let long = (1.5 * R) as usize;
    let breath: Vec<f32> = (0..long)
        .map(|i| {
            let u = i as f32 / long as f32;
            let n = g.noise();
            // Only the high part of the noise is left.
            let high = n - last;
            last = n;
            let loud = (u * 7.0).min(1.0) * (1.0 - u).powf(0.8);
            high * 0.3 * loud * (0.8 + 0.2 * (u * 60.0).sin())
        })
        .collect();
    let growl = voiced(1.1, 2.0, 487, |u| (70.0 - 15.0 * u, (380.0, 900.0), (PI * u).sin()));
    one(1.9, 0.35, 0.35, &[(0.0, breath, 0.9, 0.0), (0.15, growl, 0.4, 0.0)])
}
pub fn gulls() -> Sound {
    let cry = |f: f32, long: f32, seed: u32| {
        voiced(long, 0.35, seed, move |u| {
            // "Kyow": a quick rise, then a long fall.
            let bend = if u < 0.18 { 0.8 + u * 1.5 } else { 1.07 - 0.45 * (u - 0.18) };
            (f * bend, (1500.0, 3000.0), (u * 16.0).min(1.0) * (1.0 - u).powf(0.7))
        })
    };
    let mut p = vec![(0.0, cry(1150.0, 0.55, 443), 0.8, -0.5), (0.62, cry(1100.0, 0.5, 449), 0.6, -0.4)];
    for i in 0..4u32 {
        p.push((1.35 + i as f32 * 0.21, cry(1320.0, 0.19, 457 + i), 0.6 - i as f32 * 0.09, 0.5));
    }
    one(2.7, 0.22, 0.5, &p)
}
