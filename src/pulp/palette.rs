// pulp::palette — the bench's editing widgets, drawn and measured but knowing
// nothing of cultivars: a colour wheel, lightness lanes, pins, tethers, sliders
// and chips. The bench's screens lay them out and say what each one edits.
//
// The wheel is OKLCH seen from above: hue around, chroma (colourfulness)
// outward, grey at the centre. Distance from the centre is absolute chroma, so
// equal distances look equally colourful at every hue, and the painted area
// stops at the gamut's real edge: each hue's cusp (pulp::oklch). The edge is
// lopsided, and truly so: sRGB's yellows reach chroma 0.18, its blues and
// magentas 0.30 and more, so grey sits up and to the left of the blob's middle.
// (A square-root radius that gave muted colours more room was tried and set
// aside: honest distances, on a wheel big enough to feel the edge by hand.) Lightness is
// not on the wheel; each pin has a lane of its own beside it, painted that
// pin's colour from dark to light.
//
// A pin is a tip and a head. The tip sits exactly on the value; the head is
// what you grab and see, leaned away from the tip on a short needle, so pins
// whose values crowd together still show every head (see `lean`).

use super::keybox::rounded;
use super::oklch::{self, Lch};
use crate::sim::Vec2;
use crate::{GpuVertex, VertexBuffers};
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

/// Wheel radius in chroma: a little past the most colourful sRGB colour (about 0.32).
pub const C_SCALE: f32 = 0.33;
/// Where hue 0 points, counter-clockwise from the right. The blob is nearly as tall
/// as it is wide; turned this far its long way lies across, and a wheel in a wide
/// panel can be about a quarter larger. Fixed (not fitted per window) so every
/// colour stays where the hand learned it, whatever the screen's shape.
pub const SPIN: f32 = 65.0 * PI / 180.0;
/// The wheel's centre is painted this light; toward the rim each hue walks to its cusp's own lightness.
const L_GREY: f32 = 0.72;
const HUES: usize = 96;  // wheel slices
const RINGS: usize = 10; // wheel rings, centre to rim

pub const HEAD_R: f32 = 0.026;        // a pin's head
pub const ANCHOR_R: f32 = 0.036;      // an anchor pin's head: it carries its family
const NEEDLE: f32 = 0.075;            // tip to head
const C_INK: [f32; 4] = [0.04, 0.05, 0.03, 0.95];   // outlines and needles
const C_PAPER: [f32; 4] = [0.93, 0.90, 0.80, 0.95]; // the light ring round a head
const C_TRACK: [f32; 4] = [0.20, 0.22, 0.15, 0.95];
const C_KNOB: [f32; 4] = [1.00, 0.66, 0.18, 1.0];   // the lit tick's yellow
pub const C_FRAME: [f32; 4] = [0.30, 0.34, 0.22, 0.95];
pub const C_WELL: [f32; 4] = [0.07, 0.09, 0.06, 0.92];

fn put(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, p: Vec2, color: [f32; 4]) -> u32 {
    geo.vertices.push(GpuVertex::flat([p.x / aspect, p.y], color));
    (geo.vertices.len() - 1) as u32
}

/// A filled circle.
// roadmap: a tint disc (session 3's skin tint, session 4's baubles): a pale
// hue wheel, white in the middle (no tint), out toward each hue more of it,
// in rings, on a dark rim; its tack where the tint is (lit while held).
pub fn tint_disc(geo: &mut VertexBuffers<GpuVertex, u32>, a: f32, tc: Vec2, tr: f32, tint: Option<(f32, f32)>, held: bool) {
    use super::oklch::Lch;
    const SHOW_C: f32 = 0.10; // how colourful its painted hues are: a pale wheel
    let (rings, hues) = (5, 36);
    let at = |k: usize, ring: usize| {
        let (h, s) = (std::f32::consts::TAU * k as f32 / hues as f32, ring as f32 / rings as f32);
        let col = Lch { l: 0.93 - 0.08 * s, c: SHOW_C * s, h }.into_gamut().rgb();
        (tc.add(Vec2::new(h.cos(), h.sin()).scale(tr * s)), [col[0], col[1], col[2], 1.0])
    };
    disk(geo, a, tc, tr * 1.08, [0.04, 0.05, 0.03, 0.95]);
    for k in 0..hues {
        for ring in 0..rings {
            let (p00, c00) = at(k, ring); let (p10, c10) = at(k + 1, ring);
            let (p01, c01) = at(k, ring + 1); let (p11, c11) = at(k + 1, ring + 1);
            let i = geo.vertices.len() as u32;
            for (p, c) in [(p00, c00), (p10, c10), (p11, c11), (p01, c01)] { geo.vertices.push(GpuVertex::flat([p.x / a, p.y], c)); }
            geo.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
        }
    }
    let tip = tint.map_or(tc, |(h, s)| tc.add(Vec2::new(h.cos(), h.sin()).scale(tr * s)));
    tack(geo, a, tip, 0.010f32.max(0.09 * tr), held); // (a big disc, a tack to match; the barber's small one keeps 0.010)
}

