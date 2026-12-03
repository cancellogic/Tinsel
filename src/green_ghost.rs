// green_ghost — puppets in the northern lights (user, session 3: "natural
// magic with the odd fleeting aura puppet in the mix"; "I like the underside
// trick"; "we could add scarf to the sky animals as well"). A child of the
// green (it reaches the green's own fields).
//
// A ghost is a real paper puppet, walking in slow motion somewhere nobody
// sees, scarf and all. Each frame its outline is traced (the lowest and
// highest it reaches in each of COLUMNS across) and handed to the sky as a
// GhostShape; the sky hangs a curtain from that underside (Sky::draw_ghost):
// the belly the hem, the legs and scarf tails folds, the rays rising up
// through it. It drifts across the sky the way it walks, fades in and out
// over seconds, and only while the display is strong. Only the aurora yard
// shapes and shows them, in its own window of the shared sky (user, session
// 3: the sky animals kept apart from the green's jokes; see the handoff on
// respecting what the aurora means to Arctic peoples).

use super::*;
use crate::sky::GhostShape;

const COLUMNS: usize = 48;                      // across a ghost's outline
const HEM_ALT: (f32, f32) = (9.0, 20.0);        // its underside, degrees over the skyline
const LIFE: (f32, f32) = (22.0, 40.0);          // seconds shown...
const FADE: f32 = 5.0;                          // ...fading in and out over these
const DEER_WALK: f32 = 0.7;                     // a sky reindeer's walk (its own units: the gait follows)
const PENGUIN_WALK: f32 = 0.4;                  // a sky penguin's waddle
const SLOW: f32 = 0.35;                         // its gait in slow motion (the aurora's pace)
const DRIFT: f32 = 0.35;                        // degrees a second across the sky, the way it walks
const STRONG: f32 = 0.6;                        // the display's activity it takes (its glow follows above this)
const EVERY: (f32, f32) = (150.0, 420.0);       // between ghosts (while the display is strong)
const FIRST: f32 = 45.0;
const SPELL_EVERY: (f32, f32) = (1200.0, 2400.0); // a "looks like" spell (user: "go heavy on 'looks like' at moments"): this much strong display apart...
const SPELL_FOR: (f32, f32) = (60.0, 100.0);      // ...lasting this long...
const SPELL_GAP: (f32, f32) = (11.0, 17.0);       // ...a new one every so often in it...
const SPELL_MOST: usize = 5;                      // ...up to this many at once (a procession, all one way)
const SPELL_LIFE: (f32, f32) = (45.0, 60.0);     // a procession's walk across
const SPELL_DRIFT: f32 = 1.5;                     // (degrees a second: crossing much of the screen)
const SPELL_AT: f32 = 0.8;                        // it waits for a display this strong

enum Body { Bear(crate::bear::Bear), Deer(crate::deer::Deer), Penguin(crate::penguin::Penguin) }

impl Body {
    fn step(&mut self, dt: f32) { match self { Body::Bear(b) => b.step(dt), Body::Deer(d) => d.step(dt), Body::Penguin(p) => p.step(dt) } }
    fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, cam: &crate::camera::Camera) {
        match self { Body::Bear(b) => b.draw(geo, cam, 1.0), Body::Deer(d) => d.draw(geo, cam, 1.0), Body::Penguin(p) => p.draw(geo, cam, 1.0) }
    }
    // roadmap: how its curtain shows it. A bear or a deer has legs to hang
    // as folds (the plain underside trick: `body` small, just enough that a
    // deer's antlers and a bear's ears read); a penguin has little underside
    // but its feet, so its body burns brighter than the rays over it and its
    // round shape shows. Widths in degrees (a penguin side-on is narrow).
    fn look(&self) -> (f32, (f32, f32)) {
        match self { Body::Bear(_) => (0.12, (26.0, 40.0)), Body::Deer(_) => (0.3, (24.0, 36.0)), Body::Penguin(_) => (0.5, (12.0, 18.0)) }
    }
}

struct Ghost {
    body: Body,
    az: f32,
    alt: f32,
    width: f32,
    born: f32,
    life: f32,
    dir: f32,     // +1 walking screen right (azimuth falling), -1 left
    drift: f32,   // degrees a second it drifts that way
    hue: f32,
    seed: f32,
}

pub(super) struct Ghosts { all: Vec<Ghost>, pub(super) next: f32, pub(super) next_spell: f32, spell_until: f32, spell_dir: f32, spell_step: u8 }

impl Ghosts {
    pub(super) fn new() -> Ghosts { Ghosts { all: Vec::new(), next: FIRST, next_spell: SPELL_EVERY.0, spell_until: 0.0, spell_dir: 1.0, spell_step: 0 } }
}

