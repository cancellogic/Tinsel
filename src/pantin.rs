// pantin — the puppets. Every creature on stage (elf, penguin, reindeer, polar
// bear) is a pantin: card shapes pinned together at brass brads. What differs
// between kinds is a RigSpec, a static table of cards; what differs between two
// elves is their genome (shape, paint, floppiness), never their topology.
//
// Three motions make a pantin, and they stay separate on purpose:
//   swing — each card turns in its own plane about its brad: a damped pendulum
//           sprung toward the pose's aim, pushed by gravity, wind and the jolts
//           of its parent. This is the flop.
//   bend  — the card stock itself bows a little (the leaf's droop, later): the
//           "little 3D" that catches the light. Not in this file yet.
//   yaw   — the whole puppet turns about the vertical (cards foreshorten), and
//           each card may twist a little against it (shoulders against hips).
//           Never shown edge-on: see `show_yaw`.

#![allow(dead_code)] // the rig arrives before anything draws it

use crate::sim::Vec2;
use std::f32::consts::{FRAC_PI_2, PI};

// ---------------------------------------------------------------- the rig table

/// Which kind of creature a rig builds. Adding one is a new RigSpec, not new code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind { Elf, Penguin, Reindeer, PolarBear }

/// What a card's twist follows when the puppet turns: the sashay twists the
/// chest against the hips, and the head can hold its own line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TwistGroup { Hips, Chest, Head }

/// How a card is cut: a tapered strip with rounded corners. `top` is its width
/// at the far end over its width at the brad (0 a point: a hat; 1 straight).
#[derive(Clone, Copy, Debug)]
pub struct Cut { pub top: f32, pub round: f32 }

/// One card of a rig. Frames: every card measures from its own brad. At rest
/// a card hangs straight down (`hangs` 0) or stands straight up (`hangs` pi);
/// x is always across (the puppet's own left is -x) and y is up. A card's swing
/// rotates its whole frame, and its children's pins with it. Units: world
/// units for a puppet of height 1 (the genome scales).
pub struct CardSpec {
    pub name: &'static str,
    pub parent: Option<u8>, // index into RigSpec::cards; None for the root (hips)
    pub pin: Vec2,          // where its brad sits, in the parent's resting frame
    pub len: f32,           // from the brad to the far end
    pub tuck: f32,          // how far the card reaches back past its brad (overlaps the parent)
    pub width: f32,         // at the brad end
    pub cut: Cut,
    pub hangs: f32,         // rest direction from its brad: 0 down, pi up
    pub layer: i8,          // draw order, front-facing (back-facing reverses)
    pub limp: f32,          // how much the card follows physics over pose: 0 stiff .. 1 dangles
    pub stop: f32,          // the brad's limit either side of rest (rad)
    pub twist: TwistGroup,
}

/// A named spot for an accessory or a held thing: a beard on the chin, a star in
/// a hand, skis on the feet. Slots are where items pin to puppets.
pub struct SlotSpec {
    pub name: &'static str,
    pub card: u8,
    pub at: Vec2, // on that card, its own frame
}

pub struct RigSpec {
    pub kind: Kind,
    pub cards: &'static [CardSpec],
    pub slots: &'static [SlotSpec],
    pub strings: &'static [(u8, Vec2)], // marionette strings: (card, attach point in its frame)
}

