// pulp::tailor — the designer's body screen: the elf's build and its card stock.
//
// (User, session 3: "lets do the body tuner next. It should be simple compared
// to everything else.") Five sliders down the tools panel, each with a picture
// at either end: height (a short and a tall elf), girth (trim and round), the
// scissors' wobble (a clean circle and a lumpy one), card stock (a limp strip
// and a crisp one) and how long a wobble rings (one that dies at once and one
// that rings on). Beside them the designer shows the elf walking in place, so
// what each does to the walk is seen as it's moved: tall elves stride longer,
// round ones waddle, floppy stock flops.
//
// A second tab, the WALK (user, session 3: "lets go with your thinking on the
// walk tab of the body screen"): the fourteen walk-style genes, two columns of
// sliders, each end a tiny stick figure (or mark) of that end: short and long
// strides, slow and quick steps, flat and bouncy, and so on. The same walker
// in the glass shows each as it's dragged.

use super::palette::{self, Slider};
use super::designer::Rect;
use crate::design::ElfDesign;
use crate::draw::{GpuVertex, VertexBuffers};
use crate::genome::{EG, ELF_GENES};
use crate::sim::Vec2;

const C_ICON: [f32; 4] = [0.80, 0.78, 0.72, 0.9];

/// The build tab's sliders, top to bottom, and the gene each moves.
pub const GENES: [EG; 5] = [EG::Height, EG::Girth, EG::Lumpy, EG::Snap, EG::Damp];
/// The walk tab's: two columns of seven, read down the left then the right.
pub const WALK: [EG; 14] = [EG::Stride, EG::Cadence, EG::Bounce, EG::Sway, EG::Line, EG::Counter, EG::ArmSwing,
    EG::Chin, EG::Regularity, EG::Poise, EG::Lean, EG::Drive, EG::Asym, EG::Catch];

#[derive(Default)]
pub struct Tailor { held: Option<usize>, pub walk: bool } // walk: the walk tab is showing (else the build)

impl Tailor {
    // roadmap: two tabs at the panel's top left (build: a little figure;
    // walk: a pair of footprints), the one showing lit. Under them, the tab's
    // sliders: the build's five down one column in the middle; the walk's
    // fourteen in two columns of seven. Each track leaves room at either end
    // for its pictures.
    fn tabs(&self, t: Rect) -> [Rect; 2] {
        let h = (0.05f32).min(0.07 * t.h.y);
        let (x0, y1) = (t.c.x - t.h.x + 0.03, t.c.y + t.h.y - 0.03);
        std::array::from_fn(|k| Rect { c: Vec2::new(x0 + h + k as f32 * 2.6 * h, y1 - h), h: Vec2::new(1.1 * h, h) })
    }

    fn genes(&self) -> &'static [EG] { if self.walk { &WALK } else { &GENES } }

    fn sliders(&self, t: Rect) -> Vec<Slider> {
        let pad = 0.03;
        let (x0, x1) = (t.c.x - t.h.x + pad, t.c.x + t.h.x - pad);
        let w = x1 - x0;
        let tab = self.tabs(t)[0];
        let top = tab.c.y - tab.h.y - pad;
        let bot = t.c.y - t.h.y + pad;
        if !self.walk {
            let pitch = (top - bot) / GENES.len() as f32;
            return (0..GENES.len()).map(|k| Slider { c: Vec2::new(t.c.x, top - pitch * (k as f32 + 0.5)), half: 0.32 * w }).collect();
        }
        let pitch = (top - bot) / 7.0;
        (0..WALK.len()).map(|k| {
            let (col, row) = (k / 7, k % 7);
            Slider { c: Vec2::new(x0 + w * (0.25 + 0.5 * col as f32), top - pitch * (row as f32 + 0.5)), half: 0.135 * w }
        }).collect()
    }

    /// The size of a slider's end pictures.
    fn icon_size(&self, t: Rect) -> f32 {
        let rows = if self.walk { 7.0 } else { GENES.len() as f32 };
        ((2.0 * t.h.y) / rows * 0.28).min(if self.walk { 0.035 } else { 0.06 })
    }

