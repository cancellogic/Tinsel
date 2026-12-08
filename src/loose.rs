// loose — things lying about the slope, or on their way there: fumbled
// baubles, dropped mittens, scarves the wind took (user, session 2: "baubles
// in snow get picked up or kicked away. We can't all be graceful"; "lost
// scarf blown by wind into tree garland").
//
// A loose thing is airborne (falling, or a scarf fluttering downwind) or
// resting on the snow. Baubles bounce and roll downhill; mittens skid and
// stop; a scarf drifts on the wind and lands, unless it crosses a pine first,
// where it snags as garland (the green does the snagging: it knows the pines).
// Walkers kick what's in their way, or pick it up if they've room for it.

use crate::draw::{GpuVertex, VertexBuffers};
use crate::camera::Camera;
use crate::ground::{far_snow, haze, Ground};
use crate::sim::{Rng, Vec2};
use crate::wear::{Garment, Kind};

#[derive(Clone, Debug)]
pub enum What {
    Bauble([f32; 3]),
    Garment(Garment),
    Coal, // a gift's lump, dropped where there was no fire to throw it on
}

#[derive(Clone, Debug)]
pub struct Loose {
    pub id: u64,
    pub what: What,
    pub at: [f32; 3],   // world: x, height, z
    pub vel: [f32; 3],
    pub flying: bool,
    pub kick_cd: f32,   // a moment after a kick before it can be kicked again
    pub spin: f32,      // how it lies (radians), turned by kicks
    pub unwanted: bool, // let go on purpose (the scarf it chose not to keep): nobody climbs for it
    pub still: f32,     // seconds it's lain on the snow undisturbed (no kick, no flight): the snow buries it in time
}

// roadmap: buried (found by the eight-hour soak, session 3: in the bears'
// yard, with no elves to pick things up and the camera tethered to the den,
// fallen baubles piled up without end, ~40 an hour). Whatever lies
// undisturbed for BURY_AFTER is snowed over across BURY_FOR (drawn fading
// into the snow's colour) and then gone. A kick or a flight starts it over.
pub const BURY_AFTER: f32 = 1800.0;
pub const BURY_FOR: f32 = 120.0;

const G_BAUBLE: f32 = 3.5;   // the stage's gravity
const G_MITTEN: f32 = 2.6;   // a mitten flutters a little
const G_SCARF: f32 = 0.32;   // a scarf mostly sails (user, session 3: finer than silk)
const SCARF_SINK: f32 = 0.15; // ...settling toward this gentle sink (beyond what its weight adds) between gusts
const SCARF_LIFT: f32 = 0.9;  // a gust lifts a flying scarf (up, per unit of wind)...
const SCARF_SWOOP: f32 = 0.6; // ...and it swoops: slow loops up and down, and a drift in depth
const RELIFT_GUST: f32 = 0.22; // a gust stronger than this may pick a lying scarf up again...
const RELIFT_RATE: f32 = 0.9;  // ...this readily (per second, per unit of wind over the line)
const DRAG_SCARF: f32 = 1.6; // ...matching the wind's speed this fast (1/s)
pub const SCARF_RIDE: f32 = 2.2; // how fast the wind carries it, per unit of wind
const FRICTION: [f32; 3] = [1.2, 4.5, 6.0]; // rolling bauble, skidding mitten, lying scarf (1/s)
const DOWNHILL: f32 = 2.5;   // a resting bauble rolls down the slope this readily
const BOUNCE: f32 = 0.35;

impl Loose {
    pub fn kind(&self) -> Option<Kind> { match &self.what { What::Garment(g) => Some(g.kind), _ => None } }
    pub fn is_bauble(&self) -> bool { matches!(self.what, What::Bauble(_)) }
    /// How far the snow has covered it: 0 not at all, 1 gone.
    pub fn buried(&self) -> f32 { ((self.still - BURY_AFTER) / BURY_FOR).clamp(0.0, 1.0) }
    fn sort(&self) -> usize { match (&self.what, self.kind()) { (What::Coal, _) => 1, (_, None) => 0, (_, Some(Kind::Mitten)) | (_, Some(Kind::Hat)) | (_, Some(Kind::Cap)) | (_, Some(Kind::Socks)) => 1, (_, Some(Kind::Scarf)) => 2 } }
    fn radius(&self) -> f32 { match self.sort() { 0 => crate::pine::BAUBLE_R, 1 => 0.05, _ => 0.04 } }

