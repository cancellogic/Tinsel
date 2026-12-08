// deer — reindeer crossing the green (user, session 3): they come in from
// stage left or right and leave by the other side; one that runs into an
// elf or a penguin bowls it over in a ski-hill yard sale, stops, lowers its
// head to rack up what fell (mittens and hats on its tines; a scarf round its
// neck), and carries on. Simple pantins: side-on, mirrored to the way they
// run, legs on loose brads that swing wildly. A deer that sniffs a burn
// barrel's smoke gets a sootier nose. Half the time they're far off in the
// hills, small and hazy, and touch nothing.
//
// This file is the deer's body: how it runs, nods, swings its legs and is
// drawn. What it does is the green's business.

#![allow(dead_code)]

use crate::camera::Camera;
use crate::draw::{GpuVertex, VertexBuffers};
use crate::ground::{far_snow, haze};
use crate::penguin::Kit;
use crate::sim::{Rng, Vec2};
use crate::wear::{plans, Kind, Place, Tails, Worn};
use crate::livery::{PaintShop, ReindeerPart as R};

pub const RUN: f32 = 2.6;        // a deer's run (world units/s)
pub const HOP: f32 = 0.6;        // a leap's length (s)...
const HOP_HIGH: f32 = 0.7;       // ...and height (x its own)
pub const STOMP: f32 = 0.32;     // a stomp's length (s)...
const STOMP_HIGH: f32 = 0.22;    // ...and height
pub const PRONK: f32 = 0.42;     // a pronk's bounce (s)...
const PRONK_HIGH: f32 = 0.42;    // ...and height

/// What a deer's legs are about (session 3: its yard's games).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Legs {
    Gait,  // its gallop (or a stand)
    Paw,   // cratering: the near fore lifted and struck back at the snow, again and again
    Stiff, // a pronk: all four straight, a little splayed
    Flap,  // a flier: all four churning, much faster than any gallop
    Flail, // falling: every which way
    Fold,  // sunk in a drift: tucked under it
    // flying lessons (user, session 3): "four legs, each swinging like an energized double pendulum"; "helicoptering
    // lower legs and stable upper legs"; "deer body legs held like a DJI drone with helicoptering lower legs"
    Pendulum, // each leg a driven double pendulum: wild, never twice the same
    Rotor,    // uppers held still under it, shins spinning flat about the knee
    Drone,    // uppers straight out fore and aft like a quadcopter's arms, shins spinning at their ends
    Leap,     // flying, really flying (on a muskox's back, it hasn't noticed): fore legs flung forward, hinds back, rocking
}

impl Legs {
    /// Spinning shins (drawn as rotors seen edge on).
    fn spins(self) -> bool { matches!(self, Legs::Rotor | Legs::Drone) }
}
const GALLOP_HZ: f32 = 2.2;      // strides a second at a full run
const LEG_K: f32 = 70.0;         // upper legs' springs toward the gallop (1/s^2)...
const LEG_DAMP: f32 = 3.0;       // ...lightly damped: they overshoot and fling
const SHIN_K: f32 = 22.0;        // the shins are looser still: they flop after
const SHIN_DAMP: f32 = 2.0;
const PEND_G: f32 = 75.0;        // a leg as a double pendulum: gravity over length (fast: these legs are working hard)...
const PEND_E: f32 = 4.3;         // ...the energy its hip keeps it at (x PEND_G: the lower link well over the top)...
const PEND_DRIVE: f32 = 110.0;   // ...and how hard the hip pumps toward that
const ROTOR_HZ: f32 = 7.0;       // a shin rotor's turns a second
// the goggles' lenses and strap are parts (livery.rs: ReindeerPart::Lenses, Strap); the glint is no part of it
const GOGGLE_GLINT: [f32; 3] = [0.61, 0.58, 0.52]; // a bauble's shine
const BLUR: [f32; 3] = [0.58, 0.58, 0.6]; // a rotor's sweep: a pale grey blur (paper colours stay under 0.61)
const NOD_RATE: f32 = 3.0;       // how briskly the head goes down to the snow and back
const FAR_HAZE: f32 = 0.78;      // a far deer is mostly winter haze

const WRAPS: [(f32, f32, f32); 2] = [(0.26, 0.46, 0.84), (0.1, 0.32, 0.96)]; // a scarf's turns: along the neck, and shade
const KNOT: Vec2 = Vec2 { x: 0.43, y: 0.74 }; // ...tied at the throat, between the turns
const NECK_STRETCH: f32 = 0.24; // a full nod drops the muzzle this much further (heights): just above the snow (0.3: a giraffe in reverse, nose under it)
// its coat, ruff, antlers, hooves and nose are its parts (livery.rs: ReindeerPart, stock as they always were)
const SOOT: [f32; 3] = [0.01, 0.01, 0.01];
const EYE: [f32; 3] = [0.02, 0.02, 0.02];

