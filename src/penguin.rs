// penguin — interlopers (user, session 2): paper puppets like the elves,
// "definitely up to no good and better at collection than our hapless
// elves". They come over the mountain top in a little gang, belly-ski down
// into the glade, pop upright, waddle about collecting whatever lies in the
// snow (mittens on their flippers and feet, a scarf round the neck, baubles
// hoarded under a flipper), snatch things off busy elves, and belly-ski off
// when a fire comes near.
//
// This file is the penguin's body: how it stands, waddles, lies down to
// slide and gets up again, how its flippers flop, and how it's drawn. What
// it decides to do is the green's business (it knows the elves and loot).

#![allow(dead_code)]

use crate::camera::Camera;
use crate::draw::{GpuVertex, VertexBuffers};
use crate::ground::{far_snow, haze};
use crate::sim::{Rng, Vec2};
use crate::fabric::Cloth;
use crate::livery::{pack_fx, part_tag, PaintShop, Part, PenguinPart};
use crate::puppet::{band, band_uv, fan_uv};
use crate::wear::{plans, Garment, Kind, Owner, Place, Tails, Worn};
use std::f32::consts::{PI, TAU};

pub const LIE: f32 = 1.5;       // lying on its belly (radians from upright): all but flat, beak first
const FLAP_HZ: f32 = 6.0;       // wingbeats a second in a bout of flapping...
const FLAP_BOUT: f32 = 0.7;     // ...a bout this long...
const FLAP_EVERY: f32 = 0.3;    // ...this many times a second at its ease (more when it's pushing uphill)
const STAND_RATE: f32 = 5.0;    // how briskly it goes down and comes up (1/s)
const FLIP_K: f32 = 40.0;       // the flippers' springs (1/s^2)...
const FLIP_DAMP: f32 = 4.0;     // ...and damping: they flop and wobble
const WADDLE_HZ: f32 = 2.6;     // steps a second at a waddle

// its colours are its parts' (livery.rs: PenguinPart, stock as they always were); the eye's pale rim is no part of it
const EYE_RIM: [f32; 3] = [0.53, 0.54, 0.58]; // a hair cooler than the belly's stock, so a test can tell a rim from a belly
const LOOT: [[f32; 3]; 4] = [[0.58, 0.14, 0.06], [0.1, 0.3, 0.5], [0.55, 0.42, 0.08], [0.58, 0.29, 0.26]]; // hoarded baubles
pub(crate) const INK: [f32; 3] = [0.01, 0.01, 0.015];

#[derive(Clone, Debug)]
pub struct Penguin {
    pub id: u64,
    pub at: Vec2,          // on the ground: x, z
    pub lift: f32,         // the land's height under it
    pub yaw: f32,          // 0 facing the viewer, +pi/2 screen right (as the elves)
    pub h: f32,            // height (an elf is about 1)
    pub tilt: f32,         // 0 upright .. LIE on its belly
    pub tilt_to: f32,
    pub speed: f32,        // how fast it's going now (world units/s)
    pub heading: f32,      // on its belly: the way it's gliding (radians in x,z; 0 = +x)
    pub push: f32,         // 0 coasting .. 1 hard work (uphill): it flaps more
    pub worn: Worn,        // anyone's things: hat, scarf, two flippers, two feet
    pub hoard: u8,         // baubles under its flipper
    pub carried: Vec<Garment>, // what it couldn't wear, tucked under its flipper too (at most CARRY)
    pub fade: f32,
    pub gaze: Option<Vec2>, // a spot on the stage it has in mind (its beak tells)
    pub wind: f32,          // the breeze, for a stolen scarf's tails
    pub knocked: f32,       // bowled over: seconds left on its back (flippers flailing)
    pub cane: Option<(f32, f32)>, // being yoinked: the crook's reach (0..1) and which wing it's from
    shown: Pose,            // the pose on show...
    turn: Option<(Pose, f32)>, // ...and the paper turn to the next (how far, 0..1)
    tails: Tails,           // a stolen scarf's tails, in the world
    phase: f32,            // the waddle's step
    flip: [f32; 2],        // flipper angles (out from the body)
    flip_v: [f32; 2],
    last_speed: f32,
    flap: f32,             // seconds left in a bout of flapping
    dice: u32,             // its own little dice for when to flap
    pub clock: f32,
    seed: u32,
}

impl Penguin {
    pub fn new(id: u64, at: Vec2, rng: &mut Rng) -> Penguin {
        Penguin {
            id, at, lift: 0.0, yaw: 0.0, h: 0.62 + 0.14 * rng.unit(), tilt: LIE, tilt_to: LIE, speed: 0.0, heading: 0.0, push: 0.0, flap: 0.0, dice: 0,
            worn: Worn::body(plans::PENGUIN), hoard: 0, carried: Vec::new(), fade: 1.0, gaze: None, wind: 0.0, knocked: 0.0, cane: None,
            shown: Pose { belly: true, view: View::Front, dir: 1.0 }, turn: None, tails: Tails::default(), phase: 0.0, flip: [0.3, 0.3], flip_v: [0.0; 2],
            last_speed: 0.0, clock: rng.unit() * 10.0, seed: (rng.unit() * 1e6) as u32,
        }.with_dice()
    }
    fn with_dice(mut self) -> Penguin { self.dice = self.seed.wrapping_mul(2654435761) | 1; self }
    fn roll(&mut self) -> f32 { self.dice ^= self.dice << 13; self.dice ^= self.dice >> 17; self.dice ^= self.dice << 5; (self.dice >> 8) as f32 / (1u32 << 24) as f32 }

    pub fn lying(&self) -> bool { self.tilt > 0.8 }
    pub fn upright(&self) -> bool { self.tilt < 0.1 }

    /// Where its middle is (for snatching, catching and being caught).
    pub fn middle(&self) -> [f32; 3] { [self.at.x, self.lift + 0.35 * self.h * (1.0 - 0.5 * self.tilt / LIE), self.at.y] }

    // roadmap: one step of its body. It goes down onto its belly or gets up
    // again toward tilt_to (with a little overshoot: a wobble). Waddling
    // advances the step phase with speed. The flippers are damped springs
    // round their rest (out a little; pressed back while sliding), kicked by
    // changes of speed and by each waddle step, so they flop. On its belly
    // they lie flat along its sides (rest near 0, measured as lift off the
    // snow), and now and then (more often when it's pushing) a bout of
    // flapping: a rectified sine kick at FLAP_HZ that lifts them and lets
    // them fall back.
    pub fn step(&mut self, dt: f32) {
        self.clock += dt;
        // the pose: a paper turn when the heading (or lying down) wants another;
        // it can change its mind only before the swap
        let belly = self.tilt > 0.5 * LIE;
        match self.turn {
            None => {
                let want = Pose::for_heading(self.yaw, belly, self.shown);
                if want.differs(&self.shown) { if TURN_TIME > 0.0 { self.turn = Some((want, 0.0)); } else { self.shown = want; } }
            }
            Some((to, t)) => {
                let t = t + dt / TURN_TIME;
                if t >= 1.0 { self.shown = to; self.turn = None; }
                else { let to = if t < 0.5 { Pose::for_heading(self.yaw, belly, to) } else { to }; self.turn = Some((to, t)); }
            }
        }
        // a stolen scarf's tails hang from the neck as drawn: the pose on show, squeezed mid-turn, bowled over
        if let Some(g) = self.worn.get(Place::Neck) {
            let (pose, sx, sy, over) = self.frame();
            let n = pose.neck();
            let n = if over > 0.0 { let mid = Vec2::new(0.0, 0.42); n.sub(mid).rot(std::f32::consts::FRAC_PI_2 * over).add(Vec2::new(0.0, 0.42 - 0.2 * over)) } else { n };
            let z = if pose.neck_toward_us() { -0.02 } else { 0.02 };
            let a = [self.at.x + n.x * pose.dir * sx * self.h, self.lift + n.y * sy * self.h, self.at.y + z];
            let b = [a[0] - 0.02 * pose.dir * self.h, a[1], a[2]];
            let lens = [g.length * self.h, 0.75 * g.length * self.h];
            for _ in 0..2 { self.tails.step([a, b], lens, self.lift, self.wind, self.clock, 0.5 * dt); }
        }
        let k = 1.0 - (-STAND_RATE * dt).exp();
        self.tilt += (self.tilt_to - self.tilt) * k;
        if !self.lying() { self.phase += WADDLE_HZ * (self.speed / 0.45).min(1.5) * dt; }
        let accel = (self.speed - self.last_speed) / dt.max(1e-3);
        self.last_speed = self.speed;
        let lying = self.lying();
        if lying {
            if self.flap > 0.0 { self.flap -= dt; }
            else if self.roll() < FLAP_EVERY * (1.0 + 4.0 * self.push) * dt { self.flap = FLAP_BOUT * (0.6 + 0.8 * self.roll()); }
        } else { self.flap = 0.0; }
        if self.knocked > 0.0 {
            self.knocked = (self.knocked - dt).max(0.0);
            // on its back: the flippers flail, kicked every so often
            for s in 0..2 { if self.roll() < 6.0 * dt { self.flip_v[s] += 25.0 * (self.roll() * 2.0 - 1.0); } }
        }
        let beat = if self.flap > 0.0 { 60.0 * (self.clock * FLAP_HZ * std::f32::consts::TAU).sin().max(0.0) } else { 0.0 };
        let rest = if lying { 0.05 } else { 0.3 };
        for s in 0..2 {
            let kick = if lying { 0.3 * accel.clamp(-3.0, 3.0) + beat } else { 0.6 * accel.clamp(-3.0, 3.0) + 14.0 * (self.phase * std::f32::consts::TAU + s as f32 * std::f32::consts::PI).sin() * (self.speed / 0.45).min(1.0) };
            let a = -FLIP_K * (self.flip[s] - rest) - FLIP_DAMP * self.flip_v[s] + kick;
            self.flip_v[s] += a * dt;
            let (lo, hi) = if lying { (-0.1, 1.2) } else { (-1.4, 1.6) };
            self.flip[s] = (self.flip[s] + self.flip_v[s] * dt).clamp(lo, hi);
        }
    }

