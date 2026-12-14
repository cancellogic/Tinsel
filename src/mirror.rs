// mirror — a software stand-in for the GPU, test builds only: triangles in,
// a PNG out. It lets a scene be looked at (and hashed) on a machine with no
// graphics adapter. Carried over from Pumpkin Patch's mirror harness and taught
// the fragment shader's patterns. It never ships: `mod mirror` is cfg(test).
//
// Render a picture:   MIRROR_SECS=20 cargo test --release mirror_snowfall -- --ignored
// Knobs (env): MIRROR_OUT (mirror.png), MIRROR_W / MIRROR_H (1280 x 720),
// MIRROR_SEED (7), MIRROR_SECS (20), MIRROR_SS (3: supersampling per side,
// the stand-in for MSAA), MIRROR_TEMP (0 polar, 1 normal, 2 warm), MIRROR_PULP (1: draw the keyboard over the scene; MIRROR_ARMED=1 with Tab armed),
// MIRROR_ZOOM (1: the stage's zoom ratio), MIRROR_PAN (1: the pan's speed ratio),
// MIRROR_STRINGS (0/1), MIRROR_FRAMES / MIRROR_FPS (a film), MIRROR_LOOK (0 paper, 1 glossy, 2 leaf) / MIRROR_LOOK_T (its clock).

use crate::draw::{pattern, GpuVertex, VertexBuffers};

pub fn env_f(k: &str, d: f32) -> f32 { std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d) }

// roadmap: the fragment shader's pattern step, mirrored. `px` is the pattern
// coordinate's change across one final pixel (the shader's fwidth); with it,
// edges soften over a pixel and a pattern finer than ~2 px a repeat eases to its
// average coverage. Must stay in step with gpu::SHADER's fs_main.
fn band(x: f32, w: f32, px: f32) -> f32 {
    let d = (x - x.floor() - 0.5).abs();
    1.0 - crate::draw::smoothstep(0.5 * w - px, 0.5 * w + px, d)
}
fn shade(color: [f32; 4], alt: u32, uv: [f32; 2], pat: u32, px: [f32; 2], clip: [f32; 2], t: f32) -> [f32; 4] {
    let id = crate::draw::role::id(pat);
    if id == pattern::FLAT { return color; }
    if id == pattern::CLOTH { // (gpu.rs's cloth, in step)
        let g = [0, 1, 2, 3].map(|i| ((alt >> (8 * i)) & 0xFF) as f32 / 255.0); // f(grey), the fade
        let row = crate::mill::read_row(((pat >> 8) & 0xFF) as usize);
        let grey = row.first().map_or(0.5, |r| r[1]).max(1e-3);
        let m = [0, 1, 2].map(|c| (g[c] - color[c]) / grey);
        let lit = (pat & pattern::CLOTH_LIT != 0).then(crate::light::frame);
        let f = lit.as_ref().map(|(l, aspect)| move |c: [f32; 3]| crate::light::lit(c, clip[0] * aspect, clip[1], l, *aspect, 0.61));
        return crate::mill::weave(&row, uv, [px[0].max(1e-5), px[1].max(1e-5)], [color[0], color[1], color[2]], m, g[3], f.as_ref().map(|f| f as &dyn Fn([f32; 3]) -> [f32; 3]));
    }
    let px = [px[0].max(1e-5), px[1].max(1e-5)];
    let mut w = ((pat >> 8) & 0xFF) as f32 / 255.0;
    if w <= 0.0 { w = 0.5; }
    let dir = (pat >> 16) & 0xFF;
    let e = px[0].max(px[1]);
    let fr = |x: f32| x - x.floor();
    let (k, mean) = match id {
        pattern::STRIPES => {
            if dir == pattern::GRID { (band(uv[0], w, px[0]).max(band(uv[1], w, px[1])), 1.0 - (1.0 - w) * (1.0 - w)) } else {
            let k = if dir == pattern::ACROSS_V { band(uv[1], w, px[1]) }
                else if dir == pattern::TWILL { band(uv[0] + uv[1], w, px[0] + px[1]) }
                else { band(uv[0], w, px[0]) };
            (k, w) }
        }
        pattern::GINGHAM => (0.5 * (band(uv[0], 0.5, px[0]) + band(uv[1], 0.5, px[1])), 0.5),
        pattern::DOTS => {
            let r = 0.28;
            let (fx, fy) = (fr(uv[0]) - 0.5, fr(uv[1]) - 0.5);
            (1.0 - crate::draw::smoothstep(r - e, r + e, (fx * fx + fy * fy).sqrt()), std::f32::consts::PI * r * r)
        }
        pattern::ZIGZAG => {
            let tri = (fr(uv[0]) - 0.5).abs() * 2.0;
            let d = (uv[1] - (0.25 + 0.5 * tri)).abs();
            let t = 0.25 * w;
            (1.0 - crate::draw::smoothstep(t - e, t + e, d), 2.0 * t)
        }
        pattern::DIAMONDS => {
            let q = (fr(uv[0]) - 0.5).abs() + (uv[1] - 0.5).abs();
            let r = 0.2 + 0.3 * w;
            (1.0 - crate::draw::smoothstep(r - e, r + e, q), 2.0 * r * r)
        }
        pattern::FROST => crate::draw::frost(uv, pat),
        pattern::RAYS => crate::draw::rays(uv),
        pattern::FX_FROST => crate::draw::fx_frost(uv),
        pattern::FX_GLITTER => crate::draw::fx_glitter(uv, clip, t),
        pattern::FX_FLOCK => crate::draw::fx_flock(uv),
        pattern::FX_LEAF => crate::draw::fx_leaf(uv, clip, t),
        pattern::FX_ICE => crate::draw::fx_ice(uv, clip, t),
        pattern::FX_IRID => crate::draw::fx_irid(uv, clip, t),
        pattern::FX_CANDY => crate::draw::fx_candy(uv, clip, t),
        _ => (0.0, 0.0),
    };
    let (lo, hi) = match id {
        pattern::FROST => (crate::draw::FROST_FADE[0], crate::draw::FROST_FADE[1]),
        pattern::RAYS => (crate::draw::RAY_FADE[0], crate::draw::RAY_FADE[1]),
        pattern::FX_FROST..=pattern::FX_CANDY => { let f = crate::draw::fx_fade(id); (f[0], f[1]) }
        _ => (0.25, 0.6),
    };
    let fine = crate::draw::smoothstep(lo, hi, e);
    let phase = crate::draw::irid_phase(uv, clip, t); // (before t names the mix)
    let t = k + (mean - k) * fine;
    let mut a = [0, 1, 2, 3].map(|i| ((alt >> (8 * i)) & 0xFF) as f32 / 255.0);
    if id == pattern::FX_IRID { // (gpu.rs's paint, in step: the film's tint up close, the plain ink far off)
        let f = crate::draw::film([a[0], a[1], a[2]], phase);
        for i in 0..3 { a[i] = f[i] + (a[i] - f[i]) * fine; }
    }
    [0, 1, 2, 3].map(|i| color[i] + (a[i] - color[i]) * t)
}

