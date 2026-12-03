// pulp::loom — the designer's fabric screen: one garment's cloth or band, by hand.
//
// It fills the tools panel beside a clothing part's big glass (woollies,
// shirt, pants). Along the top, a chip per piece the screen edits (the one in
// hand lit; a scarf or mittens the elf doesn't own shows as a dotted outline,
// and a tap gives it a pair). At the top's far end, the dice and the fresh
// swatch they roll, ready to drag onto any piece or into the book (user,
// session 3: "a dice glyph that will pop up a new drag over fabric swatch
// every time it gets clicked"). Under them the stitch dial: a cloth's weave,
// or a band's motif, each well showing that stop in the piece's own colours;
// beside it the scale and width sliders (each end a picture of that end) and
// the stripes' direction. Along the bottom, the colour wheel with a tack per
// ink, and the lightness lanes ("a way to tune those things much more
// discretely by hand").
//
// Headless like the rest of PULP: it lays out, draws, says what's under a
// point, and turns a hand's movement into a new design. The designer owns it
// and hands it the elf as shown.

use super::keybox::rounded;
use super::oklch::Lch;
use super::palette::{self, Dial, Lanes, Slider, Wheel};
use super::designer::{Part, Rect};
use crate::design::ElfDesign;
use crate::draw::{pattern, GpuVertex, VertexBuffers};
use crate::fabric::{Cloth, Motif, Piece, Spec, Trim, Weave, CREAM, SCALE_MAX, SCALE_MIN, SNOW, WEAVES, NAMED};
use crate::sim::{Rng, Vec2};
use crate::swatch::{self, Swatch};

const C_CHIP: [f32; 4] = [0.04, 0.05, 0.09, 0.92];
const C_CHIP_RIM: [f32; 4] = [0.30, 0.34, 0.44, 0.95];
const C_LIT: [f32; 4] = [1.00, 0.66, 0.18, 1.0];
const C_DOT: [f32; 4] = [0.58, 0.62, 0.70, 0.75];
const CAP: f32 = 0.61;          // the house ceiling on a scene colour's channels
const MOTIFS: [Option<Motif>; 5] = [None, Some(Motif::Zigzag), Some(Motif::Diamonds), Some(Motif::Holly), Some(Motif::Ivy)];
const DIRS: [u32; 3] = [pattern::ACROSS_V, pattern::ACROSS_U, pattern::TWILL];
const WIDTH_MIN: f32 = 0.06;
const WIDTH_MAX: f32 = 0.8;

/// The pieces each clothing screen edits, in chip order.
pub fn pieces(part: Part) -> &'static [Piece] {
    match part {
        Part::Woollies => &[Piece::Hat, Piece::HatBand, Piece::Scarf],
        Part::Shirt => &[Piece::Coat, Piece::CoatBand],
        Part::Pants => &[Piece::Legs, Piece::Mittens],
        _ => &[],
    }
}

/// Something on the loom a hand can take.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Knob { Dial, Tack(usize), Lane(usize), Scale, Width, Dir(usize), HatSize } // chips and the dice act on the press: nothing to hold

/// Where everything sits in the tools panel.
struct Layout {
    chips: Vec<Rect>,
    dice: Rect,
    fresh: Rect,
    dial: Dial,
    scale: Slider,
    width: Slider,
    dirs: [Rect; 3],
    hat: Slider,          // the hat's own size (a gene: a tiny cap .. the full sock), shown with the hat in hand
    under: [Rect; 2],     // what's under the hat: hair, or a bald dome (the reveal when it's knocked off)
    wheel: Wheel,
    lanes: Lanes,
}

/// The loom's own state: which piece is in hand on each screen, the fresh swatch, and what's held.
#[derive(Default)]
pub struct Loom {
    chosen: [usize; 6],          // per Part (by index): the chip in hand
    pub fresh: Option<Swatch>,   // the dice's last roll, waiting to be dragged off
    rolls: u64,                  // how many times the dice have gone: each roll its own seed
    held: Option<Knob>,
}

/// A colour under the house ceiling, hue kept (the brightest channel pulled down to CAP, the rest with it).
fn capped(c: [f32; 3]) -> [f32; 3] {
    let top = c[0].max(c[1]).max(c[2]);
    if top > CAP { c.map(|x| (x * CAP / top).max(0.0)) } else { c.map(|x| x.max(0.0)) }
}

