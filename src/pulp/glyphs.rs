// pulp::glyphs — the keyboard's pictures: small 8-bit icons and a few drawn
// shapes, straight into the shared buffer at a cap's centre. (The poof's seed
// is still a pumpkin seed; a snowflake will take its place.)

use crate::draw::{GpuVertex, VertexBuffers};
use crate::sim::Vec2;
use std::f32::consts::{PI, TAU};

fn tri_fan(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, pts: &[Vec2], color: [f32; 4]) {
    let base = geo.vertices.len() as u32;
    for p in pts { geo.vertices.push(GpuVertex::flat([p.x / aspect, p.y], color)); }
    for k in 1..pts.len() as u32 - 1 { geo.indices.extend_from_slice(&[base, base + k, base + k + 1]); }
}

/// A filled outline: a fan from its centroid (fine for the convex-ish shapes here).
fn blob(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ring: &[Vec2], color: [f32; 4]) {
    let c = ring.iter().fold(Vec2::new(0.0, 0.0), |a, p| a.add(*p)).scale(1.0 / ring.len() as f32);
    let base = geo.vertices.len() as u32;
    geo.vertices.push(GpuVertex::flat([c.x / aspect, c.y], color));
    for p in ring { geo.vertices.push(GpuVertex::flat([p.x / aspect, p.y], color)); }
    let n = ring.len() as u32;
    for k in 0..n { geo.indices.extend_from_slice(&[base, base + 1 + k, base + 1 + (k + 1) % n]); }
}

// ---- Backspace: a seed bursting, a fresh start ----
const C_SEED: [f32; 4] = [0.95, 0.90, 0.74, 1.0];
const C_SEED_RIM: [f32; 4] = [0.80, 0.70, 0.48, 1.0];
const C_POOF: [f32; 4] = [0.98, 0.86, 0.55, 1.0];
const POOF_RAYS: usize = 9;

// roadmap: an oval narrowing toward one end (0.55 at the tip, 1 at the base),
// tilted, drawn twice: a rim, then a smaller cream face.
fn seed_at(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, r: f32, tilt: f32) {
    let (st, ct) = tilt.sin_cos();
    let ring = |scale: f32| -> Vec<Vec2> {
        (0..40).map(|i| {
            let th = i as f32 / 40.0 * 2.0 * PI;
            let w = 0.55 + 0.45 * (1.0 - th.cos()) * 0.5;
            let p = Vec2::new(0.62 * r * w * th.sin(), r * th.cos()).scale(scale);
            ctr.add(Vec2::new(p.x * ct - p.y * st, p.x * st + p.y * ct))
        }).collect()
    };
    blob(geo, aspect, &ring(1.0), C_SEED_RIM);
    blob(geo, aspect, &ring(0.84), C_SEED);
}

// roadmap: POOF_RAYS slim triangles burst outward round the seed, alternating
// long and short and nudged off the even spacing, like a puff.
pub fn poof_seed(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2) {
    let r = 0.36 * half.x.min(half.y);
    for k in 0..POOF_RAYS {
        let a = k as f32 / POOF_RAYS as f32 * 2.0 * PI + if k % 2 == 0 { 0.0 } else { 0.18 };
        let (r_in, r_out) = (1.35 * r, if k % 2 == 0 { 2.15 * r } else { 1.8 * r });
        let d = Vec2::new(a.cos(), a.sin());
        let w = 0.09 * r;
        tri_fan(geo, aspect, &[ctr.add(d.scale(r_in)).add(d.perp().scale(w)), ctr.add(d.scale(r_out)), ctr.add(d.scale(r_in)).sub(d.perp().scale(w))], C_POOF);
    }
    seed_at(geo, aspect, ctr, r, -0.55);
}

// ---- F1-F4: 35mm film, one to four frames ----
const C_FILM: [f32; 4] = [0.10, 0.08, 0.07, 1.0];
const C_SPROCKET: [f32; 4] = [0.80, 0.76, 0.66, 1.0];
const C_FRAME_LIT: [f32; 4] = [0.98, 0.84, 0.48, 1.0];

// roadmap: a dark strip with sprocket holes along each edge and n bright frames
// between them. Frames are the same size on every key (sized so four fit), and
// the strip grows with the count.
pub fn frames(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2, n: usize) {
    let gap = 0.14;
    let fw = (1.84 * half.x / (4.0 + 3.0 * gap + 0.5)).min(0.62 * half.y);
    let fh = fw * 0.78;
    let edge = fh * 0.42;
    let len = fw * (n as f32 + (n as f32 - 1.0) * gap) + fw * 0.5;
    let h = 0.5 * fh + edge;
    let q = |geo: &mut VertexBuffers<GpuVertex, u32>, x0: f32, y0: f32, x1: f32, y1: f32, c: [f32; 4]| {
        tri_fan(geo, aspect, &[ctr.add(Vec2::new(x0, y0)), ctr.add(Vec2::new(x1, y0)), ctr.add(Vec2::new(x1, y1)), ctr.add(Vec2::new(x0, y1))], c);
    };
    q(geo, -0.5 * len, -h, 0.5 * len, h, C_FILM);
    let holes = (len / (fw * 0.34)).floor().max(2.0) as usize;
    let hp = len / holes as f32;
    for k in 0..holes {
        let x = -0.5 * len + hp * (k as f32 + 0.5);
        let (hw, hh) = (hp * 0.22, edge * 0.26);
        for y in [h - edge * 0.5, -h + edge * 0.5] { q(geo, x - hw, y - hh, x + hw, y + hh, C_SPROCKET); }
    }
    let x0 = -0.5 * len + fw * 0.25;
    for i in 0..n {
        let x = x0 + i as f32 * fw * (1.0 + gap);
        q(geo, x, -0.5 * fh, x + fw, 0.5 * fh, C_FRAME_LIT);
    }
}

// roadmap: one square per character of a 14-row grid, centred, filling most of
// the cap's height; row 0 is the top. `ink` maps a character to a colour (None:
// leave the cap showing).
fn pixels(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2, grid: &[&str], ink: fn(char) -> Option<[f32; 4]>) {
    let n = grid.len() as f32;
    let px = 1.5 * half.x.min(half.y) / n;
    let origin = ctr.add(Vec2::new(-0.5 * n * px, 0.5 * n * px));
    for (row, line) in grid.iter().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            let Some(color) = ink(ch) else { continue };
            let p = origin.add(Vec2::new(col as f32 * px, -(row as f32) * px));
            tri_fan(geo, aspect, &[p, p.add(Vec2::new(px, 0.0)), p.add(Vec2::new(px, -px)), p.add(Vec2::new(0.0, -px))], color);
        }
    }
}

// Enter: the save icon. B body, S shutter, D slot, L label, l rule, . clear.
const FLOPPY: [&str; 14] = [
    "BBBSSSSSSSSB..",
    "BBBSSSSDDSSBB.",
    "BBBSSSSDDSSBBB",
    "BBBSSSSDDSSBBB",
    "BBBSSSSSSSSBBB",
    "BBBBBBBBBBBBBB",
    "BBBBBBBBBBBBBB",
    "BBLLLLLLLLLLBB",
    "BBLllllllllLBB",
    "BBLLLLLLLLLLBB",
    "BBLllllllllLBB",
    "BBLLLLLLLLLLBB",
    "BBLLLLLLLLLLBB",
    "BBBBBBBBBBBBBB",
];

pub fn floppy(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2) {
    pixels(geo, aspect, ctr, half, &FLOPPY, |ch| match ch {
        'B' => Some([0.16, 0.22, 0.42, 1.0]),
        'S' => Some([0.76, 0.78, 0.80, 1.0]),
        'D' => Some([0.10, 0.10, 0.12, 1.0]),
        'L' => Some([0.95, 0.93, 0.86, 1.0]),
        'l' => Some([0.55, 0.62, 0.78, 1.0]),
        _ => None,
    });
}

// roadmap: the floppy being written to (user, session 3: "nobody under the
// age of 15 likely knows what that icon even is"; a pencil writing on it as
// it saves teaches it in one use). The floppy as ever; along its label's
// middle rule a scribbled line of ink grows left to right with `t` (0..1), a
// small wave so it reads as handwriting; at its growing end a pencil, leaning
// up and to the right, bobbing with each stroke: dark tip, wooden cone,
// yellow body, a pink eraser.
pub fn floppy_writing(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2, t: f32) {
    floppy(geo, aspect, ctr, half);
    let n = FLOPPY.len() as f32;
    let px = 1.5 * half.x.min(half.y) / n;
    let origin = ctr.add(Vec2::new(-0.5 * n * px, 0.5 * n * px));
    let t = t.clamp(0.0, 1.0);
    let (x0, x1, y) = (origin.x + 3.0 * px, origin.x + 11.0 * px, origin.y - 10.0 * px);
    let at = |u: f32| Vec2::new(x0 + (x1 - x0) * u, y + 0.55 * px * (u * 38.0).sin());
    let steps = (t * 24.0).ceil() as usize;
    for k in 0..steps {
        let (u0, u1) = (k as f32 / 24.0, ((k + 1) as f32 / 24.0).min(t));
        bar(geo, aspect, at(u0), at(u1), 0.45 * px, [0.10, 0.10, 0.14, 1.0]);
    }
    let tip = at(t).add(Vec2::new(0.0, 0.25 * px * (t * 60.0).sin().abs()));
    let up = Vec2::new(0.55, 0.84); // the pencil leans back up and to the right
    let len = 7.5 * px;
    let w = 1.1 * px;
    let cone = tip.add(up.scale(1.4 * px));
    tri_fan(geo, aspect, &[tip, cone.add(up.perp().scale(0.5 * w)), cone.sub(up.perp().scale(0.5 * w))], [0.80, 0.62, 0.40, 1.0]);
    tri_fan(geo, aspect, &[tip, tip.add(up.scale(0.5 * px)).add(up.perp().scale(0.2 * w)), tip.add(up.scale(0.5 * px)).sub(up.perp().scale(0.2 * w))], [0.08, 0.08, 0.10, 1.0]);
    let body_end = cone.add(up.scale(len - 2.6 * px));
    bar(geo, aspect, cone, body_end, w, [0.95, 0.74, 0.12, 1.0]);
    bar(geo, aspect, body_end, body_end.add(up.scale(0.5 * px)), w, [0.70, 0.72, 0.76, 1.0]);
    bar(geo, aspect, body_end.add(up.scale(0.5 * px)), body_end.add(up.scale(1.3 * px)), w, [0.95, 0.55, 0.62, 1.0]);
}

