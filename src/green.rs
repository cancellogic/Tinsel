// green — the village green, in winter: a crowd of elves (3..12, the PULP
// crowd knob) wandering the ridges under the slow pan, pairing off to chat,
// standing about, wandering on. Your cast comes first; strangers fill in.
// Elves live several minutes, then wander off; someone new turns up.
//
// No animals, items or mischief yet: this is the stage the gags will play
// on. Everything an elf does reads from its silhouette (the 32-pixel test):
// walking, turning to face a friend, a talker's waving arm, shivering.

use crate::camera::{Camera, Pan};
use crate::design::ElfDesign;
use crate::draw::{GpuVertex, VertexBuffers};
use crate::feeling::{appraise, settle, Event, Pad, Role, Temperament};
use crate::gait::{elf_pose, facing, Gait, How, Walker};
use crate::ground::{Bump, Ground};
use crate::pine::Grove;
use crate::barrel::Barrels;
use crate::snowball::{Ball, Snowballs};
use crate::penguin::{Penguin, LIE};
use crate::loose::{Loose, What};
use crate::wear::{Kind, Place};

/// What a penguin is up to.
#[derive(Clone, Copy, Debug, PartialEq)]
enum PPlan {
    Arrive { to: Vec2 },          // belly-skiing down into the glade
    Loiter { until: f32 },
    Mill { to: Vec2 },            // a little waddle about
    Grab { item: u64 },           // loot in the snow
    Snatch { elf: u64 },          // off an elf, from behind
    Ridden { rider: u64, after: u64 }, // an elf's on its back, steering it after a thief
    Flee { to: Vec2 },            // away with it, on its belly
    Leave { to: Vec2 },           // off stage with the haul
    Hide { to: Vec2 },            // ...or slipping off behind a pine
    Yoink { since: f32, side: f32 }, // overstayed: a candy-cane crook from the wings hauls it off (side: which wing)
    Eaten { since: f32 },         // a snow-bear it knocked the head off came alive (behind the bear; it fades)
    March { drill: u64, slot: u8 }, // on parade in its own yard (green_drill.rs): its place in a 3x3 block
    Fight { battle: u64 },        // after parade, a snowball battle: its place in the line (green_drill.rs)
}

/// A penguin's snowball carries this mark on its thrower (so it can't hit itself, and an elf's id never matches it).
const PEN_THROWN: u64 = 1 << 50;

struct Pen { body: Penguin, plan: PPlan, age: f32, stay: f32, away: f32, linger: bool, anchor: Vec2, still: f32 } // anchor, still: the watchdog (where it last budged from, and how long since) // linger: a pesky gang's (stays, fire or no) // away: seconds out of view, unchased

/// Counts of the little disasters, for tests and curiosity.
#[derive(Clone, Copy, Debug, Default)]
pub struct Tally { pub leaps: u32, pub bear_visits: u32, pub mauls: u32, pub bear_fed: u32, pub bear_snubs: u32, pub scratches: u32, pub toppled: u32, pub bear_spooked_penguins: u32, pub boxes: u32, pub boxes_gone: u32, pub opened: u32, pub regifted: u32, pub unboxed: [u32; 8], pub sleds: u32, pub bands: u32, pub joined: u32, pub winced: u32, pub penguins_cringed: u32, pub hearts: u32, pub carrots: u32, pub reactions: [u32; 4], pub saw_it_coming: u32, pub lingering: u32, pub relifts: u32, pub herd_hits: u32, pub deer: u32, pub herds: u32, pub deer_hits: u32, pub stomps: u32, pub racked: u32, pub hats_blown: u32, pub hats_back: u32, pub hat_chases: u32, pub sniffs: u32, pub bowled: u32, pub home: u32, pub hid: u32, pub yoinked: u32, pub shaken: u32, pub rides: u32, pub gangs: u32, pub grabbed: u32, pub stolen: u32, pub chases: u32, pub won_back: u32, pub scarves_let_go: u32, pub gifts: u32, pub coal: u32, pub stoked: u32, pub unsnagged: u32, pub came: [u32; 3], pub went: [u32; 4], pub throws: u32, pub hits: u32, pub knocked: u32, pub volleys: u32, pub kicks: u32, pub pickups: u32, pub fetched: u32, pub mittens_slipped: u32, pub scarves_taken: u32, pub garlands: u32, pub cloaked_entries: u32, pub bears_alive: u32, pub smooches: u32, pub ambushes: u32, pub snowbears_built: u32, pub snowbears_scattered: u32, pub deer_eaten: u32, pub heads_knocked: u32, pub pygmalions: u32, pub penguins_eaten: u32, pub offerings: u32, pub bears_born: u32, pub bears_retired: u32, pub left_in_pines: u32, pub bear_dressed: u32, pub popped_back: u32, pub hauled: u32, pub burnt: u32, pub unstuck: u32, pub bears_unstuck: u32, pub pens_unstuck: u32, pub heads_dropped: u32, pub gave_up: u32, pub recalled: u32, pub rugs: u32, pub yoricks: u32, pub bears_wept: u32, pub grazes: u32, pub browses: u32, pub tugs: u32, pub walked_off: u32, pub bolted: u32, pub drills: u32, pub drill_legs: u32, pub drill_turns: u32, pub broke_ranks: u32, pub fell_in_late: u32, pub nuzzles: u32, pub hunts: u32, pub hunts_caught: u32, pub hunts_escaped: u32, pub den_tears: u32, pub elf_snubs: u32, pub startled: u32, pub den_out: u32, pub den_in: u32, pub den_rugs: u32, pub elf_visits: u32, pub elves_crooked: u32, pub ghosts: u32, pub ghost_spells: u32, pub snowfolk: u32, pub elves_run_down: u32,
    pub snacks: u32, pub crunches: u32, pub craters: u32, pub spars: u32, pub clacks: u32, pub pronks: u32, pub seasons: u32, pub flights: u32, pub crashes: u32,
    pub battles: u32, pub pen_volleys: u32, pub melees: u32, pub pen_throws: u32, pub pen_hits: u32, pub straggler_shots: u32, pub rejoined: u32,
    pub foxes: u32, pub pounces: u32, pub muskox_bands: u32, pub worry_rings: u32, pub musk_tosses: u32, pub musk_hits: u32, pub musk_shuffles: u32, pub ring_gave_ground: u32,
    pub ways: [u32; 4], pub tree_smacks: u32, pub hill_smacks: u32,
    pub avalanches: u32, pub slide_balls: u32, pub patches_buried: u32, pub patches_faded: u32, pub melts: u32,
    pub carrot_patches: u32, pub carrots_crunched: u32, pub boxes_burnt: u32, pub peak_smacks: u32, pub slides_set_off: u32,
    pub pogos: u32, pub returns: u32, pub aviator_chores: u32, pub rescues: u32,
    pub lemmings: u32, pub lemmings_eaten: u32, pub fox_dashes: u32, pub fox_stares: u32 }
use crate::pantin::{show_yaw, wrap, ARM_L, ARM_R};
#[path = "green_deer.rs"]
mod green_deer;
use green_deer::Deers;
#[path = "green_sign.rs"]
mod green_sign;
#[path = "green_snowfolk.rs"]
mod green_snowfolk;
use green_snowfolk::SnowFolk;
#[path = "green_ghost.rs"]
mod green_ghost;
use green_ghost::Ghosts;
#[path = "green_slide.rs"]
mod green_slide;
use green_slide::Slides;
#[path = "green_guests.rs"]
mod green_guests;
use green_guests::Guests;
#[path = "green_drill.rs"]
mod green_drill;
use green_drill::Drills;
#[path = "green_gifts.rs"]
mod green_gifts;
use green_gifts::Gifts;
#[path = "green_band.rs"]
mod green_band;
use green_band::Band;
#[path = "green_bear.rs"]
mod green_bear;
use green_bear::Bears;
use crate::puppet::Puppet;
use crate::scene::{horizon, Prefs, Scene, Snowfall, Yard};
use std::{cell::RefCell, rc::Rc};
use crate::livery::{PinePart, Species};
use crate::sim::{Rng, Vec2};

const ZOOM_HOME: f32 = 1.0 / 8.0;
const Z_NEAR: f32 = 1.5;        // the stage's depth band: nearest an elf wanders (feet near the screen's foot at zoom 1)...
const Z_FAR: f32 = 8.0;         // ...and farthest (a third the size, up the slope)
const STEPS_PER_S: f32 = 1.8;
const STEP_LEN: f32 = 0.30;
const TURN_RATE: f32 = 3.5;
const FADE_LEN: f32 = 1.0;      // world units walked while fading in or out at the edges
const EDGE_PAD: f32 = 0.6;      // off stage: this far past the screen's edge
const EDGE_MAX: f32 = 7.0;      // ...but never farther than this from the middle (zoomed out)
const LOST: f32 = 1.8;          // past this many half-widths from the middle, an elf is lost to the pan
const CHAT_RANGE: f32 = 2.4;    // elves this close may strike up a chat...
const CHAT_CHANCE: f32 = 0.12;  // ...with this chance a second (scaled by how sociable)
const CHAT_GAP: f32 = 0.34;     // half the distance between two chatting elves
const HUDDLE_GAP: f32 = 0.30;   // ...and two conspiring up front (0.25 overlapped them, big as they are there)
const PRIVATE: f32 = 0.3;       // share of chats held as a private huddle near the front of the stage
const OPEN_UP: f32 = 0.96;      // chatting, they cheat out to the viewer: three-quarters toward each other (55 deg), not profile
const ONE_AWAY: f32 = 0.10;     // user: one chatter turned away is a 1-in-10 thing...
const BOTH_AWAY: f32 = 0.05;    // ...both, 1 in 20
// how elves come and go (user: like real animals: out from behind a tree, or in from off stage;
// fades break the charm, so only the off-stage edges ever fade)
const FROM_TREE: f32 = 0.45;    // share of newcomers who step out from behind a pine (when one can hide them)
const TURN_IN: f32 = 0.15;      // ...who turn in from paper-thin where they stand (the rest walk on from an edge)
const TURN_IN_CAST: f32 = 0.35; // ...regulars turn in more often
const TO_TREE: f32 = 0.45;      // share of leavers on screen who slip behind a pine
const TURN_OUT: f32 = 0.15;     // ...who turn out where they stand
const MITTEN_SLIP: f32 = 0.12;  // reaching up to hang a bauble, a bad decorator's mitten slips off (x (1-skill)^1.5)
const SCARF_GUST: f32 = 0.3;    // a gust stronger than this may take a scarf (the strongest tenth of moments at an elf)...
const SCARF_DRAWN: (f32, f32, f32) = (3.0, 1.5, 0.6); // a flying scarf is drawn to a pine this far downwind, this near in depth, this strongly (1/s)
const SCARF_TAKE: f32 = 0.08;   // ...this readily (per second, per unit of wind over the line): about one scarf in five minutes across eight elves
const STUMBLE: f32 = 0.16;      // walkers this close to something on the snow kick it or pick it up
const PICK_BAUBLE: [f32; 2] = [0.15, 0.6]; // pocketing a bauble rather than kicking it: hopeless .. expert (plus)
const FETCH_RANGE: f32 = 8.0;   // an elf goes after its own things lying this close
// the odd snowball (user: they "seem a bit too diligent and charming")
const SNOWBALL_RATE: f32 = 0.0015; // a free elf takes the notion this readily (per second, x mischief, x a pile's nearness)
const PILE_NEAR: f32 = 4.0;     // a pile this close puts the idea in its head...
const PILE_BOOST: f32 = 4.0;    // ...this many times more readily
const THROW_RANGE: f32 = 7.0;   // targets within this
const SCOOP_PILE: f32 = 0.7;    // seconds to take a ball from a pile...
const SCOOP_BARE: f32 = 1.5;    // ...or to pack one from the snow
const WINDUP: f32 = 0.6;
const FOLLOW: f32 = 0.6;
const HIT_R: f32 = 0.3;         // a ball this close to an elf's middle hits it
const RETALIATE: f32 = 0.4;     // a hit elf throws back this often (more if it's not the kindly sort)...
const VOLLEYS: u8 = 3;          // ...but a fight stops after this many throws
// penguins (user: interlopers "up to no good and better at collection than our hapless elves";
// a gang over the mountain top, belly-skiing down; never more than four; shy of fire)
const PENGUINS_MAX: usize = 4;
// the yards (YARDS_PLAN.md): how each species comes into its own yard, and into the bears' as a snack
const PENGUIN_YARD_PACE: f32 = 0.15;  // gangs this much sooner at home...
const PENGUIN_YARD_ROOM: usize = 9;   // ...while no more than this many are already about (a drill's nine, plus a gang)...
const PENGUIN_YARD_MAX: usize = 13;   // ...up to this many at once
pub(crate) const PREY_PACE: f32 = 4.0; // a penguin gang or a deer wanders into the bears' den this much more rarely than onto the green
const GANG_EVERY: (f32, f32) = (60.0, 150.0);  // seconds between gangs with no fire on screen...
const GANG_EVERY_EDGE: f32 = 4.0;               // ...this many times longer with one at the edge (none at all with one centre stage)
const FIRE_CENTRE: f32 = 0.45;                  // a barrel this near the middle (share of the half-width) is centre stage
const SLIDE: f32 = 2.0;                         // belly-skiing speed (world units/s)...
const WADDLE: f32 = 0.45;                       // ...and waddling
const SLIDE_OVER: f32 = 2.5;                    // farther than this, a penguin slides rather than waddles
// a belly-down penguin is powered: it swoops (weaving about its line), coasts faster downhill,
// and pushes on uphill slower than an elf walks (an elf: about 0.54 a second)
const UPHILL: f32 = 0.38;                       // its slowest, pushing up a steep slope
const GRADE_K: f32 = 4.0;                       // speed lost (x cruise) per unit of climb per unit run
const SWOOP: f32 = 0.55;                        // how far its heading weaves from its line (radians)...
const SWOOP_HZ: f32 = 0.16;                     // ...and how slowly
const GLIDE_TURN: f32 = 2.2;                    // how fast it can turn, out in the open (radians/s)
// exits (user: "a penguin can stay for up to 7 minutes and then they slip away... the long
// term survivors should get an ending yoink"): most leave on their own long before
const PENGUIN_MAX: f32 = 420.0;
const LINGER_CLEAR: f32 = 2.2;                  // a lingerer keeps this far from a barrel, wherever it's going
const LINGER_GANGS: f32 = 1.0 / 3.0;            // this share of gangs linger (fire or no)...
const LINGER_STAY: (f32, f32) = (300.0, 560.0); // ...this long: about half outstay PENGUIN_MAX and meet the crook                 // seconds on stage before the crook comes for it
const GONE_HOME: f32 = 4.0;                     // out of view (and unchased) this long: it's gone home
const HIDE_EXIT: f32 = 0.5;                     // leaving, it slips behind a pine this often (when one's near)
const HOOK_IN: f32 = 0.7;                       // the crook's reach in from the wings (s)...
const YANK: f32 = 9.0;                          // ...then the haul off (world units/s, at full pull)
const RIDE_SHED: f32 = 0.5;                     // a ridden penguin shakes loose one of its own things about this often (/s)
const WARY: f32 = 1.6;                          // a hunted thief slides off from any elf this near
const PENGUIN_STAY: (f32, f32) = (90.0, 200.0); // seconds before it leaves with its haul
const LOOT_RANGE: f32 = 8.0;                    // it spots loot this far off...
const SNATCH_RANGE: f32 = 6.0;                  // ...and a mark this far
// a robbed elf's chase (user: "a cold elf that just lost a item is a motivated elf... a warm or content
// elf might be lazy... a cold elf likely mounts a nearby bystander penguin and rides to victory")
const CHASE_LAZY: f32 = 0.15;                   // a warm or content elf gives chase this rarely...
const CHASE_COLD: f32 = 0.9;                    // ...a cold one (its loss is the cold) nearly always
const RIDE_NEAR: f32 = 3.0;                     // a bystander penguin this near can be ridden...
const RIDE_CHANCE: f32 = 0.85;                  // ...and usually is, by a chasing elf
const RIDE_SPEED: f32 = 1.35;                   // a ridden penguin out-slides any thief (x SLIDE)
const CHASE_FOR: f32 = 8.0;                     // on foot it gives up soon: the chase favours the penguin
const RIDE_FOR: f32 = 14.0;
const SPOOK: f32 = 1.0;                         // a thief with a chaser this close slides off again
const BARREL_CLEAR: f32 = 1.6;  // no burn barrel within this of a near pine
const WARM_HOLD: f32 = 120.0;   // user: a fire-warmed elf stays warm two minutes...
const WARM_FADE: f32 = 30.0;    // ...then the warmth fades over this (seconds)
const GARLAND_WANTED: f32 = 0.5; // user: lost scarves shouldn't always come back: half the owners give up
const GIFT_URGE: f32 = 0.15;    // an elf with a gift pocketed gives it this readily (x kindliness; user: "fairly common")...
const GIFT_RANGE: f32 = 8.0;    // ...one within this far
const GIFT_ANYONE: f32 = 0.4;   // ...to anyone near when nobody's cold (surplus scarves blow into trees; spare mittens wait for animals)
const GIFT_GOOD: f32 = 0.7;     // the box holds what was missing; otherwise coal ("for warmth... obviously")
const UNSNAG_RANGE: f32 = 8.0;  // an owner goes after its scarf in a pine this close...
const UNSNAG_URGE: f32 = 0.03;  // ...this readily (per second: usually within a minute or so)
const COLD_ENOUGH: f32 = 0.25;  // an elf this cold goes to warm up at a barrel...
const FIRE_RANGE: f32 = 9.0;    // ...one within this far
const WARM_NEAR: f32 = 0.9;     // the heat reaches this far round a barrel
const WARM_MIN: f32 = 12.0;     // it stays at least this long (seconds)...
const WARM_MAX: f32 = 50.0;     // ...and at most this
const WARM_COOL: f32 = 30.0;    // before it goes again
const FLIP_RATE: f32 = 1.3;     // how fast an elf turns in or out (thin per second)
const LIFE: (f32, f32) = (360.0, 840.0); // seconds on stage: 6..14 minutes
const NEAR_FLAKES: f32 = 0.45;
const DECO_CHANCE: f32 = 0.2;   // a free elf takes up decorating with this chance a second (scaled by diligence)
const DECO_RANGE: f32 = 7.0;    // ...a pine within this far
const DECO_AGAIN: f32 = 0.7;    // after a bauble, chance it hangs another on the same pine
const BRUSH_SPEED: f32 = 0.15;  // moving at least this (world units a second) to brush a pine
const BRUSH_REACH: f32 = 0.22;  // feet this near a trunk across (plus a little per unit of the pine's height)...
const BRUSH_DEPTH: f32 = 0.25;  // ...and this near in depth: brushing past it
const PEN_STALL: f32 = 5.0;     // a penguin's watchdog
const STALL: f32 = 6.0;         // the watchdog: trying to get somewhere without budging this long, an actor gives up on it
const RAISE: f32 = 0.8;         // a decorator's arm: this far above level (rad), out to the side, clear of its hat and hair
const NO_GAIN: f32 = 12.0;      // ...and moving but getting no nearer (by GAIN) this long, likewise (jostled round a spot)
const GAIN: f32 = 0.1;
const STRAY: f32 = 30.0;        // out of view this long, not leaving, not making for the stage: called back
const WINDED: f32 = 60.0;       // seconds to get over hauling a pine to the fire (user: "really... about three days... but i did add a one minute rule")
const REACH: f32 = 1.0;         // overhead reach, x the elf's height (paper arms stretch; magic over physics)...
const HOP: f32 = 0.3;           // ...and a hop gains this much more (world units)
const REACH_TIME: f32 = 1.8;    // seconds: pull a bauble out, up, hang it, arm down
const CLIMB_WILL: f32 = 0.5;    // with nothing in reach, chance an elf climbs (its strings lift it: it's a puppet)
const RISE: f32 = 0.45;         // world units a second up the strings...
const DROP: f32 = 1.6;          // ...and back down to the snow
const STAR_AFTER: usize = 8;    // a pine with this many baubles wants its star...
const STAR_EARLY: f32 = 0.12;   // ...though now and then someone tops a barer one (they're bad at this)

// snowbanks to wander over (they repeat along the land, like the runway's)
const BANKS: [Bump; 2] = [
    Bump { x: 1.2, z: 5.0, rx: 0.55, rz: 0.45, h: 0.22, every: 6.0 },
    Bump { x: -2.3, z: 3.6, rx: 0.8, rz: 0.4, h: 0.14, every: 9.5 },
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Plan {
    Crook { since: f32, side: f32 }, // overstayed in the bears' yard: the candy-cane crook from the wings hauls it off (green_den.rs)
    Wander { to: Vec2 },
    Idle { until: f32 },
    Meet { with: u64, at: Vec2, since: f32 },
    Chat { with: u64, until: f32 },
    Leave { to: Vec2 },
    /// Turn out of the world where it stands: paper-thin, then gone.
    TurnOut,
    /// Slip behind a pine (to a spot it wholly hides) and be gone.
    Hide { to: Vec2 },
    /// Throw a snowball at `target`: walk to `at` (a pile, or where it stands), scoop, wind up, throw.
    Throw { target: u64, pile: Option<u64>, at: Vec2, since: Option<f32>, thrown: bool, volley: u8 },
    /// After a penguin that robbed it (since: when the chase began).
    Chase { penguin: u64, since: f32 },
    /// Hop on a bystander penguin (mount) and ride it after the thief; `on` once aboard.
    Ride { mount: u64, thief: u64, since: f32, on: bool },
    /// Bring a boxed gift to a cold elf (since: when they met).
    Give { target: u64, since: Option<f32> },
    /// Carry a gift's coal to a burn barrel and throw it on (since: when it got there).
    Stoke { barrel: u64, at: Vec2, since: Option<f32> },
    /// Climb a pine on its strings and take its own scarf back off the garland.
    Unsnag { tree: u64, stand: Vec2, since: Option<f32>, done: bool, climb: f32 },
    /// Warm up at a burn barrel: walk to a spot round it, stand facing the fire (since: when it got there).
    Warm { barrel: u64, at: Vec2, since: Option<f32> },
    /// Go and get its own thing back off the snow (a loose item's id).
    Fetch { item: u64 },
    /// Hang a bauble: walk to `stand` before the pine, then reach (since: when the reach began).
    /// `climb`: how far the strings lift it (0: it reaches from the snow). Slot pine::STAR is the top.
    Decorate { tree: u64, slot: u8, stand: Vec2, since: Option<f32>, placed: bool, climb: f32 },
    /// Bowled over (a deer): flat on the snow, akimbo, then up again (side: which way it fell).
    Down { since: f32, until: f32, side: f32 },
    /// After the deer wearing its hat (since: when it set off).
    ChaseDeer { deer: u64, since: f32 },
    /// Set a gift box under a pine (a new one, or a fruitcake carried off to re-gift).
    PlaceBox { tree: u64, at: Vec2, since: Option<f32>, regift: Option<u64>, offer: bool }, // offer: honey or fish, wrapped, for the bear
    /// Open a gift box (since: when its flaps popped).
    OpenBox { gift: u64, since: Option<f32> },
    /// Snug in an empty box (and maybe sledding down the slope in it).
    BoxSit { gift: u64, until: f32, sled: bool },
    /// Playing (badly): its instrument, whose band it's in, till when.
    Play { horn: crate::giftbox::Horn, lead: u64, until: f32 },
    /// Behind the bear (we never see it). Gone when the bear's done.
    Eaten { since: f32 },
    /// Poor Yorick: fetch a snow-bear's head (since: None), then hold it out and speak, take the applause, bow.
    Yorick { head: u64, since: Option<f32>, stage: Vec2 }, // stage: where it steps downstage to, once it has the head
    /// Watching a Yorick (its actor): attentive through the speech, clapping at the end.
    Audience { actor: u64 },
    /// Drag a bear's red skirt like a rug and lay it under a pine (user: "the red maul mark gets moved like a rug by an elf to skirt a tree").
    Rug { skirt: u64, tree: u64, grip: bool },
    /// Drag a flattened pine to a burn barrel: to its foot, then (`grip`) off to the fire with it.
    Haul { tree: u64, barrel: u64, grip: bool },
    /// Drag an opened, empty gift box to a burn barrel (user, session 3): to it, then (`grip`) off to the fire.
    Kindle { gift: u64, barrel: u64, grip: bool },
}

/// Something carried in both hands.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Carry { Gift([f32; 3]), Coal }

/// A decorator's reach in progress (session 3): the hand it reaches with
/// (true: left); the swing it adds to the pose to hold the arm out; how far
/// it has floated on its strings to meet the slot; and how far its limp arm
/// hangs short of where it's aimed (learnt while the arm is still), with
/// last frame's aim and swing to learn it from.
#[derive(Clone, Copy, Debug)]
struct Reach { left: bool, add: f32, float: f32, sag: f32, last_aim: f32, last_swing: f32 }

impl Elf {
    /// On its way out (walking off, or turning out).
    fn leaving(&self) -> bool { matches!(self.plan, Plan::Leave { .. } | Plan::TurnOut | Plan::Hide { .. } | Plan::Eaten { .. } | Plan::Crook { .. }) }
    /// Flat on the snow.
    fn down(&self) -> bool { matches!(self.plan, Plan::Down { .. }) }
}

struct Elf {
    id: u64,
    design: ElfDesign,
    cast: bool,          // one of the user's cast (a stranger otherwise)
    p: Puppet,
    walker: Walker,
    gait: Gait,
    temper: Temperament,
    feeling: Pad,
    plan: Plan,
    walk: f32,           // 0 standing .. 1 walking, eased
    age: f32,
    life: f32,
    chat_cool: f32,      // seconds before it's up for another chat
    look: Option<u64>,   // who it's watching while it stands about
    talking: bool,
    turn_at: f32,        // when the talk passes to the other one
    fading_in: bool,
    hoist: f32,          // how far its strings have it off the snow (climbing a pine)
    warm_cool: f32,      // seconds before it'll go to a fire again
    flinch: f32,         // seconds left of flinching from a hit
    warm_until: f32,     // a fire's warmth holds till then (then fades)
    pocket: u8,          // baubles picked up off the snow: gift-box magic, one day
    carry: Option<Carry>, // what's in its hands
    glare: Option<(u64, f32)>, // glaring at whoever hit it, until then
    chat_yaw: Option<f32>, // chatting: the way it stands (cheated out to us, or now and then away)
    bauble: [f32; 3],    // the colour it's pulling out now (its own colours: the coat's, or gold and silver)
    anchor: Vec2,        // the watchdog: where it was last seen to make headway...
    still_for: f32,      // ...and how long it's been trying to get somewhere without moving from there
    goal: Vec2,          // the progress watchdog: where it's headed...
    best: f32,           // ...the nearest it's come...
    no_gain: f32,        // ...and how long since it last came nearer
    away: f32,           // seconds out of view (and not leaving)
    reach: Option<Reach>, // decorating: how its arm and body are lining the bauble up with the slot
    winded_until: f32,   // dragged a pine to the fire: stooped and slow till then (user: "a minute long recovery")
}

/// Looking up at the aurora (Green::tilt), graded (user, session 3: "a little more subtle camera motion (less is
/// more with camera motion) tied to aura"): from this activity it begins to lean back, all the way at 1,
const LOOK_UP_FROM: f32 = 0.5;
/// at most this much of the way a second (~40 s the whole way),
const LOOK_UP_RATE: f32 = 0.025;
/// each of its two followers' time constant (s): the camera breathes with the aurora (user: "yes to breathing camera")
const LOOK_UP_EASE: f32 = 8.0;
/// the horizon lowered this far (screen units: with LOOK_UP_BACK, ~35% more sky at the home zoom all the way, kept for
/// spectacular nights; user: "35 for spectacular is ok"),
const LOOK_UP_DIP: f32 = 0.09;
/// and the zoom let out by this share.
const LOOK_UP_BACK: f32 = 0.1;
/// The aurora yard looks up at the sky: its horizon this much lower again (screen units), the ridge along the foot...
const AURORA_YARD_DIP: f32 = 1.75;
/// ...or, with PULP's camera set level (]), only this much: about a third of the screen trees and hills (Dustan,
/// 12-07: it was 85% sky either way).
const AURORA_YARD_DIP_LEVEL: f32 = 1.45;
/// The yard's dip eases to a new setting over about this long (s): the ] key's swing, not a jump.
const YARD_DIP_EASE: f32 = 2.5;
/// The tour's passage: the horizon lowered this much more at the top (screen units: the land and its mountains gone)...
const TRAVEL_DIP: f32 = 5.0;
/// ...over this first (and last) share of the passage.
const TRAVEL_UP: f32 = 0.38;
const AURORA_YARD_TOP: f32 = 92.0; // the aurora yard looks up about to the zenith (degrees at the screen's top; the others ALT_TOP)

pub struct Green {
    shop: std::rc::Rc<crate::livery::PaintShop>, // how every species' parts are finished (the tuner's; livery files)
    marks: std::cell::RefCell<Option<Vec<crate::scene::Mark>>>, // while the Space picker asks: whose triangles are whose (draw_marked)
    brush_prev: std::collections::HashMap<u64, Vec2>, // where each mover was last frame (who's moving, for brushing past pines)
    snow: Snowfall,
    sky_weather: crate::flake::SkyWeather, // looking up: a lull, big paper flakes, or a share of the tiny snow (rolled every 30 s)
    paper: crate::flake::PaperFall,        // the big cut-paper flakes, near the camera
    ground: Ground,
    seed: u64,
    grove: Grove,
    barrels: Barrels,
    snowballs: Snowballs,
    penguins: Vec<Pen>,
    deer: Deers,
    gifts: Gifts,
    band: Band,
    bears: Bears,
    penguin_queue: Vec<(f32, Vec2, Vec2, bool)>, // (when, from up the mountain, to down in the glade, a lingering gang's?)
    next_gang: f32,
    drills: Drills,      // penguins on parade (their yard)
    slides: Slides,      // a mini avalanche now and then (the deer's yard and the penguins'): a dozen balls, a dozen piles
    guests: Guests,      // visitors from the wider north: a muskox band (the penguins' yard), the odd arctic fox (any)
    ghosts: Ghosts,      // puppets in the northern lights (green_ghost.rs)
    snowfolk: SnowFolk,  // an elf walking in the falling snow (green_snowfolk.rs)
    sign: Option<crate::pulp::plaque::Sign>, // the planting sign (PULP's ;), as the main screen has it...
    sign_spot: Option<(u32, Vec2)>,          // ...and where this planting of it stands (its count, its foot)
    elf_visit: (f32, f32), // the bears' yard: the next elf's visit starts, and the current one ends
    next_penguin: u64,
    wind: f32,           // the breeze across the stage (pines sway in it)
    sky: Rc<RefCell<crate::sky::Sky>>, // the night above: zodiac, moon, aurora, clouds (and their light); shared by the yards
    sky_lead: bool,  // this screen steps the sky (the first); the others only look at it
    face: f32,       // which way this screen looks into the shared sky (degrees round from the lead's)
    floor: Option<f32>, // this screen's skyline (smoothed): the aurora hangs from it (each screen its own mountains)
    yard: Yard,      // which yard this is (YARDS_PLAN.md): who lives here
    yard_dip: f32,   // how far the yard lowers the horizon (the aurora yard's sky view), easing after its setting
    elves: Vec<Elf>,
    arrivals: Vec<(f32, Option<ElfDesign>)>, // (when, who: a cast member, or a stranger)
    cast: Vec<ElfDesign>,
    rng: Rng,
    dt: f32,             // this frame's step (for chances a second)
    next_id: u64,
    now: f32,
    cam: Camera,
    pan: Pan,
    zoom: f32,
    pan_ratio: f32,
    strings: bool,
    shine: bool,     // the shine look: baubles gleam now and then
    friends: bool,   // the Great Bear: every elf a friend of wildlife (no hunts of elves, no trampling)
    temp: u8,        // scene::temp: polar frosts the trees, warm softens the acting and the light; normal as ever
    look_up: bool,   // PULP's ]: the camera may look up at a spectacular aurora
    up: f32,         // the look-up's first follower (0..1, at most LOOK_UP_RATE a second)
    up2: f32,        // its second: the tilt itself (two in series breathe: a soft start, no overshoot)
    travel: Option<f32>, // the tour's passage: how far through (0..1), or None
    variety: f32,
    crowd: usize,
    skill: f32,          // 0 hopeless .. 0.25 bad (home: comic) .. 1 expert
    aspect: f32,
    seeded: bool,        // the first crowd is placed on stage, not walked in
    chats: u32,          // how many chats so far (tests and curiosity)
    baubles: u32,        // how many baubles hung so far
    stars: u32,          // and stars
    loose: Vec<Loose>,   // things lying about, or on their way down
    next_loose: u64,
    tally: Tally,        // what happened, for tests and curiosity
}

impl Green {
    pub fn new(aspect: f32, seed: u64) -> Green {
        Green {
            shop: std::rc::Rc::new(crate::livery::PaintShop::stock()),
            marks: std::cell::RefCell::new(None),
            brush_prev: std::collections::HashMap::new(),
            snow: Snowfall::new(aspect, seed), sky_weather: crate::flake::SkyWeather::new(seed), paper: crate::flake::PaperFall::new(seed), ground: Ground::stage(seed, BANKS.to_vec()), seed, grove: Grove::new(seed), barrels: Barrels::new(seed), snowballs: Snowballs::new(seed), penguins: Vec::new(), deer: Deers::new(), gifts: Gifts::new(), band: Band::new(), bears: Bears::new(), penguin_queue: Vec::new(), next_gang: 40.0, drills: Drills::new(), guests: Guests::new(), slides: Slides::new(), ghosts: Ghosts::new(), snowfolk: SnowFolk::new(), sign: None, sign_spot: None, elf_visit: (0.0, 0.0), next_penguin: 1, wind: 0.0, sky: Rc::new(RefCell::new(crate::sky::Sky::new(seed, if cfg!(test) { 9824.12 } else { crate::sky::Sky::days_now() }))), sky_lead: true, face: 0.0, floor: None, yard: Yard::Elves, yard_dip: 0.0,
            elves: Vec::new(), arrivals: Vec::new(), cast: Vec::new(), rng: Rng::new(seed ^ 0x6_12EE), dt: 0.0, next_id: 1, now: 0.0,
            cam: Camera::new(ZOOM_HOME, horizon(0.0)), pan: Pan::new(seed), zoom: 1.0, pan_ratio: 1.0, strings: false, shine: false, friends: false, temp: crate::scene::temp::NORMAL, look_up: true, up: 0.0, up2: 0.0, travel: None,
            variety: 1.0, crowd: 6, skill: 0.25, aspect, seeded: false, chats: 0, baubles: 0, stars: 0, loose: Vec::new(), next_loose: 1, tally: Tally::default(),
        }
    }

    // roadmap: one stage for walking and for arriving (user, session 3: two
    // coal carriers stuck by a low barrel). A walk's target is clamped to the
    // stage's depth; a spot is reached when the elf is within `by` of that
    // same clamped point. Before, walking clamped and arriving didn't, so a
    // spot in front of the stage (a low barrel's) was walked to, stood at,
    // and never reached.
    pub(super) fn on_stage(t: Vec2) -> Vec2 { Vec2::new(t.x, t.y.clamp(Z_NEAR - 0.3, Z_FAR + 0.45)) }
    pub(super) fn reached(at: Vec2, spot: Vec2, by: f32) -> bool { Green::on_stage(spot).sub(at).len() < by }

    /// How high this screen looks: the aurora yard up to about the zenith, the rest the sky's own band.
    fn sky_top(&self) -> f32 {
        let base = if self.yard == Yard::Aurora { AURORA_YARD_TOP } else { crate::sky::ALT_TOP };
        base + (AURORA_YARD_TOP - base).max(0.0) * self.aloft() // on the tour's passage: up toward the zenith
    }

    // roadmap: the tour's passage (user, session 3: "camera pans to sky, clouds
    // & stars move 360 degrees to hint at 'travel', and then camera pans back to
    // earth"). Aloft: 0 on the ground, easing to 1 (the land dropped clean out of
    // sight, the screen all sky) over the first TRAVEL_UP of the passage, held,
    // and easing back down over its last TRAVEL_UP. The yards are swapped while
    // it's held (tour::SWAP_AT). The lead screen turns the sky once round across
    // the whole passage, eased, so it starts and ends at the sky's own slow
    // wheel: at the end a full turn is no turn.
    fn aloft(&self) -> f32 {
        let Some(p) = self.travel else { return 0.0 };
        crate::draw::smoothstep(0.0, TRAVEL_UP, p) * (1.0 - crate::draw::smoothstep(1.0 - TRAVEL_UP, 1.0, p))
    }

    fn wanted(&self) -> usize {
        if self.yard == Yard::Bears && self.now < self.elf_visit.1 { return 1; } // the odd visitor at the den (green_den.rs)
        if self.yard != Yard::Elves { return 0; }
        self.crowd.max(self.cast.len()).min(12)
    }

    /// Half the stage's width at depth z, out to where things come and go.
    fn edge(&self, z: f32) -> f32 { (self.cam.half_width_at(z, self.aspect) + EDGE_PAD).min(EDGE_MAX) }

    fn random_spot(&mut self, avoid: Option<u64>) -> Vec2 {
        // roadmap: somewhere on screen in the depth band, not on top of anyone
        // (a few tries, keeping the roomiest)
        let mut best = (Vec2::new(self.cam.x, 0.5 * (Z_NEAR + Z_FAR)), -1.0);
        for _ in 0..6 {
            let z = Z_NEAR + (Z_FAR - Z_NEAR) * self.rng.unit();
            let half = (self.cam.half_width_at(z, self.aspect) * 0.85).min(EDGE_MAX - 1.0);
            let at = Vec2::new(self.cam.x + half * self.rng.signed(), z);
            let room = self.elves.iter().filter(|e| Some(e.id) != avoid)
                .map(|e| { let t = match e.plan { Plan::Wander { to } | Plan::Leave { to } => to, Plan::Meet { at, .. } => at, _ => e.p.at }; t.sub(at).len().min(e.p.at.sub(at).len()) })
                .fold(f32::MAX, f32::min);
            if room > best.1 { best = (at, room); }
            if room > 1.0 { break; }
        }
        best.0
    }

    // roadmap: an elf joins: a cast member as designed, or a stranger rolled
    // fresh at today's variety. The first crowd stands about on stage already;
    // later ones walk in from just off one edge (the side the camera is
    // drifting toward, more often) and fade in over their first steps.
    fn arrive(&mut self, who: Option<ElfDesign>) {
        let cast = who.is_some();
        let design = who.unwrap_or_else(|| { let s = self.rng.fork(); ElfDesign::roll(s, self.variety) });
        let z = Z_NEAR + (Z_FAR - Z_NEAR) * self.rng.unit();
        let roll = self.rng.unit();
        let hide_h = REACH * design.genome.get(crate::genome::EG::Height); // about its height
        let from_tree = if self.seeded && roll < FROM_TREE { self.hiding_place(hide_h, None) } else { None };
        let turn_in = self.seeded && from_tree.is_none() && roll >= FROM_TREE && roll < FROM_TREE + if cast { TURN_IN_CAST } else { TURN_IN };
        if self.seeded { self.tally.came[if from_tree.is_some() { 0 } else if turn_in { 1 } else { 2 }] += 1; }
        let (at, plan, fade) = if let Some(spot) = from_tree {
            // steps out from behind a pine
            let to = self.random_spot(None);
            (spot, Plan::Wander { to }, 1.0)
        } else if !self.seeded || turn_in {
            // already here, or turning in from paper-thin where it stands
            let at = self.random_spot(None);
            (at, Plan::Idle { until: self.now + 1.5 + 5.0 * self.rng.unit() }, 1.0)
        } else {
            let lead = if self.pan.vel.abs() > 1e-4 { self.pan.vel.signum() } else { 1.0 };
            let side = if self.rng.unit() < 0.7 { lead } else { -lead };
            let at = Vec2::new(self.cam.x + side * self.edge(z), z);
            let to = self.random_spot(None);
            (at, Plan::Wander { to }, 0.0)
        };
        let mut p = design.puppet(at);
        p.fade = fade;
        if turn_in { p.thin = 0.0; }
        p.strings = if self.strings { 1.0 } else { 0.0 };
        p.warm_air = self.temp == crate::scene::temp::WARM;
        p.yaw = 0.3 * self.rng.signed();
        let temper = design.genome.temperament();
        let feeling = temper.rest;
        let gait = design.genome.gait().moody(feeling);
        let life = LIFE.0 + (LIFE.1 - LIFE.0) * self.rng.unit();
        // the first crowd has been here a while already: their lives are staggered
        let age = if self.seeded { 0.0 } else { life * 0.7 * self.rng.unit() };
        let id = self.next_id;
        self.next_id += 1;
        self.elves.push(Elf {
            id, walker: Walker::new(design.seed ^ 0x5_7EB), design, cast, p, gait, temper, feeling, plan, walk: 0.0,
            age, life, chat_cool: 5.0 + 20.0 * self.rng.unit(), look: None, talking: false, turn_at: 0.0, fading_in: fade < 1.0,
            // (pocket: a gift or two brought along)
            hoist: 0.0, warm_cool: 0.0, flinch: 0.0, glare: None, warm_until: 0.0, pocket: (self.rng.unit() * 2.6) as u8, carry: None, chat_yaw: None, bauble: crate::fabric::GOLD, winded_until: 0.0, anchor: Vec2::new(0.0, 0.0), still_for: 0.0, goal: Vec2::new(0.0, 0.0), best: f32::MAX, no_gain: 0.0, away: 0.0, reach: None,
        });
    }

    // roadmap: keep the head count. The cast first: any cast member on stage
    // in PULP but not here (or on the way) is sent for; any here no longer on
    // stage leaves. Then strangers: too few, and one is sent for (staggered,
    // so they don't arrive in a clump); too many, and a stranger who isn't
    // mid-chat wanders off.
    fn keep_count(&mut self) {
        let present = |g: &Green, seed: u64| g.elves.iter().any(|e| e.cast && e.design.seed == seed && !e.leaving())
            || g.arrivals.iter().any(|a| a.1.as_ref().is_some_and(|d| d.seed == seed));
        // the cast play the elves' green only (user, session 3: regulars were turning up in the animal yards):
        // elsewhere none is sent for, and any there leaves
        let home = self.yard == Yard::Elves;
        let missing: Vec<ElfDesign> = if home { self.cast.iter().filter(|d| !present(self, d.seed)).cloned().collect() } else { Vec::new() };
        for d in missing { self.arrivals.push((self.now, Some(d))); }
        let cast_seeds: Vec<u64> = if home { self.cast.iter().map(|d| d.seed).collect() } else { Vec::new() };
        for i in 0..self.elves.len() {
            if self.elves[i].cast && !cast_seeds.contains(&self.elves[i].design.seed) && !self.elves[i].leaving() {
                self.send_off(i);
            }
        }
        let staying = self.elves.iter().filter(|e| !e.leaving()).count() + self.arrivals.len();
        let want = self.wanted();
        if staying < want {
            let gap = if self.seeded { 2.0 + 5.0 * self.rng.unit() } else { 0.0 };
            let last = self.arrivals.iter().map(|a| a.0).fold(self.now, f32::max);
            for k in 0..(want - staying) { self.arrivals.push((last + gap * (k as f32 + 1.0), None)); }
        } else if staying > want {
            // strangers waiting to arrive are simply not sent for
            if let Some(k) = self.arrivals.iter().rposition(|a| a.1.is_none()) { self.arrivals.remove(k); return; }
            if let Some(i) = self.elves.iter().position(|e| !e.cast && !e.leaving() && !matches!(e.plan, Plan::Chat { .. } | Plan::Meet { .. })) {
                self.send_off(i);
            }
        }
    }

    // roadmap: an elf goes. One the viewer can see may turn out where it
    // stands (a benched regular always does: the key press shows at once);
    // otherwise it walks off the nearer edge.
    fn send_off(&mut self, i: usize) {
        let e = &self.elves[i];
        let side = if e.p.at.x >= self.cam.x { 1.0 } else { -1.0 };
        let to = Vec2::new(self.cam.x + side * self.edge(e.p.at.y), e.p.at.y);
        let partner = match e.plan { Plan::Meet { with, .. } | Plan::Chat { with, .. } => Some(with), _ => None };
        let seen = (e.p.at.x - self.cam.x).abs() < self.cam.half_width_at(e.p.at.y, self.aspect) && e.p.fade > 0.99;
        let benched = e.cast && !self.cast.iter().any(|d| d.seed == e.design.seed);
        let roll = self.rng.unit();
        let hide_h = REACH * e.design.genome.get(crate::genome::EG::Height);
        let near = e.p.at;
        let behind = if seen && !benched && roll < TO_TREE { self.hiding_place(hide_h, Some(near)) } else { None };
        let turn_out = seen && behind.is_none() && (benched || (TO_TREE..TO_TREE + TURN_OUT).contains(&roll));
        self.tally.went[if behind.is_some() { 0 } else if turn_out { 1 } else if seen { 2 } else { 3 }] += 1;
        self.elves[i].plan = if let Some(spot) = behind { Plan::Hide { to: spot } } else if turn_out { Plan::TurnOut } else { Plan::Leave { to } };
        self.elves[i].p.held = None;
        self.elves[i].talking = false;
        if let Some(w) = partner { self.part(w); }
    }

    // roadmap: strays (user, session 3: two elves stuck at a fire the pan
    // left behind "drifted off screen"; what happens to them there?). Out of
    // view, an elf keeps its plan; most plans end and send it back to a spot
    // on screen. One out of view STRAY seconds that isn't leaving, and isn't
    // already walking to somewhere in view, drops what it was doing and
    // walks back (what it carried is dropped by think, as on any
    // interruption). Off stage is a wing, not a limbo.
    fn recall_strays(&mut self, dt: f32) {
        for i in 0..self.elves.len() {
            let e = &self.elves[i];
            let half = self.cam.half_width_at(e.p.at.y, self.aspect);
            let out = (e.p.at.x - self.cam.x).abs() > half + 0.3;
            let homeward = matches!(e.plan, Plan::Wander { to } if (to.x - self.cam.x).abs() < half);
            let held = matches!(e.plan, Plan::Down { .. } | Plan::Eaten { .. } | Plan::Ride { on: true, .. });
            if !out || e.leaving() || homeward || held { self.elves[i].away = 0.0; continue; }
            self.elves[i].away += dt;
            if self.elves[i].away > STRAY {
                if let Plan::Meet { with, .. } | Plan::Chat { with, .. } = self.elves[i].plan { self.part(with); }
                let to = self.random_spot(Some(self.elves[i].id));
                let e = &mut self.elves[i];
                e.away = 0.0;
                e.talking = false;
                e.plan = Plan::Wander { to };
                self.tally.recalled += 1;
            }
        }
    }

    /// A spot behind a standing pine in view that wholly hides an elf this tall:
    /// the nearest to `near` (within a short walk) if given, else any (at random).
    fn hiding_place(&mut self, elf_h: f32, near: Option<Vec2>) -> Option<Vec2> {
        let spots: Vec<Vec2> = self.grove.pines.iter()
            .filter(|p| p.z >= Z_NEAR && p.z + 1.0 <= Z_FAR + 1.5 && (p.x - self.cam.x).abs() < 0.85 * self.cam.half_width_at(p.z, self.aspect))
            .filter_map(|p| p.hiding_spot(&self.cam, &self.ground, elf_h))
            .filter(|s| s.y <= Z_FAR + 0.5) // still on the stage
            .filter(|s| near.is_none_or(|n| s.sub(n).len() < 6.0))
            .collect();
        if spots.is_empty() { return None; }
        match near {
            Some(n) => spots.into_iter().min_by(|a, b| a.sub(n).len().total_cmp(&b.sub(n).len())),
            None => Some(spots[(self.rng.unit() * spots.len() as f32) as usize % spots.len()]),
        }
    }

    // roadmap: bowl an elf over: it lets go of whatever it was doing (a chat
    // partner parts; a gift goes back in its pocket via think), feels it, and
    // goes down for `secs`, falling toward `side`.
    fn knock_down(&mut self, i: usize, side: f32, secs: f32) {
        let now = self.now;
        if let Plan::Meet { with, .. } | Plan::Chat { with, .. } = self.elves[i].plan { self.part(with); }
        let e = &mut self.elves[i];
        e.talking = false;
        e.p.held = None;
        e.hoist = 0.0;
        e.flinch = 0.8;
        e.feeling = appraise(e.feeling, &e.temper, Event { bang: 0.9, good: -0.6 }, Role::Victim);
        e.plan = Plan::Down { since: now, until: now + secs, side: if side >= 0.0 { 1.0 } else { -1.0 } };
        self.tally.bowled += 1;
    }

    /// Someone's chat partner went: it carries on wandering.
    fn part(&mut self, id: u64) {
        let Some(j) = self.elves.iter().position(|e| e.id == id) else { return };
        if matches!(self.elves[j].plan, Plan::Meet { .. } | Plan::Chat { .. }) {
            let to = self.random_spot(Some(id));
            let e = &mut self.elves[j];
            e.plan = Plan::Wander { to };
            e.talking = false;
            e.chat_cool = 15.0;
        }
    }

    // roadmap: which slot an elf would decorate on a pine: an empty one
    // nobody else is heading for, low enough to reach (overhead, plus a hop).
    // The side: a poor decorator sticks to the side it's coming from (95% at
    // hopeless, 75% at bad: pines visited from one side end up lopsided); an
    // expert evens the sides up, counting the baubles already hung and the
    // slots other elves are on their way to (session 3: counting only the
    // hung, eight experts could all pick the same light side at once). The slot: low ones favoured at random, or
    // simply the lowest open one (expert: bottom up, tidy).
    fn pick_slot(&mut self, i: usize, pine: usize) -> Option<u8> {
        use crate::pine::STAR;
        let p = &self.grove.pines[pine];
        let e = &self.elves[i];
        let reach = REACH * e.design.genome.get(crate::genome::EG::Height) + HOP;
        let claimed: Vec<u8> = self.elves.iter().filter_map(|o| match o.plan { Plan::Decorate { tree, slot, .. } if tree == p.id && o.id != e.id => Some(slot), _ => None }).collect();
        let free = |k: usize| p.open(k) && !claimed.contains(&(k as u8));
        let height = |k: usize| p.slot_world(k)[1] - p.base;
        let open = |k: usize| free(k) && height(k) <= reach;
        let near_side = if e.p.at.x < p.x { 0 } else { 1 };
        let skill = self.skill;
        // an expert never hangs on the strictly heavier side, neither from the snow nor climbing (else the light
        // side's low slots run out and the reachable ones on the heavy side, or a climber's lowest-anywhere, lopsided it)
        let count = |s: usize| p.deco[p.side_slots(s)].iter().flatten().count() + p.side_slots(s).filter(|k| claimed.contains(&(*k as u8))).count();
        let heavy = if skill < 0.75 || count(0) == count(1) { None } else if count(0) > count(1) { Some(0) } else { Some(1) };
        let side = if skill >= 0.75 {
            if count(1 - near_side) < count(near_side) { 1 - near_side } else { near_side }
        } else if self.rng.unit() < 0.95 - 0.8 * skill { near_side } else { 1 - near_side };
        for s in [side, 1 - side] {
            if heavy == Some(s) { continue; }
            let ks: Vec<usize> = p.side_slots(s).filter(|&k| open(k)).collect();
            if !ks.is_empty() {
                let pick = if skill >= 0.75 { ks[0] } else { ks[((self.rng.unit() * self.rng.unit()) * ks.len() as f32) as usize % ks.len()] }; // low ones more often
                return Some(pick as u8);
            }
        }
        // roadmap: nothing in reach from the snow. Half the time it climbs:
        // the star if the pine is decorated enough to deserve one (or, now and
        // then, regardless), else the lowest slot left above its reach.
        if self.rng.unit() >= CLIMB_WILL { return None; }
        let star_ok = free(STAR) && (p.baubles() >= STAR_AFTER || self.rng.unit() < STAR_EARLY);
        let mut high: Vec<usize> = (0..p.deco.len()).filter(|&k| free(k) && heavy.is_none_or(|h| p.side_of(k) != if h == 0 { -1.0 } else { 1.0 })).collect();
        high.sort_by(|a, b| height(*a).total_cmp(&height(*b)));
        if star_ok && (high.is_empty() || self.rng.unit() < 0.5) { return Some(STAR as u8); }
        high.first().map(|&k| k as u8)
    }

    /// Set elf i to decorate slot k of pine j: stand before it, a little to the slot's side.
    // roadmap: where to stand to hang slot k, and how far up the strings
    // to be hoisted, judged on the screen (session 3: "an accounting that
    // covers magnification": the elf stands in front of the pine, so it's
    // drawn bigger and its feet lower; each is drawn at its own feet's
    // scale). The slot where the pine draws it; the stand's depth just in
    // front; at that depth, screen units per world unit across (kx) and up
    // (ky); the elf's shoulder (height, and how far out from its middle) and
    // its arm (as it stands now). A paper arm doesn't bend, so the slot
    // should sit one arm from the shoulder. Up: the slot's height over the
    // elf's feet as seen, in world units, less the shoulder's: more than
    // sin(RAISE) of an arm, it's hoisted the difference and reaches at RAISE;
    // otherwise it reaches from the snow, as far aside as the arm's length
    // leaves. Across: its middle that far outboard of the slot plus the
    // shoulder's own offset (it reaches up and in), one step to correct x.
    // The old world-units plan stands in if anything won't project.
    fn reach_plan(&self, i: usize, j: usize, k: usize) -> (Vec2, f32) {
        let p = &self.grove.pines[j];
        let e = &self.elves[i];
        let w = p.slot_world(k);
        let side = p.side_of(k);
        let z = (p.z - 0.3).max(Z_NEAR);
        let h = e.design.genome.get(crate::genome::EG::Height);
        let shoulder = e.p.shoulder_world(true)[1] - e.p.lift;
        let arm = { let (s, q) = (e.p.shoulder_world(true), e.p.hand_world(true, crate::pine::BAUBLE_R)); ((s[0] - q[0]).powi(2) + (s[1] - q[1]).powi(2)).sqrt() };
        let sw = (e.p.shoulder_world(true)[0] - e.p.at.x).abs();
        let cam = &self.cam;
        let at = |x: f32| -> Option<(Vec2, f32, f32)> {
            let g = self.ground.height(x, z);
            let f = cam.project(x, g, z)?;
            Some((f, cam.project(x + 1.0, g, z)?.x - f.x, cam.project(x, g + 1.0, z)?.y - f.y))
        };
        let plan = (|| {
            let q = p.slot_screen(cam, k)?;
            let (f, kx, ky) = at(w[0])?;
            if kx.abs() < 1e-5 || ky < 1e-5 { return None; }
            let dy = (q.y - f.y) / ky - shoulder;
            let (climb, dx) = if dy > arm * RAISE.sin() { (dy - arm * RAISE.sin(), arm * RAISE.cos()) }
                              else { (0.0, (arm * arm - dy * dy).max((0.2 * arm).powi(2)).sqrt()) };
            let want_x = q.x + side * (dx + sw) * kx.abs();
            let x = w[0] + (want_x - f.x) / kx;
            Some((Vec2::new(x, z), climb))
        })();
        plan.unwrap_or_else(|| {
            let plain = REACH * h;
            let above = w[1] - p.base;
            let climb = if above > plain + HOP { above - plain + 0.05 } else { 0.0 };
            (Vec2::new(w[0] + side * 0.12, z), climb)
        })
    }

    fn start_decorating(&mut self, i: usize, j: usize, k: u8) {
        let (stand, climb) = self.reach_plan(i, j, k as usize);
        let p = &self.grove.pines[j];
        let tree = p.id;
        let colours: Vec<[f32; 3]> = self.elves[i].design.outfit.coat.colors.iter().copied()
            .chain([crate::fabric::GOLD, crate::fabric::SNOW]).collect();
        let mut c = colours[(self.rng.unit() * colours.len() as f32) as usize % colours.len()];
        // skilled decorators match what's on the tree already (expert: always)
        // (what's hanging, and what the others on their way to this pine are carrying)
        let on_tree: Vec<[f32; 3]> = p.deco.iter().flatten().map(|b| b.color)
            .chain(self.elves.iter().filter(|o| o.id != self.elves[i].id && matches!(o.plan, Plan::Decorate { tree: t, slot, .. } if t == tree && slot as usize != crate::pine::STAR)).map(|o| o.bauble)) // a star-bearer's gold isn't a bauble colour
            .collect();
        if !on_tree.is_empty() && self.rng.unit() < self.skill { c = on_tree[(self.rng.unit() * on_tree.len() as f32) as usize % on_tree.len()]; }
        if k as usize == crate::pine::STAR { c = if self.rng.unit() < 0.8 { crate::fabric::GOLD } else { crate::fabric::SNOW }; }
        let e = &mut self.elves[i];
        e.bauble = c;
        e.plan = Plan::Decorate { tree, slot: k, stand, since: None, placed: false, climb };
        e.look = None;
    }

    // roadmap: who decorates. A free elf (wandering or standing about) takes
    // it up now and then (diligence: its resting dominance, a little), picks
    // the nearest welcoming pine in reach with a slot it can manage, and goes.
    fn take_up_decorating(&mut self, dt: f32) {
        for i in 0..self.elves.len() {
            let e = &self.elves[i];
            if !matches!(e.plan, Plan::Wander { .. } | Plan::Idle { .. }) || e.fading_in || e.age > e.life { continue; }
            let keen = (1.0 + 0.6 * e.temper.rest.d).clamp(0.4, 1.6);
            if self.rng.unit() >= DECO_CHANCE * keen * dt { continue; }
            let at = e.p.at;
            let mut near: Vec<(usize, f32)> = self.grove.pines.iter().enumerate()
                .filter(|(_, p)| p.welcoming() && p.z >= Z_NEAR && p.z <= Z_FAR + 0.5 && (p.x - at.x).abs() < DECO_RANGE)
                .map(|(j, p)| (j, Vec2::new(p.x, p.z).sub(at).len())).collect();
            near.sort_by(|a, b| a.1.total_cmp(&b.1));
            for (j, _) in near.into_iter().take(3) {
                if let Some(k) = self.pick_slot(i, j) { self.start_decorating(i, j, k); break; }
            }
        }
    }

    // roadmap: gift-box magic (user). An elf with a bauble pocketed, seeing
    // a cold elf near that's missing something (a scarf, a mitten), may box
    // the bauble up and bring it over; kindlier elves more readily. Nobody
    // gets two givers at once.
    fn be_kind(&mut self, dt: f32) {
        for i in 0..self.elves.len() {
            let e = &self.elves[i];
            if e.pocket == 0 || !matches!(e.plan, Plan::Wander { .. } | Plan::Idle { .. }) || e.fading_in || e.p.fade < 0.99 { continue; }
            let urge = GIFT_URGE * (0.6 + 0.6 * e.temper.kindly).clamp(0.1, 1.2);
            if self.rng.unit() >= urge * dt { continue; }
            let (id, at) = (e.id, e.p.at);
            let sought: Vec<u64> = self.elves.iter().filter_map(|o| match o.plan { Plan::Give { target, .. } => Some(target), _ => None }).collect();
            let needy = self.elves.iter()
                .filter(|o| o.id != id && !o.leaving() && o.p.chill > 0.2 && !sought.contains(&o.id) && o.p.at.sub(at).len() < GIFT_RANGE)
                .filter(|o| o.p.owns.as_ref().is_some_and(|(w, _)| (w.scarf.is_some() && o.p.worn.wants(Kind::Scarf)) || (w.mittens.is_some() && o.p.worn.wants(Kind::Mitten))))
                .min_by(|a, b| a.p.at.sub(at).len().total_cmp(&b.p.at.sub(at).len())).map(|o| o.id);
            let anyone = || self.elves.iter().filter(|o| o.id != id && !o.leaving() && !sought.contains(&o.id) && o.p.at.sub(at).len() < GIFT_RANGE)
                .min_by(|a, b| a.p.at.sub(at).len().total_cmp(&b.p.at.sub(at).len())).map(|o| o.id);
            let target = match needy { Some(t) => Some(t), None if self.rng.unit() < GIFT_ANYONE => anyone(), None => None };
            let Some(target) = target else { continue };
            let wraps = [crate::fabric::RED, crate::fabric::GREEN, crate::fabric::GOLD, crate::fabric::NAVY, crate::fabric::BERRY];
            let wrap = wraps[(self.rng.unit() * wraps.len() as f32) as usize % wraps.len()];
            let e = &mut self.elves[i];
            e.pocket -= 1;
            e.carry = Some(Carry::Gift(wrap));
            e.plan = Plan::Give { target, since: None };
            e.look = None;
        }
    }

    // roadmap: brushing past pines (user, session 3). Everyone moving (more
    // than BRUSH_SPEED since last frame: so an elf standing to hang a bauble
    // doesn't rock its tree) whose feet come within reach of a standing
    // pine's trunk sets it swaying away from them: about a degree for elves
    // and penguins, two for deer, three for bears. No collisions: closeness
    // across and in depth, the pine's reach growing a little with its height.
    fn brush_pines(&mut self, dt: f32) {
        if dt <= 0.0 { return; }
        let deg = std::f32::consts::PI / 180.0;
        let mut movers: Vec<(u64, Vec2, f32)> = Vec::new();
        movers.extend(self.elves.iter().filter(|e| e.p.fade > 0.5).map(|e| (e.id | 1 << 60, e.p.at, 1.0 * deg)));
        movers.extend(self.penguins.iter().map(|p| (p.body.id | 2 << 60, p.body.at, 1.0 * deg)));
        movers.extend(self.deer.all.iter().map(|d| (d.body.id | 3 << 60, d.body.at, 2.0 * deg)));
        movers.extend(self.bears.all.iter().enumerate().filter(|(_, u)| green_bear::Bears::on_green(u)).map(|(k, u)| ((k as u64) | 4 << 60, u.body.at, 3.0 * deg)));
        let mut next = std::collections::HashMap::with_capacity(movers.len());
        for (key, at, amp) in movers {
            let moving = self.brush_prev.get(&key).is_some_and(|p| p.sub(at).len() / dt > BRUSH_SPEED);
            next.insert(key, at);
            if !moving { continue; }
            for pine in self.grove.pines.iter_mut() {
                let (dx, dz) = (pine.x - at.x, pine.z - at.y);
                if dz.abs() < BRUSH_DEPTH && dx.abs() < BRUSH_REACH + 0.12 * pine.h {
                    pine.brush(amp, if dx >= 0.0 { 1.0 } else { -1.0 });
                }
            }
        }
        self.brush_prev = next;
    }

    /// An animal's strings: up from each tie-on point, leaning out from its middle and with the wind.
    #[allow(clippy::too_many_arguments)]
    fn animal_strings(&self, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ties: &[[f32; 3]], at: Vec2, lift: f32, h: f32, fade: f32, clock: f32, id: u64) {
        let mid = [at.x, lift + 0.5 * h, at.y];
        crate::strings::hang(geo, aspect, &self.cam, ties, mid, crate::strings::RISE * h, self.wind, crate::strings::ALPHA * fade, clock, (id % 97) as f32 * 0.71);
    }

    /// Where the fire is relative to the middle of the screen: None (no barrel on screen), Some(true) centre stage, Some(false) at the edge.
    fn fire_on_stage(&self) -> Option<bool> {
        let mut seen = None;
        for b in &self.barrels.all {
            let off = (b.x - self.cam.x).abs() / self.cam.half_width_at(b.z, self.aspect);
            if off < FIRE_CENTRE { return Some(true); }
            if off < 1.0 { seen = Some(false); }
        }
        seen
    }

    // roadmap: penguins. Gangs come over the mountain top (when there's no fire
    // centre stage; rarely with one at the edge) and belly-ski down. Each, once
    // up: leaves if a fire's centre stage or its time is up; else goes for the
    // nearest loot it can use (it wears what fits, hoards baubles: better at it
    // than the elves), or sneaks up behind a busy elf (away from any fire) to
    // snatch a mitten or scarf and belly-ski off with it; else mills about.
    // Far off, it slides; near, it waddles. A robbed elf may give chase, and
    // wins its thing back if it reaches the penguin while it's on its feet.
    fn tend_penguins(&mut self, dt: f32) {
        let now = self.now;
        let fire = self.fire_on_stage();
        // gangs (by yard: the green's; the penguins' own, bigger, more often, staying; now and then into the
        // bears' den, a snack; never elsewhere)
        let (pace, room) = match self.yard { Yard::Elves => (1.0, 0), Yard::Penguins => (PENGUIN_YARD_PACE, PENGUIN_YARD_ROOM), Yard::Bears => (PREY_PACE, 0), _ => (f32::INFINITY, 0) };
        self.next_gang -= dt;
        if self.penguins.len() <= room && self.penguin_queue.is_empty() && self.next_gang <= 0.0 && fire != Some(true) && pace.is_finite() {
            let n = match self.yard { Yard::Penguins => 3 + self.rng.below(2) as usize, Yard::Bears => 1 + self.rng.below(2) as usize, _ => 2 + (self.rng.unit() * 3.0) as usize }; // at home, enough to drill; into the den, a stray or two
            let from_z = 15.0 + 4.0 * self.rng.unit();
            let gx = self.cam.x + 0.4 * self.rng.signed() * self.cam.half_width_at(from_z, self.aspect);
            let land_z = 3.0 + 2.5 * self.rng.unit();
            let lx = self.cam.x + 0.5 * self.rng.signed() * self.cam.half_width_at(land_z, self.aspect);
            for k in 0..n.min(PENGUINS_MAX) {
                let from = Vec2::new(gx + 0.6 * self.rng.signed(), from_z + 0.5 * self.rng.signed());
                let to = Vec2::new(lx + 0.8 * (k as f32 - 1.5) + 0.3 * self.rng.signed(), land_z + 0.6 * self.rng.signed());
                self.penguin_queue.push((now + 0.7 * k as f32 + 0.5 * self.rng.unit(), from, to, false));
            }
            self.tally.gangs += 1;
            // a pesky gang (user, session 3): stays though a fire comes centre stage, keeping clear of
            // its warmth, mostly mid-screen; long enough that the crook comes for some of them
            let linger = self.yard == Yard::Penguins || self.rng.unit() < LINGER_GANGS; // at home, a gang stays
            if linger { self.tally.lingering += 1; for q in self.penguin_queue.iter_mut().rev().take(n.min(PENGUINS_MAX)) { q.3 = true; } }
            let wait = GANG_EVERY.0 + (GANG_EVERY.1 - GANG_EVERY.0) * self.rng.unit();
            self.next_gang = pace * if fire == Some(false) { wait * GANG_EVERY_EDGE } else { wait };
        }
        let mut k = 0;
        while k < self.penguin_queue.len() {
            if self.penguin_queue[k].0 <= now && self.penguins.len() < if self.yard == Yard::Penguins { PENGUIN_YARD_MAX } else { PENGUINS_MAX } {
                let (_, from, to, linger) = self.penguin_queue.remove(k);
                let id = self.next_penguin;
                self.next_penguin += 1;
                let mut body = Penguin::new(id, from, &mut self.rng);
                body.lift = self.ground.height(from.x, from.y);
                body.heading = { let d = to.sub(from); d.y.atan2(d.x) };
                let stay = if linger { LINGER_STAY.0 + (LINGER_STAY.1 - LINGER_STAY.0) * self.rng.unit() } else { PENGUIN_STAY.0 + (PENGUIN_STAY.1 - PENGUIN_STAY.0) * self.rng.unit() };
                self.penguins.push(Pen { body, plan: PPlan::Arrive { to }, age: 0.0, stay, away: 0.0, linger, anchor: from, still: 0.0 });
            } else { k += 1; }
        }
        self.tend_drills(dt);
        self.tend_battles();
        self.tend_guests(dt);
        self.cap_piles();
        // hunted: an elf is after it (on foot or riding)
        fn chaser(e: &Elf, pid: u64) -> bool { matches!(e.plan, Plan::Chase { penguin, .. } if penguin == pid) || matches!(e.plan, Plan::Ride { thief, .. } if thief == pid) }
        fn hunted(g: &Green, pid: u64) -> bool { g.elves.iter().any(|e| chaser(e, pid)) }
        // each penguin decides
        for i in 0..self.penguins.len() {
            self.penguins[i].age += dt;
            let (plan, at) = (self.penguins[i].plan, self.penguins[i].body.at);
            let pid = self.penguins[i].body.id;
            let leave = |g: &Green| { let side = if at.x >= g.cam.x { 1.0 } else { -1.0 }; Vec2::new(g.cam.x + side * (g.cam.half_width_at(at.y, g.aspect) + 1.2), at.y) };
            let near_fire = |g: &Green, p: Vec2| g.barrels.all.iter().any(|b| Vec2::new(b.x, b.z).sub(p).len() < 2.0);
            if self.penguins[i].body.knocked > 0.0 || matches!(plan, PPlan::Eaten { .. }) { continue; } // on its back (or being eaten): no plans
            // overstayed: the crook. Its hoard spills as it's jerked off its feet.
            if self.penguins[i].age > PENGUIN_MAX && !matches!(plan, PPlan::Yoink { .. } | PPlan::Ridden { .. } | PPlan::March { .. } | PPlan::Fight { .. }) { // (the crook waits for it to fall out of ranks)
                let side = if at.x >= self.cam.x { 1.0 } else { -1.0 };
                self.penguins[i].plan = PPlan::Yoink { since: now, side };
                let b = &mut self.penguins[i].body;
                let from = [at.x, b.lift + 0.4 * b.h, at.y];
                let n = std::mem::take(&mut b.hoard);
                let under_wing = std::mem::take(&mut b.carried);
                for g in under_wing { let fling = [-side * (0.4 + 0.6 * self.rng.unit()), 0.8, 0.3 * self.rng.signed()]; self.launch(What::Garment(g), from, fling); }
                for _ in 0..n { let fling = [-side * (0.4 + 0.6 * self.rng.unit()), 0.8, 0.3 * self.rng.signed()]; let c = [[0.58, 0.14, 0.06], [0.58, 0.29, 0.26], [0.1, 0.3, 0.5], [0.55, 0.42, 0.08]][self.rng.below(4) as usize]; self.launch(What::Bauble(c), from, fling); }
                self.tally.yoinked += 1;
                continue;
            }
            match plan {
                PPlan::Loiter { .. } | PPlan::Mill { .. } | PPlan::Grab { .. } | PPlan::Snatch { .. } if hunted(self, pid)
                    && self.elves.iter().any(|e| !e.leaving() && e.p.at.sub(at).len() < if chaser(e, pid) { SPOOK.max(WARY) } else { WARY }) => {
                    // while it's hunted, every elf is a chaser in disguise: off it slides, away from the nearest
                    let near = self.elves.iter().filter(|e| !e.leaving()).min_by(|a, b| a.p.at.sub(at).len().total_cmp(&b.p.at.sub(at).len())).map(|e| e.p.at).unwrap_or(at);
                    let away = if at.sub(near).len() > 1e-3 { at.sub(near).norm() } else { Vec2::new(1.0, 0.0) };
                    let run = 2.5 + 1.5 * self.rng.unit();
                    let to = Vec2::new(at.x + away.x * run + 0.6 * self.rng.signed(), (at.y + away.y * run * 0.5 + 0.6 * self.rng.signed()).clamp(Z_NEAR + 0.3, Z_FAR));
                    self.penguins[i].plan = PPlan::Flee { to };
                }
                PPlan::Arrive { to } | PPlan::Flee { to } | PPlan::Mill { to } => {
                    if to.sub(at).len() < 0.08 { self.penguins[i].plan = PPlan::Loiter { until: now + 1.0 + 3.0 * self.rng.unit() }; }
                }
                PPlan::Leave { to } | PPlan::Hide { to } => { let _ = to; }
                PPlan::March { .. } | PPlan::Fight { .. } => {} // its drill (or its battle) decides (green_drill.rs)
                PPlan::Yoink { .. } | PPlan::Eaten { .. } => {}
                PPlan::Ridden { rider, .. } => {
                    if !self.elves.iter().any(|e| e.id == rider && matches!(e.plan, Plan::Ride { mount, on: true, .. } if mount == pid)) {
                        self.penguins[i].plan = PPlan::Loiter { until: now + 3.0 };
                    } else if self.rng.unit() < RIDE_SHED * dt {
                        // a bumpy ride: its own loot (never the rider's) shaken onto the hillside
                        let b = &mut self.penguins[i].body;
                        let from = [at.x, b.lift + 0.3 * b.h, at.y];
                        let fling = [0.8 * self.rng.signed(), 0.9, 0.3 * self.rng.signed()];
                        let places: Vec<Place> = b.worn.spots.iter().filter(|s| s.item.is_some()).map(|s| s.place).collect();
                        if let Some(g) = (!b.carried.is_empty() && self.rng.unit() < 0.6).then(|| b.carried.remove(0)) {
                            // what's under its wing comes loose first
                            self.launch(What::Garment(g), from, fling);
                            self.tally.shaken += 1;
                        } else if b.hoard > 0 && (places.is_empty() || self.rng.unit() < 0.5) {
                            b.hoard -= 1;
                            let c = [[0.58, 0.14, 0.06], [0.58, 0.29, 0.26], [0.1, 0.3, 0.5], [0.55, 0.42, 0.08]][self.rng.below(4) as usize];
                            self.launch(What::Bauble(c), from, fling);
                            self.tally.shaken += 1;
                        } else if !places.is_empty() {
                            let pl = places[self.rng.below(places.len() as u32) as usize];
                            if let Some(g) = self.penguins[i].body.worn.take(pl) { self.launch(What::Garment(g), from, fling); self.tally.shaken += 1; }
                        }
                    }
                }
                PPlan::Loiter { until } => if now > until {
                    let pen = &self.penguins[i];
                    if (fire == Some(true) && !pen.linger) || pen.age > pen.stay {
                        // off the edge, or (now and then, a pine handy) behind a pine and gone
                        let h = pen.body.h;
                        let spot = if self.rng.unit() < HIDE_EXIT { self.hiding_place(h, Some(at)).filter(|s| s.sub(at).len() < 5.0 && s.y <= Z_FAR - 0.3) } else { None };
                        self.penguins[i].plan = match spot { Some(to) => PPlan::Hide { to }, None => PPlan::Leave { to: leave(self) } };
                        continue;
                    }
                    let body = &pen.body;
                    // loot it can use, not by a fire
                    let loot = self.loose.iter().filter(|l| !l.flying && Vec2::new(l.at[0], l.at[2]).sub(at).len() < LOOT_RANGE)
                        .filter(|l| match &l.what { What::Garment(g) => body.can_take(g.kind), What::Bauble(_) => body.hoard < 6, What::Coal => false })
                        .filter(|l| !near_fire(self, Vec2::new(l.at[0], l.at[2])))
                        .min_by(|a, b| Vec2::new(a.at[0], a.at[2]).sub(at).len().total_cmp(&Vec2::new(b.at[0], b.at[2]).sub(at).len()))
                        .map(|l| l.id);
                    if let Some(item) = loot { self.penguins[i].plan = PPlan::Grab { item }; continue; }
                    // a mark: busy, wearing something it can use, away from fire, on its feet
                    let mark = self.elves.iter().filter(|e| !e.leaving() && e.hoist < 0.05 && e.p.fade > 0.99 && e.p.at.sub(at).len() < SNATCH_RANGE)
                        .filter(|e| !near_fire(self, e.p.at))
                        .filter(|e| (body.can_take(Kind::Mitten) && (e.p.worn.get(Place::HandL).is_some() || e.p.worn.get(Place::HandR).is_some())) || (body.can_take(Kind::Scarf) && e.p.worn.get(Place::Neck).is_some()))
                        .min_by(|a, b| a.p.at.sub(at).len().total_cmp(&b.p.at.sub(at).len())).map(|e| e.id);
                    if let (Some(elf), true) = (mark, self.rng.unit() < 0.6 && !hunted(self, pid)) { self.penguins[i].plan = PPlan::Snatch { elf }; continue; }
                    let mut to = Vec2::new(at.x + 1.5 * self.rng.signed(), (at.y + 0.8 * self.rng.signed()).clamp(Z_NEAR, Z_FAR));
                    // a lingerer keeps to mid-screen (the camera's wandering: it follows) and clear of any fire
                    if self.penguins[i].linger {
                        for _ in 0..6 {
                            let hw = self.cam.half_width_at(to.y, self.aspect);
                            let x = to.x + (self.cam.x - to.x) * 0.6 + 0.2 * hw * self.rng.signed();
                            to = Vec2::new(x, to.y);
                            if !near_fire(self, to) { break; }
                            to = Vec2::new(self.cam.x + 0.5 * hw * self.rng.signed(), (Z_NEAR + 0.5 + (Z_FAR - Z_NEAR - 1.0) * self.rng.unit()).clamp(Z_NEAR, Z_FAR));
                        }
                    }
                    self.penguins[i].plan = PPlan::Mill { to };
                },
                PPlan::Grab { item } => {
                    match self.loose.iter().position(|l| l.id == item && !l.flying) {
                        None => self.penguins[i].plan = PPlan::Loiter { until: now + 1.0 },
                        Some(k) => if Vec2::new(self.loose[k].at[0], self.loose[k].at[2]).sub(at).len() < 0.15 && self.penguins[i].body.upright() {
                            let l = self.loose.remove(k);
                            match l.what {
                                What::Garment(g) => { if let Err(g) = self.penguins[i].body.take_in(g) { self.drop_garment(g, [at.x, self.ground.height(at.x, at.y) + 0.2, at.y]); } }
                                What::Bauble(_) => self.penguins[i].body.hoard += 1,
                                What::Coal => {}
                            }
                            self.tally.grabbed += 1;
                            self.penguins[i].plan = PPlan::Loiter { until: now + 1.0 + 2.0 * self.rng.unit() };
                        },
                    }
                }
                PPlan::Snatch { elf } => {
                    let Some(j) = self.elves.iter().position(|e| e.id == elf && !e.leaving()) else { self.penguins[i].plan = PPlan::Loiter { until: now + 1.0 }; continue };
                    if (fire == Some(true) && !self.penguins[i].linger) || near_fire(self, self.elves[j].p.at) { self.penguins[i].plan = PPlan::Loiter { until: now }; continue; }
                    if self.elves[j].p.at.sub(at).len() < 0.35 && self.penguins[i].body.upright() {
                        // the snatch: a mitten if it has room for one, else the scarf
                        // what it can wear first; else what it can tuck under a wing
                        let b = &self.penguins[i].body;
                        let (wear_m, wear_s) = (b.wants(Kind::Mitten), b.wants(Kind::Scarf));
                        let (take_m, take_s) = (b.can_take(Kind::Mitten), b.can_take(Kind::Scarf));
                        let has_m = [Place::HandL, Place::HandR].into_iter().find(|p| self.elves[j].p.worn.get(*p).is_some());
                        let has_s = self.elves[j].p.worn.get(Place::Neck).is_some().then_some(Place::Neck);
                        let place = if wear_m && has_m.is_some() { has_m } else if wear_s && has_s.is_some() { has_s }
                            else if take_m && has_m.is_some() { has_m } else if take_s { has_s } else { None };
                        if let Some(g) = place.and_then(|p| self.elves[j].p.worn.take(p)) {
                            if let Err(g) = self.penguins[i].body.take_in(g) { self.drop_garment(g, [at.x, self.ground.height(at.x, at.y) + 0.2, at.y]); }
                            self.tally.stolen += 1;
                            let e = &mut self.elves[j];
                            e.feeling = appraise(e.feeling, &e.temper, Event { bang: 0.7, good: -0.6 }, Role::Victim);
                            e.flinch = 0.6;
                            // how motivated: how cold the loss leaves it (less any fire's warmth); content elves are lazier
                            let cold = (e.p.owns.as_ref().map_or(0.0, |(w, o)| e.p.worn.cold(w, *o)) - e.p.warmth).max(0.0);
                            let content = if e.feeling.p > 0.4 { 0.6 } else { 1.0 };
                            let chance = (CHASE_LAZY + (CHASE_COLD - CHASE_LAZY) * (cold * 2.0).min(1.0)) * content;
                            let free = matches!(e.plan, Plan::Wander { .. } | Plan::Idle { .. } | Plan::Chat { .. } | Plan::Decorate { since: None, .. });
                            if free && self.rng.unit() < chance {
                                let (eat, partner) = (e.p.at, match e.plan { Plan::Chat { with, .. } => Some(with), _ => None });
                                // a bystander penguin near (not the thief, on its feet, not busy fleeing) is a ride
                                let mount = self.penguins.iter().filter(|q| q.body.id != pid && q.body.at.y < Z_FAR && !matches!(q.plan, PPlan::Arrive { .. } | PPlan::Flee { .. } | PPlan::Leave { .. } | PPlan::Ridden { .. }))
                                    .filter(|q| q.body.at.sub(eat).len() < RIDE_NEAR)
                                    .min_by(|a, b| a.body.at.sub(eat).len().total_cmp(&b.body.at.sub(eat).len())).map(|q| q.body.id);
                                self.elves[j].plan = match mount {
                                    Some(m) if self.rng.unit() < RIDE_CHANCE => Plan::Ride { mount: m, thief: pid, since: now, on: false },
                                    _ => Plan::Chase { penguin: pid, since: now },
                                };
                                if let Some(w) = partner { self.part(w); }
                                self.tally.chases += 1;
                            }
                            // away on its belly
                            let d = if at.x >= self.elves[j].p.at.x { 1.0 } else { -1.0 };
                            let to = Vec2::new(at.x + d * (3.0 + 2.0 * self.rng.unit()), (at.y + 1.0 * self.rng.signed()).clamp(Z_NEAR + 0.3, Z_FAR));
                            self.penguins[i].plan = PPlan::Flee { to };
                        } else {
                            self.penguins[i].plan = PPlan::Loiter { until: now + 1.0 };
                        }
                    }
                }
            }
        }
        // what each has in mind (its beak tells): a chaser over its shoulder when
        // hunted; else what it's after; idling, the nearest mark worth a snatch
        for i in 0..self.penguins.len() {
            let (pid, at, plan) = (self.penguins[i].body.id, self.penguins[i].body.at, self.penguins[i].plan);
            let near_chaser = self.elves.iter().filter(|e| chaser(e, pid)).map(|e| e.p.at).min_by(|a, b| a.sub(at).len().total_cmp(&b.sub(at).len()));
            let gaze = near_chaser.or_else(|| match plan {
                PPlan::Snatch { elf } => self.elves.iter().find(|e| e.id == elf).map(|e| e.p.at),
                PPlan::Grab { item } => self.loose.iter().find(|l| l.id == item).map(|l| Vec2::new(l.at[0], l.at[2])),
                PPlan::Ridden { after, .. } => self.penguins.iter().find(|q| q.body.id == after).map(|q| q.body.at),
                PPlan::Arrive { to } | PPlan::Mill { to } | PPlan::Flee { to } | PPlan::Leave { to } | PPlan::Hide { to } => Some(to),
                PPlan::Yoink { side, .. } => Some(at.add(Vec2::new(side * 3.0, 0.0))),
                PPlan::Eaten { .. } => None,
                PPlan::March { drill, slot } => self.drill_spot(drill, slot).map(|(_, f)| at.add(f.scale(3.0))), // eyes front
                PPlan::Fight { battle } => self.fight_spot(battle, self.penguins[i].body.id).map(|(_, f)| at.add(f.scale(3.0))), // eyes on the enemy
                PPlan::Loiter { .. } => {
                    let b = &self.penguins[i].body;
                    self.elves.iter().filter(|e| !e.leaving() && e.p.at.sub(at).len() < SNATCH_RANGE)
                        .filter(|e| (b.can_take(Kind::Mitten) && (e.p.worn.get(Place::HandL).is_some() || e.p.worn.get(Place::HandR).is_some())) || (b.can_take(Kind::Scarf) && e.p.worn.get(Place::Neck).is_some()))
                        .min_by(|a, b| a.p.at.sub(at).len().total_cmp(&b.p.at.sub(at).len())).map(|e| e.p.at)
                }
            });
            let wind = self.wind;
            let b = &mut self.penguins[i].body;
            b.gaze = gaze;
            b.wind = wind;
        }
        // each penguin moves
        for i in 0..self.penguins.len() {
            let plan = self.penguins[i].plan;
            let target = match plan {
                PPlan::Arrive { to } | PPlan::Flee { to } | PPlan::Mill { to } | PPlan::Leave { to } | PPlan::Hide { to } => Some(to),
                PPlan::Yoink { .. } | PPlan::Eaten { .. } => None,
                PPlan::Grab { item } => self.loose.iter().find(|l| l.id == item).map(|l| Vec2::new(l.at[0], l.at[2])),
                PPlan::Snatch { elf } => self.elves.iter().find(|e| e.id == elf).map(|e| {
                    // from behind: the side away from the viewer, a little
                    Vec2::new(e.p.at.x + if self.penguins[i].body.at.x < e.p.at.x { -0.25 } else { 0.25 }, e.p.at.y + 0.15)
                }),
                PPlan::Ridden { after, .. } => self.penguins.iter().find(|q| q.body.id == after).map(|q| q.body.at),
                PPlan::Loiter { .. } => None,
                PPlan::March { drill, slot } => self.drill_spot(drill, slot).map(|s| s.0),
                PPlan::Fight { battle } => self.fight_spot(battle, self.penguins[i].body.id).map(|s| s.0),
            };
            // on parade: which way its drill faces it (it turns to that once in its place); in battle, the enemy
            let face = match plan {
                PPlan::March { drill, slot } => self.drill_spot(drill, slot).map(|s| s.1),
                PPlan::Fight { battle } => self.fight_spot(battle, self.penguins[i].body.id).map(|s| s.1),
                _ => None,
            };
            // a lingerer never heads into a fire's warmth (wherever it was sent: fleeing a band, after loot)
            let target = match target {
                Some(to) if self.penguins[i].linger => Some(self.barrels.all.iter().fold(to, |t, b| {
                    let c = Vec2::new(b.x, b.z);
                    let d = t.sub(c);
                    if d.len() < LINGER_CLEAR { c.add(if d.len() > 1e-3 { d.norm() } else { Vec2::new(1.0, 0.0) }.scale(LINGER_CLEAR)) } else { t }
                })),
                t => t,
            };
            // ...and the spot pushed clear is where it's going now: arriving there counts (a spot
            // left inside the warmth could never be reached, and it marched on the spot: user, session 3)
            if let Some(t) = target {
                self.penguins[i].plan = match plan {
                    PPlan::Arrive { .. } => PPlan::Arrive { to: t },
                    PPlan::Flee { .. } => PPlan::Flee { to: t },
                    PPlan::Mill { .. } => PPlan::Mill { to: t },
                    p => p,
                };
            }
            let now = self.now;
            let pen = &mut self.penguins[i];
            let b = &mut pen.body;
            // roadmap: the yoink. The crook reaches in from the wings over HOOK_IN
            // (it startles, stands, turns its back to the pull); then it's hauled
            // off, faster and faster up to YANK, lifted off its feet, flippers
            // going. The crook is drawn with the penguin (`cane`: reach, side).
            if let PPlan::Eaten { since } = plan {
                b.speed = 0.0;
                b.fade = (1.0 - (now - since - 0.6) / 1.5).clamp(0.0, 1.0);
                b.step(dt);
                continue;
            }
            if b.knocked > 0.0 {
                b.speed = 0.0;
                b.tilt = 0.0; b.tilt_to = 0.0;
                b.lift = self.ground.height(b.at.x, b.at.y);
                b.step(dt);
                continue;
            }
            if let PPlan::Yoink { since, side } = plan {
                let t = now - since;
                b.tilt_to = 0.0;
                b.yaw = -side * std::f32::consts::FRAC_PI_2;
                b.gaze = Some(b.at.add(Vec2::new(side * 3.0, 0.0)));
                let ground_h = self.ground.height(b.at.x, b.at.y);
                if t < HOOK_IN {
                    b.speed = 0.0;
                    b.lift = ground_h;
                } else {
                    let v = (2.0 + 12.0 * (t - HOOK_IN)).min(YANK);
                    b.at.x += side * v * dt;
                    b.speed = 0.6;
                    b.push = 1.0;
                    b.lift = ground_h + 0.12 * b.h * ((t - HOOK_IN) * 4.0).min(1.0);
                }
                b.cane = Some(((t / HOOK_IN).min(1.0), side));
                b.step(dt);
                continue;
            }
            let slide = matches!(plan, PPlan::Arrive { .. } | PPlan::Flee { .. } | PPlan::Leave { .. } | PPlan::Hide { .. } | PPlan::Ridden { .. });
            let boost = if matches!(plan, PPlan::Ridden { .. }) { RIDE_SPEED } else { 1.0 };
            // purposeful when ridden or fleeing; lazily swoopy otherwise
            let swoop = match plan { PPlan::Ridden { .. } => 0.2, PPlan::Flee { .. } => 0.6, _ => 1.0 } * SWOOP;
            let ground = &self.ground;
            // roadmap: a lingerer goes round a fire, not past it. Its mark is
            // already clear of the warmth; if the straight line there passes a
            // barrel inside LINGER_CLEAR (the barrel ahead, between it and its
            // mark), it heads instead for the warmth's edge on whichever side
            // the line passes, till the way is clear.
            let target = match target {
                Some(to) if pen.linger => Some(self.barrels.all.iter().map(|br| Vec2::new(br.x, br.z)).fold(to, |aim, c| {
                    let d = aim.sub(b.at);
                    let run = d.len();
                    if run < 1e-3 { return aim; }
                    let u = d.scale(1.0 / run);
                    let along = c.sub(b.at).x * u.x + c.sub(b.at).y * u.y;
                    if along <= 0.0 || along >= run { return aim; }
                    let nearest = b.at.add(u.scale(along));
                    let off = nearest.sub(c);
                    if off.len() >= LINGER_CLEAR { return aim; }
                    let side = if off.len() > 1e-3 { off.norm() } else { Vec2::new(-u.y, u.x) };
                    c.add(side.scale(LINGER_CLEAR + 0.3)).add(u.scale(0.5))
                })),
                t => t,
            };
            match target {
                Some(to) => {
                    let d = to.sub(b.at);
                    let far = d.len();
                    let on_belly = slide || far > SLIDE_OVER;
                    // ridden, it stays a board under its rider however near the thief
                    b.tilt_to = if (on_belly && far > 0.3) || matches!(plan, PPlan::Ridden { .. }) { LIE } else { 0.0 };
                    let line = d.y.atan2(d.x);
                    if b.lying() && far > 1e-3 {
                        // roadmap: a powered glide. Its heading weaves slowly about the line
                        // to its mark (less as it closes, and it turns harder then, so it
                        // homes in rather than circling); its speed eases toward a cruise set
                        // by the slope ahead (dh per unit run): downhill it coasts faster,
                        // uphill it pushes, never below UPHILL; how hard it pushes it flaps.
                        let close = (far / 1.2).min(1.0);
                        let aim = line + swoop * close * (b.clock * SWOOP_HZ * std::f32::consts::TAU + (b.id as f32) * 1.7).sin();
                        let turn = GLIDE_TURN + 6.0 * (1.0 - close);
                        b.heading = wrap(b.heading + wrap(aim - b.heading).clamp(-turn * dt, turn * dt));
                        let ahead = Vec2::new(b.heading.cos(), b.heading.sin());
                        let probe = b.at.add(ahead.scale(0.3));
                        let grade = (ground.height(probe.x, probe.y) - ground.height(b.at.x, b.at.y)) / 0.3;
                        let cruise = SLIDE * boost * close.max(0.3);
                        let want = (cruise * (1.0 - GRADE_K * grade)).clamp(UPHILL * boost, 1.4 * cruise);
                        b.speed += (want - b.speed) * (1.0 - (-2.5 * dt).exp());
                        b.push = (GRADE_K * grade).clamp(0.0, 1.0);
                        let step = b.speed * dt;
                        b.at = if far < step { to } else { b.at.add(ahead.scale(step)) };
                        if let Some(f) = facing(b.at, b.at.add(ahead), How::Strut) { let t = wrap(f - b.yaw); b.yaw = wrap(b.yaw + t.clamp(-6.0 * dt, 6.0 * dt)); }
                    } else {
                        // on its feet (or going down/getting up): straight at it
                        let speed = if b.upright() { WADDLE } else { 0.15 };
                        b.speed = speed;
                        b.heading = line;
                        b.push = 0.0;
                        if far > 1e-3 {
                            let step = (speed * dt).min(far);
                            b.at = b.at.add(d.norm().scale(step));
                            if let Some(f) = facing(b.at, to, How::Strut) { let t = wrap(f - b.yaw); b.yaw = wrap(b.yaw + t.clamp(-6.0 * dt, 6.0 * dt)); }
                        }
                    }
                }
                None => { b.speed = 0.0; b.tilt_to = 0.0; b.push = 0.0; }
            }
            if let (Some(f), Some(to)) = (face, target) {
                if to.sub(b.at).len() < 0.05 && b.upright() {
                    if let Some(y) = facing(b.at, b.at.add(f), How::Strut) { let t = wrap(y - b.yaw); b.yaw = wrap(b.yaw + t.clamp(-7.0 * dt, 7.0 * dt)); }
                }
            }
            b.lift = self.ground.height(b.at.x, b.at.y);
            b.step(dt);
            // roadmap: the watchdog (as the elves and bears have): a penguin
            // going somewhere that hasn't budged PEN_STALL gives up on it. By a
            // fire it heads upstage, away from the heat (the barrels stand in
            // front: behind them is always open); anywhere else it stops to
            // think again.
            let going = target.is_some() && !matches!(plan, PPlan::Ridden { .. } | PPlan::Yoink { .. } | PPlan::Eaten { .. } | PPlan::March { .. } | PPlan::Fight { .. }); // in ranks, standing still is the drill
            if going && b.at.sub(pen.anchor).len() < 0.02 { pen.still += dt; } else { pen.anchor = b.at; pen.still = 0.0; }
            if pen.still > PEN_STALL {
                pen.still = 0.0;
                let at = b.at;
                let hot = self.barrels.all.iter().map(|br| Vec2::new(br.x, br.z)).filter(|c| c.sub(at).len() < LINGER_CLEAR + 0.6).min_by(|p, q| p.sub(at).len().total_cmp(&q.sub(at).len()));
                pen.plan = match hot {
                    Some(c) => PPlan::Mill { to: Vec2::new(at.x + 0.6 * (at.x - c.x).signum(), (c.y + LINGER_CLEAR + 1.0).min(Z_FAR)) },
                    None => PPlan::Loiter { until: now + 0.5 },
                };
                self.tally.pens_unstuck += 1;
            }
        }
        // a penguin belly-sliding into a finished snow-bear takes its head off
        for i in 0..self.penguins.len() {
            let b = &self.penguins[i].body;
            if !b.lying() || b.speed < 0.5 || matches!(self.penguins[i].plan, PPlan::Eaten { .. }) { continue; }
            let dir = b.heading.cos().signum();
            if let Some(k) = self.snowbears_near(b.at, 0.4) { self.knock_snowbear(k, dir, Some(i)); }
        }
        // roadmap: gone. Off the edge with the haul; behind its pine; hauled out
        // of sight by the crook; or (the pan having carried it off) out of view
        // a while with nobody after it: gone home, so it doesn't hold the next
        // gang back from a stage it's no longer on.
        let (cam, aspect) = (self.cam, self.aspect);
        let hunted_ids: Vec<u64> = self.penguins.iter().map(|p| p.body.id).filter(|id| hunted(self, *id)).collect();
        for p in &mut self.penguins {
            let out = (p.body.at.x - cam.x).abs() > cam.half_width_at(p.body.at.y, aspect) + 0.8;
            let free = !hunted_ids.contains(&p.body.id) && !matches!(p.plan, PPlan::Arrive { .. } | PPlan::Ridden { .. } | PPlan::Yoink { .. });
            p.away = if out && free { p.away + dt } else { 0.0 };
        }
        let before = self.penguins.len();
        let (mut home, mut hid) = (0, 0);
        self.penguins.retain(|p| {
            let keep = match p.plan {
                PPlan::Leave { to } => to.sub(p.body.at).len() >= 0.1,
                PPlan::Hide { to } => { let k = to.sub(p.body.at).len() >= 0.1; if !k { hid += 1; } k }
                PPlan::Yoink { .. } => (p.body.at.x - cam.x).abs() < cam.half_width_at(p.body.at.y, aspect) + 1.0,
                PPlan::Eaten { since } => now - since < green_bear::MAUL_FOR,
                _ => true,
            };
            if keep && p.away > GONE_HOME { home += 1; return false; }
            keep
        });
        self.tally.home += home;
        self.tally.hid += hid;
        let _ = before;
    }

    // roadmap: the notion of a snowball. Now and then (rarely: the odd
    // snowball) a free elf takes it into its head, more readily the less
    // kindly it is and much more with a pile near. It picks the smuggest
    // target in range: pleased with itself, cosy at a fire, chatting away,
    // or best of all up a pine on its strings; and goes to the pile if there
    // is one (else packs one where it stands).
    fn pick_fights(&mut self, dt: f32) {
        for i in 0..self.elves.len() {
            let e = &self.elves[i];
            if !matches!(e.plan, Plan::Wander { .. } | Plan::Idle { .. }) || e.fading_in || e.p.fade < 0.99 || e.age > e.life { continue; }
            let mischief = (1.0 - e.temper.kindly).clamp(0.2, 2.0);
            let at = e.p.at;
            let pile = self.snowballs.piles.iter().filter(|p| p.has_balls() && Vec2::new(p.x, p.z).sub(at).len() < PILE_NEAR)
                .min_by(|a, b| Vec2::new(a.x, a.z).sub(at).len().total_cmp(&Vec2::new(b.x, b.z).sub(at).len())).map(|p| (p.id, Vec2::new(p.x, p.z - 0.25)));
            let boost = if pile.is_some() { PILE_BOOST } else { 1.0 };
            if self.rng.unit() >= SNOWBALL_RATE * mischief * boost * dt { continue; }
            let id = e.id;
            let mut best: Option<(u64, f32)> = None;
            for o in &self.elves {
                if o.id == id || o.leaving() || o.p.fade < 0.99 || o.p.thin < 0.99 || o.p.at.sub(at).len() > THROW_RANGE { continue; }
                let busy = match o.plan { Plan::Chat { .. } => 1.5, Plan::Warm { since: Some(_), .. } => 1.5, _ => 0.0 } + if o.hoist > 0.2 { 2.5 } else { 0.0 };
                let score = (1.0 + o.feeling.p).max(0.1) * (1.0 + busy) * (0.5 + self.rng.unit());
                if best.is_none_or(|b| score > b.1) { best = Some((o.id, score)); }
            }
            let Some((target, _)) = best else { continue };
            let (pile_id, spot) = match pile { Some((p, s)) => (Some(p), s), None => (None, at) };
            self.elves[i].plan = Plan::Throw { target, pile: pile_id, at: spot, since: None, thrown: false, volley: 0 };
            self.elves[i].look = None;
            self.tally.throws += 1;
        }
    }

    // roadmap: balls in flight. Each moves; it hits the first elf (not its
    // thrower) whose middle it passes near, else a standing pine whose
    // outline it enters (a puff; half the time the bauble nearest knocked
    // loose), else the snow. A hit: the victim flinches and glares, feels it
    // (a nasty little bang), drops whatever it was hanging if it was up a
    // pine; the thrower and those nearby feel it their own ways; and the
    // victim may throw one back (a volley, but fights peter out).
    fn tend_snowballs(&mut self, dt: f32) {
        let steps = 4;
        let mut k = 0;
        while k < self.snowballs.flying.len() {
            let mut struck: Option<(Option<usize>, Option<usize>)> = None; // (elf, pine)
            let mut penguin_hit: Option<usize> = None;
            let mut musk_hit: Option<usize> = None;
            for _ in 0..steps {
                self.snowballs.flying[k].step(dt / steps as f32);
                let b = &self.snowballs.flying[k];
                if let Some(i) = self.elves.iter().position(|e| {
                    if e.id == b.thrower || e.p.fade < 0.5 { return false; }
                    let h = e.design.genome.get(crate::genome::EG::Height);
                    let mid = [e.p.at.x, e.p.lift + 0.5 * h, e.p.at.y];
                    ((b.at[0] - mid[0]).powi(2) + ((b.at[1] - mid[1]) * 0.6).powi(2) + (b.at[2] - mid[2]).powi(2)).sqrt() < HIT_R
                }) { struck = Some((Some(i), None)); break; }
                // a penguin (not the thrower: penguins' throws carry PEN_THROWN): it toboggans off
                if let Some(j) = self.penguins.iter().position(|p| (p.body.id | PEN_THROWN) != b.thrower && p.body.fade > 0.5 && p.body.upright() && {
                    let m = p.body.middle();
                    ((b.at[0] - m[0]).powi(2) + ((b.at[1] - m[1]) * 0.7).powi(2) + (b.at[2] - m[2]).powi(2)).sqrt() < 0.3
                }) { penguin_hit = Some(j); struck = Some((None, None)); break; }
                if let Some(j) = self.guests.musk.iter().position(|m| { let c = m.middle(); ((b.at[0] - c[0]).powi(2) + ((b.at[1] - c[1]) * 0.8).powi(2) + (b.at[2] - c[2]).powi(2)).sqrt() < 0.55 * m.h }) { musk_hit = Some(j); struck = Some((None, None)); break; }
                if let Some(j) = self.grove.pines.iter().position(|p| p.snags(b.at).is_some() && (b.at[2] - p.z).abs() < 0.3) { struck = Some((None, Some(j))); break; }
                if b.at[1] <= self.ground.height(b.at[0], b.at[2]) || b.age > 3.0 { struck = Some((None, None)); break; }
            }
            let Some((elf, pine)) = struck else { k += 1; continue };
            let b = self.snowballs.flying.remove(k);
            self.snowballs.splat(b.at);
            if let Some(j) = pine {
                // (a pine in the penguins' perfect trim holds its baubles fast: that yard's every tree stays perfect)
                if self.rng.unit() < 0.5 && !self.grove.pines[j].trimmed {
                    let p = &self.grove.pines[j];
                    let y = (b.at[1] - p.base) / p.h;
                    let near = (0..p.deco.len()).filter(|&s| p.deco[s].is_some())
                        .min_by(|a, c| (p.slot_world(*a)[1] - b.at[1]).abs().total_cmp(&(p.slot_world(*c)[1] - b.at[1]).abs()));
                    if let Some(s) = near.filter(|&s| ((p.slot_world(s)[1] - p.base) / p.h - y).abs() < 0.2) {
                        let p = &mut self.grove.pines[j];
                        if let Some(bauble) = p.deco[s].take() { p.drop_from(s, bauble.color); self.tally.knocked += 1; }
                    }
                }
            }
            if let Some(i) = elf { self.hit(i, &b); }
            if let Some(j) = penguin_hit { self.penguin_struck(j); }
            if let Some(j) = musk_hit { self.muskox_struck(j); }
        }
    }

    fn hit(&mut self, i: usize, b: &Ball) {
        let now = self.now;
        self.tally.hits += 1;
        let e = &mut self.elves[i];
        e.feeling = appraise(e.feeling, &e.temper, Event { bang: 0.7, good: -0.5 }, Role::Victim);
        e.flinch = 0.6;
        e.glare = Some((b.thrower, now + 3.0));
        let (vid, vat) = (e.id, e.p.at);
        // up a pine with a bauble in hand: down it goes
        if let Plan::Decorate { tree, slot, stand, since: Some(t0), placed: false, climb } = e.plan {
            e.p.held = None;
            e.plan = Plan::Decorate { tree, slot, stand, since: Some(t0), placed: true, climb };
            let colour = e.bauble;
            if let Some(p) = self.grove.pines.iter_mut().find(|p| p.id == tree) { if (slot as usize) != crate::pine::STAR { p.drop_from(slot as usize, colour); } }
        }
        for o in &mut self.elves {
            if o.id == b.thrower { o.feeling = appraise(o.feeling, &o.temper, Event { bang: 0.5, good: -0.5 }, Role::Doer); }
            else if o.id != vid && o.p.at.sub(vat).len() < 3.0 { o.feeling = appraise(o.feeling, &o.temper, Event { bang: 0.4, good: -0.5 }, Role::Witness); }
        }
        // a volley back, now and then
        let e = &self.elves[i];
        let free = matches!(e.plan, Plan::Wander { .. } | Plan::Idle { .. } | Plan::Chat { .. } | Plan::Warm { .. });
        let spite = (0.6 + 0.4 * (1.0 - e.temper.kindly)).clamp(0.2, 1.4);
        if free && b.volley + 1 < VOLLEYS && self.rng.unit() < RETALIATE * spite && self.elves.iter().any(|o| o.id == b.thrower) {
            let (plan, at) = (e.plan, e.p.at);
            if let Plan::Chat { with, .. } = plan { self.part(with); }
            let pile = self.snowballs.piles.iter().filter(|p| p.has_balls() && Vec2::new(p.x, p.z).sub(at).len() < 3.0).map(|p| (p.id, Vec2::new(p.x, p.z - 0.25))).next();
            let (pile, spot) = match pile { Some((p, s)) => (Some(p), s), None => (None, at) };
            self.elves[i].plan = Plan::Throw { target: b.thrower, pile, at: spot, since: None, thrown: false, volley: b.volley + 1 };
            self.tally.volleys += 1;
        }
    }

    // roadmap: cold elves go to a fire. A free elf colder than COLD_ENOUGH
    // (and not just back from one) picks the nearest barrel on screen within
    // FIRE_RANGE and a spot round its back half (behind and beside it, so
    // the barrel stands in front of it and the fire lights its face), one
    // nobody else is using.
    fn seek_warmth(&mut self) {
        // roadmap: first, owners of a scarf caught in a nearby pine go and get
        // it back (sooner or later): stand before the pine, climb on their
        // strings to the garland's height (less their reach), take it, drop down.
        let dt = self.dt;
        for i in 0..self.elves.len() {
            let e = &self.elves[i];
            if !matches!(e.plan, Plan::Wander { .. } | Plan::Idle { .. } | Plan::Warm { .. }) || e.fading_in || (e.p.worn.get(Place::Neck).is_some() && !self.wears_a_stranger(i)) { continue; }
            let Some(owner) = e.p.owns.as_ref().map(|o| o.1) else { continue };
            let at = e.p.at;
            let Some(p) = self.grove.pines.iter().find(|p| p.garlands.iter().any(|g| g.scarf.owner == owner && g.wanted) && Vec2::new(p.x, p.z).sub(at).len() < UNSNAG_RANGE) else { continue };
            if self.rng.unit() >= UNSNAG_URGE * dt { continue; }
            let ly = p.garlands.iter().find(|g| g.scarf.owner == owner).map_or(0.4, |g| g.ly);
            let above = ly * p.h;
            let plain = REACH * e.design.genome.get(crate::genome::EG::Height);
            let climb = if above > plain + HOP { above - plain + 0.05 } else { 0.0 };
            let stand = Vec2::new(p.x + 0.06, (p.z - 0.25).max(Z_NEAR));
            let tree = p.id;
            self.elves[i].plan = Plan::Unsnag { tree, stand, since: None, done: false, climb };
            self.elves[i].look = None;
        }
        for i in 0..self.elves.len() {
            let e = &self.elves[i];
            if !matches!(e.plan, Plan::Wander { .. } | Plan::Idle { .. }) || e.p.chill < COLD_ENOUGH || e.warm_cool > 0.0 || e.fading_in { continue; }
            let at = e.p.at;
            let Some(b) = self.barrels.all.iter()
                .filter(|b| (b.x - self.cam.x).abs() < 0.9 * self.cam.half_width_at(b.z, self.aspect) && (b.x - at.x).abs() < FIRE_RANGE)
                .min_by(|a, b| (a.x - at.x).abs().total_cmp(&(b.x - at.x).abs())) else { continue };
            let taken: Vec<Vec2> = self.elves.iter().filter_map(|o| match o.plan { Plan::Warm { at, .. } => Some(at), _ => None }).collect();
            let spot = [0.0f32, 0.9, -0.9, 1.6, -1.6, 2.3, -2.3].iter().map(|th| {
                Vec2::new(b.x + 0.48 * th.sin(), b.z + 0.12 + 0.42 * th.cos().max(0.0) + 0.1 * (1.0 - th.cos().abs()))
            }).find(|s| taken.iter().all(|t| t.sub(*s).len() > 0.3));
            if let Some(spot) = spot { let id = b.id; self.elves[i].plan = Plan::Warm { barrel: id, at: spot, since: None }; self.elves[i].look = None; }
        }
    }

    // roadmap: what an elf carries, held out in front at about hand height:
    // a gift box (its wrapping, a cream ribbon crossing it, a bow on top), or
    // a lump of coal. Drawn just after the elf, so it's in its hands.
    fn draw_carry(&self, e: &Elf, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32) {
        let Some(c) = e.carry else { return };
        let h = e.design.genome.get(crate::genome::EG::Height);
        let (sy, _) = e.p.yaw.sin_cos();
        let at = [e.p.at.x + 0.1 * sy * h, e.p.lift + 0.36 * h, e.p.at.y - 0.12];
        let (Some(p), Some(q)) = (self.cam.project(at[0], at[1], at[2]), self.cam.project(at[0], at[1] + 1.0, at[2])) else { return };
        let unit = (q.y - p.y).abs();
        let quad = |geo: &mut VertexBuffers<GpuVertex, u32>, c: Vec2, hw: f32, hh: f32, col: [f32; 3]| {
            let b = geo.vertices.len() as u32;
            for (dx, dy) in [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)] {
                geo.vertices.push(GpuVertex::flat([(c.x + dx) / aspect, c.y + dy], [col[0], col[1], col[2], e.p.fade]));
            }
            geo.indices.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
        };
        match c {
            Carry::Gift(wrap) => {
                let s = 0.09 * h * unit;
                quad(geo, p, s * 1.12, s * 1.12, [0.03, 0.02, 0.02]);
                quad(geo, p, s, s, wrap);
                quad(geo, p, s * 0.18, s, crate::fabric::CREAM);
                quad(geo, p, s, s * 0.18, crate::fabric::CREAM);
                quad(geo, Vec2::new(p.x - s * 0.35, p.y + s * 1.15), s * 0.35, s * 0.2, crate::fabric::CREAM);
                quad(geo, Vec2::new(p.x + s * 0.35, p.y + s * 1.15), s * 0.35, s * 0.2, crate::fabric::CREAM);
            }
            Carry::Coal => {
                let s = 0.05 * h * unit;
                quad(geo, p, s * 1.1, s * 0.85, [0.02, 0.02, 0.025]);
                quad(geo, Vec2::new(p.x - s * 0.3, p.y + s * 0.25), s * 0.3, s * 0.2, [0.12, 0.12, 0.14]);
            }
        }
    }

    // roadmap: a scarf leaves an elf's neck on the wind: launched from its
    // neck, the wind carrying it toward the nearest standing pine downwind if
    // one's handy (it's a tree-garland wind). `let_go`: it was released on
    // purpose (the second scarf it chose not to keep), so nobody climbs for it.
    fn send_on_wind(&mut self, i: usize, g: crate::wear::Garment, wind: f32, let_go: bool) {
        let wind = if wind.abs() < 0.15 { 0.15f32.copysign(if wind == 0.0 { 1.0 } else { wind }) } else { wind };
        let e = &self.elves[i];
        let neck = e.p.eyes();
        let from = [neck[0], neck[1] - 0.12 * e.design.genome.get(crate::genome::EG::Height), neck[2] - 0.05];
        let toward = self.grove.pines.iter().filter(|p| p.welcoming() || p.shunned)
            .filter(|p| { let dx = (p.x - from[0]) * wind.signum(); dx > 0.3 && dx < 3.0 && (p.z - from[2]).abs() < 1.5 })
            .min_by(|a, b| (a.x - from[0]).abs().total_cmp(&(b.x - from[0]).abs()))
            .map(|p| (p.z - from[2]) / ((p.x - from[0]).abs() / (crate::loose::SCARF_RIDE * wind.abs()).max(0.3)).max(0.5));
        self.launch(What::Garment(g), from, [1.2 * wind, 0.6, toward.unwrap_or(0.0)]);
        if let_go { if let Some(l) = self.loose.last_mut() { l.unwanted = true; } }
    }

    // roadmap: one thing too many (user: "an elf with two scarfs having to
    // decide which to keep and which to let blow away... into a tree"). A
    // second scarf: it keeps one (a coin flip, leaning a little to the one it
    // was born with) and lets the other go on the wind. A third mitten: the
    // spare is dropped in the snow (someone short of one will have it).
    fn one_too_many(&mut self, i: usize, g: crate::wear::Garment) {
        let at = self.elves[i].p.at;
        if g.kind != Kind::Scarf {
            self.drop_garment(g, [at.x, self.ground.height(at.x, at.y) + 0.3, at.y - 0.1]);
            if let Some(l) = self.loose.last_mut() { l.unwanted = true; } // the spare: not to be fetched back
            return;
        }
        let born = self.elves[i].p.owns.as_ref().and_then(|(w, _)| w.scarf.as_ref().map(|(c, _)| c.recipe()));
        let new_is_born = born.as_deref() == Some(g.cloth.recipe().as_str());
        let keep_new = self.rng.unit() < if new_is_born { 0.6 } else { 0.4 };
        let other = if keep_new {
            let old = self.elves[i].p.worn.take(Place::Neck);
            let _ = self.elves[i].p.worn.put_on(g);
            old
        } else { Some(g) };
        if let Some(o) = other {
            let wind = self.wind;
            self.send_on_wind(i, o, wind, true);
            self.tally.scarves_let_go += 1;
        }
    }

    /// Whether it's wearing a scarf other than the one it was born with (a gift): it still wants its own.
    fn wears_a_stranger(&self, i: usize) -> bool {
        let e = &self.elves[i];
        let born = e.p.owns.as_ref().and_then(|(w, _)| w.scarf.as_ref().map(|(c, _)| c.recipe()));
        match (e.p.worn.get(Place::Neck), born) { (Some(g), Some(b)) => g.cloth.recipe() != b, _ => false }
    }

    /// Something new comes loose, airborne from `at` with `vel`.
    fn launch(&mut self, what: What, at: [f32; 3], vel: [f32; 3]) {
        let id = self.next_loose;
        self.next_loose += 1;
        self.loose.push(Loose { id, what, at, vel, flying: true, kick_cd: 0.3, spin: self.rng.signed(), unwanted: false, still: 0.0 });
    }

    fn drop_garment(&mut self, g: crate::wear::Garment, at: [f32; 3]) { self.launch(What::Garment(g), at, [0.0, 0.2, 0.0]); }

    // roadmap: the loose things, each frame. Fumbles that came to rest under
    // pines join the world's loose things. Each one moves (on the wind where
    // it stands); a flying scarf crossing a standing pine snags as garland.
    // Walkers who pass over a resting thing deal with it: a garment they've
    // room for, they put on (anyone's); a bauble, a skilled elf may pocket;
    // otherwise it's kicked on ahead of them. Elves short of their own things
    // go to fetch them if they're lying near. Things far off stage are let go.
    fn tend_loose(&mut self, dt: f32) {
        for p in &mut self.grove.pines {
            for f in p.fallen.drain(..) {
                let (x, z) = (p.x + f.dx, p.z + f.dz);
                let id = self.next_loose;
                self.next_loose += 1;
                self.loose.push(Loose { id, what: What::Bauble(f.color), at: [x, p.base, z], vel: [0.0; 3], flying: false, kick_cd: 0.0, spin: 0.0, unwanted: false, still: 0.0 });
            }
        }
        let gusts: Vec<f32> = {
            let w = self.snow.weather();
            self.loose.iter().map(|l| {
                let here = self.cam.project(l.at[0], l.at[1], l.at[2]).unwrap_or(Vec2::new(0.0, 0.0));
                w.wind.x * 0.6 + w.gust_at(here).x * 0.8
            }).collect()
        };
        let now = self.now;
        // roadmap: pines drink in passing scarves (user, session 3: free scarves
        // "more likely to swoop about on the wind and hit a tree"): a flying
        // scarf eases in depth toward the nearest standing pine a little way
        // downwind of it, and toward its branches' height
        for l in self.loose.iter_mut().filter(|l| l.flying && l.kind() == Some(Kind::Scarf)) {
            let down = if l.vel[0].abs() > 0.05 { l.vel[0].signum() } else { 0.0 };
            if down == 0.0 { continue; }
            let pine = self.grove.pines.iter().filter(|p| p.up && { let ahead = down * (p.x - l.at[0]); ahead > 0.0 && ahead < SCARF_DRAWN.0 } && (p.z - l.at[2]).abs() < SCARF_DRAWN.1)
                .min_by(|a, b| (a.x - l.at[0]).abs().total_cmp(&(b.x - l.at[0]).abs()));
            if let Some(p) = pine {
                let k = 1.0 - (-SCARF_DRAWN.2 * dt).exp();
                l.vel[2] += ((p.z - l.at[2]) * 1.2 - l.vel[2]) * k;
                let mid = p.base + 0.45 * p.h;
                l.vel[1] += ((mid - l.at[1]) * 0.8 - l.vel[1]) * 0.5 * k;
            }
        }
        let mut relifts = 0;
        for (l, wind) in self.loose.iter_mut().zip(gusts) { if l.step(&self.ground, wind, now, dt) { relifts += 1; } }
        self.tally.relifts += relifts;
        // a flying scarf meets a pine
        let mut k = 0;
        while k < self.loose.len() {
            let snag = if self.loose[k].flying && self.loose[k].kind() == Some(Kind::Scarf) {
                self.grove.pines.iter().position(|p| p.snags(self.loose[k].at).is_some())
            } else { None };
            if let Some(j) = snag {
                let l = self.loose.remove(k);
                let ly = self.grove.pines[j].snags(l.at).unwrap_or(0.4);
                if let What::Garment(g) = l.what {
                    let tilt = 0.25 * self.rng.signed();
                    let wanted = !l.unwanted && self.rng.unit() < GARLAND_WANTED;
                    self.grove.pines[j].garlands.push(crate::pine::Garland { scarf: g, ly, tilt, wanted });
                    self.tally.garlands += 1;
                }
            } else { k += 1; }
        }
        // walkers meet things on the snow
        for i in 0..self.elves.len() {
            let e = &self.elves[i];
            if e.walk < 0.3 || e.hoist > 0.05 || matches!(e.plan, Plan::Fetch { .. }) { continue; }
            let feet = e.p.at;
            let Some(k) = self.loose.iter().position(|l| !l.flying && l.kick_cd <= 0.0 && Vec2::new(l.at[0], l.at[2]).sub(feet).len() < STUMBLE) else { continue };
            // a hat is personal (user, session 3: "the hatless elf stays hatless till end of scene"):
            // only its own goes back on; anyone else's gets kicked like the rest of the clutter
            let own = self.elves[i].p.owns.as_ref().map(|o| o.1);
            let wants = match &self.loose[k].what {
                What::Garment(g) if g.kind == Kind::Hat || g.kind == Kind::Cap => Some(g.owner) == own && self.elves[i].p.worn.wants(g.kind),
                What::Garment(g) if g.kind == Kind::Socks => false, // what would it want with socks
                _ => self.loose[k].kind().is_some_and(|kd| self.elves[i].p.worn.wants(kd)),
            };
            let pocket = self.loose[k].is_bauble() && self.rng.unit() < PICK_BAUBLE[0] + PICK_BAUBLE[1] * self.skill;
            if wants || pocket {
                let l = self.loose.remove(k);
                match l.what {
                    What::Garment(g) => { let _ = self.elves[i].p.worn.put_on(g); }
                    What::Bauble(_) => { self.elves[i].pocket = self.elves[i].pocket.saturating_add(1); } // a gift, one day
                    What::Coal => {}
                }
                self.tally.pickups += 1;
            } else {
                let (sy, cy) = self.elves[i].p.yaw.sin_cos();
                let mut rng = std::mem::replace(&mut self.rng, Rng::new(0));
                self.loose[k].kick(Vec2::new(sy, -cy), &mut rng);
                self.rng = rng;
                self.tally.kicks += 1;
            }
        }
        // owners go after their own things lying near
        for i in 0..self.elves.len() {
            let e = &self.elves[i];
            if !matches!(e.plan, Plan::Wander { .. } | Plan::Idle { .. }) || e.fading_in { continue; }
            let Some((_, owner)) = e.p.owns.as_ref() else { continue };
            let owner = *owner;
            let at = e.p.at;
            // only what it has room for (or its own original scarf, when it's wearing a gift); never what it let go on purpose
            let born = e.p.owns.as_ref().and_then(|(w, _)| w.scarf.as_ref().map(|(c, _)| c.recipe()));
            let stranger = self.wears_a_stranger(i);
            let worn = &e.p.worn;
            let mine = self.loose.iter().filter(|l| !l.flying && !l.unwanted && matches!(&l.what, What::Garment(g) if g.owner == owner
                    && (worn.wants(g.kind) || (g.kind == Kind::Scarf && stranger && born.as_deref() == Some(g.cloth.recipe().as_str())))))
                .filter(|l| Vec2::new(l.at[0], l.at[2]).sub(at).len() < FETCH_RANGE)
                .filter(|l| l.at[2] >= Z_NEAR - 0.3 && l.at[2] <= Z_FAR + 0.5)
                .min_by(|a, b| Vec2::new(a.at[0], a.at[2]).sub(at).len().total_cmp(&Vec2::new(b.at[0], b.at[2]).sub(at).len()))
                .map(|l| l.id);
            if let Some(item) = mine { self.elves[i].plan = Plan::Fetch { item }; self.elves[i].look = None; }
        }
        // let go of what the pan has left far behind
        let (cx, aspect) = (self.cam.x, self.aspect);
        let cam = &self.cam;
        self.loose.retain(|l| (l.at[0] - cx).abs() < cam.half_width_at(l.at[2].max(1.0), aspect) + 6.0 && l.buried() < 1.0);
    }

    // roadmap: who chats. Each free elf (wandering or standing, cooled down)
    // looks for the nearest other free elf within CHAT_RANGE; with a chance
    // each second, scaled by how sociable both are (resting pleasure and
    // arousal), they agree to meet: two spots side by side at their midpoint
    // (CHAT_GAP either side, across the screen: a side-scroller reads faces
    // in profile best), the one already on the left taking the left spot.
    fn strike_up(&mut self, dt: f32) {
        let free = |e: &Elf| matches!(e.plan, Plan::Wander { .. } | Plan::Idle { .. }) && e.chat_cool <= 0.0 && !e.fading_in && e.p.fade > 0.99;
        let n = self.elves.len();
        for i in 0..n {
            if !free(&self.elves[i]) { continue; }
            let a = self.elves[i].p.at;
            let mut best: Option<(usize, f32)> = None;
            for j in 0..n {
                if i == j || !free(&self.elves[j]) { continue; }
                let d = self.elves[j].p.at.sub(a).len();
                if d < CHAT_RANGE && best.is_none_or(|b| d < b.1) { best = Some((j, d)); }
            }
            let Some((j, _)) = best else { continue };
            let social = |e: &Elf| (1.0 + e.temper.rest.p + 0.5 * e.temper.rest.a).clamp(0.3, 2.0);
            let chance = CHAT_CHANCE * social(&self.elves[i]) * social(&self.elves[j]) * dt;
            if self.rng.unit() >= chance { continue; }
            let b = self.elves[j].p.at;
            let mut mid = a.add(b).scale(0.5);
            // a private word: they huddle near the front of the stage, big on the screen, before going off
            let private = self.rng.unit() < PRIVATE;
            let gap = if private { HUDDLE_GAP } else { CHAT_GAP };
            if private {
                // by the heat if a fire's in view (user: a reason to conspire near it), else up front
                let fire = self.barrels.all.iter().filter(|b| (b.x - self.cam.x).abs() < 0.8 * self.cam.half_width_at(b.z, self.aspect))
                    .min_by(|p, q| (p.x - mid.x).abs().total_cmp(&(q.x - mid.x).abs())).map(|b| Vec2::new(b.x, b.z + 0.5));
                mid = match fire {
                    Some(f) => f,
                    None => {
                        let z = Z_NEAR + 0.4 * self.rng.unit();
                        let half = self.cam.half_width_at(z, self.aspect) * 0.6;
                        Vec2::new(mid.x.clamp(self.cam.x - half, self.cam.x + half), z)
                    }
                };
            }
            let (li, ri) = if a.x <= b.x { (i, j) } else { (j, i) };
            let (idl, idr) = (self.elves[li].id, self.elves[ri].id);
            self.elves[li].plan = Plan::Meet { with: idr, at: Vec2::new(mid.x - gap, mid.y), since: self.now };
            self.elves[ri].plan = Plan::Meet { with: idl, at: Vec2::new(mid.x + gap, mid.y), since: self.now };
            return; // one new pair a frame is plenty
        }
    }

    // roadmap: one elf's plan, moved on by time and arrival. Old elves (past
    // their life) leave unless they're mid-chat. Arriving somewhere: wander
    // -> stand about a while; meeting -> once both are at their spots the chat
    // begins (a partner who never arrives is given up on); a chat ends after
    // its time, both a little pleased, and they wander apart and cool off.
    fn think(&mut self, i: usize) {
        let now = self.now;
        let (at, plan, id) = (self.elves[i].p.at, self.elves[i].plan, self.elves[i].id);
        let old = self.elves[i].age > self.elves[i].life;
        // interrupted while carrying (a snowball, the pan, the crowd knob): the gift
        // goes back in its pocket; the coal goes in the snow
        if let Some(c) = self.elves[i].carry {
            if !matches!(plan, Plan::Give { .. } | Plan::Stoke { .. }) {
                self.elves[i].carry = None;
                match c {
                    Carry::Gift(_) => self.elves[i].pocket += 1,
                    Carry::Coal => self.launch(What::Coal, [at.x, self.ground.height(at.x, at.y) + 0.4, at.y - 0.1], [0.0, 0.3, -0.2]),
                }
            }
        }
        match plan {
            Plan::Wander { to } if old => { let _ = to; self.send_off(i); }
            Plan::Idle { .. } if old => self.send_off(i),
            Plan::Wander { to } => if Green::reached(at, to, 0.05) {
                let until = now + 2.0 + 8.0 * self.rng.unit();
                self.elves[i].plan = Plan::Idle { until };
                // someone to watch while it stands about, now and then
                let near: Vec<u64> = self.elves.iter().filter(|e| e.id != id && e.p.at.sub(at).len() < 3.0).map(|e| e.id).collect();
                self.elves[i].look = if !near.is_empty() && self.rng.unit() < 0.6 { Some(near[(self.rng.unit() * near.len() as f32) as usize % near.len()]) } else { None };
            },
            Plan::Idle { until } => if now > until {
                let to = self.random_spot(Some(id));
                self.elves[i].plan = Plan::Wander { to };
                self.elves[i].look = None;
            },
            Plan::Meet { with, at: spot, since } => {
                let Some(j) = self.elves.iter().position(|e| e.id == with) else { self.part(id); return };
                let partner_here = matches!(self.elves[j].plan, Plan::Meet { at: s2, .. } if Green::reached(self.elves[j].p.at, s2, 0.05))
                    || matches!(self.elves[j].plan, Plan::Chat { .. });
                if !matches!(self.elves[j].plan, Plan::Meet { with: w, .. } | Plan::Chat { with: w, .. } if w == id) { self.part(id); return; }
                if Green::reached(at, spot, 0.05) && partner_here {
                    let until = now + 8.0 + 14.0 * self.rng.unit();
                    let first = self.rng.unit() < 0.5;
                    let turn = now + 1.5 + 2.5 * self.rng.unit();
                    // roadmap: the stances. Each faces its partner three-quarters
                    // open to the viewer (cheating out, as actors do); rarely one,
                    // more rarely both, stands turned away (user: 1 in 10, 1 in 20).
                    let roll = self.rng.unit();
                    let away_one = if self.rng.unit() < 0.5 { i } else { j };
                    for k in [i, j] {
                        let other = if k == i { j } else { i };
                        let toward = (self.elves[other].p.at.x - self.elves[k].p.at.x).signum();
                        let away = roll < BOTH_AWAY || (roll < BOTH_AWAY + ONE_AWAY && k == away_one);
                        self.elves[k].chat_yaw = Some(toward * if away { std::f32::consts::PI - OPEN_UP } else { OPEN_UP });
                    }
                    for (k, talk) in [(i, first), (j, !first)] {
                        let other = if k == i { with } else { id };
                        let e = &mut self.elves[k];
                        e.plan = Plan::Chat { with: other, until };
                        e.talking = talk;
                        e.turn_at = turn;
                        e.feeling = appraise(e.feeling, &e.temper, Event { bang: 0.15, good: 0.35 }, Role::Victim);
                    }
                    self.chats += 1;
                } else if now - since > 30.0 {
                    self.part(with);
                    self.part(id);
                }
            }
            Plan::Chat { with, until } => {
                if self.elves.iter().all(|e| e.id != with) { self.part(id); return; }
                if now > until {
                    let e = &mut self.elves[i];
                    e.feeling = appraise(e.feeling, &e.temper, Event { bang: 0.1, good: 0.3 }, Role::Victim);
                    e.chat_cool = 25.0 + 35.0 * self.rng.unit();
                    e.talking = false;
                    let to = self.random_spot(Some(id));
                    self.elves[i].plan = Plan::Wander { to };
                } else if now > self.elves[i].turn_at {
                    // the talk passes back and forth: both flip together
                    let turn = now + 1.5 + 3.0 * self.rng.unit();
                    if let Some(j) = self.elves.iter().position(|e| e.id == with) {
                        for k in [i, j] { self.elves[k].talking = !self.elves[k].talking; self.elves[k].turn_at = turn; }
                    }
                }
            }
            Plan::Decorate { tree, slot, stand, since, placed, climb } => {
                let Some(j) = self.grove.pines.iter().position(|p| p.id == tree) else {
                    let to = self.random_spot(Some(id));
                    self.elves[i].plan = Plan::Wander { to };
                    self.elves[i].p.held = None;
                    return;
                };
                match since {
                    None => {
                        // someone beat it to the slot: find another, or give up
                        if !self.grove.pines[j].open(slot as usize) || !self.grove.pines[j].welcoming() {
                            match self.pick_slot(i, j) {
                                Some(k) if self.grove.pines[j].welcoming() => self.start_decorating(i, j, k),
                                _ => { let to = self.random_spot(Some(id)); self.elves[i].plan = Plan::Wander { to }; }
                            }
                        } else if Green::reached(at, stand, 0.05) {
                            self.elves[i].plan = Plan::Decorate { tree, slot, stand, since: Some(now), placed, climb };
                        }
                    }
                    Some(t0) => {
                        // the climb up, the reach, the drop back down
                        let t = now - t0 - climb / RISE;
                        let end = REACH_TIME + climb / DROP;
                        if !placed && t > 1.0 {
                            let colour = self.elves[i].bauble;
                            // hopeless 35%, bad 15%, fair 8%, good 3%, expert never
                            let fumble = (0.35 * (1.0 - self.skill).powf(2.4)).max(0.0);
                            let star = slot as usize == crate::pine::STAR;
                            if self.rng.unit() < fumble {
                                self.grove.pines[j].drop_from(slot as usize, colour);
                            } else if self.grove.pines[j].open(slot as usize) {
                                let crooked = 0.06 * (1.0 - self.skill);
                                // a star's skew is its tilt (radians): a bad decorator's star goes on crooked
                                let skew = if star { Vec2::new(0.5 * (1.0 - self.skill) * self.rng.signed(), 0.0) }
                                           else { Vec2::new(crooked * self.rng.signed(), crooked * self.rng.signed()) };
                                // badly hung, it may let go a few seconds later, as the elf walks away
                                let loose = (!star && self.rng.unit() < 0.12 * (1.0 - self.skill).powi(2)).then(|| 2.0 + 5.0 * self.rng.unit());
                                self.grove.pines[j].hang(slot as usize, colour, skew, loose);
                                // reaching up, a mitten may slip off and fall from up there
                                if self.rng.unit() < MITTEN_SLIP * (1.0 - self.skill).powf(1.5) {
                                    let hand = if self.rng.unit() < 0.5 { Place::HandL } else { Place::HandR };
                                    if let Some(g) = self.elves[i].p.worn.take(hand) {
                                        let w = self.grove.pines[j].slot_world(slot as usize);
                                        let sx = 0.3 * self.rng.signed();
                                        self.launch(What::Garment(g), [stand.x, w[1], stand.y], [sx, 0.4, -0.2]);
                                        self.tally.mittens_slipped += 1;
                                    }
                                }
                                if star { self.stars += 1; } else { self.baubles += 1; }
                            }
                            self.elves[i].p.held = None;
                            self.elves[i].plan = Plan::Decorate { tree, slot, stand, since, placed: true, climb };
                        } else if t > end {
                            let again = !old && self.rng.unit() < DECO_AGAIN;
                            match if again { self.pick_slot(i, j) } else { None } {
                                Some(k) => self.start_decorating(i, j, k),
                                None => {
                                    let to = self.random_spot(Some(id));
                                    let e = &mut self.elves[i];
                                    e.plan = Plan::Wander { to };
                                    e.chat_cool = e.chat_cool.min(5.0);
                                }
                            }
                        }
                    }
                }
            }
            Plan::Ride { mount, thief, since, on } => {
                let mk = self.penguins.iter().position(|p| p.body.id == mount);
                let tk = self.penguins.iter().position(|p| p.body.id == thief);
                let off = |g: &mut Green, i: usize| {
                    if let Some(k) = g.penguins.iter().position(|p| p.body.id == mount) {
                        if matches!(g.penguins[k].plan, PPlan::Ridden { .. }) { g.penguins[k].plan = PPlan::Loiter { until: g.now + 3.0 }; } // bewildered
                    }
                    let to = g.random_spot(Some(g.elves[i].id));
                    g.elves[i].plan = Plan::Wander { to };
                };
                match (mk, tk) {
                    (Some(m), Some(t)) => {
                        if !on {
                            if self.penguins[m].body.at.sub(at).len() < 0.3 {
                                self.elves[i].plan = Plan::Ride { mount, thief, since, on: true };
                                self.penguins[m].plan = PPlan::Ridden { rider: id, after: thief };
                                self.tally.rides += 1;
                            } else if now - since > RIDE_FOR || matches!(self.penguins[m].plan, PPlan::Flee { .. } | PPlan::Leave { .. }) || self.penguins[t].body.at.y > Z_FAR {
                                self.elves[i].plan = Plan::Chase { penguin: thief, since: now };
                            }
                        } else if self.penguins[m].body.at.sub(self.penguins[t].body.at).len() < 0.45 {
                            // alongside the thief: snatch it back, step off
                            if let Some(o) = self.elves[i].p.owns.as_ref().map(|o| o.1) {
                                if let Some(g) = self.penguins[t].body.give_back(o) {
                                    if let Err(g) = self.elves[i].p.worn.put_on(g) { self.one_too_many(i, g); }
                                    self.tally.won_back += 1;
                                    let e = &mut self.elves[i];
                                    e.feeling = appraise(e.feeling, &e.temper, Event { bang: 0.6, good: 0.7 }, Role::Victim);
                                }
                            }
                            off(self, i);
                        } else if now - since > RIDE_FOR { off(self, i); }
                    }
                    _ => off(self, i),
                }
            }
            Plan::Down { until, .. } => if now > until { self.get_up(i); },
            Plan::ChaseDeer { deer, since } => self.chase_deer(i, deer, since),
            Plan::PlaceBox { .. } | Plan::OpenBox { .. } | Plan::BoxSit { .. } => self.think_box(i),
            Plan::Play { .. } | Plan::Eaten { .. } | Plan::Haul { .. } | Plan::Kindle { .. } | Plan::Rug { .. } | Plan::Yorick { .. } | Plan::Audience { .. } => {}
            Plan::Chase { penguin, since } => {
                let owner = self.elves[i].p.owns.as_ref().map(|o| o.1);
                let caught = self.penguins.iter().position(|p| p.body.id == penguin)
                    .filter(|&k| self.penguins[k].body.upright() && Vec2::new(self.penguins[k].body.at.x, self.penguins[k].body.at.y).sub(at).len() < 0.4);
                let gone = self.penguins.iter().all(|p| p.body.id != penguin);
                if let (Some(k), Some(o)) = (caught, owner) {
                    // got it back
                    if let Some(g) = self.penguins[k].body.give_back(o) {
                        if let Err(g) = self.elves[i].p.worn.put_on(g) { self.one_too_many(i, g); }
                        self.tally.won_back += 1;
                        let e = &mut self.elves[i];
                        e.feeling = appraise(e.feeling, &e.temper, Event { bang: 0.5, good: 0.6 }, Role::Victim);
                    }
                    let to = self.random_spot(Some(id)); self.elves[i].plan = Plan::Wander { to };
                } else if gone || now - since > CHASE_FOR {
                    let e = &mut self.elves[i];
                    e.plan = Plan::Idle { until: now + 2.0 };
                }
            }
            Plan::Give { target, since } => {
                let Some(j) = self.elves.iter().position(|o| o.id == target && !o.leaving()) else {
                    // they've gone: the bauble goes back in the pocket
                    let e = &mut self.elves[i];
                    e.carry = None;
                    e.pocket += 1;
                    let to = self.random_spot(Some(id));
                    self.elves[i].plan = Plan::Wander { to };
                    return;
                };
                match since {
                    None => if self.elves[j].p.at.sub(at).len() < 0.55 {
                        self.elves[i].plan = Plan::Give { target, since: Some(now) };
                        // the recipient stops to take it
                        let o = &mut self.elves[j];
                        if matches!(o.plan, Plan::Wander { .. } | Plan::Idle { .. } | Plan::Warm { .. }) { o.plan = Plan::Idle { until: now + 3.0 }; }
                        o.look = Some(id);
                    },
                    Some(t0) => if now - t0 > 1.0 {
                        // roadmap: the box is opened. Mostly what was missing (a scarf
                        // if its neck is bare, else a mitten), new and its own from
                        // now on; otherwise a lump of coal: a sulk, which it carries
                        // off to the nearest fire on screen (or drops in the snow).
                        self.elves[i].carry = None;
                        let good = self.rng.unit() < GIFT_GOOD;
                        let o = &self.elves[j];
                        let owner = o.p.owns.as_ref().map(|w| w.1).unwrap_or(crate::wear::Owner(o.design.seed));
                        let neck = o.p.worn.wants(Kind::Scarf) && o.p.owns.as_ref().is_some_and(|(w, _)| w.scarf.is_some());
                        if good {
                            // any fabric at all (user: "random fabric and not match the prior": odd mittens are funny)
                            let avoid: Vec<String> = o.p.owns.as_ref().map(|(w, _)| w.scarf.iter().map(|(c, _)| c.recipe()).chain(w.mittens.iter().map(|c| c.recipe())).collect::<Vec<String>>()).unwrap_or_default()
                                .into_iter().chain(o.p.worn.spots.iter().filter_map(|sp| sp.item.as_ref().map(|g| g.cloth.recipe()))).collect();
                            let mut cloth = crate::fabric::Cloth::plain(crate::fabric::RED);
                            for _ in 0..8 {
                                let fit = crate::fabric::Outfit::roll(self.rng.fork());
                                cloth = match (self.rng.unit() * 3.0) as u32 { 0 => fit.coat, 1 => fit.legs, _ => fit.hat };
                                if !avoid.contains(&cloth.recipe()) { break; }
                            }
                            // what was missing, if anything; else a surprise (a second scarf, or a spare mitten)
                            let hands = self.elves[j].p.worn.wants(Kind::Mitten);
                            let scarf = neck || (!hands && self.rng.unit() < 0.5) || (!neck && !hands && self.elves[j].p.worn.wants(Kind::Scarf));
                            let g = if scarf { crate::wear::Garment { kind: Kind::Scarf, cloth, length: 0.25 + 0.15 * self.rng.unit(), owner } }
                                    else { crate::wear::Garment { kind: Kind::Mitten, cloth, length: 0.0, owner } };
                            if let Err(g) = self.elves[j].p.worn.put_on(g) { self.one_too_many(j, g); }
                            let o = &mut self.elves[j];
                            o.feeling = appraise(o.feeling, &o.temper, Event { bang: 0.5, good: 0.7 }, Role::Victim);
                            let e = &mut self.elves[i];
                            e.feeling = appraise(e.feeling, &e.temper, Event { bang: 0.4, good: 0.7 }, Role::Doer);
                            self.tally.gifts += 1;
                        } else {
                            let o = &mut self.elves[j];
                            o.feeling = appraise(o.feeling, &o.temper, Event { bang: 0.5, good: -0.6 }, Role::Victim);
                            o.carry = Some(Carry::Coal);
                            let e = &mut self.elves[i];
                            e.feeling = appraise(e.feeling, &e.temper, Event { bang: 0.4, good: -0.6 }, Role::Doer);
                            self.tally.coal += 1;
                            let oat = self.elves[j].p.at;
                            let fire = self.barrels.all.iter()
                                .filter(|b| (b.x - self.cam.x).abs() < 0.9 * self.cam.half_width_at(b.z, self.aspect) && (b.x - oat.x).abs() < FIRE_RANGE)
                                .min_by(|a, b| (a.x - oat.x).abs().total_cmp(&(b.x - oat.x).abs()))
                                .map(|b| (b.id, Vec2::new(b.x + if oat.x < b.x { -0.38 } else { 0.38 }, b.z + 0.15)));
                            self.elves[j].plan = match fire {
                                Some((barrel, spot)) => Plan::Stoke { barrel, at: spot, since: None },
                                None => {
                                    self.elves[j].carry = None;
                                    self.launch(What::Coal, [oat.x, self.ground.height(oat.x, oat.y) + 0.4, oat.y - 0.1], [0.0, 0.3, -0.2]);
                                    Plan::Idle { until: now + 4.0 }
                                }
                            };
                        }
                        let to = self.random_spot(Some(id));
                        self.elves[i].plan = Plan::Wander { to };
                    },
                }
            }
            Plan::Stoke { barrel, at: spot, since } => {
                if self.barrels.all.iter().all(|b| b.id != barrel) {
                    // the fire scrolled away: drop it in the snow
                    self.elves[i].carry = None;
                    self.launch(What::Coal, [at.x, self.ground.height(at.x, at.y) + 0.4, at.y - 0.1], [0.0, 0.3, -0.2]);
                    let to = self.random_spot(Some(id)); self.elves[i].plan = Plan::Wander { to }; return;
                }
                match since {
                    None => if Green::reached(at, spot, 0.05) { self.elves[i].plan = Plan::Stoke { barrel, at: spot, since: Some(now) }; },
                    Some(t0) => {
                        let t = now - t0;
                        if t > 0.5 && self.elves[i].carry == Some(Carry::Coal) {
                            self.elves[i].carry = None;
                            if let Some(b) = self.barrels.all.iter_mut().find(|b| b.id == barrel) { b.stoke(); }
                            self.tally.stoked += 1;
                        } else if t > 4.0 {
                            let to = self.random_spot(Some(id));
                            self.elves[i].plan = Plan::Wander { to };
                        }
                    }
                }
            }
            Plan::Unsnag { tree, stand, since, done, climb } => {
                let owner = self.elves[i].p.owns.as_ref().map(|o| o.1);
                let Some(j) = self.grove.pines.iter().position(|p| p.id == tree && p.garlands.iter().any(|g| Some(g.scarf.owner) == owner) || (p.id == tree && done)) else {
                    let to = self.random_spot(Some(id)); self.elves[i].plan = Plan::Wander { to }; return;
                };
                match since {
                    None => if Green::reached(at, stand, 0.05) { self.elves[i].plan = Plan::Unsnag { tree, stand, since: Some(now), done, climb }; },
                    Some(t0) => {
                        let t = now - t0 - climb / RISE;
                        if !done && t > 1.0 {
                            if let Some(k) = self.grove.pines[j].garlands.iter().position(|g| Some(g.scarf.owner) == owner) {
                                let g = self.grove.pines[j].garlands.remove(k);
                                self.tally.unsnagged += 1;
                                if let Err(sc) = self.elves[i].p.worn.put_on(g.scarf) { self.one_too_many(i, sc); }
                            }
                            self.elves[i].plan = Plan::Unsnag { tree, stand, since, done: true, climb };
                        } else if t > REACH_TIME + climb / DROP {
                            let to = self.random_spot(Some(id));
                            self.elves[i].plan = Plan::Wander { to };
                        }
                    }
                }
            }
            Plan::Throw { target, pile, at: spot, since, thrown, volley } => {
                let Some(j) = self.elves.iter().position(|e| e.id == target && !e.leaving()) else {
                    let to = self.random_spot(Some(id)); self.elves[i].plan = Plan::Wander { to }; return;
                };
                match since {
                    None => if Green::reached(at, spot, 0.05) { self.elves[i].plan = Plan::Throw { target, pile, at: spot, since: Some(now), thrown, volley }; },
                    Some(t0) => {
                        let t = now - t0;
                        let has_pile = pile.is_some_and(|p| self.snowballs.piles.iter().any(|q| q.id == p && q.has_balls()));
                        let scoop = if has_pile || thrown { SCOOP_PILE } else { SCOOP_BARE };
                        if !thrown && t > scoop + WINDUP {
                            // the ball leaves its raised hand for the target's middle
                            let e = &self.elves[i];
                            let h = e.design.genome.get(crate::genome::EG::Height);
                            let from = [e.p.at.x, e.p.lift + 0.95 * h, e.p.at.y - 0.05];
                            let o = &self.elves[j];
                            let oh = o.design.genome.get(crate::genome::EG::Height);
                            let to = [o.p.at.x, o.p.lift + 0.5 * oh, o.p.at.y];
                            let dist = o.p.at.sub(at).len();
                            let ball = Ball::thrown(from, to, 0.12 + 0.05 * dist, &mut self.rng, id, target, volley);
                            self.snowballs.flying.push(ball);
                            if let Some(p) = pile.and_then(|p| self.snowballs.piles.iter_mut().find(|q| q.id == p)) { p.balls = p.balls.saturating_sub(1); }
                            self.elves[i].plan = Plan::Throw { target, pile, at: spot, since, thrown: true, volley };
                        } else if thrown && t > scoop + WINDUP + FOLLOW {
                            // watch how it went
                            let e = &mut self.elves[i];
                            e.plan = Plan::Idle { until: now + 2.5 };
                            e.look = Some(target);
                        }
                    }
                }
            }
            Plan::Warm { barrel, at: spot, since } => {
                let gone = self.barrels.all.iter().all(|b| b.id != barrel);
                let done = match since {
                    None => { if Green::reached(at, spot, 0.05) { self.elves[i].plan = Plan::Warm { barrel, at: spot, since: Some(now) }; } false }
                    Some(t0) => { let t = now - t0; (t > WARM_MIN && self.elves[i].p.chill < 0.05) || t > WARM_MAX || old }
                };
                if gone || done {
                    let to = self.random_spot(Some(id));
                    let e = &mut self.elves[i];
                    e.plan = Plan::Wander { to };
                    e.warm_cool = WARM_COOL;
                }
            }
            Plan::Fetch { item } => {
                // gone (kicked away out of sight, or someone else has it): carry on
                match self.loose.iter().position(|l| l.id == item && !l.flying) {
                    None => { let to = self.random_spot(Some(id)); self.elves[i].plan = Plan::Wander { to }; }
                    Some(k) => if Vec2::new(self.loose[k].at[0], self.loose[k].at[2]).sub(at).len() < 0.12 {
                        let l = self.loose.remove(k);
                        if let What::Garment(g) = l.what {
                            self.tally.fetched += 1;
                            if let Err(g) = self.elves[i].p.worn.put_on(g) { self.one_too_many(i, g); }
                        }
                        let to = self.random_spot(Some(id));
                        self.elves[i].plan = Plan::Wander { to };
                    },
                }
            }
            Plan::Leave { .. } | Plan::TurnOut | Plan::Hide { .. } | Plan::Crook { .. } => {}
        }
    }

    // roadmap: move and pose one elf. Where it's headed (its wander target,
    // its meeting spot, the way off stage), it turns toward and steps at its
    // gait's pace; otherwise it stands. Chatting, it attends to its partner
    // (turns to face them, head first) and the talker waves an arm; standing
    // about, it half-turns toward whoever it's watching; walking, it looks
    // where it's going. Fades: in over its first steps, out over its last.
    fn act(&mut self, i: usize, dt: f32, wind: f32) {
        let eyes_of = |g: &Green, id: Option<u64>| id.and_then(|id| g.elves.iter().find(|e| e.id == id)).map(|e| e.p.eyes());
        let (target, partner) = match self.elves[i].plan {
            Plan::Wander { to } | Plan::Leave { to } | Plan::Hide { to } => (Some(to), None),
            Plan::Meet { at, with, .. } => (Some(at), Some(with)),
            Plan::Chat { with, .. } => (None, Some(with)),
            Plan::Idle { .. } | Plan::TurnOut => (None, None),
            Plan::Chase { penguin, .. } => (self.penguins.iter().find(|p| p.body.id == penguin).map(|p| p.body.at), None),
            Plan::Down { .. } => (None, None),
            Plan::ChaseDeer { deer, .. } => (self.deer.all.iter().find(|s| s.body.id == deer).map(|s| s.body.at), None),
            Plan::PlaceBox { at, since: None, .. } => (Some(at), None),
            Plan::Yorick { head, since: None, .. } => (self.bears.rollers.iter().find(|r| r.id == head).map(|r| r.at), None),
            Plan::Yorick { stage, .. } => (Some(stage), None),
            Plan::Audience { actor } => (None, Some(actor)),
            Plan::Rug { skirt, grip: false, .. } => (self.bears.skirts.iter().find(|s| s.id == skirt).map(|s| { let side = if self.elves[i].p.at.x < s.at.x { -1.0 } else { 1.0 }; Vec2::new(s.at.x + side * 0.5, s.at.y) }), None),
            Plan::Rug { tree, .. } => (self.grove.pines.iter().find(|p| p.id == tree).map(|p| { let side = if self.elves[i].p.at.x < p.x { -1.0 } else { 1.0 }; Vec2::new(p.x + side * 0.6, p.z) }), None),
            Plan::Haul { tree, grip: false, .. } => (self.grove.pines.iter().find(|p| p.id == tree).map(|p| Vec2::new(p.x, p.z - 0.25)), None),
            Plan::Haul { barrel, .. } => (self.barrels.all.iter().find(|b| b.id == barrel).map(|b| { let side = if self.elves[i].p.at.x < b.x { -1.0 } else { 1.0 }; Vec2::new(b.x + side * 0.6, b.z) }), None),
            Plan::Kindle { gift, grip: false, .. } => (self.gifts.all.iter().find(|b| b.id == gift).map(|b| { let side = if self.elves[i].p.at.x < b.at.x { -1.0 } else { 1.0 }; Vec2::new(b.at.x + side * 0.3, b.at.y) }), None),
            Plan::Kindle { barrel, .. } => (self.barrels.all.iter().find(|b| b.id == barrel).map(|b| { let side = if self.elves[i].p.at.x < b.x { -1.0 } else { 1.0 }; Vec2::new(b.x + side * 0.55, b.z) }), None),
            Plan::OpenBox { gift, since: None } => (self.gifts.all.iter().find(|b| b.id == gift).map(|b| Vec2::new(b.at.x, b.at.y - 0.28)), None),
            Plan::PlaceBox { .. } | Plan::OpenBox { .. } | Plan::BoxSit { .. } | Plan::Play { .. } | Plan::Eaten { .. } | Plan::Crook { .. } => (None, None),
            Plan::Ride { mount, on: false, .. } => (self.penguins.iter().find(|p| p.body.id == mount).map(|p| p.body.at), None),
            Plan::Ride { .. } => (None, None),
            Plan::Give { target, since: None } => (self.elves.iter().find(|o| o.id == target).map(|o| {
                // stand just to its side, toward the giver
                let side = if self.elves[i].p.at.x < o.p.at.x { -0.4 } else { 0.4 };
                Vec2::new(o.p.at.x + side, o.p.at.y)
            }), None),
            Plan::Give { .. } => (None, None),
            Plan::Stoke { at, since: None, .. } => (Some(at), None),
            Plan::Stoke { .. } => (None, None),
            Plan::Unsnag { stand, since: None, .. } => (Some(stand), None),
            Plan::Unsnag { .. } => (None, None),
            Plan::Throw { at, since: None, .. } => (Some(at), None),
            Plan::Throw { .. } => (None, None),
            Plan::Warm { at, since: None, .. } => (Some(at), None),
            Plan::Warm { .. } => (None, None),
            Plan::Fetch { item } => (self.loose.iter().find(|l| l.id == item).map(|l| Vec2::new(l.at[0], l.at[2])), None),
            Plan::Decorate { stand, since: None, .. } => (Some(stand), None),
            Plan::Decorate { .. } => (None, None),
        };
        // wherever it's headed, it stays on the stage's depth (session 3: an elf walking out to mount a penguin followed it off the back)
        let target = target.map(Green::on_stage);
        // decorating: where the slot is (to look at it), and how far into the reach
        let deco = match self.elves[i].plan {
            Plan::Decorate { tree, slot, since, climb, .. } => self.grove.pines.iter().find(|p| p.id == tree)
                .map(|p| (p.slot_world(slot as usize), since.map(|t0| self.now - t0), p.slot_world(slot as usize)[1] - p.base, climb)),
            // reaching for its scarf in the garland: the same climb and reach
            Plan::Unsnag { tree, since, climb, .. } => {
                let owner = self.elves[i].p.owns.as_ref().map(|o| o.1);
                self.grove.pines.iter().find(|p| p.id == tree).and_then(|p| {
                    let g = p.garlands.iter().find(|g| Some(g.scarf.owner) == owner)?;
                    let w = [p.x, p.base + g.ly * p.h, p.z - 0.05];
                    Some((w, since.map(|t0| self.now - t0), w[1] - p.base, climb))
                })
            }
            _ => None,
        };
        let watching = if partner.is_some() && target.is_none() { partner } else { self.elves[i].look };
        // poor Yorick: the actor's time into its performance, and where the head it holds is; an audience's time into the show it's watching
        let (yorick, skull) = match self.elves[i].plan {
            Plan::Yorick { head, since: Some(t0), .. } => (Some(self.now - t0), self.bears.rollers.iter().find(|r| r.id == head).and_then(|r| r.held.map(|(_, y)| [r.at.x, y, r.at.y]))),
            _ => (None, None),
        };
        let show = match self.elves[i].plan { Plan::Audience { actor } => self.yorick_t(actor), _ => None };
        let fire = match self.elves[i].plan { Plan::Warm { barrel, since: Some(_), .. } => self.barrels.all.iter().find(|b| b.id == barrel).map(|b| b.fire()), _ => None };
        let mark = match self.elves[i].plan { Plan::Throw { target, since: Some(_), .. } | Plan::Give { target, since: Some(_) } => Some(target), _ => None };
        let seat = match self.elves[i].plan { Plan::BoxSit { gift, .. } => self.box_seat(gift), _ => None };
        let riding = match self.elves[i].plan {
            Plan::Ride { mount, on: true, .. } => self.penguins.iter().find(|p| p.body.id == mount).map(|p| (p.body.at, p.body.lift, p.body.h, p.body.yaw)),
            _ => None,
        };
        let glare = self.elves[i].glare.filter(|g| g.1 > self.now).map(|g| g.0);
        let look_at = match (deco, fire) {
            _ if skull.is_some() => skull,
            (Some((w, _, _, _)), _) => Some(w),
            (None, Some(f)) => Some(f),
            _ => eyes_of(self, mark.or(glare)).or_else(|| eyes_of(self, watching)),
        };
        let throw_t = match self.elves[i].plan {
            Plan::Throw { since: Some(t0), pile, thrown, .. } => {
                let has_pile = pile.is_some_and(|p| self.snowballs.piles.iter().any(|q| q.id == p && q.has_balls()));
                Some((self.now - t0, if has_pile || thrown { SCOOP_PILE } else { SCOOP_BARE }))
            }
            _ => None,
        };
        // the heat: anyone near a barrel warms (whatever they're doing there)
        let by_fire = self.barrels.all.iter().any(|b| Vec2::new(b.x, b.z).sub(self.elves[i].p.at).len() < WARM_NEAR);
        let ground_h = |x: f32, z: f32| self.ground.height(x, z);
        let e = &mut self.elves[i];
        // roadmap: a pine in tow drags its hauler down to lurching, short-paced
        // heaves (about a third of its walk, surging and stalling); after, it's
        // winded, its pace coming back over WINDED (user: "quite severely
        // effected by the tree drag... a minute long recovery to normal")
        let now_t = self.now;
        let hauling = matches!(e.plan, Plan::Haul { grip: true, .. });
        let towing = matches!(e.plan, Plan::Kindle { grip: true, .. }); // an empty box: light, but awkward
        let winded = ((e.winded_until - now_t) / WINDED).clamp(0.0, 1.0);
        let haul_pace = if hauling { 0.18 + 0.32 * (now_t * 2.4 + e.id as f32).sin().max(0.0) } else if towing { 0.6 } else { 1.0 - 0.5 * winded };
        let steps = STEPS_PER_S * e.gait.cadence * if hauling { 0.7 } else { 1.0 - 0.3 * winded };
        let mut walking = false;
        // roadmap: the watchdog (user, session 3: "fall back code that nudges or
        // reinvigorates any actor that stays still too long"). Headed somewhere
        // (not there yet, feet on the snow) but not having moved from where it
        // was STALL seconds ago (held at a wall: the stage's depth, a fire's
        // warmth, a spot it can't reach), it gives up on that and looks about
        // for something else to do. And progress, not just motion (session 3:
        // two elves shoving round one spot kept moving, so the first never
        // fired): a goal it hasn't come GAIN nearer to in NO_GAIN seconds is
        // given up too. A goal that jumps (a new plan, or a quarry on the
        // move) starts the count again, so chases keep their own clocks.
        match target {
            Some(to) if to.sub(e.p.at).len() > 0.02 && e.hoist < 0.05 && !matches!(e.plan, Plan::Down { .. } | Plan::Eaten { .. }) => {
                if e.p.at.sub(e.anchor).len() > 0.05 { e.anchor = e.p.at; e.still_for = 0.0; } else { e.still_for += dt; }
                let d = to.sub(e.p.at).len();
                if to.sub(e.goal).len() > 0.3 { e.goal = to; e.best = d; e.no_gain = 0.0; }
                else if d < e.best - GAIN { e.best = d; e.no_gain = 0.0; }
                else { e.no_gain += dt; }
                if e.still_for > STALL || e.no_gain > NO_GAIN {
                    if e.still_for > STALL { self.tally.unstuck += 1; } else { self.tally.gave_up += 1; }
                    e.still_for = 0.0;
                    e.no_gain = 0.0;
                    e.best = f32::MAX;
                    e.plan = Plan::Idle { until: now_t + 0.5 };
                }
            }
            _ => { e.anchor = e.p.at; e.still_for = 0.0; e.goal = e.p.at; e.best = f32::MAX; e.no_gain = 0.0; }
        }
        if let Some(to) = target {
            let d = to.sub(e.p.at);
            if d.len() > 1e-3 {
                walking = true;
                if let Some(f) = facing(e.p.at, to, How::Strut) {
                    let turn = wrap(f - e.p.yaw);
                    e.p.yaw = wrap(e.p.yaw + turn.clamp(-TURN_RATE * dt, TURN_RATE * dt));
                }
                let speed = STEP_LEN * e.gait.stride * steps * e.walker.jitter().tempo.min(1.3) * haul_pace;
                let step = (speed * dt).min(d.len());
                e.p.at = e.p.at.add(d.norm().scale(step));
                if e.fading_in {
                    e.p.fade = (e.p.fade + step / FADE_LEN).min(1.0);
                    e.fading_in = e.p.fade < 1.0;
                }
                if let Plan::Leave { .. } = e.plan { e.p.fade = e.p.fade.min((d.len() / FADE_LEN).min(1.0)); }
            }
        }
        e.walk += ((walking as u8 as f32) - e.walk) * (1.0 - (-6.0 * dt).exp());
        e.walker.advance(&e.gait, steps, e.walk, dt);
        let side = show_yaw(e.p.yaw, e.p.side).sin().abs();
        let pose = elf_pose(e.walker.phase, &e.gait, side, e.walk, 0.0, e.walker.jitter());
        e.p.root = Vec2::new(pose.root_dx, pose.root_dy);
        e.p.root_tilt = pose.root_tilt;
        e.p.aims.copy_from_slice(&pose.aims);
        e.p.twist = pose.twist;
        // a talker's arms wave a little (the near one more)
        if e.talking {
            let t = self.now + (e.id % 7) as f32;
            e.p.aims[ARM_L as usize] += -0.25 * (t * 3.1).sin().max(0.0) - 0.1;
            e.p.aims[ARM_R as usize] += 0.45 * (t * 2.3).sin().max(0.0) + 0.1;
        }
        // roadmap: the reach. Over REACH_TIME: the bauble comes out (from
        // behind its back, or its belly: magic; at 32 px it simply appears in
        // hand), the arm on the slot's side of the screen swings up, holds
        // while the bauble is hung, and comes down. A slot above its plain
        // reach takes a hop at the top.
        // roadmap: the climb. Its strings fade in and lift it up the pine's
        // front in tugs (RISE a second), hold it there for the reach, then let
        // it down (DROP a second) to a little bounce in the snow; the strings
        // fade once it's down. The reach's clock starts at the top.
        let strings_on: f32 = if self.strings { 1.0 } else { 0.0 };
        let mut deco = deco;
        if let Some((_, Some(t), _, climb)) = deco {
            let rise = climb / RISE;
            let hold = rise + REACH_TIME;
            e.hoist = if climb <= 0.0 { 0.0 }
                else if t < rise { climb * smooth(t / rise) + 0.03 * (t * 9.0).sin() * (1.0 - t / rise) }
                else if t < hold { climb }
                else { climb * (1.0 - ((t - hold) / (climb / DROP)).clamp(0.0, 1.0)) };
            if let Some(d) = deco.as_mut() { d.1 = Some(t - rise); d.2 -= e.hoist; }
        } else {
            e.hoist *= (-6.0 * dt).exp();
        }
        // snug in a box: sunk to the chest in it (its front hides the legs), arms on its edges, warming
        if let Some((spot, size)) = seat {
            e.p.at = spot;
            e.p.root = Vec2::new(e.p.root.x, e.p.root.y - 0.2 * size);
            e.p.yaw *= 1.0 - (1.0 - (-3.0 * dt).exp());
            e.p.aims[ARM_L as usize] -= 0.5;
            e.p.aims[ARM_R as usize] += 0.5;
            e.p.warmth += (1.0 - e.p.warmth) * (1.0 - (-0.3 * dt).exp());
            if e.p.warmth > 0.8 { e.warm_until = self.now + WARM_HOLD; }
            e.hoist = 0.0;
        }
        // roadmap: the crook (the bears' yard, at CROOK_AT: user, "a kindness"):
        // it startles and stands while the crook reaches in over HOOK_IN, then
        // it's hauled off sideways, faster and faster up to YANK, lifted off
        // its feet a little, as the penguins are.
        if let Plan::Crook { since, side } = e.plan {
            let t = self.now - since;
            e.flinch = e.flinch.max(0.3);
            if t > HOOK_IN {
                let v = (2.0 + 12.0 * (t - HOOK_IN)).min(YANK);
                e.p.at.x += side * v * dt;
                e.hoist = 0.12 * ((t - HOOK_IN) * 4.0).min(1.0);
            }
        }
        // behind the bear: fading from the world (out of sight in any case)
        if let Plan::Eaten { since } = e.plan {
            e.p.fade = (1.0 - (self.now - since) / 1.5).clamp(0.0, 1.0);
            e.hoist = 0.0;
        }
        // playing: facing us, arms up to the instrument, bobbing out of time
        if let Plan::Play { horn, .. } = e.plan {
            e.p.yaw *= 1.0 - (1.0 - (-3.0 * dt).exp());
            if horn == crate::giftbox::Horn::Maraca {
                // a maraca in each fist (session 3: "shake shake shake"): arms out and up, each shaking on its own beat
                let t = self.now * (9.0 + (e.id % 3) as f32);
                e.p.aims[ARM_L as usize] -= 2.6 + 0.4 * t.sin();
                e.p.aims[ARM_R as usize] += 2.6 + 0.4 * (t * 1.13 + 1.7).sin();
            } else {
                let t = self.now * (3.0 + (e.id % 5) as f32 * 0.7);
                e.p.aims[ARM_L as usize] -= 0.6 + 0.15 * t.sin();
                e.p.aims[ARM_R as usize] += 0.6 + 0.15 * (t * 1.3).cos();
            }
        }
        // riding a penguin like a sled: standing on its back, arms out for balance
        if let Some((m_at, m_lift, m_h, m_yaw)) = riding {
            // surfing it like a board: side-on to the way it goes, turned so we see a face
            e.p.at = Vec2::new(m_at.x, (m_at.y - 0.05).clamp(Z_NEAR, Z_FAR + 0.3)); // a hair nearer us: drawn standing on it
            e.hoist = 0.3 * m_h;
            let stance = crate::penguin::wrap(m_yaw + std::f32::consts::FRAC_PI_2);
            e.p.yaw = if stance.abs() <= std::f32::consts::FRAC_PI_2 { stance } else { crate::penguin::wrap(m_yaw - std::f32::consts::FRAC_PI_2) };
            e.p.aims[ARM_L as usize] -= 1.1;
            e.p.aims[ARM_R as usize] += 1.1;
            let _ = m_lift;
        }
        // roadmap: the haul's pose. Hauling: bent hard into it, away from the
        // pine (the hips tip toward the way it goes; the chest more), both arms
        // swept back and down to the trunk behind it, the body bobbing with
        // each heave. Winded after: standing, hands on knees, heaving for
        // breath; walking, stooped; both ease off over the minute.
        {
            let dir = if e.p.yaw.sin() >= 0.0 { 1.0 } else { -1.0 };
            use crate::pantin::{LEG_L, LEG_R};
            // (a positive swing turns a card counter-clockwise on screen: leaning toward +x is a negative one,
            // and it carries a hanging limb's tip back toward -x)
            use green_bear::{SOLILOQUY, APPLAUSE, BOW};
            if let Some(t) = yorick {
                // roadmap: Yorick's actor. Speaking: the head held out before it at
                // arm's length (the near-front arm level), the free arm sweeping
                // slow and grand, mouth going. The applause: a hand to its chest,
                // a little nod. The bow: folded deep at the waist, the head
                // lowered in its hand as it melts, the free arm swept wide.
                // (an arm's aim toward +dir swings it the way the elf faces: +dir; behind it: -dir)
                // playing to the house: cheated out to three-quarters toward us; for the bow,
                // turned to profile (a paper puppet can't bow at the lens), folding forward
                let bowing = t >= SOLILOQUY + APPLAUSE;
                if !walking { let want = dir * if bowing { 1.35 } else { 0.55 }; e.p.yaw += (want - e.p.yaw) * (1.0 - (-5.0 * dt).exp()); }
                e.p.aims[ARM_R as usize] = dir * 1.35;
                if t < SOLILOQUY {
                    let sweep = 0.5 + 0.5 * (t * 1.1 + 0.6 * (t * 0.37).sin()).sin();
                    e.p.aims[ARM_L as usize] = -dir * (0.5 + 1.4 * sweep);
                    e.p.aims[1] += -dir * 0.08 * (t * 0.8).sin();
                    e.talking = true;
                } else if !bowing {
                    // the applause: a hand to its heart, a little nod
                    e.talking = false;
                    e.p.aims[ARM_L as usize] = dir * 0.65;
                    e.p.aims[1] -= dir * 0.12 * ((t - SOLILOQUY) * 4.0).sin().max(0.0);
                } else {
                    e.talking = false;
                    let b = (((t - SOLILOQUY - APPLAUSE) / BOW) * std::f32::consts::PI).sin().max(0.0);
                    e.p.aims[1] -= dir * 1.05 * b;
                    e.p.root = Vec2::new(e.p.root.x, e.p.root.y - 0.03 * b);
                    e.p.aims[ARM_R as usize] = dir * (1.35 - 0.7 * b);
                    e.p.aims[ARM_L as usize] = -dir * (0.4 + 1.1 * b);
                }
            } else if let Some(t) = show {
                // the audience: rapt through the speech; clapping at the end (the hands meeting before the chest)
                if t > SOLILOQUY && t < SOLILOQUY + APPLAUSE + 0.4 {
                    let c = (self.now * 14.0 + e.id as f32).sin();
                    e.p.aims[ARM_L as usize] = -(0.95 + 0.25 * c);
                    e.p.aims[ARM_R as usize] = 0.95 + 0.25 * c;
                }
            } else if hauling {
                // the hips barely tip; the chest bends hard toward the fire; legs pushing back; arms trailing to the trunk
                let heave = (now_t * 2.4 + e.id as f32).sin().max(0.0);
                e.p.root_tilt -= dir * (0.12 + 0.05 * heave);
                e.p.root = Vec2::new(e.p.root.x, e.p.root.y - 0.03 - 0.02 * heave);
                e.p.aims[1] -= dir * (0.75 + 0.12 * heave);
                e.p.aims[LEG_L as usize] -= dir * 0.12;
                e.p.aims[LEG_R as usize] -= dir * 0.12;
                e.p.aims[ARM_L as usize] = -dir * (0.35 + 0.1 * heave);
                e.p.aims[ARM_R as usize] = -dir * (0.25 + 0.1 * heave);
            } else if matches!(e.plan, Plan::Rug { grip: true, .. }) {
                // a rug's light: an ordinary walk, the near arm back holding its edge
                e.p.aims[ARM_L as usize] = -dir * 0.55;
            } else if winded > 0.0 {
                let gasp = (now_t * 5.5 + e.id as f32).sin();
                if e.walk < 0.3 {
                    // hands on knees: folded at the waist, arms reaching down the fronts of its legs, heaving
                    let w = (winded * 1.6).min(1.0);
                    e.p.root_tilt -= dir * 0.15 * w;
                    e.p.root = Vec2::new(e.p.root.x, e.p.root.y - (0.05 + 0.012 * gasp) * w);
                    e.p.aims[1] -= dir * (1.05 + 0.06 * gasp) * w;
                    e.p.aims[ARM_L as usize] = dir * 1.3 * w;
                    e.p.aims[ARM_R as usize] = dir * 1.2 * w;
                } else {
                    // stooped, arms dangling
                    e.p.aims[1] -= dir * (0.45 + 0.04 * gasp) * winded;
                    e.p.root = Vec2::new(e.p.root.x, e.p.root.y - 0.02 * winded);
                    if e.carry.is_none() {
                        e.p.aims[ARM_L as usize] = e.p.aims[ARM_L as usize] * (1.0 - 0.7 * winded) + dir * 0.45 * winded;
                        e.p.aims[ARM_R as usize] = e.p.aims[ARM_R as usize] * (1.0 - 0.7 * winded) + dir * 0.45 * winded;
                    }
                }
            }
        }
        // roadmap: bowled over (user, session 3: "ragdoll them on the ground all
        // akimbo but intact"). The hips' card turns a quarter over toward the
        // side it fell (quick: 0.3 s) and drops to the snow, the body laid
        // along the ground, face up to us; every limb is flung up off the snow
        // by its own lot (arms wildly, legs less, the head lolling), twitching
        // now and then; in its last 0.6 s it rolls back up onto its feet.
        if let Plan::Down { since, until, side } = e.plan {
            let now = self.now;
            let k = smooth((now - since) / 0.3).min(smooth((until - now) / 0.6));
            e.p.root_tilt = side * std::f32::consts::FRAC_PI_2 * k;
            e.p.root = Vec2::new(e.p.root.x * (1.0 - k) + side * 0.25 * k, e.p.root.y * (1.0 - k) + (0.24 - crate::pantin::ELF_HIP_HEIGHT) * k);
            e.p.yaw *= 1.0 - k;
            e.hoist = 0.0;
            let mut lot = crate::sim::Rng::new(e.id ^ (since * 10.0) as u64);
            for (j, a) in e.p.aims.iter_mut().enumerate() {
                let fling = match j as u8 { ARM_L | ARM_R => 0.9 + 1.5 * lot.unit(), crate::pantin::LEG_L | crate::pantin::LEG_R => 0.25 + 0.9 * lot.unit(), crate::pantin::HEAD => 0.5 * lot.signed(), _ => 0.3 * lot.signed() };
                let twitch = 0.15 * ((now * (3.0 + 2.0 * lot.unit()) + j as f32).sin()).max(0.0) * (((now * 0.7 + j as f32 * 1.3).sin()) > 0.6) as u8 as f32;
                *a = *a * (1.0 - k) + side * (fling + twitch) * k;
            }
        }
        e.p.strings = strings_on.max(if riding.is_some() || e.down() { 0.0 } else { (e.hoist / 0.25).min(1.0) });
        if let Some((w, Some(t), _, _)) = deco {
            let up = smooth(t / 0.5) * (1.0 - smooth((t - 1.3) / 0.5));
            // roadmap: the reach (session 3: "lands far enough from target often
            // enough to look a little sloppy"; it was a fixed swing, and from
            // behind the far hand reached). The slot where it's drawn on screen
            // (the pine's own projection); the hand whose shoulder is nearer it,
            // chosen once. The arm takes a set pose, out toward the slot and
            // RAISE up (or at the slot, if it's lower), so the reach shows clear
            // of hat and hair; the body does the lining up (below). Early on,
            // each frame: where the arm will point once swung to its aim (pose +
            // the added swing, less where it is now: the swing lags), its screen
            // angle about the shoulder against the pose's (atan2 both: no
            // infinities), the added swing corrected by half the difference;
            // which way a swing turns it on screen is found by trying a little
            // more (a turned-away puppet is mirrored, a side-on one squashed).
            let slot_px = match e.plan {
                Plan::Decorate { tree, slot, .. } => self.grove.pines.iter().find(|p| p.id == tree).and_then(|p| p.slot_screen(&self.cam, slot as usize)),
                _ => None,
            }.or_else(|| self.cam.project(w[0], w[1], w[2]));
            let past = crate::pine::BAUBLE_R;
            let mut r = match e.reach {
                Some(r) => r,
                None => {
                    let near = |left: bool| match (e.p.arm_screen(&self.cam, left, 0.0, past), slot_px) { (Some((s, _)), Some(q)) => s.sub(q).len(), _ => f32::MAX };
                    let left = near(true) < near(false);
                    let arm = if left { ARM_L } else { ARM_R } as usize;
                    Reach { left, add: if left { -2.5 } else { 2.5 }, float: 0.0, sag: 0.0, last_aim: e.p.aims[arm], last_swing: e.p.swing_angles()[arm] }
                }
            };
            let left = r.left;
            let arm = if left { ARM_L } else { ARM_R } as usize;
            // square to the tree, back to us, before and while reaching: a
            // side-on paper arm is a line on the screen (it walked in sideways)
            let turn = wrap(std::f32::consts::PI - e.p.yaw);
            e.p.yaw = wrap(e.p.yaw + turn.clamp(-2.0 * TURN_RATE * dt, 2.0 * TURN_RATE * dt));
            // the sag: a limp arm at rest hangs short of its aim (gravity on a
            // soft brad); learnt whenever the arm is nearly still, so "where it
            // will be" is the aim plus the sag
            let swing = e.p.swing_angles()[arm];
            if (swing - r.last_swing).abs() < 0.4 * dt && up > 0.3 { r.sag += 0.3 * (wrap(swing - r.last_aim) - r.sag); }
            r.last_swing = swing;
            // where the arm will hang once it has swung to its aim (pose + the added swing + the sag, less where it is now)
            let pending = |r: &Reach| e.p.aims[arm] + r.add + r.sag - swing;
            // roadmap: then the body (user, session 3: "just moving the entire
            // actor about to line up the bauble with the spot"). Once the arm
            // is on its way (up past a third), the whole puppet slides across
            // and floats up or down on its strings, by the gap between the held
            // bauble and the slot on screen, turned to world units at its feet
            // (kx, ky: the magnification there). The arm stops steering at SET,
            // so by the hanging it's still and the body has caught it up (a
            // body chasing a hand that's still swinging was 0.05 elf heights
            // off; one steering by a predicted hand, 0.15: the limp arm sags). Moving the body moves shoulder and hand
            // alike, so the gap closes straight, whichever way the paper arm is
            // turned or squashed. A share a frame, at most SLIDE a second,
            // FLOAT_MAX in all; the float eases away once the bauble's hung.
            const SLIDE: f32 = 0.9;
            const SET: f32 = 0.55; // the arm's swing is set from here (the turn to the tree long done), and settles by the hanging at 1.0
            const FLOAT_MAX: f32 = 0.4;
            if let (Some(q), true) = (slot_px, up > 0.35 && t < 1.0) {
                let foot = self.cam.project(e.p.at.x, e.p.lift, e.p.at.y);
                let kx = foot.zip(self.cam.project(e.p.at.x + 1.0, e.p.lift, e.p.at.y)).map(|(f, g)| g.x - f.x);
                let ky = foot.zip(self.cam.project(e.p.at.x, e.p.lift + 1.0, e.p.at.y)).map(|(f, g)| g.y - f.y);
                if let (Some((_, hand)), Some(kx), Some(ky)) = (e.p.arm_screen(&self.cam, left, 0.0, past), kx, ky) {
                    if kx.abs() > 1e-5 && ky > 1e-5 {
                        let cap = SLIDE * dt;
                        let dx = (0.35 * (q.x - hand.x) / kx).clamp(-cap, cap);
                        let dy = (0.35 * (q.y - hand.y) / ky).clamp(-cap, cap);
                        e.p.at.x += dx;
                        r.float = (r.float + dy).clamp(-e.hoist, FLOAT_MAX);
                    }
                }
            } else if t >= 1.0 {
                r.float *= (-4.0 * dt).exp();
            }
            e.hoist += r.float;
            if let (Some(q), true) = (slot_px, t < SET) {
                let x0 = pending(&r);
                let ang = |x: f32| e.p.arm_screen(&self.cam, left, x, past).map(|(s, h)| (h.y - s.y).atan2(h.x - s.x));
                if let (Some(a0), Some(a1), Some((s, _))) = (ang(x0), ang(x0 + 0.05), e.p.arm_screen(&self.cam, left, x0, past)) {
                    let sense = if wrap(a1 - a0) >= 0.0 { 1.0 } else { -1.0 };
                    // a set pose: out toward the slot's side and RAISE up (lower if the slot is: it can float up, not sink)
                    let out = if q.x >= s.x { 1.0 } else { -1.0 };
                    let rise = (q.y - s.y).atan2((q.x - s.x).abs()).clamp(-1.2, RAISE);
                    let want = rise.sin().atan2(out * rise.cos());
                    r.add = (r.add + 0.5 * sense * wrap(want - a0)).clamp(-3.4, 3.4);
                }
            }
            let arm = arm as u8;
            e.p.aims[arm as usize] += r.add * up;
            r.last_aim = e.p.aims[arm as usize];
            e.reach = Some(r);
            // (the bauble in hand tinted as the pines' are, so it doesn't change colour as it's hung)
            e.p.held = if t > 0.2 && t < 1.0 && matches!(e.plan, Plan::Decorate { .. }) { Some((self.shop.ink(PinePart::Baubles, e.bauble), arm == ARM_L)) } else { None };
        } else {
            e.p.held = None;
            e.reach = None;
        }
        // chatting: turn to its stance (the eyes still find the partner); no auto-turn
        if let (Plan::Chat { .. }, Some(want)) = (e.plan, e.chat_yaw) {
            let turn = wrap(want - e.p.yaw);
            e.p.yaw = wrap(e.p.yaw + turn.clamp(-TURN_RATE * dt, TURN_RATE * dt));
        } else {
            e.chat_yaw = None;
        }
        // turning in from paper-thin, or out of the world
        let thin_to = if e.plan == Plan::TurnOut { 0.0 } else { 1.0 };
        e.p.thin = if thin_to > e.p.thin { (e.p.thin + FLIP_RATE * dt).min(1.0) } else { (e.p.thin - FLIP_RATE * dt).max(0.0) };
        // the fire's warmth: up quickly by the fire, held for WARM_HOLD after, then fading
        if by_fire {
            e.p.warmth += (1.0 - e.p.warmth) * (1.0 - (-0.5 * dt).exp());
            if e.p.warmth > 0.8 { e.warm_until = self.now + WARM_HOLD; }
        } else if self.now > e.warm_until {
            e.p.warmth -= e.p.warmth * (1.0 - (-dt / (WARM_FADE / 3.0)).exp());
        }
        if fire.is_some() {
            // hands out to the fire
            e.p.aims[ARM_L as usize] -= 0.7;
            e.p.aims[ARM_R as usize] += 0.7;
        }
        // roadmap: the throw. Scooping: a crouch, both arms down to the snow.
        // Winding up: the throwing arm (the right) swings up and back over the
        // head. Then the throw: it whips forward and down, and follows through.
        if let Some((t, scoop)) = throw_t {
            let h = e.design.genome.get(crate::genome::EG::Height);
            if t < scoop {
                let c = smooth(t / 0.25) * (1.0 - smooth((t - scoop + 0.25) / 0.25));
                e.p.root.y -= 0.07 * h * c;
                e.p.aims[ARM_L as usize] += 0.5 * c;
                e.p.aims[ARM_R as usize] -= 0.5 * c;
            } else if t < scoop + WINDUP {
                e.p.aims[ARM_R as usize] += 2.6 * smooth((t - scoop) / WINDUP);
            } else {
                let f = ((t - scoop - WINDUP) / 0.15).clamp(0.0, 1.0);
                e.p.aims[ARM_R as usize] += 2.6 - 3.3 * f;
            }
        }
        // flinching from a hit: a jolt, both arms flung up
        if e.flinch > 0.0 {
            let f = e.flinch / 0.6;
            e.p.root.y += 0.03 * f * (self.now * 40.0).sin();
            e.p.aims[ARM_L as usize] -= 1.3 * f;
            e.p.aims[ARM_R as usize] += 1.3 * f;
            e.flinch = (e.flinch - dt).max(0.0);
        }
        // carrying something: both arms forward to hold it; stoking: a toss onto the fire
        if e.carry.is_some() {
            e.p.aims[ARM_L as usize] -= 0.55;
            e.p.aims[ARM_R as usize] += 0.55;
        }
        if let Plan::Stoke { since: Some(t0), .. } = e.plan {
            let t = self.now - t0;
            e.p.aims[ARM_R as usize] += 1.8 * (1.0 - smooth((t - 0.3) / 0.3)) * smooth(t / 0.25);
        }
        e.p.attend = match e.plan { Plan::Give { since: Some(_), .. } => 1.0, Plan::Unsnag { since: Some(_), .. } => 1.0, Plan::Throw { since: Some(_), .. } => 1.0, Plan::Chat { .. } => 0.0, Plan::Decorate { since: Some(_), .. } => 1.0, Plan::Warm { since: Some(_), .. } => 1.0, Plan::Idle { .. } if look_at.is_some() => 0.5, _ => 0.0 };
        e.feeling = settle(e.feeling, &e.temper, dt);
        let ahead = { let (s, c) = e.p.yaw.sin_cos(); let eye = e.p.eyes(); [eye[0] + 3.0 * s, eye[1], eye[2] - 3.0 * c] };
        if let Some(f) = e.p.face.as_mut() {
            f.feeling = e.feeling;
            f.state.talking = e.talking;
            f.look_at = if walking && partner.is_none() { Some(ahead) } else { look_at };
            f.fond = if matches!(e.plan, Plan::Chat { .. }) { 0.5 } else { 0.0 };
            f.near = if matches!(e.plan, Plan::Chat { .. }) { 1.0 } else { 0.0 };
        }
        e.p.lift = ground_h(e.p.at.x, e.p.at.y) + e.hoist;
        e.p.step(dt, wind);
    }

    // roadmap: the pan leaves elves behind. One that has drifted far off the
    // trailing side (and isn't leaving) is moved, unseen, to just off the
    // leading side, and wanders back on: the stage streams with the camera.
    fn follow_pan(&mut self) {
        for i in 0..self.elves.len() {
            let (x, z) = (self.elves[i].p.at.x, self.elves[i].p.at.y);
            let half = self.cam.half_width_at(z, self.aspect).min(EDGE_MAX);
            if self.elves[i].leaving() || (x - self.cam.x).abs() < LOST * half + EDGE_PAD { continue; }
            let side = if x > self.cam.x { -1.0 } else { 1.0 };
            let id = self.elves[i].id;
            if matches!(self.elves[i].plan, Plan::Meet { .. } | Plan::Chat { .. }) {
                if let Plan::Meet { with, .. } | Plan::Chat { with, .. } = self.elves[i].plan { self.part(with); }
            }
            let to = self.random_spot(Some(id));
            let edge = self.edge(z);
            let e = &mut self.elves[i];
            e.p.at = Vec2::new(self.cam.x + side * edge, z);
            e.plan = Plan::Wander { to };
            e.talking = false;
            e.p.fade = 0.0;
            e.fading_in = true;
        }
    }
}

impl Green {
    // roadmap: looking up (user, session 3, Saturday: the aurora's spectacular
    // spells, about a tenth of the time, are "a look up or zoom out moment";
    // "slow camera moves are important"; then "a little more subtle ... less
    // is more"). While PULP's ] allows it, `up` heads for how strong the
    // aurora is past LOOK_UP_FROM (smoothstep to 1: a strong night leans back
    // a little, a spectacular one all the way), else 0; it follows through
    // two followers in series (LOOK_UP_EASE each, the first also held to
    // LOOK_UP_RATE a second, about 40 s the whole way), so the camera
    // breathes with the aurora's swells and lulls, the move
    // starts and settles gently. Used: the horizon lowered by LOOK_UP_DIP
    // (more sky; the camera's pitch is fixed, so its lens shifts: a tilt in
    // effect) and the zoom let out by LOOK_UP_BACK. Everything that reads the
    // horizon reads Green::horizon_at, so the land, sky band, stars, aurora,
    // flakes and light agree.
    fn tilt(&self) -> f32 { self.up2 }
    fn horizon_at(&self, now: f32) -> f32 { horizon(now) - LOOK_UP_DIP * self.tilt() - self.yard_dip - TRAVEL_DIP * self.aloft() }
    /// Where the yard's dip is headed: the aurora yard's sky view (level or looking up, as PULP's ] says); none elsewhere.
    fn yard_dip_wanted(&self) -> f32 {
        match (self.yard, self.look_up) { (Yard::Aurora, true) => AURORA_YARD_DIP, (Yard::Aurora, false) => AURORA_YARD_DIP_LEVEL, _ => 0.0 }
    }
    fn zoom_back(&self) -> f32 { 1.0 - LOOK_UP_BACK * self.tilt() }
}

impl Scene for Green {
    fn set_prefs(&mut self, prefs: &Prefs) {
        self.snow.set_prefs(prefs);
        self.zoom = prefs.zoom.clamp(0.1, 10.0);
        self.pan_ratio = prefs.pan.max(0.0);
        self.strings = prefs.strings;
        self.shine = prefs.shine;
        self.friends = prefs.friends;
        self.temp = prefs.temp;
        self.look_up = prefs.look_up;
        for e in &mut self.elves { e.p.warm_air = self.temp == crate::scene::temp::WARM; }
        self.sky.borrow_mut().strings = prefs.strings; // the aurora is a puppet too
        self.variety = prefs.variety;
        self.crowd = prefs.crowd.clamp(1, 12);
        self.skill = prefs.skill.clamp(0.0, 1.0);
        self.paper.set_skill(self.skill); // (the paper snowflakes are the elves' cutting too: Dustan, 12-07)
        for e in &mut self.elves { e.p.strings = if self.strings { 1.0 } else { 0.0 }; }
        self.cam = Camera::new(ZOOM_HOME * self.zoom * self.zoom_back(), self.cam.horizon).at_x(self.pan.x);
    }
    fn set_cast(&mut self, cast: &[ElfDesign]) { self.cast = cast.to_vec(); }
    fn set_shop(&mut self, shop: std::rc::Rc<crate::livery::PaintShop>) { self.shop = shop; }
    fn design_of(&self, id: u64) -> Option<ElfDesign> { self.elves.iter().find(|e| e.id == id).map(|e| e.design.clone()) }

    fn draw_marked(&self, now: f32, aspect: f32, geo: &mut VertexBuffers<GpuVertex, u32>) -> Vec<crate::scene::Mark> {
        *self.marks.borrow_mut() = Some(Vec::new());
        self.draw(now, aspect, geo);
        self.marks.borrow_mut().take().unwrap_or_default()
    }
    fn set_sign(&mut self, sign: Option<crate::pulp::plaque::Sign>) {
        if let Some(s) = &sign { if self.sign_spot.is_none_or(|(c, _)| c != s.count) { self.sign_spot = self.sign_spot_for(s.count); } }
        self.sign = sign;
    }

    fn set_yard(&mut self, yard: Yard) {
        self.yard = yard;
        self.yard_dip = self.yard_dip_wanted(); // (a new yard opens on its own view; only the ] key's swing eases)
        // an animal yard opens empty of elves (the cast are the green's alone; the den's odd visitor is a stranger)
        if yard != Yard::Elves { self.elves.clear(); self.arrivals.clear(); }
    }
    fn sky(&self) -> Option<Rc<RefCell<crate::sky::Sky>>> { Some(self.sky.clone()) }
    fn share_sky(&mut self, sky: Rc<RefCell<crate::sky::Sky>>, face: f32) { self.sky = sky; self.sky_lead = false; self.face = face; }
    fn adopt_sky(&mut self, sky: Rc<RefCell<crate::sky::Sky>>) { self.sky = sky; self.sky_lead = true; self.face = 0.0; }
    fn set_travel(&mut self, p: Option<f32>) { self.travel = p; }

    fn update(&mut self, now: f32, dt: f32) {
        self.now = now;
        self.dt = dt;
        let want = if self.look_up { crate::draw::smoothstep(LOOK_UP_FROM, 1.0, self.sky.borrow().activity()) } else { 0.0 };
        let follow = 1.0 - (-dt / LOOK_UP_EASE).exp();
        self.up += ((want - self.up) * follow).clamp(-LOOK_UP_RATE * dt, LOOK_UP_RATE * dt);
        self.up2 += (self.up - self.up2) * follow;
        if cfg!(test) { if let Some(u) = std::env::var("MIRROR_UP").ok().and_then(|v| v.parse::<f32>().ok()) { self.up = u; self.up2 = u; } } // the mirror: hold a tilt
        self.yard_dip += (self.yard_dip_wanted() - self.yard_dip) * (1.0 - (-dt / YARD_DIP_EASE).exp());
        self.snow.set_dip(LOOK_UP_DIP * self.tilt());
        // looking up at the stars (Dustan, 12-07): the sky's weather decides how much tiny snow keeps falling and
        // whether big paper flakes come (they ride last frame's breeze). The aurora yard is for watching the sky
        // whichever way the camera's set; elsewhere, while the camera looks up or the sky tour is aloft.
        self.sky_weather.update(now, if self.yard == Yard::Aurora { 1.0 } else { self.tilt().max(self.aloft()) });
        self.snow.set_want(self.sky_weather.tiny());
        self.paper.update(now, dt, self.aspect, self.wind, self.sky_weather.paper());
        self.snow.update(now, dt);
        self.floor = crate::sky::Sky::smooth_floor(self.floor, self.ground.skyline(&self.cam, self.aspect), dt); // the aurora hangs from the skyline
        if self.sky_lead {
            let mut sky = self.sky.borrow_mut();
            sky.face = self.face; sky.top = self.sky_top(); sky.show_ghosts = self.yard == Yard::Aurora;
            sky.turn = self.travel.map_or(0.0, |p| 360.0 * crate::draw::smoothstep(0.0, 1.0, p)); // the passage: once round
            sky.use_floor(self.floor);
            sky.step(dt, self.wind, self.horizon_at(now), self.aspect);
        }
        self.tend_ghosts(dt);
        self.tend_snowfolk(dt);
        self.pan.step(&self.cam, self.aspect, self.pan_ratio, dt);
        self.den_tether(); // the bears' yard: the pan keeps their den in view
        self.cam = Camera::new(ZOOM_HOME * self.zoom * self.zoom_back(), self.horizon_at(now)).at_x(self.pan.x);
        self.snow.set_drift(-self.pan.vel * self.cam.scale_at(2.0));
        self.grove.update(&self.cam, self.aspect, &self.ground, dt);
        if self.yard == Yard::Penguins { for p in self.grove.pines.iter_mut().filter(|p| !p.trimmed) { p.trim(); } } // their yard: where the green's lost things end up
        self.brush_pines(dt);
        self.wind = self.snow.weather().wind.x;
        // barrels keep clear of the near pines (user: the elves wouldn't set one under a tree)
        self.snowballs.update(&self.cam, self.aspect, &self.ground, dt);
        let seed = self.seed;
        let elves_yard = self.yard == Yard::Elves; // barrels are the elves' (none in the animal yards)
        self.barrels.update(&self.cam, self.aspect, &self.ground, self.wind, dt, |x| elves_yard && crate::pine::near_pines_between(seed, x - BARREL_CLEAR, x + BARREL_CLEAR).is_empty());
        self.keep_count();
        // arrivals due
        let mut k = 0;
        while k < self.arrivals.len() {
            if self.arrivals[k].0 <= now { let (_, who) = self.arrivals.remove(k); self.arrive(who); } else { k += 1; }
        }
        self.seeded = true;
        for e in &mut self.elves { e.age += dt; e.chat_cool -= dt; e.warm_cool -= dt; }
        self.strike_up(dt);
        self.take_up_decorating(dt);
        self.seek_warmth();
        self.pick_fights(dt);
        self.be_kind(dt);
        for i in 0..self.elves.len() { self.think(i); }
        self.follow_pan();
        let winds: Vec<f32> = {
            let w = self.snow.weather();
            self.elves.iter().map(|e| {
                let here = self.cam.project(e.p.at.x, 0.5, e.p.at.y).unwrap_or(Vec2::new(0.0, 0.0));
                w.wind.x * 0.6 + w.gust_at(here).x * 0.8
            }).collect()
        };
        // gusts take scarves (a strong one, now and then)
        for (i, wind) in winds.iter().enumerate() {
            let over = wind.abs() - SCARF_GUST;
            if over > 0.0 && self.elves[i].p.fade > 0.99 && self.rng.unit() < SCARF_TAKE * over * dt {
                if let Some(g) = self.elves[i].p.worn.take(Place::Neck) {
                    self.send_on_wind(i, g, *wind, false);
                    self.tally.scarves_taken += 1;
                }
            }
        }
        for (i, wind) in winds.into_iter().enumerate() { self.act(i, dt, wind); }
        self.recall_strays(dt);
        self.tend_loose(dt);
        self.tend_snowballs(dt);
        self.tend_penguins(dt);
        self.tend_deer(dt);
        self.tend_deer_games(dt);
        for d in self.deer.all.iter_mut() { d.body.dress(dt); } // (last: after every plan, flight and ride has moved them)
        self.tend_slides(dt);
        self.tend_kindling(dt);
        self.tend_gifts(dt);
        self.tend_band(dt);
        self.tend_bear(dt);
        // gone: left the stage, faded out
        let now_ = self.now;
        self.elves.retain(|e| !(matches!(e.plan, Plan::Leave { to } | Plan::Hide { to } if to.sub(e.p.at).len() < 0.05) || (e.plan == Plan::TurnOut && e.p.thin <= 0.0)
            || matches!(e.plan, Plan::Eaten { since } if now_ - since > green_bear::MAUL_FOR)
            || matches!(e.plan, Plan::Crook { .. } if (e.p.at.x - self.cam.x).abs() > self.cam.half_width_at(e.p.at.y, self.aspect) + 1.0)));
        // a chat's gait: moods bend walks (refreshed now and then, cheaply)
        if (now * 0.5).fract() < dt * 0.5 {
            for e in &mut self.elves { e.gait = e.design.genome.gait().moody(e.feeling); }
        }
    }

    // roadmap: painter's order, far to near: sky, far flakes, then the land
    // and the elves interleaved by depth (each elf drawn after the land behind
    // it and before the land in front), the near flakes over all.
    fn draw(&self, now: f32, aspect: f32, geo: &mut VertexBuffers<GpuVertex, u32>) {
        self.snow.draw_sky(now, geo);
        { let mut sky = self.sky.borrow_mut(); sky.face = self.face; sky.top = self.sky_top(); sky.show_ghosts = self.yard == Yard::Aurora; sky.use_floor(self.floor); sky.draw(geo, self.horizon_at(now), aspect); }
        use crate::draw::{role, set_role};
        set_role(geo, 0, role::SKY); // the bulb's roles (draw::grade): the sky, aurora and its ghosts
        let far = geo.vertices.len();
        self.snow.draw_flakes(aspect, geo, 0.0, NEAR_FLAKES);
        set_role(geo, far, role::SNOW);
        let lit_from = geo.vertices.len(); // the fire lights everything from here on (not the sky)
        let mut flames: Vec<std::ops::Range<usize>> = Vec::new();
        enum Thing<'a> { Elf(&'a Elf), Pine(&'a crate::pine::Pine), Loose(&'a Loose), Barrel(&'a crate::barrel::Barrel), Pile(&'a crate::snowball::Pile), Ball(&'a Ball), Splat(&'a crate::snowball::Splat), Penguin(&'a Penguin), Deer(&'a crate::deer::Deer), Gift(&'a crate::giftbox::GiftBox), Bear(&'a crate::bear::Bear), Skirt(&'a green_bear::Skirt, usize), SnowBear(&'a green_bear::SnowBear), Roller(&'a green_bear::Roller), Den, Sign, SnowFolk, Crater(&'a green_deer::Crater), Muskox(&'a crate::guests::Muskox), Fox(&'a crate::guests::Fox) }
        let mut order: Vec<(f32, Thing)> = self.elves.iter().filter(|e| e.p.fade > 0.0).map(|e| (e.p.at.y, Thing::Elf(e)))
            .chain(self.grove.pines.iter().map(|p| (p.z, Thing::Pine(p))))
            .chain(self.loose.iter().map(|l| (l.at[2], Thing::Loose(l))))
            .chain(self.barrels.all.iter().map(|b| (b.z, Thing::Barrel(b))))
            .chain(self.snowballs.piles.iter().map(|p| (p.z, Thing::Pile(p))))
            .chain(self.snowballs.flying.iter().map(|b| (b.at[2], Thing::Ball(b))))
            .chain(self.snowballs.splats.iter().map(|s| (s.at[2] - 0.01, Thing::Splat(s))))
            .chain(self.penguins.iter().map(|p| (p.body.at.y, Thing::Penguin(&p.body))))
            .chain(self.deer.all.iter().map(|d| (d.body.at.y, Thing::Deer(&d.body))))
            .chain(self.deer.craters.iter().map(|c| (c.z + 0.02, Thing::Crater(c)))) // (a hair behind its digger. Not more: the land is drawn in depth strips between things, and a patch sorted a unit back went under the strip of snow in front of it)
            .chain(self.guests.musk.iter().map(|m| (m.at.y, Thing::Muskox(m))))
            .chain(self.guests.ferry.iter().map(|f| (f.musk.at.y, Thing::Muskox(&f.musk))))
            .chain(self.guests.fox.iter().map(|f| (f.0.at.y, Thing::Fox(&f.0))))
            .chain(self.gifts.all.iter().map(|b| (if b.held.is_some() { b.at.y - 0.09 } else { b.at.y }, Thing::Gift(b))))
            .chain(self.bears.all.iter().map(|u| (u.body.at.y, Thing::Bear(&u.body))))
            .chain(self.bears.snowbears.iter().map(|s| (s.at.y, Thing::SnowBear(s))))
            .chain(self.bears.rollers.iter().map(|r| (r.at.y, Thing::Roller(r))))
            .chain(self.den_z().map(|z| (z, Thing::Den)))
            .chain(self.sign_spot.filter(|_| self.sign.is_some()).map(|(_, at)| (at.y, Thing::Sign)))
            .chain(self.snowfolk_z().map(|z| (z, Thing::SnowFolk)))
            // a skirt lies flat on the snow: drawn once the land up to its front hem is down, before anything standing on it
            .chain(self.bears.skirts.iter().flat_map(|s| (0..green_bear::SKIRT_SLICES).map(move |k| (s, k))).map(|(s, k)| (self.skirt_slice_z(s, k).0 - 0.001, Thing::Skirt(s, k)))).collect();
        order.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut behind = f32::MAX;
        // roadmap: the look (session 3): every thing here is paper, tagged with its own tilt so
        // neighbours don't glint as one: an elf's cards by the puppet itself (this fills what it
        // left: hat, hair, what it carries); a pine by its rock; an animal or a prop by its own
        // angle, wobbling with its clock; the land as LAND. Only what has an anchor in uv shines
        // (the land's snow, a puppet's cards: draw.rs): the rest keep their tags for a later look.
        // Strings and flames never; nor anything drawn before (sky, aurora, clouds).
        use crate::draw::{face, set_face};
        let own = |id: u64| ((id as f32) * 2.399).sin() * 1.2;
        for (z, t) in order {
            let land = geo.vertices.len();
            self.ground.draw_range(geo, &self.cam, aspect, z, behind);
            set_face(geo, land, face::LAND, true);
            set_role(geo, land, role::LAND);
            let from = geo.vertices.len();
            let tri0 = geo.indices.len();
            // the Space picker's question: whose triangles these are (the actors only; snow, land and fire are nobody's)
            let who = match &t {
                Thing::Elf(e) => Some(crate::scene::Who::Elf { id: e.id, seed: e.design.seed, cast: e.cast }),
                Thing::Pine(p) => Some(crate::scene::Who::Kind { species: Species::Pine, id: p.id }),
                Thing::Penguin(p) => Some(crate::scene::Who::Kind { species: Species::Penguin, id: p.id }),
                Thing::Deer(d) => Some(crate::scene::Who::Kind { species: Species::Reindeer, id: d.id }),
                Thing::Bear(b) => Some(crate::scene::Who::Kind { species: Species::Bear, id: b.id }),
                Thing::Gift(b) => Some(crate::scene::Who::Kind { species: Species::GiftBox, id: b.id }),
                Thing::Muskox(_) => Some(crate::scene::Who::Kind { species: Species::Muskox, id: 0 }),
                Thing::Fox(_) => Some(crate::scene::Who::Kind { species: Species::Fox, id: 0 }),
                Thing::Den => Some(crate::scene::Who::Kind { species: Species::Den, id: 0 }),
                _ => None,
            };
            let tilt = match &t {
                Thing::Elf(e) => 0.5 * e.p.yaw + 0.3 * own(e.id),
                Thing::Pine(p) => own(p.id) + 4.0 * p.rock,
                Thing::Penguin(p) => own(p.id) + 0.25 * (1.3 * p.clock).sin(),
                Thing::Deer(d) => own(d.id) + 0.25 * (1.1 * d.clock).sin(),
                Thing::Bear(b) => own(b.id) + 0.25 * (0.9 * b.clock).sin(),
                Thing::Gift(b) => own(b.id),
                Thing::Barrel(b) => own(b.id),
                Thing::SnowBear(s) => own(s.id),
                Thing::Roller(r) => own(r.id) + r.age,
                Thing::Den => own(7),
                Thing::Sign => own(11),
                Thing::SnowFolk => own(13),
                Thing::Crater(_) => 0.0,
                Thing::Muskox(m) => 0.2 * (0.7 * m.clock).sin(),
                Thing::Fox(f) => 0.2 * (1.3 * f.clock).sin(),
                Thing::Pile(p) => own(p.id),
                _ => 0.4 * own((z * 1000.0) as u64),
            };
            match t {
                Thing::Elf(e) => { e.p.draw(geo, &self.cam, aspect); self.draw_carry(e, geo, aspect); self.draw_playing(e, geo, aspect); self.draw_elf_crook(e, geo, aspect); }
                Thing::Gift(b) => {
                    // carried: in its carrier's hands
                    let hold = b.held.and_then(|c| self.elves.iter().find(|e| e.id == c)).map(|e| { let h = e.p.height(); [e.p.at.x, self.ground.height(e.p.at.x, e.p.at.y) + 0.38 * h, e.p.at.y - 0.09] });
                    b.draw(geo, &self.cam, aspect, now, hold, &self.shop);
                }
                Thing::Pine(p) => p.draw(geo, &self.cam, aspect, now, self.wind, self.shine, self.temp == crate::scene::temp::POLAR, &self.shop),
                Thing::Loose(l) => l.draw(geo, &self.cam, aspect, now, self.shine, &self.shop),
                Thing::Pile(p) => p.draw(geo, &self.cam, aspect),
                Thing::Ball(b) => b.draw(geo, &self.cam, aspect),
                Thing::Splat(s) => s.draw(geo, &self.cam, aspect),
                // the animals are puppets too (user, session 3): strings from their tie-on points, when strings show
                // (strings first: they rise from its back, behind its head)
                Thing::Penguin(p) => { if self.strings { self.animal_strings(geo, aspect, &p.string_ties(), p.at, p.lift, p.h, p.fade, p.clock, p.id); set_face(geo, from, face::NEVER, true); } p.draw(geo, &self.cam, aspect, &self.shop); }
                Thing::Deer(d) => { if self.strings && !d.far { self.animal_strings(geo, aspect, &d.string_ties(), d.at, d.lift, d.h, d.fade, d.clock, d.id); set_face(geo, from, face::NEVER, true); } d.draw(geo, &self.cam, aspect, &self.shop); }
                Thing::Bear(b) => { if self.strings && !b.far { self.animal_strings(geo, aspect, &b.string_ties(), b.at, b.lift, b.h, b.fade, b.clock, b.id); set_face(geo, from, face::NEVER, true); } b.draw(geo, &self.cam, aspect, &self.shop); }
                Thing::Skirt(s, k) => self.draw_skirt(s, k, geo, aspect),
                Thing::SnowBear(s) => self.draw_snowbear(s, geo, aspect),
                Thing::Roller(r) => self.draw_roller(r, geo, aspect),
                Thing::Den => self.draw_den(geo, aspect),
                Thing::Sign => self.draw_sign(geo, aspect),
                Thing::SnowFolk => self.draw_snowfolk(geo, aspect),
                Thing::Crater(c) => self.draw_crater(geo, aspect, c),
                Thing::Muskox(m) => m.draw(geo, &self.cam, aspect, &self.shop),
                Thing::Fox(f) => f.draw(geo, &self.cam, aspect, &self.shop),
                Thing::Barrel(b) => {
                    b.draw_body(geo, &self.cam, aspect);
                    let from = geo.vertices.len();
                    b.draw_fire(geo, &self.cam, aspect, now, self.wind); // in depth order: nearer things cover it
                    set_face(geo, from, face::NEVER, true);
                    flames.push(from..geo.vertices.len());
                }
            }
            // its role under a bright bulb: snow people white; the scenery with the land; the rest actors, lit
            set_role(geo, from, match t {
                Thing::SnowFolk | Thing::SnowBear(_) | Thing::Roller(_) | Thing::Ball(_) => role::SNOW,
                Thing::Pine(_) | Thing::Pile(_) | Thing::Splat(_) | Thing::Skirt(..) | Thing::Loose(_) | Thing::Crater(_) => role::LAND,
                Thing::Deer(_) | Thing::Bear(_) | Thing::Penguin(_) | Thing::Muskox(_) | Thing::Fox(_) => role::BEAST,
                _ => role::ACTOR,
            });
            set_face(geo, from, face::tilt(tilt), true);
            if let (Some(who), Some(marks)) = (who, self.marks.borrow_mut().as_mut()) {
                if geo.indices.len() > tri0 { marks.push(crate::scene::Mark { who, tris: tri0..geo.indices.len() }); }
            }
            behind = z;
        }
        let land = geo.vertices.len();
        self.ground.draw_range(geo, &self.cam, aspect, f32::MIN, behind);
        set_face(geo, land, face::LAND, true);
        set_role(geo, land, role::LAND);
        // roadmap: the fires' light on what's been drawn (each fire's reach a
        // little over a world unit at its depth), all but the flames and smoke
        // themselves (drawn in depth order, so a nearer pine covers them).
        let fires: Vec<(Vec2, f32, f32)> = self.barrels.all.iter().filter_map(|b| {
            let f = b.fire();
            let p = self.cam.project(f[0], f[1], f[2])?;
            let q = self.cam.project(f[0], f[1] + 1.0, f[2])?;
            Some((p, 1.3 * (q.y - p.y).abs(), 0.9 * b.flicker(now)))
        }).collect();
        if !(cfg!(test) && std::env::var("TINSEL_UNLIT").is_ok()) { { let mut l = { let mut sky = self.sky.borrow_mut(); sky.face = self.face; sky.top = self.sky_top(); sky.show_ghosts = self.yard == Yard::Aurora; sky.use_floor(self.floor); sky.light(self.horizon_at(now), aspect) }; if self.temp == crate::scene::temp::WARM { l.warm = 1.0; } crate::light::apply(geo, lit_from, &l, aspect, &flames); } }
        crate::barrel::glow(geo, lit_from, &fires, aspect, &flames);
        let notes = geo.vertices.len();
        self.draw_notes(geo, aspect);
        set_role(geo, notes, role::ACTOR);
        let near = geo.vertices.len();
        if self.snowfolk_in_sky() { self.draw_snowfolk(geo, aspect); } // across the sky: with the near snow, as snow
        self.snow.draw_flakes(aspect, geo, NEAR_FLAKES, 1.01);
        self.paper.draw(geo, aspect); // the big paper flakes, nearest of all (none as far off as a barrel)
        set_role(geo, near, role::SNOW);
    }
}

fn smooth(x: f32) -> f32 { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }

#[cfg(test)]
mod tests {
    #[test]
    fn each_yard_keeps_to_its_own_and_is_seldom_empty() {
        // twenty minutes in each yard, a look every 5 s: who's about, and how often its own are
        for yard in [Yard::Penguins, Yard::Reindeer, Yard::Bears, Yard::Aurora] {
            let mut g = Green::new(16.0 / 9.0, 41);
            g.set_prefs(&Prefs::default());
            g.set_yard(yard);
            let dt = 1.0 / 20.0;
            let (mut looks, mut home, mut most) = (0, 0, 0usize);
            for k in 0..(20 * 60 * 20) {
                let t = k as f32 * dt;
                g.update(t, dt);
                if k % 100 == 0 {
                    looks += 1;
                    if yard == Yard::Bears { assert!(g.elves.len() <= 1, "bears: at most the odd visiting elf"); } else { assert!(g.elves.is_empty(), "{yard:?}: no elves"); }
                    assert!(g.barrels.all.is_empty(), "{yard:?}: no barrels");
                    let own = match yard { Yard::Penguins => g.penguins.len(), Yard::Reindeer | Yard::Aurora => g.deer.all.len(), Yard::Bears => g.bears.all.len(), Yard::Elves => 0 };
                    if own > 0 { home += 1; }
                    most = most.max(own);
                    if yard == Yard::Penguins { assert!(g.deer.all.is_empty() && g.bears.all.is_empty(), "penguins: theirs alone"); }
                    if yard == Yard::Reindeer { assert!(g.penguins.is_empty() && g.bears.all.is_empty(), "reindeer: theirs alone"); }
                    if yard == Yard::Aurora { assert!(g.deer.all.iter().all(|d| d.body.far), "aurora: only far deer, on the ridge"); }
                }
            }
            eprintln!("{yard:?}: its own about {:.0}% of the time, at most {most}", 100.0 * home as f32 / looks as f32);
            if yard != Yard::Aurora { assert!(home * 2 > looks, "{yard:?}: its own about most of the time ({home} of {looks})"); }
        }
    }

    #[test]
    fn reindeer_stay_to_graze_and_browse_in_their_yard_and_not_on_the_green() {
        // twenty minutes in their yard: how often one is head-down or at a pine, the pines tugged, and they do leave
        use super::green_deer::DPlan;
        let mut g = Green::new(16.0 / 9.0, 43);
        g.set_prefs(&Prefs::default());
        g.set_yard(Yard::Reindeer);
        let dt = 1.0 / 20.0;
        let (mut looks, mut calm, mut most) = (0, 0, 0usize);
        for k in 0..(20 * 60 * 20) {
            g.update(k as f32 * dt, dt);
            if k % 100 == 0 {
                looks += 1;
                if g.deer.all.iter().any(|d| matches!(d.plan, DPlan::Graze { .. } | DPlan::Browse { .. } | DPlan::Look { .. })) { calm += 1; }
                most = most.max(g.deer.all.len());
            }
        }
        let t = &g.tally;
        eprintln!("reindeer yard: calm {:.0}% of looks, at most {most}; grazes {}, browses {}, tugs {}, walked off {}, bolted {}, herds {}",
            100.0 * calm as f32 / looks as f32, t.grazes, t.browses, t.tugs, t.walked_off, t.bolted, t.herds);
        assert!(calm * 10 > looks * 7, "grazing, browsing or looking about most of the time ({calm} of {looks})");
        assert!(t.browses > 3 && t.tugs > t.browses, "they browse the pines, tugging at the boughs");
        assert!(t.walked_off + t.bolted > 3, "and their stays end");
        assert!(most <= REINDEER_MOST, "never a crush ({most})");
        // on the green they pass through as ever
        let mut g = Green::new(16.0 / 9.0, 43);
        g.set_prefs(&Prefs::default());
        for k in 0..(10 * 60 * 20) {
            g.update(k as f32 * dt, dt);
            assert!(g.deer.all.iter().all(|d| !matches!(d.plan, DPlan::Walk | DPlan::Graze { .. } | DPlan::Browse { .. } | DPlan::Look { .. } | DPlan::Off)), "the green's deer keep their old ways");
        }
    }
    const REINDEER_MOST: usize = 18;

    #[test]
    fn the_penguins_keep_every_tree_in_perfect_trim_and_the_green_dresses_its_own() {
        // their yard: every pine (even those the pan brings) full, one colour, starred, two scarves; the same pine
        // regrown comes back the same. The green's pines start bare.
        let mut g = Green::new(16.0 / 9.0, 9);
        g.set_prefs(&Prefs::default());
        g.set_yard(Yard::Penguins);
        for k in 0..(4 * 60 * 20) { g.update(k as f32 / 20.0, 0.05); }
        assert!(g.grove.pines.len() > 10);
        for p in &g.grove.pines {
            assert!(p.trimmed && p.deco.iter().all(|d| d.is_some()) && p.star.is_some() && p.garlands.len() == 2, "pine {} in perfect trim", p.id);
            let c = p.deco[0].unwrap().color;
            assert!(p.deco.iter().flatten().all(|b| b.color == c), "one colour a tree");
        }
        let mut again = Green::new(16.0 / 9.0, 9);
        again.set_yard(Yard::Penguins);
        again.update(0.05, 0.05);
        for p in &again.grove.pines {
            if let Some(q) = g.grove.pines.iter().find(|q| q.id == p.id) { assert_eq!(p.deco[0].unwrap().color, q.deco[0].unwrap().color, "the same pine, the same trim"); }
        }
        let mut green = Green::new(16.0 / 9.0, 9);
        green.update(0.05, 0.05);
        assert!(green.grove.pines.iter().all(|p| !p.trimmed && p.baubles() == 0), "the elves' green starts bare");
    }

    #[test]
    fn penguins_drill_in_threes_by_threes_at_right_angles_and_break_ranks() {
        // twenty minutes in their yard: drills form, march legs, turn square corners, keep their ranks, break up
        let mut g = Green::new(16.0 / 9.0, 17);
        g.set_prefs(&Prefs::default());
        g.set_yard(Yard::Penguins);
        let dt = 1.0 / 20.0;
        let (mut marching, mut looks, mut worst, mut err_sum, mut err_n) = (0, 0, 0.0f32, 0.0f32, 0);
        for k in 0..(20 * 60 * 20) {
            g.update(k as f32 * dt, dt);
            for (head, _) in g.drill_report() {
                assert!((head.x.abs() == 1.0 && head.y == 0.0) || (head.x == 0.0 && head.y.abs() == 1.0), "squared to the world: {head:?}");
            }
            if k % 20 == 0 {
                looks += 1;
                for (id, (_, on)) in g.drills.all.iter().map(|d| d.id).zip(g.drill_report()) {
                    if !on { continue; }
                    marching += 1;
                    for p in &g.penguins {
                        if let PPlan::March { drill, slot } = p.plan { if drill == id && p.body.knocked <= 0.0 {
                            let e = g.drill_spot(drill, slot).unwrap().0.sub(p.body.at).len();
                            worst = worst.max(e); err_sum += e; err_n += 1;
                        } }
                    }
                }
            }
        }
        let t = &g.tally;
        eprintln!("drills {}, legs {}, turns {}, broke ranks {}; marching in {:.0}% of looks; rank error mean {:.3}, worst {worst:.2}",
            t.drills, t.drill_legs, t.drill_turns, t.broke_ranks, 100.0 * marching as f32 / looks as f32, err_sum / err_n.max(1) as f32);
        assert!(t.drills >= 3 && t.broke_ranks >= 2, "drills form and break up");
        assert!(t.drill_turns >= 2 * t.drills, "they turn corners");
        assert!(err_sum / (err_n.max(1) as f32) < 0.08, "in step while marching");
        // the green's penguins never drill
        let mut green = Green::new(16.0 / 9.0, 17);
        green.set_prefs(&Prefs::default());
        for k in 0..(10 * 60 * 20) { green.update(k as f32 * dt, dt); assert!(green.drills.all.is_empty()); }
    }

    #[test]
    fn the_bears_keep_house_hunt_what_wanders_in_and_weep_for_what_gets_away() {
        // forty minutes at the den: bears in and out of it, nose-rubs, hunts (caught and got away), the den in
        // tears, skirts tidied under pines; the pan never loses the den
        let mut g = Green::new(16.0 / 9.0, 23);
        g.set_prefs(&Prefs::default());
        g.set_yard(Yard::Bears);
        let dt = 1.0 / 20.0;
        let (mut den_off, mut elf_secs, mut oldest) = (0, 0, 0.0f32);
        for k in 0..(40 * 60 * 20) {
            g.update(k as f32 * dt, dt);
            for e in &g.elves { oldest = oldest.max(e.age); }
            if k % 20 == 0 && !g.elves.is_empty() { elf_secs += 1; }
            if k % 20 == 0 {
                if let Some(z) = g.den_z() { let x = g.bears.den_x(); if (x - g.cam.x).abs() > g.cam.half_width_at(z, g.aspect) * 0.8 { den_off += 1; } }
            }
        }
        let t = &g.tally;
        eprintln!("den: out {} in {}; nuzzles {}; hunts {} caught {} escaped {} (tears {}); elves let be {}; skirts tidied {}; scratches {} toppled {} popped back {}; den off-centre {den_off} s",
            t.den_out, t.den_in, t.nuzzles, t.hunts, t.hunts_caught, t.hunts_escaped, t.den_tears, t.elf_snubs, t.den_rugs, t.scratches, t.toppled, t.popped_back);
        assert!(t.den_out >= 3 && t.den_in >= 3, "they come and go by the den");
        assert!(t.nuzzles >= 2, "nose-rubs");
        assert!(t.hunts >= 3 && t.hunts_caught >= 1 && t.hunts_escaped >= 1, "hunts, some caught, some got away");
        assert!(t.den_tears >= 1, "the den weeps for the one that got away");
        assert!(t.den_rugs >= 1, "a skirt tidied under a pine");
        assert_eq!(den_off, 0, "the den stays in view");
        eprintln!("elves: visits {}, crooked {}, an elf about {elf_secs} s, the longest stay {oldest:.0} s", t.elf_visits, t.elves_crooked);
        assert!(t.elf_visits >= 2 && elf_secs > 120, "the odd elf visits");
        assert!(oldest < 440.0, "none stays past the crook ({oldest:.0} s)");
    }

    #[test]
    fn an_elf_overstaying_at_the_den_is_hauled_off_on_the_crook() {
        let mut g = Green::new(16.0 / 9.0, 23);
        g.set_prefs(&Prefs::default());
        g.set_yard(Yard::Bears);
        g.elf_visit = (1e9, 1e9); // a visit that won't end of itself
        let dt = 1.0 / 20.0;
        let mut t = 0.0;
        while g.elves.is_empty() && t < 60.0 { t += dt; g.update(t, dt); }
        let id = g.elves[0].id;
        g.elves[0].age = 419.0;
        for _ in 0..(10 * 20) { t += dt; g.update(t, dt); }
        assert_eq!(g.tally.elves_crooked, 1, "the crook came for it");
        assert!(g.elves.iter().all(|e| e.id != id), "and it's gone off the stage");
    }

    #[test]
    #[ignore]
    fn mirror_den_elf_and_crook() {
        use crate::mirror::{raster, save_png};
        let (w, h) = (1280usize, 720usize);
        let mut g = Green::new(16.0 / 9.0, 23);
        g.set_prefs(&Prefs::default());
        g.set_yard(Yard::Bears);
        g.elf_visit = (1e9, 1e9);
        let dt = 1.0 / 30.0;
        let mut t = 0.0;
        let shot = |g: &Green, t: f32, name: &str| { let mut geo = VertexBuffers::new(); g.draw(t, 16.0 / 9.0, &mut geo); save_png(&format!("/home/claude/out/den_{name}.png"), &raster(&geo, w, h, 2, crate::gpu::CLEAR_RGB), w, h).unwrap(); };
        while t < 90.0 { t += dt; g.update(t, dt); }
        shot(&g, t, "elf");
        if let Some(e) = g.elves.first_mut() { e.age = 419.9; }
        for _ in 0..(1.2 / dt) as usize { t += dt; g.update(t, dt); }
        shot(&g, t, "crook");
    }

    #[test]
    #[ignore]
    fn mirror_den_moments() {
        // the first of each: a bear out of the den, a stalk, a charge, the den in tears, a skirt dragged
        use crate::mirror::{raster, save_png};
        use green_bear::UPlan;
        let (w, h) = (1280usize, 720usize);
        let mut g = Green::new(16.0 / 9.0, 23);
        g.set_prefs(&Prefs::default());
        g.set_yard(Yard::Bears);
        let dt = 1.0 / 30.0;
        let names = ["emerge", "stalk", "charge", "weep", "drag"];
        let mut done = [false; 5];
        for k in 0..(40 * 60 * 30) {
            let t = k as f32 * dt;
            g.update(t, dt);
            let now: Vec<usize> = (0..5).filter(|&n| !done[n] && g.bears.all.iter().any(|u| match (n, u.plan) {
                (0, UPlan::Emerge { since }) => t - since > 0.9,
                (1, UPlan::Stalk { since, .. }) => t - since > 1.5,
                (2, UPlan::Charge { since, .. }) => t - since > 0.7,
                (3, UPlan::Weep { .. }) => u.body.tears > 0.8,
                (4, UPlan::Drag { grip: true, .. }) => true,
                _ => false,
            })).collect();
            for n in now {
                done[n] = true;
                let mut geo = VertexBuffers::new();
                g.draw(t, 16.0 / 9.0, &mut geo);
                save_png(&format!("/home/claude/out/den_{}.png", names[n]), &raster(&geo, w, h, 2, crate::gpu::CLEAR_RGB), w, h).unwrap();
                eprintln!("{} at {t:.0} s", names[n]);
            }
            if done.iter().all(|d| *d) { break; }
        }
    }

    #[test]
    #[ignore]
    fn mirror_aurora_ghost_film() {
        // a strong night in the aurora yard, a ghost made to come at once: frames over its life (MIRROR_GHOST_EVERY s apart)
        let (w, h) = (960usize, 540usize);
        let a = 16.0 / 9.0;
        let mut g = Green::new(a, 31);
        g.set_prefs(&Prefs { look_up: true, ..Default::default() });
        g.set_yard(Yard::Aurora);
        let dt = 1.0 / 20.0;
        let mut t = 0.0;
        while t < 1800.0 { t += dt; g.update(t, dt); if t > 200.0 && g.sky.borrow().activity() > 0.8 { break; } }
        g.ghosts.next = 0.0;
        if std::env::var("MIRROR_GHOST_SPELL").is_ok() { g.ghosts.next_spell = 0.0; }
        let every: f32 = std::env::var("MIRROR_GHOST_EVERY").ok().and_then(|v| v.parse().ok()).unwrap_or(0.25);
        let (t0, mut k) = (t, 0);
        let film: f32 = std::env::var("MIRROR_GHOST_FOR").ok().and_then(|v| v.parse().ok()).unwrap_or(42.0);
        while t < t0 + film {
            t += dt; g.update(t, dt);
            if t - t0 >= k as f32 * every {
                let mut geo = VertexBuffers::new();
                g.draw(t, a, &mut geo);
                crate::mirror::save_png(&format!("/home/claude/out/{}/f_{k:04}.png", std::env::var("MIRROR_GHOST_DIR").unwrap_or("ghostfilm".into())), &crate::mirror::raster(&geo, w, h, 1, crate::gpu::CLEAR_RGB), w, h).unwrap();
                k += 1;
            }
        }
        eprintln!("{k} frames; ghosts {}", g.tally.ghosts);
    }

    // roadmap: the two new sky animals (Dustan, 12-07). A strong night in the
    // aurora yard, a ghost put up by hand. The fox: its flare pulses at the
    // tail's end (in the first third of its columns: it walks right, so its
    // tail trails at the left) as the tail flicks, and its head's end stays
    // unlit. The herd: five at once, all walking the same way, one of them
    // the yearling (the narrowest), each a muskox.
    #[test]
    fn the_sky_fox_lights_its_tail_and_the_muskoxen_come_as_a_herd() {
        let strong = |seed| {
            let mut g = Green::new(16.0 / 9.0, seed);
            g.set_prefs(&Prefs { look_up: true, ..Default::default() });
            g.set_yard(Yard::Aurora);
            let (mut t, dt) = (0.0, 0.1);
            while t < 3600.0 { t += dt; g.update(t, dt); if t > 200.0 && g.sky.borrow().activity() > 0.8 { break; } }
            (g, t)
        };
        // the fox
        let (mut g, mut t) = strong(31);
        g.ghosts.all.clear();
        let mut rng = Rng::new(5);
        let mut f = crate::guests::Fox::new(Vec2::new(0.0, 4.0), 1.0, 0.0);
        (f.speed, f.swish, f.prance) = (1.2, 0.8, 1.0);
        g.ghosts.all.push(super::green_ghost::Ghost::for_test(super::green_ghost::Body::Fox(f), t, &mut rng));
        // (side-on, a tail sweeping up and down moves its tip up and down, not across: its light stays at the tail's
        // end and pulses with each flick; the head's end of it stays unlit)
        let (mut most, mut least, mut far) = (0.0f32, f32::MAX, 0.0f32);
        for k in 0..120 {
            t += 0.1; g.update(t, 0.1);
            let sky = g.sky.borrow();
            let fl = &sky.ghosts[0].flare;
            let tail = fl[..fl.len() / 3].iter().cloned().fold(0.0, f32::max);
            if k > 20 { most = most.max(tail); least = least.min(tail); }
            far = far.max(fl[2 * fl.len() / 3..].iter().cloned().fold(0.0, f32::max));
        }
        assert!(most > 0.8 && most - least > 0.3, "the tail end pulses: {least:.2}..{most:.2}");
        assert!(far < 0.05, "the head end unlit: {far:.2}");
        // the herd
        let (mut g, t) = strong(31);
        g.ghosts.all.clear();
        g.send_herd_for_test(t);
        assert_eq!(g.ghosts.all.len(), 5, "five");
        let dirs: std::collections::BTreeSet<i32> = g.ghosts.all.iter().map(|x| x.dir() as i32).collect();
        assert_eq!(dirs.len(), 1, "all one way");
        let widths: Vec<f32> = g.ghosts.all.iter().map(|x| x.width()).collect();
        let least = widths.iter().cloned().fold(f32::MAX, f32::min);
        assert_eq!(widths.iter().filter(|w| **w == least).count(), 1, "one yearling: {widths:?}");
        assert!(g.ghosts.all.iter().all(|x| x.is_muskox()), "muskoxen all");
    }

    #[test]
    fn aurora_ghosts_are_rare_and_only_in_a_strong_display_with_the_odd_spell() {
        // three hours of sky: how many ghosts, how many spells, never more than a spell's worth at once, none glowing
        // in a weak display
        let mut g = Green::new(16.0 / 9.0, 31);
        g.set_prefs(&Prefs::default());
        g.set_yard(Yard::Aurora);
        let dt = 1.0 / 10.0;
        let (mut most, mut weak_glow, mut strong) = (0usize, 0.0f32, 0.0f32);
        for k in 0..(3 * 3600 * 10) {
            g.update(k as f32 * dt, dt);
            let sky = g.sky.borrow();
            most = most.max(sky.ghosts.len());
            if sky.activity() < 0.45 { weak_glow = weak_glow.max(sky.ghosts.iter().map(|s| s.glow).fold(0.0, f32::max)); }
            if sky.activity() > 0.6 { strong += dt; }
        }
        let t = &g.tally;
        eprintln!("ghosts {} in 3 h ({:.0} min of strong display), spells {}, at most {most} at once", t.ghosts, strong / 60.0, t.ghost_spells);
        assert!(t.ghosts >= 3, "some ghosts");
        assert!(most <= 6, "never a crowd");
        assert_eq!(weak_glow, 0.0, "none in a weak display");
        // the elves' green never has them (kept apart from its jokes), nor shows any another screen shaped
        let mut green = Green::new(16.0 / 9.0, 31);
        green.set_prefs(&Prefs::default());
        for k in 0..(3600 * 10) { green.update(k as f32 * dt, dt); }
        assert_eq!(green.tally.ghosts, 0, "no ghosts on the green");
        g.sky.borrow_mut().ghosts = vec![crate::sky::GhostShape { az: 0.0, alt: 10.0, width: 30.0, glow: 1.0, lo: vec![0.0; 8], hi: vec![0.3; 8], ..Default::default() }];
        green.share_sky(g.sky.clone(), 0.0);
        let mut geo = VertexBuffers::new();
        green.draw(3600.0, 16.0 / 9.0, &mut geo);
        assert!(!g.sky.borrow().show_ghosts, "the green's screen draws the shared sky without them");
    }

    #[test]
    #[ignore]
    fn mirror_snowfolk_film() {
        // the elves' green, a snow walker made to come at once: 10 frames a second over its life (and a little after)
        let (w, h) = (960usize, 540usize);
        let a = 16.0 / 9.0;
        let mut g = Green::new(a, std::env::var("MIRROR_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(12));
        g.set_prefs(&Prefs { crowd: 3, ..Default::default() });
        let dt = 1.0 / 30.0;
        let mut t = 0.0;
        while t < 30.0 { t += dt; g.update(t, dt); }
        g.snowfolk.next = 0.0;
        let (t0, mut k) = (t, 0);
        while t < t0 + 19.0 {
            t += dt; g.update(t, dt);
            if t - t0 >= k as f32 * 0.1 {
                let mut geo = VertexBuffers::new();
                g.draw(t, a, &mut geo);
                crate::mirror::save_png(&format!("/home/claude/out/snowfolk/f_{k:04}.png"), &crate::mirror::raster(&geo, w, h, 2, crate::gpu::CLEAR_RGB), w, h).unwrap();
                if k % 10 == 0 { if let Some(wk) = &g.snowfolk.now { if let Some(m) = wk.screen_mid(&g.cam) { eprintln!("mid {k} {:.3} {:.3}", m.x, m.y); } } }
                k += 1;
            }
        }
        eprintln!("{k} frames");
    }

    #[test]
    #[ignore]
    fn mirror_sky_snowfolk_film() {
        // the aurora yard, sky snow folk made to come at once (MIRROR_SKY_N of them), 10 frames a second
        let (w, h) = (960usize, 540usize);
        let a = 16.0 / 9.0;
        let mut g = Green::new(a, std::env::var("MIRROR_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(12));
        g.set_prefs(&Prefs { look_up: true, ..Default::default() });
        g.set_yard(Yard::Aurora);
        let dt = 1.0 / 30.0;
        let mut t = 0.0;
        while t < 30.0 { t += dt; g.update(t, dt); }
        let n: usize = std::env::var("MIRROR_SKY_N").ok().and_then(|v| v.parse().ok()).unwrap_or(4);
        let mut k = 0;
        for _ in 0..n {
            g.snowfolk.next = 0.0;
            let t0 = t;
            while t < t0 + 16.0 {
                t += dt; g.update(t, dt);
                if t - t0 >= (k % 160) as f32 * 0.1 {
                    let mut geo = VertexBuffers::new();
                    g.draw(t, a, &mut geo);
                    crate::mirror::save_png(&format!("/home/claude/out/skyfolk/f_{k:04}.png"), &crate::mirror::raster(&geo, w, h, 1, crate::gpu::CLEAR_RGB), w, h).unwrap();
                    if k % 160 == 0 { eprintln!("{k}: {} tally {} next {:.1}", g.snowfolk.now.as_ref().map(|w| w.kind()).unwrap_or("-"), g.tally.snowfolk, g.snowfolk.next); }
                    k += 1;
                }
            }
        }
        eprintln!("{k} frames");
    }

    #[test]
    fn the_reindeer_play_crunch_piles_dig_spar_pronk_and_in_flying_season_an_aviator_tries_four_ways_and_tumbles() {
        // user, session 3: "the deer yard is a bit calm"; piles "like tasty treats until they vanish", cratering "to
        // reveal green", sparring, pronking, and flying season: "they all will have to give it a go and have a tumble"
        let mut g = Green::new(16.0 / 9.0, 23);
        g.set_prefs(&Prefs { crowd: 6, ..Default::default() });
        g.set_yard(Yard::Reindeer);
        // a few piles about, for snacking
        for k in 0..6 { let x = g.cam.x - 3.0 + 1.2 * k as f32; let z = 3.0 + 0.4 * (k % 3) as f32; let b = g.ground.height(x, z); g.snowballs.piles.push(crate::snowball::Pile::new(9_000 + k, x, z, b, 6)); }
        let mut t = 0.0;
        let (mut aloft_max, mut sunk) = (0.0f32, false);
        let mut scarfed = false;
        for _ in 0..(60 * 60 * 20) {
            t += 0.05;
            g.update(t, 0.05);
            if let Some(a) = g.deer.aviator { scarfed |= g.deer.all.iter().any(|d| d.body.id == a && d.body.worn.get(crate::wear::Place::Neck).is_some()); }
            for d in &g.deer.all { aloft_max = aloft_max.max(d.body.air); sunk |= d.body.air < -0.2; }
            for d in &g.deer.all { assert!(d.body.at.x.is_finite() && d.body.air.is_finite() && d.body.pitch.is_finite()); }
        }
        let tl = &g.tally;
        eprintln!("snacks {} crunches {} craters {} spars {} clacks {} pronks {} seasons {} flights {} crashes {}", tl.snacks, tl.crunches, tl.craters, tl.spars, tl.clacks, tl.pronks, tl.seasons, tl.flights, tl.crashes);
        assert!(tl.snacks > 0 && tl.crunches >= tl.snacks, "piles crunched");
        assert!(tl.craters > 2 && tl.spars > 0 && tl.clacks >= 3 * tl.spars.saturating_sub(1) && tl.pronks > 0, "digging, sparring, pronking");
        assert!(tl.seasons >= 1 && tl.flights >= 4 && tl.crashes + 1 >= tl.flights, "the aviator's goes, every one ending in a tumble");
        // user, session 3: "rare is the deer that even tries to fly - again and again repeating over the 3 sequences"
        eprintln!("ways {:?}, into pines {}, into the hill {}, most goes by one deer {}", tl.ways, tl.tree_smacks, tl.hill_smacks, g.deer.all.iter().map(|d| d.tries).max().unwrap_or(0));
        assert!(tl.ways.iter().all(|&n| n > 0), "pendulums, rotors and a drone, in turn: {:?}", tl.ways);
        assert!(tl.ways[0] >= tl.ways[1] && tl.ways[1] >= tl.ways[2] && tl.ways[2] >= tl.ways[3], "each aviator starts at the pendulum: {:?}", tl.ways);
        assert!(tl.tree_smacks + tl.hill_smacks + 1 >= tl.ways[2], "every drone swoop ends against something");
        // user, session 3: a scarf for the aviator; "fourth attempt it dons glasses... and crashes into a high distant
        // background mountain peak starting an avalanche"
        eprintln!("goggled goes {}, into the peak {}, avalanches set off {}", tl.ways[3], tl.peak_smacks, tl.slides_set_off);
        assert!(tl.ways[3] >= 1 && tl.peak_smacks + 1 >= tl.ways[3] && tl.slides_set_off >= 1, "goggles, the far peak, the avalanche");
        assert!(aloft_max > 1.0 && sunk, "up high ({aloft_max:.2}), and down in a drift");
        assert!(scarfed, "the aviator wears a scarf");
        assert!(g.deer.craters.iter().filter(|c| c.fading.is_none()).count() <= 12, "a dozen lichen patches at most, the eldest fading past that");
    }

    #[test]
    fn after_parade_the_penguins_build_their_piles_and_fight_in_volleys_and_the_yard_keeps_to_twenty_piles() {
        // user, session 3: "They should all make a pile of 6 snowballs and then fight. more than 20 snowball piles on
        // the screen results in pile fade away"; "volleys free for or along lines"; "taking out stragglers"
        let mut g = Green::new(16.0 / 9.0, 17);
        g.set_prefs(&Prefs { crowd: 6, ..Default::default() });
        g.set_yard(Yard::Penguins);
        let (mut t, mut most_live, mut six) = (0.0, 0usize, false);
        for _ in 0..(60 * 60 * 20) {
            t += 0.05;
            g.update(t, 0.05);
            most_live = most_live.max(g.snowballs.piles.iter().filter(|p| p.fade() == 0.0).count());
            six |= g.snowballs.piles.iter().any(|p| p.id & (1 << 41) != 0 && p.balls == 6);
        }
        let tl = &g.tally;
        assert!(tl.battles > 2 && six, "battles ({}), each penguin's pile built to six ({six})", tl.battles);
        assert!(tl.pen_volleys > 3 * tl.battles.min(10) / 2 && tl.pen_throws > tl.pen_volleys && tl.pen_hits > 0, "volleys {} throws {} hits {}", tl.pen_volleys, tl.pen_throws, tl.pen_hits);
        assert!(most_live <= 20 + 9, "the yard keeps to about twenty piles ({most_live} at most, a battle's nine just made)");
    }

    #[test]
    fn guests_from_the_north_a_muskox_ring_in_the_penguins_yard_and_a_fox_pouncing_anywhere() {
        // user, session 3: muskox "in a group of 6 that arrive, hang out in the worry ring getting the occasional snow
        // ball tossed at them by penguins, then disband"; the fox "a rare and swift through scene sight... with a short
        // pause to hunt mice, perhaps on any yard"
        let mut g = Green::new(16.0 / 9.0, 29);
        g.set_prefs(&Prefs { crowd: 6, ..Default::default() });
        g.set_yard(Yard::Penguins);
        let mut t = 0.0;
        let mut most = 0;
        let mut far: f32 = 0.0;
        for _ in 0..(90 * 60 * 20) {
            t += 0.05;
            g.update(t, 0.05);
            most = most.max(g.guests.musk.len());
            if matches!(g.guests.band, green_guests::Band::Ring { .. }) { far = far.max(g.guests.mid.sub(g.guests.home).len()); }
        }
        let tl = &g.tally;
        eprintln!("muskox: bands {}, rings {}, tosses {}, hits {}, shuffles {}, gave ground {}; foxes {}, pounces {}",
            tl.muskox_bands, tl.worry_rings, tl.musk_tosses, tl.musk_hits, tl.musk_shuffles, tl.ring_gave_ground, tl.foxes, tl.pounces);
        assert!(tl.muskox_bands >= 2 && tl.worry_rings >= tl.muskox_bands.saturating_sub(1) && most == 6, "bands {} rings {} ({most} at once)", tl.muskox_bands, tl.worry_rings);
        assert!(tl.musk_tosses > 0, "the penguins toss the odd snowball at them");
        // user, session 3: they "change positions occasionally"; the ring gives ground to a parade, and takes it back
        assert!(tl.musk_shuffles >= 3 * tl.worry_rings.max(1), "shuffles {} in {} rings", tl.musk_shuffles, tl.worry_rings);
        assert!(tl.ring_gave_ground >= 1 && far > 0.3 && far <= 3.01, "the ring backs off a marching block (at most {far:.2} from home)");
        assert!(tl.foxes >= 3 && tl.pounces + 1 >= tl.foxes, "foxes {} pounces {}", tl.foxes, tl.pounces);
        // and a fox in another yard, the muskox not
        let mut g = Green::new(16.0 / 9.0, 31);
        g.set_yard(Yard::Bears);
        let mut t = 0.0;
        for _ in 0..(30 * 60 * 20) { t += 0.05; g.update(t, 0.05); assert!(g.guests.musk.is_empty()); }
        assert!(g.tally.foxes >= 1, "the fox goes anywhere");
    }

    #[test]
    fn the_aviator_plays_its_whole_story_within_a_ten_minute_stop_and_keeps_in_view() {
        // user, session 3: "one aviator should always appear in the deer park and mostly stay on screen... try to fly...
        // dig for carrots.... try to fly... browse some pine... try to fly"; a pogo prelude; "the sequence of events
        // needs to play out in just less than 10 minutes, our pip tour time"
        for seed in [23u64, 5, 61] {
            let mut g = Green::new(16.0 / 9.0, seed);
            g.set_prefs(&Prefs { crowd: 6, ..Default::default() });
            g.set_yard(Yard::Reindeer);
            let (dt, mut t) = (0.05, 0.0);
            let (mut seen, mut near_looks, mut in_view) = (0, 0, 0);
            let mut last_chore_n = 0;
            while t < 600.0 {
                t += dt;
                g.update(t, dt);
                if let Some(d) = g.deer.aviator.and_then(|a| g.deer.all.iter().find(|d| d.body.id == a)) {
                    seen += 1;
                    if !d.body.far && !matches!(d.plan, green_deer::DPlan::Fly { .. }) {
                        near_looks += 1;
                        if (d.body.at.x - g.cam.x).abs() < g.cam.half_width_at(d.body.at.y, g.aspect) { in_view += 1; }
                    }
                }
                last_chore_n = g.tally.aviator_chores;
            }
            let tl = &g.tally;
            eprintln!("seed {seed}: pogos {} ways {:?} peak {} avalanche set off {} chores {last_chore_n} returns {} carrots {}; aviator in view {:.0}% of its time at home",
                tl.pogos, tl.ways, tl.peak_smacks, tl.slides_set_off, tl.returns, tl.carrots_crunched, 100.0 * in_view as f32 / near_looks.max(1) as f32);
            assert!(seen > 0 && tl.seasons == 1, "{seed}: one aviator, from the start");
            assert!(tl.pogos >= 1 && tl.ways.iter().all(|&n| n >= 1), "{seed}: the prelude and all four ways in ten minutes: {:?}", tl.ways);
            assert!(tl.peak_smacks >= 1 && tl.slides_set_off >= 1, "{seed}: into the peak, and the avalanche");
            assert!(last_chore_n >= 4, "{seed}: a deer thing between goes");
            assert!(tl.rescues >= 1, "{seed}: a kind muskox brings it back from the peak");
            assert!(in_view as f32 >= 0.8 * near_looks as f32, "{seed}: mostly on the screen");
            // and it's the same deer for good (a go that lands it past a wing: it walks back in)
            while t < 1800.0 { t += dt; g.update(t, dt); }
            assert_eq!(g.tally.seasons, 1, "{seed}: still the one aviator after half an hour");
        }
    }

    #[test]
    fn the_fox_sometimes_catches_a_lemming_and_eats_it_warily() {
        // user, session 3: "hunt success from time to time with a bit of time spent crunching / eating a mouse"; "very
        // suspicious of any other animal on screen while it eats and lingers in one spot... its head might point at
        // nearby animals. It might run a distance and continue eating its prize."
        let mut g = Green::new(16.0 / 9.0, 53);
        g.set_prefs(&Prefs { crowd: 10, ..Default::default() });
        let (dt, mut t) = (0.05, 0.0);
        let mut longest_meal = 0.0f32;
        let mut meal = 0.0f32;
        while t < 4.0 * 3600.0 {
            t += dt;
            g.update(t, dt);
            let eating = g.guests.fox.as_ref().is_some_and(|f| matches!(f.0.doing, crate::guests::FoxDo::Eat | crate::guests::FoxDo::Dash));
            meal = if eating { meal + dt } else { 0.0 };
            longest_meal = longest_meal.max(meal);
        }
        let tl = &g.tally;
        eprintln!("foxes {}, pounces {}, lemmings {}, eaten {}, stares {}, dashes {}; longest meal {longest_meal:.0} s", tl.foxes, tl.pounces, tl.lemmings, tl.lemmings_eaten, tl.fox_stares, tl.fox_dashes);
        assert!(tl.lemmings > 0 && tl.lemmings < tl.pounces, "from time to time, not every time");
        assert!(tl.lemmings_eaten + 1 >= tl.lemmings, "every one eaten (but perhaps the last)");
        assert!(tl.fox_stares > 0 && tl.fox_dashes > 0, "a wary eater: stares, and runs off with it");
        assert!(longest_meal > 8.0 && longest_meal < 60.0, "a bit of time spent crunching ({longest_meal:.0} s)");
    }

    #[test]
    fn every_scarf_stays_tied_on_where_it_is_drawn() {
        // user, session 3: scarves "off doing their own thing away from bodies"; "clothes should stay attached (until
        // dropped)". Each actor's tails start at its knot as drawn, every frame, in every yard: leaping, flying,
        // tumbling, sparring, riding a muskox, bowled over, mid-turn, on all fours or standing.
        for yard in [Yard::Elves, Yard::Reindeer, Yard::Penguins, Yard::Bears] {
            let mut g = Green::new(16.0 / 9.0, 31);
            g.set_prefs(&Prefs { crowd: 8, ..Default::default() });
            g.set_yard(yard);
            let (dt, mut t) = (1.0 / 30.0, 0.0);
            let mut worst = (0.0f32, String::new());
            let mut keep = |gap: Option<f32>, who: &dyn Fn() -> String| if let Some(x) = gap { if x > worst.0 { worst = (x, who()); } };
            while t < 600.0 {
                t += dt;
                g.update(t, dt);
                for e in &g.elves { keep(e.p.scarf_gap(), &|| format!("an elf, {:?}", e.plan)); }
                for d in &g.deer.all { keep(d.body.scarf_gap(), &|| format!("a deer, {:?}", d.plan)); }
                for b in &g.bears.all { keep(b.body.scarf_gap(), &|| "a bear".to_string()); }
                for p in &g.penguins { keep(p.body.scarf_gap(), &|| format!("a penguin, {:?}", p.plan)); }
                for m in &g.guests.musk { keep(m.scarf_gap(), &|| "a muskox".to_string()); }
                if let Some(f) = &g.guests.ferry { keep(f.musk.scarf_gap(), &|| "the kind muskox".to_string()); }
                if let Some(f) = &g.guests.fox { keep(f.0.scarf_gap(), &|| format!("the fox, {:?}", f.0.doing)); }
            }
            assert!(worst.0 < 0.05, "{yard:?}: tails {:.2} heights off the knot ({})", worst.0, worst.1);
        }
    }

    #[test]
    fn elves_drag_empty_boxes_to_the_fire_and_deer_dig_up_carrot_patches() {
        // user, session 3: "elves to occasionally drag open empty boxes to the burn barrel fire where the empty box
        // slowly sinks out of sight"; "the rare revealed carrot patch... about 1 in 3 times a deer paw open a hole"
        let mut g = Green::new(16.0 / 9.0, 47);
        g.set_prefs(&Prefs { crowd: 8, ..Default::default() });
        let mut t = 0.0;
        let mut towed = false;
        for _ in 0..(60 * 60 * 20) {
            t += 0.05;
            g.update(t, 0.05);
            towed |= g.elves.iter().any(|e| matches!(e.plan, Plan::Kindle { grip: true, .. }));
            for b in &g.gifts.all { assert!(b.burn.is_none() || (b.held.is_none() && b.sat_in.is_none()), "nobody holds or sits in a burning box"); }
        }
        let burning = g.gifts.all.iter().filter(|b| b.burn.is_some()).count();
        eprintln!("boxes {} opened {} burnt {} (burning now {burning}), towed {towed}", g.tally.boxes, g.tally.opened, g.tally.boxes_burnt);
        assert!(towed && g.tally.boxes_burnt >= 1, "an empty box or two to the fire");
        assert!(burning <= 2, "they burn away, not pile up in the barrel");
        // the deer's yard: carrots in about a third of the digs, crunched
        let mut g = Green::new(16.0 / 9.0, 23);
        g.set_prefs(&Prefs { crowd: 6, ..Default::default() });
        g.set_yard(Yard::Reindeer);
        let mut t = 0.0;
        for _ in 0..(60 * 60 * 20) { t += 0.05; g.update(t, 0.05); }
        let tl = &g.tally;
        eprintln!("digs {}, carrot patches {}, carrots crunched {}", tl.craters, tl.carrot_patches, tl.carrots_crunched);
        // (about one dig in three; the aviator's always turn some up, so a little more than a third in all)
        assert!(tl.carrot_patches > 0 && tl.carrot_patches * 10 < tl.craters * 7 && tl.carrot_patches * 6 > tl.craters, "about one dig in three, and the aviator's");
        assert!(tl.carrots_crunched > 0, "and crunched");
    }

    #[test]
    fn warm_weather_melts_a_few_lichen_holes_in_every_yard_but_the_sky() {
        // user, session 3: "warm mode should pop a few 'lichen holes' into most scenes... except perhaps sky mode"
        for (yard, temp, want) in [(Yard::Elves, crate::scene::temp::WARM, true), (Yard::Penguins, crate::scene::temp::WARM, true),
                                   (Yard::Bears, crate::scene::temp::WARM, true), (Yard::Aurora, crate::scene::temp::WARM, false),
                                   (Yard::Elves, crate::scene::temp::POLAR, false)] {
            let mut g = Green::new(16.0 / 9.0, 43);
            g.set_prefs(&Prefs { temp, ..Default::default() });
            g.set_yard(yard);
            let (mut t, mut most) = (0.0, 0);
            for _ in 0..(10 * 60 * 20) {
                t += 0.05;
                g.update(t, 0.05);
                let (cam, aspect) = (g.cam, g.aspect);
                most = most.max(g.deer.craters.iter().filter(|c| c.melt && (c.x - cam.x).abs() < cam.half_width_at(c.z, aspect) + 0.5).count());
                assert!(g.deer.craters.iter().filter(|c| c.melt).count() <= 12, "out of view, a bounded few");
            }
            assert_eq!(most > 0, want, "{yard:?} temp {temp}: {most} at most");
            assert!(most <= 6, "a few in view, not a rash ({most}; the camera can drift back over older ones)");
            if want { assert!(most >= 3, "{yard:?}: a few ({most})"); }
        }
    }

    #[test]
    fn a_mini_avalanche_brings_a_dozen_piles_down_and_buries_the_lichen_it_rolls_over() {
        // user, session 3: "a mini avalanche of reindeer treats? maybe a total of 12 ball piles at each avalanche";
        // "the snow balls should cover anything they pass over with snow (or they delete lichen patches when they touch them)"
        // Dec 2: the deer's yard only when the aviator sets one off; the penguins' and the bears' by a rare chance
        // (0.075% a second, one in about 22 minutes); the green never
        for yard in [Yard::Reindeer, Yard::Penguins, Yard::Bears] {
            let mut g = Green::new(16.0 / 9.0, 37);
            g.set_prefs(&Prefs { crowd: 6, ..Default::default() });
            g.set_yard(yard);
            let mut t = 0.0;
            let (mut most_live, mut most_slide_piles, mut covered) = (0, 0, false);
            for _ in 0..(if yard == Yard::Reindeer { 45 } else { 150 } * 60 * 20) {
                t += 0.05;
                // lichen across the lower slope, re-laid now and then, for the balls to find
                if yard == Yard::Reindeer && g.deer.craters.len() < 4 {
                    for k in 0..4 { let x = g.cam.x - 3.0 + 2.0 * k as f32; g.deer.craters.push(green_deer::Crater { x, z: 5.0, born: t, fading: None, melt: false, carrots: 0 }); }
                }
                g.update(t, 0.05);
                let live = g.snowballs.piles.iter().filter(|p| p.fade() == 0.0).count();
                most_live = most_live.max(live);
                most_slide_piles = most_slide_piles.max(g.snowballs.piles.iter().filter(|p| p.fade() == 0.0 && p.id >= 1 << 40).count());
                covered |= g.tally.patches_buried > 0;
                assert!(g.deer.craters.iter().filter(|c| c.fading.is_none()).count() <= 12 + 4);
            }
            let tl = &g.tally;
            eprintln!("{yard:?}: avalanches {}, balls {}, most live piles {most_live}, lichen buried {}", tl.avalanches, tl.slide_balls, tl.patches_buried);
            assert!(tl.avalanches >= 2, "{yard:?}: avalanches now and then");
            if yard == Yard::Reindeer { assert_eq!(tl.avalanches, tl.slides_set_off, "the deer's yard: only the aviator's"); }
            else { assert!(tl.avalanches <= 16 && tl.slides_set_off == 0, "{yard:?}: rare, by chance ({} in 150 minutes)", tl.avalanches); }
            assert!(tl.slide_balls as usize >= green_slide::SLIDE_BALLS * (tl.avalanches as usize - 1), "a dozen balls each");
            assert!(most_live <= 20 + 1, "{yard:?}: the pile cap holds ({most_live})");
            if yard == Yard::Reindeer { assert!(covered, "a ball buries lichen it rolls over"); }
            let _ = most_slide_piles;
        }
        let mut g = Green::new(16.0 / 9.0, 37);
        let mut t = 0.0;
        for _ in 0..(60 * 60 * 20) { t += 0.05; g.update(t, 0.05); }
        assert_eq!(g.tally.avalanches, 0, "never on the elves' green");
    }

    #[test]
    fn under_the_great_bear_every_elf_is_a_friend_of_wildlife_and_the_bears_still_hunt() {
        // user, session 3: "great bear mode takes elves off the bear's menu"; the hunt itself (deer, penguins) goes on
        for yard in [Yard::Elves, Yard::Bears, Yard::Reindeer] {
            let mut g = Green::new(16.0 / 9.0, 41);
            g.set_prefs(&Prefs { crowd: 12, friends: true, ..Default::default() });
            g.set_yard(yard);
            let mut t = 0.0;
            for _ in 0..(2 * 3600 * 20) {
                t += 0.05;
                g.update(t, 0.05);
                assert!(!g.elves.iter().any(|e| matches!(e.plan, Plan::Eaten { .. })), "{yard:?}: an elf eaten at {t:.0} s");
                assert!(!g.den_hunting_elf(), "{yard:?}: the den hunting an elf at {t:.0} s");
            }
            let tl = &g.tally;
            assert_eq!((tl.elves_run_down, tl.ambushes), (0, 0), "{yard:?}: no elf run down or ambushed");
            if yard == Yard::Bears { assert!(tl.hunts > 0 && tl.elf_visits > 0, "the den still hunts ({}) and elves still visit ({})", tl.hunts, tl.elf_visits); }
        }
    }

    #[test]
    fn any_window_shape_draws_sanely_a_sliver_a_square_an_ultrawide_a_banner() {
        // user, session 3: "a 1x1 preview, a zero sized window, & ultrawide monitor too" (a zero-sized window keeps its
        // last shape: gpu::Gpu::resize ignores a zero; the keyboard's shapes are shaken in pulp::fuzz)
        for aspect in [0.05f32, 9.0 / 16.0, 1.0, 16.0 / 9.0, 32.0 / 9.0, 48.0 / 9.0, 20.0] {
            for yard in [Yard::Elves, Yard::Bears, Yard::Aurora] {
                let mut g = Green::new(aspect, 31);
                g.set_prefs(&Prefs { crowd: 8, look_up: true, ..Default::default() });
                g.set_yard(yard);
                let mut t = 0.0;
                for _ in 0..(90 * 20) { t += 0.05; g.update(t, 0.05); }
                let mut geo = VertexBuffers::new();
                g.draw(t, aspect, &mut geo);
                assert!(!geo.vertices.is_empty(), "{aspect} {yard:?}: nothing drawn");
                assert!(geo.vertices.iter().all(|v| v.pos.iter().chain(v.color.iter()).all(|x| x.is_finite())), "{aspect} {yard:?}: a non-finite vertex");
                assert!(geo.indices.iter().all(|i| (*i as usize) < geo.vertices.len()), "{aspect} {yard:?}: an index past the end");
                // the screen is covered: the sky's band reaches both edges (no hole at the sides of an ultrawide)
                let xs = geo.vertices.iter().map(|v| v.pos[0]);
                let (lo, hi) = xs.fold((f32::MAX, f32::MIN), |m, x| (m.0.min(x), m.1.max(x)));
                assert!(lo <= -0.999 && hi >= 0.999, "{aspect} {yard:?}: the drawing spans {lo:.3}..{hi:.3}");
            }
        }
    }

    #[test]
    #[ignore]
    fn soak_eight_hours_in_every_yard_with_the_jolts_a_real_computer_gives() {
        // roadmap: a long night, simulated, for slow leaks and runaway lists. Each yard (the aurora's with the look up
        // too) for SOAK_H hours at 20 steps a second, with the jolts a real machine gives: a long frame after sleep, a
        // zero-length frame, the clock passing the shader's hour wrap. Every simulated quarter hour it draws a frame
        // and checks the drawing is finite and the busy lists bounded; each hour it notes the process's resident
        // memory. At the end: no list grew without end (the last hours no bigger than a margin over the first), and
        // memory settled (the last hours' within a margin of the second hour's).
        let hours: usize = std::env::var("SOAK_H").ok().and_then(|v| v.parse().ok()).unwrap_or(8);
        let rss = || std::fs::read_to_string("/proc/self/statm").ok().and_then(|s| s.split_whitespace().nth(1)?.parse::<usize>().ok()).map_or(0, |p| p * 4096 / 1024);
        let a = 16.0 / 9.0;
        for (name, yard, look_up) in [("elves", Yard::Elves, false), ("penguins", Yard::Penguins, false), ("reindeer", Yard::Reindeer, false), ("bears", Yard::Bears, false), ("aurora", Yard::Aurora, false), ("aurora, look up", Yard::Aurora, true)] {
            let mut g = Green::new(a, 77);
            g.set_prefs(&Prefs { crowd: 12, shine: true, look_up, ..Default::default() });
            g.set_yard(yard);
            let dt = 0.05;
            let mut t = 0.0f32;
            let (mut verts, mut lists, mut mem) = (Vec::new(), Vec::new(), Vec::new());
            for h in 0..hours {
                let (mut vmax, mut lmax) = (0usize, 0usize);
                for q in 0..4 {
                    for k in 0..(15 * 60 * 20) {
                        let step = match (h, q, k) {
                            (2, 1, 0) => 600.0, // the laptop slept ten minutes
                            (3, 2, 0) => 0.0,   // a frame of no time at all
                            (5, 0, 0) => 4.0,   // a stall
                            _ => dt,
                        };
                        t += step;
                        g.update(t, step);
                    }
                    let mut geo = VertexBuffers::new();
                    g.draw(t, a, &mut geo);
                    assert!(geo.vertices.iter().all(|v| v.pos.iter().chain(v.color.iter()).all(|x| x.is_finite())), "{name}: a non-finite vertex at {:.1} h", t / 3600.0);
                    assert!(geo.indices.iter().all(|i| (*i as usize) < geo.vertices.len()), "{name}: an index past the end");
                    let busy = g.elves.len() + g.loose.len() + g.arrivals.len() + g.penguins.len() + g.penguin_queue.len() + g.brush_prev.len() + g.snowballs.piles.len() + g.snowballs.splats.len();
                    vmax = vmax.max(geo.vertices.len());
                    lmax = lmax.max(busy);
                }
                verts.push(vmax); lists.push(lmax); mem.push(rss());
                eprintln!("{name:>15} hour {:>2}: {:>7} vertices, {:>4} busy, {:>7} KiB resident", h + 1, vmax, lmax, mem[h]);
            }
            if hours >= 4 {
                let first = |v: &Vec<usize>| *v[..2].iter().max().unwrap();
                let last = |v: &Vec<usize>| *v[hours - 2..].iter().max().unwrap();
                assert!(last(&verts) <= first(&verts) * 3 / 2 + 2000, "{name}: the drawing keeps growing {verts:?}");
                assert!(last(&lists) <= first(&lists) * 3 / 2 + 20, "{name}: some list keeps growing {lists:?}");
                assert!(mem[hours - 1] <= mem[1] + mem[1] / 5 + 8 * 1024, "{name}: memory keeps growing {mem:?} KiB");
            }
        }
    }

    #[test]
    #[ignore]
    fn mirror_tour_passage() {
        // the tour's passage as the app plays it: two seconds in the elves' green, the nine-second passage (the yards
        // swapped at its top: a new scene in the next yard, carrying on the same sky), two seconds in the new yard
        let (w, h) = (960usize, 540usize);
        let a = 16.0 / 9.0;
        let next = match std::env::var("MIRROR_TO").as_deref() { Ok("bears") => Yard::Bears, Ok("penguins") => Yard::Penguins, Ok("aurora") => Yard::Aurora, _ => Yard::Reindeer };
        std::fs::create_dir_all("/home/claude/out/tour").unwrap();
        let mut g = Green::new(a, 12);
        g.set_prefs(&Prefs { crowd: 8, ..Default::default() });
        let dt = 1.0 / 30.0;
        let mut t = 0.0;
        while t < 120.0 { t += dt; g.update(t, dt); }
        let mut k = 0;
        let (pass, total) = (crate::tour::PASSAGE, 2.0 + crate::tour::PASSAGE + 2.0);
        let mut swapped = false;
        let mut s = 0.0;
        while s < total {
            s += dt;
            let p = ((s - 2.0) / pass).clamp(0.0, 1.0);
            let travel = (s > 2.0 && s < 2.0 + pass).then_some(p);
            if !swapped && p >= 0.5 {
                let sky = g.sky.clone();
                let mut n = Green::new(a, 12);
                n.set_prefs(&Prefs { crowd: 8, ..Default::default() });
                n.set_yard(next);
                n.adopt_sky(sky);
                g = n;
                t = 0.0;
                swapped = true;
            }
            g.set_travel(travel);
            t += dt;
            g.update(t, dt);
            if (s * 12.0) as usize >= k {
                let mut geo = VertexBuffers::new();
                g.draw(t, a, &mut geo);
                crate::mirror::save_png(&format!("/home/claude/out/tour/f_{k:03}.png"), &crate::mirror::raster(&geo, w, h, 1, crate::gpu::CLEAR_RGB), w, h).unwrap();
                k += 1;
            }
        }
    }

    #[test]
    #[ignore]
    fn mirror_deer_games() {
        // the reindeer yard until a deer starts MIRROR_GAME (fly, spar, crater, snack, pronk; or a way of flying:
        // pendulum, rotor, drone; or avalanche: 14 s, two frames a second), then 12 s of it at 12 frames a second
        let (w, h) = (960usize, 540usize);
        let a = 16.0 / 9.0;
        let game = std::env::var("MIRROR_GAME").unwrap_or_else(|_| "fly".into());
        let dir = format!("/home/claude/out/deer_{game}");
        std::fs::create_dir_all(&dir).unwrap();
        let mut g = Green::new(a, std::env::var("MIRROR_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(23));
        g.set_prefs(&Prefs { crowd: 6, ..Default::default() });
        g.set_yard(Yard::Reindeer);
        for k in 0..6 { let x = g.cam.x - 3.0 + 1.2 * k as f32; let z = 2.6 + 0.4 * (k % 3) as f32; let b = g.ground.height(x, z); g.snowballs.piles.push(crate::snowball::Pile::new(9_000 + k, x, z, b, 6)); }
        let started = |g: &Green| (game == "ferry" && g.guests.ferry.is_some()) || (game == "avalanche" && g.tally.avalanches > 0) || g.deer.all.iter().any(|d| match (game.as_str(), d.plan) {
            ("pendulum" | "rotor" | "drone" | "goggles", green_deer::DPlan::Fly { .. }) => format!("{:?}", d.way).to_lowercase() == game,
            ("fly", green_deer::DPlan::Fly { .. }) | ("spar", green_deer::DPlan::Spar { .. }) | ("pronk", green_deer::DPlan::Pronk { .. }) => true,
            ("crater", green_deer::DPlan::Crater { .. }) | ("snack", green_deer::DPlan::Snack { bite: Some(_), .. }) => true,
            _ => false,
        });
        let dt = 1.0 / 30.0;
        let mut t = 0.0;
        while !started(&g) && t < if game == "goggles" || game == "ferry" { 4.0 * 3600.0 } else { 3600.0 } { t += dt; g.update(t, dt); }
        let t0 = t;
        let mut k = 0;
        let fps = if game == "avalanche" { 2.0 } else { 12.0 }; // the avalanche: every half second for its 14 s
        while t < t0 + match game.as_str() { "avalanche" => 14.0, "goggles" => 21.0, "ferry" => 30.0, _ => 12.0 } {
            t += dt;
            g.update(t, dt);
            if ((t - t0) * fps) as usize >= k {
                let mut geo = VertexBuffers::new();
                g.draw(t, a, &mut geo);
                crate::mirror::save_png(&format!("{dir}/f_{k:03}.png"), &crate::mirror::raster(&geo, w, h, 1, crate::gpu::CLEAR_RGB), w, h).unwrap();
                let flier = if game == "crater" { g.deer.all.iter().find(|d| matches!(d.plan, green_deer::DPlan::Crater { .. })) } else if game == "ferry" { g.deer.aviator.and_then(|a| g.deer.all.iter().find(|d| d.body.id == a)) } else { g.deer.all.iter().find(|d| matches!(d.plan, green_deer::DPlan::Fly { .. })) };
                if let Some(d) = flier {
                    let b = &d.body;
                    if let (Some(p), Some(u)) = (g.cam.project(b.at.x, b.lift + b.air * b.h, b.at.y), g.cam.project(b.at.x, b.lift + b.air * b.h + 1.0, b.at.y)) {
                        let px = |q: crate::sim::Vec2| ((q.x / a * 0.5 + 0.5) * w as f32, (0.5 - q.y * 0.5) * h as f32);
                        let ((x, y), (_, yu)) = (px(p), px(u));
                        eprintln!("at {k} {x:.0} {y:.0} {:.0} {:?} nod {:.2}", (y - yu).abs(), d.plan, b.nod);
                    }
                }
                k += 1;
            }
        }
        eprintln!("{game} from {t0:.0} s");
    }

    #[test]
    #[ignore]
    fn mirror_penguin_battle() {
        // the penguin yard until a battle's building its piles, then 16 s at 12 frames a second
        let (w, h) = (960usize, 540usize);
        let a = 16.0 / 9.0;
        std::fs::create_dir_all("/home/claude/out/battle").unwrap();
        let mut g = Green::new(a, std::env::var("MIRROR_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(17));
        g.set_prefs(&Prefs { crowd: 6, ..Default::default() });
        g.set_yard(Yard::Penguins);
        let dt = 1.0 / 30.0;
        let mut t = 0.0;
        while !g.drills.battles.iter().any(|b| b.state == green_drill::BState::Build) && t < 3600.0 { t += dt; g.update(t, dt); }
        let t0 = t;
        let mut k = 0;
        while t < t0 + 16.0 {
            t += dt;
            g.update(t, dt);
            if ((t - t0) * 12.0) as usize >= k {
                let mut geo = VertexBuffers::new();
                g.draw(t, a, &mut geo);
                crate::mirror::save_png(&format!("/home/claude/out/battle/f_{k:03}.png"), &crate::mirror::raster(&geo, w, h, 1, crate::gpu::CLEAR_RGB), w, h).unwrap();
                k += 1;
            }
        }
        eprintln!("battle from {t0:.0} s; hits {}", g.tally.pen_hits);
    }

    #[test]
    #[ignore]
    fn mirror_guests() {
        // MIRROR_GUEST=fox (any yard: the elves') or muskox (the penguins'): until it's there (the fox listening, the ring
        // formed), then 10 s at 12 frames a second
        let (w, h) = (960usize, 540usize);
        let a = 16.0 / 9.0;
        let who = std::env::var("MIRROR_GUEST").unwrap_or_else(|_| "fox".into());
        let dir = format!("/home/claude/out/guest_{who}");
        std::fs::create_dir_all(&dir).unwrap();
        let mut g = Green::new(a, 29);
        g.set_prefs(&Prefs { crowd: 6, ..Default::default() });
        g.set_yard(match who.as_str() { "fox" => Yard::Reindeer, "lemming" => Yard::Elves, _ => Yard::Penguins });
        if who == "lemming" { g.set_prefs(&Prefs { crowd: 10, ..Default::default() }); }
        let dt = 1.0 / 30.0;
        let mut t = 0.0;
        let there = |g: &Green| if who == "lemming" { g.tally.lemmings > 0 } else if who == "giving" { g.tally.ring_gave_ground > 0 } else if who == "fox" { g.guests.fox.as_ref().is_some_and(|f| f.0.doing == crate::guests::FoxDo::Listen) } else { g.tally.worry_rings > 0 };
        while !there(&g) && t < 4.0 * 3600.0 { t += dt; g.update(t, dt); }
        let t0 = t;
        let mut k = 0;
        let (span, fps) = match who.as_str() { "giving" => (60.0, 0.5), "lemming" => (24.0, 6.0), _ => (10.0, 12.0) }; // giving: a frame every 2 s for a minute
        while t < t0 + span {
            t += dt;
            g.update(t, dt);
            if ((t - t0) * fps) as usize >= k {
                let marching = g.penguins.iter().filter(|p| matches!(p.plan, PPlan::March { .. })).count();
                if who == "giving" { eprintln!("frame {k}: ring {:.2} from home, giving {}, marching {marching}", g.guests.mid.sub(g.guests.home).len(), g.guests.giving); }
                let mut geo = VertexBuffers::new();
                g.draw(t, a, &mut geo);
                crate::mirror::save_png(&format!("{dir}/f_{k:03}.png"), &crate::mirror::raster(&geo, w, h, 1, crate::gpu::CLEAR_RGB), w, h).unwrap();
                if let Some(f) = &g.guests.fox { if let Some(p) = g.cam.project(f.0.at.x, f.0.lift, f.0.at.y) { eprintln!("px {k} {:.0} {:.0} {:?}", (p.x / a * 0.5 + 0.5) * w as f32, (0.5 - p.y * 0.5) * h as f32, f.0.doing); } }
                k += 1;
            }
        }
        if let Some(f) = &g.guests.fox { eprintln!("fox at {:.1},{:.1}", f.0.at.x, f.0.at.y); }
        eprintln!("{who} from {t0:.0} s; cam {:.1}", g.cam.x);
    }

    #[test]
    #[ignore]
    fn mirror_carrots_and_kindling() {
        // a carrot patch close up (the deer's yard), and an empty box going into the fire (the green)
        let (w, h) = (960usize, 540usize);
        let a = 16.0 / 9.0;
        let shot = |g: &Green, t: f32, at: [f32; 3], name: &str| {
            let mut geo = VertexBuffers::new();
            g.draw(t, a, &mut geo);
            let img = crate::mirror::raster(&geo, w, h, 1, crate::gpu::CLEAR_RGB);
            crate::mirror::save_png(&format!("/home/claude/out/{name}.png"), &img, w, h).unwrap();
            if let (Some(p), Some(u)) = (g.cam.project(at[0], at[1], at[2]), g.cam.project(at[0], at[1] + 1.0, at[2])) {
                eprintln!("{name} at {:.0} {:.0} {:.0}", (p.x / a * 0.5 + 0.5) * w as f32, (0.5 - p.y * 0.5) * h as f32, (p.y - u.y).abs() * 0.5 * h as f32);
            }
        };
        let mut g = Green::new(a, 23);
        g.set_prefs(&Prefs { crowd: 6, ..Default::default() });
        g.set_yard(Yard::Reindeer);
        let mut t = 0.0;
        while t < 3600.0 && !g.deer.craters.iter().any(|c| c.carrots >= 4 && (c.x - g.cam.x).abs() < 4.0) { t += 0.05; g.update(t, 0.05); }
        let c = g.deer.craters.iter().find(|c| c.carrots >= 4).unwrap();
        let at = [c.x, g.ground.height(c.x, c.z), c.z];
        shot(&g, t, at, "carrots");
        let mut g = Green::new(a, 47);
        g.set_prefs(&Prefs { crowd: 8, ..Default::default() });
        let mut t = 0.0;
        let mut towing_shot = false;
        while t < 3600.0 {
            t += 0.05;
            g.update(t, 0.05);
            let tow = if towing_shot { None } else { g.elves.iter().find(|e| matches!(e.plan, Plan::Kindle { grip: true, .. })).map(|e| e.p.at) };
            if let Some(e_at) = tow {
                let at = [e_at.x, g.ground.height(e_at.x, e_at.y), e_at.y];
                for _ in 0..40 { t += 0.05; g.update(t, 0.05); }
                shot(&g, t, at, "kindle_tow");
                towing_shot = true;
            }
            if let Some(b) = g.gifts.all.iter().find(|b| b.burn.is_some_and(|x| x > 0.3)) {
                let at = [b.at.x, b.lift, b.at.y];
                shot(&g, t, at, "kindle_burn");
                break;
            }
        }
    }

    #[test]
    #[ignore]
    fn mirror_aviator_story() {
        // the deer yard's first ten minutes: a frame a moment after each beat of the aviator's round
        let (w, h) = (960usize, 540usize);
        let a = 16.0 / 9.0;
        let mut g = Green::new(a, 23);
        g.set_prefs(&Prefs { crowd: 6, ..Default::default() });
        g.set_yard(Yard::Reindeer);
        let (dt, mut t) = (1.0 / 30.0, 0.0);
        let beats = |g: &Green| { let tl = &g.tally; (tl.pogos, tl.ways, tl.aviator_chores, tl.peak_smacks, tl.slides_set_off, tl.returns) };
        let mut last = beats(&g);
        let mut due: Vec<(f32, String)> = Vec::new();
        let mut n = 0;
        while t < 600.0 {
            t += dt;
            g.update(t, dt);
            let now = beats(&g);
            if now != last {
                let what = if now.0 != last.0 { "pogo" } else if now.1 != last.1 { "flight" } else if now.2 != last.2 { "chore" } else if now.3 != last.3 { "peak" } else if now.4 != last.4 { "avalanche" } else { "back" };
                let wait = match what { "pogo" => 2.5, "flight" => 4.0, "chore" => 9.0, "avalanche" => 2.0, "back" => 3.0, _ => 0.3 };
                due.push((t + wait, what.to_string()));
                last = now;
            }
            if let Some(k) = due.iter().position(|d| t >= d.0) {
                let (_, what) = due.remove(k);
                let mut geo = VertexBuffers::new();
                g.draw(t, a, &mut geo);
                crate::mirror::save_png(&format!("/home/claude/out/story_{n:02}.png"), &crate::mirror::raster(&geo, w, h, 1, crate::gpu::CLEAR_RGB), w, h).unwrap();
                eprintln!("story {n:02} {what} at {t:.0} s");
                n += 1;
            }
        }
    }

    #[test]
    #[ignore]
    fn mirror_warm() {
        // the green and the penguins' yard in warm weather, ten minutes in: its lichen holes
        let (w, h) = (960usize, 540usize);
        let a = 16.0 / 9.0;
        for (name, yard) in [("green", Yard::Elves), ("penguins", Yard::Penguins)] {
            let mut g = Green::new(a, 43);
            g.set_prefs(&Prefs { temp: crate::scene::temp::WARM, crowd: 6, ..Default::default() });
            g.set_yard(yard);
            let mut t = 0.0;
            while t < 600.0 { t += 0.05; g.update(t, 0.05); }
            let mut geo = VertexBuffers::new();
            g.draw(t, a, &mut geo);
            crate::mirror::save_png(&format!("/home/claude/out/warm_{name}.png"), &crate::mirror::raster(&geo, w, h, 1, crate::gpu::CLEAR_RGB), w, h).unwrap();
            for c in g.deer.craters.iter().filter(|c| c.melt) {
                if let Some(p) = g.cam.project(c.x, g.ground.height(c.x, c.z), c.z) { eprintln!("{name} hole at {:.0} {:.0}, age {:.0}", (p.x / a * 0.5 + 0.5) * w as f32, (0.5 - p.y * 0.5) * h as f32, t - c.born); }
            }
        }
    }

    // roadmap: the Space picker's marks agree with the picture. In each yard,
    // a little way in, every mark's middle triangle's centroid is asked of
    // the frame: it must come back as that actor or one drawn later (on top
    // of it there), never one drawn earlier, and every species on stage
    // must be pickable somewhere. Run with MIRROR_PICK=1 (and --ignored on
    // mirror_picker) to see each yard with every picked actor washed.
    fn picked_yard(yard: Yard, secs: f32) -> (VertexBuffers<GpuVertex, u32>, Vec<crate::scene::Mark>, Vec<usize>) {
        let a = 16.0 / 9.0;
        let mut g = Green::new(a, 77);
        g.set_prefs(&Prefs { crowd: 7, ..Default::default() });
        g.set_yard(yard);
        let mut t = 0.0;
        while t < secs { t += 0.05; g.update(t, 0.05); }
        let mut geo = VertexBuffers::new();
        let marks = g.draw_marked(t, a, &mut geo);
        let hits = marks.iter().enumerate().map(|(k, m)| {
            let n = (m.tris.end - m.tris.start) / 3;
            let t0 = m.tris.start + 3 * (n / 2);
            let c = (0..3).fold([0.0f32; 2], |s, j| { let p = geo.vertices[geo.indices[t0 + j] as usize].pos; [s[0] + p[0] / 3.0, s[1] + p[1] / 3.0] });
            let got = crate::scene::pick(&geo, &marks, Vec2::new(c[0] * a, c[1]), a).expect("its own triangle holds its centroid");
            let at = marks.iter().position(|x| std::ptr::eq(x, got)).unwrap();
            assert!(at >= k, "{yard:?}: {:?} picked as {:?}, drawn before it", m.who, got.who);
            at
        }).collect();
        (geo, marks, hits)
    }

    #[test]
    fn the_picker_finds_each_actor_where_it_is_on_top() {
        use crate::scene::Who;
        let kind = |w: &Who| match w { Who::Elf { .. } => None, Who::Kind { species, .. } => Some(*species) };
        for yard in [Yard::Elves, Yard::Penguins, Yard::Bears] {
            let (_, marks, hits) = picked_yard(yard, 120.0);
            let mut on: Vec<_> = marks.iter().map(|m| kind(&m.who)).collect();
            let mut picked: Vec<_> = hits.iter().map(|&k| kind(&marks[k].who)).collect();
            on.sort_by_key(|x| format!("{x:?}"));
            on.dedup();
            picked.sort_by_key(|x| format!("{x:?}"));
            picked.dedup();
            assert_eq!(picked, on, "{yard:?}: everything on stage can be picked somewhere (None: an elf)");
            assert!(on.len() >= 2, "{yard:?}: something besides the pines ({on:?})");
        }
    }

    // roadmap: paint handed to the stage reaches every actor on it. Each yard
    // two minutes in is drawn twice, the same moment: in stock paint, then
    // with every species in its loud livery (livery::numbers). Each actor's
    // triangles (its picker mark) must change colour: a good share of its
    // vertices when it's one of the kinds (not most: about half of any actor
    // is its dark outline, and scarves and hats keep theirs; paint that never
    // arrived changes none), and next to none when it's an elf. Every species must
    // turn up somewhere across the yards, so none slips through untested.
    #[test]
    fn paint_handed_to_the_stage_reaches_every_kind_on_it() {
        use crate::livery::{numbers, PaintShop, SPECIES};
        use crate::scene::Who;
        let mut loud = PaintShop::stock();
        for s in SPECIES { loud.put(numbers::loud(s).livery(s).clone()); }
        let loud = std::rc::Rc::new(loud);
        let a = 16.0 / 9.0;
        let mut seen = std::collections::BTreeSet::new();
        let mut low = std::collections::BTreeMap::new(); // each species' least-changed actor, for the record
        for yard in [Yard::Elves, Yard::Penguins, Yard::Reindeer, Yard::Bears, Yard::Aurora] {
            let mut g = Green::new(a, 77);
            g.set_prefs(&Prefs { crowd: 7, ..Default::default() });
            g.set_yard(yard);
            let mut t = 0.0;
            while t < 120.0 { t += 0.05; g.update(t, 0.05); if (t - 100.0).abs() < 0.03 { g.guests.hurry(); } }
            let (mut plain, mut dressed) = (VertexBuffers::new(), VertexBuffers::new());
            let before = g.draw_marked(t, a, &mut plain);
            g.set_shop(loud.clone());
            let after = g.draw_marked(t, a, &mut dressed);
            assert_eq!(before, after, "{yard:?}: the same moment draws the same actors");
            for m in &before {
                let verts = |geo: &VertexBuffers<GpuVertex, u32>| -> Vec<[f32; 4]> { m.tris.clone().map(|i| geo.vertices[geo.indices[i] as usize].color).collect() };
                let (p, d) = (verts(&plain), verts(&dressed));
                let moved = p.iter().zip(&d).filter(|(x, y)| (0..3).any(|k| (x[k] - y[k]).abs() > 1e-3)).count() as f32 / p.len().max(1) as f32;
                match m.who {
                    Who::Kind { species, .. } => {
                        seen.insert(format!("{species:?}"));
                        low.entry(format!("{species:?}")).and_modify(|x: &mut f32| *x = x.min(moved)).or_insert(moved);
                        assert!(moved > 0.15, "{yard:?}: a {species:?} kept its stock paint ({:.0}% of its vertices changed)", 100.0 * moved);
                    }
                    // (an elf holding a bauble up to a tree holds the baubles' paint: that one dot may change)
                    Who::Elf { .. } => assert!(moved < 0.05, "{yard:?}: an elf changed with the animals' paint ({:.0}%)", 100.0 * moved),
                }
            }
        }
        let want: std::collections::BTreeSet<String> = SPECIES.iter().map(|s| format!("{s:?}")).collect();
        eprintln!("least repainted, by species: {:?}", low.iter().map(|(k, v)| format!("{k} {:.0}%", 100.0 * v)).collect::<Vec<_>>());
        assert_eq!(seen, want, "every species is out on some yard to be checked");
    }

    // roadmap: the aurora yard's two views (Dustan, 12-07). Camera level, its
    // horizon sits AURORA_YARD_DIP - AURORA_YARD_DIP_LEVEL higher than looking
    // up (more trees and hills); a press of ] eases between them (a tenth of a
    // second in, barely moved; ten seconds in, there); and the sky's weather
    // runs there with the camera level (not the yard's own snow), as it does
    // in any yard while the sky tour is aloft, and in none level on the ground.
    #[test]
    fn the_aurora_yard_shows_more_land_with_the_camera_level() {
        let a = 16.0 / 9.0;
        let mut g = Green::new(a, 31);
        g.set_prefs(&Prefs { look_up: false, ..Default::default() });
        g.set_yard(Yard::Aurora);
        let mut t = 0.0;
        for _ in 0..20 { g.update(t, 0.05); t += 0.05; }
        // (the yard's own dip: the horizon itself also drifts with time on purpose, against burn-in)
        assert!((g.yard_dip - AURORA_YARD_DIP_LEVEL).abs() < 1e-4, "level: {:.3}", g.yard_dip);
        assert_ne!(g.sky_weather.mood, crate::flake::Mood::Snow, "watching the sky, camera level");
        g.set_prefs(&Prefs { look_up: true, ..Default::default() });
        g.update(t, 0.1); t += 0.1;
        let moved = g.yard_dip - AURORA_YARD_DIP_LEVEL;
        assert!(moved > 0.0 && moved < 0.05, "a press eases: {moved:.3} in a tenth of a second");
        for _ in 0..200 { g.update(t, 0.05); t += 0.05; }
        assert!((g.yard_dip - AURORA_YARD_DIP).abs() < 0.01, "looking up: {:.3}", g.yard_dip);
        let mut elves = Green::new(a, 31);
        elves.set_prefs(&Prefs { look_up: false, ..Default::default() });
        elves.update(0.0, 0.05);
        assert_eq!(elves.sky_weather.mood, crate::flake::Mood::Snow, "the elves' yard, camera level: its own snow");
        elves.set_travel(Some(0.5)); // the sky tour, mid-passage: all sky
        elves.update(0.05, 0.05);
        assert_ne!(elves.sky_weather.mood, crate::flake::Mood::Snow, "the sky tour aloft watches the sky");
    }

    // roadmap: looking up in paper weather, to out/paper_sky.png: the
    // aurora yard tipped fully up and held there, the sky's weather held at
    // paper, for MIRROR_T seconds (default 90: long enough for the tiny snow
    // to land and park); the scissors given real time to keep up.
    // cargo test --release mirror_paper_sky -- --ignored --nocapture
    #[test]
    #[ignore]
    fn mirror_paper_sky() {
        let (w, h) = (crate::mirror::env_f("MIRROR_W", 1280.0) as usize, crate::mirror::env_f("MIRROR_H", 720.0) as usize);
        let a = w as f32 / h as f32;
        let mut g = Green::new(a, crate::mirror::env_f("MIRROR_SEED", 77.0) as u64);
        let level = std::env::var("MIRROR_LEVEL").is_ok(); // (PULP's ] set to level: the camera never tips up)
        g.set_prefs(&Prefs { look_up: !level, ..Default::default() });
        g.set_yard(Yard::Aurora);
        let (mut t, dt, until) = (0.0, 0.05, crate::mirror::env_f("MIRROR_T", 90.0));
        while t < until {
            if !level { (g.up, g.up2) = (1.0, 1.0); }
            if g.sky_weather.mood != crate::flake::Mood::Snow { g.sky_weather.mood = crate::flake::Mood::Paper; }
            if g.paper.falling.len() < 2 { std::thread::sleep(std::time::Duration::from_millis(2)); }
            g.update(t, dt);
            t += dt;
        }
        eprintln!("{} paper flakes up, {} tiny flakes falling", g.paper.falling.len(), g.snow.falling());
        let mut geo = VertexBuffers::new();
        g.draw(t, a, &mut geo);
        std::fs::create_dir_all("out").unwrap();
        crate::mirror::save_png("out/paper_sky.png", &crate::mirror::raster(&geo, w, h, 2, crate::gpu::CLEAR_RGB), w, h).unwrap();
    }

    // roadmap: the tuner's paint out in the yard: the penguins' yard two
    // minutes in, its scene handed a pink gingham tux and deep-rose flippers
    // (as main hands it the tuner's draft), drawn alone (out/livery_yard.png)
    // and with the tuner over it (out/livery_yard_tuner.png).
    // cargo test --release mirror_livery_yard -- --ignored --nocapture
    #[test]
    #[ignore]
    fn mirror_livery_yard() {
        use crate::fabric::{Cloth, Spec, Weave};
        use crate::livery::{Finish, PaintShop, PenguinPart};
        let (w, h) = (crate::mirror::env_f("MIRROR_W", 960.0) as usize, crate::mirror::env_f("MIRROR_H", 540.0) as usize);
        let a = 16.0 / 9.0;
        let mut g = Green::new(a, 77);
        g.set_prefs(&Prefs { crowd: 7, ..Default::default() });
        g.set_yard(Yard::Penguins);
        let mut t = 0.0;
        while t < 120.0 { t += 0.05; g.update(t, 0.05); }
        let mut shop = PaintShop::stock();
        // (MIRROR_FX=frost or another effect's word: the tux wears it too, at MIRROR_FX_SCALE)
        let over = std::env::var("MIRROR_FX").ok().and_then(|w| crate::livery::Effect::from_word(&w))
            .map(|e| crate::livery::Overlay { effect: e, scale: crate::mirror::env_f("MIRROR_FX_SCALE", 1.0), strength: 1.0 });
        shop.set(PenguinPart::Tux, Finish::with(Cloth::from_spec(Spec::new(Weave::Gingham, &[[0.58, 0.29, 0.36], [0.45, 0.12, 0.22]])), over));
        shop.set(PenguinPart::Flippers, Finish::plain([0.45, 0.12, 0.22]));
        g.set_shop(std::rc::Rc::new(shop.clone()));
        let mut geo = VertexBuffers::new();
        g.draw(t, a, &mut geo);
        std::fs::create_dir_all("out").unwrap();
        crate::mirror::save_png("out/livery_yard.png", &crate::mirror::raster(&geo, w, h, 2, crate::gpu::CLEAR_RGB), w, h).unwrap();
        let mut kb = crate::pulp::keybox::Keybox::new(a);
        kb.livery_saved = shop;
        kb.took(crate::scene::Who::Kind { species: Species::Penguin, id: 0 }, None, 1.0);
        kb.draw(&mut geo, &crate::pulp::Settings::home(), 1.0, crate::pulp::keybox::Live { load: 0.3, cast: Default::default(), unsaved: false }, &[]);
        crate::mirror::save_png("out/livery_yard_tuner.png", &crate::mirror::raster(&geo, w, h, 2, crate::gpu::CLEAR_RGB), w, h).unwrap();
        eprintln!("out/livery_yard.png out/livery_yard_tuner.png");
    }

    #[test]
    #[ignore]
    fn mirror_picker() {
        let (w, h) = (960usize, 540usize);
        for (name, yard) in [("green", Yard::Elves), ("penguins", Yard::Penguins), ("reindeer", Yard::Reindeer), ("bears", Yard::Bears)] {
            let (mut geo, marks, mut hits) = picked_yard(yard, 120.0);
            hits.sort();
            hits.dedup();
            for (j, k) in hits.iter().enumerate() {
                let col = if j % 2 == 0 { [1.0, 0.66, 0.18, 0.45] } else { [0.3, 0.9, 1.0, 0.45] };
                crate::pulp::picker::wash(&mut geo, &marks[*k], col);
            }
            eprintln!("{name}: {} marks, picked {:?}", marks.len(), hits.iter().map(|k| marks[*k].who).collect::<Vec<_>>());
            std::fs::create_dir_all("out").unwrap();
            crate::mirror::save_png(&format!("out/picker_{name}.png"), &crate::mirror::raster(&geo, w, h, 1, crate::gpu::CLEAR_RGB), w, h).unwrap();
        }
    }

    #[test]
    #[ignore]
    fn mirror_bulb() {
        // the bulb, dim and bright: the elves' green (shine on) and a strong aurora night, each both ways (MIRROR_LOOK=1 for shine)
        let (w, h) = (960usize, 540usize);
        let a = 16.0 / 9.0;
        for (name, yard) in [("green", Yard::Elves), ("aurora", Yard::Aurora), ("penguins", Yard::Penguins), ("reindeer", Yard::Reindeer)] {
            let mut g = Green::new(a, 21);
            g.set_prefs(&Prefs { shine: true, crowd: 6, ..Default::default() });
            g.set_yard(yard);
            let dt = 1.0 / 20.0;
            let mut t = 0.0;
            while t < 1800.0 { t += dt; g.update(t, dt); if t > 240.0 && g.sky.borrow().activity() > 0.7 { break; } }
            for (b, tag) in [("0", "dim"), ("1", "bright")] {
                let mut geo = VertexBuffers::new(); // drawn for each (the raster takes the frame's lighten mark)
                g.draw(t, a, &mut geo);
                std::env::set_var("MIRROR_BRIGHT", b);
                crate::mirror::save_png(&format!("/home/claude/out/bulb_{name}_{tag}.png"), &crate::mirror::raster(&geo, w, h, 2, crate::gpu::CLEAR_RGB), w, h).unwrap();
            }
            std::env::remove_var("MIRROR_BRIGHT");
        }
    }

    #[test]
    #[ignore]
    fn mirror_starter_bear() {
        // Tinsel the bear for the plaque's starter: sitting, facing us, on a key colour (cut out after)
        let (w, h) = (900usize, 900usize);
        let mut rng = crate::sim::Rng::new(9);
        let mut bear = crate::bear::Bear::new(1, Vec2::new(0.0, 9.0), &mut rng);
        bear.yaw = 0.0;
        bear.stance = crate::bear::Stance::Sitting;
        bear.snap_pose();
        for _ in 0..40 { bear.step(0.05); }
        let cam = crate::camera::Camera::new(1.0, 0.0);
        let mut geo: VertexBuffers<GpuVertex, u32> = VertexBuffers::new();
        bear.draw(&mut geo, &cam, 1.0, crate::livery::PaintShop::stock_ref());
        crate::mirror::save_png("/home/claude/out/starter_bear_raw.png", &crate::mirror::raster(&geo, w, h, 3, [1.0, 0.0, 1.0]), w, h).unwrap();
    }

    #[test]
    fn the_sign_is_planted_in_view_clear_of_the_pines_and_stays_put_as_the_view_pans() {
        // user, session 3: the plaque "planted like trees, not anywhere on the screen"
        let path = std::env::temp_dir().join(format!("green_sign_{}.png", std::process::id()));
        crate::pulp::plaque::write_starter(&path).unwrap();
        let mosaic = std::rc::Rc::new(crate::pulp::plaque::load(&path).unwrap());
        let mut g = Green::new(16.0 / 9.0, 5);
        g.set_prefs(&Prefs::default());
        run(&mut g, 0.05, 5.0);
        let sign = |n: u32| crate::pulp::plaque::Sign { mosaic: mosaic.clone(), size: 1.0, count: n, tilt: 0.05, fade: 1.0 };
        for n in 1..40 {
            g.set_sign(Some(sign(n)));
            let (_, at) = g.sign_spot.unwrap();
            assert!((at.x - g.cam.x).abs() < g.cam.half_width_at(at.y, g.aspect), "planting {n} in view");
            assert!(g.grove.pines.iter().all(|p| Vec2::new(p.x, p.z).sub(at).len() > 0.85), "not in a pine");
        }
        // it stands where it was planted while the view pans on (as a tree does), and the next planting moves it
        g.set_sign(Some(sign(100)));
        let (_, at) = g.sign_spot.unwrap();
        let cam0 = g.cam.x;
        for k in 0..600 { g.update(5.0 + k as f32 * 0.05, 0.05); g.set_sign(Some(sign(100))); }
        assert!((g.cam.x - cam0).abs() > 0.1, "the view panned");
        assert_eq!(g.sign_spot.unwrap().1.x, at.x, "the sign didn't");
        g.set_sign(Some(sign(101)));
        assert_ne!(g.sign_spot.unwrap().1, at, "a new planting, a new spot");
        // and it's drawn (in depth, with all else)
        let mut geo = VertexBuffers::new();
        let before = { let mut b = VertexBuffers::new(); g.sign = None; g.draw(40.0, 16.0 / 9.0, &mut b); b.vertices.len() };
        g.set_sign(Some(sign(101)));
        g.draw(40.0, 16.0 / 9.0, &mut geo);
        assert!(geo.vertices.len() > before + 400, "the sign's board and picture");
    }

    #[test]
    fn the_snow_elf_turns_up_every_few_minutes_however_crowded_the_green() {
        // user, session 3: "I haven't seen Flaky yet": a crowded green kept skipping it for a whole wait at a time
        for crowd in [3usize, 12] {
            let mut g = Green::new(16.0 / 9.0, 4);
            g.set_prefs(&Prefs { crowd, ..Default::default() });
            for k in 0..(30 * 60 * 10) { g.update(k as f32 * 0.1, 0.1); }
            assert!(g.tally.snowfolk >= 4, "crowd {crowd}: {} in 30 minutes", g.tally.snowfolk);
        }
        // and never in an animal yard
        let mut g = Green::new(16.0 / 9.0, 4);
        g.set_yard(Yard::Reindeer);
        for k in 0..(15 * 60 * 10) { g.update(k as f32 * 0.1, 0.1); }
        assert_eq!(g.tally.snowfolk, 0);
    }

    #[test]
    fn snow_folk_march_across_the_aurora_sky_elves_and_animals_alike() {
        // user, session 3: "the snow elf (and other snow animal puppets) should appear marching the sky view from time to time as well"
        let a = 16.0 / 9.0;
        let mut g = Green::new(a, 6);
        g.set_yard(Yard::Aurora);
        let mut kinds = std::collections::HashMap::new();
        let mut seen = false;
        for k in 0..(60 * 60 * 10) {
            g.update(k as f32 * 0.1, 0.1);
            if let Some(w) = &g.snowfolk.now {
                if !seen { *kinds.entry(w.kind()).or_insert(0) += 1; seen = true; }
                assert!(g.snowfolk_in_sky() && g.snowfolk_z().is_none(), "in the sky, not in depth");
                let pts = g.snowfolk_screen();
                if g.now - w.born > 3.0 && g.now - w.born < 9.0 {
                    let (lo, hi) = pts.iter().fold((f32::MAX, f32::MIN), |m, p| (m.0.min(p.y), m.1.max(p.y)));
                    assert!(pts.len() > 200, "{} {} flakes placed", w.kind(), pts.len());
                    assert!(hi - lo > 0.2 && hi - lo < 0.75, "{} {:.2} tall", w.kind(), hi - lo);
                    let on = pts.iter().filter(|p| p.x.abs() < a && p.y.abs() < 1.0).count();
                    assert!(on * 2 > pts.len(), "{} mostly on the screen ({on} of {})", w.kind(), pts.len());
                }
            } else { seen = false; }
        }
        assert!(g.tally.snowfolk >= 8, "{} in an hour", g.tally.snowfolk);
        assert!(kinds.len() >= 3, "elves and animals: {kinds:?}");
    }

    #[test]
    fn yards_for_screens_put_each_once_then_more_animals() {
        let mut k = 0.0f32;
        let ys = Yard::for_screens(Yard::Elves, 12, || { k = (k + 0.37) % 1.0; k });
        assert_eq!(ys[0], Yard::Elves);
        let first5: std::collections::HashSet<_> = ys[..5].iter().collect();
        assert_eq!(first5.len(), 5, "the five yards once each: {ys:?}");
        assert!(ys[5..].iter().all(|y| !matches!(y, Yard::Elves | Yard::Aurora)), "past five, animal yards (one sky, one green): {ys:?}");
        // each screen its own yard while yards last, the main screen keeping its own; with the Great Bear on, the sky is
        // the main screen's, so it always shows (off: any yard may come up on the others)
        for first in [Yard::Elves, Yard::Penguins, Yard::Reindeer, Yard::Bears, Yard::Aurora] {
            for n in 1..8 {
                for r in 0..20 {
                    let mut k = r as f32 * 0.049;
                    let ys = Yard::for_screens(first, n, || { k = (k + 0.37) % 1.0; k });
                    assert_eq!((ys.len(), ys[0]), (n, first));
                    let distinct: std::collections::HashSet<_> = ys.iter().collect();
                    assert_eq!(distinct.len(), n.min(5), "{ys:?}");
                    assert!(ys.iter().filter(|y| **y == Yard::Aurora).count() <= 1, "one sky: {ys:?}");
                }
            }
        }
        assert_eq!(Yard::for_screens(Yard::Penguins, 2, || 0.0), vec![Yard::Penguins, Yard::Elves], "a penguin main screen: the elves next");
        assert_eq!(Yard::for_screens(Yard::Elves, 1, || 0.0), vec![Yard::Elves], "one screen: just its own yard");
        // the Great Bear: the sky first, and still every yard on the others (its gentleness is in the scenes: friends)
        let mut k = 0.0f32;
        let ys = Yard::for_screens(Yard::Aurora, 5, || { k = (k + 0.37) % 1.0; k });
        assert_eq!(ys[0], Yard::Aurora);
        assert_eq!(ys.iter().collect::<std::collections::HashSet<_>>().len(), 5, "every yard: {ys:?}");
    }

    #[test]
    fn a_shared_sky_is_stepped_once_and_seen_from_each_side() {
        let mut lead = Green::new(16.0 / 9.0, 5);
        let mut side = Green::new(16.0 / 9.0, 6);
        side.set_yard(Yard::Penguins);
        side.share_sky(lead.sky().unwrap(), 60.0);
        for k in 0..600 { let t = k as f32 / 20.0; lead.update(t, 0.05); side.update(t, 0.05); }
        assert!((lead.sky.borrow().clock() - 30.0).abs() < 0.01, "stepped by the lead alone, not twice ({})", lead.sky.borrow().clock());
        let (mut a, mut b) = (VertexBuffers::new(), VertexBuffers::new());
        lead.draw(30.0, 16.0 / 9.0, &mut a);
        side.draw(30.0, 16.0 / 9.0, &mut b);
        assert!(!a.vertices.is_empty() && !b.vertices.is_empty());
        assert_eq!(lead.sky.borrow().face, 60.0, "each screen sets its facing as it draws: the side drew last");
    }

    #[test]
    fn looking_up_shows_about_a_third_more_sky_at_full_tilt() {
        // the sky's share of the screen (above the measured skyline), level and fully looking up, along the pan
        let ground = Ground::stage(7, BANKS.to_vec());
        let a = 16.0 / 9.0;
        let share = |tilt: f32, x: f32| {
            let cam = Camera::new(ZOOM_HOME * (1.0 - LOOK_UP_BACK * tilt), horizon(0.0) - LOOK_UP_DIP * tilt).at_x(x);
            (1.0 - ground.skyline(&cam, a).unwrap()) / 2.0
        };
        let (mut level, mut up) = (0.0, 0.0);
        for k in 0..12 { let x = k as f32 * 3.0 - 18.0; level += share(0.0, x); up += share(1.0, x); }
        let more = up / level - 1.0;
        eprintln!("sky: {:.1}% of the screen level, {:.1}% looking up: {:.0}% more", 100.0 * level / 12.0, 100.0 * up / 12.0, 100.0 * more);
        // (user: "35 is likely fine", and on making it subtler: "35 for spectacular is ok": the subtlety is in the
        // grading and the pace, LOOK_UP_FROM and LOOK_UP_RATE)
        assert!((0.25..=0.45).contains(&more), "about a third more sky at full tilt ({more})");
    }

    use super::*;

    fn run(g: &mut Green, from: f32, secs: f32) -> f32 {
        let dt = 1.0 / 30.0;
        let mut t = from;
        while t < from + secs {
            t += dt;
            g.update(t, dt);
            for e in &g.elves {
                assert!(e.p.at.x.is_finite() && e.p.at.y.is_finite() && e.p.yaw.is_finite(), "elf {} lost its footing", e.id);
                assert!(e.p.at.y > Z_NEAR - 0.6 && e.p.at.y < Z_FAR + 0.6, "elf {} wandered off the stage's depth: {} ({:?})", e.id, e.p.at.y, e.plan);
            }
        }
        t
    }

    #[test]
    fn the_scene_tags_what_may_shine_and_spares_the_sky() {
        // (session 3, the looks) the sky, aurora, clouds and far flakes come first and are left
        // untagged; the land, the pines and the actors carry tilts; strings and shadows never shine
        let mut g = Green::new(16.0 / 9.0, 11);
        g.set_prefs(&Prefs { crowd: 6, strings: true, ..Default::default() });
        let t = run(&mut g, 0.0, 20.0);
        let mut sky = VertexBuffers::new();
        g.snow.draw_sky(t, &mut sky);
        g.sky.borrow().draw(&mut sky, horizon(t), 16.0 / 9.0);
        let mut geo = VertexBuffers::new();
        g.draw(t, 16.0 / 9.0, &mut geo);
        let faces: Vec<u32> = geo.vertices.iter().map(|v| v.pattern >> 24).collect();
        assert!(faces[..sky.vertices.len()].iter().all(|f| *f == crate::draw::face::NONE), "the sky and the aurora keep their own look");
        assert!(faces.iter().filter(|f| **f >= 2).count() > geo.vertices.len() / 3, "most of the scene may shine");
        assert!(faces.contains(&crate::draw::face::NEVER), "strings and shadows never");
        let tilts: std::collections::HashSet<u32> = faces.iter().copied().filter(|f| *f >= 2).collect();
        assert!(tilts.len() > 10, "cards and things at their own tilts ({} kinds)", tilts.len());
    }

    #[test]
    fn a_crowd_gathers_chats_and_keeps_its_number() {
        for crowd in [3usize, 12] {
            let mut g = Green::new(16.0 / 9.0, 11);
            g.set_prefs(&Prefs { crowd, ..Default::default() });
            let t = run(&mut g, 0.0, 1.0);
            assert_eq!(g.elves.len(), crowd, "the first crowd is on stage at once");
            run(&mut g, t, 900.0);
            let staying = g.elves.iter().filter(|e| !matches!(e.plan, Plan::Leave { .. })).count() + g.arrivals.len();
            assert_eq!(staying, crowd, "the head count holds through comings and goings");
            assert!(g.chats >= 3, "{crowd} elves had {} chats in fifteen minutes", g.chats);
            assert!(g.next_id > crowd as u64 + 1, "lives end and newcomers arrive");
            let mut geo = VertexBuffers::new();
            g.draw(900.0, 16.0 / 9.0, &mut geo);
            assert!(!geo.indices.is_empty() && geo.vertices.iter().all(|v| v.pos.iter().all(|c| c.is_finite())));
        }
    }

    #[test]
    fn the_cast_play_the_green_only_and_the_animal_yards_open_empty_of_elves() {
        // user, session 3: regulars were turning up on the deer, bear and penguin screens, restocked at once
        let pip = ElfDesign::roll(4242, 1.0);
        for yard in [Yard::Reindeer, Yard::Penguins, Yard::Bears, Yard::Aurora] {
            let mut g = Green::new(16.0 / 9.0, 3);
            g.set_prefs(&Prefs { crowd: 3, ..Default::default() });
            g.set_cast(std::slice::from_ref(&pip));
            g.set_yard(yard);
            g.update(0.05, 0.05);
            assert!(g.elves.iter().all(|e| !e.cast) && g.elves.len() <= 1, "{yard:?}: opens without the cast");
            run(&mut g, 0.05, 600.0);
            assert!(g.elves.iter().all(|e| !e.cast), "{yard:?}: no regular sent for");
            if yard != Yard::Bears { assert!(g.elves.is_empty(), "{yard:?}: no elves at all"); }
        }
    }

    #[test]
    fn the_cast_comes_first_and_leaves_when_benched() {
        let mut g = Green::new(16.0 / 9.0, 3);
        g.set_prefs(&Prefs { crowd: 3, ..Default::default() });
        let pip = ElfDesign::roll(4242, 1.0);
        g.set_cast(std::slice::from_ref(&pip));
        let t = run(&mut g, 0.0, 2.0);
        assert!(g.elves.iter().any(|e| e.cast && e.design.seed == 4242), "Pip is on stage");
        assert_eq!(g.elves.len(), 3, "Pip counts toward the crowd");
        g.set_cast(&[]);
        let t = run(&mut g, t, 1.0);
        assert!(g.elves.iter().filter(|e| e.cast).all(|e| e.leaving()), "benched: Pip heads off");
        assert!(g.elves.iter().filter(|e| e.cast).all(|e| e.plan == Plan::TurnOut && e.p.thin < 1.0), "on screen, a benched regular turns out where it stands");
        run(&mut g, t, 60.0);
        assert!(g.elves.iter().all(|e| !e.cast), "and is gone");
        assert_eq!(g.elves.iter().filter(|e| !matches!(e.plan, Plan::Leave { .. })).count() + g.arrivals.len(), 3);
    }

    #[test]
    fn chatters_show_us_their_faces_and_some_huddle_up_front() {
        let mut g = Green::new(16.0 / 9.0, 33);
        g.set_prefs(&Prefs { crowd: 10, pan: 0.0, ..Default::default() });
        let (dt, mut t) = (1.0 / 30.0, 0.0);
        let (mut facing_us, mut away, mut front_chats) = (0u32, 0u32, 0u32);
        let mut seen_turn_in = false;
        while t < 1800.0 {
            t += dt;
            g.update(t, dt);
            for e in &g.elves {
                if let (Plan::Chat { .. }, Some(want)) = (e.plan, e.chat_yaw) {
                    if wrap(want - e.p.yaw).abs() > 0.05 { continue; } // still turning to its stance
                    if e.p.yaw.cos() > 0.0 { facing_us += 1 } else { away += 1 }
                    if e.p.at.y < Z_NEAR + 0.5 { front_chats += 1; }
                }
                if e.p.thin > 0.0 && e.p.thin < 1.0 && e.plan != Plan::TurnOut { seen_turn_in = true; }
            }
        }
        let share = away as f32 / (away + facing_us) as f32;
        assert!((0.03..0.2).contains(&share), "turned away in {:.0}% of chatting moments (want about 10%)", share * 100.0);
        println!("away {:.1}% of chatting moments, {front_chats} frames of huddles up front", share * 100.0);
        assert!(front_chats > 0, "someone had a private word up front");
        assert!(seen_turn_in, "someone turned in from paper-thin");
    }

    #[test]
    fn turning_the_crowd_knob_sends_strangers_off_and_sends_for_more() {
        let mut g = Green::new(16.0 / 9.0, 5);
        g.set_prefs(&Prefs { crowd: 10, ..Default::default() });
        let t = run(&mut g, 0.0, 30.0);
        g.set_prefs(&Prefs { crowd: 4, ..Default::default() });
        let t = run(&mut g, t, 90.0);
        assert_eq!(g.elves.iter().filter(|e| !matches!(e.plan, Plan::Leave { .. })).count() + g.arrivals.len(), 4);
        g.set_prefs(&Prefs { crowd: 8, ..Default::default() });
        run(&mut g, t, 60.0);
        assert_eq!(g.elves.len(), 8, "newcomers walked in");
    }

    #[test]
    fn the_squad_decorates_most_reachable_slots_badly_and_never_the_shunned() {
        let mut g = Green::new(16.0 / 9.0, 21);
        g.set_prefs(&Prefs { crowd: 8, pan: 0.0, ..Default::default() });
        g.bears.next_entry = 1e9; // decorating skill, not bear damage (a bear's back scratch shakes baubles loose)
        run(&mut g, 0.0, 900.0);
        let hung: usize = g.grove.pines.iter().map(|p| p.deco.iter().flatten().count()).sum();
        // fumbles: on the snow now (in the world's loose things), or already pocketed by a passer-by
        let fallen: usize = g.loose.iter().filter(|l| l.kind().is_none()).count() + g.tally.pickups as usize;
        for p in g.grove.pines.iter().filter(|p| p.z >= Z_NEAR && p.z <= Z_FAR + 0.5) {
            let reachable = (0..p.deco.len()).filter(|&k| p.slot_world(k)[1] - p.base <= REACH * 1.0 + HOP).count();
            println!("pine x {:6.2} z {:4.1} h {:.2} shunned {} up {} | hung {} / reachable-by-average {} | {:.1} from cam", p.x, p.z, p.h, p.shunned, p.welcoming(), p.deco.iter().flatten().count(), reachable, (p.x - g.cam.x).abs());
        }
        assert!(hung >= 25, "{hung} baubles hung in fifteen minutes by eight elves ({} chats)", g.chats);
        assert!(fallen >= 1 && fallen < hung, "some fumbles: {fallen} vs {hung}");
        assert!(g.grove.pines.iter().filter(|p| p.shunned).all(|p| p.deco.iter().all(|d| d.is_none()) && p.fallen.is_empty()), "the shunned stay bare");
        assert!(g.stars >= 1, "a climber topped a pine with a star in fifteen minutes ({} baubles)", g.baubles);
        for p in &g.grove.pines {
            if p.star.is_some() { assert!(p.baubles() >= 1 || g.stars > 0); }
            for b in p.deco.iter().flatten() { assert!(b.at.y < 1.2, "a bauble hangs above the top: {:.2}", b.at.y); }
        }
        assert!(g.elves.iter().all(|e| e.hoist.is_finite() && e.hoist < 4.0), "nobody is lifted out of sight");
        let busy = g.grove.pines.iter().filter(|p| p.deco.iter().any(|d| d.is_some())).count();
        println!("{hung} baubles on {busy} pines, {} stars, {fallen} in the snow, {} chats", g.stars, g.chats);
    }

    #[test]
    fn experts_never_fumble_and_balance_their_trees() {
        let mut g = Green::new(16.0 / 9.0, 21);
        g.set_prefs(&Prefs { crowd: 8, pan: 0.0, skill: 1.0, ..Default::default() });
        run(&mut g, 0.0, 900.0);
        let hung: usize = g.grove.pines.iter().map(|p| p.deco.iter().flatten().count()).sum();
        assert!(hung >= 25 && g.grove.pines.iter().all(|p| p.fallen.is_empty()), "{hung} hung, none fumbled");
        for p in g.grove.pines.iter().filter(|p| p.deco.iter().any(|d| d.is_some())) {
            let (l, r) = (p.deco[p.side_slots(0)].iter().flatten().count() as i32, p.deco[p.side_slots(1)].iter().flatten().count() as i32);
            assert!((l - r).abs() <= 2, "balanced: {l} left, {r} right");
            let colours: Vec<[f32; 3]> = p.deco.iter().flatten().map(|b| b.color).collect();
            assert!(colours.iter().all(|c| *c == colours[0]), "expert trees are colour-coordinated: {colours:?} (tree x {:.2} z {:.2}, {} slots)", p.x, p.z, p.deco.len());
        }
    }

    #[test]
    fn gear_goes_astray_gets_kicked_fetched_and_garlanded_and_someone_gets_cold() {
        let mut g = Green::new(16.0 / 9.0, 41);
        g.set_prefs(&Prefs { crowd: 8, ..Default::default() });
        let (dt, mut t) = (1.0 / 30.0, 0.0);
        let mut cold_moments = 0u32;
        let mut barrel_moments = 0u32;
        while t < 2400.0 {
            t += dt;
            g.update(t, dt);
            cold_moments += g.elves.iter().filter(|e| e.p.chill > 0.3).count() as u32;
            if g.barrels.all.iter().any(|b| (b.x - g.cam.x).abs() < g.cam.half_width_at(b.z, g.aspect)) { barrel_moments += 1; }
            for l in &g.loose { assert!(l.at.iter().all(|v| v.is_finite()), "loose thing lost to NaN"); }
        }
        let k = g.tally;
        println!("40 min: {k:?}; cold {:.1}% of elf time; a barrel on screen {:.0}% of the time; {} loose now",
            100.0 * cold_moments as f32 / (8.0 * 2400.0 * 30.0), 100.0 * barrel_moments as f32 / (2400.0 * 30.0), g.loose.len());
        assert!(k.kicks >= 3, "things on the snow get kicked: {k:?}");
        assert!(k.mittens_slipped >= 1 && k.scarves_taken >= 2, "gear goes astray: {k:?}");
        assert!(k.garlands >= 1, "a scarf ended up as garland: {k:?}");
        assert!(cold_moments > 0, "someone was cold");
        assert!(k.gifts + k.coal >= 1, "a pocketed bauble became a gift: {k:?}");
        let mut geo = VertexBuffers::new();
        g.draw(t, 16.0 / 9.0, &mut geo);
        assert!(geo.vertices.iter().all(|v| v.pos.iter().all(|c| c.is_finite())));
    }

    #[test]
    fn behind_a_pine_an_elf_is_wholly_hidden() {
        // every hiding spot the grove offers, with real elves (short to tall) drawn standing there
        let a = 16.0 / 9.0;
        let mut g = Green::new(a, 17);
        g.set_prefs(&Prefs::default());
        g.update(0.1, 0.1);
        let mut checked = 0;
        for p in &g.grove.pines {
            for height in [0.75f32, 1.0, 1.3] {
                let Some(spot) = p.hiding_spot(&g.cam, &g.ground, REACH * height) else { continue };
                let mut d = ElfDesign::roll(9, 1.0);
                d.genome.set_index(crate::genome::EG::Height as usize, height);
                let mut e = d.puppet(spot);
                e.lift = g.ground.height(spot.x, spot.y);
                for _ in 0..120 { e.step(1.0 / 60.0, 0.3); }
                let mut geo = VertexBuffers::new();
                e.draw(&mut geo, &g.cam, a);
                let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
                for v in &geo.vertices { for k in 0..2 { lo[k] = lo[k].min(v.pos[k]); hi[k] = hi[k].max(v.pos[k]); } }
                // the pine's outline, drawn alone, at the elf's lowest and highest screen rows: it must span the elf
                let mut tree = VertexBuffers::new();
                p.draw(&mut tree, &g.cam, a, 0.0, 0.0, false, false, crate::livery::PaintShop::stock_ref());
                let span_at = |y: f32| -> (f32, f32) {
                    let mut xs: Vec<f32> = Vec::new();
                    for t in tree.indices.chunks(3) {
                        let v: Vec<[f32; 2]> = t.iter().map(|&i| tree.vertices[i as usize].pos).collect();
                        for (a, b) in [(v[0], v[1]), (v[1], v[2]), (v[2], v[0])] {
                            if (a[1] - y) * (b[1] - y) <= 0.0 && (a[1] - b[1]).abs() > 1e-9 { xs.push(a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1])); }
                        }
                    }
                    xs.iter().fold((f32::MAX, f32::MIN), |m, x| (m.0.min(*x), m.1.max(*x)))
                };
                for y in [lo[1], hi[1], 0.5 * (lo[1] + hi[1])] {
                    let (l, r) = span_at(y);
                    assert!(l <= lo[0] && r >= hi[0], "an elf {height} tall shows past the pine at row {y:.3}: elf {:.3}..{:.3}, pine {l:.3}..{r:.3}", lo[0], hi[0]);
                }
                checked += 1;
            }
        }
        assert!(checked >= 3, "the grove offers hiding spots ({checked} checked)");
    }

    #[test]
    fn elves_come_and_go_from_behind_trees_more_than_by_magic() {
        let mut g = Green::new(16.0 / 9.0, 23);
        g.set_prefs(&Prefs { crowd: 8, ..Default::default() });
        run(&mut g, 0.0, 3600.0);
        let k = g.tally;
        println!("came: from a tree {}, turned in {}, walked on {} | went: behind a tree {}, turned out {}, walked off (seen) {}, unseen {}",
            k.came[0], k.came[1], k.came[2], k.went[0], k.went[1], k.went[2], k.went[3]);
        assert!(k.came[0] >= 1 && k.went[0] >= 1, "trees are used both ways: {k:?}");
        assert!(k.came[1] + k.went[1] < k.came[0] + k.came[2] + k.went[0] + k.went[2] + k.went[3], "magic is the exception");
    }

    #[test]
    fn a_cold_elf_warms_itself_at_a_burn_barrel() {
        // a scene with a barrel on screen from the start, the camera held still
        let a = 16.0 / 9.0;
        let mut seed = 1;
        let mut g = loop {
            let mut g = Green::new(a, seed);
            g.set_prefs(&Prefs { crowd: 4, pan: 0.0, ..Default::default() });
            g.update(0.1, 0.1);
            if g.barrels.all.iter().any(|b| (b.x - g.cam.x).abs() < 0.6 * g.cam.half_width_at(b.z, a)) { break g; }
            seed += 1;
        };
        // one elf loses everything (a deer, say)
        let id = g.elves[0].id;
        let _ = g.elves[0].p.worn.strip();
        if let Some((w, _)) = g.elves[0].p.owns.as_mut() { w.scarf.get_or_insert((crate::fabric::Cloth::plain(crate::fabric::RED), 0.3)); w.mittens.get_or_insert(crate::fabric::Cloth::plain(crate::fabric::RED)); }
        let (dt, mut t) = (1.0 / 30.0, 0.1);
        let (mut went, mut warmest) = (false, 0.0f32);
        let mut coldest = 0.0f32;
        while t < 240.0 {
            t += dt;
            g.update(t, dt);
            let Some(e) = g.elves.iter().find(|e| e.id == id) else { break };
            coldest = coldest.max(e.p.chill);
            if matches!(e.plan, Plan::Warm { since: Some(_), .. }) { went = true; warmest = warmest.max(e.p.warmth); }
        }
        assert!(coldest > COLD_ENOUGH, "it got cold ({coldest:.2})");
        assert!(went, "and went to the fire");
        assert!(warmest > 0.8, "where the heat reached it ({warmest:.2})");
    }

    #[test]
    fn two_coal_carriers_stoke_a_low_barrel_and_go() {
        // (user, session 3) two elves with coal for a barrel low on the screen
        // stuck almost atop each other and never threw it: the stoke spot sat
        // nearer than an elf may walk, so it arrived where it was let go but
        // never "there". Both from the same side, the same spot: both throw
        // (or give up) and move on.
        let a = 16.0 / 9.0;
        let mut seed = 1;
        let mut g = loop {
            let mut g = Green::new(a, seed);
            g.set_prefs(&Prefs { crowd: 4, pan: 0.0, ..Default::default() });
            g.update(0.1, 0.1);
            if g.barrels.all.iter().any(|b| (b.x - g.cam.x).abs() < 0.5 * g.cam.half_width_at(b.z, a)) { break g; }
            seed += 1;
        };
        g.next_gang = 1e9; g.deer.all.clear(); g.bears.all.clear(); g.gifts.next = 1e9;
        let k = g.barrels.all.iter().position(|b| (b.x - g.cam.x).abs() < 0.5 * g.cam.half_width_at(b.z, a)).unwrap();
        g.barrels.all[k].z = 0.88; // as low as they come
        let (bid, bx, bz) = (g.barrels.all[k].id, g.barrels.all[k].x, g.barrels.all[k].z);
        let spot = Vec2::new(bx - 0.38, bz + 0.15);
        let ids = [g.elves[0].id, g.elves[1].id];
        for (n, e) in g.elves.iter_mut().take(2).enumerate() {
            e.p.at = Vec2::new(bx - 1.5 - 0.3 * n as f32, 2.5);
            e.carry = Some(Carry::Coal);
            e.plan = Plan::Stoke { barrel: bid, at: spot, since: None };
        }
        let before = g.tally.stoked;
        let (dt, mut t) = (1.0 / 30.0, 0.1);
        while t < 30.0 { t += dt; g.update(t, dt); }
        for id in ids {
            if let Some(e) = g.elves.iter().find(|e| e.id == id) {
                assert!(!matches!(e.plan, Plan::Stoke { .. }), "still stoking after 30 s: {:?} at {:?}", e.plan, e.p.at);
            }
        }
        assert!(g.tally.stoked > before, "at least one got its coal on the fire ({} stoked)", g.tally.stoked - before);
    }

    #[test]
    fn a_stray_out_of_view_is_called_back() {
        // an elf left idling just off the screen (at a fire the pan carried
        // off, say), too near to be lost to the pan: it comes back within
        // STRAY and a little, and is counted
        let mut g = Green::new(16.0 / 9.0, 5);
        g.set_prefs(&Prefs { crowd: 3, pan: 0.0, ..Default::default() });
        let (dt, mut t) = (1.0 / 30.0, 0.1);
        while t < 10.0 { t += dt; g.update(t, dt); }
        let id = g.elves[0].id;
        // in the wings: past the screen's edge, short of where follow_pan takes over (LOST half-widths)
        let half = g.cam.half_width_at(3.0, g.aspect).min(EDGE_MAX);
        g.elves[0].p.at = Vec2::new(g.cam.x + 1.3 * half, 3.0);
        g.elves[0].plan = Plan::Idle { until: 1e6 };
        let t0 = t;
        // a plan that never ends (as the coal carriers' was), held so until something sends it walking
        while t < t0 + STRAY + 2.0 { t += dt; g.update(t, dt); if let Some(e) = g.elves.iter_mut().find(|e| e.id == id) { if !matches!(e.plan, Plan::Wander { .. }) { e.plan = Plan::Idle { until: 1e6 }; } } }
        let e = g.elves.iter().find(|e| e.id == id).expect("still in the cast");
        assert!(g.tally.recalled >= 1, "called back");
        assert!(matches!(e.plan, Plan::Wander { to } if (to.x - g.cam.x).abs() < g.cam.half_width_at(to.y, g.aspect)), "heading for the stage: {:?}", e.plan);
    }

    // roadmap: the decorators' aim, measured as the eye judges it (session 3:
    // "lands far enough from target often enough to look a little sloppy").
    // At the frame the bauble leaves the hand for the tree, the held bauble's
    // screen spot against the slot's, in heights of that elf on screen. Over
    // a few seeds of twenty minutes; the median and the worst tenth.
    fn reach_misses(seeds: &[u64], minutes: f32) -> Vec<f32> {
        let mut misses = Vec::new();
        for &seed in seeds {
            let mut g = Green::new(16.0 / 9.0, seed);
            g.set_prefs(&Prefs { crowd: 8, ..Default::default() });
            let dt = 1.0 / 30.0;
            let mut t = 0.0f32;
            let mut seen = std::collections::HashSet::new();
            while t < minutes * 60.0 {
                t += dt;
                g.update(t, dt);
                for e in &g.elves {
                    let Plan::Decorate { tree, slot, since: Some(t0), placed: false, climb, .. } = e.plan else { continue };
                    let tt = g.now - t0 - climb / RISE;
                    if !(tt > 1.0 - dt && tt <= 1.0) { continue; }
                    let Some((_, left)) = e.p.held else { continue };
                    if !seen.insert((e.id, t0.to_bits())) { continue; }
                    let Some(p) = g.grove.pines.iter().find(|p| p.id == tree) else { continue };
                    let (Some(hand), Some(spot)) = (e.p.screen_of(&g.cam, e.p.hand_world(left, crate::pine::BAUBLE_R)), p.slot_screen(&g.cam, slot as usize)) else { continue };
                    let (Some(foot), Some(eyes)) = (e.p.screen_of(&g.cam, [e.p.at.x, e.p.lift, e.p.at.y]), e.p.screen_of(&g.cam, e.p.eyes())) else { continue };
                    let tall = 1.25 * eyes.sub(foot).len();
                    if tall > 1e-4 {
                        misses.push(hand.sub(spot).len() / tall);
                        if std::env::var("REACH_WHY").is_ok() {
                            if let Some((sh, _)) = e.p.arm_screen(&g.cam, left, 0.0, crate::pine::BAUBLE_R) {
                                let (arm, gap) = (hand.sub(sh).len() / tall, spot.sub(sh).len() / tall);
                                let off = (spot.sub(sh).y).atan2(spot.sub(sh).x) - (hand.sub(sh).y).atan2(hand.sub(sh).x);
                                eprintln!("WHY arm {arm:.2} gap {gap:.2} angle {:.2} miss {:.2} climb {climb:.2} dx {:.2} dy {:.2} slot {slot}", wrap(off), hand.sub(spot).len() / tall, (spot.x - sh.x).abs() / tall, (spot.y - sh.y) / tall);
                            }
                        }
                    }
                }
            }
        }
        misses.sort_by(|a, b| a.total_cmp(b));
        misses
    }

    #[test]
    #[ignore]
    fn mirror_reach() {
        // a still at the moment the bauble leaves the hand (the Nth such moment: REACH_N), marked: hand, slot, foot, eyes
        let a = 16.0 / 9.0;
        let want: usize = std::env::var("REACH_N").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
        let mut g = Green::new(a, 3);
        g.set_prefs(&Prefs { crowd: 8, ..Default::default() });
        let dt = 1.0 / 30.0;
        let mut t = 0.0f32;
        let mut n = 0;
        while t < 1200.0 {
            t += dt;
            g.update(t, dt);
            let hit = g.elves.iter().find_map(|e| {
                let Plan::Decorate { tree, slot, since: Some(t0), placed: false, climb, .. } = e.plan else { return None };
                let tt = g.now - t0 - climb / RISE;
                if !(tt > 1.0 - dt && tt <= 1.0) { return None; }
                let (_, left) = e.p.held?;
                let p = g.grove.pines.iter().find(|p| p.id == tree)?;
                Some([e.p.screen_of(&g.cam, e.p.hand_world(left, crate::pine::BAUBLE_R))?, p.slot_screen(&g.cam, slot as usize)?,
                      e.p.screen_of(&g.cam, [e.p.at.x, e.p.lift, e.p.at.y])?, e.p.screen_of(&g.cam, e.p.eyes())?, e.p.screen_of(&g.cam, e.p.shoulder_world(left))?])
            });
            let Some(pts) = hit else { continue };
            if n < want { n += 1; continue; }
            let mut geo = VertexBuffers::new();
            g.draw(t, a, &mut geo);
            crate::mirror::save_png("/home/claude/out/reach.png", &crate::mirror::raster(&geo, 1280, 720, 2, crate::gpu::CLEAR_RGB), 1280, 720).unwrap();
            let px = |v: Vec2| ((v.x / a + 1.0) * 0.5 * 1280.0, (1.0 - v.y) * 0.5 * 720.0);
            eprintln!("REACHPX hand {:?} slot {:?} foot {:?} eyes {:?} shoulder {:?}", px(pts[0]), px(pts[1]), px(pts[2]), px(pts[3]), px(pts[4]));
            break;
        }
    }

    #[test]
    fn decorators_reach_their_slots() {
        // (session 3, before: median 0.59 elf heights off, 90% 1.08; after: 0.02, 0.06; a bauble is about 0.045 across)
        // REACH_LONG=1: three seeds of twenty minutes; REACH_WHY=1 tells each miss's arm, gap and angle
        let long = std::env::var("REACH_LONG").is_ok();
        let m = if long { reach_misses(&[3, 11, 29], 20.0) } else { reach_misses(&[3], 8.0) };
        let q = |f: f32| m[((m.len() as f32 - 1.0) * f) as usize];
        eprintln!("REACH {} placings: miss in elf heights: median {:.3}, 75% {:.3}, 90% {:.3}, worst {:.3}", m.len(), q(0.5), q(0.75), q(0.9), q(1.0));
        assert!(m.len() > 50, "decorating happens ({} placings)", m.len());
        assert!(q(0.5) < 0.04, "the bauble meets its slot, mostly (median miss {:.3} elf heights)", q(0.5));
        assert!(q(0.9) < 0.15, "and nearly always (90% within {:.3})", q(0.9));
    }

    #[test]
    fn the_odd_snowball_flies_some_hit_and_fights_peter_out() {
        let mut g = Green::new(16.0 / 9.0, 61);
        g.set_prefs(&Prefs { crowd: 8, ..Default::default() });
        let (dt, mut t) = (1.0 / 30.0, 0.0);
        let mut most_in_air = 0;
        while t < 2400.0 {
            t += dt;
            g.update(t, dt);
            most_in_air = most_in_air.max(g.snowballs.flying.len());
            for b in &g.snowballs.flying { assert!(b.at.iter().all(|v| v.is_finite())); }
        }
        let k = g.tally;
        println!("40 min: {} throws ({:.1} a minute), {} hits, {} volleys back, {} baubles knocked loose; at most {most_in_air} in the air at once",
            k.throws, k.throws as f32 / 40.0, k.hits, k.volleys, k.knocked);
        assert!(k.throws >= 8 && (k.throws as f32) < 40.0 * 2.0, "the odd snowball, not a war: {k:?}");
        assert!(k.hits >= 2 && k.hits < k.throws + k.volleys, "some hit, some miss (throws back count too): {k:?}");
        assert!(most_in_air <= 4, "never a blizzard of them");
    }

    #[test]
    fn a_burn_barrel_is_on_screen_about_two_thirds_of_the_time() {
        // (user: "half is probably fine"; since session 3 the pan wanders either way and
        // turns at no set time, so one half hour varies: the average is what's held)
        let mut shares = Vec::new();
        for seed in [3u64, 41, 77, 1234] {
            let mut g = Green::new(16.0 / 9.0, seed);
            g.set_prefs(&Prefs { crowd: 3, ..Default::default() });
            let (dt, mut t) = (1.0 / 10.0, 0.0);
            let (mut on, mut all) = (0u32, 0u32);
            while t < 1800.0 {
                t += dt;
                g.update(t, dt);
                all += 1;
                if g.barrels.all.iter().any(|b| (b.x - g.cam.x).abs() < g.cam.half_width_at(b.z, g.aspect) - super::super::barrel::R) { on += 1; }
            }
            let share = on as f32 / all as f32;
            println!("seed {seed}: a barrel on screen {:.0}% of half an hour", share * 100.0);
            assert!((0.3..0.95).contains(&share), "seed {seed}: {:.0}%", share * 100.0);
            shares.push(share);
        }
        let mean = shares.iter().sum::<f32>() / shares.len() as f32;
        assert!((0.5..0.85).contains(&mean), "on average {:.0}%", mean * 100.0);
    }

    #[test]
    fn two_scarves_one_neck_the_other_goes_on_the_wind() {
        let mut g = Green::new(16.0 / 9.0, 5);
        g.set_prefs(&Prefs { crowd: 3, pan: 0.0, ..Default::default() });
        g.update(0.1, 0.1);
        // an elf born with a scarf, wearing a gifted one instead
        let i = 0;
        let owner = g.elves[i].p.owns.as_ref().unwrap().1;
        if let Some((w, _)) = g.elves[i].p.owns.as_mut() { w.scarf = Some((crate::fabric::Cloth::plain(crate::fabric::NAVY), 0.3)); }
        let _ = g.elves[i].p.worn.take(Place::Neck);
        let gift = crate::wear::Garment { kind: Kind::Scarf, cloth: crate::fabric::Cloth::stripes(crate::fabric::CREAM, crate::fabric::RED, crate::draw::pattern::ACROSS_V, 0.5, 0.07), length: 0.3, owner };
        g.elves[i].p.worn.put_on(gift).unwrap();
        assert!(g.wears_a_stranger(i), "a gifted scarf isn't the one it was born with");
        // its own comes back to it
        let own = crate::wear::Garment { kind: Kind::Scarf, cloth: crate::fabric::Cloth::plain(crate::fabric::NAVY), length: 0.3, owner };
        let before = g.loose.len();
        g.one_too_many(i, own);
        assert!(g.elves[i].p.worn.get(Place::Neck).is_some(), "one scarf on");
        assert_eq!(g.loose.len(), before + 1, "and one on the wind");
        let l = g.loose.last().unwrap();
        assert!(l.flying && l.unwanted && l.kind() == Some(Kind::Scarf), "let go on purpose: nobody climbs for it");
        // a third mitten: the spare just drops
        let m = |c| crate::wear::Garment { kind: Kind::Mitten, cloth: crate::fabric::Cloth::plain(c), length: 0.0, owner };
        let _ = g.elves[i].p.worn.put_on(m(crate::fabric::RED));
        let _ = g.elves[i].p.worn.put_on(m(crate::fabric::GREEN));
        g.one_too_many(i, m(crate::fabric::GOLD));
        assert_eq!(g.loose.last().unwrap().kind(), Some(Kind::Mitten));
    }

    #[test]
    fn penguins_come_in_gangs_shun_the_fire_and_steal() {
        // forty minutes of the green, watching every frame for penguin law
        let seed = std::env::var("PENGUIN_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(11);
        let mut g = Green::new(16.0 / 9.0, seed);
        g.set_prefs(&Prefs { crowd: 8, ..Default::default() });
        let dt = 1.0 / 30.0;
        let (mut t, mut most, mut gangs, mut by_fire, mut oldest) = (0.0, 0, 0, 0, 0.0f32);
        while t < 2400.0 {
            t += dt;
            let fire = g.fire_on_stage();
            g.update(t, dt);
            most = most.max(g.penguins.len());
            oldest = g.penguins.iter().map(|p| p.age).fold(oldest, f32::max);
            // the camera creeps mid-frame, so only blame a gang if the fire was centre stage both sides of it
            if g.tally.gangs > gangs { gangs = g.tally.gangs; if fire == Some(true) && g.fire_on_stage() == Some(true) { by_fire += 1; } }
            for p in &g.penguins { assert!(p.body.at.x.is_finite() && p.body.at.y.is_finite(), "penguin {} skied off the map", p.body.id); }
        }
        let y = &g.tally;
        eprintln!("gangs {} grabbed {} stolen {} chases {} rides {} won_back {}", y.gangs, y.grabbed, y.stolen, y.chases, y.rides, y.won_back);
        eprintln!("exits: home {} hid {} yoinked {}; oldest {:.0} s", y.home, y.hid, y.yoinked, oldest);
        assert!(most <= PENGUINS_MAX, "{most} penguins at once");
        assert!(oldest < PENGUIN_MAX + 10.0, "a penguin stayed {oldest:.0} s: the crook should have come");
        assert_eq!(by_fire, 0, "a gang set out with a fire centre stage");
        assert!(y.gangs >= 4, "only {} gangs in forty minutes", y.gangs);
        assert!(y.grabbed + y.stolen >= 5, "penguins are better collectors than that");
        assert!(y.stolen >= 1 && y.chases >= 1, "nobody robbed, nobody chased");
        assert!(y.won_back <= y.chases, "won back more than was chased");
    }

    #[test]
    fn a_cold_robbed_elf_rides_a_bystander_penguin_to_victory() {
        // stage it: one elf, scarfless and cold, a thief beside it and a bystander penguin at hand
        let mut wins = 0;
        let tries = 20;
        for seed in 0..tries {
            let mut g = Green::new(16.0 / 9.0, 100 + seed);
            g.set_prefs(&Prefs { crowd: 3, pan: 0.0, ..Default::default() });
            g.barrels.all.clear();
            g.update(0.1, 0.1);
            g.next_gang = 1e9;
            let at = Vec2::new(g.cam.x, 4.0);
            g.elves[0].p.at = at;
            g.elves[0].p.warmth = 0.0;
            g.elves[0].plan = Plan::Idle { until: 1e9 };
            let owner = g.elves[0].p.owns.as_ref().unwrap().1;
            let scarf = g.elves[0].p.worn.take(Place::Neck).unwrap_or(crate::wear::Garment { kind: Kind::Scarf, cloth: crate::fabric::Cloth::plain(crate::fabric::RED), length: 0.3, owner });
            let mut thief = Penguin::new(900, Vec2::new(at.x + 0.6, at.y), &mut g.rng);
            thief.worn.put_on(scarf).unwrap();
            let mount = Penguin::new(901, Vec2::new(at.x - 0.5, at.y + 0.2), &mut g.rng);
            for b in [thief, mount] { g.penguins.push(Pen { body: b, plan: PPlan::Loiter { until: 1e9 }, age: 0.0, stay: 1e9, away: 0.0, linger: false, anchor: Vec2::new(0.0, 0.0), still: 0.0 }); }
            g.penguins[0].plan = PPlan::Flee { to: Vec2::new(at.x + 4.0, at.y) };
            g.elves[0].plan = Plan::Ride { mount: 901, thief: 900, since: 0.1, on: false };
            let before = g.tally.won_back;
            run(&mut g, 0.1, 20.0);
            if g.tally.won_back > before { wins += 1; }
        }
        eprintln!("ridden to victory {wins} of {tries}");
        assert!(wins * 10 >= tries * 6, "riding should usually win: {wins} of {tries}");
    }

    #[test]
    fn a_hunted_thief_slides_off_from_any_elf_that_comes_near() {
        let mut g = Green::new(16.0 / 9.0, 31);
        g.set_prefs(&Prefs { crowd: 3, pan: 0.0, ..Default::default() });
        g.barrels.all.clear();
        g.update(0.1, 0.1);
        g.next_gang = 1e9;
        let at = Vec2::new(g.cam.x, 4.0);
        let mut thief = Penguin::new(900, at, &mut g.rng);
        thief.tilt = 0.0; thief.tilt_to = 0.0;
        let owner = g.elves[0].p.owns.as_ref().unwrap().1;
        thief.worn.put_on(crate::wear::Garment { kind: Kind::Scarf, cloth: crate::fabric::Cloth::plain(crate::fabric::RED), length: 0.3, owner }).unwrap();
        g.penguins.push(Pen { body: thief, plan: PPlan::Loiter { until: 1e9 }, age: 0.0, stay: 1e9, away: 0.0, linger: false, anchor: Vec2::new(0.0, 0.0), still: 0.0 });
        // the chaser is far off; a stranger idles close by
        g.elves[0].p.at = Vec2::new(at.x - 6.0, 4.0);
        g.elves[0].plan = Plan::Chase { penguin: 900, since: 0.1 };
        g.elves[1].p.at = Vec2::new(at.x + 1.0, 4.2);
        g.elves[1].plan = Plan::Idle { until: 1e9 };
        g.elves[2].p.at = Vec2::new(at.x + 9.0, 4.0);
        g.update(0.2, 0.1);
        assert!(matches!(g.penguins[0].plan, PPlan::Flee { .. }), "a stranger near a hunted thief should spook it: {:?}", g.penguins[0].plan);
        if let PPlan::Flee { to } = g.penguins[0].plan { assert!(to.x < at.x, "away from the stranger, not toward it"); }
    }

    #[test]
    fn a_belly_down_penguin_swoops_and_pushes_uphill_slower_than_an_elf_walks() {
        let mut g = Green::new(16.0 / 9.0, 11);
        g.set_prefs(&Prefs { crowd: 8, ..Default::default() });
        let dt = 1.0 / 30.0;
        let (mut t, mut pushing, mut weave, mut slow_ok, mut fast_up) = (0.0, std::collections::HashMap::<u64, f32>::new(), 0.0f32, 0u32, 0u32);
        while t < 1800.0 {
            t += dt;
            g.update(t, dt);
            for p in &g.penguins {
                if !p.body.lying() { pushing.remove(&p.body.id); continue; }
                if let PPlan::Arrive { to } | PPlan::Mill { to } = p.plan {
                    let d = to.sub(p.body.at);
                    if d.len() > 1.5 { weave = weave.max(wrap(p.body.heading - d.y.atan2(d.x)).abs()); }
                }
                let ridden = matches!(p.plan, PPlan::Ridden { .. });
                let on = pushing.entry(p.body.id).or_insert(0.0);
                *on = if p.body.push >= 0.99 { *on + dt } else { 0.0 };
                if *on > 1.5 && !ridden { if p.body.speed < 0.54 { slow_ok += 1; } else { fast_up += 1; } }
            }
        }
        eprintln!("weave {weave:.2} rad; steep frames under elf pace {slow_ok}, over {fast_up}");
        assert!(weave > 0.25, "it should swoop about its line, not run on rails ({weave:.2})");
        assert!(slow_ok > 0, "some uphill pushing should have happened");
        assert_eq!(fast_up, 0, "uphill, slower than an elf walks");
    }

    #[test] #[ignore]
    fn penguin_gaps_over_two_hours() {
        // how long the green goes without a penguin in view, and why
        for seed in [11u64, 3, 77] {
            let mut g = Green::new(16.0 / 9.0, seed);
            g.set_prefs(&Prefs { crowd: 8, ..Default::default() });
            let dt = 1.0 / 30.0;
            let (mut t, mut gap, mut worst, mut hidden_block, mut long_gaps) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0);
            while t < 7200.0 {
                t += dt; g.update(t, dt);
                let seen = g.penguins.iter().any(|p| (p.body.at.x - g.cam.x).abs() < g.cam.half_width_at(p.body.at.y, g.aspect));
                if seen { if gap > 480.0 { long_gaps += 1; } gap = 0.0; } else { gap += dt; worst = worst.max(gap); }
                if !seen && !g.penguins.is_empty() { hidden_block += dt; }
            }
            eprintln!("  exits: home {} hid {} yoinked {}", g.tally.home, g.tally.hid, g.tally.yoinked);
            eprintln!("seed {seed}: gangs {}, longest penguin-free stretch {:.1} min, gaps over 8 min {long_gaps}, time with only off-screen penguins {:.1} min", g.tally.gangs, worst / 60.0, hidden_block / 60.0);
        }
    }

    #[test]
    fn a_deer_stomps_each_victim_once_more_than_the_last() {
        // (user, session 3: "the second elf gets two stomps and the third
        // three") a lone deer through three elves in a row, held where they
        // stand till they're bowled: 1 + 2 + 3 stomps
        let a = 16.0 / 9.0;
        let mut g = Green::new(a, 7);
        g.set_prefs(&Prefs { crowd: 3, pan: 0.0, ..Default::default() });
        g.update(0.1, 0.1);
        g.next_gang = 1e9; g.deer.all.clear(); g.penguins.clear(); g.bears.all.clear(); g.bears.next_entry = 1e9;
        g.barrels.all.clear(); g.gifts.next = 1e9; g.gifts.next_offer = 1e9; g.bears.snowbears.clear();
        let z = 3.0;
        let cx = g.cam.x;
        let ids: Vec<u64> = g.elves.iter().map(|e| e.id).collect();
        for (n, e) in g.elves.iter_mut().enumerate() {
            e.design.safe = false; e.fading_in = false; e.p.fade = 1.0;
            e.p.at = Vec2::new(cx - 1.5 + 3.0 * n as f32, z);
            e.plan = Plan::Idle { until: 1e9 };
        }
        g.deer_spawn_for_test(1.0, z);
        let (dt, mut t) = (1.0 / 30.0, 0.1f32);
        let mut bowled: Vec<u64> = Vec::new();
        // MIRROR_STOMP=1: frames of the second one's stomping
        let mut shots = 0;
        while t < 90.0 && !g.deer.all.is_empty() {
            if std::env::var("MIRROR_STOMP").is_ok() && g.tally.deer_hits == 2 && shots < 8 && ((t * 30.0) as u32).is_multiple_of(3) {
                let mut geo = VertexBuffers::new();
                g.draw(t, a, &mut geo);
                crate::mirror::save_png(&format!("/home/claude/out/stomp_{shots}.png"), &crate::mirror::raster(&geo, 1280, 720, 2, crate::gpu::CLEAR_RGB), 1280, 720).unwrap();
                shots += 1;
            }
            t += dt;
            // its after-rack cool (2 s at a gallop) would carry it past the next elf: not in this one
            for s in g.deer.all.iter_mut() { if s.plan == green_deer::DPlan::Run { s.cool = s.cool.min(0.0); } }
            // the ones not yet bowled stand their ground (no wandering out of its path)
            // (in line with it: racking, it wanders across the depth after what it knocked loose)
            let dz = g.deer.all.first().map_or(z, |s| s.body.at.y);
            for e in g.elves.iter_mut() {
                if e.down() { if !bowled.contains(&e.id) { bowled.push(e.id); } continue; }
                if !bowled.contains(&e.id) { if let Some(n) = ids.iter().position(|i| *i == e.id) { e.p.at = Vec2::new(cx - 1.5 + 3.0 * n as f32, dz); e.plan = Plan::Idle { until: 1e9 }; } }
            }
            g.update(t, dt);
        }
        let _ = &mut shots;
        assert_eq!(g.tally.deer_hits, 3, "all three bowled ({} at {t:.0} s)", g.tally.deer_hits);
        assert_eq!(g.tally.stomps, 1 + 2 + 3, "stomped once, twice, three times");
    }

    #[test]
    fn deer_cross_bowl_elves_over_rack_up_and_leave() {
        // forty minutes: deer come and go (none lingers), near ones bowl elves
        // over about every four minutes, rack up, and sometimes lose a hat
        let seed = std::env::var("DEER_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(21);
        let mut g = Green::new(16.0 / 9.0, seed);
        g.set_prefs(&Prefs { crowd: 8, ..Default::default() });
        let dt = 1.0 / 30.0;
        let mut t = 0.0f32;
        let mut ages: std::collections::HashMap<u64, f32> = std::collections::HashMap::new();
        let mut longest = 0.0f32;
        let mut hatless_secs = 0.0f32;
        while t < 2400.0 {
            t += dt;
            g.update(t, dt);
            for s in &g.deer.all { let a = ages.entry(s.body.id).or_insert(0.0); *a += dt; longest = longest.max(*a); }
            for e in &g.elves {
                assert!(e.p.at.y > Z_NEAR - 0.6 && e.p.at.y < Z_FAR + 0.6, "elf {} off the stage's depth: {} ({:?})", e.id, e.p.at.y, e.plan);
                if e.p.worn.get(Place::Head).is_none() { hatless_secs += dt; }
            }
        }
        let y = &g.tally;
        eprintln!("reactions on getting up: thrilled {} sore {}/{} shaken {} (of {} hits); saw it coming {}", y.reactions[0], y.reactions[1], y.reactions[2], y.reactions[3], y.deer_hits, y.saw_it_coming);
        eprintln!("deer {} (herds {}, their hits {}), hits {} (singles {:.1} min apart), racked {}, hats blown {}, hat chases {}, hats back {}, sniffs {}; longest on stage {:.0} s; hatless elf-minutes {:.1}",
            y.deer, y.herds, y.herd_hits, y.deer_hits, 40.0 / (y.deer_hits - y.herd_hits).max(1) as f32, y.racked, y.hats_blown, y.hat_chases, y.hats_back, y.sniffs, longest, hatless_secs / 60.0);
        assert!(y.deer >= 15, "deer should come by often");
        // about ten in forty minutes; a quiet forty happens (seeds 21..26 gave 4, 10, 16, 7, 15, 14 in session 3;
        // 3, 11, 12, 12, 13, 10 after the watchdogs: seed 21 is the quiet one, the spread unchanged)
        assert!(y.deer_hits >= 3 && y.deer_hits <= 25, "a yard sale about every four minutes, not {} in forty", y.deer_hits);
        assert!(y.racked >= 3, "deer rack up what they knock loose");
        assert!(longest < 90.0, "a deer lingered {longest:.0} s");
    }

    #[test]
    fn a_hatless_elf_kicks_a_strangers_hat_but_puts_its_own_back_on() {
        let mut g = Green::new(16.0 / 9.0, 33);
        g.set_prefs(&Prefs { crowd: 3, pan: 0.0, ..Default::default() });
        g.barrels.all.clear();
        g.update(0.1, 0.1);
        g.next_gang = 1e9;
        g.deer.all.clear();
        let at = Vec2::new(g.cam.x, 4.0);
        g.elves[0].p.at = at;
        let mine = g.elves[0].p.worn.take(Place::Head).expect("born with its hat");
        let stranger = crate::wear::Garment { kind: Kind::Hat, cloth: crate::fabric::candy_plaid(), length: 0.0, owner: crate::wear::Owner(424242) };
        // a stranger's hat in its path: it walks through and stays hatless
        g.launch(What::Garment(stranger), [at.x + 0.6, g.ground.height(at.x + 0.6, at.y) + 0.05, at.y], [0.0, 0.0, 0.0]);
        g.elves[0].plan = Plan::Wander { to: Vec2::new(at.x + 2.0, at.y) };
        let t = run(&mut g, 0.1, 8.0);
        assert!(g.elves[0].p.worn.get(Place::Head).is_none(), "it put on someone else's hat");
        // its own hat in its path: back on it goes
        let here = g.elves[0].p.at;
        g.launch(What::Garment(mine), [here.x + 0.6, g.ground.height(here.x + 0.6, here.y) + 0.05, here.y], [0.0, 0.0, 0.0]);
        g.elves[0].plan = Plan::Wander { to: Vec2::new(here.x + 2.0, here.y) };
        run(&mut g, t, 8.0);
        assert!(g.elves[0].p.worn.get(Place::Head).is_some(), "its own hat should go back on");
    }

    #[test] #[ignore]
    fn scarf_flights_over_forty_minutes() {
        for seed in [11u64, 21, 5] {
            let mut g = Green::new(16.0 / 9.0, seed);
            g.set_prefs(&Prefs { crowd: 8, ..Default::default() });
            let dt = 1.0 / 30.0;
            let mut t = 0.0f32;
            let (mut flying_secs, mut lying_secs) = (0.0f32, 0.0f32);
            while t < 2400.0 {
                t += dt; g.update(t, dt);
                for l in &g.loose { if l.kind() == Some(Kind::Scarf) { if l.flying { flying_secs += dt; } else { lying_secs += dt; } } }
            }
            let y = &g.tally;
            eprintln!("seed {seed}: scarves taken {} let go {}, garlands {}, relifts {}; scarf-seconds flying {:.0} lying {:.0}",
                y.scarves_taken, y.scarves_let_go, y.garlands, y.relifts, flying_secs, lying_secs);
        }
    }

    #[test]
    fn a_third_of_gangs_linger_pesky_clear_of_the_fire_and_some_meet_the_crook() {
        let (mut gangs, mut lingering, mut yoinked, mut by_fire_secs) = (0, 0, 0, 0.0f32);
        let mut closest = f32::MAX;
        for seed in [11u64, 21, 5] {
            let mut g = Green::new(16.0 / 9.0, seed);
            g.set_prefs(&Prefs { crowd: 8, ..Default::default() });
            let dt = 1.0 / 20.0;
            let mut t = 0.0f32;
            while t < 3600.0 {
                t += dt; g.update(t, dt);
                if g.fire_on_stage() == Some(true) {
                    for p in g.penguins.iter().filter(|p| p.linger && p.body.knocked <= 0.0 && matches!(p.plan, PPlan::Loiter { .. } | PPlan::Mill { .. })) {
                        by_fire_secs += dt;
                        for b in &g.barrels.all { closest = closest.min(Vec2::new(b.x, b.z).sub(p.body.at).len()); }
                    }
                }
            }
            gangs += g.tally.gangs; lingering += g.tally.lingering; yoinked += g.tally.yoinked;
        }
        eprintln!("three hours: gangs {gangs}, lingering {lingering}, yoinked {yoinked}; lingerers by a centre-stage fire {:.1} min, closest to a barrel {closest:.2}", by_fire_secs / 60.0);
        let share = lingering as f32 / gangs.max(1) as f32;
        assert!((0.15..0.55).contains(&share), "about a third of gangs linger, not {share:.2}");
        assert!(yoinked >= 1, "the crook should come for some lingerers");
        assert!(closest > 1.2, "lingerers keep clear of a fire's warmth: {closest:.2}");
    }

    #[test]
    fn the_gift_economy_runs_boxes_get_set_opened_regifted_and_ignored() {
        let seed = std::env::var("GIFT_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(21);
        let mut g = Green::new(16.0 / 9.0, seed);
        g.set_prefs(&Prefs { crowd: 10, ..Default::default() });
        let dt = 1.0 / 30.0;
        let mut t = 0.0f32;
        let (mut most, mut most_players) = (0usize, 0usize);
        while t < 2400.0 {
            t += dt; g.update(t, dt);
            most = most.max(g.gifts.all.len());
            most_players = most_players.max(g.elves.iter().filter(|e| matches!(e.plan, Plan::Play { .. })).count());
            for e in &g.elves { assert!(e.p.at.y > Z_NEAR - 0.6 && e.p.at.y < Z_FAR + 0.6, "elf {} off the stage's depth ({:?})", e.id, e.plan); }
        }
        let y = &g.tally;
        eprintln!("boxes {} opened {} gone unopened-or-done {} regifted {}; unboxed clothing {} socks {} food {} left {} fruitcake {} misc {} empty {} instruments {}; sleds {}",
            y.boxes, y.opened, y.boxes_gone, y.regifted, y.unboxed[0], y.unboxed[1], y.unboxed[2], y.unboxed[3], y.unboxed[4], y.unboxed[5], y.unboxed[6], y.unboxed[7], y.sleds);
        eprintln!("bands {} joined {} winced {} penguins cringed {} hearts {} carrots eaten {}; at most {most} boxes, {most_players} playing at once",
            y.bands, y.joined, y.winced, y.penguins_cringed, y.hearts, y.carrots);
        assert!(y.boxes >= 25 && y.boxes <= 50, "about a box a minute: {}", y.boxes);
        assert!(y.opened >= 10, "boxes get opened");
        assert!(most <= green_gifts::BOXES_MAX + 2, "never a warehouse (the cap, plus two offerings for the bear): {most}");
    }

    #[test]
    fn the_bear_visits_eats_mauls_now_and_then_and_shuns_the_fire() {
        // roadmap: two hours on a busy green; every frame, the bears' positions
        // (finite, off the fires) and whether one's down on the green; each maul's
        // time. Then the share of ten-minute windows that saw a maul (user: "a
        // mauling every 10 minutes should be a 50:50 thing") and of the time a
        // bear was about at all (user: "the screen should usually have one").
        let seed = std::env::var("BEAR_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(21);
        let mut g = Green::new(16.0 / 9.0, seed);
        g.set_prefs(&Prefs { crowd: 10, ..Default::default() });
        let dt = 1.0 / 30.0;
        let mut t = 0.0f32;
        let (mut closest, mut near_secs, mut about_secs, mut two_secs, mut warm_secs) = (f32::MAX, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
        let mut barrel_seen: std::collections::HashMap<u64, f32> = std::collections::HashMap::new();
        let mut bear_seen: std::collections::HashMap<u64, f32> = std::collections::HashMap::new();
        let (mut mauls_seen, mut maul_at) = (0u32, Vec::new());
        let mut still: std::collections::HashMap<u64, (Vec2, f32)> = std::collections::HashMap::new();
        let mut longest = 0.0f32;
        let hours = 2.0;
        while t < hours * 3600.0 {
            t += dt; g.update(t, dt);
            if !g.bears.all.is_empty() { about_secs += dt; }
            for u in &g.bears.all { let moving = matches!(u.plan, green_bear::UPlan::Wander { .. } | green_bear::UPlan::Enter { .. } | green_bear::UPlan::Down { .. } | green_bear::UPlan::Leave { .. } | green_bear::UPlan::Up { .. }); let k = u.body.id; let e = still.entry(k).or_insert((u.body.at, 0.0f32)); if moving && u.body.at.sub(e.0).len() < 0.02 { e.1 += dt; if e.1 > 10.0 && e.1 - dt <= 10.0 { eprintln!("FROZEN t={t:.0} plan {:?} far {} at {:?} cam {:.1}", u.plan, u.body.far, u.body.at, g.cam.x); } longest = longest.max(e.1); } else { *e = (u.body.at, 0.0); } }
            if g.bears.all.iter().filter(|u| green_bear::Bears::on_green(u)).count() >= 2 { two_secs += dt; }
            // a barrel that's just popped in (the pan brought it) may be beside a bear: counted after its first 2 s
            for b in &g.barrels.all { barrel_seen.entry(b.id).or_insert(t); }
            // ...and so may a bear just come on (a snow-bear built by a fire, waking): each outing counted after its first 2 s
            bear_seen.retain(|id, _| g.bears.all.iter().any(|u| u.body.id == *id && !u.body.far));
            for u in &g.bears.all { if !u.body.far { bear_seen.entry(u.body.id).or_insert(t); } }
            for u in &g.bears.all {
                assert!(u.body.at.x.is_finite() && u.body.at.y.is_finite());
                if !u.body.far {
                    near_secs += dt;
                    if t - bear_seen[&u.body.id] <= 2.0 { continue; }
                    let d = g.barrels.all.iter().filter(|b| t - barrel_seen[&b.id] > 2.0).map(|b| Vec2::new(b.x, b.z).sub(u.body.at).len()).fold(f32::MAX, f32::min);
                    if d < 2.0 { warm_secs += dt; }
                    closest = closest.min(d);
                }
            }
            if g.tally.mauls > mauls_seen { mauls_seen = g.tally.mauls; maul_at.push(t); }
            for e in &g.elves { assert!(e.p.at.y > Z_NEAR - 0.6 && e.p.at.y < Z_FAR + 0.6, "elf {} off the stage's depth ({:?})", e.id, e.plan); }
        }
        let windows = (hours * 6.0) as usize;
        let with = (0..windows).filter(|w| maul_at.iter().any(|t| (*t / 600.0) as usize == *w)).count();
        let y = &g.tally;
        eprintln!("bear: visits {} (cloaked {}) mauls {} (deer {} penguins {} pygmalions {}) ambushes {} fed {} offerings {} snubs {} scratches {} toppled {} snow-bears {} heads off {} alive {} smooches {} penguins spooked {}",
            y.bear_visits, y.cloaked_entries, y.mauls, y.deer_eaten, y.penguins_eaten, y.pygmalions, y.ambushes, y.bear_fed, y.offerings, y.bear_snubs, y.scratches, y.toppled, y.snowbears_built, y.heads_knocked, y.bears_alive, y.smooches, y.bear_spooked_penguins);
        eprintln!("  maul windows {with}/{windows}; a bear about {:.0}% of the time, down on the green {:.0}%, two at once {:.1} min; closest to a barrel {:.2}, within 2 of one {:.1} s",
            100.0 * about_secs / t, 100.0 * near_secs / t, two_secs / 60.0, closest, warm_secs);
        eprintln!("  watchdog: bears unstuck {}, elves unstuck {}, gave up {}, recalled {}", y.bears_unstuck, y.unstuck, y.gave_up, y.recalled);
        eprintln!("  roster: born {} retired {} dressed {} left in pines {}; pines flattened {} popped back {} hauled {} burnt {}; roster now {:?}",
            y.bears_born, y.bears_retired, y.bear_dressed, y.left_in_pines, y.toppled, y.popped_back, y.hauled, y.burnt,
            g.bears.roster.iter().map(|k| (k.id, k.woken, k.worn.spots.iter().filter(|s| s.item.is_some()).count())).collect::<Vec<_>>());
        eprintln!("  longest a bear stood still mid-walk: {longest:.1} s");
        assert!(longest < 10.0, "a bear frozen mid-walk for {longest:.0} s (the user's frozen Pink)");
        assert!(about_secs / t > 0.6, "usually a bear about somewhere");
        assert!(with >= 2 && with <= windows - 2, "a maul in some ten-minute windows, not all: {with}/{windows}");
        assert!(warm_secs < 3.0 && closest > 1.5, "it keeps clear of a fire's warmth (barrels or bears popping in beside each other aside): {warm_secs:.1} s, closest {closest:.2}");
        assert!(two_secs < 0.25 * t, "bears are mostly solitary");
    }

    #[test]
    fn a_safe_elf_is_leaped_over_by_deer_and_passed_by_bears() {
        // grandma (safe = yes) stands square in a deer's path: it leaps her; an unsafe
        // elf in the same spot goes down. A hungry bear with only grandma near sits on.
        for safe in [true, false] {
            let mut g = Green::new(16.0 / 9.0, 77);
            g.set_prefs(&Prefs { crowd: 3, pan: 0.0, ..Default::default() });
            g.barrels.all.clear();
            g.update(0.1, 0.1);
            g.next_gang = 1e9; g.gifts.next = 1e9; g.bears.next_entry = 1e9;
            g.deer.all.clear();
            let z = 3.0;
            for j in 1..g.elves.len() { g.elves[j].p.at = Vec2::new(g.cam.x + 6.0 + j as f32, 6.5); g.elves[j].plan = Plan::Idle { until: 1e9 }; }
            g.elves[0].design.safe = safe;
            g.elves[0].p.at = Vec2::new(g.cam.x, z);
            g.elves[0].plan = Plan::Idle { until: 1e9 };
            g.elves[0].fading_in = false; g.elves[0].p.fade = 1.0; g.elves[0].p.thin = 1.0;
            g.deer_spawn_for_test(1.0, z);
            for d in &mut g.deer.all { d.body.at.x = g.cam.x - 3.0; }
            run(&mut g, 0.1, 6.0);
            if safe {
                assert_eq!(g.tally.deer_hits, 0, "grandma was run over by a reindeer");
                assert!(g.tally.leaps >= 1, "the deer should leap over her");
            } else {
                assert!(g.tally.deer_hits >= 1, "an unsafe elf in the path goes down");
            }
        }
        let mut g = Green::new(16.0 / 9.0, 77);
        g.set_prefs(&Prefs { crowd: 3, pan: 0.0, ..Default::default() });
        g.update(0.1, 0.1);
        g.barrels.all.clear(); g.gifts.all.clear(); g.gifts.next = 1e9; g.next_gang = 1e9;
        for e in &mut g.elves { e.design.safe = true; }
        let at = g.elves[0].p.at;
        g.bear_here_for_test(Vec2::new(at.x + 1.0, at.y), green_bear::UPlan::Sit { until: 0.2 }, false);
        run(&mut g, 0.1, 60.0);
        assert_eq!(g.tally.mauls, 0, "no bear eats a safe elf");
    }

    #[test]
    fn the_pan_never_strands_the_crowd() {
        let mut g = Green::new(16.0 / 9.0, 9);
        g.set_prefs(&Prefs { crowd: 6, pan: 3.375, ..Default::default() });
        run(&mut g, 0.0, 1200.0);
        let on = g.elves.iter().filter(|e| (e.p.at.x - g.cam.x).abs() < g.cam.half_width_at(e.p.at.y, g.aspect)).count();
        assert!(on >= 3, "after twenty minutes of panning, {on} of 6 are on screen");
    }
}
#[cfg(test)]
mod timing {
    use super::*;
    #[test] #[ignore]
    fn twelve_elves_frame_cost() {
        let mut g = Green::new(16.0 / 9.0, 2);
        g.set_prefs(&Prefs { crowd: 12, ..Default::default() });
        let dt = 1.0 / 60.0; let mut t = 0.0;
        for _ in 0..600 { t += dt; g.update(t, dt); }
        let t0 = std::time::Instant::now(); let n = 600;
        let mut tris = 0;
        for _ in 0..n { t += dt; g.update(t, dt); let mut geo = VertexBuffers::new(); g.draw(t, 16.0 / 9.0, &mut geo); tris = geo.indices.len() / 3; }
        println!("12 elves: {:.2} ms per frame (update + build), {} triangles", t0.elapsed().as_secs_f64() * 1000.0 / n as f64, tris);
    }
}
#[cfg(test)]
mod climb_probe {
    use super::*;
    // a still of someone up a pine on its strings, after a few minutes of work
    #[test] #[ignore]
    fn mirror_someone_up_a_tree() {
        let a = 1280.0 / 720.0;
        let mut g = Green::new(a, 7);
        g.set_prefs(&Prefs { crowd: 8, pan: 0.0, ..Default::default() });
        let mut t = 0.0f32;
        let dt = 1.0 / 60.0;
        while t < 900.0 {
            t += dt; g.update(t, dt);
            if t > 150.0 && g.elves.iter().any(|e| e.hoist > 0.5 && matches!(e.plan, Plan::Decorate { slot, since: Some(_), .. } if slot as usize == crate::pine::STAR)) { break; }
        }
        let mut geo = VertexBuffers::new();
        g.draw(t, a, &mut geo);
        crate::mirror::save_png("/home/claude/out/climb.png", &crate::mirror::raster(&geo, 1280, 720, 2, crate::gpu::CLEAR_RGB), 1280, 720).unwrap();
        println!("climber at {t:.1} s; {} stars, {} baubles", g.stars, g.baubles);
    }
}
#[cfg(test)]
mod barrel_still {
    use super::*;
    // a still of the scene with the camera put right on a barrel standing well back in its row
    #[test] #[ignore]
    fn mirror_by_the_fire() {
        let a = 1280.0 / 720.0;
        let mut g = Green::new(a, 7);
        g.set_prefs(&Prefs { crowd: 8, pan: 0.0, ..Default::default() });
        // find a far-ish barrel, then put the pan on it
        let mut x = 0.0;
        let target = loop {
            g.pan.x = x;
            g.update(0.1, 0.1);
            if let Some(b) = g.barrels.all.iter().find(|b| b.z > 1.2) { break (b.x, b.z); }
            x += 6.0;
        };
        g.pan.x = target.0 + 0.4;
        let (dt, mut t) = (1.0 / 30.0, 0.1f32);
        while t < 300.0 { t += dt; g.update(t, dt); }
        let mut geo = VertexBuffers::new();
        g.draw(t, a, &mut geo);
        crate::mirror::save_png("/home/claude/out/by_the_fire.png", &crate::mirror::raster(&geo, 1280, 720, 2, crate::gpu::CLEAR_RGB), 1280, 720).unwrap();
        println!("barrel at x {:.2} z {:.2}; {} elves warming", target.0, target.1, g.elves.iter().filter(|e| matches!(e.plan, Plan::Warm { .. })).count());
    }
}
#[cfg(test)]
mod snowball_still {
    use super::*;
    #[test] #[ignore]
    fn mirror_bowled_over() {
        // four elves bowled over near the front, a second in (one still falling)
        let a = 1280.0 / 720.0;
        let mut g = Green::new(a, 104);
        g.set_prefs(&Prefs { crowd: 5, pan: 0.0, ..Default::default() });
        g.barrels.all.clear();
        g.update(0.1, 0.1);
        g.next_gang = 1e9;
        for j in 0..5 {
            g.elves[j].p.at = Vec2::new(g.cam.x - 2.4 + 1.2 * j as f32, 2.6 + 0.2 * (j % 2) as f32);
            g.elves[j].plan = Plan::Idle { until: 1e9 };
        }
        let (dt, mut t) = (1.0 / 30.0, 0.1f32);
        for _ in 0..30 { t += dt; g.update(t, dt); }
        for j in 0..4 { g.knock_down(j, if j % 2 == 0 { 1.0 } else { -1.0 }, 6.0); }
        for _ in 0..30 { t += dt; g.update(t, dt); }
        g.knock_down(4, 1.0, 6.0);
        for (n, x) in [(0u64, -1.8f32), (1, 0.6)] {
            let mut p = Penguin::new(960 + n, Vec2::new(g.cam.x + x, 2.2), &mut g.rng);
            p.tilt = 0.0; p.tilt_to = 0.0; p.yaw = if n == 0 { 1.57 } else { -1.57 };
            p.knocked = crate::penguin::KNOCKED - 0.8;
            g.penguins.push(Pen { body: p, plan: PPlan::Loiter { until: 1e9 }, age: 0.0, stay: 1e9, away: 0.0, linger: false, anchor: Vec2::new(0.0, 0.0), still: 0.0 });
        }
        for _ in 0..4 { t += dt; g.update(t, dt); }
        let mut geo = VertexBuffers::new();
        g.draw(t, a, &mut geo);
        crate::mirror::save_png("/home/claude/out/bowled.png", &crate::mirror::raster(&geo, 1280, 720, 2, crate::gpu::CLEAR_RGB), 1280, 720).unwrap();
    }

    #[test] #[ignore]
    fn mirror_yard_sale() {
        // a deer runs an elf over: just after (things flying, the elf going
        // down), then head-down racking; then a near herd through the crowd
        let a = 1280.0 / 720.0;
        let save = |g: &Green, t: f32, name: &str| {
            let mut geo = VertexBuffers::new();
            g.draw(t, a, &mut geo);
            crate::mirror::save_png(&format!("/home/claude/out/{name}.png"), &crate::mirror::raster(&geo, 1280, 720, 2, crate::gpu::CLEAR_RGB), 1280, 720).unwrap();
        };
        let mut g = Green::new(a, 104);
        g.set_prefs(&Prefs { crowd: 6, pan: 0.0, ..Default::default() });
        g.barrels.all.clear();
        g.update(0.1, 0.1);
        g.next_gang = 1e9;
        g.deer.all.clear();
        let z = 2.7;
        // everyone else well out of the deer's line
        for j in 1..g.elves.len() { let x = g.cam.x - 3.0 + 1.3 * j as f32; g.elves[j].p.at = Vec2::new(x, 4.6); g.elves[j].plan = Plan::Idle { until: 1e9 }; }
        g.elves[0].p.at = Vec2::new(g.cam.x + 0.3, z);
        g.elves[0].plan = Plan::Idle { until: 1e9 };
        g.elves[0].fading_in = false;
        g.elves[0].p.fade = 1.0;
        g.elves[0].p.thin = 1.0;
        g.deer_spawn_for_test(1.0, z);
        for s in &mut g.deer.all { s.body.at.x = g.cam.x - 2.2; }
        let (dt, mut t) = (1.0 / 30.0, 0.1f32);
        while g.tally.deer_hits == 0 && t < 30.0 { t += dt; g.update(t, dt); for s in &mut g.deer.all { s.body.far = false; } }
        for _ in 0..8 { t += dt; g.update(t, dt); }
        save(&g, t, "yard_sale");
        for _ in 0..80 { t += dt; g.update(t, dt); }
        save(&g, t, "racking");
        for k in 0..10 { g.deer_herd_for_test(-1.0, k); }
        for _ in 0..140 { t += dt; g.update(t, dt); }
        save(&g, t, "herd");
        g.deer.all.clear();
        for k in 0..12 { g.deer_far_for_test(1.0, k); }
        for _ in 0..200 { t += dt; g.update(t, dt); }
        save(&g, t, "far_herd");
        eprintln!("hits {} racked {}", g.tally.deer_hits, g.tally.racked);
    }

    #[test] #[ignore]
    fn mirror_gifts_and_a_band() {
        // boxes under the trees (shut, and opened on what was inside), an elf snug in
        // an empty one, a pine with tinsel, mistletoe and a weird star, and a band
        use crate::giftbox::{GiftBox, Horn, Inside};
        let a = 1280.0 / 720.0;
        let mut g = Green::new(a, 104);
        g.set_prefs(&Prefs { crowd: 8, pan: 0.0, ..Default::default() });
        g.barrels.all.clear();
        g.update(0.1, 0.1);
        g.next_gang = 1e9;
        g.deer.all.clear();
        let cx = g.cam.x;
        // the nearest standing pine to the middle gets trimmed
        if let Some(p) = g.grove.pines.iter_mut().filter(|p| p.up && p.z < 5.5).min_by(|a, b| (a.x - cx).abs().total_cmp(&(b.x - cx).abs())) {
            p.tinsel = true; p.mistletoe = true; p.odd_star = true;
        }
        let stuff = [Inside::Scarf(crate::fabric::royal()), Inside::Chocolate, Inside::Fish, Inside::Fruitcake, Inside::Carrot, Inside::Instrument(Horn::Trombone), Inside::Socks(crate::fabric::candy_plaid())];
        for (j, inside) in stuff.into_iter().enumerate() {
            let at = Vec2::new(cx - 2.6 + 0.75 * j as f32, 2.3 + 0.15 * (j % 2) as f32);
            let mut b = GiftBox::new(100 + j as u64, at, g.ground.height(at.x, at.y), inside, None, &mut g.rng);
            if j % 3 != 2 { b.opened = Some(-5.0); }
            g.gifts.all.push(b);
        }
        // an elf in an empty box
        let at = Vec2::new(cx + 2.6, 2.7);
        let mut b = GiftBox::new(200, at, g.ground.height(at.x, at.y), Inside::Empty, None, &mut g.rng);
        b.opened = Some(-5.0); b.taken = true;
        g.gifts.all.push(b);
        g.gifts.next = 1e9;
        let id = g.elves[7].id;
        g.gifts.all.last_mut().unwrap().sat_in = Some(id);
        g.elves[7].plan = Plan::BoxSit { gift: 200, until: 1e9, sled: false };
        // a band: a tuba leads, a drum and a triangle join
        for (j, x) in [(0usize, -0.6f32), (1, 0.2), (2, 1.0)] {
            g.elves[j].p.at = Vec2::new(cx + x, 3.6);
            g.elves[j].fading_in = false; g.elves[j].p.fade = 1.0; g.elves[j].p.thin = 1.0;
        }
        // MIRROR_HORNS=1 (session 3): the three that blow, to check their mouthpieces meet mouths
        let blow = std::env::var("MIRROR_HORNS").is_ok();
        g.start_playing(0, Horn::Tuba, true);
        g.start_playing(1, if blow { Horn::Flute } else { Horn::Drum }, false);
        g.start_playing(2, if blow { Horn::Trombone } else if std::env::var("MIRROR_SHAKE").is_ok() { Horn::Maraca } else { Horn::Triangle }, false);
        let (dt, mut t) = (1.0 / 30.0, 0.1f32);
        for _ in 0..75 { t += dt; g.update(t, dt); }
        // MIRROR_SHAKE=1: four frames of the shake as well
        if std::env::var("MIRROR_SHAKE").is_ok() {
            for f in 0..4 {
                for _ in 0..4 { t += dt; g.update(t, dt); }
                let mut geo = VertexBuffers::new();
                g.draw(t, a, &mut geo);
                crate::mirror::save_png(&format!("/home/claude/out/shake_{f}.png"), &crate::mirror::raster(&geo, 1280, 720, 2, crate::gpu::CLEAR_RGB), 1280, 720).unwrap();
            }
        }
        let mut geo = VertexBuffers::new();
        g.draw(t, a, &mut geo);
        crate::mirror::save_png("/home/claude/out/gifts.png", &crate::mirror::raster(&geo, 1280, 720, 2, crate::gpu::CLEAR_RGB), 1280, 720).unwrap();
        for j in 0..3 { if let Some(m) = g.elves[j].p.screen_of(&g.cam, g.elves[j].p.eyes()) { eprintln!("PLAYER {j} eyes px {:.0},{:.0}", (m.x / a + 1.0) * 640.0, (1.0 - m.y) * 360.0); } }
        eprintln!("winced {} joined {}", g.tally.winced, g.tally.joined);
    }

    #[test]
    fn snow_bears_lose_heads_wake_up_now_and_then_and_deer_meet_their_bear() {
        // roadmap: a quiet green (no gangs, boxes or wandering deer). A bear
        // builds a snow-bear to the end; a deer run through a finished one takes
        // its head off (four snowballs roll away); a penguin sliding into fresh
        // ones wakes one in about ten (the Pygmalion maul, the penguin gone);
        // a woken snow-bear means two bears, smooching, and before eight
        // minutes are up one leaves; a deer that doesn't see a bear in time is
        // had (rack flung), and a deer is never had beside a fire.
        use green_bear::UPlan;
        let mut g = Green::new(16.0 / 9.0, 77);
        g.set_prefs(&Prefs { crowd: 4, pan: 0.0, ..Default::default() });
        g.barrels.all.clear();
        g.update(0.1, 0.1);
        g.next_gang = 1e9; g.deer.all.clear(); g.gifts.next = 1e9; g.gifts.next_offer = 1e9;
        let cx = g.cam.x;
        for e in g.elves.iter_mut() { e.p.at = Vec2::new(cx - 6.0, 6.5); e.plan = Plan::Idle { until: 1e9 }; }
        let (dt, mut t) = (1.0 / 30.0, 0.1f32);
        // building
        let at = Vec2::new(cx, 3.5);
        let id = g.snowbear_for_test(at, 0.0);
        g.bear_here_for_test(Vec2::new(cx - 2.0, 3.5), UPlan::Build { snow: id, since: None }, true);
        while t < 40.0 && g.bears.snowbears.iter().any(|s| s.id == id && s.built < 1.0) { t += dt; g.update(t, dt); g.barrels.all.clear(); }
        assert!(g.bears.snowbears.iter().any(|s| s.id == id && s.built >= 1.0), "the bear finishes its snow friend");
        // a deer through it
        g.bears.all.clear();
        g.bears.snowbears.iter_mut().for_each(|s| if s.id == id { s.at = Vec2::new(cx, 4.0); });
        g.deer_spawn_for_test(1.0, 4.0);
        let heads = g.tally.heads_knocked;
        while t < 80.0 && g.tally.heads_knocked == heads { t += dt; g.update(t, dt); g.barrels.all.clear(); }
        assert_eq!(g.tally.heads_knocked, heads + 1, "the deer takes its head off");
        assert!(!g.bears.snowbears.iter().find(|s| s.id == id).is_none_or(|s| s.head_on));
        // penguins into fresh snow-bears: about one in ten wakes up and has it
        let mut woke = 0;
        for k in 0..300 {
            g.bears.all.clear();
            g.bears.snowbears.clear();
            g.snowbear_for_test(Vec2::new(cx, 3.0), 1.0);
            if g.penguins.is_empty() {
                let body = Penguin::new(9000 + k, Vec2::new(cx - 0.2, 3.0), &mut g.rng);
                g.penguins.push(Pen { body, plan: PPlan::Loiter { until: 1e9 }, age: 0.0, stay: 1e9, away: 0.0, linger: false, anchor: Vec2::new(0.0, 0.0), still: 0.0 });
            }
            g.knock_snowbear(0, 1.0, Some(0));
            if g.tally.pygmalions > woke as u32 {
                woke += 1;
                assert!(matches!(g.penguins[0].plan, PPlan::Eaten { .. }));
                assert!(matches!(g.bears.all[0].plan, UPlan::Maul { prey: green_bear::Prey::Penguin(_), .. }));
                g.penguins.clear();
            }
        }
        eprintln!("Pygmalion: {woke} of 300");
        assert!((15..=50).contains(&woke), "about one in ten: {woke}/300");
        // a woken snow-bear: two bears, smooching; one gone within eight minutes
        g.bears.all.clear(); g.bears.snowbears.clear(); g.penguins.clear(); g.bears.skirts.clear();
        g.bear_here_for_test(Vec2::new(cx - 2.0, 3.5), UPlan::Sit { until: 1e9 }, true);
        g.snowbear_for_test(Vec2::new(cx + 1.0, 3.5), 1.0);
        g.wake_snowbear_for_test(0);
        let t0 = t;
        t += dt; g.update(t, dt);
        assert_eq!(g.bears.all.len(), 2, "it comes alive");
        assert!(g.bears.all.iter().all(|u| matches!(u.plan, UPlan::Smooch { .. })), "smoochy bears");
        assert!(g.bears.all.iter().any(|u| u.body.snow > 0.95), "the woken one is still snow-white");
        let hearts = g.tally.hearts;
        while t < t0 + 40.0 { t += dt; g.update(t, dt); g.barrels.all.clear(); }
        assert!(g.tally.hearts > hearts, "hearts between them");
        while t < t0 + 61.0 { t += dt; g.update(t, dt); g.barrels.all.clear(); }
        assert!(g.bears.all.iter().all(|u| u.body.snow == 0.0), "cream within the minute (user: white to cream over 1 minute)");
        while t < t0 + 600.0 && g.bears.all.iter().filter(|u| green_bear::Bears::on_green(u)).count() >= 2 { t += dt; g.update(t, dt); g.barrels.all.clear(); g.deer.all.clear(); }
        assert!(t - t0 < 500.0, "bears are solitary: one leaves within eight minutes ({:.0} s)", t - t0);
        // deer into a bear, a few times: some leap it, some are had
        let mut had = 0;
        for k in 0..12 {
            g.bears.all.clear(); g.deer.all.clear(); g.bears.skirts.clear();
            g.bear_here_for_test(Vec2::new(cx + 1.0, 4.0), UPlan::Sit { until: 1e9 }, true);
            g.deer_spawn_for_test(1.0, 4.0);
            let before = g.tally.deer_eaten;
            let t1 = t;
            while t < t1 + 15.0 && g.tally.deer_eaten == before && !g.deer.all.is_empty() { t += dt; g.update(t, dt); g.barrels.all.clear(); }
            if g.tally.deer_eaten > before {
                had += 1;
                assert!(matches!(g.bears.all[0].plan, UPlan::Maul { prey: green_bear::Prey::Deer(_), .. }), "the bear has it ({k})");
                assert!(!g.bears.skirts.is_empty(), "a skirt where it was had");
                for _ in 0..200 { t += dt; g.update(t, dt); }
                assert!(!g.deer.all.iter().any(|d| matches!(d.plan, green_deer::DPlan::Eaten { .. })), "the deer's gone, behind the bear");
            }
        }
        eprintln!("deer had by the bear: {had} of 12");
        assert!((1..=9).contains(&had), "the odd deer, not every one: {had}/12");
    }

    #[test]
    fn bears_keep_what_they_wear_and_flattened_pines_pop_up_or_burn() {
        // roadmap: on a quiet green: a bear walks over a mitten and puts it on;
        // it goes home and the roster keeps it, and on its next visit it's
        // still wearing it. Scratching, its hat ends on top of a starless pine
        // as a topper (in a few tries). A decorated pine flattened sheds the
        // lot (a yard sale). One due to pop back is up within its wait; one
        // that isn't, near a fire, is hauled there by an elf and burns away,
        // never to grow again.
        use green_bear::UPlan;
        let mut g = Green::new(16.0 / 9.0, 104);
        g.set_prefs(&Prefs { crowd: 6, pan: 0.0, ..Default::default() });
        g.update(0.1, 0.1);
        g.next_gang = 1e9; g.deer.all.clear(); g.gifts.next = 1e9; g.gifts.next_offer = 1e9; g.bears.next_entry = 1e9;
        let cx = g.cam.x;
        let (dt, mut t) = (1.0 / 30.0, 0.1f32);
        // a mitten in its path
        let mitten = (0..g.elves.len()).find_map(|j| g.elves[j].p.worn.take(Place::HandL)).expect("someone has a mitten");
        let spot = Vec2::new(cx + 0.5, 3.5);
        g.launch(What::Garment(mitten), [spot.x, g.ground.height(spot.x, spot.y) + 0.05, spot.y], [0.0, 0.0, 0.0]);
        for _ in 0..30 { t += dt; g.update(t, dt); }
        g.bear_here_for_test(Vec2::new(cx - 2.0, 3.5), UPlan::Wander { to: Vec2::new(cx + 2.5, 3.5) }, true);
        let dressed = g.tally.bear_dressed;
        while t < 30.0 && g.tally.bear_dressed == dressed { t += dt; g.update(t, dt); }
        assert!(g.tally.bear_dressed > dressed, "it put the mitten on");
        let kin = g.kin_of_test(&g.bears.all[0]);
        g.bear_goes_home_for_test();
        let k = g.bears.roster.iter().find(|k| k.id == kin).expect("on the roster");
        assert!(k.worn.spots.iter().any(|s| s.item.as_ref().is_some_and(|i| i.kind == Kind::Mitten)), "the roster keeps its mitten");
        g.bear_here_for_test(Vec2::new(cx, 3.5), UPlan::Sit { until: 1e9 }, true);
        assert_eq!(g.kin_of_test(&g.bears.all[0]), kin, "the same bear back");
        assert!(g.bears.all[0].body.worn.spots.iter().any(|s| s.item.as_ref().is_some_and(|i| i.kind == Kind::Mitten)), "still in its mitten");
        // its hat on a starless pine
        let pine = g.grove.pines.iter().filter(|p| p.up && p.z > 2.5 && p.z < 5.5 && (p.x - cx).abs() < 4.0).map(|p| p.id).next().unwrap();
        let hat = (0..g.elves.len()).find_map(|j| g.elves[j].p.worn.take(Place::Head)).expect("someone has a hat");
        let mut topped = false;
        for _ in 0..12 {
            let pi = g.grove.pines.iter().position(|p| p.id == pine).unwrap();
            { let p = &mut g.grove.pines[pi]; p.star = None; p.odd_star = false; p.topper = None; p.deco.iter_mut().for_each(|d| *d = None); p.deco[0] = Some(crate::pine::Bauble { color: [0.5, 0.1, 0.1], at: Vec2::new(0.0, 0.0) }); p.up = true; p.downed = false; }
            let pat = Vec2::new(g.grove.pines[pi].x, g.grove.pines[pi].z);
            g.bear_here_for_test(Vec2::new(pat.x + 0.8, pat.y - 0.5), UPlan::Scratch { tree: pine, since: None }, true);
            let _ = g.bears.all[0].body.worn.put_on(hat.clone());
            let t1 = t;
            while t < t1 + 25.0 && !matches!(g.bears.all.first().map(|u| u.plan), Some(UPlan::Sit { .. })) { t += dt; g.update(t, dt); }
            if g.grove.pines.iter().any(|p| p.id == pine && p.topper.is_some()) { topped = true; break; }
        }
        assert!(topped, "its hat ends up on top of the pine");
        // flattened: a yard sale
        g.bears.all.clear();
        let pi = g.grove.pines.iter().position(|p| p.id == pine).unwrap();
        { let p = &mut g.grove.pines[pi]; p.up = true; p.downed = false; for s in 0..p.deco.len() { if s % 3 == 0 { p.deco[s] = Some(crate::pine::Bauble { color: [0.5, 0.1, 0.1], at: Vec2::new(0.0, 0.0) }); } } }
        let loose = g.loose.len();
        g.flatten_pine(pi, 1.0);
        let p = &g.grove.pines[pi];
        assert!(p.downed && p.deco.iter().all(|d| d.is_none()) && p.topper.is_none(), "everything off it");
        assert!(g.loose.len() > loose + 1, "a yard sale: {} things flew", g.loose.len() - loose);
        // popping back
        g.popping_for_test(pine, t + 5.0);
        for _ in 0..(30 * 8) { t += dt; g.update(t, dt); }
        assert!(g.grove.pines.iter().any(|p| p.id == pine && !p.downed && p.up), "popped back up");
        // a fire-side pine, flattened for good: hauled and burnt
        let near = g.grove.pines.iter().filter(|p| p.up && (p.x - cx).abs() < 5.0 && p.z < 7.0)
            .filter_map(|p| g.barrels.all.iter().map(|b| Vec2::new(b.x, b.z).sub(Vec2::new(p.x, p.z)).len()).find(|d| *d > 1.0 && *d < 5.0).map(|_| p.id)).next();
        let Some(fireside) = near else { eprintln!("no fireside pine on this green; haul unchecked"); return };
        let pi = g.grove.pines.iter().position(|p| p.id == fireside).unwrap();
        g.flatten_pine(pi, -1.0);
        g.popping_for_test(fireside, 0.0);
        let pat = Vec2::new(g.grove.pines[pi].x, g.grove.pines[pi].z);
        for (j, e) in g.elves.iter_mut().enumerate() { e.p.at = Vec2::new(pat.x + 1.0 + 0.3 * j as f32, pat.y.max(Z_NEAR + 0.2)); e.plan = Plan::Wander { to: e.p.at }; }
        let t0 = t;
        while t < t0 + 400.0 && g.tally.burnt == 0 { t += dt; g.update(t, dt); }
        eprintln!("hauled and burnt in {:.0} s", t - t0);
        assert!(g.tally.hauled >= 1 && g.tally.burnt >= 1, "hauled to the fire and burnt (hauled {}, burnt {}) in {:.0} s", g.tally.hauled, g.tally.burnt, t - t0);
        for _ in 0..30 { t += dt; g.update(t, dt); }
        assert!(g.grove.ashes.contains(&fireside) && !g.grove.pines.iter().any(|p| p.id == fireside), "never seen again");
    }

    #[cfg(test)]
    fn t2_start(g: &Green, hauler: Option<u64>) -> f32 { hauler.and_then(|h| g.elves.iter().find(|e| e.id == h)).map_or(g.now, |e| e.winded_until - 40.0) }

    #[test]
    fn a_bear_sent_into_a_fire_s_warmth_doesn_t_freeze_at_its_edge() {
        // the user's frozen Pink (session 3): a bear whose wander spot lies within
        // a barrel's warmth is held at the warmth's edge; it must still get on
        // with its day (pick something else) rather than walk on the spot forever
        use green_bear::UPlan;
        let mut g = Green::new(16.0 / 9.0, 104);
        g.set_prefs(&Prefs { crowd: 2, pan: 0.0, ..Default::default() });
        g.update(0.1, 0.1);
        g.next_gang = 1e9; g.deer.all.clear(); g.gifts.next = 1e9; g.gifts.next_offer = 1e9;
        let b = g.barrels.all.iter().min_by(|a, b| (a.x - g.cam.x).abs().total_cmp(&(b.x - g.cam.x).abs())).map(|b| Vec2::new(b.x, b.z)).unwrap();
        let into = Vec2::new(b.x + 0.5, b.y + 0.8);
        g.bear_here_for_test(Vec2::new(b.x - 4.0, b.y + 2.0), UPlan::Wander { to: into }, true);
        let (dt, mut t) = (1.0 / 30.0, 0.1f32);
        while t < 30.0 && matches!(g.bears.all[0].plan, UPlan::Wander { .. }) { t += dt; g.update(t, dt); g.deer.all.clear(); }
        assert!(!matches!(g.bears.all[0].plan, UPlan::Wander { .. }), "stuck at the warmth's edge for 30 s: {:?} at {:?}", g.bears.all[0].plan, g.bears.all[0].body.at);
    }

    #[test]
    fn a_lingering_penguin_sent_into_a_fire_s_warmth_arrives_at_its_edge_and_gets_on() {
        // the user's marching penguin (session 3): a lingerer's spot inside the warmth
        // was pushed clear, but its arrival was judged against the spot itself
        let mut g = Green::new(16.0 / 9.0, 104);
        g.set_prefs(&Prefs { crowd: 2, pan: 0.0, ..Default::default() });
        g.update(0.1, 0.1);
        g.next_gang = 1e9; g.deer.all.clear(); g.gifts.next = 1e9; g.gifts.next_offer = 1e9; g.bears.next_entry = 1e9;
        let b = g.barrels.all.iter().min_by(|a, b| (a.x - g.cam.x).abs().total_cmp(&(b.x - g.cam.x).abs())).map(|b| Vec2::new(b.x, b.z)).unwrap();
        let mut body = Penguin::new(900, Vec2::new(b.x - 3.0, b.y + 1.0), &mut g.rng);
        body.lift = g.ground.height(body.at.x, body.at.y);
        g.penguins.push(Pen { body, plan: PPlan::Mill { to: Vec2::new(b.x + 0.3, b.y + 0.2) }, age: 0.0, stay: 1e9, away: 0.0, linger: true, anchor: Vec2::new(0.0, 0.0), still: 0.0 });
        let (dt, mut t) = (1.0 / 30.0, 0.1f32);
        while t < 25.0 && matches!(g.penguins[0].plan, PPlan::Mill { .. }) { t += dt; g.update(t, dt); g.deer.all.clear(); }
        assert!(!matches!(g.penguins[0].plan, PPlan::Mill { .. }), "marching at the warmth's edge for 25 s: at {:?}", g.penguins[0].body.at);
        assert!(g.penguins[0].body.at.sub(b).len() > 2.0, "and never into the fire's warmth");
    }

    #[test]
    fn a_pine_brushed_past_sways_away_and_swings_back() {
        let mut g = Green::new(16.0 / 9.0, 104);
        g.set_prefs(&Prefs { crowd: 0, pan: 0.0, ..Default::default() });
        g.update(0.1, 0.1);
        let k = g.grove.pines.iter().position(|p| p.up).expect("a standing pine");
        let (x, z) = (g.grove.pines[k].x, g.grove.pines[k].z);
        // a deer trots past just left of its trunk, left to right
        let deg = std::f32::consts::PI / 180.0;
        let mut peak = 0.0f32;
        let mut back = false;
        let dt = 1.0 / 30.0;
        for f in 0..90 {
            g.brush_prev.insert(3 << 60 | 77, Vec2::new(x - 0.3 + 0.03 * f as f32, z));
            if f == 10 { g.grove.pines[k].brush(2.0 * deg, 1.0); }
            g.grove.update(&g.cam, g.aspect, &g.ground, dt);
            peak = peak.max(g.grove.pines[k].rock);
            if peak > 0.0 && g.grove.pines[k].rock < 0.0 { back = true; }
        }
        assert!(peak > 1.3 * deg && peak < 2.6 * deg, "about two degrees for a deer: {:.2} deg", peak / deg);
        assert!(back, "it swings back past upright");
        assert!(g.grove.pines[k].rock.abs() < 0.3 * deg, "and settles");
        // and the green's own sweep finds a mover by a trunk
        g.grove.pines[k].rock = 0.0; g.grove.pines[k].rock_vel = 0.0;
        for _ in 0..40 { g.grove.update(&g.cam, g.aspect, &g.ground, dt); }
        g.brush_prev.clear();
        let mut body = Penguin::new(901, Vec2::new(x - 0.1, z), &mut g.rng);
        body.lift = 0.0;
        g.penguins.push(Pen { body, plan: PPlan::Loiter { until: 1e9 }, age: 0.0, stay: 1e9, away: 0.0, linger: false, anchor: Vec2::new(0.0, 0.0), still: 0.0 });
        g.brush_pines(dt);
        g.penguins.last_mut().unwrap().body.at = Vec2::new(x - 0.05, z);
        g.brush_pines(dt);
        assert!(g.grove.pines[k].rock_vel > 0.0, "a penguin moving by its trunk rocks it away");
    }

    #[test]
    fn a_head_dropped_mid_show_melts() {
        // the user's head "never to melt" (session 3): a deer through the performer mid-soliloquy
        let (mut g, mut t) = stage_yorick(16.0 / 9.0);
        let dt = 1.0 / 30.0;
        while t < 20.0 && g.tally.yoricks == 0 { t += dt; g.update(t, dt); }
        assert_eq!(g.tally.yoricks, 1);
        for _ in 0..30 { t += dt; g.update(t, dt); }
        assert!(g.bears.rollers.iter().any(|r| r.held.is_some()), "the head is in hand");
        // the show's cut short: the actor's knocked off its plan
        for e in g.elves.iter_mut() { if matches!(e.plan, Plan::Yorick { .. }) { e.plan = Plan::Idle { until: t + 30.0 }; } }
        let t0 = t;
        while t < t0 + 4.0 { t += dt; g.update(t, dt); }
        assert!(g.bears.rollers.iter().all(|r| !r.head), "the dropped head melted away: {:?}", g.bears.rollers.iter().map(|r| (r.held.is_some(), r.age)).collect::<Vec<_>>());
        assert!(g.tally.heads_dropped >= 1);
    }

    #[test]
    fn an_elf_drags_a_skirt_like_a_rug_under_a_pine() {
        // roadmap: a settled skirt in open snow, a skirtless pine near, free
        // elves about: before long one drags the skirt over and lays it centred
        // under the pine
        let mut g = Green::new(16.0 / 9.0, 104);
        g.set_prefs(&Prefs { crowd: 4, pan: 0.0, ..Default::default() });
        g.update(0.1, 0.1);
        g.next_gang = 1e9; g.deer.all.clear(); g.gifts.next = 1e9; g.gifts.next_offer = 1e9; g.bears.next_entry = 1e9;
        let cx = g.cam.x;
        let pine = g.grove.pines.iter().filter(|p| p.up && p.z > 2.5 && p.z < 5.0).min_by(|a, b| (a.x - cx).abs().total_cmp(&(b.x - cx).abs())).map(|p| (p.id, Vec2::new(p.x, p.z))).unwrap();
        let skirt = g.skirt_for_test(Vec2::new(pine.1.x + 2.5, pine.1.y - 0.6), 30.0);
        for (j, e) in g.elves.iter_mut().enumerate() { e.p.at = Vec2::new(pine.1.x + 1.5 + 0.4 * j as f32, pine.1.y - 1.0); e.plan = Plan::Wander { to: e.p.at }; }
        let (dt, mut t) = (1.0 / 30.0, 0.1f32);
        while t < 300.0 && g.tally.rugs == 0 { t += dt; g.update(t, dt); g.deer.all.clear(); }
        let s = g.bears.skirts.iter().find(|s| s.id == skirt).expect("the skirt's still here");
        assert_eq!(s.covered, Some(pine.0), "laid under the pine in {t:.0} s");
        assert!(s.at.sub(pine.1).len() < 0.01, "centred on its foot");
    }

    #[test] #[ignore]
    fn mirror_rug_and_scarf() {
        // stills: an elf dragging a skirt like a rug; the laid tree skirt with elves
        // in front of, on and behind it (the layering); a bear walking away at three-
        // quarters in a scarf (the tails hang from its band)
        use green_bear::UPlan;
        let a = 1280.0 / 720.0;
        let save = |g: &Green, t: f32, name: &str| {
            let mut geo = VertexBuffers::new();
            g.draw(t, a, &mut geo);
            crate::mirror::save_png(&format!("/home/claude/out/{name}.png"), &crate::mirror::raster(&geo, 1280, 720, 2, crate::gpu::CLEAR_RGB), 1280, 720).unwrap();
        };
        let mut g = Green::new(a, 104);
        g.set_prefs(&Prefs { crowd: 10, pan: 0.0, ..Default::default() });
        g.update(0.1, 0.1);
        g.next_gang = 1e9; g.deer.all.clear(); g.gifts.next = 1e9; g.gifts.next_offer = 1e9; g.bears.next_entry = 1e9;
        let cx = g.cam.x;
        let pine = g.grove.pines.iter().filter(|p| p.up && p.z > 2.5 && p.z < 5.5).min_by(|a, b| (a.x - cx).abs().total_cmp(&(b.x - cx).abs())).map(|p| (p.id, Vec2::new(p.x, p.z))).unwrap();
        g.skirt_for_test(Vec2::new(pine.1.x + 2.5, pine.1.y - 0.6), 30.0);
        for (j, e) in g.elves.iter_mut().enumerate() { e.p.at = Vec2::new(pine.1.x + 1.5 + 0.4 * j as f32, pine.1.y - 1.0); e.plan = Plan::Wander { to: e.p.at }; }
        let (dt, mut t) = (1.0 / 30.0, 0.1f32);
        while t < 300.0 && !g.elves.iter().any(|e| matches!(e.plan, Plan::Rug { grip: true, .. })) { t += dt; g.update(t, dt); g.deer.all.clear(); }
        for _ in 0..25 { t += dt; g.update(t, dt); }
        save(&g, t, "rug_drag");
        while t < 400.0 && g.tally.rugs == 0 { t += dt; g.update(t, dt); g.deer.all.clear(); }
        // elves in front of, on and behind the laid skirt
        let spots = [Vec2::new(pine.1.x - 0.35, pine.1.y - 0.15), Vec2::new(pine.1.x + 0.3, pine.1.y + 0.12), Vec2::new(pine.1.x + 0.7, pine.1.y - 0.6), Vec2::new(pine.1.x - 0.8, pine.1.y + 0.5)];
        for (j, e) in g.elves.iter_mut().enumerate() { e.p.at = if j < 4 { spots[j] } else { Vec2::new(cx - 6.0 + 0.5 * j as f32, 7.0) }; e.plan = Plan::Idle { until: 1e9 }; }
        for _ in 0..10 { t += dt; g.update(t, dt); }
        save(&g, t, "tree_skirt_layers");
        // a bear walking away, three-quarters, in a scarf
        let scarf = (0..g.elves.len()).find_map(|j| g.elves[j].p.worn.take(Place::Neck)).or_else(|| g.bears.roster.iter_mut().find_map(|k| k.worn.take(Place::Neck))).expect("a scarf somewhere");
        g.bear_here_for_test(Vec2::new(cx - 2.5, 2.2), UPlan::Wander { to: Vec2::new(cx - 0.2, 9.0) }, true);
        let _ = g.bears.all[0].body.worn.put_on(scarf);
        for _ in 0..80 { t += dt; g.update(t, dt); }
        save(&g, t, "bear_scarf_walking_away");
    }

    #[test] #[ignore]
    fn mirror_scratch_rock() {
        // stills: a bear scratching its back on a decorated pine, at each end of the pine's rock
        use green_bear::UPlan;
        let a = 1280.0 / 720.0;
        let mut g = Green::new(a, 104);
        g.set_prefs(&Prefs { crowd: 3, pan: 0.0, ..Default::default() });
        g.update(0.1, 0.1);
        g.next_gang = 1e9; g.deer.all.clear(); g.gifts.next = 1e9; g.gifts.next_offer = 1e9; g.bears.next_entry = 1e9;
        let cx = g.cam.x;
        for e in g.elves.iter_mut() { e.p.at = Vec2::new(cx - 6.0, 7.0); e.plan = Plan::Idle { until: 1e9 }; }
        let pine = g.grove.pines.iter().filter(|p| p.up && p.z > 2.5 && p.z < 5.5).min_by(|a, b| (a.x - cx).abs().total_cmp(&(b.x - cx).abs())).map(|p| p.id).unwrap();
        let pi = g.grove.pines.iter().position(|p| p.id == pine).unwrap();
        { let p = &mut g.grove.pines[pi]; for s in 0..p.deco.len() { if s % 2 == 0 { p.deco[s] = Some(crate::pine::Bauble { color: [0.55, 0.1, 0.08], at: Vec2::new(0.0, 0.0) }); } } }
        let pat = Vec2::new(g.grove.pines[pi].x, g.grove.pines[pi].z);
        g.bear_here_for_test(Vec2::new(pat.x + 1.0, pat.y - 0.6), UPlan::Scratch { tree: pine, since: None }, true);
        let (dt, mut t) = (1.0 / 30.0, 0.1f32);
        while t < 40.0 && !matches!(g.bears.all.first().map(|u| u.plan), Some(UPlan::Scratch { since: Some(_), .. })) { t += dt; g.update(t, dt); }
        let mut shots = Vec::new();
        for (want, name) in [(1.0f32, "scratch_rock_left"), (-1.0, "scratch_rock_right")] {
            let t0 = t;
            while t < t0 + 3.0 && !(g.grove.pines[pi].rock * want > 0.075) { t += dt; g.update(t, dt); }
            let mut geo = VertexBuffers::new();
            g.draw(t, a, &mut geo);
            let img = crate::mirror::raster(&geo, 1280, 720, 2, crate::gpu::CLEAR_RGB);
            crate::mirror::save_png(&format!("/home/claude/out/{name}.png"), &img, 1280, 720).unwrap();
            shots.push(g.grove.pines[pi].rock);
        }
        eprintln!("ROCK {:?}", shots);
    }

    #[test]
    fn no_bear_freezes_at_the_user_s_settings() {
        // roadmap: the user's frozen Tinsel (three times, a wide zoom-out, a bigger
        // crowd). Per seed (SWEEP_SEED) and zoom (SWEEP_ZOOM): 30 minutes; any bear
        // not moving for 30 s in a plan that should move (not sitting, cloaked,
        // eating, mauling, scratching, building, smooching, far off) fails it.
        use green_bear::UPlan;
        // (by default, the four that froze before the fix: a bear stuck at a fire's edge short of a box, a pine, a snow-bear)
        let cases: Vec<(u64, f32)> = match (std::env::var("SWEEP_SEED").ok().and_then(|v| v.parse().ok()), std::env::var("SWEEP_ZOOM").ok().and_then(|v| v.parse().ok())) {
            (Some(seed), Some(zoom)) => vec![(seed, zoom)],
            _ => vec![(2, 0.45), (4, 0.45), (3, 0.6), (4, 0.6)],
        };
        for (seed, zoom) in cases {
        let mut g = Green::new(16.0 / 9.0, seed);
        g.set_prefs(&Prefs { crowd: 12, zoom, ..Default::default() });
        let dt = 1.0 / 30.0;
        let mut t = 0.0f32;
        let mut still: std::collections::HashMap<u64, (Vec2, f32)> = std::collections::HashMap::new();
        let mut worst = (0.0f32, String::new());
        while t < 1800.0 {
            t += dt; g.update(t, dt);
            for u in &g.bears.all {
                let should_move = !u.body.far && matches!(u.plan, UPlan::Wander { .. } | UPlan::Enter { .. } | UPlan::Down { .. } | UPlan::Leave { .. } | UPlan::Up { .. } | UPlan::Hunt { .. } | UPlan::Food { since: None, .. } | UPlan::Scratch { since: None, .. } | UPlan::Build { since: None, .. });
                let e = still.entry(u.body.id).or_insert((u.body.at, 0.0));
                if should_move && u.body.at.sub(e.0).len() < 0.02 { e.1 += dt; if e.1 > worst.0 { worst = (e.1, format!("{:?} at {:?}, t {:.0}", u.plan, u.body.at, t)); } } else { *e = (u.body.at, 0.0); }
            }
        }
        eprintln!("SWEEP seed {seed} zoom {zoom}: longest still {:.1} s ({}); unstuck bears {} elves {}, gave up {}, recalled {}, coal {} stoked {}", worst.0, worst.1, g.tally.bears_unstuck, g.tally.unstuck, g.tally.gave_up, g.tally.recalled, g.tally.coal, g.tally.stoked);
        assert!(worst.0 < 30.0, "frozen: {:?}", worst);
        }
    }

    #[cfg(test)]
    fn stage_yorick(a: f32) -> (Green, f32) {
        // a quiet green: a snow-bear centre stage, elves about it, a bear sitting near; its head knocked off (and wanted)
        use green_bear::UPlan;
        let mut g = Green::new(a, 104);
        g.set_prefs(&Prefs { crowd: 5, pan: 0.0, ..Default::default() });
        g.barrels.all.clear();
        g.update(0.1, 0.1);
        g.next_gang = 1e9; g.deer.all.clear(); g.gifts.next = 1e9; g.gifts.next_offer = 1e9; g.bears.next_entry = 1e9;
        let cx = g.cam.x;
        g.snowbear_for_test(Vec2::new(cx, 3.2), 1.0);
        let spots = [Vec2::new(cx + 1.2, 3.0), Vec2::new(cx - 1.6, 3.6), Vec2::new(cx + 2.4, 3.9), Vec2::new(cx - 2.6, 2.7), Vec2::new(cx + 0.4, 4.6)];
        for (j, e) in g.elves.iter_mut().enumerate() { e.p.at = spots[j % 5]; e.plan = Plan::Idle { until: 1e9 }; e.fading_in = false; e.p.fade = 1.0; e.p.thin = 1.0; }
        for e in g.elves.iter_mut() { e.plan = Plan::Wander { to: e.p.at }; }
        g.bear_here_for_test(Vec2::new(cx + 3.4, 2.6), UPlan::Sit { until: 1e9 }, true);
        g.knock_for_yorick_test(0);
        (g, 0.1)
    }

    #[test]
    fn poor_yorick_is_performed_watched_wept_over_and_applauded() {
        use green_bear::{UPlan, SOLILOQUY, APPLAUSE, BOW};
        let (mut g, mut t) = stage_yorick(16.0 / 9.0);
        let dt = 1.0 / 30.0;
        while t < 20.0 && g.tally.yoricks == 0 { t += dt; g.update(t, dt); }
        assert_eq!(g.tally.yoricks, 1, "an elf picked the head up");
        let actor = g.elves.iter().find(|e| matches!(e.plan, Plan::Yorick { .. })).map(|e| e.id).unwrap();
        let audience = g.elves.iter().filter(|e| matches!(e.plan, Plan::Audience { actor: a } if a == actor)).count();
        assert!(audience >= 1, "someone stopped to watch");
        assert!(matches!(g.bears.all[0].plan, UPlan::Watch { .. }), "the bear sat to watch: {:?}", g.bears.all[0].plan);
        let t0 = t;
        let mut clapped = (false, false);
        let mut wept = 0.0f32;
        while t < t0 + SOLILOQUY + APPLAUSE + BOW + 1.0 {
            t += dt; g.update(t, dt);
            wept = wept.max(g.bears.all[0].body.tears);
            if g.bears.all[0].body.clap > 0.5 { clapped.0 = true; }
            if let Some(e) = g.elves.iter().find(|e| e.id == actor) { if t - t0 < SOLILOQUY - 1.0 { assert!(e.talking, "the soliloquy is spoken"); } }
            if t - t0 > SOLILOQUY + 0.5 && t - t0 < SOLILOQUY + APPLAUSE { clapped.1 |= g.elves.iter().any(|e| matches!(e.plan, Plan::Audience { .. })); }
        }
        assert!(wept > 0.9, "the bear wept");
        assert!(clapped.0 && clapped.1, "applause, bear and elves: {clapped:?}");
        assert!(g.bears.rollers.iter().all(|r| r.held.is_none()), "the head melted in its hand");
        assert!(!g.elves.iter().any(|e| matches!(e.plan, Plan::Yorick { .. } | Plan::Audience { .. })), "everyone back to their day");
        assert!(!matches!(g.bears.all[0].plan, UPlan::Watch { .. }), "the bear too (hungry or not)");
    }

    #[test] #[ignore]
    fn mirror_yorick() {
        // stills: the soliloquy (the head held out, the audience rapt, the bear weeping), the applause, the bow
        use green_bear::{SOLILOQUY, APPLAUSE};
        let a = 1280.0 / 720.0;
        let save = |g: &Green, t: f32, name: &str| {
            let mut geo = VertexBuffers::new();
            g.draw(t, a, &mut geo);
            crate::mirror::save_png(&format!("/home/claude/out/{name}.png"), &crate::mirror::raster(&geo, 1280, 720, 2, crate::gpu::CLEAR_RGB), 1280, 720).unwrap();
        };
        let (mut g, mut t) = stage_yorick(a);
        let dt = 1.0 / 30.0;
        while t < 20.0 && g.tally.yoricks == 0 { t += dt; g.update(t, dt); }
        let t0 = t;
        while t < t0 + 6.0 { t += dt; g.update(t, dt); }
        save(&g, t, "yorick_soliloquy");
        while t < t0 + SOLILOQUY + 1.2 { t += dt; g.update(t, dt); }
        save(&g, t, "yorick_applause");
        while t < t0 + SOLILOQUY + APPLAUSE + 1.1 { t += dt; g.update(t, dt); }
        save(&g, t, "yorick_bow");
    }

    #[test] #[ignore]
    fn mirror_sky() {
        // stills: the night over the green: the zodiac on the horizon, tonight's (test date's) full moon,
        // the aurora and its wash on the snow, clouds with silver linings; at a few moments as the sky wheels
        let a = 1280.0 / 720.0;
        let save = |g: &Green, t: f32, name: &str| {
            let mut geo = VertexBuffers::new();
            g.draw(t, a, &mut geo);
            crate::mirror::save_png(&format!("/home/claude/out/{name}.png"), &crate::mirror::raster(&geo, 1280, 720, 2, crate::gpu::CLEAR_RGB), 1280, 720).unwrap();
        };
        let mut g = Green::new(a, 104);
        g.set_prefs(&Prefs { crowd: 8, zoom: 0.6, ..Default::default() });
        let (dt, mut t) = (1.0 / 30.0, 0.0f32);
        for (until, name) in [(30.0f32, "sky_a"), (330.0, "sky_b"), (900.0, "sky_c")] {
            while t < until { t += dt; g.update(t, dt); }
            save(&g, t, name);
        }
    }

    #[test] #[ignore]
    fn mirror_storm() {
        // stills: thirty minutes of the aurora over the green; the moment it lights the land most, and a quiet one;
        // the storm's tempo logged a minute at a time
        let a = 1280.0 / 720.0;
        let save = |g: &Green, t: f32, name: &str| {
            let mut geo = VertexBuffers::new();
            g.draw(t, a, &mut geo);
            crate::mirror::save_png(&format!("/home/claude/out/{name}.png"), &crate::mirror::raster(&geo, 1280, 720, 2, crate::gpu::CLEAR_RGB), 1280, 720).unwrap();
        };
        let mut g = Green::new(a, 104);
        g.set_prefs(&Prefs { crowd: 8, zoom: 0.6, strings: std::env::var("MIRROR_STRINGS").is_ok(), ..Default::default() });
        let (dt, mut t) = (1.0 / 30.0, 0.0f32);
        let (mut best, mut best_t) = (0.0f32, 0.0f32);
        let mut best_pink = (0.0f32, 0.0f32);
        let mut tempos = Vec::new();
        while t < 1800.0 {
            t += dt; g.update(t, dt);
            if (t % 60.0) < dt { tempos.push(format!("{:.2}", g.sky.borrow().tempo())); }
            if (t % 5.0) < dt {
                let l = g.sky.borrow().light(horizon(t), a);
                let on: f32 = l.aurora.iter().map(|(x, _, c)| if x.abs() < a { c[0].max(c[1]).max(c[2]) } else { 0.0 }).sum();
                if on > best { best = on; best_t = t; }
                let pink: f32 = l.aurora.iter().map(|(x, _, c)| if x.abs() < a && c[0] > c[1] { c[0] } else { 0.0 }).sum();
                if pink > best_pink.0 { best_pink = (pink, t); }
            }
        }
        eprintln!("STORM tempo a minute at a time: {}", tempos.join(" "));
        eprintln!("STORM brightest at {best_t:.0} s ({best:.2})");
        let mut g = Green::new(a, 104);
        g.set_prefs(&Prefs { crowd: 8, zoom: 0.6, strings: std::env::var("MIRROR_STRINGS").is_ok(), ..Default::default() });
        let mut t = 0.0f32;
        while t < best_t { t += dt; g.update(t, dt); }
        save(&g, t, "storm_bright");
        while t < best_t + 20.0 { t += dt; g.update(t, dt); }
        save(&g, t, "storm_bright_20s_later");
        eprintln!("STORM pinkest at {:.0} s ({:.2})", best_pink.1, best_pink.0);
        while t < best_pink.1 { t += dt; g.update(t, dt); }
        save(&g, t, "storm_pink");
    }

    #[test] #[ignore]
    fn frame_cost() {
        // a busy green, 10 crowd: the CPU cost of a frame (update + building the geometry), averaged
        let mut g = Green::new(16.0 / 9.0, 21);
        g.set_prefs(&Prefs { crowd: 10, ..Default::default() });
        let dt = 1.0 / 60.0;
        let mut t = 0.0f32;
        while t < 600.0 { t += dt; g.update(t, dt); }
        let n = 3000;
        let t0 = std::time::Instant::now();
        let mut verts = 0usize;
        for _ in 0..n {
            t += dt; g.update(t, dt);
            let mut geo = VertexBuffers::new();
            g.draw(t, 16.0 / 9.0, &mut geo);
            verts += geo.vertices.len();
        }
        let ms = t0.elapsed().as_secs_f64() * 1000.0 / n as f64;
        eprintln!("FRAME {:.3} ms ({} vertices a frame)", ms, verts / n);
    }

    #[test] #[ignore]
    fn mirror_bear_leftovers() {
        // stills: a pine topped with a bear's hat and draped in its scarf, a pink-
        // pawed bear sitting by; an elf hauling a flattened pine to a fire; the
        // pine sinking into the barrel
        use green_bear::UPlan;
        let a = 1280.0 / 720.0;
        let save = |g: &Green, t: f32, name: &str| {
            let mut geo = VertexBuffers::new();
            g.draw(t, a, &mut geo);
            crate::mirror::save_png(&format!("/home/claude/out/{name}.png"), &crate::mirror::raster(&geo, 1280, 720, 2, crate::gpu::CLEAR_RGB), 1280, 720).unwrap();
        };
        let mut g = Green::new(a, 104);
        g.set_prefs(&Prefs { crowd: 5, pan: 0.0, ..Default::default() });
        g.update(0.1, 0.1);
        g.next_gang = 1e9; g.deer.all.clear(); g.gifts.next = 1e9; g.gifts.next_offer = 1e9; g.bears.next_entry = 1e9;
        let cx = g.cam.x;
        let (dt, mut t) = (1.0 / 30.0, 0.1f32);
        let pine = g.grove.pines.iter().filter(|p| p.up && p.z > 2.5 && p.z < 5.0).min_by(|a, b| (a.x - cx).abs().total_cmp(&(b.x - cx).abs())).map(|p| p.id).unwrap();
        let hat = (0..g.elves.len()).find_map(|j| g.elves[j].p.worn.take(Place::Head)).unwrap();
        let scarf = (0..g.elves.len()).find_map(|j| g.elves[j].p.worn.take(Place::Neck)).unwrap();
        let pi = g.grove.pines.iter().position(|p| p.id == pine).unwrap();
        { let p = &mut g.grove.pines[pi]; p.star = None; p.odd_star = false; p.topper = Some(hat); p.garlands.push(crate::pine::Garland { scarf, ly: 0.42, tilt: 0.2, wanted: false }); }
        let pat = Vec2::new(g.grove.pines[pi].x, g.grove.pines[pi].z);
        g.bear_here_for_test(Vec2::new(pat.x + 1.6, pat.y - 0.9), UPlan::Sit { until: 1e9 }, true);
        g.bears.all[0].body.pads = crate::bear::PAD_PINK;
        g.bears.all[0].body.yaw = 0.0;
        g.bears.all[0].body.stance = crate::bear::Stance::Sitting;
        g.bears.all[0].body.snap_pose();
        for e in g.elves.iter_mut() { e.p.at = Vec2::new(cx - 5.0, 6.0); e.plan = Plan::Idle { until: 1e9 }; }
        for _ in 0..40 { t += dt; g.update(t, dt); }
        save(&g, t, "bear_hat_topper");
        // a fire-side pine, flattened and hauled (on a green with a fire in view)
        let mut found = None;
        for seed in [104u64, 3, 5, 7, 9, 11, 21, 33, 42, 57, 64, 77, 88, 99] {
            let mut h = Green::new(a, seed);
            h.set_prefs(&Prefs { crowd: 5, pan: 0.0, ..Default::default() });
            h.update(0.1, 0.1);
            let hx = h.cam.x;
            let f = h.grove.pines.iter().filter(|p| p.up && (p.x - hx).abs() < 0.6 * h.cam.half_width_at(p.z, a) && p.z < 7.0)
                .filter_map(|p| h.barrels.all.iter().filter(|b| (b.x - hx).abs() < 0.6 * h.cam.half_width_at(b.z, a)).map(|b| Vec2::new(b.x, b.z).sub(Vec2::new(p.x, p.z)).len()).find(|d| *d > 2.0 && *d < 5.0).map(|_| p.id)).next();
            if let Some(f) = f { found = Some((h, f)); break; }
        }
        let (h, fireside) = found.expect("a green with a fire in view");
        g = h;
        g.next_gang = 1e9; g.deer.all.clear(); g.gifts.next = 1e9; g.gifts.next_offer = 1e9; g.bears.next_entry = 1e9;
        let pi = g.grove.pines.iter().position(|p| p.id == fireside).unwrap();
        g.flatten_pine(pi, -1.0);
        g.popping_for_test(fireside, 0.0);
        let pat = Vec2::new(g.grove.pines[pi].x, g.grove.pines[pi].z);
        for (j, e) in g.elves.iter_mut().enumerate() { e.p.at = Vec2::new(pat.x + 1.0 + 0.4 * j as f32, pat.y.max(Z_NEAR + 0.2)); e.plan = Plan::Wander { to: e.p.at }; }
        let t0 = t;
        while t < t0 + 300.0 && !g.elves.iter().any(|e| matches!(e.plan, Plan::Haul { grip: true, .. })) { t += dt; g.update(t, dt); }
        for _ in 0..40 { t += dt; g.update(t, dt); }
        save(&g, t, "elf_hauls_pine");
        let hauler = g.elves.iter().find(|e| matches!(e.plan, Plan::Haul { grip: true, .. })).map(|e| e.id);
        while t < t0 + 400.0 && g.tally.hauled == 0 { t += dt; g.update(t, dt); }
        for _ in 0..90 { t += dt; g.update(t, dt); }
        save(&g, t, "elf_winded");
        // (staged: sent for a walk 20 s into its minute, so the still catches the stoop)
        while t < t2_start(&g, hauler) { t += dt; g.update(t, dt); }
        if let Some(e) = hauler.and_then(|h| g.elves.iter_mut().find(|e| e.id == h)) { e.plan = Plan::Wander { to: Vec2::new(e.p.at.x - 3.0, e.p.at.y + 0.6) }; e.carry = None; }
        for _ in 0..40 { t += dt; g.update(t, dt); }
        save(&g, t, "elf_stooped");
        while t < t0 + 400.0 && !g.grove.pines.iter().any(|p| p.burn.is_some_and(|b| b.1 > 0.3)) { t += dt; g.update(t, dt); }
        save(&g, t, "pine_burning");
    }

    #[test]
    fn a_headless_snow_bear_is_scattered_into_snowballs() {
        // (user, session 3: "beheaded snow bears linger a bit too long") its head
        // off, an elf stands in it: nothing for SCATTER_AFTER; then the two body
        // balls roll off like kicked baubles, pack down to snowballs, and leave
        // them in a pile to throw
        let a = 16.0 / 9.0;
        let mut g = Green::new(a, 104);
        g.set_prefs(&Prefs { crowd: 3, pan: 0.0, ..Default::default() });
        g.barrels.all.clear();
        g.update(0.1, 0.1);
        g.next_gang = 1e9; g.deer.all.clear(); g.penguins.clear(); g.gifts.next = 1e9; g.gifts.next_offer = 1e9;
        g.bears.all.clear(); g.bears.next_entry = 1e9;
        let p = Vec2::new(g.cam.x + 0.5, 3.2);
        for j in 0..g.elves.len() { g.elves[j].p.at = Vec2::new(g.cam.x - 3.0 + 0.8 * j as f32, 6.0); g.elves[j].plan = Plan::Idle { until: 1e9 }; }
        let id = g.snowbear_for_test(p, 1.0);
        let k = g.bears.snowbears.iter().position(|s| s.id == id).unwrap();
        g.knock_snowbear(k, 1.0, None);
        g.bears.rollers.retain(|r| !r.head); // no Yorick in this one
        let piles_before = g.snowballs.piles.iter().map(|q| q.balls as u32).sum::<u32>();
        let (dt, mut t) = (1.0 / 30.0, 0.2f32);
        let t0 = t;
        let stand = |g: &mut Green| { g.elves[0].p.at = p; g.elves[0].plan = Plan::Idle { until: 1e9 }; };
        while t < t0 + green_bear::SCATTER_AFTER - 0.5 { t += dt; stand(&mut g); g.update(t, dt); }
        assert!(g.bears.snowbears.iter().any(|s| s.id == id), "still standing in its first seconds headless");
        while t < t0 + green_bear::SCATTER_AFTER + 1.0 { t += dt; stand(&mut g); g.update(t, dt); }
        assert!(!g.bears.snowbears.iter().any(|s| s.id == id), "scattered once it's had its moment");
        assert_eq!(g.tally.snowbears_scattered, 1);
        assert_eq!(g.bears.rollers.iter().filter(|r| r.leftover).count(), 2, "its two body balls, rolling");
        assert!(g.bears.rollers.iter().filter(|r| r.leftover).all(|r| r.at.sub(p).len() > 0.5), "kicked well off");
        g.elves[0].p.at = Vec2::new(g.cam.x - 3.0, 6.0);
        let mut sizes: Vec<(u8, f32)> = Vec::new();
        while t < t0 + green_bear::SCATTER_AFTER + 12.0 {
            t += dt; g.update(t, dt);
            for (_, r, n) in g.leftovers_for_test() { match sizes.iter_mut().find(|s| s.0 == n) { Some(s) => s.1 = r, None => sizes.push((n, r)) } }
        }
        assert_eq!(g.bears.rollers.iter().filter(|r| r.leftover).count(), 0, "come to rest");
        // they pack down to about a pile's size (the base's three bigger than the body's two), not a single snowball
        sizes.sort_by_key(|s| s.0);
        assert_eq!(sizes.iter().map(|s| s.0).collect::<Vec<_>>(), vec![2, 3], "a base of three and a body of two");
        assert!(sizes[0].1 > 1.8 * crate::snowball::BALL_R && sizes[1].1 > sizes[0].1, "pile-sized at the end: {sizes:?}");
        let piles_after = g.snowballs.piles.iter().map(|q| q.balls as u32).sum::<u32>();
        assert!(piles_after >= piles_before + 5, "left as five snowballs to throw ({piles_before} -> {piles_after})");
    }

    #[test] #[ignore]
    fn mirror_snow_bears() {
        // stills: the bear building a snow friend; a cloaked bear among snow-bears
        // (spot the live one); a headless snow-bear with its parts rolling away;
        // smoochy bears
        use green_bear::UPlan;
        let a = 1280.0 / 720.0;
        let save = |g: &Green, t: f32, name: &str| {
            let mut geo = VertexBuffers::new();
            g.draw(t, a, &mut geo);
            crate::mirror::save_png(&format!("/home/claude/out/{name}.png"), &crate::mirror::raster(&geo, 1280, 720, 2, crate::gpu::CLEAR_RGB), 1280, 720).unwrap();
        };
        let mut g = Green::new(a, 104);
        g.set_prefs(&Prefs { crowd: 5, pan: 0.0, ..Default::default() });
        g.barrels.all.clear();
        g.update(0.1, 0.1);
        g.next_gang = 1e9; g.deer.all.clear(); g.gifts.next = 1e9; g.gifts.next_offer = 1e9;
        let cx = g.cam.x;
        for j in 0..g.elves.len() { g.elves[j].p.at = Vec2::new(cx - 4.5 + 0.9 * j as f32, 6.0); g.elves[j].plan = Plan::Idle { until: 1e9 }; g.elves[j].fading_in = false; g.elves[j].p.fade = 1.0; g.elves[j].p.thin = 1.0; }
        let (dt, mut t) = (1.0 / 30.0, 0.1f32);
        g.snowbear_for_test(Vec2::new(cx - 2.5, 3.0), 1.0);
        let id = g.snowbear_for_test(Vec2::new(cx + 0.6, 3.4), 0.0);
        g.bear_here_for_test(Vec2::new(cx + 2.0, 3.4), UPlan::Build { snow: id, since: None }, true);
        while t < 40.0 && g.bears.snowbears.iter().any(|s| s.id == id && s.built < 0.6) { t += dt; g.update(t, dt); }
        save(&g, t, "snowbear_building");
        while t < 60.0 && g.bears.snowbears.iter().any(|s| s.id == id && s.built < 1.0) { t += dt; g.update(t, dt); }
        // spot the bear: it slips round to sit back-to-us among its snow friends
        g.bears.all.clear();
        g.snowbear_for_test(Vec2::new(cx + 2.6, 2.8), 1.0);
        g.cloak_for_test(Vec2::new(cx - 0.9, 2.6));
        for _ in 0..60 { t += dt; g.update(t, dt); }
        save(&g, t, "snowbear_spot_the_bear");
        // a deer through one: head, ears and tail rolling away
        g.bears.all.clear();
        g.deer_spawn_for_test(1.0, 3.4);
        let heads = g.tally.heads_knocked;
        while t < 120.0 && g.tally.heads_knocked == heads { t += dt; g.update(t, dt); }
        for _ in 0..25 { t += dt; g.update(t, dt); }
        save(&g, t, "snowbear_headless");
        // then an elf through it, once it's had its moment: the body balls off like kicked baubles, packing down to snowballs
        if let Some(s) = g.bears.snowbears.iter().find(|s| !s.head_on).map(|s| s.at) {
            g.deer.all.clear();
            for _ in 0..((green_bear::SCATTER_AFTER * 30.0) as usize) { t += dt; g.update(t, dt); }
            g.elves[0].p.at = s.add(Vec2::new(-0.3, 0.0));
            g.elves[0].plan = Plan::Idle { until: 1e9 };
            for _ in 0..3 { t += dt; g.elves[0].p.at = s; g.update(t, dt); }
            for _ in 0..12 { t += dt; g.update(t, dt); }
            save(&g, t, "snowbear_scatter");
            for _ in 0..150 { t += dt; g.update(t, dt); }
            save(&g, t, "snowbear_scatter_end");
        }
        // smoochy bears
        g.deer.all.clear();
        for _ in 0..200 { t += dt; g.update(t, dt); }
        g.bears.snowbears.retain(|s| s.head_on);
        let sb = g.bears.snowbears.iter().min_by(|a, b| (a.at.x - cx).abs().total_cmp(&(b.at.x - cx).abs())).map(|s| s.at).unwrap();
        g.bear_here_for_test(Vec2::new(sb.x - 2.0, sb.y - 0.2), UPlan::Sit { until: 1e9 }, true);
        if let Some(k) = g.bears.snowbears.iter().position(|s| s.at == sb) { g.wake_snowbear_for_test(k); }
        for _ in 0..(30 * 12) { t += dt; g.update(t, dt); }
        save(&g, t, "bears_smooching");
    }

    #[test] #[ignore]
    fn mirror_bear_moments() {
        // the bear: mauling (its back to us, the skirt spreading), scratching its back on a
        // decorated pine, and far off on the ridges
        use green_bear::UPlan;
        let a = 1280.0 / 720.0;
        let save = |g: &Green, t: f32, name: &str| {
            let mut geo = VertexBuffers::new();
            g.draw(t, a, &mut geo);
            crate::mirror::save_png(&format!("/home/claude/out/{name}.png"), &crate::mirror::raster(&geo, 1280, 720, 2, crate::gpu::CLEAR_RGB), 1280, 720).unwrap();
        };
        let mut g = Green::new(a, 104);
        g.set_prefs(&Prefs { crowd: 6, pan: 0.0, ..Default::default() });
        g.barrels.all.clear();
        g.update(0.1, 0.1);
        g.next_gang = 1e9; g.deer.all.clear(); g.gifts.next = 1e9;
        let cx = g.cam.x;
        for j in 0..g.elves.len() { g.elves[j].p.at = Vec2::new(cx - 3.0 + 1.2 * j as f32, 4.2); g.elves[j].plan = Plan::Idle { until: 1e9 }; g.elves[j].fading_in = false; g.elves[j].p.fade = 1.0; g.elves[j].p.thin = 1.0; }
        g.elves[2].p.at = Vec2::new(cx, 3.2);
        let victim = g.elves[2].id;
        g.bear_here_for_test(Vec2::new(cx - 1.5, 3.2), UPlan::Hunt { elf: victim, since: 0.1 }, false);
        let (dt, mut t) = (1.0 / 30.0, 0.1f32);
        while t < 15.0 && !matches!(g.bears.all.first().map(|u| u.plan), Some(UPlan::Maul { .. })) { t += dt; g.update(t, dt); }
        for _ in 0..90 { t += dt; g.update(t, dt); }
        save(&g, t, "bear_maul");
        // a decorated pine near the middle to scratch on
        let pine = g.grove.pines.iter().filter(|p| p.up && p.z > 2.5 && p.z < 5.5).min_by(|a, b| (a.x - cx).abs().total_cmp(&(b.x - cx).abs())).map(|p| p.id).unwrap();
        if let Some(p) = g.grove.pines.iter_mut().find(|p| p.id == pine) { for s in 0..p.deco.len() { if p.deco[s].is_none() && s % 2 == 0 { p.deco[s] = Some(crate::pine::Bauble { color: [0.55, 0.1, 0.08], at: Vec2::new(0.0, 0.0) }); } } }
        let pat = g.grove.pines.iter().find(|p| p.id == pine).map(|p| Vec2::new(p.x, p.z)).unwrap();
        g.bear_here_for_test(Vec2::new(pat.x + 1.0, pat.y - 0.6), UPlan::Scratch { tree: pine, since: None }, true);
        while t < 40.0 && !matches!(g.bears.all.first().map(|u| u.plan), Some(UPlan::Scratch { since: Some(_), .. })) { t += dt; g.update(t, dt); }
        for _ in 0..45 { t += dt; g.update(t, dt); }
        save(&g, t, "bear_scratch");
        g.bear_here_for_test(Vec2::new(cx + 2.0, 16.5), UPlan::FarSit { until: 1e9, then_down: false }, true);
        if let Some(u) = g.bears.all.first_mut() { u.body.far = true; }
        for _ in 0..40 { t += dt; g.update(t, dt); }
        save(&g, t, "bear_far");
    }

    #[test] #[ignore]
    fn mirror_the_crook() {
        // an overstayer, caught a beat into its haul off stage
        let a = 1280.0 / 720.0;
        let mut g = Green::new(a, 104);
        g.set_prefs(&Prefs { crowd: 3, pan: 0.0, ..Default::default() });
        g.barrels.all.clear();
        g.update(0.1, 0.1);
        g.next_gang = 1e9;
        let mut p = Penguin::new(950, Vec2::new(g.cam.x + 0.6, 2.8), &mut g.rng);
        p.hoard = 3;
        let _ = p.worn.put_on(crate::wear::Garment { kind: Kind::Scarf, cloth: crate::fabric::royal(), length: 0.3, owner: crate::wear::Owner(70) });
        g.penguins.push(Pen { body: p, plan: PPlan::Loiter { until: 1e9 }, age: PENGUIN_MAX - 0.5, stay: 1e9, away: 0.0, linger: false, anchor: Vec2::new(0.0, 0.0), still: 0.0 });
        let (dt, mut t) = (1.0 / 30.0, 0.1f32);
        while t < 0.1 + 0.5 + HOOK_IN + 0.15 { t += dt; g.update(t, dt); }
        assert!(matches!(g.penguins[0].plan, PPlan::Yoink { .. }));
        let mut geo = VertexBuffers::new();
        g.draw(t, a, &mut geo);
        crate::mirror::save_png("/home/claude/out/penguin_crook.png", &crate::mirror::raster(&geo, 1280, 720, 2, crate::gpu::CLEAR_RGB), 1280, 720).unwrap();
    }

    #[test] #[ignore]
    fn mirror_a_penguin_ride() {
        // staged near the front: a robbed elf surfing a bystander after the thief, a second in
        let a = 1280.0 / 720.0;
        let mut g = Green::new(a, 104);
        g.set_prefs(&Prefs { crowd: 3, pan: 0.0, ..Default::default() });
        g.barrels.all.clear();
        g.update(0.1, 0.1);
        g.next_gang = 1e9;
        let at = Vec2::new(g.cam.x - 1.2, 2.6);
        g.elves[0].p.at = at;
        g.elves[0].p.warmth = 0.0;
        let owner = g.elves[0].p.owns.as_ref().unwrap().1;
        let scarf = g.elves[0].p.worn.take(Place::Neck).unwrap_or(crate::wear::Garment { kind: Kind::Scarf, cloth: crate::fabric::royal(), length: 0.3, owner });
        let mut thief = Penguin::new(900, Vec2::new(at.x + 0.6, at.y), &mut g.rng);
        thief.worn.put_on(scarf).unwrap();
        let mut mount = Penguin::new(901, Vec2::new(at.x - 0.3, at.y + 0.1), &mut g.rng);
        mount.hoard = 3;
        let _ = mount.worn.put_on(crate::wear::Garment { kind: Kind::Mitten, cloth: crate::fabric::holly_plaid(), length: 0.3, owner: crate::wear::Owner(77) });
        for b in [thief, mount] { g.penguins.push(Pen { body: b, plan: PPlan::Loiter { until: 1e9 }, age: 0.0, stay: 1e9, away: 0.0, linger: false, anchor: Vec2::new(0.0, 0.0), still: 0.0 }); }
        g.penguins[0].plan = PPlan::Flee { to: Vec2::new(at.x + 3.5, at.y + 0.4) };
        g.elves[0].plan = Plan::Ride { mount: 901, thief: 900, since: 0.1, on: false };
        let (dt, mut t, mut aboard) = (1.0 / 30.0, 0.1f32, 0.0f32);
        while t < 20.0 {
            t += dt; g.update(t, dt);
            aboard = if matches!(g.elves[0].plan, Plan::Ride { on: true, .. }) { aboard + dt } else { 0.0 };
            if aboard > 0.7 { break; }
        }
        assert!(aboard > 0.7, "the ride never got going");
        let mut geo = VertexBuffers::new();
        g.draw(t, a, &mut geo);
        crate::mirror::save_png("/home/claude/out/penguin_ride.png", &crate::mirror::raster(&geo, 1280, 720, 2, crate::gpu::CLEAR_RGB), 1280, 720).unwrap();
        println!("ride still at {t:.1}, shaken loose so far {}", g.tally.shaken);
    }

    #[test] #[ignore]
    fn mirror_snowball_in_flight() {
        let a = 1280.0 / 720.0;
        let mut g = Green::new(a, 61);
        g.set_prefs(&Prefs { crowd: 8, ..Default::default() });
        let (dt, mut t) = (1.0 / 30.0, 0.0f32);
        while t < 2400.0 {
            t += dt; g.update(t, dt);
            if g.snowballs.flying.iter().any(|b| b.age > 0.2 && (b.at[0] - g.cam.x).abs() < 0.6 * g.cam.half_width_at(b.at[2], a)) { break; }
        }
        let mut geo = VertexBuffers::new();
        g.draw(t, a, &mut geo);
        crate::mirror::save_png("/home/claude/out/snowball.png", &crate::mirror::raster(&geo, 1280, 720, 2, crate::gpu::CLEAR_RGB), 1280, 720).unwrap();
        println!("still at {t:.1}");
    }
}
#[cfg(test)]
mod gift_still {
    use super::*;
    #[test] #[ignore]
    fn mirror_a_gift() {
        let a = 1280.0 / 720.0;
        let mut g = Green::new(a, 41);
        g.set_prefs(&Prefs { crowd: 8, ..Default::default() });
        let (dt, mut t) = (1.0 / 30.0, 0.0f32);
        while t < 2400.0 {
            t += dt; g.update(t, dt);
            if g.elves.iter().any(|e| matches!(e.plan, Plan::Give { since: Some(t0), .. } if t - t0 > 0.5) && (e.p.at.x - g.cam.x).abs() < 0.7 * g.cam.half_width_at(e.p.at.y, a)) { break; }
        }
        let mut geo = VertexBuffers::new();
        g.draw(t, a, &mut geo);
        crate::mirror::save_png("/home/claude/out/gift.png", &crate::mirror::raster(&geo, 1280, 720, 2, crate::gpu::CLEAR_RGB), 1280, 720).unwrap();
        println!("still at {t:.1}");
    }
}

