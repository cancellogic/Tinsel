// strings — the marionette strings: elves, animals, and the aurora itself.
//
// (User, session 3: "one quarter their present opacity over all ... fading
// to nothing again near the top ... each looking like a bit of the northern
// aura in subtle shader"; "the animals lack strings, they probably need
// them"; "marionette lines for the northern lights might be fun, tying the
// two together in our universe".) Every string is one thin ribbon, its colour
// drifting slowly between the aurora's green and pink along its length and in
// time (each string on its own phase), a faint brightening travelling up it,
// fading out toward its top.

use crate::camera::Camera;
use crate::draw::{GpuVertex, VertexBuffers};
use crate::sim::Vec2;

pub const ALPHA: f32 = 0.55 / 4.0;  // a quarter of the strings' old strength
pub const WIDTH: f32 = 0.0026;      // screen units: about a pixel and a half at 1080
pub const RISE: f32 = 1.6;          // how far a string climbs (x the puppet's height) before it's faded to nothing
const GREY: [f32; 3] = [0.38, 0.40, 0.46];
const GREEN: [f32; 3] = [0.10, 0.50, 0.30];
const PINK: [f32; 3] = [0.50, 0.12, 0.36];
const SEGS: usize = 10;

// roadmap: along the string (u, 0 at the puppet .. 1 at the top), the
// colour: grey taking on the aurora more toward the top, its hue swinging
// between green and pink with u and time; the alpha: `alpha` fading as
// (1 - u)^1.3, lifted a little where a slow brightening is passing upward.
// The ribbon is built in screen space: each point offset either side along
// the normal of the polyline there, half the width each way.
/// A string along screen points `pts` (sim units), bottom first.
pub fn ribbon(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, pts: &[Vec2], alpha: f32, clock: f32, seed: f32) {
    if pts.len() < 2 || alpha <= 0.002 { return; }
    let n = pts.len();
    let base = geo.vertices.len() as u32;
    for (i, p) in pts.iter().enumerate() {
        let u = i as f32 / (n - 1) as f32;
        let d = pts[(i + 1).min(n - 1)].sub(pts[i.saturating_sub(1)]);
        let len = d.len().max(1e-6);
        let nrm = Vec2::new(-d.y / len, d.x / len).scale(0.5 * WIDTH);
        let swing = 0.5 + 0.5 * (1.3 * clock + 4.0 * u + seed).sin();
        let aur = [0, 1, 2].map(|k| GREEN[k] + (PINK[k] - GREEN[k]) * swing);
        let mixk = 0.35 + 0.4 * u;
        let rgb = [0, 1, 2].map(|k| (GREY[k] + (aur[k] - GREY[k]) * mixk).min(0.61));
        let pulse = 0.8 + 0.2 * (2.2 * clock - 7.0 * u + 1.7 * seed).sin();
        let a = alpha * (1.0 - u).max(0.0).powf(1.3) * pulse;
        let col = [rgb[0], rgb[1], rgb[2], a];
        for q in [p.add(nrm), p.sub(nrm)] { geo.vertices.push(GpuVertex::flat([q.x / aspect, q.y], col)); }
    }
    for i in 0..(n - 1) as u32 {
        let (a, b) = (base + 2 * i, base + 2 * i + 2);
        geo.indices.extend_from_slice(&[a, a + 1, b + 1, a, b + 1, b]);
    }
}

/// A string from world point `from` up to `to`, through the camera (skipped where it can't be seen).
pub fn world(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, cam: &Camera, from: [f32; 3], to: [f32; 3], alpha: f32, clock: f32, seed: f32) {
    let pts: Vec<Vec2> = (0..=SEGS).filter_map(|j| {
        let t = j as f32 / SEGS as f32;
        cam.project(from[0] + (to[0] - from[0]) * t, from[1] + (to[1] - from[1]) * t, from[2] + (to[2] - from[2]) * t)
    }).collect();
    ribbon(geo, aspect, &pts, alpha, clock, seed);
}

/// Strings from each tie-on point straight up `rise` (leaning out a little from `mid` and with the wind).
pub fn hang(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, cam: &Camera, ties: &[[f32; 3]], mid: [f32; 3], rise: f32, wind: f32, alpha: f32, clock: f32, seed: f32) {
    for (k, t) in ties.iter().enumerate() {
        let top = [t[0] + 0.3 * (t[0] - mid[0]) + 0.25 * wind, t[1] + rise, t[2]];
        world(geo, aspect, cam, *t, top, alpha, clock, seed + 1.9 * k as f32);
    }
}
