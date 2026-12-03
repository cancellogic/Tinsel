// green_gifts — the gift-box economy on the green (user, session 3). A child
// of the green.
//
// About once a minute a free elf pulls a flimsy carton out of wherever it
// keeps its baubles and sets it under a pine near it. Elves know which boxes
// hold clothing and which food (never which clothing): a cold elf goes for
// clothing; a bored warm one now and then opens whatever's near. Opened:
//   a baseball cap (never an elf hat: "elf sim hell") goes on a bare head;
//   a scarf or mittens go on (new, odd fabric); socks: a sulk, and the socks
//   left in the snow for whoever has feet; chocolate hearts: delight; eggnog:
//   warm for two minutes; honey or a fish: a puzzled look, left for a bear;
//   fruitcake: re-boxed and carried off to another tree (nobody wants it);
//   a carrot or snowman bits: left (deer come for the carrot); snowballs: a
//   pile right there; coal: off to the nearest fire; an empty box: sat in,
//   snug, and now and then sledded down the slope; an instrument: played
//   (the band, below); mistletoe, a weird star, tinsel: put on the tree.
// Penguins and deer ignore boxes (deer don't ignore a carrot). Boxes nobody
// wanted scroll off with the pan, and once off screen they're gone.

use super::*;
use crate::giftbox::{GiftBox, Inside, Sort};

const BOX_EVERY: (f32, f32) = (45.0, 80.0);   // seconds between new boxes (about one a minute)
pub(super) const OFFER_EVERY: (f32, f32) = (90.0, 200.0); // with a bear about, an offering this often
pub(super) const BOXES_MAX: usize = 10;
const BOX_NEAR: f32 = 6.0;                    // an elf sets one under a pine this near it
const SEEK_COLD: f32 = 0.25;                  // a cold elf goes for a clothing box this readily (/s)...
const SEEK_IDLE: f32 = 0.015;                 // ...a warm, idle one opens whatever's near this readily
const SEEK_NEAR: f32 = 6.0;
const OPEN_FOR: f32 = 1.1;                    // flaps up, the thing rises out, then it acts
const PLACE_FOR: f32 = 0.8;
const SIT_FOR: (f32, f32) = (6.0, 12.0);      // snug in an empty box
const SLED_CHANCE: f32 = 0.5;
const SLED_SPEED: f32 = 1.4;
const REGIFT_AWAY: f32 = 3.5;                 // a fruitcake is carried at least this far off
pub(super) const CARROT_SMELL: f32 = 6.0;     // a deer smells a carrot this far ahead

pub(super) struct Gifts { pub(super) all: Vec<GiftBox>, pub(super) next: f32, pub(super) next_offer: f32, next_id: u64,
                          kindle: (f32, crate::sim::Rng) } // the next look for an empty box to burn, and its own dice (the scene's stay as they were)

impl Gifts {
    pub(super) fn new() -> Gifts { Gifts { all: Vec::new(), next: 30.0, next_offer: 60.0, next_id: 1, kindle: (KINDLE_EVERY.0, crate::sim::Rng::new(0x8E1_D1E)) } }
}

impl Green {
    pub(super) fn free_elf(e: &Elf) -> bool {
        matches!(e.plan, Plan::Wander { .. } | Plan::Idle { .. }) && !e.leaving() && !e.fading_in && e.p.fade > 0.99 && e.carry.is_none() && e.hoist < 0.05
    }

    /// Where to stand to open (or set down) a box: just in front of it.
    fn before_box(at: Vec2) -> Vec2 { Vec2::new(at.x, at.y - 0.28) }

    /// A spot under a pine (in front of its trunk, a little to one side), on stage.
    fn under_pine(&mut self, near: Vec2, away_from: Option<Vec2>) -> Option<(u64, Vec2)> {
        let (cam, aspect) = (self.cam, self.aspect);
        let pines: Vec<(u64, Vec2)> = self.grove.pines.iter()
            .filter(|p| p.up && p.z >= Z_NEAR + 0.4 && p.z <= Z_FAR - 0.2 && (p.x - cam.x).abs() < 0.85 * cam.half_width_at(p.z, aspect))
            .filter(|p| Vec2::new(p.x, p.z).sub(near).len() < BOX_NEAR)
            .filter(|p| away_from.is_none_or(|a| Vec2::new(p.x, p.z).sub(a).len() > REGIFT_AWAY))
            .map(|p| (p.id, Vec2::new(p.x, p.z))).collect();
        if pines.is_empty() { return None; }
        let (id, at) = pines[self.rng.below(pines.len() as u32) as usize];
        Some((id, Vec2::new(at.x + 0.35 * self.rng.signed(), at.y - 0.22)))
    }

