// green_snowfolk — a puppet made of snow, marching a few steps in the
// snowfall (user, session 3: first "elves in the snow with the Johnson
// effect"; a few point-light flakes got lost in the snow, which trains the
// eye to ignore white dots; then "an obvious puppet with snow dots and
// transparent elsewhere", marching; then "the snow elf (and other snow
// animal puppets) should appear marching the sky view from time to time as
// well"). A child of the green.
//
// A hidden puppet walks and snow settles on it: a few hundred flakes, each
// fixed to a place on it, so the whole figure shows as snow and the rest is
// clear. An elf's flakes ride its paper cards (Puppet::card_samples); an
// animal's ride the triangles it's drawn with (sampled by area, carried as
// they move). Each flake drifts in from the falling snow at its own moment
// and settles; at the end each lets go at its own moment and falls on.
//
// Two places it walks: on the elves' green, an elf, across the near snow,
// in depth with the world; and on the aurora yard's screen, an elf, a bear,
// a reindeer or a penguin, across the sky itself among the falling snow,
// drawn with the near snow. Never announced.

use super::*;
use crate::gait::{elf_pose, walks, Gait, Walker};
use crate::pantin::{show_yaw, ARM_L, ARM_R, ELF, LEG_L, LEG_R};
use crate::puppet::{Paint, Puppet};

const EVERY: (f32, f32) = (150.0, 360.0);       // between walkers
const FIRST: f32 = 60.0;
const RETRY: f32 = 10.0;                        // no clear depth just now: look again this soon
const LIFE: (f32, f32) = (11.0, 15.0);          // seconds it's about...
const SETTLE: (f32, f32) = (0.6, 2.8);          // ...each flake settling on over this stretch of the start (its own moment)...
const SETTLE_FOR: f32 = 1.2;                    // ...taking this long...
const LIFT: (f32, f32) = (2.5, 0.4);            // ...and letting go this long before the end, down to this
const FLAKES: usize = 340;                      // snow on it
const SCATTER: f32 = 0.35;                      // how far off (screen units) a flake starts or ends, and...
const FALL: f32 = 0.09;                         // ...falls (screen units a second) before and after
const PACE: f32 = 0.45;                         // world units a second across the stage (an unhurried walk)
const DEPTH: (f32, f32) = (1.8, 3.4);           // where on the stage it walks (near: big)
const CLEAR: f32 = 0.8;                         // no real elf this near its depth (it mustn't be hidden by, or taken for, one)
const FACING: f32 = 0.25;                       // an elf's turn from facing us (rad), the way it walks
const ARM_SWING: f32 = 1.3;                     // how wide an elf's arms swing (rad either way: they stop at 2.9)
const LEG_KICK: f32 = 0.6;                      // how high its legs kick (they stop at 1.1)
const NEAR: f32 = 0.55;                         // its flakes drawn as the nearer snow's
const SKY_TALL: (f32, f32) = (0.32, 0.46);      // in the sky: its height (screen units)...
const SKY_Y: (f32, f32) = (-0.1, 0.45);         // ...where its middle walks...
const SKY_PACE: f32 = 0.11;                     // ...and how fast across (screen units a second)

enum Body { Elf { p: Puppet, wk: Walker, gait: Gait }, Bear(crate::bear::Bear), Deer(crate::deer::Deer), Penguin(crate::penguin::Penguin) }

#[derive(Clone, Copy)]
enum Place { Card(u8, f32, f32), Tri(u32, f32, f32) } // on a card (u, v); or in a triangle (two barycentric weights)

struct Flake { place: Place, off: Vec2, on_at: f32, off_at: f32, twinkle: f32 }

/// Where it walks: in the world (the green), or across the sky (its middle's height, start, scale from its own frame).
#[derive(Clone, Copy)]
enum Spot { Ground, Sky { y: f32, x0: f32, k: f32, frame: (f32, f32, f32) } } // frame: its own picture's feet, middle and scale, fixed at the start (an arm overhead mustn't shrink it)

pub(super) struct SnowWalker { body: Body, pub(super) born: f32, life: f32, dir: f32, flakes: Vec<Flake>, spot: Spot, tris: usize }

