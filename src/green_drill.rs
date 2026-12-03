// green_drill — penguins on parade in their own yard (user, session 3:
// "marching penguins breaking into and out of formation"; "if we sell
// penguins moving in 3x3 formations at right angles i think that's enough").
// A child of the green (it reaches the green's own fields).
//
// Nine idle penguins fall in: each slides or waddles to its place in a 3x3
// block, and they stand a beat, all facing the way they'll go. The block
// marches straight along the stage or up and down it; at each corner it
// halts, every penguin turns a right angle where it stands (a ripple, one
// rank after another: "right face!"), and they step off. The block never
// turns, only its penguins: a square grid squared to the world is the same
// grid facing any of the four ways. After a few legs they break ranks and
// mill about till the next drill.

use super::*;

const DRILL_PACE: f32 = 0.36;                   // its march (world units/s): a little under a waddle, so all keep step
const DRILL_DX: f32 = 0.7;                      // its files apart (across)...
const DRILL_DZ: f32 = 1.0;                      // ...and its ranks (in depth: the slope foreshortens them)
const DRILL_LEGS: (u8, u8) = (4, 8);            // legs before it breaks ranks
const LEG_X: (f32, f32) = (2.0, 4.5);           // a leg's length across...
const LEG_Z: (f32, f32) = (1.2, 2.6);           // ...and up or down the slope
const HALT: f32 = 1.1;                          // a corner: halt, turn, step off (s)
const TURN_AT: f32 = 0.3;                       // ...the first penguin turns this far into the halt...
const TURN_RIPPLE: f32 = 0.06;                  // ...each next one this much later
const FALL_IN_FOR: f32 = 40.0;                  // gathering: it steps off after this, whoever isn't in place yet
const IN_PLACE: f32 = 0.12;                     // near enough its spot to count as fallen in
const READY_FOR: f32 = 1.5;                     // fallen in, it stands this beat before stepping off
const DRILL_REST: (f32, f32) = (12.0, 30.0);    // between drills
const FIRST_DRILL: f32 = 10.0;
const DRILL_SIZE: usize = 9;
const PINE_CLEAR: f32 = 0.45;                   // a block keeps this clear of a pine's trunk
const DRILL_LEAST: usize = 6;                   // fewer left in ranks (the crook, say), it breaks up
// the snowball battle after parade (user, session 3: "Snowball fights. They should all make a pile of 6 snowballs
// and then fight"; "Penguins doing volleys free for or along lines is fun. A formation taking out stragglers that
// never got in the 3x3 is fun. Penguins with a target is funny, and Great Bear allows play")
const BATTLE: f32 = 0.6;                        // a drill ends in a battle this often
const LINES_APART: f32 = 3.2;                   // the two lines face each other this far apart (across)
const LINE_GAP: f32 = 0.55;                     // penguins in a line this far apart (in depth)
const FORM_FOR: f32 = 7.0;                      // forming up (s)
const BUILD_FOR: f32 = 6.0;                     // each builds its pile of six (s)
const VOLLEY_GAP: f32 = 1.4;                    // one side's volley to the other's
const VOLLEYS: (u8, u8) = (4, 8);
const MELEE: f32 = 0.35;                        // discipline breaks down into a free-for-all this often...
const MELEE_FOR: (f32, f32) = (6.0, 11.0);      // ...for this long
const STRAGGLER: f32 = 0.25;                    // a throw goes at a penguin not in the battle (or an elf) this often
const PEN_AIM: f32 = 0.9;                       // a penguin's throw misses by up to this (world units): most volleys mostly miss
const PILES_MOST: usize = 20;                   // more piles than this in the yard: the oldest melts

#[derive(Clone, Copy, Debug, PartialEq)]
enum DState { Gather { since: f32, ready: Option<f32> }, March, Halt { since: f32, next: Vec2 } }

pub(super) struct Drill {
    pub(super) id: u64,
    pub(super) at: Vec2,      // the middle of the block (x, z)
    pub(super) head: Vec2,    // the way it faces: one of (±1, 0), (0, ±1)
    state: DState,
    leg_to: Vec2,             // where this leg ends (its middle)
    legs_left: u8,
}

pub(super) struct Drills { pub(super) all: Vec<Drill>, next: f32, next_id: u64, pub(super) battles: Vec<Battle> }

