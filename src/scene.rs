// scene — the seam between the shell and what is drawn. The shell builds a
// scene, steps it on its own clock, hands it the preferences, and asks it to
// draw; it never knows what is inside. Today's scene is a placeholder that
// already looks right: blue hour, a snowfield, and snow drifting on the wind.
// The elves will move in here.

use crate::draw::{lerp, lerp3, GpuVertex, VertexBuffers};
use crate::sim::{Rng, Vec2};
use crate::weather::Weather;
use std::f32::consts::TAU;

/// What a scene hears from the preferences.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prefs {
    pub share: f32, // this screen's share of one screen's budget (several monitors split it)
    pub zoom: f32,  // how big the stage looks: 1 = an elf mid-stage is an eighth of the screen tall
    pub strings: bool, // marionette strings on the puppets
    pub pan: f32,      // camera drift: 1 = mid-stage crosses the screen in 7.5 minutes, 0 still
    pub variety: f32,  // how far rolled elves stray from typical: 0 all alike, 1 as designed
    pub crowd: usize,  // how many elves wander (the cast first, strangers fill in)
    pub skill: f32,    // how well they decorate: 0 hopeless, 0.25 bad (home: comic), 1 expert
    pub shine: bool,   // the shine look: glitter on the snow (the shader's), baubles gleaming now and then (the scene's)
    pub temp: u8,      // temp::POLAR, NORMAL or WARM: how the cold is acted and lit; never the rules
    pub look_up: bool, // the camera looks up (and back a little) while the aurora is spectacular
    pub friends: bool, // the Great Bear: every elf a friend of wildlife (no bear eats it, no reindeer runs it down)
}

/// The temperature setting (PULP's thermometer). Normal is the scene as it always was.
pub mod temp {
    /// Polar midnight: frost on the trees; behaviour as normal.
    pub const POLAR: u8 = 0;
    pub const NORMAL: u8 = 1;
    /// Warm: shivers smaller and over sooner, a kinder light; the rules for lost clothes unchanged.
    pub const WARM: u8 = 2;
}

impl Default for Prefs {
    fn default() -> Self { Prefs { friends: false, share: 1.0, zoom: 1.0, strings: false, pan: 1.0, variety: 1.0, crowd: 8, skill: 0.25, shine: false, temp: temp::NORMAL, look_up: true } }
}

/// Whom a run of drawn triangles belongs to (the Space picker, session 4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Who {
    Elf { id: u64, seed: u64, cast: bool },               // the seed finds a cast elf's number key
    Kind { species: crate::livery::Species, id: u64 },     // one of a species (the tuner edits them all)
}

/// One actor's triangles in a frame: a run of `geo.indices` (whole triangles).
#[derive(Clone, Debug, PartialEq)]
pub struct Mark { pub who: Who, pub tris: std::ops::Range<usize> }

// roadmap: the topmost actor under a point. Things are drawn back to front,
// so the marks are walked from the last: the first whose triangles hold the
// point wins. A triangle holds a point when the point is on the same side
// of all three edges (either winding; a degenerate sliver holds nothing).
// `p` is in sim units (x across -aspect..aspect), the vertices in clip space.
pub fn pick<'a>(geo: &VertexBuffers<GpuVertex, u32>, marks: &'a [Mark], p: crate::sim::Vec2, aspect: f32) -> Option<&'a Mark> {
    let (px, py) = (p.x / aspect, p.y);
    let at = |i: u32| geo.vertices.get(i as usize).map(|v| v.pos);
    let holds = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| {
        let side = |u: [f32; 2], v: [f32; 2]| (v[0] - u[0]) * (py - u[1]) - (v[1] - u[1]) * (px - u[0]);
        let (d0, d1, d2) = (side(a, b), side(b, c), side(c, a));
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        area.abs() > 1e-12 && ((d0 >= 0.0 && d1 >= 0.0 && d2 >= 0.0) || (d0 <= 0.0 && d1 <= 0.0 && d2 <= 0.0))
    };
    marks.iter().rev().find(|m| {
        geo.indices.get(m.tris.clone()).unwrap_or(&[]).chunks_exact(3).any(|t| match (at(t[0]), at(t[1]), at(t[2])) {
            (Some(a), Some(b), Some(c)) => holds(a, b, c),
            _ => false,
        })
    })
}

