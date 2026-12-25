//! The four gods as reliefs on painted steles, after what Phoenicians and their
//! neighbours carved. Melqart stands on his lion with the windowed axe, as at Amrit
//! and Breidj. Astarte sits between sphinxes, as on the thrones of Sidon, in the
//! crown of the Lady of Byblos. Eshmun holds the staff with the serpent of the gold
//! plaque from his temple. Baal Shamem has the horned helmet, mace and budding
//! thunderbolt of the stele of Baal from Ugarit, under a winged sun.
use crate::brush::*;
use crate::chart::winged_sun;
use crate::ornament::cut_out;
use crate::trace::*;

const INK: u32 = 0x3A2415;
const STONE: u32 = 0xD9BE8C;
const FIELD: u32 = 0xE6D2A6;
const SKIN: u32 = 0xB4683C;
const PALE: u32 = 0xD69A6A;
const HAIR: u32 = 0x33211A;
const GOLD: u32 = 0xE0A838;
const LAPIS: u32 = 0x2E5E86;
const PURPLE: u32 = 0x7A2A6B;
const RED: u32 = 0xA8402A;
const LINEN: u32 = 0xF4E8CC;
const GREEN: u32 = 0x5E8560;

/// Size of a stele at double size, as all ornaments are, and how much larger that
/// is than the numbers below, which lie in 144 by 184.
pub const SIZE: (usize, usize) = (216, 276);
const SCALE: f32 = 1.5;
const GROUND: f32 = 162.0;

/// Something carved: it throws a shadow on the stone behind it.
fn carve(c: &mut Canvas, shape: &[P], tint: u32) {
    let shade: Vec<P> = shape.iter().map(|p| (p.0 + 1.8, p.1 + 2.2)).collect();
    c.fill(&shade, hex(0x8A6A3E), 0.55);
    c.shape(shape, hex(tint), hex(INK), 1.7);
}
fn limb(c: &mut Canvas, line: &[P], width: (f32, f32), tint: u32) {
    let w = move |t: f32| width.0 + (width.1 - width.0) * t;
    let shade: Vec<P> = line.iter().map(|p| (p.0 + 1.8, p.1 + 2.2)).collect();
    c.stroke(&shade, w, hex(0x8A6A3E), 0.5);
    c.stroke(line, move |t| w(t) + 3.0, hex(INK), 1.0);
    c.stroke(line, w, hex(tint), 1.0);
}
fn thin(c: &mut Canvas, line: &[P], width: f32) {
    c.line(line, width, hex(INK));
}
fn disc(c: &mut Canvas, at: P, r: f32, tint: u32) {
    carve(c, &ellipse(at, (r, r), 24), tint);
}

/// A slab with a round top, a field cut into it and a moulding at the foot.
fn stele(c: &mut Canvas) {
    let arch = |m: f32, foot: f32| -> Vec<P> {
        let (l, r, top) = (6.0 + m, 138.0 - m, 5.0 + m);
        let (mid, w) = ((l + r) / 2.0, (r - l) / 2.0);
        let dome = (0..=24).map(|i| i as f32 / 24.0 * std::f32::consts::PI);
        let mut v: Vec<P> = dome.map(|a| (mid - a.cos() * w, top + 40.0 - a.sin() * 40.0)).collect();
        v.extend([(r, foot), (l, foot)]);
        v
    };
    c.shape(&arch(0.0, 180.0), hex(STONE), hex(INK), 2.4);
    c.shape(&arch(7.0, GROUND + 3.0), hex(FIELD), hex(0x8A6A3E), 1.6);
    for (i, tint) in [LAPIS, GOLD, RED].into_iter().cycle().take(14).enumerate() {
        let x = 13.5 + i as f32 * 8.6;
        c.fill(&[(x, 168.5), (x + 6.4, 168.5), (x + 6.4, 175.5), (x, 175.5)], hex(tint), 1.0);
    }
}

