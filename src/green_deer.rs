// green_deer — the deer's ways on the green (user, session 3). A child of the
// green (it reaches the green's own fields).
//
// Deer come in from stage left or right and leave by the other side, half
// the time far off in the hills (small, hazy, touching nothing). A near one
// that runs into an elf or a penguin bowls it over in a ski-hill yard sale:
// everything it wore flies; it stops, lowers its head and racks up what it
// can (mittens and hats on its tines, a scarf round its neck), then runs on.
// About half the hats it racks blow off before it's gone. An elf that lost
// its hat almost always goes after it: off the snow if it's lying there, or
// after the deer (it can only catch one that has stopped to rack). Deer
// passing a burn barrel stop to sniff the smoke: their noses go sootier. Now
// and then a herd thunders through, near or far. Deer pay barrels no mind
// when deciding to come.

use super::*;
use crate::deer::{Deer, RUN};
use crate::wear::Owner;
use super::green_bear::UPlan;

/// The reindeer's own yard (YARDS_PLAN phase 2): they walk in and stay a while, grazing, looking about and
/// browsing the pines' lower boughs, then wander off or bolt. Singles come this much sooner than on the green...
const REINDEER_YARD_PACE: f32 = 0.4;
const REINDEER_ROOM: usize = 4;                 // ...while fewer than this many singles are lingering
const HERD_YARD_PACE: f32 = 0.3;                // herds this much sooner (and only when no herd is grazing)
const LINGER: (f32, f32) = (150.0, 330.0);      // a single's stay in its yard (s)
const HERD_LINGER: (f32, f32) = (70.0, 160.0);  // ...and a herd's (then they all bolt together)
const GRAZE_FOR: (f32, f32) = (9.0, 26.0);      // head down, nibbling, creeping along
const LOOK_FOR: (f32, f32) = (2.5, 6.0);        // head up, still, ears about
const BROWSE_FOR: (f32, f32) = (7.0, 15.0);     // at a pine's lower boughs
const BROWSE_TUG: (f32, f32) = (1.1, 2.4);      // a tug at a bough this often (the pine sways, snow drops)
const BROWSE_NEAR: (f32, f32) = (4.5, 2.5);     // a pine this near across and in depth is worth the walk
const WANDER: f32 = 2.5;                        // a walk's reach (from itself, or a herd's middle)
// the yard's games (session 3)
const GAMES: f32 = 0.34;                        // a near deer at home, choosing what next, picks a game this often...
const SNACK_NEAR: f32 = 4.0;                    // ...a snowball pile this near is worth the walk
const SNACK_BITE: (f32, f32) = (1.1, 1.9);      // a crunch, a ball gone, this often
const DIG_FOR: f32 = 2.6;                       // pawing through the snow
const CRATER_EAT: (f32, f32) = (7.0, 13.0);     // head right down in it
const CRATER_LIFE: f32 = 240.0;                 // a crater's green fills back in with snow over this long
const CRATERS: usize = 12;                      // past this many dug, the eldest fades (user, session 3: "elder digs
const CRATER_FADE: f32 = 60.0;
const CARROT_PATCH: f32 = 1.0 / 3.0;            // a dig turns up carrots this often...
const CARROT_BITE: f32 = 2.6;                   // ...and its digger, head down in it, crunches one this often
// user, session 3: "warm mode should pop a few 'lichen holes' into most scenes... except perhaps sky mode"
const MELTS: usize = 4;                         // warm: this many patches melted through to the lichen at once...
const MELT_EVERY: (f32, f32) = (15.0, 45.0);    // ...one opening this often (till there are MELTS)...
const MELT_LIFE: f32 = 360.0;                   // ...each lasting this long, green most of it, the snow closing over it at the end                  // could start to fade out over 1 minute after there are 12 on screen")
const SPAR_NEAR: f32 = 4.0;                     // a sparring partner this near
const SPAR_BEAT: f32 = 1.8;                     // back off, lunge, clack, shove: this long a round
const SPAR_ROUNDS: (u8, u8) = (3, 6);
const PRONKS: (u8, u8) = (4, 7);
// the yard's aviator (user, session 3: "one aviator should always appear in the deer park and mostly stay on screen...
// that park is kinda their story"; the round "needs to play out in just less than 10 minutes, our pip tour time")
const FIRST_GO: f32 = 25.0;                     // the pogo prelude this soon after it's taken on the part...
const GO_GAP: (f32, f32) = (88.0, 98.0);        // ...then a go about this often (a chore between): five goes in about 8 minutes
const HILLS_FOR: f32 = 45.0;                    // after the goggled go, about this long in the hills before it walks back in
const POGO_HOPS: u8 = 12;                       // the prelude: a long, careful run of pogo hops uphill (any deer pronks 4-7)
const FLY_HIGH: (f32, f32) = (1.2, 2.0);        // aloft, x its own height
const FLY_HOVER: (f32, f32) = (2.2, 3.8);       // flapping like mad, this long
const ROTOR_HOVER: (f32, f32) = (2.4, 3.4);     // the rotors holding it up, steady, this long...
const FALTER: f32 = 1.5;                        // ...before they come apart into pendulums
const DRONE_UP: f32 = 1.0;                      // the drone: lifting off, level, this long...
const SWOOP_PACE: f32 = 3.2;                    // ...then a smooth swoop at about this pace...
const SMACK: f32 = 0.4;                         // ...and stuck flat against what it hit this long
const PEAK_Z: (f32, f32) = (17.0, 19.0);        // the goggled go: off to the far ridge's high places...
const PEAK_SLIDE: f32 = 1.4;                    // ...and this long after it hits, the avalanche
const DEN_STAY: (f32, f32) = (60.0, 150.0);   // a deer wandered into the bears' yard grazes this long (if it lasts)
const ARE_HOME: usize = 4;                     // already there when their yard opens (half near, half far)
const WALKS_OFF: f32 = 0.5;                     // a single at the end of its stay ambles off this often (else it bolts)
const DEER_EVERY: (f32, f32) = (45.0, 115.0);   // seconds between single deer (near or far)
const HERD_EVERY: (f32, f32) = (900.0, 1500.0); // ...and between herds (about every 20 minutes)
const FIRST_HERD: f32 = 600.0;
const FAR_CHANCE: f32 = 0.5;                    // off in the hills this often
const FAR_Z: (f32, f32) = (15.5, 19.0);
const AIMED: f32 = 0.32;                        // a near deer's line crosses some elf's depth this often
const HIT_R: f32 = 0.38;                        // a deer hits what's this near across...
const HIT_DEPTH: f32 = 0.3;                     // ...and in depth
const BEAR_CAUGHT: f32 = 0.3;                   // a deer running into a bear doesn't see it in time this often (else it leaps it)
const RACK_FOR: f32 = 5.5;                      // head down, racking up (s)
const RACK_REACH: f32 = 1.8;                    // it reaches things this far from its muzzle
const RACK_EVERY: f32 = 0.45;                   // one thing per this many seconds
const AMBLE: f32 = 0.7;                         // its walk up to something it wants
const GOAL_AHEAD: f32 = 4.0;                    // it'll walk this far ahead for something
const DOWN_FOR: (f32, f32) = (2.5, 3.8);        // a bowled elf's lie in the snow
const STOMP_WAIT: f32 = 0.35;                   // a deer's pause over its victim before the first stomp
const STOMP_GAP: f32 = 0.5;                     // one stomp to the next
const STOMP_DOWN: f32 = 0.6;                    // each one keeps its victim down this much longer
const HERD_RACKS: f32 = 0.3;                    // a herd deer stops to rack this often (the rest thunder on)
const HAT_BLOWS: f32 = 0.5;                     // a racked hat blows off before the deer's gone this often
const SNIFF_NEAR: f32 = 1.8;
const SNIFF_FOR: f32 = 1.3;
const SOOT_PER_SNIFF: f32 = 0.35;
const HAT_CHASE: f32 = 0.92;                    // an elf goes after its lost hat this often
const CHASE_DEER_FOR: f32 = 15.0;
const GRAB_BACK: f32 = 0.55;                    // an elf this near a deer takes its hat back
// how it takes being bowled over (user, session 3: faces when hit, "maybe not every time because the
// elves did look like they were actually having a good time"): shares, before temperament tips them
const THRILLED: f32 = 0.45;                     // up grinning: what a ride
const SORE: f32 = 0.25;                         // furious (a prickly sort) or sulking
const SHAKEN: f32 = 0.15;                       // frightened (the rest: whatever the knock left)
const SEE_IT_COMING: (f32, f32, f32) = (3.0, 0.45, 0.6); // in a deer's path this far ahead, this near in depth: frightened this often

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum DPlan {
    Run, Rack { until: f32 }, Sniff { until: f32 }, Eaten { since: f32 }, Stomp { on: Victim, left: u8, next: f32, land: Option<f32> },
    // its own yard's calm ways: walking to `aim`; head down at the snow; head up looking about; at a pine's boughs
    // (`until` None while it walks there); and, its stay done, ambling off the way it faces
    Walk, Graze { until: f32 }, Look { until: f32 }, Browse { pine: u64, until: Option<f32> }, Off,
    // its yard's games (user, session 3: "the deer yard is a bit calm"): crunching a snowball pile ball by ball (`bite`
    // None while it walks there); cratering (pawing through to the green, then head right down, eating); sparring
    // (its bout runs it); pronking; and in flying season, giving flight a go
    Snack { pile: u64, bite: Option<f32> }, Crater { at: Vec2, dug: f32, until: f32 }, Spar { bout: u64 }, Pronk { left: u8, next: f32 },
    Fly { stage: Flight, since: f32 },
    /// The aviator, back from the far peak on a kind muskox's back (green_guests' ferry moves it): flying, it thinks.
    Ferried,
}

/// A go at flying, stage by stage (user, session 3: "a deer that runs up a ridge and then stays up, legs flapping like
/// crazy effort and whole body wobble in unstable flight... that ends up in the snow a few seconds later"; "Do
/// reindeer really know how to fly... they are working on it but not there yet").
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Flight { RunUp, Up, Hover, Falter, Swoop, Smack, Fall, Down, Rise, Shake }

/// The way it tries this time (user, session 3): legs as double pendulums; shins as rotors under steady uppers
/// (lift, then it all comes apart into pendulums); legs out like a drone's arms, rotors at the ends (a smooth
/// swooping flight right into a tree or the hillside). An aviator tries them in turn, again and again.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Way { Pendulum, Rotor, Drone, Goggles }
const WAYS: [Way; 4] = [Way::Pendulum, Way::Rotor, Way::Drone, Way::Goggles];
/// An aviator's scarf (user, session 3: "the aviator flagged deer should have a scarf tied to its neck"): long, white silk.
fn aviator_scarf() -> crate::wear::Garment {
    crate::wear::Garment { kind: crate::wear::Kind::Scarf, cloth: crate::fabric::Cloth::plain([0.58, 0.58, 0.55]), length: 0.5, owner: crate::wear::Owner(0xA71A_70E) }
}

/// A drone's swoop: a curve from where it rose to what it'll hit (x, height, z), and what that is.
#[derive(Clone, Copy, Debug)]
pub(super) struct Swoop { from: [f32; 3], bend: [f32; 3], to: [f32; 3], len: f32, pine: Option<u64>, peak: bool } // peak: the goggled go, into the far ridge

/// A patch dug down to the green, and when.
pub(super) struct Crater { pub(super) x: f32, pub(super) z: f32, pub(super) born: f32, pub(super) fading: Option<f32>, pub(super) melt: bool,
                          pub(super) carrots: u8 } // carrots: a patch it dug into (user, session 3: "many a carrot is grown in Alaska") // melt: the warm's, not a deer's (no dug rim; not counted in the dozen) // fading: since when (one too many)

impl Crater {
    /// How long until snow has filled it back in.
    pub(super) fn life(&self) -> f32 { if self.melt { MELT_LIFE } else { CRATER_LIFE } }
}

/// Two deer sparring: who, where they meet, where they are in it.
struct Bout { id: u64, a: u64, b: u64, mid: Vec2, since: f32, clacks: u8, push: f32, clacked: bool }


/// Who a deer is stomping: an elf or a penguin (by id).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Victim { Elf(u64), Penguin(u64) }

