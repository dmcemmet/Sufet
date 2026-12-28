//! Soldiers' quarters, walls and towers, and the boats.
use super::*;

/// Two ship sheds with slips running into the water, as at Kition.
pub(super) fn arsenal(s: &mut Scene) {
    pier(s, 3.0);
    s.bx([0.05, 0.05, 0.1], [2.95, 2.95, 0.125], Dirt(rgb(0xC4A878)));
    block(s, [0.1, 0.1], [2.9, 0.5], 0.12, 0.95, Ashlar(rgb(0xDCC59C), 0.14));
    merlons(s, [0.1, 0.1], [2.9, 0.5], 1.02, LIME, true);
    band(s, [0.1, 0.1], [2.9, 0.5], 0.8, 0.05, PURPLE);
    for x in [0.2, 1.1, 2.0] {
        for i in 0..3 {
            let y = 0.75 + i as f32 * 0.55;
            s.cyl(x, y, 0.12, 0.92, 0.055, Clay(LIME));
            s.bx([x - 0.08, y - 0.08, 0.92], [x + 0.08, y + 0.08, 0.98], Clay(PURPLE));
        }
        s.cap([x, 0.5, 1.0], [x, 1.95, 1.0], 0.04, Wood(CEDAR, 1));
    }
    for (a, b) in [(0.12, 1.1), (1.1, 2.08)] {
        let m = (a + b) / 2.0;
        let roof = Reed(rgb(0xB99A5C), 0);
        s.quad([a, 0.5, 1.02], [m, 0.5, 1.36], [m, 1.5, 1.36], [a, 1.5, 1.02], roof);
        s.quad([m, 0.5, 1.36], [b, 0.5, 1.02], [b, 1.5, 1.02], [m, 1.5, 1.36], roof);
    }
    // One galley on its slip, the other shed waiting.
    s.at(PI / 2.0, [0.65 + 0.36, 1.9 - 0.36, 0.16], 0.72, |s| crate::people::galley(s, false, 0, false));
    for i in 0..6 {
        let y = 0.9 + i as f32 * 0.32;
        s.cap([1.35, y, 0.14], [1.85, y, 0.14], 0.03, Wood(rgb(0xA07C54), 2));
    }
    block(s, [2.25, 0.5], [2.9, 1.2], 0.12, 0.62, Clay(LIME));
    band(s, [2.25, 0.5], [2.9, 1.2], 0.5, 0.04, PURPLE);
    door_l(s, 2.55, 1.2, 0.12, 0.24, 0.36, DARKWOOD);
    for i in 0..5 {
        let y = 1.5 + (i % 3) as f32 * 0.16 + (i / 3) as f32 * 0.08;
        let z = 0.2 + (i / 3) as f32 * 0.13;
        log(s, [2.2, y, z], [2.85, y, z], 0.07);
    }
    spears(s, 2.3, 2.45, 6);
    shield(s, 2.75, 2.5, 0.2, 1.0, PURPLE);
}

