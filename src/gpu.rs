// gpu — one screen's connection to its graphics adapter: the surface, the two
// pipelines (everything, and the aurora's lighten stretch), 4x multisampling
// where the adapter allows it, and what to do when a frame is refused. On
// wgpu 30 since session 3 (WGPU_30_PLAN.md); its refusal paths were drilled
// under Xvfb (TINSEL_SURFACE_DRILL, debug assertions on).

use crate::draw::{GpuVertex, VertexBuffers};
use crate::pulp::AdapterKind;
use std::sync::Arc;
use std::time::{Duration, Instant};
use wgpu::util::DeviceExt;
use winit::window::Window;

const MSAA: u32 = 4;      // samples per pixel, where the adapter allows: small puppets and thin strings would crawl without it
// roadmap: the shader's noise comes from a table (Dustan, 12-10: the Pi 5's
// pace log, metallic snow at a cap of 30: hashing the noise, 14 pcg lattice
// values a pixel, each three 32-bit multiplies, gave 21 uneven fps; the table,
// 27). draw::noise_table holds the pcg lattice, 8-bit, NOISE_N square, repeating;
// uploaded once as an R8 texture, sampled with linear filtering and repeat.
const NOISE_N: u32 = crate::draw::NOISE_N as u32;
const REST_MIN: f32 = 1.0; // seconds a screen rests after its display stops taking frames...
/// How long a covered (occluded) window rests before looking again (s): short, as it can be uncovered any moment.
const HIDDEN_REST: f32 = 0.25;
/// Debug builds' surface drill: a faked fetch result this often (frames).
const DRILL_EVERY: u64 = 90;
const REST_MAX: f32 = 8.0; // ...doubling up to this while it stays asleep
/// The night sky's top: what an empty frame shows (linear rgb; the mirror clears to it too).
pub(crate) const CLEAR_RGB: [f32; 3] = crate::scene::SKY_TOP;
const CLEAR: wgpu::Color = wgpu::Color { r: CLEAR_RGB[0] as f64, g: CLEAR_RGB[1] as f64, b: CLEAR_RGB[2] as f64, a: 1.0 };

/// Why a frame didn't reach its screen.
pub enum Refusal {
    Asleep { rest: f32 }, // the display isn't taking frames: the screen rests this long
    Hidden { rest: f32 }, // the window is occluded (minimized, covered): it rests this long, not doubling
    Rebuilt(String),      // the surface was outdated, lost or failed, and was rebuilt
}

impl Refusal {
    /// The screens log's name for it (refusals are counted by name).
    pub fn why(&self) -> String {
        match self {
            Refusal::Asleep { .. } => "Timeout (display asleep)".to_string(),
            Refusal::Hidden { .. } => "Occluded (window hidden)".to_string(),
            Refusal::Rebuilt(w) => w.clone(),
        }
    }
}

// roadmap (the fragment shader): `pattern` is a code: its low byte names the
// pattern, the next byte a width (0..255 as a share; 0 means a half), the
// next a direction. Pattern 0 is flat colour, returned at once. Otherwise uv
// counts repeats and the pattern decides how much of `alt` shows:
//   1 stripes: bands of the given width, across u (dir 0), across v (dir 1)
//     or diagonally (dir 2: a twill);
//   2 gingham: half-width bands across u and v averaged (ground, half, full);
//   3 dots: a disc of radius 0.28 in each cell;
//   4 zigzag (a trim): a line of the given thickness zigzagging along u,
//     between v 0.25 and 0.75;
//   5 diamonds (a trim): a chain of diamonds along u, centred in v;
//   6 hoarfrost on a pine tier, 7 the aurora's rays (draw.rs has their roadmaps);
//   8.. the livery's effects, each a sheet over a part (draw.rs: fx_*).
// Edges are softened over one pixel (fwidth of uv). Finer than about two
// pixels a repeat, a pattern only shimmers, so it eases to its average
// coverage. fwidth is taken first, before any branch: derivatives need every
// pixel of the quad to run it. Mirrored in mirror.rs: keep them in step.
// Then the look (paper or shine: draw.rs's roadmap and `shine`, whose sums
// `shine` here repeats: glitter on the land's snow), from the
// pattern code's top byte (the face), uv (its anchor), and the `look`
// uniform (mode, clock, aspect, strength).
pub(crate) const SHADER: &str = r#"
// the effects' far averages (draw::FX_*_MEAN; gpu::tests checks these lines against them)
const FXM_GLITTER: f32 = 0.34;
const FXM_FLOCK: f32 = 0.50;
const FXM_LEAF: f32 = 0.43;
const FXM_ICE: f32 = 0.22;
const FXM_IRID: f32 = 0.55;
const FXM_CANDY: f32 = 0.19;
struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) @interpolate(flat) alt: u32,
    @location(2) uv: vec2<f32>,
    @location(3) @interpolate(flat) pattern: u32,
    @location(4) clip: vec2<f32>,
    @location(5) @interpolate(flat) fx: u32,   // livery::pack_fx: the effect over the pattern (read by the effects to come)
};

struct Look { mode: f32, time: f32, aspect: f32, strength: f32, bright: f32, p0: f32, p1: f32, p2: f32 };
@group(0) @binding(0) var<uniform> look: Look;

// the noise table (draw::NOISE, uploaded once): lattice reads a texel; vnoise is
// ONE filtered read, placed at the cell plus the smoothstep of its fraction, so
// the hardware's linear blend gives the eased curve (draw::vnoise, in step)
@group(0) @binding(1) var noise_tex: texture_2d<f32>;
@group(0) @binding(2) var noise_samp: sampler;
// the mill's table (mill.rs): a row per woven cloth, ROW_VEC4 (21) vec4s: [bands, 0, 0, 0], then each band's ink and (scale, offset u, offset v, 2 dir + width)
@group(0) @binding(3) var<storage, read> mill: array<vec4<f32>>;
// the scene's light this frame (light::frame_pack): [moon, moon_x, warm, stretches], then each aurora stretch's (x, half) and colour
struct SkyLight { head: vec4<f32>, aur: array<vec4<f32>, 64> };
@group(0) @binding(4) var<uniform> sky_light: SkyLight;

