//! Workshops, stores, and what stands along a street.
use super::*;

pub(super) fn potter(s: &mut Scene) {
    ground(s, 2.0, EARTH);
    block(s, [0.15, 0.15], [1.2, 0.95], 0.0, 0.55, Mudbrick);
    door_l(s, 0.7, 0.95, 0.0, 0.22, 0.36, rgb(0x8E4B2C));
    win_r(s, 1.2, 0.4, 0.26);
    // Domed kiln with a glowing mouth.
    s.cone(1.52, 0.55, 0.0, 0.25, 0.33, 0.31, Mudbrick);
    s.ell([1.52, 0.55, 0.25], [0.31, 0.31, 0.3], Clay(rgb(0xB9794E)));
    s.cyl(1.52, 0.55, 0.5, 0.64, 0.07, Mudbrick);
    s.bx([1.42, 0.86, 0.0], [1.62, 0.9, 0.17], Flat(HOLE));
    s.bx([1.455, 0.86, 0.0], [1.585, 0.905, 0.11], Glow(rgb(0xF08A35)));
    shade(s, [0.2, 0.95], [1.15, 1.4], 0.48, 0.08, TERRA, WHITE);
    s.bx([0.3, 1.5, 0.0], [1.15, 1.72, 0.12], Wood(rgb(0xA98B66), 0));
    for i in 0..5 {
        amphora(
            s,
            0.38 + i as f32 * 0.17,
            1.6,
            0.12,
            0.8 + 0.2 * r(i, 1),
            if i % 2 == 0 { TERRA } else { rgb(0xD08A54) },
        );
    }
    for i in 0..7 {
        amphora(
            s,
            1.38 + (i % 3) as f32 * 0.17,
            1.35 + (i / 3) as f32 * 0.18,
            0.0,
            1.05,
            if i % 3 == 0 { rgb(0xA8552F) } else { TERRA },
        );
    }
    for i in 0..4 {
        amphora(s, 0.35 + i as f32 * 0.2, 0.3 + 0.1 * r(i, 6), 0.56, 0.75, TERRA);
    }
}

pub(super) fn oil_press(s: &mut Scene) {
    ground(s, 2.0, EARTH);
    block(s, [0.15, 0.15], [1.35, 0.95], 0.0, 0.58, Plaster(rgb(0xE8D5B0)));
    door_l(s, 0.85, 0.95, 0.0, 0.24, 0.4, rgb(0x5D7A3A));
    win_l(s, 0.4, 0.95, 0.3);
    win_r(s, 1.35, 0.45, 0.28);
    // Crushing basin with a roller, and a beam press.
    s.cyl(1.35, 1.45, 0.0, 0.16, 0.38, Ashlar(LIME, 0.09));
    s.cyl(1.35, 1.45, 0.15, 0.172, 0.31, Clay(rgb(0x5B5E2B)));
    s.cyl(1.35, 1.45, 0.1, 0.42, 0.04, Wood(CEDAR, 2));
    s.ell([1.2, 1.58, 0.28], [0.06, 0.13, 0.13], Rock(rgb(0xB3A58C)));
    s.cap([1.35, 1.45, 0.3], [0.9, 1.84, 0.3], 0.02, Wood(CEDAR, 2));
    s.bx([0.3, 1.25, 0.0], [0.55, 1.5, 0.2], Ashlar(LIME, 0.1));
    for i in 0..3 {
        s.cyl(0.425, 1.375, 0.2 + i as f32 * 0.05, 0.245 + i as f32 * 0.05, 0.11, Reed(STRAW, 2));
    }
    s.cap([0.425, 1.1, 0.4], [0.425, 1.85, 0.34], 0.028, Wood(CEDAR, 2));
    s.ell([0.425, 1.8, 0.16], [0.08, 0.08, 0.1], Rock(rgb(0xB3A58C)));
    for i in 0..4 {
        amphora(s, 1.55 + (i % 2) as f32 * 0.16, 0.75 + (i / 2) as f32 * 0.17, 0.0, 1.05, rgb(0xC98B4B));
    }
    basket(s, 0.75, 1.75, 0.0, rgb(0x55602C));
}

