// green_guests — visitors from the wider north on the green (user, session 3:
// "muskox... could go on the penguin screen in a group of 6 that arrive, hang
// out in the worry ring getting the occasional snow ball tossed at them by
// penguins, then disband... and move on"; "A arctic fox ever hunting under
// snow mice.. I think a rare and swift through scene sight is where the fox
// should land, with a short pause to hunt mice, perhaps on any yard"). A
// child of the green. Their bodies: guests.rs.

use super::*;
use crate::guests::{Fox, FoxDo, Muskox};

const FOX_EVERY: (f32, f32) = (360.0, 900.0);   // a fox, now and then (any yard)...
const FIRST_FOX: (f32, f32) = (90.0, 300.0);
const FOX_TROT: f32 = 1.7;                      // ...swift through...
const FOX_GO: f32 = 2.1;                        // ...and swifter away
const LISTEN: f32 = 1.6;                        // ...stopped, head cocked at the snow
const CROUCH: f32 = 0.5;
const LEAP: f32 = 0.7;
const DIVE: f32 = 1.5;                          // head down in the snow, tail up and wagging
const UP: f32 = 0.4;
const FOX_SCARF: f32 = 1.0 / 3.0;               // a fox arrives in a scarf this often (user, session 3: neckwear for guests)
const MUSK_SCARF: f32 = 0.25;                   // each muskox of a band, this often
const FOX_CATCH: f32 = 0.5;                     // a pounce comes up with a lemming this often...
const EAT: f32 = 9.0;                           // ...eaten over this long (head down, crunching)...
const DASH_FIRST: f32 = 0.35;                   // ...sometimes off with it first, before anyone's near...
const WARY_NEAR: f32 = 3.2;                     // ...anyone this near, it turns and stares at them over its meal...
const FLEE_NEAR: f32 = 1.4;                     // ...this near, it snatches it up and runs...
const DASH: (f32, f32) = (2.2, 3.8);            // ...this far, then settles and carries on eating
const MUSK_EVERY: (f32, f32) = (600.0, 1200.0); // a muskox band in the penguins' yard, now and then...
const FIRST_MUSK: (f32, f32) = (120.0, 300.0);
const MUSK_N: usize = 6;
const MUSK_WALK: f32 = 0.55;
const MUSK_RING: (f32, f32) = (70.0, 130.0);    // ...in their worry ring this long...
const RING: (f32, f32) = (1.5, 0.9);            // ...this wide across and in depth...
const ARRIVE_FOR: f32 = 30.0;                   // ...(whoever isn't in place by now, the ring forms anyway)
const TOSS: f32 = 0.006;                        // an idle penguin near the ring tosses a snowball at it this often (a second)
const TOSS_NEAR: f32 = 6.0;
// user, session 3: "the dzo ... in the worry ring need to change positions occasionally ... because they seem stalled";
// "the whole worry ring could drift away from 3x3 penguin march formations and then move back as if regaining lost ground"
const SHUFFLE_EVERY: (f32, f32) = (7.0, 16.0);  // two neighbours trade places in the ring this often
const GIVE_NEAR: f32 = 4.5;                     // a marching block this close (to the ring's middle) and they give ground...
const GIVE: f32 = 0.32;                         // ...backing off this fast (they keep their ring as they go)...
const GIVE_MOST: f32 = 3.0;                     // ...but no further than this from where they settled
const REGAIN: f32 = 0.22;                       // the parade over (the block broken), they edge back to their spot
const GIVE_HOLD: f32 = 1.5;                     // once backing off, a block this much further off still keeps them at it

/// A muskox ferrying the aviator: in from the right with it on its back, a lean to let it off, then on its way.
pub(super) struct Ferry { pub(super) musk: Muskox, deer: u64, drop_x: f32, stage: FerryDo, since: f32 }
#[derive(Clone, Copy, Debug, PartialEq)]
enum FerryDo { In, Lean, Out }
const FERRY_WALK: f32 = 0.6;   // its plod
const LEAN: f32 = 0.9;         // the lean that lets the passenger off

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Band { Arrive { since: f32 }, Ring { until: f32 }, Leave }