    /// A press on the tools panel: a slider is taken and set where pressed. Whether taken, and the elf.
    pub fn grab(&mut self, p: Vec2, t: Rect, d: &ElfDesign) -> (bool, Option<ElfDesign>) {
        if let Some(k) = self.tabs(t).iter().position(|r| r.has(p)) { self.walk = k == 1; return (true, None); }
        let sl = self.sliders(t);
        let reach = if self.walk { 0.035 } else { 0.06 };
        let Some(k) = sl.iter().position(|s| (p.y - s.c.y).abs() <= reach && (p.x - s.c.x).abs() <= s.half + 0.03) else { return (false, None) };
        self.held = Some(k);
        (true, Self::turn(self.genes()[k], p, &sl[k], d))
    }

    pub fn drag(&mut self, p: Vec2, t: Rect, d: &ElfDesign) -> Option<ElfDesign> {
        let k = self.held?;
        Self::turn(self.genes()[k], p, &self.sliders(t)[k], d)
    }

    pub fn let_go(&mut self) { self.held = None; }
    pub fn holding(&self) -> bool { self.held.is_some() }

    fn turn(gene: EG, p: Vec2, s: &Slider, d: &ElfDesign) -> Option<ElfDesign> {
        let g = &ELF_GENES[gene as usize];
        let t = ((p.x - (s.c.x - s.half)) / (2.0 * s.half)).clamp(0.0, 1.0);
        let mut e = d.clone();
        e.genome.set_index(gene as usize, g.lo + (g.hi - g.lo) * t);
        Some(e)
    }

    /// The sliders, each at the elf's value with its home notched, a picture at either end.
    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, a: f32, t: Rect, d: &ElfDesign) {
        for (k, r) in self.tabs(t).iter().enumerate() {
            let on = (k == 1) == self.walk;
            super::keybox::rounded(geo, a, r.c, r.h, r.h.y * 0.3, if on { [1.00, 0.66, 0.18, 1.0] } else { [0.30, 0.34, 0.44, 0.95] });
            super::keybox::rounded(geo, a, r.c, r.h.scale(0.86), r.h.y * 0.25, [0.04, 0.05, 0.09, 0.92]);
            if k == 0 { icon(geo, a, EG::Height, 0.6, r.c, 0.7 * r.h.y) } else { footprints(geo, a, r.c, 0.7 * r.h.y) }
        }
        let e = self.icon_size(t);
        for (k, s) in self.sliders(t).iter().enumerate() {
            let gene = self.genes()[k];
            let g = &ELF_GENES[gene as usize];
            let share = |v: f32| (v - g.lo) / (g.hi - g.lo);
            s.draw(geo, a, share(d.genome.get(gene)), Some(share(g.home)), self.held == Some(k));
            icon(geo, a, gene, 0.0, Vec2::new(s.c.x - s.half - 2.0 * e, s.c.y), e);
            icon(geo, a, gene, 1.0, Vec2::new(s.c.x + s.half + 2.0 * e, s.c.y), e);
        }
    }
}

