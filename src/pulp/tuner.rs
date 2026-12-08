// pulp::tuner — a species' finish, part by part (session 4: "click a penguin,
// then its cheek, open the loom and make it tartan pinks with a frost shader
// texture in adjustable size"). Opened by the Space picker on any animal or
// thing; every edit is for the whole species.
//
// Wordless, like all of PULP. On the left, the species' shots side by side
// in still glasses (penguins and bears front and side, pines trimmed and
// natural, the rest side on), the part in hand blinking the lit yellow when
// it's picked (four times in a second), then in its own paint. Under them a
// chip per part: a tiny portrait with that part washed, because a tux and a
// flipper are the same black and a swatch alone couldn't tell them apart
// (the chip in hand blinks with the glasses, then shows its paint too). Under those, the effect samples (none, then frost, glitter,
// flock, metal leaf, ice, stained glass, hard candy), each a small picture
// in the part's own inks: tap one for the part in hand, or drag it onto any
// part in a glass; and the effect's size slider. On the right, the bolt (the
// loom's dial, sliders, wheel and lanes) for the part in hand, tethered to
// it by one hairline; under it the swatch book (the designer's, the same six
// cells: drag a cell onto a part to dress it, or a part onto a cell to keep
// its cloth), led by the loom's dice and the fresh swatch they roll (a tap
// on it dresses the part in hand; drag it onto any part, or into a cell to
// keep it: Dustan, 12-07). At the chips' end, the wastebin with the species' original
// peeking out of it (Dustan, session 4's end): a part dropped in the bin
// gets its original back; the original dragged out onto a glass puts the
// whole species back. Above the bolt, the species dial: a half-round window
// in pewter onto a wheel of coloured quarters, each with its species sitting
// in its current paint; a tap on the half quarter showing at either edge
// turns the wheel to that species (so a rare fox can be painted without
// waiting for one to cross the stage). Top right, the designer's three:
// door, restore, floppy.
//
// Headless: it lays out, draws, says what's under a point, and turns a hand
// into (part, finish) edits. The keybox keeps the draft paint shop.

use super::bolt::{self, Bolt, C_CHIP_RIM, C_LIT};
use super::designer::Rect;
use super::glyphs;
use super::keybox::{rounded, tri};
use super::palette::{self, Dial, Lanes, Slider, Wheel};
use super::sitter::{shots, Sitter};
use crate::draw::{GpuVertex, VertexBuffers};
use crate::fabric::{Cloth, WEAVES};
use crate::swatch::{Book, Swatch};
use crate::livery::{tagged, Effect, Finish, Overlay, PaintShop, Part, Species, Takes, EFFECTS, FX_SCALE_MAX, FX_SCALE_MIN};
use crate::sim::Vec2;
use std::f32::consts::TAU;

const C_PANEL: [f32; 4] = [0.03, 0.04, 0.07, 0.88];
const C_GLASS: [f32; 4] = [0.05, 0.06, 0.10, 0.92];
const C_CHIP: [f32; 4] = [0.04, 0.05, 0.09, 0.92];
const C_WASH: [f32; 4] = [1.00, 0.66, 0.18, 0.34];
const C_TETHER: [f32; 4] = [1.00, 0.80, 0.36, 0.75];
/// A part with no stock ink (rolled one by one: a pine's needles, a box's paper) shows this until finished.
const NEUTRAL: [f32; 3] = [0.30, 0.30, 0.30];
const MARGIN: f32 = 0.05;
/// The dial's ring: each species the tuner paints, then covered spots for animals not made yet (the walrus,
/// gyrfalcon, puffin, lemming of session 4's last morning). A covered spot shows at the window's edge as a hint
/// and is never landed on: the wheel slips on past it.
const DIAL: [Option<Species>; 12] = [
    Some(Species::Bear), Some(Species::Penguin), Some(Species::Reindeer), Some(Species::Fox), Some(Species::Muskox),
    Some(Species::Pine), Some(Species::GiftBox), Some(Species::Den), None, None, None, None,
];
/// Each entry's quarter colour: the species' own, not the quarter's, so the endless wheel's trick never shows.
const DIAL_INK: [[f32; 3]; 12] = [
    [0.24, 0.33, 0.46], [0.32, 0.28, 0.46], [0.46, 0.29, 0.24], [0.20, 0.40, 0.35], [0.46, 0.36, 0.17],
    [0.26, 0.40, 0.17], [0.46, 0.26, 0.35], [0.36, 0.36, 0.34], [0.17, 0.18, 0.20], [0.17, 0.18, 0.20], [0.17, 0.18, 0.20], [0.17, 0.18, 0.20],
];
const DIAL_TRIM: f32 = 0.028; // the pewter band's width round the dial's window
const DIAL_EASE: f32 = 11.0; // the wheel's turn eases in at this rate (1/s): about a third of a second a quarter
// the trim: pewter more than chrome (paper colours stay at or under 0.61)
const C_PEWTER: [f32; 4] = [0.38, 0.39, 0.41, 1.0];
const C_PEWTER_HI: [f32; 4] = [0.55, 0.56, 0.58, 1.0];
const C_PEWTER_LO: [f32; 4] = [0.13, 0.14, 0.16, 1.0];

/// Where the dial's entry `i` (any whole number: the wheel has no end) sits in DIAL.
fn ring(i: i32) -> usize { i.rem_euclid(DIAL.len() as i32) as usize }
const SPLIT: f32 = 0.56; // the share of the width the glasses, chips and samples take

/// What a hand holds on the tuner.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hold { Bolt(bolt::Knob), FxScale, Tint }

/// What a hand carries across the tuner.
#[derive(Clone, Debug)]
enum Carry {
    Effect(Option<Effect>), // an effect sample (None: the "no effect" sample)
    Swatch(Swatch),         // a swatch from the book
    Part(u8),               // a part's own cloth (dropped on a book cell, kept there; in the bin, its original back)
    Original,               // the species' original, lifted out of the bin (dropped on a glass: the whole species back)
    Fresh(Swatch),          // the dice's roll: dropped on a part, it dresses it; in a book cell, kept; tapped, the part in hand wears it
}

/// What a let-go did: an edit to a part, a book cell to keep a swatch in, a part to put back to its original
/// (dropped in the bin), or the whole species put back (its original dragged out onto a glass).
#[derive(Clone, Debug, Default)]
pub struct Drop { pub edit: Option<(Part, Finish)>, pub keep: Option<(usize, Swatch)>, pub clear: Option<Part>, pub original: bool }

/// What a press did that its owner must act on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Press { Nothing, Took, Back, Restore, Save }

struct Lay {
    glasses: Vec<Rect>,
    chips: Vec<Rect>,
    samples: Vec<Rect>, // none, then each effect
    fx_scale: Slider,
    tools: Rect,
    bolt: Bolt,
    tint: (Vec2, f32), // a part that tints each one's own colour (baubles): the tint disc, in the tools panel
    book: Vec<Rect>,   // the swatch book's cells, under the tools panel
    dice: Rect,        // the dice, at the book row's head
    fresh: Rect,       // the swatch they rolled, beside them
    bin: Rect,          // the wastebin, at the chips' end
    dial: (Vec2, f32),  // the dial's window: the middle of its flat foot, and its radius (the trim lies outside it)
    back: Rect,
    restore: Rect,
    save: Rect,
}

pub struct Tuner {
    pub species: Species,
    aspect: f32,
    pub part: u8,                                  // the part in hand (its index in the species' catalogue)
    sitters: Vec<Sitter>,
    best: Vec<usize>,                              // per part: the shot showing most of it (its chip's portrait)
    held: Option<Hold>,
    carry: Option<(Carry, Vec2, bool)>,            // something in hand: what, where the pointer is, moved yet
    pub wrote_at: Option<f32>,                     // the floppy's pencil (as the designer's)
    picks: u32,                                    // parts picked so far (a chip, or the part in a glass): each blinks
    blinked: std::cell::Cell<(u32, f32)>,          // the pick the drawing last saw, and when it saw it (blink's clock)
    dial_at: i32,                                  // the dial's turn, in quarters, no end: DIAL[ring(dial_at)] sits at the top
    dial_shown: std::cell::Cell<Option<(f32, f32)>>, // where the drawing has the wheel (easing after dial_at), and when
    faces: Vec<Option<Sitter>>,                    // per DIAL entry, its quarter's sitter
    fresh: Option<Swatch>,                         // the dice's last roll, waiting
    rolls: u64,                                    // how many times the dice have gone (each roll its own seed)
}

/// Triangles of `geo` from index `i0` whose corners carry part `k`'s tag.
fn tagged_tris(geo: &VertexBuffers<GpuVertex, u32>, i0: usize, k: u8) -> Vec<[[f32; 2]; 3]> {
    let mut seen = std::collections::HashSet::new();
    geo.indices[i0..].chunks_exact(3).filter_map(|t| {
        let v: [GpuVertex; 3] = std::array::from_fn(|j| geo.vertices[t[j] as usize]);
        if !v.iter().all(|v| tagged(v.fx) == Some(k)) { return None; }
        let tri = v.map(|v| v.pos);
        let key: [i32; 6] = std::array::from_fn(|j| (tri[j / 2][j % 2] * 1e5) as i32);
        seen.insert(key).then_some(tri)
    }).collect()
}

fn holds(t: &[[f32; 2]; 3], p: [f32; 2]) -> bool {
    let side = |u: [f32; 2], v: [f32; 2]| (v[0] - u[0]) * (p[1] - u[1]) - (v[1] - u[1]) * (p[0] - u[0]);
    let (d0, d1, d2) = (side(t[0], t[1]), side(t[1], t[2]), side(t[2], t[0]));
    (d0 >= 0.0 && d1 >= 0.0 && d2 >= 0.0) || (d0 <= 0.0 && d1 <= 0.0 && d2 <= 0.0)
}

