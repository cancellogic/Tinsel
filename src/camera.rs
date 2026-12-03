// camera — world units to screen, as a ski-hill map: a camera raised above the
// snow and tipped down, so the land fills most of the screen and the sky is a
// band along the top. Everything on stage is measured in world units (an elf
// is about one unit tall): x across, y up, z into the scene, the ground near
// y = 0. Its one artistic knob is `zoom`: how tall an elf standing mid-stage
// looks, as a share of the screen. The rest is fixed so the framing holds at
// any zoom: the horizon sits HORIZON-high, the nearest ground meets the foot
// of the screen, and an elf up in the hills (STAGE_Z + 10) is about a third the
// size of one mid-stage (user, session 2).

#![allow(dead_code)]

use crate::sim::Vec2;

pub const STAGE_Z: f32 = 4.0;  // the middle of the stage: where zoom is measured
pub const NEAR_Z: f32 = 0.5;   // nothing nearer than this is drawn
const PITCH: f32 = 0.35;       // how far the camera looks down (rad, about 20 deg)
const FOOT_Z: f32 = 1.2;       // the ground this deep meets the foot of the screen...
const FOOT_Y: f32 = -0.98;     // ...here
const ZOOM_HOME: f32 = 1.0 / 8.0;
const PULL_BACK: f32 = 6.0;    // world units the camera backs off per doubling-ish of zoom-out

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub focal: f32,   // screen half-heights per world unit at view depth 1
    pub eye: f32,     // camera height above the ground at z = 0
    pub horizon: f32, // screen y of the horizon
    pub back: f32,    // how far behind z = 0 the camera stands (zooming out pulls it back)
    pub x: f32,       // where along the land the camera is (the slow pan moves it)
    shift: f32,       // lens shift: keeps the horizon where it was asked whatever the focal
    sin: f32,
    cos: f32,
}

impl Camera {
    // roadmap: three conditions fix focal, eye and shift for a given zoom and
    // horizon (the pitch is fixed):
    //   horizon: points far away tend to focal tan(pitch) + shift = horizon;
    //   zoom:    a unit-tall elf at STAGE_Z spans 2 zoom half-heights (exactly:
    //            focal times the difference of up/depth between its head and
    //            its feet, which is linear in focal);
    //   foot:    the ground at FOOT_Z projects to FOOT_Y.
    // The foot condition is linear in the eye height once focal and shift are
    // known, and focal depends on the eye through depth(STAGE_Z), so a few
    // rounds of substitution settle it (it converges in a handful; 40 is
    // plenty). See the session-2 table in HANDOFF for how the pitch was chosen.
    pub fn new(zoom: f32, horizon: f32) -> Camera {
        let zoom = zoom.clamp(0.02, 0.6);
        // zoomed out past home, the camera pulls back: a lens alone can't show a
        // tiny elf mid-stage and the near ground at the foot of the screen under a
        // fixed horizon (it would need more than a 90 degree view). Pulling back
        // also flattens the perspective: the far zooms read as a ski-hill map.
        let back = (PULL_BACK * (ZOOM_HOME / zoom - 1.0)).max(0.0);
        let (s, c) = PITCH.sin_cos();
        let mut eye = 2.0f32;
        let (mut focal, mut shift) = (1.0, 0.0);
        for _ in 0..40 {
            // exact: the elf's head is a little farther along the gaze than its feet
            let zr = STAGE_Z + back;
            let up_over_d = |y: f32| ((y - eye) * c + zr * s) / (zr * c - (y - eye) * s);
            focal = 2.0 * zoom / (up_over_d(1.0) - up_over_d(0.0));
            shift = horizon - focal * PITCH.tan();
            let a = (FOOT_Y - shift) / focal;
            eye = ((FOOT_Z + back) * (s - a * c) / (a * s + c)).max(0.2);
        }
        Camera { focal, eye, horizon, back, x: 0.0, shift, sin: s, cos: c }
    }

    /// A level camera looking straight along z with its eye at height `eye`
    /// (for dev sheets: rows of elves on invisible shelves, no tilt).
    pub fn level(focal: f32, eye: f32) -> Camera {
        Camera { focal, eye, horizon: 0.0, back: 0.0, x: 0.0, shift: 0.0, sin: 0.0, cos: 1.0 }
    }