pub fn disk(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, c: Vec2, r: f32, color: [f32; 4]) {
    let n = 20;
    let mid = put(geo, aspect, c, color);
    let first = geo.vertices.len() as u32;
    for k in 0..n {
        let a = TAU * k as f32 / n as f32;
        put(geo, aspect, c.add(Vec2::new(a.cos(), a.sin()).scale(r)), color);
    }
    for k in 0..n as u32 { geo.indices.extend([mid, first + k, first + (k + 1) % n as u32]); }
}

/// A circle's outline: radius `r` to the middle of a band `w` wide.
pub fn ring(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, c: Vec2, r: f32, w: f32, color: [f32; 4]) {
    let n = 32u32;
    let first = geo.vertices.len() as u32;
    for k in 0..n {
        let d = { let a = TAU * k as f32 / n as f32; Vec2::new(a.cos(), a.sin()) };
        put(geo, aspect, c.add(d.scale(r - 0.5 * w)), color);
        put(geo, aspect, c.add(d.scale(r + 0.5 * w)), color);
    }
    for k in 0..n {
        let (i, j) = (first + 2 * k, first + 2 * ((k + 1) % n));
        geo.indices.extend([i, i + 1, j + 1, i, j + 1, j]);
    }
}

/// A straight stroke of width `w`.
pub fn stroke(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, a: Vec2, b: Vec2, w: f32, color: [f32; 4]) {
    let d = b.sub(a);
    let len = d.len();
    if len < 1e-6 { return; }
    let n = Vec2::new(-d.y, d.x).scale(0.5 * w / len);
    let i = put(geo, aspect, a.add(n), color);
    put(geo, aspect, a.sub(n), color);
    put(geo, aspect, b.sub(n), color);
    put(geo, aspect, b.add(n), color);
    geo.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
}

/// A regular polygon outline with `k` corners, one pointing up (the stitch chips).
pub fn polygon(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, c: Vec2, r: f32, k: u8, w: f32, color: [f32; 4]) {
    let at = |i: u8| { let a = PI / 2.0 + TAU * i as f32 / k as f32; c.add(Vec2::new(a.cos(), a.sin()).scale(r)) };
    for i in 0..k { stroke(geo, aspect, at(i), at((i + 1) % k), w, color); }
}

// ---- the wheel ----

/// Where a wheel sits on screen.
#[derive(Clone, Copy, Debug)]
pub struct Wheel { pub c: Vec2, pub r: f32 }

/// Every hue's cusp, once: the wheel's painted edge (a few ms the first time).
fn rim() -> &'static [Lch] {
    static RIM: OnceLock<Vec<Lch>> = OnceLock::new();
    RIM.get_or_init(|| oklch::rim(HUES))
}

impl Wheel {
    // roadmap: measure the rim as offsets from grey in units of the radius
    // (each cusp's chroma over C_SCALE, at its hue), take the box those offsets
    // span, then the largest radius whose box fits `half` and the centre that
    // puts that box in the middle of the frame.
    /// The biggest wheel whose real (lopsided) outline fits a frame.
    pub fn fit(c: Vec2, half: Vec2) -> Wheel {
        let unit = Wheel { c: Vec2::new(0.0, 0.0), r: 1.0 };
        let (mut lo, mut hi) = (Vec2::new(0.0, 0.0), Vec2::new(0.0, 0.0));
        for cu in rim() { let p = unit.point(*cu); lo = Vec2::new(lo.x.min(p.x), lo.y.min(p.y)); hi = Vec2::new(hi.x.max(p.x), hi.y.max(p.y)); }
        let r = (2.0 * half.x / (hi.x - lo.x)).min(2.0 * half.y / (hi.y - lo.y));
        Wheel { c: c.sub(lo.add(hi).scale(0.5 * r)), r }
    }

    /// The wheel's outline's width over its height (the lopsided blob, as SPIN turns it).
    pub fn shape() -> f32 {
        let unit = Wheel { c: Vec2::new(0.0, 0.0), r: 1.0 };
        let (mut lo, mut hi) = (Vec2::new(0.0, 0.0), Vec2::new(0.0, 0.0));
        for cu in rim() { let p = unit.point(*cu); lo = Vec2::new(lo.x.min(p.x), lo.y.min(p.y)); hi = Vec2::new(hi.x.max(p.x), hi.y.max(p.y)); }
        (hi.x - lo.x) / (hi.y - lo.y)
    }

    /// Where a colour's tip sits: its hue round, its chroma out.
    pub fn point(&self, col: Lch) -> Vec2 {
        let a = col.h + SPIN;
        self.c.add(Vec2::new(a.cos(), a.sin()).scale(self.r * col.c / C_SCALE))
    }

    /// The colour under a screen point, at lightness `l`: hue and chroma from the
    /// point, chroma pulled in to what that lightness can show.
    pub fn colour_at(&self, p: Vec2, l: f32) -> Lch {
        let d = p.sub(self.c);
        Lch { l, c: C_SCALE * d.len() / self.r, h: (d.y.atan2(d.x) - SPIN).rem_euclid(TAU) }.into_gamut()
    }

