// puppet — one pantin on stage: its rig, its genome, where it stands and which
// way it faces, how each card is swinging, and how to draw it. The walk (gait),
// the route (runway) and later the gags decide what it *aims* for; this file
// makes it flop there and puts it on screen.

#![allow(dead_code)]

use crate::camera::Camera;
use crate::face::{mien, paint, FaceGenes, FaceState, Inks, Stroke};
use crate::hair::{Back, Hair};
use crate::fabric::{motif_shapes, Cloth, Motif, Outfit};
use crate::feeling::Pad;
use crate::draw::{GpuVertex, VertexBuffers};
use crate::genome::{Genome, EG};
use crate::pantin::{self, brad_push, choose_side, show_yaw, RigSpec, Side, Stock, Swing, TwistGroup};
use crate::sim::Vec2;
use crate::wear::{Owner, Place, Tails, Wardrobe, Worn};
use std::f32::consts::PI;

const SUB_DT: f32 = 1.0 / 120.0; // physics substep: the floppiest card stays stable
const WIND_GRIP: f32 = 2.2;      // how hard a breeze pushes a card's face (per unit of wind, per unit limp)
const BRAD_R: f32 = 0.011;
const LEVER_MIN: f32 = 0.26;
const FAR_ON: f32 = 0.259;  // |sin(turn)| past which one side counts as turned away (15 deg: user, session 2)...
const FAR_OFF: f32 = 0.122; // ...and below which neither does (7 deg)
const ATTEND_RATE: f32 = 2.2; // rad/s an attending body turns toward what it's looking at
const WRAP_V: f32 = 0.205; // the scarf's line across the chest card (the head's brad sits at 0.22)
const HEAD_LEAD: f32 = 0.6;
// the hat's tip, a noodle (in the hat card's units; it scales with the hat)
const TIP_NODES: usize = 9;
const TIP_FROM: f32 = 0.15;   // where it leaves the hat (the old tip card's pin)
const TIP_LEN: f32 = 0.38;    // longer than the old card (0.24): there's more to flop
const TIP_WIDTH: f32 = 0.17;  // across its root
const TIP_BEND: f32 = 2.3;    // how far it curls over by its end (rad)
const CHILL_ON: f32 = 3.0;  // seconds for the cold to set in...
const CHILL_OFF: f32 = 6.0; // ...and to leave once it's wrapped up again
/// Warm weather (scene::temp::WARM): how much of the cold is acted out, and how much faster an acted shiver
/// passes. Only the acting: `chill`, which the rules read (barrels, gifts), is the same in any weather.
const WARM_ACT: f32 = 0.5;
const WARM_RECOVER: f32 = 2.0;
const HUDDLE: f32 = 0.55;   // how far a frozen elf pulls its arms in (rad)   // the most the head twists ahead of the body (rad)      // the shortest lever gravity gets on a card (world units)       // brass brad radius (world units, height 1)

/// A puppet's paint, for now: one colour per side, an ink edge, brass brads.
#[derive(Clone, Copy, Debug)]
pub struct Paint {
    pub front: [[f32; 3]; crate::pantin::ELF_CARDS], // per card (rig order)
    pub back: [f32; 3],       // the card stock's raw back (the head's back is its skin, shaded)
    pub ink: [f32; 3],
    pub brass: [f32; 3],
}

/// A painted face and what drives it (elves have one; Red is blank).
pub struct Face {
    pub genes: FaceGenes,
    pub state: FaceState,
    pub inks: Inks,
    pub feeling: Pad,             // what the face shows comes from here
    pub fond: f32,                // 0..1 toward whoever it's looking at fondly
    pub near: f32,                // 0..1 how close that beloved is (the smooch)
    pub look_at: Option<[f32; 3]>, // a world point to look at (None: at us)
}

impl Face {
    pub fn new(genes: FaceGenes, skin: [f32; 3], seed: u64) -> Face {
        Face { genes, state: FaceState::new(seed), inks: Inks::for_skin(skin), feeling: Pad::default(), fond: 0.0, near: 0.0, look_at: None }
    }
}

pub struct Puppet {
    pub under_hat: Option<bool>, // its design's choice under the hat (None: as its luck has it)
    pub emblem: crate::emblem::Jersey, // the jersey: its front's emblem seen from the front, its back's from behind
    pub marks: std::cell::RefCell<Option<Vec<(crate::fabric::Piece, usize, usize)>>>, // while drawn by draw_marked: each garment piece's index range
    pub rig: &'static RigSpec,
    pub genome: Genome,
    pub stock: Stock,
    pub paint: Paint,
    pub at: Vec2,      // on the ground plane: x across, y = world z (depth)
    pub lift: f32,     // ground height under it (snowbanks)
    pub yaw: f32,      // the true turn (0 faces us); drawing snaps it, see pantin::show_yaw
    pub side: Side,
    pub root: Vec2,    // hip brad offset from standing (sway, bob), world units at height 1
    pub root_tilt: f32,
    pub aims: Vec<f32>,
    pub twist: [f32; 3],
    pub fade: f32,     // 0 invisible .. 1 solid: arriving and leaving by fading
    pub strings: f32,  // 0 none .. 1 marionette strings shown
    pub wind: f32,     // the breeze it last felt (strings lean with it)
    pub face: Option<Face>,
    pub cut_seed: u64, // the scissors' wobble: which lumps each card was cut with
    pub hair: Option<Hair>,
    pub outfit: Option<Outfit>,
    pub attend: f32,   // 0..1: how far the body turns toward what the face is looking at (0 while walking a route)
    pub worn: Worn,    // what it has on right now: anyone's things (see wear.rs)
    pub knot: f32,     // where the scarf is tied, across the chest (card units; the sign is the side)
    tails: Tails,      // the scarf's two tails, hanging in the world
    hat_tip: HatTip,   // the hat's floppy tip: a noodle like the scarf's tails (user: "the same snake")
    pub owns: Option<(Wardrobe, Owner)>, // what it owns, and who it is: missing things make it cold
    pub held: Option<([f32; 3], bool)>, // a bauble in hand (its colour; true: the left hand)
    pub warmth: f32,   // 0..1: a fire's heat on it (cancels that much of the cold)
    pub thin: f32,     // 1 as drawn .. 0 paper-thin and invisible (turning in and out of the world: magic)
    pub chill: f32,    // 0 snug .. 1 nothing on: what the rules read (a barrel, a gift)
    pub acted: f32,    // how cold it acts (the shiver and the huddle): chill itself, but for the weather (user: act cold, never look it)
    pub warm_air: bool, // the scene's warm setting: the cold acted smaller and shaken off sooner
    far_side: i8,      // which side is turned away: -1 its left, 1 its right, 0 neither (see draw)
    clock: f32,        // the puppet's own time (hair sways by it)
    swings: Vec<Swing>,
    last: Vec<(Vec2, Vec2)>, // each brad's previous position and velocity (plane, scaled)
    fresh: bool,
    spare: f32,              // leftover time below one substep
}

/// One card placed in the puppet's plane: its brad, its total swing, its axis.
#[derive(Clone, Copy, Debug)]
struct Placed { brad: Vec2, phi: f32, axis: Vec2 }

impl Puppet {
    pub fn new(rig: &'static RigSpec, genome: Genome, paint: Paint, at: Vec2) -> Puppet {
        let n = rig.cards.len();
        Puppet {
            rig, stock: genome.stock(), genome, paint, at, lift: 0.0, yaw: 0.0, side: Side::Front,
            root: Vec2::new(0.0, 0.0), root_tilt: 0.0, aims: vec![0.0; n], twist: [0.0; 3], fade: 1.0, strings: 0.0, wind: 0.0, face: None, cut_seed: 0, hair: None, outfit: None, attend: 0.0, clock: 0.0, far_side: 0, worn: Worn::default(), knot: 0.06, tails: Tails::default(), hat_tip: HatTip::default(), owns: None, chill: 0.0, acted: 0.0, warm_air: false, held: None, thin: 1.0, warmth: 0.0,
            swings: vec![Swing::default(); n], last: vec![(Vec2::new(0.0, 0.0), Vec2::new(0.0, 0.0)); n],
            fresh: true, spare: 0.0, marks: std::cell::RefCell::new(None), emblem: Default::default(), under_hat: None,
        }
    }

    pub fn height(&self) -> f32 { self.genome.get(EG::Height) }

    /// How far its scarf's tails start from the knot as drawn right now, in its heights (a check: they should be one).
    #[cfg(test)]
    pub fn scarf_gap(&self) -> Option<f32> {
        self.worn.get(Place::Neck)?;
        let a = self.tail_anchors(&self.place())[0];
        let n = self.tails.nodes[0].first()?;
        Some(((a[0] - n[0]).powi(2) + (a[1] - n[1]).powi(2)).sqrt() / self.height())
    }

    // roadmap: the designer's picking. Draw as usual, but note which index
    // range of the buffer each garment piece drew (card body with its weave,
    // band, hat tip, mittens, scarf wrap and tails), in draw order, so the
    // last range that holds a point is the piece on top there.
    /// Draw, and say which triangles are which piece of clothing.
    pub fn draw_marked(&self, geo: &mut VertexBuffers<GpuVertex, u32>, cam: &Camera, aspect: f32) -> Vec<(crate::fabric::Piece, usize, usize)> {
        *self.marks.borrow_mut() = Some(Vec::new());
        self.draw(geo, cam, aspect);
        self.marks.borrow_mut().take().unwrap_or_default()
    }

    fn mark(&self, piece: Option<crate::fabric::Piece>, from: usize, geo: &VertexBuffers<GpuVertex, u32>) {
        let Some(p) = piece else { return };
        if geo.indices.len() <= from { return; }
        if let Some(m) = self.marks.borrow_mut().as_mut() { m.push((p, from, geo.indices.len())); }
    }
    pub fn swing_angles(&self) -> Vec<f32> { self.swings.iter().map(|s| s.angle).collect() }
    fn card_scale(&self, i: usize) -> f32 {
        let h = self.height();
        // height reaches the head only weakly: a beanpole is long in the body
        // and legs, not big-headed (session 2: tall elves read as big heads)
        let head = h.powf(0.3) * self.genome.get(EG::Head);
        if i == pantin::HEAD as usize { head }
        else if i == pantin::HAT as usize || i == pantin::TIP as usize { head * self.genome.get(EG::HatSize) }
        else { h }
    }

    /// How much wider than typical a card is cut: the body follows girth;
    /// head and hat have their own genes.
    fn girth(&self, i: usize) -> f32 {
        if i == pantin::HEAD as usize || i == pantin::HAT as usize || i == pantin::TIP as usize { 1.0 } else { self.genome.get(EG::Girth) }
    }

    // roadmap: the scissors. Each card's outline is pushed in and out about its
    // middle by three slow waves (2, 3 and 5 lumps round), their phases and
    // sizes from the puppet's cut_seed and the card's index, scaled by the
    // lumpy gene, and doubled on the head: a circle cut by a three-year-old.
    // The same lumps serve the ink rim and the face, so they always match.
    fn lumps(&self, i: usize) -> [(f32, f32, f32); 3] {
        let mut r = crate::sim::Rng::new(self.cut_seed.wrapping_mul(0x9E37_79B9).wrapping_add(i as u64 * 7919));
        let k = self.genome.get(EG::Lumpy) * if i == pantin::HEAD as usize { 1.0 } else { 0.45 };
        [(2.0, 0.040 * k * r.unit(), r.unit() * std::f32::consts::TAU),
         (3.0, 0.030 * k * r.unit(), r.unit() * std::f32::consts::TAU),
         (5.0, 0.016 * k * r.unit(), r.unit() * std::f32::consts::TAU)]
    }

