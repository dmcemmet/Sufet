//! The outline of the shore, by the kind of land.
use super::*;

/// How far inside the land a point lies, in tiles, before the shore is roughened.
pub(super) fn outline(land: Land, n: usize, luck: Luck) -> impl Fn(f32, f32) -> f32 {
    let c = n as f32;
    let l = move |k, a, b| luck.of(k, a, b);
    // Bends of the open shore: two or three capes and bays, each map its own.
    let shore = move |x: f32| {
        let (a, b) = (l(1, 0.05, 0.13), l(2, 0.02, 0.07));
        let bend = a * (x * l(3, 1.4, 3.2) * PI + l(4, 0.0, TAU)).sin() + b * (x * 17.0 + l(5, 0.0, TAU)).sin();
        bend + (x - 0.5) * l(6, -0.22, 0.22)
    };
    let isle = move |x: f32, y: f32, k: i32, at: (f32, f32), r: f32| {
        let (dx, dy, turn) = (x - at.0, y - at.1, l(k, 0.0, PI));
        let (u, v) = (dx * turn.cos() + dy * turn.sin(), dy * turn.cos() - dx * turn.sin());
        let stretch = l(k + 1, 1.0, 1.45);
        let a = v.atan2(u);
        let lobes = 0.16 * (a * 2.0 + l(k + 2, 0.0, TAU)).sin() + 0.11 * (a * 3.0 + l(k + 3, 0.0, TAU)).sin();
        r * (1.0 + lobes) - (u / stretch).hypot(v * stretch.sqrt())
    };
    move |x: f32, y: f32| {
        let (x, y) = (x / c, y / c);
        let level = match land {
            Land::Coast | Land::Valley => 0.70,
            Land::Bay => 0.80,
            Land::Peninsula => 0.30,
            _ => 0.0,
        };
        let plain = level + shore(x) - y;
        let far_isles = || {
            (0..3)
                .filter(|i| luck.chance(40 + i, 0.4))
                .map(|i| isle(x, y, 50 + i * 5, (l(60 + i, 0.1, 0.9), l(70 + i, 0.86, 0.94)), l(80 + i, 0.03, 0.07)))
                .fold(-9.0, f32::max)
        };
        // Every kind of land takes one of a few forms.
        let form = (l(9, 0.0, 4.0) as i32).min(3);
        let to = |a: (f32, f32), b: (f32, f32)| {
            let (px, py, bx, by) = (x - a.0, y - a.1, b.0 - a.0, b.1 - a.1);
            let h = ((px * bx + py * by) / (bx * bx + by * by)).clamp(0.0, 1.0);
            (px - bx * h).hypot(py - by * h)
        };
        let d = match (land, form) {
            // A corner of the mainland: the sea takes two sides.
            (Land::Coast, 1) => {
                let side = l(30, 0.60, 0.72) + 0.08 * (y * l(31, 5.0, 9.0) + l(32, 0.0, TAU)).sin() - x;
                (0.72 + shore(x) - y).min(side).max(far_isles())
            }
            // A lagoon behind a bar of sand.
            (Land::Coast, 2) => {
                let (mid, half) = (l(30, 0.35, 0.65), l(31, 0.2, 0.32));
                let water = 1.0 - ((x - mid) / half).powi(2) - ((y - 0.62 - shore(x)) / l(32, 0.09, 0.13)).powi(2);
                let mouth = (x - mid - half * l(33, -0.6, 0.6)).abs() - 0.035;
                (0.80 + shore(x) - y)
                    .min(-water * 0.1)
                    .min(if y > 0.6 + shore(x) { mouth } else { 9.0 })
                    .max(far_isles())
            }
            // One great cape.
            (Land::Coast, 3) => {
                let (at, half) = (l(30, 0.25, 0.75), l(31, 0.12, 0.2));
                let cape = l(32, 0.26, 0.4) * (-((x - at) / half).powi(2)).exp();
                (0.52 + shore(x) * 0.7 + cape - y).max(far_isles())
            }
            (Land::Coast, _) => plain.max(far_isles()),
            // A round harbour with a narrow mouth.
            (Land::Bay, 1) => {
                let (at, r) = ((l(22, 0.36, 0.64), l(23, 0.46, 0.56)), l(28, 0.17, 0.23));
                let pool = r - (x - at.0).hypot((y - at.1) * 1.15);
                let mouth = l(29, 0.045, 0.08) - to(at, (at.0 + l(33, -0.15, 0.15), 1.1));
                (0.82 + shore(x) * 0.6 - y).min(-pool.max(mouth))
            }
            // A wide bight between two horns.
            (Land::Bay, 2) => {
                let (at, half) = (l(22, 0.4, 0.6), l(28, 0.28, 0.36));
                let bight = l(23, 0.36, 0.48) * (1.0 - ((x - at) / half).powi(2)).max(0.0).sqrt();
                (0.86 + shore(x) * 0.4 - bight - y).max(far_isles())
            }
            (Land::Bay, _) => {
                // A gulf that leans, and in one form a second beside it.
                let gulf = |k: i32, at: f32, deep: f32| {
                    let mid = at + (y - 0.8) * l(k, -0.9, 0.9);
                    let wide = l(k + 1, 0.09, 0.19) * (0.75 + 0.5 * ((y - 0.8 + deep) / deep).clamp(0.0, 1.0));
                    (wide - (x - mid).abs()).min(y - (0.8 - deep)).max(-9.0)
                };
                let first = gulf(20, if form == 3 { l(22, 0.26, 0.36) } else { l(22, 0.34, 0.66) }, l(23, 0.34, 0.52));
                let second = if form == 3 { gulf(26, l(25, 0.7, 0.82), l(28, 0.2, 0.4)) } else { -9.0 };
                plain.min(-first.max(second)).max(far_isles())
            }
            // An island tied to the shore by a neck of sand, like Tyre after Alexander.
            (Land::Peninsula, 1) => {
                let (at, root) = ((l(20, 0.35, 0.65), l(21, 0.60, 0.66)), l(22, 0.3, 0.7));
                let neck = l(23, 0.045, 0.065) - to((root, 0.2), at);
                plain.max(neck).max(isle(x, y, 30, at, l(25, 0.23, 0.28)))
            }
            // A hook that shelters the water behind it.
            (Land::Peninsula, 2) => {
                let side = if luck.chance(20, 0.5) { 1.0 } else { -1.0 };
                let (a, b) = ((0.5 - side * 0.26, 0.2), (0.5 - side * l(21, 0.14, 0.24), l(22, 0.66, 0.76)));
                let tip = (0.5 + side * l(23, 0.18, 0.3), b.1 + l(24, -0.12, 0.08));
                plain.max(l(25, 0.12, 0.16) - to(a, b)).max(l(26, 0.10, 0.14) - to(b, tip))
            }
            (Land::Peninsula, _) => {
                // A neck that bends, and a broad head at the end of it, or a point.
                let (end, root) = (l(20, 0.72, 0.88), l(21, 0.32, 0.68));
                let mid = root + l(22, -0.16, 0.16) * ((y - 0.25) * l(23, 2.0, 5.0)).sin();
                let head = mid.clamp(0.3, 0.7);
                let taper = if form == 3 { 0.34 - 0.36 * (y - 0.2) } else { l(24, 0.13, 0.2) };
                let neck = (taper - (x - mid).abs()).min(end - y);
                let head = if form == 3 { -9.0 } else { isle(x, y, 30, (head, end - 0.2), l(25, 0.2, 0.27)) };
                plain.max(neck).max(head).max(far_isles())
            }
            (Land::Valley, _) => {
                // A river in bends that widens to the sea; with two or three mouths; or a firth.
                let bed = |y: f32| {
                    l(20, 0.34, 0.66)
                        + l(21, 0.04, 0.13) * (y * l(22, 5.0, 11.0) + l(23, 0.0, TAU)).sin()
                        + (y - 0.5) * l(24, -0.6, 0.6)
                };
                let wide = (1.7 + 1.6 * y) / c.max(72.0) * (c / 96.0).max(1.0).sqrt();
                let firth = if form == 3 { ((y - 0.3).max(0.0) * 0.3).powf(1.1) } else { 0.0 };
                let mut river = (x - bed(y)).abs() * 0.8 - wide - firth;
                let fork = l(25, 0.38, 0.52);
                for (i, side) in [1.0, -1.0].into_iter().enumerate().take(if form == 3 { 0 } else { form as usize }) {
                    if y > fork {
                        let arm = bed(y) + side * (y - fork) * l(28 + i as i32, 0.5, 1.0);
                        river = river.min((x - arm).abs() * 0.7 - wide * 0.8);
                    }
                }
                (plain + if form == 2 { 0.08 } else { 0.0 }).min(river)
            }
            // A crescent round a wide harbour.
            (Land::Island, 1) => {
                let a = l(25, 0.0, TAU);
                let ring = isle(x, y, 20, (0.5, 0.5), l(24, 0.36, 0.40));
                let pool = l(26, 0.15, 0.19) - (x - 0.5 - 0.17 * a.cos()).hypot(y - 0.5 - 0.17 * a.sin());
                let mouth = 0.06 - to((0.5, 0.5), (0.5 + a.cos(), 0.5 + a.sin()));
                ring.min(-pool.max(mouth))
            }
            // Long and narrow.
            (Land::Island, 2) => {
                let a = l(25, 0.0, PI);
                let (u, v) = (0.3 * a.cos(), 0.3 * a.sin());
                let bend = (0.5 + l(26, -0.1, 0.1), 0.5 + l(27, -0.1, 0.1));
                let spine = to((0.5 - u, 0.5 - v), bend).min(to(bend, (0.5 + u, 0.5 + v)));
                (l(28, 0.15, 0.2) - spine).max(far_isles())
            }
            // Two halves with a waist between them.
            (Land::Island, 3) => {
                let a = l(25, 0.0, TAU);
                let at = |s: f32| (0.5 + s * a.cos(), 0.5 + s * a.sin());
                isle(x, y, 20, at(0.17), l(26, 0.23, 0.27))
                    .max(isle(x, y, 30, at(-0.21), l(27, 0.16, 0.22)))
                    .max(0.07 - to(at(0.2), at(-0.2)))
            }
            (Land::Island, _) => {
                let main = isle(x, y, 20, (0.5, 0.5), l(24, 0.33, 0.38));
                // A bite out of it makes a harbour.
                let (a, deep) = (l(25, 0.0, TAU), l(26, 0.05, 0.13));
                let bite = deep - (x - 0.5 - 0.33 * a.cos()).hypot(y - 0.5 - 0.33 * a.sin());
                main.min(-bite * 1.4).max(far_isles())
            }
            // A chain from corner to corner.
            (Land::Archipelago, 1) => {
                let (tilt, count) = (l(28, -0.25, 0.25), 4 + l(27, 0.0, 3.0) as i32);
                let main = isle(x, y, 20, (l(24, 0.4, 0.6), 0.5), l(26, 0.25, 0.29));
                (0..count)
                    .map(|i| {
                        let t = (i as f32 + 0.5) / count as f32;
                        let at = (t, 0.5 + (t - 0.5) * (0.9 + tilt) + l(100 + i, -0.14, 0.14));
                        isle(x, y, 120 + i * 5, at, l(170 + i, 0.07, 0.14))
                    })
                    .fold(main, f32::max)
            }
            // Two sisters across a strait.
            (Land::Archipelago, 2) => {
                let a = l(25, -0.6, 0.6);
                let at = |s: f32| (0.5 + s * a.cos(), 0.5 + s * a.sin());
                let main = isle(x, y, 20, at(-0.2), l(26, 0.25, 0.29)).max(isle(x, y, 30, at(0.31), l(27, 0.15, 0.2)));
                main.max(far_isles())
            }
            (Land::Archipelago, _) => {
                // One large island in a ring of small ones, or among a scatter of them.
                let main = isle(x, y, 20, (l(24, 0.40, 0.60), l(25, 0.40, 0.60)), l(26, 0.25, 0.30));
                let count = if form == 3 { 14 } else { 5 + (l(27, 0.0, 4.0) as i32) };
                let turn = l(28, 0.0, TAU);
                (0..count)
                    .map(|i| {
                        let a = turn + i as f32 / count as f32 * TAU + l(100 + i, -0.3, 0.3);
                        let far = l(130 + i, if form == 3 { 0.3 } else { 0.40 }, 0.52);
                        let r = if form == 3 { l(150 + i, 0.025, 0.07) } else { l(170 + i, 0.05, 0.13) };
                        isle(x, y, 300 + i * 5, (0.5 + far * a.cos(), 0.5 + far * a.sin()), r)
                    })
                    .fold(main, f32::max)
            }
        };
        // Small maps have no room to spare.
        d * c + (80.0 - c).max(0.0) * 0.1
    }
}