/// A point on a figure whose feet stand at `at`: right of them, and above them.
fn from(at: P, k: f32) -> impl Fn(f32, f32) -> P + Copy {
    move |x, y| (at.0 + x * k, at.1 - y * k)
}

/// A face that looks right, with the eye drawn whole as on all reliefs.
fn face(c: &mut Canvas, q: impl Fn(f32, f32) -> P, skin: u32) {
    let line = [
        q(-4.0, 88.0),
        q(-5.0, 98.0),
        q(0.0, 104.0),
        q(6.0, 103.5),
        q(7.5, 99.0),
        q(7.6, 97.0),
        q(10.6, 93.4),
        q(8.4, 92.4),
        q(8.9, 90.6),
        q(8.2, 89.4),
        q(8.0, 87.0),
        q(4.5, 85.4),
        q(2.0, 86.0),
        q(1.5, 82.0),
        q(-4.5, 82.0),
    ];
    carve(c, &line, skin);
    c.fill(&ellipse(q(4.6, 96.6), (3.0, 1.9), 12), hex(LINEN), 1.0);
    c.fill(&ellipse(q(5.2, 96.6), (1.5, 1.6), 10), hex(INK), 1.0);
    thin(c, &[q(1.4, 97.0), q(4.0, 98.6), q(7.6, 97.6)], 1.3);
    thin(c, &[q(2.0, 100.6), q(4.8, 101.4), q(7.6, 100.4)], 1.4);
    thin(c, &[q(6.0, 90.6), q(8.6, 90.6)], 1.2);
    // The ear.
    c.shape(&ellipse(q(-1.0, 95.4), (1.9, 2.8), 12), hex(skin), hex(INK), 1.1);
}
fn beard(c: &mut Canvas, q: impl Fn(f32, f32) -> P) {
    let line = [
        q(-1.6, 92.0),
        q(3.0, 89.6),
        q(8.2, 89.0),
        q(9.4, 86.0),
        q(8.4, 78.0),
        q(5.4, 75.0),
        q(2.6, 79.0),
        q(-0.6, 86.0),
    ];
    carve(c, &line, HAIR);
    for i in 0..3 {
        let x = 2.6 + i as f32 * 2.0;
        c.line(&[q(x, 87.0), q(x + 0.6, 79.6)], 0.9, hex(0x7A5A40));
    }
}
/// Chest and shoulders from the front, as carvers showed them.
fn chest(c: &mut Canvas, q: impl Fn(f32, f32) -> P, skin: u32) {
    let line = [
        q(-4.6, 84.0),
        q(-14.0, 80.6),
        q(-16.4, 76.0),
        q(-11.0, 66.0),
        q(-8.0, 54.0),
        q(8.0, 54.0),
        q(11.0, 66.0),
        q(16.4, 76.0),
        q(14.0, 80.6),
        q(2.0, 84.0),
    ];
    carve(c, &line, skin);
}
/// Legs in mid-stride, both feet flat.
fn legs(c: &mut Canvas, q: impl Fn(f32, f32) -> P + Copy, skin: u32, k: f32) {
    for (hip, knee, heel) in [(-4.0, -9.0, -14.0), (4.0, 10.0, 11.0)] {
        limb(c, &curve(&[q(hip, 40.0), q(knee, 24.0), q(heel, 4.0)], 6), (9.0 * k, 5.4 * k), skin);
        let foot = [q(heel - 3.0, 0.0), q(heel - 3.0, 5.0), q(heel + 2.6, 6.0), q(heel + 9.6, 1.6), q(heel + 9.6, 0.0)];
        carve(c, &foot, skin);
    }
}
/// A short kilt, longer behind, with a belt and stripes.
fn kilt(c: &mut Canvas, q: impl Fn(f32, f32) -> P, tint: u32, stripe: u32) {
    let line = [q(-8.6, 57.0), q(8.6, 57.0), q(14.0, 33.0), q(2.0, 29.0), q(-13.0, 27.0)];
    carve(c, &line, tint);
    for i in 0..5 {
        let t = i as f32 / 4.0;
        c.line(&[q(-6.6 + 12.6 * t, 52.0), q(-10.6 + 21.6 * t, 29.6 + 4.4 * t)], 1.8, hex(stripe));
    }
    carve(c, &[q(-9.4, 58.6), q(9.4, 58.6), q(9.4, 53.6), q(-9.4, 53.6)], GOLD);
}
/// A broad collar of beads.
fn collar(c: &mut Canvas, q: impl Fn(f32, f32) -> P) {
    let ring =
        |r: f32| (0..=10).map(move |i| i as f32 / 10.0 * std::f32::consts::PI).map(move |a| (a.cos() * r, a.sin() * r));
    for (r, tint) in [(10.0, GOLD), (7.4, LAPIS), (5.0, RED)] {
        let line: Vec<P> = ring(r).map(|(x, y)| q(x - 0.6, 82.6 - y)).collect();
        c.line(&line, 3.8, hex(INK));
        c.line(&line, 2.4, hex(tint));
    }
}
/// Hair in a net of locks that falls on the shoulder.
fn locks(c: &mut Canvas, q: impl Fn(f32, f32) -> P, tail: f32) {
    let line = [
        q(6.6, 102.0),
        q(2.0, 105.6),
        q(-5.0, 103.6),
        q(-8.6, 97.0),
        q(-9.6, 86.0),
        q(-10.6, tail),
        q(-4.6, tail - 1.4),
        q(-3.6, 88.0),
        q(-2.6, 98.0),
        q(2.0, 101.0),
    ];
    carve(c, &line, HAIR);
    for i in 0..4 {
        let y = tail + 3.0 + i as f32 * 4.4;
        c.line(&[q(-9.6, y), q(-4.8, y)], 0.9, hex(0x7A5A40));
    }
}