impl Drills {
    pub(super) fn new() -> Drills { Drills { all: Vec::new(), next: FIRST_DRILL, next_id: 1, battles: Vec::new() } }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum BState { Form, Build, Volley { side: u8, left: u8 }, Melee { until: f32 } }

/// A snowball battle: its two lines (penguin ids), where they stand, how far on it is.
pub(super) struct Battle {
    pub(super) id: u64,
    pub(super) mid: Vec2,
    lines: [Vec<u64>; 2],      // who's in each line now
    roster: [Vec<u64>; 2],     // ...and who belongs (a hit one toboggans off, then waddles back into its place)
    back: Vec<(u64, f32)>,     // hit ones, and when they rejoin
    pub(super) state: BState,
    since: f32,
    next: f32,
}

/// Slot k's place relative to the block's middle (files across, ranks in depth; squared to the world).
fn offset(slot: u8) -> Vec2 { Vec2::new(((slot % 3) as f32 - 1.0) * DRILL_DX, ((slot / 3) as f32 - 1.0) * DRILL_DZ) }

impl Green {
    /// Where a drilled penguin should be, and which way it should face (None: not this drill's, or it's gone).
    pub(super) fn drill_spot(&self, drill: u64, slot: u8) -> Option<(Vec2, Vec2)> {
        let d = self.drills.all.iter().find(|d| d.id == drill)?;
        let face = match d.state {
            // the ripple: the front rank first (as it faces), then the next
            DState::Halt { since, next } => {
                let rank = { let o = offset(slot); -(o.x * d.head.x / DRILL_DX + o.y * d.head.y / DRILL_DZ) + 1.0 }; // 0 front .. 2 back
                let file = (slot % 3) as f32;
                if self.now - since > TURN_AT + TURN_RIPPLE * (3.0 * rank + file) { next } else { d.head }
            }
            _ => d.head,
        };
        Some((d.at.add(offset(slot)), face))
    }

    // roadmap: the drills, each frame (their yard only). None on and its
    // rest over: nine idle penguins (upright; the crook waits till they're done)
    // nearest a spot mid-stage are drafted, each to the nearest open slot.
    // Then by state: gathering till all are in place (or FALL_IN_FOR), a
    // beat, and off; marching, the block's middle moves along its head at
    // DRILL_PACE to the leg's end; there, legs left, a halt and a right
    // angle (choose_turn); none left, it breaks ranks. Members gone or
    // pulled away (knocked over, the crook) are let go; too few, it breaks.
    pub(super) fn tend_drills(&mut self, dt: f32) {
        let now = self.now;
        if self.yard != Yard::Penguins { return; }
        // the roll: who's still in ranks
        let mut done: Vec<u64> = Vec::new();
        for d in &self.drills.all {
            let n = self.penguins.iter().filter(|p| matches!(p.plan, PPlan::March { drill, .. } if drill == d.id) && p.body.knocked <= 0.0).count();
            if n < DRILL_LEAST { done.push(d.id); }
        }
        for id in done { self.break_ranks(id); }
        // falling in
        if self.drills.all.is_empty() && now > self.drills.next {
            let idle: Vec<usize> = (0..self.penguins.len()).filter(|&i| {
                let p = &self.penguins[i];
                p.linger && p.body.knocked <= 0.0 && matches!(p.plan, PPlan::Loiter { .. } | PPlan::Mill { .. })
            }).collect();
            if idle.len() >= DRILL_LEAST { self.fall_in(idle); } else { self.drills.next = now + 5.0; }
        }
        // latecomers: an idle penguin falls into an empty place (hurrying after the block, sliding if far)
        if let Some(d) = self.drills.all.first() {
            let (id, at) = (d.id, d.at);
            let taken: Vec<u8> = self.penguins.iter().filter_map(|p| match p.plan { PPlan::March { drill, slot } if drill == id => Some(slot), _ => None }).collect();
            let open: Vec<u8> = (0..DRILL_SIZE as u8).filter(|k| !taken.contains(k)).collect();
            let late = (0..self.penguins.len()).filter(|&i| { let p = &self.penguins[i]; p.linger && p.body.knocked <= 0.0 && matches!(p.plan, PPlan::Loiter { .. } | PPlan::Mill { .. }) })
                .min_by(|&a, &b| self.penguins[a].body.at.sub(at).len().total_cmp(&self.penguins[b].body.at.sub(at).len()));
            if let (Some(i), false) = (late, open.is_empty()) {
                let p = self.penguins[i].body.at;
                let slot = *open.iter().min_by(|a, b| at.add(offset(**a)).sub(p).len().total_cmp(&at.add(offset(**b)).sub(p).len())).unwrap();
                self.penguins[i].plan = PPlan::March { drill: id, slot };
                self.tally.fell_in_late += 1;
            }
        }
        for k in 0..self.drills.all.len() {
            let id = self.drills.all[k].id;
            match self.drills.all[k].state {
                DState::Gather { since, ready } => {
                    let all_in = self.penguins.iter().filter_map(|p| match p.plan { PPlan::March { drill, slot } if drill == id => Some((p, slot)), _ => None })
                        .all(|(p, slot)| p.body.at.sub(self.drills.all[k].at.add(offset(slot))).len() < IN_PLACE && p.body.upright());
                    let d = &mut self.drills.all[k];
                    match ready {
                        None if all_in || now - since > FALL_IN_FOR => d.state = DState::Gather { since, ready: Some(now + READY_FOR) },
                        Some(t) if now > t => { d.state = DState::March; self.tally.drill_legs += 1; }
                        _ => {}
                    }
                }
                DState::March => {
                    let d = &mut self.drills.all[k];
                    let step = DRILL_PACE * dt;
                    let left = d.leg_to.sub(d.at);
                    let ahead = left.x * d.head.x + left.y * d.head.y;
                    if ahead <= step {
                        d.at = d.leg_to;
                        d.legs_left = d.legs_left.saturating_sub(1);
                        if d.legs_left == 0 { self.break_ranks(id); continue; }
                        let next = self.choose_turn(k);
                        self.drills.all[k].state = DState::Halt { since: now, next };
                    } else {
                        d.at = d.at.add(d.head.scale(step));
                    }
                }
                DState::Halt { since, next } => {
                    if now - since > HALT {
                        let leg = self.leg_for(self.drills.all[k].at, next);
                        let d = &mut self.drills.all[k];
                        d.head = next;
                        d.leg_to = d.at.add(next.scale(leg));
                        d.state = DState::March;
                        self.tally.drill_legs += 1;
                        self.tally.drill_turns += 1;
                    }
                }
            }
        }
    }