    // roadmap: a polar mesh, HUES slices by RINGS rings. Ring t of a slice sits
    // at t x that hue's cusp chroma, painted at chroma t x cusp and lightness
    // walking from L_GREY at the centre to the cusp's own at the rim: a straight
    // line inside that hue's gamut slice, so every vertex is a colour the screen
    // shows. The outline traces the cusps in ink.
    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32) {
        let rim = rim();
        let at = |k: usize, t: f32| {
            let cu = rim[k % HUES];
            let col = Lch { l: L_GREY + (cu.l - L_GREY) * t, c: cu.c * t, h: cu.h };
            let rgb = col.rgb();
            (self.point(col), [rgb[0], rgb[1], rgb[2], 1.0])
        };
        let mid = { let (p, c) = at(0, 0.0); put(geo, aspect, p, c) };
        let base = geo.vertices.len() as u32;
        for k in 0..HUES {
            for ring in 1..=RINGS { let (p, c) = at(k, ring as f32 / RINGS as f32); put(geo, aspect, p, c); }
        }
        let v = |k: usize, ring: usize| base + ((k % HUES) * RINGS + ring - 1) as u32;
        for k in 0..HUES {
            geo.indices.extend([mid, v(k, 1), v(k + 1, 1)]);
            for ring in 1..RINGS {
                let (a, b, c, d) = (v(k, ring), v(k + 1, ring), v(k + 1, ring + 1), v(k, ring + 1));
                geo.indices.extend([a, b, c, a, c, d]);
            }
        }
        for k in 0..HUES { stroke(geo, aspect, self.point(rim[k]), self.point(rim[(k + 1) % HUES]), 0.006, C_INK); }
    }
}

// ---- lightness lanes ----

/// A box of upright lanes, one per pin: dark at the bottom, light at the top.
#[derive(Clone, Copy, Debug)]
pub struct Lanes { pub c: Vec2, pub h: Vec2, pub n: usize }

impl Lanes {
    fn lane_x(&self, k: usize) -> f32 {
        let w = 2.0 * self.h.x / self.n.max(1) as f32;
        self.c.x - self.h.x + w * (k as f32 + 0.5)
    }
    fn half_w(&self) -> f32 { 0.32 * self.h.x / self.n.max(1) as f32 }

    /// Where lightness `l` sits in lane `k`.
    pub fn point(&self, k: usize, l: f32) -> Vec2 {
        Vec2::new(self.lane_x(k), self.c.y - self.h.y + 2.0 * self.h.y * l.clamp(0.0, 1.0))
    }

    /// The lane whose column holds `p`: columns split the box evenly and each
    /// runs the lane's height, with a little slack past either end so its
    /// darkest and lightest are easy to reach.
    pub fn lane_at(&self, p: Vec2) -> Option<usize> {
        if (p.x - self.c.x).abs() > self.h.x || (p.y - self.c.y).abs() > self.h.y + 0.03 { return None; }
        let w = 2.0 * self.h.x / self.n.max(1) as f32;
        let k = ((p.x - (self.c.x - self.h.x)) / w).floor() as usize;
        (k < self.n).then_some(k)
    }

    /// The lightness at a screen height.
    pub fn l_at(&self, y: f32) -> f32 { ((y - (self.c.y - self.h.y)) / (2.0 * self.h.y)).clamp(0.0, 1.0) }


    // roadmap: each lane is a strip of short bands, painted the lane's colour
    // at each band's lightness with its hue kept and its chroma pulled in to
    // what that lightness can show (so the strip greys toward black and white).
    // The lanes only: the screen that lays them out draws their frame (it may
    // hold more, like a legend under each lane).
    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, colours: &[Lch]) {
        let bands = 24;
        for (k, col) in colours.iter().enumerate().take(self.n) {
            let w = self.half_w();
            for b in 0..bands {
                let (l0, l1) = (b as f32 / bands as f32, (b + 1) as f32 / bands as f32);
                let paint = |l: f32| { let c = Lch { l, ..*col }.into_gamut().rgb(); [c[0], c[1], c[2], 1.0] };
                let (p0, p1) = (self.point(k, l0), self.point(k, l1));
                let i = put(geo, aspect, Vec2::new(p0.x - w, p0.y), paint(l0));
                put(geo, aspect, Vec2::new(p0.x + w, p0.y), paint(l0));
                put(geo, aspect, Vec2::new(p1.x + w, p1.y), paint(l1));
                put(geo, aspect, Vec2::new(p1.x - w, p1.y), paint(l1));
                geo.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
            }
        }
    }
}

// ---- pins ----

// roadmap: every head starts on a needle leaning straight out from `centre`
// (the wheel's middle), so pins fan outward like the wheel's own hues. Then a
// few rounds of relaxation: wherever two heads overlap, each turns its needle
// a little away from the other (the sign from which side of the pair it is
// on), until no two overlap or the rounds run out. It is a pure function of
// the tips, so the same pins always lean the same way.
/// Where each pin's head sits, given where its tip is.
pub fn lean(tips: &[Vec2], radii: &[f32], centre: Vec2) -> Vec<Vec2> {
    let mut ang: Vec<f32> = tips.iter().map(|t| { let d = t.sub(centre); if d.len() < 1e-3 { PI / 2.0 } else { d.y.atan2(d.x) } }).collect();
    let head = |i: usize, a: &[f32]| tips[i].add(Vec2::new(a[i].cos(), a[i].sin()).scale(NEEDLE));
    for _ in 0..40 {
        let mut moved = false;
        for i in 0..tips.len() {
            for j in i + 1..tips.len() {
                let (hi, hj) = (head(i, &ang), head(j, &ang));
                let gap = radii[i] + radii[j] + 0.006;
                let d = hj.sub(hi);
                if d.len() >= gap { continue; }
                // turn each needle away from the other head: the side is the cross product's sign
                let side = |me: usize, other: Vec2| {
                    let n = Vec2::new(ang[me].cos(), ang[me].sin());
                    let o = other.sub(tips[me]);
                    if n.x * o.y - n.y * o.x > 0.0 { -1.0 } else { 1.0 }
                };
                let (si, sj) = (side(i, hj), side(j, hi));
                ang[i] += 0.12 * si;
                ang[j] += 0.12 * sj;
                moved = true;
            }
        }
        if !moved { break; }
    }
    (0..tips.len()).map(|i| head(i, &ang)).collect()
}