    // roadmap: the boxes. A timer sends a free elf to set a new one under a
    // pine near it. Free elves go for boxes: cold ones for clothing (they
    // know it's clothing), warm idle ones now and then for anything near. A
    // box being carried drops where its carrier stands if the carrier is
    // interrupted; a sat-in box is cleared when its sitter gets up; boxes
    // gone off screen (nobody carrying or in them) are gone.
    pub(super) fn tend_gifts(&mut self, dt: f32) {
        let now = self.now;
        self.gifts.next -= dt;
        if self.gifts.next <= 0.0 {
            self.gifts.next = BOX_EVERY.0 + (BOX_EVERY.1 - BOX_EVERY.0) * self.rng.unit();
            if self.gifts.all.len() < BOXES_MAX {
                let free: Vec<usize> = (0..self.elves.len()).filter(|&i| Green::free_elf(&self.elves[i])).collect();
                if !free.is_empty() {
                    let i = free[self.rng.below(free.len() as u32) as usize];
                    let at = self.elves[i].p.at;
                    if let Some((tree, spot)) = self.under_pine(at, None) {
                        self.elves[i].plan = Plan::PlaceBox { tree, at: spot, since: None, regift: None, offer: false };
                    }
                }
            }
        }
        // roadmap: offerings. With a bear about (on the green or up on the
        // ridges), now and then a free elf, purely out of self-preservation,
        // wraps honey or fish and leaves it under a pine (user, session 3).
        if self.bears.all.iter().any(|u| !matches!(u.plan, super::green_bear::UPlan::Leave { .. })) {
            self.gifts.next_offer -= dt;
            if self.gifts.next_offer <= 0.0 {
                self.gifts.next_offer = OFFER_EVERY.0 + (OFFER_EVERY.1 - OFFER_EVERY.0) * self.rng.unit();
                let free: Vec<usize> = (0..self.elves.len()).filter(|&i| Green::free_elf(&self.elves[i])).collect();
                if !free.is_empty() && self.gifts.all.len() < BOXES_MAX + 2 {
                    let i = free[self.rng.below(free.len() as u32) as usize];
                    let at = self.elves[i].p.at;
                    if let Some((tree, spot)) = self.under_pine(at, None) {
                        self.elves[i].plan = Plan::PlaceBox { tree, at: spot, since: None, regift: None, offer: true };
                    }
                }
            }
        }
        // who goes for a box
        for i in 0..self.elves.len() {
            if !Green::free_elf(&self.elves[i]) { continue; }
            let e = &self.elves[i];
            let cold = e.p.owns.as_ref().map_or(0.0, |(w, o)| e.p.worn.cold(w, *o)) - e.p.warmth > 0.15;
            let rate = if cold { SEEK_COLD } else { SEEK_IDLE };
            if self.rng.unit() >= rate * dt { continue; }
            let at = e.p.at;
            let pick = self.gifts.all.iter().filter(|b| b.free() && !b.offering && b.at.sub(at).len() < SEEK_NEAR)
                .filter(|b| !cold || b.inside.sort() == Sort::Clothing)
                .min_by(|a, b| a.at.sub(at).len().total_cmp(&b.at.sub(at).len())).map(|b| b.id);
            if let Some(gift) = pick {
                let id = self.elves[i].id;
                if let Some(b) = self.gifts.all.iter_mut().find(|b| b.id == gift) { b.claimed = Some(id); }
                self.elves[i].plan = Plan::OpenBox { gift, since: None };
            }
        }
        // claims and carries that lapsed
        for b in self.gifts.all.iter_mut() {
            if let Some(c) = b.claimed {
                if !self.elves.iter().any(|e| e.id == c && matches!(e.plan, Plan::OpenBox { gift, .. } if gift == b.id)) { b.claimed = None; }
            }
            if let Some(c) = b.held {
                match self.elves.iter().find(|e| e.id == c) {
                    Some(e) if matches!(e.plan, Plan::PlaceBox { regift: Some(g), .. } if g == b.id) => { b.at = e.p.at; }
                    Some(e) => { b.held = None; b.at = Vec2::new(e.p.at.x, e.p.at.y - 0.15); b.lift = self.ground.height(b.at.x, b.at.y); }
                    None => { b.held = None; }
                }
            }
            if let Some(c) = b.sat_in {
                if !self.elves.iter().any(|e| e.id == c && matches!(e.plan, Plan::BoxSit { gift, .. } if gift == b.id)) { b.sat_in = None; }
            }
        }
        // a sledding box carries its sitter down the slope
        for i in 0..self.elves.len() {
            if let Plan::BoxSit { gift, until, sled: true } = self.elves[i].plan {
                let t_left = until - now;
                if t_left < 3.5 && t_left > 0.5 {
                    let Some(k) = self.gifts.all.iter().position(|b| b.id == gift) else { continue };
                    let b = &mut self.gifts.all[k];
                    let v = Vec2::new(0.25 * (b.seed as f32).sin(), -SLED_SPEED);
                    let to = b.at.add(v.scale(dt));
                    b.at = Vec2::new(to.x, to.y.max(Z_NEAR - 0.2));
                    b.lift = self.ground.height(b.at.x, b.at.y);
                }
            }
        }
        // ignored boxes leave with the pan: off screen, gone
        let (cam, aspect) = (self.cam, self.aspect);
        let before = self.gifts.all.len();
        self.gifts.all.retain(|b| b.held.is_some() || b.sat_in.is_some() || b.claimed.is_some() || b.burn.is_some() || (b.at.x - cam.x).abs() < cam.half_width_at(b.at.y, aspect) + 0.6);
        self.tally.boxes_gone += (before - self.gifts.all.len()) as u32;
    }

