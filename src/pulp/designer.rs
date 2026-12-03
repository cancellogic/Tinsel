// pulp::designer — the elf designer: where a regular is taken apart to be redesigned.
//
// Pumpkin Patch's potting bench, carried over: its falls, flights and
// breadcrumbs. Tab arms the cast; a number key falls into that elf. Level 1 is
// the elf, large, ringed by six still round panels (the user's numbering:
// head, body, hat, shirt, pants, heart). Where a panel is about a part of the
// elf it's a loupe on the elf itself, tethered to the spot it looks at; body
// and heart are pictures. Each panel falls into its own screen (level 2).
//
// Esc flies up one level; Tab flies all the way home into its key; a
// breadcrumb flies straight to its level. The number keys swap which elf is on
// the bench, in place (the app rolls one into an empty slot). Q..Y pick the
// panels in order, for a keyboard without a mouse.
//
// Headless, like the keybox: it knows scenes, where their targets sit, what a
// press does and how a flight looks; the keybox hands it caps and draws it.

use super::glyphs;
use super::keybox::{portrait, pose_elf, pose_elf_as, pose_elf_marked, pose_elf_turned, pose_elf_yawed, quad, rounded, Cap};
use crate::emblem::{self, Emblem};
use crate::fabric::Piece;
use crate::swatch::{self, Book, Swatch};
use super::loom::{self, Loom};
use super::barber::Barber;
use super::tailor::Tailor;
use super::temper::Temper;
use std::cell::RefCell;
use super::palette::{self, Loupe};
use super::Nudge;
use crate::design::ElfDesign;
use crate::draw::{smoothstep, GpuVertex, VertexBuffers};
use crate::sim::Vec2;

pub const FALL_TIME: f32 = 0.55; // seconds for one fall or flight
const DIM: f32 = 0.86;           // how far each designer screen darkens the scene behind it
const DIM_TO: [f32; 3] = [0.010, 0.012, 0.045]; // into midnight blue, not grey
const WELL: [f32; 4] = [0.05, 0.06, 0.11, 1.0];  // a panel's ground
const C_PANEL: [f32; 4] = [0.05, 0.06, 0.11, 0.92];
const C_PANEL_RIM: [f32; 4] = [0.30, 0.34, 0.44, 0.95];
const C_CRUMB: [f32; 4] = [0.04, 0.05, 0.09, 0.92];
const C_CRUMB_RIM: [f32; 4] = [0.30, 0.34, 0.44, 0.95];
const C_HERE: [f32; 4] = [1.00, 0.66, 0.18, 1.0]; // the crumb you're at: the lit tick's yellow
const C_TETHER: [f32; 4] = [0.93, 0.90, 0.80, 0.30];
const STILL: Vec2 = Vec2 { x: 0.0, y: 0.0 };
const SNAP_TIME: f32 = 0.28;   // a dropped piece flies home to the dolly
const TOOK_TIME: f32 = 0.45;   // the flash on a piece that just took a fabric
const C_HOVER: [f32; 4] = [1.00, 0.66, 0.18, 0.30]; // a piece that would take the drop: washed in the lit yellow (rim and cloth: two passes)
const C_TOOK: [f32; 4] = [1.00, 0.97, 0.88, 0.55];  // and the flash when it does
const LIFT_SHADOW: [f32; 4] = [0.0, 0.0, 0.02, 0.35];
const TWIN_YAW: f32 = std::f32::consts::PI - 0.087; // the twin: turned away, all but square (about 175 degrees)
const TWIN_WIDE: f32 = 0.46;    // ...its box, wide for its height (an elf, hair and mittens and all)
const COINS_WIDE: f32 = 2.1;    // the hair screen's two coins side by side, wide for their height
const STRIP: f32 = 0.17;       // the height the swatch book takes along the foot of a screen
const CELL_H: f32 = 0.052;     // a book cell's half-height, at most

/// The panels round the elf, in the user's numbering.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part { Head, Body, Woollies, Shirt, Pants, Heart } // woollies: hat and scarf; pants: breeches and mittens (user: the pants panel shows the mittens, so it edits them)
pub const PARTS: [Part; 6] = [Part::Head, Part::Body, Part::Woollies, Part::Shirt, Part::Pants, Part::Heart];

impl Part {
    fn index(self) -> usize { PARTS.iter().position(|p| *p == self).unwrap_or(0) }

    /// Where a panel looks on the elf, as shares of the elf's box (x across,
    /// y up from the feet), and how much of the box's height it shows.
    /// None: the panel is a picture, not a loupe (body, heart). Body's and
    /// heart's tethers still run to a spot: the waist, the chest.
    fn focus(self) -> (Vec2, Option<f32>) {
        match self {
            Part::Woollies => (Vec2::new(0.50, 0.90), Some(0.26)),
            Part::Head => (Vec2::new(0.50, 0.70), Some(0.34)),
            Part::Shirt => (Vec2::new(0.50, 0.45), Some(0.36)),
            Part::Pants => (Vec2::new(0.50, 0.17), Some(0.36)),
            Part::Body => (Vec2::new(0.50, 0.36), None),
            Part::Heart => (Vec2::new(0.58, 0.50), None), // the elf's own left: our right, as it faces us
        }
    }
}

/// A screen of the designer (level 1 is the elf; the keyboard is level 0).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scene { Elf(u8), Part(u8, Part) }

/// Something on a designer screen that can be chosen, coded as one number for Cap::Pick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Target { Part(Part), Crumb(usize), Back, Save, Restore }

impl Target {
    pub fn code(self) -> u16 {
        match self {
            Target::Part(p) => 100 + p.index() as u16,
            Target::Crumb(l) => 200 + l as u16,
            Target::Back => 300,
            Target::Save => 301,
            Target::Restore => 302,
        }
    }
    pub fn from_code(k: u16) -> Option<Target> {
        match k {
            100..=199 => PARTS.get((k - 100) as usize).map(|p| Target::Part(*p)),
            200..=299 => Some(Target::Crumb((k - 200) as usize)),
            300 => Some(Target::Back),
            301 => Some(Target::Save),
            302 => Some(Target::Restore),
            _ => None,
        }
    }
}

/// A box in screen (sim) units: centre and half-extents.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect { pub c: Vec2, pub h: Vec2 }

impl Rect {
    pub(super) fn has(&self, p: Vec2) -> bool { (p.x - self.c.x).abs() <= self.h.x && (p.y - self.c.y).abs() <= self.h.y }
}

/// A round panel: centre and radius.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Disc { c: Vec2, r: f32 }

impl Disc {
    fn rect(&self) -> Rect { Rect { c: self.c, h: Vec2::new(self.r, self.r) } }
}

/// Where a child screen sits inside its parent: parent point = c + child point x s.
#[derive(Clone, Copy, Debug)]
struct Place { c: Vec2, s: f32 }

impl Place {
    fn map(&self, p: Vec2) -> Vec2 { self.c.add(p.scale(self.s)) }
    fn within(&self, outer: &Place) -> Place { Place { c: outer.map(self.c), s: self.s * outer.s } }
}

/// One fall (inward) or flight (outward) between a level and one of its descendants.
#[derive(Clone, Copy, Debug)]
struct Flight { t0: f32, inward: bool, parent: usize, child: usize }

/// The elf screen's layout: where the elf stands and the six panels.
struct Ring { elf: Rect, discs: [Disc; 6] }

/// What the hand can hold, or a drop can land on: a piece of the dolly, or a cell of the swatch book.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spot { Piece(Piece), Cell(usize), Fresh } // fresh: the loom's dice roll, waiting to be dragged

/// What a drop did, for the keybox to carry out on the drafts and the book.
#[derive(Clone, Debug)]
pub enum Outcome {
    Fabric(u8, Piece, Piece), // on elf (slot), piece `to` (2nd) takes piece `from`'s (1st) fabric
    Wear(u8, Swatch, Piece),  // on elf (slot), the piece takes a swatch (from the book, or fresh from the dice)
    Keep(usize, Swatch),      // the book's cell keeps a swatch (a piece's fabric, or the dice's roll)
    Swap(usize, usize),       // two cells change places
    Clear(usize),             // a swatch dragged off into open space: its cell empties
}

/// A thing held by the pointer: which, where it was taken, where the pointer is.
#[derive(Clone, Copy, Debug)]
struct Grip { held: Spot, from: Vec2, at: Vec2 }

/// A thing flying home after a drop: how far off it was let go, and when.
#[derive(Clone, Copy, Debug)]
struct Snap { held: Spot, off: Vec2, t0: f32 }

/// How the screen at rest shows the elf: posed at the elf screen's place,
/// then (on a part's screen) seen through that part's big loupe.
#[derive(Clone, Copy)]
struct View { glass: Option<Loupe> }

impl View {
    fn see(&self, p: Vec2) -> Vec2 { self.glass.map_or(p, |g| g.at.add(p.sub(g.focus).scale(g.zoom))) }
    /// A screen point back to where it is on the posed elf (None: outside the glass).
    fn unsee(&self, p: Vec2) -> Option<Vec2> {
        match self.glass {
            None => Some(p),
            Some(g) if g.has(p) => Some(g.focus.add(p.sub(g.at).scale(1.0 / g.zoom))),
            Some(_) => None,
        }
    }
}

pub struct Designer {
    aspect: f32,
    door: Rect,         // the Tab key on the keyboard: where the designer falls out of
    stack: Vec<Scene>,  // stack[i] is level i + 1; the top is where you are (or are flying to or from)
    flight: Option<Flight>,
    grip: Option<Grip>,            // a piece of the dolly held by the pointer
    hover: Option<Spot>,           // what's under the held thing that would take it
    snap: Option<Snap>,            // a let-go piece flying home
    took: Option<(Spot, f32)>,     // what last took a fabric, and when (its flash)
    loom: Loom,                    // the fabric screens' tools: what's in hand there, the dice's roll
    pending: Option<(u8, ElfDesign)>, // an edit the loom made, waiting for the keybox to make it a draft
    jersey_slot: usize,            // the heart screen: which side of the jersey a pick fills (0 front, 1 back)
    wrote_at: Option<f32>,         // the floppy's last save: its pencil writes for SAVE_SHOW
    barber: Barber,                // the head screen's tools
    tailor: Tailor,                // the body screen's tools
    temper: Temper,                // the heart screen's lower half: safe, the mood, the temperament
    walking: RefCell<Option<Walking>>, // the body screen's glass: the elf walking in place (drawing is &self)
    twins: RefCell<Vec<([u32; 6], Option<Rect>)>>, // where the turned-round twin found room, by window and layout (finding it is a search)
}

/// The body screen's live walker: the elf as designed, stepping in place in
/// profile, rebuilt whenever its design changes.
struct Walking {
    key: String,                   // the design it was built from (its file text)
    p: crate::puppet::Puppet,
    gait: crate::gait::Gait,
    walker: crate::gait::Walker,
    last: f32,                     // when it last stepped
    fit: (Vec2, f32),              // its standing box: middle and height (the glass's aim)
}

