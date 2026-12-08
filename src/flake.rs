//! Cut-paper snowflakes, as a schoolroom makes them: a square of thin paper
//! folded in half, in thirds and in half again (now and then only half and
//! thirds), snipped with scissors, and opened out. Each one its own from its
//! seed, and each one only nearly symmetric, because this universe runs on
//! paper logic: the folds are never quite even, the scissors wander a little
//! further from true with every layer of the stack they cut through, and the
//! creases stay in the paper after it's opened.
//!
//! How well it's cut follows the elves' decorating skill (PULP's setting;
//! Dustan, 12-07, with a reference of three skilled flakes): an expert cuts
//! crystals (a hub, six thin arms, branches at an ice crystal's sixty
//! degrees), folds evenly, cuts true, and opens it flat; a poor hand cuts
//! the bold schoolroom bites, folds unevenly, lets the scissors wander,
//! leaves the creases standing so the panels don't lie flat, and now and
//! then never quite opens the last fold: half the flake still lifted,
//! leaning toward us and foreshortened, doubling the paper where it lies
//! over the other half (a single panel can't stay folded while its
//! neighbours open; the last fold can). At first a flake left fully
//! folded: half of a ring-cut flake is a crescent, and it read as a shard.
//!
//! The engine: `Flake::cut(seed, skill)` designs the cuts, opens the paper out, and
//! meshes it once (a unit flake, radius 1); `draw` lays it on screen at any
//! size, turned (`spin`) and tipped toward or away (`tumble`, about its
//! vertical axis), as translucent paper.

use crate::draw::{GpuVertex, VertexBuffers};
use crate::sim::{Rng, Vec2};
use std::f32::consts::TAU;

/// The decorating skill flakes are cut at when no one says (PULP's home: 0.25, a comically bad hand).
pub const HOME_SKILL: f32 = 0.25;
/// The paper's grid across the unit flake (cells per side): 128 gives cells of about a pixel and a half on a
/// flake a tenth of a 1080p screen across.
pub const GRID: usize = 128;
const EXTENT: f32 = 1.02; // the grid spans [-EXTENT, EXTENT] both ways
/// Thin white paper, under the paper cap.
const PAPER: [f32; 3] = [0.57, 0.59, 0.61];

/// One snip of the scissors, in the folded wedge (x along the first fold, the wedge opening counter-clockwise).
#[derive(Clone, Copy, Debug)]
enum Snip {
    Disc { c: Vec2, r: f32 },
    Poly { v: [Vec2; 4], n: usize }, // convex, counter-clockwise
    Slit { a: Vec2, b: Vec2, w: f32 },
}

impl Snip {
    // roadmap: how far inside the snip a point is (positive in, negative
    // out): a disc by its centre; a convex polygon by the nearest of its
    // edges' lines (each edge's outward normal from counter-clockwise order);
    // a slit (a scissor stroke) by the nearest point of its stroke. Each is
    // 1-Lipschitz, so the paper's own distance is too.
    fn inside(&self, p: Vec2) -> f32 {
        match *self {
            Snip::Disc { c, r } => r - p.sub(c).len(),
            Snip::Poly { v, n } => (0..n).fold(f32::MAX, |d, k| {
                let (a, b) = (v[k], v[(k + 1) % n]);
                let e = b.sub(a);
                let out = Vec2::new(e.y, -e.x).norm();
                d.min(-p.sub(a).dot(out))
            }),
            Snip::Slit { a, b, w } => {
                let ab = b.sub(a);
                let t = (p.sub(a).dot(ab) / ab.dot(ab).max(1e-9)).clamp(0.0, 1.0);
                w - p.sub(a.add(ab.scale(t))).len()
            }
        }
    }

    /// A convex polygon from points in either order.
    fn poly(pts: &[Vec2]) -> Snip {
        let n = pts.len().min(4);
        let mut v = [Vec2::new(0.0, 0.0); 4];
        v[..n].copy_from_slice(&pts[..n]);
        let area: f32 = (0..n).map(|k| { let (a, b) = (v[k], v[(k + 1) % n]); a.x * b.y - b.x * a.y }).sum();
        if area < 0.0 { v[..n].reverse(); }
        Snip::Poly { v, n }
    }
}

/// A cut-paper snowflake: its design, and its unit mesh.
pub struct Flake {
    pub layers: usize,       // 12 (half, thirds, half: six-pointed) or 6 (half and thirds: three-fold)
    theta: f32,              // the folded wedge's angle
    bounds: Vec<f32>,        // where each layer's sector begins once opened (layers + 1): the folds never quite even
    drift: Vec<Vec2>,        // per layer, how far the scissors had wandered by its depth in the stack
    grow: Vec<f32>,          // per layer, how much fuller a snip came out there
    rim: Vec<(Vec2, Vec2)>,  // the cut across the top of the folded wedge: half-planes (a point, the inward normal)
    keep: Vec<Snip>,         // a crystal's paper, kept (its arm, hub and branches); when there is any, the rim is unused
    snips: Vec<Snip>,
    pub crystal: bool,       // cut as a crystal (an expert's hand) rather than schoolroom bites
    rumple: f32,             // how much the creases still stand (0 ironed flat .. ~2 a kindergarten's)
    pub needle: bool,        // a crystal with only its two opposite arms (a needle, as in the right weather): the rest of its layers kept just the hub
    pub half: Option<f32>,   // the last fold not quite opened: how far (radians: PI flat .. 0 shut)
    /// The unit flake's mesh: per vertex (x, y, shade, edge, lifted): shade 1 is flat paper; edge 1 at a cut;
    /// lifted 1 on a half still lifted (a flake not quite opened).
    pub verts: Vec<[f32; 5]>,
    pub tris: Vec<u32>,
    /// How much of the unit disc is paper, once opened (pieces cut free fell out).
    pub paper: f32,
    /// In how many sixths of the way round some of it survives (a flake that fell to a shard has two or three).
    pub round: usize,
}

impl Flake {
    // roadmap: a flake from a seed. Design the folds and the scissors' habits,
    // then cut: a rim across the top, maybe the centre snipped off, notches
    // on the two folds (they open into holes mirrored across each fold),
    // holes in the wedge's middle, notches into the rim, and branch slits.
    // Open it out on the grid; anything cut free falls away. A flake that
    // fell to lace too thin (under a fifth paper) or was barely cut (over
    // half) is cut again, from the same seed's next roll.
    #[cfg(test)]
    pub fn new(seed: u64) -> Flake { Flake::cut(seed, HOME_SKILL) }
    pub fn cut(seed: u64, skill: f32) -> Flake { Flake::with_grid(seed, GRID, skill) }

