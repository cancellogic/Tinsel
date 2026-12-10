// pulp — the preferences, and the wordless keyboard that edits them.
//
// One table (KNOBS) lists every setting once: its file name, how it steps, its
// home, and where it lives on the keyboard (if anywhere). The keyboard, the
// naughty list's reader and writer, and the clamping all read that table, so a
// new setting is one line here. Tinsel starts nearly bare (the frame cap and
// the sign); the elves' knobs come with the elves.

pub mod barber;
pub mod bolt;
pub mod designer;
#[cfg(test)]
mod fuzz;
pub mod glyphs;
pub mod keybox;
pub mod loom;
#[allow(dead_code)] // the colour wheel and widgets: kept compiling (and tested) for a future designer
pub mod oklch;
#[allow(dead_code)]
pub mod palette;
pub mod picker;
pub mod plaque;
pub mod seeds;
pub mod sitter;
pub mod tailor;
pub mod temper;
pub mod tuner;

use crate::scene::Prefs;

/// How a setting moves.
#[derive(Clone, Copy, Debug)]
pub enum Scale {
    /// ratio = base^k for whole steps k in lo..=hi; `none` adds one step below lo meaning 0
    Steps { base: f32, lo: i32, hi: i32, none: bool },
    /// a free ratio, file-only
    Span { lo: f32, hi: f32 },
    /// one of a few labelled choices (the label is what the file holds)
    Pick(&'static [&'static str]),
}

/// Where a setting lives on the keyboard. Columns are physical positions:
/// column c is the c-th key of the Q, A and Z rows (top steps down, home snaps
/// home, bottom steps up), so any layout works.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spot {
    Column(u8),
    FKeys,     // F1-F4 pick directly
    Semicolon, // ; : a switch
    Tab,       // \\ (once Tab): a switch; the name stays so saved files keep meaning
    Look,      // P: a switch (paper or shine)
    Climate,   // [ (the cap right of P): steps round polar, normal, warm
    LookUp,    // ] : a switch: the camera may look up at a spectacular aurora
    GreatBear, // ' : a switch: the screen saver leans gentle (the sky first; every elf a friend of wildlife)
    Bulb,      // = : a switch: dim (a screen saver, the house limits) or bright (projection: to 1.0)
    Hidden,    // the file only
    Yard,      // - : the yard key, stepping through its faces (the main screen's yard, or the tour)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Val {
    Ratio(f32),
    Pick(usize),
}

pub struct Knob {
    pub name: &'static str,
    pub scale: Scale,
    pub home: Val,
    pub spot: Spot,
    pub note: &'static str, // the file's comment: range and keys, written once on first run
}

