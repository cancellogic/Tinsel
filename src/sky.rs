// sky — the night over the green (user, session 3): the zodiac on the
// horizon, the moon, the aurora, ink-black clouds with silver linings; and
// the light they cast (handed to light.rs).
//
// The conceit: a very, very tall ridge at the North Pole at the equinox, kept
// at night ("I'm lying to myself about art direction here"). At the pole the
// celestial equator lies on the horizon, so a star's altitude is its
// declination and its azimuth turns with the sky; the zodiac (and the moon,
// which keeps to it) rides a band around the horizon, high in Gemini, low in
// Sagittarius. The ridge's height dips the horizon (DIP), so a bit more than
// half the zodiac is up; the low end of Scorpius and Sagittarius slips behind
// the far mountains. The sky wheels sideways along the horizon (a full turn in
// WHEEL seconds, quick enough to notice within a minute or so).
//
// Screen mapping: azimuth across (KX screen units a degree; about 200 degrees
// across a 16:9 screen), altitude up from the horizon line (KY a degree,
// squeezed into the strip of sky above the high horizon). Nothing in the sky
// is bright and nothing holds still: stars twinkle and drift, the moon
// drifts, the aurora breathes and folds, clouds sail.

use crate::draw::GpuVertex;
use crate::sim::{Rng, Vec2};
use crate::zodiac_stars::ZODIAC;
use lyon::tessellation::VertexBuffers;
use std::f32::consts::{PI, TAU};

const WHEEL: f32 = 2700.0;        // seconds for the sky to turn once (45 min)
const DIP: f32 = 13.0;            // degrees the tall ridge dips the horizon: the northern 4/7 of the zodiac is up, all
                                  // sixteen stars of each of its seven signs (Virgo's lowest, -11, just clears)
const ALT_SQUEEZE: f32 = 1.0;
pub const ALT_TOP: f32 = 49.0;        // the top of the screen, degrees above the sky's horizon (Gemini's highest, +34, fits)
const SKY_LIFT: f32 = 0.08;       // the sky's horizon sits this far above the land's horizon line: at the mountains' tops
const SPAN: f32 = 100.0;          // degrees of azimuth across the screen (16:9): about three signs at a time (user)
const OBLIQUITY: f32 = 23.44;     // the ecliptic's tilt to the equator (degrees)
const SYNODIC: f64 = 29.530588853;
const NEW_MOON_J2000: f64 = 5.7597; // days after J2000.0 of a known new moon (2000-01-06 18:14 UTC)
const MOON_R: f32 = 0.032;        // the moon's radius on screen (an art size: the real one is a speck)
const CLOUDS: usize = 4;
const CLOUD_FLAT: f32 = 0.4;      // a cloud puff's height to its width (user: "half to third height and same width": cloud on the horizon)
// the aurora (user, session 3, Saturday: "real aura twist and serpentine sinuous curtaining swirls in the sky, and
// rarely confine themselves to a single viewing band ... overhead to horizon, frequently"; "the sky should swing (not
// especially predictably) between no aura visible and spectacular aura over a couple minutes"; "the ribbon path can
// change between appearances"; "the base of ruffled curtains should be visible"; "slow and subtle but present"; any
// direction). See new_curtain and the drawing.
const CURTAINS: usize = 5;
/// The activity at which each curtain shows (fading in over GATE_SOFT above it): the more of them, the bigger the night.
const GATE: [f32; CURTAINS] = [0.04, 0.22, 0.42, 0.62, 0.80];
const GATE_SOFT: f32 = 0.15;
const OPENING: f32 = 0.5;             // the activity a run opens with (two curtains or so: present, not the grand show)
const OPENING_UNTIL: (f32, f32) = (60.0, 150.0); // held until the first, handed over to the night by the second (s)
const ACTIVITY_SWING: f32 = 75.0;  // seconds: the activity noise's grain (a dark sky to a spectacular one in a couple of minutes)
const HEM: (f32, f32) = (4.0, 36.0); // a hem's altitude range (degrees over the land's skyline, Sky::aurora_screen): just over the ridge (a low one dips behind a peak) .. high, its rays off the top; the base in view
const RUFFLE: f32 = 1.8;           // degrees: the hem's ruffle across the path
const PATH_DRIFT: f32 = 5.0;       // degrees: how far a control point wanders (slowly, on the aurora's clock)
const COLS: usize = 64;            // columns along a curtain
const FOLD_GLOW: f32 = 0.8;        // how much brighter a curtain burns where its path runs straight up or down (seen edge-on)
const RAY_DRIFT: f32 = 0.35;       // how fast the rays creep along a curtain (noise cells per aurora-second)
const CURTAIN_LIFE: (f32, f32) = (150.0, 360.0); // seconds a curtain lives (user: "slowly shifty and ever changing")
const CURTAIN_FADE: f32 = 30.0;
const TEMPO_MIN: f32 = 0.05;      // the aurora at its stillest: a twentieth of its flowing pace
const STAR_RGB: [f32; 3] = [0.50, 0.52, 0.56];
const MOON_RGB: [f32; 3] = [0.56, 0.58, 0.61];
const CLOUD_INK: [f32; 4] = [0.006, 0.007, 0.016, 1.0]; // opaque: overlapping puffs mustn't show their seams
const SILVER: [f32; 3] = [0.50, 0.53, 0.58];

/// One curtain of the aurora: where it hangs, how wide, its colour mix and its clocks.
struct Curtain { az: f32, pts: Vec<(f32, f32)>, drift: f32, phase: f32, pink: f32, patches: Vec<Patch>, born: f32, life: f32, gate: f32, shown: bool }
/// A bright stretch of a curtain (user: "spots (stretches) that are quite bright and spots that dim... bright spots should move"): where along it (0..1, wandering), how wide, its own clocks.
struct Patch { speed: f32, width: f32, phase: f32, hue: f32 } // hue: 0 green .. 1 pink (its stretch, and the light it casts, take it)
/// One ink-black cloud: where it is, its lobes (offsets and radii, degrees), how fast it sails.
struct Cloud { az: f32, alt: f32, lobes: Vec<(f32, f32, f32)>, speed: f32 }

/// What the sky casts on the land this frame (light.rs applies it).
#[derive(Clone, Debug, Default)]
pub struct Light {
    pub moon: f32,                        // 0..1: moonlight reaching the land (phase, up, not behind cloud)
    pub moon_x: f32,                      // the moon's screen x (the land on its side catches more)
    pub aurora: Vec<(f32, f32, [f32; 3])>, // each curtain: screen x, half-width (screen), colour x strength
    pub warm: f32,                        // 0..1: the warm setting's kinder light (the scene sets it; the sky never does)
}

pub struct Sky {
    days0: f64,          // days after J2000.0 when the run began (the real date: the moon's phase)
    clock: f32,
    aclock: f32,         // the aurora's own time: it runs at the storm's tempo (sometimes flowing, often near still)
    curtains: Vec<Curtain>,
    pub strings: bool, // the aurora's own marionette strings (when the elves' show)
    clouds: Vec<Cloud>,
    rng: Rng,
    cover: f32,          // 0..1: how much of the moon the clouds hide (worked out as they're drawn)
    floor: Option<f32>,  // the land's skyline on screen (smoothed; the scene measures it): the aurora's zero altitude
    night: f32,          // where in the activity noise this run's night starts (seconds): each run its own night
    pub face: f32,       // degrees round from the shared facing: the screen being drawn (yards: one sky, many windows)
    pub top: f32,        // degrees above the sky's horizon at the screen's top (ALT_TOP; the aurora yard looks up nearer the zenith)
    pub turn: f32,       // degrees the tour's passage has turned the sky (0..360 through one; 0 between)
    pub show_ghosts: bool, // this screen shows them (the aurora yard only: user, session 3, keep them apart from the green's jokes)
    pub ghosts: Vec<GhostShape>, // aurora ghosts: curtains hung from a puppet's underside (the scene shapes them: green_ghost.rs)
}