/// One pin: a needle from tip to head, a head in `colour` ringed in paper and
/// ink (bigger for an anchor), and a tiny ink tip on the value itself.
pub fn pin(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, tip: Vec2, head: Vec2, colour: [f32; 3], anchor: bool, lit: bool) {
    let r = if anchor { ANCHOR_R } else { HEAD_R };
    stroke(geo, aspect, tip, head, 0.006, C_INK);
    disk(geo, aspect, tip, 0.007, C_INK);
    disk(geo, aspect, head, r + 0.006, if lit { C_KNOB } else { C_INK });
    disk(geo, aspect, head, r + 0.002, C_PAPER);
    disk(geo, aspect, head, r - 0.003, [colour[0], colour[1], colour[2], 1.0]);
}

/// A dotted tether from a loupe's rim to a tack (the loupe marks the organ end;
/// the tack is its own end).
pub fn tether(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, from: Vec2, to: Vec2, alpha: f32) {
    let d = to.sub(from);
    let len = d.len();
    let gap = 0.03;
    let n = (len / gap) as usize;
    let col = [C_PAPER[0], C_PAPER[1], C_PAPER[2], 0.55 * alpha];
    for k in 1..n { disk(geo, aspect, from.add(d.scale(k as f32 / n as f32)), 0.004, col); }
}

/// Where a line from a circle's centre `c` toward `to` leaves its rim (radius `r`).
pub fn rim_toward(c: Vec2, r: f32, to: Vec2) -> Vec2 {
    let d = to.sub(c);
    let len = d.len();
    if len <= r { return c; }
    c.add(d.scale(r / len))
}

// ---- loupes ----

/// A magnifier: the part of a drawing round `focus`, enlarged `zoom` times and
/// shown in a circle of radius `r` centred on `at` (sim units).
#[derive(Clone, Copy, Debug)]
pub struct Loupe { pub focus: Vec2, pub at: Vec2, pub zoom: f32, pub r: f32 }

const LOUPE_SIDES: usize = 40; // the clipping circle's polygon; the rim ring hides its corners

impl Loupe {
    fn see(&self, p: Vec2) -> Vec2 { self.at.add(p.sub(self.focus).scale(self.zoom)) }

