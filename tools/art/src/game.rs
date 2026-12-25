//! Wild animals: gazelle, deer and boar. Each faces +x at the origin and is
//! turned and enlarged like everybody else.
use crate::soft::Soft;
use crate::trace::{Mat::*, *};
use std::f32::consts::PI;

pub const GAME: [&str; 3] = ["gazelle", "deer", "boar"];

#[derive(Clone, Copy, PartialEq)]
pub enum Gait {
    /// These two with a phase of 0..1 over a stride.
    Walk(f32),
    Run(f32),
    /// The head is down, and up again in the second picture.
    Graze(bool),
    Fallen,
}

struct Shape {
    coat: V,
    belly: V,
    /// Height of the back, half the length of the trunk, and its girth.
    up: f32,
    long: f32,
    girth: f32,
    /// How thick a leg is, and how far the neck rises over the back.
    leg: f32,
    neck: f32,
    size: f32,
}
fn shape(kind: &str) -> Shape {
    let s = |coat, belly, up, long, girth, leg, neck, size| Shape { coat, belly, up, long, girth, leg, neck, size };
    match kind {
        "gazelle" => s(rgb(0xB08A5E), rgb(0xF2E8D4), 0.27, 0.12, 0.056, 0.016, 0.17, 1.35),
        "deer" => s(rgb(0x8E6040), rgb(0xE9D8BC), 0.31, 0.15, 0.07, 0.02, 0.19, 1.4),
        _ => s(rgb(0x5A4636), rgb(0x4A392D), 0.2, 0.15, 0.092, 0.024, 0.0, 1.35),
    }
}

pub fn animal(s: &mut Scene, kind: &str, dir: usize, gait: Gait) {
    let q = shape(kind);
    s.at(dir as f32 * PI / 4.0, [0.5, 0.5, 0.0], q.size, |s| {
        if gait == Gait::Fallen { fallen(s, kind, &q) } else { standing(s, kind, &q, gait) }
    });
}

/// Rods from hip or shoulder to hoof.
fn leg(top: V, foot: V, bend: f32, k: f32) -> Soft {
    let mid = |t: f32, off: f32| {
        let p = mix(top, foot, t);
        [p[0] + off, p[1], p[2]]
    };
    let (knee, hock) = (mid(0.42, bend * 0.4), mid(0.68, bend));
    Soft::new(0.012).rod(top, knee, k * 2.1, k * 1.15).rod(knee, hock, k * 1.1, k * 0.8).rod(
        hock,
        foot,
        k * 0.75,
        k * 0.8,
    )
}

