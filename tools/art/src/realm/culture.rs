//! Temples, and the places for games, letters, music and banquets.
use super::*;

pub(super) fn dove(s: &mut Scene, x: f32, y: f32, z: f32) {
    s.ell([x, y, z + 0.03], [0.04, 0.025, 0.025], Clay(WHITE));
    s.ell([x + 0.035, y, z + 0.055], [0.018; 3], Clay(WHITE));
}

/// A standing stone that stood for a god.
pub(super) fn betyl(s: &mut Scene, x: f32, y: f32, z: f32, h: f32) {
    s.bx([x - 0.13, y - 0.1, z], [x + 0.13, y + 0.1, z + 0.06], Ashlar(WHITE, 0.3));
    s.cone(x, y, z + 0.06, z + h * 0.8, 0.09, 0.065, Rock(STONE));
    s.ell([x, y, z + h * 0.8], [0.065, 0.065, 0.08], Rock(STONE));
}

/// The common form of the smaller temples: a court, a porch and a hall.
pub(super) fn temple(s: &mut Scene, paint: V, second: V, leaf: V) {
    ground(s, 3.0, SAND);
    let w = Ashlar(LIME, 0.17);
    s.bx([0.08, 0.08, 0.0], [2.92, 2.92, 0.09], Ashlar(SAND, 0.2));
    s.bx([0.25, 0.2, 0.09], [2.35, 2.0, 0.2], w);
    for i in 0..3 {
        s.bx([0.85, 2.0, 0.09], [1.75, 2.1 + i as f32 * 0.09, 0.2 - i as f32 * 0.036], Ashlar(WHITE, 0.3));
    }
    s.bx([0.35, 0.28, 0.2], [2.25, 1.45, 1.2], w);
    s.bx([0.3, 0.23, 1.18], [2.3, 1.5, 1.29], Ashlar(WHITE, 0.3));
    s.bx([0.42, 0.35, 1.28], [2.18, 1.38, 1.3], MudRoof);
    merlons(s, [0.3, 0.23], [2.3, 1.5], 1.29, WHITE, false);
    band(s, [0.35, 0.28], [2.25, 1.45], 0.98, 0.07, paint);
    band(s, [0.35, 0.28], [2.25, 1.45], 0.9, 0.03, second);
    for x in [0.5, 1.02, 1.58, 2.1] {
        column(s, x, 1.88, 0.2, 0.98, 0.06);
    }
    s.bx([0.38, 1.45, 0.97], [2.22, 1.98, 1.07], Ashlar(WHITE, 0.3));
    s.bx([0.38, 1.97, 0.99], [2.225, 1.99, 1.05], Flat(paint));
    s.bx([2.21, 1.45, 0.99], [2.232, 1.99, 1.05], Flat(paint));
    s.bx([1.1, 1.44, 0.2], [1.5, 1.47, 0.82], Wood(leaf, 0));
    for y in [0.5, 0.95] {
        win_r(s, 2.25, y, 0.62);
    }
}

pub(super) fn temple_astarte(s: &mut Scene) {
    temple(s, rgb(0xC0506A), GOLD, rgb(0x9A3A52));
    // Doves, a basin with fish and a small grove.
    s.cyl(0.6, 2.55, 0.09, 0.22, 0.27, Ashlar(WHITE, 0.2));
    s.cyl(0.6, 2.55, 0.2, 0.225, 0.22, Water);
    for (x, y, z) in [(0.8, 2.5, 0.22), (1.35, 2.75, 0.32), (0.7, 1.45, 1.42), (1.7, 1.46, 1.42), (2.25, 0.9, 1.42)] {
        dove(s, x, y, z);
    }
    s.bx([1.18, 2.62, 0.09], [1.5, 2.85, 0.32], Ashlar(WHITE, 0.2));
    fire(s, 1.28, 2.72, 0.32);
    for (i, (x, y)) in [(2.65, 0.4), (2.65, 1.15), (2.6, 2.6)].into_iter().enumerate() {
        olive(s, x, y, 1.0, 51 + i);
    }
    for i in 0..4 {
        flowers(s, 2.0 + i as f32 * 0.16, 2.75, [RED, rgb(0xE7C6D8)][i % 2], 60 + i);
    }
}