    // roadmap: one elf at a box job (from think). PlaceBox: walk to the spot,
    // bend a moment, and there it is (new, or the carried fruitcake set
    // down). OpenBox: walk up, the flaps pop, the thing rises, then it acts on
    // what it found. BoxSit: snug till it's time to get out.
    pub(super) fn think_box(&mut self, i: usize) {
        let now = self.now;
        let (at, id) = (self.elves[i].p.at, self.elves[i].id);
        let wander = |g: &mut Green| { let to = g.random_spot(Some(id)); g.elves[i].plan = Plan::Wander { to }; };
        match self.elves[i].plan {
            Plan::PlaceBox { tree, at: spot, since, regift, offer } => match since {
                None => if Green::reached(at, spot, 0.06) { self.elves[i].plan = Plan::PlaceBox { tree, at: spot, since: Some(now), regift, offer }; },
                Some(t0) => if now - t0 > PLACE_FOR {
                    let lift = self.ground.height(spot.x, spot.y);
                    let put = Vec2::new(spot.x, spot.y + 0.22);
                    match regift.and_then(|g| self.gifts.all.iter().position(|b| b.id == g)) {
                        Some(k) => {
                            let b = &mut self.gifts.all[k];
                            b.held = None; b.at = put; b.lift = lift; b.tree = Some(tree); b.opened = None; b.taken = false;
                            self.tally.regifted += 1;
                        }
                        None => {
                            let id = self.gifts.next_id;
                            self.gifts.next_id += 1;
                            let inside = if offer { if self.rng.unit() < 0.5 { Inside::Honey } else { Inside::Fish } } else { Inside::roll(&mut self.rng) };
                            let mut b = GiftBox::new(id, put, lift, inside, Some(tree), &mut self.rng);
                            b.offering = offer;
                            if offer { self.tally.offerings += 1; }
                            self.gifts.all.push(b);
                            self.tally.boxes += 1;
                        }
                    }
                    wander(self);
                },
            },
            Plan::OpenBox { gift, since } => {
                let Some(k) = self.gifts.all.iter().position(|b| b.id == gift) else { wander(self); return };
                match since {
                    None => {
                        if self.gifts.all[k].held.is_some() || self.gifts.all[k].opened.is_some() { wander(self); return; }
                        if Green::reached(at, Green::before_box(self.gifts.all[k].at), 0.08) {
                            self.gifts.all[k].opened = Some(now);
                            self.elves[i].plan = Plan::OpenBox { gift, since: Some(now) };
                            self.tally.opened += 1;
                        }
                    }
                    Some(t0) => if now - t0 > OPEN_FOR { self.unbox(i, k); },
                }
            }
            Plan::BoxSit { until, .. } => if now > until { wander(self); },
            _ => {}
        }
    }

