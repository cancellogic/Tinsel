// green_den — the three bears at home (user, session 3: "cozy bear den
// life and the hunt when prey arrives.. because polar bears are polar
// bears"). A child of green_bear (it reaches the bears' own fields).
//
// Their yard has a den: a snow dome upslope with a dark mouth, and the pan
// keeps it in view. Bears come out of it (fading out of the dark, head
// first, toward us) and go back in to sleep (back to us, fading into the
// dark): that's their coming and going. Between, the cozy round: sitting
// about, wandering, scratching their backs on any pine (now and then it
// goes over, and pops back up: no elves here to haul it), snow friends,
// and when two meet, a nose-rub and paper hearts.
//
// Then prey wanders in. Every bear goes after a deer; two after a penguin;
// for an elf (not especially good eating), often none, now and then one.
// The rest sit up and watch. The hunters stalk low and slow; within reach,
// or the moment the prey sees them, they charge. Caught: the maul, the red
// skirt, and afterwards one bear drags the skirt under a pine to keep the
// den tidy. Got away (out of sight, or the charge spent): the whole den
// sits down and weeps (user: "not catching prey sets off group tears").

use super::*;

const DEN_Z: f32 = 6.3;                         // the den's depth (upslope, the stage in front of it)
const DEN_CLEAR: f32 = 2.2;                     // no pine grows this near it
const PAN_REACH: f32 = 0.3;                     // the pan swings no more than this share of a half-screen from the den
const EMERGE_FOR: f32 = 1.6;                    // fading out of the dark (s)...
const MOUTH_OUT: f32 = 1.1;                     // ...walking this far out in front of the mouth
const INSIDE: f32 = 0.15;                       // where a bear is when it's in (just behind the mouth's face)
const DEN_ROOM_PACE: f32 = 1.0 / 0.3;           // between one bear going in and the next coming out: the green's gap (undoing the yard's 0.3)
pub(super) const NOTICE: f32 = 8.0;             // prey this near a bear, on screen, starts a hunt
const STALK: f32 = 0.45;                        // a stalk's creep (world units/s)...
const CHARGE: f32 = 2.4;                        // ...a charge
const CHARGE_AT: f32 = 2.4;                     // stalked this near unseen, it charges
const ALERT_NEAR: f32 = 5.0;                    // the prey may see a stalker this near...
const ALERT_RATE: f32 = 0.4;                    // ...this often a second
const CHARGE_FOR: f32 = 4.0;                    // a charge spends itself
const HUNT_REST: (f32, f32) = (90.0, 180.0);    // after a hunt (caught or not), the den lets prey be this long
const CATCH: f32 = 0.6;
const ELF_NONE: f32 = 0.65;                     // an elf: nobody can be bothered this often (else one goes)
const GAZE_FOR: f32 = 8.0;
const WEEP_FOR: (f32, f32) = (8.0, 14.0);
const NUZZLE: f32 = 0.15;                       // two bears meeting nose-rub this often...
const NUZZLE_NEAR: f32 = 5.0;
const NUZZLE_FOR: (f32, f32) = (8.0, 14.0);
const ELF_VISIT_GAP: (f32, f32) = (600.0, 1200.0); // an elf wanders into the den yard about this often...
const ELF_VISIT_FOR: (f32, f32) = (150.0, 360.0);  // ...for this long (then it goes, as elves do)...
const CROOK_AT: f32 = 420.0;                    // ...and still here at seven minutes, the crook comes for it (user: "a kindness")
const TOPPLE_HOME: f32 = 0.12;                  // a back-scratch topples a den pine this often (it always pops back)

pub(super) struct DenLife {
    pub(super) at: Option<Vec2>,
    pub(super) base: f32,
    hunt: Option<(Prey, f32)>,  // what's being hunted, since when
    alerted: bool,              // it's seen them: every hunter charges
    tears: bool,                // the one that got away (a hunter gave up): the den weeps
    caught: bool,               // ...or it didn't
    passed: Vec<Prey>,          // got away, or not worth it: not hunted again
    rest_until: f32,            // no new hunt before this
    nuzzles: Vec<(u64, u64, f32)>, // nose-rubs due: (bear, with, until)
}