pub(super) fn granary(s: &mut Scene, stage: usize) {
    ground(s, 3.0, SAND);
    s.bx([0.12, 0.12, 0.0], [2.88, 2.88, 0.12], Ashlar(LIME, 0.12));
    // Four domed silos round a covered hall.
    for (i, (x, y)) in [(0.75, 0.75), (2.2, 0.75), (0.75, 2.2)].into_iter().enumerate() {
        s.cyl(x, y, 0.1, 0.78, 0.52, Plaster(rgb(0xEBD9B6)));
        s.ell([x, y, 0.78], [0.52, 0.52, 0.42], Plaster(rgb(0xF0E1C4)));
        s.cyl(x, y, 1.17, 1.23, 0.1, Wood(CEDAR, 0));
        s.bx([x - 0.1, y + 0.4, 0.42], [x + 0.1, y + 0.54, 0.62], Wood(CEDAR, 0));
        s.cyl(x, y, 0.62, 0.67, 0.53, Flat(if i == 1 { BLUE } else { TERRA }));
    }
    s.bx([1.35, 1.35, 0.12], [2.75, 2.75, 0.16], Ashlar(SAND, 0.18));
    for (x, y) in [(1.45, 1.45), (2.65, 1.45), (1.45, 2.65), (2.65, 2.65)] {
        s.cyl(x, y, 0.12, 0.72, 0.035, Wood(CEDAR, 2));
    }
    // Grain and baskets by how full it is; the roof stays off the front.
    let heaps = [0, 3, 6, 9][stage.min(3)];
    for i in 0..heaps {
        let (x, y) = (1.65 + (i % 3) as f32 * 0.36, 1.65 + (i / 3) as f32 * 0.36);
        match i % 3 {
            0 => {
                s.cone(x, y, 0.16, 0.32, 0.17, 0.02, Clay(rgb(0xE2BC5E)));
            }
            1 => {
                basket(s, x - 0.08, y, 0.16, rgb(0xA9B4B4));
                basket(s, x + 0.09, y + 0.05, 0.16, rgb(0xEFE3B8));
            }
            _ => {
                sack(s, x - 0.06, y, 0.16, rgb(0xCDB588));
                sack(s, x + 0.08, y + 0.04, 0.16, rgb(0xBFA270));
                sack(s, x, y, 0.27, rgb(0xCDB588));
            }
        }
    }
    s.quad([1.38, 1.38, 0.78], [2.72, 1.38, 0.78], [2.72, 1.8, 0.72], [1.38, 1.8, 0.72], Reed(STRAW, 1));
}

pub(super) fn storehouse(s: &mut Scene, stage: usize) {
    ground(s, 3.0, EARTH);
    s.bx([0.08, 0.08, 0.0], [2.92, 2.92, 0.05], Ashlar(SAND, 0.22));
    block(s, [0.12, 0.12], [1.0, 1.0], 0.0, 0.72, Plaster(rgb(0xEAD8B4)));
    block(s, [0.18, 0.18], [0.7, 0.7], 0.72, 1.05, Plaster(rgb(0xEAD8B4)));
    door_l(s, 0.42, 1.0, 0.0, 0.26, 0.46, rgb(0x7A4527));
    win_r(s, 1.0, 0.5, 0.36);
    s.cap([0.3, 0.3, 1.1], [0.3, 0.3, 1.6], 0.016, Wood(CEDAR, 2));
    s.quad([0.3, 0.3, 1.58], [0.62, 0.36, 1.55], [0.6, 0.36, 1.38], [0.3, 0.3, 1.4], Cloth(RED, RED, 1.0));
    // Eight open bays; stock fills them one by one (stages 0 to 8).
    for i in 0..8 {
        let k = i + 1;
        let (bx, by) = ((k % 3) as f32, (k / 3) as f32);
        s.bx([bx + 0.1, by + 0.1, 0.05], [bx + 0.9, by + 0.9, 0.085], Wood(rgb(0xB08A5C), 0));
        if i >= stage {
            continue;
        }
        match i % 4 {
            0 | 2 => {
                for j in 0..16 {
                    amphora(
                        s,
                        bx + 0.2 + (j % 4) as f32 * 0.19,
                        by + 0.2 + (j / 4) as f32 * 0.19,
                        0.085,
                        1.15,
                        if (i + j) % 3 == 0 { rgb(0xA8552F) } else { TERRA },
                    );
                }
            }
            1 => {
                for j in 0..12 {
                    let (a, b, c) = ((j % 3) as f32, (j / 3 % 2) as f32, (j / 6) as f32);
                    s.ell(
                        [bx + 0.25 + a * 0.24, by + 0.32 + b * 0.32, 0.15 + c * 0.14],
                        [0.13, 0.15, 0.08],
                        Clay(rgb(0xAE6A45)),
                    );
                }
            }
            _ => {
                for j in 0..4 {
                    crate_(s, bx + 0.16 + (j % 2) as f32 * 0.36, by + 0.16 + (j / 2) as f32 * 0.36, 0.085, 0.3);
                }
                crate_(s, bx + 0.33, by + 0.33, 0.325, 0.3);
            }
        }
    }
}

