// pulp::keybox — the wordless settings screen: a boxy keyboard floating over
// the dimmed scene. Headless on purpose: it knows caps, where they sit, what a
// press does and how a flash fades; main.rs turns winit's key codes (or a
// click) into a Cap and hands it over.
//
// Every key of the old board is drawn, working or not: the shape reads as a
// keyboard, and a key with no setting yet answers with a dull pulse, so it is
// plainly there and plainly waiting.

use super::glyphs;
use super::{Nudge, Scale, Settings, Spot, KNOBS};
use crate::draw::{GpuVertex, VertexBuffers};
use crate::sim::Vec2;

/// Every cap the screen draws. Column caps are by physical position: col 0..=8
/// is Q A Z .. O L . ; row 0 top (step down), 1 home (snap home), 2 bottom (step up).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cap {
    Col { col: u8, row: u8 },
    P,
    Esc,       // close, discarding changes
    Backspace, // a fresh scene, settings untouched
    Enter,     // save and close
    Tab,
    Semicolon, // flips the sign on and off
    Quote,     // the Great Bear: leans the screen saver sacred, or back
    Equal,     // the bulb: dim (a screen saver) or bright (projection, colours to full)
    Pip,       // I (info): Pip, whose note looms up; on the note again, the credits open (the app)
    Minus,     // the yard key: the main screen's yard (elves, reindeer, bears, penguins, aurora) or Pip2's tour
    Slash,     // finds the sign's picture: opens its folder with plaque.png selected
    Space,     // a press: the picker (everything but the bar away, the scene still and choosable); again, the keyboard
    F(u8),     // F1-F4: frame cap 0..=3
    Seed(u8),  // the number keys 1-9, 0: the cast (slot 9 is the 0 key)
    Backslash,
    Bracket(u8),
    Pick(u16), // something chosen on a designer screen (designer::Target, coded); never drawn as a cap
}

impl Cap {
    /// The designer target a Pick stands for.
    pub fn pick(self) -> Option<super::designer::Target> {
        match self { Cap::Pick(k) => super::designer::Target::from_code(k), _ => None }
    }
}

fn mix_to(a: [f32; 4], b: [f32; 4], k: f32) -> [f32; 4] { [0, 1, 2, 3].map(|i| a[i] + (b[i] - a[i]) * k) }

/// The live readings the keyboard shows each frame.
#[derive(Clone, Copy, Debug)]
pub struct Live {
    pub load: f32, // the frame's work against the safety net's budget (pulp::frame_load): the space bar's gauge
    pub cast: [CastLook; SEED_KEYS as usize], // what each number key's slot holds
    pub unsaved: bool, // a setting changed since the naughty list was written, or an elf has wet paint: Enter's floppy blinks
}

/// A number key's slot: nobody (random elves fill in), an elf benched, an elf on stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CastLook { #[default] Blank, Benched, On }

/// What the app should do after a press.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Stay,
    Close { save: bool },
    Restart, // the app builds a fresh scene
    Cast(u8), // a number key: the app rolls, benches or calls on that slot's elf
    SaveElf(u8), // the designer's Enter: the app writes this slot's draft (take_draft) to its file
    Edit(u8), // the designer is now showing this slot's elf: the app rolls one in if the slot is empty
}

#[derive(Clone, Copy)]
pub struct CapBox {
    pub cap: Cap,
    pub center: Vec2, // sim units: x in -aspect..aspect, y in -1..1 (y up)
    pub half: Vec2,
}

// ---- look ----
const KEY_W: f32 = 15.0; // keyboard width in key units (Tab 1.5 + ten keys + [ ] + the 1.5-wide \)
const KEY_H: f32 = 6.6;  // F row, number row, meter strip, three letter rows, space bar
const NUM_Y: f32 = 1.2;
const ROW_Y: f32 = 2.6;
const FIT_W: f32 = 0.90;
const FIT_H: f32 = 0.80;
const CAP_FILL: f32 = 0.90;
const CAP_ROUND: f32 = 0.14;
const CAP_EDGE: f32 = 0.035;
const DIM: f32 = 0.55;                              // how far the scene behind darkens...
const DIM_TO: [f32; 3] = [0.010, 0.014, 0.040];     // ...toward the night sky
const TUNER_DIM: f32 = 0.78;                        // the tuner sits on a deeper dim: its glasses need the contrast
const C_CAP: [f32; 4] = [0.04, 0.05, 0.08, 0.86];
const C_RIM: [f32; 4] = [0.26, 0.32, 0.40, 0.95];   // frosted blue-grey
const C_FLASH: [f32; 3] = [0.95, 0.20, 0.16];        // a press that did something: a festive red glow
const C_DULL: [f32; 3] = [0.34, 0.36, 0.42];         // a press that couldn't: a dull pulse
const BLINK: f32 = 4.0; // rad/s: the unsaved floppy's blink
pub const SAVE_SHOW: f32 = 0.75; // seconds the pencil writes on the floppy before a save completes
const WET_GRACE: f32 = 3.0; // seconds a second Esc has to confirm throwing wet paint away
const BREATH: f32 = 3.0; // rad/s: Tab's halo while armed
const FLICK: f32 = 0.38; // rad: the brush's flick either way
const FLICK_RATE: f32 = 7.0; // rad/s
const DRIP_RATE: f32 = 0.9; // drops a second
const ARMED_HUSH: f32 = 0.78; // how far the sleeping keys sink while Tab is armed
const FLASH_TIME: f32 = 0.30;
const SHAKE: f32 = 0.05;
const C_BUMP: [f32; 4] = [0.46, 0.52, 0.60, 1.0];   // the F and J home ridges
const C_TICK: [f32; 4] = [0.30, 0.34, 0.40, 0.9];
const C_TICK_ON: [f32; 4] = [1.00, 0.80, 0.36, 1.0]; // a warm gold: lit, chosen, on
pub const SEED_KEYS: u8 = 10;

pub struct Keybox {
    pub caps: Vec<CapBox>,
    unit: f32,
    aspect: f32,
    flashes: Vec<(Cap, f32, Nudge)>, // (cap, when pressed, what happened)
    pub picking: bool,               // the Space picker: only the bar stays; the scene shows undimmed, still, choosable (pulp::picker)
    pub chosen: Option<(crate::scene::Who, f32)>, // what the picker last took, and when (an animal or thing: for the tuner)
    pub armed: bool,                 // Tab pressed: the next number key opens that elf in the editor
    pub saving: Option<f32>,         // Enter pressed: the pencil writes on the floppy for SAVE_SHOW, then PULP saves and closes
    pub esc_warned: Option<f32>,     // when Esc last shrugged at wet paint: a second Esc soon after closes anyway
    pub book: crate::swatch::Book,   // the swatch book (the app loads it, and writes it when let_go says it changed)
    pub drafts: Vec<Option<crate::design::ElfDesign>>, // the designer's unsaved edits, per slot: they die with PULP
    pub designer: Option<super::designer::Designer>, // the elf designer, while open (or flying home into Tab)
    pub armed_at: f32,               // when Tab armed: the brush's flick and drip keep time from here
    pub note: Option<f32>,           // Pip's note, out since then (` pressed); any press puts it away
    credits: bool,                   // the note was clicked: the app opens the credits (take_credits)
    pub tuner: Option<super::tuner::Tuner>, // a species' finish, part by part (picked with Space: pulp::tuner)
    pub livery_saved: crate::livery::PaintShop, // every species' finish as written (the app hands it over on open, and after saves)
    pub livery_draft: Option<crate::livery::PaintShop>, // the tuner's unsaved edits (wet paint, like the designer's drafts)
    livery_save: Option<crate::livery::Species>, // the tuner's floppy (or Enter) asked for this species' file: the app writes it
}

// roadmap: place each key at its real-keyboard spot in key units (rows
// staggered like a real board), then scale so the whole board fits FIT_W x
// FIT_H of the window and centre it. y runs down in key units, up on screen.
fn layout(aspect: f32) -> (Vec<CapBox>, f32) {
    let unit = (FIT_W * 2.0 * aspect / KEY_W).min(FIT_H * 2.0 / KEY_H);
    let mut caps = Vec::new();
    let mut put = |cap: Cap, x: f32, y: f32, w: f32| {
        let cx = (x + w * 0.5 - KEY_W * 0.5) * unit;
        let cy = (KEY_H * 0.5 - (y + 0.5)) * unit;
        caps.push(CapBox { cap, center: Vec2::new(cx, cy), half: Vec2::new((w - 1.0 + CAP_FILL) * 0.5 * unit, CAP_FILL * 0.5 * unit) });
    };
    put(Cap::Esc, 0.0, 0.0, 1.0);
    put(Cap::Tab, 0.0, ROW_Y, 1.5);
    for i in 0..4u8 { put(Cap::F(i), 2.0 + i as f32, 0.0, 1.0); }
    for i in 0..SEED_KEYS { put(Cap::Seed(i), 1.0 + i as f32, NUM_Y, 1.0); }
    put(Cap::Minus, 11.0, NUM_Y, 1.0); // where - sits: the yards
    put(Cap::Equal, 12.0, NUM_Y, 1.0); // where = sits: just left of Backspace
    put(Cap::Backspace, KEY_W - 2.0, NUM_Y, 2.0);
    let rows = [(ROW_Y, 1.5), (ROW_Y + 1.0, 1.75), (ROW_Y + 2.0, 2.25)];
    for (row, (y, x0)) in rows.iter().enumerate() {
        // I (info) is Pip's (user, session 3: on the ` key, left of 1, Pip was taken for a regular at a glance)
        for col in 0..9u8 { put(if (col, row) == (PIP_COL, 0) { Cap::Pip } else { Cap::Col { col, row: row as u8 } }, x0 + col as f32, *y, 1.0); }
    }
    put(Cap::P, 1.5 + 9.0, ROW_Y, 1.0);
    put(Cap::Bracket(0), 1.5 + 10.0, ROW_Y, 1.0);
    put(Cap::Bracket(1), 1.5 + 11.0, ROW_Y, 1.0);
    put(Cap::Backslash, 1.5 + 12.0, ROW_Y, 1.5);
    put(Cap::Semicolon, 1.75 + 9.0, ROW_Y + 1.0, 1.0);
    put(Cap::Slash, 2.25 + 9.0, ROW_Y + 2.0, 1.0);
    put(Cap::Quote, 1.75 + 10.0, ROW_Y + 1.0, 1.0);
    put(Cap::Enter, 1.75 + 11.0, ROW_Y + 1.0, KEY_W - 12.75);
    put(Cap::Space, 3.75, ROW_Y + 3.0, 6.25);
    (caps, unit)
}