impl DenLife {
    pub(super) fn new() -> DenLife { DenLife { at: None, base: 0.0, hunt: None, alerted: false, tears: false, caught: false, passed: Vec::new(), rest_until: 0.0, nuzzles: Vec::new() } }
}

/// How a den plan moves a bear this step (as tend_one_bear's locals).
pub(super) struct Move { pub(super) target: Option<(Vec2, f32)>, pub(super) stance: Stance, pub(super) face: Option<f32>, pub(super) sniff: f32, pub(super) look: f32 }

impl Green {
    /// Whether the den's hunting an elf just now (tests: the Great Bear's friends).
    #[cfg(test)]
    pub(in crate::green) fn den_hunting_elf(&self) -> bool { matches!(self.bears.den.hunt, Some((Prey::Elf(_), _))) }

    pub(super) fn den_yard(&self) -> bool { self.yard == crate::scene::Yard::Bears }

    // roadmap: the den, once per step before the bears move. Its first step
    // in the yard: the den is dug a little upslope of the middle (pines too
    // near it never grow), and two bears are already out, one sitting by the
    // mouth, one about. Then: nose-rubs due are started; a hunt that's over
    // (no hunter left) ends in tears or not; with no hunt on, the nearest
    // prey on screen within NOTICE of a free bear starts one.
    pub(in crate::green) fn tend_den(&mut self) {
        let now = self.now;
        if !self.den_yard() { return; }
        if self.bears.den.at.is_none() {
            let at = Vec2::new(self.cam.x + 0.15 * self.cam.half_width_at(DEN_Z, self.aspect) * self.rng.signed(), DEN_Z);
            self.bears.den.at = Some(at);
            self.bears.den.base = self.ground.height(at.x, at.y);
            let near: Vec<u64> = self.grove.pines.iter().filter(|p| Vec2::new(p.x, p.z).sub(at).len() < DEN_CLEAR).map(|p| p.id).collect();
            self.grove.pines.retain(|p| !near.contains(&p.id));
            self.grove.ashes.extend(near);
            for k in 0..2 {
                let spot = if k == 0 { Vec2::new(at.x - 1.2, at.y - 1.3) } else { self.stage_spot() };
                let until = now + 3.0 + 6.0 * self.rng.unit();
                let mut u = self.new_bear(spot, UPlan::Sit { until });
                u.body.stance = Stance::Sitting;
                u.body.snap_pose();
                self.bears.all.push(u);
            }
            self.bears.next_entry = 40.0;
        }
        // the odd elf: a visit now and then (wanted() asks for one while it lasts; it goes as elves go);
        // one still about at CROOK_AT, the crook hauls it off toward the nearer wing
        if self.elf_visit.0 == 0.0 { self.elf_visit.0 = now + ELF_VISIT_GAP.0 * self.rng.unit(); }
        if now > self.elf_visit.0 && now > self.elf_visit.1 {
            self.elf_visit.1 = now + ELF_VISIT_FOR.0 + (ELF_VISIT_FOR.1 - ELF_VISIT_FOR.0) * self.rng.unit();
            self.elf_visit.0 = self.elf_visit.1 + ELF_VISIT_GAP.0 + (ELF_VISIT_GAP.1 - ELF_VISIT_GAP.0) * self.rng.unit();
            self.tally.elf_visits += 1;
        }
        for e in self.elves.iter_mut().filter(|e| e.age > CROOK_AT && !e.leaving()) {
            let side = if e.p.at.x >= self.cam.x { 1.0 } else { -1.0 };
            e.plan = Plan::Crook { since: now, side };
            e.p.held = None;
            e.talking = false;
            self.tally.elves_crooked += 1;
        }
        // nose-rubs (asked for by one bear as it chose; both must be free)
        let due = std::mem::take(&mut self.bears.den.nuzzles);
        for (a, b, until) in due {
            let free = |g: &Green, id: u64| g.bears.all.iter().any(|u| u.body.id == id && matches!(u.plan, UPlan::Sit { .. } | UPlan::Wander { .. }));
            if free(self, a) && free(self, b) {
                for u in self.bears.all.iter_mut() {
                    if u.body.id == a { u.plan = UPlan::Smooch { with: b, until }; }
                    if u.body.id == b { u.plan = UPlan::Smooch { with: a, until }; }
                }
                self.tally.nuzzles += 1;
            }
        }
        // a hunt over
        if let Some((prey, _)) = self.bears.den.hunt {
            let on = self.bears.all.iter().any(|u| matches!(u.plan, UPlan::Stalk { prey: p, .. } | UPlan::Charge { prey: p, .. } if p == prey));
            if !on {
                self.bears.den.hunt = None;
                self.bears.den.alerted = false;
                if self.bears.den.caught { self.tally.hunts_caught += 1; }
                else {
                    self.bears.den.passed.push(prey);
                    if self.bears.den.tears {
                        // the one that got away: every bear out sits and weeps
                        for u in self.bears.all.iter_mut().filter(|u| !u.body.far && matches!(u.plan, UPlan::Sit { .. } | UPlan::Wander { .. } | UPlan::Gaze { .. } | UPlan::Weep { .. } | UPlan::Scratch { .. } | UPlan::Build { .. })) {
                            u.plan = UPlan::Weep { until: now + WEEP_FOR.0 + (WEEP_FOR.1 - WEEP_FOR.0) * self.rng.unit() };
                        }
                        self.tally.hunts_escaped += 1;
                        self.tally.den_tears += 1;
                    }
                }
                for u in self.bears.all.iter_mut() { if let UPlan::Gaze { prey: p, .. } = u.plan { if p == prey { u.plan = UPlan::Sit { until: now + 2.0 }; } } }
                self.bears.den.tears = false;
                self.bears.den.caught = false;
                self.bears.den.rest_until = now + HUNT_REST.0 + (HUNT_REST.1 - HUNT_REST.0) * self.rng.unit();
            }
            return;
        }
        if now < self.bears.den.rest_until { return; }
        // prey: on screen, near a free bear
        let free: Vec<Vec2> = self.bears.all.iter().filter(|u| !u.body.far && matches!(u.plan, UPlan::Sit { .. } | UPlan::Wander { .. } | UPlan::Scratch { .. } | UPlan::Build { .. } | UPlan::Smooch { .. } | UPlan::Weep { .. })).map(|u| u.body.at).collect();
        if free.is_empty() { return; }
        let near = |p: Vec2| free.iter().map(|b| b.sub(p).len()).fold(f32::MAX, f32::min);
        let mut prey: Vec<(Prey, f32)> = Vec::new();
        prey.extend(self.deer.all.iter().filter(|d| !d.body.far).map(|d| (Prey::Deer(d.body.id), d.body.at)).filter_map(|(p, at)| self.prey_at(p).map(|_| (p, near(at)))));
        prey.extend(self.penguins.iter().map(|p| Prey::Penguin(p.body.id)).filter_map(|p| self.prey_at(p).map(|at| (p, near(at)))));
        prey.extend(self.elves.iter().filter(|e| !(e.design.safe || self.friends)).map(|e| Prey::Elf(e.id)).filter_map(|p| self.prey_at(p).map(|at| (p, near(at)))));
        let Some((prey, _)) = prey.into_iter().filter(|(p, d)| *d < NOTICE && !self.bears.den.passed.contains(p)).min_by(|a, b| a.1.total_cmp(&b.1)) else { return };
        self.start_hunt(prey);
    }

