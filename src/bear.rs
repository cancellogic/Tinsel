// bear — the polar bear (user, sessions 2 and 3): singular, often far off
// on the peaks, coming down nose-first now and then; sits and looks about
// till something's worth the time; walks away on all fours with its butt to
// us; stands to maul (we see only its back, paws going up and down, its head
// tossing), to scratch its back on a pine, to top a tree with its own ice
// snowflake star; builds snowmen from parts it keeps in its fur. A fed bear
// is a happy, harmless bear.
//
// This file is the bear's body, a paper pantin like the penguin: authored
// card sets per stance and view, mirrored to the way it faces, with the same
// paper turn between them (edge-on and open again; a flop on y when it
// rears up, drops down or sits). What it does is the green's business.

#![allow(dead_code)]

use crate::camera::Camera;
use crate::draw::{GpuVertex, VertexBuffers};
use crate::ground::{far_snow, haze};
use crate::livery::{BearPart as B, PaintShop};
use crate::penguin::{wrap, Kit, View, TURN_TIME};
use crate::sim::{Rng, Vec2};
use crate::wear::{plans, Kind, Place, Tails, Worn};
use std::f32::consts::{PI, TAU};

// its fur, inner ears, nose and claws are its parts (livery.rs: BearPart, stock as they always were); its pads are
// each bear's own (pink, blue, black: don't ask, don't tell) and its eyes no part of it
const EYE: [f32; 3] = [0.02, 0.02, 0.03]; // a cool black (as the ink is): the eyes once shared the nose's colour
const SNOW_FUR: [f32; 3] = [0.55, 0.56, 0.58];   // a snow-bear's white (as draw_snowbear's)
const WARM_UP: f32 = 60.0;                        // user: a woken snow-bear goes white to cream over a minute
pub const PAD: [f32; 3] = [0.12, 0.11, 0.12];   // black pads (the usual)
pub const PAD_PINK: [f32; 3] = [0.5, 0.26, 0.3];  // user: pink hints she...
pub const PAD_BLUE: [f32; 3] = [0.27, 0.36, 0.5]; // ...light blue hints he; black, who's to say (don't ask, don't tell)
const TEAR: [f32; 3] = [0.32, 0.45, 0.58];
pub const AMBLE: f32 = 0.8;       // its walk (world units/s)
const STRIDE_HZ: f32 = 0.9;       // strides a second at an amble
const HOLD: f32 = 0.18;           // eighths of a turn past a boundary before its view changes

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stance { Fours, Standing, Sitting }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BPose { pub stance: Stance, pub view: View, pub dir: f32 }

const VIEWS: [View; 5] = [View::Front, View::FrontQ, View::Side, View::BackQ, View::Back];

impl BPose {
    // roadmap: the view a heading wants, as the penguin's (eighths of a turn,
    // held past each boundary); standing and sitting have only front, side
    // and back cards, so a quarter view snaps to the nearer of those.
    pub fn for_heading(yaw: f32, stance: Stance, was: BPose) -> BPose {
        let a = wrap(yaw);
        let f = a.abs() / (PI / 4.0);
        let now = VIEWS.iter().position(|v| *v == was.view).unwrap_or(0) as f32;
        let idx = if was.stance != stance || (f - now).abs() > 0.5 + HOLD { f.round().clamp(0.0, 4.0) } else { now };
        let mut view = VIEWS[idx as usize];
        if stance != Stance::Fours {
            view = match view { View::FrontQ => if f < 1.0 { View::Front } else { View::Side }, View::BackQ => if f > 3.0 { View::Back } else { View::Side }, v => v };
        }
        let dir = if matches!(view, View::Front | View::Back) || a.abs() < 0.05 { was.dir } else { a.signum() };
        BPose { stance, view, dir }
    }
    pub fn differs(&self, o: &BPose) -> bool {
        self.stance != o.stance || self.view != o.view || (!matches!(self.view, View::Front | View::Back) && self.dir != o.dir)
    }
}

pub struct Bear {
    pub id: u64,
    pub at: Vec2,
    pub lift: f32,
    pub yaw: f32,          // 0 facing us, +pi/2 screen right
    pub h: f32,            // scale (an elf is about 1; a bear on all fours stands about as tall)
    pub speed: f32,
    pub stance: Stance,    // what it's doing with its legs (the pose follows, by a paper flop)
    pub worn: Worn,        // a hat or cap, a scarf, mittens on its forepaws, mittens or socks behind
    pub fade: f32,
    pub far: bool,         // off on the high ridges: small and mostly haze
    pub look: f32,         // -1..1: its head turned to one side or the other (sitting, it looks about)
    pub sniff: f32,        // 0..1: nose up, testing the air
    pub maul: f32,         // 0..1: standing, paws going up and down, head tossing (we see its back)
    pub wiggle: f32,       // 0..1: scratching its back on a pine
    pub reach: f32,        // 0..1: standing, both paws up high (topping a tree with its star)
    pub wind: f32,
    pub clock: f32,
    pub tears: f32,        // 0..1: weeping (poor Yorick): drops fall from its eyes
    pub clap: f32,         // 0..1: sitting, clapping its forepaws (the soliloquy's end)
    pub pads: [f32; 3],    // its paw pads' colour (seen sitting face-on, or a hind sole lifted)
    pub snow: f32,         // 1 just woken from a snow-bear .. 0 cream (WARM_UP: white to cream over a minute)
    phase: f32,
    shown: BPose,
    turn: Option<(BPose, f32)>,
    tails: Tails,
    seed: u32,
}

impl Bear {
    pub fn new(id: u64, at: Vec2, rng: &mut Rng) -> Bear {
        Bear {
            id, at, lift: 0.0, yaw: 0.0, h: 1.0 + 0.12 * rng.unit(), speed: 0.0, stance: Stance::Fours, worn: Worn::body(plans::BEAR),
            fade: 1.0, far: false, look: 0.0, sniff: 0.0, maul: 0.0, wiggle: 0.0, reach: 0.0, wind: 0.0, clock: rng.unit() * 10.0, snow: 0.0, tears: 0.0, clap: 0.0, pads: PAD, phase: rng.unit(),
            shown: BPose { stance: Stance::Fours, view: View::Front, dir: 1.0 }, turn: None, tails: Tails::default(), seed: (rng.unit() * 1e6) as u32,
        }
    }

    pub fn shown(&self) -> BPose { self.shown }
    /// Its fur: cream, or still part snow if it was a snow-bear a minute ago.
    /// Straight into the pose its heading and stance want, no paper turn (placed, not arriving).
    pub fn snap_pose(&mut self) { self.shown = BPose::for_heading(self.yaw, self.stance, self.shown); self.shown.stance = self.stance; self.turn = None; }

    // roadmap: one step: the stride advances with speed; the pose follows
    // the heading and stance by the paper turn (TURN_TIME; changing stance
    // flops on y instead of squeezing on x); a scarf's tails hang from its
    // neck as the elves' do.
    pub fn step(&mut self, dt: f32) {
        self.snow = (self.snow - dt / WARM_UP).max(0.0);
        self.clock += dt;
        self.phase += STRIDE_HZ * (self.speed / AMBLE).min(1.6) * dt;
        match self.turn {
            None => {
                let want = BPose::for_heading(self.yaw, self.stance, self.shown);
                if want.differs(&self.shown) { if TURN_TIME > 0.0 { self.turn = Some((want, 0.0)); } else { self.shown = want; } }
            }
            Some((to, t)) => {
                let t = t + dt / TURN_TIME;
                if t >= 1.0 { self.shown = to; self.turn = None; }
                else { let to = if t < 0.5 { BPose::for_heading(self.yaw, self.stance, to) } else { to }; self.turn = Some((to, t)); }
            }
        }
        if let Some(g) = self.worn.get(Place::Neck) {
            // hung from the band as drawn: the pose on show, squeezed mid-turn
            let (pose, sx, sy) = self.on_show();
            let n = Bear::neck(pose);
            // (on all fours the band bobs with the gait, as drawn)
            let bob = if pose.stance == Stance::Fours { 0.02 * (self.speed / AMBLE).min(1.0) * ((self.phase * 2.0 * TAU).sin()).abs() } else { 0.0 };
            let a = [self.at.x + n.x * pose.dir * sx * self.h, self.lift + (n.y + bob) * sy * self.h, self.at.y - 0.03];
            let b = [a[0] - 0.03 * pose.dir * self.h, a[1], a[2]];
            let lens = [g.length * self.h * 1.3, 0.95 * g.length * self.h];
            for _ in 0..2 { self.tails.step([a, b], lens, self.lift, self.wind, self.clock, 0.5 * dt); }
        }
    }

