// One instance per quad. Integer texel fetches repeat what `raster` does, so
// the two agree to within a rounding step.
struct View { size: vec2f, pad: vec2f }
@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var pages: texture_2d_array<f32>;

struct In {
    @location(0) dst: vec4i,
    @location(1) src: vec4u,
    @location(2) mask: vec2u,
    @location(3) info: vec4u, // page, mask page, mode, unused
    @location(4) tint: vec4f,
    @location(5) cut: vec4u, // empty corners, see `scene::Cut`
}
struct Out {
    @builtin(position) pos: vec4f,
    @location(0) @interpolate(flat) dst: vec4i,
    @location(1) @interpolate(flat) src: vec4u,
    @location(2) @interpolate(flat) mask: vec2u,
    @location(3) @interpolate(flat) info: vec4u,
    @location(4) @interpolate(flat) tint: vec4f,
}

@vertex
fn vs(@builtin(vertex_index) i: u32, q: In) -> Out {
    // Eight corners in pairs, left and right, from the top down. Where nothing is
    // cut off, pairs fall together and leave a rectangle.
    let right = (i & 1u) == 1u;
    let low = i >= 4u;
    let pair = select(q.cut.xy, q.cut.zw, low);
    let n = f32(select(pair.x, pair.y, right));
    // The first and the last pair lie on the level sides.
    let level = i < 2u || i >= 6u;
    var at = select(vec2f(0.0, n), vec2f(2.0 * n, 0.0), level);
    let size = vec2f(q.dst.zw);
    if right {
        at.x = size.x - at.x;
    }
    if low {
        at.y = size.y - at.y;
    }
    let p = vec2f(q.dst.xy) + at;
    var o: Out;
    o.pos = vec4f(p.x / view.size.x * 2.0 - 1.0, 1.0 - p.y / view.size.y * 2.0, 0.0, 1.0);
    o.dst = q.dst;
    o.src = q.src;
    o.mask = q.mask;
    o.info = q.info;
    o.tint = q.tint;
    return o;
}

const WAVE = array<i32, 8>(0, 5, 12, 20, 26, 22, 14, 6);

@fragment
fn fs(q: Out) -> @location(0) vec4f {
    let at = vec2i(q.pos.xy) - q.dst.xy;
    var step = at;
    // Few things are stretched, and whole division is slow work for a card.
    if any(vec2i(q.src.zw) != q.dst.zw) {
        step = at * vec2i(q.src.zw) / q.dst.zw;
    }
    let texel = vec2i(q.src.xy) + step;
    let s = textureLoad(pages, texel, i32(q.info.x), 0);
    var rgb = s.rgb;
    var a = s.a;
    let mode = q.info.z;
    if mode != 0u {
        let m = i32(textureLoad(pages, vec2i(q.mask) + at, i32(q.info.y), 0).r * 255.0 + 0.5);
        if mode == 1u {
            a *= f32(clamp((m - 112) * 8, 0, 255)) / 255.0;
        } else {
            var wave = WAVE;
            a *= f32(clamp(170 - abs(m - (78 + wave[mode - 2u])) * 7, 0, 255)) / 255.0;
            rgb = vec3f(236.0, 246.0, 240.0) / 255.0;
        }
    }
    return vec4f(rgb * q.tint.rgb, a * q.tint.a);
}
