// livery — how the yards' animals and things are finished, part by part
// (session 4: "penguins that looked pink tux", "very custom white plaids on
// bears", "trees that had custom frosty shaders").
//
// Every species (penguins, reindeer, muskox, the fox, bears, pines, gift
// boxes) offers a short catalogue of parts. A part's FINISH is a cloth from
// the loom (any weave, inks, scale) with at most one EFFECT applied over it
// (frost, glitter, flock, metal leaf, ice, stained glass, hard candy) at a
// scale and strength. An edit is for the whole species: every reindeer,
// the aviator included. A part nobody has touched isn't stored at all and
// draws exactly as it always has, from its stock ink (or, for things rolled
// one by one, like a pine's green or a box's paper, from its own roll).
//
// The paint shop holds one livery per species and a generation count, so a
// drawing cache can tell when anything changed. Liveries are kept beside the
// cast as `livery_<species>.txt`, in the naughty list's `key = value` style,
// writing only what differs from stock.
//
// Mirroring: a part's pattern coordinates come from its own frame, before the
// actor is placed and flipped, so a deer running left wears its plaid flipped,
// like a paper cut-out turned over. No muskox is forced into a left-hand plaid.

#![allow(dead_code)] // the structs land before the drawing that reads them (session 4, step 1)

use crate::fabric::{Cloth, Spec, Weave};
use std::collections::BTreeMap;

/// The house ceiling on a paper colour's channels while the bulb is dim (OLED friendly).
pub const PAPER_CAP: f32 = 0.61;
/// How bright a glint may flash over that ceiling (glitter, metal leaf, ice, candy), as glitter always has.
pub const GLINT_CAP: f32 = 0.85;

// ---- effects ----

/// What can be applied over a part's cloth. Velvet and fur are parked: a paper
/// card has no surface direction for their sheen to follow (session 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Effect { Frost, Glitter, Flock, MetalLeaf, Ice, Iridescent, HardCandy }

/// The effects in the picker's order.
pub const EFFECTS: [Effect; 7] = [Effect::Frost, Effect::Glitter, Effect::Flock, Effect::MetalLeaf, Effect::Ice, Effect::Iridescent, Effect::HardCandy];

impl Effect {
    /// The shader's id (0 is reserved: no effect).
    pub fn id(self) -> u8 { EFFECTS.iter().position(|e| *e == self).unwrap_or(0) as u8 + 1 }
    pub fn from_id(id: u8) -> Option<Effect> { EFFECTS.get((id as usize).checked_sub(1)?).copied() }

    /// The word a livery file uses.
    pub fn word(self) -> &'static str {
        match self {
            Effect::Frost => "frost", Effect::Glitter => "glitter", Effect::Flock => "flock", Effect::MetalLeaf => "metal_leaf",
            Effect::Ice => "ice", Effect::Iridescent => "iridescent", Effect::HardCandy => "hard_candy",
        }
    }
    pub fn from_word(w: &str) -> Option<Effect> {
        let w = w.trim().to_ascii_lowercase();
        if w == "stained_glass" { return Some(Effect::Iridescent); } // (Dustan's saves from before 12-07: stained glass gave its place to iridescence)
        EFFECTS.iter().copied().find(|e| e.word() == w)
    }

    /// The shader's pattern for its sheet (draw::pattern::FX_*), or None for one not drawn yet.
    pub fn pattern(self) -> Option<u32> {
        use crate::draw::pattern as p;
        Some(match self {
            Effect::Frost => p::FX_FROST, Effect::Glitter => p::FX_GLITTER, Effect::Flock => p::FX_FLOCK, Effect::MetalLeaf => p::FX_LEAF,
            Effect::Ice => p::FX_ICE, Effect::Iridescent => p::FX_IRID, Effect::HardCandy => p::FX_CANDY,
        })
    }

    // roadmap: the sheet's two inks (rgba, before haze): its ground and the
    // ink its pattern leads to. `base` is the part's own colour, which most
    // effects take theirs from (no colour is off limits: a purple part's
    // metal leaf is purple mylar). Highlights may reach GLINT_CAP; nothing
    // else passes the paper cap.
    //   frost: its pale blue-white, clear to opaque (only the specks show);
    //   glitter: the part's colour lifted toward white, clear to opaque;
    //   flock: the part's colour in shadow, clear to most of the way (a soft nap);
    //   metal leaf: the part's colour deep, to the part's colour bright: the
    //     leaf covers the part (its seams the deep);
    //   ice: a faint blue glaze over everything, to near-white cracks and sheen;
    //   iridescent: the part's colour lifted, clear to most of the way; the
    //     shader tints the ink through a thin film's colours (draw::film) up
    //     close, and lets it settle to this plain sheen far off;
    //   hard candy: a white gloss, clear to opaque.
    pub fn inks(self, base: [f32; 3]) -> ([f32; 4], [f32; 4]) {
        const RIME: [f32; 3] = [0.56, 0.59, 0.61];
        let lift = |t: f32| base.map(|c| (c + (GLINT_CAP - c) * t).min(GLINT_CAP));
        let rgba = |c: [f32; 3], a: f32| [c[0], c[1], c[2], a];
        match self {
            Effect::Frost => (rgba(RIME, 0.0), rgba(RIME, 1.0)),
            Effect::Glitter => { let l = lift(0.55); (rgba(l, 0.0), rgba(l, 1.0)) }
            Effect::Flock => { let d = base.map(|c| c * 0.5); (rgba(d, 0.0), rgba(d, 0.8)) }
            Effect::MetalLeaf => (rgba(base.map(|c| c * 0.45), 1.0), rgba(base.map(|c| (c * 1.3 + 0.12).min(0.8)), 1.0)),
            Effect::Ice => (rgba([0.40, 0.50, 0.58], 0.22), rgba([0.74, 0.80, 0.84], 0.9)),
            Effect::Iridescent => { let l = lift(0.35); (rgba(l, 0.0), rgba(l, 0.6)) }
            Effect::HardCandy => (rgba([0.82, 0.84, 0.85], 0.0), rgba([0.82, 0.84, 0.85], 1.0)),
        }
    }

    /// Whether its highlights may flash past the paper cap (up to GLINT_CAP) while the bulb is dim.
    pub fn glints(self) -> bool { matches!(self, Effect::Glitter | Effect::MetalLeaf | Effect::Ice | Effect::HardCandy | Effect::Iridescent) }

    /// Whether it changes from moment to moment (sparkles, a travelling highlight). These must fade to their
    /// average as the actor gets small on screen, or a far one turns into crawling sub-pixel noise.
    pub fn moves(self) -> bool { matches!(self, Effect::Glitter | Effect::Ice | Effect::HardCandy | Effect::MetalLeaf | Effect::Iridescent) }
}

