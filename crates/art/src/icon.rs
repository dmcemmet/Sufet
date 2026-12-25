//! The icon of the program: a Phoenician merchantman with a horse's head on
//! her bow, under a purple sail. And the containers that systems want it in.
use crate::brush::*;
use crate::trace::*;
use std::f32::consts::PI;

const SIZE: usize = 1024;

/// How much of a point lies in a square with round corners, `d` from the edge.
fn plate(x: f32, y: f32, d: f32) -> f32 {
    let (half, r) = (SIZE as f32 / 2.0 - d, 190.0 - d);
    let q = [(x - 512.0).abs() - half + r, (y - 512.0).abs() - half + r];
    let far = q[0].max(0.0).hypot(q[1].max(0.0)) + q[0].max(q[1]).min(0.0) - r;
    (0.5 - far / 2.0).clamp(0.0, 1.0)
}

/// 512 pixels wide.
pub fn icon() -> Picture {
    let (ink, wood, plank) = (hex(0x2A1712), hex(0x7A3F20), hex(0xB4713A));
    let (purple, bright, linen) = (hex(0x7A1F5C), hex(0xA23A80), hex(0xF6E8C8));
    let mut c = Canvas::new(SIZE, SIZE, |x, y| {
        let sun = ((x - 512.0).hypot(y - 560.0) / 620.0).min(1.0);
        mix(hex(0xFFE9A8), hex(0xE58A3C), sun)
    });
    // The sun, low behind the sail.
    let disc: Vec<P> =
        (0..64).map(|i| (i as f32 * 0.0982).sin_cos()).map(|(s, k)| (690.0 + k * 150.0, 430.0 + s * 150.0)).collect();
    c.fill(&disc, hex(0xFFD056), 1.0);
    // The far sea.
    let wave = |y: f32, high: f32, at: f32| {
        let mut p: Vec<P> =
            (0..=64).map(|i| i as f32 * 16.0).map(|x| (x, y + (x * 0.0245 + at).sin() * high)).collect();
        p.extend([(1024.0, 1024.0), (0.0, 1024.0)]);
        p
    };
    c.fill(&wave(690.0, 8.0, 0.0), hex(0x2C7F98), 1.0);
    // Mast, yard and stays.
    c.line(&[(500.0, 170.0), (500.0, 720.0)], 26.0, ink);
    c.line(&[(500.0, 190.0), (210.0, 640.0)], 8.0, ink);
    c.line(&[(500.0, 190.0), (815.0, 600.0)], 8.0, ink);
    // The sail, full of wind, in bands of purple and linen.
    let edge = |t: f32| (262.0 + 14.0 * t + 74.0 * (t * PI).sin(), 738.0 - 14.0 * t + 74.0 * (t * PI).sin());
    for i in 0..5 {
        let (a, b) = (i as f32 / 5.0, (i + 1) as f32 / 5.0);
        let y = |t: f32| 240.0 + 330.0 * t;
        let mut band: Vec<P> = vec![];
        for k in 0..=8 {
            let t = a + (b - a) * k as f32 / 8.0;
            band.push((edge(t).0, y(t)));
        }
        for k in 0..=16 {
            let s = k as f32 / 16.0;
            let (l, r) = edge(b);
            band.push((l + (r - l) * s, y(b) + 26.0 * (s * PI).sin() * b));
        }
        for k in (0..=8).rev() {
            let t = a + (b - a) * k as f32 / 8.0;
            band.push((edge(t).1, y(t)));
        }
        for k in (0..=16).rev() {
            let s = k as f32 / 16.0;
            let (l, r) = edge(a);
            band.push((l + (r - l) * s, y(a) + 26.0 * (s * PI).sin() * a));
        }
        c.fill(&band, if i % 2 == 0 { purple } else { linen }, 1.0);
        c.fill(&band, if i % 2 == 0 { bright } else { hex(0xFFFFFF) }, 0.15);
    }
    c.line(&[(236.0, 236.0), (764.0, 236.0)], 24.0, ink);
    // The hull: high at both ends.
    let deck =
        curve(&[(172.0, 560.0), (218.0, 660.0), (350.0, 716.0), (512.0, 730.0), (680.0, 712.0), (800.0, 640.0)], 12);
    let mut hull = deck.clone();
    hull.extend(curve(
        &[(846.0, 640.0), (800.0, 770.0), (680.0, 850.0), (400.0, 856.0), (240.0, 790.0), (150.0, 640.0)],
        12,
    ));
    c.shape(&hull, wood, ink, 16.0);
    for d in [38.0, 76.0] {
        let row: Vec<P> = deck.iter().map(|p| (512.0 + (p.0 - 512.0) * (1.0 - d * 0.0011), p.1 + d)).collect();
        c.line(&row, 13.0, plank);
    }
    c.line(&deck, 26.0, hex(0xE9B44C));
    // The stern curls inward like a fish's tail.
    c.line(&curve(&[(166.0, 610.0), (140.0, 520.0), (166.0, 440.0), (226.0, 430.0)], 12), 40.0, ink);
    c.line(&curve(&[(166.0, 610.0), (140.0, 520.0), (166.0, 440.0), (222.0, 430.0)], 12), 22.0, plank);
    // The horse on the bow.
    let horse = curve(
        &[
            (786.0, 690.0),
            (800.0, 590.0),
            (806.0, 500.0),
            (826.0, 436.0),
            (846.0, 392.0),
            (868.0, 432.0),
            (920.0, 480.0),
            (946.0, 520.0),
            (922.0, 546.0),
            (878.0, 524.0),
            (868.0, 560.0),
            (872.0, 630.0),
            (850.0, 700.0),
            (786.0, 690.0),
        ],
        8,
    );
    c.shape(&horse, wood, ink, 16.0);
    c.line(&curve(&[(802.0, 640.0), (800.0, 520.0), (828.0, 430.0)], 10), 20.0, hex(0xE9B44C));
    c.line(&[(866.0, 470.0), (872.0, 476.0)], 18.0, linen);
    // The near sea, with foam at the bow.
    c.fill(&wave(806.0, 16.0, 1.2), hex(0x175A78), 1.0);
    let foam: Vec<P> =
        (0..=64).map(|i| i as f32 * 16.0).map(|x| (x, 806.0 + (x * 0.0245 + 1.2).sin() * 16.0)).collect();
    c.line(&foam, 14.0, hex(0xDDF1EC));
    for (y, at) in [(880.0, 2.9), (945.0, 4.4)] {
        let row: Vec<P> = (0..=64).map(|i| i as f32 * 16.0).map(|x| (x, y + (x * 0.0245 + at).sin() * 14.0)).collect();
        c.line(&row, 9.0, hex(0x4FA3B4));
    }
    // A rim of gold, dark on both sides.
    let whole = Picture::new(SIZE, SIZE, 0, 0, |x, y| {
        let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
        let v = c.px[y * SIZE + x];
        let v = mix(ink, v, plate(fx, fy, 52.0));
        let gold = mix(hex(0xFFE08A), hex(0xB8792A), fy / SIZE as f32);
        let v = mix(v, gold, plate(fx, fy, 10.0) * (1.0 - plate(fx, fy, 42.0)));
        [v[0], v[1], v[2], plate(fx, fy, 0.0)]
    });
    whole.half()
}

