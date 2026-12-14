// light — the night's light on the land (user, session 3: "very key - lights
// on the landscape from the aura and moon"; "blue moon light or fire barrel
// warm white ambient light"; and "it stays night time and not especially
// bright").
//
// One pass over the finished vertices of the lit world (the land and all on
// it: not the sky, not the flames), in screen space, as the barrels' glow
// already works. Every colour was authored for a blue hour; this turns it:
//   moonlight: a cool shift (less red, more blue) and a lift, the more the
//     moon (its lit share, how high it stands, how little cloud is over it),
//     the land on the moon's side of the screen lifted most; a moonless night
//     sits a little darker than the authored colours;
//   the aurora: each curtain lays a faint wash of its own colour on the land
//     below it, falling off across the screen, strongest on what's pale
//     (snow takes it; dark coats hardly);
// then every channel is held to the house cap (0.61; a shine's gleam, 0.85:
// draw::face::cap). The barrels' warm white
// is added after, by barrel::glow.

use crate::draw::GpuVertex;
use crate::sky::Light;
use lyon::tessellation::VertexBuffers;

const MOONLESS: f32 = 0.86;      // a moonless night: the land this much of its authored brightness
const MOON_LIFT: f32 = 0.26;     // full moonlight, right under it, lifts the land by this much more
const MOON_BLUE: [f32; 3] = [-0.07, 0.01, 0.10]; // the shift moonlight gives (x its strength): cool
const AURORA_TINT: f32 = 2.4;    // how far the aurora's light turns the land toward its hue (x its strength there)
const AURORA_TINT_MAX: f32 = 0.68; // (the whitest things keep a hint of their white: snow-bears went candy at 0.8)
const AURORA_ADD: f32 = 0.55;    // and how much of its colour it adds (user: "light the landscape an unreasonable amount")
const CAP: f32 = 0.61;           // house rule: no channel above this
// the warm setting (user, session 3: "a tint thing too that makes it look less inhospitable"): the moon's
// chill mostly taken off, then a candlelit turn, a little more red and less blue, the darks lifted a touch.
// Still night; still under the cap.
const WARM_MOON_KEEP: f32 = 0.35;  // how much of the moon's cool shift is left
const WARM_TURN: [f32; 3] = [1.10, 1.03, 0.88]; // x each channel
const WARM_LIFT: [f32; 3] = [0.025, 0.012, 0.0]; // + each channel

// roadmap: one colour, lit, at screen (x, y). Moonlight: a lift strongest at
// the moon's x (half as much two screens' half-widths away) and a cool shift.
// Then each of the aurora's bright stretches (its light, hue and strength,
// at its x): over its half-width a smooth falloff, stronger the higher up the
// screen (the far slopes and mountainsides under the curtains take most) and
// the paler the colour (snow takes it, dark coats hardly); the colour is
// turned toward the stretch's hue (keeping its own lightness, so a slope goes
// pink or green rather than just brighter) and some of the hue added on top.
// Capped.
pub(crate) fn lit(c: [f32; 3], x: f32, y: f32, light: &Light, aspect: f32, cap: f32) -> [f32; 3] {
    let pale = ((c[0] + c[1] + c[2]) / 3.0 / 0.45).clamp(0.15, 1.0);
    let near_moon = 1.0 - 0.5 * ((x - light.moon_x).abs() / (2.0 * aspect)).min(1.0);
    let m = light.moon * near_moon;
    let lift = MOONLESS + MOON_LIFT * m;
    let mut out = [0.0f32; 3];
    let cool = 1.0 - (1.0 - WARM_MOON_KEEP) * light.warm;
    for ch in 0..3 { out[ch] = c[ch] * (lift + MOON_BLUE[ch] * m * cool); }
    let high = 0.45 + 0.9 * ((y + 0.2) / 0.85).clamp(0.0, 1.0);
    for (ax, half, col) in &light.aurora {
        let f = (1.0 - (x - ax).abs() / half.max(1e-3)).max(0.0);
        let f = f * f * (3.0 - 2.0 * f);
        let strength = col[0].max(col[1]).max(col[2]);
        if strength < 1e-4 || f <= 0.0 { continue; }
        let hue = [col[0] / strength, col[1] / strength, col[2] / strength];
        let w = f * high * pale * strength;
        let light_of = (out[0] + out[1] + out[2]) / 3.0;
        let turn = (AURORA_TINT * w).min(AURORA_TINT_MAX);
        for ch in 0..3 {
            let toward = light_of * hue[ch] * 1.5;
            out[ch] = out[ch] + (toward - out[ch]) * turn + hue[ch] * AURORA_ADD * w * 0.25;
        }
    }
    for ch in 0..3 { out[ch] = out[ch] * (1.0 + (WARM_TURN[ch] - 1.0) * light.warm) + WARM_LIFT[ch] * light.warm; }
    [out[0].clamp(0.0, cap), out[1].clamp(0.0, cap), out[2].clamp(0.0, cap)]
}