const WALK_STEPS: f32 = 1.8;       // steps a second, as on the green
const WALK_PREROLL: f32 = 1.3;     // seconds walked before it's first shown, so it's mid-stride, not stiff

impl Designer {
    /// Open on regular `slot`: the elf falls out of the Tab key at `door`.
    pub fn open(aspect: f32, door: Rect, slot: u8, now: f32) -> Designer {
        Designer { aspect, door, stack: vec![Scene::Elf(slot)], flight: Some(Flight { t0: now, inward: true, parent: 0, child: 1 }), grip: None, hover: None, snap: None, took: None, loom: Loom::default(), pending: None, jersey_slot: 0, wrote_at: None, barber: Barber::default(), tailor: Tailor::default(), temper: Temper::default(), walking: RefCell::new(None), twins: RefCell::new(Vec::new()) }
    }

    /// A new window shape: the door moves with the keyboard; screens lay out afresh.
    pub fn resize(&mut self, aspect: f32, door: Rect) { self.aspect = aspect; self.door = door; }

    fn progress(&self, now: f32) -> Option<f32> {
        let f = self.flight?;
        let u = (now - f.t0) / FALL_TIME;
        if u >= 1.0 { None } else { Some(smoothstep(0.0, 1.0, u.max(0.0))) }
    }

    /// Finish a flight that has landed: an outward one leaves its levels behind.
    pub fn settle(&mut self, now: f32) {
        if let Some(f) = self.flight {
            if self.progress(now).is_none() {
                if !f.inward { self.stack.truncate(f.parent); }
                self.flight = None;
            }
        }
    }

    /// The level shown when nothing is flying (0: back on the keyboard).
    fn resting_level(&self, now: f32) -> Option<usize> {
        match self.flight {
            Some(_) if self.progress(now).is_some() => None,
            Some(f) if !f.inward => Some(f.parent),
            _ => Some(self.stack.len()),
        }
    }

    /// True once the designer has flown all the way back into its key.
    pub fn closed(&self, now: f32) -> bool { self.resting_level(now) == Some(0) }

    /// Which regular is on the bench.
    pub fn slot(&self) -> Option<u8> {
        self.stack.first().map(|s| match s { Scene::Elf(k) | Scene::Part(k, _) => *k })
    }

    // ---- layout (sim units: x -aspect..aspect, y -1..1) ----

    // roadmap: the buttons sit at the top right, a row like the breadcrumb's
    // and the same size: the door (back up one, Esc's own glyph), restore
    // (back to the elf as saved), and the floppy (save) at the far right.
    fn button_rect(&self, t: Target) -> Rect {
        let h = 0.065;
        let k = match t { Target::Save => 0, Target::Restore => 1, _ => 2 };
        Rect { c: Vec2::new(self.aspect - 0.11 - k as f32 * 2.4 * h, 0.885), h: Vec2::new(h, h) }
    }

    fn crumb_rect(&self, level: usize) -> Rect {
        let h = 0.065;
        Rect { c: Vec2::new(-self.aspect + 0.11 + level as f32 * 2.4 * h, 0.885), h: Vec2::new(h, h) }
    }

    // roadmap: the content area sits below the breadcrumb. Wide windows put
    // the elf in the middle and the panels in two columns of three either side
    // (left: woollies, shirt, pants, the clothes, top to bottom; right: head,
    // heart, body), each column as near the elf as the panels' size allows. Narrow
    // windows put three panels in a row above the elf and three below. The
    // panels' radius is the largest that fits the area's height (wide) or
    // width (narrow), capped so a huge window doesn't make them silly.
    fn ring(&self) -> Ring {
        let a = self.aspect;
        let (x0, x1, y0, y1): (f32, f32, f32, f32) = (-0.94 * a, 0.94 * a, -0.90, 0.78);
        let (cy, hh) = ((y0 + y1) * 0.5, (y1 - y0) * 0.5);
        let at = |p: Part, c: Vec2, r: f32, d: &mut [Disc; 6]| d[p.index()] = Disc { c, r };
        let mut discs = [Disc { c: STILL, r: 0.0 }; 6];
        if a >= 1.1 {
            let r = (hh / 3.0 * 0.86).min(0.30);
            let gap = hh - r * 1.05;
            let elf = Rect { c: Vec2::new(0.0, cy + 0.5 * STRIP), h: Vec2::new(0.42, (hh - 0.5 * STRIP) * 0.98) }; // the book along its feet
            let x = (x1 - r * 1.05).min(elf.h.x + 0.20 + r);
            // the heart sits mid-right, body below it: their tethers don't cross (user)
            for (k, (l, rt)) in [(Part::Woollies, Part::Head), (Part::Shirt, Part::Heart), (Part::Pants, Part::Body)].into_iter().enumerate() {
                let y = cy + gap - gap * k as f32;
                at(l, Vec2::new(-x, y), r, &mut discs);
                at(rt, Vec2::new(x, y), r, &mut discs);
            }
            Ring { elf, discs }
        } else {
            let r = ((x1 - x0) / 6.0 * 0.86).min(0.26);
            let span = (x1 - x0) * 0.5 - r * 1.05;
            for (k, (t, b)) in [(Part::Woollies, Part::Shirt), (Part::Heart, Part::Pants), (Part::Head, Part::Body)].into_iter().enumerate() {
                let x = -span + span * k as f32;
                at(t, Vec2::new(x, y1 - r * 1.05), r, &mut discs);
                at(b, Vec2::new(x, y0 + r * 1.05), r, &mut discs);
            }
            let room = (y1 - y0) * 0.5 - 2.2 * r - 0.5 * STRIP;
            Ring { elf: Rect { c: Vec2::new(0.0, cy + 0.5 * STRIP), h: Vec2::new(0.9 * a, room.max(0.1)) }, discs }
        }
    }

    // roadmap: a part's own screen: the part large in a round panel, and a
    // tools panel beside it (wide) or under it (narrow) where its dials and
    // colour wheel will go.
    fn part_layout(&self) -> (Disc, Rect) {
        let a = self.aspect;
        let (y0, y1): (f32, f32) = (-0.90, 0.78);
        if a >= 1.1 {
            let r = ((y1 - y0) * 0.5 * 0.92).min(0.48 * a);
            let c = Vec2::new(-0.94 * a + r * 1.04, (y0 + y1) * 0.5);
            let left = c.x + r * 1.08;
            let y0 = y0 + STRIP; // the book under the tools
            (Disc { c, r }, Rect { c: Vec2::new((left + 0.94 * a) * 0.5, (y0 + y1) * 0.5), h: Vec2::new((0.94 * a - left) * 0.5, (y1 - y0) * 0.5) })
        } else {
            let r = (0.9 * a).min((y1 - y0) * 0.26);
            let c = Vec2::new(0.0, y1 - r * 1.04);
            let top = c.y - r * 1.08;
            let y0 = y0 + STRIP;
            (Disc { c, r }, Rect { c: Vec2::new(0.0, (top + y0) * 0.5), h: Vec2::new(0.94 * a, (top - y0) * 0.5) })
        }
    }

    // roadmap: the swatch book, a row of square cells along the foot of the
    // elf's screen (between the bottom panels, on a narrow window: just above
    // them) or under a part's tools, as big as fits up to CELL_H.
    fn cells(&self, scene: Scene) -> [Rect; swatch::CELLS] {
        let a = self.aspect;
        let (cx, y, width) = match scene {
            Scene::Elf(_) if a >= 1.1 => {
                let ring = self.ring();
                let inner = ring.discs[Part::Pants.index()];
                (0.0, -0.90 + 0.5 * STRIP, 2.0 * ((-inner.c.x) - inner.r - 0.03))
            }
            Scene::Elf(_) => {
                let r = self.ring().discs[Part::Pants.index()].r;
                (0.0, -0.90 + 2.1 * r + 0.5 * STRIP, 1.8 * a)
            }
            Scene::Part(..) => { let (_, tools) = self.part_layout(); (tools.c.x, -0.90 + 0.5 * STRIP, 2.0 * tools.h.x) }
        };
        let n = swatch::CELLS as f32;
        let h = CELL_H.min(width / (n * 2.5));
        std::array::from_fn(|k| Rect { c: Vec2::new(cx + (k as f32 - 0.5 * (n - 1.0)) * 2.5 * h, y), h: Vec2::new(h, h) })
    }

    /// On a clothing screen at rest: its part and its tools panel.
    fn loom_here(&self, now: f32) -> Option<(Part, Rect)> {
        match self.at_rest(now)? {
            Scene::Part(_, p) if !loom::pieces(p).is_empty() => Some((p, self.part_layout().1)),
            _ => None,
        }
    }

    /// The heart screen's tools panel, split: the jersey above, the temperament below.
    fn heart_split(t: Rect) -> (Rect, Rect) {
        let top_h = 0.56 * t.h.y;
        (Rect { c: Vec2::new(t.c.x, t.c.y + t.h.y - top_h), h: Vec2::new(t.h.x, top_h) },
         Rect { c: Vec2::new(t.c.x, t.c.y - top_h), h: Vec2::new(t.h.x, t.h.y - top_h) })
    }

    // roadmap: the heart screen's jersey picker, in the top of its tools
    // panel: the jersey's two sides side by side, front then back (the one a
    // pick fills lit), and under them a grid of every emblem, a blank first (it clears
    // the place), as many columns as keep the cells square.
    fn jersey_layout(&self, t: Rect) -> ([Rect; 2], Vec<Rect>) {
        let pad = 0.03;
        let (x0, x1, y1) = (t.c.x - t.h.x + pad, t.c.x + t.h.x - pad, t.c.y + t.h.y - pad);
        let slot = (0.11f32).min(0.16 * t.h.y);
        let places = [0, 1].map(|k| Rect { c: Vec2::new(t.c.x + (k as f32 - 0.5) * 2.5 * slot, y1 - slot), h: Vec2::new(slot, slot) });
        let n = emblem::all().len() + 1;
        let w = x1 - x0;
        let top = y1 - 2.0 * slot - 2.0 * pad;
        let room = top - (t.c.y - t.h.y + pad);
        // the most columns whose rows still fit: cells as large as fit both ways
        let (mut cols, mut cell) = (n, 0.0f32);
        for c in 6..=n { let r = n.div_ceil(c); let s = (w / c as f32).min(room / r as f32); if s > cell { cell = s; cols = c; } }
        let h = 0.42 * cell;
        let grid = (0..n).map(|k| {
            let (col, row) = (k % cols, k / cols);
            let left = t.c.x - 0.5 * cols as f32 * cell;
            Rect { c: Vec2::new(left + cell * (col as f32 + 0.5), top - cell * (row as f32 + 0.5)), h: Vec2::new(h, h) }
        }).collect();
        (places, grid)
    }

