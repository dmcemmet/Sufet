//! Atlases and fonts, built into the program.
use crate::Cut;
use ab_glyph::{Font, FontRef, ScaleFont};
use rayon::prelude::*;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

pub const PAGE: usize = 2048;
/// For each zoom the index, the pages, and how many more are made from the next zoom.
type Zoom = (&'static str, Vec<&'static [u8]>, usize);
fn atlas() -> [Zoom; 3] {
    include!("../../../assets/atlas/list.rs")
}

/// A picture on one page, and where to draw it relative to its origin.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sprite {
    pub layer: u8,
    pub x: u16,
    pub y: u16,
    pub w: u16,
    pub h: u16,
    pub ox: i16,
    pub oy: i16,
    /// Its empty corners.
    pub cut: Cut,
}
impl Sprite {
    /// The largest cuts that lose nothing of the picture.
    fn corners(&self, page: &[u8]) -> Cut {
        let (w, h) = (self.w as usize, self.h as usize);
        let mut least = [usize::MAX; 4];
        for y in 0..h {
            let at = ((self.y as usize + y) * PAGE + self.x as usize) * 4;
            let mut row = page[at..at + w * 4].chunks_exact(4).map(|p| p[3] > 0);
            let Some(left) = row.position(|p| p) else { continue };
            let right = row.rev().position(|p| p).unwrap_or(w - 1 - left);
            let down = h - 1 - y;
            for (n, (x, y)) in least.iter_mut().zip([(left, y), (right, y), (left, down), (right, down)]) {
                *n = (*n).min((x + 2 * y).div_ceil(2));
            }
        }
        crate::draw::fit(least.map(|n| n.min(PAGE) as i32), w as i32, h as i32)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Style {
    Small,
    Body,
    Bold,
    Head,
    Title,
    Huge,
}
impl Style {
    pub const ALL: [Style; 6] = [Style::Small, Style::Body, Style::Bold, Style::Head, Style::Title, Style::Huge];
    fn px(self) -> f32 {
        match self {
            Style::Small => 14.5,
            Style::Body | Style::Bold => 17.0,
            Style::Head => 17.0,
            Style::Title => 26.0,
            Style::Huge => 112.0,
        }
    }
    /// How much wider than drawn a stroke is, in pixels at interface scale 1.
    fn weight(self) -> f32 {
        match self {
            Style::Small | Style::Body => 0.25,
            Style::Bold | Style::Head => 0.6,
            Style::Title => 0.8,
            Style::Huge => 0.0,
        }
    }
    /// Distance between lines at interface scale 1.
    pub fn line(self) -> i32 {
        match self {
            Style::Small => 17,
            Style::Body | Style::Bold => 20,
            Style::Head => 23,
            Style::Title => 34,
            Style::Huge => 130,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Glyph {
    sprite: Sprite,
    advance: f32,
}

/// Pictures by name, each with its shadow if it casts one.
type Names = HashMap<String, (Sprite, Option<Sprite>), BuildHasherDefault<Quick>>;

/// A hash for the few thousand names that we wrote ourselves. The usual one
/// guards against strangers who choose names to collide, and takes longer.
#[derive(Default)]
struct Quick(u64);
impl Hasher for Quick {
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes.chunks(8) {
            let mut word = [0; 8];
            word[..b.len()].copy_from_slice(b);
            self.0 = (self.0.rotate_left(5) ^ u64::from_le_bytes(word)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        }
    }
    fn finish(&self) -> u64 {
        self.0 ^ self.0 >> 32
    }
}

/// Sprites the city view needs every frame, looked up once.
pub(crate) struct Tiles {
    /// shallow and deep: [phase][frame]
    pub sea: Vec<[Sprite; 8]>,
    pub shallow: Vec<[Sprite; 8]>,
    /// sand, grass, damp, fertile, stone: [kind][phase]
    /// By kind and place in the pattern, in four versions.
    pub ground: Vec<Vec<[Sprite; 4]>>,
    /// [corners][phase]
    pub mask: Vec<Vec<Sprite>>,
    /// [links][phase]
    pub road: Vec<Vec<Sprite>>,
    pub paved: Vec<Vec<Sprite>>,
    pub blank: Sprite,
}

pub struct Assets {
    /// Every page is `PAGE` pixels square, RGBA. Page 0 holds text and white.
    /// They are only for the renderers: a graphics card has its own copy, and
    /// then these 300 MB may be thrown away.
    pub pages: Vec<Vec<u8>>,
    sprites: [Names; 3],
    pub(crate) tiles: Vec<Tiles>,
    glyphs: HashMap<(Style, u8, char), Glyph>,
}

/// Characters beyond ASCII that the game writes.
const EXTRA: &str = "–—’‘“”„‹›×−·•…½éā\u{a0}ąćęłńóśźżĄĆĘŁŃÓŚŹŻ";

fn unpack(webp: &[u8]) -> Vec<u8> {
    let mut d = image_webp::WebPDecoder::new(std::io::Cursor::new(webp)).expect("atlas page");
    let mut px = vec![0; d.output_buffer_size().expect("a size")];
    assert!(d.has_alpha() && px.len() == PAGE * PAGE * 4, "an atlas page is RGBA, {PAGE} by {PAGE}");
    d.read_image(&mut px).expect("atlas page");
    px
}

/// Make the smaller pictures that are not in the files: zoom 1 from zoom 2, then
/// zoom 0 from zoom 1.
fn halve(atlas: &[Zoom; 3], pages: &mut [Vec<u8>], sprites: &[Names; 3]) {
    let mut end = pages.len() - atlas[2].1.len();
    for zoom in [1, 0] {
        let first = end - atlas[zoom].2;
        let mut work: Vec<Vec<(Sprite, Sprite)>> = vec![vec![]; end - first];
        for (name, both) in &sprites[zoom] {
            if both.0.layer as usize >= first {
                work[both.0.layer as usize - first].push((sprites[zoom + 1][name].0, both.0));
            }
        }
        let made: Vec<Vec<u8>> = work
            .par_iter()
            .map(|list| {
                let mut page = vec![0; PAGE * PAGE * 4];
                list.iter().for_each(|(from, to)| half(&pages[from.layer as usize], *from, &mut page, *to));
                page
            })
            .collect();
        pages[first..end].iter_mut().zip(made).for_each(|(old, new)| *old = new);
        end = first - atlas[zoom].1.len();
    }
}

/// A picture at half its size: four pixels become one, each counting by how much
/// it covers, and then the inside is made a little sharper.
fn half(source: &[u8], from: Sprite, page: &mut [u8], to: Sprite) {
    let (w, h) = (to.w as usize, to.h as usize);
    let (dx, dy) = ((from.ox - to.ox * 2) as usize, (from.oy - to.oy * 2) as usize);
    let mut soft = vec![[0.0f32; 4]; w * h];
    for y in 0..from.h as usize {
        let at = ((from.y as usize + y) * PAGE + from.x as usize) * 4;
        for (x, p) in source[at..at + from.w as usize * 4].chunks_exact(4).enumerate() {
            let (o, a) = (&mut soft[(y + dy) / 2 * w + (x + dx) / 2], p[3] as f32);
            (0..3).for_each(|c| o[c] += p[c] as f32 * a);
            o[3] += a;
        }
    }
    for p in &mut soft {
        let a = p[3].max(1.0);
        (0..3).for_each(|c| p[c] /= a);
        p[3] /= 4.0;
    }
    const FULL: f32 = 0.6 * 255.0;
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let mut p = soft[i];
            if p[3] > FULL {
                let near =
                    [(x > 0, i.wrapping_sub(1)), (x + 1 < w, i + 1), (y > 0, i.wrapping_sub(w)), (y + 1 < h, i + w)];
                let (mut sum, mut n) = ([0.0; 3], 0.0);
                for q in near.iter().filter(|q| q.0).map(|q| soft[q.1]).filter(|q| q[3] > FULL) {
                    (0..3).for_each(|c| sum[c] += q[c]);
                    n += 1.0;
                }
                if n > 0.0 {
                    (0..3).for_each(|c| p[c] += (p[c] - sum[c] / n) * 0.25);
                }
            }
            let at = ((to.y as usize + y) * PAGE + to.x as usize + x) * 4;
            // A number that does not fit becomes the nearest that does.
            page[at..at + 4].iter_mut().zip(p).for_each(|(o, v)| *o = (v + 0.5) as u8);
        }
    }
}

impl Assets {
    pub fn load() -> Assets {
        let atlas = atlas();
        let jobs: Vec<Option<&[u8]>> = atlas
            .iter()
            .flat_map(|(_, kept, made)| kept.iter().map(|p| Some(*p)).chain(std::iter::repeat_n(None, *made)))
            .collect();
        let mut pages = vec![vec![0u8; PAGE * PAGE * 4]];
        pages.par_extend(jobs.par_iter().map(|page| page.map_or_else(|| vec![0; PAGE * PAGE * 4], unpack)));
        let mut first = 1u8;
        let mut sprites = atlas.each_ref().map(|(index, list, made)| {
            let base = first;
            first += (list.len() + made) as u8;
            let all: HashMap<String, Sprite> = index
                .lines()
                .map(|l| {
                    let mut f = l.split(' ');
                    let name = f.next().unwrap().to_string();
                    let n: Vec<i32> = f.map(|v| v.parse().expect("atlas index")).collect();
                    (
                        name,
                        Sprite {
                            layer: base + n[0] as u8,
                            x: n[1] as u16,
                            y: n[2] as u16,
                            w: n[3] as u16,
                            h: n[4] as u16,
                            ox: n[5] as i16,
                            oy: n[6] as i16,
                            cut: [0; 4],
                        },
                    )
                })
                .collect();
            let shadow = |n: &str| all.get(&format!("shadow/{n}")).copied();
            all.iter().map(|(n, s)| (n.clone(), (*s, shadow(n)))).collect()
        });
        halve(&atlas, &mut pages, &sprites);
        sprites.par_iter_mut().for_each(|names| {
            names.par_iter_mut().for_each(|(_, (s, shadow))| {
                for s in std::iter::once(s).chain(shadow) {
                    s.cut = s.corners(&pages[s.layer as usize]);
                }
            })
        });
        let tiles = sprites.iter().map(Tiles::find).collect();
        let mut a = Assets { pages, sprites, tiles, glyphs: HashMap::new() };
        a.set_type();
        a
    }

    /// Draw every glyph at every size into page 0.
    fn set_type(&mut self) {
        let load = |b: &'static [u8]| FontRef::try_from_slice(b).expect("font");
        let cinzel = load(include_bytes!("../../../assets/fonts/Cinzel-Bold.ttf"));
        let heads = load(include_bytes!("../../../assets/fonts/Metamorphous-Regular.ttf"));
        let text = load(include_bytes!("../../../assets/fonts/Gabriela-Regular.ttf"));
        let page = &mut self.pages[0];
        // A white block for plain rectangles.
        for y in 0..4 {
            page[y * PAGE * 4..y * PAGE * 4 + 16].fill(255);
        }
        let (mut x, mut y, mut row) = (6usize, 0usize, 6usize);
        for scale in 1..=2u8 {
            for style in Style::ALL {
                let font = match style {
                    Style::Huge => &cinzel,
                    Style::Head | Style::Title => &heads,
                    _ => &text,
                };
                let f = font.as_scaled(style.px() * scale as f32);
                // Capitals and figures lie in the middle of their line, so that
                // sizes and signs in one row stand level.
                let tall =
                    |c| font.outline_glyph(f.glyph_id(c).with_scale(f.scale())).map_or(0.0, |o| -o.px_bounds().min.y);
                let base = match style {
                    Style::Huge => f.ascent(),
                    _ => ((style.line() * scale as i32) as f32 + tall('H')) / 2.0,
                };
                let base = base.round();
                // The largest size spells the name of the game and nothing else.
                let wanted = |c: &char| style != Style::Huge || c.is_ascii_uppercase() || *c == '?';
                for c in (' '..='~').chain(EXTRA.chars()).filter(wanted) {
                    let id = f.glyph_id(c);
                    let wider = style.weight() * scale as f32;
                    let mut g = Glyph { advance: f.h_advance(id) + wider * 0.6, ..Default::default() };
                    if let Some(o) = font.outline_glyph(id.with_scale(f.scale())) {
                        let b = o.px_bounds();
                        let (w, h) = ((b.width() + wider).ceil() as usize + 2, b.height().ceil() as usize + 1);
                        if x + w + 1 > PAGE {
                            (x, y, row) = (0, y + row, 0);
                        }
                        row = row.max(h + 1);
                        assert!(y + h < PAGE, "text page is full");
                        // The faces come in one weight: a stroke grows by being drawn again beside itself.
                        let mut ink = vec![0.0f32; w * h];
                        o.draw(|px, py, v| ink[py as usize * w + px as usize] = v.clamp(0.0, 1.0));
                        for i in 0..w * h {
                            let left = |n: usize| if i % w >= n { ink[i - n] } else { 0.0 };
                            let (whole, part) = (wider as usize, wider.fract());
                            let near = (0..=whole).map(left).fold(0.0, f32::max);
                            let v = near.max(near * (1.0 - part) + left(whole + 1) * part).max(left(whole + 1) * part);
                            let at = ((y + i / w) * PAGE + x + i % w) * 4;
                            page[at..at + 3].fill(255);
                            page[at + 3] = (v * 255.0) as u8;
                        }
                        g.sprite = Sprite {
                            layer: 0,
                            x: x as u16,
                            y: y as u16,
                            w: w as u16,
                            h: h as u16,
                            ox: b.min.x.floor() as i16,
                            oy: (base + b.min.y).floor() as i16,
                            cut: [0; 4],
                        };
                        x += w + 1;
                    }
                    self.glyphs.insert((style, scale, c), g);
                }
                // Every figure takes the same room, so that nothing moves when a number changes.
                let figures = || ('0'..='9').map(|c| (style, scale, c));
                let most = figures().filter_map(|k| self.glyphs.get(&k)).map(|g| g.advance).fold(0.0, f32::max);
                for k in figures() {
                    if let Some(g) = self.glyphs.get_mut(&k) {
                        g.sprite.ox += ((most - g.advance) / 2.0).round() as i16;
                        g.advance = most;
                    }
                }
            }
        }
    }

    /// Whether the faces have a letter.
    pub fn can_write(&self, c: char) -> bool {
        self.glyphs.contains_key(&(Style::Bold, 1, c))
    }

    /// `zoom` is 0, 1 or 2 for tiles 32, 64 or 128 pixels wide.
    pub fn sprite(&self, zoom: usize, name: &str) -> Option<Sprite> {
        self.shaded(zoom, name).map(|s| s.0)
    }
    /// A picture and its shadow, if it casts one.
    pub(crate) fn shaded(&self, zoom: usize, name: &str) -> Option<(Sprite, Option<Sprite>)> {
        self.sprites[zoom].get(name).copied()
    }
    fn glyph(&self, style: Style, scale: i32, c: char) -> Glyph {
        let k = (style, scale as u8, c);
        *self.glyphs.get(&k).unwrap_or_else(|| &self.glyphs[&(style, scale as u8, '?')])
    }
    /// Width in real pixels.
    pub fn width(&self, style: Style, scale: i32, text: &str) -> i32 {
        text.chars().map(|c| self.glyph(style, scale, c).advance).sum::<f32>().ceil() as i32
    }
    pub(crate) fn shape(&self, style: Style, scale: i32, text: &str, mut put: impl FnMut(Sprite, i32)) {
        let mut x = 0.0;
        for c in text.chars() {
            let g = self.glyph(style, scale, c);
            if g.sprite.w > 0 {
                put(g.sprite, x as i32);
            }
            x += g.advance;
        }
    }
}

impl Tiles {
    fn find(m: &Names) -> Tiles {
        let get = |n: String| m.get(&n).unwrap_or_else(|| panic!("atlas lacks {n}")).0;
        let water = |k: &str| (0..16).map(|p| std::array::from_fn(|f| get(format!("{k}/{p}/{f}")))).collect();
        let road = |k: &str| (0..16).map(|l| (0..4).map(|p| get(format!("{k}/{l}/{p}"))).collect()).collect();
        Tiles {
            sea: water("sea"),
            shallow: water("shallow"),
            ground: ["sand", "grass", "damp", "fertile", "stone", "clay"]
                .iter()
                .map(|k| (0..16).map(|p| std::array::from_fn(|v| get(format!("ground/{k}/{p}/{v}")))).collect())
                .collect(),
            mask: (0..15)
                .map(|m| {
                    (0..16).map(|p| if m == 0 { Sprite::default() } else { get(format!("mask/{m}/{p}")) }).collect()
                })
                .collect(),
            road: road("road"),
            paved: road("paved"),
            blank: get("blank".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_is_halved_by_what_it_covers() {
        // Two by two at the corner of a page: red, half clear blue, nothing, nothing.
        let mut from = vec![0u8; PAGE * PAGE * 4];
        from[..8].copy_from_slice(&[200, 0, 0, 255, 0, 0, 100, 85]);
        let mut to = vec![0u8; PAGE * PAGE * 4];
        let one = Sprite { w: 2, h: 2, ox: -4, oy: 6, ..Default::default() };
        let small = Sprite { x: 5, w: 1, h: 1, ox: -2, oy: 3, ..Default::default() };
        half(&from, one, &mut to, small);
        assert_eq!(to[20..24], [150, 0, 25, 85]);
        assert!(to[..20].iter().chain(&to[24..]).all(|v| *v == 0), "and nothing beside it");
    }
    #[test]
    fn small_pictures_are_the_large_ones_halved() {
        let a = Assets::load();
        for zoom in 0..2 {
            for (name, s) in a.sprites[zoom].iter().filter(|(n, _)| n.starts_with("house/")) {
                let (large, small) = (a.sprites[zoom + 1][name].0, s.0);
                assert_eq!((large.ox.div_euclid(2), large.oy.div_euclid(2)), (small.ox, small.oy), "{name}");
                let page = &a.pages[small.layer as usize];
                let row =
                    |y: usize| &page[((small.y as usize + y) * PAGE + small.x as usize) * 4..][..small.w as usize * 4];
                assert!((0..small.h as usize).any(|y| row(y).chunks(4).any(|p| p[3] == 255)), "{name} is empty");
            }
        }
    }
    #[test]
    fn both_typefaces_have_every_letter_that_the_game_writes() {
        let faces: [(&str, &[u8]); 2] = [
            ("headings", include_bytes!("../../../assets/fonts/Metamorphous-Regular.ttf")),
            ("text", include_bytes!("../../../assets/fonts/Gabriela-Regular.ttf")),
        ];
        for (name, bytes) in faces {
            let font = FontRef::try_from_slice(bytes).unwrap();
            let gone: String = (' '..='~').chain(EXTRA.chars()).filter(|c| font.glyph_id(*c).0 == 0).collect();
            assert!(gone.is_empty(), "{name} lack {gone}");
        }
    }
}