pub(super) struct SnowFolk { pub(super) now: Option<SnowWalker>, pub(super) next: f32 }

impl SnowFolk {
    pub(super) fn new() -> SnowFolk { SnowFolk { now: None, next: FIRST } }
}

/// The camera an animal or a sky walker is drawn through, out of sight: a plain one, the puppet four ahead.
fn own_cam() -> crate::camera::Camera { crate::camera::Camera::new(1.0, 0.0) }
const OWN_AT: Vec2 = Vec2 { x: 0.0, y: 4.0 };

impl Body {
    /// Its triangles as drawn through its own camera (an animal's flakes ride these).
    fn drawn(&self) -> VertexBuffers<GpuVertex, u32> {
        let mut geo = VertexBuffers::new();
        let cam = own_cam();
        match self { Body::Bear(b) => b.draw(&mut geo, &cam, 1.0, crate::livery::PaintShop::stock_ref()), Body::Deer(d) => d.draw(&mut geo, &cam, 1.0, crate::livery::PaintShop::stock_ref()), Body::Penguin(p) => p.draw(&mut geo, &cam, 1.0, crate::livery::PaintShop::stock_ref()), Body::Elf { p, .. } => p.draw(&mut geo, &cam, 1.0) }
        geo
    }
}

// roadmap: places by area over a drawing's triangles: each triangle's
// screen area summed, n picks along that running total, each a point inside
// its triangle (two barycentric weights, folded back in if they overshoot).
fn tri_places(geo: &VertexBuffers<GpuVertex, u32>, n: usize, rng: &mut Rng) -> Vec<Place> {
    let v = |i: u32| Vec2::new(geo.vertices[i as usize].pos[0], geo.vertices[i as usize].pos[1]);
    let areas: Vec<f32> = geo.indices.chunks(3).map(|t| { let (a, b, c) = (v(t[0]), v(t[1]), v(t[2])); 0.5 * (b.sub(a).x * c.sub(a).y - b.sub(a).y * c.sub(a).x).abs() }).collect();
    let total: f32 = areas.iter().sum();
    if total <= 0.0 { return Vec::new(); }
    (0..n).map(|_| {
        let mut r = rng.unit() * total;
        let mut k = 0;
        while k + 1 < areas.len() && r > areas[k] { r -= areas[k]; k += 1; }
        let (mut s, mut t) = (rng.unit(), rng.unit());
        if s + t > 1.0 { s = 1.0 - s; t = 1.0 - t; }
        Place::Tri(k as u32, s, t)
    }).collect()
}

