// pulp::sitter — the yards' actors sitting for their portraits: the tuner's
// coin and glass, and the contact sheet's frames.
//
// Each species has a few SHOTS (session 4: "two poses, front (standing) and
// side" for penguins and bears; a pine trimmed and natural; side only for the
// fox, the muskox and the reindeer; one gift box; one den). Mirrors aren't shots: a
// part looks the same flipped. No coin: the tuner shows them side by side.
//
// A Sitter is one actor built for one shot, standing at a fixed spot in
// front of a plain camera, doing its thing in place (a waddle, a gallop, a
// dive) so its fabric can be seen moving with it. It's drawn fitted into a
// box on screen. The box it's fitted by is measured once, over a little of
// its action, so the actor doesn't breathe in and out with its own legs.

#![allow(dead_code)] // groundwork (session 4): the contact sheet uses it now; the tuner's coin and glass next

use crate::bear::{Bear, Stance};
use crate::camera::Camera;
use crate::deer::{Deer, RUN};
use crate::draw::{GpuVertex, VertexBuffers};
use crate::giftbox::{GiftBox, Inside};
use crate::guests::{Fox, Muskox};
use crate::livery::{PaintShop, Species};
use crate::penguin::Penguin;
use crate::pine::Pine;
use crate::sim::{Rng, Vec2};
use std::f32::consts::FRAC_PI_2;

/// One pose a species sits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shot { PenguinFront, PenguinSide, BearFront, BearSide, Reindeer, Muskox, FoxSide, PineDressed, PineBare, GiftBox, Den }

impl Shot {
    pub fn species(self) -> Species {
        match self {
            Shot::PenguinFront | Shot::PenguinSide => Species::Penguin,
            Shot::BearFront | Shot::BearSide => Species::Bear,
            Shot::Reindeer => Species::Reindeer,
            Shot::Muskox => Species::Muskox,
            Shot::FoxSide => Species::Fox,
            Shot::PineDressed | Shot::PineBare => Species::Pine,
            Shot::GiftBox => Species::GiftBox,
            Shot::Den => Species::Den,
        }
    }
}

/// A species' shots, the coin's order.
pub fn shots(s: Species) -> &'static [Shot] {
    match s {
        Species::Penguin => &[Shot::PenguinFront, Shot::PenguinSide],
        Species::Bear => &[Shot::BearFront, Shot::BearSide],
        Species::Reindeer => &[Shot::Reindeer],
        Species::Muskox => &[Shot::Muskox],
        Species::Fox => &[Shot::FoxSide],
        Species::Pine => &[Shot::PineDressed, Shot::PineBare],
        Species::GiftBox => &[Shot::GiftBox],
        Species::Den => &[Shot::Den],
    }
}

enum Actor { Penguin(Penguin), Bear(Bear), Deer(Deer), Muskox(Muskox), Fox(Fox), Pine(Pine), GiftBox(GiftBox), Den }

/// Where every sitter stands: in front of the camera, as the designer's elves do.
const SPOT: Vec2 = Vec2 { x: 0.0, y: 4.0 };
/// Seconds of its action the fitting box is measured over, and how often.
const MEASURE: f32 = 2.4;
const MEASURE_DT: f32 = 0.08;
/// Room left round the measured box (a share of its size).
const PAD: f32 = 0.06;

pub struct Sitter {
    actor: Actor,
    clock: f32,
    lo: Vec2, // the box it's fitted by (sim units, as drawn at SPOT)
    hi: Vec2,
}

