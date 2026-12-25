//! The beasts that heroes slay. Each faces +x at the origin, where a grown man
//! is 0.6 tall, and is turned and enlarged like everybody else.
use crate::figure;
use crate::soft::Soft;
use crate::trace::{Mat::*, *};
use std::f32::consts::PI;

pub const BEASTS: [&str; 4] = ["lion", "devourer", "litan", "serpent"];
const IVORY: V = rgb(0xE9DFC4);

/// `phase` runs 0..1 over a stride; `None` is asleep.
pub fn beast(s: &mut Scene, kind: &str, dir: usize, phase: Option<f32>) {
    // Nothing that a common man would care to meet.
    let size = match kind {
        "lion" => 2.8,
        "devourer" => 3.1,
        "litan" => 5.4,
        _ => 4.6,
    };
    s.at(dir as f32 * PI / 4.0, [0.5, 0.5, 0.0], size, |s| match (kind, phase) {
        ("lion", _) => lion(s, phase),
        ("devourer", Some(t)) => figure::figure(s, "devourer", t),
        ("devourer", None) => slumped(s),
        ("litan", _) => litan(s, phase),
        _ => serpent(s, phase),
    });
}

fn eye(s: &mut Scene, at: V, glow: V) {
    s.ell(at, [0.0075; 3], Flat(glow));
    s.ell(add(at, [0.005, 0.0, 0.0]), [0.004; 3], Flat(rgb(0x140C08)));
}

/// A lion that somebody has carved, lying with its head up.
pub fn stone_lion(s: &mut Scene) {
    lion_in(s, None, [Rock(rgb(0xE6DAC0)); 2]);
}
fn lion(s: &mut Scene, phase: Option<f32>) {
    lion_in(s, phase, [Hair(rgb(0xB98A4C)), Hair(rgb(0x5E3216))]);
}
fn lion_in(s: &mut Scene, phase: Option<f32>, [coat, mane]: [Mat; 2]) {
    let a = phase.unwrap_or(0.0) * 2.0 * PI;
    let up = if phase.is_some() { 0.235 + 0.008 * (2.0 * a).sin() } else { 0.085 };
    // Deep chest, narrow loins, round haunches.
    s.soft(
        Soft::new(0.05)
            .rod([0.13, -0.012, up], [0.13, 0.012, up], 0.082, 0.082)
            .rod([0.1, 0.0, up + 0.005], [-0.12, 0.0, up + 0.012], 0.07, 0.06)
            .rod([-0.17, -0.022, up], [-0.17, 0.022, up], 0.068, 0.068),
        coat,
    );
    for (i, (x, y)) in [(0.145, 0.052), (0.145, -0.052), (-0.17, 0.05), (-0.17, -0.05)].into_iter().enumerate() {
        let (front, g) = (i < 2, if y > 0.0 { 1.0 } else { -1.0 });
        let leg = match phase {
            Some(_) => {
                let t = a + if i == 0 || i == 3 { 0.0 } else { PI };
                let (swing, lift) = (0.075 * t.sin(), 0.05 * t.cos().max(0.0));
                let knee = [x + swing * 0.5 + if front { -0.012 } else { 0.03 }, y, 0.125 + lift * 0.6];
                let hock = [x + swing * 0.8 + if front { 0.0 } else { -0.028 }, y, 0.055 + lift];
                let paw = [x + swing, y, 0.02 + lift];
                Soft::new(0.02)
                    .rod([x, y, up - 0.01], knee, if front { 0.046 } else { 0.056 }, 0.029)
                    .rod(knee, hock, 0.027, 0.02)
                    .rod(hock, paw, 0.02, 0.021)
                    .rod(paw, add(paw, [0.035, 0.0, -0.002]), 0.022, 0.018)
            }
            None if front => Soft::new(0.02).rod([x, y, 0.07], [x + 0.03, y * 1.3, 0.03], 0.045, 0.026).rod(
                [x + 0.03, y * 1.3, 0.03],
                [x + 0.19, y * 1.1, 0.02],
                0.026,
                0.021,
            ),
            None => Soft::new(0.02).rod([x, y, 0.07], [x + 0.08, y + 0.035 * g, 0.045], 0.058, 0.035).rod(
                [x + 0.03, y + 0.045 * g, 0.022],
                [x + 0.14, y + 0.045 * g, 0.02],
                0.024,
                0.02,
            ),
        };
        s.soft(leg, coat);
    }
    // The head hangs low between the shoulders on the prowl.
    let (hx, hz) = if phase.is_some() { (0.285, up + 0.065) } else { (0.265, 0.085) };
    let at = |x: f32, y: f32, z: f32| [hx + x, y, hz + z];
    s.soft(
        Soft::new(0.04)
            .rod(at(-0.03, 0.0, 0.005), [0.13, 0.0, up + 0.03], 0.082, 0.088)
            .rod(at(-0.055, 0.0, -0.05), [0.16, 0.0, up - 0.045], 0.055, 0.05)
            .folded(0.016, 13.0, 9.0),
        mane,
    );
    s.soft(
        Soft::new(0.014)
            .rod(at(0.0, 0.0, 0.01), at(0.02, 0.0, 0.0), 0.052, 0.047)
            .rod(at(0.03, 0.0, -0.008), at(0.078, 0.0, -0.018), 0.036, 0.027)
            .rod(at(0.02, 0.0, 0.027), at(0.07, 0.0, 0.003), 0.017, 0.015)
            .rod(at(0.035, 0.0, -0.032), at(0.07, 0.0, -0.036), 0.024, 0.018),
        coat,
    );
    s.ell(at(0.1, 0.0, -0.006), [0.012, 0.016, 0.01], Clay(rgb(0x3A2018)));
    for g in [-1.0, 1.0] {
        s.ell(at(-0.012, g * 0.045, 0.045), [0.012, 0.018, 0.02], coat);
        s.ell(at(0.088, g * 0.012, -0.022), [0.018, 0.014, 0.012], Hair(rgb(0xD9BE8C)));
        if phase.is_some() {
            eye(s, at(0.05, g * 0.023, 0.017), rgb(0xE8B93A));
        } else {
            s.cap(at(0.046, g * 0.02, 0.018), at(0.056, g * 0.026, 0.013), 0.004, Clay(rgb(0x3A2018)));
        }
    }
    let wag = if phase.is_some() { 0.05 * a.sin() } else { 0.1 };
    let tip = if phase.is_some() { [-0.44, wag, up - 0.06] } else { [-0.32, 0.15, 0.025] };
    let bend = if phase.is_some() { [-0.33, wag * 0.4, up - 0.1] } else { [-0.32, 0.05, 0.03] };
    s.cap([-0.22, 0.0, up + 0.02], bend, 0.014, coat);
    s.cap(bend, tip, 0.012, coat);
    s.ell(tip, [0.034, 0.022, 0.024], mane);
}