pub(super) struct Stag {
    pub(super) body: Deer,
    pub(super) plan: DPlan,
    herd: bool,
    pub(super) cool: f32,    // after a yard sale it won't stop again at once
    rack_cd: f32,
    hat_blow: Option<f32>,   // when a racked hat will blow off
    goal: Option<Vec2>,      // racking: the nearest thing it wants (x, z)
    sniffed: Vec<u64>,       // barrels it has had its nose in
    seen_by: Vec<u64>,       // elves that have seen it coming (each looks once)
    hits: u8,                // how many it has bowled over this run (each stomped that many times)
    pub(super) aim: Option<Vec2>, // its yard: where it's walking to (x, z)
    leave_at: Option<f32>,   // its yard: when its stay ends (None: passing through, as on the green)
    flock: u64,              // its herd's mark (0 alone): a herd leaves together, the same way
    pub(super) game: f32,               // its game's own number (a flier: how high it means to go)
    pub(super) tries: u8,    // goes at flying, all told (its way this time: the next in turn)
    pub(super) way: Way,     // ...and the way it's trying now
    swoop: Option<Swoop>,
}

/// Its own walking pace (a little brisker or lazier than AMBLE, by its id).
fn gait(id: u64) -> f32 { 0.75 + 0.35 * ((id as f32 * 0.618_034).fract()) }

pub(super) struct Deers {
    pub(super) all: Vec<Stag>, next: f32, next_herd: f32, next_id: u64, settled: bool, // settled: its yard opened with some already there
    pub(super) craters: Vec<Crater>,
    bouts: Vec<Bout>,
    next_go: f32,          // the aviator's next go, in this many seconds
    pub(super) aviator: Option<u64>, // the yard's aviator (it never leaves; see tend_aviator)
    stage: u8,             // its next go: 0 the pogo prelude, then pendulums, rotors, the drone, the goggles
    chore_due: bool,       // a go done: a deer thing to do before the next
    chore_turn: u8,        // ...which (carrots, a pine, a snowball pile, in turn)
    next_melt: f32,        // warm: the next lichen hole melts through in this many seconds
}

impl Deers {
    pub(super) fn new() -> Deers {
        Deers { all: Vec::new(), next: 30.0, next_herd: FIRST_HERD, next_id: 1, settled: false, craters: Vec::new(), bouts: Vec::new(),
                next_go: FIRST_GO, aviator: None, stage: 0, chore_due: false, chore_turn: 0, next_melt: 5.0 }
    }
}

impl Green {
    fn deer_spawn(&mut self, far: bool, dir: f32, depth: Option<f32>, back: f32, herd: bool) {
        let z = match depth {
            Some(z) => z,
            None if far => FAR_Z.0 + (FAR_Z.1 - FAR_Z.0) * self.rng.unit(),
            None => {
                let marks: Vec<f32> = self.elves.iter().filter(|e| !e.down() && !e.leaving()).map(|e| e.p.at.y).collect();
                if !marks.is_empty() && self.rng.unit() < AIMED { marks[self.rng.below(marks.len() as u32) as usize] }
                else { Z_NEAR + 0.3 + (Z_FAR - Z_NEAR - 0.8) * self.rng.unit() }
            }
        };
        let x = self.cam.x - dir * (self.cam.half_width_at(z, self.aspect) + 1.5 + back);
        let id = self.deer.next_id;
        self.deer.next_id += 1;
        let mut body = Deer::new(id, Vec2::new(x, z), dir, far, &mut self.rng);
        body.speed = RUN * (0.9 + 0.2 * self.rng.unit()) * if herd { 1.1 } else { 1.0 };
        body.lift = self.ground.height(x, z);
        self.deer.all.push(Stag { body, plan: DPlan::Run, herd, cool: 0.0, rack_cd: 0.0, hat_blow: None, goal: None, sniffed: Vec::new(), seen_by: Vec::new(), hits: 0, aim: None, leave_at: None, flock: 0, game: 0.0, tries: 0, way: Way::Pendulum, swoop: None });
        self.tally.deer += 1;
    }