    // roadmap: gather the drawing's triangles (indices tris.0..tris.1, positions
    // back in sim units) and move each by the loupe's map, p -> at + zoom x
    // (p - focus). Triangles whose box misses the circle's box are dropped. The
    // rest are clipped to the circle, stood in for by a regular polygon of
    // LOUPE_SIDES sides, by Sutherland-Hodgman: for each polygon edge in turn,
    // walk the triangle's ring of points keeping those on the inner side, and
    // where a side crosses the edge insert the crossing with its colour mixed in
    // the same proportion along that side. Clipping a convex shape by a
    // half-plane leaves it convex, so what survives is emitted as a fan. The
    // well (a disk in `well`) goes down first, so a loupe half off its organ
    // shows the organ on clean ground.
    /// Draw the loupe's view of `tris` (an index range of `geo`), on a disk of `well`.
    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, tris: (usize, usize), well: [f32; 4]) {
        disk(geo, aspect, self.at, self.r, well);
        let edge: Vec<Vec2> = (0..LOUPE_SIDES).map(|k| {
            let a = TAU * k as f32 / LOUPE_SIDES as f32;
            self.at.add(Vec2::new(a.cos(), a.sin()).scale(self.r))
        }).collect();
        let (lo, hi) = (self.at.sub(Vec2::new(self.r, self.r)), self.at.add(Vec2::new(self.r, self.r)));
        // each corner keeps its colour and pattern coordinates (interpolated when
        // clipped); a triangle's pattern and second ink are its first corner's
        // (the shader takes them flat), so cloth stays cloth under the glass
        type Corner = (Vec2, [f32; 4], [f32; 2]);
        let src: Vec<([Corner; 3], u32, u32)> = geo.indices[tris.0..tris.1].chunks_exact(3).map(|t| {
            let c: [Corner; 3] = t.iter().map(|i| { let v = geo.vertices[*i as usize]; (self.see(Vec2::new(v.pos[0] * aspect, v.pos[1])), v.color, v.uv) })
                .collect::<Vec<_>>().try_into().unwrap();
            let v0 = geo.vertices[t[0] as usize];
            (c, v0.alt, v0.pattern)
        }).collect();
        let mix = |a: Corner, b: Corner, t: f32| {
            (a.0.add(b.0.sub(a.0).scale(t)), [0, 1, 2, 3].map(|k| a.1[k] + (b.1[k] - a.1[k]) * t), [0, 1].map(|k| a.2[k] + (b.2[k] - a.2[k]) * t))
        };
        for (tri, alt, pattern) in src {
            let (tlo, thi) = tri.iter().fold((tri[0].0, tri[0].0), |(l, h), (p, _, _)| (Vec2::new(l.x.min(p.x), l.y.min(p.y)), Vec2::new(h.x.max(p.x), h.y.max(p.y))));
            if thi.x < lo.x || tlo.x > hi.x || thi.y < lo.y || tlo.y > hi.y { continue; }
            let mut ring: Vec<Corner> = tri.to_vec();
            for k in 0..LOUPE_SIDES {
                if ring.len() < 3 { break; }
                let (e0, e1) = (edge[k], edge[(k + 1) % LOUPE_SIDES]);
                let side = |p: Vec2| { let d = e1.sub(e0); d.x * (p.y - e0.y) - d.y * (p.x - e0.x) }; // > 0: inside (counter-clockwise edges)
                let mut out = Vec::with_capacity(ring.len() + 1);
                for j in 0..ring.len() {
                    let (a, b) = (ring[j], ring[(j + 1) % ring.len()]);
                    let (sa, sb) = (side(a.0), side(b.0));
                    if sa >= 0.0 { out.push(a); }
                    if (sa >= 0.0) != (sb >= 0.0) { out.push(mix(a, b, sa / (sa - sb))); }
                }
                ring = out;
            }
            if ring.len() < 3 { continue; }
            let first = geo.vertices.len() as u32;
            for (p, c, uv) in &ring { geo.vertices.push(GpuVertex { pos: [p.x / aspect, p.y], color: *c, alt, uv: *uv, pattern, fx: 0 }); }
            for j in 1..ring.len() as u32 - 1 { geo.indices.extend([first, first + j, first + j + 1]); }
        }
    }

    /// The loupe's rim: ink, then a ring of paper, or the lit tick's yellow when `lit`
    /// (`kin`: a fainter yellow, for a selected anchor's family).
    pub fn rim(&self, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, lit: bool, kin: bool) {
        ring(geo, aspect, self.at, self.r + 0.003, 0.010, C_INK);
        let paper = if lit || kin { C_KNOB } else { C_PAPER };
        ring(geo, aspect, self.at, self.r + 0.002, if lit { 0.008 } else { 0.004 }, paper);
    }

    /// Whether `p` is inside the loupe.
    pub fn has(&self, p: Vec2) -> bool { p.sub(self.at).len() <= self.r }
}

/// A solid hairline from a spot on an organ to a tack: the selected colour's tether.
pub fn thread(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, from: Vec2, to: Vec2, w: f32, color: [f32; 4]) {
    stroke(geo, aspect, from, to, w, color);
}

/// A tack: a pin with no head, a square `side` across sitting exactly on its value.
/// Lit, it is the lit tick's yellow in an ink collar (so it reads on a yellow
/// wheel too); otherwise plain ink.
pub fn tack(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, tip: Vec2, side: f32, lit: bool) {
    let sq = |geo: &mut VertexBuffers<GpuVertex, u32>, h: f32, color: [f32; 4]| {
        let i = put(geo, aspect, tip.add(Vec2::new(-h, -h)), color);
        put(geo, aspect, tip.add(Vec2::new(h, -h)), color);
        put(geo, aspect, tip.add(Vec2::new(h, h)), color);
        put(geo, aspect, tip.add(Vec2::new(-h, h)), color);
        geo.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    };
    if lit {
        sq(geo, side, C_INK); // a collar one side wide all round
        sq(geo, 0.5 * side, C_KNOB);
    } else {
        sq(geo, 0.5 * side, C_INK);
    }
}

// roadmap: a faint ring of light round the point, and three small stars on it,
// a third of a turn apart, circling once every BEACON_PERIOD seconds of `t`: in
// a still field, motion is what the eye finds first. The ring sits outside a
// tack's reach, so it never hides the colour under the tack.
/// A beacon round the selected tack, so the eye finds it on a busy wheel.
pub fn beacon(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, c: Vec2, t: f32) {
    const BEACON_R: f32 = 0.022;
    const BEACON_PERIOD: f32 = 2.4;
    ring(geo, aspect, c, BEACON_R, 0.0025, [C_KNOB[0], C_KNOB[1], C_KNOB[2], 0.45]);
    let spin = TAU * (t / BEACON_PERIOD).fract();
    for k in 0..3 {
        let a = spin + TAU * k as f32 / 3.0;
        let p = c.add(Vec2::new(a.cos(), a.sin()).scale(BEACON_R));
        disk(geo, aspect, p, 0.0055, [C_INK[0], C_INK[1], C_INK[2], 0.8]); // an ink halo: the stars read on yellow too
        disk(geo, aspect, p, 0.0038, C_KNOB);
    }
}

