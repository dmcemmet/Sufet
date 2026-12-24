//! Tunes for the city's moods, and slow music for its quiet hours.
//!
//! The tunes are written as numbered notes of a mode.
//!
//! One token is one step: `1`-`7` a note, `'` an octave up, `,` an octave down,
//! `-` holds the last note, `.` is silence, `|` is only for the eye. The modes
//! are seven-note tunings of the kind that Babylonian and Ugaritic tablets
//! describe; the tunes are new.
use crate::instruments::*;
use crate::{Rng, Sound};

/// Semitones of a mode above its first note.
type Mode = [i32; 7];
const DORIAN: Mode = [0, 2, 3, 5, 7, 9, 10];
const PHRYGIAN: Mode = [0, 1, 3, 5, 7, 8, 10];
const MIXOLYDIAN: Mode = [0, 2, 4, 5, 7, 9, 10];

struct Note {
    step: usize,
    long: usize,
    /// Semitones above the first note of the mode.
    pitch: i32,
}
fn read(tune: &str, mode: &Mode) -> (Vec<Note>, usize) {
    let mut out: Vec<Note> = vec![];
    let mut step = 0;
    for t in tune.split_whitespace().filter(|t| *t != "|") {
        match t.as_bytes()[0] {
            b'-' => out.last_mut().expect("a note to hold").long += 1,
            b'.' => {}
            d => {
                let up = t.matches('\'').count() as i32 - t.matches(',').count() as i32;
                out.push(Note { step, long: 1, pitch: mode[(d - b'1') as usize] + 12 * up });
            }
        }
        step += 1;
    }
    (out, step)
}
fn hz(semitones: i32) -> f32 {
    440.0 * 2f32.powf((semitones - 69) as f32 / 12.0)
}

struct Piece {
    s: Sound,
    /// Seconds a step.
    beat: f32,
    /// The mode's first note, as a MIDI number.
    root: i32,
    mode: Mode,
    g: Rng,
}
impl Piece {
    fn new(steps: usize, beat: f32, root: i32, mode: Mode, seed: u32) -> Piece {
        Piece { s: Sound::silent(steps as f32 * beat), beat, root, mode, g: Rng(seed) }
    }
    /// Hands are never exactly on time or equally strong.
    fn human(&mut self, step: usize) -> (f32, f32, u32) {
        let at = step as f32 * self.beat + self.g.range(0.0, 0.014);
        let accent = if step.is_multiple_of(4) { 1.0 } else { 0.84 };
        (at, accent * self.g.range(0.88, 1.0), (self.g.unit() * 1e9) as u32)
    }
    fn lyre(&mut self, from: usize, tune: &str, octave: i32, gain: f32, pan: f32) -> usize {
        let (notes, steps) = read(tune, &self.mode);
        for n in notes {
            let (at, f, seed) = self.human(from + n.step);
            let v = lyre(hz(self.root + n.pitch + 12 * octave), 2.6, f * 0.85, seed);
            self.s.add(at, &v, gain, pan);
        }
        steps
    }
    fn pipe(&mut self, from: usize, tune: &str, octave: i32, gain: f32, pan: f32) -> usize {
        let (notes, steps) = read(tune, &self.mode);
        for n in notes {
            let (at, f, seed) = self.human(from + n.step);
            let long = n.long as f32 * self.beat * 0.96 + 0.05;
            let v = pipe(hz(self.root + n.pitch + 12 * octave), long, f * 0.8, seed);
            self.s.add(at, &v, gain, pan);
        }
        steps
    }
    /// `D` deep, `t` rim, `c` cymbal, `.` nothing; repeated to fill `steps`.
    fn drums(&mut self, from: usize, steps: usize, pattern: &str, gain: f32) {
        let p: Vec<char> = pattern.chars().filter(|c| !c.is_whitespace()).collect();
        for i in 0..steps {
            let (at, f, seed) = self.human(from + i);
            match p[i % p.len()] {
                'D' => self.s.add(at, &drum(true, f, seed), gain, -0.1),
                't' => self.s.add(at, &drum(false, f * 0.8, seed), gain * 0.7, 0.2),
                'c' => self.s.add(at, &cymbal(f * 0.5, 0.7, seed), gain * 0.35, 0.45),
                _ => {}
            }
        }
    }
    fn drone(&mut self, from: usize, steps: usize, degree: usize, octave: i32, gain: f32) {
        let f = hz(self.root + self.mode[degree - 1] + 12 * octave);
        // Overlap, so that there is no gap between one breath and the next.
        let v = drone(f, steps as f32 * self.beat + 2.5);
        self.s.add(from as f32 * self.beat, &v, gain, 0.0);
    }
    fn end(mut self, echo: f32) -> Sound {
        self.s.echo(echo, 2.2);
        self.s.master(0.8)
    }
}