    // roadmap: falling in. A spot mid-stage with room for a leg either way
    // on both axes; the idle penguins nearest it (up to nine; latecomers fill
    // the rest as they come), slots filled from
    // nearest penguin to nearest open slot (so few cross the block). Its
    // first heading: across or up/down the slope at random, whichever way
    // has room. They come at their own gait (a belly-slide if far).
    fn fall_in(&mut self, idle: Vec<usize>) {
        let now = self.now;
        let z = Z_NEAR + 1.4 + (Z_FAR - Z_NEAR - 2.6) * self.rng.unit();
        let hw = self.cam.half_width_at(z, self.aspect);
        let at = Vec2::new(self.cam.x + 0.35 * hw * self.rng.signed(), z);
        let mut pool = idle;
        pool.sort_by(|&a, &b| self.penguins[a].body.at.sub(at).len().total_cmp(&self.penguins[b].body.at.sub(at).len()));
        pool.truncate(DRILL_SIZE);
        let id = self.drills.next_id;
        self.drills.next_id += 1;
        let mut open: Vec<u8> = (0..DRILL_SIZE as u8).collect();
        for &i in &pool {
            let p = self.penguins[i].body.at;
            let (j, _) = open.iter().enumerate().min_by(|a, b| at.add(offset(*a.1)).sub(p).len().total_cmp(&at.add(offset(*b.1)).sub(p).len())).unwrap();
            let slot = open.remove(j);
            self.penguins[i].plan = PPlan::March { drill: id, slot };
        }
        let heads = [Vec2::new(1.0, 0.0), Vec2::new(-1.0, 0.0), Vec2::new(0.0, 1.0), Vec2::new(0.0, -1.0)];
        let mut head = heads[self.rng.below(4) as usize];
        if self.room(at, head) < if head.x != 0.0 { LEG_X.0 } else { LEG_Z.0 } { head = head.scale(-1.0); }
        let legs = DRILL_LEGS.0 + self.rng.below((DRILL_LEGS.1 - DRILL_LEGS.0 + 1) as u32) as u8;
        let leg = self.leg_for(at, head);
        self.drills.all.push(Drill { id, at, head, state: DState::Gather { since: now, ready: None }, leg_to: at.add(head.scale(leg)), legs_left: legs });
        self.tally.drills += 1;
    }

