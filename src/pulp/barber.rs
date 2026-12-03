// pulp::barber — the designer's head screen: skin, hair and the head's cut.
//
// (User, session 3: "Hair style and color, skin color and matching flannels
// is the closest anyone is going to get to making grandma look like she got
// run over by a reindeer"; Miis are not the goal: no beards, no noses.) It
// fills the tools panel beside the head's glass. Top: the skin tones, each
// shown as it would be worn (with the elf's tint), and the tint disc (white
// in the middle: no tint; out toward a hue: more of it). Then a row of glasses
// on this elf's own head wearing each front style, and a row from behind
// wearing each back style. Along the bottom: the hair colour wheel and its
// lightness lane, and the sliders: head size, round to square, hair length,
// volume, curl and parting, each end a small picture of that end.
//
// Headless like the loom: lays out, draws, says what's under a point, and turns
// a hand's movement into a new design. The designer owns it, hands it the elf
// as shown, and lends it a way to draw a glass on any version of the elf.

use super::keybox::rounded;
use super::oklch::Lch;
use super::palette::{self, Lanes, Slider, Wheel};
use super::designer::Rect;
use crate::design::{ElfDesign, SKINS};
use crate::draw::{GpuVertex, VertexBuffers};
use crate::genome::{EG, ELF_GENES};
use crate::hair::{BACKS, FRONTS};
use crate::sim::Vec2;
use std::f32::consts::TAU;

const C_CHIP: [f32; 4] = [0.04, 0.05, 0.09, 0.92];
const C_CHIP_RIM: [f32; 4] = [0.30, 0.34, 0.44, 0.95];
const C_LIT: [f32; 4] = [1.00, 0.66, 0.18, 1.0];
const C_ICON: [f32; 4] = [0.80, 0.78, 0.72, 0.9];
const CAP: f32 = 0.61;
const TINT_SHOW_C: f32 = 0.10; // the tint disc's rim: how colourful its painted hues are (a pale wheel, white in the middle)

/// A glass on some version of the elf: (buffer, elf, centre, radius, seen from behind).
pub type Glass<'a> = &'a dyn Fn(&mut VertexBuffers<GpuVertex, u32>, &ElfDesign, Vec2, f32, bool);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Knob { Tint, HairTack, HairLane, Slider(usize) }

/// The six sliders, in order: what each moves and its range.
#[derive(Clone, Copy)]
enum Dial { Gene(EG), Length, Volume, Curl, Part }
const DIALS: [Dial; 6] = [Dial::Gene(EG::Head), Dial::Gene(EG::HeadSquare), Dial::Length, Dial::Volume, Dial::Curl, Dial::Part];

impl Dial {
    fn range(self) -> (f32, f32) {
        match self {
            Dial::Gene(g) => (ELF_GENES[g as usize].lo, ELF_GENES[g as usize].hi),
            Dial::Length => (0.10, 0.35), Dial::Volume => (0.0, 0.08), Dial::Curl => (0.0, 1.0), Dial::Part => (-1.0, 1.0),
        }
    }
    fn get(self, d: &ElfDesign) -> f32 {
        match self { Dial::Gene(g) => d.genome.get(g), Dial::Length => d.hair.length, Dial::Volume => d.hair.volume, Dial::Curl => d.hair.curl, Dial::Part => d.hair.part }
    }
    fn set(self, d: &mut ElfDesign, v: f32) {
        let (lo, hi) = self.range();
        let v = v.clamp(lo, hi);
        match self { Dial::Gene(g) => d.genome.set_index(g as usize, v), Dial::Length => d.hair.length = v, Dial::Volume => d.hair.volume = v, Dial::Curl => d.hair.curl = v, Dial::Part => d.hair.part = v }
    }
}

struct Layout { skins: Vec<Rect>, tint: (Vec2, f32), fronts: Vec<(Vec2, f32)>, backs: Vec<(Vec2, f32)>, wheel: Wheel, lane: Lanes, sliders: [Slider; 6] }