// Esc: a door swung wide onto the garden. (A snowy one will suit Tinsel better.)
const GARDEN_DOOR: [&str; 14] = [
    "D..FFFFFFFFFFF",
    "DDdFSSSSSSSYYF",
    "DdDFSSsssSSYYF",
    "DdDFSSSSSSSSSF",
    "DdDFSSSSSSSSSF",
    "DdDFSSSSSSSSSF",
    "DdDFgggggggggF",
    "DKDFGGGGGGGGGF",
    "DdDFGGGGGGGGGF",
    "DdDFGGGGGGGGGF",
    "DdDFGOOLLGGLGF",
    "DdDFGOOGGLLGGF",
    "DdDFGGGGGGGGGF",
    "DDDFFFFFFFFFFF",
];

pub fn door(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2) {
    pixels(geo, aspect, ctr, half, &GARDEN_DOOR, |ch| match ch {
        'D' => Some([0.80, 0.58, 0.32, 1.0]),
        'd' => Some([0.62, 0.43, 0.22, 1.0]),
        'K' => Some([0.98, 0.82, 0.30, 1.0]),
        'F' => Some([0.42, 0.28, 0.15, 1.0]),
        'S' => Some([0.50, 0.72, 0.95, 1.0]),
        's' => Some([0.93, 0.96, 1.00, 1.0]),
        'Y' => Some([1.00, 0.88, 0.35, 1.0]),
        'g' => Some([0.20, 0.42, 0.15, 1.0]),
        'G' => Some([0.36, 0.64, 0.24, 1.0]),
        'L' => Some([0.18, 0.46, 0.14, 1.0]),
        'O' => Some([1.00, 0.55, 0.12, 1.0]),
        _ => None,
    });
}

// ; : the sign: paper and pencil.
const PAPER_PENCIL: [&str; 14] = [
    "............PP",
    "............PP",
    "WWWWWWWWW..MM.",
    "WWWWWWWWW.Yy..",
    "WWWWWWWWWYy...",
    "WlllllllYy....",
    "WWWWWWWYy.....",
    "WWWWWWYyW.....",
    "WllllYylW.....",
    "WWWWTTWWW.....",
    "WWWGWWWWW.....",
    "WlllllllW.....",
    "WWWWWWWWW.....",
    "WWWWWWWWW.....",
];

pub fn paper_pencil(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2) {
    pixels(geo, aspect, ctr, half, &PAPER_PENCIL, |ch| match ch {
        'W' => Some([0.95, 0.94, 0.90, 1.0]),
        'l' => Some([0.55, 0.65, 0.82, 1.0]),
        'P' => Some([0.95, 0.55, 0.60, 1.0]),
        'M' => Some([0.72, 0.74, 0.76, 1.0]),
        'Y' => Some([1.00, 0.82, 0.20, 1.0]),
        'y' => Some([0.85, 0.62, 0.10, 1.0]),
        'T' => Some([0.90, 0.72, 0.50, 1.0]),
        'G' => Some([0.25, 0.25, 0.28, 1.0]),
        _ => None,
    });
}

// roadmap: find the picture (user, session 3: the locator "should read as
// 'look at disk'", no words). The floppy (the file), a little smaller and to
// the lower left; over its upper right a magnifying glass, the glass itself
// clear with a faint blue sheen so the disk shows through it, a bright rim
// and a glint, its handle running off to the lower right.
pub fn look_at_disk(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2) {
    let u = half.x.min(half.y);
    floppy(geo, aspect, ctr.add(Vec2::new(-0.14 * u, -0.06 * u)), half.scale(0.72));
    let c = ctr.add(Vec2::new(0.12 * u, 0.16 * u));
    let r = 0.40 * u;
    let d = Vec2::new(std::f32::consts::FRAC_1_SQRT_2, -std::f32::consts::FRAC_1_SQRT_2);
    bar(geo, aspect, c.add(d.scale(r * 0.95)), c.add(d.scale(r + 0.5 * u)), 0.18 * u, [0.45, 0.30, 0.17, 1.0]); // the handle
    let rim: Vec<Vec2> = (0..=24).map(|k| { let a = k as f32 / 24.0 * 2.0 * PI; c.add(Vec2::new(r * a.cos(), r * a.sin())) }).collect();
    for k in 0..24 { bar(geo, aspect, rim[k], rim[k + 1], 0.1 * u, C_LINE); }   // the rim (the glass inside left clear)
    circle(geo, aspect, c, 0.92 * r, [0.55, 0.70, 0.95, 0.22]);                  // a faint sheen
    bar(geo, aspect, c.add(Vec2::new(-0.55 * r, 0.25 * r)), c.add(Vec2::new(-0.25 * r, 0.55 * r)), 0.07 * u, [1.0, 1.0, 1.0, 0.8]); // a glint
}

// ---- the setting columns: each column's "less" (top key), "now" (home key) and
// "more" (bottom key) are one picture drawn at t = 0, the current value, and 1,
// so the home key is the meter too (user, session 3: "tidy explanatory glyphs
// galore") ----
const C_LINE: [f32; 4] = [0.84, 0.87, 0.94, 1.0];
const C_GOLD: [f32; 4] = [1.00, 0.84, 0.36, 1.0];
const C_PINE: [f32; 4] = [0.20, 0.50, 0.34, 1.0];
const C_TRUNK: [f32; 4] = [0.45, 0.30, 0.17, 1.0];
const C_SNOW_G: [f32; 4] = [0.78, 0.82, 0.90, 1.0];
const BAUBLES: [[f32; 4]; 4] = [[0.90, 0.30, 0.26, 1.0], [0.98, 0.78, 0.30, 1.0], [0.40, 0.62, 0.95, 1.0], [0.82, 0.42, 0.78, 1.0]];
const HATS: [[f32; 4]; 3] = [[0.86, 0.26, 0.24, 1.0], [0.24, 0.62, 0.36, 1.0], [0.36, 0.52, 0.88, 1.0]];
const C_FACE: [f32; 4] = [0.93, 0.78, 0.66, 1.0];

fn circle(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, c: Vec2, r: f32, color: [f32; 4]) {
    let ring: Vec<Vec2> = (0..20).map(|k| { let a = k as f32 / 20.0 * 2.0 * PI; c.add(Vec2::new(r * a.cos(), r * a.sin())) }).collect();
    blob(geo, aspect, &ring, color);
}
fn bar(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, a: Vec2, b: Vec2, w: f32, color: [f32; 4]) {
    let d = b.sub(a);
    let n = if d.len() > 1e-6 { d.scale(1.0 / d.len()).perp().scale(0.5 * w) } else { Vec2::new(0.0, 0.0) };
    tri_fan(geo, aspect, &[a.add(n), b.add(n), b.sub(n), a.sub(n)], color);
}

// roadmap: zoom. A magnifying glass, its lens bigger with t, and in the lens a
// little pine that grows with it (what zoom does: the stage drawn larger).
pub fn magnifier(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2, t: f32) {
    let u = half.x.min(half.y);
    let r = u * (0.30 + 0.22 * t);
    let c = ctr.add(Vec2::new(-0.12 * u, 0.12 * u));
    let d = Vec2::new(std::f32::consts::FRAC_1_SQRT_2, -std::f32::consts::FRAC_1_SQRT_2);
    bar(geo, aspect, c.add(d.scale(r * 0.95)), c.add(d.scale(r + 0.42 * u)), 0.16 * u, C_LINE);
    circle(geo, aspect, c, r, C_LINE);
    circle(geo, aspect, c, r * 0.80, [0.14, 0.18, 0.30, 1.0]);
    let h = r * (0.45 + 0.45 * t);
    tri_fan(geo, aspect, &[c.add(Vec2::new(0.0, 0.55 * h)), c.add(Vec2::new(-0.42 * h, -0.45 * h)), c.add(Vec2::new(0.42 * h, -0.45 * h))], C_PINE);
}

// roadmap: pan (user, session 3: "a camera than pans... a near black box plus
// a cylinder and a bit of trim that suggests pan speed"). A camera on a
// tripod: a near-black body, a lens cylinder pointing the way it pans (a pale
// glass end), a viewfinder bump; three tripod legs. At t = 0 that's all: held
// still. As t grows, a swing arrow arcs over its head, longer the faster, and
// speed streaks trail behind it, more and longer.
pub fn pan_camera(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2, t: f32) {
    const BODY: [f32; 4] = [0.014, 0.014, 0.018, 1.0]; // (linear light: 0.10 shows as mid-grey on screen)
    const BODY_EDGE: [f32; 4] = [0.36, 0.38, 0.44, 1.0];
    const GLASS: [f32; 4] = [0.55, 0.72, 0.92, 1.0];
    const LEG: [f32; 4] = [0.62, 0.64, 0.70, 1.0];
    let u = half.x.min(half.y);
    let c = ctr.add(Vec2::new(-0.08 * u, 0.02 * u));
    // tripod
    let head = c.add(Vec2::new(0.0, -0.22 * u));
    for dx in [-0.34f32, 0.0, 0.34] { bar(geo, aspect, head, Vec2::new(head.x + dx * u, ctr.y - 0.70 * u), 0.07 * u, LEG); }
    // body: an edge, then the near-black box; the viewfinder bump; the lens, its glass end
    let (bw, bh) = (0.34 * u, 0.22 * u);
    let quadr = |geo: &mut VertexBuffers<GpuVertex, u32>, m: Vec2, hw: f32, hh: f32, col: [f32; 4]| tri_fan(geo, aspect, &[m.add(Vec2::new(-hw, -hh)), m.add(Vec2::new(hw, -hh)), m.add(Vec2::new(hw, hh)), m.add(Vec2::new(-hw, hh))], col);
    quadr(geo, c, bw + 0.03 * u, bh + 0.03 * u, BODY_EDGE);
    quadr(geo, c, bw, bh, BODY);
    quadr(geo, c.add(Vec2::new(-0.12 * u, bh + 0.07 * u)), 0.10 * u, 0.07 * u, BODY);
    let lens = c.add(Vec2::new(bw + 0.16 * u, 0.0));
    quadr(geo, lens, 0.16 * u, 0.13 * u, BODY_EDGE);
    quadr(geo, lens.add(Vec2::new(-0.02 * u, 0.0)), 0.13 * u, 0.10 * u, BODY);
    let glass: Vec<Vec2> = (0..16).map(|k| { let a = k as f32 / 16.0 * 2.0 * PI; lens.add(Vec2::new(0.16 * u + 0.04 * u * a.cos(), 0.12 * u * a.sin())) }).collect();
    blob(geo, aspect, &glass, GLASS);
    if t < 0.08 { return; } // held still: no trim
    // the swing: an arc over its head, sweeping toward the lens, longer the faster; an arrowhead at its end
    let r = 0.62 * u;
    let (a0, a1) = (PI * 0.5 + 0.15, PI * 0.5 + 0.15 - (0.35 + 0.95 * t));
    let n = 10;
    let pts: Vec<Vec2> = (0..=n).map(|k| { let a = a0 + (a1 - a0) * k as f32 / n as f32; head.add(Vec2::new(r * a.cos(), r * a.sin())) }).collect();
    for w in pts.windows(2) { bar(geo, aspect, w[0], w[1], 0.07 * u, C_GOLD); }
    let tip = pts[n];
    let along = Vec2::new(a1.sin(), -a1.cos()); // the arc's direction of travel at its end (clockwise)
    let side = along.perp();
    tri_fan(geo, aspect, &[tip.add(along.scale(0.14 * u)), tip.add(side.scale(0.10 * u)), tip.sub(side.scale(0.10 * u))], C_GOLD);
    // speed streaks behind the body, more and longer the faster
    let lines = 1 + (t * 2.99) as usize;
    for k in 0..lines {
        let y = c.y + (k as f32 - 0.5 * (lines as f32 - 1.0)) * 0.13 * u;
        let x1 = c.x - bw - 0.08 * u;
        bar(geo, aspect, Vec2::new(x1 - (0.16 + 0.30 * t) * u, y), Vec2::new(x1, y), 0.045 * u, [C_LINE[0], C_LINE[1], C_LINE[2], 0.8]);
    }
}

