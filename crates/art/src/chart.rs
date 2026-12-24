//! The world charts: the Great Sea in two overlapping sheets, painted on papyrus.
//!
//! No Phoenician map survives. The coasts are true, in degrees of longitude and
//! latitude; the manner is borrowed from the neighbours who did leave pictures of
//! land: water as rows of zigzags and hills as heaps of scales, as in Egypt and
//! Assyria, a hippocamp and a horse-headed ship from coins and reliefs, and a
//! border of palmettes and lotus from Phoenician ivories and bowls.
use crate::brush::*;
use crate::trace::*;

/// One sheet: the degrees it covers, and what swims and sails there. The degrees
/// must match `data/campaigns.ron`.
pub struct Sheet {
    lon: (f32, f32),
    lat: (f32, f32),
    /// Place, size, and 1 facing right or -1 facing left.
    ships: &'static [(f32, f32, f32, f32)],
    fish: &'static [(f32, f32, f32, f32, u32)],
    beast: P,
    sun: P,
}
/// From Carthage to the Levant.
pub const EAST: Sheet = Sheet {
    lon: (7.5, 37.5),
    lat: (29.5, 41.5),
    ships: &[(18.6, 35.6, 1.15, -1.0), (30.0, 33.9, 1.0, -1.0), (12.0, 39.9, 0.9, 1.0)],
    fish: &[
        (28.4, 32.2, 1.2, 1.0, OCHRE),
        (27.0, 32.7, 1.0, 1.0, GOLD),
        (26.7, 33.9, 0.9, -1.0, 0xC7B07A),
        (13.0, 34.6, 1.0, 1.0, OCHRE),
        (11.0, 38.6, 1.1, -1.0, GOLD),
        (18.6, 38.4, 1.1, 1.0, 0xC7B07A),
        (20.4, 34.3, 0.9, -1.0, OCHRE),
        (25.2, 38.75, 0.7, 1.0, GOLD),
        (31.6, 35.8, 0.8, 1.0, OCHRE),
    ],
    beast: (17.4, 33.1),
    sun: (24.6, 30.68),
};
/// From the ocean to Sicily.
pub const WEST: Sheet = Sheet {
    lon: (-12.0, 18.0),
    lat: (30.0, 42.0),
    ships: &[(5.6, 39.9, 1.15, -1.0), (-10.3, 38.0, 1.0, 1.0), (15.9, 34.3, 1.0, -1.0), (11.5, 40.6, 0.8, 1.0)],
    fish: &[
        (6.4, 38.4, 1.1, 1.0, OCHRE),
        (3.3, 37.7, 0.9, -1.0, GOLD),
        (-8.2, 36.2, 1.1, -1.0, OCHRE),
        (-9.6, 36.9, 0.9, 1.0, 0xC7B07A),
        (-10.6, 40.3, 1.0, 1.0, GOLD),
        (11.6, 39.2, 1.0, 1.0, 0xC7B07A),
        (16.6, 36.0, 1.1, -1.0, GOLD),
        (12.3, 35.4, 0.8, 1.0, OCHRE),
    ],
    beast: (-10.0, 33.5),
    sun: (2.6, 30.95),
};
impl Sheet {
    /// Where a place falls on the sheet.
    fn at(&self, p: P) -> P {
        (
            (p.0 - self.lon.0) / (self.lon.1 - self.lon.0) * W as f32,
            (self.lat.1 - p.1) / (self.lat.1 - self.lat.0) * H as f32,
        )
    }
    /// And what place lies under a point of it.
    fn degrees(&self, x: f32, y: f32) -> P {
        (self.lon.0 + x / W as f32 * (self.lon.1 - self.lon.0), self.lat.1 - y / H as f32 * (self.lat.1 - self.lat.0))
    }
}