pub(super) fn barracks(s: &mut Scene) {
    ground(s, 3.0, EARTH);
    block(s, [0.1, 0.1], [2.9, 0.8], 0.0, 0.62, Ashlar(rgb(0xDCC59C), 0.14));
    block(s, [0.1, 0.8], [0.75, 2.9], 0.0, 0.62, Ashlar(rgb(0xDCC59C), 0.14));
    block(s, [0.1, 0.1], [0.8, 0.8], 0.62, 1.2, Ashlar(rgb(0xDCC59C), 0.14));
    merlons(s, [0.1, 0.1], [0.8, 0.8], 1.27, LIME, true);
    band(s, [0.1, 0.1], [2.9, 0.8], 0.48, 0.05, RED);
    band(s, [0.1, 0.8], [0.75, 2.9], 0.48, 0.05, RED);
    for x in [1.1, 1.8, 2.45] {
        door_l(s, x, 0.8, 0.0, 0.22, 0.38, RED);
    }
    for y in [1.3, 2.1] {
        door_r(s, 0.75, y, 0.0, 0.22, 0.38, RED);
    }
    // The drill yard: racks, a dummy and targets.
    for i in 0..5 {
        shield(s, 1.4 + i as f32 * 0.24, 0.9, 0.12, 1.0, [RED, OCHRE, BLUE, RED, PURPLE][i]);
    }
    spears(s, 1.0, 2.6, 8);
    s.bx([0.95, 2.62, 0.24], [1.45, 2.66, 0.28], Wood(CEDAR, 0));
    for y in [1.35, 2.0] {
        s.cyl(2.5, y, 0.0, 0.42, 0.028, Wood(CEDAR, 2));
        s.at(-0.3, [2.5, y, 0.42], 1.0, |s| {
            s.ell([-0.03, 0.0, 0.0], [0.04, 0.17, 0.17], Reed(STRAW, 2));
            s.ell([-0.045, 0.0, 0.0], [0.035, 0.1, 0.1], Clay(RED));
            s.ell([0.01, 0.0, 0.0], [0.035, 0.1, 0.1], Clay(RED));
            s.ell([0.022, 0.0, 0.0], [0.035, 0.04, 0.04], Clay(WHITE));
        });
    }
    s.cap([1.7, 1.8, 0.0], [1.7, 1.8, 0.5], 0.03, Wood(CEDAR, 2));
    s.cap([1.55, 1.8, 0.36], [1.85, 1.8, 0.36], 0.022, Wood(CEDAR, 2));
    s.ell([1.7, 1.8, 0.3], [0.09, 0.07, 0.12], Reed(STRAW, 2));
    s.ell([1.7, 1.8, 0.55], [0.055; 3], Reed(STRAW, 2));
    fence(s, [1.0, 2.88], [2.9, 2.88]);
    fence(s, [2.88, 1.0], [2.88, 2.88]);
}

pub(super) fn tower(s: &mut Scene) {
    ground(s, 2.0, EARTH);
    s.bx([0.18, 0.18, 0.0], [1.82, 1.82, 0.16], Ashlar(rgb(0xCDB68C), 0.16));
    s.bx([0.3, 0.3, 0.1], [1.7, 1.7, 1.7], Ashlar(rgb(0xDCC59C), 0.17));
    band(s, [0.3, 0.3], [1.7, 1.7], 1.42, 0.05, RED);
    // The fighting platform stands out on beam ends.
    for i in 0..6 {
        let t = 0.4 + i as f32 * 0.24;
        s.cap([t, 1.68, 1.64], [t, 1.82, 1.64], 0.03, Wood(DARKWOOD, 2));
        s.cap([1.68, t, 1.64], [1.82, t, 1.64], 0.03, Wood(DARKWOOD, 2));
    }
    s.bx([0.2, 0.2, 1.68], [1.8, 1.8, 1.8], Ashlar(LIME, 0.17));
    s.bx([0.3, 0.3, 1.79], [1.7, 1.7, 1.81], MudRoof);
    merlons(s, [0.2, 0.2], [1.8, 1.8], 1.8, LIME, true);
    door_l(s, 0.88, 1.7, 0.16, 0.26, 0.42, DARKWOOD);
    for z in [0.85, 1.2] {
        s.bx([0.99, 1.68, z], [1.02, 1.705, z + 0.17], Flat(HOLE));
        s.bx([1.68, 0.99, z], [1.705, 1.02, z + 0.17], Flat(HOLE));
    }
    s.cap([1.0, 1.0, 1.8], [1.0, 1.0, 2.45], 0.018, Wood(CEDAR, 2));
    s.quad([1.0, 1.0, 2.42], [1.42, 1.06, 2.38], [1.38, 1.05, 2.16], [1.0, 1.0, 2.18], Cloth(PURPLE, PURPLE, 1.0));
}