// roadmap: the elf. Nine cards, not session 1's seven: the sashay twists the
// shoulders against the hips, so the torso is two cards, hips (the root, legs
// hang from it) and chest (stands up from the waist; arms and head hang from
// it). The hat is two cards, a stiffer base and a limp tip on its own brad,
// so it bends and droops instead of swinging whole like a flag. Big head
// (about a third of the height), small body. The root's brad is
// ELF_HIP_HEIGHT above the ground, so feet touch down at rest. First guesses
// for the crude elf.
pub const HIPS: u8 = 0;
pub const CHEST: u8 = 1;
pub const HEAD: u8 = 2;
pub const HAT: u8 = 3;
pub const ARM_L: u8 = 4;
pub const ARM_R: u8 = 5;
pub const LEG_L: u8 = 6;
pub const LEG_R: u8 = 7;
pub const TIP: u8 = 8; // the hat's floppy tip: added last, so the other indices stay put
pub const ELF_HIP_HEIGHT: f32 = 0.34;
pub const ELF_CARDS: usize = 9;
const ROUND: Cut = Cut { top: 1.0, round: 0.45 };
pub static ELF: RigSpec = RigSpec {
    kind: Kind::Elf,
    cards: &[
        CardSpec { name: "hips",  parent: None,        pin: Vec2 { x: 0.0, y: 0.0 },     len: 0.11, tuck: 0.02, width: 0.25, cut: Cut { top: 0.85, round: 0.35 }, hangs: 0.0, layer: 0, limp: 0.0, stop: 0.5, twist: TwistGroup::Hips },
        CardSpec { name: "chest", parent: Some(HIPS),  pin: Vec2 { x: 0.0, y: 0.0 },     len: 0.24, tuck: 0.04, width: 0.25, cut: Cut { top: 1.15, round: 0.30 }, hangs: PI,  layer: 2, limp: 0.12, stop: 0.6, twist: TwistGroup::Chest },
        CardSpec { name: "head",  parent: Some(CHEST), pin: Vec2 { x: 0.0, y: 0.22 },    len: 0.31, tuck: 0.03, width: 0.38, cut: Cut { top: 1.0, round: 0.95 },                         hangs: PI,  layer: 4, limp: 0.2, stop: 0.7, twist: TwistGroup::Head },
        CardSpec { name: "hat",   parent: Some(HEAD),  pin: Vec2 { x: 0.0, y: 0.27 },    len: 0.19, tuck: 0.03, width: 0.36, cut: Cut { top: 0.42, round: 0.2 },  hangs: PI,  layer: 5, limp: 0.3, stop: 0.6, twist: TwistGroup::Head },
        CardSpec { name: "arm_l", parent: Some(CHEST), pin: Vec2 { x: -0.095, y: 0.19 }, len: 0.22, tuck: 0.03, width: 0.07, cut: Cut { top: 1.2, round: 0.5 },   hangs: 0.0, layer: 3, limp: 0.55, stop: 2.9, twist: TwistGroup::Chest },
        CardSpec { name: "arm_r", parent: Some(CHEST), pin: Vec2 { x: 0.095, y: 0.19 },  len: 0.22, tuck: 0.03, width: 0.07, cut: Cut { top: 1.2, round: 0.5 },   hangs: 0.0, layer: -1, limp: 0.55, stop: 2.9, twist: TwistGroup::Chest },
        CardSpec { name: "leg_l", parent: Some(HIPS),  pin: Vec2 { x: -0.055, y: -0.07 }, len: 0.27, tuck: 0.03, width: 0.085, cut: Cut { top: 1.25, round: 0.45 }, hangs: 0.0, layer: -2, limp: 0.25, stop: 1.1, twist: TwistGroup::Hips },
        CardSpec { name: "leg_r", parent: Some(HIPS),  pin: Vec2 { x: 0.055, y: -0.07 },  len: 0.27, tuck: 0.03, width: 0.085, cut: Cut { top: 1.25, round: 0.45 }, hangs: 0.0, layer: -3, limp: 0.25, stop: 1.1, twist: TwistGroup::Hips },
        CardSpec { name: "tip",   parent: Some(HAT),   pin: Vec2 { x: 0.0, y: 0.15 },    len: 0.24, tuck: 0.08, width: 0.17, cut: Cut { top: 0.0, round: 0.25 },  hangs: PI,  layer: 6, limp: 0.85, stop: 1.5, twist: TwistGroup::Head }, // tucks deep into the base: a swing never opens a gap (session 2)
    ],
    slots: &[
        SlotSpec { name: "hand_l", card: ARM_L, at: Vec2 { x: 0.0, y: -0.21 } },
        SlotSpec { name: "hand_r", card: ARM_R, at: Vec2 { x: 0.0, y: -0.21 } },
        SlotSpec { name: "foot_l", card: LEG_L, at: Vec2 { x: 0.0, y: -0.26 } },
        SlotSpec { name: "foot_r", card: LEG_R, at: Vec2 { x: 0.0, y: -0.26 } },
        SlotSpec { name: "chin",   card: HEAD, at: Vec2 { x: 0.0, y: 0.03 } },
        SlotSpec { name: "brow",   card: HEAD, at: Vec2 { x: 0.0, y: 0.20 } },
    ],
    // a marionette's usual five-and-two: both temples, both hands, both knees
    strings: &[
        (HEAD, Vec2 { x: -0.15, y: 0.17 }), (HEAD, Vec2 { x: 0.15, y: 0.17 }),
        (ARM_L, Vec2 { x: 0.0, y: -0.20 }), (ARM_R, Vec2 { x: 0.0, y: -0.20 }),
        (LEG_L, Vec2 { x: 0.0, y: -0.12 }), (LEG_R, Vec2 { x: 0.0, y: -0.12 }),
    ],
};