pub(super) fn temple_eshmun(s: &mut Scene) {
    temple(s, rgb(0x3F8A6B), WHITE, rgb(0x2F6A52));
    // A spring led through basins, for the sick to bathe in.
    for (i, (x, y)) in [(2.62, 0.55), (2.62, 1.25), (2.62, 1.95)].into_iter().enumerate() {
        let z = 0.34 - i as f32 * 0.09;
        s.bx([x - 0.22, y - 0.3, 0.05], [x + 0.22, y + 0.3, z], Ashlar(WHITE, 0.2));
        s.bx([x - 0.17, y - 0.25, z - 0.03], [x + 0.17, y + 0.31, z + 0.004], Water);
    }
    // A serpent on a staff.
    s.cyl(1.3, 2.6, 0.09, 0.95, 0.022, Metal(BRONZE));
    for i in 0..22 {
        let f = |i: usize| {
            let a = i as f32 * 0.75;
            [1.3 + 0.06 * a.cos(), 2.6 + 0.06 * a.sin(), 0.16 + i as f32 * 0.036]
        };
        s.cap(f(i), f(i + 1), 0.02, Metal(rgb(0x4F9A6C)));
    }
    s.cyl(1.3, 2.6, 0.09, 0.15, 0.13, Ashlar(WHITE, 0.3));
    for i in 0..8 {
        bush(
            s,
            0.3 + (i % 4) as f32 * 0.18,
            2.4 + (i / 4) as f32 * 0.24,
            0.62,
            if i % 3 == 0 { rgb(0x8AA35A) } else { LEAF },
            i,
        );
    }
}

pub(super) fn temple_baal(s: &mut Scene) {
    temple(s, RED, rgb(0x2F4F78), rgb(0x7A2A1E));
    // The lord of the skies: two bulls, a tall stone and a great fire.
    for x in [0.55, 2.1] {
        s.bx([x - 0.2, 2.45, 0.09], [x + 0.2, 2.72, 0.24], Ashlar(WHITE, 0.2));
        s.at(PI / 2.0, [x, 2.56, 0.24], 1.25, |s| {
            let m = Metal(BRONZE);
            s.ell([-0.02, 0.0, 0.16], [0.13, 0.055, 0.065], m);
            s.ell([0.08, 0.0, 0.2], [0.06, 0.05, 0.06], m);
            s.ell([0.15, 0.0, 0.2], [0.05, 0.03, 0.032], m);
            for y in [-0.03, 0.03] {
                s.cap([0.07, y, 0.12], [0.08, y, 0.0], 0.016, m);
                s.cap([-0.1, y, 0.12], [-0.1, y, 0.0], 0.016, m);
                s.cap([0.13, y * 0.6, 0.23], [0.15, y * 2.2, 0.29], 0.01, Metal(GOLD));
            }
        });
    }
    s.bx([1.12, 2.55, 0.09], [1.52, 2.88, 0.36], Ashlar(rgb(0xB8A484), 0.14));
    fire(s, 1.25, 2.72, 0.36);
    fire(s, 1.38, 2.7, 0.36);
    betyl(s, 2.65, 1.2, 0.09, 0.95);
    palm(s, 2.65, 0.45, 1.3, 71);
    palm(s, 2.7, 2.1, 1.1, 72);
}

pub(super) fn wrestling_ground(s: &mut Scene) {
    ground(s, 3.0, SAND);
    s.bx([0.6, 0.75, 0.0], [2.9, 2.9, 0.05], Ashlar(LIME, 0.2));
    s.bx([0.78, 0.93, 0.04], [2.72, 2.72, 0.056], Dirt(rgb(0xE8CE98)));
    block(s, [0.1, 0.1], [2.9, 0.55], 0.0, 0.56, Plaster(rgb(0xEAD8B4)));
    block(s, [0.1, 0.55], [0.5, 2.9], 0.0, 0.56, Plaster(rgb(0xEAD8B4)));
    band(s, [0.1, 0.1], [2.9, 0.55], 0.43, 0.05, TERRA);
    for i in 0..6 {
        column(s, 0.72 + i as f32 * 0.42, 0.75, 0.0, 0.5, 0.034);
    }
    for i in 1..6 {
        column(s, 0.62, 0.72 + i as f32 * 0.42, 0.0, 0.5, 0.034);
    }
    s.bx([0.5, 0.55, 0.49], [2.9, 0.8, 0.53], Wood(CEDAR, 0));
    s.bx([0.5, 0.55, 0.49], [0.68, 2.9, 0.53], Wood(CEDAR, 1));
    for i in 0..4 {
        amphora(s, 2.55, 0.95 + i as f32 * 0.14, 0.05, 0.75, rgb(0xC98B4B));
    }
    s.bx([1.2, 2.76, 0.05], [2.2, 2.88, 0.14], Ashlar(WHITE, 0.3));
}