pub(super) fn bazaar(s: &mut Scene) {
    ground(s, 2.0, SAND);
    s.bx([0.08, 0.08, 0.0], [1.92, 1.92, 0.03], Ashlar(SAND, 0.2));
    let stall = |s: &mut Scene, x: f32, y: f32, c: V, goods: usize| {
        s.bx([x, y + 0.35, 0.03], [x + 0.75, y + 0.58, 0.22], Wood(rgb(0xA98B66), 0));
        shade(s, [x - 0.04, y], [x + 0.79, y + 0.66], 0.68, 0.14, c, WHITE);
        for dx in [0.0, 0.75] {
            s.cyl(x + dx, y + 0.02, 0.0, 0.67, 0.016, Wood(CEDAR, 2));
        }
        for i in 0..5 {
            let gx = x + 0.09 + i as f32 * 0.145;
            match goods {
                0 => s.ell([gx, y + 0.46, 0.24], [0.05, 0.08, 0.02], Metal(rgb(0xA9B4B4))),
                1 => amphora(s, gx, y + 0.46, 0.22, 0.72, if i % 2 == 0 { TERRA } else { OCHRE }),
                2 => s.ell([gx, y + 0.46, 0.25], [0.055, 0.055, 0.04], Clay(rgb(0xE8D8A0))),
                _ => s.cone(gx, y + 0.46, 0.22, 0.32, 0.065, 0.01, Clay([OCHRE, RED, STRAW][i % 3])),
            }
        }
    };
    stall(s, 0.18, 0.12, RED, 1);
    stall(s, 1.08, 0.12, BLUE, 3);
    stall(s, 0.18, 1.05, OCHRE, 0);
    stall(s, 1.08, 1.05, PURPLE, 2);
    basket(s, 1.0, 1.82, 0.03, OCHRE);
    basket(s, 0.95, 0.92, 0.03, TERRA);
    amphora(s, 1.82, 1.84, 0.03, 0.9, TERRA);
}

/// A hall on columns, open to the street, with purple, bronze and jars of oil.
pub(super) fn luxury_market(s: &mut Scene) {
    ground(s, 2.0, SAND);
    s.bx([0.06, 0.06, 0.0], [1.94, 1.94, 0.06], Ashlar(WHITE, 0.3));
    block(s, [0.14, 0.14], [1.86, 0.72], 0.06, 0.86, Plaster(rgb(0xF0E4CC)));
    s.bx([0.12, 0.7, 0.62], [1.88, 0.735, 0.72], Plaster(PURPLE));
    door_l(s, 0.9, 0.72, 0.06, 0.24, 0.4, PURPLE);
    for x in [0.2, 0.72, 1.28, 1.8] {
        column(s, x, 1.18, 0.06, 0.72, 0.045);
    }
    s.bx([0.12, 1.12, 0.72], [1.88, 1.24, 0.8], Ashlar(WHITE, 0.4));
    shade(s, [0.14, 0.72], [1.86, 1.16], 0.8, 0.04, PURPLE, rgb(0xE8C45A));
    // Counters under the roof: bronze to the left, rolls of cloth to the right.
    for (x, w) in [(0.2, 0.6), (1.22, 0.6)] {
        s.bx([x, 0.98, 0.06], [x + w, 1.16, 0.24], Wood(CEDAR, 0));
    }
    for i in 0..5 {
        let x = 0.26 + 0.12 * i as f32;
        s.cone(x, 1.07, 0.24, 0.33, 0.02, 0.045, Metal(rgb(0xC98A3C)));
    }
    for i in 0..5 {
        let (x, c) = (1.28 + 0.12 * i as f32, [PURPLE, rgb(0xB5406A), WHITE][i % 3]);
        s.cap([x, 1.0, 0.275], [x, 1.14, 0.275], 0.04, Clay(c));
    }
    // In front, a carpet with bowls, and jars of oil.
    s.bx([0.62, 1.42, 0.06], [1.38, 1.8, 0.07], Clay(rgb(0x9A2F4A)));
    s.bx([0.67, 1.47, 0.07], [1.33, 1.75, 0.075], Clay(rgb(0xE3B95A)));
    for (x, y) in [(0.8, 1.6), (1.0, 1.55), (1.2, 1.62)] {
        s.cone(x, y, 0.075, 0.14, 0.03, 0.07, Metal(rgb(0xC98A3C)));
    }
    for (x, y) in [(0.24, 1.5), (0.36, 1.62), (0.22, 1.74), (1.72, 1.5), (1.62, 1.66), (1.76, 1.76)] {
        amphora(s, x, y, 0.06, 0.95, if y > 1.6 { TERRA } else { OCHRE });
    }
}