    pub fn with_grid(seed: u64, grid: usize, skill: f32) -> Flake {
        let mut rng = Rng::new(seed ^ 0x5A0F_1A4E);
        loop {
            let mut f = Flake::design(&mut rng, skill.clamp(0.0, 1.0));
            let (vals, keep) = f.open(grid);
            let room = if f.crystal { 0.08..0.45 } else { 0.22..0.55 }; // (a crystal is mostly air)
            if room.contains(&f.paper) && f.round >= 5 { // (lace, not a doily or confetti; a flake, not a shard: else start over)
                f.mesh(grid, &vals, &keep);
                return f;
            }
        }
    }

    fn design(rng: &mut Rng, skill: f32) -> Flake {
        let crystal = rng.unit() < skill.powf(1.3); // an expert always, a poor hand now and then, the hopeless never
        let layers = if !crystal && rng.unit() < 0.05 { 6 } else { 12 }; // (a three-fold flake reads as a broken one: rare)
        let theta = TAU / layers as f32;
        let sloppy = (1.25 - 1.0 * skill) * if crystal { 0.4 } else { 1.0 }; // 1.0 at home (0.25), 1.25 hopeless: wobbly, but damage stays rare
        // (a crystal's thin arms lie along creases, each half on its own layer: let those halves drift apart and the
        // arm splits into slivers thinner than the neck and falls out, so whoever tries a crystal cuts it steadily)
        // the folds: each crease a little off its even place (up to about a degree and a half, a hopeless hand; a quarter of one, an expert)
        let mut bounds: Vec<f32> = (0..=layers).map(|i| i as f32 * theta).collect();
        for b in bounds.iter_mut().take(layers).skip(1) { *b += 0.02 * sloppy * rng.signed(); }
        // the stack: each layer's depth (an accordion fold's order is no simple count), the scissors drifting one way
        let mut depth: Vec<f32> = (0..layers).map(|i| i as f32 / (layers - 1) as f32).collect();
        for i in (1..layers).rev() { let j = rng.below(i as u32 + 1) as usize; depth.swap(i, j); }
        let way = Vec2::new(1.0, 0.0).rot(TAU * rng.unit());
        let drift = depth.iter().map(|d| way.scale(0.0056 * sloppy * d).add(Vec2::new(0.0012 * sloppy * rng.signed(), 0.0012 * sloppy * rng.signed()))).collect();
        let grow = depth.iter().map(|d| sloppy * (0.004 * d - 0.002)).collect();
        let rumple = 1.15 - 0.9 * skill; // creases a hint at home, plain but not loud when hopeless
        // the last fold not quite opened: a hopeless hand about one flake in sixteen (opened anywhere from 120 to
        // 180 degrees), a poor one more rarely and less shut, an expert never
        let half = (layers == 12 && rng.unit() < 0.06 * (1.0 - skill) * (1.0 - skill))
            .then(|| std::f32::consts::PI - (1.0 - skill) * rng.unit() * (std::f32::consts::PI / 3.0));
        if crystal {
            let (keep, snips) = Self::crystal(rng, theta);
            let needle = rng.unit() < 0.07; // (about one crystal in fourteen)
            return Flake { needle, layers, theta, bounds, drift, grow, rim: vec![], keep, snips, crystal, rumple, half, verts: vec![], tris: vec![], paper: 0.0, round: 0 };
        }
        let along = |r: f32, a: f32| Vec2::new(r * a.cos(), r * a.sin());
        // the rim: one or two straight cuts across the top (convex, so half-planes do), its points on the folds
        let (r0, r1) = match rng.below(4) {
            0 => (0.96 + 0.04 * rng.unit(), 0.55 + 0.25 * rng.unit()), // points out along the first fold
            1 => { let r = 0.82 + 0.13 * rng.unit(); (r, r) }           // flat across
            2 => (0.6 + 0.2 * rng.unit(), 0.96 + 0.04 * rng.unit()),   // points out along the other fold
            _ => (0.9 + 0.1 * rng.unit(), 0.85 + 0.1 * rng.unit()),
        };
        let (a, b) = (along(r0, 0.0), along(r1, theta));
        let mut profile = vec![a];
        let m = along(0.5 * (r0 + r1) * (1.0 + 0.12 * rng.unit()), 0.5 * theta);
        let bulge = b.sub(a).x * m.sub(a).y - b.sub(a).y * m.sub(a).x;
        if rng.unit() < 0.5 && bulge < 0.0 { profile.push(m); } // (a facet out, never in: in would be concave)
        profile.push(b);
        let rim = profile.windows(2).map(|w| {
            let e = w[1].sub(w[0]);
            let mut n = Vec2::new(-e.y, e.x).norm();
            if n.dot(w[0]) > 0.0 { n = n.scale(-1.0); } // toward the centre
            (w[0], n)
        }).collect();
        // the snips
        let mut snips = vec![];
        let edge1 = along(1.0, theta);
        if rng.unit() < 0.55 { snips.push(Snip::Disc { c: Vec2::new(0.0, 0.0), r: 0.05 + 0.11 * rng.unit() }); }
        // bites from the two folds, the schoolroom's big cuts: along each fold a few, staggered against the other
        // fold's, deep into the wedge (they open into diamonds and rounds across each crease, and leave thin arms)
        let bites = 2 + rng.below(3);
        for k in 0..bites {
            let t = 0.2 + 0.7 * (k as f32 + 0.25 + 0.5 * rng.unit()) / bites as f32;
            snips.push(Self::bite(rng, t, theta, false));
        }
        for k in 0..rng.below(4) {
            let t = 0.2 + 0.7 * (k as f32 + 0.6 + 0.3 * rng.unit()) / 3.0;
            snips.push(Self::bite(rng, t.min(0.92), theta, true));
        }
        for _ in 0..rng.below(2) { // small notches on the first fold
            let t = 0.18 + 0.67 * rng.unit();
            snips.push(Self::notch(rng, Vec2::new(t, 0.0), Vec2::new(1.0, 0.0)));
        }
        for _ in 0..rng.below(4) { // holes in the middle of the wedge
            let t = 0.25 + 0.55 * rng.unit();
            let c = along(t, theta * (0.3 + 0.4 * rng.unit()));
            let room = (t * (0.3 * theta).sin()).min(0.06);
            snips.push(if rng.unit() < 0.5 {
                Snip::Disc { c, r: room * (0.4 + 0.5 * rng.unit()) }
            } else {
                let d = c.norm().scale(0.04 + 0.08 * rng.unit());
                Snip::Slit { a: c.sub(d), b: c.add(d), w: room * (0.25 + 0.3 * rng.unit()) }
            });
        }
        for _ in 0..rng.below(3) { // notches into the rim
            let a = theta * (0.15 + 0.7 * rng.unit());
            let (out, w) = (along(1.15, a), 0.04 + 0.08 * rng.unit());
            let side = Vec2::new(-a.sin(), a.cos()).scale(w);
            snips.push(Snip::poly(&[out.sub(side), out.add(side), along(0.55 + 0.3 * rng.unit(), a)]));
        }
        for _ in 0..rng.below(3) { // branch slits, in from a fold toward the rim
            let (on, dir) = if rng.unit() < 0.5 { (Vec2::new(0.25 + 0.5 * rng.unit(), 0.0), along(1.0, 0.5 + 0.4 * rng.unit()))
                            } else { (edge1.scale(0.25 + 0.5 * rng.unit()), along(1.0, theta - 0.5 - 0.4 * rng.unit())) };
            snips.push(Snip::Slit { a: on, b: on.add(dir.scale(0.1 + 0.15 * rng.unit())), w: 0.008 + 0.012 * rng.unit() });
        }
        Flake { layers, theta, bounds, drift, grow, rim, keep: vec![], snips, crystal, needle: false, rumple, half, verts: vec![], tris: vec![], paper: 0.0, round: 0 }
    }

