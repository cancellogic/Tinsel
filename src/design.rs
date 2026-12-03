// design — one elf, remembered: everything that makes it itself (name, genes,
// face, skin, hair, clothes) as one record, saved as a plain text file that a
// person can read and edit. The cast (cast.rs) keeps ten of these on the
// number keys; a future bench screen will edit the same files.
//
// The file is `key = value   # note` lines, like the naughty list. Reading
// starts from a rolled elf (from the file's own seed, or the slot's) and lets
// each good line override it, so a bad or missing line quietly keeps the
// rolled value, and a file of just "name = Pip" is a whole elf.

#![allow(dead_code)]

use crate::fabric::{color_word, parse_color, Cloth, Outfit, Trim, Piece};
use crate::swatch::Swatch;
use crate::wear::{Owner, Wardrobe, SCARF_LONG, SCARF_SHORT};
#[cfg(test)]
use crate::wear::Place;
use crate::face::FaceGenes;
use crate::genome::{Genome, ELF_GENES};
use crate::hair::{Hair, BACKS, FRONTS};
use crate::pantin::ELF;
use crate::puppet::{Face, Paint, Puppet};
use crate::sim::{Rng, Vec2};

/// Skin tones the roll chooses from (linear; any r,g,b can be written by hand).
pub const SKINS: [[f32; 3]; 8] = [
    [0.60, 0.38, 0.26], [0.44, 0.25, 0.15], [0.27, 0.14, 0.08], [0.58, 0.44, 0.32],
    [0.36, 0.20, 0.11], [0.52, 0.33, 0.22], [0.18, 0.09, 0.05], [0.55, 0.40, 0.30],
];

const FIRST: [&str; 20] = ["Jingle", "Pip", "Sprocket", "Mistle", "Holly", "Bramble", "Nutmeg", "Clove", "Fig", "Sugarplum",
    "Buttons", "Twinkle", "Snowdrop", "Pudding", "Gumdrop", "Tansy", "Juniper", "Toffee", "Wicket", "Biscuit"];
const LAST: [&str; 16] = ["McFrost", "Sparklebottom", "Snowbritches", "Mittens", "Puddingfoot", "Hollyhock", "Candlewick",
    "Fiddlesticks", "Toffeenose", "Wobblesworth", "Tinselton", "Gingersnap", "Frostwhistle", "Plumduff", "Nogglesby", "Bellweather"];

#[derive(Clone, Debug)]
pub struct ElfDesign {
    pub name: String,
    pub on: bool,       // on stage (a cast member can be benched without being forgotten)
    pub safe: bool,     // bears pass it by and reindeer leap clean over it (user, session 3: grandma's safe)
    pub under_hat: Option<bool>, // under the hat: Some(true) hair, Some(false) a bald dome, None as its luck has it (the reveal when a hat's knocked off)
    pub jersey: crate::emblem::Jersey, // one emblem on the coat's front, one on its back (either may be none)
    pub seed: u64,      // the scissors' wobble, the face's blinks, the hair's sway
    pub skin: [f32; 3],
    pub skin_tint: Option<(f32, f32)>, // a nudge on the skin: (hue in radians, strength 0..1); None (the usual) tints nothing
    pub genome: Genome,
    pub face: FaceGenes,
    pub hair: Hair,
    pub outfit: Outfit,
    pub wardrobe: Wardrobe, // what it owns to wear over the outfit: scarf, mittens (never the hat: that's outfit.hat)
}