// roadmap: the end pictures, in paper ink. Build: height a little figure
// short or tall; girth trim or round; lumpy a clean circle or a wobbly one;
// snap (card stock) a strip drooping limp or standing straight; damp a wave
// ringing on or dying at once. Walk: mostly a stick figure posed at that
// end (legs close or striding; feet apart or crossing; arms down or
// swinging; head bowed or tipped back; slumped or puffed up; a dot where the
// walk is driven from, hips or shoulders; leaning to one side or the other;
// toppling, or catching itself with a step), or a mark (ticks for the beat,
// slow or quick; a path flat or bouncing; a line straight or swaying; dots
// wayward or even; a head riding a wave or gliding level; shoulder and hip
// bars square or twisted).
fn icon(geo: &mut VertexBuffers<GpuVertex, u32>, a: f32, gene: EG, end: f32, c: Vec2, e: f32) {
    let ink = C_ICON;
    let line = |geo: &mut VertexBuffers<GpuVertex, u32>, p: Vec2, q: Vec2, w: f32| palette::stroke(geo, a, p, q, w * e, ink);
    let path = |geo: &mut VertexBuffers<GpuVertex, u32>, f: &dyn Fn(f32) -> Vec2| {
        let n = 16;
        for j in 0..n { palette::stroke(geo, a, f(j as f32 / n as f32), f((j + 1) as f32 / n as f32), 0.2 * e, ink); }
    };
    match gene {
        EG::Height | EG::Girth => {
            let (tall, wide) = if gene == EG::Height { (end, 0.3) } else { (0.4, end) };
            let foot = c.sub(Vec2::new(0.0, e));
            let h = e * (1.1 + 0.9 * tall);
            line(geo, foot.add(Vec2::new(0.0, 0.25 * e)), foot.add(Vec2::new(0.0, h - 0.5 * e)), 0.35 + 0.55 * wide);
            palette::disk(geo, a, foot.add(Vec2::new(0.0, h - 0.1 * e)), 0.32 * e, ink);
        }
        EG::Lumpy => path(geo, &|u| {
            let t = std::f32::consts::TAU * u;
            let r = 0.8 * e * (1.0 + end * 0.22 * (3.0 * t).sin() + end * 0.12 * (5.0 * t + 1.0).sin());
            c.add(Vec2::new(t.cos(), t.sin()).scale(r))
        }),
        EG::Snap => {
            let base = c.sub(Vec2::new(0.0, e));
            path(geo, &|u| base.add(Vec2::new((1.0 - end) * 1.1 * e * u * u, 2.0 * e * u * (end + (1.0 - end) * (1.0 - 0.6 * u)))));
        }
        EG::Damp => path(geo, &|u| c.add(Vec2::new(-e + 2.0 * e * u, 0.8 * e * (u * 18.0).sin() * (-u * (0.5 + 6.0 * end)).exp()))),
        EG::Cadence => { let n = if end < 0.5 { 2 } else { 6 }; for j in 0..n { let x = c.x - e + 2.0 * e * (j as f32 + 0.5) / n as f32; line(geo, Vec2::new(x, c.y - 0.6 * e), Vec2::new(x, c.y + 0.6 * e), 0.22) } }
        EG::Bounce => path(geo, &|u| c.add(Vec2::new(-e + 2.0 * e * u, end * 0.7 * e * ((u * 3.0 * std::f32::consts::PI).sin().abs() - 0.5)))),
        EG::Sway => path(geo, &|u| c.add(Vec2::new(end * 0.6 * e * (u * 2.0 * std::f32::consts::TAU).sin(), -e + 2.0 * e * u))),
        EG::Regularity => {
            let jit = [0.0, 0.35, -0.2, 0.45, -0.1];
            for j in 0..5 { let x = c.x - e + 2.0 * e * j as f32 / 4.0 + (1.0 - end) * jit[j] * 0.5 * e; palette::disk(geo, a, Vec2::new(x, c.y + (1.0 - end) * jit[(j + 2) % 5] * e), 0.16 * e, ink) }
        }
        EG::Poise => {
            path(geo, &|u| c.add(Vec2::new(-e + 2.0 * e * u, -0.5 * e + (1.0 - end) * 0.45 * e * (u * 2.0 * std::f32::consts::TAU).sin())));
            palette::disk(geo, a, c.add(Vec2::new(0.0, 0.35 * e)), 0.3 * e, ink);
        }
        EG::Counter => {
            let tw = 0.5 * end;
            line(geo, c.add(Vec2::new(-0.8 * e, 0.5 * e - tw * e)), c.add(Vec2::new(0.8 * e, 0.5 * e + tw * e)), 0.25);
            line(geo, c.add(Vec2::new(-0.6 * e, -0.5 * e)), c.add(Vec2::new(0.6 * e, -0.5 * e)), 0.25);
        }
        _ => {
            // a stick figure posed at this end of the gene
            let mut f = Fig::default();
            match gene {
                EG::Stride => f.legs = 0.1 + 0.5 * end,
                EG::Line => { f.legs = if end < 0.5 { 0.35 } else { 0.0 }; f.cross = end >= 0.5 }
                EG::ArmSwing => f.arms = 0.15 + 0.85 * end,
                EG::Chin => f.chin = -1.0 + 2.0 * end,
                EG::Lean => f.lean = -0.35 + 0.7 * end,
                EG::Drive => f.dot = Some(end),
                EG::Asym => f.tip = -0.3 + 0.6 * end,
                EG::Catch => { f.tip = 0.45 * (1.0 - end); f.step = end >= 0.5 }
                _ => {}
            }
            f.draw(geo, a, c, e);
        }
    }
}

/// A stick figure for the walk's end pictures.
#[derive(Default)]
struct Fig { legs: f32, cross: bool, arms: f32, chin: f32, lean: f32, tip: f32, dot: Option<f32>, step: bool }