    // roadmap: one step. Flying: gravity by what it is (a scarf barely
    // falls, and is dragged toward the wind's speed, with a flutter); on
    // reaching the snow a bauble bounces (once or twice), anything else
    // lands. Resting: friction slows it (baubles roll far, scarves don't),
    // a bauble rolls down the slope (the land's gradient), and gusts nudge
    // everything along a little.
    /// One step; true if a gust just picked it up off the snow.
    pub fn step(&mut self, ground: &Ground, wind: f32, clock: f32, dt: f32) -> bool {
        self.kick_cd = (self.kick_cd - dt).max(0.0);
        let speed = (self.vel[0] * self.vel[0] + self.vel[1] * self.vel[1] + self.vel[2] * self.vel[2]).sqrt();
        if self.flying || speed > 0.3 { self.still = 0.0; } else { self.still += dt; } // a gust's nudge doesn't dig it out; a kick does
        let floor = ground.height(self.at[0], self.at[2]) + self.radius() * 0.5;
        if self.flying {
            let g = [G_BAUBLE, G_MITTEN, G_SCARF][self.sort()];
            self.vel[1] -= g * dt;
            if self.sort() == 2 {
                // roadmap: a scarf on the wind: dragged toward the wind's speed, lifted by
                // the gust's strength, looping slowly up and down (its swoop) with a
                // quick flutter on top, and drifting a little in depth
                let flutter = 0.5 * (clock * 5.0 + self.id as f32).sin();
                let swoop = SCARF_SWOOP * (clock * 1.3 + self.id as f32 * 0.7).sin();
                // gusts lift it in pulses (strong ones only): enough to carry it up and on, never to hold it up for good
                let pulse = (clock * 0.45 + self.id as f32 * 1.3).sin().max(0.0);
                let lift = SCARF_LIFT * (wind.abs() - RELIFT_GUST).max(0.0) * pulse;
                // drag works up and down too: it settles toward a gentle sink, rising only while a swoop or a gust carries it
                let want = [SCARF_RIDE * wind, -SCARF_SINK + 0.25 * flutter + swoop + lift, 0.35 * (clock * 0.6 + self.id as f32).sin()];
                self.vel[0] += (want[0] - self.vel[0]) * (1.0 - (-DRAG_SCARF * dt).exp());
                self.vel[1] += (want[1] - self.vel[1]) * (1.0 - (-DRAG_SCARF * dt).exp());
                self.vel[2] += (want[2] - self.vel[2]) * (1.0 - (-0.8 * dt).exp());
                self.spin += 3.0 * flutter * dt;
            }
            for d in 0..3 { self.at[d] += self.vel[d] * dt; }
            if self.at[1] <= floor {
                self.at[1] = floor;
                if self.sort() == 0 && self.vel[1] < -0.6 {
                    self.vel[1] = -self.vel[1] * BOUNCE;
                } else {
                    self.flying = false;
                    self.vel[1] = 0.0;
                }
            }
        } else {
            if self.sort() == 0 {
                let e = 0.05;
                let gx = (ground.height(self.at[0] + e, self.at[2]) - ground.height(self.at[0] - e, self.at[2])) / (2.0 * e);
                let gz = (ground.height(self.at[0], self.at[2] + e) - ground.height(self.at[0], self.at[2] - e)) / (2.0 * e);
                self.vel[0] -= DOWNHILL * gx * dt;
                self.vel[2] -= DOWNHILL * gz * dt;
            }
            // a gust nudges what lies on the snow (user: enough to see it go a little faster than the pan)
            let nudge = [0.35, 0.12, 0.5][self.sort()];
            self.vel[0] += nudge * wind * dt;
            let keep = (-FRICTION[self.sort()] * dt).exp();
            self.vel[0] *= keep;
            self.vel[2] *= keep;
            if self.vel[0].abs() + self.vel[2].abs() < 0.004 { self.vel[0] = 0.0; self.vel[2] = 0.0; }
            self.at[0] += self.vel[0] * dt;
            self.at[2] += self.vel[2] * dt;
            self.at[1] = ground.height(self.at[0], self.at[2]) + self.radius() * 0.5;
            if self.sort() == 0 { self.spin += (self.vel[0] / self.radius()) * dt; }
            // a strong gust may pick a lying scarf up again (by its own little dice, so no rng here)
            if self.sort() == 2 && wind.abs() > RELIFT_GUST && self.kick_cd <= 0.0 {
                let beat = (clock * 30.0).floor();
                let dice = ((beat * 12.9898 + self.id as f32 * 78.233).sin() * 43758.547).fract().abs();
                if dice < RELIFT_RATE * (wind.abs() - RELIFT_GUST) * dt {
                    self.flying = true;
                    self.vel = [SCARF_RIDE * wind * 0.6, 0.7 + 0.8 * wind.abs(), 0.0];
                    self.kick_cd = 1.0;
                    return true;
                }
            }
        }
        false
    }