pub trait Scene {
    /// Draw as `draw` does, also saying whose triangles are whose (the Space picker). Scenes with no actors
    /// mark nothing.
    fn draw_marked(&self, now: f32, aspect: f32, geo: &mut VertexBuffers<GpuVertex, u32>) -> Vec<Mark> {
        self.draw(now, aspect, geo);
        Vec::new()
    }
    /// An elf on stage, as designed (the picker adopts a stranger into a free number key). None: no such elf.
    fn design_of(&self, _id: u64) -> Option<crate::design::ElfDesign> { None }
    fn set_prefs(&mut self, prefs: &Prefs);
    /// The designer elves on stage, in key order (empty: all random). Scenes
    /// without elves ignore it.
    fn set_cast(&mut self, _cast: &[crate::design::ElfDesign]) {}
    /// How every species' parts are finished (livery.rs), shared by all the screens. Scenes without
    /// animals ignore it.
    fn set_shop(&mut self, _shop: std::rc::Rc<crate::livery::PaintShop>) {}
    /// Advance to `now` by `dt` seconds (at most the shell's step).
    fn update(&mut self, now: f32, dt: f32);
    /// Draw as at `now`, for a screen `aspect` wide per unit of height.
    fn draw(&self, now: f32, aspect: f32, geo: &mut VertexBuffers<GpuVertex, u32>);
    /// Which yard this screen shows (YARDS_PLAN.md). Scenes with one yard ignore it.
    fn set_yard(&mut self, _yard: Yard) {}
    /// The planting sign to stand in the world (PULP's ;), or none (the main screen's scene only).
    fn set_sign(&mut self, _sign: Option<crate::pulp::plaque::Sign>) {}
    /// This scene's sky, to be shared with the other screens' scenes (None: it has none to share).
    fn sky(&self) -> Option<std::rc::Rc<std::cell::RefCell<crate::sky::Sky>>> { None }
    /// Join another screen's sky, facing `face` degrees round from it; it steps the sky, this one only looks.
    fn share_sky(&mut self, _sky: std::rc::Rc<std::cell::RefCell<crate::sky::Sky>>, _face: f32) {}
    /// Take over a sky and step it (the tour's swap: the new main scene carries on the old one's sky, unbroken).
    fn adopt_sky(&mut self, _sky: std::rc::Rc<std::cell::RefCell<crate::sky::Sky>>) {}
    /// The tour's passage: how far through (0..1: the camera up into the turning sky and back down), or None.
    fn set_travel(&mut self, _p: Option<f32>) {}
}

// roadmap: yards (user, session 3, Saturday: "one monitor is populated by
// elves. One by running reindeer. One by penguins. One by three Bears. One by
// Aura."; "animal yards roll random at start (always include Elf green) and
// stay"; past five monitors, "we just keep creating low population animal
// yards"). One world's neighbouring yards: the elves' green, and four where
// the others live. Each is the same Green, its spawning set by the yard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Yard { Elves, Penguins, Reindeer, Bears, Aurora }

impl Yard {
    /// The animal yards, in the order a new monitor rolls from.
    pub const ANIMALS: [Yard; 4] = [Yard::Aurora, Yard::Penguins, Yard::Reindeer, Yard::Bears];
    pub fn name(self) -> &'static str {
        match self { Yard::Elves => "elves", Yard::Penguins => "penguins", Yard::Reindeer => "reindeer", Yard::Bears => "bears", Yard::Aurora => "aurora" }
    }
    /// The yards for `n` screens: `first` on the first (the elves', unless the settings say otherwise), then the
    /// others in a random order from `pick` (each a number 0..1), each once; past five, more animal yards (not the
    /// aurora: it's one sky), in turn. The aurora is sure to show only with the Great Bear on (it's then
    /// the main screen's); otherwise any yard may come up on the others (user, session 3: "provided aurora button is
    /// active. otherwise any yard could show on monitors n+1").
    // (the Great Bear makes the main screen the sky; the others still show every yard (user, session 3: "multiple
    //  monitors still display all the yards"): its gentleness is in the scenes, every elf a friend of wildlife)
    pub fn for_screens(first: Yard, n: usize, mut pick: impl FnMut() -> f32) -> Vec<Yard> {
        let mut rest: Vec<Yard> = [Yard::Elves].into_iter().chain(Yard::ANIMALS).filter(|y| *y != first).collect();
        let mut out = vec![first];
        while out.len() < n && !rest.is_empty() {
            let k = ((pick() * rest.len() as f32) as usize).min(rest.len() - 1);
            out.push(rest.remove(k));
        }
        let more: &[Yard] = &[Yard::Penguins, Yard::Reindeer, Yard::Bears];
        let mut k = 0;
        while out.len() < n { out.push(more[k % more.len()]); k += 1; }
        out
    }
}