#[derive(Default)]
pub struct Barber { held: Option<Knob> }

fn capped(c: [f32; 3]) -> [f32; 3] {
    let top = c[0].max(c[1]).max(c[2]);
    if top > CAP { c.map(|x| (x * CAP / top).max(0.0)) } else { c.map(|x| x.max(0.0)) }
}

impl Barber {
    // roadmap: the panel top to bottom in shares of its height: the skin row,
    // the fronts' row, the backs' row (each a row of round glasses as big as
    // the width allows), then the bottom block: the wheel and its lane on the
    // left, the six sliders stacked on the right.
    fn layout(&self, t: Rect) -> Layout {
        let pad = 0.03;
        let (x0, x1, y1) = (t.c.x - t.h.x + pad, t.c.x + t.h.x - pad, t.c.y + t.h.y - pad);
        let w = x1 - x0;
        let height = 2.0 * t.h.y - 2.0 * pad;
        let row = (0.15 * height).min(w / 9.5);
        let ch = 0.42 * row;
        let skins = (0..SKINS.len()).map(|k| Rect { c: Vec2::new(x0 + ch + k as f32 * 2.3 * ch, y1 - 0.5 * row), h: Vec2::new(ch, ch) }).collect();
        let tint = (Vec2::new(x1 - 0.5 * row, y1 - 0.5 * row), 0.48 * row);
        let glasses = |n: usize, y: f32| {
            let r = (0.46 * row).min(0.5 * w / n as f32 * 0.9);
            (0..n).map(|k| (Vec2::new(x0 + w * (k as f32 + 0.5) / n as f32, y), r)).collect::<Vec<_>>()
        };
        let fronts = glasses(FRONTS.len(), y1 - 1.55 * row);
        let backs = glasses(BACKS.len(), y1 - 2.6 * row);
        let top = y1 - 3.2 * row;
        let bot = t.c.y - t.h.y + pad;
        let bh = top - bot;
        let wheel = Wheel::fit(Vec2::new(x0 + 0.20 * w, bot + 0.5 * bh), Vec2::new(0.19 * w, 0.46 * bh));
        let lane = Lanes { c: Vec2::new(x0 + 0.44 * w, bot + 0.5 * bh), h: Vec2::new(0.035 * w, 0.42 * bh), n: 1 };
        let sliders = std::array::from_fn(|k| Slider { c: Vec2::new(x0 + 0.76 * w, top - bh * (k as f32 + 0.5) / 6.0), half: 0.16 * w });
        Layout { skins, tint, fronts, backs, wheel, lane, sliders }
    }

    // roadmap: a press. A skin chip sets the skin; the tint disc, the hair
    // tack, the lane and the sliders are taken and moved at once (a tap sets
    // them there); a style glass sets that front or back. Returns whether
    // anything was taken, and the elf if it changed.
    /// The pointer pressed at `p` on the head screen's tools panel `t`.
    pub fn grab(&mut self, p: Vec2, t: Rect, d: &ElfDesign) -> (bool, Option<ElfDesign>) {
        let l = self.layout(t);
        let mut e = d.clone();
        if let Some(k) = l.skins.iter().position(|r| r.has(p)) { e.skin = SKINS[k]; return (true, Some(e)); }
        if let Some(k) = l.fronts.iter().position(|(c, r)| p.sub(*c).len() <= *r) { e.hair.front = FRONTS[k].1; return (true, Some(e)); }
        if let Some(k) = l.backs.iter().position(|(c, r)| p.sub(*c).len() <= *r) { e.hair.back = BACKS[k].1; return (true, Some(e)); }
        let knob = if p.sub(l.tint.0).len() <= l.tint.1 * 1.1 { Some(Knob::Tint) }
            else if l.lane.lane_at(p).is_some() { Some(Knob::HairLane) }
            else if p.sub(l.wheel.c).len() <= l.wheel.r * 1.05 { Some(Knob::HairTack) }
            else { l.sliders.iter().position(|s| s.has(p)).map(Knob::Slider) };
        let Some(knob) = knob else { return (false, None) };
        self.held = Some(knob);
        (true, self.turn(knob, p, &l, d))
    }

