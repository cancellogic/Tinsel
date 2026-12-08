// guests — visitors from the wider north (user, session 3: "our arctic
// adventures do not mention a couple of the regions creatures... I think our
// yards might feature them as guest visitors"; the yak became a muskox, the
// Arctic's own shaggy grazer). Their bodies only: side-on paper pantins
// mirrored to the way they face, as the deer are. What they do is the
// green's business (green_guests.rs).
//
// A muskox: a great dark hump of a coat hanging in a fringe nearly to its
// hooves, a pale saddle on its back, short pale legs, a low head under a
// helmet of horn whose horns sweep down past its cheeks and hook up at the
// tips. An arctic fox: small, white, a bushy tail as long as itself, a
// pointed face and ears; it can crouch, leap and go head first into the
// snow after a mouse it heard beneath.

use crate::camera::Camera;
use crate::draw::{GpuVertex, VertexBuffers};
use crate::ground::{far_snow, haze};
use crate::penguin::Kit;
use crate::livery::{FoxPart as F, MuskoxPart as M, PaintShop};
use crate::sim::Vec2;
use crate::fabric::Cloth;
use crate::wear::Tails;

/// A scarf a guest wears (user, session 3: "Perhaps fox and muskox can get neck ware while we are at it"): its cloth,
/// its length (in the wearer's heights), and its two tails.
pub struct Scarf { pub cloth: Cloth, pub length: f32, tails: Tails }

impl Scarf {
    pub fn new(cloth: Cloth, length: f32) -> Scarf { Scarf { cloth, length, tails: Tails::default() } }

    /// One of the yard's patterns, by a roll of 0..1.
    pub fn any(roll: f32) -> Scarf {
        use crate::fabric::*;
        let cloth = match (roll * 6.0) as u32 {
            0 => royal(), 1 => holly_plaid(), 2 => candy_plaid(), 3 => watch(),
            4 => Cloth::stripes([0.5, 0.06, 0.06], [0.58, 0.56, 0.5], 0, 0.5, 0.16),
            _ => Cloth::plain([0.08, 0.32, 0.12]),
        };
        Scarf::new(cloth, 0.38)
    }

    /// Hang the tails from the knot (in the world) and let them swing: the wearer's own motion is the wind.
    fn step(&mut self, knot: [f32; 3], dir: f32, h: f32, ground: f32, wind: f32, clock: f32, dt: f32) {
        let b = [knot[0] - 0.03 * dir * h, knot[1], knot[2]];
        let lens = [self.length * h * 1.2, 0.9 * self.length * h];
        for _ in 0..2 { self.tails.step([knot, b], lens, ground, wind, clock, 0.5 * dt); }
    }

    /// The tails on the screen as the body is drawn: a stage flat, offsets from (at_x, base_y) at the body's scale.
    fn draw_tails(&self, k: &mut Kit, at_x: f32, base_y: f32, per_world: f32, h: f32) {
        const TAIL_W: f32 = 0.06;
        let c = k.c;
        for t in (0..2).rev() {
            let nodes = &self.tails.nodes[t];
            if nodes.len() < 2 { continue; }
            let pts: Vec<Vec2> = nodes.iter().map(|p| Vec2::new(c.x + (p[0] - at_x) * per_world, c.y + (p[1] - base_y) * per_world)).collect();
            let n = pts.len();
            for (grow, rgb) in [(0.010, crate::penguin::INK), (0.0, self.cloth.base)] {
                let (mut left, mut right) = (Vec::with_capacity(n), Vec::with_capacity(n));
                for j in 0..n {
                    let d = pts[(j + 1).min(n - 1)].sub(pts[j.saturating_sub(1)]);
                    let dir = if d.len() > 1e-6 { d.norm() } else { Vec2::new(0.0, -1.0) };
                    let half = 0.5 * (TAIL_W * h * (1.0 - 0.15 * j as f32 / n as f32) + 2.0 * grow) * per_world;
                    let nrm = Vec2::new(-dir.y, dir.x).scale(half);
                    left.push(pts[j].add(nrm));
                    right.push(pts[j].sub(nrm));
                }
                let ring: Vec<Vec2> = left.iter().copied().chain(right.iter().rev().copied()).collect();
                let col = k.col(rgb, if grow > 0.0 { 1.0 } else { 0.92 });
                crate::puppet::band(k.geo, k.aspect, &ring, col);
            }
        }
    }