/// The scene a fresh run (or a restart) gets.
pub fn new_scene(aspect: f32, seed: u64) -> Box<dyn Scene> {
    Box::new(crate::green::Green::new(aspect, seed))
}

// ---- blue hour: linear colours, the surface encodes on the way out ----
pub const SKY_TOP: [f32; 3] = [0.003, 0.004, 0.030];   // inky, near black overhead (user, session 3, Friday night: "inky near black at top"; was midnight blue [0.008, 0.010, 0.085])
/// The sky at the land's horizon line, below the mountains' valleys: the deep blue the valleys show (user: "to the current
/// deep blue at the base of the mountain valleys"). The grey-periwinkle SKY_LOW stays only in the land's haze.
pub const SKY_VALLEY: [f32; 3] = [0.024, 0.031, 0.140];
pub const SKY_LOW: [f32; 3] = [0.044, 0.056, 0.185];   // a bluer periwinkle at the horizon (was [0.050, 0.070, 0.140])
pub const SNOW_FAR: [f32; 3] = [0.070, 0.090, 0.160];  // the snowfield, hazed at the horizon...
pub const SNOW_NEAR: [f32; 3] = [0.100, 0.130, 0.200]; // ...and at the foot of the screen
const FLAKE_FAR: [f32; 3] = [0.20, 0.23, 0.32];
const WHITEST: [f32; 3] = [0.45, 0.50, 0.60];      // the nearest flake: white reads by contrast, not brightness
const HORIZON: f32 = 0.62;          // high: a ski-hill map view, the land fills the screen (session 2)
const HORIZON_DRIFT: f32 = 0.025;  // the horizon wanders this far...
const HORIZON_PERIOD: f32 = 97.0;  // ...over this many seconds: no edge holds still for burn-in
const FLAKES: usize = 280;
const FALL: (f32, f32) = (0.035, 0.16);    // fall speed, far .. near (sim units/s)
const SIZE: (f32, f32) = (0.0022, 0.0085); // flake radius, far .. near
const WIND_CARRY: f32 = 0.35;  // how much of the breeze a flake rides
const GUST_CARRY: f32 = 0.30;  // ...and of a passing gust
const FLUTTER: f32 = 0.03;     // its own side-to-side wander
const SNOW_SALT: u64 = 0x5_0F7;

pub fn horizon(now: f32) -> f32 {
    HORIZON + HORIZON_DRIFT * (TAU * now / HORIZON_PERIOD).sin()
}

/// One flake: across the screen as a share of its half-width (-1..1), up it,
/// and how near it is (0 far .. 1 near): nearness sets size, speed and brightness.
struct Flake { x: f32, y: f32, z: f32, phase: f32, parked: bool } // parked: landed and not renewed (the snow thinning)

pub struct Snowfall {
    flakes: Vec<Flake>,
    weather: Weather,
    drift: f32, // screen units/s the camera's pan slides near snow by (nearer flakes slide more)
    rng: Rng,
    aspect: f32, // the aspect it was born at (the weather's reach); drawing takes the screen's own
    shown: usize,
    want: f32,   // the share of `shown` falling (the sky's weather, looking up: 0 a lull, 1 all of it)
    dip: f32,    // how far below horizon(now) the scene has lowered the horizon (looking up at a big aurora: Green)
}

impl Snowfall {
    /// The scene's lowering of the horizon (screen units), so the sky band and the flakes agree with the camera.
    pub fn set_dip(&mut self, dip: f32) { self.dip = dip; }

    pub fn new(aspect: f32, seed: u64) -> Snowfall {
        let mut rng = Rng::new(seed ^ SNOW_SALT);
        let flakes = (0..FLAKES).map(|_| Flake { x: rng.signed(), y: -1.0 + 2.2 * rng.unit(), z: rng.unit(), phase: rng.unit() * TAU, parked: false }).collect();
        Snowfall { flakes, weather: Weather::new(Vec2::new(aspect, 1.0), seed), drift: 0.0, rng, aspect, shown: FLAKES, want: 1.0, dip: 0.0 }
    }

    /// The share of the snow to keep falling (0..1): it thins by not renewing what lands, and thickens by
    /// sending parked flakes in from above, never by popping flakes in or out mid-air.
    pub fn set_want(&mut self, w: f32) { self.want = w.clamp(0.0, 1.0); }

