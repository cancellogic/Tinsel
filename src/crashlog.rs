// crashlog — what went wrong, written down (user, session 3: "log errors and
// crashes"). A screen saver has no console: when Tinsel stops by itself, this
// file beside the settings (crash_log.txt) says why.
//
// Two kinds of entry: a panic (the panic hook writes its message, where it
// happened and a backtrace before the process ends), and a note (a quiet
// exit: no graphics adapter, a window refused, the graphics device lost or an
// error it raised). Each is stamped with the UTC time, Tinsel's version and
// the operating system. The file never grows past CAP: past it, only the
// newer half is kept.

use std::io::Write;
use std::path::PathBuf;

pub const FILE_NAME: &str = "crash_log.txt";
const CAP: usize = 64 * 1024;

/// crash_log.txt beside the settings; None where there's no data folder (and in tests).
pub fn default_path() -> Option<PathBuf> { crate::pulp::seeds::data_dir().map(|d| d.join(FILE_NAME)) }

/// The panic hook: every panic written down before the process ends (release builds abort: nothing else would say).
pub fn install() {
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let msg = info.payload().downcast_ref::<&str>().map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "(no message)".to_string());
        let at = info.location().map_or("somewhere".to_string(), |l| format!("{}:{}", l.file(), l.line()));
        let trace = std::backtrace::Backtrace::force_capture();
        append(&format!("panic: {msg}\n  at {at}\n{trace}"));
        before(info);
    }));
}

/// A quiet exit or a trouble worth knowing about, in a line or two.
/// A note in the log; and, when a person is watching a terminal (not the screen saver host), on stderr too.
pub fn note(what: &str) {
    use std::io::IsTerminal;
    if std::io::stderr().is_terminal() { eprintln!("tinsel: {what}"); }
    append(what);
}

fn append(what: &str) {
    let Some(path) = default_path() else { return };
    let entry = format!("== {} (Tinsel {}, {} {})\n{}\n\n", stamp(), env!("CARGO_PKG_VERSION"), std::env::consts::OS, std::env::consts::ARCH, what.trim_end());
    if let Some(dir) = path.parent() { let _ = std::fs::create_dir_all(dir); }
    let old = std::fs::read(&path).unwrap_or_default();
    let mut body = trimmed(old, CAP.saturating_sub(entry.len()));
    body.extend_from_slice(entry.as_bytes());
    if let Ok(mut f) = std::fs::File::create(&path) { let _ = f.write_all(&body); }
}

// roadmap: keep the newest part of a log under `room` bytes: if it's over,
// cut at the first entry boundary ("\n== ") in its newer half.
fn trimmed(old: Vec<u8>, room: usize) -> Vec<u8> {
    if old.len() <= room { return old; }
    let from = old.len() - room / 2;
    let cut = old[from..].windows(4).position(|w| w == b"\n== ").map_or(old.len(), |k| from + k + 1);
    old[cut..].to_vec()
}

// roadmap: UTC from the Unix clock: whole days to a civil date (Howard
// Hinnant's days-from-civil, run backwards), the rest to hours and minutes.
fn stamp() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) as i64;
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02} UTC", rem / 3600, rem % 3600 / 60, rem % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_log_keeps_its_newer_half_from_an_entry_boundary() {
        let mut old = Vec::new();
        for k in 0..400 { old.extend_from_slice(format!("== entry {k}\nsomething went wrong {k}\n\n").as_bytes()); }
        let kept = trimmed(old.clone(), 4000);
        assert!(kept.len() <= 4000 && kept.starts_with(b"== entry "), "{}", String::from_utf8_lossy(&kept[..40]));
        assert!(String::from_utf8_lossy(&kept).contains("something went wrong 399"), "the newest kept");
        assert_eq!(trimmed(b"short".to_vec(), 4000), b"short".to_vec());
    }

    #[test]
    fn the_stamp_is_a_plain_utc_date() {
        let s = stamp();
        assert!(s.len() == 23 && s.ends_with(" UTC") && s.starts_with("20"), "{s}");
    }
}
