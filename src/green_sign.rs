// green_sign — the planting sign, stood in the snow like a tree (user,
// session 3: "our default plaque image should get planted like trees, not
// anywhere on the screen"). A child of the green.
//
// PULP's plaque (the picture, when it's replanted, its lean and fade) comes in
// through Scene::set_sign; here it's given a spot in the world and drawn
// there: a wooden stake in the snow, a board on it with a rim and a light
// backing, the picture's mosaic on the board. A card like every other,
// upright and facing us, sized by its distance, leaning by its tilt, drawn in
// depth among the pines and puppets; and it stays where it's planted as the
// view pans on, as a tree does.

use super::*;

const SIGN_W: f32 = 0.8;                        // board width (world units) at plaque size 1 (an elf is about 1 tall)
const STAKE_H: f32 = 0.45;                      // the stake's height to the board's foot, in board widths
const DEPTH: (f32, f32) = (3.4, 8.5);           // where on the stage and among the trees it's planted
const PINE_CLEAR: f32 = 0.9;                    // never in a pine
const TRIES: usize = 16;

impl Green {
    // roadmap: a spot for a new planting: a depth in DEPTH and an across in
    // view (a little ahead the way the view pans, so it stays in sight a
    // while), clear of every pine's trunk; the first of TRIES that will do
    // (none: the middle of the view at mid depth). Rolled from the planting's
    // count, so every screen sharing a seed agrees.
    pub(super) fn sign_spot_for(&self, count: u32) -> Option<(u32, Vec2)> {
        let mut r = Rng::new(0x5_1A9 ^ (count as u64).wrapping_mul(0x9E37_79B9));
        for _ in 0..TRIES {
            let z = DEPTH.0 + (DEPTH.1 - DEPTH.0) * r.unit();
            let hw = self.cam.half_width_at(z, self.aspect);
            let x = self.cam.x + self.pan.heading() * 0.2 * hw + 0.5 * hw * r.signed();
            let at = Vec2::new(x, z);
            if self.grove.pines.iter().all(|p| Vec2::new(p.x, p.z).sub(at).len() > PINE_CLEAR) { return Some((count, at)); }
        }
        Some((count, Vec2::new(self.cam.x, 0.5 * (DEPTH.0 + DEPTH.1))))
    }

    // roadmap: the sign at its spot: the board's size from the picture's
    // shape (width SIGN_W times the size), a stake from the snow up to the
    // board's foot; every point of it in the board's own upright plane, turned
    // by the lean about the board's middle, and projected like any card. The
    // stake, a rim, a light backing, then one quad per mosaic pixel (clear
    // ones skipped), all faded together.
    pub(super) fn draw_sign(&self, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32) {
        let (Some(sign), Some((_, at))) = (&self.sign, self.sign_spot) else { return };
        let m = &sign.mosaic;
        let bw = SIGN_W * sign.size;
        let bh = bw * m.h as f32 / m.w as f32;
        let foot = self.ground.height(at.x, at.y);
        let mid = Vec2::new(at.x, foot + STAKE_H * bw + 0.5 * bh);
        let (s, c) = sign.tilt.sin_cos();
        let fade = sign.fade;
        let (hz, far) = (0.9 * crate::ground::haze(at.y), crate::ground::far_snow()); // far off, it hazes into the snow (as every card)
        let tint = |rgb: [f32; 3]| [rgb[0] + (far[0] - rgb[0]) * hz, rgb[1] + (far[1] - rgb[1]) * hz, rgb[2] + (far[2] - rgb[2]) * hz];
        let world = |u: f32, v: f32| (mid.x + u * c - v * s, mid.y + u * s + v * c);
        let mut quad = |u0: f32, v0: f32, u1: f32, v1: f32, rgb: [f32; 3], a: f32| {
            let mut pts = [Vec2::new(0.0, 0.0); 4];
            for (k, (u, v)) in [(u0, v0), (u1, v0), (u1, v1), (u0, v1)].into_iter().enumerate() {
                let (x, y) = world(u, v);
                let Some(p) = self.cam.project(x, y, at.y) else { return };
                pts[k] = p;
            }
            let base = geo.vertices.len() as u32;
            let col = tint(rgb);
            for p in pts { geo.vertices.push(GpuVertex::flat([p.x / aspect, p.y], [col[0], col[1], col[2], a])); }
            geo.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        };
        let (hw, hh) = (0.5 * bw, 0.5 * bh);
        let rim = 0.035 * bw;
        let stake = 0.05 * bw;
        // the stake runs from the snow (below the lean's turn, straight down from the board's foot) to the board
        quad(-stake, -hh - STAKE_H * bw - 0.05, stake, -hh, crate::pulp::plaque::C_STAKE, fade);
        quad(-hw - rim, -hh - rim, hw + rim, hh + rim, crate::pulp::plaque::C_RIM, fade);
        quad(-hw, -hh, hw, hh, crate::pulp::plaque::C_BACK, fade);
        let (pw, ph) = (bw / m.w as f32, bh / m.h as f32);
        for y in 0..m.h {
            for x in 0..m.w {
                let q = m.px[y * m.w + x];
                if q[3] < 0.02 { continue; }
                let (u0, v1) = (-hw + x as f32 * pw, hh - y as f32 * ph);
                quad(u0, v1 - ph, u0 + pw, v1, [q[0].min(0.61), q[1].min(0.61), q[2].min(0.61)], q[3] * fade);
            }
        }
    }
}