// roadmap: the light a woven cloth is lit by in the shader (12-14). A woven
// cloth's bands are composited in the shader, each lit there by this same
// `lit`, at the fragment's own place: so `apply` leaves a woven vertex's
// colours alone and marks it (pattern::CLOTH_LIT), and keeps the light it
// used as the frame's (per thread: the screen's draw and render are one
// thread's, as are a test's draw and mirror). The GPU takes it as a uniform
// (pack: head moon, moon_x, warm, stretches; then each stretch's x, half,
// and colour), the mirror as it is. At most AURORA_MAX stretches go up, the
// strongest; the CPU's own lighting uses all.
pub const AURORA_MAX: usize = 32;
pub const PACK: usize = 1 + 2 * AURORA_MAX;
thread_local! { static FRAME: std::cell::RefCell<(Light, f32)> = std::cell::RefCell::new((Light::default(), 1.0)); }

/// The light woven cloth was last lit by on this thread, and its aspect (the mirror's).
#[cfg_attr(not(test), allow(dead_code))]
pub fn frame() -> (Light, f32) { FRAME.with(|f| f.borrow().clone()) }

/// The frame's light packed for the shader (gpu.rs `SkyLight`).
pub fn frame_pack() -> [[f32; 4]; PACK] {
    FRAME.with(|f| {
        let (l, _) = &*f.borrow();
        let mut out = [[0.0f32; 4]; PACK];
        out[0] = [l.moon, l.moon_x, l.warm, l.aurora.len().min(AURORA_MAX) as f32];
        for (i, (x, half, col)) in l.aurora.iter().take(AURORA_MAX).enumerate() {
            out[1 + 2 * i] = [*x, *half, 0.0, 0.0];
            out[2 + 2 * i] = [col[0], col[1], col[2], 0.0];
        }
        out
    })
}

// roadmap: per lit vertex (not the flames in `skip`), its colour lit at its
// screen place; patterned cloth's second ink (in `alt`, rgba8) lit the same;
// a woven cloth's vertex marked instead (its bands are lit in the shader).
pub fn apply(geo: &mut VertexBuffers<GpuVertex, u32>, from: usize, light: &Light, aspect: f32, skip: &[std::ops::Range<usize>]) {
    let mut strongest = light.clone();
    strongest.aurora.sort_by(|a, b| b.2[0].max(b.2[1]).max(b.2[2]).total_cmp(&a.2[0].max(a.2[1]).max(a.2[2])));
    strongest.aurora.truncate(AURORA_MAX);
    FRAME.with(|f| *f.borrow_mut() = (strongest, aspect));
    for (k, v) in geo.vertices.iter_mut().enumerate().skip(from) {
        if skip.iter().any(|r| r.contains(&k)) { continue; }
        if crate::draw::role::id(v.pattern) == crate::draw::pattern::CLOTH { v.pattern |= crate::draw::pattern::CLOTH_LIT; continue; }
        let (x, y) = (v.pos[0] * aspect, v.pos[1]);
        let cap = crate::draw::face::cap(v.pattern >> 24).max(CAP); // a gleam may reach the shine's 0.85
        let o = lit([v.color[0], v.color[1], v.color[2]], x, y, light, aspect, cap);
        v.color[0] = o[0]; v.color[1] = o[1]; v.color[2] = o[2];
        if crate::draw::role::id(v.pattern) != 0 { // patterned (the top byte is the look's face)
            let a = v.alt.to_le_bytes();
            let o = lit([a[0] as f32 / 255.0, a[1] as f32 / 255.0, a[2] as f32 / 255.0], x, y, light, aspect, cap);
            v.alt = u32::from_le_bytes([(o[0] * 255.0).round() as u8, (o[1] * 255.0).round() as u8, (o[2] * 255.0).round() as u8, a[3]]);
        }
    }
}

#[cfg(test)]
mod tests {
    // roadmap: gpu.rs's lit_scene is this file's lit, written out again in
    // WGSL with its constants as numbers: each constant must appear there.
    #[test]
    fn the_shaders_light_is_this_light() {
        let src = crate::gpu::SHADER;
        let has = |what: &str, text: String| assert!(src.contains(&text), "lit_scene lacks {what} ({text})");
        has("MOONLESS and MOON_LIFT", format!("{MOONLESS} + {MOON_LIFT} * m"));
        has("MOON_BLUE", format!("vec3<f32>({:.2}, {:.2}, {:.2})", MOON_BLUE[0], MOON_BLUE[1], MOON_BLUE[2]));
        has("WARM_MOON_KEEP", format!("(1.0 - {WARM_MOON_KEEP})"));
        has("AURORA_TINT and _MAX", format!("min({AURORA_TINT} * w, {AURORA_TINT_MAX})"));
        has("AURORA_ADD", format!("hue * {AURORA_ADD} * w * 0.25"));
        has("WARM_TURN", format!("vec3<f32>({:.2}, {:.2}, {:.2})", WARM_TURN[0], WARM_TURN[1], WARM_TURN[2]));
        has("WARM_LIFT", format!("vec3<f32>({}, {}, {:.1})", WARM_LIFT[0], WARM_LIFT[1], WARM_LIFT[2]));
        has("CAP", format!("vec3<f32>({CAP})"));
        has("AURORA_MAX", format!("array<vec4<f32>, {}>", 2 * AURORA_MAX));
        has("AURORA_MAX", format!("min(u32(l.w), {AURORA_MAX}u)"));
    }

