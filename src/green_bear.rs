// green_bear — the polar bear's ways on the green (user, sessions 2 and 3).
// A child of the green.
//
// There's usually a bear about, doing something low-key: wandering, sitting
// and looking around, scratching its back on a decorated pine (baubles
// shake loose; now and then the pine goes over), or rolling out snow-bears
// in its own sitting-from-behind image ("making snow friends"). It comes
// in from a wing, or down from the ridges nose first, or now and then it's
// simply *there*, sitting back to us as the pan brings it on, passing for
// one of its own snow-bears but for a twitch of its nose, until food (or an
// elf wandering too close) gets it up. It goes after food boxes (bears know
// food from clothing, never which: a fruitcake gets a snub); the elves,
// out of self-preservation, leave wrapped honey and fish under the trees.
// Four snacks in ten minutes and it's calm; fewer, and it may pick an elf
// (never a `safe` one): it rears up between us and the elf, back to us,
// paws going up and down, and the elf is gone; a red skirt spreads on the
// snow. A maul fills it for ten minutes. A deer that runs into a bear loses
// its rack and is mauled the same way, fed bear or not. Very rarely a snow-
// bear it built comes alive: two bears, nose kisses and paper hearts; but
// bears are solitary, and before eight minutes are up one of them leaves.
// It keeps clear of a barrel's warmth. Penguins near it drop everything and
// flee; elves near a hungry (uncloaked) bear back off, frightened.

use super::*;
#[path = "green_den.rs"]
mod green_den;
use green_den::DenLife;
use crate::bear::{draw_snowbear, draw_snowball, Bear, Stance, AMBLE};
use crate::giftbox::{Inside, Sort};
use crate::wear::Place;
use std::f32::consts::PI;

/// The three bears' own den: up to three at once, each entry this much sooner than onto the green.
const BEAR_YARD_ROOM: usize = 3;
const BEAR_YARD_PACE: f32 = 0.3;
const ENTRY_GAP: (f32, f32) = (20.0, 70.0);     // seconds with no bear before the next comes
const FIRST_ENTRY: f32 = 60.0;
const ENTRY_CLOAKED: f32 = 0.22;                // already sitting there as the pan brings it on...
const ENTRY_DOWN: f32 = 0.35;                   // ...or down from the ridges (else in from a wing)
const STAY: (f32, f32) = (240.0, 480.0);        // on the green this long before it wanders off
const FAR_Z: (f32, f32) = (15.5, 18.5);
const HUNT_SPEED: f32 = 1.15;
const SNACK_WINDOW: f32 = 600.0;                // user: "bears need four snacks every ten minutes
const SNACKS_TO_CALM: usize = 4;                //  to not select targets for mauling"
const FULL_AFTER_MAUL: f32 = 600.0;
const HUNT_GAP: f32 = 780.0;                    // mean seconds (exponential) before a bear will go for an elf, counted from its arrival or its last fill
const SMELL: f32 = 9.0;
const SIT_FOR: (f32, f32) = (5.0, 12.0);
const EAT_FOR: f32 = 5.0;
pub(super) const MAUL_FOR: f32 = 5.0;
const SKIRT_GROWS: f32 = 7.0;
const SKIRT_R: f32 = 0.55;
pub(super) const SKIRT_SLICES: usize = 8;     // drawn in this many depth strips (as the land is)
const SCRATCH_FOR: f32 = 6.0;
const TOPPLE: f32 = 0.06;
const ROCK: f32 = 0.087;                        // user: a scratched pine sways "maybe 5 degrees" about its trunk's foot
const BARREL_CLEAR: f32 = 2.4;
const PENGUIN_DROP: f32 = 3.0;
const ELF_SCARE: f32 = 2.8;
const AMBUSH: f32 = 1.4;                        // a cloaked bear, hungry, takes an elf that comes this near
const BUILD_FOR: f32 = 14.0;
const SNOWBEARS_MAX: usize = 4;
const DEN_SNOWBEARS: usize = 2;                 // at home: a couple of snow friends, not a crowd...
const DEN_SNOW_CLEAR: f32 = 3.0;                // ...and none in front of the den
const ALIVE: f32 = 0.025;                       // a finished snow-bear comes alive this often (very rarely)
const TOGETHER_MAX: f32 = 480.0;                // user: two bears "shouldn't last more than eight minutes"
const SMOOCH_FOR: (f32, f32) = (20.0, 35.0);
const ROLL_FOR: f32 = 6.0;
const HEAD_DROP: f32 = 2.5;     // a head dropped mid-show melts away this soon
const CLAIM_AGE: f32 = 0.2;     // a claimed head ages at this share of the usual rate (an actor that never arrives can't keep it)
const ROSTER_MAX: usize = 3;                    // the bears we know (user: bears "outlive almost all other actors")
const LIFE: (f32, f32) = (2700.0, 4500.0);      // a bear's lifespan: about an hour, then its last exit is for good
const RETIRE_AGE: f32 = 2400.0;                 // sent off by a newer bear past this age: it doesn't come back
const PADS: [(f32, [f32; 3]); 3] = [(0.6, crate::bear::PAD), (0.2, crate::bear::PAD_PINK), (0.2, crate::bear::PAD_BLUE)];
const PICKUP: f32 = 0.45;                       // it puts on a garment lying this near as it walks (if it has the spot free)
const SCARF_STAYS: f32 = 0.4;                   // scratching, its scarf stays behind in the pine as garland this often...
const HAT_STAYS: f32 = 0.4;                     // ...and its hat on top as a topper (if there's no star)
const POP_BACK: f32 = 0.4;                      // a flattened pine pops back up (within POP_WAIT) this often...
const POP_WAIT: (f32, f32) = (3.0, 15.0);       // ...else it waits for elves to haul it to a fire
const HAUL_RATE: f32 = 0.05;                    // per second: a free elf near a flattened pine takes it to a fire
const HAUL_NEAR: f32 = 7.0;                     // the elf, the pine and the fire all within this
const BURN_H: f32 = 1.2;                        // folded down to this height to go in
const BURN_FOR: f32 = 50.0;                     // seconds for a pine to sink into the flames
const STALL: f32 = 4.0;                        // the watchdog: seconds headed somewhere without budging
const RUG_RATE: f32 = 0.04;                     // per second: a free elf near a settled skirt drags it under a pine
const RUG_NEAR: f32 = 6.0;
pub(super) const SCATTER_AFTER: f32 = 5.0; // a headless snow-bear can be scattered by a passer this long after its head came off
const BASE_BALLS: u8 = 3;         // a scattered snow-bear's base ball leaves this many snowballs where it stops...
const BODY_BALLS: u8 = 2;         // ...its smaller body ball this many (both in one pit: a full five)
const LEFTOVER_ROLL: f32 = 9.0;   // a leftover rolls this long (long enough to settle into a dip)
const ROLL_G: f32 = 3.0;          // the slope's pull on a leftover: it rolls downhill into the snow's dips and pits
const PILE_MERGE: f32 = 0.75;     // left this near a pile, its snowballs join it
const LEFTOVER_PILE_IDS: u64 = 2_000_000_000; // piles left by scattered snow-bears (clear of land cells and gift piles)
const YORICK_CHANCE: f32 = 0.45;                // a knocked-off snow-bear head is played Yorick with this often (an elf free and near)
const YORICK_NEAR: f32 = 6.0;
const AUDIENCE_NEAR: f32 = 5.0;                 // free elves this near stop to watch...
const BEAR_AUDIENCE_NEAR: f32 = 8.0;            // ...and a bear (not busy) this near sits and weeps
pub(super) const SOLILOQUY: f32 = 15.0;         // seconds of unheard speech
pub(super) const APPLAUSE: f32 = 3.0;
const HELD_R: f32 = 0.11;                       // a held head's drawn radius
pub(super) const BOW: f32 = 2.5;                // the head melts in its hand as it bows
const PYGMALION: f32 = 0.1;                     // user: a penguin knocking a head off wakes it, 10%                      // knocked-off snowballs roll this long and melt away

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Prey { Elf(u64), Deer(u64), Penguin(u64) }

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum UPlan {
    FarSit { until: f32, then_down: bool },
    Down { to: Vec2 },
    Enter { to: Vec2 },
    Cloak { until: f32 },
    Wander { to: Vec2 },
    Sit { until: f32 },
    Food { gift: u64, since: Option<f32> },
    Hunt { elf: u64, since: f32 },
    Maul { prey: Prey, since: f32 },
    Scratch { tree: u64, since: Option<f32> },
    Build { snow: u64, since: Option<f32> },
    Smooch { with: u64, until: f32 },
    Watch { actor: u64 },             // poor Yorick: sitting, facing the actor, weeping; clapping at the end
    Leave { to: Vec2 },
    Up { to: Vec2 },
    // the den's (green_den.rs): out of the mouth; back in to sleep; after prey; watching a hunt; the one that got away;
    // tidying a skirt under a pine
    Emerge { since: f32 },
    Den,
    Stalk { prey: Prey, since: f32 },
    Charge { prey: Prey, since: f32 },
    Gaze { prey: Prey, until: f32 },
    Weep { until: f32 },
    Drag { skirt: u64, tree: Option<u64>, grip: bool },
}

pub(super) struct Ursa {
    pub(super) body: Bear,
    kin: u64,
    pub(super) plan: UPlan,
    snacks: Vec<f32>,
    full_until: f32,
    next_hunt: f32,         // it won't go for an elf before this, hungry or not
    leave_at: f32,
    snubbed: Vec<u64>,
    scared: Vec<u64>,
    gone: bool,
    anchor: Vec2,           // the watchdog (as the elves')
    avoid: Vec<u64>,        // boxes, pines and snow-bears it couldn't get to this visit
    still_for: f32,
}

/// Where something was eaten: a red skirt spreading on the snow (`covered`: a pine's been stood on it).
pub(super) struct Skirt { pub(super) id: u64, pub(super) at: Vec2, pub(super) base: f32, pub(super) born: f32, seed: u32, pub(super) covered: Option<u64> } // covered: the pine it's been laid under (a tree skirt)

/// A snow-bear: the bear's snow friend (built 0..1; its head can be knocked off).
pub(super) struct SnowBear { pub(super) id: u64, pub(super) at: Vec2, base: f32, h: f32, pub(super) built: f32, pub(super) head_on: bool, alive_at: Option<f32>, headless_at: Option<f32> }

/// A knocked-off snowball rolling away.
pub(super) struct Roller {
    pub(super) id: u64,
    pub(super) at: Vec2,
    vel: Vec2,
    r: f32,
    pub(super) age: f32,
    pub(super) head: bool,              // the head (not an ear or the tail)
    wanted: bool,            // an elf will play Yorick with it, if one's free and near
    pub(super) held: Option<(u64, f32)>, // in an actor's hand: (who, at what height)
    melt: f32,               // 0..1: melting away (in the actor's hand, during the bow)
    r0: f32,                 // its size when it set off
    pub(super) leftover: bool, // a scattered snow-bear's body ball: packs down as it rolls, and ends in a pile
    balls: u8,               // ...of this many snowballs (0: not a leftover)
    apart: bool,             // an avalanche's: its pile its own, nudged clear of any other (a dozen balls, a dozen piles)
}

/// A rolling leftover's size at the end: about the pile it becomes (a row of three across ~0.4, two ~0.27).
fn pile_r(balls: u8) -> f32 { crate::snowball::BALL_R * (1.0 + 0.55 * balls as f32) }