    // roadmap: a crystal, as a skilled hand cuts one (the reference: thin arms
    // and fern branches): the paper KEPT, not the paper cut. In the wedge, an
    // arm along the first fold (so each opens whole, mirrored down its
    // middle) out nearly to the edge, sometimes a diamond at its tip; a hub
    // round the middle joining the six; two to four branches off the arm at
    // sixty degrees toward the other fold (never reaching it: a branch from t
    // out reaches that fold after t), now and then a small plate on the arm.
    // Then a few fine snips: maybe a hole in the hub, notches along the arm.
    fn crystal(rng: &mut Rng, theta: f32) -> (Vec<Snip>, Vec<Snip>) {
        let along = |r: f32, a: f32| Vec2::new(r * a.cos(), r * a.sin());
        let arm_w = 0.035 + 0.03 * rng.unit();
        let reach = 0.88 + 0.08 * rng.unit();
        let mut keep = vec![
            Snip::Slit { a: Vec2::new(0.0, 0.0), b: Vec2::new(reach, 0.0), w: arm_w },
            Snip::Disc { c: Vec2::new(0.0, 0.0), r: 0.12 + 0.16 * rng.unit() },
        ];
        if rng.unit() < 0.5 {
            let (l, w) = (0.05 + 0.04 * rng.unit(), 0.035 + 0.03 * rng.unit());
            keep.push(Snip::poly(&[Vec2::new(reach - l, 0.0), Vec2::new(reach, w), Vec2::new(reach + l, 0.0), Vec2::new(reach, -w)]));
        }
        let n = 2 + rng.below(3);
        for k in 0..n {
            let t = 0.3 + 0.55 * (k as f32 + 0.3 + 0.4 * rng.unit()) / n as f32;
            let len = (0.1 + 0.22 * rng.unit()).min(0.85 * t) * (1.0 - 0.4 * t); // (shorter toward the tip, like a fern)
            let from = Vec2::new(t, 0.0);
            keep.push(Snip::Slit { a: from, b: from.add(along(len, std::f32::consts::FRAC_PI_3)), w: 0.6 * arm_w * (0.7 + 0.4 * rng.unit()) });
        }
        if rng.unit() < 0.4 {
            let t = 0.3 + 0.4 * rng.unit();
            keep.push(Snip::Disc { c: Vec2::new(t, 0.0), r: 0.05 + 0.05 * rng.unit() });
        }
        let mut snips = vec![];
        if rng.unit() < 0.5 { snips.push(Snip::Disc { c: Vec2::new(0.0, 0.0), r: 0.03 + 0.05 * rng.unit() }); }
        for _ in 0..rng.below(3) {
            let t = 0.2 + 0.6 * rng.unit();
            if arm_w < 0.05 { continue; } // (a thin arm with a hole in it hangs by threads, and falls off)
            snips.push(Snip::Disc { c: Vec2::new(t, 0.0), r: 0.3 * arm_w }); // (a hole in the arm, not through it: the paper either side, 0.35 of the arm's half, stays thicker than the neck, or the arm falls off)
        }
        let _ = theta;
        (keep, snips)
    }

    // roadmap: a bite out of a fold, `t` out from the centre: a triangle (its
    // base along the fold, its point reaching most of the way across the
    // wedge, leaning in or out) or a half round, as deep as the wedge is
    // wide there. On the other fold (`far`), the same, mirrored onto it.
    fn bite(rng: &mut Rng, t: f32, theta: f32, far: bool) -> Snip {
        let width = t * theta.sin(); // the wedge's width that far out
        let (half, deep) = ((0.25 + 0.45 * rng.unit()) * width.max(0.05), (0.45 + 0.45 * rng.unit()) * width);
        let lean = (rng.unit() - 0.5) * half;
        // laid out on the first fold (x along it, y into the wedge), then swung onto the other fold if `far`
        let place = |p: Vec2| if far { let q = Vec2::new(p.x, -p.y); q.rot(theta) } else { p };
        if rng.unit() < 0.7 {
            Snip::poly(&[place(Vec2::new(t - half, -0.02)), place(Vec2::new(t + half, -0.02)), place(Vec2::new(t + lean, deep))])
        } else {
            Snip::Disc { c: place(Vec2::new(t, 0.0)), r: deep.min(half * 1.4) }
        }
    }

    // roadmap: a notch cut into a fold at `at` (the fold running along `dir`):
    // a disc, a diamond, or a vee, each centred on the fold, so it opens into
    // one hole mirrored across the crease.
    fn notch(rng: &mut Rng, at: Vec2, dir: Vec2) -> Snip {
        let (u, v) = (dir.norm(), dir.norm().perp());
        let (l, w) = (0.03 + 0.06 * rng.unit(), 0.02 + 0.04 * rng.unit());
        match rng.below(3) {
            0 => Snip::Disc { c: at, r: 0.025 + 0.045 * rng.unit() },
            1 => Snip::poly(&[at.sub(u.scale(l)), at.sub(v.scale(w)), at.add(u.scale(l)), at.add(v.scale(w))]),
            _ => Snip::poly(&[at.sub(u.scale(l)).sub(v.scale(0.02)), at.add(u.scale(l)).sub(v.scale(0.02)), at.add(v.scale(w * 2.0))]),
        }
    }

