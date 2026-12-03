// tour — Pip2's tour of the yards (user, session 3: "Hopping pip would be
// after 5 minutes time, camera pans to sky, clouds & stars move 360 degrees to
// hint at 'travel', and then camera pans back to earth and we land in a
// different (or newly spawned) yard"; "10 minutes per yard before the sky swap
// in tour mode"; "we will visit the constellation yard either by hop or by
// occasional linger anyway").
//
// The clock of it, kept by the app, not the scenes (a swap makes the scenes
// anew). A stay of EVERY in a yard; then a passage of PASSAGE: the cameras
// tilt up into the sky, the sky turns once round, and at its middle (the land
// out of sight) the yards are swapped; the cameras come back down into the
// new ones. Where next: round Pip2's dial (the elves' green, the reindeer, the
// bears, the penguins), never where it is, and now and then (LINGER) a stay
// in the aurora yard instead: the sky it passes through, lingered in.

use crate::scene::Yard;

/// Minutes in a yard before the sky passage: the home of the settings file's `tour_minutes`, tune it there or here
/// (user, session 3: "I'm thinking 10 minutes per yard"; then "add a global that can be tuned later if 15 minutes is
/// exactly right").
pub const TOUR_MINUTES: f32 = 10.0;
#[cfg(test)]
pub const EVERY: f32 = TOUR_MINUTES * 60.0;
pub const PASSAGE: f32 = 9.0;   // seconds of sky between yards
const SWAP_AT: f32 = 0.5;       // the yards change at the passage's middle (looking straight up)
const LINGER: f32 = 0.2;        // the share of hops that stay in the sky (the aurora yard) for a while
/// Pip2's dial, in order round it.
pub const DIAL: [Yard; 4] = [Yard::Elves, Yard::Reindeer, Yard::Bears, Yard::Penguins];

pub struct Tour {
    clock: f32,            // seconds since the last landing
    every: f32,            // seconds in a yard (tour_minutes)
    swapped: bool,         // this passage's swap done
    pub yard: Yard,        // the yard the main screen is in
    roll: u64,             // where next's dice
}

#[derive(Debug, PartialEq)]
pub enum Hop { Stay, Swap(Yard) }

impl Tour {
    pub fn new(start: Yard, seed: u64, minutes: f32) -> Tour { Tour { clock: 0.0, every: 60.0 * minutes.max(0.5), swapped: false, yard: start, roll: seed | 1 } }

    fn unit(&mut self) -> f32 {
        self.roll = self.roll.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.roll >> 40) as f32 / (1u64 << 24) as f32
    }

    // roadmap: the next yard: from the aurora, onward round the dial from a
    // random place; from a dial yard, now and then the aurora (a linger),
    // otherwise the next round the dial.
    fn next(&mut self) -> Yard {
        match DIAL.iter().position(|y| *y == self.yard) {
            None => DIAL[((self.unit() * DIAL.len() as f32) as usize).min(DIAL.len() - 1)],
            Some(k) => if self.unit() < LINGER { Yard::Aurora } else { DIAL[(k + 1) % DIAL.len()] },
        }
    }

    /// Time passes: Swap once in each passage, at its middle, with the yard to change to.
    pub fn step(&mut self, dt: f32) -> Hop {
        self.clock += dt.max(0.0);
        if self.clock >= self.every + PASSAGE {
            self.clock -= self.every + PASSAGE;
            self.swapped = false;
        }
        if !self.swapped && self.clock >= self.every + SWAP_AT * PASSAGE {
            self.swapped = true;
            self.yard = self.next();
            return Hop::Swap(self.yard);
        }
        Hop::Stay
    }

    /// A fresh seed for the yards it lands in (user, session 3: "the tour always going somewhere new (new seed) likely
    /// prevents crusty build up": every landing a new green, a new herd, a new valley).
    pub fn fresh_seed(&mut self) -> u64 { self.unit(); self.roll }

    /// How far through a passage (0..1), or None between them.
    pub fn travel(&self) -> Option<f32> {
        (self.clock >= self.every).then(|| ((self.clock - self.every) / PASSAGE).min(1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tour_hops_every_ten_minutes_at_the_top_of_a_passage_round_the_dial_lingering_now_and_then() {
        let mut t = Tour::new(Yard::Elves, 7, TOUR_MINUTES);
        let mut swaps: Vec<(f32, Yard)> = Vec::new();
        let mut was = Yard::Elves;
        for n in 1..=(20 * 3600 * 20) {
            let clock = (n as f64 * 0.05) as f32; // counted, not summed: a long f32 sum drifts
            if let Hop::Swap(y) = t.step(0.05) {
                let p = t.travel().expect("a swap is mid-passage");
                assert!((p - 0.5).abs() < 0.02, "swapped at {p:.2} of the passage");
                assert_ne!(y, was, "never where it is");
                swaps.push((clock, y));
                was = y;
            }
        }
        let gaps: Vec<f32> = swaps.windows(2).map(|w| w[1].0 - w[0].0).collect();
        assert!(gaps.iter().all(|g| (g - (EVERY + PASSAGE)).abs() < 0.2), "a hop every stay and passage: {gaps:?}");
        assert!((swaps[0].0 - (EVERY + 0.5 * PASSAGE)).abs() < 0.2, "the first at ten minutes and a half passage");
        let lingers = swaps.iter().filter(|s| s.1 == Yard::Aurora).count();
        assert!(lingers > 0 && lingers * 3 < swaps.len(), "a linger in the sky now and then: {lingers} of {}", swaps.len());
        for y in DIAL { assert!(swaps.iter().any(|s| s.1 == y), "{y:?} visited"); }
        assert!(swaps.windows(2).all(|w| w[0].1 != Yard::Aurora || w[1].1 != Yard::Aurora), "a linger is followed by the dial");
    }

    #[test]
    fn between_passages_there_is_no_travel() {
        let mut t = Tour::new(Yard::Bears, 3, TOUR_MINUTES);
        assert_eq!(t.travel(), None);
        for _ in 0..(EVERY as usize * 20 - 1) { t.step(0.05); }
        assert_eq!(t.travel(), None, "just before the passage");
        for _ in 0..40 { t.step(0.05); }
        assert!(t.travel().is_some_and(|p| p > 0.0 && p < 1.0));
        for _ in 0..(PASSAGE as usize * 20) { t.step(0.05); }
        assert_eq!(t.travel(), None, "landed");
    }
}
