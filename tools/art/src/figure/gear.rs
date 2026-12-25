//! What people carry and wear on their heads, and the shields of the nations.
use super::*;

/// A hand at the end of an arm that points along `along`. `inward` is the side
/// of the body on y. It hangs half open, or closes round what it holds.
pub(super) fn fist(wrist: V, along: V, inward: f32, closed: bool, size: f32) -> Soft {
    // The row of knuckles lies along a held staff, or front to back at rest.
    let row = if along[2].abs() > 0.75 { [1.0, 0.0, 0.0] } else { [0.0, 0.0, 1.0] };
    let row = norm(sub(row, mul(along, dot(row, along))));
    let palm = cross(row, along);
    let palm = if palm[1] * inward < 0.0 { mul(palm, -1.0) } else { palm };
    let at = |a: f32, r: f32, p: f32| add(wrist, mul(add(add(mul(along, a), mul(row, r)), mul(palm, p)), size));
    let mut f = Soft::new(0.0035)
        .rod(wrist, at(0.009, 0.0, 0.0), 0.0088 * size, 0.0085 * size)
        .rod(at(0.009, 0.0045, 0.0), at(0.026, 0.0075, 0.0), 0.0078 * size, 0.0068 * size)
        .rod(at(0.009, -0.004, 0.0), at(0.025, -0.007, 0.0), 0.0072 * size, 0.0062 * size);
    for (i, long) in [0.0165f32, 0.019, 0.018, 0.014].into_iter().enumerate() {
        let r = 0.0108 - 0.0071 * i as f32;
        let knuckle = at(0.027, r, 0.001);
        let (mid, tip) = if closed {
            (at(0.0355, r, 0.0095), at(0.026, r, 0.0185))
        } else {
            (at(0.027 + long * 0.55, r * 1.05, 0.003), at(0.027 + long, r, 0.0085))
        };
        f = f.rod(knuckle, mid, 0.0041 * size, 0.0037 * size).rod(mid, tip, 0.0037 * size, 0.003 * size);
    }
    let thumb = if closed { at(0.026, 0.0125, 0.0165) } else { at(0.029, 0.0185, 0.0085) };
    f.rod(at(0.007, 0.007, 0.002), at(0.018, 0.0148, 0.0085), 0.0058 * size, 0.0045 * size).rod(
        at(0.018, 0.0148, 0.0085),
        thumb,
        0.0045 * size,
        0.0035 * size,
    )
}

/// A handle over the right shoulder, resting on it. Returns the grip.
pub(super) fn shouldered(s: &mut Scene, bob: f32) -> V {
    s.cap([-0.13, 0.05, 0.558 + bob], [0.105, 0.05, 0.465 + bob], 0.0095, Wood(CEDAR, 2));
    [0.085, 0.05, 0.473 + bob]
}

