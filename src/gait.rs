// gait — how an elf walks, and where. A walk is one repeating cycle with a
// dozen dials: a space of biomechanical personality. The genome places an elf
// in it, feelings push it about (smug toward the strut, sulky toward the
// shuffle), props and shoes offset it (heels, eggnog). Named walks (strut,
// march, totter...) are just points in the space. A Walker makes every step a
// little different. A route is a list of legs on the ground plane; which way
// the elf faces comes from where each leg heads, so toward / away / sideways /
// diagonal / backwards / any combination falls out of one rule.

#![allow(dead_code)]

use crate::feeling::Pad;
use crate::pantin::ELF_CARDS;
use crate::sim::{Rng, Vec2};
use std::f32::consts::PI;

/// The walk's dials. Ratios are 1.0 for typical; the rest are noted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gait {
    pub stride: f32,     // x step length
    pub cadence: f32,    // x steps per second
    pub bounce: f32,     // 0..1 vertical bob
    pub sway: f32,       // 0..1 hips swinging side to side: the sashay
    pub line: f32,       // -1 wide straddle .. 0 feet under the hips .. 1 crossing over (heels)
    pub counter: f32,    // 0..1 shoulders twisting against the hips
    pub arm_swing: f32,  // 0..1
    pub chin: f32,       // -1 down-cast .. 1 haughty (head carriage)
    pub regularity: f32, // 0 every step a surprise .. 1 a metronome
    pub poise: f32,      // 0 the head rides everything .. 1 the head glides, whatever the body does
    pub lean: f32,       // -1 slumped .. 1 puffed up
    pub drive: f32,      // -1 motion starts at the hips .. 1 at the shoulders (swagger)
    pub asym: f32,       // -1..1 a favoured side: one step quicker and shorter (a limp at the ends)
    pub catch: f32,      // 0..1 how readily a wobble is saved by a quick correcting step
}

impl Gait {
    // roadmap: feelings bend the walk. Pleasure lifts the chin, the bounce and
    // the poise; arousal quickens and lengthens the step and, when it comes with
    // low dominance (fright), makes it erratic; dominance swells the sashay and
    // the counter-twist (strutting is a dominance display), lines the feet up,
    // puffs the chest and moves the drive to the shoulders; a sulk (low pleasure,
    // low arousal) drags the stride short, stills the arms and slumps. Clamped.
    pub fn moody(&self, f: Pad) -> Gait {
        let sulk = ((-f.p).max(0.0) * (-f.a).max(0.0)).sqrt();
        let fright = (f.a.max(0.0) * (-f.d).max(0.0)).sqrt();
        Gait {
            stride: (self.stride * (1.0 + 0.25 * f.a - 0.35 * sulk)).clamp(0.4, 1.6),
            cadence: (self.cadence * (1.0 + 0.35 * f.a)).clamp(0.5, 1.7),
            bounce: (self.bounce + 0.3 * f.p + 0.2 * f.a - 0.3 * sulk).clamp(0.0, 1.0),
            sway: (self.sway + 0.4 * f.d + 0.15 * f.p).clamp(0.0, 1.0),
            line: (self.line + 0.3 * f.d).clamp(-1.0, 1.0),
            counter: (self.counter + 0.3 * f.d).clamp(0.0, 1.0),
            arm_swing: (self.arm_swing + 0.3 * f.a - 0.4 * sulk).clamp(0.0, 1.0),
            chin: (self.chin + 0.4 * f.p + 0.4 * f.d).clamp(-1.0, 1.0),
            regularity: (self.regularity - 0.4 * fright).clamp(0.0, 1.0),
            poise: (self.poise + 0.2 * f.p + 0.3 * f.d - 0.4 * fright).clamp(0.0, 1.0),
            lean: (self.lean + 0.4 * f.d - 0.6 * sulk).clamp(-1.0, 1.0),
            drive: (self.drive + 0.3 * f.d).clamp(-1.0, 1.0),
            asym: self.asym,
            catch: self.catch,
        }
    }