// roadmap: an elf in brief: a cone hat, a round face, a rounded body, sized by
// height and girth (1 typical), the hat in its own colour.
fn wee_elf(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, foot: Vec2, u: f32, tall: f32, girth: f32, hat: [f32; 4]) {
    let h = u * tall;
    let bw = 0.18 * u * girth;
    let body = [foot.add(Vec2::new(-bw, 0.0)), foot.add(Vec2::new(bw, 0.0)), foot.add(Vec2::new(0.8 * bw, 0.55 * h)), foot.add(Vec2::new(-0.8 * bw, 0.55 * h))];
    tri_fan(geo, aspect, &body, hat);
    let head = foot.add(Vec2::new(0.0, 0.70 * h));
    circle(geo, aspect, head, 0.16 * u, C_FACE);
    tri_fan(geo, aspect, &[head.add(Vec2::new(-0.17 * u, 0.06 * u)), head.add(Vec2::new(0.17 * u, 0.06 * u)), head.add(Vec2::new(0.05 * u, 0.42 * u))], hat);
}

// roadmap: variety. Three elves side by side: at t = 0 the same height, girth
// and hat; as t grows they stray apart (one short and stout, one tall and
// thin, hats of three colours).
pub fn variety(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2, t: f32) {
    let u = half.x.min(half.y);
    let foot_y = ctr.y - 0.62 * u;
    let stray = [(-0.38, 0.45), (0.32, -0.42), (0.06, 0.12)];
    for (k, &(dt, dg)) in stray.iter().enumerate() {
        let x = ctr.x + (k as f32 - 1.0) * 0.52 * u;
        let hat = if t < 0.15 { HATS[0] } else { HATS[k] };
        wee_elf(geo, aspect, Vec2::new(x, foot_y), u * 0.95, 1.0 + dt * t * 1.2, 1.0 + dg * t * 1.3, hat);
    }
}

// roadmap: crowd. n wee heads with hats (n is the setting's count), packed in
// rows from the back, so the key shows how many will wander.
pub fn crowd(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2, n: usize) {
    let u = half.x.min(half.y);
    let per_row = if n <= 4 { n } else if n <= 8 { 4 } else { 5 };
    let rows = n.div_ceil(per_row);
    let r = 0.13 * u * if n > 8 { 0.8 } else { 1.0 };
    let (dx, dy) = (2.5 * r, 2.4 * r);
    let mut k = 0;
    for row in 0..rows {
        let in_row = (n - k).min(per_row);
        let y = ctr.y + 0.5 * dy * (rows as f32 - 1.0) - dy * row as f32 - 0.1 * u;
        for j in 0..in_row {
            let x = ctr.x + (j as f32 - 0.5 * (in_row as f32 - 1.0)) * dx + if row % 2 == 1 { 0.5 * r } else { 0.0 };
            let c = Vec2::new(x, y);
            circle(geo, aspect, c, r, C_FACE);
            tri_fan(geo, aspect, &[c.add(Vec2::new(-1.05 * r, 0.35 * r)), c.add(Vec2::new(1.05 * r, 0.35 * r)), c.add(Vec2::new(0.3 * r, 2.0 * r))], HATS[(k + row) % 3]);
            k += 1;
        }
    }
}

// roadmap: skill. A pine on a strip of snow, its baubles and star placed by t
// (user: "a tree with clumping or precision baubles"): each bauble eases from
// a clumped, lopsided spot (two of them fallen in the snow) to its place in an
// even pattern; the star from hanging off sideways to straight on top.
pub fn tree(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2, t: f32) {
    let u = half.x.min(half.y);
    let base = ctr.y - 0.62 * u;
    tri_fan(geo, aspect, &[Vec2::new(ctr.x - 0.85 * u, base - 0.05 * u), Vec2::new(ctr.x + 0.85 * u, base - 0.05 * u), Vec2::new(ctr.x + 0.85 * u, base - 0.14 * u), Vec2::new(ctr.x - 0.85 * u, base - 0.14 * u)], C_SNOW_G);
    bar(geo, aspect, Vec2::new(ctr.x, base - 0.05 * u), Vec2::new(ctr.x, base + 0.14 * u), 0.14 * u, C_TRUNK);
    let top = ctr.y + 0.62 * u;
    tri_fan(geo, aspect, &[Vec2::new(ctr.x, top), Vec2::new(ctr.x - 0.58 * u, base + 0.12 * u), Vec2::new(ctr.x + 0.58 * u, base + 0.12 * u)], C_PINE);
    // (where each would hang neatly, and where it ends up when hung hopelessly)
    let neat = [(0.0, 0.62), (-0.14, 0.36), (0.14, 0.36), (-0.26, 0.10), (0.0, 0.10), (0.26, 0.10), (-0.36, -0.15)];
    let messy = [(-0.20, 0.08), (-0.27, 0.0), (-0.16, -0.06), (-0.30, -0.18), (-0.36, 0.10), (0.48, -0.62), (0.62, -0.60)];
    let y0 = ctr.y - 0.2 * u;
    for (k, (n, m)) in neat.iter().zip(messy.iter()).enumerate() {
        let p = Vec2::new(m.0 + (n.0 - m.0) * t, m.1 + (n.1 - m.1) * t);
        circle(geo, aspect, Vec2::new(ctr.x + p.x * u, y0 + p.y * u * 0.9), 0.075 * u, BAUBLES[k % 4]);
    }
    // the star: straight on top at t = 1; hanging off to one side, tipped, at t = 0
    let sc = Vec2::new(ctr.x + (1.0 - t) * 0.22 * u, top - (1.0 - t) * 0.08 * u);
    let tilt = (1.0 - t) * 1.1;
    let pts: Vec<Vec2> = (0..10).map(|k| {
        let a = k as f32 / 10.0 * 2.0 * PI + tilt + PI / 2.0;
        let r = if k % 2 == 0 { 0.17 * u } else { 0.07 * u };
        sc.add(Vec2::new(r * a.cos(), r * a.sin()))
    }).collect();
    blob(geo, aspect, &pts, C_GOLD);
}

// roadmap: the editor key's wet paintbrush (user, session 3: "an Elf dolly and
// a wet paint brush should convey that idea"): a wooden handle running down
// to a silver ferrule and a tuft of bristles, slanted toward the dolly, wet
// red on the tip. `swing` (radians) turns the whole brush about the grip at
// the handle's top, as a wrist flicks it. `drip` in 0..1 is a drop's life:
// it swells on the tip, lets go, falls under gravity (distance ~ drip^2)
// and fades out low in the key; at rest (`drip` 0) it hangs just off the tip.
pub fn wet_brush(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2, swing: f32, drip: f32) {
    const WOOD: [f32; 4] = [0.66, 0.44, 0.24, 1.0];
    const FERRULE: [f32; 4] = [0.78, 0.80, 0.86, 1.0];
    const BRISTLE: [f32; 4] = [0.30, 0.22, 0.16, 1.0];
    const PAINT: [f32; 4] = [0.80, 0.04, 0.06, 1.0]; // linear: a proper wet red
    let u = half.x.min(half.y);
    let (sn, cs) = swing.sin_cos();
    let lean = Vec2::new(-0.42, -0.91); // down the handle, the tip leaning in toward the dolly it's painting
    let d = Vec2::new(lean.x * cs - lean.y * sn, lean.x * sn + lean.y * cs);
    let top = ctr.add(Vec2::new(0.30 * u, 0.78 * u)); // the grip: the flick's pivot
    let f0 = top.add(d.scale(0.78 * u));
    bar(geo, aspect, top, f0, 0.15 * u, WOOD);
    let f1 = f0.add(d.scale(0.20 * u));
    bar(geo, aspect, f0, f1, 0.20 * u, FERRULE);
    let side = d.perp();
    let tip = f1.add(d.scale(0.36 * u));
    tri_fan(geo, aspect, &[f1.add(side.scale(0.12 * u)), f1.sub(side.scale(0.12 * u)), tip.add(side.scale(0.02 * u))], BRISTLE);
    let wet = f1.add(d.scale(0.18 * u));
    tri_fan(geo, aspect, &[wet.add(side.scale(0.09 * u)), wet.sub(side.scale(0.09 * u)), tip.add(side.scale(0.02 * u))], PAINT);
    // the drop: swelling on the tip for the first fifth of its life, then falling
    let (r, fall) = if drip <= 0.0 { (0.07, 0.22) } else if drip < 0.2 { (0.03 + 0.2 * drip, 0.06) } else { let f = (drip - 0.2) / 0.8; (0.07, 0.06 + 0.95 * f * f) };
    let fade = if drip > 0.75 { 1.0 - (drip - 0.75) / 0.25 } else { 1.0 };
    let paint = [PAINT[0], PAINT[1], PAINT[2], PAINT[3] * fade];
    let drop = tip.add(Vec2::new(0.0, -fall * u));
    circle(geo, aspect, drop, r * u, paint);
    tri_fan(geo, aspect, &[drop.add(Vec2::new(-0.86 * r * u, 0.43 * r * u)), drop.add(Vec2::new(0.86 * r * u, 0.43 * r * u)), drop.add(Vec2::new(0.0, 2.2 * r * u))], paint);
}

