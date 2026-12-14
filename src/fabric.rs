// fabric — the cloth elves are cut from: weaves (plain, stripes, gingham,
// dots, tartans) laid over whole cards, and trims (zigzag, diamonds, holly,
// ivy) along hems, cuffs and the hat brim. Every weave is drawn in the card's
// own frame, so cloth moves, bends and foreshortens with the card it's on.
//
// The shader paints two colours a pass, so a tartan is a base colour plus
// passes of transparent bands: each colour of the sett crosses the card both
// ways at partial strength, and where its bands cross they double up, which
// is what makes a plaid read as a plaid. A faint twill over the top gives the
// weave its diagonal grain (it eases to a tint once it's finer than a pixel).

#![allow(dead_code)]

use crate::draw::pattern::{self, code};
use crate::sim::{Rng, Vec2};

// ---- the Christmas palette (linear; nothing over the house limit)
pub const RED: [f32; 3] = [0.50, 0.03, 0.04];
pub const DEEP_RED: [f32; 3] = [0.28, 0.02, 0.03];
pub const GREEN: [f32; 3] = [0.03, 0.25, 0.07];
pub const DARK_GREEN: [f32; 3] = [0.01, 0.10, 0.04];
pub const NAVY: [f32; 3] = [0.02, 0.04, 0.16];
pub const GOLD: [f32; 3] = [0.55, 0.40, 0.06];
pub const CREAM: [f32; 3] = [0.52, 0.49, 0.40];
pub const SNOW: [f32; 3] = [0.56, 0.57, 0.58];
pub const BLACK: [f32; 3] = [0.02, 0.02, 0.025];
pub const BERRY: [f32; 3] = [0.52, 0.02, 0.05];

/// The palette's names, for hand-written recipes (any colour can also be
/// written as r,g,b).
pub const NAMED: [(&str, [f32; 3]); 10] = [
    ("red", RED), ("deep_red", DEEP_RED), ("green", GREEN), ("dark_green", DARK_GREEN), ("navy", NAVY),
    ("gold", GOLD), ("cream", CREAM), ("snow", SNOW), ("black", BLACK), ("berry", BERRY),
];

/// A colour as a recipe word: its palette name, or r,g,b.
pub fn color_word(c: [f32; 3]) -> String {
    NAMED.iter().find(|n| n.1 == c).map(|n| n.0.to_string())
        .unwrap_or_else(|| format!("{:.3},{:.3},{:.3}", c[0], c[1], c[2]))
}

/// A recipe word back to a colour: a palette name, or r,g,b (each clamped
/// under the house limit). None if it's neither.
pub fn parse_color(w: &str) -> Option<[f32; 3]> {
    let w = w.trim().to_ascii_lowercase();
    if let Some(n) = NAMED.iter().find(|n| n.0 == w) { return Some(n.1); }
    let v: Vec<f32> = w.split(',').filter_map(|x| x.trim().parse::<f32>().ok()).collect();
    if v.len() == 3 && v.iter().all(|x| x.is_finite()) { Some([v[0].clamp(0.0, 0.6), v[1].clamp(0.0, 0.6), v[2].clamp(0.0, 0.6)]) } else { None }
}

/// The colour-blind dresser's eye: reds and greens trade places.
pub fn red_green_swap(c: [f32; 3]) -> [f32; 3] {
    if c == RED { GREEN } else if c == GREEN { RED } else if c == DEEP_RED { DARK_GREEN } else if c == DARK_GREEN { DEEP_RED } else { c }
}

/// One pass of pattern over a card: a shader code, its ink (with strength
/// as alpha), how many card units one repeat spans, and where it starts.
#[derive(Clone, Copy, Debug)]
pub struct Layer { pub code: u32, pub ink: [f32; 4], pub period: f32, pub offset: [f32; 2], pub rot: [f32; 2] } // rot: the cloth's turn (cos, sin)

/// A cloth's passes for one draw (Cloth::passes): the one woven pass, or its layers; no allocation either way (Gemini's review, 12-14).
pub enum Passes<'a> { Woven([Layer; 1]), Layered(&'a [Layer]) }
impl std::ops::Deref for Passes<'_> {
    type Target = [Layer];
    fn deref(&self) -> &[Layer] { match self { Passes::Woven(a) => a, Passes::Layered(s) => s } }
}
impl<'b> IntoIterator for &'b Passes<'_> {
    type Item = &'b Layer;
    type IntoIter = std::slice::Iter<'b, Layer>;
    fn into_iter(self) -> Self::IntoIter { self.iter() }
}