    /// How many flakes are in the air (not parked), of those shown.
    #[cfg(test)]
    pub fn falling(&self) -> usize { self.flakes.iter().take(self.shown).filter(|f| !f.parked).count()
    }
}

/// A full-width band from y0 down to y1, coloured c0 at its top and c1 at its foot.
fn band(geo: &mut VertexBuffers<GpuVertex, u32>, y0: f32, y1: f32, c0: [f32; 3], c1: [f32; 3]) {
    let (top, foot) = ([c0[0], c0[1], c0[2], 1.0], [c1[0], c1[1], c1[2], 1.0]);
    let base = geo.vertices.len() as u32;
    for (p, c) in [([-1.0, y0], top), ([1.0, y0], top), ([1.0, y1], foot), ([-1.0, y1], foot)] {
        geo.vertices.push(GpuVertex::flat(p, c));
    }
    geo.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

/// A flake: a little hexagon.
fn flake(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, c: Vec2, r: f32, rgb: [f32; 3]) {
    let color = [rgb[0], rgb[1], rgb[2], 0.9];
    let base = geo.vertices.len() as u32;
    geo.vertices.push(GpuVertex::flat([c.x / aspect, c.y], color));
    for k in 0..6 {
        let a = TAU * k as f32 / 6.0;
        geo.vertices.push(GpuVertex::flat([(c.x + r * a.cos()) / aspect, c.y + r * a.sin()], color));
    }
    for k in 0..6u32 { geo.indices.extend_from_slice(&[base, base + 1 + k, base + 1 + (k + 1) % 6]); }
}

impl Snowfall {
    /// The wind the snow is riding: everything light on stage rides the same one.
    pub fn weather(&self) -> &Weather { &self.weather }

    /// The pan's slide across the screen (screen units/s, at the nearest flakes).
    pub fn set_drift(&mut self, d: f32) { self.drift = d; }
}

impl Scene for Snowfall {
    fn set_prefs(&mut self, prefs: &Prefs) {
        self.shown = ((FLAKES as f32) * prefs.share.clamp(0.2, 1.0)).round() as usize;
    }

    // roadmap: the weather moves on; each flake falls at its nearness's speed and
    // rides the breeze and any passing gust (sampled where it is), plus a little
    // flutter of its own, all scaled by nearness so near snow crosses the screen
    // faster (parallax). Off a side, it wraps; landed (far flakes on the
    // horizon, near ones at the foot of the screen), it starts again above the
    // top, unless it's beyond the share wanted (the sky's lull, looking up):
    // then it parks, unseen, until the share wants it back, and it comes in
    // from above again.
    fn update(&mut self, now: f32, dt: f32) {
        self.weather.update(dt);
        let (a, h) = (self.aspect, horizon(now) - self.dip);
        let weather = &self.weather;
        let rng = &mut self.rng;
        let active = (self.shown as f32 * self.want).round() as usize;
        for (k, f) in self.flakes.iter_mut().enumerate() {
            if f.parked {
                if k < active { f.parked = false; f.y = 1.05 + 0.15 * rng.unit(); f.x = rng.signed(); }
                continue;
            }
            let near = lerp(0.3, 1.0, f.z);
            let push = weather.wind.scale(WIND_CARRY).add(weather.gust_at(Vec2::new(f.x * a, f.y)).scale(GUST_CARRY));
            let sway = FLUTTER * (now * 0.9 + f.phase).sin();
            f.x += ((push.x + sway) * near + self.drift * near) * dt / a;
            f.y -= (lerp(FALL.0, FALL.1, f.z) - 0.25 * push.y * near) * dt;
            if f.x > 1.05 { f.x -= 2.1 } else if f.x < -1.05 { f.x += 2.1 }
            if f.y < lerp(h - 0.25, -1.05, f.z) || f.y > 1.4 { // far flakes settle high on the far land, near ones at the foot
                f.y = 1.05 + 0.15 * rng.unit();
                f.x = rng.signed();
                f.parked = k >= active;
            }
        }
    }

    fn draw(&self, now: f32, aspect: f32, geo: &mut VertexBuffers<GpuVertex, u32>) {
        self.draw_sky(now, geo);
        self.draw_flakes(aspect, geo, 0.0, 1.01);
    }
}

impl Snowfall {
    /// The sky and the far snowfield: everything else stands in front of these.
    pub fn draw_sky(&self, now: f32, geo: &mut VertexBuffers<GpuVertex, u32>) {
        let h = horizon(now) - self.dip;
        band(geo, 1.0, h, SKY_TOP, SKY_VALLEY); // (was SKY_LOW: a grey line along the valleys)
        // below the land's horizon line, more sky: we look uphill, so a valley shows the sky behind it (user,
        // session 3: the "dark blue to light blue" line in the valleys). This was a haze band, "the land past the
        // farthest flat", which zoomed in showed through the near mountains' valleys as a flat, pale lake.
        band(geo, h, -1.0, SKY_VALLEY, SKY_VALLEY);
    }

    /// The flakes whose nearness is in lo..hi, far first: a scene draws the
    /// far ones behind its hills and puppets and the near ones in front.
    /// One flake as the snow draws it (its nearness 0 far .. 1 near): for snow that isn't falling (the snow folk).
    pub fn one_flake(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, at: Vec2, z: f32, alpha: f32) {
        let c = lerp3(FLAKE_FAR, WHITEST, z);
        let base = geo.vertices.len();
        flake(geo, aspect, at, lerp(SIZE.0, SIZE.1, z), c);
        for v in &mut geo.vertices[base..] { v.color[3] *= alpha; }
    }

    pub fn draw_flakes(&self, aspect: f32, geo: &mut VertexBuffers<GpuVertex, u32>, lo: f32, hi: f32) {
        let mut order: Vec<&Flake> = self.flakes.iter().take(self.shown).filter(|f| !f.parked && f.z >= lo && f.z < hi).collect();
        order.sort_by(|p, q| p.z.total_cmp(&q.z));
        for f in order {
            flake(geo, aspect, Vec2::new(f.x * aspect, f.y), lerp(SIZE.0, SIZE.1, f.z), lerp3(FLAKE_FAR, WHITEST, f.z));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // roadmap: the snow thins by not renewing: wanting none, flakes land and
    // park until within three minutes none are in the air (and none are drawn);
    // wanting a third again, about a third come back in from above.
    #[test]
    fn snow_thins_by_landing_and_comes_back_from_above() {
        let a = 16.0 / 9.0;
        let mut s = Snowfall::new(a, 5);
        let (mut t, dt) = (0.0, 0.1);
        s.set_want(0.0);
        let mut counts = vec![];
        while t < 180.0 { s.update(t, dt); t += dt; if (t % 20.0) < dt { counts.push(s.falling()); } }
        assert_eq!(s.falling(), 0, "thinned to nothing: {counts:?}");
        assert!(counts.windows(2).all(|w| w[1] <= w[0]), "fewer and fewer, never popping back: {counts:?}");
        let mut g = VertexBuffers::new();
        s.draw_flakes(a, &mut g, 0.0, 1.01);
        assert!(g.vertices.is_empty(), "none drawn");
        s.set_want(1.0 / 3.0);
        s.update(t, dt);
        let back = s.falling();
        assert!((FLAKES / 3 - 2..=FLAKES / 3 + 2).contains(&back), "{back} back of {FLAKES}");
        assert!(s.flakes.iter().filter(|f| !f.parked).all(|f| f.y > 0.5), "back in from above");
    }

    #[test]
    fn snow_keeps_falling_inside_the_scene_and_draws_clean() {
        let a = 16.0 / 9.0;
        let mut s = Snowfall::new(a, 7);
        let mut now = 0.0;
        for _ in 0..3000 { now += 1.0 / 30.0; s.update(now, 1.0 / 30.0); } // 100 s: gusts come and go
        for f in &s.flakes {
            assert!(f.x.is_finite() && f.y.is_finite() && f.x.abs() <= 1.06 && f.y <= 1.4 && f.y >= -1.2);
        }
        let mut g: VertexBuffers<GpuVertex, u32> = VertexBuffers::new();
        s.draw(now, a, &mut g);
        assert!(g.indices.iter().all(|&i| (i as usize) < g.vertices.len()));
        assert!(g.vertices.iter().all(|v| v.pos.iter().chain(v.color.iter()).all(|x| x.is_finite())));
        // the house rule: no bright whites, anywhere
        assert!(g.vertices.iter().all(|v| v.color[..3].iter().all(|c| *c <= 0.61)), "white must read by contrast");
        s.set_prefs(&Prefs { share: 0.5, ..Prefs::default() });
        let mut h: VertexBuffers<GpuVertex, u32> = VertexBuffers::new();
        s.draw(now, a, &mut h);
        assert!(h.vertices.len() < g.vertices.len(), "a shared screen draws less");
    }
}