pub(super) struct Guests {
    pub(super) musk: Vec<Muskox>,
    pub(super) band: Band,
    pub(super) mid: Vec2,          // the ring's middle
    pub(super) home: Vec2,         // where the ring settled (it gives ground to a parade, and takes it back)
    seat: [usize; MUSK_N], // each muskox's place round the ring (two trade, now and then)
    next_shuffle: f32,
    pub(super) giving: bool,       // backing off a parade just now (for the tally: once per retreat)
    away: f32,          // the way they'll leave
    next_musk: f32,
    pub(super) fox: Option<(Fox, f32, bool)>, // the fox, where it'll stop to listen, and whether it's done its hunting
    pub(super) ferry: Option<Ferry>,          // the deer yard: a kind muskox bringing the aviator back from the far peak
    next_fox: f32,
}

impl Guests {
    pub(super) fn new() -> Guests {
        Guests { musk: Vec::new(), band: Band::Leave, mid: Vec2::new(0.0, 0.0), home: Vec2::new(0.0, 0.0), seat: std::array::from_fn(|k| k), next_shuffle: SHUFFLE_EVERY.0, giving: false, away: 1.0, next_musk: 0.5 * (FIRST_MUSK.0 + FIRST_MUSK.1),
                 fox: None, next_fox: 0.5 * (FIRST_FOX.0 + FIRST_FOX.1), ferry: None }
    }
}

#[cfg(test)]
impl Guests {
    /// The fox and the muskox, due now (a test that needs them on stage can't wait on their dice).
    pub(super) fn hurry(&mut self) { self.next_fox = 0.0; self.next_musk = 0.0; }
}

/// A muskox's place in the worry ring: round the middle, facing out.
fn ring_spot(mid: Vec2, k: usize) -> (Vec2, f32) {
    let a = (k as f32 + 0.5) * std::f32::consts::TAU / MUSK_N as f32;
    let off = Vec2::new(RING.0 * a.cos(), RING.1 * a.sin());
    (mid.add(off), if a.cos() >= 0.0 { 1.0 } else { -1.0 }) // horns out: the right half faces right, the left half left
}