fn standing(s: &mut Scene, kind: &str, q: &Shape, gait: Gait) {
    let boar = kind == "boar";
    let (coat, belly) = (Hair(q.coat), Hair(q.belly));
    let run = matches!(gait, Gait::Run(_));
    let a = match gait {
        Gait::Walk(t) | Gait::Run(t) => t * 2.0 * PI,
        _ => 0.0,
    };
    // At a gallop the whole animal leaves the ground once in a stride.
    let hop = if run { 0.05 * (0.5 + 0.5 * a.cos()) } else { 0.004 * (2.0 * a).sin() };
    let up = q.up + hop;
    let (pitch, l, g) = (if run { 0.03 * a.sin() } else { 0.0 }, q.long, q.girth);
    s.soft(
        Soft::new(0.03).rod([l, 0.0, up - 0.012 + pitch], [-l * 0.2, 0.0, up - 0.004], g, g * 0.9).rod(
            [-l * 0.2, 0.0, up - 0.004],
            [-l, 0.0, up - pitch],
            g * 0.88,
            g * 0.95,
        ),
        coat,
    );
    s.soft(Soft::new(0.03).rod([l * 0.7, 0.0, up - g * 0.5], [-l * 0.6, 0.0, up - g * 0.42], g * 0.62, g * 0.6), belly);
    for (i, (x, y)) in [(l, 0.55), (l, -0.55), (-l, 0.55), (-l, -0.55)].into_iter().enumerate() {
        let front = i < 2;
        let (reach, lift) = match gait {
            Gait::Run(_) => {
                // Fore legs together, hind legs together, half a stride apart.
                let t = a + if front { 0.0 } else { PI } + if i % 2 == 0 { 0.0 } else { 0.5 };
                (0.15 * t.sin(), 0.07 * t.cos().max(0.0) + hop)
            }
            Gait::Walk(_) => {
                let t = a + if i == 0 || i == 3 { 0.0 } else { PI };
                (0.055 * t.sin(), 0.03 * t.cos().max(0.0))
            }
            _ => (if i == 1 { 0.025 } else { 0.0 }, 0.0),
        };
        let bend = if front { 0.012 } else { -0.03 };
        let (y, z) = (y * g, if front { up + pitch } else { up - pitch });
        s.soft(leg([x, y, z - g * 0.35], [x + reach, y, 0.018 + lift], bend, q.leg), coat);
        s.ell([x + reach + 0.004, y, 0.012 + lift], [q.leg * 1.0, q.leg * 0.85, 0.013], Clay(rgb(0x2A1E16)));
    }
    let down = gait == Gait::Graze(true);
    if boar {
        let (hx, hz) = if down { (l + 0.12, 0.085) } else { (l + 0.12, up - 0.012 + pitch) };
        s.soft(
            Soft::new(0.03)
                .rod([l * 0.8, 0.0, up + 0.005], [hx - 0.02, 0.0, hz + 0.01], g * 0.95, 0.06)
                .rod([hx - 0.02, 0.0, hz + 0.01], [hx + 0.055, 0.0, hz - 0.02], 0.056, 0.032)
                .rod([hx + 0.055, 0.0, hz - 0.02], [hx + 0.105, 0.0, hz - 0.03], 0.03, 0.024),
            coat,
        );
        s.ell([hx + 0.125, 0.0, hz - 0.032], [0.008, 0.021, 0.019], Clay(rgb(0x8A6456)));
        for y in [-1.0f32, 1.0] {
            s.ell([hx - 0.03, y * 0.038, hz + 0.06], [0.014, 0.012, 0.026], coat);
            s.ell([hx + 0.028, y * 0.033, hz + 0.012], [0.006; 3], Flat(rgb(0x120C08)));
            s.cap([hx + 0.08, y * 0.024, hz - 0.036], [hx + 0.092, y * 0.034, hz + 0.002], 0.006, Clay(rgb(0xF0E8D0)));
        }
        // Bristles along the back.
        for i in 0..11 {
            let x = l + 0.06 - 0.03 * i as f32;
            let z = up + g * 0.86 + if i < 5 { 0.006 } else { -0.004 };
            s.cone(x, 0.0, z, z + 0.034 - 0.0018 * i as f32, 0.013, 0.003, Hair(rgb(0x2E221A)));
        }
        s.cap([-l - g * 0.8, 0.0, up + 0.01], [-l - g - 0.03, 0.015, up - 0.05], 0.007, coat);
        return;
    }
    // Neck and head: down to the grass, or up on the watch.
    let base = [l * 0.92, 0.0, up + g * 0.25 + pitch];
    let nape = match gait {
        Gait::Graze(true) => [l + 0.13, 0.0, 0.1],
        Gait::Run(_) => [l + 0.12, 0.0, up + q.neck * 0.8 + pitch],
        _ => [l + 0.075, 0.0, up + q.neck],
    };
    let nose = if down { [nape[0] + 0.05, 0.0, nape[2] - 0.075] } else { [nape[0] + 0.095, 0.0, nape[2] - 0.03] };
    let k = q.girth / 0.056;
    s.soft(
        Soft::new(0.02).rod(base, mix(base, nape, 0.55), 0.036 * k, 0.025 * k).rod(
            mix(base, nape, 0.55),
            nape,
            0.025 * k,
            0.024 * k,
        ),
        coat,
    );
    s.soft(
        Soft::new(0.012).rod(nape, mix(nape, nose, 0.45), 0.027 * k, 0.022 * k).rod(
            mix(nape, nose, 0.45),
            nose,
            0.021 * k,
            0.012 * k,
        ),
        coat,
    );
    s.ell(nose, [0.012 * k, 0.012 * k, 0.01 * k], Clay(rgb(0x2A1C14)));
    let along = norm(sub(nose, nape));
    let over = [-along[2], 0.0, along[0]];
    let at = |x: f32, y: f32, z: f32| add(nape, [along[0] * x + over[0] * z, y, along[2] * x + over[2] * z]);
    for y in [-1.0f32, 1.0] {
        s.ell(at(0.028, y * 0.02 * k, 0.008), [0.006; 3], Flat(rgb(0x120C08)));
        s.cap(at(-0.012, y * 0.024, 0.014), at(-0.03, y * 0.06, 0.03), 0.01 * k, coat);
        let horn = Clay(rgb(if kind == "deer" { 0xB89A70 } else { 0x3A2C22 }));
        if kind == "deer" {
            let (r0, r1, r2) = (at(0.0, y * 0.014, 0.024), at(-0.035, y * 0.06, 0.09), at(-0.02, y * 0.085, 0.17));
            s.cap(r0, r1, 0.0085, horn);
            s.cap(r1, r2, 0.008, horn);
            s.cap(at(-0.018, y * 0.035, 0.055), at(0.03, y * 0.05, 0.085), 0.0065, horn);
            // The palm of a fallow deer's antler, with its points.
            for (x, z) in [(0.01, 0.2), (-0.03, 0.215), (-0.065, 0.195)] {
                s.cap(r2, at(x, y * 0.095, z), 0.009, horn);
            }
        } else {
            let (r0, r1, r2) = (at(0.0, y * 0.011, 0.024), at(-0.03, y * 0.03, 0.08), at(-0.015, y * 0.034, 0.135));
            s.cap(r0, r1, 0.008, horn);
            s.cap(r1, r2, 0.006, horn);
        }
    }
    // A dark band along the flank for the gazelle, spots for the deer.
    for y in [-1.0f32, 1.0] {
        if kind == "gazelle" {
            s.cap(
                [l * 0.75, y * g * 0.83, up - g * 0.32],
                [-l * 0.7, y * g * 0.77, up - g * 0.26],
                0.013,
                Hair(rgb(0x5E3A20)),
            );
        } else {
            for i in 0..9 {
                let (x, z) = (l * 0.8 - 0.034 * i as f32, up + g * [0.25, 0.55, 0.02][i % 3]);
                let side = (g * g - (z - up) * (z - up)).max(0.0).sqrt() * 0.93;
                s.ell([x, y * side, z], [0.0095, 0.006, 0.0095], Hair(rgb(0xF0E2C8)));
            }
        }
    }
    let flag = if run { 0.05 } else { -0.02 };
    s.ell([-l - g * 0.85, 0.0, up - 0.02], [0.012, 0.03, 0.04], belly);
    s.cap([-l - g * 0.8, 0.0, up + 0.025], [-l - g - 0.02, 0.0, up + flag], 0.011, Hair(rgb(0xF6EEDD)));
}