/// Pip's column on the top letter row: I's spot (info).
pub const PIP_COL: u8 = 7;

fn knob_at_col(col: u8) -> Option<usize> {
    KNOBS.iter().position(|k| k.spot == Spot::Column(col))
}
fn knob_at(spot: Spot) -> Option<usize> {
    KNOBS.iter().position(|k| k.spot == spot)
}

impl Keybox {
    pub fn new(aspect: f32) -> Keybox {
        let (caps, unit) = layout(aspect);
        Keybox { caps, unit, aspect, flashes: Vec::new(), picking: false, chosen: None, armed: false, armed_at: 0.0, designer: None, drafts: vec![None; SEED_KEYS as usize], book: crate::swatch::empty(), esc_warned: None, saving: None, note: None, credits: false, tuner: None, livery_saved: crate::livery::PaintShop::stock(), livery_draft: None, livery_save: None }
    }

    /// Rebuild the layout for a new window shape, keeping any flashes in flight.
    pub fn resize(&mut self, aspect: f32) {
        let (caps, unit) = layout(aspect);
        self.caps = caps;
        self.unit = unit;
        self.aspect = aspect;
        let door = self.door();
        if let Some(d) = self.designer.as_mut() { d.resize(aspect, door); }
        if let Some(t) = self.tuner.as_mut() { t.resize(aspect); }
    }

    /// The Tab key's box: where the designer falls out of, and flies home to.
    fn door(&self) -> super::designer::Rect {
        self.caps.iter().find(|c| c.cap == Cap::Tab).map_or(super::designer::Rect { c: Vec2::new(0.0, 0.0), h: Vec2::new(0.05, 0.05) }, |c| super::designer::Rect { c: c.center, h: c.half })
    }

    /// Which cap a point (sim units) falls on, for clicks.
    pub fn hit(&self, p: Vec2, now: f32) -> Option<Cap> {
        if self.tuner.is_some() { return None; } // the tuner takes the pointer through grab, not as caps
        if let Some(d) = self.designer.as_ref().filter(|d| !d.closed(now)) { return d.hit(p, now).map(|t| Cap::Pick(t.code())); }
        // Pip's note out: a click on it is Pip's key again (the credits); anywhere else, whatever's there (it puts the note away)
        if self.note.is_some() { let (c, h) = self.note_box(); if (p.x - c.x).abs() <= h.x && (p.y - c.y).abs() <= h.y { return Some(Cap::Pip); } }
        self.caps.iter()
            .filter(|c| !self.picking || c.cap == Cap::Space)
            .find(|c| (p.x - c.center.x).abs() <= c.half.x && (p.y - c.center.y).abs() <= c.half.y)
            .map(|c| c.cap)
    }

    // roadmap: a column key steps, snaps or steps its knob (when one lives
    // there); F keys choose the frame cap; ; flips the sign; Backspace asks for a
    // fresh scene; Enter and Esc close (saving or not); Space opens the picker
    // (and Space or Esc closes it again). Every other key is blank: a dull pulse. Each press
    // records a flash, bright if something changed, dull if not.
    pub fn press(&mut self, cap: Cap, s: &mut Settings, now: f32) -> Action {
        // the tuner, while open: Esc back to the picker; Enter saves this species (as its floppy does); Backspace
        // throws its unsaved paint away (as restore does). Space and the rest do nothing here (user, session 4:
        // "if picker-edit mode is engaged a second space would do nothing")
        if let Some(t) = self.tuner.as_ref() {
            let species = t.species;
            let nudge = match cap {
                Cap::Esc => { self.tuner = None; self.picking = true; Nudge::Moved }
                Cap::Enter => { self.save_livery(species, now); Nudge::Moved }
                Cap::Backspace => { self.restore_livery(species); Nudge::Moved }
                _ => Nudge::AtLimit,
            };
            self.flashes.push((Cap::Space, now, nudge));
            return Action::Stay;
        }
        // Pip's note: out, a press on it asks for the credits (once it's fully up); any other press just puts it away
        if let Some(t) = self.note.take() {
            if cap == Cap::Pip && now - t >= glyphs::LOOM { self.credits = true; }
            self.flashes.push((Cap::Pip, now, Nudge::Moved));
            return Action::Stay;
        }
        if self.picking {
            let nudge = if matches!(cap, Cap::Space | Cap::Esc) { self.picking = false; Nudge::Moved } else { Nudge::AtLimit };
            self.flashes.push((Cap::Space, now, nudge));
            return Action::Stay;
        }
        if cap == Cap::Pip && self.designer.is_none() && !self.armed {
            self.note = Some(now);
            self.flashes.push((cap, now, Nudge::Moved));
            return Action::Stay;
        }
        // the designer, while open, takes every key; it drops away once it has flown home
        if let Some(d) = self.designer.as_mut() {
            d.settle(now);
            if d.closed(now) { self.designer = None; }
        }
        if let Some(d) = self.designer.as_mut() {
            // the floppy (or Enter, unadvertised) keeps the elf's draft: the app writes its file;
            // restore (or Backspace) throws it away, back to the elf as saved
            let slot = d.slot();
            use super::designer::Target;
            let cap = match cap.pick() { Some(Target::Save) => Cap::Enter, Some(Target::Restore) => Cap::Backspace, _ => cap };
            match (cap, slot) {
                (Cap::Enter, Some(k)) if self.drafts.get(k as usize).is_some_and(|x| x.is_some()) => { d.wrote(now); return Action::SaveElf(k) }
                (Cap::Backspace, Some(k)) => { if let Some(x) = self.drafts.get_mut(k as usize) { *x = None; } return Action::Stay; }
                _ => {}
            }
            let (_, swapped) = d.press(cap, now);
            return swapped.map_or(Action::Stay, Action::Edit);
        }
        // armed (Tab was pressed): only the numbers and Tab are awake. A number
        // opens its elf; Tab or Esc backs out; anything else just shrugs.
        if self.armed {
            let (nudge, action) = match cap {
                Cap::Seed(i) => (Nudge::Moved, self.edit_elf(i, now)),
                Cap::Tab | Cap::Esc => { self.armed = false; (Nudge::Moved, Action::Stay) }
                Cap::Space => { self.armed = false; self.picking = true; (Nudge::Moved, Action::Stay) }
                _ => (Nudge::AtLimit, Action::Stay),
            };
            self.flashes.retain(|f| f.0 != cap && now - f.1 < FLASH_TIME * 4.0);
            self.flashes.push((cap, now, nudge));
            return action;
        }
        if self.saving.is_some() { return Action::Stay; } // writing: nothing else till it's done
        let (nudge, action) = match cap {
            Cap::Col { col, row } => match knob_at_col(col) {
                Some(i) => (match row { 0 => s.step(i, -1), 1 => s.snap_home(i), _ => s.step(i, 1) }, Action::Stay),
                None => (Nudge::AtLimit, Action::Stay),
            },
            Cap::F(n) => (s.choose_frame_cap(n as usize), Action::Stay),
            Cap::Semicolon => (s.toggle(Spot::Semicolon), Action::Stay),
            Cap::Backslash => (s.toggle(Spot::Tab), Action::Stay), // the strings switch, moved off Tab
            Cap::P => (s.toggle(Spot::Look), Action::Stay), // the look: paper or shine
            Cap::Bracket(0) => (s.cycle(Spot::Climate), Action::Stay), // the thermometer: normal, warm, polar...
            Cap::Bracket(1) => (s.toggle(Spot::LookUp), Action::Stay), // look up at the aurora, or keep ahead
            Cap::Quote => (s.toggle(Spot::GreatBear), Action::Stay), // the Great Bear: the sky first, or the elves' green
            Cap::Equal => (s.toggle(Spot::Bulb), Action::Stay), // the bulb: dim or bright
            Cap::Minus => (s.cycle(Spot::Yard), Action::Stay), // the yards, face by face (the app moves the screens)
            Cap::Pip => (Nudge::AtLimit, Action::Stay), // Pip waits while Tab's armed
            Cap::Slash => (Nudge::Moved, Action::Stay), // the app opens the folder
            Cap::Backspace => (Nudge::Moved, Action::Restart),
            // the pencil writes first (so a first save teaches what the floppy means); `ripe` closes
            Cap::Enter => { self.saving.get_or_insert(now); (Nudge::Moved, Action::Stay) }
            // wet paint (unsaved designer elves): the first Esc only shrugs and lights the wet keys;
            // a second within WET_GRACE throws them away and closes
            Cap::Esc if self.wet() && self.esc_warned.is_none_or(|t| now - t > WET_GRACE) => {
                self.esc_warned = Some(now);
                for (k, _) in self.drafts.iter().enumerate().filter(|(_, d)| d.is_some()) {
                    self.flashes.push((Cap::Seed(k as u8), now, Nudge::Moved));
                }
                (Nudge::AtLimit, Action::Stay)
            }
            Cap::Esc => (Nudge::Moved, Action::Close { save: false }),
            Cap::Space => { self.picking = true; (Nudge::Moved, Action::Stay) }
            Cap::Seed(i) => (Nudge::Moved, Action::Cast(i)),
            // the editor key, just left of the 1: arms; the next number chooses whom to edit
            Cap::Tab => { self.armed = true; self.armed_at = now; (Nudge::Moved, Action::Stay) }
            Cap::Bracket(_) | Cap::Pick(_) => (Nudge::AtLimit, Action::Stay),
        };
        self.flashes.retain(|f| f.0 != cap && now - f.1 < FLASH_TIME * 4.0);
        self.flashes.push((cap, now, nudge));
        action
    }

