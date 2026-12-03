// pulp::seeds — the naughty list: the user's preferences as plain text, at
// %APPDATA%\tinsel\naughty_list.txt.
//
// `key = value   # comment` lines. Reading: each key stands alone; a bad value
// falls back to that knob's home, out of range clamps, NaN and infinity are
// refused, unknown keys are ignored, and only the first READ_CAP bytes are
// read. Writing: values are updated in place, keeping the user's comments,
// order, spacing, line endings and unknown keys; missing knobs are appended; a
// file we couldn't read faithfully (too big, not UTF-8) is never written over.
// Saves go to a temp file, then a rename.

use super::{clamp_val, Scale, Settings, Spot, Val, KNOBS};
use std::io::Read;
use std::path::{Path, PathBuf};

pub const FILE_NAME: &str = "naughty_list.txt";
#[cfg_attr(not(any(windows, target_os = "macos", target_os = "linux")), allow(dead_code))]
const DIR_NAME: &str = "tinsel";
pub(crate) const READ_CAP: u64 = 64 * 1024; // a settings file has no business being bigger

const HEADER: &str = "\
# Tinsel - the naughty list (your settings).
# Edit freely: a bad line quietly falls back to its own default.
# Keys are physical positions, so any keyboard layout works.
# P opens the menu: F1-F4 choose the frame rate, ; stands the sign up,
# Q A Z size the stage (smaller, home, bigger), W S X the camera's drift
# (slower, home, faster), E D C the elves' variety, R F V how many wander, T G B how well they decorate, \\ the marionette strings, P the look (paper or shine).
# Enter saves, Esc leaves without saving.
";
const HIDDEN_HEADER: &str = "\n# not on the keyboard\n";
const ADDED_HEADER: &str = "\n# added by Tinsel\n";

/// The settings, plus what's needed to write them back without trampling the file.
pub struct Seeds {
    pub settings: Settings,
    original: Option<String>, // the file as read, when it is safe to update in place
    writable: bool,           // false if the file was too big or not UTF-8: leave it alone
    path: Option<PathBuf>,    // None when there is nowhere to keep it (no APPDATA)
}

/// The settings file in Tinsel's own folder (see data_dir), or None when there's nowhere to keep it.
pub fn default_path() -> Option<PathBuf> { Some(data_dir()?.join(FILE_NAME)) }

// roadmap: Tinsel's own folder, where the settings, the cast, the swatch
// book, the plaque and the logs live. Windows: %APPDATA%\tinsel. A Mac
// (session 3): ~/Library/Application Support/tinsel. Linux: $XDG_CONFIG_HOME
// /tinsel, or ~/.config/tinsel. Anywhere else, and under test on any machine,
// nowhere: the cast is just memory, so a test run on someone's own machine
// never touches their elves. Only absolute paths count (the XDG rule: a
// relative XDG_CONFIG_HOME is ignored; session 3's security read): a relative
// one would put the folder wherever Tinsel was started, and on Linux hand
// xdg-open something that might not be a path at all.
/// Tinsel's own folder, or None.
pub fn data_dir() -> Option<PathBuf> {
    if cfg!(test) { return None; }
    from_env(&|k| std::env::var_os(k))
}

/// data_dir's choice, from an environment (a lookup, so tests can hand it one).
#[cfg_attr(not(any(windows, target_os = "macos", target_os = "linux")), allow(unused_variables))]
fn from_env(var: &dyn Fn(&str) -> Option<std::ffi::OsString>) -> Option<PathBuf> {
    let abs = |k: &str| var(k).map(PathBuf::from).filter(|p| p.is_absolute());
    #[cfg(windows)]
    { return Some(abs("APPDATA")?.join(DIR_NAME)); }
    #[cfg(target_os = "macos")]
    { return Some(abs("HOME")?.join("Library").join("Application Support").join(DIR_NAME)); }
    #[cfg(target_os = "linux")]
    {
        let config = abs("XDG_CONFIG_HOME").or_else(|| Some(abs("HOME")?.join(".config")))?;
        return Some(config.join(DIR_NAME));
    }
    #[allow(unreachable_code)]
    None
}

