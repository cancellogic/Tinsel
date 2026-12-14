// tinsel — paper-puppet elves in a blue-hour winter, as a Windows screen saver.
//
// This file is the shell: the screen saver's modes (/s /p /c /w), a window on
// every monitor, the frame clock, the safety net, PULP's keyboard and the
// screens log. Everything drawn comes from a Scene (scene.rs); the shell never
// knows what is in one. GPU plumbing lives in gpu.rs, the drawing toolkit in
// draw.rs, the wind in weather.rs.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod arena;   // generational handles: things point at each other safely
mod barrel;  // burn barrels in the foreground: fabric, fire, smoke and a warm glow
mod camera;  // world units to screen: the zoom knob
mod cast;    // the ten designer elves on the number keys
mod bear;
mod deer;
mod giftbox;
mod guests;  // visitors from the wider north: a muskox ring, an arctic fox
mod design;  // one elf as a record: the cast file format
mod emblem;  // the jersey: one emblem on the front of an elf's coat, one on the back
mod draw;    // the vertex, ribbons, colour ramps, the lyon guard
mod fabric;  // weaves, tartans and trims
mod flake;   // cut-paper snowflakes: folded, snipped and opened out, each its own
mod face;    // painted, animated faces
mod feeling; // pleasure, arousal, dominance; temperament; appraisal
mod gait;    // how an elf walks, and routes (the runway)
mod genome;  // one number per gene, rolled from a seed
mod ground;  // the land: a height field drawn as paper flats
mod hair;    // cut-paper hairstyles, generated
mod green;   // the default scene: a crowd wandering, chatting, coming and going
mod gpu;     // one screen's surface, pipeline and multisampling
#[cfg(test)]
mod mirror;  // tests only: a software GPU, triangles to PNG
mod item;    // props, and the table of what becomes of them
mod pantin;  // the puppets: rigs, swing, yaw
mod loose;   // things lying about: fumbled baubles, dropped mittens, scarves the wind took
mod penguin; // interlopers: paper penguins that belly-ski in and collect what isn't theirs
mod pine;    // pop-up book pines: the grove, grown from the land's seed
mod power;   // on battery? (Tinsel's own frame cap comes down to 30)
mod pulp;    // the preferences and the wordless keyboard
mod puppet;  // one pantin on stage: kinematics, flop, drawing
mod runway;  // Red, the test elf, on the test runway
mod sky;     // the night: the zodiac on the horizon, the moon, the aurora, clouds, and the light they cast
mod livery;  // how the yards' animals and things are finished, part by part (the paint shop)
mod light;   // that light on the land: moon blue, the aurora's wash (and the barrels' warm white)
mod zodiac_stars; // the 192 stars (Yale Bright Star Catalogue)
mod northern_stars; // the brighter ones beyond the zodiac (the aurora yard looks up to them)
mod scene;   // what is drawn: the Scene seam and today's snowfall
mod snowball; // the odd snowball: piles on the stage, balls in flight, splats
mod sim;     // Rng and Vec2
mod strings; // the marionette strings: faint, aurora-shimmered; elves, animals and the aurora's own
mod swatch;  // the designer's swatch book: fabrics kept to put on any elf (a file beside the cast)
mod awake;   // a hand-launched screen idle keeps the display on for a while (a Mac, Linux)
mod mill;    // a cloth's passes woven into one: the table the shader reads
mod beat;    // the beat keeper: a steady slower rate when the cap can't be kept
mod pace;    // TINSEL_PACE: how evenly frames reach the screen (pace_log.txt)
mod tattle;  // /s: the screens log, %APPDATA%\tinsel\screens_log.txt
mod crashlog; // what went wrong, written down: crash_log.txt beside the settings
mod tour;     // Pip2's tour of the yards: ten minutes in each, then up through the turning sky
mod wear;    // scarves and mittens: owned, worn, dropped, stolen
mod weather; // the wind and its gusts

use draw::{GpuVertex, VertexBuffers}; // (also how the modules reach crate::GpuVertex)
use gpu::{Gpu, Refusal};
use pulp::keybox::{Action, Cap, Keybox, Live};
use scene::Scene;
use sim::Vec2;

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::monitor::MonitorHandle;
use winit::window::{Fullscreen, Window, WindowId};

/// What Windows, the taskbar and screen readers (Narrator) call every window we open.
const DOUBLE_TAP: f32 = 2.0; // seconds: ; twice within this shows the plaque's folder
const WINDOW_TITLE: &str = "Tinsel Idle Screen";
const INPUT_GRACE: f32 = 1.0;     // seconds to ignore input after a fullscreen launch
const PULP_SETTLE: f32 = 0.6;     // ...and after PULP closes over a screen idle (the closing tap, a twitch of the mouse)
/// A screen idle (/s off Windows): Space opens PULP over it rather than waking it (user, session 3)
const SPACE_OPENS_PULP: bool = !cfg!(windows);
const PREVIEW_FPS: u32 = 20;      // the preview box is tiny: a gentle rate is plenty
const MAIN_TALLY: usize = 0;      // the main window's account in the screens log (always opened first)
const SIM_STEP_MAX: f32 = 0.05;   // the scene never advances more than this in one update...
const SIM_CATCHUP_MAX: f32 = 0.25; // ...and a longer frame (a stall, a wake) pauses it instead of jumping it
const SLOW_FRAME: f32 = 0.5;      // seconds: a present slower than this goes in the screens log

// roadmap: the frame's real duration, capped at SIM_CATCHUP_MAX, is spent in
// updates of at most SIM_STEP_MAX each, advancing the scene's own clock. A
// scene at 12 fps moves exactly as fast as at 60, only sampled more coarsely.
// Returns the clock the frame should be drawn at.
fn step_scene(scene: &mut dyn Scene, now: &mut f32, real_dt: f32) -> f32 {
    let mut left = real_dt.clamp(0.0, SIM_CATCHUP_MAX);
    while left > 1e-6 {
        let dt = left.min(SIM_STEP_MAX);
        *now += dt;
        scene.update(*now, dt);
        left -= dt;
    }
    *now
}

