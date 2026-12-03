// hair — cut-paper hairstyles, generated. Hair lives in the head card's own
// frame (u across, v up from the head's brad; the head card spans about
// u -0.19..0.19, v -0.03..0.31), so it turns, tips and flops with the head,
// and the hat (drawn after the head) always sits on top of it.
//
// Three layers, so hair reads from the front and from behind:
//   behind — the hair mass seen from the front: drawn before any card, so the
//            body and head cover all but its silhouette (long hair spilling
//            past the shoulders, a mop's halo, pigtails);
//   front  — what lies over the face's edges: fringes, swoops, curly bangs,
//            locks framing the face, a kiss curl;
//   back   — seen from behind: the mass over the kraft head back, with
//            strands painted on for texture, braids and pigtails.
// Styles come from a seed; colours from a palette of the natural and the
// festive. Hanging hair sways a little with the wind and with time.

#![allow(dead_code)]

use crate::face::{ellipse, Stroke};
use crate::sim::{Rng, Vec2};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Front { Bare, Fringe, Swoop, CurlyBangs, SideLocks, KissCurl }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Back { Bald, Crop, Bob, Long, Mop, Pigtails, Braid }

/// Natural and festive hair colours (linear; nothing over the house limit).
pub const PALETTE: [[f32; 3]; 14] = [
    [0.030, 0.024, 0.030], [0.10, 0.050, 0.025], [0.25, 0.090, 0.030], [0.38, 0.080, 0.030],
    [0.55, 0.200, 0.050], [0.55, 0.420, 0.170], [0.38, 0.370, 0.330], [0.50, 0.500, 0.530],
    [0.55, 0.150, 0.350], [0.05, 0.350, 0.350], [0.25, 0.500, 0.350], [0.25, 0.100, 0.450],
    [0.10, 0.180, 0.550], [0.20, 0.120, 0.060],
];

#[derive(Clone, Debug)]
pub struct Hair {
    pub front: Front,
    pub back: Back,
    pub length: f32, // how far long styles hang below the head (card units)
    pub volume: f32, // how far the mass stands out from the head
    pub curl: f32,   // 0 straight .. 1 corkscrew (for the curly kinds and the flick)
    pub part: f32,   // -1 parted to the left .. 1 to the right
    pub color: [f32; 3],
    pub seed: u64, // the sway's phase and the fringe's raggedness
}

const TOP: f32 = 0.31;  // the head card's crown
const SIDE: f32 = 0.19; // its half width

pub const FRONTS: [(&str, Front); 6] = [("bare", Front::Bare), ("fringe", Front::Fringe), ("swoop", Front::Swoop),
    ("curly_bangs", Front::CurlyBangs), ("side_locks", Front::SideLocks), ("kiss_curl", Front::KissCurl)];
pub const BACKS: [(&str, Back); 7] = [("bald", Back::Bald), ("crop", Back::Crop), ("bob", Back::Bob), ("long", Back::Long),
    ("mop", Back::Mop), ("pigtails", Back::Pigtails), ("braid", Back::Braid)];

impl Hair {
    // roadmap: roll a style. Front and back kinds are drawn independently (any
    // fringe with any back), with Bare fronts a little rarer than the rest;
    // length, volume, curl and part are uniform in their ranges; the curly
    // kinds lean curl high. Colour: three in four natural, one in four festive.
    pub fn roll(seed: u64) -> Hair {
        let mut r = Rng::new(seed ^ 0x_4A12);
        let pick = |r: &mut Rng, n: usize| ((r.unit() * n as f32) as usize).min(n - 1);
        // fronts are mostly bare (hair shows best from behind: user, session 2);
        // braids are the favourite back; bald turns up now and then
        let front = [Front::Bare, Front::Bare, Front::Bare, Front::Bare, Front::Bare, Front::Bare, Front::Fringe, Front::Fringe,
                     Front::Swoop, Front::Swoop, Front::CurlyBangs, Front::SideLocks, Front::SideLocks, Front::KissCurl][pick(&mut r, 14)];
        let back = [Back::Bald, Back::Crop, Back::Crop, Back::Bob, Back::Bob, Back::Long, Back::Long, Back::Mop, Back::Mop,
                    Back::Pigtails, Back::Pigtails, Back::Braid, Back::Braid, Back::Braid][pick(&mut r, 14)];
        let curly = matches!(back, Back::Mop) || matches!(front, Front::CurlyBangs);
        let color = if r.unit() < 0.75 { PALETTE[[0, 1, 2, 3, 4, 5, 6, 7, 13][pick(&mut r, 9)]] } else { PALETTE[8 + pick(&mut r, 5)] };
        Hair {
            front, back,
            length: 0.15 + 0.15 * r.unit(), // down to mid-back at most (session 2: longer read as a brown door from behind)
            volume: 0.015 + 0.05 * r.unit(),
            curl: if curly { 0.6 + 0.4 * r.unit() } else { 0.5 * r.unit() },
            part: r.signed(),
            color, seed,
        }
    }

