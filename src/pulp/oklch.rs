// pulp::oklch — perceptual colour for the bench's wheel and lanes.
//
// The patch's colours are linear sRGB (the surface encodes on the way out), and
// OKLab is defined on exactly that, so no gamma is involved anywhere here. OKLCH
// is OKLab in polar form: L lightness 0..1, C chroma (colourfulness, 0 grey, about
// 0.32 at most inside sRGB), h hue in radians. Equal steps in L or C look like
// equal steps, which is why the wheel and lanes are laid out in it: a pin moved
// a little looks moved a little, at any hue.
//
// The gamut (the colours a screen can show) is not round in OKLCH: at each hue
// the most colourful colour sits at one lightness (the cusp), and chroma falls
// to zero toward black and white. `max_chroma` finds the edge for one lightness
// and hue; `cusp` finds the hue's most colourful point. The wheel's outline is
// the cusps all the way round.

use std::f32::consts::TAU;

/// A colour in OKLCH: lightness 0..1, chroma >= 0, hue in radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lch { pub l: f32, pub c: f32, pub h: f32 }

/// Chroma beyond any sRGB colour: the searches never look past it.
pub const C_CEILING: f32 = 0.37;
/// How far outside 0..1 a channel may stray and still count as shown, as a share
/// of the colour's brightest channel. The gamut's faces are slightly curved in
/// OKLab: on the chroma line toward pure blue, red dips to about -0.0007 and
/// comes back to 0 at the primary itself, so with no slack the shown chromas
/// wouldn't be one unbroken run and the edge search would stop short of the
/// corner. A fixed slack fails the other way near black, where every channel is
/// tiny and -0.001 is a lot; a share of the brightest is invisible at any
/// lightness once clamped (`rgb` clamps).
const GAMUT_SLACK: f32 = 1e-3;