/// Pieces without a beat: long breaths over a drone, and notes that fall when
/// they like. Each keeps to a few steps of its mode, so nothing jars.
impl Piece {
    fn slow(seconds: f32, root: i32, mode: Mode, seed: u32) -> Piece {
        Piece { s: Sound::silent(seconds), beat: 1.0, root, mode, g: Rng(seed) }
    }
    fn degree(&self, d: i32) -> i32 {
        self.root + self.mode[d.rem_euclid(7) as usize] + 12 * d.div_euclid(7)
    }
    /// Chords that rise and fade into each other round the whole loop.
    fn breaths(&mut self, chords: &[[i32; 3]], octave: i32, gain: f32) {
        let every = self.s.len() as f32 / crate::RATE as f32 / chords.len() as f32;
        for (i, c) in chords.iter().enumerate() {
            for (j, d) in c.iter().enumerate() {
                let f = hz(self.degree(*d) + 12 * octave);
                let v = choir(f, every * 1.5, (i * 3 + j) as u32 * 911 + 7);
                self.s.add(i as f32 * every, &v, gain, [-0.45, 0.4, 0.0][j]);
            }
        }
    }
    /// Lyre notes that wander among the steps allowed, in twos and threes.
    fn wander(&mut self, steps: &[i32], gap: (f32, f32), octave: i32, gain: f32) {
        let end = self.s.len() as f32 / crate::RATE as f32;
        let (mut at, mut i) = (self.g.range(0.5, 2.0), steps.len() as i32 / 2);
        while at < end {
            for _ in 0..1 + (self.g.unit() * 3.0) as usize {
                i = (i + (self.g.unit() * 5.0) as i32 - 2).clamp(0, steps.len() as i32 - 1);
                let f = hz(self.degree(steps[i as usize]) + 12 * octave);
                let (force, seed) = (self.g.range(0.35, 0.7), (self.g.unit() * 1e9) as u32);
                let pan = self.g.range(-0.5, 0.5);
                self.s.add(at, &lyre(f, 3.6, force, seed), gain, pan);
                at += self.g.range(0.28, 0.75);
            }
            at += self.g.range(gap.0, gap.1);
        }
    }
    /// A far pipe: a held note, sometimes with a step to it.
    fn calls(&mut self, at: &[(f32, i32, i32)], octave: i32, gain: f32) {
        for (t, a, b) in at {
            let seed = (self.g.unit() * 1e9) as u32;
            let (f, h) = (hz(self.degree(*a) + 12 * octave), hz(self.degree(*b) + 12 * octave));
            self.s.add(*t, &pipe(f, 1.1, 0.45, seed), gain, 0.5);
            self.s.add(*t + 1.0, &pipe(h, 3.2, 0.5, seed / 2), gain, 0.5);
        }
    }
}

