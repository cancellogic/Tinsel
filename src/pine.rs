// pine — pop-up book pines (user, session 2). Each pine is a hinged paper
// piece: it lies flat in the snow off stage and springs up, with a paper
// wobble, as the slow pan brings it in. It stays standing as it leaves
// (user: folding down reads as "blown down by wind"). Folded down the middle like a pop-up's V-fold (one half lit, one in
// shadow), stacked tiers with scalloped hems and snow along them, an ink rim
// like the elves', a trunk.
//
// The grove is grown from the land's seed in cells along x, a few rows deep,
// so a stretch of land always regrows the same pines: when the pan comes
// back, the landscape is freshly popped up again ("magically restored").
// Pines will be decorated, undecorated and burned (later); each has an id.

#![allow(dead_code)]

use crate::camera::Camera;
use crate::livery::{pack_fx, part_tag, PaintShop, Part, PinePart as P};
use crate::draw::{GpuVertex, VertexBuffers};
use crate::ground::{far_snow, haze, Ground};
use crate::sim::{Rng, Vec2};

pub const FLAT: f32 = 1.48;      // folded down: nearly flat on the snow, pointing up the slope
const VFOLD: f32 = 0.32;         // how far the V-fold's edges sit behind its crease (x the half-width)
const POP_K: f32 = 70.0;         // the hinge's spring (1/s^2)...
const POP_DAMP: f32 = 5.0;       // ...and its damping: about a quarter overshoot, a wobble, settled in a second
const POP_IN: f32 = 0.86;        // stands up once this far in from the screen's edge (share of the half-width), and stays up
const SHUNNED: f32 = 1.0 / 12.0; // pines the elves won't decorate, for reasons the viewer can't quite fathom
const LIT: f32 = 1.0;            // the V-fold's half facing the light (upper left)...
const SHADED: f32 = 0.74;        // ...and the half turned from it
// a pine's needles, snow, hoarfrost and trunk are its parts (livery.rs: PinePart, stock as they always were; the
// needles each tree's own roll of GREENS until someone finishes them)
// polar hoarfrost's ink (the pattern: draw::frost), a pale ice, under the cap
const GREENS: [[f32; 3]; 4] = [[0.020, 0.090, 0.050], [0.014, 0.072, 0.060], [0.030, 0.100, 0.040], [0.018, 0.060, 0.045]];

/// Depth rows of the grove: (near z, far z, cell width along x, chance a cell has a pine).
/// The first row is right by the camera, in front of the stage, and rare (user: a very occasional
/// partly blocked view of elf mayhem): about one every half hour at the home pan.
const ROWS: [(f32, f32, f32, f32); 5] = [(0.9, 1.3, 10.0, 0.5), (3.2, 5.5, 3.0, 0.50), (5.5, 9.0, 2.6, 0.60), (9.0, 14.0, 3.0, 0.65), (14.0, 24.0, 2.6, 0.80)];

pub const STAR: usize = 255; // the slot number of the top (bauble slots are 0 .. 2 x per side)
/// Bauble slots a side: 6 on the smallest pines .. 10 on the tallest by the stage (user: tied to tree size).
pub fn per_side(h: f32) -> usize { (2.5 + 2.6 * h).round().clamp(6.0, 10.0) as usize }

/// The star on top (its colour, and how crooked it went on: radians).
#[derive(Clone, Copy, Debug)]
pub struct Star { pub color: [f32; 3], pub tilt: f32 }

/// A scarf snagged across a pine: draped across the branches at height `ly` (in heights), a little askew.
#[derive(Clone, Debug)]
pub struct Garland { pub scarf: crate::wear::Garment, pub ly: f32, pub tilt: f32, pub wanted: bool } // wanted: its owner will try to get it back (user: not always)

/// A bauble on its way down (world height y; offsets from the pine's foot).
#[derive(Clone, Copy, Debug)]
pub struct Falling { pub dx: f32, pub y: f32, pub vy: f32, pub dz: f32, pub color: [f32; 3], bounced: bool }

/// A bauble on a pine (its colour, and where it actually ended up: in heights).
#[derive(Clone, Copy, Debug)]
pub struct Bauble { pub color: [f32; 3], pub at: Vec2 }

/// A fumbled bauble lying in the snow (offset from the pine's foot, world units).
#[derive(Clone, Copy, Debug)]
pub struct Fallen { pub dx: f32, pub dz: f32, pub color: [f32; 3] }

pub const BAUBLE_R: f32 = 0.045; // world units: about an elf's fist

#[derive(Clone, Debug)]
pub struct Pine {
    pub id: u64,
    pub x: f32,
    pub z: f32,
    pub h: f32,          // height (world units; an elf is about 1)
    pub base: f32,       // the land's height under it
    tiers: u8,
    seed: u64,
    pub green: [f32; 3],
    widths: Vec<f32>,    // each tier's half-width (x height)
    pub shunned: bool,   // the elves won't decorate it; nobody knows why
    pub deco: Vec<Option<Bauble>>,     // per_side baubles each side of the crease (left first, bottom up; then right)
    pub star: Option<Star>,            // the top (slot STAR): climbers by string; elf stacks and polar bears later
    pub falling: Vec<Falling>,         // baubles on their way down to the snow
    pub garlands: Vec<Garland>,        // scarves the wind snagged here (user: "lost scarf blown by wind into tree garland")
    loose: Vec<(usize, f32)>,          // hung badly: (slot, seconds until it lets go)
    top: f32,                          // the apex, in heights
    pub fallen: Vec<Fallen>,           // fumbled baubles in the snow at its foot
    slots: Vec<Vec2>,                  // where each bauble hangs (across, up: in heights)
    pub fold: f32,       // 0 standing .. FLAT folded down (a little below 0: wobbling past upright)
    vel: f32,
    pub up: bool,            // where it's headed
    pub downed: bool,        // knocked over (a bear's back scratch): it stays down till elves see to it
    pub mistletoe: bool,     // a sprig from a gift box (chats under it get soppy)
    pub tinsel: bool,        // silver swags from a gift box
    pub odd_star: bool,      // a weird star from a gift box, on top of whatever was there
    pub topper: Option<crate::wear::Garment>, // a bear's hat (or cap) left on top when it scratched its back here, wagging in the wind
    pub rock: f32,           // radians it's rocked about the foot of its trunk (a bear scratching its back on it; anyone brushing past)
    pub rock_vel: f32,       // ...and how fast: a spring, so a brushed pine swings back and settles
    brushed: f32,            // seconds till a brush can rock it again (one passer-by, one sway)
    pub narrow: f32,         // 1 open .. folded shut (its V closed to a strip, for feeding into a barrel)
    pub trimmed: bool,       // dressed in perfect trim (the penguins' yard: where the green's lost things end up)
    pub burn: Option<(f32, f32)>,  // dragged into a burn barrel: (its full height, 0..1 how far it's sunk into the flames)
    wait: f32,           // seconds before it answers a change (a grove pops one by one, not all at once)
}

pub struct Grove {
    seed: u64,
    pub pines: Vec<Pine>,
    pub ashes: Vec<u64>,     // pines burnt in a barrel: never grown again (user: "never seen again")
    started: bool,
    clock: f32,
}