/// Horns of a bull, for the headgear of a figure whose head is at `hz`.
pub fn horns(s: &mut Scene, hz: f32) {
    for g in [-1.0f32, 1.0] {
        let p = [[0.0, 0.03, 0.045], [0.005, 0.075, 0.06], [0.022, 0.1, 0.1], [0.04, 0.09, 0.15]];
        let at = |i: usize| [p[i][0], g * p[i][1], hz + p[i][2]];
        s.soft(
            Soft::new(0.01).rod(at(0), at(1), 0.021, 0.018).rod(at(1), at(2), 0.018, 0.012).rod(
                at(2),
                at(3),
                0.012,
                0.003,
            ),
            Clay(IVORY),
        );
        s.ell([-0.01, g * 0.066, hz + 0.012], [0.012, 0.032, 0.016], Hair(rgb(0x3A2418)));
    }
}

/// The Devourer after a meal: on its side, with its knees drawn up.
fn slumped(s: &mut Scene) {
    let (skin, hair) = (Skin(rgb(0x7A4A38)), Hair(rgb(0x2A1C14)));
    s.soft(
        Soft::new(0.04)
            .rod([0.12, 0.0, 0.062], [-0.02, 0.0, 0.07], 0.06, 0.062)
            .rod([-0.02, 0.0, 0.07], [-0.1, 0.0, 0.06], 0.06, 0.056)
            .rod([0.13, 0.03, 0.09], [0.1, 0.15, 0.03], 0.028, 0.022)
            .rod([0.1, 0.15, 0.03], [0.2, 0.14, 0.022], 0.02, 0.016),
        skin,
    );
    s.soft(
        Soft::new(0.03)
            .rod([-0.08, 0.0, 0.062], [-0.08, 0.14, 0.055], 0.056, 0.036)
            .rod([-0.08, 0.02, 0.05], [-0.13, 0.12, 0.03], 0.05, 0.03)
            .folded(0.008, 7.0, 9.0),
        Hair(rgb(0x5E4026)),
    );
    s.soft(
        Soft::new(0.02).rod([-0.08, 0.14, 0.05], [-0.22, 0.13, 0.03], 0.03, 0.018).rod(
            [-0.22, 0.13, 0.03],
            [-0.25, 0.17, 0.02],
            0.018,
            0.014,
        ),
        skin,
    );
    s.soft(Soft::new(0.02).rod([0.21, 0.0, 0.055], [0.235, 0.02, 0.05], 0.044, 0.038), skin);
    s.soft(
        Soft::new(0.02)
            .rod([0.22, -0.018, 0.07], [0.2, -0.02, 0.05], 0.044, 0.044)
            .rod([0.225, 0.045, 0.04], [0.19, 0.1, 0.025], 0.03, 0.018)
            .folded(0.005, 15.0, 9.0),
        hair,
    );
    for (y, z) in [(-0.03, 0.03), (0.0, 0.1)] {
        s.soft(
            Soft::new(0.01).rod([0.25, y, z], [0.31, y - 0.01, z + 0.02], 0.018, 0.013).rod(
                [0.31, y - 0.01, z + 0.02],
                [0.34, y + 0.03, z + 0.035],
                0.013,
                0.003,
            ),
            Clay(IVORY),
        );
    }
}