impl Tuner {
    // roadmap: a sitter per shot, and for each part the shot that shows the
    // most of it (counted as tagged triangles in a stock drawing), so a chip's
    // portrait is one where its part can be seen.
    fn seat(species: Species) -> (Vec<Sitter>, Vec<usize>) {
        let sitters: Vec<Sitter> = shots(species).iter().map(|s| Sitter::new(*s)).collect();
        let shop = PaintShop::stock_ref();
        let best = (0..species.parts().len() as u8).map(|k| {
            (0..sitters.len()).max_by_key(|j| {
                let mut g = VertexBuffers::new();
                sitters[*j].draw(&mut g, 1.0, Vec2::new(0.0, 0.0), Vec2::new(1.0, 1.0), shop);
                tagged_tris(&g, 0, k).len()
            }).unwrap_or(0)
        }).collect();
        (sitters, best)
    }

    /// The tuner on a species: seated, and the dial turned to it (a sitter in each of the dial's quarters too).
    pub fn open(species: Species, aspect: f32) -> Tuner {
        let (sitters, best) = Self::seat(species);
        let dial_at = DIAL.iter().position(|d| *d == Some(species)).unwrap_or(0) as i32;
        let faces = DIAL.iter().map(|d| d.map(|s| Sitter::new(shots(s)[0]))).collect();
        Tuner { species, aspect, part: 0, sitters, best, held: None, carry: None, wrote_at: None, picks: 1, blinked: std::cell::Cell::new((0, 0.0)),
            dial_at, dial_shown: std::cell::Cell::new(None), faces, fresh: None, rolls: 0 }
    }

    // roadmap: turn the dial a quarter `d` (+1 brings the right-hand
    // neighbour to the top, -1 the left), on past any covered spot, then sit
    // the species now at the top: its own shots, its first part in hand.
    // Nothing is lost: every species' wet paint waits in the draft until saved.
    fn turn_dial(&mut self, d: i32) {
        let mut at = self.dial_at + d;
        while DIAL[ring(at)].is_none() { at += d; }
        self.dial_at = at;
        let Some(s) = DIAL[ring(at)] else { return };
        if s != self.species {
            (self.sitters, self.best) = Self::seat(s);
            self.species = s;
            self.part = 0;
            self.picks += 1;
        }
        self.held = None;
        self.carry = None;
    }

    pub fn resize(&mut self, aspect: f32) { self.aspect = aspect; }

    /// The bolt as laid now, for tests elsewhere in PULP.
    #[cfg(test)]
    pub fn lay_for_test(&self) -> Bolt { self.lay().bolt }
    /// Where the bin sits and the middle of the first glass, for tests elsewhere in PULP.
    #[cfg(test)]
    pub fn bin_and_glass_for_test(&self) -> (Vec2, Vec2) { let l = self.lay(); (l.bin.c, l.glasses[0].c) }
    /// A point on the dial's right-hand (+1) or left-hand (-1) half quarter, for tests elsewhere in PULP.
    #[cfg(test)]
    pub fn dial_edge_for_test(&self, d: i32) -> Vec2 { let (c, r) = self.lay().dial; c.add(Vec2::new(d as f32 * 0.7 * r, 0.25 * r)) }

    fn part_id(&self, k: u8) -> Part { Part { species: self.species, k } }

    /// The part's finish as shown: its own, or its stock as a plain cloth (a rolled part: the roll its sitter shows).
    pub fn finish(&self, shop: &PaintShop, k: u8) -> Finish {
        let p = self.part_id(k);
        let rolled = self.sitters.iter().find_map(|s| s.rolled(k)).unwrap_or(NEUTRAL);
        shop.get(p).cloned().unwrap_or_else(|| Finish::plain(shop.ink(p, rolled)))
    }

    // roadmap: the screen. Left of SPLIT: the glasses across the top three
    // fifths, the part chips in a row under them with the bin at the row's
    // end, the effect samples and the size slider in a row at the foot.
    // Right: the tools panel, its upper part the weave dial with the sliders
    // and direction chips beside it, its lower part the wheel and the lanes
    // (as the loom lays them). Above the panel, the species dial at its left
    // and the three buttons at the top right corner; the dial as big as the
    // room between them allows.
    fn lay(&self) -> Lay {
        let a = self.aspect;
        let (x0, x1) = (-a + MARGIN, -a + 2.0 * a * SPLIT);
        let n = self.sitters.len().max(1);
        let gw = (x1 - x0) / n as f32;
        let (gy0, gy1) = (-0.30, 0.92);
        let glasses = (0..n).map(|j| Rect { c: Vec2::new(x0 + gw * (j as f32 + 0.5), 0.5 * (gy0 + gy1)), h: Vec2::new(0.47 * gw, 0.5 * (gy1 - gy0)) }).collect();
        let np = self.species.parts().len().max(1);
        let bin = Rect { c: Vec2::new(x1 - 0.09, -0.47), h: Vec2::new(0.07, 0.10) };
        let cx1 = bin.c.x - bin.h.x - 0.03; // the chips stop short of the bin
        let ch = (0.5 * (cx1 - x0) / np as f32 * 0.86).min(0.11);
        let chips = (0..np).map(|k| Rect { c: Vec2::new(x0 + (cx1 - x0) * (k as f32 + 0.5) / np as f32, -0.47), h: Vec2::new(ch, ch) }).collect();
        let ns = EFFECTS.len() + 1;
        let sw = 0.66 * (x1 - x0);
        let sh = (0.5 * sw / ns as f32 * 0.84).min(0.075);
        let samples = (0..ns).map(|k| Rect { c: Vec2::new(x0 + sw * (k as f32 + 0.5) / ns as f32, -0.80), h: Vec2::new(sh, sh) }).collect();
        let fx_scale = Slider { c: Vec2::new(x0 + sw + 0.5 * (x1 - x0 - sw), -0.80), half: 0.30 * (x1 - x0 - sw) };
        let tools = Rect { c: Vec2::new(0.5 * (x1 + MARGIN + a - MARGIN), -0.03), h: Vec2::new(0.5 * (a - MARGIN - x1 - MARGIN), 0.67) };
        let slots = crate::swatch::CELLS + 2; // the dice, the fresh swatch, then the book's cells
        let cell = (tools.h.x / slots as f32 * 0.8).min(0.075);
        let slot = |k: usize| Rect { c: Vec2::new(tools.c.x - tools.h.x + tools.h.x * 2.0 * (k as f32 + 0.5) / slots as f32, -0.84), h: Vec2::new(cell, cell) };
        let (dice, fresh) = (slot(0), slot(1));
        let book = (0..crate::swatch::CELLS).map(|k| slot(k + 2)).collect();
        // the bolt, laid as the loom lays it
        let pad = 0.03;
        let (tx0, tx1, ty1) = (tools.c.x - tools.h.x + pad, tools.c.x + tools.h.x - pad, tools.c.y + tools.h.y - pad);
        let height = 2.0 * tools.h.y - 2.0 * pad;
        let w = tx1 - tx0;
        let mid_h = 0.42 * height;
        let dial = Dial::fit(Vec2::new(tx0 + 0.27 * w, ty1 - 0.5 * mid_h), Vec2::new(0.25 * w, 0.48 * mid_h), WEAVES.len());
        let sl = |k: f32| Slider { c: Vec2::new(tx0 + 0.77 * w, ty1 - mid_h * (0.12 + 0.18 * k)), half: 0.14 * w };
        let dy = ty1 - mid_h * 0.85;
        let dh = (0.1 * mid_h).min(0.04);
        let dirs = std::array::from_fn(|k| Rect { c: Vec2::new(tx0 + 0.60 * w + dh + k as f32 * 2.6 * dh, dy), h: Vec2::new(dh, dh) });
        let bot_top = ty1 - mid_h - pad;
        let bot_h = bot_top - (tools.c.y - tools.h.y + pad);
        let wheel = Wheel::fit(Vec2::new(tx0 + 0.33 * w, bot_top - 0.5 * bot_h), Vec2::new(0.31 * w, 0.48 * bot_h));
        let lanes = Lanes { c: Vec2::new(tx0 + 0.80 * w, bot_top - 0.5 * bot_h), h: Vec2::new(0.17 * w, 0.44 * bot_h), n: 1 };
        let bolt = Bolt { dial, scale: sl(0.0), width: sl(1.0), turn: sl(2.0), dirs, wheel, lanes };
        let b = 0.05;
        let btn = |k: f32| Rect { c: Vec2::new(a - MARGIN - b - k * 2.4 * b, 0.94 - b * 0.2), h: Vec2::new(b, b) };
        let tint = (tools.c, 0.34 * tools.h.x.min(tools.h.y));
        // the dial: its foot a little above the panel; as wide as the gap to the buttons allows, as tall as the screen
        let (foot, left) = (tools.c.y + tools.h.y + 0.05, tools.c.x - tools.h.x + 0.04);
        let room = btn(2.0).c.x - btn(2.0).h.x - 0.04 - left;
        let r = (0.5 * room - DIAL_TRIM).min(0.99 - foot - DIAL_TRIM).min(0.30);
        let dial = (Vec2::new(left + DIAL_TRIM + r, foot), r);
        Lay { glasses, chips, samples, fx_scale, tools, bolt, tint, book, dice, fresh, bin, dial, back: btn(2.0), restore: btn(1.0), save: btn(0.0) }
    }

    /// The bolt as laid for a cloth of `n` inks.
    fn bolt_for(l: &Lay, n: usize) -> Bolt { Bolt { lanes: Lanes { n: n.max(1), ..l.bolt.lanes }, ..l.bolt } }