    /// A key (or the mouse button) let go. Nothing waits on a release now: the space bar's
    /// hold-to-peek became the press-for-the-picker (session 4). Kept so main's key path stays whole.
    pub fn release(&mut self, _cap: Cap) {}

    /// The designer, opened on a number key's elf (Tab then a number, or a cast elf clicked in the picker).
    pub fn edit_elf(&mut self, slot: u8, now: f32) -> Action {
        self.armed = false;
        self.picking = false;
        self.designer = Some(super::designer::Designer::open(self.aspect, self.door(), slot, now));
        Action::Edit(slot)
    }

    // roadmap: a click in the picker took an actor. A cast elf (its number
    // key found by the app from its seed) falls into the designer; one of a
    // species the tuner can show opens the tuner on that species; anything
    // else is remembered and flashes, and the picker stays up so another can
    // be tried.
    pub fn took(&mut self, who: crate::scene::Who, slot: Option<u8>, now: f32) -> Action {
        if let Some(k) = slot { return self.edit_elf(k, now); }
        if let crate::scene::Who::Kind { species, .. } = who {
            if species.tunable() {
                self.tuner = Some(super::tuner::Tuner::open(species, self.aspect));
                self.picking = false;
                return Action::Stay;
            }
        }
        self.chosen = Some((who, now));
        Action::Stay
    }

    fn flash(&self, cap: Cap, now: f32) -> Option<(f32, Nudge, f32)> {
        let &(_, t0, n) = self.flashes.iter().rev().find(|f| f.0 == cap)?;
        let t = now - t0;
        if !(0.0..=FLASH_TIME * 4.0).contains(&t) { return None; }
        Some(((-t / FLASH_TIME).exp(), n, t))
    }

    // roadmap: dim the scene, then each cap (rim, then face, both warmed by a
    // fresh flash), its glyph, and the meters. While picking: no dimming, and
    // only the space bar, held lit, so the scene is all there is to choose from.
    pub fn draw(&self, geo: &mut VertexBuffers<GpuVertex, u32>, s: &Settings, now: f32, live: Live, cast: &[Option<crate::design::ElfDesign>]) {
        if let Some(t) = self.tuner.as_ref() {
            quad(geo, self.aspect, Vec2::new(0.0, 0.0), Vec2::new(self.aspect, 1.0), [DIM_TO[0], DIM_TO[1], DIM_TO[2], TUNER_DIM]);
            t.draw(geo, self.shop_shown(), &self.book, self.livery_dirty(t.species), now);
            return;
        }
        match self.designer.as_ref() {
            Some(d) => {
                let dirty = d.slot().is_some_and(|k| self.drafts.get(k as usize).is_some_and(|x| x.is_some()));
                d.draw(geo, &self.shown(cast), &self.book, dirty, now, &|g| self.board(g, s, now, live, cast))
            }
            None => self.board(geo, s, now, live, cast),
        }
    }

    /// The cast as the designer shows it: as saved, with every draft laid in.
    fn shown(&self, cast: &[Option<crate::design::ElfDesign>]) -> Vec<Option<crate::design::ElfDesign>> {
        cast.iter().enumerate().map(|(k, d)| self.drafts.get(k).cloned().flatten().or_else(|| d.clone())).collect()
    }

    /// The elf on the designer, as shown (its draft if it has one).
    fn on_bench(&self, cast: &[Option<crate::design::ElfDesign>]) -> Option<crate::design::ElfDesign> {
        let k = self.designer.as_ref()?.slot()? as usize;
        self.drafts.get(k).cloned().flatten().or_else(|| cast.get(k).cloned().flatten())
    }

    /// Once the pencil has written for SAVE_SHOW after Enter: time to save and close (the app polls).
    pub fn ripe(&mut self, now: f32) -> Option<Action> {
        let t = self.saving?;
        (now - t >= SAVE_SHOW).then(|| { self.saving = None; Action::Close { save: true } })
    }

    /// Whether any elf has unsaved designer changes, or any species unsaved tuner paint (wet paint).
    pub fn wet(&self) -> bool { self.drafts.iter().any(|d| d.is_some()) || self.livery_wet() }

    // ---- the tuner's paint ----

    /// Every species' finish as shown: the tuner's draft, else as saved.
    pub fn shop_shown(&self) -> &crate::livery::PaintShop { self.livery_draft.as_ref().unwrap_or(&self.livery_saved) }

    /// Whether a species has unsaved tuner paint.
    pub fn livery_dirty(&self, s: crate::livery::Species) -> bool {
        self.livery_draft.as_ref().is_some_and(|d| d.livery(s).text() != self.livery_saved.livery(s).text())
    }
    pub fn livery_wet(&self) -> bool { crate::livery::SPECIES.iter().any(|s| self.livery_dirty(*s)) }

    /// The tuner made an edit: it goes into the draft (begun from what's saved).
    fn apply_livery(&mut self, e: Option<(crate::livery::Part, crate::livery::Finish)>) {
        let Some((p, f)) = e else { return };
        let saved = &self.livery_saved;
        self.livery_draft.get_or_insert_with(|| saved.clone()).set(p, f);
    }

    /// Save a species' paint: the pencil writes on the tuner's floppy, and the app is asked to write the file.
    fn save_livery(&mut self, s: crate::livery::Species, now: f32) {
        if !self.livery_dirty(s) { return; }
        if let Some(t) = self.tuner.as_mut() { t.wrote_at = Some(now); }
        self.livery_save = Some(s);
    }

    /// Throw a species' unsaved paint away: back to how it's saved.
    fn restore_livery(&mut self, s: crate::livery::Species) {
        let saved = self.livery_saved.livery(s).clone();
        if let Some(d) = self.livery_draft.as_mut() { d.put(saved); }
    }

    /// Put a whole species back to stock (its original dragged out of the tuner's bin): unsaved paint like
    /// any other, so the floppy (or Enter) writes it, and writing stock removes the species' file.
    fn stock_livery(&mut self, s: crate::livery::Species) {
        let saved = &self.livery_saved;
        self.livery_draft.get_or_insert_with(|| saved.clone()).put(crate::livery::Livery::stock(s));
    }

    /// The species whose file the app should write now (the floppy, or Enter on the tuner), once.
    pub fn take_livery_save(&mut self) -> Option<crate::livery::Species> { self.livery_save.take() }

    /// The app wrote a species' file: its draft is the saved paint from now on.
    pub fn livery_written(&mut self, s: crate::livery::Species) {
        if let Some(d) = self.livery_draft.as_ref() { let l = d.livery(s).clone(); self.livery_saved.put(l); }
    }

    /// Every unsaved elf, for PULP's Enter to write with the settings.
    pub fn take_all_drafts(&mut self) -> Vec<(u8, crate::design::ElfDesign)> {
        self.drafts.iter_mut().enumerate().filter_map(|(k, d)| d.take().map(|d| (k as u8, d))).collect()
    }

    /// Hand a slot's draft over to be written (it's the saved elf from now on).
    pub fn take_draft(&mut self, slot: u8) -> Option<crate::design::ElfDesign> { self.drafts.get_mut(slot as usize)?.take() }

    // ---- the pointer on the designer's dolly ----

    /// Pressed at `p`: true if it took hold of a piece of the dolly (then it isn't a click).
    pub fn grab(&mut self, p: Vec2, now: f32, cast: &[Option<crate::design::ElfDesign>]) -> bool {
        // the tuner: its buttons, its parts, its samples, its knobs
        if let Some(t) = self.tuner.as_mut() {
            use super::tuner::Press;
            let shop = self.livery_draft.as_ref().unwrap_or(&self.livery_saved);
            let (press, e) = t.grab(p, shop, &self.book);
            let species = t.species;
            self.apply_livery(e);
            match press {
                Press::Back => { self.tuner = None; self.picking = true; }
                Press::Restore => self.restore_livery(species),
                Press::Save => self.save_livery(species, now),
                Press::Took | Press::Nothing => {}
            }
            return press != Press::Nothing;
        }
        let d = self.on_bench(cast);
        let book = &self.book;
        let took = self.designer.as_mut().is_some_and(|b| b.grab(p, now, d.as_ref(), book));
        self.keep_pending();
        took
    }

