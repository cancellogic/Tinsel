// beat — the beat keeper: a steady slower rate over an uneven faster one
// (Dustan, 12-10: the Pi 5 at a cap of 30 managed 27 or 24 by turns, gaps of
// 33 and 54 ms, and a steady 20 looks better; "drop to 20fps if it can't").
// Session only: the saved cap never changes, and the rate never goes above it.
//
// roadmap: the rates are the refresh's divisors (RUNGS, for a 60 Hz screen:
// every frame cap the menu offers is one), never below 12 (a long compile
// beside us slows the saver, but doesn't stop it, Dustan 12-10). Each
// presented frame's gap is noted; over the last WINDOW gaps, if more than
// LATE_SHARE ran over 1.25 beats of the rate in force, step down a rung (the
// gaps start over). After `wait` seconds on a lower rung (RETRY: a short
// rest, Dustan: "about 3 seconds"), try the rung above, judged quickly, over
// only TRY_WINDOW gaps, so a failed try costs well under a second of uneven
// frames. Each try that fails doubles the wait (to RETRY_MAX), so while the
// machine stays busy the tries grow rare; one that holds for PROVE seconds
// earns the short rest back. Back at the chosen cap within RETRY_MAX of the
// load lifting, one rung at a time. A gap over LONG_GAP is a pause, not a
// slow frame, and frames the main loop didn't pace (resting, refused, the
// picker) break the chain (pause); at high rates "late" allows JITTER past
// the beat (60 fps on a 15.6 ms Windows timer).

use std::time::Instant;

pub const RUNGS: [u32; 5] = [60, 30, 20, 15, 12];
pub const WINDOW: usize = 40;
pub const TRY_WINDOW: usize = 12;
pub const LATE_SHARE: f32 = 0.25;
pub const RETRY: f32 = 3.0;
pub const RETRY_MAX: f32 = 30.0;
pub const PROVE: f32 = 10.0;
pub const LONG_GAP: f32 = 0.5;   // seconds: a gap longer is a pause, not lateness (Gemini's review, 12-14)
pub const JITTER: f32 = 0.008;   // seconds a frame may run past its beat and still be on time at a high rate (a Windows timer tick is 15.6 ms)

pub struct Beat {
    rung: Option<usize>, // the rung kept to (None: the chosen cap)
    gaps: Vec<f32>,
    last: Option<Instant>,
    since: f32,          // seconds on this rung
    wait: f32,           // seconds before trying the rung above
    tried: bool,         // this rung is a retry, not yet proved
}

impl Default for Beat { fn default() -> Self { Beat { rung: None, gaps: Vec::new(), last: None, since: 0.0, wait: RETRY, tried: false } } }

impl Beat {
    /// The rate in force under a chosen cap: the cap, or the rung kept to below it.
    pub fn rate(&self, cap: u32) -> u32 {
        match self.rung { Some(r) => RUNGS[r].min(cap), None => cap }
    }

    /// Break the chain of gaps (a display asleep, a refused frame, the picker holding the scene): the next present starts fresh.
    pub fn pause(&mut self) { self.last = None; }

    /// A frame presented now under a chosen cap.
    pub fn presented(&mut self, cap: u32) {
        let now = Instant::now();
        let gap = self.last.map(|l| now.duration_since(l).as_secs_f32());
        self.last = Some(now);
        // a gap of over LONG_GAP is a pause (a window dragged, the machine asleep), not a slow frame
        if let Some(g) = gap.filter(|g| *g <= LONG_GAP) { self.note(g, cap); }
    }

    /// One gap (seconds) under a chosen cap (the logic, without the clock).
    pub fn note(&mut self, gap: f32, cap: u32) {
        let rate = self.rate(cap);
        self.since += gap;
        self.gaps.push(gap);
        if self.gaps.len() > WINDOW { self.gaps.remove(0); }
        if self.tried && self.since >= PROVE { self.tried = false; self.wait = RETRY; } // the faster rate held: proved
        let window = if self.tried { TRY_WINDOW } else { WINDOW };
        let late_after = (1.25 / rate as f32).max(1.0 / rate as f32 + JITTER); // (at 60: 24.7 ms, past a timer's jitter, short of a missed refresh's 33)
        let late = self.gaps.iter().rev().take(window).filter(|g| **g > late_after).count();
        if self.gaps.len() >= window && late as f32 > LATE_SHARE * window as f32 {
            // can't keep this beat: down a rung (if a retry failed, wait longer before the next)
            if let Some(down) = RUNGS.iter().position(|r| *r < rate) {
                if self.tried { self.wait = (self.wait * 2.0).min(RETRY_MAX); }
                self.rung = Some(down);
                self.reset(false);
            }
            return;
        }
        if let Some(r) = self.rung {
            if self.since >= self.wait {
                // try the rung above (back to the chosen cap once it's there)
                self.rung = (r > 0 && RUNGS[r - 1] < cap).then_some(r - 1);
                self.reset(true);
            }
        }
    }