/// Pictures of 512, 256, 128 … 16 pixels.
pub fn sizes() -> Vec<Picture> {
    let mut out = vec![icon()];
    while out[out.len() - 1].w > 16 {
        out.push(out[out.len() - 1].half());
    }
    out
}

/// A Windows icon from PNG files and their widths.
pub fn ico(files: &[(usize, Vec<u8>)]) -> Vec<u8> {
    let files: Vec<_> = files.iter().filter(|f| f.0 <= 256).collect();
    let mut out = vec![0, 0, 1, 0];
    out.extend((files.len() as u16).to_le_bytes());
    let mut at = 6 + 16 * files.len();
    for (w, f) in &files {
        // A width of 256 is written as 0.
        out.extend([*w as u8, *w as u8, 0, 0, 1, 0, 32, 0]);
        out.extend((f.len() as u32).to_le_bytes());
        out.extend((at as u32).to_le_bytes());
        at += f.len();
    }
    files.iter().for_each(|(_, f)| out.extend(f));
    out
}

/// A macOS icon from the same.
pub fn icns(files: &[(usize, Vec<u8>)]) -> Vec<u8> {
    let mut body = vec![];
    for (w, f) in files {
        // The second name is for screens with twice the pixels.
        let names: &[&[u8]] = match w {
            512 => &[b"ic09", b"ic14"],
            256 => &[b"ic08", b"ic13"],
            128 => &[b"ic07"],
            64 => &[b"ic12"],
            32 => &[b"ic11"],
            _ => &[],
        };
        for n in names {
            body.extend(*n);
            body.extend((f.len() as u32 + 8).to_be_bytes());
            body.extend(f);
        }
    }
    let mut out = b"icns".to_vec();
    out.extend((body.len() as u32 + 8).to_be_bytes());
    out.extend(body);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_files_say_truly_where_each_picture_is() {
        let files = vec![(512, vec![5; 50]), (256, vec![1; 30]), (16, vec![2; 7])];
        let i = ico(&files);
        assert_eq!(i[4], 2, "Windows takes none over 256");
        let word = |at: usize| u32::from_le_bytes(i[at..at + 4].try_into().unwrap()) as usize;
        for (n, (w, f)) in files[1..].iter().enumerate() {
            let at = 6 + 16 * n;
            assert_eq!(i[at], *w as u8);
            assert_eq!(&i[word(at + 12)..word(at + 12) + word(at + 8)], f);
        }
        let m = icns(&files);
        let mut at = 8;
        let mut seen = 0;
        while at < m.len() {
            at += u32::from_be_bytes(m[at + 4..at + 8].try_into().unwrap()) as usize;
            seen += 1;
        }
        assert_eq!((at, seen), (m.len(), 4));
        assert_eq!(u32::from_be_bytes(m[4..8].try_into().unwrap()) as usize, m.len());
    }
}
