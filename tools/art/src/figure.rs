//! People: bodies with joints and flesh, in cloth that hangs from them.
//! Everyone faces +x at the origin, in a space where a grown man is 0.6 tall.
use crate::models::*;
use crate::soft::Soft;
use crate::trace::{Mat::*, *};
use std::f32::consts::PI;
mod gear;
use gear::*;

pub const HAIR: V = rgb(0x2A1C14);
/// How a man wears his beard. Each trade and people has its own way.
#[derive(Clone, Copy, PartialEq)]
enum Beard {
    Shaven,
    Stubble,
    Lip,
    Chin,
    Round,
    Pointed,
    Curled,
}
fn beard(kind: &str) -> Beard {
    match kind {
        "assyrian" | "tax_clerk" | "host" | "kadmos" | "devourer" => Beard::Curled,
        "buyer" | "scribe" | "spearman" | "settler" | "libyan" => Beard::Chin,
        "healer" | "mason" | "helmsman" | "homeless" | "woodcutter" | "raider" | "iolaos" | "hunter"
        | "hunter_draws" | "hunter_laden" | "merchant" => Beard::Round,
        "greek" | "persian" | "watchman" | "sailor2" => Beard::Pointed,
        "cart" | "porter" | "fisher" | "thief" | "emigrant" => Beard::Stubble,
        "archer" | "sailor" => Beard::Lip,
        _ => Beard::Shaven,
    }
}

/// Standing at work, rather than caught in a stride.
pub const STILL: f32 = -1.0;

#[derive(Clone, Copy, PartialEq)]
enum Dress {
    /// To the knee, with short sleeves.
    Tunic,
    /// A cloth round the hips; chest and arms bare.
    Kilt,
    /// A woman's long dress, with a veil over the hair.
    Gown,
    /// A long robe with a shawl thrown over one shoulder.
    Mantle,
}
use Dress::*;

struct Kit {
    robe: V,
    trim: V,
    /// Height of the hem.
    hem: f32,
    dress: Dress,
    cap: Option<V>,
}