fn cell_rng(seed: u64, row: usize, cell: i64) -> Rng {
    Rng::new(seed ^ 0x9_1AE5 ^ (row as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (cell as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F))
}

const ROCK_K: f32 = 28.0;     // the rock's spring: about 0.85 swings a second
const ROCK_C: f32 = 2.6;      // its damping: a quarter of critical, one swing back past upright and a little more
const BRUSH_AGAIN: f32 = 1.2; // seconds before a brushed pine can be brushed again

impl Pine {
    /// A pine for a portrait (the tuner's coin): the first that grows in the row by the stage from this seed,
    /// standing up, at x, z. (Most cells there grow one, so the search is short.)
    pub fn for_portrait(seed: u64, x: f32, z: f32) -> Pine {
        let mut p = (0..10_000).find_map(|cell| Pine::grow(seed, 0, cell)).expect("a pine grows within 10,000 cells");
        p.x = x;
        p.z = z;
        p.fold = 0.0;
        p.up = true;
        p.wait = 0.0;
        p
    }

    // roadmap: one pine from its cell's dice: where in the cell, how tall
    // (taller up the slope reads as hills of forest), how many tiers, each
    // tier's width tapering to the top with a little jitter, which green.
    fn grow(seed: u64, row: usize, cell: i64) -> Option<Pine> {
        let (z0, z1, w, chance) = ROWS[row];
        let mut r = cell_rng(seed, row, cell);
        if r.unit() >= chance { return None; }
        let x = (cell as f32 + 0.15 + 0.7 * r.unit()) * w;
        let z = z0 + (z1 - z0) * r.unit();
        let h = 1.2 + 1.1 * r.unit() + 0.06 * z; // near the stage most slots are in an elf's reach; up the hills, forest
        let tiers = 3 + (r.unit() * 3.0) as u8;
        let widths = (0..tiers).map(|k| {
            let f = k as f32 / (tiers - 1) as f32;
            0.34 * (1.0 - 0.62 * f) * (0.9 + 0.2 * r.unit())
        }).collect();
        let mut p = Pine {
            id: ((row as u64) << 48) ^ (cell as u64 & 0xFFFF_FFFF_FFFF), x, z, h, base: 0.0, tiers, seed: r.fork(),
            green: GREENS[(r.unit() * GREENS.len() as f32) as usize % GREENS.len()], widths,
            shunned: r.unit() < SHUNNED, deco: Vec::new(), star: None, falling: Vec::new(), garlands: Vec::new(), loose: Vec::new(), top: 0.0, fallen: Vec::new(), slots: Vec::new(), fold: FLAT, vel: 0.0, up: false, wait: 0.0, downed: false, mistletoe: false, tinsel: false, odd_star: false, topper: None, rock: 0.0, rock_vel: 0.0, brushed: 0.0, narrow: 1.0, burn: None, trimmed: false,
        };
        // roadmap: the slots. per_side heights up each side (more on a taller
        // pine), spread over the same span of foliage with a little jitter;
        // each sits out toward its side's edge (the outline's half-width
        // there, a share of the way out).
        let n = per_side(p.h);
        for side in 0..2 {
            for j in 0..n {
                let ly = 0.2 + 0.55 * j as f32 / (n - 1) as f32 + 0.025 * r.signed();
                let lx = (0.36 * (1.04 - ly)).max(0.03) * (0.5 + 0.35 * r.unit());
                p.slots.push(Vec2::new(if side == 0 { -lx } else { lx }, ly));
            }
        }
        p.deco = vec![None; 2 * n];
        let n = p.tiers as f32;
        let span = 0.86 / n;
        p.top = 0.14 + (n - 1.0) * span * 0.88 + span * 1.65;
        Some(p)
    }

    /// Where slot k hangs, in the world (as standing). Slot STAR is the apex.
    pub fn slot_world(&self, k: usize) -> [f32; 3] {
        let q = if k == STAR { Vec2::new(0.0, self.top) } else { self.slots[k] };
        [self.x + q.x * self.h, self.base + q.y * self.h, self.z - 0.05]
    }

    // roadmap: would a scarf flying through `at` (world) snag here? Only on a
    // standing pine, within a stride of its plane, inside its outline: above
    // the lowest hem and below the top, and within the cone's half-width at
    // that height (the outline narrows linearly to the apex), widened by half
    // a scarf's length (it's a long thing, not a point).
    pub fn snags(&self, at: [f32; 3]) -> Option<f32> {
        if !self.up || self.fold.abs() > 0.2 || (at[2] - self.z).abs() > 0.5 { return None; }
        let ly = (at[1] - self.base) / self.h;
        if ly < 0.16 || ly > self.top - 0.05 { return None; }
        let half = 0.36 * (1.04 - ly).max(0.0) * self.h + 0.18; // the scarf's own half-length catches too
        ((at[0] - self.x).abs() < half).then_some(ly)
    }

    // roadmap: a spot behind this pine where an elf of height `elf_h` is
    // wholly hidden on screen (user: actors step out from behind trees and
    // vanish behind them, "done cleanly"). Try a few depths behind it, on its
    // axis: the elf's screen outline (feet to hat tip, an arm's width either
    // side) must sit inside the pine's foliage outline: its feet above the
    // lowest hem (the trunk hides nothing), its head below the apex, and at
    // both heights inside the cone's half-width there. The nearest such
    // depth wins (the shortest walk out).
    pub fn hiding_spot(&self, cam: &Camera, ground: &Ground, elf_h: f32) -> Option<Vec2> {
        if !self.up || self.fold.abs() > 0.05 { return None; }
        let tall = 1.25 * elf_h;  // hat tip and pompom included
        let wide = 0.3 * elf_h;   // arms, hair, a scarf's flap
        // judged at rest: a pine swaying from a passer-by is still good cover (its sway is a second or two)
        let at_rest = |lx: f32, ly: f32| self.to_screen_rocked(cam, lx, ly, 0.0, 0.0);
        let hem = at_rest(0.0, 0.18)?; // a little above the lowest hem's dips
        let apex = at_rest(0.0, self.top)?;
        let base_l = at_rest(-0.28, 0.18)?;
        let base_r = at_rest(0.28, 0.18)?;
        // the cone's left and right edges at screen height y: straight from the hem's corners to the apex
        // (the V-fold sets the corners back, so the cone leans a touch toward the screen's middle)
        let edge = |corner: Vec2, y: f32| { let f = ((y - hem.y) / (apex.y - hem.y)).clamp(0.0, 1.0); corner.x + (apex.x - corner.x) * f };
        for dz in [0.3, 0.5, 0.8, 1.1, 1.5, 2.0] {
            let z = self.z + dz;
            // perspective draws farther things nearer the screen's middle: stand where it lands mid-cone
            let mut x = cam.x + (self.x - cam.x) * cam.scale_at(self.z) / cam.scale_at(z);
            let g = ground.height(x, z);
            let feet = cam.project(x, g, z)?;
            let head = cam.project(x, g + tall, z)?;
            let mid = 0.5 * (edge(base_l, 0.5 * (feet.y + head.y)) + edge(base_r, 0.5 * (feet.y + head.y)));
            x += (mid - feet.x) / cam.scale_at(z);
            let g = ground.height(x, z);
            let feet = cam.project(x, g, z)?;
            let head = cam.project(x, g + tall, z)?;
            // its shadow on the snow reaches a little in front of its feet: that must hide too
            let low = cam.project(x, g, z - 0.12 * elf_h)?.y;
            let w = (cam.project(x + wide, g, z)?.x - feet.x).abs();
            let margin = 0.004;
            let inside = |y: f32| feet.x - w > edge(base_l, y) + margin && feet.x + w < edge(base_r, y) - margin;
            if low > hem.y + margin && head.y < apex.y - margin && inside(low) && inside(head.y) {
                return Some(Vec2::new(x, z));
            }
        }
        None
    }

    /// Bauble slots a side on this pine.
    pub fn per_side(&self) -> usize { self.deco.len() / 2 }
    /// The bauble slots on one side (0 left, 1 right), bottom up.
    pub fn side_slots(&self, side: usize) -> std::ops::Range<usize> { let n = self.per_side(); side * n..side * n + n }
    /// Which side slot k is on (-1 left, 1 right, 0 the star).
    pub fn side_of(&self, k: usize) -> f32 { if k == STAR { 0.0 } else if k < self.per_side() { -1.0 } else { 1.0 } }

    /// Whether slot k is empty (STAR: no star yet).
    pub fn open(&self, k: usize) -> bool { if k == STAR { self.star.is_none() } else { self.deco[k].is_none() } }

    /// Where slot k is drawn on the screen (the pine as it stands, rocked, unswayed): what an elf's hand aims at.
    pub fn slot_screen(&self, cam: &Camera, k: usize) -> Option<Vec2> {
        let q = if k == STAR { Vec2::new(0.0, self.top) } else { self.slots[k] };
        self.to_screen(cam, q.x, q.y, 0.0)
    }

    /// How many baubles it carries.
    pub fn baubles(&self) -> usize { self.deco.iter().flatten().count() }

    /// Hang a bauble on slot k, a little crooked (they're bad at it); a badly
    /// hung one may let go a few seconds later (`loose`: seconds, or none).
    /// On STAR, the star goes on, tilted by `skew.x` radians.
    pub fn hang(&mut self, k: usize, color: [f32; 3], skew: Vec2, loose: Option<f32>) {
        if k == STAR { self.star = Some(Star { color, tilt: skew.x }); return; }
        let q = self.slots[k];
        self.deco[k] = Some(Bauble { color, at: Vec2::new(q.x + skew.x / self.h, q.y + skew.y / self.h) });
        if let Some(t) = loose { self.loose.push((k, t)); }
    }

    // roadmap: perfect trim (user, session 3: the penguins' yard has "every
    // tree in perfect trim with scarf and bauble ... as an explainer of what
    // they might be doing with those things"). Rolled from the pine's own
    // seed, so a pine the pan drops and regrows comes back dressed the same.
    // Every slot filled, true (no skew), in one colour of the pine's own
    // (as an expert elf would); a gold star; two scarves draped across, the
    // lower tipped one way and the upper the other, from the plaids and
    // stripes the elves wear (no owner: nobody comes for them).
    pub fn trim(&mut self) {
        use crate::fabric::{candy_plaid, holly_plaid, royal, Cloth, CREAM, GOLD, GREEN, RED, SNOW};
        const COLOURS: [[f32; 3]; 6] = [GOLD, RED, SNOW, [0.10, 0.30, 0.50], [0.58, 0.29, 0.26], [0.55, 0.42, 0.08]];
        let mut r = Rng::new(self.seed ^ 0x7E1C_A5E5);
        let colour = COLOURS[r.below(COLOURS.len() as u32) as usize];
        for k in 0..self.deco.len() { self.hang(k, colour, Vec2::new(0.0, 0.0), None); }
        self.star = Some(Star { color: GOLD, tilt: 0.0 });
        let cloth = |n: u32| -> Cloth { match n % 5 { 0 => royal(), 1 => holly_plaid(), 2 => candy_plaid(), 3 => Cloth::stripes(RED, SNOW, crate::draw::pattern::ACROSS_V, 0.5, 0.05), _ => Cloth::stripes(GREEN, CREAM, crate::draw::pattern::ACROSS_V, 0.5, 0.05) } };
        let tip = if r.unit() < 0.5 { 1.0 } else { -1.0 };
        let first = r.below(5);
        self.garlands.clear();
        for (j, ly) in [0.34f32, 0.58].into_iter().enumerate() {
            let scarf = crate::wear::Garment { kind: crate::wear::Kind::Scarf, cloth: cloth(first + 1 + 2 * j as u32), length: 0.32, owner: crate::wear::Owner(0) };
            self.garlands.push(Garland { scarf, ly, tilt: tip * if j == 0 { 0.22 } else { -0.18 }, wanted: false });
        }
        self.trimmed = true;
    }

    /// A bauble fumbled at slot k: it falls from there.
    pub fn drop_from(&mut self, k: usize, color: [f32; 3]) {
        let w = self.slot_world(k);
        self.falling.push(Falling { dx: w[0] - self.x, y: w[1], vy: 0.0, dz: -0.15, color, bounced: false });
    }

    // roadmap: what falls. Loose baubles let go when their time is up; the
    // falling drop under the stage's gravity, bounce once (a third back up)
    // and come to rest in the snow at the pine's foot.
    fn settle(&mut self, dt: f32) {
        let mut k = 0;
        while k < self.loose.len() {
            self.loose[k].1 -= dt;
            if self.loose[k].1 <= 0.0 {
                let (slot, _) = self.loose.remove(k);
                if let Some(b) = self.deco[slot].take() { self.drop_from(slot, b.color); }
            } else { k += 1; }
        }
        let floor = self.base + 0.02;
        for f in &mut self.falling {
            f.vy -= 3.5 * dt;
            f.y += f.vy * dt;
            if f.y < floor { f.y = floor; if f.bounced { f.vy = 0.0; } else { f.vy = -f.vy * 0.33; f.bounced = true; } }
        }
        let (rest, still): (Vec<Falling>, Vec<Falling>) = self.falling.drain(..).partition(|f| f.bounced && f.vy == 0.0);
        self.falling = still;
        for f in rest { self.fallen.push(Fallen { dx: f.dx, dz: f.dz, color: f.color }); }
    }

    // roadmap: brushed past (user, session 3: "close should trigger a tiny bit
    // of sway, one degree for penguins and people, two for deer and three for
    // bears or so, from trunk base, that then swings back"). A kick to the
    // spring's speed that would carry it about `amp` radians away from the
    // passer-by (`side`: +1 rocks it toward +x); once per BRUSH_AGAIN, so one
    // passer-by makes one sway, not a shudder.
    /// Someone brushed past: a sway of about `amp` radians, away from them.
    pub fn brush(&mut self, amp: f32, side: f32) {
        if self.brushed > 0.0 || !self.up || self.burn.is_some() { return; }
        self.rock_vel += side * amp * ROCK_K.sqrt();
        self.brushed = BRUSH_AGAIN;
    }

    /// Whether it can be decorated at all (standing, not shunned).
    pub fn welcoming(&self) -> bool { !self.shunned && self.up && self.fold.abs() < 0.2 }

    // roadmap: the pop. The hinge is a damped spring toward standing or
    // folded; it waits a moment (its own) before answering, so a stand of
    // pines pops one by one. Folding stops at the snow.
    fn step(&mut self, want_up: bool, dt: f32, rng: &mut Rng) {
        // rocked: a lightly damped spring about upright, so it swings back past and settles
        self.rock_vel += (-ROCK_K * self.rock - ROCK_C * self.rock_vel) * dt;
        self.rock += self.rock_vel * dt;
        self.brushed = (self.brushed - dt).max(0.0);
        if want_up != self.up {
            self.up = want_up;
            self.wait = 0.5 * rng.unit();
        }
        if self.wait > 0.0 { self.wait -= dt; return; }
        let target = if self.up { 0.0 } else { FLAT };
        let acc = -POP_K * (self.fold - target) - POP_DAMP * self.vel;
        self.vel += acc * dt;
        self.fold += self.vel * dt;
        if self.fold > FLAT { self.fold = FLAT; self.vel = 0.0; }
    }

    // roadmap: a point of the pine (lx across, ly up, in heights) on screen.
    // The V-fold sends the edges back behind the crease; the hinge tips the
    // whole piece back by `fold` about its foot; wind bends the top a touch.
    // Like the elves, it stands upright on screen: the footprint projects as
    // the land does, and height goes straight up at the foot's scale.
    fn to_screen(&self, cam: &Camera, lx: f32, ly: f32, sway: f32) -> Option<Vec2> { self.to_screen_rocked(cam, lx, ly, sway, self.rock) }

    fn to_screen_rocked(&self, cam: &Camera, lx: f32, ly: f32, sway: f32, rock: f32) -> Option<Vec2> {
        // rocked as a whole about the foot of its trunk (in heights), then the wind's bend
        let (rs, rc) = rock.sin_cos();
        let (lx, ly) = (lx * self.narrow * rc - ly * rs, lx * self.narrow * rs + ly * rc);
        let lx = lx + sway * ly * ly;
        let (s, c) = self.fold.sin_cos();
        let up = ly * self.h;
        let fx = self.x + lx * self.h;
        let fz = (self.z + lx.abs() * self.h * VFOLD + up * s).max(crate::camera::NEAR_Z + 0.05); // a near pine's wobble mustn't tip it past the lens
        let foot = cam.project(fx, self.base, fz)?;
        let b0 = cam.project(self.x, self.base, self.z)?;
        let b1 = cam.project(self.x, self.base + up * c, self.z)?;
        Some(Vec2::new(foot.x, foot.y + (b1.y - b0.y)))
    }

    // roadmap: draw. Colours haze toward the horizon with depth, as the land
    // does. The trunk (rim, then bark); then each tier from the bottom up:
    // its outline is an apex over a scalloped hem (a dip at every branch
    // tip); the ink rim is the whole outline grown a little, then the two
    // halves of the V-fold, lit and shaded; then the snow, a band along the
    // hem, lit or shaded by which half it's on. A cap of snow on the top.
    /// `gleam`: the shine look is on: baubles gleam now and then (draw::gleam).
    /// `frost`: the polar setting: hoarfrost printed on the needles (draw::frost).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, cam: &Camera, aspect: f32, clock: f32, wind: f32, gleam: bool, frost: bool, shop: &PaintShop) {
        let hz = haze(self.z);
        let far = far_snow();
        let tint = |c: [f32; 3], k: f32| { let m = 0.9 * hz; [(c[0] * k) * (1.0 - m) + far[0] * m, (c[1] * k) * (1.0 - m) + far[1] * m, (c[2] * k) * (1.0 - m) + far[2] * m, 1.0] };
        // the needles' ink: this tree's own green, unless the pines have been finished; its outline a darker shade of it
        let needles = shop.ink(P::Needles, self.green);
        let ink = [needles[0] * 0.3, needles[1] * 0.3, needles[2] * 0.3];
        // roadmap: one patch of a part: flat in the part's ink (shaded by k), or
        // its finish's cloth over that (uvs from the patch's own points in
        // heights, so the pattern rides the tree and sways with it); its
        // vertices tagged with the part and carrying its effect (livery::part_tag)
        let part_fan = |geo: &mut VertexBuffers<GpuVertex, u32>, ring: &[Vec2], local: &[Vec2], part: P, rolled: [f32; 3], k: f32| {
            let v0 = geo.vertices.len();
            let p = Part::from(part);
            fan(geo, aspect, ring, tint(shop.ink(p, rolled), k));
            if let Some(f) = shop.get(p).filter(|f| f.cloth.spec.weave != crate::fabric::Weave::Plain) {
                for l in &f.cloth.passes() {
                    let uvs: Vec<[f32; 2]> = local.iter().map(|q| crate::fabric::Cloth::uv(l, q.scale(self.h))).collect();
                    let (g, a) = l.inks(|c| { let c = tint(c, k); [c[0], c[1], c[2]] }, 1.0);
                    crate::puppet::fan_uv_g(geo, aspect, ring, &uvs, g, a, l.code);
                }
            }
            let body: Vec<Vec2> = local.iter().map(|q| q.scale(self.h)).collect();
            crate::puppet::finish_fx(geo, aspect, ring, &body, shop.get(p), None, k, &tint);
            let fx = part_tag(pack_fx(shop.get(p).and_then(|f| f.over)), p.k);
            for v in &mut geo.vertices[v0..] { v.fx = fx; }
        };
        let sway = 0.025 * wind + 0.008 * (clock * 0.7 + (self.seed % 100) as f32).sin();
        let pts = |ring: &[Vec2]| -> Option<Vec<Vec2>> { ring.iter().map(|q| self.to_screen(cam, q.x, q.y, sway)).collect() };
        let rim = 0.014;
        // trunk
        let trunk = [Vec2::new(-0.04, -0.02), Vec2::new(0.04, -0.02), Vec2::new(0.035, 0.2), Vec2::new(-0.035, 0.2)];
        if let Some(p) = pts(&grow(&trunk, rim)) { fan(geo, aspect, &p, tint(ink, 1.0)); }
        if let Some(p) = pts(&trunk) { part_fan(geo, &p, &trunk, P::Trunk, [0.0; 3], 1.0); }
        let n = self.tiers as usize;
        let span = 0.86 / n as f32;
        for k in 0..n {
            let yb = 0.14 + k as f32 * span * 0.88;
            let apex = Vec2::new(0.0, yb + span * 1.65);
            let w = self.widths[k];
            let tips = 3 + (w * 14.0) as usize; // branch tips along the hem
            // the hem, right to left, through x = 0 exactly
            let mut hem: Vec<Vec2> = Vec::new();
            for j in 0..=2 * tips {
                let x = w - 2.0 * w * j as f32 / (2 * tips) as f32;
                let dip = if j % 2 == 0 { 0.0 } else { 0.035 + 0.01 * ((self.seed >> (j % 16)) & 1) as f32 };
                hem.push(Vec2::new(x, yb - dip + 0.025 * (x / w).abs()));
            }
            let mut whole = vec![apex];
            whole.extend(hem.iter().copied());
            if let Some(p) = pts(&grow(&whole, rim)) { fan(geo, aspect, &p, tint(ink, 1.0)); }
            let right: Vec<Vec2> = std::iter::once(apex).chain(hem[..=tips].iter().copied()).collect();
            let left: Vec<Vec2> = std::iter::once(apex).chain(hem[tips..].iter().copied()).collect();
            if frost {
                // hoarfrost printed on the needles (draw::frost): each point's place in frost cells, out from the
                // trunk's line and up from the hem, this tree's grain shifted by whole blocks; the tier's size in the code
                let cell = crate::draw::FROST_CELL;
                let pairs = |v: f32| ((v / cell / 2.0).round() as u32).min(255);
                let code = crate::draw::pattern::FROST | (pairs(w * self.h) << 8) | (pairs((apex.y - yb) * self.h) << 16);
                let shift = [crate::draw::FROST_SHIFT * ((self.seed % 13) as f32 - 6.0), crate::draw::FROST_SHIFT * (((self.seed / 13) % 13) as f32 - 6.0)];
                let at = |q: &Vec2| [q.x * self.h / cell + shift[0], (q.y - yb) * self.h / cell + shift[1]];
                // the needles first, whole (their ink and any weave: session 4, Dustan's frosted gingham pine
                // came out plain), then the hoarfrost printed over them as a see-through sheet: its ground the
                // frost's own ink at no alpha, its print that ink opaque, so only the print shows. Its tag is the
                // needles', where a click lands; the frost's ink is chosen by its chip
                let hoar = shop.ink(P::Hoarfrost, [0.0; 3]);
                let fx = part_tag(pack_fx(shop.get(P::Needles).and_then(|f| f.over)), P::Needles as u8);
                for (half, k) in [(&left, LIT), (&right, SHADED)] {
                    if let Some(p) = pts(half) {
                        part_fan(geo, &p, half, P::Needles, self.green, k);
                        let v0 = geo.vertices.len();
                        let uv: Vec<[f32; 2]> = half.iter().map(at).collect();
                        let rime = tint(hoar, k);
                        fan_printed(geo, aspect, &p, &uv, [rime[0], rime[1], rime[2], 0.0], rime, code);
                        for v in &mut geo.vertices[v0..] { v.fx = fx; }
                    }
                }
            } else {
                if let Some(p) = pts(&left) { part_fan(geo, &p, &left, P::Needles, self.green, LIT); }
                if let Some(p) = pts(&right) { part_fan(geo, &p, &right, P::Needles, self.green, SHADED); }
            }
            // snow along the hem: a band just inside it
            for j in 0..hem.len() - 1 {
                let (a, b) = (hem[j], hem[j + 1]);
                let lift = 0.04;
                let quad = [a, b, Vec2::new(b.x * 0.9, b.y + lift), Vec2::new(a.x * 0.9, a.y + lift)];
                let k_shade = if a.x + b.x > 0.0 { SHADED + 0.1 } else { LIT };
                if let Some(p) = pts(&quad) { part_fan(geo, &p, &quad, P::Snow, [0.0; 3], k_shade); }
            }
            if k == n - 1 {
                let cap = [apex, Vec2::new(0.05, apex.y - 0.09), Vec2::new(-0.05, apex.y - 0.09)];
                if let Some(p) = pts(&cap) { part_fan(geo, &p, &cap, P::Snow, [0.0; 3], LIT); }
            }
        }
        // tinsel (a gift box): three silver swags across the branches, glinting in short pieces
        if self.tinsel {
            for (ly, sag) in [(0.27f32, 0.05f32), (0.45, 0.045), (0.62, 0.04)] {
                let half = 0.36 * (1.04 - ly).max(0.05) * 0.92;
                let n = 14;
                let line: Vec<Vec2> = (0..n).map(|k| { let f = k as f32 / (n - 1) as f32; let x = -half + 2.0 * half * f; Vec2::new(x, ly - sag * (1.0 - (2.0 * f - 1.0).powi(2))) }).collect();
                let w = 0.022 / self.h;
                for k in 0..n - 1 {
                    let (a, b) = (line[k], line[k + 1]);
                    let quad = [Vec2::new(a.x, a.y + w), Vec2::new(b.x, b.y + w), Vec2::new(b.x, b.y - w), Vec2::new(a.x, a.y - w)];
                    // metallic: silver and icy blue by turns, each piece glinting on its own beat
                    let glint = 0.8 + 0.2 * ((clock * 3.0 + k as f32 * 1.7 + ly * 9.0).sin() * 0.5 + 0.5);
                    let rgb = if k % 2 == 0 { [0.58, 0.58, 0.6] } else { [0.32, 0.42, 0.56] };
                    if let Some(p) = pts(&quad) { fan(geo, aspect, &p, tint(rgb, glint)); }
                }
            }
        }
        // mistletoe (a gift box): a sprig hanging from a low branch on the lit side
        if self.mistletoe {
            let at = Vec2::new(-0.2, 0.26);
            let s = 0.09 / self.h;
            for a in [-0.6f32, 0.0, 0.6] {
                let c = at.add(Vec2::new(0.0, -1.3 * s).rot(a));
                let leaf: Vec<Vec2> = (0..10).map(|k| { let t = k as f32 / 10.0 * std::f32::consts::TAU; c.add(Vec2::new(0.45 * s * t.cos(), 1.0 * s * t.sin()).rot(a)) }).collect();
                if let Some(p) = pts(&leaf) { fan(geo, aspect, &p, tint([0.12, 0.38, 0.14], 1.0)); }
            }
            for (dx, dy) in [(-0.3f32, -2.2f32), (0.3, -2.1), (0.0, -2.5)] {
                let c = at.add(Vec2::new(dx * s, dy * s));
                let berry: Vec<Vec2> = (0..8).map(|k| { let t = k as f32 / 8.0 * std::f32::consts::TAU; c.add(Vec2::new(0.32 * s * t.cos(), 0.32 * s * t.sin())) }).collect();
                if let Some(p) = pts(&berry) { fan(geo, aspect, &p, tint([0.58, 0.58, 0.55], 1.0)); }
            }
        }
        // baubles over the branches: rim, glass, a cap, a glint (upper left, where the light is)
        let r = BAUBLE_R / self.h;
        for b in self.deco.iter().flatten() {
            let circle = |cx: f32, cy: f32, rr: f32| -> Vec<Vec2> { (0..12).map(|k| { let a = k as f32 / 12.0 * std::f32::consts::TAU; Vec2::new(cx + rr * a.cos(), cy + rr * a.sin()) }).collect() };
            let shade = if b.at.x > 0.0 { SHADED + 0.15 } else { LIT };
            if let Some(p) = pts(&circle(b.at.x, b.at.y, r * 1.3)) { fan(geo, aspect, &p, tint([0.02, 0.02, 0.03], 1.0)); }
            // its glass: as its elf chose it, tinted if the baubles have been (livery: PinePart::Baubles); tagged as
            // the baubles, with their effect, so a click in the tuner finds them
            if let Some(p) = pts(&circle(b.at.x, b.at.y, r)) {
                let v0 = geo.vertices.len();
                let glass = shop.ink(P::Baubles, b.color);
                fan(geo, aspect, &p, tint(glass, shade));
                let body: Vec<Vec2> = circle(b.at.x, b.at.y, r).iter().map(|q| q.scale(self.h)).collect();
                crate::puppet::finish_fx(geo, aspect, &p, &body, shop.get(P::Baubles), Some(glass), shade, &tint);
                let fx = part_tag(pack_fx(shop.get(P::Baubles).and_then(|f| f.over)), P::Baubles as u8);
                for v in &mut geo.vertices[v0..] { v.fx = fx; }
            }
            let cap = [Vec2::new(b.at.x - r * 0.35, b.at.y + r * 0.85), Vec2::new(b.at.x + r * 0.35, b.at.y + r * 0.85), Vec2::new(b.at.x + r * 0.35, b.at.y + r * 1.35), Vec2::new(b.at.x - r * 0.35, b.at.y + r * 1.35)];
            if let Some(p) = pts(&cap) { fan(geo, aspect, &p, tint([0.30, 0.26, 0.16], shade)); }
            if let Some(p) = pts(&circle(b.at.x - r * 0.35, b.at.y + r * 0.35, r * 0.28)) { fan(geo, aspect, &p, tint([0.55, 0.55, 0.52], shade)); }
        }
        // in the shine look, a gleam now and then over a bauble's light side (each on its own beat)
        if gleam {
            for b in self.deco.iter().flatten() {
                // (the pine's seed is a big number: only a small part of it, so the bauble's own place still tells)
                let k = crate::draw::gleam_now(b.at.x * 7.0 + b.at.y * 3.0 + (self.seed % 997) as f32 * 0.37, clock);
                if k <= 0.0 { continue; }
                if let (Some(c), Some(e)) = (self.to_screen(cam, b.at.x - r * 0.35, b.at.y + r * 0.35, sway), self.to_screen(cam, b.at.x + r, b.at.y, sway)) {
                    let reach = 2.4 * e.sub(self.to_screen(cam, b.at.x, b.at.y, sway).unwrap_or(e)).len();
                    crate::draw::gleam(geo, aspect, [c.x, c.y], reach, k * (1.0 - 0.9 * hz));
                }
            }
        }
        // the star: five points, gold, tilted as it went on, with a glint
        if let Some(st) = self.star {
            let (rs, ri) = (0.11 / self.h, 0.045 / self.h);
            let c = Vec2::new(0.0, self.top + 0.6 * rs);
            let ring = |grow: f32| -> Vec<Vec2> {
                std::iter::once(c).chain((0..=10).map(|k| {
                    let a = std::f32::consts::FRAC_PI_2 + st.tilt + k as f32 * std::f32::consts::PI / 5.0;
                    let r = if k % 2 == 0 { rs } else { ri } + grow;
                    c.add(Vec2::new(r * a.cos(), r * a.sin()))
                })).collect()
            };
            if let Some(p) = pts(&ring(0.012 / self.h)) { fan(geo, aspect, &p, tint([0.10, 0.07, 0.01], 1.0)); }
            if let Some(p) = pts(&ring(0.0)) { fan(geo, aspect, &p, tint(st.color, 1.0)); }
        }
        // a weird star (a gift box): six uneven points, pale and lopsided, perched on top
        if self.odd_star {
            let rs = 0.14 / self.h;
            let c = Vec2::new(0.015, self.top + 0.85 * rs);
            let ring = |grow: f32| -> Vec<Vec2> {
                (0..12).map(|k| {
                    let a = 0.3 + k as f32 * std::f32::consts::PI / 6.0;
                    let r = if k % 2 == 0 { rs * (0.75 + 0.35 * (((self.seed >> (k * 3)) & 7) as f32 / 7.0)) } else { 0.38 * rs } + grow;
                    c.add(Vec2::new(r * a.cos(), r * a.sin()))
                }).collect()
            };
            if let Some(p) = pts(&ring(0.012 / self.h)) { fan(geo, aspect, &p, tint([0.1, 0.08, 0.04], 1.0)); }
            if let Some(p) = pts(&ring(0.0)) { fan(geo, aspect, &p, tint([0.58, 0.52, 0.3], 1.0)); }
        }
        // roadmap: a bear's hat on top: a cone (or a cap's dome) on the apex,
        // in heights, tipping with the wind and wagging on its own beat
        if let Some(gm) = &self.topper {
            let a = 0.6 * wind + 0.22 * (clock * 2.1 + (self.seed % 37) as f32).sin();
            let (axis, across) = (Vec2::new(a.sin(), a.cos()), Vec2::new(a.cos(), -a.sin()));
            let base = Vec2::new(0.0, self.top - 0.02);
            let (len, half) = (0.32 / self.h, 0.11 / self.h);
            let shape: Vec<Vec2> = if gm.kind == crate::wear::Kind::Cap {
                (0..=8).map(|k| { let t = std::f32::consts::PI * k as f32 / 8.0; base.add(across.scale(half * t.cos())).add(axis.scale(0.5 * half * t.sin())) }).collect()
            } else {
                let tip = base.add(axis.scale(len)).add(across.scale(0.25 * len * a.signum() * a.abs().min(0.4)));
                vec![base.sub(across.scale(half)), tip, base.add(across.scale(half))]
            };
            if let Some(p) = pts(&grow(&shape, 0.012 / self.h)) { fan(geo, aspect, &p, tint([0.03, 0.02, 0.02], 1.0)); }
            if let Some(p) = pts(&shape) { fan(geo, aspect, &p, tint(gm.cloth.base, LIT)); }
        }
        // garlands: each scarf draped across the branches, sagging between its
        // ends, rim then cloth, every other piece in its stripe colour
        for gl in &self.garlands {
            let half = 0.34 * (1.04 - gl.ly).max(0.05);
            let n = 12;
            let line: Vec<Vec2> = (0..n).map(|k| {
                let f = k as f32 / (n - 1) as f32;
                let x = -half + 2.0 * half * f;
                Vec2::new(x, gl.ly + gl.tilt * x - 0.07 * (1.0 - (2.0 * f - 1.0).powi(2)))
            }).collect();
            let w = 0.05 / self.h; // about a scarf's width, in heights
            for (grow, col) in [(0.012 / self.h, [0.03, 0.02, 0.02]), (0.0, gl.scarf.cloth.base)] {
                for k in 0..n - 1 {
                    let (a, b) = (line[k], line[k + 1]);
                    let quad = [Vec2::new(a.x, a.y + 0.5 * w + grow), Vec2::new(b.x, b.y + 0.5 * w + grow),
                                Vec2::new(b.x, b.y - 0.5 * w - grow), Vec2::new(a.x, a.y - 0.5 * w - grow)];
                    let sh = if a.x + b.x > 0.0 { SHADED + 0.15 } else { LIT };
                    let stripe = gl.scarf.cloth.layers.first().filter(|_| grow == 0.0 && k % 2 == 1).map(|l| [l.ink[0], l.ink[1], l.ink[2]]);
                    if let Some(p) = pts(&quad) { fan(geo, aspect, &p, tint(stripe.unwrap_or(col), if grow > 0.0 { 1.0 } else { sh })); }
                }
            }
        }
        // baubles on their way down
        for f in &self.falling {
            let ring: Option<Vec<Vec2>> = (0..12).map(|k| { let a = k as f32 / 12.0 * std::f32::consts::TAU;
                cam.project(self.x + f.dx + BAUBLE_R * a.cos(), f.y + BAUBLE_R * a.sin(), self.z + f.dz) }).collect();
            if let Some(p) = ring { fan(geo, aspect, &p, tint(shop.ink(P::Baubles, f.color), 1.0)); }
        }
        // fumbles in the snow at its foot (only once it stands: they lie where it was decorated)
        if self.fold.abs() < 0.5 {
            for f in &self.fallen {
                let ring: Option<Vec<Vec2>> = (0..12).map(|k| { let a = k as f32 / 12.0 * std::f32::consts::TAU;
                    cam.project(self.x + f.dx + BAUBLE_R * a.cos(), self.base + 0.01, self.z + f.dz + 0.5 * BAUBLE_R * a.sin()) }).collect();
                if let Some(p) = ring { fan(geo, aspect, &p, tint(shop.ink(P::Baubles, f.color), 0.8)); }
                if gleam {
                    // a fumble in the snow gleams too
                    let k = crate::draw::gleam_now(f.dx * 9.0 + f.dz * 5.0, clock);
                    if let (true, Some(c), Some(e)) = (k > 0.0, cam.project(self.x + f.dx - 0.4 * BAUBLE_R, self.base + 0.03, self.z + f.dz), cam.project(self.x + f.dx + BAUBLE_R, self.base + 0.01, self.z + f.dz)) {
                        crate::draw::gleam(geo, aspect, [c.x, c.y], 2.4 * (e.x - c.x).abs(), k);
                    }
                }
            }
        }
    }
}

