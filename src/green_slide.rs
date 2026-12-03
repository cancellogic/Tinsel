// green_slide — a mini avalanche (user, session 3: "rolling snowmen balls
// could spawn ... near mountain tops and roll down to restock the supply of
// snowball piles from time to time. A mini avalanche of reindeer treats?
// maybe a total of 12 ball piles at each avalanche"; "avalanche events in
// deer park could also cover/clear lichen patches"; "the snow balls should
// cover anything they pass over with snow"). Later (Dec 2): "lets have the
// aviator bring down the avalanche and no need for other ones at deer park";
// the bears' den and the penguins' park get rare ones, "0.075% chance every
// second" (about one every 22 minutes); none across monitors. So: the deer's
// yard only when the aviator sets one off from the far peak; the penguins'
// and the bears', by chance: up on the far slope a puff of snow, then a dozen balls come
// tumbling down toward us one after another, packing down as they go, and
// each comes to rest as a pile: treats for the deer, ammunition for the
// penguins. The pile cap (green_drill's cap_piles) fades the eldest. A
// child of the green; its balls are the bears' leftover rollers.

use super::*;

const SLIDE_CHANCE: f32 = 0.00075;               // the penguins' and bears' yards: the chance each second (one in ~22 min)
pub(super) const SLIDE_BALLS: usize = 12;        // a dozen balls, a dozen piles
const PILE_OF: u8 = 6;                           // each a penguins' pile of six
const CASCADE: f32 = 3.5;                        // they set off over this long, one after another
const SPREAD: f32 = 0.55;                        // across the screen, this share of its half-width either side
const DOWNHILL: (f32, f32) = (3.6, 5.0);         // their pace toward us at the start
const FROM_PEAK_TO: (f32, f32) = (3.5, 7.0);    // set off from the far peak: they come to rest this deep
const BALL_R: (f32, f32) = (0.28, 0.42);         // their size setting off (they pack down as they roll)

pub(super) struct Slides {
    dice: crate::sim::Rng,               // its own (a roll every frame on the scene's dice would shift everything else)
    pending: Vec<(f32, Vec2, Vec2, f32)>, // balls yet to set off: when, where, how fast, how big
    forced: Option<(f32, Option<Vec2>)>,  // set off by something (a deer into the far peak): when, whatever the timer, and from where
}

impl Slides {
    pub(super) fn new() -> Slides { Slides { dice: crate::sim::Rng::new(0x5_11DE), pending: Vec::new(), forced: None } }
}

impl Slides {
    /// Something up there set one off: it comes down at `at`, the timer or no.
    pub(super) fn set_off(&mut self, at: f32, from: Option<Vec2>) { self.forced = Some((at, from)); }
}

impl Green {
    // roadmap: the avalanche, each step. Its yards only (the deer's and the
    // penguins'). Its time come: a spot up the far slope near the middle of
    // the view, a puff of snow there, and SLIDE_BALLS balls queued over
    // CASCADE seconds, spread across the view, each with a push toward the
    // camera (and a little sideways). Each, its moment come, sets off as a
    // leftover roller (the slope steers it from there, and it ends as a pile
    // of PILE_OF). Any rolling leftover covers a lichen patch it passes over
    // (a crater's green: gone under the snow), in whatever yard.
    pub(super) fn tend_slides(&mut self, dt: f32) {
        let now = self.now;
        // a rolling ball buries what it rolls over
        let balls = self.leftovers_rolling();
        if !balls.is_empty() {
            let before = self.deer.craters.len();
            self.deer.craters.retain(|c| !balls.iter().any(|(at, r)| at.sub(Vec2::new(c.x, c.z)).len() < r + 0.45));
            self.tally.patches_buried += (before - self.deer.craters.len()) as u32;
        }
        use crate::scene::Yard;
        if !matches!(self.yard, Yard::Reindeer | Yard::Penguins | Yard::Bears) { self.slides.pending.clear(); return; }
        if self.slides.pending.is_empty() {
            let set_off = self.slides.forced.is_some_and(|(t, _)| now >= t);
            let from = if set_off { self.slides.forced.and_then(|f| f.1) } else { None };
            if !set_off {
                // by chance (not in the deer's yard: there the aviator brings them down)
                let roll = self.slides.dice.unit();
                if self.yard == Yard::Reindeer || roll >= SLIDE_CHANCE * dt { return; }
            }
            self.slides.forced = None;
            if set_off { self.tally.slides_set_off += 1; }
            // from where it was set off (the far peak a deer went into: the origin plain to see), else the near ridge
            let z = from.map_or(Z_FAR + 0.4, |f| f.y);
            let hw = self.cam.half_width_at(z, self.aspect);
            let mid = from.map_or(self.cam.x + 0.3 * hw * self.rng.signed(), |f| f.x);
            for j in 0..6 { // the puff up there
                let x = mid + 0.35 * (j as f32 - 2.5) + 0.1 * self.rng.signed();
                self.snowballs.splat([x, self.ground.height(x, z) + 0.1 + 0.2 * self.rng.unit(), z - 0.05]);
            }
            for k in 0..SLIDE_BALLS {
                let when = now + CASCADE * (k as f32 + 0.5 * self.rng.unit()) / SLIDE_BALLS as f32;
                let (at, vel) = match from {
                    // from the peak: all from the one spot, each pushed so it comes to rest out on the stage (the drag
                    // takes about its speed over 1.2 off its run: a push of 1.2 times the way there gets it there)
                    Some(f) => {
                        let near_hw = self.cam.half_width_at(5.0, self.aspect);
                        let to = Vec2::new(self.cam.x + SPREAD * near_hw * self.rng.signed(), FROM_PEAK_TO.0 + (FROM_PEAK_TO.1 - FROM_PEAK_TO.0) * self.rng.unit());
                        let at = Vec2::new(f.x + 0.6 * self.rng.signed(), f.y + 0.2 * self.rng.signed());
                        (at, to.sub(at).scale(1.25)) // (a touch over: the far slope has its dips to cross; one caught short piles up there)
                    }
                    None => (Vec2::new(self.cam.x + SPREAD * hw * self.rng.signed(), z + 0.3 * self.rng.signed()),
                             Vec2::new(0.6 * self.rng.signed(), -(DOWNHILL.0 + (DOWNHILL.1 - DOWNHILL.0) * self.rng.unit()))),
                };
                self.slides.pending.push((when, at, vel, BALL_R.0 + (BALL_R.1 - BALL_R.0) * self.rng.unit()));
            }
            self.tally.avalanches += 1;
        }
        let mut k = 0;
        while k < self.slides.pending.len() {
            let (when, at, vel, r) = self.slides.pending[k];
            if now < when { k += 1; continue; }
            self.slides.pending.remove(k);
            self.roll_leftover(at, vel, r, PILE_OF);
            self.tally.slide_balls += 1;
        }
    }
}
