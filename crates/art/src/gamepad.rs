//! Two controllers seen from above, for the page that says what their buttons do.
//! The letters are laid on by the interface, at the places it knows from
//! `crates/ui/src/pad/layout.rs`.
use crate::brush::*;
use crate::ornament::cut_out;
use crate::trace::*;

const EDGE: u32 = 0x1A110C;
const BODY: u32 = 0x4A3728;
const RIM: u32 = 0xC99A4A;
const WELL: u32 = 0x241A14;
const KNOB: u32 = 0x5E4B3C;

/// Size in units of the interface; the pictures are twice as large.
const SIZE: (usize, usize) = (400, 200);

fn at(p: &[P]) -> Vec<P> {
    p.iter().map(|(x, y)| (x * 2.0, y * 2.0)).collect()
}
/// Right half of an outline, and the same mirrored.
fn both(right: &[P]) -> Vec<P> {
    let left = right.iter().rev().map(|(x, y)| (400.0 - x, *y));
    let mut all: Vec<P> = right.iter().copied().chain(left).collect();
    all.push(all[0]);
    curve(&at(&all), 8)
}
fn round(c: &mut Canvas, x: f32, y: f32, r: f32, fill: u32) {
    c.shape(&ellipse((x * 2.0, y * 2.0), (r * 2.0, r * 2.0), 40), hex(fill), hex(EDGE), 2.5);
}
fn stick(c: &mut Canvas, x: f32, y: f32) {
    round(c, x, y, 19.0, WELL);
    round(c, x, y, 13.5, KNOB);
    c.stroke(&ellipse((x * 2.0, y * 2.0), (19.0, 19.0), 32), |_| 1.6, hex(WELL), 0.7);
}
fn cross(c: &mut Canvas, x: f32, y: f32, long: f32) {
    let w = long * 0.36;
    let p = [
        (-w, -long),
        (w, -long),
        (w, -w),
        (long, -w),
        (long, w),
        (w, w),
        (w, long),
        (-w, long),
        (-w, w),
        (-long, w),
        (-long, -w),
        (-w, -w),
    ];
    round(c, x, y, long + 4.0, WELL);
    c.shape(&at(&p.map(|(a, b)| (x + a, y + b))), hex(KNOB), hex(EDGE), 2.0);
}
fn slab(c: &mut Canvas, x: (f32, f32), y: (f32, f32), r: f32, fill: u32, edge: u32) {
    let mut p = vec![];
    for (cx, cy, from) in
        [(x.1 - r, y.0 + r, 270), (x.1 - r, y.1 - r, 0), (x.0 + r, y.1 - r, 90), (x.0 + r, y.0 + r, 180)]
    {
        for i in 0..=6 {
            let a = (from as f32 + i as f32 * 15.0).to_radians();
            p.push((cx + r * a.cos(), cy + r * a.sin()));
        }
    }
    c.shape(&at(&p), hex(fill), hex(edge), 3.0);
}
fn body(c: &mut Canvas, outline: &[P]) {
    c.shape(outline, hex(BODY), hex(EDGE), 7.0);
    c.line(outline, 2.4, hex(RIM));
}

/// The usual kind, with grips.
fn grips() -> Picture {
    cut_out(SIZE.0 * 2, SIZE.1 * 2, |c| {
        for x in [112.0, 288.0] {
            slab(c, (x - 30.0, x + 30.0), (2.0, 60.0), 12.0, WELL, EDGE);
            slab(c, (x - 42.0, x + 42.0), (26.0, 64.0), 9.0, KNOB, EDGE);
        }
        body(
            c,
            &both(&[
                (200.0, 52.0),
                (250.0, 50.0),
                (300.0, 48.0),
                (336.0, 62.0),
                (358.0, 108.0),
                (371.0, 160.0),
                (358.0, 193.0),
                (331.0, 186.0),
                (300.0, 153.0),
                (262.0, 148.0),
                (200.0, 148.0),
            ]),
        );
        stick(c, 112.0, 84.0);
        stick(c, 244.0, 122.0);
        cross(c, 156.0, 122.0, 17.0);
        round(c, 288.0, 84.0, 35.0, 0x3A2B20);
    })
}
/// The one with a screen between the hands.
fn deck() -> Picture {
    cut_out(SIZE.0 * 2, SIZE.1 * 2, |c| {
        for x in [52.0, 348.0] {
            slab(c, (x - 34.0, x + 34.0), (2.0, 60.0), 10.0, WELL, EDGE);
            slab(c, (x - 44.0, x + 44.0), (24.0, 64.0), 8.0, KNOB, EDGE);
        }
        slab(c, (3.0, 397.0), (42.0, 190.0), 26.0, BODY, EDGE);
        slab(c, (5.0, 395.0), (44.0, 188.0), 24.0, BODY, RIM);
        slab(c, (120.0, 280.0), (60.0, 168.0), 5.0, WELL, EDGE);
        slab(c, (126.0, 274.0), (66.0, 162.0), 2.0, 0x2E5E86, EDGE);
        // A hill, a shore and a sail, for a sign of what is played on it.
        c.fill(
            &at(&[(126.0, 140.0), (170.0, 118.0), (222.0, 140.0), (222.0, 162.0), (126.0, 162.0)]),
            hex(0xC9A468),
            1.0,
        );
        c.fill(&at(&[(236.0, 128.0), (252.0, 96.0), (252.0, 128.0)]), hex(0xEFE0BC), 1.0);
        c.fill(&at(&[(230.0, 131.0), (264.0, 131.0), (256.0, 140.0), (238.0, 140.0)]), hex(0x7A2A6B), 1.0);
        cross(c, 30.0, 88.0, 14.0);
        stick(c, 78.0, 88.0);
        stick(c, 314.0, 88.0);
        round(c, 359.0, 90.0, 31.0, 0x3A2B20);
        for x in [70.0, 330.0] {
            slab(c, (x - 25.0, x + 25.0), (126.0, 174.0), 5.0, WELL, RIM);
        }
    })
}

pub fn all() -> [(&'static str, Picture); 2] {
    [("pad", grips()), ("pad_deck", deck())]
}
