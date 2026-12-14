// mill — where a cloth's passes are woven into one (Dustan's Pi, 12-11: a
// Royal tartan was nine passes over every part it covered, the base and eight
// see-through bands; plaid trees cost a whole frame-rate step). The mill keeps
// a table of cloths, one row each: its bands (ink, how much finer than the
// first band's repeat, offset, width and direction). The GPU reads the table
// as a storage buffer, and the shader composites a row's bands itself, in the
// layers' own order, in one pass (gpu.rs `cloth`, mirror.rs, in step).
//
// roadmap: a row per cloth, found by its key (fabric::Cloth::mill_key, a hash
// of its passes). A cloth asks for its row each time it's drawn; a row not
// asked for since the last tick may be handed to another cloth when the table
// is full (the least lately asked first); if every row is wanted this tick,
// the cloth is drawn in layers as before. Only stripe passes are woven (a
// stripe across u, v, both, or a twill); a cloth of one pass needs no mill.
// Each change bumps the version: a screen uploads the table when its copy is
// older.

use crate::draw::pattern;
use crate::fabric::Layer;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

pub const ROWS: usize = 256;  // (the row rides in the pattern's width byte)
pub const BANDS: usize = 10;  // passes a row holds (a Royal tartan: eight bands and a twill)
pub const ROW_VEC4: usize = 1 + 2 * BANDS; // the header [bands, 0, 0, 0], then two vec4 a band
pub const CAP: f32 = 0.61;    // the house's cap on a lit colour (light.rs, barrel's glow): each band's lit ink kept under it, as theirs were
pub const GREY: (f32, f32) = (0.15, 0.55); // the light's second sample (fabric::Layer::inks): a cloth's own mean brightness, kept in here (under the house's 0.61 cap)

/// Where a cloth's light is sampled a second time: its bands' mean brightness (light::lit's aurora takes pale colours more than dark, so the light is read back best near the inks it lights).
pub fn grey_of(layers: &[Layer]) -> f32 {
    let n = layers.len().max(1) as f32;
    (layers.iter().map(|l| (l.ink[0] + l.ink[1] + l.ink[2]) / 3.0).sum::<f32>() / n).clamp(GREY.0, GREY.1)
}

struct Mill { table: Vec<[f32; 4]>, keys: Vec<u64>, asked: Vec<u64>, map: HashMap<u64, usize>, tick: u64, version: u64 }

fn mill() -> &'static Mutex<Mill> {
    static MILL: OnceLock<Mutex<Mill>> = OnceLock::new();
    MILL.get_or_init(|| Mutex::new(Mill::new()))
}

/// A new frame: rows asked for before now may be handed on.
pub fn tick() { if let Ok(mut m) = mill().lock() { m.tick += 1; } }

/// Whether these passes can be woven into one: two to BANDS stripe passes.
pub fn weavable(layers: &[Layer]) -> bool {
    (2..=BANDS).contains(&layers.len()) && layers.iter().all(|l| l.code & 31 == pattern::STRIPES)
}

/// The row these passes are woven into (asked for this tick), or None: not weavable, or the table is full of rows wanted now.
pub fn row(key: u64, layers: &[Layer]) -> Option<usize> {
    if !weavable(layers) { return None; }
    mill().lock().ok()?.row(key, layers)
}

impl Mill {
    fn new() -> Mill { Mill { table: vec![[0.0; 4]; ROWS * ROW_VEC4], keys: Vec::new(), asked: Vec::new(), map: HashMap::new(), tick: 0, version: 1 } }

    fn row(&mut self, key: u64, layers: &[Layer]) -> Option<usize> {
        let m = self;
        let tick = m.tick;
        if let Some(&r) = m.map.get(&key) { m.asked[r] = tick; return Some(r); }
        let r = if m.keys.len() < ROWS {
            m.keys.push(key);
            m.asked.push(tick);
            m.keys.len() - 1
        } else {
            let (r, _) = m.asked.iter().enumerate().filter(|(_, a)| **a < tick).min_by_key(|(_, a)| **a)?;
            let old = m.keys[r];
            m.map.remove(&old);
            m.keys[r] = key;
            r
        };
        m.map.insert(key, r);
        m.asked[r] = tick;
        let at = r * ROW_VEC4;
        m.table[at] = [layers.len() as f32, grey_of(layers), 0.0, 0.0];
        let p0 = layers[0].period;
        for (i, l) in layers.iter().enumerate() {
            let mut w = ((l.code >> 8) & 255) as f32 / 255.0; // (the width byte, as the layer's own pass would read it)
            if w <= 0.0 { w = 0.5; }
            let dir = ((l.code >> 16) & 255) as f32;
            m.table[at + 1 + 2 * i] = l.ink;
            m.table[at + 2 + 2 * i] = [p0 / l.period, l.offset[0], l.offset[1], 2.0 * dir + w];
        }
        m.version += 1;
        Some(r)
    }
}