    // roadmap: the deer. Timers bring single deer (near or far, either way)
    // and now and then a herd: a dozen tiny ones across the far hills, or
    // eight to twelve straight through the stage, staggered in a loose mob.
    // Each deer: runs (easing to its pace), or stands racking (head down,
    // pulling the nearest thing it can wear from the snow every RACK_EVERY),
    // or slows to sniff a barrel (nose sootier). Running near, it bowls over
    // the first elf or penguin in its path: the yard sale. A racked hat may
    // blow off later; its owner, if free, goes for it. Gone past the far
    // wing, it's gone.
    pub(super) fn tend_deer(&mut self, dt: f32) {
        let now = self.now;
        // by yard (YARDS_PLAN.md): the green as ever; the reindeer's own, singles and herds far more often; the
        // aurora's, only far ones (on the ridge, under the sky); the bears', a rare near one (a snack); else none
        use crate::scene::Yard;
        let (pace, herds, far_only) = match self.yard {
            Yard::Elves => (1.0, true, false),
            Yard::Reindeer => (REINDEER_YARD_PACE, true, false),
            Yard::Aurora => (1.0, false, true),
            Yard::Bears => (super::PREY_PACE, false, false),
            Yard::Penguins => (f32::INFINITY, false, false),
        };
        let home = self.yard == Yard::Reindeer; // they stay a while (else they pass through, as ever)
        let den = self.yard == Yard::Bears;      // into the bears' yard: they wander in and graze (prey: green_den.rs)
        // their yard opens with some already at home: two near, two far, grazing (no empty field for a minute)
        if home && !self.deer.settled {
            self.deer.settled = true;
            for k in 0..ARE_HOME {
                let far = k >= ARE_HOME / 2;
                let dir = if self.rng.unit() < 0.5 { 1.0 } else { -1.0 };
                self.deer_spawn(far, dir, None, 0.0, false);
                let i = self.deer.all.len() - 1;
                let stay = LINGER.0 + (LINGER.1 - LINGER.0) * self.rng.unit();
                self.come_to_stay(i, now + stay, 0);
                let (z, until) = (self.deer.all[i].body.at.y, now + GRAZE_FOR.1 * self.rng.unit());
                let x = self.cam.x + 0.7 * self.cam.half_width_at(z, self.aspect) * self.rng.signed();
                let s = &mut self.deer.all[i];
                s.body.at.x = x;
                s.body.speed = 0.0;
                s.aim = None;
                s.plan = DPlan::Graze { until };
                s.body.nod = 0.9;
            }
        }
        if pace.is_finite() { self.deer.next -= dt; }
        if herds { self.deer.next_herd -= dt; }
        if self.deer.next <= 0.0 {
            let lingering = self.deer.all.iter().filter(|s| s.leave_at.is_some() && s.flock == 0).count();
            if !home || lingering < REINDEER_ROOM {
                let far = far_only || (!den && self.rng.unit() < FAR_CHANCE);
                let dir = if self.rng.unit() < 0.5 { 1.0 } else { -1.0 };
                self.deer_spawn(far, dir, None, 0.0, false);
                if den {
                    let stay = DEN_STAY.0 + (DEN_STAY.1 - DEN_STAY.0) * self.rng.unit();
                    self.come_to_stay(self.deer.all.len() - 1, now + stay, 0);
                } else if home {
                    let stay = LINGER.0 + (LINGER.1 - LINGER.0) * self.rng.unit();
                    self.come_to_stay(self.deer.all.len() - 1, now + stay, 0);
                }
            }
            self.deer.next = pace * (DEER_EVERY.0 + (DEER_EVERY.1 - DEER_EVERY.0) * self.rng.unit());
        }
        if self.deer.next_herd <= 0.0 {
            let grazing_herd = self.deer.all.iter().any(|s| s.flock != 0);
            self.deer.next_herd = (if home { HERD_YARD_PACE } else { pace }) * (HERD_EVERY.0 + (HERD_EVERY.1 - HERD_EVERY.0) * self.rng.unit());
            if !(home && grazing_herd) {
                let far = self.rng.unit() < 0.5;
                let dir = if self.rng.unit() < 0.5 { 1.0 } else { -1.0 };
                let n = if far { 12 } else { 8 + self.rng.below(5) as usize };
                let mid = if far { 0.5 * (FAR_Z.0 + FAR_Z.1) } else { 0.5 * (Z_NEAR + Z_FAR) };
                let spread = if far { 1.5 } else { 0.4 * (Z_FAR - Z_NEAR) };
                let flock = self.deer.next_id; // the first one's id marks the herd
                let leave = now + HERD_LINGER.0 + (HERD_LINGER.1 - HERD_LINGER.0) * self.rng.unit();
                for k in 0..n {
                    let z = (mid + spread * self.rng.signed()).clamp(if far { FAR_Z.0 } else { Z_NEAR + 0.3 }, if far { FAR_Z.1 } else { Z_FAR - 0.3 });
                    let back = 0.55 * k as f32 + 0.8 * self.rng.unit();
                    self.deer_spawn(far, dir, Some(z), back, true);
                    if home { self.come_to_stay(self.deer.all.len() - 1, leave, flock); }
                }
                self.tally.herds += 1;
            }
        }
        for i in 0..self.deer.all.len() {
            let (plan, far, herd) = (self.deer.all[i].plan, self.deer.all[i].body.far, self.deer.all[i].herd);
            {
                let s = &mut self.deer.all[i];
                s.cool -= dt;
                s.rack_cd -= dt;
                let b = &mut s.body;
                let (pace, nod) = match plan {
                    DPlan::Run => (RUN * if herd { 1.1 } else { 1.0 }, 0.0),
                    DPlan::Rack { .. } => (0.0, 1.0),
                    DPlan::Sniff { .. } => (0.45 * RUN, 0.35),
                    DPlan::Eaten { .. } => (0.0, 0.0),
                    DPlan::Stomp { .. } => (0.0, 0.6),
                    // its yard's ways: a walk; head down, nibbling (a bob), creeping a step now and then; head up;
                    // at a pine, reaching into its lower boughs; and off, at a walk
                    DPlan::Walk | DPlan::Browse { until: None, .. } => (AMBLE * gait(b.id), 0.08),
                    DPlan::Graze { .. } => {
                        let beat = b.clock + 0.37 * b.id as f32;
                        let creep = if (0.13 * beat).fract() < 0.18 { 0.22 } else { 0.0 };
                        (creep, 0.86 + 0.12 * (4.3 * beat).sin())
                    }
                    DPlan::Look { .. } => (0.0, -0.05),
                    DPlan::Browse { until: Some(_), .. } => (0.0, 0.32 + 0.1 * (3.1 * b.clock).sin().max(0.0)),
                    DPlan::Off => (AMBLE * gait(b.id), 0.05),
                    DPlan::Snack { bite: None, .. } => (AMBLE * gait(b.id), 0.1),
                    DPlan::Snack { bite: Some(_), .. } => (0.0, 1.0 + 0.07 * (5.0 * b.clock).sin()), // crunching
                    DPlan::Crater { dug, .. } => if now < dug { (0.0, 0.55) } else { (0.0, 1.25 + 0.06 * (5.5 * b.clock).sin()) }, // watching its hoof; then right down in it
                    DPlan::Spar { .. } => (0.0, b.nod_to), // its bout moves it and lowers its head
                    DPlan::Pronk { .. } => (0.6, -0.05),
                    DPlan::Fly { stage, .. } => match stage {
                        Flight::RunUp => (0.85 * RUN, 0.0),
                        Flight::Up | Flight::Hover | Flight::Falter => (1.0, -0.1),
                        Flight::Swoop | Flight::Smack => (0.0, -0.1), // the swoop moves it itself
                        Flight::Fall => (0.8, 0.3),
                        Flight::Down => (0.0, 1.1),
                        Flight::Rise | Flight::Shake => (0.0, 0.2),
                    },
                    DPlan::Ferried => (0.0, -0.15), // head up: the view's wonderful
                };
                // walking somewhere: face it (a paper turn, all at once), drift to its depth, slow and stop on arrival
                let (pace, nod) = match (plan, s.aim) {
                    (DPlan::Walk | DPlan::Browse { until: None, .. } | DPlan::Snack { bite: None, .. } | DPlan::Fly { stage: Flight::RunUp, .. }, Some(aim)) => {
                        let dx = aim.x - b.at.x;
                        if dx * b.dir < -0.1 { b.dir = -b.dir; }
                        let slide = (0.15 + 0.4 * b.speed) * dt; // it drifts in depth as it walks (and a little as it stops)
                        b.at.y += (aim.y - b.at.y).clamp(-slide, slide);
                        if dx.abs() < 0.2 || dx * b.dir < 0.0 { (0.0, nod) } else { (pace * (dx.abs() / 0.8).min(1.0).max(0.3), nod) }
                    }
                    _ => (pace, nod),
                };
                // racking, it walks up to the nearest thing it wants that's out of reach
                let (pace, nod) = match (plan, s.goal) {
                    (DPlan::Rack { .. }, Some(goal)) => {
                        let m = b.muzzle();
                        let gap = b.dir * (goal.x - m[0]);
                        b.at.y += (goal.y - b.at.y).clamp(-0.6 * dt, 0.6 * dt);
                        if gap > 0.5 * RACK_REACH { (AMBLE, 0.45) } else { (pace, nod) }
                    }
                    _ => (pace, nod),
                };
                let ease = if pace < b.speed { 4.0 } else { 1.5 };
                b.speed += (pace - b.speed) * (1.0 - (-ease * dt).exp());
                b.nod_to = nod;
                b.at.x += b.dir * b.speed * dt;
            }
            let at = self.deer.all[i].body.at;
            self.deer.all[i].body.lift = self.ground.height(at.x, at.y);
            self.deer.all[i].body.wind = self.wind;
            self.deer.all[i].body.step(dt);
            match plan {
                DPlan::Rack { until } => {
                    // what it wants and could walk to (only ahead: a deer doesn't back up)
                    let b = &self.deer.all[i].body;
                    let m = b.muzzle();
                    let carrot = self.gifts.all.iter().filter(|g| g.opened.is_some() && !g.taken && matches!(g.inside, crate::giftbox::Inside::Carrot))
                        .map(|g| g.at).filter(|p| { let ahead = b.dir * (p.x - m[0]); ahead > -RACK_REACH && ahead < GOAL_AHEAD + 2.0 && (p.y - b.at.y).abs() < 3.0 })
                        .min_by(|p, q| (p.x - m[0]).abs().total_cmp(&(q.x - m[0]).abs()));
                    let goal = carrot.or_else(|| self.loose.iter().filter(|l| !l.flying && matches!(&l.what, What::Garment(g) if b.wants(g.kind)))
                        .map(|l| Vec2::new(l.at[0], l.at[2]))
                        .filter(|p| { let ahead = b.dir * (p.x - m[0]); ahead > -RACK_REACH && ahead < GOAL_AHEAD && (p.y - b.at.y).abs() < 1.5 })
                        .min_by(|p, q| (p.x - m[0]).abs().total_cmp(&(q.x - m[0]).abs())));
                    self.deer.all[i].goal = goal;
                    if self.deer.all[i].rack_cd <= 0.0 { self.rack_one(i); }
                    if now > until { self.deer.all[i].plan = DPlan::Run; self.deer.all[i].cool = 2.0; }
                }
                DPlan::Sniff { until } => if now > until { self.deer.all[i].plan = DPlan::Run; },
                DPlan::Eaten { since } => { self.deer.all[i].body.fade = (1.0 - (now - since - 0.5) / 1.5).clamp(0.0, 1.0); continue; }
                DPlan::Stomp { on, left, next, land } => { self.stomping(i, on, left, next, land); continue; }
                DPlan::Run => {}
                DPlan::Off => { continue; }
                DPlan::Walk | DPlan::Graze { .. } | DPlan::Look { .. } | DPlan::Browse { .. } | DPlan::Snack { .. } | DPlan::Crater { .. }
                | DPlan::Spar { .. } | DPlan::Pronk { .. } | DPlan::Fly { .. } | DPlan::Ferried => { self.at_home(i); continue; }
            }
            if far { continue; }
            // a barrel: a sniff of the smoke
            if plan == DPlan::Run {
                let near = self.barrels.all.iter().find(|b| Vec2::new(b.x, b.z).sub(at).len() < SNIFF_NEAR && !self.deer.all[i].sniffed.contains(&b.id)).map(|b| b.id);
                if let Some(bid) = near {
                    let s = &mut self.deer.all[i];
                    s.sniffed.push(bid);
                    s.body.soot = (s.body.soot + SOOT_PER_SNIFF).min(1.0);
                    s.plan = DPlan::Sniff { until: now + SNIFF_FOR };
                    self.tally.sniffs += 1;
                }
            }
            // the doomed see it coming: an elf square in its path, a little ahead, may look frightened
            if plan == DPlan::Run {
                let dir = self.deer.all[i].body.dir;
                let marks: Vec<usize> = (0..self.elves.len()).filter(|&j| {
                    let e = &self.elves[j];
                    let ahead = dir * (e.p.at.x - at.x);
                    !e.down() && ahead > 0.4 && ahead < SEE_IT_COMING.0 && (e.p.at.y - at.y).abs() < SEE_IT_COMING.1 && !self.deer.all[i].seen_by.contains(&e.id)
                }).collect();
                for j in marks {
                    let id = self.elves[j].id;
                    self.deer.all[i].seen_by.push(id);
                    if self.rng.unit() < SEE_IT_COMING.2 {
                        let e = &mut self.elves[j];
                        e.feeling = e.feeling.lerp(crate::feeling::looks::FRIGHTENED, 0.8);
                        e.flinch = e.flinch.max(0.4);
                        self.tally.saw_it_coming += 1;
                    }
                }
            }
            // a carrot (opened, left in its box): the strongest smell on the green
            if plan == DPlan::Run && self.deer.all[i].cool <= 0.0 {
                let dir = self.deer.all[i].body.dir;
                let carrot = self.gifts.all.iter().any(|b| b.opened.is_some() && !b.taken && matches!(b.inside, crate::giftbox::Inside::Carrot)
                    && { let ahead = dir * (b.at.x - at.x); ahead > 0.0 && ahead < super::green_gifts::CARROT_SMELL } && (b.at.y - at.y).abs() < 3.0);
                if carrot { self.deer.all[i].plan = DPlan::Rack { until: now + 9.0 }; self.deer.all[i].rack_cd = 0.3; continue; }
            }
            // the yard sale
            if plan == DPlan::Run && self.deer.all[i].cool <= 0.0 {
                let dir = self.deer.all[i].body.dir;
                // a safe elf (the cast file's `safe = yes`): the deer leaps clean over it, by magic
                let safe_ahead = self.elves.iter().any(|e| (e.design.safe || self.friends) && !e.leaving() && { let ahead = dir * (e.p.at.x - at.x); ahead > -0.1 && ahead < 0.9 } && (e.p.at.y - at.y).abs() < HIT_DEPTH + 0.1);
                if safe_ahead && self.deer.all[i].body.hop <= 0.0 { self.deer.all[i].body.leap(); self.tally.leaps += 1; }
                let hit_elf = self.elves.iter().position(|e| !(e.design.safe || self.friends) && !e.down() && !e.leaving() && e.hoist < 0.05 && e.p.fade > 0.99
                    && (e.p.at.x - at.x).abs() < HIT_R && (e.p.at.y - at.y).abs() < HIT_DEPTH);
                let hit_pen = self.penguins.iter().position(|p| p.body.knocked <= 0.0 && !matches!(p.plan, PPlan::Arrive { .. } | PPlan::Yoink { .. })
                    && (p.body.at.x - at.x).abs() < HIT_R && (p.body.at.y - at.y).abs() < HIT_DEPTH);
                // a bear in the way (down on the green, not already busy mauling): the rack flies, and the bear has it
                let hit_bear = self.bears.all.iter().position(|u| !u.body.far && !matches!(u.plan, UPlan::Maul { .. } | UPlan::Leave { .. }) && !self.near_barrel(at)
                    && (u.body.at.x - at.x).abs() < HIT_R + 0.25 && (u.body.at.y - at.y).abs() < HIT_DEPTH + 0.15);
                // most deer see the bear in time and leap it (or swerve); the odd one doesn't
                if hit_bear.is_some() && self.deer.all[i].body.hop <= 0.0 && self.rng.unit() > BEAR_CAUGHT { self.deer.all[i].body.leap(); self.tally.leaps += 1; }
                let hit_bear = hit_bear.filter(|_| self.deer.all[i].body.hop <= 0.0);
                if let Some(k) = hit_bear {
                    let base = self.ground.height(at.x, at.y);
                    for g in self.deer.all[i].body.worn.strip() {
                        let v = [-dir * (0.4 + 0.8 * self.rng.unit()), 1.2 + 1.0 * self.rng.unit(), 0.6 * self.rng.signed()];
                        self.launch(What::Garment(g), [at.x, base + 1.0, at.y], v);
                    }
                    let id = self.deer.all[i].body.id;
                    self.deer.all[i].plan = DPlan::Eaten { since: now };
                    self.deer.all[i].body.speed = 0.0;
                    self.bear_takes_deer(k, id, at);
                    continue;
                }
                if let Some(k) = self.snowbears_near(at, HIT_R + 0.15) { self.knock_snowbear(k, dir, None); }
                let on = if let Some(j) = hit_elf { let id = self.elves[j].id; self.yard_sale_elf(j, dir); Some(Victim::Elf(id)) }
                    else if let Some(j) = hit_pen { let id = self.penguins[j].body.id; self.yard_sale_penguin(j, dir); Some(Victim::Penguin(id)) }
                    else { None };
                if let Some(on) = on {
                    if herd { self.tally.herd_hits += 1; }
                    // the Arctic horror comedy (user, session 3): stomped once for each it's bowled over this run
                    let s = &mut self.deer.all[i];
                    s.hits = s.hits.saturating_add(1);
                    s.plan = DPlan::Stomp { on, left: s.hits, next: now + STOMP_WAIT, land: None };
                }
            }
            // a hat off the rack on the wind
            if let Some(t) = self.deer.all[i].hat_blow {
                if now > t { self.deer.all[i].hat_blow = None; self.blow_hat(i); }
            }
        }
        // gone past the far wing
        let (cam, aspect) = (self.cam, self.aspect);
        let aviator = self.deer.aviator;
        self.deer.all.retain(|s| {
            if let DPlan::Eaten { since } = s.plan { return now - since < super::green_bear::MAUL_FOR; }
            // the yard's aviator, carried past a wing by a go: it walks back in (unless it's really leaving: a bolt)
            if Some(s.body.id) == aviator && s.leave_at.is_some() { return true; }
            let exit = cam.x + s.body.dir * (cam.half_width_at(s.body.at.y, aspect) + 2.5);
            s.body.dir * (s.body.at.x - exit) < 0.0
        });
    }

    /// A grazing deer sees a bear coming: it bolts, away from it, its stay over.
    pub(super) fn startle_deer(&mut self, id: u64, from: Vec2) {
        let Some(s) = self.deer.all.iter_mut().find(|s| s.body.id == id) else { return };
        s.leave_at = None;
        s.aim = None;
        s.body.dir = if s.body.at.x >= from.x { 1.0 } else { -1.0 };
        s.plan = DPlan::Run;
        s.cool = 3.0;
        self.tally.bolted += 1;
    }

    // roadmap: a deer comes to stay in its own yard. It walks in (not a run)
    // toward a spot on the stage (a herd's toward their middle), its stay
    // ending at `leave` (a herd's all at once, the same way: their mark).
    fn come_to_stay(&mut self, i: usize, leave: f32, flock: u64) {
        let (at, dir, far) = (self.deer.all[i].body.at, self.deer.all[i].body.dir, self.deer.all[i].body.far);
        let hw = self.cam.half_width_at(at.y, self.aspect);
        let x = self.cam.x + dir * hw * (0.1 + 0.6 * self.rng.unit()) * if flock != 0 { 0.5 } else { 1.0 } - dir * 0.2 * hw;
        let s = &mut self.deer.all[i];
        s.body.speed = AMBLE * gait(s.body.id);
        s.plan = DPlan::Walk;
        s.aim = Some(Vec2::new(x, at.y));
        s.leave_at = Some(leave);
        s.flock = flock;
        let _ = far;
    }

