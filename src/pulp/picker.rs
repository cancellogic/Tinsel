// pulp::picker — the Space picker (session 4: "one press switches to an item
// picker near full screen state, no more hold the space bar down").
//
// One press of Space in PULP lays the keyboard away: the scene shows
// undimmed and holds still, with only the space bar left (its load gauge
// still reading). Whatever actor is under the pointer is washed in the lit
// yellow; a click chooses it. Space again, or Esc, brings the keyboard back.
//
// The scene says whose triangles are whose as it draws (Scene::draw_marked),
// so finding what's under the pointer costs no second drawing: it is asked
// of the very frame on screen (scene::pick).

use crate::draw::{GpuVertex, VertexBuffers};
use crate::scene::Mark;

/// The hover: the designer's lit yellow, breathing a little so it reads as "this one?".
const C_HOVER: [f32; 3] = [1.00, 0.66, 0.18];
const HOVER_ALPHA: f32 = 0.26;
const HOVER_BREATH: f32 = 0.08; // alpha either way...
const HOVER_RATE: f32 = 3.2;    // ...at this many rad/s
/// The flash when a click takes an actor that has no screen yet (the tuner is next): seconds, fading.
pub const TOOK_TIME: f32 = 0.45;
const C_TOOK: [f32; 3] = [1.00, 0.97, 0.88];

// roadmap: wash one actor's triangles in a flat colour, appended on top.
// Its cloth and each weave layer lie on the very same triangles, so each
// triangle is washed once (keyed by its corners, to a hundred-thousandth),
// or a tartan's four passes would glow solid where a plain glows soft.
pub fn wash(geo: &mut VertexBuffers<GpuVertex, u32>, mark: &Mark, col: [f32; 4]) {
    let mut seen = std::collections::HashSet::new();
    let mut tris: Vec<[[f32; 2]; 3]> = Vec::new();
    for t in geo.indices.get(mark.tris.clone()).unwrap_or(&[]).chunks_exact(3) {
        let Some(tri) = t.iter().map(|&i| geo.vertices.get(i as usize).map(|v| v.pos)).collect::<Option<Vec<_>>>() else { continue };
        let key: [i32; 6] = std::array::from_fn(|j| (tri[j / 2][j % 2] * 1e5) as i32);
        if seen.insert(key) { tris.push([tri[0], tri[1], tri[2]]); }
    }
    for tri in tris {
        for p in tri {
            geo.vertices.push(GpuVertex::flat(p, col));
            geo.indices.push((geo.vertices.len() - 1) as u32);
        }
    }
}

/// The hover's colour at `now`.
pub fn hover_col(now: f32) -> [f32; 4] {
    [C_HOVER[0], C_HOVER[1], C_HOVER[2], HOVER_ALPHA + HOVER_BREATH * (HOVER_RATE * now).sin()]
}

pub const BLINKS: u32 = 4;      // a part picked in a painter blinks yellow this many times
pub const BLINK_ON: f32 = 0.125; // seconds lit, then as long unlit (Dustan, session 4: four in a second, then the paint shows)

// roadmap: how lit a just-picked part is, `t` seconds after the pick: lit
// for BLINK_ON, unlit for as long, BLINKS times over, then never again, so
// the highlight says which part without hiding the paint going onto it.
pub fn blink(t: f32) -> f32 {
    if !(0.0..2.0 * BLINK_ON * BLINKS as f32).contains(&t) { return 0.0; }
    if (t / BLINK_ON) as u32 % 2 == 0 { 1.0 } else { 0.0 }
}

/// The took flash's colour, `t` seconds after the click (None once it's gone).
pub fn took_col(t: f32) -> Option<[f32; 4]> {
    (0.0..TOOK_TIME).contains(&t).then(|| [C_TOOK[0], C_TOOK[1], C_TOOK[2], 0.55 * (1.0 - t / TOOK_TIME)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{pick, Who};
    use crate::sim::Vec2;

    fn square(geo: &mut VertexBuffers<GpuVertex, u32>, c: Vec2, h: f32, layers: usize) -> std::ops::Range<usize> {
        let i0 = geo.indices.len();
        for _ in 0..layers {
            let n = geo.vertices.len() as u32;
            for (x, y) in [(-h, -h), (h, -h), (h, h), (-h, h)] { geo.vertices.push(GpuVertex::flat([c.x + x, c.y + y], [0.2; 4])); }
            geo.indices.extend_from_slice(&[n, n + 1, n + 2, n, n + 2, n + 3]);
        }
        i0..geo.indices.len()
    }

    #[test]
    fn the_topmost_actor_under_the_pointer_is_picked() {
        let mut geo = VertexBuffers::new();
        let back = Mark { who: Who::Elf { id: 1, seed: 9, cast: true }, tris: square(&mut geo, Vec2::new(0.0, 0.0), 0.3, 1) };
        let front = Mark { who: Who::Kind { species: crate::livery::Species::Penguin, id: 2 }, tris: square(&mut geo, Vec2::new(0.2, 0.0), 0.2, 3) };
        let marks = vec![back.clone(), front.clone()];
        let a = 1.0;
        assert_eq!(pick(&geo, &marks, Vec2::new(0.25, 0.05), a), Some(&front), "drawn last, on top");
        assert_eq!(pick(&geo, &marks, Vec2::new(-0.2, 0.0), a), Some(&back), "only the elf there");
        assert_eq!(pick(&geo, &marks, Vec2::new(0.9, 0.9), a), None, "open snow");
        let wide = 2.0; // on a wide screen the pointer's x is in sim units: x / aspect lands in clip space
        assert_eq!(pick(&geo, &marks, Vec2::new(-0.4, 0.0), wide), Some(&back));
    }

    #[test]
    fn a_layered_cloth_is_washed_once() {
        let mut geo = VertexBuffers::new();
        let m = Mark { who: Who::Kind { species: crate::livery::Species::Bear, id: 3 }, tris: square(&mut geo, Vec2::new(0.0, 0.0), 0.3, 4) };
        let before = geo.indices.len();
        wash(&mut geo, &m, hover_col(0.0));
        assert_eq!(geo.indices.len() - before, 6, "four layers of the same two triangles: two washed");
        assert!(took_col(TOOK_TIME + 0.01).is_none() && took_col(0.0).is_some());
        let lit: Vec<f32> = (0..10).map(|k| blink(0.0625 + 0.125 * k as f32)).collect();
        assert_eq!(lit, [1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0], "four blinks in the first second, then the paint");
        assert_eq!(blink(-0.01), 0.0);
    }
}