// light::lit, in step (its constants: light.rs; a test holds them alike): a colour lit at screen (x, y)
fn lit_scene(c: vec3<f32>, x: f32, y: f32) -> vec3<f32> {
    let l = sky_light.head;
    let pale = clamp((c.r + c.g + c.b) / 3.0 / 0.45, 0.15, 1.0);
    let near_moon = 1.0 - 0.5 * min(abs(x - l.y) / (2.0 * look.aspect), 1.0);
    let m = l.x * near_moon;
    let cool = 1.0 - (1.0 - 0.35) * l.z;
    var o = c * (vec3<f32>(0.86 + 0.26 * m) + vec3<f32>(-0.07, 0.01, 0.10) * m * cool);
    let high = 0.45 + 0.9 * clamp((y + 0.2) / 0.85, 0.0, 1.0);
    let n = min(u32(l.w), 32u);
    for (var i = 0u; i < n; i = i + 1u) {
        let a = sky_light.aur[2u * i];
        let col = sky_light.aur[2u * i + 1u].rgb;
        var f = max(1.0 - abs(x - a.x) / max(a.y, 1e-3), 0.0);
        f = f * f * (3.0 - 2.0 * f);
        let strength = max(col.r, max(col.g, col.b));
        if (strength < 1e-4 || f <= 0.0) { continue; }
        let hue = col / strength;
        let w = f * high * pale * strength;
        let light_of = (o.r + o.g + o.b) / 3.0;
        let turn = min(2.4 * w, 0.68);
        o = o + (light_of * hue * 1.5 - o) * turn + hue * 0.55 * w * 0.25;
    }
    o = o * (vec3<f32>(1.0) + (vec3<f32>(1.10, 1.03, 0.88) - vec3<f32>(1.0)) * l.z) + vec3<f32>(0.025, 0.012, 0.0) * l.z;
    return clamp(o, vec3<f32>(0.0), vec3<f32>(0.61));
}
fn lattice(x: i32, y: i32) -> f32 { return textureLoad(noise_tex, vec2<i32>(x & 255, y & 255), 0).r; }
fn vnoise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = p - i;
    let s = f * f * (3.0 - 2.0 * f);
    return textureSampleLevel(noise_tex, noise_samp, (i + s + vec2<f32>(0.5, 0.5)) / 256.0, 0.0).r;
}
fn cap_to(o: vec3<f32>, m: f32) -> vec3<f32> {
    let top = max(o.x, max(o.y, o.z));
    if (top > m) { return o * (m / top); }
    return o;
}

fn flakes(q: vec2<f32>) -> vec2<f32> {
    let n = 0.65 * vnoise(q) + 0.35 * vnoise(2.3 * q + vec2<f32>(5.1, 1.7));
    let w = vec2<f32>(q.x + 0.5 * (n - 0.5), q.y + 0.5 * (vnoise(vec2<f32>(q.y + 3.3, q.x - 1.9)) - 0.5));
    let r = lattice(i32(floor(w.x)), i32(floor(w.y)));
    let fw = fract(w);
    let edge = min(min(fw.x, 1.0 - fw.x), min(fw.y, 1.0 - fw.y));
    return vec2<f32>(r, 1.0 - smoothstep(0.0, 0.06, edge));
}

// draw::frost, in step
fn frost(uv: vec2<f32>, pat: u32) -> vec2<f32> {
    let p = uv - 1024.0 * round(uv / 1024.0);
    let wc = f32((pat >> 8u) & 255u) * 2.0;
    let hc = f32((pat >> 16u) & 255u) * 2.0;
    let up = min(max(p.y, 0.0) / max(hc, 1.0), 1.0);
    let outw = min(abs(p.x) / max(wc * (1.0 - up), 1.0), 1.0);
    let edge = pow(clamp((outw - 0.55) / 0.4, 0.0, 1.0), 1.5);
    let hem = exp(-up / 0.07);
    let cover = min(max(edge, hem) * 1.15, 1.0);
    let clump = 0.6 * vnoise(uv / 16.0) + 0.4 * vnoise(uv / 8.0 + vec2<f32>(5.3, 2.9));
    let thr = 0.25 + 0.5 * clump;
    let i = floor(uv);
    let f = uv - i;
    let ix = i32(i.x);
    let iy = i32(i.y);
    var s: vec4<f32>;
    let c = array<vec2<i32>, 4>(vec2<i32>(0, 0), vec2<i32>(1, 0), vec2<i32>(0, 1), vec2<i32>(1, 1));
    for (var k = 0; k < 4; k++) {
        let a = ix + c[k].x;
        let b = iy + c[k].y;
        var v = 0.0;
        if (lattice(a, b) < thr) { v = 0.55 + 0.45 * lattice(a + 911, b + 353); }
        s[k] = v;
    }
    let top = mix(s.x, s.y, f.x);
    let bot = mix(s.z, s.w, f.x);
    let g = mix(top, bot, f.y);
    let k = clamp(g * (0.25 + 1.1 * cover) - 0.1 * (1.0 - cover), 0.0, 1.0) * 0.85;
    let mean = clamp(0.39 * (0.25 + 1.1 * cover) - 0.1 * (1.0 - cover), 0.0, 1.0) * 0.85;
    return vec2<f32>(k, mean);
}

// draw::speck_grain, in step
fn speck(a: i32, b: i32, thr: f32) -> f32 {
    if (lattice(a, b) < thr) { return 0.55 + 0.45 * lattice(a + 911, b + 353); }
    return 0.0;
}
fn speck_grain(uv: vec2<f32>, thr: f32) -> f32 {
    let i = floor(uv);
    let f = uv - i;
    let ix = i32(i.x);
    let iy = i32(i.y);
    let top = mix(speck(ix, iy, thr), speck(ix + 1, iy, thr), f.x);
    let bot = mix(speck(ix, iy + 1, thr), speck(ix + 1, iy + 1, thr), f.x);
    return mix(top, bot, f.y);
}

// draw::fx_frost, in step (FX_FROST_MEAN 0.25)
fn fx_frost(uv: vec2<f32>) -> vec2<f32> {
    let clump = 0.6 * vnoise(uv / 5.0) + 0.4 * vnoise(uv / 2.5 + vec2<f32>(5.3, 2.9));
    let thr = 0.06 + 0.45 * clump;
    let fine = speck_grain(uv, thr);
    let coarse = speck_grain(0.5 * uv + vec2<f32>(17.1, 3.7), 0.7 * thr);
    let g = max(fine, 0.8 * coarse);
    return vec2<f32>(smoothstep(0.28, 0.42, g) * min(0.55 + 0.45 * g, 1.0) * 0.85, 0.25);
}

// draw::cells, in step: (the cell's random, how far from its seam)
fn cells(q: vec2<f32>) -> vec2<f32> {
    let n = 0.65 * vnoise(q) + 0.35 * vnoise(2.3 * q + vec2<f32>(5.1, 1.7));
    let w = vec2<f32>(q.x + 0.5 * (n - 0.5), q.y + 0.5 * (vnoise(vec2<f32>(q.y + 3.3, q.x - 1.9)) - 0.5));
    let r = lattice(i32(floor(w.x)), i32(floor(w.y)));
    let fw = fract(w);
    return vec2<f32>(r, min(min(fw.x, 1.0 - fw.x), min(fw.y, 1.0 - fw.y)));
}

