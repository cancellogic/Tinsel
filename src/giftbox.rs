// giftbox — boxes under the trees (user, session 3): "a flimsy paper box look
// like the one a $5 phone charger might arrive in". About once a minute an
// elf pulls one out of wherever it keeps its baubles and sets it under a
// pine. What's inside is fixed when it's made but unknown till opened; elves
// (and, one day, bears) can tell food from clothing from "something else",
// never which.
//
// This file is the box and its contents: what can be inside, and how both
// are drawn. Who opens what, and what comes of it, is the green's business.

#![allow(dead_code)]

use crate::camera::Camera;
use crate::draw::{GpuVertex, VertexBuffers};
use crate::fabric::Cloth;
use crate::ground::{far_snow, haze};
use crate::livery::{pack_fx, part_tag, GiftBoxPart as G, PaintShop, Part};
use crate::penguin::{fan, Kit, INK};
use crate::sim::{Rng, Vec2};

/// What a band plays (badly).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Horn { Tuba, Flute, Drum, Maraca, Trombone, Triangle }
pub const HORNS: [Horn; 6] = [Horn::Tuba, Horn::Flute, Horn::Drum, Horn::Maraca, Horn::Trombone, Horn::Triangle];

#[derive(Clone, Debug)]
pub enum Inside {
    // clothing (an elf knows it's clothing; never which)
    Cap(Cloth), Scarf(Cloth), Mittens(Cloth), Socks(Cloth),
    // food
    Chocolate, Eggnog, Honey, Fish, Fruitcake,
    // something else
    Carrot, SnowmanBits, Instrument(Horn), Mistletoe, Star, Tinsel, Snowballs, Coal, Empty,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort { Clothing, Food, Other }

impl Inside {
    pub fn sort(&self) -> Sort {
        match self {
            Inside::Cap(_) | Inside::Scarf(_) | Inside::Mittens(_) | Inside::Socks(_) => Sort::Clothing,
            Inside::Chocolate | Inside::Eggnog | Inside::Honey | Inside::Fish | Inside::Fruitcake => Sort::Food,
            _ => Sort::Other,
        }
    }

