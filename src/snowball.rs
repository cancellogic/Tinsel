// snowball — the odd snowball (user, session 2: the squad "seem a bit too
// diligent and charming"). Snow piles grow with the land like the pines (a
// mound with a few balls ready), giving nearby elves the idea; a thrown ball
// flies in an arc and hits an elf (a burst of snow, a flinch, a glare), a
// pine (a puff, and maybe a bauble knocked loose), or the snow (a splat).
// Who throws at whom, and what they feel about it, is the green's business.

#![allow(dead_code)]

use crate::camera::Camera;
use crate::draw::{GpuVertex, VertexBuffers};
use crate::ground::{far_snow, haze, Ground};
use crate::sim::{Rng, Vec2};

const ROW: (f32, f32) = (1.8, 7.0);  // piles lie on the stage, among the elves
const CELL: f32 = 6.0;
const CHANCE: f32 = 0.45;
pub const BALL_R: f32 = 0.065; // a little big for a snowball, so it reads in flight
const G: f32 = 3.5;                   // the stage's gravity
const SPLAT_LIFE: f32 = 0.6;
const SNOW_RGB: [f32; 3] = [0.50, 0.53, 0.59];
const SHADE_RGB: [f32; 3] = [0.30, 0.33, 0.42];

#[derive(Clone, Debug)]
pub struct Pile { pub id: u64, pub x: f32, pub z: f32, pub base: f32, pub balls: u8, pub age: f32, pub spent_for: f32, pub grown: bool }

// roadmap: piles fade (user, session 3: "empty piles should fade away likely, and thirty minute old ones should fade
// out too"). A pile is spent once it's empty or PILE_LIFE old (balls added to it make it new again); spent, it
// melts into the snow over PILE_FADE and is no use to anyone from its first moment spent. A pile the land grew
// (`grown`: one per cell, full again when the pan comes back) stays in the list, gone, while the camera can
// reach it, so it isn't grown again at once; any other pile (a gift's, a scattered snow-bear's) is dropped.
pub const PILE_LIFE: f32 = 1800.0;
pub const PILE_FADE: f32 = 120.0;

impl Pile {
    pub fn new(id: u64, x: f32, z: f32, base: f32, balls: u8) -> Pile { Pile { id, x, z, base, balls, age: 0.0, spent_for: 0.0, grown: false } }
    /// Balls to be had: not empty, not melting away.
    pub fn has_balls(&self) -> bool { self.balls > 0 && self.spent_for == 0.0 }
    /// How far it's melted: 0 whole, 1 gone.
    pub fn fade(&self) -> f32 { (self.spent_for / PILE_FADE).clamp(0.0, 1.0) }
    /// Balls added: a fresh pile again.
    pub fn add(&mut self, n: u8) { self.balls = (self.balls + n).min(6); self.age = 0.0; self.spent_for = 0.0; }
}

#[derive(Clone, Debug)]
pub struct Ball { pub at: [f32; 3], pub vel: [f32; 3], pub thrower: u64, pub target: u64, pub volley: u8, pub age: f32 }

#[derive(Clone, Debug)]
pub struct Splat { pub at: [f32; 3], pub age: f32, pub seed: u32 }

pub struct Snowballs {
    seed: u64,
    pub piles: Vec<Pile>,
    pub flying: Vec<Ball>,
    pub splats: Vec<Splat>,
}

/// What a flying ball met this step.
pub enum Hit { Ground([f32; 3]), Thing([f32; 3]) }

impl Ball {
    // roadmap: aim. A ball from `from` to land at `to` after a flight time
    // that grows with the distance (a lob for far throws), plus the
    // thrower's error: a random miss up to `wobble` world units at the target.
    pub fn thrown(from: [f32; 3], to: [f32; 3], wobble: f32, rng: &mut Rng, thrower: u64, target: u64, volley: u8) -> Ball {
        let to = [to[0] + wobble * rng.signed(), to[1] + 0.5 * wobble * rng.signed(), to[2] + 0.5 * wobble * rng.signed()];
        let d = ((to[0] - from[0]).powi(2) + (to[2] - from[2]).powi(2)).sqrt();
        let t = (d / 3.2).clamp(0.35, 1.1);
        let vel = [(to[0] - from[0]) / t, (to[1] - from[1] + 0.5 * G * t * t) / t, (to[2] - from[2]) / t];
        Ball { at: from, vel, thrower, target, volley, age: 0.0 }
    }

    pub fn step(&mut self, dt: f32) {
        self.vel[1] -= G * dt;
        for d in 0..3 { self.at[d] += self.vel[d] * dt; }
        self.age += dt;
    }
}

impl Snowballs {
    pub fn new(seed: u64) -> Snowballs { Snowballs { seed, piles: Vec::new(), flying: Vec::new(), splats: Vec::new() } }