    #[cfg(test)]
    fn gap(&self, knot: [f32; 3], h: f32) -> Option<f32> {
        let n = self.tails.nodes[0].first()?;
        Some(((knot[0] - n[0]).powi(2) + (knot[1] - n[1]).powi(2)).sqrt() / h)
    }
}

// the muskox's and the fox's colours are their parts (livery.rs: MuskoxPart, FoxPart, stock as they always were:
// the fox in winter white, as white as paper goes); their eyes are no part of them
const EYE: [f32; 3] = [0.02, 0.02, 0.026]; // a cool black, as the ink is: a pure grey would match the fox's nose at some shade, and a test couldn't tell them apart
const SNOW: [f32; 3] = [0.58, 0.60, 0.64];
const LEMMING: [f32; 3] = [0.36, 0.3, 0.24];    // a lemming's grey-brown

pub struct Muskox {
    pub at: Vec2,      // on the ground: x, z
    pub lift: f32,
    pub dir: f32,      // +1 faces screen right
    pub h: f32,
    pub speed: f32,
    pub nod: f32,      // 0 head up .. 1 down at the snow
    pub nod_to: f32,
    pub toss: f32,     // a head toss (a snowball hit it): seconds left
    pub fade: f32,
    pub clock: f32,
    phase: f32,
    pub scarf: Option<Scarf>, // now and then one wears a scarf (the kind one always does)
}

impl Muskox {
    pub fn new(at: Vec2, dir: f32, h: f32, clock: f32) -> Muskox {
        Muskox { at, lift: 0.0, dir, h, speed: 0.0, nod: 0.0, nod_to: 0.0, toss: 0.0, fade: 1.0, clock, phase: clock, scarf: None }
    }

    pub fn step(&mut self, dt: f32) {
        self.clock += dt;
        self.phase += 1.4 * self.speed / self.h * dt;
        self.toss = (self.toss - dt).max(0.0);
        self.nod += (self.nod_to - self.nod) * (1.0 - (-2.0 * dt).exp());
        let (knot, dir, h, ground, wind, clock) = (self.knot_world(), self.dir, self.h, self.lift, -self.dir * self.speed * 0.8, self.clock);
        if let Some(sc) = &mut self.scarf { sc.step(knot, dir, h, ground, wind, clock, dt); }
    }

    /// Where a scarf's knot sits, in its own frame: on the short neck between the shoulder and the low head.
    const KNOT: Vec2 = Vec2 { x: 0.5, y: 0.58 };
    fn knot_world(&self) -> [f32; 3] { [self.at.x + Muskox::KNOT.x * self.dir * self.h, self.lift + Muskox::KNOT.y * self.h, self.at.y - 0.02] }

    /// How far its scarf's tails start from the knot as drawn (a check), in its heights.
    #[cfg(test)]
    pub fn scarf_gap(&self) -> Option<f32> { self.scarf.as_ref()?.gap(self.knot_world(), self.h) }

    /// Its middle (in the world): where a snowball finds it.
    pub fn middle(&self) -> [f32; 3] { [self.at.x, self.lift + 0.6 * self.h, self.at.y] }
    /// Its nose: where a snort puffs from.
    pub fn nose(&self) -> [f32; 3] { [self.at.x + 0.78 * self.dir * self.h, self.lift + (0.42 - 0.25 * self.nod) * self.h, self.at.y] }