/// A bear we know: it comes and goes, keeping what it wears, till its hour's up.
#[allow(dead_code)] // woken: read by the tests and the roster printout (a story field for later gags)
pub(super) struct Kin { pub(super) id: u64, born: f32, dies: f32, pads: [f32; 3], h: f32, pub(super) worn: crate::wear::Worn, pub(super) woken: bool, out: bool }

pub(super) struct Bears {
    pub(super) all: Vec<Ursa>,
    pub(super) roster: Vec<Kin>,
    popping: Vec<(u64, f32)>,  // flattened pines due to pop back up (id, when)
    pub(super) next_entry: f32,
    pub(super) skirts: Vec<Skirt>,
    pub(super) snowbears: Vec<SnowBear>,
    pub(super) rollers: Vec<Roller>,
    together_since: Option<f32>,
    next_id: u64,
    den: DenLife,               // their own yard's den, its hunts and its tears
}

impl Bears {
    pub(super) fn new() -> Bears { Bears { all: Vec::new(), roster: Vec::new(), popping: Vec::new(), next_entry: FIRST_ENTRY, skirts: Vec::new(), snowbears: Vec::new(), rollers: Vec::new(), together_since: None, next_id: 1, den: DenLife::new() } }
    #[cfg(test)]
    pub(super) fn den_x(&self) -> f32 { self.den.at.map_or(0.0, |a| a.x) }
    /// A bear down on the green (not far off, not leaving).
    pub(super) fn on_green(u: &Ursa) -> bool { !u.body.far && !matches!(u.plan, UPlan::Leave { .. } | UPlan::Up { .. } | UPlan::Den | UPlan::Emerge { .. }) }
}

impl Green {
    fn far_spot(&mut self) -> Vec2 {
        let z = FAR_Z.0 + (FAR_Z.1 - FAR_Z.0) * self.rng.unit();
        Vec2::new(self.cam.x + 0.7 * self.cam.half_width_at(z, self.aspect) * self.rng.signed(), z)
    }
    fn stage_spot(&mut self) -> Vec2 {
        let mut p = Vec2::new(self.cam.x, Z_FAR - 0.8);
        for _ in 0..8 {
            let z = Z_NEAR + 0.8 + (Z_FAR - Z_NEAR - 1.6) * self.rng.unit();
            p = Vec2::new(self.cam.x + 0.65 * self.cam.half_width_at(z, self.aspect) * self.rng.signed(), z);
            if !self.near_barrel(p) { break; }
        }
        self.warm_clear(p)
    }
    /// Where a bear headed for `to` can actually get: pushed out to the edge of any fire's warmth.
    fn warm_clear(&self, to: Vec2) -> Vec2 {
        self.barrels.all.iter().fold(to, |t, br| {
            let c = Vec2::new(br.x, br.z);
            let d = t.sub(c);
            if d.len() < BARREL_CLEAR { c.add(if d.len() > 1e-3 { d.norm() } else { Vec2::new(1.0, 0.0) }.scale(BARREL_CLEAR)) } else { t }
        })
    }
    pub(super) fn near_barrel(&self, p: Vec2) -> bool { self.barrels.all.iter().any(|b| Vec2::new(b.x, b.z).sub(p).len() < BARREL_CLEAR) }
    fn hungry(&self, u: &Ursa) -> bool { self.now > u.full_until && self.now > u.next_hunt && u.snacks.iter().filter(|t| self.now - **t < SNACK_WINDOW).count() < SNACKS_TO_CALM }

    // roadmap: a new kin for the roster: an hour or so to live, pads mostly
    // black (pink or light blue now and then; a woken snow-bear's always
    // black), its own size. A full roster loses its oldest bear not out.
    fn new_kin(&mut self, woken: bool) -> u64 {
        if self.bears.roster.len() >= ROSTER_MAX {
            if let Some(k) = self.bears.roster.iter().enumerate().filter(|(_, k)| !k.out).min_by(|a, b| a.1.born.total_cmp(&b.1.born)).map(|(k, _)| k) { self.bears.roster.remove(k); }
        }
        let id = self.bears.next_id;
        self.bears.next_id += 1;
        let mut r = self.rng.unit();
        let pads = if woken { crate::bear::PAD } else { PADS.iter().find(|(w, _)| { r -= w; r < 0.0 }).map_or(crate::bear::PAD, |p| p.1) };
        let dies = self.now + LIFE.0 + (LIFE.1 - LIFE.0) * self.rng.unit();
        let h = 1.0 + 0.12 * self.rng.unit();
        self.bears.roster.push(Kin { id, born: self.now, dies, pads, h, worn: crate::wear::Worn::body(crate::wear::plans::BEAR), woken, out: false });
        self.tally.bears_born += 1;
        id
    }

    /// A bear from the roster that isn't out (or a new one, if none is free).
    fn pick_kin(&mut self) -> u64 {
        let free: Vec<u64> = self.bears.roster.iter().filter(|k| !k.out && k.dies > self.now).map(|k| k.id).collect();
        if free.is_empty() { self.new_kin(false) } else { free[self.rng.below(free.len() as u32) as usize] }
    }

    fn new_bear(&mut self, at: Vec2, plan: UPlan) -> Ursa { let kin = self.pick_kin(); self.bear_of(kin, at, plan) }
    fn woken_bear(&mut self, at: Vec2, plan: UPlan) -> Ursa {
        let kin = self.new_kin(true);
        let mut u = self.bear_of(kin, at, plan);
        u.body.snow = 1.0;
        u
    }

    fn bear_of(&mut self, kin: u64, at: Vec2, plan: UPlan) -> Ursa {
        let mut body = Bear::new(kin, at, &mut self.rng);
        if let Some(k) = self.bears.roster.iter_mut().find(|k| k.id == kin) {
            k.out = true;
            body.h = k.h;
            body.pads = k.pads;
            body.worn = std::mem::take(&mut k.worn);
        }
        body.lift = self.ground.height(at.x, at.y);
        let leave_at = self.now + STAY.0 + (STAY.1 - STAY.0) * self.rng.unit();
        let next_hunt = self.now - HUNT_GAP * (1.0 - self.rng.unit()).max(1e-4).ln();
        Ursa { body, kin, plan, snacks: Vec::new(), full_until: 0.0, next_hunt, leave_at, snubbed: Vec::new(), scared: Vec::new(), gone: false, anchor: at, still_for: 0.0, avoid: Vec::new() }
    }

    /// A bear's gone off: back on the roster with what it wears, unless its hour is up.
    fn bear_home(&mut self, u: &mut Ursa) {
        let now = self.now;
        if let Some(k) = self.bears.roster.iter().position(|k| k.id == u.kin) {
            if now > self.bears.roster[k].dies { self.bears.roster.remove(k); self.tally.bears_retired += 1; }
            else { let k = &mut self.bears.roster[k]; k.out = false; k.worn = std::mem::take(&mut u.body.worn); }
        }
    }

    // roadmap: a bear arrives: cloaked (sitting back to us just past the
    // edge the pan is heading for, so the pan brings it on), or far up the
    // ridges (it sits a while, then comes down), or in from a wing.
    fn bear_enters(&mut self) {
        let r = self.rng.unit();
        let u = if r < ENTRY_CLOAKED {
            let z = Z_NEAR + 1.0 + (Z_FAR - Z_NEAR - 2.0) * self.rng.unit();
            let side = self.pan.heading();
            let at = Vec2::new(self.cam.x + side * (self.cam.half_width_at(z, self.aspect) + 0.8), z);
            let mut u = self.new_bear(at, UPlan::Cloak { until: self.now + 200.0 });
            u.body.stance = Stance::Sitting;
            u.body.yaw = PI;
            u.body.snap_pose();
            self.tally.cloaked_entries += 1;
            u
        } else if r < ENTRY_CLOAKED + ENTRY_DOWN {
            let at = self.far_spot();
            let until = self.now + 15.0 + 25.0 * self.rng.unit();
            let mut u = self.new_bear(at, UPlan::FarSit { until, then_down: true });
            u.body.far = true;
            u
        } else {
            let z = Z_NEAR + 1.0 + (Z_FAR - Z_NEAR - 2.0) * self.rng.unit();
            let side = if self.rng.unit() < 0.5 { -1.0 } else { 1.0 };
            let at = Vec2::new(self.cam.x + side * (self.cam.half_width_at(z, self.aspect) + 1.0), z);
            let to = self.stage_spot();
            self.new_bear(at, UPlan::Enter { to })
        };
        self.bears.all.push(u);
        self.tally.bear_visits += 1;
    }