    /// The pointer moved: a held knob follows. The elf, if it changed.
    pub fn drag(&mut self, p: Vec2, t: Rect, d: &ElfDesign) -> Option<ElfDesign> {
        let knob = self.held?;
        self.turn(knob, p, &self.layout(t), d)
    }

    pub fn let_go(&mut self) { self.held = None; }
    pub fn holding(&self) -> bool { self.held.is_some() }

    // roadmap: the tint: the pointer's angle round the disc is the hue, its
    // distance out (as a share of the radius) the strength; near the middle
    // (under a tenth) it's no tint at all. The hair: the wheel's hue and
    // chroma at the hair's own lightness, or the lane's lightness at its hue;
    // under the house ceiling. A slider: its share along, onto its range.
    fn turn(&self, knob: Knob, p: Vec2, l: &Layout, d: &ElfDesign) -> Option<ElfDesign> {
        let mut e = d.clone();
        match knob {
            Knob::Tint => {
                let v = p.sub(l.tint.0);
                let s = (v.len() / l.tint.1).min(1.0);
                e.skin_tint = (s >= 0.1).then(|| (v.y.atan2(v.x).rem_euclid(TAU), s));
            }
            Knob::HairTack => e.hair.color = capped(l.wheel.colour_at(p, Lch::of(d.hair.color).l).rgb()),
            Knob::HairLane => { let c = Lch::of(d.hair.color); e.hair.color = capped(Lch { l: l.lane.l_at(p.y), ..c }.into_gamut().rgb()) }
            Knob::Slider(k) => {
                let s = &l.sliders[k];
                let t = ((p.x - (s.c.x - s.half)) / (2.0 * s.half)).clamp(0.0, 1.0);
                let (lo, hi) = DIALS[k].range();
                DIALS[k].set(&mut e, lo + (hi - lo) * t);
            }
        }
        Some(e)
    }

