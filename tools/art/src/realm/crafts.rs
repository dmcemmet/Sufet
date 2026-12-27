//! Mines, the quarry, and the places where people make things.
use super::*;

/// Crags like those of the open rock, so that a cutting looks part of them:
/// where each one stands, and how large it is.
pub(super) fn crags(s: &mut Scene, at: &[(f32, f32, f32)], shade: V, vein: V) {
    for (i, (x, y, k)) in at.iter().enumerate() {
        s.at(0.0, [*x, *y, 0.0], *k, |s| crag(s, i + 1, shade, vein));
    }
}

/// The colours of an ore: the vein, and the rock that holds it.
pub(super) fn vein(kind: &str) -> (V, V) {
    match kind {
        "copper" => (rgb(0x3FA088), rgb(0xA08A6C)),
        "ironore" => (rgb(0xA8402A), rgb(0x9A8068)),
        _ => (rgb(0xE2E8EE), rgb(0x8E8A86)),
    }
}

/// The mouth of a mine in the crag that holds its ore, and what comes out.
pub(super) fn mine(s: &mut Scene, kind: &str) {
    let (ore, base) = vein(kind);
    let spoil = mix(base, rgb(0xC9A878), 0.45);
    trodden(s, 1.3, 1.4, 0.75, spoil, 3);
    crags(
        s,
        &[(-0.08, -0.08, 1.15), (0.85, -0.1, 1.0), (-0.12, 0.85, 0.85), (0.35, 0.3, 0.95), (1.4, 0.45, 0.5)],
        base,
        ore,
    );
    // Props and a dark opening.
    s.bx([0.68, 0.7, 0.0], [1.14, 1.26, 0.52], Rock(base));
    s.bx([0.72, 0.9, 0.0], [1.1, 1.27, 0.46], Flat(HOLE));
    for x in [0.7, 1.12] {
        s.cyl(x, 1.28, 0.0, 0.48, 0.035, Bark);
    }
    s.cap([0.62, 1.28, 0.5], [1.2, 1.28, 0.5], 0.04, Bark);
    s.bx([0.8, 1.28, 0.0], [1.04, 1.8, 0.025], Wood(rgb(0x9A7A54), 1));
    heap(s, 1.55, 1.05, 0.0, 1.1, ore, 3);
    heap(s, 1.6, 1.55, 0.0, 0.85, ore, 23);
    heap(s, 0.45, 1.62, 0.0, 0.9, base, 43);
    for i in 0..3 {
        basket(s, 1.24 + i as f32 * 0.05, 1.35 + i as f32 * 0.17, 0.0, ore);
    }
    s.cap([0.5, 1.5, 0.0], [0.64, 1.31, 0.4], 0.012, Wood(CEDAR, 2));
}

/// A crag cut back in benches, with squared blocks waiting on the floor.
pub(super) fn quarry(s: &mut Scene) {
    let (bare, fresh) = (rgb(0xA8977E), rgb(0xD6C7A6));
    trodden(s, 1.25, 1.3, 0.85, mix(bare, fresh, 0.6), 5);
    crags(
        s,
        &[(-0.1, -0.1, 1.2), (0.75, -0.12, 1.05), (-0.12, 0.75, 1.05), (1.35, 0.0, 0.7), (0.0, 1.4, 0.65)],
        bare,
        bare,
    );
    // Benches of fresh stone, each a course lower and ragged at its ends.
    for i in 0..4 {
        let (d, h) = (0.52 + 0.17 * i as f32, 0.68 - 0.17 * i as f32);
        for j in 0..7 {
            let a = 0.3 + 0.17 * j as f32;
            let cut = 0.05 * r(i * 9 + j, 61);
            let top = h - 0.05 * r(i * 9 + j, 62);
            let c = Rock(mix(fresh, bare, 0.35 * r(i * 9 + j, 63)));
            if a + 0.17 < 1.62 - 0.12 * i as f32 {
                s.bx([a, 0.25, 0.0], [a + 0.168, d - cut, top], c);
                s.bx([0.25, a, 0.0], [d - cut, a + 0.168, top], c);
            }
        }
    }
    for (i, (x, y)) in [(1.35, 1.3), (1.68, 1.2), (1.4, 1.65), (1.74, 1.58)].into_iter().enumerate() {
        s.bx([x - 0.13, y - 0.1, 0.0], [x + 0.13, y + 0.1, 0.17], Ashlar(LIME, 0.5));
        if i == 3 {
            s.bx([x - 0.12, y - 0.09, 0.17], [x + 0.11, y + 0.09, 0.33], Ashlar(LIME, 0.5));
        }
    }
    // Shear-legs over the cut.
    s.cap([1.0, 1.15, 0.0], [1.15, 1.2, 1.1], 0.026, Wood(CEDAR, 2));
    s.cap([1.5, 0.95, 0.0], [1.15, 1.2, 1.1], 0.026, Wood(CEDAR, 2));
    s.cap([1.15, 1.2, 1.08], [1.35, 1.3, 0.2], 0.007, Flat(STRAW));
    ladder(s, 0.85, 1.12, 0.45);
    heap(s, 0.6, 1.72, 0.0, 0.8, fresh, 7);
    heap(s, 1.75, 0.75, 0.0, 0.6, bare, 19);
}