    // roadmap: fold a point of the opened flake back into the wedge: its
    // angle tells which layer's sector it lies in (between that layer's
    // uneven creases); within the sector it's spread evenly across the wedge,
    // mirrored on every other layer (a fold turns the paper over).
    fn fold(&self, p: Vec2) -> (usize, Vec2) {
        let r = p.len();
        let a = p.y.atan2(p.x).rem_euclid(TAU);
        let i = (0..self.layers).find(|i| a < self.bounds[i + 1]).unwrap_or(self.layers - 1);
        let mut u = (a - self.bounds[i]) / (self.bounds[i + 1] - self.bounds[i]) * self.theta;
        if i % 2 == 1 { u = self.theta - u; }
        (i, Vec2::new(r * u.cos(), r * u.sin()))
    }

    /// How far inside the paper (positive) or out of it (negative): the rim (or a crystal's kept paper), less
    /// every snip as this layer took it (drifted, a touch fuller or thinner). A flake left folded in half has
    /// nothing on its folded-under half.
    fn inside(&self, p: Vec2) -> f32 {
        let (i, q) = self.fold(p);
        let mut d = if self.keep.is_empty() { self.rim.iter().fold(f32::MAX, |d, (a, n)| d.min(q.sub(*a).dot(*n))) }
                    else {
                        let arms = !self.needle || [0, self.layers / 2 - 1, self.layers / 2, self.layers - 1].contains(&i); // (a needle's arms lie on the creases at 0 and 180 degrees)
                        let kept = self.keep.iter().enumerate().filter(|(k, _)| arms || *k == 1).map(|(_, s)| s); // (keep[1] is the hub)
                        kept.fold(f32::MIN, |d, s| d.max(s.inside(q.sub(self.drift[i])) + self.grow[i]))
                    };
        for s in &self.snips { d = d.min(-(s.inside(q.sub(self.drift[i])) + self.grow[i])); }
        d
    }

    // roadmap: open the paper out on the grid's corners: each corner's
    // distance inside; then the pieces, by flood (four ways) through paper
    // at least NECK thick: every piece but the biggest was cut free and fell
    // out of the stack (a piece hanging on by a thread tore off: at first
    // they hung there by dotted slivers). Kept: the biggest piece, and the
    // thin paper along its edges (any paper corner touching it). Returns the
    // values and which corners are kept; sets how much of the disc is paper,
    // and in how many sixths of the way round any survives.
    fn open(&mut self, grid: usize) -> (Vec<f32>, Vec<bool>) {
        let n = grid + 1;
        let step = 2.0 * EXTENT / grid as f32;
        let at = |i: usize, j: usize| Vec2::new(-EXTENT + i as f32 * step, -EXTENT + j as f32 * step);
        let vals: Vec<f32> = (0..n * n).map(|k| self.inside(at(k % n, k / n))).collect();
        let mut piece = vec![usize::MAX; n * n];
        let (mut best, mut best_size, mut count) = (usize::MAX, 0, 0);
        const NECK: f32 = 0.008;
        for start in 0..n * n {
            if vals[start] <= NECK || piece[start] != usize::MAX { continue; }
            let (mut stack, mut size) = (vec![start], 0);
            piece[start] = count;
            while let Some(k) = stack.pop() {
                size += 1;
                let (i, j) = (k % n, k / n);
                let mut go = |m: usize| if vals[m] > NECK && piece[m] == usize::MAX { piece[m] = count; stack.push(m); };
                if i > 0 { go(k - 1); }
                if i + 1 < n { go(k + 1); }
                if j > 0 { go(k - n); }
                if j + 1 < n { go(k + n); }
            }
            if size > best_size { (best, best_size) = (count, size); }
            count += 1;
        }
        let core = |k: usize| piece[k] == best;
        let keep: Vec<bool> = (0..n * n).map(|k| {
            let (i, j) = (k % n, k / n);
            vals[k] > 0.0 && (core(k) || (i > 0 && core(k - 1)) || (i + 1 < n && core(k + 1)) || (j > 0 && core(k - n)) || (j + 1 < n && core(k + n)))
        }).collect();
        let disc = (0..n * n).filter(|k| at(k % n, k / n).len() <= 1.0).count();
        let kept = keep.iter().filter(|k| **k).count();
        self.paper = kept as f32 / disc.max(1) as f32;
        let mut sixths = [0usize; 6];
        for k in (0..n * n).filter(|k| keep[*k]) {
            let p = at(k % n, k / n);
            sixths[((p.y.atan2(p.x).rem_euclid(TAU) / TAU * 6.0) as usize).min(5)] += 1;
        }
        self.round = sixths.iter().filter(|c| **c * 100 > kept).count(); // (a sixth counts with over 1% of it)
        (vals, keep)
    }

    // roadmap: the paper's shade at a point, from the folds left in it: each
    // layer's panel lies a little lit or a little shadowed, turn and turn
    // about, the change sharp at its crease; and each crease a faint line,
    // a mountain fold lighter, a valley darker, turn and turn about.
    fn shade(&self, p: Vec2) -> f32 {
        let r = p.len();
        let a = p.y.atan2(p.x).rem_euclid(TAU);
        let i = (0..self.layers).find(|i| a < self.bounds[i + 1]).unwrap_or(self.layers - 1);
        let (lo, hi) = (r * (a - self.bounds[i]), r * (self.bounds[i + 1] - a));
        let (near, k) = if lo < hi { (lo, i) } else { (hi, (i + 1) % self.layers) }; // the nearer crease, and its number
        let tone = if i % 2 == 0 { 1.0 } else { -1.0 };
        let across = 0.5 + 0.5 * smoothstep(0.0, 0.006, near); // half way at the crease itself
        let crease = if k % 2 == 0 { 0.07 } else { -0.06 } * (-(near / 0.005) * (near / 0.005)).exp();
        1.0 + self.rumple * (0.03 * tone * across + 0.8 * crease) // (as much as the creases still stand)
    }

    /// Whether a point is on the half still lifted (a flake not quite opened: the layers past the middle crease).
    fn doubled(&self, p: Vec2) -> f32 {
        if self.half.is_none() { return 0.0; }
        let a = p.y.atan2(p.x).rem_euclid(TAU);
        if a >= self.bounds[self.layers / 2] { 1.0 } else { 0.0 }
    }

