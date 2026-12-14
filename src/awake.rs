// awake — keeping the display on while a screen idle runs (user, session 3:
// "a screen idle ... puts up a full screen worth watching but doesn't exactly
// do all the system plugged in screen saver stuff").
//
// Launched by hand with /s on a Mac or Linux, Tinsel is just a fullscreen
// program, and the system's own timer would blank or lock the screen over
// the elves after a while. So, for a while (an hour; a day for idyl: the watts: user,
// session 3, "kinda a poor one considering the watt cost"), we ask it not to:
//
//   a Mac: Apple's `caffeinate -d` (keep the display on) for that long,
//     tied to our process (-w): it lets go the moment we quit, however we quit;
//   Linux on X11: `xdg-screensaver suspend <our window>`, which lets go when
//     our window goes; a little thread resumes it after that long;
//   Linux on Wayland: nothing. Each desktop has its own way; the screen may blank;
//   Windows: nothing. Run as its screen saver, Windows decides when the
//     monitor sleeps, and it should still get to.
//
// Each is a best effort: a missing tool simply means no hold.

use std::sync::Arc;
use winit::window::Window;

/// How long a hand-launched screen idle keeps the display awake (s); after that the system's own timers apply again.
/// Only the Mac and Linux holds use it (Windows holds nothing), so it's gated the same way.
pub const KEEP_AWAKE_FOR: u64 = 60 * 60;
/// ...and an idyl (a projector's whole evening, and then some).
pub const IDYL_AWAKE: u64 = 24 * 60 * 60;

/// Ask the system to keep the display on for a while (see above). Call once, after the window is shown.
pub fn hold(window: &Arc<Window>, secs: u64) {
    #[cfg(target_os = "macos")]
    {
        let _ = window;
        if let Ok(mut child) = std::process::Command::new("/usr/bin/caffeinate")
            .args(["-d", "-t", &secs.to_string(), "-w", &std::process::id().to_string()])
            .spawn()
        {
            // reaped when it ends (after `secs`), or it lingers as a zombie while Tinsel runs on
            let _ = std::thread::Builder::new().name("caffeinate".into()).spawn(move || { let _ = child.wait(); });
        }
    }
    #[cfg(target_os = "linux")]
    {
        use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let xid = match window.window_handle().map(|h| h.as_raw()) {
            #[allow(clippy::unnecessary_cast)] // c_ulong: u64 here, u32 on 32-bit Linux (an older Pi OS)
            Ok(RawWindowHandle::Xlib(h)) => h.window as u64,
            Ok(RawWindowHandle::Xcb(h)) => h.window.get() as u64,
            _ => return, // Wayland: see above
        };
        let id = format!("0x{xid:x}");
        // on its own thread, waiting on each call (it forks its own watcher and returns), so nothing is left unreaped
        let _ = std::thread::Builder::new().name("awake".into()).spawn(move || {
            let quiet = |verb: &str| std::process::Command::new("xdg-screensaver").args([verb, id.as_str()])
                .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
            if quiet("suspend").is_err() { return; }
            std::thread::sleep(std::time::Duration::from_secs(secs));
            let _ = quiet("resume");
        });
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    let _ = (window, secs);
}