/// An effect over a part's cloth: which, how big its features are, and how strongly it shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Overlay { pub effect: Effect, pub scale: f32, pub strength: f32 }

/// An effect's scale range, around 1 (its natural size on a part an elf's height tall).
pub const FX_SCALE_MIN: f32 = 0.25;
pub const FX_SCALE_MAX: f32 = 4.0;

impl Overlay {
    pub fn new(effect: Effect) -> Overlay { Overlay { effect, scale: 1.0, strength: 1.0 } }

    /// Held to its ranges (and finite): what a file or a slider may hand us.
    pub fn sane(self) -> Overlay {
        let fin = |x: f32, d: f32| if x.is_finite() { x } else { d };
        Overlay { effect: self.effect, scale: fin(self.scale, 1.0).clamp(FX_SCALE_MIN, FX_SCALE_MAX), strength: fin(self.strength, 1.0).clamp(0.0, 1.0) }
    }
}

// roadmap: the vertex's `fx` word, four bytes, low first: the effect's id
// (0 none), its scale as a step on a log ladder from FX_SCALE_MIN to
// FX_SCALE_MAX (equal ratios per step, so a slider feels even; 1 sits
// mid-ladder: step k is MIN * (MAX/MIN)^(k/255)), its strength in 255ths,
// and a spare byte (drawing uses it for a PART TAG: part_tag; pack_fx leaves
// it 0). Packing then unpacking lands on
// the nearest step, and packing that again is exact, so nothing drifts.
pub fn pack_fx(o: Option<Overlay>) -> u32 {
    let Some(o) = o.map(Overlay::sane) else { return 0 };
    let ladder = (FX_SCALE_MAX / FX_SCALE_MIN).ln();
    let step = ((o.scale / FX_SCALE_MIN).ln() / ladder * 255.0).round() as u32;
    let strength = (o.strength * 255.0).round() as u32;
    o.effect.id() as u32 | (step.min(255) << 8) | (strength.min(255) << 16)
}

/// The fx word's top byte: which part of its species a vertex belongs to (the part's index + 1; 0 none).
/// Kit stamps it on every part's fill, so the tuner can tell which part a click landed on. The shader
/// reads only the low three bytes.
pub fn part_tag(fx: u32, k: u8) -> u32 { (fx & 0x00FF_FFFF) | ((k as u32 + 1) << 24) }
/// The part index a vertex was tagged with, if any.
pub fn tagged(fx: u32) -> Option<u8> { ((fx >> 24) as u8).checked_sub(1) }

pub fn unpack_fx(fx: u32) -> Option<Overlay> {
    let effect = Effect::from_id((fx & 255) as u8)?;
    let ladder = (FX_SCALE_MAX / FX_SCALE_MIN).ln();
    let scale = FX_SCALE_MIN * (ladder * ((fx >> 8) & 255) as f32 / 255.0).exp();
    Some(Overlay { effect, scale, strength: ((fx >> 16) & 255) as f32 / 255.0 })
}

// ---- a part's finish ----

/// How one part is finished: a cloth from the loom, and at most one effect over it.
#[derive(Clone, Debug)]
pub struct Finish {
    pub cloth: Cloth,
    pub over: Option<Overlay>,
    pub tint: Option<(f32, f32)>, // for a part each one keeps its own colour of (baubles): a nudge (hue rad, strength) on every one
}

impl Finish {
    /// A plain cloth of one ink and no effect: how every part looks out of the box.
    pub fn plain(ink: [f32; 3]) -> Finish { Finish { cloth: Cloth::plain(ink), over: None, tint: None } }

    pub fn with(cloth: Cloth, over: Option<Overlay>) -> Finish { Finish { cloth, over: over.map(Overlay::sane), tint: None } }

    /// A part's own colour as this finish shows it: tinted, if it tints (a bauble as its elf chose it, nudged).
    pub fn shown(&self, own: [f32; 3]) -> [f32; 3] {
        match self.tint { Some((h, s)) => crate::pulp::oklch::tinted(own, h, s), None => own }
    }