/// Note one present in the screens log: the outcome, a slow present, a screen
/// falling asleep or waking.
fn tattle_present(t: &mut tattle::Tattle, s: usize, outcome: &Result<(), Refusal>, took: f32, was_resting: bool) {
    t.frame(s, &outcome.as_ref().map(|_| ()).map_err(|r| r.why()));
    if took > SLOW_FRAME {
        t.event(s, format!("slow present: {:.0} ms ({})", took * 1000.0, outcome.as_ref().map_or_else(|r| r.why(), |_| "presented".to_string())));
    }
    match outcome {
        Err(Refusal::Asleep { rest }) => t.event(s, format!("display asleep: resting {rest:.0} s")),
        Err(Refusal::Hidden { rest }) => if !was_resting { t.event(s, format!("window hidden: resting {rest:.2} s")) },
        Ok(()) if was_resting => t.event(s, "display awake".to_string()),
        _ => {}
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    Window,         // /w, for development: a resizable window; P opens PULP; stays open
    Haunt,          // /s: borderless fullscreen on every monitor, quits on real input
    Idyl,           // idyl: /s for a projector or a shop window: deaf to mouse and keys; Alt-F4, Ctrl-C or Ctrl-Q (Cmd-Q) ends it
    Config,         // /c: the same window with PULP open; closing PULP ends the program
    Preview(isize), // /p HWND: a child of Windows' preview box; no input
    Peek,           // /p elsewhere (a Mac): no dialog to draw into, so a small window that floats over the others
    Embed(u64),     // Linux, run by XScreenSaver (-root, or -window-id): drawing in the X window it hands us; it watches input, not us
}

/// One more monitor's worth of saver (/s only): its own window, GPU, scene and
/// clocks. Each extra scene grows from its own seed, so no two screens match.
struct Screen {
    window: Arc<Window>,
    gpu: Gpu,
    scene: Box<dyn Scene>,
    now: f32,
    last: Instant,
    tally: usize,
    face: f32, // which way this monitor looks into the shared sky (degrees round from the main screen's)
}

/// One line naming a monitor for the screens log.
fn describe_monitor(m: &MonitorHandle) -> String {
    let (sz, at) = (m.size(), m.position());
    let hz = m.refresh_rate_millihertz().map_or("? Hz".to_string(), |r| format!("{:.1} Hz", r as f32 / 1000.0));
    format!("{} {}x{} at ({}, {}), scale {:.2}, {}", m.name().unwrap_or_else(|| "(unnamed)".into()), sz.width, sz.height, at.x, at.y, m.scale_factor(), hz)
}

/// One line on a window's state for the screens log.
fn describe_window(w: &Window) -> String {
    let sz = w.inner_size();
    let on = w.current_monitor().map_or("no monitor".to_string(), |m| describe_monitor(&m));
    format!("window {}x{}, outer at {:?}, visible {:?}, minimized {:?}, focused {}, on {}",
            sz.width, sz.height, w.outer_position().ok(), w.is_visible(), w.is_minimized(), w.has_focus(), on)
}

// roadmap: windows are born invisible, so Windows never paints their empty
// insides white before fullscreen lands. Present one empty frame (the clear
// colour), then show the window, even if that present failed: an invisible
// saver would be worse than a blank one.
fn first_light(window: &Window, gpu: &mut Gpu) -> Result<(), String> {
    let r = gpu.render(&VertexBuffers::<GpuVertex, u32>::new()).map_err(|e| e.why());
    window.set_visible(true);
    r
}

// roadmap: Windows hands /p the preview box's window handle as a number. Check
// it names a live window, then read its client size so our child window fills
// it exactly. The program's one unsafe block lives here, and only on Windows.
#[cfg(windows)]
fn preview_box_size(hwnd: isize) -> Option<(u32, u32)> {
    #[repr(C)]
    struct Rect { left: i32, top: i32, right: i32, bottom: i32 }
    #[link(name = "user32")]
    extern "system" {
        fn IsWindow(hwnd: isize) -> i32;
        fn GetClientRect(hwnd: isize, rect: *mut Rect) -> i32;
    }
    // SAFETY: IsWindow accepts any value and only reports whether it names a live
    // window. GetClientRect is called only for one that does, and writes into a
    // correctly sized and aligned local Rect that it does not keep.
    unsafe {
        if IsWindow(hwnd) == 0 { return None; }
        let mut r = Rect { left: 0, top: 0, right: 0, bottom: 0 };
        if GetClientRect(hwnd, &mut r) == 0 { return None; }
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        if w <= 0 || h <= 0 { None } else { Some((w as u32, h as u32)) }
    }
}
// roadmap: XScreenSaver names the window we're to draw in (session 3). Ask the
// X server its size over winit's own pure-Rust X11 client: one round trip, no
// unsafe. None if there's no X server to ask or no such window.
#[cfg(target_os = "linux")]
fn x11_window_size(xid: u64) -> Option<(u32, u32)> {
    use x11rb::connection::Connection as _;
    use x11rb::protocol::xproto::ConnectionExt as _;
    let (conn, _) = x11rb::rust_connection::RustConnection::connect(None).ok()?;
    let g = conn.get_geometry(u32::try_from(xid).ok()?).ok()?.reply().ok()?;
    let _ = conn.flush();
    (g.width > 0 && g.height > 0).then_some((g.width as u32, g.height as u32))
}

#[cfg(not(windows))]
fn preview_box_size(_hwnd: isize) -> Option<(u32, u32)> {
    None // there is no Screen Saver dialog to draw into
}

struct App {
    mode: Mode,
    mods: winit::keyboard::ModifiersState, // idyl: Ctrl (or Cmd) held, for its Q
    window: Option<Arc<Window>>,
    gpu: Option<Gpu>,
    scene: Option<Box<dyn Scene>>, // built in resumed(), once the aspect is known
    seed: u64,
    start: Instant,
    last: Instant,
    now: f32,                   // the scene's own clock (see step_scene)
    anchor: Option<(f64, f64)>, // first cursor report arms this; a later move wakes
    settle_until: f32,          // /s: input ignored till then (seconds since start): after PULP closes over a screen idle
    hover: Option<scene::Who>,  // the Space picker: the actor under the pointer, as of the last frame drawn
    shown_shop: Option<u64>,    // the tuner's draft the scenes were last handed (its generation): None, the saved paint
    seeds: Option<pulp::seeds::Seeds>, // the saved preferences: what Esc returns to
    live: pulp::Settings,       // the preferences in force right now (PULP edits these)
    keybox: Option<Keybox>,     // Some while PULP is open
    cast: cast::Cast,           // the designer elves on the number keys
    shop: std::rc::Rc<livery::PaintShop>, // how every species' parts are finished: livery files beside the cast
    cursor: (f64, f64),         // last pointer position (physical pixels), for clicks
    held: Option<Cap>,          // a cap the mouse is holding down
    plaque: pulp::plaque::Plaque,
    plaque_path: Option<std::path::PathBuf>,
    sign_tapped: Option<Instant>, // ; last pressed (twice within DOUBLE_TAP: show the picture's folder)
    guard: (f32, u32),          // the safety net's running sum of frame work (s) and count
    guard_hold: f32,            // the net judges nothing before this many seconds into the run
    tour: Option<tour::Tour>,   // Pip2's tour (the yard key's last face): which yard it's in, and when it hops
    load: f32,                  // frame work against the net's budget, smoothed: the space bar's gauge
    on_battery: bool,           // the mains unplugged (asked every power::ASK_EVERY seconds)
    power_asked: Instant,
    focus: HashMap<WindowId, bool>, // /s: which of our windows has the keyboard
    focus_seen: bool,               // /s: a window has been told it has the keyboard (a Mac's Terminal hands it over late)
    extra: Vec<Screen>,         // /s: every monitor beyond the first
    extra_work: f32,            // the extra screens' CPU work since the main screen's last frame
    tattle: Option<tattle::Tattle>, // /s: the screens log
    pace: Option<pace::Pace>,       // TINSEL_PACE: the main screen's frame pacing
    beat: beat::Beat,               // the rate in force: the cap, or a steady rung below it (session only)
}

impl App {
    fn new(mode: Mode) -> Self {
        Self {
            mode,
            mods: Default::default(),
            window: None,
            gpu: None,
            scene: None,
            seed: seed_from_clock(),
            start: Instant::now(),
            last: Instant::now(),
            now: 0.0,
            anchor: None,
            settle_until: 0.0,
            hover: None,
            shown_shop: None,
            seeds: None,
            live: pulp::Settings::home(),
            keybox: None,
            cast: cast::Cast::empty(),
            shop: std::rc::Rc::new(livery::PaintShop::stock()),
            cursor: (0.0, 0.0),
            held: None,
            plaque: pulp::plaque::Plaque::new(seed_from_clock()),
            plaque_path: pulp::plaque::default_path(),
            sign_tapped: None,
            guard: (0.0, 0),
            guard_hold: 0.0,
            tour: None,
            load: 0.0,
            on_battery: power::on_battery(),
            power_asked: Instant::now(),
            focus: HashMap::new(),
            focus_seen: false,
            extra: Vec::new(),
            extra_work: 0.0,
            tattle: None,
            pace: None,
            beat: beat::Beat::default(),
        }
    }

    /// The main screen's scene, fresh: this run's seed, the yard the settings name (the elves', mostly).
    fn main_scene(&self, aspect: f32) -> Box<dyn Scene> {
        let mut scene = scene::new_scene(aspect, self.seed);
        scene.set_yard(self.main_yard());
        scene
    }

    /// The main screen's yard: the tour's, while it's on; the settings' otherwise.
    fn main_yard(&self) -> scene::Yard { self.tour.as_ref().map_or(self.live.yard(), |t| t.yard) }

    /// The tour set out afresh (or put away) by the live settings: from the yard they name (the sky, with the Great Bear).
    fn retour(&mut self) {
        let seed = self.seed ^ 0x70_0B;
        self.tour = self.live.tour().then(|| tour::Tour::new(self.live.yard(), seed, self.live.tour_minutes()));
    }

    // roadmap: the tour's hop, at the top of a passage (every screen looking
    // straight up into the turning sky): the main screen made afresh in the
    // tour's new yard, carrying on the same sky (it steps it now); the others
    // rolled again from there, each its own yard, looking into that sky; all of
    // them told how far through the passage they are, so they come down
    // together.
    fn hop(&mut self) {
        let sky = self.scene.as_ref().and_then(|s| s.sky());
        if let Some(t) = self.tour.as_mut() { self.seed = t.fresh_seed(); } // somewhere new: new land, new folk
        self.reyard();
        if let (Some(sky), Some(scene)) = (sky, self.scene.as_mut()) { scene.adopt_sky(sky); }
        self.share_sky();
        self.travel_all();
    }

    /// Every scene told how far through the tour's passage it is (None: between them, or no tour).
    fn travel_all(&mut self) {
        let p = self.tour.as_ref().and_then(|t| t.travel());
        if let Some(s) = self.scene.as_mut() { s.set_travel(p); }
        for sc in &mut self.extra { sc.scene.set_travel(p); }
    }

    // roadmap: the Great Bear switched: the main screen made afresh in its new
    // yard (same seed), the others' yards rolled again (every yard: the Great
    // Bear's gentleness is in the scenes, its elves friends of wildlife) and each scene made afresh in its own; then every screen looks into
    // the main screen's new sky and has the live preferences.
    fn reyard(&mut self) {
        self.scene = Some(self.main_scene(self.aspect()));
        self.now = 0.0;
        let mut roll = self.seed ^ 0xA11_7A2D;
        let yards = scene::Yard::for_screens(self.main_yard(), self.screens(), || { roll = roll.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (roll >> 40) as f32 / (1u64 << 24) as f32 });
        for (i, sc) in self.extra.iter_mut().enumerate() {
            let seed = self.seed.wrapping_add(0x9E37_79B9_7F4A_7C15u64.wrapping_mul(i as u64 + 1));
            let mut scene = scene::new_scene(sc.gpu.aspect(), seed);
            scene.set_yard(yards.get(i + 1).copied().unwrap_or(scene::Yard::Penguins));
            sc.scene = scene;
            sc.now = 0.0;
        }
        self.share_sky();
        self.push_prefs();
    }

    /// The other monitors look into the main screen's sky (again, after it was made afresh).
    fn share_sky(&mut self) {
        let Some(sky) = self.scene.as_ref().and_then(|s| s.sky()) else { return };
        for sc in &mut self.extra { sc.scene.share_sky(sky.clone(), sc.face); }
    }

    fn aspect(&self) -> f32 {
        self.gpu.as_ref().map_or(16.0 / 9.0, |g| g.aspect())
    }

    fn screens(&self) -> usize {
        1 + self.extra.len()
    }

    /// Hand every scene the live preferences, each screen's share applied.
    fn push_prefs(&mut self) {
        let p = self.live.prefs(self.screens());
        if let Some(s) = self.scene.as_mut() { s.set_prefs(&p); }
        for sc in &mut self.extra { sc.scene.set_prefs(&p); }
        let on = self.cast.on_stage();
        if let Some(s) = self.scene.as_mut() { s.set_cast(&on); }
        for sc in &mut self.extra { sc.scene.set_cast(&on); }
        // (the paint the world wears: the tuner's wet paint while it's open, else the saved. Once this handed
        // out the saved paint alone, and a click mid-tune put the old coat back on the world: session 4)
        self.push_shop(self.worn_shop());
    }

    /// What the world wears: the tuner's draft while there is one, else the saved paint.
    fn worn_shop(&self) -> std::rc::Rc<livery::PaintShop> {
        match self.keybox.as_ref().and_then(|k| k.livery_draft.as_ref()) {
            Some(d) => std::rc::Rc::new(d.clone()),
            None => self.shop.clone(),
        }
    }

    fn variety(&self) -> f32 { self.live.prefs(1).variety }

    /// One frame of the main window: focus and device checks, the scene, the
    /// sign, PULP on top; then the safety net judges the whole frame, every
    /// screen's work included.
    fn draw_main(&mut self, el: &ActiveEventLoop, armed: bool) {
        let haunt = matches!(self.mode, Mode::Haunt | Mode::Idyl);
        if let Some(t) = &mut self.tattle { t.redraw(MAIN_TALLY); }
        // the keyboard left all our screens (Alt-Tab, Win+L, Cmd-Tab, a popup). Only once it
        // has been with us: launched from a Mac's Terminal, focus comes over after the
        // fullscreen slide-in, which can outlast the grace (session 3)
        if haunt && armed && (self.focus_seen || !cfg!(target_os = "macos")) && !self.focus.values().any(|f| *f) {
            el.exit();
            return;
        }
        // Enter's pencil has finished writing on the floppy: now save and close
        let ui_now = self.start.elapsed().as_secs_f32();
        if let Some(Action::Close { save }) = self.keybox.as_mut().and_then(|k| k.ripe(ui_now)) { self.close_pulp(el, save); }
        // the tuner's floppy (or Enter on it): write that species' file; it's the saved paint from now on
        if let Some(s) = self.keybox.as_mut().and_then(|k| k.take_livery_save()) { self.write_livery(&[s]); }
        // while the tuner has paint on, the scenes wear it (the pink tux out on the snow, not only in the glass)
        let draft_gen = self.keybox.as_ref().and_then(|k| k.livery_draft.as_ref()).map(|d| d.gen);
        if draft_gen != self.shown_shop {
            self.shown_shop = draft_gen;
            self.push_shop(self.worn_shop());
        }
        if self.gpu.as_ref().is_some_and(|g| g.is_lost()) {
            el.exit(); // the device is gone (driver reset, GPU removed): leave quietly
            return;
        }
        let real_dt = self.last.elapsed().as_secs_f32();
        self.last = Instant::now();
        mill::tick(); // a new frame: the mill may hand on rows no cloth has asked for since
        // the Space picker holds the scene still (and the tour with it), so a waddling penguin can be clicked
        let picking = self.keybox.as_ref().is_some_and(|k| k.picking);
        let real_dt = if picking { 0.0 } else { real_dt };
        if self.gpu.as_ref().is_some_and(|g| g.resting()) {
            self.beat.pause();
            return; // its display is asleep: nothing to draw, and nothing to wait on
        }
        let mut work = None;
        // the tour: time passes; at the top of a passage, the hop
        if let Some(t) = self.tour.as_mut() {
            if let tour::Hop::Swap(_) = t.step(real_dt.clamp(0.0, SIM_CATCHUP_MAX)) { self.hop(); }
        }
        self.travel_all();
        if let (Some(g), Some(scene)) = (&mut self.gpu, &mut self.scene) {
            let work_start = Instant::now();
            let now = step_scene(scene.as_mut(), &mut self.now, real_dt);
            let aspect = g.aspect();
            let mut geo = draw::take_geo();
            let wall = self.start.elapsed().as_secs_f32();
            // the sign: planted in the world like a tree, by the scene, which draws it in depth with all else
            self.plaque.tick(self.plaque_path.as_deref(), self.live.plaque(), wall);
            scene.set_sign(self.plaque.sign(self.live.plaque(), wall, self.live.plaque_size()));
            if picking {
                // roadmap: the frame says whose triangles are whose as it's drawn; the pointer is asked of this very
                // frame (the topmost actor under it), and that actor is washed in the lit yellow. A choice just made
                // flashes pale on whatever of that species (or that elf) is on screen.
                let marks = scene.draw_marked(now, aspect, &mut geo);
                let p = self.cursor.0.is_finite().then(|| {
                    let (w, h) = (g.config.width.max(1) as f64, g.config.height.max(1) as f64);
                    Vec2::new(((self.cursor.0 / w) * 2.0 - 1.0) as f32 * aspect, (1.0 - (self.cursor.1 / h) * 2.0) as f32)
                });
                let hit = p.and_then(|p| scene::pick(&geo, &marks, p, aspect)).cloned();
                self.hover = hit.as_ref().map(|m| m.who);
                if let Some(m) = &hit { pulp::picker::wash(&mut geo, m, pulp::picker::hover_col(wall)); }
                if let Some((who, t)) = self.keybox.as_ref().and_then(|k| k.chosen) {
                    if let Some(col) = pulp::picker::took_col(wall - t) {
                        let same = |m: &&scene::Mark| match (m.who, who) {
                            (scene::Who::Kind { species: a, .. }, scene::Who::Kind { species: b, .. }) => a == b,
                            (x, y) => x == y,
                        };
                        for m in marks.iter().filter(same) { pulp::picker::wash(&mut geo, m, col); }
                    }
                }
            } else {
                self.hover = None;
                scene.draw(now, aspect, &mut geo);
            }
            if let Some(kb) = &self.keybox {
                // unsaved: a setting moved since the naughty list was written, or an elf has wet paint
                let unsaved = self.seeds.as_ref().is_some_and(|sd| sd.settings != self.live) || kb.wet();
                kb.draw(&mut geo, &self.live, wall, Live { load: self.load, cast: self.cast.looks(), unsaved }, &self.cast.slots);
            }
            work = Some(work_start.elapsed().as_secs_f32()); // before the GPU wait in render()
            let (was_resting, t_present) = (g.rest > 0.0, Instant::now());
            g.look = look_now(&self.live, wall, g.aspect());
            let outcome = g.render(&geo);
            draw::give_geo(geo);
            if outcome.is_ok() && !was_resting && !picking {
                let cap = self.live.frame_cap_now(self.on_battery);
                if let Some(p) = &mut self.pace { p.presented(self.beat.rate(cap)); }
                self.beat.presented(cap);
            } else {
                self.beat.pause(); // (a refused frame, a screen waking, the picker: not the pace)
            }
            if let Some(t) = &mut self.tattle {
                tattle_present(t, MAIN_TALLY, &outcome, t_present.elapsed().as_secs_f32(), was_resting);
            }
        }
        if let Some(w) = work {
            let all = w + std::mem::take(&mut self.extra_work);
            self.guard_frame(all);
            let k = 1.0 - (-real_dt / pulp::LOAD_SMOOTH).exp();
            self.load += (pulp::frame_load(all, self.live.frame_cap_now(self.on_battery)) - self.load) * k;
        }
    }

    /// One extra screen's frame: its own scene on its own clock, no sign, no PULP.
    fn draw_extra(&mut self, el: &ActiveEventLoop, i: usize) {
        let Some(sc) = self.extra.get_mut(i) else { return };
        if let Some(t) = &mut self.tattle { t.redraw(sc.tally); }
        if sc.gpu.is_lost() {
            el.exit();
            return;
        }
        let real_dt = sc.last.elapsed().as_secs_f32();
        sc.last = Instant::now();
        if sc.gpu.resting() { return; }
        let t0 = Instant::now();
        let now = step_scene(sc.scene.as_mut(), &mut sc.now, real_dt);
        let mut geo = draw::take_geo();
        sc.scene.draw(now, sc.gpu.aspect(), &mut geo);
        let work = t0.elapsed().as_secs_f32();
        let (was_resting, t_present) = (sc.gpu.rest > 0.0, Instant::now());
        sc.gpu.look = look_now(&self.live, self.start.elapsed().as_secs_f32(), sc.gpu.aspect());
        let outcome = sc.gpu.render(&geo);
        draw::give_geo(geo);
        let took = t_present.elapsed().as_secs_f32();
        let tally = sc.tally;
        self.extra_work += work;
        if let Some(t) = &mut self.tattle { tattle_present(t, tally, &outcome, took, was_resting); }
    }

    /// The screens log's account for a window, if it is one of ours and the log is on (/s).
    fn tally_of(&self, id: WindowId) -> Option<usize> {
        self.tattle.as_ref()?;
        if self.window.as_ref().is_some_and(|w| w.id() == id) { return Some(MAIN_TALLY); }
        self.extra.iter().find(|sc| sc.window.id() == id).map(|sc| sc.tally)
    }

    /// Note the window events the screens log cares about.
    fn tell_tattle(&mut self, id: WindowId, event: &WindowEvent) {
        let Some(s) = self.tally_of(id) else { return };
        let Some(t) = &mut self.tattle else { return };
        match event {
            WindowEvent::Resized(sz) => t.event(s, format!("resized {}x{}", sz.width, sz.height)),
            WindowEvent::Moved(p) => t.event(s, format!("moved to ({}, {})", p.x, p.y)),
            WindowEvent::Focused(f) => t.event(s, format!("focus {}", if *f { "gained" } else { "lost" })),
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => t.event(s, format!("scale factor {scale_factor:.2}")),
            WindowEvent::CloseRequested => t.event(s, "close requested".to_string()),
            WindowEvent::Destroyed => t.event(s, "destroyed".to_string()),
            _ => {}
        }
    }

    /// At TATTLE_AT: how every window looks now, then write the log.
    fn tattle_snapshot(&mut self) {
        if !self.tattle.as_ref().is_some_and(|t| t.due()) { return; }
        let mut lines: Vec<(usize, String)> = Vec::new();
        if let (Some(w), Some(g)) = (&self.window, &self.gpu) {
            lines.push((MAIN_TALLY, describe_window(w)));
            lines.push((MAIN_TALLY, g.describe()));
        }
        for sc in &self.extra {
            lines.push((sc.tally, describe_window(&sc.window)));
            lines.push((sc.tally, sc.gpu.describe()));
        }
        if let Some(t) = &mut self.tattle {
            for (s, l) in lines { t.later(s, l); }
            t.tell();
        }
    }

    fn open_pulp(&mut self) {
        let mut kb = Keybox::new(self.aspect());
        kb.book = swatch::load(self.cast.book_path().as_deref()); // the designer's swatch book outlives PULP
        kb.livery_saved = (*self.shop).clone(); // the tuner starts from every species' finish as written
        self.keybox = Some(kb);
        self.shown_shop = None;
        // the cast files may have been edited since: read them again
        let v = self.variety();
        self.cast.reload(v);
        self.push_prefs();
    }

    // roadmap: hand the cap to the keybox, which edits `live` and says what to do.
    // On close: Enter copies `live` into the naughty list and saves; Esc throws
    // `live` away for the saved settings; /c ends the program with PULP.
    // Restart replants: a new seed and a fresh scene. Then every scene hears the
    // live settings.
    // roadmap: close PULP. Saving: the designer's wet paint written to the cast
    // files, the settings to the naughty list; not saving: the live settings
    // thrown back to the saved ones. /c ends the program with PULP.
    fn close_pulp(&mut self, el: &ActiveEventLoop, save: bool) {
        // Enter keeps the designer's wet paint too: each unsaved elf written to its file, and each species' tuner paint
        if save {
            for (i, d) in self.keybox.as_mut().map(|k| k.take_all_drafts()).unwrap_or_default() { self.cast.put(i as usize, d); }
            let dirty: Vec<livery::Species> = livery::SPECIES.into_iter().filter(|s| self.keybox.as_ref().is_some_and(|k| k.livery_dirty(*s))).collect();
            self.write_livery(&dirty);
        }
        if let Some(seeds) = self.seeds.as_mut() {
            if save {
                seeds.settings = self.live.clone();
                let _ = seeds.save(); // a refused save changes nothing on disk
            } else {
                // Esc: the saved settings back. If that undoes a Great Bear switch (or a yard), the screens follow
                // (start-up audit, session 3: Esc put the setting back but left every screen in the switched yards)
                let was = (self.live.yard(), self.live.great_bear(), self.live.tour());
                self.live = seeds.settings.clone();
                if was != (self.live.yard(), self.live.great_bear(), self.live.tour()) { self.retour(); self.reyard(); }
            }
        }
        self.keybox = None;
        self.held = None;
        self.hover = None;
        // the scenes back in the saved paint (Esc threw any unsaved tuner paint away; Enter has just written it)
        self.shown_shop = None;
        self.push_shop(self.shop.clone());
        if let Mode::Config = self.mode { el.exit(); }
        // over a screen idle: back to watching (cursor hidden, the mouse's spot forgotten, a moment's settle)
        if let Mode::Haunt | Mode::Idyl = self.mode {
            if let Some(w) = &self.window { w.set_cursor_visible(false); }
            self.anchor = None;
            self.settle_until = self.start.elapsed().as_secs_f32() + PULP_SETTLE;
        }
    }

    fn press_cap(&mut self, el: &ActiveEventLoop, cap: Cap) {
        let ui_now = self.start.elapsed().as_secs_f32();
        let Some(kb) = self.keybox.as_mut() else { return };
        // Pip's note out: this press only puts it away (or, on the note, asks for the credits): nothing else happens
        if kb.note.is_some() {
            kb.press(cap, &mut self.live, ui_now);
            if kb.take_credits() { if let Some(dir) = pulp::seeds::data_dir() { pulp::plaque::open_to_read(&dir.join("CREDITS.txt"), CREDITS); } }
            return;
        }
        match kb.press(cap, &mut self.live, ui_now) {
            Action::Close { save } => self.close_pulp(el, save),
            Action::Restart => {
                self.seed = seed_from_clock();
                self.scene = Some(self.main_scene(self.aspect()));
                self.share_sky();
                self.now = 0.0;
            }
            Action::Cast(i) => {
                // immediate, like the files it writes: Esc doesn't undo a cast change
                let v = self.variety();
                self.cast.press(i as usize, seed_from_clock() ^ (i as u64).wrapping_mul(0x9E37_79B9), v);
            }
            // the designer shows this slot's elf: an empty slot gets a fresh one rolled
            // in (benched, so it doesn't walk on half-designed)
            Action::SaveElf(i) => {
                if let Some(d) = kb.take_draft(i) { self.cast.put(i as usize, d); }
            }
            Action::Edit(i) => self.act_edit(i),
            Action::Stay => {}
        }
        // ' just leaned the screen saver sacred, or back: every screen takes its new yard at once (the main screen
        // the sky or the elves' green, the others re-rolled), the sky shared again
        // - stepped the yard key: the main screen to that yard, or Pip2's tour setting out (from the green, or the sky)
        if cap == Cap::Quote || cap == Cap::Minus { self.retour(); self.reyard(); }
        // ; twice within DOUBLE_TAP (user, session 3: "two clicks in 2 seconds opens the folder location"): the sign
        // is back as it was (on-off-on, or off-on-off) and the picture's folder opens, as / does
        let double = cap == Cap::Semicolon && self.sign_tapped.is_some_and(|t| t.elapsed().as_secs_f32() < DOUBLE_TAP);
        if cap == Cap::Semicolon { self.sign_tapped = if double { None } else { Some(Instant::now()) }; }
        // ; just switched the sign on: plant it somewhere new; with no picture yet,
        // leave a starter and show its one folder (once: a double tap shows it below)
        if cap == Cap::Semicolon && self.live.plaque() {
            if let Some(path) = &self.plaque_path {
                if !path.exists() && pulp::plaque::write_starter(path).is_ok() && !double {
                    pulp::plaque::open_folder(path);
                }
            }
            self.plaque.replant();
        }
        // / (or that double tap): find the picture again (a starter first, if it's gone; never overwrites)
        if cap == Cap::Slash || double {
            if let Some(path) = &self.plaque_path {
                if path.exists() || pulp::plaque::write_starter(path).is_ok() {
                    pulp::plaque::open_folder(path);
                }
            }
            self.plaque.reload();
        }
        self.push_prefs();
    }

    // roadmap: with PULP shut, only P matters (it opens PULP). With it open, a
    // physical key becomes a cap: a press presses it (held column keys repeat,
    // everything else ignores the repeat); a release lets it go (ends a peek).
    fn on_key(&mut self, el: &ActiveEventLoop, code: KeyCode, pressed: bool, repeat: bool) {
        if self.keybox.is_none() {
            if pressed && !repeat && code == KeyCode::KeyP { self.open_pulp(); }
            return;
        }
        let Some(cap) = cap_for_key(code) else { return };
        // (session 3's tap-to-close over a screen idle went with the hold-to-peek: Space is the picker's
        // now, in every mode; Esc closes PULP, with the floppy's guard on anything unsaved)
        if pressed {
            if repeat && !matches!(cap, Cap::Col { .. }) { return; }
            self.press_cap(el, cap);
        } else if let Some(kb) = self.keybox.as_mut() {
            kb.release(cap);
        }
    }

    // roadmap: the safety net. While on, and while the run is young, average each
    // frame's CPU work; when a batch overruns the budget, step the frame cap one
    // rung down. Only the net's own setting is written to the file, so the next
    // run starts there. Never steps up. (Until the elves bring knobs to lighten,
    // the frame cap is all it has.)
    fn guard_frame(&mut self, work: f32) {
        let t = self.start.elapsed().as_secs_f32();
        if !self.live.frame_guard() || t > pulp::GUARD_WATCH || t < self.guard_hold {
            self.guard = (0.0, 0);
            return;
        }
        self.guard.0 += work;
        self.guard.1 += 1;
        if self.guard.1 < pulp::GUARD_FRAMES { return; }
        let mean = self.guard.0 / self.guard.1 as f32;
        self.guard = (0.0, 0);
        if !pulp::too_slow(mean, self.live.frame_cap_now(self.on_battery)) || !self.live.guard_step() { return; }
        self.guard_hold = t + pulp::GUARD_SETTLE_FPS;
        self.push_prefs();
        if let Some(seeds) = self.seeds.as_mut() {
            if seeds.settings.frame_guard() {
                let k = pulp::K::FrameCap as usize;
                seeds.settings.set(k, self.live.get(k));
                let _ = seeds.save(); // unsaved PULP edits stay unsaved
            }
        }
    }

    /// The pointer in sim units: physical pixels -> x -aspect..aspect, y up.
    fn cursor_sim(&self) -> Option<Vec2> {
        let g = self.gpu.as_ref()?;
        let (w, h) = (g.config.width.max(1) as f64, g.config.height.max(1) as f64);
        let a = g.aspect();
        Some(Vec2::new(((self.cursor.0 / w) * 2.0 - 1.0) as f32 * a, (1.0 - (self.cursor.1 / h) * 2.0) as f32))
    }

    /// Every screen's scene wears this paint.
    fn push_shop(&mut self, shop: std::rc::Rc<livery::PaintShop>) {
        if let Some(s) = self.scene.as_mut() { s.set_shop(shop.clone()); }
        for sc in &mut self.extra { sc.scene.set_shop(shop.clone()); }
    }

    // roadmap: write species' livery files from the tuner's draft (beside the
    // cast; a species back at stock loses its file), then the draft is the
    // saved paint: the keybox's and the app's. Nowhere to write (no cast
    // folder): the paint is kept for this run only.
    fn write_livery(&mut self, species: &[livery::Species]) {
        let Some(kb) = self.keybox.as_mut() else { return };
        for s in species { kb.livery_written(*s); }
        if let Some(dir) = cast::default_dir() {
            for s in species { let _ = kb.livery_saved.save(&dir, *s); }
        }
        self.shop = std::rc::Rc::new(kb.livery_saved.clone());
        self.push_shop(self.worn_shop()); // every screen, every yard, at once: not at the next key pressed
    }

    /// The designer now shows this slot's elf: an empty slot gets a fresh one rolled in
    /// (benched, so it doesn't walk on half-designed).
    fn act_edit(&mut self, i: u8) {
        if self.cast.slots.get(i as usize).is_some_and(|d| d.is_none()) {
            let v = self.variety();
            self.cast.press(i as usize, seed_from_clock() ^ (i as u64).wrapping_mul(0x9E37_79B9), v);
            self.cast.press(i as usize, 0, v); // and straight onto the bench
        }
    }

    fn cap_under_cursor(&self) -> Option<Cap> {
        let (p, kb) = (self.cursor_sim()?, self.keybox.as_ref()?);
        kb.hit(p, self.start.elapsed().as_secs_f32())
    }
}

/// Physical key -> cap. By position, not by printed letter: the key in Q's
/// spot is the same cap on any layout.
fn cap_for_key(code: KeyCode) -> Option<Cap> {
    use KeyCode::*;
    const ROWS: [[KeyCode; 9]; 3] = [
        [KeyQ, KeyW, KeyE, KeyR, KeyT, KeyY, KeyU, KeyI, KeyO],
        [KeyA, KeyS, KeyD, KeyF, KeyG, KeyH, KeyJ, KeyK, KeyL],
        [KeyZ, KeyX, KeyC, KeyV, KeyB, KeyN, KeyM, Comma, Period],
    ];
    for (row, keys) in ROWS.iter().enumerate() {
        if let Some(col) = keys.iter().position(|k| *k == code) {
            if (col as u8, row) == (pulp::keybox::PIP_COL, 0) { return Some(Cap::Pip); } // I: info, Pip's key
            return Some(Cap::Col { col: col as u8, row: row as u8 });
        }
    }
    Some(match code {
        KeyP => Cap::P,
        Escape => Cap::Esc,
        Backspace => Cap::Backspace,
        Enter | NumpadEnter => Cap::Enter,
        Tab => Cap::Tab,
        Semicolon => Cap::Semicolon,
        Quote => Cap::Quote,
        Equal | NumpadAdd => Cap::Equal,
        Minus | NumpadSubtract => Cap::Minus,
        Slash => Cap::Slash,
        Backslash | IntlBackslash => Cap::Backslash,
        Space => Cap::Space,
        F1 => Cap::F(0),
        F2 => Cap::F(1),
        F3 => Cap::F(2),
        F4 => Cap::F(3),
        Digit1 | Numpad1 => Cap::Seed(0),
        Digit2 | Numpad2 => Cap::Seed(1),
        Digit3 | Numpad3 => Cap::Seed(2),
        Digit4 | Numpad4 => Cap::Seed(3),
        Digit5 | Numpad5 => Cap::Seed(4),
        Digit6 | Numpad6 => Cap::Seed(5),
        Digit7 | Numpad7 => Cap::Seed(6),
        Digit8 | Numpad8 => Cap::Seed(7),
        Digit9 | Numpad9 => Cap::Seed(8),
        Digit0 | Numpad0 => Cap::Seed(9),
        BracketLeft => Cap::Bracket(0),
        BracketRight => Cap::Bracket(1),
        _ => return None,
    })
}

/// Deterministic-but-fresh: a fixed base XORed with the launch instant.
fn seed_from_clock() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    const BASE: u64 = 0x9E37_79B9_7F4A_7C15;
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(BASE) ^ BASE
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() { return; }
        let haunt = matches!(self.mode, Mode::Haunt | Mode::Idyl);
        let mut attrs = Window::default_attributes()
            .with_title(WINDOW_TITLE)
            .with_visible(matches!(self.mode, Mode::Preview(_))); // see first_light
        match self.mode {
            Mode::Haunt | Mode::Idyl => {
                let main = main_monitor(el);
                if let Some(p) = &main { attrs = attrs.with_position(p.position()); }
                // off Windows, fullscreen is a request a window manager carries out (an X server may have none): the monitor's size too
                #[cfg(not(windows))]
                if let Some(p) = &main { attrs = attrs.with_inner_size(p.size()); }
                attrs = attrs.with_fullscreen(Some(Fullscreen::Borderless(main)))
            }
            Mode::Window | Mode::Config => attrs = attrs.with_inner_size(winit::dpi::LogicalSize::new(960.0, 600.0)),
            Mode::Peek => attrs = attrs.with_inner_size(winit::dpi::LogicalSize::new(480.0, 300.0))
                .with_window_level(winit::window::WindowLevel::AlwaysOnTop)
                .with_title("Tinsel"),
            Mode::Embed(xid) => {
                // roadmap: XScreenSaver's window is ours to fill: its size asked of the X server
                // (else the main display's), our window embedded in it at its corner. winit must
                // speak X11 for this, which main() saw to.
                #[cfg(target_os = "linux")]
                {
                    use winit::platform::x11::WindowAttributesExtX11;
                    let size = x11_window_size(xid).or_else(|| el.primary_monitor().map(|m| (m.size().width, m.size().height)));
                    let (Some((w, h)), Ok(x)) = (size, u32::try_from(xid)) else { el.exit(); return; };
                    attrs = attrs.with_embed_parent_window(x)
                        .with_decorations(false)
                        .with_resizable(false)
                        .with_position(winit::dpi::PhysicalPosition::new(0, 0))
                        .with_inner_size(winit::dpi::PhysicalSize::new(w, h));
                }
                #[cfg(not(target_os = "linux"))]
                { let _ = xid; el.exit(); return; }
            }
            Mode::Preview(hwnd) => {
                let (Some((w, h)), Some(nz)) = (preview_box_size(hwnd), std::num::NonZeroIsize::new(hwnd)) else {
                    el.exit();
                    return;
                };
                let parent = winit::raw_window_handle::RawWindowHandle::Win32(winit::raw_window_handle::Win32WindowHandle::new(nz));
                // SAFETY: the handle was just confirmed to name a live window (preview_box_size),
                // and Windows keeps the preview box alive for as long as it runs us.
                attrs = unsafe { attrs.with_parent_window(Some(parent)) }
                    .with_decorations(false)
                    .with_resizable(false)
                    .with_position(winit::dpi::PhysicalPosition::new(0, 0))
                    .with_inner_size(winit::dpi::PhysicalSize::new(w, h));
            }
        }
        let Ok(window) = el.create_window(attrs) else { crashlog::note("the main window couldn't be made"); el.exit(); return; };
        let window = Arc::new(window);
        if haunt { window.set_cursor_visible(false); }
        let Some(mut gpu) = pollster::block_on(Gpu::new(window.clone())) else {
            crashlog::note("no usable graphics adapter (a virtual machine, a remote session, a missing driver?)");
            el.exit(); // no usable GPU (a VM, a remote session, a broken driver): leave quietly
            return;
        };
        // the naughty list first (first run: a self-documenting file, the frame cap chosen by this machine's graphics):
        // the main screen's yard comes from it (the Great Bear: the sky first). It was read after the main scene was made,
        // so the screen saver always opened on the elves' green (user, session 3: "when pulp sky mode is selected ... the
        // elf green yard starts up, not the aurora sky yard"); the other monitors, made later, had it right.
        let seeds = pulp::seeds::Seeds::load(pulp::seeds::default_path(), gpu.first_rung());
        self.live = seeds.settings.clone();
        gpu.set_smooth(self.live.smooth());
        self.seeds = Some(seeds);
        self.retour(); // the tour (if the yard key's on its last face) sets out
        self.scene = Some(self.main_scene(gpu.aspect()));
        if let Mode::Preview(_) = self.mode {
            // the preview box shows your Tinsel too: your cast and settings (start-up audit, session 3: it ran on defaults)
            self.cast = cast::Cast::load(cast::default_dir(), self.variety());
            self.shop = std::rc::Rc::new(cast::default_dir().map_or_else(livery::PaintShop::stock, |d| livery::PaintShop::load(&d)));
            self.push_prefs();
            self.window = Some(window);
            self.gpu = Some(gpu);
            self.start = Instant::now();
            self.last = Instant::now();
            return;
        }
        self.pace = pace::Pace::from_env(gpu.describe());
        let lit = first_light(&window, &mut gpu);
        if haunt {
            let primary = el.primary_monitor();
            let mut header = vec![format!("mode: /s (screen saver), seed {:#x}", self.seed)];
            for (k, m) in el.available_monitors().enumerate() {
                let main = if Some(&m) == primary.as_ref() { " [Windows' main display]" } else { "" };
                header.push(format!("monitor {k}: {}{main}", describe_monitor(&m)));
            }
            let mut t = tattle::Tattle::new(tattle::default_path(), header);
            let s = t.screen("main");
            t.setup(s, format!("meant for: {}", primary.as_ref().map_or("no main display reported".to_string(), describe_monitor)));
            t.setup(s, format!("born as: {}", describe_window(&window)));
            t.setup(s, gpu.describe());
            t.event(s, format!("first light: {}", lit.as_ref().map_or_else(|e| e.clone(), |_| "presented".to_string())));
            self.tattle = Some(t);
        }
        self.cast = cast::Cast::load(cast::default_dir(), self.variety());
        self.shop = std::rc::Rc::new(cast::default_dir().map_or_else(livery::PaintShop::stock, |d| livery::PaintShop::load(&d)));
        self.focus.insert(window.id(), true);
        // /s: cover every other monitor too. A screen whose window or GPU can't be had is left as it is.
        // roadmap (yards, YARDS_PLAN.md): each other monitor is a neighbouring yard, rolled at the start from those
        // not on the main screen (Yard::for_screens), each once, then more animal yards; and every one looks into
        // the main screen's sky (one sky), facing as far round as the monitor sits from the main one, in screen
        // widths, times the degrees a screen spans.
        if haunt {
            // which monitor the main window is on: Wayland won't say yet (the surface hasn't entered an output),
            // and has no primary either, so it's the one we asked for. Unknown, every monitor got a second window,
            // the main one's covering the first: a hidden surface's present waits for ever (the Pi 5, session 3)
            let first = window.current_monitor().or_else(|| main_monitor(el));
            let n = el.available_monitors().count().max(1);
            let mut roll = self.seed ^ 0xA11_7A2D;
            let yards = scene::Yard::for_screens(self.live.yard(), n, || { roll = roll.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (roll >> 40) as f32 / (1u64 << 24) as f32 });
            let mut next_yard = 1;
            let (mid_x, width) = first.as_ref().map_or((0.0, 1.0), |f| (f.position().x as f32 + 0.5 * f.size().width as f32, f.size().width.max(1) as f32));
            for (k, m) in el.available_monitors().enumerate() {
                if Some(&m) == first.as_ref() { continue; }
                let face = (m.position().x as f32 + 0.5 * m.size().width as f32 - mid_x) / width * crate::sky::Sky::span_across();
                let yard = yards.get(next_yard).copied().unwrap_or(scene::Yard::Penguins);
                next_yard += 1;
                let meant = describe_monitor(&m);
                let attrs = Window::default_attributes()
                    .with_title(WINDOW_TITLE)
                    .with_visible(false)
                    .with_position(m.position());
                #[cfg(not(windows))]
                let attrs = attrs.with_inner_size(m.size());
                let attrs = attrs.with_fullscreen(Some(Fullscreen::Borderless(Some(m))));
                let tally = self.tattle.as_mut().map_or(usize::MAX, |t| t.screen(&format!("extra {k}")));
                let Ok(w) = el.create_window(attrs) else {
                    if let Some(t) = &mut self.tattle { t.setup(tally, format!("meant for: {meant}; no window could be made")); }
                    continue;
                };
                let w = Arc::new(w);
                w.set_cursor_visible(false);
                let shared = match &self.gpu { Some(main) => pollster::block_on(main.new_sharing(w.clone())), None => pollster::block_on(Gpu::new(w.clone())) }; // (one device for every screen it can reach)
                let Some(mut g) = shared else {
                    if let Some(t) = &mut self.tattle { t.setup(tally, format!("meant for: {meant}; no GPU connection")); }
                    continue;
                };
                g.set_smooth(self.live.smooth());
                let lit = first_light(&w, &mut g);
                if let Some(t) = &mut self.tattle {
                    t.setup(tally, format!("meant for: {meant}"));
                    t.setup(tally, format!("born as: {}", describe_window(&w)));
                    t.setup(tally, g.describe());
                    t.event(tally, format!("first light: {}", lit.as_ref().map_or_else(|e| e.clone(), |_| "presented".to_string())));
                }
                let seed = self.seed.wrapping_add(0x9E37_79B9_7F4A_7C15u64.wrapping_mul(k as u64 + 1));
                let mut scene = scene::new_scene(g.aspect(), seed);
                scene.set_yard(yard);
                if let Some(sky) = self.scene.as_ref().and_then(|s| s.sky()) { scene.share_sky(sky, face); }
                if let Some(t) = &mut self.tattle { t.setup(tally, format!("yard: {}, facing {face:+.0} degrees", yard.name())); }
                self.extra.push(Screen { window: w, gpu: g, scene, now: 0.0, last: Instant::now(), tally, face });
            }
        }
        self.push_prefs();
        // launched by hand on a Mac or Linux, keep the display from blanking over us for a while (awake.rs)
        // (idyl: a projector's evening, so for a day: Ctrl-Q, Alt-F4 or Ctrl-C ends it, and the hold with it)
        if haunt { awake::hold(&window, if self.mode == Mode::Idyl { awake::IDYL_AWAKE } else { awake::KEEP_AWAKE_FOR }); }
        self.window = Some(window);
        self.gpu = Some(gpu);
        self.start = Instant::now();
        self.last = Instant::now();
        if let Mode::Config = self.mode { self.open_pulp(); }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        self.tell_tattle(id, &event);
        let haunt = matches!(self.mode, Mode::Haunt | Mode::Idyl);
        // ignore the input storm a fullscreen window's own creation stirs up
        let since = self.start.elapsed().as_secs_f32();
        let armed = self.mode == Mode::Haunt && since > INPUT_GRACE && since > self.settle_until && self.keybox.is_none();
        // the windowed modes, and PULP opened over a screen idle, take input as controls
        let ui = !haunt || self.keybox.is_some();
        // XScreenSaver watches the keyboard and mouse and ends us itself: we only draw
        if let Mode::Embed(_) = self.mode {
            if matches!(event, WindowEvent::KeyboardInput { .. } | WindowEvent::MouseInput { .. } | WindowEvent::CursorMoved { .. }
                | WindowEvent::MouseWheel { .. } | WindowEvent::Touch(_) | WindowEvent::Focused(_)) { return; }
        }
        if let Mode::Preview(_) = self.mode {
            // the preview box takes no input: draw, follow its size, and go when it goes
            match event {
                WindowEvent::CloseRequested | WindowEvent::Destroyed => el.exit(),
                WindowEvent::Resized(sz) => {
                    if let Some(g) = &mut self.gpu { g.resize(sz.width, sz.height); }
                    self.scene = Some(self.main_scene(self.aspect()));
                    self.now = 0.0;
                    self.push_prefs();
                }
                WindowEvent::RedrawRequested => {
                    if self.gpu.as_ref().is_some_and(|g| g.is_lost()) {
                        el.exit();
                        return;
                    }
                    let real_dt = self.last.elapsed().as_secs_f32();
                    self.last = Instant::now();
                    mill::tick(); // (the preview's frames too: rows not wanted may be handed on)
                    if let (Some(g), Some(scene)) = (&mut self.gpu, &mut self.scene) {
                        let now = step_scene(scene.as_mut(), &mut self.now, real_dt);
                        let mut geo = draw::take_geo();
                        scene.draw(now, g.aspect(), &mut geo);
                        let _ = g.render(&geo); // a refused frame is simply skipped
                        draw::give_geo(geo);
                    }
                }
                _ => {}
            }
            return;
        }
        // an extra screen's own resize and paint; its input falls through to the shared handling below
        if let Some(i) = self.extra.iter().position(|sc| sc.window.id() == id) {
            match event {
                WindowEvent::Resized(sz) => {
                    self.extra[i].gpu.resize(sz.width, sz.height);
                    return;
                }
                WindowEvent::RedrawRequested => return, // drawn from about_to_wait with every other screen
                _ => {}
            }
        }
        // idyl: deaf to everything but Ctrl-Q (Cmd-Q on a Mac); Alt-F4 arrives as a close request, Ctrl-C as a signal
        if self.mode == Mode::Idyl {
            match &event {
                WindowEvent::ModifiersChanged(m) => { self.mods = m.state(); return; }
                WindowEvent::KeyboardInput { event, .. } => {
                    let quit_held = if cfg!(target_os = "macos") { self.mods.super_key() || self.mods.control_key() } else { self.mods.control_key() };
                    if quit_held && event.state == ElementState::Pressed && event.physical_key == PhysicalKey::Code(KeyCode::KeyQ) { el.exit(); }
                    return;
                }
                WindowEvent::MouseInput { .. } | WindowEvent::CursorMoved { .. } | WindowEvent::MouseWheel { .. } | WindowEvent::Touch(_) => return,
                _ => {}
            }
        }
        match event {
            WindowEvent::CloseRequested | WindowEvent::Destroyed => el.exit(),
            WindowEvent::Resized(sz) => {
                if let Some(g) = &mut self.gpu { g.resize(sz.width, sz.height); }
                let a = self.aspect();
                if let Some(kb) = &mut self.keybox { kb.resize(a); }
            }
            // a screen idle (off Windows): Space opens PULP over it rather than waking it
            WindowEvent::KeyboardInput { event, .. } if armed && SPACE_OPENS_PULP
                && event.physical_key == PhysicalKey::Code(KeyCode::Space) && event.state == ElementState::Pressed => {
                if let Some(w) = &self.window { w.set_cursor_visible(true); }
                self.open_pulp();
            }
            WindowEvent::KeyboardInput { .. } if armed => el.exit(),
            WindowEvent::MouseInput { .. } if armed => el.exit(),
            WindowEvent::Touch(_) if armed => el.exit(),
            WindowEvent::CursorMoved { position, .. } if armed => match self.anchor {
                None => self.anchor = Some((position.x, position.y)),
                Some((ax, ay)) => {
                    if (position.x - ax).abs() > 8.0 || (position.y - ay).abs() > 8.0 { el.exit(); }
                }
            },
            // the windowed modes only below: in /s every input wakes (above), P included
            WindowEvent::KeyboardInput { event, .. } if ui => {
                if let PhysicalKey::Code(code) = event.physical_key {
                    self.on_key(el, code, event.state == ElementState::Pressed, event.repeat);
                }
            }
            // /s: losing focus wakes the saver like any input; during the grace it is only
            // remembered, and the next frame after the grace quits if none of our screens has it
            WindowEvent::Focused(f) if haunt => { self.focus.insert(id, f); self.focus_seen |= f; }
            // losing focus mid-hold can swallow the release: let go of whatever the mouse held
            WindowEvent::Focused(false) if ui => {
                self.held = None;
                if let Some(kb) = self.keybox.as_mut() { kb.release(Cap::Space); }
            }
            WindowEvent::CursorMoved { position, .. } if ui => {
                self.cursor = (position.x, position.y);
                let now = self.start.elapsed().as_secs_f32();
                if let (Some(p), Some(kb)) = (self.cursor_sim(), self.keybox.as_mut()) { kb.drag(p, now, &self.cast.slots); }
            }
            // a tap arrives as a click with no position: record where the finger is, nothing else
            WindowEvent::Touch(t) if ui => self.cursor = (t.location.x, t.location.y),
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } if ui => match state {
                ElementState::Pressed => {
                    let now = self.start.elapsed().as_secs_f32();
                    // the Space picker: a click on the bar is the bar; anywhere else takes whoever's under the pointer
                    // (a cast elf falls into the designer, found by its seed; an animal or thing waits for the tuner)
                    if self.keybox.as_ref().is_some_and(|k| k.picking) && self.cap_under_cursor() != Some(Cap::Space) {
                        if let (Some(who), Some(kb)) = (self.hover, self.keybox.as_mut()) {
                            // a cast elf: its number key, found by seed. A stranger (session 4): adopted into the first
                            // free number key and opened there (written at once, as a number key's roll is); with all ten
                            // taken, nothing yet (a pile of its clothes to take fabric from is the idea: SESSION_4_HANDOFF)
                            let slot = match who {
                                scene::Who::Elf { seed, cast: true, .. } => self.cast.slots.iter().position(|d| d.as_ref().is_some_and(|d| d.seed == seed)).map(|k| k as u8),
                                scene::Who::Elf { id, cast: false, .. } => match (self.cast.slots.iter().position(|d| d.is_none()), self.scene.as_ref().and_then(|s| s.design_of(id))) {
                                    (Some(k), Some(d)) => { self.cast.put(k, d); Some(k as u8) }
                                    _ => None,
                                },
                                _ => None,
                            };
                            if let Action::Edit(i) = kb.took(who, slot, now) { self.act_edit(i); }
                        }
                        self.push_prefs(); // an adopted stranger is a regular now: every scene hears the cast
                        return;
                    }
                    // on the designer, a press on the dolly takes hold of a piece of it, not a key
                    let took = match (self.cursor_sim(), self.keybox.as_mut()) { (Some(p), Some(kb)) => kb.grab(p, now, &self.cast.slots), _ => false };
                    if took { return; }
                    if let Some(cap) = self.cap_under_cursor() {
                        self.held = Some(cap);
                        self.press_cap(el, cap);
                    }
                }
                ElementState::Released => {
                    let now = self.start.elapsed().as_secs_f32();
                    if let (Some(p), Some(kb)) = (self.cursor_sim(), self.keybox.as_mut()) {
                        if kb.let_go(p, now, &self.cast.slots) {
                            if let Some(path) = self.cast.book_path() { let _ = swatch::save(&path, &kb.book); }
                        }
                    }
                    if let (Some(cap), Some(kb)) = (self.held.take(), self.keybox.as_mut()) { kb.release(cap); }
                }
            },
            WindowEvent::RedrawRequested if haunt => {} // /s draws every screen from about_to_wait
            WindowEvent::RedrawRequested => self.draw_main(el, armed),
            _ => {}
        }
    }

    // roadmap: the frame cap. Sleep until one frame period after the last drawn
    // frame, then draw. /s draws every screen right here, main first, then each
    // extra, in one fixed order: a paint message is only a request, and with two
    // fullscreen windows one screen's present can swallow the other's forever
    // (Pumpkin Patch's screens log, Oct 2026). The windowed modes and /p keep
    // the usual paint-driven redraw.
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        self.tattle_snapshot();
        if let Some(t) = &mut self.tattle { t.flush_if_due(); }
        if self.power_asked.elapsed().as_secs_f32() > power::ASK_EVERY {
            self.on_battery = power::on_battery();
            self.power_asked = Instant::now();
        }
        let fps = if let Mode::Preview(_) | Mode::Peek = self.mode { PREVIEW_FPS } else { self.beat.rate(self.live.frame_cap_now(self.on_battery)) };
        let period = Duration::from_secs_f32(1.0 / fps.max(1) as f32);
        let mut due = self.last + period;
        if Instant::now() >= due {
            if let Mode::Haunt | Mode::Idyl = self.mode {
                let armed = self.start.elapsed().as_secs_f32() > INPUT_GRACE && self.mode == Mode::Haunt; // idyl: losing focus doesn't end it
                self.draw_main(el, armed);
                for i in 0..self.extra.len() {
                    if el.exiting() { break; }
                    self.draw_extra(el, i);
                }
                due = self.last + period;
            } else if let Some(w) = &self.window {
                w.request_redraw();
            }
        }
        el.set_control_flow(ControlFlow::WaitUntil(due));
    }
}