    // roadmap: a hunt starts. Hunters by prey: every free bear for a deer,
    // the two nearest for a penguin, for an elf nobody (ELF_NONE) or the
    // nearest. Nobody: they all just look at it a moment. The rest of the
    // bears out sit up and watch it.
    fn start_hunt(&mut self, prey: Prey) {
        let now = self.now;
        let Some(p_at) = self.prey_at(prey) else { return };
        let mut free: Vec<usize> = (0..self.bears.all.len()).filter(|&k| { let u = &self.bears.all[k]; !u.body.far && matches!(u.plan, UPlan::Sit { .. } | UPlan::Wander { .. } | UPlan::Scratch { .. } | UPlan::Build { .. } | UPlan::Smooch { .. } | UPlan::Weep { .. }) }).collect();
        free.sort_by(|&a, &b| self.bears.all[a].body.at.sub(p_at).len().total_cmp(&self.bears.all[b].body.at.sub(p_at).len()));
        let n = match prey { Prey::Deer(_) => free.len(), Prey::Penguin(_) => 2, Prey::Elf(_) => if self.rng.unit() < ELF_NONE { 0 } else { 1 } };
        for (j, &k) in free.iter().enumerate() {
            self.bears.all[k].plan = if j < n { UPlan::Stalk { prey, since: now } } else { UPlan::Gaze { prey, until: now + if n == 0 { 3.0 } else { GAZE_FOR } } };
        }
        if n == 0 { self.bears.den.passed.push(prey); self.tally.elf_snubs += 1; return; }
        self.bears.den.hunt = Some((prey, now));
        self.tally.hunts += 1;
    }