    fn reset(&mut self, tried: bool) { self.gaps.clear(); self.since = 0.0; self.tried = tried; }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(b: &mut Beat, cap: u32, secs: f32, gap: impl Fn(usize) -> f32) {
        let mut t = 0.0;
        let mut k = 0;
        while t < secs { let g = gap(k); b.note(g, cap); t += g; k += 1; }
    }
    #[test]
    fn a_coarse_timer_at_sixty_is_on_time_and_a_pause_is_not_lateness() {
        // 60 fps on a coarse timer: now and then woken late, a 23 ms gap (under the 24.7 ms that counts as late)
        let mut b = Beat::default();
        run(&mut b, 60, 30.0, |k| if k % 3 == 0 { 0.023 } else { 0.0137 });
        assert_eq!(b.rate(60), 60, "a timer's jitter is not a missed beat");
        // missed refreshes (33 ms) half the time: down
        let mut c = Beat::default();
        run(&mut c, 60, 5.0, |k| if k % 2 == 0 { 0.033 } else { 0.0167 });
        assert_eq!(c.rate(60), 30);
        // one long pause among steady frames (presented() drops it; note() is fed what it keeps)
        let mut d = Beat::default();
        for k in 0..400 { let g = if k == 200 { 3.0 } else { 1.0 / 30.0 }; if g <= LONG_GAP { d.note(g, 30); } }
        assert_eq!(d.rate(30), 30);
    }

    #[test]
    fn a_steady_machine_keeps_its_cap() {
        let mut b = Beat::default();
        run(&mut b, 30, 120.0, |_| 1.0 / 30.0);
        assert_eq!(b.rate(30), 30);
    }
    #[test]
    fn the_pis_uneven_thirty_settles_at_twenty_and_tries_again_less_often() {
        let mut b = Beat::default();
        // a frame takes 37 ms: at 30, 33 and 54 ms by turns; at 20 it keeps 50
        let pi = |b: &Beat| if b.rate(30) == 30 { |k: usize| if k % 2 == 0 { 0.033 } else { 0.054 } } else { |_: usize| 0.050 };
        for _ in 0..80 { let f = pi(&b); b.note(f(0), 30); let f = pi(&b); b.note(f(1), 30); }
        assert_eq!(b.rate(30), 20, "down a rung within a few seconds");
        // a long run: count the seconds spent trying 30 again
        let (mut at30, mut t) = (0.0, 0.0);
        let mut k = 0;
        while t < 600.0 {
            let r = b.rate(30);
            let g = if r == 30 { if k % 2 == 0 { 0.033 } else { 0.054 } } else { 0.050 };
            if r == 30 { at30 += g; }
            b.note(g, 30);
            t += g; k += 1;
        }
        assert!(at30 < 15.0, "tries are short and grow rare ({at30:.1} s of ten minutes at 30)");
        assert_eq!(b.rate(30), 20);
        assert!(b.wait > RETRY, "a failed retry waits longer");
    }
    #[test]
    fn a_passing_hard_spell_comes_back_up_and_never_above_the_cap() {
        let mut b = Beat::default();
        run(&mut b, 30, 3.0, |k| if k % 2 == 0 { 0.033 } else { 0.054 }); // (down after WINDOW gaps, about 1.75 s; resting)
        assert_eq!(b.rate(30), 20);
        run(&mut b, 30, 5.0, |_| 1.0 / 30.0); // easy again (the try holds)
        assert_eq!(b.rate(30), 30, "back to the chosen cap within a few seconds");
        assert_eq!(b.rate(20), 20);
        // a long compile beside us: down to the floor, never below; back up within RETRY_MAX once it ends
        let mut d = Beat::default();
        let busy = |b: &Beat| 1.5 / b.rate(30) as f32; // every frame half a beat late, at any rate
        for _ in 0..20000 { let g = busy(&d); d.note(g, 30); }
        assert_eq!(d.rate(30), 12, "the floor");
        let mut t = 0.0;
        while d.rate(30) < 30 { d.note(1.0 / 30.0, 30); t += 1.0 / 30.0; assert!(t < RETRY_MAX + 3.0 * RETRY + 5.0, "back up promptly"); }
        let mut c = Beat::default();
        run(&mut c, 20, 120.0, |_| 0.05);
        assert_eq!(c.rate(20), 20);
    }
}