    // roadmap: which part is under `p` in the glasses: each glass's shot is
    // drawn again where it sits, and its triangles asked topmost first for
    // the first one with a part's tag (an eye or an ink rim carries none, so
    // a click there finds the part beneath it).
    fn part_at(&self, p: Vec2, shop: &PaintShop) -> Option<u8> {
        let l = self.lay();
        let (j, r) = l.glasses.iter().enumerate().find(|(_, r)| r.has(p))?;
        let mut g = VertexBuffers::new();
        self.sitters[j].draw(&mut g, self.aspect, r.c, r.h.scale(1.8), shop);
        let q = [p.x / self.aspect, p.y];
        g.indices.chunks_exact(3).rev().find_map(|t| {
            let v: [GpuVertex; 3] = std::array::from_fn(|j| g.vertices[t[j] as usize]);
            let k = tagged(v[0].fx)?;
            holds(&v.map(|v| v.pos), q).then_some(k)
        })
    }

    // ---- the hand ----

    // roadmap: a press. A button says so. A part (in a glass, or its chip)
    // goes into hand. An effect sample is picked up (a tap without moving
    // will lay it on the part in hand when let go; a drag lays it wherever it's
    // dropped). The effect slider and the bolt's knobs are taken and moved at
    // once. Returns what the press was, and an edit if it made one.
    pub fn grab(&mut self, p: Vec2, shop: &PaintShop, book: &Book) -> (Press, Option<(Part, Finish)>) {
        let l = self.lay();
        if l.back.has(p) { return (Press::Back, None); }
        if l.restore.has(p) { return (Press::Restore, None); }
        if l.save.has(p) { return (Press::Save, None); }
        // the dial: a half quarter at either edge turns that way (the one at the top is the one in hand already)
        let (dc, dr) = l.dial;
        let q = p.sub(dc);
        if q.y >= 0.0 && q.len() <= dr + DIAL_TRIM {
            if q.x.abs() > 0.38 * dr { self.turn_dial(if q.x > 0.0 { 1 } else { -1 }); return (Press::Took, None); }
            return (Press::Nothing, None);
        }
        // the bin: the original comes out of it (a bin with nothing to give back gives nothing)
        if l.bin.has(p) {
            if shop.livery(self.species).is_stock() { return (Press::Nothing, None); }
            self.carry = Some((Carry::Original, p, false));
            return (Press::Took, None);
        }
        if l.dice.has(p) {
            self.rolls += 1;
            self.fresh = Some(super::loom::roll_swatch(self.rolls, false));
            return (Press::Took, None);
        }
        if let (true, Some(sw)) = (l.fresh.has(p), &self.fresh) {
            self.carry = Some((Carry::Fresh(sw.clone()), p, false));
            return (Press::Took, None);
        }
        if let Some(Some(sw)) = l.book.iter().position(|r| r.has(p)).and_then(|k| book.get(k)) {
            self.carry = Some((Carry::Swatch(sw.clone()), p, false));
            return (Press::Took, None);
        }
        // a part (its chip, or itself in a glass) comes into hand, and is carried: dragged onto a book cell it's kept
        if let Some(k) = l.chips.iter().position(|r| r.has(p)) {
            self.part = k as u8;
            self.picks += 1;
            self.carry = Some((Carry::Part(k as u8), p, false));
            return (Press::Took, None);
        }
        if let Some(k) = l.samples.iter().position(|r| r.has(p)) {
            self.carry = Some((Carry::Effect(if k == 0 { None } else { Some(EFFECTS[k - 1]) }), p, false));
            return (Press::Took, None);
        }
        if let Some(k) = self.part_at(p, shop) {
            self.part = k;
            self.picks += 1;
            self.carry = Some((Carry::Part(k), p, false));
            return (Press::Took, None);
        }
        let f = self.finish(shop, self.part);
        if f.over.is_some() && l.fx_scale.has(p) {
            self.held = Some(Hold::FxScale);
            return (Press::Took, self.turn(Hold::FxScale, p, &l, &f));
        }
        let takes = self.part_id(self.part).def().takes;
        if takes == Takes::Tint {
            if p.sub(l.tint.0).len() > l.tint.1 * 1.1 { return (Press::Nothing, None); }
            self.held = Some(Hold::Tint);
            return (Press::Took, self.turn(Hold::Tint, p, &l, &f));
        }
        let cloth = takes == Takes::Cloth;
        let bolt = Self::bolt_for(&l, f.cloth.spec.inks.len());
        let knob = bolt.knob_at(p, cloth.then_some(&f.cloth.spec), &f.cloth.spec.inks).filter(|k| cloth || *k != bolt::Knob::Dial);
        match knob {
            Some(k) => { self.held = Some(Hold::Bolt(k)); (Press::Took, self.turn(Hold::Bolt(k), p, &l, &f)) }
            None => (Press::Nothing, None),
        }
    }

    /// The pointer moved: a held knob follows it; a carried sample rides along.
    pub fn drag(&mut self, p: Vec2, shop: &PaintShop) -> Option<(Part, Finish)> {
        if let Some((_, at, moved)) = self.carry.as_mut() {
            if p.sub(*at).len() > 0.01 { *moved = true; }
            *at = p;
            return None;
        }
        let hold = self.held?;
        let l = self.lay();
        let f = self.finish(shop, self.part);
        self.turn(hold, p, &l, &f)
    }

    /// The part a drop at `p` lands on: its chip, or itself in a glass.
    fn part_under(&self, p: Vec2, shop: &PaintShop) -> Option<u8> {
        self.lay().chips.iter().position(|r| r.has(p)).map(|k| k as u8).or_else(|| self.part_at(p, shop))
    }

    // roadmap: let go. An effect sample lands: a tap (it never moved) on the
    // part in hand; a drag on the part it's dropped on (which comes into hand
    // too), or nowhere off every part; "none" takes the effect off. A book
    // swatch dragged onto a part dresses it in the swatch's cloth (its tint
    // and effect kept; a colour-only part takes the cloth's ground; a part
    // that only tints takes nothing). A part dragged onto a book cell is
    // kept there as a swatch of its cloth; dropped in the bin, it has its
    // original back. The original carried out of the bin and dropped on a
    // glass puts the whole species back. Anything else held is let go.
    pub fn let_go(&mut self, p: Vec2, shop: &PaintShop) -> Drop {
        self.held = None;
        let Some((carry, _, moved)) = self.carry.take() else { return Drop::default() };
        match carry {
            Carry::Effect(effect) => {
                let Some(k) = (if moved { self.part_under(p, shop) } else { Some(self.part) }) else { return Drop::default() };
                self.part = k;
                let mut f = self.finish(shop, k);
                let scale = f.over.map_or(1.0, |o| o.scale);
                f.over = effect.map(|e| Overlay { effect: e, scale, strength: 1.0 });
                Drop { edit: Some((self.part_id(k), f)), ..Drop::default() }
            }
            Carry::Swatch(sw) => {
                let (true, Some(k)) = (moved, self.part_under(p, shop)) else { return Drop::default() };
                self.dress(shop, k, sw)
            }
            Carry::Fresh(sw) => {
                let l = self.lay();
                if moved {
                    if let Some(cell) = l.book.iter().position(|r| r.has(p)) { return Drop { keep: Some((cell, sw)), ..Drop::default() }; }
                }
                let Some(k) = (if moved { self.part_under(p, shop) } else { Some(self.part) }) else { return Drop::default() };
                self.dress(shop, k, sw)
            }
            Carry::Original => {
                let on = moved && self.lay().glasses.iter().any(|r| r.has(p));
                Drop { original: on, ..Drop::default() }
            }
            Carry::Part(k) => {
                if moved && self.lay().bin.has(p) { return Drop { clear: Some(self.part_id(k)), ..Drop::default() }; }
                let Some(cell) = moved.then(|| self.lay().book.iter().position(|r| r.has(p))).flatten() else { return Drop::default() };
                if self.part_id(k).def().takes == Takes::Tint { return Drop::default(); }
                Drop { keep: Some((cell, Swatch::Cloth(self.finish(shop, k).cloth))), ..Drop::default() }
            }
        }
    }

    // roadmap: what a held knob at `p` makes of the part in hand: the effect
    // slider's share along a log ladder (as pack_fx steps it), or the bolt's
    // own turn of the cloth or of one ink (a cloth of one ink recoloured stays
    // plain). None when nothing changes.
    fn turn(&self, hold: Hold, p: Vec2, l: &Lay, f: &Finish) -> Option<(Part, Finish)> {
        let mut g = f.clone();
        match hold {
            Hold::Tint => {
                let t = super::oklch::tint_at(l.tint.0, l.tint.1, p);
                if t == f.tint { return None; }
                g.tint = t;
            }
            Hold::FxScale => {
                let t = ((p.x - (l.fx_scale.c.x - l.fx_scale.half)) / (2.0 * l.fx_scale.half)).clamp(0.0, 1.0);
                let o = g.over.as_mut()?;
                o.scale = FX_SCALE_MIN * (FX_SCALE_MAX / FX_SCALE_MIN).powf(t);
            }
            Hold::Bolt(k) => {
                let bolt = Self::bolt_for(l, f.cloth.spec.inks.len());
                let spec = match Bolt::ink_of(k) {
                    Some(i) => { let mut s = f.cloth.spec.clone(); *s.inks.get_mut(i)? = bolt.turn_ink(k, p, *f.cloth.spec.inks.get(i)?)?; s }
                    None => bolt.turn_cloth(k, p, &f.cloth.spec)?,
                };
                g.cloth = Cloth::from_spec(spec);
            }
        }
        Some((self.part_id(self.part), g))
    }

    // ---- drawing ----

