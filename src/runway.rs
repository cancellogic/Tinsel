// runway — the walking skeleton: Red, the blank and powerful test elf, struts
// the test runway over and over in the blue-hour snow. It proves the rig, the
// flop, the yaw snap, the walk cycle, routes, the camera and the zoom key
// together. One dorky elf doing a holiday fashion strut may also be the whole
// screen saver for a while, which is fine.
//
// No longer the default (session 2: green.rs is); kept as the rig's proving
// ground and for its tests.
#![allow(dead_code)]

use crate::camera::{Camera, Pan, STAGE_Z};
use crate::draw::{GpuVertex, VertexBuffers};
use crate::ground::{Bump, Ground};
use crate::feeling::Pad;
use crate::gait::{elf_pose, facing, test_runway, Gait, How, Leg, Walker};
use crate::genome::{Genome, EG};
use crate::pantin::{show_yaw, wrap, ELF};
use crate::puppet::{Paint, Puppet};
use crate::scene::{horizon, Prefs, Scene, Snowfall};
use crate::sim::Vec2;

const STEPS_PER_S: f32 = 1.8;  // a typical elf's steps per second
const STEP_LEN: f32 = 0.30;    // a typical step (world units, height 1)
const TURN_RATE: f32 = 3.5;    // rad/s while walking
const PIVOT_RATE: f32 = 5.0;   // rad/s turning on the spot
const OFFSTAGE_MAX: f32 = 4.5; // farther than this from centre, arrive and leave by fading instead
const FADE_LEN: f32 = 1.2;     // world units walked while fading
const LAP_REST: f32 = 2.0;     // seconds off stage between laps
const ZOOM_HOME: f32 = 1.0 / 8.0;

// the snowbank Red climbs (Climb legs): part of the land now
const BANK: Bump = Bump { x: 1.2, z: 5.0, rx: 0.55, rz: 0.45, h: 0.22, every: BANK_EVERY };
const BANK_EVERY: f32 = 6.0; // snowbanks repeat along the land, so a lap can always find one wherever the pan has got to
const NEAR_FLAKES: f32 = 0.45; // flakes at least this near fall in front of hills and elves

/// Red: all genes typical except the ones that make a strut.
pub fn red_genome() -> Genome {
    Genome::home()
        .with(EG::Sway, 0.85).with(EG::Counter, 0.75).with(EG::Line, 0.7).with(EG::Chin, 0.8)
        .with(EG::Bounce, 0.4).with(EG::Damp, 0.35).with(EG::RestP, 0.45).with(EG::RestD, 0.6)
        .with(EG::Poise, 0.9).with(EG::Regularity, 0.95).with(EG::Lean, 0.5).with(EG::Drive, -0.4)
}

pub fn red_paint() -> Paint {
    let r = |k: f32| [0.50 * k, 0.04 * k, 0.04 * k];
    Paint {
        front: [r(0.85), r(1.0), [0.58, 0.10, 0.08], r(0.78), r(0.95), r(0.95), r(0.82), r(0.82), r(0.72)],
        back: [0.30, 0.21, 0.12], // raw kraft card
        ink: [0.10, 0.012, 0.012],
        brass: [0.62, 0.43, 0.12],
    }
}

pub struct Runway {
    snow: Snowfall,
    ground: Ground,
    red: Puppet,
    gait: Gait,
    route: Vec<Leg>,
    leg: usize,
    leg_t: f32,
    walker: Walker,
    walk: f32,
    pose: f32,
    rest: f32,
    fades: (bool, bool), // this lap arrives / leaves by fading
    cam: Camera,
    zoom: f32,           // the Prefs ratio (1 = an eighth of the screen)
    pan: Pan,
    pan_ratio: f32,
    aspect: f32,
    star: Option<String>, // the cast elf walking in Red's place, as its file reads (None: Red)
    seed: u64,
}