/// The scarf a sky animal wears (a plaid or a stripe, nobody's).
fn sky_scarf(rng: &mut Rng) -> crate::wear::Garment {
    use crate::fabric::{candy_plaid, holly_plaid, royal, Cloth, CREAM, RED};
    let cloth = match rng.below(4) { 0 => royal(), 1 => holly_plaid(), 2 => candy_plaid(), _ => Cloth::stripes(CREAM, RED, crate::draw::pattern::ACROSS_V, 0.5, 0.07) };
    crate::wear::Garment { kind: crate::wear::Kind::Scarf, cloth, length: 0.3, owner: crate::wear::Owner(0) }
}

impl Green {
    // roadmap: the ghosts, each step (the aurora yard's screen only). While the
    // display is strong a new one comes every EVERY: a bear or a reindeer
    // mostly, now and then a penguin, scarfed, walking one way or the other, its hem low over the skyline
    // somewhere in this screen's window of the sky. Each walks on in slow
    // motion and drifts the way it walks; its glow rises and falls over FADE
    // at either end of its life, and with the display (none below STRONG).
    // Then every ghost's outline is traced afresh and the sky is given the
    // shapes.
    pub(super) fn tend_ghosts(&mut self, dt: f32) {
        if self.yard != Yard::Aurora { return; } // the aurora yard's own (user: kept apart from the green's jokes)
        let now = self.now;
        let activity = self.sky.borrow().activity();
        // a spell: rarely, at a strong display, a minute or so of several at once, all walking one way
        if activity > STRONG { self.ghosts.next -= dt; self.ghosts.next_spell -= dt; }
        if self.ghosts.next_spell <= 0.0 && activity > SPELL_AT {
            self.ghosts.next_spell = SPELL_EVERY.0 + (SPELL_EVERY.1 - SPELL_EVERY.0) * self.rng.unit();
            self.ghosts.spell_until = now + SPELL_FOR.0 + (SPELL_FOR.1 - SPELL_FOR.0) * self.rng.unit();
            self.ghosts.spell_dir = if self.rng.unit() < 0.5 { 1.0 } else { -1.0 };
            self.ghosts.next = 0.0;
            self.tally.ghost_spells += 1;
        }
        let spell = now < self.ghosts.spell_until;
        let room = if spell { SPELL_MOST } else { 1 };
        if self.ghosts.next <= 0.0 && self.ghosts.all.len() < room && activity > STRONG {
            self.ghosts.next = if spell { SPELL_GAP.0 + (SPELL_GAP.1 - SPELL_GAP.0) * self.rng.unit() } else { EVERY.0 + (EVERY.1 - EVERY.0) * self.rng.unit() };
            let (view, span) = self.sky.borrow().view_from(self.face);
            let dir = if spell { self.ghosts.spell_dir } else if self.rng.unit() < 0.5 { 1.0 } else { -1.0 };
            // which: a bear or a reindeer mostly, now and then a penguin; scarfed, walking side-on
            let at = Vec2::new(0.0, 4.0);
            let r = self.rng.unit();
            let r = if cfg!(test) { std::env::var("MIRROR_GHOST_KIND").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(r) } else { r }; // the mirror: pick one
            let body = if r < 0.4 {
                let mut b = crate::bear::Bear::new(0, at, &mut self.rng);
                b.yaw = dir * std::f32::consts::FRAC_PI_2;
                b.speed = crate::bear::AMBLE;
                let _ = b.worn.put_on(sky_scarf(&mut self.rng));
                b.snap_pose();
                Body::Bear(b)
            } else if r < 0.8 {
                let mut d = crate::deer::Deer::new(0, at, dir, false, &mut self.rng);
                d.speed = DEER_WALK;
                let _ = d.worn.put_on(sky_scarf(&mut self.rng));
                Body::Deer(d)
            } else {
                let mut p = crate::penguin::Penguin::new(0, at, &mut self.rng);
                p.yaw = dir * std::f32::consts::FRAC_PI_2;
                p.speed = PENGUIN_WALK;
                p.tilt = 0.0; // up on its feet (a new penguin arrives on its belly)
                p.tilt_to = 0.0;
                let _ = p.worn.put_on(sky_scarf(&mut self.rng));
                Body::Penguin(p)
            };
            let (_, wide) = body.look();
            let width = wide.0 + (wide.1 - wide.0) * self.rng.unit();
            // it starts a little to the side it walks from, and drifts across
            let az = if spell { view + dir * 0.42 * span + 0.06 * span * self.rng.signed() } // a procession enters from the side it walks from
                     else { view + dir * 0.18 * span + 0.1 * span * self.rng.signed() };
            self.ghosts.all.push(Ghost {
                // (in a spell, each a step higher or lower than the last, so the procession's shapes stand clear)
                body, az, alt: if spell { self.ghosts.spell_step = (self.ghosts.spell_step + 1) % 3; HEM_ALT.0 + (HEM_ALT.1 - HEM_ALT.0) * (0.15 + 0.35 * self.ghosts.spell_step as f32) } else { HEM_ALT.0 + (HEM_ALT.1 - HEM_ALT.0) * self.rng.unit() }, width, born: now,
                life: if spell { SPELL_LIFE.0 + (SPELL_LIFE.1 - SPELL_LIFE.0) * self.rng.unit() } else { LIFE.0 + (LIFE.1 - LIFE.0) * self.rng.unit() }, dir,
                drift: if spell { SPELL_DRIFT } else { DRIFT }, hue: 0.15 * self.rng.unit(), seed: 100.0 * self.rng.unit(),
            });
            self.tally.ghosts += 1;
        }
        self.ghosts.all.retain(|g| now - g.born < g.life);
        let strength = crate::draw::smoothstep(STRONG - 0.1, STRONG + 0.15, activity);
        let mut shapes = Vec::new();
        for g in self.ghosts.all.iter_mut() {
            g.body.step(SLOW * dt);
            g.az -= g.dir * g.drift * dt;
            let age = now - g.born;
            let glow = strength * crate::draw::smoothstep(0.0, FADE, age) * crate::draw::smoothstep(0.0, FADE, g.life - age);
            let (lo, hi) = outline(&g.body);
            shapes.push(GhostShape { az: g.az, alt: g.alt, width: g.width, glow, hue: g.hue, body: g.body.look().0, seed: g.seed, lo, hi });
        }
        self.sky.borrow_mut().ghosts = shapes;
    }
}