    // roadmap: a press on the jersey picker. A side: it becomes the one a
    // pick fills. A grid cell: the lit side takes that emblem (the blank
    // clears it), and a filled front hands the light on to the back, as
    // typing would.
    fn jersey_press(&mut self, p: Vec2, t: Rect, d: &ElfDesign) -> (bool, Option<ElfDesign>) {
        let (places, grid) = self.jersey_layout(t);
        if let Some(k) = places.iter().position(|r| r.has(p)) { self.jersey_slot = k; return (true, None); }
        let Some(k) = grid.iter().position(|r| r.has(p)) else { return (false, None) };
        let mut e = d.clone();
        let pick = k.checked_sub(1).map(|i| emblem::all()[i]);
        e.jersey.set(self.jersey_slot, pick);
        if pick.is_some() { self.jersey_slot = 1; }
        (true, Some(e))
    }

    /// A save just happened: the floppy's pencil writes.
    pub fn wrote(&mut self, now: f32) { self.wrote_at = Some(now); }

    /// An edit the loom made, for the keybox to keep as the slot's draft.
    pub fn take_pending(&mut self) -> Option<(u8, ElfDesign)> { self.pending.take() }

    /// The scene shown at rest, if any.
    fn at_rest(&self, now: f32) -> Option<Scene> {
        let l = self.resting_level(now)?;
        self.stack.get(l.wrapping_sub(1)).copied()
    }

    /// The book cell under a point, on a screen at rest.
    fn cell_at(&self, p: Vec2, now: f32) -> Option<usize> {
        let sc = self.at_rest(now)?;
        self.cells(sc).iter().position(|r| r.has(p))
    }

    /// Where level `child`'s screen sits inside level `child - 1`'s (the frame it falls out of).
    fn place_one(&self, child: usize) -> Place {
        let r = match self.stack.get(child - 1) {
            Some(Scene::Part(_, p)) if child > 1 => self.ring().discs[p.index()].rect(),
            _ => self.door,
        };
        Place { c: r.c, s: (r.h.x / self.aspect).min(r.h.y) }
    }

    /// Where level `child`'s screen sits inside level `parent`'s, through any levels between.
    fn place(&self, parent: usize, child: usize) -> Place {
        let mut p = self.place_one(child);
        for l in (parent + 1..child).rev() { p = p.within(&self.place_one(l)); }
        p
    }

    /// What can be chosen on a level: its own targets, then the breadcrumb.
    fn targets(&self, level: usize) -> Vec<(Target, Rect)> {
        let mut t = Vec::new();
        if let Some(Scene::Elf(_)) = self.stack.get(level.wrapping_sub(1)) {
            let ring = self.ring();
            for p in PARTS { t.push((Target::Part(p), ring.discs[p.index()].rect())); }
        }
        for l in 0..level { t.push((Target::Crumb(l), self.crumb_rect(l))); }
        if level > 0 { for b in [Target::Back, Target::Restore, Target::Save] { t.push((b, self.button_rect(b))); } }
        t
    }

    /// The target under a point, while at rest.
    pub fn hit(&self, p: Vec2, now: f32) -> Option<Target> {
        let l = self.resting_level(now)?;
        self.targets(l).into_iter().rev().find(|(_, r)| r.has(p)).map(|(t, _)| t)
    }

    // ---- moving about ----

    fn fall_into(&mut self, scene: Scene, now: f32) -> Nudge {
        self.forget_hand();
        self.stack.push(scene);
        let child = self.stack.len();
        self.flight = Some(Flight { t0: now, inward: true, parent: child - 1, child });
        Nudge::Moved
    }

    fn fly_up_to(&mut self, level: usize, now: f32) -> Nudge {
        let here = self.stack.len();
        if level >= here { return Nudge::AtLimit; }
        self.forget_hand();
        self.flight = Some(Flight { t0: now, inward: false, parent: level, child: here });
        Nudge::Moved
    }

    /// Put another regular on the bench, on the same screen.
    fn swap_elf(&mut self, slot: u8) -> Nudge {
        if self.slot() == Some(slot) { return Nudge::AtLimit; }
        for s in self.stack.iter_mut() {
            match s { Scene::Elf(k) | Scene::Part(k, _) => *k = slot }
        }
        Nudge::Moved
    }

    // roadmap: settle any landed flight; while flying, nothing is taken. A
    // panel falls into its screen; a crumb flies up to its level; Esc flies
    // up one; Tab flies all the way home. A number key swaps the elf in place
    // (the second value tells the app which slot now needs an elf). Q..Y on
    // the elf screen pick panels in order.
    pub fn press(&mut self, cap: Cap, now: f32) -> (Nudge, Option<u8>) {
        self.settle(now);
        if self.flight.is_some() { return (Nudge::AtLimit, None); }
        let here = self.stack.last().copied();
        let n = match (cap, here) {
            (Cap::Pick(k), _) => match (Target::from_code(k), here) {
                (Some(Target::Part(p)), Some(Scene::Elf(c))) => self.fall_into(Scene::Part(c, p), now),
                (Some(Target::Crumb(l)), _) => self.fly_up_to(l, now),
                (Some(Target::Back), _) => { let l = self.stack.len(); self.fly_up_to(l - 1, now) }
                _ => Nudge::AtLimit,
            },
            (Cap::Col { col, row: 0 }, Some(Scene::Elf(c))) if (col as usize) < PARTS.len() => self.fall_into(Scene::Part(c, PARTS[col as usize]), now),
            (Cap::Seed(i), Some(_)) => { let n = self.swap_elf(i); return (n, (n == Nudge::Moved).then_some(i)); }
            (Cap::Esc, _) => { let l = self.stack.len(); self.fly_up_to(l - 1, now) }
            (Cap::Tab, _) => self.fly_up_to(0, now),
            _ => Nudge::AtLimit,
        };
        (n, None)
    }

    fn forget_hand(&mut self) { self.grip = None; self.hover = None; self.snap = None; self.took = None; }

    // ---- the dolly in hand: grab a piece, drop it on another ----

    /// How the elf is shown at rest on this screen (None: not a screen with an elf to handle).
    fn view(&self, now: f32, d: &ElfDesign) -> Option<View> {
        let l = self.resting_level(now)?;
        match self.stack.get(l.wrapping_sub(1))? {
            Scene::Elf(_) => Some(View { glass: None }),
            Scene::Part(_, p) => {
                let (share, tall) = self.aim(d, *p, self.loom.piece(*p));
                let tall = tall?; // body and heart are pictures: nothing to take hold of
                let (disc, _) = self.part_layout();
                let ring = self.ring();
                let (lo, hi) = self.elf_box(ring.elf, d);
                let focus = lo.add(hi.sub(lo).mul(share));
                Some(View { glass: Some(Loupe { focus, at: disc.c, zoom: disc.r * 2.0 / (tall * (hi.y - lo.y)).max(1e-4), r: disc.r }) })
            }
        }
    }

    /// This elf's box when posed at `at`, without keeping the drawing (its genes set its shape).
    fn elf_box(&self, at: Rect, d: &ElfDesign) -> (Vec2, Vec2) {
        let mut scratch = VertexBuffers::new();
        let (_, _, lo, hi) = pose_elf(&mut scratch, self.aspect, d, at.c, at.h.scale(2.0));
        (lo, hi)
    }

    // roadmap: pose the elf in scratch where the screen shows it, then walk
    // the marked pieces from the last drawn (on top) to the first; the first
    // whose triangles hold the point (taken back through the glass, if the
    // screen has one) is the piece there.
    fn piece_at(&self, p: Vec2, d: &ElfDesign, view: View) -> Option<Piece> {
        let q = view.unsee(p)?;
        let ring = self.ring();
        let mut scratch = VertexBuffers::new();
        let (.., marks) = pose_elf_marked(&mut scratch, self.aspect, d, ring.elf.c, ring.elf.h.scale(2.0));
        let a = self.aspect;
        let at = |i: u32| { let v = scratch.vertices[i as usize]; Vec2::new(v.pos[0] * a, v.pos[1]) };
        marks.iter().rev().find(|(_, t0, t1)| scratch.indices[*t0..*t1].chunks_exact(3).any(|t| inside(q, at(t[0]), at(t[1]), at(t[2])))).map(|m| m.0)
    }

    // roadmap: pressed: a filled book cell is taken hold of first, then a
    // piece of the dolly (on a screen that shows it). Nothing there: false,
    // so the press is a click after all.
    /// The pointer pressed at `p`: true if it took hold of something.
    pub fn grab(&mut self, p: Vec2, now: f32, d: Option<&ElfDesign>, book: &Book) -> bool {
        self.settle(now);
        let fresh_here = self.loom_here(now).is_some_and(|(part, t)| self.loom.fresh.is_some() && self.loom.fresh_rect(t, part).has(p));
        let held = match self.cell_at(p, now) {
            Some(k) if book.get(k).is_some_and(|c| c.is_some()) => Some(Spot::Cell(k)),
            _ if fresh_here => Some(Spot::Fresh),
            _ => {
                // the tailor, on the body screen's tools panel
                if let (Some(Scene::Part(_, Part::Body)), Some(d)) = (self.at_rest(now), d) {
                    let t = self.part_layout().1;
                    if t.has(p) {
                        let (took, edit) = self.tailor.grab(p, t, d);
                        if let (Some(e), Some(slot)) = (edit, self.slot()) { self.pending = Some((slot, e)); }
                        if took { return true; }
                    }
                }
                // the barber, on the head screen's tools panel
                if let (Some(Scene::Part(_, Part::Head)), Some(d)) = (self.at_rest(now), d) {
                    let t = self.part_layout().1;
                    if t.has(p) {
                        let (took, edit) = self.barber.grab(p, t, d);
                        if let (Some(e), Some(slot)) = (edit, self.slot()) { self.pending = Some((slot, e)); }
                        if took { return true; }
                    }
                }
                // the heart screen's tools: the jersey picker above, the temperament below
                if let (Some(Scene::Part(_, Part::Heart)), Some(d)) = (self.at_rest(now), d) {
                    let (top, bot) = Self::heart_split(self.part_layout().1);
                    let (took, edit) = if top.has(p) { self.jersey_press(p, top, d) } else if bot.has(p) { self.temper.grab(p, bot, d) } else { (false, None) };
                    if let (Some(e), Some(slot)) = (edit, self.slot()) { self.pending = Some((slot, e)); }
                    if took { return true; }
                }
                // the loom's own knobs, on a clothing screen's tools panel
                if let (Some((part, t)), Some(d)) = (self.loom_here(now), d) {
                    if t.has(p) {
                        let (took, edit) = self.loom.grab(p, t, part, d);
                        if let (Some(e), Some(slot)) = (edit, self.slot()) { self.pending = Some((slot, e)); }
                        if took { return true; }
                    }
                }
                d.and_then(|d| self.view(now, d).and_then(|v| self.piece_at(p, d, v))).map(Spot::Piece)
            }
        };
        let Some(held) = held else { return false };
        self.grip = Some(Grip { held, from: p, at: p });
        self.hover = None;
        self.snap = None;
        true
    }

