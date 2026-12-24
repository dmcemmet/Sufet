//! The places of the campaign, after the real ones. Each is drawn by hand as a
//! chart with north at the top, in tiles: the shore as outlines, and circles
//! where there are hills, springs, fields and woods. The generator does the rest,
//! so that they look like all other land. docs/CAMPAIGN.md says what is known of
//! each place and what was changed to make it playable.
use crate::land::Nature;

type Points = &'static [(f32, f32)];
/// A circle: east, south, radius.
pub(crate) type Spots = &'static [(f32, f32, f32)];

/// Outlines, laid over each other in order.
pub(crate) enum Shape {
    Land(Points),
    Water(Points),
}
use Shape::{Land, Water};

pub struct Place {
    pub id: &'static str,
    pub size: usize,
    pub(crate) seed: u32,
    /// Quarter turns to the right on the screen. Unturned, north is to the upper right.
    pub(crate) turn: u8,
    pub(crate) island: bool,
    pub(crate) nature: Nature,
    pub(crate) shore: &'static [Shape],
    pub(crate) hills: Spots,
    /// Where streams rise.
    pub(crate) springs: Points,
    pub(crate) fields: Spots,
    pub(crate) woods: Spots,
    /// Where the road enters, and where it goes.
    pub(crate) road: [(usize, usize); 2],
    /// Ores that are found here: copper, iron, silver.
    pub(crate) ores: &'static str,
}

impl Place {
    /// How far inside the land a point lies, in tiles.
    pub(crate) fn inside(&self, x: f32, y: f32) -> f32 {
        self.shore.iter().fold(-99.0, |d, s| match s {
            Land(p) => d.max(within(p, x, y)),
            Water(p) => d.min(-within(p, x, y)),
        })
    }
}

