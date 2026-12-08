// pulp::bolt — the cloth half of the loom, for any cloth: the stitch dial
// (weaves, each well in the cloth's own colours), the scale and width sliders
// with a picture at either end, the turn slider (the cloth spun on the card,
// snapping to fabric::TURNS), the stripes' direction chips, and the colour
// wheel with a tack per ink beside the lightness lanes.
//
// Lifted out of the loom (session 4) so two screens share one set of hands:
// the elf designer's loom edits a garment's cloth through it, and the tuner
// edits a species' part (a penguin's tux, a pine's snow) through it. It knows
// nothing of elves or species: it is handed a Spec (or a list of inks) and
// says what a pointer makes of it. Where the widgets sit is the caller's
// business; the bolt only uses them.

use super::designer::Rect;
use super::keybox::rounded;
use super::oklch::Lch;
use super::palette::{self, Dial, Lanes, Slider, Wheel};
use crate::draw::{pattern, GpuVertex, VertexBuffers};
use crate::fabric::{snap_turn, Cloth, Spec, Weave, SCALE_MAX, SCALE_MIN, TURNS, WEAVES};
use crate::sim::Vec2;
use crate::swatch::{self, Swatch};

pub const C_CHIP_RIM: [f32; 4] = [0.30, 0.34, 0.44, 0.95];
pub const C_LIT: [f32; 4] = [1.00, 0.66, 0.18, 1.0];
pub const CAP: f32 = 0.61; // the house ceiling on a scene colour's channels
pub const DIRS: [u32; 3] = [pattern::ACROSS_V, pattern::ACROSS_U, pattern::TWILL];
pub const WIDTH_MIN: f32 = 0.06;
pub const WIDTH_MAX: f32 = 0.8;

/// A colour under the house ceiling, hue kept (the brightest channel pulled down to CAP, the rest with it).
pub fn capped(c: [f32; 3]) -> [f32; 3] {
    let top = c[0].max(c[1]).max(c[2]);
    if top > CAP { c.map(|x| (x * CAP / top).max(0.0)) } else { c.map(|x| x.max(0.0)) }
}

/// Something on the bolt a hand can take.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Knob { Dial, Tack(usize), Lane(usize), Scale, Width, Turn, Dir(usize) }

/// The bolt's widgets, wherever the caller put them.
#[derive(Clone, Copy, Debug)]
pub struct Bolt { pub dial: Dial, pub scale: Slider, pub width: Slider, pub turn: Slider, pub dirs: [Rect; 3], pub wheel: Wheel, pub lanes: Lanes }

impl Bolt {
    fn wheel_has(&self, p: Vec2) -> bool { p.sub(self.wheel.c).len() <= self.wheel.r * 1.05 }

    // roadmap: what a press at `p` takes, for a cloth `s` (None: the inks
    // alone, as a band has). The dial, a direction chip (stripes only), the
    // scale slider (not on plain: no repeat to scale), the width slider (a
    // weave with a width), a lane, or the tack on the wheel nearest the
    // pointer. Order matters only where widgets could touch.
    pub fn knob_at(&self, p: Vec2, s: Option<&Spec>, inks: &[[f32; 3]]) -> Option<Knob> {
        if self.dial.has(p) { return Some(Knob::Dial); }
        if let Some(s) = s {
            if let Some(k) = self.dirs.iter().position(|r| r.has(p)) { return Some(Knob::Dir(k)); }
            if self.scale.has(p) && s.weave != Weave::Plain { return Some(Knob::Scale); }
            if self.width.has(p) && s.weave.has_width() { return Some(Knob::Width); }
            if self.turn.has(p) && s.weave != Weave::Plain { return Some(Knob::Turn); }
        }
        if let Some(k) = self.lanes.lane_at(p).filter(|k| *k < inks.len()) { return Some(Knob::Lane(k)); }
        if self.wheel_has(p) {
            let tips: Vec<Vec2> = inks.iter().map(|c| self.wheel.point(Lch::of(*c))).collect();
            return palette::nearest(p, &tips, None, 0.06, 1.0).map(Knob::Tack);
        }
        None
    }