// draw::fx_glitter and the rest, in step (their means: draw::FX_*_MEAN)
fn fx_glitter(uv: vec2<f32>, clip: vec2<f32>, t: f32) -> vec2<f32> {
    let q = uv * 1.6;
    let c = cells(q);
    let seam = 1.0 - smoothstep(0.0, 0.06, c.y);
    let facet = pow(0.5 + 0.5 * cos(6.2831853 * c.x + 2.2 * clip.x + 1.3 * clip.y + 0.6 * t), 3.0);
    let glint = pow(facet, 10.0);
    let tick = i32(floor(t * 6.0));
    var spark = 0.0;
    if (lattice(i32(floor(q.x)) + 7919 * tick, i32(floor(q.y))) > 0.985) { spark = 1.0; }
    return vec2<f32>(min(0.18 + 0.35 * facet + 0.6 * glint + spark, 1.0) * (1.0 - 0.5 * seam), FXM_GLITTER);
}
fn fx_flock(uv: vec2<f32>) -> vec2<f32> {
    let n = 0.6 * vnoise(0.7 * uv) + 0.4 * vnoise(1.9 * uv + vec2<f32>(3.1, 7.7));
    let fibre = lattice(i32(floor(3.0 * uv.x)), i32(floor(3.0 * uv.y)));
    return vec2<f32>(0.25 + 0.35 * n + 0.15 * fibre, FXM_FLOCK);
}
fn fx_leaf(uv: vec2<f32>, clip: vec2<f32>, t: f32) -> vec2<f32> {
    let c = cells(0.3 * uv);
    let seam = 1.0 - smoothstep(0.0, 0.04, c.y);
    let tilt = 0.5 + 0.5 * cos(6.2831853 * 0.35 * c.x + 0.04 * (uv.x + uv.y) + 1.6 * clip.x + 0.9 * clip.y + 0.25 * t);
    return vec2<f32>(clamp(0.15 + 0.75 * tilt * tilt + 0.5 * pow(tilt, 16.0), 0.0, 1.0) * (1.0 - 0.85 * seam), FXM_LEAF);
}
fn fx_ice(uv: vec2<f32>, clip: vec2<f32>, t: f32) -> vec2<f32> {
    let c = cells(0.45 * uv);
    let crack = 1.0 - smoothstep(0.0, 0.04, c.y);
    let s = fract(0.03 * uv.x + 0.05 * uv.y + 0.25 * clip.x + 0.05 * t);
    let band = smoothstep(0.0, 0.08, s) * (1.0 - smoothstep(0.08, 0.2, s));
    return vec2<f32>(clamp(0.1 + 0.6 * crack + 0.7 * band, 0.0, 1.0), FXM_ICE);
}
fn fx_irid(uv: vec2<f32>, clip: vec2<f32>, t: f32) -> vec2<f32> {
    let s = 0.5 + 0.5 * cos(6.2831853 * (0.015 * (uv.x + uv.y) + 0.7 * clip.x + 0.06 * t));
    return vec2<f32>(0.35 + 0.4 * s, FXM_IRID);
}
fn irid_phase(uv: vec2<f32>, clip: vec2<f32>, t: f32) -> f32 {
    return 0.012 * (0.6 * uv.x + uv.y) + 0.6 * vnoise(0.12 * uv) + 0.45 * clip.x + 0.3 * clip.y + 0.04 * t;
}
fn film(ink: vec3<f32>, phase: f32) -> vec3<f32> {
    let f = 0.5 + 0.5 * cos(6.2831853 * (vec3<f32>(phase) + vec3<f32>(0.0, 0.33, 0.67)));
    return min(ink * (vec3<f32>(0.55) + 0.9 * f), vec3<f32>(1.0));
}
fn fx_candy(uv: vec2<f32>, clip: vec2<f32>, t: f32) -> vec2<f32> {
    let d = fract(0.02 * (uv.x - uv.y) + 0.35 * clip.x + 0.04 * t) - 0.5;
    let streak = exp(-d * d / 0.0025);
    let cc = 0.5 * uv;
    var spot = 0.0;
    if (lattice(i32(floor(cc.x)) + 77, i32(floor(cc.y)) + 13) > 0.97) { spot = 1.0 - smoothstep(0.12, 0.18, length(fract(cc) - vec2<f32>(0.5, 0.5))); }
    return vec2<f32>(clamp(0.12 + 0.8 * streak + spot, 0.0, 1.0), FXM_CANDY);
}

// draw::rays, in step (RAY_DEPTH 0.7; RAY_HEM 6 x RAY_UP 0.08 = 0.48)
fn rays(uv: vec2<f32>) -> vec2<f32> {
    let n = 0.65 * vnoise(uv) + 0.35 * vnoise(uv * 2.3 + vec2<f32>(7.1, 3.7));
    let lit = smoothstep(0.30, 0.70, n);
    let depth = 0.7 * (0.3 + 0.7 * smoothstep(0.0, 0.48, uv.y));
    return vec2<f32>(depth * (1.0 - lit), depth * 0.5);
}

fn shine(c: vec4<f32>, in: VsOut) -> vec4<f32> {
    let f = in.pattern >> 24u;
    if (f != 255u || look.mode < 0.5 || look.strength <= 0.0 || (in.uv.x == 0.0 && in.uv.y == 0.0)) { return c; }
    let o = glitter(c, in.uv * vec2<f32>(11.0, 26.0), in.clip, vec4<f32>(0.9, 0.2, 0.10, 0.22));  // draw::GLITTER
    return vec4<f32>(max(mix(c.rgb, o.rgb, look.strength), vec3<f32>(0.0)), c.a);
}

fn glitter(c: vec4<f32>, q: vec2<f32>, clip: vec2<f32>, k: vec4<f32>) -> vec4<f32> {
    let fl = flakes(q);
    let facet = pow(0.5 + 0.5 * cos(6.2831853 * fl.x + 2.2 * clip.x + 0.15 * look.time), 3.0);
    let glint = pow(facet, 12.0);
    let base = cap_to(c.rgb * (k.x + k.y * facet) * vec3<f32>(0.96, 0.99, 1.04) * (1.0 - 0.03 * fl.y), 0.61);
    let tick = i32(floor(look.time * 5.0));
    let cell = floor(q);
    var spark = 0.0;
    if (lattice(i32(cell.x) + 7919 * tick, i32(cell.y)) > 0.997) { spark = k.w; }
    let lift = k.z * glint + spark;
    return vec4<f32>(cap_to(base + lift * vec3<f32>(0.94, 0.98, 1.0), 0.85), c.a);
}

