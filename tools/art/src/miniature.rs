//! The game as a small painting: a harbour town from above with the bar, the map
//! and the buttons around it. It is what the drawn Steam Deck has on its screen.
use crate::brush::*;
use crate::trace::*;

/// Width and height in its own units; it is painted at twice that.
pub const SIZE: P = (287.0, 180.0);
const INK: u32 = 0x3A2415;
const WOOD: u32 = 0x5E3822;
const PAPER: u32 = 0xEBDDBA;
const GOLD: u32 = 0xE0B352;
const GREEN: u32 = 0x5C8F3C;
const PURPLE: u32 = 0x7E2A6C;
const RED: u32 = 0xB8432C;
const TEAL: u32 = 0x2F7F93;
const WALL: u32 = 0xF1E4C6;
const CLAY: u32 = 0xD9AE74;
/// Where the town ends and the panel begins, and the height of the bar.
const PANEL: f32 = 228.0;
const BAR: f32 = 12.0;

/// A point of the town: along both streets, and up.
fn iso(u: f32, v: f32, z: f32) -> P {
    (114.0 + (u - v) * 12.0, BAR + (u + v) * 6.0 - z)
}
fn rect(x: f32, y: f32, w: f32, h: f32) -> [P; 4] {
    [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
}
/// Flat ground from one corner to another.
fn ground(c: &mut Canvas, (u, v): P, (w, d): P, tint: u32) {
    c.fill(&[iso(u, v, 0.0), iso(u + w, v, 0.0), iso(u + w, v + d, 0.0), iso(u, v + d, 0.0)], hex(tint), 1.0);
}
/// A block with its lit side to the left, and its shadow on the ground.
fn block(c: &mut Canvas, (u, v): P, (w, d): P, (low, high): P, tint: u32) {
    let t = hex(tint);
    if low == 0.0 {
        let s = high * 0.05;
        let shade = [iso(u + w, v, 0.0), iso(u + w + s, v, 0.0), iso(u + w + s, v + d, 0.0), iso(u + w, v + d, 0.0)];
        c.fill(&shade, hex(INK), 0.35);
    }
    let (a, b) = (u + w, v + d);
    c.shape(&[iso(u, b, high), iso(a, b, high), iso(a, b, low), iso(u, b, low)], mul(t, 0.86), hex(INK), 0.7);
    c.shape(&[iso(a, v, high), iso(a, b, high), iso(a, b, low), iso(a, v, low)], mul(t, 0.66), hex(INK), 0.7);
    c.shape(&[iso(u, v, high), iso(a, v, high), iso(a, b, high), iso(u, b, high)], t, hex(INK), 0.7);
}
/// A flat roof inside its parapet.
fn roof(c: &mut Canvas, (u, v): P, (w, d): P, z: f32, tint: u32) {
    let e = 0.2;
    let r = [iso(u + e, v + e, z), iso(u + w - e, v + e, z), iso(u + w - e, v + d - e, z), iso(u + e, v + d - e, z)];
    c.fill(&r, mul(hex(tint), 0.8), 1.0);
}
fn house(c: &mut Canvas, (u, v): P, high: f32, tint: u32) {
    block(c, (u, v), (1.7, 1.7), (0.0, high), tint);
    roof(c, (u, v), (1.7, 1.7), high, tint);
    block(c, (u + 0.1, v + 0.1), (0.8, 0.8), (high, high + 5.0), tint);
    let (x, y) = iso(u + 0.55, v + 1.7, 0.0);
    c.fill(&[(x, y), (x + 3.0, y + 1.5), (x + 3.0, y - 4.0), (x, y - 5.5)], hex(INK), 1.0);
    let (x, y) = iso(u + 1.7, v + 0.7, high * 0.6);
    c.fill(&rect(x - 1.0, y, 2.0, 2.4), hex(INK), 0.9);
}
/// Two storeys around a pool.
fn mansion(c: &mut Canvas, (u, v): P) {
    block(c, (u, v), (3.4, 3.0), (0.0, 9.0), WALL);
    ground_at(c, (u + 0.9, v + 0.9), (1.8, 1.4), 9.0, 0x4C6B52);
    ground_at(c, (u + 1.2, v + 1.2), (1.2, 0.8), 9.0, 0x4FA9BE);
    block(c, (u, v), (3.4, 0.8), (9.0, 16.0), WALL);
    block(c, (u, v + 0.8), (0.8, 2.2), (9.0, 16.0), WALL);
    let band = |a: P, b: P| [iso(a.0, a.1, 8.0), iso(b.0, b.1, 8.0)];
    c.line(&band((u, v + 3.0), (u + 3.4, v + 3.0)), 1.6, hex(PURPLE));
    c.line(&band((u + 3.4, v), (u + 3.4, v + 3.0)), 1.6, mul(hex(PURPLE), 0.75));
}
fn ground_at(c: &mut Canvas, (u, v): P, (w, d): P, z: f32, tint: u32) {
    c.fill(&[iso(u, v, z), iso(u + w, v, z), iso(u + w, v + d, z), iso(u, v + d, z)], hex(tint), 1.0);
}
/// A temple with two free pillars before its door.
fn temple(c: &mut Canvas, (u, v): P) {
    block(c, (u, v), (4.0, 2.8), (0.0, 3.0), 0xE3D3AE);
    block(c, (u + 0.3, v + 0.3), (3.0, 2.2), (3.0, 20.0), WALL);
    roof(c, (u + 0.3, v + 0.3), (3.0, 2.2), 20.0, WALL);
    for z in [17.5, 5.5] {
        c.line(&[iso(u + 0.3, v + 2.5, z), iso(u + 3.3, v + 2.5, z)], 1.4, hex(PURPLE));
        c.line(&[iso(u + 3.3, v + 0.3, z), iso(u + 3.3, v + 2.5, z)], 1.4, mul(hex(PURPLE), 0.75));
    }
    let door = [
        iso(u + 3.3, v + 1.0, 14.0),
        iso(u + 3.3, v + 1.8, 14.0),
        iso(u + 3.3, v + 1.8, 3.0),
        iso(u + 3.3, v + 1.0, 3.0),
    ];
    c.fill(&door, hex(INK), 1.0);
    for (dv, tint) in [(0.6, GOLD), (2.3, GREEN)] {
        c.line(&[iso(u + 3.7, v + dv, 3.0), iso(u + 3.7, v + dv, 19.0)], 3.4, hex(INK));
        c.line(&[iso(u + 3.7, v + dv, 3.0), iso(u + 3.7, v + dv, 19.0)], 2.2, hex(tint));
    }
}
/// A stall under a striped awning.
fn stall(c: &mut Canvas, (u, v): P, tint: u32) {
    block(c, (u, v), (1.5, 1.2), (0.0, 4.0), CLAY);
    let at = |s: f32, t: f32| iso(u - 0.1 + 1.7 * s, v - 0.1 + 1.6 * t, 11.0 - 4.0 * t);
    c.shape(&[at(0.0, 0.0), at(1.0, 0.0), at(1.0, 1.0), at(0.0, 1.0)], hex(PAPER), hex(INK), 0.7);
    for i in 0..3 {
        let s = i as f32 / 3.0;
        c.fill(&[at(s, 0.0), at(s + 0.17, 0.0), at(s + 0.17, 1.0), at(s, 1.0)], hex(tint), 1.0);
    }
}
fn granary(c: &mut Canvas, (u, v): P) {
    let (x, y) = iso(u, v, 0.0);
    c.fill(&ellipse((x + 4.0, y + 1.0), (9.0, 4.4), 20), hex(INK), 0.35);
    let dome: Vec<P> = (0..=16)
        .map(|i| i as f32 / 16.0 * std::f32::consts::PI)
        .map(|a| (x - a.cos() * 8.0, y - 5.0 - a.sin() * 10.0))
        .chain([(x + 8.0, y), (x + 4.0, y + 3.0), (x - 4.0, y + 3.0), (x - 8.0, y)])
        .collect();
    c.shape(&dome, hex(WALL), hex(INK), 0.7);
    c.fill(&[(x + 3.0, y - 14.0), (x + 7.4, y - 8.0), (x + 7.4, y), (x + 4.0, y + 2.4)], hex(INK), 0.2);
    c.fill(&rect(x - 3.0, y - 6.0, 3.0, 5.0), hex(INK), 1.0);
}
fn palm(c: &mut Canvas, (x, y): P) {
    c.fill(&ellipse((x + 4.0, y), (5.0, 2.0), 12), hex(INK), 0.3);
    let top = (x + 1.0, y - 13.0);
    c.line(&curve(&[(x, y), (x + 1.4, y - 7.0), top], 5), 1.6, hex(0x7A4A28));
    for (dx, dy) in [(-7.0, 1.0), (7.0, 1.0), (-5.0, -4.0), (5.0, -4.0), (-3.5, 5.0), (3.5, 5.0)] {
        let leaf = curve(&[top, (top.0 + dx * 0.6, top.1 - 3.0 + dy * 0.3), (top.0 + dx, top.1 + dy)], 5);
        c.stroke(&leaf, |t| 3.0 - 2.0 * t, hex(0x3F7038), 1.0);
    }
}
fn person(c: &mut Canvas, (x, y): P, robe: u32) {
    c.line(&[(x, y), (x, y - 4.2)], 2.6, hex(INK));
    c.line(&[(x, y - 0.4), (x, y - 4.0)], 1.7, hex(robe));
    c.fill(&ellipse((x, y - 5.6), (1.3, 1.4), 10), hex(0x9A5A34), 1.0);
}
fn ship(c: &mut Canvas, (x, y): P) {
    let q = |u: f32, v: f32| (x + u, y + v);
    c.fill(&ellipse(q(2.0, 7.0), (25.0, 4.0), 20), hex(0x0F3A55), 0.5);
    c.line(&[q(0.0, 0.0), q(0.0, -31.0)], 1.6, hex(INK));
    let sail = [q(-13.0, -29.0), q(13.0, -29.0), q(15.0, -9.0), q(-15.0, -9.0)];
    c.shape(&sail, hex(PAPER), hex(INK), 0.8);
    for s in [-10.0, 0.0, 10.0] {
        c.fill(
            &[q(s * 0.95 - 2.4, -28.6), q(s * 0.95 + 2.4, -28.6), q(s * 1.1 + 2.6, -9.4), q(s * 1.1 - 2.6, -9.4)],
            hex(PURPLE),
            1.0,
        );
    }
    let hull = curve(&[q(-26.0, -11.0), q(-22.0, -2.0), q(-10.0, 1.0), q(12.0, 1.0), q(23.0, -3.0), q(27.0, -13.0)], 5);
    let keel = curve(&[q(25.0, 1.0), q(14.0, 7.0), q(-12.0, 7.0), q(-24.0, 1.0)], 5);
    c.shape(&[hull, keel].concat(), hex(0x8A5630), hex(INK), 0.9);
    c.line(&[q(-22.0, 1.4), q(0.0, 3.6), q(23.0, 0.8)], 1.1, hex(GOLD));
    c.line(&[q(26.0, -11.0), q(28.0, -17.0), q(32.0, -15.0)], 2.4, hex(0x8A5630));
}

fn town(c: &mut Canvas) {
    // The bay in the near corner, with surf along the sand.
    let shore = curve(&[(-6.0, 72.0), (24.0, 84.0), (46.0, 104.0), (62.0, 128.0), (92.0, 144.0), (112.0, 186.0)], 6);
    let bay =
        |out: f32| -> Vec<P> { shore.iter().map(|p| (p.0 + out, p.1 - out * 0.6)).chain([(-6.0, 186.0)]).collect() };
    c.fill(&bay(9.0), hex(0xE2C78F), 1.0);
    c.fill(&bay(0.0), hex(0x7CC4C4), 1.0);
    c.fill(&bay(-5.0), hex(0x3C93AC), 1.0);
    c.fill(&bay(-18.0), hex(0x23698C), 1.0);
    for (x, y) in [(8.0, 108.0), (14.0, 172.0), (60.0, 170.0), (76.0, 160.0), (30.0, 122.0), (4.0, 140.0)] {
        c.line(&curve(&[(x, y), (x + 4.0, y - 1.6), (x + 8.0, y)], 4), 0.9, hex(0xBFE3DE));
    }
    // Fields, then the streets.
    for i in 0..5 {
        ground(c, (4.2, -4.3 + i as f32 * 0.8), (4.6, 0.6), if i % 2 == 0 { 0xD9B84E } else { 0xB9A23E });
    }
    for (at, size) in [((-6.0, 5.0), (26.0, 1.0)), ((9.0, -4.0), (1.0, 16.4)), ((10.0, 10.4), (9.0, 0.9))] {
        ground(c, (at.0 - 0.08, at.1 - 0.08), (size.0 + 0.16, size.1 + 0.16), 0x9A8A6A);
        ground(c, at, size, 0xCDBE9C);
    }
    for i in 0..26 {
        let u = -6.0 + i as f32;
        c.line(&[iso(u, 5.0, 0.0), iso(u, 6.0, 0.0)], 0.5, hex(0x9A8A6A));
        let v = -4.0 + i as f32;
        if v < 12.0 {
            c.line(&[iso(9.0, v, 0.0), iso(10.0, v, 0.0)], 0.5, hex(0x9A8A6A));
        }
    }
    // From the back to the front.
    for at in [(30.0, 34.0), (18.0, 46.0), (52.0, 26.0), (200.0, 78.0)] {
        palm(c, at);
    }
    temple(c, (3.6, 0.6));
    house(c, (0.0, 3.0), 9.0, CLAY);
    stall(c, (10.6, 3.1), RED);
    stall(c, (12.7, 3.1), TEAL);
    house(c, (15.0, 3.0), 10.0, CLAY);
    let folk = |c: &mut Canvas, some: &[(f32, f32, u32)]| {
        for (u, v, robe) in some {
            person(c, iso(*u, *v, 0.0), *robe);
        }
    };
    folk(c, &[(-1.0, 5.4, GOLD), (2.6, 5.3, RED), (5.4, 5.6, PAPER), (6.0, 5.3, TEAL), (9.4, 2.4, PAPER)]);
    folk(c, &[(11.6, 5.3, PURPLE), (12.4, 5.5, GOLD), (15.0, 5.4, PAPER)]);
    house(c, (-1.2, 6.4), 8.0, CLAY);
    house(c, (1.0, 6.4), 11.0, WALL);
    house(c, (3.2, 6.4), 9.0, CLAY);
    house(c, (6.6, 6.4), 12.0, WALL);
    house(c, (4.4, 8.9), 9.0, CLAY);
    house(c, (6.6, 8.9), 10.0, CLAY);
    folk(c, &[(9.6, 8.4, RED), (9.5, 10.6, GOLD)]);
    mansion(c, (10.7, 6.7));
    granary(c, (15.9, 7.6));
    granary(c, (15.6, 9.3));
    folk(c, &[(13.2, 10.8, TEAL), (14.0, 10.7, RED)]);
    house(c, (11.0, 11.8), 11.0, WALL);
    house(c, (13.4, 11.8), 9.0, CLAY);
    for at in [(218.0, 176.0), (62.0, 113.0)] {
        palm(c, at);
    }
    // The quay, and a ship on her way in.
    block(c, (8.8, 12.2), (1.4, 1.6), (0.0, 2.0), 0x9A6A3C);
    ship(c, (36.0, 150.0));
}

/// The bar and the panel, as the game has them.
fn frame(c: &mut Canvas) {
    let edge = |c: &mut Canvas, r: [P; 4]| c.shape(&r, hex(WOOD), hex(GOLD), 0.9);
    edge(c, rect(0.0, -1.0, PANEL, BAR));
    edge(c, rect(PANEL, -1.0, SIZE.0 - PANEL + 1.0, SIZE.1 + 2.0));
    c.line(&[(6.0, 5.4), (38.0, 5.4)], 2.6, hex(GOLD));
    for (i, tint) in [0xD3DCE4, 0xD99B6C, 0xC45A9A, GOLD].into_iter().enumerate() {
        let x = 52.0 + i as f32 * 26.0;
        c.fill(&ellipse((x, 5.4), (3.2, 3.2), 14), hex(tint), 1.0);
        c.line(&[(x + 6.0, 5.4), (x + 15.0, 5.4)], 2.0, hex(PAPER));
    }
    c.line(&[(196.0, 5.4), (220.0, 5.4)], 2.0, hex(PAPER));
    // The map: the land, the bay and what the eye sees of it.
    c.fill(&rect(232.0, 3.0, 51.0, 32.0), hex(0x20120C), 1.0);
    let at = |u: f32, v: f32| (257.5 + (u - v) * 22.0, 6.0 + (u + v) * 13.0);
    c.fill(&[at(0.0, 0.0), at(1.0, 0.0), at(1.0, 1.0), at(0.0, 1.0)], hex(GREEN), 1.0);
    c.fill(&[at(0.0, 0.5), at(0.35, 0.65), at(0.6, 1.0), at(0.0, 1.0)], hex(0x23698C), 1.0);
    c.line(&[(248.0, 14.0), (264.0, 14.0), (264.0, 24.0), (248.0, 24.0), (248.0, 14.0)], 0.8, hex(PAPER));
    // The buttons, each with a dab of its own colour.
    let tints =
        [GREEN, RED, CLAY, PURPLE, GOLD, TEAL, 0x9A6A3C, 0x7F8288, RED, 0xE07B2E, WALL, GOLD, GREEN, RED, GOLD, PURPLE];
    for (i, tint) in tints.into_iter().enumerate() {
        let (x, y) = (232.4 + (i % 4) as f32 * 13.0, 39.0 + (i / 4) as f32 * 13.0);
        c.shape(&rect(x, y, 11.2, 11.2), hex(PAPER), hex(GOLD), 0.9);
        let m = (x + 5.6, y + 5.6);
        match i % 4 {
            0 => c.shape(&ellipse(m, (3.3, 3.3), 14), hex(tint), hex(INK), 0.6),
            1 => c.shape(&[(m.0, m.1 - 3.8), (m.0 + 3.6, m.1 + 3.0), (m.0 - 3.6, m.1 + 3.0)], hex(tint), hex(INK), 0.6),
            2 => c.shape(&rect(m.0 - 3.0, m.1 - 2.6, 6.0, 5.6), hex(tint), hex(INK), 0.6),
            _ => c.shape(
                &[(m.0, m.1 - 4.0), (m.0 + 3.4, m.1), (m.0, m.1 + 4.0), (m.0 - 3.4, m.1)],
                hex(tint),
                hex(INK),
                0.6,
            ),
        }
    }
    // The goals.
    c.shape(&rect(232.4, 95.0, 50.4, 80.0), hex(PAPER), hex(GOLD), 0.9);
    c.line(&[(237.0, 102.0), (262.0, 102.0)], 2.6, hex(INK));
    for (i, part) in [1.0, 0.7, 0.45, 0.85].into_iter().enumerate() {
        let y = 111.0 + i as f32 * 16.0;
        c.line(&[(237.0, y), (254.0 + (i % 2) as f32 * 9.0, y)], 1.3, hex(0x8A6A4A));
        c.shape(&rect(237.0, y + 3.4, 41.0, 4.4), hex(0xD5C196), hex(INK), 0.6);
        c.fill(&rect(237.4, y + 3.8, 40.2 * part, 3.6), hex(if part == 1.0 { GREEN } else { GOLD }), 1.0);
    }
}

/// The whole picture, twice as large as `SIZE`.
pub fn paint() -> Canvas {
    let (a, b) = (hex(0x7FA050), hex(0x6A8F45));
    let mut c = Canvas::new(2 * SIZE.0 as usize, 2 * SIZE.1 as usize, |x, y| {
        mix(a, b, (fbm([x / 40.0, y / 24.0, 5.0]) * 1.4).clamp(0.0, 1.0))
    });
    c.scale = 2.0;
    town(&mut c);
    frame(&mut c);
    c
}