    // roadmap: what's in a new box: a weighted draw (clothing about a third,
    // food a quarter, the rest something else), any cloth from a fresh
    // outfit roll (gifts never match: user, session 2).
    pub fn roll(rng: &mut Rng) -> Inside {
        const W: [(u8, f32); 18] = [(0, 8.0), (1, 8.0), (2, 8.0), (3, 6.0), (4, 7.0), (5, 7.0), (6, 3.0), (7, 3.0), (8, 5.0),
            (9, 4.0), (10, 3.0), (11, 12.0), (12, 4.0), (13, 3.0), (14, 4.0), (15, 4.0), (16, 4.0), (17, 4.0)];
        let total: f32 = W.iter().map(|w| w.1).sum();
        let mut r = rng.unit() * total;
        let mut pick = 0;
        for (k, w) in W { if r < w { pick = k; break; } r -= w; }
        let cloth = |rng: &mut Rng| { let fit = crate::fabric::Outfit::roll(rng.fork()); match (rng.unit() * 3.0) as u32 { 0 => fit.coat, 1 => fit.legs, _ => fit.hat } };
        match pick {
            0 => Inside::Cap(cloth(rng)), 1 => Inside::Scarf(cloth(rng)), 2 => Inside::Mittens(cloth(rng)), 3 => Inside::Socks(cloth(rng)),
            4 => Inside::Chocolate, 5 => Inside::Eggnog, 6 => Inside::Honey, 7 => Inside::Fish, 8 => Inside::Fruitcake,
            9 => Inside::Carrot, 10 => Inside::SnowmanBits, 11 => Inside::Instrument(HORNS[(rng.unit() * 6.0) as usize % 6]),
            12 => Inside::Mistletoe, 13 => Inside::Star, 14 => Inside::Tinsel, 15 => Inside::Snowballs, 16 => Inside::Coal, _ => Inside::Empty,
        }
    }
}

pub struct GiftBox {
    pub id: u64,
    pub at: Vec2,              // on the ground: x, z
    pub lift: f32,
    pub inside: Inside,
    pub offering: bool,        // left for the bear (wrapped honey or fish): elves leave it be
    pub opened: Option<f32>,   // when its flaps popped
    pub taken: bool,           // its contents are gone (taken out, eaten, worn)
    pub held: Option<u64>,     // an elf carrying it (a fruitcake on its way to someone else)
    pub claimed: Option<u64>,  // an elf on its way to open it
    pub tree: Option<u64>,     // the pine it was set under
    pub sat_in: Option<u64>,   // an elf sitting in it (an empty box: warm, and a sled)
    pub burn: Option<f32>,     // dragged to a fire, empty: 0..1 how far it's sunk into the flames
    pub size: f32,
    pub paper: [f32; 3],
    pub print: [f32; 3],
    pub seed: u32,
}

/// How much finer a box's paper takes a pattern than a body does (wrapping paper prints small: at a body's
/// scale a box would wear two checks of gingham).
const WRAP_FINE: f32 = 4.0;
/// The dark inside of an opened box (no part of its paper).
const INSIDE: [f32; 3] = [0.12, 0.1, 0.08];
// a box's paper and print are its parts (livery.rs: GiftBoxPart), each box rolling its own from these until finished
pub(crate) const PAPERS: [[f32; 3]; 3] = [[0.55, 0.55, 0.52], [0.5, 0.4, 0.27], [0.56, 0.54, 0.48]]; // white card, kraft, off-white
pub(crate) const PRINTS: [[f32; 3]; 5] = [[0.1, 0.25, 0.5], [0.5, 0.08, 0.06], [0.06, 0.32, 0.12], [0.08, 0.08, 0.1], [0.5, 0.36, 0.05]];

impl GiftBox {
    pub fn new(id: u64, at: Vec2, lift: f32, inside: Inside, tree: Option<u64>, rng: &mut Rng) -> GiftBox {
        GiftBox {
            id, at, lift, inside, offering: false, opened: None, taken: false, held: None, claimed: None, tree, sat_in: None, burn: None,
            size: 0.85 + 0.35 * rng.unit(),
            paper: PAPERS[(rng.unit() * 3.0) as usize % 3], print: PRINTS[(rng.unit() * 5.0) as usize % 5], seed: (rng.unit() * 1e6) as u32,
        }
    }

    pub fn free(&self) -> bool { self.opened.is_none() && self.held.is_none() && self.claimed.is_none() }