pub(super) fn dock(s: &mut Scene) {
    pier(s, 3.0);
    block(s, [0.2, 0.2], [1.5, 1.15], 0.12, 0.72, Plaster(rgb(0xEAD8B4)));
    block(s, [0.25, 0.25], [0.8, 0.8], 0.72, 1.1, Plaster(rgb(0xEAD8B4)));
    door_l(s, 0.7, 1.15, 0.12, 0.3, 0.42, BLUE);
    win_r(s, 1.5, 0.55, 0.4);
    // A crane for the cargo.
    s.cap([2.35, 0.9, 0.12], [2.35, 0.9, 1.15], 0.045, Wood(CEDAR, 2));
    s.cap([2.35, 0.9, 1.1], [2.75, 1.55, 1.45], 0.03, Wood(CEDAR, 2));
    s.cap([2.35, 0.9, 1.1], [2.1, 0.5, 0.9], 0.03, Wood(CEDAR, 2));
    s.cap([2.75, 1.55, 1.45], [2.75, 1.55, 0.75], 0.008, Flat(STRAW));
    crate_(s, 2.63, 1.43, 0.52, 0.26);
    for i in 0..12 {
        amphora(
            s,
            0.35 + (i % 4) as f32 * 0.18,
            1.75 + (i / 4) as f32 * 0.18,
            0.12,
            1.15,
            if i % 3 == 0 { rgb(0xA8552F) } else { TERRA },
        );
    }
    for i in 0..4 {
        crate_(s, 1.4 + (i % 2) as f32 * 0.32, 1.9 + (i / 2) as f32 * 0.32, 0.12, 0.28);
    }
    crate_(s, 1.55, 2.05, 0.35, 0.28);
    for i in 0..3 {
        sack(s, 1.9 + i as f32 * 0.13, 0.4, 0.12, rgb(0xCDB588));
    }
    for (x, y) in [(0.1, 2.9), (1.5, 2.9), (2.9, 2.9), (2.9, 1.5), (2.9, 0.1)] {
        s.cyl(x, y, -0.1, 0.36, 0.045, Bark);
    }
}

pub(super) fn watchpost(s: &mut Scene) {
    ground(s, 1.0, EARTH);
    block(s, [0.18, 0.18], [0.82, 0.82], 0.0, 0.95, Ashlar(rgb(0xDCC59C), 0.12));
    door_l(s, 0.38, 0.82, 0.0, 0.2, 0.36, rgb(0x8E3A2A));
    win_r(s, 0.82, 0.45, 0.55);
    for (x, y) in [(0.22, 0.22), (0.78, 0.22), (0.22, 0.78), (0.78, 0.78)] {
        s.cyl(x, y, 0.95, 1.38, 0.022, Wood(CEDAR, 2));
    }
    s.quad([0.1, 0.5, 1.55], [0.9, 0.5, 1.55], [0.9, 0.08, 1.34], [0.1, 0.08, 1.34], Reed(REED, 1));
    s.quad([0.1, 0.5, 1.55], [0.9, 0.5, 1.55], [0.9, 0.92, 1.34], [0.1, 0.92, 1.34], Reed(REED, 1));
    for i in 0..3 {
        s.cone(0.88, 0.3 + i as f32 * 0.17, 0.0, 0.12, 0.05, 0.065, Reed(REED, 2));
    }
}