    // roadmap: draw it as a paper puppet from its pantin kin. Each pose
    // (standing or on its belly; front, front-quarter, side, back-quarter,
    // back; mirrored to the way it faces) is its own little set of cards
    // authored in a frame of its own height: x across (toward where it
    // faces), y up from its foot. A turn between poses is the paper trick:
    // the old set squeezes edge-on (x for a turn, y for lying down or
    // getting up, to a flop rather than to nothing), and the new one opens
    // from edge-on, as if it had been there all along, too thin to see.
    // Cards go back to front within each pose; stolen things go where that
    // pose keeps them (round the neck; on flippers and feet; baubles held to
    // the belly standing, stowed on the back lying); a scarf's tails hang in
    // the world from the neck, before or after the body as the pose has the
    // neck turned from or toward us. Sliding: a spray of snow behind.
    // roadmap: where its strings tie on (user, session 3: "head and rump and
    // ... wings"): up its body from its feet, tipped over toward its heading
    // as it lies on its belly; the wings either side across it.
    /// Its strings' tie-on points: head, rump, the two wings.
    pub fn string_ties(&self) -> Vec<[f32; 3]> {
        let (s, c) = self.tilt.sin_cos();
        let (hx, hz) = (self.heading.cos(), self.heading.sin());
        let at = |rise: f32, across: f32| {
            let (up, along) = (rise * c, rise * s);
            // (the wings either side across the screen: at its size, near enough whichever way it faces)
            [self.at.x + (along * hx + across) * self.h, self.lift + (up + 0.06 * s) * self.h, self.at.y + along * hz * self.h]
        };
        vec![at(0.95, 0.0), at(0.28, 0.0), at(0.60, -0.26), at(0.60, 0.26)]
    }

    /// How far its scarf's tails start from the neck as drawn right now, in its heights (a check).
    #[cfg(test)]
    pub fn scarf_gap(&self) -> Option<f32> {
        self.worn.get(Place::Neck)?;
        let (pose, sx, sy, over) = self.frame();
        let n = pose.neck();
        let n = if over > 0.0 { let mid = Vec2::new(0.0, 0.42); n.sub(mid).rot(std::f32::consts::FRAC_PI_2 * over).add(Vec2::new(0.0, 0.42 - 0.2 * over)) } else { n };
        let a = [self.at.x + n.x * pose.dir * sx * self.h, self.lift + n.y * sy * self.h];
        let q = self.tails.nodes[0].first()?;
        Some(((a[0] - q[0]).powi(2) + (a[1] - q[1]).powi(2)).sqrt() / self.h)
    }

    /// The pose on show as drawn: mid-turn the squeeze (x, or y for a flop between belly and feet), and bowled over:
    /// side-on, a quarter over onto its back (quick down, slower up). Its scarf's tails hang from this same frame.
    fn frame(&self) -> (Pose, f32, f32, f32) {
        let (pose, sq, flop) = match self.turn {
            None => (self.shown, 1.0, false),
            Some((to, t)) => {
                let flop = to.belly != self.shown.belly;
                if t < 0.5 { (self.shown, 1.0 - 2.0 * t, flop) } else { (to, 2.0 * t - 1.0, flop) }
            }
        };
        let (sx, sy) = if flop { (1.0, 0.35 + 0.65 * sq) } else { (sq.max(0.03), 1.0) };
        let over = if self.knocked > 0.0 { let t = KNOCKED - self.knocked; ((t / 0.2).min(self.knocked / 0.5)).clamp(0.0, 1.0) } else { 0.0 };
        if over > 0.0 { (Pose { belly: false, view: View::Side, dir: pose.dir }, 1.0, 1.0, over) } else { (pose, sx, sy, over) }
    }

    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, cam: &Camera, aspect: f32, shop: &PaintShop) {
        let Some(c) = cam.project(self.at.x, self.lift, self.at.y) else { return };
        let Some(u) = cam.project(self.at.x, self.lift + 1.0, self.at.y) else { return };
        let per_world = (u.y - c.y).abs();
        let unit = per_world * self.h;
        let (pose, sx, sy, over) = self.frame();
        let mut k = Kit { shop, geo, c, unit, dir: pose.dir, sx, sy, aspect, hz: haze(self.at.y) * 0.9, far: far_snow(), fade: self.fade, h: self.h, over, pass: 0 };
        let g = self.gaze_side(pose);
        let tails_front = pose.neck_toward_us();
        let spray_behind = matches!(pose.view, View::Front | View::FrontQ);
        if spray_behind { self.spray(&mut k, pose); }
        if !tails_front { self.draw_tails(&mut k, per_world); }
        if pose.belly { self.draw_belly(&mut k, pose, g); } else { self.draw_standing(&mut k, pose, g); }
        if tails_front { self.draw_tails(&mut k, per_world); }
        if !spray_behind { self.spray(&mut k, pose); }
        if let Some((reach, side)) = self.cane { self.draw_cane(&mut k, reach, side); }
    }

    // roadmap: the vaudeville crook. A candy-cane pole from beyond the screen's
    // edge (on its side) to above the penguin's neck, its hook curling down
    // round the far side of the neck. While it reaches in, the whole crook is
    // drawn short of its mark by (1 - reach). Pole and hook are runs of short
    // quads, red and cream by turns, over an ink outline; screen space, sized
    // by the penguin (not squeezed by any paper turn).
    fn draw_cane(&self, k: &mut Kit, reach: f32, side: f32) {
        let neck = Vec2::new(k.c.x, k.c.y + 0.7 * k.unit * k.sy);
        crook(k, neck, reach, side);
    }
}

/// The vaudeville crook to a neck (screen space, sized by the Kit's unit): a penguin's, or an elf's (the bears' yard).
pub(crate) fn crook(k: &mut Kit, neck: Vec2, reach: f32, side: f32) {
    {
        let u = k.unit;
        let (w, r) = (0.065 * u, 0.15 * u);
        let edge_x = side * (k.aspect + 0.3);
        let tip_final = Vec2::new(neck.x, neck.y + r);
        let tip = Vec2::new(tip_final.x + (edge_x - tip_final.x) * (1.0 - reach), tip_final.y);
        let centre = Vec2::new(tip.x, tip.y - r);
        // the path: from the wing in to the tip, then round the hook
        let mut path = vec![Vec2::new(edge_x, tip.y)];
        let run = (edge_x - tip.x).abs();
        let n = ((run / (2.2 * w)).ceil() as usize).clamp(1, 400);
        for j in 1..=n { path.push(Vec2::new(edge_x + (tip.x - edge_x) * j as f32 / n as f32, tip.y)); }
        for j in 1..=12 { let a = PI / 2.0 + side * (j as f32 / 12.0) * 2.7; path.push(centre.add(Vec2::new(r * a.cos(), r * a.sin()))); }
        let quad = |k: &mut Kit, a: Vec2, b: Vec2, half: f32, col: [f32; 4]| {
            let d = b.sub(a);
            if d.len() < 1e-6 { return; }
            let nrm = Vec2::new(-d.y, d.x).norm().scale(half);
            let ring = [a.add(nrm), b.add(nrm), b.sub(nrm), a.sub(nrm)];
            fan(k.geo, k.aspect, &ring, col);
        };
        let ink = k.col(INK, 1.0);
        for j in 1..path.len() { let d = path[j].sub(path[j - 1]).norm().scale(0.004 * u); quad(k, path[j - 1].sub(d), path[j].add(d), 0.5 * w + 0.012 * u, ink); }
        let (red, cream) = (k.col([0.56, 0.08, 0.07], 1.0), k.col([0.58, 0.56, 0.5], 1.0));
        for j in 1..path.len() { quad(k, path[j - 1], path[j], 0.5 * w, if j % 2 == 0 { red } else { cream }); }
    }
}

impl Penguin {

    // roadmap: sliding, snow kicked up behind it, opposite its way across the
    // screen (drawn before the body when "behind" is farther from us).
    fn spray(&self, k: &mut Kit, pose: Pose) {
        if !(pose.belly && self.speed > 0.3) { return; }
        let a = wrap(self.yaw);
        let back = Vec2::new(-a.sin(), 0.4 * a.cos());
        for j in 0..6u32 {
            let t = ((self.clock * 3.0 + j as f32 * 0.37 + self.seed as f32 * 0.01) % 1.0).abs();
            let along = 0.42 + 0.5 * t + 0.05 * j as f32;
            let p = Vec2::new(back.x * along, 0.05 + back.y * along + 0.25 * t * (1.0 - t) * 4.0 * (0.5 + 0.1 * j as f32));
            let r = 0.04 * (1.0 - t);
            let q = Vec2::new(k.c.x + p.x * k.unit, k.c.y + p.y * k.unit);
            let ring: Vec<Vec2> = (0..10).map(|i| { let a = i as f32 / 10.0 * TAU; q.add(Vec2::new(r * k.unit * a.cos(), r * k.unit * a.sin())) }).collect();
            let col = k.col([0.55, 0.57, 0.6], 1.0 - 0.5 * t);
            fan(k.geo, k.aspect, &ring, col);
        }
    }