    // roadmap: what comes of it (see the file's head).
    fn unbox(&mut self, i: usize, k: usize) {
        use crate::feeling::looks;
        let now = self.now;
        let (at, id) = (self.elves[i].p.at, self.elves[i].id);
        let owner = self.elves[i].p.owns.as_ref().map(|w| w.1).unwrap_or(crate::wear::Owner(self.elves[i].design.seed));
        let feel = |g: &mut Green, look: crate::feeling::Pad, how: f32| { let e = &mut g.elves[i]; e.feeling = e.feeling.lerp(look, how); };
        let wander = |g: &mut Green| { let to = g.random_spot(Some(id)); g.elves[i].plan = Plan::Wander { to }; };
        let inside = self.gifts.all[k].inside.clone();
        let gift = self.gifts.all[k].id;
        let spot = self.gifts.all[k].at;
        let floor = self.ground.height(spot.x, spot.y);
        let mut taken = true;
        let garment = |kind: Kind, cloth: crate::fabric::Cloth, length: f32| crate::wear::Garment { kind, cloth, length, owner };
        match inside {
            Inside::Cap(c) => {
                let g = garment(Kind::Cap, c, 0.0);
                if self.elves[i].p.worn.wants(Kind::Cap) { let _ = self.elves[i].p.worn.put_on(g); feel(self, looks::SMUG, 0.5); }
                else { let vx = 0.3 * self.rng.signed(); self.launch(What::Garment(g), [spot.x, floor + 0.3, spot.y], [vx, 0.6, -0.2]); }
                self.tally.unboxed[0] += 1;
                wander(self);
            }
            Inside::Scarf(c) | Inside::Mittens(c) => {
                let scarf = matches!(self.gifts.all[k].inside, Inside::Scarf(_));
                let mut gs = vec![if scarf { garment(Kind::Scarf, c.clone(), 0.25 + 0.15 * self.rng.unit()) } else { garment(Kind::Mitten, c.clone(), 0.0) }];
                if !scarf { gs.push(garment(Kind::Mitten, c, 0.0)); }
                for g in gs { if let Err(g) = self.elves[i].p.worn.put_on(g) { self.one_too_many(i, g); } }
                feel(self, looks::DELIGHTED, 0.6);
                self.tally.unboxed[0] += 1;
                if matches!(self.elves[i].plan, Plan::OpenBox { .. }) { wander(self); }
            }
            Inside::Socks(c) => {
                // user: "they don't have feet or shoes, why would they want socks"
                let g = garment(Kind::Socks, c, 0.0);
                let vx = 0.4 * self.rng.signed();
                self.launch(What::Garment(g), [spot.x, floor + 0.3, spot.y], [vx, 0.5, -0.3]);
                feel(self, looks::SULKING, 0.85);
                self.tally.unboxed[1] += 1;
                wander(self);
            }
            Inside::Chocolate => { feel(self, looks::DELIGHTED, 0.9); self.tally.unboxed[2] += 1; wander(self); }
            Inside::Eggnog => {
                let e = &mut self.elves[i];
                e.p.warmth = 1.0;
                e.warm_until = now + WARM_HOLD;
                feel(self, looks::CONTENT, 0.8);
                self.tally.unboxed[2] += 1;
                wander(self);
            }
            Inside::Honey | Inside::Fish | Inside::Carrot | Inside::SnowmanBits => {
                // not for elves: a puzzled look, and it's left in the box (a bear's, a deer's)
                feel(self, crate::feeling::Pad::new(-0.1, 0.3, -0.2), 0.6);
                taken = false;
                self.tally.unboxed[3] += 1;
                wander(self);
            }
            Inside::Fruitcake => {
                // nobody wants it: shut it, take it somewhere else, leave it under another tree
                feel(self, looks::SULKING, 0.5);
                taken = false;
                match self.under_pine(at, Some(spot)).or_else(|| { let far = Vec2::new(at.x + 6.0 * self.rng.signed(), at.y); self.under_pine(far, Some(spot)) }) {
                    Some((tree, to)) => {
                        let b = &mut self.gifts.all[k];
                        b.opened = None; b.held = Some(id); b.claimed = None;
                        self.elves[i].plan = Plan::PlaceBox { tree, at: to, since: None, regift: Some(gift), offer: false };
                    }
                    None => wander(self),
                }
                self.tally.unboxed[4] += 1;
            }
            Inside::Snowballs => {
                let pid = 1_000_000 + gift;
                self.snowballs.piles.push(crate::snowball::Pile::new(pid, spot.x + 0.3, spot.y - 0.1, self.ground.height(spot.x + 0.3, spot.y - 0.1), 4));
                self.tally.unboxed[5] += 1;
                wander(self);
            }
            Inside::Coal => {
                // a lump of coal: off to the fire with it (or into the snow)
                self.elves[i].carry = Some(Carry::Coal);
                let fire = self.barrels.all.iter()
                    .filter(|b| (b.x - self.cam.x).abs() < 0.9 * self.cam.half_width_at(b.z, self.aspect) && (b.x - at.x).abs() < FIRE_RANGE)
                    .min_by(|a, b| (a.x - at.x).abs().total_cmp(&(b.x - at.x).abs()))
                    .map(|b| (b.id, Vec2::new(b.x + if at.x < b.x { -0.38 } else { 0.38 }, b.z + 0.15)));
                self.elves[i].plan = match fire {
                    Some((barrel, spot)) => Plan::Stoke { barrel, at: spot, since: None },
                    None => { self.elves[i].carry = None; self.launch(What::Coal, [at.x, floor + 0.4, at.y - 0.1], [0.0, 0.3, -0.2]); Plan::Idle { until: now + 3.0 } }
                };
                self.tally.unboxed[5] += 1;
            }
            Inside::Empty => {
                // the box is the present: in it goes, snug (and maybe down the hill)
                let secs = SIT_FOR.0 + (SIT_FOR.1 - SIT_FOR.0) * self.rng.unit();
                let sled = self.rng.unit() < SLED_CHANCE;
                self.gifts.all[k].sat_in = Some(id);
                self.elves[i].plan = Plan::BoxSit { gift, until: now + secs, sled };
                feel(self, looks::CONTENT, 0.7);
                self.tally.unboxed[6] += 1;
                if sled { self.tally.sleds += 1; }
            }
            Inside::Instrument(h) => {
                self.start_playing(i, h, true);
                self.tally.unboxed[7] += 1;
            }
            Inside::Mistletoe | Inside::Star | Inside::Tinsel => {
                // onto the tree it was under
                if let Some(tree) = self.gifts.all[k].tree {
                    if let Some(p) = self.grove.pines.iter_mut().find(|p| p.id == tree) {
                        match self.gifts.all[k].inside {
                            Inside::Mistletoe => p.mistletoe = true,
                            Inside::Tinsel => p.tinsel = true,
                            _ => p.odd_star = true,
                        }
                    }
                }
                feel(self, looks::DELIGHTED, 0.5);
                self.tally.unboxed[5] += 1;
                wander(self);
            }
        }
        if let Some(b) = self.gifts.all.get_mut(k) { if b.id == gift { b.taken = taken; b.claimed = None; } }
    }