pub struct Deer {
    pub id: u64,
    pub at: Vec2,          // on the ground: x, z
    pub lift: f32,
    pub dir: f32,          // +1 runs to screen right, -1 left
    pub h: f32,            // shoulder-ish scale (an elf is about 1)
    pub speed: f32,
    pub tines: u8,
    pub worn: Worn,        // a scarf at the neck; one thing per tine
    pub soot: f32,         // 0 a brown nose .. 1 black with smoke
    pub nod: f32,          // 0 head up .. 1 down at the snow (racking up)
    pub nod_to: f32,
    pub far: bool,         // off in the hills: hazy, small, touches nothing
    pub hop: f32,          // seconds left in a leap (clean over a safe elf's head) or a stomp
    hop_len: f32,          // ...that one's whole length (s)
    hop_high: f32,         // ...and height (x its own)
    pub fade: f32,
    pub wind: f32,
    pub clock: f32,
    legs: [[f32; 4]; 4],   // per leg: upper angle, its spin, shin angle, its spin
    pub pitch: f32,        // the whole deer turned about its middle (rad, nose up +): a flier's wobble, a tumble, a shake
    pub air: f32,          // how high off the snow (x its own: a flier), or below it (sunk in a drift: < 0)
    pub legs_do: Legs,     // what its legs are about (a gallop or stand, else pawing, stiff for a pronk, flapping, flailing, folded)
    spin: f32,             // the shin rotors' turn (rad)
    pub goggles: bool,     // an aviator's fourth go: two baubles bridged across its nose (user, session 3: "it dons glasses")
    phase: f32,
    tails: Tails,
    seed: u32,
}

// roadmap: one leg as a driven double pendulum (equal links, equal
// masses; angles from straight down: the upper's, and the shin's own,
// which is relative to the upper as the drawing wants). The standard
// equations in absolute angles, stepped in eight small semi-implicit
// pieces (it's stiff when the shin whips round). The hip pumps: a torque
// along the upper's swing while the leg's energy is under PEND_E, against
// it when over, so it never dies down and never runs away. Angles are
// wrapped (the equations only see sines and cosines), so leaving this for
// a spring never unwinds a dozen turns. A tiny per-leg nudge at the start
// sends the four off on different paths: chaos does the rest.
fn pendulum(leg: &mut [f32; 4], j: usize, dt: f32) {
    use std::f32::consts::PI;
    let wrap = |a: f32| (a + PI).rem_euclid(2.0 * PI) - PI;
    let (mut t1, mut w1) = (leg[0], leg[1]);
    let (mut t2, mut w2) = (leg[0] + leg[2], leg[1] + leg[3]);
    if w1.abs() + w2.abs() < 0.5 { w1 += 3.0 + 0.7 * j as f32; w2 -= 2.0 + 0.4 * j as f32; } // a kick off, each its own
    let g = PEND_G;
    let n = 8;
    let h = dt / n as f32;
    for _ in 0..n {
        let d = t1 - t2;
        let den = 3.0 - (2.0 * d).cos(); // (2m - m cos 2d) / m, with m = 1
        let a1 = (-3.0 * g * t1.sin() - g * (t1 - 2.0 * t2).sin() - 2.0 * d.sin() * (w2 * w2 + w1 * w1 * d.cos())) / den;
        let a2 = 2.0 * d.sin() * (2.0 * w1 * w1 + 2.0 * g * t1.cos() + w2 * w2 * d.cos()) / den;
        // energy (per unit mass and length squared): kinetic plus potential, zero hanging still
        let e = w1 * w1 + 0.5 * w2 * w2 + w1 * w2 * d.cos() + g * (3.0 - 2.0 * t1.cos() - t2.cos());
        let pump = PEND_DRIVE * ((PEND_E * g - e) / (PEND_E * g)).clamp(-1.0, 1.0) * w1.signum();
        w1 += (a1 + pump) * h;
        w2 += a2 * h;
        t1 += w1 * h;
        t2 += w2 * h;
    }
    let (t1, t2) = (wrap(t1), wrap(t2));
    *leg = [t1, w1, wrap(t2 - t1), w2 - w1];
}

impl Deer {
    pub fn new(id: u64, at: Vec2, dir: f32, far: bool, rng: &mut Rng) -> Deer {
        let tines = 6 + (rng.unit() * 7.0) as u8; // 6..12, as the wear plan says
        Deer {
            id, at, lift: 0.0, dir, h: 0.95 + 0.2 * rng.unit(), speed: 0.0, tines, worn: Worn::body(&plans::deer(tines)),
            soot: 0.0, nod: 0.0, nod_to: 0.0, far, hop: 0.0, hop_len: HOP, hop_high: HOP_HIGH, fade: 1.0, wind: 0.0, clock: rng.unit() * 10.0,
            legs: [[0.0; 4]; 4], pitch: 0.0, air: 0.0, legs_do: Legs::Gait, spin: 0.0, goggles: false, phase: rng.unit(), tails: Tails::default(), seed: (rng.unit() * 1e6) as u32,
        }
    }

