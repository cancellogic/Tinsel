// emblem — the jersey: one emblem on the front of an elf's coat and one on the back (either may be none).
//
// (User, session 3: "BOBBY the elf reveal when everyone looks fleet"; then
// "two digit initials. CD.. DD.. 99.."; "include card suits choices and music
// note, fish, fearsome bear, and deer head and penguin and wreath"; the wreath
// became a pine, and a star took the picker's spare cell.) Every
// emblem is a 7x7 grid of pixels, the chunky scoreboard look: the most an
// eye can read at a few pixels tall. Letters and digits keep a 5-wide face in
// the middle of the grid; the pictures use all seven. (User, session 3: "one
// symbol for the front and one for the back. Double letters and numbers just
// don't read very well even on my 4k monitor at close range. And that half
// solves the minor problem of long hair obscures jersey tag too": so each
// side carries one, centred and big; an old two-emblem back is split, the
// first to the front.)

use crate::draw::{GpuVertex, VertexBuffers};
use crate::sim::Vec2;

/// One thing a jersey can carry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Emblem { Char(char), Spade, Heart, Diamond, Club, Note, Fish, Bear, Deer, Penguin, Pine, Star }

// (the wreath read poorly at 7x7 (user): a pine instead; the picker's spare cell took a star)
pub const PICTURES: [Emblem; 11] = [Emblem::Spade, Emblem::Heart, Emblem::Diamond, Emblem::Club, Emblem::Note,
    Emblem::Fish, Emblem::Bear, Emblem::Deer, Emblem::Penguin, Emblem::Pine, Emblem::Star];

/// Everything the picker offers, in its order: A-Z, 0-9, then the pictures.
pub fn all() -> Vec<Emblem> {
    ('A'..='Z').chain('0'..='9').map(Emblem::Char).chain(PICTURES).collect()
}

impl Emblem {
    /// How the cast file writes it: the character itself, or the picture's name.
    pub fn token(self) -> String {
        match self {
            Emblem::Char(c) => c.to_string(),
            Emblem::Spade => "spade".into(), Emblem::Heart => "heart".into(), Emblem::Diamond => "diamond".into(), Emblem::Club => "club".into(),
            Emblem::Note => "note".into(), Emblem::Fish => "fish".into(), Emblem::Bear => "bear".into(), Emblem::Deer => "deer".into(),
            Emblem::Penguin => "penguin".into(), Emblem::Pine => "pine".into(), Emblem::Star => "star".into(),
        }
    }

    /// A token back to an emblem (a letter in either case, a digit, a picture's name). None: not one of ours.
    pub fn from_token(t: &str) -> Option<Emblem> {
        let mut cs = t.chars();
        if let (Some(c), None) = (cs.next(), cs.next()) {
            let c = c.to_ascii_uppercase();
            if c.is_ascii_uppercase() || c.is_ascii_digit() { return Some(Emblem::Char(c)); }
        }
        PICTURES.iter().copied().find(|p| p.token().eq_ignore_ascii_case(t))
    }

    /// Its pixels: seven rows of seven, top row first, '#' lit.
    fn rows(self) -> [&'static str; 7] {
        match self {
            Emblem::Char(c) => letter(c).map(wide), // a 5-wide face, centred in the 7-wide grid
            Emblem::Spade => ["...#...", "..###..", ".#####.", "#######", "##.#.##", "...#...", "..###.."],
            Emblem::Heart => [".##.##.", "#######", "#######", "#######", ".#####.", "..###..", "...#..."],
            Emblem::Diamond => ["...#...", "..###..", ".#####.", "#######", ".#####.", "..###..", "...#..."],
            Emblem::Club => ["..###..", "..###..", "#######", "#######", "##.#.##", "...#...", "..###.."],
            Emblem::Note => ["...##..", "...#.#.", "...#..#", "...#...", ".###...", "####...", ".##...."],
            Emblem::Fish => [".......", ".......", ".###..#", "#.#####", ".###..#", ".......", "......."], // a small tail (user)
            Emblem::Bear => ["##...##", "#######", "##.#.##", "#######", "#.#.#.#", ".#####.", "..###.."],
            Emblem::Deer => ["#.#.#.#", "###.###", ".#####.", "##.#.##", "..###..", "..###..", "...#..."],
            Emblem::Penguin => ["..###..", ".#.#.#.", ".#####.", "##...##", "##...##", ".##.##.", "##...##"],
            Emblem::Pine => ["...#...", "..###..", ".#####.", "..###..", ".#####.", "#######", "...#..."],
            Emblem::Star => ["...#...", "...#...", "#######", ".#####.", "..###..", ".##.##.", "#.....#"],
        }
    }

