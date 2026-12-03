// ground — the snowy land everything stands on, drawn as paper flats.
//
// The land is a height field H(x, z): a handful of control RIDGES at chosen
// depths, each a wavy profile across x, blended smoothly from one to the next
// along z, plus BUMPS (snowbanks). Gentle where the elves walk, a hill line
// behind the stage, paper mountains far off that rise above the horizon.
//
// It is drawn as many thin vertical SLICES from far to near, each the land's
// profile at its depth cut from paper and filled down to where the next nearer
// slice takes over. The control ridges' slices get a lighter rim along their
// tops: the layered-flats look, over slopes that stay continuous underfoot.
// Puppets are drawn between the slices by depth (draw_range), so a rise in
// front of an elf hides its feet.

use crate::camera::{Camera, NEAR_Z};
use crate::draw::{lerp3, ribbon, smoothstep, GpuVertex, VertexBuffers};
use crate::scene::{SKY_LOW, SNOW_FAR, SNOW_NEAR};
use crate::sim::{Rng, Vec2};

/// How hazed a thing at depth z is (0 clear .. 1 lost in the horizon's glow), and what it hazes toward.
pub fn haze(z: f32) -> f32 { smoothstep(2.0, 40.0, z) }
pub fn far_snow() -> [f32; 3] { lerp3(SNOW_FAR, SKY_LOW, 0.55) }

const SLICES: usize = 44;           // geometric slices from NEAR_SLICE to FAR_SLICE (control ridges and bumps add their own)
const NEAR_SLICE: f32 = 0.9;
const FAR_SLICE: f32 = 48.0;
const SAMPLES: usize = 112;         // points across each slice (far slices span a lot of world: keep the finest wave above ~4 samples)
const RIM: [f32; 3] = [0.18, 0.21, 0.30];
const LIGHT_SLOPE: f32 = 1.4;
const RIM_RELIEF: f32 = 0.25;       // a control ridge gets a rim only with at least this much amplitude       // how strongly a slope facing the light (from the upper left) brightens

/// A control ridge: the land's profile at depth `z`.
#[derive(Clone, Debug)]
pub struct Ridge {
    pub z: f32,
    pub base: f32,
    pub waves: [(f32, f32, f32); 3], // (amplitude, frequency, phase) across x
    pub peaky: bool,                 // mountains: |sin| folded into peaks instead of rolling sines
}

/// A snowbank: a smooth mound.
#[derive(Clone, Copy, Debug)]
pub struct Bump { pub x: f32, pub z: f32, pub rx: f32, pub rz: f32, pub h: f32, pub every: f32 } // every > 0: repeats along x

pub struct Ground {
    ridges: Vec<Ridge>,
    bumps: Vec<Bump>,
    slices: Vec<(f32, bool)>, // (depth, draw a rim), far first
}

impl Ridge {
    fn at(&self, x: f32) -> f32 {
        self.waves.iter().fold(self.base, |h, &(a, f, p)| {
            let s = (f * x + p).sin();
            // mountains: only the broadest wave folds into peaks; finer ones just roughen the slopes
            h + if self.peaky && f == self.waves[0].1 { a * (1.0 - 2.0 * s.abs()) } else { a * s }
        })
    }
}

impl Ground {
    // roadmap: the stage's land from a seed. Control ridges at fixed depths
    // with amplitudes growing with distance: nearly flat where the elves walk
    // (z 1..4, gently rolling), real hills to walk up behind (4.5..14), then peaky paper
    // mountains (24 and beyond). Frequencies fall with distance so far hills
    // are broad. Phases come from the seed, so each run has its own land.
    pub fn stage(seed: u64, bumps: Vec<Bump>) -> Ground {
        let mut rng = Rng::new(seed ^ 0x6_80_0D);
        let spec: [(f32, f32, f32, bool); 8] = [
            // depth, base, amplitude, peaky
            (1.0, 0.0, 0.04, false), (2.5, 0.0, 0.10, false), (4.5, 0.05, 0.22, false), (6.5, 0.15, 0.45, false),
            (9.0, 0.35, 0.80, false), (14.0, 0.9, 1.5, false), (24.0, 2.0, 4.0, true), (40.0, 3.0, 7.0, true),
        ];
        let ridges: Vec<Ridge> = spec.iter().map(|&(z, base, amp, peaky)| {
            let f0 = if peaky { 1.6 / z.powf(0.8) } else { 1.6 / z.sqrt() }; // mountains: few, broad peaks, never a row of teeth
            let mut wave = |k: f32| (amp / k.powf(1.6), f0 * k * (0.8 + 0.4 * rng.unit()), rng.unit() * std::f32::consts::TAU);
            Ridge { z, base, waves: [wave(1.0), wave(2.3), wave(4.1)], peaky }
        }).collect();
        let mut slices: Vec<(f32, bool)> = (0..SLICES)
            .map(|k| (NEAR_SLICE * (FAR_SLICE / NEAR_SLICE).powf(k as f32 / (SLICES - 1) as f32), false))
            .collect();
        for r in &ridges { slices.push((r.z, r.waves[0].0 >= RIM_RELIEF)); } // rims only where there is relief: flat rims read as contour lines
        for b in &bumps { for f in [-0.6, -0.3, 0.0, 0.3] { slices.push((b.z + f * b.rz, f == 0.0)); } }
        slices.retain(|s| s.0 >= NEAR_SLICE && s.0 <= FAR_SLICE);
        slices.sort_by(|a, b| b.0.total_cmp(&a.0));
        slices.dedup_by(|a, b| (a.0 - b.0).abs() < 0.02 && { b.1 |= a.1; true });
        Ground { ridges, bumps, slices }
    }