// roadmap: every tip within `reach` of the pointer is a candidate; each is
// scored by its distance, the favourite's (the selected pin's) shrunk by
// `favour` so it wins near-ties and exact overlaps. The lowest score wins; a
// dead heat goes to the later pin, which is drawn later and so sits on top.
// Nothing within reach: None, meaning the pointer is on open ground.
/// The pin a pointer at `p` takes, if any.
pub fn nearest(p: Vec2, tips: &[Vec2], favourite: Option<usize>, reach: f32, favour: f32) -> Option<usize> {
    // the key, smallest wins: the score, then the favourite before the rest, then the later pin
    let key = |i: usize, d: f32| {
        let fav = favourite == Some(i);
        (if fav { d * favour } else { d }, !fav, usize::MAX - i)
    };
    tips.iter().enumerate()
        .map(|(i, t)| (i, p.sub(*t).len()))
        .filter(|(_, d)| *d <= reach)
        .min_by(|(i, d), (j, e)| key(*i, *d).partial_cmp(&key(*j, *e)).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(i, _)| i)
}

// ---- the stitch dial ----

/// A sewing machine's selector: a knob with `n` stops round an arc above it,
/// clockwise from the lower left to the lower right. It only ever rests on a stop.
#[derive(Clone, Copy, Debug)]
pub struct Dial { pub c: Vec2, pub r: f32, pub n: usize }

const DIAL_FROM: f32 = 1.25 * PI;  // the first stop: down and to the left
const DIAL_SWEEP: f32 = 1.5 * PI;  // to the last: down and to the right
const DIAL_OUT: f32 = 1.45;        // a stop's centre, in knob radii from the knob's
const DIAL_MARK: f32 = 0.52;       // a stop's well, in knob radii
const DIAL_UP: f32 = DIAL_OUT + DIAL_MARK;               // the arc's reach above the centre
const DIAL_DOWN: f32 = 0.7072 * DIAL_OUT + DIAL_MARK; // ...and below (the end stops, at 45 degrees down)

impl Dial {
    /// The biggest dial that fits a frame, centred in it.
    pub fn fit(c: Vec2, half: Vec2, n: usize) -> Dial {
        let r = (half.x / DIAL_UP).min(2.0 * half.y / (DIAL_UP + DIAL_DOWN)).max(0.0);
        Dial { c: Vec2::new(c.x, c.y - half.y + DIAL_DOWN * r + (half.y - 0.5 * (DIAL_UP + DIAL_DOWN) * r)), r, n }
    }
    /// Half the dial's width, wells and all.
    pub fn span(&self) -> f32 { DIAL_UP * self.r }
    fn angle(&self, k: usize) -> f32 { DIAL_FROM - DIAL_SWEEP * k as f32 / (self.n.max(2) - 1) as f32 }
    /// Where stop `k`'s well sits, and its radius.
    pub fn mark(&self, k: usize) -> Vec2 { let a = self.angle(k); self.c.add(Vec2::new(a.cos(), a.sin()).scale(DIAL_OUT * self.r)) }
    /// A stop's well radius: DIAL_MARK knob radii, or less when the stops are many, so neighbours never touch.
    pub fn mark_r(&self) -> f32 {
        let spacing = DIAL_OUT * DIAL_SWEEP / (self.n.max(2) - 1) as f32; // between stop centres, in knob radii (the arc's)
        DIAL_MARK.min(0.47 * spacing) * self.r
    }
    /// The stop whose well holds `p`, if any.
    pub fn mark_at(&self, p: Vec2) -> Option<usize> { (0..self.n).find(|k| p.sub(self.mark(*k)).len() <= 1.1 * self.mark_r()) }
    /// Whether `p` is on the dial at all (the knob, the arc, or between).
    pub fn has(&self, p: Vec2) -> bool { p.sub(self.c).len() <= (DIAL_OUT + DIAL_MARK) * self.r * 1.05 }

    // roadmap: the pointer's angle round the knob's centre, then the stop whose
    // angle is nearest it, measured the short way round (so a pointer below
    // the knob, in the arc's open gap, settles on the nearer end stop).
    /// The stop a pointer at `p` turns the knob to.
    pub fn toward(&self, p: Vec2) -> usize {
        let d = p.sub(self.c);
        let a = d.y.atan2(d.x);
        let off = |k: usize| { let x = (a - self.angle(k)).rem_euclid(TAU); x.min(TAU - x) };
        (0..self.n).min_by(|i, j| off(*i).partial_cmp(&off(*j)).unwrap_or(std::cmp::Ordering::Equal)).unwrap_or(0)
    }

    /// The knob and its wells: the pointer at stop `at` (lit while held), the
    /// well of the stop it rests on ringed in the lit yellow. `exact` false: the
    /// design sits between stops (a hand-edited file), so the pointer and ring
    /// are paper, not yellow. The wells' pictures are the caller's.
    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, at: usize, exact: bool, lit: bool) {
        let hot = if exact { C_KNOB } else { C_PAPER };
        for k in 0..self.n {
            let m = self.mark(k);
            disk(geo, aspect, m, self.mark_r(), if k == at { hot } else { C_FRAME });
            disk(geo, aspect, m, 0.84 * self.mark_r(), C_WELL);
        }
        disk(geo, aspect, self.c, self.r, if lit { C_KNOB } else { C_INK });
        disk(geo, aspect, self.c, 0.9 * self.r, C_TRACK);
        for k in 0..12 { // the knob's knurled rim
            let a = TAU * k as f32 / 12.0;
            let u = Vec2::new(a.cos(), a.sin());
            stroke(geo, aspect, self.c.add(u.scale(0.72 * self.r)), self.c.add(u.scale(0.88 * self.r)), 0.05 * self.r, C_FRAME);
        }
        let a = self.angle(at);
        let u = Vec2::new(a.cos(), a.sin());
        stroke(geo, aspect, self.c, self.c.add(u.scale(0.95 * self.r)), 0.14 * self.r, hot);
        disk(geo, aspect, self.c, 0.2 * self.r, C_INK);
    }
}