/// A plain elf dolly (when there's no regular to show): the wee elf, hat and all.
pub fn dolly(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2) {
    let u = half.x.min(half.y);
    wee_elf(geo, aspect, Vec2::new(ctr.x, ctr.y - 0.62 * u), u * 1.2, 1.0, 1.0, HATS[0]);
}

// roadmap: the strings switch: a puppeteer's control, a wooden cross seen
// side-on, with three threads (hands and head) falling to a wee elf below.
// roadmap: P, the look (user, session 3: "two swatches of paper, one
// somewhat ahead & obscuring the one behind: one icecube and craft ... with
// that cut with a pinking shear fabric swatch look ... on click or key press
// they swap positions"). Two pinked swatches, each a rectangle whose edges
// zigzag (TEETH a side), turned a little: craft paper (tan, a few fibres) and
// ice cube (tiles in two pale blues, a glint). The look that's on sits in
// front, low left; the other peeks out behind, up right. A press swaps them
// over SWAP seconds (keybox passes how far along, 0..1): each slides out
// sideways and round to the other's place, the one coming forward passing
// over at the halfway mark, as two cards are shuffled.
const TEETH: usize = 7;
/// How long the swatches take to swap after a press (s).
pub const SWAP: f32 = 0.35;

/// A pinked swatch: its zigzag outline about `c`, `w` by `h`, turned `rot`, teeth `depth` deep.
fn pinked(c: Vec2, w: f32, h: f32, rot: f32, depth: f32) -> Vec<Vec2> {
    let corners = [Vec2::new(-w, -h), Vec2::new(w, -h), Vec2::new(w, h), Vec2::new(-w, h)];
    let mut ring = Vec::with_capacity(4 * 2 * TEETH);
    for k in 0..4 {
        let (a, b) = (corners[k], corners[(k + 1) % 4]);
        let along = b.sub(a);
        let len = along.len().max(1e-6);
        let inward = Vec2::new(-along.y / len, along.x / len); // the corners run anticlockwise: left is in
        for t in 0..2 * TEETH {
            let p = a.add(along.scale(t as f32 / (2 * TEETH) as f32));
            ring.push(if t % 2 == 1 { p.add(inward.scale(depth)) } else { p });
        }
    }
    ring.into_iter().map(|q| c.add(q.rot(rot))).collect()
}

/// The look key's picture: craft paper and ice cube swatches, `look` (draw::look) in front;
/// `swap`: how far through the swap since the last press (0..1; 1 at rest).
pub fn look_swatches(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2, look: u32, swap: f32) {
    let m = half.x.min(half.y);
    let (w, h) = (0.42 * m, 0.50 * m);
    let depth = 0.07 * m;
    // the two places: in front (low left, turned a touch left) and behind (up right, turned right)
    let front = (ctr.add(Vec2::new(-0.16 * m, -0.12 * m)), -0.10f32);
    let back = (ctr.add(Vec2::new(0.20 * m, 0.16 * m)), 0.16f32);
    let p = swap.clamp(0.0, 1.0);
    let e = p * p * (3.0 - 2.0 * p);
    let out = (std::f32::consts::PI * p).sin() * 0.55 * m; // out to the side and back in
    // where a swatch is: the one that's on comes forward (from behind), the other goes back
    let place = |forward: bool| -> (Vec2, f32) {
        let (from, to, side) = if forward { (back, front, -1.0) } else { (front, back, 1.0) };
        let at = from.0.add(to.0.sub(from.0).scale(e)).add(Vec2::new(side * out, 0.0));
        (at, from.1 + (to.1 - from.1) * e)
    };
    let draw = |geo: &mut VertexBuffers<GpuVertex, u32>, which: u32, (at, rot): (Vec2, f32)| {
        blob(geo, aspect, &pinked(at, w + 0.02 * m, h + 0.02 * m, rot, depth), [0.16, 0.15, 0.17, 1.0]); // its edge
        let local = |x: f32, y: f32| at.add(Vec2::new(x * w, y * h).rot(rot));
        if which == crate::draw::look::PAPER {
            blob(geo, aspect, &pinked(at, w, h, rot, depth), [0.62, 0.52, 0.38, 1.0]);
            // a few fibres
            for &(x, y, len, tilt) in &[(-0.45f32, 0.35f32, 0.38f32, 0.2f32), (0.15, -0.2, 0.42, -0.15), (-0.2, -0.55, 0.3, 0.05), (0.35, 0.5, 0.26, 0.35)] {
                let a = local(x, y);
                let d = Vec2::new(len * w, 0.0).rot(rot + tilt);
                let n = Vec2::new(-d.y, d.x).scale(0.06 * m / d.len().max(1e-6));
                blob(geo, aspect, &[a, a.add(d), a.add(d).add(n), a.add(n)], [0.50, 0.41, 0.29, 1.0]);
            }
        } else {
            blob(geo, aspect, &pinked(at, w, h, rot, depth), [0.66, 0.76, 0.90, 1.0]);
            // ice-cube tiles, two blues, a little jostled
            for i in 0..3 {
                for j in 0..3 {
                    let (x, y) = (-0.55 + 0.55 * i as f32 + 0.06 * ((i * 3 + j) as f32 * 2.3).sin(), -0.55 + 0.55 * j as f32 + 0.06 * ((i + j * 3) as f32 * 1.7).cos());
                    let s = 0.2;
                    let col = if (i + j) % 2 == 0 { [0.80, 0.88, 0.96, 1.0] } else { [0.56, 0.66, 0.84, 1.0] };
                    blob(geo, aspect, &[local(x - s, y - s), local(x + s, y - s), local(x + s, y + s), local(x - s, y + s)], col);
                }
            }
            // a glint
            let g = local(-0.35, 0.45);
            let r = 0.32 * w;
            let star: Vec<Vec2> = (0..8).map(|k| { let a = k as f32 * std::f32::consts::FRAC_PI_4; let rr = if k % 2 == 0 { r } else { 0.25 * r }; g.add(Vec2::new(rr * a.cos(), rr * a.sin())) }).collect();
            blob(geo, aspect, &star, [1.0, 1.0, 1.0, 1.0]);
        }
    };
    let other = if look == crate::draw::look::PAPER { crate::draw::look::SHINE } else { crate::draw::look::PAPER };
    // the one going back is drawn first until the halfway mark, when the one coming forward passes over it
    if e < 0.5 {
        draw(geo, look, place(true));
        draw(geo, other, place(false));
    } else {
        draw(geo, other, place(false));
        draw(geo, look, place(true));
    }
}

// roadmap: [, the temperature (user, session 3: "a 'red mercury' thermometer and
// three temp settings (indicated by mercury line level)"). A glass tube on a
// round bulb, inked round; three ticks up its right side (polar, normal,
// warm); the mercury red from the bulb up to the tick of the setting. A press
// steps the setting round (normal, warm, polar), and the mercury runs from
// the old mark to the new over RISE seconds, eased (keybox passes how far
// along, 0..1), so warm to polar is a long drop.
/// How long the mercury takes to reach its new mark after a press (s).
pub const RISE: f32 = 0.45;

/// The temperature key's picture: `temp` (scene::temp, 0 polar .. 2 warm) and the swing since the last press (0..1; 1 at rest).
pub fn thermometer(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2, temp: u8, rise: f32) {
    let m = half.x.min(half.y);
    let ring = |c: Vec2, r: f32| -> Vec<Vec2> { (0..16).map(|k| { let a = k as f32 / 16.0 * std::f32::consts::TAU; c.add(Vec2::new(r * a.cos(), r * a.sin())) }).collect() };
    let rect = |x0: f32, y0: f32, x1: f32, y1: f32| vec![Vec2::new(x0, y0), Vec2::new(x1, y0), Vec2::new(x1, y1), Vec2::new(x0, y1)];
    let ink = [0.16, 0.15, 0.17, 1.0];
    let glass = [0.58, 0.62, 0.68, 1.0];
    let red = [0.61, 0.10, 0.09, 1.0];
    let x = ctr.x - 0.12 * m;
    let bulb = Vec2::new(x, ctr.y - 0.52 * m);
    let (rb, rt) = (0.22 * m, 0.085 * m); // the bulb's radius, the tube's half-width
    let (y0, top) = (bulb.y, ctr.y + 0.72 * m);
    // the glass, inked round
    let e = 0.035 * m;
    blob(geo, aspect, &ring(bulb, rb + e), ink);
    blob(geo, aspect, &rect(x - rt - e, y0, x + rt + e, top + e), ink);
    blob(geo, aspect, &ring(Vec2::new(x, top), rt + e), ink);
    blob(geo, aspect, &rect(x - rt, y0, x + rt, top), glass);
    blob(geo, aspect, &ring(Vec2::new(x, top), rt), glass);
    blob(geo, aspect, &ring(bulb, rb), glass);
    // the three marks: polar low on the tube, normal halfway, warm near the top
    let mark = |t: u8| bulb.y + rb + (top - bulb.y - rb) * [0.18f32, 0.50, 0.84][t.min(2) as usize];
    for t in 0..3u8 {
        let y = mark(t);
        let len = if t == 1 { 0.26 * m } else { 0.18 * m };
        blob(geo, aspect, &rect(x + rt + 0.07 * m, y - 0.03 * m, x + rt + 0.07 * m + len, y + 0.03 * m), [0.52, 0.55, 0.60, 1.0]);
    }
    // the mercury: from the last setting's mark to this one's (a press steps round by one)
    let was = (temp + 2) % 3;
    let p = rise.clamp(0.0, 1.0);
    let p = p * p * (3.0 - 2.0 * p);
    let level = mark(was) + (mark(temp) - mark(was)) * p;
    let w = 0.6 * rt;
    blob(geo, aspect, &ring(bulb, rb * 0.72), red);
    blob(geo, aspect, &rect(x - w, bulb.y, x + w, level), red);
    // a highlight on the bulb, up and to the left
    blob(geo, aspect, &ring(bulb.add(Vec2::new(-0.3 * rb, 0.3 * rb)), 0.16 * rb), [0.72, 0.42, 0.40, 1.0]);
}

// roadmap: ], looking up (user, session 3, Saturday: "glyph camera with view
// angle lines tilting up and zooming out vs static ahead"). The pan key's
// camera without its tripod (so the two don't read alike): an edged
// near-black box, a lens with a pale glass end. Its view is two pale lines
// fanning from the glass. Ahead: the camera level, the fan narrow (14
// degrees). Sky: the camera tipped up TILT_SKY, the fan wider (40 degrees),
// and between its lines, far out, a wisp of green aurora: what it's looking
// up at. A press swings from one to the other over TILT seconds, eased
// (keybox passes how far along, 0..1).
/// How long the camera takes to swing after a press (s).
pub const TILT: f32 = 0.45;
const TILT_SKY: f32 = 0.62; // radians the camera tips up to look at the sky

