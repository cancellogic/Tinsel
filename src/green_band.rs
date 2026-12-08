// green_band — the merry makers (user, session 3): "elves hearing an elf play
// should either wince or join in revealing their own instruments pulled from
// whatever place they keep baubles. Chain reaction of cringe and go about
// decorating or play badly. The user should be happy they can't hear what
// the elves and animals (who also cringe and avoid the merry makers) do.
// when the original merry maker is done playing, the others finish up
// pretty quickly." A child of the green. Also the paper hearts that pop
// over a chat under mistletoe.
//
// The screen saver is silent, so the music is all paper: notes on stems
// rising and wobbling off key from each player (sour ones crooked and
// greenish), instruments in hand, a bob out of time with everyone else.

use super::*;
use crate::giftbox::{draw_horn, Horn, HORNS};
use crate::penguin::Kit;

const PLAY_FOR: (f32, f32) = (18.0, 32.0);      // the first merry maker's set (s)
const HEAR: f32 = 4.0;                          // anyone this near a player hears it...
const JOIN: f32 = 0.35;                         // ...and joins in this often (else winces and goes off)
const WIND_DOWN: (f32, f32) = (1.0, 3.5);       // once the first one stops, the rest finish within this
const NOTE_EVERY: f32 = 0.45;                   // seconds between a player's notes
const NOTE_LIFE: f32 = 3.0;
const SOUR: f32 = 0.4;                          // this share of notes are sour
const CRINGE_PENGUIN: f32 = 3.5;                // penguins this near a player cringe and waddle off
const SMOOCH_NEAR: f32 = 1.6;                   // a chat this near a mistletoe pine...
const SMOOCH_RATE: f32 = 0.35;                  // ...pops a paper heart this often (/s)

/// A paper note (or heart) floating up and away.
pub(super) struct Note { at: [f32; 3], vel: [f32; 3], age: f32, sour: bool, heart: bool, seed: u32 }

pub(super) struct Band { pub(super) notes: Vec<Note>, heard: Vec<(u64, u64)>, spooked: Vec<(u64, u64)>, next_note: Vec<(u64, f32)> }

impl Band {
    pub(super) fn new() -> Band { Band { notes: Vec::new(), heard: Vec::new(), spooked: Vec::new(), next_note: Vec::new() } }
}

/// A wince: displeased, a bit roused, shrinking.
const CRINGE: crate::feeling::Pad = crate::feeling::Pad::new(-0.55, 0.45, -0.35);

impl Green {
    // roadmap: start playing. The first merry maker (`lead`: it opened the
    // box) plays a set of PLAY_FOR; anyone who joins plays till a little
    // after the leader's set ends. It stands facing us to play.
    pub(super) fn start_playing(&mut self, i: usize, horn: Horn, lead: bool) {
        let now = self.now;
        let id = self.elves[i].id;
        let (leader, until) = if lead { (id, now + PLAY_FOR.0 + (PLAY_FOR.1 - PLAY_FOR.0) * self.rng.unit()) } else {
            // the band it joins: whoever's leading the nearest player
            let at = self.elves[i].p.at;
            let near = self.elves.iter().filter_map(|e| match e.plan { Plan::Play { lead, until, .. } => Some((e.p.at.sub(at).len(), lead, until)), _ => None })
                .min_by(|a, b| a.0.total_cmp(&b.0));
            match near { Some((_, l, u)) => (l, u + 0.5 + 2.0 * self.rng.unit()), None => (id, now + 8.0) }
        };
        if let Plan::Meet { with, .. } | Plan::Chat { with, .. } = self.elves[i].plan { self.part(with); }
        let e = &mut self.elves[i];
        e.plan = Plan::Play { horn, lead: leader, until };
        e.talking = false;
        e.feeling = e.feeling.lerp(crate::feeling::looks::DELIGHTED, 0.6);
        if lead { self.tally.bands += 1; } else { self.tally.joined += 1; }
    }