    /// What a drop at `p` would land on, whether or not it would take.
    fn under(&self, p: Vec2, now: f32, d: Option<&ElfDesign>) -> Option<Spot> {
        if let Some(k) = self.cell_at(p, now) { return Some(Spot::Cell(k)); }
        d.and_then(|d| self.view(now, d).and_then(|v| self.piece_at(p, d, v))).map(Spot::Piece)
    }

    // roadmap: whether `held` dropped on `to` does anything. A piece onto
    // another piece of its kind (cloth or band) that can take it; onto any
    // cell (the cell keeps it). A swatch onto a piece of its kind; onto
    // another cell (they swap).
    fn takes(&self, held: Spot, to: Spot, d: Option<&ElfDesign>, book: &Book) -> bool {
        let swatch = |k: usize| book.get(k).cloned().flatten();
        match (held, to) {
            (Spot::Piece(a), Spot::Piece(b)) => d.is_some_and(|d| d.clone().take_fabric(a, b)),
            (Spot::Piece(a), Spot::Cell(_)) => d.is_some_and(|d| d.fabric_of(a).is_some()),
            (Spot::Cell(k), Spot::Piece(b)) => match (d, swatch(k)) { (Some(d), Some(s)) => d.clone().put_fabric(b, &s), _ => false },
            (Spot::Cell(k), Spot::Cell(j)) => k != j,
            (Spot::Fresh, Spot::Piece(b)) => match (d, &self.loom.fresh) { (Some(d), Some(s)) => d.clone().put_fabric(b, s), _ => false },
            (Spot::Fresh, Spot::Cell(_)) => self.loom.fresh.is_some(),
            (_, Spot::Fresh) => false,
        }
    }

    /// The pointer moved while holding: the held thing follows; whatever would take it lights.
    pub fn drag(&mut self, p: Vec2, now: f32, d: Option<&ElfDesign>, book: &Book) {
        if self.loom.holding() {
            if let (Some((part, t)), Some(d), Some(slot)) = (self.loom_here(now), d, self.slot()) {
                if let Some(e) = self.loom.drag(p, t, part, d) { self.pending = Some((slot, e)); }
            }
            return;
        }
        if self.barber.holding() {
            if let (Some(d), Some(slot)) = (d, self.slot()) {
                if let Some(e) = self.barber.drag(p, self.part_layout().1, d) { self.pending = Some((slot, e)); }
            }
            return;
        }
        if self.temper.holding() {
            if let (Some(d), Some(slot)) = (d, self.slot()) {
                if let Some(e) = self.temper.drag(p, Self::heart_split(self.part_layout().1).1, d) { self.pending = Some((slot, e)); }
            }
            return;
        }
        if self.tailor.holding() {
            if let (Some(d), Some(slot)) = (d, self.slot()) {
                if let Some(e) = self.tailor.drag(p, self.part_layout().1, d) { self.pending = Some((slot, e)); }
            }
            return;
        }
        let Some(g) = self.grip.as_mut() else { return };
        g.at = p;
        let held = g.held;
        self.hover = self.under(p, now, d).filter(|to| self.takes(held, *to, d, book));
    }

    // roadmap: let go. Whatever takes the held thing says what happened (and
    // flashes); a swatch let go over open ground (nothing under it at all)
    // is cleared from the book; anything else flies home.
    /// Let go at `p`: what the drop did, if anything.
    pub fn let_go(&mut self, p: Vec2, now: f32, d: Option<&ElfDesign>, book: &Book) -> Option<Outcome> {
        if self.loom.holding() { self.loom.let_go(); return None; }
        if self.barber.holding() { self.barber.let_go(); return None; }
        if self.tailor.holding() { self.tailor.let_go(); return None; }
        if self.temper.holding() { self.temper.let_go(); return None; }
        let g = self.grip.take()?;
        self.hover = None;
        let to = self.under(p, now, d);
        let done = match to {
            Some(to) if self.takes(g.held, to, d, book) => {
                let slot = self.slot()?;
                self.took = Some((to, now));
                let book_swatch = |k: usize| book.get(k).cloned().flatten();
                match (g.held, to) {
                    (Spot::Piece(a), Spot::Piece(b)) => Some(Outcome::Fabric(slot, a, b)),
                    (Spot::Piece(a), Spot::Cell(k)) => d.and_then(|d| d.fabric_of(a)).map(|s| Outcome::Keep(k, s)),
                    (Spot::Cell(k), Spot::Piece(b)) => book_swatch(k).map(|s| Outcome::Wear(slot, s, b)),
                    (Spot::Cell(k), Spot::Cell(j)) => Some(Outcome::Swap(k, j)),
                    (Spot::Fresh, Spot::Piece(b)) => self.loom.fresh.clone().map(|s| Outcome::Wear(slot, s, b)),
                    (Spot::Fresh, Spot::Cell(k)) => self.loom.fresh.clone().map(|s| Outcome::Keep(k, s)),
                    (_, Spot::Fresh) => None,
                }
            }
            None => match g.held { Spot::Cell(k) => Some(Outcome::Clear(k)), _ => None },
            _ => None,
        };
        // home again, unless it was cleared or swapped (it's gone, or already where it went)
        if !matches!(done, Some(Outcome::Clear(_)) | Some(Outcome::Swap(..))) || g.held == Spot::Fresh {
            self.snap = Some(Snap { held: g.held, off: p.sub(g.from), t0: now });
        }
        done
    }

    /// A point on `piece` on the screen at rest (tests and the mirror: scan the screen's middle).
    #[cfg(test)]
    pub fn point_on(&self, piece: Piece, d: &ElfDesign, now: f32) -> Option<Vec2> {
        let view = self.view(now, d)?;
        let mut hits = Vec::new();
        for i in 0..80 { for j in 0..80 {
            let p = Vec2::new(-self.aspect + 2.0 * self.aspect * i as f32 / 79.0, -1.0 + 2.0 * j as f32 / 79.0);
            if self.piece_at(p, d, view) == Some(piece) { hits.push(p); }
        } }
        (!hits.is_empty()).then(|| hits[hits.len() / 2])
    }

    /// The centre of book cell `k` on the screen at rest (tests and the mirror).
    #[cfg(test)]
    pub fn cell_centre_for_test(&self, k: usize, now: f32) -> Vec2 { self.at_rest(now).map_or(STILL, |sc| self.cells(sc)[k].c) }

    #[cfg(test)]
    pub fn loom_for_test(&mut self) -> &mut Loom { &mut self.loom }
    #[cfg(test)]
    pub fn tailor_for_test(&mut self) -> &mut Tailor { &mut self.tailor }

    /// Whether a piece is held.
    pub fn gripping(&self) -> bool { self.grip.is_some() || self.loom.holding() || self.barber.holding() || self.tailor.holding() || self.temper.holding() }

    // roadmap: what the hand does, drawn over the screen at rest. The elf is
    // posed again in scratch (so its marks are known); then, through the
    // screen's view: a piece that would take the drop washed in yellow (on a
    // part's screen clipped to its glass, like the elf under it); a cell that
    // would take it ringed in yellow; whatever just took a fabric flashing
    // pale and fading; and the held thing itself, lifted out (never clipped:
    // it's come out of the glass) over a soft shadow, following the pointer,
    // or after a drop flying home.
    fn hand(&self, geo: &mut VertexBuffers<GpuVertex, u32>, d: Option<&ElfDesign>, book: &Book, now: f32) {
        let a = self.aspect;
        let Some(scene) = self.at_rest(now) else { return };
        let cells = self.cells(scene);
        let view = d.and_then(|d| self.view(now, d));
        let ring = self.ring();
        let mut scratch = VertexBuffers::new();
        let marks = match d { Some(d) => pose_elf_marked(&mut scratch, a, d, ring.elf.c, ring.elf.h.scale(2.0)).4, None => Vec::new() };
        let ranges = |piece: Piece| marks.iter().filter(move |m| m.0 == piece).map(|m| (m.1, m.2)).collect::<Vec<_>>();
        let wash = |geo: &mut VertexBuffers<GpuVertex, u32>, scratch: &mut VertexBuffers<GpuVertex, u32>, spot: Spot, col: [f32; 4]| {
            match spot {
                Spot::Cell(k) => { let r = cells[k]; rounded(geo, a, r.c, r.h.add(Vec2::new(0.012, 0.012)), r.h.x * 0.3, col); }
                Spot::Fresh => {}
                Spot::Piece(piece) => {
                    let Some(view) = view else { return };
                    // the cloth and each weave layer lie on the very same triangles: wash each
                    // one once, or a tartan (four or five passes) glows solid where a plain glows soft
                    let mut seen = std::collections::HashSet::new();
                    for (t0, t1) in ranges(piece) {
                        let (w0, i0) = (scratch.vertices.len(), scratch.indices.len());
                        for t in t0 / 3..t1 / 3 {
                            let tri: [GpuVertex; 3] = std::array::from_fn(|j| scratch.vertices[scratch.indices[3 * t + j] as usize]);
                            let key: [i32; 6] = std::array::from_fn(|j| (tri[j / 2].pos[j % 2] * 1e5) as i32);
                            if !seen.insert(key) { continue; }
                            for v in tri {
                                scratch.vertices.push(GpuVertex::flat(v.pos, col));
                                scratch.indices.push((scratch.vertices.len() - 1) as u32);
                            }
                        }
                        match view.glass {
                            Some(g) => {
                                let (v1, i1) = (scratch.vertices.len(), scratch.indices.len());
                                g.draw(scratch, a, (i0, i1), [0.0; 4]);
                                copy_out(geo, scratch, v1, i1);
                            }
                            None => { lens_copy(geo, scratch, w0, i0, a, &|p| p, 1.0); }
                        }
                    }
                }
            }
        };
        if let Some(h) = self.hover { wash(geo, &mut scratch, h, C_HOVER); }
        if let Some((t, t0)) = self.took {
            let k = 1.0 - ((now - t0) / TOOK_TIME).clamp(0.0, 1.0);
            if k > 0.0 { wash(geo, &mut scratch, t, [C_TOOK[0], C_TOOK[1], C_TOOK[2], C_TOOK[3] * k]); }
        }
        let lifted = match (self.grip, self.snap) {
            (Some(g), _) => Some((g.held, g.at.sub(g.from))),
            (None, Some(sn)) => {
                let u = (now - sn.t0) / SNAP_TIME;
                (u < 1.0).then(|| (sn.held, sn.off.scale(1.0 - smoothstep(0.0, 1.0, u))))
            }
            _ => None,
        };
        let Some((held, off)) = lifted else { return };
        let lift = off.len().min(0.02) / 0.02; // the shadow grows as it leaves home
        let nudge = Vec2::new(0.012, -0.018).scale(lift);
        match held {
            Spot::Fresh => {
                let (Some(sw), Some((part, t))) = (self.loom.fresh.as_ref(), self.loom_here(now)) else { return };
                let r = self.loom.fresh_rect(t, part);
                rounded(geo, a, r.c.add(off).add(nudge), r.h, r.h.x * 0.3, [LIFT_SHADOW[0], LIFT_SHADOW[1], LIFT_SHADOW[2], LIFT_SHADOW[3] * lift]);
                swatch::draw(geo, a, r.c.add(off), r.h.scale(0.9), sw);
            }
            Spot::Cell(k) => {
                let Some(Some(sw)) = book.get(k) else { return };
                let r = cells[k];
                rounded(geo, a, r.c.add(off).add(nudge), r.h, r.h.x * 0.3, [LIFT_SHADOW[0], LIFT_SHADOW[1], LIFT_SHADOW[2], LIFT_SHADOW[3] * lift]);
                swatch::draw(geo, a, r.c.add(off), r.h.scale(0.9), sw);
            }
            Spot::Piece(piece) => {
                let Some(view) = view else { return };
                for (shadow, nudge) in [(true, nudge), (false, STILL)] {
                    for (t0, t1) in ranges(piece) {
                        let first = geo.vertices.len() as u32;
                        for k in t0..t1 {
                            let mut v = scratch.vertices[scratch.indices[k] as usize];
                            let p = view.see(Vec2::new(v.pos[0] * a, v.pos[1])).add(off).add(nudge);
                            v.pos = [p.x / a, p.y];
                            if shadow { v = GpuVertex::flat(v.pos, [LIFT_SHADOW[0], LIFT_SHADOW[1], LIFT_SHADOW[2], LIFT_SHADOW[3] * lift]); }
                            geo.vertices.push(v);
                        }
                        geo.indices.extend((0..(t1 - t0) as u32).map(|k| first + k));
                    }
                }
            }
        }
    }