impl Sitter {
    // roadmap: build the actor for its shot from a fixed seed (the same
    // portrait every time), set its pose and its action in place, let a pose
    // that turns by paper flop settle, then measure the box it fills over
    // MEASURE seconds of that action: the union of every frame's bounds,
    // padded. Drawing then fits that one box, so nothing pokes out and
    // nothing breathes.
    pub fn new(shot: Shot) -> Sitter {
        let mut rng = Rng::new(0x5177_E4);
        let actor = match shot {
            Shot::PenguinFront | Shot::PenguinSide => {
                let mut p = Penguin::new(1, SPOT, &mut rng);
                p.tilt = 0.0;
                p.tilt_to = 0.0;
                p.yaw = if shot == Shot::PenguinSide { FRAC_PI_2 } else { 0.0 };
                p.speed = 0.35; // a waddle in place
                Actor::Penguin(p)
            }
            Shot::BearFront | Shot::BearSide => {
                let mut b = Bear::new(2, SPOT, &mut rng);
                if shot == Shot::BearFront { b.stance = Stance::Standing; } else { b.yaw = FRAC_PI_2; b.speed = 0.5; }
                Actor::Bear(b)
            }
            Shot::Reindeer => {
                let mut d = Deer::new(3, SPOT, 1.0, false, &mut rng);
                d.goggles = true; // the aviator's: so the lenses and strap can be chosen
                d.speed = 0.5 * RUN;
                Actor::Deer(d)
            }
            Shot::Muskox => { let mut m = Muskox::new(SPOT, 1.0, 1.0, 0.0); m.speed = 0.5; Actor::Muskox(m) }
            Shot::FoxSide => { let mut f = Fox::new(SPOT, 1.0, 0.0); f.speed = 0.8; Actor::Fox(f) }
            Shot::PineDressed | Shot::PineBare => {
                let mut p = Pine::for_portrait(0x7EE5, SPOT.x, SPOT.y);
                if shot == Shot::PineDressed { p.trim(); }
                Actor::Pine(p)
            }
            // a box seen from a little above and to one side (its top and a side face show, as under a tree)
            Shot::GiftBox => Actor::GiftBox(GiftBox::new(4, Vec2::new(SPOT.x + 0.35, SPOT.y), -0.6, Inside::Empty, None, &mut rng)),
            Shot::Den => Actor::Den, // (empty: the bears go in and out of it on the green)
        };
        let mut s = Sitter { actor, clock: 0.0, lo: Vec2::new(-0.5, -0.5), hi: Vec2::new(0.5, 0.5) };
        for _ in 0..20 { s.step(0.1); } // a paper turn (or getting up) settles
        let mut scratch = VertexBuffers::new();
        let (mut lo, mut hi) = (Vec2::new(f32::MAX, f32::MAX), Vec2::new(f32::MIN, f32::MIN));
        for _ in 0..(MEASURE / MEASURE_DT) as usize {
            scratch.vertices.clear();
            scratch.indices.clear();
            s.raw(&mut scratch, PaintShop::stock_ref()); // the box is the body's, whatever it wears
            for v in &scratch.vertices { lo = Vec2::new(lo.x.min(v.pos[0]), lo.y.min(v.pos[1])); hi = Vec2::new(hi.x.max(v.pos[0]), hi.y.max(v.pos[1])); }
            s.step(MEASURE_DT);
        }
        if lo.x < hi.x && lo.y < hi.y {
            let pad = hi.sub(lo).scale(PAD);
            s.lo = lo.sub(pad);
            s.hi = hi.add(pad);
        }
        s
    }

    /// What this sitter rolled for a part that each one rolls for itself (its pine's green, its box's paper and
    /// print): what the tuner shows for that part until the species is finished.
    pub fn rolled(&self, k: u8) -> Option<[f32; 3]> {
        use crate::livery::{GiftBoxPart, PinePart};
        match &self.actor {
            Actor::Pine(p) if k == PinePart::Needles as u8 => Some(p.green),
            Actor::GiftBox(g) if k == GiftBoxPart::Paper as u8 => Some(g.paper),
            Actor::GiftBox(g) if k == GiftBoxPart::Print as u8 => Some(g.print),
            _ => None,
        }
    }

    /// Its action, in place: the body's own step, its spot held.
    pub fn step(&mut self, dt: f32) {
        self.clock += dt;
        match &mut self.actor {
            Actor::Penguin(p) => { p.step(dt); p.at = SPOT; }
            Actor::Bear(b) => { b.step(dt); b.at = SPOT; }
            Actor::Deer(d) => { d.step(dt); d.at = SPOT; }
            Actor::Muskox(m) => { m.step(dt); m.at = SPOT; }
            Actor::Fox(f) => { f.step(dt); f.at = SPOT; }
            Actor::Pine(_) | Actor::GiftBox(_) | Actor::Den => {}
        }
    }

