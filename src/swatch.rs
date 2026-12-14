// swatch — the designer's swatch book: fabrics kept to put on any elf.
//
// (User, session 3: "someone will want designer elves all wearing exactly the
// same thing ... it should be allowed and encouraged", and the book "should
// outlive an instance of PULP and write a file".) Six cells, each empty or
// holding a swatch: a garment's cloth (weave and colours) or a band (a trim).
// The file sits beside the cast's, one line per filled cell, in the same
// recipes the cast files use, so a hand-edited line reads the same way.

use crate::draw::{GpuVertex, VertexBuffers};
use crate::fabric::{motif_shapes, Cloth, Motif, Trim};
use crate::sim::Vec2;
use std::path::{Path, PathBuf};

pub const CELLS: usize = 6;
pub const FILE: &str = "swatches.txt";

/// A kept fabric: a garment's cloth, or a band.
#[derive(Clone, Debug)]
pub enum Swatch { Cloth(Cloth), Band(Trim) }

impl Swatch {
    #[cfg(test)]
    pub fn is_band(&self) -> bool { matches!(self, Swatch::Band(_)) }

    pub fn recipe(&self) -> String {
        match self { Swatch::Cloth(c) => format!("cloth {}", c.recipe()), Swatch::Band(t) => format!("band {}", Trim::recipe(&Some(*t))) }
    }

    pub fn from_recipe(r: &str) -> Option<Swatch> {
        let r = r.trim();
        if let Some(c) = r.strip_prefix("cloth ") { return Cloth::from_recipe(c.trim()).map(Swatch::Cloth); }
        if let Some(b) = r.strip_prefix("band ") { return Trim::from_recipe(b.trim()).flatten().map(Swatch::Band); }
        None
    }
}

/// The book: CELLS cells, each perhaps a swatch.
pub type Book = Vec<Option<Swatch>>;

pub fn empty() -> Book { vec![None; CELLS] }

/// Where the book lives: beside the cast's files.
pub fn path_in(cast_dir: &Path) -> PathBuf { cast_dir.join(FILE) }

// roadmap: read `k = recipe` lines (k 1..CELLS); blank lines, comments and
// anything unreadable are passed over, so a damaged line costs one cell.
/// The book in a file (an empty book if there's none).
pub fn load(path: Option<&Path>) -> Book {
    let mut b = empty();
    let Some(text) = path.and_then(|p| std::fs::read_to_string(p).ok()) else { return b };
    for line in text.lines().take(200) {
        let line = line.trim();
        if line.starts_with('#') { continue; }
        let Some((k, v)) = line.split_once('=') else { continue };
        let Ok(k) = k.trim().parse::<usize>() else { continue };
        if (1..=CELLS).contains(&k) { b[k - 1] = Swatch::from_recipe(v); }
    }
    b
}

/// Write the book (only its filled cells).
pub fn save(path: &Path, b: &Book) -> std::io::Result<()> {
    let mut t = String::from("# Tinsel's swatch book: fabrics kept in the elf designer, one per cell (1-6)\n");
    for (k, s) in b.iter().enumerate() {
        if let Some(s) = s { t.push_str(&format!("{} = {}\n", k + 1, s.recipe())); }
    }
    crate::pulp::seeds::write_atomic(path, &t)
}