pub(super) fn woodcutters(s: &mut Scene) {
    ground(s, 2.0, EARTH);
    block(s, [0.12, 0.12], [0.95, 0.8], 0.0, 0.46, Wood(rgb(0x9A6E44), 2));
    door_l(s, 0.4, 0.8, 0.0, 0.24, 0.34, DARKWOOD);
    for i in 0..9 {
        let (row, k) = if i < 4 {
            (0, i)
        } else if i < 7 {
            (1, i - 4)
        } else {
            (2, i - 7)
        };
        let (y, z) = (1.2 + k as f32 * 0.16 + row as f32 * 0.08, 0.08 + row as f32 * 0.14);
        log(s, [0.25, y, z], [1.3, y, z], 0.076);
    }
    // A trunk on trestles, half sawn into planks.
    for x in [1.35, 1.75] {
        for d in [-0.1, 0.1] {
            s.cap([x, 0.5 + d * 1.6, 0.0], [x, 0.5 - d * 0.3, 0.3], 0.018, Wood(CEDAR, 2));
        }
    }
    log(s, [1.2, 0.5, 0.36], [1.9, 0.5, 0.36], 0.08);
    for i in 0..4 {
        s.bx(
            [1.5, 0.9 + i as f32 * 0.02, i as f32 * 0.03],
            [1.9, 1.15 + i as f32 * 0.02, 0.025 + i as f32 * 0.03],
            Wood(rgb(0xD0A46C), 0),
        );
    }
    s.cyl(1.6, 1.55, 0.0, 0.14, 0.09, Bark);
    s.cap([1.6, 1.55, 0.16], [1.78, 1.6, 0.34], 0.012, Wood(CEDAR, 2));
    s.bx([1.55, 1.52, 0.12], [1.63, 1.58, 0.2], Metal(BRONZE));
    bush(s, 1.75, 1.8, 0.8, DARKLEAF, 4);
}

pub(super) fn sheepfold(s: &mut Scene) {
    ground(s, 2.0, rgb(0xA9A560));
    block(s, [0.12, 0.12], [0.95, 0.7], 0.0, 0.44, Mudbrick);
    door_l(s, 0.4, 0.7, 0.0, 0.22, 0.32, DARKWOOD);
    fence(s, [0.12, 0.95], [0.12, 1.88]);
    fence(s, [0.12, 1.88], [1.88, 1.88]);
    fence(s, [1.88, 0.2], [1.88, 1.88]);
    fence(s, [1.05, 0.2], [1.88, 0.2]);
    for i in 0..8 {
        let (x, y) = (0.4 + 1.25 * r(i, 11), 0.95 + 0.75 * r(i, 12));
        s.at(r(i, 13) * 6.3, [x, y, 0.0], 1.0, |s| {
            let fleece = if i == 5 { rgb(0x6B5A4A) } else { rgb(0xEDE4D0) };
            for j in 0..6 {
                s.ell(
                    [-0.08 + 0.03 * j as f32, 0.02 * (j % 3) as f32 - 0.02, 0.14 + 0.015 * (j % 2) as f32],
                    [0.06, 0.06, 0.06],
                    Rock(fleece),
                );
            }
            s.ell([0.13, 0.0, 0.18], [0.04, 0.028, 0.03], Clay(rgb(0x5A4636)));
            for (dx, dy) in [(0.06, 0.03), (0.06, -0.03), (-0.06, 0.03), (-0.06, -0.03)] {
                s.cap([dx, dy, 0.1], [dx, dy, 0.0], 0.011, Clay(rgb(0x5A4636)));
            }
        });
    }
    for i in 0..3 {
        s.ell([1.2 + i as f32 * 0.17, 0.42, 0.07], [0.09, 0.08, 0.07], Rock(rgb(0xEDE4D0)));
    }
}