fn kit(kind: &str) -> Kit {
    let k = |robe, trim, hem, dress, cap| Kit { robe, trim, hem, dress, cap };
    match kind {
        "settler" | "homeless" => k(rgb(0xB99B6B), rgb(0x8B5E3C), 0.2, Tunic, None),
        "citizen" => k(rgb(0xD8894A), WHITE, 0.04, Gown, None),
        "matron" => k(rgb(0x8A9A5B), OCHRE, 0.04, Gown, None),
        "jar_woman" => k(rgb(0xC9B48A), RED, 0.05, Gown, None),
        "basket_woman" => k(rgb(0xB5657A), WHITE, 0.05, Gown, None),
        "basket_boy" => k(rgb(0xD8C7A0), BLUE, 0.22, Kilt, None),
        "dancer" => k(rgb(0xD9A03C), PURPLE, 0.09, Gown, None),
        "drummer" => k(rgb(0x4C9A78), OCHRE, 0.2, Tunic, None),
        "wrestler" => k(RED, WHITE, 0.25, Kilt, None),
        "runner" => k(BLUE, WHITE, 0.25, Kilt, None),
        "pupil" => k(rgb(0x6FA0C4), WHITE, 0.16, Tunic, None),
        "flutist" => k(rgb(0xA0567E), GOLD, 0.05, Gown, None),
        "acolyte" => k(WHITE, RED, 0.12, Tunic, None),
        "townsman" => k(rgb(0x5B7FA6), OCHRE, 0.12, Tunic, None),
        "emigrant" => k(rgb(0x8E7E66), rgb(0x5E4A38), 0.2, Tunic, None),
        "water_carrier" => k(rgb(0x4F8FB0), WHITE, 0.05, Gown, None),
        "priest" => k(WHITE, PURPLE, 0.03, Gown, Some(GOLD)),
        "healer" => k(rgb(0x4C9A78), WHITE, 0.08, Mantle, Some(WHITE)),
        "musician" => k(OCHRE, PURPLE, 0.17, Tunic, None),
        "watchman" => k(RED, rgb(0x7A4A22), 0.21, Tunic, Some(rgb(0xC08A3A))),
        "mason" => k(rgb(0xC9A872), rgb(0x6E4A2C), 0.22, Kilt, None),
        "tax_clerk" => k(BLUE, WHITE, 0.05, Mantle, Some(RED)),
        "merchant" => k(rgb(0x7A2A5E), GOLD, 0.04, Mantle, Some(GOLD)),
        "seller" => k(TERRA, OCHRE, 0.05, Gown, None),
        "buyer" => k(rgb(0x9B6A3C), OCHRE, 0.2, Tunic, Some(RED)),
        "cart" => k(rgb(0xD8C7A0), RED, 0.22, Kilt, None),
        "porter" => k(rgb(0x7B8C5A), WHITE, 0.22, Kilt, None),
        "scribe" => k(WHITE, BLUE, 0.04, Mantle, Some(BLUE)),
        "athlete" => k(rgb(0xE6DCC4), RED, 0.24, Kilt, None),
        "host" => k(PURPLE, GOLD, 0.05, Mantle, Some(OCHRE)),
        "woodcutter" => k(rgb(0x7E8A4A), rgb(0x5E3C24), 0.21, Kilt, None),
        "hunter" | "hunter_draws" | "hunter_laden" => k(rgb(0x8A6A3E), rgb(0x4A3422), 0.2, Tunic, Some(rgb(0x6A4A2C))),
        "spearman" => k(WHITE, PURPLE, 0.2, Tunic, Some(rgb(0xB87A34))),
        "archer" => k(OCHRE, BLUE, 0.2, Tunic, Some(WHITE)),
        "egyptian" => k(WHITE, BLUE, 0.2, Kilt, None),
        "assyrian" => k(rgb(0x8E959C), RED, 0.14, Tunic, None),
        "greek" => k(rgb(0xB9853E), WHITE, 0.2, Tunic, None),
        "libyan" => k(rgb(0xD9B87C), rgb(0x9A4A2A), 0.13, Mantle, None),
        "philistine" => k(rgb(0xB65A34), rgb(0xE8D8B0), 0.2, Kilt, None),
        "persian" => k(rgb(0xD9A03C), rgb(0x4A6FA5), 0.06, Mantle, None),
        "roman" => k(rgb(0xA83A2C), rgb(0xE8D8B0), 0.2, Tunic, None),
        "helmsman" => k(BLUE, OCHRE, 0.12, Tunic, Some(RED)),
        "sailor" => k(rgb(0xD8C7A0), RED, 0.22, Tunic, None),
        "sailor2" => k(rgb(0x5F93AE), rgb(0xE8D8B0), 0.22, Kilt, Some(rgb(0xE8D8B0))),
        "fisher" => k(rgb(0x7B8C5A), rgb(0x5E4A38), 0.22, Kilt, Some(STRAW)),
        "raider" => k(rgb(0x7A3226), rgb(0x2E2620), 0.19, Tunic, Some(rgb(0x3A322C))),
        "aqhat" => k(rgb(0x3F7A56), GOLD, 0.2, Kilt, None),
        "pughat" => k(rgb(0xA8283C), GOLD, 0.045, Gown, None),
        "iolaos" => k(rgb(0xE6DCC4), rgb(0xB5402C), 0.2, Tunic, None),
        "kadmos" => k(PURPLE, GOLD, 0.06, Mantle, Some(GOLD)),
        "devourer" => k(rgb(0x5E4026), rgb(0x3A2418), 0.2, Kilt, None),
        _ => k(rgb(0x4A4038), rgb(0x2E2620), 0.2, Tunic, Some(rgb(0x3A322C))),
    }
}

/// One person, walking. `phase` runs 0..1 over a stride of two steps.
pub fn person(s: &mut Scene, kind: &str, dir: usize, phase: f32) {
    let tall = match kind {
        "pupil" | "acolyte" | "basket_boy" => 0.94,
        // Heroes stand a head above the crowd.
        "aqhat" | "pughat" | "iolaos" | "kadmos" => 1.3,
        _ => 1.12,
    };
    s.at(dir as f32 * PI / 4.0, [0.5, 0.5, 0.0], tall, |s| figure(s, kind, phase));
}

/// Where the joints are at one moment. `[0]` is the side at -y, `[1]` at +y.
struct Pose {
    hip: f32,
    knee: [V; 2],
    ankle: [V; 2],
    /// How far each foot points down.
    tilt: [f32; 2],
    shoulder: [V; 2],
    swing: f32,
}
const THIGH: f32 = 0.135;
const SHIN: f32 = 0.13;
const WIDE: f32 = 0.027;