    // roadmap: which side its beak points to, for intent. Its gaze (a spot on
    // the stage the green says it's minded toward) against the way it faces:
    // how far off its nose it looks (0..1, from a fifth of a turn) and which
    // side of the screen. With nothing in mind it glances about now and then.
    // In the pose's own frame (x toward where it faces), so the drawing can
    // shift a beak (front poses) or poke one past the head (back poses).
    fn gaze_side(&self, pose: Pose) -> f32 {
        let screen = match self.gaze {
            Some(p) => {
                let v = p.sub(self.at);
                if v.len() < 1e-3 { 0.0 } else {
                    let rel = wrap(v.x.atan2(-v.y) - self.yaw);
                    (rel.abs() / 1.2).min(1.0) * v.x.signum()
                }
            }
            None => { let w = (self.clock * 0.7 + self.seed as f32 * 0.013).sin(); if w.abs() > 0.8 { w.signum() * 0.6 } else { 0.0 } }
        };
        screen * pose.dir
    }

    // roadmap: a flipper, and (`tuck`: the near one) the loot tucked under it
    // (user, session 3: "penguins carry things under wing... sticking out a
    // bit, enough to know it's there"). The hoard sits between flipper and
    // body along where the flipper rests, nudged toward the body's middle,
    // drawn first: the flipper covers most of it, a rim of colour shows, and
    // when the flipper lifts (a flap, a waddle) the baubles show plainly.
    #[allow(clippy::too_many_arguments)]
    fn flipper(&self, k: &mut Kit, shoulder: Vec2, rest: Vec2, up: f32, lift: f32, len: f32, which: usize, shade: f32, tuck: bool) {
        if tuck && (self.hoard > 0 || !self.carried.is_empty()) {
            let body = Vec2::new(0.0, if shoulder.y < 0.4 { 0.19 } else { 0.42 });
            let along = rest.rot(up * 0.25 * lift).norm();
            let mut toward = Vec2::new(-along.y, along.x);
            if toward.x * (body.x - shoulder.x) + toward.y * (body.y - shoulder.y) < 0.0 { toward = toward.scale(-1.0); }
            let n = self.carried.len().min(CARRY);
            for (b, g) in self.carried.iter().take(CARRY).enumerate() {
                // a mitten tucked thumb out; a scarf (or a hat) folded into a bundle
                let p = shoulder.add(along.scale(len * (0.3 + 0.2 * b as f32))).add(toward.scale(0.045));
                let rot = (-along.x).atan2(along.y);
                let (rx, ry) = if g.kind == Kind::Mitten { (0.045, 0.06) } else { (0.055, 0.075) };
                k.oval_cloth(p, rx, ry, rot, &g.cloth, 1.0);
            }
            for b in 0..(self.hoard as usize).min(4 - n.min(4)).min(3) {
                let p = shoulder.add(along.scale(len * (0.38 + 0.2 * (b + n) as f32).min(0.95))).add(toward.scale(0.04));
                k.oval(p, 0.047, 0.047, 0.0, LOOT[(b + self.seed as usize) % LOOT.len()], 1.0);
            }
        }
        let v = rest.rot(up * lift).scale(len);
        let rot = (-v.x).atan2(v.y);
        k.oval_part(shoulder.add(v.scale(0.5)), 0.05, 0.5 * len, rot, PenguinPart::Flippers, shade);
        let place = if which == 0 { Place::FlipperL } else { Place::FlipperR };
        if let Some(gm) = self.worn.get(place) { k.oval_cloth(shoulder.add(v.scale(0.9)), 0.06, 0.07, rot, &gm.cloth, 0.95 * shade); }
    }

    fn feet(&self, k: &mut Kit, at: [Vec2; 2], rx: f32, ry: f32, rot: [f32; 2]) {
        for (j, place) in [Place::FootL, Place::FootR].into_iter().enumerate() {
            match self.worn.get(place) {
                Some(gm) => k.oval_cloth(at[j], rx * 1.1, ry * 1.2, rot[j], &gm.cloth, 0.95),
                None => k.oval_part(at[j], rx, ry, rot[j], PenguinPart::Feet, 0.95),
            }
        }
    }

    fn scarf_band(&self, k: &mut Kit, at: Vec2, rx: f32, ry: f32, rot: f32, knot: Option<Vec2>) {
        let Some(gm) = self.worn.get(Place::Neck) else { return };
        k.oval_cloth(at, rx, ry, rot, &gm.cloth, 0.95);
        if let Some(kn) = knot { k.oval_cloth(kn, 0.03, 0.03, 0.0, &gm.cloth, 1.0); }
    }

    fn hat(&self, k: &mut Kit, base: Vec2, axis: Vec2, len: f32, half: f32) {
        let Some(gm) = self.worn.get(Place::Head) else { return };
        let across = Vec2::new(axis.y, -axis.x);
        if gm.kind == Kind::Cap {
            // a baseball cap: a squat crown and a bill out the way it faces
            k.oval_cloth(base.add(axis.scale(0.04)), half * 1.05, 0.065, (-axis.x).atan2(axis.y), &gm.cloth, 0.95);
            k.oval_cloth(base.add(across.scale(-0.07)).sub(axis.scale(0.01)), half * 0.75, 0.022, (-axis.x).atan2(axis.y), &gm.cloth, 0.8);
            return;
        }
        k.poly_cloth(&[base.sub(across.scale(half)), base.add(axis.scale(len)), base.add(across.scale(half))], &gm.cloth, 0.95);
    }

    fn beak(&self, k: &mut Kit, root: Vec2, tip: Vec2, wide: f32) {
        let along = tip.sub(root);
        let n = if along.len() > 1e-4 { along.norm() } else { Vec2::new(1.0, 0.0) };
        let across = Vec2::new(-n.y, n.x);
        k.poly_part(&[root.add(across.scale(wide)), tip, root.sub(across.scale(wide * 0.85))], PenguinPart::Beak, 1.0);
    }

    // roadmap: a shifty eye (user: black eyes, a white glint not always
    // centred: "penguins are shifty and not to be trusted"). A pale rim so it
    // reads on a black head, the black eye, then the glint pushed toward
    // whatever it has in mind (g: -1..1 in the pose's frame); with nothing in
    // mind it darts about in sudden jumps, held a beat or two each.
    fn eye(&self, k: &mut Kit, at: Vec2, r: f32, g: f32) {
        k.dot(at, r * 1.15, EYE_RIM, 0.9);
        k.dot(at, r, INK, 1.0);
        let dart = {
            let beat = (self.clock * 1.4 + self.seed as f32 * 0.37).floor();
            let h = ((beat * 12.9898 + self.seed as f32 * 0.001).sin() * 43758.547).fract().abs();
            if h < 0.4 { 0.0 } else if h < 0.7 { 1.0 } else { -1.0 }
        };
        let look = if g.abs() > 0.1 { g.signum() * (0.6 + 0.4 * g.abs()) } else { dart };
        k.dot(at.add(Vec2::new(0.45 * r * look, 0.3 * r)), r * 0.32, [0.6, 0.6, 0.6], 1.0);
    }

