// face — painted features on the head card's front, animated by the elf's
// inner life. Elves can't be heard, so the face (with the body) is the whole
// script: who they're looking at, how they feel about it, whether they're
// talking. Painted, not rubbery: the head card never deforms; only the paint
// moves (lids, pupils, brows, mouth, blush), the way a puppeteer would swap
// painted pieces.
//
// Three layers:
//   FaceGenes — the elf's own face shape, fixed for life (from the genome);
//   Mien      — what the feelings ask for this instant (targets for every control);
//   FaceState — the controls as they are, easing toward the mien with a fast
//               attack and slow decay, plus blinks, eye darts and talking.

#![allow(dead_code)]

use crate::feeling::Pad;
use crate::sim::{Rng, Vec2};

/// The face's shape, fixed for life.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaceGenes {
    pub eye_gap: f32,  // half the distance between the eyes (card units)
    pub eye_size: f32, // x the base eye
    pub eye_tall: f32, // eye height over width: round .. oval
    pub pupil: f32,    // x the base pupil
    pub brow: f32,     // brow weight: wispy .. bushy
    pub mouth_w: f32,  // x the base mouth width
    pub nose: f32,     // x the base nose (0: none)
}

impl FaceGenes {
    pub const TYPICAL: FaceGenes = FaceGenes { eye_gap: 0.072, eye_size: 1.0, eye_tall: 1.2, pupil: 1.0, brow: 1.0, mouth_w: 1.0, nose: 1.0 };
}

/// What the face is asked to show: every control's target.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Mien {
    pub open: f32,      // lid openness: 0 shut .. 1 relaxed .. 1.35 wide
    pub crescent: f32,  // 0 .. 1: laughing eyes (lower lids push up into arcs)
    pub brow_tilt: f32, // -1 worried (inner ends up) .. 1 cross (inner ends down)
    pub brow_lift: f32, // -1 lowered .. 1 raised
    pub curve: f32,     // -1 frown .. 1 smile
    pub mouth: f32,     // 0 shut .. 1 wide open
    pub width: f32,     // x mouth width
    pub pucker: f32,    // 0 .. 1: the smooch
    pub flush: f32,     // 0 .. 1 cheek colour
    pub pupil: f32,     // x pupil size: fright shrinks them, fondness swells them
    pub coy: f32,       // 0 .. 1: gaze slides away and down from what it wants to look at
}

// roadmap: feelings to features (session 2 table, from the PAD design):
//   pleasure curves the mouth and widens it; with arousal it laughs (crescent
//     eyes, open mouth);
//   arousal opens the eyes and raises the brows and the mouth; low arousal
//     with low pleasure droops the lids (the sulk);
//   dominance tilts the brows: high with low pleasure is cross (inner ends
//     down, eyes narrowed: the glare); low is worried (inner ends up);
//   fright (arousal with low dominance) shrinks the pupils and opens the
//     mouth a little;
//   fondness (0..1, toward whoever the elf is fond of) swells the pupils and
//     flushes the cheeks; with low dominance it turns coy (the simper: half
//     lids, small closed smile, gaze slipping away and down); `near` (0..1,
//     how close the beloved is) puckers it into the smooch, eyes closed.
pub fn mien(f: Pad, fond: f32, near: f32) -> Mien {
    let (p, a, d) = (f.p.clamp(-1.0, 1.0), f.a.clamp(-1.0, 1.0), f.d.clamp(-1.0, 1.0));
    let fright = (a.max(0.0) * (-d).max(0.0)).sqrt();
    let laugh = ((p - 0.35).max(0.0) * (a - 0.2).max(0.0) * 4.0).min(1.0);
    let glare = (d.max(0.0) * (-p).max(0.0) * 2.0).min(1.0);
    let sulk = ((-p).max(0.0) * (-a).max(0.0) * 2.0).min(1.0);
    let fond = fond.clamp(0.0, 1.0);
    let coy = (fond * (0.3 - d).max(0.0) * 2.0).min(1.0);
    let smooch = (fond * near.clamp(0.0, 1.0)).min(1.0);
    Mien {
        open: (0.9 + 0.4 * a - 0.45 * glare - 0.4 * sulk - 0.35 * coy - 0.9 * smooch).clamp(0.0, 1.35),
        crescent: laugh,
        brow_tilt: (0.9 * d * (1.0 - p.max(0.0)) - 0.4 * fright).clamp(-1.0, 1.0),
        brow_lift: (0.6 * a - 0.3 * glare + 0.3 * fond).clamp(-1.0, 1.0),
        curve: (0.95 * p - 0.25 * fright).clamp(-1.0, 1.0),
        mouth: (0.35 * a.max(0.0) * (0.3 + 0.7 * fright) + 0.55 * laugh).clamp(0.0, 1.0) * (1.0 - smooch),
        width: (1.0 + 0.25 * p - 0.15 * coy).clamp(0.6, 1.4),
        pucker: smooch,
        flush: (0.6 * fond + 0.5 * glare * a.max(0.0) + 0.2 * laugh).clamp(0.0, 1.0),
        pupil: (1.0 - 0.45 * fright + 0.3 * fond).clamp(0.4, 1.5),
        coy,
    }
}