@vertex
fn vs_main(@location(0) pos: vec2<f32>, @location(1) color: vec4<f32>, @location(2) alt: u32,
           @location(3) uv: vec2<f32>, @location(4) pattern: u32, @location(5) fx: u32) -> VsOut {
    var o: VsOut;
    o.pos = vec4<f32>(pos, 0.0, 1.0);   // positions already in clip space
    o.color = color;
    o.alt = alt;
    o.uv = uv;
    o.pattern = pattern;
    o.fx = fx;
    o.clip = pos;
    return o;
}

fn band(x: f32, w: f32, px: f32) -> f32 {
    let d = abs(fract(x) - 0.5);
    return 1.0 - smoothstep(0.5 * w - px, 0.5 * w + px, d);
}

// draw::grade, in step: the bulb's last word on a colour, by the role in the pattern's bits 5..=7
fn grade(c: vec4<f32>, pat: u32) -> vec4<f32> {
    let r = (pat >> 5u) & 7u;
    let top = max(c.r, max(c.g, c.b));
    if (look.bright <= 0.0 || r == 0u) { return c; }
    if (r == 1u) { // the sky: per channel (a max blend grades the same before or after)
        let g = min(pow(max(c.rgb, vec3<f32>(0.0)) / 0.61, vec3<f32>(1.8)), vec3<f32>(1.0));
        return vec4<f32>(mix(c.rgb, g, min(look.bright, 1.0)), c.a);
    }
    var rgb = c.rgb;
    if (r == 5u) { // an animal: its colour fuller first (draw::SATURATE, 1.6)
        let grey = (rgb.r + rgb.g + rgb.b) / 3.0;
        rgb = max(vec3<f32>(grey) + (rgb - vec3<f32>(grey)) * (1.0 + 0.6 * min(look.bright, 1.0)), vec3<f32>(0.0));
    }
    let top2 = max(rgb.r, max(rgb.g, rgb.b));
    if (top2 <= 1e-6) { return vec4<f32>(rgb, c.a); }
    let t = top2 / 0.61;
    var to = t / 0.9;
    if (r == 2u) { to = 0.88 * pow(t, 1.5); } else if (r == 3u) { to = 1.12 * pow(t, 0.8) * smoothstep(0.0, 0.3, t); } else if (r == 5u) { to = pow(t, 1.3) * smoothstep(0.0, 0.3, t); }
    let k = 1.0 + (min(to, 1.0) / top2 - 1.0) * min(look.bright, 1.0);
    return vec4<f32>(rgb * k, c.a);
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> { return grade(paint(in), in.pattern); }

// the aurora's stretch (draw::mark_lighten), with the lighten (max) blend: its colour times its alpha
@fragment
fn fs_lighten(in: VsOut) -> @location(0) vec4<f32> {
    // graded as it lands (its colour times its alpha), so the max against the sky compares like with like
    let c = paint(in);
    return grade(vec4<f32>(c.rgb * clamp(c.a, 0.0, 1.0), c.a), in.pattern);
}

// mill::weave, in step: a woven cloth's bands composited in one pass, as its layers would be
fn cloth(in: VsOut, px0: vec2<f32>) -> vec4<f32> {
    let at = ((in.pattern >> 8u) & 255u) * 21u;
    let n = min(u32(mill[at].x), 10u);
    let h = in.color.rgb;
    let g = unpack4x8unorm(in.alt); // the light at the row's grey (mill::grey_of), and the fade
    let m = (g.rgb - h) / max(mill[at].y, 1e-3);
    let fade = g.a;
    var acc = vec3<f32>(0.0, 0.0, 0.0);
    var keep = 1.0;
    for (var i = 0u; i < n; i = i + 1u) {
        let ink = mill[at + 1u + 2u * i];
        let g = mill[at + 2u + 2u * i];
        let uv = in.uv * g.x + g.yz;
        let px = px0 * g.x;
        let dir = floor(g.w * 0.5);
        let w = g.w - 2.0 * dir;
        var k = band(uv.x, w, px.x);
        var mean = w;
        if (dir == 1.0) { k = band(uv.y, w, px.y); }
        else if (dir == 2.0) { k = band(uv.x + uv.y, w, px.x + px.y); }
        else if (dir == 3.0) { k = max(band(uv.x, w, px.x), band(uv.y, w, px.y)); mean = 1.0 - (1.0 - w) * (1.0 - w); }
        let fine = smoothstep(0.25, 0.6, max(px.x, px.y));
        let a = ink.a * fade * mix(k, mean, fine);
        var col = clamp(ink.rgb * m + h, vec3<f32>(0.0), vec3<f32>(0.61)); // mill::CAP
        if ((in.pattern & 65536u) != 0u) { col = lit_scene(col, in.clip.x * look.aspect, in.clip.y); } // draw::pattern::CLOTH_LIT
        acc = acc * (1.0 - a) + col * a;
        keep = keep * (1.0 - a);
    }
    let cover = 1.0 - keep;
    if (cover <= 1e-6) { return vec4<f32>(h, 0.0); }
    return vec4<f32>(acc / cover, cover);
}

fn paint(in: VsOut) -> vec4<f32> {
    let px = max(fwidth(in.uv), vec2<f32>(1e-5, 1e-5));
    let id = in.pattern & 31u; // bits 5..=7: the bulb's role (grade)
    if (id == 0u) {
        return shine(in.color, in);
    }
    if (id == 15u) { return cloth(in, px); } // draw::pattern::CLOTH
    var w = f32((in.pattern >> 8u) & 255u) / 255.0;
    if (w <= 0.0) { w = 0.5; }
    let dir = (in.pattern >> 16u) & 255u;
    let e = max(px.x, px.y);
    var k = 0.0;
    var mean = w;
    var fade = vec2<f32>(0.25, 0.6);
    switch id {
        case 1u: {
            if (dir == 1u) { k = band(in.uv.y, w, px.y); }
            else if (dir == 2u) { k = band(in.uv.x + in.uv.y, w, px.x + px.y); }
            else if (dir == 3u) { k = max(band(in.uv.x, w, px.x), band(in.uv.y, w, px.y)); mean = 1.0 - (1.0 - w) * (1.0 - w); } // draw::pattern::GRID
            else { k = band(in.uv.x, w, px.x); }
        }
        case 2u: { k = 0.5 * (band(in.uv.x, 0.5, px.x) + band(in.uv.y, 0.5, px.y)); mean = 0.5; }
        case 3u: {
            let r = 0.28;
            k = 1.0 - smoothstep(r - e, r + e, length(fract(in.uv) - vec2<f32>(0.5, 0.5)));
            mean = 3.14159265 * r * r;
        }
        case 4u: {
            let tri = abs(fract(in.uv.x) - 0.5) * 2.0;
            let d = abs(in.uv.y - (0.25 + 0.5 * tri));
            let t = 0.25 * w;
            k = 1.0 - smoothstep(t - e, t + e, d);
            mean = 2.0 * t;
        }
        case 5u: {
            let q = abs(fract(in.uv.x) - 0.5) + abs(in.uv.y - 0.5);
            let r = 0.2 + 0.3 * w;
            k = 1.0 - smoothstep(r - e, r + e, q);
            mean = 2.0 * r * r;
        }
        case 6u: { let fr = frost(in.uv, in.pattern); k = fr.x; mean = fr.y; fade = vec2<f32>(0.7, 1.4); } // draw::FROST_FADE
        case 7u: { let r = rays(in.uv); k = r.x; mean = r.y; fade = vec2<f32>(0.7, 1.4); } // draw::RAY_FADE
        case 8u: { let r = fx_frost(in.uv); k = r.x; mean = r.y; fade = vec2<f32>(0.7, 1.4); } // draw::FX_FADE
        case 9u: { let r = fx_glitter(in.uv, in.clip, look.time); k = r.x; mean = r.y; fade = vec2<f32>(0.45, 0.9); } // draw::fx_fade
        case 10u: { let r = fx_flock(in.uv); k = r.x; mean = r.y; fade = vec2<f32>(0.7, 1.4); }
        case 11u: { let r = fx_leaf(in.uv, in.clip, look.time); k = r.x; mean = r.y; fade = vec2<f32>(0.7, 1.4); }
        case 12u: { let r = fx_ice(in.uv, in.clip, look.time); k = r.x; mean = r.y; fade = vec2<f32>(0.7, 1.4); }
        case 13u: { let r = fx_irid(in.uv, in.clip, look.time); k = r.x; mean = r.y; fade = vec2<f32>(0.7, 1.4); }
        case 14u: { let r = fx_candy(in.uv, in.clip, look.time); k = r.x; mean = r.y; fade = vec2<f32>(0.7, 1.4); }
        default: { mean = 0.0; }
    }
    let fine = smoothstep(fade.x, fade.y, e);
    var ink = unpack4x8unorm(in.alt);
    if (id == 13u) { ink = vec4<f32>(mix(film(ink.rgb, irid_phase(in.uv, in.clip, look.time)), ink.rgb, fine), ink.a); } // draw::film: the tint up close, plain far off
    return shine(mix(in.color, ink, mix(k, mean, fine)), in);
}
"#;

/// A failed step on the way to a GPU, written down with wgpu's own reason (it was all one vague line once).
fn said<T, E: std::fmt::Display>(r: Result<T, E>, step: &str) -> Option<T> {
    r.map_err(|e| crate::crashlog::note(&format!("{step}: {e}"))).ok()
}

fn adapter_name(a: &wgpu::Adapter) -> String { let i = a.get_info(); format!("{} via {:?}", i.name, i.backend) }

/// What screens on one graphics device share (Gpu::new_sharing): wgpu's handles, each a cheap clone.
#[derive(Clone)]
struct Kit {
    instance: wgpu::Instance,         // kept to recreate a lost surface (wgpu 30), and to open more screens
    adapter: wgpu::Adapter,
    device: wgpu::Device,
    queue: wgpu::Queue,
    shader: wgpu::ShaderModule,
    layout: wgpu::PipelineLayout,     // kept to rebuild the pipelines when the edges setting changes (set_smooth)
    look_layout: wgpu::BindGroupLayout,
    noise_view: wgpu::TextureView,
    noise_samp: wgpu::Sampler,
    mill_buf: wgpu::Buffer,           // the mill's table (mill.rs), uploaded when its version moves on
    lost: Arc<std::sync::atomic::AtomicBool>, // set on device loss or an uncaptured error: exit quietly
    adapter_kind: AdapterKind,
    adapter_line: String,
}

pub struct Gpu {
    kit: Kit,
    pub rest: f32,               // seconds this screen is resting (0: awake)
    rest_until: Option<Instant>,
    window: Arc<Window>,              // the surface's window, kept to recreate a lost surface
    surface: wgpu::Surface<'static>,
    drill: Option<(String, u64, u64)>, // debug builds: TINSEL_SURFACE_DRILL=what[:every] fakes a fetch result (render)
    pub config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    lighten: wgpu::RenderPipeline, // the aurora's stretch: the lighten blend
    look_buf: wgpu::Buffer,           // the shader's `look`: mode, clock, aspect (draw::shine)
    mill_seen: u64,                   // the mill's version this screen last uploaded (screens on one device upload the one table)
    sky_buf: wgpu::Buffer,            // the scene's light for woven cloth (light::frame_pack), rewritten each frame
    vbuf: Option<wgpu::Buffer>,       // the frame's vertices and indices: kept, grown when outgrown (grown)
    ibuf: Option<wgpu::Buffer>,
    look_group: wgpu::BindGroup,
    /// The look to draw the next frame in: [mode (draw::look), clock (s), aspect, strength].
    pub look: [f32; 8],
    samples: u32,                     // samples a pixel now: 1 (sawtooth), or MSAA where the adapter can and edges are smooth
    can: u32,                         // the most this adapter offers (MSAA or 1)
    msaa: Option<wgpu::TextureView>, // the multisampled target, resolved into the frame (None at 1 sample)
}

// pos, color, alt, uv, pattern, fx: offsets 0, 8, 24, 28, 36, 40 (44 bytes; a test holds GpuVertex to it)
const ATTRS: [wgpu::VertexAttribute; 6] =
    wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x4, 2 => Uint32, 3 => Float32x2, 4 => Uint32, 5 => Uint32];