    // roadmap: eggnog. Tipsiness (0 sober .. 1 legless) isn't a walk of its own:
    // it frays whatever walk the elf has: less regular, less poised, wider
    // footed, slower, bouncier, quicker to need a catch step. A tipsy model in
    // heels and a sober one differ by exactly this much.
    pub fn tipsy(&self, t: f32) -> Gait {
        let t = t.clamp(0.0, 1.0);
        Gait {
            regularity: self.regularity * (1.0 - 0.8 * t),
            poise: self.poise * (1.0 - 0.7 * t),
            line: self.line - 0.6 * t,
            cadence: self.cadence * (1.0 - 0.2 * t),
            bounce: (self.bounce + 0.2 * t).min(1.0),
            catch: (self.catch + 0.4 * t).min(1.0),
            ..*self
        }
    }
}

/// Named walks: points in the gait space, for the walk sheet and as moods'
/// landmarks. Not the only walks: every elf is somewhere between them.
pub mod walks {
    use super::Gait;
    const fn g(stride: f32, cadence: f32, bounce: f32, sway: f32, line: f32, counter: f32, arm_swing: f32, chin: f32,
               regularity: f32, poise: f32, lean: f32, drive: f32, asym: f32, catch: f32) -> Gait {
        Gait { stride, cadence, bounce, sway, line, counter, arm_swing, chin, regularity, poise, lean, drive, asym, catch }
    }
    //                                     strd  cad  bnc  sway  line  cntr  arms  chin   reg  pois  lean  drive asym catch
    pub const PLAIN: Gait   = g(1.00, 1.00, 0.40, 0.30, 0.10, 0.35, 0.50, 0.10, 0.85, 0.55, 0.00, 0.00, 0.0, 0.5);
    pub const STRUT: Gait   = g(1.10, 0.95, 0.30, 0.80, 0.70, 0.70, 0.40, 0.80, 0.95, 0.90, 0.60, -0.40, 0.0, 0.6); // the runway
    pub const HEELS: Gait   = g(0.80, 1.10, 0.25, 0.90, 1.00, 0.60, 0.35, 0.70, 0.75, 0.80, 0.50, -0.70, 0.0, 0.8); // the runway, in heels: reads tipsy, isn't
    pub const SAUNTER: Gait = g(0.90, 0.75, 0.45, 0.50, 0.10, 0.50, 0.70, 0.40, 0.80, 0.60, 0.10, 0.30, 0.0, 0.5);
    pub const MARCH: Gait   = g(1.15, 1.20, 0.15, 0.05, -0.10, 0.05, 0.90, 0.50, 1.00, 0.95, 0.70, 0.60, 0.0, 0.2);
    pub const SHUFFLE: Gait = g(0.50, 0.80, 0.05, 0.10, 0.00, 0.10, 0.10, -0.80, 0.70, 0.30, -0.80, 0.00, 0.0, 0.3);
    pub const SKIP: Gait    = g(1.10, 1.30, 1.00, 0.30, 0.00, 0.40, 0.90, 0.60, 0.80, 0.40, 0.30, 0.20, 0.7, 0.5);
    pub const SNEAK: Gait   = g(0.60, 0.70, 0.10, 0.15, 0.30, 0.20, 0.20, -0.30, 0.90, 0.85, -0.50, 0.00, 0.0, 0.7);
    pub const STOMP: Gait   = g(1.00, 1.35, 0.70, 0.20, -0.30, 0.30, 0.80, -0.20, 0.90, 0.40, 0.20, 0.70, 0.0, 0.2);
    pub const TOTTER: Gait  = g(0.70, 0.90, 0.50, 0.50, -0.40, 0.30, 0.50, 0.20, 0.15, 0.15, 0.00, 0.00, 0.2, 0.9); // eggnog
    pub const WADDLE: Gait  = g(0.55, 1.20, 0.20, 1.00, -0.90, 0.10, 0.20, 0.20, 0.90, 0.50, 0.30, -0.80, 0.0, 0.4);

    /// The walk sheet's cast, in order.
    pub const SHEET: [(&str, Gait); 10] = [
        ("strut", STRUT), ("heels", HEELS), ("saunter", SAUNTER), ("march", MARCH), ("shuffle", SHUFFLE),
        ("skip", SKIP), ("sneak", SNEAK), ("stomp", STOMP), ("totter", TOTTER), ("waddle", WADDLE),
    ];
}