    // roadmap: the bears each step: a new one if the green's been bearless a
    // while; each bear's plan and move; two together no longer than
    // TOGETHER_MAX; snow-bears coming alive; knocked-off snowballs rolling;
    // gone bears removed; skirts and snow-bears leaving with the pan.
    pub(super) fn tend_bear(&mut self, dt: f32) {
        let now = self.now;
        self.tend_popping();
        self.tend_haul(dt);
        self.tend_rugs(dt);
        self.tend_yorick();
        // by yard (YARDS_PLAN.md): one at a time onto the green, as ever; up to three in their own den, sooner;
        // none elsewhere
        use crate::scene::Yard;
        let (room, pace) = match self.yard { Yard::Elves => (1, 1.0), Yard::Bears => (BEAR_YARD_ROOM, BEAR_YARD_PACE * self.den_room_pace()), _ => (0, 1.0) };
        self.tend_den();
        if self.bears.all.len() < room {
            self.bears.next_entry -= dt;
            if self.bears.next_entry <= 0.0 {
                if self.den_yard() { self.bear_emerges(); } else { self.bear_enters(); } // at home they come out of the den
                self.bears.next_entry = pace * (ENTRY_GAP.0 + (ENTRY_GAP.1 - ENTRY_GAP.0) * self.rng.unit());
            }
        }
        let mut list = std::mem::take(&mut self.bears.all);
        let others: Vec<(u64, Vec2)> = list.iter().map(|u| (u.body.id, u.body.at)).collect();
        for u in list.iter_mut() { self.tend_one_bear(u, &others, dt); }
        for u in list.iter_mut().filter(|u| u.gone) { self.bear_home(u); }
        list.retain(|u| !u.gone);
        // a snow-bear comes alive
        let mut born: Vec<Ursa> = Vec::new();
        let mut k = 0;
        while k < self.bears.snowbears.len() {
            if self.bears.snowbears[k].alive_at.is_some_and(|t| now > t) && list.len() + born.len() < 2 && self.bears.snowbears[k].head_on && !self.near_barrel(self.bears.snowbears[k].at) {
                let sb = self.bears.snowbears.remove(k);
                let mut nu = self.woken_bear(sb.at, UPlan::Sit { until: now + 2.0 });
                nu.body.stance = Stance::Sitting;
                nu.body.yaw = PI;
                nu.body.snap_pose();
                nu.full_until = now + FULL_AFTER_MAUL; // a fresh bear isn't hungry yet
                self.tally.bears_alive += 1;
                born.push(nu);
            } else { k += 1; }
        }
        if !born.is_empty() {
            let new_id = born[0].body.id;
            if let Some(first) = list.first_mut() {
                let until = now + SMOOCH_FOR.0 + (SMOOCH_FOR.1 - SMOOCH_FOR.0) * self.rng.unit();
                let old_id = first.body.id;
                first.plan = UPlan::Smooch { with: new_id, until };
                born[0].plan = UPlan::Smooch { with: old_id, until };
                self.tally.smooches += 1;
            }
            if self.bears.together_since.is_none() { self.bears.together_since = Some(now); }
            list.append(&mut born);
        }
        // bears are solitary: two together no longer than TOGETHER_MAX
        let together = !self.den_yard() && list.iter().filter(|u| Bears::on_green(u)).count() >= 2; // at home in their den they're family
        if !together { self.bears.together_since = None; }
        else if self.bears.together_since.is_none() { self.bears.together_since = Some(now); }
        if let Some(t0) = self.bears.together_since {
            if now - t0 > TOGETHER_MAX {
                // the older one goes (and past RETIRE_AGE, for good: the newcomer inherits the green)
                let born = |g: &Green, u: &Ursa| g.bears.roster.iter().find(|k| k.id == u.kin).map_or(0.0, |k| k.born);
                let pick = list.iter().enumerate().filter(|(_, u)| Bears::on_green(u) && !matches!(u.plan, UPlan::Maul { .. }))
                    .min_by(|a, b| born(self, a.1).total_cmp(&born(self, b.1))).map(|(k, _)| k);
                if let Some(k) = pick {
                    list[k].leave_at = now;
                    let kin = list[k].kin;
                    if let Some(kk) = self.bears.roster.iter_mut().find(|kk| kk.id == kin) { if now - kk.born > RETIRE_AGE { kk.dies = now; } }
                }
            }
        }
        self.bears.all = list;
        // knocked-off snowballs roll away and melt
        // (a head in an actor's hand doesn't roll or melt till the bow; one claimed and on its way doesn't melt)
        let claimed: Vec<u64> = self.elves.iter().filter_map(|e| match e.plan { Plan::Yorick { head, .. } => Some(head), _ => None }).collect();
        // roadmap: a head whose actor's show was cut short (a deer through the
        // performer, a bear's call: user, session 3, a head left "never to
        // melt") drops where it was held and melts within HEAD_DROP; a head
        // claimed but never reached still ages, slowly (CLAIM_AGE), so an actor
        // who can't get to it doesn't keep it for ever.
        let mut dropped = 0;
        for r in &mut self.bears.rollers {
            let Some((holder, _)) = r.held else { continue };
            let still_on = self.elves.iter().any(|e| e.id == holder && matches!(e.plan, Plan::Yorick { head, since: Some(_), .. } if head == r.id));
            if !still_on {
                r.held = None;
                r.wanted = false;
                r.vel = Vec2::new(0.0, 0.0);
                r.age = r.age.max(ROLL_FOR - HEAD_DROP);
                dropped += 1;
            }
        }
        self.tally.heads_dropped += dropped;
        for r in &mut self.bears.rollers {
            if r.held.is_some() { continue; }
            r.age += if claimed.contains(&r.id) { CLAIM_AGE * dt } else { dt };
            // roadmap: a leftover (user, session 3: a scattered snow-bear should
            // end "about the size of a snowball pile", not a single snowball)
            // packs down as it rolls to the size of the pile it'll leave (most of
            // the way in a third of LEFTOVER_ROLL), and the slope pulls it
            // downhill (ROLL_G times the ground's gradient, by central
            // differences) so it settles into a dip; two in one pit make one pile.
            if r.leftover {
                let e = 0.1;
                let ground = &self.ground;
                let grad = Vec2::new(ground.height(r.at.x + e, r.at.y) - ground.height(r.at.x - e, r.at.y), ground.height(r.at.x, r.at.y + e) - ground.height(r.at.x, r.at.y - e)).scale(0.5 / e);
                r.vel = r.vel.sub(grad.scale(ROLL_G * dt));
                let end = pile_r(r.balls);
                r.r = end + (r.r0 - end) * (-r.age * 3.5 / LEFTOVER_ROLL).exp();
            }
            r.at = r.at.add(r.vel.scale(dt));
            r.vel = r.vel.scale((-1.2 * dt).exp());
        }
        self.scatter_headless();
        // a leftover come to rest: snowballs in a pile there (one close by takes them instead)
        let done: Vec<(Vec2, u8, bool)> = self.bears.rollers.iter().filter(|r| r.leftover && r.age >= LEFTOVER_ROLL).map(|r| (r.at, r.balls, r.apart)).collect();
        for (at, n, apart) in done { if apart { self.leave_pile_apart(at, n); } else { self.leave_snowballs(at, n); } }
        self.bears.rollers.retain(|r| r.age < if r.leftover { LEFTOVER_ROLL } else { ROLL_FOR } && r.melt < 1.0);
        let (cam, aspect) = (self.cam, self.aspect);
        self.bears.skirts.retain(|s| (s.at.x - cam.x).abs() < cam.half_width_at(s.at.y, aspect) + 1.5);
        self.bears.snowbears.retain(|s| (s.at.x - cam.x).abs() < cam.half_width_at(s.at.y, aspect) + 1.5);
    }

