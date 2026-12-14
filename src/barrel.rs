// barrel — burn barrels in the foreground (user, session 2): funky fabric
// barrels with a hint of cylinder shading, a bit of fire and smoke, no more
// than a third of the screen tall, the nearest running off the bottom so only
// the top shows; close to the viewer, they sweep by faster than anything.
// Cold elves gather round them to warm up; huddles meet by the heat.
//
// Like the pines, the barrels are grown from the land's seed in cells along
// x, so a stretch of land always has the same barrels. Each fire flickers,
// throws the odd spark and sends up smoke that drifts downwind; it also
// lights its surroundings (the green applies the glow: it has the vertices).

#![allow(dead_code)]

use crate::camera::Camera;
use crate::draw::{GpuVertex, VertexBuffers};
use crate::fabric::{Cloth, Outfit};
use crate::ground::Ground;
use crate::sim::{Rng, Vec2};

const ROW: (f32, f32) = (0.85, 1.35);   // depth band: in front of the stage
// spacing (user: a barrel on screen about two-thirds of the time). The view at
// barrel depth is about 5.7 units wide, so one every CELL units, evenly with a
// little wobble, is in view about 5.7/8.5 of the time. (First tries were coin
// flips per cell: they bunched and left gaps a slow pan sat in for minutes.)
const CELL: f32 = 8.5;
const WOBBLE: f32 = 1.0;
pub const R: f32 = 0.2;                 // radius (world units; an elf is about 1 tall)
pub const H: f32 = 0.5;                 // height
const TILT: f32 = 0.32;                 // how round the rings look: the depth of an ellipse to its width
const SMOKE_EVERY: f32 = 0.35;          // seconds between puffs
const FLARE_FADE: f32 = 25.0;           // a coal's flare dies down over this
const SMOKE_LIFE: f32 = 4.5;
const SMOKE_RISE: f32 = 0.32;           // world units a second
const SMOKE_RGB: [f32; 3] = [0.22, 0.24, 0.30];
const HOOP_RGB: [f32; 3] = [0.06, 0.05, 0.06];
const INSIDE_RGB: [f32; 3] = [0.03, 0.02, 0.02];
// flame colours (the house rule caps every channel at 0.61: fire reads by contrast, not brightness)
const FLAME_OUT: [f32; 3] = [0.58, 0.16, 0.03];
const FLAME_MID: [f32; 3] = [0.61, 0.36, 0.05];
const FLAME_CORE: [f32; 3] = [0.61, 0.54, 0.26];
/// The warm light a fire casts (added to what's near it, scaled by flicker and falloff).
pub const GLOW_RGB: [f32; 3] = [0.27, 0.21, 0.14]; // warm white (user, session 3: "fire barrel warm white ambient light")

#[derive(Clone, Debug)]
struct Puff { x: f32, y: f32, z: f32, age: f32, seed: f32 }

#[derive(Clone, Debug)]
pub struct Barrel {
    pub id: u64,
    pub x: f32,
    pub z: f32,
    pub base: f32,
    cloth: Cloth,
    seed: u64,
    puffs: Vec<Puff>,
    next_puff: f32,
    pub flare: f32, // 0..1: someone's coal went in (user: "the burning coals of unhappiness"), fading
}

pub struct Barrels { seed: u64, pub all: Vec<Barrel>, clock: f32 }