/// The shader's look for a frame (draw::shine): the chosen look, a clock (wrapped, so a
/// long night never runs out of float), the screen's shape, how strongly it shows; and the bulb (draw::grade).
fn look_now(live: &pulp::Settings, clock: f32, aspect: f32) -> [f32; 8] {
    [live.look() as f32, clock % 3600.0, aspect, live.look_strength(), if live.bright() { 1.0 } else { 0.0 }, 0.0, 0.0, 0.0]
}

/// Who made what (Pip's note opens it; the README has it too).
const CREDITS: &str = include_str!("../CREDITS.md");
#[cfg(test)]
pub(crate) const CREDITS_FOR_TEST: &str = CREDITS;

/// The screen saver conventions: `/s` fullscreen; `/c` (or `/c:HWND`) PULP;
/// `/p HWND` the preview box (None, a quiet exit, if HWND isn't a plain positive
/// number); nothing (a double-clicked .scr) PULP as well. Ours: `/w`, the dev
/// window (`cargo run --release -- /w`). Anything else opens settings too.
///
/// roadmap (session 3, the Mac): the letter may come after `/`, `-` or `\`,
/// or bare (zsh turns `tinsel \s` into `tinsel s`). Off Windows there's no
/// preview box to be handed, so `/p` is Peek, a small window of its own.
///
/// XScreenSaver (Linux) runs a hack with `-root`, naming the window to draw in
/// in XSCREENSAVER_WINDOW, or with `-window-id ID` (decimal or 0x hex).
/// The monitor the main screen goes on: the system's main display, or (Wayland has none) the first one listed.
fn main_monitor(el: &ActiveEventLoop) -> Option<winit::monitor::MonitorHandle> {
    el.primary_monitor().or_else(|| el.available_monitors().next())
}