    /// How far its scarf's tails start from the band as drawn right now, in its heights (a check).
    #[cfg(test)]
    pub fn scarf_gap(&self) -> Option<f32> {
        self.worn.get(Place::Neck)?;
        let (pose, sx, sy) = self.on_show();
        let n = Bear::neck(pose);
        let bob = if pose.stance == Stance::Fours { 0.02 * (self.speed / AMBLE).min(1.0) * ((self.phase * 2.0 * TAU).sin()).abs() } else { 0.0 };
        let a = [self.at.x + n.x * pose.dir * sx * self.h, self.lift + (n.y + bob) * sy * self.h];
        let q = self.tails.nodes[0].first()?;
        Some(((a[0] - q[0]).powi(2) + (a[1] - q[1]).powi(2)).sqrt() / self.h)
    }

    /// Where its scarf sits (and its tails hang from), in the pose's frame.
    /// Where the scarf's band sits, per pose (it must match each draw_* call's scarf exactly: the tails hang from here).
    fn neck(p: BPose) -> Vec2 {
        match (p.stance, p.view) {
            (Stance::Fours, View::Side) => Vec2::new(0.66, 0.72), (Stance::Fours, View::FrontQ) => Vec2::new(0.42, 0.66),
            (Stance::Fours, View::Front) => Vec2::new(0.0, 0.62), (Stance::Fours, View::BackQ) => Vec2::new(0.55, 0.85),
            (Stance::Fours, View::Back) => Vec2::new(0.0, 0.95),
            (Stance::Standing, View::Front) => Vec2::new(0.0, 1.66), (Stance::Standing, View::Back) => Vec2::new(0.0, 1.68),
            (Stance::Standing, _) => Vec2::new(0.12, 1.62),
            (Stance::Sitting, View::Front) => Vec2::new(0.0, 1.16), (Stance::Sitting, View::Back) => Vec2::new(0.0, 1.17),
            (Stance::Sitting, _) => Vec2::new(0.22, 1.14),
        }
    }

    /// The pose on show and its squeeze (x) right now: mid-turn, the new pose once it's past edge-on.
    fn on_show(&self) -> (BPose, f32, f32) {
        match self.turn {
            None => (self.shown, 1.0, 1.0),
            Some((to, t)) => {
                let flop = to.stance != self.shown.stance;
                let (p, sq) = if t < 0.5 { (self.shown, 1.0 - 2.0 * t) } else { (to, 2.0 * t - 1.0) };
                if flop { (p, 1.0, 0.45 + 0.55 * sq) } else { (p, sq.max(0.03), 1.0) }
            }
        }
    }