    // roadmap: draw the box. A cheap carton: its eight corners in the world
    // (crumpled a little by its seed: no two corners true), projected; we see
    // its front, its top (or, opened, the dark inside with two flaps standing
    // up at the sides) and the side toward the camera's middle. Each face is
    // inked, then papered (top lightest, side darkest), and the front gets a
    // thin printed band and a little logo block. Whatever's inside, opened
    // and not yet taken, rises out of it as it pops (a paper icon); `hold`
    // draws it at a carrier's hands instead.
    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, cam: &Camera, aspect: f32, now: f32, hold: Option<[f32; 3]>, shop: &PaintShop) {
        let (cx, base, cz) = match hold { Some(h) => (h[0], h[1], h[2]), None => (self.at.x, self.lift, self.at.y) };
        let (w, hgt, d) = (0.2 * self.size, 0.13 * self.size, 0.13 * self.size);
        let mut lot = Rng::new(self.seed as u64);
        let mut j = || 0.012 * self.size * lot.signed();
        // corners: [x-, x+] x [bottom, top] x [front (near us), back]
        let mut c = [[0.0f32; 3]; 8];
        for (k, p) in c.iter_mut().enumerate() {
            let sx = if k & 1 == 0 { -0.5 } else { 0.5 };
            let top = k & 2 != 0;
            let back = k & 4 != 0;
            *p = [cx + sx * w + j(), base + if top { hgt + j() } else { 0.0 }, cz + if back { 0.5 * d } else { -0.5 * d } + 0.3 * j()];
        }
        let Some(s) = c.iter().map(|p| cam.project(p[0], p[1], p[2])).collect::<Option<Vec<Vec2>>>() else { return };
        let hz = haze(cz) * 0.9;
        let far = far_snow();
        let col = |rgb: [f32; 3], k: f32| [rgb[0] * k * (1.0 - hz) + far[0] * hz, rgb[1] * k * (1.0 - hz) + far[1] * hz, rgb[2] * k * (1.0 - hz) + far[2] * hz, 1.0];
        // roadmap: a patch of a part (the paper or the print): flat in the part's
        // ink (this box's own roll where nobody's finished boxes), or its cloth
        // over that, its uvs from `local` (the patch's corners flat on its own
        // face, in world units, so a pattern lies square on each face and is
        // the same size on every box); tagged with the part, carrying its effect
        let patch = |geo: &mut VertexBuffers<GpuVertex, u32>, pts: &[Vec2], local: &[Vec2], part: G, rolled: [f32; 3], k: f32| {
            let v0 = geo.vertices.len();
            let p = Part::from(part);
            fan(geo, aspect, pts, col(shop.ink(p, rolled), k));
            if let Some(f) = shop.get(p).filter(|f| f.cloth.spec.weave != crate::fabric::Weave::Plain) {
                for l in &f.cloth.passes() {
                    let uvs: Vec<[f32; 2]> = local.iter().map(|q| crate::fabric::Cloth::uv(l, q.scale(WRAP_FINE))).collect();
                    let (g, a) = l.inks(|c| { let c = col(c, k); [c[0], c[1], c[2]] }, 1.0);
                    crate::puppet::fan_uv_g(geo, aspect, pts, &uvs, g, a, l.code);
                }
            }
            crate::puppet::finish_fx(geo, aspect, pts, local, shop.get(p), None, k, &col); // (its cells in world units: no WRAP_FINE)
            let fx = part_tag(pack_fx(shop.get(p).and_then(|f| f.over)), p.k);
            for v in &mut geo.vertices[v0..] { v.fx = fx; }
        };
        let rim = |geo: &mut VertexBuffers<GpuVertex, u32>, pts: &[Vec2]| {
            let m = pts.iter().fold(Vec2::new(0.0, 0.0), |a, p| a.add(*p)).scale(1.0 / pts.len() as f32);
            let ink: Vec<Vec2> = pts.iter().map(|p| { let d = p.sub(m); if d.len() > 1e-6 { p.add(d.norm().scale(0.0035)) } else { *p } }).collect();
            fan(geo, aspect, &ink, col(INK, 1.0));
        };
        let sq = |a: f32, b: f32| [Vec2::new(0.0, 0.0), Vec2::new(a, 0.0), Vec2::new(a, b), Vec2::new(0.0, b)];
        let face = |geo: &mut VertexBuffers<GpuVertex, u32>, q: [usize; 4], local: [Vec2; 4], k: f32| {
            let pts: Vec<Vec2> = q.iter().map(|&i| s[i]).collect();
            rim(geo, &pts);
            patch(geo, &pts, &local, G::Paper, self.paper, k);
        };
        // the side toward the camera's middle (its corners: bottom front, top front, top back, bottom back)
        let side = if cx > cam.x { [0, 2, 6, 4] } else { [1, 3, 7, 5] };
        face(geo, side, [Vec2::new(0.0, 0.0), Vec2::new(0.0, hgt), Vec2::new(d, hgt), Vec2::new(d, 0.0)], 0.72);
        let open = self.opened.is_some();
        if open {
            // the dark inside: no part of the paper
            let pts: Vec<Vec2> = [2, 3, 7, 6].iter().map(|&i| s[i]).collect();
            rim(geo, &pts);
            fan(geo, aspect, &pts, col(INSIDE, 1.0));
        } else {
            face(geo, [2, 3, 7, 6], sq(w, d), 1.08);
        }
        face(geo, [0, 1, 3, 2], sq(w, hgt), 0.92);
        // the print: a thin band across the front and a logo block
        let lerp = |a: Vec2, b: Vec2, t: f32| a.add(b.sub(a).scale(t));
        let band = |t0: f32, t1: f32| [lerp(s[0], s[2], t0), lerp(s[1], s[3], t0), lerp(s[1], s[3], t1), lerp(s[0], s[2], t1)];
        let flat = |x0: f32, x1: f32, y0: f32, y1: f32| [Vec2::new(x0 * w, y0 * hgt), Vec2::new(x1 * w, y0 * hgt), Vec2::new(x1 * w, y1 * hgt), Vec2::new(x0 * w, y1 * hgt)];
        patch(geo, &band(0.58, 0.68), &flat(0.0, 1.0, 0.58, 0.68), G::Print, self.print, 1.0);
        let l0 = lerp(s[0], s[1], 0.12);
        let l1 = lerp(s[0], s[1], 0.32);
        let up = s[2].sub(s[0]);
        patch(geo, &[l0.add(up.scale(0.18)), l1.add(up.scale(0.18)), l1.add(up.scale(0.42)), l0.add(up.scale(0.42))], &flat(0.12, 0.32, 0.18, 0.42), G::Print, self.print, 0.8);
        // opened: two flaps standing up off the sides of the top
        if open {
            let pop = ((now - self.opened.unwrap_or(now)) / 0.35).clamp(0.0, 1.0);
            let rise = up.scale(0.75 * pop);
            let out = s[1].sub(s[0]).scale(0.18 * pop);
            for (a, b, o) in [(2, 6, out.scale(-1.0)), (3, 7, out)] {
                let q = [s[a], s[b], s[b].add(rise).add(o), s[a].add(rise).add(o)];
                patch(geo, &q, &sq(d, 0.75 * hgt * pop), G::Paper, self.paper, 0.85);
            }
            if !self.taken {
                // what's inside, risen out of it
                let top = lerp(s[2], s[7], 0.5);
                let Some(u) = cam.project(cx, base + 1.0, cz) else { return };
                let unit = (u.y - s[0].y).abs() * 0.3 * self.size;
                let lifted = top.add(Vec2::new(0.0, unit * 0.25 * pop));
                let mut k = Kit { shop: crate::livery::PaintShop::stock_ref(), geo, c: lifted, unit, dir: 1.0, sx: 1.0, sy: 1.0, aspect, hz, far, fade: 1.0, h: 0.3, over: 0.0, pass: 0 };
                draw_inside(&mut k, &self.inside, now);
            }
        }
    }
}