/// Late summer: flat sea, and nobody in a hurry.
pub fn still_water() -> Sound {
    let mut p = Piece::slow(112.0, 57, MIXOLYDIAN, 71);
    p.breaths(&[[0, 4, 9], [3, 7, 9], [0, 4, 8], [-1, 3, 8], [0, 4, 9], [5, 9, 11], [3, 7, 9], [0, 4, 7]], 0, 0.13);
    p.wander(&[0, 1, 2, 4, 5, 7, 8, 9], (2.4, 5.0), 0, 0.5);
    p.calls(&[(26.0, 8, 9), (61.0, 11, 9), (93.0, 5, 4)], 0, 0.10);
    p.s.echo(1.1, 4.5);
    p.s.master(0.6)
}
/// The rains: low clouds, a drip from the eaves, a hum indoors.
pub fn winter_rain() -> Sound {
    let mut p = Piece::slow(108.0, 50, DORIAN, 83);
    p.breaths(&[[0, 4, 9], [0, 5, 9], [-2, 5, 7], [-1, 4, 8], [0, 4, 7], [3, 7, 9]], 0, 0.15);
    p.wander(&[7, 9, 10, 11, 13, 14], (3.0, 6.5), 0, 0.42);
    // Drops, always the same three jars under the eaves.
    for i in 0..46 {
        let (at, f, seed) = (i as f32 * 2.34 + p.g.range(0.0, 0.5), p.g.range(0.2, 0.5), i as u32 * 77 + 5);
        let d = [14, 11, 16][i % 3];
        p.s.add(at, &lyre(hz(p.degree(d) + 12), 1.2, f, seed), 0.22, [-0.7, 0.6, 0.1][i % 3]);
    }
    p.calls(&[(38.0, 7, 8), (82.0, 9, 7)], 0, 0.09);
    p.s.echo(1.0, 4.0);
    p.s.master(0.6)
}
/// Smoke before the altar: voices, a sistrum, one deep drum.
pub fn incense() -> Sound {
    let mut p = Piece::slow(120.0, 52, PHRYGIAN, 97);
    p.breaths(&[[0, 4, 7], [1, 5, 8], [0, 4, 9], [-1, 3, 6], [0, 4, 7], [3, 7, 10], [1, 5, 8], [0, 4, 7]], 0, 0.17);
    p.wander(&[0, 1, 2, 3, 4, 5, 7], (4.0, 8.0), 0, 0.45);
    for i in 0..15 {
        let at = i as f32 * 8.0;
        p.s.add(at, &drum(true, 0.5, i * 5 + 1), 0.32, 0.0);
        p.s.add(at + 4.0, &cymbal(0.4, 2.4, i * 3 + 2), 0.10, 0.4);
    }
    p.calls(&[(47.0, 8, 7), (104.0, 4, 3)], 0, 0.10);
    p.s.echo(1.2, 5.0);
    p.s.master(0.6)
}
/// Raiders on the beach.
pub fn war() -> Sound {
    const A: &str = "1 - 1 2 3 - 2 1 | 5 - 4 3 2 - - . | 1 - 1 2 3 - 4 5 | 6 - 5 4 5 - - .";
    const LOW: &str = "1 1 . 1 1 . 1 . | 1 1 . 1 2 . 1 . | 1 1 . 1 1 . 1 . | 7, 7, . 7, 1 . . .";
    let mut p = Piece::new(32 * 8, 0.2, 50, PHRYGIAN, 101);
    p.drums(0, 32 * 8, "D . t D . t D t", 0.9);
    p.drums(0, 32 * 8, "D . . . . . . . | . . . . . . . . | D . . . . . . . | . . . . D . D .", 0.8);
    p.drums(32 * 4, 32 * 4, ". . c . . . c .", 0.6);
    for i in 0..8 {
        p.lyre(i * 32, LOW, 0, 0.6, -0.3);
        p.drone(i * 32, 32, 1, -1, 0.3);
    }
    for i in [2, 3, 6, 7] {
        p.pipe(i * 32, A, if i > 4 { 1 } else { 0 }, 0.34, 0.25);
    }
    for (i, f) in [(0, 0), (4, 0), (5, 4)] {
        let v = horn(hz(p.degree(f)), 1.6, 0.8);
        p.s.add(i as f32 * 6.4, &v, 0.35, -0.2);
    }
    p.end(0.35)
}