    /// Where the prey is, while it's huntable: alive, on its feet, on screen (or nearly).
    pub(super) fn prey_at(&self, prey: Prey) -> Option<Vec2> {
        let at = match prey {
            Prey::Deer(id) => self.deer.all.iter().find(|d| d.body.id == id && !d.body.far && !matches!(d.plan, green_deer::DPlan::Eaten { .. })).map(|d| d.body.at),
            Prey::Penguin(id) => self.penguins.iter().find(|p| p.body.id == id && !matches!(p.plan, PPlan::Eaten { .. } | PPlan::Yoink { .. } | PPlan::Arrive { .. })).map(|p| p.body.at),
            Prey::Elf(id) => self.elves.iter().find(|e| e.id == id && !e.leaving() && !e.down() && !matches!(e.plan, Plan::Eaten { .. }) && e.p.fade > 0.99).map(|e| e.p.at),
        }?;
        ((at.x - self.cam.x).abs() < self.cam.half_width_at(at.y, self.aspect) + 0.5).then_some(at)
    }

    // roadmap: it's seen them: off it goes, away from the bear. A deer
    // bolts; a penguin belly-slides off; an elf hurries away, frightened.
    fn startle(&mut self, prey: Prey, from: Vec2) {
        let Some(at) = self.prey_at(prey) else { return };
        let away = if at.sub(from).len() > 1e-3 { at.sub(from).norm() } else { Vec2::new(1.0, 0.0) };
        match prey {
            Prey::Deer(id) => self.startle_deer(id, from),
            Prey::Penguin(id) => if let Some(p) = self.penguins.iter_mut().find(|p| p.body.id == id) {
                p.plan = PPlan::Flee { to: Vec2::new(at.x + away.x * 7.0, (at.y + away.y * 2.0).clamp(Z_NEAR + 0.3, Z_FAR)) };
                p.body.flap_now();
            },
            Prey::Elf(id) => if let Some(e) = self.elves.iter_mut().find(|e| e.id == id) {
                e.feeling = e.feeling.lerp(crate::feeling::looks::FRIGHTENED, 0.8);
                e.plan = Plan::Wander { to: Vec2::new(at.x + away.x * 4.0, (at.y + away.y * 1.5).clamp(Z_NEAR, Z_FAR)) };
            },
        }
        self.tally.startled += 1;
    }

    /// Prey caught: it's had (whatever it was doing), and the bear rears up over it.
    fn catch(&mut self, u: &mut Ursa, prey: Prey, at: Vec2) {
        let now = self.now;
        match prey {
            Prey::Deer(id) => if let Some(d) = self.deer.all.iter_mut().find(|d| d.body.id == id) {
                d.plan = green_deer::DPlan::Eaten { since: now };
                d.body.speed = 0.0;
                self.tally.deer_eaten += 1;
            },
            Prey::Penguin(id) => if let Some(p) = self.penguins.iter_mut().find(|p| p.body.id == id) {
                p.plan = PPlan::Eaten { since: now };
                p.body.speed = 0.0;
                self.tally.penguins_eaten += 1;
            },
            Prey::Elf(id) => if let Some(j) = self.elves.iter().position(|e| e.id == id) {
                if let Plan::Meet { with, .. } | Plan::Chat { with, .. } = self.elves[j].plan { self.part(with); }
                self.elves[j].plan = Plan::Eaten { since: now };
            },
        }
        self.start_maul(u, prey, at);
        self.bears.den.caught = true;
    }