/// A star as the sky draws it (from either catalogue).
struct Star4 { ra: f32, dec: f32, mag: f32, ci: f32 }

/// An aurora ghost's shape for this frame (shaped by the scene, drawn by the sky as a curtain: Sky::draw_ghost).
#[derive(Clone, Debug, Default)]
pub struct GhostShape {
    pub az: f32,       // its middle's bearing
    pub alt: f32,      // its lowest point's altitude (degrees above the skyline)
    pub width: f32,    // degrees across
    pub glow: f32,     // 0..1: fading in and out (and with the display's strength)
    pub hue: f32,      // 0 green .. 1 pink
    pub body: f32,     // 0..1: how much dimmer the rays above its outline than the body (0: the plain underside trick)
    pub seed: f32,     // its own ray pattern
    pub lo: Vec<f32>,  // per column across: its underside, in widths above its lowest point
    pub hi: Vec<f32>,  // ...and its top
    pub flare: Vec<f32>, // per column, 0..1: brighter, its rays reaching higher (the sky fox's tail lighting the curtain); empty for none
}

/// Degrees of azimuth across the screen (tests may try others: SKY_SPAN).
fn span() -> f32 { if cfg!(test) { std::env::var("SKY_SPAN").ok().and_then(|v| v.parse().ok()).unwrap_or(SPAN) } else { SPAN } }

fn wrap180(a: f32) -> f32 { (a + 180.0).rem_euclid(360.0) - 180.0 }

impl Sky {
    pub fn new(seed: u64, days0: f64) -> Sky {
        let rng = Rng::new(seed ^ 0x5_C1E5);
        let curtains = Vec::new();
        let mut s = Sky { days0, clock: 0.0, aclock: 0.0, curtains, clouds: Vec::new(), rng, cover: 0.0, strings: false, floor: None, night: 0.0, face: 0.0, top: ALT_TOP, turn: 0.0, show_ghosts: false, ghosts: Vec::new() };
        s.night = 100_000.0 * s.rng.unit();
        for _ in 0..CLOUDS { let az = 360.0 * s.rng.unit(); let c = s.new_cloud(az); s.clouds.push(c); }
        for k in 0..CURTAINS { let az = 0.6 * span() * s.rng.signed(); let mut c = s.new_curtain(az, GATE[k]); c.born -= c.life * s.rng.unit(); s.curtains.push(c); }
        s
    }