impl Layer {
    // roadmap: the ground and ink a pass is drawn with, through the caller's
    // light `f` (every caller's is affine: the colour times a shade, plus
    // some haze). A layer of its own: f of its ink, clear ground, its alpha
    // times `fade`. A woven cloth (pattern::CLOTH): the light itself, as two
    // colours it lit: black in the ground (h = f(black)), a grey in the ink
    // (f(grey), at mill::grey_of: the cloth's mean brightness), the fade in
    // the ink's alpha. Both are colours, so what
    // lights vertices after drawing (light::apply: the moon, the aurora's
    // wash; a burn barrel's glow) lights them as it lights any other, and the
    // shader reads the light back per channel: m = (f(grey) - h) / grey, each
    // band ink * m + h (mill::weave). (12-14: the first weave kept m as a
    // number in the ground's alpha; the aurora's wash lit h but not m, and
    // tartans glowed under it. Grey, not white: the house's 0.61 cap would
    // clip white.)
    /// (ground, ink) for drawing this pass.
    pub fn inks(&self, f: impl Fn([f32; 3]) -> [f32; 3], fade: f32) -> ([f32; 4], [f32; 4]) {
        if self.code & 31 == pattern::CLOTH {
            let (h, g) = (f([0.0; 3]), f([self.ink[0]; 3])); // (a woven pass's ink holds its grey: Cloth::passes)
            ([h[0], h[1], h[2], 0.0], [g[0], g[1], g[2], fade])
        } else {
            let c = f([self.ink[0], self.ink[1], self.ink[2]]);
            ([c[0], c[1], c[2], 0.0], [c[0], c[1], c[2], self.ink[3] * fade])
        }
    }
}

/// The kinds of weave the designer's dial offers (a tartan is one of the
/// Christmas setts: its bands' geometry; the colours are anyone's).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weave { Plain, Stripes, Gingham, Dots, Windowpane, Tattersall, Tartan(Sett) }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sett { Royal, Watch, Holly, Candy }

/// The dial's stops, in order.
pub const WEAVES: [Weave; 10] = [Weave::Plain, Weave::Stripes, Weave::Gingham, Weave::Dots, Weave::Windowpane, Weave::Tattersall,
    Weave::Tartan(Sett::Royal), Weave::Tartan(Sett::Watch), Weave::Tartan(Sett::Holly), Weave::Tartan(Sett::Candy)];

impl Sett {
    // the setts' bands: (width, position) as shares of the sett, and its size;
    // their stock colours are the sett's inks after the base
    fn geometry(self) -> (&'static [(f32, f32)], f32) {
        match self {
            Sett::Royal => (&[(0.22, 0.2), (0.10, 0.45), (0.025, 0.62), (0.025, 0.85)], 0.16),
            Sett::Watch => (&[(0.35, 0.3), (0.14, 0.75), (0.03, 0.05)], 0.16),
            Sett::Holly => (&[(0.22, 0.3), (0.03, 0.62), (0.12, 0.85)], 0.15),
            Sett::Candy => (&[(0.28, 0.3), (0.08, 0.7), (0.04, 0.9)], 0.14),
        }
    }
    fn stock(self) -> Vec<[f32; 3]> {
        match self {
            Sett::Royal => vec![RED, NAVY, GREEN, GOLD, CREAM],
            Sett::Watch => vec![NAVY, DARK_GREEN, BLACK, GREEN],
            Sett::Holly => vec![GREEN, RED, CREAM, DARK_GREEN],
            Sett::Candy => vec![CREAM, RED, GREEN, RED],
        }
    }
    fn name(self) -> &'static str { match self { Sett::Royal => "royal", Sett::Watch => "watch", Sett::Holly => "holly", Sett::Candy => "candy" } }
}

impl Weave {
    pub fn name(self) -> &'static str {
        match self { Weave::Plain => "plain", Weave::Stripes => "stripes", Weave::Gingham => "gingham", Weave::Dots => "dots", Weave::Windowpane => "windowpane", Weave::Tattersall => "tattersall", Weave::Tartan(s) => s.name() }
    }
    /// How many colours it's dyed with (the base first).
    pub fn inks(self) -> usize { match self { Weave::Plain => 1, Weave::Tattersall => 3, Weave::Tartan(s) => 1 + s.geometry().0.len(), _ => 2 } }
    /// Its line width as a share of a repeat, where it has one the shader uses (stripes, windowpane).
    pub fn default_width(self) -> f32 { match self { Weave::Windowpane => 0.12, Weave::Tattersall => 0.09, _ => 0.5 } }
    pub fn has_width(self) -> bool { matches!(self, Weave::Stripes | Weave::Windowpane | Weave::Tattersall) }
    pub fn has_dir(self) -> bool { matches!(self, Weave::Stripes) }
    fn period(self) -> f32 {
        match self { Weave::Plain | Weave::Stripes => 0.05, Weave::Gingham => 0.07, Weave::Dots => 0.06, Weave::Windowpane => 0.09, Weave::Tattersall => 0.10, Weave::Tartan(s) => s.geometry().1 }
    }
    fn from_name(w: &str) -> Option<Weave> {
        WEAVES.iter().copied().find(|k| k.name() == w)
    }
}

/// A cloth as the designer edits it, and as its recipe writes it: the weave,
/// its colours (base first), a scale on the weave's own repeat, a line width
/// (stripes, windowpane) and a stripe direction.
#[derive(Clone, Debug, PartialEq)]
pub struct Spec { pub weave: Weave, pub inks: Vec<[f32; 3]>, pub scale: f32, pub width: f32, pub dir: u32, pub turn: f32 } // turn: degrees