/// The menu: the open sea, and a tune that keeps setting out from home.
pub fn purple_sea() -> Sound {
    const A: &str = "1 - 5 - 4 3 4 - | 2 - 3 4 3 2 1 - | 7, - 1 2 3 - 5 - | 4 - 3 2 1 - - -";
    const B: &str = "5 - 1' - 7 6 7 - | 5 - 6 7 6 5 4 - | 3 - 4 5 6 - 5 4 | 3 - 2 1 2 - - -";
    const C: &str = "5 - 1' - 2' 1' 7 - | 6 - 7 6 5 4 5 - | 4 - 3 - 2 3 4 2 | 1 - - - - - - -";
    const LOW: &str = "1 5 1' 5 3 5 1' 5 | 1 5 1' 5 3 5 1' 5 | 7, 4 7 4 2 4 7 4 | 1 5 1' 5 3 5 1' 5";
    const LOW_B: &str = "1 5 1' 5 3 5 1' 5 | 4, 1 4 1 6, 1 4 1 | 6, 3 6 3 1 3 6 3 | 7, 4 7 4 2 4 7 4";
    let mut p = Piece::new(32 * 8, 0.31, 62, DORIAN, 11);
    for (i, low) in [LOW, LOW, LOW_B, LOW, LOW, LOW_B, LOW_B, LOW].into_iter().enumerate() {
        p.lyre(i * 32, low, -1, 0.42, -0.35);
        p.drone(i * 32, 32, 1, -2, 0.30);
    }
    for (i, t) in [(1, A), (2, B), (3, C), (6, B)] {
        p.lyre(i * 32, t, 0, 0.75, 0.2);
    }
    for (i, t) in [(4, A), (5, B), (7, C)] {
        p.pipe(i * 32, t, 0, 0.42, 0.25);
    }
    p.drums(3 * 32, 32 * 4, "D . . t . . D . | D . . t . t . .", 0.55);
    p.drums(4 * 32, 32 * 3, ". . . . . . . . | . . . . c . . .", 0.6);
    p.end(0.55)
}

/// A quiet city: a lyre alone, with a pipe answering from the next street.
pub fn morning() -> Sound {
    const A: &str = "3 - - 5 - - 6 - | 5 - - - - . . . | 2 - - 3 - - 5 - | 3 - - - - . . .";
    const B: &str = "6 - - 1' - - 2' - | 1' - 6 - 5 - - - | 3 - - 5 - 3 2 - | 1 - - - - . . .";
    const C: &str = "1 - 2 - 3 - 5 - | 6 - 5 - 3 - 5 - | 2 - 3 - 2 - 6, - | 1 - - - - . . .";
    const LOW: &str = "1 . 5 . 1' . 5 . | 1 . 5 . 3' . 5 . | 5, . 2 . 5 . 2 . | 1 . 5 . 1' . 5 .";
    const LOW_B: &str = "6, . 3 . 6 . 3 . | 4, . 1 . 4 . 1 . | 5, . 2 . 5 . 2 . | 1 . 5 . 1' . 5 .";
    let mut p = Piece::new(32 * 8, 0.36, 60, MIXOLYDIAN, 23);
    for (i, low) in [LOW, LOW, LOW_B, LOW, LOW, LOW_B, LOW_B, LOW].into_iter().enumerate() {
        p.lyre(i * 32, low, -1, 0.40, -0.3);
    }
    for (i, t) in [(0, A), (1, A), (2, B), (4, C), (6, B)] {
        p.lyre(i * 32, t, 0, 0.7, 0.15);
    }
    for (i, t) in [(3, C), (5, B), (7, A)] {
        p.pipe(i * 32, t, 0, 0.26, 0.5);
    }
    for i in [2, 5, 6] {
        p.drone(i * 32, 32, 1, -1, 0.14);
    }
    p.end(0.6)
}