impl Runway {
    pub fn new(aspect: f32, seed: u64) -> Runway {
        let genome = red_genome();
        let mood = Pad::new(genome.get(EG::RestP), genome.get(EG::RestA), genome.get(EG::RestD));
        let gait = genome.gait().moody(mood);
        let mut red = Puppet::new(&ELF, genome, red_paint(), Vec2::new(0.0, STAGE_Z));
        red.cut_seed = seed;
        let mut r = Runway {
            snow: Snowfall::new(aspect, seed), ground: Ground::stage(seed, vec![BANK]), red, gait, route: Vec::new(), leg: 0, leg_t: 0.0,
            walker: Walker::new(seed), walk: 0.0, pose: 0.0, rest: 0.0, fades: (false, false),
            cam: Camera::new(ZOOM_HOME, horizon(0.0)), zoom: 1.0, pan: Pan::default(), pan_ratio: 1.0, aspect, star: None, seed,
        };
        r.new_lap();
        r
    }

    // roadmap: the off-stage point at depth z on one side: just past the
    // screen's edge (where the camera's view ends, plus an elf's width), unless
    // that is farther than OFFSTAGE_MAX from centre (a small zoom shows a wide
    // stage), in which case the elf stops there and fades.
    fn offstage(&self, z: f32, dir: f32) -> (f32, bool) {
        let edge = self.cam.half_width_at(z, self.aspect) + 0.5;
        if edge > OFFSTAGE_MAX { (self.cam.x + dir * OFFSTAGE_MAX, true) } else { (self.cam.x + dir * edge, false) }
    }

    // roadmap: a lap is the test runway laid down where the camera is now:
    // its legs shifted along x so its climb meets the nearest snowbank (they
    // repeat every BANK_EVERY), its start just off stage left at the first
    // leg's depth, its end just off stage right (that end keeps moving with the
    // camera while Red walks the last leg, so a pan never strands her).
    fn new_lap(&mut self) {
        self.route = test_runway();
        let anchor = (self.cam.x / BANK_EVERY).round() * BANK_EVERY;
        for leg in &mut self.route { leg.to.x += anchor; }
        let first_z = self.route[0].to.y;
        let (x0, fade_in) = self.offstage(first_z, -1.0);
        let last = self.route.len() - 1;
        let (x1, fade_out) = self.offstage(self.route[last].to.y, 1.0);
        self.route[last].to.x = x1;
        self.fades = (fade_in, fade_out);
        let start = Vec2::new(x0, first_z + 0.5);
        self.red.at = start;
        self.red.yaw = facing(start, self.route[0].to, How::Strut).unwrap_or(0.0);
        self.leg = 0;
        self.leg_t = 0.0;
        self.red.fade = if fade_in { 0.0 } else { 1.0 };
    }

    fn turn_toward(&mut self, target: f32, rate: f32, dt: f32) -> bool {
        let d = wrap(target - self.red.yaw);
        let max = rate * dt;
        self.red.yaw = wrap(self.red.yaw + d.clamp(-max, max));
        d.abs() < 0.03
    }

    // roadmap: follow the route. A walking leg turns toward its heading
    // (Backward faces away from it) while stepping along it at the gait's speed;
    // Pose holds the power pose for its seconds; Pivot turns on the spot toward
    // the next leg's heading with little steps. The walk cycle advances only
    // while feet move. Arriving and leaving fade when the stage is too wide.
    fn follow(&mut self, dt: f32) {
        if self.leg >= self.route.len() {
            self.rest -= dt;
            if self.rest <= 0.0 { self.new_lap(); }
            return;
        }
        let Leg { to, how } = self.route[self.leg];
        self.leg_t += dt;
        let steps = STEPS_PER_S * self.gait.cadence;
        let (mut walking, mut posing) = (false, false);
        let done = match how {
            How::Strut | How::Backward | How::Climb => {
                walking = true;
                if let Some(f) = facing(self.red.at, to, how) { self.turn_toward(f, TURN_RATE, dt); }
                let speed = STEP_LEN * self.gait.stride * steps * self.walker.jitter().tempo.min(1.3);
                let d = to.sub(self.red.at);
                let step = (speed * dt).min(d.len());
                self.red.at = self.red.at.add(d.norm().scale(step));
                d.len() - step < 1e-3
            }
            How::Pose(secs) => { posing = true; self.leg_t >= secs }
            How::Pivot => {
                let next = self.route.get(self.leg + 1).map(|l| (l.to, l.how));
                match next.and_then(|(t, h)| facing(self.red.at, t, h)) {
                    Some(f) => { walking = true; self.turn_toward(f, PIVOT_RATE, dt) }
                    None => true,
                }
            }
        };
        let k = 1.0 - (-6.0 * dt).exp();
        self.walk += ((walking as u8 as f32) - self.walk) * k;
        let pace = if matches!(how, How::Pivot) { 0.6 } else { 1.0 };
        self.walker.advance(&self.gait, steps * pace, self.walk, dt);
        self.pose += ((posing as u8 as f32) - self.pose) * (1.0 - (-4.0 * dt).exp());
        // fades: in over the first FADE_LEN of the first leg, out over the last of the last
        let last = self.route.len() - 1;
        if self.fades.0 && self.leg == 0 {
            self.red.fade = (self.red.fade + dt * STEP_LEN * steps / FADE_LEN).min(1.0);
        }
        if self.leg == last {
            let z = self.route[last].to.y;
            self.route[last].to.x = self.offstage(z, 1.0).0;
        }
        if self.fades.1 && self.leg == last {
            let left = to.sub(self.red.at).len();
            self.red.fade = (left / FADE_LEN).min(1.0);
        }
        self.red.lift = self.ground.height(self.red.at.x, self.red.at.y);
        if done {
            self.leg += 1;
            self.leg_t = 0.0;
            if self.leg >= self.route.len() { self.rest = LAP_REST; }
        }
    }
}