impl ElfDesign {
    // roadmap: roll a whole elf from one seed: a name from the two lists, a
    // genome at the given variety, face genes spread about typical, a skin,
    // hair and an outfit from their own generators (each salted from the
    // seed, so they're independent of one another).
    pub fn roll(seed: u64, variety: f32) -> ElfDesign {
        let mut r = Rng::new(seed ^ 0xD5_16E);
        let pick = |r: &mut Rng, n: usize| ((r.unit() * n as f32) as usize).min(n - 1);
        let name = format!("{} {}", FIRST[pick(&mut r, FIRST.len())], LAST[pick(&mut r, LAST.len())]);
        let v = variety.clamp(0.0, 3.0);
        // the lineup sheet's ranges (proven to read), widened a touch with variety
        let w = 0.75 + 0.25 * v;
        let mut f = |mid: f32, half: f32| mid + half * w * r.signed();
        let face = FaceGenes {
            eye_gap: f(0.070, 0.006).clamp(0.05, 0.09), eye_size: f(1.0, 0.15), eye_tall: f(1.17, 0.17), pupil: f(1.0, 0.15),
            brow: f(1.05, 0.25), mouth_w: f(1.0, 0.15), nose: 0.0,
        };
        let face = FaceGenes { nose: if r.unit() < 0.15 { 0.0 } else { 1.0 + 0.3 * r.signed() }, ..face };
        let outfit = Outfit::roll(seed.wrapping_add(31));
        let mut wardrobe = Wardrobe::roll(seed.wrapping_add(43), &outfit);
        wardrobe.hat = None; // a design's hat is its outfit's, one hat only: puppet() hands it to the wardrobe it wears
        ElfDesign {
            name, on: true, safe: false, under_hat: None, jersey: Default::default(), seed, wardrobe,
            skin: SKINS[pick(&mut r, SKINS.len())],
            skin_tint: None,
            genome: Genome::roll_spread(seed, v),
            face,
            hair: Hair::roll(seed.wrapping_add(17)),
            outfit,
        }
    }

    // roadmap: the skin as worn (user, session 3: swatches, and "a tint nudge
    // that can be fiddled with but starts white (and therefore tints
    // nothing)... the rare person that wants to be orange can be orange").
    // In OKLCH: the skin's own lightness kept; its hue turned toward the
    // tint's and its chroma moved toward TINT_C, both by the strength. Under
    // the house ceiling.
    /// The skin with its tint, if any.
    pub fn skin_shown(&self) -> [f32; 3] {
        use crate::pulp::oklch::{hue_turn, Lch};
        const TINT_C: f32 = 0.15;
        let Some((h, s)) = self.skin_tint else { return self.skin };
        let s = s.clamp(0.0, 1.0);
        let b = Lch::of(self.skin);
        let rgb = Lch { l: b.l, c: b.c + (TINT_C - b.c) * s, h: b.h + hue_turn(b.h, h) * s }.into_gamut().rgb();
        let top = rgb[0].max(rgb[1]).max(rgb[2]);
        if top > 0.61 { rgb.map(|x| x * 0.61 / top) } else { rgb }
    }

    /// The elf as a puppet on stage at `at` (ground x, z).
    pub fn puppet(&self, at: Vec2) -> Puppet {
        // cloth paints every card but the head, so only the skin matters here
        let paint = Paint {
            front: [[0.3; 3], [0.3; 3], self.skin_shown(), [0.3; 3], [0.3; 3], [0.3; 3], [0.3; 3], [0.3; 3], [0.3; 3]],
            back: [0.30, 0.21, 0.12],
            ink: [0.05, 0.03, 0.03],
            brass: [0.62, 0.43, 0.12],
        };
        let mut p = Puppet::new(&ELF, self.genome.clone(), paint, at);
        p.cut_seed = self.seed;
        p.face = Some(Face::new(self.face, self.skin_shown(), self.seed));
        p.hair = Some(self.hair.clone());
        p.outfit = Some(self.outfit.clone());
        // its hat is whatever the outfit's hat is now (the file may have changed it)
        let mut wardrobe = self.wardrobe.clone();
        wardrobe.hat = Some(self.outfit.hat.clone());
        p.worn = wardrobe.worn(Owner(self.seed));
        p.owns = Some((wardrobe, Owner(self.seed)));
        p.knot = if self.seed.is_multiple_of(2) { 0.06 } else { -0.06 }; // tied on its own side
        p.emblem = self.jersey;
        p.under_hat = self.under_hat;
        p
    }

    // roadmap: the file. A header saying what it is and how to edit it; then
    // every field on its own line with a short note: who, the genes (from the
    // genome's own table, notes and all), the face, the hair, the clothes.
    /// The cloth of a garment piece (None for a band, or a scarf or mittens it doesn't own).
    pub fn cloth_of(&self, p: Piece) -> Option<&Cloth> {
        match p {
            Piece::Coat => Some(&self.outfit.coat),
            Piece::Legs => Some(&self.outfit.legs),
            Piece::Hat => Some(&self.outfit.hat),
            Piece::Scarf => self.wardrobe.scarf.as_ref().map(|s| &s.0),
            Piece::Mittens => self.wardrobe.mittens.as_ref(),
            Piece::CoatBand | Piece::HatBand => None,
        }
    }