const ATTACK: f32 = 12.0;  // per second: a startle snaps on...
const DECAY: f32 = 1.5;    // ...and a feeling fades off slowly
const BLINK: f32 = 0.13;   // seconds a blink keeps the lids shut
const GAZE_RATE: f32 = 9.0; // eyes are quick

/// The face as it is now.
#[derive(Clone, Debug)]
pub struct FaceState {
    pub now: Mien,
    pub gaze: Vec2,     // where the pupils point in the face's plane (-1..1 each way)
    pub talking: bool,
    rng: Rng,
    blink_in: f32,      // seconds to the next blink
    blinking: f32,      // seconds left of this one
    dart: Vec2,         // a small saccade offset, redrawn now and then
    dart_in: f32,
    talk_t: f32,
    syllable: f32,      // this syllable's openness
}

impl FaceState {
    pub fn new(seed: u64) -> FaceState {
        let mut rng = Rng::new(seed ^ 0xFACE);
        let blink_in = 1.0 + 3.0 * rng.unit();
        FaceState {
            now: mien(Pad::default(), 0.0, 0.0), gaze: Vec2::new(0.0, 0.0), talking: false, rng,
            blink_in, blinking: 0.0, dart: Vec2::new(0.0, 0.0), dart_in: 0.5, talk_t: 0.0, syllable: 0.5,
        }
    }

