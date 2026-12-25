//! Two controllers seen from the front, for the page that says what their buttons do.
//! Every part is a shape given by the distance to its edge, and is lit from above like
//! a low relief.
//!
//! Drawn by hand after measures: the handheld after the line art that Valve gives out
//! for callouts in games, the other after a photograph of an Xbox controller from the
//! front. They bear no maker's sign. The interface hangs tags on the shoulders and
//! marks the buttons, at places it knows from `crates/ui/src/pad/layout.rs`.
use crate::brush::{P, curve, hex};
use crate::trace::*;

/// Size in units of the interface; the pictures are twice as large.
const SIZE: (usize, usize) = (560, 264);
const SHELL: u32 = 0x34343A;
const DARK: u32 = 0x1C1C21;
const BLACK: u32 = 0x101014;
const PALE: u32 = 0xD8D4CC;

type Shape<'a> = &'a dyn Fn(f32, f32) -> f32;

/// Rounded box about a middle.
fn slab(c: P, half: P, r: f32) -> impl Fn(f32, f32) -> f32 {
    move |x, y| {
        let q = ((x - c.0).abs() - half.0 + r, (y - c.1).abs() - half.1 + r);
        q.0.max(0.0).hypot(q.1.max(0.0)) + q.0.max(q.1).min(0.0) - r
    }
}
fn disc(c: P, r: f32) -> impl Fn(f32, f32) -> f32 {
    move |x, y| (x - c.0).hypot(y - c.1) - r
}
fn cross(c: P, long: f32, wide: f32) -> impl Fn(f32, f32) -> f32 {
    let (a, b) = (slab(c, (long, wide), wide * 0.25), slab(c, (wide, long), wide * 0.25));
    move |x, y| a(x, y).min(b(x, y))
}
fn to_line(p: &[P], x: f32, y: f32) -> f32 {
    p.windows(2).fold(f32::MAX, |best, w| {
        let (d, e) = ((w[1].0 - w[0].0, w[1].1 - w[0].1), (x - w[0].0, y - w[0].1));
        let t = ((d.0 * e.0 + d.1 * e.1) / (d.0 * d.0 + d.1 * d.1).max(1e-6)).clamp(0.0, 1.0);
        best.min((e.0 - d.0 * t).hypot(e.1 - d.1 * t))
    })
}
/// A line of some width.
fn wire(p: Vec<P>, w: f32) -> impl Fn(f32, f32) -> f32 {
    move |x, y| to_line(&p, x, y) - w / 2.0
}
/// Everything within a closed line. Measured once for every half unit round about, as
/// it is asked for many times.
fn within(p: Vec<P>) -> impl Fn(f32, f32) -> f32 {
    const ROOM: f32 = 12.0;
    let low = p.iter().fold((f32::MAX, f32::MAX), |m, p| (m.0.min(p.0), m.1.min(p.1)));
    let high = p.iter().fold((f32::MIN, f32::MIN), |m, p| (m.0.max(p.0), m.1.max(p.1)));
    let from = (low.0.floor() - ROOM, low.1.floor() - ROOM);
    let w = ((high.0 + ROOM - from.0) * 2.0) as usize + 2;
    let h = ((high.1 + ROOM - from.1) * 2.0) as usize + 2;
    let far = |x: f32, y: f32| {
        let mut inside = false;
        for w in p.windows(2) {
            let (a, b) = (w[0], w[1]);
            if (a.1 > y) != (b.1 > y) && x < a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0) {
                inside = !inside;
            }
        }
        to_line(&p, x, y) * if inside { -1.0 } else { 1.0 }
    };
    let grid: Vec<f32> =
        (0..w * h).map(|i| far(from.0 + (i % w) as f32 / 2.0, from.1 + (i / w) as f32 / 2.0)).collect();
    move |x, y| {
        let (u, v) = ((x - from.0) * 2.0, (y - from.1) * 2.0);
        if u < 0.0 || v < 0.0 || u >= (w - 1) as f32 || v >= (h - 1) as f32 {
            return ROOM;
        }
        let (i, j) = (v as usize * w + u as usize, (u.fract(), v.fract()));
        let on = |i: usize| grid[i] * (1.0 - j.0) + grid[i + 1] * j.0;
        on(i) * (1.0 - j.1) + on(i + w) * j.1
    }
}
/// The left half of an outline from the top round to the foot, and its mirror image.
fn both(left: &[P]) -> Vec<P> {
    let right = left.iter().rev().map(|p| (SIZE.0 as f32 - p.0, p.1));
    let mut all: Vec<P> = left.iter().copied().chain(right).collect();
    all.push(all[0]);
    curve(&all, 6)
}
fn mirror(p: P, left: bool) -> P {
    if left { p } else { (SIZE.0 as f32 - p.0, p.1) }
}