// roadmap: draw at ss x ss samples per pixel. Per triangle: its sample-space
// bounding box; per sample centre, barycentric weights from edge functions
// (either winding); colour, uv and alpha interpolated linearly, the flat
// attributes (alt, pattern) taken from the first vertex as WGSL's flat does;
// blended "over" in linear light. The uv gradient is constant across a
// triangle, so the shader's fwidth is computed once per triangle, in final
// pixels. Then each pixel is the mean of its samples (the MSAA resolve).
pub fn raster(g: &VertexBuffers<GpuVertex, u32>, w: usize, h: usize, ss: usize, clear: [f32; 3]) -> Vec<[f32; 3]> {
    let (sw, sh) = (w * ss, h * ss);
    // the look (draw::shine), as the GPU's uniform would have it: MIRROR_LOOK 0 paper, 1 glossy, 2 leaf; MIRROR_LOOK_T its clock
    let bright = env_f("MIRROR_BRIGHT", 0.0); // the bulb (draw::grade): 0 dim, 1 bright
    let look = [env_f("MIRROR_LOOK", 0.0), env_f("MIRROR_LOOK_T", 10.0), w as f32 / h as f32, env_f("MIRROR_LOOK_K", 1.0)];
    let mut img = vec![clear; sw * sh];
    let to_px = |p: [f32; 2]| ((p[0] + 1.0) * 0.5 * sw as f32, (1.0 - p[1]) * 0.5 * sh as f32);
    let (lo, hi) = crate::draw::take_lighten(g.indices.len() as u32).unwrap_or((0, 0)); // the aurora's stretch (as the GPU)
    for (ti, t) in g.indices.chunks(3).enumerate() {
        if t.len() < 3 { break; }
        let lighten = (ti as u32 * 3) >= lo && (ti as u32 * 3) < hi;
        let v = [g.vertices[t[0] as usize], g.vertices[t[1] as usize], g.vertices[t[2] as usize]];
        let p = v.map(|v| to_px(v.pos));
        let area = (p[1].0 - p[0].0) * (p[2].1 - p[0].1) - (p[2].0 - p[0].0) * (p[1].1 - p[0].1);
        if !area.is_finite() || area.abs() < 1e-12 { continue; }
        // uv gradient per sample, then per final pixel: |d/dx| + |d/dy| as fwidth
        let grad = |k: usize| {
            let (a, b, c) = (v[0].uv[k], v[1].uv[k], v[2].uv[k]);
            let dx = ((b - a) * (p[2].1 - p[0].1) - (c - a) * (p[1].1 - p[0].1)) / area;
            let dy = ((c - a) * (p[1].0 - p[0].0) - (b - a) * (p[2].0 - p[0].0)) / area;
            (dx.abs() + dy.abs()) * ss as f32
        };
        let px = [grad(0), grad(1)];
        let x0 = p.iter().map(|q| q.0).fold(f32::MAX, f32::min).floor().max(0.0) as i64;
        let x1 = p.iter().map(|q| q.0).fold(f32::MIN, f32::max).ceil().min(sw as f32 - 1.0) as i64;
        let y0 = p.iter().map(|q| q.1).fold(f32::MAX, f32::min).floor().max(0.0) as i64;
        let y1 = p.iter().map(|q| q.1).fold(f32::MIN, f32::max).ceil().min(sh as f32 - 1.0) as i64;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (qx, qy) = (x as f32 + 0.5, y as f32 + 0.5);
                let e = |a: (f32, f32), b: (f32, f32)| (b.0 - a.0) * (qy - a.1) - (qx - a.0) * (b.1 - a.1);
                let (w0, w1, w2) = (e(p[1], p[2]) / area, e(p[2], p[0]) / area, e(p[0], p[1]) / area);
                if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 { continue; }
                let mix = |a: f32, b: f32, c: f32| a * w0 + b * w1 + c * w2;
                let color = [0, 1, 2, 3].map(|k| mix(v[0].color[k], v[1].color[k], v[2].color[k]));
                let uv = [mix(v[0].uv[0], v[1].uv[0], v[2].uv[0]), mix(v[0].uv[1], v[1].uv[1], v[2].uv[1])];
                let clip = [qx / sw as f32 * 2.0 - 1.0, 1.0 - qy / sh as f32 * 2.0];
                let c = shade(color, v[0].alt, uv, v[0].pattern, px, clip, look[1]);
                let c = crate::draw::shine(c, v[0].pattern, uv, clip, [qx / ss as f32, qy / ss as f32], look);
                let a = c[3].clamp(0.0, 1.0);
                let dst = &mut img[y as usize * sw + x as usize];
                // the bulb (draw::grade): a lighten shape graded as it lands, its colour times its alpha (as gpu::fs_lighten)
                if lighten { let c = crate::draw::grade([c[0] * a, c[1] * a, c[2] * a, c[3]], v[0].pattern, bright); for k in 0..3 { dst[k] = dst[k].max(c[k]); } }
                else { let c = crate::draw::grade(c, v[0].pattern, bright); for k in 0..3 { dst[k] = dst[k] * (1.0 - a) + c[k] * a; } }
            }
        }
    }
    if ss == 1 { return img; }
    let n = (ss * ss) as f32;
    let mut out = vec![[0.0f32; 3]; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut s = [0.0f32; 3];
            for j in 0..ss { for i in 0..ss { let q = img[(y * ss + j) * sw + x * ss + i]; for k in 0..3 { s[k] += q[k]; } } }
            out[y * w + x] = s.map(|c| c / n);
        }
    }
    out
}

/// Linear light to an sRGB PNG (the surface is sRGB, so this is what the screen shows).
pub fn save_png(path: &str, img: &[[f32; 3]], w: usize, h: usize) -> std::io::Result<()> {
    let enc = |c: f32| { let c = c.clamp(0.0, 1.0); let s = if c <= 0.0031308 { 12.92 * c } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }; (s * 255.0 + 0.5) as u8 };
    let mut bytes = Vec::with_capacity(w * h * 3);
    for p in img { bytes.extend_from_slice(&[enc(p[0]), enc(p[1]), enc(p[2])]); }
    let f = std::fs::File::create(path)?;
    let mut e = png::Encoder::new(std::io::BufWriter::new(f), w as u32, h as u32);
    e.set_color(png::ColorType::Rgb);
    e.set_depth(png::BitDepth::Eight);
    e.write_header()?.write_image_data(&bytes)?;
    Ok(())
}

