// draw — the toolkit every picture is made with: the vertex the GPU reads,
// colour ramps, ribbons, and a guard that keeps lyon from ever seeing a
// non-finite number. Plain data and lyon only: no wgpu, no winit.
//
// Some of it waits for the elves (strings will be ribbons; outlines go through
// lyon), hence the allow. Take it off once they arrive.
#![allow(dead_code)]

use crate::sim::Vec2;
use bytemuck::{Pod, Zeroable};
use lyon::path::Path;
use lyon::tessellation::{StrokeVertex, StrokeVertexConstructor};
pub use lyon::tessellation::VertexBuffers;

/// What the fragment shader draws across a triangle (GpuVertex::pattern).
/// uv counts repeats: one unit is one stripe pair, one check, one dot.
pub mod pattern {
    pub const FLAT: u32 = 0;     // `color`, nothing else
    pub const STRIPES: u32 = 1;  // bands of `alt` on `color` (width and direction in the code)
    pub const GINGHAM: u32 = 2;  // bands across u and v; where they cross, all `alt`
    pub const DOTS: u32 = 3;     // `alt` dots on a `color` ground
    pub const ZIGZAG: u32 = 4;   // a trim: an `alt` line zigzagging along u
    pub const DIAMONDS: u32 = 5; // a trim: a chain of `alt` diamonds along u
    pub const FROST: u32 = 6;    // polar hoarfrost on a pine tier: `alt` specks, gathering at its edges (draw::frost)
    pub const RAYS: u32 = 7;     // the aurora's feathering: streaks toward `alt` (its own colour, clear), stretched up (draw::rays)
    // the livery's effects (livery::Effect), each a sheet laid over a part (puppet::fan_fx): from `color` toward
    // `alt` as its pattern says, in the part's own frame (uv in effect cells, FX_CELL x its scale)
    pub const FX_FROST: u32 = 8;
    pub const FX_GLITTER: u32 = 9;
    pub const FX_FLOCK: u32 = 10;
    pub const FX_LEAF: u32 = 11;
    pub const FX_ICE: u32 = 12;
    pub const FX_IRID: u32 = 13; // (stained glass's old place)
    pub const FX_CANDY: u32 = 14;
    pub const CLOTH: u32 = 15;   // a cloth's passes woven into one (mill.rs): the row in the width byte; `color` the caller's light at black, `alt` at the row's grey, and the fade
    pub const CLOTH_LIT: u32 = 1 << 16; // a woven cloth lit by the scene's light (light::apply marks it; the shader lights each band)
    pub const ACROSS_U: u32 = 0; // stripe directions
    pub const ACROSS_V: u32 = 1;
    pub const TWILL: u32 = 2;
    pub const GRID: u32 = 3;     // across u AND v in one pass: a windowpane's two sets of lines at once (Dustan's Pi, 12-10: each pass a layer over the whole part)

    /// The shader's pattern code: id, a width share (0..1; 0 means a half), a direction.
    pub fn code(id: u32, width: f32, dir: u32) -> u32 {
        id | (((width.clamp(0.0, 1.0) * 255.0).round() as u32) << 8) | (dir << 16)
    }
}

/// One vertex as the GPU reads it: 44 bytes (a test holds it there).
#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
pub struct GpuVertex {
    pub pos: [f32; 2],   // clip space
    pub color: [f32; 4], // linear rgba: the ground, or the only colour (FLAT)
    pub alt: u32,        // the pattern's second ink, rgba8 (pack_rgba8)
    pub uv: [f32; 2],    // pattern coordinates, in repeats
    pub pattern: u32,    // pattern::*
    pub fx: u32,         // an effect over the pattern (livery::pack_fx); 0 none
}

impl GpuVertex {
    pub fn flat(pos: [f32; 2], color: [f32; 4]) -> GpuVertex {
        GpuVertex { pos, color, alt: 0, uv: [0.0; 2], pattern: pattern::FLAT, fx: 0 }
    }
    pub fn patterned(pos: [f32; 2], color: [f32; 4], alt: [f32; 4], uv: [f32; 2], pattern: u32) -> GpuVertex {
        GpuVertex { pos, color, alt: pack_rgba8(alt), uv, pattern, fx: 0 }
    }
}

/// A colour as four bytes, red lowest: what the shader's unpack4x8unorm reads back.
pub fn pack_rgba8(c: [f32; 4]) -> u32 {
    c.iter().enumerate().fold(0u32, |acc, (i, x)| acc | (((x.clamp(0.0, 1.0) * 255.0).round() as u32) << (8 * i)))
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t.clamp(0.0, 1.0) }
// roadmap: the look (session 3, "Tinsel is suggestive of the look"): plain
// paper, or shine, toggled in PULP with P. Art direction (user): a texture
// only where it's pinned to what it's on ("Tinsel the bear in Tinsel texture
// that stays put as he plows across it is reality breaking"); "elves don't
// need any shine as they walk through a sparkle landscape"; baubles stay
// craft paper, with an occasional gleam (`gleam`, drawn as a shape). So the
// shader's shine goes one place: the land's snow (face LAND, uv its world x
// and depth): snowy glitter, "ice cube" flakes pinned to the snow, drifting
// with it, each catching the light at its own angle, the angle shifting as it
// crosses the view (glitter to a moving eye) and slowly with time.
// Which surfaces: a vertex's face, the pattern code's top byte: 0 none (the
// sky, aurora, clouds, flakes, the menus); 1 never (strings, flames,
// shadows, faces); 2..=253 a tilt (cards and things: tagged for a later
// look, not shining now); 254 a gleam (lit, capped at 0.85); 255 the land. The base stays within the
// paper's 0.61; only small glints and a rare sparkle reach to 0.85. The
// fragment shader (gpu::SHADER) and the mirror (`shine` below) do the same
// sums: keep them in step.
pub mod face {
    /// Untagged: never shines (the sky and all that's drawn before the land; the menus).
    pub const NONE: u32 = 0;
    /// In the scene, but not to shine.
    pub const NEVER: u32 = 1;
    /// The land's snow: glitter by its world coordinates.
    pub const LAND: u32 = 255;
    /// A bauble's gleam: lit like the rest (moon, aurora, fire), but held to the shine's 0.85, not the paper's 0.61.
    pub const GLEAM: u32 = 254;
    /// The most a channel may be: the paper's 0.61, or a gleam's 0.85 (user, session 3: "craft paper mode
    /// at 0.61 is a fine limit, and shine at 0.85 is a fine limit").
    pub fn cap(f: u32) -> f32 { if f == GLEAM { 0.85 } else { 0.61 } }
    /// A card tilted `th` radians: its face byte (2..=253).
    pub fn tilt(th: f32) -> u32 {
        use std::f32::consts::PI;
        let t = (th + PI).rem_euclid(2.0 * PI) / (2.0 * PI);
        2 + ((t * 251.0).round() as u32).min(251)
    }
    /// A face byte's tilt (radians).
    pub fn angle(f: u32) -> f32 { (f as f32 - 2.0) / 251.0 * 2.0 * std::f32::consts::PI - std::f32::consts::PI }
}