/// A porch of cedar pillars, shields on the wall, and lions at the steps.
pub(super) fn hero_hall(s: &mut Scene) {
    ground(s, 3.0, SAND);
    s.bx([0.08, 0.08, 0.0], [2.92, 2.92, 0.07], Ashlar(SAND, 0.2));
    s.bx([0.2, 0.2, 0.07], [2.5, 2.15, 0.2], Ashlar(LIME, 0.17));
    for i in 0..3 {
        s.bx([0.85, 2.15, 0.07], [1.85, 2.25 + i as f32 * 0.09, 0.2 - i as f32 * 0.04], Ashlar(WHITE, 0.3));
    }
    // The hall, with a higher part in the middle for the smoke of the hearth.
    s.bx([0.3, 0.3, 0.2], [2.4, 1.5, 1.08], Ashlar(rgb(0xE6CFA4), 0.17));
    band(s, [0.3, 0.3], [2.4, 1.5], 0.86, 0.1, rgb(0x9A2E2A));
    band(s, [0.3, 0.3], [2.4, 1.5], 0.82, 0.03, GOLD);
    s.bx([0.25, 0.25, 1.08], [2.45, 1.55, 1.17], Wood(CEDAR, 0));
    merlons(s, [0.25, 0.25], [2.45, 1.55], 1.17, WHITE, true);
    s.bx([0.85, 0.55, 1.15], [1.85, 1.2, 1.5], Plaster(rgb(0xE9D6B0)));
    band(s, [0.85, 0.55], [1.85, 1.2], 1.38, 0.05, rgb(0x9A2E2A));
    s.bx([0.78, 0.48, 1.5], [1.92, 1.27, 1.57], Wood(CEDAR, 0));
    for x in [1.05, 1.35, 1.65] {
        s.bx([x - 0.06, 1.19, 1.24], [x + 0.06, 1.21, 1.36], Flat(SOOT));
    }
    s.bx([1.12, 1.49, 0.2], [1.58, 1.52, 0.78], Wood(rgb(0x7A2A1E), 0));
    // The porch: red pillars, thicker at the top.
    for x in [0.42, 0.98, 1.72, 2.28] {
        s.cone(x, 2.02, 0.2, 0.82, 0.05, 0.072, Clay(rgb(0xA83428)));
        s.cyl(x, 2.02, 0.82, 0.87, 0.095, Metal(GOLD));
        s.bx([x - 0.09, 1.93, 0.87], [x + 0.09, 2.11, 0.91], Clay(rgb(0x2F4F78)));
    }
    s.bx([0.28, 1.5, 0.91], [2.42, 2.14, 1.0], Wood(CEDAR, 0));
    s.bx([0.3, 1.5, 1.0], [2.4, 2.12, 1.02], MudRoof);
    for i in 0..9 {
        s.ell([0.42 + i as f32 * 0.232, 2.145, 0.955], [0.035, 0.012, 0.035], Metal(GOLD));
    }
    // Shields of those who were beaten.
    for (i, y) in [0.55, 0.92, 1.29].into_iter().enumerate() {
        let c = [PURPLE, rgb(0x2F4F78), RED][i];
        s.ell([2.41, y, 0.58], [0.03, 0.14, 0.14], Clay(c));
        s.ell([2.43, y, 0.58], [0.028, 0.09, 0.09], Metal(rgb(0xD0A050)));
        s.ell([2.45, y, 0.58], [0.024, 0.032, 0.032], Clay(c));
    }
    // Two lions of stone, a rack of spears, and a fire that never goes out.
    for x in [0.55, 2.15] {
        s.bx([x - 0.15, 2.42, 0.07], [x + 0.15, 2.8, 0.2], Ashlar(WHITE, 0.2));
        s.at(PI / 2.0, [x, 2.6, 0.2], 0.72, crate::beasts::stone_lion);
    }
    s.cyl(1.35, 2.72, 0.07, 0.3, 0.09, Ashlar(WHITE, 0.3));
    s.cone(1.35, 2.72, 0.3, 0.38, 0.06, 0.13, Metal(BRONZE));
    fire(s, 1.35, 2.72, 0.38);
    for i in 0..5 {
        let y = 0.45 + i as f32 * 0.13;
        s.cap([2.72, y, 0.07], [2.62, y, 0.82], 0.013, Wood(CEDAR, 2));
        s.cone(2.62, y, 0.82, 0.92, 0.022, 0.002, Metal(rgb(0xC9CDD0)));
    }
    s.cap([2.68, 0.38, 0.5], [2.68, 1.05, 0.5], 0.018, Wood(DARKWOOD, 1));
    for (i, (x, y)) in [(2.72, 1.6), (2.72, 2.05)].into_iter().enumerate() {
        olive(s, x, y, 0.8, 71 + i);
    }
}