impl Pose {
    fn new(phase: f32, long: bool) -> Pose {
        let (mut knee, mut ankle, mut tilt) = ([[0.0; 3]; 2], [[0.0; 3]; 2], [0.0; 2]);
        let swing = if phase < 0.0 { 0.0 } else { (phase * 2.0 * PI).sin() };
        for (i, g) in [1.0f32, -1.0].into_iter().enumerate() {
            let y = if i == 0 { -WIDE } else { WIDE };
            let (lift, bend) = if phase < 0.0 {
                // Weight on one leg, the other eased forward.
                if i == 0 { (0.02, 0.03) } else { (0.2, 0.26) }
            } else {
                let a = phase * 2.0 * PI + if i == 0 { 0.0 } else { PI };
                // The knee folds while the leg swings through, and gives a little at the heel.
                let far = if long { 0.34 } else { 0.46 };
                (far * swing * g + 0.05, 0.1 + 0.8 * a.cos().max(0.0).powf(1.4))
            };
            let y2 = y * if phase < 0.0 { 1.35 } else { 0.9 };
            knee[i] = [THIGH * lift.sin(), y, -THIGH * lift.cos()];
            let low = lift - bend;
            ankle[i] = [knee[i][0] + SHIN * low.sin(), y2, knee[i][2] - SHIN * low.cos()];
            tilt[i] = (-low * 0.8).clamp(-0.35, 0.7);
        }
        // The lower foot stands on the ground, so the body rises and falls by itself.
        let hip = 0.024 - ankle[0][2].min(ankle[1][2]);
        for p in knee.iter_mut().chain(&mut ankle) {
            p[2] += hip;
        }
        let top = hip + 0.18;
        let turn = swing * 0.02;
        let shoulder = [[0.004 - turn, -0.0515, top], [0.004 + turn, 0.0515, top]];
        Pose { hip, knee, ankle, tilt, shoulder, swing }
    }
    /// The elbow and hand of an arm that reaches for something, or swings free.
    fn arm(&self, i: usize, to: Option<V>) -> (V, V) {
        let (upper, fore) = (0.105, 0.105);
        let side = if i == 0 { -1.0 } else { 1.0 };
        let from = self.shoulder[i];
        let Some(to) = to else {
            let a = self.swing * 0.55 * side + 0.04;
            let b = a + 0.32 + 0.3 * a.max(0.0);
            let elbow = add(from, [upper * a.sin(), side * 0.008, -upper * a.cos()]);
            return (elbow, add(elbow, [fore * b.sin(), -side * 0.01, -fore * b.cos()]));
        };
        let way = sub(to, from);
        let far = dot(way, way).sqrt().max(1e-3);
        let k = (far / (upper + fore) * 1.02).max(1.0);
        let along = far * 0.5;
        let out = ((upper * k).powi(2) - along * along).max(0.0).sqrt();
        // Elbows hang down, out and back.
        let hint = [-0.45, side * 0.6, -0.75];
        let axis = mul(way, 1.0 / far);
        let hint = norm(sub(hint, mul(axis, dot(hint, axis))));
        (add(add(from, mul(way, 0.5)), mul(hint, out)), to)
    }
}