    /// Where an elf sitting in a box is (glued to the box, a hair behind it so its front hides the legs).
    pub(super) fn box_seat(&self, gift: u64) -> Option<(Vec2, f32)> {
        self.gifts.all.iter().find(|b| b.id == gift).map(|b| (Vec2::new(b.at.x, b.at.y + 0.02), b.size))
    }
}

const KINDLE_EVERY: (f32, f32) = (60.0, 230.0); // between looks for a free elf near an opened, empty box, to take it to a fire (user, session 3)
const KINDLE_NEAR: f32 = 7.0;    // the elf, the box and the fire all within this
const KINDLE_AFTER: f32 = 20.0;  // a box opened this long ago (time for its sit, its sled run, its being looked at)
const BOX_BURN: f32 = 18.0;      // seconds for a box to sink out of sight into the flames

impl Green {
    // roadmap: the empty boxes to the fire (user, session 3: "elves to
    // occasionally drag open empty boxes to the burn barrel fire where the
    // empty box slowly sinks out of sight"). Now and then a free elf (not
    // winded) takes on an opened box with nothing in it (emptied, or empty
    // from the start) that nobody holds, sits in or has claimed, opened a
    // while back, with a fire near: it walks to the box, takes hold, and
    // drags it along behind (lighter than a pine: a steady, slower walk, no
    // winding). At the fire the box goes in over the barrel's back and sinks
    // over BOX_BURN, the flames flaring; then it's gone. An elf whose box or
    // fire is gone wanders off.
    pub(super) fn tend_kindling(&mut self, dt: f32) {
        let now = self.now;
        self.gifts.kindle.0 -= dt;
        if self.gifts.kindle.0 <= 0.0 {
            let r = self.gifts.kindle.1.unit();
            self.gifts.kindle.0 = KINDLE_EVERY.0 + (KINDLE_EVERY.1 - KINDLE_EVERY.0) * r;
            let taken: Vec<u64> = self.elves.iter().filter_map(|e| match e.plan { Plan::Kindle { gift, .. } => Some(gift), _ => None }).collect();
            let (cam, aspect) = (self.cam, self.aspect);
            let boxes: Vec<(u64, Vec2)> = self.gifts.all.iter()
                .filter(|b| b.opened.is_some_and(|t| now - t > KINDLE_AFTER) && (b.taken || matches!(b.inside, crate::giftbox::Inside::Empty)))
                .filter(|b| b.held.is_none() && b.sat_in.is_none() && b.claimed.is_none() && !b.offering && b.burn.is_none() && !taken.contains(&b.id))
                .filter(|b| (b.at.x - cam.x).abs() < cam.half_width_at(b.at.y, aspect))
                .map(|b| (b.id, b.at)).collect();
            for (gift, at) in boxes {
                let fire = self.barrels.all.iter().filter(|f| Vec2::new(f.x, f.z).sub(at).len() < KINDLE_NEAR)
                    .min_by(|a, b| Vec2::new(a.x, a.z).sub(at).len().total_cmp(&Vec2::new(b.x, b.z).sub(at).len())).map(|f| f.id);
                let Some(barrel) = fire else { continue };
                let on_screen = |p: Vec2| (p.x - cam.x).abs() < cam.half_width_at(p.y, aspect); // (one in the wings is on its way back)
                let elf = (0..self.elves.len()).filter(|&j| Green::free_elf(&self.elves[j]) && self.elves[j].winded_until < now && on_screen(self.elves[j].p.at) && self.elves[j].p.at.sub(at).len() < KINDLE_NEAR)
                    .min_by(|a, b| self.elves[*a].p.at.sub(at).len().total_cmp(&self.elves[*b].p.at.sub(at).len()));
                if let Some(j) = elf { self.elves[j].plan = Plan::Kindle { gift, barrel, grip: false }; break; }
            }
        }
        // towing: the box just behind its elf
        for j in 0..self.elves.len() {
            let Plan::Kindle { gift, barrel, grip } = self.elves[j].plan else { continue };
            let e_at = self.elves[j].p.at;
            let (Some(k), Some(f)) = (self.gifts.all.iter().position(|b| b.id == gift && b.burn.is_none() && b.held.is_none() && b.sat_in.is_none()), self.barrels.all.iter().find(|f| f.id == barrel)) else {
                let to = self.random_spot(Some(self.elves[j].id));
                self.elves[j].plan = Plan::Wander { to };
                continue;
            };
            let (fx, fz, fbase) = (f.x, f.z, f.base);
            let b_at = self.gifts.all[k].at;
            if !grip {
                if b_at.sub(e_at).len() < 0.4 {
                    self.elves[j].plan = Plan::Kindle { gift, barrel, grip: true };
                    self.gifts.all[k].tree = None; // not under its pine any more
                }
                continue;
            }
            let dir = if self.elves[j].p.yaw.sin() >= 0.0 { 1.0 } else { -1.0 };
            let to = Vec2::new(e_at.x - dir * 0.32, e_at.y + 0.05);
            let kk = 1.0 - (-5.0 * dt).exp();
            let b = &mut self.gifts.all[k];
            b.at = Vec2::new(b.at.x + (to.x - b.at.x) * kk, b.at.y + (to.y - b.at.y) * kk);
            b.lift = self.ground.height(b.at.x, b.at.y);
            if Vec2::new(fx, fz).sub(e_at).len() < 0.75 {
                // over the back of the barrel and in
                b.at = Vec2::new(fx, fz + 0.03);
                b.lift = fbase + crate::barrel::H;
                b.burn = Some(0.0);
                self.tally.boxes_burnt += 1;
                self.elves[j].plan = Plan::Idle { until: now + 3.0 + 3.0 * self.rng.unit() };
            }
        }
        // sinking into the flames
        let mut gone: Vec<u64> = Vec::new();
        for b in self.gifts.all.iter_mut() {
            let Some(t) = b.burn else { continue };
            let t = (t + dt / BOX_BURN).min(1.0);
            b.burn = Some(t);
            if let Some(f) = self.barrels.all.iter_mut().find(|f| (f.x - b.at.x).abs() < 0.05 && (f.z - b.at.y).abs() < 0.1) {
                f.flare = f.flare.max(0.5 + 0.4 * (1.0 - t));
                b.lift = f.base + crate::barrel::H - t * (0.13 * b.size + 0.06);
            }
            if t >= 1.0 { gone.push(b.id); }
        }
        if !gone.is_empty() { self.gifts.all.retain(|b| !gone.contains(&b.id)); }
    }
}