    // roadmap: in the order of the roadmap at the top: the glasses with their
    // shots and the part in hand washed (noting where its middle is, for the
    // tether), the chips, the samples and the effect slider, the tools panel
    // with the bolt, the tether from the part to the panel's edge, the bin,
    // the species dial, the three buttons, and a carried thing under the
    // pointer, last, on top. Something about to go back to its original (a
    // part held over the bin, the original held over a glass) is shown so
    // already, everywhere: let go elsewhere and nothing happened.
    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, shop: &PaintShop, book: &Book, dirty: bool, now: f32) {
        let a = self.aspect;
        let l = self.lay();
        let worn = shop;
        let preview: Option<PaintShop> = match &self.carry {
            Some((Carry::Original, at, true)) if l.glasses.iter().any(|r| r.has(*at)) => {
                let mut s = shop.clone();
                s.put(crate::livery::Livery::stock(self.species));
                Some(s)
            }
            Some((Carry::Part(k), at, true)) if l.bin.has(*at) => { let mut s = shop.clone(); s.clear(self.part_id(*k)); Some(s) }
            _ => None,
        };
        let shop = preview.as_ref().unwrap_or(shop);
        let f = self.finish(shop, self.part);
        let mut anchor: Option<Vec2> = None;
        // a new pick starts the part blinking (picker::blink): yellow four times in a second, then its own paint
        if self.blinked.get().0 != self.picks { self.blinked.set((self.picks, now)); }
        let lit = super::picker::blink(now - self.blinked.get().1);
        for (j, r) in l.glasses.iter().enumerate() {
            rounded(geo, a, r.c, r.h, 0.04, C_GLASS);
            let (i0, v0) = (geo.indices.len(), geo.vertices.len());
            self.sitters[j].draw(geo, a, r.c, r.h.scale(1.8), shop);
            let tris = tagged_tris(geo, i0, self.part);
            if !tris.is_empty() { // the last glass that shows it: the nearest the panel, so the tether crosses no other
                let n = tris.len() as f32 * 3.0;
                let s = tris.iter().flatten().fold([0.0f32; 2], |s, p| [s[0] + p[0], s[1] + p[1]]);
                anchor = Some(Vec2::new(s[0] / n * a, s[1] / n));
            }
            if lit > 0.0 { light(geo, v0, self.part, [C_WASH[0], C_WASH[1], C_WASH[2], C_WASH[3] * lit]); }
        }
        for (k, r) in l.chips.iter().enumerate() {
            rounded(geo, a, r.c, r.h, r.h.x * 0.25, if k as u8 == self.part { C_LIT } else { C_CHIP_RIM });
            rounded(geo, a, r.c, r.h.scale(0.88), r.h.x * 0.2, C_CHIP);
            let v0 = geo.vertices.len();
            self.sitters[self.best[k]].draw(geo, a, r.c, r.h.scale(1.6), shop);
            // (the others keep their wash: it's how a tux chip and a flipper chip tell apart. The one in hand
            // blinks with the glasses and then shows its paint; its lit rim says it's the one)
            let w = if k as u8 == self.part { lit } else { 1.0 };
            if w > 0.0 { light(geo, v0, k as u8, [C_WASH[0], C_WASH[1], C_WASH[2], 0.55 * w]); }
        }
        let inks = f.cloth.spec.inks.clone();
        // a sample shows its effect in the part's own inks, filled out with a few fixed ones so a one-ink part's
        // stained glass and candy still read as themselves
        let shown: Vec<[f32; 3]> = inks.iter().copied().chain([[0.58, 0.56, 0.50], [0.56, 0.08, 0.07], [0.06, 0.32, 0.12], [0.10, 0.25, 0.50]]).take(inks.len().max(4)).collect();
        let now_fx = f.over.map(|o| o.effect);
        for (k, r) in l.samples.iter().enumerate() {
            let e = if k == 0 { None } else { Some(EFFECTS[k - 1]) };
            rounded(geo, a, r.c, r.h, r.h.x * 0.25, if e == now_fx { C_LIT } else { C_CHIP_RIM });
            rounded(geo, a, r.c, r.h.scale(0.88), r.h.x * 0.2, C_CHIP);
            fx_icon(geo, a, r.c, 0.7 * r.h.x, e, &shown);
        }
        if let Some(o) = f.over {
            let t = (o.scale / FX_SCALE_MIN).ln() / (FX_SCALE_MAX / FX_SCALE_MIN).ln();
            l.fx_scale.draw(geo, a, t, Some((1.0 / FX_SCALE_MIN).ln() / (FX_SCALE_MAX / FX_SCALE_MIN).ln()), self.held == Some(Hold::FxScale));
            let e = 0.03;
            fx_icon(geo, a, l.fx_scale.point(0.0).sub(Vec2::new(2.0 * e + 0.02, 0.0)), 0.6 * e, Some(o.effect), &shown);
            fx_icon(geo, a, l.fx_scale.point(1.0).add(Vec2::new(2.0 * e + 0.02, 0.0)), 1.4 * e, Some(o.effect), &shown);
        }
        rounded(geo, a, l.tools.c, l.tools.h, 0.04, C_PANEL);
        let bolt = Self::bolt_for(&l, inks.len());
        let held = match self.held { Some(Hold::Bolt(k)) => Some(k), _ => None };
        match self.part_id(self.part).def().takes {
            Takes::Tint => palette::tint_disc(geo, a, l.tint.0, l.tint.1, f.tint, self.held == Some(Hold::Tint)),
            Takes::Cloth => { bolt.draw_cloth(geo, a, &f.cloth.spec, held); bolt.draw_inks(geo, a, &inks, held); }
            Takes::Ink => bolt.draw_inks(geo, a, &inks, held),
        }
        if let Some(from) = anchor {
            let to = Vec2::new(l.tools.c.x - l.tools.h.x, from.y.clamp(l.tools.c.y - l.tools.h.y + 0.05, l.tools.c.y + l.tools.h.y - 0.05));
            palette::stroke(geo, a, from, to, 0.004, C_TETHER);
            palette::disk(geo, a, from, 0.012, C_TETHER);
            palette::disk(geo, a, to, 0.008, C_TETHER);
        }
        // the dice and their roll (lit while there is one), then the swatch book: the designer's cells (a part or a
        // fresh roll being carried lights the cell it would be kept in)
        super::glyphs::dice(geo, a, l.dice.c, l.dice.h.scale(0.7), self.rolls, now);
        rounded(geo, a, l.fresh.c, l.fresh.h, l.fresh.h.x * 0.25, if self.fresh.is_some() { C_LIT } else { C_CHIP_RIM });
        rounded(geo, a, l.fresh.c, l.fresh.h.scale(0.88), l.fresh.h.x * 0.2, C_CHIP);
        if let Some(sw) = &self.fresh { crate::swatch::draw(geo, a, l.fresh.c, l.fresh.h.scale(0.78), sw); }
        let over_cell = match &self.carry { Some((Carry::Part(_) | Carry::Fresh(_), at, true)) => l.book.iter().position(|r| r.has(*at)), _ => None };
        for (k, r) in l.book.iter().enumerate() {
            rounded(geo, a, r.c, r.h, r.h.x * 0.25, if over_cell == Some(k) { C_LIT } else { C_CHIP_RIM });
            rounded(geo, a, r.c, r.h.scale(0.88), r.h.x * 0.2, C_CHIP);
            if let Some(Some(sw)) = book.get(k) { crate::swatch::draw(geo, a, r.c, r.h.scale(0.78), sw); }
        }
        self.draw_bin(geo, &l, worn);
        self.draw_dial(geo, &l, shop, now);
        for (r, b) in [(l.back, 0u8), (l.restore, 1), (l.save, 2)] {
            let blink = 0.5 + 0.5 * (now * 4.0).sin();
            let rim = if dirty && b == 2 { [0, 1, 2, 3].map(|i| C_CHIP_RIM[i] + (C_LIT[i] - C_CHIP_RIM[i]) * blink) } else { C_CHIP_RIM };
            let k = if b == 0 || dirty { 1.0 } else { 0.35 };
            let fade = |c: [f32; 4]| [c[0], c[1], c[2], c[3] * k];
            rounded(geo, a, r.c, r.h, r.h.x * 0.25, fade(rim));
            rounded(geo, a, r.c, r.h.scale(0.88), r.h.x * 0.2, fade(C_CHIP));
            let from = geo.vertices.len();
            let inner = r.h.scale(0.7);
            match b {
                0 => glyphs::door(geo, a, r.c, inner),
                1 => glyphs::restore(geo, a, r.c, inner),
                _ => match self.wrote_at.map(|t| (now - t) / super::keybox::SAVE_SHOW).filter(|u| *u < 1.0) {
                    Some(u) => glyphs::floppy_writing(geo, a, r.c, inner, u),
                    None => glyphs::floppy(geo, a, r.c, inner),
                },
            }
            for v in &mut geo.vertices[from..] { v.color[3] *= k; }
        }
        if let Some((carry, at, true)) = &self.carry {
            let at = *at;
            palette::disk(geo, a, at.sub(Vec2::new(-0.01, 0.012)), 0.05, [0.0, 0.0, 0.0, 0.35]);
            match carry {
                Carry::Effect(e) => fx_icon(geo, a, at, 0.045, *e, &shown),
                Carry::Swatch(sw) | Carry::Fresh(sw) => crate::swatch::draw(geo, a, at, Vec2::new(0.04, 0.04), sw),
                Carry::Part(k) => crate::swatch::draw(geo, a, at, Vec2::new(0.04, 0.04), &Swatch::Cloth(self.finish(worn, *k).cloth)),
                Carry::Original => { self.sitters[0].draw(geo, a, at, Vec2::new(0.09, 0.09), PaintShop::stock_ref()); }
            }
        }
    }

    // roadmap: a swatch onto part k (it's taken in hand): a cloth part wears
    // the cloth, an ink part its first ink, a tint part nothing (a bauble's
    // colour comes from the elves); a band's motif belongs on a hem, not a hide.
    fn dress(&mut self, shop: &PaintShop, k: u8, sw: Swatch) -> Drop {
        let Swatch::Cloth(c) = sw else { return Drop::default() };
        self.part = k;
        let mut f = self.finish(shop, k);
        match self.part_id(k).def().takes {
            Takes::Cloth => f.cloth = c,
            Takes::Ink => f.cloth = Cloth::plain(c.spec.inks.first().copied().unwrap_or(c.base)),
            Takes::Tint => return Drop::default(),
        }
        Drop { edit: Some((self.part_id(k), f)), ..Drop::default() }
    }

    // roadmap: the wastebin: a paper basket narrower at its foot, in the
    // dial's pewter, slats down its front and a rim across its mouth. While
    // the species wears any paint of its own, its original (the first shot,
    // in stock colours) stands in it, cut off at the rim so only its top half
    // shows above; with nothing to give back, the bin stands empty and dim.
    // A part held over it lights its rim; the original carried out leaves it
    // empty while it's gone.
    fn draw_bin(&self, geo: &mut VertexBuffers<GpuVertex, u32>, l: &Lay, shop: &PaintShop) {
        let (a, r) = (self.aspect, l.bin);
        let full = !shop.livery(self.species).is_stock();
        let over = matches!(&self.carry, Some((Carry::Part(_), at, true)) if r.has(*at));
        let out = matches!(&self.carry, Some((Carry::Original, _, true)));
        let rim = r.c.y + 0.45 * r.h.y;
        if full && !out {
            let i0 = geo.indices.len();
            self.sitters[0].draw(geo, a, Vec2::new(r.c.x, rim + 0.05 * r.h.y), Vec2::new(2.2 * r.h.x, 2.2 * r.h.x), PaintShop::stock_ref());
            crate::draw::clip_below(geo, i0, rim);
        }
        let dim = |c: [f32; 4]| if full { c } else { [c[0], c[1], c[2], 0.45 * c[3]] };
        let (tl, tr) = (Vec2::new(r.c.x - r.h.x, rim), Vec2::new(r.c.x + r.h.x, rim));
        let (bl, br) = (Vec2::new(r.c.x - 0.72 * r.h.x, r.c.y - r.h.y), Vec2::new(r.c.x + 0.72 * r.h.x, r.c.y - r.h.y));
        tri(geo, a, [tl, tr, br], dim(C_PEWTER));
        tri(geo, a, [tl, br, bl], dim(C_PEWTER));
        for k in 1..5 {
            let t = k as f32 / 5.0;
            palette::stroke(geo, a, tl.add(tr.sub(tl).scale(t)), bl.add(br.sub(bl).scale(t)), 0.004, dim(C_PEWTER_LO));
        }
        palette::stroke(geo, a, tl.sub(Vec2::new(0.008, 0.0)), tr.add(Vec2::new(0.008, 0.0)), 0.011, dim(if over { C_LIT } else { C_PEWTER_HI }));
    }

    // roadmap: the species dial. The wheel stands at `dial_at` quarters, eased
    // after with a little lag (the drawing's own clock, kept in a cell).
    // Entry i of the endless ring sits at angle 90 - 90(i - turn) degrees
    // about the middle of the window's flat foot: the one at the top is the
    // species in hand, a half of each neighbour shows at the edges, and the
    // ones turned under the foot are never drawn. That is the whole trick: an
    // entry is drawn where it is, so a quarter "becomes" another species only
    // while out of sight, and a ring of any length turns as if it had four
    // quarters. Each quarter: a fan in its entry's colour; its sitter, in its
    // current paint, drawn upright at the top place then turned about the
    // middle to its quarter (cut at the foot); a covered spot a ring of
    // dots. Then the trim: a pewter band round the half circle, a foot bar
    // with a chevron at each end (the way it turns), rivets, and a notch over
    // the top quarter.
    fn draw_dial(&self, geo: &mut VertexBuffers<GpuVertex, u32>, l: &Lay, shop: &PaintShop, now: f32) {
        use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};
        let a = self.aspect;
        let (c, r) = l.dial;
        let target = self.dial_at as f32;
        let turn = match self.dial_shown.get() {
            None => target,
            Some((t0, at)) => {
                let k = 1.0 - (-(now - at).clamp(0.0, 0.1) * DIAL_EASE).exp();
                let t = t0 + (target - t0) * k;
                if (target - t).abs() < 0.002 { target } else { t }
            }
        };
        self.dial_shown.set(Some((turn, now)));
        let i0 = geo.indices.len();
        let at = |ang: f32, d: f32| c.add(Vec2::new(d * ang.cos(), d * ang.sin()));
        for i in (turn.floor() as i32 - 2)..=(turn.ceil() as i32 + 2) {
            let mid = FRAC_PI_2 - (i as f32 - turn) * FRAC_PI_2;
            let (lo, hi) = ((mid - FRAC_PI_4).max(0.0), (mid + FRAC_PI_4).min(PI));
            if hi <= lo { continue; }
            let e = ring(i);
            let ink = DIAL_INK[e];
            let n = ((hi - lo) / (PI / 48.0)).ceil().max(1.0) as usize;
            for k in 0..n {
                let (u, v) = (lo + (hi - lo) * k as f32 / n as f32, lo + (hi - lo) * (k + 1) as f32 / n as f32);
                tri(geo, a, [c, at(u, r), at(v, r)], [ink[0], ink[1], ink[2], 1.0]);
            }
            for edge in [mid - FRAC_PI_4, mid + FRAC_PI_4] {
                if (0.0..=PI).contains(&edge) { palette::stroke(geo, a, c, at(edge, r), 0.003, C_PEWTER_LO); }
            }
            match &self.faces[e] {
                Some(face) => {
                    let (j0, v0) = (geo.indices.len(), geo.vertices.len());
                    face.draw(geo, a, c.add(Vec2::new(0.0, 0.58 * r)), Vec2::new(0.70 * r, 0.70 * r), shop); // (a sitter's size is its whole box)
                    let (sn, cs) = (mid - FRAC_PI_2).sin_cos();
                    for v in &mut geo.vertices[v0..] {
                        let (x, y) = (v.pos[0] * a - c.x, v.pos[1] - c.y);
                        v.pos = [(c.x + x * cs - y * sn) / a, c.y + x * sn + y * cs];
                    }
                    crate::draw::clip_below(geo, j0, c.y);
                }
                None => {
                    let pc = at(mid, 0.58 * r);
                    for k in 0..12 {
                        let q = pc.add(Vec2::new(0.14 * r * (k as f32 / 12.0 * TAU).cos(), 0.14 * r * (k as f32 / 12.0 * TAU).sin()));
                        if q.y > c.y + 0.006 { palette::disk(geo, a, q, 0.012 * r, [0.40, 0.42, 0.46, 0.8]); }
                    }
                }
            }
        }
        palette::disk(geo, a, c, 0.16 * r, C_PEWTER);
        palette::disk(geo, a, c, 0.10 * r, C_PEWTER_HI);
        crate::draw::clip_below(geo, i0, c.y);
        // the trim
        let w = DIAL_TRIM;
        let n = 48;
        for k in 0..n {
            let (u, v) = (PI * k as f32 / n as f32, PI * (k + 1) as f32 / n as f32);
            tri(geo, a, [at(u, r), at(u, r + w), at(v, r + w)], C_PEWTER);
            tri(geo, a, [at(u, r), at(v, r + w), at(v, r)], C_PEWTER);
            palette::stroke(geo, a, at(u, r + w), at(v, r + w), 0.003, C_PEWTER_LO);
            palette::stroke(geo, a, at(u, r + 0.3 * w), at(v, r + 0.3 * w), 0.002, C_PEWTER_HI);
        }
        rounded(geo, a, c.sub(Vec2::new(0.0, 0.5 * w)), Vec2::new(r + 1.4 * w, 0.5 * w), 0.006, C_PEWTER);
        palette::stroke(geo, a, c.sub(Vec2::new(r, 0.0)), c.add(Vec2::new(r, 0.0)), 0.003, C_PEWTER_LO);
        for side in [-1.0f32, 1.0] {
            let tip = c.add(Vec2::new(side * (r + 0.9 * w), -0.5 * w));
            tri(geo, a, [tip, tip.sub(Vec2::new(side * 0.6 * w, 0.32 * w)), tip.sub(Vec2::new(side * 0.6 * w, -0.32 * w))], C_PEWTER_HI);
        }
        for k in 0..5 { palette::disk(geo, a, at(PI * (0.1 + 0.2 * k as f32), r + 0.5 * w), 0.16 * w, C_PEWTER_LO); }
        let top = at(FRAC_PI_2, r + 0.15 * w);
        tri(geo, a, [top.sub(Vec2::new(0.0, 0.5 * w)), top.add(Vec2::new(0.45 * w, 0.35 * w)), top.add(Vec2::new(-0.45 * w, 0.35 * w))], C_PEWTER_LO);
    }
}