impl Loom {
    /// The piece in hand on `part`'s screen.
    pub fn piece(&self, part: Part) -> Option<Piece> {
        let ps = pieces(part);
        ps.get(self.chosen[part_index(part)].min(ps.len().saturating_sub(1))).copied()
    }

    // roadmap: the tools panel, top to bottom: a row of chips (and at its far
    // end the dice and the fresh swatch); then the dial on the left with the
    // sliders and the direction chips stacked on the right; then the wheel on
    // the left and the lanes on the right. Each block takes a share of the
    // height, and every widget fits its own box.
    fn layout(&self, t: Rect, part: Part, inks: usize) -> Layout {
        let pad = 0.03;
        let (x0, x1, y1) = (t.c.x - t.h.x + pad, t.c.x + t.h.x - pad, t.c.y + t.h.y - pad);
        let height = 2.0 * t.h.y - 2.0 * pad;
        let row = (0.13 * height).clamp(0.08, 0.16);
        let ch = 0.5 * row * 0.9;
        let n = pieces(part).len();
        let chips = (0..n).map(|k| Rect { c: Vec2::new(x0 + ch + k as f32 * 2.4 * ch, y1 - 0.5 * row), h: Vec2::new(ch, ch) }).collect();
        let fresh = Rect { c: Vec2::new(x1 - ch, y1 - 0.5 * row), h: Vec2::new(ch, ch) };
        let dice = Rect { c: Vec2::new(x1 - 3.4 * ch, y1 - 0.5 * row), h: Vec2::new(ch, ch) };
        let top = y1 - row - pad;
        let mid_h = 0.42 * (height - row);
        let w = x1 - x0;
        let dial = Dial::fit(Vec2::new(x0 + 0.27 * w, top - 0.5 * mid_h), Vec2::new(0.25 * w, 0.48 * mid_h), WEAVES.len());
        let sx = x0 + 0.60 * w;
        let shalf = 0.14 * w;
        // each slider's end pictures sit just outside its track, so the track keeps clear of the panel's edge
        let sl = |k: f32| Slider { c: Vec2::new(x0 + 0.77 * w, top - mid_h * (0.14 + 0.24 * k)), half: shalf };
        let (scale, width, hat) = (sl(0.0), sl(1.0), sl(2.0));
        let dy = top - mid_h * 0.85;
        let dh = (0.1 * mid_h).min(0.04);
        let dirs = std::array::from_fn(|k| Rect { c: Vec2::new(sx + dh + k as f32 * 2.6 * dh, dy), h: Vec2::new(dh, dh) });
        let uh = 1.3 * dh;
        let under = std::array::from_fn(|k| Rect { c: Vec2::new(x1 - uh - (1 - k) as f32 * 2.6 * uh, dy), h: Vec2::new(uh, uh) });
        let bot_top = top - mid_h - pad;
        let bot_h = bot_top - (t.c.y - t.h.y + pad);
        let wheel = Wheel::fit(Vec2::new(x0 + 0.33 * w, bot_top - 0.5 * bot_h), Vec2::new(0.31 * w, 0.48 * bot_h));
        let lanes = Lanes { c: Vec2::new(x0 + 0.80 * w, bot_top - 0.5 * bot_h), h: Vec2::new(0.17 * w, 0.44 * bot_h), n: inks.max(1) };
        Layout { chips, dice, fresh, dial, scale, width, dirs, hat, under, wheel, lanes }
    }

    #[cfg(test)]
    pub fn choose_for_test(&mut self, part: Part, k: usize) { self.chosen[part_index(part)] = k; }

    /// Where the fresh swatch sits (the designer's hand picks it up like a book cell).
    pub fn fresh_rect(&self, t: Rect, part: Part) -> Rect { self.layout(t, part, 1).fresh }

    // ---- what the piece in hand is made of ----

    fn spec_of(d: &ElfDesign, p: Piece) -> Option<Spec> { d.cloth_of(p).map(|c| c.spec.clone()) }
    fn trim_of(d: &ElfDesign, p: Piece) -> Option<Trim> {
        match p { Piece::CoatBand => d.outfit.coat_trim, Piece::HatBand => d.outfit.hat_trim, _ => None }
    }

    /// The colours the wheel and lanes edit: a cloth's inks (base first), a band's ground and ink.
    fn inks(d: &ElfDesign, p: Piece) -> Vec<[f32; 3]> {
        if p.is_band() { Self::trim_of(d, p).map_or(Vec::new(), |t| vec![t.ground, t.ink]) }
        else { Self::spec_of(d, p).map_or(Vec::new(), |s| s.inks) }
    }

