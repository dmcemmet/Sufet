//! The houses of the people, from a tent to a tall house.
use super::*;

/// House tiers 1 to 7 on a 2x2 plot, in two arrangements. 0 is the empty plot.
pub fn house(s: &mut Scene, tier: usize, v: usize) {
    if tier > 7 {
        return crate::realm::mansion_of(s, tier, v);
    }
    s.seed = (tier * 2 + v) as f32;
    let wild = 0x5EED + v;
    match tier {
        0 => tier_0(s),
        1 => tier_1(s, v),
        2 => tier_2(s, v),
        3 => tier_3(s, v, wild),
        4 => tier_4(s, v, wild),
        5 => tier_5(s, v, wild),
        6 => tier_6(s, v),
        _ => tier_7(s, v),
    }
}

pub(super) fn tier_0(s: &mut Scene) {
    ground(s, 2.0, EARTH);
    for (x, y) in [(0.25, 0.25), (1.75, 0.25), (0.25, 1.75), (1.75, 1.75)] {
        s.cyl(x, y, 0.0, 0.26, 0.022, Wood(CEDAR, 2));
        s.cyl(x, y, 0.2, 0.26, 0.026, Flat(RED));
    }
    for (a, b) in [
        ([0.25, 0.25], [1.75, 0.25]),
        ([1.75, 0.25], [1.75, 1.75]),
        ([1.75, 1.75], [0.25, 1.75]),
        ([0.25, 1.75], [0.25, 0.25]),
    ] {
        s.cap([a[0], a[1], 0.18], [b[0], b[1], 0.18], 0.006, Flat(STRAW));
    }
}

pub(super) fn tier_1(s: &mut Scene, v: usize) {
    ground(s, 2.0, SAND);
    let hut = |s: &mut Scene, x: f32, y: f32, a: f32, k: f32| {
        s.at(a, [x, y, 0.0], k, |s| {
            for sgn in [-1.0f32, 1.0] {
                s.quad(
                    [-0.34, 0.0, 0.44],
                    [0.34, 0.0, 0.44],
                    [0.38, sgn * 0.34, 0.0],
                    [-0.38, sgn * 0.34, 0.0],
                    Reed(REED, 1),
                );
                s.quad(
                    [-0.36, 0.0, 0.46],
                    [0.36, 0.0, 0.46],
                    [0.36, sgn * 0.15, 0.28],
                    [-0.36, sgn * 0.15, 0.28],
                    Reed(STRAW, 1),
                );
                s.cap([0.34, sgn * 0.33, 0.0], [0.34, -sgn * 0.05, 0.52], 0.013, Wood(CEDAR, 2));
                s.cap([-0.34, sgn * 0.33, 0.0], [-0.34, -sgn * 0.05, 0.52], 0.013, Wood(CEDAR, 2));
            }
            s.bx([0.3, -0.24, 0.0], [0.305, 0.24, 0.12], Flat(HOLE));
        });
    };
    if v == 0 {
        hut(s, 0.62, 0.66, 0.25, 1.0);
        hut(s, 1.36, 1.3, PI / 2.0 - 0.2, 0.95);
    } else {
        hut(s, 0.7, 1.3, 0.1, 1.0);
        hut(s, 1.35, 0.6, PI / 2.0 + 0.3, 0.9);
    }
    let f = if v == 0 { [0.55, 1.45] } else { [1.35, 1.35] };
    for i in 0..7 {
        let a = i as f32 * 0.9;
        s.ell([f[0] + 0.1 * a.cos(), f[1] + 0.1 * a.sin(), 0.02], [0.034; 3], Rock(rgb(0x8D8375)));
    }
    s.cap([f[0] - 0.05, f[1], 0.03], [f[0] + 0.05, f[1] + 0.02, 0.05], 0.015, Bark);
    s.ell([f[0], f[1], 0.06], [0.03, 0.03, 0.05], Glow(rgb(0xF0A040)));
    basket(s, 1.0, 1.0, 0.0, OCHRE);
}