    /// Drawn where it stands, at aspect 1 (sim units = clip units), unfitted.
    fn raw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, shop: &PaintShop) {
        let cam = Camera::new(1.0, 0.0);
        match &self.actor {
            Actor::Penguin(p) => p.draw(geo, &cam, 1.0, shop),
            Actor::Bear(b) => b.draw(geo, &cam, 1.0, shop),
            Actor::Deer(d) => d.draw(geo, &cam, 1.0, shop),
            Actor::Muskox(m) => m.draw(geo, &cam, 1.0, shop),
            Actor::Fox(f) => f.draw(geo, &cam, 1.0, shop),
            // the trimmed tree without frost, the natural one with polar frost (so the hoarfrost's chip has
            // something to show; since session 4's morning the frost lies over the needles' cloth, not instead of it)
            Actor::Pine(p) => p.draw(geo, &cam, 1.0, self.clock, 0.3 * (0.4 * self.clock).sin(), false, p.star.is_none(), shop),
            Actor::GiftBox(g) => g.draw(geo, &cam, 1.0, self.clock, None, shop),
            Actor::Den => crate::bear::draw_den(geo, &cam, 1.0, SPOT, 0.0, shop),
        }
    }

    // roadmap: draw it as it stands, then map every new vertex from its
    // measured box into `size` round `ctr` (sim units of a screen of aspect
    // `a`), one scale for both axes so nothing is squashed. Returns the
    // box's corners on screen.
    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, a: f32, ctr: Vec2, size: Vec2, shop: &PaintShop) -> (Vec2, Vec2) {
        let start = geo.vertices.len();
        self.raw(geo, shop);
        crate::draw::set_face(geo, start, crate::draw::face::NONE, false); // the menus never shine: the look is the scene's
        let span = self.hi.sub(self.lo);
        let k = (size.x / span.x.max(1e-4)).min(size.y / span.y.max(1e-4));
        let mid = self.lo.add(self.hi).scale(0.5);
        for v in &mut geo.vertices[start..] {
            v.pos = [(ctr.x + (v.pos[0] - mid.x) * k) / a, ctr.y + (v.pos[1] - mid.y) * k];
        }
        let half = span.scale(0.5 * k);
        (ctr.sub(half), ctr.add(half))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::livery::SPECIES;

    // roadmap: the contact sheet: every shot of every species in a grid of
    // frames, each a hairline box with its sitter fitted inside, after
    // MIRROR_T seconds of its action. Drawn by the mirror (the CPU
    // rasteriser) to out/sitters.png. Run by hand:
    // cargo test --release mirror_sitters -- --ignored --nocapture
    #[test]
    #[ignore]
    fn mirror_sitters() {
        use crate::mirror::{env_f, raster, save_png};
        let all: Vec<Shot> = SPECIES.iter().flat_map(|s| shots(*s).iter().copied()).collect();
        let (cols, w, h) = (6usize, 1440usize, 720usize);
        let rows = all.len().div_ceil(cols);
        let a = w as f32 / h as f32;
        let (cw, ch) = (2.0 * a / cols as f32, 2.0 / rows as f32);
        let mut geo = VertexBuffers::new();
        for (i, shot) in all.iter().enumerate() {
            let mut sit = Sitter::new(*shot);
            for _ in 0..(env_f("MIRROR_T", 0.0) / 0.05) as usize { sit.step(0.05); }
            let ctr = Vec2::new(-a + cw * (i % cols) as f32 + 0.5 * cw, 1.0 - ch * (i / cols) as f32 - 0.5 * ch);
            let (lo, hi) = sit.draw(&mut geo, a, ctr, Vec2::new(0.86 * cw, 0.86 * ch), PaintShop::stock_ref());
            let edge = [0.26, 0.32, 0.40, 1.0];
            let t = 0.003;
            for (p, q) in [(lo, Vec2::new(hi.x, lo.y)), (Vec2::new(hi.x, lo.y), hi), (hi, Vec2::new(lo.x, hi.y)), (Vec2::new(lo.x, hi.y), lo)] {
                let (mn, mx) = (Vec2::new(p.x.min(q.x) - t, p.y.min(q.y) - t), Vec2::new(p.x.max(q.x) + t, p.y.max(q.y) + t));
                let n = geo.vertices.len() as u32;
                for c in [mn, Vec2::new(mx.x, mn.y), mx, Vec2::new(mn.x, mx.y)] { geo.vertices.push(GpuVertex::flat([c.x / a, c.y], edge)); }
                geo.indices.extend_from_slice(&[n, n + 1, n + 2, n, n + 2, n + 3]);
            }
        }
        std::fs::create_dir_all("out").unwrap();
        save_png("out/sitters.png", &raster(&geo, w, h, 2, crate::gpu::CLEAR_RGB), w, h).unwrap();
        eprintln!("out/sitters.png: {} shots", all.len());
    }

    #[test]
    fn every_species_sits_for_its_shots_and_stays_inside_its_frame() {
        for s in SPECIES {
            assert!(!shots(s).is_empty(), "{s:?}");
            for &shot in shots(s) {
                assert_eq!(shot.species(), s);
                let mut sit = Sitter::new(shot);
                let (ctr, size) = (Vec2::new(0.2, -0.1), Vec2::new(0.6, 0.8));
                for frame in 0..40 {
                    let mut geo = VertexBuffers::new();
                    let (lo, hi) = sit.draw(&mut geo, 1.6, ctr, size, PaintShop::stock_ref());
                    assert!(geo.vertices.len() > 12, "{shot:?}: something drawn");
                    assert!(hi.x - lo.x <= size.x + 1e-4 && hi.y - lo.y <= size.y + 1e-4, "{shot:?}: fits its box");
                    for v in &geo.vertices {
                        let p = Vec2::new(v.pos[0] * 1.6, v.pos[1]);
                        assert!(p.x.is_finite() && p.y.is_finite());
                        // a little slack: the box was measured over most of the action, not every frame of it forever
                        let m = 0.1 * size.y;
                        assert!(p.x >= lo.x - m && p.x <= hi.x + m && p.y >= lo.y - m && p.y <= hi.y + m, "{shot:?} frame {frame}: a vertex at {p:?} outside {lo:?}..{hi:?}");
                    }
                    sit.step(0.05);
                }
            }
        }
    }
}