impl Green {
    // roadmap: the guests, each step. The fox (any yard): its time come, it
    // trots in from a wing at a near depth, stops somewhere mid-stage to
    // listen (head cocked), crouches, leaps, goes head first into the snow
    // (a burst of snow; tail up, wagging), comes up, and is off the far side
    // swifter than it came. The muskox (the penguins' yard): six walk in in
    // a loose file to a spot mid-stage, stand in their worry ring (round
    // its middle, horns out), grazing a little and taking the odd snowball
    // from the penguins about; then all walk off the far way together.
    pub(super) fn tend_guests(&mut self, dt: f32) {
        let now = self.now;
        // the fox
        if self.guests.fox.is_none() {
            self.guests.next_fox -= dt;
            if self.guests.next_fox <= 0.0 {
                let dir = if self.rng.unit() < 0.5 { 1.0 } else { -1.0 };
                let z = Z_NEAR + 0.5 + (Z_FAR - Z_NEAR - 1.2) * self.rng.unit();
                let hw = self.cam.half_width_at(z, self.aspect);
                let x = self.cam.x - dir * (hw + 1.0);
                let stop = self.cam.x + dir * (0.5 * self.rng.signed() * hw);
                let mut f = Fox::new(Vec2::new(x, z), dir, now);
                if self.rng.unit() < FOX_SCARF { f.scarf = Some(crate::guests::Scarf::any(self.rng.unit())); }
                f.speed = FOX_TROT;
                self.guests.fox = Some((f, stop, false));
                self.tally.foxes += 1;
            }
        }
        // everyone else about (for a fox at its meal to keep an eye on)
        let others: Vec<Vec2> = if self.guests.fox.as_ref().is_some_and(|f| matches!(f.0.doing, FoxDo::Eat)) {
            self.elves.iter().map(|e| e.p.at)
                .chain(self.deer.all.iter().filter(|d| !d.body.far).map(|d| d.body.at))
                .chain(self.penguins.iter().map(|p| p.body.at))
                .chain(self.bears.all.iter().map(|b| b.body.at))
                .chain(self.guests.musk.iter().map(|m| m.at))
                .chain(self.guests.ferry.iter().map(|f| f.musk.at))
                .collect()
        } else { Vec::new() };
        if let Some((mut f, mut stop, hunted)) = self.guests.fox.take() {
            let mut hunted = hunted;
            let len = |d: FoxDo| match d { FoxDo::Listen => LISTEN, FoxDo::Crouch => CROUCH, FoxDo::Leap => LEAP, FoxDo::Dive => DIVE, FoxDo::Up => UP, FoxDo::Trot | FoxDo::Eat | FoxDo::Dash => f32::INFINITY };
            f.k += dt / len(f.doing);
            match f.doing {
                FoxDo::Trot => {
                    f.speed = if hunted { FOX_GO } else { FOX_TROT };
                    f.at.x += f.dir * f.speed * dt;
                    if !hunted && f.dir * (f.at.x - stop) >= 0.0 { f.doing = FoxDo::Listen; f.k = 0.0; f.speed = 0.0; }
                }
                FoxDo::Listen if f.k >= 1.0 => { f.doing = FoxDo::Crouch; f.k = 0.0; }
                FoxDo::Crouch if f.k >= 1.0 => { f.doing = FoxDo::Leap; f.k = 0.0; }
                FoxDo::Leap => {
                    f.at.x += f.dir * 0.9 * dt / LEAP;
                    if f.k >= 1.0 {
                        f.doing = FoxDo::Dive;
                        f.k = 0.0;
                        let base = self.ground.height(f.at.x, f.at.y);
                        for j in 0..4 { self.snowballs.splat([f.at.x + f.dir * 0.2 + 0.15 * (j as f32 - 1.5), base + 0.05, f.at.y - 0.03]); }
                        self.tally.pounces += 1;
                    }
                }
                FoxDo::Dive if f.k >= 1.0 => { f.doing = FoxDo::Up; f.k = 0.0; }
                FoxDo::Up if f.k >= 1.0 => {
                    let base = self.ground.height(f.at.x, f.at.y);
                    self.snowballs.splat([f.at.x + f.dir * 0.15, base + 0.12, f.at.y - 0.03]);
                    f.k = 0.0;
                    if self.rng.unit() < FOX_CATCH {
                        // a lemming: eaten here, or (now and then) carried off a way first
                        f.mouse = 1.0;
                        self.tally.lemmings += 1;
                        if self.rng.unit() < DASH_FIRST {
                            stop = f.at.x + f.dir * (DASH.0 + (DASH.1 - DASH.0) * self.rng.unit());
                            f.doing = FoxDo::Dash;
                        } else { f.doing = FoxDo::Eat; }
                    } else {
                        f.doing = FoxDo::Trot;
                        hunted = true;
                    }
                }
                // roadmap: at its meal. The lemming shrinks over EAT. Whoever's
                // nearest: within WARY_NEAR it turns to face them and its head
                // comes up to stare (`glare` eases to 1; with nobody near, back
                // down to the crunching); within FLEE_NEAR it snatches up the
                // prize and runs a DASH the other way, then settles and carries
                // on. Eaten, it's off, swifter than it came.
                FoxDo::Eat => {
                    f.speed = 0.0;
                    f.mouse -= dt / EAT;
                    let near = others.iter().map(|o| (o.sub(f.at).len(), *o)).min_by(|a, b| a.0.total_cmp(&b.0));
                    let ease = 1.0 - (-4.0 * dt).exp();
                    match near {
                        Some((d, o)) if d < FLEE_NEAR => {
                            f.dir = if o.x > f.at.x { -1.0 } else { 1.0 };
                            stop = f.at.x + f.dir * (DASH.0 + (DASH.1 - DASH.0) * self.rng.unit());
                            f.doing = FoxDo::Dash;
                            self.tally.fox_dashes += 1;
                        }
                        Some((d, o)) if d < WARY_NEAR => {
                            if (o.x - f.at.x).abs() > 0.1 { f.dir = (o.x - f.at.x).signum(); }
                            if f.glare < 0.5 && f.glare + ease >= 0.5 { self.tally.fox_stares += 1; }
                            f.glare += (1.0 - f.glare) * ease;
                        }
                        _ => f.glare += (0.0 - f.glare) * ease,
                    }
                    if f.mouse <= 0.0 {
                        f.mouse = 0.0;
                        f.glare = 0.0;
                        f.doing = FoxDo::Trot;
                        hunted = true;
                        self.tally.lemmings_eaten += 1;
                    }
                }
                FoxDo::Dash => {
                    f.speed = 1.3 * FOX_GO;
                    f.at.x += f.dir * f.speed * dt;
                    f.glare = 0.0;
                    if f.dir * (f.at.x - stop) >= 0.0 { f.doing = FoxDo::Eat; f.speed = 0.0; f.glare = 0.6; }
                }
                _ => {}
            }
            f.lift = self.ground.height(f.at.x, f.at.y);
            f.step(dt);
            let hw = self.cam.half_width_at(f.at.y, self.aspect);
            let gone = hunted && f.dir * (f.at.x - self.cam.x) > hw + 1.2;
            if gone { self.guests.next_fox = FOX_EVERY.0 + (FOX_EVERY.1 - FOX_EVERY.0) * self.rng.unit(); } else { self.guests.fox = Some((f, stop, hunted)); }
        }
        // the muskox: the penguins' yard only
        if self.yard != crate::scene::Yard::Penguins { self.guests.musk.clear(); return; }
        if self.guests.musk.is_empty() {
            self.guests.next_musk -= dt;
            if self.guests.next_musk > 0.0 { return; }
            let dir = if self.rng.unit() < 0.5 { 1.0 } else { -1.0 };
            let z = 0.5 * (Z_NEAR + Z_FAR) + 0.6 * self.rng.signed();
            let hw = self.cam.half_width_at(z, self.aspect);
            self.guests.mid = Vec2::new(self.cam.x + 0.3 * hw * self.rng.signed(), z);
            self.guests.home = self.guests.mid;
            self.guests.seat = std::array::from_fn(|k| k);
            self.guests.giving = false;
            self.guests.away = dir;
            for k in 0..MUSK_N {
                let at = Vec2::new(self.cam.x - dir * (hw + 1.5 + 1.1 * k as f32), z + 0.5 * self.rng.signed());
                let mut m = Muskox::new(at, dir, 0.95 + 0.15 * self.rng.unit(), now + k as f32);
                if self.rng.unit() < MUSK_SCARF { m.scarf = Some(crate::guests::Scarf::any(self.rng.unit())); }
                m.lift = self.ground.height(at.x, at.y);
                self.guests.musk.push(m);
            }
            self.guests.band = Band::Arrive { since: now };
            self.tally.muskox_bands += 1;
        }
        if let Band::Ring { .. } = self.guests.band { self.ring_jostle(dt); }
        let mid = self.guests.mid;
        let band = self.guests.band;
        let mut placed = 0;
        for k in 0..self.guests.musk.len() {
            let (spot, face) = ring_spot(mid, self.guests.seat[k]);
            let m = &mut self.guests.musk[k];
            match band {
                Band::Arrive { .. } => {
                    let d = spot.sub(m.at);
                    if d.len() < 0.08 { m.speed = 0.0; m.dir = face; placed += 1; } else {
                        m.dir = if d.x.abs() > 0.05 { d.x.signum() } else { m.dir };
                        m.speed = MUSK_WALK;
                        let step = d.norm().scale((MUSK_WALK * dt).min(d.len()));
                        m.at = m.at.add(step);
                    }
                    m.nod_to = 0.1;
                }
                Band::Ring { .. } => {
                    let d = spot.sub(m.at);
                    if d.len() < 0.08 {
                        m.speed = 0.0;
                        m.dir = face;
                        m.nod_to = if ((m.clock * 0.13 + k as f32 * 0.37).fract()) < 0.4 { 0.8 } else { 0.1 }; // grazing a little, between looks out
                    } else {
                        // trading places, or keeping up with a ring on the move: a short walk, head up
                        if d.x.abs() > 0.05 { m.dir = d.x.signum(); }
                        m.speed = MUSK_WALK * 0.8;
                        m.at = m.at.add(d.norm().scale((m.speed * dt).min(d.len())));
                        m.nod_to = 0.15;
                    }
                }
                Band::Leave => {
                    m.dir = self.guests.away;
                    m.speed = MUSK_WALK * 1.1;
                    m.at.x += m.dir * m.speed * dt;
                    m.nod_to = 0.0;
                }
            }
            m.lift = self.ground.height(m.at.x, m.at.y);
            m.step(dt);
        }
        match band {
            Band::Arrive { since } => if placed == MUSK_N || now - since > ARRIVE_FOR {
                self.guests.band = Band::Ring { until: now + MUSK_RING.0 + (MUSK_RING.1 - MUSK_RING.0) * self.rng.unit() };
                self.tally.worry_rings += 1;
            },
            Band::Ring { until } => {
                // the penguins about: the odd snowball at them
                let targets: Vec<[f32; 3]> = self.guests.musk.iter().map(|m| m.middle()).collect();
                for i in 0..self.penguins.len() {
                    let p = &self.penguins[i];
                    if !matches!(p.plan, PPlan::Loiter { .. } | PPlan::Mill { .. }) || !p.body.upright() || p.body.at.sub(mid).len() > TOSS_NEAR { continue; }
                    if self.rng.unit() < TOSS * dt {
                        let to = targets[self.rng.below(targets.len() as u32) as usize];
                        let me = self.penguins[i].body.middle();
                        let ball = crate::snowball::Ball::thrown([me[0], me[1] + 0.15, me[2]], to, 0.5, &mut self.rng, self.penguins[i].body.id | PEN_THROWN, 0, 0);
                        self.snowballs.flying.push(ball);
                        self.penguins[i].body.flap_now();
                        self.tally.musk_tosses += 1;
                    }
                }
                if now > until { self.guests.band = Band::Leave; }
            }
            Band::Leave => {
                let cam_x = self.cam.x;
                let aspect = self.aspect;
                let cam = &self.cam;
                if self.guests.musk.iter().all(|m| m.dir * (m.at.x - cam_x) > cam.half_width_at(m.at.y, aspect) + 1.5) {
                    self.guests.musk.clear();
                    self.guests.next_musk = MUSK_EVERY.0 + (MUSK_EVERY.1 - MUSK_EVERY.0) * self.rng.unit();
                }
            }
        }
    }