    // roadmap: draw as laid out. Skin chips: a disc of each tone as it would
    // be worn (the elf's tint on it), the current one ringed lit. The tint
    // disc: a pale hue wheel, white in the middle, its tack where the tint is.
    // Style glasses: this elf wearing each style (fronts facing us, backs
    // from behind), the current one's rim lit. The hair wheel and lane, a tack
    // and a bar. The sliders, each with a tiny picture at either end.
    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, a: f32, t: Rect, d: &ElfDesign, glass: Glass) {
        let l = self.layout(t);
        for (k, r) in l.skins.iter().enumerate() {
            let mut e = d.clone();
            e.skin = SKINS[k];
            let c = e.skin_shown();
            rounded(geo, a, r.c, r.h, r.h.x * 0.3, if d.skin == SKINS[k] { C_LIT } else { C_CHIP_RIM });
            rounded(geo, a, r.c, r.h.scale(0.86), r.h.x * 0.25, C_CHIP);
            palette::disk(geo, a, r.c, 0.66 * r.h.x, [c[0], c[1], c[2], 1.0]);
        }
        // the tint disc: rings out from white
        let (tc, tr) = l.tint;
        let rings = 5;
        let hues = 36;
        let at = |k: usize, ring: usize| {
            let (h, s) = (TAU * k as f32 / hues as f32, ring as f32 / rings as f32);
            let col = Lch { l: 0.93 - 0.08 * s, c: TINT_SHOW_C * s, h }.into_gamut().rgb();
            (tc.add(Vec2::new(h.cos(), h.sin()).scale(tr * s)), [col[0], col[1], col[2], 1.0])
        };
        palette::disk(geo, a, tc, tr * 1.08, [0.04, 0.05, 0.03, 0.95]);
        for k in 0..hues {
            for ring in 0..rings {
                let (p00, c00) = at(k, ring); let (p10, c10) = at(k + 1, ring);
                let (p01, c01) = at(k, ring + 1); let (p11, c11) = at(k + 1, ring + 1);
                let i = geo.vertices.len() as u32;
                for (p, c) in [(p00, c00), (p10, c10), (p11, c11), (p01, c01)] { geo.vertices.push(GpuVertex::flat([p.x / a, p.y], c)); }
                geo.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
            }
        }
        let tip = d.skin_tint.map_or(tc, |(h, s)| tc.add(Vec2::new(h.cos(), h.sin()).scale(tr * s)));
        palette::tack(geo, a, tip, 0.010, self.held == Some(Knob::Tint));
        // the style glasses
        for (k, (c, r)) in l.fronts.iter().enumerate() {
            let mut e = d.clone();
            e.hair.front = FRONTS[k].1;
            glass(geo, &e, *c, *r, false);
            if d.hair.front == FRONTS[k].1 { palette::ring(geo, a, *c, *r + 0.006, 0.008, C_LIT); }
        }
        for (k, (c, r)) in l.backs.iter().enumerate() {
            let mut e = d.clone();
            e.hair.back = BACKS[k].1;
            glass(geo, &e, *c, *r, true);
            if d.hair.back == BACKS[k].1 { palette::ring(geo, a, *c, *r + 0.006, 0.008, C_LIT); }
        }
        // the hair's colour
        l.wheel.draw(geo, a);
        let hc = Lch::of(d.hair.color);
        let rgb = d.hair.color;
        palette::disk(geo, a, l.wheel.point(hc), 0.022, [0.04, 0.05, 0.03, 0.95]);
        palette::disk(geo, a, l.wheel.point(hc), 0.016, [rgb[0], rgb[1], rgb[2], 1.0]);
        palette::tack(geo, a, l.wheel.point(hc), 0.008, matches!(self.held, Some(Knob::HairTack)));
        l.lane.draw(geo, a, &[hc]);
        let at = l.lane.point(0, hc.l);
        let hw = 0.32 * l.lane.h.x + 0.012;
        palette::stroke(geo, a, at.sub(Vec2::new(hw, 0.0)), at.add(Vec2::new(hw, 0.0)), 0.016, [0.04, 0.05, 0.03, 0.95]);
        palette::stroke(geo, a, at.sub(Vec2::new(hw, 0.0)), at.add(Vec2::new(hw, 0.0)), 0.008, if self.held == Some(Knob::HairLane) { C_LIT } else { [0.93, 0.90, 0.80, 0.95] });
        // the sliders, each end a little picture of that end
        for (k, s) in l.sliders.iter().enumerate() {
            let (lo, hi) = DIALS[k].range();
            let v = DIALS[k].get(d);
            s.draw(geo, a, (v - lo) / (hi - lo), None, self.held == Some(Knob::Slider(k)));
            let e = 0.026;
            for (end, x) in [(0.0f32, s.c.x - s.half - 2.2 * e), (1.0, s.c.x + s.half + 2.2 * e)] {
                icon(geo, a, k, end, Vec2::new(x, s.c.y), e);
            }
        }
    }
}

