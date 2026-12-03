// pulp::temper — the heart screen's lower half: safe, and the temperament.
//
// (User, session 3: "pet the bear glyph for safe or just a bear with a chest
// heart?"; then "the bear safe icon should switch between heart and fearsome
// bear I think to indicate state with some clarity".) One big chip: a red
// heart while the elf is safe (bears pass it by, deer leap clear), the
// fearsome bear while it's fair game; a tap flips it. Beside it the mood pad:
// the resting mood's pleasure across (a grump's face at the left, a sunny one
// at the right) and its arousal up (dozy at the foot, twitchy at the top), the
// elf's own mood a dot to drag. Then four sliders, each with a little face or
// mark at either end: meek to bossy, how hard things land, how long to get
// over them, and whether another's misfortune is funny or worrying.

use super::keybox::rounded;
use super::palette::{self, Slider};
use super::designer::Rect;
use crate::design::ElfDesign;
use crate::draw::{GpuVertex, VertexBuffers};
use crate::emblem::Emblem;
use crate::genome::{EG, ELF_GENES};
use crate::sim::Vec2;

const C_CHIP: [f32; 4] = [0.04, 0.05, 0.09, 0.92];
const C_CHIP_RIM: [f32; 4] = [0.30, 0.34, 0.44, 0.95];
const C_LIT: [f32; 4] = [1.00, 0.66, 0.18, 1.0];
const C_ICON: [f32; 4] = [0.80, 0.78, 0.72, 0.9];
const C_PAD: [f32; 4] = [0.07, 0.08, 0.13, 0.95];
const SAFE_RED: [f32; 4] = [0.78, 0.06, 0.10, 1.0];
const BEAR_INK: [f32; 4] = [0.90, 0.86, 0.76, 1.0];

/// The sliders, top to bottom.
const GENES: [EG; 4] = [EG::RestD, EG::Swing, EG::Settle, EG::Kindly];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Knob { Pad, Slider(usize) }

struct Layout { safe: Rect, pad: Rect, sliders: [Slider; 4] }

#[derive(Default)]
pub struct Temper { held: Option<Knob> }

fn share(g: EG, v: f32) -> f32 { let s = &ELF_GENES[g as usize]; (v - s.lo) / (s.hi - s.lo) }
fn value(g: EG, t: f32) -> f32 { let s = &ELF_GENES[g as usize]; s.lo + (s.hi - s.lo) * t.clamp(0.0, 1.0) }

impl Temper {
    // roadmap: the panel's left third holds the safe chip over the mood pad
    // (both square, as big as fits); the rest, the four sliders down its
    // height with room for their pictures.
    fn layout(&self, t: Rect) -> Layout {
        let pad = 0.03;
        let (x0, x1, y0, y1) = (t.c.x - t.h.x + pad, t.c.x + t.h.x - pad, t.c.y - t.h.y + pad, t.c.y + t.h.y - pad);
        let (w, h) = (x1 - x0, y1 - y0);
        let chip = (0.15 * h).min(0.08);
        let safe = Rect { c: Vec2::new(x0 + chip, y1 - chip), h: Vec2::new(chip, chip) };
        let side = (0.36 * w).min(h - 2.0 * chip - 0.04) * 0.5;
        let pc = Vec2::new(x0 + 2.0 * chip + 0.06 + side, y0 + 0.5 * h);
        let pad_r = Rect { c: pc, h: Vec2::new(side, side) };
        let sx0 = pc.x + side + 0.12;
        let half = (0.5 * (x1 - sx0) - 0.08).max(0.05);
        let sliders = std::array::from_fn(|k| Slider { c: Vec2::new(sx0 + 0.06 + half, y1 - h * (k as f32 + 0.5) / 4.0), half });
        Layout { safe, pad: pad_r, sliders }
    }

    /// A press: the safe chip flips; the pad and the sliders are taken and set where pressed.
    pub fn grab(&mut self, p: Vec2, t: Rect, d: &ElfDesign) -> (bool, Option<ElfDesign>) {
        let l = self.layout(t);
        if l.safe.has(p) { let mut e = d.clone(); e.safe = !d.safe; return (true, Some(e)); }
        let knob = if l.pad.has(p) { Some(Knob::Pad) } else { l.sliders.iter().position(|s| s.has(p)).map(Knob::Slider) };
        let Some(knob) = knob else { return (false, None) };
        self.held = Some(knob);
        (true, self.turn(knob, p, &l, d))
    }

    pub fn drag(&mut self, p: Vec2, t: Rect, d: &ElfDesign) -> Option<ElfDesign> {
        let k = self.held?;
        self.turn(k, p, &self.layout(t), d)
    }

    pub fn let_go(&mut self) { self.held = None; }
    pub fn holding(&self) -> bool { self.held.is_some() }