fn lion(c: &mut Canvas, at: P) {
    let q = from(at, 1.0);
    let coat = 0xCC9440;
    limb(c, &curve(&[q(-40.0, 17.0), q(-50.0, 18.0), q(-51.0, 28.0), q(-45.0, 30.0)], 6), (3.0, 3.0), coat);
    for (x, d) in [(-34.0, -4.0), (-26.0, 4.0), (20.0, -3.0), (28.0, 6.0)] {
        limb(c, &[q(x, 12.0), q(x + d, 2.0)], (7.0, 5.0), coat);
        carve(c, &[q(x + d - 3.0, 0.0), q(x + d - 3.0, 3.6), q(x + d + 6.0, 3.0), q(x + d + 7.0, 0.0)], coat);
    }
    let body = [
        q(-41.0, 20.0),
        q(-30.0, 23.4),
        q(24.0, 23.4),
        q(34.0, 20.0),
        q(32.0, 9.0),
        q(8.0, 7.6),
        q(-28.0, 9.0),
        q(-40.0, 11.0),
    ];
    carve(c, &curve_ring(&body), coat);
    carve(c, &ellipse(q(33.0, 21.0), (12.0, 12.6), 20), 0x8E5524);
    for i in 0..9 {
        let a = i as f32 * 0.7;
        c.line(
            &[q(33.0 + a.cos() * 7.0, 21.0 + a.sin() * 7.0), q(33.0 + a.cos() * 11.0, 21.0 + a.sin() * 11.6)],
            1.1,
            hex(INK),
        );
    }
    let head = [
        q(31.0, 28.0),
        q(40.0, 29.0),
        q(44.0, 25.0),
        q(51.0, 22.0),
        q(51.0, 18.6),
        q(45.0, 18.4),
        q(50.0, 15.6),
        q(47.6, 13.4),
        q(38.0, 13.0),
        q(31.0, 17.0),
    ];
    carve(c, &head, coat);
    c.fill(&ellipse(q(42.0, 24.0), (1.5, 1.5), 8), hex(INK), 1.0);
    carve(c, &ellipse(q(32.0, 30.0), (3.0, 3.0), 12), coat);
}
fn curve_ring(p: &[P]) -> Vec<P> {
    let mut v = p.to_vec();
    v.push(p[0]);
    curve(&v, 5)
}