    // roadmap: keep the piles the camera can reach (cells along x, like the
    // pines: the same land grows the same piles, full again when the pan
    // comes back); move the splats along to their end.
    pub fn update(&mut self, cam: &Camera, aspect: f32, ground: &Ground, dt: f32) {
        let reach = cam.half_width_at(ROW.1, aspect) + 3.0;
        self.piles.retain(|p| (p.x - cam.x).abs() < reach + CELL);
        let (c0, c1) = (((cam.x - reach) / CELL).floor() as i64, ((cam.x + reach) / CELL).ceil() as i64);
        for cell in c0..=c1 {
            if self.piles.iter().any(|p| p.id == cell as u64) { continue; }
            let mut r = Rng::new(self.seed ^ 0x5_0BA1 ^ (cell as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
            if r.unit() >= CHANCE { continue; }
            let x = (cell as f32 + 0.15 + 0.7 * r.unit()) * CELL;
            let z = ROW.0 + (ROW.1 - ROW.0) * r.unit();
            self.piles.push(Pile { grown: true, ..Pile::new(cell as u64, x, z, ground.height(x, z), 3 + (r.unit() * 4.0) as u8) });
        }
        for p in &mut self.piles {
            p.age += dt;
            if p.balls == 0 || p.age > PILE_LIFE { p.spent_for += dt; }
        }
        self.piles.retain(|p| p.grown || p.fade() < 1.0);
        for s in &mut self.splats { s.age += dt; }
        self.splats.retain(|s| s.age < SPLAT_LIFE);
    }

    pub fn splat(&mut self, at: [f32; 3]) {
        let seed = (at[0] * 97.0 + at[2] * 31.0) as i32 as u32;
        self.splats.push(Splat { at, age: 0.0, seed });
    }
}

fn tint(c: [f32; 3], z: f32, k: f32, a: f32) -> [f32; 4] {
    let hz = haze(z) * 0.9;
    let far = far_snow();
    [c[0] * k * (1.0 - hz) + far[0] * hz, c[1] * k * (1.0 - hz) + far[1] * hz, c[2] * k * (1.0 - hz) + far[2] * hz, a]
}

fn disc(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, c: Vec2, rx: f32, ry: f32, color: [f32; 4]) {
    let base = geo.vertices.len() as u32;
    geo.vertices.push(GpuVertex::flat([c.x / aspect, c.y], color));
    for k in 0..=14 {
        let a = k as f32 / 14.0 * std::f32::consts::TAU;
        geo.vertices.push(GpuVertex::flat([(c.x + rx * a.cos()) / aspect, c.y + ry * a.sin()], color));
    }
    for k in 1..=14u32 { geo.indices.extend_from_slice(&[base, base + k, base + k + 1]); }
}

/// Screen units per world unit at a point (height scale), and the point on screen.
fn here(cam: &Camera, at: [f32; 3]) -> Option<(Vec2, f32)> {
    let p = cam.project(at[0], at[1], at[2])?;
    let q = cam.project(at[0], at[1] + 1.0, at[2])?;
    Some((p, (q.y - p.y).abs()))
}

impl Pile {
    // roadmap: a low mound of snow (a flattened dome, shaded underneath),
    // with its balls stacked in a little pyramid on top: a row of three, two
    // over them, one on top, as many as are left.
    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, cam: &Camera, aspect: f32) {
        let a = 1.0 - self.fade(); // melting into the snow
        if a <= 0.0 { return; }
        let Some((c, unit)) = here(cam, [self.x, self.base, self.z]) else { return };
        let (w, h) = (0.32 * unit, 0.07 * unit);
        disc(geo, aspect, Vec2::new(c.x, c.y + 0.2 * h), w * 1.05, h * 1.1, tint(SHADE_RGB, self.z, 1.0, a));
        disc(geo, aspect, Vec2::new(c.x - 0.04 * w, c.y + 0.45 * h), w * 0.95, h * 0.9, tint(SNOW_RGB, self.z, 0.95, a));
        let r = BALL_R * unit;
        let mut left = self.balls as i32;
        for (row, count) in [(0, 3), (1, 2), (2, 1)] {
            for k in 0..count {
                if left <= 0 { return; }
                left -= 1;
                let x = c.x + (k as f32 - (count as f32 - 1.0) * 0.5) * 2.05 * r;
                let y = c.y + h + r + row as f32 * 1.7 * r;
                disc(geo, aspect, Vec2::new(x, y), r * 1.15, r * 1.15, tint(SHADE_RGB, self.z, 0.8, a));
                disc(geo, aspect, Vec2::new(x - 0.12 * r, y + 0.1 * r), r, r, tint(SNOW_RGB, self.z, 1.0, a));
            }
        }
    }
}

impl Ball {
    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, cam: &Camera, aspect: f32) {
        let Some((c, unit)) = here(cam, self.at) else { return };
        let r = BALL_R * unit;
        disc(geo, aspect, c, r * 1.25, r * 1.25, tint(SHADE_RGB, self.at[2], 0.7, 1.0));
        disc(geo, aspect, Vec2::new(c.x - 0.15 * r, c.y + 0.15 * r), r, r, tint(SNOW_RGB, self.at[2], 1.05, 1.0));
    }
}