    /// Its ground ink: what a part drawn flat (too small, or not yet taught its uvs) shows.
    pub fn ground(&self) -> [f32; 3] { self.cloth.spec.inks.first().copied().unwrap_or(self.cloth.base) }

    /// A plain finish of exactly this ink and no effect (the stock look, for a part with one).
    pub fn is_plain(&self, ink: [f32; 3]) -> bool { self.over.is_none() && self.cloth.spec.weave == Weave::Plain && self.ground() == ink }

    // roadmap: the recipe line: the cloth's own recipe (the loom's, as the
    // cast files write it); if it tints, " ~ " and the tint's hue (degrees)
    // and strength; then, if there's an effect, " + " and its word with only
    // what differs from home: scale=, strength=.
    /// "plain 0.580,0.290,0.260 + frost scale=1.50", "holly + glitter", "plain 0.300,0.300,0.300 ~ 330 0.60 + glitter"...
    pub fn recipe(&self) -> String {
        let mut out = self.cloth.recipe();
        if let Some((h, s)) = self.tint { out.push_str(&format!(" ~ {:.0} {:.2}", h.to_degrees().rem_euclid(360.0), s)); }
        if let Some(o) = self.over {
            out.push_str(" + ");
            out.push_str(o.effect.word());
            if (o.scale - 1.0).abs() > 0.005 { out.push_str(&format!(" scale={:.2}", o.scale)); }
            if (o.strength - 1.0).abs() > 0.005 { out.push_str(&format!(" strength={:.2}", o.strength)); }
        }
        out
    }

    // roadmap: split at the first " + ": the left is a cloth recipe (the
    // loom's reader); the right, if any, an effect word then key=value pairs.
    // A cloth that can't be read sinks the line (None: the caller keeps
    // stock); an unknown effect only loses the effect; an unreadable value
    // keeps its home.
    pub fn from_recipe(r: &str) -> Option<Finish> {
        let (cloth, fx) = match r.split_once(" + ") { Some((c, f)) => (c, Some(f)), None => (r, None) };
        let (cloth, tint) = match cloth.split_once(" ~ ") { Some((c, t)) => (c, Some(t)), None => (cloth, None) };
        let tint = tint.and_then(|t| {
            let w: Vec<f32> = t.split_whitespace().filter_map(|x| x.parse().ok()).collect();
            (w.len() == 2 && w[1] > 0.0 && w.iter().all(|x| x.is_finite())).then(|| (w[0].to_radians().rem_euclid(std::f32::consts::TAU), w[1].clamp(0.0, 1.0)))
        });
        let cloth = Cloth::from_recipe(cloth.trim())?;
        let over = fx.and_then(|f| {
            let mut w = f.split_whitespace();
            let mut o = Overlay::new(Effect::from_word(w.next()?)?);
            for kv in w {
                let Some((k, v)) = kv.split_once('=') else { continue };
                let Ok(x) = v.parse::<f32>() else { continue };
                match k.to_ascii_lowercase().as_str() { "scale" => o.scale = x, "strength" => o.strength = x, _ => {} }
            }
            Some(o.sane())
        });
        Some(Finish { cloth, over, tint })
    }

    /// The loom's spec underneath (for the tuner's dial, wheel and lanes).
    pub fn spec(&self) -> &Spec { &self.cloth.spec }
}

// ---- species and their parts ----

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Species { Penguin, Reindeer, Muskox, Fox, Bear, Pine, GiftBox, Den }

pub const SPECIES: [Species; 8] = [Species::Penguin, Species::Reindeer, Species::Muskox, Species::Fox, Species::Bear, Species::Pine, Species::GiftBox, Species::Den];

/// Where a part's look comes from until someone finishes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stock {
    Ink([f32; 3]), // one colour, the same on every one (today's constant)
    Rolled,        // each one rolls its own (a pine's green, a box's paper): a finish pins them all alike
    Own,           // each one keeps its own (a bauble, as its elf chose it): a finish only tints them and adds an effect
}

/// What the tuner offers for a part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Takes {
    Cloth, // any weave, inks and effect
    Ink,   // a colour and an effect, no weave: too small to carry a pattern (a nose, a stud)
    Tint,  // a tint on each one's own colour, and an effect (the tuner's tint disc, not the loom)
}

/// One part in a species' catalogue.
#[derive(Clone, Copy, Debug)]
pub struct PartDef { pub word: &'static str, pub stock: Stock, pub takes: Takes }

/// A part of some species, as the paint shop files it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Part { pub species: Species, pub k: u8 }

impl Part {
    pub fn def(self) -> &'static PartDef { &self.species.parts()[self.k as usize] }
}

// One enum per species (so drawing code reads `PenguinPart::Cheek`), its
// catalogue in the same order, and its conversion to a Part, from one list.
macro_rules! parts {
    ($species:ident, $name:ident { $($v:ident = $word:literal, $stock:expr, $takes:ident;)* }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[repr(u8)]
        pub enum $name { $($v),* }
        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$v),*];
            const DEFS: &'static [PartDef] = &[$(PartDef { word: $word, stock: $stock, takes: Takes::$takes }),*];
        }
        impl From<$name> for Part { fn from(p: $name) -> Part { Part { species: Species::$species, k: p as u8 } } }
    };
}