    fn shade(&self, k: f32) -> [f32; 3] { [(self.color[0] * k).min(0.6), (self.color[1] * k).min(0.6), (self.color[2] * k).min(0.6)] }
    fn hi(&self) -> [f32; 3] {
        let c = self.color;
        [(c[0] * 1.35 + 0.05).min(0.6), (c[1] * 1.35 + 0.05).min(0.6), (c[2] * 1.35 + 0.05).min(0.6)]
    }

    /// How far below v a point hangs, swayed: wind and a slow swing, growing with the drop.
    fn sway(&self, p: Vec2, t: f32, wind: f32) -> Vec2 {
        let drop = (0.14 - p.y).max(0.0);
        let k = 2.0 * drop * drop.min(0.25); // grows with the drop, but long ends swing, they don't whip
        let phase = (self.seed % 97) as f32;
        Vec2::new(p.x + k * (0.06 * (1.3 * t + phase).sin() + 0.25 * wind.clamp(-1.0, 1.0)), p.y)
    }

    // roadmap: the mass: a rounded slab around the head, `volume` wider all
    // round, from above the crown down to where the style ends (a crop stops
    // at the ears, a bob at the jaw, long hair below the shoulders, narrowing
    // as it hangs). A bob's ends flick outward; a mop is wider and rounder.
    fn mass(&self, t: f32, wind: f32) -> Vec<Vec2> {
        let vol = self.volume * if self.back == Back::Mop { 1.8 } else { 1.0 };
        let bottom = match self.back {
            Back::Bald => return Vec::new(),
            Back::Crop | Back::Pigtails | Back::Braid => 0.10,
            Back::Bob => 0.0,
            Back::Mop => 0.03,
            Back::Long => -self.length,
        };
        let (half, top) = (SIDE + vol, TOP + vol);
        let narrow = if self.back == Back::Long { 0.6 } else { 1.0 }; // long hair tapers as it hangs: a lock, not a slab
        let flick = if self.back == Back::Bob { 0.03 * (0.5 + self.curl) } else { 0.0 };
        let mut ring = Vec::new();
        for k in 0..=10 { // crown arc, right to left
            let a = PI * k as f32 / 10.0;
            ring.push(Vec2::new(half * a.cos(), top - 0.10 + 0.10 * a.sin()));
        }
        for k in 0..=6 { // left side down
            let f = k as f32 / 6.0;
            let v = top - 0.10 + (bottom - (top - 0.10)) * f;
            ring.push(Vec2::new(-half * (1.0 + (narrow - 1.0) * f) - flick * f * f, v));
        }
        for k in 0..=6 { // right side up
            let f = 1.0 - k as f32 / 6.0;
            let v = top - 0.10 + (bottom - (top - 0.10)) * f;
            ring.push(Vec2::new(half * (1.0 + (narrow - 1.0) * f) + flick * f * f, v));
        }
        ring.into_iter().map(|p| self.sway(p, t, wind)).collect()
    }

    /// Hair seen from the front, behind everything: the silhouette layer.
    pub fn behind(&self, t: f32, wind: f32) -> Vec<Stroke> {
        if self.back == Back::Bald { return Vec::new(); }
        let mut out = vec![Stroke { ring: self.mass(t, wind), rgb: self.shade(0.75), alpha: 1.0, strip: false }];
        out.extend(self.extras(t, wind, 0.75));
        if self.back == Back::Mop { out.extend(self.halo(t, 0.8)); }
        out
    }