pub(super) fn mason(s: &mut Scene) {
    ground(s, 1.0, SAND);
    block(s, [0.12, 0.12], [0.7, 0.6], 0.0, 0.48, Mudbrick);
    door_l(s, 0.32, 0.6, 0.0, 0.18, 0.33, DARKWOOD);
    for i in 0..5 {
        let (a, z) = ((i % 3) as f32, (i / 3) as f32);
        s.bx(
            [0.12 + a * 0.2 + z * 0.1, 0.74, z * 0.1],
            [0.3 + a * 0.2 + z * 0.1, 0.9, 0.1 + z * 0.1],
            Ashlar(LIME, 0.3),
        );
    }
    for i in 0..3 {
        s.cap([0.82 + i as f32 * 0.045, 0.15, 0.03], [0.82 + i as f32 * 0.045, 0.85, 0.03], 0.024, Wood(CEDAR, 2));
    }
    s.cap([0.78, 0.5, 0.0], [0.72, 0.4, 0.55], 0.012, Wood(CEDAR, 2));
}

pub(super) fn healer(s: &mut Scene) {
    ground(s, 2.0, SAND);
    block(s, [0.15, 0.15], [1.4, 1.05], 0.0, 0.62, Plaster(WHITE));
    block(s, [0.15, 0.15], [0.8, 0.8], 0.62, 1.05, Plaster(WHITE));
    s.bx([0.14, 1.04, 0.5], [1.41, 1.062, 0.56], Flat(rgb(0x3F8A6B)));
    s.bx([1.39, 0.14, 0.5], [1.412, 1.06, 0.56], Flat(rgb(0x3F8A6B)));
    door_l(s, 0.85, 1.05, 0.0, 0.24, 0.42, rgb(0x3F8A6B));
    win_l(s, 0.4, 1.05, 0.28);
    win_r(s, 1.4, 0.5, 0.28);
    shade(s, [0.65, 1.05], [1.3, 1.45], 0.5, 0.08, rgb(0x3F8A6B), WHITE);
    // Physic garden.
    for i in 0..12 {
        let (x, y) = (0.3 + (i % 6) as f32 * 0.26, 1.62 + (i / 6) as f32 * 0.2);
        bush(s, x, y, 0.6, if i % 3 == 0 { rgb(0x8AA35A) } else { LEAF }, i);
    }
    flowers(s, 1.65, 0.5, rgb(0xB58AD0), 2);
    flowers(s, 1.65, 0.9, rgb(0xF0E0A0), 3);
    for i in 0..3 {
        amphora(s, 1.55 + i as f32 * 0.13, 1.25, 0.0, 0.75, rgb(0xD9C6A0));
    }
}

pub(super) fn shrine(s: &mut Scene) {
    ground(s, 1.0, SAND);
    s.bx([0.15, 0.15, 0.0], [0.85, 0.85, 0.08], Ashlar(LIME, 0.2));
    s.bx([0.22, 0.22, 0.08], [0.72, 0.72, 0.15], Ashlar(LIME, 0.2));
    s.bx([0.25, 0.25, 0.15], [0.69, 0.4, 0.66], Ashlar(LIME, 0.14));
    s.bx([0.25, 0.25, 0.15], [0.35, 0.66, 0.66], Ashlar(LIME, 0.14));
    s.cyl(0.63, 0.62, 0.15, 0.62, 0.035, Ashlar(WHITE, 0.4));
    s.bx([0.21, 0.21, 0.64], [0.73, 0.72, 0.74], Ashlar(WHITE, 0.3));
    s.cone(0.5, 0.52, 0.15, 0.42, 0.09, 0.05, Rock(rgb(0x5C5348)));
    s.ell([0.5, 0.52, 0.47], [0.06; 3], Metal(GOLD));
    s.cone(0.72, 0.82, 0.08, 0.2, 0.03, 0.055, Metal(rgb(0xB5803A)));
    s.ell([0.72, 0.82, 0.22], [0.03, 0.03, 0.05], Glow(rgb(0xF5B050)));
    flowers(s, 0.24, 0.84, RED, 6);
}