    // roadmap: standing poses. A waddle bobs the body and sways it a touch;
    // flippers hang from the shoulders, swung out by their springs.
    fn draw_standing(&self, k: &mut Kit, pose: Pose, g: f32) {
        let step = (self.phase * TAU).sin();
        let bob = 0.015 * step.abs();
        let sway = 0.08 * step * (self.speed / 0.45).min(1.0);
        let fl = |s: usize, sgn: f32| sgn * self.flip[s] + sway;
        let down = Vec2::new(0.0, -1.0);
        let lift = 0.03 * step.max(0.0);
        let lift2 = 0.03 * (-step).max(0.0);
        match pose.view {
            View::Front => {
                k.oval_part(Vec2::new(0.0, 0.42 + bob), 0.24, 0.40, sway, PenguinPart::Tux, 1.0);
                k.oval_part(Vec2::new(0.0, 0.38 + bob), 0.17, 0.32, sway, PenguinPart::Belly, 0.95);
                self.feet(k, [Vec2::new(-0.09, 0.025 + lift), Vec2::new(0.09, 0.025 + lift2)], 0.07, 0.03, [0.0; 2]);
                let head = Vec2::new(0.0, 0.84 + bob);
                k.oval_part(head, 0.15, 0.14, 0.0, PenguinPart::Tux, 1.0);
                for s in [-1.0f32, 1.0] { k.oval_part(head.add(Vec2::new(s * 0.075, -0.03)), 0.04, 0.03, 0.0, PenguinPart::Cheeks, 1.0); self.eye(k, head.add(Vec2::new(s * 0.06, 0.03)), 0.026, g); }
                let gx = 0.035 * g;
                self.beak(k, head.add(Vec2::new(gx * 0.5, -0.01)), head.add(Vec2::new(gx, -0.1)), 0.035);
                self.scarf_band(k, Vec2::new(0.0, 0.70 + bob), 0.2, 0.04, 0.0, Some(Vec2::new(0.07, 0.69 + bob)));
                self.hat(k, head.add(Vec2::new(0.0, 0.11)), Vec2::new(0.0, 1.0), 0.26, 0.12);
                self.flipper(k, Vec2::new(-0.21, 0.62 + bob), down, 1.0, fl(0, -1.0), 0.3, 0, 1.0, false);
                self.flipper(k, Vec2::new(0.21, 0.62 + bob), down, 1.0, fl(1, 1.0), 0.3, 1, 1.0, true);
                for s in [-1.0f32, 1.0] { k.dot_part(Vec2::new(s * 0.2, 0.62 + bob), 0.018, PenguinPart::Studs, 1.0); }
            }
            View::FrontQ => {
                self.flipper(k, Vec2::new(-0.17, 0.63 + bob), down, 1.0, fl(0, -1.0), 0.28, 0, 0.75, false);
                k.oval_part(Vec2::new(0.0, 0.42 + bob), 0.23, 0.40, sway, PenguinPart::Tux, 1.0);
                k.oval_part(Vec2::new(0.05, 0.38 + bob), 0.14, 0.32, sway, PenguinPart::Belly, 0.95);
                self.feet(k, [Vec2::new(-0.04, 0.025 + lift), Vec2::new(0.11, 0.022 + lift2)], 0.08, 0.03, [0.0; 2]);
                let head = Vec2::new(0.03, 0.84 + bob);
                k.oval_part(head, 0.145, 0.14, 0.0, PenguinPart::Tux, 1.0);
                k.oval_part(head.add(Vec2::new(0.06, -0.03)), 0.05, 0.035, 0.0, PenguinPart::Cheeks, 1.0);
                self.eye(k, head.add(Vec2::new(-0.03, 0.035)), 0.02, g);
                self.eye(k, head.add(Vec2::new(0.07, 0.035)), 0.026, g);
                let gy = -0.02 * g.abs();
                self.beak(k, head.add(Vec2::new(0.11, -0.02)), head.add(Vec2::new(0.22 + 0.02 * g, -0.07 + gy)), 0.032);
                self.scarf_band(k, Vec2::new(0.02, 0.70 + bob), 0.19, 0.04, 0.0, Some(Vec2::new(0.1, 0.69 + bob)));
                self.hat(k, head.add(Vec2::new(0.0, 0.11)), Vec2::new(-0.1, 1.0).norm(), 0.26, 0.12);
                self.flipper(k, Vec2::new(0.19, 0.62 + bob), down, 1.0, fl(1, 1.0), 0.3, 1, 1.0, true);
                k.dot_part(Vec2::new(0.18, 0.62 + bob), 0.018, PenguinPart::Studs, 1.0);
            }
            View::Side => {
                self.flipper(k, Vec2::new(0.02, 0.65 + bob), down, 1.0, -0.1 - 0.5 * self.flip[0] + sway, 0.27, 0, 0.7, false);
                k.oval_part(Vec2::new(-0.01, 0.42 + bob), 0.19, 0.40, sway, PenguinPart::Tux, 1.0);
                k.oval_part(Vec2::new(0.08, 0.38 + bob), 0.10, 0.31, sway, PenguinPart::Belly, 0.95);
                k.poly_part(&[Vec2::new(-0.14, 0.12), Vec2::new(-0.27, 0.03), Vec2::new(-0.11, 0.05)], PenguinPart::Tux, 1.0);
                self.feet(k, [Vec2::new(0.04, 0.022 + lift), Vec2::new(0.09, 0.02 + lift2)], 0.09, 0.03, [0.0; 2]);
                let head = Vec2::new(0.04, 0.84 + bob);
                k.oval_part(head, 0.14, 0.135, 0.0, PenguinPart::Tux, 1.0);
                k.oval_part(head.add(Vec2::new(0.06, -0.025)), 0.045, 0.03, 0.0, PenguinPart::Cheeks, 1.0);
                self.eye(k, head.add(Vec2::new(0.06, 0.035)), 0.026, g);
                let reach = 0.12 * (1.0 - 0.5 * (-g).max(0.0));
                self.beak(k, head.add(Vec2::new(0.11, -0.01)), head.add(Vec2::new(0.11 + reach, -0.04 + 0.03 * g.max(0.0))), 0.03);
                self.scarf_band(k, Vec2::new(0.0, 0.70 + bob), 0.16, 0.04, 0.0, Some(Vec2::new(0.13, 0.69 + bob)));
                self.hat(k, head.add(Vec2::new(-0.02, 0.11)), Vec2::new(-0.25, 1.0).norm(), 0.25, 0.11);
                self.flipper(k, Vec2::new(-0.03, 0.64 + bob), down, 1.0, 0.1 + 0.6 * self.flip[1] + sway, 0.3, 1, 1.0, true);
                k.dot_part(Vec2::new(-0.03, 0.64 + bob), 0.018, PenguinPart::Studs, 1.0);
            }
            View::BackQ => {
                // the beak peeks past its head when it has something in mind that way
                let head = Vec2::new(-0.01, 0.84 + bob);
                if g > -0.25 { self.beak(k, head.add(Vec2::new(0.08, -0.02)), head.add(Vec2::new(0.2 + 0.03 * g, -0.04)), 0.028); }
                self.flipper(k, Vec2::new(0.17, 0.63 + bob), down, 1.0, fl(1, 1.0), 0.28, 1, 0.75, false);
                k.oval_part(Vec2::new(0.1, 0.38 + bob), 0.13, 0.31, sway, PenguinPart::Belly, 0.9);
                k.oval_part(Vec2::new(-0.03, 0.42 + bob), 0.22, 0.40, sway, PenguinPart::Tux, 1.0);
                k.poly_part(&[Vec2::new(-0.1, 0.1), Vec2::new(-0.13, -0.01), Vec2::new(0.0, 0.07)], PenguinPart::Tux, 1.0);
                self.feet(k, [Vec2::new(-0.08, 0.02 + lift), Vec2::new(0.06, 0.02 + lift2)], 0.05, 0.028, [0.0; 2]);
                k.oval_part(head, 0.145, 0.14, 0.0, PenguinPart::Tux, 1.0);
                self.scarf_band(k, Vec2::new(-0.02, 0.70 + bob), 0.19, 0.04, 0.0, None);
                self.hat(k, head.add(Vec2::new(0.0, 0.11)), Vec2::new(0.1, 1.0).norm(), 0.26, 0.12);
                self.flipper(k, Vec2::new(-0.21, 0.62 + bob), down, 1.0, fl(0, -1.0), 0.3, 0, 1.0, true);
                k.dot_part(Vec2::new(-0.2, 0.62 + bob), 0.018, PenguinPart::Studs, 1.0);
            }
            View::Back => {
                let head = Vec2::new(0.0, 0.84 + bob);
                if g.abs() > 0.25 { let s = g.signum(); self.beak(k, head.add(Vec2::new(s * 0.09, -0.02)), head.add(Vec2::new(s * (0.19 + 0.03 * g.abs()), -0.04)), 0.028); }
                k.oval_part(Vec2::new(0.0, 0.42 + bob), 0.24, 0.40, sway, PenguinPart::Tux, 1.0);
                k.poly_part(&[Vec2::new(-0.05, 0.1), Vec2::new(0.0, -0.01), Vec2::new(0.05, 0.1)], PenguinPart::Tux, 1.0);
                self.feet(k, [Vec2::new(-0.08, 0.02 + lift), Vec2::new(0.08, 0.02 + lift2)], 0.05, 0.028, [0.0; 2]);
                k.oval_part(head, 0.15, 0.14, 0.0, PenguinPart::Tux, 1.0);
                self.scarf_band(k, Vec2::new(0.0, 0.70 + bob), 0.2, 0.04, 0.0, None);
                self.hat(k, head.add(Vec2::new(0.0, 0.11)), Vec2::new(0.0, 1.0), 0.26, 0.12);
                self.flipper(k, Vec2::new(-0.21, 0.62 + bob), down, 1.0, fl(0, -1.0), 0.3, 0, 1.0, false);
                self.flipper(k, Vec2::new(0.21, 0.62 + bob), down, 1.0, fl(1, 1.0), 0.3, 1, 1.0, true);
                for s in [-1.0f32, 1.0] { k.dot_part(Vec2::new(s * 0.2, 0.62 + bob), 0.018, PenguinPart::Studs, 1.0); }
            }
        }
    }