// roadmap: the bulb (user, session 3: a light bulb key, dim for "this is a
// screen saver", bright for outdoor projection: "our limits going to 1.0",
// "the sky gets darker, the landscape darker in shadow and brighter where
// aurora hit, the actors stand out more generally and are well lit";
// "snow flakes and snow people stay bright white, the snow on the ground
// fades a bit, but still glints bright"). No extra pass: the last step of the
// colour the shader already works out, by a role each vertex carries (three
// spare bits of the pattern id, 5..=7; ids run 0..=7). Hue kept: the
// brightest channel t (the paper's 0.61 as 1) goes through its role's curve
// and the colour is scaled to match, anything over 1 scaled back to 1:
// sky t^1.8 (the dark sinks, stars and aurora stay up), the sky's per
// channel instead (so the aurora's lighten blend, a max, grades the same
// whether before or after: faint curtain hems that hide under the sky stay
// hidden as both darken); land 0.88 t^1.5
// (shadows sink, snow fades a bit, lit snow and its glints, over the paper's
// 0.61 to begin with, still reach the top); actors 1.12 t^0.8 (lifted, mid
// tones most) with a toe, times smoothstep(0, 0.3, t), so their blacks stay
// black (user: "penguins in bright lightbulb mode appear grey and white, they
// should read tuxedo black and white"); animals the same, their colour first
// pushed SATURATE further from its own grey (user: "reindeer likewise color
// shift towards gray ... perhaps their original tawny color was better": a
// lifted brown reads pale; an elf's loom wear is left as it was woven); snow t/0.9 (white). Untagged (the menus) as it is. Dim: as
// it is, everything. The fragment shader (gpu::SHADER, grade) does the same
// sums: keep them in step.
pub mod role {
    pub const NONE: u32 = 0;  // as drawn (the menus, anything untagged)
    pub const SKY: u32 = 1;
    pub const LAND: u32 = 2;  // snow on the ground, pines, what lies on it
    pub const ACTOR: u32 = 3; // elves, animals, their things
    pub const SNOW: u32 = 4;  // falling snow, snow folk, snow people
    pub const BEAST: u32 = 5; // the animals: lit as actors, their colour fuller (a reindeer's tawny, not grey)
    pub const SHIFT: u32 = 5;
    pub const MASK: u32 = 7 << SHIFT;
    /// A pattern code's id, without its role.
    pub fn id(pat: u32) -> u32 { pat & 31 }
    pub fn of(pat: u32) -> u32 { (pat & MASK) >> SHIFT }
}

/// Give the vertices from `from` on a role (only those without one yet).
pub fn set_role(geo: &mut VertexBuffers<GpuVertex, u32>, from: usize, r: u32) {
    let to = geo.vertices.len();
    for v in geo.vertices[from.min(to)..to].iter_mut() {
        if role::of(v.pattern) == role::NONE { v.pattern = (v.pattern & !role::MASK) | (r << role::SHIFT); }
    }
}

/// How much fuller an animal's colour runs under a bright bulb (draw::grade, gpu's grade: keep in step).
pub const SATURATE: f32 = 1.6;

/// The bulb's grade of a finished colour (see the roadmap above): `bright` 0 dim (as it is) to 1 bright.
pub fn grade(c: [f32; 4], pat: u32, bright: f32) -> [f32; 4] {
    let r = role::of(pat);
    if bright <= 0.0 || r == role::NONE { return c; }
    if r == role::SKY {
        let g = |x: f32| x + ((x.max(0.0) / 0.61).powf(1.8).min(1.0) - x) * bright.min(1.0);
        return [g(c[0]), g(c[1]), g(c[2]), c[3]];
    }
    let b = bright.min(1.0);
    let c = if r == role::BEAST {
        let grey = (c[0] + c[1] + c[2]) / 3.0;
        let s = 1.0 + (SATURATE - 1.0) * b;
        [(grey + (c[0] - grey) * s).max(0.0), (grey + (c[1] - grey) * s).max(0.0), (grey + (c[2] - grey) * s).max(0.0), c[3]]
    } else { c };
    let top = c[0].max(c[1]).max(c[2]);
    if top <= 1e-6 { return c; }
    let t = top / 0.61;
    let to = match r { role::SKY => t.powf(1.8), role::LAND => 0.88 * t.powf(1.5), role::ACTOR => 1.12 * t.powf(0.8) * smoothstep(0.0, 0.3, t), role::BEAST => t.powf(1.3) * smoothstep(0.0, 0.3, t), _ => t / 0.9 }.min(1.0);
    let k = 1.0 + (to / top - 1.0) * bright.min(1.0);
    [c[0] * k, c[1] * k, c[2] * k, c[3]]
}

/// Give the vertices from `from` on a face (only those with none yet, if `fill`).
pub fn set_face(geo: &mut VertexBuffers<GpuVertex, u32>, from: usize, f: u32, fill: bool) {
    let to = geo.vertices.len();
    set_face_range(geo, from, to, f, fill);
}

/// As set_face, the vertices from..to.
pub fn set_face_range(geo: &mut VertexBuffers<GpuVertex, u32>, from: usize, to: usize, f: u32, fill: bool) {
    for v in geo.vertices[from.min(to)..to].iter_mut() {
        if fill && v.pattern >> 24 != face::NONE { continue; }
        v.pattern = (v.pattern & 0x00FF_FFFF) | (f << 24);
    }
}

// roadmap: a gleam (session 3: baubles "craft paper ... everywhere and just
// add a occasional gleam sprite atop them every 7 seconds or so"): a soft
// four-pointed star over a bauble's light side, for a moment. Each bauble
// keeps its own beat: a period of 6 to 8 s and a phase, both from a hash of
// its seed (where it hangs), so no two gleam together. A gleam lasts GLEAM
// seconds, growing and fading (sin); four long points, four short between,
// and a brighter core. Face GLEAM: lit like the rest of the land (the moon's
// cool, the aurora's wash, a fire's warmth: a glint is the colour of the
// light it throws back, user: "no to pure white"), but held to the shine's
// 0.85 rather than the paper's 0.61. Shine only: in paper, baubles are paper.
/// How long a gleam lasts (s).
pub const GLEAM: f32 = 0.45;

/// How bright a bauble's gleam is now (0 most of the time): its beat from `seed`, at `clock`.
pub fn gleam_now(seed: f32, clock: f32) -> f32 {
    let h = |x: f32| ((x * 12.9898).sin() * 43758.547).fract().abs();
    let period = 6.0 + 2.0 * h(seed);
    let t = (clock + h(seed + 7.31) * period).rem_euclid(period);
    if t < GLEAM { (std::f32::consts::PI * t / GLEAM).sin() } else { 0.0 }
}

/// A gleam at `at` (screen units, x across the aspect), `size` its long points' reach, `k` its brightness 0..1.
pub fn gleam(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, at: [f32; 2], size: f32, k: f32) {
    if k <= 0.0 || size <= 0.0 { return; }
    let v0 = geo.vertices.len();
    let star = |reach: f32, color: [f32; 4], geo: &mut VertexBuffers<GpuVertex, u32>| {
        let base = geo.vertices.len() as u32;
        geo.vertices.push(GpuVertex::flat([at[0] / aspect, at[1]], color));
        for n in 0..8 {
            let a = n as f32 * std::f32::consts::FRAC_PI_4;
            let r = if n % 2 == 0 { reach } else { 0.22 * reach };
            geo.vertices.push(GpuVertex::flat([(at[0] + r * a.cos()) / aspect, at[1] + r * a.sin()], color));
        }
        for n in 0..8u32 { geo.indices.extend_from_slice(&[base, base + 1 + n, base + 1 + (n + 1) % 8]); }
    };
    let s = size * (0.6 + 0.4 * k);
    star(s, [0.80, 0.82, 0.85, 0.75 * k], geo);
    star(0.45 * s, [0.85, 0.85, 0.84, k], geo);
    set_face(geo, v0, face::GLEAM, false);
}