/// The turns a cloth may be cut at, in degrees (user, session 4): every 15 degrees, plus a few just off the
/// square (5, 85, 95, 175) for the look of a hand-cut cloth. A turn spins the whole pattern on the card. A
/// half turn keeps a twill's hand (a turn is no mirror) but runs an uneven sett's stripes in reverse order:
/// "an upside-down left-pointing plaid", as Dustan put it, so 180 is a cloth of its own, not 0 again.
pub const TURNS: [f32; 17] = [0.0, 5.0, 15.0, 30.0, 45.0, 60.0, 75.0, 85.0, 90.0, 95.0, 105.0, 120.0, 135.0, 150.0, 165.0, 175.0, 180.0];

/// The stop nearest a turn (degrees).
pub fn snap_turn(t: f32) -> f32 {
    let t = if t.is_finite() { t } else { 0.0 };
    TURNS.iter().copied().min_by(|a, b| (a - t).abs().total_cmp(&(b - t).abs())).unwrap_or(0.0)
}

pub const SCALE_MIN: f32 = 0.5;
pub const SCALE_MAX: f32 = 2.2;

impl Spec {
    /// A weave with its stock look: these colours (padded from cream and red, or the sett's own), home scale and width.
    pub fn new(weave: Weave, inks: &[[f32; 3]]) -> Spec {
        let mut v: Vec<[f32; 3]> = inks.iter().copied().take(weave.inks()).collect();
        let pad: Vec<[f32; 3]> = match weave { Weave::Tartan(s) => s.stock(), _ => vec![CREAM, RED, GREEN] };
        while v.len() < weave.inks() { v.push(pad[v.len() % pad.len()]); }
        Spec { weave, inks: v, scale: 1.0, width: weave.default_width(), dir: pattern::ACROSS_V, turn: 0.0 }
    }

    /// The same colours (as many as fit) in another weave, its own home width.
    pub fn rewoven(&self, weave: Weave) -> Spec {
        let mut s = match weave { Weave::Tartan(t) if !matches!(self.weave, Weave::Tartan(_)) => {
            // into a tartan from a plain weave: its base and ink take the sett's two broadest places, the rest stock
            let mut inks = t.stock();
            for (k, c) in self.inks.iter().take(2).enumerate() { inks[k] = *c; }
            Spec::new(weave, &inks)
        }
        _ => Spec::new(weave, &self.inks) };
        s.scale = self.scale;
        s
    }
}

/// A weave: a base colour and the passes laid over it.
#[derive(Clone, Debug)]
pub struct Cloth { pub base: [f32; 3], pub layers: Vec<Layer>, pub name: &'static str, pub colors: Vec<[f32; 3]>, pub spec: Spec, pub mill_key: u64 } // colors: what it's dyed with, for coordinating; mill_key: its passes' hash (mill.rs)

fn ink(c: [f32; 3], a: f32) -> [f32; 4] { [c[0], c[1], c[2], a] }

impl Cloth {
    // roadmap: a cloth from its spec. Each weave is passes over the base:
    // stripes one pass (width, direction); gingham one checked pass; dots
    // one; windowpane two thin stripe passes, across u and across v;
    // tattersall (the horse-blanket check, session 3) a windowpane in each
    // of its two line colours, the second shifted half a repeat, so the
    // colours take turns both ways; a
    // tartan two passes per band at partial strength (0.6), so a crossing
    // shows at about 0.85 and a single band at 0.6, the plaid, then a twill
    // of dark diagonal grain at low strength over the top. The repeat is the
    // weave's own times the scale. Its colours for coordinating: the base
    // and inks, but a tartan's thin lines (under 0.08 of the sett) don't count.
    /// Weave the cloth a spec describes.
    pub fn from_spec(mut spec: Spec) -> Cloth {
        // snapped to hundredths: a file keeps two decimals, so what's worn is what's written
        let snap = |x: f32| (x * 100.0).round() / 100.0;
        spec.scale = snap(spec.scale.clamp(SCALE_MIN, SCALE_MAX));
        spec.width = snap(spec.width.clamp(0.05, 0.9));
        spec.turn = snap_turn(spec.turn);
        let p = spec.weave.period() * spec.scale;
        let base = spec.inks[0];
        let rot = [spec.turn.to_radians().cos(), spec.turn.to_radians().sin()];
        let rot = if spec.turn == 0.0 { [1.0, 0.0] } else { rot }; // exactly: an unturned cloth's uvs are as they always were
        let one = |id: u32, w: f32, dir: u32, a: f32| Layer { code: code(id, w, dir), ink: ink(spec.inks[1], a), period: p, offset: [0.0; 2], rot };
        let mut colors = vec![base];
        let layers = match spec.weave {
            Weave::Plain => Vec::new(),
            Weave::Stripes => vec![one(pattern::STRIPES, spec.width, spec.dir, 1.0)],
            Weave::Gingham => vec![one(pattern::GINGHAM, 0.5, 0, 0.9)],
            Weave::Dots => vec![one(pattern::DOTS, 0.5, 0, 1.0)],
            Weave::Windowpane => vec![one(pattern::STRIPES, spec.width, pattern::GRID, 1.0)], // (both sets of lines in one pass: one layer, not two)
            Weave::Tattersall => {
                colors.push(spec.inks[2]);
                let mut l = Vec::new();
                for (c, off) in [(spec.inks[1], 0.0), (spec.inks[2], 0.5)] { // (each colour's grid one pass; the second on top, as before)
                    l.push(Layer { code: code(pattern::STRIPES, spec.width, pattern::GRID), ink: ink(c, 1.0), period: p, offset: [off, off], rot });
                }
                l
            }
            Weave::Tartan(s) => {
                let mut l = Vec::new();
                for (k, &(width, at)) in s.geometry().0.iter().enumerate() {
                    let c = spec.inks[k + 1];
                    for dir in [pattern::ACROSS_U, pattern::ACROSS_V] {
                        // a band centred at `at` of the sett: the stripe pattern is centred on 0.5, so shift by 0.5 - at
                        let off = 0.5 - at;
                        let offset = if dir == pattern::ACROSS_U { [off, 0.0] } else { [0.0, off] };
                        l.push(Layer { code: code(pattern::STRIPES, width, dir), ink: ink(c, 0.6), period: p, offset, rot });
                    }
                    if width >= 0.08 && !colors.contains(&c) { colors.push(c); }
                }
                l.push(Layer { code: code(pattern::STRIPES, 0.5, pattern::TWILL), ink: ink(BLACK, 0.12), period: p * 0.08, offset: [0.0; 2], rot });
                l
            }
        };
        if !matches!(spec.weave, Weave::Plain | Weave::Tartan(_)) { colors.push(spec.inks[1]); }
        let mill_key = {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            for l in &layers { (l.code, l.ink.map(f32::to_bits), l.period.to_bits(), l.offset.map(f32::to_bits)).hash(&mut h); }
            h.finish()
        };
        Cloth { base, layers, name: spec.weave.name(), colors, spec, mill_key }
    }