    // roadmap: draw it. Its far legs; the body (a broad oval and the
    // shoulder hump) with the fringe hanging from it in a ragged hem almost
    // to the snow (it sways as it walks); the pale saddle; its near legs
    // under the fringe (only their pale socks show); the head low at the
    // front (lower as it nods, tossed up by a hit) with its muzzle, eye and
    // the horn: a boss across the brow, each horn sweeping down past the
    // cheek and hooking up and forward.
    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, cam: &Camera, aspect: f32, shop: &PaintShop) {
        let Some(c) = cam.project(self.at.x, self.lift, self.at.y) else { return };
        let Some(u) = cam.project(self.at.x, self.lift + 1.0, self.at.y) else { return };
        let per_world = (u.y - c.y).abs();
        let mut k = Kit { shop, geo, c, unit: per_world * self.h, dir: self.dir, sx: 1.0, sy: 1.0, aspect, hz: haze(self.at.y) * 0.9, far: far_snow(), fade: self.fade, h: self.h, over: 0.0, pass: 0 };
        let step = |j: f32| 0.12 * (self.speed / 0.6).min(1.0) * (self.phase * std::f32::consts::TAU + j).sin();
        let sway = 0.02 * (self.phase * std::f32::consts::TAU * 2.0).sin() * (self.speed / 0.6).min(1.0);
        for (x, j) in [(0.32, 1.6), (-0.36, 0.0)] { // far legs
            k.poly_part(&[Vec2::new(x - 0.06, 0.4), Vec2::new(x + 0.06, 0.4), Vec2::new(x + 0.06 + step(j), 0.0), Vec2::new(x - 0.06 + step(j), 0.0)], M::Socks, 0.75);
        }
        // body, hump and the fringe hanging nearly to the hooves
        k.oval_part(Vec2::new(0.0, 0.62), 0.6, 0.28, 0.0, M::Coat, 1.0);
        k.oval_part(Vec2::new(0.24, 0.84), 0.32, 0.2, 0.25, M::Coat, 1.0); // the shoulder hump
        // the fringe: a long ragged hem of hair, deep teeth, swaying as it walks
        let hem: Vec<Vec2> = (0..=18).map(|j| {
            let x = 0.6 - 1.22 * j as f32 / 18.0;
            Vec2::new(x + sway * (1.0 + (j % 3) as f32 * 0.5), 0.12 + 0.11 * ((j % 2) as f32) + 0.03 * (j as f32 * 2.3 + self.clock).sin())
        }).collect();
        let mut skirt = vec![Vec2::new(0.62, 0.6), Vec2::new(-0.62, 0.6)];
        skirt.extend(hem.iter().rev());
        k.poly_part(&skirt, M::Skirt, 1.0);
        k.oval_part(Vec2::new(-0.05, 0.86), 0.3, 0.07, 0.05, M::Saddle, 1.0);
        for (x, j) in [(0.28, 0.0), (-0.32, 1.6)] { // near legs: only the socks below the fringe
            k.poly_part(&[Vec2::new(x - 0.07, 0.2), Vec2::new(x + 0.07, 0.2), Vec2::new(x + 0.07 + step(j), 0.0), Vec2::new(x - 0.07 + step(j), 0.0)], M::Socks, 1.0);
        }
        // a scarf (now and then): the band round the neck, then its tails
        if let Some(sc) = &self.scarf {
            k.oval_cloth(Muskox::KNOT, 0.08, 0.17, -0.35, &sc.cloth, 0.95);
            sc.draw_tails(&mut k, self.at.x, self.lift, per_world, self.h);
        }
        // the head: low, lower as it nods, tossed up by a hit
        let toss = if self.toss > 0.0 { 0.5 * (self.toss / 0.6 * std::f32::consts::PI).sin() } else { 0.0 };
        let pivot = Vec2::new(0.5, 0.68);
        let hd = |p: Vec2| p.sub(pivot).rot(-0.6 * self.nod + toss).add(pivot);
        k.poly_part(&[hd(Vec2::new(0.45, 0.78)), hd(Vec2::new(0.62, 0.74)), hd(Vec2::new(0.82, 0.48)), hd(Vec2::new(0.78, 0.36)), hd(Vec2::new(0.56, 0.4)), hd(Vec2::new(0.46, 0.55))], M::Coat, 1.0);
        k.oval_part(hd(Vec2::new(0.78, 0.4)), 0.08, 0.06, -0.4, M::Muzzle, 1.0);
        k.dot(hd(Vec2::new(0.66, 0.6)), 0.018, EYE, 1.0);
        // the horn: a boss across the brow, then down past the cheek and hooking up at the tip
        k.oval_part(hd(Vec2::new(0.6, 0.74)), 0.12, 0.05, -0.3, M::Horns, 1.0);
        let horn = [Vec2::new(0.58, 0.72), Vec2::new(0.5, 0.62), Vec2::new(0.52, 0.5), Vec2::new(0.6, 0.46), Vec2::new(0.66, 0.52)];
        for w in horn.windows(2) {
            let (a, b) = (hd(w[0]), hd(w[1]));
            let n = Vec2::new(-(b.y - a.y), b.x - a.x).norm().scale(0.025);
            k.poly_part(&[a.add(n), b.add(n), b.sub(n), a.sub(n)], M::Horns, 0.95);
        }
    }
}