/// The looks, as the shader's uniform has them (mode).
pub mod look { pub const PAPER: u32 = 0; pub const SHINE: u32 = 1; }

fn pcg(v: u32) -> u32 {
    let s = v.wrapping_mul(747796405).wrapping_add(2891336453);
    let w = ((s >> ((s >> 28) + 4)) ^ s).wrapping_mul(277803737);
    (w >> 22) ^ w
}
// roadmap: the noise table (gpu.rs uploads it; Dustan's Pi, 12-10: a texel read
// is far cheaper there than three 32-bit multiplies a value). The pcg lattice,
// 8-bit, NOISE_N square, repeating (x & 255): lattice reads it as the shader's
// textureLoad does; vnoise blends four of it by the smoothstep of the
// fraction, as the shader's one filtered read at i + s + 0.5 does (the
// hardware's blend weights are coarser: the mirror is near, not exact).
pub const NOISE_N: usize = 256;
pub fn noise_table() -> &'static [u8] {
    static TABLE: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| (0..NOISE_N * NOISE_N).map(|k| {
        let (x, y) = ((k % NOISE_N) as u32, (k / NOISE_N) as u32);
        (pcg(x.wrapping_add(y.wrapping_mul(0x9E37_79B9))) as f32 / 4294967295.0 * 255.0).round() as u8
    }).collect())
}
pub(crate) fn lattice(x: i32, y: i32) -> f32 {
    noise_table()[(y & 255) as usize * NOISE_N + (x & 255) as usize] as f32 / 255.0
}
pub(crate) fn vnoise(x: f32, y: f32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let (fx, fy) = (x - ix, y - iy);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (i, j) = (ix as i32, iy as i32);
    let (a, b, c, d) = (lattice(i, j), lattice(i + 1, j), lattice(i, j + 1), lattice(i + 1, j + 1));
    let top = a + (b - a) * sx;
    let bot = c + (d - c) * sx;
    top + (bot - top) * sy
}
fn cap_to(o: [f32; 3], m: f32) -> [f32; 3] {
    let top = o[0].max(o[1]).max(o[2]);
    if top > m { o.map(|x| x * m / top) } else { o }
}

/// WGSL's fract: always in [0, 1) (Rust's own .fract() keeps the sign, and a part's uv can be negative).
fn fr(x: f32) -> f32 { x - x.floor() }

/// Cells: a grid warped a little by noise (no ruler edges): (the cell's own random, how far from its seam, 0..0.5).
fn cells(q: [f32; 2]) -> (f32, f32) {
    let n = 0.65 * vnoise(q[0], q[1]) + 0.35 * vnoise(2.3 * q[0] + 5.1, 2.3 * q[1] + 1.7);
    let w = [q[0] + 0.5 * (n - 0.5), q[1] + 0.5 * (vnoise(q[1] + 3.3, q[0] - 1.9) - 0.5)];
    let r = lattice(w[0].floor() as i32, w[1].floor() as i32);
    let (fx, fy) = (fr(w[0]), fr(w[1]));
    (r, fx.min(1.0 - fx).min(fy).min(1.0 - fy))
}

/// Flakes: cells with a thin seam: (the flake's own random, how near its seam).
fn flakes(q: [f32; 2]) -> (f32, f32) {
    let (r, edge) = cells(q);
    (r, 1.0 - smoothstep(0.0, 0.06, edge))
}

/// The land's glitter flakes per world unit: across, and in depth (the snow is seen low, so depth packs tight).
pub const GLITTER: [f32; 2] = [11.0, 26.0];

/// A shaded colour in the given look (see the roadmap above). `look`: mode, clock (s), aspect,
/// strength (1 as designed, 0 plain paper: the settings file's look_strength).
/// `clip`: the spot in clip space; `pix`: in pixels (unused now); `uv`: its anchor, or zero.
pub fn shine(c: [f32; 4], pat: u32, uv: [f32; 2], clip: [f32; 2], _pix: [f32; 2], look: [f32; 4]) -> [f32; 4] {
    let f = pat >> 24;
    if f != face::LAND || look[0] < 0.5 || look[3] <= 0.0 || (uv[0] == 0.0 && uv[1] == 0.0) { return c; }
    let o = glitter(c, [uv[0] * GLITTER[0], uv[1] * GLITTER[1]], clip, look[1], [0.9, 0.2, 0.10, 0.22]);
    let k = look[3];
    [c[0] + (o[0] - c[0]) * k, c[1] + (o[1] - c[1]) * k, c[2] + (o[2] - c[2]) * k, c[3]].map(|x| x.max(0.0))
}

/// Glitter over flakes at `q`: `k` = base low, base span, glint, sparkle.
fn glitter(c: [f32; 4], q: [f32; 2], clip: [f32; 2], t: f32, k: [f32; 4]) -> [f32; 4] {
    let (r, seam) = flakes(q);
    // each flake's angle, shifting as it crosses the view (and slowly with time)
    let facet = (0.5 + 0.5 * (std::f32::consts::TAU * r + 2.2 * clip[0] + 0.15 * t).cos()).powf(3.0);
    let glint = facet.powf(12.0);
    let cool = [0.96, 0.99, 1.04];
    let base = cap_to([0, 1, 2].map(|i| c[i] * (k[0] + k[1] * facet) * cool[i] * (1.0 - 0.03 * seam)), 0.61);
    let tick = (t * 5.0).floor() as i32;
    let r2 = lattice(q[0].floor() as i32 + 7919 * tick, q[1].floor() as i32);
    let spark = if r2 > 0.997 { k[3] } else { 0.0 };
    let lift = k[2] * glint + spark;
    let o = cap_to([0, 1, 2].map(|i| base[i] + lift * [0.94, 0.98, 1.0][i]), 0.85);
    [o[0], o[1], o[2], c[3]]
}

// roadmap: hoarfrost (user, session 3: the shaped overlay, at "2x and no dial
// needed"). A printed pattern on a pine tier, in the tree's own frame so it
// rides with it. uv: the point in frost cells (FROST_CELL world units), x out from the
// trunk's line, y up from the tier's hem; each tree's grain shifted by whole
// FROST_SHIFT blocks (shift = round(uv / FROST_SHIFT)) so no two trees share
// a speck layout. The pattern code's next two bytes: the tier's hem
// half-width and its height, in pairs of cells. From those, how far out the
// point is (0 on the trunk's line, 1 at the tier's slanted edge at its
// height) and how far up (0 at the hem). The cover: strongest at the edge
// (past 55% of the way out) and in a thin band over the hem; the middle
// clear. The grain: a lattice of specks, each on where a hash falls under a
// slowly clumping threshold, each its own paleness, blended across its four
// corners (as a filtered texture would be). The cover sets how much of the
// grain shows. Returns (ink share here, its average for a far tier).
/// A frost cell (world units): the mock's "2x" as it looked on screen: specks ~2 px on a pine at the home zoom on a 1080p screen
/// (0.0055, the mock's 2x measured against the tree, was under a pixel there: a milky sheen, no grain).
pub const FROST_CELL: f32 = 0.014;
/// A frost speck fades to the cover's average only once it's under about a pixel (other patterns fade far sooner).
pub const FROST_FADE: [f32; 2] = [0.7, 1.4];
pub const FROST_SHIFT: f32 = 1024.0;
/// Specks on a lattice: each corner on where its hash falls under `thr`, each its own paleness, blended across
/// the four corners (as a filtered texture would be). Hoarfrost's grain and the frost effect's, both.
fn speck_grain(uv: [f32; 2], thr: f32) -> f32 {
    let (ix, iy) = (uv[0].floor(), uv[1].floor());
    let (fx, fy) = (uv[0] - ix, uv[1] - iy);
    let speck = |i: i32, j: i32| if lattice(i, j) < thr { 0.55 + 0.45 * lattice(i + 911, j + 353) } else { 0.0 };
    let (i, j) = (ix as i32, iy as i32);
    let top = speck(i, j) + (speck(i + 1, j) - speck(i, j)) * fx;
    let bot = speck(i, j + 1) + (speck(i + 1, j + 1) - speck(i, j + 1)) * fx;
    top + (bot - top) * fy
}