use Stock::{Ink, Own, Rolled};

// The stock inks are each file's constants today (penguin.rs, deer.rs, guests.rs, bear.rs, pine.rs, giftbox.rs);
// once a species draws through the paint shop, its constants go and these are the only copy.
parts!(Penguin, PenguinPart {
    Tux = "tux", Ink([0.03, 0.035, 0.05]), Cloth;        // back, head and tail
    Flippers = "flippers", Ink([0.03, 0.035, 0.05]), Cloth;
    Belly = "belly", Ink([0.52, 0.53, 0.56]), Cloth;
    Cheeks = "cheeks", Ink([0.58, 0.42, 0.06]), Cloth;   // the gold patches
    Beak = "beak", Ink([0.56, 0.26, 0.04]), Ink;
    Feet = "feet", Ink([0.55, 0.28, 0.05]), Cloth;
    Studs = "studs", Ink([0.58, 0.42, 0.12]), Ink;       // the brass at the flippers' roots
});
parts!(Reindeer, ReindeerPart {
    Coat = "coat", Ink([0.34, 0.22, 0.13]), Cloth;
    Ruff = "ruff", Ink([0.56, 0.52, 0.44]), Cloth;       // the pale neck ruff, belly and rump
    Beam = "beam", Ink([0.54, 0.47, 0.34]), Cloth;       // the antlers' main beams
    BrowTines = "brow_tines", Ink([0.54, 0.47, 0.34]), Cloth; // the low pair reaching forward
    Tines = "tines", Ink([0.54, 0.47, 0.34]), Cloth;     // every other tine, however many a deer has
    Hooves = "hooves", Ink([0.08, 0.06, 0.05]), Ink;
    Nose = "nose", Ink([0.16, 0.09, 0.06]), Ink;         // before the soot
    Lenses = "lenses", Ink([0.5, 0.08, 0.06]), Ink;      // the aviator's goggles: two baubles...
    Strap = "strap", Ink([0.58, 0.45, 0.12]), Ink;       // ...and the gold that bridges them
});
parts!(Muskox, MuskoxPart {
    Coat = "coat", Ink([0.12, 0.08, 0.06]), Cloth;
    Skirt = "skirt", Ink([0.09, 0.06, 0.045]), Cloth;    // the long fringe to the snow
    Saddle = "saddle", Ink([0.46, 0.39, 0.29]), Cloth;
    Socks = "socks", Ink([0.50, 0.46, 0.38]), Cloth;
    Horns = "horns", Ink([0.50, 0.47, 0.42]), Cloth;
    Muzzle = "muzzle", Ink([0.30, 0.25, 0.21]), Ink;
});
parts!(Fox, FoxPart {
    Coat = "coat", Ink([0.60, 0.60, 0.61]), Cloth;
    Shade = "shade", Ink([0.50, 0.51, 0.55]), Cloth;     // the far legs and the coat's shadowed side
    Nose = "nose", Ink([0.03, 0.03, 0.03]), Ink;
});
// a bear's pads stay its own (pink, blue or black, on purpose: don't ask, don't tell), so they aren't here
parts!(Bear, BearPart {
    Fur = "fur", Ink([0.57, 0.55, 0.47]), Cloth;
    InnerEars = "inner_ears", Ink([0.36, 0.31, 0.28]), Ink;
    Nose = "nose", Ink([0.03, 0.03, 0.04]), Ink;
    Claws = "claws", Ink([0.2, 0.18, 0.16]), Ink;
});
parts!(Pine, PinePart {
    Needles = "needles", Rolled, Cloth;                  // each tree rolls one of four greens
    Snow = "snow", Ink([0.40, 0.44, 0.50]), Cloth;       // the white fringe along each tier
    Hoarfrost = "hoarfrost", Ink([0.54, 0.59, 0.61]), Ink; // polar frost's ink, printed on the needles
    Trunk = "trunk", Ink([0.13, 0.075, 0.04]), Cloth;
    Baubles = "baubles", Own, Tint;                      // each as its elf chose it; a tint nudges them all (session 4)
});
parts!(GiftBox, GiftBoxPart {
    Paper = "paper", Rolled, Cloth;                      // white card, kraft or off-white, box by box
    Print = "print", Rolled, Cloth;                      // the band and logo, box by box
});
// the bears' den (bear::draw_den): its snow a shade apart from the land's, on purpose (Dustan: "I like that look",
// but not everyone will). Its mouth paints too: a bear going in fades by going see-through, not by going dark
parts!(Den, DenPart {
    Dome = "dome", Ink([0.55, 0.56, 0.58]), Cloth;       // the dome, its lump and its shaded side
    Overhang = "overhang", Ink([0.55, 0.56, 0.58]), Cloth; // the lip of snow over the mouth
    Mouth = "mouth", Ink([0.015, 0.016, 0.035]), Cloth;
    Drift = "drift", Ink([0.55, 0.56, 0.58]), Cloth;     // the drift at its foot
});