pub(super) fn murex_landing(s: &mut Scene) {
    pier(s, 2.0);
    block(s, [0.15, 0.15], [0.9, 0.75], 0.12, 0.56, Wood(rgb(0xA07C54), 2));
    door_l(s, 0.4, 0.75, 0.12, 0.22, 0.32, PURPLE);
    // Wicker pots on lines, and heaps of spiny shells.
    for i in 0..5 {
        let x = 1.15 + (i % 3) as f32 * 0.27;
        let y = 0.35 + (i / 3) as f32 * 0.3;
        s.cone(x, y, 0.12, 0.3, 0.11, 0.05, Reed(REED, 2));
    }
    for (hx, hy, salt) in [(0.5, 1.35, 1), (1.2, 1.5, 31)] {
        s.cone(hx, hy, 0.12, 0.28, 0.27, 0.04, Rock(rgb(0xD0B8A8)));
        for i in 0..34 {
            let (a, d) = (r(i + salt, 4) * 2.0 * PI, r(i + salt, 5) * 0.26);
            let (x, y, z) = (hx + a.cos() * d, hy + a.sin() * d, 0.14 + (0.26 - d) * 0.6);
            let c = if i % 3 == 0 { rgb(0xB58A9A) } else { rgb(0xD8C4A4) };
            s.ell([x, y, z], [0.045, 0.035, 0.035], Clay(c));
            s.cap([x, y, z], [x + 0.07 * a.sin(), y + 0.06 * a.cos(), z + 0.03], 0.012, Clay(c));
        }
    }
    for y in [1.75, 1.3] {
        basket(s, 1.75, y, 0.12, rgb(0xB58A9A));
    }
    s.at(0.4, [1.6, 1.0, 0.12], 0.35, |s| {
        s.ell([0.0, 0.0, 0.06], [0.5, 0.2, 0.12], Wood(rgb(0x8E6238), 0));
    });
}

pub(super) fn foundry(s: &mut Scene, id: &str) {
    let bronze = id == "foundry";
    workshop(s, if bronze { Plaster(rgb(0xD8B48A)) } else { Mudbrick }, DARKWOOD);
    band(s, [0.12, 0.12], [1.2, 1.0], 0.46, 0.05, if bronze { COPPER } else { IRON });
    furnace(s, 1.45, 0.5, 1.15);
    if bronze {
        furnace(s, 1.6, 1.2, 0.8);
    }
    // Bellows and a heap of charcoal.
    s.ell([1.1, 1.3, 0.08], [0.14, 0.09, 0.07], Clay(rgb(0x7A4B2A)));
    s.cap([1.2, 1.25, 0.08], [1.4, 1.05, 0.08], 0.015, Clay(DARKWOOD));
    heap(s, 0.35, 1.6, 0.0, 0.95, SOOT, 61);
    if bronze {
        heap(s, 0.35, 1.2, 0.0, 0.7, rgb(0x4F9A7C), 71);
        ingots(s, 0.85, 1.55, 0.0, 4, COPPER);
        ingots(s, 1.15, 1.72, 0.0, 3, rgb(0xC9CDCB));
        ingots(s, 1.6, 1.72, 0.0, 5, BRONZE);
    } else {
        heap(s, 0.4, 1.22, 0.0, 0.7, rgb(0x9A4A30), 71);
        heap(s, 1.65, 1.2, 0.0, 0.55, rgb(0x3E3A38), 81);
        anvil(s, 0.95, 1.6);
        for i in 0..4 {
            s.cap([1.35 + i as f32 * 0.09, 1.55, 0.03], [1.35 + i as f32 * 0.09, 1.85, 0.03], 0.028, Metal(IRON));
        }
    }
}