    // roadmap: a deer at home in its yard, between one calm thing and the
    // next. Its stay done: a herd bolts together (all one way, their mark's
    // parity), a single ambles off the way it faces or now and then bolts.
    // Else whatever it's doing runs its course: a walk to its aim, a graze,
    // a look about, a browse (walk to stand beside the pine's trunk facing
    // it, then tug at the lower boughs every BROWSE_TUG: the pine sways away
    // and a puff of snow drops at its muzzle). Then the next (next_calm).
    fn at_home(&mut self, i: usize) {
        let now = self.now;
        let s = &self.deer.all[i];
        if s.leave_at.is_some_and(|t| now > t) && !matches!(s.plan, DPlan::Fly { .. } | DPlan::Spar { .. }) { // mid-air or mid-bout, it finishes first
            let (flock, far) = (s.flock, s.body.far);
            let bolt = flock != 0 || far || self.rng.unit() > WALKS_OFF;
            let s = &mut self.deer.all[i];
            s.leave_at = None;
            s.aim = None;
            if flock != 0 { s.body.dir = if flock % 2 == 0 { 1.0 } else { -1.0 }; }
            else { s.body.dir = if s.body.at.x < self.cam.x { -1.0 } else { 1.0 }; } // the nearer wing
            if bolt { s.plan = DPlan::Run; s.cool = 3.0; self.tally.bolted += 1; } else { s.plan = DPlan::Off; self.tally.walked_off += 1; }
            return;
        }
        match s.plan {
            DPlan::Walk => {
                let arrived = s.aim.is_none_or(|a| (a.x - s.body.at.x).abs() < 0.2) && s.body.speed < 0.15;
                if arrived { self.next_calm(i); }
            }
            DPlan::Graze { until } | DPlan::Look { until } => if now > until { self.next_calm(i); },
            DPlan::Browse { pine, until } => {
                let Some(p) = self.grove.pines.iter().find(|p| p.id == pine && p.up && p.burn.is_none()) else { self.next_calm(i); return };
                let (px, pz, ph) = (p.x, p.z, p.h);
                let b = &self.deer.all[i].body;
                let side = if b.at.x < px { -1.0 } else { 1.0 };
                let stand = Vec2::new(px + side * (0.72 * b.h + 0.12 + 0.03 * ph), pz - 0.2); // a little nearer us than the trunk: in front
                match until {
                    None => {
                        self.deer.all[i].aim = Some(stand);
                        let b = &self.deer.all[i].body;
                        if (stand.x - b.at.x).abs() < 0.2 && (stand.y - b.at.y).abs() < 0.12 && b.speed < 0.15 {
                            let for_ = BROWSE_FOR.0 + (BROWSE_FOR.1 - BROWSE_FOR.0) * self.rng.unit();
                            let s = &mut self.deer.all[i];
                            s.body.dir = -side;
                            s.plan = DPlan::Browse { pine, until: Some(now + for_) };
                            s.rack_cd = 0.6;
                            s.aim = None;
                            self.tally.browses += 1;
                        }
                    }
                    Some(t) => {
                        if self.deer.all[i].rack_cd <= 0.0 {
                            self.deer.all[i].rack_cd = BROWSE_TUG.0 + (BROWSE_TUG.1 - BROWSE_TUG.0) * self.rng.unit();
                            let m = self.deer.all[i].body.muzzle();
                            if let Some(p) = self.grove.pines.iter_mut().find(|p| p.id == pine) { p.brush(2.0 * std::f32::consts::PI / 180.0, side); }
                            self.snowballs.splat([m[0], self.ground.height(m[0], m[2]) + 0.02, m[2] - 0.05]);
                            self.tally.tugs += 1;
                        }
                        if now > t { self.next_calm(i); }
                    }
                }
            }
            DPlan::Snack { pile, bite } => self.snacking(i, pile, bite),
            DPlan::Crater { at, dug, until } => {
                let b = &mut self.deer.all[i].body;
                if now < dug {
                    b.legs_do = crate::deer::Legs::Paw;
                    // snow flies from the hoof, two or three times a second
                    if self.deer.all[i].rack_cd <= 0.0 {
                        self.deer.all[i].rack_cd = 0.35 + 0.15 * self.rng.unit();
                        let base = self.ground.height(at.x, at.y);
                        self.snowballs.splat([at.x + 0.15 * self.rng.signed(), base + 0.03, at.y - 0.05]);
                    }
                } else {
                    b.legs_do = crate::deer::Legs::Gait;
                    if !self.deer.craters.iter().any(|c| (c.x - at.x).abs() < 0.05 && (c.z - at.y).abs() < 0.05) {
                        // about one dig in three turns up a carrot patch, standing in the green
                        let its_story = Some(self.deer.all[i].body.id) == self.deer.aviator; // the aviator always finds some
                        let carrots = if its_story || self.rng.unit() < CARROT_PATCH { 3 + self.rng.below(3) as u8 } else { 0 };
                        if carrots > 0 { self.tally.carrot_patches += 1; }
                        self.deer.all[i].rack_cd = CARROT_BITE;
                        self.deer.craters.push(Crater { x: at.x, z: at.y, born: now, fading: None, melt: false, carrots });
                        let live = self.deer.craters.iter().filter(|c| c.fading.is_none() && !c.melt).count();
                        if live > CRATERS {
                            if let Some(c) = self.deer.craters.iter_mut().find(|c| c.fading.is_none() && !c.melt) { c.fading = Some(now); } // (the eldest: they're in order)
                            self.tally.patches_faded += 1;
                        }
                        self.tally.craters += 1;
                    }
                    // head right down in it: a carrot at a time, crunched
                    if self.deer.all[i].rack_cd <= 0.0 {
                        if let Some(c) = self.deer.craters.iter_mut().find(|c| c.carrots > 0 && (c.x - at.x).abs() < 0.05 && (c.z - at.y).abs() < 0.05) {
                            c.carrots -= 1;
                            self.tally.carrots_crunched += 1;
                            self.deer.all[i].rack_cd = CARROT_BITE;
                        }
                    }
                    if now > until { self.next_calm(i); }
                }
            }
            DPlan::Pronk { left, next } => {
                self.deer.all[i].body.legs_do = crate::deer::Legs::Stiff;
                if now >= next {
                    if left == 0 { self.next_calm(i); return; }
                    self.deer.all[i].body.pronk();
                    self.deer.all[i].plan = DPlan::Pronk { left: left - 1, next: now + crate::deer::PRONK + 0.06 };
                    if left == 1 { self.tally.pronks += 1; }
                }
            }
            DPlan::Fly { stage, since } => self.flying(i, stage, since),
            DPlan::Spar { .. } => {} // its bout runs it (tend_bouts)
            _ => {}
        }
    }

    // roadmap: crunching a pile (user, session 3: "eat snowball piles like
    // they were tasty treats until they vanish"). It walks to stand with its
    // muzzle over the pile; then every SNACK_BITE a ball is gone with a puff,
    // until none are left (the empty pile melts away: snowball::Pile) or the
    // pile's gone some other way.
    fn snacking(&mut self, i: usize, pile: u64, bite: Option<f32>) {
        let now = self.now;
        let Some(p) = self.snowballs.piles.iter().find(|p| p.id == pile && p.has_balls()) else { self.next_calm(i); return };
        let (px, pz) = (p.x, p.z);
        let b = &self.deer.all[i].body;
        let side = if b.at.x < px { -1.0 } else { 1.0 };
        let stand = Vec2::new(px + side * 0.7 * b.h, pz);
        match bite {
            None => {
                self.deer.all[i].aim = Some(stand);
                let b = &self.deer.all[i].body;
                if (stand.x - b.at.x).abs() < 0.2 && (stand.y - b.at.y).abs() < 0.15 && b.speed < 0.15 {
                    let s = &mut self.deer.all[i];
                    s.body.dir = -side;
                    s.aim = None;
                    s.plan = DPlan::Snack { pile, bite: Some(now + 0.8) };
                    self.tally.snacks += 1;
                }
            }
            Some(t) if now >= t => {
                if let Some(p) = self.snowballs.piles.iter_mut().find(|p| p.id == pile) {
                    p.balls = p.balls.saturating_sub(1);
                    let base = p.base;
                    self.snowballs.splat([px, base + 0.06, pz - 0.03]);
                }
                let next = now + SNACK_BITE.0 + (SNACK_BITE.1 - SNACK_BITE.0) * self.rng.unit();
                self.deer.all[i].plan = DPlan::Snack { pile, bite: Some(next) };
                self.tally.crunches += 1;
            }
            Some(_) => {}
        }
    }

    // roadmap: a go at flying, stage by stage. Its run up toward the rise it
    // chose (or two seconds of run); up (0.7 s: lifted, nose up, legs
    // churning); aloft (FLY_HOVER: bobbing, the whole body wobbling, legs
    // going like mad, still moving on); then it loses it: a somersault down
    // (0.7 s, legs every which way) into the snow nose first, snow bursting;
    // sunk in the drift a moment (legs folded); up out of it; a good shake
    // (snow flying); then a look about, as if nothing happened.
    fn flying(&mut self, i: usize, stage: Flight, since: f32) {
        use crate::deer::Legs;
        let now = self.now;
        let k = |len: f32| ((now - since) / len).clamp(0.0, 1.0);
        let ease = |x: f32| x * x * (3.0 - 2.0 * x);
        let high = self.deer.all[i].game;
        let way = self.deer.all[i].way;
        let t = now - since;
        let next = |g: &mut Green, st: Flight| g.deer.all[i].plan = DPlan::Fly { stage: st, since: now };
        match stage {
            Flight::RunUp => {
                let b = &self.deer.all[i].body;
                let there = self.deer.all[i].aim.is_none_or(|a| (a.x - b.at.x).abs() < 0.3);
                if there || t > 2.4 {
                    self.deer.all[i].aim = None;
                    self.deer.all[i].body.legs_do = match way { Way::Pendulum => Legs::Pendulum, Way::Rotor => Legs::Rotor, Way::Drone | Way::Goggles => Legs::Drone };
                    next(self, Flight::Up);
                }
            }
            Flight::Up => {
                let rise = if matches!(way, Way::Drone | Way::Goggles) { DRONE_UP } else { 0.7 };
                let b = &mut self.deer.all[i].body;
                let kick = b.leg_kick();
                b.air = high * ease(k(rise));
                b.pitch = match way {
                    Way::Pendulum => 0.3 * (1.0 - k(rise)) + 0.012 * kick, // rocked by its own legs
                    Way::Rotor => 0.12 * (1.0 - k(rise)),
                    Way::Drone | Way::Goggles => 0.0,                      // level as a table
                };
                if t >= rise {
                    if way == Way::Goggles { self.plan_peak(i); next(self, Flight::Swoop); }
                    else if way == Way::Drone { self.plan_swoop(i); next(self, Flight::Swoop); } else {
                        let hover = match way { Way::Rotor => ROTOR_HOVER.0 + (ROTOR_HOVER.1 - ROTOR_HOVER.0) * self.rng.unit(), _ => FLY_HOVER.0 + (FLY_HOVER.1 - FLY_HOVER.0) * self.rng.unit() };
                        self.deer.all[i].rack_cd = hover; // how long aloft
                        next(self, Flight::Hover);
                    }
                }
            }
            Flight::Hover => {
                let b = &mut self.deer.all[i].body;
                let kick = b.leg_kick();
                if way == Way::Rotor {
                    // steady: a lot of lift, climbing a little, the gentlest bob
                    b.air = high + 0.25 * t + 0.04 * (2.4 * t).sin();
                    b.pitch = 0.03 * (1.7 * t).sin();
                } else {
                    // clearly getting somewhere: the legs' fury lifts it in fits, the body rocks against every kick
                    b.air = high + 0.14 * (5.0 * t).sin() - 0.08 * t + 0.004 * kick.abs();
                    b.pitch = 0.18 * (7.3 * t).sin() + 0.1 * (3.1 * t + 1.0).sin() + 0.01 * kick;
                }
                if self.deer.all[i].rack_cd <= 0.0 {
                    let from = self.deer.all[i].body.air;
                    self.deer.all[i].game = from;
                    if way == Way::Rotor {
                        self.deer.all[i].body.legs_do = Legs::Pendulum; // the rotors come apart
                        next(self, Flight::Falter);
                    } else {
                        self.deer.all[i].body.legs_do = Legs::Flail;
                        next(self, Flight::Fall);
                    }
                }
            }
            Flight::Falter => {
                // the rotors gone to pendulums: the wobble growing, sinking, then it's lost
                let b = &mut self.deer.all[i].body;
                let kk = k(FALTER);
                let kick = b.leg_kick();
                b.air = high - 0.5 * kk * kk + 0.1 * kk * (6.0 * t).sin();
                b.pitch = kk * (0.3 * (8.1 * t).sin() + 0.15 * (3.7 * t).sin()) + 0.012 * kick;
                if t >= FALTER {
                    let from = b.air;
                    b.legs_do = Legs::Flail;
                    self.deer.all[i].game = from;
                    next(self, Flight::Fall);
                }
            }
            Flight::Swoop => {
                let Some(sw) = self.deer.all[i].swoop else { next(self, Flight::Fall); return };
                let u = ease(k(sw.len));
                let bez = |q: f32| { let r = 1.0 - q; [0, 1, 2].map(|c| r * r * sw.from[c] + 2.0 * r * q * sw.bend[c] + q * q * sw.to[c]) };
                let p = bez(u);
                let ahead = bez((u + 0.02).min(1.0));
                let base = self.ground.height(p[0], p[2]);
                let b = &mut self.deer.all[i].body;
                b.at = Vec2::new(p[0], p[2]);
                b.lift = base;
                b.air = (p[1] - base) / b.h;
                let (dx, dy) = (ahead[0] - p[0], ahead[1] - p[1]);
                if dx.abs() > 1e-4 { b.dir = dx.signum(); }
                b.pitch = 0.6 * dy.atan2(dx.abs().max(1e-3)).clamp(-0.6, 0.6); // nose along the curve, smooth
                if t >= sw.len {
                    // smack: flat against it, a burst of snow; a pine rocks hard; the far peak lets go its snow
                    b.pitch = if sw.pine.is_some() { 0.25 } else { -0.5 };
                    if sw.peak { b.far = true; } // it's up in the hills now, hazy and small
                    let at = b.at;
                    let up = p[1];
                    for j in 0..5 { self.snowballs.splat([at.x + b.dir * 0.3, up + 0.15 * (j as f32 - 2.0), at.y - 0.05]); }
                    if let Some(id) = sw.pine {
                        let side = b.dir;
                        if let Some(pn) = self.grove.pines.iter_mut().find(|pn| pn.id == id) { pn.brush(9.0_f32.to_radians(), side); }
                        self.tally.tree_smacks += 1;
                    } else if sw.peak {
                        self.tally.peak_smacks += 1;
                        self.slides.set_off(now + PEAK_SLIDE, Some(Vec2::new(at.x, at.y))); // a moment, then the snow comes down from where it hit
                    } else { self.tally.hill_smacks += 1; }
                    next(self, Flight::Smack);
                }
            }
            Flight::Smack => if t >= SMACK {
                let b = &mut self.deer.all[i].body;
                b.legs_do = Legs::Flail;
                b.at.x -= b.dir * 0.15; // peels off it
                let from = b.air.max(0.2);
                self.deer.all[i].game = from;
                self.deer.all[i].swoop = None;
                next(self, Flight::Fall);
            },
            Flight::Fall => {
                let b = &mut self.deer.all[i].body;
                let kk = k(0.7);
                b.air = (high * (1.0 - kk * kk)).max(0.0);
                b.pitch = -(std::f32::consts::TAU + 0.35) * ease(kk); // head over heels, landing nose first
                if t >= 0.7 {
                    let at = b.at;
                    b.air = -0.28;
                    b.pitch = -0.35;
                    b.legs_do = Legs::Fold;
                    let base = self.ground.height(at.x, at.y);
                    for j in 0..6 { // the snow bursts
                        let a = j as f32 * 1.05;
                        self.snowballs.splat([at.x + 0.45 * a.cos(), base + 0.05 + 0.1 * self.rng.unit(), at.y - 0.05 + 0.1 * a.sin()]);
                    }
                    self.tally.crashes += 1;
                    next(self, Flight::Down);
                }
            }
            Flight::Down => if t >= 1.4 { self.deer.all[i].body.legs_do = Legs::Gait; next(self, Flight::Rise); },
            Flight::Rise => {
                let b = &mut self.deer.all[i].body;
                b.air = -0.28 * (1.0 - ease(k(0.6)));
                b.pitch = -0.35 * (1.0 - ease(k(0.6)));
                if t >= 0.6 {
                    let at = b.at;
                    let base = self.ground.height(at.x, at.y);
                    for j in 0..3 { self.snowballs.splat([at.x - 0.3 + 0.3 * j as f32, base + 0.4, at.y - 0.04]); }
                    next(self, Flight::Shake);
                }
            }
            Flight::Shake => {
                let b = &mut self.deer.all[i].body;
                b.pitch = 0.14 * (40.0 * t).sin() * (1.0 - k(0.8));
                b.air = 0.0;
                if t >= 0.8 {
                    b.pitch = 0.0;
                    let s = &mut self.deer.all[i];
                    s.plan = DPlan::Look { until: now + 2.5 }; // as if nothing happened
                }
            }
        }
    }