impl Species {
    pub fn parts(self) -> &'static [PartDef] {
        match self {
            Species::Penguin => PenguinPart::DEFS, Species::Reindeer => ReindeerPart::DEFS, Species::Muskox => MuskoxPart::DEFS,
            Species::Fox => FoxPart::DEFS, Species::Bear => BearPart::DEFS, Species::Pine => PinePart::DEFS, Species::GiftBox => GiftBoxPart::DEFS, Species::Den => DenPart::DEFS,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Species::Penguin => "penguin", Species::Reindeer => "reindeer", Species::Muskox => "muskox", Species::Fox => "fox",
            Species::Bear => "bear", Species::Pine => "pine", Species::GiftBox => "gift_box", Species::Den => "den",
        }
    }

    /// Whether its drawing goes through the paint shop yet (labelled part by part, so the tuner can show and
    /// tag its parts). Species join as they're converted; until then the picker only flashes them.
    pub fn tunable(self) -> bool { true } // every species, since session 4 (kept for the next one added)

    /// Its livery's file, beside the cast's elves.
    pub fn file_name(self) -> String { format!("livery_{}.txt", self.word()) }

    pub fn part(self, word: &str) -> Option<Part> {
        let w = word.trim().to_ascii_lowercase();
        self.parts().iter().position(|d| d.word == w).map(|k| Part { species: self, k: k as u8 })
    }
}

// ---- a species' livery ----

/// One species' look: only the parts someone has finished.
#[derive(Clone, Debug)]
pub struct Livery { pub species: Species, parts: BTreeMap<u8, Finish> }

impl Livery {
    pub fn stock(species: Species) -> Livery { Livery { species, parts: BTreeMap::new() } }

    pub fn get(&self, part: Part) -> Option<&Finish> {
        if part.species != self.species { return None; }
        self.parts.get(&part.k)
    }

    // roadmap: finishing a part with exactly its stock ink (plain, no
    // effect) is the same as never touching it, so it's forgotten: the file
    // stays short and "is it edited?" has one answer. Returns whether
    // anything changed.
    pub fn set(&mut self, part: Part, f: Finish) -> bool {
        if part.species != self.species || part.k as usize >= self.species.parts().len() { return false; }
        let back_to_stock = match part.def().stock {
            Stock::Ink(ink) => f.is_plain(ink),
            Stock::Own => f.tint.is_none() && f.over.is_none(), // each one as it was, nothing on it
            Stock::Rolled => false,
        };
        if back_to_stock { return self.parts.remove(&part.k).is_some(); }
        let same = self.parts.get(&part.k).is_some_and(|old| old.recipe() == f.recipe());
        if !same { self.parts.insert(part.k, f); }
        !same
    }

    pub fn clear(&mut self, part: Part) -> bool { part.species == self.species && self.parts.remove(&part.k).is_some() }

    pub fn is_stock(&self) -> bool { self.parts.is_empty() }

    /// The file's text: a header, then one `part = finish` line per finished part, in catalogue order.
    pub fn text(&self) -> String {
        let mut out = format!("# tinsel: how every {} is finished; delete a line to put that part back as it was\n", self.species.word());
        for (k, f) in &self.parts {
            out.push_str(&format!("{} = {}\n", self.species.parts()[*k as usize].word, f.recipe()));
        }
        out
    }

    // roadmap: read a livery file: each `part = finish   # note` line that
    // names a known part and holds a readable finish sets it; every other
    // line (blank, a comment, a typo, an unknown part) costs only itself.
    // A byte-order mark is shrugged off, as the cast's reader does.
    pub fn read(species: Species, text: &str) -> Livery {
        let mut l = Livery::stock(species);
        for line in text.trim_start_matches('\u{feff}').lines() {
            let line = line.split('#').next().unwrap_or("");
            let Some((k, v)) = line.split_once('=') else { continue };
            let (Some(part), Some(f)) = (species.part(k), Finish::from_recipe(v.trim())) else { continue };
            l.set(part, f);
        }
        l
    }
}

// ---- the paint shop: every species' livery ----

/// Every species' livery, and a count that moves whenever any of them changes.
#[derive(Clone, Debug)]
pub struct PaintShop { liveries: Vec<Livery>, pub gen: u64 }

impl Default for PaintShop { fn default() -> PaintShop { PaintShop::stock() } }

impl PaintShop {
    pub fn stock() -> PaintShop { PaintShop { liveries: SPECIES.iter().map(|s| Livery::stock(*s)).collect(), gen: 0 } }