impl Fig {
    // roadmap: feet at the box's foot, hips a third up, the neck most of the
    // way: legs out from the hips by `legs` (or crossed), the body leaning
    // back by `lean` and the whole figure tipped by `tip`, arms out from the
    // shoulders by `arms`, the head nodded by `chin`; a dot at the hips (0)
    // or shoulders (1) where the walk is driven from; a forward foot if it's
    // catching itself.
    fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, a: f32, c: Vec2, e: f32) {
        let ink = C_ICON;
        let w = 0.22 * e;
        let rot = |v: Vec2| { let (s, k) = self.tip.sin_cos(); Vec2::new(v.x * k - v.y * s, v.x * s + v.y * k) };
        let foot = c.sub(Vec2::new(0.0, e));
        let at = |v: Vec2| foot.add(rot(v));
        let hips = Vec2::new(0.0, 0.8 * e);
        let neck = hips.add(Vec2::new(-self.lean * 0.6 * e, 0.75 * e));
        let (l, r) = if self.cross { (Vec2::new(0.25 * e, 0.0), Vec2::new(-0.25 * e, 0.0)) } else { (Vec2::new(-self.legs * e, 0.0), Vec2::new(self.legs * e, 0.0)) };
        palette::stroke(geo, a, at(hips), at(l), w, ink);
        palette::stroke(geo, a, at(hips), at(r), w, ink);
        if self.step { palette::stroke(geo, a, at(hips), at(Vec2::new(0.75 * e, 0.0)), w, ink); }
        palette::stroke(geo, a, at(hips), at(neck), w, ink);
        let arm = |s: f32| neck.add(Vec2::new(s * (0.15 + 0.55 * self.arms) * e, -(0.6 - 0.3 * self.arms) * e));
        palette::stroke(geo, a, at(neck.sub(Vec2::new(0.0, 0.1 * e))), at(arm(-1.0)), w, ink);
        palette::stroke(geo, a, at(neck.sub(Vec2::new(0.0, 0.1 * e))), at(arm(1.0)), w, ink);
        palette::disk(geo, a, at(neck.add(Vec2::new(0.12 * e * self.chin.abs(), 0.28 * e + 0.12 * e * self.chin))), 0.26 * e, ink);
        if let Some(d) = self.dot {
            palette::disk(geo, a, at(hips.add(neck.sub(hips).scale(d))), 0.2 * e, [1.00, 0.66, 0.18, 1.0]);
        }
    }
}

/// The walk tab's picture: a pair of footprints, one ahead of the other.
fn footprints(geo: &mut VertexBuffers<GpuVertex, u32>, a: f32, c: Vec2, e: f32) {
    for (dx, dy) in [(-0.35f32, -0.35f32), (0.35, 0.35)] {
        let p = c.add(Vec2::new(dx * e, dy * e));
        palette::disk(geo, a, p, 0.28 * e, C_ICON);
        palette::disk(geo, a, p.add(Vec2::new(0.0, 0.42 * e)), 0.16 * e, C_ICON);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_slider_on_both_tabs_moves_its_gene_end_to_end_and_fits_the_panel() {
        let d = ElfDesign::roll(5, 1.0);
        let t = Rect { c: Vec2::new(0.8, 0.0), h: Vec2::new(0.85, 0.75) };
        let mut tl = Tailor::default();
        for walk in [false, true] {
            if walk { let tab = tl.tabs(t)[1].c; tl.grab(tab, t, &d); assert!(tl.walk, "the footprints tab: the walk"); }
            let genes = tl.genes();
            assert_eq!(tl.sliders(t).len(), genes.len());
            for (k, s) in tl.sliders(t).iter().enumerate() {
                let g = &ELF_GENES[genes[k] as usize];
                let (_, lo) = tl.grab(s.point(0.0), t, &d);
                assert!((lo.unwrap().genome.get(genes[k]) - g.lo).abs() < 1e-4, "{}: low end", g.name);
                let hi = tl.drag(s.point(1.0), t, &d).unwrap();
                assert!((hi.genome.get(genes[k]) - g.hi).abs() < 1e-4, "{}: high end", g.name);
                tl.let_go();
                let e = tl.icon_size(t);
                assert!(s.c.x + s.half + 3.0 * e <= t.c.x + t.h.x + 1e-3 && s.c.x - s.half - 3.0 * e >= t.c.x - t.h.x - 1e-3, "{}: its pictures inside", g.name);
            }
        }
    }
}