pub(super) fn bronzesmith(s: &mut Scene, id: &str) {
    let bronze = id == "bronzesmith";
    let c = if bronze { BRONZE } else { IRON };
    workshop(s, if bronze { Plaster(rgb(0xE6CDA0)) } else { Plaster(rgb(0xBFA78A)) }, if bronze { BLUE } else { RED });
    // The forge under a chimney, and an awning over the anvil.
    s.bx([1.25, 0.25, 0.0], [1.7, 0.7, 0.24], Ashlar(rgb(0xB59A78), 0.12));
    s.cyl(1.45, 0.45, 0.24, 0.26, 0.13, Glow(rgb(0xF08030)));
    s.bx([1.28, 0.28, 0.24], [1.36, 0.67, 0.7], Ashlar(rgb(0xB59A78), 0.12));
    shade(s, [0.3, 1.0], [1.15, 1.6], 0.56, 0.1, if bronze { OCHRE } else { RED }, WHITE);
    anvil(s, 0.75, 1.45);
    for i in 0..3 {
        shield(s, 1.35 + i as f32 * 0.22, 1.75, 0.11, 1.05, [RED, BLUE, OCHRE][i]);
    }
    if bronze {
        for i in 0..3 {
            s.cone(1.5 + (i % 2) as f32 * 0.2, 1.1 + i as f32 * 0.13, 0.0, 0.13, 0.05, 0.085, Metal(c));
        }
    } else {
        spears(s, 1.45, 1.15, 6);
    }
    ingots(s, 0.35, 1.72, 0.0, 3, c);
}

pub(super) fn weaver(s: &mut Scene) {
    ground(s, 2.0, SAND);
    block(s, [0.12, 0.12], [1.3, 0.9], 0.0, 0.6, Plaster(rgb(0xEAD8B4)));
    band(s, [0.12, 0.12], [1.3, 0.9], 0.46, 0.05, PURPLE);
    door_l(s, 0.3, 0.9, 0.0, 0.24, 0.4, rgb(0x3F8A6B));
    win_r(s, 1.3, 0.4, 0.3);
    // An upright loom with weights.
    for x in [0.75, 1.3] {
        s.cap([x, 1.3, 0.0], [x, 1.14, 0.72], 0.022, Wood(CEDAR, 2));
    }
    s.cap([0.68, 1.15, 0.7], [1.37, 1.15, 0.7], 0.024, Wood(CEDAR, 2));
    s.quad([0.8, 1.16, 0.68], [1.25, 1.16, 0.68], [1.25, 1.22, 0.36], [0.8, 1.22, 0.36], Cloth(RED, OCHRE, 0.09));
    s.quad([0.8, 1.22, 0.36], [1.25, 1.22, 0.36], [1.25, 1.28, 0.1], [0.8, 1.28, 0.1], Cloth(WHITE, LIME, 0.04));
    for i in 0..6 {
        s.ell([0.84 + i as f32 * 0.075, 1.29, 0.08], [0.022, 0.022, 0.03], Clay(TERRA));
    }
    // Dyed lengths on a line.
    for x in [1.5, 1.86] {
        s.cyl(x, 0.4, 0.0, 0.66, 0.016, Wood(CEDAR, 2));
        s.cyl(x, 1.75, 0.0, 0.66, 0.016, Wood(CEDAR, 2));
    }
    for (i, c) in [BLUE, OCHRE, RED].into_iter().enumerate() {
        let y = 0.45 + i as f32 * 0.44;
        s.quad(
            [1.68, y, 0.64],
            [1.68, y + 0.38, 0.64],
            [1.72, y + 0.38, 0.2],
            [1.72, y, 0.2],
            Cloth(c, mul(c, 0.85), 0.1),
        );
    }
    s.cap([1.68, 0.4, 0.65], [1.68, 1.8, 0.65], 0.007, Flat(STRAW));
    for i in 0..4 {
        basket(s, 0.3 + (i % 2) as f32 * 0.2, 1.5 + (i / 2) as f32 * 0.2, 0.0, rgb(0xEDE4D0));
    }
}