    // roadmap: what next, at home. Far off in the hills: mostly grazing,
    // a look about, a short walk. Near: grazing most, a walk, a browse when
    // a standing pine is near enough (across and in depth, on the stage),
    // a look about. A walk goes up to WANDER from itself (a herd deer's from
    // the herd's middle, so they keep together), kept on the screen and the
    // stage's depth (the far ones on their ridge).
    fn next_calm(&mut self, i: usize) {
        let now = self.now;
        {
            let b = &mut self.deer.all[i].body; // whatever game it was at, it's itself again
            b.legs_do = crate::deer::Legs::Gait;
            b.pitch = 0.0;
            b.air = 0.0;
        }
        let (at, far, flock) = (self.deer.all[i].body.at, self.deer.all[i].body.far, self.deer.all[i].flock);
        // its own yard's games, now and then (a near one): a pile to crunch, a crater to dig, a partner to spar, a pronk
        if !far && self.yard == crate::scene::Yard::Reindeer && self.rng.unit() < GAMES {
            let g = self.rng.unit();
            let pile = self.snowballs.piles.iter().filter(|p| p.has_balls() && (p.x - at.x).abs() < SNACK_NEAR && (p.z - at.y).abs() < 2.0
                && p.z >= Z_NEAR && !self.deer.all.iter().any(|d| matches!(d.plan, DPlan::Snack { pile, .. } if pile == p.id)))
                .min_by(|p, q| (p.x - at.x).abs().total_cmp(&(q.x - at.x).abs())).map(|p| p.id);
            let me = self.deer.all[i].body.id;
            let partner = self.deer.all.iter().filter(|d| d.body.id != me && !d.body.far && d.leave_at.is_some()
                && matches!(d.plan, DPlan::Graze { .. } | DPlan::Look { .. } | DPlan::Walk)
                && (d.body.at.x - at.x).abs() < SPAR_NEAR && (d.body.at.y - at.y).abs() < 1.5).map(|d| d.body.id).next();
            if g < 0.35 && pile.is_some() {
                self.deer.all[i].plan = DPlan::Snack { pile: pile.unwrap(), bite: None };
                return;
            } else if g < 0.62 {
                let dir = self.deer.all[i].body.dir;
                let h = self.deer.all[i].body.h;
                let spot = Vec2::new(at.x + dir * 0.72 * h, at.y); // just in front: where its muzzle will go
                self.deer.all[i].plan = DPlan::Crater { at: spot, dug: now + DIG_FOR, until: now + DIG_FOR + CRATER_EAT.0 + (CRATER_EAT.1 - CRATER_EAT.0) * self.rng.unit() };
                self.deer.all[i].rack_cd = 0.3;
                return;
            } else if g < 0.85 && partner.is_some() {
                self.start_bout(me, partner.unwrap());
                return;
            } else if g >= 0.85 {
                let n = PRONKS.0 + self.rng.below((PRONKS.1 - PRONKS.0 + 1) as u32) as u8;
                self.deer.all[i].plan = DPlan::Pronk { left: n, next: now + 0.2 };
                return;
            }
        }
        let r = self.rng.unit();
        let (graze, walk, browse) = if far { (0.7, 0.85, 0.85) } else { (0.45, 0.7, 0.88) };
        let pine = if far || r < walk || r >= browse { None } else {
            self.grove.pines.iter().filter(|p| p.up && p.burn.is_none() && p.z >= Z_NEAR && p.z <= Z_FAR + 0.5
                && (p.x - at.x).abs() < BROWSE_NEAR.0 && (p.z - at.y).abs() < BROWSE_NEAR.1
                && (p.x - self.cam.x).abs() < 0.85 * self.cam.half_width_at(p.z, self.aspect)
                && !self.deer.all.iter().any(|d| matches!(d.plan, DPlan::Browse { pine, .. } if pine == p.id)))
                .min_by(|p, q| (p.x - at.x).abs().total_cmp(&(q.x - at.x).abs())).map(|p| p.id)
        };
        let span = |a: (f32, f32), u: f32| a.0 + (a.1 - a.0) * u;
        let plan = if r < graze { self.tally.grazes += 1; DPlan::Graze { until: now + span(GRAZE_FOR, self.rng.unit()) } }
            else if r < walk { DPlan::Walk }
            else if let Some(pine) = pine { DPlan::Browse { pine, until: None } }
            else if r < browse { DPlan::Walk }
            else { DPlan::Look { until: now + span(LOOK_FOR, self.rng.unit()) } };
        if plan == DPlan::Walk {
            let from = if flock != 0 {
                let mates: Vec<Vec2> = self.deer.all.iter().filter(|d| d.flock == flock).map(|d| d.body.at).collect();
                mates.iter().fold(Vec2::new(0.0, 0.0), |a, p| a.add(*p)).scale(1.0 / mates.len() as f32)
            } else { at };
            let hw = self.cam.half_width_at(at.y, self.aspect);
            let x = (from.x + WANDER * self.rng.signed()).clamp(self.cam.x - 0.8 * hw, self.cam.x + 0.8 * hw);
            let z = if far { (at.y + 0.6 * self.rng.signed()).clamp(FAR_Z.0, FAR_Z.1) } else { (at.y + 1.4 * self.rng.signed()).clamp(Z_NEAR + 0.3, Z_FAR - 0.2) };
            self.deer.all[i].aim = Some(Vec2::new(x, z));
        }
        self.deer.all[i].plan = plan;
    }

    // roadmap: the stomping (user, session 3: "the number of stomps it does
    // should equal the number of people hit, so the second elf gets two
    // stomps and the third three"). Stopped, head low over its victim, a
    // short hard bounce (Deer::stomp) every STOMP_GAP; as each comes down
    // (STOMP after it starts) the victim jolts: an elf flinches, hurts and
    // stays down STOMP_DOWN longer; a penguin stays on its back longer; a
    // puff of snow either way. A victim gone (got up, carried off) ends it
    // early. Done, it does as it always did after a yard sale: racks, or a
    // herd deer mostly thunders on.
    fn stomping(&mut self, i: usize, on: Victim, left: u8, next: f32, land: Option<f32>) {
        let now = self.now;
        let mut land = land;
        // one coming down now: the victim takes it
        if land.is_some_and(|t| now >= t) {
            land = None;
            let at = match on {
                Victim::Elf(id) => self.elves.iter_mut().find(|e| e.id == id && e.down()).map(|e| {
                    e.flinch = 1.0;
                    e.feeling = appraise(e.feeling, &e.temper, Event { bang: 0.7, good: -0.5 }, Role::Victim);
                    if let Plan::Down { until, .. } = &mut e.plan { *until += STOMP_DOWN; }
                    e.p.at
                }),
                Victim::Penguin(id) => self.penguins.iter_mut().find(|p| p.body.id == id && p.body.knocked > 0.0).map(|p| {
                    p.body.knocked += STOMP_DOWN;
                    p.body.at
                }),
            };
            if let Some(at) = at {
                let base = self.ground.height(at.x, at.y);
                self.snowballs.splat([at.x, base + 0.05, at.y]);
                self.tally.stomps += 1;
            }
        }
        let victim_there = match on {
            Victim::Elf(id) => self.elves.iter().any(|e| e.id == id && e.down()),
            Victim::Penguin(id) => self.penguins.iter().any(|p| p.body.id == id && p.body.knocked > 0.0),
        };
        if now >= next && left > 0 && victim_there {
            self.deer.all[i].body.stomp();
            self.deer.all[i].plan = DPlan::Stomp { on, left: left - 1, next: now + STOMP_GAP, land: Some(now + crate::deer::STOMP) };
            return;
        }
        if now < next || land.is_some() {
            self.deer.all[i].plan = DPlan::Stomp { on, left, next, land };
            return;
        }
        let herd = self.deer.all[i].herd;
        let rack = !herd || self.rng.unit() < HERD_RACKS;
        let s = &mut self.deer.all[i];
        if rack { s.plan = DPlan::Rack { until: now + RACK_FOR }; s.rack_cd = 0.8; } else { s.plan = DPlan::Run; s.cool = 1.0; }
    }