impl Green {
    // roadmap: the snow folk, each step. On the elves' green: its time come
    // and none about, an elf at a near depth no real elf is near (none clear:
    // look again in RETRY), a little to the side it walks from. On the aurora
    // yard's screen: an elf, a bear, a reindeer or a penguin, across the sky.
    // Its flakes placed (an elf's on its cards, an animal's over its drawn
    // triangles), each with its own moment to settle and let go, a scatter and
    // a twinkle. Each step it walks on: an elf marching (the march gait's
    // pose with its arms and legs swung wider, in time), an animal at its own
    // walk; on the green across the stage at PACE (in the sky its picture
    // crosses at SKY_PACE). Done, it's gone (its flakes fallen on).
    pub(super) fn tend_snowfolk(&mut self, dt: f32) {
        let sky = self.yard == Yard::Aurora;
        if self.yard != Yard::Elves && !sky { return; }
        let now = self.now;
        if self.snowfolk.now.is_none() {
            self.snowfolk.next -= dt;
            if self.snowfolk.next > 0.0 { return; }
            let dir = if self.rng.unit() < 0.5 { 1.0 } else { -1.0 };
            let (body, spot) = if sky {
                let r = self.rng.unit();
                let body = if r < 0.4 { self.snow_elf(Vec2::new(OWN_AT.x, OWN_AT.y), dir) } else { self.snow_animal(r, dir) };
                // it gathers out of the snow where it is, so it needn't come on from the edge: its walk's middle somewhere across the sky
                let x0 = (self.aspect - 0.5).max(0.0) * self.rng.signed() - dir * SKY_PACE * 0.5 * (LIFE.0 + LIFE.1) * 0.5;
                (body, Spot::Sky { y: SKY_Y.0 + (SKY_Y.1 - SKY_Y.0) * self.rng.unit(), x0, k: SKY_TALL.0 + (SKY_TALL.1 - SKY_TALL.0) * self.rng.unit(), frame: (0.0, 0.0, 1.0) })
            } else {
                // a depth no real elf is near (none clear this time: try again shortly, not a whole wait later; a crowded
                // green kept it away for good: user, session 3, "I haven't seen Flaky yet")
                let zs: Vec<f32> = (0..12).map(|_| DEPTH.0 + (DEPTH.1 - DEPTH.0) * self.rng.unit()).collect();
                let Some(z) = zs.into_iter().find(|z| self.elves.iter().all(|e| (e.p.at.y - z).abs() > CLEAR)) else { self.snowfolk.next = RETRY; return };
                let hw = self.cam.half_width_at(z, self.aspect);
                let at = Vec2::new(self.cam.x - dir * (0.25 + 0.2 * self.rng.unit()) * hw, z);
                (self.snow_elf(at, dir), Spot::Ground)
            };
            self.snowfolk.next = EVERY.0 + (EVERY.1 - EVERY.0) * self.rng.unit();
            let life = LIFE.0 + (LIFE.1 - LIFE.0) * self.rng.unit();
            let (places, tris) = match &body {
                Body::Elf { p, .. } => (p.card_samples(FLAKES, &mut self.rng).into_iter().map(|(i, u, v)| Place::Card(i, u, v)).collect(), 0),
                _ => { let g = body.drawn(); (tri_places(&g, FLAKES, &mut self.rng), g.indices.len()) }
            };
            let flakes = places.into_iter().map(|place| Flake {
                place,
                off: Vec2::new(SCATTER * self.rng.signed(), SCATTER * (0.3 + 0.7 * self.rng.unit())),
                on_at: SETTLE.0 + (SETTLE.1 - SETTLE.0) * self.rng.unit(),
                off_at: life - (LIFT.1 + (LIFT.0 - LIFT.1) * self.rng.unit()),
                twinkle: 10.0 * self.rng.unit(),
            }).collect();
            let mut w = SnowWalker { body, born: now, life, dir, flakes, spot, tris };
            let pts: Vec<Vec2> = self.snowfolk_own(&w).into_iter().flatten().collect();
            if let (Spot::Sky { k, frame, .. }, false) = (&mut w.spot, pts.is_empty()) {
                let (lo, hi) = pts.iter().fold((f32::MAX, f32::MIN), |m, p| (m.0.min(p.y), m.1.max(p.y)));
                *frame = (lo, pts.iter().map(|p| p.x).sum::<f32>() / pts.len() as f32, *k / (hi - lo).max(1e-3));
            }
            self.snowfolk.now = Some(w);
            self.tally.snowfolk += 1;
        }
        let wind = self.snow.weather().wind.x;
        let ground = matches!(self.snowfolk.now.as_ref().map(|w| w.spot), Some(Spot::Ground));
        let Some(w) = self.snowfolk.now.as_mut() else { return };
        if now - w.born > w.life { self.snowfolk.now = None; return; }
        match &mut w.body {
            Body::Elf { p, wk, gait } => {
                wk.advance(gait, 1.6 * gait.cadence, 1.0, dt);
                let side = show_yaw(p.yaw, p.side).sin().abs();
                let pose = elf_pose(wk.phase, gait, side, 1.0, 0.0, wk.jitter());
                p.root = Vec2::new(pose.root_dx, pose.root_dy);
                p.root_tilt = pose.root_tilt;
                p.aims.copy_from_slice(&pose.aims);
                // roadmap: a march (user, session 3: "swing arms and legs like
                // they have broken walk cycles maybe"; then "maybe 'marching' is
                // a better description"). Over the march gait's own pose, on its
                // own beat: each arm swung wide with the opposite leg kicked
                // high, the other pair the other way (the same signs as
                // elf_pose's own swing, so it's its stride made bigger).
                let swing = wk.phase.sin();
                p.aims[LEG_L as usize] += LEG_KICK * swing;
                p.aims[LEG_R as usize] -= LEG_KICK * swing;
                p.aims[ARM_L as usize] -= ARM_SWING * swing;
                p.aims[ARM_R as usize] += ARM_SWING * swing;
                p.twist = pose.twist;
                if ground {
                    p.at.x += w.dir * PACE * dt;
                    p.lift = self.ground.height(p.at.x, p.at.y);
                }
                p.step(dt, wind * 0.6);
            }
            Body::Bear(b) => b.step(dt),
            Body::Deer(d) => d.step(dt),
            Body::Penguin(p) => p.step(dt),
        }
        // an animal drawn with other triangles now (a penguin, just stood, sheds its arrival's): its flakes laid again
        // over the new ones, each keeping its own moments
        if !matches!(w.body, Body::Elf { .. }) {
            let g = w.body.drawn();
            if g.indices.len() != w.tris {
                w.tris = g.indices.len();
                for (f, place) in w.flakes.iter_mut().zip(tri_places(&g, FLAKES, &mut self.rng)) { f.place = place; }
            }
        }
    }