// ---------------------------------------------------------------- yaw: no edge-on cards

pub const EDGE_HOLD: f32 = 50.0 * PI / 180.0; // a front card turns this far, then holds (session 2: 60 made a narrow elf a stick)...
const FLIP_HYST: f32 = 5.0 * PI / 180.0;  // ...until the true yaw passes 90 by this much

/// Which side of its cards a puppet shows. Chosen per puppet, never per card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side { Front, Back }

/// Wrap an angle to (-pi, pi].
pub fn wrap(a: f32) -> f32 {
    let mut a = (a + PI).rem_euclid(2.0 * PI) - PI;
    if a <= -PI { a += 2.0 * PI; }
    a
}

// roadmap: the puppet's true yaw turns smoothly (0 faces us, pi faces away).
// The side flips only once the yaw is clearly past 90 deg (by FLIP_HYST), and
// flips back only once clearly back under it, so a twist hovering near 90
// can't flicker front-back-front.
pub fn choose_side(yaw: f32, side: Side) -> Side {
    let a = wrap(yaw).abs();
    match side {
        Side::Front if a > FRAC_PI_2 + FLIP_HYST => Side::Back,
        Side::Back if a < FRAC_PI_2 - FLIP_HYST => Side::Front,
        s => s,
    }
}

// roadmap: the yaw a card is drawn at. On the front side, |yaw| is held at or
// under 60 deg; on the back side, at or over 120 deg. So a turning puppet
// foreshortens to half width, holds there, and snaps to its back at the same
// half width (|cos 60| = |cos 120|): the outline never jumps, only the paint.
pub fn show_yaw(yaw: f32, side: Side) -> f32 {
    let a = wrap(yaw);
    let (s, m) = (if a < 0.0 { -1.0 } else { 1.0 }, a.abs());
    match side {
        Side::Front => s * m.min(EDGE_HOLD),
        Side::Back => s * m.max(PI - EDGE_HOLD),
    }
}

// ---------------------------------------------------------------- swing: the flop

/// One card's swing state, in its own plane, relative to its parent.
#[derive(Clone, Copy, Debug, Default)]
pub struct Swing {
    pub angle: f32, // rad from its rest hang (CardSpec::hangs)
    pub spin: f32,  // rad/s
}

/// The card stock: how a puppet's cards answer the pose (the genome's floppiness, read once).
#[derive(Clone, Copy, Debug)]
pub struct Stock {
    pub snap: f32, // natural frequency toward the aim (rad/s): high = crisp card stock
    pub damp: f32, // damping ratio: under 1 overshoots and wobbles (dopey), 1 settles dead
}