    // roadmap: the band each step. Players: a leader whose set is over stops;
    // followers of a stopped leader cut their sets short (they finish up
    // quickly); each player puts out a note now and then. Listeners: each
    // free (or decorating-from-the-snow, or chatting) elf within HEAR of any
    // player decides once per band: join (pulls its own instrument from
    // wherever it keeps baubles) or wince and walk off a way. Penguins near
    // a player cringe and slide off. Chats under mistletoe pop hearts.
    pub(super) fn tend_band(&mut self, dt: f32) {
        let now = self.now;
        // a leader done, the band winds down
        let mut done: Vec<u64> = Vec::new();
        for i in 0..self.elves.len() {
            if let Plan::Play { lead, until, .. } = self.elves[i].plan {
                if lead == self.elves[i].id && now > until { done.push(lead); }
            }
        }
        for i in 0..self.elves.len() {
            if let Plan::Play { horn, lead, until } = self.elves[i].plan {
                let leader_playing = self.elves.iter().any(|e| e.id == lead && matches!(e.plan, Plan::Play { .. })) && !done.contains(&lead);
                let until = if !leader_playing && lead != self.elves[i].id { until.min(now + WIND_DOWN.0 + (WIND_DOWN.1 - WIND_DOWN.0) * self.rng.unit()) } else { until };
                if now > until || done.contains(&lead) && lead == self.elves[i].id {
                    let to = self.random_spot(Some(self.elves[i].id));
                    self.elves[i].plan = Plan::Wander { to };
                } else {
                    self.elves[i].plan = Plan::Play { horn, lead, until };
                }
            }
        }
        // notes
        let players: Vec<(u64, Vec2, f32, u64)> = self.elves.iter().filter_map(|e| match e.plan { Plan::Play { lead, .. } => Some((e.id, e.p.at, e.p.height(), lead)), _ => None }).collect();
        self.band.next_note.retain(|(id, _)| players.iter().any(|p| p.0 == *id));
        for &(id, at, h, _) in &players {
            let due = match self.band.next_note.iter_mut().find(|n| n.0 == id) { Some(n) => { n.1 -= dt; n.1 <= 0.0 } None => { self.band.next_note.push((id, self.rng.unit() * NOTE_EVERY)); false } };
            if due {
                if let Some(n) = self.band.next_note.iter_mut().find(|n| n.0 == id) { n.1 = NOTE_EVERY * (0.6 + 0.8 * self.rng.unit()); }
                let base = self.ground.height(at.x, at.y);
                let sour = self.rng.unit() < SOUR;
                let seed = (self.rng.unit() * 1e6) as u32;
                self.band.notes.push(Note { at: [at.x + 0.15 * self.rng.signed(), base + 0.85 * h, at.y - 0.05], vel: [0.25 * self.rng.signed(), 0.45 + 0.2 * self.rng.unit(), 0.0], age: 0.0, sour, heart: false, seed });
            }
        }
        // listeners
        for j in 0..self.elves.len() {
            let e = &self.elves[j];
            let free = matches!(e.plan, Plan::Wander { .. } | Plan::Idle { .. } | Plan::Chat { .. } | Plan::Meet { .. } | Plan::Decorate { since: None, .. });
            if !free || e.leaving() || e.down() || e.hoist > 0.05 || e.carry.is_some() { continue; }
            let Some(&(_, pat, _, lead)) = players.iter().filter(|p| p.1.sub(e.p.at).len() < HEAR).min_by(|a, b| a.1.sub(e.p.at).len().total_cmp(&b.1.sub(e.p.at).len())) else { continue };
            let id = e.id;
            if self.band.heard.contains(&(id, lead)) { continue; }
            self.band.heard.push((id, lead));
            // a cheerful, unkindly sort joins more readily (it doesn't mind inflicting it)
            let t = e.temper;
            let join = (JOIN + 0.2 * e.feeling.p - 0.15 * t.kindly).clamp(0.1, 0.7);
            if self.rng.unit() < join {
                let horn = HORNS[self.rng.below(HORNS.len() as u32) as usize];
                self.start_playing(j, horn, false);
            } else {
                // a wince, then off a way (back to its decorating, if it was at it)
                let e = &mut self.elves[j];
                e.feeling = e.feeling.lerp(CRINGE, 0.85);
                e.flinch = e.flinch.max(0.5);
                self.tally.winced += 1;
                if !matches!(e.plan, Plan::Decorate { .. }) {
                    let at = e.p.at;
                    let away = if at.sub(pat).len() > 1e-3 { at.sub(pat).norm() } else { Vec2::new(1.0, 0.0) };
                    let to = Vec2::new(at.x + away.x * 3.0, (at.y + away.y * 1.5).clamp(Z_NEAR, Z_FAR));
                    if let Plan::Meet { with, .. } | Plan::Chat { with, .. } = self.elves[j].plan { self.part(with); }
                    self.elves[j].plan = Plan::Wander { to };
                }
            }
        }
        self.band.heard.retain(|(_, lead)| players.iter().any(|p| p.3 == *lead));
        // penguins cringe and slide off
        for k in 0..self.penguins.len() {
            let p = &self.penguins[k];
            if p.body.knocked > 0.0 || matches!(p.plan, PPlan::Arrive { .. } | PPlan::Yoink { .. } | PPlan::Ridden { .. } | PPlan::Leave { .. } | PPlan::Hide { .. }) { continue; }
            let Some(&(_, pat, _, lead)) = players.iter().filter(|q| q.1.sub(p.body.at).len() < CRINGE_PENGUIN).min_by(|a, b| a.1.sub(p.body.at).len().total_cmp(&b.1.sub(p.body.at).len())) else { continue };
            let pid = p.body.id;
            if self.band.spooked.contains(&(pid, lead)) { continue; }
            self.band.spooked.push((pid, lead));
            let at = p.body.at;
            let away = if at.sub(pat).len() > 1e-3 { at.sub(pat).norm() } else { Vec2::new(1.0, 0.0) };
            let to = Vec2::new(at.x + away.x * 4.0, (at.y + away.y * 2.0).clamp(Z_NEAR + 0.3, Z_FAR));
            self.penguins[k].plan = PPlan::Flee { to };
            self.penguins[k].body.flap_now();
            self.tally.penguins_cringed += 1;
        }
        self.band.spooked.retain(|(_, lead)| players.iter().any(|p| p.3 == *lead));
        // chats under mistletoe: paper hearts
        let soppy: Vec<Vec2> = self.elves.iter().filter(|e| e.talking || matches!(e.plan, Plan::Chat { .. }))
            .filter(|e| self.grove.pines.iter().any(|p| p.mistletoe && p.up && Vec2::new(p.x, p.z).sub(e.p.at).len() < SMOOCH_NEAR))
            .map(|e| e.p.at).collect();
        for at in soppy {
            if self.rng.unit() < SMOOCH_RATE * dt * 0.5 {
                let base = self.ground.height(at.x, at.y);
                let seed = (self.rng.unit() * 1e6) as u32;
                self.band.notes.push(Note { at: [at.x, base + 1.05, at.y - 0.05], vel: [0.05 * self.rng.signed(), 0.35, 0.0], age: 0.0, sour: false, heart: true, seed });
                self.tally.hearts += 1;
            }
        }
        // the notes drift up, wobble and go
        for n in &mut self.band.notes {
            n.age += dt;
            let wob = (n.age * 4.0 + n.seed as f32 * 0.01).sin() * if n.sour { 0.5 } else { 0.25 };
            n.at[0] += (n.vel[0] + wob) * dt;
            n.at[1] += n.vel[1] * dt;
        }
        self.band.notes.retain(|n| n.age < NOTE_LIFE);
    }