/// The fox's moments: trotting, stopped to listen, crouched, in its leap, head down in the snow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FoxDo { Trot, Listen, Crouch, Leap, Dive, Up, Eat, Dash }

pub struct Fox {
    pub at: Vec2,
    pub lift: f32,
    pub dir: f32,
    pub h: f32,
    pub speed: f32,
    pub doing: FoxDo,
    pub k: f32,        // how far through what it's doing (0..1)
    pub fade: f32,
    pub clock: f32,
    phase: f32,
    // a catch (user, session 3: "hunt success from time to time with a bit of time spent crunching / eating a mouse";
    // "very suspicious of any other animal on screen while it eats... its head might point at nearby animals")
    pub mouse: f32,    // 0 none .. 1 a whole lemming (it shrinks as it's eaten)
    pub glare: f32,    // 0 head down at its meal .. 1 head up, staring at whoever's near
    pub scarf: Option<Scarf>,
    // the sky fox's (green_ghost: the one in the aurora, "like a rockstar"); both 0 on the ground
    pub swish: f32,    // how far its tail sweeps, up and down (radians either side)
    pub prance: f32,   // 0 a trot .. 1 a high-stepping show, head up
}

impl Fox {
    pub fn new(at: Vec2, dir: f32, clock: f32) -> Fox {
        Fox { at, lift: 0.0, dir, h: 0.55, speed: 0.0, doing: FoxDo::Trot, k: 0.0, fade: 1.0, clock, phase: 0.0, mouse: 0.0, glare: 0.0, scarf: None, swish: 0.0, prance: 0.0 }
    }

    pub fn step(&mut self, dt: f32) {
        self.clock += dt;
        self.phase += 2.6 * self.speed / self.h.max(0.1) * dt * 0.25;
        let (knot, dir, h, ground, wind, clock) = (self.knot_world(), self.dir, self.h, self.lift, -self.dir * self.speed * 0.8, self.clock);
        if let Some(sc) = &mut self.scarf { sc.step(knot, dir, h, ground, wind, clock, dt); }
    }

    /// Its moment as drawn: off the snow (heights), turned (rad), half sunk in it, and crouched.
    fn frame(&self) -> (f32, f32, f32, f32) {
        let (air, pitch, sunk) = match self.doing {
            FoxDo::Leap => (1.6 * (std::f32::consts::PI * self.k).sin(), -1.5 * self.k * self.k, 0.0),
            FoxDo::Dive => (-0.45, -1.45, 1.0),
            FoxDo::Up => (-0.45 * (1.0 - self.k), -1.45 * (1.0 - self.k), 1.0 - self.k),
            _ => (0.0, 0.0, 0.0),
        };
        let crouch = match self.doing { FoxDo::Crouch => self.k, FoxDo::Listen => 0.15, FoxDo::Eat => 0.4 * (1.0 - 0.5 * self.glare), _ => 0.0 };
        (air, pitch, sunk, crouch)
    }

    /// A point of its body (own frame) as drawn: crouched, then turned about its middle.
    fn body_drawn(p: Vec2, pitch: f32, crouch: f32) -> Vec2 {
        let piv = Vec2::new(0.0, 0.45);
        let p = Vec2::new(p.x, p.y - 0.18 * crouch * (p.y / 0.6).min(1.0));
        if pitch == 0.0 { p } else { p.sub(piv).rot(pitch).add(piv) }
    }