    /// The passes to draw: one, woven by the mill (pattern::CLOTH), where it can; else the layers as they are.
    pub fn passes(&self) -> Passes<'_> {
        match crate::mill::row(self.mill_key, &self.layers) {
            Some(r) => Passes::Woven([Layer { code: pattern::CLOTH | ((r as u32) << 8), ink: [crate::mill::grey_of(&self.layers); 4], period: self.layers[0].period, offset: [0.0; 2], rot: self.layers[0].rot }]),
            None => Passes::Layered(&self.layers),
        }
    }

    pub fn plain(base: [f32; 3]) -> Cloth { Cloth::from_spec(Spec::new(Weave::Plain, &[base])) }

    pub fn stripes(base: [f32; 3], line: [f32; 3], dir: u32, width: f32, period: f32) -> Cloth {
        Cloth::from_spec(Spec { scale: period / Weave::Stripes.period(), width, dir, ..Spec::new(Weave::Stripes, &[base, line]) })
    }

    pub fn gingham(base: [f32; 3], check: [f32; 3], period: f32) -> Cloth {
        Cloth::from_spec(Spec { scale: period / Weave::Gingham.period(), ..Spec::new(Weave::Gingham, &[base, check]) })
    }

    pub fn dots(base: [f32; 3], dot: [f32; 3], period: f32) -> Cloth {
        Cloth::from_spec(Spec { scale: period / Weave::Dots.period(), ..Spec::new(Weave::Dots, &[base, dot]) })
    }

    // roadmap: the recipe line: the weave's name, its colours (a tartan in
    // its stock colours writes none: "royal"), then only what differs from
    // home: scale=, width=, dir= (u, v or twill). So every cloth an older
    // file could hold writes the same line it always did.
    /// The cloth as a recipe line: "royal", "gingham cream red", "stripes navy cream scale=1.20 width=0.30"...
    pub fn recipe(&self) -> String {
        let s = &self.spec;
        let mut out = s.weave.name().to_string();
        let stock = match s.weave { Weave::Tartan(t) => s.inks == t.stock(), _ => false };
        if !stock { for c in &s.inks { out.push(' '); out.push_str(&color_word(*c)); } }
        if (s.scale - 1.0).abs() > 0.005 { out.push_str(&format!(" scale={:.2}", s.scale)); }
        if s.weave.has_width() && (s.width - s.weave.default_width()).abs() > 0.005 { out.push_str(&format!(" width={:.2}", s.width)); }
        if s.weave.has_dir() && s.dir != pattern::ACROSS_V {
            out.push_str(if s.dir == pattern::ACROSS_U { " dir=u" } else { " dir=twill" });
        }
        if s.weave != Weave::Plain && s.turn != 0.0 { out.push_str(&format!(" turn={}", s.turn as i32)); }
        out
    }