    /// How long a leg from `at` along `head` can be, kept on the stage and the screen (0.0 or less: no room).
    fn leg_for(&mut self, at: Vec2, head: Vec2) -> f32 {
        let (lo, hi) = if head.x != 0.0 { LEG_X } else { LEG_Z };
        let want = lo + (hi - lo) * self.rng.unit();
        self.room(at, head).min(want)
    }

    // roadmap: room for the block's middle along `head` from `at`: to the
    // screen's sides (inside a margin) or the stage's depth, and short of the
    // first standing pine in the strip the block sweeps (its half-width
    // across the march, plus PINE_CLEAR), so it never marches into a tree.
    fn room(&self, at: Vec2, head: Vec2) -> f32 {
        let open = if head.x != 0.0 {
            let hw = self.cam.half_width_at(at.y, self.aspect);
            let edge = self.cam.x + head.x * (0.7 * hw - DRILL_DX);
            head.x * (edge - at.x)
        } else {
            let (near, far) = (Z_NEAR + 0.4 + DRILL_DZ, Z_FAR - 0.5 - DRILL_DZ);
            if head.y > 0.0 { far - at.y } else { at.y - near }
        };
        let side = Vec2::new(-head.y, head.x);
        let (half_across, half_along) = if head.x != 0.0 { (DRILL_DZ, DRILL_DX) } else { (DRILL_DX, DRILL_DZ) };
        self.grove.pines.iter().filter(|p| p.up).map(|p| {
            let d = Vec2::new(p.x, p.z).sub(at);
            let (ahead, across) = (d.x * head.x + d.y * head.y, (d.x * side.x + d.y * side.y).abs());
            if ahead > 0.0 && across < half_across + PINE_CLEAR { ahead - half_along - PINE_CLEAR } else { f32::INFINITY }
        }).fold(open, f32::min)
    }

    // roadmap: a corner. Left or right face at random; if that way has no
    // room for a short leg, the other; neither, about face (it came that
    // way, so there's room behind).
    fn choose_turn(&mut self, k: usize) -> Vec2 {
        let (at, h) = (self.drills.all[k].at, self.drills.all[k].head);
        let (left, right) = (Vec2::new(-h.y, h.x), Vec2::new(h.y, -h.x));
        let (a, b) = if self.rng.unit() < 0.5 { (left, right) } else { (right, left) };
        let min = |v: Vec2| if v.x != 0.0 { LEG_X.0 } else { LEG_Z.0 };
        if self.room(at, a) >= min(a) { a } else if self.room(at, b) >= min(b) { b } else { h.scale(-1.0) }
    }

    /// Fall out: each to a waddle about near where it stood, the drill gone, the next a rest away.
    fn break_ranks(&mut self, id: u64) {
        let now = self.now;
        for i in 0..self.penguins.len() {
            if !matches!(self.penguins[i].plan, PPlan::March { drill, .. } if drill == id) { continue; }
            let at = self.penguins[i].body.at;
            let to = Vec2::new(at.x + 1.2 * self.rng.signed(), (at.y + 0.8 * self.rng.signed()).clamp(Z_NEAR, Z_FAR));
            self.penguins[i].plan = if self.rng.unit() < 0.5 { PPlan::Mill { to } } else { PPlan::Loiter { until: now + 1.0 + 3.0 * self.rng.unit() } };
        }
        let mid = self.drills.all.iter().find(|d| d.id == id).map(|d| d.at);
        if let (Some(mid), true) = (mid, self.rng.unit() < BATTLE) { self.start_battle(id, mid); }
        self.drills.all.retain(|d| d.id != id);
        self.drills.next = now + DRILL_REST.0 + (DRILL_REST.1 - DRILL_REST.0) * self.rng.unit();
        self.tally.broke_ranks += 1;
    }