const LAND: &[&[P]] = &[
    // Italy
    &[
        (12.4, 42.5),
        (12.6, 41.45),
        (13.0, 41.25),
        (13.6, 41.2),
        (14.1, 40.8),
        (14.5, 40.6),
        (15.0, 40.2),
        (15.6, 40.0),
        (15.8, 39.6),
        (16.1, 39.0),
        (15.9, 38.6),
        (15.65, 38.2),
        (15.7, 37.95),
        (16.1, 37.95),
        (16.6, 38.4),
        (16.6, 38.8),
        (17.1, 39.0),
        (17.1, 39.4),
        (16.6, 39.65),
        (16.6, 40.1),
        (16.9, 40.45),
        (17.3, 40.4),
        (17.9, 40.25),
        (18.1, 39.9),
        (18.4, 39.8),
        (18.5, 40.1),
        (18.0, 40.65),
        (17.1, 41.05),
        (16.2, 41.4),
        (16.0, 42.5),
    ],
    // Corsica, Sardinia, Sicily
    &[(8.7, 42.5), (8.8, 41.6), (9.2, 41.38), (9.4, 41.6), (9.5, 42.5)],
    &[
        (8.2, 40.9),
        (8.4, 40.4),
        (8.5, 39.9),
        (8.4, 39.2),
        (8.7, 38.9),
        (9.1, 39.2),
        (9.6, 39.2),
        (9.7, 40.0),
        (9.7, 40.8),
        (9.2, 41.2),
        (8.6, 40.9),
    ],
    &[
        (12.45, 37.9),
        (12.7, 37.6),
        (13.5, 37.3),
        (14.2, 37.05),
        (15.1, 36.68),
        (15.3, 37.1),
        (15.1, 37.5),
        (15.6, 38.25),
        (14.8, 38.15),
        (13.8, 38.0),
        (13.3, 38.2),
        (12.7, 38.1),
    ],
    // Iberia and the Gauls, Mallorca
    &[
        (-8.9, 43.5),
        (-8.85, 42.1),
        (-8.7, 41.2),
        (-8.85, 40.2),
        (-9.4, 39.4),
        (-9.5, 38.75),
        (-9.2, 38.42),
        (-8.75, 38.4),
        (-8.8, 37.9),
        (-8.95, 37.02),
        (-7.9, 37.0),
        (-7.2, 37.2),
        (-6.5, 36.95),
        (-6.35, 36.6),
        (-6.0, 36.3),
        (-5.6, 36.12),
        (-5.3, 36.27),
        (-4.8, 36.5),
        (-4.4, 36.72),
        (-3.5, 36.72),
        (-2.75, 36.7),
        (-2.2, 36.73),
        (-1.9, 37.0),
        (-1.6, 37.4),
        (-0.95, 37.58),
        (-0.7, 37.62),
        (-0.75, 38.0),
        (-0.45, 38.35),
        (0.2, 38.73),
        (-0.15, 39.0),
        (-0.3, 39.5),
        (0.1, 40.1),
        (0.6, 40.6),
        (0.9, 41.05),
        (2.1, 41.3),
        (3.1, 41.8),
        (3.2, 42.4),
        (3.1, 43.1),
        (4.5, 43.4),
        (6.2, 43.0),
        (7.5, 43.8),
        (9.0, 44.4),
        (9.0, 46.0),
        (-9.0, 46.0),
    ],
    &[(2.35, 39.6), (3.0, 39.95), (3.45, 39.7), (3.1, 39.3), (2.6, 39.45)],
    // The Balkans and Greece
    &[
        (19.5, 42.5),
        (19.5, 41.5),
        (19.4, 40.9),
        (19.3, 40.5),
        (19.9, 39.9),
        (20.3, 39.4),
        (20.7, 38.95),
        (21.1, 38.4),
        (21.7, 38.4),
        (22.7, 38.35),
        (23.1, 38.1),
        (22.8, 37.95),
        (22.2, 38.18),
        (21.7, 38.3),
        (21.35, 38.2),
        (21.1, 37.85),
        (21.6, 37.4),
        (21.7, 36.85),
        (22.1, 37.0),
        (22.4, 36.5),
        (22.7, 36.8),
        (23.1, 36.5),
        (22.9, 37.2),
        (22.75, 37.55),
        (23.4, 37.35),
        (23.1, 37.85),
        (23.6, 37.95),
        (24.0, 37.7),
        (24.0, 38.2),
        (23.0, 38.75),
        (22.9, 39.3),
        (23.3, 39.2),
        (22.9, 39.8),
        (22.6, 40.3),
        (22.9, 40.6),
        (23.4, 40.2),
        (23.7, 39.95),
        (23.9, 40.2),
        (24.3, 40.15),
        (23.8, 40.7),
        (24.5, 40.95),
        (25.5, 40.9),
        (26.1, 40.7),
        (26.2, 40.1),
        (26.7, 40.45),
        (27.3, 40.75),
        (28.0, 41.0),
        (29.0, 41.1),
        (29.0, 42.5),
    ],
    // Euboea, Crete, Cyprus, Rhodes
    &[(23.0, 38.95), (23.6, 38.6), (24.1, 38.2), (24.55, 38.0), (24.3, 38.6), (23.3, 39.0)],
    &[
        (23.55, 35.3),
        (23.7, 35.5),
        (24.3, 35.4),
        (25.1, 35.35),
        (25.7, 35.3),
        (26.3, 35.2),
        (26.2, 35.0),
        (25.4, 34.95),
        (24.7, 34.93),
        (24.0, 35.2),
    ],
    &[
        (32.3, 35.05),
        (32.9, 35.15),
        (33.0, 35.4),
        (33.7, 35.4),
        (34.55, 35.68),
        (33.95, 35.2),
        (34.05, 34.97),
        (33.6, 34.82),
        (33.0, 34.58),
        (32.45, 34.72),
    ],
    &[(27.7, 36.1), (28.2, 36.45), (28.1, 36.0)],
    // Anatolia, the Levant, Egypt, Libya
    &[
        (29.2, 42.5),
        (29.15, 41.2),
        (29.3, 40.75),
        (28.0, 40.45),
        (27.3, 40.4),
        (26.7, 40.1),
        (26.2, 39.9),
        (26.1, 39.5),
        (26.9, 39.5),
        (26.8, 39.0),
        (27.0, 38.5),
        (26.3, 38.3),
        (26.8, 38.05),
        (27.2, 37.8),
        (27.2, 37.3),
        (27.6, 37.0),
        (27.4, 36.7),
        (28.2, 36.75),
        (28.7, 36.7),
        (29.2, 36.25),
        (29.9, 36.2),
        (30.5, 36.35),
        (30.7, 36.85),
        (31.3, 36.8),
        (32.1, 36.4),
        (32.8, 36.05),
        (33.7, 36.2),
        (34.3, 36.6),
        (34.9, 36.75),
        (35.6, 36.6),
        (36.15, 36.85),
        (35.8, 36.3),
        (35.9, 35.9),
        (35.75, 35.5),
        (35.95, 35.2),
        (35.9, 34.65),
        (35.65, 34.25),
        (35.6, 33.95),
        (35.35, 33.55),
        (35.2, 33.2),
        (35.05, 32.85),
        (34.9, 32.5),
        (34.7, 31.95),
        (34.3, 31.4),
        (33.7, 31.1),
        (33.0, 31.1),
        (32.3, 31.25),
        (31.8, 31.5),
        (31.0, 31.6),
        (30.4, 31.45),
        (29.9, 31.2),
        (29.0, 30.83),
        (28.0, 31.05),
        (27.2, 31.4),
        (26.0, 31.5),
        (25.1, 31.6),
        (24.9, 31.95),
        (23.2, 32.2),
        (23.1, 32.65),
        (22.0, 32.93),
        (21.3, 32.75),
        (20.6, 32.55),
        (20.05, 32.0),
        (20.1, 31.2),
        (19.9, 30.75),
        (19.2, 30.3),
        (18.2, 30.45),
        (17.4, 30.95),
        (16.0, 31.25),
        (15.4, 31.7),
        (15.2, 32.35),
        (14.2, 32.7),
        (13.2, 32.9),
        (12.3, 32.85),
        (11.2, 33.2),
        (10.9, 33.7),
        (10.1, 33.9),
        (10.1, 34.3),
        (10.7, 34.7),
        (11.1, 35.2),
        (10.7, 35.7),
        (10.5, 36.3),
        (11.05, 37.05),
        (10.4, 36.75),
        (10.2, 37.2),
        (9.8, 37.34),
        (8.8, 37.0),
        (7.9, 36.95),
        (6.5, 37.05),
        (5.3, 36.7),
        (4.0, 36.9),
        (3.0, 36.8),
        (2.0, 36.57),
        (0.9, 36.4),
        (0.0, 35.85),
        (-0.7, 35.75),
        (-1.3, 35.35),
        (-2.1, 35.1),
        (-2.95, 35.3),
        (-3.9, 35.2),
        (-4.7, 35.25),
        (-5.3, 35.38),
        (-5.45, 35.66),
        (-5.95, 35.6),
        (-6.15, 35.2),
        (-6.55, 34.4),
        (-7.0, 33.9),
        (-7.7, 33.6),
        (-8.6, 33.15),
        (-9.3, 32.4),
        (-9.8, 31.5),
        (-9.7, 30.6),
        (-9.9, 29.8),
        (-10.3, 29.2),
        (-11.5, 28.0),
        (39.0, 28.0),
        (39.0, 42.5),
    ],
];
/// Small islands: a centre and a radius in degrees.
const ISLES: &[(f32, f32, f32)] = &[
    (25.5, 37.05, 0.15),
    (24.4, 36.7, 0.1),
    (25.9, 37.6, 0.1),
    (25.15, 37.1, 0.12),
    (24.9, 37.8, 0.13),
    (26.2, 39.2, 0.27),
    (26.05, 38.4, 0.18),
    (26.8, 37.73, 0.17),
    (27.1, 36.8, 0.12),
    (25.2, 39.9, 0.17),
    (19.8, 39.6, 0.18),
    (20.6, 38.25, 0.2),
    (20.8, 37.8, 0.13),
    (14.4, 35.9, 0.12),
    (23.0, 36.25, 0.1),
    (24.6, 40.7, 0.12),
    (35.86, 34.87, 0.05),
    (10.95, 33.8, 0.12),
    (4.05, 39.95, 0.2),
    (1.42, 38.98, 0.2),
    (1.45, 38.68, 0.07),
    (8.42, 39.02, 0.08),
];
/// Rivers from source to mouth: name for the reader, width at the mouth, course.
pub const RIVERS: &[(&str, f32, &[P])] = &[
    ("Nile", 14.0, &[(31.35, 28.6), (31.1, 29.0), (31.3, 29.45), (31.2, 29.8), (31.2, 30.1)]),
    ("Nile, Canopic mouth", 8.0, &[(31.2, 30.05), (30.85, 30.35), (30.5, 30.65), (30.25, 31.1), (29.95, 31.6)]),
    ("Nile, Bolbitine mouth", 6.0, &[(30.62, 30.54), (30.7, 30.9), (30.55, 31.25), (30.5, 31.9)]),
    ("Nile, Sebennytic mouth", 7.5, &[(31.2, 30.05), (31.22, 30.45), (31.1, 30.9), (31.15, 31.3), (31.08, 32.0)]),
    ("Nile, Phatnitic mouth", 6.5, &[(31.21, 30.4), (31.55, 30.75), (31.62, 31.15), (31.8, 31.9)]),
    ("Nile, Pelusiac mouth", 7.0, &[(31.2, 30.05), (31.6, 30.35), (32.05, 30.7), (32.6, 31.5)]),
    ("Jordan", 4.5, &[(35.85, 33.1), (35.62, 32.98), (35.6, 32.85), (35.52, 32.5), (35.58, 32.1), (35.5, 31.55)]),
    ("Orontes", 5.0, &[(36.4, 34.2), (36.55, 34.7), (36.7, 35.1), (36.35, 35.6), (36.3, 36.1), (35.6, 36.05)]),
    ("Litani", 3.0, &[(36.1, 34.0), (35.75, 33.65), (35.5, 33.42), (35.0, 33.42)]),
    ("Euphrates", 9.0, &[(38.0, 38.9), (37.3, 38.3), (37.7, 37.6), (37.0, 37.2), (37.3, 36.5), (38.2, 35.9)]),
    ("Pyramus", 5.0, &[(36.9, 38.1), (36.3, 37.7), (35.8, 37.3), (35.5, 36.95), (35.5, 36.3)]),
    (
        "Halys",
        8.0,
        &[
            (37.2, 39.8),
            (35.9, 39.1),
            (34.6, 38.9),
            (33.7, 39.5),
            (33.9, 40.3),
            (34.8, 40.7),
            (35.4, 41.2),
            (35.9, 41.8),
        ],
    ),
    ("Sangarius", 6.0, &[(31.2, 38.9), (31.9, 39.5), (30.9, 39.9), (30.2, 40.3), (30.6, 40.8), (30.6, 41.3)]),
    ("Maeander", 5.0, &[(30.0, 38.2), (29.4, 38.1), (28.9, 37.85), (28.2, 37.9), (27.7, 37.7), (26.9, 37.5)]),
    ("Hermus", 5.0, &[(29.6, 39.0), (28.8, 38.65), (28.0, 38.6), (27.4, 38.65), (26.7, 38.6)]),
    ("Hebrus", 6.0, &[(24.6, 42.2), (25.6, 42.0), (26.5, 41.6), (26.35, 41.1), (26.0, 40.4)]),
    ("Strymon", 5.0, &[(23.0, 42.3), (23.2, 41.6), (23.5, 41.2), (23.95, 40.45)]),
    ("Axius", 6.0, &[(21.5, 42.0), (22.0, 41.6), (22.5, 41.1), (22.8, 40.2)]),
    ("Achelous", 4.0, &[(21.3, 39.7), (21.25, 39.2), (21.4, 38.8), (21.0, 38.2)]),
    ("Peneius", 4.0, &[(21.5, 39.75), (22.0, 39.55), (22.5, 39.7), (23.0, 39.95)]),
    ("Volturnus", 3.5, &[(14.3, 41.5), (14.5, 41.2), (13.7, 41.0)]),
    ("Bagradas", 6.0, &[(7.4, 36.0), (8.2, 36.4), (8.8, 36.35), (9.4, 36.7), (9.9, 36.75), (10.35, 37.15)]),
    ("Baetis", 7.0, &[(-3.0, 37.95), (-4.2, 38.0), (-4.9, 37.85), (-6.0, 37.45), (-6.2, 36.95), (-6.5, 36.65)]),
    ("Anas", 5.5, &[(-3.4, 39.15), (-5.0, 39.0), (-6.3, 38.95), (-7.0, 38.85), (-7.55, 37.9), (-7.4, 37.0)]),
    ("Tagus", 7.0, &[(-2.0, 40.35), (-3.8, 39.95), (-6.0, 39.75), (-7.8, 39.5), (-8.7, 39.0), (-9.35, 38.6)]),
    ("Iber", 7.0, &[(-2.4, 42.6), (-0.9, 41.65), (0.3, 41.35), (0.45, 40.95), (1.0, 40.6)]),
    ("Lixus", 4.5, &[(-5.0, 34.75), (-5.5, 34.95), (-5.85, 35.0), (-6.3, 35.22)]),
    ("Subur", 5.0, &[(-4.6, 34.0), (-5.6, 34.35), (-6.2, 34.2), (-6.8, 34.35)]),
    ("Muluccha", 5.0, &[(-4.3, 33.1), (-3.3, 34.1), (-2.7, 34.7), (-2.35, 35.3)]),
    ("Chelif", 4.0, &[(2.8, 35.5), (2.4, 36.05), (1.2, 36.1), (-0.1, 36.1)]),
    ("Tiber", 4.0, &[(12.4, 43.0), (12.5, 42.3), (12.1, 41.6)]),
];
/// Mountain ranges: a ridge, how many rows of hills deep, and the size of a hill.
const RANGES: &[(&[P], i32, f32)] = &[
    (&[(15.4, 41.3), (15.7, 40.6), (16.2, 40.0), (16.35, 39.1), (16.2, 38.5)], 1, 17.0),
    (&[(13.6, 37.85), (14.4, 37.85), (14.95, 37.75)], 1, 17.0),
    (&[(9.1, 40.7), (9.2, 40.0), (9.0, 39.6)], 1, 15.0),
    (&[(20.3, 41.3), (20.9, 40.5), (21.1, 39.9), (21.7, 39.0)], 2, 18.0),
    (&[(23.6, 41.9), (24.6, 41.6), (25.4, 41.5)], 2, 17.0),
    (&[(22.1, 37.85), (22.3, 37.3)], 1, 15.0),
    (&[(24.0, 35.3), (24.8, 35.2), (25.5, 35.15)], 1, 13.0),
    (&[(32.75, 34.95), (33.15, 34.93)], 1, 14.0),
    (&[(28.7, 40.1), (29.4, 39.85)], 1, 17.0),
    (&[(28.4, 37.3), (29.3, 37.0), (30.2, 37.1)], 2, 16.0),
    (&[(31.5, 37.4), (32.4, 37.0), (33.5, 37.0), (34.4, 37.4), (35.1, 37.7), (36.2, 38.4)], 3, 18.0),
    (&[(33.0, 40.7), (34.4, 41.3), (36.6, 40.9)], 2, 17.0),
    (&[(36.45, 37.1), (36.25, 36.5)], 1, 13.0),
    (&[(36.05, 34.5), (35.85, 34.0), (35.65, 33.65)], 1, 14.0),
    (&[(36.5, 34.0), (36.2, 33.6), (35.95, 33.35)], 1, 14.0),
    (&[(35.2, 32.3), (35.1, 31.8), (35.0, 31.4)], 1, 12.0),
    (&[(36.0, 31.6), (35.8, 30.9), (35.6, 30.2)], 2, 15.0),
    (&[(33.6, 29.9), (34.2, 29.5)], 2, 17.0),
    (&[(7.6, 35.4), (8.5, 35.6), (9.3, 35.9)], 3, 18.0),
    (&[(21.2, 32.4), (22.2, 32.5)], 1, 14.0),
    (&[(11.0, 32.0), (12.4, 31.8), (13.4, 32.2)], 1, 15.0),
    (&[(-4.9, 36.95), (-3.3, 37.12), (-2.4, 37.6)], 2, 14.0),
    (&[(-6.8, 38.15), (-5.4, 38.3), (-3.9, 38.45)], 1, 15.0),
    (&[(-2.6, 41.4), (-1.7, 40.6), (-1.0, 40.0)], 2, 17.0),
    (&[(-7.2, 40.35), (-5.4, 40.35), (-4.0, 40.95)], 1, 17.0),
    (&[(-5.1, 35.35), (-4.4, 34.95), (-3.6, 34.75)], 1, 13.0),
    (&[(-8.9, 30.9), (-7.4, 31.3), (-5.6, 32.2), (-4.4, 32.8)], 3, 19.0),
    (&[(3.6, 36.35), (4.8, 36.3), (6.0, 36.45)], 1, 15.0),
    (&[(-1.4, 33.4), (1.3, 33.9), (3.8, 34.6), (6.2, 35.2)], 2, 17.0),
];
/// Trees: 0 cedar, 1 date palm, 2 olive, 3 papyrus.
const TREES: &[(u8, f32, f32)] = &[
    (0, 36.35, 34.75),
    (0, 36.15, 34.12),
    (0, 35.95, 33.75),
    (0, 36.55, 36.0),
    (0, 32.0, 37.9),
    (0, 35.4, 38.3),
    (1, 29.9, 30.35),
    (1, 30.4, 30.1),
    (1, 32.1, 30.1),
    (1, 32.7, 30.45),
    (1, 27.3, 30.15),
    (1, 27.5, 30.75),
    (1, 23.2, 31.0),
    (1, 21.2, 31.5),
    (1, 14.4, 31.6),
    (1, 17.0, 30.1),
    (1, 18.6, 30.1),
    (1, 8.4, 33.7),
    (1, 9.1, 33.4),
    (1, 35.85, 32.0),
    (1, 33.2, 30.6),
    (1, 36.9, 33.6),
    (2, 23.4, 38.3),
    (2, 21.8, 37.6),
    (2, 27.9, 38.3),
    (2, 28.0, 39.3),
    (2, 14.0, 37.5),
    (2, 17.7, 40.5),
    (2, 10.4, 35.3),
    (2, 10.2, 36.2),
    (2, 9.8, 34.8),
    (2, 30.6, 38.1),
    (2, 32.6, 38.2),
    (2, 33.9, 38.3),
    (2, 22.0, 40.4),
    (2, 27.3, 41.2),
    (3, 30.86, 30.95),
    (3, 31.37, 31.1),
    (3, 31.92, 30.98),
    (2, -4.9, 37.4),
    (2, -2.9, 39.2),
    (2, -7.9, 38.6),
    (2, -0.2, 41.0),
    (2, -4.6, 41.4),
    (2, -7.6, 41.3),
    (2, -5.9, 34.65),
    (2, 1.6, 35.4),
    (0, -4.7, 33.6),
    (0, 5.1, 35.7),
    (0, 15.4, 39.2),
    (1, -7.9, 32.4),
    (1, -2.4, 32.3),
    (1, 0.4, 32.2),
    (1, 5.2, 32.4),
    (1, 6.3, 33.7),
    (1, -3.4, 31.2),
    (1, 10.2, 32.4),
];