/// The same figure at the origin, for walkers and ships' crews alike.
pub fn figure(s: &mut Scene, kind: &str, phase: f32) {
    let k = kit(kind);
    let long = k.hem < 0.13;
    let pose = Pose::new(phase, long);
    let bob = pose.hip - 0.285;
    let hz = 0.548 + bob;
    let a = phase.max(0.0) * 2.0 * PI;
    let (left, right) = burden(s, kind, a, bob, hz);
    let arms = [pose.arm(0, left), pose.arm(1, right)];
    // People of one coast, in the many browns that the sun makes of them.
    let tan = kind.bytes().fold(7u32, |h, b| h.wrapping_mul(31) ^ b as u32) % 4;
    let tone = match kind {
        "greek" => rgb(0xC09678),
        "egyptian" | "libyan" => rgb(0x7E563F),
        "devourer" => rgb(0x7A4A38),
        _ => [rgb(0xAE8062), rgb(0x9A6E52), rgb(0xBA8E70), rgb(0x8C6148)][tan as usize],
    };
    let skin = Skin(tone);
    let woman = k.dress == Gown;
    let robe = Garb(k.robe, k.trim, k.hem + 0.024);

    // Legs and feet.
    for i in 0..2 {
        let (n, f) = (pose.knee[i], pose.ankle[i]);
        let y = n[1];
        let (c, d) = (pose.tilt[i].cos(), pose.tilt[i].sin());
        let foot = |x: f32, z: f32| [f[0] + x * c + z * d, f[1], f[2] - x * d + z * c];
        let calf = add(mix(n, f, 0.32), [-0.009, 0.0, 0.0]);
        s.soft(
            Soft::new(0.011)
                .rod([0.0, y, pose.hip - 0.01], add(n, [0.0, 0.0, 0.012]), 0.0285, 0.0185)
                .rod(n, mix(n, f, 0.5), 0.0175, 0.0148)
                .rod(calf, mix(n, f, 0.62), 0.0168, 0.0118)
                .rod(mix(n, f, 0.5), f, 0.0138, 0.0105)
                .rod(foot(-0.012, -0.006), foot(0.04, -0.011), 0.0145, 0.0125)
                .cut(-1.0, k.hem + 0.012),
            skin,
        );
        let sole = Clay(rgb(0x5A3820));
        for d in [-0.005, 0.006] {
            let side = |p: V| add(p, [0.0, d, 0.0]);
            s.cap(side(foot(-0.012, -0.019)), side(foot(0.05, -0.02)), 0.0065, sole);
        }
        s.cap(foot(0.016, 0.0), foot(0.034, -0.014), 0.011, sole);
    }

    // The trunk, on which both skin and cloth are modelled.
    let top = pose.shoulder[0][2];
    let mid = [0.0, 0.0, pose.hip];
    let (chest, waist, seat) = if woman { (0.031, 0.036, 0.041) } else { (0.037, 0.042, 0.038) };
    let trunk = Soft::new(0.03)
        .slab([0.002, -0.025, top - 0.05], [0.002, 0.025, top - 0.05], chest, chest, 0.78)
        .slab([0.0, -0.006, top - 0.085], add(mid, [0.002, 0.006, 0.02]), waist, waist, 0.86)
        .slab(add(mid, [-0.004, -0.018, 0.0]), add(mid, [-0.004, 0.018, 0.0]), seat, seat, 0.88)
        .rod(add(pose.shoulder[0], [0.0, 0.012, -0.012]), [0.0, 0.0, top + 0.018], 0.024, 0.02)
        .rod(add(pose.shoulder[1], [0.0, -0.012, -0.012]), [0.0, 0.0, top + 0.018], 0.024, 0.02);
    let bust = if woman {
        let z = top - 0.062;
        trunk.clone().rod([0.028, -0.024, z], [0.028, -0.022, z], 0.021, 0.021).rod(
            [0.028, 0.024, z],
            [0.028, 0.022, z],
            0.021,
            0.021,
        )
    } else {
        trunk.clone()
    };

    // Arms, bare or from a sleeve.
    let mut flesh = Soft::new(0.009);
    if k.dress == Kilt {
        let z = top - 0.052;
        let belly = pose.hip + 0.02;
        let base = [0.0, 0.0, belly];
        flesh = Soft::new(0.014)
            .join(&trunk)
            .slab([0.003, -0.016, top - 0.07], [0.003, 0.016, top - 0.07], 0.0365, 0.0365, 0.86)
            .slab([0.004, 0.0, top - 0.09], base, 0.036, 0.0355, 0.92);
        for g in [-1.0, 1.0] {
            flesh = flesh
                // From the breastbone out and up to the arm, flat and broad.
                .rod([0.0165, g * 0.0145, z + 0.007], [0.0105, g * 0.036, z + 0.021], 0.0185, 0.0145)
                .rod([0.019, g * 0.008, top - 0.004], [0.006, g * 0.043, top + 0.002], 0.0055, 0.006)
                .rod([0.0185, g * 0.0095, top - 0.088], [0.0195, g * 0.0085, belly], 0.0145, 0.0135)
                // Shoulder blades and the long muscles beside the spine.
                .rod([-0.0165, g * 0.03, z + 0.02], [-0.0175, g * 0.017, z - 0.012], 0.015, 0.0105)
                .rod([-0.0165, g * 0.01, z], [-0.019, g * 0.01, belly], 0.0125, 0.0135);
        }
    }
    let thick = if woman { 0.82 } else { 1.0 };
    for (i, (elbow, hand)) in arms.iter().enumerate() {
        let from = pose.shoulder[i];
        let half = mix(*elbow, *hand, 0.3);
        let held = if i == 0 { left } else { right }.is_some();
        // What is held sits in the middle of the fist.
        let wrist = mix(*elbow, *hand, if held { 0.82 } else { 0.92 });
        s.soft(fist(wrist, norm(sub(*hand, *elbow)), if i == 0 { 1.0 } else { -1.0 }, held, thick), skin);
        // Nothing is modelled under a sleeve, so that no skin can show through it.
        let forearm = |f: Soft, from: V, wide: f32| {
            f.rod(from, *elbow, wide * thick, 0.0138 * thick).rod(*elbow, half, 0.0138 * thick, 0.0155 * thick).rod(
                half,
                wrist,
                0.0155 * thick,
                0.0088 * thick,
            )
        };
        if k.dress == Kilt {
            let bulge = mix(from, *elbow, 0.45);
            flesh = flesh.rod(add(from, [0.0, 0.0, -0.006]), bulge, 0.0225, 0.0175);
            flesh = forearm(flesh, bulge, 0.0175);
        } else {
            let cover = if long && !woman { 1.0 } else { 0.72 };
            let end = mix(from, *elbow, cover);
            s.soft(forearm(Soft::new(0.008), mix(from, *elbow, cover - 0.02), 0.0145), skin);
            s.soft(
                Soft::new(0.02)
                    .rod(add(from, [0.0, 0.0, -0.004]), end, 0.0225 * thick, 0.0255 * thick)
                    .folded(0.008, 5.0, -1.0),
                Garb(k.robe, k.trim, -1.0),
            );
        }
        if matches!(kind, "priest" | "host" | "persian" | "egyptian" | "tax_clerk" | "aqhat" | "pughat" | "kadmos") {
            let w = mix(*elbow, *hand, 0.84);
            s.cap(w, mix(*elbow, *hand, 0.89), 0.0155, Metal(GOLD));
        }
    }
    if k.dress == Kilt {
        s.soft(flesh.cut(pose.hip + 0.015, 9.0), skin);
    }

    // The skirt hangs from the hips over whatever the thighs are doing.
    let belt = pose.hip + 0.028;
    let mut cloth = if k.dress == Kilt { Soft::new(0.045) } else { Soft::new(0.045).join(&bust) };
    cloth = cloth.slab(add(mid, [-0.003, -0.014, 0.018]), add(mid, [-0.003, 0.014, 0.0]), 0.032, 0.033, 0.9);
    for i in 0..2 {
        let (n, f) = (pose.knee[i], pose.ankle[i]);
        let down = |t: f32, out: f32| [n[0] * t, n[1] * out, pose.hip + (n[2] - pose.hip) * t];
        if k.hem > n[2] - 0.02 {
            let wide = if k.dress == Kilt { 0.029 } else { 0.033 };
            cloth = cloth.rod(down(0.0, 1.0), down(1.15, 1.2), wide, wide + 0.002);
        } else {
            let low = mix(n, f, 0.94);
            cloth = cloth.rod(down(0.0, 1.0), n, 0.033, 0.032).rod(n, [low[0] * 0.92, low[1], 0.0], 0.032, 0.042);
        }
    }
    if long {
        let at = mul(add(pose.ankle[0], pose.ankle[1]), 0.5);
        cloth = cloth.rod(mid, [at[0] * 0.9, 0.0, 0.0], 0.037, 0.046);
    }
    let (hem, neck) = (k.hem, if k.dress == Kilt { belt + 0.006 } else { top + 0.016 });
    let count = if long { 11.0 } else { 9.0 };
    s.soft(cloth.over(0.004).cut(hem, neck).folded(0.013, count, belt), robe);
    s.soft(cloth.over(0.0055).cut(belt - 0.008, belt + 0.008), Garb(k.trim, k.trim, -1.0));
    if !long {
        s.cap([0.054, 0.012, belt - 0.004], [0.058, 0.018, belt - 0.055], 0.006, Garb(k.trim, k.trim, -1.0));
    }
    if k.dress == Mantle {
        // Over the left shoulder, across the chest and round the waist, with the end hanging behind.
        let z = top + 0.004;
        let m = Garb(mix(k.trim, k.robe, 0.12), k.robe, pose.hip - 0.055);
        s.soft(
            Soft::new(0.03)
                .rod([0.0, -0.043, z], [0.045, 0.01, z - 0.085], 0.023, 0.022)
                .rod([0.045, 0.01, z - 0.085], [0.026, 0.044, belt + 0.004], 0.022, 0.027)
                .rod([0.026, 0.044, belt + 0.004], [-0.038, 0.026, belt - 0.004], 0.024, 0.026)
                .rod([0.0, -0.043, z], [-0.038, -0.03, z - 0.07], 0.021, 0.026)
                .rod([-0.038, -0.03, z - 0.07], [-0.048, -0.022, pose.hip - 0.09], 0.03, 0.036)
                .folded(0.011, 7.0, belt + 0.1),
            m,
        );
    }

    // Head and neck.
    const H: f32 = 0.87;
    let at = |x: f32, y: f32, z: f32| [x * H + 0.006, y * H, hz + z * H];
    // An egg on its side: round behind, narrower at the brow.
    let skull = Soft::new(0.016).rod(at(-0.0135, -0.003, 0.0135), at(-0.0135, 0.003, 0.0135), 0.0315, 0.0315).rod(
        at(0.0095, -0.004, 0.0175),
        at(0.0095, 0.004, 0.0175),
        0.0262,
        0.0262,
    );
    let mut face = Soft::new(0.0075)
        .join(&skull)
        // Jaw and chin, then the neck, set back under them.
        .rod(at(0.004, 0.0, -0.014), at(0.018, 0.0, -0.036), 0.0265, 0.0132)
        .rod(at(0.026, -0.004, -0.0455), at(0.026, 0.004, -0.0455), 0.0088, 0.0088)
        .rod([-0.004, 0.0, top + 0.012], at(-0.008, 0.0, -0.022), 0.0185, 0.0175)
        // Nose, from between the brows to its tip.
        .rod(at(0.037, 0.0, 0.007), at(0.0485, 0.0, -0.0135), 0.0038, 0.0052)
        .rod(at(0.0405, -0.004, -0.0165), at(0.0405, 0.004, -0.0165), 0.0042, 0.0042)
        .rod(at(0.0345, -0.006, -0.0275), at(0.0345, 0.006, -0.0275), 0.0048, 0.0048);
    for g in [-1.0, 1.0] {
        face = face.rod(at(0.035, g * 0.005, 0.0105), at(0.0285, g * 0.021, 0.0095), 0.0052, 0.0042).rod(
            at(0.028, g * 0.0165, -0.0125),
            at(0.016, g * 0.0265, -0.009),
            0.0085,
            0.0075,
        );
    }
    for y in [-0.0365, 0.0365] {
        face = face.rod(at(0.0, y, 0.0), at(-0.002, y * 1.04, -0.012), 0.006525, 0.00435);
    }
    s.soft(face, skin);
    let hair = Hair(match kind {
        "greek" | "archer" | "sailor" => rgb(0x5A3A22),
        "healer" | "tax_clerk" | "homeless" => rgb(0x8E867C),
        "woodcutter" | "fisher" | "libyan" => rgb(0x6A3420),
        "scribe" | "helmsman" => rgb(0x5C544C),
        _ => HAIR,
    });
    for y in [-0.0145, 0.0145] {
        s.ell(at(0.0335, y, -0.0005), [0.0042, 0.0056, 0.0032], Flat(rgb(0xD8CCBC)));
        s.ell(at(0.0362, y, -0.0005), [0.0026, 0.0028, 0.003], Flat(rgb(0x1A100C)));
        s.cap(at(0.0398, y * 0.45, 0.0105), at(0.0325, y * 1.4, 0.0105), 0.0024, hair);
    }
    let beard = beard(kind);
    if beard != Beard::Shaven {
        let cheeks = |f: Soft, w: f32| {
            f.rod(at(0.004, -0.032, -0.012), at(0.022, -0.014, -0.034), w, w * 1.3).rod(
                at(0.004, 0.032, -0.012),
                at(0.022, 0.014, -0.034),
                w,
                w * 1.3,
            )
        };
        let lip = |f: Soft| {
            f.rod(at(0.0385, 0.0, -0.0225), at(0.034, -0.0115, -0.0265), 0.0036, 0.003).rod(
                at(0.0385, 0.0, -0.0225),
                at(0.034, 0.0115, -0.0265),
                0.0036,
                0.003,
            )
        };
        let soft = Soft::new(0.012);
        let (chin, down) = (at(0.0245, 0.0, -0.0425), top - hz);
        let shape = match beard {
            Beard::Pointed => lip(cheeks(soft, 0.0083)).rod(chin, at(0.037, 0.0, -0.074), 0.0162, 0.006),
            Beard::Round => lip(cheeks(soft, 0.0095)).rod(chin, at(0.0265, 0.0, -0.051), 0.0172, 0.0155),
            // The upper lip shaved, as on many Phoenician heads.
            Beard::Chin => cheeks(soft, 0.006).rod(chin, at(0.034, 0.0, -0.062), 0.0128, 0.0085),
            // Long, square at the end, and curled in rows with hot irons.
            Beard::Curled => lip(cheeks(soft, 0.0095))
                .slab(chin, [0.04, 0.0, hz + down * 0.95], 0.0185, 0.0165, 0.7)
                .cut(hz + down * 1.2, 9.0),
            Beard::Lip => lip(soft).rod(at(0.039, 0.013, -0.022), at(0.034, 0.018, -0.032), 0.004, 0.003).rod(
                at(0.039, -0.013, -0.022),
                at(0.034, -0.018, -0.032),
                0.004,
                0.003,
            ),
            _ => lip(cheeks(soft, 0.0068)).rod(chin, at(0.026, 0.0, -0.045), 0.0122, 0.0108),
        };
        let depth = if beard == Beard::Curled { 0.007 } else { 0.0035 };
        // A few days' growth lets the skin through.
        let m = if beard == Beard::Stubble { Hair(mix(tone, HAIR, 0.55)) } else { hair };
        s.soft(shape.folded(depth, 16.0, if beard == Beard::Curled { -9.0 } else { 9.0 }), m);
    } else {
        s.cap(at(0.0375, -0.0065, -0.0278), at(0.0375, 0.0065, -0.0278), 0.0026, Flat(rgb(0x8E4A36)));
    }
    // Thick at the back and clear of the brow; flat under a cap.
    let front = if k.cap.is_some() { -0.006 } else { 0.0045 };
    s.soft(
        Soft::new(0.014)
            .rod(at(-0.0165, -0.003, 0.0145), at(-0.0165, 0.003, 0.0145), 0.0345, 0.0345)
            .rod(at(front, -0.005, 0.0245), at(front, 0.005, 0.0245), 0.0272, 0.0272)
            .rod(at(-0.02, -0.006, -0.006), at(-0.023, 0.0, -0.032), 0.0262, 0.0165)
            .folded(0.0038, 17.0, 9.0),
        hair,
    );
    if woman {
        let m = Garb(mix(k.trim, k.robe, 0.2), k.robe, pose.hip - 0.02);
        s.soft(
            Soft::new(0.024)
                .rod(at(-0.012, 0.0, 0.016), at(-0.02, 0.0, -0.01), 0.03871, 0.03741)
                .rod(at(-0.02, 0.0, -0.02), [-0.032, 0.0, top - 0.02], 0.042, 0.038)
                .slab([-0.034, -0.03, top - 0.01], [-0.046, -0.02, pose.hip], 0.034, 0.03, 0.7)
                .slab([-0.034, 0.03, top - 0.01], [-0.046, 0.02, pose.hip], 0.034, 0.03, 0.7)
                .folded(0.007, 9.0, hz),
            m,
        );
        s.soft(skull.over(0.0066).cut(hz + 0.0215, hz + 0.0305), Metal(GOLD));
    }
    if let Some(c) = k.cap {
        if kind == "spearman" {
            // Bronze, with a nape guard.
            let m = Metal(rgb(0xB87A34));
            s.soft(
                Soft::new(0.02)
                    .rod(at(-0.006, 0.0, 0.022), at(-0.01, 0.0, 0.05), 0.03741, 0.02262)
                    .rod(at(-0.01, 0.0, 0.05), at(-0.014, 0.0, 0.085), 0.02088, 0.00609)
                    .cut(hz + 0.0104, 9.0),
                m,
            );
            s.soft(skull.over(0.0066).cut(hz + 0.0215, hz + 0.0305), Metal(GOLD));
            s.cap(at(-0.036, -0.02, 0.0), at(-0.036, 0.02, 0.0), 0.013, m);
        } else {
            // The soft tall cap of Phoenician figurines, with a rolled brim.
            s.soft(
                Soft::new(0.03)
                    .rod(at(-0.006, 0.0, 0.026), at(-0.012, 0.0, 0.056), 0.03567, 0.02784)
                    .rod(at(-0.012, 0.0, 0.056), at(-0.024, 0.0, 0.084), 0.02697, 0.01653)
                    .cut(hz + 0.0122, 9.0)
                    .folded(0.005, 5.0, 9.0),
                Garb(c, c, -1.0),
            );
            s.soft(skull.over(0.0066).cut(hz + 0.0215, hz + 0.0305), Garb(mul(c, 0.72), c, -1.0));
        }
    } else if matches!(k.dress, Kilt | Tunic)
        && !matches!(kind, "egyptian" | "assyrian" | "greek" | "philistine" | "roman" | "devourer")
    {
        s.soft(skull.over(0.0066).cut(hz + 0.0215, hz + 0.0305), Garb(k.trim, k.trim, -1.0));
    }
    s.at(0.0, [0.0, 0.0, hz * 0.12], 0.88, |s| headgear(s, kind, hz));
}