/// Every setting, in file order. `K` indexes this table; a test holds them in step.
pub static KNOBS: &[Knob] = &[
    Knob { name: "frame_cap", scale: Scale::Pick(&["12", "20", "30", "60"]), home: Val::Pick(1), spot: Spot::FKeys, note: "12 20 30 60   keys F1-F4" },
    Knob { name: "plaque", scale: Scale::Pick(&["off", "on"]), home: Val::Pick(0), spot: Spot::Semicolon, note: "off | on      key ;  (the picture: plaque.png beside this file)" },
    Knob { name: "plaque_size", scale: Scale::Span { lo: 0.5, hi: 2.0 }, home: Val::Ratio(1.0), spot: Spot::Hidden, note: "0.5-2" },
    Knob { name: "frame_guard", scale: Scale::Pick(&["off", "on"]), home: Val::Pick(1), spot: Spot::Hidden, note: "on: eases the frame cap if this machine can't keep up; choosing a cap yourself turns it off" },
    Knob { name: "strings", scale: Scale::Pick(&["off", "on"]), home: Val::Pick(1), spot: Spot::Tab, note: "off | on      key \\    (marionette strings, fading upward)" },
    Knob { name: "look", scale: Scale::Pick(&["paper", "shine"]), home: Val::Pick(1), spot: Spot::Look, note: "paper | shine   key P  (shine: glitter on the snow, leaf on the elves' clothes; the sky and the aurora keep their own)" },
    Knob { name: "look_strength", scale: Scale::Span { lo: 0.0, hi: 1.5 }, home: Val::Ratio(1.0), spot: Spot::Hidden, note: "0-1.5: how strongly shine shows (0: paper whatever the look)" },
    Knob { name: "zoom", scale: Scale::Steps { base: 1.5, lo: -3, hi: 3, none: false }, home: Val::Ratio(1.0), spot: Spot::Column(0), note: "x stage size: 1 = an elf an eighth of the screen tall   keys Q A Z" },
    Knob { name: "pan", scale: Scale::Steps { base: 1.5, lo: -3, hi: 3, none: true }, home: Val::Ratio(1.0), spot: Spot::Column(1), note: "x camera drift: 1 = mid-stage crosses the screen in 7.5 min; 0 still   keys W S X" },
    Knob { name: "variety", scale: Scale::Steps { base: 1.5, lo: -3, hi: 2, none: true }, home: Val::Ratio(1.5), spot: Spot::Column(2), note: "x how far elves stray from typical (size, girth, walk, temper...); 0 all alike   keys E D C" },
    Knob { name: "crowd", scale: Scale::Pick(&["3", "4", "5", "6", "7", "8", "10", "12"]), home: Val::Pick(4), spot: Spot::Column(3), note: "3 4 5 6 7 8 10 12   elves wandering (your cast first, strangers fill in)   keys R F V" },
    Knob { name: "skill", scale: Scale::Pick(&["hopeless", "bad", "fair", "good", "expert"]), home: Val::Pick(1), spot: Spot::Column(4), note: "hopeless bad fair good expert   how well elves decorate (fumbles, crooked, lopsided, clashing)   keys T G B" },
    Knob { name: "multi_monitor_budget", scale: Scale::Pick(&["split", "full"]), home: Val::Pick(0), spot: Spot::Hidden, note: "split | full   (split: several monitors share one screen's snowfall, easy on the machine; full: each gets its own, for a little more snow and a little more heat. Each monitor is its own yard either way, all under one sky)" },
    Knob { name: "look_up", scale: Scale::Pick(&["ahead", "sky"]), home: Val::Pick(1), spot: Spot::LookUp, note: "ahead | sky   key ]  (sky: while the aurora is spectacular the camera slowly looks up and back; ahead: it never moves for the sky)" },
    Knob { name: "yard", scale: Scale::Pick(&["elves", "penguins", "reindeer", "bears", "aurora", "tour"]), home: Val::Pick(5), spot: Spot::Yard, note: "elves | penguins | reindeer | bears | aurora | tour   key -  (which yard the main screen shows; other monitors roll the rest; tour: Pip2 takes every screen round the yards, through the sky)" },
    Knob { name: "tour_minutes", scale: Scale::Span { lo: 1.0, hi: 120.0 }, home: Val::Ratio(crate::tour::TOUR_MINUTES), spot: Spot::Hidden, note: "1-120: minutes in each yard on the tour before the sky passage" },
    Knob { name: "great_bear", scale: Scale::Pick(&["off", "on"]), home: Val::Pick(0), spot: Spot::GreatBear, note: "off | on   key '  (on: the main screen is the northern sky, the Great Bear overhead; safer for most work elves)" },
    Knob { name: "bulb", scale: Scale::Pick(&["dim", "bright"]), home: Val::Pick(0), spot: Spot::Bulb, note: "dim | bright   key =  (bright: for a projector or the outdoors, colours to full: the sky darker, the land in deeper shadow, the actors lit, the snow white; it stays bright until you dim it)" },
    Knob { name: "edges", scale: Scale::Pick(&["smooth", "sawtooth"]), home: Val::Pick(0), spot: Spot::Hidden, note: "smooth | sawtooth   (smooth: antialiased edges, 4x MSAA where the graphics can; sawtooth: one sample a pixel, a good deal cheaper on a Raspberry Pi, and a projector a touch out of focus softens it for free)" },
    Knob { name: "temperature", scale: Scale::Pick(&["polar", "normal", "warm"]), home: Val::Pick(0), spot: Spot::Climate, note: "polar | normal | warm   key [  (polar: frost on the trees; warm: fewer, shorter shivers and a kinder light; the rules for lost clothes stay)" },
];

