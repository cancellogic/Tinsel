// tattle — the screens log. In /s every screen's window and GPU connection
// report what happened to them: which monitor they were meant for and which they
// landed on, which adapter they got, how many frames they were asked for, how
// many they presented, how many were refused and why, and every resize, focus
// change and showing. Written as plain text to
// %APPDATA%\tinsel\screens_log.txt about TATTLE_AT seconds in and again on
// the way out, so a screen that misbehaves quietly on someone's desk leaves an
// account behind. ("Asked" counts frames the saver tried to draw on a screen.)
// Plain std only: no winit or wgpu types cross into here, so the
// mirror compiles and tests all of it; main.rs turns their facts into lines.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Instant;

pub const FILE_NAME: &str = "screens_log.txt";
pub const TATTLE_AT: f32 = 10.0; // seconds into the run for the first account (and the windows' snapshot)
pub const TATTLE_EVERY: f32 = 300.0; // ...and then rewritten this often, a flight recorder for a saver that gets killed
const EVENTS_HEAD: usize = 15;   // per screen: the first events (how it started) are always kept...
const EVENTS_KEPT: usize = 40;   // ...and the most recent, up to this many in all; those between are counted

/// %APPDATA%\tinsel\screens_log.txt, beside the config file; None without APPDATA.
pub fn default_path() -> Option<PathBuf> {
    Some(crate::pulp::seeds::default_path()?.parent()?.join(FILE_NAME))
}

/// One screen's account.
#[derive(Default)]
struct Tally {
    label: String,
    setup: Vec<String>,   // facts from its birth: monitor, window, adapter, surface
    later: Vec<String>,   // the snapshot taken at TATTLE_AT
    events: Vec<String>,  // timestamped: resizes, focus, shown
    events_dropped: u32,
    redraws: u32,         // frames the saver tried to draw on this screen
    presented: u32,       // frames that reached the screen
    refused: BTreeMap<String, u32>, // frames the surface turned down, by reason
    first_present: Option<f32>,
    last_present: Option<f32>,
}

pub struct Tattle {
    started: Instant,
    path: Option<PathBuf>,
    header: Vec<String>, // the run as a whole: mode, monitors
    screens: Vec<Tally>,
    told: bool,          // the TATTLE_AT account has been written
    last_told: f32,      // when the log was last written (seconds into the run)
}

impl Tattle {
    pub fn new(path: Option<PathBuf>, header: Vec<String>) -> Tattle {
        Tattle { started: Instant::now(), path, header, screens: Vec::new(), told: false, last_told: 0.0 }
    }

    fn secs(&self) -> f32 {
        self.started.elapsed().as_secs_f32()
    }

    /// Open an account for a screen ("main", "extra 1", ...); returns its index.
    pub fn screen(&mut self, label: &str) -> usize {
        self.screens.push(Tally { label: label.to_string(), ..Default::default() });
        self.screens.len() - 1
    }

    pub fn setup(&mut self, s: usize, line: String) {
        if let Some(t) = self.screens.get_mut(s) { t.setup.push(line); }
    }

    pub fn later(&mut self, s: usize, line: String) {
        if let Some(t) = self.screens.get_mut(s) { t.later.push(line); }
    }

    pub fn event(&mut self, s: usize, what: String) {
        let at = self.secs();
        let Some(t) = self.screens.get_mut(s) else { return };
        if t.events.len() >= EVENTS_KEPT {
            t.events.remove(EVENTS_HEAD); // the oldest after the opening ones
            t.events_dropped += 1;
        }
        t.events.push(format!("[{at:7.2} s] {what}"));
    }

    pub fn redraw(&mut self, s: usize) {
        if let Some(t) = self.screens.get_mut(s) { t.redraws += 1; }
    }

    /// One frame's outcome from Gpu::render: Ok(()) presented, Err(reason) refused.
    pub fn frame(&mut self, s: usize, outcome: &Result<(), String>) {
        let at = self.secs();
        let Some(t) = self.screens.get_mut(s) else { return };
        match outcome {
            Ok(()) => {
                t.presented += 1;
                t.first_present.get_or_insert(at);
                t.last_present = Some(at);
            }
            Err(why) => *t.refused.entry(why.clone()).or_insert(0) += 1,
        }
    }

    /// True once, when the TATTLE_AT account is due (the caller snapshots its windows, then calls tell).
    pub fn due(&self) -> bool {
        !self.told && self.secs() >= TATTLE_AT
    }

    /// Write the account now (the TATTLE_AT one). Failing to write changes nothing.
    pub fn tell(&mut self) {
        self.told = true;
        self.last_told = self.secs();
        self.write("first look");
    }

    /// After the first look, rewrite the log every TATTLE_EVERY seconds.
    pub fn flush_if_due(&mut self) {
        let now = self.secs();
        if self.told && now - self.last_told >= TATTLE_EVERY {
            self.last_told = now;
            self.write("still running");
        }
    }