    // roadmap: a cloth knob at `p`: the dial's weave at the nearest stop
    // (colours carried over), a slider's share along mapped onto its range,
    // a direction chip's direction. None when nothing changes (or it isn't
    // a cloth knob: the inks have their own turn).
    pub fn turn_cloth(&self, knob: Knob, p: Vec2, s: &Spec) -> Option<Spec> {
        let share = |sl: &Slider| ((p.x - (sl.c.x - sl.half)) / (2.0 * sl.half)).clamp(0.0, 1.0);
        let mut t = s.clone();
        match knob {
            Knob::Dial => {
                let stop = self.dial.mark_at(p).unwrap_or_else(|| self.dial.toward(p));
                let w = *WEAVES.get(stop)?;
                if s.weave == w { return None; }
                return Some(s.rewoven(w));
            }
            Knob::Scale => t.scale = SCALE_MIN + (SCALE_MAX - SCALE_MIN) * share(&self.scale),
            Knob::Width => t.width = WIDTH_MIN + (WIDTH_MAX - WIDTH_MIN) * share(&self.width),
            Knob::Turn => {
                // snapping as it slides: the knob only ever rests on one of the stops (user, session 4)
                t.turn = snap_turn(share(&self.turn) * TURNS[TURNS.len() - 1]);
                if t.turn == s.turn { return None; }
            }
            Knob::Dir(k) => t.dir = DIRS[k],
            Knob::Tack(_) | Knob::Lane(_) => return None,
        }
        Some(t)
    }

    // roadmap: an ink knob at `p`: a tack takes the wheel's hue and chroma
    // there at the ink's own lightness; a lane takes that lightness, hue
    // kept. Under the house ceiling either way.
    pub fn turn_ink(&self, knob: Knob, p: Vec2, old: [f32; 3]) -> Option<[f32; 3]> {
        match knob {
            Knob::Tack(_) => Some(capped(self.wheel.colour_at(p, Lch::of(old).l).rgb())),
            Knob::Lane(_) => Some(capped(Lch { l: self.lanes.l_at(p.y), ..Lch::of(old) }.into_gamut().rgb())),
            _ => None,
        }
    }

    /// Which ink a knob moves, if it's an ink knob.
    pub fn ink_of(knob: Knob) -> Option<usize> { match knob { Knob::Tack(k) | Knob::Lane(k) => Some(k), _ => None } }