/// On its side, with its legs stretched out.
fn fallen(s: &mut Scene, kind: &str, q: &Shape) {
    let (coat, belly, l, g) = (Hair(q.coat), Hair(q.belly), q.long, q.girth);
    s.soft(Soft::new(0.03).rod([l, 0.0, g * 0.9], [-l, 0.0, g * 0.9], g * 0.95, g), coat);
    s.soft(Soft::new(0.03).rod([l * 0.7, g * 0.6, g * 0.75], [-l * 0.6, g * 0.6, g * 0.7], g * 0.6, g * 0.6), belly);
    for (i, x) in [l, l * 0.8, -l, -l * 0.8].into_iter().enumerate() {
        let far = if i % 2 == 0 { 0.02 } else { 0.05 };
        let out = q.up * 0.95;
        s.soft(leg([x, g * 0.5, g * 0.8], [x + far - 0.03, g * 0.5 + out, 0.02], 0.02, q.leg), coat);
    }
    if kind == "boar" {
        s.soft(Soft::new(0.03).rod([l, 0.0, g * 0.9], [l + 0.12, 0.03, 0.05], g * 0.8, 0.045), coat);
        s.soft(Soft::new(0.02).rod([l + 0.12, 0.03, 0.05], [l + 0.2, 0.05, 0.035], 0.04, 0.025), coat);
        return;
    }
    let nape = [l + 0.13, -0.05, 0.03];
    s.soft(Soft::new(0.02).rod([l, 0.0, g * 0.9], nape, 0.036, 0.026), coat);
    s.soft(Soft::new(0.012).rod(nape, [l + 0.2, 0.0, 0.022], 0.026, 0.014), coat);
    let horn = Clay(rgb(if kind == "deer" { 0xB89A70 } else { 0x3A2C22 }));
    for z in [0.02, 0.07] {
        s.cap([l + 0.12, -0.06, 0.035], [l + 0.12, -0.17, z], 0.008, horn);
    }
}

/// Across a hunter's shoulders, with the feet hanging down in front.
pub fn carcass(s: &mut Scene, z: f32) {
    let (coat, belly) = (Hair(rgb(0xB08A5E)), Hair(rgb(0xF2E8D4)));
    s.soft(
        Soft::new(0.03).rod([-0.045, -0.13, z - 0.01], [-0.05, 0.0, z + 0.03], 0.045, 0.05).rod(
            [-0.05, 0.0, z + 0.03],
            [-0.045, 0.13, z - 0.01],
            0.05,
            0.046,
        ),
        coat,
    );
    s.soft(Soft::new(0.02).rod([-0.015, -0.1, z - 0.02], [-0.015, 0.1, z - 0.02], 0.028, 0.028), belly);
    for y in [-1.0f32, 1.0] {
        for d in [0.0, 0.028] {
            s.cap([-0.03, y * (0.14 - d), z - 0.02], [0.075, y * (0.085 - d * 0.6), z - 0.13], 0.0115, coat);
        }
    }
    s.soft(Soft::new(0.02).rod([-0.05, 0.14, z], [-0.05, 0.19, z - 0.09], 0.025, 0.022), coat);
    s.soft(Soft::new(0.01).rod([-0.05, 0.19, z - 0.09], [-0.02, 0.2, z - 0.15], 0.024, 0.013), coat);
}