pub(super) fn temple_melqart(s: &mut Scene) {
    ground(s, 3.0, SAND);
    let w = Ashlar(LIME, 0.17);
    s.bx([0.08, 0.08, 0.0], [2.92, 2.92, 0.1], Ashlar(SAND, 0.2));
    s.bx([0.3, 0.2, 0.1], [2.5, 2.35, 0.24], w);
    for i in 0..3 {
        s.bx([0.85, 2.35, 0.1], [1.95, 2.45 + i as f32 * 0.1, 0.24 - i as f32 * 0.045], Ashlar(WHITE, 0.3));
    }
    // Hall, porch and two free-standing pillars, after the Levantine plan.
    s.bx([0.42, 0.3, 0.24], [2.38, 1.65, 1.35], w);
    s.bx([0.36, 0.24, 1.33], [2.44, 1.71, 1.45], Ashlar(WHITE, 0.3));
    s.bx([0.5, 0.38, 1.44], [2.3, 1.57, 1.462], MudRoof);
    let mut x = 0.4;
    while x < 2.4 {
        s.bx([x, 1.64, 1.45], [x + 0.11, 1.71, 1.56], Ashlar(WHITE, 0.3));
        x += 0.19;
    }
    let mut y = 0.28;
    while y < 1.65 {
        s.bx([2.37, y, 1.45], [2.44, y + 0.11, 1.56], Ashlar(WHITE, 0.3));
        y += 0.19;
    }
    s.bx([0.42, 1.65, 0.24], [0.75, 2.2, 1.12], w);
    s.bx([2.05, 1.65, 0.24], [2.38, 2.2, 1.12], w);
    s.bx([0.37, 1.65, 1.1], [2.43, 2.25, 1.2], Ashlar(WHITE, 0.3));
    s.bx([1.12, 1.63, 0.24], [1.68, 1.68, 0.95], Wood(CEDAR, 0));
    for i in 0..2 {
        s.bx([1.16 + i as f32 * 0.26, 1.66, 0.24], [1.38 + i as f32 * 0.26, 1.69, 0.9], Metal(rgb(0xC08A3A)));
    }
    for x in [0.98, 1.82] {
        s.cyl(x, 2.32, 0.24, 1.42, 0.085, Metal(if x < 1.0 { GOLD } else { rgb(0x3F9A78) }));
        s.cone(x, 2.32, 1.42, 1.56, 0.085, 0.15, Metal(rgb(0xD9A53A)));
        s.cyl(x, 2.32, 0.24, 0.32, 0.13, Ashlar(WHITE, 0.4));
    }
    s.bx([0.4, 1.64, 1.0], [2.4, 1.665, 1.06], Flat(PURPLE));
    s.bx([2.375, 0.3, 1.0], [2.4, 1.66, 1.06], Flat(PURPLE));
    for y in [0.55, 1.05] {
        win_r(s, 2.38, y, 0.7);
    }
    // Altar, basin and palms.
    s.bx([1.2, 2.62, 0.1], [1.5, 2.85, 0.3], Ashlar(WHITE, 0.2));
    s.ell([1.35, 2.73, 0.33], [0.06, 0.05, 0.08], Glow(rgb(0xF5B050)));
    palm(s, 2.7, 0.4, 1.35, 61);
    palm(s, 2.72, 2.68, 1.2, 62);
    flowers(s, 0.3, 2.65, RED, 11);
    flowers(s, 2.72, 1.6, rgb(0xE7C6D8), 12);
}