    // roadmap: the mesh, by quadtree over the grid's cells: a block whose
    // corners are all kept paper, and that no crease crosses, is one quad; a
    // block with none is nothing; anything else splits, down to single cells,
    // which are cut by marching squares (each edge crossed where the
    // distance falls to nothing, by interpolation), so the cuts come out
    // smooth and only the lace's edges and creases cost triangles. A corner
    // dropped with a fallen piece counts as outside. Each vertex carries its
    // shade and how near a cut it is.
    fn mesh(&mut self, grid: usize, vals: &[f32], keep: &[bool]) {
        let n = grid + 1;
        let step = 2.0 * EXTENT / grid as f32;
        let at = |i: usize, j: usize| Vec2::new(-EXTENT + i as f32 * step, -EXTENT + j as f32 * step);
        let v = |i: usize, j: usize| { let k = j * n + i; if keep[k] { vals[k].max(1e-6) } else { -vals[k].abs().max(1e-6) } };
        // corners kept, summed, so a block's count is four lookups
        let mut sum = vec![0u32; (n + 1) * (n + 1)];
        for j in 0..n { for i in 0..n {
            sum[(j + 1) * (n + 1) + i + 1] = keep[j * n + i] as u32 + sum[j * (n + 1) + i + 1] + sum[(j + 1) * (n + 1) + i] - sum[j * (n + 1) + i];
        } }
        let kept = |i0: usize, j0: usize, s: usize| {
            let (i1, j1) = (i0 + s + 1, j0 + s + 1);
            sum[j1 * (n + 1) + i1] + sum[j0 * (n + 1) + i0] - sum[j0 * (n + 1) + i1] - sum[j1 * (n + 1) + i0]
        };
        let creased = |i0: usize, j0: usize, s: usize| -> bool {
            let c = [at(i0, j0), at(i0 + s, j0), at(i0 + s, j0 + s), at(i0, j0 + s)];
            let (lo, hi) = (c[0], c[2]);
            if lo.x <= 0.0 && hi.x >= 0.0 && lo.y <= 0.0 && hi.y >= 0.0 { return true; }
            let angles: Vec<f32> = c.iter().map(|p| p.y.atan2(p.x)).collect();
            self.bounds[..self.layers].iter().any(|b| {
                let d = |a: f32| (a - b + TAU * 1.5).rem_euclid(TAU) - TAU * 0.5; // each corner's angle from the crease
                let (mn, mx) = angles.iter().fold((f32::MAX, f32::MIN), |(mn, mx), a| (mn.min(d(*a)), mx.max(d(*a))));
                mn <= 0.0 && mx >= 0.0 && mx - mn < TAU * 0.5
            })
        };
        let mut out = Mesher { verts: vec![], tris: vec![] };
        let mut todo = vec![(0usize, 0usize, grid)];
        while let Some((i0, j0, s)) = todo.pop() {
            let k = kept(i0, j0, s);
            if k == 0 { continue; }
            if k as usize == (s + 1) * (s + 1) && (s == 1 || !creased(i0, j0, s)) {
                // (a cut's brighter edge belongs to the fine cells along it, never smeared across a big block)
                let quad = [(i0, j0), (i0 + s, j0), (i0 + s, j0 + s), (i0, j0 + s)].map(|(i, j)| { let p = at(i, j); (p, self.shade(p), if s == 1 { edge(v(i, j)) } else { 0.0 }, self.doubled(p)) });
                out.fan(&quad);
                continue;
            }
            if s > 1 {
                let h = s / 2;
                todo.extend([(i0, j0, h), (i0 + h, j0, h), (i0, j0 + h, h), (i0 + h, j0 + h, h)]);
                continue;
            }
            // one cell, by marching squares
            let corners = [(i0, j0), (i0 + 1, j0), (i0 + 1, j0 + 1), (i0, j0 + 1)];
            let mut poly = vec![];
            for c in 0..4 {
                let (a, b) = (corners[c], corners[(c + 1) % 4]);
                let (va, vb) = (v(a.0, a.1), v(b.0, b.1));
                if va > 0.0 { let p = at(a.0, a.1); poly.push((p, self.shade(p), edge(va), self.doubled(p))); }
                if (va > 0.0) != (vb > 0.0) {
                    let t = va / (va - vb);
                    let p = at(a.0, a.1).add(at(b.0, b.1).sub(at(a.0, a.1)).scale(t));
                    poly.push((p, self.shade(p), 1.0, self.doubled(p)));
                }
            }
            if poly.len() >= 3 { out.fan(&poly); }
        }
        // the half still lifted, opened to `open` (PI flat): its distance from the fold (the first crease's line)
        // seen foreshortened by -cos(open), so at 90 degrees it stands edge-on and below that it leans back over
        // the other half (where translucent paper doubles of itself)
        if let Some(open) = self.half {
            let k = -open.cos();
            for v in out.verts.iter_mut().filter(|v| v[4] > 0.5) { v[1] *= k; v[2] *= 0.93; }
        }
        self.verts = out.verts;
        self.tris = out.tris;
    }

    // roadmap: lay the flake on screen: centred at `c` (world units), `radius`
    // across, turned `spin` and tipped `tumble` about its vertical axis (its
    // width narrows by the tip's cosine, and its back, turned to us, is a
    // shade duller); translucent paper, a little more opaque at its cut
    // edges (paper catches the light there), faded by `alpha`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, c: Vec2, radius: f32, spin: f32, tumble: f32, alpha: f32) {
        let (cs, sn) = (spin.cos(), spin.sin());
        let tip = tumble.cos();
        let face = if tip >= 0.0 { 1.0 } else { 0.9 };
        let base = geo.vertices.len() as u32;
        for [x, y, shade, edge, two] in &self.verts {
            let (rx, ry) = (x * cs - y * sn, x * sn + y * cs);
            let p = Vec2::new(c.x + rx * tip * radius, c.y + ry * radius);
            let _ = two; // (the lifted half's shade is baked in; where it lies over the other, the paper doubles by itself)
            let s = shade * face * (0.94 + 0.06 * tip.abs());
            let col = [(PAPER[0] * s).min(0.61), (PAPER[1] * s).min(0.61), (PAPER[2] * s).min(0.61), alpha * (0.42 + 0.3 * edge)];
            // cut from iridescent cellophane (Dustan, 12-07): the film's sheet rides the paper's own coords, slid as
            // the flake turns and tips, so its colours shift as it twirls (draw::fx_irid, draw::film)
            let ink = [(PAPER[0] * s * 1.15).min(0.66), (PAPER[1] * s * 1.15).min(0.66), (PAPER[2] * s * 1.15).min(0.66), alpha * 0.55];
            let uv = [x * IRID_CELLS + 30.0 * tumble.sin(), y * IRID_CELLS + 20.0 * spin.sin()];
            geo.vertices.push(GpuVertex::patterned([p.x / aspect, p.y], col, ink, uv, IRID));
        }
        geo.indices.extend(self.tris.iter().map(|t| base + t));
    }
}

// ---- the sky's snow, looking up (Dustan, 12-07) ----