    // roadmap: forward kinematics in the puppet's plane (x across, y up,
    // origin on the ground between the feet). The root's brad stands at hip
    // height plus its sway; each child's brad is its pin, scaled, rotated by
    // its parent's total swing, added to the parent's brad; its own total swing
    // is the parent's plus its own. A card's axis is its rest direction (down or
    // up) rotated by its total swing.
    fn place(&self) -> Vec<Placed> {
        let h = self.height();
        let mut out: Vec<Placed> = Vec::with_capacity(self.rig.cards.len());
        for (i, c) in self.rig.cards.iter().enumerate() {
            let (brad, phi) = match c.parent {
                None => {
                    let (sx, sy) = self.shiver();
                    (Vec2::new((self.root.x + sx) * h, (pantin::ELF_HIP_HEIGHT + self.root.y + sy) * h), self.root_tilt)
                }
                Some(p) => {
                    let pp = out[p as usize];
                    let pin = Vec2::new(c.pin.x * self.girth(p as usize), c.pin.y); // a round body sets its limbs wider apart
                    (pp.brad.add(pin.scale(self.card_scale(p as usize)).rot(pp.phi)), pp.phi + self.swings[i].angle)
                }
            };
            let rest = Vec2::new(c.hangs.sin(), -c.hangs.cos());
            out.push(Placed { brad, phi, axis: rest.rot(phi) });
        }
        out
    }

    // roadmap: advance the cards by dt in fixed substeps. Per substep: place the
    // cards; from each brad's position history get its acceleration (finite
    // differences; the first step after birth sees none); then swing each
    // non-root card toward its aim under brad_push (gravity and the jolts of
    // its parent: the flop) plus the wind on its face. The wind is the breeze
    // across the screen; a card turned away from us shows it less face; limp
    // cards catch more of it.
    pub fn step(&mut self, dt: f32, wind_x: f32) {
        self.wind = wind_x;
        self.clock += dt;
        // cold comes on over a few seconds and leaves more slowly
        let cold = (self.owns.as_ref().map_or(0.0, |(w, o)| self.worn.cold(w, *o)) - self.warmth).max(0.0);
        let rate = if cold > self.chill { CHILL_ON } else { CHILL_OFF };
        self.chill += (cold - self.chill) * (1.0 - (-dt / rate).exp());
        // the acting follows the same cold by the same law; in warm air, at WARM_ACT and leaving WARM_RECOVER times sooner
        // (in normal air it runs the very sum chill does, so it is chill)
        let (act, recover) = if self.warm_air { (WARM_ACT, WARM_RECOVER) } else { (1.0, 1.0) };
        let want = cold * act;
        let rate = if want > self.acted { CHILL_ON } else { CHILL_OFF / recover };
        self.acted += (want - self.acted) * (1.0 - (-dt / rate).exp());
        self.turn_to_attend(dt);
        self.side = choose_side(self.yaw, self.side);
        // which side is turned away, with hysteresis so a sashay's twist can't flicker it
        let s = show_yaw(self.yaw + self.twist[1], self.side).sin();
        // turning toward screen right (s > 0) brings the screen-left side toward
        // us and sends the right side (x > 0) away (session 2: this was backwards,
        // and elves facing each other looked like they talked behind their backs)
        let want = if s > FAR_ON { 1 } else if s < -FAR_ON { -1 } else { self.far_side };
        self.far_side = if s.abs() < FAR_OFF { 0 } else { want };
        self.spare += dt;
        while self.spare >= SUB_DT {
            self.spare -= SUB_DT;
            let placed = self.place();
            let face = show_yaw(self.yaw, self.side).cos().abs();
            for (i, c) in self.rig.cards.iter().enumerate() {
                let pos = placed[i].brad;
                let (p0, v0) = self.last[i];
                let v = if self.fresh { Vec2::new(0.0, 0.0) } else { pos.sub(p0).scale(1.0 / SUB_DT) };
                let acc = if self.fresh { Vec2::new(0.0, 0.0) } else { v.sub(v0).scale(1.0 / SUB_DT) };
                self.last[i] = (pos, v);
                if c.parent.is_none() { continue; }
                // a stub of card is stiffer, not floppier: gravity's lever never
                // shorter than LEVER_MIN (tiny hats toppled without this)
                let len = (c.len * self.card_scale(i)).max(LEVER_MIN);
                let wind = -WIND_GRIP * (0.3 + c.limp) * placed[i].axis.y * wind_x * face / len.max(0.05);
                let push = brad_push(placed[i].axis, acc, len) + wind;
                let aim = self.aims[i] + self.huddle(i);
                pantin::swing_step(&mut self.swings[i], aim, push, self.stock, c.limp, SUB_DT);
                pantin::swing_stop(&mut self.swings[i], c.stop);
            }
            self.fresh = false;
            let rest = self.tip_rest(&placed);
            let clock = self.clock;
            self.hat_tip.step(&rest, wind_x, clock, SUB_DT);
            if let Some(g) = self.worn.get(Place::Neck) {
                let h = self.height();
                let anchors = self.tail_anchors(&placed);
                let lens = [g.length * h, 0.75 * g.length * h];
                let (lift, clock) = (self.lift, self.clock);
                self.tails.step(anchors, lens, lift, wind_x, clock, SUB_DT);
            }
        }
        self.step_face(dt);
    }

    /// Where a point on a card is in the world (the card's own frame, as drawn).
    fn card_world(&self, placed: &[Placed], i: usize, u: f32, v: f32) -> [f32; 3] {
        let c = &self.rig.cards[i];
        let pl = placed[i];
        let rest = Vec2::new(c.hangs.sin(), -c.hangs.cos());
        let p = pl.brad.add(Vec2::new(u, 0.0).add(rest.scale(v)).scale(self.card_scale(i)).rot(pl.phi));
        let g = match c.twist { TwistGroup::Hips => 0, TwistGroup::Chest => 1, TwistGroup::Head => 2 };
        let (sy, cy) = show_yaw(self.yaw + self.twist[g], self.side).sin_cos();
        [self.at.x + p.x * cy, self.lift + p.y, self.at.y + 0.35 * p.x * sy]
    }

    // roadmap: attending. When the face has something to look at and the
    // puppet is attending (two elves chatting turn toward each other), the
    // head twists ahead toward it first (up to HEAD_LEAD), and the body
    // follows more slowly: its yaw eases toward the target's bearing, by
    // `attend` of the way. The bearing uses the same convention as a route's
    // heading (gait::facing): 0 faces us, +pi/2 faces screen right.
    fn turn_to_attend(&mut self, dt: f32) {
        let target = self.face.as_ref().and_then(|f| f.look_at);
        let Some(t) = target.filter(|_| self.attend > 0.0) else {
            self.twist[2] *= 1.0 - (-4.0 * dt).exp();
            return;
        };
        let (dx, dz) = (t[0] - self.at.x, t[2] - self.at.y);
        if dx.abs() + dz.abs() < 1e-3 { return; }
        let bearing = dx.atan2(-dz);
        let want = pantin::wrap(bearing * self.attend);
        let gap = pantin::wrap(want - self.yaw);
        let step = (ATTEND_RATE * dt).min(gap.abs()) * gap.signum();
        self.yaw = pantin::wrap(self.yaw + step);
        let rest = pantin::wrap(want - self.yaw);
        let lead = rest.clamp(-HEAD_LEAD, HEAD_LEAD);
        self.twist[2] += (lead - self.twist[2]) * (1.0 - (-8.0 * dt).exp());
    }

    // roadmap: acting cold. A shiver: the hips tremble side to side at about
    // 6.5 Hz with a faster flutter over it, and bob a little, in proportion to
    // chill. A huddle: both arms pulled in across the chest (the left arm's
    // swing positive, the right's negative) with their own small tremble, and
    // the head ducked a touch. Both are offsets on top of whatever pose or
    // walk is aimed for, never written into it, so they can't accumulate.
    fn shiver(&self) -> (f32, f32) {
        let t = self.clock;
        let c = self.acted;
        (c * (0.0060 * (t * 41.0).sin() + 0.0025 * (t * 61.0).sin()), c * 0.0025 * (t * 47.0).sin())
    }

    fn huddle(&self, i: usize) -> f32 {
        if self.acted <= 0.0 { return 0.0; }
        let tremble = 0.05 * (self.clock * 44.0 + i as f32).sin();
        let c = self.acted;
        match i as u8 {
            pantin::ARM_L => c * (HUDDLE + tremble),
            pantin::ARM_R => -c * (HUDDLE + tremble),
            pantin::HEAD => c * 0.06 * if self.knot > 0.0 { 1.0 } else { -1.0 },
            _ => 0.0,
        }
    }

    // roadmap: the hat tip's resting shape: out of the hat's top, up, curling
    // over toward the elf's own side (the scarf knot's side) as it goes, the
    // bend growing along it. Walked out from the hat card's frame point by
    // point, then put into the world as the hat stands now.
    fn tip_rest(&self, placed: &[Placed]) -> Vec<[f32; 3]> {
        let h = pantin::HAT as usize;
        let side = if self.knot >= 0.0 { 1.0 } else { -1.0 };
        let ds = TIP_LEN / (TIP_NODES - 1) as f32;
        let (mut u, mut v) = (0.0, TIP_FROM);
        (0..TIP_NODES).map(|k| {
            if k > 0 {
                let s = k as f32 / (TIP_NODES - 1) as f32;
                let th = TIP_BEND * s.powf(1.6);
                u += side * th.sin() * ds;
                v += th.cos() * ds;
            }
            self.card_world(placed, h, u, v)
        }).collect()
    }

    /// Where the scarf's two tails hang from: the knot, and a little inboard of it.
    fn tail_anchors(&self, placed: &[Placed]) -> [[f32; 3]; 2] {
        let c = pantin::CHEST as usize;
        let gw = self.girth(c);
        let k = self.knot * gw;
        [self.card_world(placed, c, k, WRAP_V), self.card_world(placed, c, k - 0.022 * k.signum(), WRAP_V)]
    }

    // roadmap: puppets stand upright on screen (session 2: a near elf at the
    // screen's edge leaned 30 deg: the camera looks down the slope, so true
    // verticals splay outward, the keystone). The land keeps its perspective;
    // a paper puppet is a stage flat. So a point's footprint (its x and depth
    // at the puppet's ground) projects as the land does, and its height is
    // added straight up the screen, at the scale height has at the puppet's
    // own feet. Depth offsets within a puppet are a few hundredths: the
    // feet's scale serves the whole elf.
    fn proj(&self, cam: &Camera, x: f32, y: f32, z: f32) -> Option<Vec2> {
        let foot = cam.project(x, self.lift, z)?;
        let base = cam.project(self.at.x, self.lift, self.at.y)?;
        let up = cam.project(self.at.x, y, self.at.y)?;
        // `thin` squeezes it toward the line through its feet: an elf turning in from nothing
        Some(Vec2::new(base.x + (foot.x - base.x) * self.thin, foot.y + (up.y - base.y)))
    }

    /// A point on a card (its own frame, as drawn) on the screen.
    fn card_screen(&self, placed: &[Placed], cam: &Camera, i: usize, q: Vec2) -> Option<Vec2> {
        let w = self.card_world(placed, i, q.x, q.y);
        self.proj(cam, w[0], w[1], w[2])
    }

    /// Just past the fingertips of a hand (true: the left), in the world: where a held thing sits.
    pub fn hand_world(&self, left: bool, past: f32) -> [f32; 3] {
        let placed = self.place();
        let i = if left { pantin::ARM_L } else { pantin::ARM_R } as usize;
        let len = self.rig.cards[i].len;
        self.card_world(&placed, i, 0.0, len + 0.06 + past / self.height())
    }