/// What someone carries. Returns where the hands at -y and +y must be; a free
/// arm swings.
pub(super) fn burden(s: &mut Scene, kind: &str, a: f32, bob: f32, hz: f32) -> (Option<V>, Option<V>) {
    let (mut left, mut right) = (None, None);
    match kind {
        "water_carrier" | "jar_woman" => {
            amphora(s, 0.0, 0.0, hz + 0.045, 0.85, TERRA);
            right = Some([0.02, 0.05, hz + 0.1]);
        }
        "seller" | "basket_woman" | "basket_boy" => {
            s.cone(0.0, 0.0, hz + 0.045, hz + 0.1, 0.06, 0.095, Reed(STRAW, 2));
            for i in 0..5 {
                let t = i as f32 * 1.26;
                s.ell(
                    [0.045 * t.cos(), 0.045 * t.sin(), hz + 0.11],
                    [0.035, 0.035, 0.03],
                    Clay([OCHRE, RED, rgb(0xEFE3B8)][i % 3]),
                );
            }
            left = Some([0.02, -0.06, hz + 0.07]);
        }
        // A tray before him, with bronze cups and a roll of purple.
        "merchant" => {
            s.bx([0.1, -0.11, 0.345], [0.23, 0.11, 0.36], Wood(CEDAR, 1));
            s.cap([0.2, -0.08, 0.385], [0.2, 0.03, 0.385], 0.024, Clay(PURPLE));
            for (x, y) in [(0.135, -0.06), (0.14, 0.0), (0.135, 0.065), (0.195, 0.075)] {
                s.cone(x, y, 0.36, 0.405, 0.012, 0.022, Metal(GOLD));
            }
            left = Some([0.14, -0.115, 0.35]);
            right = Some([0.14, 0.115, 0.35]);
        }
        "dancer" => {
            // Both arms up, with a tambourine.
            let up = 0.62 + 0.03 * f32::cos(a * 2.0);
            right = Some([0.05, 0.1, up]);
            left = Some([0.07, -0.13, 0.42]);
            s.at(0.0, [0.055, 0.105, up + 0.045], 1.0, |s| {
                s.ell([0.0; 3], [0.014, 0.05, 0.05], Wood(CEDAR, 2));
                s.ell([0.006, 0.0, 0.0], [0.012, 0.043, 0.043], Clay(WHITE));
            });
        }
        "drummer" => {
            let z = 0.31 + bob;
            s.cap([0.11, 0.0, z - 0.035], [0.13, 0.0, z + 0.02], 0.062, Wood(RED, 2));
            s.ell([0.135, 0.0, z + 0.055], [0.062, 0.062, 0.03], Clay(WHITE));
            // One hand strikes while the other is lifted.
            let beat = f32::sin(a * 2.0) * 0.035;
            left = Some([0.12, -0.045, z + 0.115 + beat]);
            right = Some([0.12, 0.045, z + 0.115 - beat]);
        }
        "wrestler" => {
            // Arms out, ready for the hold.
            left = Some([0.17, -0.07, 0.42 + bob]);
            right = Some([0.18, 0.07, 0.38 + bob]);
        }
        "pupil" => {
            s.bx([0.055, 0.045, 0.3], [0.075, 0.13, 0.4], Wood(CEDAR, 1));
            right = Some([0.07, 0.09, 0.31]);
        }
        "flutist" => {
            // The double pipe of the coast.
            for y in [-0.05, 0.05] {
                s.cap([0.05, y * 0.1, hz - 0.015], [0.19, y, hz - 0.11], 0.0075, Wood(rgb(0xE0C890), 2));
            }
            left = Some([0.135, -0.035, hz - 0.075]);
            right = Some([0.135, 0.035, hz - 0.075]);
        }
        "acolyte" => {
            // A bowl of incense on chains.
            let x = 0.14 + 0.02 * f32::sin(a);
            right = Some([0.12, 0.09, 0.38]);
            for y in [0.07, 0.11] {
                s.cap([0.12, 0.09, 0.38], [x, y, 0.22], 0.004, Metal(GOLD));
            }
            s.ell([x, 0.09, 0.205], [0.032, 0.032, 0.026], Metal(GOLD));
            s.ell([x, 0.09, 0.225], [0.018, 0.018, 0.014], Glow(rgb(0xF5B050)));
        }
        "priest" => {
            let h = [0.13, 0.0, 0.42 + bob];
            left = Some(h);
            right = Some(h);
            s.cone(h[0] + 0.01, 0.0, h[2], h[2] + 0.05, 0.018, 0.04, Metal(GOLD));
            s.ell([h[0] + 0.01, 0.0, h[2] + 0.07], [0.016, 0.016, 0.028], Glow(rgb(0xF5B050)));
        }
        "healer" => {
            s.cap([0.11, 0.09, 0.02], [0.12, 0.09, 0.62], 0.01, Wood(CEDAR, 2));
            right = Some([0.115, 0.09, 0.4]);
            s.ell([-0.02, -0.105, 0.27], [0.05, 0.03, 0.045], Clay(rgb(0x7A4B2A)));
        }
        "musician" => {
            let c = [0.1, 0.0, 0.37 + bob];
            s.ell([c[0], 0.0, c[2] - 0.02], [0.022, 0.06, 0.035], Wood(CEDAR, 1));
            for y in [-0.05, 0.05] {
                s.cap([c[0], y, c[2]], [c[0], y * 1.5, c[2] + 0.14], 0.01, Wood(GOLD, 2));
            }
            s.cap([c[0], -0.08, c[2] + 0.13], [c[0], 0.08, c[2] + 0.13], 0.009, Wood(GOLD, 2));
            left = Some([0.1, -0.04, 0.4]);
            right = Some([0.12, 0.03, 0.42]);
        }
        "watchman" => {
            s.cap([0.1, 0.1, 0.02], [0.1, 0.1, 0.68], 0.011, Wood(CEDAR, 2));
            s.cone(0.1, 0.1, 0.68, 0.78, 0.022, 0.002, Metal(rgb(0xC9CDD0)));
            right = Some([0.1, 0.1, 0.38]);
            s.cone(f32::sin(a) * 0.03, -0.13, 0.13, 0.22, 0.036, 0.048, Reed(REED, 2));
            left = Some([0.0, -0.13, 0.25]);
        }
        "mason" => {
            right = Some(shouldered(s, bob));
            s.bx([-0.16, 0.022, 0.522 + bob], [-0.1, 0.078, 0.592 + bob], Metal(rgb(0x8C8F92)));
        }
        "scribe" => {
            // A tablet held open and a reed pen.
            s.bx([0.09, -0.07, 0.38], [0.105, 0.06, 0.5], Wood(CEDAR, 1));
            s.bx([0.086, -0.06, 0.39], [0.092, 0.05, 0.49], Clay(rgb(0xF0E2BD)));
            left = Some([0.09, -0.06, 0.41]);
            right = Some([0.08, 0.03, 0.45]);
            s.cap([0.08, 0.03, 0.45], [0.05, 0.06, 0.53], 0.006, Flat(REED));
        }
        "athlete" => {
            // A towel over the shoulder.
            let z = 0.465 + bob;
            s.soft(
                Soft::new(0.02)
                    .rod([0.0, -0.05, z], [0.046, -0.044, z - 0.1], 0.021, 0.019)
                    .rod([0.0, -0.05, z], [-0.044, -0.046, z - 0.12], 0.021, 0.02)
                    .folded(0.007, 5.0, 9.0),
                Garb(WHITE, RED, z - 0.1),
            );
        }
        "host" => {
            s.cone(0.13, 0.05, 0.38, 0.45, 0.012, 0.038, Metal(GOLD));
            right = Some([0.12, 0.05, 0.4]);
            amphora(s, 0.02, -0.13, 0.17, 0.62, TERRA);
            left = Some([0.02, -0.13, 0.31]);
        }
        "woodcutter" => {
            right = Some(shouldered(s, bob));
            s.bx([-0.155, 0.04, 0.53 + bob], [-0.105, 0.06, 0.625 + bob], Metal(rgb(0xB87A34)));
        }
        "spearman" | "raider" => {
            let ours = kind == "spearman";
            s.cap([0.1, 0.1, 0.04], [0.12, 0.1, 0.82], 0.011, Wood(CEDAR, 2));
            s.cone(0.12, 0.1, 0.82, 0.94, 0.024, 0.002, Metal(rgb(0xC9CDD0)));
            right = Some([0.105, 0.1, 0.4]);
            // Round shields for the city, long hide ones for the tribes.
            if ours {
                s.ell([0.07, -0.13, 0.34], [0.1, 0.03, 0.12], Clay(PURPLE));
                s.ell([0.07, -0.145, 0.34], [0.065, 0.028, 0.08], Metal(rgb(0xD0A050)));
                s.ell([0.07, -0.16, 0.34], [0.022, 0.022, 0.026], Clay(PURPLE));
            } else {
                s.ell([0.06, -0.13, 0.33], [0.075, 0.025, 0.18], Clay(rgb(0xC9A878)));
                s.ell([0.06, -0.14, 0.33], [0.02, 0.025, 0.15], Clay(rgb(0x4A2E1E)));
            }
            left = Some([0.04, -0.12, 0.36]);
        }
        "egyptian" | "assyrian" | "greek" | "libyan" | "philistine" | "persian" | "roman" => {
            let tip = if matches!(kind, "assyrian" | "roman") { rgb(0x9A9EA4) } else { rgb(0xC9A050) };
            s.cap([0.1, 0.1, 0.04], [0.12, 0.1, 0.84], 0.011, Wood(CEDAR, 2));
            s.cone(0.12, 0.1, 0.84, 0.95, 0.024, 0.002, Metal(tip));
            right = Some([0.105, 0.1, 0.4]);
            nation_shield(s, kind);
            left = Some([0.04, -0.12, 0.36]);
        }
        "archer" => {
            // A bow in the left hand and a quiver behind.
            for i in 0..8 {
                let f = |i: usize| {
                    let t = i as f32 / 8.0 * 2.0 - 1.0;
                    [0.17 - 0.09 * t * t, -0.07, 0.38 + t * 0.21]
                };
                s.cap(f(i), f(i + 1), 0.011, Wood(DARKWOOD, 2));
            }
            s.cap([0.08, -0.07, 0.18], [0.08, -0.07, 0.58], 0.003, Flat(WHITE));
            left = Some([0.16, -0.07, 0.38]);
            s.cap([-0.09, 0.05, 0.3], [-0.1, -0.03, 0.53], 0.03, Clay(rgb(0x7A3A22)));
            for y in [-0.05, -0.03, -0.01] {
                s.cap([-0.1, y, 0.53], [-0.1, y, 0.61], 0.007, Flat(WHITE));
            }
        }
        "hunter" => {
            // A bow in the left hand and a quiver behind.
            for i in 0..8 {
                let f = |i: usize| {
                    let t = i as f32 / 8.0 * 2.0 - 1.0;
                    [0.17 - 0.09 * t * t, -0.07, 0.38 + t * 0.21]
                };
                s.cap(f(i), f(i + 1), 0.011, Wood(DARKWOOD, 2));
            }
            s.cap([0.08, -0.07, 0.18], [0.08, -0.07, 0.58], 0.003, Flat(WHITE));
            left = Some([0.16, -0.07, 0.38]);
            s.cap([-0.09, 0.05, 0.3], [-0.1, -0.03, 0.53], 0.03, Clay(rgb(0x6E5236)));
            for y in [-0.05, -0.03, -0.01] {
                s.cap([-0.1, y, 0.53], [-0.1, y, 0.61], 0.007, Flat(WHITE));
            }
        }
        // The string drawn back to the ear, and an arrow on it.
        "hunter_draws" => {
            let pull = 0.07 + 0.07 * (a * 0.16).min(1.0);
            let bow = |i: usize| {
                let t = i as f32 / 8.0 * 2.0 - 1.0;
                [0.24 - 0.12 * t * t, -0.02, 0.475 + t * 0.21]
            };
            for i in 0..8 {
                s.cap(bow(i), bow(i + 1), 0.011, Wood(DARKWOOD, 2));
            }
            let hand = [0.16 - pull, 0.0, 0.475];
            s.cap(bow(0), hand, 0.003, Flat(WHITE));
            s.cap(bow(8), hand, 0.003, Flat(WHITE));
            s.cap(hand, [0.29, -0.02, 0.475], 0.006, Wood(CEDAR, 2));
            left = Some([0.225, -0.02, 0.475]);
            right = Some(hand);
            s.cap([-0.09, 0.05, 0.3], [-0.1, -0.03, 0.53], 0.03, Clay(rgb(0x6E5236)));
        }
        "hunter_laden" => {
            crate::game::carcass(s, 0.5 + bob);
            left = Some([0.08, -0.07, 0.39 + bob]);
            right = Some([0.08, 0.07, 0.39 + bob]);
        }
        // The bow that the craftsman of the gods made, of horn and gold.
        "aqhat" => {
            for i in 0..10 {
                let f = |i: usize| {
                    let t = i as f32 / 10.0 * 2.0 - 1.0;
                    let tip = (t.abs() - 0.75).max(0.0) * 0.32;
                    [0.18 - 0.1 * t * t + tip, -0.075, 0.38 + t * 0.26]
                };
                let m = if i % 3 == 0 { Metal(GOLD) } else { Clay(rgb(0xE4D6B4)) };
                s.cap(f(i), f(i + 1), 0.0125, m);
            }
            s.cap([0.11, -0.075, 0.13], [0.11, -0.075, 0.63], 0.003, Flat(WHITE));
            left = Some([0.17, -0.075, 0.38]);
            s.cap([-0.095, 0.06, 0.29], [-0.105, -0.03, 0.53], 0.032, Clay(rgb(0x8A2E22)));
            s.cap([-0.1, -0.01, 0.47], [-0.103, -0.02, 0.5], 0.035, Metal(GOLD));
            for y in [-0.055, -0.035, -0.012] {
                s.cap([-0.105, y, 0.53], [-0.105, y, 0.61], 0.008, Flat(WHITE));
            }
        }
        // A dagger held low, and a jar for the dew at her hip.
        "pughat" => {
            right = Some([0.11, 0.09, 0.33]);
            s.cap([0.09, 0.09, 0.33], [0.125, 0.09, 0.335], 0.011, Metal(GOLD));
            s.cap([0.13, 0.09, 0.335], [0.23, 0.09, 0.355], 0.012, Metal(rgb(0xDDE2E4)));
            s.cap([0.127, 0.07, 0.335], [0.127, 0.11, 0.335], 0.008, Metal(GOLD));
            amphora(s, 0.0, -0.145, 0.28, 0.42, BLUE);
            left = Some([0.02, -0.12, 0.37]);
        }
        // A torch in one hand and a short sword in the other.
        "iolaos" => {
            left = Some([0.13, -0.1, 0.42]);
            s.cap([0.11, -0.1, 0.33], [0.16, -0.1, 0.55], 0.012, Wood(CEDAR, 2));
            s.cone(0.165, -0.1, 0.54, 0.59, 0.018, 0.034, Metal(rgb(0xB87A34)));
            let lick = 0.012 * f32::sin(a * 2.0);
            s.ell([0.165, -0.1, 0.62], [0.03, 0.03, 0.045], Flat(rgb(0xF08A24)));
            s.cone(0.165 - lick, -0.1, 0.62, 0.73, 0.024, 0.002, Flat(rgb(0xF7C848)));
            right = Some([0.11, 0.1, 0.34]);
            s.cap([0.1, 0.1, 0.33], [0.125, 0.1, 0.35], 0.011, Wood(DARKWOOD, 2));
            s.cap([0.13, 0.1, 0.355], [0.25, 0.1, 0.47], 0.0135, Metal(rgb(0xD0A050)));
        }
        "kadmos" => {
            s.cap([0.1, 0.1, 0.03], [0.12, 0.1, 0.86], 0.0115, Wood(CEDAR, 2));
            s.cone(0.12, 0.1, 0.86, 1.0, 0.028, 0.002, Metal(GOLD));
            right = Some([0.105, 0.1, 0.42]);
            // The tablet with his letters, under the other arm.
            s.bx([-0.02, -0.146, 0.3], [0.1, -0.122, 0.44], Wood(CEDAR, 0));
            s.bx([-0.01, -0.151, 0.31], [0.09, -0.143, 0.43], Clay(rgb(0xF0E2BD)));
            left = Some([0.07, -0.13, 0.3]);
        }
        // Bare hands, with claws.
        "devourer" => {
            let reach = 0.03 * f32::sin(a);
            left = Some([0.15 + reach, -0.13, 0.36]);
            right = Some([0.15 - reach, 0.13, 0.36]);
            for (x, y) in [(0.15 + reach, -0.13), (0.15 - reach, 0.13)] {
                for d in [-0.012, 0.0, 0.012] {
                    s.cone(x + 0.022, y + d, 0.315, 0.35, 0.001, 0.006, Clay(rgb(0x2A1C14)));
                }
            }
        }
        // One hand each on the loom of a steering oar at his side.
        "helmsman" => {
            left = Some([0.12, -0.1, 0.37]);
            right = Some([0.13, 0.02, 0.36]);
            s.cap([0.13, 0.06, 0.36], [0.1, -0.26, 0.36], 0.012, Wood(CEDAR, 2));
        }
        // Hauling on a rope that comes down from the yard.
        "sailor" | "sailor2" => {
            left = Some([0.1, -0.03, 0.56]);
            right = Some([0.12, 0.02, 0.44]);
            s.cap([0.09, -0.03, 0.72], [0.13, 0.03, 0.18], 0.007, Flat(STRAW));
        }
        // Drawing a net over the side, with a fish or two in it.
        "fisher" => {
            left = Some([0.14, -0.07, 0.3]);
            right = Some([0.14, 0.07, 0.3]);
            for i in 0..5 {
                let y = -0.12 + i as f32 * 0.06;
                s.cap([0.14, y * 0.7, 0.31], [0.2, y, 0.12], 0.007, Flat(rgb(0xD8C89C)));
                s.cap([0.2, y, 0.12], [0.2, y + 0.06, 0.2], 0.006, Flat(rgb(0xD8C89C)));
            }
            s.ell([0.18, 0.02, 0.17], [0.02, 0.05, 0.018], Metal(rgb(0xB9C4C4)));
        }
        "tax_clerk" => {
            s.bx([0.09, -0.06, 0.36], [0.105, 0.05, 0.47], Clay(rgb(0xE8D8B0)));
            left = Some([0.09, -0.05, 0.4]);
            right = Some([0.11, 0.03, 0.43]);
            s.ell([0.0, 0.1, 0.25], [0.035, 0.03, 0.045], Clay(rgb(0x8A6A3A)));
        }
        "settler" | "homeless" | "emigrant" | "thief" => {
            s.ell(
                [-0.112, 0.0, 0.455],
                [0.07, 0.08, 0.09],
                Garb(if kind == "settler" { rgb(0xB08A58) } else { rgb(0x7E6B52) }, DARKWOOD, -1.0),
            );
            s.cap([-0.09, 0.045, 0.53], [0.075, 0.048, 0.472], 0.01, Clay(rgb(0x6B4326)));
            right = Some([0.074, 0.05, 0.472]);
            if kind == "settler" {
                s.cap([0.12, -0.1, 0.02], [0.13, -0.1, 0.55], 0.01, Wood(CEDAR, 2));
                left = Some([0.12, -0.1, 0.38]);
            }
        }
        // Nothing in the hands: the arms swing.
        "citizen" | "matron" | "townsman" | "runner" => {}
        _ => {
            left = Some([0.12, -0.075, 0.3]);
            right = Some([0.12, 0.075, 0.3]);
        }
    }
    (left, right)
}

