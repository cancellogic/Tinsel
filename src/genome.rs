// genome — what makes one elf itself (28 genes so far). One table per kind lists every gene once
// (name, range, home), the way Pumpkin Patch's cultivar traits did; an elf's
// genome is one number per row, rolled from its seed. Code reads genes by name
// (`g.get(EG::Sway)`), and a test keeps names and rows in step. Shape, paint and
// face genes join as those parts arrive; these are the ones the crude runway
// elf needs.

#![allow(dead_code)]

use crate::feeling::{Pad, Temperament};
use crate::gait::Gait;
use crate::pantin::Stock;
use crate::sim::Rng;

pub struct Gene {
    pub name: &'static str,
    pub lo: f32,
    pub hi: f32,
    pub home: f32,       // the typical elf: rolls cluster here
    pub note: &'static str,
}

/// Elf genes, in table order. A test holds them in step with ELF_GENES.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EG {
    Height, Girth, Head, HatSize, HeadSquare, Lumpy, Snap, Damp,
    Stride, Cadence, Bounce, Sway, Line, Counter, ArmSwing, Chin,
    Regularity, Poise, Lean, Drive, Asym, Catch,
    RestP, RestA, RestD, Swing, Settle, Kindly,
}

pub static ELF_GENES: &[Gene] = &[
    Gene { name: "height",    lo: 0.70, hi: 1.35, home: 1.0,  note: "x the rig's height: short .. beanpole" },
    Gene { name: "girth",     lo: 0.70, hi: 1.55, home: 1.0,  note: "x the body's width: trim .. round (head and hat have their own)" },
    Gene { name: "head",      lo: 0.85, hi: 1.30, home: 1.05, note: "x head card size: bigger reads better" },
    Gene { name: "hat_size",  lo: 0.35, hi: 1.10, home: 0.70, note: "x hat: a tiny cap .. the full sock (small hats leave the brows free)" },
    Gene { name: "head_square", lo: 0.0, hi: 1.0, home: 0.45, note: "head cut: circle .. rounded rectangle" },
    Gene { name: "lumpy",     lo: 0.15, hi: 1.0,  home: 0.55, note: "how wobbly the scissors were: every card, the head most" },
    Gene { name: "snap",      lo: 5.0,  hi: 14.0, home: 9.0,  note: "card stock crispness (rad/s)" },
    Gene { name: "damp",      lo: 0.15, hi: 0.90, home: 0.35, note: "under 1 wobbles: the dopey gene" },
    Gene { name: "stride",    lo: 0.70, hi: 1.30, home: 1.0,  note: "x step length" },
    Gene { name: "cadence",   lo: 0.75, hi: 1.30, home: 1.0,  note: "x steps per second" },
    Gene { name: "bounce",    lo: 0.0,  hi: 1.0,  home: 0.4,  note: "vertical bob" },
    Gene { name: "sway",      lo: 0.0,  hi: 1.0,  home: 0.35, note: "hip swing: the sashay" },
    Gene { name: "line",      lo: -0.7, hi: 1.0,  home: 0.15, note: "feet: wide straddle .. under the hips .. crossing over" },
    Gene { name: "counter",   lo: 0.0,  hi: 1.0,  home: 0.4,  note: "shoulders twisting against hips" },
    Gene { name: "arm_swing", lo: 0.0,  hi: 1.0,  home: 0.5,  note: "" },
    Gene { name: "chin",      lo: -1.0, hi: 1.0,  home: 0.1,  note: "head carriage: down-cast .. haughty" },
    Gene { name: "regularity", lo: 0.4, hi: 1.0,  home: 0.85, note: "steps: wayward .. metronome" },
    Gene { name: "poise",     lo: 0.1,  hi: 1.0,  home: 0.6,  note: "head: rides the body .. glides level" },
    Gene { name: "lean",      lo: -0.7, hi: 0.7,  home: 0.0,  note: "posture: slumped .. puffed up" },
    Gene { name: "drive",     lo: -0.8, hi: 0.8,  home: 0.0,  note: "motion from the hips .. from the shoulders" },
    Gene { name: "asym",      lo: -0.4, hi: 0.4,  home: 0.0,  note: "a favoured side (rolls cluster at none)" },
    Gene { name: "catch",     lo: 0.1,  hi: 0.9,  home: 0.5,  note: "saves a wobble with a quick step" },
    Gene { name: "rest_p",    lo: -0.4, hi: 0.8,  home: 0.3,  note: "resting pleasure: grump .. sunny" },
    Gene { name: "rest_a",    lo: -0.6, hi: 0.5,  home: -0.1, note: "resting arousal: dozy .. twitchy" },
    Gene { name: "rest_d",    lo: -0.6, hi: 0.6,  home: 0.0,  note: "resting dominance: meek .. bossy" },
    Gene { name: "swing",     lo: 0.3,  hi: 1.5,  home: 0.8,  note: "how hard events land" },
    Gene { name: "settle",    lo: 20.0, hi: 120.0, home: 50.0, note: "seconds to get over things" },
    Gene { name: "kindly",    lo: -1.0, hi: 1.0,  home: 0.3,  note: "others' misfortune: funny .. worrying" },
];

#[derive(Clone, Debug, PartialEq)]
pub struct Genome { vals: Vec<f32> }

impl Genome {
    /// Every gene at home: the typical elf (the face sheet's model, the tests' elf).
    pub fn home() -> Genome { Genome { vals: ELF_GENES.iter().map(|g| g.home).collect() } }

    // roadmap: per gene, a triangular roll (the mean of two uniforms, peaked in
    // the middle) laid either side of home: below home it spans lo..home, above
    // it home..hi. So most elves are near typical, every range is reachable, and
    // a lopsided range (home near one end) stays lopsided.
    pub fn roll(seed: u64) -> Genome { Genome::roll_spread(seed, 1.0) }