    // roadmap: draw an elf's instrument. Its size: its own height (0.4 of it
    // a unit) at its feet's scale. One that's blown is drawn so its
    // mouthpiece (horn_mouth) is on the mouth where the face is painted, so
    // it rides the head's every bob and sway (session 3: it was put at a
    // fixed height, bobbing on its own clock, and missed). One played by
    // hand is held before the chest, bobbing out of time with everyone.
    pub(super) fn draw_playing(&self, e: &Elf, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32) {
        let Plan::Play { horn, .. } = e.plan else { return };
        let h = e.p.height();
        let base = self.ground.height(e.p.at.x, e.p.at.y);
        let Some(f) = self.cam.project(e.p.at.x, base, e.p.at.y) else { return };
        let Some(u) = self.cam.project(e.p.at.x, base + 1.0, e.p.at.y) else { return };
        let unit = (u.y - f.y).abs() * 0.4 * h;
        let dir = 1.0;
        if horn == Horn::Maraca {
            // one in each fist, along the forearm: handle from the fist, the gourd beyond (the arm's shake shakes it)
            for left in [true, false] {
                let Some((sh, hand)) = e.p.arm_screen(&self.cam, left, 0.0, 0.0) else { continue };
                let d = hand.sub(sh);
                if d.len() < 1e-6 { continue; }
                let a = d.y.atan2(d.x);
                let along = |r: f32| Vec2::new(r * a.cos(), r * a.sin());
                let side = Vec2::new(-a.sin(), a.cos());
                let mut k = Kit { shop: crate::livery::PaintShop::stock_ref(), geo: &mut *geo, c: hand, unit, dir: 1.0, sx: 1.0, sy: 1.0, aspect, hz: crate::ground::haze(e.p.at.y) * 0.9, far: crate::ground::far_snow(), fade: e.p.fade, h: 0.4 * h, over: 0.0, pass: 0 };
                let w = 0.022;
                k.poly(&[along(-0.06).add(side.scale(w)), along(0.16).add(side.scale(w)), along(0.16).sub(side.scale(w)), along(-0.06).sub(side.scale(w))], [0.35, 0.22, 0.1], 1.0);
                k.oval(along(0.27), 0.11, 0.14, a - std::f32::consts::FRAC_PI_2, if left { [0.5, 0.3, 0.06] } else { [0.48, 0.12, 0.08] }, 1.0);
                k.dot(along(0.31).add(side.scale(-0.04)), 0.025, [0.58, 0.5, 0.3], 1.0); // a glint
            }
            return;
        }
        let c = match (crate::giftbox::horn_mouth(horn), e.p.screen_of(&self.cam, e.p.mouth_world())) {
            (Some(mp), Some(m)) => Vec2::new(m.x - mp.x * dir * unit, m.y - mp.y * unit),
            _ => {
                let bob = 0.03 * h * ((self.now * (3.0 + (e.id % 5) as f32 * 0.7)).sin()); // out of time with everyone
                let Some(c) = self.cam.project(e.p.at.x + 0.06 * e.p.yaw.sin(), base + 0.42 * h + bob, e.p.at.y - 0.04) else { return };
                c
            }
        };
        let mut k = Kit { shop: crate::livery::PaintShop::stock_ref(), geo, c, unit, dir, sx: 1.0, sy: 1.0, aspect, hz: crate::ground::haze(e.p.at.y) * 0.9, far: crate::ground::far_snow(), fade: e.p.fade, h: 0.4 * h, over: 0.0, pass: 0 };
        draw_horn(&mut k, horn, Vec2::new(0.0, 0.0), 1.0, self.now + e.id as f32);
    }