    /// Days after J2000.0 now, from the system clock (the moon's phase is today's).
    pub fn days_now() -> f64 {
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0);
        secs / 86400.0 - 10957.5
    }

    // roadmap: a curtain is a path through the sky, fresh at each appearance: a
    // walk of 5-7 control points (azimuth offset, altitude) from a random
    // start, each step turning the heading by up to 75 degrees either way, so
    // one path runs level, another climbs, another doubles back into an S or
    // hooks at its end; its altitude reflected inside HEM, so its base stays
    // in view (or dips behind the ridge); its middle on `az`, which can be
    // anywhere in the sky. Altitude moves at 0.6 of the step (curtains lie
    // more along the sky than up it). It lives a few minutes, shows only
    // while the activity is over its `gate`, and has two or three bright
    // patches wandering along it.
    fn new_curtain(&mut self, az: f32, gate: f32) -> Curtain {
        let patches = (0..2 + self.rng.below(2) as usize).map(|_| Patch { speed: 0.03 + 0.06 * self.rng.unit(), width: 0.08 + 0.1 * self.rng.unit(), phase: self.rng.unit() * 100.0, hue: if self.rng.unit() < 0.5 { 0.1 * self.rng.unit() } else { 0.7 + 0.3 * self.rng.unit() } }).collect();
        let n = 5 + self.rng.below(3) as usize;
        let step = (60.0 + 80.0 * self.rng.unit()) / (n - 1) as f32;
        let mut heading = self.rng.unit() * std::f32::consts::TAU;
        let mut p = (0.0f32, HEM.0 + 6.0 + (HEM.1 - HEM.0 - 10.0) * self.rng.unit());
        let mut pts = vec![p];
        for _ in 1..n {
            heading += 1.3 * self.rng.signed();
            let mut q = (p.0 + step * heading.cos(), p.1 + 0.6 * step * heading.sin());
            if q.1 > HEM.1 { q.1 = 2.0 * HEM.1 - q.1; heading = -heading; }
            if q.1 < HEM.0 { q.1 = 2.0 * HEM.0 - q.1; heading = -heading; }
            pts.push(q);
            p = q;
        }
        let mid = pts.iter().map(|q| q.0).sum::<f32>() / n as f32;
        for q in &mut pts { q.0 -= mid; }
        Curtain { az, pts, drift: 1.2 * self.rng.signed(), phase: self.rng.unit() * 100.0, pink: self.rng.unit(), patches, born: self.clock, life: CURTAIN_LIFE.0 + (CURTAIN_LIFE.1 - CURTAIN_LIFE.0) * self.rng.unit(), gate, shown: false }
    }
    // roadmap: the storm's moods (user: "aura have unpredictable timing,
    // sometimes they flow, sometimes they move so slow its hard to notice
    // everything is in flux"). Two slow wanderings of the real clock, each a
    // few unrelated sines (periods of minutes, so they never quite repeat):
    // the tempo, biased toward near-still (TEMPO_MIN) with spells of flowing
    // (1, the old pace); and the activity, quiet spells and surges, scaling
    // how bright the whole display burns (a once-a-decade storm: mostly high).
    pub fn tempo(&self) -> f32 {
        let c = self.clock;
        let s = 0.5 + 0.5 * (0.55 * (c / 173.0).sin() + 0.3 * (c / 61.0 + 1.3).sin() + 0.15 * (c / 23.0 + 4.1).sin());
        TEMPO_MIN + (1.0 - TEMPO_MIN) * s.powf(2.2)
    }
    // (revised, session 3 Saturday: the activity no longer a pair of sines but value noise of the clock,
    // three octaves, mapped so a fair share of the time it is nothing at all and now and then everything)
    // (and, after the M5 Mac showed nothing: the noise was read from the same place every run, and every run
    // opened with three dark minutes. Now each run starts at its own `night`, and an opening aurora, OPENING
    // strong, holds for the first minute and hands over to the noise by OPENING_UNTIL.)
    pub fn activity(&self) -> f32 {
        let c = (self.clock + self.night) / ACTIVITY_SWING;
        let n = 0.6 * crate::draw::vnoise(c, 3.1) + 0.3 * crate::draw::vnoise(c * 2.1, 7.7) + 0.1 * crate::draw::vnoise(c * 4.3, 1.9);
        let opening = OPENING * (1.0 - crate::draw::smoothstep(OPENING_UNTIL.0, OPENING_UNTIL.1, self.clock));
        crate::draw::smoothstep(0.34, 0.70, n).max(opening)
    }
    /// A patch's colour: green .. pink.
    fn hue_rgb(hue: f32) -> [f32; 3] { mix([0.08, 0.52, 0.24], [0.52, 0.10, 0.36], hue) }

    /// A curtain's presence (0..1): fading in after it's born, out before it dies, and only while the activity is over its gate.
    fn presence(&self, c: &Curtain) -> f32 {
        let age = self.clock - c.born;
        let life = ((age / CURTAIN_FADE).min((c.life - age) / CURTAIN_FADE)).clamp(0.0, 1.0);
        life * crate::draw::smoothstep(c.gate, c.gate + GATE_SOFT, self.activity())
    }

    // roadmap: a curtain's hem now, COLS+1 points (azimuth, altitude, distance
    // along it in degrees). The control points each wander PATH_DRIFT on slow
    // noise of the aurora's clock (subtle, present); a Catmull-Rom spline
    // through them; then the ruffle: each point pushed across the path (the
    // normal to its tangent) by two octaves of noise along its length,
    // drifting slowly. Noise, not sines: the path never settles into a wave.
    fn hem(&self, c: &Curtain) -> Vec<(f32, f32, f32)> {
        let t = self.aclock;
        let vn = |x: f32, y: f32| 2.0 * crate::draw::vnoise(x, y) - 1.0;
        let pts: Vec<(f32, f32)> = c.pts.iter().enumerate().map(|(k, q)| {
            let s = k as f32 * 7.3 + c.phase;
            (c.az + q.0 + PATH_DRIFT * vn(t * 0.012, s), (q.1 + 0.6 * PATH_DRIFT * vn(t * 0.012 + 40.0, s)).clamp(HEM.0, HEM.1))
        }).collect();
        let n = pts.len();
        let at = |i: isize| pts[i.clamp(0, n as isize - 1) as usize];
        let mut out: Vec<(f32, f32, f32)> = (0..=COLS).map(|j| {
            let u = j as f32 / COLS as f32 * (n - 1) as f32;
            let i = (u.floor() as isize).min(n as isize - 2);
            let f = u - i as f32;
            let (p0, p1, p2, p3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
            let cr = |a: f32, b: f32, c2: f32, d: f32| 0.5 * (2.0 * b + (c2 - a) * f + (2.0 * a - 5.0 * b + 4.0 * c2 - d) * f * f + (3.0 * b - a - 3.0 * c2 + d) * f * f * f);
            (cr(p0.0, p1.0, p2.0, p3.0), cr(p0.1, p1.1, p2.1, p3.1), 0.0)
        }).collect();
        let mut s = 0.0;
        for j in 1..out.len() { let (a, b) = (out[j - 1], out[j]); s += ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt(); out[j].2 = s; }
        let base = out.clone();
        for j in 0..out.len() {
            let (a, b) = (base[j.saturating_sub(1)], base[(j + 1).min(base.len() - 1)]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let len = (dx * dx + dy * dy).sqrt().max(1e-4);
            let r = RUFFLE * (0.7 * vn(base[j].2 * 0.12 + t * 0.05, c.phase) + 0.3 * vn(base[j].2 * 0.35 - t * 0.08, c.phase + 9.0));
            out[j].0 += -dy / len * r;
            out[j].1 = (out[j].1 + dx / len * r).max(HEM.0 - 2.0);
        }
        out
    }
    /// How tall a curtain's rays stand from a hem at `alt`: a low hem is far off, short; a high one near, its rays off the top.
    fn reach(alt: f32, ray: f32) -> f32 { 14.0 + 0.9 * (alt - HEM.0) + 10.0 * ray }

    fn new_cloud(&mut self, az: f32) -> Cloud {
        let n = 4 + self.rng.below(4) as usize;
        let size = 1.8 + 1.8 * self.rng.unit();
        let lobes = (0..n).map(|k| {
            let t = k as f32 / (n - 1).max(1) as f32 - 0.5;
            (t * size * 2.6 + 1.2 * self.rng.signed(), 0.6 * CLOUD_FLAT * size * (1.0 - 2.0 * t.abs()) * self.rng.unit(), size * (0.55 + 0.5 * (1.0 - 2.0 * t.abs())))
        }).collect();
        Cloud { az, alt: 8.0 + 30.0 * self.rng.unit(), lobes, speed: 0.6 + 0.8 * self.rng.unit() }
    }

    // roadmap: a step: the sky's clock; clouds sail on the wind (degrees of
    // azimuth a second), and one that's sailed well out of view is replaced
    // by a fresh one just over the edge upwind; curtains wander slowly.
    pub fn step(&mut self, dt: f32, wind: f32, h: f32, aspect: f32) {
        self.clock += dt;
        let tempo = self.tempo();
        self.aclock += dt * tempo;
        self.cover = self.moon_cover(h, aspect);
        let view = self.view_az();
        let push = 0.35 * (0.3 + wind.abs()) * if wind >= 0.0 { 1.0 } else { -1.0 };
        for k in 0..self.clouds.len() {
            let c = &mut self.clouds[k];
            c.az = (c.az + push * c.speed * dt).rem_euclid(360.0);
            if wrap180(c.az - view).abs() > 0.5 * span() + 40.0 && self.rng.unit() < 0.2 * dt {
                let side = if push >= 0.0 { -1.0 } else { 1.0 };
                let az = (view + side * (0.5 * span() + 25.0)).rem_euclid(360.0);
                self.clouds[k] = self.new_cloud(az);
            }
        }
        for c in &mut self.curtains { c.az = (c.az + c.drift * dt * tempo).rem_euclid(360.0); }
        // a curtain whose life is over, or that has faded away with the activity, comes back as a fresh path
        // somewhere across the view (any direction: we're far enough north)
        for k in 0..self.curtains.len() {
            let p = self.presence(&self.curtains[k]);
            if p > 0.05 { self.curtains[k].shown = true; }
            let over = self.clock - self.curtains[k].born > self.curtains[k].life;
            if over || (self.curtains[k].shown && p < 0.005) {
                let az = view + (0.5 * span() + 15.0) * self.rng.signed();
                let gate = self.curtains[k].gate;
                self.curtains[k] = self.new_curtain(az, gate);
            }
        }
    }

    // roadmap: the aurora's own heights (session 3, Saturday). The stars and
    // moon keep their band (zero altitude at the mountaintops' line, ALT_TOP at
    // the top of the screen, at any zoom), but the aurora is weather, not
    // stars: its zero is the land's skyline as the scene measures it each step
    // (Ground::skyline, smoothed here over a second or so), so zoomed out its
    // curtains hang in the open sky that opens up, and its bases stay above
    // the ridge. Without a measure (tests, a bare sky), the star band's zero.
    /// The skyline smoothed over a second or so (each screen keeps its own: its own mountains).
    pub fn smooth_floor(was: Option<f32>, skyline: Option<f32>, dt: f32) -> Option<f32> {
        match (was, skyline) {
            (Some(f), Some(s)) => Some(f + (s - f) * (1.0 - (-dt / 1.2).exp())),
            (None, s) => s,
            (f, None) => f,
        }
    }
    /// Seconds this sky has run (its own clock, stepped by the lead screen alone). Tests ask it.
    #[cfg(test)]
    pub fn clock(&self) -> f32 { self.clock }
    /// Set the skyline as it is (a screen about to draw, sharing this sky).
    pub fn use_floor(&mut self, floor: Option<f32>) { self.floor = floor; }
    /// How many degrees of sky a screen spans across (any shape: SPAN).
    pub fn span_across() -> f32 { span() }
    fn aurora_screen(&self, az: f32, alt: f32, h: f32, aspect: f32) -> Vec2 {
        let floor = self.floor.unwrap_or(h + SKY_LIFT).clamp(h - 1.0, 0.9);
        Vec2::new(-wrap180(az - self.view_az()) * Sky::kx(aspect), floor + alt * (0.99 - floor) / ALT_TOP) // (the aurora keeps the band's scale: on a screen that looks up higher, its curtains reach higher)
    }

    /// The compass bearing at the middle of the screen: the sky wheels by.
    fn view_az(&self) -> f32 { (self.clock / WHEEL * 360.0 + self.turn + self.face).rem_euclid(360.0) }

    /// A point of the sky (azimuth, altitude: degrees) on the screen, in screen units (x across -aspect..aspect).
    fn to_screen(&self, az: f32, alt: f32, h: f32, aspect: f32) -> Vec2 {
        let kx = Sky::kx(aspect);
        let hs = h + SKY_LIFT;
        let ky = (0.99 - hs) / self.top;
        // (facing the horizon, east is to the left: right ascension, and so azimuth on the sky, increases leftward;
        //  the first draft had it rightward, every constellation mirrored)
        Vec2::new(-wrap180(az - self.view_az()) * kx, hs + alt * ALT_SQUEEZE * ky)
    }
    fn kx(aspect: f32) -> f32 { 2.0 * aspect / span() }

    /// Where a star of the sphere (right ascension hours, declination degrees) stands: at the pole, its altitude is its declination.
    fn radec(&self, ra: f32, dec: f32, h: f32, aspect: f32) -> Vec2 { self.to_screen(ra * 15.0, dec + DIP, h, aspect) }

    // roadmap: the moon (days after J2000.0). Its age from a known new moon
    // and the synodic month; the sun's mean ecliptic longitude; the moon's,
    // the sun's plus its elongation (age as a share of 360); both turned from
    // the ecliptic to right ascension and declination (latitude 0: the moon's
    // own 5 degrees is lost in the art). Returns (elongation degrees, moon
    // ra hours, dec, sun ra hours, sun dec).
    fn moon_now(&self) -> (f32, f32, f32, f32, f32) {
        let d = self.days0 + self.clock as f64 / 86400.0;
        let age = (d - NEW_MOON_J2000).rem_euclid(SYNODIC);
        let elong = (age / SYNODIC * 360.0) as f32;
        let sun_lon = (280.46 + 0.985_647_4 * d).rem_euclid(360.0) as f32;
        let eq = |lon: f32| -> (f32, f32) {
            let (l, e) = (lon.to_radians(), OBLIQUITY.to_radians());
            let ra = (e.cos() * l.sin()).atan2(l.cos()).to_degrees().rem_euclid(360.0) / 15.0;
            let dec = (e.sin() * l.sin()).asin().to_degrees();
            (ra, dec)
        };
        let (mra, mdec) = eq(sun_lon + elong);
        let (sra, sdec) = eq(sun_lon);
        (elong, mra, mdec, sra, sdec)
    }

    /// How much of the moon is lit (0 new .. 1 full).
    pub fn illumination(&self) -> f32 { let (e, ..) = self.moon_now(); 0.5 * (1.0 - e.to_radians().cos()) }

    // roadmap: what the sky casts this frame: moonlight (lit share x up above
    // the horizon x not behind cloud), from the moon's screen x; each aurora
    // curtain's colour x its breathing, at its screen x.
    pub fn light(&self, now_h: f32, aspect: f32) -> Light {
        let (_, mra, mdec, ..) = self.moon_now();
        let lit = self.illumination();
        let up = ((mdec + DIP) / 8.0).clamp(0.0, 1.0);
        let mp = self.radec(mra, mdec, now_h, aspect);
        let moon = lit * up * (1.0 - self.cover);
        // each curtain's bright patches light the land below them, moving with them
        // (out of view behind the mountains or not: the light still falls)
        let mut aurora = Vec::new();
        for c in &self.curtains {
            let (rgb, k) = self.curtain_look(c);
            if k <= 0.0 { continue; }
            let hem = self.hem(c);
            let length = hem.last().map_or(1.0, |q| q.2);
            for p in &c.patches {
                let (at, pulse) = self.patch_now(p);
                let q = hem[((at.clamp(0.0, 1.0) * COLS as f32).round() as usize).min(COLS)];
                let pos = self.aurora_screen(q.0, q.1 + 12.0, now_h, aspect);
                let half = (p.width * length * Sky::kx(aspect)).max(0.25) + 0.6;
                let w = k * pulse;
                let col = Sky::hue_rgb(p.hue);
                let _ = rgb;
                if pos.x.abs() < aspect + half { aurora.push((pos.x, half, [col[0] * w, col[1] * w, col[2] * w])); }
            }
        }
        Light { moon, moon_x: mp.x, aurora, warm: 0.0 }
    }

    /// Where a curtain's bright patch is now (0..1 along it) and how bright (0..1, pulsing).
    fn patch_now(&self, p: &Patch) -> (f32, f32) {
        let t = self.aclock;
        let at = 0.5 + 0.45 * (t * p.speed + p.phase).sin() * (0.7 + 0.3 * (t * p.speed * 2.7 + p.phase).cos());
        let pulse = 0.55 + 0.45 * (t * 0.31 + p.phase * 1.7).sin().max(-0.6);
        (at, pulse)
    }
    /// A curtain's brightness at `f` along it: dim between its bright patches, quite bright in them.
    fn bright_at(&self, c: &Curtain, f: f32) -> f32 {
        0.12 + c.patches.iter().map(|p| { let (at, pulse) = self.patch_now(p); let d = (f - at) / p.width; 0.95 * pulse * (-d * d).exp() }).sum::<f32>()
    }

    /// A curtain's colour now (greens, pinks and reds) and its breathing strength (0..1).
    fn curtain_look(&self, c: &Curtain) -> ([f32; 3], f32) {
        let t = self.aclock * 0.05 + c.phase;
        let breathe = 0.5 + 0.5 * (t.sin() * 0.7 + (t * 2.3).sin() * 0.3);
        let surge = ((t * 0.37).sin() * 3.0 - 2.2).max(0.0); // now and then it flares
        let k = ((0.25 + 0.6 * breathe + 0.5 * surge) * self.activity()).min(1.0) * self.presence(c);
        let pink = (c.pink + 0.3 * (t * 0.6).sin()).clamp(0.0, 1.0);
        let green = [0.08, 0.50, 0.26];
        let rose = [0.48, 0.12, 0.34];
        (mix(green, rose, 0.45 * pink), k)
    }

    // roadmap: draw the sky, far to near: the zodiac (each star a small
    // ring, its size and brightness by magnitude, tinted by colour index,
    // twinkling); the moon (earthshine disc, then the lit part: the limb
    // toward the sun's side, back along the terminator ellipse); the aurora
    // (each curtain a folded ribbon of columns, bright green at its hem,
    // fading through pink to red and nothing above, raying); the clouds over
    // them (every lobe's silver rim first, brightest on the side toward the
    // moon and the nearer the moon, glimmering; then every lobe's ink). The
    // moon's cover by cloud is worked out here for the light.
    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, h: f32, aspect: f32) {
        let t = self.clock;
        // stars: the zodiac's, and (seen only when the screen looks up high enough) the brighter ones north of it
        let north = crate::northern_stars::NORTH.iter().map(|s| (s.ra, s.dec, s.mag, s.ci));
        for (i, s) in ZODIAC.iter().map(|s| (s.ra, s.dec, s.mag, s.ci)).chain(north).enumerate() {
            let s = Star4 { ra: s.0, dec: s.1, mag: s.2, ci: s.3 };
            let p = self.radec(s.ra, s.dec, h, aspect);
            if p.x.abs() > aspect + 0.05 || p.y < h + SKY_LIFT - 0.005 || p.y > 1.02 { continue; }
            let bright = (10f32.powf(-0.4 * (s.mag - 1.0))).clamp(0.12, 1.0).powf(0.35);
            let tw = 0.75 + 0.25 * (t * (1.3 + (i % 7) as f32 * 0.37) + i as f32).sin();
            let tint = if s.ci < 0.2 { [0.86, 0.94, 1.0] } else if s.ci > 1.2 { [1.0, 0.86, 0.68] } else { [1.0, 0.97, 0.92] };
            let k = bright * tw;
            let rgb = [STAR_RGB[0] * tint[0] * k, STAR_RGB[1] * tint[1] * k, STAR_RGB[2] * tint[2] * k];
            disc(geo, aspect, p, 0.0018 + 0.0032 * bright, [rgb[0], rgb[1], rgb[2], 1.0], 8);
            // the brighter ones glint: four fine points (no snowflake has them), twinkling
            if s.mag < 3.2 {
                let len = (0.006 + 0.012 * bright) * tw;
                let w = 0.0012;
                for (dx, dy) in [(len, 0.0), (0.0, len)] {
                    let base = geo.vertices.len() as u32;
                    let col = [rgb[0], rgb[1], rgb[2], 0.9];
                    for q in [Vec2::new(p.x - dx, p.y - dy), Vec2::new(p.x + dy.signum() * w + dx * 0.0, p.y + dx.signum() * w), Vec2::new(p.x + dx, p.y + dy), Vec2::new(p.x - dy.signum() * w, p.y - dx.signum() * w)] {
                        geo.vertices.push(GpuVertex::flat([q.x / aspect, q.y], col));
                    }
                    geo.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
                }
            }
        }
        // the moon
        let (e, mra, mdec, sra, _) = self.moon_now();
        let mp = self.radec(mra, mdec, h, aspect);
        if mp.x.abs() < aspect + MOON_R && mp.y > h + SKY_LIFT - MOON_R {
            let sun_side = if wrap180(sra * 15.0 - mra * 15.0) >= 0.0 { 1.0 } else { -1.0 };
            disc(geo, aspect, mp, MOON_R * 2.2, [0.06, 0.07, 0.11, 0.25], 24); // a faint halo
            disc(geo, aspect, mp, MOON_R, [0.035, 0.04, 0.065, 1.0], 24);       // earthshine
            let k = e.to_radians().cos();
            let n = 16;
            let mut lit: Vec<Vec2> = Vec::with_capacity(2 * n + 2);
            for j in 0..=n { let a = -PI / 2.0 + PI * j as f32 / n as f32; lit.push(Vec2::new(mp.x + sun_side * MOON_R * a.cos(), mp.y + MOON_R * a.sin())); }
            for j in (0..=n).rev() { let a = -PI / 2.0 + PI * j as f32 / n as f32; lit.push(Vec2::new(mp.x + sun_side * MOON_R * k * a.cos(), mp.y + MOON_R * a.sin())); }
            strip_fill(geo, aspect, &lit, n, [MOON_RGB[0], MOON_RGB[1], MOON_RGB[2], 1.0]);
        }
        // the aurora (on its own clock): each curtain a ribbon hung from its hem (Sky::hem), COLS columns, four rows
        // up: a bright hem (green, or pink in a pink stretch), then fading through pink to red and nothing. The rays
        // stand straight up (in this sky's projection, lines toward overhead are verticals); a hem high in the sky
        // is near and its rays tall, one low is far and short. Where the path doubles back the sheet overlaps itself
        // and burns brighter: the folds. Its ends taper in brightness and height (fraying), not cut off.
        let t = self.aclock;
        let lighten_from = geo.indices.len() as u32; // the aurora's stretch: drawn with the lighten blend (draw::mark_lighten)
        for c in &self.curtains {
            let (rgb, k) = self.curtain_look(c);
            if k <= 0.0 { continue; }
            let hem = self.hem(c);
            let base = geo.vertices.len() as u32;
            for (j, &(az, hem_alt, along_deg)) in hem.iter().enumerate() {
                let f = j as f32 / COLS as f32;
                let ray = 0.25 + 0.75 * ((f * 63.0 + t * 1.4 + c.phase).sin() * (f * 17.0 - t * 0.6).cos()).powi(2);
                let edge = crate::draw::smoothstep(0.0, 0.18, f) * crate::draw::smoothstep(0.0, 0.18, 1.0 - f);
                // where the path turns steeply up or down the sheet is seen edge-on, and burns brighter (the folds;
                // with the lighten blend overlaps don't add, so this is where folds get their glow)
                let (pa, pb) = (hem[j.saturating_sub(1)], hem[(j + 1).min(COLS)]);
                let (dx, dy) = ((pb.0 - pa.0).abs(), (pb.1 - pa.1).abs());
                let edge_on = 1.0 + FOLD_GLOW * dy / (dx + dy).max(1e-3);
                let a = (0.75 * k * ray * edge * edge_on * self.bright_at(c, f)).min(0.9);
                // its colour here: the curtain's own, pulled toward the hue of whichever bright stretch is near
                let (mut hw, mut hsum) = (0.0f32, 0.0f32);
                for p in &c.patches { let (at, pulse) = self.patch_now(p); let d = (f - at) / (1.6 * p.width); let g = pulse * (-d * d).exp(); hw += g; hsum += g * p.hue; }
                let rgb = if hw > 1e-3 { mix(rgb, Sky::hue_rgb(hsum / hw), (hw * 1.4).min(0.9)) } else { rgb };
                let reach = Sky::reach(hem_alt, ray) * (0.35 + 0.65 * edge.powf(0.7));
                let rows = [(hem_alt, rgb, a), (hem_alt + 0.3 * reach, rgb, 0.8 * a), (hem_alt + 0.65 * reach, mix(rgb, [0.50, 0.12, 0.34], 0.75), 0.45 * a), (hem_alt + reach, [0.45, 0.05, 0.10], 0.0)];
                // the feathering (draw::rays): noise in the curtain's own frame, along its length and up by altitude,
                // stretched twenty to one upward; drifting along on the aurora's clock (its tempo)
                let along = along_deg * crate::draw::RAY_ALONG + t * RAY_DRIFT + c.phase * 97.0;
                for (alt, col, al) in rows {
                    // (no clamp at the land's horizon line any more: below it is sky since the valleys were opened,
                    // and the mountains, drawn after, hide what they stand in front of)
                    let p = self.aurora_screen(az, alt, h, aspect);
                    let c4 = [col[0].min(0.61), col[1].min(0.61), col[2].min(0.61), al];
                    let clear = [c4[0], c4[1], c4[2], 0.0];
                    geo.vertices.push(GpuVertex::patterned([p.x / aspect, p.y], c4, clear, [along, (alt - hem_alt) * crate::draw::RAY_UP], crate::draw::pattern::RAYS));
                }
            }
            // (a curtain wrapping round behind us is skipped where it jumps across the screen)
            for j in 0..COLS as u32 {
                let (a, b) = (base + 4 * j, base + 4 * (j + 1));
                let (pa, pb) = (geo.vertices[a as usize].pos[0], geo.vertices[b as usize].pos[0]);
                if (pa - pb).abs() > 0.5 { continue; }
                for r in 0..3 { geo.indices.extend_from_slice(&[a + r, b + r, b + r + 1, a + r, b + r + 1, a + r + 1]); }
            }
        }
        if self.show_ghosts { for g in &self.ghosts { self.draw_ghost(geo, g, h, aspect); } } // of the curtains' own light: in their stretch
        crate::draw::mark_lighten(lighten_from, geo.indices.len() as u32);
        // roadmap: the aurora's strings (user, session 3: "marionette lines for
        // the northern lights might be fun, tying the two together in our
        // universe"). A few along each curtain, from high on its folds (where
        // it's turning pink) straight up out of the sky, as faint as its
        // strength there: the sky is a puppet too.
        if self.strings {
            for (ci, c) in self.curtains.iter().enumerate() {
                let (_, k) = self.curtain_look(c);
                if k <= 0.0 { continue; }
                let hem = self.hem(c);
                for (si, f) in [0.18f32, 0.42, 0.66, 0.86].into_iter().enumerate() {
                    let (az, hem_alt, _) = hem[((f * COLS as f32).round() as usize).min(COLS)];
                    let edge = crate::draw::smoothstep(0.0, 0.18, f) * crate::draw::smoothstep(0.0, 0.18, 1.0 - f);
                    let foot = self.aurora_screen(az, hem_alt + 0.33 * Sky::reach(hem_alt, 0.5), h, aspect); // a third of the way up its folds
                    if foot.x.abs() > aspect + 0.1 || foot.y > 0.97 { continue; }
                    let pts: Vec<Vec2> = (0..=8).map(|j| { let u = j as f32 / 8.0; Vec2::new(foot.x + 0.01 * u * (t * 0.3 + si as f32).sin(), foot.y + (1.08 - foot.y) * u) }).collect();
                    crate::strings::ribbon(geo, aspect, &pts, 1.8 * crate::strings::ALPHA * k * edge * self.bright_at(c, f).max(0.3), self.clock, ci as f32 * 3.1 + si as f32 * 1.7);
                }
            }
        }
        // the clouds: rims, then ink; and how much of the moon they hide
        let near_moon = |p: Vec2| -> f32 { (1.0 - p.sub(mp).len() / 0.6).clamp(0.0, 1.0) };
        let lit = 0.5 * (1.0 - e.to_radians().cos());
        let lobes = self.lobes(h, aspect);
        for (i, &(p, r)) in lobes.iter().enumerate() {
            // the lining: toward the moon, the nearer the moon the brighter; glimmering along the edge
            let to_moon = mp.sub(p);
            let dirm = if to_moon.len() > 1e-4 { to_moon.scale(1.0 / to_moon.len()) } else { Vec2::new(0.0, 1.0) };
            let strength = (0.2 + 0.8 * lit) * (0.55 + 0.45 * near_moon(p));
            let n = 28;
            let base = geo.vertices.len() as u32;
            geo.vertices.push(GpuVertex::flat([p.x / aspect, p.y], CLOUD_INK));
            for j in 0..n {
                let a = j as f32 / n as f32 * TAU;
                let d = Vec2::new(a.cos(), a.sin());
                let facing = 0.25 + 0.75 * (d.x * dirm.x + d.y * dirm.y).max(0.0).powf(1.5);
                let tc = self.clock; // (the clouds keep real time: they sail on the wind, not the storm)
                let glim = 0.65 + 0.35 * (a * 7.0 + tc * 1.7 + i as f32).sin() * (a * 3.0 - tc * 0.9).cos();
                let s = strength * facing * glim;
                let q = p.add(Vec2::new(d.x * (r * 1.13 + 0.006), d.y * (r * CLOUD_FLAT * 1.3 + 0.006)));
                geo.vertices.push(GpuVertex::flat([q.x / aspect, q.y], [SILVER[0] * s, SILVER[1] * s, SILVER[2] * s, (0.25 + 0.75 * s).min(1.0)]));
            }
            for j in 0..n as u32 { geo.indices.extend_from_slice(&[base, base + 1 + j, base + 1 + (j + 1) % n as u32]); }
        }
        for &(p, r) in &lobes { ellipse(geo, aspect, p, r, r * CLOUD_FLAT, CLOUD_INK, 28); }
    }

    // roadmap: an aurora ghost (user, session 3: "natural magic with the odd
    // fleeting aura puppet"; the underside trick). A curtain whose hem runs
    // along a puppet's underside: belly, hanging legs (and scarf tails) as
    // folds, the head's lower line. Column by column across its width: the
    // hem bright; up through the body a little dimmer; at the outline's top
    // it drops by `body` (0: the plain underside trick, the body's top just
    // where the rays carry on; more: the head and back show, for shapes with
    // little underside); then the rays rise, pinking, to nothing. Placed in
    // the sky (azimuth, the hem's altitude, a width in degrees), its
    // proportions kept on screen (heights in screen widths, not degrees of
    // altitude, which run shorter). Textured and coloured as a curtain.
    fn draw_ghost(&self, geo: &mut VertexBuffers<GpuVertex, u32>, g: &GhostShape, h: f32, aspect: f32) {
        let n = g.lo.len();
        if n < 2 || g.glow <= 0.0 { return; }
        let mid = self.aurora_screen(g.az, g.alt, h, aspect);
        let wide = g.width * Sky::kx(aspect);
        if (mid.x.abs() - 0.5 * wide) > aspect + 0.05 { return; }
        let floor = self.floor.unwrap_or(h + SKY_LIFT).clamp(h - 1.0, 0.9);
        let deg_up = ALT_TOP / (0.99 - floor).max(0.1); // degrees of altitude per screen unit (the rays' grain)
        let t = self.aclock;
        let rgb = mix(Sky::hue_rgb(0.0), Sky::hue_rgb(1.0), g.hue);
        let base = geo.vertices.len() as u32;
        for j in 0..n {
            let f = j as f32 / (n - 1) as f32;
            let x = mid.x + (f - 0.5) * wide;
            let (lo, hi) = (mid.y + g.lo[j] * wide, mid.y + g.hi[j].max(g.lo[j]) * wide);
            let ray = 0.35 + 0.65 * ((f * 41.0 + t * 1.1 + g.seed).sin() * (f * 13.0 - t * 0.5).cos()).powi(2);
            let edge = crate::draw::smoothstep(0.0, 0.04, f) * crate::draw::smoothstep(0.0, 0.04, 1.0 - f); // a short taper: the head's line is what says what it is
            let fl = g.flare.get(j).copied().unwrap_or(0.0);
            let a = (0.52 * g.glow * edge * (0.7 + 0.3 * ray) * (1.0 + 0.9 * fl)).min(0.9); // a little under a curtain's own: one of them, not over them
            let reach = (0.35 + 0.35 * ray) * wide * (1.0 + 1.4 * fl);
            let above = (1.0 - g.body) + g.body * fl; // (a flare lights the rays above the body too)
            let along = (x / Sky::kx(aspect)) * crate::draw::RAY_ALONG + t * RAY_DRIFT + g.seed * 31.0;
            let rows = [
                (lo, rgb, a),
                (hi - 0.004, rgb, 0.82 * a),
                (hi, rgb, 0.82 * a * above),
                (hi + 0.4 * reach, mix(rgb, [0.50, 0.12, 0.34], 0.7), 0.45 * a * above),
                (hi + reach, [0.45, 0.05, 0.10], 0.0),
            ];
            for (y, col, al) in rows {
                let c4 = [col[0].min(0.61), col[1].min(0.61), col[2].min(0.61), al];
                geo.vertices.push(GpuVertex::patterned([x / aspect, y], c4, [c4[0], c4[1], c4[2], 0.0], [along, (y - lo) * deg_up * crate::draw::RAY_UP], crate::draw::pattern::RAYS));
            }
        }
        for j in 0..(n - 1) as u32 {
            let (p, q) = (base + 5 * j, base + 5 * (j + 1));
            for r in 0..4 { geo.indices.extend_from_slice(&[p + r, q + r, q + r + 1, p + r, q + r + 1, p + r + 1]); }
        }
    }

    /// A screen's compass bearing at its middle (for its facing), and the degrees of azimuth across it (to place a ghost in view).
    pub fn view_from(&self, face: f32) -> (f32, f32) { ((self.clock / WHEEL * 360.0 + self.turn + face).rem_euclid(360.0), span()) }

    /// The clouds' lobes on the screen (centre, radius).
    fn lobes(&self, h: f32, aspect: f32) -> Vec<(Vec2, f32)> {
        let kx = Sky::kx(aspect);
        let mut out = Vec::new();
        for c in &self.clouds {
            for &(dx, dy, r) in &c.lobes {
                let p = self.to_screen(c.az + dx, c.alt + dy, h, aspect);
                if p.x.abs() > aspect + 0.5 { continue; }
                out.push((p, r * kx));
            }
        }
        out
    }

    /// How much of the moon the clouds hide (0 clear .. 1 behind a cloud).
    fn moon_cover(&self, h: f32, aspect: f32) -> f32 {
        let (_, mra, mdec, ..) = self.moon_now();
        let mp = self.radec(mra, mdec, h, aspect);
        self.lobes(h, aspect).iter().map(|&(p, r)| {
            // distance in the flattened puff's own terms (its height stretched up to its width)
            let d = mp.sub(p);
            let d = Vec2::new(d.x, d.y / CLOUD_FLAT).len();
            1.0 - ((d - (r - MOON_R / CLOUD_FLAT)) / (2.0 * MOON_R / CLOUD_FLAT)).clamp(0.0, 1.0)
        }).fold(0.0, f32::max)
    }
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] { [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t] }