    // roadmap: the worry ring, while it stands. Now and then two neighbours
    // trade places (each walks to the other's spot, then turns horns out).
    // A marching block near: the ring's middle backs away from the block's
    // middle (mostly sideways, a little in depth), never past GIVE_MOST from
    // home (once backing off, the block must get GIVE_HOLD further away to
    // stop them: no stutter). The block gone off but still on parade, they
    // hold the ground they're on; the parade over (the 3x3 broken), they
    // edge back home, slower than they gave it up.
    // The ring's members follow their moving spots by the same walk.
    fn ring_jostle(&mut self, dt: f32) {
        self.guests.next_shuffle -= dt;
        if self.guests.next_shuffle <= 0.0 {
            let a = self.rng.below(MUSK_N as u32) as usize;
            let b = (a + 1) % MUSK_N;
            let (sa, sb) = (self.guests.seat.iter().position(|&s| s == a), self.guests.seat.iter().position(|&s| s == b));
            if let (Some(i), Some(j)) = (sa, sb) { self.guests.seat.swap(i, j); self.tally.musk_shuffles += 1; }
            self.guests.next_shuffle = SHUFFLE_EVERY.0 + (SHUFFLE_EVERY.1 - SHUFFLE_EVERY.0) * self.rng.unit();
        }
        let mid = self.guests.mid;
        let near = GIVE_NEAR + if self.guests.giving { GIVE_HOLD } else { 0.0 };
        let (mut sum, mut n, mut parade) = (Vec2::new(0.0, 0.0), 0.0, false);
        for p in &self.penguins {
            if !matches!(p.plan, PPlan::March { .. }) { continue; }
            parade = true;
            if p.body.at.sub(mid).len() < near { sum = sum.add(p.body.at); n += 1.0; }
        }
        let home = self.guests.home;
        let to = if n > 0.0 {
            let block = sum.scale(1.0 / n);
            let mut away = mid.sub(block);
            away.y *= 0.4; // mostly sideways: the depth of the yard is shallow
            if away.len() < 1e-3 { away = Vec2::new(self.guests.away, 0.0); }
            if !self.guests.giving { self.guests.giving = true; self.tally.ring_gave_ground += 1; }
            mid.add(away.norm().scale(GIVE * dt))
        } else if parade {
            self.guests.giving = false;
            mid // holding the ground they're on
        } else {
            self.guests.giving = false;
            let back = home.sub(mid);
            mid.add(back.norm().scale((REGAIN * dt).min(back.len())))
        };
        // no further than GIVE_MOST from home, and inside the yard's depth
        let off = to.sub(home);
        let to = if off.len() > GIVE_MOST { home.add(off.norm().scale(GIVE_MOST)) } else { to };
        self.guests.mid = Vec2::new(to.x, to.y.clamp(Z_NEAR + RING.1 + 0.3, Z_FAR - RING.1 - 0.3));
    }