impl Seeds {
    // roadmap: no file: homes (frame cap from the adapter) and a fresh,
    // self-documenting file written at once. A file: read at most READ_CAP
    // bytes; if it was bigger or not UTF-8, use what parses but mark it
    // unwritable. Otherwise parse it and keep the text to update in place.
    pub fn load(path: Option<PathBuf>, first_rung: usize) -> Seeds {
        let Some(p) = path.clone() else {
            let mut s = Settings::home();
            s.apply_rung(first_rung);
            return Seeds { settings: s, original: None, writable: false, path: None };
        };
        match read_capped(&p) {
            Ok(None) => {
                let mut s = Settings::home();
                s.apply_rung(first_rung);
                let mut seeds = Seeds { settings: s, original: None, writable: true, path };
                let _ = seeds.save(); // first run: leave a file that documents itself
                seeds
            }
            Ok(Some((bytes, whole))) => match String::from_utf8(bytes) {
                Ok(text) => Seeds { settings: parse(&text), writable: whole, original: Some(text), path },
                Err(e) => {
                    let text = String::from_utf8_lossy(e.as_bytes()).into_owned();
                    Seeds { settings: parse(&text), writable: false, original: None, path }
                }
            },
            Err(_) => Seeds { settings: Settings::home(), original: None, writable: false, path },
        }
    }

    /// Write the current settings back. Refuses, harmlessly, when there is
    /// nowhere to write or the file couldn't be read faithfully.
    pub fn save(&mut self) -> std::io::Result<()> {
        let Some(p) = self.path.clone() else { return Ok(()) };
        if !self.writable {
            return Err(std::io::Error::other("settings file left untouched: too big or not UTF-8"));
        }
        let text = render(self.original.as_deref(), &self.settings);
        write_atomic(&p, &text)?;
        self.original = Some(text);
        Ok(())
    }
}

/// Ok(None): no file. Ok(Some((bytes, whole))): its first READ_CAP bytes, and whether that was all of it.
pub(crate) fn read_capped(p: &Path) -> std::io::Result<Option<(Vec<u8>, bool)>> {
    if !ordinary(p)? { return Err(std::io::Error::other("not an ordinary file")); }
    let f = match std::fs::File::open(p) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    let mut bytes = Vec::new();
    f.take(READ_CAP + 1).read_to_end(&mut bytes)?;
    let whole = bytes.len() as u64 <= READ_CAP;
    bytes.truncate(READ_CAP as usize);
    Ok(Some((bytes, whole)))
}