    // roadmap: belly poses, the stage-flat cheat: seen a little from above,
    // so a penguin sliding at us is all head (beak at us, flippers out to the
    // sides, its back running away behind), and one sliding away is all feet
    // (soles at us, flippers out, the head beyond, a beak poking past it when
    // it has something in mind). Flippers lie flat along it at rest; `lift`
    // raises them off the snow in a flap. Loot rides on its back.
    fn draw_belly(&self, k: &mut Kit, pose: Pose, g: f32) {
        let lift = |s: usize| self.flip[s];
        match pose.view {
            View::Side => {
                let back = Vec2::new(-1.0, 0.0);
                self.flipper(k, Vec2::new(0.2, 0.27), back, -1.0, lift(0) + 0.05, 0.28, 0, 0.7, false);
                self.feet(k, [Vec2::new(-0.43, 0.12), Vec2::new(-0.41, 0.07)], 0.03, 0.065, [0.3, -0.2]);
                k.poly_part(&[Vec2::new(-0.38, 0.2), Vec2::new(-0.5, 0.24), Vec2::new(-0.38, 0.14)], PenguinPart::Tux, 1.0);
                k.oval_part(Vec2::new(0.0, 0.19), 0.42, 0.17, 0.0, PenguinPart::Tux, 1.0);
                k.oval_part(Vec2::new(0.03, 0.09), 0.37, 0.085, 0.0, PenguinPart::Belly, 0.95);
                self.scarf_band(k, Vec2::new(0.31, 0.2), 0.04, 0.14, 0.0, None);
                let head = Vec2::new(0.43, 0.2);
                k.oval_part(head, 0.13, 0.125, 0.0, PenguinPart::Tux, 1.0);
                k.oval_part(head.add(Vec2::new(0.04, -0.035)), 0.04, 0.03, 0.0, PenguinPart::Cheeks, 1.0);
                self.eye(k, head.add(Vec2::new(0.04, 0.03)), 0.024, g);
                self.beak(k, head.add(Vec2::new(0.1, -0.01)), head.add(Vec2::new(0.1 + 0.13 * (1.0 - 0.5 * (-g).max(0.0)), -0.02 + 0.03 * g)), 0.028);
                self.hat(k, head.add(Vec2::new(0.02, 0.1)), Vec2::new(0.55, 0.85).norm(), 0.22, 0.1);
                self.flipper(k, Vec2::new(0.18, 0.22), back, -1.0, lift(1), 0.3, 1, 1.0, true);
                k.dot_part(Vec2::new(0.18, 0.22), 0.018, PenguinPart::Studs, 1.0);
            }
            View::Front => {
                // feet: rarely in view, a heel or two past its back
                if self.flap > 0.0 { self.feet(k, [Vec2::new(-0.05, 0.43), Vec2::new(0.05, 0.43)], 0.03, 0.025, [0.0; 2]); }
                k.oval_part(Vec2::new(0.0, 0.30), 0.2, 0.13, 0.0, PenguinPart::Tux, 1.0);
                self.flipper(k, Vec2::new(-0.15, 0.25), Vec2::new(-1.0, 0.0), -1.0, lift(0), 0.26, 0, 1.0, false);
                self.flipper(k, Vec2::new(0.15, 0.25), Vec2::new(1.0, 0.0), 1.0, lift(1), 0.26, 1, 1.0, true);
                self.scarf_band(k, Vec2::new(0.0, 0.24), 0.15, 0.035, 0.0, None);
                let head = Vec2::new(0.0, 0.14);
                k.oval_part(head, 0.15, 0.135, 0.0, PenguinPart::Tux, 1.0);
                for s in [-1.0f32, 1.0] { k.oval_part(head.add(Vec2::new(s * 0.08, -0.03)), 0.04, 0.03, 0.0, PenguinPart::Cheeks, 1.0); self.eye(k, head.add(Vec2::new(s * 0.06, 0.035)), 0.024, g); }
                let gx = 0.04 * g;
                self.beak(k, head.add(Vec2::new(gx * 0.5, -0.0)), head.add(Vec2::new(gx, -0.11)), 0.035);
                self.hat(k, head.add(Vec2::new(0.0, 0.1)), Vec2::new(0.0, 1.0), 0.2, 0.11);
                for s in [-1.0f32, 1.0] { k.dot_part(Vec2::new(s * 0.15, 0.25), 0.018, PenguinPart::Studs, 1.0); }
            }
            View::Back => {
                let head = Vec2::new(0.0, 0.34);
                if g.abs() > 0.25 { let s = g.signum(); self.beak(k, head.add(Vec2::new(s * 0.08, 0.0)), head.add(Vec2::new(s * (0.19 + 0.03 * g.abs()), 0.01)), 0.026); }
                k.oval_part(head, 0.12, 0.11, 0.0, PenguinPart::Tux, 1.0);
                self.hat(k, head.add(Vec2::new(0.0, 0.08)), Vec2::new(0.0, 1.0), 0.18, 0.1);
                self.scarf_band(k, Vec2::new(0.0, 0.27), 0.13, 0.03, 0.0, None);
                k.oval_part(Vec2::new(0.0, 0.19), 0.2, 0.13, 0.0, PenguinPart::Tux, 1.0);
                self.flipper(k, Vec2::new(-0.15, 0.2), Vec2::new(-1.0, 0.0), -1.0, lift(0), 0.26, 0, 1.0, false);
                self.flipper(k, Vec2::new(0.15, 0.2), Vec2::new(1.0, 0.0), 1.0, lift(1), 0.26, 1, 1.0, true);
                k.poly_part(&[Vec2::new(-0.04, 0.09), Vec2::new(0.0, 0.0), Vec2::new(0.04, 0.09)], PenguinPart::Tux, 1.0);
                self.feet(k, [Vec2::new(-0.07, 0.06), Vec2::new(0.07, 0.06)], 0.045, 0.06, [0.35, -0.35]);
                for s in [-1.0f32, 1.0] { k.dot_part(Vec2::new(s * 0.15, 0.2), 0.018, PenguinPart::Studs, 1.0); }
            }
            View::FrontQ => {
                let a = -0.42f32;                              // its length runs down toward us, head first
                let fwd = Vec2::new(a.cos(), a.sin());
                let back = fwd.scale(-1.0);
                self.flipper(k, Vec2::new(0.06, 0.24), back, -1.0, lift(0), 0.24, 0, 0.7, false);
                self.feet(k, [Vec2::new(-0.33, 0.35), Vec2::new(-0.3, 0.31)], 0.03, 0.05, [0.4, 0.1]);
                k.oval_part(Vec2::new(0.02, 0.15), 0.32, 0.075, a, PenguinPart::Belly, 0.95);
                k.oval_part(Vec2::new(0.0, 0.22), 0.36, 0.14, a, PenguinPart::Tux, 1.0);
                self.scarf_band(k, Vec2::new(0.23, 0.14), 0.04, 0.12, a, None);
                let head = Vec2::new(0.31, 0.1);
                k.oval_part(head, 0.13, 0.12, 0.0, PenguinPart::Tux, 1.0);
                k.oval_part(head.add(Vec2::new(0.05, -0.035)), 0.045, 0.03, 0.0, PenguinPart::Cheeks, 1.0);
                self.eye(k, head.add(Vec2::new(-0.02, 0.04)), 0.02, g);
                self.eye(k, head.add(Vec2::new(0.06, 0.035)), 0.024, g);
                self.beak(k, head.add(Vec2::new(0.09, -0.03)), head.add(Vec2::new(0.2 + 0.02 * g, -0.09)), 0.028);
                self.hat(k, head.add(Vec2::new(-0.03, 0.09)), Vec2::new(0.1, 1.0).norm(), 0.2, 0.1);
                self.flipper(k, Vec2::new(0.12, 0.15), back, 1.0, lift(1), 0.28, 1, 1.0, true);
                k.dot_part(Vec2::new(0.12, 0.15), 0.018, PenguinPart::Studs, 1.0);
            }
            View::BackQ => {
                let a = 0.42f32;                               // its length runs up and away, head beyond
                let fwd = Vec2::new(a.cos(), a.sin());
                let back = fwd.scale(-1.0);
                let head = Vec2::new(0.3, 0.35);
                if g > -0.25 { self.beak(k, head.add(Vec2::new(0.08, -0.0)), head.add(Vec2::new(0.18 + 0.03 * g, 0.04)), 0.026); }
                k.oval_part(head, 0.12, 0.11, 0.0, PenguinPart::Tux, 1.0);
                self.hat(k, head.add(Vec2::new(0.0, 0.08)), Vec2::new(0.2, 1.0).norm(), 0.18, 0.1);
                self.flipper(k, Vec2::new(0.2, 0.33), back, 1.0, lift(1) + 0.05, 0.24, 1, 0.7, false);
                self.scarf_band(k, Vec2::new(0.2, 0.3), 0.04, 0.11, a, None);
                k.oval_part(Vec2::new(0.0, 0.2), 0.36, 0.13, a, PenguinPart::Tux, 1.0);
                self.flipper(k, Vec2::new(0.06, 0.15), back, -1.0, lift(0), 0.28, 0, 1.0, true);
                k.poly_part(&[Vec2::new(-0.3, 0.1), Vec2::new(-0.42, 0.04), Vec2::new(-0.29, 0.04)], PenguinPart::Tux, 1.0);
                self.feet(k, [Vec2::new(-0.33, 0.07), Vec2::new(-0.26, 0.04)], 0.04, 0.055, [0.6, 0.2]);
                k.dot_part(Vec2::new(0.06, 0.15), 0.018, PenguinPart::Studs, 1.0);
            }
        }
    }

    // roadmap: the scarf's tails: world chains (stepped in `step`), each
    // projected and widened on screen to the scarf's width there (narrowing
    // a little to the end): a rim pass, then the cloth, its weave laid along
    // the tail as the elves' is.
    fn draw_tails(&self, k: &mut Kit, per_world: f32) {
        const TAIL_W: f32 = 0.05;
        let Some(gm) = self.worn.get(Place::Neck) else { return };
        for t in (0..2).rev() {
            let nodes = &self.tails.nodes[t];
            if nodes.len() < 2 { continue; }
            // (as the body: a stage flat, its offset from the foot at the body's scale; true 3D splayed it off the neck)
            let pts: Vec<Vec2> = nodes.iter().map(|p| Vec2::new(k.c.x + (p[0] - self.at.x) * per_world, k.c.y + (p[1] - self.lift) * per_world)).collect();
            let n = pts.len();
            for (grow, rgb) in [(0.010, INK), (0.0, gm.cloth.base)] {
                let (mut left, mut right, mut uv_l, mut uv_r) = (Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n));
                let mut along = 0.0;
                for j in 0..n {
                    let d = pts[(j + 1).min(n - 1)].sub(pts[j.saturating_sub(1)]);
                    let dir = if d.len() > 1e-6 { d.norm() } else { Vec2::new(0.0, -1.0) };
                    let half = 0.5 * (TAIL_W * self.h * (1.0 - 0.15 * j as f32 / n as f32) + 2.0 * grow) * per_world;
                    let nrm = Vec2::new(-dir.y, dir.x).scale(half);
                    left.push(pts[j].add(nrm));
                    right.push(pts[j].sub(nrm));
                    if j > 0 { let q = [nodes[j][0] - nodes[j - 1][0], nodes[j][1] - nodes[j - 1][1], nodes[j][2] - nodes[j - 1][2]];
                               along += (q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt() / self.h; }
                    uv_l.push(Vec2::new(-0.5 * TAIL_W, along));
                    uv_r.push(Vec2::new(0.5 * TAIL_W, along));
                }
                let ring: Vec<Vec2> = left.iter().copied().chain(right.iter().rev().copied()).collect();
                let frame: Vec<Vec2> = uv_l.iter().copied().chain(uv_r.iter().rev().copied()).collect();
                let col = if grow > 0.0 { [INK[0], INK[1], INK[2], self.fade] } else { k.col(rgb, 0.92) };
                band(k.geo, k.aspect, &ring, col);
                if grow == 0.0 {
                    for l in &gm.cloth.layers {
                        let uvs: Vec<[f32; 2]> = frame.iter().map(|q| Cloth::uv(l, *q)).collect();
                        let ink = k.col([l.ink[0], l.ink[1], l.ink[2]], 0.92);
                        band_uv(k.geo, k.aspect, &ring, &uvs, [ink[0], ink[1], ink[2], l.ink[3] * self.fade], l.code);
                    }
                }
            }
        }
    }