fn parse_mode() -> Option<Mode> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if cfg!(target_os = "linux") {
        let called_as_hack = args.iter().any(|a| matches!(a.as_str(), "-root" | "--root" | "-window-id" | "--window-id"));
        if called_as_hack { return xscreensaver_mode(&args, std::env::var("XSCREENSAVER_WINDOW").ok()); } // a garbled id: a quiet exit
    }
    parse_mode_from(args.first().cloned(), args.get(1).cloned(), cfg!(windows))
}

/// XScreenSaver's way of calling a hack, if that's how we were called.
fn xscreensaver_mode(args: &[String], env: Option<String>) -> Option<Mode> {
    let id = |s: &str| { let s = s.trim(); match s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) { Some(h) => u64::from_str_radix(h, 16).ok(), None => s.parse().ok() } };
    if let Some(k) = args.iter().position(|a| a == "-window-id" || a == "--window-id") {
        return args.get(k + 1).and_then(|a| id(a)).filter(|x| *x > 0).map(Mode::Embed);
    }
    if args.iter().any(|a| a == "-root" || a == "--root") {
        // with no window named, the whole screen as a saver, as /s
        return Some(env.and_then(|e| id(&e)).filter(|x| *x > 0).map_or(Mode::Haunt, Mode::Embed));
    }
    None
}