/// Names for the table's rows, so call sites read `s.pick(K::FrameCap)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum K { FrameCap, Plaque, PlaqueSize, FrameGuard, Strings, Look, LookStrength, Zoom, Pan, Variety, Crowd, Skill, ShareScreens, LookUp, Yard, TourMinutes, GreatBear, Bulb, Edges, Temperature }

/// What a keypress did, so the screen can flash the right way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Nudge {
    Moved,   // the value changed: a bright flash
    AtLimit, // already there, or a blank key: a dull pulse
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    vals: Vec<Val>, // one per KNOBS row
}

// roadmap: a stepped ratio sits at step k = round(ln v / ln base), clamped to
// lo..=hi; zero (when the knob allows none) sits one step below lo. Stepping
// moves k by one and writes base^k back, so a hand-typed in-between value
// stays exactly as typed until its key is first pressed, then joins the grid.
fn step_of(v: f32, base: f32, lo: i32, hi: i32, none: bool) -> i32 {
    if none && v <= 0.0 { return lo - 1; }
    ((v.max(1e-6).ln() / base.ln()).round() as i32).clamp(lo, hi)
}
fn ratio_at(k: i32, base: f32, lo: i32) -> f32 {
    if k < lo { 0.0 } else { base.powi(k) }
}

impl Settings {
    /// Every knob at home.
    pub fn home() -> Settings {
        Settings { vals: KNOBS.iter().map(|k| k.home).collect() }
    }

    pub fn ratio(&self, k: K) -> f32 {
        match self.vals[k as usize] { Val::Ratio(r) => r, _ => 1.0 }
    }
    pub fn pick(&self, k: K) -> usize {
        match self.vals[k as usize] { Val::Pick(i) => i, _ => 0 }
    }

    /// Set a value from outside (the file reader); clamps to the knob's range.
    pub fn set(&mut self, i: usize, v: Val) {
        self.vals[i] = clamp_val(&KNOBS[i].scale, v).unwrap_or(KNOBS[i].home);
    }
    pub fn get(&self, i: usize) -> Val { self.vals[i] }

    /// One step along a stepped knob: dir -1 (top row) or +1 (bottom row).
    pub fn step(&mut self, i: usize, dir: i32) -> Nudge {
        // a pick on a column steps through its labels in order
        if let (Scale::Pick(labels), Val::Pick(p)) = (KNOBS[i].scale, self.vals[i]) {
            let q = (p as i32 + dir).clamp(0, labels.len() as i32 - 1) as usize;
            if q == p { return Nudge::AtLimit; }
            self.vals[i] = Val::Pick(q);
            return Nudge::Moved;
        }
        let Scale::Steps { base, lo, hi, none } = KNOBS[i].scale else { return Nudge::AtLimit };
        let Val::Ratio(v) = self.vals[i] else { return Nudge::AtLimit };
        let floor = if none { lo - 1 } else { lo };
        let v2 = ratio_at((step_of(v, base, lo, hi, none) + dir).clamp(floor, hi), base, lo);
        if v2 == v { return Nudge::AtLimit; }
        self.vals[i] = Val::Ratio(v2);
        Nudge::Moved
    }

    /// Home row: snap one knob back home.
    pub fn snap_home(&mut self, i: usize) -> Nudge {
        if self.vals[i] == KNOBS[i].home { return Nudge::AtLimit; }
        self.vals[i] = KNOBS[i].home;
        Nudge::Moved
    }

    /// Choose directly (F1-F4).
    pub fn choose(&mut self, i: usize, pick: usize) -> Nudge {
        let Scale::Pick(labels) = KNOBS[i].scale else { return Nudge::AtLimit };
        if pick >= labels.len() || self.vals[i] == Val::Pick(pick) { return Nudge::AtLimit; }
        self.vals[i] = Val::Pick(pick);
        Nudge::Moved
    }

    /// For the meter above a column: (current step, lowest, highest).
    pub fn meter(&self, i: usize) -> Option<(i32, i32, i32)> {
        if let (Scale::Pick(labels), Val::Pick(p)) = (KNOBS[i].scale, self.vals[i]) {
            return Some((p as i32, 0, labels.len() as i32 - 1));
        }
        let Scale::Steps { base, lo, hi, none } = KNOBS[i].scale else { return None };
        let Val::Ratio(v) = self.vals[i] else { return None };
        Some((step_of(v, base, lo, hi, none), if none { lo - 1 } else { lo }, hi))
    }