/// The look-up key's picture: `up` the setting (sky or ahead), `swing` since the last press (0..1; 1 at rest).
pub fn sky_camera(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2, up: bool, swing: f32) {
    const BODY: [f32; 4] = [0.014, 0.014, 0.018, 1.0];
    const BODY_EDGE: [f32; 4] = [0.36, 0.38, 0.44, 1.0];
    const GLASS: [f32; 4] = [0.55, 0.72, 0.92, 1.0];
    const VIEW: [f32; 4] = [0.60, 0.62, 0.68, 0.85];
    const WISP: [f32; 4] = [0.10, 0.52, 0.26, 1.0];
    let u = half.x.min(half.y);
    let p = swing.clamp(0.0, 1.0);
    let p = p * p * (3.0 - 2.0 * p);
    let k = if up { p } else { 1.0 - p }; // 0 ahead .. 1 sky
    let tilt = TILT_SKY * k;
    let spread = (7.0 + 13.0 * k).to_radians();
    let body = ctr.add(Vec2::new(-0.36 * u, -0.30 * u));
    let turn = |v: Vec2| Vec2::new(v.x * tilt.cos() - v.y * tilt.sin(), v.x * tilt.sin() + v.y * tilt.cos());
    let at = |x: f32, y: f32| body.add(turn(Vec2::new(x * u, y * u)));
    let quad = |geo: &mut VertexBuffers<GpuVertex, u32>, x0: f32, y0: f32, x1: f32, y1: f32, c: [f32; 4]| tri_fan(geo, aspect, &[at(x0, y0), at(x1, y0), at(x1, y1), at(x0, y1)], c);
    quad(geo, -0.27, -0.19, 0.27, 0.19, BODY_EDGE);
    quad(geo, -0.24, -0.16, 0.24, 0.16, BODY);
    quad(geo, -0.16, 0.16, 0.0, 0.26, BODY);
    quad(geo, 0.24, -0.12, 0.46, 0.12, BODY_EDGE);
    quad(geo, 0.24, -0.09, 0.43, 0.09, BODY);
    let glass = at(0.47, 0.0);
    circle(geo, aspect, glass, 0.07 * u, GLASS);
    // the view: two lines fanning out from the glass, along the camera's aim
    let reach = (0.66 + 0.10 * k) * u; // inside the cap at either aim
    for s in [-1.0f32, 1.0] {
        let a = tilt + s * spread;
        bar(geo, aspect, glass, glass.add(Vec2::new(a.cos() * reach, a.sin() * reach)), 0.045 * u, VIEW);
    }
    // what it's looking up at: a wisp of aurora between the lines, far out
    if k > 0.05 {
        let mid = glass.add(Vec2::new(tilt.cos() * 0.80 * reach, tilt.sin() * 0.80 * reach));
        let across = Vec2::new(-tilt.sin(), tilt.cos());
        let alpha = (k - 0.05) / 0.95;
        for j in -2..=2 {
            let foot = mid.add(across.scale(j as f32 * 0.075 * u)).add(Vec2::new(0.0, -0.04 * u * (j as f32 * 1.3).cos()));
            bar(geo, aspect, foot, foot.add(Vec2::new(0.0, (0.20 + 0.06 * (j as f32 * 2.1).sin().abs()) * u)), 0.055 * u, [WISP[0], WISP[1], WISP[2], alpha]);
        }
    }
}

pub fn strings(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2) {
    const WOOD: [f32; 4] = [0.66, 0.44, 0.24, 1.0];
    const THREAD: [f32; 4] = [0.86, 0.86, 0.80, 0.9];
    let u = half.x.min(half.y);
    let bar_y = ctr.y + 0.70 * u;
    bar(geo, aspect, Vec2::new(ctr.x - 0.55 * u, bar_y), Vec2::new(ctr.x + 0.55 * u, bar_y), 0.10 * u, WOOD);
    bar(geo, aspect, Vec2::new(ctr.x, bar_y + 0.16 * u), Vec2::new(ctr.x, bar_y - 0.16 * u), 0.09 * u, WOOD);
    let foot = Vec2::new(ctr.x, ctr.y - 0.85 * u);
    for (x0, x1, y1) in [(-0.50, -0.30, -0.05), (0.0, 0.0, 0.08), (0.50, 0.30, -0.05)] {
        bar(geo, aspect, Vec2::new(ctr.x + x0 * u, bar_y), Vec2::new(ctr.x + x1 * u, ctr.y + y1 * u), 0.025 * u, THREAD);
    }
    wee_elf(geo, aspect, foot, u * 0.95, 1.0, 1.0, HATS[1]);
}

// roadmap: a tiny keyboard (the designer's first breadcrumb: back to the
// keys): a dark slab and three rows of pale keys, the bottom row's middle a
// long space bar.
pub fn keyboard_mini(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2) {
    const SLAB: [f32; 4] = [0.02, 0.02, 0.03, 1.0];
    const KEY: [f32; 4] = [0.62, 0.66, 0.74, 1.0];
    let u = half.x.min(half.y);
    let (w, h) = (0.86 * u, 0.52 * u);
    bar(geo, aspect, ctr.add(Vec2::new(-w, 0.0)), ctr.add(Vec2::new(w, 0.0)), 2.0 * h, SLAB);
    let k = 0.105 * u;
    for row in 0..3 {
        let y = ctr.y + h * 0.58 - row as f32 * h * 0.58;
        if row == 2 {
            bar(geo, aspect, Vec2::new(ctr.x - 0.36 * u, y), Vec2::new(ctr.x + 0.36 * u, y), 1.6 * k, KEY);
            continue;
        }
        for col in 0..6 {
            let x = ctr.x - w + 0.20 * u + col as f32 * 0.29 * u + row as f32 * 0.07 * u;
            bar(geo, aspect, Vec2::new(x - 0.6 * k, y), Vec2::new(x + 0.6 * k, y), 1.6 * k, KEY);
        }
    }
}

// roadmap: the heart panel (temperament: mood, kindness, how hard things
// land): a plump heart from two discs and a point, warm red, with a small
// highlight on its upper left lobe.
pub fn heart(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2) {
    const RED: [f32; 4] = [0.72, 0.06, 0.10, 1.0];
    const SHINE: [f32; 4] = [0.95, 0.60, 0.62, 0.85];
    let u = half.x.min(half.y);
    let r = 0.36 * u;
    let (l, rt) = (ctr.add(Vec2::new(-0.33 * u, 0.22 * u)), ctr.add(Vec2::new(0.33 * u, 0.22 * u)));
    circle(geo, aspect, l, r, RED);
    circle(geo, aspect, rt, r, RED);
    tri_fan(geo, aspect, &[ctr.add(Vec2::new(-0.66 * u, 0.12 * u)), ctr.add(Vec2::new(0.66 * u, 0.12 * u)), ctr.add(Vec2::new(0.0, -0.78 * u))], RED);
    circle(geo, aspect, l.add(Vec2::new(-0.10 * u, 0.12 * u)), 0.09 * u, SHINE);
}

// roadmap: restore (back to the elf as saved): an arrow running most of the
// way round a circle counter-clockwise, its head at the end, the way an undo
// arrow curls back on itself. The arc is short bars; the head a triangle
// pointing along the arc's direction at its end.
pub fn restore(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2) {
    const INK: [f32; 4] = [0.62, 0.80, 0.94, 1.0];
    let u = half.x.min(half.y);
    let (r, w) = (0.56 * u, 0.17 * u);
    let (a0, a1) = (-0.30 * PI, 1.10 * PI); // from low right, round over the top, to the left: a wide gap for the head
    let n = 18;
    let at = |a: f32| ctr.add(Vec2::new(a.cos(), a.sin()).scale(r));
    for k in 0..n {
        let (s0, s1) = (a0 + (a1 - a0) * k as f32 / n as f32, a0 + (a1 - a0) * (k + 1) as f32 / n as f32);
        bar(geo, aspect, at(s0), at(s1), w, INK);
    }
    let tip = at(a1);
    let along = Vec2::new(-a1.sin(), a1.cos()); // counter-clockwise tangent
    let out = Vec2::new(a1.cos(), a1.sin());
    tri_fan(geo, aspect, &[tip.add(along.scale(0.46 * u)), tip.add(out.scale(0.36 * u)), tip.sub(out.scale(0.36 * u))], INK);
}

// roadmap: the dice (the loom's fresh-swatch roller): a cream die with soft
// corners, a little tipped, showing the face `rolls` lands on (one to six
// pips in the usual places), its tilt changing with each roll.
pub fn dice(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2, rolls: u64, _now: f32) {
    const BODY: [f32; 4] = [0.86, 0.84, 0.78, 1.0];
    const EDGE: [f32; 4] = [0.04, 0.04, 0.05, 1.0];
    const PIP: [f32; 4] = [0.60, 0.04, 0.06, 1.0];
    let u = half.x.min(half.y);
    let tilt = 0.18 * ((rolls % 5) as f32 - 2.0) / 2.0;
    let (s, c) = tilt.sin_cos();
    let at = |x: f32, y: f32| ctr.add(Vec2::new(x * c - y * s, x * s + y * c).scale(u));
    let ring = |r: f32| -> Vec<Vec2> {
        (0..20).map(|k| { let a = k as f32 / 20.0 * 2.0 * PI; let (sy, sx) = a.sin_cos(); let q = |t: f32| t.signum() * t.abs().powf(0.4); at(q(sx) * r, q(sy) * r) }).collect()
    };
    tri_fan(geo, aspect, &ring(0.86), EDGE);
    tri_fan(geo, aspect, &ring(0.78), BODY);
    let face = (rolls % 6) as usize + 1;
    let spots: &[(f32, f32)] = match face {
        1 => &[(0.0, 0.0)],
        2 => &[(-0.4, 0.4), (0.4, -0.4)],
        3 => &[(-0.42, 0.42), (0.0, 0.0), (0.42, -0.42)],
        4 => &[(-0.4, 0.4), (0.4, 0.4), (-0.4, -0.4), (0.4, -0.4)],
        5 => &[(-0.42, 0.42), (0.42, 0.42), (0.0, 0.0), (-0.42, -0.42), (0.42, -0.42)],
        _ => &[(-0.4, 0.45), (0.4, 0.45), (-0.4, 0.0), (0.4, 0.0), (-0.4, -0.45), (0.4, -0.45)],
    };
    for (x, y) in spots { circle(geo, aspect, at(*x, *y), 0.13 * u, PIP); }
}