/// The two pipelines (the ordinary blend; the aurora's lighten) for this many samples a pixel.
fn pipelines(device: &wgpu::Device, layout: &wgpu::PipelineLayout, shader: &wgpu::ShaderModule, format: wgpu::TextureFormat, samples: u32) -> (wgpu::RenderPipeline, wgpu::RenderPipeline) {
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("pipeline"),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_main"),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<GpuVertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &ATTRS,
            })],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some("fs_main"),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState { count: samples, mask: !0, alpha_to_coverage_enabled: false },
        multiview_mask: None,
        cache: None,
    });

    // the aurora's pipeline: the same, but the lighten blend (draw::mark_lighten)
    let max = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Max };
    let lighten = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("lighten"),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_main"),
            buffers: &[Some(wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<GpuVertex>() as u64, step_mode: wgpu::VertexStepMode::Vertex, attributes: &ATTRS })],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some("fs_lighten"),
            targets: &[Some(wgpu::ColorTargetState { format, blend: Some(wgpu::BlendState { color: max, alpha: max }), write_mask: wgpu::ColorWrites::ALL })],
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState { count: samples, mask: !0, alpha_to_coverage_enabled: false },
        multiview_mask: None,
        cache: None,
    });
    (pipeline, lighten)
}

/// A kept buffer at least `need` bytes long (grown to the next power of two, 64 KiB at least, when outgrown); a handle to it (wgpu buffers are shared handles).
fn grown(device: &wgpu::Device, buf: &mut Option<wgpu::Buffer>, need: usize, usage: wgpu::BufferUsages, label: &str) -> wgpu::Buffer {
    if buf.as_ref().is_none_or(|b| (b.size() as usize) < need) {
        *buf = Some(device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: need.next_power_of_two().max(1 << 16) as u64,
            usage: usage | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        }));
    }
    buf.as_ref().expect("just made").clone()
}

