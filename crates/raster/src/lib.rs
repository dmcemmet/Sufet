//! Draws a list in memory, with integers only, so that a picture is the same on
//! every computer. Used by the harness and as a fallback without a GPU.
use rayon::prelude::*;
use scene::{Assets, CUT, DrawList, PAGE, PLAIN, Quad, SURF};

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

fn quad(a: &Assets, q: &Quad, band: &mut [u8], width: usize, top: i32, bottom: i32) {
    let [x, y, w, h] = q.dst.map(i32::from);
    let (y0, y1) = (y.max(top), (y + h).min(bottom));
    let page = &a.pages[q.layer as usize];
    let mask = &a.pages[q.mask_layer as usize];
    let tint = q.tint.map(u32::from);
    let same = q.src[2] as i32 == w && q.src[3] as i32 == h;
    for sy in y0..y1 {
        let v = if same { sy - y } else { (sy - y) * q.src[3] as i32 / h } as usize + q.src[1] as usize;
        let out = &mut band[((sy - top) as usize * width + x as usize) * 4..][..w as usize * 4];
        for (i, d) in out.chunks_exact_mut(4).enumerate() {
            let u = if same { i } else { i * q.src[2] as usize / w as usize } + q.src[0] as usize;
            let s = &page[(v * PAGE + u) * 4..][..4];
            let mut alpha = mul(s[3] as u32, tint[3]);
            let mut c = [s[0] as u32, s[1] as u32, s[2] as u32];
            if q.mode != PLAIN {
                let m = ((q.mask[1] as usize + (sy - y) as usize) * PAGE + q.mask[0] as usize + i) * 4;
                alpha = mul(alpha, mask_alpha(q.mode, mask[m] as i32));
                if q.mode != CUT {
                    c = [236, 246, 240];
                }
            }
            if alpha == 0 {
                continue;
            }
            for k in 0..3 {
                d[k] = (mul(mul(c[k], tint[k]), alpha) + mul(d[k] as u32, 255 - alpha)).min(255) as u8;
            }
        }
    }
}

/// Returns opaque RGBA rows, top to bottom.
pub fn render(a: &Assets, list: &DrawList) -> Vec<u8> {
    let (w, h) = (list.size.0 as usize, list.size.1 as usize);
    let mut px = vec![255u8; w * h * 4];
    const BAND: usize = 32;
    px.par_chunks_mut(w * 4 * BAND).enumerate().for_each(|(i, band)| {
        let top = (i * BAND) as i32;
        let bottom = top + (band.len() / (w * 4)) as i32;
        for q in &list.quads {
            if (q.dst[1] as i32) < bottom && q.dst[1] as i32 + q.dst[3] as i32 > top {
                quad(a, q, band, w, top, bottom);
            }
        }
    });
    px
}