// roadmap: wet paint (an elf with unsaved designer changes): the Tab brush's
// red drop, a round body with a point up, a little highlight, swelling and
// settling slowly as if not yet dry.
pub fn wet_drop(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, c: Vec2, r: f32, now: f32) {
    const PAINT: [f32; 4] = [0.80, 0.04, 0.06, 1.0];
    const INK: [f32; 4] = [0.04, 0.01, 0.01, 1.0];
    const SHINE: [f32; 4] = [1.0, 0.75, 0.75, 0.9];
    let r = r * (1.0 + 0.06 * (now * 2.2).sin());
    for (grow, col) in [(1.25, INK), (1.0, PAINT)] {
        let rr = r * grow;
        circle(geo, aspect, c, rr, col);
        tri_fan(geo, aspect, &[c.add(Vec2::new(-0.86 * rr, 0.45 * rr)), c.add(Vec2::new(0.86 * rr, 0.45 * rr)), c.add(Vec2::new(0.0, 2.1 * rr))], col);
    }
    circle(geo, aspect, c.add(Vec2::new(-0.35 * r, 0.25 * r)), 0.22 * r, SHINE);
}

pub const TWINKLE: f32 = 0.7; // seconds: the twinkle running along the Great Bear after a press

// roadmap: the Great Bear (user, session 3: "a 'great bear' constellation icon
// in pulp that pushed the screen idyl towards sacred"). The Big Dipper's
// seven stars, as they sit in Ursa Major (bowl to the left, handle curving
// off right): off, faint dots; on, lit, each with a glint, joined by fine
// lines. After a press a twinkle runs along them from the bowl to the
// handle's tip (`lit` 0..1 through it).
pub fn great_bear(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2, on: bool, lit: f32) {
    const STAR: [f32; 3] = [0.61, 0.57, 0.40]; // pale gold: stars, not grey dots
    const LINE: [f32; 4] = [0.36, 0.38, 0.50, 0.85];
    // Dubhe, Merak, Phecda, Megrez, Alioth, Mizar, Alkaid (a little stylized: the bowl squared to the cap)
    const DIPPER: [(f32, f32); 7] = [(-0.62, 0.20), (-0.60, -0.22), (-0.18, -0.30), (-0.14, 0.08), (0.18, 0.16), (0.42, 0.24), (0.70, 0.02)];
    let u = half.x.min(half.y);
    let at = |k: usize| ctr.add(Vec2::new(1.15 * DIPPER[k].0 * half.x.min(1.4 * u), 1.6 * DIPPER[k].1 * u)); // filling the key
    if on {
        for (a, b) in [(0, 1), (1, 2), (2, 3), (3, 0), (3, 4), (4, 5), (5, 6)] { bar(geo, aspect, at(a), at(b), 0.05 * u, LINE); }
    }
    for k in 0..7 {
        let run = (lit.clamp(0.0, 1.0) * 8.0 - k as f32).clamp(0.0, 1.0); // the twinkle reaching this star...
        let flare = if lit < 1.0 { (run * PI).sin() } else { 0.0 };     // ...flaring as it passes
        // (big enough to read at a small key size: user, session 3, it "reads as a blank key at first glance")
        let b = if on { 0.95 } else { 0.55 } + 0.1 * flare;
        let r = (if on { 0.13 } else { 0.1 } + 0.05 * flare) * u;
        circle(geo, aspect, at(k), r, [STAR[0] * b, STAR[1] * b, STAR[2] * b, 1.0]);
        if on {
            let g = (0.24 + 0.1 * flare) * u;
            bar(geo, aspect, at(k).sub(Vec2::new(g, 0.0)), at(k).add(Vec2::new(g, 0.0)), 0.03 * u, [STAR[0] * b, STAR[1] * b, STAR[2] * b, 0.7]);
            bar(geo, aspect, at(k).sub(Vec2::new(0.0, g)), at(k).add(Vec2::new(0.0, g)), 0.03 * u, [STAR[0] * b, STAR[1] * b, STAR[2] * b, 0.7]);
        }
    }
}

pub const FLICK: f32 = 0.5; // seconds: the bulb's flicker after a press

// roadmap: the bulb (user, session 3: a bulb "that runs dim or bright for
// 'this is a screen saver' and 'this is max contrast and brightness'"; "a
// wisp of smoke out rise from the bright bulb and we can ignore limits").
// A pear of glass (a circle, a narrowing neck), a screw base of three
// threads, a filament loop. Dim: the glass a dull amber, the filament a
// faint ember. Bright: the glass full warm white with a hot filament, and a
// wisp rising off its crown: puffs, each born at the top on its own beat,
// swaying wider and fading as it climbs, the next always on its way. After
// a press it flickers (`flick` 0..1 through it) before settling.
pub fn bulb(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2, bright: bool, flick: f32, now: f32) {
    const GLASS_DIM: [f32; 3] = [0.30, 0.26, 0.16];
    const GLASS_LIT: [f32; 3] = [1.0, 0.94, 0.72];
    const BASE: [f32; 4] = [0.42, 0.42, 0.40, 1.0];
    const THREAD: [f32; 4] = [0.22, 0.22, 0.21, 1.0];
    const SMOKE: [f32; 3] = [0.62, 0.62, 0.64];
    const PUFFS: usize = 5;   // in the wisp at once
    const RISE: f32 = 2.6;    // seconds each takes to climb out of sight
    let u = half.x.min(half.y);
    let flicker = if flick < 1.0 { 0.5 + 0.5 * (flick * 31.0).sin().signum() * (1.0 - flick) } else { 1.0 };
    let glow = if bright { flicker } else { 1.0 - 0.7 * (1.0 - flicker) };
    let glass = if bright { GLASS_LIT } else { GLASS_DIM };
    let c = ctr.add(Vec2::new(0.0, 0.05 * u));     // the globe's middle
    let r = 0.42 * u;
    let shade = |k: f32, a: f32| [glass[0] * k, glass[1] * k, glass[2] * k, a];
    if bright { circle(geo, aspect, c, r * 1.35, shade(0.5 * glow, 0.25)); } // a halo
    circle(geo, aspect, c, r, shade(if bright { glow } else { 1.0 }, 1.0));
    tri_fan(geo, aspect, &[c.add(Vec2::new(-0.78 * r, -0.6 * r)), c.add(Vec2::new(0.78 * r, -0.6 * r)), c.add(Vec2::new(0.42 * r, -1.25 * r)), c.add(Vec2::new(-0.42 * r, -1.25 * r))], shade(if bright { glow } else { 1.0 }, 1.0));
    // the filament: a little loop on two wires
    let hot = if bright { [1.0, 0.85 * glow, 0.4 * glow, 1.0] } else { [0.46, 0.20, 0.08, 1.0] };
    let wire = [0.30, 0.28, 0.24, 1.0];
    let (fl, fr) = (c.add(Vec2::new(-0.22 * r, -0.05 * r)), c.add(Vec2::new(0.22 * r, -0.05 * r)));
    bar(geo, aspect, c.add(Vec2::new(-0.18 * r, -1.2 * r)), fl, 0.05 * u, wire);
    bar(geo, aspect, c.add(Vec2::new(0.18 * r, -1.2 * r)), fr, 0.05 * u, wire);
    for k in 0..6 {
        let (a0, a1) = (PI * k as f32 / 6.0, PI * (k + 1) as f32 / 6.0);
        let p = |a: f32| c.add(Vec2::new(-0.22 * r * a.cos(), -0.05 * r + 0.28 * r * a.sin()));
        bar(geo, aspect, p(a0), p(a1), 0.06 * u, hot);
    }
    // the screw base: a collar and three threads, and the tip
    let top = c.y - 1.25 * r;
    for k in 0..4 {
        let y = top - (0.1 + 0.16 * k as f32) * r;
        let w = if k == 3 { 0.24 * r } else { 0.42 * r };
        bar(geo, aspect, Vec2::new(c.x - w, y), Vec2::new(c.x + w, y), 0.14 * r, if k % 2 == 0 { BASE } else { THREAD });
    }
    if !bright { return; }
    // the wisp: off the crown, each puff on its own beat, swaying out and fading as it climbs
    let crown = c.add(Vec2::new(0.0, 0.95 * r));
    for k in 0..PUFFS {
        let age = (now / RISE + k as f32 / PUFFS as f32).fract();
        let up = age * 0.62 * u;
        let sway = 0.16 * u * age * (now * 1.3 + 4.0 * age + k as f32).sin();
        let a = 0.55 * (1.0 - age) * (age * 6.0).min(1.0);
        circle(geo, aspect, crown.add(Vec2::new(sway, up)), (0.05 + 0.08 * age) * u, [SMOKE[0], SMOKE[1], SMOKE[2], a]);
    }
}

pub const LOOM: f32 = 0.45; // seconds: Pip's note looming up to you

const C_CLAY: [f32; 4] = [0.74, 0.40, 0.26, 1.0];   // Pip's coat
const C_CREAM: [f32; 4] = [0.94, 0.88, 0.74, 1.0];  // Pip's scarf, and its notes
const C_SCRIBBLE: [f32; 4] = [0.42, 0.38, 0.34, 0.9];