    // roadmap: one step of its body. The gallop's phase runs with speed; each
    // leg's upper card is a lightly damped spring toward its place in a rotary
    // gallop (fronts a beat apart, hinds half a stride on), the swing growing
    // with speed, so it overshoots and flings; each shin hangs off its upper
    // leg as a looser spring toward a fold that follows the swing, so it
    // flops after it. Standing, they settle under it with a little wobble.
    // The head goes down toward nod_to. A scarf's tails hang from its neck.
    pub fn step(&mut self, dt: f32) {
        self.clock += dt;
        self.hop = (self.hop - dt).max(0.0);
        let run = if self.legs_do == Legs::Flap { 1.3 } else { (self.speed / RUN).min(1.3) };
        self.phase += if self.legs_do == Legs::Flap { 3.2 } else { GALLOP_HZ * run } * dt; // a flier churns far faster than it ever ran
        self.nod += (self.nod_to - self.nod) * (1.0 - (-NOD_RATE * dt).exp());
        const BEATS: [f32; 4] = [0.0, 0.12, 0.5, 0.62]; // near fore, far fore, near hind, far hind
        let c = self.clock;
        self.spin = (self.spin + ROTOR_HZ * std::f32::consts::TAU * dt) % std::f32::consts::TAU;
        if self.legs_do == Legs::Pendulum {
            for (j, leg) in self.legs.iter_mut().enumerate() { pendulum(leg, j, dt); }
            return self.after_legs(dt);
        }
        for (j, leg) in self.legs.iter_mut().enumerate() {
            let a = (self.phase + BEATS[j]) * std::f32::consts::TAU;
            let fore = j < 2;
            let (aim, fold) = match self.legs_do {
                Legs::Gait | Legs::Flap => (run * if fore { 0.95 * a.sin() + 0.2 } else { 0.85 * a.sin() - 0.1 },
                                            run * (if fore { -1.1 } else { 0.9 }) * (0.5 + 0.5 * (a + 1.3).sin())),
                // the near fore up and forward, then struck back and down at the snow (about 2.5 a second); the rest stand
                Legs::Paw => if j == 0 { let s = (c * 16.0).sin(); (0.35 + 0.55 * s, -1.0 * (0.5 + 0.5 * s)) } else { (0.0, 0.0) },
                Legs::Stiff => (if fore { 0.18 } else { -0.18 }, 0.0),
                Legs::Flail => (1.1 * (c * 9.0 + j as f32 * 1.7).sin(), 1.4 * (c * 11.0 + j as f32 * 2.3).sin()),
                Legs::Fold => (if fore { 1.2 } else { -1.1 }, if fore { -2.0 } else { 2.0 }),
                Legs::Rotor => (if fore { 0.12 } else { -0.12 }, 0.0),
                Legs::Drone => (if fore { 1.4 } else { -1.4 }, 0.0), // out fore and aft, a little up
                // a rocking-horse leap that never lands: the swing breathing in and out, shins a touch tucked
                Legs::Leap => { let r = 0.18 * (c * 2.3).sin(); (if fore { 1.3 + r } else { -1.3 + r }, if fore { -0.25 } else { 0.25 }) }
                Legs::Pendulum => (0.0, 0.0), // (stepped above)
            };
            leg[1] += (-LEG_K * (leg[0] - aim) - LEG_DAMP * leg[1]) * dt;
            leg[0] = (leg[0] + leg[1] * dt).clamp(-1.6, 1.6);
            leg[3] += (-SHIN_K * (leg[2] - fold) - SHIN_DAMP * leg[3] - 0.4 * leg[1]) * dt;
            leg[2] = (leg[2] + leg[3] * dt).clamp(-2.2, 2.2);
        }
        self.after_legs(dt);
    }

    /// How hard its legs are kicking just now (their uppers' mean spin, signed: the body rocks against it).
    pub fn leg_kick(&self) -> f32 { self.legs.iter().map(|l| l[1]).sum::<f32>() / 4.0 }

    fn after_legs(&mut self, _dt: f32) {}

    /// Its scarf's tails, hung from the knot where it's drawn. Called once a frame after everything that moves it
    /// (its plan, a flight, a bout, a muskox's back): stepped in step(), they chased where it was a moment before.
    pub fn dress(&mut self, dt: f32) {
        if let Some(g) = self.worn.get(Place::Neck) {
            let a = self.knot_world();
            let b = [a[0] - 0.03 * self.dir * self.h, a[1], a[2]];
            let lens = [g.length * self.h * 1.2, 0.9 * g.length * self.h];
            for _ in 0..2 { self.tails.step([a, b], lens, self.lift, self.wind - self.dir * self.speed * 0.8, self.clock, 0.5 * dt); }
        }
    }

    /// How far its scarf's tails start from the knot as drawn right now, in its heights (a check).
    #[cfg(test)]
    pub fn scarf_gap(&self) -> Option<f32> {
        self.worn.get(Place::Neck)?;
        let (a, n) = (self.knot_world(), self.tails.nodes[0].first()?);
        Some(((a[0] - n[0]).powi(2) + (a[1] - n[1]).powi(2)).sqrt() / self.h)
    }

    /// A point on the throat edge of the neck (f: 0 at its root .. 1 at the jaw), or off it (out: in heights, along
    /// the way across to the nape; -1 a wrap's thickness proud of the edge).
    fn throat(f: f32, out: f32) -> Vec2 {
        let (a, b) = (Vec2::new(0.38, 0.7), Vec2::new(0.6, 0.98));
        let p = a.add(b.sub(a).scale(f));
        p.add(p.sub(Deer::nape(f, 0.0)).norm().scale(-0.018 * out))
    }

    /// A point on the nape (the back edge of the neck), likewise; out 1: a wrap's thickness proud of it.
    fn nape(f: f32, out: f32) -> Vec2 {
        let (a, b) = (Vec2::new(0.24, 0.8), Vec2::new(0.48, 1.04));
        let p = a.add(b.sub(a).scale(f));
        let across = Vec2::new(0.38, 0.7).add(Vec2::new(0.22, 0.28).scale(f));
        p.add(p.sub(across).norm().scale(0.018 * out))
    }

    /// Its body's height off the snow as drawn: the ground, a leap's arc, aloft (a flier) or sunk (a drift).
    fn up(&self) -> f32 {
        let leap = if self.hop > 0.0 { self.hop_high * self.h * (std::f32::consts::PI * (1.0 - self.hop / self.hop_len)).sin() } else { 0.0 };
        self.lift + leap + self.air * self.h
    }

    /// The gait's bob, as drawn.
    fn bob(&self) -> f32 { 0.03 * (self.speed / RUN).min(1.3) * ((self.phase * std::f32::consts::TAU * 2.0).sin()).abs() }