/// One step's quirks: how it differs from the walk's ideal.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Jitter {
    pub tempo: f32,  // x the step's speed
    pub size: f32,   // x the step's size (stride, sway)
    pub drift: f32,  // hips pushed off the line (world units, height 1)
    pub wobble: f32, // a roll the body didn't mean (rad)
}

const NO_JITTER: Jitter = Jitter { tempo: 1.0, size: 1.0, drift: 0.0, wobble: 0.0 };

// roadmap: a Walker owns an elf's walk-cycle phase and its own random stream.
// At every footfall (phase crossing a multiple of pi) it draws the next step's
// quirks, scaled by how irregular the walk is, and eases from the last step's
// quirks to the new one's across the step (smoothstep), so nothing jumps. A
// step that drifts or wobbles far enough, in a walk with `catch`, is followed by
// a quick, short correcting step (the catch). `asym` makes one foot's steps
// quicker than the other's: the hitch of a favoured side. Standing still, the
// phase drifts back to the nearest footfall so both feet come to rest down.
pub struct Walker {
    pub phase: f32,
    rng: Rng,
    step: i64,
    from: Jitter,
    to: Jitter,
    catching: bool,
}

fn smooth01(x: f32) -> f32 { let t = x.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

impl Walker {
    pub fn new(seed: u64) -> Walker {
        Walker { phase: 0.0, rng: Rng::new(seed ^ 0x57A1_C0DE), step: 0, from: NO_JITTER, to: NO_JITTER, catching: false }
    }

    /// How far through the current step (0..1).
    fn through(&self) -> f32 { (self.phase / PI).rem_euclid(1.0) }

    /// This instant's quirks: last step's easing into this one's.
    pub fn jitter(&self) -> Jitter {
        let t = smooth01(self.through());
        let l = |a: f32, b: f32| a + (b - a) * t;
        Jitter { tempo: l(self.from.tempo, self.to.tempo), size: l(self.from.size, self.to.size),
                 drift: l(self.from.drift, self.to.drift), wobble: l(self.from.wobble, self.to.wobble) }
    }

    fn draw_step(&mut self, g: &Gait) {
        let loose = 1.0 - g.regularity.clamp(0.0, 1.0);
        let r = &mut self.rng;
        self.from = self.to;
        if self.catching {
            // the save: quick and small, pulling back toward the line
            self.to = Jitter { tempo: 1.7, size: 0.6, drift: self.from.drift * 0.3, wobble: -self.from.wobble * 0.5 };
            self.catching = false;
            return;
        }
        self.to = Jitter {
            tempo: 1.0 + 0.35 * loose * r.signed(),
            size: 1.0 + 0.45 * loose * r.signed(),
            drift: (self.from.drift * 0.6 + 0.07 * loose * r.signed()).clamp(-0.12, 0.12),
            wobble: 0.30 * loose * r.signed(),
        };
        let trouble = (self.to.drift.abs() / 0.07).max(self.to.wobble.abs() / 0.2);
        self.catching = trouble > 0.6 && r.unit() < g.catch;
    }

    /// Advance by dt at `steps_per_s`; `moving` 0..1 (0: standing, settling feet).
    pub fn advance(&mut self, g: &Gait, steps_per_s: f32, moving: f32, dt: f32) {
        if moving < 0.05 {
            let target = (self.phase / PI).round() * PI;
            self.phase += (target - self.phase) * (1.0 - (-4.0 * dt).exp());
            return;
        }
        let hitch = 1.0 + 0.35 * g.asym * self.phase.sin().signum();
        self.phase += PI * steps_per_s * self.jitter().tempo * hitch * moving * dt;
        let step = (self.phase / PI).floor() as i64;
        while self.step < step { self.step += 1; self.draw_step(g); }
    }
}

/// How a leg of a route is travelled.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum How {
    Strut,          // walk forward, facing where it goes
    Backward,       // face one way, travel the other: the moonwalk
    Pose(f32),      // hold a pose this many seconds (signature pose: a later gene)
    Pivot,          // turn on the spot to face the next leg
    Climb,          // walk over ground with height (a snowbank, steps)
}

/// One leg: go to `to` on the ground plane (x across, z into the scene), `how`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leg { pub to: Vec2, pub how: How }