pub(super) fn tier_2(s: &mut Scene, v: usize) {
    ground(s, 2.0, SAND);
    let hut = |s: &mut Scene, a: [f32; 2], b: [f32; 2], h: f32| {
        s.bx([a[0], a[1], 0.0], [b[0], b[1], h], Wood(rgb(0xA88A66), 0));
        s.bx([a[0] + 0.01, a[1] + 0.01, 0.0], [b[0] + 0.004, b[1] - 0.01, h - 0.01], Wood(rgb(0x9C7F5E), 1));
        let m = (a[1] + b[1]) / 2.0;
        for (y0, y1) in [(m, a[1] - 0.09), (m, b[1] + 0.09)] {
            s.quad(
                [a[0] - 0.08, y0, h + 0.24],
                [b[0] + 0.08, y0, h + 0.24],
                [b[0] + 0.08, y1, h - 0.03],
                [a[0] - 0.08, y1, h - 0.03],
                Reed(REED, 1),
            );
        }
        s.push(Prim::Tri([b[0], a[1], h], [b[0], b[1], h], [b[0], m, h + 0.22]), Wood(rgb(0x9C7F5E), 1));
        s.cap([a[0] - 0.08, m, h + 0.245], [b[0] + 0.08, m, h + 0.245], 0.02, Reed(STRAW, 0));
    };
    if v == 0 {
        hut(s, [0.3, 0.3], [1.25, 1.05], 0.42);
        door_l(s, 0.62, 1.05, 0.0, 0.2, 0.33, DARKWOOD);
        hut(s, [1.25, 1.2], [1.75, 1.65], 0.3);
        basket(s, 0.5, 1.4, 0.0, TERRA);
    } else {
        hut(s, [0.7, 0.55], [1.7, 1.3], 0.42);
        door_l(s, 1.1, 1.3, 0.0, 0.2, 0.33, DARKWOOD);
        fence(s, [0.25, 0.4], [0.25, 1.6]);
        goat(s, 0.45, 1.55, 0.3, rgb(0xC9B8A0));
    }
    amphora(s, 1.05, 1.62, 0.0, 0.9, TERRA);
    win_r(s, if v == 0 { 1.25 } else { 1.7 }, 0.72, 0.17);
}

pub(super) fn tier_3(s: &mut Scene, v: usize, wild: usize) {
    ground(s, 2.0, EARTH);
    if v == 0 {
        block(s, [0.28, 0.28], [1.35, 1.2], 0.0, 0.5, Mudbrick);
        door_l(s, 0.72, 1.2, 0.0, 0.2, 0.34, DARKWOOD);
        win_r(s, 1.35, 0.6, 0.22);
        fence(s, [1.72, 0.3], [1.72, 1.7]);
        fence(s, [0.9, 1.72], [1.72, 1.72]);
        goat(s, 1.45, 1.45, 2.5, rgb(0x8A6A4C));
        ladder(s, 0.36, 1.2, 0.5);
    } else {
        block(s, [0.6, 0.5], [1.7, 1.35], 0.0, 0.5, Mudbrick);
        door_l(s, 1.2, 1.35, 0.0, 0.2, 0.34, DARKWOOD);
        win_l(s, 0.8, 1.35, 0.24);
        win_r(s, 1.7, 0.8, 0.22);
        bush(s, 0.35, 0.8, 1.3, LEAF, wild);
        s.cyl(0.35, 1.45, 0.0, 0.14, 0.12, Mudbrick);
        s.cyl(0.35, 1.45, 0.14, 0.15, 0.09, Flat(HOLE));
    }
    amphora(s, 1.05, 1.5, 0.0, 1.0, TERRA);
    amphora(s, 1.19, 1.56, 0.0, 0.85, rgb(0xA8552F));
}

pub(super) fn tier_4(s: &mut Scene, v: usize, wild: usize) {
    ground(s, 2.0, EARTH);
    if v == 0 {
        block(s, [0.2, 0.2], [1.4, 1.3], 0.0, 0.56, Mudbrick);
        block(s, [1.4, 0.35], [1.8, 1.1], 0.0, 0.4, Mudbrick);
        block(s, [0.25, 0.25], [0.8, 0.8], 0.56, 0.95, Mudbrick);
        door_l(s, 0.85, 1.3, 0.0, 0.2, 0.36, rgb(0x8E4B2C));
        win_l(s, 0.4, 1.3, 0.26);
        win_r(s, 0.8, 0.45, 0.7);
        shade(s, [0.3, 1.3], [1.35, 1.72], 0.46, 0.08, rgb(0xC9A15A), WHITE);
        ladder(s, 1.12, 1.24, 0.6);
    } else {
        block(s, [0.55, 0.25], [1.75, 1.35], 0.0, 0.56, Mudbrick);
        block(s, [1.1, 0.3], [1.7, 0.85], 0.56, 0.95, Mudbrick);
        door_r(s, 1.75, 0.95, 0.0, 0.2, 0.36, rgb(0x8E4B2C));
        win_l(s, 0.75, 1.35, 0.26);
        win_l(s, 1.25, 0.85, 0.7);
        win_r(s, 1.75, 0.45, 0.28);
        shade(s, [0.7, 1.35], [1.5, 1.75], 0.46, 0.08, RED, WHITE);
        palm(s, 0.3, 1.1, 0.95, wild);
    }
    amphora(s, 1.6, 1.55, 0.0, 1.0, TERRA);
    basket(s, 0.45, 1.8, 0.0, OCHRE);
}