    /// A point of the head and neck (its own frame), as drawn: nodded, bobbing, the whole deer turned about its middle.
    fn head_drawn(&self, p: Vec2) -> Vec2 {
        let q = self.head_frame(p).add(Vec2::new(0.0, self.bob()));
        let piv = Vec2::new(0.0, 0.64);
        if self.pitch == 0.0 { q } else { q.sub(piv).rot(self.pitch).add(piv) }
    }

    /// The scarf's knot in the world, exactly where it's drawn (user, session 3: tails "off doing their own thing away
    /// from bodies"; they hung from a level, grounded neck while the deer leapt, flew, rode a muskox and tumbled).
    fn knot_world(&self) -> [f32; 3] {
        let n = self.head_drawn(KNOT);
        [self.at.x + n.x * self.dir * self.h, self.up() + n.y * self.h, self.at.y - 0.02]
    }

    /// The neck, head and antlers swing down about the neck's root as it nods.
    // (user, session 3: deer at a lichen patch or carrots "don't quite reach"; "heads a little lower and noses tilting
    // down a bit more". Swung about the neck's root alone, a full nod left the muzzle a third of its height above the
    // snow. Now the neck stretches as it goes down: each point drops by how far it is from the root (the root itself
    // stays on the body, the muzzle drops the full way), and the deepest nod tips the nose a little further.)
    fn head_frame(&self, p: Vec2) -> Vec2 {
        let pivot = Vec2::new(0.3, 0.7);
        let n = self.nod.clamp(0.0, 1.0); // (a dig asks for ~1.25; past 1 the neck went giraffe, the nose under the snow)
        let q = p.sub(pivot).rot(-1.25 * n - 0.15 * n * n).add(pivot);
        let reach = (p.sub(pivot).len() / 0.48).min(1.0);
        q.add(Vec2::new(0.05 * n * reach, -NECK_STRETCH * n * n * reach))
    }

    /// Where its mouth is (in the world): what it racks up is picked from here.
    pub fn muzzle(&self) -> [f32; 3] {
        let m = self.head_frame(Vec2::new(0.72, 0.93));
        [self.at.x + m.x * self.dir * self.h, self.lift + m.y * self.h, self.at.y]
    }

    /// Room on its rack or neck for this?
    pub fn wants(&self, k: Kind) -> bool { self.worn.wants(k) }

    // roadmap: the antlers. Each beam leaves the crown sweeping back and up,
    // then curls forward at the top (a cubic: a reindeer's C, not a comb);
    // the far beam sits a little behind and above the near one. The first
    // tine on each side is the brow tine, low and reaching forward over the
    // face; the rest branch off the upper beam, forward and up, each at its
    // own length and angle by the deer's seed (irregular, as antlers are).
    // Tines alternate near, far. Returns (root, tip, near?) per tine.
    fn beam(near: bool, t: f32) -> Vec2 {
        let (p0, p1, p2, p3) = (Vec2::new(0.58, 1.05), Vec2::new(0.3, 1.25), Vec2::new(0.3, 1.52), Vec2::new(0.6, 1.58));
        let m = 1.0 - t;
        let a = p0.scale(m * m * m).add(p1.scale(3.0 * m * m * t)).add(p2.scale(3.0 * m * t * t)).add(p3.scale(t * t * t));
        if near { a } else { a.add(Vec2::new(-0.09, 0.03)) }
    }

    fn tine_at(&self, i: u8) -> (Vec2, Vec2, bool) {
        let near = i.is_multiple_of(2);
        let k = (i / 2) as u32;
        let per = (self.tines as u32).div_ceil(2).max(2);
        let lot = |n: u32| ((self.seed as f32 * 0.013 + i as f32 * 7.31 + n as f32 * 3.7).sin() * 43758.5).fract().abs();
        if k == 0 {
            let root = Deer::beam(near, 0.12);
            return (root, root.add(Vec2::new(0.17 + 0.04 * lot(1), 0.02 + 0.04 * lot(2))), near);
        }
        let t = 0.42 + 0.55 * (k - 1) as f32 / (per - 1).max(1) as f32 + 0.05 * (lot(3) - 0.5);
        let root = Deer::beam(near, t.min(1.0));
        let len = 0.08 + 0.09 * lot(4);
        let ang = 0.35 + 0.6 * lot(5) + 0.3 * t;
        (root, root.add(Vec2::new(ang.cos(), ang.sin()).scale(len)), near)
    }

    // roadmap: draw it as a side-on paper puppet, mirrored to the way it runs:
    // the far legs and far antler beam (shaded), the body with its pale belly
    // and rump, a stub of tail; then the neck, its ruff, the head (ear, eye,
    // nose going black with soot), the near beam with its tines and whatever
    // hangs on them (a mitten dangling; a hat perched on a tip); the near legs
    // (two cards each, a hoof); a scarf round the neck with its tails. All of
    // neck, head and antlers swing down together when it nods. Far off in the
    // hills it is the same deer, small and nearly all haze.
    /// Its strings' tie-on points (user, session 3: "deer are fine with two"): head (lower as it nods to the snow) and rump.
    pub fn string_ties(&self) -> Vec<[f32; 3]> {
        let at = |along: f32, rise: f32| [self.at.x + along * self.h * self.dir, self.lift + rise * self.h, self.at.y];
        vec![at(0.55, 1.05 - 0.7 * self.nod), at(-0.5, 0.85)]
    }