    // roadmap: draw the lit pixels as squares in the emblem's own unit box
    // (x right, y up, -0.5..0.5 each way), each square a hair larger than its
    // cell so neighbours join without seams; `to` takes a unit point to the
    // screen (None: off it, the square is skipped).
    /// Draw it through `to` in `color`.
    pub fn draw(self, geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, to: &dyn Fn(Vec2) -> Option<Vec2>, color: [f32; 4]) {
        let cell = 1.0 / 7.0;
        let half = 0.5 * cell * 1.08;
        for (r, row) in self.rows().iter().enumerate() {
            for (c, ch) in row.chars().enumerate() {
                if ch != '#' { continue; }
                let m = Vec2::new(-0.5 + cell * (c as f32 + 0.5), 0.5 - cell * (r as f32 + 0.5));
                let corners = [Vec2::new(-half, -half), Vec2::new(half, -half), Vec2::new(half, half), Vec2::new(-half, half)];
                let pts: Vec<Vec2> = corners.iter().filter_map(|d| to(m.add(*d))).collect();
                if pts.len() != 4 { continue; }
                let i = geo.vertices.len() as u32;
                for p in pts { geo.vertices.push(GpuVertex::flat([p.x / aspect, p.y], color)); }
                geo.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
            }
        }
    }
}

/// Where each of `n` emblems sits in a box one unit tall (x across from its middle, y up): centre and size.
/// One alone stands centred and big; two share the width.
pub fn layout(n: usize, width: f32) -> Vec<(Vec2, f32)> {
    match n {
        0 => Vec::new(),
        1 => vec![(Vec2::new(0.0, 0.0), (0.8 * width).min(0.85))], // big, but its outline clear of the hips below
        _ => { let s = (0.44 * width).min(0.75); vec![(Vec2::new(-0.54 * s, 0.0), s), (Vec2::new(0.54 * s, 0.0), s)] }
    }
}

const DARK: [f32; 4] = [0.025, 0.025, 0.035, 1.0];
const CREAM: [f32; 4] = [0.58, 0.55, 0.47, 1.0];

/// The inks that read on a coat, letter then outline: near-black rimmed in cream on a light cloth,
/// cream rimmed in near-black on a dark one (the rim keeps them readable over hair as well).
pub fn inks_on(coat: [f32; 3]) -> ([f32; 4], [f32; 4]) {
    let lum = 0.2126 * coat[0] + 0.7152 * coat[1] + 0.0722 * coat[2];
    if lum > 0.16 { (DARK, CREAM) } else { (CREAM, DARK) }
}

/// The jersey: what's on the coat's front and on its back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Jersey { pub front: Option<Emblem>, pub back: Option<Emblem> }

impl Jersey {
    /// One side, 0 the front, 1 the back.
    pub fn side(&self, k: usize) -> Option<Emblem> { if k == 0 { self.front } else { self.back } }
    pub fn set(&mut self, k: usize, e: Option<Emblem>) { if k == 0 { self.front = e } else { self.back = e } }
    pub fn wears(&self, e: Emblem) -> bool { self.front == Some(e) || self.back == Some(e) }
}

/// One side of a jersey as the cast file writes it: its emblem's token, or "none".
pub fn recipe(e: Option<Emblem>) -> String { e.map_or("none".into(), |x| x.token()) }

/// A recipe back to one side: its first emblem; an unknown token is passed over.
pub fn from_recipe(r: &str) -> Option<Emblem> { r.split_whitespace().find_map(Emblem::from_token) }

/// An old two-emblem back ("C D", before the jersey had a front): the first to the front, the second stays on the back.
pub fn from_old_back(r: &str) -> Jersey {
    let mut e = r.split_whitespace().filter_map(Emblem::from_token);
    match (e.next(), e.next()) { (Some(a), Some(b)) => Jersey { front: Some(a), back: Some(b) }, (one, _) => Jersey { front: None, back: one } }
}