impl Scene for Runway {
    fn set_prefs(&mut self, prefs: &Prefs) {
        self.snow.set_prefs(prefs);
        self.zoom = prefs.zoom.clamp(0.1, 10.0);
        self.pan_ratio = prefs.pan.max(0.0);
        self.red.strings = if prefs.strings { 1.0 } else { 0.0 };
        self.cam = Camera::new(ZOOM_HOME * self.zoom, self.cam.horizon).at_x(self.pan.x);
    }

    // roadmap: until crowds exist, the first cast elf on stage walks the
    // runway in Red's place (no cast: Red). A change of walker swaps the
    // puppet where it stands: same spot, heading, fade and strings, a fresh
    // gait from its genes and resting mood. The same elf again is no change.
    fn set_cast(&mut self, cast: &[crate::design::ElfDesign]) {
        let want = cast.first().map(|d| d.render(0));
        if want == self.star { return; }
        let (genome, mut p) = match cast.first() {
            Some(d) => (d.genome.clone(), d.puppet(self.red.at)),
            None => {
                let mut p = Puppet::new(&ELF, red_genome(), red_paint(), self.red.at);
                p.cut_seed = self.seed;
                (red_genome(), p)
            }
        };
        let mood = Pad::new(genome.get(EG::RestP), genome.get(EG::RestA), genome.get(EG::RestD));
        self.gait = genome.gait().moody(mood);
        p.yaw = self.red.yaw;
        p.fade = self.red.fade;
        p.lift = self.red.lift;
        p.strings = self.red.strings;
        self.red = p;
        self.star = want;
    }

    fn update(&mut self, now: f32, dt: f32) {
        self.snow.update(now, dt);
        self.pan.step(&self.cam, self.aspect, self.pan_ratio, dt);
        self.cam = Camera::new(ZOOM_HOME * self.zoom, horizon(now)).at_x(self.pan.x);
        self.snow.set_drift(-self.pan.vel * self.cam.scale_at(2.0));
        self.follow(dt);
        let side = show_yaw(self.red.yaw, self.red.side).sin().abs();
        let p = elf_pose(self.walker.phase, &self.gait, side, self.walk, self.pose, self.walker.jitter());
        self.red.root = Vec2::new(p.root_dx, p.root_dy);
        self.red.root_tilt = p.root_tilt;
        self.red.aims.copy_from_slice(&p.aims);
        self.red.twist = p.twist;
        // everything light rides the snow's wind: the breeze, plus any gust passing her
        let w = self.snow.weather();
        let here = self.cam.project(self.red.at.x, 0.5, self.red.at.y).unwrap_or(Vec2::new(0.0, 0.0));
        let wind = w.wind.x * 0.6 + w.gust_at(here).x * 0.8;
        self.red.step(dt, wind);
    }

