//! Four pieces, written as numbered notes of a mode.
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