/// A busy harbour, in seven: three steps and four.
pub fn harbour() -> Sound {
    const A: &str = "1 - 3 4 - 5 - | 7 - 5 4 3 4 - | 5 - 4 3 - 1 - | 2 3 2 1 - 7, -";
    const A2: &str = "1 - 3 4 - 5 - | 7 - 5 4 3 4 - | 5 - 4 3 4 3 2 | 1 - - 1 - - .";
    const B: &str = "1' - 7 5 - 7 - | 1' 2' 1' 7 - 5 - | 4 - 5 7 - 5 4 | 3 4 3 1 - 2 -";
    const B2: &str = "1' - 7 5 - 7 - | 3' 2' 1' 7 - 5 - | 4 5 4 3 - 2 3 | 1 - - 1 - - .";
    const LOW: &str = "1 . 5 1 . 5 . | 1 . 5 1 . 5 . | 7, . 4 7, . 4 . | 1 . 5 1 . 5 .";
    const LOW_B: &str = "1 . 5 1 . 5 . | 4 . 1' 4 . 1' . | 7, . 4 7, . 4 . | 1 . 5 1 . 5 .";
    let mut p = Piece::new(28 * 12, 0.205, 57, DORIAN, 37);
    let low = [LOW, LOW, LOW, LOW_B, LOW_B, LOW, LOW, LOW_B, LOW_B, LOW_B, LOW, LOW];
    for (i, t) in low.into_iter().enumerate() {
        p.lyre(i * 28, t, -1, 0.55, -0.3);
    }
    for (i, t) in [(1, A), (2, A2), (3, B), (4, B2), (7, B), (8, B2), (10, A), (11, A2)] {
        p.lyre(i * 28, t, 1, 0.55, 0.1);
    }
    for (i, t) in [(5, A), (6, A2), (7, B), (8, B2), (9, B2), (11, A2)] {
        p.pipe(i * 28, t, 1, 0.26, 0.35);
    }
    p.drums(0, 28 * 12, "D . t D . t .", 0.6);
    p.drums(28 * 3, 28 * 8, "c . . . . c . | . . . . c . .", 0.7);
    p.drums(28 * 5, 28 * 4, ". t . . t . t", 0.5);
    p.end(0.35)
}

/// Trouble: empty cisterns, and voices behind doors.
pub fn dry_well() -> Sound {
    const A: &str = "5 - - - 6 - 5 - | 4 - - - - - . . | 3 - - - 4 - 3 2 | 1 - - - - - . .";
    const B: &str = "1' - - - 2' - 1' - | 7 - 6 - 5 - - - | 6 - - 5 4 - 3 - | 2 - - - - - . .";
    const LOW: &str = "1 . . . 5 . . . | . . 1 . . . 2 . | 1 . . . 5 . . . | . . 1 . . . . .";
    let mut p = Piece::new(32 * 7, 0.38, 57, PHRYGIAN, 53);
    for i in 0..7 {
        p.drone(i * 32, 32, 1, -1, 0.42);
        p.lyre(i * 32, LOW, -1, 0.5, -0.3);
    }
    for i in [2, 5] {
        p.drone(i * 32, 32, 2, -1, 0.12);
    }
    for (i, t) in [(1, A), (3, B), (6, A)] {
        p.pipe(i * 32, t, 0, 0.36, 0.2);
    }
    for (i, t) in [(2, A), (4, B), (5, A)] {
        p.lyre(i * 32, t, 0, 0.6, 0.3);
    }
    p.drums(32, 32 * 6, "D . . . . . . . | . . . . . . D t", 0.6);
    p.end(0.7)
}