/// Ok(false) for something there that isn't an ordinary file (a named pipe would hang the open, a device
/// read forever); Ok(true) for a file, or for nothing there (the open then says NotFound). Follows links.
pub(crate) fn ordinary(p: &Path) -> std::io::Result<bool> {
    match std::fs::metadata(p) {
        Ok(m) => Ok(m.is_file()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(true),
        Err(e) => Err(e),
    }
}

/// Write via a temp file and a rename, so a reader never sees half a file (the screens log uses it too).
pub(crate) fn write_atomic(p: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = p.parent() { std::fs::create_dir_all(dir)?; }
    let tmp = p.with_extension("txt.tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, p)
}

// roadmap: split each line at its first '#' (comment) and first '=' (key from
// value); match the trimmed key against the table; the first occurrence of a
// key wins and later duplicates are ignored. Each value is parsed for its own
// knob alone, so one bad line never spoils another.
pub fn parse(text: &str) -> Settings {
    let mut s = Settings::home();
    let mut seen = vec![false; KNOBS.len()];
    for line in text.trim_start_matches('\u{feff}').lines() {
        let Some((key, raw)) = split_line(line) else { continue };
        if let Some((i, v)) = old_name(key, raw) { // a knob under its old name (first mention wins, as ever)
            if !std::mem::replace(&mut seen[i], true) { if let Some(v) = v { s.set(i, v); } }
            continue;
        }
        let Some(i) = KNOBS.iter().position(|k| k.name == key) else { continue };
        if std::mem::replace(&mut seen[i], true) { continue; }
        if let Some(v) = parse_val(&KNOBS[i].scale, raw) { s.set(i, v); }
    }
    s
}

/// A knob renamed since some file was written: which knob, and its value in the new words (None: not a value it knew).
/// share_screens (off | on) became multi_monitor_budget (split | full) in session 3: on was split.
fn old_name(key: &str, raw: &str) -> Option<(usize, Option<Val>)> {
    if key != "share_screens" { return None; }
    let i = super::K::ShareScreens as usize;
    let v = if raw.eq_ignore_ascii_case("on") { Some(Val::Pick(0)) } else if raw.eq_ignore_ascii_case("off") { Some(Val::Pick(1)) } else { None };
    Some((i, v))
}

/// (key, value text) from `key = value  # note`, both trimmed.
pub(crate) fn split_line(line: &str) -> Option<(&str, &str)> {
    let body = line.split('#').next().unwrap_or("");
    let (k, v) = body.split_once('=')?;
    let (k, v) = (k.trim(), v.trim());
    if k.is_empty() { None } else { Some((k, v)) }
}

fn parse_val(scale: &Scale, raw: &str) -> Option<Val> {
    let v = match scale {
        Scale::Pick(labels) => Val::Pick(labels.iter().position(|l| l.eq_ignore_ascii_case(raw))?),
        _ => Val::Ratio(raw.parse::<f32>().ok()?),
    };
    clamp_val(scale, v) // refuses NaN and infinity; clamps the rest
}

fn fmt_val(i: usize, v: Val) -> String {
    match (v, &KNOBS[i].scale) {
        (Val::Pick(p), Scale::Pick(labels)) => labels.get(p).copied().unwrap_or("?").to_string(),
        (Val::Ratio(r), _) => {
            let t = format!("{:.4}", r);
            t.trim_end_matches('0').trim_end_matches('.').to_string()
        }
        _ => "?".to_string(),
    }
}

fn knob_line(i: usize, v: Val) -> String {
    format!("{:<13}= {:<7} # {}\n", KNOBS[i].name, fmt_val(i, v), KNOBS[i].note)
}

// roadmap: with no file, write the header, the keyboard knobs, then the hidden
// ones. With a file, walk it line by line: a line whose key is a knob (first
// occurrence only) gets just its value field replaced, padded to the old
// field's width so comments stay aligned; every other byte is copied. Knobs
// the file never mentioned are appended under their own heading.
pub fn render(old: Option<&str>, s: &Settings) -> String {
    let Some(old) = old else {
        let mut out = String::from(HEADER);
        for (i, k) in KNOBS.iter().enumerate() {
            if k.spot != Spot::Hidden { out += &knob_line(i, s.get(i)); }
        }
        out += HIDDEN_HEADER;
        for (i, k) in KNOBS.iter().enumerate() {
            if k.spot == Spot::Hidden { out += &knob_line(i, s.get(i)); }
        }
        return out;
    };
    let mut out = String::with_capacity(old.len() + 256);
    let mut seen = vec![false; KNOBS.len()];
    let crlf = old.contains("\r\n");
    for chunk in old.split_inclusive('\n') {
        let (line, eol) = match chunk.strip_suffix("\r\n") {
            Some(l) => (l, "\r\n"),
            None => match chunk.strip_suffix('\n') { Some(l) => (l, "\n"), None => (chunk, "") },
        };
        // a knob under an old name: the whole line rewritten in the new words (its old comment would only mislead)
        if let Some((i, _)) = split_line(line).and_then(|(key, raw)| old_name(key, raw)) {
            if !seen[i] {
                seen[i] = true;
                out += knob_line(i, s.get(i)).trim_end_matches('\n');
                out += eol;
            }
            continue;
        }
        let hit = split_line(line).and_then(|(key, _)| KNOBS.iter().position(|k| k.name == key));
        match hit {
            Some(i) if !seen[i] => {
                seen[i] = true;
                out += &replace_value(line, &fmt_val(i, s.get(i)));
                out += eol;
            }
            _ => { out += line; out += eol; }
        }
    }
    let missing: Vec<usize> = (0..KNOBS.len()).filter(|&i| !seen[i]).collect();
    if !missing.is_empty() {
        if !out.is_empty() && !out.ends_with('\n') { out += if crlf { "\r\n" } else { "\n" }; }
        let mut add = String::from(ADDED_HEADER);
        for i in missing { add += &knob_line(i, s.get(i)); }
        out += &if crlf { add.replace('\n', "\r\n") } else { add };
    }
    out
}

/// Swap the value in `key = value   # note`, keeping the key, the comment and its column.
fn replace_value(line: &str, val: &str) -> String {
    let eq = line.find('=').expect("caller matched a key");
    let (head, rest) = line.split_at(eq + 1);
    let (field, note) = match rest.find('#') { Some(h) => rest.split_at(h), None => (rest, "") };
    let lead = &field[..field.len() - field.trim_start().len()];
    let lead = if lead.is_empty() { " " } else { lead };
    let width = field.len().saturating_sub(lead.len());
    let body = if note.is_empty() { val.to_string() } else { format!("{:<w$}", val, w = width.max(val.len() + 1)) };
    format!("{head}{lead}{body}{note}")
}

#[cfg(test)]
mod tests {
    use super::super::{Nudge, K};
    use super::*;

    #[test]
    fn a_fresh_file_round_trips_to_home() {
        let text = render(None, &Settings::home());
        assert_eq!(parse(&text), Settings::home());
        for k in KNOBS { assert!(text.contains(k.name), "{} missing", k.name); }
        assert!(text.find("plaque_size").unwrap() > text.find("# not on the keyboard").unwrap());
    }

    #[test]
    fn each_bad_line_falls_back_alone() {
        let s = parse("plaque_size = NaN\nframe_cap = banana\nmystery = 4\nplaque=on\n");
        assert_eq!(s.ratio(K::PlaqueSize), 1.0);
        assert_eq!(s.frame_cap(), 20, "home: 20 a second");
        assert!(s.plaque());
        assert_eq!(parse("plaque_size = 9\n").ratio(K::PlaqueSize), 2.0, "clamped, not refused");
    }

    #[test]
    fn an_old_share_screens_line_still_counts_and_is_rewritten_in_the_new_words() {
        // session 3: share_screens (off | on) became multi_monitor_budget (split | full)
        assert!(!parse("share_screens = off\n").share_screens(), "off: every monitor its full budget");
        assert!(parse("share_screens = ON\n").share_screens(), "on: split");
        let old = "frame_cap = 20\nshare_screens= off      # on: several monitors share one screen's budget\nplaque = on\n";
        let s = parse(old);
        let new = render(Some(old), &s);
        assert!(!new.contains("share_screens"), "{new}");
        assert_eq!(new.matches("multi_monitor_budget").count(), 1, "rewritten in place, not added again:\n{new}");
        assert!(new.contains("multi_monitor_budget= full") || new.contains("multi_monitor_budget = full"), "{new}");
        assert!(new.find("multi_monitor_budget").unwrap() < new.find("plaque").unwrap(), "where it was");
        assert!(!parse(&new).share_screens());
    }

    #[test]
    fn picks_match_words_loosely() {
        let s = parse("frame_cap = 30\nplaque = ON\nmulti_monitor_budget = Full\n");
        assert_eq!(s.frame_cap(), 30);
        assert!(s.plaque() && !s.share_screens());
        assert_eq!(parse("frame_cap = 31\n").frame_cap(), 20, "not a choice: home");
    }

    #[test]
    fn first_key_wins_and_comments_and_bom_are_ignored() {
        let s = parse("\u{feff}# plaque_size = 0.6\nplaque_size = 1.5 # =0.7\nplaque_size = 0.8\n");
        assert_eq!(s.ratio(K::PlaqueSize), 1.5);
    }

    #[test]
    fn a_rewrite_keeps_every_hand_edit() {
        let old = "# my notes\nplaque_size   = 1.1      # a bigger sign\nfavourite_colour = tinsel\n\nframe_cap=60 \n";
        let mut s = parse(old);
        assert_eq!(s.choose_frame_cap(2), Nudge::Moved);
        let new = render(Some(old), &s);
        assert!(new.starts_with("# my notes\nplaque_size   = 1.1      # a bigger sign\nfavourite_colour = tinsel\n\n"));
        assert!(new.contains("frame_cap= 30\n"));
        assert!(new.contains("# added by Tinsel\n"));
        assert_eq!(parse(&new), s);
        assert_eq!(render(Some(&new), &s), new, "a second save changes nothing");
    }

    #[test]
    fn the_comment_column_stays_put() {
        let old = "plaque_size  = 1       # 0.5-2\n";
        let mut s = parse(old);
        s.set(K::PlaqueSize as usize, Val::Ratio(1.75));
        let line = render(Some(old), &s).lines().next().unwrap().to_string();
        assert_eq!(line.find('#'), old.find('#'));
    }

    #[test]
    fn crlf_files_stay_crlf() {
        let new = render(Some("frame_cap = 60\r\nplaque = off\r\n"), &Settings::home());
        assert!(!new.replace("\r\n", "").contains('\n'), "a bare LF crept in");
    }

    #[test]
    fn save_load_and_refusal_on_disk() {
        let dir = std::env::temp_dir().join(format!("tinsel_seeds_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let p = dir.join(DIR_NAME).join(FILE_NAME);
        let s = Seeds::load(Some(p.clone()), 2); // a first run on an unusual adapter: 20 fps
        assert!(p.exists());
        assert_eq!(s.settings.frame_cap(), 20);
        assert_eq!(Seeds::load(Some(p.clone()), 0).settings.frame_cap(), 20, "an existing file is never re-defaulted");
        let mut s = Seeds::load(Some(p.clone()), 2);
        s.settings.set(K::PlaqueSize as usize, Val::Ratio(1.25));
        s.save().unwrap();
        assert_eq!(Seeds::load(Some(p.clone()), 2).settings.ratio(K::PlaqueSize), 1.25);
        assert!(!p.with_extension("txt.tmp").exists());
        let big = format!("plaque_size = 1.5\n{}", "#".repeat(READ_CAP as usize + 10));
        std::fs::write(&p, &big).unwrap();
        let mut s = Seeds::load(Some(p.clone()), 2);
        assert_eq!(s.settings.ratio(K::PlaqueSize), 1.5);
        assert!(s.save().is_err());
        assert_eq!(std::fs::read_to_string(&p).unwrap(), big);
        std::fs::write(&p, b"plaque_size = 1.5\n\xff\xfe\n").unwrap();
        let mut s = Seeds::load(Some(p.clone()), 2);
        assert_eq!(s.settings.ratio(K::PlaqueSize), 1.5);
        assert!(s.save().is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn only_an_absolute_folder_will_do() {
        use std::ffi::OsString;
        fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<OsString> {
            move |k: &str| pairs.iter().find(|p| p.0 == k).map(|p| OsString::from(p.1))
        }
        #[cfg(target_os = "linux")]
        {
            assert_eq!(from_env(&env(&[("XDG_CONFIG_HOME", "/home/a/.cfg"), ("HOME", "/home/a")])), Some(PathBuf::from("/home/a/.cfg/tinsel")));
            assert_eq!(from_env(&env(&[("XDG_CONFIG_HOME", "rel/cfg"), ("HOME", "/home/a")])), Some(PathBuf::from("/home/a/.config/tinsel")), "a relative XDG_CONFIG_HOME is ignored");
            assert_eq!(from_env(&env(&[("XDG_CONFIG_HOME", "https://example.com"), ("HOME", "/home/a")])), Some(PathBuf::from("/home/a/.config/tinsel")), "so is something that isn't a path");
            assert_eq!(from_env(&env(&[("XDG_CONFIG_HOME", ""), ("HOME", "home/a")])), None, "and with a relative HOME: nowhere, so nothing is written");
        }
        #[cfg(windows)]
        {
            assert_eq!(from_env(&env(&[("APPDATA", r"C:\Users\a\AppData\Roaming")])), Some(PathBuf::from(r"C:\Users\a\AppData\Roaming\tinsel")));
            assert_eq!(from_env(&env(&[("APPDATA", "Roaming")])), None);
        }
        #[cfg(target_os = "macos")]
        {
            assert_eq!(from_env(&env(&[("HOME", "/Users/a")])), Some(PathBuf::from("/Users/a/Library/Application Support/tinsel")));
            assert_eq!(from_env(&env(&[("HOME", "a")])), None);
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_pipe_is_refused_not_waited_on() {
        let dir = std::env::temp_dir().join(format!("tinsel_pipe_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("naughty_list.txt");
        assert!(std::process::Command::new("mkfifo").arg(&p).status().map(|s| s.success()).unwrap_or(false), "mkfifo");
        assert!(read_capped(&p).is_err(), "a pipe: refused at once (an open would wait forever for a writer)");
        assert!(crate::pulp::plaque::load(&p).is_none(), "the plaque too");
        assert!(read_capped(&dir).is_err(), "a folder too");
        assert!(matches!(read_capped(&dir.join("nope.txt")), Ok(None)), "nothing there: no file, as before");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