const PAPYRUS: u32 = 0xE6D2A2;
const INK: u32 = 0x3A2416;
const OCHRE: u32 = 0xB4532B;
const GREEN: u32 = 0x5F7F45;
const BLUE: u32 = 0x5E9AA5;
const LAPIS: u32 = 0x2F6480;
const CREAM: u32 = 0xF3E7C6;
const GOLD: u32 = 0xD49A3A;
const W: usize = 2000;
const H: usize = 1000;
/// The painted border.
const EDGE: f32 = 34.0;

fn to_line(p: P, a: P, b: P) -> f32 {
    // Degrees of longitude are shorter than degrees of latitude here.
    let k = 0.82;
    let (px, py, bx, by) = ((p.0 - a.0) * k, p.1 - a.1, (b.0 - a.0) * k, b.1 - a.1);
    let t = ((px * bx + py * by) / (bx * bx + by * by).max(1e-9)).clamp(0.0, 1.0);
    (px - bx * t).hypot(py - by * t)
}
/// Degrees inland; negative at sea.
fn inland(land: &[Vec<P>], p: P) -> f32 {
    let mut d = 99.0f32;
    let mut inside = false;
    for poly in land {
        let mut odd = false;
        for i in 0..poly.len() {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            d = d.min(to_line(p, a, b));
            if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 {
                odd = !odd;
            }
        }
        inside |= odd;
    }
    let mut v = if inside { d } else { -d };
    for (x, y, r) in ISLES {
        v = v.max(r - ((p.0 - x) * 0.82).hypot(p.1 - y));
    }
    v
}
/// A river's course with its bends, which no straight line between points has.
pub fn course(sheet: &Sheet, line: &[P], seed: i32, wild: f32) -> Vec<P> {
    let on: Vec<P> = line.iter().map(|p| sheet.at(*p)).collect();
    let p = curve(&on, 24);
    let n = p.len();
    let mut far = 0.0;
    (0..n)
        .map(|i| {
            let (a, b) = (p[i.saturating_sub(1)], p[(i + 1).min(n - 1)]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let long = dx.hypot(dy).max(1e-3);
            far += long / 2.0;
            // The ends stay where they were put.
            let hold = (i.min(n - 1 - i) as f32 / 12.0).min(1.0);
            let of = |k: f32, z: f32| noise([far * k, seed as f32 * 7.3, z]) - 0.5;
            let bend = (of(0.022, 3.0) * 34.0 + of(0.07, 9.0) * 17.0) * hold * wild;
            (p[i].0 - dy / long * bend, p[i].1 + dx / long * bend)
        })
        .collect()
}

/// Lakes on the Jordan: the middle and the half axes, in pixels.
const LAKES: &[(P, P)] = &[((35.6, 32.83), (6.0, 10.0)), ((35.48, 31.48), (8.0, 25.0))];
/// How deep inside a river each pixel lies, or how far from one: positive in the
/// water. Beyond `REACH` it is just far.
pub struct Waters(Vec<f32>);
const REACH: f32 = 46.0;
impl Waters {
    /// At a place on the sheet, in pixels.
    pub fn depth(&self, (x, y): P) -> f32 {
        self.0[(y.max(0.0) as usize).min(H - 1) * W + (x.max(0.0) as usize).min(W - 1)]
    }
    pub fn drawn(sheet: &Sheet) -> Waters {
        let mut all = vec![-REACH; W * H];
        let mut splat = |own: Vec<(P, P, f32, f32)>| {
            let mut near = std::collections::HashMap::new();
            for (a, b, wa, wb) in own {
                let (lx, ly) = (b.0 - a.0, b.1 - a.1);
                let long = (lx * lx + ly * ly).max(1e-6);
                let clip = |v: f32, n: usize| (v.max(0.0) as usize).min(n);
                for y in clip(a.1.min(b.1) - REACH, H)..clip(a.1.max(b.1) + REACH, H) {
                    for x in clip(a.0.min(b.0) - REACH, W)..clip(a.0.max(b.0) + REACH, W) {
                        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                        let t = (((px - a.0) * lx + (py - a.1) * ly) / long).clamp(0.0, 1.0);
                        let v = wa + (wb - wa) * t - (px - a.0 - lx * t).hypot(py - a.1 - ly * t);
                        let q: &mut f32 = near.entry(y * W + x).or_insert(-REACH);
                        *q = q.max(v);
                    }
                }
            }
            // Where two waters meet the bank between them is rounded off.
            for (i, v) in near {
                all[i] = swell(all[i], v, 5.0);
            }
        };
        for (i, (name, wide, line)) in RIVERS.iter().enumerate() {
            let great = name.starts_with("Nile");
            // The branches of the delta fan out calmly, or they would tangle.
            let p = course(sheet, line, i as i32, if great { 0.3 } else { 1.0 });
            let n = (p.len() - 1) as f32;
            // A river rises as a thread and opens at its mouth.
            let half = |i: usize| {
                let t = i as f32 / n;
                let grow = if great { 1.0 } else { t.powf(0.6) };
                (wide / 2.0 + 0.8) * grow * (1.0 + 0.5 * ((t - 0.8) / 0.2).max(0.0))
            };
            splat(p.windows(2).enumerate().map(|(i, s)| (s[0], s[1], half(i), half(i + 1))).collect());
        }
        for (p, r) in LAKES {
            let c = sheet.at(*p);
            splat(vec![((c.0, c.1 - r.1 + r.0), (c.0, c.1 + r.1 - r.0), r.0, r.0)]);
        }
        Waters(all)
    }
}
/// The larger of two, with the corner between them filled over `k`.
fn swell(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.max(b) + h * h * k * 0.25
}

/// One hill, as Assyrian carvers heaped them: a rounded scale with a rim.
fn hill(c: &mut Canvas, (x, y): P, r: f32, tint: V) {
    let dome = |k: f32| -> Vec<P> {
        (0..=14)
            .map(|i| i as f32 / 14.0 * std::f32::consts::PI)
            .map(|a| (x - a.cos() * r * k, y - a.sin().powf(0.8) * r * 1.25 * k))
            .collect()
    };
    c.fill(&dome(1.0), tint, 1.0);
    c.line(&dome(0.62), 1.6, mix(tint, hex(INK), 0.45));
    c.line(&dome(1.0), 2.4, hex(INK));
}
fn tree(c: &mut Canvas, kind: u8, (x, y): P) {
    let ink = hex(INK);
    match kind {
        0 => {
            // Flat shelves on a forked trunk, wide at the top.
            let bark = hex(0x6A4428);
            c.stroke(&[(x, y), (x, y - 17.0)], |t| 6.5 - 1.5 * t, bark, 1.0);
            c.stroke(&[(x, y - 15.0), (x - 7.0, y - 31.0)], |t| 4.0 - 1.5 * t, bark, 1.0);
            c.stroke(&[(x, y - 15.0), (x + 4.0, y - 38.0)], |t| 4.0 - 1.5 * t, bark, 1.0);
            for (dx, dy, w) in [(12.0, -17.0, 11.0), (-11.0, -21.0, 13.0), (9.0, -28.0, 14.0), (-4.0, -37.0, 14.0)] {
                let (a, b) = (x + dx, y + dy);
                let shelf =
                    [(a - w, b), (a - w * 0.6, b - 5.0), (a + w * 0.1, b - 7.0), (a + w * 0.7, b - 4.5), (a + w, b)];
                c.shape(&shelf, hex(0x4F7148), ink, 1.5);
            }
        }
        1 => {
            c.stroke(&curve(&[(x, y), (x + 1.5, y - 14.0), (x, y - 30.0)], 6), |t| 5.5 - 2.5 * t, hex(0x7A4A28), 1.0);
            for a in [-2.0f32, -1.25, -0.5, 0.5, 1.25, 2.0] {
                let (dx, dy) = (a * 10.0, -13.0 + a.abs() * 8.5);
                let leaf = curve(&[(x, y - 30.0), (x + dx * 0.55, y - 37.0 + dy * 0.45), (x + dx, y - 28.0 + dy)], 6);
                c.stroke(&leaf, |t| 5.5 - 4.0 * t, hex(GREEN), 1.0);
            }
            for s in [-1.0, 1.0] {
                c.fill(&ellipse((x + s * 4.0, y - 26.0), (2.6, 3.6), 10), hex(OCHRE), 1.0);
            }
        }
        2 => {
            c.line(&curve(&[(x, y), (x - 2.0, y - 8.0), (x + 1.0, y - 15.0)], 5), 3.6, hex(0x6A4428));
            for (dx, dy) in [(-8.0, -17.0), (8.0, -17.0), (0.0, -24.0)] {
                c.shape(&ellipse((x + dx, y + dy), (8.5, 7.0), 14), hex(0x7F9158), ink, 1.5);
            }
        }
        _ => {
            for a in [-1.0f32, 0.0, 1.0] {
                let top = (x + a * 9.0, y - 24.0 + a.abs() * 4.0);
                c.line(&curve(&[(x + a * 3.0, y), (x + a * 5.0, y - 12.0), top], 5), 2.0, hex(GREEN));
                let fan = [top, (top.0 - 6.0, top.1 - 8.0), (top.0, top.1 - 10.5), (top.0 + 6.0, top.1 - 8.0)];
                c.shape(&fan, hex(0x7C9A4E), ink, 1.2);
            }
        }
    }
}
/// A round ship under sail. `s` is 1 facing right and -1 facing left.
fn ship(c: &mut Canvas, (x, y): P, k: f32, s: f32) {
    let ink = hex(INK);
    let q = |u: f32, v: f32| (x + u * k * s, y + v * k);
    let hull = curve(&[q(-34.0, -10.0), q(-27.0, 4.0), q(-10.0, 10.0), q(12.0, 10.0), q(28.0, 3.0), q(34.0, -12.0)], 6);
    let mut body = hull.clone();
    body.extend([q(26.0, -5.0), q(0.0, 0.0), q(-26.0, -4.0)]);
    c.line(&[q(0.0, 0.0), q(0.0, -50.0)], 3.0 * k, ink);
    let sail = [q(-21.0, -46.0), q(21.0, -46.0), q(18.0, -30.0), q(22.0, -12.0), q(-22.0, -12.0), q(-18.0, -30.0)];
    c.fill(&sail, hex(CREAM), 1.0);
    for u in [-15.0, -3.0, 9.0] {
        c.fill(&[q(u, -46.0), q(u + 6.0, -46.0), q(u + 6.0, -12.0), q(u, -12.0)], hex(0x7A3A68), 1.0);
    }
    c.shape(&sail, hex(CREAM), ink, 0.1);
    for u in [-17.0, -5.0, 7.0] {
        c.fill(&[q(u, -45.5), q(u + 6.5, -45.5), q(u + 6.5, -12.5), q(u, -12.5)], hex(0x7A3A68), 1.0);
    }
    let mut ring = sail.to_vec();
    ring.push(sail[0]);
    c.line(&ring, 2.0 * k, ink);
    c.shape(&body, hex(OCHRE), ink, 2.2 * k);
    c.line(&[q(-24.0, 1.0), q(0.0, 5.0), q(25.0, 0.0)], 2.0 * k, hex(CREAM));
    // The horse's head at the prow, and a stern that curls inboard.
    let neck = curve(&[q(32.0, -8.0), q(37.0, -20.0), q(38.0, -29.0)], 5);
    c.stroke(&neck, |t| (8.0 - 2.0 * t) * k, ink, 1.0);
    c.stroke(&[q(37.0, -29.0), q(46.0, -24.0)], |t| (6.5 - 2.5 * t) * k, ink, 1.0);
    c.line(&[q(37.0, -30.0), q(36.0, -36.0)], 2.4 * k, ink);
    c.stroke(
        &curve(&[q(-33.0, -8.0), q(-40.0, -20.0), q(-36.0, -31.0), q(-29.0, -28.0)], 6),
        |t| (6.0 - 3.0 * t) * k,
        ink,
        1.0,
    );
    // Two steering oars.
    c.line(&[q(-27.0, -8.0), q(-34.0, 14.0)], 2.4 * k, ink);
}
fn fish(c: &mut Canvas, (x, y): P, k: f32, s: f32, tint: V) {
    let q = |u: f32, v: f32| (x + u * k * s, y + v * k);
    let body =
        curve(&[q(20.0, 0.0), q(8.0, -7.0), q(-8.0, -4.0), q(-15.0, 0.0), q(-8.0, 4.0), q(8.0, 7.0), q(20.0, 0.0)], 5);
    c.shape(&[q(-13.0, 0.0), q(-23.0, -8.0), q(-20.0, 0.0), q(-23.0, 8.0)], tint, hex(INK), 1.6 * k);
    c.shape(&body, tint, hex(INK), 1.8 * k);
    c.line(&curve(&[q(9.0, -6.0), q(7.0, 0.0), q(9.0, 6.0)], 4), 1.5 * k, hex(INK));
    c.fill(&ellipse(q(13.5, -1.5), (1.6 * k, 1.6 * k), 8), hex(INK), 1.0);
}
/// The winged horse of the sea that Tyre and Arwad put on their coins.
fn hippocamp(c: &mut Canvas, (x, y): P, k: f32) {
    let ink = hex(INK);
    let q = |u: f32, v: f32| (x + u * k, y + v * k);
    let spine = curve(
        &[q(20.0, -14.0), q(8.0, -4.0), q(-10.0, 4.0), q(-30.0, 2.0), q(-44.0, -8.0), q(-40.0, -20.0), q(-32.0, -17.0)],
        8,
    );
    c.stroke(&spine, |t| (19.0 * (1.0 - t).powf(0.8) + 3.5) * k, ink, 1.0);
    c.stroke(&spine, |t| (14.0 * (1.0 - t).powf(0.8) + 1.0) * k, hex(0xD8C08C), 1.0);
    let neck = curve(&[q(17.0, -12.0), q(24.0, -26.0), q(27.0, -36.0)], 6);
    c.stroke(&neck, |t| (16.0 - 5.0 * t) * k, ink, 1.0);
    c.stroke(&neck, |t| (11.5 - 4.5 * t) * k, hex(0xD8C08C), 1.0);
    let head = [q(24.0, -42.0), q(30.0, -42.0), q(43.0, -31.0), q(40.0, -26.0), q(29.0, -31.0)];
    c.shape(&head, hex(0xD8C08C), ink, 2.0 * k);
    c.fill(&ellipse(q(31.0, -37.0), (1.5 * k, 1.5 * k), 8), ink, 1.0);
    c.line(&[q(25.0, -42.0), q(25.0, -49.0)], 2.6 * k, ink);
    for i in 0..5 {
        let (u, v) = (22.0 - i as f32 * 2.6, -40.0 + i as f32 * 6.0);
        c.line(&[q(u, v), q(u - 7.0, v + 1.0)], 2.6 * k, hex(OCHRE));
    }
    for (a, b) in [((26.0, -6.0), (38.0, -10.0)), ((22.0, -2.0), (35.0, 1.0))] {
        c.line(&[q(18.0, -8.0), q(a.0, a.1), q(b.0, b.1)], 3.6 * k, ink);
    }
    for i in 0..5 {
        let f = i as f32;
        let feather =
            curve(&[q(8.0, -8.0), q(-2.0 - f * 3.0, -26.0 + f * 3.0), q(-14.0 - f * 4.0, -36.0 + f * 7.0)], 5);
        c.stroke(&feather, |t| (6.5 - 2.0 * t) * k, ink, 1.0);
        c.stroke(&feather, |t| (3.6 - 1.0 * t) * k, hex([LAPIS, OCHRE][i % 2]), 1.0);
    }
    c.shape(&[q(-34.0, -17.0), q(-26.0, -28.0), q(-28.0, -16.0), q(-22.0, -9.0)], hex(LAPIS), ink, 1.8 * k);
}
/// The winged disc that spreads over Phoenician doorways.
pub fn winged_sun(c: &mut Canvas, (x, y): P, k: f32) {
    let ink = hex(INK);
    for s in [-1.0f32, 1.0] {
        let q = |u: f32, v: f32| (x + u * k * s, y + v * k);
        for (row, tint) in [(2, LAPIS), (1, OCHRE), (0, GREEN)] {
            let (long, deep) = (70.0 + row as f32 * 42.0, 13.0 + row as f32 * 9.0);
            let wing =
                [q(12.0, -10.0), q(long, -15.0), q(long + 7.0, -8.0), q(long * 0.75, deep * 0.55), q(14.0, deep)];
            c.shape(&wing, hex(tint), ink, 2.0 * k);
            let n = 6 + row * 4;
            for i in 1..n {
                let u = 14.0 + (long - 14.0) * i as f32 / n as f32;
                c.line(
                    &[q(u, -11.0 - 3.0 * i as f32 / n as f32), q(u * 0.96, deep * (1.0 - 0.75 * i as f32 / n as f32))],
                    1.3 * k,
                    hex(CREAM),
                );
            }
        }
        // A cobra on each side of the disc.
        let snake = curve(&[q(9.0, 14.0), q(20.0, 24.0), q(12.0, 32.0), q(22.0, 38.0), q(28.0, 28.0)], 6);
        c.stroke(&snake, |t| (3.0 + 4.0 * t * t) * k, ink, 1.0);
    }
    c.shape(&ellipse((x, y), (17.0 * k, 17.0 * k), 28), hex(OCHRE), ink, 2.6 * k);
    c.shape(&ellipse((x, y), (10.5 * k, 10.5 * k), 24), hex(GOLD), ink, 1.4 * k);
}
/// A fan of petals over two curling leaves: the palmette of the ivories.
pub fn palmette(c: &mut Canvas, (x, y): P, k: f32, up: (f32, f32), tint: V) {
    let ink = hex(INK);
    let q = |u: f32, v: f32| (x + (u * -up.1 + v * up.0) * k, y + (u * up.0 + v * up.1) * k);
    for a in [-1.15f32, 1.15, -0.75, 0.75, -0.36, 0.36, 0.0] {
        let tip = (a.sin() * 13.0, 3.0 + a.cos() * 13.0);
        let side = (a.cos() * 2.6, -a.sin() * 2.6);
        let mid = (tip.0 * 0.72, 3.0 + (tip.1 - 3.0) * 0.72);
        let petal =
            [q(0.0, 2.0), q(mid.0 + side.0, mid.1 + side.1), q(tip.0, tip.1), q(mid.0 - side.0, mid.1 - side.1)];
        c.shape(&petal, tint, ink, 1.2 * k);
    }
    for s in [-1.0, 1.0] {
        let curl = [q(0.0, 0.0), q(s * 6.0, -1.0), q(s * 10.0, 2.5), q(s * 8.5, 6.0), q(s * 6.0, 4.0)];
        c.line(&curve(&curl, 5), 2.0 * k, ink);
    }
}
fn border(c: &mut Canvas) {
    let (w, h, e) = (W as f32, H as f32, EDGE);
    for (a, b) in [((0.0, 0.0), (w, e)), ((0.0, h - e), (w, h)), ((0.0, 0.0), (e, h)), ((w - e, 0.0), (w, h))] {
        c.fill(&[(a.0, a.1), (b.0, a.1), (b.0, b.1), (a.0, b.1)], hex(0xDDBF86), 1.0);
    }
    let ring = |m: f32| [(m, m), (w - m, m), (w - m, h - m), (m, h - m), (m, m)];
    c.line(&ring(4.0), 5.0, hex(OCHRE));
    c.line(&ring(e), 5.0, hex(INK));
    c.line(&ring(e - 5.5), 2.4, hex(LAPIS));
    // Buds and palmettes by turns, joined by arcs, all growing inwards.
    let mut side = |from: P, to: P, up: P| {
        let long = (to.0 - from.0).abs() + (to.1 - from.1).abs();
        let n = (long / 36.0).round() as i32;
        let step = ((to.0 - from.0) / n as f32, (to.1 - from.1) / n as f32);
        for i in 0..n {
            let p = (from.0 + step.0 * (i as f32 + 0.5), from.1 + step.1 * (i as f32 + 0.5));
            if i + 1 < n {
                let arc: Vec<P> = (0..=8)
                    .map(|j| j as f32 / 8.0)
                    .map(|t| {
                        let lift = (t * std::f32::consts::PI).sin() * 3.0 - 1.0;
                        (p.0 + step.0 * t - up.0 * lift, p.1 + step.1 * t - up.1 * lift)
                    })
                    .collect();
                c.line(&arc, 1.8, hex(INK));
            }
            if i % 2 == 0 {
                palmette(c, p, 1.08, up, hex([GREEN, LAPIS][(i / 2 % 2) as usize]));
            } else {
                let q = |u: f32, v: f32| (p.0 - u * up.1 + v * up.0, p.1 + u * up.0 + v * up.1);
                c.shape(
                    &[q(-2.0, 0.0), q(-5.5, 9.0), q(0.0, 17.0), q(5.5, 9.0), q(2.0, 0.0)],
                    hex(OCHRE),
                    hex(INK),
                    1.4,
                );
            }
        }
    };
    let m = 9.0;
    side((e, m), (w - e, m), (0.0, 1.0));
    side((e, h - m), (w - e, h - m), (0.0, -1.0));
    side((m, e), (m, h - e), (1.0, 0.0));
    side((w - m, e), (w - m, h - e), (-1.0, 0.0));
    for x in [e / 2.0, w - e / 2.0] {
        for y in [e / 2.0, h - e / 2.0] {
            c.shape(&ellipse((x, y), (11.0, 11.0), 20), hex(GOLD), hex(INK), 2.0);
            for a in 0..8 {
                let t = a as f32 * std::f32::consts::FRAC_PI_4;
                c.line(
                    &[(x + t.cos() * 3.5, y + t.sin() * 3.5), (x + t.cos() * 9.0, y + t.sin() * 9.0)],
                    2.0,
                    hex(OCHRE),
                );
            }
        }
    }
}

pub fn draw(sheet: &Sheet) -> Picture {
    // Rounded, as a brush would take them.
    let land: Vec<Vec<P>> = LAND
        .iter()
        .map(|l| {
            let ring: Vec<P> = l.iter().chain(&l[..1]).copied().collect();
            curve(&ring, 4)
        })
        .collect();
    let step = |a: f32, b: f32, x: f32| ((x - a) / (b - a)).clamp(0.0, 1.0);
    let waters = Waters::drawn(sheet);
    let mut c = Canvas::new(W, H, |x, y| {
        let p = sheet.degrees(x, y);
        // The sheet: strips laid across strips, worn and stained.
        let strips = noise([x * 0.9, y * 0.012, 5.0]) + noise([x * 0.012, y * 0.9, 6.0]) - 1.0;
        let sheets = ((x / 250.0).fract() < 0.008) as i32 as f32;
        let stain = fbm([x * 0.004, y * 0.004, 7.0]) - 0.5;
        let mut paper = add(hex(PAPYRUS), [strips * 0.085 + stain * 0.17 - sheets * 0.06; 3]);
        paper = mix(paper, hex(0xB98B4E), step(0.62, 0.8, fbm([x * 0.006, y * 0.006, 19.0])) * 0.3);
        // The brush rounds a coast and trembles a little.
        let tremble = (fbm([p.0 * 4.0, p.1 * 4.0, 1.0]) - 0.5) * 0.13;
        let shore = inland(&land, p) + tremble + (noise([p.0 * 9.0, p.1 * 9.0, 2.0]) - 0.5) * 0.07;
        // Rivers are cut out of the land, so that bank and coast are one line.
        let river = waters.depth((x, y)) * (sheet.lat.1 - sheet.lat.0) / H as f32;
        let d = -swell(-shore, river, 0.09);
        let uneven = fbm([x * 0.012, y * 0.02, 3.0]);
        let mut col = paper;
        if d > 0.0 {
            // A thin wash of green where rain falls, and bare sheet in the desert.
            let desert = step(33.6, 31.4, p.1 + (fbm([p.0, p.1, 3.0]) - 0.5) * 2.0);
            let wash = mix(hex(0xB9BC78), hex(0xE3BE7C), desert);
            col = mix(col, wash, 0.30 + 0.5 * uneven);
            // The delta, black with silt and green with crops.
            let delta = step(1.05, 0.55, (p.0 - 31.2).abs() * (1.1 + (31.5 - p.1).max(0.0) * 0.55))
                * step(30.1, 30.5, p.1)
                * step(32.0, 31.8, p.1);
            col = mix(col, hex(0x8FA35A), delta * 0.65);
            // Fields along the banks.
            col = mix(col, hex(0x8FA35A), step(-0.36, -0.04, river) * 0.5);
            col = mix(col, hex(0xC98F52), step(0.16, 0.0, shore) * 0.45);
        } else {
            col = mix(col, hex(BLUE), 0.62 + 0.45 * uneven);
            col = mix(col, hex(LAPIS), step(0.2, 2.2, -d) * 0.24);
            // Rows of zigzags stand for water, as they do in Egyptian writing.
            let row = (y / 17.0).floor();
            let shift = hash(row as i32, 0, 60) * 24.0;
            let tooth = (((x + shift) / 24.0).fract() - 0.5).abs() * 4.0 - 1.0;
            let off = (y - (row + 0.5) * 17.0 - tooth * 3.6).abs();
            let here = hash(((x + shift) / 24.0 / 9.0).floor() as i32, row as i32, 61);
            let ink = (1.7 - off).clamp(0.0, 1.0) * step(0.12, 0.3, -d) * if here > 0.12 { 0.38 } else { 0.0 };
            col = mix(col, hex(0x23506A), ink);
            // A pale line along the shore, as a painter leaves between two washes.
            let open = step(0.0, 0.05, -shore);
            col = mix(col, hex(CREAM), step(0.075, 0.045, -d) * 0.75 * open);
            col = mix(col, hex(0x7DB4BE), (1.0 - open) * 0.45);
        }
        // The coast itself, in black ink that thins and thickens.
        let nib = 0.008 + 0.016 * noise([x * 0.03, y * 0.03, 8.0]);
        // On a river the ink keeps to the bank, or it would fill the narrow ones.
        let bank = step(0.0, 0.05, shore);
        let line = d.abs().max(-d * bank * 9.0);
        let nib = nib * (1.0 - 0.3 * bank);
        mix(col, hex(INK), step(nib + 0.012, nib, line) * 0.9)
    });

    let tints = [0xB9764C, 0xC99261, 0xA88A5C, 0xBB6B52];
    for (n, (ridge, rows, size)) in RANGES.iter().enumerate() {
        let line = curve(&ridge.iter().map(|p| sheet.at(*p)).collect::<Vec<_>>(), 12);
        // Even steps along the ridge, then from the back to the front.
        let mut hills: Vec<P> = vec![];
        let mut next = 0.0;
        for s in line.windows(2) {
            next -= (s[1].0 - s[0].0).hypot(s[1].1 - s[0].1);
            if next <= 0.0 {
                next += size * 1.25;
                for r in 0..*rows {
                    let odd = if r % 2 == 1 { size * 0.62 } else { 0.0 };
                    hills.push((s[0].0 + odd, s[0].1 + (r as f32 - (*rows - 1) as f32 / 2.0) * size * 0.85));
                }
            }
        }
        hills.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.total_cmp(&b.0)));
        for (i, p) in hills.into_iter().enumerate() {
            let r = size * (0.9 + 0.25 * hash(n as i32, i as i32, 5));
            hill(&mut c, (p.0, p.1 + size * 0.5), r, hex(tints[(hash(i as i32, n as i32, 6) * 3.99) as usize]));
        }
    }
    let mut trees = TREES.to_vec();
    trees.sort_by(|a, b| b.2.total_cmp(&a.2));
    for (kind, x, y) in trees {
        tree(&mut c, kind, sheet.at((x, y)));
    }

    for (x, y, k, s) in sheet.ships {
        ship(&mut c, sheet.at((*x, *y)), *k, *s);
    }
    hippocamp(&mut c, sheet.at(sheet.beast), 1.35);
    for (x, y, k, s, tint) in sheet.fish {
        fish(&mut c, sheet.at((*x, *y)), *k, *s, hex(*tint));
    }
    winged_sun(&mut c, sheet.at(sheet.sun), 0.85);

    border(&mut c);
    // Years of hands: darker towards the edges, and lighter where it was folded.
    let mut out = c.picture();
    for (i, q) in out.px.iter_mut().enumerate() {
        let (x, y) = ((i % W) as f32, (i / W) as f32);
        let edge = x.min(y).min(W as f32 - x).min(H as f32 - y);
        let fold = [500.0, 1000.0, 1500.0].iter().map(|f| (x - f).abs()).fold(99.0, f32::min);
        let worn = noise([x * 0.05, y * 0.05, 90.0]) * noise([x * 0.4, y * 0.4, 91.0]);
        let light = (1.0 - fold / 3.0).max(0.0) * worn * 0.35 - (1.0 - edge / 120.0).max(0.0) * 0.10;
        for v in &mut q[..3] {
            *v = (*v + light).clamp(0.0, 1.0);
        }
    }
    out
}

/// The chart at another width, for the routes page.
pub fn reduced(p: &Picture, w: usize, h: usize) -> Picture {
    let (kx, ky) = (p.w as f32 / w as f32, p.h as f32 / h as f32);
    let mut o = Picture::new(w, h, 0, 0, |x, y| {
        let mut c = [0.0; 3];
        for k in 0..9 {
            let sx = ((x as f32 + ((k % 3) as f32 + 0.5) / 3.0) * kx) as usize;
            let sy = ((y as f32 + ((k / 3) as f32 + 0.5) / 3.0) * ky) as usize;
            let q = p.px[sy.min(p.h - 1) * p.w + sx.min(p.w - 1)];
            c = add(c, [q[0], q[1], q[2]]);
        }
        [c[0] / 9.0, c[1] / 9.0, c[2] / 9.0, 1.0]
    });
    o.sharpen(0.2);
    o
}