    /// The pointer moved: a held piece follows it.
    pub fn drag(&mut self, p: Vec2, now: f32, cast: &[Option<crate::design::ElfDesign>]) {
        if let Some(t) = self.tuner.as_mut() {
            let shop = self.livery_draft.as_ref().unwrap_or(&self.livery_saved);
            let e = t.drag(p, shop);
            self.apply_livery(e);
            return;
        }
        if !self.designer.as_ref().is_some_and(|b| b.gripping()) { return; }
        let d = self.on_bench(cast);
        let book = &self.book;
        if let Some(b) = self.designer.as_mut() { b.drag(p, now, d.as_ref(), book); }
        self.keep_pending();
    }

    // roadmap: let go: the designer says what the drop did. A piece's or a
    // swatch's fabric taken by a piece goes into the elf as shown (its draft,
    // else as saved), which becomes the slot's draft until it's saved or
    // restored. The book's own changes (kept, swapped, cleared) happen here
    // too, and the answer says so, for the app to write the book's file.
    /// An edit the designer's loom made becomes its slot's draft.
    fn keep_pending(&mut self) {
        if let Some((slot, e)) = self.designer.as_mut().and_then(|b| b.take_pending()) {
            if let Some(x) = self.drafts.get_mut(slot as usize) { *x = Some(e); }
        }
    }

    /// Let go at `p`; true if the swatch book changed.
    pub fn let_go(&mut self, p: Vec2, now: f32, cast: &[Option<crate::design::ElfDesign>]) -> bool {
        use super::designer::Outcome;
        if let Some(t) = self.tuner.as_mut() {
            // a part's edit goes into the draft; a part dropped on a book cell is kept there (the app writes the book)
            let shop = self.livery_draft.as_ref().unwrap_or(&self.livery_saved);
            let drop = t.let_go(p, shop);
            let species = t.species;
            self.apply_livery(drop.edit);
            // the bin: a part dropped in has its original back; the original carried out puts the species back
            if let Some(part) = drop.clear { let saved = &self.livery_saved; self.livery_draft.get_or_insert_with(|| saved.clone()).clear(part); }
            if drop.original { self.stock_livery(species); }
            let Some((k, sw)) = drop.keep else { return false };
            if let Some(cell) = self.book.get_mut(k) { *cell = Some(sw); }
            return true;
        }
        let d = self.on_bench(cast);
        let Some(out) = self.designer.as_mut().and_then(|b| b.let_go(p, now, d.as_ref(), &self.book)) else { return false };
        let mut draft = |slot: u8, f: &dyn Fn(&mut crate::design::ElfDesign) -> bool| {
            let Some(mut e) = d.clone() else { return };
            if f(&mut e) { if let Some(x) = self.drafts.get_mut(slot as usize) { *x = Some(e); } }
        };
        match out {
            Outcome::Fabric(slot, from, to) => { draft(slot, &|e| e.take_fabric(from, to)); false }
            Outcome::Wear(slot, sw, to) => { draft(slot, &|e| e.put_fabric(to, &sw)); false }
            Outcome::Keep(k, sw) => { self.book[k] = Some(sw); true }
            Outcome::Swap(k, j) => { self.book.swap(k, j); true }
            Outcome::Clear(k) => { self.book[k] = None; true }
        }
    }

    /// The keyboard itself (level 0 of the designer's falls).
    fn board(&self, geo: &mut VertexBuffers<GpuVertex, u32>, s: &Settings, now: f32, live: Live, cast: &[Option<crate::design::ElfDesign>]) {
        let a = self.aspect;
        if !self.picking {
            quad(geo, a, Vec2::new(0.0, 0.0), Vec2::new(a, 1.0), [DIM_TO[0], DIM_TO[1], DIM_TO[2], DIM]);
        }
        for c in &self.caps {
            if self.picking && c.cap != Cap::Space { continue; }
            let (glow, kind, t) = self.flash(c.cap, now).unwrap_or((0.0, Nudge::Moved, 0.0));
            let shake = if kind == Nudge::AtLimit { SHAKE * self.unit * glow * (t * 45.0).sin() } else { 0.0 };
            let ctr = c.center.add(Vec2::new(shake, 0.0));
            let hot = if kind == Nudge::AtLimit { C_DULL } else { C_FLASH };
            let mix = |base: [f32; 4], k: f32| [base[0] + (hot[0] - base[0]) * k, base[1] + (hot[1] - base[1]) * k, base[2] + (hot[2] - base[2]) * k, base[3]];
            let glow = if self.picking { 1.0 } else { glow };
            let look = match c.cap { Cap::Seed(i) => live.cast.get(i as usize).copied().unwrap_or_default(), _ => CastLook::Blank };
            let roll_call = self.armed && matches!(c.cap, Cap::Seed(_)); // armed: every slot's rim lit: pick one to paint
            let lit = self.is_selected(c.cap, s) || look == CastLook::On || roll_call;
            let rim = mix(if lit { C_TICK_ON } else { C_RIM }, glow);
            // unsaved changes (settings, or wet paint): Enter's floppy breathes and its rim blinks lit
            let unsaved = live.unsaved && c.cap == Cap::Enter && !self.picking;
            let rim = if unsaved { let k = 0.5 + 0.5 * (now * BLINK).sin(); mix_to(rim, C_TICK_ON, k) } else { rim };
            if unsaved {
                let breath = 0.5 + 0.5 * (now * BLINK).sin();
                let g = self.unit * (0.04 + 0.04 * breath);
                rounded(geo, a, ctr, Vec2::new(c.half.x + g, c.half.y + g), self.unit * CAP_ROUND + g, [C_TICK_ON[0], C_TICK_ON[1], C_TICK_ON[2], 0.10 + 0.22 * breath]);
            }
            if self.armed && c.cap == Cap::Tab {
                // a slow warm breath around Tab: something's waiting on your next key
                let breath = 0.5 + 0.5 * ((now - self.armed_at) * BREATH).sin();
                let g = self.unit * (0.05 + 0.04 * breath);
                rounded(geo, a, ctr, Vec2::new(c.half.x + g, c.half.y + g), self.unit * CAP_ROUND + g, [C_FLASH[0], C_FLASH[1], C_FLASH[2], 0.12 + 0.22 * breath]);
            }
            rounded(geo, a, ctr, c.half, self.unit * CAP_ROUND, rim);
            let e = self.unit * CAP_EDGE;
            let face = Vec2::new(c.half.x - e, c.half.y - e);
            rounded(geo, a, ctr, face, self.unit * (CAP_ROUND - CAP_EDGE), mix(C_CAP, glow * 0.45));
            match c.cap {
                Cap::F(n) => glyphs::frames(geo, a, ctr, face, n as usize + 1),
                Cap::Backspace => glyphs::poof_seed(geo, a, ctr, face),
                Cap::Esc => glyphs::door(geo, a, ctr, face),
                Cap::Enter => match self.saving {
                    Some(t0) => glyphs::floppy_writing(geo, a, ctr, face, (now - t0) / SAVE_SHOW),
                    None => glyphs::floppy(geo, a, ctr, face),
                },
                Cap::Semicolon => glyphs::paper_pencil(geo, a, ctr, face),
                Cap::Slash => glyphs::look_at_disk(geo, a, ctr, face), // find the picture: look at the disk
                Cap::Col { col, row } => column_glyph(geo, a, ctr, face, col, row, s),
                Cap::Tab => self.editor_glyph(geo, ctr, face, cast, now),
                Cap::Backslash => glyphs::strings(geo, a, ctr, face),
                // the look as it is: its swatch in front, the other peeking out behind; a press shuffles them
                Cap::P => {
                    let swap = self.flashes.iter().rev().find(|f| f.0 == Cap::P).map_or(1.0, |f| (now - f.1) / glyphs::SWAP);
                    glyphs::look_swatches(geo, a, ctr, face, s.look(), swap)
                }
                // the temperature: the mercury at its mark, running to a new one after a press
                Cap::Bracket(0) => {
                    let rise = self.flashes.iter().rev().find(|f| f.0 == Cap::Bracket(0)).map_or(1.0, |f| (now - f.1) / glyphs::RISE);
                    glyphs::thermometer(geo, a, ctr, face, s.temperature(), rise)
                }
                // looking up: the camera's view tilting up and widening, or level ahead; swinging after a press
                Cap::Bracket(1) => {
                    let swing = self.flashes.iter().rev().find(|f| f.0 == Cap::Bracket(1)).map_or(1.0, |f| (now - f.1) / glyphs::TILT);
                    glyphs::sky_camera(geo, a, ctr, face, s.look_up(), swing)
                }
                // the Great Bear: the Dipper's seven stars, lit and joined when on; a twinkle runs along them after a press
                Cap::Quote => {
                    let lit = self.flashes.iter().rev().find(|f| f.0 == Cap::Quote).map_or(1.0, |f| (now - f.1) / glyphs::TWINKLE);
                    glyphs::great_bear(geo, a, ctr, face, s.great_bear(), lit)
                }
                // the bulb: dim amber, or bright with a wisp rising off it; a flicker after a press
                Cap::Equal => {
                    let flick = self.flashes.iter().rev().find(|f| f.0 == Cap::Equal).map_or(1.0, |f| (now - f.1) / glyphs::FLICK);
                    glyphs::bulb(geo, a, ctr, face, s.bright(), flick, now)
                }
                Cap::Pip => glyphs::pip(geo, a, ctr, face, self.note.is_some(), now), // Pip, the note-keeper
                Cap::Minus => glyphs::yard_face(geo, a, ctr, face, s.yard_face(), now), // which yard, or Pip2's tour
                Cap::Space => load_line(geo, a, ctr, face, live.load, now), // seen while picking: that's when the scene is watched
                // armed: every regular in full colour, benched ones too (you can't paint
                // Bobby if all you can see of him is frost); empty slots stay outlines
                Cap::Seed(i) if roll_call => match cast.get(i as usize).and_then(|d| d.as_ref()) {
                    Some(d) if look != CastLook::Blank => portrait(geo, a, ctr, face, d, true),
                    _ => empty_slot(geo, a, ctr, face),
                },
                Cap::Seed(i) => {
                    // a regular as they'll be: their draft if the designer changed them, else as saved
                    let shown = self.drafts.get(i as usize).and_then(|d| d.as_ref()).or_else(|| cast.get(i as usize).and_then(|d| d.as_ref()));
                    match shown {
                        // a regular: their own little portrait, in full colour on stage, frosted on the bench
                        Some(d) if look != CastLook::Blank => portrait(geo, a, ctr, face, d, look == CastLook::On),
                        _ => empty_slot(geo, a, ctr, face), // nobody yet: a dotted outline, someone could go here
                    }
                    // wet paint: unsaved designer changes (Enter keeps them, Esc twice throws them away)
                    if self.drafts.get(i as usize).is_some_and(|d| d.is_some()) {
                        glyphs::wet_drop(geo, a, Vec2::new(ctr.x + 0.72 * face.x, ctr.y + 0.66 * face.y), 0.22 * face.x.min(face.y), now);
                    }
                }
                _ => {} // blank: waiting for a setting
            }
            self.bump(geo, c, ctr);
            // armed: every key but the numbers and Tab sinks back into the dark
            if self.armed && !self.picking && !matches!(c.cap, Cap::Seed(_) | Cap::Tab) {
                rounded(geo, a, c.center, c.half, self.unit * CAP_ROUND, [DIM_TO[0], DIM_TO[1], DIM_TO[2], ARMED_HUSH]);
            }
        }
        if !self.picking && !self.armed { self.meters(geo, s); }
        // Pip's note, looming up over the board from Pip's key
        if let (Some(t), false) = (self.note, self.picking) {
            if let Some(pk) = self.caps.iter().find(|c| c.cap == Cap::Pip) {
                let (c, h) = self.note_box();
                glyphs::pip_note(geo, self.aspect, pk.center, c, h, ((now - t) / glyphs::LOOM).clamp(0.0, 1.0), now);
            }
        }
    }