    /// Room for this kind of thing? (A penguin collects whatever it can wear: better at it than the elves.)
    pub fn wants(&self, k: Kind) -> bool { self.worn.wants(k) }
    /// A start: a bout of flapping right now.
    pub fn flap_now(&mut self) { if self.lying() { self.flap = FLAP_BOUT; } else { self.flip_v[0] += 18.0; self.flip_v[1] -= 18.0; } }
    /// Room for it: on itself, or under a wing.
    pub fn can_take(&self, k: Kind) -> bool { self.worn.wants(k) || self.carried.len() < CARRY }
    /// Wear it if it can, else tuck it under a wing; handed back if there's no room at all.
    pub fn take_in(&mut self, g: Garment) -> Result<(), Garment> {
        match self.worn.put_on(g) {
            Ok(_) => Ok(()),
            Err(g) if self.carried.len() < CARRY => { self.carried.push(g); Ok(()) }
            Err(g) => Err(g),
        }
    }
    /// Something of `owner`'s, worn or carried (a chasing elf takes it back).
    pub fn give_back(&mut self, owner: Owner) -> Option<Garment> {
        if let Some(p) = self.worn.holding(owner) { return self.worn.take(p); }
        let k = self.carried.iter().position(|g| g.owner == owner)?;
        Some(self.carried.remove(k))
    }
    /// Everything it has on or under its wings (bowled over).
    pub fn strip_all(&mut self) -> Vec<Garment> { let mut v = self.worn.strip(); v.append(&mut self.carried); v }
}

// roadmap: the pantin kin. Five ways a penguin's cards can face (front, a
// front quarter, side, a back quarter, back), each mirrored by `dir`, and
// standing or on its belly: ten authored poses, eight directions each way.
// Which pose a heading wants: the turn off facing the viewer, in eighths of
// a turn, rounded, but held until the heading is a good way into the next
// eighth (hysteresis), so a swooping penguin doesn't flicker on a boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View { Front, FrontQ, Side, BackQ, Back }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose { pub belly: bool, pub view: View, pub dir: f32 }

const VIEWS: [View; 5] = [View::Front, View::FrontQ, View::Side, View::BackQ, View::Back];
const HOLD: f32 = 0.18;         // eighths of a turn past a boundary before it changes pose
pub const TURN_TIME: f32 = 0.25;
pub const KNOCKED: f32 = 3.5;
pub const CARRY: usize = 2;     // things it can't wear, carried under the wing (user: "wear what they can, carry the rest underwing")   // how long a bowled-over penguin lies on its back // the paper turn between poses (s); 0 swaps in an instant

impl Pose {
    pub fn for_heading(yaw: f32, belly: bool, was: Pose) -> Pose {
        let a = wrap(yaw);
        let f = a.abs() / (PI / 4.0);
        let now = VIEWS.iter().position(|v| *v == was.view).unwrap_or(0) as f32;
        let idx = if was.belly != belly || (f - now).abs() > 0.5 + HOLD { f.round().clamp(0.0, 4.0) } else { now };
        let view = VIEWS[idx as usize];
        let dir = if matches!(view, View::Front | View::Back) || a.abs() < 0.05 { was.dir } else { a.signum() };
        Pose { belly, view, dir }
    }
    /// Different cards? (Facing straight at us or away, mirroring changes nothing.)
    pub fn differs(&self, o: &Pose) -> bool {
        self.belly != o.belly || self.view != o.view || (!matches!(self.view, View::Front | View::Back) && self.dir != o.dir)
    }
    /// Does the neck (where a scarf's tails hang) face us, so tails go over the body?
    fn neck_toward_us(&self) -> bool {
        if self.belly { matches!(self.view, View::Side | View::BackQ | View::Back) } else { matches!(self.view, View::Front | View::FrontQ | View::Side) }
    }
    /// Where the scarf's tails hang from, in the pose's frame.
    fn neck(&self) -> Vec2 {
        match (self.belly, self.view) {
            (false, View::Front) => Vec2::new(0.07, 0.69), (false, View::FrontQ) => Vec2::new(0.1, 0.69), (false, View::Side) => Vec2::new(0.13, 0.69),
            (false, View::BackQ) => Vec2::new(-0.02, 0.7), (false, View::Back) => Vec2::new(0.0, 0.7),
            (true, View::Side) => Vec2::new(0.31, 0.2), (true, View::Front) => Vec2::new(0.0, 0.24), (true, View::Back) => Vec2::new(0.0, 0.27),
            (true, View::FrontQ) => Vec2::new(0.23, 0.14), (true, View::BackQ) => Vec2::new(0.2, 0.3),
        }
    }
}

pub fn wrap(a: f32) -> f32 { let mut a = (a + PI) % TAU; if a < 0.0 { a += TAU; } a - PI }

/// A pose's drawing kit: its frame (foot on screen, height, mirror, the
/// turn's squeeze) and haze; card shapes with an ink rim, plain or in cloth.
pub(crate) struct Kit<'g> {
    pub geo: &'g mut VertexBuffers<GpuVertex, u32>,
    pub c: Vec2, pub unit: f32, pub dir: f32, pub sx: f32, pub sy: f32, pub aspect: f32, pub hz: f32, pub far: [f32; 3], pub fade: f32, pub h: f32,
    pub over: f32, // 0 upright .. 1 over on its back (bowled): the pose turned a quarter about its middle and lowered
    pub pass: u8,  // 0 rim and fill as usual; 1 rims only (a silhouette pass); 2 fills only (cards run together)
    pub shop: &'g PaintShop, // how each species' parts are finished (livery.rs); stock where nobody has painted
}