    fn with_spec(d: &ElfDesign, p: Piece, f: &dyn Fn(&mut Spec)) -> Option<ElfDesign> {
        let mut s = Self::spec_of(d, p)?;
        f(&mut s);
        let mut e = d.clone();
        e.put_fabric(p, &Swatch::Cloth(Cloth::from_spec(s))).then_some(e)
    }

    fn with_band(d: &ElfDesign, p: Piece, t: Option<Trim>) -> ElfDesign {
        let mut e = d.clone();
        match p { Piece::CoatBand => e.outfit.coat_trim = t, Piece::HatBand => e.outfit.hat_trim = t, _ => {} }
        e
    }

    fn set_ink(d: &ElfDesign, p: Piece, k: usize, c: [f32; 3]) -> Option<ElfDesign> {
        let c = capped(c);
        if p.is_band() {
            let mut t = Self::trim_of(d, p)?;
            if k == 0 { t.ground = c } else { t.ink = c }
            return Some(Self::with_band(d, p, Some(t)));
        }
        Self::with_spec(d, p, &|s| if let Some(x) = s.inks.get_mut(k) { *x = c })
    }

    // ---- the hand ----

    // roadmap: a press. A chip takes the piece in hand (or gives an elf the
    // scarf or mittens it lacks: plain, in its coat's colour). The dice roll
    // a fresh swatch of the kind in hand. A dial well or the dial itself turns
    // to the nearest stop; a direction chip sets it. A tack, a lane or a
    // slider is taken and moved at once (so a tap sets it there). Returns
    // whether anything was taken, and the elf if it changed.
    /// The pointer pressed at `p` on the tools panel `t` of `part`'s screen.
    pub fn grab(&mut self, p: Vec2, t: Rect, part: Part, d: &ElfDesign) -> (bool, Option<ElfDesign>) {
        let Some(piece) = self.piece(part) else { return (false, None) };
        let inks = Self::inks(d, piece);
        let l = self.layout(t, part, inks.len());
        if let Some(k) = l.chips.iter().position(|r| r.has(p)) {
            self.chosen[part_index(part)] = k;
            let pc = pieces(part)[k];
            let given = match pc {
                Piece::Scarf if d.wardrobe.scarf.is_none() => { let mut e = d.clone(); e.wardrobe.scarf = Some((Cloth::plain(d.outfit.coat.base), 0.3)); Some(e) }
                Piece::Mittens if d.wardrobe.mittens.is_none() => { let mut e = d.clone(); e.wardrobe.mittens = Some(Cloth::plain(d.outfit.coat.base)); Some(e) }
                _ => None,
            };
            return (true, given);
        }
        if l.dice.has(p) { self.roll(piece.is_band()); return (true, None); }
        if piece == Piece::Hat {
            if let Some(k) = l.under.iter().position(|r| r.has(p)) {
                let mut e = d.clone();
                e.under_hat = Some(k == 0);
                return (true, Some(e));
            }
            if l.hat.has(p) {
                self.held = Some(Knob::HatSize);
                return (true, self.turn(Knob::HatSize, p, &l, piece, d));
            }
        }
        let knob = if l.dial.has(p) { Some(Knob::Dial) }
            else if l.dirs.iter().any(|r| r.has(p)) && !piece.is_band() { l.dirs.iter().position(|r| r.has(p)).map(Knob::Dir) }
            else if l.scale.has(p) && Self::spec_of(d, piece).is_some_and(|s| s.weave != Weave::Plain) { Some(Knob::Scale) }
            else if l.width.has(p) && Self::spec_of(d, piece).is_some_and(|s| s.weave.has_width()) { Some(Knob::Width) }
            else if let Some(k) = l.lanes.lane_at(p).filter(|k| *k < inks.len()) { Some(Knob::Lane(k)) }
            else if Self::wheel_has(&l.wheel, p) {
                let tips: Vec<Vec2> = inks.iter().map(|c| l.wheel.point(Lch::of(*c))).collect();
                palette::nearest(p, &tips, None, 0.06, 1.0).map(Knob::Tack)
            } else { None };
        let Some(knob) = knob else { return (false, None) };
        self.held = Some(knob);
        (true, self.turn(knob, p, &l, piece, d))
    }