fn melqart(c: &mut Canvas) {
    lion(c, (66.0, GROUND));
    let q = from((66.0, GROUND - 23.0), 0.98);
    // The axe over the shoulder behind him: a blade with two windows.
    limb(c, &[q(-30.0, 58.0), q(-19.0, 104.0)], (3.0, 3.0), 0x7A4A28);
    let blade = curve(&[q(-21.0, 106.0), q(-33.0, 108.0), q(-39.0, 97.0), q(-35.0, 86.0), q(-25.0, 87.0)], 6);
    carve(c, &blade, 0xC58B4A);
    for y in [101.0, 92.0] {
        c.shape(&ellipse(q(-29.0 + (y - 101.0) * 0.24, y), (3.6, 2.6), 14), hex(FIELD), hex(INK), 1.3);
    }
    legs(c, q, SKIN, 0.98);
    kilt(c, q, LINEN, PURPLE);
    chest(c, q, SKIN);
    collar(c, q);
    limb(c, &[q(-14.0, 77.0), q(-22.0, 64.0), q(-28.0, 68.0)], (7.0, 5.0), SKIN);
    limb(c, &[q(14.0, 77.0), q(20.0, 62.0), q(31.0, 60.0)], (7.0, 5.0), SKIN);
    // The sign of life in the other hand.
    carve(c, &ellipse(q(33.0, 67.0), (4.0, 5.4), 16), GOLD);
    c.shape(&ellipse(q(33.0, 67.0), (1.7, 2.8), 12), hex(FIELD), hex(INK), 1.0);
    limb(c, &[q(33.0, 60.0), q(33.0, 47.0)], (2.6, 2.6), GOLD);
    limb(c, &[q(28.4, 59.0), q(37.6, 59.0)], (2.4, 2.4), GOLD);
    locks(c, q, 80.0);
    face(c, q, SKIN);
    beard(c, q);
    // A tall cap with a knob.
    let cap =
        [q(-7.6, 99.0), q(-6.6, 108.0), q(-2.4, 117.0), q(1.0, 119.0), q(4.4, 116.0), q(7.0, 108.0), q(8.0, 101.4)];
    carve(c, &cap, PURPLE);
    carve(c, &[q(-8.4, 97.6), q(-8.4, 101.6), q(8.4, 104.0), q(8.4, 100.6)], GOLD);
}

fn sphinx(c: &mut Canvas, q: impl Fn(f32, f32) -> P + Copy) {
    let coat = 0xD0A050;
    // Legs of the throne: a seated body, a wing that rises behind, a crowned head.
    let body = [
        q(-26.0, 0.0),
        q(-26.0, 14.0),
        q(-18.0, 24.0),
        q(2.0, 27.0),
        q(12.0, 26.0),
        q(14.0, 12.0),
        q(15.0, 0.0),
        q(8.0, 0.0),
        q(7.0, 10.0),
        q(-8.0, 12.0),
        q(-10.0, 0.0),
    ];
    carve(c, &body, coat);
    carve(c, &[q(8.0, 0.0), q(8.0, 3.4), q(18.0, 2.6), q(19.0, 0.0)], coat);
    carve(c, &[q(-24.0, 0.0), q(-24.0, 3.4), q(-8.0, 3.0), q(-7.0, 0.0)], coat);
    for i in 0..4 {
        let f = i as f32;
        let feather =
            curve(&[q(2.0 - f * 2.0, 22.0), q(-8.0 - f * 3.0, 32.0 - f * 2.0), q(-22.0 - f * 2.0, 40.0 - f * 6.0)], 6);
        limb(c, &feather, (4.4, 2.4), [LAPIS, GOLD, RED, GREEN][i]);
    }
    let head = [
        q(6.0, 25.0),
        q(5.0, 35.0),
        q(9.0, 40.0),
        q(15.0, 39.0),
        q(16.0, 35.4),
        q(18.2, 33.0),
        q(16.4, 32.0),
        q(16.0, 28.6),
        q(13.0, 26.0),
    ];
    carve(c, &head, PALE);
    carve(
        c,
        &[q(5.0, 23.0), q(3.6, 34.0), q(7.0, 41.0), q(14.0, 41.0), q(15.4, 38.4), q(10.0, 37.6), q(9.4, 24.0)],
        HAIR,
    );
    c.fill(&ellipse(q(13.6, 35.6), (1.3, 1.2), 8), hex(INK), 1.0);
}