    use super::*;

    #[test]
    fn light_never_breaks_the_cap_and_a_moonless_night_is_darker() {
        let mut geo: VertexBuffers<GpuVertex, u32> = VertexBuffers::new();
        for k in 0..20 { let f = k as f32 / 19.0; geo.vertices.push(GpuVertex::flat([2.0 * f - 1.0, 0.0], [0.6 * f, 0.6 * f, 0.6, 1.0])); }
        let bright = Light { moon: 1.0, moon_x: 0.0, aurora: vec![(0.0, 1.0, [0.5, 0.5, 0.5])], warm: 0.0 };
        let mut b = VertexBuffers { vertices: geo.vertices.clone(), indices: Vec::new() };
        apply(&mut b, 0, &bright, 1.0, &[]);
        assert!(b.vertices.iter().all(|v| v.color.iter().take(3).all(|c| *c <= CAP + 1e-6)));
        let mut d = VertexBuffers { vertices: geo.vertices.clone(), indices: Vec::new() };
        apply(&mut d, 0, &Light::default(), 1.0, &[]);
        let mid = 10;
        assert!(d.vertices[mid].color[0] < geo.vertices[mid].color[0], "moonless: darker than authored");
        let moon_only = Light { moon: 1.0, moon_x: 0.0, aurora: Vec::new(), warm: 0.0 };
        let mut m = VertexBuffers { vertices: geo.vertices.clone(), indices: Vec::new() };
        apply(&mut m, 0, &moon_only, 1.0, &[]);
        assert!(m.vertices[mid].color[2] > d.vertices[mid].color[2], "moonlight lifts it, cool");
    }

    #[test]
    fn a_pink_stretch_turns_pale_snow_pink_and_a_green_one_green() {
        let snow = [0.42, 0.45, 0.52];
        let pink = Light { moon: 0.0, moon_x: 0.0, aurora: vec![(0.0, 1.0, [0.5, 0.1, 0.35])], warm: 0.0 };
        let green = Light { moon: 0.0, moon_x: 0.0, aurora: vec![(0.0, 1.0, [0.08, 0.5, 0.24])], warm: 0.0 };
        let p = lit(snow, 0.0, 0.5, &pink, 1.0, CAP);
        let g = lit(snow, 0.0, 0.5, &green, 1.0, CAP);
        assert!(p[0] > p[1] + 0.08, "pink: red over green {p:?}");
        assert!(g[1] > g[0] + 0.08 && g[1] > g[2], "green {g:?}");
    }

    #[test]
    fn warm_light_is_kinder_but_keeps_the_cap() {
        let mut cold = Light { moon: 1.0, moon_x: 0.0, aurora: Vec::new(), warm: 0.0 };
        let snow = [0.50, 0.55, 0.60];
        let a = lit(snow, 0.0, 0.0, &cold, 1.6, CAP);
        cold.warm = 1.0;
        let b = lit(snow, 0.0, 0.0, &cold, 1.6, CAP);
        assert!(b[0] - b[2] > a[0] - a[2] + 0.05, "warmer: redder against blue ({a:?} -> {b:?})");
        let hot = lit([0.61, 0.61, 0.61], 0.0, 0.0, &cold, 1.6, CAP);
        assert!(hot.iter().all(|c| *c <= CAP), "the cap holds");
    }

    #[test]
    fn a_gleam_takes_the_light_and_keeps_its_shine() {
        // (session 3) a gleam under a pink stretch and a full moon: pink-tinged, not pure white,
        // and brighter than any paper may be (up to the shine's 0.85); paper the same colour is held to 0.61
        use crate::draw::{face, GpuVertex};
        let light = Light { moon: 1.0, moon_x: 0.0, aurora: vec![(0.0, 1.0, [0.5, 0.1, 0.35])], warm: 0.0 };
        let white = [0.85, 0.85, 0.84, 1.0];
        let tri = |f: u32| {
            let mut g: VertexBuffers<GpuVertex, u32> = VertexBuffers::new();
            for p in [[0.0, 0.5], [0.01, 0.5], [0.0, 0.51]] { let mut v = GpuVertex::flat(p, white); v.pattern = f << 24; g.vertices.push(v); }
            apply(&mut g, 0, &light, 1.0, &[]);
            g.vertices[0].color
        };
        let gl = tri(face::GLEAM);
        let paper = tri(face::NEVER);
        assert!(gl[0] > gl[1] + 0.03, "the aurora's pink on it {gl:?}");
        assert!(gl.iter().take(3).any(|c| *c > CAP + 0.05) && gl.iter().take(3).all(|c| *c <= 0.85 + 1e-4), "past paper, within shine {gl:?}");
        assert!(paper.iter().take(3).all(|c| *c <= CAP + 1e-4), "paper held to 0.61 {paper:?}");
    }
}