    /// A roll whose spread from typical is scaled by `spread` (PULP's variety:
    /// 0 every elf typical, 1 as designed, above 1 more extremes, clamped to range).
    pub fn roll_spread(seed: u64, spread: f32) -> Genome {
        let mut rng = Rng::new(seed ^ 0x_E1F_6E7E);
        let vals = ELF_GENES.iter().map(|g| {
            let t = ((rng.unit() + rng.unit() - 1.0) * spread.max(0.0)).clamp(-1.0, 1.0); // -1..1, peaked at 0
            if t < 0.0 { g.home + (g.home - g.lo) * t } else { g.home + (g.hi - g.home) * t }
        }).collect();
        Genome { vals }
    }

    pub fn get(&self, g: EG) -> f32 { self.vals[g as usize] }
    /// By table position, for walking ELF_GENES (the design file).
    pub fn get_index(&self, i: usize) -> f32 { self.vals[i] }
    pub fn set_index(&mut self, i: usize, v: f32) { let s = &ELF_GENES[i]; self.vals[i] = v.clamp(s.lo, s.hi); }

    /// The same genome with one gene set (clamped to its range): for test elves like Red.
    pub fn with(mut self, g: EG, v: f32) -> Genome {
        let spec = &ELF_GENES[g as usize];
        self.vals[g as usize] = v.clamp(spec.lo, spec.hi);
        self
    }

    pub fn stock(&self) -> Stock { Stock { snap: self.get(EG::Snap), damp: self.get(EG::Damp) } }

    pub fn temperament(&self) -> Temperament {
        Temperament {
            rest: Pad::new(self.get(EG::RestP), self.get(EG::RestA), self.get(EG::RestD)),
            swing: self.get(EG::Swing),
            settle: self.get(EG::Settle),
            kindly: self.get(EG::Kindly),
        }
    }

    /// The walk this elf was born with (feelings bend it: gait::Gait::moody).
    // roadmap: the walk this elf was born with, bent a little by its build:
    // tall elves stride longer, round ones stride shorter, sway more and
    // bounce less (the waddle comes for free).
    pub fn gait(&self) -> Gait {
        let (h, g) = (self.get(EG::Height) - 1.0, self.get(EG::Girth) - 1.0);
        Gait {
            stride: self.get(EG::Stride) * (1.0 + 0.5 * h - 0.25 * g), cadence: self.get(EG::Cadence),
            bounce: (self.get(EG::Bounce) - 0.2 * g).clamp(0.0, 1.0),
            sway: (self.get(EG::Sway) + 0.35 * g).clamp(0.0, 1.0), line: self.get(EG::Line), counter: self.get(EG::Counter),
            arm_swing: self.get(EG::ArmSwing), chin: self.get(EG::Chin),
            regularity: self.get(EG::Regularity), poise: self.get(EG::Poise), lean: self.get(EG::Lean),
            drive: self.get(EG::Drive), asym: self.get(EG::Asym), catch: self.get(EG::Catch),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gene_names_match_table_rows() {
        use EG::*;
        let named = [(Height, "height"), (Girth, "girth"), (Head, "head"), (HatSize, "hat_size"), (HeadSquare, "head_square"), (Lumpy, "lumpy"), (Snap, "snap"), (Damp, "damp"), (Stride, "stride"), (Cadence, "cadence"),
            (Bounce, "bounce"), (Sway, "sway"), (Line, "line"), (Counter, "counter"), (ArmSwing, "arm_swing"), (Chin, "chin"),
            (Regularity, "regularity"), (Poise, "poise"), (Lean, "lean"), (Drive, "drive"), (Asym, "asym"), (Catch, "catch"),
            (RestP, "rest_p"), (RestA, "rest_a"), (RestD, "rest_d"), (Swing, "swing"), (Settle, "settle"), (Kindly, "kindly")];
        assert_eq!(named.len(), ELF_GENES.len());
        for (g, n) in named { assert_eq!(ELF_GENES[g as usize].name, n); }
        for g in ELF_GENES { assert!(g.lo <= g.home && g.home <= g.hi, "{}", g.name); }
    }

    #[test]
    fn variety_zero_makes_typical_elves_and_more_variety_more_extremes() {
        assert_eq!(Genome::roll_spread(5, 0.0), Genome::home());
        let spread = |k: f32| (0..500).map(|s| (Genome::roll_spread(s, k).get(EG::Girth) - 1.0).abs()).sum::<f32>();
        assert!(spread(2.0) > spread(1.0) && spread(1.0) > spread(0.5));
        let round = Genome::home().with(EG::Girth, 1.5).gait();
        assert!(round.sway > Genome::home().gait().sway && round.stride < Genome::home().gait().stride, "round elves waddle");
    }

    #[test]
    fn rolls_stay_in_range_cluster_near_home_and_repeat_by_seed() {
        assert_eq!(Genome::roll(42), Genome::roll(42));
        assert_ne!(Genome::roll(42), Genome::roll(43));
        let crowd: Vec<Genome> = (0..2000).map(Genome::roll).collect();
        for (i, g) in ELF_GENES.iter().enumerate() {
            let xs: Vec<f32> = crowd.iter().map(|e| e.vals[i]).collect();
            assert!(xs.iter().all(|x| *x >= g.lo && *x <= g.hi), "{} out of range", g.name);
            let near = xs.iter().filter(|x| (**x - g.home).abs() <= 0.5 * (g.hi - g.lo) * 0.5).count();
            assert!(near > 1000, "{}: most elves are near typical ({near}/2000)", g.name);
        }
    }
}