fn astarte(c: &mut Canvas) {
    let q = from((66.0, GROUND), 1.0);
    // The back of the throne, and its foot.
    carve(c, &[q(-34.0, 26.0), q(-38.0, 74.0), q(-32.0, 76.0), q(-26.0, 30.0)], 0x9A6A34);
    let seat = [q(-34.0, 32.0), q(14.0, 32.0), q(14.0, 26.0), q(-34.0, 26.0)];
    carve(c, &seat, GOLD);
    // A long robe over knees and shins, in fine pleats.
    let robe = [
        q(-22.0, 58.0),
        q(-4.0, 60.0),
        q(2.0, 48.0),
        q(26.0, 46.0),
        q(31.0, 40.0),
        q(33.0, 6.0),
        q(17.0, 6.0),
        q(14.0, 30.0),
        q(-24.0, 32.0),
        q(-26.0, 44.0),
    ];
    carve(c, &robe, PURPLE);
    for i in 0..4 {
        let x = 19.0 + i as f32 * 3.4;
        c.line(&[q(x - 1.0, 40.0), q(x, 8.0)], 1.1, hex(0xC58AB6));
    }
    c.line(&[q(17.0, 9.0), q(33.0, 9.0)], 2.6, hex(GOLD));
    for i in 0..3 {
        let y = 50.0 - i as f32 * 5.0;
        c.line(&curve(&[q(-22.0, y), q(-8.0, y - 6.0), q(14.0, y - 3.0)], 5), 1.0, hex(0xC58AB6));
    }
    carve(c, &[q(19.0, 0.0), q(19.0, 5.0), q(28.0, 6.0), q(38.0, 2.0), q(38.0, 0.0)], PALE);
    carve(c, &[q(12.0, 0.0), q(12.0, -0.1), q(42.0, -0.1), q(42.0, 0.0)], GOLD);
    // One of the two sphinxes that carry the seat.
    sphinx(c, from((51.0, GROUND), 0.94));
    // From here on, sitting is standing with shorter legs.
    let s = |x: f32, y: f32| q(x - 12.0, y - 2.0);
    let top = [
        s(-4.6, 84.0),
        s(-13.0, 80.6),
        s(-14.6, 76.0),
        s(-10.0, 66.0),
        s(-9.4, 56.0),
        s(8.4, 58.0),
        s(10.4, 68.0),
        s(14.6, 76.0),
        s(13.0, 80.6),
        s(2.0, 84.0),
    ];
    carve(c, &top, PURPLE);
    c.line(&[s(-9.0, 60.0), s(8.6, 61.6)], 3.4, hex(GOLD));
    collar(c, s);
    // One hand greets, the other holds a sceptre that ends in a lotus.
    limb(c, &[s(12.0, 77.0), s(20.0, 66.0), s(30.0, 78.0)], (6.4, 4.4), PALE);
    carve(c, &[s(28.4, 77.0), s(28.6, 86.6), s(31.0, 88.6), s(33.0, 86.0), s(33.4, 78.0)], PALE);
    limb(c, &[s(46.0, 12.0), s(46.0, 84.0)], (2.4, 2.4), GREEN);
    limb(c, &[s(-10.0, 76.0), s(4.0, 62.0), s(44.0, 60.0)], (6.4, 4.4), PALE);
    let bud = [
        s(46.0, 82.0),
        s(39.0, 90.0),
        s(38.6, 97.0),
        s(43.0, 93.0),
        s(46.0, 100.0),
        s(49.0, 93.0),
        s(53.4, 97.0),
        s(53.0, 90.0),
    ];
    carve(c, &bud, LAPIS);
    locks(c, s, 72.0);
    face(c, s, PALE);
    carve(c, &[s(-7.6, 99.4), s(-7.0, 103.4), s(7.4, 104.4), s(8.0, 101.0)], GOLD);
    // The disc between horns.
    for side in [-1.0f32, 1.0] {
        let horn =
            curve(&[s(side * 2.0, 105.0), s(side * 11.0, 109.0), s(side * 12.0, 118.0), s(side * 8.6, 125.0)], 6);
        limb(c, &horn, (3.6, 1.2), LINEN);
    }
    disc(c, s(0.0, 114.0), 7.4, GOLD);
    disc(c, s(0.0, 114.0), 4.0, RED);
}