impl Kit<'_> {
    pub(crate) fn to(&self, p: Vec2) -> Vec2 {
        let p = if self.over > 0.0 {
            let mid = Vec2::new(0.0, 0.42);
            p.sub(mid).rot(std::f32::consts::FRAC_PI_2 * self.over).add(Vec2::new(0.0, 0.42 - 0.2 * self.over))
        } else { p };
        Vec2::new(self.c.x + p.x * self.dir * self.sx * self.unit, self.c.y + p.y * self.sy * self.unit)
    }
    pub(crate) fn col(&self, rgb: [f32; 3], k: f32) -> [f32; 4] {
        let (hz, f) = (self.hz, self.far);
        [rgb[0] * k * (1.0 - hz) + f[0] * hz, rgb[1] * k * (1.0 - hz) + f[1] * hz, rgb[2] * k * (1.0 - hz) + f[2] * hz, self.fade]
    }
    pub(crate) fn ring(c: Vec2, rx: f32, ry: f32, rot: f32, grow: f32) -> Vec<Vec2> {
        (0..16).map(|j| { let a = j as f32 / 16.0 * TAU; c.add(Vec2::new((rx + grow) * a.cos(), (ry + grow) * a.sin()).rot(rot)) }).collect()
    }
    pub(crate) fn fill(&mut self, local: &[Vec2], col: [f32; 4]) {
        let pts: Vec<Vec2> = local.iter().map(|p| self.to(*p)).collect();
        fan(self.geo, self.aspect, &pts, col);
    }
    pub(crate) fn cloth(&mut self, local: &[Vec2], cloth: &Cloth, k: f32) {
        let pts: Vec<Vec2> = local.iter().map(|p| self.to(*p)).collect();
        for l in &cloth.layers {
            let uvs: Vec<[f32; 2]> = local.iter().map(|q| Cloth::uv(l, q.scale(self.h))).collect();
            let ink = self.col([l.ink[0], l.ink[1], l.ink[2]], k);
            fan_uv(self.geo, self.aspect, &pts, &uvs, [ink[0], ink[1], ink[2], l.ink[3] * self.fade], l.code);
        }
    }
    pub(crate) fn oval(&mut self, c: Vec2, rx: f32, ry: f32, rot: f32, rgb: [f32; 3], k: f32) {
        if self.pass != 2 { let ink = self.col(INK, 1.0); self.fill(&Kit::ring(c, rx, ry, rot, 0.018), ink); }
        if self.pass != 1 { let col = self.col(rgb, k); self.fill(&Kit::ring(c, rx, ry, rot, 0.0), col); }
    }
    pub(crate) fn oval_cloth(&mut self, c: Vec2, rx: f32, ry: f32, rot: f32, cloth: &Cloth, k: f32) {
        self.oval(c, rx, ry, rot, cloth.base, k);
        if self.pass != 1 { self.cloth(&Kit::ring(c, rx, ry, rot, 0.0), cloth, k); }
    }
    pub(crate) fn grown(pts: &[Vec2], by: f32) -> Vec<Vec2> {
        let m = pts.iter().fold(Vec2::new(0.0, 0.0), |s, p| s.add(*p)).scale(1.0 / pts.len() as f32);
        pts.iter().map(|p| { let d = p.sub(m); if d.len() > 1e-5 { p.add(d.norm().scale(by)) } else { *p } }).collect()
    }
    pub(crate) fn poly(&mut self, pts: &[Vec2], rgb: [f32; 3], k: f32) {
        if self.pass != 2 { let ink = self.col(INK, 1.0); self.fill(&Kit::grown(pts, 0.014), ink); }
        if self.pass != 1 { let col = self.col(rgb, k); self.fill(pts, col); }
    }
    pub(crate) fn poly_cloth(&mut self, pts: &[Vec2], cloth: &Cloth, k: f32) {
        self.poly(pts, cloth.base, k);
        if self.pass != 1 { self.cloth(pts, cloth, k); }
    }
    pub(crate) fn dot(&mut self, c: Vec2, r: f32, rgb: [f32; 3], k: f32) {
        if self.pass == 1 { return; }
        let col = self.col(rgb, k);
        self.fill(&Kit::ring(c, r, r, 0.0, 0.0), col);
    }

    // roadmap: a part drawn as the paint shop says. The ink rim first (as
    // oval and poly draw it), then the fill: a part with a patterned finish
    // is cloth (its uvs from the part's own frame, so the pattern rides with
    // the body and mirrors with it); a plain finish, or none, is a flat fill
    // in the shop's ink (its stock colour where nobody has painted). The
    // finish's effect goes on the fill's vertices only, never the rim, and
    // so does the part's tag (livery::part_tag): which part a click is on.
    fn part_fill(&mut self, ring: &[Vec2], part: Part, k: f32) { self.part_fill_toward(ring, part, k, None) }
    // (`toward`: a flat fill drawn part way to another colour: a reindeer's nose going black with soot)
    fn part_fill_toward(&mut self, ring: &[Vec2], part: Part, k: f32, toward: Option<([f32; 3], f32)>) {
        if self.pass == 1 { return; }
        let start = self.geo.vertices.len();
        let shop = self.shop;
        match shop.get(part) {
            Some(f) if f.cloth.spec.weave != crate::fabric::Weave::Plain => {
                let base = self.col(f.cloth.base, k);
                self.fill(ring, base);
                let cloth = f.cloth.clone();
                self.cloth(ring, &cloth, k);
            }
            _ => {
                let ink = shop.ink(part, [0.0; 3]);
                let ink = match toward { Some((to, t)) => [0, 1, 2].map(|i| ink[i] + (to[i] - ink[i]) * t), None => ink };
                let col = self.col(ink, k);
                self.fill(ring, col);
            }
        }
        // its effect, a sheet over the lot (fill and weave), in the part's own frame
        if let Some((o, base)) = shop.get(part).and_then(|f| f.over.map(|o| (o, f.cloth.base))) {
            let (g, i) = o.effect.inks(base);
            let (gc, ic) = (self.col([g[0], g[1], g[2]], k), self.col([i[0], i[1], i[2]], k));
            let pts: Vec<Vec2> = ring.iter().map(|p| self.to(*p)).collect();
            let body: Vec<Vec2> = ring.iter().map(|q| q.scale(self.h)).collect();
            crate::puppet::fan_fx(self.geo, self.aspect, &pts, &body, o, [gc[0], gc[1], gc[2], g[3] * self.fade], [ic[0], ic[1], ic[2], i[3] * self.fade]);
        }
        let fx = part_tag(pack_fx(shop.get(part).and_then(|f| f.over)), part.k); // and which part it is (the tuner's clicks)
        for v in &mut self.geo.vertices[start..] { v.fx = fx; }
    }
    pub(crate) fn oval_part(&mut self, c: Vec2, rx: f32, ry: f32, rot: f32, part: impl Into<Part>, k: f32) {
        if self.pass != 2 { let ink = self.col(INK, 1.0); self.fill(&Kit::ring(c, rx, ry, rot, 0.018), ink); }
        self.part_fill(&Kit::ring(c, rx, ry, rot, 0.0), part.into(), k);
    }
    pub(crate) fn poly_part(&mut self, pts: &[Vec2], part: impl Into<Part>, k: f32) {
        if self.pass != 2 { let ink = self.col(INK, 1.0); self.fill(&Kit::grown(pts, 0.014), ink); }
        self.part_fill(pts, part.into(), k);
    }
    /// An oval part whose flat fill leans toward another colour by `t` (a sooty nose).
    pub(crate) fn oval_part_toward(&mut self, c: Vec2, rx: f32, ry: f32, rot: f32, part: impl Into<Part>, k: f32, to: [f32; 3], t: f32) {
        if self.pass != 2 { let ink = self.col(INK, 1.0); self.fill(&Kit::ring(c, rx, ry, rot, 0.018), ink); }
        self.part_fill_toward(&Kit::ring(c, rx, ry, rot, 0.0), part.into(), k, Some((to, t)));
    }
    /// A polygon part whose flat fill leans toward another colour by `t` (a snow-bear's fur warming).
    pub(crate) fn poly_part_toward(&mut self, pts: &[Vec2], part: impl Into<Part>, k: f32, to: [f32; 3], t: f32) {
        if self.pass != 2 { let ink = self.col(INK, 1.0); self.fill(&Kit::grown(pts, 0.014), ink); }
        self.part_fill_toward(pts, part.into(), k, Some((to, t)));
    }
    /// A stick of card from a to b, `w` wide, ink-rimmed: a leg's card, an antler's beam or tine, a strap.
    pub(crate) fn stick_part(&mut self, a: Vec2, b: Vec2, w: f32, part: impl Into<Part>, k: f32) {
        self.stick_part_toward(a, b, w, 0.3, part, k, [0.0; 3], 0.0);
    }
    /// A stick whose ends reach `reach` widths past a and b, its fill leaning toward `to` by `t`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn stick_part_toward(&mut self, a: Vec2, b: Vec2, w: f32, reach: f32, part: impl Into<Part>, k: f32, to: [f32; 3], t: f32) {
        let d = b.sub(a);
        if d.len() < 1e-5 { return; }
        let n = Vec2::new(-d.y, d.x).norm().scale(0.5 * w);
        let e = d.norm().scale(reach * w);
        self.poly_part_toward(&[a.sub(e).add(n), b.add(e).add(n), b.add(e).sub(n), a.sub(e).sub(n)], part, k, to, t);
    }
    /// A part too small for a rim (a stud): the fill only, as dot draws.
    pub(crate) fn dot_part(&mut self, c: Vec2, r: f32, part: impl Into<Part>, k: f32) {
        self.part_fill(&Kit::ring(c, r, r, 0.0, 0.0), part.into(), k);
    }
}

