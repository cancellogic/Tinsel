// feeling — an elf's inner life, small enough to follow from across the room.
//
// A feeling is three numbers (PAD: pleasure, arousal, dominance). Fear and fury
// are both unhappy and stirred up; dominance tells them apart. Temperament is
// genetic: where an elf's feelings rest, how hard events move them, how fast
// they come back. Fondness is one pointer, not a relationship matrix.
// The rule above all: if a watcher couldn't notice it within a minute, don't
// simulate it.

#![allow(dead_code)]

use crate::arena::Id;

/// Pleasure, arousal, dominance, each in -1..1.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Pad { pub p: f32, pub a: f32, pub d: f32 }

impl Pad {
    pub const fn new(p: f32, a: f32, d: f32) -> Pad { Pad { p, a, d } }
    pub fn clamp(self) -> Pad { Pad::new(self.p.clamp(-1.0, 1.0), self.a.clamp(-1.0, 1.0), self.d.clamp(-1.0, 1.0)) }
    pub fn lerp(self, o: Pad, t: f32) -> Pad {
        Pad::new(self.p + (o.p - self.p) * t, self.a + (o.a - self.a) * t, self.d + (o.d - self.d) * t)
    }
}

/// Named corners of the space: for tests, the face sheet's grid and reading logs.
pub mod looks {
    use super::Pad;
    pub const DELIGHTED: Pad = Pad::new(0.8, 0.7, 0.2);
    pub const CONTENT: Pad = Pad::new(0.7, -0.4, 0.1);
    pub const SMUG: Pad = Pad::new(0.6, -0.2, 0.8);
    pub const FRIGHTENED: Pad = Pad::new(-0.7, 0.8, -0.7);
    pub const FURIOUS: Pad = Pad::new(-0.7, 0.8, 0.7);
    pub const SULKING: Pad = Pad::new(-0.6, -0.5, -0.5);
}

/// The genetic part (Big Five as inspiration, not as five genes).
#[derive(Clone, Copy, Debug)]
pub struct Temperament {
    pub rest: Pad,   // where feelings drift back to
    pub swing: f32,  // how hard events land: 0.3 unflappable .. 1.5 volatile (neuroticism)
    pub settle: f32, // seconds for a feeling to come most of the way home
    pub kindly: f32, // -1 others' misfortune is hilarious .. 1 worrying (agreeableness)
}

/// An elf's soft spot: at most one, fading.
#[derive(Clone, Copy, Debug)]
pub struct Fond<P> { pub at: Id<P>, pub how: f32 }

/// How an elf stood in an event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role { Doer, Victim, Witness }

/// Something happened: how big, and whether it was good for those it was done to.
#[derive(Clone, Copy, Debug)]
pub struct Event { pub bang: f32, pub good: f32 } // bang 0..1, good -1..1 (coal: -0.8, a star: +0.7)

// roadmap: appraisal. Everyone near an event is stirred by its bang (arousal up).
// The doer gains dominance, the victim loses it. Pleasure moves by how good the
// event was for this elf: the victim feels `good`; the doer feels it as mischief
// does, |good| tinted by temperament (an unkind doer enjoys a bad deed); a
// witness takes it through `kindly` (a bad thing to someone else is funny to the
// unkind, upsetting to the kind) and then through its own current mood, so a
// cheerful witness finds the bang delightful and a frightened one terrifying.
// Everything scales by swing.
pub fn appraise(now: Pad, t: &Temperament, e: Event, role: Role) -> Pad {
    let s = t.swing;
    let felt = match role {
        Role::Victim => e.good,
        Role::Doer => e.good.abs() * (0.2 - 0.6 * t.kindly).max(0.0) + e.good.max(0.0),
        Role::Witness => {
            let toward = if e.good < 0.0 { -t.kindly * e.good.abs() } else { e.good * 0.5 };
            toward + 0.5 * now.p * e.bang // a mood colours what it sees
        }
    };
    let dom = match role { Role::Doer => 0.5, Role::Victim => -0.6, Role::Witness => 0.0 };
    Pad::new(now.p + s * felt * 0.6, now.a + s * e.bang * 0.8, now.d + s * dom * e.bang.max(0.3)).clamp()
}

// roadmap: drift home. Exponential approach to the temperament's rest over
// `settle` seconds (time constant settle/3, so about 95% home by then).
// Arousal comes down twice as fast as the rest: a startle passes, a sulk lingers.
pub fn settle(now: Pad, t: &Temperament, dt: f32) -> Pad {
    let k = 1.0 - (-3.0 * dt / t.settle.max(0.1)).exp();
    let ka = 1.0 - (-6.0 * dt / t.settle.max(0.1)).exp();
    let mut out = now.lerp(t.rest, k);
    out.a = now.a + (t.rest.a - now.a) * ka;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const EVEN: Temperament = Temperament { rest: Pad::new(0.3, -0.1, 0.0), swing: 1.0, settle: 60.0, kindly: 0.5 };

    #[test]
    fn coal_makes_its_victim_sour_and_small_and_the_mood_comes_home() {
        let coal = Event { bang: 0.4, good: -0.8 };
        let hit = appraise(EVEN.rest, &EVEN, coal, Role::Victim);
        assert!(hit.p < EVEN.rest.p - 0.3 && hit.d < EVEN.rest.d, "{hit:?}");
        let mut m = hit;
        for _ in 0..(60 * 60) { m = settle(m, &EVEN, 1.0 / 60.0); }
        assert!((m.p - EVEN.rest.p).abs() < 0.05, "home after a minute: {m:?}");
    }

    #[test]
    fn the_same_bang_frightens_the_victim_and_emboldens_the_doer() {
        let firework = Event { bang: 1.0, good: -0.5 };
        let doer = appraise(EVEN.rest, &EVEN, firework, Role::Doer);
        let victim = appraise(EVEN.rest, &EVEN, firework, Role::Victim);
        assert!(doer.d > 0.3 && victim.d < -0.3, "dominance tells fury from fear");
        assert!(doer.a > 0.5 && victim.a > 0.5, "both are stirred up");
    }

    #[test]
    fn an_unkind_witness_laughs_where_a_kind_one_winces() {
        let mean = Temperament { kindly: -0.8, ..EVEN };
        let kind = Temperament { kindly: 0.8, ..EVEN };
        let pratfall = Event { bang: 0.5, good: -0.6 };
        assert!(appraise(EVEN.rest, &mean, pratfall, Role::Witness).p > EVEN.rest.p);
        assert!(appraise(EVEN.rest, &kind, pratfall, Role::Witness).p < EVEN.rest.p);
    }
}