    #[cfg(test)]
    pub(super) fn drill_report(&self) -> Vec<(Vec2, bool)> { self.drills.all.iter().map(|d| (d.head, d.state == DState::March)).collect() }
}

impl Green {
    // roadmap: a battle. The drill's penguins (just fallen out) split into
    // two lines facing each other across LINES_APART, each line spread in
    // depth (kept on the stage and the screen). Form up; build (each scoops
    // a pile of six at its feet, flippers going); then volleys, one line all
    // at once and the other answering; sometimes it all breaks down into a
    // free-for-all. Hit, a penguin's out (it toboggans off: penguin_struck).
    // Over with its volleys, or its melee, or too few left: each wanders off.
    fn start_battle(&mut self, drill: u64, mid: Vec2) {
        let now = self.now;
        let mut ids: Vec<u64> = self.penguins.iter().filter(|p| matches!(p.plan, PPlan::Mill { .. } | PPlan::Loiter { .. }) && p.body.upright() && p.body.at.sub(mid).len() < 4.0).map(|p| p.body.id).collect();
        if ids.len() < 4 { return; }
        // left of the middle to one line, right to the other (so nobody crosses the field), evened up
        ids.sort_by(|a, b| {
            let x = |id: &u64| self.penguins.iter().find(|p| p.body.id == *id).map_or(0.0, |p| p.body.at.x);
            x(a).total_cmp(&x(b))
        });
        let half = ids.len() / 2;
        let lines = [ids[..half].to_vec(), ids[half..].to_vec()];
        let hw = self.cam.half_width_at(mid.y, self.aspect);
        let mid = Vec2::new(mid.x.clamp(self.cam.x - 0.75 * hw + 0.5 * LINES_APART, self.cam.x + 0.75 * hw - 0.5 * LINES_APART), mid.y.clamp(Z_NEAR + 1.2, Z_FAR - 1.2));
        // a field clear of pines: of a few places near, the one whose two lines (and the ground between) have fewest
        // pines on or just in front of them (a line behind a trunk is a battle nobody sees)
        let n = half.max(ids.len() - half) as f32;
        let span = 0.5 * n * LINE_GAP + 0.6;
        let crowd = |m: Vec2| self.grove.pines.iter().filter(|p| p.up && (p.z - m.y).abs() < span + 0.8 && p.x > m.x - 0.5 * LINES_APART - 0.6 && p.x < m.x + 0.5 * LINES_APART + 0.6).count();
        let mid = [0.0f32, 1.5, -1.5, 3.0, -3.0, 4.5, -4.5].iter()
            .map(|dx| Vec2::new((mid.x + dx).clamp(self.cam.x - 0.75 * hw + 0.5 * LINES_APART, self.cam.x + 0.75 * hw - 0.5 * LINES_APART), mid.y))
            .min_by_key(|m| crowd(*m)).unwrap_or(mid);
        let id = drill | (1 << 40);
        for p in self.penguins.iter_mut().filter(|p| ids.contains(&p.body.id)) { p.plan = PPlan::Fight { battle: id }; }
        self.drills.battles.push(Battle { id, mid, roster: lines.clone(), lines, back: Vec::new(), state: BState::Form, since: now, next: now + FORM_FOR });
        self.tally.battles += 1;
    }

    /// Where a penguin stands in its battle, and which way it faces (the other line).
    pub(super) fn fight_spot(&self, battle: u64, pid: u64) -> Option<(Vec2, Vec2)> {
        let b = self.drills.battles.iter().find(|b| b.id == battle)?;
        let (side, k) = (0..2).find_map(|s| b.roster[s].iter().position(|q| *q == pid).map(|k| (s, k)))?;
        let n = b.roster[side].len();
        let x = b.mid.x + if side == 0 { -0.5 } else { 0.5 } * LINES_APART;
        let z = b.mid.y + (k as f32 - 0.5 * (n as f32 - 1.0)) * LINE_GAP;
        Some((Vec2::new(x, z), Vec2::new(if side == 0 { 1.0 } else { -1.0 }, 0.0)))
    }