    /// The pointer moved: a held knob follows it. The elf, if it changed.
    pub fn drag(&mut self, p: Vec2, t: Rect, part: Part, d: &ElfDesign) -> Option<ElfDesign> {
        let knob = self.held?;
        let piece = self.piece(part)?;
        let l = self.layout(t, part, Self::inks(d, piece).len());
        self.turn(knob, p, &l, piece, d)
    }

    /// Let go of whatever's held.
    pub fn let_go(&mut self) { self.held = None; }
    pub fn holding(&self) -> bool { self.held.is_some() }

    fn wheel_has(w: &Wheel, p: Vec2) -> bool { p.sub(w.c).len() <= w.r * 1.05 }

    // roadmap: what a knob at `p` makes of the piece. The dial: the weave
    // (or motif) at the stop nearest the pointer, colours carried over. A tack:
    // the wheel's hue and chroma there, at the ink's own lightness. A lane:
    // that lightness, hue kept. The sliders: their share along, mapped onto
    // the range. A direction chip: that direction. Every colour under the
    // house ceiling. None when nothing changes.
    fn turn(&self, knob: Knob, p: Vec2, l: &Layout, piece: Piece, d: &ElfDesign) -> Option<ElfDesign> {
        let share = |s: &Slider| ((p.x - (s.c.x - s.half)) / (2.0 * s.half)).clamp(0.0, 1.0);
        match knob {
            Knob::Dial => {
                let dial = if piece.is_band() { Dial { n: MOTIFS.len(), ..l.dial } } else { l.dial }; // a band's dial has its own stops
                let stop = dial.mark_at(p).unwrap_or_else(|| dial.toward(p));
                if piece.is_band() {
                    let motif = *MOTIFS.get(stop)?;
                    let old = Self::trim_of(d, piece);
                    let t = motif.map(|m| Trim { motif: m, ..old.unwrap_or(Trim { motif: m, ground: CREAM, ink: d.outfit.coat.base, depth: 0.035 }) });
                    if t.map(|t| t.motif) == old.map(|t| t.motif) { return None; }
                    return Some(Self::with_band(d, piece, t));
                }
                let w = *WEAVES.get(stop)?;
                let s = Self::spec_of(d, piece)?;
                if s.weave == w { return None; }
                let mut e = d.clone();
                e.put_fabric(piece, &Swatch::Cloth(Cloth::from_spec(s.rewoven(w)))).then_some(e)
            }
            Knob::Tack(k) => {
                let old = *Self::inks(d, piece).get(k)?;
                let c = l.wheel.colour_at(p, Lch::of(old).l).rgb();
                Self::set_ink(d, piece, k, c)
            }
            Knob::Lane(k) => {
                let old = Lch::of(*Self::inks(d, piece).get(k)?);
                let c = Lch { l: l.lanes.l_at(p.y), ..old }.into_gamut().rgb();
                Self::set_ink(d, piece, k, c)
            }
            Knob::Scale => { let t = share(&l.scale); Self::with_spec(d, piece, &|s| s.scale = SCALE_MIN + (SCALE_MAX - SCALE_MIN) * t) }
            Knob::Width => { let t = share(&l.width); Self::with_spec(d, piece, &|s| s.width = WIDTH_MIN + (WIDTH_MAX - WIDTH_MIN) * t) }
            Knob::Dir(k) => Self::with_spec(d, piece, &|s| s.dir = DIRS[k]),
            Knob::HatSize => {
                let g = &crate::genome::ELF_GENES[crate::genome::EG::HatSize as usize];
                let mut e = d.clone();
                e.genome.set_index(crate::genome::EG::HatSize as usize, g.lo + (g.hi - g.lo) * share(&l.hat));
                Some(e)
            }
        }
    }