    // roadmap: draw it: the pose on show (mid-turn, squeezed edge-on or
    // flopped), from its own cards; then a scarf's tails in the world.
    // roadmap: where its marionette strings tie on (user, session 3: "head and
    // rump and front feet"), in the world: along its length (front where it
    // faces), up, and across in depth; its head and forepaws rise as it
    // stands (mauling, reaching up a pine). Approximate: at a bear's size on
    // screen a string's foot is a pixel or two.
    /// Its strings' tie-on points: head, rump, the two forepaws.
    pub fn string_ties(&self) -> Vec<[f32; 3]> {
        let (f, d) = (self.yaw.sin(), 0.35 * self.yaw.cos());
        let up = self.maul.max(self.reach);
        let at = |along: f32, rise: f32, across: f32| [self.at.x + along * self.h * f, self.lift + rise * self.h, self.at.y - along * self.h * d + across * self.h];
        vec![at(0.45, 0.75 + 0.6 * up, 0.0), at(-0.42, 0.62, 0.0), at(0.30, 0.10 + 1.0 * up, -0.08), at(0.30, 0.10 + 1.0 * up, 0.08)]
    }

    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, cam: &Camera, aspect: f32, shop: &PaintShop) {
        let Some(c) = cam.project(self.at.x, self.lift, self.at.y) else { return };
        let Some(u) = cam.project(self.at.x, self.lift + 1.0, self.at.y) else { return };
        let per_world = (u.y - c.y).abs();
        let (pose, sx, sy) = self.on_show(); // (the scarf's tails hang from the same pose: see step)
        let hz = if self.far { 0.78f32.max(haze(self.at.y)) } else { haze(self.at.y) * 0.9 };
        let mut k = Kit { shop, geo, c, unit: per_world * self.h, dir: pose.dir, sx, sy, aspect, hz, far: far_snow(), fade: self.fade, h: self.h, over: 0.0, pass: 0 };
        // roadmap: two passes (user, session 3: the body's cards shouldn't show
        // their seams: "highlighting our bear has knees and elbows... isn't a
        // great look"). First every body card's ink rim (a silhouette), then
        // every body card's fill on top: the fur runs together, with one line
        // round the outside. Face, paws, tail and what it wears are details:
        // skipped in the silhouette pass, drawn whole (rim and all) in turn.
        for pass in [1u8, 2] {
            k.pass = pass;
            match pose.stance {
                Stance::Fours => self.draw_fours(&mut k, pose.view),
                Stance::Standing => self.draw_standing(&mut k, pose.view),
                Stance::Sitting => self.draw_sitting(&mut k, pose.view),
            }
        }
        k.pass = 0;
        self.draw_tails(&mut k, per_world);
    }

    /// A thick limb: upper card from the hip/shoulder at `a` (0 hangs straight down), lower from the
    /// knee bent by `bend`; a paw at the end (a mitten or socks on it if worn there), soles shown if `sole`.
    #[allow(clippy::too_many_arguments)]
    fn limb(&self, k: &mut Kit, hip: Vec2, a: f32, bend: f32, lens: (f32, f32), w: f32, shade: f32, paw: Option<Place>, sole: bool) -> Vec2 {
        let knee = hip.add(Vec2::new(0.0, -lens.0).rot(a));
        let foot = knee.add(Vec2::new(0.0, -lens.1).rot(a + bend));
        self.stick(k, hip, knee, w, shade);
        self.stick(k, knee, foot, 0.88 * w, shade);
        let worn = paw.and_then(|p| self.worn.get(p));
        Bear::detail(k, |k| match worn {
            Some(g) => k.oval_cloth(foot, 0.62 * w, 0.4 * w, a + bend, &g.cloth, 0.95 * shade),
            None => {
                k.oval_part_toward(foot, 0.6 * w, 0.36 * w, a + bend, B::Fur, shade, SNOW_FUR, self.snow);
                if sole { k.oval(foot, 0.36 * w, 0.22 * w, a + bend, self.pads, 1.0); }
                for j in [-1.0f32, 0.0, 1.0] { k.dot_part(foot.add(Vec2::new(0.28 * w * j, -0.3 * w).rot(a + bend)), 0.04 * w + 0.01, B::Claws, shade); }
            }
        });
        foot
    }

    /// A detail (face, paw, tail, worn things): not in the silhouette, drawn whole in the fill pass.
    fn detail(k: &mut Kit, f: impl FnOnce(&mut Kit)) {
        match k.pass { 1 => {}, 2 => { k.pass = 0; f(k); k.pass = 2; } _ => f(k) }
    }

    /// A stick of fur from a to b, `w` wide (its fill warming from a snow-bear's white, as the rest of it does).
    fn stick(&self, k: &mut Kit, a: Vec2, b: Vec2, w: f32, shade: f32) {
        k.stick_part_toward(a, b, w, 0.25, B::Fur, shade, SNOW_FUR, self.snow);
    }

    /// A profile head at `at` (facing +x): skull, snout, nose (up when sniffing), eye, ear.
    fn head_side(&self, k: &mut Kit, at: Vec2, s: f32, shade: f32) {
        Bear::detail(k, |k| self.head_inner_side(k, at, s, shade));
    }
    fn head_inner_side(&self, k: &mut Kit, at: Vec2, s: f32, shade: f32) {
        let up = 0.12 * self.sniff;
        k.oval_part_toward(at.add(Vec2::new(-0.12 * s, 0.16 * s)), 0.06 * s, 0.07 * s, 0.0, B::Fur, shade, SNOW_FUR, self.snow);
        k.oval_part(at.add(Vec2::new(-0.12 * s, 0.16 * s)), 0.03 * s, 0.04 * s, 0.0, B::InnerEars, shade);
        k.oval_part_toward(at, 0.22 * s, 0.16 * s, -0.12 + up, B::Fur, shade, SNOW_FUR, self.snow);
        k.oval_part_toward(at.add(Vec2::new(0.19 * s, -0.04 * s + up * 0.5 * s)), 0.13 * s, 0.09 * s, -0.1 + up, B::Fur, shade, SNOW_FUR, self.snow);
        k.dot_part(at.add(Vec2::new(0.31 * s, -0.02 * s + up * 0.8 * s)), 0.045 * s, B::Nose, 1.0);
        k.dot(at.add(Vec2::new(0.04 * s, 0.05 * s)), 0.024 * s, EYE, 1.0);
        if self.tears > 0.05 {
            let fall = (self.clock * 0.7).rem_euclid(1.0);
            k.dot(at.add(Vec2::new(0.05 * s, (0.02 - 0.22 * fall) * s)), (0.045 - 0.018 * fall) * s * self.tears, TEAR, 1.0);
        }
        self.hat(k, at.add(Vec2::new(-0.04 * s, 0.14 * s)), Vec2::new(-0.2, 1.0).norm(), 0.24 * s, 0.11 * s, shade);
    }

    /// A face-on head at `at`: round, ears, a muzzle, nose and eyes (turned by `look`).
    fn head_front(&self, k: &mut Kit, at: Vec2, s: f32, shade: f32) {
        Bear::detail(k, |k| self.head_inner_front(k, at, s, shade));
    }
    fn head_inner_front(&self, k: &mut Kit, at: Vec2, s: f32, shade: f32) {
        let lx = 0.06 * self.look * s;
        for e in [-1.0f32, 1.0] {
            k.oval_part_toward(at.add(Vec2::new(0.19 * e * s, 0.17 * s)), 0.07 * s, 0.07 * s, 0.0, B::Fur, shade, SNOW_FUR, self.snow);
            k.oval_part(at.add(Vec2::new(0.19 * e * s, 0.17 * s)), 0.035 * s, 0.035 * s, 0.0, B::InnerEars, shade);
        }
        k.oval_part_toward(at, 0.26 * s, 0.23 * s, 0.0, B::Fur, shade, SNOW_FUR, self.snow);
        let up = 0.06 * self.sniff * s;
        k.oval_part_toward(at.add(Vec2::new(lx, -0.09 * s + up)), 0.12 * s, 0.09 * s, 0.0, B::Fur, shade * 1.03, SNOW_FUR, self.snow);
        k.dot_part(at.add(Vec2::new(lx * 1.3, -0.06 * s + up)), 0.05 * s, B::Nose, 1.0);
        for e in [-1.0f32, 1.0] { k.dot(at.add(Vec2::new(0.1 * e * s + lx, 0.06 * s)), 0.025 * s, EYE, 1.0); }
        if self.tears > 0.05 {
            for e in [-1.0f32, 1.0] {
                let fall = (self.clock * 0.7 + 0.37 * e).rem_euclid(1.0);
                k.dot(at.add(Vec2::new(0.1 * e * s + lx + 0.01 * e, (0.03 - 0.24 * fall) * s)), (0.045 - 0.018 * fall) * s * self.tears, TEAR, 1.0);
            }
        }
        self.hat(k, at.add(Vec2::new(0.0, 0.2 * s)), Vec2::new(0.0, 1.0), 0.26 * s, 0.12 * s, shade);
    }

    /// The back of its head at `at`: round, ears; a snout poking past when it looks aside.
    fn head_back(&self, k: &mut Kit, at: Vec2, s: f32, shade: f32) {
        Bear::detail(k, |k| self.head_inner_back(k, at, s, shade));
    }
    fn head_inner_back(&self, k: &mut Kit, at: Vec2, s: f32, shade: f32) {
        if self.look.abs() > 0.4 {
            let side = self.look.signum();
            k.oval_part_toward(at.add(Vec2::new(0.24 * side * s, -0.05 * s)), 0.11 * s, 0.08 * s, 0.0, B::Fur, shade * 0.95, SNOW_FUR, self.snow);
            k.dot_part(at.add(Vec2::new(0.33 * side * s, -0.04 * s)), 0.04 * s, B::Nose, 1.0);
        }
        for e in [-1.0f32, 1.0] { k.oval_part_toward(at.add(Vec2::new(0.18 * e * s, 0.17 * s)), 0.07 * s, 0.07 * s, 0.0, B::Fur, shade, SNOW_FUR, self.snow); }
        k.oval_part_toward(at, 0.25 * s, 0.22 * s, 0.0, B::Fur, shade, SNOW_FUR, self.snow);
        self.hat(k, at.add(Vec2::new(0.0, 0.19 * s)), Vec2::new(0.0, 1.0), 0.26 * s, 0.12 * s, shade);
    }

    fn hat(&self, k: &mut Kit, base: Vec2, axis: Vec2, len: f32, half: f32, shade: f32) {
        let Some(gm) = self.worn.get(Place::Head) else { return };
        let across = Vec2::new(axis.y, -axis.x);
        if gm.kind == Kind::Cap {
            k.oval_cloth(base.add(axis.scale(0.035)), half * 1.1, 0.06, (-axis.x).atan2(axis.y), &gm.cloth, 0.95 * shade);
            k.oval_cloth(base.add(across.scale(-0.08)), half * 0.8, 0.02, (-axis.x).atan2(axis.y), &gm.cloth, 0.8 * shade);
        } else {
            k.poly_cloth(&[base.sub(across.scale(half)), base.add(axis.scale(len)), base.add(across.scale(half))], &gm.cloth, 0.95 * shade);
        }
    }

    fn scarf(&self, k: &mut Kit, at: Vec2, rx: f32, ry: f32, rot: f32) {
        if let Some(g) = self.worn.get(Place::Neck) { Bear::detail(k, |k| k.oval_cloth(at, rx, ry, rot, &g.cloth, 0.95)); }
    }

    fn stride(&self, j: f32) -> f32 { (self.speed / AMBLE).min(1.4) * ((self.phase + j) * TAU).sin() }

    // roadmap: on all fours. A deep body with the shoulder hump and a round
    // rump; legs as thick cards swinging in a slow walk (diagonal pairs);
    // the head low and forward. From behind it is all rump: a stub of tail,
    // the hind legs lifting to show their soles, ear tips over the shoulders.
    fn draw_fours(&self, k: &mut Kit, view: View) {
        let bob = 0.02 * (self.speed / AMBLE).min(1.0) * ((self.phase * 2.0 * TAU).sin()).abs();
        let s = |j: f32| 0.38 * self.stride(j);
        let lens = (0.28, 0.28);
        match view {
            View::Side => {
                self.limb(k, Vec2::new(0.5, 0.55 + bob), s(0.5), 0.0, lens, 0.2, 0.78, Some(Place::PawFR), false);
                self.limb(k, Vec2::new(-0.55, 0.58 + bob), s(0.0), 0.15, lens, 0.22, 0.78, Some(Place::PawBR), false);
                Bear::detail(k, |k| k.oval_part_toward(Vec2::new(-0.88, 0.76 + bob), 0.07, 0.06, 0.0, B::Fur, 1.0, SNOW_FUR, self.snow));
                k.oval_part_toward(Vec2::new(-0.52, 0.66 + bob), 0.36, 0.33, 0.0, B::Fur, 1.0, SNOW_FUR, self.snow);
                k.oval_part_toward(Vec2::new(0.0, 0.62 + bob), 0.8, 0.34, 0.0, B::Fur, 1.0, SNOW_FUR, self.snow);
                k.oval_part_toward(Vec2::new(0.35, 0.79 + bob), 0.34, 0.2, 0.0, B::Fur, 1.0, SNOW_FUR, self.snow);
                k.oval_part_toward(Vec2::new(0.68, 0.7 + bob), 0.27, 0.19, -0.35, B::Fur, 1.0, SNOW_FUR, self.snow);
                self.scarf(k, Vec2::new(0.66, 0.72 + bob), 0.06, 0.2, 0.3);
                self.head_side(k, Vec2::new(0.98, 0.66 + bob), 1.0, 1.0);
                self.limb(k, Vec2::new(0.42, 0.52 + bob), s(0.0), 0.0, lens, 0.22, 1.0, Some(Place::PawFL), false);
                self.limb(k, Vec2::new(-0.48, 0.56 + bob), s(0.5), 0.15, lens, 0.24, 1.0, Some(Place::PawBL), false);
            }
            View::Front => {
                for (x, j, p) in [(-0.3f32, 0.5f32, Place::PawBL), (0.3, 0.0, Place::PawBR)] {
                    let lift = 0.05 * self.stride(j).max(0.0);
                    Bear::detail(k, |k| {
                        k.oval_part_toward(Vec2::new(x, 0.08 + lift), 0.13, 0.07, 0.0, B::Fur, 0.72, SNOW_FUR, self.snow);
                        if let Some(g) = self.worn.get(p) { k.oval_cloth(Vec2::new(x, 0.08 + lift), 0.13, 0.07, 0.0, &g.cloth, 0.7); }
                    });
                }
                k.oval_part_toward(Vec2::new(0.0, 0.64 + bob), 0.55, 0.4, 0.0, B::Fur, 1.0, SNOW_FUR, self.snow);
                for (x, j, p) in [(-0.3f32, 0.0f32, Place::PawFL), (0.3, 0.5, Place::PawFR)] {
                    let lift = 0.06 * self.stride(j).max(0.0);
                    self.limb(k, Vec2::new(x, 0.55 + bob), 0.0, 0.0, (0.24, 0.25 - lift), 0.22, 1.0, Some(p), false);
                }
                self.scarf(k, Vec2::new(0.0, 0.62 + bob), 0.32, 0.06, 0.0);
                self.head_front(k, Vec2::new(0.0, 0.74 + bob), 1.0, 1.0);
            }
            View::Back => {
                self.head_back(k, Vec2::new(0.0, 0.92 + bob), 0.85, 0.85);
                self.scarf(k, Vec2::new(0.0, 0.95 + bob), 0.28, 0.05, 0.0);
                k.oval_part_toward(Vec2::new(0.0, 0.64 + bob), 0.57, 0.42, 0.0, B::Fur, 1.0, SNOW_FUR, self.snow);
                Bear::detail(k, |k| k.oval_part_toward(Vec2::new(0.0, 0.83 + bob), 0.07, 0.06, 0.0, B::Fur, 0.92, SNOW_FUR, self.snow));
                for (x, j, p) in [(-0.28f32, 0.0f32, Place::PawBL), (0.28, 0.5, Place::PawBR)] {
                    let lift = 0.12 * self.stride(j).max(0.0);
                    let hip = Vec2::new(x, 0.45 + bob);
                    let foot = Vec2::new(x * 1.05, 0.08 + lift);
                    self.stick(k, hip, foot, 0.24, 1.0);
                    Bear::detail(k, |k| match self.worn.get(p) {
                        Some(g) => k.oval_cloth(foot, 0.15, 0.09, 0.0, &g.cloth, 0.95),
                        None => { k.oval_part_toward(foot, 0.15, 0.09, 0.0, B::Fur, 1.0, SNOW_FUR, self.snow); if lift > 0.03 { k.oval(foot.add(Vec2::new(0.0, -0.01)), 0.09, 0.055, 0.0, self.pads, 1.0); } }
                    });
                }
            }
            View::FrontQ => {
                self.limb(k, Vec2::new(0.55, 0.55 + bob), s(0.5), 0.0, lens, 0.2, 0.78, Some(Place::PawFR), false);
                self.limb(k, Vec2::new(-0.35, 0.58 + bob), s(0.0), 0.1, lens, 0.22, 0.78, Some(Place::PawBR), false);
                k.oval_part_toward(Vec2::new(-0.35, 0.66 + bob), 0.4, 0.35, 0.0, B::Fur, 1.0, SNOW_FUR, self.snow);
                k.oval_part_toward(Vec2::new(0.05, 0.63 + bob), 0.62, 0.37, -0.05, B::Fur, 1.0, SNOW_FUR, self.snow);
                k.oval_part_toward(Vec2::new(0.35, 0.78 + bob), 0.32, 0.2, 0.0, B::Fur, 1.0, SNOW_FUR, self.snow);
                self.scarf(k, Vec2::new(0.42, 0.66 + bob), 0.12, 0.16, 0.4);
                Bear::detail(k, |k| {
                    // head turned three-quarters toward us
                    let hd = Vec2::new(0.6, 0.66 + bob);
                    k.oval_part_toward(hd.add(Vec2::new(-0.12, 0.16)), 0.07, 0.07, 0.0, B::Fur, 0.95, SNOW_FUR, self.snow);
                    k.oval_part_toward(hd.add(Vec2::new(0.1, 0.18)), 0.07, 0.07, 0.0, B::Fur, 1.0, SNOW_FUR, self.snow);
                    k.oval_part_toward(hd, 0.25, 0.21, -0.1, B::Fur, 1.0, SNOW_FUR, self.snow);
                    k.oval_part_toward(hd.add(Vec2::new(0.14, -0.08 + 0.05 * self.sniff)), 0.13, 0.09, -0.3, B::Fur, 1.03, SNOW_FUR, self.snow);
                    k.dot_part(hd.add(Vec2::new(0.24, -0.08 + 0.06 * self.sniff)), 0.048, B::Nose, 1.0);
                    k.dot(hd.add(Vec2::new(-0.02, 0.06)), 0.022, EYE, 1.0);
                    k.dot(hd.add(Vec2::new(0.12, 0.06)), 0.025, EYE, 1.0);
                    self.hat(k, hd.add(Vec2::new(0.0, 0.19)), Vec2::new(0.1, 1.0).norm(), 0.26, 0.12, 1.0);
                });
                self.limb(k, Vec2::new(0.42, 0.52 + bob), s(0.0), 0.0, lens, 0.22, 1.0, Some(Place::PawFL), false);
                self.limb(k, Vec2::new(-0.3, 0.56 + bob), s(0.5), 0.1, lens, 0.24, 1.0, Some(Place::PawBL), false);
            }
            View::BackQ => {
                self.head_side(k, Vec2::new(0.72, 0.8 + bob), 0.85, 0.85);
                self.limb(k, Vec2::new(0.45, 0.58 + bob), s(0.5), 0.0, lens, 0.2, 0.78, Some(Place::PawFR), false);
                self.scarf(k, Vec2::new(0.55, 0.85 + bob), 0.06, 0.16, 0.5);
                k.oval_part_toward(Vec2::new(0.1, 0.66 + bob), 0.6, 0.35, 0.08, B::Fur, 1.0, SNOW_FUR, self.snow);
                k.oval_part_toward(Vec2::new(-0.42, 0.64 + bob), 0.42, 0.38, 0.0, B::Fur, 1.0, SNOW_FUR, self.snow);
                Bear::detail(k, |k| k.oval_part_toward(Vec2::new(-0.62, 0.8 + bob), 0.07, 0.06, 0.0, B::Fur, 0.92, SNOW_FUR, self.snow));
                self.limb(k, Vec2::new(0.35, 0.55 + bob), s(0.0), 0.0, lens, 0.22, 1.0, Some(Place::PawFL), false);
                self.limb(k, Vec2::new(-0.4, 0.5 + bob), s(0.5), 0.15, lens, 0.25, 1.0, Some(Place::PawBL), true);
                self.limb(k, Vec2::new(-0.2, 0.5 + bob), s(0.0), 0.15, lens, 0.24, 0.9, Some(Place::PawBR), true);
            }
        }
    }

    // roadmap: standing on its hind legs, twice an elf's height. Facing us:
    // arms hanging (or up, reaching), a wiggle when it scratches its back on
    // a pine. From behind (the maul, the star): arms going up and down in
    // turns, its head tossing. Side-on: a lean forward, the near arm out.
    fn draw_standing(&self, k: &mut Kit, view: View) {
        let t = self.clock;
        let wig = 0.07 * self.wiggle * (t * 3.2).sin();
        let toss = 0.08 * self.maul * (t * 5.0).sin();
        // arm angles: hanging, or up (reach), or striking (maul)
        let arm = |side: f32| -> f32 {
            let hang = 0.25;
            let up = 2.7;
            let strike = 1.6 + 1.1 * (t * 8.0 + if side > 0.0 { PI } else { 0.0 }).sin();
            side * (hang + (up - hang) * self.reach + (strike - hang) * self.maul * (1.0 - self.reach))
        };
        match view {
            View::Front => {
                for (x, p) in [(-0.24f32, Place::PawBL), (0.24, Place::PawBR)] { self.limb(k, Vec2::new(x + wig, 0.48), 0.0, 0.0, (0.22, 0.22), 0.26, 1.0, Some(p), true); }
                k.oval_part_toward(Vec2::new(wig, 1.05), 0.48, 0.68, wig, B::Fur, 1.0, SNOW_FUR, self.snow);
                for (side, p) in [(-1.0f32, Place::PawFL), (1.0, Place::PawFR)] { self.limb(k, Vec2::new(0.4 * side + wig, 1.48), arm(side), 0.1 * side, (0.33, 0.3), 0.2, 1.0, Some(p), false); }
                self.scarf(k, Vec2::new(wig, 1.66), 0.3, 0.06, wig);
                self.head_front(k, Vec2::new(wig * 1.3, 1.9), 1.0, 1.0);
            }
            View::Back => {
                for (x, p) in [(-0.24f32, Place::PawBL), (0.24, Place::PawBR)] { self.limb(k, Vec2::new(x, 0.48), 0.0, 0.0, (0.22, 0.22), 0.26, 1.0, Some(p), false); }
                k.oval_part_toward(Vec2::new(0.0, 1.05), 0.5, 0.7, toss * 0.3, B::Fur, 1.0, SNOW_FUR, self.snow);
                Bear::detail(k, |k| k.oval_part_toward(Vec2::new(0.0, 0.5), 0.07, 0.06, 0.0, B::Fur, 0.92, SNOW_FUR, self.snow));
                self.scarf(k, Vec2::new(0.0, 1.68), 0.3, 0.06, 0.0);
                self.head_back(k, Vec2::new(toss, 1.9), 1.0, 1.0);
                for (side, p) in [(-1.0f32, Place::PawFL), (1.0, Place::PawFR)] { self.limb(k, Vec2::new(0.42 * side, 1.48), arm(side), 0.25 * side * self.maul, (0.33, 0.3), 0.2, 1.0, Some(p), false); }
            }
            _ => {
                // side-on: leaning a little forward, the far arm behind, the near one out
                self.limb(k, Vec2::new(0.1, 1.45), 0.25 + 2.2 * self.reach + 1.0 * self.maul * (t * 8.0 + PI).sin().abs(), -0.2, (0.33, 0.3), 0.19, 0.78, Some(Place::PawFR), false);
                self.limb(k, Vec2::new(-0.05, 0.48), 0.1, -0.1, (0.24, 0.22), 0.27, 0.8, Some(Place::PawBR), false);
                Bear::detail(k, |k| k.oval_part_toward(Vec2::new(-0.18, 0.42), 0.07, 0.06, 0.0, B::Fur, 0.92, SNOW_FUR, self.snow));
                k.oval_part_toward(Vec2::new(0.0, 1.02), 0.4, 0.72, -0.1, B::Fur, 1.0, SNOW_FUR, self.snow);
                self.scarf(k, Vec2::new(0.12, 1.62), 0.06, 0.18, 0.2);
                self.head_side(k, Vec2::new(0.24, 1.86), 1.0, 1.0);
                self.limb(k, Vec2::new(0.06, 0.48), -0.1, 0.1, (0.24, 0.22), 0.28, 1.0, Some(Place::PawBL), false);
                self.limb(k, Vec2::new(0.16, 1.42), 0.45 + 2.2 * self.reach + 1.2 * self.maul * (t * 8.0).sin().abs(), -0.25, (0.33, 0.3), 0.2, 1.0, Some(Place::PawFL), false);
            }
        }
    }

    // roadmap: sitting, the bear's idle (user: "bears do that sitting thing and
    // just look around till they spot (or smell) something"): a pear of a
    // body; facing us its hind feet stick out with their soles to us and its
    // forepaws rest between; it looks about (`look`) and tests the air
    // (`sniff`). From behind, its snout pokes past its head when it looks
    // aside, like the penguin's beak.
    fn draw_sitting(&self, k: &mut Kit, view: View) {
        match view {
            View::Front => {
                k.oval_part_toward(Vec2::new(0.0, 0.5), 0.52, 0.45, 0.0, B::Fur, 1.0, SNOW_FUR, self.snow);
                for (x, p) in [(-0.34f32, Place::PawBL), (0.34, Place::PawBR)] {
                    let foot = Vec2::new(x, 0.1);
                    Bear::detail(k, |k| match self.worn.get(p) {
                        Some(g) => k.oval_cloth(foot, 0.14, 0.11, 0.0, &g.cloth, 0.95),
                        None => {
                            k.oval_part_toward(foot, 0.14, 0.11, 0.0, B::Fur, 1.0, SNOW_FUR, self.snow);
                            k.oval(foot.add(Vec2::new(0.0, -0.01)), 0.08, 0.065, 0.0, self.pads, 1.0);
                            for j in [-1.0f32, 0.0, 1.0] { k.dot(foot.add(Vec2::new(0.06 * j, 0.07)), 0.022, self.pads, 1.0); }
                        }
                    });
                }
                k.oval_part_toward(Vec2::new(0.0, 0.96), 0.4, 0.36, 0.0, B::Fur, 1.0, SNOW_FUR, self.snow);
                // roadmap: the forelegs: at rest, hanging a little out; clapping, each
                // paw reaches (a two-link reach, elbow low) for a spot before the chest,
                // the gap between them opening and closing; blended by `clap`
                let beat = 0.5 + 0.5 * (self.clock * 13.0).sin();
                for (x, p) in [(-0.13f32, Place::PawFL), (0.13, Place::PawFR)] {
                    let sg = x.signum();
                    let hip = Vec2::new(x * 1.6, 0.92);
                    let (mut a, mut bend) = (0.25 * sg, -0.35 * sg);
                    if self.clap > 0.01 {
                        let t = Vec2::new(sg * (0.02 + 0.08 * beat), 1.02).sub(hip);
                        let l = 0.25;
                        let d = t.len().min(2.0 * l * 0.98);
                        let al = t.x.atan2(-t.y);
                        let th = (d / (2.0 * l)).acos();
                        let (ia, ib) = (al + sg * th, -sg * 2.0 * th);
                        a += (ia - a) * self.clap;
                        bend += (ib - bend) * self.clap;
                    }
                    self.limb(k, hip, a, bend, (0.25, 0.25), 0.18, 1.0, Some(p), false);
                }
                self.scarf(k, Vec2::new(0.0, 1.16), 0.28, 0.055, 0.0);
                self.head_front(k, Vec2::new(0.0, 1.38), 1.0, 1.0);
            }
            View::Back => {
                k.oval_part_toward(Vec2::new(0.0, 0.5), 0.56, 0.46, 0.0, B::Fur, 1.0, SNOW_FUR, self.snow);
                Bear::detail(k, |k| k.oval_part_toward(Vec2::new(0.0, 0.07), 0.07, 0.05, 0.0, B::Fur, 0.92, SNOW_FUR, self.snow));
                k.oval_part_toward(Vec2::new(0.0, 0.96), 0.42, 0.37, 0.0, B::Fur, 1.0, SNOW_FUR, self.snow);
                self.scarf(k, Vec2::new(0.0, 1.17), 0.28, 0.055, 0.0);
                self.head_back(k, Vec2::new(0.06 * self.look, 1.38), 1.0, 1.0);
            }
            _ => {
                // side-on: haunch, upright body, straight foreleg, the head turning about
                let beat = (self.clock * 13.0).sin();
                let lift = self.clap * 1.25;
                self.limb(k, Vec2::new(0.28, 0.75), -0.05 + lift + 0.15 * self.clap * beat, 0.5 * self.clap, (0.3, 0.32), 0.18, 0.78, Some(Place::PawFR), false);
                Bear::detail(k, |k| k.oval_part_toward(Vec2::new(-0.45, 0.07), 0.07, 0.05, 0.0, B::Fur, 0.92, SNOW_FUR, self.snow));
                k.oval_part_toward(Vec2::new(-0.1, 0.42), 0.42, 0.36, 0.0, B::Fur, 1.0, SNOW_FUR, self.snow);
                k.oval_part_toward(Vec2::new(0.06, 0.84), 0.35, 0.5, -0.22, B::Fur, 1.0, SNOW_FUR, self.snow);
                Bear::detail(k, |k| {
                    k.oval_part_toward(Vec2::new(0.18, 0.08), 0.17, 0.08, 0.0, B::Fur, 1.0, SNOW_FUR, self.snow);
                    if let Some(g) = self.worn.get(Place::PawBL) { k.oval_cloth(Vec2::new(0.18, 0.08), 0.17, 0.08, 0.0, &g.cloth, 0.95); }
                });
                self.scarf(k, Vec2::new(0.22, 1.14), 0.06, 0.17, 0.4);
                self.head_side(k, Vec2::new(0.3 + 0.04 * self.look, 1.32), 1.0, 1.0);
                self.limb(k, Vec2::new(0.24, 0.72), 0.05 + lift - 0.15 * self.clap * beat, 0.5 * self.clap, (0.3, 0.32), 0.2, 1.0, Some(Place::PawFL), false);
            }
        }
    }

    fn draw_tails(&self, k: &mut Kit, per_world: f32) {
        const TAIL_W: f32 = 0.07;
        let Some(gm) = self.worn.get(Place::Neck) else { return };
        for t in (0..2).rev() {
            let nodes = &self.tails.nodes[t];
            if nodes.len() < 2 { continue; }
            // (as the body: a stage flat, its offset from the foot at the body's scale; true 3D splayed it off the neck)
            let pts: Vec<Vec2> = nodes.iter().map(|p| Vec2::new(k.c.x + (p[0] - self.at.x) * per_world, k.c.y + (p[1] - self.lift) * per_world)).collect();
            let n = pts.len();
            for (grow, rgb) in [(0.010, crate::penguin::INK), (0.0, gm.cloth.base)] {
                let (mut left, mut right) = (Vec::with_capacity(n), Vec::with_capacity(n));
                for j in 0..n {
                    let d = pts[(j + 1).min(n - 1)].sub(pts[j.saturating_sub(1)]);
                    let dir = if d.len() > 1e-6 { d.norm() } else { Vec2::new(0.0, -1.0) };
                    let half = 0.5 * (TAIL_W * self.h * (1.0 - 0.15 * j as f32 / n as f32) + 2.0 * grow) * per_world;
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
}

// roadmap: a snow-bear (user, session 3: the bear's snowmen are snow
// friends, made in its own sitting-from-behind image: "No snout needed, and
// ears and tail that roll away as snow balls should the head get knocked
// off"). Drawn as the sitting bear from behind in packed snow, the same
// two-pass silhouette: a base ball, a body ball, a head with two ear balls,
// and a tail ball at the foot, each appearing as `built` passes its stage
// (base, body, head). Headless, only the base and body stand.
pub fn draw_snowbear(geo: &mut VertexBuffers<GpuVertex, u32>, cam: &Camera, aspect: f32, at: Vec2, lift: f32, h: f32, built: f32, head_on: bool) {
    const SNOW: [f32; 3] = SNOW_FUR;
    let Some(c) = cam.project(at.x, lift, at.y) else { return };
    let Some(u) = cam.project(at.x, lift + 1.0, at.y) else { return };
    let unit = (u.y - c.y).abs() * h;
    let mut k = Kit { shop: crate::livery::PaintShop::stock_ref(), geo, c, unit, dir: 1.0, sx: 1.0, sy: 1.0, aspect, hz: haze(at.y) * 0.9, far: far_snow(), fade: 1.0, h, over: 0.0, pass: 0 };
    let base = (built / 0.4).clamp(0.0, 1.0);
    let body = ((built - 0.4) / 0.3).clamp(0.0, 1.0);
    let head = ((built - 0.7) / 0.3).clamp(0.0, 1.0);
    for pass in [1u8, 2] {
        k.pass = pass;
        if base > 0.0 { k.oval(Vec2::new(0.0, 0.46 * base), 0.56 * base, 0.46 * base, 0.0, SNOW, 1.0); }
        if body > 0.0 { k.oval(Vec2::new(0.0, 0.96), 0.42 * body, 0.37 * body, 0.0, SNOW, 1.0); }
    }
    k.pass = 0;
    if head > 0.0 && head_on {
        for e in [-1.0f32, 1.0] { k.oval(Vec2::new(0.18 * e, 1.55), 0.07 * head, 0.07 * head, 0.0, SNOW, 1.0); }
        k.oval(Vec2::new(0.0, 1.38), 0.25 * head, 0.22 * head, 0.0, SNOW, 1.0);
    }
    if base >= 1.0 && (head > 0.0 || !head_on) && head_on { k.oval(Vec2::new(0.0, 0.07), 0.07, 0.05, 0.0, SNOW, 0.95); }
}

// roadmap: the bears' den (user, session 3: "cozy bear den life"): a
// paper snow dome, a little lumpy, its right side in shade, a dark mouth
// low on its front big enough for a bear on all fours, an overhang of snow
// above it, and a drift at its foot. Drawn upright facing us, like every
// card, at the den's depth (a bear going in or out is just in front of it,
// fading into the dark of the mouth).
pub fn draw_den(geo: &mut VertexBuffers<GpuVertex, u32>, cam: &Camera, aspect: f32, at: Vec2, lift: f32, shop: &crate::livery::PaintShop) {
    use crate::livery::DenPart as D;
    let Some(c) = cam.project(at.x, lift, at.y) else { return };
    let Some(u) = cam.project(at.x, lift + 1.0, at.y) else { return };
    let unit = (u.y - c.y).abs();
    // (its parts' uvs from the den's own frame: a plaid den keeps its plaid as the view pans across it)
    let mut k = Kit { shop, geo, c, unit, dir: 1.0, sx: 1.0, sy: 1.0, aspect, hz: haze(at.y) * 0.9, far: far_snow(), fade: 1.0, h: 1.0, over: 0.0, pass: 0 };
    let arch = |cx: f32, rx: f32, ry: f32, n: usize| -> Vec<Vec2> {
        (0..=n).map(|j| { let a = PI * j as f32 / n as f32; Vec2::new(cx + rx * a.cos(), ry * a.sin()) }).collect()
    };
    // the dome and a lump on its shoulder, as one silhouette (rims first, then the snow)
    let dome = arch(0.0, 1.55, 1.2, 24);
    let lump = arch(0.55, 0.8, 1.38, 16);
    for pass in [1u8, 2] {
        k.pass = pass;
        k.poly_part(&dome, D::Dome, 1.0);
        k.poly_part(&lump, D::Dome, 1.0);
    }
    // its shaded side (a card folded away from the light): the dome's own paint, in shade
    let shade: Vec<Vec2> = (0..=10).map(|j| { let a = 0.5 * PI * j as f32 / 10.0; Vec2::new(1.55 * a.cos(), 1.2 * a.sin()) })
        .chain([Vec2::new(0.55, 0.0)]).collect();
    k.pass = 2;
    k.poly_part(&shade, D::Dome, 0.86);
    // the mouth, the overhang over it, the drift at its foot
    k.pass = 0;
    k.poly_part(&arch(-0.2, 0.52, 0.74, 16), D::Mouth, 1.0);
    let (outer, inner) = (arch(-0.2, 0.6, 0.84, 16), arch(-0.2, 0.5, 0.72, 16));
    k.pass = 2;
    for j in 0..16 { k.poly_part(&[outer[j], outer[j + 1], inner[j + 1], inner[j]], D::Overhang, 1.05); } // a crescent, quad by quad (a fan wants convex)
    k.pass = 0;
    k.oval_part(Vec2::new(-0.1, 0.02), 1.75, 0.07, 0.0, D::Drift, 0.97);
}

/// A snowball rolling away across the snow (a snow-bear's head, ears, tail).
pub fn draw_snowball(geo: &mut VertexBuffers<GpuVertex, u32>, cam: &Camera, aspect: f32, at: Vec2, lift: f32, r: f32, fade: f32) {
    let Some(c) = cam.project(at.x, lift + r, at.y) else { return };
    let Some(u) = cam.project(at.x, lift + r + 1.0, at.y) else { return };
    let unit = (u.y - c.y).abs();
    let mut k = Kit { shop: crate::livery::PaintShop::stock_ref(), geo, c, unit, dir: 1.0, sx: 1.0, sy: 1.0, aspect, hz: haze(at.y) * 0.9, far: far_snow(), fade, h: 1.0, over: 0.0, pass: 0 };
    k.oval(Vec2::new(0.0, 0.0), r, r, 0.0, [0.55, 0.56, 0.58], 1.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    // roadmap: every way a bear is drawn: each stance in each of the five
    // views (a paper turn's settled pose: snap_pose), then walking, sniffing,
    // weeping, looking aside, mauling, scratching on a pine, reaching up,
    // clapping, half warmed from a snow-bear, and far off. Close (z 1.5) so no
    // haze mixes in, but for the far one. As drawings the paint-by-numbers
    // check can call.
    type Draw = Box<dyn Fn(&mut VertexBuffers<GpuVertex, u32>, &PaintShop)>;
    fn every_pose() -> Vec<(String, Draw)> {
        let cam = Camera::new(1.0 / 8.0, crate::scene::horizon(0.0));
        let mut rng = Rng::new(21);
        let mut out: Vec<(String, Draw)> = Vec::new();
        let mut one = |name: String, f: &dyn Fn(&mut Bear)| {
            let mut b = Bear::new(1, Vec2::new(0.0, 1.5), &mut rng);
            b.snow = 0.0;
            f(&mut b);
            b.snap_pose();
            for _ in 0..20 { b.step(0.05); }
            out.push((name, Box::new(move |g: &mut VertexBuffers<GpuVertex, u32>, s: &PaintShop| b.draw(g, &cam, 16.0 / 9.0, s))));
        };
        for (sn, st) in [("fours", Stance::Fours), ("standing", Stance::Standing), ("sitting", Stance::Sitting)] {
            for (vn, yaw) in [("front", 0.0f32), ("front_q", 0.8), ("side", 1.57), ("back_q", 2.35), ("back", 3.1)] {
                one(format!("{sn}_{vn}"), &move |b| { b.stance = st; b.yaw = yaw; });
            }
        }
        one("walking".into(), &|b| { b.yaw = 1.57; b.speed = AMBLE; });
        one("sniffing".into(), &|b| { b.yaw = 1.57; b.sniff = 1.0; });
        one("weeping".into(), &|b| { b.stance = Stance::Sitting; b.tears = 1.0; });
        one("looking".into(), &|b| { b.stance = Stance::Sitting; b.yaw = 3.1; b.look = 1.0; });
        one("mauling".into(), &|b| { b.stance = Stance::Standing; b.yaw = 3.1; b.maul = 1.0; });
        one("scratching".into(), &|b| { b.stance = Stance::Standing; b.wiggle = 1.0; });
        one("reaching".into(), &|b| { b.stance = Stance::Standing; b.reach = 1.0; });
        one("clapping".into(), &|b| { b.stance = Stance::Sitting; b.clap = 1.0; });
        one("snowy".into(), &|b| b.snow = 0.5);
        one("far".into(), &|b| { b.far = true; b.yaw = 1.57; });
        out
    }

    #[test]
    fn every_part_is_named_in_every_pose_paint_by_numbers() {
        let poses = every_pose();
        let refs: Vec<(String, &dyn Fn(&mut VertexBuffers<GpuVertex, u32>, &PaintShop))> = poses.iter().map(|(n, f)| (n.clone(), f.as_ref() as &dyn Fn(&mut _, &_))).collect();
        crate::livery::numbers::check(crate::livery::Species::Bear, &refs);
    }

    // roadmap: the den as the green draws it: near, panned well to one side,
    // and far back in the haze. Near is close (z 1.5) so no haze mixes in and
    // the check's colours compare exactly (as the bear's poses). As drawings the paint-by-numbers check can call.
    fn den_poses() -> Vec<(String, Draw)> {
        let near = Camera::new(1.0 / 8.0, crate::scene::horizon(0.0));
        vec![
            ("near".into(), Box::new(move |g: &mut VertexBuffers<GpuVertex, u32>, s: &PaintShop| draw_den(g, &near, 16.0 / 9.0, Vec2::new(0.0, 1.5), 0.0, s)) as Draw),
            ("panned".into(), Box::new(move |g: &mut VertexBuffers<GpuVertex, u32>, s: &PaintShop| draw_den(g, &near.at_x(2.5), 16.0 / 9.0, Vec2::new(0.0, 1.5), 0.0, s))),
            ("far".into(), Box::new(move |g: &mut VertexBuffers<GpuVertex, u32>, s: &PaintShop| draw_den(g, &near, 16.0 / 9.0, Vec2::new(1.0, 9.0), 0.0, s))),
        ]
    }

    #[test]
    fn every_part_of_the_den_is_named_paint_by_numbers() {
        let poses = den_poses();
        let refs: Vec<(String, &dyn Fn(&mut VertexBuffers<GpuVertex, u32>, &PaintShop))> = poses.iter().map(|(n, f)| (n.clone(), f.as_ref() as &dyn Fn(&mut _, &_))).collect();
        crate::livery::numbers::check(crate::livery::Species::Den, &refs);
    }

    // roadmap: a plaid den keeps its plaid as the view pans (Dustan, session 4):
    // drawn with the camera here and then 2.5 to the side, every vertex is
    // the same shape moved over, and carries exactly the same uv and pattern,
    // so the weave rides with the den rather than sliding across it.
    #[test]
    fn a_plaid_den_keeps_its_plaid_as_the_view_pans() {
        use crate::fabric::{Cloth, Spec, Weave};
        use crate::livery::{DenPart as D, Finish};
        let mut shop = PaintShop::stock();
        shop.set(D::Dome, Finish::with(Cloth::from_spec(Spec::new(Weave::Tartan(crate::fabric::Sett::Royal), &[[0.50, 0.06, 0.08], [0.05, 0.05, 0.06], [0.55, 0.55, 0.50]])), None));
        shop.set(D::Overhang, Finish::with(Cloth::from_spec(Spec::new(Weave::Gingham, &[[0.58, 0.56, 0.52], [0.50, 0.06, 0.08]])), None));
        let cam = Camera::new(1.0 / 8.0, crate::scene::horizon(0.0));
        let (mut here, mut there) = (VertexBuffers::new(), VertexBuffers::new());
        draw_den(&mut here, &cam, 16.0 / 9.0, Vec2::new(0.0, 3.0), 0.0, &shop);
        draw_den(&mut there, &cam.at_x(2.5), 16.0 / 9.0, Vec2::new(0.0, 3.0), 0.0, &shop);
        assert_eq!(here.vertices.len(), there.vertices.len());
        assert!(here.vertices.iter().any(|v| v.pattern != 0), "the plaid is drawn");
        let dx = there.vertices[0].pos[0] - here.vertices[0].pos[0];
        assert!(dx.abs() > 0.05, "the view did pan");
        for (a, b) in here.vertices.iter().zip(&there.vertices) {
            assert_eq!((a.uv, a.pattern), (b.uv, b.pattern), "the weave rides with the den");
            assert!((b.pos[0] - a.pos[0] - dx).abs() < 1e-4 && (b.pos[1] - a.pos[1]).abs() < 1e-4, "the den only slides over");
        }
    }

    // roadmap: the den loud, in stock, and dressed (a red tartan dome, a cream
    // gingham overhang, the mouth left dark), to out/den_numbers.png.
    // cargo test --release mirror_den_numbers -- --ignored --nocapture
    #[test]
    #[ignore]
    fn mirror_den_numbers() {
        use crate::fabric::{Cloth, Spec, Weave};
        use crate::livery::{DenPart as D, Finish};
        let mut dressed = PaintShop::stock();
        dressed.set(D::Dome, Finish::with(Cloth::from_spec(Spec::new(Weave::Tartan(crate::fabric::Sett::Royal), &[[0.50, 0.06, 0.08], [0.05, 0.05, 0.06], [0.55, 0.55, 0.50]])), None));
        dressed.set(D::Overhang, Finish::with(Cloth::from_spec(Spec::new(Weave::Gingham, &[[0.58, 0.56, 0.52], [0.50, 0.06, 0.08]])), None));
        let shops = [crate::livery::numbers::loud(crate::livery::Species::Den), PaintShop::stock(), dressed];
        let (w, h) = (1500usize, 400usize);
        let a = w as f32 / h as f32;
        let cam = Camera::new(1.0 / 8.0, crate::scene::horizon(0.0));
        let mut geo = VertexBuffers::new();
        for (i, shop) in shops.iter().enumerate() {
            let start = geo.vertices.len();
            draw_den(&mut geo, &cam, 16.0 / 9.0, Vec2::new(0.0, 3.0), 0.0, shop);
            let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
            for v in &geo.vertices[start..] { for j in 0..2 { lo[j] = lo[j].min(v.pos[j]); hi[j] = hi[j].max(v.pos[j]); } }
            let cw = 2.0 * a / 3.0;
            let k = (0.9 * cw / ((hi[0] - lo[0]) * 16.0 / 9.0)).min(1.7 / (hi[1] - lo[1]));
            let cx = -a + cw * (i as f32 + 0.5);
            for v in &mut geo.vertices[start..] { v.pos = [(cx + (v.pos[0] - 0.5 * (lo[0] + hi[0])) * 16.0 / 9.0 * k) / a, (v.pos[1] - 0.5 * (lo[1] + hi[1])) * k]; }
        }
        std::fs::create_dir_all("out").unwrap();
        crate::mirror::save_png("out/den_numbers.png", &crate::mirror::raster(&geo, w, h, 2, crate::gpu::CLEAR_RGB), w, h).unwrap();
    }


    // roadmap: the contact sheet: every pose loud (top), and dressed (bottom:
    // a white-plaid fur, as Dustan imagined, with rose inner ears), to
    // out/bear_numbers.png.
    // cargo test --release mirror_bear_numbers -- --ignored --nocapture
    #[test]
    #[ignore]
    fn mirror_bear_numbers() {
        use crate::fabric::{Cloth, Spec, Weave};
        use crate::livery::Finish;
        let loud = crate::livery::numbers::loud(crate::livery::Species::Bear);
        let mut dressed = PaintShop::stock();
        dressed.set(B::Fur, Finish::with(Cloth::from_spec(Spec::new(Weave::Windowpane, &[[0.57, 0.55, 0.47], [0.61, 0.61, 0.61]])), None)); // white lines on the cream
        dressed.set(B::InnerEars, Finish::plain([0.50, 0.26, 0.30]));
        let poses = every_pose();
        let n = poses.len();
        let cols = 13;
        let rows = n.div_ceil(cols);
        let (w, h) = (2200usize, 340 * rows * 2);
        let a = w as f32 / h as f32;
        let mut geo = VertexBuffers::new();
        for (half, shop) in [&loud, &dressed].into_iter().enumerate() {
            for (i, (_, draw)) in poses.iter().enumerate() {
                let start = geo.vertices.len();
                draw(&mut geo, shop);
                let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
                for v in &geo.vertices[start..] { for j in 0..2 { lo[j] = lo[j].min(v.pos[j]); hi[j] = hi[j].max(v.pos[j]); } }
                let cw = 2.0 * a / cols as f32;
                let ch = 2.0 / (2 * rows) as f32;
                let k = (0.9 * cw / ((hi[0] - lo[0]) * 16.0 / 9.0).max(1e-4)).min(0.9 * ch / (hi[1] - lo[1]).max(1e-4));
                let row = half * rows + i / cols;
                let (cx, cy) = (-a + cw * ((i % cols) as f32 + 0.5), 1.0 - ch * (row as f32 + 0.5));
                for v in &mut geo.vertices[start..] { v.pos = [(cx + (v.pos[0] - 0.5 * (lo[0] + hi[0])) * 16.0 / 9.0 * k) / a, cy + (v.pos[1] - 0.5 * (lo[1] + hi[1])) * k]; }
            }
        }
        std::fs::create_dir_all("out").unwrap();
        crate::mirror::save_png("out/bear_numbers.png", &crate::mirror::raster(&geo, w, h, 2, crate::gpu::CLEAR_RGB), w, h).unwrap();
        eprintln!("out/bear_numbers.png: {}", poses.iter().map(|p| p.0.as_str()).collect::<Vec<_>>().join(" "));
    }

    #[test]
    fn a_bear_rears_up_by_a_paper_flop_and_its_views_snap_to_what_it_has() {
        let mut rng = Rng::new(3);
        let mut b = Bear::new(1, Vec2::new(0.0, 5.0), &mut rng);
        b.yaw = 0.8; // a quarter view on all fours
        for _ in 0..60 { b.step(1.0 / 60.0); }
        assert_eq!((b.shown.stance, b.shown.view), (Stance::Fours, View::FrontQ));
        b.stance = Stance::Standing;
        b.step(1.0 / 60.0);
        assert!(b.turn.is_some(), "rearing up is a paper flop");
        for _ in 0..60 { b.step(1.0 / 60.0); }
        assert_eq!(b.shown.stance, Stance::Standing);
        assert!(matches!(b.shown.view, View::Front | View::Side | View::Back), "standing has no quarter cards: {:?}", b.shown.view);
    }

    #[test]
    #[ignore]
    fn mirror_bear_sheet() {
        // all fours in five views (walking), then standing (facing us reaching,
        // side-on, from behind mauling) and sitting (facing us looking aside and
        // sniffing, side-on, from behind looking aside), and a dressed one
        use crate::mirror::{raster, save_png};
        use crate::wear::{Garment, Owner};
        use crate::fabric::{royal, candy_plaid, holly_plaid, Cloth, NAVY, GREEN};
        let (w, h) = (1800usize, 1000usize);
        let a = w as f32 / h as f32;
        let cam = Camera::level(3.4, 1.0);
        let z = 14.5;
        let mut geo = VertexBuffers::new();
        let mut rng = Rng::new(21);
        struct Spec { x: f32, lift: f32, yaw: f32, stance: Stance, speed: f32, look: f32, sniff: f32, maul: f32, reach: f32, wiggle: f32, dressed: bool }
        let sp = |x, lift, yaw, stance, speed| Spec { x, lift, yaw, stance, speed, look: 0.0, sniff: 0.0, maul: 0.0, reach: 0.0, wiggle: 0.0, dressed: false };
        let mut specs = vec![
            sp(-5.6, 1.6, 0.0, Stance::Fours, AMBLE), sp(-2.9, 1.6, std::f32::consts::FRAC_PI_4, Stance::Fours, AMBLE), sp(0.1, 1.6, std::f32::consts::FRAC_PI_2, Stance::Fours, AMBLE),
            sp(3.0, 1.6, 3.0 * std::f32::consts::FRAC_PI_4, Stance::Fours, AMBLE), sp(5.6, 1.6, std::f32::consts::PI, Stance::Fours, AMBLE),
        ];
        let mut st = sp(-5.6, -1.5, 0.0, Stance::Standing, 0.0); st.reach = 1.0; specs.push(st);
        specs.push(sp(-3.6, -1.5, std::f32::consts::FRAC_PI_2, Stance::Standing, 0.0));
        let mut ml = sp(-1.6, -1.5, std::f32::consts::PI, Stance::Standing, 0.0); ml.maul = 1.0; specs.push(ml);
        let mut s1 = sp(0.6, -1.5, 0.0, Stance::Sitting, 0.0); s1.look = 0.8; s1.sniff = 1.0; specs.push(s1);
        specs.push(sp(2.6, -1.5, -std::f32::consts::FRAC_PI_2, Stance::Sitting, 0.0));
        let mut s3 = sp(4.4, -1.5, std::f32::consts::PI, Stance::Sitting, 0.0); s3.look = -0.9; specs.push(s3);
        let mut dr = sp(6.2, -1.5, 0.0, Stance::Fours, 0.0); dr.dressed = true; specs.push(dr);
        for s in specs {
            let mut b = Bear::new(1, Vec2::new(s.x, z), &mut rng);
            b.yaw = s.yaw; b.stance = s.stance; b.speed = s.speed; b.look = s.look; b.sniff = s.sniff; b.maul = s.maul; b.reach = s.reach; b.wiggle = s.wiggle;
            b.shown = BPose::for_heading(s.yaw, s.stance, BPose { stance: s.stance, view: View::Front, dir: 1.0 });
            b.lift = s.lift;
            if s.dressed {
                let g = |kind, c: Cloth| Garment { kind, cloth: c, length: 0.35, owner: Owner(4) };
                let _ = b.worn.put_on(g(Kind::Cap, Cloth::plain(NAVY)));
                let _ = b.worn.put_on(g(Kind::Scarf, royal()));
                for c in [holly_plaid(), Cloth::plain(GREEN)] { let _ = b.worn.put_on(g(Kind::Mitten, c)); }
                for c in [candy_plaid(), candy_plaid()] { let _ = b.worn.put_on(g(Kind::Socks, c)); }
            }
            for _ in 0..40 { b.step(1.0 / 60.0); }
            b.draw(&mut geo, &cam, a, PaintShop::stock_ref());
        }
        save_png("/home/claude/out/bears.png", &raster(&geo, w, h, 2, crate::gpu::CLEAR_RGB), w, h).unwrap();
    }
}