/// The table, if it changed since `seen` (a version): (its version, its vec4s).
pub fn newer(seen: u64) -> Option<(u64, Vec<[f32; 4]>)> {
    let m = mill().lock().ok()?;
    (m.version != seen).then(|| (m.version, m.table.clone()))
}

/// A row's vec4s (the mirror reads the table as the GPU would).
#[cfg_attr(not(test), allow(dead_code))] // (the mirror's, and the tests')
pub fn read_row(r: usize) -> Vec<[f32; 4]> {
    mill().lock().map(|m| m.table[r * ROW_VEC4..(r + 1) * ROW_VEC4].to_vec()).unwrap_or_default()
}

/// How full the table is (rows in use).
#[cfg_attr(not(test), allow(dead_code))] // (the mirror's, and the tests')
pub fn rows_in_use() -> usize { mill().lock().map(|m| m.keys.len()).unwrap_or(0) }

// roadmap: a woven row at a point, as the shader's `cloth` does it: each band
// in order, its uv the cloth's scaled and offset, its coverage a stripe (as
// the pass's own: band(), faded to its mean once finer than a pixel), its
// colour the band's ink through the caller's light (ink * m + h), its alpha
// the ink's times the fade times the coverage; composited "over" as the
// passes would be (premultiplied: acc = acc(1 - a) + c a; keep = keep(1 - a)).
// Returns the colour and alpha one pass lays down to match them all.
#[cfg_attr(not(test), allow(dead_code))] // (the mirror's, and the tests')
pub fn weave(row: &[[f32; 4]], uv: [f32; 2], px: [f32; 2], h: [f32; 3], m: [f32; 3], fade: f32, light: Option<&dyn Fn([f32; 3]) -> [f32; 3]>) -> [f32; 4] {
    let band = |x: f32, w: f32, px: f32| { let d = (x - x.floor() - 0.5).abs(); 1.0 - crate::draw::smoothstep(0.5 * w - px, 0.5 * w + px, d) };
    let n = (row.first().map_or(0.0, |r| r[0]) as usize).min(BANDS);
    let (mut acc, mut keep) = ([0.0f32; 3], 1.0f32);
    for i in 0..n {
        let (ink, g) = (row[1 + 2 * i], row[2 + 2 * i]);
        let s = g[0];
        let (u, v) = (uv[0] * s + g[1], uv[1] * s + g[2]);
        let (px, py) = (px[0] * s, px[1] * s);
        let dir = (g[3] * 0.5).floor();
        let w = g[3] - 2.0 * dir;
        let (k, mean) = match dir as u32 {
            pattern::ACROSS_V => (band(v, w, py), w),
            pattern::TWILL => (band(u + v, w, px + py), w),
            pattern::GRID => (band(u, w, px).max(band(v, w, py)), 1.0 - (1.0 - w) * (1.0 - w)),
            _ => (band(u, w, px), w),
        };
        let fine = crate::draw::smoothstep(0.25, 0.6, px.max(py));
        let a = ink[3] * fade * (k + (mean - k) * fine);
        let mut col = [0, 1, 2].map(|c| (ink[c] * m[c] + h[c]).clamp(0.0, CAP));
        if let Some(lit) = light { col = lit(col); } // the scene's light (light::lit), as each layer's ink was lit
        for c in 0..3 { acc[c] = acc[c] * (1.0 - a) + col[c] * a; }
        keep *= 1.0 - a;
    }
    let a = 1.0 - keep;
    if a <= 1e-6 { return [h[0], h[1], h[2], 0.0]; }
    [acc[0] / a, acc[1] / a, acc[2] / a, a]
}

#[cfg(test)]
mod tests {
    use super::*;