// roadmap: facing from heading. The camera looks along +z, so a leg heading
// toward the viewer (-z) faces us (yaw 0) and one heading away (+z) shows its
// back (yaw pi). Sideways is +-pi/2 as a true heading; the rig's draw rule
// (pantin::show_yaw) holds it at three-quarter and never shows it edge-on.
// Backward legs face the opposite way to their travel.
pub fn facing(from: Vec2, to: Vec2, how: How) -> Option<f32> {
    let d = to.sub(from);
    if d.len() < 1e-4 { return None; }       // no heading: keep whatever yaw it had
    let yaw = d.x.atan2(-d.y);               // 0 toward the viewer, +pi/2 to screen right
    Some(match how { How::Backward => crate::pantin::wrap(yaw + PI), _ => yaw })
}

/// The test runway (session 2): every direction we have listed, in one walk.
pub fn test_runway() -> Vec<Leg> {
    let p = |x: f32, z: f32| Vec2::new(x, z);
    vec![
        Leg { to: p(-1.2, 4.0), how: How::Strut },  // enter from the left at three-quarter (start off stage)
        Leg { to: p(0.0, 2.0), how: How::Strut },   // a diagonal toward us
        Leg { to: p(0.0, 2.0), how: How::Pose(1.5) },
        Leg { to: p(0.0, 2.0), how: How::Pivot },
        Leg { to: p(0.0, 5.0), how: How::Strut },   // straight away: card backs
        Leg { to: p(0.0, 5.0), how: How::Pivot },
        Leg { to: p(-0.6, 5.0), how: How::Strut },  // a few steps left
        Leg { to: p(0.8, 5.0), how: How::Backward }, // moonwalk back to the right
        Leg { to: p(1.6, 5.0), how: How::Climb },   // over the snowbank
        Leg { to: p(3.0, 11.0), how: How::Strut },  // exit up into the hills, right
    ]
}

/// What the walk cycle asks of an elf's cards this instant. Angles are swing
/// aims (rad, from each card's rest hang; + turns a hanging card's foot toward
/// +x, the puppet's right as we see a front-facing puppet); `twist` is extra yaw
/// per TwistGroup (hips, chest, head).
#[derive(Clone, Debug, PartialEq)]
pub struct ElfPose {
    pub root_dx: f32,   // hip shift across (world units, before height scaling)
    pub root_dy: f32,   // bob
    pub root_tilt: f32, // hip roll (rad)
    pub aims: [f32; ELF_CARDS], // per card, pantin::ELF order
    pub twist: [f32; 3],
}