/// An oarsman on his bench, seen from the knees up, leaning into the stroke.
pub fn rower(s: &mut Scene, x: f32, side: f32, tunic: V) {
    let y = side * 0.085;
    let i = (x * 40.0) as i32;
    let skin = Skin([rgb(0xAE8062), rgb(0x9A6E52), rgb(0x8C6148)][i.rem_euclid(3) as usize]);
    let lean = 0.012;
    s.soft(
        Soft::new(0.02)
            .slab([x, y, 0.21], [x + lean, y, 0.28], 0.03, 0.032, 0.8)
            .rod([x + lean, y - 0.026, 0.292], [x + lean, y + 0.026, 0.292], 0.02, 0.02)
            .folded(0.005, 5.0, 0.3),
        Garb(tunic, tunic, -1.0),
    );
    let head = [x + lean + 0.012, y, 0.345];
    let grip = [x + 0.075, side * 0.11, 0.258];
    let mut f = Soft::new(0.01)
        .rod(head, add(head, [0.008, 0.0, -0.018]), 0.0225, 0.0145)
        .rod(head, [x + lean, y, 0.3], 0.014, 0.014)
        .rod(add(head, [0.024, 0.0, 0.0]), add(head, [0.029, 0.0, -0.007]), 0.003, 0.004);
    for d in [-0.036, 0.036] {
        let elbow = [x + 0.034, y + d * 1.35, 0.25];
        f = f.rod([x + lean, y + d, 0.292], elbow, 0.0145, 0.011).rod(
            elbow,
            add(grip, [0.0, d * 0.4, 0.0]),
            0.011,
            0.0085,
        );
    }
    s.soft(f, skin);
    let hair = Hair(HAIR);
    s.soft(
        Soft::new(0.01)
            .rod(add(head, [-0.007, 0.0, 0.009]), add(head, [-0.012, 0.0, -0.008]), 0.0235, 0.018)
            .folded(0.003, 9.0, 9.0),
        hair,
    );
    if i % 2 == 0 {
        s.cap(add(head, [0.014, 0.0, -0.022]), add(head, [0.019, 0.0, -0.034]), 0.0125, hair);
    } else {
        s.cyl(head[0] - 0.004, y, head[2] + 0.009, head[2] + 0.016, 0.0245, Garb(tunic, tunic, -1.0));
    }
    s.cap(grip, [x + 0.03, side * 0.16, 0.2], 0.008, Wood(rgb(0xD8B07A), 2));
}