/// Long white webs bleach in the sun, for linen is worn undyed.
pub(super) fn linen_weaver(s: &mut Scene) {
    let (white, cream) = (rgb(0xF4EEDC), rgb(0xE2D6B4));
    ground(s, 2.0, rgb(0xA9A860));
    block(s, [0.12, 0.12], [1.2, 0.85], 0.0, 0.58, Plaster(rgb(0xE6D6B0)));
    band(s, [0.12, 0.12], [1.2, 0.85], 0.44, 0.05, BLUE);
    door_l(s, 0.25, 0.85, 0.0, 0.24, 0.4, rgb(0x3F6A9B));
    win_r(s, 1.2, 0.38, 0.3);
    // A loom on the ground, as in Egypt: two beams on pegs, with the web between.
    for x in [0.62, 1.32] {
        s.cap([x, 1.02, 0.09], [x, 1.5, 0.09], 0.024, Wood(CEDAR, 2));
        for y in [1.04, 1.48] {
            s.cyl(x, y, 0.0, 0.14, 0.017, Wood(CEDAR, 2));
        }
    }
    s.quad([0.64, 1.08, 0.1], [1.02, 1.08, 0.1], [1.02, 1.44, 0.1], [0.64, 1.44, 0.1], Cloth(white, cream, 0.06));
    for i in 0..9 {
        let y = 1.1 + 0.04 * i as f32;
        s.cap([1.02, y, 0.1], [1.32, y, 0.1], 0.004, Flat(cream));
    }
    // Webs on the grass, and one on a line.
    for i in 0..2 {
        let y = 1.6 + 0.19 * i as f32;
        s.bx([0.25, y, 0.0], [1.65, y + 0.13, 0.025], Clay([white, cream][i]));
    }
    for y in [0.25, 1.35] {
        s.cyl(1.68, y, 0.0, 0.68, 0.016, Wood(CEDAR, 2));
    }
    s.cap([1.68, 0.25, 0.66], [1.68, 1.35, 0.66], 0.007, Flat(STRAW));
    for i in 0..2 {
        let y = 0.3 + i as f32 * 0.52;
        s.quad(
            [1.68, y, 0.66],
            [1.68, y + 0.46, 0.66],
            [1.73, y + 0.46, 0.14],
            [1.73, y, 0.14],
            Cloth(white, cream, 0.12),
        );
    }
    // Bundles of flax by the wall.
    for i in 0..4 {
        let y = 0.2 + 0.14 * i as f32;
        s.cap([1.3, y, 0.0], [1.23, y, 0.36], 0.042, Reed(rgb(0xCDBE78), 2));
    }
    basket(s, 0.25, 1.15, 0.0, white);
    basket(s, 0.4, 1.38, 0.0, white);
}

/// A robe on a stand, with its arms spread: a purple border, and a fringe of gold.
fn robe(s: &mut Scene, x: f32, y: f32, c: V) {
    s.cyl(x, y, 0.0, 0.62, 0.014, Wood(CEDAR, 2));
    s.cap([x - 0.19, y, 0.55], [x + 0.19, y, 0.55], 0.012, Wood(CEDAR, 2));
    let front = y + 0.03;
    s.quad(
        [x - 0.1, front, 0.57],
        [x + 0.1, front, 0.57],
        [x + 0.15, front, 0.16],
        [x - 0.15, front, 0.16],
        Cloth(c, mul(c, 0.9), 0.07),
    );
    for d in [-1.0f32, 1.0] {
        s.quad(
            [x + 0.08 * d, front, 0.57],
            [x + 0.2 * d, front, 0.55],
            [x + 0.2 * d, front, 0.36],
            [x + 0.1 * d, front, 0.38],
            Cloth(c, PURPLE, 0.05),
        );
    }
    s.bx([x - 0.15, front - 0.004, 0.13], [x + 0.15, front + 0.008, 0.18], Clay(PURPLE));
    s.bx([x - 0.022, front, 0.16], [x + 0.022, front + 0.01, 0.57], Clay(PURPLE));
    for i in 0..8 {
        let fx = x - 0.133 + 0.038 * i as f32;
        s.cap([fx, front, 0.13], [fx, front, 0.095], 0.007, Metal(rgb(0xE0B450)));
    }
}