    /// Up and over (a safe elf, a bear in the way).
    pub fn leap(&mut self) { self.hop = HOP; self.hop_len = HOP; self.hop_high = HOP_HIGH; }
    /// A short hard bounce where it stands, coming down on what's under it (session 3).
    pub fn stomp(&mut self) { self.hop = STOMP; self.hop_len = STOMP; self.hop_high = STOMP_HIGH; }
    /// A pronk: straight up on four stiff legs and down again, for no reason anyone can give.
    pub fn pronk(&mut self) { self.hop = PRONK; self.hop_len = PRONK; self.hop_high = PRONK_HIGH; }

    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, cam: &Camera, aspect: f32, shop: &PaintShop) {
        // a leap: an arc up and over, legs flung (the gallop carries on in the air); a stomp, a little one
        let up = self.up(); // aloft (a flier), or sunk in a drift
        let Some(c) = cam.project(self.at.x, up, self.at.y) else { return };
        let Some(u) = cam.project(self.at.x, up + 1.0, self.at.y) else { return };
        let per_world = (u.y - c.y).abs();
        let hz = if self.far { FAR_HAZE.max(haze(self.at.y)) } else { haze(self.at.y) * 0.9 };
        let mut k = Kit { shop, geo, c, unit: per_world * self.h, dir: self.dir, sx: 1.0, sy: 1.0, aspect, hz, far: far_snow(), fade: self.fade, h: self.h, over: 0.0, pass: 0 };
        let bob = self.bob();
        // the whole deer turned about its middle (a flier's wobble, a tumble, a shake): every point, every oval's lean
        let (piv, pitch) = (Vec2::new(0.0, 0.64), self.pitch);
        let tw = move |p: Vec2| if pitch == 0.0 { p } else { p.sub(piv).rot(pitch).add(piv) };
        let hf = |p: Vec2| self.head_drawn(p);
        // far side
        self.leg(&mut k, 1, Vec2::new(0.24, 0.6 + bob), 0.72, &tw);
        self.leg(&mut k, 3, Vec2::new(-0.3, 0.62 + bob), 0.72, &tw);
        self.antler_beam(&mut k, false, &hf);
        // body
        k.oval_part(tw(Vec2::new(0.0, 0.64 + bob)), 0.42, 0.17, 0.03 + pitch, R::Coat, 1.0);
        k.oval_part(tw(Vec2::new(0.02, 0.55 + bob)), 0.3, 0.06, 0.03 + pitch, R::Ruff, 0.9);
        k.oval_part(tw(Vec2::new(-0.38, 0.68 + bob)), 0.07, 0.08, pitch, R::Ruff, 0.95);
        k.poly_part(&[tw(Vec2::new(-0.42, 0.76 + bob)), tw(Vec2::new(-0.5, 0.72 + bob)), tw(Vec2::new(-0.42, 0.7 + bob))], R::Ruff, 0.95);
        // neck and ruff
        let neck = [hf(Vec2::new(0.22, 0.62)), hf(Vec2::new(0.38, 0.7)), hf(Vec2::new(0.6, 0.98)), hf(Vec2::new(0.48, 1.04)), hf(Vec2::new(0.24, 0.8))];
        k.poly_part(&neck, R::Coat, 1.0);
        k.poly_part(&[hf(Vec2::new(0.3, 0.64)), hf(Vec2::new(0.44, 0.72)), hf(Vec2::new(0.52, 0.9)), hf(Vec2::new(0.4, 0.86)), hf(Vec2::new(0.33, 0.74))], R::Ruff, 0.95);
        // head
        let rot_nod = -1.25 * self.nod + pitch;
        k.poly_part(&[hf(Vec2::new(0.5, 1.05)), hf(Vec2::new(0.44, 1.14)), hf(Vec2::new(0.53, 1.08))], R::Coat, 0.85); // ear
        k.oval_part(hf(Vec2::new(0.63, 0.99)), 0.15, 0.075, -0.35 + rot_nod, R::Coat, 1.0);
        k.dot(hf(Vec2::new(0.58, 1.03)), 0.016, EYE, 1.0);
        if self.goggles {
            // two baubles for lenses, the far one peeking past the brow, a strap of gold between them over the nose
            // (each lens rimmed in gold, as a bauble's cap is; big enough to read as goggles, not a red eye)
            k.stick_part(hf(Vec2::new(0.47, 1.06)), hf(Vec2::new(0.57, 1.04)), 0.016, R::Strap, 0.9); // the strap back round its head
            k.stick_part(hf(Vec2::new(0.575, 1.035)), hf(Vec2::new(0.67, 1.055)), 0.016, R::Strap, 0.9);
            k.dot_part(hf(Vec2::new(0.67, 1.055)), 0.05, R::Strap, 0.75);
            k.dot_part(hf(Vec2::new(0.67, 1.055)), 0.038, R::Lenses, 0.75);
            k.dot_part(hf(Vec2::new(0.575, 1.035)), 0.058, R::Strap, 1.0);
            k.dot_part(hf(Vec2::new(0.575, 1.035)), 0.045, R::Lenses, 1.0);
            k.dot(hf(Vec2::new(0.56, 1.052)), 0.013, GOGGLE_GLINT, 1.0);
        }
        k.oval_part_toward(hf(Vec2::new(0.76, 0.935)), 0.034, 0.027, rot_nod, R::Nose, 1.0, SOOT, self.soot); // blackening with smoke
        // the near beam and its tines, and what's racked on them
        self.antler_beam(&mut k, true, &hf);
        // near legs
        self.leg(&mut k, 0, Vec2::new(0.28, 0.58 + bob), 1.0, &tw);
        self.leg(&mut k, 2, Vec2::new(-0.26, 0.6 + bob), 1.0, &tw);
        // scarf
        // the scarf wrapped round the neck (user, session 3: the band "not always crossing the neck as if it was
        // physically banded and wrapped... it reads as stuck on, not worn"): two turns, each straight across from
        // the throat edge to the back edge and a little proud of both, the lower over the upper; the knot at the
        // throat, where the tails hang. Built from the neck's own edges, through the same nod and stretch.
        if let Some(g) = self.worn.get(Place::Neck) {
            for (lo, hi, shade) in WRAPS {
                let band = [Deer::throat(lo, -1.0), Deer::throat(hi, -1.0), Deer::nape(hi, 1.0), Deer::nape(lo, 1.0)].map(|p| hf(p));
                k.poly_cloth(&band, &g.cloth, shade);
            }
            k.oval_cloth(hf(KNOT), 0.035, 0.03, rot_nod, &g.cloth, 0.9);
        }
        self.draw_tails(&mut k, per_world, up);
    }

    fn antler_beam(&self, k: &mut Kit, near: bool, hf: &dyn Fn(Vec2) -> Vec2) {
        let shade = if near { 1.0 } else { 0.7 };
        let off = if near { Vec2::new(0.0, 0.0) } else { Vec2::new(-0.06, 0.03) };
        let _ = off;
        let pts: Vec<Vec2> = (0..=10).map(|j| Deer::beam(near, j as f32 / 10.0)).collect();
        for j in 1..pts.len() { k.stick_part(hf(pts[j - 1]), hf(pts[j]), 0.03 * (1.0 - 0.45 * j as f32 / 10.0), R::Beam, shade); }
        for i in 0..self.tines {
            let (root, tip, n) = self.tine_at(i);
            if n != near { continue; }
            k.stick_part(hf(root), hf(tip), 0.019, if i < 2 { R::BrowTines } else { R::Tines }, shade); // the first each side is the brow tine (tine_at)
            // what's racked here: a mitten dangles from the tip; a hat perches on it
            if let Some(g) = self.worn.get(Place::Tine(i)) {
                let t = hf(tip);
                match g.kind {
                    Kind::Cap => {
                        k.oval_cloth(t.add(Vec2::new(0.0, 0.035)), 0.06, 0.04, 0.0, &g.cloth, 0.95 * shade);
                        k.oval_cloth(t.add(Vec2::new(0.05, 0.005)), 0.045, 0.014, 0.0, &g.cloth, 0.8 * shade);
                    }
                    Kind::Socks => {
                        let swing = 0.25 * (self.clock * 4.0 + i as f32 * 1.3).sin() * (0.3 + (self.speed / RUN).min(1.0));
                        let leg = Vec2::new(0.0, -0.07).rot(swing);
                        k.oval_cloth(t.add(leg), 0.022, 0.06, swing, &g.cloth, 0.95 * shade);
                        k.oval_cloth(t.add(leg.scale(1.9)).add(Vec2::new(0.025, 0.0)), 0.035, 0.02, swing, &g.cloth, 0.95 * shade);
                    }
                    Kind::Hat => {
                        let sway = 0.08 * (self.clock * 3.0 + i as f32).sin();
                        let up = Vec2::new(sway, 1.0).norm();
                        let across = Vec2::new(up.y, -up.x);
                        k.poly_cloth(&[t.sub(across.scale(0.075)), t.add(up.scale(0.17)), t.add(across.scale(0.075))], &g.cloth, 0.95 * shade);
                        k.dot(t.add(up.scale(0.17)), 0.022, [0.58, 0.56, 0.5], shade);
                    }
                    _ => {
                        let swing = 0.25 * (self.clock * 4.0 + i as f32 * 1.3).sin() * (0.3 + (self.speed / RUN).min(1.0));
                        let hang = Vec2::new(0.0, -0.06).rot(swing);
                        k.oval_cloth(t.add(hang), 0.035, 0.05, swing, &g.cloth, 0.95 * shade);
                    }
                }
            }
        }
    }

    /// One leg: upper card from its hip or shoulder, shin from the knee, a hoof.
    fn leg(&self, k: &mut Kit, j: usize, hip: Vec2, shade: f32, tw: &dyn Fn(Vec2) -> Vec2) {
        let [up, _, shin, _] = self.legs[j];
        let knee = hip.add(Vec2::new(0.0, -0.27).rot(up));
        if self.legs_do.spins() {
            // a rotor seen edge on: the shin swept flat to and fro through the knee (its far half foreshortened
            // away), a faint blur where it's been, and the hoof on the tip
            // (a drone's on short masts up off its knees, as a quadcopter's motors sit, so the blades clear its arms)
            let a = self.spin + j as f32 * 1.3;
            let hub = if self.legs_do == Legs::Drone { knee.add(Vec2::new(0.0, 0.13)) } else { knee };
            let tip = hub.add(Vec2::new(0.3 * a.cos(), 0.025 * a.sin()));
            let back = hub.add(Vec2::new(-0.3 * a.cos(), -0.025 * a.sin()));
            let (knee, hub, tip, back) = (tw(knee), tw(hub), tw(tip), tw(back));
            k.oval(hub, 0.31, 0.03, self.pitch, BLUR, 0.6 * shade);
            k.stick_part(tw(hip), knee, 0.09, R::Coat, shade);
            if self.legs_do == Legs::Drone { k.stick_part(knee, hub, 0.04, R::Coat, shade); }
            k.stick_part(back, tip, 0.04, R::Coat, shade);
            k.oval_part(tip, 0.035, 0.022, self.pitch, R::Hooves, shade);
            return;
        }
        let foot = knee.add(Vec2::new(0.0, -0.3).rot(up + shin));
        let (hip, knee, foot) = (tw(hip), tw(knee), tw(foot));
        k.stick_part(hip, knee, 0.09, R::Coat, shade);
        k.stick_part(knee, foot, 0.05, R::Coat, shade);
        k.oval_part(foot, 0.035, 0.022, up + shin + self.pitch, R::Hooves, shade);
    }

    // (the tails go on the screen as the body does, a stage flat: its offset from the body's foot, at the body's
    // scale. Projected as true 3D they splayed off the neck near the screen's edges, where the camera looks down.)
    fn draw_tails(&self, k: &mut Kit, per_world: f32, up: f32) {
        const TAIL_W: f32 = 0.06;
        let Some(gm) = self.worn.get(Place::Neck) else { return };
        let c = k.c;
        for t in (0..2).rev() {
            let nodes = &self.tails.nodes[t];
            if nodes.len() < 2 { continue; }
            let pts: Vec<Vec2> = nodes.iter().map(|p| Vec2::new(c.x + (p[0] - self.at.x) * per_world, c.y + (p[1] - up) * per_world)).collect();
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

#[cfg(test)]
mod tests {
    use super::*;

    // roadmap: every way a reindeer can be drawn: standing, at a run, head
    // down at the snow, and each of its legs' doings (pawing, a pronk's stiff
    // legs, flapping, flailing, folded in a drift, the three flying lessons and
    // the muskox ride's leap), the aviator in goggles, a nose half black with
    // smoke, and one far off in the hills. Twelve tines, so every kind shows.
    // Placed close (z 1.5) so no haze mixes in, but for the far one.
    fn every_pose() -> Vec<(String, Deer)> {
        let mut rng = Rng::new(9);
        let mut out = Vec::new();
        let mut one = |name: &str, f: &dyn Fn(&mut Deer)| {
            let mut d = Deer::new(1, Vec2::new(0.0, 1.5), 1.0, false, &mut rng);
            d.tines = 12;
            d.worn = Worn::body(&plans::deer(12));
            f(&mut d);
            for _ in 0..40 { d.step(0.05); }
            out.push((name.to_string(), d));
        };
        one("standing", &|_| {});
        one("running", &|d| d.speed = RUN);
        one("nodding", &|d| { d.nod_to = 1.0; d.nod = 1.0; });
        for (name, legs) in [("paw", Legs::Paw), ("stiff", Legs::Stiff), ("flap", Legs::Flap), ("flail", Legs::Flail), ("fold", Legs::Fold),
                             ("pendulum", Legs::Pendulum), ("rotor", Legs::Rotor), ("drone", Legs::Drone), ("leap", Legs::Leap)] {
            one(name, &move |d| { d.legs_do = legs; d.air = if legs == Legs::Fold { -0.2 } else { 0.4 }; });
        }
        one("goggles", &|d| d.goggles = true);
        one("sooty", &|d| d.soot = 0.5);
        one("far", &|d| d.far = true);
        out
    }

    // roadmap: the paint-by-numbers check (livery::numbers) over every pose.
    #[test]
    fn every_part_is_named_in_every_pose_paint_by_numbers() {
        let cam = Camera::new(1.0 / 8.0, crate::scene::horizon(0.0));
        let draws: Vec<(String, Box<dyn Fn(&mut VertexBuffers<GpuVertex, u32>, &PaintShop)>)> = every_pose().into_iter()
            .map(|(n, d)| (n, Box::new(move |g: &mut VertexBuffers<GpuVertex, u32>, s: &PaintShop| d.draw(g, &cam, 16.0 / 9.0, s)) as Box<dyn Fn(&mut _, &_)>)).collect();
        let refs: Vec<(String, &dyn Fn(&mut VertexBuffers<GpuVertex, u32>, &PaintShop))> = draws.iter().map(|(n, f)| (n.clone(), f.as_ref())).collect();
        crate::livery::numbers::check(crate::livery::Species::Reindeer, &refs);
    }

    // roadmap: the contact sheet: every pose in the loud livery (top) and in
    // a royal-tartan coat with gold-leafed antlers noted (bottom), to
    // out/deer_numbers.png.
    // cargo test --release mirror_deer_numbers -- --ignored --nocapture
    #[test]
    #[ignore]
    fn mirror_deer_numbers() {
        use crate::livery::{Effect, Finish, Overlay};
        let loud = crate::livery::numbers::loud(crate::livery::Species::Reindeer);
        let mut dressed = PaintShop::stock();
        dressed.set(R::Coat, Finish::with(crate::fabric::royal(), None));
        dressed.set(R::Ruff, Finish::plain([0.58, 0.56, 0.50]));
        for p in [R::Beam, R::BrowTines, R::Tines] { dressed.set(p, Finish::with(crate::fabric::Cloth::plain([0.58, 0.45, 0.12]), Some(Overlay::new(Effect::MetalLeaf)))); }
        let poses = every_pose();
        let n = poses.len() as f32;
        let (w, h) = (2200usize, 360usize);
        let a = w as f32 / h as f32;
        let mut geo = VertexBuffers::new();
        for (row, shop) in [&loud, &dressed].into_iter().enumerate() {
            for (i, (_, d)) in poses.iter().enumerate() {
                let cam = Camera::new(1.0 / 8.0, crate::scene::horizon(0.0));
                let start = geo.vertices.len();
                d.draw(&mut geo, &cam, 1.0, shop);
                let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
                for v in &geo.vertices[start..] { for j in 0..2 { lo[j] = lo[j].min(v.pos[j]); hi[j] = hi[j].max(v.pos[j]); } }
                let cw = 2.0 * a / n;
                let k = (0.9 * cw / (hi[0] - lo[0]).max(1e-4)).min(0.9 / (hi[1] - lo[1]).max(1e-4));
                let (cx, cy) = (-a + cw * (i as f32 + 0.5), 0.5 - row as f32);
                for v in &mut geo.vertices[start..] { v.pos = [(cx + (v.pos[0] - 0.5 * (lo[0] + hi[0])) * k) / a, cy + (v.pos[1] - 0.5 * (lo[1] + hi[1])) * k]; }
            }
        }
        std::fs::create_dir_all("out").unwrap();
        crate::mirror::save_png("out/deer_numbers.png", &crate::mirror::raster(&geo, w, h, 2, crate::gpu::CLEAR_RGB), w, h).unwrap();
        eprintln!("out/deer_numbers.png: {}", poses.iter().map(|p| p.0.as_str()).collect::<Vec<_>>().join(" "));
    }

    #[test]
    fn a_running_deer_flings_its_legs_and_a_standing_one_settles() {
        let mut rng = Rng::new(5);
        let mut d = Deer::new(1, Vec2::new(0.0, 4.0), 1.0, false, &mut rng);
        d.speed = RUN;
        let (mut lo, mut hi) = (0.0f32, 0.0f32);
        for _ in 0..240 { d.step(1.0 / 60.0); lo = lo.min(d.legs[0][0]); hi = hi.max(d.legs[0][0]); }
        assert!(hi - lo > 1.2, "a run should swing a leg wildly ({lo:.2}..{hi:.2})");
        d.speed = 0.0;
        for _ in 0..600 { d.step(1.0 / 60.0); }
        assert!(d.legs.iter().all(|l| l[0].abs() < 0.15), "standing, its legs come to rest under it");
    }

    #[test]
    fn its_nose_blackens_and_its_head_goes_down_to_the_snow() {
        let mut rng = Rng::new(6);
        let mut d = Deer::new(1, Vec2::new(0.0, 4.0), -1.0, false, &mut rng);
        let up = d.muzzle()[1];
        d.nod_to = 1.0;
        for _ in 0..120 { d.step(1.0 / 60.0); }
        assert!(d.muzzle()[1] < up - 0.4 * d.h, "nodding brings its mouth down to the snow ({:.2} -> {:.2})", up, d.muzzle()[1]);
    }

    #[test]
    #[ignore]
    fn mirror_deer_sheet() {
        // a run each way (two strides apart), racking up with its head down
        // (mittens and a hat on the tines, a scarf on), a sooty nose, and a far
        // one in the hills
        use crate::mirror::{raster, save_png};
        use crate::wear::{Garment, Owner};
        use crate::fabric::{royal, candy_plaid, holly_plaid, Cloth, GOLD, GREEN};
        let (w, h) = (1800usize, 900usize);
        let a = w as f32 / h as f32;
        let cam = Camera::level(3.4, 0.9);
        let mut geo = VertexBuffers::new();
        let mut rng = Rng::new(12);
        let mut all = Vec::new();
        let spots: [(f32, f32, f32, f32, bool, f32, bool); 6] = [
            // x, lift, dir, speed, dressed, nod, far
            (-3.6, 1.2, 1.0, RUN, false, 0.0, false),
            (0.0, 1.2, -1.0, RUN, true, 0.0, false),
            (3.6, 1.2, 1.0, RUN * 0.6, false, 0.0, false),
            (-3.6, -1.1, 1.0, 0.0, true, 1.0, false),
            (0.0, -1.1, -1.0, 0.0, true, 0.0, false),
            (3.4, -1.1, 1.0, RUN, false, 0.0, true),
        ];
        for (n, (x, lift, dir, speed, dressed, nod, far)) in spots.iter().enumerate() {
            let mut d = Deer::new(n as u64, Vec2::new(*x, 8.0), *dir, *far, &mut rng);
            d.speed = *speed; d.nod_to = *nod; d.nod = *nod; d.lift = *lift;
            if n == 4 { d.soot = 1.0; }
            if *dressed {
                let g = |kind, c: Cloth| Garment { kind, cloth: c, length: 0.32, owner: Owner(9) };
                let _ = d.worn.put_on(g(Kind::Scarf, royal()));
                for c in [Cloth::plain(GOLD), holly_plaid(), Cloth::plain(GREEN)] { let _ = d.worn.put_on(g(Kind::Mitten, c)); }
                let _ = d.worn.put_on(g(Kind::Hat, candy_plaid()));
            }
            for _ in 0..(45 + 13 * n) { d.step(1.0 / 60.0); }
            all.push(d);
        }
        for d in &all { d.draw(&mut geo, &cam, a, PaintShop::stock_ref()); }
        save_png("/home/claude/out/deer.png", &raster(&geo, w, h, 2, crate::gpu::CLEAR_RGB), w, h).unwrap();
    }
}

#[cfg(test)]
mod pendulum_probe {
    #[test]
    fn a_pendulum_leg_flails_wildly_and_stays_finite() {
        let mut leg = [0.0f32; 4];
        let (mut lo, mut hi, mut slo, mut shi, mut over) = (0f32, 0f32, 0f32, 0f32, 0);
        for k in 0..(3 * 60) {
            super::pendulum(&mut leg, 1, 1.0 / 60.0);
            assert!(leg.iter().all(|v| v.is_finite() && v.abs() < 400.0), "{leg:?}");
            if k > 30 { lo = lo.min(leg[0]); hi = hi.max(leg[0]); slo = slo.min(leg[2]); shi = shi.max(leg[2]); if leg[2].abs() > 2.5 { over += 1; } }
        }
        eprintln!("upper {lo:.2}..{hi:.2}, shin {slo:.2}..{shi:.2}, shin over the top {over} of 150 frames");
        assert!(over > 10 && hi - lo > 2.5, "wild enough");
    }
}