#[cfg(test)]
mod tests {
    use super::*;
    const KINDS: &str = "dancer drummer wrestler runner pupil flutist acolyte jar_woman basket_boy settler homeless emigrant water_carrier priest healer musician watchman mason tax_clerk \
        seller buyer cart porter scribe athlete host woodcutter spearman archer egyptian assyrian greek libyan \
        philistine persian helmsman sailor sailor2 fisher raider thief aqhat pughat iolaos kadmos devourer hunter hunter_draws merchant";

    #[test]
    fn nothing_carried_goes_through_the_body() {
        let mut bad = vec![];
        for kind in KINDS.split_whitespace() {
            for step in 0..9 {
                let phase = if step == 8 { STILL } else { step as f32 / 8.0 };
                let mut alone = Scene::default();
                burden(&mut alone, kind, 0.0, 0.0, 0.5);
                let mut s = Scene::default();
                figure(&mut s, kind, phase);
                let deep = s.deepest(alone.count());
                if deep.0 > 0.009 {
                    bad.push(format!("{kind} at {phase}: {:.3} deep at {:.2?}", deep.0, deep.1));
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
    #[test]
    fn a_foot_is_on_the_ground_at_every_step() {
        for long in [false, true] {
            for i in 0..=8 {
                let p = Pose::new(if i == 8 { STILL } else { i as f32 / 8.0 }, long);
                let low = p.ankle[0][2].min(p.ankle[1][2]);
                assert!((low - 0.024).abs() < 1e-5, "{low}");
                assert!((0.24..0.3).contains(&p.hip), "{}", p.hip);
            }
        }
    }
    #[test]
    fn a_hand_reaches_what_it_holds() {
        let p = Pose::new(0.3, false);
        for to in [[0.1, 0.1, 0.4], [0.02, 0.05, 0.6], [0.12, 0.075, 0.3]] {
            let (elbow, hand) = p.arm(1, Some(to));
            assert_eq!(hand, to);
            let far = |a: V, b: V| dot(sub(a, b), sub(a, b)).sqrt();
            assert!((far(p.shoulder[1], elbow) - far(elbow, hand)).abs() < 1e-3);
        }
    }
}