pub(super) fn wall(s: &mut Scene) {
    s.bx([0.0, 0.0, 0.0], [1.0, 1.0, 0.72], Ashlar(rgb(0xDCC59C), 0.18));
    s.bx([0.0, 0.0, 0.72], [1.0, 1.0, 0.76], Ashlar(LIME, 0.25));
    for (a, b) in
        [([0.0, 0.9], [1.0, 1.0]), ([0.9, 0.0], [1.0, 1.0]), ([0.0, 0.0], [1.0, 0.1]), ([0.0, 0.0], [0.1, 1.0])]
    {
        s.bx([a[0], a[1], 0.76], [b[0], b[1], 0.82], Ashlar(LIME, 0.25));
    }
    merlons(s, [0.0, 0.0], [1.0, 1.0], 0.82, LIME, true);
}

/// Boats fetch sweet water from a spring in the sea bed, through a funnel
/// of lead and a pipe of leather, as they did at Arwad.
pub(super) fn water_boats(s: &mut Scene) {
    pier(s, 2.0);
    s.bx([0.15, 0.15, 0.1], [1.25, 1.25, 0.46], Ashlar(LIME, 0.17));
    s.bx([0.27, 0.27, 0.2], [1.13, 1.13, 0.465], Water);
    s.bx([0.11, 1.13, 0.46], [1.29, 1.29, 0.52], Ashlar(WHITE, 0.3));
    s.bx([1.13, 0.11, 0.46], [1.29, 1.29, 0.52], Ashlar(WHITE, 0.3));
    s.bx([0.11, 0.11, 0.46], [1.29, 0.27, 0.52], Ashlar(WHITE, 0.3));
    s.bx([0.11, 0.11, 0.46], [0.27, 1.29, 0.52], Ashlar(WHITE, 0.3));
    band(s, [0.15, 0.15], [1.25, 1.25], 0.32, 0.05, BLUE);
    // The funnel hangs from a frame, its pipe in coils beside it.
    for y in [0.5, 1.1] {
        s.cap([1.66, y - 0.12, 0.12], [1.66, y, 0.98], 0.024, Wood(CEDAR, 2));
        s.cap([1.66, y + 0.12, 0.12], [1.66, y, 0.98], 0.024, Wood(CEDAR, 2));
    }
    s.cap([1.66, 0.42, 0.98], [1.66, 1.18, 0.98], 0.026, Wood(CEDAR, 1));
    s.cap([1.66, 0.8, 0.98], [1.66, 0.8, 0.74], 0.008, Flat(STRAW));
    s.cone(1.66, 0.8, 0.42, 0.74, 0.2, 0.04, Metal(rgb(0x7C858E)));
    for i in 0..4 {
        let k = 0.15 - 0.012 * i as f32;
        for j in 0..14 {
            let p = |j: usize| {
                let a = j as f32 * PI / 7.0;
                [1.45 + k * a.cos(), 1.6 + k * a.sin(), 0.15 + 0.045 * i as f32]
            };
            s.cap(p(j), p(j + 1), 0.026, Clay(rgb(0x8A5532)));
        }
    }
    for (i, (x, y)) in [(0.3, 1.55), (0.5, 1.62), (0.72, 1.52), (0.42, 1.8), (0.66, 1.78)].into_iter().enumerate() {
        amphora(s, x, y, 0.1, 0.9 + 0.1 * r(i, 3), if i % 2 == 0 { TERRA } else { rgb(0xA8552F) });
    }
    for (x, y) in [(1.92, 1.92), (0.1, 1.93), (1.93, 0.1)] {
        s.cyl(x, y, -0.1, 0.34, 0.035, Bark);
    }
}