    // roadmap: one bear's den plan this step: where it heads, how fast, how
    // it holds itself. Out of the den: walking out of the mouth toward us,
    // fading in, then sitting by it. Going in: to the mouth, back to us, and
    // fading into the dark: gone (sleeping: back on the roster). A stalk:
    // low and slow, nose working; each step the prey may see it (then
    // everyone charges, and the prey runs); near enough unseen, it charges.
    // A charge: flat out; at the prey, the catch; prey gone or the charge
    // spent, it gives up (and the den will weep). Gazing: sitting, facing
    // the prey. Weeping: sitting, tears running. Dragging a skirt: as the
    // elves' rug, but in its jaws (see drag_skirt).
    pub(super) fn den_step(&mut self, u: &mut Ursa) -> Move {
        let now = self.now;
        let at = u.body.at;
        let mut m = Move { target: None, stance: Stance::Fours, face: None, sniff: 0.0, look: 0.0 };
        let den = self.bears.den.at.unwrap_or(Vec2::new(self.cam.x, DEN_Z));
        match u.plan {
            UPlan::Emerge { since } => {
                let out = Vec2::new(den.x - 0.2, den.y - MOUTH_OUT);
                m.target = Some((out, 0.6 * AMBLE));
                m.face = Some(0.0);
                u.body.fade = ((now - since) / EMERGE_FOR).clamp(0.0, 1.0);
                if out.sub(at).len() < 0.1 && u.body.fade >= 1.0 {
                    u.plan = UPlan::Sit { until: now + 4.0 + 6.0 * self.rng.unit() };
                    self.tally.den_out += 1;
                }
            }
            UPlan::Den => {
                let mouth = Vec2::new(den.x - 0.2, den.y - 0.35);
                let inside = Vec2::new(den.x - 0.2, den.y + INSIDE);
                let into = at.y > mouth.y - 0.1 && (at.x - mouth.x).abs() < 0.15;
                m.target = Some((if into { inside } else { mouth }, if into { 0.5 * AMBLE } else { AMBLE }));
                if into {
                    u.body.yaw = PI;
                    u.body.fade = ((inside.y - at.y) / (inside.y - mouth.y)).clamp(0.0, 1.0);
                    if u.body.fade <= 0.05 || inside.sub(at).len() < 0.05 { u.gone = true; self.tally.den_in += 1; } // arrived inside (the walk stops 0.02 short)
                }
            }
            UPlan::Stalk { prey, since } => match self.prey_at(prey) {
                None => { u.plan = UPlan::Sit { until: now + 2.0 }; self.bears.den.tears = true; }
                Some(p_at) => {
                    let d = p_at.sub(at).len();
                    m.target = Some((p_at, STALK));
                    m.sniff = 0.8;
                    let seen = self.bears.den.alerted || (d < ALERT_NEAR && self.rng.unit() < ALERT_RATE * self.dt);
                    if seen && !self.bears.den.alerted { self.bears.den.alerted = true; self.startle(prey, at); }
                    if seen || d < CHARGE_AT { u.plan = UPlan::Charge { prey, since: now }; }
                    let _ = since;
                }
            },
            UPlan::Charge { prey, since } => match self.prey_at(prey) {
                Some(p_at) if now - since < CHARGE_FOR => {
                    m.target = Some((p_at, CHARGE));
                    m.sniff = 0.5;
                    if !self.bears.den.alerted { self.bears.den.alerted = true; self.startle(prey, at); }
                    if p_at.sub(at).len() < CATCH {
                        self.catch(u, prey, p_at);
                        // the others: it's had; they sit and watch
                        for o in self.bears.all.iter_mut() {
                            if matches!(o.plan, UPlan::Stalk { prey: p, .. } | UPlan::Charge { prey: p, .. } if p == prey) { o.plan = UPlan::Gaze { prey, until: now + GAZE_FOR }; }
                        }
                    }
                }
                _ => { u.plan = UPlan::Sit { until: now + 1.0 }; if !self.bears.den.caught { self.bears.den.tears = true; } }
            },
            UPlan::Gaze { prey, until } => {
                m.stance = Stance::Sitting;
                m.sniff = 0.6;
                if let Some(p_at) = self.prey_at(prey).or_else(|| self.bears.skirts.last().map(|s| s.at)) { m.face = facing(at, p_at, How::Strut); }
                if now > until { u.plan = UPlan::Sit { until: now + 2.0 }; }
            }
            UPlan::Weep { until } => {
                m.stance = Stance::Sitting;
                m.face = Some(0.0);
                m.sniff = (0.5 + 0.5 * (u.body.clock * 2.3).sin()).powi(6);
                u.body.tears = (u.body.tears + self.dt).min(1.0);
                if now > until { u.plan = UPlan::Sit { until: now + 3.0 }; }
            }
            UPlan::Drag { skirt, tree, grip } => return self.drag_skirt(u, skirt, tree, grip),
            _ => {}
        }
        m
    }