    fn write(&self, when: &str) {
        let Some(p) = &self.path else { return };
        let _ = crate::pulp::seeds::write_atomic(p, &self.text(when));
    }

    // roadmap: a header (mode, monitors), then per screen its birth facts, its
    // frame tallies (asked, presented, refused by reason, first and last
    // presented), the TATTLE_AT snapshot, and its timestamped events. A screen
    // asked for frames but presenting none is called out on its own line: that
    // is the failure this log exists to catch.
    pub fn text(&self, when: &str) -> String {
        let mut out = format!("Tinsel screens log ({when}, {:.1} s into the run)\n", self.secs());
        for h in &self.header { out += &format!("{h}\n"); }
        for t in &self.screens {
            out += &format!("\nscreen {}:\n", t.label);
            for l in &t.setup { out += &format!("  {l}\n"); }
            let when = |x: Option<f32>| x.map_or("never".to_string(), |v| format!("{v:.2} s"));
            out += &format!("  frames: asked {}, presented {}, first presented {}, last presented {}\n",
                            t.redraws, t.presented, when(t.first_present), when(t.last_present));
            for (why, n) in &t.refused { out += &format!("  refused x{n}: {why}\n"); }
            if t.redraws > 0 && t.presented == 0 {
                out += "  !! asked for frames but presented none\n";
            }
            if t.redraws == 0 {
                out += "  !! never asked for a frame\n";
            }
            for l in &t.later { out += &format!("  at {TATTLE_AT:.0} s: {l}\n"); }
            for (k, e) in t.events.iter().enumerate() {
                if k == EVENTS_HEAD && t.events_dropped > 0 { out += &format!("  ... ({} events between not kept)\n", t.events_dropped); }
                out += &format!("  {e}\n");
            }
        }
        out
    }
}

impl Drop for Tattle {
    /// The account on the way out: everything up to the moment the saver closed.
    fn drop(&mut self) {
        self.write("at exit");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_silent_screen_is_called_out() {
        let mut t = Tattle::new(None, vec!["mode: /s".into(), "monitor A".into()]);
        let main = t.screen("main");
        let extra = t.screen("extra 1");
        t.setup(main, "adapter: test".into());
        for _ in 0..5 {
            t.redraw(main);
            t.frame(main, &Err("Timeout".into()));
            t.redraw(extra);
            t.frame(extra, &Ok(()));
        }
        t.frame(main, &Err("Outdated".into()));
        t.event(extra, "resized 1920x1080".into());
        let text = t.text("test");
        assert!(text.contains("screen main:\n  adapter: test\n  frames: asked 5, presented 0, first presented never"));
        assert!(text.contains("refused x1: Outdated\n  refused x5: Timeout\n  !! asked for frames but presented none")); // reasons sorted by name
        assert!(text.contains("screen extra 1:\n  frames: asked 5, presented 5"));
        assert!(text.contains("] resized 1920x1080"));
        assert_eq!(text.matches("!!").count(), 1, "only the silent screen should be flagged");
    }

    #[test]
    fn events_are_capped_and_counted() {
        let mut t = Tattle::new(None, Vec::new());
        let s = t.screen("main");
        for i in 0..(EVENTS_KEPT + 7) { t.event(s, format!("focus {i}")); }
        let text = t.text("test");
        assert!(text.contains("... (7 events between not kept)"));
        assert!(text.contains("] focus 0\n") && text.contains("] focus 14\n"), "the opening events are kept");
        assert!(!text.contains("] focus 15\n"), "the oldest after the opening ones go first");
        assert!(text.contains(&format!("] focus {}\n", EVENTS_KEPT + 6)), "the latest event is kept");
        assert!(text.contains("!! never asked for a frame"));
    }

    #[test]
    fn writes_once_due_and_again_at_exit() {
        let dir = std::env::temp_dir().join(format!("tattle_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let p = dir.join(FILE_NAME);
        let mut t = Tattle::new(Some(p.clone()), vec!["mode: /s".into()]);
        assert!(!t.due());
        t.started = Instant::now() - std::time::Duration::from_secs_f32(TATTLE_AT + 0.5);
        assert!(t.due());
        t.tell();
        assert!(!t.due());
        assert!(std::fs::read_to_string(&p).unwrap().starts_with("Tinsel screens log (first look"));
        t.flush_if_due();
        assert!(std::fs::read_to_string(&p).unwrap().starts_with("Tinsel screens log (first look"), "not due yet");
        t.started = Instant::now() - std::time::Duration::from_secs_f32(TATTLE_AT + TATTLE_EVERY + 1.0);
        t.flush_if_due();
        assert!(std::fs::read_to_string(&p).unwrap().starts_with("Tinsel screens log (still running"));
        drop(t);
        assert!(std::fs::read_to_string(&p).unwrap().starts_with("Tinsel screens log (at exit"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
