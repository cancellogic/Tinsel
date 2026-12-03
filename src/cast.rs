// cast — the ten designer elves on the number keys 1..9, 0: each one a text
// file, %APPDATA%\tinsel\cast\elf_1.txt .. elf_0.txt, in design.rs's format.
// A blank slot (no file) is filled by random elves on stage; a file's elf
// recurs, run after run, to die a thousand polar-bear deaths.
//
// In PULP a number key either rolls a new elf into a blank slot (writing its
// file quietly: tinkerers can edit it; the bench will be the real editor), or
// takes a filled slot's elf on or off stage. Toggling rewrites only the file's
// `on` line: a person's edits, comments and spacing all survive.

#![allow(dead_code)]

use std::path::{Path, PathBuf};

use crate::design::ElfDesign;
use crate::pulp::seeds::{read_capped, split_line, write_atomic};

pub const SLOTS: usize = 10;

/// What a number key shows: nobody, an elf benched, an elf on stage.
pub use crate::pulp::keybox::CastLook;

pub struct Cast {
    dir: Option<PathBuf>, // None: nowhere to keep files (no APPDATA, or tests); the cast is just memory
    pub slots: [Option<ElfDesign>; SLOTS],
}

/// Slot 0 is key 1 ... slot 9 is key 0, so the files sort the way the keys run.
pub fn file_name(slot: usize) -> String { format!("elf_{}.txt", if slot == 9 { 0 } else { slot + 1 }) }

pub fn default_dir() -> Option<PathBuf> {
    crate::pulp::seeds::default_path().and_then(|p| p.parent().map(|d| d.join("cast")))
}

/// A slot's stand-in seed, used when its file has no good seed line.
fn slot_seed(slot: usize) -> u64 { 0x_E1F_0000 + slot as u64 * 7919 }

impl Cast {
    pub fn empty() -> Cast { Cast { dir: None, slots: Default::default() } }

    /// Read every slot's file (a missing or unreadable file is a blank slot).
    pub fn load(dir: Option<PathBuf>, variety: f32) -> Cast {
        let mut c = Cast { dir, slots: Default::default() };
        c.reload(variety);
        c
    }

    pub fn reload(&mut self, variety: f32) {
        let Some(dir) = self.dir.clone() else { return };
        for slot in 0..SLOTS {
            self.slots[slot] = read_text(&dir.join(file_name(slot))).map(|t| ElfDesign::parse(&t, slot_seed(slot), variety));
        }
    }

    pub fn looks(&self) -> [CastLook; SLOTS] {
        std::array::from_fn(|i| match &self.slots[i] {
            None => CastLook::Blank,
            Some(d) if d.on => CastLook::On,
            Some(_) => CastLook::Benched,
        })
    }

    /// The elves on stage, in key order.
    pub fn on_stage(&self) -> Vec<ElfDesign> { self.slots.iter().flatten().filter(|d| d.on).cloned().collect() }

    // roadmap: a press. Blank: roll an elf from a fresh seed at today's
    // variety, write its file. Filled: re-read the file
    // first (it may have been edited since), flip `on`, and write the file back
    // with only its `on` line changed (added if it had none). If the file has
    // vanished meanwhile, the press rolls a new elf, as for a blank. Returns
    // the path written, if any.
    pub fn press(&mut self, slot: usize, fresh_seed: u64, variety: f32) -> Option<PathBuf> {
        if slot >= SLOTS { return None; }
        let path = self.dir.as_ref().map(|d| d.join(file_name(slot)));
        let text = path.as_deref().and_then(read_text);
        if let Some(old) = &text { // a file is the truth, even one that appeared since the last load
            let mut d = ElfDesign::parse(old, slot_seed(slot), variety);
            d.on = !d.on;
            let new = set_on_line(old, d.on);
            self.slots[slot] = Some(d);
            return path.filter(|p| write_atomic(p, &new).is_ok());
        }
        if path.is_none() {
            if let Some(d) = self.slots[slot].as_mut() { d.on = !d.on; return None; } // memory-only cast
        }
        let d = ElfDesign::roll(fresh_seed, variety);
        let text = d.render(slot);
        self.slots[slot] = Some(d);
        let p = path?;
        write_atomic(&p, &text).ok()?;
        Some(p) // quietly (user, session 2: Explorer popping up was rough; the bench will be the way to edit)
    }
}