impl Splat {
    // roadmap: a burst: a few lumps flying out from where it struck, falling a
    // little, shrinking and fading over SPLAT_LIFE.
    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, cam: &Camera, aspect: f32) {
        let Some((c, unit)) = here(cam, self.at) else { return };
        let f = self.age / SPLAT_LIFE;
        for k in 0..7u32 {
            let a = (k as f32 + (self.seed % 7) as f32 * 0.3) / 7.0 * std::f32::consts::TAU;
            let reach = (0.08 + 0.03 * ((self.seed >> k) & 1) as f32) * unit * f.sqrt();
            let p = Vec2::new(c.x + reach * a.cos(), c.y + reach * a.sin().max(-0.3) - 0.12 * unit * f * f);
            let r = 0.022 * unit * (1.0 - 0.6 * f);
            disc(geo, aspect, p, r, r, tint(SNOW_RGB, self.at[2], 1.0, 1.0 - f));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_aimed_ball_arrives_where_it_was_thrown() {
        let mut rng = Rng::new(3);
        for d in [1.0f32, 3.0, 6.0] {
            let to = [d, 0.7, 4.0];
            let mut b = Ball::thrown([0.0, 0.8, 4.0], to, 0.0, &mut rng, 1, 2, 0);
            let mut closest = f32::MAX;
            for _ in 0..240 {
                b.step(1.0 / 120.0);
                closest = closest.min(((b.at[0] - to[0]).powi(2) + (b.at[1] - to[1]).powi(2)).sqrt());
            }
            assert!(closest < 0.04, "a ball thrown {d} away comes within {closest:.3} of its mark");
        }
    }

    #[test]
    fn the_same_land_grows_the_same_piles() {
        let ground = Ground::stage(4, vec![]);
        let cam = Camera::new(1.0 / 8.0, crate::scene::horizon(0.0));
        let (mut a, mut b) = (Snowballs::new(4), Snowballs::new(4));
        a.update(&cam, 16.0 / 9.0, &ground, 0.1);
        b.update(&cam.at_x(40.0), 16.0 / 9.0, &ground, 0.1);
        b.update(&cam, 16.0 / 9.0, &ground, 0.1);
        let key = |s: &Snowballs| { let mut v: Vec<(u64, i32)> = s.piles.iter().map(|p| (p.id, (p.x * 1000.0) as i32)).collect(); v.sort(); v };
        assert!(!a.piles.is_empty());
        assert_eq!(key(&a), key(&b));
    }
}

#[cfg(test)]
mod pile_tests {
    use super::*;

    #[test]
    fn empty_and_old_piles_melt_away_and_the_lands_own_stay_gone_while_in_reach() {
        let cam = Camera::new(16.0 / 9.0, 0.0);
        let ground = Ground::stage(5, Vec::new());
        let mut s = Snowballs::new(9);
        s.update(&cam, 16.0 / 9.0, &ground, 0.1);
        let grown = s.piles.len();
        assert!(grown > 0, "the land grows piles");
        s.piles.push(Pile::new(7_000_000, 0.0, 3.0, 0.0, 4)); // a gift's
        s.piles[0].balls = 0; // the first one emptied in a fight
        for _ in 0..(10 * 60) { s.update(&cam, 16.0 / 9.0, &ground, 0.25); } // ten minutes on
        assert!(s.piles[0].fade() >= 1.0 && !s.piles[0].has_balls(), "an empty pile melts within PILE_FADE");
        assert!(s.piles.iter().find(|p| p.id == 7_000_000).is_some_and(|p| p.has_balls() && p.fade() == 0.0), "a fresh gift pile is still there");
        for _ in 0..(30 * 60 * 4) { s.update(&cam, 16.0 / 9.0, &ground, 0.25); } // half an hour more
        assert!(!s.piles.iter().any(|p| p.id == 7_000_000), "an old gift pile melts and is dropped");
        assert_eq!(s.piles.len(), grown, "the land's own stay in the list, gone, and aren't grown again while in reach");
        assert!(s.piles.iter().all(|p| !p.has_balls()), "every pile here is old now: no balls to be had");
        let mut p = Pile::new(1, 0.0, 3.0, 0.0, 0);
        p.spent_for = 50.0;
        p.add(2);
        assert!(p.has_balls() && p.fade() == 0.0 && p.age == 0.0, "balls added: a fresh pile");
    }
}