fn parse_mode_from(first: Option<String>, second: Option<String>, windows: bool) -> Option<Mode> {
    let Some(arg) = first.map(|a| a.to_ascii_lowercase()) else { return Some(Mode::Config) };
    let key = arg.trim_start_matches(['/', '-', '\\']);
    if key == "idyl" || key == "idyll" { return Some(Mode::Idyl); } // (before the letters: an i would be nothing)
    let tail = || key.get(1..).unwrap_or("").trim_start_matches(':').to_string();
    match key.chars().next() {
        Some('s') => Some(Mode::Haunt),
        Some('c') => Some(Mode::Config),
        Some('p') if !windows => Some(Mode::Peek),
        Some('p') => {
            let t = tail();
            let raw = if t.is_empty() { second.unwrap_or_default() } else { t };
            raw.trim().parse::<isize>().ok().filter(|h| *h > 0).map(Mode::Preview)
        }
        Some('w') => Some(Mode::Window),
        _ => Some(Mode::Config),
    }
}

fn main() {
    crashlog::install();
    let Some(mode) = parse_mode() else { return };
    // XScreenSaver's window is an X11 one: speak X11 to it even under Wayland (XWayland)
    #[cfg(target_os = "linux")]
    let event_loop = if let Mode::Embed(_) = mode {
        use winit::platform::x11::EventLoopBuilderExtX11;
        EventLoop::builder().with_x11().build()
    } else { EventLoop::new() };
    #[cfg(not(target_os = "linux"))]
    let event_loop = EventLoop::new();
    let Ok(event_loop) = event_loop else { crashlog::note("no event loop: the windowing system wasn't there (no display?)"); return };
    event_loop.set_control_flow(ControlFlow::Wait);
    let mut app = App::new(mode);
    let _ = event_loop.run_app(&mut app);
}