    // roadmap: read a recipe: the first word names the weave (or a tartan's
    // sett), then its colours (names or r,g,b) until the first key=value;
    // then scale=, width=, dir=. A tartan with no colours (or too few) takes
    // its stock ones; any other weave needs all of its own. An older file's
    // "stripes A B thin" is a 0.3 width. None if it can't be made sense of
    // (the caller keeps what it had).
    pub fn from_recipe(r: &str) -> Option<Cloth> {
        let w: Vec<&str> = r.split_whitespace().collect();
        let weave = Weave::from_name(&w.first()?.to_ascii_lowercase())?;
        let mut inks = Vec::new();
        let mut spec_keys = Vec::new();
        let mut thin = false;
        for t in &w[1..] {
            if t.eq_ignore_ascii_case("thin") { thin = true; }
            else if t.contains('=') { spec_keys.push(*t); }
            else { inks.push(parse_color(t)?); }
        }
        if let Weave::Tartan(s) = weave {
            if inks.len() < weave.inks() { let stock = s.stock(); inks.extend(stock[inks.len()..].iter().copied()); }
        }
        if inks.len() < weave.inks() { return None; }
        let mut spec = Spec::new(weave, &inks);
        if thin { spec.width = 0.3; }
        for kv in spec_keys {
            let (k, v) = kv.split_once('=')?;
            match k.to_ascii_lowercase().as_str() {
                "scale" => if let Ok(x) = v.parse::<f32>() { if x.is_finite() { spec.scale = x.clamp(SCALE_MIN, SCALE_MAX) } },
                "width" => if let Ok(x) = v.parse::<f32>() { if x.is_finite() { spec.width = x.clamp(0.05, 0.9) } },
                "dir" => spec.dir = match v.to_ascii_lowercase().as_str() { "u" => pattern::ACROSS_U, "twill" => pattern::TWILL, _ => pattern::ACROSS_V },
                "turn" => if let Ok(x) = v.parse::<f32>() { spec.turn = snap_turn(x) },
                _ => {}
            }
        }
        Some(Cloth::from_spec(spec))
    }

    /// The pattern coordinates of a point on the card (card units) for one layer.
    // roadmap: the point turned by the cloth's turn (about the card's own
    // origin), then counted in repeats from the layer's offset. Every pattern
    // coordinate in Tinsel comes through here, so a turned cloth is turned on
    // elves, animals, barrels and swatches alike.
    pub fn uv(l: &Layer, p: Vec2) -> [f32; 2] {
        let [c, s] = l.rot;
        let q = Vec2::new(p.x * c - p.y * s, p.x * s + p.y * c);
        [q.x / l.period + l.offset[0], q.y / l.period + l.offset[1]]
    }
}

/// The Christmas setts.
pub fn royal() -> Cloth { Cloth::from_spec(Spec::new(Weave::Tartan(Sett::Royal), &Sett::Royal.stock())) }
pub fn watch() -> Cloth { Cloth::from_spec(Spec::new(Weave::Tartan(Sett::Watch), &Sett::Watch.stock())) }
pub fn holly_plaid() -> Cloth { Cloth::from_spec(Spec::new(Weave::Tartan(Sett::Holly), &Sett::Holly.stock())) }
pub fn candy_plaid() -> Cloth { Cloth::from_spec(Spec::new(Weave::Tartan(Sett::Candy), &Sett::Candy.stock())) }

/// What a trim band shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motif { Zigzag, Diamonds, Holly, Ivy }

#[derive(Clone, Copy, Debug)]
pub struct Trim { pub motif: Motif, pub ground: [f32; 3], pub ink: [f32; 3], pub depth: f32 }

impl Trim {
    pub fn recipe(t: &Option<Trim>) -> String {
        match t {
            None => "none".into(),
            Some(t) => format!("{} {} {}", match t.motif { Motif::Zigzag => "zigzag", Motif::Diamonds => "diamonds", Motif::Holly => "holly", Motif::Ivy => "ivy" },
                               color_word(t.ground), color_word(t.ink)),
        }
    }
    /// Some(None) for "none", Some(Some(trim)) for a good recipe, None if unreadable.
    pub fn from_recipe(r: &str) -> Option<Option<Trim>> {
        let w: Vec<&str> = r.split_whitespace().collect();
        let motif = match w.first()?.to_ascii_lowercase().as_str() {
            "none" => return Some(None),
            "zigzag" => Motif::Zigzag, "diamonds" => Motif::Diamonds, "holly" => Motif::Holly, "ivy" => Motif::Ivy,
            _ => return None,
        };
        Some(Some(Trim { motif, ground: parse_color(w.get(1)?)?, ink: parse_color(w.get(2)?)?, depth: 0.035 }))
    }
}

/// A piece of what an elf wears that the designer can pick up and drop on
/// another: a garment's cloth, or a band. Cloth goes on cloth, band on band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece { Coat, Legs, Hat, Scarf, Mittens, CoatBand, HatBand }

impl Piece {
    pub fn is_band(self) -> bool { matches!(self, Piece::CoatBand | Piece::HatBand) }
}

/// A whole outfit: coat (chest, arms, hips), legs, hat, and each trimmed
/// garment's own band (user, session 3: the hat's band may differ from the
/// cuffs, and either can be dragged onto the other in the designer).
#[derive(Clone, Debug)]
pub struct Outfit { pub coat: Cloth, pub legs: Cloth, pub hat: Cloth, pub coat_trim: Option<Trim>, pub hat_trim: Option<Trim>, pub colorblind: bool }