pub fn frost(uv: [f32; 2], pat: u32) -> (f32, f32) {
    let x = uv[0] - FROST_SHIFT * (uv[0] / FROST_SHIFT).round();
    let y = uv[1] - FROST_SHIFT * (uv[1] / FROST_SHIFT).round();
    let wc = ((pat >> 8) & 0xFF) as f32 * 2.0;
    let hc = ((pat >> 16) & 0xFF) as f32 * 2.0;
    let up = (y.max(0.0) / hc.max(1.0)).min(1.0);
    let out = (x.abs() / (wc * (1.0 - up)).max(1.0)).min(1.0);
    let edge = ((out - 0.55) / 0.4).clamp(0.0, 1.0).powf(1.5);
    let hem = (-up / 0.07).exp();
    let cover = (edge.max(hem) * 1.15).min(1.0);
    let clump = 0.6 * vnoise(uv[0] / 16.0, uv[1] / 16.0) + 0.4 * vnoise(uv[0] / 8.0 + 5.3, uv[1] / 8.0 + 2.9);
    let thr = 0.25 + 0.5 * clump;
    let grain = speck_grain(uv, thr);
    let shape = |g: f32| ((g * (0.25 + 1.1 * cover) - 0.1 * (1.0 - cover)).clamp(0.0, 1.0)) * 0.85;
    (shape(grain), shape(0.39))
}

// ---- the livery's effects (livery::Effect), as patterns on a sheet over a part ----

/// An effect cell at scale 1, in world units (the part's own frame: uv = body point / (FX_CELL x scale)).
/// (Doubled 12-07: at 0.667 screen scale glitter had faded to a hint of noise. Dustan.)
pub const FX_CELL: f32 = 0.024;
/// Effects fade to their average once a cell is under about a pixel (as hoarfrost does).
pub const FX_FADE: [f32; 2] = [0.7, 1.4];

// roadmap: the frost effect: hoarfrost's grain, all over (no tier shape to
// gather at): fine specks, and over them coarse soft ones at half the
// frequency (a lattice shifted away so the two never line up), each under a
// threshold that clumps slowly, so the frost lies in drifts, not evenly.
// The fine and the coarse take the larger; that, lifted a touch and held
// to 0.85, is how far toward the frost's ink. Its average (for a far part)
// was measured over the lattice: fx_means_are_measured.
pub const FX_FROST_MEAN: f32 = 0.25;
pub fn fx_frost(uv: [f32; 2]) -> (f32, f32) {
    let clump = 0.6 * vnoise(uv[0] / 5.0, uv[1] / 5.0) + 0.4 * vnoise(uv[0] / 2.5 + 5.3, uv[1] / 2.5 + 2.9);
    let thr = 0.06 + 0.45 * clump;
    let fine = speck_grain(uv, thr);
    let coarse = speck_grain([0.5 * uv[0] + 17.1, 0.5 * uv[1] + 3.7], 0.7 * thr);
    let g = fine.max(0.8 * coarse);
    // crisp edges: a speck is in or out over a short ramp, its own paleness kept
    (smoothstep(0.28, 0.42, g) * (0.55 + 0.45 * g).min(1.0) * 0.85, FX_FROST_MEAN)
}