    /// An elf to make of snow: the plainest elf, marching, turned mostly toward us the way it walks.
    fn snow_elf(&mut self, at: Vec2, dir: f32) -> Body {
        const INK: [f32; 3] = [0.3, 0.3, 0.3]; // never drawn: only the snow on it is seen
        let paint = Paint { front: [INK; 9], back: INK, ink: INK, brass: INK };
        let mut p = Puppet::new(&ELF, crate::genome::Genome::home(), paint, at);
        p.yaw = dir * FACING; // turned mostly toward us: a paper elf's cards face front, its limbs swing out beside it
        Body::Elf { p, wk: Walker::new(self.rng.below(1 << 20) as u64), gait: walks::MARCH }
    }

    /// An animal to make of snow, side-on and walking (a bear, a reindeer, or now and then a penguin; `r` picks).
    fn snow_animal(&mut self, r: f32, dir: f32) -> Body {
        let half = std::f32::consts::FRAC_PI_2;
        if r < 0.62 {
            let mut b = crate::bear::Bear::new(0, OWN_AT, &mut self.rng);
            b.yaw = dir * half;
            b.speed = crate::bear::AMBLE;
            b.snap_pose();
            Body::Bear(b)
        } else if r < 0.86 {
            let mut d = crate::deer::Deer::new(0, OWN_AT, dir, false, &mut self.rng);
            d.speed = 0.7;
            Body::Deer(d)
        } else {
            let mut p = crate::penguin::Penguin::new(0, OWN_AT, &mut self.rng);
            p.yaw = dir * half;
            p.speed = 0.4;
            p.tilt = 0.0; // up on its feet (a new penguin arrives on its belly)
            p.tilt_to = 0.0;
            for _ in 0..20 { p.step(0.1); } // settled on its feet before it's measured
            Body::Penguin(p)
        }
    }

    /// Where the snow folk is in depth (for drawing among the rest), if one's about on the ground.
    pub(super) fn snowfolk_z(&self) -> Option<f32> {
        self.snowfolk.now.as_ref().and_then(|w| match (&w.body, w.spot) { (Body::Elf { p, .. }, Spot::Ground) => Some(p.at.y), _ => None })
    }
    /// Whether it's in the sky this time (drawn with the near snow, not in depth).
    #[cfg(test)]
    pub(super) fn snowfolk_screen(&self) -> Vec<Vec2> { self.snowfolk.now.as_ref().map(|w| self.snowfolk_points(w).into_iter().flatten().collect()).unwrap_or_default() }
    pub(super) fn snowfolk_in_sky(&self) -> bool { matches!(self.snowfolk.now.as_ref().map(|w| w.spot), Some(Spot::Sky { .. })) }