    // roadmap: one bear's step: its plan sets where it's headed, how fast, its
    // stance and the little motions (look, sniff, maul, wiggle, reach); it
    // moves (facing its way, pushed clear of barrels) and its plan advances.
    fn tend_one_bear(&mut self, u: &mut Ursa, others: &[(u64, Vec2)], dt: f32) {
        let now = self.now;
        let at = u.body.at;
        let hungry = self.hungry(u);
        let mut target: Option<(Vec2, f32)> = None;
        let mut stance = Stance::Fours;
        let (mut look, mut sniff, mut maul, mut wiggle, mut reach) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
        let mut face: Option<f32> = None;
        match u.plan {
            UPlan::FarSit { until, then_down } => {
                stance = Stance::Sitting;
                look = (u.body.clock * 0.5).sin();
                if now > until {
                    if then_down { let to = self.stage_spot(); u.plan = UPlan::Down { to }; } else { u.gone = true; }
                }
            }
            UPlan::Down { to } => {
                let zig = 0.8 * (u.body.clock * 0.7).sin();
                target = Some((Vec2::new(to.x + zig, to.y), AMBLE));
                sniff = (0.5 + 0.5 * (u.body.clock * 2.0).sin()).powi(3);
                if at.y < FAR_Z.0 - 1.0 { u.body.far = false; }
                if self.warm_clear(to).sub(at).len() < 0.5 { u.body.far = false; u.plan = UPlan::Sit { until: now + 4.0 }; }
            }
            UPlan::Enter { to } | UPlan::Wander { to } => {
                target = Some((to, if matches!(u.plan, UPlan::Wander { .. }) { 0.7 * AMBLE } else { AMBLE }));
                if self.warm_clear(to).sub(at).len() < 0.3 { u.plan = UPlan::Sit { until: now + SIT_FOR.0 + (SIT_FOR.1 - SIT_FOR.0) * self.rng.unit() }; }
            }
            UPlan::Cloak { until } => {
                // still as a snow-bear, back to us; now and then its nose twitches past its head
                stance = Stance::Sitting;
                face = Some(PI);
                let beat = (u.body.clock / 5.5).floor();
                let tw = ((beat * 12.9898 + u.body.id as f32).sin() * 43758.5).fract().abs();
                let within = (u.body.clock / 5.5).fract() < 0.1;
                look = if within { 0.45 * if tw < 0.5 { -1.0 } else { 1.0 } } else { 0.0 };
                sniff = if within { 0.4 } else { 0.0 };
                let on_screen = (at.x - self.cam.x).abs() < self.cam.half_width_at(at.y, self.aspect);
                let elf_near = self.elves.iter().filter(|e| !(e.design.safe || self.friends) && !e.leaving() && !e.down() && e.hoist < 0.05 && e.p.at.sub(at).len() < AMBUSH).map(|e| e.id).next();
                let food = on_screen && self.gifts.all.iter().any(|b| b.inside.sort() == Sort::Food && !b.taken && b.held.is_none() && b.at.sub(at).len() < SMELL && !self.near_barrel(b.at));
                if let (Some(elf), true) = (elf_near, hungry) { u.plan = UPlan::Hunt { elf, since: now }; self.tally.ambushes += 1; }
                else if food || now > until { u.plan = UPlan::Sit { until: now + 1.0 }; }
            }
            UPlan::Sit { until } => {
                stance = Stance::Sitting;
                look = (u.body.clock * 0.6).sin() * (u.body.clock * 0.23).cos().signum();
                sniff = (0.5 + 0.5 * (u.body.clock * 1.3).sin()).powi(4);
                if now > until { u.plan = self.bear_choose(u, others); }
            }
            UPlan::Food { gift, since } => match self.gifts.all.iter().position(|b| b.id == gift) {
                None => u.plan = UPlan::Sit { until: now + 3.0 },
                Some(k) => {
                    let spot = Vec2::new(self.gifts.all[k].at.x, self.gifts.all[k].at.y - 0.45);
                    match since {
                        None => {
                            if self.gifts.all[k].taken || self.gifts.all[k].held.is_some() { u.plan = UPlan::Sit { until: now + 2.0 }; }
                            else {
                                target = Some((spot, AMBLE));
                                if spot.sub(at).len() < 0.12 {
                                    u.plan = UPlan::Food { gift, since: Some(now) };
                                    let b = &mut self.gifts.all[k];
                                    if b.opened.is_none() { b.opened = Some(now); }
                                    b.claimed = None;
                                }
                            }
                        }
                        Some(t0) => {
                            stance = Stance::Sitting;
                            sniff = 1.0;
                            face = Some(0.0);
                            if matches!(self.gifts.all[k].inside, Inside::Fruitcake) && now - t0 > 1.5 {
                                u.snubbed.push(gift);
                                self.tally.bear_snubs += 1;
                                u.plan = UPlan::Sit { until: now + 3.0 };
                            } else if now - t0 > EAT_FOR {
                                self.gifts.all[k].taken = true;
                                u.snacks.push(now);
                                self.tally.bear_fed += 1;
                                u.plan = UPlan::Sit { until: now + 4.0 };
                            }
                        }
                    }
                }
            },
            UPlan::Hunt { elf, since } => match self.elves.iter().position(|e| e.id == elf && !e.leaving() && !e.down() && !(e.design.safe || self.friends)) {
                Some(j) if now - since < 20.0 => {
                    let e_at = self.elves[j].p.at;
                    target = Some((e_at, HUNT_SPEED));
                    sniff = 0.6;
                    if e_at.sub(at).len() < 0.6 && !self.near_barrel(e_at) {
                        if let Plan::Meet { with, .. } | Plan::Chat { with, .. } = self.elves[j].plan { self.part(with); }
                        self.elves[j].plan = Plan::Eaten { since: now };
                        self.start_maul(u, Prey::Elf(elf), e_at);
                        target = None; // it stops dead and rears up
                        for o in self.elves.iter_mut().filter(|o| o.id != elf && o.p.at.sub(e_at).len() < 5.0) {
                            o.feeling = o.feeling.lerp(crate::feeling::looks::FRIGHTENED, 0.8);
                            o.flinch = o.flinch.max(0.6);
                        }
                    }
                }
                _ => u.plan = UPlan::Sit { until: now + 4.0 },
            },
            UPlan::Maul { since, .. } => {
                stance = Stance::Standing;
                maul = 1.0;
                face = Some(PI);
                if now - since > MAUL_FOR {
                    u.full_until = now + FULL_AFTER_MAUL;
                    // at home it tidies up: the skirt goes under a pine (green_den.rs)
                    let skirt = self.bears.skirts.iter().filter(|s| s.covered.is_none() && s.at.sub(at).len() < 1.5).max_by(|a, b| a.born.total_cmp(&b.born)).map(|s| s.id);
                    u.plan = match skirt { Some(skirt) if self.den_yard() => UPlan::Drag { skirt, tree: None, grip: false }, _ => UPlan::Sit { until: now + 5.0 } };
                }
            }
            UPlan::Scratch { tree, since } => match self.grove.pines.iter().position(|p| p.id == tree && p.up) {
                None => u.plan = UPlan::Sit { until: now + 3.0 },
                Some(pi) => {
                    let spot = Vec2::new(self.grove.pines[pi].x, self.grove.pines[pi].z - 0.32);
                    match since {
                        None => { target = Some((spot, AMBLE)); if spot.sub(at).len() < 0.12 { u.plan = UPlan::Scratch { tree, since: Some(now) }; } }
                        Some(t0) => {
                            stance = Stance::Standing;
                            wiggle = 1.0;
                            face = Some(0.0);
                            // the pine rocks with its back, a beat behind, up to ROCK about the foot of its trunk
                            self.grove.pines[pi].rock = ROCK * u.body.wiggle * (u.body.clock * 3.2 - 0.4).sin();
                            self.grove.pines[pi].rock_vel = 0.0; // held by its back: the spring takes over when it stops
                            if self.rng.unit() < 1.2 * dt && !self.grove.pines[pi].trimmed { // (perfect trim holds fast)
                                let filled: Vec<usize> = self.grove.pines[pi].deco.iter().enumerate().filter(|(_, d)| d.is_some()).map(|(s, _)| s).collect();
                                if !filled.is_empty() {
                                    let s = filled[self.rng.below(filled.len() as u32) as usize];
                                    let p = &mut self.grove.pines[pi];
                                    if let Some(b) = p.deco[s].take() { p.drop_from(s, b.color); self.tally.knocked += 1; }
                                }
                            }
                            if now - t0 > SCRATCH_FOR {
                                // what it leaves in the pine: its scarf as garland, its hat on top (user, session 3)
                                if u.body.worn.get(Place::Neck).is_some() && self.rng.unit() < SCARF_STAYS {
                                    if let Some(g) = u.body.worn.take(Place::Neck) {
                                        let (ly, tilt) = (0.3 + 0.3 * self.rng.unit(), 0.3 * self.rng.signed());
                                        self.grove.pines[pi].garlands.push(crate::pine::Garland { scarf: g, ly, tilt, wanted: false });
                                        self.tally.left_in_pines += 1;
                                    }
                                }
                                let bare_top = { let p = &self.grove.pines[pi]; p.star.is_none() && !p.odd_star && p.topper.is_none() };
                                if bare_top && u.body.worn.get(Place::Head).is_some() && self.rng.unit() < HAT_STAYS {
                                    self.grove.pines[pi].topper = u.body.worn.take(Place::Head);
                                    self.tally.left_in_pines += 1;
                                }
                                if self.rng.unit() < self.den_topple().unwrap_or(TOPPLE) { self.flatten_pine(pi, if at.x < self.grove.pines[pi].x { 1.0 } else { -1.0 }); }
                                self.tally.scratches += 1;
                                u.plan = UPlan::Sit { until: now + 3.0 };
                            }
                        }
                    }
                }
            },
            UPlan::Build { snow, since } => match self.bears.snowbears.iter().position(|s| s.id == snow) {
                None => u.plan = UPlan::Sit { until: now + 2.0 },
                Some(k) => {
                    let sb_at = self.bears.snowbears[k].at;
                    let side = if at.x < sb_at.x { -1.0 } else { 1.0 };
                    let spot = Vec2::new(sb_at.x + side * 0.75, sb_at.y - 0.05);
                    match since {
                        None => { target = Some((spot, AMBLE)); if spot.sub(at).len() < 0.12 { u.plan = UPlan::Build { snow, since: Some(now) }; } }
                        Some(_) => {
                            // rolling and patting it into shape, standing over it
                            stance = Stance::Standing;
                            face = Some(-side * PI / 2.0);
                            reach = 0.25 + 0.25 * (u.body.clock * 2.5).sin().abs();
                            let sb = &mut self.bears.snowbears[k];
                            sb.built = (sb.built + dt / BUILD_FOR).min(1.0);
                            if sb.built >= 1.0 {
                                if self.rng.unit() < ALIVE { sb.alive_at = Some(now + 10.0 + 20.0 * self.rng.unit()); }
                                self.tally.snowbears_built += 1;
                                u.plan = UPlan::Sit { until: now + 4.0 };
                            }
                        }
                    }
                }
            },
            UPlan::Smooch { with, until } => match others.iter().find(|o| o.0 == with) {
                None => u.plan = UPlan::Sit { until: now + 2.0 },
                Some(&(_, o_at)) => {
                    let side = if at.x < o_at.x { -1.0 } else { 1.0 };
                    let spot = Vec2::new((at.x + o_at.x) * 0.5 + side * 0.55, (at.y + o_at.y) * 0.5);
                    if spot.sub(at).len() > 0.15 && o_at.sub(at).len() > 1.15 { target = Some((spot, AMBLE)); }
                    else {
                        // nose to nose, sitting side-on, sniffing each other; hearts pop between them
                        stance = Stance::Sitting;
                        face = Some(-side * PI / 2.0);
                        sniff = (0.5 + 0.5 * (u.body.clock * 3.0).sin()).powi(2);
                        if u.body.id < with && self.rng.unit() < 0.8 * dt {
                            let mid = at.add(o_at).scale(0.5);
                            let base = self.ground.height(mid.x, mid.y);
                            self.pop_heart([mid.x, base + 1.45 * u.body.h, mid.y - 0.05]);
                        }
                    }
                    if now > until { let to = self.stage_spot(); u.plan = UPlan::Wander { to }; }
                }
            },
            UPlan::Watch { actor } => match (self.elves.iter().find(|e| e.id == actor).map(|e| e.p.at), self.yorick_t(actor)) {
                (Some(a_at), Some(t)) => {
                    stance = Stance::Sitting;
                    face = facing(at, a_at, How::Strut);
                    // sniffling through it; clapping at the end
                    sniff = (0.5 + 0.5 * (u.body.clock * 2.3).sin()).powi(6);
                    u.body.tears = (u.body.tears + dt).min(1.0);
                    let clap_on = t > SOLILOQUY && t < SOLILOQUY + APPLAUSE + 0.5;
                    u.body.clap += ((if clap_on { 1.0 } else { 0.0 }) - u.body.clap) * (1.0 - (-6.0 * dt).exp());
                }
                _ => { u.plan = UPlan::Sit { until: now + 1.5 }; } // the show's over: back to its day (hungry or not)
            },
            UPlan::Leave { to } => {
                // the way off is always just past the screen's edge on its side (the pan moves it), round any fire there
                let side = if to.x >= self.cam.x { 1.0 } else { -1.0 };
                let mut out = Vec2::new(self.cam.x + side * (self.cam.half_width_at(at.y, self.aspect) + 1.5), to.y);
                if self.near_barrel(out) { out.y = if out.y < 0.5 * (Z_NEAR + Z_FAR) { out.y + BARREL_CLEAR + 0.4 } else { out.y - BARREL_CLEAR - 0.4 }; }
                target = Some((out, AMBLE));
                if (at.x - self.cam.x).abs() > self.cam.half_width_at(at.y, self.aspect) + 0.8 { u.gone = true; }
            }
            UPlan::Emerge { .. } | UPlan::Den | UPlan::Stalk { .. } | UPlan::Charge { .. } | UPlan::Gaze { .. } | UPlan::Weep { .. } | UPlan::Drag { .. } => {
                let m = self.den_step(u);
                target = m.target;
                stance = m.stance;
                face = m.face;
                sniff = m.sniff;
                look = m.look;
            }
            UPlan::Up { to } => {
                target = Some((to, AMBLE));
                if at.y > FAR_Z.0 - 1.0 { u.body.far = true; }
                if to.sub(at).len() < 0.3 { u.body.far = true; u.plan = UPlan::FarSit { until: now + 20.0 + 30.0 * self.rng.unit(), then_down: false }; }
            }
        }
        // a fire lit beside it while it sat (or built, or waited): up and away from the warmth
        if matches!(u.plan, UPlan::Sit { .. } | UPlan::Cloak { .. } | UPlan::Build { .. } | UPlan::Smooch { .. } | UPlan::Scratch { .. }) && self.near_barrel(at) {
            let c = self.barrels.all.iter().map(|b| Vec2::new(b.x, b.z)).min_by(|a, b| a.sub(at).len().total_cmp(&b.sub(at).len())).unwrap_or(at);
            let away = if at.sub(c).len() > 1e-3 { at.sub(c).norm() } else { Vec2::new(1.0, 0.0) };
            let to = Vec2::new(c.x + away.x * (BARREL_CLEAR + 1.5), (c.y + away.y * (BARREL_CLEAR + 1.5)).clamp(Z_NEAR + 0.5, Z_FAR - 0.3));
            u.plan = UPlan::Wander { to };
            target = Some((to, AMBLE));
            stance = Stance::Fours;
        }
        if !matches!(u.plan, UPlan::Watch { .. } | UPlan::Weep { .. }) {
            u.body.tears = (u.body.tears - 0.25 * dt).max(0.0);
            u.body.clap *= (-6.0 * dt).exp();
        }
        // moving: toward its target, facing its way, never into a barrel's warmth
        let b = &mut u.body;
        b.stance = stance;
        b.look += (look - b.look) * (1.0 - (-3.0 * dt).exp());
        b.sniff += (sniff - b.sniff) * (1.0 - (-4.0 * dt).exp());
        b.maul += (maul - b.maul) * (1.0 - (-6.0 * dt).exp());
        b.wiggle += (wiggle - b.wiggle) * (1.0 - (-4.0 * dt).exp());
        b.reach += (reach - b.reach) * (1.0 - (-4.0 * dt).exp());
        if let Some(f) = face { let t = wrap(f - b.yaw); b.yaw = wrap(b.yaw + t.clamp(-3.0 * dt, 3.0 * dt)); }
        b.speed = 0.0;
        if let Some((to, pace)) = target {
            let to = self.warm_clear(to);
            let d = to.sub(b.at);
            if d.len() > 0.02 && b.stance == Stance::Fours && b.shown().stance == Stance::Fours {
                let step = (pace * dt).min(d.len());
                b.at = b.at.add(d.norm().scale(step));
                // round a fire, not past it: pushed back out to its warmth's edge (so it slides round)
                for br in &self.barrels.all {
                    let c = Vec2::new(br.x, br.z);
                    let off = b.at.sub(c);
                    if off.len() < BARREL_CLEAR && off.len() > 1e-3 { b.at = c.add(off.norm().scale(BARREL_CLEAR)); }
                }
                b.speed = pace;
                if let Some(f) = facing(b.at, to, How::Strut) { let t = wrap(f - b.yaw); b.yaw = wrap(b.yaw + t.clamp(-2.5 * dt, 2.5 * dt)); }
            }
        }
        // a fire come into view beside it (barrels pop in with new ground): eased out of the warmth whatever it's doing
        if !matches!(u.plan, UPlan::Maul { .. }) {
            for br in &self.barrels.all {
                let c = Vec2::new(br.x, br.z);
                let off = b.at.sub(c);
                if off.len() < BARREL_CLEAR && off.len() > 1e-3 { b.at = b.at.add(off.norm().scale((BARREL_CLEAR - off.len()).min(2.0 * AMBLE * dt))); }
            }
        }
        b.lift = self.ground.height(b.at.x, b.at.y);
        b.wind = self.wind;
        b.step(dt);
        let at = b.at;
        // the watchdog: headed somewhere but not budging for STALL seconds (a spot it can't
        // reach, held at a fire's warmth): it gives that up, sits a moment and thinks again
        // (any plan with somewhere to get to: a plan that arrives moves on to the next, so standing still with
        // a target, however near, is stuck: "arrived" at a fire's edge short of its spot most of all)
        match target {
            Some(_) if !b.far => {
                if at.sub(u.anchor).len() > 0.05 { u.anchor = at; u.still_for = 0.0; } else { u.still_for += dt; }
                if u.still_for > STALL {
                    u.still_for = 0.0;
                    // what it couldn't get to, it leaves be for the rest of this visit
                    match u.plan { UPlan::Food { gift, .. } => u.avoid.push(gift), UPlan::Scratch { tree, .. } => u.avoid.push(tree), UPlan::Build { snow, .. } => u.avoid.push(snow), _ => {} }
                    u.plan = UPlan::Sit { until: now + 1.0 + 2.0 * self.rng.unit() };
                    self.tally.bears_unstuck += 1;
                }
            }
            _ => { u.anchor = at; u.still_for = 0.0; }
        }
        let b = &mut u.body;
        // a garment in the snow as it walks by: on it goes, if it has the spot free (mittens and socks never come off)
        if !b.far && b.speed > 0.0 {
            if let Some(k) = self.loose.iter().position(|l| !l.flying && matches!(&l.what, What::Garment(g) if b.worn.wants(g.kind)) && Vec2::new(l.at[0], l.at[2]).sub(at).len() < PICKUP) {
                if let What::Garment(g) = self.loose.remove(k).what {
                    if let Err(g) = b.worn.put_on(g) { self.drop_garment(g, [at.x, b.lift + 0.2, at.y]); } else { self.tally.bear_dressed += 1; }
                }
            }
        }
        let b = &mut u.body;
        let cloaked = matches!(u.plan, UPlan::Cloak { .. });
        if !b.far && !cloaked {
            // penguins near it drop everything and flee
            for k in 0..self.penguins.len() {
                let p = &self.penguins[k];
                let pid = p.body.id;
                if p.body.at.sub(at).len() > PENGUIN_DROP || u.scared.contains(&pid) || matches!(p.plan, PPlan::Arrive { .. } | PPlan::Yoink { .. } | PPlan::Eaten { .. }) { continue; }
                u.scared.push(pid);
                let pat = p.body.at;
                let base = self.ground.height(pat.x, pat.y);
                let things = self.penguins[k].body.strip_all();
                let baubles = std::mem::take(&mut self.penguins[k].body.hoard);
                for g in things { let v = [0.6 * self.rng.signed(), 0.9, 0.4 * self.rng.signed()]; self.launch(What::Garment(g), [pat.x, base + 0.3, pat.y], v); }
                for _ in 0..baubles { let v = [0.6 * self.rng.signed(), 0.8, 0.4 * self.rng.signed()]; self.launch(What::Bauble([0.58, 0.14, 0.06]), [pat.x, base + 0.3, pat.y], v); }
                let away = if pat.sub(at).len() > 1e-3 { pat.sub(at).norm() } else { Vec2::new(1.0, 0.0) };
                let to = Vec2::new(pat.x + away.x * 5.0, (pat.y + away.y * 2.0).clamp(Z_NEAR + 0.3, Z_FAR));
                self.penguins[k].plan = PPlan::Flee { to };
                self.penguins[k].body.flap_now();
                self.tally.bear_spooked_penguins += 1;
            }
            // elves near a hungry bear back off, frightened
            if hungry && matches!(u.plan, UPlan::Down { .. } | UPlan::Sit { .. } | UPlan::Hunt { .. } | UPlan::Wander { .. } | UPlan::Enter { .. }) {
                let mark = match u.plan { UPlan::Hunt { elf, .. } => Some(elf), _ => None };
                for j in 0..self.elves.len() {
                    let e = &self.elves[j];
                    if Some(e.id) == mark || e.leaving() || e.down() || e.p.at.sub(at).len() > ELF_SCARE || u.scared.contains(&e.id) { continue; }
                    if !matches!(e.plan, Plan::Wander { .. } | Plan::Idle { .. } | Plan::Chat { .. } | Plan::Meet { .. }) { continue; }
                    let id = e.id;
                    u.scared.push(id);
                    let eat = e.p.at;
                    let away = if eat.sub(at).len() > 1e-3 { eat.sub(at).norm() } else { Vec2::new(1.0, 0.0) };
                    let to = Vec2::new(eat.x + away.x * 3.5, (eat.y + away.y * 1.5).clamp(Z_NEAR, Z_FAR));
                    if let Plan::Meet { with, .. } | Plan::Chat { with, .. } = self.elves[j].plan { self.part(with); }
                    let e = &mut self.elves[j];
                    e.feeling = e.feeling.lerp(crate::feeling::looks::FRIGHTENED, 0.7);
                    e.plan = Plan::Wander { to };
                }
            }
        }
        // its hour's up: this visit's its last
        if self.bears.roster.iter().any(|k| k.id == u.kin && now > k.dies) { u.leave_at = u.leave_at.min(now); }
        // the visit's over: off the way it likes (not mid-meal, mid-maul or mid-smooch)
        if Bears::on_green(u) && now > u.leave_at && matches!(u.plan, UPlan::Sit { .. } | UPlan::Wander { .. }) {
            u.plan = if self.den_yard() && self.bears.den.at.is_some() { UPlan::Den } // home to sleep
            else if self.rng.unit() < 0.5 {
                UPlan::Up { to: Vec2::new(at.x + 2.0 * self.rng.signed(), FAR_Z.0 + 1.0) }
            } else {
                let side = if at.x >= self.cam.x { 1.0 } else { -1.0 };
                UPlan::Leave { to: Vec2::new(self.cam.x + side * (self.cam.half_width_at(at.y, self.aspect) + 1.5), at.y) }
            };
        }
        // carried off by the pan with nothing on its mind: gone
        if Bears::on_green(u) && !cloaked && (at.x - self.cam.x).abs() > self.cam.half_width_at(at.y, self.aspect) + 3.0 { u.gone = true; }
    }