// roadmap: one walk cycle is two steps; `phase` runs 0..2pi per cycle and
// s = sin(phase) says which foot is down (s > 0: the left is planted, the
// right swings). The frontal-plane part of a walk is the part a pantin can
// show facing us, so it carries most of the personality:
//   hips shift over the planted foot and roll (the swing side drops), by sway,
//     less when the drive is in the shoulders;
//   the feet land by line: wide apart, under the hips, or crossing over;
//   legs stay under the shifted hips (they lean against the shift);
//   the chest counter-rolls against the hips (more when the drive is in the
//     shoulders) and twists against them in yaw, by counter;
//   the head holds its own line by poise: a poised head glides level whatever
//     the body does, an unpoised one rides along; chin and lean tip it;
//   the bob peaks twice a cycle, by bounce; a skip (high bounce + asym) hops;
//   the arms swing opposite the legs, flare out for a wide-footed waddle,
//     hang in for a slump.
// The step's quirks (Jitter) scale the stride and sway, push the hips off the
// line and add a roll nobody meant. Seen side-on (`side` near 1) the stride
// itself shows: legs and arms swing forward and back in the card's plane.
// `walk` (0..1) fades the cycle in and out, and `pose` (0..1) blends toward
// the power pose: hip cocked, left hand on hip, right arm flung up.
pub fn elf_pose(phase: f32, g: &Gait, side: f32, walk: f32, pose: f32, jit: Jitter) -> ElfPose {
    let s = phase.sin();
    let w = walk.clamp(0.0, 1.0);
    let hips = 1.0 - 0.5 * g.drive.max(0.0);
    let shoulders = 1.0 + 0.8 * g.drive.max(0.0);
    let shift = (0.05 * g.sway * hips * s * jit.size + jit.drift) * w;
    let roll = (0.20 * g.sway * hips * s * jit.size + jit.wobble) * w;
    let stride = 0.42 * g.stride * side * jit.size * w;
    let mut aims = [0.0f32; ELF_CARDS];
    let under = -shift / 0.27;
    let line = g.line.clamp(-1.0, 1.0);
    let cross = 0.30 * line.max(0.0) * w;
    let straddle = 0.18 * (-line).max(0.0) * w;
    aims[6] = under - roll + stride * s + cross * (-s).max(0.0) - straddle; // left swings (s < 0) toward +x
    aims[7] = under - roll - stride * s - cross * s.max(0.0) + straddle;    // right swings (s > 0) toward -x
    let lean = g.lean.clamp(-1.0, 1.0);
    aims[1] = -0.8 * roll * shoulders + 0.12 * lean * side * w;
    let poise = g.poise.clamp(0.0, 1.0);
    let ride = roll + aims[1];
    aims[2] = -ride * poise - 0.10 * (1.0 - g.chin.clamp(-1.0, 1.0)) * (1.0 - poise) * s * w - 0.15 * (-lean).max(0.0) * side * w;
    let arm = 0.45 * g.arm_swing * w;
    let flare = (0.10 * g.sway + 0.35 * straddle + 0.15 * lean.max(0.0)) * w;
    let tuck = 0.12 * (-lean).max(0.0) * w;
    aims[4] = -flare + tuck - arm * s * (0.4 + 0.6 * side);
    aims[5] = flare - tuck + arm * s * (0.4 + 0.6 * side);
    let twist = [-0.30 * g.counter * hips * s * w, 0.30 * g.counter * shoulders * s * w, 0.10 * g.counter * (1.0 - poise) * s * w];
    let hop = if g.bounce > 0.8 { (g.bounce - 0.8) * 0.25 * (2.0 * phase).cos().max(0.0) } else { 0.0 };
    let mut p = ElfPose {
        root_dx: shift, root_dy: (0.012 * g.bounce * (2.0 * phase).cos() + hop) * w, root_tilt: roll,
        aims, twist,
    };
    let k = pose.clamp(0.0, 1.0);
    if k > 0.0 {
        let target: [f32; ELF_CARDS] = [0.0, -0.12, 0.10, 0.0, -0.95, 2.6, 0.06, -0.22, 0.0];
        for i in 0..ELF_CARDS { p.aims[i] += (target[i] - p.aims[i]) * k; }
        p.root_tilt += (0.14 - p.root_tilt) * k;
        p.root_dx += (0.035 - p.root_dx) * k;
        for t in &mut p.twist { *t *= 1.0 - k; }
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feeling::looks;
    use crate::pantin::{choose_side, show_yaw, Side};

    const TYPICAL: Gait = walks::PLAIN;

    #[test]
    fn smug_struts_furious_hurries_sulky_shuffles() {
        let smug = TYPICAL.moody(looks::SMUG);
        let furious = TYPICAL.moody(looks::FURIOUS);
        let sulk = TYPICAL.moody(looks::SULKING);
        assert!(smug.sway > TYPICAL.sway && smug.chin > TYPICAL.chin, "the sashay: {smug:?}");
        assert!(furious.cadence > TYPICAL.cadence && furious.stride > TYPICAL.stride, "the stomp");
        assert!(sulk.stride < TYPICAL.stride && sulk.arm_swing < TYPICAL.arm_swing && sulk.chin < TYPICAL.chin, "the shuffle");
    }

    // roadmap: walk 200 steps with each named walk; record how much the step
    // tempo varies and how often a catch step happens.
    fn quirks(g: &Gait) -> (f32, usize) {
        let mut w = Walker::new(11);
        let (mut lo, mut hi, mut catches) = (f32::MAX, f32::MIN, 0);
        for _ in 0..(200 * 60) {
            w.advance(g, 1.8, 1.0, 1.0 / 120.0);
            let j = w.jitter();
            lo = lo.min(j.tempo); hi = hi.max(j.tempo);
            if j.tempo > 1.5 { catches += 1; }
            assert!(j.tempo > 0.4 && j.drift.abs() <= 0.12 && j.wobble.is_finite());
        }
        (hi - lo, catches)
    }

    #[test]
    fn a_march_is_a_metronome_and_a_totter_stumbles_and_saves_itself() {
        let (march, march_catches) = quirks(&walks::MARCH);
        let (totter, totter_catches) = quirks(&walks::TOTTER);
        assert!(march < 0.01, "a march keeps time: {march}");
        assert!(totter > 0.3, "a totter doesn't: {totter}");
        assert_eq!(march_catches, 0);
        assert!(totter_catches > 0, "and catches itself now and then");
    }

    #[test]
    fn eggnog_frays_any_walk_and_heels_line_the_feet_up() {
        let t = walks::STRUT.tipsy(0.8);
        assert!(t.regularity < walks::STRUT.regularity && t.poise < walks::STRUT.poise && t.line < walks::STRUT.line);
        assert_eq!(walks::STRUT.tipsy(0.0), walks::STRUT);
        let heels = elf_pose(-std::f32::consts::FRAC_PI_2, &walks::HEELS, 0.0, 1.0, 0.0, NO_JITTER);
        let waddle = elf_pose(-std::f32::consts::FRAC_PI_2, &walks::WADDLE, 0.0, 1.0, 0.0, NO_JITTER);
        assert!(heels.aims[6] > waddle.aims[6], "heels cross the swinging foot over; a waddle straddles");
    }

    #[test]
    fn standing_still_brings_both_feet_down() {
        let mut w = Walker::new(3);
        for _ in 0..90 { w.advance(&walks::PLAIN, 1.8, 1.0, 1.0 / 60.0); }
        for _ in 0..240 { w.advance(&walks::PLAIN, 1.8, 0.0, 1.0 / 60.0); }
        assert!(w.phase.sin().abs() < 0.02, "feet down: phase {}", w.phase);
    }

    #[test]
    fn toward_faces_us_away_shows_the_back_sideways_is_three_quarter() {
        let o = Vec2::new(0.0, 3.0);
        let toward = facing(o, Vec2::new(0.0, 1.0), How::Strut).unwrap();
        let away = facing(o, Vec2::new(0.0, 5.0), How::Strut).unwrap();
        let right = facing(o, Vec2::new(2.0, 3.0), How::Strut).unwrap();
        let moon = facing(o, Vec2::new(2.0, 3.0), How::Backward).unwrap();
        assert!(toward.abs() < 1e-5);
        assert_eq!(choose_side(away, Side::Front), Side::Back);
        assert!((show_yaw(right, Side::Front).abs() - crate::pantin::EDGE_HOLD).abs() < 1e-4, "held at three-quarter");
        assert!((right + moon).abs() < 1e-4, "the moonwalk faces the other way");
        assert_eq!(facing(o, o, How::Pivot), None);
    }

    #[test]
    fn a_sashay_rolls_the_hips_and_counter_rolls_the_chest_and_stands_still_when_asked() {
        let g = TYPICAL.moody(looks::SMUG);
        let p = elf_pose(std::f32::consts::FRAC_PI_2, &g, 0.0, 1.0, 0.0, NO_JITTER);
        assert!(p.root_tilt > 0.0 && p.aims[1] < 0.0, "chest against hips");
        assert!(p.root_dx > 0.0, "hips over the planted foot");
        assert!(p.twist[0] * p.twist[1] < 0.0, "shoulders twist against hips");
        let still = elf_pose(1.0, &g, 0.5, 0.0, 0.0, NO_JITTER);
        assert!(still.aims.iter().all(|a| a.abs() < 1e-6) && still.root_tilt == 0.0);
        let posed = elf_pose(1.0, &g, 0.0, 0.0, 1.0, NO_JITTER);
        assert!(posed.aims[5] > 2.0, "the right arm flung up");
    }

    #[test]
    fn the_test_runway_goes_every_way_we_listed() {
        let legs = test_runway();
        let mut at = Vec2::new(-3.0, 4.5);
        let (mut toward, mut away, mut left, mut right, mut back, mut climb, mut pose) = (false, false, false, false, false, false, false);
        for l in &legs {
            let d = l.to.sub(at);
            toward |= d.y < -0.5; away |= d.y > 0.5; left |= d.x < -0.5; right |= d.x > 0.5;
            back |= l.how == How::Backward; climb |= l.how == How::Climb; pose |= matches!(l.how, How::Pose(_));
            at = l.to;
        }
        assert!(toward && away && left && right && back && climb && pose);
    }
}