/// Where the near row's pines stand between `lo` and `hi` (x), straight from
/// the land's dice: grown or not yet (barrels keep clear of them).
pub fn near_pines_between(seed: u64, lo: f32, hi: f32) -> Vec<f32> {
    let w = ROWS[0].2;
    ((lo / w).floor() as i64..=(hi / w).ceil() as i64).filter_map(|c| Pine::grow(seed, 0, c)).map(|p| p.x).filter(|x| *x >= lo && *x <= hi).collect()
}

impl Grove {
    pub fn new(seed: u64) -> Grove { Grove { seed, pines: Vec::new(), ashes: Vec::new(), started: false, clock: 0.0 } }

    // roadmap: keep the grove to what the camera can reach: every cell whose
    // span overlaps the view (plus a margin) at its row's depths has its pine
    // grown (if it has one); pines out of reach are dropped (they'll regrow,
    // the same, if the pan comes back). A pine stands once it's well inside
    // the screen, and stays standing; on the first update the pines in view
    // simply start standing.
    pub fn update(&mut self, cam: &Camera, aspect: f32, ground: &Ground, dt: f32) {
        self.clock += dt;
        let reach = |z: f32| cam.half_width_at(z, aspect) + 4.0;
        self.pines.retain(|p| (p.x - cam.x).abs() < reach(p.z) + 1.0);
        for (row, &(z0, z1, w, _)) in ROWS.iter().enumerate() {
            let r = reach(z1.max(z0));
            let (c0, c1) = (((cam.x - r) / w).floor() as i64, ((cam.x + r) / w).ceil() as i64);
            for cell in c0..=c1 {
                let id = ((row as u64) << 48) ^ (cell as u64 & 0xFFFF_FFFF_FFFF);
                if self.pines.iter().any(|p| p.id == id) || self.ashes.contains(&id) { continue; }
                let Some(mut p) = Pine::grow(self.seed, row, cell) else { continue };
                if (p.x - cam.x).abs() > reach(p.z) { continue; }
                p.base = ground.height(p.x, p.z);
                // pines arrive standing (user: folding is a gag for later: bears, tree skirts)
                p.fold = 0.0;
                p.up = true;
                self.pines.push(p);
            }
        }
        self.started = true;
        let mut rng = Rng::new(self.seed ^ (self.clock * 1000.0) as u64);
        for p in &mut self.pines {
            let off = (p.x - cam.x).abs() / cam.half_width_at(p.z, aspect);
            let want = p.burn.is_some() || (!p.downed && (p.up || off < POP_IN));
            p.step(want, dt, &mut rng);
            p.settle(dt);
        }
    }
}