    pub(super) fn tend_battles(&mut self) {
        let now = self.now;
        for k in (0..self.drills.battles.len()).rev() {
            let id = self.drills.battles[k].id;
            // whoever's still in it (hit ones are out)
            // the hit ones waddle back into their places when they've picked themselves up
            let due: Vec<u64> = self.drills.battles[k].back.iter().filter(|(_, t)| now >= *t).map(|(q, _)| *q).collect();
            for q in &due {
                if let Some(p) = self.penguins.iter_mut().find(|p| p.body.id == *q && matches!(p.plan, PPlan::Loiter { .. } | PPlan::Mill { .. } | PPlan::Flee { .. })) {
                    p.plan = PPlan::Fight { battle: id };
                    self.tally.rejoined += 1;
                }
            }
            self.drills.battles[k].back.retain(|(q, _)| !due.contains(q));
            let in_it = |g: &Green, q: u64| g.penguins.iter().any(|p| p.body.id == q && p.plan == PPlan::Fight { battle: id });
            let lines: [Vec<u64>; 2] = [0, 1].map(|s| self.drills.battles[k].roster[s].iter().copied().filter(|q| in_it(self, *q)).collect());
            self.drills.battles[k].lines = lines.clone();
            let over = (lines[0].is_empty() || lines[1].is_empty()) && self.drills.battles[k].back.is_empty();
            let state = self.drills.battles[k].state;
            let next = self.drills.battles[k].next;
            if over { self.end_battle(k); continue; }
            match state {
                BState::Form => if now >= next {
                    // each builds its pile of six where it stands
                    for s in 0..2 { for q in &lines[s] {
                        if let Some((spot, face)) = self.fight_spot(id, *q) {
                            let at = spot.add(face.scale(0.3));
                            let base = self.ground.height(at.x, at.y);
                            let pid = (1u64 << 41) | *q;
                            self.snowballs.piles.retain(|p| p.id != pid);
                            self.snowballs.piles.push(crate::snowball::Pile::new(pid, at.x, at.y, base, 0));
                        }
                    } }
                    self.cap_piles();
                    let b = &mut self.drills.battles[k];
                    b.state = BState::Build;
                    b.since = now;
                    b.next = now + BUILD_FOR;
                },
                BState::Build => {
                    // the piles grow a ball at a time, flippers scooping
                    let grown = (((now - self.drills.battles[k].since) / BUILD_FOR) * 6.0).ceil().clamp(0.0, 6.0) as u8;
                    for s in 0..2 { for q in &lines[s] {
                        let pid = (1u64 << 41) | *q;
                        if let Some(p) = self.snowballs.piles.iter_mut().find(|p| p.id == pid) {
                            if p.balls < grown { p.add(grown - p.balls); if let Some(pg) = self.penguins.iter_mut().find(|pg| pg.body.id == *q) { pg.body.flap_now(); } }
                        }
                    } }
                    if now >= next {
                        let left = VOLLEYS.0 + self.rng.below((VOLLEYS.1 - VOLLEYS.0 + 1) as u32) as u8;
                        let b = &mut self.drills.battles[k];
                        b.state = BState::Volley { side: (now * 7.0) as u8 % 2, left };
                        b.next = now + 0.6;
                    }
                }
                BState::Volley { side, left } => if now >= next {
                    // the whole line throws at once
                    for q in lines[side as usize].clone() { self.penguin_throw(id, q, &lines[1 - side as usize]); }
                    self.tally.pen_volleys += 1;
                    let b = &mut self.drills.battles[k];
                    if left <= 1 {
                        self.end_battle(k);
                    } else if self.rng.unit() < MELEE * 0.25 {
                        let until = now + MELEE_FOR.0 + (MELEE_FOR.1 - MELEE_FOR.0) * self.rng.unit();
                        let b = &mut self.drills.battles[k];
                        b.state = BState::Melee { until };
                        b.next = now + 0.3;
                        self.tally.melees += 1;
                    } else {
                        b.state = BState::Volley { side: 1 - side, left: left - 1 };
                        b.next = now + VOLLEY_GAP;
                    }
                },
                BState::Melee { until } => {
                    if now >= until { self.end_battle(k); continue; }
                    if now >= next {
                        // anyone, at anyone, whenever: one throw every fraction of a second
                        let s = self.rng.below(2) as usize;
                        if !lines[s].is_empty() {
                            let q = lines[s][self.rng.below(lines[s].len() as u32) as usize];
                            self.penguin_throw(id, q, &lines[1 - s]);
                        }
                        self.drills.battles[k].next = now + 0.15 + 0.35 * self.rng.unit();
                    }
                }
            }
        }
    }