fn serpent(c: &mut Canvas, line: &[P], k: f32) {
    let body = curve(line, 8);
    limb(c, &body, (1.4 * k, 4.6 * k), GREEN);
    let end = line[line.len() - 1];
    carve(c, &ellipse(end, (4.6 * k, 3.2 * k), 14), GREEN);
    c.fill(&ellipse((end.0 + 1.4 * k, end.1 - 0.8 * k), (1.0, 1.0), 8), hex(GOLD), 1.0);
    thin(c, &[(end.0 + 4.0 * k, end.1 + 0.6), (end.0 + 8.4 * k, end.1 + 1.6)], 1.2);
}

fn eshmun(c: &mut Canvas) {
    let q = from((66.0, GROUND), 1.14);
    legs(c, q, SKIN, 1.1);
    // A long open mantle over the kilt.
    carve(c, &[q(-9.0, 57.0), q(-15.0, 10.0), q(-5.0, 9.0), q(1.0, 56.0)], LAPIS);
    kilt(c, q, LINEN, GREEN);
    chest(c, q, SKIN);
    carve(c, &[q(-14.0, 81.0), q(-6.0, 84.0), q(8.6, 58.0), q(0.0, 55.0), q(-9.0, 60.0)], LAPIS);
    c.line(&[q(-6.0, 83.0), q(8.0, 58.6)], 2.2, hex(GOLD));
    // The staff, and the serpent that climbs it.
    limb(c, &[q(33.0, 0.0), q(33.0, 92.0)], (3.4, 3.4), 0x7A4A28);
    limb(c, &[q(14.0, 77.0), q(21.0, 62.0), q(32.0, 66.0)], (7.6, 5.4), SKIN);
    let mut coil: Vec<P> =
        (0..9).map(|i| q(33.0 + if i % 2 == 0 { -6.0 } else { 6.0 }, 10.0 + i as f32 * 9.6)).collect();
    coil.push(q(38.0, 97.0));
    serpent(c, &coil, 1.0);
    // Poppies for sleep in the other hand.
    limb(c, &[q(-14.0, 77.0), q(-22.0, 62.0), q(-25.0, 50.0)], (7.6, 5.4), SKIN);
    for (x, y) in [(-33.0, 66.0), (-27.0, 71.0), (-37.0, 58.0)] {
        c.line(&curve(&[q(-25.0, 48.0), q(-29.0, 56.0), q(x, y)], 5), 2.2, hex(GREEN));
        carve(c, &ellipse(q(x, y), (3.6, 4.2), 14), RED);
    }
    locks(c, q, 82.0);
    face(c, q, SKIN);
    // A band with a serpent on the brow, and a short round cap.
    carve(c, &[q(-7.6, 99.0), q(-6.0, 107.0), q(0.0, 110.0), q(6.0, 107.6), q(8.0, 101.6)], LINEN);
    carve(c, &[q(-8.4, 98.0), q(-8.4, 101.4), q(8.6, 104.0), q(8.6, 100.8)], GOLD);
    c.stroke(&curve(&[q(8.0, 102.0), q(12.0, 104.0), q(10.6, 109.0)], 5), |_| 2.6, hex(INK), 1.0);
}