pub(super) fn theatre(s: &mut Scene) {
    ground(s, 2.0, SAND);
    s.cyl(0.9, 0.9, 0.0, 0.16, 0.68, Ashlar(LIME, 0.1));
    s.cyl(0.9, 0.9, 0.16, 0.19, 0.62, Wood(rgb(0xB48A5A), 0));
    for i in 0..4 {
        let x = 0.35 + i as f32 * 0.36;
        s.cyl(x, 0.3, 0.1, 0.85, 0.024, Wood(CEDAR, 2));
    }
    s.quad([0.3, 0.3, 0.86], [1.48, 0.3, 0.86], [1.4, 0.75, 0.74], [0.38, 0.75, 0.74], Cloth(PURPLE, OCHRE, 0.24));
    s.quad([0.36, 0.3, 0.84], [1.42, 0.3, 0.84], [1.42, 0.29, 0.2], [0.36, 0.29, 0.2], Cloth(RED, rgb(0x8E2A20), 0.2));
    // A lyre on its stand and a drum.
    s.cap([0.72, 0.9, 0.19], [0.66, 0.9, 0.5], 0.018, Wood(GOLD, 2));
    s.cap([0.88, 0.9, 0.19], [0.94, 0.9, 0.5], 0.018, Wood(GOLD, 2));
    s.cap([0.62, 0.9, 0.48], [0.98, 0.9, 0.48], 0.014, Wood(CEDAR, 2));
    s.ell([0.8, 0.9, 0.23], [0.12, 0.04, 0.06], Wood(CEDAR, 0));
    s.cyl(1.2, 1.0, 0.19, 0.32, 0.1, Wood(RED, 2));
    s.cyl(1.2, 1.0, 0.32, 0.33, 0.1, Clay(WHITE));
    for i in 0..3 {
        s.bx([0.3 + i as f32 * 0.5, 1.7, 0.0], [0.65 + i as f32 * 0.5, 1.82, 0.1], Wood(CEDAR, 0));
    }
    flowers(s, 1.75, 0.35, RED, 14);
    palm(s, 1.75, 1.15, 1.0, 15);
}

pub(super) fn counting_house(s: &mut Scene) {
    ground(s, 2.0, SAND);
    block(s, [0.15, 0.15], [1.6, 1.3], 0.0, 0.68, Ashlar(rgb(0xE4D2AC), 0.14));
    block(s, [0.6, 0.15], [1.6, 0.85], 0.68, 1.18, Plaster(WHITE));
    s.bx([0.59, 0.84, 1.06], [1.61, 0.862, 1.13], Flat(BLUE));
    s.bx([1.59, 0.14, 1.06], [1.612, 0.86, 1.13], Flat(BLUE));
    door_l(s, 0.75, 1.3, 0.0, 0.28, 0.46, rgb(0x2F5C86));
    for x in [0.62, 1.16] {
        column(s, x, 1.42, 0.0, 0.56, 0.045);
    }
    s.bx([0.55, 1.28, 0.55], [1.23, 1.5, 0.62], Ashlar(WHITE, 0.3));
    win_l(s, 0.3, 1.3, 0.34);
    win_r(s, 1.6, 0.4, 0.34);
    win_r(s, 1.6, 0.85, 0.34);
    win_l(s, 0.95, 0.85, 0.86);
    win_r(s, 1.6, 0.4, 0.86);
    // The great scale that weighs the silver.
    s.cyl(1.72, 1.62, 0.0, 0.52, 0.02, Metal(rgb(0xB5803A)));
    s.cap([1.52, 1.62, 0.5], [1.92, 1.62, 0.5], 0.012, Metal(rgb(0xB5803A)));
    for x in [1.52, 1.92] {
        s.cap([x, 1.62, 0.5], [x, 1.62, 0.28], 0.004, Flat(STRAW));
        s.cone(x, 1.62, 0.25, 0.29, 0.03, 0.08, Metal(GOLD));
    }
    flowers(s, 0.3, 1.6, rgb(0xF0E0A0), 16);
}

pub(super) fn paving(s: &mut Scene, stage: usize) {
    s.bx([0.0, 0.0, 0.0], [1.0, 1.0, 0.03], Ashlar(WHITE, 0.24));
    if stage == 1 {
        s.cyl(0.5, 0.5, 0.03, 0.034, 0.3, Flat(TERRA));
        s.cyl(0.5, 0.5, 0.034, 0.037, 0.2, Flat(WHITE));
        s.cyl(0.5, 0.5, 0.037, 0.04, 0.09, Flat(BLUE));
    }
}