impl Outfit {
    // roadmap: roll an outfit (user, session 2: shirt and pants needn't
    // match but should coordinate). The coat is the loudest choice, ten
    // even ways: four tartans, gingham (two in five of those a buffalo check:
    // big red and black), dots, stripes, windowpane (session 3: it never
    // rolled at all), tattersall (cream or snow, two of the Christmas colours
    // taking turns), plain. Everything else draws on the coat's
    // own colours. Stockings, out of ten: 3 striped on snow, 1 dotted on snow
    // (session 3), 3 plain, 2 deepened, 1 black (session 3: black pants were
    // two in five once near-blacks were counted; deepening now stops at 80%
    // and leaves an already-dark colour be). The hat is plain in one of them; the trim's ink one of them on cream or snow. Except the
    // colour-blind elf (one in COLORBLIND), who dresses with red and green
    // swapped: the stockings and hat clash with the coat, confidently.
    pub fn roll(seed: u64) -> Outfit {
        const COLORBLIND: f32 = 1.0 / 3.0;
        let mut r = Rng::new(seed ^ 0xFAB_121C);
        let pick = |r: &mut Rng, n: usize| ((r.unit() * n as f32) as usize).min(n - 1);
        let solid = [RED, GREEN, NAVY, DEEP_RED, GOLD, DARK_GREEN];
        let coat = match pick(&mut r, 10) {
            0 => royal(), 1 => watch(), 2 => holly_plaid(), 3 => candy_plaid(),
            4 if r.unit() < 0.4 => Cloth::from_spec(Spec { scale: 1.25, ..Spec::new(Weave::Gingham, &[RED, BLACK]) }), // buffalo
            4 => Cloth::gingham(if r.unit() < 0.5 { CREAM } else { SNOW }, if r.unit() < 0.5 { RED } else { GREEN }, 0.07),
            8 => {
                let lines = [[RED, GREEN], [RED, NAVY], [GREEN, GOLD], [NAVY, RED]][pick(&mut r, 4)];
                Cloth::from_spec(Spec::new(Weave::Tattersall, &[if r.unit() < 0.5 { CREAM } else { SNOW }, lines[0], lines[1]]))
            }
            5 => Cloth::dots(solid[pick(&mut r, 6)], SNOW, 0.06),
            6 => Cloth::stripes(solid[pick(&mut r, 6)], CREAM, pattern::ACROSS_V, 0.3, 0.06),
            7 => { // a solid ground with thin lines in cream or gold (gold on the darker grounds)
                let ground = solid[pick(&mut r, 6)];
                let line = if r.unit() < 0.5 { CREAM } else { GOLD };
                Cloth::from_spec(Spec::new(Weave::Windowpane, &[ground, line]))
            }
            _ => Cloth::plain(solid[pick(&mut r, 6)]),
        };
        let colorblind = r.unit() < COLORBLIND;
        let swap = |c: [f32; 3]| if colorblind { red_green_swap(c) } else { c };
        // the coat's own colours, light neutrals left out (they make poor stockings and hats)
        let mut own: Vec<[f32; 3]> = coat.colors.iter().copied().filter(|c| *c != CREAM && *c != SNOW).collect();
        if own.is_empty() { own.push(RED); }
        let from_coat = |r: &mut Rng| swap(own[pick(r, own.len())]);
        let deepen = |c: [f32; 3]| if c[0].max(c[1]).max(c[2]) < 0.2 { c } else { [c[0] * 0.8, c[1] * 0.8, c[2] * 0.8] };
        let legs = match pick(&mut r, 10) {
            0..=2 => Cloth::stripes(SNOW, from_coat(&mut r), pattern::ACROSS_V, 0.5, 0.05),
            3 => Cloth::dots(SNOW, from_coat(&mut r), 0.05),
            4..=5 => Cloth::plain(deepen(from_coat(&mut r))),
            6 => Cloth::plain(BLACK),
            _ => Cloth::plain(from_coat(&mut r)),
        };
        let hat = Cloth::plain(from_coat(&mut r));
        let trim = if r.unit() < 0.67 {
            let motif = [Motif::Zigzag, Motif::Diamonds, Motif::Holly, Motif::Ivy][pick(&mut r, 4)];
            let ground = if r.unit() < 0.5 { CREAM } else { SNOW };
            Some(Trim { motif, ground, ink: from_coat(&mut r), depth: 0.035 })
        } else { None };
        Outfit { coat, legs, hat, coat_trim: trim, hat_trim: trim, colorblind } // rolled as a set; the designer can part them
    }

    /// The cloth a card is cut from (None: the card shows its own paint, as the head does).
    pub fn cloth(&self, card: u8) -> Option<&Cloth> {
        use crate::pantin::*;
        match card {
            CHEST | ARM_L | ARM_R | HIPS => Some(&self.coat),
            LEG_L | LEG_R => Some(&self.legs),
            HAT | TIP => Some(&self.hat),
            _ => None,
        }
    }

    /// Which end of a card is trimmed: Some(true) the far end (cuffs, the
    /// coat's hem on the hips), Some(false) the brad end (the hat's brim).
    pub fn trimmed_end(&self, card: u8) -> Option<bool> {
        use crate::pantin::*;
        self.trim_of(card)?;
        match card { ARM_L | ARM_R | HIPS => Some(true), HAT => Some(false), _ => None }
    }

    /// The band on a card: the coat's on the cuffs and hem, the hat's on its brim.
    pub fn trim_of(&self, card: u8) -> Option<Trim> {
        use crate::pantin::*;
        match card { ARM_L | ARM_R | HIPS => self.coat_trim, HAT => self.hat_trim, _ => None }
    }
}