// ---- sliders and chips ----

/// A horizontal track for one number, from `lo` (left) to `hi` (right).
#[derive(Clone, Copy, Debug)]
pub struct Slider { pub c: Vec2, pub half: f32 }

impl Slider {
    /// The knob's position for a value at share `t` (0 left .. 1 right).
    pub fn point(&self, t: f32) -> Vec2 { Vec2::new(self.c.x - self.half + 2.0 * self.half * t.clamp(0.0, 1.0), self.c.y) }
    /// Whether a point is on the track (a generous band round it, for fingers).
    pub fn has(&self, p: Vec2) -> bool { (p.y - self.c.y).abs() <= 0.045 && (p.x - self.c.x).abs() <= self.half + 0.03 }

    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, t: f32, home: Option<f32>, lit: bool) {
        rounded(geo, aspect, self.c, Vec2::new(self.half + 0.012, 0.012), 0.012, C_TRACK);
        if let Some(h) = home { // where the factory design sits: a small notch
            let p = self.point(h);
            stroke(geo, aspect, p.add(Vec2::new(0.0, -0.024)), p.add(Vec2::new(0.0, 0.024)), 0.006, C_FRAME);
        }
        let k = self.point(t);
        disk(geo, aspect, k, 0.03, if lit { C_KNOB } else { C_INK });
        disk(geo, aspect, k, 0.024, C_PAPER);
        disk(geo, aspect, k, 0.012, C_KNOB);
    }

    /// A range on the track: two knobs at shares `t.0` (low) and `t.1` (high),
    /// the stretch between them filled, the factory range's ends notched, the
    /// held end (0 low, 1 high) lit.
    pub fn draw_range(&self, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, t: (f32, f32), home: Option<(f32, f32)>, held: Option<u8>) {
        rounded(geo, aspect, self.c, Vec2::new(self.half + 0.012, 0.012), 0.012, C_TRACK);
        let (a, b) = (self.point(t.0), self.point(t.1));
        let fill = [C_KNOB[0] * 0.75, C_KNOB[1] * 0.75, C_KNOB[2] * 0.75, 0.85];
        if b.x - a.x > 1e-4 { rounded(geo, aspect, Vec2::new(0.5 * (a.x + b.x), self.c.y), Vec2::new(0.5 * (b.x - a.x), 0.010), 0.010, fill); }
        if let Some((h0, h1)) = home {
            for h in [h0, h1] {
                let p = self.point(h);
                stroke(geo, aspect, p.add(Vec2::new(0.0, -0.024)), p.add(Vec2::new(0.0, 0.024)), 0.006, C_FRAME);
            }
        }
        for (end, k) in [(0u8, a), (1, b)] {
            disk(geo, aspect, k, 0.026, if held == Some(end) { C_KNOB } else { C_INK });
            disk(geo, aspect, k, 0.020, C_PAPER);
            disk(geo, aspect, k, 0.010, C_KNOB);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wheel_puts_a_colour_where_it_reads_it_back() {
        let w = Wheel { c: Vec2::new(-0.4, -0.5), r: 0.42 };
        for rgb in [[0.17, 0.37, 0.13], [0.8, 0.87, 0.74], [0.52, 0.46, 0.14], [0.93, 0.44, 0.04]] {
            let col = Lch::of(rgb);
            let back = w.colour_at(w.point(col), col.l);
            assert!((back.c - col.c).abs() < 1e-4 && oklch::hue_turn(back.h, col.h).abs() < 1e-3, "{col:?} came back {back:?}");
        }
        // a point far outside the rim reads as the most colourful shown colour at that lightness
        let far = w.colour_at(w.c.add(Vec2::new(5.0, 0.0)), 0.6);
        assert!(far.shown() && (far.c - oklch::max_chroma(0.6, far.h)).abs() < 1e-4);
    }

    #[test]
    fn a_fitted_wheel_fills_its_frame_and_stays_inside_it() {
        let (c, half) = (Vec2::new(-0.9, -0.5), Vec2::new(0.6, 0.45));
        let w = Wheel::fit(c, half);
        let pts: Vec<Vec2> = rim().iter().map(|cu| w.point(*cu)).collect();
        assert!(pts.iter().all(|p| (p.x - c.x).abs() <= half.x + 1e-4 && (p.y - c.y).abs() <= half.y + 1e-4), "the rim stays in the frame");
        let touches_x = pts.iter().any(|p| (p.x - c.x).abs() > half.x - 0.01);
        let touches_y = pts.iter().any(|p| (p.y - c.y).abs() > half.y - 0.01);
        assert!(touches_x || touches_y, "and fills it one way or the other");
    }

    #[test]
    fn lanes_read_back_their_lightness() {
        let lanes = Lanes { c: Vec2::new(0.4, -0.5), h: Vec2::new(0.3, 0.4), n: 6 };
        for k in 0..6 {
            for l in [0.0f32, 0.3, 0.77, 1.0] {
                let p = lanes.point(k, l);
                assert!((lanes.l_at(p.y) - l).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn crowded_pins_lean_apart_and_lone_pins_point_outward() {
        let centre = Vec2::new(0.0, 0.0);
        // five tips in one spot: every head ends up clear of every other
        let tips = vec![Vec2::new(0.2, 0.05); 5];
        let radii = vec![HEAD_R; 5];
        let heads = lean(&tips, &radii, centre);
        for i in 0..5 { for j in i + 1..5 {
            assert!(heads[i].sub(heads[j]).len() > 2.0 * HEAD_R - 1e-3, "heads {i} and {j} overlap: {heads:?}");
        } }
        assert_eq!(heads, lean(&tips, &radii, centre), "the same tips always lean the same way");
        // one pin alone leans straight out from the centre
        let h = lean(&[Vec2::new(0.3, 0.0)], &[HEAD_R], centre)[0];
        assert!((h.y).abs() < 1e-6 && h.x > 0.3);
    }

    #[test]
    fn the_nearest_tack_in_reach_is_taken_and_the_favourite_wins_ties() {
        let tips = [Vec2::new(0.0, 0.0), Vec2::new(0.02, 0.0), Vec2::new(0.02, 0.0), Vec2::new(0.5, 0.5)];
        let (reach, favour) = (0.03, 0.5);
        assert_eq!(nearest(Vec2::new(0.004, 0.0), &tips, None, reach, favour), Some(0), "plain nearest");
        assert_eq!(nearest(Vec2::new(0.3, 0.3), &tips, None, reach, favour), None, "open ground");
        assert_eq!(nearest(Vec2::new(0.02, 0.0), &tips, None, reach, favour), Some(2), "a dead heat: the later pin, on top");
        assert_eq!(nearest(Vec2::new(0.02, 0.0), &tips, Some(1), reach, favour), Some(1), "an exact overlap: the favourite");
        assert_eq!(nearest(Vec2::new(0.012, 0.0), &tips, Some(0), reach, favour), Some(0), "a near tie leans to the favourite");
        assert_eq!(nearest(Vec2::new(0.3, 0.3), &tips, Some(3), reach, favour), None, "even the favourite needs reach");
    }

    #[test]
    fn a_loupe_shows_only_what_lands_inside_its_rim_and_fills_it() {
        let aspect = 16.0 / 9.0;
        let mut g: VertexBuffers<GpuVertex, u32> = VertexBuffers::new();
        // one big triangle well round the focus, so the loupe's whole circle is covered
        let ink = [0.2, 0.6, 0.3, 1.0];
        for p in [Vec2::new(-1.0, -1.0), Vec2::new(1.0, -1.0), Vec2::new(0.0, 1.0)] { put(&mut g, aspect, p, ink); }
        g.indices.extend([0, 1, 2]);
        let l = Loupe { focus: Vec2::new(0.0, -0.2), at: Vec2::new(0.5, 0.4), zoom: 2.5, r: 0.06 };
        let (v0, i0) = (g.vertices.len(), g.indices.len());
        l.draw(&mut g, aspect, (0, 3), [0.0; 4]);
        for v in &g.vertices[v0..] {
            let p = Vec2::new(v.pos[0] * aspect, v.pos[1]);
            assert!(p.sub(l.at).len() <= l.r + 1e-4, "{p:?} leaked past the rim");
        }
        // the clipped part (after the well's disk) covers the circle, so its area is the polygon's
        let well_tris = 20; // disk() is 20 slices
        let area: f32 = g.indices[i0 + 3 * well_tris..].chunks_exact(3).map(|t| {
            let q = |i: u32| { let v = g.vertices[i as usize]; Vec2::new(v.pos[0] * aspect, v.pos[1]) };
            let (a, b, c) = (q(t[0]), q(t[1]), q(t[2]));
            0.5 * ((b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y)).abs()
        }).sum();
        assert!((area / (PI * l.r * l.r) - 1.0).abs() < 0.01, "covered {area}");
        // a triangle far away adds nothing
        let mut h: VertexBuffers<GpuVertex, u32> = VertexBuffers::new();
        for p in [Vec2::new(-1.0, -1.0), Vec2::new(-0.9, -1.0), Vec2::new(-0.95, -0.9)] { put(&mut h, aspect, p, ink); }
        h.indices.extend([0, 1, 2]);
        let n = h.indices.len();
        l.draw(&mut h, aspect, (0, 3), [0.0; 4]);
        assert_eq!(h.indices.len() - n, 3 * well_tris, "only the well");
    }

    #[test]
    fn a_slider_spans_its_track_and_clamps() {
        let s = Slider { c: Vec2::new(0.9, 0.4), half: 0.3 };
        assert!((s.point(0.0).x - 0.6).abs() < 1e-6 && (s.point(1.0).x - 1.2).abs() < 1e-6 && (s.point(0.5).x - 0.9).abs() < 1e-6);
        assert_eq!(s.point(-1.0), s.point(0.0));
        assert_eq!(s.point(2.0), s.point(1.0));
        assert!(s.has(s.point(0.5)) && !s.has(Vec2::new(0.9, 0.6)));
    }
}