// roadmap: light a part where it shows: every vertex from `v0` tagged as
// part `k` has its colours (ground and pattern ink both) drawn toward the
// lit yellow by `col`'s alpha, in place. Done in place, not laid over the
// top, so whatever covers the part (a belly over a tux, an eye) still covers
// it, and only what can be seen of it lights.
fn light(geo: &mut VertexBuffers<GpuVertex, u32>, v0: usize, k: u8, col: [f32; 4]) {
    let mix = |c: f32, w: f32| c + (w - c) * col[3];
    for v in &mut geo.vertices[v0..] {
        if tagged(v.fx) != Some(k) { continue; }
        for i in 0..3 { v.color[i] = mix(v.color[i], col[i]); }
        let alt = (0..4).map(|i| ((v.alt >> (8 * i)) & 255) as f32 / 255.0).collect::<Vec<_>>();
        v.alt = crate::draw::pack_rgba8([mix(alt[0], col[0]), mix(alt[1], col[1]), mix(alt[2], col[2]), alt[3]]);
    }
}

// roadmap: an effect's sample, a small round picture in the part's own inks
// (the first is the ground). None: an empty dotted ring. Frost: pale specks
// gathering toward the rim. Glitter: four-pointed sparks. Flock: soft dots,
// lighter and darker, close together. Metal leaf: gold-washed squares with
// dark cracks and a bright edge. Ice: a cold pale disc with white cracks.
// Stained glass: wedges in the inks by turns, leaded in black. Hard candy:
// the inks as a twist of stripes with a white highlight. Pictures, not the
// shader's real thing: the samples must read at a glance.
fn fx_icon(geo: &mut VertexBuffers<GpuVertex, u32>, a: f32, c: Vec2, r: f32, e: Option<Effect>, inks: &[[f32; 3]]) {
    let ink = |k: usize| { let c = inks.get(k % inks.len().max(1)).copied().unwrap_or(NEUTRAL); [c[0], c[1], c[2], 1.0] };
    let at = |ang: f32, d: f32| c.add(Vec2::new(d * r * ang.cos(), d * r * ang.sin()));
    let Some(e) = e else {
        for k in 0..12 { palette::disk(geo, a, at(k as f32 / 12.0 * TAU, 0.8), 0.07 * r, [0.58, 0.62, 0.70, 0.75]); }
        return;
    };
    let hash = |k: u32| { let x = (k.wrapping_mul(2654435761) >> 8) as f32 / (1u32 << 24) as f32; x };
    match e {
        Effect::Frost => {
            palette::disk(geo, a, c, r, ink(0));
            for k in 0..22u32 { let d = 0.35 + 0.6 * hash(k).sqrt(); palette::disk(geo, a, at(hash(k + 99) * TAU, d), 0.07 * r, [0.80, 0.88, 0.95, 0.9]); }
        }
        Effect::Glitter => {
            palette::disk(geo, a, c, r, ink(0));
            for (k, (ang, d, s)) in [(0.6f32, 0.45f32, 0.5f32), (2.4, 0.55, 0.35), (4.0, 0.3, 0.42), (5.3, 0.65, 0.3)].into_iter().enumerate() {
                let p = at(ang, d);
                let s = s * r * (if k == 0 { 1.0 } else { 0.8 });
                tri(geo, a, [p.add(Vec2::new(0.0, s)), p.add(Vec2::new(0.15 * s, 0.0)), p.add(Vec2::new(-0.15 * s, 0.0))], [1.0, 0.97, 0.85, 1.0]);
                tri(geo, a, [p.add(Vec2::new(0.0, -s)), p.add(Vec2::new(0.15 * s, 0.0)), p.add(Vec2::new(-0.15 * s, 0.0))], [1.0, 0.97, 0.85, 1.0]);
                tri(geo, a, [p.add(Vec2::new(0.6 * s, 0.0)), p.add(Vec2::new(0.0, 0.12 * s)), p.add(Vec2::new(0.0, -0.12 * s))], [1.0, 0.97, 0.85, 1.0]);
                tri(geo, a, [p.add(Vec2::new(-0.6 * s, 0.0)), p.add(Vec2::new(0.0, 0.12 * s)), p.add(Vec2::new(0.0, -0.12 * s))], [1.0, 0.97, 0.85, 1.0]);
            }
        }
        Effect::Flock => {
            palette::disk(geo, a, c, r, ink(0));
            for k in 0..40u32 {
                let (ang, d) = (hash(k) * TAU, 0.9 * hash(k + 7).sqrt());
                let g = ink(if k % 3 == 0 { 1 } else { 0 });
                let lift = if k % 2 == 0 { 1.25 } else { 0.75 };
                palette::disk(geo, a, at(ang, d), 0.11 * r, [(g[0] * lift).min(1.0), (g[1] * lift).min(1.0), (g[2] * lift).min(1.0), 0.8]);
            }
        }
        Effect::MetalLeaf => {
            let gold = ink(0);
            let leaf = [0.5 * gold[0] + 0.5 * 0.85, 0.5 * gold[1] + 0.5 * 0.66, 0.5 * gold[2] + 0.5 * 0.25, 1.0];
            palette::disk(geo, a, c, r, leaf);
            for k in 0..5 { let y = -0.7 + 0.35 * k as f32; palette::stroke(geo, a, c.add(Vec2::new(-0.8 * r, y * r)), c.add(Vec2::new(0.8 * r, (y + 0.12 * (k as f32 - 2.0)) * r)), 0.03 * r, [0.15, 0.1, 0.04, 0.8]); }
            palette::stroke(geo, a, at(2.3, 0.8), at(0.7, 0.8), 0.12 * r, [1.0, 0.95, 0.75, 0.7]);
        }
        Effect::Ice => {
            let g = ink(0);
            palette::disk(geo, a, c, r, [0.5 * g[0] + 0.5 * 0.70, 0.5 * g[1] + 0.5 * 0.85, 0.5 * g[2] + 0.5 * 0.95, 1.0]);
            for (p, q) in [((0.2f32, 0.0f32), (2.1f32, 0.9f32)), ((0.2, 0.0), (4.4, 0.85)), ((0.2, 0.0), (0.4, 0.9)), ((2.1, 0.5), (3.1, 0.85))] {
                palette::stroke(geo, a, at(p.0, p.1), at(q.0, q.1), 0.04 * r, [0.95, 0.98, 1.0, 0.9]);
            }
        }
        Effect::Iridescent => {
            // the part's colour, and across it soft bands of a thin film's colours (draw::film), like cellophane
            let g = ink(0);
            palette::disk(geo, a, c, r, g);
            for k in 0..7 {
                let f = crate::draw::film([g[0].max(0.35), g[1].max(0.35), g[2].max(0.35)], k as f32 / 7.0);
                let y = -0.78 + 0.26 * k as f32;
                let w = (1.0 - y * y).max(0.0).sqrt() * 0.92;
                palette::stroke(geo, a, c.add(Vec2::new(-w * r, (y - 0.12) * r)), c.add(Vec2::new(w * r, (y + 0.12) * r)), 0.13 * r, [f[0], f[1], f[2], 0.55]);
            }
            palette::stroke(geo, a, at(2.3, 0.75), at(1.2, 0.8), 0.08 * r, [1.0, 1.0, 1.0, 0.5]);
        }
        Effect::HardCandy => {
            palette::disk(geo, a, c, r, ink(0));
            for k in 0..3 {
                let ang = 0.4 + k as f32 * TAU / 3.0;
                for s in 0..8 { let t = s as f32 / 8.0; palette::disk(geo, a, at(ang + 1.6 * t, t * 0.95), 0.16 * r * (0.4 + t), ink(1 + k)); }
            }
            palette::stroke(geo, a, at(2.2, 0.62), at(1.4, 0.72), 0.12 * r, [1.0, 1.0, 1.0, 0.75]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bk() -> Book { crate::swatch::empty() }
    use crate::fabric::Weave;
    use crate::livery::{PenguinPart, SPECIES};

    // roadmap: the tuner for eyes: a species (MIRROR_SPECIES: penguin, reindeer, muskox, fox, bear, pine,
    // gift_box) with a pink gingham on its first part and frost on the part in hand (MIRROR_PART, default 3),
    // over the night's dim, to out/tuner_<species>.png.
    // cargo test --release mirror_tuner -- --ignored --nocapture
    #[test]
    #[ignore]
    fn mirror_tuner() {
        use crate::fabric::Spec;
        let want = std::env::var("MIRROR_SPECIES").unwrap_or_else(|_| "penguin".into());
        let s = SPECIES.into_iter().find(|s| s.word() == want).unwrap_or(Species::Penguin);
        let (w, h) = (1600usize, 900usize);
        let a = w as f32 / h as f32;
        let mut t = Tuner::open(s, a);
        let n = s.parts().len() as u8;
        t.part = (crate::mirror::env_f("MIRROR_PART", 3.0) as u8).min(n - 1);
        let mut shop = PaintShop::stock();
        shop.set(Part { species: s, k: 0 }, Finish::with(Cloth::from_spec(Spec::new(Weave::Gingham, &[[0.58, 0.29, 0.36], [0.45, 0.12, 0.22]])), None));
        let mut f = t.finish(&shop, t.part);
        let fx = std::env::var("MIRROR_FX").ok().and_then(|w| Effect::from_word(&w)).unwrap_or(Effect::Frost);
        f.over = Some(Overlay { effect: fx, scale: crate::mirror::env_f("MIRROR_FX_SCALE", 1.6), strength: 1.0 });
        if t.part_id(t.part).def().takes == Takes::Tint { f.tint = Some((330f32.to_radians(), 0.7)); f.over = Some(Overlay::new(Effect::Glitter)); }
        shop.set(Part { species: s, k: t.part }, f);
        let mut geo = VertexBuffers::new();
        super::super::keybox::quad(&mut geo, a, Vec2::new(0.0, 0.0), Vec2::new(a, 1.0), [0.02, 0.03, 0.07, 1.0]);
        let mut book = bk();
        for (k, r) in [(0, "cloth gingham red black"), (1, "cloth royal"), (3, "cloth stripes 0.58,0.29,0.36 0.58,0.56,0.52 turn=45")] { book[k] = crate::swatch::Swatch::from_recipe(r); }
        // (drawn once unseen to start the blink's and the dial's clocks, so the picture is past the blink; with
        // MIRROR_MIDTURN=1 the dial is caught two thirds through a turn to the right)
        // (the dice rolled MIRROR_ROLLS times: the fresh well shows the last)
        for _ in 0..crate::mirror::env_f("MIRROR_ROLLS", 0.0) as usize { let d = t.lay().dice.c; t.grab(d, &shop, &book); }
        t.draw(&mut VertexBuffers::new(), &shop, &book, true, 0.0);
        let mid = std::env::var("MIRROR_MIDTURN").is_ok();
        if mid { t.turn_dial(1); }
        t.draw(&mut geo, &shop, &book, true, 1.5);
        std::fs::create_dir_all("out").unwrap();
        let out = format!("out/tuner_{}{}.png", s.word(), if mid { "_midturn" } else { "" });
        crate::mirror::save_png(&out, &crate::mirror::raster(&geo, w, h, 2, crate::gpu::CLEAR_RGB), w, h).unwrap();
        eprintln!("{out}");
    }

    // roadmap: the baubles, from the trimmed pine: their chip takes them in
    // hand, the tools panel is a tint disc (no loom), a pull out toward a hue
    // tints them, and glitter dropped on keeps the tint.
    #[test]
    fn a_hand_tints_the_baubles_from_the_pine() {
        use crate::livery::PinePart;
        let mut shop = PaintShop::stock();
        let mut t = Tuner::open(Species::Pine, 16.0 / 9.0);
        let l = t.lay();
        let k = PinePart::Baubles as usize;
        t.grab(l.chips[k].c, &shop, &bk());
        assert_eq!(t.part, k as u8);
        let pull = l.tint.0.add(Vec2::new(0.0, -0.8 * l.tint.1));
        let (press, e) = t.grab(pull, &shop, &bk());
        t.let_go(pull, &shop).edit;
        assert_eq!(press, Press::Took);
        let (p, f) = e.expect("a tint");
        shop.set(p, f);
        let (h, s) = shop.get(PinePart::Baubles).and_then(|f| f.tint).unwrap();
        assert!((h - 1.5 * std::f32::consts::PI).abs() < 0.01 && (s - 0.8).abs() < 0.01, "straight down the disc: {h} {s}");
        let glitter = l.samples[1 + EFFECTS.iter().position(|e| *e == Effect::Glitter).unwrap()].c;
        t.grab(glitter, &shop, &bk());
        let e = t.let_go(glitter, &shop).edit;
        if let Some((p, f)) = e { shop.set(p, f); }
        let f = shop.get(PinePart::Baubles).unwrap();
        assert!(f.tint.is_some() && f.over.map(|o| o.effect) == Some(Effect::Glitter), "glitter on, the tint kept");
    }

    // roadmap: the swatch book both ways, on a penguin: its tux (a pink
    // gingham) dragged from its chip onto cell 3 is kept there; that cell
    // dragged onto the cheeks' chip dresses them (their frost kept); onto
    // the beak (a colour only) it gives the cloth's ground; a tap on a cell
    // (no drag) changes nothing.
    #[test]
    fn the_swatch_book_carries_a_look_from_part_to_part() {
        use crate::fabric::{Spec, Weave};
        use crate::livery::PenguinPart as Pp;
        let mut shop = PaintShop::stock();
        let gingham = Cloth::from_spec(Spec::new(Weave::Gingham, &[[0.58, 0.29, 0.36], [0.58, 0.56, 0.52]]));
        shop.set(Pp::Tux, Finish::with(gingham.clone(), None));
        shop.set(Pp::Cheeks, Finish::with(Cloth::plain([0.58, 0.42, 0.06]), Some(Overlay::new(Effect::Frost))));
        let mut book = bk();
        let mut t = Tuner::open(Species::Penguin, 16.0 / 9.0);
        let l = t.lay();
        let drag = |t: &mut Tuner, shop: &PaintShop, book: &Book, from: Vec2, to: Vec2| {
            t.grab(from, shop, book);
            t.drag(from.add(to).scale(0.5), shop);
            t.drag(to, shop);
            t.let_go(to, shop)
        };
        let d = drag(&mut t, &shop, &book, l.chips[Pp::Tux as usize].c, l.book[3].c);
        let (k, sw) = d.keep.expect("kept");
        assert_eq!(k, 3);
        book[k] = Some(sw);
        let d = drag(&mut t, &shop, &book, l.book[3].c, l.chips[Pp::Cheeks as usize].c);
        let (p, f) = d.edit.expect("the cheeks dressed");
        assert_eq!(f.cloth.recipe(), gingham.recipe());
        assert_eq!(f.over.map(|o| o.effect), Some(Effect::Frost), "their effect kept");
        shop.set(p, f);
        assert_eq!(t.part, Pp::Cheeks as u8, "dropped on: in hand");
        let d = drag(&mut t, &shop, &book, l.book[3].c, l.chips[Pp::Beak as usize].c);
        let (_, f) = d.edit.expect("the beak takes a colour");
        assert_eq!(f.cloth.spec.weave, Weave::Plain);
        assert_eq!(f.ground(), [0.58, 0.29, 0.36], "the cloth's ground");
        t.grab(l.book[3].c, &shop, &book);
        let d = t.let_go(l.book[3].c, &shop);
        assert!(d.edit.is_none() && d.keep.is_none(), "a tap on a cell does nothing");
        // the baubles only tint: a swatch dropped on them is nothing
        let mut tp = Tuner::open(Species::Pine, 16.0 / 9.0);
        let lp = tp.lay();
        let d = drag(&mut tp, &shop, &book, lp.book[3].c, lp.chips[crate::livery::PinePart::Baubles as usize].c);
        assert!(d.edit.is_none());
    }

    #[test]
    fn every_species_tunes_and_its_screen_fits_at_any_shape() {
        for s in SPECIES {
            for aspect in [4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0] {
                let t = Tuner::open(s, aspect);
                let l = t.lay();
                let on = |r: &Rect| r.c.x - r.h.x >= -aspect - 1e-4 && r.c.x + r.h.x <= aspect + 1e-4 && r.c.y - r.h.y >= -1.0 - 1e-4 && r.c.y + r.h.y <= 1.0 + 1e-4;
                let (dc, dr) = l.dial;
                let dial = Rect { c: Vec2::new(dc.x, dc.y + 0.5 * (dr + DIAL_TRIM) - 0.5 * DIAL_TRIM), h: Vec2::new(dr + 1.4 * DIAL_TRIM, 0.5 * (dr + 2.0 * DIAL_TRIM)) };
                assert!(dr > 0.15, "{s:?} at {aspect}: the dial has room ({dr})");
                assert!(dial.c.y - dial.h.y > l.tools.c.y + l.tools.h.y, "{s:?} at {aspect}: the dial sits clear above the panel");
                let all: Vec<&Rect> = l.glasses.iter().chain(&l.chips).chain(&l.samples).chain(&l.book).chain([&l.tools, &l.bin, &dial, &l.dice, &l.fresh, &l.back, &l.restore, &l.save]).collect();
                for r in &all { assert!(on(r), "{s:?} at {aspect}: {r:?} off screen"); }
                for (i, r) in all.iter().enumerate() {
                    for q in &all[i + 1..] {
                        let apart = (r.c.x - q.c.x).abs() >= r.h.x + q.h.x - 1e-4 || (r.c.y - q.c.y).abs() >= r.h.y + q.h.y - 1e-4;
                        assert!(apart || std::ptr::eq(*r, &l.tools) || std::ptr::eq(*q, &l.tools), "{s:?} at {aspect}: {r:?} and {q:?} overlap");
                    }
                }
                let mut g = VertexBuffers::new();
                t.draw(&mut g, PaintShop::stock_ref(), &bk(), false, 0.0);
                assert!(g.vertices.iter().all(|v| v.pos.iter().all(|x| x.is_finite())));
            }
        }
    }

    // roadmap: the species dial turns either way without end and never lands
    // on a covered spot: from the den, one turn right slips past the four
    // covered spots to the bear (and the wheel's turn counts all five), one
    // turn back left lands on the den again; eight turns right come round to
    // where they began. Settled, the dial a whole ring on is drawn exactly
    // as it was: entries are drawn where they are, so the wheel has no seam.
    #[test]
    fn the_species_dial_turns_without_end_and_slips_past_covered_spots() {
        let mut t = Tuner::open(Species::Den, 16.0 / 9.0);
        let at0 = t.dial_at;
        t.turn_dial(1);
        assert_eq!((t.species, t.dial_at - at0), (Species::Bear, 5), "past the walrus, gyrfalcon, puffin and lemming");
        assert_eq!(t.sitters.len(), shots(Species::Bear).len(), "seated as a bear");
        t.turn_dial(-1);
        assert_eq!(t.species, Species::Den);
        let mut t = Tuner::open(Species::Penguin, 16.0 / 9.0);
        let settled = |t: &Tuner, from: f32| -> Vec<[f32; 2]> {
            let mut g = VertexBuffers::new();
            for k in 0..80 { g = VertexBuffers::new(); t.draw(&mut g, PaintShop::stock_ref(), &bk(), false, from + 0.05 * k as f32); }
            g.vertices.iter().map(|v| v.pos).collect()
        };
        let before = settled(&t, 0.0);
        let mut seen = vec![t.species];
        for _ in 0..8 { t.turn_dial(1); seen.push(t.species); }
        assert_eq!(t.species, Species::Penguin, "eight species round, and back");
        seen.sort_by_key(|s| *s as u8);
        seen.dedup();
        assert_eq!(seen.len(), 8, "every species on the way");
        let after = settled(&t, 10.0);
        assert_eq!(before.len(), after.len());
        assert!(before.iter().zip(&after).all(|(p, q)| (p[0] - q[0]).abs() < 1e-4 && (p[1] - q[1]).abs() < 1e-4), "a ring on, the same dial");
    }

    // roadmap: the bin. A tap on it gives nothing; with the penguins at stock
    // it gives nothing even dragged. With the tux and cheeks painted: the tux
    // dragged from its chip into the bin has its original back (and while it
    // hangs over the bin the glasses already show it so); the original
    // dragged out onto a glass puts the whole species back; dropped anywhere
    // else, nothing.
    #[test]
    fn the_bin_gives_back_a_part_or_the_whole_original() {
        let mut shop = PaintShop::stock();
        let mut t = Tuner::open(Species::Penguin, 16.0 / 9.0);
        let l = t.lay();
        let (tux, cheeks) = (PenguinPart::Tux as usize, PenguinPart::Cheeks as usize);
        assert_eq!(t.grab(l.bin.c, &shop, &bk()).0, Press::Nothing, "nothing to give back");
        let pink = Finish::plain([0.55, 0.30, 0.40]);
        shop.set(PenguinPart::Tux, pink.clone());
        shop.set(PenguinPart::Cheeks, pink.clone());
        // the tux over the bin: shown as it would be, then dropped
        let drawn = |t: &Tuner, shop: &PaintShop| { let mut g = VertexBuffers::new(); t.draw(&mut g, shop, &bk(), false, 50.0); g };
        t.grab(l.chips[tux].c, &shop, &bk());
        t.drag(l.bin.c, &shop);
        let glass_cols = |g: &VertexBuffers<GpuVertex, u32>| g.vertices.iter().filter(|v| tagged(v.fx) == Some(tux as u8)).take(400).map(|v| v.color).collect::<Vec<_>>();
        let shown = drawn(&t, &shop);
        assert_ne!(glass_cols(&shown), glass_cols(&drawn(&Tuner::open(Species::Penguin, 16.0 / 9.0), &shop)), "over the bin: the tux shown in its original");
        let d = t.let_go(l.bin.c, &shop);
        assert_eq!(d.clear, Some(Part { species: Species::Penguin, k: tux as u8 }));
        shop.clear(PenguinPart::Tux);
        assert_eq!(shop.get(PenguinPart::Cheeks).map(|f| f.ground()), Some(pink.ground()), "the cheeks keep theirs");
        // a tap on the bin, then the original dropped on the chips: nothing; dropped on a glass: the whole species
        t.grab(l.bin.c, &shop, &bk());
        assert!(!t.let_go(l.bin.c, &shop).original, "a tap gives nothing");
        t.grab(l.bin.c, &shop, &bk());
        t.drag(l.chips[cheeks].c, &shop);
        assert!(!t.let_go(l.chips[cheeks].c, &shop).original, "not on a glass: nothing");
        t.grab(l.bin.c, &shop, &bk());
        t.drag(l.glasses[0].c, &shop);
        assert!(t.let_go(l.glasses[0].c, &shop).original, "on a glass: the whole original");
    }

    // roadmap: the dice in the tuner: a tap rolls a cloth into the fresh
    // well (each roll its own); a tap on the roll dresses the part in hand
    // (the tux, first); the roll dragged onto the cheeks dresses them; the
    // roll dragged into a book cell is kept there; a tap on an empty well
    // does nothing.
    #[test]
    fn the_dice_roll_a_cloth_for_any_part() {
        let shop = PaintShop::stock();
        let mut t = Tuner::open(Species::Penguin, 16.0 / 9.0);
        let l = t.lay();
        assert_eq!(t.grab(l.fresh.c, &shop, &bk()).0, Press::Nothing, "nothing rolled yet");
        t.grab(l.dice.c, &shop, &bk());
        let first = t.fresh.as_ref().map(|s| s.recipe());
        t.grab(l.dice.c, &shop, &bk());
        assert!(first.is_some() && first != t.fresh.as_ref().map(|s| s.recipe()), "each roll its own");
        let Some(Swatch::Cloth(rolled)) = t.fresh.clone() else { panic!("a cloth") };
        t.grab(l.fresh.c, &shop, &bk());
        let d = t.let_go(l.fresh.c, &shop);
        let (part, f) = d.edit.expect("a tap dresses the part in hand");
        assert_eq!((part, f.cloth.recipe()), (Part { species: Species::Penguin, k: PenguinPart::Tux as u8 }, rolled.recipe()));
        let on_cheeks = l.glasses.iter().flat_map(|g| (0..1600).map(move |k| Vec2::new(g.c.x + g.h.x * ((k % 40) as f32 / 20.0 - 0.975), g.c.y + g.h.y * ((k / 40) as f32 / 20.0 - 0.975))))
            .find(|p| t.part_at(*p, &shop) == Some(PenguinPart::Cheeks as u8)).expect("the cheeks show in a glass");
        t.grab(l.fresh.c, &shop, &bk());
        t.drag(on_cheeks, &shop);
        let d = t.let_go(on_cheeks, &shop);
        assert_eq!(d.edit.map(|(p, _)| p.k), Some(PenguinPart::Cheeks as u8), "dropped on the cheeks");
        t.grab(l.fresh.c, &shop, &bk());
        t.drag(l.book[2].c, &shop);
        let d = t.let_go(l.book[2].c, &shop);
        assert_eq!(d.keep.map(|(k, s)| (k, s.recipe())), Some((2, Swatch::Cloth(rolled).recipe())), "kept in the book");
    }

    // roadmap: a part picked blinks and then shows its paint. A chip is
    // picked at second 10; drawn 0.06 s on (lit), 0.19 s (between blinks),
    // and 1.2 s (done): the last two are the same picture, the first isn't,
    // and picking the same chip again starts it blinking again.
    #[test]
    fn a_picked_part_blinks_four_times_then_shows_its_paint() {
        let shop = PaintShop::stock();
        let mut t = Tuner::open(Species::Penguin, 16.0 / 9.0);
        let l = t.lay();
        let pick = |t: &mut Tuner| { t.grab(l.chips[PenguinPart::Tux as usize].c, &shop, &bk()); t.let_go(l.chips[PenguinPart::Tux as usize].c, &shop); };
        let drawn = |t: &Tuner, now: f32| { let mut g = VertexBuffers::new(); t.draw(&mut g, &shop, &bk(), false, now); g.vertices.iter().map(|v| v.color).collect::<Vec<_>>() };
        pick(&mut t);
        drawn(&t, 10.0); // (the drawing sees the pick here: its clock starts)
        let (on, between, done) = (drawn(&t, 10.06), drawn(&t, 10.19), drawn(&t, 11.2));
        assert_eq!(between, done, "between blinks, and after them, the part is in its own paint");
        assert_ne!(on, done, "while lit it isn't");
        pick(&mut t);
        drawn(&t, 20.0);
        assert_ne!(drawn(&t, 20.06), done, "picked again, it blinks again");
    }

    // roadmap: a hand on the penguin: its cheeks' chip takes them in hand;
    // the dial's gingham well rewaves them; a tap on the frost sample frosts
    // them; the effect slider sizes it; a drag of the glitter sample dropped
    // on the tux in a glass glitters the tux (and takes it in hand); a tap on
    // "none" takes the tux's effect off again.
    #[test]
    fn a_hand_tunes_a_penguin_part_by_part() {
        let mut shop = PaintShop::stock();
        let mut t = Tuner::open(Species::Penguin, 16.0 / 9.0);
        let l = t.lay();
        let apply = |shop: &mut PaintShop, e: Option<(Part, Finish)>| { if let Some((p, f)) = e { shop.set(p, f); } };
        let cheeks = PenguinPart::Cheeks as usize;
        assert_eq!(t.grab(l.chips[cheeks].c, &shop, &bk()).0, Press::Took);
        assert_eq!(t.part, cheeks as u8);
        let gw = WEAVES.iter().position(|w| *w == Weave::Gingham).unwrap();
        let bolt = Tuner::bolt_for(&l, 1);
        let (_, e) = t.grab(bolt.dial.mark(gw), &shop, &bk());
        t.let_go(bolt.dial.mark(gw), &shop).edit;
        apply(&mut shop, e);
        assert_eq!(shop.get(PenguinPart::Cheeks).map(|f| f.cloth.spec.weave), Some(Weave::Gingham));
        let frost = l.samples[1 + EFFECTS.iter().position(|e| *e == Effect::Frost).unwrap()].c;
        t.grab(frost, &shop, &bk());
        let e = t.let_go(frost, &shop).edit;
        apply(&mut shop, e);
        assert_eq!(shop.get(PenguinPart::Cheeks).and_then(|f| f.over).map(|o| o.effect), Some(Effect::Frost), "a tap: the part in hand");
        let (_, e) = t.grab(l.fx_scale.point(1.0), &shop, &bk());
        t.let_go(l.fx_scale.point(1.0), &shop).edit;
        apply(&mut shop, e);
        assert!((shop.get(PenguinPart::Cheeks).and_then(|f| f.over).unwrap().scale - FX_SCALE_MAX).abs() < 1e-3, "the slider's far end");
        // find a spot on the tux in the first glass, then drag glitter onto it
        let g0 = l.glasses[0];
        let tux = (0..400).map(|k| Vec2::new(g0.c.x + g0.h.x * ((k % 20) as f32 / 10.0 - 0.95), g0.c.y + g0.h.y * ((k / 20) as f32 / 10.0 - 0.95)))
            .find(|p| t.part_at(*p, &shop) == Some(PenguinPart::Tux as u8)).expect("the tux is somewhere in the front glass");
        let glitter = l.samples[1 + EFFECTS.iter().position(|e| *e == Effect::Glitter).unwrap()].c;
        t.grab(glitter, &shop, &bk());
        t.drag(tux, &shop);
        let e = t.let_go(tux, &shop).edit;
        apply(&mut shop, e);
        assert_eq!(t.part, PenguinPart::Tux as u8, "the part dropped on comes into hand");
        assert_eq!(shop.get(PenguinPart::Tux).and_then(|f| f.over).map(|o| o.effect), Some(Effect::Glitter));
        t.grab(l.samples[0].c, &shop, &bk());
        let e = t.let_go(l.samples[0].c, &shop).edit;
        apply(&mut shop, e);
        assert!(shop.get(PenguinPart::Tux).is_none(), "no effect, stock cloth: back to stock, forgotten");
        assert_eq!(t.grab(l.save.c, &shop, &bk()).0, Press::Save);
        assert_eq!(t.grab(l.back.c, &shop, &bk()).0, Press::Back);
    }
}