    // roadmap: a ski-hill yard sale. Everything the elf has on flies ahead
    // of the deer (forward, up, a little either way); it goes down akimbo.
    // An elf surfing a penguin goes down off it.
    fn yard_sale_elf(&mut self, j: usize, dir: f32) {
        let at = self.elves[j].p.at;
        let base = self.ground.height(at.x, at.y);
        for g in self.elves[j].p.worn.strip() {
            let v = [dir * (0.6 + 1.2 * self.rng.unit()), 1.2 + 1.2 * self.rng.unit(), 0.6 * self.rng.signed()];
            self.launch(What::Garment(g), [at.x, base + 0.5, at.y], v);
        }
        let secs = DOWN_FOR.0 + (DOWN_FOR.1 - DOWN_FOR.0) * self.rng.unit();
        self.knock_down(j, dir, secs);
        // sent sprawling a little ahead and toward us, so we see it land (not under the deer)
        let p = &mut self.elves[j].p;
        p.at = Vec2::new(p.at.x + dir * 0.35, (p.at.y - 0.35).max(Z_NEAR - 0.2));
        self.tally.deer_hits += 1;
        self.tally.elves_run_down += 1;
    }

    fn yard_sale_penguin(&mut self, j: usize, dir: f32) {
        let now = self.now;
        let (at, pid) = (self.penguins[j].body.at, self.penguins[j].body.id);
        let base = self.ground.height(at.x, at.y);
        let things = self.penguins[j].body.strip_all();
        let baubles = std::mem::take(&mut self.penguins[j].body.hoard);
        for g in things {
            let v = [dir * (1.0 + 1.6 * self.rng.unit()), 1.0 + 1.2 * self.rng.unit(), 0.5 * self.rng.signed()];
            self.launch(What::Garment(g), [at.x, base + 0.3, at.y], v);
        }
        for _ in 0..baubles {
            let c = [[0.58, 0.14, 0.06], [0.58, 0.29, 0.26], [0.1, 0.3, 0.5], [0.55, 0.42, 0.08]][self.rng.below(4) as usize];
            let v = [dir * (0.8 + 1.4 * self.rng.unit()), 1.0 + self.rng.unit(), 0.5 * self.rng.signed()];
            self.launch(What::Bauble(c), [at.x, base + 0.3, at.y], v);
        }
        let p = &mut self.penguins[j];
        p.body.knocked = crate::penguin::KNOCKED;
        p.body.tilt = 0.0;
        p.body.tilt_to = 0.0;
        p.plan = PPlan::Loiter { until: now + crate::penguin::KNOCKED + 0.5 };
        // a rider goes down off it (not a friend of wildlife: under the Great Bear it keeps its seat)
        if let Some(r) = self.elves.iter().position(|e| matches!(e.plan, Plan::Ride { mount, on: true, .. } if mount == pid) && !(e.design.safe || self.friends)) {
            self.tally.elves_run_down += 1;
            let secs = DOWN_FOR.0 + (DOWN_FOR.1 - DOWN_FOR.0) * self.rng.unit();
            self.knock_down(r, dir, secs);
        }
        self.tally.deer_hits += 1;
    }

    // roadmap: racking up: of the things lying still within reach of its
    // muzzle that it has room for (a mitten or hat on a free tine, a scarf if
    // its neck's bare), the nearest goes on. A hat it racks may be set to blow
    // off a few seconds on.
    fn rack_one(&mut self, i: usize) {
        let m = self.deer.all[i].body.muzzle();
        let mz = Vec2::new(m[0], m[2]);
        // a carrot in reach: eaten, and off it goes soon after
        if let Some(b) = self.gifts.all.iter_mut().find(|b| b.opened.is_some() && !b.taken && matches!(b.inside, crate::giftbox::Inside::Carrot) && b.at.sub(mz).len() < 0.6 * RACK_REACH) {
            b.taken = true;
            self.tally.carrots += 1;
            self.deer.all[i].plan = DPlan::Rack { until: self.now + 1.5 };
            self.deer.all[i].rack_cd = RACK_EVERY;
            return;
        }
        let pick = self.loose.iter().enumerate()
            .filter(|(_, l)| !l.flying && Vec2::new(l.at[0], l.at[2]).sub(mz).len() < RACK_REACH)
            .filter(|(_, l)| matches!(&l.what, What::Garment(g) if self.deer.all[i].body.wants(g.kind)))
            .min_by(|a, b| Vec2::new(a.1.at[0], a.1.at[2]).sub(mz).len().total_cmp(&Vec2::new(b.1.at[0], b.1.at[2]).sub(mz).len()))
            .map(|(k, _)| k);
        self.deer.all[i].rack_cd = RACK_EVERY;
        let Some(k) = pick else { return };
        let l = self.loose.remove(k);
        if let What::Garment(g) = l.what {
            let hat = g.kind == Kind::Hat;
            if self.deer.all[i].body.worn.put_on(g).is_ok() {
                self.tally.racked += 1;
                if hat && self.deer.all[i].hat_blow.is_none() && self.rng.unit() < HAT_BLOWS {
                    self.deer.all[i].hat_blow = Some(self.now + 2.0 + 6.0 * self.rng.unit());
                }
            }
        }
    }

    // roadmap: a hat blows off a deer's rack: off a tine, onto the wind,
    // tumbling back the way the deer came. If its owner is about and free
    // (or chasing that deer), it goes for it.
    fn blow_hat(&mut self, i: usize) {
        let d = &mut self.deer.all[i].body;
        let Some(place) = d.worn.spots.iter().find(|s| s.item.as_ref().is_some_and(|g| g.kind == Kind::Hat)).map(|s| s.place) else { return };
        let Some(g) = d.worn.take(place) else { return };
        let (at, lift, h, dir) = (d.at, d.lift, d.h, d.dir);
        let owner = g.owner;
        let v = [-dir * 0.6 + 1.4 * self.wind, 1.1, 0.3 * self.rng.signed()];
        self.launch(What::Garment(g), [at.x, lift + 1.4 * h, at.y], v);
        let item = self.loose.last().map(|l| l.id);
        self.tally.hats_blown += 1;
        if let (Some(item), Some(j)) = (item, self.elves.iter().position(|e| e.p.owns.as_ref().map(|o| o.1) == Some(owner))) {
            let e = &self.elves[j];
            let free = matches!(e.plan, Plan::Wander { .. } | Plan::Idle { .. } | Plan::ChaseDeer { .. });
            if free && e.p.worn.get(Place::Head).is_none() { self.elves[j].plan = Plan::Fetch { item }; }
        }
    }

    /// Where an elf's lost hat is: lying in the snow (a loose id), or on a deer (its id).
    fn find_hat(&self, owner: Owner) -> (Option<u64>, Option<u64>) {
        let loose = self.loose.iter().find(|l| matches!(&l.what, What::Garment(g) if g.kind == Kind::Hat && g.owner == owner)).map(|l| l.id);
        let deer = self.deer.all.iter().find(|s| s.body.worn.spots.iter().any(|sp| sp.item.as_ref().is_some_and(|g| g.kind == Kind::Hat && g.owner == owner))).map(|s| s.body.id);
        (loose, deer)
    }

    // roadmap: up from the snow. Its hat gone (user: "elves with lost hat
    // almost always give chase to get the hat"): off the snow if it's lying
    // there, else after the deer wearing it. Otherwise it wanders on (and
    // picks up the rest of its yard sale as it would any of its things).
    pub(super) fn get_up(&mut self, i: usize) {
        let id = self.elves[i].id;
        // roadmap: how it takes it. A roll, tipped by temperament: a volatile
        // elf (swing) is likelier sore or shaken, a steady one likelier
        // thrilled; sore is furious in a prickly sort (unkindly), sulking in
        // a soft one. The look is set strongly and settles home as feelings do.
        {
            use crate::feeling::looks;
            let t = self.elves[i].temper;
            let tip = ((t.swing - 0.9) * 0.25).clamp(-0.15, 0.15);
            let r = self.rng.unit();
            let look = if r < THRILLED - tip { Some(looks::DELIGHTED) }
                else if r < THRILLED + SORE { Some(if t.kindly < 0.0 { looks::FURIOUS } else { looks::SULKING }) }
                else if r < THRILLED + SORE + SHAKEN + tip { Some(looks::FRIGHTENED) }
                else { None };
            if let Some(l) = look {
                let e = &mut self.elves[i];
                e.feeling = e.feeling.lerp(l, 0.9);
                self.tally.reactions[match l { x if x.p > 0.0 => 0, x if x.d > 0.0 => 1, x if x.a < 0.0 => 2, _ => 3 }] += 1;
            }
        }
        let lost_hat = self.elves[i].p.owns.as_ref().is_some_and(|(w, _)| w.hat.is_some()) && self.elves[i].p.worn.get(Place::Head).is_none();
        if lost_hat && self.rng.unit() < HAT_CHASE {
            let owner = self.elves[i].p.owns.as_ref().unwrap().1;
            match self.find_hat(owner) {
                (Some(item), _) => { self.elves[i].plan = Plan::Fetch { item }; return; }
                (None, Some(deer)) => { self.elves[i].plan = Plan::ChaseDeer { deer, since: self.now }; self.tally.hat_chases += 1; return; }
                _ => {}
            }
        }
        let to = self.random_spot(Some(id));
        self.elves[i].plan = Plan::Wander { to };
    }

    // roadmap: after a deer for its hat. It catches only a deer that has
    // stopped (racking or sniffing) or ambles; within GRAB_BACK it takes its
    // hat off the tine and puts it on. If the hat blows off meanwhile, it
    // goes for it in the snow; the deer gone (or too long), it gives up.
    pub(super) fn chase_deer(&mut self, i: usize, deer: u64, since: f32) {
        let now = self.now;
        let at = self.elves[i].p.at;
        let id = self.elves[i].id;
        let Some(owner) = self.elves[i].p.owns.as_ref().map(|o| o.1) else { return };
        let give_up = |g: &mut Green| { let to = g.random_spot(Some(id)); g.elves[i].plan = Plan::Wander { to }; };
        match self.deer.all.iter().position(|s| s.body.id == deer) {
            None => {
                if let (Some(item), _) = self.find_hat(owner) { self.elves[i].plan = Plan::Fetch { item }; } else { give_up(self); }
            }
            Some(k) => {
                let hat_at = self.deer.all[k].body.worn.spots.iter().find(|s| s.item.as_ref().is_some_and(|g| g.kind == Kind::Hat && g.owner == owner)).map(|s| s.place);
                match hat_at {
                    None => { if let (Some(item), _) = self.find_hat(owner) { self.elves[i].plan = Plan::Fetch { item }; } else { give_up(self); } }
                    Some(place) => {
                        if self.deer.all[k].body.at.sub(at).len() < GRAB_BACK {
                            if let Some(g) = self.deer.all[k].body.worn.take(place) {
                                if let Err(g) = self.elves[i].p.worn.put_on(g) { self.one_too_many(i, g); }
                                self.tally.hats_back += 1;
                                let e = &mut self.elves[i];
                                e.feeling = appraise(e.feeling, &e.temper, Event { bang: 0.5, good: 0.8 }, Role::Victim);
                            }
                            give_up(self);
                        } else if now - since > CHASE_DEER_FOR { give_up(self); }
                    }
                }
            }
        }
    }

    
#[cfg(test)]
    pub(super) fn deer_spawn_for_test(&mut self, dir: f32, z: f32) { self.deer_spawn(false, dir, Some(z), 0.0, false); }
    #[cfg(test)]
    pub(super) fn deer_far_for_test(&mut self, dir: f32, k: usize) {
        let z = FAR_Z.0 + (FAR_Z.1 - FAR_Z.0) * ((k as f32 * 0.618).fract());
        self.deer_spawn(true, dir, Some(z), 0.8 * k as f32, true);
    }
    #[cfg(test)]
    pub(super) fn deer_herd_for_test(&mut self, dir: f32, k: usize) {
        let z = Z_NEAR + 0.4 + (Z_FAR - Z_NEAR - 1.0) * ((k as f32 * 0.618).fract());
        self.deer_spawn(false, dir, Some(z), 0.55 * k as f32, true);
    }
}

impl Green {
    // roadmap: the deer yard's games, once a frame (their yard only).
    // Craters fill back in with snow over CRATER_LIFE. Flying season: it
    // comes round every FLY_EVERY; while it's on, one at a time, each near
    // deer at home (not mid-game) has its go, FLY_GAP apart: it picks the
    // way toward higher ground (or any way), aims a run up a few lengths off,
    // and goes; the rest at home turn to watch while it's up. The season ends
    // when everyone near has had a go, or SEASON_FOR is up. Then the bouts.
    pub(super) fn tend_deer_games(&mut self, dt: f32) {
        let now = self.now;
        self.deer.craters.retain(|c| now - c.born < c.life() && c.fading.is_none_or(|f| now - f < CRATER_FADE));
        self.tend_melts(dt);
        if self.yard != crate::scene::Yard::Reindeer { return; }
        self.tend_aviator(dt);
        self.tend_bouts(dt);
    }

