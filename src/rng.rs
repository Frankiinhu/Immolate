//! Balatro pseudohash and LuaJIT `math.random` PRNG implementations,
//! ported 1:1 from `lib/util.cl`.

/// Fractional part of `f`, matching OpenCL `f - floor(f)`.
#[inline]
pub fn fract(f: f64) -> f64 {
    f - f.floor()
}

/// Rounds `f` to `d` decimal places, matching `roundDigits` in `lib/util.cl`.
#[inline]
pub fn round_digits(f: f64, d: i32) -> f64 {
    let power = 10f64.powi(d);
    (f * power).round() / power
}

/// Balatro string pseudohash function (`pseudohash` in `lib/util.cl`).
pub fn pseudohash(s: &str) -> f64 {
    pseudohash_bytes(s.as_bytes())
}

/// Byte-slice variant of [`pseudohash`].
pub fn pseudohash_bytes(s: &[u8]) -> f64 {
    const PI: f64 = 3.141592653589793116;
    const MULT: f64 = 1.1239285023;

    let mut num: f64 = 1.0;
    for (i, &b) in s.iter().enumerate().rev() {
        let a = MULT / num * (b as f64) * PI;
        let c = PI * ((i + 1) as f64);
        num = fract(fract(a) + fract(c));
    }
    num
}

/// Legacy Balatro pseudohash (`pseudohash_legacy` in `lib/util.cl`).
pub fn pseudohash_legacy(s: &str) -> f64 {
    let bytes = s.as_bytes();
    let mut mask: i32 = 0;

    if bytes.len() >= 16 {
        for i in (0..16).rev() {
            let m = mask as u32;
            let val = (m.wrapping_shl(7)).wrapping_add(m.wrapping_shr(3)).wrapping_add(bytes[i] as u32);
            mask ^= val as i32;
        }
    } else {
        for _ in bytes.len()..16 {
            let m = mask as u32;
            let val = (m.wrapping_shl(7)).wrapping_add(m.wrapping_shr(3)).wrapping_add(32);
            mask ^= val as i32;
        }
        for i in (0..bytes.len()).rev() {
            let m = mask as u32;
            let val = (m.wrapping_shl(7)).wrapping_add(m.wrapping_shr(3)).wrapping_add(bytes[i] as u32);
            mask ^= val as i32;
        }
    }

    round_digits(fract((mask.unsigned_abs() as f64).sqrt()), 13)
}

/// LuaJIT 64-bit Tausworthe PRNG (`struct LuaRandom` / `lrandom` in `lib/util.cl`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LuaRandom {
    pub state: [u64; 4],
    pub out_bits: u64,
}

impl LuaRandom {
    /// Seeds the LuaJIT PRNG from a double (`randomseed` in `lib/util.cl`).
    pub fn from_seed(mut d: f64) -> Self {
        let mut lr = Self {
            state: [0; 4],
            out_bits: 0,
        };
        let mut r: u32 = 0x1109_0601;
        for i in 0..4 {
            let m: u64 = 1u64 << (r & 255);
            r >>= 8;
            d *= 3.14159265358979323846;
            d += 2.7182818284590452354;
            let mut u = d.to_bits();
            lr.out_bits = u;
            if u < m {
                u += m;
            }
            lr.state[i] = u;
        }
        for _ in 0..10 {
            lr.step_int();
        }
        lr
    }

    #[inline]
    fn step_int(&mut self) {
        let mut r: u64 = 0;

        let mut z = self.state[0];
        z = (((z << 31) ^ z) >> 45) ^ ((z & ((!0u64) << 1)) << 18);
        r ^= z;
        self.state[0] = z;

        z = self.state[1];
        z = (((z << 19) ^ z) >> 30) ^ ((z & ((!0u64) << 6)) << 28);
        r ^= z;
        self.state[1] = z;

        z = self.state[2];
        z = (((z << 24) ^ z) >> 48) ^ ((z & ((!0u64) << 9)) << 7);
        r ^= z;
        self.state[2] = z;

        z = self.state[3];
        z = (((z << 21) ^ z) >> 39) ^ ((z & ((!0u64) << 17)) << 8);
        r ^= z;
        self.state[3] = z;

        self.out_bits = r;
    }

    #[inline]
    fn rand_dbl_mem(&mut self) {
        self.step_int();
        self.out_bits = (self.out_bits & 4_503_599_627_370_495) | 4_607_182_418_800_017_408;
    }

    /// Generates a uniform double in `[0.0, 1.0)` (`l_random` in `lib/util.cl`).
    #[inline]
    pub fn random(&mut self) -> f64 {
        self.rand_dbl_mem();
        let val = f64::from_bits(self.out_bits) - 1.0;
        self.out_bits = val.to_bits();
        val
    }

    /// Generates a uniform integer in `[min, max]` inclusive (`l_randint` in `lib/util.cl`).
    #[inline]
    pub fn randint(&mut self, min: u64, max: u64) -> u64 {
        let val = self.random();
        ((val * ((max - min + 1) as f64)) as u64) + min
    }
}