struct Relief(Vec<[f32; 4]>);
impl Relief {
    fn each(&mut self, f: impl Fn(f32, f32) -> Option<(V, f32)>) {
        for (i, px) in self.0.iter_mut().enumerate() {
            let (x, y) = ((i % (SIZE.0 * 2)) as f32 / 2.0 + 0.25, (i / (SIZE.0 * 2)) as f32 / 2.0 + 0.25);
            let Some((c, a)) = f(x, y) else { continue };
            for (p, c) in px.iter_mut().zip([c[0], c[1], c[2], 1.0]) {
                *p = *p * (1.0 - a) + c * a;
            }
        }
    }
    /// A part whose edge is rounded over `bevel`. It stands up by `lift`, or lies
    /// sunk where that is below nought.
    fn part(&mut self, d: Shape, colour: u32, bevel: f32, lift: f32, gloss: f32) {
        let light = norm([-0.35, -0.75, 1.0]);
        let shine = norm(add(light, [0.0, 0.0, 1.0]));
        self.each(|x, y| {
            let far = d(x, y);
            if far > 0.25 {
                return None;
            }
            let slope = (1.0 + far / bevel).clamp(0.0, 1.0) * lift;
            let e = 0.3;
            let n = norm([(d(x + e, y) - far) / e * slope, (d(x, y + e) - far) / e * slope, 1.0]);
            let c = mul(hex(colour), 0.3 + 0.7 * (dot(n, light) / light[2]).max(0.0));
            let s = gloss * dot(n, shine).max(0.0).powi(60);
            Some((add(c, [s; 3]).map(|v| v.min(1.0)), (0.5 - far * 2.0).clamp(0.0, 1.0)))
        });
    }
    fn flat(&mut self, d: Shape, colour: u32, alpha: f32) {
        self.each(|x, y| {
            let far = d(x, y);
            (far < 0.25).then(|| (hex(colour), alpha * (0.5 - far * 2.0).clamp(0.0, 1.0)))
        });
    }
    /// The shade a part throws on what lies under it.
    fn shade(&mut self, d: Shape, down: f32, soft: f32, alpha: f32) {
        self.each(|x, y| {
            let far = d(x, y - down);
            (far < soft).then(|| ([0.0; 3], alpha * (1.0 - far / soft).clamp(0.0, 1.0).powi(2)))
        });
    }
    /// Lines of a letter, given in a square from -1 to 1.
    fn sign(&mut self, c: P, size: f32, lines: &[&[P]], colour: u32, w: f32) {
        for l in lines {
            let p = l.iter().map(|p| (c.0 + p.0 * size, c.1 + p.1 * size)).collect();
            self.flat(&wire(p, w), colour, 1.0);
        }
    }
    fn stick(&mut self, c: P, dish: f32, r: f32) {
        self.part(&disc(c, dish), DARK, dish - r, -0.9, 0.0);
        self.shade(&disc(c, r), 2.5, 5.0, 0.6);
        self.part(&disc(c, r), 0x2A2A2F, 3.0, 1.5, 0.12);
        self.part(&disc(c, r * 0.8), 0x3A3A40, r * 0.5, -0.45, 0.0);
        let rim = disc(c, r * 0.8);
        self.flat(&|x, y| rim(x, y).abs() - 0.4, BLACK, 0.7);
    }
    /// A round button with its letter.
    fn letter(&mut self, c: P, r: f32, name: char, colour: u32) {
        self.flat(&disc(c, r + 0.9), BLACK, 0.9);
        self.part(&disc(c, r), 0x232328, r * 0.7, 0.8, 0.3);
        let bowl = |x: f32, y0: f32, y1: f32| {
            let m = (y0 + y1) / 2.0;
            let round = (0..=8).map(move |i| {
                let a = (i as f32 * 22.5 - 90.0).to_radians();
                (x + 0.32 * a.cos(), m + (y1 - y0) / 2.0 * a.sin())
            });
            [(-0.55, y0)].into_iter().chain(round).chain([(-0.55, y1)]).collect::<Vec<P>>()
        };
        let (top, low) = (bowl(0.15, -0.9, -0.05), bowl(0.25, -0.05, 0.9));
        let lines: Vec<&[P]> = match name {
            'A' => vec![&[(-0.72, 0.9), (0.0, -0.9), (0.72, 0.9)], &[(-0.45, 0.3), (0.45, 0.3)]],
            'B' => vec![&[(-0.55, -0.9), (-0.55, 0.9)], &top, &low],
            'X' => vec![&[(-0.65, -0.9), (0.65, 0.9)], &[(0.65, -0.9), (-0.65, 0.9)]],
            _ => vec![&[(-0.68, -0.9), (0.0, 0.05), (0.68, -0.9)], &[(0.0, 0.05), (0.0, 0.9)]],
        };
        self.sign(c, r * 0.56, &lines, colour, r * 0.21);
    }
    /// The two small buttons: overlapping windows, and three lines.
    fn small(&mut self, c: P, half: P, menu: bool) {
        let shape = slab(c, half, half.1);
        self.flat(&slab(c, (half.0 + 0.8, half.1 + 0.8), half.1 + 0.8), BLACK, 0.9);
        self.part(&shape, 0x3C3C42, half.1 * 0.7, 0.9, 0.1);
        let k = half.1 * 0.62;
        if menu {
            let l = [[(-0.9, -0.7), (0.9, -0.7)], [(-0.9, 0.0), (0.9, 0.0)], [(-0.9, 0.7), (0.9, 0.7)]];
            self.sign(c, k, &[&l[0], &l[1], &l[2]], PALE, 0.9);
        } else {
            let front = [(-0.3, -0.2), (0.95, -0.2), (0.95, 0.8), (-0.3, 0.8), (-0.3, -0.2)];
            self.sign(
                c,
                k,
                &[&front, &[(-0.6, 0.3), (-0.95, 0.3), (-0.95, -0.8), (0.4, -0.8), (0.4, -0.5)]],
                PALE,
                0.9,
            );
        }
    }
    /// The trigger looks out behind the bumper, as if the controller were tipped a
    /// very little forward.
    fn shoulder(&mut self, trigger: &[P], bumper: &[P]) {
        for left in [true, false] {
            for (p, colour, gloss) in [(trigger, 0x222227, 0.2), (bumper, 0x2E2E34, 0.3)] {
                let mut p: Vec<P> = p.iter().map(|p| mirror(*p, left)).collect();
                p.push(p[0]);
                let d = within(curve(&p, 5));
                self.flat(&|x, y| d(x, y) - 0.9, BLACK, 0.9);
                self.part(&d, colour, 5.0, 1.1, gloss);
            }
        }
    }
    fn shell(&mut self, outline: Vec<P>) {
        let d = within(outline);
        self.shade(&d, 3.0, 7.0, 0.35);
        self.flat(&|x, y| d(x, y) - 1.0, BLACK, 1.0);
        self.part(&d, SHELL, 26.0, 0.35, 0.0);
        // The hard edge over the soft one.
        let (rim, light) = (&|x: f32, y: f32| (d(x, y) + 1.2).abs() - 0.6, 0x6A6A72);
        self.each(|x, y| {
            let far = rim(x, y);
            let up = d(x, y + 0.5) - d(x, y);
            (far < 0.25).then(|| (hex(light), (0.5 - far * 2.0).clamp(0.0, 1.0) * (0.25 - up).clamp(0.0, 0.7)))
        });
    }
    fn picture(self) -> Picture {
        Picture::new(SIZE.0 * 2, SIZE.1 * 2, 0, 0, |x, y| {
            let [r, g, b, a] = self.0[y * SIZE.0 * 2 + x];
            if a < 0.01 { [0.0; 4] } else { [r / a, g / a, b / a, a] }
        })
    }
}
fn blank() -> Relief {
    Relief(vec![[0.0; 4]; SIZE.0 * SIZE.1 * 4])
}