// roadmap: the contents as little paper icons, in a frame of unit height
// (the box's own scale), sitting on the box's top: each a few inked shapes.
pub fn draw_inside(k: &mut Kit, inside: &Inside, now: f32) {
    let v = |x: f32, y: f32| Vec2::new(x, y);
    match inside {
        Inside::Cap(c) => { k.oval_cloth(v(0.0, 0.25), 0.3, 0.2, 0.0, c, 1.0); k.oval_cloth(v(0.3, 0.12), 0.25, 0.06, 0.0, c, 0.8); }
        Inside::Scarf(c) => { k.oval_cloth(v(0.0, 0.2), 0.35, 0.16, 0.0, c, 1.0); k.oval_cloth(v(0.18, 0.05), 0.08, 0.22, 0.4, c, 0.9); }
        Inside::Mittens(c) => { for x in [-0.18f32, 0.18] { k.oval_cloth(v(x, 0.25), 0.14, 0.2, 0.0, c, 1.0); k.oval_cloth(v(x + 0.13, 0.25), 0.05, 0.08, 0.5, c, 0.9); } }
        Inside::Socks(c) => { for x in [-0.15f32, 0.15] { k.oval_cloth(v(x, 0.35), 0.08, 0.25, 0.0, c, 1.0); k.oval_cloth(v(x + 0.1, 0.12), 0.15, 0.07, 0.0, c, 1.0); } }
        Inside::Chocolate => {
            for x in [-0.12f32, 0.12] { k.oval(v(x, 0.32), 0.16, 0.16, 0.0, [0.52, 0.04, 0.07], 1.0); }
            k.poly(&[v(-0.27, 0.27), v(0.27, 0.27), v(0.0, -0.02)], [0.52, 0.04, 0.07], 1.0);
        }
        Inside::Eggnog => {
            k.oval(v(0.24, 0.25), 0.1, 0.12, 0.0, [0.55, 0.53, 0.48], 0.85);
            k.poly(&[v(-0.18, 0.0), v(0.18, 0.0), v(0.2, 0.42), v(-0.2, 0.42)], [0.55, 0.53, 0.48], 1.0);
            k.oval(v(0.0, 0.42), 0.2, 0.05, 0.0, [0.58, 0.55, 0.42], 1.0);
        }
        Inside::Honey => {
            k.poly(&[v(-0.18, 0.0), v(0.18, 0.0), v(0.2, 0.36), v(-0.2, 0.36)], [0.56, 0.36, 0.04], 1.0);
            k.oval(v(0.0, 0.4), 0.22, 0.06, 0.0, [0.4, 0.1, 0.06], 1.0);
        }
        Inside::Fish => {
            k.oval(v(0.0, 0.22), 0.3, 0.12, 0.0, [0.38, 0.45, 0.5], 1.0);
            k.poly(&[v(-0.26, 0.22), v(-0.46, 0.36), v(-0.46, 0.08)], [0.38, 0.45, 0.5], 0.9);
            k.dot(v(0.18, 0.25), 0.025, INK, 1.0);
        }
        Inside::Fruitcake => {
            k.poly(&[v(-0.3, 0.0), v(0.3, 0.0), v(0.28, 0.28), v(-0.28, 0.28)], [0.28, 0.15, 0.07], 1.0);
            for (x, y, c) in [(-0.15, 0.16, [0.5, 0.06, 0.06]), (0.05, 0.08, [0.06, 0.36, 0.1]), (0.18, 0.2, [0.5, 0.06, 0.06]), (-0.02, 0.22, [0.06, 0.36, 0.1])] { k.dot(v(x, y), 0.035, c, 1.0); }
        }
        Inside::Carrot => {
            k.poly(&[v(-0.07, 0.45), v(0.07, 0.45), v(0.0, -0.02)], [0.58, 0.28, 0.04], 1.0);
            for a in [-0.4f32, 0.0, 0.4] { k.oval(v(0.0, 0.45).add(Vec2::new(0.0, 0.1).rot(a)), 0.03, 0.09, a, [0.06, 0.34, 0.08], 1.0); }
        }
        Inside::SnowmanBits => {
            for (x, y) in [(-0.18, 0.1), (0.0, 0.14), (0.18, 0.1)] { k.dot(v(x, y), 0.05, [0.02, 0.02, 0.025], 1.0); }
            for s in [-1.0f32, 1.0] { k.poly(&[v(0.05 * s, 0.25), v(0.35 * s, 0.45), v(0.33 * s, 0.48), v(0.04 * s, 0.29)], [0.3, 0.2, 0.1], 1.0); }
        }
        Inside::Instrument(h) => draw_horn(k, *h, v(0.0, 0.2), 1.0, now),
        Inside::Mistletoe => {
            for a in [-0.6f32, 0.0, 0.6] { k.oval(v(0.0, 0.25).add(Vec2::new(0.0, 0.12).rot(a)), 0.06, 0.13, a, [0.1, 0.36, 0.12], 1.0); }
            for (x, y) in [(-0.04, 0.2), (0.04, 0.22), (0.0, 0.16)] { k.dot(v(x, y), 0.035, [0.58, 0.58, 0.55], 1.0); }
        }
        Inside::Star => {
            // a weird star: six uneven points
            let pts: Vec<Vec2> = (0..12).map(|j| { let a = j as f32 / 12.0 * std::f32::consts::TAU; let r = if j % 2 == 0 { 0.3 + 0.08 * ((j * 7) % 3) as f32 } else { 0.12 }; v(0.0, 0.3).add(Vec2::new(r * a.sin(), r * a.cos())) }).collect();
            k.poly(&pts, [0.58, 0.5, 0.2], 1.0);
        }
        Inside::Tinsel => {
            for j in 0..5 { let x = -0.24 + 0.12 * j as f32; k.poly(&[v(x, 0.0), v(x + 0.04, 0.0), v(x + 0.1, 0.45), v(x + 0.06, 0.45)], [0.55, 0.56, 0.58], 0.85 + 0.05 * (j % 2) as f32); }
        }
        Inside::Snowballs => { for (x, y) in [(-0.17, 0.12), (0.17, 0.12), (0.0, 0.34)] { k.oval(v(x, y), 0.15, 0.15, 0.0, [0.56, 0.57, 0.58], 1.0); } }
        Inside::Coal => { k.oval(v(0.0, 0.16), 0.22, 0.16, 0.3, [0.02, 0.02, 0.025], 1.0); k.dot(v(-0.06, 0.22), 0.05, [0.12, 0.12, 0.14], 1.0); }
        Inside::Empty => {}
    }
}