    /// One shared stock shop, for drawing that hasn't been handed the real one (snow folk, aurora ghosts,
    /// species not yet drawn through the shop).
    pub fn stock_ref() -> &'static PaintShop {
        static STOCK: std::sync::OnceLock<PaintShop> = std::sync::OnceLock::new();
        STOCK.get_or_init(PaintShop::stock)
    }

    pub fn livery(&self, s: Species) -> &Livery { &self.liveries[s as usize] }

    /// The finish on a part, if anyone has finished it (None: draw as always).
    pub fn get(&self, part: impl Into<Part>) -> Option<&Finish> {
        let p = part.into();
        self.liveries[p.species as usize].get(p)
    }

    /// The ink a part draws flat with: its finish's ground, else its stock, else the one it rolled.
    pub fn ink(&self, part: impl Into<Part>, rolled: [f32; 3]) -> [f32; 3] {
        let p = part.into();
        match (self.get(p), p.def().stock) {
            (Some(f), Stock::Own) => f.shown(rolled), // its own colour (handed in as `rolled`), tinted
            (Some(f), _) => f.ground(),
            (None, Stock::Ink(c)) => c,
            (None, Stock::Rolled | Stock::Own) => rolled,
        }
    }

    pub fn set(&mut self, part: impl Into<Part>, f: Finish) -> bool {
        let p = part.into();
        let moved = self.liveries[p.species as usize].set(p, f);
        if moved { self.gen += 1; }
        moved
    }

    pub fn clear(&mut self, part: impl Into<Part>) -> bool {
        let p = part.into();
        let moved = self.liveries[p.species as usize].clear(p);
        if moved { self.gen += 1; }
        moved
    }

    /// A whole species' livery put in place (read from its file).
    pub fn put(&mut self, l: Livery) {
        let i = l.species as usize;
        self.liveries[i] = l;
        self.gen += 1;
    }

    /// Read every species' file in a folder; a missing or unreadable one leaves that species stock.
    pub fn load(dir: &std::path::Path) -> PaintShop {
        let mut shop = PaintShop::stock();
        for s in SPECIES {
            if let Ok(t) = std::fs::read_to_string(dir.join(s.file_name())) { shop.liveries[s as usize] = Livery::read(s, &t); }
        }
        shop
    }

    /// Write one species' file (or remove it once the species is all stock again, so the folder holds only edits).
    pub fn save(&self, dir: &std::path::Path, s: Species) -> std::io::Result<()> {
        let path = dir.join(s.file_name());
        let l = self.livery(s);
        if l.is_stock() {
            match std::fs::remove_file(&path) { Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e), _ => Ok(()) }
        } else {
            std::fs::create_dir_all(dir)?;
            std::fs::write(path, l.text())
        }
    }
}

/// The paint-by-numbers check, shared by every species' tests (session 4: "I don't want a pose to get
/// confused about what color it should be").
#[cfg(test)]
pub(crate) mod numbers {
    use super::*;
    use crate::draw::{GpuVertex, VertexBuffers};

    /// A livery with every part of a species in its own loud colour (round the hue circle), none a stock ink.
    pub fn loud(s: Species) -> PaintShop {
        let mut shop = PaintShop::stock();
        let n = s.parts().len();
        for k in 0..n {
            let hue = k as f32 / n as f32 * std::f32::consts::TAU;
            let c = [0.3 + 0.28 * hue.cos(), 0.3 + 0.28 * (hue + 2.1).cos(), 0.3 + 0.28 * (hue + 4.2).cos()];
            let p = Part { species: s, k: k as u8 };
            let f = match p.def().stock { Stock::Own => Finish { tint: Some((hue, 1.0)), ..Finish::plain(c) }, _ => Finish::plain(c) };
            shop.set(p, f);
        }
        shop
    }

    // roadmap: each pose drawn twice, stock and loud: the same geometry,
    // vertex for vertex. A vertex that changed was a part's (and which part
    // shows by its loud colour at some shade); one that didn't must not be
    // coloured like any part's stock ink at any shade, or a part was drawn
    // with a bare constant. Every part must show in some pose. Colours are
    // compared as exact products (Kit::col multiplies), to half a percent:
    // a near-black ink rim and a near-black tux differ by more than that.
    pub fn check(s: Species, poses: &[(String, &dyn Fn(&mut VertexBuffers<GpuVertex, u32>, &PaintShop))]) { check_with(s, poses, &[]) }