/// The multisampled colour target for a surface this size (None without multisampling).
fn msaa_target(device: &wgpu::Device, config: &wgpu::SurfaceConfiguration, samples: u32) -> Option<wgpu::TextureView> {
    if samples <= 1 { return None; }
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("msaa"),
        size: wgpu::Extent3d { width: config.width.max(1), height: config.height.max(1), depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: samples,
        dimension: wgpu::TextureDimension::D2,
        format: config.format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    Some(tex.create_view(&Default::default()))
}

impl Gpu {
    // roadmap: every step that can fail (no adapter on a VM or remote session, a
    // device refused) returns None instead of panicking, so the program can leave
    // quietly. Once running, device loss and uncaptured errors set `lost` rather
    // than panicking (wgpu's default handler panics); the next frame exits.
    pub async fn new(window: Arc<Window>) -> Option<Self> {
        // wgpu 30 (session 3): the instance takes the window's display handle (needed for EGL on Wayland), and reads
        // WGPU_BACKEND and kin from the environment (handy for trying gl against vulkan on the Pi)
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle_from_env(Box::new(window.clone())));
        let surface = said(instance.create_surface(window.clone()), "no surface for the window")?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::default(),
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
                apply_limit_buckets: false, // an anti-fingerprinting measure for untrusted content: not us
            })
            .await;
        let adapter = said(adapter, "no graphics adapter that can draw to this window")?;
        let device = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("device"),
                required_features: wgpu::Features::empty(),
                // the modest limits Tinsel needs (it draws flat triangles), raised to the screen sizes this GPU can do:
                // the desktop defaults ask more than the Pi 5's V3D offers, and the device was refused (user, session 3)
                required_limits: wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
                ..Default::default()
            })
            .await;
        let (device, queue) = said(device, &format!("the graphics adapter ({}) refused a device", adapter_name(&adapter)))?;

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("shader"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let table: &[u8] = crate::draw::noise_table();
        let noise_tex = device.create_texture_with_data(&queue, &wgpu::TextureDescriptor {
            label: Some("noise"),
            size: wgpu::Extent3d { width: NOISE_N, height: NOISE_N, depth_or_array_layers: 1 },
            mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        }, wgpu::util::TextureDataOrder::LayerMajor, table);
        let noise_view = noise_tex.create_view(&wgpu::TextureViewDescriptor::default());
        let noise_samp = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("noise"),
            address_mode_u: wgpu::AddressMode::Repeat, address_mode_v: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        // the look: one small uniform for the fragment shader, rewritten each frame
        let mill_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("mill"),
            size: (crate::mill::ROWS * crate::mill::ROW_VEC4 * 16) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let look_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("look layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                count: None,
            }, wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
                count: None,
            }, wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            }, wgpu::BindGroupLayoutEntry {
                binding: 3,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: true }, has_dynamic_offset: false, min_binding_size: None },
                count: None,
            }, wgpu::BindGroupLayoutEntry {
                binding: 4,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                count: None,
            }],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("layout"),
            bind_group_layouts: &[Some(&look_layout)],
            immediate_size: 0,
        });
        // Neither callback may panic. (wgpu 27 on: the error callback is an Arc, Send + Sync: it only sets a flag.)
        let lost = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let flag = lost.clone();
        // (the first of either is written to the crash log: a screen saver that stops by itself should say why)
        device.on_uncaptured_error(Arc::new(move |err: wgpu::Error| {
            if !flag.swap(true, std::sync::atomic::Ordering::Relaxed) { crate::crashlog::note(&format!("graphics error, exiting: {err}")); }
        }));
        let flag = lost.clone();
        device.set_device_lost_callback(move |reason, message| {
            let was = flag.swap(true, std::sync::atomic::Ordering::Relaxed);
            // Destroyed is our own doing (closing down), not a trouble
            if !was && reason != wgpu::DeviceLostReason::Destroyed { crate::crashlog::note(&format!("graphics device lost ({reason:?}), exiting: {message}")); }
        });

        let info = adapter.get_info();
        let adapter_line = format!("{} ({:?}, {:?}, driver {} {})", info.name, info.backend, info.device_type, info.driver, info.driver_info);
        let adapter_kind = match info.device_type {
            wgpu::DeviceType::Cpu => AdapterKind::Software,
            wgpu::DeviceType::IntegratedGpu => AdapterKind::Integrated,
            wgpu::DeviceType::DiscreteGpu => AdapterKind::Discrete,
            _ => AdapterKind::Other,
        };
        let kit = Kit { instance, adapter, device, queue, shader, layout, look_layout, noise_view, noise_samp, mill_buf, lost, adapter_kind, adapter_line };
        Self::on(kit, window, surface)
    }

    // roadmap: another screen on this one's graphics device (Gemini's review,
    // 12-14: each monitor had made its own instance, adapter, device, shader,
    // noise table and mill; on a 3-monitor PC, three of everything). The new
    // window's surface comes from this instance; if this adapter can draw to
    // it, the screen shares the device (and its shader, layout, noise and
    // mill); its own are the surface, its look and light, its pipelines (its
    // surface's format) and its buffers. A monitor on another GPU that this
    // adapter can't reach gets a device of its own, as before.
    /// A screen for another window, sharing this one's device where it can.
    pub async fn new_sharing(&self, window: Arc<Window>) -> Option<Self> {
        if let Ok(surface) = self.kit.instance.create_surface(window.clone()) {
            if self.kit.adapter.is_surface_supported(&surface) {
                if let Some(g) = Self::on(self.kit.clone(), window.clone(), surface) { return Some(g); }
            }
        }
        Self::new(window).await
    }

    /// This screen: a window's surface on a kit's device.
    fn on(kit: Kit, window: Arc<Window>, surface: wgpu::Surface<'static>) -> Option<Self> {
        let size = window.inner_size();
        let (adapter, device) = (&kit.adapter, &kit.device);
        let caps = surface.get_capabilities(adapter);
        let format = caps.formats.iter().copied().find(|f| f.is_srgb()).or_else(|| caps.formats.first().copied())?;
        let alpha_mode = caps.alpha_modes.first().copied()?;
        // (wgpu 30, as 25: Adapter::get_texture_format_features, TextureFormatFeatureFlags::sample_count_supported)
        let can = if adapter.get_texture_format_features(format).flags.sample_count_supported(MSAA) { MSAA } else { 1 };
        let samples = can; // (smooth until the naughty list says otherwise: set_smooth)

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            // Mailbox where there is one: tear-free like vsync, but a present never waits on the compositor. Under
            // Wayland, plain vsync (FIFO) blocks for as long as a window is covered: one hidden screen froze every
            // screen (the Pi 5, session 3). Our own frame cap sets the pace either way.
            present_mode: if caps.present_modes.contains(&wgpu::PresentMode::Mailbox) { wgpu::PresentMode::Mailbox } else { wgpu::PresentMode::AutoVsync },
            desired_maximum_frame_latency: 2,
            alpha_mode,
            view_formats: vec![],
            // sRGB, as ever: never an HDR space (the 0.61 and 0.85 caps assume sRGB output)
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        surface.configure(device, &config);

        let look_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("look"),
            size: 32,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sky_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("sky light"),
            size: (crate::light::PACK * 16) as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let look_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("look group"),
            layout: &kit.look_layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: look_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&kit.noise_view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&kit.noise_samp) },
                wgpu::BindGroupEntry { binding: 3, resource: kit.mill_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 4, resource: sky_buf.as_entire_binding() }],
        });
        let (pipeline, lighten) = pipelines(device, &kit.layout, &kit.shader, format, samples);
        let msaa = msaa_target(device, &config, samples);
        let drill = if cfg!(debug_assertions) {
            std::env::var("TINSEL_SURFACE_DRILL").ok().map(|d| match d.split_once(':') {
                Some((what, every)) => (what.to_string(), every.parse().unwrap_or(DRILL_EVERY).max(2), 0),
                None => (d, DRILL_EVERY, 0),
            })
        } else { None };
        Some(Self { kit, rest: 0.0, rest_until: None, window: window.clone(), surface, drill, config, pipeline, lighten, look_buf, mill_seen: 0, sky_buf, vbuf: None, ibuf: None, look_group, look: [0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0], samples, can, msaa })
    }

    /// Where a first run starts on the safety net's ladder, for this machine's graphics.
    pub fn first_rung(&self) -> usize { crate::pulp::first_rung(self.kit.adapter_kind) }

    pub fn is_lost(&self) -> bool { self.kit.lost.load(std::sync::atomic::Ordering::Relaxed) }

    /// Configure the surface afresh (and the MSAA target to match).
    fn reconfigure(&mut self) {
        self.surface.configure(&self.kit.device, &self.config);
        self.msaa = msaa_target(&self.kit.device, &self.config, self.samples);
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        if w > 0 && h > 0 {
            self.config.width = w;
            self.config.height = h;
            self.surface.configure(&self.kit.device, &self.config);
            self.msaa = msaa_target(&self.kit.device, &self.config, self.samples);
        }
    }

    /// Smooth edges (MSAA, where the adapter can) or sawtooth (one sample a pixel: cheaper on a Pi, 12-10);
    /// rebuilds the pipelines and the target only when that changes.
    pub fn set_smooth(&mut self, smooth: bool) {
        let samples = if smooth { self.can } else { 1 };
        if samples == self.samples { return; }
        self.samples = samples;
        (self.pipeline, self.lighten) = pipelines(&self.kit.device, &self.kit.layout, &self.kit.shader, self.config.format, samples);
        self.msaa = msaa_target(&self.kit.device, &self.config, samples);
    }

    pub fn aspect(&self) -> f32 { self.config.width as f32 / self.config.height as f32 }

    /// One line for the screens log: adapter, surface size, format, present mode, samples.
    pub fn describe(&self) -> String {
        format!("gpu: {}; surface {}x{} {:?} {:?}, {}x MSAA", self.kit.adapter_line, self.config.width, self.config.height, self.config.format, self.config.present_mode, self.samples)
    }

    /// True while this screen is resting: its display stopped taking frames.
    pub fn resting(&self) -> bool { self.rest_until.is_some_and(|t| Instant::now() < t) }

    // roadmap: draw and present one frame, or say why not (wgpu 30's
    // CurrentSurfaceTexture, session 3; the wgpu 25 rules kept where they
    // still fit):
    //   Success: draw it.
    //   Suboptimal: draw it and present it (it is a frame), then reconfigure
    //     the surface and the MSAA target; still Ok, as it was shown.
    //   Timeout: the display isn't taking frames: leave the surface alone and
    //     rest REST_MIN, doubling to REST_MAX (Asleep).
    //   Occluded (new): the window is minimized or covered (on a Mac, PULP's
    //     window over the saver, perhaps): rest HIDDEN_REST, never doubling,
    //     as it can come back any moment (Hidden). (Was REST_MIN, 1 s: the
    //     user saw "no motion for a second when switching windows".)
    //   Outdated: reconfigure (Rebuilt).
    //   Lost: wgpu 30 says recreate the surface from the instance, then
    //     configure; if that fails, the device is gone: set `lost`, and the
    //     next frame exits quietly (Rebuilt).
    //   Validation: our error callback has already set `lost` (Rebuilt).
    // With multisampling, the frame is drawn into the multisampled target and
    // resolved into the surface's texture (the samples need not be kept). In
    // debug builds TINSEL_SURFACE_DRILL=suboptimal|timeout|occluded|outdated|
    // lost[:every] fakes that result every DRILL_EVERY (or `every`) frames, to
    // exercise the paths.
    pub fn render(&mut self, geo: &VertexBuffers<GpuVertex, u32>) -> Result<(), Refusal> {
        let mut fetched = self.surface.get_current_texture();
        if let Some((what, every, n)) = &mut self.drill {
            *n += 1;
            if *n % *every == 0 {
                let real = match fetched { wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => Some(t), _ => None };
                fetched = match what.as_str() {
                    "suboptimal" => match real { Some(t) => wgpu::CurrentSurfaceTexture::Suboptimal(t), None => wgpu::CurrentSurfaceTexture::Outdated },
                    "timeout" => wgpu::CurrentSurfaceTexture::Timeout,
                    "occluded" => wgpu::CurrentSurfaceTexture::Occluded,
                    "outdated" => wgpu::CurrentSurfaceTexture::Outdated,
                    _ => wgpu::CurrentSurfaceTexture::Lost,
                };
            }
        }
        let (frame, suboptimal) = match fetched {
            wgpu::CurrentSurfaceTexture::Success(f) => (f, false),
            wgpu::CurrentSurfaceTexture::Suboptimal(f) => (f, true),
            wgpu::CurrentSurfaceTexture::Timeout => {
                self.rest = if self.rest <= 0.0 { REST_MIN } else { (self.rest * 2.0).min(REST_MAX) };
                self.rest_until = Some(Instant::now() + Duration::from_secs_f32(self.rest));
                return Err(Refusal::Asleep { rest: self.rest });
            }
            wgpu::CurrentSurfaceTexture::Occluded => {
                self.rest = HIDDEN_REST;
                self.rest_until = Some(Instant::now() + Duration::from_secs_f32(self.rest));
                return Err(Refusal::Hidden { rest: self.rest });
            }
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.reconfigure();
                return Err(Refusal::Rebuilt("Outdated".to_string()));
            }
            wgpu::CurrentSurfaceTexture::Lost => {
                match self.kit.instance.create_surface(self.window.clone()) {
                    Ok(surface) => { self.surface = surface; self.reconfigure(); }
                    Err(_) => self.kit.lost.store(true, std::sync::atomic::Ordering::Relaxed),
                }
                return Err(Refusal::Rebuilt("Lost (surface recreated)".to_string()));
            }
            wgpu::CurrentSurfaceTexture::Validation => return Err(Refusal::Rebuilt("Validation".to_string())),
        };
        self.rest = 0.0;
        self.rest_until = None;
        let view = frame.texture.create_view(&Default::default());
        self.kit.queue.write_buffer(&self.look_buf, 0, bytemuck::cast_slice(&self.look));
        self.kit.queue.write_buffer(&self.sky_buf, 0, bytemuck::cast_slice(&crate::light::frame_pack()));
        if let Some((v, table)) = crate::mill::newer(self.mill_seen) {
            self.kit.queue.write_buffer(&self.kit.mill_buf, 0, bytemuck::cast_slice(&table));
            self.mill_seen = v;
        }
        let mut enc = self.kit.device.create_command_encoder(&Default::default());
        // the frame's triangles into this screen's own buffers, kept from frame to frame and grown when outgrown
        // (they were made afresh every frame until 12-14: Gemini's review)
        let (vbytes, ibytes): (&[u8], &[u8]) = (bytemuck::cast_slice(&geo.vertices), bytemuck::cast_slice(&geo.indices));
        let vbuf = grown(&self.kit.device, &mut self.vbuf, vbytes.len(), wgpu::BufferUsages::VERTEX, "vbuf");
        let ibuf = grown(&self.kit.device, &mut self.ibuf, ibytes.len(), wgpu::BufferUsages::INDEX, "ibuf");
        if !vbytes.is_empty() { self.kit.queue.write_buffer(&vbuf, 0, vbytes); }
        if !ibytes.is_empty() { self.kit.queue.write_buffer(&ibuf, 0, ibytes); }
        {
            let (target, resolve, store) = match &self.msaa {
                Some(m) => (m, Some(&view), wgpu::StoreOp::Discard),
                None => (&view, None, wgpu::StoreOp::Store),
            };
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: resolve,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(CLEAR), store },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if !geo.indices.is_empty() {
                let n = geo.indices.len() as u32;
                pass.set_bind_group(0, &self.look_group, &[]);
                pass.set_vertex_buffer(0, vbuf.slice(..vbytes.len() as u64));
                pass.set_index_buffer(ibuf.slice(..ibytes.len() as u64), wgpu::IndexFormat::Uint32);
                // the aurora's stretch with the lighten blend, the rest as ever, in order
                let (lo, hi) = crate::draw::take_lighten(n).unwrap_or((n, n));
                pass.set_pipeline(&self.pipeline);
                if lo > 0 { pass.draw_indexed(0..lo, 0, 0..1); }
                if hi > lo { pass.set_pipeline(&self.lighten); pass.draw_indexed(lo..hi, 0, 0..1); pass.set_pipeline(&self.pipeline); }
                if n > hi { pass.draw_indexed(hi..n, 0, 0..1); }
            }
        }
        self.kit.queue.submit([enc.finish()]);
        self.kit.queue.present(frame); // (wgpu 30: presenting moved from the frame to the queue)
        if suboptimal { self.reconfigure(); } // shown, then the surface brought back in line
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // roadmap: the effects' far averages are written twice, in draw.rs and
    // at the shader's top (FXM_*): each line there must say what draw says.
    #[test]
    fn the_shader_knows_each_effects_far_average() {
        for (name, v) in [("GLITTER", crate::draw::FX_GLITTER_MEAN), ("FLOCK", crate::draw::FX_FLOCK_MEAN), ("LEAF", crate::draw::FX_LEAF_MEAN),
                          ("ICE", crate::draw::FX_ICE_MEAN), ("IRID", crate::draw::FX_IRID_MEAN), ("CANDY", crate::draw::FX_CANDY_MEAN)] {
            let line = SHADER.lines().find(|l| l.starts_with(&format!("const FXM_{name}: f32 = "))).unwrap_or_else(|| panic!("FXM_{name} in the shader"));
            let said: f32 = line.rsplit("= ").next().unwrap().trim_end_matches(';').parse().unwrap();
            assert!((said - v).abs() < 1e-6, "FXM_{name}: the shader says {said}, draw.rs {v}");
        }
        let frost = SHADER.lines().find(|l| l.contains("min(0.55 + 0.45 * g, 1.0) * 0.85, ")).expect("fx_frost's return");
        assert!(frost.contains(&format!("{:.2})", crate::draw::FX_FROST_MEAN)), "fx_frost's mean in the shader: {frost}");
    }

    // roadmap: parse SHADER as wgpu would, validate it with every capability
    // switched on (a real adapter grants fewer, but none of ours are exotic),
    // then check the vertex stage reads exactly GpuVertex's five attributes.
    #[test]
    fn the_shader_compiles_and_reads_the_vertex_we_send() {
        let module = naga::front::wgsl::parse_str(SHADER).unwrap_or_else(|e| panic!("{}", e.emit_to_string(SHADER)));
        naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
            .validate(&module)
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(SHADER)));
        let vs = module.entry_points.iter().find(|e| e.name == "vs_main").expect("vs_main");
        let locations: Vec<u32> = vs.function.arguments.iter().filter_map(|a| match a.binding {
            Some(naga::Binding::Location { location, .. }) => Some(location),
            _ => None,
        }).collect();
        assert_eq!(locations, vec![0, 1, 2, 3, 4, 5], "the pipeline's vertex_attr_array names these six");
        assert!(module.entry_points.iter().any(|e| e.name == "fs_main"));
    }
}
