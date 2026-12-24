//! Draws a list in memory, with integers only, so that a picture is the same on
//! every computer. Used by the harness and as a fallback without a GPU.
use rayon::prelude::*;
use scene::{CUT, DrawList, PAGE, PLAIN, Quad, SURF};

/// `a * b / 255`, rounded.
fn mul(a: u32, b: u32) -> u32 {
    (a * b + 127) / 255
}

/// Alpha from a mask value; the shader in `gpu` repeats this.
fn mask_alpha(mode: u8, v: i32) -> u32 {
    if mode == CUT {
        ((v - 112) * 8).clamp(0, 255) as u32
    } else {
        let wave = [0, 5, 12, 20, 26, 22, 14, 6][(mode - SURF) as usize];
        (170 - (v - (78 + wave)).abs() * 7).clamp(0, 255) as u32
    }
}

/// Lay a colour over a pixel.
fn blend(d: &mut [u8], c: [u32; 3], alpha: u32) {
    for k in 0..3 {
        d[k] = (mul(c[k], alpha) + mul(d[k] as u32, 255 - alpha)).min(255) as u8;
    }
}

fn quad(pages: &[Vec<u8>], q: &Quad, band: &mut [u8], width: usize, top: i32, bottom: i32) {
    let [x, y, w, h] = q.dst.map(i32::from);
    let (y0, y1) = (y.max(top), (y + h).min(bottom));
    let page = &pages[q.layer as usize];
    let mask = &pages[q.mask_layer as usize];
    let tint = q.tint.map(u32::from);
    let tinted = |s: &[u8]| [mul(s[0] as u32, tint[0]), mul(s[1] as u32, tint[1]), mul(s[2] as u32, tint[2])];
    let same = q.src[2] as i32 == w && q.src[3] as i32 == h;
    let (one, white) = (q.src[2] == 1 && q.src[3] == 1, q.tint == [255; 4]);
    let wide = w as usize * 4;
    for sy in y0..y1 {
        let v = if same { sy - y } else { (sy - y) * q.src[3] as i32 / h } as usize + q.src[1] as usize;
        let out = &mut band[((sy - top) as usize * width + x as usize) * 4..][..wide];
        let from = &page[(v * PAGE + q.src[0] as usize) * 4..];
        let cut = || &mask[((q.mask[1] as usize + (sy - y) as usize) * PAGE + q.mask[0] as usize) * 4..][..wide];
        // Nearly all of a picture is one of the first three kinds. They give what
        // the last one would, for less work.
        if q.mode == PLAIN && one {
            let (c, alpha) = (tinted(from), mul(from[3] as u32, tint[3]));
            if alpha == 255 {
                let c = [c[0] as u8, c[1] as u8, c[2] as u8, 255];
                out.as_chunks_mut::<4>().0.fill(c);
            } else {
                out.chunks_exact_mut(4).for_each(|d| blend(d, c, alpha));
            }
        } else if q.mode == PLAIN && same && white {
            for (d, s) in out.chunks_exact_mut(4).zip(from.chunks_exact(4)) {
                match s[3] {
                    0 => {}
                    255 => d.copy_from_slice(s),
                    alpha => blend(d, [s[0] as u32, s[1] as u32, s[2] as u32], alpha as u32),
                }
            }
        } else if q.mode == CUT && same {
            for ((d, s), m) in out.chunks_exact_mut(4).zip(from.chunks_exact(4)).zip(cut().chunks_exact(4)) {
                let alpha = mul(mul(s[3] as u32, tint[3]), mask_alpha(CUT, m[0] as i32));
                if alpha > 0 {
                    blend(d, tinted(s), alpha);
                }
            }
        } else {
            for (i, d) in out.chunks_exact_mut(4).enumerate() {
                let s = &from[if same { i } else { i * q.src[2] as usize / w as usize } * 4..][..4];
                let mut alpha = mul(s[3] as u32, tint[3]);
                let mut c = tinted(s);
                if q.mode != PLAIN {
                    alpha = mul(alpha, mask_alpha(q.mode, cut()[i * 4] as i32));
                    if q.mode != CUT {
                        c = tinted(&[236, 246, 240]);
                    }
                }
                if alpha > 0 {
                    blend(d, c, alpha);
                }
            }
        }
    }
}

/// Returns opaque RGBA rows, top to bottom. `pages` are those of `Assets`.
pub fn render(pages: &[Vec<u8>], list: &DrawList) -> Vec<u8> {
    let mut px = vec![];
    render_into(pages, list, &mut px);
    px
}

/// The same into memory that a window keeps from one frame to the next.
pub fn render_into(pages: &[Vec<u8>], list: &DrawList, px: &mut Vec<u8>) {
    let (w, h) = (list.size.0 as usize, list.size.1 as usize);
    px.clear();
    px.resize(w * h * 4, 255);
    const BAND: usize = 32;
    // Which pieces touch each band of rows.
    let mut touch: Vec<Vec<u32>> = vec![vec![]; h.div_ceil(BAND)];
    for (i, q) in list.quads.iter().enumerate() {
        let (y0, y1) = (q.dst[1] as usize / BAND, (q.dst[1] as usize + q.dst[3] as usize - 1) / BAND);
        touch[y0..=y1].iter_mut().for_each(|t| t.push(i as u32));
    }
    px.par_chunks_mut(w * 4 * BAND).zip(touch).enumerate().for_each(|(i, (band, touch))| {
        let top = (i * BAND) as i32;
        let bottom = top + (band.len() / (w * 4)) as i32;
        for q in touch {
            quad(pages, &list.quads[q as usize], band, w, top, bottom);
        }
    });
}
