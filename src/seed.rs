//! Balatro base-35 seed representation and iteration utilities,
//! matching `lib/seed.cl` and `immolate.c`.

use std::fmt;
use std::str::FromStr;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::{ImmolateError, Result};

/// The 35 valid Balatro seed characters (`1`-`9`, `A`-`Z`).
pub const SEED_CHARS: &[u8; 35] = b"123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// Number of valid seed characters.
pub const NUM_CHARS: usize = 35;

/// Maximum seed length in Balatro.
pub const MAX_SEED_LEN: usize = 8;

/// Total number of seeds in the full Immolate search pool (`1 + sum_{k=1..8} 35^k`).
pub const TOTAL_SEEDS: u64 = 2_318_107_019_761;

/// Converts a valid Balatro seed character (`'1'..='9'`, `'A'..='Z'`) to its `0..35` index.
#[inline]
pub fn char_to_index(c: u8) -> Option<u8> {
    match c {
        b'1'..=b'9' => Some(c - b'1'),
        b'A'..=b'Z' => Some(c - b'A' + 9),
        _ => None,
    }
}

/// Converts a `0..35` index back to its ASCII character.
#[inline]
pub fn index_to_char(idx: u8) -> u8 {
    SEED_CHARS[idx as usize]
}

/// A Balatro seed of 0 to 8 characters from `123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Seed {
    /// Digit indices in `0..35` for `data[0..len]`.
    pub data: [u8; MAX_SEED_LEN],
    pub len: usize,
}

impl Seed {
    /// Returns the empty seed (`""`), corresponding to index `0`.
    #[inline]
    pub const fn empty() -> Self {
        Self {
            data: [0; MAX_SEED_LEN],
            len: 0,
        }
    }

    /// Parses a seed string (up to 8 characters from `1-9`, `A-Z`).
    ///
    /// An empty string `""` produces [`Seed::empty()`].
    pub fn new(s: &str) -> Result<Self> {
        let bytes = s.as_bytes();
        if bytes.len() > MAX_SEED_LEN {
            return Err(ImmolateError::InvalidSeed(format!(
                "seed '{s}' exceeds maximum length of {MAX_SEED_LEN}"
            )));
        }
        let mut data = [0u8; MAX_SEED_LEN];
        for (i, &b) in bytes.iter().enumerate() {
            data[i] = char_to_index(b).ok_or_else(|| {
                ImmolateError::InvalidSeed(format!(
                    "invalid seed character '{}' in '{s}' (allowed: 1-9, A-Z)",
                    b as char
                ))
            })?;
        }
        Ok(Self {
            data,
            len: bytes.len(),
        })
    }

    /// Constructs a seed from an OpenCL `char8` buffer (`[i8; 8]`).
    pub fn from_c8(c8: [i8; 8]) -> Result<Self> {
        let mut len = 0usize;
        let mut data = [0u8; MAX_SEED_LEN];
        for (i, &ch) in c8.iter().enumerate() {
            if ch == 0 {
                break;
            }
            let b = ch as u8;
            data[i] = char_to_index(b).ok_or_else(|| {
                ImmolateError::InvalidSeed(format!(
                    "invalid character '{}' in char8 seed",
                    b as char
                ))
            })?;
            len = i + 1;
        }
        Ok(Self { data, len })
    }

    /// Converts this seed into an OpenCL `char8` buffer (`[i8; 8]`), null-padded.
    pub fn to_c8(&self) -> [i8; 8] {
        let mut out = [0i8; 8];
        for i in 0..self.len {
            out[i] = index_to_char(self.data[i]) as i8;
        }
        out
    }

    /// Generates a random 8-character seed, matching `-s random` in `immolate.c`.
    pub fn random() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        let stack_entropy = (&nanos as *const u64) as u64;
        let mut x = nanos ^ stack_entropy.rotate_left(17) ^ 0xA076_1D64_78BD_642F;

        let mut data = [0u8; MAX_SEED_LEN];
        for slot in &mut data {
            // SplitMix64 step
            x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = x;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^= z >> 31;
            *slot = (z % (NUM_CHARS as u64)) as u8;
        }
        Self {
            data,
            len: MAX_SEED_LEN,
        }
    }

    /// Reconstructs a seed from its bijective base-35 ordinal index (`0` -> `""`, `1` -> `"1"`, `35` -> `"Z"`, `36` -> `"11"`).
    pub fn from_index(mut idx: u64) -> Option<Self> {
        if idx >= TOTAL_SEEDS {
            return None;
        }
        if idx == 0 {
            return Some(Self::empty());
        }
        let mut rev = [0u8; MAX_SEED_LEN];
        let mut len = 0usize;
        while idx > 0 {
            if len >= MAX_SEED_LEN {
                return None;
            }
            idx -= 1;
            rev[len] = (idx % (NUM_CHARS as u64)) as u8;
            idx /= NUM_CHARS as u64;
            len += 1;
        }
        let mut data = [0u8; MAX_SEED_LEN];
        for i in 0..len {
            data[i] = rev[len - 1 - i];
        }
        Some(Self { data, len })
    }

    /// Returns the bijective base-35 ordinal index (`s_tell` corrected).
    pub fn tell(&self) -> u64 {
        let mut acc: u64 = 0;
        for i in 0..self.len {
            acc = acc * (NUM_CHARS as u64) + (self.data[i] as u64) + 1;
        }
        acc
    }

    #[inline]
    pub const fn len(&self) -> usize {
        self.len
    }

    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns the ASCII character at position `idx` (`s_char_at`).
    #[inline]
    pub fn char_at(&self, idx: usize) -> Option<char> {
        if idx < self.len {
            Some(index_to_char(self.data[idx]) as char)
        } else {
            None
        }
    }

    /// Writes the ASCII seed bytes into `buf` and returns the slice.
    pub fn write_bytes<'a>(&self, buf: &'a mut [u8; MAX_SEED_LEN]) -> &'a [u8] {
        for i in 0..self.len {
            buf[i] = index_to_char(self.data[i]);
        }
        &buf[..self.len]
    }

    /// Advances the seed by `1` (`s_next`). Returns `false` if it wrapped past `"ZZZZZZZZ"`.
    pub fn next(&mut self) -> bool {
        self.skip(1)
    }

    /// Advances the seed by `n` positions (`s_skip`). Returns `false` if it exceeds `"ZZZZZZZZ"`.
    pub fn skip(&mut self, n: u64) -> bool {
        if n == 0 {
            return true;
        }
        let target = match self.tell().checked_add(n) {
            Some(t) if t < TOTAL_SEEDS => t,
            _ => return false,
        };
        if let Some(next_seed) = Self::from_index(target) {
            *self = next_seed;
            true
        } else {
            false
        }
    }
}

impl fmt::Display for Seed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut buf = [0u8; MAX_SEED_LEN];
        let bytes = self.write_bytes(&mut buf);
        // SAFETY: SEED_CHARS are strictly ASCII.
        let s = unsafe { std::str::from_utf8_unchecked(bytes) };
        f.write_str(s)
    }
}

impl fmt::Debug for Seed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Seed(\"{self}\")")
    }
}

impl FromStr for Seed {
    type Err = ImmolateError;

    fn from_str(s: &str) -> Result<Self> {
        Self::new(s)
    }
}