// roadmap: the other six effects, all in the part's effect cells (uv). The
// ones that shine (glitter, metal leaf, ice, candy) answer to where the part
// is on screen (`clip`) and to the clock (`t`): a walking animal's facets
// turn as it crosses the view, a standing one's still twinkle slowly (Dustan,
// session 4's end: "respond to angle and movement"). Each returns (how far
// from the sheet's ground toward its ink, its average for a far part).
//   glitter: flakes 1.6 to a cell, each a facet turning with place and time,
//     a faint glow, a bright glint near its turn's peak, and a few that spark
//     for a sixth of a second; seams dimmed.
//   flock: velvet's nap: two octaves of soft noise and a fibre speckle (no
//     shine: flock is matte).
//   metal leaf: leaves 0.3 to a cell (gilding squares), the light sweeping
//     across the whole part as it turns, each leaf tilted a little its own
//     way; seams fall to the dark ground (where the leaves meet).
//   ice: big cracked plates (0.45 to a cell), thin bright cracks, and a sheen
//     band travelling across the whole part with place and time.
//   iridescent: a thin film (soap bubble, oil on a puddle, the craft drawer's
//     iridescent cellophane): how much shows sweeps broadly with place and
//     time, and its colour (film, from irid_phase: the film's thickness as a
//     slow swirl, plus where the part is and how it's turned) slides through
//     the interference order as it moves. Subtle: the ink is the part's
//     own colour tinted, never a lamp of its own (our sky is dim).
//   hard candy: a narrow glossy streak sliding across with place and time, and
//     here and there a round specular spot.
// Their averages, measured over place and time: fx_means_are_measured.
pub const FX_GLITTER_MEAN: f32 = 0.34;
pub const FX_FLOCK_MEAN: f32 = 0.50;
pub const FX_LEAF_MEAN: f32 = 0.43;
pub const FX_ICE_MEAN: f32 = 0.22;
pub const FX_IRID_MEAN: f32 = 0.55;
pub const FX_CANDY_MEAN: f32 = 0.19;
pub fn fx_glitter(uv: [f32; 2], clip: [f32; 2], t: f32) -> (f32, f32) {
    let q = [uv[0] * 1.6, uv[1] * 1.6];
    let (r, edge) = cells(q);
    let seam = 1.0 - smoothstep(0.0, 0.06, edge);
    let facet = (0.5 + 0.5 * (std::f32::consts::TAU * r + 2.2 * clip[0] + 1.3 * clip[1] + 0.6 * t).cos()).powf(3.0);
    let glint = facet.powf(10.0);
    let tick = (t * 6.0).floor() as i32;
    let spark = if lattice(q[0].floor() as i32 + 7919 * tick, q[1].floor() as i32) > 0.985 { 1.0 } else { 0.0 };
    ((0.18 + 0.35 * facet + 0.6 * glint + spark).min(1.0) * (1.0 - 0.5 * seam), FX_GLITTER_MEAN)
}
pub fn fx_flock(uv: [f32; 2]) -> (f32, f32) {
    let n = 0.6 * vnoise(0.7 * uv[0], 0.7 * uv[1]) + 0.4 * vnoise(1.9 * uv[0] + 3.1, 1.9 * uv[1] + 7.7);
    let fibre = lattice((3.0 * uv[0]).floor() as i32, (3.0 * uv[1]).floor() as i32);
    (0.25 + 0.35 * n + 0.15 * fibre, FX_FLOCK_MEAN)
}
pub fn fx_leaf(uv: [f32; 2], clip: [f32; 2], t: f32) -> (f32, f32) {
    let (r, edge) = cells([0.3 * uv[0], 0.3 * uv[1]]);
    let seam = 1.0 - smoothstep(0.0, 0.04, edge);
    // a broad sweep across the whole part (metal reads by its gradient), each leaf tilted a little its own way
    let tilt = 0.5 + 0.5 * (std::f32::consts::TAU * 0.35 * r + 0.04 * (uv[0] + uv[1]) + 1.6 * clip[0] + 0.9 * clip[1] + 0.25 * t).cos();
    ((0.15 + 0.75 * tilt * tilt + 0.5 * tilt.powf(16.0)).clamp(0.0, 1.0) * (1.0 - 0.85 * seam), FX_LEAF_MEAN)
}
pub fn fx_ice(uv: [f32; 2], clip: [f32; 2], t: f32) -> (f32, f32) {
    let (_, edge) = cells([0.45 * uv[0], 0.45 * uv[1]]);
    let crack = 1.0 - smoothstep(0.0, 0.04, edge);
    let s = fr(0.03 * uv[0] + 0.05 * uv[1] + 0.25 * clip[0] + 0.05 * t);
    let band = smoothstep(0.0, 0.08, s) * (1.0 - smoothstep(0.08, 0.2, s));
    ((0.1 + 0.6 * crack + 0.7 * band).clamp(0.0, 1.0), FX_ICE_MEAN)
}
pub fn fx_irid(uv: [f32; 2], clip: [f32; 2], t: f32) -> (f32, f32) {
    let s = 0.5 + 0.5 * (std::f32::consts::TAU * (0.015 * (uv[0] + uv[1]) + 0.7 * clip[0] + 0.06 * t)).cos();
    (0.35 + 0.4 * s, FX_IRID_MEAN)
}
/// Where in the film's colour order a point of an iridescent sheet is (one turn of it per unit).
pub fn irid_phase(uv: [f32; 2], clip: [f32; 2], t: f32) -> f32 {
    0.012 * (0.6 * uv[0] + uv[1]) + 0.6 * vnoise(0.12 * uv[0], 0.12 * uv[1]) + 0.45 * clip[0] + 0.3 * clip[1] + 0.04 * t
}
/// The ink an iridescent sheet leads to up close: `ink`'s colour tinted through the film's order at `phase`
/// (gold, magenta, blue, green, round again), its brightness kept near the ink's own.
pub fn film(ink: [f32; 3], phase: f32) -> [f32; 3] {
    let tau = std::f32::consts::TAU;
    [0.0f32, 0.33, 0.67].map(|o| 0.5 + 0.5 * (tau * (phase + o)).cos()).iter().zip(ink).map(|(f, c)| (c * (0.55 + 0.9 * f)).min(1.0)).collect::<Vec<_>>().try_into().unwrap()
}
pub fn fx_candy(uv: [f32; 2], clip: [f32; 2], t: f32) -> (f32, f32) {
    let d = fr(0.02 * (uv[0] - uv[1]) + 0.35 * clip[0] + 0.04 * t) - 0.5;
    let streak = (-d * d / 0.0025).exp();
    let (cx, cy) = (0.5 * uv[0], 0.5 * uv[1]);
    let on = lattice(cx.floor() as i32 + 77, cy.floor() as i32 + 13) > 0.97;
    let (fx, fy) = (fr(cx) - 0.5, fr(cy) - 0.5);
    let spot = if on { 1.0 - smoothstep(0.12, 0.18, (fx * fx + fy * fy).sqrt()) } else { 0.0 };
    ((0.12 + 0.8 * streak + spot).clamp(0.0, 1.0), FX_CANDY_MEAN)
}

/// The pixel sizes (in effect cells) between which an effect eases to its average: glitter's flakes are
/// finer than a cell, so it goes sooner.
pub fn fx_fade(id: u32) -> [f32; 2] {
    match id { pattern::FX_GLITTER => [0.45, 0.9], _ => FX_FADE }
}

// roadmap: the aurora's rays (user, session 3, Friday night: "a perlin noise
// texture on the aura gradient with a 1x::20y stretch to enhance the feathered
// look"). Value noise in the curtain's own frame (uv: along it, up it; the
// sky passes uv already stretched, RAY_ALONG per degree along and RAY_UP, a
// twentieth of it, per degree up), two octaves, the finer at 2.3x. Where the
// noise is low the curtain thins toward clear: k is how far toward `alt` (the
// same colour at alpha 0), at most RAY_DEPTH, so between the rays the sky
// shows and nothing is ever brighter than the curtain was. (Session 3,
// Saturday: uv's y is now height above the curtain's own hem, and the
// thinning grows in over RAY_HEM degrees from a third of its depth, so the
// hem stays a bright continuous seam and the rays fray upward from it; a
// thinned hem read as a dark silhouette.) Returns (k, its average for rays
// too fine to draw).
pub const RAY_ALONG: f32 = 1.6;
pub const RAY_UP: f32 = RAY_ALONG / 20.0;
pub const RAY_DEPTH: f32 = 0.7;
/// Degrees above the hem over which the rays' thinning grows in.
pub const RAY_HEM: f32 = 6.0;
/// A ray fades to the average only once it's under about a pixel (as frost).
pub const RAY_FADE: [f32; 2] = [0.7, 1.4];
pub fn rays(uv: [f32; 2]) -> (f32, f32) {
    let n = 0.65 * vnoise(uv[0], uv[1]) + 0.35 * vnoise(uv[0] * 2.3 + 7.1, uv[1] * 2.3 + 3.7);
    let lit = smoothstep(0.30, 0.70, n);
    let depth = RAY_DEPTH * (0.3 + 0.7 * smoothstep(0.0, RAY_HEM * RAY_UP, uv[1]));
    (depth * (1.0 - lit), depth * 0.5)
}

// roadmap: the lighten span (session 3, Saturday: crossing curtains drawn as
// ordinary see-through layers blotted out the rays behind them: light must
// never darken light). The sky marks which stretch of the frame's indices is
// aurora; the renderer (gpu, or the mirror) takes the mark when it draws that
// frame and draws that stretch with a lighten (max) blend: each channel the
// brighter of the curtain (its colour x its alpha) and what's behind, so
// curtains never darken and never pass the cap. One mark per thread, taken
// once; a mark that doesn't fit the frame (out of range, not whole
// triangles) is ignored and the frame draws as before. Sound because a frame
// is only ever appended to after the sky draws.
thread_local! { static LIGHTEN: std::cell::Cell<Option<(u32, u32)>> = const { std::cell::Cell::new(None) }; }
/// Mark indices lo..hi of the frame being drawn as aurora (drawn with the lighten blend).
pub fn mark_lighten(lo: u32, hi: u32) { LIGHTEN.with(|c| c.set(Some((lo, hi)))); }
/// Take the frame's lighten mark, if it fits a frame of `n` indices.
pub fn take_lighten(n: u32) -> Option<(u32, u32)> {
    LIGHTEN.with(|c| c.take()).filter(|&(lo, hi)| lo < hi && hi <= n && lo % 3 == 0 && hi % 3 == 0)
}