    // roadmap: per frame. Each control eases toward its target: quickly when
    // the target is further from rest than the control is (an expression
    // arriving), slowly when it is nearer (an expression leaving). Blinks
    // every 2-6 s, quicker when stirred up. The gaze eases toward `look`
    // (a direction in the face's plane, None = toward us), slid away and down
    // by coyness, plus a small dart redrawn every half second or so. Talking
    // opens and closes the mouth syllable by syllable, each syllable its own
    // size, with the odd pause.
    pub fn step(&mut self, target: Mien, look: Option<Vec2>, dt: f32) {
        let ease = |cur: f32, tgt: f32, rest: f32| {
            let rate = if (tgt - rest).abs() > (cur - rest).abs() { ATTACK } else { DECAY };
            cur + (tgt - cur) * (1.0 - (-rate * dt).exp())
        };
        let n = &mut self.now;
        n.open = ease(n.open, target.open, 0.9);
        n.crescent = ease(n.crescent, target.crescent, 0.0);
        n.brow_tilt = ease(n.brow_tilt, target.brow_tilt, 0.0);
        n.brow_lift = ease(n.brow_lift, target.brow_lift, 0.0);
        n.curve = ease(n.curve, target.curve, 0.0);
        n.mouth = ease(n.mouth, target.mouth, 0.0);
        n.width = ease(n.width, target.width, 1.0);
        n.pucker = ease(n.pucker, target.pucker, 0.0);
        n.flush = ease(n.flush, target.flush, 0.0);
        n.pupil = ease(n.pupil, target.pupil, 1.0);
        n.coy = ease(n.coy, target.coy, 0.0);
        // blinks
        self.blink_in -= dt;
        if self.blinking > 0.0 { self.blinking -= dt; }
        if self.blink_in <= 0.0 {
            self.blinking = BLINK;
            self.blink_in = 2.0 + 4.0 * self.rng.unit();
        }
        // gaze and darts
        self.dart_in -= dt;
        if self.dart_in <= 0.0 {
            self.dart = Vec2::new(0.12 * self.rng.signed(), 0.08 * self.rng.signed());
            self.dart_in = 0.3 + 0.9 * self.rng.unit();
        }
        let want = look.unwrap_or(Vec2::new(0.0, 0.0));
        let coy = self.now.coy;
        let away = Vec2::new(-want.x.signum() * 0.7, -0.6); // the other way, and down
        let aim = want.scale(1.0 - coy).add(away.scale(coy)).add(self.dart);
        let aim = if aim.len() > 1.0 { aim.norm() } else { aim };
        self.gaze = self.gaze.add(aim.sub(self.gaze).scale(1.0 - (-GAZE_RATE * dt).exp()));
        // talking
        if self.talking {
            self.talk_t += dt;
            let rate = 10.0;
            let before = (self.talk_t * rate / std::f32::consts::PI).floor();
            let after = ((self.talk_t + dt) * rate / std::f32::consts::PI).floor();
            if after > before { self.syllable = if self.rng.unit() < 0.12 { 0.0 } else { 0.3 + 0.7 * self.rng.unit() }; }
        } else {
            self.talk_t = 0.0;
        }
    }

    /// The lids as drawn: blinking shuts them.
    pub fn lids(&self) -> f32 { if self.blinking > 0.0 { 0.0 } else { self.now.open } }

    /// The mouth as drawn: talking flaps it open and shut over the mien.
    pub fn mouth(&self) -> f32 {
        if !self.talking { return self.now.mouth; }
        let flap = (self.talk_t * 10.0).sin().abs() * self.syllable;
        (self.now.mouth + 0.45 * flap).min(1.0)
    }
}

// ---------------------------------------------------------------- painting

/// Colours a face is painted in.
#[derive(Clone, Copy, Debug)]
pub struct Inks {
    pub skin: [f32; 3],  // the head card's own colour (lids are painted in it)
    pub line: [f32; 3],  // brows, lip line, pupils
    pub white: [f32; 3], // eye whites: never bright (house rule)
    pub mouth: [f32; 3], // inside an open mouth
    pub blush: [f32; 3],
}

impl Inks {
    pub fn for_skin(skin: [f32; 3]) -> Inks {
        Inks {
            skin,
            line: [0.035, 0.022, 0.03],
            white: [0.50, 0.48, 0.44],
            mouth: [0.13, 0.02, 0.03],
            blush: [0.58, 0.13, 0.17],
        }
    }
}

/// One painted shape in the head card's own frame (u across, v up from its brad).
/// `strip`: the ring is a band, its first half running out and its second
/// half back (thick(), the open mouth): fill it as a strip of quads, since a
/// curved band's middle can lie outside it. Otherwise it is convex: a fan.
pub struct Stroke { pub ring: Vec<Vec2>, pub rgb: [f32; 3], pub alpha: f32, pub strip: bool }

const FACE_V: f32 = 0.135;  // the face's middle, up the head card from its brad
const EYE_V: f32 = 0.155;
const EYE_RX: f32 = 0.036;
const PUPIL_R: f32 = 0.017;
pub(crate) const MOUTH_V: f32 = 0.062; // up the head card from its brad (instruments meet it there)
const MOUTH_HALF: f32 = 0.05;