    // roadmap: the yard's aviator, once a frame (their yard only). The part:
    // a near deer at home, a resident (not passing through, not off in the
    // hills; a herd's last), takes it on: its stay made endless, the white
    // scarf tied on. Its round, about eight minutes, so a ten-minute stop on
    // the tour sees it all: FIRST_GO in, the prelude (a long run of careful
    // pogo hops uphill: intentions), then a go every GO_GAP, each way in turn
    // (pendulums, rotors, the drone, the goggles), and between each, as soon
    // as it's itself again, a deer thing: dig (it always finds carrots), a
    // pine to browse, a snowball pile to crunch. It keeps to the middle of the
    // view: drifted past 0.6 of the half-width (the camera pans on), it walks
    // back in. After the goggles it's up in the hills (it went into the far
    // peak); itself again there, it comes back in from a wing, goggles off,
    // and the round starts over. While it's up, the near deer turn to watch.
    fn tend_aviator(&mut self, dt: f32) {
        let now = self.now;
        self.tend_ferry(dt); // (a muskox mid-ferry carries on, whatever its passenger's up to)
        let calm = |d: &Stag| matches!(d.plan, DPlan::Graze { .. } | DPlan::Look { .. } | DPlan::Walk);
        let Some(j) = self.deer.aviator.and_then(|a| self.deer.all.iter().position(|d| d.body.id == a)) else {
            let pick = (0..self.deer.all.len()).filter(|&k| { let d = &self.deer.all[k]; !d.body.far && d.leave_at.is_some() && calm(d) })
                .min_by_key(|&k| self.deer.all[k].flock != 0); // a single first, else one of a herd
            if let Some(k) = pick {
                let s = &mut self.deer.all[k];
                s.leave_at = Some(f32::INFINITY);
                let _ = s.body.worn.put_on(aviator_scarf());
                s.body.goggles = true;
                self.deer.aviator = Some(s.body.id);
                self.deer.stage = 0;
                self.deer.next_go = FIRST_GO;
                self.deer.chore_due = false;
                self.tally.seasons += 1; // (an aviator taken on: a new round)
            }
            return;
        };
        let (at, far) = (self.deer.all[j].body.at, self.deer.all[j].body.far);
        let is_calm = calm(&self.deer.all[j]);
        // back from the far peak: a kind muskox brings it in from the right, on its back (user, session 3: the deer
        // "in a 'im flying, I'm really flying' pose... perhaps not quite realizing it landed on a kind muskox"),
        // and the round starts over (the pogo zoomies first: no chore in between)
        if far {
            self.deer.next_go -= dt;
            if is_calm && self.deer.next_go <= 0.0 && self.guests.ferry.is_none() {
                let id = self.deer.all[j].body.id;
                self.start_ferry(id);
                self.deer.stage = 0;
                self.deer.next_go = FIRST_GO + 10.0;
                self.deer.chore_due = false;
                self.tally.returns += 1;
            }
            return;
        }
        // in the middle of the view, mostly
        let hw = self.cam.half_width_at(at.y, self.aspect);
        if is_calm && (at.x - self.cam.x).abs() > 0.6 * hw && self.deer.all[j].aim.is_none_or(|a| (a.x - self.cam.x).abs() > 0.5 * hw) {
            let x = self.cam.x + 0.3 * hw * self.rng.signed();
            self.deer.all[j].aim = Some(Vec2::new(x, at.y));
            self.deer.all[j].plan = DPlan::Walk;
            return;
        }
        // a deer thing between goes
        if is_calm && self.deer.chore_due {
            self.deer.chore_due = false;
            let turn = self.deer.chore_turn;
            self.deer.chore_turn = (turn + 1) % 3;
            self.aviator_chore(j, turn);
            return;
        }
        // the goes
        let flying = self.deer.all.iter().position(|d| matches!(d.plan, DPlan::Fly { .. }));
        self.deer.next_go -= dt;
        if flying.is_none() && self.deer.next_go <= 0.0 && is_calm {
            match self.deer.stage {
                0 => self.pogo(j),
                k => self.take_off(j, WAYS[(k as usize - 1) % 4]),
            }
            self.deer.stage = (self.deer.stage + 1) % 5;
            // (after the goggles: this long up in the hills, then it walks back in and the round starts over)
            self.deer.next_go = if self.deer.stage == 0 { HILLS_FOR } else { GO_GAP.0 + (GO_GAP.1 - GO_GAP.0) * self.rng.unit() };
            self.deer.chore_due = true;
        } else if let Some(f) = flying {
            // the rest turn to watch while it's up
            let (fx, up) = (self.deer.all[f].body.at.x, matches!(self.deer.all[f].plan, DPlan::Fly { stage: Flight::Up | Flight::Hover | Flight::Falter | Flight::Swoop | Flight::Smack | Flight::Fall, .. }));
            if up {
                for k in 0..self.deer.all.len() {
                    let d = &mut self.deer.all[k];
                    if k != f && !d.body.far && matches!(d.plan, DPlan::Graze { .. } | DPlan::Walk) {
                        d.body.dir = if fx > d.body.at.x { 1.0 } else { -1.0 };
                        d.aim = None;
                        d.plan = DPlan::Look { until: now + 3.0 };
                    }
                }
            }
        }
    }

    /// The prelude: facing the way the snow climbs (kept on the screen), a long careful run of pogo hops.
    fn pogo(&mut self, j: usize) {
        let at = self.deer.all[j].body.at;
        let hw = self.cam.half_width_at(at.y, self.aspect);
        let rise = |side: f32| self.ground.height(at.x + side * 3.0, at.y) - self.ground.height(at.x, at.y);
        let side = if rise(1.0) > rise(-1.0) { 1.0 } else { -1.0 };
        let side = if (at.x - self.cam.x).abs() > 0.3 * hw { (self.cam.x - at.x).signum() } else { side };
        let s = &mut self.deer.all[j];
        s.body.dir = side;
        s.aim = None;
        s.plan = DPlan::Pronk { left: POGO_HOPS, next: self.now + 0.3 };
        self.tally.pogos += 1;
    }

    /// A deer thing between goes: 0 a dig (carrots, always, for this one), 1 a pine to browse, 2 a snowball pile;
    /// whatever isn't to hand, a graze.
    fn aviator_chore(&mut self, j: usize, turn: u8) {
        let now = self.now;
        let at = self.deer.all[j].body.at;
        let (cam, aspect) = (self.cam, self.aspect);
        let plan = match turn {
            0 => {
                let (dir, h) = (self.deer.all[j].body.dir, self.deer.all[j].body.h);
                self.deer.all[j].rack_cd = 0.3;
                Some(DPlan::Crater { at: Vec2::new(at.x + dir * 0.72 * h, at.y), dug: now + DIG_FOR, until: now + DIG_FOR + CRATER_EAT.1 })
            }
            1 => self.grove.pines.iter().filter(|p| p.up && p.burn.is_none() && p.z >= Z_NEAR && p.z <= Z_FAR + 0.5
                    && (p.x - at.x).abs() < 2.0 * BROWSE_NEAR.0 && (p.z - at.y).abs() < 2.0 * BROWSE_NEAR.1
                    && (p.x - cam.x).abs() < 0.7 * cam.half_width_at(p.z, aspect))
                .min_by(|p, q| (p.x - at.x).abs().total_cmp(&(q.x - at.x).abs())).map(|p| DPlan::Browse { pine: p.id, until: None }),
            _ => self.snowballs.piles.iter().filter(|p| p.has_balls() && p.z >= Z_NEAR && (p.x - at.x).abs() < 2.0 * SNACK_NEAR && (p.z - at.y).abs() < 3.0
                    && (p.x - cam.x).abs() < 0.7 * cam.half_width_at(p.z, aspect))
                .min_by(|p, q| (p.x - at.x).abs().total_cmp(&(q.x - at.x).abs())).map(|p| DPlan::Snack { pile: p.id, bite: None }),
        };
        self.deer.all[j].plan = plan.unwrap_or(DPlan::Graze { until: now + 20.0 });
        self.tally.aviator_chores += 1;
    }

    // roadmap: a drone's swoop. Off ahead of it: the nearest standing pine
    // two to eight across in the way it faces (and not too deep or shallow
    // from it), struck at a third of its height just in front of the trunk;
    // or, none, the hillside: five or so ahead and three up the slope, struck
    // a little above the snow. The curve is a quadratic: its bend well above
    // both ends and off to the camera's side of the line, so the swoop
    // climbs, banks round toward us and comes down onto it. Its length goes
    // with the distance at SWOOP_PACE (never under 1.6 s).
    fn plan_swoop(&mut self, i: usize) {
        let b = &self.deer.all[i].body;
        let (at, dir, h) = (b.at, b.dir, b.h);
        let y0 = b.lift + b.air * h;
        let pine = self.grove.pines.iter()
            .filter(|p| p.up && p.burn.is_none() && !p.downed)
            .filter(|p| { let ahead = dir * (p.x - at.x); ahead > 2.0 && ahead < 8.0 && (p.z - at.y).abs() < 3.0 })
            .min_by(|a, b| (a.x - at.x).abs().total_cmp(&(b.x - at.x).abs()))
            .map(|p| (p.id, [p.x - dir * 0.25, p.base + 0.35 * p.h, p.z - 0.15]));
        let (pine, to) = match pine {
            Some((id, to)) => (Some(id), to),
            None => {
                let (x, z) = (at.x + dir * (4.5 + 1.5 * self.rng.unit()), (at.y + 3.0).min(Z_FAR + 2.0));
                (None, [x, self.ground.height(x, z) + 0.45 * h, z])
            }
        };
        let from = [at.x, y0, at.y];
        let mid = [0.5 * (from[0] + to[0]), from[1].max(to[1]) + 1.6 * h, 0.5 * (from[2] + to[2]) - 1.2];
        let dist = ((to[0] - from[0]).powi(2) + (to[2] - from[2]).powi(2)).sqrt();
        self.deer.all[i].swoop = Some(Swoop { from, bend: mid, to, len: (dist / SWOOP_PACE).max(1.6), pine, peak: false });
    }

    // roadmap: the goggled go. Off ahead to the high places of the far ridge
    // (PEAK_Z deep): the highest of a few spots five to nine across in the way
    // it faces, struck a little above the snow; the bend well above both, so it
    // climbs and climbs, shrinking into the distance, before it goes in. Its
    // length goes with the distance, a little slower than the drone's swoop.
    fn plan_peak(&mut self, i: usize) {
        let b = &self.deer.all[i].body;
        let (at, dir, h) = (b.at, b.dir, b.h);
        let y0 = b.lift + b.air * h;
        let z = PEAK_Z.0 + (PEAK_Z.1 - PEAK_Z.0) * self.rng.unit();
        let x = (0..5).map(|k| at.x + dir * (5.0 + k as f32)).max_by(|a, b| self.ground.height(*a, z).total_cmp(&self.ground.height(*b, z))).unwrap_or(at.x);
        let to = [x, self.ground.height(x, z) + 0.5 * h, z];
        let from = [at.x, y0, at.y];
        let bend = [0.5 * (from[0] + to[0]), from[1].max(to[1]) + 3.0 * h, 0.4 * from[2] + 0.6 * to[2]];
        let dist = ((to[0] - from[0]).powi(2) + (to[2] - from[2]).powi(2)).sqrt();
        self.deer.all[i].swoop = Some(Swoop { from, bend, to, len: (dist / (0.8 * SWOOP_PACE)).clamp(2.5, 5.0), pine: None, peak: true });
    }