    /// The credits were asked for (Pip's note clicked): true once.
    pub fn take_credits(&mut self) -> bool { std::mem::take(&mut self.credits) }

    /// Where Pip's note sits once it's up: the middle of the board, about a third of it.
    fn note_box(&self) -> (Vec2, Vec2) {
        let (lo, hi) = self.caps.iter().fold((Vec2::new(f32::MAX, f32::MAX), Vec2::new(f32::MIN, f32::MIN)), |(lo, hi), c| (Vec2::new(lo.x.min(c.center.x), lo.y.min(c.center.y)), Vec2::new(hi.x.max(c.center.x), hi.y.max(c.center.y))));
        let h = 0.36 * (hi.y - lo.y);
        (Vec2::new(0.5 * (lo.x + hi.x), 0.5 * (lo.y + hi.y)), Vec2::new(0.8 * h, h))
    }

    fn is_selected(&self, cap: Cap, s: &Settings) -> bool {
        match cap {
            Cap::F(n) => knob_at(Spot::FKeys).is_some_and(|i| s.get(i) == super::Val::Pick(n as usize)),
            Cap::Semicolon => s.plaque(),
            Cap::Quote => s.great_bear(),
            Cap::Equal => s.bright(),
            Cap::Backslash => s.pick(super::K::Strings) == 1,
            Cap::Tab => self.armed,
            _ => false,
        }
    }

    // roadmap: the editor key (Tab): a dolly (the first regular on the cast
    // list; nobody yet, a plain wee elf) with a wet paintbrush leaning in,
    // its tip at the dolly's sleeve, mid-dab.
    fn editor_glyph(&self, geo: &mut VertexBuffers<GpuVertex, u32>, ctr: Vec2, face: Vec2, cast: &[Option<crate::design::ElfDesign>], now: f32) {
        let a = self.aspect;
        let sitter = cast.iter().flatten().next();
        let half = Vec2::new(face.x * 0.5, face.y);
        let left = Vec2::new(ctr.x - face.x * 0.22, ctr.y);
        match sitter {
            Some(d) => portrait(geo, a, left, half, d, true),
            None => glyphs::dolly(geo, a, left, half),
        }
        // at rest the tip sits on the elf's sleeve; armed, the wrist flicks it to and fro and it drips
        let t = now - self.armed_at;
        let (swing, drip) = if self.armed { (FLICK * (t * FLICK_RATE).sin(), (t * DRIP_RATE).fract()) } else { (0.0, 0.0) };
        glyphs::wet_brush(geo, a, Vec2::new(ctr.x + face.x * 0.09, ctr.y + face.y * 0.10), Vec2::new(face.x * 0.55, face.y * 0.9), swing, drip);
    }

    /// The F and J home bumps: a short ridge low on the cap.
    fn bump(&self, geo: &mut VertexBuffers<GpuVertex, u32>, c: &CapBox, ctr: Vec2) {
        if let Cap::Col { col: 3 | 6, row: 1 } = c.cap {
            quad(geo, self.aspect, Vec2::new(ctr.x, ctr.y - c.half.y * 0.80), Vec2::new(c.half.x * 0.28, self.unit * 0.022), C_BUMP);
        }
    }

    // roadmap: above each column's top cap, one tick per step; home stands
    // taller, the current step is lit. Ticks share the cap's width.
    fn meters(&self, geo: &mut VertexBuffers<GpuVertex, u32>, s: &Settings) {
        for c in &self.caps {
            let Cap::Col { col, row: 0 } = c.cap else { continue };
            let Some(i) = knob_at_col(col) else { continue };
            let Some((cur, lo, hi)) = s.meter(i) else { continue };
            // home stands taller: step 0 on a ratio's grid, its own label on a pick
            let home = match (KNOBS[i].scale, KNOBS[i].home) { (Scale::Pick(_), super::Val::Pick(h)) => h as i32, _ => 0 };
            let span = c.half.x * 2.0 * 0.92;
            let pitch = span / (hi - lo + 1) as f32;
            let base_y = c.center.y + c.half.y + self.unit * 0.14;
            for k in lo..=hi {
                let x = c.center.x - span * 0.5 + pitch * ((k - lo) as f32 + 0.5);
                let h = self.unit * if k == home { 0.26 } else { 0.14 };
                quad(geo, self.aspect, Vec2::new(x, base_y + h * 0.5), Vec2::new(pitch * 0.28, h * 0.5), if k == cur { C_TICK_ON } else { C_TICK });
            }
        }
    }
}

// roadmap: a setting column's picture on one of its keys: the top key shows
// the setting at its least (t = 0), the bottom at its most (t = 1), the home
// key where it is now, so it reads as the meter too. Zoom: a magnifier; pan:
// a camera on a tripod, swinging; variety: three elves; crowd: that many heads; skill: a pine
// decorated badly to precisely. A column with no setting stays blank.
fn column_glyph(geo: &mut VertexBuffers<GpuVertex, u32>, a: f32, ctr: Vec2, face: Vec2, col: u8, row: u8, s: &Settings) {
    let Some(i) = knob_at_col(col) else { return };
    let Some((cur, lo, hi)) = s.meter(i) else { return };
    let t = match row { 0 => 0.0, 2 => 1.0, _ => if hi > lo { (cur - lo) as f32 / (hi - lo) as f32 } else { 0.5 } };
    match KNOBS[i].name {
        "zoom" => glyphs::magnifier(geo, a, ctr, face, t),
        "pan" => glyphs::pan_camera(geo, a, ctr, face, t),
        "variety" => glyphs::variety(geo, a, ctr, face, t),
        "skill" => glyphs::tree(geo, a, ctr, face, t),
        "crowd" => {
            let Scale::Pick(labels) = KNOBS[i].scale else { return };
            let k = match row { 0 => 0, 2 => labels.len() - 1, _ => (cur - lo).max(0) as usize };
            glyphs::crowd(geo, a, ctr, face, labels[k.min(labels.len() - 1)].parse().unwrap_or(6));
        }
        _ => {}
    }
}

// roadmap: a regular's portrait. Their puppet (from their design: face, hair,
// hat, outfit) drawn standing, facing us, by the stage's own drawing code;
// then everything just drawn is measured and refitted into the key's face
// (scaled to fit, centred). Benched, they're frosted: their colours pulled
// most of the way to a cool grey, a little see-through.
pub(super) fn portrait(geo: &mut VertexBuffers<GpuVertex, u32>, a: f32, ctr: Vec2, face: Vec2, d: &crate::design::ElfDesign, on: bool) {
    let (start, _, _, _) = pose_elf(geo, a, d, ctr, Vec2::new(face.x * 1.6, face.y * 1.75));
    if on { return; }
    const FROST: [f32; 3] = [0.58, 0.62, 0.70];
    for v in geo.vertices[start..].iter_mut() {
        for ch in 0..3 { v.color[ch] = v.color[ch] + (FROST[ch] - v.color[ch]) * 0.72; }
        v.color[3] *= 0.8;
        if crate::draw::role::id(v.pattern) != 0 {
            let b = v.alt.to_le_bytes();
            let f = |ch: usize| ((b[ch] as f32 / 255.0 + (FROST[ch] - b[ch] as f32 / 255.0) * 0.72) * 255.0).round() as u8;
            v.alt = u32::from_le_bytes([f(0), f(1), f(2), b[3]]);
        }
    }
}