/// What the soldiers of each people wore on their heads.
pub(super) fn headgear(s: &mut Scene, kind: &str, hz: f32) {
    let ring = |i: i32, n: i32| {
        let t = i as f32 / n as f32 * 2.0 * PI;
        (t.cos(), t.sin())
    };
    match kind {
        "devourer" => crate::beasts::horns(s, hz),
        // The headband of a hunter, with a feather.
        "aqhat" => s.cap([-0.035, 0.035, hz + 0.03], [-0.07, 0.055, hz + 0.13], 0.011, Clay(WHITE)),
        // A cloth striped in blue, falling to the shoulders.
        "egyptian" => {
            s.ell([-0.012, 0.0, hz + 0.018], [0.053, 0.052, 0.048], Cloth(BLUE, WHITE, 0.03));
            for y in [-0.045, 0.045] {
                s.cap([-0.01, y, hz], [0.0, y * 1.2, hz - 0.1], 0.02, Cloth(BLUE, WHITE, 0.03));
            }
        }
        // The tall pointed helmet of the palace reliefs.
        "assyrian" => {
            s.cone(-0.006, 0.0, hz + 0.01, hz + 0.16, 0.053, 0.004, Metal(rgb(0xAEB4BA)));
            s.cyl(-0.006, 0.0, hz + 0.008, hz + 0.026, 0.055, Metal(GOLD));
        }
        // Bronze, with a horsehair crest from brow to nape.
        "greek" => {
            s.ell([-0.004, 0.0, hz + 0.012], [0.055, 0.052, 0.055], Metal(rgb(0xC89040)));
            for i in 0..9 {
                let t = PI * (0.12 + i as f32 * 0.105);
                let (x, z) = (0.066 * t.cos(), 0.075 * t.sin());
                s.ell([x - 0.004, 0.0, hz + 0.03 + z], [0.02, 0.012, 0.024], Clay(RED));
            }
        }
        // Ostrich feathers in the hair.
        "libyan" => {
            for (y, x) in [(-0.02, 0.03), (0.02, -0.02)] {
                s.cap([0.0, y, hz + 0.04], [x, y * 1.6, hz + 0.17], 0.013, Clay(WHITE));
            }
            s.cyl(-0.01, 0.0, hz + 0.02, hz + 0.034, 0.05, Clay(RED));
        }
        // A band with a crown of stiff plumes, as on the walls of Medinet Habu.
        "philistine" => {
            s.cyl(-0.008, 0.0, hz + 0.014, hz + 0.04, 0.053, Metal(rgb(0xC89040)));
            for i in 0..12 {
                let (c, d) = ring(i, 12);
                let c1 = if i % 2 == 0 { rgb(0xE8D8B0) } else { RED };
                s.cap(
                    [-0.008 + 0.046 * c, 0.046 * d, hz + 0.04],
                    [-0.008 + 0.064 * c, 0.064 * d, hz + 0.12],
                    0.011,
                    Clay(c1),
                );
            }
        }
        // A bronze bowl with cheek pieces, a knob, and three tall feathers.
        "roman" => {
            s.ell([-0.004, 0.0, hz + 0.018], [0.056, 0.053, 0.054], Metal(rgb(0xC89040)));
            s.cyl(-0.004, 0.0, hz + 0.01, hz + 0.022, 0.06, Metal(rgb(0xB87A34)));
            for y in [-0.047, 0.047] {
                s.cap([0.014, y, hz], [0.022, y * 0.9, hz - 0.045], 0.013, Metal(rgb(0xC89040)));
            }
            for y in [-0.022, 0.0, 0.022] {
                s.cap([-0.01, y, hz + 0.065], [-0.016, y * 1.5, hz + 0.19], 0.012, Clay(rgb(0x5A1E22)));
            }
        }
        // A soft felt cap that falls forward.
        "persian" => {
            s.ell([-0.008, 0.0, hz + 0.025], [0.054, 0.052, 0.056], Clay(rgb(0xE8D3A2)));
            s.ell([0.02, 0.0, hz + 0.075], [0.034, 0.03, 0.026], Clay(rgb(0xE8D3A2)));
            for y in [-0.044, 0.044] {
                s.cap([0.0, y, hz], [0.02, y, hz - 0.07], 0.014, Clay(rgb(0xE8D3A2)));
            }
        }
        _ => {}
    }
}