/// A chain of rods through points, each with its own thickness.
fn tube(p: &[(V, f32)], melt: f32) -> Soft {
    p.windows(2).fold(Soft::new(melt), |f, w| f.rod(w[0].0, w[1].0, w[0].1, w[1].1))
}
/// A snake's head at the end of a neck that points along `d`.
fn head(s: &mut Scene, at: V, d: V, k: f32, scales: Mat, awake: bool) {
    let d = norm(d);
    let side = norm(cross([0.0, 0.0, 1.0], d));
    let up = cross(d, side);
    let p = |x: f32, y: f32, z: f32| add(at, add(mul(d, x * k), add(mul(side, y * k), mul(up, z * k))));
    s.soft(
        Soft::new(0.012 * k)
            .rod(p(0.0, 0.0, 0.0), p(0.03, 0.0, 0.004), 0.034 * k, 0.038 * k)
            .rod(p(0.03, 0.0, 0.006), p(0.095, 0.0, 0.0), 0.034 * k, 0.018 * k)
            .rod(p(0.03, -0.02, 0.018), p(0.06, -0.018, 0.014), 0.014 * k, 0.01 * k)
            .rod(p(0.03, 0.02, 0.018), p(0.06, 0.018, 0.014), 0.014 * k, 0.01 * k),
        scales,
    );
    if awake {
        s.soft(Soft::new(0.01 * k).rod(p(0.02, 0.0, -0.028), p(0.08, 0.0, -0.045), 0.022 * k, 0.012 * k), scales);
        s.cap(p(0.03, 0.0, -0.016), p(0.085, 0.0, -0.022), 0.014 * k, Flat(rgb(0x8E2A22)));
        for g in [-1.0, 1.0] {
            s.cap(p(0.088, g * 0.01, -0.01), p(0.09, g * 0.01, -0.036), 0.004 * k, Clay(IVORY));
            s.ell(p(0.055, g * 0.026, 0.016), [0.008 * k; 3], Flat(rgb(0xF0C030)));
        }
    }
}