    // roadmap: between the two control ridges around z, blend their profiles
    // with a smoothstep in z (flat beyond the first and last); add every bump.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let r = &self.ridges;
        let base = if z <= r[0].z { r[0].at(x) } else if z >= r[r.len() - 1].z { r[r.len() - 1].at(x) } else {
            let i = r.windows(2).position(|w| z >= w[0].z && z < w[1].z).unwrap_or(0);
            let t = smoothstep(r[i].z, r[i + 1].z, z);
            r[i].at(x) + (r[i + 1].at(x) - r[i].at(x)) * t
        };
        self.bumps.iter().fold(base, |h, b| {
            let dx = if b.every > 0.0 { (x - b.x + 0.5 * b.every).rem_euclid(b.every) - 0.5 * b.every } else { x - b.x };
            let d = (dx / b.rx).powi(2) + ((z - b.z) / b.rz).powi(2);
            h + b.h * (1.0 - smoothstep(0.0, 1.0, d))
        })
    }

    // roadmap: the skyline on screen (session 3, Saturday: the aurora hangs from
    // it). Across the screen in SKY_BINS strips, the highest the far land
    // (hills to the farthest mountains) stands in each, projected by the
    // camera; then the middle of those, so a lone peak or a deep notch doesn't
    // swing it. None if the camera sees none of it.
    pub fn skyline(&self, cam: &Camera, aspect: f32) -> Option<f32> {
        const SKY_BINS: usize = 24;
        let mut top = [f32::MIN; SKY_BINS];
        for &z in &[14.0f32, 24.0, 32.0, 40.0] {
            for k in 0..=120 {
                let x = (k as f32 / 120.0 - 0.5) * 16.0 * z;
                let Some(p) = cam.project(x, self.height(x, z), z) else { continue };
                let b = ((p.x / aspect + 1.0) * 0.5 * SKY_BINS as f32).floor();
                if b >= 0.0 && b < SKY_BINS as f32 && p.y.is_finite() { top[b as usize] = top[b as usize].max(p.y); }
            }
        }
        let mut seen: Vec<f32> = top.into_iter().filter(|y| *y > f32::MIN).collect();
        if seen.is_empty() { return None; }
        seen.sort_by(|a, b| a.total_cmp(b));
        Some(seen[seen.len() / 2])
    }

    /// Slope across x (rise per unit), for lighting.
    fn slope(&self, x: f32, z: f32) -> f32 {
        let e = 0.02 * z.max(1.0);
        (self.height(x + e, z) - self.height(x - e, z)) / (2.0 * e)
    }

    // roadmap: one slice at depth z: sample the profile across the camera's
    // view (plus a margin) and project it. Fill from the profile down to
    // `floor` (screen y): the lowest point of the next nearer slice, below which
    // that slice covers everything, so nothing is drawn twice for nothing.
    // Colour: the snow's own colour by depth (near snow .. far snow .. hazed
    // toward the horizon's sky), brightened on slopes that face the light and
    // dimmed on those that turn away. Rims (control ridges, bank crests) are a
    // lighter line along the top.
    fn slice_profile(&self, cam: &Camera, aspect: f32, z: f32) -> Vec<(Vec2, f32)> {
        let half = cam.half_width_at(z, aspect) + 0.6;
        (0..SAMPLES).filter_map(|j| {
            let x = cam.x - half + 2.0 * half * j as f32 / (SAMPLES - 1) as f32;
            cam.project(x, self.height(x, z), z).map(|p| (p, self.slope(x, z)))
        }).collect()
    }

    fn draw_slice(&self, geo: &mut VertexBuffers<GpuVertex, u32>, cam: &Camera, aspect: f32, k: usize) {
        let (z, rim) = self.slices[k];
        if z < NEAR_Z { return; }
        let top = self.slice_profile(cam, aspect, z);
        if top.len() < 2 { return; }
        let floor = match self.slices.get(k + 1) {
            Some(&(zn, _)) => self.slice_profile(cam, aspect, zn).iter().map(|q| q.0.y).fold(f32::MAX, f32::min).max(-1.05) - 0.002,
            None => -1.05,
        };
        // the land's own coordinates (session 3, the shine: its glitter is pinned to the snow and
        // drifts with it as the view pans): world x across, depth down the strip, the top at this
        // slice's depth and the foot at the next nearer one's
        let zn = self.slices.get(k + 1).map_or(z - 0.6, |s| s.0);
        let half = cam.half_width_at(z, aspect) + 0.6;
        let xs: Vec<f32> = (0..SAMPLES).map(|j| cam.x - half + 2.0 * half * j as f32 / (SAMPLES - 1) as f32).collect();
        let haze = haze(z);
        let far_snow = far_snow();
        let snow = if haze < 0.3 { lerp3(SNOW_NEAR, SNOW_FAR, haze / 0.3) } else { lerp3(SNOW_FAR, far_snow, (haze - 0.3) / 0.7) };
        let base = geo.vertices.len() as u32;
        let whole = top.len() == xs.len(); // every sample projected: each top point has its world x
        for (j, &(p, slope)) in top.iter().enumerate() {
            let lit = (1.0 - LIGHT_SLOPE * slope * (1.0 - haze)).clamp(0.75, 1.25);
            let c = [snow[0] * lit, snow[1] * lit, snow[2] * lit, 1.0];
            let mut a = GpuVertex::flat([p.x / aspect, p.y], c);
            let mut b = GpuVertex::flat([p.x / aspect, floor.min(p.y)], [snow[0] * 0.92, snow[1] * 0.92, snow[2] * 0.92, 1.0]);
            if whole { a.uv = [xs[j], z]; b.uv = [xs[j], zn]; }
            geo.vertices.push(a);
            geo.vertices.push(b);
        }
        for j in 0..(top.len() as u32 - 1) {
            let a = base + 2 * j;
            geo.indices.extend_from_slice(&[a, a + 1, a + 2, a + 1, a + 3, a + 2]);
        }
        if rim {
            let pts: Vec<Vec2> = top.iter().map(|q| q.0).collect();
            let w = (0.008 * cam.scale_at(z)).clamp(0.0012, 0.006);
            let r = lerp3(RIM, far_snow, haze);
            ribbon(geo, aspect, &pts, w, w, [r[0], r[1], r[2], 1.0 - 0.5 * haze]);
        }
    }

    /// Draw the slices whose depth lies in (near, far], far first: a scene
    /// calls this between its puppets, in depth order.
    pub fn draw_range(&self, geo: &mut VertexBuffers<GpuVertex, u32>, cam: &Camera, aspect: f32, near: f32, far: f32) {
        for k in 0..self.slices.len() {
            let z = self.slices[k].0;
            if z > near && z <= far { self.draw_slice(geo, cam, aspect, k); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn land() -> Ground { Ground::stage(3, vec![Bump { x: 1.2, z: 5.0, rx: 0.55, rz: 0.45, h: 0.22, every: 6.0 }]) }

    #[test]
    fn gentle_where_elves_walk_mountains_far_off_and_smooth_between() {
        let g = land();
        for k in 0..200 {
            let x = -4.0 + 8.0 * k as f32 / 199.0;
            assert!(g.height(x, 2.0).abs() < 0.2, "the front of the stage is gentle at x {x}");
        }
        let far_max = (0..400).map(|k| g.height(-30.0 + 0.15 * k as f32, 30.0)).fold(f32::MIN, f32::max);
        assert!(far_max > 2.0, "mountains far off: {far_max}");
        // continuity along z: no cliffs between ridges
        for k in 0..400 {
            let z = 1.0 + 0.1 * k as f32;
            assert!((g.height(0.3, z + 0.01) - g.height(0.3, z)).abs() < 0.05, "a cliff at z {z}");
        }
        assert!((g.height(1.2, 5.0) - g.height(1.2, 3.0)) > 0.15, "the snowbank stands up");
        assert!((g.height(13.2, 5.0) - g.height(13.2, 3.0)) > 0.15, "and again every six units along");
    }

    #[test]
    fn slices_run_far_to_near_and_draw_finite() {
        let g = land();
        assert!(g.slices.windows(2).all(|w| w[0].0 > w[1].0));
        assert!(g.slices.iter().filter(|s| s.1).count() >= 5, "the hills, the mountains and the bank are rimmed");
        let cam = Camera::new(1.0 / 8.0, -0.3);
        let mut geo = VertexBuffers::new();
        g.draw_range(&mut geo, &cam, 16.0 / 9.0, 0.0, 1e9);
        assert!(!geo.indices.is_empty());
        assert!(geo.vertices.iter().all(|v| v.pos.iter().chain(v.color.iter()).all(|x| x.is_finite())));
        assert!(geo.vertices.iter().all(|v| v.color[..3].iter().all(|c| *c <= 0.61)), "house rule: no bright whites");
    }
}