const IRID_CELLS: f32 = 8.0; // the film's sheet: effect cells across a flake's radius
const IRID: u32 = crate::draw::pattern::FX_IRID | (255 << 8); // (pattern::code(FX_IRID, 1, 0))
const ROLL: f32 = 30.0;            // the sky's weather is rolled again this often (seconds) while looking up
const LOOK: (f32, f32) = (0.6, 0.4); // looking up from this much tilt, and back down below this (no flicker between)

/// What the sky is doing while we look up at it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mood {
    Snow,       // not looking up: the yard's own snow
    Lull,       // stars only
    Paper,      // the tiny snow gone, and big paper flakes on the wind
    Tiny(f32),  // the tiny snow back, this share of it
}

// roadmap: the sky's weather. Looking up (the scene's tilt past LOOK.0; back
// down below LOOK.1), the first roll is a lull or paper (the snow eases as we
// look up at the stars); after that, every ROLL seconds, a lull (3 in 10),
// paper (4 in 10) or a share of the tiny snow (3 in 10, a share between 0.15
// and 0.6). Looking down, the yard's own snow.
pub struct SkyWeather { pub mood: Mood, next: f32, looking: bool, rng: Rng }

impl SkyWeather {
    pub fn new(seed: u64) -> SkyWeather { SkyWeather { mood: Mood::Snow, next: 0.0, looking: false, rng: Rng::new(seed ^ 0x5C1_E5) } }

    pub fn update(&mut self, now: f32, tilt: f32) {
        self.looking = if self.looking { tilt > LOOK.1 } else { tilt > LOOK.0 };
        if !self.looking { self.mood = Mood::Snow; return; }
        let r = &mut self.rng;
        if self.mood == Mood::Snow {
            self.mood = if r.unit() < 0.5 { Mood::Lull } else { Mood::Paper };
            self.next = now + ROLL;
        } else if now >= self.next {
            self.next = now + ROLL;
            self.mood = match r.below(10) { 0..=2 => Mood::Lull, 3..=6 => Mood::Paper, _ => Mood::Tiny(0.15 + 0.45 * r.unit()) };
        }
    }

    /// The share of the tiny snow to keep falling.
    pub fn tiny(&self) -> f32 { match self.mood { Mood::Snow => 1.0, Mood::Tiny(s) => s, _ => 0.0 } }
    /// Whether paper flakes are coming.
    pub fn paper(&self) -> bool { self.mood == Mood::Paper }
}

const PAPER_R: (f32, f32) = (0.071, 0.143); // a paper flake's radius, smaller (farther) .. bigger (nearer): a fourteenth to a seventh of the screen across
const PAPER_FALL: (f32, f32) = (0.045, 0.075); // its fall (screen heights are 2 units), farther .. nearer: slower than the tiny snow's

/// A paper flake on the wind.
pub struct Falling { flake: Flake, pub at: Vec2, pub z: f32, spin: f32, spin_v: f32, tumble: f32, tumble_v: f32, phase: f32 }

impl Falling {
    pub fn radius(&self) -> f32 { PAPER_R.0 + (PAPER_R.1 - PAPER_R.0) * self.z }
}

// roadmap: the paper fall. While the sky wants paper: a target of two to
// five on screen (rolled again every 20 to 40 seconds), and while fewer are
// up, a new one every 2 to 6 seconds, freshly cut from its own seed, just
// above the top, anywhere across. The cutting (about 7 ms here, several
// times that on a Pi) is done by a scissors thread a flake or two ahead, so
// a frame never waits on it: a send takes the next cut flake if one's ready,
// and tries again next frame if not. When the sky stops wanting paper, none are
// sent; those up stay until they glide off the bottom (or off a side).
// Each falls slowly and is tossed by currents no one can see: a sway and a
// wander of its own, the breeze, and now and then an eddy (a slow swell,
// strongest a few times a minute) that swirls it round and may lift it
// back up. It spins, faster in an eddy, and tips about its vertical axis
// (the twirl). Nearer (bigger) ones move a little faster across the view.
pub struct PaperFall {
    pub falling: Vec<Falling>,
    rng: Rng,
    cuts: u64, // flakes sent so far
    want: usize,
    next_want: f32,
    next_send: f32,
    scissors: Option<std::sync::mpsc::Receiver<Flake>>, // flakes cut ahead (started the first time paper is wanted)
    seed: u64,
    skill: std::sync::Arc<std::sync::atomic::AtomicU32>, // the elves' decorating skill (f32 bits), read by the scissors at each cut
}

impl PaperFall {
    pub fn new(seed: u64) -> PaperFall {
        let skill = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(HOME_SKILL.to_bits()));
        PaperFall { falling: vec![], rng: Rng::new(seed ^ 0xF1A_4E5), cuts: 0, want: 0, next_want: 0.0, next_send: 0.0, scissors: None, seed, skill }
    }

    /// The elves' decorating skill (PULP's): flakes cut from now on are cut that well (the two already cut ahead as they were).
    pub fn set_skill(&self, skill: f32) { self.skill.store(skill.clamp(0.0, 1.0).to_bits(), std::sync::atomic::Ordering::Relaxed); }

    // roadmap: the scissors: a thread cutting flakes from this fall's own run
    // of seeds, two ahead (it waits while two lie cut); it ends when the fall
    // is dropped (its next hand-over finds no one there).
    fn scissors(&mut self) -> &std::sync::mpsc::Receiver<Flake> {
        let (seed, skill) = (self.seed, self.skill.clone());
        self.scissors.get_or_insert_with(|| {
            let (tx, rx) = std::sync::mpsc::sync_channel(2);
            std::thread::Builder::new().name("tinsel scissors".into()).spawn(move || {
                for k in 1.. {
                    let s = f32::from_bits(skill.load(std::sync::atomic::Ordering::Relaxed));
                    if tx.send(Flake::cut(seed.wrapping_mul(1009).wrapping_add(k), s)).is_err() { break; }
                }
            }).expect("a thread for the scissors");
            rx
        })
    }

    /// A fresh flake just above the top, anywhere across (if one's cut and ready: false if not).
    fn send(&mut self, aspect: f32) -> bool {
        let Ok(flake) = self.scissors().try_recv() else { return false };
        let r = &mut self.rng;
        self.cuts += 1;
        let z = r.unit();
        let rad = PAPER_R.0 + (PAPER_R.1 - PAPER_R.0) * z;
        let spin_v = (0.15 + 0.35 * r.unit()) * if r.unit() < 0.5 { 1.0 } else { -1.0 };
        let f = Falling { flake, at: Vec2::new(r.signed() * aspect, 1.0 + rad + 0.02), z, spin: TAU * r.unit(), spin_v,
            tumble: TAU * r.unit(), tumble_v: 0.3 + 0.5 * r.unit(), phase: TAU * r.unit() };
        self.falling.push(f);
        true
    }

    pub fn update(&mut self, now: f32, dt: f32, aspect: f32, wind: f32, on: bool) {
        if on {
            if now >= self.next_want { self.want = 2 + self.rng.below(4) as usize; self.next_want = now + 20.0 + 20.0 * self.rng.unit(); }
            if self.falling.len() < self.want && now >= self.next_send && self.send(aspect) { self.next_send = now + 2.0 + 4.0 * self.rng.unit(); }
        }
        for f in &mut self.falling {
            let (t, ph) = (now, f.phase);
            let eddy = (0.5 + 0.5 * (0.13 * t + 3.1 * ph).sin()).powi(4); // mostly calm, a few strong spells a minute
            let swirl = ph + 0.31 * t + 0.9 * (0.17 * t + 2.0 * ph).sin();
            let fall = PAPER_FALL.0 + (PAPER_FALL.1 - PAPER_FALL.0) * f.z;
            let vx = 0.3 * wind + 0.06 * (0.41 * t + ph).sin() + 0.14 * eddy * (3.0 * swirl).cos();
            let vy = -fall + 0.03 * (0.53 * t + 1.7 * ph).sin() + eddy * (0.14 * (3.0 * swirl).sin() + 0.07);
            let near = 0.6 + 0.4 * f.z;
            f.at = f.at.add(Vec2::new(vx, vy).scale(near * dt));
            f.spin += (f.spin_v * (1.0 + 2.5 * eddy)) * dt;
            f.tumble += f.tumble_v * (0.6 + 1.2 * eddy) * dt;
        }
        self.falling.retain(|f| { let r = f.radius(); f.at.y > -1.0 - r && f.at.x.abs() < aspect + 2.0 * r });
    }

    /// The paper flakes, smaller (farther) first, so a nearer one always lies over a farther.
    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32) {
        let mut order: Vec<&Falling> = self.falling.iter().collect();
        order.sort_by(|p, q| p.z.total_cmp(&q.z));
        for f in order { f.flake.draw(geo, aspect, f.at, f.radius(), f.spin, f.tumble, 1.0); }
    }
}