    // roadmap: the book's cells, framed like the crumbs; a filled cell shows
    // its swatch (the one in hand is still drawn at home: the hand holds a copy).
    fn book(&self, geo: &mut VertexBuffers<GpuVertex, u32>, scene: Scene, book: &Book) {
        let a = self.aspect;
        for (k, r) in self.cells(scene).iter().enumerate() {
            rounded(geo, a, r.c, r.h, r.h.x * 0.25, C_CRUMB_RIM);
            let face = r.h.scale(0.86);
            rounded(geo, a, r.c, face, r.h.x * 0.2, C_CRUMB);
            if let Some(Some(sw)) = book.get(k) { swatch::draw(geo, a, r.c, face.scale(0.9), sw); }
        }
    }

    // ---- drawing ----

    // roadmap: at rest, the screen and its breadcrumb. In flight, one camera
    // zooms toward the child's frame in its parent: scale K^e about the fixed
    // point F = c K / (K - 1) of the final zoom, so the frame glides out to fill
    // the screen exactly at e = 1 (an exponential zoom feels like falling at an
    // even pace). The parent is drawn through the camera and fades late; the
    // child is drawn in its frame through the same camera and fades in early.
    // Level 0, the keyboard, is drawn by `board`.
    /// Draw the designer as it is at `now`; `dirty`: the elf on the bench has unsaved changes.
    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, cast: &[Option<ElfDesign>], book: &Book, dirty: bool, now: f32, board: &dyn Fn(&mut VertexBuffers<GpuVertex, u32>)) {
        let a = self.aspect;
        let Some((f, e)) = self.flight.zip(self.progress(now)) else {
            let l = self.resting_level(now).unwrap_or(0);
            if l == 0 { board(geo); return; }
            self.screen(geo, cast, book, l, now);
            self.hand(geo, self.slot().and_then(|k| cast.get(k as usize)).and_then(|d| d.as_ref()), book, now);
            self.crumbs(geo, cast, l, 1.0);
            self.buttons(geo, dirty, 1.0, now);
            return;
        };
        let zoom = if f.inward { e } else { 1.0 - e };
        let pl = self.place(f.parent, f.child);
        let big_k = 1.0 / pl.s.max(1e-4);
        let fixed = if (big_k - 1.0).abs() > 1e-4 { pl.c.scale(big_k / (big_k - 1.0)) } else { STILL };
        let k = big_k.powf(zoom);
        let cam = move |p: Vec2| fixed.add(p.sub(fixed).scale(k));
        let from = geo.vertices.len();
        if f.parent == 0 { board(geo) } else { self.screen(geo, cast, book, f.parent, now) }
        lens(geo, from, a, &cam, 1.0 - smoothstep(0.6, 1.0, zoom));
        let from = geo.vertices.len();
        self.screen(geo, cast, book, f.child, now);
        lens(geo, from, a, &|p| cam(pl.map(p)), smoothstep(0.2, 0.7, zoom));
        let crumbs_to = if f.inward { f.child } else { f.parent.max(1) };
        self.crumbs(geo, cast, crumbs_to, if f.parent == 0 { zoom } else { 1.0 });
        self.buttons(geo, dirty, if f.parent == 0 { zoom } else { 1.0 }, now);
    }

    // roadmap: the three buttons, framed like the crumbs. Save and restore
    // only mean something when the elf has unsaved changes: then the floppy's
    // rim is lit and both stand at full strength; with nothing to save they're
    // faded back, still there so the eye learns where they live.
    fn buttons(&self, geo: &mut VertexBuffers<GpuVertex, u32>, dirty: bool, alpha: f32, now: f32) {
        if alpha <= 0.01 { return; }
        let a = self.aspect;
        for b in [Target::Back, Target::Restore, Target::Save] {
            let from = geo.vertices.len();
            let r = self.button_rect(b);
            // unsaved: the floppy's rim blinks lit, as Enter's does on the keyboard
            let blink = 0.5 + 0.5 * (now * 4.0).sin();
            let rim = if dirty && b == Target::Save { [0, 1, 2, 3].map(|i| C_CRUMB_RIM[i] + (C_HERE[i] - C_CRUMB_RIM[i]) * blink) } else { C_CRUMB_RIM };
            rounded(geo, a, r.c, r.h, r.h.x * 0.25, rim);
            let face = Vec2::new(r.h.x * 0.88, r.h.y * 0.88);
            rounded(geo, a, r.c, face, r.h.x * 0.2, C_CRUMB);
            let inner = face.scale(0.8);
            match b {
                Target::Back => glyphs::door(geo, a, r.c, inner),
                Target::Restore => glyphs::restore(geo, a, r.c, inner),
                _ => match self.wrote_at.map(|t| (now - t) / super::keybox::SAVE_SHOW).filter(|u| *u < 1.0) {
                    Some(u) => glyphs::floppy_writing(geo, a, r.c, inner, u),
                    None => glyphs::floppy(geo, a, r.c, inner),
                },
            }
            let k = if b == Target::Back || dirty { 1.0 } else { 0.35 };
            lens(geo, from, a, &|p| p, alpha * k);
        }
    }

    fn crumbs(&self, geo: &mut VertexBuffers<GpuVertex, u32>, cast: &[Option<ElfDesign>], upto: usize, alpha: f32) {
        if alpha <= 0.01 { return; }
        let a = self.aspect;
        let from = geo.vertices.len();
        for l in 0..=upto {
            let r = self.crumb_rect(l);
            rounded(geo, a, r.c, r.h, r.h.x * 0.25, if l == upto { C_HERE } else { C_CRUMB_RIM });
            let face = Vec2::new(r.h.x * 0.88, r.h.y * 0.88);
            rounded(geo, a, r.c, face, r.h.x * 0.2, C_CRUMB);
            let d = self.slot().and_then(|k| cast.get(k as usize)).and_then(|d| d.as_ref());
            match (l, self.stack.get(l.wrapping_sub(1)), d) {
                (0, _, _) => glyphs::keyboard_mini(geo, a, r.c, face),
                (_, Some(Scene::Elf(_)), Some(d)) => portrait(geo, a, r.c, face, d, true),
                (_, Some(Scene::Part(_, p)), d) => self.part_picture(geo, d, *p, Disc { c: r.c, r: face.x }),
                _ => glyphs::dolly(geo, a, r.c, face),
            }
        }
        lens(geo, from, a, &|p| p, alpha);
    }

    /// One designer screen at level `l`, drawn full screen: the dimmed scene, then its panels.
    fn screen(&self, geo: &mut VertexBuffers<GpuVertex, u32>, cast: &[Option<ElfDesign>], book: &Book, l: usize, now: f32) {
        let a = self.aspect;
        quad(geo, a, STILL, Vec2::new(a, 1.0), [DIM_TO[0], DIM_TO[1], DIM_TO[2], DIM]);
        let Some(scene) = self.stack.get(l.wrapping_sub(1)).copied() else { return };
        let (Scene::Elf(k) | Scene::Part(k, _)) = scene;
        let d = cast.get(k as usize).and_then(|d| d.as_ref());
        self.book(geo, scene, book);
        match scene {
            Scene::Elf(_) => {
                let ring = self.ring();
                // the elf first (its box tells the tethers where to aim), then tethers under the panels
                let spots = match d {
                    Some(d) => { let (_, _, lo, hi) = pose_elf(geo, a, d, ring.elf.c, ring.elf.h.scale(2.0)); Some((lo, hi)) }
                    None => { glyphs::dolly(geo, a, ring.elf.c, ring.elf.h); None }
                };
                // its twin, turned away, as big as there's room for: the hair and the jersey from behind
                if let (Some(d), Some((lo, hi))) = (d, spots) {
                    let tall = hi.y - lo.y;
                    let mut discs: Vec<Disc> = ring.discs.to_vec();
                    discs.retain(|c| c.r > 0.0);
                    if let Some(r) = self.twin_room(scene, Rect { c: lo.add(hi).scale(0.5), h: hi.sub(lo).scale(0.5) }, &[], &discs, (0.95 * tall, 0.5 * tall), TWIN_WIDE) {
                        pose_elf_yawed(geo, a, d, r.c, r.h.scale(2.0), TWIN_YAW, false);
                    }
                }
                if let Some((lo, hi)) = spots {
                    for p in PARTS {
                        let at = lo.add(hi.sub(lo).mul(p.focus().0));
                        let disc = ring.discs[p.index()];
                        palette::stroke(geo, a, at, palette::rim_toward(disc.c, disc.r, at), 0.004, C_TETHER);
                        palette::disk(geo, a, at, 0.008, C_TETHER);
                    }
                }
                for p in PARTS { self.part_picture(geo, d, p, ring.discs[p.index()]); }
            }
            Scene::Part(_, p) => {
                let (disc, tools) = self.part_layout();
                match (p, d) {
                    (Part::Heart, _) => self.back_glass(geo, d, disc),
                    (Part::Head, Some(e)) => {
                        self.head_glass(geo, e, disc.c, disc.r, false); // hatless, hair and all: the barber's chair
                        // and two coins under it (user, session 3), the whole elf hatless in each:
                        // facing us, and turned away, the hair from behind
                        let under = Rect { c: Vec2::new(disc.c.x, disc.c.y - disc.r), h: Vec2::new(0.0, 0.0) };
                        if let Some(r) = self.twin_room(scene, under, &[tools], &[disc], (0.32 * disc.r, 0.16 * disc.r), COINS_WIDE) {
                            let cr = r.h.y;
                            for (k, yaw) in [(-1.0, 0.0), (1.0, TWIN_YAW)] {
                                let c = Vec2::new(r.c.x + k * (r.h.x - cr), r.c.y);
                                palette::disk(geo, a, c, cr, C_PANEL_RIM);
                                palette::disk(geo, a, c, cr - 0.006, WELL);
                                let tall = 1.7 * cr;
                                pose_elf_yawed(geo, a, e, c, Vec2::new(0.6 * tall, tall), yaw, true);
                            }
                        }
                    }
                    (Part::Body, Some(e)) => self.walk_glass(geo, e, disc, now),
                    _ => self.part_picture_aimed(geo, d, p, disc, self.loom.piece(p)),
                }
                rounded(geo, a, tools.c, tools.h, 0.03, C_PANEL_RIM);
                rounded(geo, a, tools.c, Vec2::new(tools.h.x - 0.008, tools.h.y - 0.008), 0.026, C_PANEL);
                if let Some(d) = d {
                    match p {
                        Part::Heart => {
                            let (top, bot) = Self::heart_split(tools);
                            self.jersey(geo, top, d);
                            self.temper.draw(geo, a, bot, d);
                        }
                        Part::Head => self.barber.draw(geo, a, tools, d, &|g, e, c, r, behind| self.head_glass(g, e, c, r, behind)),
                        Part::Body => self.tailor.draw(geo, a, tools, d),
                        _ => self.loom.draw(geo, a, tools, p, d, now),
                    }
                }
            }
        }
    }

    // roadmap: where a part screen's glass looks. With a piece in hand (a
    // clothing screen), at that piece: the box its triangles cover, as shares
    // of the elf's box, and enough height to show the larger of its height
    // and width with a margin (never less than a fifth of the elf). Else the
    // part's own focus.
    fn aim(&self, d: &ElfDesign, part: Part, piece: Option<Piece>) -> (Vec2, Option<f32>) {
        let (share, tall) = part.focus();
        let Some(piece) = piece else { return (share, tall) };
        let ring = self.ring();
        let a = self.aspect;
        let mut scratch = VertexBuffers::new();
        let (_, _, lo, hi, marks) = pose_elf_marked(&mut scratch, a, d, ring.elf.c, ring.elf.h.scale(2.0));
        let (mut blo, mut bhi) = (Vec2::new(f32::MAX, f32::MAX), Vec2::new(f32::MIN, f32::MIN));
        for (_, t0, t1) in marks.iter().filter(|m| m.0 == piece) {
            for &i in &scratch.indices[*t0..*t1] {
                let v = scratch.vertices[i as usize];
                let q = Vec2::new(v.pos[0] * a, v.pos[1]);
                blo = Vec2::new(blo.x.min(q.x), blo.y.min(q.y));
                bhi = Vec2::new(bhi.x.max(q.x), bhi.y.max(q.y));
            }
        }
        if blo.x > bhi.x { return (share, tall) } // not worn: the part's own view
        let size = hi.sub(lo);
        let mid = blo.add(bhi).scale(0.5).sub(lo);
        let span = (bhi.y - blo.y).max(bhi.x - blo.x) * 1.35;
        (Vec2::new(mid.x / size.x.max(1e-4), mid.y / size.y.max(1e-4)), Some((span / size.y.max(1e-4)).max(0.2)))
    }

    // roadmap: the body screen's glass: the elf walking in place, in profile.
    // Its walker is kept between frames (a RefCell: drawing is &self) and
    // rebuilt from the design when that changes: its puppet facing across the
    // glass, its gait from its genes and resting mood, its standing box taken
    // once (so the glass doesn't breathe as its limbs swing), then a short
    // pre-roll so it's caught mid-stride. Each draw steps it by the time since
    // the last (at most a tenth of a second, so a pause doesn't make it leap):
    // the walker's phase, the pose that gives, the cards' swing. Seen through
    // a glass on its standing box, with room above its hat and below its feet.
    fn walk_glass(&self, geo: &mut VertexBuffers<GpuVertex, u32>, d: &ElfDesign, disc: Disc, now: f32) {
        use crate::gait::{elf_pose, Walker};
        let a = self.aspect;
        let cam = crate::camera::Camera::new(1.0, 0.0);
        let key = d.render(0);
        let mut slot = self.walking.borrow_mut();
        let step = |w: &mut Walking, dt: f32| {
            w.walker.advance(&w.gait, WALK_STEPS, 1.0, dt);
            let side = crate::pantin::show_yaw(w.p.yaw, w.p.side).sin().abs();
            let pose = elf_pose(w.walker.phase, &w.gait, side, 1.0, 0.0, w.walker.jitter());
            w.p.root = Vec2::new(pose.root_dx, pose.root_dy);
            w.p.root_tilt = pose.root_tilt;
            w.p.aims.copy_from_slice(&pose.aims);
            w.p.twist = pose.twist;
            w.p.step(dt, 0.0);
        };
        if slot.as_ref().is_none_or(|w| w.key != key) {
            let mut p = d.puppet(Vec2::new(0.0, 4.0));
            p.yaw = std::f32::consts::FRAC_PI_2;
            let g = &d.genome;
            let mood = crate::feeling::Pad::new(g.get(crate::genome::EG::RestP), g.get(crate::genome::EG::RestA), g.get(crate::genome::EG::RestD));
            let mut scratch = VertexBuffers::new();
            p.draw(&mut scratch, &cam, a);
            let (mut lo, mut hi) = (Vec2::new(f32::MAX, f32::MAX), Vec2::new(f32::MIN, f32::MIN));
            for v in &scratch.vertices { let q = Vec2::new(v.pos[0] * a, v.pos[1]); lo = Vec2::new(lo.x.min(q.x), lo.y.min(q.y)); hi = Vec2::new(hi.x.max(q.x), hi.y.max(q.y)); }
            let mut w = Walking { key, p, gait: g.gait().moody(mood), walker: Walker::new(d.seed), last: now, fit: (lo.add(hi).scale(0.5), hi.y - lo.y) };
            for _ in 0..(WALK_PREROLL * 60.0) as usize { step(&mut w, 1.0 / 60.0); }
            *slot = Some(w);
        }
        let Some(w) = slot.as_mut() else { return };
        let dt = (now - w.last).clamp(0.0, 0.1);
        w.last = now;
        if dt > 0.0 { step(w, dt); }
        let mut scratch = VertexBuffers::new();
        w.p.draw(&mut scratch, &cam, a);
        let (v1, t1) = (scratch.vertices.len(), scratch.indices.len());
        let zoom = disc.r * 2.0 / (1.3 * w.fit.1).max(1e-4);
        Loupe { focus: w.fit.0, at: disc.c, zoom, r: disc.r }.draw(&mut scratch, a, (0, t1), WELL);
        copy_out(geo, &scratch, v1, t1);
        Loupe { focus: disc.c, at: disc.c, zoom: 1.0, r: disc.r }.rim(geo, a, false, false);
    }

    // roadmap: room for the twin (user, session 3: "we need to see the front
    // and back of the head to understand the dolly, pop up a tiny twin faced
    // ~175 degrees and somewhere near but clear of ui buttons and gears";
    // on the six-panel screen "near full size so hair and jersey can be read
    // from behind"; on the hair screen, then: "tiny full body front and back
    // coin sized ... under the portrait"). `wide`: the room's width for its height. Found as the layouts are made, from the window: what's
    // in the way is the elf (or the glass) `near`, the panels (discs), the
    // tools, the swatch book and the top bar's crumbs and buttons, each with
    // a margin. From the tallest wanted down to the least, in a dozen steps,
    // over a grid of spots on screen: the first height with any room wins,
    // at the spot nearest `near`. A window with no room for even the least
    // gets no twin. A search, so kept by window shape and layout.
    fn twin_room(&self, scene: Scene, near: Rect, rects: &[Rect], discs: &[Disc], tall: (f32, f32), wide: f32) -> Option<Rect> {
        const MARGIN: f32 = 0.025;
        const STEP: f32 = 0.025;
        let a = self.aspect;
        let tag = match scene { Scene::Elf(_) => 0, Scene::Part(_, p) => 1 + p.index() as u32 };
        let key = [a.to_bits(), tag, near.c.x.to_bits(), near.c.y.to_bits(), near.h.y.to_bits(), tall.0.to_bits() ^ wide.to_bits()];
        if let Some((_, r)) = self.twins.borrow().iter().find(|(k, _)| *k == key) { return *r; }
        let mut boxes: Vec<Rect> = rects.to_vec();
        if near.h.x > 0.0 { boxes.push(near); }
        boxes.extend(self.cells(scene));
        for l in 0..3 { boxes.push(self.crumb_rect(l)); }
        for b in [Target::Back, Target::Restore, Target::Save] { boxes.push(self.button_rect(b)); }
        let clear = |c: Vec2, h: Vec2| {
            c.x - h.x > -a + 0.02 && c.x + h.x < a - 0.02 && c.y - h.y > -0.98 && c.y + h.y < 0.97
                && boxes.iter().all(|b| (c.x - b.c.x).abs() > h.x + b.h.x + MARGIN || (c.y - b.c.y).abs() > h.y + b.h.y + MARGIN)
                && discs.iter().all(|d| {
                    let q = Vec2::new(d.c.x.clamp(c.x - h.x, c.x + h.x), d.c.y.clamp(c.y - h.y, c.y + h.y));
                    q.sub(d.c).len() > d.r + MARGIN
                })
        };
        let mut found = None;
        for k in 0..=12 {
            let t = tall.0 + (tall.1 - tall.0) * k as f32 / 12.0;
            let h = Vec2::new(0.5 * wide * t, 0.5 * t);
            let mut best: Option<(f32, Vec2)> = None;
            let (nx, ny) = ((2.0 * a / STEP) as i32, (2.0 / STEP) as i32);
            for i in 0..=nx {
                for j in 0..=ny {
                    let c = Vec2::new(-a + i as f32 * STEP, -1.0 + j as f32 * STEP);
                    if !clear(c, h) { continue; }
                    let d = c.sub(near.c).len();
                    if best.is_none_or(|(bd, _)| d < bd) { best = Some((d, c)); }
                }
            }
            if let Some((_, c)) = best { found = Some(Rect { c, h }); break; }
        }
        let mut twins = self.twins.borrow_mut();
        if twins.len() > 8 { twins.remove(0); }
        twins.push((key, found));
        found
    }

    /// A small glass on a version of the elf's head (the barber's style chips), facing us or from behind.
    fn head_glass(&self, geo: &mut VertexBuffers<GpuVertex, u32>, d: &ElfDesign, c: Vec2, r: f32, behind: bool) {
        let a = self.aspect;
        let ring = self.ring();
        let mut scratch = VertexBuffers::new();
        let (_, t0, lo, hi, _) = pose_elf_as(&mut scratch, a, d, ring.elf.c, ring.elf.h.scale(2.0), behind, true); // the barber takes its hat
        let (v1, t1) = (scratch.vertices.len(), scratch.indices.len());
        // the head and what hangs from it: long styles reach well below the chin
        let focus = lo.add(hi.sub(lo).mul(Vec2::new(0.5, 0.64)));
        let zoom = r * 2.0 / (0.52 * (hi.y - lo.y)).max(1e-4);
        Loupe { focus, at: c, zoom, r }.draw(&mut scratch, a, (t0, t1), WELL);
        copy_out(geo, &scratch, v1, t1);
        Loupe { focus: c, at: c, zoom: 1.0, r }.rim(geo, a, false, false);
    }

    /// The heart screen's glass: the elf facing the side a pick fills (front: toward us; back: turned away), its jersey in the middle of the glass.
    fn back_glass(&self, geo: &mut VertexBuffers<GpuVertex, u32>, d: Option<&ElfDesign>, disc: Disc) {
        let a = self.aspect;
        let Some(d) = d else { return self.part_picture(geo, None, Part::Heart, disc) };
        let ring = self.ring();
        let mut scratch = VertexBuffers::new();
        let (_, t0, lo, hi, _) = pose_elf_turned(&mut scratch, a, d, ring.elf.c, ring.elf.h.scale(2.0), self.jersey_slot == 1);
        let (v1, t1) = (scratch.vertices.len(), scratch.indices.len());
        let focus = lo.add(hi.sub(lo).mul(Vec2::new(0.5, 0.36))); // the jersey's height: the waist, mitten height
        let zoom = disc.r * 2.0 / (0.45 * (hi.y - lo.y)).max(1e-4);
        Loupe { focus, at: disc.c, zoom, r: disc.r }.draw(&mut scratch, a, (t0, t1), WELL);
        copy_out(geo, &scratch, v1, t1);
        Loupe { focus: disc.c, at: disc.c, zoom: 1.0, r: disc.r }.rim(geo, a, false, false);
    }

    // roadmap: the picker drawn: each place framed like a crumb, lit if a pick
    // fills it, showing its emblem large; each grid cell a small framed well
    // with its emblem in paper ink, the blank a dotted ring, and the cells now
    // worn ringed in the lit yellow.
    fn jersey(&self, geo: &mut VertexBuffers<GpuVertex, u32>, t: Rect, d: &ElfDesign) {
        let a = self.aspect;
        let (places, grid) = self.jersey_layout(t);
        const PAPER: [f32; 4] = [0.90, 0.86, 0.76, 1.0];
        let em = |geo: &mut VertexBuffers<GpuVertex, u32>, e: Emblem, c: Vec2, size: f32| e.draw(geo, a, &|q| Some(c.add(q.scale(size))), PAPER);
        for (k, r) in places.iter().enumerate() {
            rounded(geo, a, r.c, r.h, r.h.x * 0.25, if k == self.jersey_slot { C_HERE } else { C_CRUMB_RIM });
            rounded(geo, a, r.c, r.h.scale(0.88), r.h.x * 0.2, C_CRUMB);
            if let Some(e) = d.jersey.side(k) { em(geo, e, r.c, 1.5 * r.h.x); }
            side_mark(geo, a, Vec2::new(r.c.x + if k == 0 { -1.75 } else { 1.75 } * r.h.x, r.c.y), 0.5 * r.h.x, k == 1); // outboard of its place
        }
        let all = emblem::all();
        for (k, r) in grid.iter().enumerate() {
            let worn = k > 0 && d.jersey.wears(all[k - 1]);
            rounded(geo, a, r.c, r.h, r.h.x * 0.25, if worn { C_HERE } else { C_CRUMB_RIM });
            rounded(geo, a, r.c, r.h.scale(0.86), r.h.x * 0.2, C_CRUMB);
            match k.checked_sub(1) {
                Some(i) => em(geo, all[i], r.c, 1.5 * r.h.x),
                None => for j in 0..12 { let t = std::f32::consts::TAU * j as f32 / 12.0; palette::disk(geo, a, r.c.add(Vec2::new(t.cos(), t.sin()).scale(0.55 * r.h.x)), 0.06 * r.h.x, [PAPER[0], PAPER[1], PAPER[2], 0.6]); },
            }
        }
    }

    /// A part's picture, its glass aimed at `piece` if one is in hand.
    fn part_picture_aimed(&self, geo: &mut VertexBuffers<GpuVertex, u32>, d: Option<&ElfDesign>, p: Part, disc: Disc, piece: Option<Piece>) {
        match (d, piece) {
            (Some(e), Some(_)) => { let aim = self.aim(e, p, piece); self.part_picture_at(geo, d, p, disc, aim) }
            _ => self.part_picture(geo, d, p, disc),
        }
    }

    // roadmap: a panel's picture in a round well. A loupe panel poses the elf
    // in a scratch buffer at the elf screen's own size and place, so a panel
    // shows exactly what its tether points at; the loupe's view (clipped to
    // the circle) is all that's copied out, at a zoom that fits the part's
    // share of the elf's height into the circle. Body and heart are glyphs.
    fn part_picture(&self, geo: &mut VertexBuffers<GpuVertex, u32>, d: Option<&ElfDesign>, p: Part, disc: Disc) {
        self.part_picture_at(geo, d, p, disc, p.focus())
    }

    fn part_picture_at(&self, geo: &mut VertexBuffers<GpuVertex, u32>, d: Option<&ElfDesign>, p: Part, disc: Disc, aim: (Vec2, Option<f32>)) {
        let a = self.aspect;
        let (share, tall) = aim;
        match (tall, d) {
            (Some(tall), Some(d)) => {
                let ring = self.ring();
                let mut scratch = VertexBuffers::new();
                let (_, t0, lo, hi) = pose_elf(&mut scratch, a, d, ring.elf.c, ring.elf.h.scale(2.0));
                let (v1, t1) = (scratch.vertices.len(), scratch.indices.len());
                let focus = lo.add(hi.sub(lo).mul(share));
                let zoom = disc.r * 2.0 / (tall * (hi.y - lo.y)).max(1e-4);
                Loupe { focus, at: disc.c, zoom, r: disc.r }.draw(&mut scratch, a, (t0, t1), WELL);
                let base = geo.vertices.len() as u32;
                geo.vertices.extend_from_slice(&scratch.vertices[v1..]);
                geo.indices.extend(scratch.indices[t1..].iter().map(|i| base + i - v1 as u32));
            }
            _ => {
                palette::disk(geo, a, disc.c, disc.r, WELL);
                let half = Vec2::new(disc.r * 0.62, disc.r * 0.62);
                match p {
                    Part::Body => glyphs::variety(geo, a, disc.c, half, 1.0),
                    Part::Heart => glyphs::heart(geo, a, disc.c, half),
                    _ => glyphs::dolly(geo, a, disc.c, half),
                }
            }
        }
        Loupe { focus: disc.c, at: disc.c, zoom: 1.0, r: disc.r }.rim(geo, a, false, false);
    }
}