    /// Hair seen from behind: the mass over the head's back, strands, extras.
    pub fn back_view(&self, t: f32, wind: f32) -> Vec<Stroke> {
        if self.back == Back::Bald { return Vec::new(); }
        let mut out = vec![Stroke { ring: self.mass(t, wind), rgb: self.color, alpha: 1.0, strip: false }];
        if self.back == Back::Mop { out.extend(self.halo(t, 1.0)); } else { out.extend(self.strands(t, wind)); }
        if self.back == Back::Braid { out.extend(self.braid(t, wind)); }
        out.extend(self.extras(t, wind, 1.0));
        out
    }

    // roadmap: strands for texture on the back: a fan of tapered ribbons from
    // just under the crown down the mass, in the highlight colour, curving a
    // little with curl and swaying with the rest.
    fn strands(&self, t: f32, wind: f32) -> Vec<Stroke> {
        let bottom = match self.back { Back::Long => -self.length + 0.04, Back::Bob => 0.03, _ => 0.13 };
        let n = 7;
        (0..n).map(|k| {
            let x0 = (k as f32 / (n - 1) as f32 * 2.0 - 1.0) * (SIDE * 0.85);
            let pts: Vec<Vec2> = (0..8).map(|j| {
                let f = j as f32 / 7.0;
                let v = TOP - 0.01 + (bottom - TOP) * f;
                let x = x0 * (1.0 + 0.15 * f) + self.curl * 0.03 * (f * 6.0 + k as f32).sin();
                self.sway(Vec2::new(x, v), t, wind)
            }).collect();
            Stroke { ring: taper(&pts, 0.016, 0.004), rgb: self.hi(), alpha: 0.85, strip: true }
        }).collect()
    }

    /// A mop's halo of curls round its edge.
    fn halo(&self, t: f32, k: f32) -> Vec<Stroke> {
        let r0 = 0.03 + 0.02 * self.curl;
        (0..11).map(|i| {
            let a = PI * (-0.15 + 1.3 * i as f32 / 10.0);
            let c = Vec2::new((SIDE + self.volume * 1.8) * a.cos(), TOP - 0.06 + (0.10 + self.volume) * a.sin());
            let wob = 0.004 * (2.0 * t + i as f32).sin();
            Stroke { ring: ellipse(c.add(Vec2::new(wob, 0.0)), r0, r0 * 0.9, 12), rgb: self.shade(k), alpha: 1.0, strip: false }
        }).collect()
    }

    // roadmap: pigtails: two bunches tied at the sides, hanging and swinging,
    // each a tapered ribbon (curled if curly) with a tie at its top. Shared by
    // the front's behind layer and the back view.
    fn extras(&self, t: f32, wind: f32, k: f32) -> Vec<Stroke> {
        if self.back != Back::Pigtails { return Vec::new(); }
        let mut out = Vec::new();
        for side in [-1.0f32, 1.0] {
            let root = Vec2::new(side * (SIDE + 0.01), 0.12);
            let pts: Vec<Vec2> = (0..10).map(|j| {
                let f = j as f32 / 9.0;
                let curl = self.curl * 0.04 * (f * 8.0).sin() * f;
                self.sway(Vec2::new(root.x + side * (0.05 * f + curl), root.y - (0.12 + self.length) * f), t, wind)
            }).collect();
            out.push(Stroke { ring: taper(&pts, 0.06, 0.02), rgb: self.shade(k), alpha: 1.0, strip: true });
            out.push(Stroke { ring: ellipse(root, 0.018, 0.014, 10), rgb: [0.45, 0.05, 0.08], alpha: 1.0, strip: false }); // the tie
        }
        out
    }

    // roadmap: a braid down the back: lobes spaced closer than their own
    // height, so they overlap like a plait, alternating left and right and
    // light and dark, narrowing toward the end, finished with a tie and a
    // small tuft. It swings with the rest.
    fn braid(&self, t: f32, wind: f32) -> Vec<Stroke> {
        let total = 0.14 + self.length;
        let n = (total / 0.03).ceil() as usize;
        let mut out = Vec::new();
        let mut end = Vec2::new(0.0, 0.0);
        for i in 0..n {
            let f = i as f32 / n as f32;
            let c = self.sway(Vec2::new(0.0, 0.11 - total * f), t, wind);
            let w = 0.034 * (1.0 - 0.35 * f);
            let side = if i % 2 == 0 { -0.3 * w } else { 0.3 * w };
            out.push(Stroke { ring: ellipse(c.add(Vec2::new(side, 0.0)), w, 0.024, 12), rgb: if i % 2 == 0 { self.color } else { self.hi() }, alpha: 1.0, strip: false });
            end = c;
        }
        let tuft: Vec<Vec2> = (0..5).map(|j| end.add(Vec2::new(0.0, -0.012 * j as f32))).collect();
        out.push(Stroke { ring: taper(&tuft, 0.03, 0.045), rgb: self.color, alpha: 1.0, strip: true });
        out.push(Stroke { ring: ellipse(end.add(Vec2::new(0.0, 0.004)), 0.02, 0.01, 10), rgb: [0.45, 0.05, 0.08], alpha: 1.0, strip: false });
        out
    }