// a 5x7 face for each letter and digit
fn letter(c: char) -> [&'static str; 7] {
    match c {
        'A' => [".###.", "#...#", "#...#", "#####", "#...#", "#...#", "#...#"],
        'B' => ["####.", "#...#", "#...#", "####.", "#...#", "#...#", "####."],
        'C' => [".###.", "#...#", "#....", "#....", "#....", "#...#", ".###."],
        'D' => ["####.", "#...#", "#...#", "#...#", "#...#", "#...#", "####."],
        'E' => ["#####", "#....", "#....", "####.", "#....", "#....", "#####"],
        'F' => ["#####", "#....", "#....", "####.", "#....", "#....", "#...."],
        'G' => [".###.", "#...#", "#....", "#.###", "#...#", "#...#", ".####"],
        'H' => ["#...#", "#...#", "#...#", "#####", "#...#", "#...#", "#...#"],
        'I' => [".###.", "..#..", "..#..", "..#..", "..#..", "..#..", ".###."],
        'J' => ["..###", "...#.", "...#.", "...#.", "...#.", "#..#.", ".##.."],
        'K' => ["#...#", "#..#.", "#.#..", "##...", "#.#..", "#..#.", "#...#"],
        'L' => ["#....", "#....", "#....", "#....", "#....", "#....", "#####"],
        'M' => ["#...#", "##.##", "#.#.#", "#.#.#", "#...#", "#...#", "#...#"],
        'N' => ["#...#", "#...#", "##..#", "#.#.#", "#..##", "#...#", "#...#"],
        'O' => [".###.", "#...#", "#...#", "#...#", "#...#", "#...#", ".###."],
        'P' => ["####.", "#...#", "#...#", "####.", "#....", "#....", "#...."],
        'Q' => [".###.", "#...#", "#...#", "#...#", "#.#.#", "#..#.", ".##.#"],
        'R' => ["####.", "#...#", "#...#", "####.", "#.#..", "#..#.", "#...#"],
        'S' => [".####", "#....", "#....", ".###.", "....#", "....#", "####."],
        'T' => ["#####", "..#..", "..#..", "..#..", "..#..", "..#..", "..#.."],
        'U' => ["#...#", "#...#", "#...#", "#...#", "#...#", "#...#", ".###."],
        'V' => ["#...#", "#...#", "#...#", "#...#", "#...#", ".#.#.", "..#.."],
        'W' => ["#...#", "#...#", "#...#", "#.#.#", "#.#.#", "#.#.#", ".#.#."],
        'X' => ["#...#", "#...#", ".#.#.", "..#..", ".#.#.", "#...#", "#...#"],
        'Y' => ["#...#", "#...#", ".#.#.", "..#..", "..#..", "..#..", "..#.."],
        'Z' => ["#####", "....#", "...#.", "..#..", ".#...", "#....", "#####"],
        '0' => [".###.", "#...#", "#..##", "#.#.#", "##..#", "#...#", ".###."],
        '1' => ["..#..", ".##..", "..#..", "..#..", "..#..", "..#..", ".###."],
        '2' => [".###.", "#...#", "....#", "...#.", "..#..", ".#...", "#####"],
        '3' => ["####.", "....#", "....#", ".###.", "....#", "....#", "####."],
        '4' => ["...#.", "..##.", ".#.#.", "#..#.", "#####", "...#.", "...#."],
        '5' => ["#####", "#....", "####.", "....#", "....#", "#...#", ".###."],
        '6' => ["..##.", ".#...", "#....", "####.", "#...#", "#...#", ".###."],
        '7' => ["#####", "....#", "...#.", "..#..", ".#...", ".#...", ".#..."],
        '8' => [".###.", "#...#", "#...#", ".###.", "#...#", "#...#", ".###."],
        '9' => [".###.", "#...#", "#...#", ".####", "....#", "...#.", ".##.."],
        _ => [".....", ".....", ".....", ".....", ".....", ".....", "....."],
    }
}

/// Any 5-wide row, padded to 7 (a dot each side).
fn wide(row: &'static str) -> &'static str {
    // every 5-wide row the font uses, with its 7-wide twin (kept as statics so faces stay &'static)
    const PAIRS: &[(&str, &str)] = &[
        (".###.", "..###.."), ("#...#", ".#...#."), ("#####", ".#####."), ("####.", ".####.."), ("#....", ".#....."),
        ("..#..", "...#..."), ("..###", "...###."), ("...#.", "....#.."), ("#..#.", ".#..#.."), (".##..", "..##..."),
        ("#.#..", ".#.#..."), ("##...", ".##...."), ("##.##", ".##.##."), ("#.#.#", ".#.#.#."), ("##..#", ".##..#."),
        ("#..##", ".#..##."), (".##.#", "..##.#."), (".####", "..####."), (".#.#.", "..#.#.."), ("....#", ".....#."),
        (".#...", "..#...."), ("#.###", ".#.###."), ("..##.", "...##.."), (".....", "......."),
    ];
    PAIRS.iter().find(|p| p.0 == row).map_or(".......", |p| p.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_face_is_seven_by_seven_and_every_letter_row_has_a_wide_twin() {
        for e in all() {
            for row in e.rows() { assert_eq!(row.len(), 7, "{e:?}: {row}"); }
            assert!(e.rows().iter().any(|r| r.contains('#')), "{e:?} draws something");
        }
        for c in ('A'..='Z').chain('0'..='9') {
            for row in letter(c) { assert_ne!(wide(row), ".......", "{c}: row {row} needs a 7-wide twin") }
        }
    }

    #[test]
    fn a_jersey_side_survives_its_recipe_and_an_old_two_emblem_back_splits() {
        for r in ["C", "9", "bear", "heart", "none", "q"] {
            let e = from_recipe(r);
            assert_eq!(from_recipe(&recipe(e)), e, "{r}");
        }
        assert_eq!(from_recipe("q"), Some(Emblem::Char('Q')), "lower case reads");
        assert!(from_recipe("none").is_none() && from_recipe("velvet ?").is_none());
        assert_eq!(from_old_back("C D"), Jersey { front: Some(Emblem::Char('C')), back: Some(Emblem::Char('D')) }, "CD: C to the front, D stays on the back");
        assert_eq!(from_old_back("bear"), Jersey { front: None, back: Some(Emblem::Bear) }, "a lone one stays on the back");
        assert_eq!(from_old_back("none"), Jersey::default());
        assert_eq!(all().len(), 47, "with the blank, 48: the picker's grid exactly full");
    }
}