    fn turn(&self, k: Knob, p: Vec2, l: &Layout, d: &ElfDesign) -> Option<ElfDesign> {
        let mut e = d.clone();
        match k {
            Knob::Pad => {
                let u = (p.sub(l.pad.c.sub(l.pad.h))).mul(Vec2::new(0.5 / l.pad.h.x, 0.5 / l.pad.h.y));
                e.genome.set_index(EG::RestP as usize, value(EG::RestP, u.x));
                e.genome.set_index(EG::RestA as usize, value(EG::RestA, u.y));
            }
            Knob::Slider(i) => {
                let s = &l.sliders[i];
                e.genome.set_index(GENES[i] as usize, value(GENES[i], (p.x - (s.c.x - s.half)) / (2.0 * s.half)));
            }
        }
        Some(e)
    }

    // roadmap: the safe chip framed, lit while safe, showing the big red
    // heart or the fearsome bear. The pad: a dark square with a faint cross
    // at the genes' homes, a face at each edge's middle (grump and sunny
    // across, dozy and twitchy up), the mood a lit dot. The sliders with
    // their homes notched and a picture at either end.
    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, a: f32, t: Rect, d: &ElfDesign) {
        let l = self.layout(t);
        let r = l.safe;
        rounded(geo, a, r.c, r.h, r.h.x * 0.25, if d.safe { C_LIT } else { C_CHIP_RIM });
        rounded(geo, a, r.c, r.h.scale(0.88), r.h.x * 0.2, C_CHIP);
        let (em, col) = if d.safe { (Emblem::Heart, SAFE_RED) } else { (Emblem::Bear, BEAR_INK) };
        em.draw(geo, a, &|q| Some(r.c.add(q.scale(1.4 * r.h.x))), col);
        // the pad
        let p = l.pad;
        rounded(geo, a, p.c, p.h.add(Vec2::new(0.008, 0.008)), 0.02, C_CHIP_RIM);
        rounded(geo, a, p.c, p.h, 0.016, C_PAD);
        let at = |x: f32, y: f32| p.c.sub(p.h).add(Vec2::new(2.0 * p.h.x * x, 2.0 * p.h.y * y));
        let home = at(share(EG::RestP, ELF_GENES[EG::RestP as usize].home), share(EG::RestA, ELF_GENES[EG::RestA as usize].home));
        palette::stroke(geo, a, Vec2::new(p.c.x - p.h.x, home.y), Vec2::new(p.c.x + p.h.x, home.y), 0.003, [C_ICON[0], C_ICON[1], C_ICON[2], 0.25]);
        palette::stroke(geo, a, Vec2::new(home.x, p.c.y - p.h.y), Vec2::new(home.x, p.c.y + p.h.y), 0.003, [C_ICON[0], C_ICON[1], C_ICON[2], 0.25]);
        let f = 0.16 * p.h.x.min(p.h.y);
        face(geo, a, at(0.0, 0.5).add(Vec2::new(-1.6 * f, 0.0)), f, -1.0, 0.0);
        face(geo, a, at(1.0, 0.5).add(Vec2::new(1.6 * f, 0.0)), f, 1.0, 0.0);
        face(geo, a, at(0.5, 0.0).add(Vec2::new(0.0, -1.6 * f)), f, 0.0, -1.0);
        face(geo, a, at(0.5, 1.0).add(Vec2::new(0.0, 1.6 * f)), f, 0.0, 1.0);
        let m = at(share(EG::RestP, d.genome.get(EG::RestP)), share(EG::RestA, d.genome.get(EG::RestA)));
        palette::disk(geo, a, m, 0.026, [0.04, 0.05, 0.03, 0.95]);
        palette::disk(geo, a, m, 0.019, if self.held == Some(Knob::Pad) { C_LIT } else { [0.93, 0.90, 0.80, 0.95] });
        // the sliders
        let e = 0.03;
        for (k, s) in l.sliders.iter().enumerate() {
            let g = GENES[k];
            s.draw(geo, a, share(g, d.genome.get(g)), Some(share(g, ELF_GENES[g as usize].home)), self.held == Some(Knob::Slider(k)));
            icon(geo, a, g, 0.0, s.point(0.0).sub(Vec2::new(2.2 * e, 0.0)), e);
            icon(geo, a, g, 1.0, s.point(1.0).add(Vec2::new(2.2 * e, 0.0)), e);
        }
    }
}

