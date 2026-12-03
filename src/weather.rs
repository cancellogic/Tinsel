// weather — the wind and its gusts, carried over from Pumpkin Patch. A steady
// breeze wanders to a new heading every so often, and gust fronts roll across
// the scene: each point asks gust_at(p) and gets its own arrival time from
// where it stands. The weather keeps its own salted rng, so it never takes
// draws from anything else.

use crate::draw::smoothstep;
use crate::sim::{Rng, Vec2};
use std::f32::consts::TAU;

const WEATHER_SALT: u64 = 0x6057_6057_6057_6057; // "G0ST" four times, near enough to GUST in hex
const WIND_MAG: f32 = 0.4;
const WIND_RETARGET_EVERY: f32 = 11.0;
const GUST_EVERY: (f32, f32) = (20.0, 45.0);  // seconds between gust starts
const GUST_STRENGTH: (f32, f32) = (0.55, 1.0);
const GUST_SPREAD: f32 = 0.6;    // heading scatter about the prevailing wind (rad)
const GUST_SPEED: f32 = 1.5;     // front speed (sim units/s)
const GUST_RISE: f32 = 0.6;      // seconds from the front's arrival to full strength
const GUST_HOLD: (f32, f32) = (6.0, 10.0);
const GUST_FALL: f32 = 1.5;
const GUST_LULL: f32 = 0.30;     // breathing while it holds: strength dips by up to this share...
const GUST_LULL_RATE: f32 = 2.2; // ...at this rate (rad/s)
const GUST_RAGGED: f32 = 0.30;   // arrival jitter along the front (s), so it isn't ruler-straight
const GUST_RAGGED_K: f32 = 2.3;
const GUST_PATCHY: f32 = 0.40;   // strength dip along the front

struct Gust { start: f32, dir: Vec2, strength: f32, hold: f32, phase: f32 }

// roadmap: smoothstep up over GUST_RISE, hold, smoothstep down over GUST_FALL:
// a sustained blow with no corners, breathing by a slow sine while it holds.
fn gust_envelope(t: f32, hold: f32, phase: f32) -> f32 {
    if t <= 0.0 { return 0.0; }
    let on = smoothstep(0.0, GUST_RISE, t) * (1.0 - smoothstep(GUST_RISE + hold, GUST_RISE + hold + GUST_FALL, t));
    on * (1.0 - GUST_LULL * 0.5 * (1.0 - (t * GUST_LULL_RATE + phase).cos()))
}

pub struct Weather {
    pub wind: Vec2, // the steady breeze now
    wind_target: Vec2,
    retarget: f32,
    gusts: Vec<Gust>,
    gust_cd: f32,
    rng: Rng,
    reach: f32, // half the scene's diagonal: a front starts this far upwind of centre
    t: f32,     // the weather's own clock
}

impl Weather {
    pub fn new(bounds: Vec2, seed: u64) -> Weather {
        let mut rng = Rng::new(seed ^ WEATHER_SALT);
        let gust_cd = GUST_EVERY.0 + (GUST_EVERY.1 - GUST_EVERY.0) * rng.unit();
        let wind = Vec2::new(WIND_MAG, 0.0);
        Weather { wind, wind_target: wind, retarget: WIND_RETARGET_EVERY, gusts: Vec::new(), gust_cd, rng, reach: bounds.len(), t: 0.0 }
    }

    // roadmap: every WIND_RETARGET_EVERY seconds the breeze picks a new heading
    // and strength and eases toward it. When the gust countdown lapses, a front
    // sets off along the breeze (scattered by GUST_SPREAD) and the next wait is
    // drawn. A gust is forgotten once its front, ragged edge and tail have crossed.
    pub fn update(&mut self, dt: f32) {
        self.t += dt;
        self.retarget -= dt;
        if self.retarget <= 0.0 {
            self.retarget = WIND_RETARGET_EVERY;
            let a = self.rng.unit() * TAU;
            let m = WIND_MAG * (0.3 + 0.7 * self.rng.unit());
            self.wind_target = Vec2::new(a.cos() * m, a.sin() * m);
        }
        self.wind = self.wind.add(self.wind_target.sub(self.wind).scale((0.5 * dt).min(1.0)));
        self.gust_cd -= dt;
        if self.gust_cd <= 0.0 {
            let r = &mut self.rng;
            let a = self.wind.y.atan2(self.wind.x) + GUST_SPREAD * r.signed();
            self.gusts.push(Gust {
                start: self.t,
                dir: Vec2::new(a.cos(), a.sin()),
                strength: GUST_STRENGTH.0 + (GUST_STRENGTH.1 - GUST_STRENGTH.0) * r.unit(),
                phase: r.unit() * TAU,
                hold: GUST_HOLD.0 + (GUST_HOLD.1 - GUST_HOLD.0) * r.unit(),
            });
            self.gust_cd = GUST_EVERY.0 + (GUST_EVERY.1 - GUST_EVERY.0) * r.unit();
        }
        let span = 2.0 * self.reach / GUST_SPEED + 2.0 * GUST_RAGGED + GUST_RISE + GUST_HOLD.1 + GUST_FALL;
        let t = self.t;
        self.gusts.retain(|g| t - g.start < span);
    }

    // roadmap: for each live gust, the front reaches p after travelling from the
    // upwind edge to p's place along its heading, nudged by a sine of p's place
    // across the front (raggedness); its strength dips by another sine across the
    // front (patchiness). Overlapping gusts add.
    pub fn gust_at(&self, p: Vec2) -> Vec2 {
        let mut push = Vec2::new(0.0, 0.0);
        for g in &self.gusts {
            let (along, across) = (p.dot(g.dir), p.dot(g.dir.perp()));
            let arrive = g.start + (along + self.reach) / GUST_SPEED + GUST_RAGGED * (across * GUST_RAGGED_K + g.phase).sin();
            let patchy = 1.0 - GUST_PATCHY * 0.5 * (1.0 + (across * GUST_RAGGED_K * 0.6 + g.phase * 1.7).sin());
            push = push.add(g.dir.scale(g.strength * patchy * gust_envelope(self.t - arrive, g.hold, g.phase)));
        }
        push
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gusts_come_blow_and_go() {
        let mut w = Weather::new(Vec2::new(16.0 / 9.0, 1.0), 3);
        let p = Vec2::new(0.2, -0.1);
        assert_eq!(w.gust_at(p), Vec2::new(0.0, 0.0), "calm before the first gust");
        let (mut blew, mut most) = (false, 0usize);
        for _ in 0..(400 * 30) {
            w.update(1.0 / 30.0);
            let g = w.gust_at(p);
            assert!(g.x.is_finite() && g.y.is_finite() && g.len() < 3.0);
            blew |= g.len() > 0.2;
            most = most.max(w.gusts.len());
        }
        assert!(blew, "some gust reached the point in 400 s");
        assert!(most <= 3, "spent gusts are forgotten: {most} at once");
    }
}