// roadmap: a damped spring toward the pose's aim, integrated semi-implicitly
// (velocity first, then angle with the new velocity: stable at our step sizes).
//   accel = w^2 (aim - angle) - 2 z w spin + push
// A card's `limp` softens the spring (to half, at most: a standing hat must
// still beat gravity), and decides how much of the genome's
// wobble (`damp`) it gets: a stiff card (limp 0) is well damped (CRISP_DAMP)
// whatever the genes, a fully limp one wobbles exactly as dopey as the elf is.
// (Session 2 lesson: with the dopey damping on the chest too, the walk's hip
// sway drove the chest at its own natural rate, and the swing grew step by
// step until the head lolled and the hat flipped over. Pantins are stiff in
// the middle and floppy at the ends.) `push` is everything
// else, in rad/s^2: gravity on a card swung off its hang, wind and gusts on its
// face, and the reaction to its brad being jerked about by its parent (which is
// most of the flop when an elf stops short).
/// How damped a stiff card is, whatever the elf's genes.
pub const CRISP_DAMP: f32 = 0.85;

// roadmap: a brad's stop. Past `stop` radians either side of its rest, a card
// is set back on the limit and bounces off softly (its spin reversed and
// mostly spent). A hat can lean right over, but never swing round its brad.
pub fn swing_stop(s: &mut Swing, stop: f32) {
    if s.angle > stop { s.angle = stop; if s.spin > 0.0 { s.spin *= -0.25; } }
    if s.angle < -stop { s.angle = -stop; if s.spin < 0.0 { s.spin *= -0.25; } }
}

pub fn swing_step(s: &mut Swing, aim: f32, push: f32, t: Stock, limp: f32, dt: f32) {
    let limp = limp.clamp(0.0, 1.0);
    let k = 1.0 - 0.5 * limp; // a fully limp card keeps half the spring: enough to hold a hat up
    let w = t.snap * k;
    let z = CRISP_DAMP + (t.damp - CRISP_DAMP) * limp;
    let acc = w * w * (aim - s.angle) - 2.0 * z * w * s.spin + push;
    s.spin += acc * dt;
    s.angle += s.spin * dt;
}

// roadmap: the push on a card whose brad is being accelerated by `acc` (in
// the puppet's plane, y up) under gravity, for a card whose axis (brad to far
// end) points along unit `axis`. A pendulum in an accelerating frame feels
// gravity minus the pivot's acceleration; the torque about the brad of a
// uniform card is (axis x felt) m len/2, its inertia m len^2/3, so
//   push = 1.5 / len * (axis.y * acc.x - axis.x * (acc.y + G))
// For a hanging card this is the restoring pull; for a standing card (a hat)
// it topples, and only the card's own spring holds it up: the droop.
pub fn brad_push(axis: Vec2, acc: Vec2, len: f32) -> f32 {
    1.5 / len.max(0.02) * (axis.y * acc.x - axis.x * (acc.y + STAGE_G))
}

/// Gravity on stage. Not 9.8: the brads' friction and the card's own stiffness
/// carry some of the weight, and a pantin's charm is a slow, lazy swing. With
/// real gravity a standing card (a hat) would simply fall over.
pub const STAGE_G: f32 = 3.5;