    // roadmap: the dice. A cloth: a weave from the dial (tartans as likely as
    // the rest put together) in two to five of the house colours, none twice
    // in a row, at a scale near home. A band: a motif on cream or snow, inked
    // in a house colour. Each roll its own seed.
    fn roll(&mut self, band: bool) {
        self.rolls += 1;
        let mut r = Rng::new(0xD1CE ^ self.rolls.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let colour = |r: &mut Rng, not: Option<[f32; 3]>| loop {
            let c = NAMED[r.below(NAMED.len() as u32) as usize].1;
            if Some(c) != not { break c; }
        };
        self.fresh = Some(if band {
            let m = MOTIFS[1 + r.below(4) as usize].unwrap_or(Motif::Zigzag);
            let ground = if r.unit() < 0.5 { CREAM } else { SNOW };
            Swatch::Band(Trim { motif: m, ground, ink: colour(&mut r, Some(ground)), depth: 0.035 })
        } else {
            // half the time a tartan, else any of the others (counted, so a new weave joins in)
            let (setts, rest): (Vec<Weave>, Vec<Weave>) = WEAVES.iter().partition(|w| matches!(w, Weave::Tartan(_)));
            let w = if r.unit() < 0.5 { setts[r.below(setts.len() as u32) as usize] } else { rest[r.below(rest.len() as u32) as usize] };
            let mut inks = Vec::new();
            for _ in 0..w.inks() { let last = inks.last().copied(); inks.push(colour(&mut r, last)); }
            let mut s = Spec::new(w, &inks);
            s.scale = 0.8 + 0.5 * r.unit();
            Swatch::Cloth(Cloth::from_spec(s))
        });
    }

    // ---- drawing ----

    // roadmap: draw in the order of the roadmap at the top: chips (lit in
    // hand; dotted when the elf lacks it), dice and the fresh well; the dial
    // with a picture in every well; the sliders with a picture at either end;
    // the direction chips; the wheel with a tack per ink (the one held lit);
    // the lanes with a tack at each ink's lightness. A band hides what it
    // doesn't use (scale, width, direction); a weave without a width hides
    // that slider.
    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, t: Rect, part: Part, d: &ElfDesign, now: f32) {
        let a = aspect;
        let Some(piece) = self.piece(part) else { return };
        let inks = Self::inks(d, piece);
        let l = self.layout(t, part, inks.len());
        for (k, r) in l.chips.iter().enumerate() {
            let pc = pieces(part)[k];
            rounded(geo, a, r.c, r.h, r.h.x * 0.25, if pc == piece { C_LIT } else { C_CHIP_RIM });
            rounded(geo, a, r.c, r.h.scale(0.86), r.h.x * 0.2, C_CHIP);
            match d.fabric_of(pc) {
                Some(sw) => swatch::draw(geo, a, r.c, r.h.scale(0.7), &sw),
                None => dotted(geo, a, r.c, r.h.scale(0.62)),
            }
        }
        rounded(geo, a, l.dice.c, l.dice.h, l.dice.h.x * 0.25, C_CHIP_RIM);
        rounded(geo, a, l.dice.c, l.dice.h.scale(0.86), l.dice.h.x * 0.2, C_CHIP);
        super::glyphs::dice(geo, a, l.dice.c, l.dice.h.scale(0.7), self.rolls, now);
        rounded(geo, a, l.fresh.c, l.fresh.h, l.fresh.h.x * 0.25, if self.fresh.is_some() { C_LIT } else { C_CHIP_RIM });
        rounded(geo, a, l.fresh.c, l.fresh.h.scale(0.86), l.fresh.h.x * 0.2, C_CHIP);
        if let Some(sw) = &self.fresh { swatch::draw(geo, a, l.fresh.c, l.fresh.h.scale(0.7), sw); }
        // the dial
        if piece.is_band() {
            let dial = Dial { n: MOTIFS.len(), ..l.dial };
            let cur = Self::trim_of(d, piece);
            let at = MOTIFS.iter().position(|m| *m == cur.map(|t| t.motif)).unwrap_or(0);
            dial.draw(geo, a, at, true, self.held == Some(Knob::Dial));
            for (k, m) in MOTIFS.iter().enumerate() {
                let Some(m) = m else { dotted(geo, a, dial.mark(k), Vec2::new(0.5 * dial.mark_r(), 0.5 * dial.mark_r())); continue };
                let tr = Trim { motif: *m, ..cur.unwrap_or(Trim { motif: *m, ground: CREAM, ink: d.outfit.coat.base, depth: 0.035 }) };
                swatch::draw(geo, a, dial.mark(k), Vec2::new(0.62 * dial.mark_r(), 0.62 * dial.mark_r()), &Swatch::Band(tr));
            }
        } else if let Some(s) = Self::spec_of(d, piece) {
            let at = WEAVES.iter().position(|w| *w == s.weave).unwrap_or(0);
            l.dial.draw(geo, a, at, true, self.held == Some(Knob::Dial));
            for (k, w) in WEAVES.iter().enumerate() {
                let c = Cloth::from_spec(s.rewoven(*w));
                swatch::draw(geo, a, l.dial.mark(k), Vec2::new(0.6 * l.dial.mark_r(), 0.6 * l.dial.mark_r()), &Swatch::Cloth(c));
            }
            // the sliders, each end showing that end
            let ends = |geo: &mut VertexBuffers<GpuVertex, u32>, sl: &Slider, lo: Spec, hi: Spec| {
                let e = 0.035;
                swatch::draw(geo, a, sl.point(0.0).sub(Vec2::new(2.0 * e + 0.02, 0.0)), Vec2::new(e, e), &Swatch::Cloth(Cloth::from_spec(lo)));
                swatch::draw(geo, a, sl.point(1.0).add(Vec2::new(2.0 * e + 0.02, 0.0)), Vec2::new(e, e), &Swatch::Cloth(Cloth::from_spec(hi)));
            };
            if s.weave != Weave::Plain { // a plain cloth has no repeat to scale
                l.scale.draw(geo, a, (s.scale - SCALE_MIN) / (SCALE_MAX - SCALE_MIN), Some((1.0 - SCALE_MIN) / (SCALE_MAX - SCALE_MIN)), self.held == Some(Knob::Scale));
                ends(geo, &l.scale, Spec { scale: SCALE_MIN, ..s.clone() }, Spec { scale: SCALE_MAX, ..s.clone() });
            }
            if s.weave.has_width() {
                l.width.draw(geo, a, (s.width - WIDTH_MIN) / (WIDTH_MAX - WIDTH_MIN), Some((s.weave.default_width() - WIDTH_MIN) / (WIDTH_MAX - WIDTH_MIN)), self.held == Some(Knob::Width));
                ends(geo, &l.width, Spec { width: WIDTH_MIN, ..s.clone() }, Spec { width: WIDTH_MAX, ..s.clone() });
            }
            if s.weave.has_dir() {
                for (k, r) in l.dirs.iter().enumerate() {
                    rounded(geo, a, r.c, r.h.scale(1.15), r.h.x * 0.3, if s.dir == DIRS[k] { C_LIT } else { C_CHIP_RIM });
                    swatch::draw(geo, a, r.c, r.h, &Swatch::Cloth(Cloth::from_spec(Spec { dir: DIRS[k], scale: 0.6, ..s.clone() })));
                }
            }
        }
        // the hat's own: its size, and what's under it
        if piece == Piece::Hat {
            let g = &crate::genome::ELF_GENES[crate::genome::EG::HatSize as usize];
            let sh = |v: f32| (v - g.lo) / (g.hi - g.lo);
            l.hat.draw(geo, a, sh(d.genome.get(crate::genome::EG::HatSize)), Some(sh(g.home)), self.held == Some(Knob::HatSize));
            let e = 0.035;
            for (end, x) in [(0.45f32, l.hat.point(0.0).x - 2.0 * e - 0.02), (1.0, l.hat.point(1.0).x + 2.0 * e + 0.02)] {
                let c = Vec2::new(x, l.hat.c.y);
                let col = [d.outfit.hat.base[0], d.outfit.hat.base[1], d.outfit.hat.base[2], 1.0];
                palette::disk(geo, a, c.sub(Vec2::new(0.0, 0.6 * e)), 0.55 * e, [0.80, 0.78, 0.72, 0.9]);
                let (bw, ht) = (e * end, 1.6 * e * end);
                super::keybox::tri(geo, a, [c.add(Vec2::new(-bw, -0.2 * e)), c.add(Vec2::new(bw, -0.2 * e)), c.add(Vec2::new(0.15 * e, -0.2 * e + ht))], col);
            }
            let skin = d.skin_shown();
            for (k, r) in l.under.iter().enumerate() {
                let lit = d.under_hat == Some(k == 0);
                rounded(geo, a, r.c, r.h, r.h.x * 0.3, if lit { C_LIT } else { C_CHIP_RIM });
                rounded(geo, a, r.c, r.h.scale(0.86), r.h.x * 0.25, C_CHIP);
                // a head: a dome of skin; with hair, a cap of it in the hat's shape
                palette::disk(geo, a, r.c.sub(Vec2::new(0.0, 0.15 * r.h.y)), 0.55 * r.h.x, [skin[0], skin[1], skin[2], 1.0]);
                if k == 0 {
                    let hc = d.hair.color;
                    super::keybox::tri(geo, a, [r.c.add(Vec2::new(-0.6 * r.h.x, 0.05 * r.h.y)), r.c.add(Vec2::new(0.6 * r.h.x, 0.05 * r.h.y)), r.c.add(Vec2::new(0.0, 0.75 * r.h.y))], [hc[0], hc[1], hc[2], 1.0]);
                } else {
                    palette::disk(geo, a, r.c.add(Vec2::new(-0.18 * r.h.x, 0.12 * r.h.y)), 0.12 * r.h.x, [1.0, 1.0, 1.0, 0.45]); // the shine on a bald dome
                }
            }
        }
        // the colours
        if inks.is_empty() { return; }
        l.wheel.draw(geo, a);
        let lch: Vec<Lch> = inks.iter().map(|c| Lch::of(*c)).collect();
        for (k, c) in lch.iter().enumerate() {
            let lit = matches!(self.held, Some(Knob::Tack(j)) | Some(Knob::Lane(j)) if j == k);
            palette::disk(geo, a, l.wheel.point(*c), 0.022, [0.04, 0.05, 0.03, 0.95]);
            let rgb = inks[k];
            palette::disk(geo, a, l.wheel.point(*c), 0.016, [rgb[0], rgb[1], rgb[2], 1.0]);
            palette::tack(geo, a, l.wheel.point(*c), 0.008, lit);
        }
        l.lanes.draw(geo, a, &lch);
        // each ink's lightness: a bar across its lane, ink-rimmed so it reads on light and dark alike
        let half_lane = 0.32 * l.lanes.h.x / l.lanes.n.max(1) as f32 + 0.012;
        for (k, c) in lch.iter().enumerate() {
            let lit = matches!(self.held, Some(Knob::Tack(j)) | Some(Knob::Lane(j)) if j == k);
            let at = l.lanes.point(k, c.l);
            let (x0, x1) = (at.sub(Vec2::new(half_lane, 0.0)), at.add(Vec2::new(half_lane, 0.0)));
            palette::stroke(geo, a, x0, x1, 0.016, [0.04, 0.05, 0.03, 0.95]);
            palette::stroke(geo, a, x0, x1, 0.008, if lit { C_LIT } else { [0.93, 0.90, 0.80, 0.95] });
        }
    }
}