    /// A piece's fabric as a swatch (None: a bare band, or a garment it doesn't own).
    pub fn fabric_of(&self, p: Piece) -> Option<Swatch> {
        match p {
            Piece::CoatBand => self.outfit.coat_trim.map(Swatch::Band),
            Piece::HatBand => self.outfit.hat_trim.map(Swatch::Band),
            _ => self.cloth_of(p).cloned().map(Swatch::Cloth),
        }
    }

    // roadmap: the designer's drop (user, session 3: grab the dolly's hat,
    // drop it on the breeches, and the breeches take the hat's texture; or
    // a swatch from the book onto any elf). Cloth onto cloth or band onto
    // band, pattern and colours both; a mismatch or a garment it doesn't own
    // takes nothing. The scarf keeps its length. True if anything was taken.
    /// Piece `to` takes on swatch `s`.
    pub fn put_fabric(&mut self, to: Piece, s: &Swatch) -> bool {
        match (to, s) {
            (Piece::CoatBand, Swatch::Band(t)) => self.outfit.coat_trim = Some(*t),
            (Piece::HatBand, Swatch::Band(t)) => self.outfit.hat_trim = Some(*t),
            (Piece::Coat, Swatch::Cloth(c)) => self.outfit.coat = c.clone(),
            (Piece::Legs, Swatch::Cloth(c)) => self.outfit.legs = c.clone(),
            (Piece::Hat, Swatch::Cloth(c)) => self.outfit.hat = c.clone(),
            (Piece::Scarf, Swatch::Cloth(c)) => match self.wardrobe.scarf.as_mut() { Some(sc) => sc.0 = c.clone(), None => return false },
            (Piece::Mittens, Swatch::Cloth(c)) => match self.wardrobe.mittens.as_mut() { Some(m) => *m = c.clone(), None => return false },
            _ => return false,
        }
        true
    }

    /// Piece `to` takes piece `from`'s fabric (a piece onto itself takes nothing).
    pub fn take_fabric(&mut self, from: Piece, to: Piece) -> bool {
        if from == to { return false; }
        match self.fabric_of(from) { Some(s) => self.put_fabric(to, &s), None => false }
    }