impl Cast {
    /// Where the swatch book is kept: beside the cast's files.
    pub fn book_path(&self) -> Option<PathBuf> { self.dir.as_ref().map(|d| crate::swatch::path_in(d)) }

    /// The designer's save: this slot is `d` from now on, and its file says so.
    pub fn put(&mut self, slot: usize, d: ElfDesign) -> Option<PathBuf> {
        if slot >= SLOTS { return None; }
        let text = d.render(slot);
        self.slots[slot] = Some(d);
        let p = self.dir.as_ref()?.join(file_name(slot));
        write_atomic(&p, &text).ok()?;
        Some(p)
    }
}

fn read_text(p: &Path) -> Option<String> {
    let (bytes, _) = read_capped(p).ok()??;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

// roadmap: replace the value on the first `on = ...` line, keeping its key's
// spacing and any trailing note; with no such line, add one after the name
// (or at the end). Line endings follow the file's own (CRLF if it has any).
fn set_on_line(text: &str, on: bool) -> String {
    let word = if on { "yes" } else { "no" };
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    if let Some(i) = lines.iter().position(|l| split_line(l).is_some_and(|(k, _)| k == "on")) {
        let l = &lines[i];
        let eq = l.find('=').unwrap_or(l.len());
        let note = l.find('#').map(|h| &l[h..]).unwrap_or("");
        let pad = if note.is_empty() { String::new() } else { " ".repeat(24usize.saturating_sub(word.len())) }; // design.rs writes values 24 wide
        lines[i] = format!("{}= {word}{pad}{note}", &l[..eq]).trim_end().to_owned();
    } else {
        let at = lines.iter().position(|l| split_line(l).is_some_and(|(k, _)| k == "name")).map_or(lines.len(), |i| i + 1);
        lines.insert(at, format!("on = {word}"));
    }
    let mut out = lines.join(nl);
    out.push_str(nl);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("tinsel_cast_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn keys_name_files_in_keyboard_order() {
        assert_eq!(file_name(0), "elf_1.txt");
        assert_eq!(file_name(8), "elf_9.txt");
        assert_eq!(file_name(9), "elf_0.txt");
    }

    #[test]
    fn a_blank_key_rolls_an_elf_and_a_filled_key_benches_it_keeping_edits() {
        let dir = temp_dir("press");
        let mut c = Cast::load(Some(dir.clone()), 1.0);
        assert!(c.looks().iter().all(|l| *l == CastLook::Blank));
        let p = c.press(3, 99, 1.0).expect("written");
        assert_eq!(c.looks()[3], CastLook::On);
        // a person edits the file: renames the elf, adds a note
        let edited = std::fs::read_to_string(&p).unwrap().replace(&c.slots[3].as_ref().unwrap().name, "Pip Sparklebottom")
            + "# Pip is afraid of bears\r\n";
        std::fs::write(&p, &edited).unwrap();
        c.press(3, 5, 1.0);
        assert_eq!(c.looks()[3], CastLook::Benched);
        let after = std::fs::read_to_string(&p).unwrap();
        assert!(after.contains("Pip is afraid of bears") && after.contains("Pip Sparklebottom"));
        assert_eq!(c.slots[3].as_ref().unwrap().name, "Pip Sparklebottom");
        assert_eq!(after.lines().count(), edited.lines().count(), "only the on line changed");
        // back on, and a reload sees what the file says
        c.press(3, 5, 1.0);
        let again = Cast::load(Some(dir.clone()), 1.0);
        assert_eq!(again.looks()[3], CastLook::On);
        assert_eq!(again.on_stage().len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_on_line_is_added_when_missing_and_garbage_files_still_make_elves() {
        assert_eq!(set_on_line("name = Fig\nheight = 1\n", false), "name = Fig\non = no\nheight = 1\n");
        assert!(set_on_line("on = yes   # yes | no\n", false).starts_with("on = no "));
        let fresh = ElfDesign::roll(12, 1.0).render(0);
        assert_eq!(set_on_line(&set_on_line(&fresh, false), true), fresh, "off and on again: not a byte moved");
        assert!(fresh.lines().all(|l| l == l.trim_end()), "no trailing spaces");
        let dir = temp_dir("junk");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("elf_0.txt"), "\u{feff}this is not an elf\n===\nheight = tall\n").unwrap();
        let c = Cast::load(Some(dir.clone()), 1.0);
        assert_eq!(c.looks()[9], CastLook::On, "any file is an elf; on unless it says no");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