/// Move the vertices drawn since `from` through `f` (sim units) and fade them by `alpha`.
fn lens(geo: &mut VertexBuffers<GpuVertex, u32>, from: usize, aspect: f32, f: &dyn Fn(Vec2) -> Vec2, alpha: f32) {
    for v in &mut geo.vertices[from..] {
        let q = f(Vec2::new(v.pos[0] * aspect, v.pos[1]));
        v.pos = [q.x / aspect, q.y];
        v.color[3] *= alpha;
    }
}

/// Whether `p` is inside triangle abc (either winding; edges count).
fn inside(p: Vec2, a: Vec2, b: Vec2, c: Vec2) -> bool {
    let side = |u: Vec2, v: Vec2| (v.x - u.x) * (p.y - u.y) - (v.y - u.y) * (p.x - u.x);
    let (d1, d2, d3) = (side(a, b), side(b, c), side(c, a));
    !((d1 < 0.0 || d2 < 0.0 || d3 < 0.0) && (d1 > 0.0 || d2 > 0.0 || d3 > 0.0))
}

/// Copy `src`'s vertices and indices from (v0, i0) on into `geo`, as they are.
fn copy_out(geo: &mut VertexBuffers<GpuVertex, u32>, src: &VertexBuffers<GpuVertex, u32>, v0: usize, i0: usize) {
    let base = geo.vertices.len() as u32;
    geo.vertices.extend_from_slice(&src.vertices[v0..]);
    geo.indices.extend(src.indices[i0..].iter().map(|i| base + i - v0 as u32));
}

