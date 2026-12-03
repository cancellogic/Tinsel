//! The world's small vocabulary: a repeatable random stream and a 2D vector.
//! (Pumpkin Patch's botany lived here; the elves will live in files of their own.)

/// A tiny deterministic PRNG (xorshift64*). Not cryptographic: a repeatable
/// wander that still differs each launch once the seed is salted with the clock.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    // roadmap: stir the seed with splitmix64's finalizer before using it, so
    // neighbouring seeds (elf 1, elf 2) start far apart. Pumpkin Patch used
    // `seed | 1`, which merged every even seed with the next odd one (42 and 43
    // made the same elf). A zero state is xorshift's one fixed point; the
    // finalizer maps only one input to zero, and that one is nudged.
    pub fn new(seed: u64) -> Self {
        let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        Self(if z == 0 { 1 } else { z })
    }

    // roadmap: xorshift64-star: three shift/xor steps stir every bit, then a
    // multiply by a fixed odd constant drops the well-mixed high bits into the low.
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn unit(&mut self) -> f32 { (self.next_u64() >> 40) as f32 / (1u32 << 24) as f32 }
    pub fn signed(&mut self) -> f32 { self.unit() * 2.0 - 1.0 }
    /// A whole number in 0..n (n > 0).
    pub fn below(&mut self, n: u32) -> u32 { (self.next_u64() % n.max(1) as u64) as u32 }
    /// A fresh independent seed, for handing to a child (an elf, a gag).
    #[allow(dead_code)] // the crowd will fork its elves' seeds
    pub fn fork(&mut self) -> u64 { self.next_u64() ^ 0xD1B5_4A32_D192_ED03 }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

#[allow(dead_code)] // a vocabulary: not every word is spoken yet
impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self { Self { x, y } }
    pub fn add(self, o: Vec2) -> Vec2 { Vec2::new(self.x + o.x, self.y + o.y) }
    pub fn sub(self, o: Vec2) -> Vec2 { Vec2::new(self.x - o.x, self.y - o.y) }
    pub fn scale(self, s: f32) -> Vec2 { Vec2::new(self.x * s, self.y * s) }
    pub fn mul(self, o: Vec2) -> Vec2 { Vec2::new(self.x * o.x, self.y * o.y) } // component-wise
    pub fn len(self) -> f32 { (self.x * self.x + self.y * self.y).sqrt() }
    pub fn norm(self) -> Vec2 {
        let l = self.len();
        if l > 1e-6 { self.scale(1.0 / l) } else { Vec2::new(0.0, 0.0) }
    }
    /// Left-hand perpendicular (90 degrees counter-clockwise).
    pub fn perp(self) -> Vec2 { Vec2::new(-self.y, self.x) }
    pub fn dot(self, o: Vec2) -> f32 { self.x * o.x + self.y * o.y }
    /// Rotate by `a` radians (counter-clockwise).
    pub fn rot(self, a: f32) -> Vec2 {
        let (s, c) = a.sin_cos();
        Vec2::new(self.x * c - self.y * s, self.x * s + self.y * c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbouring_seeds_make_different_streams() {
        for s in 0..64u64 {
            let (mut a, mut b) = (Rng::new(s), Rng::new(s + 1));
            assert_ne!((a.next_u64(), a.next_u64()), (b.next_u64(), b.next_u64()), "seeds {s} and {}", s + 1);
        }
    }
}