// roadmap: an elf standing, facing us, drawn by the stage's own puppet code
// anywhere, then everything just drawn measured and refitted (scaled to fit
// `size`, the whole box's width and height, centred on `ctr`). Returns where
// its vertices and indices start, and its box after the fit.
/// Draw regular `d` fitted into a `size` box at `ctr`.
pub(super) fn pose_elf(geo: &mut VertexBuffers<GpuVertex, u32>, a: f32, d: &crate::design::ElfDesign, ctr: Vec2, size: Vec2) -> (usize, usize, Vec2, Vec2) {
    let (start, tri, lo, hi, _) = pose_elf_marked(geo, a, d, ctr, size);
    (start, tri, lo, hi)
}

/// As pose_elf, and which index ranges are which piece of clothing (puppet::draw_marked).
pub(super) fn pose_elf_marked(geo: &mut VertexBuffers<GpuVertex, u32>, a: f32, d: &crate::design::ElfDesign, ctr: Vec2, size: Vec2) -> (usize, usize, Vec2, Vec2, Vec<(crate::fabric::Piece, usize, usize)>) {
    pose_elf_turned(geo, a, d, ctr, size, false)
}

/// As pose_elf_marked; `behind`: turned to show its back (the jersey).
pub(super) fn pose_elf_turned(geo: &mut VertexBuffers<GpuVertex, u32>, a: f32, d: &crate::design::ElfDesign, ctr: Vec2, size: Vec2, behind: bool) -> (usize, usize, Vec2, Vec2, Vec<(crate::fabric::Piece, usize, usize)>) {
    pose_elf_as(geo, a, d, ctr, size, behind, false)
}

/// As pose_elf_turned; `hatless`: its hat off (the barber's chair).
pub(super) fn pose_elf_as(geo: &mut VertexBuffers<GpuVertex, u32>, a: f32, d: &crate::design::ElfDesign, ctr: Vec2, size: Vec2, behind: bool, hatless: bool) -> (usize, usize, Vec2, Vec2, Vec<(crate::fabric::Piece, usize, usize)>) {
    pose_elf_yawed(geo, a, d, ctr, size, if behind { std::f32::consts::PI } else { 0.0 }, hatless)
}

/// As pose_elf_as, turned `yaw` from facing us (past a quarter turn, we see its back).
pub(super) fn pose_elf_yawed(geo: &mut VertexBuffers<GpuVertex, u32>, a: f32, d: &crate::design::ElfDesign, ctr: Vec2, size: Vec2, yaw: f32, hatless: bool) -> (usize, usize, Vec2, Vec2, Vec<(crate::fabric::Piece, usize, usize)>) {
    let (start, tri) = (geo.vertices.len(), geo.indices.len());
    let mut p = d.puppet(Vec2::new(0.0, 4.0));
    if yaw != 0.0 { p.yaw = yaw; }
    if yaw.cos() < 0.0 { p.side = crate::pantin::Side::Back; }
    if hatless { p.worn.take(crate::wear::Place::Head); }
    let marks = p.draw_marked(geo, &crate::camera::Camera::new(1.0, 0.0), a);
    crate::draw::set_face(geo, start, crate::draw::face::NONE, false); // the menus never shine: the look is the scene's
    let new = &mut geo.vertices[start..];
    if new.is_empty() { return (start, tri, ctr, ctr, marks); }
    let (mut lo, mut hi) = (Vec2::new(f32::MAX, f32::MAX), Vec2::new(f32::MIN, f32::MIN));
    for v in new.iter() { let (x, y) = (v.pos[0] * a, v.pos[1]); lo = Vec2::new(lo.x.min(x), lo.y.min(y)); hi = Vec2::new(hi.x.max(x), hi.y.max(y)); }
    let span = hi.sub(lo);
    let k = (size.x / span.x.max(1e-4)).min(size.y / span.y.max(1e-4));
    let mid = lo.add(hi).scale(0.5);
    for v in new.iter_mut() {
        let (x, y) = (ctr.x + (v.pos[0] * a - mid.x) * k, ctr.y + (v.pos[1] - mid.y) * k);
        v.pos = [x / a, y];
    }
    let half = span.scale(0.5 * k);
    (start, tri, ctr.sub(half), ctr.add(half), marks)
}

// roadmap: an empty slot: a dotted outline of a figure (a round head, a
// shoulders-down body) in the cap's quiet tick colour: someone could go here.
fn empty_slot(geo: &mut VertexBuffers<GpuVertex, u32>, a: f32, ctr: Vec2, face: Vec2) {
    let u = face.x.min(face.y);
    let dot = |geo: &mut VertexBuffers<GpuVertex, u32>, p: Vec2| quad(geo, a, p, Vec2::new(0.035 * u, 0.035 * u), [C_TICK[0], C_TICK[1], C_TICK[2], 0.75]);
    let head = Vec2::new(ctr.x, ctr.y + 0.32 * u);
    for k in 0..10 { let t = k as f32 / 10.0 * std::f32::consts::TAU; dot(geo, head.add(Vec2::new(0.24 * u * t.cos(), 0.24 * u * t.sin()))); }
    let body = [(-0.30, -0.02), (-0.40, -0.30), (-0.44, -0.62), (-0.15, -0.66), (0.15, -0.66), (0.44, -0.62), (0.40, -0.30), (0.30, -0.02)];
    for (x, y) in body { dot(geo, ctr.add(Vec2::new(x * u, y * u))); }
}

fn push(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, p: Vec2, color: [f32; 4]) -> u32 {
    geo.vertices.push(GpuVertex::flat([p.x / aspect, p.y], color));
    (geo.vertices.len() - 1) as u32
}

/// A filled triangle (sim units).
pub(super) fn tri(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, p: [Vec2; 3], color: [f32; 4]) {
    let i = push(geo, aspect, p[0], color);
    push(geo, aspect, p[1], color);
    push(geo, aspect, p[2], color);
    geo.indices.extend([i, i + 1, i + 2]);
}

pub(super) fn quad(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, c: Vec2, h: Vec2, color: [f32; 4]) {
    let i = push(geo, aspect, Vec2::new(c.x - h.x, c.y - h.y), color);
    push(geo, aspect, Vec2::new(c.x + h.x, c.y - h.y), color);
    push(geo, aspect, Vec2::new(c.x + h.x, c.y + h.y), color);
    push(geo, aspect, Vec2::new(c.x - h.x, c.y + h.y), color);
    geo.indices.extend_from_slice(&[i, i + 1, i + 2, i, i + 2, i + 3]);
}

// roadmap: a fan from the centre around four quarter-circle corners of radius
// r, inset from the half-extents, CORNER_STEPS segments each.
const CORNER_STEPS: usize = 5;
pub(super) fn rounded(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, c: Vec2, h: Vec2, r: f32, color: [f32; 4]) {
    let r = r.min(h.x).min(h.y).max(0.0);
    let ctr = push(geo, aspect, c, color);
    let corners = [(h.x - r, h.y - r, 0.0f32), (-(h.x - r), h.y - r, 0.5), (-(h.x - r), -(h.y - r), 1.0), (h.x - r, -(h.y - r), 1.5)];
    let first = ctr + 1;
    let mut n = 0u32;
    for (ox, oy, q) in corners {
        for k in 0..=CORNER_STEPS {
            let ang = (q + 0.5 * k as f32 / CORNER_STEPS as f32) * std::f32::consts::PI;
            push(geo, aspect, Vec2::new(c.x + ox + r * ang.cos(), c.y + oy + r * ang.sin()), color);
            n += 1;
        }
    }
    for k in 0..n { geo.indices.extend_from_slice(&[ctr, first + k, first + (k + 1) % n]); }
}

// roadmap: a hairline along the inside foot of a cap, its faint track the whole
// width, its line `load` of the way along (full at 1, where the net would step
// in). Paper below LOAD_WARM, warming to gold toward full; past full it stays
// full and slowly breathes, never red (red and green are the colour-blind pair).
fn load_line(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, ctr: Vec2, face: Vec2, load: f32, now: f32) {
    const LOAD_WARM: f32 = 0.7;
    let (y, x0, len, w) = (ctr.y - 0.78 * face.y, ctr.x - 0.92 * face.x, 1.84 * face.x, 0.06 * face.y);
    let load = if load.is_finite() { load.max(0.0) } else { 0.0 };
    let paper = [0.80, 0.84, 0.90];
    quad(geo, aspect, Vec2::new(x0 + 0.5 * len, y), Vec2::new(0.5 * len, 0.5 * w), [paper[0], paper[1], paper[2], 0.12]);
    let warm = ((load - LOAD_WARM) / (1.0 - LOAD_WARM)).clamp(0.0, 1.0);
    let col = [0, 1, 2].map(|k| paper[k] + (C_TICK_ON[k] - paper[k]) * warm);
    let alpha = if load > 1.0 { 0.55 + 0.45 * (now * 3.0).sin().abs() } else { 0.85 };
    let fill = len * load.min(1.0);
    if fill > 1e-4 { quad(geo, aspect, Vec2::new(x0 + 0.5 * fill, y), Vec2::new(0.5 * fill, 0.5 * w), [col[0], col[1], col[2], alpha]); }
}