/// Copy as copy_out, moving each vertex through `f` (sim units) and fading it by `alpha`.
fn lens_copy(geo: &mut VertexBuffers<GpuVertex, u32>, src: &VertexBuffers<GpuVertex, u32>, v0: usize, i0: usize, aspect: f32, f: &dyn Fn(Vec2) -> Vec2, alpha: f32) {
    let from = geo.vertices.len();
    copy_out(geo, src, v0, i0);
    lens(geo, from, aspect, f, alpha);
}

// roadmap: which side a jersey place is, without a word: a little head
// above it, seen from the front (two eyes and a smile) or from behind (a cap
// of hair over the back of the head, no face).
fn side_mark(geo: &mut VertexBuffers<GpuVertex, u32>, a: f32, c: Vec2, r: f32, behind: bool) {
    const SKIN: [f32; 4] = [0.86, 0.72, 0.60, 1.0];
    const HAIR: [f32; 4] = [0.42, 0.26, 0.14, 1.0];
    const INK: [f32; 4] = [0.18, 0.12, 0.10, 1.0];
    palette::disk(geo, a, c, r, SKIN);
    if behind {
        palette::disk(geo, a, c.add(Vec2::new(0.0, 0.12 * r)), 0.9 * r, HAIR);
        palette::disk(geo, a, c.add(Vec2::new(0.0, -0.55 * r)), 0.55 * r, HAIR);
    } else {
        palette::disk(geo, a, c.add(Vec2::new(-0.35 * r, 0.15 * r)), 0.13 * r, INK);
        palette::disk(geo, a, c.add(Vec2::new(0.35 * r, 0.15 * r)), 0.13 * r, INK);
        for k in 0..5 { let t = -0.6 + 0.3 * k as f32; palette::disk(geo, a, c.add(Vec2::new(0.4 * r * t.sin(), -0.25 * r - 0.18 * r * t.cos())), 0.07 * r, INK); }
        palette::disk(geo, a, c.add(Vec2::new(0.0, 0.8 * r)), 0.55 * r, HAIR); // a fringe
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn door() -> Rect { Rect { c: Vec2::new(-1.4, 0.3), h: Vec2::new(0.1, 0.06) } }
    const STEP: f32 = FALL_TIME + 0.01;

    #[test]
    fn falling_in_and_flying_home() {
        let mut d = Designer::open(16.0 / 9.0, door(), 3, 0.0);
        assert!(!d.closed(0.1));
        let mut t = STEP;
        assert_eq!(d.press(Cap::Enter, t).0, Nudge::AtLimit, "Enter means nothing here yet");
        assert_eq!(d.press(Cap::Pick(Target::Part(Part::Shirt).code()), t).0, Nudge::Moved);
        t += STEP;
        d.settle(t);
        assert_eq!(d.stack.last(), Some(&Scene::Part(3, Part::Shirt)));
        assert_eq!(d.press(Cap::Pick(Target::Part(Part::Woollies).code()), t).0, Nudge::AtLimit, "panels only from the elf screen");
        assert_eq!(d.press(Cap::Seed(5), t), (Nudge::Moved, Some(5)), "a number swaps the elf in place");
        assert_eq!(d.stack.last(), Some(&Scene::Part(5, Part::Shirt)));
        assert_eq!(d.press(Cap::Pick(Target::Back.code()), t).0, Nudge::Moved, "the door is Esc");
        t += STEP;
        d.settle(t);
        assert_eq!(d.stack.last(), Some(&Scene::Elf(5)));
        assert_eq!(d.press(Cap::Col { col: 4, row: 0 }, t).0, Nudge::Moved, "T: the fifth panel");
        t += STEP;
        d.settle(t);
        assert_eq!(d.stack.last(), Some(&Scene::Part(5, Part::Pants)));
        assert_eq!(d.press(Cap::Tab, t).0, Nudge::Moved, "Tab flies all the way home");
        t += STEP;
        assert!(d.closed(t));
    }

    #[test]
    fn every_panel_can_be_clicked_and_none_overlap_at_any_window_shape() {
        for aspect in [0.5, 0.75, 1.0, 1.25, 16.0 / 9.0, 21.0 / 9.0, 32.0 / 9.0] {
            let d = Designer::open(aspect, door(), 0, -10.0);
            let ring = d.ring();
            for p in PARTS {
                let disc = ring.discs[p.index()];
                assert_eq!(d.hit(disc.c, 0.0), Some(Target::Part(p)), "aspect {aspect}: {p:?}");
                assert!(disc.c.x.abs() + disc.r <= aspect && disc.c.y.abs() + disc.r <= 1.0, "aspect {aspect}: {p:?} on screen");
                for q in PARTS.iter().filter(|q| q.index() > p.index()) {
                    let e = ring.discs[q.index()];
                    assert!(disc.c.sub(e.c).len() > disc.r + e.r, "aspect {aspect}: {p:?} and {q:?} overlap");
                }
            }
            assert_eq!(d.hit(d.crumb_rect(0).c, 0.0), Some(Target::Crumb(0)));
            for sc in [Scene::Elf(0), Scene::Part(0, Part::Shirt)] {
                let cells = d.cells(sc);
                for c in &cells {
                    assert!(c.c.x.abs() + c.h.x <= aspect && c.c.y - c.h.y >= -1.0, "aspect {aspect}: a cell on screen");
                    if sc == Scene::Elf(0) { for p in PARTS { let e = ring.discs[p.index()]; assert!(c.c.sub(e.c).len() > e.r + c.h.x, "aspect {aspect}: a cell clear of {p:?}"); } }
                }
                assert!(cells[1].c.x - cells[0].c.x > 2.0 * cells[0].h.x, "aspect {aspect}: cells don't overlap");
            }
            for b in [Target::Back, Target::Restore, Target::Save] {
                let r = d.button_rect(b);
                assert_eq!(d.hit(r.c, 0.0), Some(b), "aspect {aspect}");
                assert!(r.c.x - r.h.x > d.crumb_rect(2).c.x + d.crumb_rect(2).h.x, "aspect {aspect}: {b:?} clear of the breadcrumb");
                for p in PARTS { let e = ring.discs[p.index()]; assert!(r.c.sub(e.c).len() > e.r + r.h.x, "aspect {aspect}: {b:?} clear of {p:?}"); }
            }
        }
    }

    #[test]
    fn the_dolly_s_hat_dropped_on_its_breeches_gives_them_its_fabric() {
        let d = ElfDesign::parse("seed = 5\ncoat = royal\nlegs = plain black\nhat = gingham cream red\nmittens = plain green\ncoat.trim = zigzag cream red\nhat.trim = holly cream red\n", 1, 1.0);
        let cast = [Some(d.clone())];
        let bk = swatch::empty();
        let mut b = Designer::open(16.0 / 9.0, door(), 0, 0.0);
        let t = STEP;
        b.settle(t);
        // find a point on each piece by scanning the elf's box
        let ring = b.ring();
        let view = b.view(t, &d).expect("the elf screen shows the elf");
        let mut found = std::collections::HashMap::new();
        for i in 0..60 { for j in 0..120 {
            let p = Vec2::new(ring.elf.c.x - ring.elf.h.x + 2.0 * ring.elf.h.x * i as f32 / 59.0, ring.elf.c.y - ring.elf.h.y + 2.0 * ring.elf.h.y * j as f32 / 119.0);
            if let Some(pc) = b.piece_at(p, &d, view) { found.entry(format!("{pc:?}")).or_insert(p); }
        } }
        for want in ["Hat", "Coat", "Legs", "Mittens", "CoatBand", "HatBand"] { assert!(found.contains_key(want), "{want} can be taken hold of: found {:?}", found.keys()); }
        let (hat, legs) = (found["Hat"], found["Legs"]);
        assert!(b.grab(hat, t, cast[0].as_ref(), &bk));
        b.drag(legs, t + 0.1, cast[0].as_ref(), &bk);
        assert_eq!(b.hover, Some(Spot::Piece(Piece::Legs)), "the breeches light up under the hat");
        assert!(matches!(b.let_go(legs, t + 0.2, cast[0].as_ref(), &bk), Some(Outcome::Fabric(0, Piece::Hat, Piece::Legs))));
        assert!(b.snap.is_some(), "and the hat flies home");
        assert!(b.grab(hat, t + 1.0, cast[0].as_ref(), &bk));
        assert!(b.let_go(found["CoatBand"], t + 1.1, cast[0].as_ref(), &bk).is_none(), "cloth onto a band: a shrug");
        assert!(!b.grab(Vec2::new(-b.aspect * 0.99, -0.99), t + 2.0, cast[0].as_ref(), &bk), "open ground holds nothing");
        // the book: keep the hat in cell 2, wear it on the coat, move it, clear it
        let mut bk = bk;
        let cells = b.cells(Scene::Elf(0));
        assert!(b.grab(hat, t + 3.0, cast[0].as_ref(), &bk));
        assert!(matches!(b.let_go(cells[2].c, t + 3.1, cast[0].as_ref(), &bk), Some(Outcome::Keep(2, _))), "a piece dropped in a cell is kept");
        bk[2] = d.fabric_of(Piece::Hat);
        assert!(b.grab(cells[2].c, t + 4.0, cast[0].as_ref(), &bk), "a filled cell can be picked up");
        assert!(matches!(b.let_go(found["Coat"], t + 4.1, cast[0].as_ref(), &bk), Some(Outcome::Wear(0, _, Piece::Coat))));
        assert!(b.grab(cells[2].c, t + 5.0, cast[0].as_ref(), &bk));
        assert!(b.let_go(found["HatBand"], t + 5.1, cast[0].as_ref(), &bk).is_none(), "a cloth swatch on a band: a shrug");
        assert!(b.grab(cells[2].c, t + 6.0, cast[0].as_ref(), &bk));
        assert!(matches!(b.let_go(cells[4].c, t + 6.1, cast[0].as_ref(), &bk), Some(Outcome::Swap(2, 4))));
        assert!(b.grab(cells[2].c, t + 7.0, cast[0].as_ref(), &bk));
        assert!(matches!(b.let_go(Vec2::new(-b.aspect * 0.99, -0.99), t + 7.1, cast[0].as_ref(), &bk), Some(Outcome::Clear(2))), "off into open space: gone");
        assert!(!b.grab(cells[0].c, t + 8.0, None, &bk), "an empty cell holds nothing");
    }

    #[test]
    fn the_jersey_picker_fills_the_front_then_the_back_and_the_blank_clears() {
        use crate::emblem::Jersey;
        let d = ElfDesign::parse("seed = 4\n", 1, 1.0);
        let mut b = Designer::open(16.0 / 9.0, door(), 0, 0.0);
        let t = Designer::heart_split(b.part_layout().1).0;
        let (places, grid) = b.jersey_layout(t);
        let all = emblem::all();
        let cell = |e: Emblem| grid[1 + all.iter().position(|x| *x == e).unwrap()].c;
        let (_, e1) = b.jersey_press(cell(Emblem::Star), t, &d);
        let e1 = e1.unwrap();
        let (_, e2) = b.jersey_press(cell(Emblem::Char('7')), t, &e1);
        let e2 = e2.unwrap();
        assert_eq!(e2.jersey, Jersey { front: Some(Emblem::Star), back: Some(Emblem::Char('7')) }, "a star on the front, then 7 on the back");
        b.jersey_press(places[0].c, t, &e2);
        let (_, e3) = b.jersey_press(cell(Emblem::Bear), t, &e2);
        assert_eq!(e3.unwrap().jersey.front, Some(Emblem::Bear), "a side can be picked and refilled");
        b.jersey_press(places[0].c, t, &e2);
        let (_, e4) = b.jersey_press(grid[0].c, t, &e2);
        assert_eq!(e4.unwrap().jersey, Jersey { front: None, back: Some(Emblem::Char('7')) }, "the blank clears the front; the back keeps its own");
        for r in grid.iter().chain(places.iter()) {
            assert!((r.c.x - t.c.x).abs() + r.h.x <= t.h.x && (r.c.y - t.c.y).abs() + r.h.y <= t.h.y, "every cell inside the panel");
        }
    }

    #[test]
    fn the_body_screen_s_elf_walks_and_a_new_build_rebuilds_it() {
        let d = ElfDesign::roll(6, 1.0);
        let b = Designer::open(16.0 / 9.0, door(), 0, 0.0);
        let disc = Disc { c: Vec2::new(-0.8, 0.0), r: 0.6 };
        let shot = |e: &ElfDesign, now: f32| { let mut g = VertexBuffers::new(); b.walk_glass(&mut g, e, disc, now); g.vertices.iter().map(|v| v.pos[0] + 3.0 * v.pos[1]).sum::<f32>() };
        let (a0, a1) = (shot(&d, 1.0), shot(&d, 1.33));
        assert!((a0 - a1).abs() > 1e-3, "a third of a second later it has moved: it walks");
        let key0 = b.walking.borrow().as_ref().map(|w| w.key.clone());
        let mut tall = d.clone();
        tall.genome.set_index(crate::genome::EG::Height as usize, 1.3);
        shot(&tall, 1.4);
        assert_ne!(b.walking.borrow().as_ref().map(|w| w.key.clone()), key0, "a new build: a new walker");
    }

    #[test]
    fn codes_round_trip() {
        for t in PARTS.map(Target::Part).into_iter().chain((0..3).map(Target::Crumb)).chain([Target::Back, Target::Save, Target::Restore]) {
            assert_eq!(Target::from_code(t.code()), Some(t));
        }
    }
}