    /// The bear rears up between us and its prey (back to us), stops dead; a skirt starts to spread.
    fn start_maul(&mut self, u: &mut Ursa, prey: Prey, p_at: Vec2) {
        let now = self.now;
        u.body.at = Vec2::new(p_at.x, (p_at.y - 0.35).max(Z_NEAR - 0.3));
        u.body.yaw = PI;
        let id = self.bears.next_id;
        self.bears.next_id += 1;
        self.bears.skirts.push(Skirt { id, at: p_at, base: self.ground.height(p_at.x, p_at.y), born: now, seed: (self.rng.unit() * 1e6) as u32, covered: None });
        self.tally.mauls += 1;
        u.full_until = now + FULL_AFTER_MAUL;
        u.next_hunt = u.full_until - HUNT_GAP * (1.0 - self.rng.unit()).max(1e-4).ln();
        u.plan = UPlan::Maul { prey, since: now };
    }

    /// A deer has run into a bear: it loses its rack (everything flies) and the bear has it.
    pub(super) fn bear_takes_deer(&mut self, bear: usize, deer_id: u64, d_at: Vec2) {
        self.bears.all[bear].body.stance = Stance::Standing;
        self.bears.all[bear].body.snap_pose();
        let mut u = self.bears.all.remove(bear);
        self.start_maul(&mut u, Prey::Deer(deer_id), d_at);
        self.bears.all.insert(bear, u);
        self.tally.deer_eaten += 1;
    }

    // roadmap: what next, after a look round: food it can smell (unsnubbed,
    // clear of barrels); else, hungry (fewer than four snacks in ten minutes,
    // and no maul lately), now and then an elf (never a safe one); else
    // something low-key: build a snow-bear, scratch on a decorated pine, or
    // wander.
    fn bear_choose(&mut self, u: &mut Ursa, others: &[(u64, Vec2)]) -> UPlan {
        let now = self.now;
        let at = u.body.at;
        let food = self.gifts.all.iter()
            .filter(|b| b.inside.sort() == Sort::Food && !b.taken && b.held.is_none() && b.sat_in.is_none() && !u.snubbed.contains(&b.id) && !u.avoid.contains(&b.id))
            .filter(|b| b.at.sub(at).len() < SMELL && !self.near_barrel(b.at) && !self.near_barrel(Vec2::new(b.at.x, b.at.y - 0.45)))
            .min_by(|a, b| a.at.sub(at).len().total_cmp(&b.at.sub(at).len())).map(|b| b.id);
        if let Some(gift) = food { return UPlan::Food { gift, since: None }; }
        if self.den_yard() { if let Some(p) = self.den_choose(u, others) { return p; } }
        if self.hungry(u) && !self.den_yard() { // at home the den's hunts decide (green_den.rs)
            let elf = self.elves.iter().filter(|e| !(e.design.safe || self.friends) && !e.leaving() && !e.down() && e.hoist < 0.05 && e.p.fade > 0.99 && e.p.at.sub(at).len() < SMELL && !self.near_barrel(e.p.at))
                .min_by(|a, b| a.p.at.sub(at).len().total_cmp(&b.p.at.sub(at).len())).map(|e| e.id);
            if let Some(elf) = elf { return UPlan::Hunt { elf, since: now }; }
        }
        let r = self.rng.unit();
        let most = if self.den_yard() { DEN_SNOWBEARS } else { SNOWBEARS_MAX };
        if r < 0.35 && self.bears.snowbears.len() < most {
            // a spot for a snow friend: on stage, near it, clear of pines, barrels and other snow-bears
            for _ in 0..6 {
                let z = (at.y + 1.2 * self.rng.signed()).clamp(Z_NEAR + 0.6, Z_FAR - 0.6);
                let p = Vec2::new(at.x + 2.0 * self.rng.signed(), z);
                let clear = !self.near_barrel(p) && !self.near_barrel(Vec2::new(p.x - 0.75, p.y)) && !self.near_barrel(Vec2::new(p.x + 0.75, p.y)) && self.grove.pines.iter().all(|t| Vec2::new(t.x, t.z).sub(p).len() > 0.9)
                    && self.bears.snowbears.iter().all(|s| s.at.sub(p).len() > 1.2) && (p.x - self.cam.x).abs() < 0.8 * self.cam.half_width_at(z, self.aspect)
                    && self.bears.den.at.is_none_or(|d| d.sub(p).len() > DEN_SNOW_CLEAR); // the den's doorway kept clear
                if clear {
                    let id = self.bears.next_id;
                    self.bears.next_id += 1;
                    let h = 0.9 + 0.2 * self.rng.unit(); // about the sitting bear's own size, so a cloaked bear passes among them
                    self.bears.snowbears.push(SnowBear { id, at: p, base: self.ground.height(p.x, p.y), h, built: 0.0, head_on: true, alive_at: None, headless_at: None });
                    return UPlan::Build { snow: id, since: None };
                }
            }
        }
        if r < 0.5 {
            let pine = self.grove.pines.iter().filter(|p| p.up && !u.avoid.contains(&p.id) && p.deco.iter().any(|d| d.is_some()) && Vec2::new(p.x, p.z).sub(at).len() < SMELL && p.z > Z_NEAR + 0.5 && p.z < Z_FAR - 0.3 && !self.near_barrel(Vec2::new(p.x, p.z)) && !self.near_barrel(Vec2::new(p.x, p.z - 0.32)))
                .min_by(|a, b| Vec2::new(a.x, a.z).sub(at).len().total_cmp(&Vec2::new(b.x, b.z).sub(at).len())).map(|p| p.id);
            if let Some(tree) = pine { return UPlan::Scratch { tree, since: None }; }
        }
        if r < 0.85 { let to = self.stage_spot(); return UPlan::Wander { to }; }
        UPlan::Sit { until: now + SIT_FOR.0 + (SIT_FOR.1 - SIT_FOR.0) * self.rng.unit() }
    }