pub fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
pub fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] { [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)] }
pub fn lerp4(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] { [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t), lerp(a[3], b[3], t)] }

/// Turns each lyon stroke vertex into a coloured GPU vertex. Attributes:
/// [width multiplier, r, g, b, a] (lyon has already applied the width).
pub struct StrokeCtor { pub aspect: f32 }
impl StrokeVertexConstructor<GpuVertex> for StrokeCtor {
    fn new_vertex(&mut self, mut v: StrokeVertex) -> GpuVertex {
        let p = v.position();
        let a = v.interpolated_attributes();
        GpuVertex::flat([p.x / self.aspect, p.y], [a[1], a[2], a[3], a[4]])
    }
}

/// A tapered strip along a polyline: two vertices a point, two triangles a segment.
pub fn ribbon(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, pts: &[Vec2], w0: f32, w1: f32, color: [f32; 4]) {
    ribbon_shaded(geo, aspect, pts, w0, w1, color, color);
}

/// A ribbon whose colour runs from c0 at its first point to c1 at its last.
pub fn ribbon_shaded(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, pts: &[Vec2], w0: f32, w1: f32, c0: [f32; 4], c1: [f32; 4]) {
    let n = pts.len();
    if n < 2 { return; }
    let base = geo.vertices.len() as u32;
    for i in 0..n {
        let f = i as f32 / (n - 1) as f32;
        let t = pts[(i + 1).min(n - 1)].sub(pts[i.saturating_sub(1)]).norm();
        let off = t.perp().scale(0.5 * lerp(w0, w1, f));
        let color = lerp4(c0, c1, f);
        for q in [pts[i].add(off), pts[i].sub(off)] { geo.vertices.push(GpuVertex::flat([q.x / aspect, q.y], color)); }
    }
    for i in 0..(n - 1) as u32 {
        let a = base + 2 * i;
        geo.indices.extend_from_slice(&[a, a + 1, a + 2, a + 1, a + 3, a + 2]);
    }
}

// roadmap: remember how full the buffer is, run one shape's tessellation, and
// if lyon refuses it roll the buffer back to exactly that length (lyon may have
// written part of the shape before failing): one shape skipped, never a panic.
pub fn tess_or_skip<V, E>(buf: &mut VertexBuffers<V, u32>, run: impl FnOnce(&mut VertexBuffers<V, u32>) -> Result<(), E>) -> bool {
    let (nv, ni) = (buf.vertices.len(), buf.indices.len());
    if run(buf).is_ok() { return true; }
    buf.vertices.truncate(nv);
    buf.indices.truncate(ni);
    false
}

// roadmap: lyon's path builder debug_asserts every point is finite, so one NaN
// panics a debug build before tess_or_skip can refuse it. The sieve stands in
// front of the builder with the same calls; any non-finite point or attribute
// spoils the path, nothing more reaches lyon, and build() returns None: that
// stroke is skipped for that frame. Every path we build holds a single subpath.
pub struct Sieve {
    b: lyon::path::BuilderWithAttributes,
    open: bool,
    any: bool,
    spoiled: bool,
}

impl Sieve {
    pub fn new(num_attributes: usize) -> Sieve {
        Sieve { b: Path::builder_with_attributes(num_attributes), open: false, any: false, spoiled: false }
    }
    fn fine(p: lyon::math::Point, attrs: &[f32]) -> bool {
        p.x.is_finite() && p.y.is_finite() && attrs.iter().all(|a| a.is_finite())
    }
    pub fn begin(&mut self, p: lyon::math::Point, attrs: &[f32]) {
        if self.spoiled || self.open { return; }
        if !Self::fine(p, attrs) { self.spoiled = true; return; }
        self.b.begin(p, attrs);
        self.open = true;
        self.any = true;
    }
    pub fn line_to(&mut self, p: lyon::math::Point, attrs: &[f32]) {
        if self.spoiled || !self.open { return; }
        if !Self::fine(p, attrs) { self.spoiled = true; return; }
        self.b.line_to(p, attrs);
    }
    pub fn end(&mut self, close: bool) {
        if self.open && !self.spoiled { self.b.end(close); }
        self.open = false;
    }
    /// The path, or None if it was spoiled or empty (skip this stroke).
    pub fn build(mut self) -> Option<Path> {
        if self.spoiled || !self.any { return None; }
        if self.open { self.b.end(false); }
        Some(self.b.build())
    }
}

// roadmap: keep only what's above a line: every triangle drawn since index
// `i0` is clipped to y >= `floor` (clip space), as a fox's front half is
// below the snow it dove into. Each triangle is cut against the line
// (Sutherland-Hodgman on three corners: what's above stays, a corner below
// is replaced where its edges cross the line, so a triangle becomes nothing,
// itself, or a fan of up to four corners). New corners take their colours,
// pattern coordinates and print ink in proportion along the edge; their
// pattern code, effect and tag from the corner above (constant over a fill).
// The old triangles' indices are dropped; their vertices stay, unreferenced.
pub fn clip_below(geo: &mut VertexBuffers<GpuVertex, u32>, i0: usize, floor: f32) {
    let tris: Vec<[GpuVertex; 3]> = geo.indices[i0..].chunks_exact(3).map(|t| std::array::from_fn(|j| geo.vertices[t[j] as usize])).collect();
    geo.indices.truncate(i0);
    let cut = |a: &GpuVertex, b: &GpuVertex| {
        let t = (floor - a.pos[1]) / (b.pos[1] - a.pos[1]);
        let mix = |x: f32, y: f32| x + (y - x) * t;
        let ua = std::array::from_fn::<f32, 4, _>(|i| ((a.alt >> (8 * i)) & 255) as f32 / 255.0);
        let ub = std::array::from_fn::<f32, 4, _>(|i| ((b.alt >> (8 * i)) & 255) as f32 / 255.0);
        GpuVertex {
            pos: [mix(a.pos[0], b.pos[0]), floor],
            color: std::array::from_fn(|i| mix(a.color[i], b.color[i])),
            alt: pack_rgba8(std::array::from_fn(|i| mix(ua[i], ub[i]))),
            uv: [mix(a.uv[0], b.uv[0]), mix(a.uv[1], b.uv[1])],
            pattern: a.pattern,
            fx: a.fx,
        }
    };
    for t in tris {
        let mut out: Vec<GpuVertex> = Vec::with_capacity(4);
        for j in 0..3 {
            let (a, b) = (&t[j], &t[(j + 1) % 3]);
            let (ina, inb) = (a.pos[1] >= floor, b.pos[1] >= floor);
            if ina { out.push(*a); }
            if ina != inb { let mut v = cut(a, b); let keep = if ina { a } else { b }; v.pattern = keep.pattern; v.fx = keep.fx; out.push(v); }
        }
        if out.len() < 3 { continue; }
        let n = geo.vertices.len() as u32;
        geo.vertices.extend_from_slice(&out);
        for k in 1..out.len() as u32 - 1 { geo.indices.extend_from_slice(&[n, n + k, n + k + 1]); }
    }
}