pub(super) fn robe_maker(s: &mut Scene) {
    ground(s, 2.0, rgb(0xCDB88E));
    block(s, [0.12, 0.12], [1.75, 0.95], 0.0, 0.66, Ashlar(rgb(0xE6D6B2), 0.2));
    band(s, [0.12, 0.12], [1.75, 0.95], 0.5, 0.06, PURPLE);
    merlons(s, [0.12, 0.12], [1.75, 0.95], 0.73, LIME, false);
    door_l(s, 0.8, 0.95, 0.0, 0.28, 0.44, PURPLE);
    win_l(s, 0.35, 0.95, 0.32);
    win_l(s, 1.4, 0.95, 0.32);
    // An awning over the table where they cut and sew.
    for (x, y) in [(0.2, 1.35), (0.2, 1.8), (0.95, 1.35), (0.95, 1.8)] {
        s.cyl(x, y, 0.0, 0.6, 0.017, Wood(CEDAR, 2));
    }
    s.quad([0.14, 1.3, 0.62], [1.01, 1.3, 0.62], [1.01, 1.86, 0.54], [0.14, 1.86, 0.54], Cloth(PURPLE, WHITE, 0.11));
    s.bx([0.28, 1.42, 0.2], [0.88, 1.72, 0.24], Wood(CEDAR, 0));
    for (x, y) in [(0.31, 1.45), (0.85, 1.45), (0.31, 1.69), (0.85, 1.69)] {
        s.cyl(x, y, 0.0, 0.2, 0.018, Wood(CEDAR, 2));
    }
    s.quad([0.34, 1.45, 0.247], [0.7, 1.45, 0.247], [0.7, 1.69, 0.247], [0.34, 1.69, 0.247], Cloth(BLUE, OCHRE, 0.06));
    s.cap([0.76, 1.5, 0.27], [0.76, 1.66, 0.27], 0.03, Clay(PURPLE));
    // The finished robes stand where people pass.
    robe(s, 1.3, 1.25, WHITE);
    robe(s, 1.68, 1.5, BLUE);
    robe(s, 1.3, 1.75, OCHRE);
}

pub(super) fn dyeworks(s: &mut Scene) {
    ground(s, 3.0, rgb(0xB59A78));
    block(s, [0.12, 0.12], [1.7, 0.95], 0.0, 0.58, Plaster(rgb(0xDCC3A0)));
    band(s, [0.12, 0.12], [1.7, 0.95], 0.44, 0.05, PURPLE);
    door_l(s, 1.1, 0.95, 0.0, 0.26, 0.4, PURPLE);
    win_l(s, 0.5, 0.95, 0.3);
    // Rows of vats, from grey broth to full purple.
    for i in 0..9 {
        let (x, y) = (0.45 + (i % 3) as f32 * 0.55, 1.35 + (i / 3) as f32 * 0.52);
        s.cone(x, y, 0.0, 0.2, 0.2, 0.225, Plaster(rgb(0x9A7B60)));
        let c = [rgb(0x8E8A5A), rgb(0x6A5A78), rgb(0x8A2A78)][(i + i / 3) % 3];
        s.cyl(x, y, 0.19, 0.205, 0.19, Clay(c));
    }
    // Wool drying, and the hill of broken shells every dyeworks left behind.
    for x in [2.1, 2.85] {
        s.cyl(x, 0.55, 0.0, 0.75, 0.02, Wood(CEDAR, 2));
    }
    s.cap([2.1, 0.55, 0.73], [2.85, 0.55, 0.73], 0.01, Flat(STRAW));
    for i in 0..3 {
        let x = 2.14 + i as f32 * 0.24;
        let c = [PURPLE, rgb(0x9A3A6A), rgb(0x5A2A78)][i];
        s.quad(
            [x, 0.55, 0.72],
            [x + 0.2, 0.55, 0.72],
            [x + 0.2, 0.62, 0.25],
            [x, 0.62, 0.25],
            Cloth(c, mul(c, 0.8), 0.07),
        );
    }
    s.cone(2.4, 1.95, 0.0, 0.3, 0.42, 0.06, Rock(rgb(0xD0B8A8)));
    for i in 0..90 {
        let (a, d) = (r(i, 4) * 2.0 * PI, r(i, 5).sqrt() * 0.42);
        let z = (0.42 - d) * 0.75;
        let c = [rgb(0xE4D4BA), rgb(0xC8A8A8), rgb(0xB58A9A)][i % 3];
        s.ell([2.4 + a.cos() * d, 1.95 + a.sin() * d, 0.03 + z], [0.05, 0.04, 0.035], Clay(c));
    }
    basket(s, 2.2, 1.2, 0.0, rgb(0xB58A9A));
    basket(s, 2.45, 1.25, 0.0, rgb(0xB58A9A));
}