// roadmap: Pip (user, session 3: "a pip the elf pulp key with a note in hand
// that only looms near on click revealing the credits"). The note-keeper: a
// short elf in a clay coat and a cream scarf, its satchel at its hip, a folded
// note held up in one hand. Now and then (every few seconds, on the clock) it
// glances down at the note and back. With its note out (`lent`), the hand is
// empty: the note is the big one in front of you.
pub fn pip(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2, lent: bool, now: f32) {
    let u = half.x.min(half.y);
    let foot = ctr.add(Vec2::new(-0.12 * u, -0.78 * u));
    let h = 1.25 * u;
    let bw = 0.26 * u;
    let glance = (((now * 0.37).fract() * 6.0) - 5.0).clamp(0.0, 1.0); // the last sixth of each beat: a look at the note
    let glance = (glance * PI).sin();
    // legs, coat, satchel and its strap
    bar(geo, aspect, foot.add(Vec2::new(-0.1 * u, 0.0)), foot.add(Vec2::new(-0.1 * u, 0.25 * h)), 0.09 * u, [0.30, 0.24, 0.20, 1.0]);
    bar(geo, aspect, foot.add(Vec2::new(0.1 * u, 0.0)), foot.add(Vec2::new(0.1 * u, 0.25 * h)), 0.09 * u, [0.30, 0.24, 0.20, 1.0]);
    tri_fan(geo, aspect, &[foot.add(Vec2::new(-bw, 0.2 * h)), foot.add(Vec2::new(bw, 0.2 * h)), foot.add(Vec2::new(0.7 * bw, 0.62 * h)), foot.add(Vec2::new(-0.7 * bw, 0.62 * h))], C_CLAY);
    bar(geo, aspect, foot.add(Vec2::new(-0.6 * bw, 0.6 * h)), foot.add(Vec2::new(0.9 * bw, 0.3 * h)), 0.05 * u, [0.40, 0.28, 0.18, 1.0]);
    tri_fan(geo, aspect, &[foot.add(Vec2::new(0.75 * bw, 0.22 * h)), foot.add(Vec2::new(1.35 * bw, 0.22 * h)), foot.add(Vec2::new(1.35 * bw, 0.38 * h)), foot.add(Vec2::new(0.75 * bw, 0.38 * h))], [0.48, 0.32, 0.20, 1.0]);
    if !lent { // a note or two peeking from the satchel
        bar(geo, aspect, foot.add(Vec2::new(0.95 * bw, 0.36 * h)), foot.add(Vec2::new(1.05 * bw, 0.45 * h)), 0.06 * u, C_CREAM);
    }
    // head (tipping toward the note in a glance), scarf, hat
    let neck = foot.add(Vec2::new(0.0, 0.64 * h));
    let head = neck.add(Vec2::new(0.04 * u * glance, 0.14 * h - 0.03 * u * glance));
    circle(geo, aspect, head, 0.2 * u, C_FACE);
    bar(geo, aspect, neck.add(Vec2::new(-0.7 * bw, 0.0)), neck.add(Vec2::new(0.7 * bw, 0.0)), 0.1 * u, C_CREAM);
    bar(geo, aspect, neck.add(Vec2::new(-0.3 * bw, 0.0)), neck.add(Vec2::new(-0.45 * bw, -0.2 * h)), 0.08 * u, C_CREAM);
    tri_fan(geo, aspect, &[head.add(Vec2::new(-0.21 * u, 0.08 * u)), head.add(Vec2::new(0.21 * u, 0.08 * u)), head.add(Vec2::new(0.22 * u, 0.5 * u))], C_CLAY);
    circle(geo, aspect, head.add(Vec2::new(0.22 * u, 0.5 * u)), 0.05 * u, C_CREAM);
    circle(geo, aspect, head.add(Vec2::new(0.07 * u + 0.03 * u * glance, -0.02 * u - 0.03 * u * glance)), 0.025 * u, [0.15, 0.12, 0.10, 1.0]); // an eye, on the note when it glances
    // the arm held up, and the note in its hand
    let hand = foot.add(Vec2::new(1.25 * bw, 0.62 * h));
    bar(geo, aspect, foot.add(Vec2::new(0.6 * bw, 0.56 * h)), hand, 0.08 * u, C_CLAY);
    if !lent {
        let n = hand.add(Vec2::new(0.12 * u, 0.12 * u));
        tri_fan(geo, aspect, &[n.add(Vec2::new(-0.16 * u, -0.18 * u)), n.add(Vec2::new(0.16 * u, -0.14 * u)), n.add(Vec2::new(0.18 * u, 0.2 * u)), n.add(Vec2::new(-0.14 * u, 0.18 * u))], C_CREAM);
        for k in 0..3 { let y = 0.08 * u - 0.09 * u * k as f32; bar(geo, aspect, n.add(Vec2::new(-0.09 * u, y)), n.add(Vec2::new(0.09 * u, y + 0.01 * u)), 0.025 * u, C_SCRIBBLE); }
    }
}

// roadmap: Pip's note, looming (`k` 0..1: from Pip's key `from` to the middle
// of the board, growing, turning from its tilt in the hand to nearly square).
// A cream sheet with a folded corner, wordless lines of scribble (the words
// are in the credits file: the note says "there's more to read"), a little
// clay-coat Pip in its lower corner, and the look-at-disk glass in the other:
// another click on it opens the credits.
pub fn pip_note(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, from: Vec2, to: Vec2, size: Vec2, k: f32, now: f32) {
    let e = k * k * (3.0 - 2.0 * k);
    let c = from.add(to.sub(from).scale(e));
    let half = size.scale(0.08 + 0.92 * e);
    let rot = 0.35 * (1.0 - e) + 0.03 * (now * 0.8).sin() * e;
    let (sn, cs) = rot.sin_cos();
    let at = |x: f32, y: f32| { let (px, py) = (x * half.x, y * half.y); c.add(Vec2::new(px * cs - py * sn, px * sn + py * cs)) };
    tri_fan(geo, aspect, &[at(-0.97, -0.95), at(1.03, -0.95), at(1.03, 0.85), at(-0.97, 0.85)], [0.0, 0.0, 0.0, 0.35 * e]); // its shadow
    tri_fan(geo, aspect, &[at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 0.8), at(0.8, 1.0), at(-1.0, 1.0)], C_CREAM);
    tri_fan(geo, aspect, &[at(0.8, 1.0), at(1.0, 0.8), at(0.8, 0.8)], [0.80, 0.72, 0.58, 1.0]); // the folded corner
    if e < 0.5 { return; }
    let a = ((e - 0.5) * 2.0).min(1.0);
    let ink = [C_SCRIBBLE[0], C_SCRIBBLE[1], C_SCRIBBLE[2], C_SCRIBBLE[3] * a];
    let mut wob = 1u32;
    for line in 0..7 {
        let y = 0.72 - 0.2 * line as f32;
        let mut x = -0.82;
        let end = if line == 6 { 0.1 } else { 0.78 };
        while x < end {
            wob = wob.wrapping_mul(1664525).wrapping_add(1013904223);
            let w = 0.08 + 0.16 * ((wob >> 8) & 255) as f32 / 255.0;
            let x1 = (x + w).min(end);
            for s in 0..4 { // a word: a little wiggle
                let (t0, t1) = (x + (x1 - x) * s as f32 / 4.0, x + (x1 - x) * (s + 1) as f32 / 4.0);
                let j = |t: f32| 0.025 * (t * 61.0 + line as f32).sin();
                bar(geo, aspect, at(t0, y + j(t0)), at(t1, y + j(t1)), 0.012 * half.y.min(half.x * 1.6), ink);
            }
            x = x1 + 0.06;
        }
    }
    let small = Vec2::new(0.16 * half.x, 0.16 * half.y).scale(1.0);
    let s = Vec2::new(small.x.min(small.y), small.x.min(small.y));
    pip(geo, aspect, at(-0.78, -0.72), s, true, now);
    look_at_disk(geo, aspect, at(0.72, -0.72), s);
}

pub const PIP2_LOOP: f32 = 6.4; // four stops of the hand, 1.6 s each // seconds: Pip2's whole loop (hop, beckon, wait, glance, hop, beckon)