/// A filled ellipse (screen units), a fan of `n` edges.
fn ellipse(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, c: Vec2, rx: f32, ry: f32, col: [f32; 4], n: usize) {
    let base = geo.vertices.len() as u32;
    geo.vertices.push(GpuVertex::flat([c.x / aspect, c.y], col));
    for j in 0..n { let a = j as f32 / n as f32 * TAU; geo.vertices.push(GpuVertex::flat([(c.x + rx * a.cos()) / aspect, c.y + ry * a.sin()], col)); }
    for j in 0..n as u32 { geo.indices.extend_from_slice(&[base, base + 1 + j, base + 1 + (j + 1) % n as u32]); }
}

/// A filled disc (screen units), a fan of `n` edges.
fn disc(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, c: Vec2, r: f32, col: [f32; 4], n: usize) {
    let base = geo.vertices.len() as u32;
    geo.vertices.push(GpuVertex::flat([c.x / aspect, c.y], col));
    for j in 0..n { let a = j as f32 / n as f32 * TAU; geo.vertices.push(GpuVertex::flat([(c.x + r * a.cos()) / aspect, c.y + r * a.sin()], col)); }
    for j in 0..n as u32 { geo.indices.extend_from_slice(&[base, base + 1 + j, base + 1 + (j + 1) % n as u32]); }
}