#[cfg(test)]
mod shell_tests {
    use super::*;

    #[test]
    fn the_saver_letters_read_however_they_are_written() {
        let m = |a: &str, b: Option<&str>, win: bool| parse_mode_from(Some(a.to_string()), b.map(|s| s.to_string()), win);
        for a in ["/s", "-s", "\\s", "s", "/S", "/s:0"] { assert!(matches!(m(a, None, false), Some(Mode::Haunt)), "{a}"); }
        for a in ["idyl", "IDYL", "/idyl", "-idyll", "idyll"] { assert_eq!(m(a, None, false), Some(Mode::Idyl), "{a}"); }
        assert_eq!(m("i", None, false), Some(Mode::Config), "a bare i is nothing in particular: settings");
        for a in ["/c", "-c", "c", "/c:1234", "/x", "hello"] { assert!(matches!(m(a, None, true), Some(Mode::Config)), "{a}"); }
        assert!(matches!(parse_mode_from(None, None, true), Some(Mode::Config)), "a double-clicked .scr: settings");
        assert!(matches!(m("/p", Some("4242"), true), Some(Mode::Preview(4242))));
        assert!(matches!(m("/p:4242", None, true), Some(Mode::Preview(4242))));
        assert!(m("/p", Some("zero"), true).is_none(), "a bad handle on Windows: a quiet exit");
        assert!(matches!(m("-p", None, false), Some(Mode::Peek)), "off Windows, /p is a small window");
        assert!(matches!(m("w", None, false), Some(Mode::Window)));
    }