pub(super) fn scribal_school(s: &mut Scene) {
    ground(s, 2.0, SAND);
    block(s, [0.12, 0.12], [1.88, 0.8], 0.0, 0.64, Plaster(WHITE));
    block(s, [0.12, 0.12], [0.95, 0.8], 0.64, 1.1, Plaster(WHITE));
    band(s, [0.12, 0.12], [1.88, 0.8], 0.5, 0.05, BLUE);
    band(s, [0.12, 0.12], [0.95, 0.8], 0.96, 0.05, BLUE);
    door_l(s, 1.35, 0.8, 0.0, 0.24, 0.42, BLUE);
    win_l(s, 0.4, 0.8, 0.32);
    win_l(s, 0.7, 0.8, 0.32);
    win_l(s, 0.5, 0.8, 0.78);
    shade(s, [0.2, 0.8], [1.2, 1.5], 0.56, 0.08, BLUE, WHITE);
    // Pupils on mats before a slab of letters.
    s.bx([1.5, 1.3, 0.0], [1.58, 1.75, 0.5], Ashlar(WHITE, 0.6));
    for i in 0..12 {
        let (y, z) = (1.35 + (i % 4) as f32 * 0.1, 0.4 - (i / 4) as f32 * 0.12);
        s.cap([1.585, y, z], [1.585, y + 0.05, z + 0.03 * r(i, 3)], 0.007, Flat(HOLE));
        s.cap([1.585, y + 0.03, z - 0.03], [1.585, y + 0.03, z + 0.05], 0.007, Flat(HOLE));
    }
    for i in 0..5 {
        let (x, y) = (0.4 + (i % 3) as f32 * 0.3, 1.25 + (i / 3) as f32 * 0.32);
        s.bx([x - 0.11, y - 0.1, 0.0], [x + 0.11, y + 0.1, 0.014], Reed(STRAW, 0));
        s.cone(x, y, 0.0, 0.17, 0.085, 0.05, Clay([OCHRE, TERRA, BLUE, RED, LEAF][i]));
        s.ell([x, y, 0.225], [0.04; 3], Clay(DARKWOOD));
        s.ell([x + 0.012, y, 0.22], [0.036; 3], Skin(rgb(0xB9784E)));
    }
    palm(s, 1.75, 1.0, 1.1, 81);
}

pub(super) fn letters_court(s: &mut Scene) {
    ground(s, 2.0, SAND);
    s.bx([0.08, 0.08, 0.0], [1.92, 1.92, 0.06], Ashlar(LIME, 0.2));
    // A half ring of benches round a speaker's stone.
    for ring in 0..3 {
        let rad = 0.55 + ring as f32 * 0.17;
        let h = 0.12 + ring as f32 * 0.1;
        for i in 0..15 {
            let a = PI * (0.92 + 0.66 * i as f32 / 14.0);
            s.at(a, [1.05, 1.05, 0.06], 1.0, |s| {
                s.bx([rad, -0.075, 0.0], [rad + 0.17, 0.075, h], Ashlar(WHITE, 0.4));
            });
        }
    }
    s.cyl(1.1, 1.1, 0.06, 0.16, 0.16, Ashlar(STONE, 0.3));
    s.cyl(1.1, 1.1, 0.16, 0.18, 0.13, Flat(BLUE));
    for (x, y) in [(1.7, 0.3), (0.3, 1.7)] {
        column(s, x, y, 0.06, 1.0, 0.06);
        sphinx_small(s, x, y, 1.0);
    }
    for i in 0..5 {
        let a = PI * (1.0 + 0.5 * i as f32 / 4.0);
        let (x, y) = (1.05 + 0.75 * a.cos(), 1.05 + 0.75 * a.sin());
        s.cone(x, y, 0.27, 0.46, 0.08, 0.05, Clay([RED, WHITE, OCHRE, BLUE, PURPLE][i]));
        s.ell([x, y, 0.52], [0.042; 3], Clay(DARKWOOD));
    }
    flowers(s, 1.75, 1.75, RED, 90);
}