pub(super) fn statue(s: &mut Scene) {
    ground(s, 1.0, SAND);
    s.bx([0.1, 0.1, 0.0], [0.9, 0.9, 0.06], Ashlar(LIME, 0.2));
    s.bx([0.22, 0.28, 0.06], [0.78, 0.72, 0.3], Ashlar(WHITE, 0.24));
    let c = Rock(rgb(0xD8C49C));
    // A seated lion, looking down the street to the left.
    s.at(PI / 2.0, [0.5, 0.5, 0.3], 1.0, |s| {
        s.ell([-0.06, 0.0, 0.13], [0.17, 0.1, 0.12], c);
        s.ell([0.06, 0.0, 0.22], [0.1, 0.09, 0.17], c);
        s.ell([0.1, 0.0, 0.42], [0.12, 0.12, 0.13], Rock(rgb(0xC09A5C)));
        s.ell([0.17, 0.0, 0.42], [0.08, 0.075, 0.08], c);
        for y in [-0.06, 0.06] {
            s.cap([0.14, y, 0.2], [0.17, y, 0.02], 0.032, c);
            s.ell([0.2, y, 0.02], [0.05, 0.035, 0.025], c);
            s.ell([0.08, y * 1.3, 0.52], [0.025; 3], c);
        }
    });
}

/// A boundary post with the raised hand on it, and stones at the other
/// corners, so that it bars a road the same whichever way that runs.
pub(super) fn gatepost(s: &mut Scene) {
    for (x, y) in [(0.13, 0.87), (0.87, 0.13), (0.87, 0.87)] {
        s.cone(x, y, 0.0, 0.2, 0.07, 0.06, Ashlar(LIME, 0.4));
        s.ell([x, y, 0.2], [0.062, 0.062, 0.05], Clay(RED));
    }
    let (x, y, k) = (0.17, 0.17, 0.13);
    s.bx([x - k - 0.04, y - k - 0.04, 0.0], [x + k + 0.04, y + k + 0.04, 0.1], Ashlar(LIME, 0.2));
    s.bx([x - k, y - k, 0.1], [x + k, y + k, 0.98], Rock(rgb(0xEFE2C4)));
    s.bx([x - k - 0.012, y - k - 0.012, 0.86], [x + k + 0.012, y + k + 0.012, 0.95], Plaster(RED));
    s.bx([x - k - 0.04, y - k - 0.04, 0.98], [x + k + 0.04, y + k + 0.04, 1.04], Ashlar(WHITE, 0.4));
    s.cone(x, y, 1.04, 1.24, 0.13, 0.01, Metal(GOLD));
    // A palm and five fingers on each of the two faces in view.
    for side in 0..2 {
        let at = |u: f32, z: f32| if side == 0 { [x + u, y + k, z] } else { [x + k, y - u, z] };
        let flat = |r: f32, h: f32| if side == 0 { [r, 0.014, h] } else { [0.014, r, h] };
        s.ell(at(0.0, 0.5), flat(0.062, 0.075), Clay(RED));
        for (u, h) in [(-0.045, 0.66), (-0.015, 0.7), (0.016, 0.69), (0.046, 0.64)] {
            s.cap(at(u, 0.54), at(u * 1.25, h), 0.013, Clay(RED));
        }
        s.cap(at(0.05, 0.48), at(0.095, 0.56), 0.013, Clay(RED));
    }
}

pub(super) fn rubble(s: &mut Scene, stage: usize) {
    for i in 0..16 {
        let (x, y) = (0.15 + 0.7 * r(i, 60 + stage), 0.15 + 0.7 * r(i, 70 + stage));
        s.at(r(i, 80) * 6.0, [x, y, 0.0], 1.0, |s| {
            let k = 0.05 + 0.08 * r(i, 90);
            s.bx(
                [-k, -k * 0.7, 0.0],
                [k, k * 0.7, k * (0.8 + r(i, 95))],
                if i % 3 == 0 { Mudbrick } else { Dirt(rgb(0x8E7B64)) },
            );
        });
    }
    for i in 0..3 {
        s.cap([0.2 + 0.25 * i as f32, 0.2, 0.05], [0.45 + 0.2 * i as f32, 0.8, 0.18], 0.025, Flat(rgb(0x3A2C22)));
    }
}