// roadmap: Ottosson's OKLab. Linear RGB to cone responses (LMS) by one matrix,
// a cube root on each (the eye's compression), then a second matrix to L, a, b.
// The inverse runs the same road backwards: matrix, cube, matrix.
/// Linear sRGB to OKLab (L, a, b).
pub fn lab(rgb: [f32; 3]) -> [f32; 3] {
    let [r, g, b] = rgb;
    let l = (0.412_221_47 * r + 0.536_332_54 * g + 0.051_445_99 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_84 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

/// OKLab (L, a, b) to linear sRGB (unclamped: may fall outside 0..1).
pub fn rgb_of_lab(lab: [f32; 3]) -> [f32; 3] {
    let [ll, a, b] = lab;
    let l = (ll + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let m = (ll - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let s = (ll - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    [
        4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
        -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
        -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
    ]
}

impl Lch {
    /// From linear sRGB. A grey's hue is meaningless; atan2 gives it 0.
    pub fn of(rgb: [f32; 3]) -> Lch {
        let [l, a, b] = lab(rgb);
        Lch { l, c: (a * a + b * b).sqrt(), h: b.atan2(a).rem_euclid(TAU) }
    }

    /// To linear sRGB, unclamped.
    pub fn rgb_raw(&self) -> [f32; 3] {
        rgb_of_lab([self.l, self.c * self.h.cos(), self.c * self.h.sin()])
    }

    /// To linear sRGB, each channel clamped into 0..1 (for colours already in gamut, a no-op but for rounding).
    pub fn rgb(&self) -> [f32; 3] {
        self.rgb_raw().map(|x| x.clamp(0.0, 1.0))
    }

    /// Whether a screen can show it.
    pub fn shown(&self) -> bool {
        let c = self.rgb_raw();
        let top = c[0].max(c[1]).max(c[2]);
        c.iter().all(|x| *x >= -GAMUT_SLACK * top.max(0.0) && *x <= 1.0 + GAMUT_SLACK)
    }

    /// The nearest colour a screen can show at this lightness and hue: chroma
    /// pulled in to the edge if it was beyond it.
    pub fn into_gamut(self) -> Lch {
        let l = self.l.clamp(0.0, 1.0);
        Lch { l, c: self.c.clamp(0.0, max_chroma(l, self.h)), h: self.h.rem_euclid(TAU) }
    }
}

// roadmap: at fixed lightness and hue, chroma 0 (a grey) is always shown and
// the shown colours are one unbroken run outward, so bisect between the last
// shown chroma and the first not shown. 24 halvings of C_CEILING leave an error
// far below anything an eye (or the file's three decimals) can see.
/// The most chroma a screen can show at lightness `l` and hue `h`.
pub fn max_chroma(l: f32, h: f32) -> f32 {
    if l <= 0.0 || l >= 1.0 { return 0.0; }
    let (mut inside, mut outside) = (0.0f32, C_CEILING);
    for _ in 0..24 {
        let mid = 0.5 * (inside + outside);
        if (Lch { l, c: mid, h }).shown() { inside = mid } else { outside = mid }
    }
    inside
}

// roadmap: a hue's chroma edge rises from black to one peak and falls to white,
// so a coarse sweep of lightness finds the peak's neighbourhood and a golden-
// section search inside it finds the peak itself.
/// A hue's most colourful shown colour (its cusp).
pub fn cusp(h: f32) -> Lch {
    let steps = 32;
    let best = (1..steps).max_by(|a, b| {
        let ca = max_chroma(*a as f32 / steps as f32, h);
        let cb = max_chroma(*b as f32 / steps as f32, h);
        ca.partial_cmp(&cb).unwrap_or(std::cmp::Ordering::Equal)
    }).unwrap_or(steps / 2);
    let (mut lo, mut hi) = ((best - 1) as f32 / steps as f32, (best + 1) as f32 / steps as f32);
    let g = 0.618_034_f32;
    for _ in 0..20 {
        let (x1, x2) = (hi - g * (hi - lo), lo + g * (hi - lo));
        if max_chroma(x1, h) < max_chroma(x2, h) { lo = x1 } else { hi = x2 }
    }
    let l = 0.5 * (lo + hi);
    Lch { l, c: max_chroma(l, h), h }
}

/// The wheel's outline: each hue's cusp at `n` even steps round the circle, computed once.
pub fn rim(n: usize) -> Vec<Lch> {
    (0..n).map(|k| cusp(TAU * k as f32 / n as f32)).collect()
}

/// The shortest signed turn from hue `from` to hue `to`, in -PI..PI.
// roadmap: a colour nudged by a tint (session 3's skin tint; session 4's
// baubles, "like we used on skin tone with a modifier color that shifted
// everything"): its own lightness kept, its hue turned toward the tint's and
// its chroma moved toward TINT_C, both by the tint's strength (0: itself; 1:
// the tint's hue, its own lightness). Under the house ceiling.
pub const TINT_C: f32 = 0.15;
pub fn tinted(rgb: [f32; 3], hue: f32, strength: f32) -> [f32; 3] {
    let s = strength.clamp(0.0, 1.0);
    let b = Lch::of(rgb);
    let out = Lch { l: b.l, c: b.c + (TINT_C - b.c) * s, h: b.h + hue_turn(b.h, hue) * s }.into_gamut().rgb();
    let top = out[0].max(out[1]).max(out[2]);
    if top > 0.61 { out.map(|x| x * 0.61 / top) } else { out }
}

/// The tint under a point on a tint disc at `c`, radius `r`: the angle is the hue, the distance out the
/// strength; near the middle (under a tenth) no tint at all.
pub fn tint_at(c: crate::sim::Vec2, r: f32, p: crate::sim::Vec2) -> Option<(f32, f32)> {
    let v = p.sub(c);
    let s = (v.len() / r).min(1.0);
    (s >= 0.1).then(|| (v.y.atan2(v.x).rem_euclid(TAU), s))
}

pub fn hue_turn(from: f32, to: f32) -> f32 {
    (to - from + std::f32::consts::PI).rem_euclid(TAU) - std::f32::consts::PI
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn white_black_and_greys_have_no_chroma_and_the_right_lightness() {
        let w = Lch::of([1.0, 1.0, 1.0]);
        assert!((w.l - 1.0).abs() < 1e-3 && w.c < 1e-3, "{w:?}");
        let k = Lch::of([0.0, 0.0, 0.0]);
        assert!(k.l.abs() < 1e-3 && k.c < 1e-3, "{k:?}");
        let g = Lch::of([0.2, 0.2, 0.2]);
        assert!(g.c < 1e-3 && g.l > 0.5 && g.l < 0.65, "a linear 0.2 grey is a middling lightness: {g:?}");
    }

    #[test]
    fn well_known_colours_round_trip() {
        for rgb in [[0.17, 0.37, 0.13], [0.80, 0.87, 0.74], [0.93, 0.44, 0.04], [0.010, 0.014, 0.040], [0.45, 0.50, 0.60], [0.62, 0.70, 0.52]] {
            let back = Lch::of(rgb).rgb_raw();
            assert!(rgb.iter().zip(back).all(|(a, b)| (a - b).abs() < 2e-4), "{rgb:?} came back {back:?}");
            assert!(Lch::of(rgb).shown());
        }
    }

    #[test]
    fn the_chroma_edge_is_shown_and_a_hair_past_it_is_not() {
        for k in 0..36 {
            let h = TAU * k as f32 / 36.0;
            for l in [0.2f32, 0.5, 0.75, 0.9] {
                let c = max_chroma(l, h);
                assert!((Lch { l, c, h }).shown(), "l {l} h {h}");
                assert!(!(Lch { l, c: c + 0.002, h }).shown(), "l {l} h {h}: {c} is the edge");
            }
        }
        assert_eq!(max_chroma(0.0, 1.0), 0.0);
        assert_eq!(max_chroma(1.0, 1.0), 0.0);
    }

    #[test]
    fn cusps_land_where_the_primaries_do() {
        // sRGB's own primaries and secondaries are the cusps of their hues
        for rgb in [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 1.0, 0.0], [0.0, 1.0, 1.0], [1.0, 0.0, 1.0]] {
            let p = Lch::of(rgb);
            let c = cusp(p.h);
            assert!((c.l - p.l).abs() < 0.01 && (c.c - p.c).abs() < 0.004, "{rgb:?}: primary {p:?}, cusp {c:?}");
        }
    }

    #[test]
    fn into_gamut_keeps_lightness_and_hue_and_only_ever_lowers_chroma() {
        for k in 0..24 {
            let wild = Lch { l: 0.7, c: 0.36, h: TAU * k as f32 / 24.0 };
            let tame = wild.into_gamut();
            assert!(tame.shown() && tame.l == wild.l && (tame.h - wild.h).abs() < 1e-6 && tame.c <= wild.c);
        }
        let fine = Lch::of([0.3, 0.5, 0.2]);
        assert!((fine.into_gamut().c - fine.c).abs() < 1e-6, "a shown colour is left alone");
    }

    #[test]
    fn hue_turns_take_the_short_way_round() {
        assert!((hue_turn(0.1, TAU - 0.1) + 0.2).abs() < 1e-5);
        assert!((hue_turn(TAU - 0.1, 0.1) - 0.2).abs() < 1e-5);
        assert!((hue_turn(1.0, 2.0) - 1.0).abs() < 1e-6);
    }
}