fn litan(s: &mut Scene, phase: Option<f32>) {
    let back = Scales(rgb(0x3F8E92));
    let a = phase.unwrap_or(0.0) * 2.0 * PI;
    let awake = phase.is_some();
    let sway = |i: f32| 0.05 * (a - i * 0.9).sin() * awake as i32 as f32;
    // A body as thick as a ship's keel, and a tail that beats the sand.
    let body: Vec<(V, f32)> = (0..12)
        .map(|i| {
            let t = i as f32 / 11.0;
            let curl = if awake { 0.07 * (t * 6.5).sin() * t } else { 0.24 * (t * 4.4).sin() * t };
            let x = if awake { 0.12 - t * 0.74 } else { 0.1 - 0.3 * (t * 2.6).sin() };
            let r = 0.07 * (1.0 - t).powf(0.55) + 0.012;
            // Awake it moves in humps, as sea serpents do.
            let hump = if awake { 0.13 * (t * 3.0 * PI - 0.6).sin().max(0.0) * (1.15 - t) } else { 0.0 };
            ([x, curl + sway(i as f32), r * 0.85 + hump], r)
        })
        .collect();
    let fin = Clay(rgb(0xC9583A));
    s.soft(tube(&body, 0.02), back);
    for w in body.windows(2).skip(1) {
        for t in [0.0, 0.5] {
            let (p, r) = (mix(w[0].0, w[1].0, t), w[0].1 + (w[1].1 - w[0].1) * t);
            s.cone(p[0], p[1], p[2] + r * 0.8, p[2] + r * 0.9 + 0.035, 0.017, 0.002, fin);
        }
    }
    let tail = body[11].0;
    for g in [-1.0, 1.0] {
        s.cap(tail, add(tail, [-0.06, g * 0.05, 0.02]), 0.009, fin);
    }
    for i in 0..7 {
        let g = i as f32 - 3.0;
        let tall = 0.42 - 0.035 * g.abs() - if i % 2 == 0 { 0.0 } else { 0.05 };
        let w = 0.018 * (a + i as f32 * 1.7).sin();
        let root = [0.13, g * 0.018, 0.09];
        let points = if awake {
            vec![
                (root, 0.036),
                ([0.11, g * 0.05, 0.12 + tall * 0.4], 0.027),
                ([0.12 + w, g * 0.075 + w, 0.1 + tall * 0.8], 0.022),
                ([0.19 + w, g * 0.085 + w, 0.1 + tall], 0.021),
            ]
        } else {
            let far = 0.3 - 0.02 * g.abs();
            vec![(root, 0.036), ([0.2, g * 0.055, 0.07], 0.027), ([far, g * 0.085, 0.03], 0.023)]
        };
        let n = points.len();
        let end = points[n - 1].0;
        let d = if awake { [1.0, g * 0.12, -0.25] } else { [1.0, g * 0.2, 0.0] };
        s.soft(tube(&points, 0.012), back);
        head(s, end, d, 1.05, back, awake);
        for (x, z) in [(0.01, 0.065), (-0.03, 0.055)] {
            s.cap(add(end, [x, 0.0, 0.025]), add(end, [x - 0.03, 0.0, z]), 0.007, fin);
        }
    }
}

fn serpent(s: &mut Scene, phase: Option<f32>) {
    let (back, gold) = (Scales(rgb(0x7FA044)), Metal(rgb(0xD9A83C)));
    let Some(t) = phase else {
        // Three turns of a coil, with the head on top.
        let coil: Vec<(V, f32)> = (0..34)
            .map(|i| {
                let t = i as f32 / 33.0;
                let (a, r) = (t * 5.6 * PI, 0.2 - 0.14 * t);
                ([r * a.cos(), r * a.sin(), 0.045 + 0.13 * t], 0.03 + 0.024 * (t * PI).sin())
            })
            .collect();
        for from in (0..33).step_by(6) {
            s.soft(tube(&coil[from..(from + 7).min(34)], 0.004), back);
        }
        for (p, r) in coil.iter().skip(2) {
            s.cone(p[0], p[1], p[2] + r * 0.8, p[2] + r * 1.4, 0.013, 0.002, gold);
        }
        head(s, coil[33].0, [1.0, 0.25, -0.25], 1.0, back, false);
        return;
    };
    let a = t * 2.0 * PI;
    let path = |i: usize| -> (V, f32) {
        let u = i as f32 / 22.0;
        // From the tail to a neck that stands up like a mast.
        let rise = ((u - 0.72) / 0.28).max(0.0);
        let x = -0.5 + 0.72 * u.min(0.86) + 0.1 * rise;
        let y = 0.1 * (u * 11.0 - a).sin() * (1.0 - rise).max(0.15);
        ([x, y, 0.05 + 0.33 * rise.powf(1.25)], 0.012 + 0.046 * (u * 1.7).min(1.0) - 0.016 * rise)
    };
    let body: Vec<(V, f32)> = (0..23).map(path).collect();
    for (n, i) in (0..22).step_by(3).enumerate() {
        s.soft(tube(&body[i..(i + 4).min(23)], 0.004), if n % 2 == 0 { back } else { Scales(rgb(0x9DB256)) });
    }
    for (p, r) in body.iter().skip(4).step_by(2) {
        s.cone(p[0], p[1], p[2] + r * 0.8, p[2] + r * 1.6, 0.014, 0.002, gold);
    }
    let end = body[22].0;
    head(s, end, [1.0, 0.0, -0.15], 1.35, back, true);
    // The crest that the poets speak of.
    for i in 0..5 {
        let t = i as f32 / 4.0;
        s.cap(add(end, [0.03 - t * 0.06, 0.0, 0.035]), add(end, [-0.01 - t * 0.09, 0.0, 0.12 - t * 0.04]), 0.009, gold);
    }
}
