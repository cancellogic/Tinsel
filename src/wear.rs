// wear — scarves and mittens: things an elf owns, wears, drops, has stolen,
// and wants back (user, session 2: deer take mittens on their cold antler
// tips, bears and penguins take scarves; anyone short a mitten picks up a
// dropped one; an elf will chase its things, polar bears notwithstanding).
//
// Two ideas kept apart on purpose:
//   - the WARDROBE is what an elf owns: part of its design (the cast file),
//     never changed by play. Leaving the stage and coming back restores it.
//   - WORN is what a body has on right now: anyone's things. Every garment
//     remembers its OWNER, so a penguin in Pip's scarf is "worn by the
//     penguin, owned by Pip", and Pip knows whose it is.
//   - every creature is a BODY PLAN: places that take certain kinds. A
//     penguin or bear wears six (hat, scarf, four mittens); a deer wears a
//     scarf and racks mittens and hats on its tines. One structure for all.

#![allow(dead_code)]

use crate::fabric::{self, Cloth, Outfit};
use crate::sim::Rng;

/// Who a garment belongs to: the owner's seed (elves: their design seed).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Owner(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Scarf, Mitten, Hat, Cap, Socks }
// Cap: a baseball cap, only ever from a gift box (user, session 3: "boxed hats are always baseball caps
// and never elf hats because they are in elf sim hell"): fits any head. Socks: no elf wants them (no
// feet to speak of), but they fit a penguin's or a bear's feet and hang on a deer's tine.

/// One thing that can be worn, dropped, stolen and fought over.
#[derive(Clone, Debug)]
pub struct Garment {
    pub kind: Kind,
    pub cloth: Cloth,
    pub length: f32, // scarves: each tail's length, x the wearer's height (mittens: unused)
    pub owner: Owner,
}

/// What an elf owns (its design): a scarf (cloth, length) and a pair of mittens, or not.
#[derive(Clone, Debug)]
pub struct Wardrobe {
    pub scarf: Option<(Cloth, f32)>,
    pub mittens: Option<Cloth>,
    pub hat: Option<Cloth>, // its own hat (the outfit's): deer take hats (session 3)
}

pub const SCARF_SHORT: f32 = 0.18;
pub const SCARF_LONG: f32 = 0.45;

impl Wardrobe {
    pub fn bare() -> Wardrobe { Wardrobe { scarf: None, mittens: None, hat: None } }

    // roadmap: roll a wardrobe to go with an outfit. Most elves have mittens,
    // over half a scarf (user: not all actors have one). The scarf is the
    // classic: bands across its length in one of the coat's colours on cream
    // or snow, or one of the plaids, or plain; mittens are plain in a coat
    // colour, or knitted to match the scarf. The colour-blind elf swaps red
    // and green here too, as with the hat and stockings.
    pub fn roll(seed: u64, outfit: &Outfit) -> Wardrobe {
        const HAS_SCARF: f32 = 0.6;
        const HAS_MITTENS: f32 = 0.8;
        let mut r = Rng::new(seed ^ 0x5CA_12F);
        let pick = |r: &mut Rng, n: usize| ((r.unit() * n as f32) as usize).min(n - 1);
        let swap = |c: [f32; 3]| if outfit.colorblind { fabric::red_green_swap(c) } else { c };
        let mut own: Vec<[f32; 3]> = outfit.coat.colors.iter().copied().filter(|c| *c != fabric::CREAM && *c != fabric::SNOW).collect();
        if own.is_empty() { own.push(fabric::RED); }
        let from_coat = |r: &mut Rng| swap(own[pick(r, own.len())]);
        let scarf = (r.unit() < HAS_SCARF).then(|| {
            let cloth = match pick(&mut r, 6) {
                0..=2 => Cloth::stripes(if r.unit() < 0.5 { fabric::CREAM } else { fabric::SNOW }, from_coat(&mut r), crate::draw::pattern::ACROSS_V, 0.5, 0.07),
                3 => fabric::candy_plaid(),
                4 => fabric::holly_plaid(),
                _ => Cloth::plain(from_coat(&mut r)),
            };
            (cloth, SCARF_SHORT + (SCARF_LONG - SCARF_SHORT) * r.unit())
        });
        let mittens = (r.unit() < HAS_MITTENS).then(|| match &scarf {
            Some((c, _)) if r.unit() < 0.4 => c.clone(), // knitted as a set
            _ => Cloth::plain(from_coat(&mut r)),
        });
        Wardrobe { scarf, mittens, hat: Some(outfit.hat.clone()) }
    }