    /// A snowball found a muskox: a toss of the head and a snort.
    pub(super) fn muskox_struck(&mut self, k: usize) {
        let m = &mut self.guests.musk[k];
        m.toss = 0.6;
        let n = m.nose();
        self.snowballs.splat([n[0], n[1], n[2] - 0.02]);
        self.tally.musk_hits += 1;
    }
}

impl Green {
    // roadmap: the ferry. A muskox at a near depth, just past the right wing,
    // facing left, the aviator on its back (no longer up in the hills); it
    // plods in to a spot near the middle of the view, the deer riding: belly
    // on the saddle, facing the way they go, legs flung fore and aft, rocking
    // as if in the air, head up. There it lowers its head and leans (LEAN):
    // the passenger, at last, finds out, and goes off head over heels into
    // the snow (the end of any flight: down, up, a shake, a look round). The
    // muskox plods on out past the left wing without a backward look.
    pub(super) fn start_ferry(&mut self, deer: u64) {
        let z = 3.2 + 1.8 * self.rng.unit();
        let hw = self.cam.half_width_at(z, self.aspect);
        let at = Vec2::new(self.cam.x + hw + 1.6, z);
        let mut m = Muskox::new(at, -1.0, 1.05, self.now);
        m.scarf = Some(crate::guests::Scarf::any(self.rng.unit())); // the kind one always wears one
        m.lift = self.ground.height(at.x, at.y);
        let drop_x = self.cam.x + 0.15 * hw * self.rng.signed();
        self.guests.ferry = Some(Ferry { musk: m, deer, drop_x, stage: FerryDo::In, since: self.now });
        if let Some(d) = self.deer.all.iter_mut().find(|d| d.body.id == deer) {
            d.body.far = false;
            d.body.legs_do = crate::deer::Legs::Leap;
            d.body.dir = -1.0;
            d.aim = None;
            d.plan = super::green_deer::DPlan::Ferried;
        }
        self.tally.rescues += 1;
    }