    // roadmap: the tail's angle as drawn: up and curled when intent, wagging
    // head down in the snow; else nearly level with a little life in it, and
    // a sky fox's big slow sweep on top (`swish`, once every two strides).
    fn tail_rot(&self) -> f32 {
        let intent = matches!(self.doing, FoxDo::Listen | FoxDo::Crouch | FoxDo::Dive);
        let wag = if self.doing == FoxDo::Dive { 0.35 * (self.clock * 9.0).sin() } else { 0.0 };
        let base = if intent { 0.7 + wag } else { 0.15 + 0.05 * (self.clock * 3.0).sin() };
        base + self.swish * (0.5 * self.phase * std::f32::consts::TAU).sin()
    }

    /// Where it is in its stride (strides), for what keeps time with it (the sky fox's tail light).
    pub fn phase_now(&self) -> f32 { self.phase }

    /// The tail's tip, in its own frame as drawn (heights; x toward its nose).
    pub fn tail_tip(&self) -> Vec2 {
        let (air, pitch, _, crouch) = self.frame();
        let r = self.tail_rot();
        let c = Vec2::new(-0.3, 0.48).add(Vec2::new(-0.22, 0.0).rot(r));
        let tip = Fox::body_drawn(c.add(Vec2::new(-0.26, 0.0).rot(r + pitch)), pitch, crouch);
        Vec2::new(tip.x, tip.y + air)
    }

    /// Where a scarf's knot sits: at the front of the chest, under the head.
    const KNOT: Vec2 = Vec2 { x: 0.3, y: 0.53 };
    fn knot_world(&self) -> [f32; 3] {
        let (air, pitch, _, crouch) = self.frame();
        let n = Fox::body_drawn(Fox::KNOT, pitch, crouch);
        [self.at.x + n.x * self.dir * self.h, self.lift + (air + n.y) * self.h, self.at.y - 0.02]
    }

    /// How far its scarf's tails start from the knot as drawn (a check), in its heights.
    #[cfg(test)]
    pub fn scarf_gap(&self) -> Option<f32> { self.scarf.as_ref()?.gap(self.knot_world(), self.h) }