    // roadmap: snow on its cards (user, session 3: an "obvious puppet with
    // snow dots and transparent elsewhere"). Places spread over every card in
    // proportion to its area, each fixed in its card's own frame (across u,
    // along v from the brad, as the card's trapezoid: its width at the brad
    // tapering by its cut's top toward the far end, tucked back a little), so
    // they ride the cards as they swing. Then where those are now, in the
    // world.
    pub fn card_samples(&self, n: usize, rng: &mut crate::sim::Rng) -> Vec<(u8, f32, f32)> {
        let area = |c: &crate::pantin::CardSpec| 0.5 * c.width * (1.0 + c.cut.top) * (c.len + c.tuck);
        let total: f32 = self.rig.cards.iter().map(area).sum();
        let mut out = Vec::with_capacity(n);
        for (i, c) in self.rig.cards.iter().enumerate() {
            let k = ((n as f32 * area(c) / total).round() as usize).max(1);
            for _ in 0..k {
                let v = -c.tuck + (c.len + c.tuck) * rng.unit();
                let w = c.width * (1.0 + (c.cut.top - 1.0) * (v / c.len).clamp(0.0, 1.0));
                out.push((i as u8, 0.5 * w * rng.signed(), v));
            }
        }
        out
    }
    pub fn samples_world(&self, samples: &[(u8, f32, f32)]) -> Vec<[f32; 3]> {
        let placed = self.place();
        samples.iter().map(|&(i, u, v)| self.card_world(&placed, i as usize, u, v)).collect()
    }

    /// A point of the puppet's own (world) on the screen, as the puppet draws it.
    pub fn screen_of(&self, cam: &Camera, w: [f32; 3]) -> Option<Vec2> { self.proj(cam, w[0], w[1], w[2]) }

    /// A shoulder (true: the left) in the world: the arm card's brad.
    pub fn shoulder_world(&self, left: bool) -> [f32; 3] {
        let placed = self.place();
        let i = if left { pantin::ARM_L } else { pantin::ARM_R } as usize;
        self.card_world(&placed, i, 0.0, 0.0)
    }

    // roadmap: an arm on the screen, as it would hang swung `extra` radians
    // past where it is now: its shoulder (the brad) and a point `past` beyond
    // the fingertips (where a held thing sits), each through the card's own
    // frame, the turn's squash, and the puppet's projection. For aiming by
    // eye: the screen angle is atan2 of the two (never an infinity), and
    // whether more swing turns it clockwise or not is found by trying.
    /// (shoulder, hand) on screen, the arm swung `extra` more than it is.
    pub fn arm_screen(&self, cam: &Camera, left: bool, extra: f32, past: f32) -> Option<(Vec2, Vec2)> {
        let placed = self.place();
        let i = if left { pantin::ARM_L } else { pantin::ARM_R } as usize;
        let c = &self.rig.cards[i];
        let pl = placed[i];
        let rest = Vec2::new(c.hangs.sin(), -c.hangs.cos());
        let p = pl.brad.add(rest.scale(c.len + 0.06 + past / self.height()).scale(self.card_scale(i)).rot(pl.phi + extra));
        let g = match c.twist { TwistGroup::Hips => 0, TwistGroup::Chest => 1, TwistGroup::Head => 2 };
        let (sy, cy) = show_yaw(self.yaw + self.twist[g], self.side).sin_cos();
        let world = |q: Vec2| [self.at.x + q.x * cy, self.lift + q.y, self.at.y + 0.35 * q.x * sy];
        let (a, b) = (world(pl.brad), world(p));
        Some((self.proj(cam, a[0], a[1], a[2])?, self.proj(cam, b[0], b[1], b[2])?))
    }

    /// Where its mouth is, in the world (the face's own spot on the head card): where a horn's mouthpiece goes.
    pub fn mouth_world(&self) -> [f32; 3] {
        let placed = self.place();
        self.card_world(&placed, pantin::HEAD as usize, 0.0, crate::face::MOUTH_V)
    }

    /// Where its eyes are, in the world (others look here for eye contact).
    pub fn eyes(&self) -> [f32; 3] {
        let placed = self.place();
        self.card_world(&placed, pantin::HEAD as usize, 0.0, 0.175)
    }