pub(super) fn nation_shield(s: &mut Scene, kind: &str) {
    let y = -0.135;
    match kind {
        // Hide on a frame, square below and round above.
        "egyptian" => {
            let c = Cloth(rgb(0xE6D6B4), rgb(0x7A4A2A), 0.09);
            s.bx([-0.02, y - 0.012, 0.16], [0.15, y + 0.012, 0.42], c);
            s.ell([0.065, y, 0.42], [0.085, 0.013, 0.085], c);
        }
        // A tower of wicker with a round boss.
        "assyrian" => {
            s.bx([-0.03, y - 0.014, 0.08], [0.15, y + 0.014, 0.56], Reed(rgb(0xB08A4E), 2));
            s.bx([-0.03, y - 0.018, 0.3], [0.15, y + 0.018, 0.33], Clay(RED));
            s.ell([0.06, y - 0.014, 0.4], [0.045, 0.02, 0.045], Metal(rgb(0xC9CDD0)));
        }
        "greek" => {
            s.ell([0.06, y, 0.34], [0.125, 0.028, 0.14], Metal(rgb(0xC89040)));
            s.ell([0.06, y - 0.012, 0.34], [0.1, 0.028, 0.112], Clay(rgb(0x2E2620)));
            for i in 0..3 {
                let t = i as f32 * 2.0 * PI / 3.0 + 0.5;
                s.cap(
                    [0.06, y - 0.03, 0.34],
                    [0.06 + 0.07 * t.cos(), y - 0.03, 0.34 + 0.08 * t.sin()],
                    0.013,
                    Clay(WHITE),
                );
            }
        }
        // Long and oval, with a spine down the middle.
        "roman" => {
            s.ell([0.06, y, 0.33], [0.105, 0.026, 0.235], Clay(rgb(0x8E2A22)));
            s.cap([0.06, y - 0.024, 0.14], [0.06, y - 0.024, 0.52], 0.012, Clay(rgb(0xD8C39A)));
            s.ell([0.06, y - 0.03, 0.33], [0.032, 0.02, 0.05], Metal(rgb(0xB8BCC0)));
        }
        "libyan" => {
            s.ell([0.06, y, 0.33], [0.09, 0.02, 0.1], Clay(rgb(0x8A5A34)));
            s.ell([0.06, y - 0.01, 0.33], [0.05, 0.02, 0.055], Clay(rgb(0xE6D6B4)));
        }
        "philistine" => {
            s.ell([0.06, y, 0.34], [0.105, 0.025, 0.12], Clay(rgb(0xE8D8B0)));
            for i in 0..7 {
                let t = i as f32 * 2.0 * PI / 6.0;
                let q = if i == 6 { 0.0 } else { 0.065 };
                s.ell(
                    [0.06 + q * t.cos(), y - 0.022, 0.34 + q * 1.1 * t.sin()],
                    [0.018, 0.012, 0.02],
                    Metal(rgb(0xB87A34)),
                );
            }
        }
        // The spara: reeds threaded through leather.
        _ => {
            s.bx([-0.02, y - 0.012, 0.14], [0.14, y + 0.012, 0.54], Cloth(rgb(0x9A5A34), rgb(0xE0B45C), 0.05));
        }
    }
}