/// One tile of a bridge: boards across two beams on tarred piles, with a rail on
/// each side. It runs down to the right, or down to the left.
pub(super) fn bridge(s: &mut Scene, left: bool) {
    // Along the way, across it, and up.
    let at = |u: f32, v: f32, z: f32| if left { [v, u, z] } else { [u, v, z] };
    let grain = if left { 0 } else { 1 };
    for v in [0.14, 0.86] {
        s.bx(at(0.0, v - 0.035, -0.02), at(1.0, v + 0.035, 0.05), Wood(CEDAR, 1 - grain));
        // Two piles to a tile, so that the row stays even from tile to tile.
        for u in [0.25, 0.75] {
            let [x, y, _] = at(u, v, 0.0);
            s.cyl(x, y, -0.34, 0.27, 0.036, Bark);
            s.ell([x, y, 0.275], [0.04, 0.04, 0.02], Wood(rgb(0xB19468), 2));
        }
        s.cap(at(0.0, v, 0.215), at(1.0, v, 0.215), 0.018, Wood(rgb(0x8E6A44), 1 - grain));
    }
    for u in [0.25, 0.75] {
        s.cap(at(u, 0.1, -0.05), at(u, 0.9, -0.05), 0.03, Bark);
    }
    for i in 0..8 {
        let (a, b) = (i as f32 / 8.0, (i + 1) as f32 / 8.0 - 0.012);
        let shade = 0.88 + 0.2 * r(i, 41);
        let (near, far) = (0.06 + 0.03 * r(i, 42), 0.94 - 0.03 * r(i, 43));
        s.bx(at(a, near, 0.045), at(b, far, 0.075 + 0.008 * r(i, 44)), Wood(mul(rgb(0xB59A70), shade), grain));
    }
}

/// A landing with a shelter for those who wait, and a horn to call the boat.
pub(super) fn ferry(s: &mut Scene) {
    pier(s, 2.0);
    for (x, y, top) in [(0.2, 0.2, 0.81), (1.2, 0.2, 0.81), (0.2, 0.95, 0.72), (1.2, 0.95, 0.72)] {
        s.cyl(x, y, 0.1, top, 0.032, Wood(CEDAR, 2));
    }
    s.bx([0.16, 0.14, 0.1], [1.24, 0.22, 0.6], Wood(rgb(0xA98B66), 0));
    s.bx([0.3, 0.3, 0.12], [1.1, 0.44, 0.24], Wood(rgb(0x8E6A44), 0));
    shade(s, [0.1, 0.12], [1.3, 1.08], 0.84, 0.12, BLUE, WHITE);
    // The ramp down to the boat, two lamps and the great shell horn.
    s.quad([0.75, 1.9, 0.13], [1.35, 1.9, 0.13], [1.35, 2.12, 0.0], [0.75, 2.12, 0.0], Wood(rgb(0xB19468), 1));
    for x in [0.68, 1.42] {
        s.cyl(x, 1.88, -0.1, 0.62, 0.032, Wood(CEDAR, 2));
        s.ell([x, 1.88, 0.67], [0.05, 0.05, 0.06], Metal(BRONZE));
        s.ell([x, 1.88, 0.73], [0.025, 0.025, 0.04], Glow(rgb(0xF5B050)));
    }
    s.cyl(1.66, 0.4, 0.1, 0.62, 0.028, Wood(CEDAR, 2));
    s.cone(1.66, 0.4, 0.6, 0.78, 0.03, 0.09, Clay(rgb(0xEBC9A8)));
    crate_(s, 1.6, 1.1, 0.12, 0.2);
    sack(s, 1.72, 1.4, 0.12, rgb(0xC9B386));
    sack(s, 0.3, 1.35, 0.12, rgb(0xB99B6B));
    amphora(s, 0.3, 1.62, 0.1, 1.0, TERRA);
    s.quad([1.3, 1.6, 0.13], [1.7, 1.58, 0.13], [1.72, 1.8, 0.13], [1.32, 1.82, 0.13], Reed(STRAW, 1));
}