/// One motif shape for a trim, in trim coordinates: x along the band, y
/// across it (0..1), centred on 0. Returns (outline, colour).
pub fn motif_shapes(m: Motif, ink: [f32; 3]) -> Vec<(Vec<Vec2>, [f32; 3])> {
    let leaf = |cx: f32, cy: f32, len: f32, wid: f32, ang: f32, spikes: usize| -> Vec<Vec2> {
        // a leaf: an almond whose edge dips between `spikes` points (holly) or none (ivy-ish)
        let n = 24;
        (0..n).map(|k| {
            let t = k as f32 / n as f32 * std::f32::consts::TAU;
            let mut r = 1.0;
            if spikes > 0 { r -= 0.22 * ((t * spikes as f32).cos().abs()).powf(0.5); }
            let p = Vec2::new(0.5 * len * t.cos(), 0.5 * wid * t.sin() * r);
            Vec2::new(cx, cy).add(p.rot(ang))
        }).collect()
    };
    let berry = |cx: f32, cy: f32, r: f32| -> Vec<Vec2> {
        (0..10).map(|k| { let a = k as f32 / 10.0 * std::f32::consts::TAU; Vec2::new(cx + r * a.cos(), cy + r * a.sin()) }).collect()
    };
    match m {
        Motif::Holly => vec![
            (leaf(-0.18, 0.5, 0.42, 0.42, 0.35, 3), DARK_GREEN),
            (leaf(0.18, 0.5, 0.42, 0.42, -0.35, 3), DARK_GREEN),
            (berry(-0.03, 0.42, 0.07), BERRY), (berry(0.05, 0.55, 0.07), BERRY), (berry(0.04, 0.33, 0.06), BERRY),
        ],
        Motif::Ivy => vec![
            (leaf(-0.15, 0.5, 0.3, 0.5, 0.0, 0), GREEN),
            (leaf(0.1, 0.62, 0.26, 0.4, 0.6, 0), GREEN),
            (leaf(0.1, 0.38, 0.26, 0.4, -0.6, 0), GREEN),
            (berry(0.3, 0.5, 0.04), ink),
        ],
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turned_cloth_spins_its_pattern_snaps_to_its_stops_and_keeps_its_turn_in_writing() {
        // a quarter turn carries the across-u direction onto across-v
        let mut s = Spec::new(Weave::Stripes, &[[0.5, 0.1, 0.1], [0.5, 0.5, 0.5]]);
        s.turn = 90.0;
        let c = Cloth::from_spec(s.clone());
        let l = &c.layers[0];
        let (a, b) = (Cloth::uv(l, Vec2::new(0.0, 0.0)), Cloth::uv(l, Vec2::new(1.0, 0.0)));
        assert!((b[0] - a[0]).abs() < 1e-5 && (b[1] - a[1]).abs() > 0.1, "x on the card runs along v once turned a quarter");
        // unturned: exactly as it always was
        let plain = Cloth::from_spec(Spec { turn: 0.0, ..s.clone() });
        assert_eq!(Cloth::uv(&plain.layers[0], Vec2::new(0.3, 0.7)), [0.3 / plain.layers[0].period + plain.layers[0].offset[0], 0.7 / plain.layers[0].period + plain.layers[0].offset[1]]);
        // snapping: to the nearest of the stops, the odd ones included; wild values to the ends
        for (t, want) in [(3.0, 5.0), (12.0, 15.0), (87.0, 85.0), (88.0, 90.0), (93.0, 95.0), (178.0, 180.0), (400.0, 180.0), (-20.0, 0.0), (f32::NAN, 0.0)] { assert_eq!(snap_turn(t), want, "{t}"); }
        // in writing: a turn is kept, a plain cloth never carries one, and an old line reads as no turn
        assert!(c.recipe().contains("turn=90"), "{}", c.recipe());
        let back = Cloth::from_recipe(&c.recipe()).unwrap();
        assert_eq!(back.spec.turn, 90.0);
        assert_eq!(Cloth::from_recipe("stripes navy cream").unwrap().spec.turn, 0.0);
        assert_eq!(Cloth::from_recipe("stripes navy cream turn=44").unwrap().spec.turn, 45.0, "a hand-typed turn snaps");
    }

    #[test]
    fn outfits_roll_every_kind_and_stay_under_the_house_limit() {
        let (mut names, mut motifs) = (Vec::new(), Vec::new());
        for seed in 0..400 {
            let o = Outfit::roll(seed);
            for c in [&o.coat, &o.legs, &o.hat] {
                if !names.contains(&c.name) { names.push(c.name); }
                assert!(c.base.iter().all(|x| *x <= 0.61));
                for l in &c.layers { assert!(l.ink[..3].iter().all(|x| *x <= 0.61) && l.period > 0.0); }
            }
            if let Some(t) = o.coat_trim { if !motifs.contains(&t.motif) { motifs.push(t.motif); } }
        }
        for n in ["royal", "watch", "holly", "candy", "gingham", "dots", "stripes", "plain"] { assert!(names.contains(&n), "{n} never rolled"); }
        assert_eq!(motifs.len(), 4);
    }

    // roadmap: for every rolled outfit, the hat's and the stockings' colours
    // come from the coat's own (or black, or deepened coat colours), unless
    // the elf is colour-blind, in which case red and green may be swapped.
    #[test]
    fn outfits_coordinate_except_on_the_colour_blind() {
        let (mut blind, mut sighted) = (0, 0);
        for seed in 0..400 {
            let o = Outfit::roll(seed);
            if o.colorblind { blind += 1; continue; }
            sighted += 1;
            let own = &o.coat.colors;
            let ok = |c: [f32; 3]| own.contains(&c) || c == BLACK || own.iter().any(|k| [k[0] * 0.8, k[1] * 0.8, k[2] * 0.8] == c) || c == SNOW || c == CREAM || own.is_empty();
            assert!(ok(o.hat.base), "the hat coordinates");
            for c in &o.legs.colors { assert!(ok(*c), "the stockings coordinate: {:?} with {:?}", c, own); }
        }
        assert!(blind > 80 && sighted > 200, "about a third are colour-blind: {blind}/{}", blind + sighted);
    }

    #[test]
    fn thin_stripes_scales_and_recoloured_tartans_survive_their_recipe() {
        let thin = Cloth::stripes(NAVY, CREAM, pattern::ACROSS_V, 0.3, 0.06);
        let back = Cloth::from_recipe(&thin.recipe()).unwrap();
        assert_eq!(back.spec, thin.spec, "{} (an older file dropped the thin)", thin.recipe());
        assert_eq!(Cloth::from_recipe("stripes navy cream thin").unwrap().spec.width, 0.3, "an older file's 'thin' still reads");
        let mut t = royal().spec;
        assert_eq!(royal().recipe(), "royal", "a stock tartan writes as it always did");
        t.inks[1] = BLACK;
        t.scale = 1.5;
        let c = Cloth::from_spec(t.clone());
        assert_eq!(Cloth::from_recipe(&c.recipe()).unwrap().spec, t, "{}", c.recipe());
        let w = Cloth::from_spec(Spec { width: 0.2, ..Spec::new(Weave::Windowpane, &[CREAM, NAVY]) });
        assert_eq!(w.layers.len(), 1, "a windowpane is two sets of thin crossing lines, drawn in one pass (pattern::GRID)");
        assert_eq!(Cloth::from_recipe(&w.recipe()).unwrap().spec, w.spec, "{}", w.recipe());
        for k in WEAVES { let c = Cloth::from_spec(Spec::new(k, &[RED, GREEN])); assert_eq!(Cloth::from_recipe(&c.recipe()).unwrap().spec, c.spec, "{}", c.recipe()); }
        assert_eq!(Cloth::from_recipe("gingham cream red scale=99").unwrap().spec.scale, SCALE_MAX, "scales are held to the dial");
    }

    #[test]
    fn every_cloth_and_trim_writes_a_recipe_that_reads_back() {
        for seed in 0..200 {
            let o = Outfit::roll(seed);
            for c in [&o.coat, &o.legs, &o.hat] {
                let back = Cloth::from_recipe(&c.recipe()).unwrap_or_else(|| panic!("{}", c.recipe()));
                assert_eq!(back.recipe(), c.recipe());
                assert!(back.base.iter().zip(c.base).all(|(a, b)| (a - b).abs() < 1e-3), "colours survive to three places");
            }
            for t in [&o.coat_trim, &o.hat_trim] { assert_eq!(Trim::recipe(&Trim::from_recipe(&Trim::recipe(t)).unwrap()), Trim::recipe(t)); }
        }
        assert!(Cloth::from_recipe("plain 0.9,0.1,0.1").unwrap().base[0] <= 0.6, "hand-typed colours obey the house limit");
        assert!(Cloth::from_recipe("velvet red").is_none() && Cloth::from_recipe("plain teal").is_none());
    }

    #[test]
    fn a_tartan_band_crosses_both_ways_and_the_sett_repeats() {
        let t = royal();
        let dirs: Vec<u32> = t.layers.iter().map(|l| (l.code >> 16) & 0xFF).collect();
        assert!(dirs.contains(&pattern::ACROSS_U) && dirs.contains(&pattern::ACROSS_V) && dirs.contains(&pattern::TWILL));
        let l = &t.layers[0];
        let a = Cloth::uv(l, Vec2::new(0.03, 0.05));
        let b = Cloth::uv(l, Vec2::new(0.03 + l.period, 0.05));
        assert!((b[0] - a[0] - 1.0).abs() < 1e-5, "one sett is one repeat");
    }
}
#[cfg(test)]
mod tally {
    use super::*;
    #[test] #[ignore]
    fn tally_outfits() {
        let mut coats = std::collections::BTreeMap::new();
        let mut legs = std::collections::BTreeMap::new();
        let n = 10000;
        for s in 0..n {
            let d = crate::design::ElfDesign::roll(s * 7919 + 3, 1.0);
            *coats.entry(d.outfit.coat.name.to_string()).or_insert(0) += 1;
            let l = &d.outfit.legs;
            let k = if l.spec.weave == Weave::Plain {
                let c = l.base; let top = c[0].max(c[1]).max(c[2]);
                if top < 0.05 { "plain black".into() } else if top < 0.2 { format!("plain dark (top {:.2})", (top * 20.0).round() / 20.0) } else { "plain colour".into() }
            } else { l.name.to_string() };
            *legs.entry(k).or_insert(0) += 1;
        }
        eprintln!("COATS {coats:?}\nLEGS {legs:?}");
    }
}