    // roadmap: painter's order, far to near: the sky, the far flakes, the land
    // behind Red, Red, the land in front of her, the near flakes over all.
    fn draw(&self, now: f32, aspect: f32, geo: &mut VertexBuffers<GpuVertex, u32>) {
        self.snow.draw_sky(now, geo);
        self.snow.draw_flakes(aspect, geo, 0.0, NEAR_FLAKES);
        let z = self.red.at.y;
        self.ground.draw_range(geo, &self.cam, aspect, z, f32::MAX);
        if self.red.fade > 0.0 { self.red.draw(geo, &self.cam, aspect); }
        self.ground.draw_range(geo, &self.cam, aspect, f32::MIN, z);
        self.snow.draw_flakes(aspect, geo, NEAR_FLAKES, 1.01);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // roadmap: run whole laps at 30 fps; Red must visit every leg, come back
    // around, never leave the ground plane's sane range, and draw finite.
    #[test]
    fn red_walks_the_whole_runway_and_comes_round_again() {
        for zoom in [1.0 / 3.375, 1.0, 3.375] {
            let a = 16.0 / 9.0;
            let mut r = Runway::new(a, 5);
            r.set_prefs(&Prefs { zoom, pan: 3.375, ..Prefs::default() }); // the knob's fastest pan: laps must still finish
            r.new_lap();
            let (mut now, mut laps, mut was) = (0.0f32, 0, 0usize);
            let mut most_leg = 0;
            while now < 120.0 && laps < 2 {
                now += 1.0 / 30.0;
                r.update(now, 1.0 / 30.0);
                most_leg = most_leg.max(r.leg);
                if r.leg < was { laps += 1; }
                was = r.leg;
                assert!(r.red.at.x.is_finite() && r.red.yaw.is_finite());
                if r.leg == 0 && r.leg_t < 0.05 {
                    let edge = r.cam.half_width_at(r.red.at.y, a) + 1.0;
                    assert!((r.red.at.x - r.cam.x).abs() <= edge.min(OFFSTAGE_MAX + 1.0), "each lap starts just off the panned stage");
                }
            }
            assert!(laps >= 1, "zoom {zoom}: a lap finishes within two minutes (reached leg {most_leg})");
            let mut g = VertexBuffers::new();
            r.draw(now, a, &mut g);
            assert!(g.vertices.iter().all(|v| v.pos.iter().chain(v.color.iter()).all(|x| x.is_finite())));
        }
    }

    #[test]
    fn a_cast_elf_takes_reds_place_and_hands_it_back() {
        let a = 16.0 / 9.0;
        let mut r = Runway::new(a, 5);
        for i in 0..600 { r.update(i as f32 / 60.0, 1.0 / 60.0); }
        let at = r.red.at;
        let elf = crate::design::ElfDesign::roll(31, 2.0);
        r.set_cast(std::slice::from_ref(&elf));
        assert!(r.red.face.is_some() && r.red.at.sub(at).len() < 1e-6, "swapped where she stood");
        r.red.face.as_mut().unwrap().fond = 0.7; // a later identical push must not reset the elf
        r.set_cast(std::slice::from_ref(&elf));
        assert_eq!(r.red.face.as_ref().unwrap().fond, 0.7);
        for i in 600..4200 {
            r.update(i as f32 / 60.0, 1.0 / 60.0);
            assert!(r.red.at.x.is_finite() && r.red.yaw.is_finite());
        }
        let mut g = VertexBuffers::new();
        r.draw(70.0, a, &mut g);
        assert!(!g.indices.is_empty());
        r.set_cast(&[]);
        assert!(r.red.face.is_none(), "Red is back, blank as ever");
    }

    #[test]
    fn red_stands_on_the_land_and_the_bank_lifts_her() {
        let r = Runway::new(16.0 / 9.0, 5);
        assert!(r.ground.height(BANK.x, BANK.z) - r.ground.height(BANK.x, 3.0) > 0.15);
    }
}

#[cfg(test)]
mod probe {
    use super::*;
    #[test]
    #[ignore]
    fn probe_walk() {
        let mut r = Runway::new(16.0 / 9.0, 7);
        let mut now = 0.0;
        for k in 0..(30 * 14) {
            now += 1.0 / 30.0;
            r.update(now, 1.0 / 30.0);
            if k % 15 == 0 {
                println!("{:5.1}s leg {} yaw {:5.2} aims {:?}\n        swing {:?}", now, r.leg, r.red.yaw,
                    r.red.aims.iter().map(|a| (a * 100.0).round() / 100.0).collect::<Vec<_>>(),
                    r.red.swing_angles().iter().map(|a| (a * 100.0).round() / 100.0).collect::<Vec<_>>());
            }
        }
    }
}