    // roadmap: the front layer, over the face's edges. Every kind keeps clear
    // of the eyes (u inside +-0.11 stays above the brows, v 0.235):
    //   Fringe: a row of tapered strands hanging from under the brim to the brow;
    //   Swoop: one broad tapered band sweeping from the parting across the
    //     forehead and down past the temple on the other side;
    //   CurlyBangs: a row of small curls along the brim;
    //   SideLocks: strands framing the face, hanging past the cheeks;
    //   KissCurl: one spiral on the forehead, toward the parting side.
    pub fn front_view(&self, t: f32, wind: f32) -> Vec<Stroke> {
        let mut out = Vec::new();
        let edge = |out: &mut Vec<Stroke>, me: &Hair| { // a thin band of hair along the crown, under the brim, for every kind but Bare
            let pts: Vec<Vec2> = (0..=10).map(|k| { let a = PI * k as f32 / 10.0; Vec2::new(SIDE * 1.02 * a.cos(), TOP - 0.07 + 0.08 * a.sin()) }).collect();
            out.push(Stroke { ring: taper(&pts, 0.035, 0.035), rgb: me.color, alpha: 1.0, strip: true });
        };
        match self.front {
            Front::Bare => if self.back != Back::Bald { // just a hairline peeking from under the brim
                let pts: Vec<Vec2> = (0..=10).map(|k| { let a = PI * k as f32 / 10.0; Vec2::new(SIDE * 1.0 * a.cos(), TOP - 0.05 + 0.06 * a.sin()) }).collect();
                out.push(Stroke { ring: taper(&pts, 0.022, 0.022), rgb: self.color, alpha: 1.0, strip: true });
            }
            Front::Fringe => {
                edge(&mut out, self);
                for k in 0..9 {
                    let x = (k as f32 / 8.0 * 2.0 - 1.0) * SIDE * 0.95;
                    let len = 0.025 + 0.01 * ((k * 7 + self.seed as usize) % 3) as f32; // always above the brows: they carry the face
                    let pts: Vec<Vec2> = (0..5).map(|j| { let f = j as f32 / 4.0; Vec2::new(x + 0.01 * self.part * f, TOP - 0.03 - len * f) }).collect();
                    out.push(Stroke { ring: taper(&pts, 0.045, 0.008), rgb: self.color, alpha: 1.0, strip: true });
                }
            }
            Front::Swoop => {
                edge(&mut out, self);
                let s = if self.part >= 0.0 { 1.0 } else { -1.0 };
                let pts: Vec<Vec2> = (0..12).map(|j| {
                    let f = j as f32 / 11.0;
                    let x = s * (0.10 - 0.30 * f);
                    let v = TOP - 0.02 - 0.03 * f - 0.09 * (f - 0.6).max(0.0) * 2.5;
                    self.sway(Vec2::new(x, v), t, wind)
                }).collect();
                out.push(Stroke { ring: taper(&pts, 0.07, 0.012), rgb: self.color, alpha: 1.0, strip: true });
                out.push(Stroke { ring: taper(&pts.iter().map(|p| p.add(Vec2::new(0.0, 0.012))).collect::<Vec<_>>(), 0.018, 0.003), rgb: self.hi(), alpha: 0.8, strip: true });
            }
            Front::CurlyBangs => {
                edge(&mut out, self);
                for k in 0..7 {
                    let x = (k as f32 / 6.0 * 2.0 - 1.0) * SIDE * 0.9;
                    out.push(Stroke { ring: spiral(Vec2::new(x, TOP - 0.04), 0.02 + 0.006 * self.curl, 0.009, k as f32), rgb: self.color, alpha: 1.0, strip: true });
                }
            }
            Front::SideLocks => {
                edge(&mut out, self);
                for side in [-1.0f32, 1.0] {
                    for j in 0..3 {
                        let x0 = side * (SIDE - 0.015 - 0.022 * j as f32);
                        let pts: Vec<Vec2> = (0..8).map(|i| {
                            let f = i as f32 / 7.0;
                            self.sway(Vec2::new(x0 + side * 0.01 * f, TOP - 0.04 - (0.20 + 0.3 * self.length.min(0.3)) * f), t, wind)
                        }).collect();
                        out.push(Stroke { ring: taper(&pts, 0.032, 0.006), rgb: if j == 1 { self.hi() } else { self.color }, alpha: 1.0, strip: true });
                    }
                }
            }
            Front::KissCurl => {
                edge(&mut out, self);
                let s = if self.part >= 0.0 { 1.0 } else { -1.0 };
                out.push(Stroke { ring: spiral(Vec2::new(s * 0.04, TOP - 0.045), 0.024, 0.01, 0.0), rgb: self.color, alpha: 1.0, strip: true });
            }
        }
        out
    }
}