#[cfg(test)]
mod tests {
    // roadmap: each effect's stated far average (what a part too small to
    // show its pattern fades to) against its pattern's real average, sampled
    // across a wide stretch of its lattice: they must agree to within 0.02,
    // or a far actor brightens or dims as it fades.
    #[test]
    fn fx_means_are_measured() {
        // (the moving ones sampled over place on screen and time too; the lattice spans negative uv as parts do)
        type Fx = fn([f32; 2], [f32; 2], f32) -> (f32, f32);
        let fxs: [(&str, Fx); 7] = [
            ("frost", |u, _, _| fx_frost(u)), ("glitter", fx_glitter), ("flock", |u, _, _| fx_flock(u)), ("metal leaf", fx_leaf),
            ("ice", fx_ice), ("iridescent", fx_irid), ("hard candy", fx_candy),
        ];
        let mut off = vec![];
        for (name, f) in fxs {
            let (n, mut sum, mut said) = (600, 0.0f64, 0.0);
            for j in 0..n { for i in 0..n {
                let clip = [fr(i as f32 * 0.0137 + j as f32 * 0.0071) * 2.0 - 1.0, fr(j as f32 * 0.0113) * 2.0 - 1.0];
                let t = (i * 7 + j * 13) as f32 * 0.0371;
                let (k, m) = f([i as f32 * 0.37 - 111.13, j as f32 * 0.41 - 123.29], clip, t);
                sum += k as f64;
                said = m;
            } }
            let real = (sum / (n * n) as f64) as f32;
            eprintln!("{name}: measured {real:.3}, stated {said:.3}");
            if (real - said).abs() >= 0.02 { off.push(format!("{name}: the far average says {said}, the pattern averages {real:.3}")); }
        }
        assert!(off.is_empty(), "{off:?}");
    }