pub(super) fn mint(s: &mut Scene) {
    ground(s, 2.0, SAND);
    block(s, [0.12, 0.12], [1.3, 1.25], 0.0, 0.72, Ashlar(rgb(0xDCCBA6), 0.16));
    band(s, [0.12, 0.12], [1.3, 1.25], 0.56, 0.06, BLUE);
    merlons(s, [0.12, 0.12], [1.3, 1.25], 0.79, LIME, false);
    door_l(s, 0.55, 1.25, 0.0, 0.26, 0.44, IRON);
    for x in [0.25, 1.0] {
        win_l(s, x, 1.25, 0.32);
    }
    // The cupel hearth where silver is parted from lead.
    furnace(s, 1.55, 0.45, 0.8);
    s.bx([0.3, 1.5, 0.0], [0.95, 1.75, 0.16], Wood(CEDAR, 0));
    for i in 0..12 {
        let (x, y) = (0.36 + (i % 6) as f32 * 0.1, 1.57 + (i / 6) as f32 * 0.1);
        s.cyl(x, y, 0.16, 0.175 + 0.012 * (i % 3) as f32, 0.036, Metal(SILVER));
    }
    // A block, a die and a hammer.
    s.cyl(1.35, 1.6, 0.0, 0.18, 0.09, Bark);
    s.cyl(1.35, 1.6, 0.18, 0.22, 0.04, Metal(IRON));
    s.cap([1.4, 1.65, 0.23], [1.6, 1.75, 0.3], 0.013, Wood(CEDAR, 2));
    s.bx([1.33, 1.6, 0.22], [1.43, 1.68, 0.29], Metal(IRON));
    heap(s, 1.65, 1.1, 0.0, 0.7, rgb(0x9FA8B0), 13);
}

pub(super) fn shipyard(s: &mut Scene) {
    pier(s, 3.0);
    s.bx([0.05, 0.05, 0.1], [2.95, 2.95, 0.125], Dirt(rgb(0xC4A878)));
    block(s, [0.15, 0.15], [1.1, 0.75], 0.12, 0.68, Wood(rgb(0xA07C54), 2));
    door_l(s, 0.45, 0.75, 0.12, 0.3, 0.42, DARKWOOD);
    // A hull on the slip, its ribs showing.
    s.at(PI / 4.0, [1.75, 1.75, 0.16], 1.35, |s| {
        s.cap([-0.75, 0.0, 0.06], [0.75, 0.0, 0.06], 0.03, Wood(CEDAR, 0));
        for i in 0..15 {
            let t = i as f32 / 14.0 * 2.0 - 1.0;
            let w = 0.26 * (1.0 - t.abs().powf(2.4)).max(0.0).sqrt();
            let h = 0.24 + 0.2 * t.abs().powi(3);
            for g in [-1.0, 1.0] {
                s.cap([t * 0.76, 0.0, 0.06], [t * 0.76, g * w * 0.8, 0.12], 0.016, Wood(rgb(0xC09058), 2));
                s.cap([t * 0.76, g * w * 0.8, 0.12], [t * 0.76, g * w, h], 0.016, Wood(rgb(0xC09058), 2));
            }
        }
        for i in 0..14 {
            let f = |i: usize| {
                let t = i as f32 / 14.0 * 2.0 - 1.0;
                (t * 0.76, 0.265 * (1.0 - t.abs().powf(2.4)).max(0.0).sqrt(), 0.24 + 0.2 * t.abs().powi(3))
            };
            let ((x0, w0, h0), (x1, w1, h1)) = (f(i), f(i + 1));
            for g in [-1.0, 1.0] {
                s.cap([x0, g * w0, h0], [x1, g * w1, h1], 0.016, Wood(rgb(0x9A6536), 0));
                if i < 10 {
                    s.quad(
                        [x0, g * w0 * 0.8, 0.1],
                        [x1, g * w1 * 0.8, 0.1],
                        [x1, g * w1, h1 * 0.72],
                        [x0, g * w0, h0 * 0.72],
                        Wood(rgb(0xB07A44), 0),
                    );
                }
            }
        }
        s.cap([0.74, 0.0, 0.4], [0.84, 0.0, 0.66], 0.03, Wood(rgb(0x9A6536), 2));
        s.cap([0.84, 0.0, 0.66], [0.95, 0.0, 0.62], 0.03, Wood(rgb(0x9A6536), 2));
        s.cap([-0.74, 0.0, 0.4], [-0.86, 0.0, 0.64], 0.028, Wood(rgb(0x9A6536), 2));
    });
    for i in 0..5 {
        let y = 0.3 + (i % 3) as f32 * 0.16 + (i / 3) as f32 * 0.08;
        log(s, [1.5, y, 0.2 + (i / 3) as f32 * 0.13], [2.6, y, 0.2 + (i / 3) as f32 * 0.13], 0.07);
    }
    for i in 0..4 {
        s.bx(
            [0.3, 2.35 + i as f32 * 0.02, 0.12 + i as f32 * 0.035],
            [1.1, 2.7 + i as f32 * 0.02, 0.15 + i as f32 * 0.035],
            Wood(rgb(0xD0A46C), 0),
        );
    }
    s.cone(0.4, 1.3, 0.12, 0.34, 0.14, 0.16, Clay(SOOT));
    s.cyl(0.4, 1.3, 0.33, 0.345, 0.14, Clay(rgb(0x1E1814)));
}