    // roadmap: the notes (and hearts): little inked paper shapes, fading in
    // their last second. A note is a tilted oval head on a stem with a flag;
    // a sour one leans the wrong way and goes sickly green. A heart is two
    // lobes and a point.
    pub(super) fn draw_notes(&self, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32) {
        for n in &self.band.notes {
            let Some(c) = self.cam.project(n.at[0], n.at[1], n.at[2]) else { continue };
            let Some(u) = self.cam.project(n.at[0], n.at[1] + 1.0, n.at[2]) else { continue };
            let unit = (u.y - c.y).abs() * 0.12;
            let fade = (NOTE_LIFE - n.age).clamp(0.0, 1.0);
            let mut k = Kit { shop: crate::livery::PaintShop::stock_ref(), geo, c, unit, dir: 1.0, sx: 1.0, sy: 1.0, aspect, hz: crate::ground::haze(n.at[2]) * 0.9, far: crate::ground::far_snow(), fade, h: 0.12, over: 0.0, pass: 0 };
            let v = |x: f32, y: f32| Vec2::new(x, y);
            if n.heart {
                for x in [-0.25f32, 0.25] { k.oval(v(x, 0.2), 0.3, 0.3, 0.0, [0.56, 0.12, 0.2], 1.0); }
                k.poly(&[v(-0.52, 0.12), v(0.52, 0.12), v(0.0, -0.55)], [0.56, 0.12, 0.2], 1.0);
            } else {
                let lean = if n.sour { -0.5 } else { 0.25 };
                let rgb = if n.sour { [0.36, 0.42, 0.16] } else { [0.04, 0.04, 0.05] };
                k.oval(v(0.0, 0.0), 0.3, 0.22, lean, rgb, 1.0);
                k.poly(&[v(0.22, 0.05), v(0.3, 0.05), v(0.3 + lean * 0.3, 1.0), v(0.22 + lean * 0.3, 1.0)], rgb, 1.0);
                k.poly(&[v(0.3 + lean * 0.3, 1.0), v(0.7 + lean * 0.3, 0.75), v(0.62 + lean * 0.3, 0.68), v(0.28 + lean * 0.3, 0.85)], rgb, 1.0);
            }
        }
    }
}

impl Green {
    /// A paper heart popped at `at` (smooching bears, say), drifting up like the mistletoe ones.
    pub(super) fn pop_heart(&mut self, at: [f32; 3]) {
        let seed = (self.rng.unit() * 1e6) as u32;
        self.band.notes.push(Note { at, vel: [0.05 * self.rng.signed(), 0.35, 0.0], age: 0.0, sour: false, heart: true, seed });
        self.tally.hearts += 1;
    }
}