    /// A kick from a walker heading `dir` (on the ground plane): off it goes, a
    /// bauble with a little hop, a mitten skidding, a scarf barely stirring.
    pub fn kick(&mut self, dir: Vec2, rng: &mut Rng) {
        let d = dir.norm();
        let (speed, hop) = [(1.6, 0.7), (1.0, 0.3), (0.35, 0.0)][self.sort()];
        let s = speed * (0.7 + 0.6 * rng.unit());
        let side = 0.4 * rng.signed();
        self.vel = [(d.x - side * d.y) * s, hop * (0.6 + 0.8 * rng.unit()), (d.y + side * d.x) * s];
        self.flying = hop > 0.0;
        self.kick_cd = 0.6;
        self.spin += rng.signed();
    }

    // roadmap: draw it, hazed with depth like everything else: a bauble is
    // a ball (rim, glass, glint); a mitten lies on its side (palm and thumb
    // in its cloth); a scarf is a wavy strip, flapping as it flies and lying
    // in loose folds once down. Upright projection, as the puppets.
    /// `gleam`: the shine look is on (a bauble gleams now and then: draw::gleam).
    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, cam: &Camera, aspect: f32, clock: f32, gleam: bool, shop: &crate::livery::PaintShop) {
        let far = far_snow();
        let hz = (haze(self.at[2]) * 0.9).max(self.buried()); // snowed over: into the snow's colour
        let tint = |c: [f32; 3], k: f32| [c[0] * k * (1.0 - hz) + far[0] * hz, c[1] * k * (1.0 - hz) + far[1] * hz, c[2] * k * (1.0 - hz) + far[2] * hz, 1.0];
        let Some(base) = cam.project(self.at[0], self.at[1], self.at[2]) else { return };
        let Some(up) = cam.project(self.at[0], self.at[1] + 1.0, self.at[2]) else { return };
        let unit = (up.y - base.y).abs(); // screen units per world unit here
        let ink = [0.03, 0.02, 0.02];
        match &self.what {
            What::Bauble(c) => {
                let r = crate::pine::BAUBLE_R * unit;
                let ctr = Vec2::new(base.x, base.y + r * 0.6);
                disc(geo, aspect, ctr, r * 1.3, r * 1.3, tint(ink, 1.0));
                disc(geo, aspect, ctr, r, r, tint(shop.ink(crate::livery::PinePart::Baubles, *c), 0.9)); // tinted as the pines' baubles are
                let (s, co) = self.spin.sin_cos();
                let glint = ctr.add(Vec2::new(-0.35 * r * co, 0.35 * r * s.abs()));
                disc(geo, aspect, glint, r * 0.28, r * 0.28, tint([0.55, 0.55, 0.52], 1.0));
                if gleam { crate::draw::gleam(geo, aspect, [glint.x, glint.y], 2.4 * r, crate::draw::gleam_now(self.at[0] * 7.0 + self.at[2] * 3.0, clock) * (1.0 - 0.9 * hz)); }
            }
            What::Coal => {
                let r = 0.045 * unit;
                let ctr = Vec2::new(base.x, base.y + r * 0.5);
                disc(geo, aspect, ctr, r * 1.15, r * 0.8, tint([0.02, 0.02, 0.025], 1.0));
                disc(geo, aspect, ctr.add(Vec2::new(-0.3 * r, 0.2 * r)), r * 0.35, r * 0.25, tint([0.12, 0.12, 0.14], 1.0));
            }
            What::Garment(g) if g.kind == Kind::Scarf => {
                let n = 10;
                let len = 0.36 * unit;
                let w = 0.045 * unit;
                let (s, co) = self.spin.sin_cos();
                let along = Vec2::new(co, 0.25 * s);
                let across = Vec2::new(-along.y, along.x).norm();
                let flap = if self.flying { 0.25 } else { 0.08 };
                let pts: Vec<Vec2> = (0..n).map(|k| {
                    let f = k as f32 / (n - 1) as f32 - 0.5;
                    let wave = flap * len * (f * 9.0 + clock * if self.flying { 9.0 } else { 0.0 } + self.id as f32).sin();
                    base.add(along.scale(f * len)).add(across.scale(wave)).add(Vec2::new(0.0, w))
                }).collect();
                strip(geo, aspect, &pts, w * 1.3, tint(ink, 1.0));
                strip(geo, aspect, &pts, w, tint(g.cloth.base, 0.9));
                // its bands, a few across it
                if let Some(l) = g.cloth.layers.first() {
                    for k in (1..n - 1).step_by(2) {
                        let band: Vec<Vec2> = vec![pts[k], pts[k + 1]];
                        strip(geo, aspect, &band, w * 0.9, tint([l.ink[0], l.ink[1], l.ink[2]], 0.9));
                    }
                }
            }
            What::Garment(g) if g.kind == Kind::Hat => {
                // a hat in the snow: a cone tipped over on its side, pompom and all, turning as it tumbles
                let r = 0.06 * unit;
                let (sn, cs) = self.spin.sin_cos();
                let lean = if cs >= 0.0 { 1.0 } else { -1.0 };
                let brim = Vec2::new(base.x - lean * r * 0.9, base.y + r * 0.55);
                let tip = Vec2::new(base.x + lean * r * 1.3, base.y + r * (0.45 + 0.35 * sn.abs()));
                let across = Vec2::new(0.0, r * 0.55);
                for (grow, col) in [(0.012 * unit, tint(ink, 1.0)), (0.0, tint(g.cloth.base, 0.9))] {
                    let ring = [brim.add(across).add(Vec2::new(-lean * grow, grow)), tip.add(Vec2::new(lean * grow, 0.0)), brim.sub(across).add(Vec2::new(-lean * grow, -grow))];
                    let b0 = geo.vertices.len() as u32;
                    for p in ring { geo.vertices.push(GpuVertex::flat([p.x / aspect, p.y], col)); }
                    geo.indices.extend_from_slice(&[b0, b0 + 1, b0 + 2]);
                }
                disc(geo, aspect, tip, r * 0.32, r * 0.32, tint(ink, 1.0));
                disc(geo, aspect, tip, r * 0.24, r * 0.24, tint(crate::fabric::CREAM, 0.95));
            }
            What::Garment(g) if g.kind == Kind::Cap => {
                // a baseball cap in the snow: crown up, bill out
                let r = 0.05 * unit;
                let lean = if self.spin.cos() >= 0.0 { 1.0 } else { -1.0 };
                let crown = Vec2::new(base.x, base.y + r * 0.35);
                let bill = Vec2::new(base.x + lean * r * 1.1, base.y + r * 0.1);
                disc(geo, aspect, bill, r * 0.75, r * 0.26, tint(ink, 1.0));
                disc(geo, aspect, crown, r * 1.05, r * 0.72, tint(ink, 1.0));
                disc(geo, aspect, bill, r * 0.62, r * 0.16, tint(g.cloth.base, 0.75));
                disc(geo, aspect, crown, r * 0.9, r * 0.6, tint(g.cloth.base, 0.9));
            }
            What::Garment(g) if g.kind == Kind::Socks => {
                // a pair of socks: a leg and a foot, two of them
                let r = 0.04 * unit;
                for (dx, k) in [(-0.4f32, 0.8f32), (0.4, 0.92)] {
                    let leg = Vec2::new(base.x + dx * r, base.y + r * 0.9);
                    let foot = Vec2::new(base.x + dx * r + r * 0.5, base.y + r * 0.25);
                    disc(geo, aspect, leg, r * 0.45, r * 0.9, tint(ink, 1.0));
                    disc(geo, aspect, foot, r * 0.75, r * 0.36, tint(ink, 1.0));
                    disc(geo, aspect, leg, r * 0.34, r * 0.8, tint(g.cloth.base, k));
                    disc(geo, aspect, foot, r * 0.64, r * 0.26, tint(g.cloth.base, k));
                }
            }
            What::Garment(g) => {
                let r = 0.045 * unit;
                let (s, _) = self.spin.sin_cos();
                let ctr = Vec2::new(base.x, base.y + r * 0.45);
                let thumb = ctr.add(Vec2::new(r * 0.9 * if s >= 0.0 { 1.0 } else { -1.0 }, r * 0.15));
                disc(geo, aspect, thumb, r * 0.55, r * 0.4, tint(ink, 1.0));
                disc(geo, aspect, ctr, r * 1.25, r * 0.7, tint(ink, 1.0));
                disc(geo, aspect, thumb, r * 0.42, r * 0.28, tint(g.cloth.base, 0.9));
                disc(geo, aspect, ctr, r * 1.1, r * 0.55, tint(g.cloth.base, 0.9));
            }
        }
    }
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