    // roadmap: where each of its flakes' places is on the screen now. On the
    // ground an elf's card places go through the world's camera. In the sky,
    // places go through its own camera (an elf's cards, or an animal's drawn
    // triangles, if they're the same triangles as when the places were laid:
    // a changed drawing, say a turn, and its flakes hold where they were),
    // then are scaled about its feet to its height and set walking across the
    // sky with its feet at the walk's height. None where a place can't be
    // seen.
    fn snowfolk_own(&self, w: &SnowWalker) -> Vec<Option<Vec2>> {
        let own: Vec<Option<Vec2>> = match &w.body {
            Body::Elf { p, .. } => {
                let cards: Vec<(u8, f32, f32)> = w.flakes.iter().map(|f| match f.place { Place::Card(i, u, v) => (i, u, v), Place::Tri(..) => (0, 0.0, 0.0) }).collect();
                let cam = if matches!(w.spot, Spot::Ground) { self.cam } else { own_cam() };
                p.samples_world(&cards).into_iter().map(|q| p.screen_of(&cam, q)).collect()
            }
            body => {
                let g = body.drawn();
                if g.indices.len() != w.tris { return vec![None; w.flakes.len()]; }
                let v = |i: u32| Vec2::new(g.vertices[i as usize].pos[0], g.vertices[i as usize].pos[1]);
                w.flakes.iter().map(|f| match f.place {
                    Place::Tri(k, s, t) => { let k = 3 * k as usize; let (a, b, c) = (v(g.indices[k]), v(g.indices[k + 1]), v(g.indices[k + 2])); Some(a.add(b.sub(a).scale(s)).add(c.sub(a).scale(t))) }
                    Place::Card(..) => None,
                }).collect()
            }
        };
        own
    }
    fn snowfolk_points(&self, w: &SnowWalker) -> Vec<Option<Vec2>> {
        let own = self.snowfolk_own(w);
        let Spot::Sky { y, x0, k, frame: (lo, mid_x, scale) } = w.spot else { return own };
        let at = Vec2::new(x0 + w.dir * SKY_PACE * (self.now - w.born), y - 0.5 * k);
        own.into_iter().map(|q| q.map(|q| Vec2::new(at.x + (q.x - mid_x) * scale, at.y + (q.y - lo) * scale))).collect()
    }

    // roadmap: its snow, this frame. Each flake's place to the screen; its
    // free place the same scattered off it and falling (before it settles,
    // falling toward it; after it lets go, falling away). Between them by its
    // hold: 0 before its moment, easing to 1 over SETTLE_FOR, easing back to 0
    // after its letting-go moment. Faded in as it first appears and out as it
    // falls away; a little twinkle, as snow.
    pub(super) fn draw_snowfolk(&self, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32) {
        let Some(w) = &self.snowfolk.now else { return };
        let age = self.now - w.born;
        for (f, on) in w.flakes.iter().zip(self.snowfolk_points(w)) {
            let Some(on) = on else { continue };
            let settle = crate::draw::smoothstep(f.on_at, f.on_at + SETTLE_FOR, age);
            let lift = crate::draw::smoothstep(f.off_at, f.off_at + SETTLE_FOR, age);
            let hold = settle * (1.0 - lift);
            let fell = if lift > 0.0 { age - f.off_at } else { age - f.on_at - SETTLE_FOR };
            let free = on.add(f.off).add(Vec2::new(0.0, -FALL * fell));
            let at = free.add(on.sub(free).scale(hold));
            let alpha = crate::draw::smoothstep(f.on_at - 1.0, f.on_at, age) * (1.0 - crate::draw::smoothstep(w.life - 0.8, w.life, age));
            let tw = 0.85 + 0.15 * (3.0 * age + f.twinkle).sin();
            crate::scene::Snowfall::one_flake(geo, aspect, at, NEAR * tw, alpha);
        }
    }
}

#[cfg(test)]
impl SnowWalker {
    pub(super) fn kind(&self) -> &'static str { match self.body { Body::Elf { .. } => "elf", Body::Bear(_) => "bear", Body::Deer(_) => "deer", Body::Penguin(_) => "penguin" } }
    pub(super) fn screen_mid(&self, cam: &crate::camera::Camera) -> Option<Vec2> {
        let Body::Elf { p, .. } = &self.body else { return None };
        let cards: Vec<(u8, f32, f32)> = self.flakes.iter().filter_map(|f| match f.place { Place::Card(i, u, v) => Some((i, u, v)), _ => None }).collect();
        let w = p.samples_world(&cards);
        let n = w.len().max(1) as f32;
        let m = w.iter().fold([0.0f32; 3], |a, q| [a[0] + q[0] / n, a[1] + q[1] / n, a[2] + q[2] / n]);
        p.screen_of(cam, m)
    }
}