    // roadmap: a pine flattened (a bear's back scratch): a ski-hill yard sale
    // of everything on it. Baubles (and its star, as a bauble), garlands and a
    // topper hat fly off the way it fell; mistletoe, tinsel and an odd star
    // are lost in the snow. Then POP_BACK of the time it pops up again within
    // POP_WAIT; else it lies there for the elves to haul to a fire.
    pub(super) fn flatten_pine(&mut self, pi: usize, dir: f32) {
        let now = self.now;
        let (x, z, base, h, id) = { let p = &self.grove.pines[pi]; (p.x, p.z, p.base, p.h, p.id) };
        let mut flung: Vec<(What, f32)> = Vec::new();
        {
            let p = &mut self.grove.pines[pi];
            p.up = false;
            p.downed = true;
            for d in p.deco.iter_mut() { if let Some(b) = d.take() { flung.push((What::Bauble(b.color), 0.5)); } }
            if let Some(st) = p.star.take() { flung.push((What::Bauble(st.color), 0.9)); }
            for gl in p.garlands.drain(..) { flung.push((What::Garment(gl.scarf), 0.6)); }
            if let Some(g) = p.topper.take() { flung.push((What::Garment(g), 1.0)); }
            p.mistletoe = false;
            p.tinsel = false;
            p.odd_star = false;
        }
        for (w, up) in flung {
            let y = base + up * h * self.rng.unit().max(0.3);
            let v = [dir * (0.6 + 1.2 * self.rng.unit()), 0.8 + 1.0 * self.rng.unit(), 0.3 + 0.5 * self.rng.unit()];
            let x = x + 0.2 * self.rng.signed();
            self.launch(w, [x, y, z], v);
        }
        if self.den_yard() || self.rng.unit() < POP_BACK { let t = now + POP_WAIT.0 + (POP_WAIT.1 - POP_WAIT.0) * self.rng.unit(); self.bears.popping.push((id, t)); }
        self.tally.toppled += 1;
    }

    /// Flattened pines whose time has come pop back up.
    pub(super) fn tend_popping(&mut self) {
        let now = self.now;
        let due: Vec<u64> = self.bears.popping.iter().filter(|p| now > p.1).map(|p| p.0).collect();
        self.bears.popping.retain(|p| now <= p.1);
        for id in due {
            if self.elves.iter().any(|e| matches!(e.plan, Plan::Haul { tree, grip: true, .. } if tree == id)) { continue; }
            if let Some(p) = self.grove.pines.iter_mut().find(|p| p.id == id && p.burn.is_none()) { p.downed = false; self.tally.popped_back += 1; }
        }
    }
    pub(super) fn popping_soon(&self, id: u64) -> bool { self.bears.popping.iter().any(|p| p.0 == id) }

    // roadmap: a deer (or a belly-sliding penguin, `by`) through a snow-bear:
    // its head comes off; head, ears and tail roll away. A penguin's doing,
    // now and then (PYGMALION), wakes it instead: a live bear, whole, rears
    // up between us and the penguin and has it (user: "a slight chance of
    // pygmalion mauling").
    pub(super) fn knock_snowbear(&mut self, k: usize, dir: f32, by: Option<usize>) {
        if !self.bears.snowbears[k].head_on || self.bears.snowbears[k].built < 1.0 { return; }
        if let Some(j) = by {
            if self.bears.all.len() < 2 && !self.near_barrel(self.bears.snowbears[k].at) && self.rng.unit() < PYGMALION {
                let sb = self.bears.snowbears.remove(k);
                let (pid, p_at) = (self.penguins[j].body.id, self.penguins[j].body.at);
                let mut u = self.woken_bear(sb.at, UPlan::Sit { until: self.now });
                u.body.stance = Stance::Standing;
                u.body.yaw = PI;
                u.body.snap_pose();
                self.penguins[j].plan = PPlan::Eaten { since: self.now };
                self.penguins[j].body.speed = 0.0;
                self.start_maul(&mut u, Prey::Penguin(pid), p_at);
                self.bears.all.push(u);
                self.tally.pygmalions += 1;
                self.tally.penguins_eaten += 1;
                return;
            }
        }
        let now = self.now;
        let sb = &mut self.bears.snowbears[k];
        sb.head_on = false;
        sb.headless_at = Some(now);
        let (at, h) = (sb.at, sb.h);
        let parts = [(0.25 * h, Vec2::new(0.0, -0.1)), (0.07 * h, Vec2::new(-0.18, 0.0)), (0.07 * h, Vec2::new(0.18, 0.0)), (0.07 * h, Vec2::new(0.0, 0.2))];
        for (n, (r, off)) in parts.into_iter().enumerate() {
            let v = Vec2::new(dir * (0.8 + 0.8 * self.rng.unit()), 0.6 * self.rng.signed());
            let id = self.bears.next_id;
            self.bears.next_id += 1;
            let wanted = n == 0 && self.rng.unit() < YORICK_CHANCE;
            self.bears.rollers.push(Roller { id, at: at.add(off.scale(h)), vel: v, r, age: 0.0, head: n == 0, wanted, held: None, melt: 0.0, r0: r, leftover: false, balls: 0, apart: false });
        }
        self.tally.heads_knocked += 1;
    }

    // roadmap: a headless snow-bear doesn't stand about (user, session 3:
    // "beheaded snow bears linger a bit too long"). SCATTER_AFTER seconds
    // after its head came off, the first actor through it (elf, bear,
    // penguin, deer: within half its height of its middle) sets its two
    // body balls rolling like well-kicked baubles, away from the passer,
    // a little apart, at a good clip. As they roll they pack down to
    // snowballs (r0 to snowball::BALL_R); where each comes to rest it leaves
    // a small pile to throw from (leave_snowballs).
    fn scatter_headless(&mut self) {
        let now = self.now;
        let mut passers: Vec<Vec2> = self.elves.iter().map(|e| e.p.at).collect();
        passers.extend(self.bears.all.iter().filter(|u| !u.body.far).map(|u| u.body.at));
        passers.extend(self.penguins.iter().map(|p| p.body.at));
        passers.extend(self.deer.all.iter().map(|d| d.body.at));
        let mut k = 0;
        while k < self.bears.snowbears.len() {
            let s = &self.bears.snowbears[k];
            let ripe = !s.head_on && s.headless_at.is_some_and(|t| now - t >= SCATTER_AFTER);
            let by = if ripe { passers.iter().find(|p| p.sub(s.at).len() < 0.5 * s.h).copied() } else { None };
            let Some(by) = by else { k += 1; continue };
            let sb = self.bears.snowbears.remove(k);
            let away = sb.at.sub(by);
            let dir = if away.len() > 1e-3 { away.scale(1.0 / away.len()) } else { Vec2::new(if self.rng.unit() < 0.5 { -1.0 } else { 1.0 }, 0.0) };
            // the base ball (low, big) and the body ball (on top, smaller), a little either side of the kick
            for (r, lift, turn, balls) in [(0.5 * sb.h, 0.0, -0.35f32, BASE_BALLS), (0.4 * sb.h, 0.1, 0.35, BODY_BALLS)] {
                let a = turn + 0.25 * self.rng.signed();
                let (c, sn) = (a.cos(), a.sin());
                let v = Vec2::new(dir.x * c - dir.y * sn, dir.x * sn + dir.y * c).scale(1.8 + 0.9 * self.rng.unit());
                let id = self.bears.next_id;
                self.bears.next_id += 1;
                self.bears.rollers.push(Roller { id, at: sb.at.add(Vec2::new(0.0, lift)), vel: v, r, age: 0.0, head: false, wanted: false, held: None, melt: 0.0, r0: r, leftover: true, balls, apart: false });
            }
            self.tally.snowbears_scattered += 1;
        }
    }

    /// A few snowballs left at `at` (on the stage, so elves can fetch them): into a pile close by, or a new one.
    // (a scattered snow-bear's two make a full five when they meet in one pit: the cap of six allows it)
    fn leave_snowballs(&mut self, at: Vec2, n: u8) {
        let at = Green::on_stage(at);
        // (merged into a fading pile, it's fresh again: so the cap looks again either way)
        if let Some(p) = self.snowballs.piles.iter_mut().find(|p| p.fade() < 1.0 && Vec2::new(p.x, p.z).sub(at).len() < PILE_MERGE) {
            p.add(n);
        } else {
            let id = LEFTOVER_PILE_IDS + self.bears.next_id;
            self.bears.next_id += 1;
            self.snowballs.piles.push(crate::snowball::Pile::new(id, at.x, at.y, self.ground.height(at.x, at.y), n));
        }
        self.cap_piles();
    }

    // roadmap: an avalanche ball's pile, its own: where it stopped if no pile
    // is within PILE_MERGE, else the first clear spot on rings round it
    // (0.8, 1.6, 2.4 out, eight ways each, kept on the stage); none clear
    // anywhere, it joins the nearest after all.
    fn leave_pile_apart(&mut self, at: Vec2, n: u8) {
        let clear = |g: &Green, p: Vec2| !g.snowballs.piles.iter().any(|q| q.fade() < 1.0 && Vec2::new(q.x, q.z).sub(p).len() < PILE_MERGE);
        // (kept off the very front, but left up the slope where one stopped short: a pile jumping forward would show)
        let place = |p: Vec2| Vec2::new(p.x, p.y.max(Z_NEAR - 0.3));
        let mut spots = std::iter::once(place(at)).chain((1..=3).flat_map(|ring| (0..8).map(move |k| {
            let a = k as f32 * std::f32::consts::FRAC_PI_4 + 0.3 * ring as f32;
            place(at.add(Vec2::new(a.cos(), 0.6 * a.sin()).scale(0.8 * ring as f32)))
        })));
        let Some(spot) = spots.find(|&p| clear(self, p)) else { return self.leave_snowballs(at, n) };
        let id = LEFTOVER_PILE_IDS + self.bears.next_id;
        self.bears.next_id += 1;
        self.snowballs.piles.push(crate::snowball::Pile::new(id, spot.x, spot.y, self.ground.height(spot.x, spot.y), n));
        self.cap_piles(); // (the eldest past 20 fade at once, in any yard: not only where penguins tend them)
    }

    /// A ball sent rolling that will end as a pile of `balls` (an avalanche's: green_slide).
    pub(super) fn roll_leftover(&mut self, at: Vec2, vel: Vec2, r: f32, balls: u8) {
        let id = self.bears.next_id;
        self.bears.next_id += 1;
        self.bears.rollers.push(Roller { id, at, vel, r, age: 0.0, head: false, wanted: false, held: None, melt: 0.0, r0: r, leftover: true, balls, apart: true });
    }

    /// The leftover balls rolling just now: where, and how big.
    pub(super) fn leftovers_rolling(&self) -> Vec<(Vec2, f32)> { self.bears.rollers.iter().filter(|r| r.leftover).map(|r| (r.at, r.r)).collect() }

    #[cfg(test)]
    pub(super) fn leftovers_for_test(&self) -> Vec<(Vec2, f32, u8)> { self.bears.rollers.iter().filter(|r| r.leftover).map(|r| (r.at, r.r, r.balls)).collect() }

    pub(super) fn snowbears_near(&self, at: Vec2, r: f32) -> Option<usize> {
        self.bears.snowbears.iter().position(|s| s.head_on && s.built >= 1.0 && s.at.sub(at).len() < r)
    }

