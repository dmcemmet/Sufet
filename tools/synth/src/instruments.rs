//! Lyre, double pipe, drums and cymbals: what pictures and finds show in
//! Phoenician hands. How they sounded together is a guess.
use crate::{RATE, Rng};
use std::f32::consts::TAU;

const R: f32 = RATE as f32;
fn len(s: f32) -> usize {
    (s * R) as usize
}

/// A plucked gut string: noise circling in a delay line that loses its highs
/// (Karplus and Strong), with a little wood under it.
pub fn lyre(freq: f32, seconds: f32, force: f32, seed: u32) -> Vec<f32> {
    let mut g = Rng(seed | 1);
    let period = R / freq;
    let n = (period - 0.5) as usize;
    let part = period - 0.5 - n as f32;
    // Softer plucks are duller.
    let soft = 0.25 + 0.6 * force;
    let mut low = 0.0;
    let mut buf: Vec<f32> = (0..n)
        .map(|_| {
            low += (g.noise() - low) * soft;
            low
        })
        .collect();
    // Plucked near one end: a comb removes some overtones.
    let k = (n / 5).max(1);
    buf = (0..n).map(|i| buf[i] - 0.7 * buf[(i + n - k) % n]).collect();
    let (mut a, mut b) = (0.0f32, 0.0f32);
    let total = len(seconds);
    let decay = 0.001f32.powf(1.0 / (freq * (1.6 + 220.0 / freq)));
    (0..total)
        .map(|i| {
            let x = buf[i % n];
            let y = (x * 0.52 + a * 0.48) * decay;
            a = x;
            let out = y * (1.0 - part) + b * part;
            b = y;
            buf[i % n] = out;
            let t = i as f32 / R;
            let body = (TAU * 118.0 * t).sin() * (-t * 45.0).exp() * 0.12;
            let fade = ((total - i) as f32 / 2000.0).min(1.0);
            (x + body) * force * fade
        })
        .collect()
}

/// A reed pipe: odd and even overtones, a breath of noise and a slow vibrato.
pub fn pipe(freq: f32, seconds: f32, force: f32, seed: u32) -> Vec<f32> {
    let mut g = Rng(seed | 1);
    let total = len(seconds);
    let (mut ph, mut air) = (0.0f32, 0.0f32);
    (0..total)
        .map(|i| {
            let t = i as f32 / R;
            let vib = (TAU * 5.1 * t).sin() * 0.006 * ((t - 0.25) * 3.0).clamp(0.0, 1.0);
            // Slides up into the note.
            let bend = -0.03 * (-t * 28.0).exp();
            ph = (ph + freq * (1.0 + vib + bend) / R).fract();
            let env = (t * 22.0).min(1.0) * ((seconds - t) * 14.0).clamp(0.0, 1.0) * (0.86 + 0.14 * (-t * 2.0).exp());
            air += (g.noise() - air) * 0.25;
            let mut v = 0.0;
            for (h, a) in [(1.0, 1.0), (2.0, 0.42), (3.0, 0.5), (4.0, 0.16), (5.0, 0.2), (6.0, 0.06), (7.0, 0.07)] {
                if freq * h < 9000.0 {
                    v += (TAU * ph * h).sin() * a * (0.5 + 0.5 * force).powf(h - 1.0);
                }
            }
            (v * 0.4 + air * 0.10) * env * force
        })
        .collect()
}

/// A low, breathing drone of three slightly mistuned strings.
pub fn drone(freq: f32, seconds: f32) -> Vec<f32> {
    let total = len(seconds);
    (0..total)
        .map(|i| {
            let t = i as f32 / R;
            let env = (t / 2.5).min(1.0) * ((seconds - t) / 2.5).clamp(0.0, 1.0);
            let swell = 0.75 + 0.25 * (TAU * 0.11 * t).sin();
            let mut v = 0.0;
            for (d, a) in [(1.0, 1.0), (1.003, 0.8), (1.4983, 0.45), (2.002, 0.25), (3.0, 0.10)] {
                v += (TAU * freq * d * t).sin() * a;
            }
            v * 0.3 * env * swell
        })
        .collect()
}