// roadmap: a slider's end pictures, simple marks in paper ink: head size a
// small and a big disc; shape a disc and a square; length a short and a long
// hanging lock; volume a thin and a fat one; curl a straight line and a
// spring; parting a lock swept left and one swept right.
fn icon(geo: &mut VertexBuffers<GpuVertex, u32>, a: f32, k: usize, end: f32, c: Vec2, e: f32) {
    let ink = C_ICON;
    match k {
        0 => palette::disk(geo, a, c, e * (0.45 + 0.55 * end), ink),
        1 => if end < 0.5 { palette::disk(geo, a, c, e, ink) } else { rounded(geo, a, c, Vec2::new(0.9 * e, 0.9 * e), 0.1 * e, ink) },
        2 => { let len = e * (0.6 + 1.2 * end); palette::stroke(geo, a, c.add(Vec2::new(0.0, e)), c.add(Vec2::new(0.0, e - len)), 0.35 * e, ink) }
        3 => palette::stroke(geo, a, c.add(Vec2::new(0.0, e)), c.sub(Vec2::new(0.0, e)), e * (0.25 + 0.75 * end), ink),
        4 => {
            let n = 10;
            for j in 0..n {
                let (u0, u1) = (j as f32 / n as f32, (j + 1) as f32 / n as f32);
                let at = |u: f32| c.add(Vec2::new(0.5 * e * end * (u * 14.0).sin(), e - 2.0 * e * u));
                palette::stroke(geo, a, at(u0), at(u1), 0.25 * e, ink);
            }
        }
        _ => { let s = if end < 0.5 { -1.0 } else { 1.0 }; palette::stroke(geo, a, c.add(Vec2::new(-s * 0.6 * e, e)), c.add(Vec2::new(s * 0.6 * e, -e)), 0.3 * e, ink) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn panel() -> Rect { Rect { c: Vec2::new(0.8, 0.0), h: Vec2::new(0.85, 0.75) } }

    #[test]
    fn a_tap_on_a_style_or_skin_sets_it_and_the_tint_disc_tints_from_white() {
        let d = ElfDesign::parse("seed = 8\nhair.back = crop\n", 1, 1.0);
        let mut b = Barber::default();
        let t = panel();
        let l = b.layout(t);
        let long = BACKS.iter().position(|x| x.0 == "long").unwrap();
        let (_, e) = b.grab(l.backs[long].0, t, &d);
        assert_eq!(e.unwrap().hair.back, BACKS[long].1);
        let (_, e) = b.grab(l.skins[2].c, t, &d);
        assert_eq!(e.unwrap().skin, SKINS[2]);
        let (_, e) = b.grab(l.tint.0, t, &d);
        assert!(e.unwrap().skin_tint.is_none(), "the white middle tints nothing");
        b.let_go();
        let (_, e) = b.grab(l.tint.0.add(Vec2::new(0.8 * l.tint.1, 0.0)), t, &d);
        let (h, s) = e.unwrap().skin_tint.expect("out toward a hue: a tint");
        assert!(h.abs() < 0.05 && (s - 0.8).abs() < 0.02);
        b.let_go();
        let (_, e) = b.grab(l.sliders[4].point(1.0), t, &d);
        assert!((e.unwrap().hair.curl - 1.0).abs() < 1e-3, "the curl slider's far end: corkscrew");
    }

    #[test]
    fn everything_fits_its_panel() {
        for (w, h) in [(0.85, 0.75), (0.6, 0.9), (1.4, 0.5), (0.9, 0.35)] {
            let t = Rect { c: Vec2::new(0.0, 0.0), h: Vec2::new(w, h) };
            let l = Barber::default().layout(t);
            let inside = |c: Vec2, r: f32| (c.x - t.c.x).abs() + r <= t.h.x + 1e-3 && (c.y - t.c.y).abs() + r <= t.h.y + 1e-3;
            for r in &l.skins { assert!(inside(r.c, r.h.x), "{w}x{h}: a skin chip"); }
            assert!(inside(l.tint.0, l.tint.1), "{w}x{h}: the tint disc");
            for (c, r) in l.fronts.iter().chain(l.backs.iter()) { assert!(inside(*c, *r), "{w}x{h}: a style glass"); }
            assert!(l.skins.last().unwrap().c.x + l.skins[0].h.x < l.tint.0.x - l.tint.1, "{w}x{h}: skins clear of the tint disc");
        }
    }
}