pub(super) fn tier_5(s: &mut Scene, v: usize, wild: usize) {
    ground(s, 2.0, SAND);
    let w = Plaster(WHITE);
    if v == 0 {
        block(s, [0.18, 0.18], [1.5, 1.35], 0.0, 0.6, w);
        block(s, [0.18, 0.18], [0.95, 0.85], 0.6, 1.08, w);
        s.bx([0.17, 1.34, 0.0], [1.51, 1.36, 0.12], Flat(TERRA));
        s.bx([1.49, 0.17, 0.0], [1.51, 1.36, 0.12], Flat(TERRA));
        door_l(s, 0.95, 1.35, 0.0, 0.22, 0.4, BLUE);
        win_l(s, 0.38, 1.35, 0.3);
        win_l(s, 0.45, 0.85, 0.78);
        win_r(s, 1.5, 0.5, 0.3);
        win_r(s, 0.95, 0.4, 0.78);
        canopy(s, [1.0, 0.25], [1.45, 1.2], 0.98, 0.04, BLUE, WHITE);
        palm(s, 1.75, 1.7, 1.05, wild);
        flowers(s, 0.4, 1.65, RED, 3);
    } else {
        block(s, [0.5, 0.18], [1.82, 1.35], 0.0, 0.6, w);
        block(s, [1.05, 0.18], [1.82, 0.85], 0.6, 1.08, w);
        s.bx([0.49, 1.34, 0.0], [1.83, 1.36, 0.12], Flat(BLUE));
        s.bx([1.81, 0.17, 0.0], [1.83, 1.36, 0.12], Flat(BLUE));
        door_l(s, 0.8, 1.35, 0.0, 0.22, 0.4, rgb(0x9A3F28));
        win_l(s, 1.3, 1.35, 0.3);
        win_r(s, 1.82, 0.4, 0.3);
        win_r(s, 1.82, 0.85, 0.3);
        win_r(s, 1.82, 0.4, 0.8);
        win_l(s, 1.3, 0.85, 0.78);
        canopy(s, [0.55, 0.25], [1.0, 1.25], 0.98, 0.04, OCHRE, WHITE);
        bush(s, 0.28, 0.6, 1.6, LEAF, 4);
        flowers(s, 0.35, 1.6, rgb(0xE7C6D8), 5);
    }
    amphora(s, 1.25, 1.52, 0.0, 1.0, TERRA);
    amphora(s, 1.38, 1.5, 0.0, 0.8, rgb(0xA8552F));
}

pub(super) fn tier_6(s: &mut Scene, v: usize) {
    ground(s, 2.0, SAND);
    let w = Plaster(WHITE);
    let base = Ashlar(LIME, 0.13);
    // Rooms round a court that opens towards the viewer.
    s.bx([0.1, 0.1, 0.0], [1.9, 1.9, 0.035], Ashlar(SAND, 0.2));
    block(s, [0.12, 0.12], [1.88, 0.85], 0.0, 0.62, w);
    block(s, [0.12, 0.85], [0.75, 1.88], 0.0, 0.62, w);
    s.bx([0.11, 1.87, 0.0], [0.76, 1.89, 0.16], base);
    s.bx([1.87, 0.11, 0.0], [1.89, 0.86, 0.16], base);
    if v == 0 {
        block(s, [0.12, 0.12], [0.95, 0.85], 0.62, 1.14, w);
        win_r(s, 0.95, 0.4, 0.82);
        canopy(s, [1.0, 0.18], [1.8, 0.8], 1.02, 0.03, PURPLE, WHITE);
    } else {
        block(s, [1.0, 0.12], [1.88, 0.85], 0.62, 1.14, w);
        win_r(s, 1.88, 0.4, 0.82);
        win_l(s, 1.35, 0.85, 0.84);
        canopy(s, [0.18, 0.95], [0.7, 1.8], 1.02, 0.03, RED, WHITE);
    }
    door_l(s, 1.1, 0.85, 0.035, 0.22, 0.42, BLUE);
    door_r(s, 0.75, 1.2, 0.035, 0.2, 0.4, BLUE);
    win_l(s, 1.55, 0.85, 0.32);
    win_l(s, 0.38, 1.88, 0.32);
    win_r(s, 1.88, 0.4, 0.32);
    // Low court wall with a gate gap.
    s.bx([1.82, 0.85, 0.0], [1.89, 1.88, 0.24], w);
    s.bx([1.35, 1.82, 0.0], [1.88, 1.89, 0.24], w);
    s.bx([0.95, 1.18, 0.0], [1.45, 1.6, 0.09], base);
    s.bx([1.0, 1.23, 0.06], [1.4, 1.55, 0.095], Water);
    if v == 0 {
        palm(s, 1.65, 1.6, 1.05, 77)
    } else {
        olive(s, 1.62, 1.1, 1.0, 5)
    }
    flowers(s, 0.88, 1.7, RED, 7);
    amphora(s, 1.7, 0.98, 0.03, 0.9, TERRA);
}