    /// Dressing for the stage: an elf's body, everything owned put on.
    pub fn worn(&self, owner: Owner) -> Worn {
        let mut w = Worn::body(plans::ELF);
        if let Some(c) = &self.hat { let _ = w.put_on(Garment { kind: Kind::Hat, cloth: c.clone(), length: 0.0, owner }); }
        if let Some((c, l)) = &self.scarf { let _ = w.put_on(Garment { kind: Kind::Scarf, cloth: c.clone(), length: *l, owner }); }
        for _ in 0..2 {
            if let Some(c) = &self.mittens { let _ = w.put_on(Garment { kind: Kind::Mitten, cloth: c.clone(), length: 0.0, owner }); }
        }
        w
    }
}

// ---------------------------------------------------------------- bodies

/// Where on a body a thing is worn (the creature draws it there).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place { Head, Neck, HandL, HandR, FlipperL, FlipperR, FootL, FootR, PawFL, PawFR, PawBL, PawBR, Tine(u8) }

/// One place to wear something: what it takes, and what's there.
#[derive(Clone, Debug)]
pub struct Spot { pub place: Place, pub takes: &'static [Kind], pub item: Option<Garment> }

/// What a body has on right now: its plan's spots, each holding anyone's thing.
#[derive(Clone, Debug, Default)]
pub struct Worn { pub spots: Vec<Spot> }

/// Body plans (user, session 2): who can wear what, and where. Spots fill
/// in plan order, so an elf's mittens go left hand first.
pub mod plans {
    use super::{Kind, Place};
    const SCARF: &[Kind] = &[Kind::Scarf];
    const MITTEN: &[Kind] = &[Kind::Mitten];
    const FOOT: &[Kind] = &[Kind::Mitten, Kind::Socks];
    const HAT: &[Kind] = &[Kind::Hat, Kind::Cap];
    const TINE: &[Kind] = &[Kind::Mitten, Kind::Hat, Kind::Cap, Kind::Socks]; // a deer racks mittens and hats; a scarf only round its neck
    /// Hats are rig cards for now: Head joins the elf when a hat can come off (hat hair keeps the cone).
    pub const ELF: &[(Place, &[Kind])] = &[(Place::Head, HAT), (Place::Neck, SCARF), (Place::HandL, MITTEN), (Place::HandR, MITTEN)];
    /// Mittens on flippers like water wings, and on both feet.
    pub const PENGUIN: &[(Place, &[Kind])] = &[(Place::Head, HAT), (Place::Neck, SCARF),
        (Place::FlipperL, MITTEN), (Place::FlipperR, MITTEN), (Place::FootL, FOOT), (Place::FootR, FOOT)];
    pub const BEAR: &[(Place, &[Kind])] = &[(Place::Head, HAT), (Place::Neck, SCARF),
        (Place::PawFL, MITTEN), (Place::PawFR, MITTEN), (Place::PawBL, FOOT), (Place::PawBR, FOOT)];
    /// A deer: a scarf round the neck, and one thing per tine (6..12, a deer gene).
    pub fn deer(tines: u8) -> Vec<(Place, &'static [Kind])> {
        std::iter::once((Place::Neck, SCARF)).chain((0..tines).map(|i| (Place::Tine(i), TINE))).collect()
    }
}

impl Worn {
    /// A body with nothing on.
    pub fn body(plan: &[(Place, &'static [Kind])]) -> Worn {
        Worn { spots: plan.iter().map(|&(place, takes)| Spot { place, takes, item: None }).collect() }
    }

    pub fn get(&self, p: Place) -> Option<&Garment> { self.spots.iter().find(|s| s.place == p)?.item.as_ref() }

    /// Off it comes (stolen, dropped, shaken loose).
    pub fn take(&mut self, p: Place) -> Option<Garment> { self.spots.iter_mut().find(|s| s.place == p)?.item.take() }

    /// Put something on the first bare spot that takes its kind, whoever owns
    /// it. Handed back if there's no room.
    pub fn put_on(&mut self, g: Garment) -> Result<Place, Garment> {
        match self.spots.iter_mut().find(|s| s.item.is_none() && s.takes.contains(&g.kind)) {
            Some(s) => { let p = s.place; s.item = Some(g); Ok(p) }
            None => Err(g),
        }
    }

    /// Put on all it can (a deer running an elf over); what doesn't fit falls in the snow.
    pub fn put_on_all(&mut self, gs: Vec<Garment>) -> Vec<Garment> {
        gs.into_iter().filter_map(|g| self.put_on(g).err()).collect()
    }

    /// Everything at once, in plan order (a deer ran straight through).
    pub fn strip(&mut self) -> Vec<Garment> { self.spots.iter_mut().filter_map(|s| s.item.take()).collect() }

    /// Would this body pick up that? (A bare spot that takes it.)
    pub fn wants(&self, k: Kind) -> bool { self.spots.iter().any(|s| s.item.is_none() && s.takes.contains(&k)) }

    /// Where something of `owner`'s is worn here (a chasing elf wants this).
    pub fn holding(&self, owner: Owner) -> Option<Place> {
        self.spots.iter().find(|s| s.item.as_ref().is_some_and(|g| g.owner == owner)).map(|s| s.place)
    }

    /// How cold missing things make it: 0 snug .. 1 nothing on. A scarf
    /// counts for half; each mitten a quarter. Someone else's mitten keeps a
    /// hand just as warm as your own.
    pub fn cold(&self, w: &Wardrobe, _owner: Owner) -> f32 {
        let has = |k: Kind| self.spots.iter().filter(|s| s.item.as_ref().is_some_and(|g| g.kind == k)).count();
        let scarf = if w.scarf.is_some() && has(Kind::Scarf) == 0 { 0.5 } else { 0.0 };
        let mittens = if w.mittens.is_some() { 0.25 * 2usize.saturating_sub(has(Kind::Mitten)) as f32 } else { 0.0 };
        scarf + mittens
    }

    /// How many things of `owner`'s are missing from this body, given what it owns.
    pub fn missing(&self, w: &Wardrobe, owner: Owner) -> usize {
        let mine = |k: Kind| self.spots.iter().filter(|s| s.item.as_ref().is_some_and(|g| g.owner == owner && g.kind == k)).count();
        let owned_scarves = w.scarf.is_some() as usize;
        let owned_mittens: usize = if w.mittens.is_some() { 2 } else { 0 };
        let owned_hats = w.hat.is_some() as usize;
        owned_scarves.saturating_sub(mine(Kind::Scarf)) + owned_mittens.saturating_sub(mine(Kind::Mitten)) + owned_hats.saturating_sub(mine(Kind::Hat))
    }
}

// ---------------------------------------------------------------- scarf tails

pub const TAIL_NODES: usize = 8;
const TAIL_G: f32 = 3.5;        // the stage's gravity (pantin::STAGE_G): world units/s^2 at height 1
const TAIL_WIND: f32 = 7.0;     // how hard the breeze carries a tail, per unit of wind
const TAIL_FLAP: f32 = 0.45;    // the breeze's flutter along a tail, as a share of it
const TAIL_KEEP: f32 = 0.992;   // velocity kept per 120 Hz substep (air drag)
const TAIL_JUMP: f32 = 0.35;    // an anchor moving farther than this in one step was moved by hand: hang afresh
const TAIL_ITERS: usize = 6;

/// The two tails of a scarf, as hanging chains in the world (x, y up, z depth).
#[derive(Clone, Debug, Default)]
pub struct Tails {
    pub nodes: [Vec<[f32; 3]>; 2],
    prev: [Vec<[f32; 3]>; 2],
    last_anchor: Option<[[f32; 3]; 2]>,
}

impl Tails {
    /// Hang both tails straight down from their anchors.
    pub fn hang(&mut self, anchors: [[f32; 3]; 2], lens: [f32; 2]) {
        for t in 0..2 {
            let seg = lens[t] / (TAIL_NODES - 1) as f32;
            self.nodes[t] = (0..TAIL_NODES).map(|k| [anchors[t][0], anchors[t][1] - seg * k as f32, anchors[t][2] - 0.002]).collect();
            self.prev[t] = self.nodes[t].clone();
        }
        self.last_anchor = Some(anchors);
    }

    // roadmap: Verlet chains. Each substep: every free node keeps most of its
    // velocity (position minus last position), falls under the stage's
    // gravity and is carried by the breeze, which flutters along the tail
    // (a travelling wave: the flap). The first node is pinned to its anchor on
    // the neck. Then the segments are pulled back to length a few times, from
    // the anchor outward (each correction shared by both ends), and nodes are kept above the snow. An anchor that
    // jumps (a lap starting off stage) re-hangs rather than whipping across.
    pub fn step(&mut self, anchors: [[f32; 3]; 2], lens: [f32; 2], ground: f32, wind: f32, clock: f32, dt: f32) {
        let jumped = match self.last_anchor {
            Some(a) => (0..2).any(|t| { let d = [anchors[t][0] - a[t][0], anchors[t][1] - a[t][1], anchors[t][2] - a[t][2]];
                                         (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() > TAIL_JUMP }),
            None => true,
        };
        if jumped || self.nodes[0].len() != TAIL_NODES { self.hang(anchors, lens); return; }
        self.last_anchor = Some(anchors);
        for t in 0..2 {
            let seg = lens[t] / (TAIL_NODES - 1) as f32;
            for k in 1..TAIL_NODES {
                let (p, q) = (self.nodes[t][k], self.prev[t][k]);
                let flap = 1.0 + TAIL_FLAP * (clock * 6.5 - k as f32 * 0.8 + t as f32 * 1.7).sin();
                let a = [TAIL_WIND * wind * flap * (k as f32 / TAIL_NODES as f32), -TAIL_G, 0.0];
                let mut n = [0.0; 3];
                for d in 0..3 { n[d] = p[d] + (p[d] - q[d]) * TAIL_KEEP + a[d] * dt * dt; }
                self.prev[t][k] = p;
                self.nodes[t][k] = n;
            }
            self.nodes[t][0] = anchors[t];
            self.prev[t][0] = anchors[t];
            for _ in 0..TAIL_ITERS {
                for k in 1..TAIL_NODES {
                    let (a, b) = (self.nodes[t][k - 1], self.nodes[t][k]);
                    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-6);
                    // split the correction between both ends (the pinned node never moves):
                    // moving only the outer one pumps energy into a hanging chain
                    let err = (len - seg) / len;
                    let share = if k == 1 { 1.0 } else { 0.5 };
                    for dd in 0..3 {
                        self.nodes[t][k][dd] -= d[dd] * err * share;
                        if k > 1 { self.nodes[t][k - 1][dd] += d[dd] * err * 0.5; }
                    }
                }
            }
            for k in 1..TAIL_NODES { if self.nodes[t][k][1] < ground + 0.004 { self.nodes[t][k][1] = ground + 0.004; } }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dressed() -> (Wardrobe, Owner) {
        let mut s = 0;
        loop {
            let w = Wardrobe::roll(s, &Outfit::roll(s));
            if w.scarf.is_some() && w.mittens.is_some() { return (w, Owner(s)); }
            s += 1;
        }
    }

    #[test]
    fn a_mitten_less_penguin_wears_pips_mitten_and_pip_knows_it_is_his() {
        let (w, pip) = dressed();
        let mut pips = w.worn(pip);
        assert_eq!(pips.missing(&w, pip), 0);
        let stolen = pips.take(Place::HandR).unwrap();
        assert_eq!(pips.missing(&w, pip), 1);
        let mut penguin = Worn::body(plans::PENGUIN);
        assert!(penguin.wants(Kind::Mitten));
        assert_eq!(penguin.put_on(stolen).unwrap(), Place::FlipperL, "water wings first");
        assert_eq!(penguin.holding(pip), Some(Place::FlipperL), "worn by the penguin, owned by Pip");
        // Pip wins it back after a belly race; it goes on his bare hand
        let back = penguin.take(Place::FlipperL).unwrap();
        assert_eq!(pips.put_on(back).unwrap(), Place::HandR);
        assert_eq!(pips.missing(&w, pip), 0);
        let spare = Garment { kind: Kind::Mitten, cloth: Cloth::plain(fabric::RED), length: 0.0, owner: Owner(7) };
        assert!(pips.put_on(spare).is_err(), "no third hand");
    }

    #[test]
    fn penguins_and_bears_wear_six_things_and_a_deer_racks_mittens_and_hats() {
        let g = |kind| Garment { kind, cloth: Cloth::plain(fabric::GREEN), length: 0.3, owner: Owner(1) };
        let haul = || vec![g(Kind::Hat), g(Kind::Scarf), g(Kind::Scarf), g(Kind::Mitten), g(Kind::Mitten), g(Kind::Mitten), g(Kind::Mitten), g(Kind::Mitten)];
        for plan in [plans::PENGUIN, plans::BEAR] {
            let mut b = Worn::body(plan);
            let left = b.put_on_all(haul());
            assert_eq!(b.spots.iter().filter(|s| s.item.is_some()).count(), 6);
            assert_eq!(left.len(), 2, "a second scarf and a fifth mitten fall in the snow");
        }
        let mut deer = Worn::body(&plans::deer(8));
        let left = deer.put_on_all(haul());
        assert_eq!(left.iter().filter(|x| x.kind == Kind::Scarf).count(), 1, "one scarf round the neck; scarves don't go on tines");
        assert!(left.iter().all(|x| x.kind == Kind::Scarf));
        assert_eq!(deer.get(Place::Tine(0)).map(|x| x.kind), Some(Kind::Hat));
        assert!(deer.get(Place::Neck).is_some());
    }

    #[test]
    fn a_deer_running_an_elf_over_takes_everything() {
        let (w, pip) = dressed();
        let mut pips = w.worn(pip);
        let mut deer = Worn::body(&plans::deer(6));
        let dropped = deer.put_on_all(pips.strip());
        assert!(dropped.is_empty() && pips.spots.iter().all(|s| s.item.is_none()));
        assert_eq!(pips.missing(&w, pip), 4); // scarf, two mittens, and (session 3) its hat
        let at = deer.holding(pip).unwrap();
        assert!(pips.put_on(deer.take(at).unwrap()).is_ok());
    }

    #[test]
    fn not_everyone_has_a_scarf_but_most_have_mittens() {
        let n = 400;
        let ws: Vec<Wardrobe> = (0..n).map(|s| Wardrobe::roll(s, &Outfit::roll(s))).collect();
        let scarves = ws.iter().filter(|w| w.scarf.is_some()).count() as f32 / n as f32;
        let mittens = ws.iter().filter(|w| w.mittens.is_some()).count() as f32 / n as f32;
        assert!((0.45..0.75).contains(&scarves), "{scarves}");
        assert!((0.7..0.9).contains(&mittens), "{mittens}");
        for w in &ws { if let Some((_, l)) = &w.scarf { assert!((SCARF_SHORT..=SCARF_LONG).contains(l)); } }
    }

    #[test]
    fn tails_hang_still_lean_downwind_and_never_whip_across_the_stage() {
        let lens = [0.35, 0.25];
        let mut t = Tails::default();
        let a = [[0.0, 0.8, 4.0], [0.02, 0.8, 4.0]];
        for i in 0..600 { t.step(a, lens, 0.0, 0.0, i as f32 / 120.0, 1.0 / 120.0); }
        let end = t.nodes[0][TAIL_NODES - 1];
        assert!(end[0].abs() < 0.01 && (end[1] - (0.8 - 0.35)).abs() < 0.02, "still air: straight down {end:?}");
        for i in 0..600 { t.step(a, lens, 0.0, 0.3, i as f32 / 120.0, 1.0 / 120.0); }
        let end = t.nodes[0][TAIL_NODES - 1];
        assert!(end[0] > 0.05, "a breeze carries it: {end:?}");
        // the elf is moved to the far side of the stage between frames
        let far = [[30.0, 0.8, 4.0], [30.02, 0.8, 4.0]];
        t.step(far, lens, 0.0, 0.3, 5.0, 1.0 / 120.0);
        assert!(t.nodes.iter().flatten().all(|p| (p[0] - 30.0).abs() < 0.5), "re-hung where it is, not stretched across");
        assert!(t.nodes.iter().flatten().all(|p| p.iter().all(|v| v.is_finite())));
    }
}