// roadmap: a little face: a ring, two eyes and a mouth. `mood` -1..1 turns
// the mouth from a frown to a smile; `wake` -1..1 shuts the eyes to lines
// (dozy) or opens them wide (twitchy), with brows up.
fn face(geo: &mut VertexBuffers<GpuVertex, u32>, a: f32, c: Vec2, r: f32, mood: f32, wake: f32) {
    let ink = C_ICON;
    let n = 20;
    for j in 0..n {
        let (t0, t1) = (std::f32::consts::TAU * j as f32 / n as f32, std::f32::consts::TAU * (j + 1) as f32 / n as f32);
        palette::stroke(geo, a, c.add(Vec2::new(t0.cos(), t0.sin()).scale(r)), c.add(Vec2::new(t1.cos(), t1.sin()).scale(r)), 0.14 * r, ink);
    }
    for s in [-1.0f32, 1.0] {
        let eye = c.add(Vec2::new(0.38 * s * r, 0.2 * r));
        if wake < -0.5 { palette::stroke(geo, a, eye.sub(Vec2::new(0.16 * r, 0.0)), eye.add(Vec2::new(0.16 * r, 0.0)), 0.12 * r, ink) }
        else { palette::disk(geo, a, eye, (0.1 + 0.07 * wake.max(0.0)) * r, ink) }
        if wake > 0.5 { palette::stroke(geo, a, eye.add(Vec2::new(-0.18 * r, 0.3 * r)), eye.add(Vec2::new(0.18 * r, 0.36 * r)), 0.1 * r, ink) }
    }
    let m = 6;
    for j in 0..m {
        let at = |u: f32| c.add(Vec2::new((-0.4 + 0.8 * u) * r, -0.35 * r - mood * 0.25 * r * (1.0 - (2.0 * u - 1.0).powi(2))));
        palette::stroke(geo, a, at(j as f32 / m as f32), at((j + 1) as f32 / m as f32), 0.12 * r, ink);
    }
}

// roadmap: the sliders' end pictures. Meek to bossy: a small face looking
// down, a big one with its chin up. How hard things land: a small ripple, a
// big splash. How long to get over them: a short tail, a long one. Funny to
// worrying: a laughing face, a worried one.
fn icon(geo: &mut VertexBuffers<GpuVertex, u32>, a: f32, g: EG, end: f32, c: Vec2, e: f32) {
    let ink = C_ICON;
    match g {
        EG::RestD => face(geo, a, c, e * (0.6 + 0.5 * end), 0.0, 0.0),
        EG::Swing => {
            let n = 14;
            for j in 0..n {
                let at = |u: f32| c.add(Vec2::new(-e + 2.0 * e * u, (0.2 + 0.7 * end) * e * (u * 3.0 * std::f32::consts::TAU).sin() * (1.0 - u)));
                palette::stroke(geo, a, at(j as f32 / n as f32), at((j + 1) as f32 / n as f32), 0.2 * e, ink);
            }
        }
        EG::Settle => {
            palette::disk(geo, a, c.sub(Vec2::new(0.6 * e, 0.0)), 0.25 * e, ink);
            palette::stroke(geo, a, c.sub(Vec2::new(0.6 * e, 0.0)), c.add(Vec2::new(-0.6 * e + (0.4 + 1.4 * end) * e, 0.0)), 0.16 * e, ink);
        }
        _ => face(geo, a, c, 0.85 * e, 1.0 - 2.0 * end, end),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_flips_and_the_pad_sets_both_moods() {
        let d = ElfDesign::roll(3, 1.0);
        let t = Rect { c: Vec2::new(0.8, -0.4), h: Vec2::new(0.85, 0.35) };
        let mut tm = Temper::default();
        let l = tm.layout(t);
        let (_, e) = tm.grab(l.safe.c, t, &d);
        assert_eq!(e.unwrap().safe, !d.safe, "a tap flips safe");
        let corner = l.pad.c.add(l.pad.h); // top right: sunny and twitchy
        let (_, e) = tm.grab(corner, t, &d);
        let e = e.unwrap();
        assert!((e.genome.get(EG::RestP) - ELF_GENES[EG::RestP as usize].hi).abs() < 1e-4);
        assert!((e.genome.get(EG::RestA) - ELF_GENES[EG::RestA as usize].hi).abs() < 1e-4);
        tm.let_go();
        let (_, e) = tm.grab(l.sliders[3].point(0.0), t, &d);
        assert!((e.unwrap().genome.get(EG::Kindly) - ELF_GENES[EG::Kindly as usize].lo).abs() < 1e-4, "funny end");
        let inside = |c: Vec2, h: Vec2| (c.x - t.c.x).abs() + h.x <= t.h.x + 1e-3 && (c.y - t.c.y).abs() + h.y <= t.h.y + 1e-3;
        assert!(inside(l.safe.c, l.safe.h) && inside(l.pad.c, l.pad.h));
        for s in &l.sliders { assert!(inside(s.c, Vec2::new(s.half + 0.09, 0.0)), "a slider and its pictures"); }
    }
}