    /// As `check`, with the pools a species' rolled parts roll from (a pine's greens, a box's papers and prints):
    /// those mustn't survive the loud livery either.
    pub fn check_with(s: Species, poses: &[(String, &dyn Fn(&mut VertexBuffers<GpuVertex, u32>, &PaintShop))], rolls: &[[f32; 3]]) {
        let loud = loud(s);
        let stocks: Vec<[f32; 3]> = s.parts().iter().filter_map(|d| match d.stock { Stock::Ink(c) => Some(c), _ => None }).chain(rolls.iter().copied()).collect();
        // (`slack`: how far off a channel may be at that shade: none to speak of for a vertex's own colour, a couple
        // of 255ths for its second colour, the print's ink, which is packed to 8 bits)
        let like = |c: [f32; 4], s: [f32; 3], slack: f32| { let k = c[2] / s[2].max(1e-6); k > 0.3 && (0..3).all(|i| (c[i] - s[i] * k).abs() <= 0.005 * s[i] * k + slack) };
        let alt = |v: &GpuVertex| std::array::from_fn::<f32, 4, _>(|i| ((v.alt >> (8 * i)) & 255) as f32 / 255.0);
        let mut seen = std::collections::HashSet::new();
        for (name, draw) in poses {
            let (mut a, mut b) = (VertexBuffers::new(), VertexBuffers::new());
            draw(&mut a, PaintShop::stock_ref());
            draw(&mut b, &loud);
            assert_eq!(a.vertices.len(), b.vertices.len(), "{s:?} {name}: the same geometry either way");
            for (va, vb) in a.vertices.iter().zip(&b.vertices) {
                for k in 0..s.parts().len() as u8 {
                    let ink = loud.ink(Part { species: s, k }, [0.0; 3]);
                    if (va.color != vb.color && like(vb.color, ink, 1e-5)) || (va.alt != vb.alt && vb.alt != 0 && like(alt(vb), ink, 2.5 / 255.0)) { seen.insert(k); }
                    // a part each keeps its own colour of has no one loud ink: it's seen where its tagged vertices changed
                    if va.color != vb.color && tagged(vb.fx) == Some(k) && (Part { species: s, k }).def().stock == Stock::Own { seen.insert(k); }
                }
                for st in &stocks {
                    if va.color == vb.color { assert!(!like(va.color, *st, 1e-5), "{s:?} {name}: a vertex still in a stock part ink {st:?}, drawn without its part"); }
                    if va.alt == vb.alt && va.alt != 0 { assert!(!like(alt(va), *st, 2.5 / 255.0), "{s:?} {name}: a print still in a stock part ink {st:?}, drawn without its part"); }
                }
            }
        }
        for (k, d) in s.parts().iter().enumerate() { assert!(seen.contains(&(k as u8)), "{s:?}: {} shows in no pose", d.word); }
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::fabric::{Spec, Weave};

    const PINK: [f32; 3] = [0.58, 0.29, 0.36];
    const ROSE: [f32; 3] = [0.45, 0.12, 0.22];

    fn pink_tux() -> Finish {
        Finish::with(Cloth::from_spec(Spec::new(Weave::Gingham, &[PINK, ROSE])), Some(Overlay { effect: Effect::Frost, scale: 1.5, strength: 0.8 }))
    }

    #[test]
    fn every_catalogue_is_in_step_with_its_enum_and_under_the_cap() {
        let lens = [PenguinPart::ALL.len(), ReindeerPart::ALL.len(), MuskoxPart::ALL.len(), FoxPart::ALL.len(), BearPart::ALL.len(), PinePart::ALL.len(), GiftBoxPart::ALL.len()];
        for (s, n) in SPECIES.iter().zip(lens) {
            assert_eq!(s.parts().len(), n, "{s:?}");
            let mut words: Vec<_> = s.parts().iter().map(|d| d.word).collect();
            words.sort();
            words.dedup();
            assert_eq!(words.len(), n, "{s:?}: part words are unique");
            for d in s.parts() {
                if let Stock::Ink(c) = d.stock { assert!(c.iter().all(|x| *x <= PAPER_CAP), "{s:?} {}", d.word); }
                assert_eq!(s.part(d.word).map(|p| p.def().word), Some(d.word));
            }
        }
        assert_eq!(Part::from(ReindeerPart::Lenses).def().word, "lenses");
    }

    #[test]
    fn the_fx_word_round_trips_onto_its_ladder_and_then_exactly() {
        assert_eq!(pack_fx(None), 0);
        assert_eq!(unpack_fx(0), None);
        for e in EFFECTS {
            for (scale, strength) in [(1.0, 1.0), (0.25, 0.0), (4.0, 0.5), (1.7, 0.33), (99.0, -3.0), (f32::NAN, f32::INFINITY)] {
                let w = pack_fx(Some(Overlay { effect: e, scale, strength }));
                let back = unpack_fx(w).unwrap();
                assert_eq!(back.effect, e);
                let want = Overlay { effect: e, scale, strength }.sane();
                assert!((back.scale / want.scale).ln().abs() < 0.006, "{e:?} {scale}: {} vs {}", back.scale, want.scale);
                assert!((back.strength - want.strength).abs() <= 0.5 / 255.0 + 1e-6);
                assert_eq!(pack_fx(Some(back)), w, "a second trip is exact");
                assert_eq!(w >> 24, 0, "pack_fx leaves the tag byte alone");
                let t = part_tag(w, 6);
                assert_eq!((tagged(t), unpack_fx(t)), (Some(6), unpack_fx(w)), "a tag rides along without touching the effect");
            }
        }
    }

    #[test]
    fn finishes_round_trip_through_their_recipes() {
        for f in [pink_tux(), Finish::plain(PINK), Finish::with(crate::fabric::holly_plaid(), Some(Overlay::new(Effect::Glitter))),
                  Finish::with(crate::fabric::candy_plaid(), Some(Overlay { effect: Effect::HardCandy, scale: 0.5, strength: 1.0 }))] {
            let r = f.recipe();
            let g = Finish::from_recipe(&r).unwrap_or_else(|| panic!("{r}"));
            assert_eq!(g.recipe(), r);
            assert_eq!(g.over, f.over);
        }
        assert_eq!(Finish::with(crate::fabric::holly_plaid(), Some(Overlay::new(Effect::Glitter))).recipe(), "holly + glitter", "home values aren't written");
    }

    #[test]
    fn bad_recipes_cost_only_what_they_must() {
        assert!(Finish::from_recipe("velour pink").is_none(), "an unknown cloth sinks the line");
        let f = Finish::from_recipe("plain red + velvet scale=2").unwrap();
        assert!(f.over.is_none(), "a parked or unknown effect is dropped, the cloth kept");
        let g = Finish::from_recipe("plain red + ice scale=lots strength=9").unwrap();
        assert_eq!(g.over, Some(Overlay { effect: Effect::Ice, scale: 1.0, strength: 1.0 }), "unreadable values stay home; wild ones clamp");
    }

    #[test]
    fn a_finish_back_at_stock_is_forgotten_and_counts_as_a_change_once() {
        let mut shop = PaintShop::stock();
        assert_eq!(shop.ink(PenguinPart::Tux, [0.0; 3]), [0.03, 0.035, 0.05]);
        assert!(shop.set(PenguinPart::Tux, pink_tux()));
        assert_eq!(shop.gen, 1);
        assert!(!shop.set(PenguinPart::Tux, pink_tux()), "the same again moves nothing");
        assert_eq!(shop.gen, 1);
        assert_eq!(shop.ink(PenguinPart::Tux, [0.0; 3]), PINK);
        assert!(shop.get(PenguinPart::Belly).is_none());
        assert!(shop.set(PenguinPart::Tux, Finish::plain([0.03, 0.035, 0.05])), "back to stock is a change...");
        assert!(shop.livery(Species::Penguin).is_stock(), "...and leaves nothing stored");
        assert_eq!(shop.gen, 2);
    }

    #[test]
    fn baubles_keep_their_own_colours_and_a_tint_only_nudges_them() {
        let mut shop = PaintShop::stock();
        let (red, gold) = ([0.5, 0.06, 0.05], [0.58, 0.42, 0.1]);
        assert_eq!(shop.ink(PinePart::Baubles, red), red, "untouched: as its elf chose it");
        let pink = Finish { tint: Some((350f32.to_radians(), 0.7)), ..Finish::plain([0.3; 3]) };
        assert!(shop.set(PinePart::Baubles, pink.clone()));
        let (a, b) = (shop.ink(PinePart::Baubles, red), shop.ink(PinePart::Baubles, gold));
        assert_ne!(a, b, "tinted, still each its own: not every bauble pink");
        // its own lightness kept, where the paper's ceiling allows: a mid gold keeps it; a bright one, tinted, can
        // push a channel past 0.61 and is brought down under it like a tinted skin
        let mid = [0.3, 0.21, 0.05];
        let (la, lb) = (crate::pulp::oklch::Lch::of(mid).l, crate::pulp::oklch::Lch::of(shop.ink(PinePart::Baubles, mid)).l);
        assert!((la - lb).abs() < 0.02, "its own lightness kept: {la} vs {lb}");
        assert!(b.iter().all(|x| *x <= 0.61 + 1e-6), "under the ceiling: {b:?}");
        // its file line keeps the tint (and an effect beside it)
        let mut g = pink.clone();
        g.over = Some(Overlay::new(Effect::Glitter));
        let back = Finish::from_recipe(&g.recipe()).unwrap();
        assert_eq!(back.recipe(), g.recipe());
        let (h, s) = back.tint.unwrap();
        assert!((h.to_degrees() - 350.0).abs() < 0.6 && (s - 0.7).abs() < 0.006, "{}", g.recipe());
        // nothing on them: back to stock, forgotten
        assert!(shop.set(PinePart::Baubles, Finish::plain([0.3; 3])));
        assert!(shop.livery(Species::Pine).is_stock());
    }

    #[test]
    fn rolled_parts_keep_their_own_roll_until_finished() {
        let mut shop = PaintShop::stock();
        let kraft = [0.5, 0.4, 0.27];
        assert_eq!(shop.ink(GiftBoxPart::Paper, kraft), kraft);
        shop.set(GiftBoxPart::Paper, Finish::plain(PINK));
        assert_eq!(shop.ink(GiftBoxPart::Paper, kraft), PINK, "a finish pins every box alike");
        assert!(shop.get(GiftBoxPart::Paper).is_some(), "a rolled part has no stock ink to fall back to, so even plain is kept");
    }

    #[test]
    fn a_livery_file_reads_back_what_it_wrote_and_shrugs_off_junk() {
        let mut l = Livery::stock(Species::Reindeer);
        l.set(ReindeerPart::Tines.into(), pink_tux());
        l.set(ReindeerPart::Coat.into(), Finish::with(crate::fabric::royal(), None));
        let t = l.text();
        let back = Livery::read(Species::Reindeer, &format!("\u{feff}{t}\nwings = plain red\nbeam = velour\n# a note\nnose\n"));
        assert_eq!(back.text(), t);
        assert!(back.get(ReindeerPart::Beam.into()).is_none());
        assert!(back.get(Part::from(PenguinPart::Tux)).is_none(), "another species' part is never this livery's");
    }

    #[test]
    fn the_shop_saves_only_what_was_edited_and_loads_it_again() {
        let dir = std::env::temp_dir().join(format!("tinsel_livery_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut shop = PaintShop::stock();
        shop.set(PinePart::Snow, pink_tux());
        for s in SPECIES { shop.save(&dir, s).unwrap(); }
        let files: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        assert_eq!(files, vec!["livery_pine.txt".to_string()]);
        let again = PaintShop::load(&dir);
        assert_eq!(again.get(PinePart::Snow).map(|f| f.recipe()), Some(pink_tux().recipe()));
        shop.clear(PinePart::Snow);
        shop.save(&dir, Species::Pine).unwrap();
        assert!(!dir.join("livery_pine.txt").exists(), "all stock again: the file goes");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn glints_and_movers_are_the_ones_we_said() {
        assert!(!Effect::Frost.glints() && !Effect::Flock.glints() ); // (iridescence glints: it took stained glass's place)
        assert!(Effect::MetalLeaf.glints() && Effect::Ice.glints() && Effect::HardCandy.glints() && Effect::Glitter.glints());
        assert!(EFFECTS.iter().all(|e| !e.moves() || e.glints()), "anything that moves catches light, so it fades the far way");
        for e in EFFECTS { assert_eq!(Effect::from_word(e.word()), Some(e)); assert_eq!(Effect::from_id(e.id()), Some(e)); }
    }
}