pub fn ellipse(c: Vec2, rx: f32, ry: f32, n: usize) -> Vec<Vec2> {
    (0..n).map(|k| { let a = std::f32::consts::TAU * k as f32 / n as f32; Vec2::new(c.x + rx * a.cos(), c.y + ry * a.sin()) }).collect()
}

// roadmap: a thick curve as a closed ring (for brows and lip lines): sample
// the centreline, offset both sides by half the thickness (tapered to the
// ends), walk out along one side and back along the other.
pub fn thick(pts: &[Vec2], w: f32) -> Vec<Vec2> {
    let n = pts.len();
    let mut left = Vec::with_capacity(n);
    let mut right = Vec::with_capacity(n);
    for i in 0..n {
        let t = pts[(i + 1).min(n - 1)].sub(pts[i.saturating_sub(1)]).norm();
        let k = 1.0 - (2.0 * i as f32 / (n - 1) as f32 - 1.0).powi(2) * 0.6;
        let off = t.perp().scale(0.5 * w * k);
        left.push(pts[i].add(off));
        right.push(pts[i].sub(off));
    }
    right.reverse();
    left.extend(right);
    left
}

// roadmap: paint the face. Every feature is placed in the head card's frame
// around FACE_V, sized by the genes, shaped by the state:
//   eyes: an ellipse of white, its top and bottom cut by the lids (the upper
//     lid comes down as `lids` falls; laughing pushes the lower lid up into a
//     crescent); a pupil inside, offset by the gaze, clipped to what the lids
//     leave open;
//   brows: thick arcs above, raised by lift, their inner ends tipped by tilt;
//   nose: a small darker oval between eyes and mouth;
//   mouth: a curve (smile/frown) as a lip line, opening into a dark shape
//     between that curve and a lower one; a pucker is a small round "o";
//   blush: soft ovals on the cheeks, by flush.
// Returned as strokes in paint order; puppet.rs maps them onto the card.
pub fn paint(g: &FaceGenes, s: &FaceState, ink: &Inks) -> Vec<Stroke> {
    let mut out = Vec::new();
    let m = &s.now;
    let lids = s.lids();
    let rx = EYE_RX * g.eye_size;
    let ry = rx * g.eye_tall;
    // blush first: under everything
    if m.flush > 0.02 {
        for side in [-1.0f32, 1.0] {
            out.push(Stroke { ring: ellipse(Vec2::new(side * (g.eye_gap + 0.03), MOUTH_V + 0.04), 0.035, 0.022, 14), rgb: ink.blush, alpha: 0.55 * m.flush, strip: false });
        }
    }
    for side in [-1.0f32, 1.0] {
        let c = Vec2::new(side * g.eye_gap, EYE_V);
        // lid lines: the upper lid sits at top - (1 - open) * 2ry; the lower at bottom + crescent
        let top = c.y + ry - (1.0 - lids.min(1.0)) * 2.0 * ry;
        let wide = (lids - 1.0).max(0.0); // wide-eyed: the white grows a little
        let ryw = ry * (1.0 + 0.5 * wide);
        let bottom = c.y - ryw + m.crescent * 1.4 * ryw;
        if top - bottom > 0.004 {
            let clip = |p: Vec2| Vec2::new(p.x, p.y.clamp(bottom, top.max(bottom)));
            let white: Vec<Vec2> = ellipse(c, rx * (1.0 + 0.3 * wide), ryw, 20).into_iter().map(clip).collect();
            out.push(Stroke { ring: white, rgb: ink.white, alpha: 1.0, strip: false });
            // pupil: offset by gaze, kept inside the eye, clipped to the open part
            let pr = PUPIL_R * g.pupil * m.pupil;
            let pc = Vec2::new(c.x + s.gaze.x * (rx - pr) * 0.9, c.y + s.gaze.y * (ryw - pr) * 0.8);
            let pupil: Vec<Vec2> = ellipse(pc, pr, pr * 1.1, 14).into_iter().map(|p| {
                let q = p.sub(c);
                let e = (q.x / (rx * (1.0 + 0.3 * wide))).powi(2) + (q.y / ryw).powi(2);
                let q = if e > 1.0 { q.scale(1.0 / e.sqrt()) } else { q };
                clip(c.add(q))
            }).collect();
            out.push(Stroke { ring: pupil, rgb: ink.line, alpha: 1.0, strip: false });
        }
        // the closed or half-closed lid's edge: a line where the lid meets the eye
        let lid_line: Vec<Vec2> = (0..9).map(|k| {
            let t = k as f32 / 8.0 * 2.0 - 1.0;
            let arch = if lids < 0.15 { -0.35 * ry * (1.0 - t * t) } else { 0.0 }; // shut eyes: a downward arc, contented
            Vec2::new(c.x + t * rx * 1.05, top.max(bottom) + arch + 0.25 * m.crescent * ry * (1.0 - t * t))
        }).collect();
        out.push(Stroke { ring: thick(&lid_line, 0.008), rgb: ink.line, alpha: 1.0, strip: true });
        // brow: above the eye, raised by lift, inner end (toward the nose) tipped by tilt
        let bv = c.y + ry + 0.016 + 0.018 * m.brow_lift;
        let inner = -side; // toward the middle
        let brow: Vec<Vec2> = (0..7).map(|k| {
            let t = k as f32 / 6.0 * 2.0 - 1.0; // -1 outer .. 1 inner (in 'inner' units)
            let x = c.x + inner * t * rx * 1.3;
            let y = bv + 0.006 * (1.0 - t * t) - 0.036 * m.brow_tilt * (t + 1.0) * 0.5 + 0.012 * m.brow_tilt;
            Vec2::new(x, y)
        }).collect();
        out.push(Stroke { ring: thick(&brow, 0.017 * g.brow), rgb: ink.line, alpha: 1.0, strip: true });
    }
    // nose
    if g.nose > 0.05 {
        let n = ellipse(Vec2::new(0.0, FACE_V - 0.02), 0.014 * g.nose, 0.011 * g.nose, 12);
        let darker = [ink.skin[0] * 0.72, ink.skin[1] * 0.72, ink.skin[2] * 0.72];
        out.push(Stroke { ring: n, rgb: darker, alpha: 1.0, strip: false });
    }
    // mouth
    let half = MOUTH_HALF * g.mouth_w * m.width * (1.0 - 0.6 * m.pucker);
    let open = s.mouth();
    if m.pucker > 0.5 {
        out.push(Stroke { ring: ellipse(Vec2::new(0.0, MOUTH_V), 0.0185, 0.0205, 12), rgb: ink.line, alpha: 1.0, strip: false });
        out.push(Stroke { ring: ellipse(Vec2::new(0.0, MOUTH_V), 0.014, 0.016, 12), rgb: ink.mouth, alpha: 1.0, strip: false });
    } else {
        let upper: Vec<Vec2> = (0..11).map(|k| {
            let t = k as f32 / 10.0 * 2.0 - 1.0;
            Vec2::new(t * half, MOUTH_V + 0.022 * m.curve * (t * t - 0.3))
        }).collect();
        if open > 0.04 {
            // the open mouth: the lip curve above, a deeper curve below
            let mut ring = upper.clone();
            for k in (0..11).rev() {
                let t = k as f32 / 10.0 * 2.0 - 1.0;
                let sag = (0.05 * open) * (1.0 - t * t).sqrt() * (1.0 + 0.3 * m.curve.max(0.0));
                ring.push(Vec2::new(t * half * 0.95, upper[k].y - sag));
            }
            out.push(Stroke { ring, rgb: ink.mouth, alpha: 1.0, strip: true });
        }
        out.push(Stroke { ring: thick(&upper, 0.009), rgb: ink.line, alpha: 1.0, strip: true });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feeling::looks;

    #[test]
    fn feelings_reach_the_face() {
        let happy = mien(looks::DELIGHTED, 0.0, 0.0);
        let furious = mien(looks::FURIOUS, 0.0, 0.0);
        let scared = mien(looks::FRIGHTENED, 0.0, 0.0);
        let sulky = mien(looks::SULKING, 0.0, 0.0);
        assert!(happy.curve > 0.5 && happy.crescent > 0.3, "delight smiles with its eyes");
        assert!(furious.brow_tilt > 0.5 && furious.curve < 0.0, "fury: cross brows, a frown");
        assert!(scared.brow_tilt < 0.0 && scared.pupil < 0.8 && scared.open > 1.1, "fright: worried brows, pinprick pupils, wide eyes");
        assert!(sulky.open < 0.8 && sulky.curve < 0.0, "the sulk: heavy lids, a frown");
        let simper = mien(Pad::new(0.5, -0.2, -0.4), 0.9, 0.0);
        assert!(simper.coy > 0.5 && simper.flush > 0.4, "the simper: coy and pink");
        let smooch = mien(Pad::new(0.6, 0.2, 0.0), 1.0, 1.0);
        assert!(smooch.pucker > 0.9 && smooch.open < 0.2, "the smooch: pucker, eyes shut");
    }

    #[test]
    fn a_startle_snaps_on_and_fades_slowly() {
        let mut f = FaceState::new(1);
        let start = f.now.open;
        f.step(mien(looks::FRIGHTENED, 0.0, 0.0), None, 0.1);
        let snapped = f.now.open - start;
        assert!(snapped > 0.15, "wide eyes within a tenth of a second: {snapped}");
        let peak = f.now.open;
        f.step(mien(Pad::default(), 0.0, 0.0), None, 0.1);
        assert!(peak - f.now.open < 0.5 * snapped, "and back much more slowly");
    }

    #[test]
    fn eyes_blink_find_their_target_and_talk_moves_the_mouth() {
        let mut f = FaceState::new(2);
        let (mut shut, mut opened) = (0, 0);
        let mut moved = 0.0f32;
        f.talking = true;
        for _ in 0..600 {
            f.step(mien(Pad::default(), 0.0, 0.0), Some(Vec2::new(0.8, 0.1)), 1.0 / 60.0);
            if f.lids() == 0.0 { shut += 1 } else { opened += 1 }
            moved = moved.max(f.mouth());
        }
        assert!(shut > 0 && shut < opened / 10, "a few blinks in ten seconds: {shut} shut frames");
        assert!(f.gaze.x > 0.5, "looking where asked: {:?}", f.gaze);
        assert!(moved > 0.2, "talking opens the mouth");
    }

    #[test]
    fn every_painted_point_is_finite_and_on_the_head() {
        let mut f = FaceState::new(3);
        for look in [looks::DELIGHTED, looks::FURIOUS, looks::FRIGHTENED, looks::SULKING] {
            for _ in 0..30 { f.step(mien(look, 0.5, 0.5), Some(Vec2::new(-1.0, 1.0)), 1.0 / 30.0); }
            for s in paint(&FaceGenes::TYPICAL, &f, &Inks::for_skin([0.6, 0.4, 0.3])) {
                assert!(s.ring.len() >= 3);
                for p in &s.ring { assert!(p.x.is_finite() && p.y.is_finite() && p.x.abs() < 0.19 && p.y > -0.03 && p.y < 0.31, "{p:?}"); }
                assert!(s.rgb.iter().all(|c| *c <= 0.61), "house rule: no bright whites");
            }
        }
    }
}