pub(super) fn singers_school(s: &mut Scene) {
    ground(s, 2.0, SAND);
    block(s, [0.12, 0.12], [0.8, 1.88], 0.0, 0.62, Plaster(rgb(0xF0DDB8)));
    block(s, [0.8, 0.12], [1.88, 0.75], 0.0, 0.62, Plaster(rgb(0xF0DDB8)));
    band(s, [0.12, 0.12], [0.8, 1.88], 0.48, 0.05, PURPLE);
    band(s, [0.8, 0.12], [1.88, 0.75], 0.48, 0.05, PURPLE);
    door_r(s, 0.8, 1.2, 0.0, 0.24, 0.42, PURPLE);
    win_r(s, 0.8, 1.6, 0.32);
    win_l(s, 1.1, 0.75, 0.32);
    win_l(s, 1.5, 0.75, 0.32);
    shade(s, [0.9, 0.75], [1.8, 1.2], 0.54, 0.07, PURPLE, OCHRE);
    // A great standing lyre as the sign of the house.
    s.at(-0.5, [1.4, 1.55, 0.0], 1.35, |s| {
        s.bx([-0.2, -0.07, 0.0], [0.2, 0.07, 0.05], Ashlar(WHITE, 0.3));
        s.ell([0.0, 0.0, 0.16], [0.17, 0.05, 0.1], Wood(CEDAR, 0));
        for g in [-1.0, 1.0] {
            s.cap([g * 0.12, 0.0, 0.2], [g * 0.2, 0.0, 0.42], 0.022, Wood(GOLD, 2));
            s.cap([g * 0.2, 0.0, 0.42], [g * 0.14, 0.0, 0.6], 0.02, Wood(GOLD, 2));
        }
        s.cap([-0.2, 0.0, 0.6], [0.2, 0.0, 0.6], 0.018, Wood(CEDAR, 2));
        for i in 0..6 {
            let x = -0.09 + i as f32 * 0.036;
            s.cap([x, 0.0, 0.18], [x * 1.1, 0.0, 0.6], 0.004, Flat(WHITE));
        }
    });
    s.cyl(1.0, 1.7, 0.0, 0.13, 0.1, Wood(RED, 2));
    s.cyl(1.0, 1.7, 0.13, 0.14, 0.1, Clay(WHITE));
}

pub(super) fn banquet_hall(s: &mut Scene) {
    ground(s, 3.0, SAND);
    s.bx([0.08, 0.08, 0.0], [2.92, 2.92, 0.07], Ashlar(LIME, 0.2));
    block(s, [0.15, 0.15], [2.85, 1.1], 0.07, 0.86, Plaster(WHITE));
    band(s, [0.15, 0.15], [2.85, 1.1], 0.7, 0.06, TERRA);
    band(s, [0.15, 0.15], [2.85, 1.1], 0.64, 0.03, OCHRE);
    merlons(s, [0.15, 0.15], [2.85, 1.1], 0.93, WHITE, false);
    s.bx([1.3, 1.08, 0.07], [1.75, 1.12, 0.62], Wood(rgb(0x7A3A22), 0));
    for i in 0..6 {
        column(s, 0.3 + i as f32 * 0.48, 1.45, 0.07, 0.68, 0.045);
    }
    s.bx([0.15, 1.1, 0.67], [2.85, 1.55, 0.72], Wood(CEDAR, 0));
    // Couches round low tables, a mixing bowl and wine.
    for i in 0..3 {
        let x = 0.55 + i as f32 * 0.85;
        s.bx([x - 0.3, 1.85, 0.07], [x + 0.3, 2.05, 0.19], Wood(CEDAR, 0));
        s.bx([x - 0.28, 1.86, 0.19], [x + 0.28, 2.04, 0.22], Cloth([RED, PURPLE, BLUE][i], OCHRE, 0.1));
        s.bx([x - 0.17, 2.18, 0.07], [x + 0.17, 2.36, 0.15], Wood(rgb(0xA97A48), 0));
        for j in 0..3 {
            s.ell([x - 0.1 + j as f32 * 0.1, 2.27, 0.165], [0.035, 0.035, 0.025], Clay([OCHRE, RED, rgb(0xEFE3B8)][j]));
        }
    }
    s.cone(1.45, 2.65, 0.07, 0.3, 0.08, 0.17, Metal(BRONZE));
    s.cyl(1.45, 2.65, 0.29, 0.3, 0.14, Clay(rgb(0x5A1A2A)));
    for i in 0..5 {
        amphora(s, 0.3 + i as f32 * 0.16, 2.75, 0.07, 1.0, TERRA);
    }
    palm(s, 2.65, 2.62, 1.2, 95);
}