#[cfg(test)]
mod tests {
    #[test]
    fn pips_note_comes_up_goes_away_and_only_on_itself_asks_for_the_credits() {
        let mut kb = Keybox::new(16.0 / 9.0);
        let mut s = Settings::home();
        let was = s.clone();
        assert!(kb.caps.iter().any(|c| c.cap == Cap::Pip), "Pip has a key");
        kb.press(Cap::Pip, &mut s, 1.0);
        assert!(kb.note.is_some());
        // a press elsewhere only puts the note away: the setting under it doesn't move
        kb.press(Cap::Equal, &mut s, 2.0);
        assert!(kb.note.is_none() && !kb.take_credits() && s == was, "put away, nothing else");
        // on the note itself (a click there is Pip's key), once it's up: the credits
        kb.press(Cap::Pip, &mut s, 3.0);
        let (c, _) = kb.note_box();
        assert_eq!(kb.hit(c, 3.1), Some(Cap::Pip), "the note is Pip's key while it's out");
        kb.press(Cap::Pip, &mut s, 3.0 + 0.1); // too soon: still looming up, just put away
        assert!(!kb.take_credits());
        kb.press(Cap::Pip, &mut s, 4.0);
        kb.press(Cap::Pip, &mut s, 5.0);
        assert!(kb.take_credits() && !kb.take_credits(), "asked for once");
        assert!(kb.note.is_none());
        assert!(super::super::super::CREDITS_FOR_TEST.contains("Yale Bright Star Catalogue") && super::super::super::CREDITS_FOR_TEST.contains("Copyright (c) 2016 Bretton Wade"));
    }

    use super::*;
    use super::super::K;

    #[test]
    fn every_cap_is_on_screen_and_none_overlap() {
        for aspect in [16.0 / 9.0, 4.0 / 3.0, 21.0 / 9.0, 0.75] {
            let kb = Keybox::new(aspect);
            for c in &kb.caps {
                assert!(c.center.x.abs() + c.half.x <= aspect && c.center.y.abs() + c.half.y <= 1.0, "{:?} off screen at {aspect}", c.cap);
            }
            for (i, a) in kb.caps.iter().enumerate() {
                for b in &kb.caps[i + 1..] {
                    let apart = (a.center.x - b.center.x).abs() >= a.half.x + b.half.x || (a.center.y - b.center.y).abs() >= a.half.y + b.half.y;
                    assert!(apart, "{:?} overlaps {:?}", a.cap, b.cap);
                }
            }
        }
    }

    // roadmap: the whole round from the picker: a penguin clicked opens the
    // tuner; Space does nothing
    // there; a press on the dial's gingham well is wet paint; Backspace
    // throws it away; again, then Enter asks the app to write the penguin's
    // file, and once written it's dry; Esc goes back to the picker, and Space
    // brings the keyboard back.
    #[test]
    fn the_picker_opens_the_tuner_and_its_paint_dries_only_when_written() {
        use crate::livery::{PenguinPart, Species};
        use crate::scene::Who;
        let mut kb = Keybox::new(16.0 / 9.0);
        let mut s = Settings::home();
        kb.press(Cap::Space, &mut s, 1.0);
        assert!(kb.picking);
        kb.took(Who::Kind { species: Species::Penguin, id: 2 }, None, 1.2);
        assert!(kb.tuner.is_some() && !kb.picking, "a penguin: the tuner");
        kb.press(Cap::Space, &mut s, 1.3);
        assert!(kb.tuner.is_some() && !kb.picking, "Space does nothing while tuning");
        let weave = |kb: &mut Keybox, w: crate::fabric::Weave| {
            // the tux's chip is first (in hand already); the weave dial's well for `w`, where the tuner lays it
            let t = kb.tuner.as_ref().unwrap();
            let l = t.lay_for_test();
            let gw = crate::fabric::WEAVES.iter().position(|x| *x == w).unwrap();
            let p = l.dial.mark(gw);
            assert!(kb.grab(p, 1.4, &[]), "the dial is taken");
            kb.let_go(p, 1.45, &[]);
        };
        let gingham = |kb: &mut Keybox| weave(kb, crate::fabric::Weave::Gingham);
        gingham(&mut kb);
        assert!(kb.wet() && kb.livery_dirty(Species::Penguin), "wet paint");
        assert!(kb.shop_shown().get(PenguinPart::Tux).is_some());
        kb.press(Cap::Backspace, &mut s, 1.5);
        assert!(!kb.wet(), "restored: dry again");
        gingham(&mut kb);
        kb.press(Cap::Enter, &mut s, 1.6);
        assert_eq!(kb.take_livery_save(), Some(Species::Penguin), "the app is asked to write it");
        assert!(kb.wet(), "still wet until it's written");
        kb.livery_written(Species::Penguin);
        assert!(!kb.wet() && kb.livery_saved.get(PenguinPart::Tux).is_some(), "written: saved, dry");
        // the species dial turned away and back: the penguins' new paint waits, wet, while the reindeer is in hand
        weave(&mut kb, crate::fabric::Weave::Stripes);
        let right = kb.tuner.as_ref().unwrap().dial_edge_for_test(1);
        assert!(kb.grab(right, 1.605, &[]));
        kb.let_go(right, 1.606, &[]);
        assert_eq!(kb.tuner.as_ref().unwrap().species, Species::Reindeer, "the dial: the penguin's right-hand neighbour");
        assert!(kb.livery_dirty(Species::Penguin), "the penguins' paint still wet");
        let left = kb.tuner.as_ref().unwrap().dial_edge_for_test(-1);
        kb.grab(left, 1.607, &[]);
        kb.let_go(left, 1.608, &[]);
        assert_eq!(kb.tuner.as_ref().unwrap().species, Species::Penguin);
        kb.press(Cap::Enter, &mut s, 1.609);
        assert_eq!(kb.take_livery_save(), Some(Species::Penguin));
        kb.livery_written(Species::Penguin);
        // the bin: a tap gives nothing back; the original dragged out onto a glass puts every penguin back, as unsaved
        // paint until written (and written, no file at all)
        let (bin, glass) = kb.tuner.as_ref().unwrap().bin_and_glass_for_test();
        assert!(kb.grab(bin, 1.61, &[]));
        kb.let_go(bin, 1.611, &[]);
        assert!(!kb.wet(), "a tap on the bin: nothing");
        assert!(kb.grab(bin, 1.62, &[]));
        kb.drag(glass, 1.625, &[]);
        kb.let_go(glass, 1.63, &[]);
        assert!(kb.shop_shown().livery(Species::Penguin).is_stock(), "shown at stock");
        assert!(kb.wet(), "wet until the floppy");
        kb.press(Cap::Enter, &mut s, 1.64);
        assert_eq!(kb.take_livery_save(), Some(Species::Penguin));
        kb.livery_written(Species::Penguin);
        assert!(!kb.wet() && kb.livery_saved.livery(Species::Penguin).is_stock(), "written: stock is what's saved");
        kb.press(Cap::Esc, &mut s, 1.7);
        assert!(kb.tuner.is_none() && kb.picking, "Esc: back to the picker");
        kb.press(Cap::Space, &mut s, 1.8);
        assert!(!kb.picking, "Space: the keyboard");
    }

    #[test]
    fn a_click_lands_on_the_cap_it_hits() {
        let mut kb = Keybox::new(16.0 / 9.0);
        for c in &kb.caps { assert_eq!(kb.hit(c.center, 0.0), Some(c.cap)); }
        assert_eq!(kb.hit(Vec2::new(0.0, -0.999), 0.0), None);
        kb.picking = true;
        for c in &kb.caps { assert_eq!(kb.hit(c.center, 0.0), if c.cap == Cap::Space { Some(Cap::Space) } else { None }); }
    }

    #[test]
    fn ten_number_keys_fit_left_of_backspace() {
        let kb = Keybox::new(16.0 / 9.0);
        let zero = kb.caps.iter().find(|c| c.cap == Cap::Seed(9)).unwrap();
        let back = kb.caps.iter().find(|c| c.cap == Cap::Backspace).unwrap();
        assert!(zero.center.x + zero.half.x < back.center.x - back.half.x);
    }

    #[test]
    fn the_number_row_sits_above_the_meters() {
        let kb = Keybox::new(16.0 / 9.0);
        let q = kb.caps.iter().find(|c| c.cap == Cap::Col { col: 0, row: 0 }).unwrap();
        let tallest_tick = q.center.y + q.half.y + kb.unit * (0.14 + 0.26);
        for c in kb.caps.iter().filter(|c| matches!(c.cap, Cap::Seed(_) | Cap::Backspace)) {
            assert!(c.center.y - c.half.y > tallest_tick, "{:?} would sit on the meters", c.cap);
        }
    }