    fn take_off(&mut self, j: usize, way: Way) {
        let now = self.now;
        let at = self.deer.all[j].body.at;
        let hw = self.cam.half_width_at(at.y, self.aspect);
        // a run up toward the rise (whichever way the snow climbs more), kept on the screen
        let rise = |side: f32| self.ground.height(at.x + side * 3.5, at.y) - self.ground.height(at.x, at.y);
        let side = if rise(1.0) > rise(-1.0) { 1.0 } else { -1.0 };
        // (off the middle, it goes toward it: a go carries it several lengths on, and it should land in view)
        let side = if (at.x - self.cam.x).abs() > 0.15 * hw { (self.cam.x - at.x).signum() } else { side };
        let x = (at.x + side * 3.0).clamp(self.cam.x - 0.8 * hw, self.cam.x + 0.8 * hw);
        let high = FLY_HIGH.0 + (FLY_HIGH.1 - FLY_HIGH.0) * self.rng.unit();
        let id = self.deer.all[j].body.id;
        let s = &mut self.deer.all[j];
        s.body.dir = side;
        s.aim = Some(Vec2::new(x, at.y));
        s.game = high;
        let _ = id;
        s.way = way;
        s.body.goggles = true; // the aviator's, on for good (user, session 3: "leave the aviator goggles on the whole time")
        s.tries = s.tries.saturating_add(1);
        s.swoop = None;
        self.tally.ways[(s.tries as usize + 3) % 4] += 1;
        s.plan = DPlan::Fly { stage: Flight::RunUp, since: now };
        self.tally.flights += 1;
    }

    // roadmap: two deer sparring. They come to face each other at a
    // middle point, a length and a bit apart. Each round of SPAR_BEAT: back
    // off a step, heads lowering; a lunge in, heads right down; the clack
    // (a puff of snow off the antlers, both jolted); then a shove, the pair
    // drifting together one way or the other. After its rounds one gives way
    // (turns, trots off a little and goes back to grazing) and the other
    // looks about. Either gone (left the yard): it's over, the other carries on.
    fn start_bout(&mut self, a: u64, b: u64) {
        let now = self.now;
        let pa = self.deer.all.iter().find(|d| d.body.id == a).map(|d| d.body.at);
        let pb = self.deer.all.iter().find(|d| d.body.id == b).map(|d| d.body.at);
        let (Some(pa), Some(pb)) = (pa, pb) else { return };
        let id = self.deer.next_id;
        self.deer.next_id += 1;
        let mid = pa.add(pb).scale(0.5);
        let rounds = SPAR_ROUNDS.0 + self.rng.below((SPAR_ROUNDS.1 - SPAR_ROUNDS.0 + 1) as u32) as u8;
        self.deer.bouts.push(Bout { id, a, b, mid, since: now, clacks: rounds, push: 0.0, clacked: false });
        for d in self.deer.all.iter_mut().filter(|d| d.body.id == a || d.body.id == b) { d.plan = DPlan::Spar { bout: id }; d.aim = None; }
        self.tally.spars += 1;
    }

    fn tend_bouts(&mut self, dt: f32) {
        let now = self.now;
        let mut done: Vec<(u64, u64, u64)> = Vec::new();
        for k in 0..self.deer.bouts.len() {
            let (bid, a, b) = (self.deer.bouts[k].id, self.deer.bouts[k].a, self.deer.bouts[k].b);
            let ia = self.deer.all.iter().position(|d| d.body.id == a && d.plan == DPlan::Spar { bout: bid });
            let ib = self.deer.all.iter().position(|d| d.body.id == b && d.plan == DPlan::Spar { bout: bid });
            let (Some(ia), Some(ib)) = (ia, ib) else { done.push((bid, a, b)); continue };
            let h = 0.5 * (self.deer.all[ia].body.h + self.deer.all[ib].body.h);
            let t = now - self.deer.bouts[k].since;
            let meet = 2.0; // seconds to come face to face
            let (gap, nod) = if t < meet { (1.5 * h, 0.3) } else {
                let c = ((t - meet) / SPAR_BEAT).fract() * SPAR_BEAT;
                if c < 0.7 { (1.4 * h, 0.5) } else if c < 0.95 { (0.98 * h, 0.82) } else { (1.02 * h, 0.8) }
            };
            if t >= meet {
                let c = ((t - meet) / SPAR_BEAT).fract() * SPAR_BEAT;
                let bt = &mut self.deer.bouts[k];
                if c >= 0.95 && !bt.clacked {
                    bt.clacked = true;
                    bt.clacks = bt.clacks.saturating_sub(1);
                    bt.push = if self.rng.unit() < 0.5 { 1.0 } else { -1.0 };
                    let m = bt.mid;
                    let y = self.ground.height(m.x, m.y) + 1.0 * h;
                    self.snowballs.splat([m.x, y, m.y - 0.05]);
                    for idx in [ia, ib] { self.deer.all[idx].body.pitch = -0.12; }
                    self.tally.clacks += 1;
                } else if c < 0.95 { bt.clacked = false; }
                if c >= 0.95 { bt.mid.x += bt.push * 0.3 * dt; } // the shove: both drift together
                if bt.clacks == 0 && c < 0.1 { done.push((bid, a, b)); }
            }
            let mid = self.deer.bouts[k].mid;
            for (idx, side) in [(ia, -1.0f32), (ib, 1.0)] {
                let d = &mut self.deer.all[idx].body;
                let target = Vec2::new(mid.x + side * 0.5 * gap, mid.y);
                d.dir = -side; // facing the other
                let step = 2.0 * dt;
                d.at.x += (target.x - d.at.x).clamp(-step, step);
                d.at.y += (target.y - d.at.y).clamp(-0.6 * dt, 0.6 * dt);
                d.nod_to = nod;
                d.pitch *= (1.0 - 6.0 * dt).max(0.0); // the clack's jolt settles
            }
        }
        for (bid, a, b) in done {
            self.deer.bouts.retain(|bt| bt.id != bid);
            let loser = if self.rng.unit() < 0.5 { a } else { b };
            for id in [a, b] {
                let Some(i) = self.deer.all.iter().position(|d| d.body.id == id && d.plan == DPlan::Spar { bout: bid }) else { continue };
                self.deer.all[i].body.pitch = 0.0;
                if id == loser {
                    // gives way: turns and trots a little off, then grazes as if it meant to
                    let at = self.deer.all[i].body.at;
                    let away = -self.deer.all[i].body.dir;
                    let hw = self.cam.half_width_at(at.y, self.aspect);
                    let x = (at.x + away * 1.8).clamp(self.cam.x - 0.8 * hw, self.cam.x + 0.8 * hw);
                    let s = &mut self.deer.all[i];
                    s.body.dir = away;
                    s.aim = Some(Vec2::new(x, at.y));
                    s.plan = DPlan::Walk;
                } else {
                    self.deer.all[i].plan = DPlan::Look { until: now + 3.5 };
                }
            }
        }
    }

    // roadmap: a crater dug to the green: a dark rim of thrown-up snow, the
    // green inside (moss and lichen) with a few tufts, filling back in with
    // snow over its life (the green fading into the snow's colour).
    pub(super) fn draw_crater(&self, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, c: &Crater) {
        let base = self.ground.height(c.x, c.z);
        let (Some(p), Some(q)) = (self.cam.project(c.x, base, c.z), self.cam.project(c.x, base + 1.0, c.z)) else { return };
        let u = (q.y - p.y).abs();
        let age = ((self.now - c.born) / c.life()).clamp(0.0, 1.0);
        // a deer's dig fills steadily; a melt stays open, the snow closing over it only in its last quarter
        let fill = if c.melt { crate::draw::smoothstep(0.75, 1.0, age) } else { age };
        let hz = crate::ground::haze(c.z) * 0.9;
        let far = crate::ground::far_snow();
        let tint = |rgb: [f32; 3], a: f32| [rgb[0] * (1.0 - hz) + far[0] * hz, rgb[1] * (1.0 - hz) + far[1] * hz, rgb[2] * (1.0 - hz) + far[2] * hz, a];
        let snow = [0.42, 0.46, 0.55];
        let mix = |g: [f32; 3]| [g[0] + (snow[0] - g[0]) * fill, g[1] + (snow[1] - g[1]) * fill, g[2] + (snow[2] - g[2]) * fill];
        let disc = |geo: &mut VertexBuffers<GpuVertex, u32>, at: Vec2, rx: f32, ry: f32, col: [f32; 4]| {
            let ring: Vec<Vec2> = (0..16).map(|k| { let a = k as f32 / 16.0 * std::f32::consts::TAU; Vec2::new(at.x + rx * a.cos(), at.y + ry * a.sin()) }).collect();
            crate::puppet::band(geo, aspect, &ring, col);
        };
        let a = (1.0 - crate::draw::smoothstep(0.85, 1.0, fill)) * c.fading.map_or(1.0, |f| 1.0 - ((self.now - f) / CRATER_FADE).clamp(0.0, 1.0));
        if c.melt { disc(geo, p, 0.44 * u, 0.09 * u, tint([0.36, 0.40, 0.49], a)); } // melted: a wet, sunken edge, no rim
        else { disc(geo, p, 0.5 * u, 0.11 * u, tint([0.30, 0.33, 0.42], a)); } // the thrown-up rim, in shadow
        disc(geo, p.add(Vec2::new(0.0, 0.008 * u)), 0.38 * u, 0.075 * u, tint(mix([0.16, 0.27, 0.13]), a)); // the green
        // a carrot patch: each standing up out of the green, a hair off the ground (as the gift box's carrot stands)
        let n = c.carrots as usize;
        for k in 0..n {
            let x = p.x + (k as f32 - 0.5 * (n as f32 - 1.0)) * 0.13 * u + 0.015 * u * ((c.born + 3.0 * k as f32) * 5.3).sin();
            // (its orange shoulders out of the green, the tip still down in the frozen ground; counter-clockwise, as band fills)
            let foot = Vec2::new(x, p.y - 0.01 * u);
            let top = foot.add(Vec2::new(0.0, 0.11 * u));
            crate::puppet::band(geo, aspect, &[foot, top.add(Vec2::new(0.03 * u, 0.0)), top.add(Vec2::new(0.022 * u, 0.012 * u)), top.add(Vec2::new(-0.022 * u, 0.012 * u)), top.add(Vec2::new(-0.03 * u, 0.0))], tint([0.58, 0.28, 0.04], a));
            for (dx, h) in [(-0.02, 0.055), (0.0, 0.075), (0.02, 0.055)] {
                disc(geo, top.add(Vec2::new(dx * u, 0.01 * u + 0.5 * h * u)), 0.011 * u, 0.5 * h * u, tint([0.06, 0.34, 0.08], a));
            }
        }
        for k in 0..5 { // tufts
            let x = (k as f32 - 2.0) * 0.12 * u + 0.02 * u * ((c.born + k as f32) * 7.1).sin();
            let r = p.add(Vec2::new(x, 0.0));
            disc(geo, r.add(Vec2::new(0.0, 0.012 * u)), 0.025 * u, 0.018 * u, tint(mix([0.24, 0.36, 0.16]), a));
        }
    }
}

impl Green {
    // roadmap: the warm's lichen holes. Warm, and any yard but the sky's
    // (the aurora's land is a far peak: they'd never read there), up to
    // MELTS patches in view melted through, one every MELT_EVERY: somewhere on the
    // stage in view, clear of the pines' feet and of each other. Each fills
    // back in over MELT_LIFE; turned cold, no new ones open and the old ones
    // fill in as they would. A rolling ball buries them like any lichen.
    pub(super) fn tend_melts(&mut self, dt: f32) {
        if self.temp != crate::scene::temp::WARM || self.yard == crate::scene::Yard::Aurora { return; }
        // a few in view (the camera drifts on and leaves the old ones behind: those live out their time unseen)
        let (cam, aspect) = (self.cam, self.aspect);
        let seen = self.deer.craters.iter().filter(|c| c.melt && (c.x - cam.x).abs() < cam.half_width_at(c.z, aspect) + 0.5).count();
        if seen >= MELTS || self.deer.craters.iter().filter(|c| c.melt).count() >= 3 * MELTS { return; }
        self.deer.next_melt -= dt;
        if self.deer.next_melt > 0.0 { return; }
        self.deer.next_melt = MELT_EVERY.0 + (MELT_EVERY.1 - MELT_EVERY.0) * self.rng.unit();
        for _ in 0..8 { // a few tries for a clear spot
            let z = Z_NEAR + 0.6 + (Z_FAR - Z_NEAR - 1.0) * self.rng.unit();
            let hw = self.cam.half_width_at(z, self.aspect);
            let x = self.cam.x + 0.8 * hw * self.rng.signed();
            let clear = !self.grove.pines.iter().any(|p| p.up && (p.x - x).abs() < 0.9 && (p.z - z).abs() < 0.6)
                && !self.deer.craters.iter().any(|c| (c.x - x).abs() < 1.2 && (c.z - z).abs() < 0.8);
            if clear {
                self.deer.craters.push(Crater { x, z, born: self.now, fading: None, melt: true, carrots: 0 });
                self.tally.melts += 1;
                return;
            }
        }
    }
}