    // roadmap: a den bear tidies up after a meal (user, session 3: "one of
    // the bears moves the tree skirt to a tree to keep the scene clean").
    // It sits till the skirt has spread, picks the nearest standing pine with
    // no skirt, walks to the skirt's edge, takes it in its jaws, and walks to
    // the pine's side with the skirt trailing behind; there it's laid under
    // the pine (`covered`), as the elves' rug.
    fn drag_skirt(&mut self, u: &mut Ursa, skirt: u64, tree: Option<u64>, grip: bool) -> Move {
        let now = self.now;
        let at = u.body.at;
        let mut m = Move { target: None, stance: Stance::Fours, face: None, sniff: 0.0, look: 0.0 };
        let Some(k) = self.bears.skirts.iter().position(|s| s.id == skirt && s.covered.is_none()) else { u.plan = UPlan::Sit { until: now + 2.0 }; return m };
        if now - self.bears.skirts[k].born < SKIRT_GROWS + 1.0 { m.stance = Stance::Sitting; return m; } // licking its chops while it spreads
        let skirted: Vec<u64> = self.bears.skirts.iter().filter_map(|s| s.covered).collect();
        let sat = self.bears.skirts[k].at;
        let tree = tree.or_else(|| self.grove.pines.iter().filter(|p| p.up && !p.downed && !skirted.contains(&p.id) && p.z > Z_NEAR + 0.3 && p.z < Z_FAR && Vec2::new(p.x, p.z).sub(sat).len() < 8.0)
            .min_by(|a, b| Vec2::new(a.x, a.z).sub(sat).len().total_cmp(&Vec2::new(b.x, b.z).sub(sat).len())).map(|p| p.id));
        let Some(tree) = tree else { u.plan = UPlan::Sit { until: now + 2.0 }; return m };
        let Some(pi) = self.grove.pines.iter().position(|p| p.id == tree && p.up && !p.downed) else { u.plan = UPlan::Sit { until: now + 2.0 }; return m };
        let (px, pz, pbase) = { let p = &self.grove.pines[pi]; (p.x, p.z, p.base) };
        if !grip {
            let side = if at.x < sat.x { -1.0 } else { 1.0 };
            let edge = Vec2::new(sat.x + side * 0.6, sat.y);
            m.target = Some((edge, AMBLE));
            if edge.sub(at).len() < 0.12 { u.plan = UPlan::Drag { skirt, tree: Some(tree), grip: true }; } else { u.plan = UPlan::Drag { skirt, tree: Some(tree), grip: false }; }
            return m;
        }
        let side = if at.x < px { -1.0 } else { 1.0 };
        let stand = Vec2::new(px + side * 0.9, pz);
        m.target = Some((stand, 0.7 * AMBLE));
        if stand.sub(at).len() < 0.15 {
            let s = &mut self.bears.skirts[k];
            s.at = Vec2::new(px, pz);
            s.base = pbase;
            s.covered = Some(tree);
            self.tally.den_rugs += 1;
            u.plan = UPlan::Sit { until: now + 3.0 };
            return m;
        }
        // in its jaws, trailing behind it on screen
        let dir = if u.body.yaw.sin() >= 0.0 { 1.0 } else { -1.0 };
        let to = Vec2::new(at.x - dir * 0.7, at.y + 0.05);
        let kk = 1.0 - (-5.0 * self.dt).exp();
        let s = &mut self.bears.skirts[k];
        s.at = Vec2::new(s.at.x + (to.x - s.at.x) * kk, s.at.y + (to.y - s.at.y) * kk);
        s.base = self.ground.height(s.at.x, s.at.y);
        m
    }