    // for trying the XScreenSaver path by hand under Xvfb: the root window's id
    #[cfg(target_os = "linux")]
    #[test]
    #[ignore]
    fn x11_root_id() {
        use x11rb::connection::Connection as _;
        let (conn, n) = x11rb::rust_connection::RustConnection::connect(None).expect("an X server (DISPLAY)");
        let root = conn.setup().roots[n].root;
        eprintln!("ROOT 0x{root:x} size {:?}", x11_window_size(root as u64));
    }

    // for trying window shapes on a running Tinsel by hand under Xvfb (session 3 sweep): X11_SIZES="1x1 3x900 2000x40"
    // resizes each window titled Tinsel to each size in turn, two seconds apart (no window manager: we ask the server)
    #[cfg(target_os = "linux")]
    #[test]
    #[ignore]
    fn x11_resize() {
        use x11rb::connection::Connection as _;
        use x11rb::protocol::xproto::{AtomEnum, ConfigureWindowAux, ConnectionExt as _};
        let (conn, n) = x11rb::rust_connection::RustConnection::connect(None).expect("an X server (DISPLAY)");
        let root = conn.setup().roots[n].root;
        let mut ours = Vec::new();
        let mut stack = vec![root];
        while let Some(w) = stack.pop() {
            if let Ok(tree) = conn.query_tree(w).unwrap().reply() { stack.extend(tree.children); }
            if let Ok(name) = conn.get_property(false, w, AtomEnum::WM_NAME, AtomEnum::STRING, 0, 64).unwrap().reply() {
                if String::from_utf8_lossy(&name.value).contains("Tinsel") { ours.push(w); }
            }
        }
        assert!(!ours.is_empty(), "no Tinsel window");
        for size in std::env::var("X11_SIZES").unwrap_or_default().split_whitespace() {
            let (w, h) = size.split_once('x').unwrap();
            for win in &ours { conn.configure_window(*win, &ConfigureWindowAux::new().width(w.parse::<u32>().unwrap()).height(h.parse::<u32>().unwrap())).unwrap(); }
            conn.flush().unwrap();
            eprintln!("resized to {size}");
            std::thread::sleep(std::time::Duration::from_secs(2));
        }
    }