/// A closed outline pushed outward by `d` (each corner along its bisector): the ink rim.
fn grow(ring: &[Vec2], d: f32) -> Vec<Vec2> {
    let n = ring.len();
    let c = ring.iter().fold(Vec2::new(0.0, 0.0), |a, p| a.add(*p)).scale(1.0 / n as f32);
    (0..n).map(|i| {
        let (a, b, e) = (ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]);
        let n1 = b.sub(a).perp().norm();
        let n2 = e.sub(b).perp().norm();
        let mut m = n1.add(n2);
        if m.len() < 1e-4 { m = b.sub(c); }
        let m = m.norm();
        // point outward (away from the centre), whatever the winding
        let m = if m.dot(b.sub(c)) < 0.0 { m.scale(-1.0) } else { m };
        b.add(m.scale(d))
    }).collect()
}

/// A fan whose points carry pattern coordinates: the ground `color`, the pattern's ink `alt`, its `code`.
fn fan_printed(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ring: &[Vec2], uv: &[[f32; 2]], color: [f32; 4], alt: [f32; 4], code: u32) {
    if ring.len() < 3 { return; }
    let base = geo.vertices.len() as u32;
    for (p, q) in ring.iter().zip(uv) { geo.vertices.push(GpuVertex::patterned([p.x / aspect, p.y], color, alt, *q, code)); }
    for k in 1..(ring.len() as u32 - 1) { geo.indices.extend_from_slice(&[base, base + k, base + k + 1]); }
}