    // roadmap: a skirt: a flat red ellipse on the snow (in depth's
    // perspective), ragged at its hem by its seed, spreading over
    // SKIRT_GROWS. Drawn as the land is, in SKIRT_SLICES strips by depth,
    // each laid down right after the land under it (so whatever stands on it,
    // a pine's trunk, an elf, a bear, is over the cloth behind it and under
    // none of it: user, "always under everything but landscape"). Slice k of
    // the ellipse is its band of depth; its edges follow the hem's half-width
    // there, sampled down the band.
    pub(super) fn skirt_r(&self, s: &Skirt) -> f32 { SKIRT_R * (0.2 + 0.8 * ((self.now - s.born) / SKIRT_GROWS).clamp(0.0, 1.0).sqrt()) }
    pub(super) fn skirt_slice_z(&self, s: &Skirt, k: usize) -> (f32, f32) {
        let ry = 0.45 * self.skirt_r(s) * 1.12;
        let w = 2.0 * ry / SKIRT_SLICES as f32;
        (s.at.y - ry + k as f32 * w, s.at.y - ry + (k + 1) as f32 * w)
    }
    pub(super) fn draw_skirt(&self, s: &Skirt, k: usize, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32) {
        let r = self.skirt_r(s);
        let rag = |a: f32| 1.0 + 0.12 * ((a * 5.0 + s.seed as f32 * 0.01).sin() + 0.5 * (a * 9.0 + s.seed as f32 * 0.03).sin());
        // the hem's half-width at depth offset dz (in the ellipse's own terms, ragged by the angle there)
        let half = |dz: f32| -> f32 {
            let v = (dz / (0.45 * r)).clamp(-1.0, 1.0);
            let u = (1.0 - v * v).max(0.0).sqrt();
            r * u * rag(v.atan2(u))
        };
        let (z0, z1) = self.skirt_slice_z(s, k);
        let n = 4;
        let mut ring: Vec<Vec2> = Vec::new();
        for j in 0..=n { let z = z0 + (z1 - z0) * j as f32 / n as f32; let w = half(z - s.at.y); if let Some(p) = self.cam.project(s.at.x - w, s.base + 0.005, z) { ring.push(p); } }
        for j in (0..=n).rev() { let z = z0 + (z1 - z0) * j as f32 / n as f32; let w = half(z - s.at.y); if let Some(p) = self.cam.project(s.at.x + w, s.base + 0.005, z) { ring.push(p); } }
        if ring.len() < 3 { return; }
        let hz = crate::ground::haze(s.at.y) * 0.9;
        let far = crate::ground::far_snow();
        let red = [0.5, 0.04, 0.05];
        // a slice is convex enough to fan from its middle
        let c = ring.iter().fold(Vec2::new(0.0, 0.0), |a, p| a.add(*p)).scale(1.0 / ring.len() as f32);
        let mut fanned = vec![c];
        fanned.extend(ring.iter().copied());
        fanned.push(ring[0]);
        crate::penguin::fan(geo, aspect, &fanned, [red[0] * (1.0 - hz) + far[0] * hz, red[1] * (1.0 - hz) + far[1] * hz, red[2] * (1.0 - hz) + far[2] * hz, 1.0]);
    }

    pub(super) fn draw_snowbear(&self, s: &SnowBear, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32) {
        draw_snowbear(geo, &self.cam, aspect, s.at, s.base, s.h, s.built, s.head_on);
    }

    pub(super) fn draw_roller(&self, r: &Roller, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32) {
        let base = match r.held { Some((_, y)) => y - r.r.min(HELD_R), None => self.ground.height(r.at.x, r.at.y) };
        // in an actor's hand it's drawn skull-sized (a theatre cheat: a snow-bear's head is half an elf)
        let size = if r.held.is_some() { r.r.min(HELD_R) } else { r.r };
        let rr = size * (1.0 - r.melt).max(0.0);
        let fade = if r.leftover { 1.0 } else { (ROLL_FOR - r.age).clamp(0.0, 1.0) }; // a leftover becomes a pile, not nothing
        draw_snowball(geo, &self.cam, aspect, r.at, base + (size - rr), rr, fade);
    }

    #[cfg(test)]
    pub(super) fn knock_for_yorick_test(&mut self, k: usize) {
        self.knock_snowbear(k, 1.0, None);
        for r in self.bears.rollers.iter_mut() { if r.head { r.wanted = true; r.vel = Vec2::new(0.3, 0.0); } }
    }
    #[cfg(test)]
    pub(super) fn skirt_for_test(&mut self, at: Vec2, age: f32) -> u64 {
        let id = self.bears.next_id;
        self.bears.next_id += 1;
        self.bears.skirts.push(Skirt { id, at, base: self.ground.height(at.x, at.y), born: self.now - age, seed: 7, covered: None });
        id
    }
    #[cfg(test)]
    pub(super) fn bear_goes_home_for_test(&mut self) {
        let mut list = std::mem::take(&mut self.bears.all);
        for u in list.iter_mut() { self.bear_home(u); }
    }
    #[cfg(test)]
    pub(super) fn kin_of_test(&self, u: &Ursa) -> u64 { u.kin }
    #[cfg(test)]
    pub(super) fn popping_for_test(&mut self, id: u64, at: f32) { self.bears.popping.retain(|p| p.0 != id); if at > 0.0 { self.bears.popping.push((id, at)); } }
    #[cfg(test)]
    pub(super) fn snowbear_for_test(&mut self, at: Vec2, built: f32) -> u64 {
        let id = self.bears.next_id;
        self.bears.next_id += 1;
        self.bears.snowbears.push(SnowBear { id, at, base: self.ground.height(at.x, at.y), h: 1.0, built, head_on: true, alive_at: None, headless_at: None });
        id
    }
    #[cfg(test)]
    pub(super) fn wake_snowbear_for_test(&mut self, k: usize) { self.bears.snowbears[k].alive_at = Some(self.now); }
    #[cfg(test)]
    pub(super) fn cloak_for_test(&mut self, at: Vec2) {
        let mut u = self.new_bear(at, UPlan::Cloak { until: 1e9 });
        u.body.stance = Stance::Sitting;
        u.body.yaw = PI;
        u.body.snap_pose();
        u.full_until = self.now + 1e6;
        u.leave_at = self.now + 1e6;
        self.bears.all.push(u);
    }
    #[cfg(test)]
    pub(super) fn bear_here_for_test(&mut self, at: Vec2, plan: UPlan, fed: bool) {
        let mut u = self.new_bear(at, plan);
        if fed { u.full_until = self.now + 1e6; } else { u.next_hunt = 0.0; }
        u.leave_at = self.now + 1e6;
        self.bears.all.clear();
        self.bears.all.push(u);
        self.bears.next_entry = 1e9;
    }

    // roadmap: hauling flattened pines to the fire (user, session 3: "pulled by
    // elves to the burn barrel where it slowly sinks into the flames and is
    // never seen again"). Now and then a free elf takes on a pine that's down
    // (not due to pop back, nobody on it) with a fire near: it walks to the
    // pine's foot, takes hold, and drags it (the pine's foot following just
    // behind) to the barrel's back. There the pine stands up trunk first in
    // the barrel and sinks over BURN_FOR, shrinking, the fire flaring; then
    // it's ash: never grown again.
    pub(super) fn tend_haul(&mut self, dt: f32) {
        let now = self.now;
        // recruiting
        if self.rng.unit() < HAUL_RATE * dt {
            let taken: Vec<u64> = self.elves.iter().filter_map(|e| match e.plan { Plan::Haul { tree, .. } => Some(tree), _ => None }).collect();
            let down: Vec<(u64, Vec2)> = self.grove.pines.iter().filter(|p| p.downed && p.burn.is_none() && !taken.contains(&p.id) && !self.popping_soon(p.id))
                .filter(|p| (p.x - self.cam.x).abs() < self.cam.half_width_at(p.z, self.aspect)).map(|p| (p.id, Vec2::new(p.x, p.z))).collect();
            for (tree, pat) in down {
                let fire = self.barrels.all.iter().filter(|b| Vec2::new(b.x, b.z).sub(pat).len() < HAUL_NEAR)
                    .min_by(|a, b| Vec2::new(a.x, a.z).sub(pat).len().total_cmp(&Vec2::new(b.x, b.z).sub(pat).len())).map(|b| b.id);
                let Some(barrel) = fire else { continue };
                let elf = (0..self.elves.len()).filter(|&j| Green::free_elf(&self.elves[j]) && self.elves[j].winded_until < now && self.elves[j].p.at.sub(pat).len() < HAUL_NEAR)
                    .min_by(|a, b| self.elves[*a].p.at.sub(pat).len().total_cmp(&self.elves[*b].p.at.sub(pat).len()));
                if let Some(j) = elf { self.elves[j].plan = Plan::Haul { tree, barrel, grip: false }; break; }
            }
        }
        // dragging: the pine's foot just behind its hauler
        for j in 0..self.elves.len() {
            let Plan::Haul { tree, barrel, grip } = self.elves[j].plan else { continue };
            let e_at = self.elves[j].p.at;
            let (Some(pi), Some(b)) = (self.grove.pines.iter().position(|p| p.id == tree && p.downed && p.burn.is_none()), self.barrels.all.iter().find(|b| b.id == barrel)) else {
                let to = self.random_spot(Some(self.elves[j].id));
                self.elves[j].plan = Plan::Wander { to };
                continue;
            };
            let (bx, bz, bbase) = (b.x, b.z, b.base);
            let foot = Vec2::new(self.grove.pines[pi].x, self.grove.pines[pi].z);
            if !grip {
                if Vec2::new(foot.x, foot.y - 0.25).sub(e_at).len() < 0.1 { self.elves[j].plan = Plan::Haul { tree, barrel, grip: true }; }
                continue;
            }
            // the pine in tow: its foot just behind its hauler (on screen, the way it's come from)
            let dir = if self.elves[j].p.yaw.sin() >= 0.0 { 1.0 } else { -1.0 };
            let p = &mut self.grove.pines[pi];
            let to = Vec2::new(e_at.x - dir * 0.45, e_at.y + 0.12);
            let k = 1.0 - (-4.0 * dt).exp();
            p.x += (to.x - p.x) * k;
            p.z += (to.y - p.z) * k;
            p.base = self.ground.height(p.x, p.z);
            if Vec2::new(bx, bz).sub(e_at).len() < 0.8 {
                // at the fire: up and into the barrel behind it, trunk first
                p.x = bx;
                p.z = bz + 0.03;
                // folded shut and down (a pop-up card) to feed it in: a strip a little taller than an elf
                p.burn = Some((p.h, 0.0));
                p.h = p.h.min(BURN_H);
                p.narrow = 0.22;
                p.downed = false;
                p.fold = 0.0;
                p.base = bbase + crate::barrel::H;
                self.tally.hauled += 1;
                // done in: hands on knees a while, then a slow, stooped minute
                let e = &mut self.elves[j];
                e.winded_until = now + WINDED;
                e.plan = Plan::Idle { until: now + 8.0 + 6.0 * self.rng.unit() };
            }
        }
        // burning down
        let mut ash: Vec<u64> = Vec::new();
        for p in self.grove.pines.iter_mut() {
            let Some((h0, t)) = p.burn else { continue };
            let t = (t + dt / BURN_FOR).min(1.0);
            p.burn = Some((h0, t));
            // sinking trunk first behind the barrel's front, the flames up
            if let Some(b) = self.barrels.all.iter_mut().find(|b| (b.x - p.x).abs() < 0.05 && (b.z - p.z).abs() < 0.1) {
                b.flare = b.flare.max(0.6 + 0.4 * (1.0 - t));
                p.base = b.base + crate::barrel::H - t * (p.h + 0.05);
            }
            if t >= 1.0 { ash.push(p.id); }
        }
        if !ash.is_empty() {
            self.grove.pines.retain(|p| !ash.contains(&p.id));
            self.tally.burnt += ash.len() as u32;
            self.grove.ashes.extend(ash);
        }
    }