// roadmap: a puppet's outline, in COLUMNS across: drawn as ever with a plain
// camera into a scratch buffer, then every triangle edge walked (in steps
// no longer than a column, so a long straight back still counts) and the
// lowest and highest point in each column kept. In widths of the whole
// outline, from its lowest point; a column the edges never reach takes its
// nearest neighbour's.
fn outline(b: &Body) -> (Vec<f32>, Vec<f32>) {
    let cam = crate::camera::Camera::new(1.0, 0.0);
    let mut geo: VertexBuffers<GpuVertex, u32> = VertexBuffers::new();
    b.draw(&mut geo, &cam);
    let pts: Vec<Vec2> = geo.vertices.iter().map(|v| Vec2::new(v.pos[0], v.pos[1])).collect();
    if pts.is_empty() { return (Vec::new(), Vec::new()); }
    let (x0, x1) = pts.iter().fold((f32::MAX, f32::MIN), |m, p| (m.0.min(p.x), m.1.max(p.x)));
    let y0 = pts.iter().fold(f32::MAX, |m, p| m.min(p.y));
    let wide = (x1 - x0).max(1e-4);
    let col = |x: f32| (((x - x0) / wide) * COLUMNS as f32).clamp(0.0, COLUMNS as f32 - 1.0) as usize;
    let (mut lo, mut hi) = (vec![f32::MAX; COLUMNS], vec![f32::MIN; COLUMNS]);
    let step = wide / COLUMNS as f32;
    for tri in geo.indices.chunks(3) {
        for (i, j) in [(0, 1), (1, 2), (2, 0)] {
            let (pa, pb) = (pts[tri[i] as usize], pts[tri[j] as usize]);
            let n = ((pb.x - pa.x).abs() / step).ceil().max(1.0) as usize;
            for s in 0..=n {
                let p = pa.add(pb.sub(pa).scale(s as f32 / n as f32));
                let c = col(p.x);
                lo[c] = lo[c].min(p.y);
                hi[c] = hi[c].max(p.y);
            }
        }
    }
    for c in 0..COLUMNS {
        if lo[c] == f32::MAX {
            if let Some(n) = (0..COLUMNS).filter(|&k| lo[k] < f32::MAX).min_by_key(|&k| (k as i32 - c as i32).abs()) { lo[c] = lo[n]; hi[c] = hi[n]; }
        }
    }
    (lo.into_iter().map(|y| (y - y0) / wide).collect(), hi.into_iter().map(|y| (y - y0) / wide).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore]
    fn penguin_outline() {
        let mut rng = Rng::new(3);
        let mut p = crate::penguin::Penguin::new(0, Vec2::new(0.0, 4.0), &mut rng);
        p.yaw = std::f32::consts::FRAC_PI_2;
        p.speed = PENGUIN_WALK;
        p.tilt = 0.0;
        p.tilt_to = 0.0;
        for _ in 0..10 { p.step(0.05); }
        let b = Body::Penguin(p);
        let (lo, hi) = outline(&b);
        eprintln!("lo {:?}\nhi {:?}", lo.iter().map(|v| (v * 100.0).round() / 100.0).collect::<Vec<_>>(), hi.iter().map(|v| (v * 100.0).round() / 100.0).collect::<Vec<_>>());
        let mut geo: VertexBuffers<GpuVertex, u32> = VertexBuffers::new();
        b.draw(&mut geo, &crate::camera::Camera::new(1.0, 0.0));
        eprintln!("verts {}", geo.vertices.len());
    }
}