/// The usual kind, with grips.
fn grips() -> Picture {
    let mut c = blank();
    // From places on the photograph, whose middle line is at 500.
    let at = |x: f32, y: f32| (280.0 + (x - 500.0) * 0.336, 44.0 + (y - 43.0) * 0.336);
    let of = |p: &[P]| p.iter().map(|p| at(p.0, p.1)).collect::<Vec<P>>();
    c.shoulder(
        &of(&[
            (196.0, 60.0),
            (212.0, 12.0),
            (244.0, -10.0),
            (290.0, -20.0),
            (334.0, -18.0),
            (350.0, 2.0),
            (354.0, 50.0),
        ]),
        &of(&[
            (160.0, 110.0),
            (182.0, 58.0),
            (214.0, 28.0),
            (262.0, 10.0),
            (336.0, 4.0),
            (362.0, 18.0),
            (376.0, 70.0),
            (260.0, 110.0),
        ]),
    );
    c.shell(both(&of(&[
        (500.0, 41.0),
        (420.0, 41.0),
        (330.0, 48.0),
        (240.0, 66.0),
        (187.0, 88.0),
        (157.0, 124.0),
        (130.0, 190.0),
        (106.0, 260.0),
        (78.0, 340.0),
        (54.0, 410.0),
        (36.0, 480.0),
        (28.0, 550.0),
        (34.0, 610.0),
        (54.0, 648.0),
        (88.0, 670.0),
        (122.0, 676.0),
        (152.0, 660.0),
        (190.0, 610.0),
        (238.0, 552.0),
        (280.0, 508.0),
        (330.0, 488.0),
        (420.0, 485.0),
        (500.0, 485.0),
    ])));
    for p in [at(258.0, 202.0), at(633.0, 346.0)] {
        c.stick(p, 24.0, 19.0);
    }
    // A cross in a dish.
    let p = at(376.0, 358.0);
    c.flat(&disc(p, 26.0), BLACK, 1.0);
    c.part(&disc(p, 25.0), 0x2C2C32, 19.0, -0.6, 0.05);
    c.shade(&cross(p, 22.5, 7.8), 1.2, 2.5, 0.6);
    c.part(&cross(p, 23.0, 7.8), 0x34343A, 2.0, 1.0, 0.2);
    c.part(&disc(p, 7.0), 0x303036, 7.0, -0.5, 0.0);
    for (name, x, y, colour) in
        [('Y', 745, 139, 0xE8B73A), ('X', 682, 204, 0x4C9BE0), ('B', 810, 205, 0xE05444), ('A', 746, 267, 0x7DBE4B)]
    {
        c.letter(at(x as f32, y as f32), 11.0, name, colour);
    }
    // The button in the middle has the moon and the sun, not a maker's sign.
    let p = at(500.0, 106.0);
    c.flat(&disc(p, 12.8), BLACK, 0.9);
    c.part(&disc(p, 12.0), 0xCFCBC2, 5.0, 0.7, 0.2);
    c.flat(&disc((p.0, p.1 - 2.0), 2.7), 0x7E2A6C, 1.0);
    let (moon, bite) = (disc(p, 7.6), disc((p.0, p.1 - 3.6), 7.4));
    c.flat(&|x, y| moon(x, y).max(-bite(x, y)), 0x7E2A6C, 1.0);
    c.small(at(431.0, 201.0), (7.6, 7.6), false);
    c.small(at(570.0, 201.0), (7.6, 7.6), true);
    let p = at(500.0, 254.0);
    c.flat(&slab(p, (9.4, 5.9), 5.9), BLACK, 0.9);
    c.part(&slab(p, (8.6, 5.1), 5.1), 0x3C3C42, 3.5, 0.9, 0.1);
    c.picture()
}