/// A fan from the first point (outlines here are star-shaped from it: an apex, or a convex patch).
fn fan(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ring: &[Vec2], color: [f32; 4]) {
    if ring.len() < 3 { return; }
    let base = geo.vertices.len() as u32;
    for p in ring { geo.vertices.push(GpuVertex::flat([p.x / aspect, p.y], color)); }
    for k in 1..(ring.len() as u32 - 1) { geo.indices.extend_from_slice(&[base, base + k, base + k + 1]); }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cam_at(x: f32) -> Camera { Camera::new(1.0 / 8.0, crate::scene::horizon(0.0)).at_x(x) }

    // roadmap: every way a pine is drawn: a few trees (seeds), each bare and
    // trimmed, each with and without polar frost on its needles, and one
    // with every gift box's gift on it (tinsel, mistletoe, the weird star),
    // all close (z 3) so little haze mixes in. Each as a drawing the
    // paint-by-numbers check can call.
    type Draw = Box<dyn Fn(&mut VertexBuffers<GpuVertex, u32>, &PaintShop)>;
    fn every_pose() -> Vec<(String, Draw)> {
        let cam = Camera::new(1.0 / 8.0, crate::scene::horizon(0.0));
        let mut out: Vec<(String, Draw)> = Vec::new();
        for seed in [0x7EE5u64, 0xB0B, 0xC0FFEE] {
            for (trimmed, frost) in [(false, false), (true, false), (false, true), (true, true)] {
                let mut p = Pine::for_portrait(seed, 0.0, 1.5);
                if trimmed { p.trim(); }
                out.push((format!("{seed:x}_{}{}", if trimmed { "trimmed" } else { "bare" }, if frost { "_frost" } else { "" }),
                          Box::new(move |g: &mut VertexBuffers<GpuVertex, u32>, s: &PaintShop| p.draw(g, &cam, 16.0 / 9.0, 2.0, 0.2, false, frost, s))));
            }
        }
        let mut p = Pine::for_portrait(0x7EE5, 0.0, 1.5);
        p.trim();
        p.tinsel = true; p.mistletoe = true; p.odd_star = true;
        out.push(("gifted".into(), Box::new(move |g: &mut VertexBuffers<GpuVertex, u32>, s: &PaintShop| p.draw(g, &cam, 16.0 / 9.0, 2.0, 0.2, true, false, s))));
        out
    }

    #[test]
    fn every_part_is_named_in_every_pose_paint_by_numbers() {
        let poses = every_pose();
        let refs: Vec<(String, &dyn Fn(&mut VertexBuffers<GpuVertex, u32>, &PaintShop))> = poses.iter().map(|(n, f)| (n.clone(), f.as_ref() as &dyn Fn(&mut _, &_))).collect();
        crate::livery::numbers::check_with(crate::livery::Species::Pine, &refs, &GREENS);
    }

    // roadmap: the contact sheet: every pose loud (top), then dressed
    // (bottom: pink-and-white gingham needles, Dustan's custom white fringe in
    // a pale blue, a rose hoarfrost, a gold trunk), to out/pine_numbers.png.
    // cargo test --release mirror_pine_numbers -- --ignored --nocapture
    #[test]
    #[ignore]
    fn mirror_pine_numbers() {
        use crate::fabric::{Cloth, Spec, Weave};
        use crate::livery::{Finish, PinePart as P};
        let loud = crate::livery::numbers::loud(crate::livery::Species::Pine);
        let mut dressed = PaintShop::stock();
        dressed.set(P::Needles, Finish::with(Cloth::from_spec(Spec::new(Weave::Gingham, &[[0.56, 0.30, 0.40], [0.58, 0.56, 0.52]])), None));
        dressed.set(P::Snow, Finish::plain([0.38, 0.48, 0.60]));
        dressed.set(P::Hoarfrost, Finish::plain([0.60, 0.42, 0.50]));
        dressed.set(P::Trunk, Finish::plain([0.40, 0.30, 0.08]));
        let poses = every_pose();
        let n = poses.len() as f32;
        let (w, h) = (2200usize, 440usize);
        let a = w as f32 / h as f32;
        let mut geo = VertexBuffers::new();
        for (row, shop) in [&loud, &dressed].into_iter().enumerate() {
            for (i, (_, draw)) in poses.iter().enumerate() {
                let start = geo.vertices.len();
                draw(&mut geo, shop);
                let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
                for v in &geo.vertices[start..] { for j in 0..2 { lo[j] = lo[j].min(v.pos[j]); hi[j] = hi[j].max(v.pos[j]); } }
                let cw = 2.0 * a / n;
                let k = (0.9 * cw / ((hi[0] - lo[0]) * 16.0 / 9.0).max(1e-4)).min(0.9 / (hi[1] - lo[1]).max(1e-4));
                let (cx, cy) = (-a + cw * (i as f32 + 0.5), 0.5 - row as f32);
                for v in &mut geo.vertices[start..] { v.pos = [(cx + (v.pos[0] - 0.5 * (lo[0] + hi[0])) * 16.0 / 9.0 * k) / a, cy + (v.pos[1] - 0.5 * (lo[1] + hi[1])) * k]; }
            }
        }
        std::fs::create_dir_all("out").unwrap();
        crate::mirror::save_png("out/pine_numbers.png", &crate::mirror::raster(&geo, w, h, 2, crate::gpu::CLEAR_RGB), w, h).unwrap();
        eprintln!("out/pine_numbers.png: {}", poses.iter().map(|p| p.0.as_str()).collect::<Vec<_>>().join(" "));
    }

    #[test]
    fn the_same_land_regrows_the_same_pines() {
        let ground = Ground::stage(4, vec![]);
        let a = 16.0 / 9.0;
        let mut g = Grove::new(4);
        g.update(&cam_at(0.0), a, &ground, 0.1);
        let first: Vec<(u64, f32, f32)> = g.pines.iter().map(|p| (p.id, p.x, p.h)).collect();
        assert!(first.len() > 10, "a grove: {}", first.len());
        for x in [40.0, 80.0, 40.0, 0.0] { g.update(&cam_at(x), a, &ground, 0.1); }
        let mut back: Vec<(u64, f32, f32)> = g.pines.iter().map(|p| (p.id, p.x, p.h)).collect();
        let mut first = first;
        first.sort_by_key(|p| p.0);
        back.sort_by_key(|p| p.0);
        assert_eq!(first, back, "magically restored");
    }

    #[test]
    fn pines_arrive_standing_and_stay_standing() {
        let ground = Ground::stage(4, vec![]);
        let a = 16.0 / 9.0;
        let mut g = Grove::new(9);
        let mut x = 0.0;
        for _ in 0..(60 * 60) {
            x += 0.02;
            g.update(&cam_at(x), a, &ground, 1.0 / 60.0);
            for p in &g.pines { assert!(p.fold.abs() < 1e-6 && p.up, "every pine stands, coming or going"); }
        }
    }

    #[test]
    fn a_few_pines_are_shunned_and_a_rare_one_stands_by_the_camera() {
        let n = 4000;
        let all: Vec<Pine> = (0..ROWS.len()).flat_map(|row| (0..n).filter_map(move |c| Pine::grow(7, row, c))).collect();
        let shunned = all.iter().filter(|p| p.shunned).count() as f32 / all.len() as f32;
        assert!((0.05..0.12).contains(&shunned), "{shunned}");
        let near: Vec<&Pine> = all.iter().filter(|p| p.z < 2.0).collect();
        let per_unit = near.len() as f32 / (n as f32 * ROWS[0].2);
        assert!((0.03..0.07).contains(&per_unit), "about one near pine per 20 units of land: {per_unit}");
        assert!(near.iter().all(|p| p.z > crate::camera::NEAR_Z + 0.3));
    }

    #[test]
    fn bigger_pines_have_more_slots() {
        assert_eq!(2 * per_side(1.3) + 1, 13, "a small pine: twelve baubles and a star");
        assert_eq!(2 * per_side(2.9) + 1, 21, "a tall one: twenty and a star");
        let pines: Vec<Pine> = (0..400).filter_map(|c| Pine::grow(5, 1, c)).collect();
        for p in &pines {
            assert_eq!(p.deco.len(), 2 * per_side(p.h));
            for s in 0..2 { assert!(p.side_slots(s).all(|k| p.side_of(k) == if s == 0 { -1.0 } else { 1.0 })); }
            let tops = (0..p.deco.len()).map(|k| p.slot_world(k)[1] - p.base).fold(0.0f32, f32::max);
            assert!(tops < p.top * p.h, "no slot above the top");
        }
    }

    #[test]
    fn a_pine_draws_finite_in_house_colours() {
        let ground = Ground::stage(2, vec![]);
        let mut g = Grove::new(2);
        g.update(&cam_at(0.0), 16.0 / 9.0, &ground, 0.1);
        let mut geo = VertexBuffers::new();
        for p in &g.pines { p.draw(&mut geo, &cam_at(0.0), 16.0 / 9.0, 3.0, 0.4, true, true, PaintShop::stock_ref()); }
        assert!(!geo.indices.is_empty());
        for v in &geo.vertices {
            assert!(v.pos.iter().all(|c| c.is_finite()));
        }
        for c in GREENS.iter() { assert!(c.iter().all(|x| *x <= 0.61)); } // (the snow, frost and trunk: the livery catalogue's own test)
    }

    #[test]
    fn hoarfrost_gathers_at_the_edges_leaves_the_middle_and_rides_with_its_tree() {
        use crate::draw::{frost, pattern, FROST_SHIFT};
        let code = pattern::FROST | (60 << 8) | (40 << 16); // a tier 120 cells out to its hem edge, 80 high
        let share = |x0: f32, x1: f32, y: f32| { let n = 200; (0..n).map(|k| frost([x0 + (x1 - x0) * k as f32 / n as f32 + 0.37, y], code).0).sum::<f32>() / n as f32 };
        let middle = share(-20.0, 20.0, 30.0);
        let edge = share(80.0, 95.0, 30.0);
        assert!(middle < 0.05, "the middle stays clear ({middle})");
        assert!(edge > 0.2, "the edges gather it ({edge})");
        assert!(share(-20.0, 20.0, 1.0) > 0.15, "and a thin band over the hem");
        assert_eq!(frost([33.3, 21.7], code), frost([33.3, 21.7], code), "fixed: no time in it");
        let (a, b) = ((0..50).map(|k| frost([85.0 + k as f32 * 0.5, 20.0], code).0).collect::<Vec<_>>(), (0..50).map(|k| frost([85.0 + k as f32 * 0.5 + FROST_SHIFT * 3.0, 20.0], code).0).collect::<Vec<_>>());
        assert_ne!(a, b, "a tree shifted by whole blocks keeps the shape but not another's specks");
        let (ca, cb) = (a.iter().sum::<f32>() / 50.0, b.iter().sum::<f32>() / 50.0);
        assert!((ca - cb).abs() < 0.15, "the same cover either way ({ca} vs {cb})");
        for y in [0.0f32, 10.0, 40.0, 79.0] { for x in [-119.0f32, -60.0, 0.0, 60.0, 119.0] { let (k, m) = frost([x, y], code); assert!((0.0..=0.85).contains(&k) && (0.0..=0.85).contains(&m)); } }
    }

    #[test]
    #[ignore]
    fn mirror_near_pine() {
        use crate::mirror::{raster, save_png};
        let ground = Ground::stage(7, vec![]);
        let near = (0..400).find_map(|c| Pine::grow(7, 0, c)).unwrap();
        let cam = Camera::new(1.0 / 8.0, crate::scene::horizon(0.0)).at_x(near.x + 0.6);
        let mut g = Grove::new(7);
        g.update(&cam, 16.0 / 9.0, &ground, 0.1);
        let mut geo = VertexBuffers::new();
        let mut order: Vec<&Pine> = g.pines.iter().collect();
        order.sort_by(|a, b| b.z.total_cmp(&a.z));
        let mut behind = f32::MAX;
        for p in order { ground.draw_range(&mut geo, &cam, 16.0 / 9.0, p.z, behind); p.draw(&mut geo, &cam, 16.0 / 9.0, 1.0, 0.3, false, std::env::var("MIRROR_FROST").is_ok(), PaintShop::stock_ref()); behind = p.z; }
        ground.draw_range(&mut geo, &cam, 16.0 / 9.0, f32::MIN, behind);
        save_png("/home/claude/out/near_pine.png", &raster(&geo, 960, 540, 2, crate::gpu::CLEAR_RGB), 960, 540).unwrap();
    }
}