    /// The same camera, moved along the land to x.
    pub fn at_x(mut self, x: f32) -> Camera { self.x = x; self }

    /// View depth of a world point (distance along the camera's gaze).
    fn depth(&self, y: f32, z: f32) -> f32 { (z + self.back) * self.cos - (y - self.eye) * self.sin }

    /// How many screen half-heights one world unit spans at depth z (on the ground).
    pub fn scale_at(&self, z: f32) -> f32 { self.focal / self.depth(0.0, z).max(NEAR_Z) }

    /// Half the width of the view at depth z, in world units (for laying things across it).
    pub fn half_width_at(&self, z: f32, aspect: f32) -> f32 { aspect / self.scale_at(z) }

    /// A world point to sim screen units (x -aspect..aspect, y -1..1), or None if
    /// it is nearer than the near plane.
    pub fn project(&self, x: f32, y: f32, z: f32) -> Option<Vec2> {
        let d = self.depth(y, z);
        if d < NEAR_Z || z < NEAR_Z { return None; }
        let up = (y - self.eye) * self.cos + (z + self.back) * self.sin;
        Some(Vec2::new(self.focal * (x - self.x) / d, self.focal * up / d + self.shift))
    }
}

// ---------------------------------------------------------------- the slow pan

const PAN_CROSS: f32 = 450.0;   // at speed 1, something mid-stage takes this long to cross the screen (user: even slower than 5 min, once pines showed it)
const PAN_TURN_MEAN: f32 = 1200.0; // it turns about three times an hour (user, session 3)...
const PAN_TURN_SPAN: (f32, f32) = (360.0, 2400.0); // ...but never sooner than 6 min nor later than 40
const PAN_EASE: f32 = 25.0;        // the turn eases over a minute or so (time constant, s)

/// The camera's slow wander along the land.
#[derive(Clone, Copy, Debug)]
pub struct Pan { pub t: f32, pub x: f32, pub vel: f32, dir: f32, next_turn: f32, dice: u64 }

impl Default for Pan { fn default() -> Pan { Pan::new(0) } }

impl Pan {
    // roadmap: which way it sets off is a coin toss by the seed (session 3:
    // the user noticed it always started the same way). It turns now and
    // then: the gap to each turn is drawn from an exponential with mean
    // PAN_TURN_MEAN (so turns come about three an hour, at no set time),
    // held between PAN_TURN_SPAN. Starting from rest, the velocity eases
    // toward full speed in its direction (time constant PAN_EASE), so a turn
    // is a slow-down, a moment's hang, and a slow pick-up the other way.
    pub fn new(seed: u64) -> Pan {
        let mut p = Pan { t: 0.0, x: 0.0, vel: 0.0, dir: 1.0, next_turn: 0.0, dice: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1 };
        p.dir = if p.roll() < 0.5 { -1.0 } else { 1.0 };
        p.next_turn = p.gap();
        p
    }
    fn roll(&mut self) -> f32 {
        self.dice ^= self.dice << 13; self.dice ^= self.dice >> 7; self.dice ^= self.dice << 17;
        (self.dice >> 40) as f32 / (1u64 << 24) as f32
    }
    fn gap(&mut self) -> f32 { (-PAN_TURN_MEAN * self.roll().max(1e-6).ln()).clamp(PAN_TURN_SPAN.0, PAN_TURN_SPAN.1) }

    // roadmap: one step. Full speed is set as screen-crossings: the world
    // speed at which a point at STAGE_Z crosses the screen in PAN_CROSS
    // seconds, times the knob's ratio (0: hold still).
    pub fn step(&mut self, cam: &Camera, aspect: f32, ratio: f32, dt: f32) {
        self.t += dt;
        if self.t >= self.next_turn { self.dir = -self.dir; self.next_turn = self.t + self.gap(); }
        let full = 2.0 * cam.half_width_at(STAGE_Z, aspect) / PAN_CROSS * ratio.max(0.0);
        self.vel += (self.dir * full - self.vel) * (1.0 - (-dt / PAN_EASE).exp());
        self.x += self.vel * dt;
    }