/// What is on the screen: a ship of Tyre before the hills.
fn view(c: &mut Relief, mid: P, half: P) {
    let frame = slab(mid, half, 1.5);
    let sea = mid.1 + half.1 * 0.3;
    c.each(|x, y| {
        let a = (0.5 - frame(x, y) * 2.0).clamp(0.0, 1.0);
        if a == 0.0 {
            return None;
        }
        let ridge = |far: f32, high: f32, seed: f32| sea - high * (0.4 + fbm([x / far, seed, 0.0]));
        let c = if y > sea {
            let t = (y - sea) / (mid.1 + half.1 - sea);
            let glint = noise([x / 16.0, y * 0.9, 3.0]);
            let c = mix(hex(0x3E8FA3), hex(0x123F5E), t.sqrt());
            mix(c, hex(0xE9C98A), if glint > 0.72 { 0.35 * (1.0 - t) } else { 0.0 })
        } else if y > ridge(26.0, 26.0, 1.0) {
            hex(0xA9744A)
        } else if y > ridge(44.0, 52.0, 7.0) {
            hex(0xC99A6C)
        } else {
            mix(hex(0xF3CF8E), hex(0x7FB4BE), ((sea - y) / (half.1 * 1.3)).clamp(0.0, 1.0))
        };
        Some((c, a))
    });
    let at = |x: f32, y: f32| (mid.0 + 40.0 + x, sea + 14.0 + y);
    let shape = |p: &[P]| {
        let mut p: Vec<P> = p.iter().map(|p| at(p.0, p.1)).collect();
        p.push(p[0]);
        p
    };
    let sail = shape(&[(-26.0, -62.0), (26.0, -62.0), (31.0, -22.0), (-31.0, -22.0)]);
    c.flat(&wire(vec![at(0.0, -72.0), at(0.0, 0.0)], 2.2), 0x4A2E1C, 1.0);
    c.flat(&within(sail.clone()), 0xEFE2C4, 1.0);
    let cloth = within(sail);
    for x in [-20.0, 0.0, 20.0] {
        let band = wire(vec![at(x * 0.9, -64.0), at(x * 1.1, -20.0)], 9.0);
        c.flat(&|x, y| band(x, y).max(cloth(x, y)), 0x7E2A6C, 1.0);
    }
    c.flat(&wire(vec![at(-28.0, -62.0), at(28.0, -62.0)], 2.0), 0x4A2E1C, 1.0);
    let hull = [(-50.0, -20.0), (-42.0, -6.0), (-20.0, -3.0), (20.0, -3.0), (42.0, -6.0), (52.0, -24.0)];
    let foot = [(48.0, 2.0), (30.0, 12.0), (0.0, 14.0), (-30.0, 12.0), (-46.0, 2.0)];
    c.part(&within(shape(&[&hull[..], &foot[..]].concat())), 0x7A4A28, 9.0, 0.8, 0.0);
    // The horse's head that Greeks named these ships for.
    c.flat(&wire(vec![at(51.0, -18.0), at(54.0, -29.0), at(61.0, -26.0)], 4.5), 0x7A4A28, 1.0);
    c.flat(&wire(vec![at(-42.0, 3.0), at(0.0, 6.0), at(44.0, 3.0)], 1.4), 0xD9A441, 1.0);
    for i in 0..7 {
        let x = -33.0 + i as f32 * 11.0;
        c.flat(&wire(vec![at(x, 5.0), at(x - 6.0, 19.0)], 1.1), 0xD8B27A, 1.0);
    }
}