    // roadmap: the cloth's controls: the dial with a picture of every weave
    // in this cloth's colours; the scale slider (not on plain) and the width
    // slider (a weave with a width), each with a picture at either end and
    // its home notched; the direction chips (stripes only), the one in force lit.
    pub fn draw_cloth(&self, geo: &mut VertexBuffers<GpuVertex, u32>, a: f32, s: &Spec, held: Option<Knob>) {
        let at = WEAVES.iter().position(|w| *w == s.weave).unwrap_or(0);
        self.dial.draw(geo, a, at, true, held == Some(Knob::Dial));
        for (k, w) in WEAVES.iter().enumerate() {
            let c = Cloth::from_spec(s.rewoven(*w));
            swatch::draw(geo, a, self.dial.mark(k), Vec2::new(0.6 * self.dial.mark_r(), 0.6 * self.dial.mark_r()), &Swatch::Cloth(c));
        }
        let ends = |geo: &mut VertexBuffers<GpuVertex, u32>, sl: &Slider, lo: Spec, hi: Spec| {
            let e = 0.035;
            swatch::draw(geo, a, sl.point(0.0).sub(Vec2::new(2.0 * e + 0.02, 0.0)), Vec2::new(e, e), &Swatch::Cloth(Cloth::from_spec(lo)));
            swatch::draw(geo, a, sl.point(1.0).add(Vec2::new(2.0 * e + 0.02, 0.0)), Vec2::new(e, e), &Swatch::Cloth(Cloth::from_spec(hi)));
        };
        if s.weave != Weave::Plain {
            self.scale.draw(geo, a, (s.scale - SCALE_MIN) / (SCALE_MAX - SCALE_MIN), Some((1.0 - SCALE_MIN) / (SCALE_MAX - SCALE_MIN)), held == Some(Knob::Scale));
            ends(geo, &self.scale, Spec { scale: SCALE_MIN, ..s.clone() }, Spec { scale: SCALE_MAX, ..s.clone() });
        }
        if s.weave.has_width() {
            self.width.draw(geo, a, (s.width - WIDTH_MIN) / (WIDTH_MAX - WIDTH_MIN), Some((s.weave.default_width() - WIDTH_MIN) / (WIDTH_MAX - WIDTH_MIN)), held == Some(Knob::Width));
            ends(geo, &self.width, Spec { width: WIDTH_MIN, ..s.clone() }, Spec { width: WIDTH_MAX, ..s.clone() });
        }
        if s.weave != Weave::Plain {
            let top = TURNS[TURNS.len() - 1];
            self.turn.draw(geo, a, s.turn / top, Some(0.0), held == Some(Knob::Turn));
            // its stops, ticked under the track, so where it can rest shows before it's touched
            for t in TURNS {
                let p = self.turn.point(t / top);
                palette::stroke(geo, a, p.add(Vec2::new(0.0, -0.022)), p.add(Vec2::new(0.0, -0.032)), 0.003, [0.58, 0.62, 0.70, 0.6]);
            }
            ends(geo, &self.turn, Spec { turn: 0.0, ..s.clone() }, Spec { turn: top, ..s.clone() });
        }
        if s.weave.has_dir() {
            for (k, r) in self.dirs.iter().enumerate() {
                rounded(geo, a, r.c, r.h.scale(1.15), r.h.x * 0.3, if s.dir == DIRS[k] { C_LIT } else { C_CHIP_RIM });
                swatch::draw(geo, a, r.c, r.h, &Swatch::Cloth(Cloth::from_spec(Spec { dir: DIRS[k], scale: 0.6, ..s.clone() })));
            }
        }
    }

    // roadmap: the inks: the wheel with a tack per ink (the one held lit),
    // then the lanes with a bar at each ink's lightness, ink-rimmed so it
    // reads on light and dark alike.
    pub fn draw_inks(&self, geo: &mut VertexBuffers<GpuVertex, u32>, a: f32, inks: &[[f32; 3]], held: Option<Knob>) {
        if inks.is_empty() { return; }
        self.wheel.draw(geo, a);
        let lch: Vec<Lch> = inks.iter().map(|c| Lch::of(*c)).collect();
        let lit = |k: usize| held.and_then(Bolt::ink_of) == Some(k);
        for (k, c) in lch.iter().enumerate() {
            palette::disk(geo, a, self.wheel.point(*c), 0.022, [0.04, 0.05, 0.03, 0.95]);
            let rgb = inks[k];
            palette::disk(geo, a, self.wheel.point(*c), 0.016, [rgb[0], rgb[1], rgb[2], 1.0]);
            palette::tack(geo, a, self.wheel.point(*c), 0.008, lit(k));
        }
        self.lanes.draw(geo, a, &lch);
        let half_lane = 0.32 * self.lanes.h.x / self.lanes.n.max(1) as f32 + 0.012;
        for (k, c) in lch.iter().enumerate() {
            let at = self.lanes.point(k, c.l);
            let (x0, x1) = (at.sub(Vec2::new(half_lane, 0.0)), at.add(Vec2::new(half_lane, 0.0)));
            palette::stroke(geo, a, x0, x1, 0.016, [0.04, 0.05, 0.03, 0.95]);
            palette::stroke(geo, a, x0, x1, 0.008, if lit(k) { C_LIT } else { [0.93, 0.90, 0.80, 0.95] });
        }
    }
}