    // for trying keys on a running Tinsel by hand under Xvfb: X11_KEYS="65:0.1 9:0.05" presses each
    // keycode (65 Space, 9 Esc, 36 Return, 24 q) and holds it the given seconds, a second apart
    #[cfg(target_os = "linux")]
    #[test]
    #[ignore]
    // roadmap: play X11_KEYS into the X server, as a person would. A bare Xvfb
    // has no window manager to give our window focus, so keys would go nowhere:
    // "m:x,y" moves the pointer there (pixels) and focuses the top window under
    // it (PointerRoot alone wasn't enough for winit), "c" clicks the left
    // button, and "code:secs" presses a key (X keycode) and holds it that long.
    fn x11_press() {
        use x11rb::connection::Connection as _;
        use x11rb::protocol::xproto::{ConnectionExt as _, InputFocus};
        use x11rb::protocol::xtest::ConnectionExt as _;
        let (conn, n) = x11rb::rust_connection::RustConnection::connect(None).expect("an X server (DISPLAY)");
        let root = conn.setup().roots[n].root;
        conn.set_input_focus(InputFocus::POINTER_ROOT, 1u32, x11rb::CURRENT_TIME).unwrap(); // (1: PointerRoot)
        conn.flush().unwrap();
        for k in std::env::var("X11_KEYS").unwrap_or_default().split_whitespace() {
            if let Some(xy) = k.strip_prefix("m:") {
                let (x, y) = xy.split_once(',').unwrap();
                conn.xtest_fake_input(6, 0, 0, root, x.parse().unwrap(), y.parse().unwrap(), 0).unwrap(); conn.flush().unwrap();
                // and hand the keyboard to the top window there, as a window manager would on a click
                let under = conn.query_pointer(root).unwrap().reply().unwrap().child;
                if under != x11rb::NONE { conn.set_input_focus(InputFocus::PARENT, under, x11rb::CURRENT_TIME).unwrap(); conn.flush().unwrap(); }
                std::thread::sleep(std::time::Duration::from_secs_f32(0.4));
                continue;
            }
            if k == "c" {
                conn.xtest_fake_input(4, 1, 0, root, 0, 0, 0).unwrap(); conn.flush().unwrap();
                std::thread::sleep(std::time::Duration::from_secs_f32(0.1));
                conn.xtest_fake_input(5, 1, 0, root, 0, 0, 0).unwrap(); conn.flush().unwrap();
                std::thread::sleep(std::time::Duration::from_secs(1));
                continue;
            }
            let (code, hold) = k.split_once(':').unwrap_or((k, "0.1"));
            let (code, hold): (u8, f32) = (code.parse().unwrap(), hold.parse().unwrap());
            conn.xtest_fake_input(2, code, 0, root, 0, 0, 0).unwrap(); conn.flush().unwrap();
            std::thread::sleep(std::time::Duration::from_secs_f32(hold));
            conn.xtest_fake_input(3, code, 0, root, 0, 0, 0).unwrap(); conn.flush().unwrap();
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    }

    #[test]
    fn xscreensaver_is_heard_however_it_calls() {
        let a = |xs: &[&str]| xs.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert!(matches!(xscreensaver_mode(&a(&["-root"]), Some("0x3e00007".into())), Some(Mode::Embed(0x3e00007))));
        assert!(matches!(xscreensaver_mode(&a(&["-root"]), Some("65011719".into())), Some(Mode::Embed(65011719))));
        assert!(matches!(xscreensaver_mode(&a(&["-root"]), None), Some(Mode::Haunt)), "no window named: the whole screen");
        assert!(matches!(xscreensaver_mode(&a(&["-window-id", "0x1a00005"]), None), Some(Mode::Embed(0x1a00005))));
        assert!(xscreensaver_mode(&a(&["-window-id", "nonsense"]), None).is_none());
        assert!(xscreensaver_mode(&a(&["/s"]), Some("0x3".into())).is_none(), "an ordinary call stays ordinary");
        assert!(xscreensaver_mode(&a(&["-w"]), None).is_none(), "the dev window isn't -window-id");
    }

    struct Counter { steps: usize }
    impl Scene for Counter {
        fn set_prefs(&mut self, _: &scene::Prefs) {}
        fn update(&mut self, _now: f32, dt: f32) { assert!(dt <= SIM_STEP_MAX + 1e-6); self.steps += 1; }
        fn draw(&self, _: f32, _: f32, _: &mut VertexBuffers<GpuVertex, u32>) {}
    }

    // a long stall (a wake from sleep) pauses the scene: it moves on by at most the catch-up
    #[test]
    fn a_stall_pauses_the_scene_instead_of_jumping_it() {
        let mut s = Counter { steps: 0 };
        let mut now = 0.0;
        step_scene(&mut s, &mut now, 5.0);
        assert!((now - SIM_CATCHUP_MAX).abs() < 1e-5, "{now}");
        assert!((5..=6).contains(&s.steps));
        step_scene(&mut s, &mut now, -1.0);
        assert!((now - SIM_CATCHUP_MAX).abs() < 1e-5, "a clock never runs backward");
    }

    // a sleeping display, a slow present and the wake all reach the screens log
    #[test]
    fn sleep_and_wake_are_recorded() {
        let mut t = tattle::Tattle::new(None, Vec::new());
        let s = t.screen("main");
        tattle_present(&mut t, s, &Ok(()), 0.01, false);
        tattle_present(&mut t, s, &Err(Refusal::Asleep { rest: 1.0 }), 2.0, false);
        tattle_present(&mut t, s, &Err(Refusal::Asleep { rest: 2.0 }), 2.0, true);
        tattle_present(&mut t, s, &Err(Refusal::Rebuilt("Outdated".into())), 0.02, true);
        tattle_present(&mut t, s, &Ok(()), 0.01, true);
        let text = t.text("test");
        assert!(text.contains("refused x2: Timeout (display asleep)"));
        assert!(text.contains("refused x1: Outdated"));
        assert!(text.contains("display asleep: resting 1 s") && text.contains("display asleep: resting 2 s"));
        assert!(text.contains("slow present: 2000 ms (Timeout (display asleep))"));
        assert_eq!(text.matches("display awake").count(), 1);
    }
}
