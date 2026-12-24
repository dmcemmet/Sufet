//! The draw list.
use crate::*;
use words::tr;

pub type Rgba = [u8; 4];
pub const WHITE: Rgba = [255; 4];

/// How a rectangle's alpha is made.
pub const PLAIN: u8 = 0;
/// Keep the picture where the mask is deep inside its region.
pub const CUT: u8 = 1;
/// A band of surf along the mask's border; 2 to 9 are eight steps of a wave.
pub const SURF: u8 = 2;

/// One rectangle. Source and destination sizes may differ; both renderers
/// then repeat whole pixels, so results do not depend on a filter.
#[derive(Clone, Copy, Debug)]
pub struct Quad {
    pub dst: [i16; 4],
    pub src: [u16; 4],
    pub mask: [u16; 2],
    pub layer: u8,
    pub mask_layer: u8,
    pub mode: u8,
    pub tint: Rgba,
}
impl Quad {
    pub const BYTES: usize = 28;
    /// The layout the shader reads.
    pub fn write(&self, out: &mut Vec<u8>) {
        for v in self.dst {
            out.extend(v.to_le_bytes());
        }
        for v in self.src {
            out.extend(v.to_le_bytes());
        }
        for v in self.mask {
            out.extend(v.to_le_bytes());
        }
        out.extend([self.layer, self.mask_layer, self.mode, 0]);
        out.extend(self.tint);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
pub const fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect { x, y, w, h }
}
impl Rect {
    pub fn has(&self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
    pub fn inset(&self, d: i32) -> Rect {
        rect(self.x + d, self.y + d, self.w - 2 * d, self.h - 2 * d)
    }
    fn times(&self, k: i32) -> Rect {
        rect(self.x * k, self.y * k, self.w * k, self.h * k)
    }
}

pub struct DrawList {
    pub quads: Vec<Quad>,
    /// Real pixels.
    pub size: (i32, i32),
    clip: Rect,
}

impl DrawList {
    pub fn new(w: i32, h: i32) -> DrawList {
        DrawList { quads: vec![], size: (w, h), clip: rect(0, 0, w, h) }
    }
    /// Limit drawing to a rectangle in real pixels; `None` lifts the limit.
    pub fn clip(&mut self, r: Option<Rect>) {
        // Never beyond the screen: the renderers rely on it.
        let r = r.unwrap_or(rect(0, 0, self.size.0, self.size.1));
        let (x, y) = (r.x.max(0), r.y.max(0));
        self.clip = rect(x, y, (r.x + r.w).min(self.size.0) - x, (r.y + r.h).min(self.size.1) - y);
    }