/// Gravity's pull back toward hanging, for a card swung `angle` off its rest
/// hang, as angular acceleration (rad/s^2). `reach` is pivot-to-middle length.
pub fn gravity_push(angle: f32, reach: f32) -> f32 {
    -(STAGE_G / (reach.max(0.02) * 1.5)) * angle.sin() // uniform card about its end: I = m L^2/3, torque = m g L/2 sin
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_elf_rig_is_a_tree_rooted_at_the_hips() {
        assert!(ELF.cards[0].parent.is_none());
        for (i, c) in ELF.cards.iter().enumerate().skip(1) {
            let p = c.parent.expect("only the root has no parent") as usize;
            assert!(p < i, "{} hangs from a card defined after it", c.name);
        }
        for s in ELF.slots { assert!((s.card as usize) < ELF.cards.len(), "{}", s.name); }
        let mut layers: Vec<i8> = ELF.cards.iter().map(|c| c.layer).collect();
        layers.sort();
        layers.dedup();
        assert_eq!(layers.len(), ELF.cards.len(), "every card has its own layer: no z-fighting");
    }

    #[test]
    fn a_turning_card_never_goes_edge_on_and_its_width_never_jumps() {
        let mut side = Side::Front;
        let mut last_w = 1.0f32;
        for k in 0..=3600 {
            let yaw = k as f32 / 3600.0 * 2.0 * PI; // a full turn, slowly
            side = choose_side(yaw, side);
            let shown = show_yaw(yaw, side);
            let w = shown.cos().abs();
            assert!(w >= EDGE_HOLD.cos() - 1e-4, "edge-on at yaw {yaw}: width {w}");
            assert!((w - last_w).abs() < 0.01, "width jumped at yaw {yaw}: {last_w} -> {w}");
            last_w = w;
        }
    }

    #[test]
    fn a_sashay_hovering_near_ninety_doesn_t_flicker() {
        let mut side = Side::Front;
        let mut flips = 0;
        for k in 0..2000 {
            let yaw = FRAC_PI_2 + 0.04 * (k as f32 * 0.1).sin(); // +-2.3 deg about 90
            let next = choose_side(yaw, side);
            if next != side { flips += 1; }
            side = next;
        }
        assert_eq!(flips, 0);
        assert_eq!(choose_side(PI, Side::Front), Side::Back);
        assert_eq!(choose_side(0.0, Side::Back), Side::Front);
    }

    // roadmap: release a card from a 1 rad swing and let it settle at 60 Hz;
    // count how often it crosses its aim, and how far it swings past on the
    // first overshoot (as a share of the release).
    fn release(t: Stock, limp: f32) -> (usize, f32, f32) {
        let mut s = Swing { angle: 1.0, spin: 0.0 };
        let (mut n, mut was, mut past) = (0, true, 0.0f32);
        for _ in 0..600 {
            swing_step(&mut s, 0.0, 0.0, t, limp, 1.0 / 60.0);
            let now = s.angle > 0.0;
            if now != was { n += 1; was = now; }
            if n == 1 { past = past.max(-s.angle); }
        }
        (n, past, s.angle.abs())
    }

    #[test]
    fn dopey_elves_have_wobbly_ends_and_every_elf_a_steady_middle() {
        let dopey = Stock { snap: 9.0, damp: 0.25 };
        let crisp = Stock { snap: 9.0, damp: 1.0 };
        let (wob, swing_hat, rest_d) = release(dopey, 0.8);
        let (none, _, rest_c) = release(crisp, 0.8);
        assert!(wob >= 3, "a dopey elf's hat overshoots and swings back: {wob}");
        assert!(none <= 1, "a crisp elf's hat barely overshoots: {none}");
        assert!(rest_d < 0.02 && rest_c < 0.02, "both settle within 10 s");
        let (_, swing_chest, _) = release(dopey, 0.1);
        assert!(swing_chest < 0.05 && swing_chest < swing_hat, "even a dopey elf's chest barely overshoots: {swing_chest} vs the hat's {swing_hat}");
    }

    #[test]
    fn a_brad_stop_holds_a_card_and_bounces_it_back() {
        let mut s = Swing { angle: 2.0, spin: 3.0 };
        swing_stop(&mut s, 1.35);
        assert_eq!(s.angle, 1.35);
        assert!(s.spin < 0.0 && s.spin > -1.0);
    }

    #[test]
    fn gravity_pulls_a_swung_card_back_down_and_topples_a_standing_one() {
        assert!(gravity_push(0.5, 0.2) < 0.0 && gravity_push(-0.5, 0.2) > 0.0);
        assert_eq!(gravity_push(0.0, 0.2), 0.0);
        let hang = |phi: f32| Vec2::new(0.0, -1.0).rot(phi);
        let stand = |phi: f32| Vec2::new(0.0, 1.0).rot(phi);
        let still = Vec2::new(0.0, 0.0);
        assert!(brad_push(hang(0.3), still, 0.2) < 0.0, "a hanging card swings back");
        assert!(brad_push(stand(0.3), still, 0.2) > 0.0, "a standing card falls further");
        // a brad jerked to +x: a hanging card's foot lags to -x (its angle goes negative)
        assert!(brad_push(hang(0.0), Vec2::new(5.0, 0.0), 0.2) < 0.0);
    }
}