/// The one with a screen between the hands.
fn deck() -> Picture {
    let mut c = blank();
    // From places on the line art, 1024 wide.
    let at = |x: f32, y: f32| (280.0 + (x - 512.0) * 0.53, 46.0 + (y - 9.0) * 0.53);
    let of = |p: &[P]| p.iter().map(|p| at(p.0, p.1)).collect::<Vec<P>>();
    c.shoulder(
        &of(&[(52.0, 20.0), (64.0, -16.0), (90.0, -31.0), (144.0, -34.0), (162.0, -22.0), (166.0, 20.0)]),
        &of(&[
            (18.0, 50.0),
            (34.0, 14.0),
            (62.0, -5.0),
            (100.0, -11.0),
            (160.0, -12.0),
            (178.0, 2.0),
            (182.0, 30.0),
            (90.0, 40.0),
        ]),
    );
    c.shell(both(&of(&[
        (512.0, 9.0),
        (300.0, 9.0),
        (133.0, 9.0),
        (75.0, 11.0),
        (33.0, 23.0),
        (13.0, 48.0),
        (5.0, 90.0),
        (5.0, 160.0),
        (6.0, 230.0),
        (9.0, 300.0),
        (22.0, 350.0),
        (52.0, 385.0),
        (90.0, 401.0),
        (150.0, 405.0),
        (300.0, 405.0),
        (512.0, 405.0),
    ])));
    for left in [true, false] {
        let on = |x: f32, y: f32| mirror(at(x, y), left);
        // The seam where the grip begins.
        let seam =
            [(5.0, 150.0), (50.0, 150.0), (66.0, 164.0), (68.0, 240.0), (82.0, 280.0), (158.0, 389.0), (163.0, 403.0)];
        let seam = curve(&seam.map(|p| on(p.0, p.1)), 6);
        c.flat(&wire(seam.iter().map(|p| (p.0, p.1 + 0.8)).collect(), 0.8), 0x5A5A62, 0.6);
        c.flat(&wire(seam, 0.9), BLACK, 0.8);
        c.stick(on(163.0, 91.0), 25.0, 18.0);
        let p = on(153.0, 203.0);
        c.flat(&slab(p, (28.6, 28.6), 7.6), BLACK, 0.9);
        c.part(&slab(p, (28.0, 28.0), 7.0), 0x2B2B31, 3.0, -0.8, 0.0);
        let p = on(179.0, 289.0);
        c.flat(&slab(p, (15.0, 6.5), 6.5), BLACK, 0.9);
        c.part(&slab(p, (14.3, 5.7), 5.7), 0x3C3C42, 4.0, 0.8, 0.1);
        for i in [-1, 0, 1] {
            c.flat(&disc((p.0 + i as f32 * 4.5, p.1), 1.0), PALE, 0.8);
        }
        for (y, xs) in [
            (322.0, &[158.0, 173.0, 188.0, 203.0][..]),
            (332.0, &[165.0, 180.0, 195.0]),
            (343.0, &[173.0, 188.0, 203.0]),
        ] {
            for x in xs {
                c.flat(&slab(on(*x, y), (3.0, 1.1), 1.1), BLACK, 0.9);
            }
        }
    }
    let p = at(67.0, 73.0);
    c.shade(&cross(p, 20.0, 6.6), 1.5, 3.0, 0.5);
    c.flat(&cross(p, 20.8, 7.4), BLACK, 0.9);
    c.part(&cross(p, 20.0, 6.6), 0x26262B, 2.5, 1.0, 0.25);
    c.part(&disc(p, 5.0), 0x26262B, 5.0, -0.5, 0.0);
    for (name, x, y) in [('Y', 960, 44), ('X', 929, 74), ('B', 989, 74), ('A', 960, 104)] {
        c.letter(at(x as f32, y as f32), 7.8, name, PALE);
    }
    c.small(at(122.0, 33.0), (8.0, 5.4), false);
    c.small(at(903.0, 33.0), (8.0, 5.4), true);
    c.flat(&slab(at(512.0, 209.0), (156.0, 96.0), 2.0), 0x08080A, 1.0);
    view(&mut c, at(512.0, 207.0), (143.4, 90.0));
    c.picture()
}

pub fn all() -> [(&'static str, Picture); 2] {
    [("pad", grips()), ("pad_deck", deck())]
}