    /// What a scene hears, for a run covering `screens` monitors.
    pub fn prefs(&self, screens: usize) -> Prefs {
        Prefs { share: screen_share(screens, self.share_screens()), zoom: self.ratio(K::Zoom), strings: self.pick(K::Strings) == 1, pan: self.ratio(K::Pan), variety: self.ratio(K::Variety), crowd: self.crowd(), skill: self.pick(K::Skill) as f32 / 4.0, shine: self.look() == crate::draw::look::SHINE, temp: self.temperature(), look_up: self.pick(K::LookUp) == 1, friends: self.great_bear() }
    }

    /// How many elves wander (the crowd knob's label is the number).
    pub fn crowd(&self) -> usize {
        let Scale::Pick(labels) = KNOBS[K::Crowd as usize].scale else { return 8 };
        labels.get(self.pick(K::Crowd)).and_then(|l| l.parse().ok()).unwrap_or(8)
    }

    /// Several monitors split one screen's budget (multi_monitor_budget = split; it was share_screens = on).
    pub fn share_screens(&self) -> bool { self.pick(K::ShareScreens) == 0 }
    pub fn frame_guard(&self) -> bool { self.pick(K::FrameGuard) == 1 }

    /// The user chose a frame cap (F1-F4): set it, and stand the safety net down.
    pub fn choose_frame_cap(&mut self, pick: usize) -> Nudge {
        let n = self.choose(K::FrameCap as usize, pick);
        let was = self.vals[K::FrameGuard as usize];
        self.stand_guard_down();
        if n == Nudge::AtLimit && was != Val::Pick(0) { Nudge::Moved } else { n }
    }

    /// The user took a setting the net manages into their own hands: the net is off for good.
    pub fn stand_guard_down(&mut self) {
        self.vals[K::FrameGuard as usize] = Val::Pick(0);
    }

    /// Where on the ladder these settings stand, if exactly on a rung. (Tests only.)
    #[cfg(test)]
    pub fn rung(&self) -> Option<usize> {
        RUNGS.iter().position(|c| *c == self.pick(K::FrameCap))
    }

    /// Put the settings on a rung of the ladder. (The net's move, or a first run's.)
    pub fn apply_rung(&mut self, r: usize) {
        self.vals[K::FrameCap as usize] = Val::Pick(RUNGS[r.min(RUNGS.len() - 1)]);
    }

    // roadmap: the safety net's step: the first rung with a lower frame cap than
    // the one in force (the ladder runs heavy to light). The net stays on.
    // False at the bottom.
    pub fn guard_step(&mut self) -> bool {
        let cap = self.pick(K::FrameCap);
        match RUNGS.iter().position(|&c| c < cap) {
            Some(r) => { self.apply_rung(r); true }
            None => false,
        }
    }

    /// The sign (key ;) and its size (file only).
    pub fn plaque(&self) -> bool { self.pick(K::Plaque) == 1 }
    /// The scene's look (draw::look: paper, shine).
    pub fn look(&self) -> u32 { self.pick(K::Look) as u32 }
    /// How strongly the look shows (1: as designed; 0: paper).
    pub fn look_strength(&self) -> f32 { self.ratio(K::LookStrength) }

    pub fn plaque_size(&self) -> f32 { self.ratio(K::PlaqueSize) }

    /// Which yard the main screen shows (the settings file's `yard`; the others roll the rest).
    pub fn yard(&self) -> crate::scene::Yard {
        if self.great_bear() { return crate::scene::Yard::Aurora; } // leaning sacred: the sky first
        [crate::scene::Yard::Elves, crate::scene::Yard::Penguins, crate::scene::Yard::Reindeer, crate::scene::Yard::Bears, crate::scene::Yard::Aurora, crate::scene::Yard::Elves][self.pick(K::Yard).min(5)] // the tour sets out from the green
    }
    /// Pip2's tour: every screen taken round the yards, through the sky (PULP's -, its last face).
    pub fn tour(&self) -> bool { self.pick(K::Yard) == 5 }
    /// The yard key's face: 0 elves .. 4 aurora, 5 the tour.
    pub fn yard_face(&self) -> usize { self.pick(K::Yard) }
    /// Minutes in each yard on the tour.
    pub fn tour_minutes(&self) -> f32 { self.ratio(K::TourMinutes) }