pub(super) fn tier_7(s: &mut Scene, v: usize) {
    ground(s, 2.0, SAND);
    let w = Plaster(WHITE);
    let base = Ashlar(LIME, 0.14);
    s.bx([0.08, 0.08, 0.0], [1.92, 1.92, 0.04], Ashlar(SAND, 0.2));
    let (a, b) = if v == 0 { ([0.12, 0.12], [1.55, 1.45]) } else { ([0.35, 0.12], [1.88, 1.45]) };
    block(s, a, b, 0.0, 0.66, w);
    s.bx([a[0] - 0.01, b[1] - 0.01, 0.0], [b[0] + 0.01, b[1] + 0.012, 0.2], base);
    s.bx([b[0] - 0.01, a[1] - 0.01, 0.0], [b[0] + 0.012, b[1] + 0.01, 0.2], base);
    let (c, d) = ([a[0], a[1]], [b[0], b[1] - 0.38]);
    block(s, c, d, 0.66, 1.26, w);
    s.bx([c[0] - 0.005, d[1] - 0.01, 1.16], [d[0] + 0.008, d[1] + 0.01, 1.22], Flat(PURPLE));
    s.bx([d[0] - 0.01, c[1], 1.16], [d[0] + 0.01, d[1] + 0.01, 1.22], Flat(PURPLE));
    // Gallery with cedar posts over the street.
    for i in 0..5 {
        let x = a[0] + 0.08 + (b[0] - a[0] - 0.16) * i as f32 / 4.0;
        s.cyl(x, b[1] - 0.05, 0.66, 1.08, 0.02, Wood(CEDAR, 2));
    }
    s.bx([a[0], d[1], 1.07], [b[0], b[1], 1.1], Wood(CEDAR, 0));
    s.cap([a[0] + 0.05, b[1] - 0.05, 0.84], [b[0] - 0.05, b[1] - 0.05, 0.84], 0.014, Wood(CEDAR, 2));
    // A roof room.
    let e = if v == 0 { a[0] + 0.1 } else { b[0] - 0.75 };
    block(s, [e, a[1] + 0.05], [e + 0.62, a[1] + 0.6], 1.26, 1.62, w);
    win_l(s, e + 0.25, a[1] + 0.6, 1.38);
    win_r(s, e + 0.62, a[1] + 0.2, 1.38);
    for x in [0.3, 0.75, 1.05] {
        win_l(s, a[0] + x, d[1], 0.86);
    }
    for y in [0.3, 0.7] {
        win_r(s, b[0], a[1] + y, 0.86);
        win_r(s, b[0], a[1] + y, 0.32);
    }
    door_l(s, a[0] + 0.62, b[1], 0.0, 0.26, 0.44, PURPLE);
    win_l(s, a[0] + 0.25, b[1], 0.34);
    win_l(s, a[0] + 1.1, b[1], 0.34);
    shade(s, [a[0] + 0.45, b[1]], [a[0] + 1.05, b[1] + 0.35], 0.58, 0.08, PURPLE, WHITE);
    if v == 0 {
        palm(s, 1.76, 1.72, 1.2, 31);
        flowers(s, 0.35, 1.72, RED, 8);
    } else {
        palm(s, 0.22, 1.74, 1.2, 32);
        flowers(s, 1.65, 1.72, OCHRE, 9);
    }
    amphora(s, 1.05, 1.82, 0.03, 0.9, TERRA);
}