    /// A den bear's turn out: from the dark of the mouth, faded, toward us.
    pub(super) fn bear_emerges(&mut self) {
        let Some(den) = self.bears.den.at else { return };
        let at = Vec2::new(den.x - 0.2, den.y + INSIDE);
        let mut u = self.new_bear(at, UPlan::Emerge { since: self.now });
        u.body.yaw = 0.0;
        u.body.fade = 0.0;
        u.body.snap_pose();
        self.bears.all.push(u);
        self.tally.bear_visits += 1;
    }

    // roadmap: what a den bear might do instead of the green's choices:
    // a nose-rub with another bear about (both free), or a back-scratch on
    // any standing pine (bare as they are here).
    pub(super) fn den_choose(&mut self, u: &Ursa, others: &[(u64, Vec2)]) -> Option<UPlan> {
        let now = self.now;
        let at = u.body.at;
        if self.rng.unit() < NUZZLE {
            if let Some(&(with, _)) = others.iter().filter(|o| o.0 != u.body.id && o.1.sub(at).len() < NUZZLE_NEAR).min_by(|a, b| a.1.sub(at).len().total_cmp(&b.1.sub(at).len())) {
                let until = now + NUZZLE_FOR.0 + (NUZZLE_FOR.1 - NUZZLE_FOR.0) * self.rng.unit();
                self.bears.den.nuzzles.push((u.body.id, with, until));
                return Some(UPlan::Sit { until: now + 1.0 });
            }
        }
        if self.rng.unit() < 0.25 {
            let pine = self.grove.pines.iter().filter(|p| p.up && !u.avoid.contains(&p.id) && Vec2::new(p.x, p.z).sub(at).len() < SMELL && p.z > Z_NEAR + 0.5 && p.z < Z_FAR - 0.3)
                .min_by(|a, b| Vec2::new(a.x, a.z).sub(at).len().total_cmp(&Vec2::new(b.x, b.z).sub(at).len())).map(|p| p.id);
            if let Some(tree) = pine { return Some(UPlan::Scratch { tree, since: None }); }
        }
        None
    }

    /// The den's own odds for a scratch toppling its pine (they always pop back: no elves to haul them).
    pub(super) fn den_topple(&self) -> Option<f32> { self.den_yard().then_some(TOPPLE_HOME) }
    pub(super) fn den_room_pace(&self) -> f32 { DEN_ROOM_PACE }

    /// The pan keeps the den in view: it turns back past PAN_REACH of a half-screen from it.
    pub(in crate::green) fn den_tether(&mut self) {
        let Some(den) = self.bears.den.at.filter(|_| self.den_yard()) else { return };
        let reach = PAN_REACH * self.cam.half_width_at(den.y, self.aspect);
        self.pan.keep_near(den.x, reach);
    }

    /// An elf on the crook: the cane from the wing to its neck (as a penguin's).
    pub(in crate::green) fn draw_elf_crook(&self, e: &Elf, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32) {
        let Plan::Crook { since, side } = e.plan else { return };
        let eyes = e.p.eyes();
        let Some(neck) = e.p.screen_of(&self.cam, [eyes[0], eyes[1] - 0.17 * e.p.height(), eyes[2]]) else { return };
        let (Some(a), Some(b)) = (self.cam.project(e.p.at.x, 0.0, e.p.at.y), self.cam.project(e.p.at.x, 1.0, e.p.at.y)) else { return };
        let mut k = crate::penguin::Kit { shop: crate::livery::PaintShop::stock_ref(), geo, c: a, unit: 0.8 * (b.y - a.y).abs(), dir: 1.0, sx: 1.0, sy: 1.0, aspect, hz: crate::ground::haze(e.p.at.y) * 0.9, far: crate::ground::far_snow(), fade: 1.0, h: 1.0, over: 0.0, pass: 0 };
        crate::penguin::crook(&mut k, neck, ((self.now - since) / HOOK_IN).min(1.0), side);
    }

    pub(in crate::green) fn draw_den(&self, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32) {
        if let Some(at) = self.bears.den.at { crate::bear::draw_den(geo, &self.cam, aspect, at, self.bears.den.base, &self.shop); }
    }
    /// The den's depth for drawing (a bear in its mouth is just in front).
    pub(in crate::green) fn den_z(&self) -> Option<f32> { self.bears.den.at.map(|a| a.y + 0.3) }
}