/// The distance from the edge of an outline, positive inside.
fn within(p: Points, x: f32, y: f32) -> f32 {
    let (mut near, mut odd) = (f32::MAX, false);
    for i in 0..p.len() {
        let ((ax, ay), (bx, by)) = (p[i], p[(i + 1) % p.len()]);
        let (dx, dy, px, py) = (bx - ax, by - ay, x - ax, y - ay);
        let t = ((px * dx + py * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        near = near.min((px - dx * t).hypot(py - dy * t));
        odd ^= (ay > y) != (by > y) && x < dx * (y - ay) / dy + ax;
    }
    if odd { near } else { -near }
}
/// How near the middle of the nearest circle a point lies: 1 there, 0 at its edge.
pub(crate) fn close(spots: Spots, x: usize, y: usize) -> f32 {
    spots.iter().map(|(a, b, r)| 1.0 - (x as f32 - a).hypot(y as f32 - b) / r).fold(-3.0, f32::max)
}

const fn nature(rock: f32, damp: f32, fields: f32, woods: f32, beach: f32) -> Nature {
    Nature { rock: (rock, rock), damp: (damp, damp), fields: (fields, fields), woods: (woods, woods), lakes: 0, beach }
}

/// Tyre was an island of two reefs, half a mile from the shore, with a harbour
/// to the north for Sidon and one to the south for Egypt. Behind the town of Ushu
/// on the mainland rose the springs of Ras el-Ain.
const TYRE: &[Shape] = &[
    Land(&[
        (14.0, 22.0),
        (22.0, 14.0),
        (36.0, 12.0),
        (50.0, 18.0),
        (55.0, 34.0),
        (55.0, 54.0),
        (52.0, 70.0),
        (44.0, 80.0),
        (30.0, 82.0),
        (19.0, 76.0),
        (12.0, 60.0),
        (10.0, 40.0),
    ]),
    Water(&[(47.0, 6.0), (62.0, 12.0), (62.0, 27.0), (50.0, 31.0), (41.0, 29.0), (37.0, 22.0), (45.0, 17.0)]),
    Water(&[(40.0, 92.0), (60.0, 88.0), (60.0, 72.0), (50.0, 68.0), (41.0, 67.0), (37.0, 73.0), (43.0, 78.0)]),
    Land(&[
        (74.0, -9.0),
        (110.0, -9.0),
        (110.0, 110.0),
        (78.0, 110.0),
        (72.0, 84.0),
        (74.0, 60.0),
        (70.0, 40.0),
        (76.0, 18.0),
    ]),
];
/// Carthage: a headland between the Lake of Tunis and the gulf that is now the
/// Sebkha of Ariana, tied to Africa by an isthmus.
const CARTHAGE: &[Shape] = &[Land(&[
    (-9.0, 34.0),
    (18.0, 33.0),
    (34.0, 25.0),
    (42.0, 12.0),
    (54.0, 6.0),
    (68.0, 8.0),
    (80.0, 15.0),
    (87.0, 24.0),
    (82.0, 34.0),
    (79.0, 48.0),
    (75.0, 62.0),
    (70.0, 74.0),
    (66.0, 90.0),
    (61.0, 90.0),
    (62.0, 76.0),
    (54.0, 68.0),
    (38.0, 66.0),
    (18.0, 62.0),
    (-9.0, 66.0),
])];

pub const PLACES: &[Place] = &[
    // The headland of Gebal between its two coves, and Lebanon close behind.
    Place {
        id: "byblos",
        size: 80,
        seed: 31,
        turn: 0,
        island: false,
        nature: nature(0.14, 0.13, 0.12, 0.26, 1.3),
        shore: &[Land(&[
            (29.0, -9.0),
            (90.0, -9.0),
            (90.0, 90.0),
            (23.0, 90.0),
            (24.0, 74.0),
            (30.0, 62.0),
            (25.0, 54.0),
            (14.0, 52.0),
            (10.0, 44.0),
            (12.0, 35.0),
            (21.0, 31.0),
            (30.0, 27.0),
            (31.0, 20.0),
            (24.0, 14.0),
        ])],
        hills: &[(76.0, 12.0, 15.0), (78.0, 36.0, 12.0), (79.0, 64.0, 15.0), (62.0, 76.0, 7.0)],
        springs: &[(22.0, 42.0), (56.0, 28.0), (60.0, 58.0)],
        fields: &[(44.0, 14.0, 9.0), (44.0, 62.0, 11.0)],
        woods: &[(66.0, 26.0, 14.0), (68.0, 52.0, 14.0)],
        road: [(48, 0), (46, 79)],
        ores: "",
    },
    Place {
        id: "tyre",
        size: 96,
        seed: 12,
        turn: 1,
        island: true,
        nature: nature(0.06, 0.15, 0.20, 0.08, 1.2),
        shore: TYRE,
        hills: &[(18.0, 44.0, 5.0), (94.0, 20.0, 10.0), (95.0, 80.0, 9.0)],
        springs: &[(28.0, 38.0), (36.0, 58.0), (84.0, 72.0)],
        fields: &[(26.0, 64.0, 8.0), (84.0, 50.0, 14.0)],
        woods: &[(92.0, 32.0, 9.0), (22.0, 28.0, 6.0)],
        road: [(53, 46), (41, 46)],
        ores: "",
    },
    // An oblong rock two miles out. Its double harbour looks to the mainland.
    Place {
        id: "arwad",
        size: 72,
        seed: 23,
        turn: 1,
        island: true,
        nature: nature(0.09, 0.09, 0.15, 0.08, 1.0),
        shore: &[
            Land(&[
                (26.0, 9.0),
                (38.0, 7.0),
                (49.0, 14.0),
                (56.0, 27.0),
                (57.0, 44.0),
                (51.0, 57.0),
                (40.0, 65.0),
                (27.0, 63.0),
                (17.0, 52.0),
                (13.0, 36.0),
                (17.0, 20.0),
            ]),
            Water(&[(70.0, 21.0), (54.0, 22.0), (48.0, 27.0), (50.0, 32.0), (70.0, 33.0)]),
            Water(&[(70.0, 37.0), (52.0, 37.0), (48.0, 42.0), (53.0, 47.0), (70.0, 48.0)]),
        ],
        hills: &[(20.0, 34.0, 6.0), (30.0, 14.0, 4.0)],
        springs: &[(34.0, 34.0)],
        fields: &[(34.0, 52.0, 8.0), (30.0, 24.0, 6.0)],
        woods: &[(24.0, 48.0, 6.0)],
        road: [(56, 35), (42, 35)],
        ores: "",
    },
    // Larnaca bay: a lagoon behind a spit of pebbles, and the salt lake.
    Place {
        id: "kition",
        size: 88,
        seed: 47,
        turn: 0,
        island: false,
        nature: nature(0.11, 0.13, 0.24, 0.12, 1.8),
        shore: &[
            Land(&[
                (-9.0, -9.0),
                (78.0, -9.0),
                (70.0, 8.0),
                (63.0, 24.0),
                (62.0, 44.0),
                (58.0, 58.0),
                (59.0, 74.0),
                (66.0, 97.0),
                (-9.0, 97.0),
            ]),
            Water(&[
                (70.0, 23.0),
                (58.0, 24.0),
                (49.0, 29.0),
                (45.0, 36.0),
                (50.0, 41.0),
                (56.0, 38.0),
                (58.0, 31.0),
                (70.0, 30.0),
            ]),
            Water(&[(28.0, 66.0), (38.0, 63.0), (45.0, 69.0), (44.0, 79.0), (34.0, 83.0), (26.0, 76.0)]),
        ],
        hills: &[(6.0, 10.0, 14.0), (8.0, 36.0, 9.0), (30.0, 6.0, 7.0)],
        springs: &[(20.0, 22.0), (36.0, 46.0)],
        fields: &[(28.0, 34.0, 14.0), (52.0, 14.0, 9.0), (14.0, 58.0, 9.0)],
        woods: &[(16.0, 12.0, 12.0)],
        road: [(0, 48), (58, 0)],
        ores: "cc",
    },
    // The bay of Cadiz: small Erytheia, long Kotinoussa, a channel between them.
    Place {
        id: "gadir",
        size: 104,
        seed: 9,
        turn: 0,
        island: true,
        nature: nature(0.05, 0.15, 0.20, 0.11, 2.4),
        shore: &[
            Land(&[(16.0, 14.0), (28.0, 7.0), (44.0, 9.0), (50.0, 19.0), (42.0, 28.0), (26.0, 30.0), (15.0, 24.0)]),
            Land(&[
                (10.0, 37.0),
                (28.0, 38.0),
                (46.0, 36.0),
                (56.0, 44.0),
                (62.0, 58.0),
                (70.0, 72.0),
                (84.0, 88.0),
                (92.0, 104.0),
                (70.0, 104.0),
                (56.0, 90.0),
                (40.0, 76.0),
                (26.0, 62.0),
                (13.0, 47.0),
            ]),
            Land(&[
                (80.0, -9.0),
                (120.0, -9.0),
                (120.0, 110.0),
                (106.0, 98.0),
                (96.0, 82.0),
                (86.0, 70.0),
                (88.0, 50.0),
                (76.0, 34.0),
                (74.0, 16.0),
            ]),
        ],
        hills: &[(100.0, 14.0, 13.0), (22.0, 46.0, 4.0), (101.0, 60.0, 9.0)],
        springs: &[(38.0, 50.0), (52.0, 66.0), (32.0, 18.0), (94.0, 40.0)],
        fields: &[(46.0, 72.0, 10.0), (62.0, 80.0, 9.0), (90.0, 30.0, 10.0)],
        woods: &[(70.0, 88.0, 10.0), (28.0, 56.0, 7.0), (96.0, 46.0, 8.0)],
        road: [(57, 48), (44, 50)],
        ores: "s",
    },
    Place {
        id: "carthage",
        size: 96,
        seed: 62,
        turn: 0,
        island: false,
        nature: nature(0.09, 0.13, 0.21, 0.13, 1.6),
        shore: CARTHAGE,
        hills: &[(66.0, 46.0, 5.0), (79.0, 21.0, 8.0), (54.0, 15.0, 7.0), (8.0, 40.0, 6.0)],
        springs: &[(48.0, 40.0), (62.0, 26.0), (26.0, 48.0)],
        fields: &[(44.0, 28.0, 9.0), (30.0, 50.0, 13.0), (66.0, 32.0, 8.0)],
        woods: &[(12.0, 56.0, 9.0), (58.0, 18.0, 9.0)],
        road: [(0, 50), (72, 54)],
        ores: "i",
    },
    // Five hundred years later the same ground, the woods cut and the fields spread.
    Place {
        id: "carthage_war",
        size: 96,
        seed: 62,
        turn: 0,
        island: false,
        nature: nature(0.09, 0.13, 0.32, 0.05, 1.6),
        shore: CARTHAGE,
        hills: &[(66.0, 46.0, 5.0), (79.0, 21.0, 8.0), (54.0, 15.0, 7.0), (8.0, 40.0, 6.0)],
        springs: &[(48.0, 40.0), (62.0, 26.0), (26.0, 48.0)],
        fields: &[(44.0, 28.0, 9.0), (30.0, 50.0, 13.0), (66.0, 32.0, 8.0)],
        woods: &[(12.0, 56.0, 9.0), (58.0, 18.0, 9.0)],
        road: [(0, 50), (72, 54)],
        ores: "i",
    },
    Place {
        id: "tyre_siege",
        size: 96,
        seed: 12,
        turn: 1,
        island: true,
        nature: nature(0.06, 0.15, 0.20, 0.08, 1.2),
        shore: TYRE,
        hills: &[(18.0, 44.0, 5.0), (94.0, 20.0, 10.0), (95.0, 80.0, 9.0)],
        springs: &[(28.0, 38.0), (36.0, 58.0), (84.0, 72.0)],
        fields: &[(26.0, 64.0, 8.0), (84.0, 50.0, 14.0)],
        woods: &[(92.0, 32.0, 9.0), (22.0, 28.0, 6.0)],
        road: [(53, 46), (41, 46)],
        ores: "i",
    },
    // The headland of Sidon, the reef that shelters its north harbour, the round
    // bay to the south, and the river of Eshmun.
    Place {
        id: "sidon",
        size: 88,
        seed: 78,
        turn: 1,
        island: false,
        nature: nature(0.10, 0.13, 0.20, 0.17, 1.5),
        shore: &[
            Land(&[
                (40.0, -9.0),
                (99.0, -9.0),
                (99.0, 99.0),
                (30.0, 99.0),
                (32.0, 80.0),
                (37.0, 72.0),
                (36.0, 64.0),
                (28.0, 59.0),
                (18.0, 57.0),
                (15.0, 48.0),
                (20.0, 41.0),
                (30.0, 37.0),
                (34.0, 28.0),
                (36.0, 14.0),
            ]),
            Water(&[(28.0, 8.0), (60.0, 9.0), (90.0, 6.0), (90.0, 9.0), (60.0, 12.5), (28.0, 14.0)]),
            Land(&[(19.0, 36.0), (17.0, 33.0), (21.0, 25.0), (25.0, 23.0), (25.0, 27.0), (22.0, 34.0)]),
        ],
        hills: &[(82.0, 30.0, 13.0), (84.0, 62.0, 12.0), (66.0, 80.0, 7.0)],
        springs: &[(62.0, 22.0), (44.0, 52.0), (66.0, 56.0)],
        fields: &[(48.0, 34.0, 10.0), (54.0, 68.0, 11.0)],
        woods: &[(70.0, 40.0, 11.0), (74.0, 70.0, 10.0)],
        road: [(52, 87), (52, 20)],
        ores: "i",
    },
];