// roadmap: a swatch drawn flat in a box. Cloth: a rounded square of its base,
// then each layer's weave over the same outline (uv in the cloth's own card
// units, the square spanning SPAN of them, so a check shows a few repeats as
// it does on a coat). Band: a strip across the middle, its ground, then the
// motif as on a cuff: the geometric ones as shader patterns, holly and ivy as
// cut shapes, a few repeats along.
/// Draw `s` filling the box at `c` with half-extents `h` (sim units).
pub fn draw(geo: &mut VertexBuffers<GpuVertex, u32>, aspect: f32, c: Vec2, h: Vec2, s: &Swatch) {
    const SPAN: f32 = 0.26;
    let u = h.x.min(h.y);
    match s {
        Swatch::Cloth(cl) => {
            let ring: Vec<Vec2> = (0..20).map(|k| {
                let a = k as f32 / 20.0 * std::f32::consts::TAU;
                let (sx, sy) = a.sin_cos();
                let sq = |t: f32| t.signum() * t.abs().powf(0.35); // a squircle: square with soft corners
                c.add(Vec2::new(sq(sy) * u, sq(sx) * u))
            }).collect();
            crate::penguin::fan(geo, aspect, &ring, [cl.base[0], cl.base[1], cl.base[2], 1.0]);
            for l in &cl.passes() {
                let uvs: Vec<[f32; 2]> = ring.iter().map(|p| Cloth::uv(l, p.sub(c).scale(SPAN / u))).collect();
                let (g, a) = l.inks(|c| c, 1.0);
                crate::puppet::fan_uv_g(geo, aspect, &ring, &uvs, g, a, l.code);
            }
        }
        Swatch::Band(t) => {
            let (w, d) = (u, 0.42 * u);
            let n = 8;
            let mut pts = Vec::new();
            for j in 0..=n { pts.push(c.add(Vec2::new(-w + 2.0 * w * j as f32 / n as f32, d))); }
            for j in (0..=n).rev() { pts.push(c.add(Vec2::new(-w + 2.0 * w * j as f32 / n as f32, -d))); }
            crate::puppet::band(geo, aspect, &pts, [t.ground[0], t.ground[1], t.ground[2], 1.0]);
            let rep = 2.0 * d * 1.6 / 1.0;
            match t.motif {
                Motif::Zigzag | Motif::Diamonds => {
                    let id = if t.motif == Motif::Zigzag { crate::draw::pattern::ZIGZAG } else { crate::draw::pattern::DIAMONDS };
                    let uvs: Vec<[f32; 2]> = pts.iter().map(|p| [(p.x - c.x) / rep, (p.y - (c.y - d)) / (2.0 * d)]).collect();
                    crate::puppet::band_uv(geo, aspect, &pts, &uvs, [t.ink[0], t.ink[1], t.ink[2], 1.0], crate::draw::pattern::code(id, 0.45, 0));
                }
                Motif::Holly | Motif::Ivy => {
                    let count = ((2.0 * w) / rep).floor().max(1.0) as i32;
                    for m in 0..count {
                        let cx = c.x - w + rep * (m as f32 + 0.5) + (2.0 * w - rep * count as f32) * 0.5;
                        for (shape, rgb) in motif_shapes(t.motif, t.ink) {
                            let ring: Vec<Vec2> = shape.iter().map(|p| Vec2::new(cx + p.x * rep, c.y - d + p.y * 2.0 * d)).collect();
                            crate::penguin::fan(geo, aspect, &ring, [rgb[0], rgb[1], rgb[2], 1.0]);
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_book_survives_its_file_and_a_bad_line_costs_one_cell() {
        let dir = std::env::temp_dir().join(format!("tinsel_book_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = path_in(&dir);
        let mut b = empty();
        b[0] = Swatch::from_recipe("cloth gingham cream red");
        b[3] = Swatch::from_recipe("band holly cream red");
        b[5] = Some(Swatch::Cloth(crate::fabric::royal()));
        assert!(b[0].is_some() && b[3].as_ref().is_some_and(|s| s.is_band()));
        save(&p, &b).unwrap();
        let back = load(Some(&p));
        for k in 0..CELLS { assert_eq!(back[k].as_ref().map(|s| s.recipe()), b[k].as_ref().map(|s| s.recipe()), "cell {k}"); }
        std::fs::write(&p, "1 = cloth velvet\n2 = band diamonds snow green\n9 = cloth plain red\nnonsense\n").unwrap();
        let odd = load(Some(&p));
        assert!(odd[0].is_none(), "an unknown cloth leaves its cell empty");
        assert!(odd[1].as_ref().is_some_and(|s| s.is_band()));
        assert_eq!(odd.len(), CELLS);
        assert!(load(None).iter().all(|c| c.is_none()));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