    /// Held near `home` (the bears' den): past `reach` from it, heading away, it turns back (eased, as any turn).
    pub fn keep_near(&mut self, home: f32, reach: f32) {
        if (self.x - home) * self.dir > reach { self.dir = -self.dir; self.next_turn = self.t + self.gap(); }
    }

    /// Which way it's heading (or about to): -1 left, +1 right.
    pub fn heading(&self) -> f32 { self.dir }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_is_how_tall_a_mid_stage_elf_looks_and_the_framing_holds() {
        for zoom in [1.0 / 32.0, 1.0 / 24.0, 1.0 / 12.0, 1.0 / 8.0, 1.0 / 5.0, 1.0 / 3.0] {
            let cam = Camera::new(zoom, 0.62);
            let feet = cam.project(0.0, 0.0, STAGE_Z).unwrap();
            let head = cam.project(0.0, 1.0, STAGE_Z).unwrap();
            assert!(((head.y - feet.y) / 2.0 - zoom).abs() < 0.01 * zoom.max(0.1), "zoom {zoom}: {}", (head.y - feet.y) / 2.0);
            let foot = cam.project(0.0, 0.0, FOOT_Z).unwrap();
            assert!((foot.y - FOOT_Y).abs() < 1e-3, "the near ground meets the foot of the screen at zoom {zoom}");
            let far = cam.project(0.0, 0.0, 1e5).unwrap();
            assert!((far.y - 0.62).abs() < 0.01, "the horizon holds at zoom {zoom}: {}", far.y);
        }
    }

    #[test]
    fn an_elf_in_the_hills_is_about_a_third_the_size_of_one_mid_stage() {
        let cam = Camera::new(1.0 / 8.0, 0.62);
        let tall = |z: f32| cam.project(0.0, 1.0, z).unwrap().y - cam.project(0.0, 0.0, z).unwrap().y;
        let r = tall(STAGE_Z) / tall(STAGE_Z + 10.0);
        assert!(r > 2.6 && r < 3.4, "{r}");
        assert!(cam.project(0.0, 0.0, 2.0).unwrap().y < cam.project(0.0, 0.0, 6.0).unwrap().y, "walking away walks up the screen");
        assert_eq!(cam.project(0.0, 0.0, 0.1), None);
        let moved = cam.at_x(5.0);
        assert_eq!(moved.project(5.0, 0.0, 3.0).unwrap().x, 0.0, "a panned camera centres on its x");
        assert!(moved.project(0.0, 0.0, 2.0).unwrap().x < moved.project(0.0, 0.0, 8.0).unwrap().x, "near things slide past faster: parallax");
    }

    #[test]
    fn the_pan_sets_off_either_way_and_turns_about_three_times_an_hour() {
        let cam = Camera::new(1.0 / 8.0, 0.62);
        let a = 16.0 / 9.0;
        let full = 2.0 * cam.half_width_at(STAGE_Z, a) / PAN_CROSS;
        let mut starts = [0; 2];
        let (mut turns, mut hours) = (0, 0.0);
        for seed in 0..40u64 {
            let mut p = Pan::new(seed);
            starts[(p.heading() > 0.0) as usize] += 1;
            let mut was = p.heading();
            let mut last_vel = 0.0f32;
            for _ in 0..(3600 * 5) {
                p.step(&cam, a, 1.0, 1.0);
                if p.heading() != was { turns += 1; was = p.heading(); }
                assert!(p.vel.abs() <= full * 1.0001, "never faster than full speed");
                assert!((p.vel - last_vel).abs() <= 2.0 * full / PAN_EASE * 1.01, "eases, never jerks");
                last_vel = p.vel;
            }
            hours += 5.0;
        }
        let per_hour = turns as f32 / hours;
        assert!(starts[0] > 8 && starts[1] > 8, "sets off both ways across seeds: {starts:?}");
        assert!((2.4..3.6).contains(&per_hour), "about three turns an hour, not {per_hour:.2}");
        let mut still = Pan::default();
        still.step(&cam, a, 0.0, 10.0);
        assert_eq!(still.x, 0.0);
    }
}