/// A frame drum. The middle is deep ("dum"), the rim is bright ("tek").
pub fn drum(deep: bool, force: f32, seed: u32) -> Vec<f32> {
    let mut g = Rng(seed | 1);
    let (f0, f1, fall, long) = if deep { (128.0, 72.0, 9.0, 0.6) } else { (390.0, 310.0, 30.0, 0.18) };
    let (mut ph, mut low) = (0.0f32, 0.0f32);
    (0..len(long))
        .map(|i| {
            let t = i as f32 / R;
            ph += (f1 + (f0 - f1) * (-t * 34.0).exp()) / R;
            low += (g.noise() - low) * if deep { 0.12 } else { 0.55 };
            let skin = (TAU * ph).sin() + 0.35 * (TAU * ph * 1.59).sin() * (-t * 14.0).exp();
            let slap = low * (-t * if deep { 70.0 } else { 48.0 }).exp() * if deep { 0.9 } else { 1.5 };
            (skin * (-t * fall).exp() * if deep { 0.9 } else { 0.35 } + slap) * force * ((long - t) * 40.0).min(1.0)
        })
        .collect()
}

/// Finger cymbals or a sistrum: a cluster of unrelated high tones.
pub fn cymbal(force: f32, long: f32, seed: u32) -> Vec<f32> {
    let mut g = Rng(seed | 1);
    let base = g.range(0.985, 1.015);
    (0..len(long))
        .map(|i| {
            let t = i as f32 / R;
            let mut v = 0.0;
            for (k, f) in [2730.0f32, 4180.0, 5260.0, 6890.0, 8020.0].into_iter().enumerate() {
                v += (TAU * f * base * t).sin() * (-t * (4.0 + k as f32 * 3.0) / long).exp() / (k + 1) as f32;
            }
            v * 0.4 * force * ((long - t) * 30.0).min(1.0)
        })
        .collect()
}

/// A bronze trumpet call, for news and endings.
pub fn horn(freq: f32, seconds: f32, force: f32) -> Vec<f32> {
    let mut ph = 0.0f32;
    (0..len(seconds))
        .map(|i| {
            let t = i as f32 / R;
            ph = (ph + freq * (1.0 - 0.05 * (-t * 30.0).exp() + 0.003 * (TAU * 5.0 * t).sin()) / R).fract();
            let env = (t * 18.0).min(1.0) * ((seconds - t) * 8.0).clamp(0.0, 1.0);
            // The overtones open after the start, as in brass.
            let open = env * (0.55 + 0.45 * (t * 6.0).min(1.0));
            let v: f32 =
                (1..10).map(|h| (TAU * ph * h as f32).sin() * open.powi(h) * 0.9f32.powi(h) / (h as f32).sqrt()).sum();
            v * 0.35 * env * force
        })
        .collect()
}

/// People humming together, far off: several voices, never quite in tune, whose
/// overtones pass through the shape of an open mouth.
pub fn choir(freq: f32, seconds: f32, seed: u32) -> Vec<f32> {
    let mut g = Rng(seed | 1);
    let voices: Vec<(f32, f32, f32)> =
        (0..4).map(|_| (g.range(0.994, 1.006), g.range(0.0, 1.0), g.range(3.8, 5.6))).collect();
    // How much of each overtone the mouth lets through, between "oo" and "ah".
    let near = |f: f32, c: f32, w: f32| 1.0 / (1.0 + ((f - c) / w).powi(2));
    let tones: Vec<(f32, f32, f32)> = (1..9)
        .map(|h| (h as f32, freq * h as f32))
        .filter(|h| h.1 < 4000.0)
        .map(|(h, f)| {
            (h, (near(f, 320.0, 130.0) + 0.02) / h, (near(f, 640.0, 160.0) + 0.3 * near(f, 1080.0, 160.0)) / h)
        })
        .collect();
    let attack = (seconds * 0.35).min(2.8);
    (0..len(seconds))
        .map(|i| {
            let t = i as f32 / R;
            let env = (t / attack).min(1.0) * ((seconds - t) / attack).clamp(0.0, 1.0);
            let open = (t / seconds * std::f32::consts::PI).sin().max(0.0);
            let mut v = 0.0;
            for (tune, ph, rate) in &voices {
                let turn = ph + freq * tune * t + 0.02 * (TAU * rate * t).sin();
                for (h, oo, ah) in &tones {
                    v += (TAU * turn * h).sin() * (oo + (ah - oo) * open * 0.7);
                }
            }
            v * 0.35 * env * env
        })
        .collect()
}