    /// Whether the screen saver leans sacred (PULP's ', the Great Bear: user, session 3, "pushed the screen idyl
    /// towards sacred and away from profane - and the elves are profane in a way").
    pub fn great_bear(&self) -> bool { self.pick(K::GreatBear) == 1 }
    /// The bulb: bright (for projection: colours to full) or dim (a screen saver, the house limits).
    pub fn bright(&self) -> bool { self.pick(K::Bulb) == 1 }
    /// Smooth edges (antialiased) or sawtooth (one sample a pixel).
    pub fn smooth(&self) -> bool { self.pick(K::Edges) == 0 }

    /// Whether the camera may look up at a spectacular aurora (PULP's ]).
    pub fn look_up(&self) -> bool { self.pick(K::LookUp) == 1 }

    /// The temperature (scene::temp: POLAR, NORMAL, WARM; the mercury's mark, low to high).
    pub fn temperature(&self) -> u8 { self.pick(K::Temperature) as u8 }

    /// Step a picker round to its next label, wrapping (the thermometer: normal, warm, polar, normal...).
    pub fn cycle(&mut self, spot: Spot) -> Nudge {
        let Some(i) = KNOBS.iter().position(|k| k.spot == spot) else { return Nudge::AtLimit };
        let (Scale::Pick(labels), Val::Pick(p)) = (KNOBS[i].scale, self.vals[i]) else { return Nudge::AtLimit };
        self.choose(i, (p + 1) % labels.len())
    }

    /// Flip an on/off switch (the knob living at `spot`); AtLimit if there is none.
    pub fn toggle(&mut self, spot: Spot) -> Nudge {
        let Some(i) = KNOBS.iter().position(|k| k.spot == spot) else { return Nudge::AtLimit };
        let Val::Pick(p) = self.vals[i] else { return Nudge::AtLimit };
        self.choose(i, 1 - p.min(1))
    }

    /// Frames per second the screen saver may draw (the setting, as chosen).
    pub fn frame_cap(&self) -> u32 {
        let Scale::Pick(labels) = KNOBS[K::FrameCap as usize].scale else { return 60 };
        labels[self.pick(K::FrameCap).min(labels.len() - 1)].parse().unwrap_or(60)
    }

    /// The frame cap in force right now. On battery, a cap Tinsel chose (the net
    /// still on) comes down to BATTERY_FPS; a cap the person chose (F1-F4, which
    /// stands the net down) is theirs, battery or not. (User, session 3: "drop to
    /// 30fps on a battery as a default that the laptop user can override".)
    pub fn frame_cap_now(&self, on_battery: bool) -> u32 {
        let cap = self.frame_cap();
        if on_battery && self.frame_guard() { cap.min(BATTERY_FPS) } else { cap }
    }
}

// ---- the safety net ----
// While on, the first GUARD_WATCH seconds of each run are watched: the CPU time
// spent building each frame is averaged over GUARD_FRAMES frames, and if that
// uses more than GUARD_BUDGET of the frame's time, the frame cap steps one rung
// down. It only steps down, so it can't oscillate. (Pumpkin Patch's ladder also
// lightened the art; Tinsel's will again once there are elves to thin.)
pub const GUARD_WATCH: f32 = 300.0;
pub const GUARD_SETTLE_FPS: f32 = 5.0;
pub const GUARD_FRAMES: u32 = 60;
pub const GUARD_BUDGET: f32 = 0.8;
/// Frame cap indices into 12 20 30 60, heaviest first.
pub const RUNGS: [usize; 4] = [3, 2, 1, 0];

/// On battery, Tinsel's own frame cap comes down to this (the person's own choice stands).
pub const BATTERY_FPS: u32 = 30;

/// Does this mean CPU time per frame (seconds) overrun the budget at `fps`?
pub fn too_slow(mean_work: f32, fps: u32) -> bool {
    mean_work > GUARD_BUDGET / fps.max(1) as f32
}