    #[test]
    fn presses_do_what_the_keys_promise_and_blank_keys_only_shrug() {
        let mut kb = Keybox::new(16.0 / 9.0);
        let mut s = Settings::home();
        kb.press(Cap::F(1), &mut s, 0.1);
        assert_eq!(s.frame_cap(), 20);
        assert!(!s.frame_guard(), "the user chose: the net stands down");
        kb.press(Cap::Semicolon, &mut s, 0.2);
        assert!(s.plaque());
        let before = s.clone();
        for cap in [Cap::Col { col: 5, row: 0 }, Cap::Col { col: 8, row: 2 }] {
            assert_eq!(kb.press(cap, &mut s, 0.3), Action::Stay);
            assert_eq!(kb.flashes.last().map(|f| f.2), Some(Nudge::AtLimit), "{cap:?} is blank");
        }
        assert_eq!(s, before);
        // P: the look, shine (the first run's, session 3) or paper, and back
        assert_eq!(s.look(), crate::draw::look::SHINE);
        kb.press(Cap::P, &mut s, 0.31);
        assert_eq!(s.look(), crate::draw::look::PAPER, "P: paper");
        kb.press(Cap::P, &mut s, 0.32);
        assert_eq!(s.look(), crate::draw::look::SHINE, "P again: shine");
        // ]: looking up, off and on again
        assert!(s.look_up());
        kb.press(Cap::Bracket(1), &mut s, 0.34);
        assert!(!s.look_up(), "] : ahead");
        kb.press(Cap::Bracket(1), &mut s, 0.345);
        assert!(s.look_up(), "] again: the sky");
        // [: the thermometer steps polar (the first run's, session 3), normal, warm, polar
        use crate::scene::temp;
        assert_eq!(s.temperature(), temp::POLAR);
        for want in [temp::NORMAL, temp::WARM, temp::POLAR] {
            kb.press(Cap::Bracket(0), &mut s, 0.33);
            assert_eq!(s.temperature(), want);
            assert_eq!(kb.flashes.last().map(|f| f.2), Some(Nudge::Moved));
        }

        assert_eq!(kb.press(Cap::Seed(9), &mut s, 0.35), Action::Cast(9), "the 0 key is the tenth slot");
        assert_eq!(kb.press(Cap::Tab, &mut s, 0.351), Action::Stay, "Tab arms");
        assert!(kb.armed);
        assert_eq!(kb.press(Cap::Enter, &mut s, 0.352), Action::Stay, "armed: Enter only shrugs");
        assert_eq!(kb.press(Cap::Seed(2), &mut s, 0.353), Action::Edit(2), "then 3 opens the third regular");
        assert!(!kb.armed, "and the arming is spent");
        assert_eq!(kb.designer.as_ref().and_then(|d| d.slot()), Some(2), "the designer falls out of Tab onto that elf");
        let fall = super::super::designer::FALL_TIME + 0.01;
        assert_eq!(kb.press(Cap::Enter, &mut s, 0.353 + fall), Action::Stay, "the designer takes the keys: Enter doesn't close PULP");
        kb.press(Cap::Tab, &mut s, 0.353 + fall); // Tab flies it home
        kb.press(Cap::Col { col: 5, row: 0 }, &mut s, 0.353 + 2.0 * fall); // a blank key: just a tick for the drop
        assert!(kb.designer.is_none(), "dropped once it has flown home");
        // wet paint: Esc asks twice; Enter keeps it
        kb.drafts[4] = Some(crate::design::ElfDesign::roll(9, 1.0));
        assert_eq!(kb.press(Cap::Esc, &mut s, 1.0), Action::Stay, "the first Esc only shrugs at wet paint");
        assert_eq!(kb.press(Cap::Esc, &mut s, 1.5), Action::Close { save: false }, "a second soon after throws it away");
        kb.esc_warned = None;
        assert_eq!(kb.press(Cap::Esc, &mut s, 10.0), Action::Stay);
        assert_eq!(kb.press(Cap::Esc, &mut s, 10.0 + WET_GRACE + 1.0), Action::Stay, "too late: that's a first Esc again");
        let kept = kb.take_all_drafts();
        assert_eq!(kept.len(), 1, "Enter's close takes the wet elves to be written");
        assert_eq!(kept[0].0, 4);
        assert!(!kb.wet());
        kb.esc_warned = None;
        kb.press(Cap::Tab, &mut s, 0.354);
        assert_eq!(kb.press(Cap::Tab, &mut s, 0.355), Action::Stay, "Tab again backs out");
        assert!(!kb.armed);
        kb.press(Cap::Tab, &mut s, 0.356);
        assert_eq!(kb.press(Cap::Esc, &mut s, 0.357), Action::Stay, "so does Esc, without closing PULP");
        assert!(!kb.armed);
        let mut c = s.clone();
        assert_eq!(c.crowd(), 7);
        kb.press(Cap::Col { col: 3, row: 2 }, &mut c, 0.36);
        assert_eq!(c.crowd(), 8, "V: one step more");
        for _ in 0..9 { kb.press(Cap::Col { col: 3, row: 2 }, &mut c, 0.37); }
        assert_eq!(c.crowd(), 12, "and no more than twelve");
        kb.press(Cap::Col { col: 3, row: 1 }, &mut c, 0.38);
        assert_eq!(c.crowd(), 7, "F: home");
        assert_eq!(s, before, "the cast lives in its own files, not the settings");
        assert_eq!(kb.press(Cap::Backspace, &mut s, 0.4), Action::Restart);
        assert_eq!(s, before, "a fresh scene leaves the settings alone");
        assert_eq!(kb.press(Cap::Enter, &mut s, 0.5), Action::Stay, "Enter: the pencil writes first");
        assert_eq!(kb.ripe(0.5 + SAVE_SHOW * 0.5), None);
        assert_eq!(kb.press(Cap::Esc, &mut s, 0.6), Action::Stay, "nothing else while it writes");
        assert_eq!(kb.ripe(0.5 + SAVE_SHOW), Some(Action::Close { save: true }), "then the save and the close");
        kb.press(Cap::Space, &mut s, 0.55);
        assert!(kb.picking, "one press: the picker");
        kb.release(Cap::Space);
        assert!(kb.picking, "letting go changes nothing: no more holding the bar down");
        assert_eq!(kb.press(Cap::Col { col: 0, row: 2 }, &mut s, 0.56), Action::Stay);
        assert_eq!(s.ratio(super::super::K::Zoom), before.ratio(super::super::K::Zoom), "a key while picking moves no setting it can't show");
        kb.press(Cap::Space, &mut s, 0.57);
        assert!(!kb.picking, "Space again: the keyboard back");
        kb.press(Cap::Space, &mut s, 0.58);
        assert_eq!(kb.press(Cap::Esc, &mut s, 0.59), Action::Stay, "Esc leaves the picker, not PULP");
        assert!(!kb.picking);
        assert_eq!(kb.press(Cap::Esc, &mut s, 0.6), Action::Close { save: false });
        let mut z = Settings::home();
        assert_eq!(kb.press(Cap::Col { col: 0, row: 2 }, &mut z, 0.7), Action::Stay);
        assert_eq!(z.ratio(K::Zoom), 1.5, "Z zooms in a step");
        kb.press(Cap::Col { col: 0, row: 1 }, &mut z, 0.8);
        assert_eq!(z.ratio(K::Zoom), 1.0, "A snaps home");
        assert_eq!(s.pick(K::Plaque), 1);
    }

    #[test]
    fn a_regular_s_portrait_fits_inside_its_own_key() {
        // each filled slot's puppet is refitted into its cap's face; nothing spills onto its neighbours
        let a = 16.0 / 9.0;
        let kb = Keybox::new(a);
        let looks = [CastLook::On, CastLook::Benched, CastLook::Blank, CastLook::On, CastLook::Blank, CastLook::Blank, CastLook::Blank, CastLook::Blank, CastLook::Blank, CastLook::Benched];
        let cast: Vec<Option<crate::design::ElfDesign>> = looks.iter().enumerate().map(|(k, l)| (*l != CastLook::Blank).then(|| crate::design::ElfDesign::roll(31 + k as u64 * 7, 1.5))).collect();
        for slot in [0usize, 1, 3, 9] {
            let c = kb.caps.iter().find(|c| c.cap == Cap::Seed(slot as u8)).unwrap();
            let mut geo = VertexBuffers::new();
            portrait(&mut geo, a, c.center, c.half, cast[slot].as_ref().unwrap(), looks[slot] == CastLook::On);
            assert!(!geo.vertices.is_empty(), "slot {slot} drew someone");
            for v in &geo.vertices {
                let (x, y) = (v.pos[0] * a, v.pos[1]);
                assert!((x - c.center.x).abs() <= c.half.x + 1e-4 && (y - c.center.y).abs() <= c.half.y + 1e-4, "slot {slot}: a vertex outside its key");
                assert!(v.color.iter().chain(v.pos.iter()).all(|f| f.is_finite()));
            }
        }
    }

    #[test]
    fn the_space_bar_gauge_grows_with_the_load_and_stops_full() {
        let (ctr, face) = (Vec2::new(0.0, -0.6), Vec2::new(0.5, 0.06));
        let span = |load: f32| {
            let mut g: VertexBuffers<GpuVertex, u32> = VertexBuffers::new();
            load_line(&mut g, 16.0 / 9.0, ctr, face, load, 1.0);
            assert!(g.vertices.iter().all(|v| v.pos.iter().chain(v.color.iter()).all(|x| x.is_finite())));
            let xs: Vec<f32> = g.vertices.iter().skip(4).map(|v| v.pos[0] * 16.0 / 9.0).collect();
            if xs.is_empty() { return 0.0; }
            xs.iter().cloned().fold(f32::MIN, f32::max) - xs.iter().cloned().fold(f32::MAX, f32::min)
        };
        let full = 1.84 * face.x;
        assert!((span(0.5) - 0.5 * full).abs() < 1e-4);
        assert!((span(1.0) - full).abs() < 1e-4 && (span(3.0) - full).abs() < 1e-4, "full, and no further");
        assert_eq!(span(0.0), 0.0, "nothing but the track at rest");
        assert_eq!(span(f32::NAN), 0.0, "a bad reading: the track alone");
    }
}