impl Barrel {
    fn grow(seed: u64, cell: i64, ground: &Ground) -> Option<Barrel> {
        let mut r = Rng::new(seed ^ 0xBA_2E1 ^ (cell as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let x = (cell as f32 + 0.5) * CELL + WOBBLE * r.signed();
        let z = ROW.0 + (ROW.1 - ROW.0) * r.unit();
        // funky: a whole outfit's worth of cloth to choose from, any piece of it
        let o = Outfit::roll(r.fork());
        let cloth = match (r.unit() * 3.0) as u32 { 0 => o.coat, 1 => o.legs, _ => o.hat };
        Some(Barrel { id: cell as u64, x, z, base: ground.height(x, z), cloth, seed: r.fork(), puffs: Vec::new(), next_puff: 0.0, flare: 0.0 })
    }

    /// How bright the fire is now (0.75 .. 1.15, and up to half again flaring): three unrelated wobbles.
    pub fn flicker(&self, t: f32) -> f32 {
        let s = (self.seed % 97) as f32;
        (0.95 + 0.1 * (t * 7.3 + s).sin() + 0.06 * (t * 13.1 + 2.0 * s).sin() + 0.04 * (t * 23.7 + s).sin()) * (1.0 + 0.5 * self.flare)
    }

    /// Coal goes in: the fire flares (and a dark puff goes up).
    pub fn stoke(&mut self) {
        self.flare = 1.0;
        let f = self.fire();
        self.puffs.push(Puff { x: f[0], y: f[1] + 0.05, z: f[2], age: 0.4, seed: 7.0 });
    }

    /// The fire's heart, in the world: just above the rim.
    pub fn fire(&self) -> [f32; 3] { [self.x, self.base + H + 0.08, self.z] }

    fn step(&mut self, wind: f32, dt: f32) {
        self.flare = (self.flare - dt / FLARE_FADE).max(0.0);
        self.next_puff -= dt;
        if self.next_puff <= 0.0 {
            self.next_puff = SMOKE_EVERY;
            let f = self.fire();
            let k = self.puffs.len() as f32 + (self.seed % 13) as f32;
            self.puffs.push(Puff { x: f[0], y: f[1] + 0.12, z: f[2], age: 0.0, seed: k });
        }
        for p in &mut self.puffs {
            p.age += dt;
            p.y += SMOKE_RISE * dt;
            p.x += (0.45 * wind + 0.04 * (p.age * 1.3 + p.seed).sin()) * dt;
        }
        self.puffs.retain(|p| p.age < SMOKE_LIFE);
    }

    // roadmap: a point on the barrel (angle round it: 0 faces the viewer;
    // height up it) on the screen. A stage prop, like the elves and pines
    // (session 2, user: true perspective this near the lens made the rim a
    // huge tilted ellipse and cut the body off on a slant): its foot and its
    // size come from where it stands, then it's drawn as a clean cylinder
    // seen from a fixed gentle angle: every ring an ellipse as wide as the
    // body and TILT as tall, the front lower.
    fn at(&self, cam: &Camera, a: f32, y: f32) -> Option<Vec2> {
        let c = cam.project(self.x, self.base, self.z)?;
        let unit = (cam.project(self.x, self.base + 1.0, self.z)?.y - c.y).abs();
        let (s, co) = a.sin_cos();
        Some(Vec2::new(c.x + R * s * unit, c.y + y * unit - R * co * TILT * unit))
    }

    // roadmap: the body. The front half of the cylinder in vertical strips:
    // each strip's shade falls off toward the edges (the cylinder hint) with
    // a soft highlight left of centre (the light is upper left); the cloth's
    // weave laid over it (its u running round, v up); then the edges darkened
    // again over the weave; two dark hoops round it; an ink rim round all.
    // The top: the rim's ellipse, dark inside.
    pub fn draw_body(&self, geo: &mut VertexBuffers<GpuVertex, u32>, cam: &Camera, aspect: f32) {
        const N: usize = 14;
        let angle = |k: usize| -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * k as f32 / N as f32;
        let shade = |a: f32| { let c = a.cos(); (0.42 + 0.5 * c.powf(0.6) + 0.1 * (-(a + 0.45).powi(2) * 8.0).exp()).min(1.0) };
        // ink rim: the outline grown a touch
        let outline: Option<Vec<Vec2>> = (0..=N).map(|k| self.at(cam, angle(k), -0.01)).chain((0..=N).rev().map(|k| self.at(cam, angle(k), H + 0.015))).collect();
        let Some(outline) = outline else { return };
        let c = outline.iter().fold(Vec2::new(0.0, 0.0), |s, p| s.add(*p)).scale(1.0 / outline.len() as f32);
        let grown: Vec<Vec2> = outline.iter().map(|p| p.add(p.sub(c).norm().scale(0.006))).collect();
        poly(geo, aspect, &grown, [0.02, 0.015, 0.02, 1.0]);
        for k in 0..N {
            let (a0, a1) = (angle(k), angle(k + 1));
            let quad = [self.at(cam, a0, 0.0), self.at(cam, a1, 0.0), self.at(cam, a1, H), self.at(cam, a0, H)];
            let Some(q) = quad.iter().copied().collect::<Option<Vec<Vec2>>>() else { continue };
            let sh = shade(0.5 * (a0 + a1));
            let b = self.cloth.base;
            poly(geo, aspect, &q, [(b[0] * sh).min(0.61), (b[1] * sh).min(0.61), (b[2] * sh).min(0.61), 1.0]);
            // the weave: u round the barrel, v up it (in world units)
            for l in &self.cloth.passes() {
                let uv = |a: f32, y: f32| crate::fabric::Cloth::uv(l, Vec2::new(a * R, y));
                let uvs = [uv(a0, 0.0), uv(a1, 0.0), uv(a1, H), uv(a0, H)];
                let (g, ink) = l.inks(|c| c.map(|x| x * sh), 1.0);
                quad_uv(geo, aspect, &q, &uvs, g, ink, l.code);
            }
            // the edges again, over the weave
            let dark = (1.0 - sh).max(0.0) * 0.7;
            if dark > 0.02 { poly(geo, aspect, &q, [0.0, 0.0, 0.02, dark]); }
        }
        // hoops
        for y in [0.12 * H, 0.86 * H] {
            let band: Option<Vec<Vec2>> = (0..=N).map(|k| self.at(cam, angle(k), y - 0.012))
                .chain((0..=N).rev().map(|k| self.at(cam, angle(k), y + 0.012))).collect();
            if let Some(b) = band { strip_ring(geo, aspect, &b, [HOOP_RGB[0], HOOP_RGB[1], HOOP_RGB[2], 1.0]); }
        }
        // the top: the rim all the way round (the back half seen over the front), dark inside
        let rim: Option<Vec<Vec2>> = (0..32).map(|k| {
            let a = k as f32 / 32.0 * std::f32::consts::TAU;
            self.at(cam, a, H)
        }).collect();
        if let Some(rim) = rim {
            let rc = rim.iter().fold(Vec2::new(0.0, 0.0), |s, p| s.add(*p)).scale(1.0 / rim.len() as f32);
            let lip: Vec<Vec2> = rim.iter().map(|p| rc.add(p.sub(rc).scale(1.08))).collect();
            poly(geo, aspect, &lip, [HOOP_RGB[0], HOOP_RGB[1], HOOP_RGB[2], 1.0]);
            poly(geo, aspect, &rim, [INSIDE_RGB[0], INSIDE_RGB[1], INSIDE_RGB[2], 1.0]);
        }
    }

    // roadmap: the fire and smoke, drawn after the glow (they're the light).
    // Flames: a few tongues rising from inside the rim, each a curved
    // triangle whose height flickers on its own and leans downwind; three
    // nested passes (outer red, orange, a pale core). The odd spark above.
    // Smoke: puffs that grow as they rise and fade as they age.
    pub fn draw_fire(&self, geo: &mut VertexBuffers<GpuVertex, u32>, cam: &Camera, aspect: f32, t: f32, wind: f32) {
        let s = (self.seed % 101) as f32;
        let Some(c0) = cam.project(self.x, self.base, self.z) else { return };
        let Some(c1) = cam.project(self.x, self.base + 1.0, self.z) else { return };
        let unit = (c1.y - c0.y).abs();
        // the fire sits in the middle of the rim's ellipse
        let (Some(front), Some(back)) = (self.at(cam, 0.0, H), self.at(cam, std::f32::consts::PI, H)) else { return };
        let rim = front.add(back).scale(0.5);
        let tongues = 5;
        for (col, scale) in [(FLAME_OUT, 1.0), (FLAME_MID, 0.72), (FLAME_CORE, 0.42)] {
            for k in 0..tongues {
                let f = k as f32 / (tongues - 1) as f32 - 0.5;
                let base_x = rim.x + f * 1.4 * R * unit;
                let flick = 0.6 + 0.4 * (t * (6.0 + k as f32) + s + k as f32 * 1.7).sin().abs();
                let tall = (0.16 + 0.12 * (1.0 - 2.0 * f.abs())) * flick * scale * unit * (1.0 + 0.8 * self.flare);
                let half = 0.09 * R / 0.2 * scale * unit * (1.0 - 0.3 * f.abs());
                let lean = (0.35 * wind + 0.08 * (t * 3.0 + k as f32).sin()) * tall;
                let tip = Vec2::new(base_x + lean, rim.y + tall);
                let shape = [
                    Vec2::new(base_x - half, rim.y),
                    Vec2::new(base_x - 0.6 * half + 0.4 * lean, rim.y + 0.45 * tall),
                    tip,
                    Vec2::new(base_x + 0.6 * half + 0.6 * lean, rim.y + 0.5 * tall),
                    Vec2::new(base_x + half, rim.y),
                ];
                poly(geo, aspect, &shape, [col[0], col[1], col[2], 0.92]);
            }
        }
        // a spark now and then
        let spark_t = (t * 0.9 + s) % 1.0;
        if ((t * 0.9 + s) as u32 + self.seed as u32).is_multiple_of(3) {
            let p = Vec2::new(rim.x + 0.3 * R * unit * (s + t).sin() + 0.4 * wind * spark_t * unit, rim.y + (0.25 + 0.5 * spark_t) * unit);
            let r = 0.006 * unit;
            poly(geo, aspect, &[Vec2::new(p.x - r, p.y), Vec2::new(p.x, p.y + r), Vec2::new(p.x + r, p.y), Vec2::new(p.x, p.y - r)], [FLAME_CORE[0], FLAME_CORE[1], FLAME_CORE[2], 1.0 - spark_t]);
        }
        // smoke
        for p in &self.puffs {
            let Some(at) = cam.project(p.x, p.y, p.z) else { continue };
            let f = p.age / SMOKE_LIFE;
            let r = (0.05 + 0.22 * f) * unit;
            let alpha = 0.32 * (1.0 - f) * (f * 6.0).min(1.0);
            let ring: Vec<Vec2> = (0..12).map(|k| { let a = k as f32 / 12.0 * std::f32::consts::TAU; at.add(Vec2::new(r * a.cos(), 0.85 * r * a.sin())) }).collect();
            poly(geo, aspect, &ring, [SMOKE_RGB[0], SMOKE_RGB[1], SMOKE_RGB[2], alpha]);
        }
    }
}

impl Barrels {
    pub fn new(seed: u64) -> Barrels { Barrels { seed, all: Vec::new(), clock: 0.0 } }

    // roadmap: keep the barrels the camera can reach (cells overlapping the
    // view plus a margin, at the row's depth), nudged aside where `clear`
    // says a near pine stands; drop the rest (the same ones
    // regrow if the pan comes back). Step the smoke.
    pub fn update(&mut self, cam: &Camera, aspect: f32, ground: &Ground, wind: f32, dt: f32, clear: impl Fn(f32) -> bool) {
        self.clock += dt;
        let reach = cam.half_width_at(ROW.1, aspect) + 2.0;
        self.all.retain(|b| (b.x - cam.x).abs() < reach + CELL);
        let (c0, c1) = (((cam.x - reach) / CELL).floor() as i64, ((cam.x + reach) / CELL).ceil() as i64);
        for cell in c0..=c1 {
            if self.all.iter().any(|b| b.id == cell as u64) { continue; }
            // a near pine in the way: the barrel stands a little to one side instead
            if let Some(mut b) = Barrel::grow(self.seed, cell, ground) {
                if let Some(dx) = [0.0f32, 2.0, -2.0, 3.2, -3.2].into_iter().find(|dx| clear(b.x + dx)) {
                    b.x += dx;
                    b.base = ground.height(b.x, b.z);
                    self.all.push(b);
                }
            }
        }
        for b in &mut self.all { b.step(wind, dt); }
    }
}

// roadmap: the fire's light. Every vertex drawn so far from `from` on (but
// the flames themselves, in `skip`), near
// a fire on the screen, is warmed: GLOW_RGB added, scaled by the fire's
// flicker and a smooth falloff with screen distance (the reach is a few of
// the barrel's own heights, by its depth). Patterned layers are lit through
// their ground colour (their inks ride on top). Never past the house's 0.61.
pub fn glow(geo: &mut VertexBuffers<GpuVertex, u32>, from: usize, fires: &[(Vec2, f32, f32)], aspect: f32, skip: &[std::ops::Range<usize>]) {
    if fires.is_empty() { return; }
    for (k, v) in geo.vertices.iter_mut().enumerate().skip(from) {
        if skip.iter().any(|r| r.contains(&k)) { continue; } // the flames are the light, not lit
        if crate::draw::role::id(v.pattern) == crate::draw::pattern::CLOTH { continue; } // (as a layer's inks ride on top, unwarmed: woven cloth likewise)
        let p = Vec2::new(v.pos[0] * aspect, v.pos[1]);
        let mut warm = 0.0;
        for &(f, reach, strength) in fires {
            let d = p.sub(f).len() / reach;
            if d < 1.0 { let k = 1.0 - d; warm += strength * k * k; }
        }
        if warm > 0.0 {
            let cap = crate::draw::face::cap(v.pattern >> 24); // the paper's 0.61, a gleam's 0.85
            for c in 0..3 { v.color[c] = (v.color[c] + GLOW_RGB[c] * warm * v.color[3].max(0.25)).min(cap); }
        }
    }
}

fn poly(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ring: &[Vec2], color: [f32; 4]) {
    if ring.len() < 3 { return; }
    let c = ring.iter().fold(Vec2::new(0.0, 0.0), |s, p| s.add(*p)).scale(1.0 / ring.len() as f32);
    let base = geo.vertices.len() as u32;
    geo.vertices.push(GpuVertex::flat([c.x / aspect, c.y], color));
    for p in ring { geo.vertices.push(GpuVertex::flat([p.x / aspect, p.y], color)); }
    let n = ring.len() as u32;
    for k in 0..n { geo.indices.extend_from_slice(&[base, base + 1 + k, base + 1 + (k + 1) % n]); }
}

fn quad_uv(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, q: &[Vec2], uvs: &[[f32; 2]; 4], ground: [f32; 4], ink: [f32; 4], code: u32) { // ground: fabric::Layer::inks
    let base = geo.vertices.len() as u32;
    for (p, uv) in q.iter().zip(uvs) { geo.vertices.push(GpuVertex::patterned([p.x / aspect, p.y], ground, ink, *uv, code)); }
    geo.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

/// A band given as its lower edge left to right, then its upper edge right to left.
fn strip_ring(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ring: &[Vec2], color: [f32; 4]) {
    let n = ring.len() / 2;
    let base = geo.vertices.len() as u32;
    for p in ring { geo.vertices.push(GpuVertex::flat([p.x / aspect, p.y], color)); }
    for k in 0..(n as u32 - 1) {
        let (a, b) = (base + k, base + k + 1);
        let (c, d) = (base + 2 * n as u32 - 2 - k, base + 2 * n as u32 - 1 - k);
        geo.indices.extend_from_slice(&[a, b, c, a, c, d]);
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    fn cam_at(x: f32) -> Camera { Camera::new(1.0 / 8.0, crate::scene::horizon(0.0)).at_x(x) }

    #[test]
    fn barrels_regrow_the_same_stand_no_taller_than_a_third_of_the_screen() {
        let ground = Ground::stage(6, vec![]);
        let a = 16.0 / 9.0;
        let mut b = Barrels::new(6);
        let mut seen = Vec::new();
        for x in (0..60).map(|k| k as f32 * 3.0) {
            b.update(&cam_at(x), a, &ground, 0.2, 0.1, |_| true);
            for br in &b.all {
                if !seen.iter().any(|s: &(u64, f32)| s.0 == br.id) { seen.push((br.id, br.x)); }
                let cam = cam_at(x);
                let foot = cam.project(br.x, br.base, br.z).unwrap();
                let top = cam.project(br.x, br.base + H, br.z).unwrap();
                assert!((top.y - foot.y) <= 2.0 / 3.0 + 1e-3, "a barrel stands {:.2} of the screen tall", (top.y - foot.y) / 2.0);
            }
        }
        assert!(seen.len() >= 6, "barrels along the way: {}", seen.len());
        let mut again = Barrels::new(6);
        again.update(&cam_at(30.0), a, &ground, 0.0, 0.1, |_| true);
        for br in &again.all { assert!(seen.iter().any(|s| s.0 == br.id && (s.1 - br.x).abs() < 1e-6), "the same barrel regrows"); }
    }

    #[test]
    fn a_barrel_draws_finite_and_its_glow_warms_only_whats_near_within_the_house_limit() {
        let ground = Ground::stage(6, vec![]);
        let a = 16.0 / 9.0;
        let mut b = Barrels::new(2);
        let mut x = 0.0;
        while b.all.iter().all(|br| (br.x - x).abs() > 1.0) { x += 2.0; b.update(&cam_at(x), a, &ground, 0.3, 0.1, |_| true); }
        for _ in 0..60 { b.update(&cam_at(x), a, &ground, 0.3, 1.0 / 30.0, |_| true); }
        let cam = cam_at(x);
        let mut geo = VertexBuffers::new();
        for br in &b.all { br.draw_body(&mut geo, &cam, a); br.draw_fire(&mut geo, &cam, a, 3.0, 0.3); }
        assert!(!geo.indices.is_empty());
        assert!(geo.vertices.iter().all(|v| v.pos.iter().all(|c| c.is_finite()) && v.color.iter().take(3).all(|c| *c <= 0.61 + 1e-6)));
        // light: one fire mid-screen; a vertex near it warms, one far away doesn't
        let mut lit = VertexBuffers::new();
        lit.vertices.push(GpuVertex::flat([0.0, 0.0], [0.2, 0.2, 0.3, 1.0]));
        lit.vertices.push(GpuVertex::flat([0.9, 0.9], [0.2, 0.2, 0.3, 1.0]));
        glow(&mut lit, 0, &[(Vec2::new(0.0, 0.05), 0.5, 1.0)], a, &[]);
        assert!(lit.vertices[0].color[0] > 0.3 && lit.vertices[1].color[0] == 0.2);
    }
}
#[cfg(test)]
mod spacing_probe {
    use super::*;
    #[test] #[ignore]
    fn how_wide_is_the_view_down_front() {
        let a = 16.0 / 9.0;
        let cam = Camera::new(1.0 / 8.0, crate::scene::horizon(0.0));
        for z in [0.9f32, 1.1, 1.35, 1.6, 2.0] { println!("z {z}: view {:.2} units wide; a barrel is {:.0}% of the screen tall", 2.0 * cam.half_width_at(z, a), 100.0 * (cam.project(0.0, H, z).unwrap().y - cam.project(0.0, 0.0, z).unwrap().y) / 2.0); }
    }
}