pub const ORES: usize = 10;

/// Bare veins of ore in the rock: what a mine must stand on. Five shapes, each
/// in two sizes and tones.
pub fn ore(s: &mut Scene, kind: &str, i: usize) {
    s.seed = i as f32;
    let (c, base) = vein(kind);
    let salt = i * 17 + kind.len() * 31;
    let base = mix(base, STONES[(i + kind.len()) % 5], 0.3);
    let v = |k: usize| r(salt, k);
    let lump = if kind == "silverore" { Metal(c) } else { Rock(c) };
    let boulder = |s: &mut Scene, at: (f32, f32), wide: f32, tall: f32, top: f32, k: usize, shade: V| {
        stone(s, Stone { at, wide, tall, top, salt: salt + k }, shade);
    };
    match i % 5 {
        // A crag with coloured faces.
        0 => crag(s, i + kind.len() * 3, base, c),
        // Beds of rock with the ore lying between them.
        1 => seams(s, (0.48, 0.46), 0.5, 0.5 + 0.25 * v(1), 6, salt, (base, c)),
        // A rock split open, and the ore inside it.
        2 => {
            boulder(s, (0.3, 0.5), 0.33, 0.55 + 0.2 * v(1), 0.55, 1, base);
            boulder(s, (0.52, 0.5), 0.2, 0.4, 0.5, 2, c);
            boulder(s, (0.74, 0.42), 0.29, 0.42 + 0.2 * v(2), 0.55, 3, base);
            boulder(s, (0.54, 0.8), 0.13, 0.16, 0.5, 4, mix(base, c, 0.5));
        }
        // Low knobs of ore that the weather has laid bare.
        3 => {
            for j in 0..6 {
                let at = (0.2 + 0.3 * (j % 3) as f32 + 0.08 * v(j), 0.27 + 0.4 * (j / 3) as f32 + 0.1 * v(j + 9));
                let k = 0.13 + 0.1 * v(j + 20);
                boulder(s, at, k, k * 1.3, 0.55, j, if j % 2 == 0 { c } else { base });
            }
            growth(s, 0.52, 0.52, 0.0, i > 4, salt);
        }
        // A fang of rock with ore about its foot.
        _ => {
            boulder(s, (0.44, 0.42), 0.36, 0.85 + 0.25 * v(1), 0.26, 1, base);
            boulder(s, (0.72, 0.5), 0.2, 0.36, 0.45, 2, c);
            boulder(s, (0.38, 0.76), 0.18, 0.28, 0.5, 3, c);
            boulder(s, (0.7, 0.76), 0.13, 0.17, 0.5, 4, base);
        }
    }
    for j in 0..5 + i % 4 {
        let (x, y) = (0.14 + 0.72 * r(salt + j, 5), 0.82 + 0.13 * r(salt + j, 3));
        let k = 0.03 + 0.03 * r(salt + j, 7);
        s.ell([x, y, k * 0.6], [k, k * 0.9, k * 0.9], lump);
    }
}