    // roadmap: the face's frame. The mien comes from the feeling and fondness;
    // the gaze from the look-at point: the direction from the eyes to it,
    // resolved into the head card's own across (its x axis turned by the
    // shown yaw) and up, scaled so a target well off to one side swings the
    // pupils fully over. Looking at nothing means looking at us.
    fn step_face(&mut self, dt: f32) {
        let Some(target) = self.face.as_ref().and_then(|f| f.look_at) else {
            if let Some(f) = self.face.as_mut() { let m = mien(f.feeling, f.fond, f.near); f.state.step(m, None, dt); }
            return;
        };
        let e = self.eyes();
        let (sy, cy) = show_yaw(self.yaw + self.twist[2], self.side).sin_cos();
        let d = [target[0] - e[0], target[1] - e[1], target[2] - e[2]];
        let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-3);
        let across = (d[0] * cy + d[2] * sy) / len; // the head card's x axis in the world is (cos, 0, sin)
        let look = Vec2::new((1.6 * across).clamp(-1.0, 1.0), (1.6 * d[1] / len).clamp(-1.0, 1.0));
        if let Some(f) = self.face.as_mut() { let m = mien(f.feeling, f.fond, f.near); f.state.step(m, Some(look), dt); }
    }

    // roadmap: draw. Place the cards, then order them by layer (reversed when
    // the back is showing). Each card is a tapered, round-cornered strip in its
    // own frame (across u, along its axis v from -tuck to len), mapped into the
    // plane, then into the world: the plane's x is turned by the card's shown
    // yaw (its group's twist added to the puppet's yaw, then snapped clear of
    // edge-on), foreshortening it by |cos| and nudging depth by sin; y is lifted
    // by the ground under the puppet. The camera projects. Each card is an ink
    // rim then its face (front paint, or the raw card back), shaded a little
    // darker the further it is turned. Brass brads go on last, over each card's
    // own brad. A soft shadow sits on the ground first.
    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, cam: &Camera, aspect: f32) {
        let placed = self.place();
        let h = self.height();
        let to_screen = |p: Vec2, yaw: f32| -> Option<Vec2> {
            let (sy, cy) = yaw.sin_cos();
            self.proj(cam, self.at.x + p.x * cy, self.lift + p.y, self.at.y + 0.35 * p.x * sy)
        };
        // shadow
        let mut ring = Vec::with_capacity(20);
        for k in 0..20 {
            let a = 2.0 * PI * k as f32 / 20.0;
            if let Some(q) = cam.project(self.at.x + 0.20 * h * a.cos(), self.lift, self.at.y + 0.07 * h * a.sin()) { ring.push(q); }
        }
        let shadow = geo.vertices.len();
        fan(geo, aspect, &ring, [0.0, 0.0, 0.01, 0.35 * self.fade]);
        crate::draw::set_face(geo, shadow, crate::draw::face::NEVER, false); // a shadow isn't paper: it never shines
        if self.side == Side::Back { let s0 = geo.vertices.len(); self.draw_strings(geo, cam, aspect, &placed); crate::draw::set_face(geo, s0, crate::draw::face::NEVER, false); }
        if self.side == Side::Back { let t0 = geo.indices.len(); self.draw_tails(geo, cam, aspect); self.mark(Some(crate::fabric::Piece::Scarf), t0, geo); } // tied in front: from behind they hang under the body
        if self.side == Side::Front {
            if let Some(h) = &self.hair { self.draw_head_strokes(geo, cam, aspect, &placed, &h.behind(self.clock, self.wind)); }
        }
        // roadmap: draw order, magically rather than physically (user, session
        // 2: no rivet has to stay where it was pinned). The body's own cards
        // stack by layer (reversed from behind). Limbs are placed by which
        // side is turned away: facing us, both arms lie over the body; turned,
        // the far arm slips behind everything and the near one comes forward.
        // Legs always tuck under the hips, the near leg over the far one.
        let side_of = |i: usize| if self.rig.cards[i].pin.x < 0.0 { -1i8 } else { 1 };
        let key = |i: usize| -> i32 {
            let c = &self.rig.cards[i];
            let far = self.far_side != 0 && side_of(i) == self.far_side;
            match i as u8 {
                pantin::ARM_L | pantin::ARM_R => if far { -40 } else { 40 + c.layer as i32 },
                pantin::LEG_L | pantin::LEG_R => if far { -30 } else { -20 },
                _ => if self.side == Side::Back { -(c.layer as i32) } else { c.layer as i32 },
            }
        };
        let mut order: Vec<usize> = (0..self.rig.cards.len()).collect();
        order.sort_by_key(|&i| key(i));
        let (mut chest_done, mut head_done) = (false, false);
        // the look (session 3): each card's face is its own tilt, its swing and part of its turn,
        // so a swinging arm catches the light on its own; tagged as the next card begins
        let mut card_face: Option<(usize, u32)> = None;
        for &i in &order {
            if let Some((v0, f)) = card_face.take() { crate::draw::set_face(geo, v0, f, true); }
            if i == pantin::TIP as usize { continue; } // drawn as a noodle after the hat (below)
            let c = &self.rig.cards[i];
            let k = self.card_scale(i);
            let g = match c.twist { TwistGroup::Hips => 0, TwistGroup::Chest => 1, TwistGroup::Head => 2 };
            let yaw = show_yaw(self.yaw + self.twist[g], self.side);
            let shade = 0.72 + 0.28 * yaw.cos().abs();
            let pl = placed[i];
            // the head stays paper: a face painted on foil reads as a rash, not a look
            card_face = Some((geo.vertices.len(), if i == pantin::HEAD as usize { crate::draw::face::NEVER } else { crate::draw::face::tilt(pl.phi + 0.6 * yaw) }));
            let rest = Vec2::new(c.hangs.sin(), -c.hangs.cos());
            let card_pt = |u: f32, v: f32| pl.brad.add(Vec2::new(u, 0.0).add(rest.scale(v)).scale(k).rot(pl.phi));
            // from behind, the head shows its skin (user, session 2: a bald head
            // from behind is a head, not cardboard); the rest shows the raw back
            let face = if self.side == Side::Front { self.paint.front[i] }
                else if i == pantin::HEAD as usize { let k = self.paint.front[i]; [k[0] * 0.85, k[1] * 0.85, k[2] * 0.85] }
                else { self.paint.back };
            let round = if i == pantin::HEAD as usize { (c.cut.round - 0.6 * self.genome.get(EG::HeadSquare)).max(0.2) } else { c.cut.round };
            let lumps = self.lumps(i);
            let mid = Vec2::new(0.0, 0.5 * (c.len - c.tuck));
            let warp = |q: Vec2| {
                let d = q.sub(mid);
                let th = d.y.atan2(d.x);
                let k = 1.0 + lumps.iter().map(|&(n, amp, ph)| amp * (n * th + ph).sin()).sum::<f32>();
                mid.add(d.scale(k))
            };
            // cloth on both faces of every card (user, session 2); the head keeps its skin;
            // the hat is whatever hat it has on (perhaps someone else's), if any
            let hat_now = if i == pantin::HAT as usize { self.hat_now() } else { HatNow::Outfit };
            if let HatNow::Off | HatNow::Cap(_) = hat_now {
                if let Some(hair) = self.hat_hair() { self.draw_hat_hair(geo, aspect, i, k, round, &warp, &card_pt, &|q| to_screen(q, yaw), hair, shade); }
                if let HatNow::Cap(cl) = hat_now { self.draw_cap(geo, aspect, i, &card_pt, &|q| to_screen(q, yaw), cl, shade, yaw); }
                continue;
            }
            let cloth = match &hat_now { HatNow::On(c) => Some(*c), _ => self.outfit.as_ref().and_then(|o| o.cloth(i as u8)) };
            let face = cloth.map_or(face, |cl| cl.base);
            use crate::fabric::Piece;
            let (body_piece, band_piece) = match i as u8 {
                pantin::CHEST | pantin::ARM_L | pantin::ARM_R | pantin::HIPS => (Some(Piece::Coat), Some(Piece::CoatBand)),
                pantin::LEG_L | pantin::LEG_R => (Some(Piece::Legs), None),
                pantin::HAT => (Some(Piece::Hat), Some(Piece::HatBand)),
                _ => (None, None),
            };
            let t0 = geo.indices.len();
            for (grow, rgb) in [(0.012, self.paint.ink), (0.0, face)] {
                let gw = self.girth(i);
                let outline: Vec<Vec2> = cut_ring(c.width * gw, c.width * c.cut.top * gw, c.len, c.tuck, round, grow).into_iter().map(warp).collect();
                let pts: Vec<Vec2> = outline.iter().filter_map(|q| to_screen(card_pt(q.x, q.y), yaw)).collect();
                if pts.len() == outline.len() {
                    let col = if grow > 0.0 { [rgb[0], rgb[1], rgb[2], self.fade] } else { [rgb[0] * shade, rgb[1] * shade, rgb[2] * shade, self.fade] };
                    let f0 = geo.vertices.len();
                    fan(geo, aspect, &pts, col);
                    // the card's own coordinates on its face, so a leaf look stays on the paper as it moves
                    // (offset per card, and off zero, which means "none")
                    if grow == 0.0 && geo.vertices.len() == f0 + 1 + outline.len() {
                        let off = [1.37 + 3.1 * i as f32, 0.71 + 1.9 * i as f32];
                        let n = outline.len() as f32;
                        let mid = outline.iter().fold(Vec2::new(0.0, 0.0), |m, q| m.add(*q)).scale(1.0 / n);
                        geo.vertices[f0].uv = [mid.x + off[0], mid.y + off[1]];
                        for (k, q) in outline.iter().enumerate() { geo.vertices[f0 + 1 + k].uv = [q.x + off[0], q.y + off[1]]; }
                    }
                    // the weave: each pass over the same outline, uv in the card's own frame
                    if grow == 0.0 {
                        if let Some(cl) = cloth {
                            for l in &cl.passes() {
                                let uvs: Vec<[f32; 2]> = outline.iter().map(|q| Cloth::uv(l, *q)).collect();
                                let (g, a) = l.inks(|c| c.map(|x| x * shade), self.fade);
                                fan_uv_g(geo, aspect, &pts, &uvs, g, a, l.code);
                            }
                        }
                    }
                }
            }
            self.mark(body_piece, t0, geo);
            let t0 = geo.indices.len();
            self.draw_trim(geo, aspect, i, round, &warp, &|q: Vec2| to_screen(card_pt(q.x, q.y), yaw), shade);
            self.mark(band_piece, t0, geo);
            let side_emblem = if self.side == Side::Back { self.emblem.back } else { self.emblem.front };
            if let (true, Some(e)) = (i == pantin::CHEST as usize, side_emblem) {
                // in its place: long hair may hide the back's (user: "its fine if the hair hides the jersey"); the
                // scarf's tails and the arms, drawn later, may cross the front's
                self.draw_jersey(geo, aspect, i, e, &warp, &|q: Vec2| to_screen(card_pt(q.x, q.y), yaw), shade);
            }
            if i == pantin::HAT as usize { let t0 = geo.indices.len(); self.draw_hat_tip(geo, cam, aspect, shade, &placed); self.mark(Some(Piece::Hat), t0, geo); }
            if i == pantin::ARM_L as usize || i == pantin::ARM_R as usize {
                let t0 = geo.indices.len();
                self.draw_hand(geo, aspect, i, &|q: Vec2| to_screen(card_pt(q.x, q.y), yaw), shade);
                let mittened = self.worn.get(if i == pantin::ARM_L as usize { Place::HandL } else { Place::HandR }).is_some();
                self.mark(mittened.then_some(Piece::Mittens), t0, geo);
            }
            if i == pantin::HEAD as usize && self.side == Side::Front {
                if let Some(f) = &self.face {
                    for st in paint(&f.genes, &f.state, &f.inks) {
                        let pts: Vec<Vec2> = st.ring.iter().filter_map(|q| to_screen(card_pt(q.x, q.y), yaw)).collect();
                        if pts.len() != st.ring.len() { continue; }
                        let col = [st.rgb[0] * shade, st.rgb[1] * shade, st.rgb[2] * shade, st.alpha * self.fade];
                        if st.strip { band(geo, aspect, &pts, col) } else { fan(geo, aspect, &pts, col) }
                    }
                }
                if let Some(h) = &self.hair { self.draw_head_strokes(geo, cam, aspect, &placed, &h.front_view(self.clock, self.wind)); }
            }
            if c.parent.is_some() {
                let mut disc = Vec::with_capacity(10);
                let r = BRAD_R * h;
                for kk in 0..10 {
                    let a = 2.0 * PI * kk as f32 / 10.0;
                    if let Some(q) = to_screen(pl.brad.add(Vec2::new(r * a.cos(), r * a.sin())), yaw) { disc.push(q); }
                }
                let b = if self.side == Side::Front { self.paint.brass } else { [self.paint.brass[0] * 0.6, self.paint.brass[1] * 0.6, self.paint.brass[2] * 0.6] };
                fan(geo, aspect, &disc, [b[0], b[1], b[2], self.fade]);
            }
            // the scarf goes on once the neck is complete: over the chest's top and the chin's tuck
            chest_done |= i == pantin::CHEST as usize;
            head_done |= i == pantin::HEAD as usize;
            if (i == pantin::CHEST as usize || i == pantin::HEAD as usize) && chest_done && head_done {
                let t0 = geo.indices.len();
                if self.side == Side::Front { self.draw_tails(geo, cam, aspect); }
                self.draw_wrap(geo, cam, aspect, &placed);
                self.mark(Some(Piece::Scarf), t0, geo);
            }
        }
        if let Some((v0, f)) = card_face.take() { crate::draw::set_face(geo, v0, f, true); }
        // seen from behind, hair hangs over everything: the back of the chest
        // (drawn after the head when the order reverses) must not cover it
        if self.side == Side::Back {
            if let Some(h) = &self.hair { self.draw_head_strokes(geo, cam, aspect, &placed, &h.back_view(self.clock, self.wind)); }
        }

        if self.side == Side::Front { let s0 = geo.vertices.len(); self.draw_strings(geo, cam, aspect, &placed); crate::draw::set_face(geo, s0, crate::draw::face::NEVER, false); }
    }

    // roadmap: a trim band at one end of a card (cuffs and the coat's hem at
    // the far end, the hat's brim at the brad end): a strip the card's width
    // (a hair inside its edge), `depth` deep, warped by the same scissor lumps
    // as the card so it stays on it. Geometric motifs are shader patterns on
    // the strip (uv: along it in repeats of about 1.6 depths, across it 0..1);
    // holly and ivy are small cut shapes placed along it.
    fn draw_trim(&self, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, i: usize, _round: f32,
                 warp: &dyn Fn(Vec2) -> Vec2, to: &dyn Fn(Vec2) -> Option<Vec2>, shade: f32) {
        let Some(o) = &self.outfit else { return };
        let (Some(far), Some(t)) = (o.trimmed_end(i as u8), o.trim_of(i as u8)) else { return };
        let c = &self.rig.cards[i];
        let (v0, v1) = if far { (c.len - t.depth - 0.004, c.len - 0.004) } else { (-c.tuck + 0.004, -c.tuck + 0.004 + t.depth) };
        let gw = self.girth(i);
        let width_at = |v: f32| { let f = (v + c.tuck) / (c.len + c.tuck); gw * c.width * (1.0 + (c.cut.top - 1.0) * f) * 0.5 * 0.94 };
        let n = 12;
        let along = |j: usize, v: f32| { let w = width_at(v); Vec2::new(-w + 2.0 * w * j as f32 / n as f32, v) };
        // the band: quads between its two edges
        let mut card_pts = Vec::new();
        for j in 0..=n { card_pts.push(along(j, v1)); }
        for j in (0..=n).rev() { card_pts.push(along(j, v0)); }
        let warped: Vec<Vec2> = card_pts.iter().map(|q| warp(*q)).collect();
        let pts: Vec<Vec2> = warped.iter().filter_map(|q| to(*q)).collect();
        if pts.len() != warped.len() { return; }
        let g = [t.ground[0] * shade, t.ground[1] * shade, t.ground[2] * shade, self.fade];
        band(geo, aspect, &pts, g);
        let rep = 1.6 * t.depth;
        match t.motif {
            Motif::Zigzag | Motif::Diamonds => {
                let id = if t.motif == Motif::Zigzag { crate::draw::pattern::ZIGZAG } else { crate::draw::pattern::DIAMONDS };
                let code = crate::draw::pattern::code(id, 0.45, 0);
                let uvs: Vec<[f32; 2]> = card_pts.iter().map(|q| [q.x / rep, (q.y - v0) / (v1 - v0)]).collect();
                let ink = [t.ink[0] * shade, t.ink[1] * shade, t.ink[2] * shade, self.fade];
                band_uv(geo, aspect, &pts, &uvs, ink, code);
            }
            Motif::Holly | Motif::Ivy => {
                let w = width_at(0.5 * (v0 + v1));
                let count = ((2.0 * w) / rep).floor().max(1.0) as i32;
                for m in 0..count {
                    let cx = -w + rep * (m as f32 + 0.5) + (2.0 * w - rep * count as f32) * 0.5;
                    for (shape, rgb) in motif_shapes(t.motif, t.ink) {
                        let ring: Vec<Vec2> = shape.iter().filter_map(|p| {
                            let q = Vec2::new(cx + p.x * rep, v0 + p.y * (v1 - v0));
                            to(warp(q))
                        }).collect();
                        if ring.len() == shape.len() { fan(geo, aspect, &ring, [rgb[0] * shade, rgb[1] * shade, rgb[2] * shade, self.fade]); }
                    }
                }
            }
        }
    }

    // roadmap: the jersey: the side we see's one emblem, centred and big in a
    // box low across the chest card, at mitten height just above the waist
    // and the hem's band (user: below where most hair hangs), as wide as the
    // card is there, in the ink that reads on the coat, outlined in the
    // other. The chest card hangs up from the waist, so its length runs up
    // the screen; seen from behind it's turned, so the back's emblem is
    // mirrored across it to read the right way round. Warped with the card's
    // own scissor lumps, so it sits on it.
    #[allow(clippy::too_many_arguments)]
    fn draw_jersey(&self, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, i: usize, e: crate::emblem::Emblem, warp: &dyn Fn(Vec2) -> Vec2,
                   to: &dyn Fn(Vec2) -> Option<Vec2>, shade: f32) {
        let Some(o) = &self.outfit else { return };
        let c = &self.rig.cards[i];
        let gw = self.girth(i);
        let cy = 0.34 * c.len; // low on the card, at mitten height, but clear of the hips card (drawn over the chest's foot from behind)
        let f = (cy + c.tuck) / (c.len + c.tuck);
        let w = gw * c.width * (1.0 + (c.cut.top - 1.0) * f) * 0.5; // the gap between the arms, which hang over the back
        let tall = 0.40 * c.len; // the box's height: the emblems' own size is a share of it
        let (ink, rim) = crate::emblem::inks_on(o.coat.base); // the letter's ink, and the other one for its outline
        let col = [ink[0] * shade, ink[1] * shade, ink[2] * shade, self.fade];
        let rim = [rim[0] * shade, rim[1] * shade, rim[2] * shade, self.fade];
        let turned = if self.side == Side::Back { -1.0 } else { 1.0 };
        for (at, size) in crate::emblem::layout(1, w / tall) {
            // unit point -> card: x mirrored from behind (the card is seen turned), y along the card (it hangs upward)
            let card = |q: Vec2| Vec2::new(turned * (at.x + q.x * size) * tall, cy + (at.y + q.y * size) * tall);
            let nudge = 0.7 / 7.0; // the outline: the emblem drawn four times, nudged most of a pixel each way, under it
            for d in [Vec2::new(nudge, 0.0), Vec2::new(-nudge, 0.0), Vec2::new(0.0, nudge), Vec2::new(0.0, -nudge)] {
                e.draw(geo, aspect, &|q| to(warp(card(q.add(d)))), rim);
            }
            e.draw(geo, aspect, &|q| to(warp(card(q))), col);
        }
    }

    // roadmap: a hand at an arm's end, in the arm card's frame: a palm (an
    // oval just past the cuff) and a thumb on the inner side (toward the
    // body), each an ink rim then a fill. In a mitten: bigger, in the mitten's
    // cloth (its weave too). Bare: smaller, in the face's skin.
    fn draw_hand(&self, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, i: usize, to: &dyn Fn(Vec2) -> Option<Vec2>, shade: f32) {
        let c = &self.rig.cards[i];
        let left = i == pantin::ARM_L as usize;
        let inner = if left { 1.0 } else { -1.0 }; // the left arm (x < 0) has the body on its +u side
        let mitten = self.worn.get(if left { Place::HandL } else { Place::HandR });
        let gw = self.girth(i).sqrt();
        let (rx, ry, grow) = if mitten.is_some() { (0.047 * gw, 0.058, 1.0) } else { (0.036 * gw, 0.042, 0.8) };
        let cy = c.len + 0.35 * ry;
        let skin = self.paint.front[pantin::HEAD as usize];
        let (fill, cloth) = match mitten { Some(g) => (g.cloth.base, Some(&g.cloth)), None => (skin, None) };
        let oval = |cx: f32, cy: f32, rx: f32, ry: f32, tilt: f32| -> Vec<Vec2> {
            (0..16).map(|k| { let a = k as f32 / 16.0 * 2.0 * PI; Vec2::new(cx, cy).add(Vec2::new(rx * a.cos(), ry * a.sin()).rot(tilt)) }).collect()
        };
        let thumb = (inner * rx * 0.85, cy - ry * 0.35, rx * 0.42, ry * 0.5 * grow, inner * 0.5);
        // a bauble in this hand: just past the fingertips, drawn first so the hand holds it
        if let Some((rgb, in_left)) = self.held {
            if in_left == left {
                let r = crate::pine::BAUBLE_R / self.height();
                for (rr, col) in [(r * 1.3, self.paint.ink), (r, rgb)] {
                    let ring = oval(0.0, cy + ry + r * 0.6, rr, rr, 0.0);
                    let pts: Vec<Vec2> = ring.iter().filter_map(|q| to(*q)).collect();
                    if pts.len() == ring.len() { fan(geo, aspect, &pts, [col[0], col[1], col[2], self.fade]); }
                }
            }
        }
        for (ox, oy, ax, ay, tilt) in [thumb, (0.0, cy, rx, ry, 0.0)] {
            for (g, rgb) in [(0.010, self.paint.ink), (0.0, fill)] {
                let ring = oval(ox, oy, ax + g, ay + g, tilt);
                let pts: Vec<Vec2> = ring.iter().filter_map(|q| to(*q)).collect();
                if pts.len() != ring.len() { continue; }
                let sh = if g > 0.0 { 1.0 } else { shade };
                fan(geo, aspect, &pts, [rgb[0] * sh, rgb[1] * sh, rgb[2] * sh, self.fade]);
                if let (0.0, Some(cl)) = (g, cloth) {
                    for l in &cl.passes() {
                        let uvs: Vec<[f32; 2]> = ring.iter().map(|q| Cloth::uv(l, *q)).collect();
                        let (g, a) = l.inks(|c| c.map(|x| x * shade), self.fade);
                        fan_uv_g(geo, aspect, &pts, &uvs, g, a, l.code);
                    }
                }
            }
        }
    }

    // roadmap: the scarf round the neck: a soft-cornered band across the
    // chest's top, a little wider than the chest there, rim then cloth (its
    // weave turned to run along the band), and on the front a knot where the
    // tails hang from. Drawn in the chest card's frame, so it turns with it.
    fn draw_wrap(&self, geo: &mut VertexBuffers<GpuVertex, u32>, cam: &Camera, aspect: f32, placed: &[Placed]) {
        let Some(g) = self.worn.get(Place::Neck) else { return };
        let ci = pantin::CHEST as usize;
        let c = &self.rig.cards[ci];
        let gw = self.girth(ci);
        let f = (WRAP_V + c.tuck) / (c.len + c.tuck);
        let hw = gw * c.width * (1.0 + (c.cut.top - 1.0) * f) * 0.5 * 1.07;
        let hh = 0.030;
        let yaw = show_yaw(self.yaw + self.twist[1], self.side);
        let shade = 0.72 + 0.28 * yaw.cos().abs();
        let soft = |cx: f32, cy: f32, ax: f32, ay: f32, p: f32| -> Vec<Vec2> {
            (0..28).map(|k| { let a = k as f32 / 28.0 * 2.0 * PI; let (s, co) = a.sin_cos();
                Vec2::new(cx + ax * co.signum() * co.abs().powf(p), cy + ay * s.signum() * s.abs().powf(p)) }).collect()
        };
        let mut parts = vec![(0.0, WRAP_V, hw, hh, 0.35)];
        if self.side == Side::Front { parts.push((self.knot * gw, WRAP_V - 0.004, 0.026, 0.026, 0.8)); }
        for (cx, cy, ax, ay, p) in parts {
            for (grow, rgb) in [(0.010, self.paint.ink), (0.0, g.cloth.base)] {
                let out = soft(cx, cy, ax + grow, ay + grow, p);
                let pts: Vec<Vec2> = out.iter().filter_map(|q| self.card_screen(placed, cam, ci, *q)).collect();
                if pts.len() != out.len() { continue; }
                let sh = if grow > 0.0 { 1.0 } else { shade };
                fan(geo, aspect, &pts, [rgb[0] * sh, rgb[1] * sh, rgb[2] * sh, self.fade]);
                if grow == 0.0 {
                    for l in &g.cloth.passes() {
                        let uvs: Vec<[f32; 2]> = out.iter().map(|q| Cloth::uv(l, Vec2::new(q.y, q.x))).collect(); // the weave runs along the band
                        let (gr, a) = l.inks(|c| c.map(|x| x * shade), self.fade);
                        fan_uv_g(geo, aspect, &pts, &uvs, gr, a, l.code);
                    }
                }
            }
        }
    }

    // roadmap: the scarf's tails: each chain of world points projected, then
    // widened on screen to the scarf's width there (narrowing a touch to the
    // end), as a strip: a rim pass, a cloth pass, its weave laid along the
    // tail (u across, v down it in height units, so stripes cross it).
    // roadmap: the hat tip: its chain projected and widened to a strip that
    // tapers from the hat's top to a point, rim then the hat's cloth (weave
    // and all, laid along it), then a pompom at the end: cream, or the
    // trim's ground colour.
    /// The hat it has on: the head spot's (if it has a head spot), else the outfit's.
    fn hat_now(&self) -> HatNow<'_> {
        match self.worn.spots.iter().find(|s| s.place == Place::Head) {
            Some(s) => match &s.item { Some(g) if g.kind == crate::wear::Kind::Cap => HatNow::Cap(&g.cloth), Some(g) => HatNow::On(&g.cloth), None => HatNow::Off },
            None => HatNow::Outfit,
        }
    }

    // roadmap: under the hat (user, session 3: "hair in roughly the same shape
    // as the hat... bald elves usually stay bald tho half should have hair
    // under the hat"). An elf with hair has its hair in the hat's shape (worn
    // a long time); a bald one, by the luck of its seed, half the time has
    // been hiding some all along.
    fn hat_hair(&self) -> Option<[f32; 3]> {
        let h = self.hair.as_ref()?;
        if let Some(hair) = self.under_hat { return hair.then_some(h.color); } // the designer chose (user: a hat thing, for the reveal)
        if h.back != Back::Bald { return Some(h.color); }
        ((self.cut_seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 40) & 1 == 0).then_some(h.color)
    }

    // roadmap: the hat-shaped hair: the hat card's own cut, shorter (a squashed
    // cone, no floppy tip), rim then the hair's colour, with a few darker
    // strands from the brim up toward the point.
    #[allow(clippy::too_many_arguments)]
    fn draw_hat_hair(&self, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, i: usize, _k: f32, round: f32, warp: &dyn Fn(Vec2) -> Vec2,
                     card_pt: &dyn Fn(f32, f32) -> Vec2, to_screen: &dyn Fn(Vec2) -> Option<Vec2>, hair: [f32; 3], shade: f32) {
        let c = &self.rig.cards[i];
        let gw = self.girth(i);
        let len = 0.88 * c.len;
        let at = |q: Vec2| { let w = warp(q); to_screen(card_pt(w.x, w.y)) };
        for (grow, rgb) in [(0.012, self.paint.ink), (0.0, hair)] {
            let outline = cut_ring(c.width * gw * 0.95, c.width * c.cut.top * gw * 1.15, len, c.tuck, round.max(0.35), grow);
            let pts: Vec<Vec2> = outline.iter().filter_map(|q| at(*q)).collect();
            if pts.len() != outline.len() { continue; }
            let sh = if grow > 0.0 { 1.0 } else { shade };
            fan(geo, aspect, &pts, [rgb[0] * sh, rgb[1] * sh, rgb[2] * sh, self.fade]);
        }
        let dark = [hair[0] * 0.6 * shade, hair[1] * 0.6 * shade, hair[2] * 0.6 * shade, self.fade];
        for f in [-0.3f32, 0.0, 0.3] {
            let a = Vec2::new(f * c.width * gw * 0.8, 0.02);
            let b = Vec2::new(f * c.width * gw * 0.25, 0.8 * len);
            let (Some(p), Some(q)) = (at(a), at(b)) else { continue };
            let d = q.sub(p);
            if d.len() < 1e-6 { continue; }
            let n = d.perp().norm().scale(0.03 * d.len()); // a strand ~6% as wide as it is long
            fan(geo, aspect, &[p.add(n), q.add(n.scale(0.3)), q.sub(n.scale(0.3)), p.sub(n)], dark);
        }
    }

    // roadmap: a baseball cap (from a gift box; user: elf sim hell): a short
    // rounded crown on the hat card's base, in its cloth, a button on top, and
    // the bill: a flat lozenge along the brim, slid toward the way it faces
    // (more as it turns side-on). The hat-shaped hair pokes up through behind.
    #[allow(clippy::too_many_arguments)]
    fn draw_cap(&self, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, i: usize, card_pt: &dyn Fn(f32, f32) -> Vec2,
                to_screen: &dyn Fn(Vec2) -> Option<Vec2>, cloth: &Cloth, shade: f32, yaw: f32) {
        let c = &self.rig.cards[i];
        let w = c.width * self.girth(i);
        let at = |q: Vec2| to_screen(card_pt(q.x, q.y));
        let turn = yaw.sin();
        let bill_x = 0.45 * w * turn.signum() * turn.abs().sqrt();
        let parts: [(Vec2, f32, f32, f32); 2] = [(Vec2::new(bill_x, 0.01), 0.62 * w, 0.028, 1.0), (Vec2::new(0.0, 0.045), 0.52 * w, 0.075, 0.0)];
        for (centre, rx, ry, flat) in parts {
            for (grow, rgb) in [(0.012, self.paint.ink), (0.0, cloth.base)] {
                let ring: Vec<Vec2> = (0..20).map(|j| {
                    let a = j as f32 / 20.0 * 2.0 * PI;
                    let y = if flat > 0.5 { a.sin() } else { a.sin().max(-0.15) }; // the crown is a dome on a flat base
                    centre.add(Vec2::new((rx + grow) * a.cos(), (ry + grow) * y))
                }).collect();
                let pts: Vec<Vec2> = ring.iter().filter_map(|q| at(*q)).collect();
                if pts.len() != ring.len() { continue; }
                let sh = if grow > 0.0 { 1.0 } else { shade * if flat > 0.5 { 0.85 } else { 1.0 } };
                fan(geo, aspect, &pts, [rgb[0] * sh, rgb[1] * sh, rgb[2] * sh, self.fade]);
                if grow == 0.0 {
                    for l in &cloth.passes() {
                        let uvs: Vec<[f32; 2]> = ring.iter().map(|q| Cloth::uv(l, *q)).collect();
                        let (g, a) = l.inks(|c| c.map(|x| x * sh), self.fade);
                        fan_uv_g(geo, aspect, &pts, &uvs, g, a, l.code);
                    }
                }
            }
        }
        if let Some(b) = at(Vec2::new(0.0, 0.122)) {
            if let (Some(b2), Some(b3)) = (at(Vec2::new(0.014, 0.122)), at(Vec2::new(0.0, 0.136))) {
                let (rx, ry) = (b2.sub(b).len(), b3.sub(b).len());
                let ring: Vec<Vec2> = (0..10).map(|j| { let a = j as f32 / 10.0 * 2.0 * PI; b.add(Vec2::new(rx * a.cos(), ry * a.sin())) }).collect();
                fan(geo, aspect, &ring, [cloth.base[0] * 0.7, cloth.base[1] * 0.7, cloth.base[2] * 0.7, self.fade]);
            }
        }
    }

    fn draw_hat_tip(&self, geo: &mut VertexBuffers<GpuVertex, u32>, cam: &Camera, aspect: f32, shade: f32, placed: &[Placed]) {
        let nodes = &self.hat_tip.nodes;
        if nodes.len() < 2 { return; }
        let pts: Vec<Vec2> = nodes.iter().filter_map(|p| self.proj(cam, p[0], p[1], p[2])).collect();
        if pts.len() != nodes.len() { return; }
        let n = pts.len();
        let k = self.card_scale(pantin::HAT as usize);
        let base = self.paint.front[pantin::HAT as usize];
        let cloth = match self.hat_now() { HatNow::On(c) => Some(c.clone()), _ => self.outfit.as_ref().map(|o| o.hat.clone()) };
        let fill = cloth.as_ref().map_or(base, |c| c.base);
        // the root edge is the hat card's own top edge at TIP_FROM (its corners on
        // screen: turned, squeezed by the shown yaw); the strip eases from that
        // edge into its own across over the first segments, and keeps the
        // card's squeeze all the way up (session 3: tips came adrift on
        // angled elves: the root was laid square to the tip's first segment,
        // at the unsqueezed width)
        let hat = pantin::HAT as usize;
        let corners = (self.card_screen(placed, cam, hat, Vec2::new(-0.5 * TIP_WIDTH, TIP_FROM)), self.card_screen(placed, cam, hat, Vec2::new(0.5 * TIP_WIDTH, TIP_FROM)));
        let root_half0 = 0.5 * TIP_WIDTH * k * cam.scale_at(nodes[0][2]);
        for (grow, rgb) in [(0.010, self.paint.ink), (0.0, fill)] {
            let mut left = Vec::with_capacity(n);
            let mut right = Vec::with_capacity(n);
            let mut frame = Vec::with_capacity(2 * n);
            let d0 = pts[1.min(n - 1)].sub(pts[0]).norm();
            let (edge, squeeze) = match corners {
                (Some(l), Some(r)) => {
                    let mut e = l.sub(r).scale(0.5);
                    if e.x * d0.perp().x + e.y * d0.perp().y < 0.0 { e = e.scale(-1.0); }
                    let sq = (e.len() / root_half0.max(1e-6)).clamp(0.2, 1.0);
                    (Some(e.norm()), sq)
                }
                _ => (None, 1.0),
            };
            for j in 0..n {
                let dir = pts[(j + 1).min(n - 1)].sub(pts[j.saturating_sub(1)]).norm();
                let f = j as f32 / (n - 1) as f32;
                let half = (0.5 * TIP_WIDTH * (1.0 - f).powf(0.8) * k * squeeze + grow * k) * cam.scale_at(nodes[j][2]);
                let own = dir.perp();
                let w = (1.0 - j as f32 / 2.5).max(0.0);
                let across = match edge { Some(e) => own.scale(1.0 - w).add(e.scale(w)).norm(), None => own };
                let nrm = across.scale(half);
                left.push(pts[j].add(nrm));
                right.push(pts[j].sub(nrm));
                frame.push(Vec2::new(-0.5 * TIP_WIDTH, TIP_FROM + f * TIP_LEN));
            }
            let ring: Vec<Vec2> = left.iter().copied().chain(right.iter().rev().copied()).collect();
            let uvf: Vec<Vec2> = frame.iter().copied().chain(frame.iter().rev().map(|q| Vec2::new(-q.x, q.y))).collect();
            band(geo, aspect, &ring, [rgb[0] * if grow > 0.0 { 1.0 } else { shade }, rgb[1] * if grow > 0.0 { 1.0 } else { shade }, rgb[2] * if grow > 0.0 { 1.0 } else { shade }, self.fade]);
            if let (0.0, Some(cl)) = (grow, cloth.as_ref()) {
                for l in &cl.passes() {
                    let uvs: Vec<[f32; 2]> = uvf.iter().map(|q| Cloth::uv(l, *q)).collect();
                    let (g, a) = l.inks(|c| c.map(|x| x * shade), self.fade);
                    band_uv_g(geo, aspect, &ring, &uvs, g, a, l.code);
                }
            }
        }
        // the pompom
        let end = pts[n - 1];
        let r = 0.028 * k * cam.scale_at(nodes[n - 1][2]);
        let puff = self.outfit.as_ref().and_then(|o| o.hat_trim.as_ref().map(|t| t.ground)).unwrap_or(crate::fabric::CREAM);
        for (rr, col) in [(r + 0.008 * k * cam.scale_at(nodes[n - 1][2]), self.paint.ink), (r, puff)] {
            let ring: Vec<Vec2> = (0..12).map(|j| { let a = j as f32 / 12.0 * 2.0 * PI; end.add(Vec2::new(rr * a.cos(), rr * a.sin())) }).collect();
            fan(geo, aspect, &ring, [col[0] * shade, col[1] * shade, col[2] * shade, self.fade]);
        }
    }

    fn draw_tails(&self, geo: &mut VertexBuffers<GpuVertex, u32>, cam: &Camera, aspect: f32) {
        const TAIL_W: f32 = 0.052;
        let Some(g) = self.worn.get(Place::Neck) else { return };
        let h = self.height();
        for t in (0..2).rev() {
            let nodes = &self.tails.nodes[t];
            if nodes.len() < 2 { continue; }
            let pts: Vec<Vec2> = nodes.iter().filter_map(|p| self.proj(cam, p[0], p[1], p[2])).collect();
            if pts.len() != nodes.len() { continue; }
            let n = pts.len();
            for (grow, rgb) in [(0.010, self.paint.ink), (0.0, g.cloth.base)] {
                let mut left = Vec::with_capacity(n);
                let mut right = Vec::with_capacity(n);
                let mut uv_l = Vec::with_capacity(n);
                let mut uv_r = Vec::with_capacity(n);
                let mut along = 0.0;
                for k in 0..n {
                    let dir = pts[(k + 1).min(n - 1)].sub(pts[k.saturating_sub(1)]).norm();
                    let half = 0.5 * (TAIL_W * h * (1.0 - 0.15 * k as f32 / n as f32) + 2.0 * grow) * cam.scale_at(nodes[k][2]);
                    let nrm = dir.perp().scale(half);
                    left.push(pts[k].add(nrm));
                    right.push(pts[k].sub(nrm));
                    if k > 0 { let d = [nodes[k][0] - nodes[k - 1][0], nodes[k][1] - nodes[k - 1][1], nodes[k][2] - nodes[k - 1][2]];
                               along += (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() / h; }
                    uv_l.push(Vec2::new(-0.5 * TAIL_W, along));
                    uv_r.push(Vec2::new(0.5 * TAIL_W, along));
                }
                let ring: Vec<Vec2> = left.iter().copied().chain(right.iter().rev().copied()).collect();
                let frame: Vec<Vec2> = uv_l.iter().copied().chain(uv_r.iter().rev().copied()).collect();
                band(geo, aspect, &ring, [rgb[0] * 0.92, rgb[1] * 0.92, rgb[2] * 0.92, self.fade]);
                if grow == 0.0 {
                    for l in &g.cloth.passes() {
                        let uvs: Vec<[f32; 2]> = frame.iter().map(|q| Cloth::uv(l, *q)).collect();
                        let (gr, a) = l.inks(|c| c.map(|x| x * 0.92), self.fade);
                        band_uv_g(geo, aspect, &ring, &uvs, gr, a, l.code);
                    }
                }
            }
        }
    }

    /// Paint strokes given in the head card's frame (hair), mapped as the head
    /// card is: its brad, swing, scale and shown yaw; shaded by the turn.
    fn draw_head_strokes(&self, geo: &mut VertexBuffers<GpuVertex, u32>, cam: &Camera, aspect: f32, placed: &[Placed], strokes: &[Stroke]) {
        let i = pantin::HEAD as usize;
        let c = &self.rig.cards[i];
        let pl = placed[i];
        let k = self.card_scale(i);
        let rest = Vec2::new(c.hangs.sin(), -c.hangs.cos());
        let yaw = show_yaw(self.yaw + self.twist[2], self.side);
        let (sy, cy) = yaw.sin_cos();
        let shade = 0.72 + 0.28 * cy.abs();
        for st in strokes {
            let pts: Vec<Vec2> = st.ring.iter().filter_map(|q| {
                let p = pl.brad.add(Vec2::new(q.x, 0.0).add(rest.scale(q.y)).scale(k).rot(pl.phi));
                self.proj(cam, self.at.x + p.x * cy, self.lift + p.y, self.at.y + 0.35 * p.x * sy)
            }).collect();
            if pts.len() != st.ring.len() { continue; }
            let col = [st.rgb[0] * shade, st.rgb[1] * shade, st.rgb[2] * shade, st.alpha * self.fade];
            if st.strip { band(geo, aspect, &pts, col) } else { fan(geo, aspect, &pts, col) }
        }
    }

    // roadmap: marionette strings. From each attach point (a card point, mapped
    // like the card itself), a straight thread rises toward a control bar far
    // above the puppet: the bar's points sit over the puppet's middle, spread a
    // little wider than the attach points, nudged downwind. The thread is a
    // hairline in screen terms (it doesn't thicken with zoom: string is string),
    // faint, and fades to nothing within STRING_FADE world units, so the
    // puppeteer is never seen. Drawn over the cards when we see their fronts
    // (the strings are tied on the front), under them when we see their backs.
    fn draw_strings(&self, geo: &mut VertexBuffers<GpuVertex, u32>, cam: &Camera, aspect: f32, placed: &[Placed]) {
        const STRING_FADE: f32 = 1.6;
        if self.strings <= 0.0 { return; }
        let h = self.height();
        let yaw = show_yaw(self.yaw + self.twist[2], self.side);
        let (sy, cy) = yaw.sin_cos();
        let world = |p: Vec2| (self.at.x + p.x * cy, self.lift + p.y, self.at.y + 0.35 * p.x * sy);
        for &(card, at) in self.rig.strings {
            let i = card as usize;
            let c = &self.rig.cards[i];
            let pl = placed[i];
            let rest = Vec2::new(c.hangs.sin(), -c.hangs.cos());
            let k = self.card_scale(i);
            let p = pl.brad.add(Vec2::new(at.x * self.girth(i), 0.0).add(rest.scale(at.y)).scale(k).rot(pl.phi));
            let (x0, y0, z0) = world(p);
            let top = Vec2::new(1.3 * p.x + 0.25 * self.wind, p.y + STRING_FADE * h);
            let (x1, y1, z1) = world(top);
            let pts: Vec<Vec2> = (0..=10).filter_map(|j| {
                let t = j as f32 / 10.0;
                self.proj(cam, x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, z0 + (z1 - z0) * t)
            }).collect();
            if pts.len() < 2 { continue; }
            // faint, with the aurora's shimmer (user, session 3): see crate::strings
            let seed = (self.cut_seed % 1000) as f32 * 0.37 + card as f32 * 1.3;
            crate::strings::ribbon(geo, aspect, &pts, crate::strings::ALPHA * self.strings * self.fade, self.clock, seed);
        }
    }
}