/// The moon's lit part: `pts` runs down the limb (n+1 points) and back up the
/// terminator (n+1), row by row, so it fills as a strip of quads (never a fan:
/// a crescent isn't star-shaped from any point).
fn strip_fill(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, pts: &[Vec2], n: usize, col: [f32; 4]) {
    let base = geo.vertices.len() as u32;
    for p in pts { geo.vertices.push(GpuVertex::flat([p.x / aspect, p.y], col)); }
    let m = (2 * n + 1) as u32;
    for j in 0..n as u32 {
        let (l0, l1) = (base + j, base + j + 1);
        let (t0, t1) = (base + m - j, base + m - j - 1);
        geo.indices.extend_from_slice(&[l0, l1, t1, l0, t1, t0]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_northern_seven_signs_are_wholly_up_and_fit_under_the_top() {
        // (user: "if we use the northerly 4/7ths of the zodiac, we should still have 16 stars per
        // constellation [potentially] visible"): Aries, Taurus, Gemini, Cancer, Leo, Virgo, Pisces
        for sign in 0..12u8 { assert_eq!(ZODIAC.iter().filter(|s| s.sign == sign).count(), 16); }
        for sign in [0u8, 1, 2, 3, 4, 5, 11] {
            for s in ZODIAC.iter().filter(|s| s.sign == sign) {
                let alt = s.dec + DIP;
                assert!(alt > 0.5 && alt * ALT_SQUEEZE < ALT_TOP, "sign {sign}: a star at dec {} sits at {alt} (sky 0..{ALT_TOP})", s.dec);
            }
        }
    }

    #[test]
    fn the_aurora_swings_from_nothing_to_everything_and_keeps_its_feet_in_view() {
        let mut sky = Sky::new(5, 9800.0);
        let (mut dark, mut grand, mut n) = (0usize, 0usize, 0usize);
        let (mut longest_dark, mut run) = (0.0f32, 0.0f32);
        let mut paths = std::collections::HashSet::new();
        for _ in 0..(40 * 60 * 4) {
            sky.step(0.25, 0.2, 0.2, 16.0 / 9.0);
            let a = sky.activity();
            n += 1;
            if a < 0.03 { dark += 1; run += 0.25; longest_dark = longest_dark.max(run); } else { run = 0.0; }
            if a > 0.85 { grand += 1; }
            for c in &sky.curtains {
                paths.insert(c.pts[0].1.to_bits());
                if sky.presence(c) > 0.0 {
                    for (_, alt, _) in sky.hem(c) { assert!(alt.is_finite() && alt >= HEM.0 - 2.0 - RUFFLE && alt <= HEM.1 + RUFFLE + 0.01, "a hem at {alt}: its base out of view"); }
                }
            }
        }
        let (dark, grand) = (dark as f32 / n as f32, grand as f32 / n as f32);
        eprintln!("40 min: dark {:.0}% of the time (longest {longest_dark:.0} s), spectacular {:.0}%, {} paths", 100.0 * dark, 100.0 * grand, paths.len());
        assert!(dark > 0.08 && dark < 0.5, "the sky goes dark now and then ({dark})");
        assert!(grand > 0.05, "and now and then it's everything ({grand})");
        assert!(longest_dark < 240.0, "but never dark for long ({longest_dark} s)");
        assert!(paths.len() > 12, "fresh paths as they come and go ({})", paths.len());
    }

    #[test]
    fn every_run_opens_with_an_aurora_and_has_its_own_night() {
        for seed in 0..8u64 {
            let mut sky = Sky::new(seed, 9800.0);
            for _ in 0..(50 * 4) { sky.step(0.25, 0.2, 0.62, 16.0 / 9.0); }
            assert!(sky.activity() >= OPENING - 1e-3, "run {seed}: an aurora in the first minute");
            assert!(sky.curtains.iter().filter(|c| sky.presence(c) > 0.3).count() >= 1, "run {seed}: a curtain to see");
        }
        let at = |seed: u64| { let mut sky = Sky::new(seed, 9800.0); for _ in 0..(400 * 4) { sky.step(0.25, 0.2, 0.62, 16.0 / 9.0); } sky.activity() };
        let nights: Vec<f32> = (0..6).map(at).collect();
        assert!(nights.iter().any(|a| (a - nights[0]).abs() > 0.1), "runs differ: {nights:?}");
    }

    #[test] #[ignore]
    fn print_activity_timeline() {
        let mut sky = Sky::new(5, 9800.0);
        let mut line = String::new();
        for k in 0..(12 * 60 * 4) { sky.step(0.25, 0.2, 0.62, 16.0 / 9.0); if k % (4 * 15) == 0 { line += &format!("{:.0}s:{:.2} ", k as f32 / 4.0, sky.activity()); } }
        eprintln!("{line}");
    }

    #[test]
    fn the_sky_is_never_nan() {
        let a = 16.0 / 9.0;
        let mut s = Sky::new(7, 9824.12);
        for k in 0..3000 {
            s.step(0.5, (k as f32 * 0.01).sin(), 0.62, a);
            if k % 100 == 0 {
                let mut geo = VertexBuffers::new();
                s.draw(&mut geo, 0.62, a);
                assert!(geo.vertices.iter().all(|v| v.color.iter().chain(v.pos.iter()).all(|c| c.is_finite())), "a NaN in the sky at step {k}");
            }
        }
    }

    #[test] #[ignore]
    fn mirror_sky_alone() {
        let a = 1280.0 / 720.0;
        let mut s = Sky::new(104, 9824.12);
        for _ in 0..30 { s.step(1.0, 0.3, 0.62, a); }
        let mut geo = VertexBuffers::new();
        s.draw(&mut geo, 0.62, a);
        // anything near-black and opaque that isn't a cloud lobe or the earthshine?
        assert!(geo.vertices.iter().all(|v| v.color.iter().all(|c| c.is_finite()) && v.pos.iter().all(|c| c.is_finite())), "no NaN in the sky");
        for (i, tri) in geo.indices.chunks(3).enumerate() {
            let v: Vec<_> = tri.iter().map(|&k| geo.vertices[k as usize]).collect();
            let area = ((v[1].pos[0] - v[0].pos[0]) * (v[2].pos[1] - v[0].pos[1]) - (v[2].pos[0] - v[0].pos[0]) * (v[1].pos[1] - v[0].pos[1])).abs();
            let (px, py) = (832.0 / 640.0 - 1.0, 1.0 - 88.0 / 360.0);
            let inside = { let s = |a: [f32; 2], b: [f32; 2]| (b[0] - a[0]) * (py - a[1]) - (b[1] - a[1]) * (px - a[0]); let (d0, d1, d2) = (s(v[0].pos, v[1].pos), s(v[1].pos, v[2].pos), s(v[2].pos, v[0].pos)); (d0 >= 0.0 && d1 >= 0.0 && d2 >= 0.0) || (d0 <= 0.0 && d1 <= 0.0 && d2 <= 0.0) };
            if inside { eprintln!("AT tri {i} {:?}", v.iter().map(|x| (x.pos, x.color)).collect::<Vec<_>>()); }
            let cx = v.iter().map(|x| x.pos[0]).sum::<f32>() / 3.0; let cy = v.iter().map(|x| x.pos[1]).sum::<f32>() / 3.0;
            if cx > 0.27 && cx < 0.33 && cy > 0.72 && cy < 0.82 && v.iter().any(|x| x.color[3] > 0.5) { eprintln!("BIG tri {i} area {area:.4} {:?}", v.iter().map(|x| (x.pos, x.color)).collect::<Vec<_>>()); }
        }
        crate::mirror::save_png("/home/claude/out/sky_alone.png", &crate::mirror::raster(&geo, 1280, 720, 2, crate::gpu::CLEAR_RGB), 1280, 720).unwrap();
    }

    #[test] #[ignore]
    fn mirror_aurora_reel() {
        // twelve frames, AURORA_REEL_EVERY seconds apart (default 30), from AURORA_REEL_FROM (default 600) s, the land
        // a dark band below the horizon line; each saved as /home/claude/out/reel_NN.png, its activity printed
        let env = |k: &str, d: f32| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
        let (w, hh) = (960usize, 540usize);
        let a = w as f32 / hh as f32;
        let h = 0.05;
        let mut s = Sky::new(env("AURORA_REEL_SEED", 11.0) as u64, 9824.12);
        let from = env("AURORA_REEL_FROM", 600.0);
        let every = env("AURORA_REEL_EVERY", 30.0);
        let mut clock = 0.0;
        for k in 0..12 {
            let until = from + every * k as f32;
            while clock < until { s.step(0.25, 0.3, h, a); clock += 0.25; }
            let mut geo = VertexBuffers::new();
            s.draw(&mut geo, h, a);
            let land = geo.vertices.len() as u32;
            for (x, y) in [(-1.0f32, h), (1.0, h), (1.0, -1.0), (-1.0, -1.0)] { geo.vertices.push(GpuVertex::flat([x, y], [0.06, 0.07, 0.12, 1.0])); }
            geo.indices.extend_from_slice(&[land, land + 1, land + 2, land, land + 2, land + 3]);
            crate::mirror::save_png(&format!("/home/claude/out/reel_{k:02}.png"), &crate::mirror::raster(&geo, w, hh, 2, crate::gpu::CLEAR_RGB), w, hh).unwrap();
            eprintln!("reel {k:02}: {until:.0} s, activity {:.2}, showing {}", s.activity(), s.curtains.iter().filter(|c| s.presence(c) > 0.02).count());
        }
    }

    #[test] #[ignore]
    fn mirror_sky_span() {
        // the zodiac band alone, centred on Taurus and Gemini (azimuth 90: the clock at 675 s), at SKY_SPAN degrees across
        let a = 1280.0 / 720.0;
        let mut s = Sky::new(104, 9838.54); // a new moon: the stars alone
        s.clouds.clear();
        s.curtains.clear();
        s.clock = 675.0 - 0.5;
        s.step(0.5, 0.0, 0.62, a);
        let mut geo = VertexBuffers::new();
        s.draw(&mut geo, 0.62, a);
        let name = format!("/home/claude/out/span_{}.png", std::env::var("SKY_SPAN").unwrap_or("100".into()));
        crate::mirror::save_png(&name, &crate::mirror::raster(&geo, 1280, 720, 2, crate::gpu::CLEAR_RGB), 1280, 720).unwrap();
    }

    #[test]
    fn the_moon_s_phase_follows_the_date() {
        // the moon was full on 2026-11-24 at 14:53 UTC (9824.12 days after J2000.0, noon 2000-01-01)
        let s = Sky::new(1, 9824.12);
        assert!(s.illumination() > 0.97, "full: {}", s.illumination());
        // and new on 2026-12-09 at 00:52 UTC (9838.54)
        let s = Sky::new(1, 9838.54);
        assert!(s.illumination() < 0.03, "new: {}", s.illumination());
    }
}