    // roadmap: the rug (user, session 3: "the red maul mark gets moved like a
    // rug by an elf to skirt a tree"). A settled skirt (full grown, its bear
    // done) not under a pine is now and then taken on by a free elf (not
    // winded) with a standing pine that has no skirt near: the elf walks to
    // its edge, takes hold, and walks to the pine's side with the skirt
    // trailing behind it on screen; there the skirt is laid centred under
    // the pine (`covered`). A skirt whose pine is gone (burnt, or off with
    // the pan) or down is free again.
    pub(super) fn tend_rugs(&mut self, dt: f32) {
        let now = self.now;
        // freed: its pine gone or down
        for k in 0..self.bears.skirts.len() {
            if let Some(tree) = self.bears.skirts[k].covered {
                if !self.grove.pines.iter().any(|p| p.id == tree && p.up && !p.downed && p.burn.is_none()) { self.bears.skirts[k].covered = None; }
            }
        }
        // recruiting
        if self.rng.unit() < RUG_RATE * dt {
            let taken: Vec<u64> = self.elves.iter().filter_map(|e| match e.plan { Plan::Rug { skirt, .. } => Some(skirt), _ => None }).collect();
            let skirted: Vec<u64> = self.bears.skirts.iter().filter_map(|s| s.covered).chain(self.elves.iter().filter_map(|e| match e.plan { Plan::Rug { tree, .. } => Some(tree), _ => None })).collect();
            let mauling: Vec<Vec2> = self.bears.all.iter().filter(|u| matches!(u.plan, UPlan::Maul { .. })).map(|u| u.body.at).collect();
            let free: Vec<(u64, Vec2)> = self.bears.skirts.iter()
                .filter(|s| s.covered.is_none() && !taken.contains(&s.id) && now - s.born > SKIRT_GROWS + 3.0 && mauling.iter().all(|m| m.sub(s.at).len() > 1.5))
                .filter(|s| (s.at.x - self.cam.x).abs() < self.cam.half_width_at(s.at.y, self.aspect))
                .map(|s| (s.id, s.at)).collect();
            for (skirt, sat) in free {
                let pine = self.grove.pines.iter().filter(|p| p.up && !p.downed && p.burn.is_none() && !skirted.contains(&p.id) && p.z > Z_NEAR + 0.3 && p.z < Z_FAR && Vec2::new(p.x, p.z).sub(sat).len() < RUG_NEAR)
                    .min_by(|a, b| Vec2::new(a.x, a.z).sub(sat).len().total_cmp(&Vec2::new(b.x, b.z).sub(sat).len())).map(|p| p.id);
                let Some(tree) = pine else { continue };
                let elf = (0..self.elves.len()).filter(|&j| Green::free_elf(&self.elves[j]) && self.elves[j].winded_until < now && self.elves[j].p.at.sub(sat).len() < RUG_NEAR)
                    .min_by(|a, b| self.elves[*a].p.at.sub(sat).len().total_cmp(&self.elves[*b].p.at.sub(sat).len()));
                if let Some(j) = elf { self.elves[j].plan = Plan::Rug { skirt, tree, grip: false }; break; }
            }
        }
        // dragging
        for j in 0..self.elves.len() {
            let Plan::Rug { skirt, tree, grip } = self.elves[j].plan else { continue };
            let e_at = self.elves[j].p.at;
            let (Some(k), Some(pi)) = (self.bears.skirts.iter().position(|s| s.id == skirt && s.covered.is_none()), self.grove.pines.iter().position(|p| p.id == tree && p.up && !p.downed && p.burn.is_none())) else {
                let to = self.random_spot(Some(self.elves[j].id));
                self.elves[j].plan = Plan::Wander { to };
                continue;
            };
            if !grip {
                let sat = self.bears.skirts[k].at;
                let side = if e_at.x < sat.x { -1.0 } else { 1.0 };
                if Vec2::new(sat.x + side * 0.5, sat.y).sub(e_at).len() < 0.12 { self.elves[j].plan = Plan::Rug { skirt, tree, grip: true }; }
                continue;
            }
            let dir = if self.elves[j].p.yaw.sin() >= 0.0 { 1.0 } else { -1.0 };
            let (px, pz, pbase) = { let p = &self.grove.pines[pi]; (p.x, p.z, p.base) };
            let side = if e_at.x < px { -1.0 } else { 1.0 };
            if Vec2::new(px + side * 0.6, pz).sub(e_at).len() < 0.15 {
                // laid: centred under the pine, a tree skirt
                let s = &mut self.bears.skirts[k];
                s.at = Vec2::new(px, pz);
                s.base = pbase;
                s.covered = Some(tree);
                self.tally.rugs += 1;
                let e = &mut self.elves[j];
                e.feeling = e.feeling.lerp(crate::feeling::looks::CONTENT, 0.6);
                e.plan = Plan::Idle { until: now + 2.0 + 2.0 * self.rng.unit() };
                continue;
            }
            let s = &mut self.bears.skirts[k];
            let to = Vec2::new(e_at.x - dir * 0.6, e_at.y + 0.05);
            let kk = 1.0 - (-5.0 * dt).exp();
            s.at = Vec2::new(s.at.x + (to.x - s.at.x) * kk, s.at.y + (to.y - s.at.y) * kk);
            s.base = self.ground.height(s.at.x, s.at.y);
        }
    }

    /// How far into its performance an actor is (from picking the head up), if it is one.
    pub(super) fn yorick_t(&self, actor: u64) -> Option<f32> {
        self.elves.iter().find(|e| e.id == actor).and_then(|e| match e.plan { Plan::Yorick { since: Some(t0), .. } => Some(self.now - t0), _ => None })
    }

    // roadmap: poor Yorick (user, session 3: "more theatre. The elf holds the
    // head and speaks, nearby elf or bear (without ongoing events) turn their
    // attention to the skull or speaker for the length of the unheard
    // soliloquy, then clap at the end of the performance. The actor bows, the
    // head melts. The bear has tears and sniffs... and might still be
    // hungry"). A wanted head (YORICK_CHANCE of those knocked off) is claimed
    // by the nearest free elf within YORICK_NEAR, which walks to it (it stops
    // melting meanwhile). Picked up, the performance runs: SOLILOQUY seconds
    // of speech (the head held out before it), APPLAUSE, then BOW while the
    // head melts in its hand. At the pick-up, free elves within
    // AUDIENCE_NEAR become its audience; a bear on the green within
    // BEAR_AUDIENCE_NEAR that's only sitting about or wandering sits to
    // watch, weeping (its own plan, UPlan::Watch).
    pub(super) fn tend_yorick(&mut self) {
        let now = self.now;
        // casting
        let cast: Vec<u64> = self.elves.iter().filter_map(|e| match e.plan { Plan::Yorick { head, .. } => Some(head), _ => None }).collect();
        let open: Vec<(u64, Vec2)> = self.bears.rollers.iter().filter(|r| r.head && r.wanted && r.held.is_none() && !cast.contains(&r.id) && r.age < ROLL_FOR - 1.5).map(|r| (r.id, r.at)).collect();
        for (head, h_at) in open {
            let elf = (0..self.elves.len()).filter(|&j| Green::free_elf(&self.elves[j]) && self.elves[j].winded_until < now && self.elves[j].p.at.sub(h_at).len() < YORICK_NEAR)
                .min_by(|a, b| self.elves[*a].p.at.sub(h_at).len().total_cmp(&self.elves[*b].p.at.sub(h_at).len()));
            match elf {
                Some(j) => self.elves[j].plan = Plan::Yorick { head, since: None, stage: Vec2::new(0.0, 0.0) },
                None => if let Some(r) = self.bears.rollers.iter_mut().find(|r| r.id == head) { r.wanted = false; },
            }
        }
        // the performances
        for j in 0..self.elves.len() {
            let Plan::Yorick { head, since, stage } = self.elves[j].plan else { continue };
            let id = self.elves[j].id;
            let e_at = self.elves[j].p.at;
            let Some(k) = self.bears.rollers.iter().position(|r| r.id == head) else {
                let to = self.random_spot(Some(id));
                self.elves[j].plan = Plan::Wander { to };
                continue;
            };
            match since {
                None => {
                    if self.bears.rollers[k].at.sub(e_at).len() < 0.3 {
                        // it takes the stage: a stride downstage (toward us), away from the headless body
                        let stage = Vec2::new(e_at.x + 0.3 * self.rng.signed(), (e_at.y - 0.8).max(Z_NEAR + 0.25));
                        self.elves[j].plan = Plan::Yorick { head, since: Some(now), stage };
                        self.tally.yoricks += 1;
                        // the audience: free elves near turn to watch; a bear near, not busy, sits to weep
                        for o in 0..self.elves.len() {
                            if o == j || !Green::free_elf(&self.elves[o]) || self.elves[o].p.at.sub(e_at).len() > AUDIENCE_NEAR { continue; }
                            self.elves[o].plan = Plan::Audience { actor: id };
                            self.elves[o].look = Some(id);
                        }
                        for u in self.bears.all.iter_mut() {
                            if Bears::on_green(u) && matches!(u.plan, UPlan::Sit { .. } | UPlan::Wander { .. }) && u.body.at.sub(e_at).len() < BEAR_AUDIENCE_NEAR {
                                u.plan = UPlan::Watch { actor: id };
                                self.tally.bears_wept += 1;
                            }
                        }
                    }
                }
                Some(t0) => {
                    let _ = stage;
                    let t = now - t0;
                    // in its hand, held out before it (lower as it bows), melting through the bow
                    let e = &self.elves[j];
                    let dir = if e.p.yaw.sin() >= 0.0 { 1.0 } else { -1.0 };
                    let h = e.p.height();
                    let bow = ((t - SOLILOQUY - APPLAUSE) / BOW).clamp(0.0, 1.0);
                    // in the right hand (the arm held out), just past its fingertips (as a held bauble)
                    let hw = e.p.hand_world(false, HELD_R);
                    let _ = (dir, h);
                    let r = &mut self.bears.rollers[k];
                    r.at = Vec2::new(hw[0], hw[2] - 0.02);
                    r.held = Some((id, hw[1]));
                    r.melt = bow;
                    if t > SOLILOQUY + APPLAUSE + BOW {
                        self.bears.rollers.remove(k);
                        let e = &mut self.elves[j];
                        e.feeling = e.feeling.lerp(crate::feeling::looks::SMUG, 0.7);
                        e.plan = Plan::Idle { until: now + 1.5 };
                    }
                }
            }
        }
        // the audience goes back to its day when the show's over
        for o in 0..self.elves.len() {
            let Plan::Audience { actor } = self.elves[o].plan else { continue };
            if self.yorick_t(actor).is_none() && !self.elves.iter().any(|e| e.id == actor && matches!(e.plan, Plan::Yorick { since: None, .. })) {
                let e = &mut self.elves[o];
                e.feeling = e.feeling.lerp(crate::feeling::looks::DELIGHTED, 0.5);
                e.look = None;
                e.plan = Plan::Idle { until: now + 0.5 + self.rng.unit() };
            }
        }
    }
}