    pub fn render(&self, slot: usize) -> String {
        let mut o = String::new();
        let key = if slot == 9 { 0 } else { slot + 1 };
        o += &format!("# Tinsel cast member {key}: one elf, remembered. Edit freely: a bad line\n");
        o += "# keeps the elf's rolled value. Colours are palette names (red deep_red green\n";
        o += "# dark_green navy gold cream snow black berry) or r,g,b (linear, up to 0.6).\n";
        o += &format!("# In the menu (P), key {key} takes this elf on and off stage. Delete the file\n# and the slot is blank again (random elves fill blanks).\n\n");
        let mut line = |k: &str, v: String, note: &str| {
            let l = format!("{:<14}= {:<24}{}", k, v, if note.is_empty() { String::new() } else { format!("# {note}") });
            o += l.trim_end();
            o += "\n";
        };
        line("name", self.name.clone(), "");
        line("on", if self.on { "yes".into() } else { "no".into() }, "yes | no");
        line("safe", if self.safe { "yes".into() } else { "no".into() }, "yes: no bear will eat it, no reindeer will run it over");
        line("front", crate::emblem::recipe(self.jersey.front), "on the coat's front: none, or one of A-Z 0-9 spade heart diamond club note fish bear deer penguin pine star");
        line("back", crate::emblem::recipe(self.jersey.back), "on the coat's back: the same choices");
        line("seed", self.seed.to_string(), "the scissors' wobble, blinks, hair sway");
        line("skin", color_word(self.skin), "");
        line("skin.tint", self.skin_tint.map_or("none".into(), |(h, s)| format!("{:.0} {:.2}", h.to_degrees().rem_euclid(360.0), s)), "a nudge: hue in degrees and strength 0 .. 1, or none");
        for (i, g) in ELF_GENES.iter().enumerate() {
            let v = self.genome.get_index(i);
            line(g.name, format!("{v:.3}"), &format!("{} .. {}  {}", g.lo, g.hi, g.note));
        }
        let fg = &self.face;
        line("face.eye_gap", format!("{:.3}", fg.eye_gap), "0.055 .. 0.085");
        line("face.eye_size", format!("{:.3}", fg.eye_size), "x typical");
        line("face.eye_tall", format!("{:.3}", fg.eye_tall), "round 1 .. oval 1.5");
        line("face.pupil", format!("{:.3}", fg.pupil), "x typical");
        line("face.brow", format!("{:.3}", fg.brow), "wispy .. bushy");
        line("face.mouth", format!("{:.3}", fg.mouth_w), "x typical width");
        line("face.nose", format!("{:.3}", fg.nose), "0 none .. 1.5");
        let h = &self.hair;
        let name_of_front = FRONTS.iter().find(|f| f.1 == h.front).map_or("bare", |f| f.0);
        let name_of_back = BACKS.iter().find(|b| b.1 == h.back).map_or("crop", |b| b.0);
        line("hair.front", name_of_front.into(), "bare fringe swoop curly_bangs side_locks kiss_curl");
        line("hair.back", name_of_back.into(), "bald crop bob long mop pigtails braid");
        line("hair.color", color_word(h.color), "");
        line("hair.length", format!("{:.3}", h.length), "0.15 .. 0.3 (long, pigtails, braid)");
        line("hair.volume", format!("{:.3}", h.volume), "0.015 .. 0.065");
        line("hair.curl", format!("{:.3}", h.curl), "0 straight .. 1 corkscrew");
        line("hair.part", format!("{:.3}", h.part), "-1 left .. 1 right");
        line("coat", self.outfit.coat.recipe(), "royal watch holly candy | gingham A B | dots A B | stripes A B [thin] | plain A");
        line("legs", self.outfit.legs.recipe(), "same kinds as the coat");
        line("hat", self.outfit.hat.recipe(), "same kinds as the coat");
        line("hat.under", match self.under_hat { Some(true) => "hair", Some(false) => "bald", None => "luck" }.into(), "under the hat: hair, bald, or luck (hair if it has any; a bald elf, half the time)");
        line("coat.trim", Trim::recipe(&self.outfit.coat_trim), "the cuffs' and hem's band: zigzag diamonds holly ivy + ground + ink, or none");
        line("hat.trim", Trim::recipe(&self.outfit.hat_trim), "the brim's band, the same kinds");
        let w = &self.wardrobe;
        line("scarf", w.scarf.as_ref().map_or("none".into(), |(c, _)| c.recipe()), "a cloth (as the coat) or none");
        if let Some((_, l)) = &w.scarf { line("scarf.length", format!("{l:.3}"), &format!("{SCARF_SHORT} .. {SCARF_LONG}  each tail, x height")); }
        line("mittens", w.mittens.as_ref().map_or("none".into(), |c| c.recipe()), "a cloth (as the coat) or none");
        line("colorblind", if self.outfit.colorblind { "yes".into() } else { "no".into() }, "just so you know");
        o
    }