fn baal(c: &mut Canvas) {
    winged_sun(c, (72.0, 27.0), 0.27);
    // He strides over the hills.
    for (x, r) in [(30.0, 13.0), (52.0, 15.0), (76.0, 14.0), (98.0, 15.0), (117.0, 11.0)] {
        let hill: Vec<P> = (0..=12)
            .map(|i| i as f32 / 12.0 * std::f32::consts::PI)
            .map(|a| (x - a.cos() * r, GROUND - a.sin() * r * 0.8))
            .collect();
        carve(c, &hill, 0x9AA36A);
    }
    let q = from((62.0, GROUND - 9.0), 0.9);
    // The arm behind him swings the mace.
    legs(c, q, SKIN, 0.98);
    kilt(c, q, LINEN, RED);
    chest(c, q, SKIN);
    collar(c, q);
    limb(c, &[q(-24.0, 88.0), q(-6.0, 116.0)], (3.0, 3.0), 0x7A4A28);
    carve(c, &ellipse(q(-5.0, 117.0), (6.0, 4.8), 16), 0xB9B2A0);
    limb(c, &[q(-14.0, 77.0), q(-27.0, 76.0), q(-20.0, 94.0)], (7.0, 5.0), SKIN);
    // A thunderbolt, its point in the earth and its shaft in leaf.
    limb(c, &[q(34.0, 14.0), q(34.0, 86.0)], (2.6, 2.6), GOLD);
    carve(c, &[q(34.0, 0.0), q(28.6, 14.0), q(34.0, 20.0), q(39.4, 14.0)], GOLD);
    for (y, s) in [(74.0, 1.0f32), (80.0, -1.0), (87.0, 1.0), (92.0, -1.0)] {
        let leaf = curve(&[q(34.0, y - 6.0), q(34.0 + s * 9.0, y - 2.0), q(34.0 + s * 11.0, y + 8.0)], 6);
        limb(c, &leaf, (4.4, 1.4), GREEN);
    }
    limb(c, &[q(14.0, 77.0), q(21.0, 61.0), q(33.0, 58.0)], (7.0, 5.0), SKIN);
    locks(c, q, 76.0);
    face(c, q, SKIN);
    beard(c, q);
    // A pointed helmet with a bull's horns.
    let helm =
        [q(-7.8, 99.0), q(-6.0, 107.0), q(-1.4, 115.0), q(0.6, 122.0), q(2.6, 115.0), q(6.6, 107.6), q(8.2, 101.4)];
    carve(c, &helm, 0xC58B4A);
    for (a, b, d) in [((6.0, 103.0), (15.0, 104.0), (17.0, 113.0)), ((-5.0, 103.0), (-13.0, 104.0), (-14.0, 112.0))] {
        limb(c, &curve(&[q(a.0, a.1), q(b.0, b.1), q(d.0, d.1)], 6), (4.0, 1.2), LINEN);
    }
}

/// The steles, named after the gods.
pub fn all() -> Vec<(&'static str, Picture)> {
    let one = |f: fn(&mut Canvas)| {
        cut_out(SIZE.0, SIZE.1, |c| {
            c.scale = SCALE;
            stele(c);
            f(c);
        })
    };
    vec![("melqart", one(melqart)), ("astarte", one(astarte)), ("eshmun", one(eshmun)), ("baal", one(baal))]
}