pub(crate) fn fan(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ring: &[Vec2], color: [f32; 4]) {
    if ring.len() < 3 { return; }
    let c = ring.iter().fold(Vec2::new(0.0, 0.0), |s, p| s.add(*p)).scale(1.0 / ring.len() as f32);
    let base = geo.vertices.len() as u32;
    geo.vertices.push(GpuVertex::flat([c.x / aspect, c.y], color));
    for p in ring { geo.vertices.push(GpuVertex::flat([p.x / aspect, p.y], color)); }
    let n = ring.len() as u32;
    for k in 0..n { geo.indices.extend_from_slice(&[base, base + 1 + k, base + 1 + (k + 1) % n]); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn on_its_belly_its_flippers_lie_flat_and_flap_in_bouts_more_when_pushing() {
        let mut rng = Rng::new(3);
        let lazy_and_busy: Vec<(f32, f32)> = [0.0f32, 1.0].iter().map(|&push| {
            let mut p = Penguin::new(1, Vec2::new(0.0, 4.0), &mut rng);
            p.speed = 2.0; p.push = push;
            let (mut flat, mut up) = (0.0, 0.0);
            for _ in 0..(60 * 60) { p.step(1.0 / 60.0); if p.flip[0] < 0.15 { flat += 1.0; } if p.flip[0] > 0.4 { up += 1.0; } }
            (flat / 3600.0, up / 3600.0)
        }).collect();
        let ((flat0, up0), (_, up1)) = (lazy_and_busy[0], lazy_and_busy[1]);
        assert!(flat0 > 0.7, "at its ease its flippers lie flat most of the time ({flat0:.2})");
        assert!(up0 > 0.005, "but it does flap now and then ({up0:.3})");
        assert!(up1 > 2.0 * up0, "and more when it's pushing uphill ({up1:.3} vs {up0:.3})");
    }

    #[test]
    fn a_pose_holds_on_a_boundary_and_turns_once_past_it() {
        // wobbling either side of the front/front-quarter boundary (an eighth's
        // half) by less than the hold: no turn; well past it: one paper turn
        let mut rng = Rng::new(4);
        let mut p = Penguin::new(1, Vec2::new(0.0, 4.0), &mut rng);
        let edge = 0.5 * PI / 4.0;
        p.yaw = edge - 0.1; p.shown = Pose::for_heading(p.yaw, true, p.shown);
        assert_eq!(p.shown.view, View::Front);
        let mut turns = 0;
        for j in 0..600 {
            p.yaw = edge + 0.1 * (j as f32 * 0.05).sin();
            let was = p.turn.is_some();
            p.step(1.0 / 60.0);
            if !was && p.turn.is_some() { turns += 1; }
        }
        assert_eq!(turns, 0, "flickered on the boundary");
        p.yaw = 0.8;
        for _ in 0..60 { let was = p.turn.is_some(); p.step(1.0 / 60.0); if !was && p.turn.is_some() { turns += 1; } }
        assert_eq!((turns, p.shown.view), (1, View::FrontQ), "one turn to the quarter view");
    }

    // roadmap: every pose a penguin can be drawn in, one penguin each: standing
    // and on its belly in each of the five views, and bowled over. Each is
    // posed by yaw and tilt and stepped until its paper turn settles; placed
    // close (z 1.5) so no haze mixes into its colours.
    fn every_pose() -> Vec<(String, Penguin)> {
        let mut out = Vec::new();
        let mut rng = Rng::new(5);
        for belly in [false, true] {
            for (name, yaw) in [("front", 0.0f32), ("front_q", 0.8), ("side", 1.57), ("back_q", 2.35), ("back", 3.1)] {
                let mut p = Penguin::new(1, Vec2::new(0.0, 1.5), &mut rng);
                p.tilt = if belly { LIE } else { 0.0 };
                p.tilt_to = p.tilt;
                p.yaw = yaw;
                p.flap = if belly { 0.5 } else { 0.0 }; // a flap shows the feet that ride past a sliding back
                for _ in 0..30 { p.step(0.05); }
                out.push((format!("{}_{name}", if belly { "belly" } else { "up" }), p));
            }
        }
        let mut p = Penguin::new(1, Vec2::new(0.0, 1.5), &mut rng);
        p.tilt = 0.0; p.tilt_to = 0.0;
        for _ in 0..10 { p.step(0.05); }
        p.knocked = KNOCKED - 0.4;
        out.push(("bowled_over".into(), p));
        out
    }

    /// A livery with every penguin part in its own loud colour, none of them any stock ink.
    fn numbers() -> crate::livery::PaintShop { crate::livery::numbers::loud(crate::livery::Species::Penguin) }

    // roadmap: the paint-by-numbers check (livery::numbers) over every pose a
    // penguin can be drawn in: a part drawn with a bare constant, or a part
    // that shows nowhere, fails it.
    #[test]
    fn every_part_is_named_in_every_pose_paint_by_numbers() {
        let cam = Camera::new(1.0 / 8.0, crate::scene::horizon(0.0));
        let poses = every_pose();
        let draws: Vec<(String, Box<dyn Fn(&mut VertexBuffers<GpuVertex, u32>, &crate::livery::PaintShop)>)> = poses.into_iter()
            .map(|(n, p)| { let cam = cam.clone(); (n, Box::new(move |g: &mut VertexBuffers<GpuVertex, u32>, s: &crate::livery::PaintShop| p.draw(g, &cam, 16.0 / 9.0, s)) as Box<dyn Fn(&mut _, &_)>) }).collect();
        let refs: Vec<(String, &dyn Fn(&mut VertexBuffers<GpuVertex, u32>, &crate::livery::PaintShop))> = draws.iter().map(|(n, f)| (n.clone(), f.as_ref())).collect();
        crate::livery::numbers::check(crate::livery::Species::Penguin, &refs);
    }

    // roadmap: the contact sheet for eyes: every pose in the loud livery
    // (top), then the same poses in a pink gingham tux with frost noted on it
    // (bottom: the pattern riding the body, mirrored with it). out/penguin_numbers.png.
    // cargo test --release mirror_penguin_numbers -- --ignored --nocapture
    #[test]
    #[ignore]
    fn mirror_penguin_numbers() {
        use crate::fabric::{Cloth, Spec, Weave};
        use crate::livery::{Effect, Finish, Overlay, PenguinPart};
        let loud = numbers();
        let mut pink = crate::livery::PaintShop::stock();
        pink.set(PenguinPart::Tux, Finish::with(Cloth::from_spec(Spec::new(Weave::Gingham, &[[0.58, 0.29, 0.36], [0.45, 0.12, 0.22]])), Some(Overlay::new(Effect::Frost))));
        pink.set(PenguinPart::Flippers, Finish::plain([0.45, 0.12, 0.22]));
        let poses = every_pose();
        let (w, h) = (1650usize, 420usize);
        let a = w as f32 / h as f32;
        let mut geo = VertexBuffers::new();
        let n = poses.len() as f32;
        for (row, shop) in [&loud, &pink].into_iter().enumerate() {
            for (i, (_, p)) in poses.iter().enumerate() {
                let cam = Camera::new(1.0 / 8.0, crate::scene::horizon(0.0));
                let start = geo.vertices.len();
                p.draw(&mut geo, &cam, 1.0, shop);
                // fit each into its cell: the cells run across, two rows
                let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
                for v in &geo.vertices[start..] { for j in 0..2 { lo[j] = lo[j].min(v.pos[j]); hi[j] = hi[j].max(v.pos[j]); } }
                let cw = 2.0 * a / n;
                let k = (0.85 * cw / (hi[0] - lo[0]).max(1e-4)).min(0.85 / (hi[1] - lo[1]).max(1e-4));
                let (cx, cy) = (-a + cw * (i as f32 + 0.5), 0.5 - row as f32);
                for v in &mut geo.vertices[start..] {
                    v.pos = [(cx + (v.pos[0] - 0.5 * (lo[0] + hi[0])) * k) / a, cy + (v.pos[1] - 0.5 * (lo[1] + hi[1])) * k];
                }
            }
        }
        std::fs::create_dir_all("out").unwrap();
        crate::mirror::save_png("out/penguin_numbers.png", &crate::mirror::raster(&geo, w, h, 2, crate::gpu::CLEAR_RGB), w, h).unwrap();
        eprintln!("out/penguin_numbers.png: {}", poses.iter().map(|p| p.0.as_str()).collect::<Vec<_>>().join(" "));
    }

    #[test]
    fn a_penguin_gets_up_off_its_belly_and_waddles_with_floppy_flippers() {
        let mut rng = Rng::new(2);
        let mut p = Penguin::new(1, Vec2::new(0.0, 4.0), &mut rng);
        assert!(p.lying(), "it arrives on its belly");
        p.tilt_to = 0.0;
        p.speed = 0.45;
        for _ in 0..120 { p.step(1.0 / 60.0); }
        assert!(p.upright(), "and gets up");
        let mut lo = f32::MAX; let mut hi = f32::MIN;
        for _ in 0..240 { p.step(1.0 / 60.0); lo = lo.min(p.flip[0]); hi = hi.max(p.flip[0]); }
        assert!(hi - lo > 0.1, "flippers flop as it waddles ({lo:.2}..{hi:.2})");
        let cam = Camera::new(1.0 / 8.0, crate::scene::horizon(0.0));
        let mut geo = VertexBuffers::new();
        for yaw in [0.0, 0.8, 1.57, 3.0] { p.yaw = yaw; p.draw(&mut geo, &cam, 16.0 / 9.0, crate::livery::PaintShop::stock_ref()); }
        p.tilt = LIE; p.speed = 2.0;
        p.draw(&mut geo, &cam, 16.0 / 9.0, crate::livery::PaintShop::stock_ref());
        assert!(!geo.indices.is_empty() && geo.vertices.iter().all(|v| v.pos.iter().all(|c| c.is_finite()) && v.color.iter().take(3).all(|c| *c <= 0.61)));
    }

    #[test]
    #[ignore]
    fn mirror_penguin_sheet() {
        // three rows: standing in eight directions; belly-down in eight; then
        // dressed and gazing ones (and one caught mid-turn)
        use crate::mirror::{raster, save_png};
        use crate::wear::{Garment, Owner};
        use crate::fabric::{royal, candy_plaid, holly_plaid, Cloth, GOLD, GREEN};
        let (w, h) = (1800usize, 1000usize);
        let a = w as f32 / h as f32;
        let cam = Camera::level(3.4, 0.6);
        let mut geo = VertexBuffers::new();
        let mut rng = Rng::new(9);
        let dirs: [f32; 8] = std::array::from_fn(|k| std::f32::consts::FRAC_PI_4 * if k <= 4 { k as f32 } else { k as f32 - 8.0 });
        let dress = |p: &mut Penguin, scarf: bool, mitts: bool, hat: bool| {
            let g = |kind, c: Cloth| Garment { kind, cloth: c, length: 0.3, owner: Owner(5) };
            if scarf { let _ = p.worn.put_on(g(Kind::Scarf, royal())); }
            if hat { let _ = p.worn.put_on(g(Kind::Hat, candy_plaid())); }
            if mitts { for c in [Cloth::plain(GOLD), holly_plaid(), Cloth::plain(GREEN), candy_plaid()] { let _ = p.worn.put_on(g(Kind::Mitten, c)); } p.hoard = 2; }
        };
        let mut make = |x: f32, lift: f32, yaw: f32, lie: bool, steps: usize, gaze: Option<f32>, kit: (bool, bool, bool)| {
            let mut p = Penguin::new(1, Vec2::new(x, 8.0), &mut rng);
            p.yaw = yaw; p.heading = yaw;
            p.tilt = if lie { LIE } else { 0.0 }; p.tilt_to = p.tilt;
            p.shown = Pose::for_heading(yaw, lie, Pose { belly: lie, view: View::Front, dir: 1.0 });
            p.speed = if lie { 2.0 } else { 0.0 };
            p.gaze = gaze.map(|gx| Vec2::new(x + gx, 8.0));
            dress(&mut p, kit.0, kit.1, kit.2);
            p.hoard = 3; // loot under the wing in every pose
            if kit.1 && kit.0 {
                // dressed to the gills: the spares go under a wing
                p.carried.push(Garment { kind: Kind::Mitten, cloth: royal(), length: 0.0, owner: Owner(6) });
                p.carried.push(Garment { kind: Kind::Scarf, cloth: Cloth::plain(GREEN), length: 0.3, owner: Owner(6) });
            }
            p.lift = lift;
            for _ in 0..steps { p.step(1.0 / 60.0); }
            p
        };
        let mut all = Vec::new();
        for (j, y) in dirs.iter().enumerate() { all.push(make(-3.5 + 1.0 * j as f32, 2.0, *y, false, 30, None, (false, false, false))); }
        for (j, y) in dirs.iter().enumerate() { all.push(make(-3.5 + 1.0 * j as f32, 0.6, *y, true, 30, None, (false, false, false))); }
        let extra: [(f32, bool, Option<f32>, (bool, bool, bool)); 7] = [
            (0.0, false, None, (true, true, true)),
            (2.356, false, Some(1.5), (true, true, false)),
            (std::f32::consts::PI, false, Some(-1.5), (true, false, true)),
            (0.0, true, None, (true, true, true)),
            (std::f32::consts::PI, true, Some(1.5), (true, true, false)),
            (1.571, true, None, (true, true, true)),
            (-2.356, true, Some(-1.0), (true, false, true)),
        ];
        for (j, (y, lie, gz, kit)) in extra.iter().enumerate() { all.push(make(-3.5 + 1.0 * j as f32, -0.9, *y, *lie, 30, *gz, *kit)); }
        // the last: caught a third of the way through a paper turn
        let mut t = make(-3.5 + 7.0, -0.9, 0.785, false, 30, None, (true, false, false));
        t.yaw = 2.356; t.step(1.0 / 60.0); for _ in 0..4 { t.step(1.0 / 60.0); }
        all.push(t);
        for p in &all { p.draw(&mut geo, &cam, a, crate::livery::PaintShop::stock_ref()); }
        save_png("/home/claude/out/penguins.png", &raster(&geo, w, h, 2, crate::gpu::CLEAR_RGB), w, h).unwrap();
    }
}