    #[test]
    fn the_bulb_dim_changes_nothing_and_bright_keeps_to_its_roles() {
        use super::{grade, role};
        let tag = |r: u32| r << role::SHIFT;
        let mut rng = crate::sim::Rng::new(3);
        for _ in 0..2000 {
            let c = [0.61 * rng.unit(), 0.61 * rng.unit(), 0.61 * rng.unit(), rng.unit()];
            let pat = rng.below(8) | tag(rng.below(5));
            assert_eq!(grade(c, pat, 0.0), c, "dim: as it is");
            assert_eq!(grade(c, pat & !role::MASK, 1.0), c, "untagged (the menus): as it is");
            assert_eq!(role::id(pat), pat & 7, "the role never reaches the pattern id");
            let g = grade(c, pat, 1.0);
            assert!(g.iter().take(3).all(|x| x.is_finite() && *x >= 0.0 && *x <= 1.0 + 1e-5) && g[3] == c[3], "{c:?} -> {g:?}");
        }
        let white = [0.61, 0.61, 0.61, 1.0];
        let night = [0.05, 0.06, 0.14, 1.0];
        assert!((grade(white, tag(role::SNOW), 1.0)[0] - 1.0).abs() < 1e-5, "snow: white");
        assert!(grade(white, tag(role::ACTOR), 1.0)[0] > 0.99, "actors: lit to full");
        let tux = [0.04, 0.04, 0.05, 1.0];
        assert!(grade(tux, tag(role::ACTOR), 1.0)[2] <= tux[2], "an actor's black stays black (a penguin's tuxedo)");
        assert!(grade([0.3, 0.3, 0.3, 1.0], tag(role::ACTOR), 1.0)[0] > 0.3, "its mid tones lifted");
        let tawny = [0.34, 0.22, 0.13, 1.0];
        let (a, d) = (grade(tawny, tag(role::ACTOR), 1.0), grade(tawny, tag(role::BEAST), 1.0));
        let chroma = |c: [f32; 4]| (c[0] - c[2]) / c[0];
        assert!(chroma(d) > chroma(a) + 0.1 && chroma(a) > chroma(tawny) - 1e-4, "an animal's brown fuller than an elf's cloth would be: {a:?} {d:?}");
        assert!(grade(night, tag(role::SKY), 1.0)[2] < 0.6 * night[2], "the night sky: darker");
        assert!(grade(white, tag(role::SKY), 1.0)[0] > 0.99, "a star: up");
        let (shadow, snow) = ([0.20, 0.22, 0.28, 1.0], [0.55, 0.57, 0.61, 1.0]);
        assert!(grade(shadow, tag(role::LAND), 1.0)[2] < shadow[2] && grade(snow, tag(role::LAND), 1.0)[2] > snow[2], "land: shadows sink, snow up a little");
        // the sky per channel: a lighten (max) blend graded after is graded before
        for _ in 0..500 {
            let (a, b) = ([0.61 * rng.unit(), 0.61 * rng.unit(), 0.61 * rng.unit(), 1.0], [0.61 * rng.unit(), 0.61 * rng.unit(), 0.61 * rng.unit(), 1.0]);
            let (ga, gb) = (grade(a, tag(role::SKY), 1.0), grade(b, tag(role::SKY), 1.0));
            let gm = grade([a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2]), 1.0], tag(role::SKY), 1.0);
            for k in 0..3 { assert!((gm[k] - ga[k].max(gb[k])).abs() < 1e-5); }
        }
    }

    use super::*;
    use lyon::math::point;
    use lyon::tessellation::{BuffersBuilder, StrokeOptions, StrokeTessellator};

    #[test]
    fn clipping_keeps_exactly_what_is_above_the_line() {
        let mut geo = VertexBuffers::new();
        let v = |x: f32, y: f32| GpuVertex::flat([x, y], [y, 0.5, 0.5, 1.0]);
        geo.vertices.extend([v(0.0, 0.0), v(1.0, 0.0), v(0.0, 1.0), v(5.0, -2.0), v(6.0, -2.0), v(5.0, -1.0)]);
        geo.indices.extend([0, 1, 2, 3, 4, 5]);
        clip_below(&mut geo, 0, 0.5);
        let area: f32 = geo.indices.chunks_exact(3).map(|t| {
            let [a, b, c] = [0, 1, 2].map(|j| geo.vertices[t[j] as usize].pos);
            for p in [a, b, c] { assert!(p[1] >= 0.5 - 1e-6, "nothing below the line"); }
            0.5 * ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs()
        }).sum();
        assert!((area - 0.125).abs() < 1e-5, "the corner above the line, a quarter of the triangle: {area}");
        let cut = geo.vertices.iter().find(|v| (v.pos[1] - 0.5).abs() < 1e-6).unwrap();
        assert!((cut.color[0] - 0.5).abs() < 1e-5, "a new corner's colour is taken along its edge");
    }

    #[test]
    fn the_vertex_is_forty_four_bytes_in_the_shader_s_order() {
        assert_eq!(std::mem::size_of::<GpuVertex>(), 44);
        let v = GpuVertex::flat([1.0, 2.0], [0.1, 0.2, 0.3, 0.4]);
        let base = &v as *const GpuVertex as usize;
        let at = |p: *const u8| p as usize - base;
        assert_eq!((at(v.color.as_ptr() as *const u8), at(&v.alt as *const u32 as *const u8), at(v.uv.as_ptr() as *const u8), at(&v.pattern as *const u32 as *const u8), at(&v.fx as *const u32 as *const u8)), (8, 24, 28, 36, 40));
        assert_eq!(v.fx, 0, "no effect unless asked");
        assert_eq!(v.pattern, pattern::FLAT);
    }

    #[test]
    fn colours_pack_red_lowest_and_clamp() {
        assert_eq!(pack_rgba8([1.0, 0.0, 0.0, 0.0]), 0x0000_00FF);
        assert_eq!(pack_rgba8([0.0, 0.0, 0.0, 1.0]), 0xFF00_0000);
        assert_eq!(pack_rgba8([2.0, -1.0, f32::NAN, 0.5]), 0x8000_00FF);
    }

    #[test]
    fn a_refused_shape_leaves_the_buffer_exactly_as_it_was() {
        let mut geo: VertexBuffers<GpuVertex, u32> = VertexBuffers::new();
        geo.vertices.push(GpuVertex::flat([0.0, 0.0], [1.0; 4]));
        geo.indices.extend_from_slice(&[0, 0, 0]);
        let ok = tess_or_skip(&mut geo, |g| {
            g.vertices.push(GpuVertex::flat([9.0, 9.0], [0.0; 4]));
            g.indices.extend_from_slice(&[1, 1]);
            Err("lyon said no")
        });
        assert!(!ok);
        assert_eq!((geo.vertices.len(), geo.indices.len()), (1, 3));
        assert!(tess_or_skip(&mut geo, |g| { g.indices.extend_from_slice(&[0, 0, 0]); Ok::<(), ()>(()) }));
        assert_eq!(geo.indices.len(), 6);
    }

    #[test]
    fn the_looks_keep_their_promises() {
        // (session 3) paper changes nothing; untagged and never-faced surfaces never shine, nor
        // anything without an anchor in uv (an animal plowing through pinned glitter breaks the
        // world); the land glitters and the cards leaf, bases within the paper's 0.61, only
        // glints to 0.85; strength 0 is paper
        let snow = [0.55, 0.58, 0.61, 1.0];
        let (mut worst, mut base_moved_land, mut base_moved_card) = (0.0f32, false, false);
        for f in [face::tilt(-2.0), face::tilt(0.0), face::tilt(1.3), face::LAND] {
            for (j, &(x, y)) in [(-0.9f32, 0.8f32), (0.0, 0.0), (0.7, -0.6), (0.3, 0.9)].iter().enumerate() {
                for t in [0.0f32, 13.7, 400.2] {
                    let pix = [(x + 1.0) * 640.0, (1.0 - y) * 360.0];
                    let pat = f << 24;
                    let uv = [1.37 + 0.31 * j as f32, 3.71 + 0.07 * t];
                    assert_eq!(shine(snow, pat, uv, [x, y], pix, [0.0, t, 1.78, 1.0]), snow, "paper changes nothing");
                    assert_eq!(shine(snow, pat, [0.0, 0.0], [x, y], pix, [1.0, t, 1.78, 1.0]), snow, "no anchor: no shine");
                    for none in [face::NONE, face::NEVER] {
                        assert_eq!(shine(snow, none << 24, uv, [x, y], pix, [1.0, t, 1.78, 1.0]), snow, "untagged and never: as they are");
                    }
                    assert_eq!(shine(snow, pat, uv, [x, y], pix, [1.0, t, 1.78, 0.0]), snow, "strength 0: paper");
                    let o = shine(snow, pat, uv, [x, y], pix, [1.0, t, 1.78, 1.0]);
                    worst = worst.max(o[0].max(o[1]).max(o[2]));
                    let moved = (0..3).any(|k| (o[k] - snow[k]).abs() > 0.01);
                    if f == face::LAND { base_moved_land |= moved } else { base_moved_card |= moved; assert!(!moved, "cards, baubles and things: paper (elves walk the sparkle plain)") }
                    assert!(o[3] == 1.0 && o.iter().all(|c| c.is_finite() && *c >= 0.0));
                }
            }
        }
        assert!(worst <= 0.85 + 1e-4, "never past 0.85 ({worst})");
        assert!(base_moved_land && !base_moved_card, "the land glitters, nothing else");
        // a bauble's gleam: now and then, briefly, at most once in a beat
        let lit = (0..2400).filter(|n| gleam_now(3.7, *n as f32 * 0.01) > 0.0).count();
        assert!(lit > 0 && lit <= (GLEAM * 100.0 * 4.0) as usize + 2, "a gleam or so in 24 s ({lit} hundredths lit)");
        // a face byte round trip, near enough; the land's and baubles' bytes aren't tilts
        for th in [-3.0f32, -1.0, 0.0, 0.5, 3.0] { let b = face::tilt(th); assert!((2..=253).contains(&b) && (face::angle(b) - th).abs() < 0.03, "{th}"); }
    }

    #[test]
    fn a_non_finite_path_is_skipped_not_panicked() {
        let ok = [0.0, 0.0, 0.0, 0.0, 0.01];
        for (x, y) in [(f32::NAN, 0.0), (1.0, f32::NAN), (f32::INFINITY, 0.0), (0.0, f32::NEG_INFINITY)] {
            for at_start in [true, false] {
                let mut b = Sieve::new(5);
                if at_start { b.begin(point(x, y), &ok); } else { b.begin(point(0.0, 0.0), &ok); }
                b.line_to(point(x, y), &ok);
                b.line_to(point(2.0, 2.0), &ok);
                b.end(false);
                assert!(b.build().is_none(), "({x}, {y}) should spoil the path");
            }
        }
        let mut b = Sieve::new(5);
        b.begin(point(0.0, 0.0), &ok);
        b.line_to(point(1.0, 1.0), &[f32::NAN, 0.0, 0.0, 0.0, 1.0]);
        b.end(false);
        assert!(b.build().is_none(), "a non-finite attribute spoils the path");
        let mut geo: VertexBuffers<GpuVertex, u32> = VertexBuffers::new();
        let mut b = Sieve::new(5);
        b.begin(point(0.0, 0.0), &[1.0, 0.0, 0.0, 0.0, 1.0]);
        b.line_to(point(1.0, 0.0), &[1.0, 0.0, 0.0, 0.0, 1.0]);
        b.end(false);
        let path = b.build().expect("a clean path builds");
        let mut o = StrokeOptions::default().with_line_width(0.1);
        o.variable_line_width = Some(0);
        assert!(tess_or_skip(&mut geo, |g| StrokeTessellator::new().tessellate_path(&path, &o, &mut BuffersBuilder::new(g, StrokeCtor { aspect: 1.0 }))));
        assert!(!geo.indices.is_empty() && geo.indices.iter().all(|&i| (i as usize) < geo.vertices.len()));
        assert!(Sieve::new(5).build().is_none(), "an empty path builds nothing");
    }
}

// roadmap: a frame's geometry is built in buffers kept from frame to frame
// (Gemini's review, 12-14: a fresh pair of Vecs every frame on every screen,
// grown from nothing by tens of thousands of vertices each time). A screen
// takes a pair (cleared, its room kept) and gives it back once rendered;
// a frame that bails early just leaves the pool a pair short.
thread_local! { static GEO_POOL: std::cell::RefCell<Vec<VertexBuffers<GpuVertex, u32>>> = const { std::cell::RefCell::new(Vec::new()) }; }

/// Empty geometry to build a frame in, with the room a frame before left.
pub fn take_geo() -> VertexBuffers<GpuVertex, u32> {
    GEO_POOL.with(|p| p.borrow_mut().pop()).map(|mut g| { g.vertices.clear(); g.indices.clear(); g }).unwrap_or_else(VertexBuffers::new)
}

/// A frame's geometry back to the pool, once rendered.
pub fn give_geo(geo: VertexBuffers<GpuVertex, u32>) {
    GEO_POOL.with(|p| { let mut p = p.borrow_mut(); if p.len() < 8 { p.push(geo); } });
}