// roadmap: Pip2, Pip's twin and the tour guide (user, session 3: "Pip2 hops -
// signals come here - ... tapping his foot... then hops again to signal follow
// me on a tour"; "the foot tap and 'come here wave' could read as body
// language, looking at a wrist watch wouldn't"; "arm becomes come here (with
// elbow ...)"). Pip's colours swapped (a cream coat, a clay scarf) and a
// pennant on its hat's tip: a guide's flag, so it's never taken for Pip. A
// clock face fills the key behind it, its hours the yards (user: "the clock
// pointing at deer o'clock, bear o'clock, penguin o'clock and pip o'clock
// while the hand rotates might convey the idea"): Pip (the elves) at half
// past ten, a deer at half past one, a bear at half past four, a penguin at
// half past seven (the diagonals: Pip2 stands over six). The hand steps from
// one to the next, a quarter turn in 0.4 s every 1.6 s, and Pip2 hops as it
// arrives at Pip's and at the penguin's: the time is the clock's to tell, the
// round of yards its face's, the mood Pip2's.
//
// The loop, on the clock (`now` wrapped to PIP2_LOOP):
//   hop (0.0-0.6, the hand arriving at Pip's): up and down, knees tucked;
//   beckon (0.6-2.2): three come-heres: the right upper arm held out, its
//     forearm swept about 100 degrees from straight out to curled toward the
//     chest at the elbow, the mitten flicking back at the end of each curl,
//     the body leaning back with it;
//   wait (2.2-4.8): arms crossed (both forearms across the chest), the right
//     foot tapping, four taps; a glance over the shoulder the way it means to
//     go (3.4-4.1: the head turned, the eyes to the side);
//   hop (4.8-5.4, at the penguin's), and two more come-heres (5.4-6.4).
pub fn pip2(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2, now: f32) {
    const RIM: [f32; 4] = [0.36, 0.33, 0.29, 1.0];
    const FACE: [f32; 4] = [0.09, 0.12, 0.30, 1.0]; // navy (user: "the back of pip2's dial can be navy blue"): a night sky's
    const TICK: [f32; 4] = [0.46, 0.43, 0.38, 1.0];
    const HAND: [f32; 4] = [0.62, 0.58, 0.50, 1.0];
    const BOOT: [f32; 4] = [0.30, 0.24, 0.20, 1.0];
    const INK: [f32; 4] = [0.15, 0.12, 0.10, 1.0];
    const FLAG: [f32; 4] = [0.80, 0.30, 0.22, 1.0];
    const SLEEVE: [f32; 4] = [0.56, 0.46, 0.34, 1.0]; // darker than the coat: crossed arms must show across it
    let u = half.x.min(half.y);
    let t = now.rem_euclid(PIP2_LOOP);
    let ease = |x: f32| x * x * (3.0 - 2.0 * x);
    let span = |a: f32, b: f32| ((t - a) / (b - a)).clamp(0.0, 1.0);
    // the clock behind
    let cc = ctr.add(Vec2::new(0.0, 0.06 * u));
    let cr = 0.86 * u;
    circle(geo, aspect, cc, cr, RIM);
    circle(geo, aspect, cc, 0.9 * cr, FACE);
    // the yards for hours, on the diagonals: Pip (the elves), a deer, a bear, a penguin
    let hour = |k: usize| { let a = -PI / 4.0 + k as f32 * PI / 2.0; cc.add(Vec2::new(0.64 * cr * a.sin(), 0.64 * cr * a.cos())) };
    for k in 0..4 {
        let at = hour(k);
        let sz = 0.2 * u;
        match k {
            0 => pip(geo, aspect, at.add(Vec2::new(0.0, 0.04 * u)), Vec2::new(0.27 * u, 0.27 * u), false, now),
            _ => {
                let (e, c) = [(crate::emblem::Emblem::Deer, [0.72, 0.52, 0.34, 1.0]), (crate::emblem::Emblem::Bear, [0.94, 0.92, 0.86, 1.0]), (crate::emblem::Emblem::Penguin, [0.80, 0.84, 0.92, 1.0])][k - 1];
                e.draw(geo, aspect, &|q| Some(at.add(q.scale(sz))), c);
            }
        }
    }
    for k in 0..4 { let a = PI / 4.0 + k as f32 * PI / 2.0; bar(geo, aspect, cc.add(Vec2::new(0.8 * cr * a.sin(), 0.8 * cr * a.cos())), cc.add(Vec2::new(0.88 * cr * a.sin(), 0.88 * cr * a.cos())), 0.05 * u, TICK); } // quarter marks between
    // the hand: a quarter turn in 0.4 s, every 1.6 s, from Pip's hour round
    let step = (t / 1.6).floor();
    let ha = -PI / 4.0 + (step + ease(((t - 1.6 * step) / 0.4).min(1.0))) * PI / 2.0;
    bar(geo, aspect, cc, cc.add(Vec2::new(0.66 * cr * ha.sin(), 0.66 * cr * ha.cos())), 0.06 * u, HAND);
    circle(geo, aspect, cc, 0.06 * u, HAND);
    // the moves, from the clock
    let hop = |a: f32| { let k = span(a, a + 0.6); if k > 0.0 && k < 1.0 { 4.0 * k * (1.0 - k) } else { 0.0 } };
    let up = 0.3 * u * (hop(0.0) + hop(4.8));
    let tuck = hop(0.0) + hop(4.8);
    // beckons: in each window, n come-heres; c is 0 (out) .. 1 (curled), f the flick at the curl's end
    let beck = |a: f32, b: f32, n: f32| -> Option<(f32, f32)> {
        if t < a || t >= b { return None; }
        let p = (t - a) / (b - a) * n;
        let k = p.fract();
        let c = if k < 0.55 { ease(k / 0.55) } else { 1.0 - ease((k - 0.55) / 0.45) };
        let f = (1.0 - ((k - 0.5) / 0.12).abs()).max(0.0);
        Some((c, f))
    };
    let beckon = beck(0.6, 2.2, 3.0).or_else(|| beck(5.4, 6.4, 2.0));
    let crossed = (2.2..4.8).contains(&t);
    let tap = if crossed { ((t - 2.2) / 2.6 * 4.0 * TAU).sin().max(0.0) } else { 0.0 };
    let glance = ease(span(3.4, 3.6)) * (1.0 - ease(span(3.9, 4.1)));
    let lean = beckon.map_or(0.0, |(c, _)| 0.05 * c);
    // the body: feet on the clock's lower rim, a little left of middle (it means to go right)
    let u = 0.82 * u; // Pip2 a little smaller than the dial, so its hours show
    let foot = Vec2::new(ctr.x - 0.06 * u, ctr.y - 0.92 * u + up);
    let h = 1.08 * u;
    let bw = 0.2 * u;
    let tilt = |p: Vec2| Vec2::new(p.x - lean * (p.y - foot.y), p.y); // leaning back (away from us: to the left)
    for (side, lift) in [(-1.0f32, 0.0f32), (1.0, 0.09 * u * tap)] {
        let hip = foot.add(Vec2::new(0.08 * u * side, 0.28 * h));
        let knee_in = 0.08 * u * tuck * side;
        let toe = foot.add(Vec2::new(0.09 * u * side + knee_in, lift + 0.12 * u * tuck));
        bar(geo, aspect, tilt(hip), tilt(toe), 0.08 * u, BOOT);
        bar(geo, aspect, tilt(toe), tilt(toe.add(Vec2::new(0.06 * u * side.max(0.0) + 0.02 * u, 0.0))), 0.09 * u, BOOT);
    }
    tri_fan(geo, aspect, &[tilt(foot.add(Vec2::new(-bw, 0.24 * h))), tilt(foot.add(Vec2::new(bw, 0.24 * h))), tilt(foot.add(Vec2::new(0.72 * bw, 0.64 * h))), tilt(foot.add(Vec2::new(-0.72 * bw, 0.64 * h)))], C_CREAM);
    let neck = foot.add(Vec2::new(0.0, 0.64 * h));
    // arms: shoulder -> elbow -> mitten, two bars each
    let sh = |side: f32| foot.add(Vec2::new(0.68 * bw * side, 0.6 * h));
    let arm = |geo: &mut VertexBuffers<GpuVertex, u32>, s: Vec2, e: Vec2, m: Vec2| {
        bar(geo, aspect, tilt(s), tilt(e), 0.08 * u, SLEEVE);
        bar(geo, aspect, tilt(e), tilt(m), 0.075 * u, SLEEVE);
        circle(geo, aspect, tilt(m), 0.07 * u, C_CLAY);
    };
    if crossed {
        for side in [-1.0f32, 1.0] {
            let e = sh(side).add(Vec2::new(0.1 * u * side, -0.17 * h));
            let m = sh(-side).add(Vec2::new(0.1 * u * -side, -0.1 * h + 0.03 * u * side));
            arm(geo, sh(side), e, m);
        }
    } else {
        // the left: on its hip
        let s = sh(-1.0);
        arm(geo, s, s.add(Vec2::new(-0.16 * u, -0.14 * h)), foot.add(Vec2::new(-0.9 * bw, 0.36 * h)));
        // the right: out toward us, the forearm curling at the elbow (or hanging, mid-hop)
        let s = sh(1.0);
        match beckon {
            Some((c, f)) => {
                let e = s.add(Vec2::new(0.17 * u, -0.03 * u)); // the upper arm short: it points out toward us
                let a = (-20.0 + 160.0 * c).to_radians(); // the forearm from out and low, up and over, back toward the face
                let m = e.add(Vec2::new(0.25 * u * a.cos(), 0.25 * u * a.sin()));
                arm(geo, s, e, m);
                let flick = (a + 0.9 + 0.8 * f).sin_cos(); // the mitten's thumb, snapping back at the end of the curl
                circle(geo, aspect, tilt(m.add(Vec2::new(0.06 * u * flick.1, 0.06 * u * flick.0))), 0.035 * u, C_CLAY);
            }
            None => {
                let e = s.add(Vec2::new(0.14 * u, -0.12 * h + 0.1 * u * tuck));
                arm(geo, s, e, e.add(Vec2::new(0.1 * u, -0.1 * h + 0.12 * u * tuck)));
            }
        }
    }
    // head (turned over its shoulder in the glance), scarf, hat and its pennant
    let head = neck.add(Vec2::new(0.03 * u * glance, 0.14 * h));
    bar(geo, aspect, tilt(neck.add(Vec2::new(-0.7 * bw, 0.0))), tilt(neck.add(Vec2::new(0.7 * bw, 0.0))), 0.1 * u, C_CLAY);
    bar(geo, aspect, tilt(neck.add(Vec2::new(0.35 * bw, 0.0))), tilt(neck.add(Vec2::new(0.5 * bw, -0.2 * h))), 0.08 * u, C_CLAY);
    circle(geo, aspect, tilt(head), 0.2 * u, C_FACE);
    let look = 0.08 * u * glance; // the eyes to the side it means to go
    for side in [-1.0f32, 1.0] { circle(geo, aspect, tilt(head.add(Vec2::new(0.07 * u * side + look, 0.0))), 0.025 * u, INK); }
    let tip = head.add(Vec2::new(-0.15 * u, 0.44 * u));
    tri_fan(geo, aspect, &[tilt(head.add(Vec2::new(-0.21 * u, 0.08 * u))), tilt(head.add(Vec2::new(0.21 * u, 0.08 * u))), tilt(tip)], C_CLAY);
    let wave = 0.03 * u * (t * 9.0).sin();
    bar(geo, aspect, tilt(tip), tilt(tip.add(Vec2::new(0.0, 0.2 * u))), 0.025 * u, BOOT);
    tri_fan(geo, aspect, &[tilt(tip.add(Vec2::new(0.0, 0.2 * u))), tilt(tip.add(Vec2::new(0.22 * u, 0.15 * u + wave))), tilt(tip.add(Vec2::new(0.0, 0.08 * u)))], FLAG);
}

// roadmap: the yard key's faces (user, session 3: "one key that changes through
// several faces until Pip2"): which yard the main screen shows, in the
// settings' order: two elves chatting (a bubble of three dots between them),
// a penguin, a reindeer, a bear (their jersey pictures, big, in their own
// colours), the Great Bear's stars, and last Pip2 on its dial: the tour.
pub fn yard_face(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, half: Vec2, face: usize, now: f32) {
    let u = half.x.min(half.y);
    let beast = |geo: &mut VertexBuffers<GpuVertex, u32>, e: crate::emblem::Emblem, c: [f32; 4]| e.draw(geo, aspect, &|q| Some(ctr.add(q.scale(1.05 * u))), c);
    match face {
        0 => {
            let foot_y = ctr.y - 0.6 * u;
            wee_elf(geo, aspect, Vec2::new(ctr.x - 0.42 * u, foot_y), u * 0.9, 1.0, 1.0, HATS[0]);
            wee_elf(geo, aspect, Vec2::new(ctr.x + 0.42 * u, foot_y), u * 0.9, 0.9, 1.15, HATS[2]);
            let b = Vec2::new(ctr.x, ctr.y + 0.5 * u);
            circle(geo, aspect, b, 0.22 * u, [0.86, 0.84, 0.78, 0.9]);
            tri_fan(geo, aspect, &[b.add(Vec2::new(-0.06 * u, -0.18 * u)), b.add(Vec2::new(0.06 * u, -0.18 * u)), b.add(Vec2::new(-0.12 * u, -0.32 * u))], [0.86, 0.84, 0.78, 0.9]);
            for k in 0..3 { // the chat: its three dots taking turns
                let lift = 0.03 * u * ((now * 4.0 - k as f32 * 0.8).sin().max(0.0));
                circle(geo, aspect, b.add(Vec2::new((k as f32 - 1.0) * 0.1 * u, lift)), 0.035 * u, [0.3, 0.28, 0.26, 1.0]);
            }
        }
        1 => beast(geo, crate::emblem::Emblem::Penguin, [0.80, 0.84, 0.92, 1.0]),
        2 => beast(geo, crate::emblem::Emblem::Deer, [0.72, 0.52, 0.34, 1.0]),
        3 => beast(geo, crate::emblem::Emblem::Bear, [0.94, 0.92, 0.86, 1.0]),
        4 => great_bear(geo, aspect, ctr, half, true, 1.0),
        _ => pip2(geo, aspect, ctr, half, now),
    }
}