    // roadmap: woven against layered, through the mirror: a part (a square,
    // turned a little) in the base colour, then its cloth both ways, each a
    // Royal, a tattersall and a windowpane at a turn, under a light with a
    // shade and some haze; then each picture lit after drawing as the scenes
    // light theirs (light::apply: none, the moon, a pink and a green aurora
    // with a fire's warmth; a burn barrel's glow), the woven lit band by band
    // in the weave (the shader's lit_scene; the mirror's light::lit); the two
    // pictures alike within a hair (the layered passes' inks travel as
    // bytes; a layer is lit at its vertices, the weave at its pixels). 12-14:
    // the aurora's wash once lit only the woven's h, and its tartans glowed:
    // this is the test that would have caught it.
    #[test]
    fn a_woven_cloth_looks_as_its_layers_did() {
        use crate::fabric::{Cloth, Spec, Weave, Sett};
        use crate::sim::Vec2;
        use lyon::tessellation::VertexBuffers;
        let light = |c: [f32; 3]| c.map(|x| x * 0.8 + 0.03);
        for (n, spec) in [Spec::new(Weave::Tartan(Sett::Royal), &[]),
                          Spec { turn: 30.0, ..Spec::new(Weave::Tattersall, &[crate::fabric::CREAM, crate::fabric::RED, crate::fabric::GREEN]) },
                          Spec { turn: 45.0, ..Spec::new(Weave::Windowpane, &[crate::fabric::NAVY, crate::fabric::GOLD]) }].into_iter().enumerate() {
            let cl = Cloth::from_spec(spec);
            let ring: Vec<Vec2> = (0..32).map(|k| { let a = 0.3 + k as f32 * std::f32::consts::TAU / 32.0; Vec2::new(0.8 * a.cos(), 0.8 * a.sin()) }).collect(); // (fine enough that lighting a layer by its vertices and the weave by its pixels agree)
            let lights = [
                None,
                Some(crate::sky::Light { moon: 1.0, moon_x: 0.0, aurora: Vec::new(), warm: 0.0 }),
                Some(crate::sky::Light { moon: 0.3, moon_x: 0.2, aurora: vec![(0.0, 1.0, [0.5, 0.1, 0.35])], warm: 0.0 }),
                Some(crate::sky::Light { moon: 0.0, moon_x: 0.0, aurora: vec![(0.0, 1.0, [0.08, 0.5, 0.24])], warm: 0.6 }),
            ];
            for (li, lit) in lights.iter().enumerate() {
            let draw = |passes: &[Layer]| {
                let mut geo: VertexBuffers<crate::draw::GpuVertex, u32> = VertexBuffers::new();
                crate::puppet::fan_uv(&mut geo, 1.0, &ring, &[[0.0; 2]; 32], { let b = light(cl.base); [b[0], b[1], b[2], 1.0] }, pattern::FLAT);
                for l in passes {
                    let uvs: Vec<[f32; 2]> = ring.iter().map(|q| Cloth::uv(l, q.scale(0.3))).collect();
                    let (g, a) = l.inks(light, 0.9);
                    crate::puppet::fan_uv_g(&mut geo, 1.0, &ring, &uvs, g, a, l.code);
                }
                if let Some(light) = lit { crate::light::apply(&mut geo, 0, light, 1.0, &[]); }
                if li == 3 { crate::barrel::glow(&mut geo, 0, &[(Vec2::new(0.3, -0.2), 1.2, 0.6)], 1.0, &[]); }
                crate::mirror::raster(&geo, 96, 96, 2, [0.0; 3])
            };
            let woven = cl.passes();
            assert_eq!(woven.len(), 1, "cloth {n} woven into one pass");
            let (a, b) = (draw(&cl.layers), draw(&woven));
            let worst = a.iter().zip(&b).map(|(p, q)| (0..3).map(|c| (p[c] - q[c]).abs()).fold(0.0, f32::max)).fold(0.0, f32::max);
            let mean = a.iter().zip(&b).map(|(p, q)| (0..3).map(|c| (p[c] - q[c]).abs()).sum::<f32>()).sum::<f32>() / (3 * a.len()) as f32;
            // (a layer is lit at its vertices and blended between, the weave at each pixel: near, not exact; the worst
            // where the light bends fastest, about 0.035, the whole within 0.002)
            let edge = if li == 3 { 0.07 } else { 0.05 }; // (by the fire, a layer's clear ground took the glow and showed it at band edges; the weave's bands, like the layers' inks, take none)
            assert!(worst < edge && mean < 0.002, "cloth {n}, light {li}: worst {worst:.4}, mean {mean:.5}");
            }
        }

    }
    fn stripes(n: usize) -> Vec<Layer> {
        (0..n).map(|i| Layer { code: pattern::code(pattern::STRIPES, 0.2, (i % 2) as u32), ink: [0.5, 0.1, 0.1, 0.6], period: 0.1, offset: [0.1 * i as f32, 0.0], rot: [1.0, 0.0] }).collect()
    }
    #[test]
    fn the_mill_keeps_a_row_for_each_cloth_and_hands_on_only_rows_not_wanted_now() {
        assert!(!weavable(&stripes(1)) && weavable(&stripes(9)) && !weavable(&stripes(BANDS + 1)));
        let mut m = Mill::new(); // (its own: the program's mill is shared by tests running side by side)
        let a = m.row(7, &stripes(9)).expect("a row");
        assert_eq!(m.row(7, &stripes(9)), Some(a), "asked again: the same row");
        assert_eq!(m.table[a * ROW_VEC4][0], 9.0);
        // filling the table: rows wanted this tick are never handed on
        let got = (1..=(ROWS as u64 + 4)).filter(|k| m.row(100 + k, &stripes(2)).is_some()).count();
        assert_eq!(got, ROWS - 1, "no row taken from a cloth wanted this tick");
        assert_eq!(m.row(7, &stripes(9)), Some(a), "the first cloth still has its row");
        m.tick += 1;
        assert_eq!(m.row(7, &stripes(9)), Some(a), "asked for this tick: kept");
        let r = m.row(10_000, &stripes(2)).expect("next tick, a row not wanted is handed on");
        assert_ne!(r, a);
        assert_eq!(m.row(7, &stripes(9)), Some(a));
    }
}