/// A ribbon along `pts` tapering from w0 to w1, as a band (first half out, second back).
pub fn taper(pts: &[Vec2], w0: f32, w1: f32) -> Vec<Vec2> {
    let n = pts.len();
    let (mut l, mut r) = (Vec::with_capacity(n), Vec::with_capacity(n));
    for i in 0..n {
        let f = i as f32 / (n - 1).max(1) as f32;
        let t = pts[(i + 1).min(n - 1)].sub(pts[i.saturating_sub(1)]).norm();
        let off = t.perp().scale(0.5 * (w0 + (w1 - w0) * f));
        l.push(pts[i].add(off));
        r.push(pts[i].sub(off));
    }
    r.reverse();
    l.extend(r);
    l
}

/// A curl: a spiral from radius r0 inward, two and a half turns, as a tapering band.
fn spiral(c: Vec2, r0: f32, w: f32, phase: f32) -> Vec<Vec2> {
    let pts: Vec<Vec2> = (0..24).map(|j| {
        let f = j as f32 / 23.0;
        let a = phase + 2.5 * TAU * f;
        let r = r0 * (1.0 - 0.8 * f);
        Vec2::new(c.x + r * a.cos(), c.y + r * a.sin())
    }).collect();
    taper(&pts, w, w * 0.3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_style_rolls_and_draws_finite_and_none_hides_the_eyes() {
        let (mut fronts, mut backs) = (Vec::new(), Vec::new());
        for seed in 0..300 {
            let h = Hair::roll(seed);
            if !fronts.contains(&h.front) { fronts.push(h.front); }
            if !backs.contains(&h.back) { backs.push(h.back); }
            for t in [0.0, 1.7] {
                for s in h.front_view(t, 0.3).iter().chain(h.behind(t, 0.3).iter()).chain(h.back_view(t, -0.3).iter()) {
                    assert!(s.ring.iter().all(|p| p.x.is_finite() && p.y.is_finite() && p.x.abs() < 0.6 && p.y > -1.0 && p.y < 0.6), "{:?} {:?}: {:?}", h.front, h.back, s.ring.iter().find(|p| !(p.x.abs() < 0.6 && p.y > -1.0 && p.y < 0.6)));
                    assert!(s.rgb.iter().all(|c| *c <= 0.61), "house rule");
                }
                // the eyes and brows (u within 0.10, v 0.11..0.225) stay uncovered by the front layer
                for s in h.front_view(t, 0.0) {
                    for p in &s.ring {
                        assert!(!(p.x.abs() < 0.10 && p.y > 0.11 && p.y < 0.225), "{:?} {:?} covers an eye at {p:?}", h.front, h.back);
                    }
                }
            }
        }
        assert_eq!(fronts.len(), 6, "every front kind turns up");
        assert_eq!(backs.len(), 7, "every back kind turns up, bald included");
    }

    #[test]
    fn long_hair_hangs_below_the_head_and_sways_in_the_wind() {
        let mut h = Hair::roll(1);
        h.back = Back::Long;
        h.length = 0.4;
        let m = h.mass(0.0, 0.0);
        assert!(m.iter().any(|p| p.y < -0.3));
        let calm = h.mass(0.0, 0.0);
        let windy = h.mass(0.0, 0.8);
        let low = |r: &[Vec2]| r.iter().filter(|p| p.y < -0.2).map(|p| p.x).sum::<f32>();
        assert!(low(&windy) > low(&calm), "the ends blow downwind");
    }
}