    // roadmap: draw it. In the leap: up in an arc (k through it), turning
    // nose down; in the dive: stood on its head, the front half in the snow
    // (a mound of snow drawn over it), the tail straight up and wagging; up:
    // out again, the snow mound falling away. Else: its legs (a trot's quick
    // scissor; still when it listens; folded when it crouches), the body
    // (lower when it crouches), the great tail (up and curled when it's
    // intent), the head (cocked when it listens) with pointed muzzle, ears,
    // eye and black nose.
    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, cam: &Camera, aspect: f32, shop: &PaintShop) {
        let (air, pitch, sunk, crouch) = self.frame();
        let Some(c) = cam.project(self.at.x, self.lift + air * self.h, self.at.y) else { return };
        let Some(u) = cam.project(self.at.x, self.lift + air * self.h + 1.0, self.at.y) else { return };
        let per_world = (u.y - c.y).abs();
        let i0 = geo.indices.len(); // where its body begins (the snow cuts it, diving)
        let mut k = Kit { shop, geo, c, unit: per_world * self.h, dir: self.dir, sx: 1.0, sy: 1.0, aspect, hz: haze(self.at.y) * 0.9, far: far_snow(), fade: self.fade, h: self.h, over: 0.0, pass: 0 };
        let tw = |p: Vec2| Fox::body_drawn(p, pitch, crouch);
        let trot = (self.speed / 1.6).min(1.0);
        let swing = |j: f32| (0.5 + 0.35 * self.prance) * trot * (self.phase * std::f32::consts::TAU + j).sin();
        let leg = |k: &mut Kit, x: f32, j: f32, shade: f32| {
            let (a, fold) = match self.doing { FoxDo::Leap | FoxDo::Dive | FoxDo::Up => (if x > 0.0 { 0.9 } else { -0.9 }, 0.0), FoxDo::Crouch => (0.0, 0.5 * crouch), _ => (swing(j), 0.0) };
            let top = Vec2::new(x, 0.42);
            let knee = top.add(Vec2::new(0.0, -0.2 + 0.05 * fold).rot(a));
            let foot = knee.add(Vec2::new(0.0, -0.22 + 0.1 * fold).rot(a * 0.6));
            for (p, q, w) in [(top, knee, 0.05), (knee, foot, 0.035)] {
                let (p, q) = (tw(p), tw(q));
                let n = Vec2::new(-(q.y - p.y), q.x - p.x).norm().scale(0.5 * w);
                k.poly_part(&[p.add(n), q.add(n), q.sub(n), p.sub(n)], if shade < 1.0 { F::Shade } else { F::Coat }, shade);
            }
        };
        leg(&mut k, 0.2, 1.6, 0.85);
        leg(&mut k, -0.22, 0.0, 0.85);
        // the tail: long and bushy; up and curled when intent, wagging when it's head down in the snow (tail_rot)
        let tail_rot = self.tail_rot();
        k.oval_part(tw(Vec2::new(-0.3, 0.48).add(Vec2::new(-0.22, 0.0).rot(tail_rot))), 0.26, 0.09, tail_rot + pitch, F::Coat, 1.0);
        k.oval_part(tw(Vec2::new(0.0, 0.45)), 0.3, 0.11, pitch, F::Coat, 1.0);
        leg(&mut k, 0.24, 0.0, 1.0);
        leg(&mut k, -0.18, 1.6, 1.0);
        // its meal on the snow under its nose (a lemming: grey-brown, a short tail), shrinking as it goes
        let eating = self.doing == FoxDo::Eat;
        if eating && self.mouse > 0.0 {
            let m = self.mouse.sqrt();
            k.oval(tw(Vec2::new(0.56, 0.06)), 0.07 * m, 0.04 * m, 0.0, LEMMING, 1.0);
            k.poly(&[tw(Vec2::new(0.5 - 0.06 * m, 0.06)), tw(Vec2::new(0.43 - 0.06 * m, 0.08)), tw(Vec2::new(0.5 - 0.06 * m, 0.07))], LEMMING, 0.8);
        }
        // a scarf: the band at the front of the chest, then its tails
        if let Some(sc) = &self.scarf {
            k.oval_cloth(tw(Fox::KNOT), 0.05, 0.1, pitch - 0.4, &sc.cloth, 0.95);
            sc.draw_tails(&mut k, self.at.x, self.lift + air * self.h, per_world, self.h);
        }
        // the head: cocked when it listens; eating, down at it and crunching, or up and staring (`glare`)
        let chew = if eating { 0.06 * (self.clock * 11.0).sin() * (1.0 - self.glare) } else { 0.0 };
        let cock = if self.doing == FoxDo::Listen { 0.35 * (self.k * 3.0).sin().signum() * (self.k * 6.0).sin().abs() }
                   else if eating { -0.9 * (1.0 - self.glare) + 0.15 * self.glare + chew } else { 0.2 * self.prance }; // (prancing: head up)
        let hp = Vec2::new(0.34, 0.6);
        // (eating, the whole head comes down to the snow on a stretched neck, nose to its meal; staring, up again)
        let drop = if eating { -0.3 * (1.0 - self.glare) } else { 0.0 };
        let hd = |p: Vec2| tw(p.sub(hp).rot(cock).add(hp).add(Vec2::new(0.0, drop)));
        if drop < -0.02 {
            let (a, b) = (tw(Vec2::new(0.22, 0.5)), hd(Vec2::new(0.36, 0.6)));
            let mid = a.add(b).scale(0.5);
            let d = b.sub(a);
            k.oval_part(mid, 0.5 * d.len() + 0.05, 0.065, d.y.atan2(d.x) * self.dir, F::Coat, 1.0);
        }
        k.oval_part(hd(Vec2::new(0.36, 0.6)), 0.1, 0.075, pitch + cock, F::Coat, 1.0);
        k.poly_part(&[hd(Vec2::new(0.42, 0.64)), hd(Vec2::new(0.58, 0.57)), hd(Vec2::new(0.43, 0.55))], F::Coat, 1.0);
        for dx in [0.0, -0.06] { k.poly_part(&[hd(Vec2::new(0.31 + dx, 0.65)), hd(Vec2::new(0.35 + dx, 0.79)), hd(Vec2::new(0.39 + dx, 0.66))], if dx < 0.0 { F::Shade } else { F::Coat }, 1.0); }
        k.dot_part(hd(Vec2::new(0.58, 0.575)), 0.02, F::Nose, 1.0);
        k.dot(hd(Vec2::new(0.41, 0.62)), 0.014, EYE, 1.0);
        // dashing off with it: the lemming in its jaws
        if self.doing == FoxDo::Dash && self.mouse > 0.0 {
            k.oval(hd(Vec2::new(0.55, 0.55)), 0.06, 0.035, pitch + cock - 0.3, LEMMING, 1.0);
        }
        // head first in the snow: nothing of it below the snow's surface is drawn (user, session 4: "we don't really
        // need to draw anywhere under the snow hole because it shouldn't be seen"), and a mound is the hole's lip
        if sunk > 0.0 {
            let m = tw(Vec2::new(0.5, 0.45));
            let base_y = -air; // the snow's surface, in its own frame
            crate::draw::clip_below(k.geo, i0, k.to(Vec2::new(0.0, base_y)).y);
            k.oval(Vec2::new(m.x, base_y + 0.02), 0.26 * sunk.max(0.4), 0.12 * sunk.max(0.4), 0.0, SNOW, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::livery::{numbers, Species};
    type Draw = Box<dyn Fn(&mut VertexBuffers<GpuVertex, u32>, &PaintShop)>;

    // roadmap: every way a muskox is drawn (standing, walking, head down at
    // the snow, tossing its head) and every one of the fox's doings (eating
    // with a lemming, dashing off with it), placed close (z 1.5) so no haze
    // mixes in. Each as a drawing the paint-by-numbers check can call.
    fn muskox_poses() -> Vec<(String, Draw)> {
        let cam = Camera::new(1.0 / 8.0, crate::scene::horizon(0.0));
        [("standing", 0.0, 0.0, 0.0), ("walking", 0.5, 0.0, 0.0), ("nodding", 0.0, 1.0, 0.0), ("tossed", 0.3, 0.0, 0.3)].into_iter().map(|(n, speed, nod, toss)| {
            let mut m = Muskox::new(Vec2::new(0.0, 1.5), 1.0, 1.0, 0.0);
            m.speed = speed; m.nod = nod; m.nod_to = nod; m.toss = toss;
            for _ in 0..12 { m.step(0.05); }
            (n.to_string(), Box::new(move |g: &mut VertexBuffers<GpuVertex, u32>, s: &PaintShop| m.draw(g, &cam, 16.0 / 9.0, s)) as Draw)
        }).collect()
    }
    fn fox_poses() -> Vec<(String, Draw)> {
        let cam = Camera::new(1.0 / 8.0, crate::scene::horizon(0.0));
        [FoxDo::Trot, FoxDo::Listen, FoxDo::Crouch, FoxDo::Leap, FoxDo::Dive, FoxDo::Up, FoxDo::Eat, FoxDo::Dash].into_iter().map(|doing| {
            let mut f = Fox::new(Vec2::new(0.0, 1.5), 1.0, 0.0);
            f.doing = doing; f.k = 0.5; f.speed = if doing == FoxDo::Trot { 1.6 } else { 0.0 }; f.mouse = 1.0;
            f.step(0.1);
            (format!("{doing:?}"), Box::new(move |g: &mut VertexBuffers<GpuVertex, u32>, s: &PaintShop| f.draw(g, &cam, 16.0 / 9.0, s)) as Draw)
        }).collect()
    }
    fn refs(v: &[(String, Draw)]) -> Vec<(String, &dyn Fn(&mut VertexBuffers<GpuVertex, u32>, &PaintShop))> { v.iter().map(|(n, f)| (n.clone(), f.as_ref() as &dyn Fn(&mut _, &_))).collect() }

    #[test]
    fn every_part_is_named_in_every_pose_paint_by_numbers() {
        numbers::check(Species::Muskox, &refs(&muskox_poses()));
        numbers::check(Species::Fox, &refs(&fox_poses()));
    }

    // roadmap: the contact sheet: the muskox's poses then the fox's, loud
    // (top) and dressed (bottom: a muskox in a hunting-tartan coat with
    // gold-leafed horns; a fox in gingham with a red shade), to
    // out/guests_numbers.png.
    // cargo test --release mirror_guests_numbers -- --ignored --nocapture
    #[test]
    #[ignore]
    fn mirror_guests_numbers() {
        use crate::fabric::{Cloth, Spec, Weave};
        use crate::livery::{Effect, Finish, Overlay};
        let mut loud = numbers::loud(Species::Muskox);
        for (k, _) in Species::Fox.parts().iter().enumerate() { let p = crate::livery::Part { species: Species::Fox, k: k as u8 }; if let Some(f) = numbers::loud(Species::Fox).get(p) { loud.set(p, f.clone()); } }
        let mut dressed = PaintShop::stock();
        dressed.set(M::Coat, Finish::with(crate::fabric::holly_plaid(), None));
        dressed.set(M::Horns, Finish::with(Cloth::plain([0.58, 0.45, 0.12]), Some(Overlay::new(Effect::MetalLeaf))));
        dressed.set(F::Coat, Finish::with(Cloth::from_spec(Spec::new(Weave::Gingham, &[[0.58, 0.56, 0.5], [0.45, 0.12, 0.22]])), None));
        dressed.set(F::Shade, Finish::plain([0.45, 0.12, 0.22]));
        let poses: Vec<(String, Draw)> = muskox_poses().into_iter().chain(fox_poses()).collect();
        let n = poses.len() as f32;
        let (w, h) = (2000usize, 360usize);
        let a = w as f32 / h as f32;
        let mut geo = VertexBuffers::new();
        for (row, shop) in [&loud, &dressed].into_iter().enumerate() {
            for (i, (_, draw)) in poses.iter().enumerate() {
                let start = geo.vertices.len();
                draw(&mut geo, shop);
                let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
                for v in &geo.vertices[start..] { for j in 0..2 { lo[j] = lo[j].min(v.pos[j]); hi[j] = hi[j].max(v.pos[j]); } }
                let cw = 2.0 * a / n;
                let k = (0.9 * cw / ((hi[0] - lo[0]) * 16.0 / 9.0).max(1e-4)).min(0.9 / (hi[1] - lo[1]).max(1e-4));
                let (cx, cy) = (-a + cw * (i as f32 + 0.5), 0.5 - row as f32);
                for v in &mut geo.vertices[start..] { v.pos = [(cx + (v.pos[0] - 0.5 * (lo[0] + hi[0])) * 16.0 / 9.0 * k) / a, cy + (v.pos[1] - 0.5 * (lo[1] + hi[1])) * k]; }
            }
        }
        std::fs::create_dir_all("out").unwrap();
        crate::mirror::save_png("out/guests_numbers.png", &crate::mirror::raster(&geo, w, h, 2, crate::gpu::CLEAR_RGB), w, h).unwrap();
        eprintln!("out/guests_numbers.png: {}", poses.iter().map(|p| p.0.as_str()).collect::<Vec<_>>().join(" "));
    }

    #[test]
    fn a_muskox_and_a_fox_draw_in_every_moment() {
        let cam = Camera::new(16.0 / 9.0, 0.0);
        let mut m = Muskox::new(Vec2::new(0.0, 4.0), 1.0, 1.0, 0.0);
        m.speed = 0.5;
        m.toss = 0.3;
        for _ in 0..30 { m.step(0.05); }
        let mut geo = VertexBuffers::new();
        m.draw(&mut geo, &cam, 16.0 / 9.0, PaintShop::stock_ref());
        assert!(geo.vertices.len() > 50 && geo.vertices.iter().all(|v| v.pos.iter().all(|x| x.is_finite())));
        for doing in [FoxDo::Trot, FoxDo::Listen, FoxDo::Crouch, FoxDo::Leap, FoxDo::Dive, FoxDo::Up] {
            let mut f = Fox::new(Vec2::new(0.0, 3.0), -1.0, 0.0);
            f.doing = doing;
            f.k = 0.5;
            f.speed = 1.6;
            f.step(0.1);
            let mut geo = VertexBuffers::new();
            f.draw(&mut geo, &cam, 16.0 / 9.0, PaintShop::stock_ref());
            assert!(geo.vertices.len() > 40 && geo.vertices.iter().all(|v| v.pos.iter().all(|x| x.is_finite())), "{doing:?}");
        }
    }
}