    pub(super) fn tend_ferry(&mut self, dt: f32) {
        let now = self.now;
        let Some(mut f) = self.guests.ferry.take() else { return };
        let riding = matches!(f.stage, FerryDo::In | FerryDo::Lean);
        match f.stage {
            FerryDo::In => {
                f.musk.speed = FERRY_WALK;
                f.musk.at.x += f.musk.dir * FERRY_WALK * dt;
                f.musk.nod_to = 0.1;
                if f.musk.dir * (f.musk.at.x - f.drop_x) >= 0.0 { f.stage = FerryDo::Lean; f.since = now; }
            }
            FerryDo::Lean => {
                f.musk.speed = 0.0;
                f.musk.nod_to = 0.7; // head down: off you get
                if now - f.since >= LEAN {
                    f.stage = FerryDo::Out;
                    if let Some(d) = self.deer.all.iter_mut().find(|d| d.body.id == f.deer) {
                        // and it finds out: off it goes, head over heels
                        let air = d.body.air;
                        d.body.legs_do = crate::deer::Legs::Flail;
                        d.game = air.max(0.3);
                        d.plan = super::green_deer::DPlan::Fly { stage: super::green_deer::Flight::Fall, since: now };
                    }
                }
            }
            FerryDo::Out => {
                f.musk.speed = FERRY_WALK;
                f.musk.at.x += f.musk.dir * FERRY_WALK * dt;
                f.musk.nod_to = 0.1;
            }
        }
        f.musk.lift = self.ground.height(f.musk.at.x, f.musk.at.y);
        f.musk.step(dt);
        if riding && f.stage != FerryDo::Out {
            // the passenger: belly on the saddle, a little forward of the middle, rocking as if it were flying
            let (mx, mz, top, dir) = (f.musk.at.x, f.musk.at.y, f.musk.lift + 0.88 * f.musk.h, f.musk.dir);
            let ground = self.ground.height(mx, mz - 0.03);
            if let Some(d) = self.deer.all.iter_mut().find(|d| d.body.id == f.deer) {
                d.body.at = Vec2::new(mx + 0.08 * dir, mz - 0.03);
                d.body.dir = dir;
                d.body.lift = ground;
                d.body.air = (top - 0.52 * d.body.h - ground) / d.body.h;
                d.body.pitch = 0.12 * (now * 2.3).sin();
                d.body.speed = FERRY_WALK; // (its scarf streams back as if it were)
            } else {
                f.stage = FerryDo::Out; // (its passenger gone somehow: on its way)
            }
        }
        let hw = self.cam.half_width_at(f.musk.at.y, self.aspect);
        let gone = f.stage == FerryDo::Out && f.musk.dir * (f.musk.at.x - self.cam.x) > hw + 1.6;
        if !gone { self.guests.ferry = Some(f); }
    }
}