    // roadmap: read a file over a starting elf. The seed line, if good, picks
    // which elf to start from (rolled from it), so a file holding only a seed
    // is a whole elf; then every other good line overrides one field. Lines
    // are independent: one bad line never spoils another. Unknown keys are
    // ignored (a later version's fields read harmlessly in an earlier one).
    pub fn parse(text: &str, fallback_seed: u64, variety: f32) -> ElfDesign {
        let lines: Vec<(&str, &str)> = text.trim_start_matches('\u{feff}').lines().filter_map(crate::pulp::seeds::split_line).collect();
        let seed = lines.iter().find(|l| l.0 == "seed").and_then(|l| l.1.parse::<u64>().ok()).unwrap_or(fallback_seed);
        let mut d = ElfDesign::roll(seed, variety);
        let num = |v: &str| v.parse::<f32>().ok().filter(|x| x.is_finite());
        for (k, v) in lines {
            match k {
                "name" => {} // read whole below: a name may hold a '#'

                "on" => d.on = !matches!(v.to_ascii_lowercase().as_str(), "no" | "off" | "false" | "0"),
                "front" => d.jersey.front = crate::emblem::from_recipe(v),
                // a back of two (written before the jersey had a front): split, the first to the front, unless a front is given too
                "back" => { let old = crate::emblem::from_old_back(v); if old.front.is_some() && d.jersey.front.is_none() { d.jersey = old; } else { d.jersey.back = crate::emblem::from_recipe(v); } }
                "hat.under" => d.under_hat = match v.to_ascii_lowercase().as_str() { "hair" => Some(true), "bald" => Some(false), _ => None },
                "safe" => d.safe = matches!(v.to_ascii_lowercase().as_str(), "yes" | "on" | "true" | "1"),
                "skin" => if let Some(c) = parse_color(v) { d.skin = c },
                "skin.tint" => {
                    let w: Vec<f32> = v.split_whitespace().filter_map(|x| x.parse().ok()).filter(|x: &f32| x.is_finite()).collect();
                    d.skin_tint = (w.len() == 2 && w[1] > 0.0).then(|| (w[0].to_radians(), w[1].clamp(0.0, 1.0)));
                }
                "face.eye_gap" => if let Some(x) = num(v) { d.face.eye_gap = x.clamp(0.05, 0.09) },
                "face.eye_size" => if let Some(x) = num(v) { d.face.eye_size = x.clamp(0.6, 1.5) },
                "face.eye_tall" => if let Some(x) = num(v) { d.face.eye_tall = x.clamp(0.8, 1.6) },
                "face.pupil" => if let Some(x) = num(v) { d.face.pupil = x.clamp(0.5, 1.6) },
                "face.brow" => if let Some(x) = num(v) { d.face.brow = x.clamp(0.3, 2.0) },
                "face.mouth" => if let Some(x) = num(v) { d.face.mouth_w = x.clamp(0.5, 1.5) },
                "face.nose" => if let Some(x) = num(v) { d.face.nose = x.clamp(0.0, 1.6) },
                "hair.front" => if let Some(f) = FRONTS.iter().find(|f| f.0 == v.to_ascii_lowercase()) { d.hair.front = f.1 },
                "hair.back" => if let Some(b) = BACKS.iter().find(|b| b.0 == v.to_ascii_lowercase()) { d.hair.back = b.1 },
                "hair.color" => if let Some(c) = parse_color(v) { d.hair.color = c },
                "hair.length" => if let Some(x) = num(v) { d.hair.length = x.clamp(0.1, 0.35) },
                "hair.volume" => if let Some(x) = num(v) { d.hair.volume = x.clamp(0.0, 0.08) },
                "hair.curl" => if let Some(x) = num(v) { d.hair.curl = x.clamp(0.0, 1.0) },
                "hair.part" => if let Some(x) = num(v) { d.hair.part = x.clamp(-1.0, 1.0) },
                "coat" => if let Some(c) = Cloth::from_recipe(v) { d.outfit.coat = c },
                "legs" => if let Some(c) = Cloth::from_recipe(v) { d.outfit.legs = c },
                "hat" => if let Some(c) = Cloth::from_recipe(v) { d.outfit.hat = c },
                // an older file's one "trim" bands everything, as it always did
                "trim" => if let Some(t) = Trim::from_recipe(v) { d.outfit.coat_trim = t; d.outfit.hat_trim = t },
                "coat.trim" => if let Some(t) = Trim::from_recipe(v) { d.outfit.coat_trim = t },
                "hat.trim" => if let Some(t) = Trim::from_recipe(v) { d.outfit.hat_trim = t },
                "scarf" if v.eq_ignore_ascii_case("none") => d.wardrobe.scarf = None,
                "scarf" => if let Some(c) = Cloth::from_recipe(v) {
                    let len = d.wardrobe.scarf.as_ref().map_or(0.3, |s| s.1);
                    d.wardrobe.scarf = Some((c, len));
                },
                "mittens" if v.eq_ignore_ascii_case("none") => d.wardrobe.mittens = None,
                "mittens" => if let Some(c) = Cloth::from_recipe(v) { d.wardrobe.mittens = Some(c) },
                "colorblind" => d.outfit.colorblind = matches!(v.to_ascii_lowercase().as_str(), "yes" | "on" | "true" | "1"),
                "scarf.length" => {} // after the scarf, below
                gene => if let (Some(i), Some(x)) = (ELF_GENES.iter().position(|g| g.name == gene), num(v)) { d.genome.set_index(i, x) },
            }
        }
        // a scarf's length, once the scarf itself is settled (lines come in any order)
        if let Some(x) = text.lines().filter_map(crate::pulp::seeds::split_line).find(|l| l.0 == "scarf.length").and_then(|l| num(l.1)) {
            if let Some(sc) = d.wardrobe.scarf.as_mut() { sc.1 = x.clamp(SCARF_SHORT, SCARF_LONG); }
        }
        // the name line is the user's own words in any script: everything after
        // its first '=', '#' included (render writes no note on it)
        let raw_name = text.lines().map(|l| l.trim_start_matches('\u{feff}')).find_map(|l| {
            let (k, v) = l.split_once('=')?;
            (k.trim() == "name").then(|| v.trim())
        });
        if let Some(n) = raw_name.filter(|n| !n.is_empty()) { d.name = n.chars().take(48).collect(); }
        d
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_elf_survives_being_written_down_and_read_back() {
        for seed in [1u64, 42, 9000, 123_456] {
            let d = ElfDesign::roll(seed, 1.5);
            let text = d.render(3);
            let back = ElfDesign::parse(&text, 777, 1.0);
            assert_eq!(back.name, d.name);
            assert_eq!(back.render(3), text, "a second write changes nothing");
            assert_eq!(back.hair.back, d.hair.back);
            assert_eq!(back.outfit.coat.recipe(), d.outfit.coat.recipe());
            assert_eq!(back.wardrobe.mittens.as_ref().map(|c| c.recipe()), d.wardrobe.mittens.as_ref().map(|c| c.recipe()));
            assert_eq!(back.wardrobe.scarf.as_ref().map(|c| c.0.recipe()), d.wardrobe.scarf.as_ref().map(|c| c.0.recipe()));
            for i in 0..ELF_GENES.len() { assert!((back.genome.get_index(i) - d.genome.get_index(i)).abs() < 1e-3); }
        }
    }

    #[test]
    fn bad_lines_keep_the_rolled_value_and_a_seed_alone_is_a_whole_elf() {
        let rolled = ElfDesign::roll(55, 1.0);
        let d = ElfDesign::parse("seed = 55\nheight = banana\nhair.back = dreadlocks\ncoat = velvet\nname = Pip Sparklebottom\ngirth = 9\n", 1, 1.0);
        assert_eq!(d.name, "Pip Sparklebottom");
        assert_eq!(d.genome.get(crate::genome::EG::Height), rolled.genome.get(crate::genome::EG::Height), "banana is not a height");
        assert_eq!(d.hair.back, rolled.hair.back);
        assert_eq!(d.outfit.coat.recipe(), rolled.outfit.coat.recipe());
        assert_eq!(d.genome.get(crate::genome::EG::Girth), 1.55, "out of range clamps");
        let alone = ElfDesign::parse("seed = 55\n", 1, 1.0);
        assert_eq!(alone.render(0), rolled.render(0));
    }

    #[test]
    fn scarves_and_mittens_can_be_written_in_or_out() {
        let d = ElfDesign::parse("seed = 4\nscarf.length = 0.4\nscarf = stripes cream red\nmittens = none\n", 1, 1.0);
        let (c, l) = d.wardrobe.scarf.as_ref().expect("a scarf");
        assert_eq!(c.recipe(), "stripes cream red");
        assert!((l - 0.4).abs() < 1e-6, "length applies whatever the line order");
        assert!(d.wardrobe.mittens.is_none());
        let p = d.puppet(Vec2::new(0.0, 4.0));
        assert!(p.worn.get(Place::Neck).is_some() && p.worn.get(Place::HandL).is_none() && p.worn.get(Place::HandR).is_none());
        assert_eq!(p.worn.get(Place::Neck).unwrap().owner, Owner(4));
    }

    #[test]
    fn an_old_single_trim_bands_everything_and_parted_bands_stay_parted() {
        let old = ElfDesign::parse("seed = 6\ntrim = holly cream red\n", 1, 1.0);
        let (c, h) = (Trim::recipe(&old.outfit.coat_trim), Trim::recipe(&old.outfit.hat_trim));
        assert!(c.starts_with("holly") && c == h, "an older file's one trim goes on cuffs and brim alike: {c} / {h}");
        let mut d = ElfDesign::roll(6, 1.0);
        d.outfit.hat_trim = Trim::from_recipe("diamonds snow green").unwrap();
        d.outfit.coat_trim = None;
        let back = ElfDesign::parse(&d.render(0), 1, 1.0);
        assert_eq!(Trim::recipe(&back.outfit.hat_trim), Trim::recipe(&d.outfit.hat_trim));
        assert!(back.outfit.coat_trim.is_none(), "bare cuffs under a banded hat survive the file");
        assert!(back.wardrobe.hat.is_none() && d.wardrobe.hat.is_none(), "a design keeps one hat: its outfit's");
        let p = back.puppet(Vec2::new(0.0, 4.0));
        assert_eq!(p.owns.as_ref().and_then(|(w, _)| w.hat.as_ref()).map(|c| c.recipe()), Some(back.outfit.hat.recipe()), "and wears it");
    }

    #[test]
    fn the_breeches_take_the_hat_s_texture_and_bands_go_on_bands() {
        let mut d = ElfDesign::parse("seed = 5\ncoat = royal\nlegs = plain black\nhat = gingham cream red\ncoat.trim = none\nhat.trim = holly cream red\nscarf = none\nmittens = plain green\n", 1, 1.0);
        assert!(d.take_fabric(Piece::Hat, Piece::Legs));
        assert_eq!(d.outfit.legs.recipe(), d.outfit.hat.recipe(), "the breeches are the hat's gingham now");
        assert!(!d.take_fabric(Piece::Hat, Piece::CoatBand), "cloth doesn't go on a band");
        assert!(!d.take_fabric(Piece::Coat, Piece::Scarf), "no scarf to take it");
        assert!(d.take_fabric(Piece::HatBand, Piece::CoatBand));
        assert_eq!(Trim::recipe(&d.outfit.coat_trim), Trim::recipe(&d.outfit.hat_trim), "the cuffs wear the brim's holly");
        assert!(d.take_fabric(Piece::Mittens, Piece::Hat));
        assert_eq!(d.outfit.hat.recipe(), "plain green");
    }

    #[test]
    fn a_tint_nudges_the_skin_keeps_its_lightness_and_survives_the_file() {
        let mut d = ElfDesign::roll(12, 1.0);
        assert_eq!(d.skin_shown(), d.skin, "no tint: the skin as chosen");
        d.skin_tint = Some((55f32.to_radians(), 0.8)); // toward orange
        let (a, b) = (crate::pulp::oklch::Lch::of(d.skin), crate::pulp::oklch::Lch::of(d.skin_shown()));
        assert!((a.l - b.l).abs() < 0.03, "lightness kept: {} vs {}", a.l, b.l);
        assert!(b.c > a.c, "more colourful toward the tint");
        assert!(d.skin_shown().iter().all(|x| *x <= 0.61 + 1e-4));
        let back = ElfDesign::parse(&d.render(0), 1, 1.0);
        let (h, s) = back.skin_tint.expect("kept");
        assert!((h.to_degrees() - 55.0).abs() < 1.0 && (s - 0.8).abs() < 0.01);
        assert!(ElfDesign::parse("seed = 1\nskin.tint = none\n", 1, 1.0).skin_tint.is_none());
    }

    #[test]
    fn grandma_stays_safe_through_her_file() {
        let mut d = ElfDesign::roll(7, 1.0);
        assert!(!d.safe, "elves aren't safe unless someone says so");
        d.safe = true;
        let back = ElfDesign::parse(&d.render(2), 99, 1.0);
        assert!(back.safe, "safe = yes survives the round trip");
        let text = d.render(2).replace("safe          = yes", "safe          = no");
        assert!(!ElfDesign::parse(&text, 99, 1.0).safe);
    }

    #[test]
    fn names_are_anyones_words_in_any_script() {
        for name in ["#1 Dad", "Elf #2", "Zoë Müller", "陈小明", "Søren 🎄", "Amélie = Rosa"] {
            let mut d = ElfDesign::roll(3, 1.0);
            d.name = name.to_string();
            let back = ElfDesign::parse(&d.render(0), 1, 1.0);
            assert_eq!(back.name, name);
        }
        let long: String = "🎄".repeat(60);
        assert_eq!(ElfDesign::parse(&format!("name = {long}\n"), 1, 1.0).name.chars().count(), 48, "characters, not bytes");
    }

    #[test]
    fn a_design_becomes_a_puppet_that_draws() {
        let d = ElfDesign::roll(8, 1.0);
        let mut p = d.puppet(Vec2::new(0.0, 4.0));
        p.step(0.1, 0.0);
        let mut g = crate::draw::VertexBuffers::new();
        p.draw(&mut g, &crate::camera::Camera::new(0.125, 0.62), 16.0 / 9.0);
        assert!(!g.indices.is_empty());
    }
}