/// How near a cut a corner is (1 at the cut, fading within a hundredth of the flake's radius).
fn edge(d: f32) -> f32 { (-(d / 0.012) * (d / 0.012)).exp() }

fn smoothstep(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

/// Triangles as they're made: each polygon a fan from its first point.
struct Mesher { verts: Vec<[f32; 5]>, tris: Vec<u32> }

impl Mesher {
    fn fan(&mut self, poly: &[(Vec2, f32, f32, f32)]) {
        let b = self.verts.len() as u32;
        for (p, s, e, d) in poly { self.verts.push([p.x, p.y, *s, *e, *d]); }
        for k in 1..poly.len() as u32 - 1 { self.tris.extend_from_slice(&[b, b + k, b + k + 1]); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mask(f: &Flake, n: usize) -> Vec<bool> {
        (0..n * n).map(|k| { let p = Vec2::new((k % n) as f32 / n as f32 * 2.0 - 1.0, (k / n) as f32 / n as f32 * 2.0 - 1.0); p.len() < 0.98 && f.inside(p) > 0.0 }).collect()
    }

    // roadmap: no two seeds cut alike: over twenty flakes, every pair's paper
    // differs in at least 3% of the disc.
    #[test]
    fn every_flake_is_its_own() {
        let masks: Vec<Vec<bool>> = (0..20).map(|s| mask(&Flake::new(s), 96)).collect();
        for a in 0..masks.len() { for b in a + 1..masks.len() {
            let diff = masks[a].iter().zip(&masks[b]).filter(|(x, y)| x != y).count() as f32 / masks[a].len() as f32;
            assert!(diff > 0.03, "flakes {a} and {b} are near twins ({:.1}%)", 100.0 * diff);
        } }
    }

    // roadmap: nearly symmetric, never perfectly: the paper at a point and at
    // the same point a whole fold-pair round (60 degrees, or 120 for a
    // three-fold flake) agree almost everywhere (over 95% on the whole at
    // home skill, and over 90% for any one: a home hand wanders), but not everywhere (the uneven folds and the
    // scissors' drift).
    #[test]
    fn a_flake_is_nearly_but_not_quite_symmetric() {
        let mut mean = 0.0;
        for s in 0..12 {
            let f = Flake::new(s);
            let turn = 2.0 * f.theta;
            let (mut same, mut all) = (0, 0);
            for j in 0..80 { for i in 0..80 {
                let p = Vec2::new(i as f32 / 40.0 - 1.0, j as f32 / 40.0 - 1.0);
                if p.len() > 0.97 { continue; }
                all += 1;
                if (f.inside(p) > 0.0) == (f.inside(p.rot(turn)) > 0.0) { same += 1; }
            } }
            let agree = same as f32 / all as f32;
            assert!(agree > 0.90 && agree < 0.9999, "flake {s}: {:.2}% alike a turn on", 100.0 * agree);
            mean += agree / 12.0;
        }
        assert!(mean > 0.95, "on the whole {:.2}% alike", 100.0 * mean);
    }

    // roadmap: what a flake costs and holds: lace, not a doily and not
    // confetti (between a fifth and a half of the disc is paper),
    // and a mesh under 12 000 triangles at the engine's grid.
    #[test]
    fn a_flake_is_lace_at_a_fair_price() {
        for s in 0..12 {
            let f = Flake::new(s);
            assert!((0.22..0.55).contains(&f.paper) || f.crystal, "flake {s}: {:.0}% paper", 100.0 * f.paper);
            assert!(f.tris.len() / 3 < 12_000, "flake {s}: {} triangles", f.tris.len() / 3);
        }
    }

    // roadmap: the sky's weather: looking down, the yard's own snow; looking
    // up, a lull or paper first; then a fresh roll every 30 seconds, and over
    // a long look all three moods come; a tilt wavering between the two
    // marks doesn't flicker it back to the yard's snow.
    #[test]
    fn the_sky_rolls_its_weather_while_looking_up() {
        let mut w = SkyWeather::new(3);
        w.update(0.0, 0.2);
        assert_eq!((w.mood, w.tiny(), w.paper()), (Mood::Snow, 1.0, false));
        w.update(1.0, 0.9);
        assert!(matches!(w.mood, Mood::Lull | Mood::Paper), "looking up starts calm: {:?}", w.mood);
        assert_eq!(w.tiny(), 0.0);
        w.update(5.0, 0.5);
        assert_ne!(w.mood, Mood::Snow, "a tilt between the marks still looks up");
        let (mut lull, mut paper, mut tiny) = (0, 0, 0);
        for k in 1..300 {
            w.update(1.0 + 30.0 * k as f32 + 0.5, 1.0);
            match w.mood { Mood::Lull => lull += 1, Mood::Paper => paper += 1, Mood::Tiny(s) => { tiny += 1; assert!((0.15..=0.6).contains(&s)); } Mood::Snow => panic!("still looking up") }
        }
        assert!(lull > 40 && paper > 60 && tiny > 40, "all three come: lull {lull}, paper {paper}, tiny {tiny}");
        w.update(9999.0, 0.3);
        assert_eq!(w.mood, Mood::Snow, "looking down again");
    }

    // roadmap: the paper fall over four minutes of paper weather: flakes come
    // (never more than five up at once), each stays a long while on screen
    // (on average over 20 seconds: the tiny snow's nearest cross in about
    // 12); then the weather turns: none are sent, and within two minutes the
    // last has glided off.
    #[test]
    fn paper_flakes_come_linger_and_go() {
        let a = 16.0 / 9.0;
        let mut p = PaperFall::new(11);
        let (dt, mut t, mut most, mut seen) = (0.1, 0.0, 0, 0.0);
        let mut ages: std::collections::HashMap<u64, f32> = Default::default();
        while t < 240.0 {
            if p.falling.len() < p.want && t >= p.next_send { std::thread::sleep(std::time::Duration::from_millis(40)); } // (the scissors cut in real time)
            p.update(t, dt, a, 0.05, true);
            most = most.max(p.falling.len());
            for f in &p.falling { *ages.entry(f.flake.layers as u64 * 1_000_000 + (f.phase * 1e5) as u64).or_default() += dt; }
            seen += p.falling.len() as f32 * dt;
            t += dt;
        }
        assert!((2..=5).contains(&most), "at most {most} up");
        let mean = ages.values().sum::<f32>() / ages.len() as f32;
        assert!(ages.len() >= 4 && mean > 20.0, "{} flakes, {mean:.0} s on screen each", ages.len());
        assert!(seen > 0.0);
        let sent = p.cuts;
        while t < 360.0 { p.update(t, dt, a, 0.05, false); t += dt; }
        assert_eq!(p.cuts, sent, "none sent once the weather turned");
        assert!(p.falling.is_empty(), "{} still up two minutes on", p.falling.len());
    }

    // roadmap: skill shapes the cutting: at expert, every flake a crystal,
    // never left partly folded, and nearly symmetric a fold-pair round (over
    // 98%); hopeless, no crystals, some never quite opened, and less
    // symmetric than the expert's; at every skill, every flake still goes
    // round (five sixths at least: a shard is cut again).
    #[test]
    fn skill_decides_how_well_a_flake_is_cut() {
        let alike = |f: &Flake| {
            let turn = if f.needle { std::f32::consts::PI } else { 2.0 * f.theta }; // (a needle is only alike half way round)
            let (mut same, mut all) = (0, 0);
            for j in 0..60 { for i in 0..60 {
                let p = Vec2::new(i as f32 / 30.0 - 1.0, j as f32 / 30.0 - 1.0);
                if p.len() > 0.97 { continue; }
                all += 1;
                if (f.inside(p) > 0.0) == (f.inside(p.rot(turn)) > 0.0) { same += 1; }
            } }
            same as f32 / all as f32
        };
        let (mut expert, mut hopeless) = (0.0, 0.0);
        let (mut opened, mut crystals, mut needles) = (0, 0, 0);
        for s in 0..30 {
            let e = Flake::with_grid(s, 64, 1.0);
            assert!(e.crystal && e.half.is_none(), "an expert's flake {s}");
            expert += alike(&e) / 30.0;
            if e.needle { needles += 1; }
            let h = Flake::with_grid(s, 64, 0.0);
            assert!(h.round >= 5 && e.round >= 5, "flake {s} goes round");
            if h.half.is_some() { opened += 1; }
            if h.crystal { crystals += 1; }
            hopeless += alike(&h) / 30.0;
        }
        assert!(expert > 0.98, "an expert's flakes {:.1}% alike a turn on", 100.0 * expert);
        assert!(hopeless < expert, "a hopeless hand's less so ({:.1}%)", 100.0 * hopeless);
        assert_eq!(crystals, 0, "no crystals from the hopeless");
        assert!(opened >= 1, "now and then one never quite opened");
        assert!(needles < 6, "needles are the odd one ({needles} of 30)");
    }

    // roadmap: what one cut costs (release): printed, for the frame budget.
    // cargo test --release cut_cost -- --ignored --nocapture
    #[test]
    #[ignore]
    fn cut_cost() {
        let t = std::time::Instant::now();
        for s in 0..40 { let _ = Flake::new(1000 + s); }
        eprintln!("one cut: {:.1} ms", t.elapsed().as_secs_f64() * 1000.0 / 40.0);
    }

    // roadmap: the examples, to out/flakes.png: a dozen flakes on the night,
    // a few tipped mid-twirl. FLAKE_SEED offsets the seeds; FLAKE_GRID sets
    // the paper's grid.
    // cargo test --release mirror_flakes -- --ignored --nocapture
    #[test]
    #[ignore]
    fn mirror_flakes() {
        let (w, h) = (1600usize, 1200usize);
        let a = w as f32 / h as f32;
        let from = std::env::var("FLAKE_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0u64);
        let grid = std::env::var("FLAKE_GRID").ok().and_then(|s| s.parse().ok()).unwrap_or(GRID);
        let skill = std::env::var("FLAKE_SKILL").ok().and_then(|s| s.parse().ok()).unwrap_or(HOME_SKILL);
        let mut geo = VertexBuffers::new();
        for k in 0..12 {
            let f = Flake::with_grid(from + k as u64, grid, skill);
            let (col, row) = (k % 4, k / 4);
            let c = Vec2::new(-a + a * 2.0 * (col as f32 + 0.5) / 4.0, 1.0 - 2.0 * (row as f32 + 0.5) / 3.0);
            let tumble = if k % 5 == 3 { 1.0 } else { 0.0 };
            f.draw(&mut geo, a, c, 0.3, 0.2 * k as f32, tumble, 1.0);
            eprintln!("flake {}: {} layers{}{}, {:.0}% paper, {} triangles", from + k as u64, f.layers, if f.needle { ", needle" } else if f.crystal { ", crystal" } else { "" }, if let Some(o) = f.half { format!(", opened to {:.0} degrees", o.to_degrees()) } else { String::new() }, 100.0 * f.paper, f.tris.len() / 3);
        }
        std::fs::create_dir_all("out").unwrap();
        crate::mirror::save_png("out/flakes.png", &crate::mirror::raster(&geo, w, h, 2, [0.035, 0.05, 0.12]), w, h).unwrap();
    }
}