/// A strip of width `w` along a polyline.
fn strip(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, pts: &[Vec2], w: f32, color: [f32; 4]) {
    if pts.len() < 2 { return; }
    let base = geo.vertices.len() as u32;
    for (k, p) in pts.iter().enumerate() {
        let d = pts[(k + 1).min(pts.len() - 1)].sub(pts[k.saturating_sub(1)]).norm();
        let n = d.perp().scale(0.5 * w);
        geo.vertices.push(GpuVertex::flat([(p.x + n.x) / aspect, p.y + n.y], color));
        geo.vertices.push(GpuVertex::flat([(p.x - n.x) / aspect, p.y - n.y], color));
    }
    for k in 0..(pts.len() as u32 - 1) {
        let i = base + 2 * k;
        geo.indices.extend_from_slice(&[i, i + 1, i + 2, i + 1, i + 3, i + 2]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fabric::{Cloth, RED};
    use crate::wear::Owner;

    fn item(what: What, at: [f32; 3], flying: bool) -> Loose { Loose { id: 1, what, at, vel: [0.0; 3], flying, kick_cd: 0.0, spin: 0.0, unwanted: false, still: 0.0 } }

    #[test]
    fn a_kicked_bauble_hops_rolls_and_stops_and_a_scarf_sails_downwind() {
        let ground = Ground::stage(3, vec![]);
        let mut rng = Rng::new(5);
        let mut b = item(What::Bauble(RED), [0.0, ground.height(0.0, 4.0), 4.0], false);
        b.kick(Vec2::new(1.0, 0.0), &mut rng);
        assert!(b.flying, "a little hop");
        for _ in 0..600 { b.step(&ground, 0.0, 0.0, 1.0 / 60.0); }
        assert!(b.at[0] > 0.4 && !b.flying, "kicked along, and down again: {:?}", b.at);
        let still = b.at;
        for _ in 0..600 { b.step(&ground, 0.0, 0.0, 1.0 / 60.0); }
        let moved = ((b.at[0] - still[0]).powi(2) + (b.at[2] - still[2]).powi(2)).sqrt();
        assert!(moved < 0.6, "it comes to rest (or nearly: slopes): {moved}");
        let scarf = Garment { kind: Kind::Scarf, cloth: Cloth::plain(RED), length: 0.3, owner: Owner(2) };
        let mut s = item(What::Garment(scarf), [0.0, ground.height(0.0, 4.0) + 0.7, 4.0], true);
        for _ in 0..90 { s.step(&ground, 0.8, 0.0, 1.0 / 60.0); }
        assert!(s.at[0] > 0.8 && s.flying, "a scarf sails downwind a good while: {:?}", s.at);
        // it comes down in the end (and in a gale like this one, a gust may pick it up again: session 3)
        let mut landed = false;
        let mut clock = 0.0;
        for _ in 0..1800 { clock += 1.0 / 60.0; s.step(&ground, 0.8, clock, 1.0 / 60.0); landed |= !s.flying; }
        assert!(landed, "and lands");
    }
}
