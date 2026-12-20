//! ```
//! use algo_lib::strings::hash_string_context::{default_hash_context, HashContext};
//!
//! let text = b"abacaba";
//! let n = text.len();
//! // Reuse one context so the strings share the same random base.
//! let ctx = default_hash_context(n); // Mod61 (2^61 - 1)
//! let s = ctx.make_string(text);
//! let pattern = ctx.make_string(b"aba");
//! assert_eq!(s.calc_hash(0..3), s.calc_hash(4..7));
//! assert_eq!(s.calc_hash(4..7), pattern.calc_hash(0..3));
//!
//! let _ = HashContext::mod9(n);       // 10^9 + 9
//! let _ = HashContext::mod31(n);      // 2^31 - 1
//! let _ = HashContext::wrapping32(n); // 2^32
//! let _ = HashContext::wrapping64(n); // 2^64
//! ```

use crate::math::modulo::Mod9;
use crate::math::modulo_31::Mod31;
use crate::math::modulo_61::Mod61;
use crate::misc::num_traits::Number;
use crate::strings::hash_multiplier::{default_multiplier, random_multiplier};
use std::num::Wrapping;
use std::ops::{Index, Range};

pub struct HashContext<M>
where
    M: Number,
{
    pub powers: Vec<M>,
    multiplier: M,
}

pub struct HashString<'a, Hash, S>
where
    Hash: Number,
    S: Number,
{
    string: Vec<S>,
    prefix_hash: Vec<Hash>,
    ctx: &'a HashContext<Hash>,
}

impl<'a, Hash, S> Index<usize> for HashString<'a, Hash, S>
where
    Hash: Number,
    S: Number,
{
    type Output = S;

    fn index(&self, index: usize) -> &Self::Output {
        &self.string[index]
    }
}

impl<'a, Hash, S> HashString<'a, Hash, S>
where
    Hash: Number,
    S: Number,
{
    pub fn calc_hash(&self, range: Range<usize>) -> Hash {
        self.prefix_hash[range.end] - self.prefix_hash[range.start] * self.ctx.powers[range.len()]
    }
}

pub fn default_hash_context(max_len: usize) -> HashContext<Mod61> {
    HashContext::mod61(max_len)
}

impl HashContext<Mod9> {
    pub fn mod9(max_len: usize) -> Self {
        Self::new(max_len, Mod9::new(default_multiplier()))
    }
}

impl HashContext<Mod31> {
    pub fn mod31(max_len: usize) -> Self {
        Self::new(max_len, Mod31::new(random_multiplier(Mod31::MOD as u64)))
    }
}

impl HashContext<Mod61> {
    pub fn mod61(max_len: usize) -> Self {
        Self::new(max_len, Mod61::new(random_multiplier(Mod61::MOD)))
    }
}

impl HashContext<Wrapping<u32>> {
    pub fn wrapping32(max_len: usize) -> Self {
        let base = random_multiplier(1 << 32) as u32 | 1;
        Self::new(max_len, Wrapping(base))
    }
}

impl HashContext<Wrapping<u64>> {
    pub fn wrapping64(max_len: usize) -> Self {
        let base = random_multiplier(u64::MAX) | 1;
        Self::new(max_len, Wrapping(base))
    }
}

impl<Hash> HashContext<Hash>
where
    Hash: Number,
{
    pub fn new(max_len: usize, multiplier: Hash) -> Self {
        let mut powers = Vec::with_capacity(max_len + 1);
        let mut power = Hash::ONE;
        powers.push(power);
        for _ in 0..max_len {
            power *= multiplier;
            powers.push(power);
        }
        Self { powers, multiplier }
    }

    pub fn make_string<S>(&self, s: &[S]) -> HashString<'_, Hash, S>
    where
        S: Number,
    {
        let mut prefix_hash = Vec::with_capacity(s.len() + 1);
        let mut hash = Hash::ZERO;
        prefix_hash.push(hash);
        for &symbol in s {
            hash = hash * self.multiplier + Hash::from_i32(symbol.to_i32());
            prefix_hash.push(hash);
        }
        HashString {
            string: s.to_vec(),
            prefix_hash,
            ctx: self,
        }
    }
}