fn part_index(p: Part) -> usize { super::designer::PARTS.iter().position(|q| *q == p).unwrap_or(0) }

/// A dotted outline: nothing here yet (a scarf or mittens the elf doesn't own, a bare band).
fn dotted(geo: &mut VertexBuffers<GpuVertex, u32>, a: f32, c: Vec2, h: Vec2) {
    for k in 0..16 {
        let t = k as f32 / 16.0 * std::f32::consts::TAU;
        palette::disk(geo, a, c.add(Vec2::new(h.x * t.cos(), h.y * t.sin())), 0.05 * h.x.min(h.y), C_DOT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn panel() -> Rect { Rect { c: Vec2::new(0.8, 0.0), h: Vec2::new(0.85, 0.75) } }

    #[test]
    fn the_dial_rewaves_a_coat_and_the_wheel_recolours_it_under_the_ceiling() {
        let d = ElfDesign::parse("seed = 3\ncoat = gingham cream red\nmittens = none\nscarf = none\n", 1, 1.0);
        let mut loom = Loom::default();
        let t = panel();
        let l = loom.layout(t, Part::Shirt, 2);
        let wp = WEAVES.iter().position(|w| *w == Weave::Windowpane).unwrap();
        let (took, e) = loom.grab(l.dial.mark(wp), t, Part::Shirt, &d);
        let e = e.expect("a tap on the windowpane well rewaves the coat");
        assert!(took && e.outfit.coat.spec.weave == Weave::Windowpane);
        assert_eq!(e.outfit.coat.spec.inks, d.outfit.coat.spec.inks, "in its own colours");
        loom.let_go();
        // drag the second ink's tack to the wheel's far side
        let tip = l.wheel.point(Lch::of(e.outfit.coat.spec.inks[1]));
        let (took, _) = loom.grab(tip, t, Part::Shirt, &e);
        assert!(took, "the tack is taken");
        let f = loom.drag(l.wheel.c.sub(tip.sub(l.wheel.c)), t, Part::Shirt, &e).expect("moved");
        let c = f.outfit.coat.spec.inks[1];
        assert!(c.iter().all(|x| *x <= CAP + 1e-4), "under the house ceiling: {c:?}");
        assert!((Lch::of(c).l - Lch::of(e.outfit.coat.spec.inks[1]).l).abs() < 0.08, "the wheel keeps lightness (near enough, under the ceiling)");
        loom.let_go();
        // the mittens chip gives a pair to an elf with none
        let lp = loom.layout(t, Part::Pants, 1);
        // the hat: its size slider and what's under it
        let lw = loom.layout(t, Part::Woollies, 1);
        let (_, h) = loom.grab(lw.under[1].c, t, Part::Woollies, &f);
        assert_eq!(h.expect("bald").under_hat, Some(false), "the hat in hand: a tap on the dome: bald under there");
        let (_, h) = loom.grab(lw.hat.point(1.0), t, Part::Woollies, &f);
        let g = &crate::genome::ELF_GENES[crate::genome::EG::HatSize as usize];
        assert!((h.expect("sized").genome.get(crate::genome::EG::HatSize) - g.hi).abs() < 1e-4, "the full sock");
        loom.let_go();
        let (_, g) = loom.grab(lp.chips[1].c, t, Part::Pants, &f);
        assert!(g.expect("a pair").wardrobe.mittens.is_some());
        assert_eq!(loom.piece(Part::Pants), Some(Piece::Mittens));
        // the dice: a fresh swatch, a new one each time
        let r0 = loom.layout(t, Part::Woollies, 1).dice.c;
        loom.grab(r0, t, Part::Woollies, &f);
        let a1 = loom.fresh.as_ref().map(|s| s.recipe());
        loom.grab(r0, t, Part::Woollies, &f);
        assert!(a1.is_some() && a1 != loom.fresh.as_ref().map(|s| s.recipe()), "each roll its own");
    }

    #[test]
    fn a_band_s_dial_picks_its_motif_and_its_none_takes_it_off() {
        let d = ElfDesign::parse("seed = 3\nhat.trim = zigzag cream red\n", 1, 1.0);
        let mut loom = Loom::default();
        let t = panel();
        let l0 = loom.layout(t, Part::Woollies, 2);
        loom.grab(l0.chips[1].c, t, Part::Woollies, &d);
        assert_eq!(loom.piece(Part::Woollies), Some(Piece::HatBand));
        let dial = Dial { n: MOTIFS.len(), ..l0.dial };
        let (_, e) = loom.grab(dial.mark(3), t, Part::Woollies, &d);
        assert_eq!(e.expect("holly").outfit.hat_trim.map(|t| t.motif), Some(Motif::Holly));
        loom.let_go();
        let (_, e) = loom.grab(dial.mark(0), t, Part::Woollies, &d);
        assert!(e.expect("bare").outfit.hat_trim.is_none(), "the empty well takes the band off");
    }

    #[test]
    fn every_widget_fits_its_panel_at_any_shape() {
        for (w, h) in [(0.85, 0.75), (0.6, 0.9), (1.4, 0.5), (0.9, 0.35)] {
            let t = Rect { c: Vec2::new(0.0, 0.0), h: Vec2::new(w, h) };
            for part in [Part::Woollies, Part::Shirt, Part::Pants] {
                let l = Loom::default().layout(t, part, 5);
                let inside = |c: Vec2, r: f32| (c.x - t.c.x).abs() + r <= t.h.x + 1e-3 && (c.y - t.c.y).abs() + r <= t.h.y + 1e-3;
                for r in l.chips.iter().chain([&l.dice, &l.fresh]) { assert!(inside(r.c, r.h.x), "{w}x{h} {part:?}: a chip"); }
                assert!(inside(l.dial.c, l.dial.span()), "{w}x{h} {part:?}: the dial");
                // the wheel is lopsided round its grey (it stops at the screen's real edge): check its rim
                for k in 0..36 {
                    let hue = std::f32::consts::TAU * k as f32 / 36.0;
                    let edge = l.wheel.point(super::super::oklch::cusp(hue));
                    assert!(inside(edge, 0.0), "{w}x{h} {part:?}: the wheel's rim at hue {k}");
                }
                assert!(l.chips.last().unwrap().c.x + l.chips[0].h.x < l.dice.c.x - l.dice.h.x, "{w}x{h} {part:?}: chips clear of the dice");
            }
        }
    }
}