    /// Draw part of a sprite, unscaled, cropped to the clip rectangle.
    #[allow(clippy::too_many_arguments)]
    fn piece(
        &mut self,
        s: Sprite,
        sx: i32,
        sy: i32,
        w: i32,
        h: i32,
        x: i32,
        y: i32,
        tint: Rgba,
        m: Option<(Sprite, u8)>,
    ) {
        let c = self.clip;
        let (x0, y0) = (x.max(c.x), y.max(c.y));
        let (x1, y1) = ((x + w).min(c.x + c.w), (y + h).min(c.y + c.h));
        if x0 >= x1 || y0 >= y1 || tint[3] == 0 {
            return;
        }
        let (dx, dy) = ((sx + x0 - x) as u16, (sy + y0 - y) as u16);
        let (w, h) = (x1 - x0, y1 - y0);
        self.quads.push(Quad {
            dst: [x0 as i16, y0 as i16, w as i16, h as i16],
            src: [s.x + dx, s.y + dy, w as u16, h as u16],
            mask: m.map_or([0, 0], |(m, _)| [m.x + dx, m.y + dy]),
            layer: s.layer,
            mask_layer: m.map_or(0, |m| m.0.layer),
            mode: m.map_or(PLAIN, |m| m.1),
            tint,
        });
    }
    /// Draw a sprite with its origin at a point.
    pub fn sprite(&mut self, s: Sprite, x: i32, y: i32, tint: Rgba) {
        self.piece(s, 0, 0, s.w as i32, s.h as i32, x + s.ox as i32, y + s.oy as i32, tint, None);
    }
    pub(crate) fn masked(&mut self, s: Sprite, mask: Sprite, mode: u8, x: i32, y: i32, tint: Rgba) {
        self.piece(s, 0, 0, s.w as i32, s.h as i32, x + s.ox as i32, y + s.oy as i32, tint, Some((mask, mode)));
    }
    /// Draw the part of a sprite between two screen columns.
    pub(crate) fn strip(&mut self, s: Sprite, x: i32, y: i32, from: i32, to: i32, tint: Rgba) {
        let left = x + s.ox as i32;
        let a = (from - left).clamp(0, s.w as i32);
        let b = (to - left).clamp(0, s.w as i32);
        self.piece(s, a, 0, b - a, s.h as i32, left + a, y + s.oy as i32, tint, None);
    }
    /// A picture made of plain colours, row by row, at a point in real pixels.
    /// Clear pixels are left out, and equal neighbours become one rectangle.
    pub fn mosaic(&mut self, x: i32, y: i32, width: usize, px: &[Rgba]) {
        // Rectangles that still grow downwards: left, right, top and colour.
        let mut open: Vec<(usize, usize, i32, Rgba)> = vec![];
        let mut next = vec![];
        let blank = vec![[0; 4]; width];
        for (j, row) in px.chunks(width).chain([&blank[..]]).enumerate() {
            let j = j as i32;
            let mut above = open.drain(..).peekable();
            let close = |l: &mut Self, o: (usize, usize, i32, Rgba)| {
                l.fill(rect(x + o.0 as i32, y + o.2, (o.1 - o.0) as i32, j - o.2), o.3)
            };
            let mut a = 0;
            for run in row.chunk_by(|p, q| p == q) {
                let b = a + run.len();
                if run[0][3] > 0 {
                    while let Some(o) = above.next_if(|o| o.0 < a) {
                        close(self, o);
                    }
                    match above.next_if(|o| (o.0, o.1, o.3) == (a, b, run[0])) {
                        Some(o) => next.push(o),
                        None => next.push((a, b, j, run[0])),
                    }
                }
                a = b;
            }
            above.for_each(|o| close(self, o));
            std::mem::swap(&mut open, &mut next);
        }
    }
    /// A plain rectangle in real pixels.
    pub fn fill(&mut self, r: Rect, c: Rgba) {
        let k = self.clip;
        let (x0, y0) = (r.x.max(k.x), r.y.max(k.y));
        let (x1, y1) = ((r.x + r.w).min(k.x + k.w), (r.y + r.h).min(k.y + k.h));
        if x0 < x1 && y0 < y1 && c[3] > 0 {
            self.quads.push(Quad {
                dst: [x0 as i16, y0 as i16, (x1 - x0) as i16, (y1 - y0) as i16],
                src: [0, 0, 1, 1],
                mask: [0, 0],
                layer: 0,
                mask_layer: 0,
                mode: PLAIN,
                tint: c,
            });
        }
    }
}

/// Where words and papers were put, for tests of the layout.
#[derive(Clone, Default)]
pub struct Audit {
    pub texts: Vec<(Rect, String)>,
    pub papers: Vec<Rect>,
    /// The faces of buttons.
    pub faces: Vec<Rect>,
    /// Lines that had to be cut short.
    pub cut: Vec<String>,
}
impl Audit {
    /// A new paper hides what was under it.
    pub fn paper(&mut self, r: Rect) {
        let clear = |t: &Rect| t.x + t.w <= r.x || r.x + r.w <= t.x || t.y + t.h <= r.y || r.y + r.h <= t.y;
        self.texts.retain(|(t, _)| clear(t));
        self.faces.retain(clear);
        self.papers.push(r);
    }
}

/// Draws interface parts in units that do not depend on the display's density.
pub struct Painter<'a> {
    pub list: &'a mut DrawList,
    pub assets: &'a Assets,
    /// Real pixels per unit: 1 or 2.
    pub scale: i32,
    pub audit: Option<Audit>,
}
impl<'a> Painter<'a> {
    pub fn new(list: &'a mut DrawList, assets: &'a Assets, scale: i32) -> Self {
        Painter { list, assets, scale, audit: None }
    }
    pub fn clip(&mut self, r: Option<Rect>) {
        let k = self.scale;
        self.list.clip(r.map(|r| r.times(k)));
    }
    pub fn fill(&mut self, r: Rect, c: Rgba) {
        self.list.fill(r.times(self.scale), c);
    }
    pub fn outline(&mut self, r: Rect, c: Rgba) {
        self.fill(rect(r.x, r.y, r.w, 1), c);
        self.fill(rect(r.x, r.y + r.h - 1, r.w, 1), c);
        self.fill(rect(r.x, r.y + 1, 1, r.h - 2), c);
        self.fill(rect(r.x + r.w - 1, r.y + 1, 1, r.h - 2), c);
    }
    pub fn image(&mut self, name: &str, x: i32, y: i32, tint: Rgba) {
        if let Some(s) = self.assets.sprite(self.scale as usize, name) {
            self.list.sprite(s, x * self.scale, y * self.scale, tint);
        }
    }
    /// A picture repeated to the right or downwards until it fills this length.
    pub fn repeat(&mut self, name: &str, x: i32, y: i32, long: i32, down: bool) {
        let Some(s) = self.assets.sprite(self.scale as usize, name) else { return };
        let (w, h) = (s.w as i32, s.h as i32);
        let (x, y, long) = (x * self.scale, y * self.scale, long * self.scale);
        let mut at = 0;
        while at < long {
            let l = (if down { h } else { w }).min(long - at);
            if down {
                self.list.piece(s, 0, 0, w, l, x, y + at, WHITE, None);
            } else {
                self.list.piece(s, 0, 0, l, h, x + at, y, WHITE, None);
            }
            at += l;
        }
    }
    /// A frame from nine pieces, whose middle repeats.
    pub fn frame(&mut self, name: &str, r: Rect) {
        let s = self.assets.sprite(self.scale as usize, &format!("ui/{name}")).expect("frame exists");
        let r = r.times(self.scale);
        let (n, b) = (s.w as i32, 12 * self.scale);
        // Source start, target start and length of each run along one axis.
        let runs = |from: i32, len: i32| {
            let e = b.min((len + 1) / 2);
            let mut v = vec![(0, from, e)];
            let (mut at, end) = (from + e, from + len - e.min(len - e));
            while at < end {
                let l = (n - 2 * b).min(end - at);
                v.push((b, at, l));
                at += l;
            }
            v.push((n - (from + len - end), end, from + len - end));
            v
        };
        let (cols, rows) = (runs(r.x, r.w), runs(r.y, r.h));
        for (sy, y, h) in &rows {
            for (sx, x, w) in &cols {
                self.list.piece(s, *sx, *sy, *w, *h, *x, *y, WHITE, None);
            }
        }
    }
    pub fn width(&self, style: Style, text: &str) -> i32 {
        (self.assets.width(style, self.scale, &tr(text)) + self.scale - 1) / self.scale
    }
    pub fn text(&mut self, style: Style, x: i32, y: i32, color: Rgba, text: &str) {
        let k = self.scale;
        let text = &*tr(text);
        if self.audit.is_some() {
            let r = rect(x, y, self.width(style, text), style.line());
            self.audit.iter_mut().for_each(|a| a.texts.push((r, text.into())));
        }
        let list = &mut *self.list;
        self.assets.shape(style, k, text, |g, dx| list.sprite(g, x * k + dx, y * k, color));
    }
    pub fn text_right(&mut self, style: Style, x: i32, y: i32, color: Rgba, text: &str) {
        let w = self.width(style, text);
        self.text(style, x - w, y, color, text);
    }
    pub fn text_mid(&mut self, style: Style, x: i32, y: i32, color: Rgba, text: &str) {
        let w = self.width(style, text);
        self.text(style, x - w / 2, y, color, text);
    }
    /// A name in capitals, never translated, set apart to fill `width` round `mid`.
    pub fn name_mid(&mut self, style: Style, mid: i32, y: i32, width: i32, color: Rgba, name: &str) {
        let k = self.scale;
        let letters: Vec<String> = name.chars().map(String::from).collect();
        let wide = |l: &String| self.assets.width(style, k, l);
        let gap = (width * k - letters.iter().map(wide).sum::<i32>()) / (letters.len() as i32 - 1).max(1);
        let mut x = (mid - width / 2) * k;
        for l in &letters {
            let list = &mut *self.list;
            self.assets.shape(style, k, l, |g, dx| list.sprite(g, x + dx, y * k, color));
            x += self.assets.width(style, k, l) + gap;
        }
        // Capitals leave the lowest quarter of their line empty.
        let r = rect(mid - width / 2, y, width, style.line() * 3 / 4);
        self.audit.iter_mut().for_each(|a| a.texts.push((r, name.into())));
    }
    pub fn wrap(&self, style: Style, width: i32, text: &str) -> Vec<String> {
        let mut out = vec![];
        for para in tr(text).split('\n') {
            let mut line = String::new();
            for word in para.split(' ') {
                let longer = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
                if !line.is_empty() && self.width(style, &longer) > width {
                    out.push(std::mem::replace(&mut line, word.to_string()));
                } else {
                    line = longer;
                }
            }
            out.push(line);
        }
        out
    }
    /// Wrapped text. Returns the height it took.
    pub fn paragraph(&mut self, style: Style, x: i32, y: i32, width: i32, color: Rgba, text: &str) -> i32 {
        let lines = self.wrap(style, width, text);
        for (i, l) in lines.iter().enumerate() {
            self.text(style, x, y + i as i32 * style.line(), color, l);
        }
        lines.len() as i32 * style.line()
    }
}