    // roadmap: a penguin's throw. A ball from its own pile (none left: it
    // can't), the flipper flung; at someone in the other line, or now and
    // then (STRAGGLER) at a penguin that never fell in (the formation taking
    // out stragglers) or an elf about (a target: play, even under the Great
    // Bear). Its balls carry PEN_THROWN so it can't hit itself.
    fn penguin_throw(&mut self, battle: u64, q: u64, foes: &[u64]) {
        let pid = (1u64 << 41) | q;
        let Some(pile) = self.snowballs.piles.iter_mut().find(|p| p.id == pid && p.has_balls()) else { return };
        pile.balls -= 1;
        let Some(i) = self.penguins.iter().position(|p| p.body.id == q) else { return };
        let me = self.penguins[i].body.middle();
        let others: Vec<[f32; 3]> = self.penguins.iter().filter(|p| !matches!(p.plan, PPlan::Fight { .. }) && p.body.upright() && p.body.fade > 0.5 && Vec2::new(p.body.at.x - me[0], p.body.at.y - me[2]).len() < 7.0)
            .map(|p| p.body.middle())
            .chain(self.elves.iter().filter(|e| !e.down() && e.p.fade > 0.5 && Vec2::new(e.p.at.x - me[0], e.p.at.y - me[2]).len() < 7.0).map(|e| [e.p.at.x, e.p.lift + 0.5, e.p.at.y]))
            .chain(self.guests.musk.iter().filter(|m| Vec2::new(m.at.x - me[0], m.at.y - me[2]).len() < 7.0).map(|m| m.middle())) // and the muskox, standing there asking for it
            .collect();
        let target = if !others.is_empty() && self.rng.unit() < STRAGGLER {
            self.tally.straggler_shots += 1;
            Some(others[self.rng.below(others.len() as u32) as usize])
        } else if !foes.is_empty() {
            let f = foes[self.rng.below(foes.len() as u32) as usize];
            self.penguins.iter().find(|p| p.body.id == f).map(|p| p.body.middle())
        } else { None };
        let Some(to) = target else { return };
        let from = [me[0], me[1] + 0.15, me[2]];
        let ball = crate::snowball::Ball::thrown(from, to, PEN_AIM, &mut self.rng, q | PEN_THROWN, 0, 0);
        self.snowballs.flying.push(ball);
        self.penguins[i].body.flap_now();
        self.tally.pen_throws += 1;
        let _ = battle;
    }

    fn end_battle(&mut self, k: usize) {
        let now = self.now;
        let id = self.drills.battles[k].id;
        for p in self.penguins.iter_mut().filter(|p| p.plan == PPlan::Fight { battle: id }) {
            let at = p.body.at;
            p.plan = PPlan::Mill { to: Vec2::new(at.x + 1.5 * if (p.body.id % 2) == 0 { 1.0 } else { -1.0 }, at.y) };
        }
        let _ = now;
        self.drills.battles.remove(k);
    }

    // roadmap: a penguin hit by a snowball topples onto its belly and
    // toboggans away (out of any battle it was in), a little way off.
    pub(super) fn penguin_struck(&mut self, j: usize) {
        let now = self.now;
        let at = self.penguins[j].body.at;
        if let PPlan::Fight { battle } = self.penguins[j].plan {
            let (q, back) = (self.penguins[j].body.id, now + 5.0 + 3.0 * self.rng.unit());
            if let Some(b) = self.drills.battles.iter_mut().find(|b| b.id == battle) { b.back.push((q, back)); }
        }
        let away = if self.rng.unit() < 0.5 { 1.0 } else { -1.0 };
        let hw = self.cam.half_width_at(at.y, self.aspect);
        let to = Vec2::new((at.x + away * (1.5 + 1.5 * self.rng.unit())).clamp(self.cam.x - 0.9 * hw, self.cam.x + 0.9 * hw), (at.y + 0.6 * self.rng.signed()).clamp(Z_NEAR, Z_FAR));
        let p = &mut self.penguins[j];
        p.body.tilt_to = crate::penguin::LIE;
        p.plan = PPlan::Flee { to };
        self.tally.pen_hits += 1;
    }

    // roadmap: piles past PILES_MOST (user: "more than 20 snowball piles on
    // the screen results in pile fade away"): the oldest starts melting.
    pub(super) fn cap_piles(&mut self) {
        let live: Vec<usize> = (0..self.snowballs.piles.len()).filter(|&i| self.snowballs.piles[i].fade() == 0.0).collect();
        if live.len() <= PILES_MOST { return; }
        let mut by_age = live;
        by_age.sort_by(|a, b| self.snowballs.piles[*b].age.total_cmp(&self.snowballs.piles[*a].age));
        for &i in by_age.iter().take(self.snowballs.piles.len().min(by_age.len()) - PILES_MOST) {
            let p = &mut self.snowballs.piles[i];
            p.age = crate::snowball::PILE_LIFE + 1.0; // spent: it melts (from now: no balls to be had)
            p.spent_for = p.spent_for.max(1e-3);
        }
    }
}