/// How much of the net's budget a frame's work used: 0 idle, 1 exactly where
/// the net would step in. The space bar's gauge shows it.
pub fn frame_load(work: f32, fps: u32) -> f32 {
    work * fps.max(1) as f32 / GUARD_BUDGET
}

/// The gauge's smoothing (s).
pub const LOAD_SMOOTH: f32 = 0.5;

/// What the renderer learned about its graphics adapter, minus the wgpu types.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AdapterKind { Software, Integrated, Discrete, Other }

/// The first-run rung for a kind of adapter; the net refines it on the real machine. Never above 20 a second
/// (user, session 3: "it is animation like after all"; paper puppets don't need 60, and the machine runs cooler):
/// software rendering starts at 12, everything else at 20. F3 and F4 are there for anyone who wants more.
pub fn first_rung(adapter: AdapterKind) -> usize {
    match adapter { AdapterKind::Software => 3, AdapterKind::Other | AdapterKind::Integrated | AdapterKind::Discrete => 2 }
}

/// A screen's share of one screen's budget: with sharing on, N screens split it evenly.
pub fn screen_share(screens: usize, on: bool) -> f32 {
    if !on || screens <= 1 { 1.0 } else { 1.0 / screens as f32 }
}

/// Clamp a value into a knob's range; None if it can't be made sane (wrong kind,
/// or not finite: NaN parses as an f32 and slides straight through clamp).
pub fn clamp_val(scale: &Scale, v: Val) -> Option<Val> {
    match (scale, v) {
        (Scale::Steps { base, lo, hi, none }, Val::Ratio(r)) if r.is_finite() => {
            if *none && r <= 0.0 { return Some(Val::Ratio(0.0)); }
            Some(Val::Ratio(r.clamp(base.powi(*lo), base.powi(*hi))))
        }
        (Scale::Span { lo, hi }, Val::Ratio(r)) if r.is_finite() => Some(Val::Ratio(r.clamp(*lo, *hi))),
        (Scale::Pick(labels), Val::Pick(i)) if i < labels.len() => Some(Val::Pick(i)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn k_names_match_table_rows() {
        let named = [(K::FrameCap, "frame_cap"), (K::Plaque, "plaque"), (K::PlaqueSize, "plaque_size"), (K::FrameGuard, "frame_guard"), (K::Strings, "strings"), (K::Look, "look"), (K::LookStrength, "look_strength"), (K::Zoom, "zoom"), (K::Pan, "pan"), (K::Variety, "variety"), (K::Crowd, "crowd"), (K::Skill, "skill"), (K::ShareScreens, "multi_monitor_budget"), (K::LookUp, "look_up"), (K::Yard, "yard"), (K::TourMinutes, "tour_minutes"), (K::GreatBear, "great_bear"), (K::Bulb, "bulb"), (K::Edges, "edges"), (K::Temperature, "temperature")];
        assert_eq!(named.len(), KNOBS.len());
        for (k, n) in named { assert_eq!(KNOBS[k as usize].name, n); }
    }

    #[test]
    fn homes_sit_inside_their_ranges() {
        for k in KNOBS { assert_eq!(clamp_val(&k.scale, k.home), Some(k.home), "{}", k.name); }
    }

    #[test]
    fn columns_are_unique_and_leave_p_free() {
        let cols: Vec<u8> = KNOBS.iter().filter_map(|k| if let Spot::Column(c) = k.spot { Some(c) } else { None }).collect();
        let mut sorted = cols.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), cols.len());
        assert!(cols.iter().all(|&c| c < 9), "column 9 is P's: it opens PULP");
    }

    #[test]
    fn the_step_grid_lands_on_powers_of_its_base() {
        assert_eq!(step_of(1.0, 1.25, -3, 3, false), 0);
        assert_eq!(step_of(1.25f32.powi(2), 1.25, -3, 3, false), 2);
        assert_eq!(step_of(99.0, 1.25, -3, 3, false), 3);
        assert_eq!(step_of(0.0, 1.25, -3, 3, true), -4);
        assert_eq!(ratio_at(-4, 1.25, -3), 0.0);
        assert!((ratio_at(2, 1.25, -3) - 1.5625).abs() < 1e-6);
    }

    #[test]
    fn insane_values_are_refused_or_clamped() {
        let span = &KNOBS[K::PlaqueSize as usize].scale;
        assert_eq!(clamp_val(span, Val::Ratio(f32::NAN)), None);
        assert_eq!(clamp_val(span, Val::Ratio(f32::INFINITY)), None);
        assert_eq!(clamp_val(span, Val::Ratio(100.0)), Some(Val::Ratio(2.0)));
        assert_eq!(clamp_val(&KNOBS[K::FrameCap as usize].scale, Val::Pick(9)), None);
    }

    #[test]
    fn choosing_a_cap_stands_the_net_down_but_its_own_steps_do_not() {
        let mut s = Settings::home();
        s.apply_rung(0); // a machine the net started at 60
        assert!(s.frame_guard());
        assert!(s.guard_step());
        assert_eq!(s.frame_cap(), 30);
        assert!(s.frame_guard(), "the net's own step leaves it on");
        assert_eq!(s.choose_frame_cap(3), Nudge::Moved);
        assert_eq!(s.frame_cap(), 60);
        assert!(!s.frame_guard(), "the user chose: the net stands down");
        let mut t = Settings::home();
        assert_eq!(t.choose_frame_cap(1), Nudge::Moved, "re-choosing the cap in force (20) still counts, the first time");
        assert!(!t.frame_guard());
        let mut u = Settings::home();
        u.apply_rung(3);
        assert!(!u.guard_step(), "the bottom of the ladder");
    }

    #[test]
    fn the_ladder_halves_the_frame_rate_and_stops() {
        let mut s = Settings::home();
        assert_eq!(s.rung(), Some(2), "home: 20 a second");
        s.apply_rung(0); // the whole ladder, from 60
        assert_eq!(s.rung(), Some(0));
        let mut seen = vec![s.frame_cap()];
        while s.guard_step() { seen.push(s.frame_cap()); }
        assert_eq!(seen, vec![60, 30, 20, 12]);
    }

    #[test]
    fn the_guard_judges_work_against_the_frame_budget() {
        assert!(!too_slow(0.010, 60));
        assert!(too_slow(0.015, 60));
        assert!(!too_slow(0.015, 30));
        assert_eq!(first_rung(AdapterKind::Software), 3);
    }

    #[test]
    fn on_battery_tinsel_s_own_cap_comes_down_to_30_but_a_chosen_one_stands() {
        let mut s = Settings::home();
        s.apply_rung(0); // 60, the net's choice (a discrete card)
        assert!(s.frame_guard());
        assert_eq!(s.frame_cap_now(false), 60);
        assert_eq!(s.frame_cap_now(true), 30, "on battery: down to 30");
        s.apply_rung(2); // 20: already below
        assert_eq!(s.frame_cap_now(true), 20, "never raised");
        s.apply_rung(0);
        s.stand_guard_down(); // the person pressed F4 themselves
        assert_eq!(s.frame_cap_now(true), 60, "their 60 stands on battery");
        assert_eq!(first_rung(AdapterKind::Discrete), 2, "a first run is 20 a second, even on a big card");
    }

    #[test]
    fn the_gauge_is_full_exactly_when_the_net_would_step_in() {
        for fps in [12u32, 20, 30, 60] {
            for k in 0..200 {
                let work = k as f32 * 0.0005;
                assert_eq!(frame_load(work, fps) > 1.0, too_slow(work, fps), "{work} s at {fps} fps");
            }
        }
    }

    #[test]
    fn screens_share_one_budget_when_asked() {
        assert_eq!(screen_share(1, true), 1.0);
        assert_eq!(screen_share(3, false), 1.0);
        assert_eq!(screen_share(4, true), 0.25);
        assert_eq!(Settings::home().prefs(4).share, 0.25, "sharing is on at home");
    }

    #[test]
    fn the_sign_switch_flips_and_the_cap_reads_its_label() {
        let mut s = Settings::home();
        assert!(!s.plaque());
        assert_eq!(s.toggle(Spot::Semicolon), Nudge::Moved);
        assert!(s.plaque());
        assert_eq!(s.toggle(Spot::Column(5)), Nudge::AtLimit, "no knob lives there yet");
        s.choose(K::FrameCap as usize, 0);
        assert_eq!(s.frame_cap(), 12);
    }
}