/// Where a horn that's blown meets the mouth, in draw_horn's own units (at
/// the origin, scale 1); None for the ones played by hand (session 3: "flutes,
/// trombones and tuba missing the mouth on music").
pub fn horn_mouth(h: Horn) -> Option<Vec2> {
    match h {
        Horn::Tuba => Some(Vec2::new(-0.08, 0.78)),     // up its lead pipe: the coil sits at the belly
        Horn::Flute => Some(Vec2::new(-0.30, 0.005)),   // the embouchure, near one end: the rod runs off to the side
        Horn::Trombone => Some(Vec2::new(0.12, 0.12)),  // the bell end of the slide: the bell by the cheek, the slide out the other way
        _ => None,
    }
}

// roadmap: an instrument, in hand or in a box: a few inked card shapes at
// `at` and scale `s` (a tuba's coil and bell and the lead pipe up to its
// mouthpiece, a flute's rod and its embouchure hole, a drum, a maraca, a
// trombone's slide and mouthpiece, a triangle with its stick). The blown
// ones' mouthpieces are at horn_mouth.
pub fn draw_horn(k: &mut Kit, h: Horn, at: Vec2, s: f32, now: f32) {
    let v = |x: f32, y: f32| at.add(Vec2::new(x * s, y * s));
    const BRASS: [f32; 3] = [0.58, 0.44, 0.1];
    const SILVER: [f32; 3] = [0.55, 0.56, 0.58];
    match h {
        Horn::Tuba => {
            k.oval(v(0.0, 0.0), 0.22 * s, 0.22 * s, 0.0, BRASS, 1.0);
            k.oval(v(0.0, 0.0), 0.12 * s, 0.12 * s, 0.0, [0.12, 0.1, 0.06], 1.0);
            k.poly(&[v(0.1, 0.1), v(0.2, 0.42), v(0.42, 0.48), v(0.26, 0.06)], BRASS, 1.0);
            // the lead pipe, from the top of the coil up to the mouthpiece's cup
            k.poly(&[v(-0.13, 0.17), v(-0.09, 0.2), v(-0.06, 0.74), v(-0.10, 0.74)], BRASS, 1.0);
            k.oval(v(-0.08, 0.76), 0.035 * s, 0.025 * s, 0.0, BRASS, 1.0);
        }
        Horn::Flute => {
            k.poly(&[v(-0.4, -0.02), v(0.4, -0.02), v(0.4, 0.03), v(-0.4, 0.03)], SILVER, 1.0);
            k.dot(v(-0.30, 0.005), 0.012, [0.12, 0.12, 0.13], 1.0); // the embouchure hole, at the lips
            for j in 0..4 { k.dot(v(0.0 + 0.08 * j as f32, 0.005), 0.01, [0.3, 0.3, 0.32], 1.0); }
        }
        Horn::Drum => {
            k.poly(&[v(-0.22, -0.18), v(0.22, -0.18), v(0.22, 0.12), v(-0.22, 0.12)], [0.5, 0.08, 0.07], 1.0);
            k.oval(v(0.0, 0.12), 0.22 * s, 0.06 * s, 0.0, [0.56, 0.54, 0.48], 1.0);
            let beat = (now * 6.0).sin() * 0.15;
            k.poly(&[v(0.1, 0.18 + beat), v(0.35, 0.4 + beat), v(0.37, 0.38 + beat), v(0.12, 0.16 + beat)], [0.35, 0.22, 0.1], 1.0);
        }
        Horn::Maraca => {
            let shake = (now * 11.0).sin() * 0.06;
            k.poly(&[v(-0.02, -0.25), v(0.02, -0.25), v(0.02 + shake, 0.05), v(-0.02 + shake, 0.05)], [0.35, 0.22, 0.1], 1.0);
            k.oval(v(shake, 0.15), 0.12 * s, 0.15 * s, 0.0, [0.5, 0.3, 0.06], 1.0);
        }
        Horn::Trombone => {
            let slide = 0.12 * ((now * 2.5).sin() * 0.5 + 0.5);
            k.poly(&[v(-0.35, 0.0), v(0.2, 0.0), v(0.2, 0.04), v(-0.35, 0.04)], BRASS, 1.0);
            k.poly(&[v(-0.35 - slide, 0.1), v(0.2, 0.1), v(0.2, 0.14), v(-0.35 - slide, 0.14)], BRASS, 1.0);
            k.poly(&[v(0.18, 0.02), v(0.4, -0.1), v(0.4, 0.26), v(0.18, 0.12)], BRASS, 1.0);
            k.oval(v(0.12, 0.12), 0.03 * s, 0.025 * s, 0.0, BRASS, 1.0); // the mouthpiece
        }
        Horn::Triangle => {
            let pts = [v(0.0, 0.3), v(0.24, -0.12), v(-0.24, -0.12)];
            for j in 0..3 { let (a, b) = (pts[j], pts[(j + 1) % 3]); let n = b.sub(a).perp().norm().scale(0.02 * s); k.poly(&[a.add(n), b.add(n), b.sub(n), a.sub(n)], SILVER, 1.0); }
            let tap = (now * 7.0).sin().max(0.0) * 0.08;
            k.poly(&[v(0.3 + tap, 0.0), v(0.5 + tap, 0.25), v(0.52 + tap, 0.24), v(0.32 + tap, -0.01)], SILVER, 0.8);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::livery::numbers;
    type Draw = Box<dyn Fn(&mut VertexBuffers<GpuVertex, u32>, &PaintShop)>;

    // roadmap: every way a box is drawn: each paper with each print, closed,
    // to the camera's left and right (so each side face shows), then opened
    // (flaps up, its gift risen) and carried in someone's hands. Close (z 1.5)
    // so no haze mixes in.
    fn every_pose() -> Vec<(String, Draw)> {
        let cam = Camera::new(1.0 / 8.0, crate::scene::horizon(0.0));
        let mut rng = Rng::new(31);
        let mut out: Vec<(String, Draw)> = Vec::new();
        for (pi, paper) in PAPERS.iter().enumerate() {
            for (qi, print) in PRINTS.iter().enumerate() {
                let x = if (pi + qi) % 2 == 0 { -0.4 } else { 0.4 };
                let mut b = GiftBox::new(1, Vec2::new(x, 1.5), 0.0, Inside::Empty, None, &mut rng);
                b.paper = *paper;
                b.print = *print;
                out.push((format!("closed_{pi}{qi}"), Box::new(move |g: &mut VertexBuffers<GpuVertex, u32>, s: &PaintShop| b.draw(g, &cam, 16.0 / 9.0, 2.0, None, s))));
            }
        }
        let mut b = GiftBox::new(2, Vec2::new(0.3, 1.5), 0.0, Inside::Chocolate, None, &mut rng);
        b.opened = Some(0.0);
        out.push(("opened".into(), Box::new(move |g: &mut VertexBuffers<GpuVertex, u32>, s: &PaintShop| b.draw(g, &cam, 16.0 / 9.0, 2.0, None, s))));
        let b = GiftBox::new(3, Vec2::new(0.0, 4.0), 0.0, Inside::Empty, None, &mut rng);
        out.push(("carried".into(), Box::new(move |g: &mut VertexBuffers<GpuVertex, u32>, s: &PaintShop| b.draw(g, &cam, 16.0 / 9.0, 2.0, Some([-0.3, 0.4, 1.5]), s))));
        out
    }

    #[test]
    fn every_part_is_named_in_every_pose_paint_by_numbers() {
        let poses = every_pose();
        let refs: Vec<(String, &dyn Fn(&mut VertexBuffers<GpuVertex, u32>, &PaintShop))> = poses.iter().map(|(n, f)| (n.clone(), f.as_ref() as &dyn Fn(&mut _, &_))).collect();
        let rolls: Vec<[f32; 3]> = PAPERS.iter().chain(PRINTS.iter()).copied().collect();
        numbers::check_with(crate::livery::Species::GiftBox, &refs, &rolls);
    }

    // roadmap: the contact sheet: a few boxes loud (top) and dressed (bottom:
    // red-and-gold candy-stripe paper with a gold print), to out/box_numbers.png.
    // cargo test --release mirror_box_numbers -- --ignored --nocapture
    #[test]
    #[ignore]
    fn mirror_box_numbers() {
        use crate::fabric::{Spec, Weave};
        use crate::livery::Finish;
        let loud = numbers::loud(crate::livery::Species::GiftBox);
        let mut dressed = PaintShop::stock();
        dressed.set(G::Paper, Finish::with(Cloth::from_spec(Spec::new(Weave::Stripes, &[[0.52, 0.06, 0.07], [0.58, 0.48, 0.16]])), None));
        dressed.set(G::Print, Finish::plain([0.58, 0.48, 0.16]));
        let poses: Vec<(String, Draw)> = every_pose().into_iter().enumerate().filter(|(i, _)| i % 3 == 0 || *i >= 15).map(|(_, p)| p).collect();
        let n = poses.len() as f32;
        let (w, h) = (1800usize, 360usize);
        let a = w as f32 / h as f32;
        let mut geo = VertexBuffers::new();
        for (row, shop) in [&loud, &dressed].into_iter().enumerate() {
            for (i, (_, draw)) in poses.iter().enumerate() {
                let start = geo.vertices.len();
                draw(&mut geo, shop);
                let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
                for v in &geo.vertices[start..] { for j in 0..2 { lo[j] = lo[j].min(v.pos[j]); hi[j] = hi[j].max(v.pos[j]); } }
                let cw = 2.0 * a / n;
                let k = (0.8 * cw / ((hi[0] - lo[0]) * 16.0 / 9.0).max(1e-4)).min(0.8 / (hi[1] - lo[1]).max(1e-4));
                let (cx, cy) = (-a + cw * (i as f32 + 0.5), 0.5 - row as f32);
                for v in &mut geo.vertices[start..] { v.pos = [(cx + (v.pos[0] - 0.5 * (lo[0] + hi[0])) * 16.0 / 9.0 * k) / a, cy + (v.pos[1] - 0.5 * (lo[1] + hi[1])) * k]; }
            }
        }
        std::fs::create_dir_all("out").unwrap();
        crate::mirror::save_png("out/box_numbers.png", &crate::mirror::raster(&geo, w, h, 2, crate::gpu::CLEAR_RGB), w, h).unwrap();
        eprintln!("out/box_numbers.png: {}", poses.iter().map(|p| p.0.as_str()).collect::<Vec<_>>().join(" "));
    }
}