// roadmap: a card's outline in its own frame: a strip from v = -tuck (width w0)
// to v = len (width w1), each of its four corners rounded by `round` of the
// smaller half-width, grown outward by `grow` (for the ink rim). Convex, so a
// fan from its middle fills it. A pointed top (w1 = 0) becomes a cone with a
// rounded tip.
/// What's on its head: its outfit's hat (no head spot: lineups, the bench), a worn hat (perhaps not its own), or nothing.
enum HatNow<'a> { Outfit, On(&'a Cloth), Cap(&'a Cloth), Off }

fn cut_ring(w0: f32, w1: f32, len: f32, tuck: f32, round: f32, grow: f32) -> Vec<Vec2> {
    const STEPS: usize = 5;
    let (a, b) = (0.5 * w0 + grow, (0.5 * w1).max(0.004) + grow);
    let (v0, v1) = (-tuck - grow, len + grow);
    let r = (round * a.min(b)).max(0.0);
    let mut out = Vec::with_capacity(4 * (STEPS + 1));
    // corners: (centre u, centre v, start angle), counter-clockwise from the near right
    let corners = [(a - r, v0 + r, -0.5 * PI), (b - r, v1 - r, 0.0), (-(b - r), v1 - r, 0.5 * PI), (-(a - r), v0 + r, PI)];
    for (cu, cv, a0) in corners {
        for k in 0..=STEPS {
            let t = a0 + 0.5 * PI * k as f32 / STEPS as f32;
            out.push(Vec2::new(cu + r * t.cos(), cv + r * t.sin()));
        }
    }
    out
}

/// A band whose ring runs out along one edge and back along the other: quads
/// between the matching points of the two halves.
pub(crate) fn band(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ring: &[Vec2], color: [f32; 4]) {
    let n = ring.len() / 2;
    if n < 2 { return; }
    let base = geo.vertices.len() as u32;
    for p in ring { geo.vertices.push(GpuVertex::flat([p.x / aspect, p.y], color)); }
    let m = ring.len() as u32;
    for k in 0..(n as u32 - 1) {
        let (a, b) = (k, k + 1);
        let (c, d) = (m - 1 - k, m - 2 - k);
        geo.indices.extend_from_slice(&[base + a, base + b, base + c, base + b, base + d, base + c]);
    }
}

/// A patterned pass over a convex outline: a fan whose every vertex carries
/// its pattern coordinates; the ground is the ink made transparent, so only
/// the pattern shows.
pub(crate) fn fan_uv(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ring: &[Vec2], uvs: &[[f32; 2]], ink: [f32; 4], code: u32) {
    fan_uv_g(geo, aspect, ring, uvs, [ink[0], ink[1], ink[2], 0.0], ink, code);
}
/// fan_uv with its own ground (a woven cloth's carries the light: fabric::Layer::inks).
pub(crate) fn fan_uv_g(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ring: &[Vec2], uvs: &[[f32; 2]], ground: [f32; 4], ink: [f32; 4], code: u32) {
    if ring.len() < 3 { return; }
    let n = ring.len() as f32;
    let c = ring.iter().fold(Vec2::new(0.0, 0.0), |s, p| s.add(*p)).scale(1.0 / n);
    let cu = uvs.iter().fold([0.0f32; 2], |s, u| [s[0] + u[0], s[1] + u[1]]);
    let cu = [cu[0] / n, cu[1] / n];
    let base = geo.vertices.len() as u32;
    geo.vertices.push(GpuVertex::patterned([c.x / aspect, c.y], ground, ink, cu, code));
    for (p, u) in ring.iter().zip(uvs) { geo.vertices.push(GpuVertex::patterned([p.x / aspect, p.y], ground, ink, *u, code)); }
    let m = ring.len() as u32;
    for k in 0..m { geo.indices.extend_from_slice(&[base, base + 1 + k, base + 1 + (k + 1) % m]); }
}

// roadmap: an effect's sheet over a part (livery::Effect): the part's ring
// again, its ground and ink the effect's (hazed by the caller), its uv the
// part's own frame in effect cells: `body` is each point in world units
// about the part's body, so the effect rides with the actor and its cells
// keep one size on screen whatever the part's size; the scale slider sets
// the cell (draw::FX_CELL x scale). Its strength is the pattern's width
// byte (for the effects to come). An effect not drawn yet draws nothing.
pub(crate) fn fan_fx(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ring: &[Vec2], body: &[Vec2], over: crate::livery::Overlay, ground: [f32; 4], ink: [f32; 4]) {
    let Some(id) = over.effect.pattern() else { return };
    if ring.len() < 3 { return; }
    let code = crate::draw::pattern::code(id, over.strength, 0);
    let cell = crate::draw::FX_CELL * over.scale;
    let uvs: Vec<[f32; 2]> = body.iter().map(|q| [q.x / cell, q.y / cell]).collect();
    let n = ring.len() as f32;
    let c = ring.iter().fold(Vec2::new(0.0, 0.0), |s, p| s.add(*p)).scale(1.0 / n);
    let cu = uvs.iter().fold([0.0f32; 2], |s, u| [s[0] + u[0] / n, s[1] + u[1] / n]);
    let base = geo.vertices.len() as u32;
    geo.vertices.push(GpuVertex::patterned([c.x / aspect, c.y], ground, ink, cu, code));
    for (p, u) in ring.iter().zip(&uvs) { geo.vertices.push(GpuVertex::patterned([p.x / aspect, p.y], ground, ink, *u, code)); }
    let m = ring.len() as u32;
    for k in 0..m { geo.indices.extend_from_slice(&[base, base + 1 + k, base + 1 + (k + 1) % m]); }
}

/// A finish's effect sheet, if it has one, for a painter outside Kit (the pine's, the gift box's): its inks
/// shaded as the painter shades its own (`shade`: rgb and a shade step to hazed rgba), `body` in world units.
/// `own`: the colour it lies on where that isn't the finish's (a bauble's own glass).
#[allow(clippy::too_many_arguments)]
pub(crate) fn finish_fx(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ring: &[Vec2], body: &[Vec2], f: Option<&crate::livery::Finish>, own: Option<[f32; 3]>, k: f32, shade: impl Fn([f32; 3], f32) -> [f32; 4]) {
    let Some((o, base)) = f.and_then(|f| f.over.map(|o| (o, own.unwrap_or(f.cloth.base)))) else { return };
    let (g, i) = o.effect.inks(base);
    let (gc, ic) = (shade([g[0], g[1], g[2]], k), shade([i[0], i[1], i[2]], k));
    fan_fx(geo, aspect, ring, body, o, [gc[0], gc[1], gc[2], g[3] * gc[3]], [ic[0], ic[1], ic[2], i[3] * ic[3]]);
}

/// A patterned pass over a band (see `band`).
pub(crate) fn band_uv(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ring: &[Vec2], uvs: &[[f32; 2]], ink: [f32; 4], code: u32) {
    band_uv_g(geo, aspect, ring, uvs, [ink[0], ink[1], ink[2], 0.0], ink, code);
}
/// band_uv with its own ground (fabric::Layer::inks).
pub(crate) fn band_uv_g(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ring: &[Vec2], uvs: &[[f32; 2]], ground: [f32; 4], ink: [f32; 4], code: u32) {
    let n = ring.len() / 2;
    if n < 2 { return; }
    let base = geo.vertices.len() as u32;
    for (p, u) in ring.iter().zip(uvs) { geo.vertices.push(GpuVertex::patterned([p.x / aspect, p.y], ground, ink, *u, code)); }
    let m = ring.len() as u32;
    for k in 0..(n as u32 - 1) {
        let (a, b) = (k, k + 1);
        let (c, d) = (m - 1 - k, m - 2 - k);
        geo.indices.extend_from_slice(&[base + a, base + b, base + c, base + b, base + d, base + c]);
    }
}

/// A filled convex outline: a fan from its centroid.
fn fan(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ring: &[Vec2], color: [f32; 4]) {
    if ring.len() < 3 { return; }
    let c = ring.iter().fold(Vec2::new(0.0, 0.0), |s, p| s.add(*p)).scale(1.0 / ring.len() as f32);
    if !c.x.is_finite() || !c.y.is_finite() { return; }
    let base = geo.vertices.len() as u32;
    geo.vertices.push(GpuVertex::flat([c.x / aspect, c.y], color));
    for p in ring { geo.vertices.push(GpuVertex::flat([p.x / aspect, p.y], color)); }
    let n = ring.len() as u32;
    for k in 0..n { geo.indices.extend_from_slice(&[base, base + 1 + k, base + 1 + (k + 1) % n]); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pantin::ELF;
    use crate::face::FaceGenes;

    fn plain() -> Paint {
        Paint { front: [[0.5, 0.05, 0.05]; 9], back: [0.3, 0.22, 0.13], ink: [0.1, 0.01, 0.01], brass: [0.6, 0.45, 0.15] }
    }

    #[test]
    fn a_standing_elf_has_its_feet_on_the_ground_and_its_hat_on_top() {
        let p = Puppet::new(&ELF, Genome::home(), plain(), Vec2::new(0.0, 4.0));
        let pl = p.place();
        let foot = |i: usize| pl[i].brad.add(pl[i].axis.scale(ELF.cards[i].len * p.card_scale(i)));
        let h = p.height();
        assert!(foot(6).y.abs() < 0.02 * h && foot(7).y.abs() < 0.02 * h, "feet {:?} {:?}", foot(6), foot(7));
        let top = foot(8).y;
        assert!(top > 0.95 * h && top < 1.4 * h, "the hat tip at {top} for height {h}");
    }

    #[test]
    fn a_still_elf_settles_and_a_breeze_bends_its_hat() {
        let mut p = Puppet::new(&ELF, Genome::home(), plain(), Vec2::new(0.0, 4.0));
        for _ in 0..600 { p.step(1.0 / 60.0, 0.0); }
        let calm = p.swings[8].angle;
        assert!(p.swings.iter().all(|s| s.angle.is_finite() && s.spin.abs() < 0.05), "settled");
        for _ in 0..600 { p.step(1.0 / 60.0, 0.6); }
        assert!(p.swings[8].angle < calm - 0.02, "the hat tip leans downwind (+x): {} -> {}", calm, p.swings[8].angle);
    }

    #[test]
    fn the_far_arm_swaps_as_it_turns_and_a_twist_near_the_middle_cannot_flicker_it() {
        let mut p = Puppet::new(&ELF, Genome::home(), plain(), Vec2::new(0.0, 4.0));
        p.step(0.05, 0.0);
        assert_eq!(p.far_side, 0, "facing us, both arms lie over the body");
        p.yaw = 0.8; p.step(0.05, 0.0);
        assert_eq!(p.far_side, 1, "turned toward screen right, the screen-right side (x > 0) is away");
        p.yaw = -0.8; p.step(0.05, 0.0);
        assert_eq!(p.far_side, -1, "and the other way, the left");
        let mut flips = 0;
        p.yaw = 0.25; p.step(0.05, 0.0);
        let mut last = p.far_side;
        for k in 0..400 {
            p.yaw = 0.22 + 0.06 * (k as f32 * 0.3).sin(); // hovering about the threshold
            p.step(0.02, 0.0);
            if p.far_side != last { flips += 1; last = p.far_side; }
        }
        assert!(flips <= 1, "hysteresis: {flips} flips");
    }

    // roadmap: the geometry behind the arm rule, checked directly: turned
    // toward screen right, a point on the screen-left side (x < 0) is nearer
    // the camera than its mirror on the right.
    #[test]
    fn turning_right_brings_the_left_side_near() {
        let mut p = Puppet::new(&ELF, Genome::home(), plain(), Vec2::new(0.0, 4.0));
        p.yaw = 0.9;
        p.step(0.05, 0.0);
        let placed = p.place();
        let l = p.card_world(&placed, pantin::ARM_L as usize, 0.0, -0.1);
        let r = p.card_world(&placed, pantin::ARM_R as usize, 0.0, -0.1);
        assert!(l[2] < r[2], "left arm nearer: z {} vs {}", l[2], r[2]);
        assert_eq!(p.far_side, 1, "so the right arm is the far one");
    }

    #[test]
    fn an_attending_elf_turns_toward_what_it_looks_at_head_first() {
        let mut p = Puppet::new(&ELF, Genome::home(), plain(), Vec2::new(0.0, 4.0));
        p.face = Some(Face::new(FaceGenes::TYPICAL, [0.6, 0.4, 0.3], 1));
        p.attend = 1.0;
        if let Some(f) = p.face.as_mut() { f.look_at = Some([2.0, 0.8, 4.0]); } // off to screen right, same depth
        p.step(0.1, 0.0);
        assert!(p.twist[2] > 0.1 && p.yaw < p.twist[2] + 0.3, "the head leads: yaw {} twist {}", p.yaw, p.twist[2]);
        for _ in 0..120 { p.step(1.0 / 60.0, 0.0); }
        assert!((p.yaw - std::f32::consts::FRAC_PI_2).abs() < 0.05, "the body comes round to face it: {}", p.yaw);
        p.attend = 0.0;
        for _ in 0..60 { p.step(1.0 / 60.0, 0.0); }
        assert!(p.twist[2].abs() < 0.05, "not attending: the head settles back");
    }

    #[test]
    fn a_stripped_elf_shivers_and_hugs_itself_and_warms_up_when_dressed() {
        let d = crate::design::ElfDesign::parse("seed = 9\nscarf = plain red\nmittens = plain green\n", 1, 1.0);
        let mut p = d.puppet(Vec2::new(0.0, 4.0));
        for _ in 0..240 { p.step(1.0 / 60.0, 0.0); }
        assert!(p.chill < 1e-3, "dressed: snug");
        let calm_arm = p.swing_angles()[pantin::ARM_L as usize];
        let things = p.worn.strip();
        for _ in 0..900 { p.step(1.0 / 60.0, 0.0); }
        assert!(p.chill > 0.9, "stripped: cold ({})", p.chill);
        assert!(p.swing_angles()[pantin::ARM_L as usize] > calm_arm + 0.3, "the left arm hugs in");
        assert!(p.swing_angles()[pantin::ARM_R as usize] < -0.3, "and the right");
        assert!(p.aims.iter().all(|a| *a == 0.0), "acting cold never writes into the pose");
        for g in things { let _ = p.worn.put_on(g); }
        for _ in 0..3600 { p.step(1.0 / 60.0, 0.0); }
        assert!(p.chill < 0.01, "wrapped up again: warm");
        assert_eq!(p.acted, p.chill, "in normal air the acting is the chill, to the bit");
    }

    #[test]
    fn warm_air_acts_the_cold_smaller_and_shakes_it_off_sooner_but_the_rules_feel_it_all() {
        let d = crate::design::ElfDesign::parse("seed = 9\nscarf = plain red\nmittens = plain green\n", 1, 1.0);
        let (mut normal, mut warm) = (d.puppet(Vec2::new(0.0, 4.0)), d.puppet(Vec2::new(0.0, 4.0)));
        warm.warm_air = true;
        let (a, b) = (normal.worn.strip(), warm.worn.strip());
        for _ in 0..900 { normal.step(1.0 / 60.0, 0.0); warm.step(1.0 / 60.0, 0.0); }
        assert_eq!(warm.chill, normal.chill, "the rules read the same cold in any weather");
        assert!((warm.acted - 0.5 * normal.acted).abs() < 0.02, "warm: half the shiver ({} vs {})", warm.acted, normal.acted);
        assert!(warm.swing_angles()[pantin::ARM_L as usize] < normal.swing_angles()[pantin::ARM_L as usize], "a smaller huddle");
        for g in a { let _ = normal.worn.put_on(g); }
        for g in b { let _ = warm.worn.put_on(g); }
        for _ in 0..600 { normal.step(1.0 / 60.0, 0.0); warm.step(1.0 / 60.0, 0.0); }
        assert_eq!(warm.chill, normal.chill, "and recover by the same law");
        assert!(warm.acted / 0.5 < normal.acted * 0.3, "but the shiver is shaken off sooner ({} vs {})", warm.acted, normal.acted);
    }

    #[test]
    fn the_hat_tip_curls_at_rest_streams_in_a_breeze_and_never_whips() {
        let mut p = Puppet::new(&pantin::ELF, Genome::home(), plain(), Vec2::new(0.0, 4.0));
        for _ in 0..600 { p.step(1.0 / 60.0, 0.0); }
        let placed = p.place();
        let rest = p.tip_rest(&placed);
        let end = *p.hat_tip.nodes.last().unwrap();
        let off = ((end[0] - rest[TIP_NODES - 1][0]).powi(2) + (end[1] - rest[TIP_NODES - 1][1]).powi(2)).sqrt();
        assert!(off < 0.05, "still air: it settles near its curl, sagging a little ({off:.3})");
        assert!(rest[TIP_NODES - 1][0] > rest[0][0], "the curl goes over to the elf's own side");
        let calm_x = end[0];
        for _ in 0..600 { p.step(1.0 / 60.0, 0.8); }
        let blown = p.hat_tip.nodes.last().unwrap()[0];
        assert!(blown > calm_x + 0.01, "a breeze carries the end downwind ({calm_x:.3} -> {blown:.3})");
        p.at = Vec2::new(25.0, 4.0);
        p.step(1.0 / 60.0, 0.8);
        assert!(p.hat_tip.nodes.iter().all(|q| q.iter().all(|v| v.is_finite()) && (q[0] - 25.0).abs() < 1.0), "moved by hand: re-seated, not stretched");
    }

    #[test]
    fn an_elf_stands_upright_even_near_the_screens_edge() {
        let cam = Camera::new(1.0 / 8.0, crate::scene::horizon(0.0));
        let z = 1.6;
        let x = cam.half_width_at(z, 16.0 / 9.0) * 0.8;
        let mut p = Puppet::new(&pantin::ELF, Genome::home(), plain(), Vec2::new(x, z));
        for _ in 0..240 { p.step(1.0 / 60.0, 0.0); }
        let placed = p.place();
        let feet = p.card_screen(&placed, &cam, pantin::HIPS as usize, Vec2::new(0.0, 0.0)).unwrap();
        let head = p.card_screen(&placed, &cam, pantin::HEAD as usize, Vec2::new(0.0, 0.2)).unwrap();
        let lean = (head.x - feet.x).atan2(head.y - feet.y).to_degrees();
        assert!(lean.abs() < 1.0, "leans {lean:.1} deg at the edge");
    }

    #[test]
    fn drawing_is_finite_and_turning_to_the_back_reverses_the_layers() {
        let mut p = Puppet::new(&ELF, Genome::home(), plain(), Vec2::new(0.0, 4.0));
        let cam = Camera::new(1.0 / 8.0, -0.3);
        for yaw in [0.0, 0.8, 1.7, PI] {
            p.yaw = yaw;
            p.step(0.1, 0.0);
            let mut g = VertexBuffers::new();
            p.draw(&mut g, &cam, 16.0 / 9.0);
            assert!(!g.indices.is_empty());
            assert!(g.vertices.iter().all(|v| v.pos.iter().all(|x| x.is_finite())));
        }
        assert_eq!(p.side, Side::Back);
    }
}

#[cfg(test)]
mod probe {
    use super::*;
    use crate::pantin::ELF;
    #[test]
    #[ignore]
    fn probe_standing() {
        let paint = Paint { front: [[0.5, 0.05, 0.05]; 9], back: [0.3, 0.22, 0.13], ink: [0.1, 0.01, 0.01], brass: [0.6, 0.45, 0.15] };
        let mut p = Puppet::new(&ELF, crate::runway::red_genome(), paint, Vec2::new(0.0, 4.0));
        for k in 0..600 {
            p.step(1.0 / 60.0, 0.0);
            if k % 60 == 0 { println!("{k:4} {:?}", p.swings.iter().map(|s| (s.angle * 100.0).round() / 100.0).collect::<Vec<_>>()); }
        }
    }
}

// roadmap: the hat tip's noodle. Each link is a damped point pulled toward
// where the resting shape puts it this instant: hard near the hat, softly
// toward the end, so the end lags behind turns and steps and streams in the
// breeze (with a travelling flutter), then springs back into its curl. The
// root is pinned. Links are held to their resting lengths, each correction
// shared by both ends (the scarf's lesson). An anchor that jumps re-seats.
#[derive(Clone, Debug, Default)]
struct HatTip { nodes: Vec<[f32; 3]>, prev: Vec<[f32; 3]> }

const TIP_K_ROOT: f32 = 900.0; // pull toward the shape at the root (1/s^2)...
const TIP_K_END: f32 = 30.0;   // ...and at the end
const TIP_KEEP: f32 = 0.985;   // velocity kept per 120 Hz substep
const TIP_WIND: f32 = 5.0;
const TIP_SAG: f32 = 1.2;      // a little gravity on the loose end

impl HatTip {
    fn step(&mut self, rest: &[[f32; 3]], wind: f32, clock: f32, dt: f32) {
        let n = rest.len();
        let jumped = self.nodes.len() != n || {
            let d = [rest[0][0] - self.nodes[0][0], rest[0][1] - self.nodes[0][1], rest[0][2] - self.nodes[0][2]];
            (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() > 0.35
        };
        if jumped { self.nodes = rest.to_vec(); self.prev = rest.to_vec(); return; }
        for k in 1..n {
            let s = k as f32 / (n - 1) as f32;
            let stiff = TIP_K_ROOT * (1.0 - s) * (1.0 - s) + TIP_K_END;
            let flap = 1.0 + 0.5 * (clock * 7.0 - k as f32 * 0.9).sin();
            let (p, q) = (self.nodes[k], self.prev[k]);
            let mut nxt = [0.0; 3];
            for d in 0..3 {
                let mut a = stiff * (rest[k][d] - p[d]);
                if d == 0 { a += TIP_WIND * wind * flap * s; }
                if d == 1 { a -= TIP_SAG * s; }
                nxt[d] = p[d] + (p[d] - q[d]) * TIP_KEEP + a * dt * dt;
            }
            self.prev[k] = p;
            self.nodes[k] = nxt;
        }
        self.nodes[0] = rest[0];
        self.prev[0] = rest[0];
        for _ in 0..3 {
            for k in 1..n {
                let r = [rest[k][0] - rest[k - 1][0], rest[k][1] - rest[k - 1][1], rest[k][2] - rest[k - 1][2]];
                let seg = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt();
                let (a, b) = (self.nodes[k - 1], self.nodes[k]);
                let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-6);
                let err = (len - seg) / len;
                let share = if k == 1 { 1.0 } else { 0.5 };
                for dd in 0..3 {
                    self.nodes[k][dd] -= d[dd] * err * share;
                    if k > 1 { self.nodes[k - 1][dd] += d[dd] * err * 0.5; }
                }
            }
        }
    }
}