/// FNV-1a over every vertex's bits and every index: "did this change the picture?" without looking.
pub fn hash(g: &VertexBuffers<GpuVertex, u32>) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut eat = |x: u32| for b in x.to_le_bytes() { h ^= b as u64; h = h.wrapping_mul(0x100_0000_01b3); };
    eat(g.vertices.len() as u32);
    for v in &g.vertices {
        for f in v.pos.iter().chain(v.color.iter()).chain(v.uv.iter()) { eat(f.to_bits()); }
        eat(v.alt);
        eat(v.pattern);
    }
    for i in &g.indices { eat(*i); }
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::new_scene;

    /// A quad from (x0, y0) to (x1, y1) in clip space, its uv running 0..reps across.
    fn swatch(g: &mut VertexBuffers<GpuVertex, u32>, x0: f32, x1: f32, reps: f32, pat: u32) {
        let (ink, alt) = ([0.6, 0.1, 0.1, 1.0], [0.1, 0.5, 0.1, 1.0]);
        let b = g.vertices.len() as u32;
        for (x, y, u, v) in [(x0, -0.5, 0.0, 0.0), (x1, -0.5, reps, 0.0), (x1, 0.5, reps, reps), (x0, 0.5, 0.0, reps)] {
            g.vertices.push(GpuVertex::patterned([x, y], ink, alt, [u, v], pat));
        }
        g.indices.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
    }

    // coarse stripes show both inks cleanly; stripes far finer than a pixel
    // settle to their average instead of shimmering
    #[test]
    fn patterns_show_coarse_and_average_out_when_fine() {
        let (w, h) = (200, 40);
        let mut g = VertexBuffers::new();
        swatch(&mut g, -1.0, 0.0, 5.0, pattern::STRIPES);    // 20 px a stripe pair
        swatch(&mut g, 0.0, 1.0, 400.0, pattern::STRIPES);   // a quarter pixel a pair
        let img = raster(&g, w, h, 1, [0.0; 3]);
        let row: Vec<[f32; 3]> = (0..w).map(|x| img[(h / 2) * w + x]).collect();
        let reds = row[..100].iter().filter(|c| c[0] > 0.55).count();
        let greens = row[..100].iter().filter(|c| c[1] > 0.45).count();
        assert!(reds > 30 && greens > 30, "both inks show: {reds} red, {greens} green");
        for c in &row[110..190] {
            assert!((c[0] - 0.35).abs() < 0.03 && (c[1] - 0.30).abs() < 0.03, "fine stripes average: {c:?}");
        }
    }

    // the snowfall's picture, as numbers: drawing the same moment twice changes nothing
    #[test]
    fn the_same_moment_draws_the_same_picture() {
        let a = 16.0 / 9.0;
        let mut s = new_scene(a, 7);
        let mut now = 0.0;
        for _ in 0..300 { now += 1.0 / 30.0; s.update(now, 1.0 / 30.0); }
        let (mut g1, mut g2) = (VertexBuffers::new(), VertexBuffers::new());
        s.draw(now, a, &mut g1);
        s.draw(now, a, &mut g2);
        assert_eq!(hash(&g1), hash(&g2));
    }

    // roadmap: grow the scene at 30 fps for MIRROR_SECS, draw it (with the
    // keyboard over it if MIRROR_PULP=1), rasterise, save. Ignored by default:
    // it writes a file and takes a moment.
    #[test]
    #[ignore]
    fn mirror_snowfall() {
        let (w, h) = (env_f("MIRROR_W", 1280.0) as usize, env_f("MIRROR_H", 720.0) as usize);
        let ss = env_f("MIRROR_SS", 3.0).max(1.0) as usize;
        let a = w as f32 / h as f32;
        let mut s = new_scene(a, env_f("MIRROR_SEED", 7.0) as u64);
        // MIRROR_YARD=0..4: elves, penguins, reindeer, bears, aurora (YARDS_PLAN.md)
        s.set_yard([crate::scene::Yard::Elves, crate::scene::Yard::Penguins, crate::scene::Yard::Reindeer, crate::scene::Yard::Bears, crate::scene::Yard::Aurora][(env_f("MIRROR_YARD", 0.0) as usize).min(4)]);
        s.set_prefs(&crate::scene::Prefs { zoom: env_f("MIRROR_ZOOM", 1.0), strings: env_f("MIRROR_STRINGS", 0.0) > 0.5, pan: env_f("MIRROR_PAN", 1.0), crowd: env_f("MIRROR_CROWD", 6.0) as usize, shine: env_f("MIRROR_LOOK", 0.0) >= 0.5, temp: env_f("MIRROR_TEMP", 1.0) as u8, look_up: env_f("MIRROR_LOOK_UP", 1.0) >= 0.5, ..Default::default() });
        if let Ok(star) = std::env::var("MIRROR_STAR") { s.set_cast(&[crate::design::ElfDesign::roll(star.parse().unwrap_or(1), env_f("MIRROR_VARIETY", 1.5))]); }
        // MIRROR_PLAQUE=size: the planting sign with the starter picture, planted (MIRROR_PLAQUE_N: which planting)
        if env_f("MIRROR_PLAQUE", 0.0) > 0.0 {
            let path = std::env::temp_dir().join(format!("mirror_plaque_{}.png", std::process::id()));
            crate::pulp::plaque::write_starter(&path).unwrap();
            let mosaic = std::rc::Rc::new(crate::pulp::plaque::load(&path).unwrap());
            s.set_sign(Some(crate::pulp::plaque::Sign { mosaic, size: env_f("MIRROR_PLAQUE", 1.0), count: env_f("MIRROR_PLAQUE_N", 1.0) as u32, tilt: 0.05, fade: 1.0 }));
        }
        let (secs, mut now) = (env_f("MIRROR_SECS", 20.0), 0.0);
        while now < secs { now += 1.0 / 30.0; s.update(now, 1.0 / 30.0); }
        // a film: MIRROR_FRAMES pictures at MIRROR_FPS, numbered beside MIRROR_OUT
        let frames = env_f("MIRROR_FRAMES", 0.0) as usize;
        if frames > 0 {
            let dt = 1.0 / env_f("MIRROR_FPS", 15.0).max(1.0);
            let stem = std::env::var("MIRROR_OUT").unwrap_or_else(|_| "mirror.png".into());
            let stem = stem.trim_end_matches(".png").to_string();
            for k in 0..frames {
                let mut g = VertexBuffers::new();
                s.draw(now, a, &mut g);
                save_png(&format!("{stem}_{k:04}.png"), &raster(&g, w, h, ss, crate::gpu::CLEAR_RGB), w, h).unwrap();
                let end = now + dt;
                while now < end - 1e-6 { let step = (end - now).min(1.0 / 30.0); now += step; s.update(now, step); }
            }
            println!("mirror: {frames} frames from {secs} s at {stem}_NNNN.png");
            return;
        }
        let mut g = VertexBuffers::new();
        s.draw(now, a, &mut g);
        if env_f("MIRROR_PULP", 0.0) > 0.5 {
            let mut kb = crate::pulp::keybox::Keybox::new(a);
            kb.armed = env_f("MIRROR_ARMED", 0.0) > 0.5; // 1: as if Tab were just pressed
            kb.armed_at = 10.0 - env_f("MIRROR_ARMED_FOR", 0.3); // how long since Tab, for the brush's flick and drip
            let looks = { use crate::pulp::keybox::CastLook::*; [On, Benched, Blank, On, Blank, Blank, Blank, Blank, Blank, Benched] };
            let mut cast: Vec<Option<crate::design::ElfDesign>> = looks.iter().enumerate().map(|(k, l)| (*l != crate::pulp::keybox::CastLook::Blank).then(|| crate::design::ElfDesign::roll(31 + k as u64 * 7, 1.5))).collect();
            // MIRROR_JERSEY="star 7": the first regular's jersey, front then back
            if let (Ok(b), Some(Some(d))) = (std::env::var("MIRROR_JERSEY"), cast.get_mut(0)) { d.jersey = crate::emblem::from_old_back(&b); }
            // MIRROR_TURN=45: the first regular's coat a royal tartan turned that far (snapped to the loom's stops)
            if let (Ok(t), Some(Some(d))) = (std::env::var("MIRROR_TURN"), cast.get_mut(0)) {
                let mut sp = crate::fabric::royal().spec;
                sp.turn = t.parse().unwrap_or(0.0);
                d.outfit.coat = crate::fabric::Cloth::from_spec(sp);
            }
            // MIRROR_CROP=1: the first regular's hair cropped short (the jersey unhidden)
            if let (true, Some(Some(d))) = (env_f("MIRROR_CROP", 0.0) > 0.5, cast.get_mut(0)) { d.hair.back = crate::hair::Back::Crop; }
            // MIRROR_DESIGN=1: Tab, then 1, into the designer; MIRROR_PART=1..6 falls on into that panel;
            // MIRROR_FLY (0..1) stops part way through the last fall
            if env_f("MIRROR_DESIGN", 0.0) > 0.5 {
                use crate::pulp::keybox::Cap;
                let fall = crate::pulp::designer::FALL_TIME + 0.01;
                let fly = env_f("MIRROR_FLY", 1.0).clamp(0.0, 1.0) * crate::pulp::designer::FALL_TIME;
                let part = env_f("MIRROR_PART", 0.0) as u16;
                let mut st = crate::pulp::Settings::home();
                let t0 = 10.0 - fall - if part > 0 { fly } else { 0.0 } - 0.02;
                let t1 = if part > 0 { t0 } else { 10.0 - fly } - if env_f("MIRROR_DROP", 0.0) > 0.5 { 0.6 } else { 0.0 };
                kb.press(Cap::Tab, &mut st, t1 - 0.01);
                kb.press(Cap::Seed(0), &mut st, t1);
                if part > 0 { kb.press(Cap::Pick(crate::pulp::designer::Target::Part(crate::pulp::designer::PARTS[part as usize - 1]).code()), &mut st, 10.0 - fly); }
                // MIRROR_WALKTAB=1: the body screen's walk tab
                if env_f("MIRROR_WALKTAB", 0.0) > 0.5 { kb.designer.as_mut().unwrap().tailor_for_test().walk = true; }
                // MIRROR_DRAG=1: the hat held over the breeches; 2: the coat over the hat
                let drag = env_f("MIRROR_DRAG", 0.0) as u32;
                // MIRROR_BOOK=1: a swatch book with four kept fabrics (and MIRROR_DRAG=4 holds the first over the coat)
                if env_f("MIRROR_BOOK", 0.0) > 0.5 {
                    for (k, r) in ["cloth gingham red black", "band holly cream red", "cloth royal", "cloth dots navy snow"].iter().enumerate() {
                        kb.book[k] = crate::swatch::Swatch::from_recipe(r);
                    }
                }
                // MIRROR_LOOM=1: on a clothing screen, roll the dice twice and hold the scarf chip's elf... (the scarf in hand on woollies)
                if env_f("MIRROR_LOOM", 0.0) > 0.5 {
                    let b = kb.designer.as_mut().unwrap();
                    b.loom_for_test().fresh = crate::swatch::Swatch::from_recipe("cloth windowpane cream navy width=0.20");
                    // MIRROR_CHIP=k: the k-th piece of this screen in hand
                    let k = env_f("MIRROR_CHIP", 0.0) as usize;
                    if part > 0 { b.loom_for_test().choose_for_test(crate::pulp::designer::PARTS[part as usize - 1], k); }
                }
                if drag == 4 {
                    let d = cast[0].clone().unwrap();
                    let b = kb.designer.as_ref().unwrap();
                    let p1 = b.point_on(crate::fabric::Piece::Coat, &d, 10.0).unwrap();
                    let p0 = b.cell_centre_for_test(0, 10.0);
                    kb.grab(p0, 10.0, &cast);
                    kb.drag(p1, 10.0, &cast);
                } else if drag > 0 {
                    use crate::fabric::Piece;
                    let (from, to) = match drag { 1 => (Piece::Hat, Piece::Legs), 2 => (Piece::Coat, Piece::Hat), _ => (Piece::Mittens, Piece::Legs) };
                    let d = cast[0].clone().unwrap();
                    let b = kb.designer.as_ref().unwrap();
                    let (p0, p1) = (b.point_on(from, &d, 10.0).unwrap(), b.point_on(to, &d, 10.0).unwrap());
                    // MIRROR_DROP=1: and let go there a moment ago (a draft: the floppy lights)
                    let drop = env_f("MIRROR_DROP", 0.0) > 0.5;
                    let t = if drop { 9.9 } else { 10.0 };
                    kb.grab(p0, t, &cast);
                    kb.drag(p1, t, &cast);
                    if drop { kb.let_go(p1, t, &cast); }
                }
            }
            // MIRROR_SAVING=0..1: Enter pressed that share of the pencil's writing ago
            if let Ok(u) = std::env::var("MIRROR_SAVING") { kb.saving = Some(10.0 - u.parse::<f32>().unwrap_or(0.5) * crate::pulp::keybox::SAVE_SHOW); }
            // MIRROR_WET=1: two regulars with unsaved designer changes, a moment after a first Esc
            if env_f("MIRROR_WET", 0.0) > 0.5 {
                kb.drafts[0] = cast[0].clone();
                kb.drafts[3] = cast[3].clone();
                kb.press(crate::pulp::keybox::Cap::Esc, &mut crate::pulp::Settings::home(), 9.9);
            }
            // MIRROR_SWAP=0..1: P pressed that share of the swatches' swap ago (the look goes to shine)
            let mut st = crate::pulp::Settings::home();
            if let Ok(u) = std::env::var("MIRROR_SWAP") {
                kb.press(crate::pulp::keybox::Cap::P, &mut st, 10.0 - u.parse::<f32>().unwrap_or(0.5) * crate::pulp::glyphs::SWAP);
            }
            // MIRROR_TILT_PRESS=0..1: ] pressed that share of the camera's swing ago (sky to ahead)
            if let Ok(u) = std::env::var("MIRROR_TILT_PRESS") {
                kb.press(crate::pulp::keybox::Cap::Bracket(1), &mut st, 10.0 - u.parse::<f32>().unwrap_or(0.5) * crate::pulp::glyphs::TILT);
            }
            // MIRROR_TEMP_PRESS=0..1: [ pressed that share of the mercury's rise ago (normal to warm)
            if let Ok(u) = std::env::var("MIRROR_TEMP_PRESS") {
                kb.press(crate::pulp::keybox::Cap::Bracket(0), &mut st, 10.0 - u.parse::<f32>().unwrap_or(0.5) * crate::pulp::glyphs::RISE);
            }
            // MIRROR_BEAR_PRESS=0..1: ' pressed that share of the twinkle ago (the Great Bear on)
            if let Ok(u) = std::env::var("MIRROR_BEAR_PRESS") {
                kb.press(crate::pulp::keybox::Cap::Quote, &mut st, 10.0 - u.parse::<f32>().unwrap_or(0.5) * crate::pulp::glyphs::TWINKLE);
            }
            // MIRROR_PIP=0..1: ` pressed that share of the note's loom ago (Pip's note coming up)
            if let Ok(u) = std::env::var("MIRROR_PIP") {
                kb.press(crate::pulp::keybox::Cap::Pip, &mut st, 10.0 - u.parse::<f32>().unwrap_or(1.0) * crate::pulp::glyphs::LOOM);
            }
            // MIRROR_BULB_PRESS=0..1: = pressed that share of the flicker ago (the bulb bright)
            if let Ok(u) = std::env::var("MIRROR_BULB_PRESS") {
                kb.press(crate::pulp::keybox::Cap::Equal, &mut st, 10.0 - u.parse::<f32>().unwrap_or(0.5) * crate::pulp::glyphs::FLICK);
            }
            kb.draw(&mut g, &st, 10.0, crate::pulp::keybox::Live { load: 0.4, cast: looks, unsaved: kb.wet() }, &cast);
        }
        let img = raster(&g, w, h, ss, crate::gpu::CLEAR_RGB);
        let out = std::env::var("MIRROR_OUT").unwrap_or_else(|_| "mirror.png".into());
        save_png(&out, &img, w, h).unwrap();
        println!("mirror: {out} at {secs} s, {} triangles, hash {:016x}", g.indices.len() / 3, hash(&g));
    }

    // roadmap: the walk sheet. The named walks (gait::walks::SHEET) as ten
    // elves in one row, each painted its own colour, walking in place: facing
    // us for the first third (the frontal sashay), turned to three-quarter
    // for the middle third (the stride), facing us again at the end. Same
    // physics and walker as the runway; one camera; a film.
    #[test]
    #[ignore]
    fn mirror_walk_sheet() {
        use crate::gait::{elf_pose, walks, Walker};
        use crate::pantin::{show_yaw, ELF};
        use crate::puppet::{Paint, Puppet};
        use crate::scene::{horizon, Scene, Snowfall};
        use crate::camera::Camera;
        use crate::sim::Vec2;
        let (w, h) = (env_f("MIRROR_W", 960.0) as usize, env_f("MIRROR_H", 540.0) as usize);
        let ss = env_f("MIRROR_SS", 2.0).max(1.0) as usize;
        let a = w as f32 / h as f32;
        let inks: [[f32; 3]; 10] = [
            [0.50, 0.04, 0.04], [0.45, 0.05, 0.25], [0.05, 0.28, 0.08], [0.06, 0.12, 0.40], [0.22, 0.16, 0.10],
            [0.55, 0.32, 0.03], [0.18, 0.06, 0.32], [0.05, 0.25, 0.28], [0.40, 0.38, 0.33], [0.55, 0.16, 0.03],
        ];
        let mut cast: Vec<(Puppet, Walker, crate::gait::Gait)> = walks::SHEET.iter().enumerate().map(|(i, (_, g))| {
            let at = Vec2::new(-3.15 + 0.7 * i as f32, 4.5);
            let c = inks[i];
            let k = |m: f32| [c[0] * m, c[1] * m, c[2] * m];
            let paint = Paint {
                front: [k(0.85), k(1.0), [c[0] * 1.1 + 0.06, c[1] * 1.1 + 0.03, c[2] * 1.1 + 0.03], k(0.78), k(0.95), k(0.95), k(0.82), k(0.82), k(0.72)],
                back: [0.30, 0.21, 0.12], ink: [c[0] * 0.25, c[1] * 0.25, c[2] * 0.25], brass: [0.62, 0.43, 0.12],
            };
            let genome = crate::genome::Genome::home().with(crate::genome::EG::Damp, 0.35);
            (Puppet::new(&ELF, genome, paint, at), Walker::new(100 + i as u64), *g)
        }).collect();
        let mut snow = Snowfall::new(a, 9);
        let frames = env_f("MIRROR_FRAMES", 270.0) as usize;
        let fps = env_f("MIRROR_FPS", 15.0);
        let total = frames as f32 / fps;
        let stem = std::env::var("MIRROR_OUT").unwrap_or_else(|_| "walks.png".into()).trim_end_matches(".png").to_string();
        let mut now = 0.0f32;
        for k in 0..frames {
            let cam = Camera::new(env_f("MIRROR_ZOOM_SHARE", 0.28), horizon(now));
            let mut g = VertexBuffers::new();
            snow.draw(now, a, &mut g);
            let mut order: Vec<usize> = (0..cast.len()).collect();
            order.sort_by(|&x, &y| cast[y].0.at.y.total_cmp(&cast[x].0.at.y)); // far first: painter's order
            for &i in &order { cast[i].0.draw(&mut g, &cam, a); }
            save_png(&format!("{stem}_{k:04}.png"), &raster(&g, w, h, ss, crate::gpu::CLEAR_RGB), w, h).unwrap();
            let end = now + 1.0 / fps;
            while now < end - 1e-6 {
                let dt = (end - now).min(1.0 / 60.0);
                now += dt;
                snow.update(now, dt);
                let third = (now / total * 3.0).floor();
                let want = if third == 1.0 { std::f32::consts::FRAC_PI_2 } else { 0.0 };
                for (p, wk, gait) in cast.iter_mut() {
                    p.yaw += (want - p.yaw) * (1.0 - (-3.0 * dt).exp());
                    wk.advance(gait, 1.8 * gait.cadence, 1.0, dt);
                    let side = show_yaw(p.yaw, p.side).sin().abs();
                    let pose = elf_pose(wk.phase, gait, side, 1.0, 0.0, wk.jitter());
                    p.root = Vec2::new(pose.root_dx, pose.root_dy);
                    p.root_tilt = pose.root_tilt;
                    p.aims.copy_from_slice(&pose.aims);
                    p.twist = pose.twist;
                    p.step(dt, snow.weather().wind.x * 0.6);
                }
            }
        }
        println!("walk sheet: {frames} frames at {stem}_NNNN.png; order {:?}", walks::SHEET.iter().map(|w| w.0).collect::<Vec<_>>());
    }

    // roadmap: the face sheet. Fifteen elves in three rows (lifted on
    // invisible shelves), each holding one named expression, with a range of
    // skin tones and coat colours. Most look at us; the lovestruck one gazes at
    // its neighbour, the simper looks away. Each face is stepped two seconds so
    // it has settled (blinks aside). One still, or a short film (blinks, darts,
    // the talker talking).
    #[test]
    #[ignore]
    fn mirror_face_sheet() {
        use crate::camera::Camera;
        use crate::face::FaceGenes;
        use crate::feeling::{looks, Pad};
        use crate::pantin::ELF;
        use crate::puppet::{Face, Paint, Puppet};
        use crate::sim::Vec2;
        let (w, h) = (env_f("MIRROR_W", 1600.0) as usize, env_f("MIRROR_H", 900.0) as usize);
        let ss = env_f("MIRROR_SS", 2.0).max(1.0) as usize;
        let a = w as f32 / h as f32;
        let cast: [(&str, Pad, f32, f32, bool); 15] = [
            ("neutral", Pad::new(0.0, 0.0, 0.0), 0.0, 0.0, false),
            ("content", looks::CONTENT, 0.0, 0.0, false),
            ("delighted", looks::DELIGHTED, 0.0, 0.0, false),
            ("smug", looks::SMUG, 0.0, 0.0, false),
            ("surprised", Pad::new(0.1, 0.9, 0.0), 0.0, 0.0, false),
            ("frightened", looks::FRIGHTENED, 0.0, 0.0, false),
            ("furious", looks::FURIOUS, 0.0, 0.0, false),
            ("glare", Pad::new(-0.5, 0.1, 0.8), 0.0, 0.0, false),
            ("sulking", looks::SULKING, 0.0, 0.0, false),
            ("worried", Pad::new(-0.3, 0.3, -0.7), 0.0, 0.0, false),
            ("sleepy", Pad::new(0.2, -0.9, 0.0), 0.0, 0.0, false),
            ("simper", Pad::new(0.5, -0.2, -0.4), 0.9, 0.0, false),
            ("lovestruck", Pad::new(0.6, 0.7, 0.0), 1.0, 0.0, false),
            ("smooch", Pad::new(0.6, 0.2, 0.0), 1.0, 1.0, false),
            ("chatting", Pad::new(0.4, 0.3, 0.2), 0.0, 0.0, true),
        ];
        let skins: [[f32; 3]; 5] = [[0.60, 0.38, 0.26], [0.44, 0.25, 0.15], [0.27, 0.14, 0.08], [0.58, 0.44, 0.32], [0.36, 0.20, 0.11]];
        let coats: [[f32; 3]; 5] = [[0.50, 0.04, 0.04], [0.05, 0.28, 0.08], [0.06, 0.12, 0.40], [0.45, 0.05, 0.25], [0.55, 0.32, 0.03]];
        let mut elves: Vec<Puppet> = cast.iter().enumerate().map(|(i, c)| {
            let (row, col) = (i / 5, i % 5);
            let coat = coats[(i * 3) % 5];
            let k = |m: f32| [coat[0] * m, coat[1] * m, coat[2] * m];
            let skin = skins[i % 5];
            let paint = Paint { front: [k(0.85), k(1.0), skin, k(0.78), k(0.95), k(0.95), k(0.82), k(0.82), k(0.72)],
                                back: [0.30, 0.21, 0.12], ink: [coat[0] * 0.25, coat[1] * 0.25, coat[2] * 0.25], brass: [0.62, 0.43, 0.12] };
            use crate::genome::{Genome, EG};
            let genome = Genome::home().with(EG::HatSize, 0.35 + 0.75 * ((i * 7) % 15) as f32 / 14.0)
                .with(EG::HeadSquare, ((i * 4) % 5) as f32 / 4.0).with(EG::Lumpy, 0.2 + 0.8 * ((i * 11) % 15) as f32 / 14.0);
            let mut p = Puppet::new(&ELF, genome, paint, Vec2::new(-2.4 + 1.2 * col as f32, 4.0));
            p.lift = 2.6 - 1.3 * row as f32;
            let genes = FaceGenes { eye_gap: 0.066 + 0.004 * (i % 4) as f32, eye_size: 0.9 + 0.05 * (i % 5) as f32, eye_tall: 1.05 + 0.1 * (i % 3) as f32,
                                    pupil: 0.9 + 0.1 * (i % 3) as f32, brow: 0.8 + 0.15 * (i % 4) as f32, mouth_w: 0.9 + 0.08 * (i % 4) as f32, nose: if i % 7 == 3 { 0.0 } else { 0.8 + 0.2 * (i % 3) as f32 } };
            let mut f = Face::new(genes, skin, 40 + i as u64);
            f.feeling = c.1; f.fond = c.2; f.near = c.3; f.state.talking = c.4;
            p.face = Some(f);
            p.cut_seed = 300 + i as u64;
            p
        }).collect();
        // the lovestruck elf (12) gazes at the smooch (13); the simper (11) wants to look at the lovestruck one
        let at13 = elves[13].eyes();
        let at12 = elves[12].eyes();
        if let Some(f) = elves[12].face.as_mut() { f.look_at = Some(at13); }
        if let Some(f) = elves[11].face.as_mut() { f.look_at = Some(at12); }
        let cam = Camera::level(2.05, 1.95);
        let frames = env_f("MIRROR_FRAMES", 1.0) as usize;
        let stem = std::env::var("MIRROR_OUT").unwrap_or_else(|_| "faces.png".into()).trim_end_matches(".png").to_string();
        for p in elves.iter_mut() { for _ in 0..120 { p.step(1.0 / 60.0, 0.0); } }
        for k in 0..frames {
            let mut g = VertexBuffers::new();
            for p in &elves { p.draw(&mut g, &cam, a); }
            let name = if frames == 1 { format!("{stem}.png") } else { format!("{stem}_{k:04}.png") };
            save_png(&name, &raster(&g, w, h, ss, crate::gpu::CLEAR_RGB), w, h).unwrap();
            for p in elves.iter_mut() { for _ in 0..4 { p.step(1.0 / 60.0, 0.0); } }
        }
        println!("face sheet: {} ({:?})", stem, cast.iter().map(|c| c.0).collect::<Vec<_>>());
    }

    // roadmap: the chat. Two elves face each other at three-quarter, on the
    // snow, eye to eye (each looks at the other's eyes). Feelings move by the
    // real appraisal and settling code; only the events are scripted:
    //   0 s   green (A) chatters away, cheerful; blue (B) listens, pleasant;
    //   6 s   coal: B is the victim, A the doer (A isn't very kind);
    //   12 s  B talks back, furious; A, frightened, can't hold its gaze;
    //   18 s  B storms off (turns, struts away); A watches it go.
    // Talkers gesture a little. A film at MIRROR_FPS for MIRROR_SECS.
    #[test]
    #[ignore]
    fn mirror_chat() {
        use crate::camera::Camera;
        use crate::face::FaceGenes;
        use crate::feeling::{appraise, settle, Event, Pad, Role, Temperament};
        use crate::gait::{elf_pose, walks, Walker};
        use crate::ground::Ground;
        use crate::pantin::{show_yaw, ELF};
        use crate::puppet::{Face, Paint, Puppet};
        use crate::scene::{horizon, Scene, Snowfall};
        use crate::sim::Vec2;
        let (w, h) = (env_f("MIRROR_W", 1280.0) as usize, env_f("MIRROR_H", 720.0) as usize);
        let ss = env_f("MIRROR_SS", 2.0).max(1.0) as usize;
        let a = w as f32 / h as f32;
        let fps = env_f("MIRROR_FPS", 15.0);
        let secs = env_f("MIRROR_SECS", 24.0);
        let stem = std::env::var("MIRROR_OUT").unwrap_or_else(|_| "chat.png".into()).trim_end_matches(".png").to_string();
        let elf = |coat: [f32; 3], skin: [f32; 3], x: f32, seed: u64, genes: FaceGenes| {
            let k = |m: f32| [coat[0] * m, coat[1] * m, coat[2] * m];
            let paint = Paint { front: [k(0.85), k(1.0), skin, k(0.78), k(0.95), k(0.95), k(0.82), k(0.82), k(0.72)],
                                back: [0.30, 0.21, 0.12], ink: [coat[0] * 0.25, coat[1] * 0.25, coat[2] * 0.25], brass: [0.62, 0.43, 0.12] };
            let mut p = Puppet::new(&ELF, crate::genome::Genome::home(), paint, Vec2::new(x, 3.2));
            p.face = Some(Face::new(genes, skin, seed));
            p.cut_seed = seed;
            p
        };
        let mut a_elf = elf([0.05, 0.28, 0.08], [0.44, 0.25, 0.15], -0.42, 7, FaceGenes { eye_size: 1.1, ..FaceGenes::TYPICAL });
        let mut b_elf = elf([0.06, 0.12, 0.40], [0.60, 0.38, 0.26], 0.42, 8, FaceGenes { brow: 1.3, mouth_w: 0.9, ..FaceGenes::TYPICAL });
        a_elf.yaw = 0.0; b_elf.yaw = 0.0; // they start facing us and turn to each other by themselves
        a_elf.attend = 1.0; b_elf.attend = 1.0;
        {
            use crate::hair::{Back, Front, Hair};
            let find = |f: Front, b: Back| { let mut k = 0u64; loop { let h = Hair::roll(k); if h.front == f && h.back == b { break h; } k += 1; } };
            a_elf.hair = Some(find(Front::Swoop, Back::Crop));
            b_elf.hair = Some(find(Front::SideLocks, Back::Braid));
            a_elf.outfit = Some(crate::fabric::Outfit::roll(1007));
            b_elf.outfit = Some(crate::fabric::Outfit::roll(1021));
        }
        let ta = Temperament { rest: Pad::new(0.4, 0.1, 0.2), swing: 1.0, settle: 40.0, kindly: -0.6 };
        let tb = Temperament { rest: Pad::new(0.3, -0.1, 0.0), swing: 1.2, settle: 60.0, kindly: 0.4 };
        let (mut fa, mut fb) = (ta.rest, tb.rest);
        let ground = Ground::stage(4, vec![]);
        let mut snow = Snowfall::new(a, 12);
        let (mut walker, mut leaving) = (Walker::new(5), false);
        let mut now = 0.0f32;
        let (mut coal, mut retort) = (false, false);
        let frames = (secs * fps) as usize;
        for k in 0..frames {
            let cam = Camera::new(env_f("MIRROR_ZOOM_SHARE", 0.30), horizon(now));
            let mut g = VertexBuffers::new();
            snow.draw_sky(now, &mut g);
            snow.draw_flakes(a, &mut g, 0.0, 0.45);
            let (zf, zn) = (a_elf.at.y.max(b_elf.at.y), a_elf.at.y.min(b_elf.at.y));
            ground.draw_range(&mut g, &cam, a, zf, f32::MAX);
            let (far, near) = if b_elf.at.y >= a_elf.at.y { (&b_elf, &a_elf) } else { (&a_elf, &b_elf) };
            far.draw(&mut g, &cam, a);
            ground.draw_range(&mut g, &cam, a, zn, zf);
            near.draw(&mut g, &cam, a);
            ground.draw_range(&mut g, &cam, a, f32::MIN, zn);
            snow.draw_flakes(a, &mut g, 0.45, 1.01);
            save_png(&format!("{stem}_{k:04}.png"), &raster(&g, w, h, ss, crate::gpu::CLEAR_RGB), w, h).unwrap();
            let end = now + 1.0 / fps;
            while now < end - 1e-6 {
                let dt = (end - now).min(1.0 / 60.0);
                now += dt;
                snow.update(now, dt);
                if !coal && now > 6.0 {
                    coal = true;
                    let lump = Event { bang: 0.5, good: -0.8 };
                    fb = appraise(fb, &tb, lump, Role::Victim);
                    fa = appraise(fa, &ta, lump, Role::Doer);
                }
                if !retort && now > 12.0 {
                    retort = true;
                    let telling_off = Event { bang: 0.7, good: -0.5 };
                    fb = Pad::new(fb.p, (fb.a + 0.6).min(1.0), (fb.d + 0.9).min(1.0));
                    fa = appraise(fa, &ta, telling_off, Role::Victim);
                }
                fa = settle(fa, &ta, dt);
                fb = settle(fb, &tb, dt);
                leaving |= now > 18.0;
                let (ea, eb) = (a_elf.eyes(), b_elf.eyes());
                let talk_a = now < 6.0 || (now > 7.0 && now < 9.5);
                let talk_b = now > 12.0 && now < 18.0;
                if let Some(f) = a_elf.face.as_mut() {
                    f.feeling = fa; f.state.talking = talk_a;
                    // a frightened elf can't hold the gaze it's being given
                    let flinch = now > 12.5 && now < 18.0;
                    f.look_at = if flinch { Some([ea[0] - 1.0, ea[1] - 0.6, ea[2] - 0.5]) } else { Some(eb) };
                    a_elf.attend = if flinch { 0.3 } else { 1.0 }; // a flinch is the eyes and a half-turn, not the whole back
                }
                if let Some(f) = b_elf.face.as_mut() { f.feeling = fb; f.state.talking = talk_b; f.look_at = Some(ea); }
                // gestures: a talker's arms wave a little
                for (p, talking, t0) in [(&mut a_elf, talk_a, 0.0f32), (&mut b_elf, talk_b, 1.3)] {
                    let wave = if talking { (now * 3.1 + t0).sin() } else { 0.0 };
                    p.aims[crate::pantin::ARM_L as usize] = -0.25 * wave.max(0.0) - 0.1;
                    p.aims[crate::pantin::ARM_R as usize] = 0.5 * (now * 2.3 + t0).sin().max(0.0) * talking as u8 as f32 + 0.1;
                }
                // B storms off: turn to leave, then strut away up the snow
                if leaving {
                    b_elf.attend = 0.0; // storming off: it stops attending; A keeps watching it go
                    let target = 2.8f32;
                    b_elf.yaw += (target - b_elf.yaw) * (1.0 - (-3.0 * dt).exp());
                    let gait = walks::STOMP.moody(fb);
                    walker.advance(&gait, 1.8 * gait.cadence, 1.0, dt);
                    let side = show_yaw(b_elf.yaw, b_elf.side).sin().abs();
                    let pose = elf_pose(walker.phase, &gait, side, 1.0, 0.0, walker.jitter());
                    b_elf.root = Vec2::new(pose.root_dx, pose.root_dy);
                    b_elf.root_tilt = pose.root_tilt;
                    b_elf.aims.copy_from_slice(&pose.aims);
                    if now > 18.8 { b_elf.at = b_elf.at.add(Vec2::new(0.25, 0.9).scale(0.55 * dt)); }
                }
                for p in [&mut a_elf, &mut b_elf] {
                    p.lift = ground.height(p.at.x, p.at.y);
                    p.step(dt, snow.weather().wind.x * 0.6);
                }
            }
        }
        println!("chat: {frames} frames at {stem}_NNNN.png");
    }

    // roadmap: the hair sheet. Six elves with rolled hairstyles (chosen so the
    // six cover every front and back kind between them), facing us on the top
    // row, the same six turned away below: each style's front and back.
    #[test]
    #[ignore]
    fn mirror_hair_sheet() {
        use crate::camera::Camera;
        use crate::face::FaceGenes;
        use crate::feeling::looks;
        use crate::genome::{Genome, EG};
        use crate::hair::{Back, Front, Hair};
        use crate::pantin::ELF;
        use crate::puppet::{Face, Paint, Puppet};
        use crate::sim::Vec2;
        let (w, h) = (env_f("MIRROR_W", 1600.0) as usize, env_f("MIRROR_H", 760.0) as usize);
        let a = w as f32 / h as f32;
        let wanted = [(Front::Bare, Back::Long), (Front::Swoop, Back::Braid), (Front::CurlyBangs, Back::Mop),
                      (Front::SideLocks, Back::Pigtails), (Front::Bare, Back::Braid), (Front::Bare, Back::Bald)];
        let hairs: Vec<Hair> = wanted.iter().map(|&(f, b)| {
            let mut seed = 0u64;
            loop { let hr = Hair::roll(seed); if hr.front == f && hr.back == b { break hr; } seed += 1; if seed > 200_000 { break Hair::roll(0); } }
        }).collect();
        let skins: [[f32; 3]; 6] = [[0.60, 0.38, 0.26], [0.44, 0.25, 0.15], [0.27, 0.14, 0.08], [0.58, 0.44, 0.32], [0.36, 0.20, 0.11], [0.52, 0.33, 0.22]];
        let coats: [[f32; 3]; 6] = [[0.50, 0.04, 0.04], [0.05, 0.28, 0.08], [0.06, 0.12, 0.40], [0.45, 0.05, 0.25], [0.55, 0.32, 0.03], [0.18, 0.06, 0.32]];
        let mut elves: Vec<Puppet> = Vec::new();
        for row in 0..2 {
            for (i, hr) in hairs.iter().enumerate() {
                let c = coats[i];
                let k = |m: f32| [c[0] * m, c[1] * m, c[2] * m];
                let paint = Paint { front: [k(0.85), k(1.0), skins[i], k(0.78), k(0.95), k(0.95), k(0.82), k(0.82), k(0.72)],
                                    back: [0.30, 0.21, 0.12], ink: [c[0] * 0.25, c[1] * 0.25, c[2] * 0.25], brass: [0.62, 0.43, 0.12] };
                let genome = Genome::home().with(EG::HatSize, 0.4 + 0.12 * i as f32).with(EG::HeadSquare, (i % 3) as f32 * 0.4);
                let mut p = Puppet::new(&ELF, genome, paint, Vec2::new(-2.75 + 1.1 * i as f32, 4.0));
                p.lift = if row == 0 { 1.45 } else { 0.0 };
                p.yaw = if row == 0 { 0.0 } else { std::f32::consts::PI };
                p.cut_seed = 500 + i as u64;
                let mut f = Face::new(FaceGenes::TYPICAL, skins[i], 60 + i as u64);
                f.feeling = if i % 2 == 0 { looks::CONTENT } else { looks::SMUG };
                p.face = Some(f);
                p.hair = Some(hr.clone());
                for _ in 0..90 { p.step(1.0 / 60.0, 0.2); }
                elves.push(p);
            }
        }
        let cam = Camera::level(2.35, 1.3);
        let out = std::env::var("MIRROR_OUT").unwrap_or_else(|_| "hair.png".into());
        let frames = env_f("MIRROR_FRAMES", 1.0) as usize;
        if frames <= 1 {
            let mut g = VertexBuffers::new();
            for p in &elves { p.draw(&mut g, &cam, a); }
            save_png(&out, &raster(&g, w, h, 2, crate::gpu::CLEAR_RGB), w, h).unwrap();
        } else {
            // a film: every elf turns slowly round on the spot, one full turn
            let stem = out.trim_end_matches(".png").to_string();
            let spin = std::f32::consts::TAU / frames as f32;
            for k in 0..frames {
                let mut g = VertexBuffers::new();
                let mut order: Vec<usize> = (0..elves.len()).collect();
                order.sort_by(|&x, &y| elves[y].at.y.total_cmp(&elves[x].at.y));
                for &i in &order { elves[i].draw(&mut g, &cam, a); }
                save_png(&format!("{stem}_{k:04}.png"), &raster(&g, w, h, 2, crate::gpu::CLEAR_RGB), w, h).unwrap();
                for p in elves.iter_mut() { for _ in 0..4 { p.yaw += spin / 4.0; p.step(1.0 / 60.0, 0.2); } }
            }
        }
        println!("hair sheet: {out} {:?}", hairs.iter().map(|h| (h.front, h.back)).collect::<Vec<_>>());
    }

    // roadmap: the fabric sheet. Eight elves, two rows of four, one per weave:
    // the four Christmas tartans, gingham, dots, stripes and plain, with the
    // four trims shared among them, candy-striped stockings on some; faces
    // and hair so they look like elves, not swatches.
    #[test]
    #[ignore]
    fn mirror_fabric_sheet() {
        use crate::camera::Camera;
        use crate::draw::pattern;
        use crate::fabric::*;
        use crate::face::FaceGenes;
        use crate::feeling::looks;
        use crate::genome::{Genome, EG};
        use crate::hair::Hair;
        use crate::pantin::ELF;
        use crate::puppet::{Face, Paint, Puppet};
        use crate::sim::Vec2;
        let (w, h) = (env_f("MIRROR_W", 1600.0) as usize, env_f("MIRROR_H", 1000.0) as usize);
        let a = w as f32 / h as f32;
        let mut coats = [royal(), watch(), holly_plaid(), candy_plaid(),
                     Cloth::gingham(CREAM, RED, 0.07), Cloth::dots(GREEN, SNOW, 0.06), Cloth::stripes(RED, CREAM, pattern::ACROSS_V, 0.3, 0.06), Cloth::plain(NAVY)];
        // MIRROR_NEW=1 (session 3): the newer cloths up top (windowpane, two tattersalls, buffalo), dotted stockings below
        let new = env_f("MIRROR_NEW", 0.0) > 0.5;
        if new {
            coats[0] = Cloth::from_spec(Spec::new(Weave::Windowpane, &[DEEP_RED, GOLD]));
            coats[1] = Cloth::from_spec(Spec::new(Weave::Tattersall, &[CREAM, RED, GREEN]));
            coats[2] = Cloth::from_spec(Spec::new(Weave::Tattersall, &[SNOW, NAVY, RED]));
            coats[3] = Cloth::from_spec(Spec { scale: 1.25, ..Spec::new(Weave::Gingham, &[RED, BLACK]) });
        }
        let motifs = [Motif::Holly, Motif::Zigzag, Motif::Diamonds, Motif::Ivy];
        let skins: [[f32; 3]; 4] = [[0.60, 0.38, 0.26], [0.44, 0.25, 0.15], [0.27, 0.14, 0.08], [0.58, 0.44, 0.32]];
        let mut elves = Vec::new();
        for (i, coat) in coats.iter().enumerate() {
            let (row, col) = (i / 4, i % 4);
            let skin = skins[(i * 3) % 4];
            let paint = Paint { front: [[0.3; 3], [0.3; 3], skin, [0.3; 3], [0.3; 3], [0.3; 3], [0.3; 3], [0.3; 3], [0.3; 3]],
                                back: [0.30, 0.21, 0.12], ink: [0.05, 0.03, 0.03], brass: [0.62, 0.43, 0.12] };
            let genome = Genome::home().with(EG::HatSize, 0.45 + 0.08 * i as f32).with(EG::HeadSquare, (i % 3) as f32 * 0.4);
            let mut p = Puppet::new(&ELF, genome, paint, Vec2::new(-1.8 + 1.2 * col as f32, 4.0));
            p.lift = if row == 0 { 1.5 } else { 0.0 };
            p.cut_seed = 700 + i as u64;
            let legs = if new && row == 1 { Cloth::dots(SNOW, [RED, GREEN, NAVY, DEEP_RED][i % 4], 0.05) } else if i % 3 == 0 { Cloth::stripes(SNOW, if i % 2 == 0 { RED } else { GREEN }, pattern::ACROSS_V, 0.5, 0.05) } else { Cloth::plain(BLACK) };
            let hat = Cloth::plain([RED, GREEN, DEEP_RED, NAVY][i % 4]);
            let trim = Some(Trim { motif: motifs[i % 4], ground: if i % 2 == 0 { CREAM } else { SNOW }, ink: [RED, GREEN, GOLD, NAVY][(i + 1) % 4], depth: 0.04 });
            p.outfit = Some(Outfit { coat: coat.clone(), legs, hat, coat_trim: trim, hat_trim: trim, colorblind: false });
            let mut f = Face::new(FaceGenes::TYPICAL, skin, 80 + i as u64);
            f.feeling = if i % 2 == 0 { looks::CONTENT } else { looks::DELIGHTED };
            p.face = Some(f);
            p.hair = Some(Hair::roll(900 + i as u64));
            for _ in 0..60 { p.step(1.0 / 60.0, 0.0); }
            elves.push(p);
        }
        // MIRROR_ROLLED=1: four rolled outfits instead, facing us above and turned away below
        if env_f("MIRROR_ROLLED", 0.0) > 0.5 {
            elves.truncate(8);
            for i in 0..8 {
                let o = Outfit::roll(1000 + (i % 4) as u64 * 7 + env_f("MIRROR_SEED", 0.0) as u64);
                let p = &mut elves[i];
                p.outfit = Some(o);
                p.hair = Some(Hair::roll(950 + (i % 4) as u64));
                p.at.x = -1.8 + 1.2 * (i % 4) as f32;
                p.lift = if i < 4 { 1.5 } else { 0.0 };
                p.yaw = if i < 4 { 0.0 } else { std::f32::consts::PI };
                for _ in 0..30 { p.step(1.0 / 60.0, 0.0); }
            }
            let names: Vec<String> = elves.iter().take(4).map(|p| { let o = p.outfit.as_ref().unwrap(); format!("{}{}", o.coat.name, if o.colorblind { " (colour-blind)" } else { "" }) }).collect();
            println!("rolled: {names:?}");
        }
        let cam = Camera::level(2.6, 1.3);
        let mut g = VertexBuffers::new();
        for p in &elves { p.draw(&mut g, &cam, a); }
        let out = std::env::var("MIRROR_OUT").unwrap_or_else(|_| "fabric.png".into());
        save_png(&out, &raster(&g, w, h, 3, crate::gpu::CLEAR_RGB), w, h).unwrap();
        println!("fabric sheet: {out}");
    }

    // roadmap: a line-up of fully rolled elves (genome, outfit, hair, face)
    // standing on one floor so heights compare: the top row at variety 1,
    // the bottom at variety 2.
    #[test]
    #[ignore]
    fn mirror_lineup() {
        use crate::camera::Camera;
        use crate::face::FaceGenes;
        use crate::fabric::Outfit;
        use crate::feeling::{looks, Pad};
        use crate::genome::Genome;
        use crate::hair::Hair;
        use crate::pantin::ELF;
        use crate::puppet::{Face, Paint, Puppet};
        use crate::sim::{Rng, Vec2};
        let (w, h) = (env_f("MIRROR_W", 1800.0) as usize, env_f("MIRROR_H", 900.0) as usize);
        let a = w as f32 / h as f32;
        let skins: [[f32; 3]; 6] = [[0.60, 0.38, 0.26], [0.44, 0.25, 0.15], [0.27, 0.14, 0.08], [0.58, 0.44, 0.32], [0.36, 0.20, 0.11], [0.52, 0.33, 0.22]];
        let moods = [looks::CONTENT, looks::DELIGHTED, looks::SMUG, Pad::new(0.0, 0.0, 0.0), looks::SULKING, Pad::new(0.3, 0.2, -0.3)];
        let mut elves = Vec::new();
        for row in 0..2 {
            let variety = if row == 0 { 1.0 } else { 2.0 };
            for i in 0..8 {
                let seed = 2000 + i as u64 * 13 + env_f("MIRROR_SEED", 0.0) as u64;
                let skin = skins[(seed % 6) as usize];
                let paint = Paint { front: [[0.3; 3], [0.3; 3], skin, [0.3; 3], [0.3; 3], [0.3; 3], [0.3; 3], [0.3; 3], [0.3; 3]],
                                    back: [0.30, 0.21, 0.12], ink: [0.05, 0.03, 0.03], brass: [0.62, 0.43, 0.12] };
                let mut p = Puppet::new(&ELF, Genome::roll_spread(seed, variety), paint, Vec2::new(-3.15 + 0.9 * i as f32, 4.0));
                p.lift = if row == 0 { 1.75 } else { 0.0 };
                p.cut_seed = seed;
                p.outfit = Some(Outfit::roll(seed));
                p.hair = Some(Hair::roll(seed));
                let mut r = Rng::new(seed);
                let fg = FaceGenes { eye_gap: 0.064 + 0.012 * r.unit(), eye_size: 0.85 + 0.3 * r.unit(), eye_tall: 1.0 + 0.35 * r.unit(),
                                     pupil: 0.85 + 0.3 * r.unit(), brow: 0.8 + 0.5 * r.unit(), mouth_w: 0.85 + 0.3 * r.unit(), nose: if r.unit() < 0.15 { 0.0 } else { 0.7 + 0.6 * r.unit() } };
                let mut f = Face::new(fg, skin, seed);
                f.feeling = moods[(seed % 6) as usize];
                p.face = Some(f);
                for _ in 0..60 { p.step(1.0 / 60.0, 0.0); }
                elves.push(p);
            }
        }
        let cam = Camera::level(2.1, 1.55);
        let mut g = VertexBuffers::new();
        for p in &elves { p.draw(&mut g, &cam, a); }
        let out = std::env::var("MIRROR_OUT").unwrap_or_else(|_| "lineup.png".into());
        save_png(&out, &raster(&g, w, h, 2, crate::gpu::CLEAR_RGB), w, h).unwrap();
        println!("lineup: {out}");
    }

    // hats on angled elves: the floppy tip should sit on the hat's top, whatever the turn
    #[test]
    #[ignore]
    fn mirror_hat_turns() {
        use crate::camera::Camera;
        use crate::fabric::Outfit;
        use crate::genome::Genome;
        use crate::hair::Hair;
        use crate::pantin::ELF;
        use crate::puppet::{Paint, Puppet};
        use crate::sim::Vec2;
        let (w, h) = (1800usize, 900usize);
        let a = w as f32 / h as f32;
        let mut g = VertexBuffers::new();
        let yaws = [0.0f32, 0.4, 0.8, 1.2, 1.57, 2.0, 2.6, 3.1, -0.6];
        // top row: hats on; bottom row: the same elves with their hats taken (hair in the
        // hat's shape, or bald), then a few more bald-backed elves to show both outcomes
        for (n, (i, yaw)) in yaws.iter().enumerate().chain(yaws.iter().enumerate()).enumerate() {
            let hatless = n >= yaws.len();
            let seed = 3100 + i as u64 * 7 + if hatless && i >= 6 { 1000 + 3 * i as u64 } else { 0 };
            let paint = Paint { front: [[0.3; 3], [0.3; 3], [0.55, 0.38, 0.27], [0.3; 3], [0.3; 3], [0.3; 3], [0.3; 3], [0.3; 3], [0.3; 3]],
                                back: [0.30, 0.21, 0.12], ink: [0.05, 0.03, 0.03], brass: [0.62, 0.43, 0.12] };
            let mut p = Puppet::new(&ELF, Genome::roll_spread(seed, 1.0), paint, Vec2::new(-4.4 + 1.1 * i as f32, 4.6));
            p.lift = if hatless { -0.3 } else { 1.55 };
            p.cut_seed = seed;
            p.outfit = Some(Outfit::roll(seed));
            p.hair = Some(Hair::roll(seed));
            if hatless {
                if i >= 6 { if let Some(hh) = p.hair.as_mut() { hh.back = crate::hair::Back::Bald; } }
                p.worn = crate::wear::Worn::body(crate::wear::plans::ELF);
                // three of them got a baseball cap out of a box (elf sim hell)
                if i == 1 || i == 3 || i == 5 {
                    let c = match i { 1 => crate::fabric::Cloth::plain(crate::fabric::NAVY), 3 => crate::fabric::candy_plaid(), _ => crate::fabric::Cloth::plain(crate::fabric::RED) };
                    let _ = p.worn.put_on(crate::wear::Garment { kind: crate::wear::Kind::Cap, cloth: c, length: 0.0, owner: crate::wear::Owner(1) });
                }
            }
            p.yaw = *yaw;
            for _ in 0..90 { p.step(1.0 / 60.0, 0.0); }
            p.draw(&mut g, &Camera::level(2.1, 1.0), a);
        }
        let out = std::env::var("MIRROR_OUT").unwrap_or_else(|_| "/home/claude/out/hat_turns.png".into());
        save_png(&out, &raster(&g, w, h, 2, crate::gpu::CLEAR_RGB), w, h).unwrap();
    }

    // the cast, end to end: ten elves rolled into files, read back, drawn in key order
    #[test]
    #[ignore]
    fn mirror_cast() {
        use crate::cast::{file_name, Cast, SLOTS};
        use crate::sim::Vec2;
        let (w, h) = (env_f("MIRROR_W", 2000.0) as usize, env_f("MIRROR_H", 700.0) as usize);
        let a = w as f32 / h as f32;
        let dir = std::path::PathBuf::from(std::env::var("MIRROR_CAST").unwrap_or_else(|_| "/tmp/tinsel_cast".into()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut c = Cast::load(Some(dir.clone()), 1.0);
        let base = env_f("MIRROR_SEED", 0.0) as u64;
        for i in 0..SLOTS { c.press(i, 5000 + base + i as u64 * 101, env_f("MIRROR_VARIETY", 1.5)); }
        c.press(4, 0, 1.0); // bench one: drawn faded
        let c = Cast::load(Some(dir.clone()), 1.0);
        let mut g = VertexBuffers::new();
        for (i, d) in c.slots.iter().enumerate() {
            let d = d.as_ref().unwrap();
            let mut p = d.puppet(Vec2::new(-4.05 + 0.9 * i as f32, 4.0));
            p.yaw = 0.25 * (i as f32 * 1.7).sin();
            if !d.on { p.fade = 0.35; }
            for _ in 0..60 { p.step(1.0 / 60.0, 0.0); }
            p.draw(&mut g, &crate::camera::Camera::level(2.1, 1.0), a);
            println!("{} {:<24} on={} height {:.2} girth {:.2}", file_name(i), d.name, d.on, d.genome.get(crate::genome::EG::Height), d.genome.get(crate::genome::EG::Girth));
        }
        let out = std::env::var("MIRROR_OUT").unwrap_or_else(|_| "cast.png".into());
        save_png(&out, &raster(&g, w, h, 2, crate::gpu::CLEAR_RGB), w, h).unwrap();
        println!("cast: {out}");
    }

    // scarves and mittens: dressed elves facing, turned, from behind, one
    // mitten stolen, stripped bare; in a breeze. MIRROR_FRAMES > 1: a film
    // where they turn slowly while the breeze gusts.
    #[test]
    #[ignore]
    fn mirror_wear_sheet() {
        use crate::design::ElfDesign;
        use crate::sim::Vec2;
        use crate::wear::Place;
        let (w, h) = (env_f("MIRROR_W", 1800.0) as usize, env_f("MIRROR_H", 700.0) as usize);
        let a = w as f32 / h as f32;
        let frames = env_f("MIRROR_FRAMES", 1.0) as usize;
        let fps = env_f("MIRROR_FPS", 30.0);
        // elves that own both, from seeds near MIRROR_SEED
        let mut designs = Vec::new();
        let mut seed = 300 + env_f("MIRROR_SEED", 0.0) as u64;
        while designs.len() < 6 {
            let d = ElfDesign::roll(seed, 1.2);
            if d.wardrobe.scarf.is_some() && d.wardrobe.mittens.is_some() { designs.push(d); }
            seed += 1;
        }
        let yaws = [0.0, 0.7, -0.9, 3.0, 0.3, -0.4];
        let mut elves: Vec<_> = designs.iter().enumerate().map(|(i, d)| {
            let mut p = d.puppet(Vec2::new(-1.75 + 0.7 * i as f32, 4.0));
            p.yaw = yaws[i];
            if i == 4 { p.worn.take(Place::HandR); }   // a deer racked one
            if i == 5 { p.worn.strip(); }               // a deer ran straight through
            p
        }).collect();
        let cam = crate::camera::Camera::level(env_f("MIRROR_FOCAL", 4.6), 0.9);
        let settle = 4.0;
        let total = if frames > 1 { frames } else { 1 };
        let mut t = 0.0;
        let dt = 1.0 / 120.0;
        let breeze = |t: f32| 0.18 + 0.14 * (t * 0.7).sin() + 0.06 * (t * 2.3).sin();
        while t < settle { for p in &mut elves { p.step(dt, breeze(t)); } t += dt; }
        for f in 0..total {
            let mut g = VertexBuffers::new();
            for p in &elves { p.draw(&mut g, &cam, a); }
            let out = if total > 1 { format!("{}_{f:04}.png", std::env::var("MIRROR_OUT").unwrap_or_else(|_| "wear".into())) }
                      else { std::env::var("MIRROR_OUT").unwrap_or_else(|_| "wear.png".into()) };
            save_png(&out, &raster(&g, w, h, 2, crate::gpu::CLEAR_RGB), w, h).unwrap();
            let next = t + 1.0 / fps;
            while t < next {
                for (i, p) in elves.iter_mut().enumerate() { if total > 1 && i < 4 { p.yaw = crate::pantin::wrap(p.yaw + 0.35 * dt); } p.step(dt, breeze(t)); }
                t += dt;
            }
        }
        println!("wear: {total} frame(s)");
    }

    #[test]
    #[ignore]
    fn mirror_pip2() {
        // Pip2's loop, 12 frames a second: big on the left; on the right at a roomy key's size and at Windows' small one
        let (w, h) = (640usize, 360usize);
        let a = w as f32 / h as f32;
        std::fs::create_dir_all("/home/claude/out/pip2").unwrap();
        let n = (crate::pulp::glyphs::PIP2_LOOP * 12.0) as usize;
        for k in 0..n {
            let t = k as f32 / 12.0;
            let mut geo = VertexBuffers::new();
            crate::pulp::glyphs::pip2(&mut geo, a, crate::sim::Vec2::new(-0.6, 0.0), crate::sim::Vec2::new(0.8, 0.8), t);
            crate::pulp::glyphs::pip2(&mut geo, a, crate::sim::Vec2::new(0.75, 0.0), crate::sim::Vec2::new(0.15, 0.15), t);
            crate::pulp::glyphs::pip2(&mut geo, a, crate::sim::Vec2::new(1.3, 0.0), crate::sim::Vec2::new(0.09, 0.09), t);
            save_png(&format!("/home/claude/out/pip2/f_{k:03}.png"), &raster(&geo, w, h, 3, [0.11, 0.12, 0.16]), w, h).unwrap();
        }
    }
}

